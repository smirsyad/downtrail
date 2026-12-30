#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod autostart;
mod checksum;
mod cli;
mod dropzone;
mod engine;
mod ftp;
mod i18n;
mod integration;
mod logins;
mod model;
mod notify;
mod perf;
mod popup;
mod proxy;
mod remote;
mod report;
mod share_links;
mod sound;
mod tools;
mod ui;
mod util;
mod watch;
mod win32;

fn main() -> eframe::Result<()> {
    let at_sign_in = autostart::launched_at_sign_in();
    // A relaunch after a renderer failed to start (see below) runs while the failed copy exits.
    let stage: u8 = std::env::var("BYTERUSH_RENDER_STAGE").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
    // Read once: a program started from here (an update's restart) begins at the first renderer.
    std::env::remove_var("BYTERUSH_RENDER_STAGE");
    // The command line (`cli.rs`): links, options for them, and the taskbar's tasks.
    let cwd = std::env::current_dir().unwrap_or_default();
    let cli = match cli::parse(std::env::args_os().skip(1), &cwd) {
        Ok(c) => c,
        Err(e) if stage == 0 => {
            eprintln!("Downtrail: {e}");
            std::process::exit(2);
        }
        Err(_) => Default::default(),
    };
    let command = cli.command;
    // A relaunch after a failed renderer doesn't add the links a second time.
    let mut links = if stage == 0 { cli.links } else { Vec::new() };
    // A running Downtrail gets links through its local endpoint.
    if !links.is_empty() && forward_links(&links, &cli.add) {
        if let Some(c) = command {
            win32::send_command(c);
        }
        return Ok(());
    }
    if !engine::isolated() {
        // A relaunch after a failed renderer holds the lock too. The copy that started it may
        // still be on its way out, so it is given a moment.
        let mut mine = win32::claim_single_instance();
        for _ in 0..100 {
            if mine || stage == 0 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
            mine = win32::claim_single_instance();
        }
        if !mine {
            match command {
                Some(c) => {
                    win32::send_command(c);
                }
                // A sign-in launch finding Downtrail already open must not pop its window up.
                None if !at_sign_in => win32::signal_running_instance(),
                None => {}
            }
            // Links it didn't take (browser integration is off): tell a script.
            if !links.is_empty() {
                std::process::exit(1);
            }
            return Ok(());
        }
        // Nothing is running, so there is nothing to pause.
        if stage == 0 && command == Some(win32::command::PAUSE_ALL) && links.is_empty() {
            return Ok(());
        }
    }
    let rt =tokio::runtime::Builder::new_multi_thread()
        .worker_threads(4)
        .thread_name("downtrail-worker")
        .enable_all()
        .build()
        .expect("failed to start async runtime");

    let engine = engine::Engine::new(rt.handle().clone());
    notify::init();
    // A test copy with its own data folder must not take the `downtrail:` link over.
    if !engine::isolated() {
        autostart::register_link_type();
    }
    // The registry is the source of truth for "start with Windows": it can be switched off
    // in Task Manager, and the portable build can be moved.
    {
        let mut s = engine.settings();
        let on = if engine::isolated() { s.start_with_windows } else { autostart::refresh() };
        if on != s.start_with_windows {
            s.start_with_windows = on;
            engine.update_settings(s);
        }
    }
    let start_in_tray = at_sign_in && engine.settings().start_minimized;
    engine.start_background();
    // Made now so that a second launch can read it.
    let _ = cli::key();
    if cli.add != cli::CliAdd::default() && !links.is_empty() {
        engine.deliver_cli(std::mem::take(&mut links), cli.add.clone());
    }

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Downtrail")
        .with_app_id("downtrail")
        .with_inner_size([1220.0, 760.0])
        .with_min_inner_size([900.0, 560.0])
        .with_decorations(!engine.settings().compact_titlebar)
        // Downtrail registers its own drop target (dropzone.rs): winit's only accepts files,
        // not links dragged from a browser.
        .with_drag_and_drop(false);
    if let Some(icon) = window_icon() {
        viewport = viewport.with_icon(icon);
    }
    // Reopen where it was: same size, position and maximized state, if still on a monitor.
    if let Some(p) = engine.settings().window.filter(|p| p.w >= 600.0 && p.h >= 400.0 && win32::on_screen(p.x, p.y, p.w, p.h)) {
        viewport = viewport.with_inner_size([p.w, p.h]).with_position([p.x, p.y]).with_maximized(p.maximized);
    }
    crate::perf::note("startup: main");
    let picked = std::time::Instant::now();
    // A forced choice that shows a black window reports no error: Shift held at start-up is
    // the way back.
    let mut chosen = engine.settings().graphics;
    if chosen != model::GRAPHICS_AUTO && win32::shift_held() {
        let mut s = engine.settings();
        (s.graphics, chosen) = (model::GRAPHICS_AUTO, model::GRAPHICS_AUTO);
        engine.update_settings(s);
    }
    let (renderer, backends) = pick_renderer(stage, chosen);
    crate::perf::note(&format!("startup: renderer {renderer:?} ({backends:?}) chosen in {:.0} ms", picked.elapsed().as_secs_f64() * 1000.0));
    let mut options = eframe::NativeOptions { viewport, renderer, ..Default::default() };
    // eframe's wgpu setup also enables OpenGL, and just probing it can crash a graphics driver
    // before any window opens (an AMD OpenGL driver did, Nov 2026). wgpu here only ever runs on
    // Vulkan or Direct3D 12; OpenGL is the glow renderer's job.
    if let eframe::egui_wgpu::WgpuSetup::CreateNew(setup) = &mut options.wgpu_options.wgpu_setup {
        setup.instance_descriptor.backends = eframe::wgpu::Backends::from_env().unwrap_or(backends);
        // Small memory blocks: the default "performance" hint reserves hundreds of MB that a 2D
        // interface never fills (measured: 181 to 105 MB on Vulkan, 395 to 78 MB on Direct3D 12).
        let describe = setup.device_descriptor.clone();
        setup.device_descriptor = std::sync::Arc::new(move |adapter| {
            let mut device = describe(adapter);
            device.memory_hints = eframe::wgpu::MemoryHints::MemoryUsage;
            device
        });
        // The integrated GPU: plenty for a 2D interface, and on laptops with two GPUs it keeps
        // the dedicated one asleep (battery) and loads one driver stack, not two (measured:
        // ~140 MB less memory, 31 fewer threads). WGPU_POWER_PREF=high overrides.
        setup.power_preference = eframe::wgpu::PowerPreference::from_env().unwrap_or(eframe::wgpu::PowerPreference::LowPower);
        // BYTERUSH_SOFTWARE=1: Windows' software renderer, for broken GPU drivers (and testing).
        if std::env::var_os("BYTERUSH_SOFTWARE").is_some() {
            setup.native_adapter_selector = Some(std::sync::Arc::new(|adapters: &[eframe::wgpu::Adapter], _| {
                adapters
                    .iter()
                    .find(|a| a.get_info().device_type == eframe::wgpu::DeviceType::Cpu)
                    .cloned()
                    .ok_or_else(|| "no software renderer".to_string())
            }));
        }
    }

    // BYTERUSH_TEST_FAIL_STAGE=<n>: pretend stage n's renderer failed (tests the relaunch).
    let fail_test = std::env::var("BYTERUSH_TEST_FAIL_STAGE").ok().and_then(|s| s.parse::<u8>().ok()) == Some(stage);
    let result = if fail_test {
        Err(eframe::Error::AppCreation("test: renderer failure".into()))
    } else {
        eframe::run_native("Downtrail", options, Box::new(move |cc| Ok(Box::new(ui::App::new(cc, engine, start_in_tray, links, command)))))
    };
    rt.shutdown_timeout(std::time::Duration::from_secs(1));
    // The renderer couldn't start (no usable GPU driver, a broken one, a VM): try the next one
    // in a fresh process, since a window system can't be set up twice in one. Vulkan, then
    // Direct3D 12 (which includes the software renderer), then OpenGL.
    if let Err(e) = &result {
        if stage < 2 {
            crate::perf::note(&format!("renderer failed at stage {stage}: {e}; relaunching"));
            if let Ok(exe) = std::env::current_exe() {
                let spawned = std::process::Command::new(exe)
                    .args(std::env::args_os().skip(1))
                    .env("BYTERUSH_RENDER_STAGE", (stage + 1).to_string())
                    .spawn();
                if spawned.is_ok() {
                    return Ok(());
                }
            }
        }
    }
    result
}

/// Which renderer, and which wgpu backends, for a start-up `stage` (0 first try; 1 and 2 are
/// relaunches after a failure). wgpu waits for the display without spinning the CPU, while
/// OpenGL drivers on Windows often busy-wait (measured at 120 fps: ~22% of a core versus ~100%),
/// so OpenGL is the last resort.
///
/// Stage 0: Vulkan when a real GPU has Vulkan drivers (what Downtrail is tuned on), otherwise
/// Direct3D 12: GPUs without Vulkan drivers, and Windows' software renderer (WARP) on VMs,
/// remote sessions and PCs without a GPU driver. Stage 1: Direct3D 12. Stage 2: OpenGL.
/// `BYTERUSH_RENDERER=glow|vulkan|dx12` overrides the first try, and so does the choice in
/// Settings (`chosen`, a `GRAPHICS_*`); if that one can't start, the stages take over.
fn pick_renderer(stage: u8, chosen: u8) -> (eframe::Renderer, eframe::wgpu::Backends) {
    use eframe::wgpu::{self, Backends, DeviceType};
    let (wgpu_r, glow_r) = (eframe::Renderer::Wgpu, eframe::Renderer::Glow);
    match (stage, std::env::var("BYTERUSH_RENDERER").as_deref()) {
        (1, _) => return (wgpu_r, Backends::DX12),
        (2.., _) => return (glow_r, Backends::VULKAN),
        (_, Ok("glow")) => return (glow_r, Backends::VULKAN),
        (_, Ok("vulkan")) => return (wgpu_r, Backends::VULKAN),
        (_, Ok("dx12" | "wgpu")) => return (wgpu_r, Backends::DX12),
        _ => {}
    }
    if std::env::var_os("BYTERUSH_SOFTWARE").is_some() {
        return (wgpu_r, Backends::DX12);
    }
    match chosen {
        model::GRAPHICS_DX12 => return (wgpu_r, Backends::DX12),
        model::GRAPHICS_VULKAN => return (wgpu_r, Backends::VULKAN),
        _ => {}
    }
    let adapters = |b: Backends| wgpu::Instance::new(&wgpu::InstanceDescriptor { backends: b, ..Default::default() }).enumerate_adapters(b);
    if adapters(Backends::VULKAN).iter().any(|a| a.get_info().device_type != DeviceType::Cpu) {
        return (wgpu_r, Backends::VULKAN);
    }
    if !adapters(Backends::DX12).is_empty() {
        return (wgpu_r, Backends::DX12);
    }
    (glow_r, Backends::VULKAN)
}

/// Hands links to a Downtrail that's already running, through its local browser-integration
/// endpoint (127.0.0.1, the port from its settings). True when it took them.
fn forward_links(links: &[String], add: &cli::CliAdd) -> bool {
    use std::io::{Read, Write};
    let port = std::fs::read(engine::data_file())
        .ok()
        .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
        .and_then(|v| v.get("settings")?.get("port")?.as_u64())
        .unwrap_or(15160) as u16;
    let mut body = serde_json::json!({ "urls": links });
    if *add != cli::CliAdd::default() {
        body["cli"] = serde_json::json!(add);
        body["key"] = serde_json::json!(cli::key());
    }
    let body = body.to_string();
    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], port));
    let Ok(mut s) = std::net::TcpStream::connect_timeout(&addr, std::time::Duration::from_millis(800)) else { return false };
    let _ = s.set_read_timeout(Some(std::time::Duration::from_secs(3)));
    let req = format!(
        "POST /add HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    if s.write_all(req.as_bytes()).is_err() {
        return false;
    }
    let mut resp = String::new();
    let _ = s.take(256).read_to_string(&mut resp);
    resp.starts_with("HTTP/1.1 200")
}

fn window_icon() -> Option<egui::IconData> {
    let img = image::load_from_memory(include_bytes!("../assets/icon-256.png")).ok()?.into_rgba8();
    let (width, height) = img.dimensions();
    Some(egui::IconData { rgba: img.into_raw(), width, height })
}

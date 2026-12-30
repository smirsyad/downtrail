//! Direct window control on Windows. egui's viewport info doesn't report "minimized" here, and
//! a window parked in the tray must be restorable from other threads, so these talk to user32.
//! On other platforms the functions are no-ops.
//!
//! "In the tray" is implemented as minimized + tool-window style (no taskbar button, not in
//! Alt+Tab) rather than a hidden window: eframe busy-waits at 100% CPU for a redraw that
//! Windows never delivers to hidden windows, while minimized windows sleep properly.

#[cfg(windows)]
mod imp {
    use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};

    static MAIN: AtomicIsize = AtomicIsize::new(0);
    static IN_TRAY: AtomicBool = AtomicBool::new(false);
    static NORMAL_EX_STYLE: AtomicIsize = AtomicIsize::new(0);

    const SW_HIDE: i32 = 0;
    const SW_SHOWMINNOACTIVE: i32 = 7;
    const SW_SHOW: i32 = 5;
    const SW_RESTORE: i32 = 9;
    const GWL_EXSTYLE: i32 = -20;
    const WS_EX_TOOLWINDOW: isize = 0x0000_0080;
    const WS_EX_APPWINDOW: isize = 0x0004_0000;

    #[link(name = "user32")]
    extern "system" {
        fn IsIconic(hwnd: isize) -> i32;
        fn ShowWindowAsync(hwnd: isize, cmd: i32) -> i32;
        fn ShowWindow(hwnd: isize, cmd: i32) -> i32;
        fn SetForegroundWindow(hwnd: isize) -> i32;
        fn GetWindowLongPtrW(hwnd: isize, index: i32) -> isize;
        fn SetWindowLongPtrW(hwnd: isize, index: i32, value: isize) -> isize;
    }

    pub fn set_main_window(hwnd: isize) {
        MAIN.store(hwnd, Ordering::Relaxed);
    }

    fn main() -> Option<isize> {
        Some(MAIN.load(Ordering::Relaxed)).filter(|h| *h != 0)
    }

    pub fn available() -> bool {
        main().is_some()
    }

    /// The main window's handle, once known.
    pub fn main_window() -> Option<isize> {
        main()
    }

    pub fn is_minimized() -> bool {
        main().is_some_and(|h| unsafe { IsIconic(h) } != 0)
    }

    pub fn in_tray() -> bool {
        IN_TRAY.load(Ordering::Relaxed)
    }

    /// Sends the window to the tray: no taskbar button, minimized out of sight.
    pub fn to_tray() {
        to_tray_with(|h, cmd| unsafe { ShowWindowAsync(h, cmd) });
        // The minimize above is asynchronous: park the window once it has happened. Another
        // thread, because frames stop while the window is minimized.
        std::thread::spawn(|| {
            for _ in 0..100 {
                if !IN_TRAY.load(Ordering::Relaxed) {
                    return;
                }
                if is_minimized() {
                    park_offscreen();
                    return;
                }
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
        });
    }

    /// Windows lays out a minimized window without a taskbar button as a small title bar in the
    /// bottom-left corner of the screen, where it shows whenever the taskbar hides itself. This
    /// moves its minimized spot off screen, where Windows puts minimized windows that have a
    /// button. Restoring uses the window's normal position, so nothing else changes.
    fn park_offscreen() {
        const SWP_NOSIZE: u32 = 0x0001;
        const SWP_NOZORDER: u32 = 0x0004;
        const SWP_NOACTIVATE: u32 = 0x0010;
        #[link(name = "user32")]
        extern "system" {
            fn SetWindowPos(hwnd: isize, after: isize, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
        }
        let Some(h) = main() else { return };
        if is_minimized() {
            unsafe { SetWindowPos(h, 0, -32000, -32000, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE) };
        }
    }

    /// `show` runs ShowWindow or ShowWindowAsync. The UI thread must use the async one (it is
    /// inside its own message handling); another thread can use the blocking one to know the
    /// window has finished moving before it continues.
    fn to_tray_with(show: impl Fn(isize, i32) -> i32) {
        let Some(h) = main() else { return };
        if IN_TRAY.swap(true, Ordering::Relaxed) {
            return;
        }
        unsafe {
            let ex = GetWindowLongPtrW(h, GWL_EXSTYLE);
            // Without the tray flag, in case it was set early (see `prepare_tray_start`).
            NORMAL_EX_STYLE.store(ex & !WS_EX_TOOLWINDOW, Ordering::Relaxed);
            // The taskbar re-reads the style when the window is shown, so hide, restyle, show.
            show(h, SW_HIDE);
            SetWindowLongPtrW(h, GWL_EXSTYLE, (ex | WS_EX_TOOLWINDOW) & !WS_EX_APPWINDOW);
            show(h, SW_SHOWMINNOACTIVE);
        }
    }

    const GWLP_WNDPROC: i32 = -4;
    const WM_QUERYENDSESSION: u32 = 0x0011;
    const WM_ENDSESSION: u32 = 0x0016;

    const HWND_BROADCAST: isize = 0xffff;
    const ERROR_ALREADY_EXISTS: u32 = 183;
    /// Also named in the installer (AppMutex), which uses it to detect a running copy.
    const MUTEX_NAME: &str = "ByteRush.DownloadManager";

    #[link(name = "user32")]
    extern "system" {
        fn CallWindowProcW(prev: isize, hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> isize;
        fn RegisterWindowMessageW(name: *const u16) -> u32;
        fn PostMessageW(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> i32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn CreateMutexW(attrs: *const core::ffi::c_void, initial_owner: i32, name: *const u16) -> isize;
        fn GetLastError() -> u32;
        fn CloseHandle(handle: isize) -> i32;
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    /// The message a second launch broadcasts to bring the running window forward.
    fn show_message() -> u32 {
        static MSG: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
        *MSG.get_or_init(|| unsafe { RegisterWindowMessageW(wide("ByteRush.ShowWindow").as_ptr()) })
    }

    /// Returns false when Downtrail is already running for this user. Two copies would download
    /// the same items and overwrite each other's saved state, so the second one must not start.
    pub fn claim_single_instance() -> bool {
        // The handle is kept open for the life of the process on purpose.
        claim(MUTEX_NAME).is_some()
    }

    /// The mutex's handle when this is its only owner. A refused claim leaves no handle
    /// behind, which would itself keep the mutex alive and make trying again pointless.
    fn claim(name: &str) -> Option<isize> {
        unsafe {
            let handle = CreateMutexW(std::ptr::null(), 0, wide(name).as_ptr());
            if handle != 0 && GetLastError() == ERROR_ALREADY_EXISTS {
                CloseHandle(handle);
                return None;
            }
            Some(handle)
        }
    }

    #[cfg(test)]
    mod single_instance_tests {
        use super::{claim, CloseHandle};

        #[test]
        fn a_refused_claim_can_be_made_again_once_the_owner_has_gone() {
            let name = format!("Downtrail.test.{}", std::process::id());
            let first = claim(&name).expect("nobody else has it");
            assert!(claim(&name).is_none());
            unsafe { CloseHandle(first) };
            let again = claim(&name).expect("free again");
            unsafe { CloseHandle(again) };
        }
    }

    /// Asks this process's main window to save and quit. Returns false if there is no window.
    /// Used by the tray menu: exiting from inside the menu library's event handler aborts the
    /// process (thread-local cleanup runs while the library still holds its state), whereas
    /// the main window's message handler exits cleanly.
    pub fn request_quit() -> bool {
        match main() {
            Some(h) if ON_SESSION_END.get().is_some() => unsafe { PostMessageW(h, quit_message(), 0, 0) != 0 },
            _ => false,
        }
    }

    #[repr(C)]
    struct Guid(u32, u16, u16, [u8; 8]);
    const CLSID_TASKBAR_LIST: Guid = Guid(0x56FD_F344, 0xFD6D, 0x11D0, [0x95, 0x8A, 0x00, 0x60, 0x97, 0xC9, 0xA0, 0x90]);
    const IID_ITASKBAR_LIST3: Guid = Guid(0xEA1A_FB91, 0x9E28, 0x4B86, [0x90, 0xE9, 0x9E, 0x9F, 0x8A, 0x5E, 0xEF, 0xAF]);

    #[link(name = "ole32")]
    extern "system" {
        fn OleInitialize(reserved: *mut core::ffi::c_void) -> i32;
        fn CoCreateInstance(clsid: *const Guid, outer: *mut core::ffi::c_void, ctx: u32, iid: *const Guid, out: *mut *mut core::ffi::c_void) -> i32;
    }

    /// Initialises COM/OLE on the UI thread (taskbar progress, drag and drop). Safe to repeat.
    pub fn init_ole() {
        unsafe { OleInitialize(std::ptr::null_mut()) };
    }

    thread_local! {
        /// ITaskbarList3, created on first use on the UI thread (0 = not yet, -1 = unavailable),
        /// and the last state sent, to skip repeats.
        static TASKBAR: std::cell::Cell<isize> = const { std::cell::Cell::new(0) };
        static TASKBAR_LAST: std::cell::Cell<(u32, u64, u64)> = const { std::cell::Cell::new((u32::MAX, 0, 0)) };
    }

    /// Calls method `index` of the COM object's vtable.
    unsafe fn vcall<F: Copy>(obj: isize, index: usize) -> F {
        let vtbl = *(obj as *const *const usize);
        std::mem::transmute_copy::<usize, F>(&*vtbl.add(index))
    }

    fn taskbar_list() -> Option<isize> {
        TASKBAR.with(|t| {
            if t.get() == 0 {
                let mut obj: *mut core::ffi::c_void = std::ptr::null_mut();
                const CLSCTX_INPROC_SERVER: u32 = 1;
                let ok = unsafe {
                    CoCreateInstance(&CLSID_TASKBAR_LIST, std::ptr::null_mut(), CLSCTX_INPROC_SERVER, &IID_ITASKBAR_LIST3, &mut obj) >= 0
                        && !obj.is_null()
                        && vcall::<unsafe extern "system" fn(isize) -> i32>(obj as isize, 3)(obj as isize) >= 0 // HrInit
                };
                t.set(if ok { obj as isize } else { -1 });
            }
            Some(t.get()).filter(|p| *p > 0)
        })
    }

    thread_local! {
        static BADGE_LAST: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    }

    /// 32x32 BGRA pixels (top row first) of a small transit-blue sign plate with `n` in white
    /// ("9+" above nine), drawn with a tiny 3x5 pixel font. It sits in the bottom right corner
    /// and leaves the rest clear, so the app icon shows around it.
    fn badge_pixels(n: usize) -> Vec<u8> {
        const GLYPHS: [[u8; 5]; 11] = [
            [7, 5, 5, 5, 7], [2, 6, 2, 2, 7], [7, 1, 7, 4, 7], [7, 1, 7, 1, 7], [5, 5, 7, 1, 1],
            [7, 4, 7, 1, 7], [7, 4, 7, 5, 7], [7, 1, 1, 1, 1], [7, 5, 7, 5, 7], [7, 5, 7, 1, 7],
            [0, 2, 7, 2, 0],
        ];
        let mut px = vec![0u8; 32 * 32 * 4];
        let mut put = |x: usize, y: usize, rgb: [u8; 3], a: f32| {
            if x < 32 && y < 32 {
                let i = (y * 32 + x) * 4;
                let a = (a.clamp(0.0, 1.0) * 255.0) as u8;
                if a >= px[i + 3] {
                    px[i..i + 4].copy_from_slice(&[rgb[2], rgb[1], rgb[0], a]);
                }
            }
        };
        let glyphs: Vec<usize> = if n > 9 { vec![9, 10] } else { vec![n] };
        // Even sizes, so the digit stays sharp when the taskbar halves it.
        let (pw, ph, scale) = if glyphs.len() == 1 { (24, 28, 4) } else { (30, 24, 3) };
        let (px0, py0) = (32 - pw, 32 - ph);
        // A plate with rounded corners and a thin white rim, so it reads on any taskbar icon.
        const R: f32 = 6.0;
        for y in py0..32 {
            for x in px0..32 {
                // Distance inside the rounded rectangle (negative outside it).
                let qx = ((x as f32 + 0.5) - (px0 as f32 + pw as f32 / 2.0)).abs() - (pw as f32 / 2.0 - R);
                let qy = ((y as f32 + 0.5) - (py0 as f32 + ph as f32 / 2.0)).abs() - (ph as f32 / 2.0 - R);
                let d = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - R;
                let edge = 0.5 - d;
                if edge > 0.0 {
                    let rgb = if d > -2.0 { [255, 255, 255] } else { [47, 101, 144] };
                    put(x, y, rgb, edge.min(1.0));
                }
            }
        }
        let total_w = glyphs.len() * 3 * scale + (glyphs.len() - 1) * 2;
        let (x0, y0) = (px0 + (pw - total_w) / 2, py0 + (ph - 5 * scale) / 2);
        for (k, g) in glyphs.iter().enumerate() {
            let gx = x0 + k * (3 * scale + 2);
            for (row, bits) in GLYPHS[*g].iter().enumerate() {
                for col in 0..3 {
                    if bits & (4 >> col) != 0 {
                        for dy in 0..scale {
                            for dx in 0..scale {
                                let (x, y) = (gx + col * scale + dx, y0 + row * scale + dy);
                                let i = (y * 32 + x) * 4;
                                px[i..i + 4].copy_from_slice(&[255, 255, 255, 255]);
                            }
                        }
                    }
                }
            }
        }
        px
    }

    /// A small badge on the taskbar button with the number of running downloads (0 removes it).
    pub fn set_taskbar_badge(n: usize) {
        if BADGE_LAST.with(|l| l.get()) == n {
            return;
        }
        let (Some(h), Some(tb)) = (main(), taskbar_list()) else { return };
        #[repr(C)]
        struct IconInfo {
            f_icon: i32,
            x: u32,
            y: u32,
            mask: isize,
            color: isize,
        }
        #[link(name = "gdi32")]
        extern "system" {
            fn CreateBitmap(w: i32, h: i32, planes: u32, bpp: u32, bits: *const u8) -> isize;
            fn DeleteObject(o: isize) -> i32;
        }
        #[link(name = "user32")]
        extern "system" {
            fn CreateIconIndirect(info: *const IconInfo) -> isize;
            fn DestroyIcon(icon: isize) -> i32;
        }
        unsafe {
            let mut icon = 0isize;
            if n > 0 {
                let px = badge_pixels(n);
                let mask_bits = vec![0u8; 32 * 32 / 8];
                let color = CreateBitmap(32, 32, 1, 32, px.as_ptr());
                let mask = CreateBitmap(32, 32, 1, 1, mask_bits.as_ptr());
                icon = CreateIconIndirect(&IconInfo { f_icon: 1, x: 0, y: 0, mask, color });
                DeleteObject(color);
                DeleteObject(mask);
            }
            let desc: Vec<u16> = (if n > 0 { n.to_string() } else { String::new() }).encode_utf16().chain(std::iter::once(0)).collect();
            // ITaskbarList3::SetOverlayIcon = 18. The taskbar keeps its own copy of the icon.
            vcall::<unsafe extern "system" fn(isize, isize, isize, *const u16) -> i32>(tb, 18)(tb, h, icon, desc.as_ptr());
            if icon != 0 {
                DestroyIcon(icon);
            }
        }
        BADGE_LAST.with(|l| l.set(n));
    }

    /// Taskbar button progress (UI thread). `total == 0` shows a moving "busy" bar, `None`
    /// clears it.
    pub fn set_taskbar_progress(progress: Option<(u64, u64)>) {
        const TBPF_NOPROGRESS: u32 = 0;
        const TBPF_INDETERMINATE: u32 = 1;
        const TBPF_NORMAL: u32 = 2;
        let (state, done, total) = match progress {
            None => (TBPF_NOPROGRESS, 0, 0),
            Some((_, 0)) => (TBPF_INDETERMINATE, 0, 0),
            // Per-mille steps: the bar can't show more, and it saves redundant calls.
            Some((d, t)) => (TBPF_NORMAL, d.min(t) * 1000 / t, 1000),
        };
        if TASKBAR_LAST.with(|l| l.get() == (state, done, total)) {
            return;
        }
        let (Some(h), Some(tb)) = (main(), taskbar_list()) else { return };
        unsafe {
            // ITaskbarList3: SetProgressValue = 9, SetProgressState = 10.
            vcall::<unsafe extern "system" fn(isize, isize, u32) -> i32>(tb, 10)(tb, h, state);
            if state == TBPF_NORMAL {
                vcall::<unsafe extern "system" fn(isize, isize, u64, u64) -> i32>(tb, 9)(tb, h, done, total);
            }
        }
        TASKBAR_LAST.with(|l| l.set((state, done, total)));
    }


    /// Windows' own "Open with" chooser for a file.
    pub fn open_with(path: &std::path::Path) {
        use std::os::windows::ffi::OsStrExt;
        #[repr(C)]
        struct OpenAsInfo {
            file: *const u16,
            class: *const u16,
            flags: u32,
        }
        #[link(name = "shell32")]
        extern "system" {
            fn SHOpenWithDialog(parent: isize, info: *const OpenAsInfo) -> i32;
        }
        #[link(name = "ole32")]
        extern "system" {
            fn CoInitializeEx(reserved: *mut core::ffi::c_void, flags: u32) -> i32;
            fn CoUninitialize();
        }
        const OAIF_ALLOW_REGISTRATION: u32 = 0x1;
        const OAIF_EXEC: u32 = 0x4;
        const COINIT_APARTMENTTHREADED: u32 = 0x2;
        let file: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
        // The dialog waits for an answer: on its own thread, so the window keeps drawing.
        std::thread::spawn(move || unsafe {
            let com = CoInitializeEx(std::ptr::null_mut(), COINIT_APARTMENTTHREADED);
            let info = OpenAsInfo { file: file.as_ptr(), class: std::ptr::null(), flags: OAIF_ALLOW_REGISTRATION | OAIF_EXEC };
            SHOpenWithDialog(0, &info);
            if com >= 0 {
                CoUninitialize();
            }
        });
    }

    /// Runs a program as administrator, hidden. Windows asks the user first; saying no
    /// does nothing.
    pub fn run_elevated(program: &str, args: &str) {
        #[link(name = "shell32")]
        extern "system" {
            fn ShellExecuteW(hwnd: isize, verb: *const u16, file: *const u16, args: *const u16, dir: *const u16, show: i32) -> isize;
        }
        const SW_HIDE: i32 = 0;
        let (verb, file, args) = (wide("runas"), wide(program), wide(args));
        // The prompt waits for an answer: on its own thread, so the window keeps drawing.
        std::thread::spawn(move || unsafe {
            ShellExecuteW(0, verb.as_ptr(), file.as_ptr(), args.as_ptr(), std::ptr::null(), SW_HIDE);
        });
    }

    // Taskbar preview buttons (Pause all / Resume all) and the jump list (right-click menu)

    /// Commands from the jump list or the preview buttons (`Command::*` as numbers).
    pub mod command {
        pub const NEW: u32 = 1;
        pub const PASTE: u32 = 2;
        pub const OPEN_FOLDER: u32 = 3;
        pub const PAUSE_ALL: u32 = 4;
        pub const RESUME_ALL: u32 = 5;
    }

    /// Sent by a second launch with a jump-list task (`--new`, `--paste`, `--open-folder`).
    fn command_message() -> u32 {
        static MSG: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
        *MSG.get_or_init(|| unsafe { RegisterWindowMessageW(wide("ByteRush.Command").as_ptr()) })
    }

    /// Windows sends this when the taskbar button is (re)created, for example after leaving the
    /// tray: the preview buttons must be added again then.
    fn taskbar_created_message() -> u32 {
        static MSG: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
        *MSG.get_or_init(|| unsafe { RegisterWindowMessageW(wide("TaskbarButtonCreated").as_ptr()) })
    }

    static ON_COMMAND: std::sync::OnceLock<Box<dyn Fn(u32) + Send + Sync>> = std::sync::OnceLock::new();
    static THUMBS_ADDED: AtomicBool = AtomicBool::new(false);

    /// Sets what runs (on the UI thread) for a jump-list task or a preview button.
    pub fn on_command(f: impl Fn(u32) + Send + Sync + 'static) {
        let _ = ON_COMMAND.set(Box::new(f));
        command_message();
        taskbar_created_message();
    }

    /// Hands a command to the running copy (from a second launch). False if none took it.
    pub fn send_command(cmd: u32) -> bool {
        const ASFW_ANY: u32 = u32::MAX;
        #[link(name = "user32")]
        extern "system" {
            fn AllowSetForegroundWindow(pid: u32) -> i32;
        }
        unsafe {
            AllowSetForegroundWindow(ASFW_ANY);
            PostMessageW(HWND_BROADCAST, command_message(), cmd as usize, 0) != 0
        }
    }

    /// Handles the commands in the window procedure; true when the message was one of them.
    fn handle_command_messages(msg: u32, wparam: usize) -> bool {
        const WM_COMMAND: u32 = 0x0111;
        const THBN_CLICKED: usize = 0x1800;
        if msg == taskbar_created_message() && msg != 0 {
            THUMBS_ADDED.store(false, Ordering::Relaxed);
            return false; // others may want it too
        }
        let cmd = if msg == command_message() && msg != 0 {
            // A script pausing or resuming mustn't bring the window up.
            if !matches!(wparam as u32, command::PAUSE_ALL | command::RESUME_ALL) {
                show();
            }
            Some(wparam as u32)
        } else if msg == WM_COMMAND && (wparam >> 16) & 0xffff == THBN_CLICKED {
            Some((wparam & 0xffff) as u32)
        } else if msg == WM_HOTKEY && wparam == HOTKEY_ID as usize {
            show();
            Some(command::PASTE)
        } else {
            None
        };
        match cmd {
            Some(c) => {
                if let Some(f) = ON_COMMAND.get() {
                    f(c);
                }
                true
            }
            None => false,
        }
    }

    const WM_HOTKEY: u32 = 0x0312;
    const HOTKEY_ID: i32 = 0x0D71;

    /// Registers or removes Ctrl+Alt+D, which opens New download from any app. Call on the UI
    /// thread. False when another program already has the combination.
    pub fn set_hotkey(on: bool) -> bool {
        #[link(name = "user32")]
        extern "system" {
            fn RegisterHotKey(hwnd: isize, id: i32, modifiers: u32, vk: u32) -> i32;
            fn UnregisterHotKey(hwnd: isize, id: i32) -> i32;
        }
        const MOD_ALT: u32 = 0x1;
        const MOD_CONTROL: u32 = 0x2;
        const MOD_NOREPEAT: u32 = 0x4000;
        let Some(h) = main() else { return false };
        unsafe {
            UnregisterHotKey(h, HOTKEY_ID);
            !on || RegisterHotKey(h, HOTKEY_ID, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, u32::from(b'D')) != 0
        }
    }

    /// "Windows build 26100", for a problem report.
    pub fn windows_version() -> String {
        let build = winreg::RegKey::predef(winreg::enums::HKEY_LOCAL_MACHINE)
            .open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion")
            .and_then(|k| k.get_value::<String, _>("CurrentBuild"));
        build.map_or_else(|_| "Windows".into(), |b| format!("Windows build {b}"))
    }

    /// A small white glyph icon for a preview button: pause bars or a play triangle.
    fn glyph_icon(play: bool) -> isize {
        #[repr(C)]
        struct IconInfo {
            f_icon: i32,
            x: u32,
            y: u32,
            mask: isize,
            color: isize,
        }
        #[link(name = "gdi32")]
        extern "system" {
            fn CreateBitmap(w: i32, h: i32, planes: u32, bpp: u32, bits: *const u8) -> isize;
            fn DeleteObject(o: isize) -> i32;
        }
        #[link(name = "user32")]
        extern "system" {
            fn CreateIconIndirect(info: *const IconInfo) -> isize;
            fn GetSystemMetrics(i: i32) -> i32;
        }
        let n = unsafe { GetSystemMetrics(49) }.clamp(16, 64) as usize; // SM_CXSMICON
        let mut px = vec![0u8; n * n * 4];
        // 4x4 supersampling for smooth edges.
        let inside = |x: f32, y: f32| -> bool {
            if play {
                // Triangle pointing right, in the middle 60%.
                let (x0, x1, ym) = (0.28, 0.78, 0.5);
                x >= x0 && x <= x1 && (y - ym).abs() <= 0.3 * (x1 - x) / (x1 - x0)
            } else {
                (0.22..=0.42).contains(&x) && (0.2..=0.8).contains(&y) || (0.58..=0.78).contains(&x) && (0.2..=0.8).contains(&y)
            }
        };
        for py in 0..n {
            for pxl in 0..n {
                let mut hits = 0;
                for sy in 0..4 {
                    for sx in 0..4 {
                        let x = (pxl as f32 + (sx as f32 + 0.5) / 4.0) / n as f32;
                        let y = (py as f32 + (sy as f32 + 0.5) / 4.0) / n as f32;
                        hits += inside(x, y) as u32;
                    }
                }
                let a = (hits * 255 / 16) as u8;
                let i = (py * n + pxl) * 4;
                px[i..i + 4].copy_from_slice(&[255, 255, 255, a]);
            }
        }
        unsafe {
            let mask_bits = vec![0u8; n.div_ceil(16) * 2 * n];
            let color = CreateBitmap(n as i32, n as i32, 1, 32, px.as_ptr());
            let mask = CreateBitmap(n as i32, n as i32, 1, 1, mask_bits.as_ptr());
            let icon = CreateIconIndirect(&IconInfo { f_icon: 1, x: 0, y: 0, mask, color });
            DeleteObject(color);
            DeleteObject(mask);
            icon
        }
    }

    thread_local! {
        static THUMB_LAST: std::cell::Cell<(bool, bool, u64)> = const { std::cell::Cell::new((false, false, u64::MAX)) };
        static THUMB_ICONS: std::cell::Cell<(isize, isize)> = const { std::cell::Cell::new((0, 0)) };
    }

    /// Keeps the two preview buttons (Pause all, Resume all) on the taskbar thumbnail, enabled
    /// when they'd do something. Call every frame on the UI thread; it only talks to Windows
    /// when something changed. `tips_key` changes when the tooltips' language does.
    pub fn set_thumb_buttons(can_pause: bool, can_resume: bool, tips: (&str, &str), tips_key: u64) {
        #[repr(C)]
        struct ThumbButton {
            mask: u32,
            id: u32,
            bitmap: u32,
            icon: isize,
            tip: [u16; 260],
            flags: u32,
        }
        const THB_ICON: u32 = 0x2;
        const THB_TOOLTIP: u32 = 0x4;
        const THB_FLAGS: u32 = 0x8;
        const THBF_DISABLED: u32 = 0x1;
        let (Some(h), Some(tb)) = (main(), taskbar_list()) else { return };
        if IN_TRAY.load(Ordering::Relaxed) {
            return;
        }
        let added = THUMBS_ADDED.load(Ordering::Relaxed);
        let state = (can_pause, can_resume, tips_key);
        if added && THUMB_LAST.with(|l| l.get()) == state {
            return;
        }
        let (pause_icon, play_icon) = THUMB_ICONS.with(|c| {
            if c.get().0 == 0 {
                c.set((glyph_icon(false), glyph_icon(true)));
            }
            c.get()
        });
        let make = |id: u32, icon: isize, tip: &str, on: bool| {
            let mut b = ThumbButton { mask: THB_ICON | THB_TOOLTIP | THB_FLAGS, id, bitmap: 0, icon, tip: [0; 260], flags: if on { 0 } else { THBF_DISABLED } };
            for (k, c) in tip.encode_utf16().take(259).enumerate() {
                b.tip[k] = c;
            }
            b
        };
        let buttons = [
            make(command::PAUSE_ALL, pause_icon, tips.0, can_pause),
            make(command::RESUME_ALL, play_icon, tips.1, can_resume),
        ];
        unsafe {
            // ITaskbarList3: ThumbBarAddButtons = 15, ThumbBarUpdateButtons = 16.
            let index = if added { 16 } else { 15 };
            let hr = vcall::<unsafe extern "system" fn(isize, isize, u32, *const ThumbButton) -> i32>(tb, index)(tb, h, 2, buttons.as_ptr());
            let ok = hr >= 0;
            crate::perf::note(&format!(
                "taskbar: preview buttons {} (pause {}, resume {}){}",
                if added { "updated" } else { "added" },
                if can_pause { "on" } else { "off" },
                if can_resume { "on" } else { "off" },
                if ok { String::new() } else { format!(" FAILED {hr:#x}") }
            ));
            if ok {
                THUMBS_ADDED.store(true, Ordering::Relaxed);
                THUMB_LAST.with(|l| l.set(state));
            }
        }
    }

    /// The jump list: tasks on Downtrail's taskbar and Start menu right-click menu, each
    /// launching Downtrail with an argument (`tasks`: title, argument).
    pub fn set_jump_list(tasks: &[(String, &str)]) {
        let _ = jump_list_for(crate::notify::APP_ID, tasks);
    }

    /// `set_jump_list` for an app ID; an empty `tasks` removes the list. Err: the step that
    /// failed and its HRESULT.
    pub fn jump_list_for(app_id: &str, tasks: &[(String, &str)]) -> Result<(), (&'static str, i32)> {
        const CLSID_DESTINATION_LIST: Guid = Guid(0x77F1_0CF0, 0x3DB5, 0x4966, [0xB5, 0x20, 0xB7, 0xC5, 0x4F, 0xD3, 0x5E, 0xD6]);
        const IID_ICUSTOM_DESTINATION_LIST: Guid = Guid(0x6332_DEBF, 0x87B5, 0x4670, [0x90, 0xC0, 0x5E, 0x57, 0xB4, 0x08, 0xA4, 0x9E]);
        const CLSID_ENUMERABLE_OBJECT_COLLECTION: Guid = Guid(0x2D34_68C1, 0x36A7, 0x43B6, [0xAC, 0x24, 0xD3, 0xF0, 0x2F, 0xD9, 0x60, 0x7A]);
        const IID_IOBJECT_COLLECTION: Guid = Guid(0x5632_B1A4, 0xE38A, 0x400A, [0x92, 0x8A, 0xD4, 0xCD, 0x63, 0x23, 0x02, 0x95]);
        const IID_IOBJECT_ARRAY: Guid = Guid(0x92CA_9DCD, 0x5622, 0x4BBA, [0xA8, 0x05, 0x5E, 0x9F, 0x54, 0x1B, 0xD8, 0xC9]);
        const CLSID_SHELL_LINK: Guid = Guid(0x0002_1401, 0x0000, 0x0000, [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46]);
        const IID_ISHELL_LINK_W: Guid = Guid(0x0002_14F9, 0x0000, 0x0000, [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46]);
        const IID_IPROPERTY_STORE: Guid = Guid(0x886D_8EEB, 0x8CF2, 0x4446, [0x8D, 0x02, 0xCD, 0xBA, 0x1D, 0xBD, 0xCF, 0x99]);
        #[repr(C)]
        struct PropertyKey {
            fmtid: Guid,
            pid: u32,
        }
        const PKEY_TITLE: PropertyKey = PropertyKey { fmtid: Guid(0xF29F_85E0, 0x4FF9, 0x1068, [0xAB, 0x91, 0x08, 0x00, 0x2B, 0x27, 0xB3, 0xD9]), pid: 2 };
        #[repr(C)]
        struct PropVariant {
            vt: u16,
            r1: u16,
            r2: u16,
            r3: u16,
            ptr: *const u16,
            pad: usize,
        }
        const CLSCTX_INPROC_SERVER: u32 = 1;
        type Release = unsafe extern "system" fn(isize) -> u32;
        type Qi = unsafe extern "system" fn(isize, *const Guid, *mut isize) -> i32;
        let create = |clsid: &Guid, iid: &Guid| -> Option<isize> {
            let mut obj: *mut core::ffi::c_void = std::ptr::null_mut();
            let ok = unsafe { CoCreateInstance(clsid, std::ptr::null_mut(), CLSCTX_INPROC_SERVER, iid, &mut obj) } >= 0;
            (ok && !obj.is_null()).then_some(obj as isize)
        };
        let Ok(exe) = std::env::current_exe() else { return Err(("exe path", 0)) };
        let exe_w = wide(&exe.to_string_lossy());
        let app_id = wide(app_id);
        unsafe {
            let Some(list) = create(&CLSID_DESTINATION_LIST, &IID_ICUSTOM_DESTINATION_LIST) else { return Err(("create list", 0)) };
            // ICustomDestinationList: SetAppID = 3, BeginList = 4, AddUserTasks = 7, CommitList = 8,
            // DeleteList = 10.
            vcall::<unsafe extern "system" fn(isize, *const u16) -> i32>(list, 3)(list, app_id.as_ptr());
            if tasks.is_empty() {
                let hr = vcall::<unsafe extern "system" fn(isize, *const u16) -> i32>(list, 10)(list, app_id.as_ptr());
                vcall::<Release>(list, 2)(list);
                return if hr >= 0 { Ok(()) } else { Err(("delete", hr)) };
            }
            let Some(coll) = create(&CLSID_ENUMERABLE_OBJECT_COLLECTION, &IID_IOBJECT_COLLECTION) else {
                vcall::<Release>(list, 2)(list);
                return Err(("create collection", 0));
            };
            let mut result = Ok(());
            let mut slots = 0u32;
            let mut removed: isize = 0;
            let hr = vcall::<unsafe extern "system" fn(isize, *mut u32, *const Guid, *mut isize) -> i32>(list, 4)(list, &mut slots, &IID_IOBJECT_ARRAY, &mut removed);
            if hr < 0 {
                result = Err(("begin", hr));
            } else {
                if removed != 0 {
                    vcall::<Release>(removed, 2)(removed);
                }
                for (title, arg) in tasks {
                    let Some(link) = create(&CLSID_SHELL_LINK, &IID_ISHELL_LINK_W) else { continue };
                    let arg_w = wide(arg);
                    // IShellLinkW: SetArguments = 11, SetIconLocation = 17, SetPath = 20.
                    vcall::<unsafe extern "system" fn(isize, *const u16) -> i32>(link, 20)(link, exe_w.as_ptr());
                    vcall::<unsafe extern "system" fn(isize, *const u16) -> i32>(link, 11)(link, arg_w.as_ptr());
                    vcall::<unsafe extern "system" fn(isize, *const u16, i32) -> i32>(link, 17)(link, exe_w.as_ptr(), 0);
                    let mut store: isize = 0;
                    if vcall::<Qi>(link, 0)(link, &IID_IPROPERTY_STORE, &mut store) >= 0 && store != 0 {
                        let title_w = wide(title);
                        let pv = PropVariant { vt: 31, r1: 0, r2: 0, r3: 0, ptr: title_w.as_ptr(), pad: 0 }; // VT_LPWSTR
                        // IPropertyStore: SetValue = 6, Commit = 7.
                        vcall::<unsafe extern "system" fn(isize, *const PropertyKey, *const PropVariant) -> i32>(store, 6)(store, &PKEY_TITLE, &pv);
                        vcall::<unsafe extern "system" fn(isize) -> i32>(store, 7)(store);
                        vcall::<Release>(store, 2)(store);
                    }
                    // IObjectCollection::AddObject = 5.
                    vcall::<unsafe extern "system" fn(isize, isize) -> i32>(coll, 5)(coll, link);
                    vcall::<Release>(link, 2)(link);
                }
                let mut array: isize = 0;
                let hr = vcall::<Qi>(coll, 0)(coll, &IID_IOBJECT_ARRAY, &mut array);
                if hr >= 0 && array != 0 {
                    let hr = vcall::<unsafe extern "system" fn(isize, isize) -> i32>(list, 7)(list, array);
                    vcall::<Release>(array, 2)(array);
                    if hr < 0 {
                        result = Err(("add tasks", hr));
                    }
                } else {
                    result = Err(("object array", hr));
                }
                let hr = vcall::<unsafe extern "system" fn(isize) -> i32>(list, 8)(list);
                if hr < 0 && result.is_ok() {
                    result = Err(("commit", hr));
                }
            }
            vcall::<Release>(coll, 2)(coll);
            vcall::<Release>(list, 2)(list);
            result
        }
    }

    static ON_CLIPBOARD: std::sync::OnceLock<Box<dyn Fn() + Send + Sync>> = std::sync::OnceLock::new();

    /// Runs `f` (on the UI thread) whenever the clipboard changes.
    pub fn on_clipboard_change(f: impl Fn() + Send + Sync + 'static) {
        #[link(name = "user32")]
        extern "system" {
            fn AddClipboardFormatListener(hwnd: isize) -> i32;
        }
        if ON_CLIPBOARD.set(Box::new(f)).is_ok() {
            if let Some(h) = main() {
                unsafe { AddClipboardFormatListener(h) };
            }
        }
    }

    /// A number Windows moves on at every change to the clipboard.
    pub fn clipboard_sequence() -> u32 {
        #[link(name = "user32")]
        extern "system" {
            fn GetClipboardSequenceNumber() -> u32;
        }
        unsafe { GetClipboardSequenceNumber() }
    }

    /// Text in the PC's old (OEM) character set, which some zip tools still write names in.
    pub fn from_oem(bytes: &[u8]) -> String {
        #[link(name = "kernel32")]
        extern "system" {
            fn MultiByteToWideChar(page: u32, flags: u32, from: *const u8, from_len: i32, to: *mut u16, to_len: i32) -> i32;
        }
        const CP_OEMCP: u32 = 1;
        // One UTF-16 unit at most for each byte.
        let mut wide = vec![0u16; bytes.len()];
        let n = unsafe { MultiByteToWideChar(CP_OEMCP, 0, bytes.as_ptr(), bytes.len() as i32, wide.as_mut_ptr(), wide.len() as i32) };
        String::from_utf16_lossy(&wide[..n.max(0) as usize])
    }

    /// The clipboard's text, if it holds any.
    pub fn clipboard_text() -> Option<String> {
        #[link(name = "user32")]
        extern "system" {
            fn OpenClipboard(hwnd: isize) -> i32;
            fn CloseClipboard() -> i32;
            fn GetClipboardData(format: u32) -> *mut core::ffi::c_void;
        }
        #[link(name = "kernel32")]
        extern "system" {
            fn GlobalLock(h: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
            fn GlobalUnlock(h: *mut core::ffi::c_void) -> i32;
            fn GlobalSize(h: *mut core::ffi::c_void) -> usize;
        }
        const CF_UNICODETEXT: u32 = 13;
        let h = main()?;
        unsafe {
            // Another app may still hold the clipboard right after changing it.
            let mut opened = false;
            for _ in 0..5 {
                if OpenClipboard(h) != 0 {
                    opened = true;
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            if !opened {
                return None;
            }
            let data = GetClipboardData(CF_UNICODETEXT);
            let text = if data.is_null() {
                None
            } else {
                let p = GlobalLock(data) as *const u16;
                if p.is_null() {
                    None
                } else {
                    let n = GlobalSize(data) / 2;
                    let units = std::slice::from_raw_parts(p, n);
                    let len = units.iter().position(|u| *u == 0).unwrap_or(n);
                    let s = String::from_utf16_lossy(&units[..len]);
                    GlobalUnlock(data);
                    Some(s)
                }
            };
            CloseClipboard();
            text
        }
    }

    /// Puts files on the clipboard as Explorer's Copy does, so Paste in a folder, a mail or a
    /// chat app copies them. False if the clipboard couldn't be opened.
    pub fn copy_files(paths: &[std::path::PathBuf]) -> bool {
        #[link(name = "user32")]
        extern "system" {
            fn OpenClipboard(hwnd: isize) -> i32;
            fn CloseClipboard() -> i32;
            fn EmptyClipboard() -> i32;
            fn SetClipboardData(format: u32, mem: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
            fn RegisterClipboardFormatW(name: *const u16) -> u32;
        }
        #[link(name = "kernel32")]
        extern "system" {
            fn GlobalAlloc(flags: u32, bytes: usize) -> *mut core::ffi::c_void;
            fn GlobalLock(h: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
            fn GlobalUnlock(h: *mut core::ffi::c_void) -> i32;
            fn GlobalFree(h: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
        }
        const CF_HDROP: u32 = 15;
        const GMEM_MOVEABLE: u32 = 0x0002;
        const GMEM_ZEROINIT: u32 = 0x0040;
        // DROPFILES: offset of the list (20 bytes, the size of this header), a point, two BOOLs
        // (fNC, fWide), then the paths in UTF-16, each ending in a NUL, with one more at the end.
        let mut list: Vec<u16> = Vec::new();
        for p in paths {
            list.extend(std::os::windows::ffi::OsStrExt::encode_wide(p.as_os_str()));
            list.push(0);
        }
        list.push(0);
        let mut bytes: Vec<u8> = Vec::with_capacity(20 + list.len() * 2);
        for v in [20u32, 0, 0, 0, 1] {
            bytes.extend_from_slice(&v.to_le_bytes());
        }
        bytes.extend(list.iter().flat_map(|u| u.to_le_bytes()));
        // Pasting copies the files rather than moving them.
        let effect = 1u32.to_le_bytes(); // DROPEFFECT_COPY
        let Some(h) = main() else { return false };
        unsafe {
            let global = |data: &[u8]| -> *mut core::ffi::c_void {
                let mem = GlobalAlloc(GMEM_MOVEABLE | GMEM_ZEROINIT, data.len());
                if !mem.is_null() {
                    let p = GlobalLock(mem) as *mut u8;
                    if p.is_null() {
                        GlobalFree(mem);
                        return std::ptr::null_mut();
                    }
                    std::ptr::copy_nonoverlapping(data.as_ptr(), p, data.len());
                    GlobalUnlock(mem);
                }
                mem
            };
            let mut opened = false;
            for _ in 0..5 {
                if OpenClipboard(h) != 0 {
                    opened = true;
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            if !opened {
                return false;
            }
            EmptyClipboard();
            let drop = global(&bytes);
            // The clipboard owns the memory once it is set; free it only if that failed.
            let ok = !drop.is_null() && !SetClipboardData(CF_HDROP, drop).is_null();
            if !ok && !drop.is_null() {
                GlobalFree(drop);
            }
            if ok {
                let name: Vec<u16> = "Preferred DropEffect".encode_utf16().chain(Some(0)).collect();
                let format = RegisterClipboardFormatW(name.as_ptr());
                let fx = global(&effect);
                if format != 0 && !fx.is_null() && SetClipboardData(format, fx).is_null() {
                    GlobalFree(fx);
                }
            }
            CloseClipboard();
            ok
        }
    }

    /// Drags files out of the window (to Explorer, chat apps, editors) with the shell's own data
    /// object, as if dragged from Explorer. All files must be in one folder. Blocks until the
    /// drop. Copy and link only: moving would take the file away from under Downtrail.
    /// The icon Windows shows for a file (Explorer's large icon, RGBA, top row first). With
    /// `by_type`, only the extension matters and the file needn't exist; otherwise the file's
    /// own icon (programs, installers, .ico files). Call off the UI thread.
    pub fn file_icon(path: &std::path::Path, by_type: bool) -> Option<(usize, usize, Vec<u8>)> {
        #[repr(C)]
        struct ShFileInfoW {
            icon: isize,
            index: i32,
            attrs: u32,
            display: [u16; 260],
            type_name: [u16; 80],
        }
        #[repr(C)]
        struct IconInfo {
            f_icon: i32,
            x: u32,
            y: u32,
            mask: isize,
            color: isize,
        }
        #[repr(C)]
        struct Bitmap {
            ty: i32,
            width: i32,
            height: i32,
            width_bytes: i32,
            planes: u16,
            bits_pixel: u16,
            bits: *mut core::ffi::c_void,
        }
        #[repr(C)]
        struct BitmapInfo {
            size: u32,
            width: i32,
            height: i32,
            planes: u16,
            bit_count: u16,
            compression: u32,
            size_image: u32,
            xppm: i32,
            yppm: i32,
            clr_used: u32,
            clr_important: u32,
            colors: [u32; 4],
        }
        #[link(name = "shell32")]
        extern "system" {
            fn SHGetFileInfoW(path: *const u16, attrs: u32, info: *mut ShFileInfoW, size: u32, flags: u32) -> usize;
        }
        #[link(name = "user32")]
        extern "system" {
            fn GetIconInfo(icon: isize, info: *mut IconInfo) -> i32;
            fn DestroyIcon(icon: isize) -> i32;
            fn GetDC(hwnd: isize) -> isize;
            fn ReleaseDC(hwnd: isize, dc: isize) -> i32;
        }
        #[link(name = "gdi32")]
        extern "system" {
            fn GetObjectW(h: isize, size: i32, out: *mut core::ffi::c_void) -> i32;
            fn GetDIBits(dc: isize, bmp: isize, start: u32, lines: u32, bits: *mut u8, info: *mut BitmapInfo, usage: u32) -> i32;
            fn DeleteObject(o: isize) -> i32;
        }
        #[link(name = "ole32")]
        extern "system" {
            fn CoInitializeEx(reserved: *mut core::ffi::c_void, flags: u32) -> i32;
        }
        const SHGFI_ICON: u32 = 0x100;
        const SHGFI_USEFILEATTRIBUTES: u32 = 0x10;
        const FILE_ATTRIBUTE_NORMAL: u32 = 0x80;
        // The shell wants COM on the calling thread (a repeat call is harmless).
        unsafe { CoInitializeEx(std::ptr::null_mut(), 0x2) };
        use std::os::windows::ffi::OsStrExt;
        let wide: Vec<u16> = path.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
        let flags = SHGFI_ICON | if by_type { SHGFI_USEFILEATTRIBUTES } else { 0 };
        unsafe {
            let mut info: ShFileInfoW = std::mem::zeroed();
            if SHGetFileInfoW(wide.as_ptr(), FILE_ATTRIBUTE_NORMAL, &mut info, std::mem::size_of::<ShFileInfoW>() as u32, flags) == 0 || info.icon == 0 {
                return None;
            }
            let mut ii: IconInfo = std::mem::zeroed();
            if GetIconInfo(info.icon, &mut ii) == 0 {
                DestroyIcon(info.icon);
                return None;
            }
            let read = |bmp: isize| -> Option<(usize, usize, Vec<u8>)> {
                let mut bm: Bitmap = std::mem::zeroed();
                if bmp == 0 || GetObjectW(bmp, std::mem::size_of::<Bitmap>() as i32, &mut bm as *mut _ as *mut _) == 0 {
                    return None;
                }
                let (w, h) = (bm.width.max(0) as usize, bm.height.max(0) as usize);
                if w == 0 || h == 0 || w > 256 || h > 512 {
                    return None;
                }
                let mut bi: BitmapInfo = std::mem::zeroed();
                bi.size = 40;
                bi.width = w as i32;
                bi.height = -(h as i32); // top row first
                bi.planes = 1;
                bi.bit_count = 32;
                let mut px = vec![0u8; w * h * 4];
                let dc = GetDC(0);
                let ok = GetDIBits(dc, bmp, 0, h as u32, px.as_mut_ptr(), &mut bi, 0) != 0;
                ReleaseDC(0, dc);
                ok.then_some((w, h, px))
            };
            let color = read(ii.color);
            let mask = read(ii.mask);
            DeleteObject(ii.color);
            DeleteObject(ii.mask);
            DestroyIcon(info.icon);
            let (w, h, mut px) = color?;
            // BGRA to RGBA. Old icons without alpha take it from their mask (black = opaque).
            let has_alpha = px.chunks_exact(4).any(|p| p[3] != 0);
            for (i, p) in px.chunks_exact_mut(4).enumerate() {
                p.swap(0, 2);
                if !has_alpha {
                    let opaque = mask.as_ref().is_none_or(|(mw, _, m)| *mw == w && m.get(i * 4).copied().unwrap_or(0) == 0);
                    p[3] = if opaque { 255 } else { 0 };
                }
            }
            Some((w, h, px))
        }
    }

    /// The picture under the pointer while a file is dragged out: Windows' own icon for it.
    /// Several files: the first one's icon, slightly stacked.
    unsafe fn set_drag_image(data: *mut core::ffi::c_void, first: &std::path::Path, count: usize) {
        const CLSID_DRAG_DROP_HELPER: Guid = Guid(0x4657_278A, 0x411B, 0x11D2, [0x83, 0x9A, 0x00, 0xC0, 0x4F, 0xD9, 0x18, 0xD0]);
        const IID_IDRAG_SOURCE_HELPER: Guid = Guid(0xDE5B_F786, 0x477A, 0x11D2, [0x83, 0x9D, 0x00, 0xC0, 0x4F, 0xD9, 0x18, 0xD0]);
        #[repr(C)]
        struct BitmapInfo {
            size: u32,
            width: i32,
            height: i32,
            planes: u16,
            bit_count: u16,
            compression: u32,
            size_image: u32,
            xppm: i32,
            yppm: i32,
            clr_used: u32,
            clr_important: u32,
            colors: [u32; 4],
        }
        #[repr(C)]
        struct DragImage {
            cx: i32,
            cy: i32,
            x: i32,
            y: i32,
            bitmap: isize,
            key: u32,
        }
        #[link(name = "gdi32")]
        extern "system" {
            fn CreateDIBSection(dc: isize, info: *const BitmapInfo, usage: u32, bits: *mut *mut u8, section: isize, offset: u32) -> isize;
            fn DeleteObject(o: isize) -> i32;
        }
        let Some((w, h, icon)) = file_icon(first, false).or_else(|| file_icon(first, true)) else {
            crate::perf::note("drag: no icon for the drag image");
            return;
        };
        // A second, offset copy behind the first when several files go.
        let off = if count > 1 { (w / 6).max(4) } else { 0 };
        let (bw, bh) = (w + off, h + off);
        let mut bi: BitmapInfo = std::mem::zeroed();
        bi.size = 40;
        bi.width = bw as i32;
        bi.height = -(bh as i32);
        bi.planes = 1;
        bi.bit_count = 32;
        let mut bits: *mut u8 = std::ptr::null_mut();
        let bmp = CreateDIBSection(0, &bi, 0, &mut bits, 0, 0);
        if bmp == 0 || bits.is_null() {
            return;
        }
        let out = std::slice::from_raw_parts_mut(bits, bw * bh * 4);
        out.fill(0);
        // Premultiplied BGRA; the back copy at 55% opacity, the front one over it.
        let mut put = |dx: usize, dy: usize, opacity: f32| {
            for y in 0..h {
                for x in 0..w {
                    let s = &icon[(y * w + x) * 4..(y * w + x) * 4 + 4];
                    let a = s[3] as f32 / 255.0 * opacity;
                    let i = ((y + dy) * bw + x + dx) * 4;
                    let d = &mut out[i..i + 4];
                    let inv = 1.0 - a;
                    d[0] = (s[2] as f32 * a + d[0] as f32 * inv) as u8;
                    d[1] = (s[1] as f32 * a + d[1] as f32 * inv) as u8;
                    d[2] = (s[0] as f32 * a + d[2] as f32 * inv) as u8;
                    d[3] = ((a + d[3] as f32 / 255.0 * inv) * 255.0) as u8;
                }
            }
        };
        if off > 0 {
            put(off, off, 0.55);
        }
        put(0, 0, 1.0);
        let mut helper: *mut core::ffi::c_void = std::ptr::null_mut();
        let ok = CoCreateInstance(&CLSID_DRAG_DROP_HELPER, std::ptr::null_mut(), 1, &IID_IDRAG_SOURCE_HELPER, &mut helper) >= 0 && !helper.is_null();
        let mut taken = false;
        if ok {
            let img = DragImage { cx: bw as i32, cy: bh as i32, x: (w / 2) as i32, y: h as i32, bitmap: bmp, key: 0xFFFF_FFFF };
            // IDragSourceHelper::InitializeFromBitmap = 3; on success it owns the bitmap.
            taken = vcall::<unsafe extern "system" fn(isize, *const DragImage, *mut core::ffi::c_void) -> i32>(helper as isize, 3)(helper as isize, &img, data) >= 0;
            vcall::<unsafe extern "system" fn(isize) -> u32>(helper as isize, 2)(helper as isize);
        }
        crate::perf::note(&format!("drag: image {}x{} {}", bw, bh, if taken { "set" } else if ok { "refused" } else { "helper unavailable" }));
        if !taken {
            DeleteObject(bmp);
        }
    }

    pub fn drag_files_out(paths: &[std::path::PathBuf]) -> bool {
        #[link(name = "shell32")]
        extern "system" {
            fn SHParseDisplayName(name: *const u16, bc: *mut core::ffi::c_void, pidl: *mut *mut core::ffi::c_void, sfgao_in: u32, sfgao_out: *mut u32) -> i32;
            fn ILClone(pidl: *const core::ffi::c_void) -> *mut core::ffi::c_void;
            fn ILRemoveLastID(pidl: *mut core::ffi::c_void) -> i32;
            fn ILFindLastID(pidl: *const core::ffi::c_void) -> *mut core::ffi::c_void;
            fn ILFree(pidl: *mut core::ffi::c_void);
            fn SHCreateDataObject(folder: *const core::ffi::c_void, count: u32, children: *const *const core::ffi::c_void, inner: *mut core::ffi::c_void, iid: *const Guid, out: *mut *mut core::ffi::c_void) -> i32;
            fn SHDoDragDrop(hwnd: isize, data: *mut core::ffi::c_void, source: *mut core::ffi::c_void, effects: u32, effect: *mut u32) -> i32;
        }
        const IID_IDATAOBJECT: Guid = Guid(0x0000_010E, 0, 0, [0xC0, 0, 0, 0, 0, 0, 0, 0x46]);
        const DROPEFFECT_COPY: u32 = 1;
        const DROPEFFECT_LINK: u32 = 4;
        let Some(h) = main() else { return false };
        let Some(dir) = paths.first().and_then(|p| p.parent()).map(|d| d.to_path_buf()) else { return false };
        unsafe {
            let mut full = Vec::new();
            for p in paths.iter().filter(|p| p.parent() == Some(dir.as_path()) && p.is_file()) {
                let w = wide(&p.display().to_string());
                let mut pidl = std::ptr::null_mut();
                if SHParseDisplayName(w.as_ptr(), std::ptr::null_mut(), &mut pidl, 0, std::ptr::null_mut()) >= 0 && !pidl.is_null() {
                    full.push(pidl);
                }
            }
            if full.is_empty() {
                return false;
            }
            let folder = ILClone(full[0]);
            ILRemoveLastID(folder);
            let children: Vec<*const core::ffi::c_void> = full.iter().map(|p| ILFindLastID(*p) as *const _).collect();
            let mut data = std::ptr::null_mut();
            let ok = SHCreateDataObject(folder, children.len() as u32, children.as_ptr(), std::ptr::null_mut(), &IID_IDATAOBJECT, &mut data) >= 0
                && !data.is_null();
            if ok {
                set_drag_image(data, &paths[0], paths.len());
                let mut effect = 0u32;
                let hr = SHDoDragDrop(h, data, std::ptr::null_mut(), DROPEFFECT_COPY | DROPEFFECT_LINK, &mut effect);
                crate::perf::note(&format!("drag: ended {hr:#x}, effect {effect}"));
                // IUnknown::Release
                vcall::<unsafe extern "system" fn(*mut core::ffi::c_void) -> u32>(data as isize, 2)(data);
            }
            ILFree(folder);
            for p in full {
                ILFree(p);
            }
            ok
        }
    }

    /// Asks the running copy to show its window (it may be minimized or in the tray).
    pub fn signal_running_instance() {
        const ASFW_ANY: u32 = u32::MAX;
        #[link(name = "user32")]
        extern "system" {
            fn AllowSetForegroundWindow(pid: u32) -> i32;
        }
        unsafe {
            // This process was just started by the user, so it may hand focus to the running copy.
            AllowSetForegroundWindow(ASFW_ANY);
            PostMessageW(HWND_BROADCAST, show_message(), 0, 0);
        }
    }

    static PREV_WNDPROC: AtomicIsize = AtomicIsize::new(0);
    static ON_SESSION_END: std::sync::OnceLock<Box<dyn Fn() + Send + Sync>> = std::sync::OnceLock::new();

    /// Broadcast by the installer and uninstaller (installer/downtrail.iss) to close a running copy.
    fn quit_message() -> u32 {
        static MSG: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
        *MSG.get_or_init(|| unsafe { RegisterWindowMessageW(wide("ByteRush.Quit").as_ptr()) })
    }

    /// Posted to the main window so the tray tooltip is updated on the UI thread (the tray
    /// icon lives there), also while the window is in the tray and not drawing frames.
    fn tray_status_message() -> u32 {
        static MSG: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
        *MSG.get_or_init(|| unsafe { RegisterWindowMessageW(wide("ByteRush.TrayStatus").as_ptr()) })
    }

    static ON_TRAY_STATUS: std::sync::OnceLock<Box<dyn Fn() + Send + Sync>> = std::sync::OnceLock::new();

    /// Sets what runs on the UI thread after `post_tray_status`.
    pub fn on_tray_status(f: impl Fn() + Send + Sync + 'static) {
        let _ = ON_TRAY_STATUS.set(Box::new(f));
    }

    /// Asks the UI thread to apply a new tray status. Safe from any thread.
    pub fn post_tray_status() {
        if let Some(h) = main() {
            unsafe { PostMessageW(h, tray_status_message(), 0, 0) };
        }
    }

    /// Posted when the window is restored by something other than `show` while in the tray.
    fn tray_fix_message() -> u32 {
        static MSG: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
        *MSG.get_or_init(|| unsafe { RegisterWindowMessageW(wide("ByteRush.TrayFix").as_ptr()) })
    }

    /// Bumped when Windows reports a settings or colour change (accent colour included).
    static SETTINGS_GEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    static ACCENT: std::sync::Mutex<(u64, Option<[[u8; 4]; 8]>)> = std::sync::Mutex::new((0, None));

    /// Whether the copy in `dir` was installed for all users (the installer says so in the
    /// machine's part of the registry).
    pub fn installed_for_all_users(dir: &std::path::Path) -> bool {
        const KEY: &str = r"Microsoft\Windows\CurrentVersion\Uninstall\{8516E966-0233-4994-9DFF-8F6D7EFE10D9}_is1";
        let trim = |s: &str| s.trim_end_matches('\\').to_lowercase();
        let here = trim(&dir.to_string_lossy());
        [format!(r"SOFTWARE\{KEY}"), format!(r"SOFTWARE\WOW6432Node\{KEY}")].iter().any(|path| {
            winreg::RegKey::predef(winreg::enums::HKEY_LOCAL_MACHINE)
                .open_subkey(path)
                .and_then(|k| k.get_value::<String, _>("InstallLocation"))
                .is_ok_and(|at| trim(&at) == here)
        })
    }

    /// Windows' accent palette (8 shades, lightest first; index 3 is the accent itself), re-read
    /// after Windows reports a change.
    pub fn accent_palette() -> Option<[[u8; 4]; 8]> {
        let gen = SETTINGS_GEN.load(Ordering::Relaxed);
        let mut cache = ACCENT.lock().unwrap();
        if cache.0 != gen {
            let read = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER)
                .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Explorer\Accent")
                .and_then(|k| k.get_raw_value("AccentPalette"))
                .ok()
                .filter(|v| v.bytes.len() >= 32)
                .map(|v| std::array::from_fn(|i| [v.bytes[i * 4], v.bytes[i * 4 + 1], v.bytes[i * 4 + 2], v.bytes[i * 4 + 3]]));
            *cache = (gen, read);
        }
        cache.1
    }

    /// Whether a window placement (in points) is on a connected monitor, so a saved position
    /// from a monitor that has since been unplugged isn't restored off-screen.
    pub fn on_screen(x: f32, y: f32, w: f32, _h: f32) -> bool {
        #[repr(C)]
        struct Rc {
            l: i32,
            t: i32,
            r: i32,
            b: i32,
        }
        #[link(name = "user32")]
        extern "system" {
            fn MonitorFromRect(rc: *const Rc, flags: u32) -> isize;
            fn GetDpiForSystem() -> u32;
        }
        let scale = unsafe { GetDpiForSystem() } as f32 / 96.0;
        // The top strip of the window (where the title bar is) must be on some monitor.
        let rc = Rc { l: (x * scale) as i32, t: (y * scale) as i32, r: ((x + w) * scale) as i32, b: ((y + 40.0) * scale) as i32 };
        const MONITOR_DEFAULTTONULL: u32 = 0;
        unsafe { MonitorFromRect(&rc, MONITOR_DEFAULTTONULL) != 0 }
    }

    unsafe extern "system" fn session_wndproc(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> isize {
        const WM_SIZE: u32 = 0x0005;
        const WM_SYSCOLORCHANGE: u32 = 0x0015;
        const WM_SETTINGCHANGE: u32 = 0x001A;
        const WM_DWMCOLORIZATIONCOLORCHANGED: u32 = 0x0320;
        if matches!(msg, WM_SYSCOLORCHANGE | WM_SETTINGCHANGE | WM_DWMCOLORIZATIONCOLORCHANGED) {
            SETTINGS_GEN.fetch_add(1, Ordering::Relaxed);
        }
        const SIZE_MINIMIZED: usize = 1;
        if msg == WM_SIZE && wparam == SIZE_MINIMIZED {
            // Minimized or moved to the tray (which minimizes too): nothing is drawn now, so
            // let Windows page the idle memory out. It comes back when the window is opened.
            // After a moment, so the last frame and the tray switch are done first.
            std::thread::spawn(|| {
                std::thread::sleep(std::time::Duration::from_secs(2));
                if is_minimized() {
                    trim_memory();
                }
            });
        }
        if msg == WM_SIZE && wparam != SIZE_MINIMIZED && IN_TRAY.load(Ordering::Relaxed) {
            // Restored while Downtrail thinks it is in the tray, by something else: undoing Show
            // Desktop (Win+D), Task Manager, window tools. It would stay without a taskbar button
            // and ignore the close button, so finish the restore like `show` does. Posted, since
            // restyling the window in the middle of its own WM_SIZE is not safe.
            PostMessageW(hwnd, tray_fix_message(), 0, 0);
        }
        if msg == tray_fix_message() && msg != 0 {
            if IN_TRAY.load(Ordering::Relaxed) && !is_minimized() && is_visible() {
                show();
            }
            return 0;
        }
        const WM_CLIPBOARDUPDATE: u32 = 0x031D;
        if msg == WM_CLIPBOARDUPDATE {
            if let Some(f) = ON_CLIPBOARD.get() {
                f();
            }
            return 0;
        }
        if msg == tray_status_message() && msg != 0 {
            if let Some(f) = ON_TRAY_STATUS.get() {
                f();
            }
            return 0;
        }
        if msg == show_message() && msg != 0 {
            show();
            return 0;
        }
        if handle_command_messages(msg, wparam) {
            return 0;
        }
        if msg == quit_message() && msg != 0 {
            if let Some(f) = ON_SESSION_END.get() {
                f();
            }
            return 0;
        }
        match msg {
            // Agree to end the session; the work happens on WM_ENDSESSION.
            WM_QUERYENDSESSION => return 1,
            WM_ENDSESSION if wparam != 0 => {
                if let Some(f) = ON_SESSION_END.get() {
                    f();
                }
                return 0;
            }
            _ => {}
        }
        // With the app's own title bar the whole window is its client area, so a minimized
        // window reports 160 x 28 instead of the usual 0 x 0. The window library would resize
        // the picture to that and draw a tiny layout, which is then stretched across the window
        // on restore (a huge Add button). Report no size, as a standard window does.
        let lparam = if msg == WM_SIZE && wparam == SIZE_MINIMIZED { 0 } else { lparam };
        CallWindowProcW(PREV_WNDPROC.load(Ordering::Relaxed), hwnd, msg, wparam, lparam)
    }

    /// Hooks the main window's message handling:
    /// - runs `f` when Windows ends the session (shutdown, sign-out) or when an installer asks
    ///   the app to close through the Restart Manager. Neither goes through the normal close
    ///   request, so without this, state since the last periodic save would be lost.
    ///   `f` runs on the UI thread and is expected to exit the process. The installer's
    ///   "ByteRush.Quit" broadcast runs it too;
    /// - shows the window when a second launch calls `signal_running_instance`.
    pub fn on_session_end(f: impl Fn() + Send + Sync + 'static) {
        let Some(h) = main() else { return };
        if ON_SESSION_END.set(Box::new(f)).is_err() {
            return;
        }
        show_message();
        quit_message();
        tray_status_message();
        tray_fix_message();
        unsafe {
            let prev = SetWindowLongPtrW(h, GWLP_WNDPROC, session_wndproc as *const () as isize);
            PREV_WNDPROC.store(prev, Ordering::Relaxed);
        }
    }

    static CLOAKED: AtomicBool = AtomicBool::new(false);

    // raw-dylib: no import library needed (Rust's bundled MinGW libraries don't include dwmapi).
    #[link(name = "dwmapi", kind = "raw-dylib")]
    extern "system" {
        fn DwmSetWindowAttribute(hwnd: isize, attr: u32, value: *const core::ffi::c_void, size: u32) -> i32;
    }

    /// Cloaks the window: Windows keeps it "shown" but draws nothing for it. Used for a start in
    /// the tray, because eframe shows the window after its first frame (restoring it even if
    /// minimized); cloaked, that first show is invisible. `show` uncloaks.
    pub fn cloak(on: bool) {
        const DWMWA_CLOAK: u32 = 13;
        let Some(h) = main() else { return };
        let value: i32 = on as i32;
        let hr = unsafe { DwmSetWindowAttribute(h, DWMWA_CLOAK, &value as *const i32 as *const _, 4) };
        crate::perf::note(&format!("cloak({on}) -> hr {hr:#x}"));
        CLOAKED.store(on && hr >= 0, Ordering::Relaxed);
    }

    /// First half of a start in the tray, before eframe shows the window: cloaks it (its first
    /// show restores it even if minimized; cloaked, nothing is drawn) and gives it the tray
    /// style, because the taskbar decides on a button when a window is shown, cloaked or not.
    pub fn prepare_tray_start() {
        let Some(h) = main() else { return };
        cloak(true);
        unsafe {
            let ex = GetWindowLongPtrW(h, GWL_EXSTYLE);
            NORMAL_EX_STYLE.store(ex & !WS_EX_TOOLWINDOW, Ordering::Relaxed);
            SetWindowLongPtrW(h, GWL_EXSTYLE, (ex | WS_EX_TOOLWINDOW) & !WS_EX_APPWINDOW);
        }
    }

    /// Windows 11: rounded corners for the main window. Windows rounds framed windows by itself,
    /// but not the compact (frameless) one. DWM offers 8 px or 4 px; 8 px matches the app's
    /// panels and controls (6-12 px). Returns false where unsupported (Windows 10).
    pub fn round_corners() -> bool {
        const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
        const DWMWCP_ROUND: i32 = 2;
        let Some(h) = main() else { return false };
        let hr = unsafe { DwmSetWindowAttribute(h, DWMWA_WINDOW_CORNER_PREFERENCE, &DWMWCP_ROUND as *const i32 as *const _, 4) };
        hr >= 0
    }

    /// Windows 11: colour of the 1 px border Windows draws along the rounded window edge.
    pub fn set_border_color(r: u8, g: u8, b: u8) {
        const DWMWA_BORDER_COLOR: u32 = 34;
        let Some(h) = main() else { return };
        let colorref: u32 = r as u32 | (g as u32) << 8 | (b as u32) << 16;
        unsafe { DwmSetWindowAttribute(h, DWMWA_BORDER_COLOR, &colorref as *const u32 as *const _, 4) };
    }

    /// Second half of a start in the tray, after the app asked winit to minimize the window
    /// (winit tracks minimized itself and would otherwise restore it and reset its styles).
    /// Once the window is really minimized, gives it the tray style and lifts the cloak.
    /// Runs on its own thread because frames stop while the window is minimized.
    pub fn finish_tray_start() {
        std::thread::spawn(|| {
            let Some(h) = main() else { return };
            let tray_style = || unsafe { GetWindowLongPtrW(h, GWL_EXSTYLE) } & WS_EX_TOOLWINDOW != 0;
            let mut settled = 0;
            for _ in 0..100 {
                if is_minimized() {
                    if !IN_TRAY.load(Ordering::Relaxed) {
                        // Blocking: done before the checks below and before the cloak lifts.
                        to_tray_with(|h, cmd| unsafe { ShowWindow(h, cmd) });
                    } else if !tray_style() {
                        // winit re-applied its own styles; put the tray style back.
                        unsafe {
                            let ex = GetWindowLongPtrW(h, GWL_EXSTYLE);
                            SetWindowLongPtrW(h, GWL_EXSTYLE, (ex | WS_EX_TOOLWINDOW) & !WS_EX_APPWINDOW);
                        }
                    }
                    // Lift the cloak only once it has stayed in the tray for a few checks.
                    settled = if tray_style() && is_minimized() { settled + 1 } else { 0 };
                    if settled >= 4 {
                        break;
                    }
                }
                std::thread::sleep(std::time::Duration::from_millis(40));
            }
            if IN_TRAY.load(Ordering::Relaxed) {
                park_offscreen();
            }
            // Uncloak either way: minimized it shows nothing, and a window that somehow got
            // restored must not stay invisible.
            cloak(false);
        });
    }

    /// After a drag out of the window: the drag's input loop swallowed the left button's
    /// release, so post one (at the pointer) for the UI to see.
    pub fn post_mouse_release() {
        #[repr(C)]
        struct Pt {
            x: i32,
            y: i32,
        }
        #[link(name = "user32")]
        extern "system" {
            fn GetCursorPos(p: *mut Pt) -> i32;
            fn ScreenToClient(h: isize, p: *mut Pt) -> i32;
        }
        const WM_LBUTTONUP: u32 = 0x0202;
        let Some(h) = main() else { return };
        let mut p = Pt { x: 0, y: 0 };
        unsafe {
            GetCursorPos(&mut p);
            ScreenToClient(h, &mut p);
            let lparam = ((p.y as u16 as isize) << 16) | (p.x as u16 as isize);
            PostMessageW(h, WM_LBUTTONUP, 0, lparam);
        }
    }

    /// Whether Downtrail's window is the active (foreground) window.
    /// Asks Windows to page out this process's idle memory (the working set). Task Manager's
    /// "Memory" drops; pages fault back in when used.
    pub fn trim_memory() {
        #[link(name = "kernel32")]
        extern "system" {
            fn GetCurrentProcess() -> isize;
            fn SetProcessWorkingSetSize(process: isize, min: usize, max: usize) -> i32;
        }
        unsafe {
            SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
        }
    }

    /// Free space (bytes available to this user) on the drive holding `path`, or its nearest
    /// existing parent.
    pub fn disk_free(path: &std::path::Path) -> Option<u64> {
        use std::os::windows::ffi::OsStrExt;
        #[link(name = "kernel32")]
        extern "system" {
            fn GetDiskFreeSpaceExW(dir: *const u16, avail: *mut u64, total: *mut u64, free: *mut u64) -> i32;
        }
        let dir = path.ancestors().find(|p| p.exists())?;
        let wide: Vec<u16> = dir.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
        let (mut avail, mut total, mut free) = (0u64, 0u64, 0u64);
        (unsafe { GetDiskFreeSpaceExW(wide.as_ptr(), &mut avail, &mut total, &mut free) } != 0).then_some(avail)
    }

    /// Windows' "Animation effects" is off (Settings > Accessibility > Visual effects), the
    /// desktop's reduced-motion preference. False when unknown.
    pub fn animations_off() -> bool {
        const SPI_GETCLIENTAREAANIMATION: u32 = 0x1042;
        #[link(name = "user32")]
        extern "system" {
            fn SystemParametersInfoW(action: u32, param: u32, out: *mut core::ffi::c_void, win_ini: u32) -> i32;
        }
        let mut on: i32 = 1;
        unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, &mut on as *mut i32 as *mut _, 0) != 0 && on == 0 }
    }

    /// Whether a Shift key is down right now.
    pub fn shift_held() -> bool {
        const VK_SHIFT: i32 = 0x10;
        #[link(name = "user32")]
        extern "system" {
            fn GetAsyncKeyState(key: i32) -> i16;
        }
        unsafe { GetAsyncKeyState(VK_SHIFT) < 0 }
    }

    /// The colours of the Windows contrast theme that is on, if one is (Settings > Accessibility
    /// > Contrast themes). `[window, window text, hyperlink, highlight, highlighted text]`.
    pub fn contrast_colors() -> Option<[[u8; 3]; 5]> {
        #[repr(C)]
        struct HighContrast {
            size: u32,
            flags: u32,
            scheme: *mut u16,
        }
        const SPI_GETHIGHCONTRAST: u32 = 0x42;
        const HCF_HIGHCONTRASTON: u32 = 1;
        #[link(name = "user32")]
        extern "system" {
            fn SystemParametersInfoW(action: u32, param: u32, out: *mut core::ffi::c_void, win_ini: u32) -> i32;
            fn GetSysColor(index: i32) -> u32;
        }
        // Debug builds can try a theme's colours without changing the desktop's.
        #[cfg(debug_assertions)]
        if let Ok(list) = std::env::var("BYTERUSH_CONTRAST") {
            let c: Vec<[u8; 3]> = list
                .split(',')
                .filter_map(|h| u32::from_str_radix(h.trim(), 16).ok())
                .map(|v| [(v >> 16) as u8, (v >> 8) as u8, v as u8])
                .collect();
            return c.try_into().ok();
        }
        let size = std::mem::size_of::<HighContrast>() as u32;
        let mut hc = HighContrast { size, flags: 0, scheme: std::ptr::null_mut() };
        let read = unsafe { SystemParametersInfoW(SPI_GETHIGHCONTRAST, size, &mut hc as *mut HighContrast as *mut _, 0) };
        if read == 0 || hc.flags & HCF_HIGHCONTRASTON == 0 {
            return None;
        }
        // COLOR_WINDOW, COLOR_WINDOWTEXT, COLOR_HOTLIGHT, COLOR_HIGHLIGHT, COLOR_HIGHLIGHTTEXT.
        // A COLORREF is 0x00BBGGRR.
        Some([5, 8, 26, 13, 14].map(|i| {
            let v = unsafe { GetSysColor(i) };
            [v as u8, (v >> 8) as u8, (v >> 16) as u8]
        }))
    }

    /// Keeps Windows from sleeping on its own (the display may still turn off), or lets it again.
    /// A power request, so `powercfg /requests` names Downtrail, and Windows drops it when the app exits.
    pub fn keep_awake(on: bool) {
        static REQUEST: AtomicIsize = AtomicIsize::new(0);
        static HELD: AtomicBool = AtomicBool::new(false);
        const POWER_REQUEST_SYSTEM_REQUIRED: i32 = 1;
        const POWER_REQUEST_CONTEXT_SIMPLE_STRING: u32 = 1;
        #[repr(C)]
        struct ReasonContext {
            version: u32,
            flags: u32,
            reason: *const u16,
            // The rest of the union (the detailed, localized form).
            _detailed: [usize; 2],
        }
        #[link(name = "kernel32")]
        extern "system" {
            fn PowerCreateRequest(context: *const ReasonContext) -> isize;
            fn PowerSetRequest(request: isize, kind: i32) -> i32;
            fn PowerClearRequest(request: isize, kind: i32) -> i32;
        }
        if HELD.load(Ordering::Relaxed) == on {
            return;
        }
        let mut request = REQUEST.load(Ordering::Relaxed);
        if request == 0 {
            if !on {
                return;
            }
            let reason: Vec<u16> = "Downtrail is downloading".encode_utf16().chain([0]).collect();
            let context = ReasonContext { version: 0, flags: POWER_REQUEST_CONTEXT_SIMPLE_STRING, reason: reason.as_ptr(), _detailed: [0; 2] };
            request = unsafe { PowerCreateRequest(&context) };
            // INVALID_HANDLE_VALUE (-1) or null: no request, nothing to hold.
            if request == 0 || request == -1 {
                return;
            }
            REQUEST.store(request, Ordering::Relaxed);
        }
        let done = unsafe {
            if on {
                PowerSetRequest(request, POWER_REQUEST_SYSTEM_REQUIRED)
            } else {
                PowerClearRequest(request, POWER_REQUEST_SYSTEM_REQUIRED)
            }
        };
        if done != 0 {
            HELD.store(on, Ordering::Relaxed);
        }
    }

    /// Running on battery power (a laptop unplugged). False on desktops and when unknown.
    pub fn on_battery() -> bool {
        #[repr(C)]
        #[derive(Default)]
        struct PowerStatus {
            ac_line: u8,
            battery_flag: u8,
            percent: u8,
            status_flag: u8,
            life: u32,
            full_life: u32,
        }
        #[link(name = "kernel32")]
        extern "system" {
            fn GetSystemPowerStatus(s: *mut PowerStatus) -> i32;
        }
        let mut st = PowerStatus::default();
        unsafe { GetSystemPowerStatus(&mut st) != 0 && st.ac_line == 0 }
    }

    /// Puts a program Downtrail started (yt-dlp) into a job that ends it, and everything it
    /// started in turn (ffmpeg, a JavaScript runtime), if Downtrail closes or crashes.
    pub fn end_with_us(child: &std::process::Child) {
        use std::sync::atomic::{AtomicIsize, Ordering};
        static JOB: AtomicIsize = AtomicIsize::new(0);
        let mut job = JOB.load(Ordering::Relaxed);
        if job == 0 {
            job = kill_on_close_job();
            JOB.store(job, Ordering::Relaxed);
        }
        assign(job, child);
    }

    /// A program and everything it starts: all of it ends when this is dropped. Ending yt-dlp
    /// alone would leave an ffmpeg it started running (pause, cancel, a lookup timing out).
    pub struct Tree(isize);

    impl Tree {
        pub fn of(child: &std::process::Child) -> Self {
            let job = kill_on_close_job();
            assign(job, child);
            Tree(job)
        }
    }

    impl Drop for Tree {
        fn drop(&mut self) {
            #[link(name = "kernel32")]
            extern "system" {
                fn CloseHandle(handle: isize) -> i32;
            }
            if self.0 != 0 {
                unsafe { CloseHandle(self.0) };
            }
        }
    }

    fn assign(job: isize, child: &std::process::Child) {
        use std::os::windows::io::AsRawHandle;
        #[link(name = "kernel32")]
        extern "system" {
            fn AssignProcessToJobObject(job: isize, process: isize) -> i32;
        }
        if job != 0 {
            unsafe { AssignProcessToJobObject(job, child.as_raw_handle() as isize) };
        }
    }

    /// A job object that ends its processes when its last handle closes; 0 if Windows won't.
    fn kill_on_close_job() -> isize {
        #[repr(C)]
        #[derive(Default)]
        struct BasicLimits {
            per_process_user_time: i64,
            per_job_user_time: i64,
            flags: u32,
            min_working_set: usize,
            max_working_set: usize,
            active_process_limit: u32,
            affinity: usize,
            priority_class: u32,
            scheduling_class: u32,
        }
        #[repr(C)]
        #[derive(Default)]
        struct ExtendedLimits {
            basic: BasicLimits,
            io: [u64; 6],
            process_memory_limit: usize,
            job_memory_limit: usize,
            peak_process_memory: usize,
            peak_job_memory: usize,
        }
        #[link(name = "kernel32")]
        extern "system" {
            fn CreateJobObjectW(attrs: *const core::ffi::c_void, name: *const u16) -> isize;
            fn SetInformationJobObject(job: isize, class: i32, info: *const core::ffi::c_void, len: u32) -> i32;
        }
        const KILL_ON_JOB_CLOSE: u32 = 0x2000;
        const EXTENDED_LIMIT_INFORMATION: i32 = 9;
        unsafe {
            let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
            if job != 0 {
                let mut info = ExtendedLimits::default();
                info.basic.flags = KILL_ON_JOB_CLOSE;
                SetInformationJobObject(job, EXTENDED_LIMIT_INFORMATION, &info as *const _ as *const core::ffi::c_void, std::mem::size_of::<ExtendedLimits>() as u32);
            }
            job
        }
    }

    /// The internet connection is metered (a phone hotspot, or set as metered in Windows), via
    /// the Network List Manager's cost. False when unknown.
    pub fn is_metered() -> bool {
        const CLSID_NETWORK_LIST_MANAGER: Guid = Guid(0xDCB0_0C01, 0x570F, 0x4A9B, [0x8D, 0x69, 0x19, 0x9F, 0xDB, 0xA5, 0x72, 0x3B]);
        const IID_INETWORK_COST_MANAGER: Guid = Guid(0xDCB0_0008, 0x570F, 0x4A9B, [0x8D, 0x69, 0x19, 0x9F, 0xDB, 0xA5, 0x72, 0x3B]);
        // NLM_CONNECTION_COST: FIXED | VARIABLE | OVERDATALIMIT | ROAMING
        const METERED: u32 = 0x2 | 0x4 | 0x1_0000 | 0x4_0000;
        #[link(name = "ole32")]
        extern "system" {
            fn CoInitializeEx(reserved: *mut core::ffi::c_void, flags: u32) -> i32;
        }
        unsafe {
            // This runs on worker threads; the multithreaded apartment is fine (repeat-safe).
            CoInitializeEx(std::ptr::null_mut(), 0);
            let mut obj: *mut core::ffi::c_void = std::ptr::null_mut();
            const CLSCTX_ALL: u32 = 0x17;
            if CoCreateInstance(&CLSID_NETWORK_LIST_MANAGER, std::ptr::null_mut(), CLSCTX_ALL, &IID_INETWORK_COST_MANAGER, &mut obj) < 0 || obj.is_null() {
                return false;
            }
            let o = obj as isize;
            let mut cost = 0u32;
            // INetworkCostManager::GetCost = 3 (after IUnknown).
            let hr = vcall::<unsafe extern "system" fn(isize, *mut u32, *const core::ffi::c_void) -> i32>(o, 3)(o, &mut cost, std::ptr::null());
            vcall::<unsafe extern "system" fn(isize) -> u32>(o, 2)(o); // Release
            hr >= 0 && cost & METERED != 0
        }
    }

    /// A game, video or presentation has the whole screen (what Windows holds notifications
    /// back for).
    pub fn is_fullscreen() -> bool {
        #[link(name = "shell32")]
        extern "system" {
            fn SHQueryUserNotificationState(state: *mut i32) -> i32;
        }
        let mut state = 0;
        // 2: a full-screen program, 3: a full-screen game, 4: presentation mode.
        unsafe { SHQueryUserNotificationState(&mut state) == 0 && (2..=4).contains(&state) }
    }

    pub fn is_foreground() -> bool {
        #[link(name = "user32")]
        extern "system" {
            fn GetForegroundWindow() -> isize;
        }
        main().is_some_and(|h| unsafe { GetForegroundWindow() } == h)
    }

    /// Whether the main window is currently shown (eframe shows it after the first paint).
    pub fn is_visible() -> bool {
        #[link(name = "user32")]
        extern "system" {
            fn IsWindowVisible(hwnd: isize) -> i32;
        }
        main().is_some_and(|h| unsafe { IsWindowVisible(h) } != 0)
    }

    /// Brings the window back (from the tray or from minimized) and focuses it.
    /// Safe to call from any thread.
    pub fn show() {
        let Some(h) = main() else { return };
        if CLOAKED.load(Ordering::Relaxed) {
            cloak(false);
        }
        unsafe {
            if IN_TRAY.swap(false, Ordering::Relaxed) {
                ShowWindowAsync(h, SW_HIDE);
                SetWindowLongPtrW(h, GWL_EXSTYLE, NORMAL_EX_STYLE.load(Ordering::Relaxed));
                ShowWindowAsync(h, SW_SHOW);
            }
            ShowWindowAsync(h, SW_RESTORE);
            SetForegroundWindow(h);
        }
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn set_main_window(_: isize) {}
    pub fn run_elevated(_program: &str, _args: &str) {}
    pub fn main_window() -> Option<isize> {
        None
    }
    pub fn installed_for_all_users(_dir: &std::path::Path) -> bool {
        false
    }

    pub fn accent_palette() -> Option<[[u8; 4]; 8]> {
        None
    }
    pub fn on_clipboard_change(_: impl Fn() + Send + Sync + 'static) {}
    pub fn set_hotkey(_: bool) -> bool {
        true
    }
    pub fn windows_version() -> String {
        String::new()
    }
    pub fn trim_memory() {}
    pub fn disk_free(_path: &std::path::Path) -> Option<u64> {
        None
    }
    pub fn set_taskbar_badge(_n: usize) {}
    pub fn animations_off() -> bool {
        false
    }
    pub fn shift_held() -> bool {
        false
    }
    pub fn contrast_colors() -> Option<[[u8; 3]; 5]> {
        None
    }
    pub fn keep_awake(_on: bool) {}
    pub fn on_battery() -> bool {
        false
    }
    pub fn is_metered() -> bool {
        false
    }
    pub fn is_fullscreen() -> bool {
        false
    }
    pub fn is_foreground() -> bool {
        true
    }
    pub fn post_mouse_release() {}
    pub fn clipboard_sequence() -> u32 {
        0
    }
    pub fn from_oem(bytes: &[u8]) -> String {
        String::from_utf8_lossy(bytes).into_owned()
    }
    pub fn clipboard_text() -> Option<String> {
        None
    }
    pub fn drag_files_out(_: &[std::path::PathBuf]) -> bool {
        false
    }
    pub fn open_with(_: &std::path::Path) {}
    pub mod command {
        pub const NEW: u32 = 1;
        pub const PASTE: u32 = 2;
        pub const OPEN_FOLDER: u32 = 3;
        pub const PAUSE_ALL: u32 = 4;
        pub const RESUME_ALL: u32 = 5;
    }
    pub fn on_command(_: impl Fn(u32) + Send + Sync + 'static) {}
    pub fn send_command(_: u32) -> bool {
        false
    }
    pub fn set_thumb_buttons(_: bool, _: bool, _: (&str, &str), _: u64) {}
    pub fn set_jump_list(_: &[(String, &str)]) {}
    pub fn jump_list_for(_: &str, _: &[(String, &str)]) -> Result<(), (&'static str, i32)> {
        Ok(())
    }
    pub fn file_icon(_: &std::path::Path, _: bool) -> Option<(usize, usize, Vec<u8>)> {
        None
    }
    pub fn on_screen(_x: f32, _y: f32, _w: f32, _h: f32) -> bool {
        true
    }
    pub fn available() -> bool {
        false
    }
    pub fn is_minimized() -> bool {
        false
    }
    pub fn in_tray() -> bool {
        false
    }
    pub fn to_tray() {}
    pub fn show() {}
    pub fn on_session_end(_: impl Fn() + Send + Sync + 'static) {}
    pub fn claim_single_instance() -> bool {
        true
    }
    pub fn signal_running_instance() {}
    pub fn request_quit() -> bool {
        false
    }
    pub fn cloak(_: bool) {}
    pub fn finish_tray_start() {}
    pub fn round_corners() -> bool {
        false
    }
    pub fn set_border_color(_: u8, _: u8, _: u8) {}
    pub fn prepare_tray_start() {}
    pub fn is_visible() -> bool {
        true
    }
    pub fn end_with_us(_: &std::process::Child) {}
    pub struct Tree;
    impl Tree {
        pub fn of(_: &std::process::Child) -> Self {
            Tree
        }
    }
}

pub use imp::*;

/// File types whose own signature Windows can check.
pub fn can_be_signed(path: &std::path::Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| ["exe", "msi", "msix", "appx", "dll"].iter().any(|x| e.eq_ignore_ascii_case(x)))
}

/// The signature inside `path` (WinVerifyTrust). Revocation is checked from what Windows has
/// cached only, so nothing goes online. None when Windows couldn't read the file.
/// Catalog signatures (Windows' own files) aren't looked up: downloads carry their own.
#[cfg(windows)]
pub fn file_signature(path: &std::path::Path) -> Option<crate::model::Signature> {
    use crate::model::Signature;
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStrExt;
    #[repr(C)]
    struct Guid(u32, u16, u16, [u8; 8]);
    #[repr(C)]
    struct FileInfo {
        size: u32,
        path: *const u16,
        file: isize,
        known_subject: *const Guid,
    }
    #[repr(C)]
    struct TrustData {
        size: u32,
        policy: *mut c_void,
        sip: *mut c_void,
        ui: u32,
        revocation: u32,
        union_choice: u32,
        file: *const FileInfo,
        state_action: u32,
        state: isize,
        url: *const u16,
        flags: u32,
        context: u32,
        settings: *mut c_void,
    }
    #[repr(C)]
    struct ProvCert {
        size: u32,
        cert: *const c_void,
    }
    #[repr(C)]
    struct ProvSigner {
        size: u32,
        verify_as_of: [u32; 2],
        certs: u32,
        chain: *const ProvCert,
    }
    #[link(name = "wintrust")]
    extern "system" {
        fn WinVerifyTrust(hwnd: isize, action: *const Guid, data: *mut TrustData) -> i32;
        fn WTHelperProvDataFromStateData(state: isize) -> *mut c_void;
        fn WTHelperGetProvSignerFromChain(data: *mut c_void, signer: u32, counter: i32, counter_index: u32) -> *const ProvSigner;
    }
    #[link(name = "crypt32")]
    extern "system" {
        fn CertGetNameStringW(cert: *const c_void, kind: u32, flags: u32, para: *const c_void, out: *mut u16, len: u32) -> u32;
    }
    const NO_SIGNATURE: i32 = 0x800B0100u32 as i32;
    const BAD_DIGEST: i32 = 0x80096010u32 as i32;
    const SUBJECT_UNKNOWN: i32 = 0x800B0003u32 as i32;
    const PROVIDER_UNKNOWN: i32 = 0x800B0001u32 as i32;
    // WINTRUST_ACTION_GENERIC_VERIFY_V2
    let action = Guid(0x00AAC56B, 0xCD44, 0x11D0, [0x8C, 0xC2, 0x00, 0xC0, 0x4F, 0xC2, 0x95, 0xEE]);
    if !path.is_file() {
        return None;
    }
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    let info = FileInfo { size: std::mem::size_of::<FileInfo>() as u32, path: wide.as_ptr(), file: 0, known_subject: std::ptr::null() };
    let mut data = TrustData {
        size: std::mem::size_of::<TrustData>() as u32,
        policy: std::ptr::null_mut(),
        sip: std::ptr::null_mut(),
        ui: 2,         // no windows
        revocation: 0, // none beyond the flags
        union_choice: 1, // a file
        file: &info,
        state_action: 1, // verify, and keep the state to read the signer
        state: 0,
        url: std::ptr::null(),
        flags: 0x1000 | 0x10, // cached URLs only, no revocation download
        context: 0,
        settings: std::ptr::null_mut(),
    };
    // SAFETY: the structs match wintrust.h and outlive the calls; the state is closed below.
    unsafe {
        let result = WinVerifyTrust(-1, &action, &mut data);
        let mut name = None;
        if data.state != 0 {
            let prov = WTHelperProvDataFromStateData(data.state);
            if !prov.is_null() {
                let signer = WTHelperGetProvSignerFromChain(prov, 0, 0, 0);
                if !signer.is_null() && (*signer).certs > 0 && !(*signer).chain.is_null() {
                    let cert = (*(*signer).chain).cert;
                    let mut buf = [0u16; 256];
                    let n = CertGetNameStringW(cert, 4, 0, std::ptr::null(), buf.as_mut_ptr(), buf.len() as u32);
                    if n > 1 {
                        name = Some(String::from_utf16_lossy(&buf[..n as usize - 1]));
                    }
                }
            }
        }
        data.state_action = 2; // close
        WinVerifyTrust(-1, &action, &mut data);
        match result {
            0 => Some(Signature::Signed(name.unwrap_or_default())),
            BAD_DIGEST => Some(Signature::Broken),
            NO_SIGNATURE | SUBJECT_UNKNOWN | PROVIDER_UNKNOWN => Some(Signature::Unsigned),
            _ => name.map(Signature::Untrusted),
        }
    }
}

#[cfg(not(windows))]
pub fn file_signature(_path: &std::path::Path) -> Option<crate::model::Signature> {
    None
}

/// The product a program or Windows Installer package says it installs.
#[cfg(windows)]
pub fn product_name(path: &std::path::Path) -> Option<String> {
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "version")]
    extern "system" {
        fn GetFileVersionInfoSizeW(path: *const u16, handle: *mut u32) -> u32;
        fn GetFileVersionInfoW(path: *const u16, handle: u32, len: u32, data: *mut c_void) -> i32;
        fn VerQueryValueW(block: *const c_void, sub: *const u16, value: *mut *const c_void, len: *mut u32) -> i32;
    }
    #[link(name = "msi")]
    extern "system" {
        fn MsiOpenPackageExW(path: *const u16, options: u32, handle: *mut u32) -> u32;
        fn MsiGetProductPropertyW(product: u32, property: *const u16, value: *mut u16, len: *mut u32) -> u32;
        fn MsiCloseHandle(handle: u32) -> u32;
    }
    let wide = |s: &str| -> Vec<u16> { s.encode_utf16().chain(Some(0)).collect() };
    let file: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    let text = |units: &[u16]| {
        let end = units.iter().position(|&c| c == 0).unwrap_or(units.len());
        Some(String::from_utf16_lossy(&units[..end]).trim().to_string()).filter(|s| !s.is_empty())
    };
    if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("msi")) {
        let mut handle = 0u32;
        // SAFETY: the strings are NUL-terminated; the handle is closed. Option 1 reads the
        // package alone, without touching what is installed.
        unsafe {
            if MsiOpenPackageExW(file.as_ptr(), 1, &mut handle) != 0 {
                return None;
            }
            let mut buf = [0u16; 256];
            let mut len = buf.len() as u32;
            let ok = MsiGetProductPropertyW(handle, wide("ProductName").as_ptr(), buf.as_mut_ptr(), &mut len) == 0;
            MsiCloseHandle(handle);
            return ok.then(|| text(&buf)).flatten();
        }
    }
    // SAFETY: the block is as long as Windows asked for; the values point into it.
    unsafe {
        let mut ignored = 0u32;
        let size = GetFileVersionInfoSizeW(file.as_ptr(), &mut ignored);
        if size == 0 {
            return None;
        }
        let mut block = vec![0u8; size as usize];
        if GetFileVersionInfoW(file.as_ptr(), 0, size, block.as_mut_ptr().cast()) == 0 {
            return None;
        }
        let query = |sub: &str| {
            let mut value = std::ptr::null();
            let mut len = 0u32;
            (VerQueryValueW(block.as_ptr().cast(), wide(sub).as_ptr(), &mut value, &mut len) != 0 && len > 0).then_some((value, len))
        };
        // The strings are kept per language and code page: use the first the file lists.
        let (lang, len) = query("\\VarFileInfo\\Translation")?;
        if len < 4 {
            return None;
        }
        let lang = std::slice::from_raw_parts(lang.cast::<u16>(), 2);
        let (name, len) = query(&format!("\\StringFileInfo\\{:04x}{:04x}\\ProductName", lang[0], lang[1]))?;
        text(std::slice::from_raw_parts(name.cast::<u16>(), len as usize))
    }
}

/// The installed programs as (name, version), from the uninstall registry keys.
#[cfg(windows)]
pub fn installed_programs() -> Vec<(String, String)> {
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
    use winreg::RegKey;
    let mut out = Vec::new();
    for (root, path) in [
        (HKEY_LOCAL_MACHINE, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall"),
        (HKEY_LOCAL_MACHINE, r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall"),
        (HKEY_CURRENT_USER, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall"),
    ] {
        let Ok(key) = RegKey::predef(root).open_subkey(path) else { continue };
        for sub in key.enum_keys().flatten() {
            let Ok(app) = key.open_subkey(sub) else { continue };
            let Ok(name) = app.get_value::<String, _>("DisplayName") else { continue };
            out.push((name, app.get_value::<String, _>("DisplayVersion").unwrap_or_default()));
        }
    }
    out
}

#[cfg(not(windows))]
pub fn product_name(_path: &std::path::Path) -> Option<String> {
    None
}

#[cfg(not(windows))]
pub fn installed_programs() -> Vec<(String, String)> {
    Vec::new()
}

/// Bytes received by the network adapters that are real hardware and up, since Windows started.
#[cfg(windows)]
pub fn net_received() -> Option<u64> {
    // MIB_IF_TABLE2: a count, then rows of MIB_IF_ROW2, read here at the offsets of the
    // fields needed (the row is 1352 bytes on every architecture).
    const ROW: usize = 1352;
    const FLAGS: usize = 1152;
    const OPER_STATUS: usize = 1156;
    const IN_OCTETS: usize = 1208;
    #[link(name = "iphlpapi")]
    extern "system" {
        fn GetIfTable2(table: *mut *mut u8) -> u32;
        fn FreeMibTable(table: *mut u8);
    }
    let mut table = std::ptr::null_mut();
    // SAFETY: on success the call hands back a table that is freed below; reads stay within
    // its `count` rows.
    unsafe {
        if GetIfTable2(&mut table) != 0 || table.is_null() {
            return None;
        }
        let count = table.cast::<u32>().read() as usize;
        let mut sum = 0u64;
        for i in 0..count {
            let row = table.add(8 + i * ROW);
            let flags = row.add(FLAGS).read();
            // Hardware interfaces only: filter layers and virtual adapters would count the
            // same bytes again.
            let hardware = flags & 1 != 0 && flags & 2 == 0;
            if hardware && row.add(OPER_STATUS).cast::<u32>().read_unaligned() == 1 {
                sum = sum.wrapping_add(row.add(IN_OCTETS).cast::<u64>().read_unaligned());
            }
        }
        FreeMibTable(table);
        Some(sum)
    }
}

#[cfg(not(windows))]
pub fn net_received() -> Option<u64> {
    None
}

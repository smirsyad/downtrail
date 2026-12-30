//! Windows desktop notifications (toasts) for finished, failed and queue events while
//! Downtrail isn't in front.
//!
//! Toasts need an AppUserModelID. Downtrail ships as a plain .exe without an installer, so
//! `init` registers its ID for the current user (HKCU\Software\Classes\AppUserModelId), with a
//! display name and icon. That is how Microsoft's toolkit handles unpackaged apps, and it makes
//! toasts show "Downtrail" and its logo instead of a generic source.

pub const APP_ID: &str = "ByteRush.DownloadManager";

#[cfg(windows)]
mod imp {
    use super::{Kind, APP_ID};
    use std::path::PathBuf;

    #[link(name = "shell32")]
    extern "system" {
        fn SetCurrentProcessExplicitAppUserModelID(app_id: *const u16) -> i32;
    }

    fn icon_path() -> Option<PathBuf> {
        let dir = directories::ProjectDirs::from("app", "Downtrail", "Downtrail")?.data_dir().to_path_buf();
        std::fs::create_dir_all(&dir).ok()?;
        Some(dir.join("notification-icon.png"))
    }

    /// Downtrail plays a sound of its own for what is being shown.
    static OWN_SOUND: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

    /// Set before showing a notification: Windows' own are silent while ours is on.
    pub fn own_sound(on: bool) {
        OWN_SOUND.store(on, std::sync::atomic::Ordering::Relaxed);
    }

    fn windows_sound() -> Option<tauri_winrt_notification::Sound> {
        (!OWN_SOUND.load(std::sync::atomic::Ordering::Relaxed)).then_some(tauri_winrt_notification::Sound::Default)
    }

    /// Registers the app ID (name + icon) and adopts it for this process. Call before the
    /// window is created so the taskbar button uses the same identity.
    pub fn init() {
        let icon = icon_path();
        if let Some(path) = &icon {
            let bytes = include_bytes!("../assets/icon-256.png");
            if std::fs::metadata(path).map(|m| m.len() != bytes.len() as u64).unwrap_or(true) {
                let _ = std::fs::write(path, bytes);
            }
        }
        let hkcu = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER);
        if let Ok((key, _)) = hkcu.create_subkey(format!(r"Software\Classes\AppUserModelId\{APP_ID}")) {
            let _ = key.set_value("DisplayName", &"Downtrail");
            if let Some(path) = &icon {
                let _ = key.set_value("IconUri", &path.display().to_string());
            }
        }
        let wide: Vec<u16> = APP_ID.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe { SetCurrentProcessExplicitAppUserModelID(wide.as_ptr()) };
    }

    /// Shows a notification: Downtrail's own card at the bottom right of the desktop, or
    /// Windows' when Windows isn't taking them now. Clicking it brings the window back.
    pub fn show(kind: Kind, title: String, body: String) {
        show_with(kind, title, body, None);
    }

    /// Like `show`, staying for `seconds` (Windows' notification stays in its list anyway).
    pub fn show_lasting(kind: Kind, title: String, body: String, seconds: f32) {
        if crate::popup::available() {
            crate::popup::show(crate::popup::Popup { kind, title, detail: body, buttons: Vec::new(), on_click: Box::new(crate::win32::show), life: Some(seconds), group: None });
            return;
        }
        show(kind, title, body);
    }

    /// A failed download, with a Retry button. A click elsewhere selects it in the list.
    pub fn show_failed(title: String, body: String, button: String, id: u64, retry: impl Fn() + Send + Sync + 'static) {
        if crate::popup::available() {
            let buttons: Vec<(String, crate::popup::Act)> = vec![(button, Box::new(retry))];
            crate::popup::show(crate::popup::Popup { kind: Kind::Error, title, detail: body, buttons, on_click: Box::new(move || super::select(id)), life: None, group: None });
            return;
        }
        let sound = windows_sound();
        std::thread::spawn(move || {
            use tauri_winrt_notification::Toast;
            let shown = Toast::new(APP_ID)
                .title(&title)
                .text1(&body)
                .sound(sound)
                .add_button(&button, "retry")
                .on_activated(move |action| {
                    match action.as_deref() {
                        Some("retry") => retry(),
                        _ => super::select(id),
                    }
                    Ok(())
                })
                .show();
            if shown.is_ok() {
                std::thread::sleep(std::time::Duration::from_secs(25));
            }
        });
    }

    /// Like `show`, with "Open" and "Show in folder" buttons for a finished file. While such a
    /// card is up, the next file joins it: `many` words the count.
    pub fn show_with(kind: Kind, title: String, body: String, file: Option<super::FileButtons>) {
        if crate::popup::available() {
            let group = file.is_some().then(|| {
                let title = title.clone();
                crate::popup::Group {
                    name: "finished",
                    many: Box::new(move |n| crate::popup::Popup {
                        kind,
                        title,
                        detail: crate::i18n::trf("toast.finished_n", &[("n", &n)]),
                        buttons: Vec::new(),
                        on_click: Box::new(crate::win32::show),
                        life: None,
                        group: None,
                    }),
                }
            });
            let mut buttons: Vec<(String, crate::popup::Act)> = Vec::new();
            let on_click: crate::popup::Act = match file.as_ref().map(|f| f.id) {
                Some(id) => Box::new(move || super::select(id)),
                None => Box::new(crate::win32::show),
            };
            if let Some(f) = file {
                let path = f.path.clone();
                buttons.push((f.open, Box::new(move || {
                    let _ = open::that(path);
                })));
                buttons.push((f.folder, Box::new(move || crate::util::reveal_in_folder(&f.path))));
            }
            crate::popup::show(crate::popup::Popup { kind, title, detail: body, buttons, on_click, life: None, group });
            return;
        }
        // The Windows notification.
        let sound = windows_sound();
        std::thread::spawn(move || {
            use tauri_winrt_notification::Toast;
            let mut toast = Toast::new(APP_ID).title(&title).text1(&body).sound(sound);
            let path = file.as_ref().map(|f| f.path.clone());
            let id = file.as_ref().map(|f| f.id);
            if let Some(f) = &file {
                toast = toast.add_button(&f.open, "open").add_button(&f.folder, "folder");
            }
            let shown = toast
                .on_activated(move |action| {
                    match (action.as_deref(), &path) {
                        (Some("open"), Some(p)) => {
                            let _ = open::that(p);
                        }
                        (Some("folder"), Some(p)) => crate::util::reveal_in_folder(p),
                        // The notification itself: bring the window back, on that download.
                        _ => match id {
                            Some(id) => super::select(id),
                            None => crate::win32::show(),
                        },
                    }
                    Ok(())
                })
                .show();
            if shown.is_ok() {
                // Keep the toast object (and its click handler) alive while it is on screen.
                std::thread::sleep(std::time::Duration::from_secs(25));
            }
        });
    }
}

/// Links a "Download with Downtrail?" notification was clicked for, waiting for the app.
static OFFER: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
static OFFER_WAKE: std::sync::OnceLock<Box<dyn Fn() + Send + Sync>> = std::sync::OnceLock::new();

/// How the app is woken when an offer is accepted.
pub fn set_offer_wake(f: impl Fn() + Send + Sync + 'static) {
    let _ = OFFER_WAKE.set(Box::new(f));
}

/// Links from an accepted offer, once.
pub fn take_offer() -> Option<String> {
    OFFER.lock().unwrap().take()
}

/// The download whose notification was clicked, waiting for the app.
static SELECT: std::sync::Mutex<Option<u64>> = std::sync::Mutex::new(None);

/// Brings the window forward with this download selected.
pub fn select(id: u64) {
    *SELECT.lock().unwrap() = Some(id);
    crate::win32::show();
    if let Some(f) = OFFER_WAKE.get() {
        f();
    }
}

pub fn take_select() -> Option<u64> {
    SELECT.lock().unwrap().take()
}

#[cfg(windows)]
/// Offers to download copied links: clicking the notification or its button brings Downtrail
/// forward with the links in the New download dialog.
pub fn show_offer(title: String, body: String, button: String, links: String) {
    let accept = |links: String| {
        *OFFER.lock().unwrap() = Some(links);
        crate::win32::show();
        if let Some(f) = OFFER_WAKE.get() {
            f();
        }
    };
    if crate::popup::available() {
        let (a, b) = (links.clone(), links);
        crate::popup::show(crate::popup::Popup {
            kind: Kind::Info,
            title,
            detail: body,
            buttons: vec![(button, Box::new(move || accept(a)))],
            on_click: Box::new(move || accept(b)),
            life: None,
            group: None,
        });
        return;
    }
    std::thread::spawn(move || {
        use tauri_winrt_notification::Toast;
        let shown = Toast::new(APP_ID)
            .title(&title)
            .text1(&body)
            .sound(None)
            .add_button(&button, "download")
            .on_activated(move |_| {
                accept(links.clone());
                Ok(())
            })
            .show();
        if shown.is_ok() {
            std::thread::sleep(std::time::Duration::from_secs(25));
        }
    });
}

#[cfg(not(windows))]
pub fn show_offer(_title: String, _body: String, _button: String, _links: String) {}

#[cfg(not(windows))]
mod imp {
    pub fn init() {}
    pub fn own_sound(_on: bool) {}
    pub fn show(_kind: super::Kind, _title: String, _body: String) {}
    pub fn show_with(_kind: super::Kind, _title: String, _body: String, _file: Option<super::FileButtons>) {}
    pub fn show_failed(_title: String, _body: String, _button: String, _id: u64, _retry: impl Fn() + Send + Sync + 'static) {}
    pub fn show_lasting(_kind: super::Kind, _title: String, _body: String, _seconds: f32) {}
}

pub use crate::popup::Kind;
pub use imp::*;

/// A finished file's notification buttons: its path and the button labels.
pub struct FileButtons {
    pub id: u64,
    pub path: std::path::PathBuf,
    pub open: String,
    pub folder: String,
}

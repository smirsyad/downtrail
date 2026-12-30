pub mod anim;
mod app;
mod details;
mod detent;
mod dialogs;
mod expect;
mod grouprow;
mod groups;
mod icons;
mod list;
mod rows;
mod sidebar;
pub mod theme;
mod toasts;
mod settings_find;
mod thumbs;
mod tidy;
mod tray;
mod topbar;
mod trail;
pub mod widgets;

pub use app::App;

/// What is drawing the window in this run, as Settings names it.
pub(crate) static DRAWN_WITH: std::sync::OnceLock<&str> = std::sync::OnceLock::new();
pub(crate) use dialogs::quick_options;

/// A file or folder picker owned by the main window: it opens over the app and stays above it.
/// Without an owner Windows puts it wherever the last one was, and it can end up behind.
pub(crate) fn file_dialog() -> rfd::FileDialog {
    use raw_window_handle::{DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, RawWindowHandle, Win32WindowHandle, WindowHandle};
    struct Owner(std::num::NonZeroIsize);
    impl HasWindowHandle for Owner {
        fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
            // The main window lives as long as the app does, so longer than any picker.
            Ok(unsafe { WindowHandle::borrow_raw(RawWindowHandle::Win32(Win32WindowHandle::new(self.0))) })
        }
    }
    impl HasDisplayHandle for Owner {
        fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
            Ok(DisplayHandle::windows())
        }
    }
    let dialog = rfd::FileDialog::new();
    match crate::win32::main_window().and_then(std::num::NonZeroIsize::new) {
        Some(h) => dialog.set_parent(&Owner(h)),
        None => dialog,
    }
}

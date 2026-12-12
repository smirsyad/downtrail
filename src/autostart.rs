//! "Start with Windows": a per-user Run entry that launches Downtrail with `--autostart` at
//! sign-in. No admin rights needed, and it shows up (and can be switched off) in Task
//! Manager's Startup apps and in Settings > Apps > Startup.
//!
//! Windows records a switch-off made there in Explorer's StartupApproved key without
//! touching the Run entry, so `is_enabled` reads both.

/// Command-line flag the Run entry passes, so the app knows it was started at sign-in.
pub const FLAG: &str = "--autostart";

#[cfg(windows)]
mod imp {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;

    const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
    /// Also removed by the uninstaller (installer/downtrail.iss).
    const VALUE: &str = "Downtrail";

    fn command() -> Option<String> {
        let exe = std::env::current_exe().ok()?;
        Some(format!("\"{}\" {}", exe.display(), super::FLAG))
    }

    /// True when the Run entry exists and hasn't been switched off in Task Manager/Settings.
    pub fn is_enabled() -> bool {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let present = hkcu.open_subkey(RUN).and_then(|k| k.get_raw_value(VALUE)).is_ok();
        // StartupApproved data starts with a flag byte: even = enabled, odd = disabled.
        let disabled = hkcu
            .open_subkey(APPROVED)
            .and_then(|k| k.get_raw_value(VALUE))
            .is_ok_and(|v| v.bytes.first().is_some_and(|b| b & 1 == 1));
        present && !disabled
    }

    /// Adds or removes the Run entry. Turning it on also clears an earlier switch-off made in
    /// Task Manager, since the user has just asked for it again here.
    pub fn set(enabled: bool) -> std::io::Result<()> {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        if let Ok(k) = hkcu.open_subkey_with_flags(APPROVED, winreg::enums::KEY_SET_VALUE) {
            let _ = k.delete_value(VALUE);
        }
        if enabled {
            let cmd = command().ok_or_else(|| std::io::Error::other("executable path unknown"))?;
            let (k, _) = hkcu.create_subkey(RUN)?;
            k.set_value(VALUE, &cmd)
        } else {
            match hkcu.open_subkey_with_flags(RUN, winreg::enums::KEY_SET_VALUE) {
                Ok(k) => match k.delete_value(VALUE) {
                    Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
                    _ => Ok(()),
                },
                Err(_) => Ok(()),
            }
        }
    }

    /// The entry's name before the app was renamed (ByteRush, up to 0.2.9).
    const OLD_VALUE: &str = "ByteRush";

    /// After the rename: a "ByteRush" entry is replaced by a "Downtrail" one, kept on only if it
    /// was on (a switch-off made in Task Manager is respected).
    fn migrate_old_entry() {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let had = hkcu.open_subkey(RUN).and_then(|k| k.get_raw_value(OLD_VALUE)).is_ok();
        if !had {
            return;
        }
        let was_off = hkcu
            .open_subkey(APPROVED)
            .and_then(|k| k.get_raw_value(OLD_VALUE))
            .is_ok_and(|v| v.bytes.first().is_some_and(|b| b & 1 == 1));
        if let Ok(k) = hkcu.open_subkey_with_flags(RUN, winreg::enums::KEY_SET_VALUE) {
            let _ = k.delete_value(OLD_VALUE);
        }
        if let Ok(k) = hkcu.open_subkey_with_flags(APPROVED, winreg::enums::KEY_SET_VALUE) {
            let _ = k.delete_value(OLD_VALUE);
        }
        if !was_off {
            let _ = set(true);
        }
    }

    /// At startup: points an existing entry at this executable (the portable build may have
    /// been moved) and returns whether starting with Windows is actually on.
    pub fn refresh() -> bool {
        migrate_old_entry();
        let on = is_enabled();
        if on {
            let current = RegKey::predef(HKEY_CURRENT_USER)
                .open_subkey(RUN)
                .and_then(|k| k.get_value::<String, _>(VALUE))
                .ok();
            if current != command() {
                let _ = set(true);
            }
        }
        on
    }

    /// The `downtrail:` link type, per user. The browser extension opens `downtrail:open` to
    /// start Downtrail when it isn't running; the link never carries links or cookies (a
    /// command line is readable by other programs), the extension sends those afterwards.
    /// Registered by the app rather than the installer so the portable build works too;
    /// rewritten only when it points elsewhere. Removed by the uninstaller (downtrail.iss).
    pub fn register_link_type() {
        const KEY: &str = r"Software\Classes\downtrail";
        let Ok(exe) = std::env::current_exe() else { return };
        let cmd = format!("\"{}\" \"%1\"", exe.display());
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let current = hkcu.open_subkey(format!(r"{KEY}\shell\open\command")).and_then(|k| k.get_value::<String, _>("")).ok();
        if current.as_deref() == Some(cmd.as_str()) {
            return;
        }
        if let Ok((k, _)) = hkcu.create_subkey(KEY) {
            let _ = k.set_value("", &"URL:Downtrail");
            let _ = k.set_value("URL Protocol", &"");
        }
        if let Ok((k, _)) = hkcu.create_subkey(format!(r"{KEY}\DefaultIcon")) {
            let _ = k.set_value("", &format!("\"{}\",0", exe.display()));
        }
        if let Ok((k, _)) = hkcu.create_subkey(format!(r"{KEY}\shell\open\command")) {
            let _ = k.set_value("", &cmd);
        }
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn is_enabled() -> bool {
        false
    }
    pub fn set(_enabled: bool) -> std::io::Result<()> {
        Ok(())
    }
    pub fn refresh() -> bool {
        false
    }
    pub fn register_link_type() {}
}

/// A `downtrail:` link on the command line (from the browser extension): start or show
/// Downtrail, nothing else.
pub fn is_app_link(arg: &str) -> bool {
    arg.get(..10).is_some_and(|p| p.eq_ignore_ascii_case("downtrail:"))
}

pub use imp::*;

/// True when this process was started by the Run entry at sign-in.
pub fn launched_at_sign_in() -> bool {
    std::env::args().any(|a| a == FLAG)
}

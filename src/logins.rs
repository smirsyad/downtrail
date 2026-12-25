//! Saved logins for sites (Settings → Rules). The username sits in the site rule; the password
//! is kept in Windows Credential Manager under "Downtrail:site:<site>", never in Downtrail's
//! own files or logs. Requests to a matching site get HTTP Basic authentication, and FTP links
//! without a login use the saved one.

use parking_lot::RwLock;

/// (site, username) of the rules that have a login, for a quick check per request.
static RULES: RwLock<Vec<(String, String)>> = RwLock::new(Vec::new());

/// Called whenever the rules change (and at start).
pub fn set_rules(rules: &[crate::model::SiteRule]) {
    *RULES.write() = rules
        .iter()
        .filter(|r| !r.login_user.trim().is_empty() && !r.site.trim().is_empty())
        .map(|r| (r.site.clone(), r.login_user.trim().to_string()))
        .collect();
}

/// The saved login for a host, if a rule with a login matches it.
pub fn for_host(host: &str) -> Option<(String, String)> {
    let (site, user) = RULES
        .read()
        .iter()
        .find(|(site, _)| crate::model::site_matches(site, host))
        .cloned()?;
    let pass = load(&site)?;
    Some((user, pass))
}

/// "Basic <base64(user:pass)>" for the host, if it has a saved login.
pub fn basic_auth(host: &str) -> Option<String> {
    let (user, pass) = for_host(host)?;
    Some(format!("Basic {}", base64(format!("{user}:{pass}").as_bytes())))
}

fn target(site: &str) -> String {
    format!("Downtrail:site:{}", crate::model::site_key(site))
}

/// Where the proxy's password is kept.
const PROXY: &str = "Downtrail:proxy";

pub fn save_proxy(user: &str, pass: &str) -> std::io::Result<()> {
    imp::save(PROXY, user, pass)
}

pub fn load_proxy() -> Option<String> {
    imp::load(PROXY)
}

pub fn delete_proxy() {
    imp::delete(PROXY)
}

pub(crate) fn base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for c in data.chunks(3) {
        let b = [c[0], *c.get(1).unwrap_or(&0), *c.get(2).unwrap_or(&0)];
        let n = (b[0] as u32) << 16 | (b[1] as u32) << 8 | b[2] as u32;
        for (i, shift) in [18, 12, 6, 0].iter().enumerate() {
            if i <= c.len() {
                out.push(T[(n >> shift & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

#[cfg(windows)]
mod imp {
    use std::os::windows::ffi::OsStrExt;

    #[repr(C)]
    struct FileTime {
        low: u32,
        high: u32,
    }

    #[repr(C)]
    struct Credential {
        flags: u32,
        kind: u32,
        target: *mut u16,
        comment: *mut u16,
        written: FileTime,
        blob_size: u32,
        blob: *mut u8,
        persist: u32,
        attr_count: u32,
        attrs: *mut std::ffi::c_void,
        alias: *mut u16,
        user: *mut u16,
    }

    #[link(name = "advapi32")]
    extern "system" {
        fn CredWriteW(cred: *const Credential, flags: u32) -> i32;
        fn CredReadW(target: *const u16, kind: u32, flags: u32, cred: *mut *mut Credential) -> i32;
        fn CredDeleteW(target: *const u16, kind: u32, flags: u32) -> i32;
        fn CredFree(buffer: *mut std::ffi::c_void);
    }

    const GENERIC: u32 = 1;
    const LOCAL_MACHINE: u32 = 2;

    fn wide(s: &str) -> Vec<u16> {
        std::ffi::OsStr::new(s).encode_wide().chain(Some(0)).collect()
    }

    pub fn save(target: &str, user: &str, pass: &str) -> std::io::Result<()> {
        let mut t = wide(target);
        let mut u = wide(user);
        let mut blob: Vec<u8> = pass.encode_utf16().flat_map(|c| c.to_le_bytes()).collect();
        let cred = Credential {
            flags: 0,
            kind: GENERIC,
            target: t.as_mut_ptr(),
            comment: std::ptr::null_mut(),
            written: FileTime { low: 0, high: 0 },
            blob_size: blob.len() as u32,
            blob: blob.as_mut_ptr(),
            persist: LOCAL_MACHINE,
            attr_count: 0,
            attrs: std::ptr::null_mut(),
            alias: std::ptr::null_mut(),
            user: u.as_mut_ptr(),
        };
        let ok = unsafe { CredWriteW(&cred, 0) } != 0;
        blob.iter_mut().for_each(|b| *b = 0);
        if ok {
            Ok(())
        } else {
            Err(std::io::Error::last_os_error())
        }
    }

    pub fn load(target: &str) -> Option<String> {
        let t = wide(target);
        let mut p: *mut Credential = std::ptr::null_mut();
        if unsafe { CredReadW(t.as_ptr(), GENERIC, 0, &mut p) } == 0 || p.is_null() {
            return None;
        }
        let pass = unsafe {
            let c = &*p;
            let bytes = std::slice::from_raw_parts(c.blob, c.blob_size as usize);
            let units: Vec<u16> = bytes.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect();
            String::from_utf16_lossy(&units)
        };
        unsafe { CredFree(p as *mut _) };
        Some(pass)
    }

    pub fn delete(target: &str) {
        let t = wide(target);
        unsafe { CredDeleteW(t.as_ptr(), GENERIC, 0) };
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn save(_: &str, _: &str, _: &str) -> std::io::Result<()> {
        Err(std::io::Error::other("saved logins need Windows"))
    }
    pub fn load(_: &str) -> Option<String> {
        None
    }
    pub fn delete(_: &str) {}
}

/// Saves (or replaces) the password for a site.
pub fn save(site: &str, user: &str, pass: &str) -> std::io::Result<()> {
    imp::save(&target(site), user, pass)
}

/// The saved password for a site.
pub fn load(site: &str) -> Option<String> {
    imp::load(&target(site))
}

/// Forgets a site's password.
pub fn delete(site: &str) {
    imp::delete(&target(site))
}

#[cfg(test)]
mod tests {
    #[test]
    fn base64_matches_rfc4648() {
        for (raw, enc) in [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("user:pass", "dXNlcjpwYXNz")] {
            assert_eq!(super::base64(raw.as_bytes()), enc);
        }
    }
}

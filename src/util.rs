use std::fs::File;
use std::path::Path;

pub fn now_unix() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// The next time the local clock shows `h:m` after `now` (Unix seconds): today, or tomorrow
/// if that has passed.
pub fn next_clock_time(h: u8, m: u8, now: chrono::DateTime<chrono::Local>) -> i64 {
    use chrono::TimeZone;
    let at = |date: chrono::NaiveDate| {
        let naive = date.and_hms_opt(h.min(23) as u32, m.min(59) as u32, 0)?;
        // A time the clocks skip over (summer time starting) counts as an hour later.
        chrono::Local
            .from_local_datetime(&naive)
            .earliest()
            .or_else(|| chrono::Local.from_local_datetime(&(naive + chrono::Duration::hours(1))).earliest())
            .map(|t| t.timestamp())
    };
    let today = now.date_naive();
    match at(today) {
        Some(t) if t > now.timestamp() => t,
        _ => today.succ_opt().and_then(at).unwrap_or(now.timestamp() + 86_400),
    }
}

/// `next_clock_time`, then `days` further on at the same time of day.
pub fn clock_time_after(h: u8, m: u8, days: u16, now: chrono::DateTime<chrono::Local>) -> i64 {
    use chrono::TimeZone;
    let next = next_clock_time(h, m, now);
    if days == 0 {
        return next;
    }
    let Some(date) = chrono::Local.timestamp_opt(next, 0).single().and_then(|t| t.date_naive().checked_add_days(chrono::Days::new(days.into()))) else { return next };
    // Asked from that day's first moment, so summer time doesn't shift the clock time.
    let midnight = date.and_hms_opt(0, 0, 0).and_then(|d| chrono::Local.from_local_datetime(&d).earliest());
    midnight.map_or(next + i64::from(days) * 86_400, |start| next_clock_time(h, m, start - chrono::Duration::seconds(1)))
}

/// "02:00", the local time of day at `ts` (Unix seconds).
pub fn clock_time(ts: i64) -> String {
    use chrono::TimeZone;
    chrono::Local.timestamp_opt(ts, 0).single().map(|t| t.format("%H:%M").to_string()).unwrap_or_default()
}

/// Rows as CSV, with a byte-order mark so Excel reads it as UTF-8. Names and links come from
/// the web: a field a spreadsheet would run as a formula is kept as text.
pub fn csv(head: &[&str], rows: impl Iterator<Item = Vec<String>>) -> String {
    let field = |f: &str| {
        let f = if f.starts_with(['=', '+', '-', '@', '\t', '\r']) { format!("'{f}") } else { f.to_string() };
        if f.contains(['"', ',', ';', '\n', '\r']) {
            format!("\"{}\"", f.replace('"', "\"\""))
        } else {
            f
        }
    };
    let mut out = format!("\u{feff}{}\r\n", head.join(","));
    for row in rows {
        out.push_str(&row.iter().map(|f| field(f)).collect::<Vec<_>>().join(","));
        out.push_str("\r\n");
    }
    out
}

/// When a "pause for" choice ends: `minutes` from now, or with 0 the next 08:00.
pub fn pause_until(minutes: u32) -> i64 {
    use chrono::TimeZone;
    let now = chrono::Local::now();
    if minutes > 0 {
        return now.timestamp() + i64::from(minutes) * 60;
    }
    let at = |day: chrono::NaiveDate| day.and_hms_opt(8, 0, 0).and_then(|t| chrono::Local.from_local_datetime(&t).earliest()).map(|t| t.timestamp());
    at(now.date_naive())
        .filter(|t| *t > now.timestamp())
        .or_else(|| at(now.date_naive() + chrono::Duration::days(1)))
        .unwrap_or_else(|| now.timestamp() + 12 * 3600)
}

/// The "pause for" choices: the minutes (0: until 08:00) and the words.
pub const PAUSE_CHOICES: [(u32, &str); 4] = [(30, "pause.30m"), (60, "pause.1h"), (120, "pause.2h"), (0, "pause.morning")];

pub fn format_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut v = bytes as f64;
    let mut i = 0;
    // From 1023.5 up it would round to "1024" of the smaller unit.
    while v >= 1023.5 && i < UNITS.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    if i == 0 {
        format!("{bytes} B")
    } else if v >= 100.0 {
        format!("{v:.0} {}", UNITS[i])
    } else if v >= 10.0 {
        format!("{v:.1} {}", UNITS[i])
    } else {
        format!("{v:.2} {}", UNITS[i])
    }
}

pub fn format_speed(bytes_per_sec: f64) -> String {
    format!("{}/s", format_size(bytes_per_sec.max(0.0) as u64))
}

/// Shown in a cell or field that has no value yet (no speed, no time left).
pub const NO_VALUE: &str = "–";

pub fn format_eta(secs: f64) -> String {
    if !secs.is_finite() || secs <= 0.0 {
        return NO_VALUE.into();
    }
    let s = secs.round() as u64;
    if s >= 86_400 {
        format!("{}d {}h", s / 86_400, (s % 86_400) / 3600)
    } else if s >= 3600 {
        format!("{}h {}m", s / 3600, (s % 3600) / 60)
    } else if s >= 60 {
        format!("{}m {}s", s / 60, s % 60)
    } else {
        format!("{s}s")
    }
}

pub fn sanitize_filename(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();
    let trimmed = cleaned.trim().trim_end_matches(['.', ' ']);
    if trimmed.is_empty() {
        "download".into()
    } else if is_device_name(trimmed) {
        shorten(&format!("_{trimmed}"))
    } else {
        shorten(trimmed)
    }
}

/// Whether Windows would treat this file name as a device (NUL, CON, COM1…): what is written to
/// it goes nowhere. Windows 10 does so with an extension too ("nul.txt").
pub fn is_device_name(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or(name).trim_end_matches(' ').to_ascii_uppercase();
    if matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$") {
        return true;
    }
    stem.strip_prefix("COM")
        .or_else(|| stem.strip_prefix("LPT"))
        .is_some_and(|n| matches!(n, "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"))
}

/// The text of a file that may be UTF-8, UTF-16 with its mark (Notepad's "Unicode"), or an
/// older single-byte encoding, where only the ASCII is sure to survive.
pub fn decode_text(bytes: &[u8]) -> String {
    let utf16 = |rest: &[u8], unit: fn([u8; 2]) -> u16| {
        String::from_utf16_lossy(&rest.chunks_exact(2).map(|c| unit([c[0], c[1]])).collect::<Vec<_>>())
    };
    match bytes {
        [0xFF, 0xFE, rest @ ..] => utf16(rest, u16::from_le_bytes),
        [0xFE, 0xFF, rest @ ..] => utf16(rest, u16::from_be_bytes),
        [0xEF, 0xBB, 0xBF, rest @ ..] => String::from_utf8_lossy(rest).into_owned(),
        _ => String::from_utf8_lossy(bytes).into_owned(),
    }
}

/// Windows takes 255 characters in a name; this leaves room for " (12)" and ".video.part".
const NAME_MAX: usize = 230;

/// `name` cut to fit, keeping its extension.
fn shorten(name: &str) -> String {
    let len = |s: &str| s.encode_utf16().count();
    if len(name) <= NAME_MAX {
        return name.to_string();
    }
    let (stem, ext) = match name.rfind('.') {
        Some(i) if i > 0 && len(&name[i..]) <= 20 => (&name[..i], &name[i..]),
        _ => (name, ""),
    };
    let mut room = NAME_MAX - len(ext);
    let kept: String = stem
        .chars()
        .take_while(|c| {
            let fits = c.len_utf16() <= room;
            room = room.saturating_sub(c.len_utf16());
            fits
        })
        .collect();
    format!("{}{ext}", kept.trim_end_matches(['.', ' ']))
}

/// The most links one pattern (or one paste) expands to.
pub const MAX_LINKS: usize = 1000;

/// Expands one range in a link: `photo[001-120].jpg` gives photo001.jpg to photo120.jpg (the
/// zero padding is kept), `[a-z]` gives a to z. A link without a range (or with brackets that
/// aren't one, like an IPv6 address) comes back as it is. Stops at `max` links.
pub fn expand_link_pattern(link: &str, max: usize) -> Vec<String> {
    let same = || vec![link.to_string()];
    if max == 0 {
        return same();
    }
    // The first brackets that hold a range: an IPv6 address before them has none.
    let range = link.match_indices('[').find_map(|(open, _)| {
        let close = open + link[open..].find(']')?;
        let (a, b) = link[open + 1..close].split_once('-')?;
        Some((open, close, a, b))
    });
    let Some((open, close, a, b)) = range else { return same() };
    let (pre, post) = (&link[..open], &link[close + 1..]);
    let mut out = Vec::new();
    if let (Ok(x), Ok(y)) = (a.parse::<u64>(), b.parse::<u64>()) {
        if x > y {
            return same();
        }
        let width = if a.len() > 1 && a.starts_with('0') { a.len() } else { 0 };
        for v in x..=y {
            if out.len() >= max {
                break;
            }
            out.push(format!("{pre}{v:0width$}{post}"));
        }
    } else if a.len() == 1 && b.len() == 1 && a.chars().chain(b.chars()).all(|c| c.is_ascii_alphabetic()) {
        let (x, y) = (a.as_bytes()[0], b.as_bytes()[0]);
        if x > y {
            return same();
        }
        for c in x..=y {
            if out.len() >= max {
                break;
            }
            out.push(format!("{pre}{}{post}", c as char));
        }
    } else {
        return same();
    }
    out
}

/// A file name from the user's template: `{name}` (without extension), `{ext}`, `{date}`
/// (YYYY-MM-DD), `{site}` (host without www.) and `{n}` (the link's number in the batch,
/// at least 3 digits). The extension is added when the template leaves `{ext}` out.
pub fn apply_name_template(template: &str, original: &str, n: usize, total: usize, url: &str) -> String {
    let (stem, ext) = match original.rsplit_once('.') {
        Some((s, e)) if !s.is_empty() && !e.is_empty() && e.len() <= 8 && !e.contains(' ') => (s, e),
        _ => (original, ""),
    };
    let site = url::Url::parse(url)
        .ok()
        .and_then(|u| u.host_str().map(|h| h.trim_start_matches("www.").to_string()))
        .unwrap_or_default();
    let width = total.max(1).to_string().len().max(3);
    let date = chrono::Local::now().format("%Y-%m-%d").to_string();
    let filled = template
        .replace("{name}", stem)
        .replace("{site}", &site)
        .replace("{date}", &date)
        .replace("{n}", &format!("{n:0width$}"))
        .replace("{ext}", ext);
    let filled = filled.trim();
    let base = if filled.is_empty() { stem } else { filled };
    let full = if !template.contains("{ext}") && !ext.is_empty() { format!("{base}.{ext}") } else { base.to_string() };
    sanitize_filename(&full)
}

pub fn filename_from_url(url: &str) -> Option<String> {
    let parsed = url::Url::parse(url).ok()?;
    let last = parsed.path_segments()?.filter(|s| !s.is_empty()).last()?;
    let decoded = percent_encoding::percent_decode_str(last)
        .decode_utf8_lossy()
        .to_string();
    (!decoded.is_empty()).then(|| sanitize_filename(&decoded))
}

/// A header's bytes as text: UTF-8 when it is (servers send names that way, against the
/// rules), else Latin-1.
pub fn header_text(bytes: &[u8]) -> String {
    std::str::from_utf8(bytes).map_or_else(|_| bytes.iter().map(|b| *b as char).collect(), str::to_string)
}

/// Splits a header at its semicolons, leaving alone those inside quotes.
fn header_params(value: &str) -> Vec<&str> {
    let (mut out, mut from, mut quoted, mut escaped) = (Vec::new(), 0, false, false);
    for (i, c) in value.char_indices() {
        match c {
            _ if escaped => escaped = false,
            '\\' if quoted => escaped = true,
            '"' => quoted = !quoted,
            ';' if !quoted => {
                out.push(value[from..i].trim());
                from = i + 1;
            }
            _ => {}
        }
    }
    out.push(value[from..].trim());
    out
}

pub fn parse_content_disposition(value: &str) -> Option<String> {
    let parts = header_params(value);
    for p in &parts {
        if p.get(..9).is_some_and(|s| s.eq_ignore_ascii_case("filename*")) {
            let rest = p.split_once('=')?.1.trim().trim_matches('"');
            let encoded = rest.splitn(3, '\'').nth(2).unwrap_or(rest);
            let bytes: Vec<u8> = percent_encoding::percent_decode_str(encoded).collect();
            // "charset'language'name". In ISO-8859-1 each byte is one character.
            let latin1 = rest.split('\'').next().is_some_and(|c| c.eq_ignore_ascii_case("iso-8859-1"));
            let name = match std::str::from_utf8(&bytes) {
                Ok(s) if !latin1 => s.to_string(),
                _ if latin1 => bytes.iter().map(|&b| char::from(b)).collect(),
                _ => String::from_utf8_lossy(&bytes).into_owned(),
            };
            if !name.is_empty() {
                return Some(name);
            }
        }
    }
    for p in &parts {
        if p.get(..8).is_some_and(|s| s.eq_ignore_ascii_case("filename")) && !p[8..].starts_with('*') {
            let name = p.split_once('=')?.1.trim().trim_matches('"').to_string();
            if !name.is_empty() {
                return Some(name);
            }
        }
    }
    None
}

/// Returns `name`, or `name (n).ext`, so that it does not collide on disk or with `taken`.
pub fn unique_name(dir: &Path, name: &str, taken: impl Fn(&str) -> bool) -> String {
    let free = |c: &str| !taken(c) && !dir.join(c).exists();
    if free(name) {
        return name.to_string();
    }
    let (stem, ext) = match name.rfind('.') {
        Some(i) if i > 0 => (&name[..i], &name[i..]),
        _ => (name, ""),
    };
    for i in 1..10_000 {
        let candidate = format!("{stem} ({i}){ext}");
        if free(&candidate) {
            return candidate;
        }
    }
    format!("{stem}-{}{ext}", now_unix())
}

/// Moves a file, to another drive too, and never onto one that is already there
/// (`ErrorKind::AlreadyExists`). Renaming only the letters' case works.
pub fn move_no_replace(from: &Path, to: &Path) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        #[link(name = "kernel32")]
        extern "system" {
            fn MoveFileExW(from: *const u16, to: *const u16, flags: u32) -> i32;
        }
        const MOVEFILE_COPY_ALLOWED: u32 = 0x2;
        const MOVEFILE_WRITE_THROUGH: u32 = 0x8;
        let wide = |p: &Path| p.as_os_str().encode_wide().chain(Some(0)).collect::<Vec<u16>>();
        let (from, to) = (wide(from), wide(to));
        // Without MOVEFILE_REPLACE_EXISTING an existing file is left alone.
        if unsafe { MoveFileExW(from.as_ptr(), to.as_ptr(), MOVEFILE_COPY_ALLOWED | MOVEFILE_WRITE_THROUGH) } == 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        if to.try_exists()? {
            return Err(std::io::ErrorKind::AlreadyExists.into());
        }
        std::fs::rename(from, to)
    }
}

pub fn write_all_at(file: &File, mut buf: &[u8], mut offset: u64) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        use std::os::windows::fs::FileExt;
        while !buf.is_empty() {
            let n = file.seek_write(buf, offset)?;
            if n == 0 {
                return Err(std::io::ErrorKind::WriteZero.into());
            }
            buf = &buf[n..];
            offset += n as u64;
        }
        Ok(())
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::FileExt;
        let _ = &mut buf;
        let _ = &mut offset;
        file.write_all_at(buf, offset)
    }
}

pub fn reveal_in_folder(path: &Path) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        if path.exists() {
            let _ = std::process::Command::new("explorer")
                .raw_arg(format!("/select,\"{}\"", path.display()))
                .spawn();
            return;
        }
    }
    if let Some(dir) = path.parent() {
        let _ = open::that(dir);
    }
}

/// Whether release version `a` ("0.1.7", "v0.2.0") is newer than `b`. A pre-release
/// ("0.1.7-beta.1") counts as older than the release with the same number.
pub fn is_newer_version(a: &str, b: &str) -> bool {
    fn parse(v: &str) -> (Vec<u64>, bool) {
        let v = v.trim().trim_start_matches('v');
        let (core, pre) = match v.split_once('-') {
            Some((c, _)) => (c, true),
            None => (v, false),
        };
        (core.split('.').map(|p| p.parse().unwrap_or(0)).collect(), pre)
    }
    let ((mut x, x_pre), (mut y, y_pre)) = (parse(a), parse(b));
    let n = x.len().max(y.len());
    x.resize(n, 0);
    y.resize(n, 0);
    match x.cmp(&y) {
        std::cmp::Ordering::Greater => true,
        std::cmp::Ordering::Less => false,
        std::cmp::Ordering::Equal => !x_pre && y_pre,
    }
}

#[cfg(test)]
mod version_tests {
    use super::is_newer_version as newer;

    #[test]
    fn compares_versions() {
        assert!(newer("0.1.7", "0.1.6"));
        assert!(newer("v0.2.0", "0.1.12"));
        assert!(newer("0.1.10", "0.1.9"));
        assert!(newer("1.0", "0.9.9"));
        assert!(!newer("0.1.6", "0.1.6"));
        assert!(!newer("0.1.5", "0.1.6"));
        assert!(!newer("0.1.7-beta.1", "0.1.7"));
        assert!(newer("0.1.7", "0.1.7-beta.1"));
        assert!(!newer("garbage", "0.1.6"));
    }
}

/// Lower-case hex SHA-256 of `bytes`.
pub fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::Digest;
    sha2::Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

/// A checksum the user typed: the hex of an MD5 (32), SHA-1 (40), SHA-256 (64) or SHA-512 (128)
/// hash, optionally prefixed like "sha256:". Returns it in lower case, or None if it isn't one.
pub fn parse_checksum(s: &str) -> Option<String> {
    let s = s.trim();
    let s = s.rsplit(':').next().unwrap_or(s).trim().to_ascii_lowercase();
    (matches!(s.len(), 32 | 40 | 64 | 128) && s.chars().all(|c| c.is_ascii_hexdigit())).then_some(s)
}

/// Whether the file's hash equals `expected` (from `parse_checksum`; its length picks the hash).
pub fn file_checksum_matches(path: &std::path::Path, expected: &str) -> std::io::Result<bool> {
    fn hash<D: sha2::Digest>(f: &mut std::fs::File) -> std::io::Result<String> {
        use std::io::Read;
        let mut h = D::new();
        let mut buf = vec![0u8; 1 << 20];
        loop {
            let n = f.read(&mut buf)?;
            if n == 0 {
                break;
            }
            h.update(&buf[..n]);
        }
        Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
    }
    let mut f = std::fs::File::open(path)?;
    let got = match expected.len() {
        32 => hash::<md5::Md5>(&mut f)?,
        40 => hash::<sha1::Sha1>(&mut f)?,
        64 => hash::<sha2::Sha256>(&mut f)?,
        128 => hash::<sha2::Sha512>(&mut f)?,
        _ => return Ok(false),
    };
    Ok(got == expected)
}

#[cfg(test)]
mod checksum_tests {
    use super::*;

    #[test]
    fn checks_files() {
        assert_eq!(parse_checksum(" SHA256:BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD ").as_deref(),
                   Some("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"));
        assert_eq!(parse_checksum("abc"), None);
        assert_eq!(parse_checksum(&"z".repeat(64)), None);
        let p = std::env::temp_dir().join(format!("downtrail-checksum-{}.txt", std::process::id()));
        std::fs::write(&p, b"abc").unwrap();
        assert!(file_checksum_matches(&p, "900150983cd24fb0d6963f7d28e17f72").unwrap());
        assert!(file_checksum_matches(&p, "a9993e364706816aba3e25717850c26c9cd0d89d").unwrap());
        assert!(file_checksum_matches(&p, "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad").unwrap());
        assert!(!file_checksum_matches(&p, "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ae").unwrap());
        let _ = std::fs::remove_file(&p);
    }
}

/// Marks a file sparse (or not again) on NTFS. A new file that is pre-sized and then written at
/// several offsets at once (one per connection) would otherwise make Windows zero-fill
/// everything before each far write first: gigabytes of extra writes, and a stalled write
/// call. Ignored where unsupported (FAT32, exFAT, some network shares).
/// Deletes a file, into the Recycle Bin unless `permanently` (so it can be restored from
/// Windows). Falls back to deleting it for good where there is no Recycle Bin.
pub fn delete_file(path: &Path, permanently: bool) -> std::io::Result<()> {
    #[cfg(windows)]
    if !permanently {
        #[repr(C)]
        struct ShFileOp {
            hwnd: isize,
            func: u32,
            from: *const u16,
            to: *const u16,
            flags: u16,
            aborted: i32,
            mappings: *mut std::ffi::c_void,
            title: *const u16,
        }
        #[link(name = "shell32")]
        extern "system" {
            fn SHFileOperationW(op: *mut ShFileOp) -> i32;
        }
        const FO_DELETE: u32 = 3;
        const FOF_SILENT: u16 = 0x4;
        const FOF_NOCONFIRMATION: u16 = 0x10;
        const FOF_ALLOWUNDO: u16 = 0x40;
        const FOF_NOERRORUI: u16 = 0x400;
        use std::os::windows::ffi::OsStrExt;
        if !path.exists() {
            return Ok(());
        }
        // The path list ends with two NULs.
        let mut from: Vec<u16> = path.as_os_str().encode_wide().collect();
        from.extend([0, 0]);
        let mut op = ShFileOp {
            hwnd: 0,
            func: FO_DELETE,
            from: from.as_ptr(),
            to: std::ptr::null(),
            flags: FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_SILENT | FOF_NOERRORUI,
            aborted: 0,
            mappings: std::ptr::null_mut(),
            title: std::ptr::null(),
        };
        let rc = unsafe { SHFileOperationW(&mut op) };
        if rc == 0 && !path.exists() {
            return Ok(());
        }
    }
    match std::fs::remove_file(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        r => r,
    }
}

/// The Mark of the Web for a file downloaded from `url`, as browsers write it: Windows
/// SmartScreen and Office's Protected View then treat the file as coming from the internet.
/// Sign-in details in the links are left out.
pub fn web_mark(url: &str, referrer: Option<&str>) -> Vec<u8> {
    let clean = |u: &str| {
        let mut u = url::Url::parse(u).ok()?;
        let _ = u.set_username("");
        let _ = u.set_password(None);
        Some(u.to_string())
    };
    let mut mark = String::from("[ZoneTransfer]\r\nZoneId=3\r\n");
    if let Some(r) = referrer.and_then(clean) {
        mark += &format!("ReferrerUrl={r}\r\n");
    }
    if let Some(u) = clean(url) {
        mark += &format!("HostUrl={u}\r\n");
    }
    mark.into_bytes()
}

/// The file's Mark of the Web (its Zone.Identifier stream), if it has one.
pub fn read_mark(path: &Path) -> Option<Vec<u8>> {
    #[cfg(windows)]
    {
        let mut stream = path.as_os_str().to_owned();
        stream.push(":Zone.Identifier");
        std::fs::read(stream).ok()
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        None
    }
}

/// Gives the file a Mark of the Web. Drives that can't hold one (FAT32, some network shares)
/// are left as they are.
pub fn write_mark(path: &Path, mark: &[u8]) {
    #[cfg(windows)]
    {
        let mut stream = path.as_os_str().to_owned();
        stream.push(":Zone.Identifier");
        let _ = std::fs::write(stream, mark);
    }
    #[cfg(not(windows))]
    {
        let _ = (path, mark);
    }
}

pub fn set_sparse(file: &File, sparse: bool) {
    #[cfg(windows)]
    {
        use std::os::windows::io::AsRawHandle;
        #[link(name = "kernel32")]
        extern "system" {
            fn DeviceIoControl(h: isize, code: u32, inb: *const u8, insz: u32, outb: *mut u8, outsz: u32, ret: *mut u32, ov: *mut u8) -> i32;
        }
        const FSCTL_SET_SPARSE: u32 = 0x0009_00C4;
        // FILE_SET_SPARSE_BUFFER { BOOLEAN SetSparse }
        let flag = sparse as u8;
        let mut ret = 0u32;
        unsafe {
            DeviceIoControl(file.as_raw_handle() as isize, FSCTL_SET_SPARSE, &flag, 1, std::ptr::null_mut(), 0, &mut ret, std::ptr::null_mut());
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (file, sparse);
    }
}

/// Measures the stall of the first far write into a freshly pre-sized file, plain vs sparse
/// (opt-in): `cargo test --release far_write_stall -- --ignored --nocapture`
#[cfg(test)]
mod far_write_bench {
    #[test]
    #[ignore]
    fn far_write_stall() {
        let size: u64 = 4 << 30;
        for sparse in [false, true, false, true] {
            let p = std::env::temp_dir().join(format!("downtrail-farwrite-{}-{sparse}.bin", std::process::id()));
            let f = std::fs::OpenOptions::new().create(true).truncate(true).read(true).write(true).open(&p).unwrap();
            if sparse {
                super::set_sparse(&f, true);
            }
            f.set_len(size).unwrap();
            let t = std::time::Instant::now();
            super::write_all_at(&f, &[7u8; 64 * 1024], size - 64 * 1024).unwrap();
            f.sync_all().unwrap();
            let dt = t.elapsed();
            let on_disk = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
            println!("FARWRITE 4 GiB file, sparse={sparse}: first write near the end took {:.0} ms (file length {} MiB)", dt.as_secs_f64() * 1000.0, on_disk >> 20);
            drop(f);
            let _ = std::fs::remove_file(&p);
        }
    }
}

#[cfg(test)]
mod pattern_tests {
    use super::*;

    #[test]
    fn expands_number_and_letter_ranges() {
        let v = expand_link_pattern("https://x.org/p[008-011].jpg", 100);
        assert_eq!(v, ["https://x.org/p008.jpg", "https://x.org/p009.jpg", "https://x.org/p010.jpg", "https://x.org/p011.jpg"]);
        assert_eq!(expand_link_pattern("https://x.org/[1-3]/a", 100), ["https://x.org/1/a", "https://x.org/2/a", "https://x.org/3/a"]);
        assert_eq!(expand_link_pattern("https://x.org/[a-c].zip", 100).len(), 3);
        assert_eq!(expand_link_pattern("https://x.org/p[1-5000].jpg", 1000).len(), 1000);
        // Not ranges: left alone.
        for l in ["http://[::1]:8080/f.zip", "https://x.org/[5-2].jpg", "https://x.org/[ab].jpg", "https://x.org/f.zip"] {
            assert_eq!(expand_link_pattern(l, 100), [l]);
        }
    }

    #[test]
    fn fills_name_templates() {
        let u = "https://www.example.com/files/photo.jpg";
        let date = chrono::Local::now().format("%Y-%m-%d").to_string();
        assert_eq!(apply_name_template("{date} {site} {n}", "photo.jpg", 7, 120, u), format!("{date} example.com 007.jpg"));
        assert_eq!(apply_name_template("{name}-{n}.{ext}", "photo.jpg", 2, 5, u), "photo-002.jpg");
        assert_eq!(apply_name_template("   ", "photo.jpg", 1, 1, u), "photo.jpg");
        assert_eq!(apply_name_template("{site}/{name}", "photo.jpg", 1, 1, u), sanitize_filename("example.com/photo.jpg"));
    }
}

/// A link without the password written into it (`ftp://name:password@host`); anything else
/// comes back as it was.
pub fn without_password(link: &str) -> String {
    if let Ok(mut u) = url::Url::parse(link) {
        if u.password().is_some() && u.set_password(None).is_ok() {
            return u.into();
        }
    }
    link.to_string()
}

/// The file's SHA-256 as hex.
pub fn file_sha256(path: &std::path::Path) -> std::io::Result<String> {
    file_sha256_while(path, |_| true)
}

/// `file_sha256` that tells `step` how much it has read, and gives up when `step` says no.
pub fn file_sha256_while(path: &std::path::Path, mut step: impl FnMut(u64) -> bool) -> std::io::Result<String> {
    use sha2::Digest;
    let mut hash = sha2::Sha256::new();
    use std::io::Read;
    let mut file = std::fs::File::open(path)?;
    let mut buf = vec![0u8; 1 << 20];
    loop {
        match file.read(&mut buf)? {
            0 => break,
            n => {
                hash.update(&buf[..n]);
                if !step(n as u64) {
                    return Err(std::io::ErrorKind::Interrupted.into());
                }
            }
        }
    }
    Ok(hash.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

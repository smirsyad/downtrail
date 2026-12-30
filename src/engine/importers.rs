//! Download lists from other programs: an aria2 or Motrix session file, IDM's export file,
//! or plain links one to a line. The file is someone else's, so nothing in it is trusted:
//! only web and FTP links are taken, names are cleaned, options that run programs or send
//! cookies are ignored, and nothing is ever written where the file says.

use super::browsers;
use super::*;
use std::collections::HashSet;
use std::path::{Component, Path, Prefix};

/// The most downloads taken from one list.
pub const MAX_ENTRIES: usize = 10_000;
/// The largest list read; 10,000 entries with all their options are far below it.
const MAX_BYTES: u64 = 16 * 1024 * 1024;
/// The most left-out lines kept for showing; the rest are only counted.
const MAX_SKIPPED: usize = 200;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImportEntry {
    pub url: String,
    /// The file name the list gave, cleaned.
    pub name: Option<String>,
    /// The folder the list gave: a full local path, or none.
    pub dir: Option<PathBuf>,
    pub headers: Headers,
    /// Its finished file, found where the list says the other program saved it.
    pub done: Option<PathBuf>,
    /// The list says it isn't finished, whatever file is there.
    pub unfinished: bool,
    /// The link is already on Downtrail's list.
    pub listed: bool,
    /// The list says it finished, but the file isn't there any more.
    pub gone: bool,
    /// Cancelled, or blocked as dangerous, where it came from.
    pub stopped: bool,
}

/// Why a line was left out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SkipReason {
    /// Not a link at all.
    NotALink,
    /// A kind of link Downtrail doesn't download (magnet, torrent, sftp).
    Unsupported,
    /// The same link a second time in the file.
    Repeated,
}

#[derive(Debug, PartialEq)]
pub struct SkippedLine {
    /// Counted from 1.
    pub line: usize,
    pub text: String,
    pub reason: SkipReason,
}

#[derive(Debug, Default)]
pub struct ImportList {
    pub entries: Vec<ImportEntry>,
    pub skipped: Vec<SkippedLine>,
    /// Every line left out, also those past what `skipped` keeps.
    pub skipped_count: usize,
    /// Downloads past `MAX_ENTRIES`, which were not read.
    pub over_limit: usize,
}

impl ImportList {
    fn skip(&mut self, line: usize, text: &str, reason: SkipReason) {
        self.skipped_count += 1;
        if self.skipped.len() < MAX_SKIPPED {
            // A damaged file may be one endless line, or carry a password.
            let text: String = util::without_password(text.trim()).chars().filter(|c| !c.is_control()).take(120).collect();
            self.skipped.push(SkippedLine { line, text, reason });
        }
    }
}

/// The link if it is one Downtrail downloads.
fn supported(link: &str) -> Option<&str> {
    let link = link.trim();
    let url = url::Url::parse(link).ok()?;
    (matches!(url.scheme(), "http" | "https" | "ftp" | "ftps" | "ftpes") &&url.host_str().is_some_and(|h| !h.is_empty())).then_some(link)
}

/// Only a full path on a drive of this PC: a network path would be contacted just by being
/// looked at.
fn local_dir(text: &str) -> Option<PathBuf> {
    let path = Path::new(text.trim());
    let mut parts = path.components();
    let drive = match parts.next()? {
        Component::Prefix(p) => matches!(p.kind(), Prefix::Disk(_)),
        _ => false,
    };
    let rooted = matches!(parts.next(), Some(Component::RootDir));
    let plain = parts.all(|c| matches!(c, Component::Normal(_)));
    (drive && rooted && plain).then(|| path.to_path_buf())
}

/// The last part of the name a list gave, safe to use.
fn clean_name(text: &str) -> Option<String> {
    let last = text.rsplit(['/', '\\']).next().unwrap_or("").trim();
    (!last.is_empty() && last != "." && last != "..").then(|| util::sanitize_filename(last))
}

fn header(entry: &mut ImportEntry, name: &str, value: &str) {
    let value = value.trim();
    if !value.is_empty() && !value.chars().any(char::is_control) && !entry.headers.iter().any(|(k, _)| k == name) {
        entry.headers.push((name.to_string(), value.to_string()));
    }
}

/// An option of the download above: aria2's `name=value`, or IDM's `name: value`.
fn option(entry: &mut ImportEntry, line: &str, idm: bool) {
    let Some((name, value)) = line.split_once(if idm { ':' } else { '=' }) else { return };
    match name.trim().to_ascii_lowercase().as_str() {
        "out" if !idm => entry.name = clean_name(value),
        "dir" if !idm => entry.dir = local_dir(value),
        "referer" => header(entry, "Referer", value),
        "user-agent" => header(entry, "User-Agent", value),
        _ => {}
    }
}

/// Puts one download of a structured list on `list`, or says why not. `at` is its number.
fn take(list: &mut ImportList, seen: &mut HashSet<String>, at: usize, mut entry: ImportEntry, link: &str, kind_ok: bool) {
    match supported(link).filter(|_| kind_ok) {
        None => list.skip(at, link, SkipReason::Unsupported),
        Some(url) if !seen.insert(util::without_password(url)) => list.skip(at, link, SkipReason::Repeated),
        Some(url) if list.entries.len() < MAX_ENTRIES => {
            entry.url = url.to_string();
            list.entries.push(entry);
        }
        Some(_) => list.over_limit += 1,
    }
}

/// What AB Download Manager's "Copy as JSON" puts on the clipboard: one download or a list of
/// them. None if the text is something else.
fn parse_json(text: &str) -> Option<ImportList> {
    let items = match serde_json::from_str(text.trim_start_matches('\u{feff}').trim()).ok()? {
        serde_json::Value::Array(a) => a,
        one => vec![one],
    };
    if !items.iter().any(|i| i["link"].is_string()) {
        return None;
    }
    let mut list = ImportList::default();
    let mut seen = HashSet::new();
    for (at, item) in items.iter().enumerate() {
        let Some(link) = item["link"].as_str() else { continue };
        let mut entry = ImportEntry::default();
        // Only these two of its headers: never cookies or sign-ins.
        for (name, field) in [("Referer", "downloadPage"), ("User-Agent", "userAgent")] {
            let listed = item["headers"].as_object().and_then(|h| h.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)));
            if let Some(v) = item[field].as_str().or_else(|| listed.and_then(|(_, v)| v.as_str())) {
                header(&mut entry, name, v);
            }
        }
        take(&mut list, &mut seen, at + 1, entry, link, true);
    }
    Some(list)
}

/// The number that marks a bbolt database, the kind Gopeed keeps its downloads in.
const BOLT_MAGIC: u32 = 0xED0C_DAED;

fn le(b: &[u8], at: usize, len: usize) -> Option<u64> {
    b.get(at..at.checked_add(len)?).map(|s| s.iter().rev().fold(0, |n, x| n << 8 | u64::from(*x)))
}

fn is_bolt(bytes: &[u8]) -> bool {
    le(bytes, 16, 4) == Some(u64::from(BOLT_MAGIC))
}

/// Calls `found` with each key, value and "is a bucket" flag of the tree that starts at `page`,
/// a slice beginning with a page header. A damaged file ends the walk; it can't loop it.
fn walk<'a>(file: &'a [u8], size: usize, page: &'a [u8], seen: &mut HashSet<u64>, found: &mut dyn FnMut(&'a [u8], &'a [u8], bool)) -> Option<()> {
    let flags = le(page, 8, 2)?;
    for i in 0..le(page, 10, 2)? as usize {
        let at = 16 + i * 16;
        if flags & 0x01 != 0 {
            let id = le(page, at + 8, 8)?;
            // Each page belongs to one place in the tree.
            if !seen.insert(id) {
                return None;
            }
            let child = file.get(usize::try_from(id).ok()?.checked_mul(size)?..)?;
            walk(file, size, child, seen, found)?;
        } else if flags & 0x02 != 0 {
            let start = at + le(page, at + 4, 4)? as usize;
            let key_end = start.checked_add(le(page, at + 8, 4)? as usize)?;
            let value_end = key_end.checked_add(le(page, at + 12, 4)? as usize)?;
            found(page.get(start..key_end)?, page.get(key_end..value_end)?, le(page, at, 4)? & 1 != 0);
        }
    }
    Some(())
}

/// The values of the bucket `name` of a bbolt database, as it was last saved.
fn bolt_bucket<'a>(file: &'a [u8], name: &[u8]) -> Option<Vec<&'a [u8]>> {
    let size = usize::try_from(le(file, 24, 4)?).ok().filter(|s| s.is_power_of_two() && (512..=65536).contains(s))?;
    // Two meta pages, written in turn: the whole one with the later transaction counts.
    let root = [0, size]
        .iter()
        .filter_map(|&at| {
            let meta = file.get(at + 16..at + 80)?;
            let sum = meta[..56].iter().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x100_0000_01b3));
            (le(meta, 0, 4)? == u64::from(BOLT_MAGIC) && le(meta, 56, 8)? == sum).then_some((le(meta, 48, 8)?, le(meta, 16, 8)?))
        })
        .max()?
        .1;
    let page = |id: u64| file.get(usize::try_from(id).ok()?.checked_mul(size)?..);
    let mut seen = HashSet::new();
    let mut bucket = None;
    walk(file, size, page(root)?, &mut seen, &mut |k, v, is_bucket| {
        if is_bucket && k == name {
            bucket = Some(v);
        }
    })?;
    let bucket = bucket?;
    // A small bucket is kept inside its own entry.
    let start = match le(bucket, 0, 8)? {
        0 => bucket.get(16..)?,
        id => page(id)?,
    };
    let mut values = Vec::new();
    walk(file, size, start, &mut seen, &mut |_, v, is_bucket| {
        if !is_bucket {
            values.push(v);
        }
    })?;
    Some(values)
}

/// Gopeed's `gopeed.db`. None if it isn't one, or is damaged.
fn parse_gopeed(bytes: &[u8]) -> Option<ImportList> {
    let mut tasks: Vec<serde_json::Value> = bolt_bucket(bytes, b"task")?.iter().filter_map(|v| serde_json::from_slice(v).ok()).collect();
    // The database is in order of its random ids; the list should be in the order added.
    tasks.sort_by(|a, b| a["createdAt"].as_str().cmp(&b["createdAt"].as_str()));
    let mut list = ImportList::default();
    let mut seen = HashSet::new();
    for (at, task) in tasks.iter().enumerate() {
        let (req, opts) = (&task["meta"]["req"], &task["meta"]["opts"]);
        let Some(link) = req["url"].as_str() else { continue };
        let mut entry = ImportEntry {
            name: opts["name"].as_str().or_else(|| task["meta"]["res"]["files"][0]["name"].as_str()).and_then(clean_name),
            dir: opts["path"].as_str().and_then(local_dir),
            // It lays out a file in full before it has it all.
            unfinished: task["status"].as_str() != Some("done"),
            ..Default::default()
        };
        if let Some(headers) = req["extra"]["header"].as_object() {
            for name in ["Referer", "User-Agent"] {
                if let Some(v) = headers.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).and_then(|(_, v)| v.as_str()) {
                    header(&mut entry, name, v);
                }
            }
        }
        take(&mut list, &mut seen, at + 1, entry, link, task["protocol"].as_str() == Some("http"));
    }
    Some(list)
}

/// What a browser remembers, given newest first, as a list with the oldest first.
fn from_browser(found: Vec<browsers::BrowserDownload>) -> ImportList {
    let mut list = ImportList::default();
    let mut seen = HashSet::new();
    let mut sizes = std::collections::HashMap::new();
    for (at, d) in found.into_iter().enumerate() {
        let path = Path::new(&d.target);
        let mut entry = ImportEntry {
            name: clean_name(&d.target),
            dir: path.parent().and_then(|p| local_dir(&p.to_string_lossy())),
            unfinished: !d.complete,
            stopped: d.stopped,
            ..Default::default()
        };
        if supported(&d.page).is_some() {
            header(&mut entry, "Referer", &util::without_password(&d.page));
        }
        // Newest first: the size that goes with a repeated link is the one that was kept.
        sizes.entry(d.url.trim().to_string()).or_insert(d.size);
        take(&mut list, &mut seen, at + 1, entry, &d.url, true);
    }
    list.entries.reverse();
    // A file of another size has been replaced since: not the download any more.
    for e in &mut list.entries {
        let size = sizes.get(&e.url).copied().unwrap_or(0);
        if !e.unfinished {
            e.done = finished_file(e).filter(|p| size == 0 || std::fs::metadata(p).is_ok_and(|m| m.len() == size));
            e.gone = e.done.is_none();
        }
    }
    list
}

/// Reads the text of a list. Looks at nothing outside it.
pub fn parse_list(text: &str) -> ImportList {
    if let Some(list) = parse_json(text) {
        return list;
    }
    let mut list = ImportList::default();
    let mut seen = HashSet::new();
    // IDM writes each download between a "<" line and a ">" line.
    let idm = text.lines().map(str::trim).find(|l| !l.is_empty()) == Some("<");
    // The download that the option lines after it belong to.
    let mut open: Option<ImportEntry> = None;
    // IDM: the next line is the link.
    let mut wants_link = false;
    let close = |list: &mut ImportList, open: &mut Option<ImportEntry>| {
        if let Some(e) = open.take() {
            if list.entries.len() < MAX_ENTRIES {
                list.entries.push(e);
            } else {
                list.over_limit += 1;
            }
        }
    };
    for (at, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if idm {
            match trimmed {
                "<" => {
                    close(&mut list, &mut open);
                    wants_link = true;
                    continue;
                }
                ">" => {
                    close(&mut list, &mut open);
                    wants_link = false;
                    continue;
                }
                _ => {}
            }
            if !wants_link {
                if let Some(e) = open.as_mut() {
                    option(e, trimmed, true);
                }
                continue;
            }
            wants_link = false;
        } else if line.starts_with([' ', '\t']) {
            if let Some(e) = open.as_mut() {
                option(e, trimmed, false);
                continue;
            }
            // Indented with nothing above it to belong to: perhaps a link, pasted so.
            if supported(trimmed).is_none() {
                continue;
            }
        } else if trimmed.starts_with('#') {
            continue;
        }
        close(&mut list, &mut open);
        // aria2 lists a file's mirrors on one line, tabs between them: the first that will do.
        match trimmed.split('\t').find_map(supported) {
            Some(url) if seen.insert(util::without_password(url)) => {
                open = Some(ImportEntry { url: url.to_string(), ..Default::default() });
            }
            Some(_) => list.skip(at + 1, trimmed, SkipReason::Repeated),
            None => {
                let link = url::Url::parse(trimmed).is_ok_and(|u| u.scheme().len() > 1);
                list.skip(at + 1, trimmed, if link { SkipReason::Unsupported } else { SkipReason::NotALink });
            }
        }
    }
    close(&mut list, &mut open);
    list
}

/// Whether an aria2 control file says every piece has arrived. aria2 keeps one beside a
/// finished file when it was told to remember finished downloads.
fn control_says_complete(bytes: &[u8]) -> bool {
    let number = |from: usize, len: usize| -> Option<u64> {
        bytes.get(from..from.checked_add(len)?).map(|b| b.iter().fold(0, |n, x| n << 8 | u64::from(*x)))
    };
    let read = || -> Option<bool> {
        if number(0, 2)? != 1 {
            return Some(false);
        }
        let hash = number(6, 4)? as usize;
        let at = 10usize.checked_add(hash)?;
        let piece = number(at, 4)?;
        let total = number(at + 4, 8)?;
        let len = number(at + 20, 4)? as usize;
        let field = bytes.get(at + 24..(at + 24).checked_add(len)?)?;
        if piece == 0 || total == 0 {
            return Some(false);
        }
        let pieces = total.div_ceil(piece);
        Some((len as u64) * 8 >= pieces && (0..pieces as usize).all(|i| field[i / 8] & (0x80 >> (i % 8)) != 0))
    };
    read().unwrap_or(false)
}

/// The finished file of `entry`, if it is where the other program put it.
fn finished_file(entry: &ImportEntry) -> Option<PathBuf> {
    let dir = entry.dir.as_ref()?;
    let name = entry.name.clone().or_else(|| util::filename_from_url(&entry.url))?;
    let path = dir.join(&name);
    let meta = std::fs::metadata(&path).ok().filter(|m| m.is_file() && m.len() > 0)?;
    let control = dir.join(format!("{name}.aria2"));
    match std::fs::metadata(&control) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Some(path),
        // Read only if it is the size such a file is.
        Ok(c) if c.len() < 4 * 1024 * 1024 && meta.len() > 0 => {
            std::fs::read(&control).ok().filter(|b| control_says_complete(b)).map(|_| path)
        }
        _ => None,
    }
}

impl Engine {
    /// Reads another program's list, and marks what is already here or already finished.
    pub fn read_list(&self, path: &Path) -> Result<ImportList> {
        use std::io::Read as _;
        let mut bytes = Vec::new();
        std::fs::File::open(path)?.take(MAX_BYTES + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_BYTES {
            bail!("the file is too large to be a download list");
        }
        let mut list = if is_bolt(&bytes) {
            parse_gopeed(&bytes).context("this database can't be read")?
        } else {
            let text = util::decode_text(&bytes);
            if text.contains('\0') {
                bail!("this isn't a text file");
            }
            parse_list(&text)
        };
        let known = self.known_links();
        for e in &mut list.entries {
            e.listed = known.contains(&util::without_password(&e.url));
            if !e.listed && !e.unfinished {
                e.done = finished_file(e);
            }
        }
        Ok(list)
    }

    /// Reads the download list of one browser profile.
    pub fn read_browser(&self, source: &browsers::BrowserSource) -> Result<ImportList> {
        let mut list = from_browser(browsers::read(source)?);
        let known = self.known_links();
        for e in &mut list.entries {
            e.listed = known.contains(&util::without_password(&e.url));
        }
        Ok(list)
    }

    fn known_links(&self) -> HashSet<String> {
        self.0.items.read().iter().map(|i| util::without_password(&i.rec.lock().url)).collect()
    }

    /// Adds entries paused, or as done where their file is finished. A link already on the
    /// list is passed over. Returns how many were added.
    pub fn add_list(&self, entries: &[ImportEntry]) -> usize {
        let inner = &self.0;
        let settings = self.settings();
        let mut added = 0;
        {
            let mut items = inner.items.write();
            let mut known = HashSet::new();
            // Names taken in each folder, so two downloads don't share a file.
            let mut taken: HashSet<(PathBuf, String)> = HashSet::new();
            for i in items.iter() {
                let r = i.rec.lock();
                known.insert(util::without_password(&r.url));
                taken.insert((r.save_dir.clone(), r.file_name.to_lowercase()));
            }
            for e in entries {
                if supported(&e.url).is_none() || !known.insert(util::without_password(&e.url)) {
                    continue;
                }
                let base = e.name.clone().or_else(|| util::filename_from_url(&e.url)).unwrap_or_else(|| "download".into());
                let base = util::sanitize_filename(&base);
                let done = e.done.as_ref().and_then(|p| Some((p, std::fs::metadata(p).ok()?)));
                let (dir, name) = match &done {
                    Some((path, _)) => {
                        let Some(dir) = path.parent() else { continue };
                        (dir.to_path_buf(), base)
                    }
                    None => {
                        // Its own folder only inside the download folder; a list may not
                        // choose where else on the PC a file is written.
                        let dir = e.dir.clone().filter(|d| d.starts_with(&settings.download_dir)).unwrap_or_else(|| settings.folder_for(&base));
                        let name = util::unique_name(&dir, &base, |c| taken.contains(&(dir.clone(), c.to_lowercase())));
                        (dir, name)
                    }
                };
                taken.insert((dir.clone(), name.to_lowercase()));
                let size = done.as_ref().map(|(_, m)| m.len());
                let finished_at = done.as_ref().map(|(_, m)| {
                    m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or_else(util::now_unix, |d| d.as_secs() as i64)
                });
                let page_url = e.headers.iter().find(|(k, v)| k == "Referer" && supported(v).is_some()).map(|(_, v)| v.clone()).unwrap_or_default();
                let rec = DownloadRecord {
                    id: inner.next_id.fetch_add(1, Relaxed),
                    url: e.url.clone(),
                    file_name: name,
                    save_dir: dir,
                    total_size: size,
                    resumable: false,
                    segments: size.map(|n| vec![Segment { start: 0, end: n, downloaded: n }]).unwrap_or_default(),
                    status: if done.is_some() { Status::Completed } else { Status::Stopped },
                    added_at: util::now_unix(),
                    completed_at: finished_at,
                    failed_at: None,
                    after: 0,
                    tags: Vec::new(),
                    active_secs: 0,
                    active_ms: 0,
                    connections: settings.connections.clamp(1, 32),
                    speed_limit_kbps: 0,
                    in_order: false,
                    queue_id: None,
                    queue_pos: None,
                    headers: e.headers.clone(),
                    validator: None,
                    checksum_lookup: false,
                    checksum: None,
                    checksum_ok: None,
                    signature: None,
                    unpacked_to: None,
                    zip: None,
                    mirrors: Vec::new(),
                    finish_by: None,
                    pace: PaceState::Ok,
                    checksum_source: None,
                    checksum_checking: false,
                    start_at: None,
                    start_set_at: None,
                    stream: None,
                    video: None,
                    page_url,
                    page_title: String::new(),
                    watch: false,
                    watch_checked: 0,
                    newer: None,
                    group: None,
                };
                items.push(Item::new(rec));
                added += 1;
            }
        }
        if added > 0 {
            inner.generation.fetch_add(1, Relaxed);
            inner.mark_dirty();
            inner.repaint();
        }
        added
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ARIA2: &str = include_str!("import_fixtures/aria2.session");
    const IDM: &str = include_str!("import_fixtures/idm.ef2");

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("downtrail-import-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_real_aria2_session_is_read() {
        let list = parse_list(ARIA2);
        assert_eq!(list.skipped, Vec::new());
        assert_eq!(list.entries.len(), 5);
        let renamed = &list.entries[1];
        assert_eq!(renamed.url, "http://127.0.0.1:18766/big-one.bin");
        assert_eq!(renamed.name.as_deref(), Some("Renamed file.bin"));
        assert_eq!(renamed.dir.as_deref(), Some(Path::new("C:/Downloads/aria2")));
        assert_eq!(renamed.headers, vec![("Referer".to_string(), "http://127.0.0.1:18766/page.html".to_string()), ("User-Agent".to_string(), "TestAgent/1.0".to_string())]);
        // The first mirror, and no cookie.
        assert_eq!(list.entries[2].url, "http://127.0.0.1:18766/big-two.zip");
        assert!(list.entries[2].headers.is_empty());
        assert_eq!(list.entries[4].url, "ftp://127.0.0.1:18767/pub/file.iso");
    }

    #[test]
    fn a_real_idm_export_is_read() {
        let list = parse_list(IDM);
        assert_eq!(list.skipped, Vec::new());
        assert!(!list.entries.is_empty());
        assert!(list.entries.iter().all(|e| e.url.starts_with("http") && e.name.is_none() && e.dir.is_none()));
    }

    /// Written by Gopeed 2.0.0: one finished download among four, under a made-up profile.
    const GOPEED: &[u8] = include_bytes!("import_fixtures/gopeed.db");

    #[test]
    fn a_real_gopeed_database_is_read() {
        assert!(is_bolt(GOPEED));
        let list = parse_gopeed(GOPEED).unwrap();
        assert_eq!(list.skipped, Vec::new());
        let urls: Vec<&str> = list.entries.iter().map(|e| e.url.rsplit('/').next().unwrap()).collect();
        assert_eq!(urls, ["alpha.bin", "bravo.zip", "charlie%20file.pdf", "missing.iso"]);
        let bravo = &list.entries[1];
        assert_eq!(bravo.name.as_deref(), Some("bravo.zip"));
        assert_eq!(bravo.dir.as_deref(), Some(Path::new("C:/Users/Public/dt-fixture/files")));
        // Not its cookie.
        assert_eq!(bravo.headers, vec![("Referer".to_string(), "http://127.0.0.1:18770/page.html".to_string()), ("User-Agent".to_string(), "TestAgent/1.0".to_string())]);
        assert_eq!(list.entries[2].name.as_deref(), Some("renamed charlie.pdf"));
        assert_eq!(list.entries.iter().map(|e| e.unfinished).collect::<Vec<_>>(), [false, false, false, true]);
    }

    #[test]
    fn a_damaged_database_is_refused_without_a_crash() {
        for len in [0, 20, 100, 4096, 8192, GOPEED.len() / 2] {
            let _ = parse_gopeed(&GOPEED[..len]);
        }
        // Every byte of the page tree wrong in turn, a stride at a time.
        for at in (0..GOPEED.len()).step_by(37) {
            let mut bad = GOPEED.to_vec();
            bad[at] ^= 0xff;
            let _ = parse_gopeed(&bad);
        }
        assert!(parse_gopeed(&GOPEED[..100]).is_none());
    }

    /// Made as AB Download Manager 1.12.0's source writes it: no file of its own to read.
    #[test]
    fn downloads_copied_as_json_from_ab_download_manager_are_read() {
        let text = r#"[{"type":"http","link":"http://a/one.bin","downloadPage":"http://a/page","userAgent":"UA/1","password":"secret"},
            {"type":"http","link":"http://a/two.zip","headers":{"referer":"http://a/ref","Cookie":"s=1","Authorization":"Basic x"}},
            {"type":"hls","link":"https://a/list.m3u8"},{"type":"http","link":"magnet:?xt=urn:btih:abc"},{"type":"http","link":"http://a/one.bin"}]"#;
        let list = parse_list(text);
        assert_eq!(list.entries.len(), 3);
        assert_eq!(list.entries[0].headers, vec![("Referer".to_string(), "http://a/page".to_string()), ("User-Agent".to_string(), "UA/1".to_string())]);
        assert_eq!(list.entries[1].headers, vec![("Referer".to_string(), "http://a/ref".to_string())]);
        assert_eq!(list.skipped.iter().map(|s| (s.line, s.reason)).collect::<Vec<_>>(), [(4, SkipReason::Unsupported), (5, SkipReason::Repeated)]);
        // A single download is copied without the list around it.
        assert_eq!(parse_list(r#"{"type":"http","link":"http://a/b"}"#).entries.len(), 1);
    }

    /// `DOWNTRAIL_GOPEED_DB=<file> cargo test --ignored any_gopeed` reads one of your own.
    #[test]
    #[ignore]
    fn any_gopeed_database() {
        let bytes = std::fs::read(std::env::var("DOWNTRAIL_GOPEED_DB").unwrap()).unwrap();
        let list = parse_gopeed(&bytes).unwrap();
        println!("{} read, {} left out", list.entries.len(), list.skipped_count);
    }

    #[test]
    fn damaged_empty_and_wrong_files_add_nothing() {
        for text in ["", "\r\n\r\n", "# only a comment\n", "  out=a.zip\n  dir=C:/x\n"] {
            let list = parse_list(text);
            assert!(list.entries.is_empty() && list.skipped_count == 0, "{text:?}");
        }
        let list = parse_list("{\"downloads\": []}\nnot a link\nmagnet:?xt=urn:btih:abc\nsftp://host/a\nC:\\file.txt\nhttp://a/b\nhttp://a/b\n");
        assert_eq!(list.entries.len(), 1);
        let why: Vec<SkipReason> = list.skipped.iter().map(|s| s.reason).collect();
        use SkipReason::*;
        assert_eq!(why, vec![NotALink, NotALink, Unsupported, Unsupported, NotALink, Repeated]);
        // Cut off in the middle of a download.
        assert_eq!(parse_list("<\r\nhttp://a/b\r\nrefer").entries.len(), 1);
    }

    #[test]
    fn unsafe_names_folders_and_options_are_not_taken() {
        let list = parse_list("http://a/x\n out=..\\..\\evil.exe\n dir=\\\\server\\share\n on-download-complete=calc.exe\n header=Cookie: s=1\nhttp://a/y\n out=..\n dir=C:/a/../Windows\nhttp://a/z\n out=NUL\n dir=relative/path\n");
        assert_eq!(list.entries[0].name.as_deref(), Some("evil.exe"));
        assert_eq!(list.entries[1].name, None);
        assert_eq!(list.entries[2].name.as_deref(), Some("_NUL"));
        assert!(list.entries.iter().all(|e| e.dir.is_none() && e.headers.is_empty()));
    }

    #[test]
    fn a_browsers_finished_and_vanished_downloads_are_told_apart() {
        let dir = folder("browser");
        std::fs::write(dir.join("there.bin"), b"12345678").unwrap();
        std::fs::write(dir.join("replaced.bin"), b"other").unwrap();
        let one = |url: &str, name: &str, complete| browsers::BrowserDownload {
            url: url.into(),
            target: dir.join(name).display().to_string(),
            complete,
            stopped: url.ends_with("/half"),
            // An older copy of the same link had another size.
            size: if name == "older-copy.bin" { 99 } else { 8 },
            page: "http://user:secret@a/page".into(),
        };
        let list = from_browser(vec![
            one("http://a/there", "there.bin", true),
            one("http://a/gone", "gone.bin", true),
            one("http://a/replaced", "replaced.bin", true),
            one("http://a/half", "half.bin", false),
            one("blob:http://a/1234", "x.bin", true),
            one("http://a/there", "older-copy.bin", true),
        ]);
        let got: Vec<_> = list.entries.iter().map(|e| (e.url.rsplit('/').next().unwrap(), e.done.is_some(), e.gone, e.unfinished)).collect();
        assert_eq!(got, [("half", false, false, true), ("replaced", false, true, false), ("gone", false, true, false), ("there", true, false, false)]);
        assert_eq!(list.skipped.len(), 2);
        assert_eq!(list.entries.iter().map(|e| e.stopped).collect::<Vec<_>>(), [true, false, false, false]);
        assert!(!list.entries[0].headers[0].1.contains("secret"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_very_long_list_stops_at_the_limit() {
        let text: String = (0..MAX_ENTRIES + 5).map(|i| format!("http://a/{i}\n")).collect();
        let list = parse_list(&text);
        assert_eq!((list.entries.len(), list.over_limit), (MAX_ENTRIES, 5));
        let junk = parse_list(&"junk\n".repeat(1000));
        assert_eq!((junk.skipped.len(), junk.skipped_count), (MAX_SKIPPED, 1000));
    }

    #[test]
    fn an_aria2_control_file_tells_whether_a_file_is_whole() {
        // The one aria2 left beside its finished 2000-byte download.
        let mut done = vec![0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x10, 0, 0, 0, 0, 0, 0, 0, 0, 7, 0xd0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0x80, 0, 0, 0, 0];
        assert!(control_says_complete(&done));
        done[34] = 0;
        assert!(!control_says_complete(&done));
        assert!(!control_says_complete(&done[..20]));
        assert!(!control_says_complete(&[0xff; 64]));
    }

    #[test]
    fn importing_twice_adds_nothing_and_finished_files_are_left_alone() {
        let rt = tokio::runtime::Builder::new_multi_thread().enable_all().build().unwrap();
        let dir = folder("twice");
        let engine = Engine::with_data_file(rt.handle().clone(), dir.join("state.json"));
        let mut settings = engine.settings();
        settings.download_dir = dir.join("downloads");
        settings.sort_by_type = false;
        engine.update_settings(settings);
        let theirs = dir.join("theirs");
        std::fs::create_dir_all(&theirs).unwrap();
        std::fs::write(theirs.join("whole.bin"), b"finished").unwrap();
        // Allotted in full by aria2, with its control file: not finished.
        std::fs::write(theirs.join("part.bin"), b"partial!").unwrap();
        std::fs::write(theirs.join("part.bin.aria2"), b"not a whole one").unwrap();
        let at = theirs.display();
        let file = dir.join("session");
        std::fs::write(&file, format!("http://a/whole.bin\n dir={at}\nhttp://a/part.bin\n dir={at}\nhttp://b/part.bin\n")).unwrap();

        let list = engine.read_list(&file).unwrap();
        assert_eq!(list.entries.iter().map(|e| e.done.is_some()).collect::<Vec<_>>(), [true, false, false]);
        assert_eq!(engine.add_list(&list.entries), 3);
        let rows: Vec<DownloadRecord> = engine.items().iter().map(|i| i.rec.lock().clone()).collect();
        assert_eq!(rows[0].status, Status::Completed);
        assert_eq!((rows[0].path(), rows[0].total_size), (theirs.join("whole.bin"), Some(8)));
        // Unfinished ones come to Downtrail's folder, paused, under names of their own.
        assert!(rows[1..].iter().all(|r| r.status == Status::Stopped && r.save_dir == dir.join("downloads")));
        assert_ne!(rows[1].file_name, rows[2].file_name);

        let again = engine.read_list(&file).unwrap();
        assert!(again.entries.iter().all(|e| e.listed));
        assert_eq!(engine.add_list(&again.entries), 0);
        assert_eq!(std::fs::read(theirs.join("part.bin")).unwrap(), b"partial!");

        std::fs::write(&file, [0u8, 1, 2, 3]).unwrap();
        assert!(engine.read_list(&file).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}

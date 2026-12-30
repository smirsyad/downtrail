//! The download lists web browsers keep: Chrome and its relatives in a `History` database,
//! Firefox in `places.sqlite`. Both are SQLite, read with the copy of SQLite that is part of
//! Windows. Only the downloads are asked for, from a temporary copy (the browser may have the
//! file open) that is deleted straight away. No cookies, and no other history.

use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Family {
    Chromium,
    Firefox,
}

/// One profile of one browser, with a download list to read.
#[derive(Clone, Debug, PartialEq)]
pub struct BrowserSource {
    /// "Chrome", or "Chrome (Profile 2)" for a profile other than the first.
    pub label: String,
    pub family: Family,
    pub file: PathBuf,
}

/// One download as a browser remembers it.
#[derive(Debug, Default, PartialEq)]
pub(super) struct BrowserDownload {
    pub url: String,
    /// The full path it was saved to.
    pub target: String,
    /// The browser says it got all of it.
    pub complete: bool,
    /// It was cancelled, or the browser blocked it as dangerous: not one to fetch again unasked.
    pub stopped: bool,
    /// Its size, or 0 when not known.
    pub size: u64,
    /// The page it was on.
    pub page: String,
}

/// The browser profiles on this PC that have a download list.
pub fn sources() -> Vec<BrowserSource> {
    let dir = |var| std::env::var_os(var).map(PathBuf::from);
    match (dir("LOCALAPPDATA"), dir("APPDATA")) {
        (Some(local), Some(roaming)) if cfg!(windows) => sources_in(&local, &roaming),
        _ => Vec::new(),
    }
}

fn folders(dir: &Path) -> Vec<(String, PathBuf)> {
    let mut found: Vec<(String, PathBuf)> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_dir())
        .map(|e| (e.file_name().to_string_lossy().into_owned(), e.path()))
        .collect();
    found.sort();
    found
}

fn sources_in(local: &Path, roaming: &Path) -> Vec<BrowserSource> {
    let mut all = Vec::new();
    let chromium = [
        ("Chrome", local.join("Google/Chrome/User Data")),
        ("Edge", local.join("Microsoft/Edge/User Data")),
        ("Brave", local.join("BraveSoftware/Brave-Browser/User Data")),
        ("Vivaldi", local.join("Vivaldi/User Data")),
        ("Chromium", local.join("Chromium/User Data")),
        // Opera keeps its one profile in the folder itself.
        ("Opera", roaming.join("Opera Software/Opera Stable")),
        ("Opera GX", roaming.join("Opera Software/Opera GX Stable")),
    ];
    for (name, root) in chromium {
        if root.join("History").is_file() {
            all.push(BrowserSource { label: name.into(), family: Family::Chromium, file: root.join("History") });
        }
        for (profile, path) in folders(&root) {
            if (profile == "Default" || profile.starts_with("Profile ")) && path.join("History").is_file() {
                let label = if profile == "Default" { name.into() } else { format!("{name} ({profile})") };
                all.push(BrowserSource { label, family: Family::Chromium, file: path.join("History") });
            }
        }
    }
    let firefox: Vec<_> = folders(&roaming.join("Mozilla/Firefox/Profiles")).into_iter().filter(|(_, p)| p.join("places.sqlite").is_file()).collect();
    let several = firefox.len() > 1;
    for (folder, path) in firefox {
        // "x1y2z3.default-release": the part after the dot is the profile's name.
        let profile = folder.split_once('.').map_or(folder.as_str(), |(_, n)| n);
        let label = if several { format!("Firefox ({profile})") } else { "Firefox".into() };
        all.push(BrowserSource { label, family: Family::Firefox, file: path.join("places.sqlite") });
    }
    all
}

const COPY_PREFIX: &str = "downtrail-browser-";

/// Removes copies left behind by a run that ended while reading one: they hold what the browser's
/// database holds. One just made may belong to a copy of the app that is reading it now.
pub(super) fn remove_old_copies() {
    remove_copies_in(&std::env::temp_dir(), std::time::Duration::from_secs(600));
}

fn remove_copies_in(temp: &Path, age: std::time::Duration) {
    for (name, path) in folders(temp) {
        let old = std::fs::metadata(&path).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|a| a >= age);
        if name.starts_with(COPY_PREFIX) && old {
            let _ = std::fs::remove_dir_all(path);
        }
    }
}

/// A private copy of a database and the files that belong to it, removed when dropped.
struct Copy {
    dir: PathBuf,
    file: PathBuf,
}

impl Copy {
    fn of(source: &Path) -> std::io::Result<Self> {
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
        let dir = std::env::temp_dir().join(format!("{COPY_PREFIX}{}-{nanos}", std::process::id()));
        std::fs::create_dir(&dir)?;
        let copy = Self { file: dir.join("db"), dir };
        std::fs::copy(source, &copy.file)?;
        // What the browser hasn't folded into the database yet.
        for suffix in ["-wal", "-journal"] {
            let mut from = source.as_os_str().to_owned();
            from.push(suffix);
            if Path::new(&from).is_file() {
                std::fs::copy(&from, copy.dir.join(format!("db{suffix}")))?;
            }
        }
        Ok(copy)
    }
}

impl Drop for Copy {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// Newest first; a browser keeps no more than this is worth reading.
const CHROMIUM: &str = "SELECT (SELECT c.url FROM downloads_url_chains c WHERE c.id = d.id ORDER BY c.chain_index LIMIT 1), \
     d.target_path, d.state = 1, d.total_bytes, COALESCE(NULLIF(d.tab_url, ''), d.referrer), \
     d.state = 2 OR (d.state != 1 AND d.danger_type IN (2, 3, 7, 8)) \
     FROM downloads d ORDER BY d.start_time DESC LIMIT 20000";

const FIREFOX: &str = "SELECT p.url, a.content, (SELECT m.content FROM moz_annos m \
     JOIN moz_anno_attributes mn ON mn.id = m.anno_attribute_id \
     WHERE m.place_id = p.id AND mn.name = 'downloads/metaData') \
     FROM moz_annos a JOIN moz_anno_attributes n ON n.id = a.anno_attribute_id \
     JOIN moz_places p ON p.id = a.place_id \
     WHERE n.name = 'downloads/destinationFileURI' ORDER BY a.dateAdded DESC LIMIT 20000";

/// The size of a file on a drive of this PC; a network path isn't touched.
fn local_len(path: &str) -> Option<u64> {
    let on_a_drive = matches!(Path::new(path).components().next(), Some(std::path::Component::Prefix(p)) if matches!(p.kind(), std::path::Prefix::Disk(_)));
    on_a_drive.then(|| std::fs::metadata(path).ok().map(|m| m.len())).flatten()
}

/// The downloads of one profile, newest first.
pub(super) fn read(source: &BrowserSource) -> anyhow::Result<Vec<BrowserDownload>> {
    let copy = Copy::of(&source.file)?;
    let db = sqlite::Db::open(&copy.file)?;
    let mut found = Vec::new();
    match source.family {
        Family::Chromium => db.each(CHROMIUM, |row| {
            found.push(BrowserDownload {
                url: row.text(0),
                target: row.text(1),
                complete: row.int(2) == 1,
                size: u64::try_from(row.int(3)).unwrap_or(0),
                page: row.text(4),
                stopped: row.int(5) == 1,
            });
        })?,
        Family::Firefox => db.each(FIREFOX, |row| {
            let meta: serde_json::Value = serde_json::from_str(&row.text(2)).unwrap_or_default();
            let target = url::Url::parse(&row.text(1)).ok().and_then(|u| u.to_file_path().ok()).map(|p| p.display().to_string()).unwrap_or_default();
            // Firefox doesn't always note how a download ended. While one is running or
            // paused, an empty file stands where it will go.
            let complete = match meta["state"].as_i64() {
                Some(state) => state == 1,
                None => !local_len(&target).is_some_and(|len| len == 0),
            };
            found.push(BrowserDownload {
                url: row.text(0),
                target,
                complete,
                // Cancelled, or blocked (by parental controls or as unsafe).
                stopped: matches!(meta["state"].as_i64(), Some(3 | 6 | 8)),
                size: meta["fileSize"].as_u64().unwrap_or(0),
                page: String::new(),
            });
        })?,
    }
    Ok(found)
}

/// The few calls needed of the SQLite that Windows carries.
#[cfg(windows)]
pub(super) mod sqlite {
    use anyhow::{bail, Result};
    use std::ffi::{c_char, c_int, c_void, CString};
    use std::path::Path;

    type Handle = *mut c_void;

    #[link(name = "kernel32")]
    extern "system" {
        fn LoadLibraryExW(name: *const u16, file: *const c_void, flags: u32) -> Handle;
        fn GetProcAddress(module: Handle, name: *const u8) -> *const c_void;
    }

    struct Api {
        open: unsafe extern "system" fn(*const c_char, *mut Handle, c_int, *const c_char) -> c_int,
        prepare: unsafe extern "system" fn(Handle, *const c_char, c_int, *mut Handle, *mut *const c_char) -> c_int,
        step: unsafe extern "system" fn(Handle) -> c_int,
        text: unsafe extern "system" fn(Handle, c_int) -> *const u8,
        bytes: unsafe extern "system" fn(Handle, c_int) -> c_int,
        int: unsafe extern "system" fn(Handle, c_int) -> i64,
        finalize: unsafe extern "system" fn(Handle) -> c_int,
        close: unsafe extern "system" fn(Handle) -> c_int,
    }

    fn api() -> Option<&'static Api> {
        static API: std::sync::OnceLock<Option<Api>> = std::sync::OnceLock::new();
        API.get_or_init(|| unsafe {
            let name: Vec<u16> = "winsqlite3.dll\0".encode_utf16().collect();
            // From System32 only, never a file of that name lying beside the program.
            let module = LoadLibraryExW(name.as_ptr(), std::ptr::null(), 0x0800);
            if module.is_null() {
                return None;
            }
            macro_rules! find {
                ($symbol:literal) => {{
                    let p = GetProcAddress(module, concat!($symbol, "\0").as_ptr());
                    if p.is_null() {
                        return None;
                    }
                    std::mem::transmute::<*const c_void, _>(p)
                }};
            }
            Some(Api {
                open: find!("sqlite3_open_v2"),
                prepare: find!("sqlite3_prepare_v2"),
                step: find!("sqlite3_step"),
                text: find!("sqlite3_column_text"),
                bytes: find!("sqlite3_column_bytes"),
                int: find!("sqlite3_column_int64"),
                finalize: find!("sqlite3_finalize"),
                close: find!("sqlite3_close"),
            })
        })
        .as_ref()
    }

    pub struct Db(Handle, &'static Api);

    pub struct Row(Handle, &'static Api);

    impl Row {
        pub fn text(&self, column: c_int) -> String {
            // SAFETY: the statement is on a row; the text stays put until the next step.
            unsafe {
                let p = (self.1.text)(self.0, column);
                if p.is_null() {
                    return String::new();
                }
                let len = usize::try_from((self.1.bytes)(self.0, column)).unwrap_or(0);
                String::from_utf8_lossy(std::slice::from_raw_parts(p, len)).into_owned()
            }
        }

        pub fn int(&self, column: c_int) -> i64 {
            // SAFETY: as above.
            unsafe { (self.1.int)(self.0, column) }
        }
    }

    impl Db {
        /// Opens a database for reading and writing: a copy, which may need its log folded in.
        pub fn open(path: &Path) -> Result<Self> {
            Self::open_with(path, 0x02)
        }

        pub(super) fn open_with(path: &Path, flags: c_int) -> Result<Self> {
            let Some(api) = api() else { bail!("this Windows has no winsqlite3.dll") };
            let name = CString::new(path.to_string_lossy().as_bytes())?;
            let mut db: Handle = std::ptr::null_mut();
            // SAFETY: a terminated name and a place for the handle.
            let code = unsafe { (api.open)(name.as_ptr(), &mut db, flags, std::ptr::null()) };
            let db = Self(db, api);
            if code != 0 {
                bail!("the browser's list can't be opened (SQLite {code})");
            }
            Ok(db)
        }

        /// Runs one statement, handing each row to `row`.
        pub fn each(&self, sql: &str, mut row: impl FnMut(&Row)) -> Result<()> {
            let sql = CString::new(sql)?;
            let mut statement: Handle = std::ptr::null_mut();
            // SAFETY: an open database, terminated SQL, and a place for the statement.
            let code = unsafe { (self.1.prepare)(self.0, sql.as_ptr(), -1, &mut statement, std::ptr::null_mut::<*const c_char>()) };
            if code != 0 {
                bail!("this isn't a download list that can be read (SQLite {code})");
            }
            let at = Row(statement, self.1);
            let last = loop {
                // SAFETY: a prepared statement, finalized only after the loop.
                match unsafe { (self.1.step)(statement) } {
                    100 => row(&at),
                    other => break other,
                }
            };
            // SAFETY: finalized once.
            unsafe { (self.1.finalize)(statement) };
            if last != 101 {
                bail!("the browser's list is damaged or busy (SQLite {last})");
            }
            Ok(())
        }
    }

    impl Drop for Db {
        fn drop(&mut self) {
            // SAFETY: closed once; a null handle is allowed.
            unsafe { (self.1.close)(self.0) };
        }
    }
}

#[cfg(not(windows))]
pub(super) mod sqlite {
    use anyhow::{bail, Result};

    pub struct Db;
    pub struct Row;

    impl Row {
        pub fn text(&self, _: i32) -> String {
            String::new()
        }
        pub fn int(&self, _: i32) -> i64 {
            0
        }
    }

    impl Db {
        pub fn open(_: &std::path::Path) -> Result<Self> {
            bail!("browser lists are read on Windows only")
        }
        pub fn each(&self, _: &str, _: impl FnMut(&Row)) -> Result<()> {
            Ok(())
        }
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    /// A database made by running the statements one by one.
    fn database(path: &Path, statements: &[&str]) {
        let db = sqlite::Db::open_with(path, 0x02 | 0x04).unwrap();
        for s in statements {
            db.each(s, |_| {}).unwrap();
        }
    }

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("downtrail-browsers-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn chromium_and_firefox_lists_are_found_and_read() {
        let dir = folder("read");
        let (local, roaming) = (dir.join("local"), dir.join("roaming"));
        let chrome = local.join("Google/Chrome/User Data");
        for p in ["Default", "Profile 2", "System Profile"] {
            std::fs::create_dir_all(chrome.join(p)).unwrap();
        }
        let history = chrome.join("Default/History");
        database(
            &history,
            &[
                "CREATE TABLE downloads (id INTEGER, target_path TEXT, state INTEGER, total_bytes INTEGER, referrer TEXT, tab_url TEXT, start_time INTEGER, danger_type INTEGER)",
                "CREATE TABLE downloads_url_chains (id INTEGER, chain_index INTEGER, url TEXT)",
                "INSERT INTO downloads VALUES (1, 'C:\\dl\\café.zip', 1, 8, 'http://a/ref', '', 10, 0), (2, 'C:\\dl\\b.bin', 4, 9, '', 'http://a/tab', 20, 0), (3, '', 2, 0, '', '', 5, 0), (4, '', 4, 0, '', '', 4, 7)",
                "INSERT INTO downloads_url_chains VALUES (1, 1, 'http://cdn/one?sig=1'), (1, 0, 'http://a/one'), (2, 0, 'http://a/two'), (3, 0, 'http://a/cancelled'), (4, 0, 'http://a/blocked')",
            ],
        );
        std::fs::copy(&history, chrome.join("Profile 2/History")).unwrap();
        std::fs::copy(&history, chrome.join("System Profile/History")).unwrap();
        let firefox = roaming.join("Mozilla/Firefox/Profiles/abc.default-release");
        std::fs::create_dir_all(&firefox).unwrap();
        database(
            &firefox.join("places.sqlite"),
            &[
                "CREATE TABLE moz_places (id INTEGER, url TEXT)",
                "CREATE TABLE moz_anno_attributes (id INTEGER, name TEXT)",
                "CREATE TABLE moz_annos (place_id INTEGER, anno_attribute_id INTEGER, content TEXT, dateAdded INTEGER)",
                "INSERT INTO moz_places VALUES (1, 'http://f/a.zip'), (2, 'http://f/visited-only')",
                "INSERT INTO moz_anno_attributes VALUES (1, 'downloads/destinationFileURI'), (2, 'downloads/metaData')",
                "INSERT INTO moz_annos VALUES (1, 1, 'file:///C:/dl/a%20b.zip', 5), (1, 2, '{\"state\":1,\"fileSize\":3}', 5)",
            ],
        );

        let found = sources_in(&local, &roaming);
        let labels: Vec<&str> = found.iter().map(|s| s.label.as_str()).collect();
        assert_eq!(labels, ["Chrome", "Chrome (Profile 2)", "Firefox"]);
        let chrome = read(&found[0]).unwrap();
        assert_eq!(
            chrome[..2],
            [
                BrowserDownload { url: "http://a/two".into(), target: "C:\\dl\\b.bin".into(), complete: false, stopped: false, size: 9, page: "http://a/tab".into() },
                BrowserDownload { url: "http://a/one".into(), target: "C:\\dl\\café.zip".into(), complete: true, stopped: false, size: 8, page: "http://a/ref".into() },
            ]
        );
        // One cancelled, one the browser blocked.
        assert_eq!(chrome[2..].iter().map(|d| (d.url.as_str(), d.stopped)).collect::<Vec<_>>(), [("http://a/cancelled", true), ("http://a/blocked", true)]);
        assert_eq!(read(&found[2]).unwrap(), [BrowserDownload { url: "http://f/a.zip".into(), target: "C:\\dl\\a b.zip".into(), complete: true, stopped: false, size: 3, page: String::new() }]);

        // A copy left behind goes; one just made, and anything else, stays.
        let temp = dir.join("temp");
        for name in ["downtrail-browser-1-2", "somebody-elses"] {
            std::fs::create_dir_all(temp.join(name)).unwrap();
        }
        remove_copies_in(&temp, std::time::Duration::from_secs(600));
        assert!(temp.join("downtrail-browser-1-2").exists());
        remove_copies_in(&temp, std::time::Duration::ZERO);
        assert!(!temp.join("downtrail-browser-1-2").exists() && temp.join("somebody-elses").exists());

        std::fs::write(&history, b"not a database at all, only some text").unwrap();
        assert!(read(&found[0]).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// `DOWNTRAIL_HISTORY=<History or places.sqlite> cargo test -- --ignored any_browser`
    #[test]
    #[ignore]
    fn any_browser_list() {
        let file = PathBuf::from(std::env::var("DOWNTRAIL_HISTORY").unwrap());
        let family = if file.ends_with("places.sqlite") { Family::Firefox } else { Family::Chromium };
        for d in read(&BrowserSource { label: "test".into(), family, file }).unwrap() {
            println!("{d:?}");
        }
    }
}

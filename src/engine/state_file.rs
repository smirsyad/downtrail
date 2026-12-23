//! The files the engine keeps between runs. The download list is written so that a power cut
//! leaves either the old one or the new one, the one before it is kept as a backup, and a file
//! that can't be read is set aside rather than written over.

use super::*;
use std::io::{ErrorKind, Write};
use std::path::Path;

/// What went wrong with the download list at startup, to tell the user.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StateTrouble {
    /// Damaged: the backup was loaded. The damaged file is kept at this path.
    Restored(PathBuf),
    /// Damaged and no readable backup: started empty. The damaged file is kept at this path.
    Lost(PathBuf),
    /// There, but it can't be read or moved: nothing is saved this run.
    Unreadable,
}

pub(super) struct Loaded {
    pub persist: Persist,
    pub trouble: Option<StateTrouble>,
}

pub(super) fn backup_of(path: &Path) -> PathBuf {
    path.with_extension("json.bak")
}

/// Writes `bytes` beside `path`, has them reach the disk, then swaps the file in. With
/// `keep_backup`, a second copy goes to `.json.bak`. It holds the same as the file, not the
/// version before: what a save drops (a finished download's cookies, a removed row) mustn't
/// linger on disk.
pub(super) fn write(path: &Path, bytes: &[u8], keep_backup: bool) -> std::io::Result<()> {
    let tmp = path.with_extension("json.tmp");
    {
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }
    std::fs::rename(&tmp, path)?;
    if keep_backup {
        let _ = std::fs::write(backup_of(path), bytes);
    }
    Ok(())
}

fn parse(path: &Path) -> Option<Persist> {
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}

/// Reads `path`, waiting out a moment's lock (a virus scanner, a backup program).
fn read(path: &Path) -> std::io::Result<Vec<u8>> {
    let mut tries = 0;
    loop {
        match std::fs::read(path) {
            Err(e) if e.kind() != ErrorKind::NotFound && tries < 5 => {
                tries += 1;
                std::thread::sleep(Duration::from_millis(200));
            }
            other => return other,
        }
    }
}

/// Moves a damaged file out of the way, without overwriting an earlier damaged one.
fn set_aside(path: &Path) -> Option<PathBuf> {
    let mut kept = path.with_extension("damaged.json");
    if kept.exists() {
        kept = path.with_extension(format!("damaged-{}.json", util::now_unix()));
    }
    let moved = std::fs::rename(path, &kept).is_ok() || std::fs::copy(path, &kept).is_ok();
    moved.then_some(kept)
}

pub(super) fn load(path: &Path) -> Loaded {
    let ok = |persist| Loaded { persist, trouble: None };
    match read(path) {
        // A first run, or the list was deleted on purpose.
        Err(e) if e.kind() == ErrorKind::NotFound => ok(Persist::default()),
        Err(_) => Loaded { persist: Persist::default(), trouble: Some(StateTrouble::Unreadable) },
        Ok(bytes) => match serde_json::from_slice(&bytes) {
            Ok(persist) => ok(persist),
            Err(_) => {
                let Some(kept) = set_aside(path) else {
                    return Loaded { persist: Persist::default(), trouble: Some(StateTrouble::Unreadable) };
                };
                match parse(&backup_of(path)) {
                    Some(persist) => {
                        // In place at once, so closing before the next save loses nothing.
                        let _ = std::fs::copy(backup_of(path), path);
                        Loaded { persist, trouble: Some(StateTrouble::Restored(kept)) }
                    }
                    None => Loaded { persist: Persist::default(), trouble: Some(StateTrouble::Lost(kept)) },
                }
            }
        },
    }
}

/// How far a running download got, saved between full saves (`PROGRESS_FILE`).
#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub(super) struct Progress {
    pub segments: Vec<Segment>,
    pub total_size: Option<u64>,
    /// A stream's track counters.
    pub stream: Option<StreamJob>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum SavedProgress {
    /// Up to 0.4.0 only the parts were saved. Listed first: serde would also read a list as
    /// the struct below.
    Parts(Vec<Segment>),
    Full(Progress),
}

impl Progress {
    pub fn of(r: &DownloadRecord) -> Self {
        Self { segments: r.segments.clone(), total_size: r.total_size, stream: r.stream.clone() }
    }
}

/// Lays the progress saved after the last full save over the records.
pub(super) fn apply_progress(path: &Path, records: &mut [DownloadRecord]) {
    let Some(mut saved) = std::fs::read(path).ok().and_then(|b| serde_json::from_slice::<std::collections::HashMap<u64, SavedProgress>>(&b).ok()) else {
        return;
    };
    for r in records.iter_mut().filter(|r| r.status != Status::Completed) {
        match saved.remove(&r.id) {
            Some(SavedProgress::Parts(segments)) => r.segments = segments,
            Some(SavedProgress::Full(p)) => {
                r.segments = p.segments;
                r.total_size = p.total_size.or(r.total_size);
                if let (Some(now), Some(then)) = (r.stream.as_mut(), p.stream) {
                    *now = then;
                }
            }
            None => {}
        }
    }
}

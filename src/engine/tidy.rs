//! Finished downloads that could go: identical copies, installers for programs already
//! installed, and archives already unpacked. Only looks; removing goes through `Engine::remove`
//! after the user ticks and confirms.

use super::*;
use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};

#[derive(Clone, Debug, PartialEq)]
pub struct TidyFile {
    pub id: u64,
    pub name: String,
    pub folder: String,
    pub size: u64,
}

#[derive(Debug, Default)]
pub struct TidyReport {
    /// Files with the same content, newest first in each group.
    pub duplicates: Vec<Vec<TidyFile>>,
    /// An installer and the installed version of its program.
    pub installers: Vec<(TidyFile, String)>,
    /// An archive and the folder it was unpacked into.
    pub unpacked: Vec<(TidyFile, String)>,
}

/// One look: its findings once done, how far the comparing has got, and the way to stop it.
#[derive(Default)]
pub struct TidyJob {
    pub report: Mutex<Option<TidyReport>>,
    pub stop: AtomicBool,
    /// Bytes to compare, and how many are done.
    pub total: AtomicU64,
    pub done: AtomicU64,
}

pub type TidySlot = Arc<TidyJob>;

struct Candidate {
    file: TidyFile,
    path: PathBuf,
    added: i64,
    unpacked_to: Option<String>,
}

impl Engine {
    /// Looks for leftovers off the UI thread (hashing same-sized files takes a moment).
    pub fn find_leftovers(&self) -> TidySlot {
        let slot: TidySlot = Arc::default();
        let found: Vec<Candidate> = self
            .items()
            .iter()
            .filter_map(|i| {
                let r = i.rec.lock();
                (r.status == Status::Completed).then(|| Candidate {
                    file: TidyFile { id: r.id, name: r.file_name.clone(), folder: r.save_dir.display().to_string(), size: 0 },
                    path: r.path(),
                    added: r.added_at,
                    unpacked_to: r.unpacked_to.clone(),
                })
            })
            .collect();
        let (out, inner) = (slot.clone(), self.0.clone());
        std::thread::spawn(move || {
            let report = look(found, &crate::win32::installed_programs(), &out);
            *out.report.lock() = Some(report);
            inner.repaint();
        });
        slot
    }
}

fn look(mut found: Vec<Candidate>, programs: &[(String, String)], job: &TidyJob) -> TidyReport {
    // Newest first, and one entry per file on disk: two rows for one file are not two copies,
    // and deleting one of them would delete the other's file.
    found.sort_by_key(|c| std::cmp::Reverse(c.added));
    let mut seen = std::collections::HashSet::new();
    found.retain_mut(|c| {
        let Ok(meta) = std::fs::metadata(&c.path) else { return false };
        c.file.size = meta.len();
        let real = std::fs::canonicalize(&c.path).unwrap_or_else(|_| c.path.clone());
        meta.is_file() && seen.insert(real.to_string_lossy().to_lowercase())
    });

    let mut report = TidyReport::default();
    let mut by_size: HashMap<u64, Vec<&Candidate>> = HashMap::new();
    for c in found.iter().filter(|c| c.file.size > 0) {
        by_size.entry(c.file.size).or_default().push(c);
    }
    by_size.retain(|_, g| g.len() > 1);
    job.total.store(by_size.values().flatten().map(|c| c.file.size).sum(), Relaxed);
    for same_size in by_size.into_values() {
        let mut by_hash: HashMap<String, Vec<&Candidate>> = HashMap::new();
        for c in same_size {
            let step = |n| {
                job.done.fetch_add(n, Relaxed);
                !job.stop.load(Relaxed)
            };
            if job.stop.load(Relaxed) {
                return report;
            }
            if let Ok(hash) = util::file_sha256_while(&c.path, step) {
                by_hash.entry(hash).or_default().push(c);
            }
        }
        report.duplicates.extend(by_hash.into_values().filter(|g| g.len() > 1).map(|g| g.iter().map(|c| c.file.clone()).collect::<Vec<_>>()));
    }
    // The most space to win comes first.
    report.duplicates.sort_by_key(|g| std::cmp::Reverse(g[0].size * (g.len() as u64 - 1)));

    for c in &found {
        let ext = c.path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        if ext == "msi" || ext == "exe" && looks_like_setup(&c.path) {
            if let Some(version) = crate::win32::product_name(&c.path).and_then(|p| installed_version(&p, programs)) {
                report.installers.push((c.file.clone(), version));
            }
        }
        if let Some(folder) = c.unpacked_to.as_ref().filter(|f| Path::new(f).is_dir()) {
            report.unpacked.push((c.file.clone(), folder.clone()));
        }
    }
    report
}

/// Whether an .exe is a setup program rather than the program itself (which, portable, may
/// carry the same product name as an installed copy): by its name, or the installer maker's
/// mark near its start.
pub(crate) fn looks_like_setup(path: &Path) -> bool {
    let name = path.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
    if name.contains("setup") || name.contains("install") {
        return true;
    }
    let mut head = Vec::new();
    let Ok(file) = std::fs::File::open(path) else { return false };
    if std::io::Read::read_to_end(&mut std::io::Read::take(file, 2 << 20), &mut head).is_err() {
        return false;
    }
    [&b"Inno Setup"[..], b"Nullsoft", b"InstallShield", b".wixburn"].iter().any(|mark| head.windows(mark.len()).any(|w| w == *mark))
}

/// The installed version of the program an installer is for: the uninstall entry named like its
/// product ("Name" or "Name 1.2 (x64)").
pub(crate) fn installed_version(product: &str, programs: &[(String, String)]) -> Option<String> {
    let mut wanted = product.trim().to_lowercase();
    for tail in [" installer", " setup"] {
        if let Some(cut) = wanted.strip_suffix(tail) {
            wanted = cut.to_string();
        }
    }
    if wanted.chars().count() < 3 {
        return None;
    }
    programs.iter().find_map(|(name, version)| {
        let name = name.to_lowercase();
        let rest = name.strip_prefix(&wanted)?;
        // After the name only a version or an architecture, so "Git" isn't "GitHub Desktop"
        // and "Python" isn't "Python Launcher".
        let rest = rest.trim_start();
        (rest.is_empty() || rest.starts_with(|c: char| c.is_ascii_digit() || c == '(' || c == 'v' && rest[1..].starts_with(|d: char| d.is_ascii_digit()))).then(|| version.clone())
    })
}

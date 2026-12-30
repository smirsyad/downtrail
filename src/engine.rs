//! Download engine: multi-connection segmented downloads with dynamic segment
//! splitting, resume, retries, per-download + global speed limits, queues and
//! a time-based scheduler. All network work runs on a tokio runtime; the UI
//! only reads shared state.

use crate::model::*;
use crate::checksum;
use crate::util;
use anyhow::{anyhow, bail, Context as _, Result};
use futures_util::StreamExt;
use parking_lot::{Mutex, RwLock};
use reqwest::header::{CONTENT_DISPOSITION, CONTENT_RANGE, ETAG, LAST_MODIFIED, RANGE};
use reqwest::StatusCode;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};
use tokio::runtime::Handle;
use tokio::task::JoinSet;
use tokio_util::sync::CancellationToken;

mod browsers;
pub use browsers::{sources as browser_sources, BrowserSource};
mod importers;
pub use importers::{ImportList, SkipReason};
mod mirrors;
pub use mirrors::{can_mirror, MirrorFault, MirrorState};
mod pace;
mod polite;
mod remote_zip;
pub use remote_zip::ZipListing;
mod stall;
mod state_file;
pub use state_file::StateTrouble;
mod streams;
mod tidy;
mod video;
pub(crate) use pace::next_time_of_day;
pub use tidy::{TidyFile, TidyReport, TidySlot};
pub use streams::Quality;
pub use video::{Picture, is_video_site, MediaState, PLAYLIST_STEP};

pub const HISTORY_LEN: usize = 90;
/// A running segment is only split if at least this much remains.
const MIN_SPLIT: u64 = 2 * 1024 * 1024;
/// Near the end, when nothing is big enough to split normally, free connections still help
/// with parts down to this size (a slow last connection no longer holds everyone up).
const ENDGAME_SPLIT: u64 = 512 * 1024;
/// Each connection writes what it received in pieces of up to this size, or at least this often.
const WRITE_BUF: usize = 256 * 1024;
const FLUSH_EVERY: Duration = Duration::from_millis(150);
/// Minimum size of an initial part.
const MIN_PART: u64 = 256 * 1024;
/// Downloading in order: the file is cut into parts of this size (bigger for huge files, so
/// there are about `ORDER_PARTS` of them), taken from the front.
const ORDER_PART: u64 = if cfg!(test) { 64 * 1024 } else { 2 * 1024 * 1024 };
const ORDER_PART_MAX: u64 = 32 * 1024 * 1024;
const ORDER_PARTS: u64 = 200;

/// What a phone did that the PC is told about.
pub enum PhoneDeed {
    /// The file whose download it paused.
    Paused(String),
    StoppedQueue(String),
    /// Everything, for this many minutes.
    PausedAll(u64),
    /// Taken off the list, with what Undo needs.
    Removed(Vec<(DownloadRecord, bool)>),
}

pub enum Event {
    /// Today's automatic backup couldn't be written.
    BackupFailed(String),
    Completed { id: u64, name: String, path: std::path::PathBuf },
    /// `retry_minutes`: it will be tried again then (Settings → Retry failed downloads).
    Failed { id: u64, name: String, error: String, retry_minutes: Option<u32> },
    /// `checksum`: one the download page shows for a single link (browser extension).
    /// `checksums`: several links' own ones from the page ("Download all links").
    /// Links from the local endpoint (`integration.rs`). `page`: the web page that sent them,
    /// when it wasn't the extension or a program on this PC. `silent`: start the one link
    /// without the New download dialog (Settings → Integration, extension only).
    AddRequest {
        urls: Vec<String>,
        name: Option<String>,
        headers: Headers,
        checksum: Option<String>,
        checksums: Vec<(String, String)>,
        page: Option<String>,
        silent: bool,
        /// Links to show unticked in the dialog's list (a page's other file links).
        unchecked: Vec<String>,
        /// The title of the page the links were on (the extension sends it; else empty).
        title: String,
        /// What the command line asked for (`--folder` and so on).
        cli: Option<crate::cli::CliAdd>,
        /// "Download later" from the extension: the queue to wait in, with no dialog.
        later: Option<u64>,
    },
    /// The browser sent the new link a download was waiting for (`Engine::await_link`).
    LinkCaptured { id: u64, url: String, headers: Headers },
    /// A phone just paired (`remote.rs`).
    PhonePaired { id: String, name: String },
    /// A paired phone added a download.
    PhoneAdded { name: String, file: String },
    /// A paired phone paused, stopped or removed something.
    PhoneDid { name: String, what: PhoneDeed },
    /// The SHA-256 asked for with `hash_file`, or None if the file couldn't be read.
    Hashed(Option<String>),
    /// A queue ran out of downloads: its name, and what it asks for then (`Queue::when_done`).
    QueueFinished(String, u8),
    SchedulerStarted(String),
    SchedulerStopped(String),
    /// A watched download has a newer version: the download's id, the new file's name and tag.
    NewVersion { id: u64, name: String, tag: String },
    /// The answers to "check now" when there's nothing to offer, or GitHub didn't answer.
    NoNewVersion { name: String },
    WatchFailed { name: String },
    /// The update check found a newer release.
    UpdateAvailable { version: String },
    /// A finished download was checked against its expected checksum (`source`: where that
    /// came from; None = typed in).
    ChecksumChecked { id: u64, name: String, ok: bool, algo: &'static str, source: Option<ChecksumSource> },
    /// Downloads paused because their drive is almost full.
    DiskFull { free: u64 },
    /// Microsoft Defender scanned a finished download.
    Scanned { name: String, result: ScanResult },
    /// A finished .zip was unpacked (Settings → Unpack zip files).
    Extracted { id: u64, name: String, folder: std::path::PathBuf, files: usize },
    ExtractFailed { name: String, error: String },
    /// The network is back: downloads that had stopped because of it continue.
    NetworkResumed { names: Vec<String> },
    /// Metered connection / battery: downloads slowed down, paused, or back to normal.
    Restriction(Restriction),
    /// This month's downloads reached 80 or 100 percent of the limit set in Settings.
    DataLimit { percent: u8 },
    /// The download list couldn't be read at startup.
    StateTrouble(StateTrouble),
}

/// What a metered connection, battery power or a full-screen program currently does to
/// downloads.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Restriction {
    pub action: PowerAction,
    pub why: Reason,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Reason {
    #[default]
    Metered,
    Battery,
    /// A full-screen game, video or presentation.
    FullScreen,
    /// "Pause for a while" was chosen.
    Snooze,
    /// The month's data limit is used up.
    DataLimit,
}

/// Why a finished download's file couldn't be moved or found again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileError {
    /// Empty, or with characters a file name can't have.
    BadName,
    /// Not a full path to a folder.
    BadFolder,
    /// A file is already there; nothing is overwritten.
    Exists,
    /// Another download in the list uses that file.
    InList,
    /// The download's file (or the chosen one) isn't there.
    Missing,
    /// Locate: the chosen file isn't the download's size.
    WrongSize,
    /// It's being downloaded or checked right now.
    Busy,
    Other(String),
}

/// Progress of a rename or move (it can take a while to another drive).
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum MoveState {
    #[default]
    Idle,
    Moving,
    Done,
    Failed(FileError),
}

/// Progress of moving several finished files into one folder.
#[derive(Clone, Debug, Default)]
pub struct MoveBatch {
    pub total: usize,
    pub done: usize,
    pub moved: usize,
    /// File name and why, for each one that stayed where it was.
    pub failed: Vec<(String, FileError)>,
    pub finished: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScanResult {
    Clean,
    Threat,
    /// Defender isn't there or didn't run (another antivirus, or turned off).
    Unavailable,
}

/// One line of a download's log (details panel → Log). Stored as data and worded when shown,
/// so it follows the interface language. Unfinished downloads keep their last `LOG_KEEP`
/// lines across restarts.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum LogEntry {
    Added,
    Started,
    /// What the server said about the file, and how many parts it was split into.
    Info { size: Option<u64>, resumable: bool, parts: usize },
    /// A connection failed and is trying again (part number, from 1).
    Retry { part: usize, error: String },
    /// The server refused extra connections; this many carry on.
    Throttled { conns: usize },
    /// A connection stalled or crawled far behind the others: its part got a fresh one.
    SlowRestart { part: usize },
    /// A link or mirror that stopped serving the file was left for the others.
    SourceDropped { host: String },
    Paused,
    Finished,
    Failed(String),
    NetworkLost,
    DiskFull,
    ChecksumFound { hash: String, source: ChecksumSource },
    ChecksumChecked(bool),
    Scanned(ScanResult),
    /// Failed on a server error; tries again in `minutes` (attempt `attempt` of `max`).
    RetryLater { attempt: u32, max: u32, minutes: u32 },
    /// Downtrail closed and opened again (the lines before are from earlier).
    Reopened,
    /// Unpacked (a .zip) into `folder`.
    Extracted { files: usize, folder: String },
    ExtractFailed(String),
    /// Not unpacked: its checksum doesn't match.
    ExtractSkipped,
    /// The archive was deleted after unpacking (Settings).
    ArchiveDeleted,
    /// On resuming, the server had a different file under the link: started over.
    ServerFileChanged,
    /// A finished `.ts` stream was converted to `.mp4`.
    Mp4Saved,
    /// The conversion failed, so the `.ts` was kept (ffmpeg's last line).
    Mp4Kept(String),
}

/// Log lines kept per download.
const LOG_MAX: usize = 200;
/// Log lines saved per unfinished download.
const LOG_KEEP: usize = 50;
/// Minutes before each automatic retry (the last one repeats).
const RETRY_MINUTES: [u32; 4] = [2, 5, 10, 20];
pub const JOB_SCAN: u32 = 1;
pub const JOB_UNPACK: u32 = 2;

/// What an import added.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ImportSummary {
    pub downloads: usize,
    pub queues: usize,
}

fn read_export(path: &std::path::Path) -> Result<Persist> {
    let bytes = std::fs::read(path).with_context(|| format!("cannot read {}", path.display()))?;
    serde_json::from_slice(&bytes).context("not a Downtrail export")
}

/// "When finished": 1 opens the file (which runs it, if it is a program), 3 runs the command.
fn runs_something(after: u8) -> bool {
    after == 1 || after == 3
}

/// Headers that sign someone in; they stay out of exports and backups.
fn is_secret_header(name: &str) -> bool {
    ["cookie", "authorization", "proxy-authorization"].iter().any(|h| name.eq_ignore_ascii_case(h))
}

/// Below this much free space on its drive, a running download pauses.
const DISK_RESERVE: u64 = 300 * 1024 * 1024;
/// "Slow down" on a metered connection or battery: the overall limit.
const SLOW_RATE: u64 = 1024 * 1024;

/// Result of the update check.
#[derive(Clone, Debug, PartialEq)]
pub enum UpdateState {
    Unknown,
    Checking,
    UpToDate,
    /// `installer` and `sums`: the release's setup exe and checksum file, for "Update now".
    Available { version: String, url: String, installer: Option<String>, sums: Option<String> },
    Failed,
    /// "Update now": downloading and checking the installer.
    Downloading,
    InstallFailed(String),
}

/// One release's notes for the changelog in Settings → About.
#[derive(Clone, Debug)]
pub struct ReleaseNote {
    pub version: String,
    /// "YYYY-MM-DD"
    pub date: String,
    pub body: String,
}

#[derive(Clone, Debug)]
pub enum ReleasesState {
    Loading,
    Done(Vec<ReleaseNote>),
    Failed,
}

const RELEASES_LIST_API: &str = "https://api.github.com/repos/smirsyad/downtrail/releases?per_page=10";
const RELEASES_API: &str = "https://api.github.com/repos/smirsyad/downtrail/releases/latest";
const RELEASES_PAGE: &str = "https://github.com/smirsyad/downtrail/releases/latest";

#[derive(Clone, Debug)]
pub enum IntegrationState {
    Disabled,
    Starting,
    Listening(u16),
    Failed(String),
}

#[derive(Clone, Debug)]
pub struct ProbeInfo {
    pub size: Option<u64>,
    pub resumable: bool,
    pub file_name: Option<String>,
    /// A checksum the server states in its headers.
    pub checksum: Option<String>,
    /// The file's version: a strong ETag, else its Last-Modified date.
    pub validator: Option<String>,
    /// The link answered with a web page, not a file (`share_links::is_web_page`): a sign-in
    /// or "click here to download" page, most likely.
    pub page: bool,
    /// The link answered with a stream playlist (HLS or DASH): `streams` downloads those.
    pub playlist: bool,
}

/// Whether a response's type says it is an HLS or DASH playlist.
fn is_playlist_type(headers: &reqwest::header::HeaderMap) -> bool {
    headers
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(|t| t.to_ascii_lowercase())
        .is_some_and(|t| t.contains("mpegurl") || t.contains("dash+xml"))
}

/// Looking for a new link's published checksum (`Engine::probe`), for the New download dialog.
#[derive(Clone, Debug, PartialEq)]
pub enum ChecksumLookup {
    Idle,
    Looking(String),
    /// For that link: the checksum and where it was found, or nothing found.
    Done(String, Option<(String, ChecksumSource)>),
}

/// Result of checking a new link for an existing download (`Engine::refresh_link`).
#[derive(Clone, Debug, PartialEq)]
pub enum LinkCheck {
    Idle,
    Checking,
    /// Same file: the download continues from where it stopped.
    Resumed,
    /// A different file (sizes shown) or a server that can't continue; it can start over.
    Different { new_size: Option<u64>, old_size: Option<u64> },
    NotResumable,
    Failed(String),
}

#[derive(Clone, Debug)]
pub enum ProbeState {
    Idle,
    Loading(String),
    Done(String, Result<ProbeInfo, String>),
}

pub struct AddOptions {
    pub url: String,
    /// When it finishes (see `DownloadRecord::after`).
    pub after: u8,
    pub file_name: Option<String>,
    pub save_dir: PathBuf,
    pub connections: u8,
    pub queue_id: Option<u64>,
    pub start: bool,
    pub size_hint: Option<u64>,
    pub resumable_hint: bool,
    /// Browser session headers (cookie, referer, user-agent) sent with every request.
    pub headers: Headers,
    /// Expected checksum (from `util::parse_checksum`), checked when the download finishes.
    pub checksum: Option<String>,
    /// Where `checksum` was found (None: typed in).
    pub checksum_source: Option<ChecksumSource>,
    /// Without a checksum: look for a published one (if Settings → Find checksums is on).
    pub find_checksum: bool,
    /// A file of that name already in the folder is replaced (else the new one is renamed).
    pub overwrite: bool,
}

fn with_headers(mut req: reqwest::RequestBuilder, headers: &Headers, url: &str) -> reqwest::RequestBuilder {
    for (k, v) in headers {
        req = req.header(k.as_str(), v.as_str());
    }
    // A saved login for the site (Settings → Rules), unless the request brings its own.
    // reqwest drops it again if a redirect leads to another host.
    if !headers.iter().any(|(k, _)| k.eq_ignore_ascii_case("authorization")) {
        if let Some(auth) = url::Url::parse(url).ok().and_then(|u| u.host_str().and_then(crate::logins::basic_auth)) {
            req = req.header(reqwest::header::AUTHORIZATION, auth);
        }
    }
    req
}

/// The most one wait on a limiter is for.
const SLICE: usize = 16 * 1024;

// Speed limiter (token bucket that allows short debt)

pub struct Limiter {
    rate: AtomicU64,
    state: Mutex<(f64, Instant)>,
}

impl Limiter {
    pub fn new(rate: u64) -> Self {
        Self {
            rate: AtomicU64::new(rate),
            state: Mutex::new((0.0, Instant::now())),
        }
    }

    pub fn set_rate(&self, rate: u64) {
        self.rate.store(rate, Relaxed);
    }

    /// Bytes per second (0: no limit).
    pub fn rate(&self) -> u64 {
        self.rate.load(Relaxed)
    }

    /// Waits until `n` more bytes fit under the rate, or until `token` is cancelled.
    pub async fn acquire(&self, n: usize, token: &CancellationToken) {
        let rate = self.rate.load(Relaxed);
        if rate == 0 {
            return;
        }
        let mut owed = {
            let mut st = self.state.lock();
            let now = Instant::now();
            let elapsed = now.duration_since(st.1).as_secs_f64();
            st.1 = now;
            let burst = (rate as f64 * 0.2).max(32.0 * 1024.0);
            st.0 = (st.0 + elapsed * rate as f64).min(burst);
            st.0 -= n as f64;
            (-st.0).max(0.0)
        };
        // Sleep the whole debt off, a second at a time, so a changed limit takes hold.
        while owed > 0.0 {
            let rate = self.rate.load(Relaxed) as f64;
            if rate == 0.0 {
                break;
            }
            let step = (owed / rate).min(1.0);
            tokio::select! {
                _ = tokio::time::sleep(Duration::from_secs_f64(step)) => {}
                _ = token.cancelled() => break,
            }
            owed -= step * rate;
        }
    }
}

// Items

#[derive(Default)]
pub struct Stats {
    pub speed: f64,
    pub history: VecDeque<f32>,
    pub samples: u64,
    pub last_sample: Option<Instant>,
    last_total: u64,
}

/// Bumped whenever any download's version or running state changes, so the UI can tell in one
/// read that nothing changed instead of checking every download each frame.
static CHANGES: AtomicU64 = AtomicU64::new(0);

/// See `CHANGES`.
pub fn changes() -> u64 {
    CHANGES.load(Relaxed)
}

pub struct Item {
    pub id: u64,
    pub rec: Mutex<DownloadRecord>,
    pub stats: Mutex<Stats>,
    counter: AtomicU64,
    limiter: Limiter,
    /// The "Finish by" hold, bytes/s (0: none).
    pace: AtomicU64,
    task: Mutex<Option<CancellationToken>>,
    user_paused: AtomicBool,
    /// Failed because the network went away: resumes once it's back (if enabled).
    net_failed: AtomicBool,
    /// Paused because of a metered connection, battery or full screen: resumes when that ends.
    policy_paused: AtomicBool,
    /// Start again as soon as the current run has stopped (its parts are to be laid out anew).
    restart: AtomicBool,
    /// Finished, but the file is no longer where it was saved (see `check_files`).
    missing: AtomicBool,
    /// Mirrors `task.is_some()` so the UI can check it every frame without locking.
    running: AtomicBool,
    /// Bumped whenever the record changes in a way the UI should pick up.
    version: AtomicU64,
    /// What happened to it (unix time, entry), oldest first.
    log: Mutex<std::collections::VecDeque<(i64, LogEntry)>>,
    /// Automatic retries used since it last ran by the user's hand.
    retries: AtomicU32,
    /// When the next automatic retry starts (unix seconds, 0 = none).
    retry_at: AtomicI64,
    /// When that wait began, so it can be shown part done.
    retry_from: AtomicI64,
    /// Free bytes its drive needs before a queue tries it again, after it ran out (0 = none).
    space_needed: AtomicU64,
    /// Work still going on with the finished file: `JOB_SCAN`, `JOB_UNPACK`.
    post_jobs: AtomicU32,
    /// The address its connections fetch, worked out at each start (`share_links::resolve`):
    /// the file behind a share link. None until then, or for an ordinary link: `rec.url`.
    fetch_url: Mutex<Option<String>>,
    /// Tags other than the record's whose replies turned out to be the same file.
    same_file_tags: Mutex<Vec<String>>,
    /// Times in a row the file changed under a running download.
    file_changes: AtomicU32,
    /// Failures per link in this run, for downloads with mirrors.
    source_fails: Mutex<std::collections::HashMap<String, u32>>,
}

impl Item {
    fn new(rec: DownloadRecord) -> Arc<Self> {
        Arc::new(Self {
            id: rec.id,
            limiter: Limiter::new(rec.speed_limit_kbps.saturating_mul(1024)),
            pace: AtomicU64::new(0),
            rec: Mutex::new(rec),
            stats: Mutex::new(Stats::default()),
            counter: AtomicU64::new(0),
            task: Mutex::new(None),
            user_paused: AtomicBool::new(false),
            net_failed: AtomicBool::new(false),
            policy_paused: AtomicBool::new(false),
            restart: AtomicBool::new(false),
            missing: AtomicBool::new(false),
            running: AtomicBool::new(false),
            version: AtomicU64::new(0),
            log: Mutex::new(std::collections::VecDeque::new()),
            retries: AtomicU32::new(0),
            retry_at: AtomicI64::new(0),
            retry_from: AtomicI64::new(0),
            space_needed: AtomicU64::new(0),
            post_jobs: AtomicU32::new(0),
            fetch_url: Mutex::new(None),
            same_file_tags: Mutex::new(Vec::new()),
            file_changes: AtomicU32::new(0),
            source_fails: Mutex::default(),
        })
    }

    /// When an automatic retry is due (unix seconds).
    pub fn retry_at(&self) -> Option<i64> {
        Some(self.retry_at.load(Relaxed)).filter(|t| *t > 0)
    }

    /// The automatic retry's wait: when it began and when it ends (unix seconds).
    pub fn retry_wait(&self) -> Option<(i64, i64)> {
        self.retry_at().map(|at| (self.retry_from.load(Relaxed), at))
    }

    /// Which of `JOB_SCAN` and `JOB_UNPACK` are still working on the finished file.
    pub fn post_jobs(&self) -> u32 {
        self.post_jobs.load(Relaxed)
    }

    /// Runs `job` on the finished file in the background, noted in `post_jobs` until it ends.
    /// A download runs one job of each kind at a time.
    fn post_job(self: &Arc<Self>, inner: &Arc<Inner>, kind: u32, job: impl FnOnce() + Send + 'static) {
        self.post_jobs.fetch_or(kind, Relaxed);
        self.touch();
        let (item, inner) = (self.clone(), inner.clone());
        std::thread::spawn(move || {
            job();
            item.post_jobs.fetch_and(!kind, Relaxed);
            item.touch();
            inner.repaint();
        });
    }

    /// Forget automatic retries (the user started, paused or restarted it).
    fn clear_retry(&self) {
        self.retries.store(0, Relaxed);
        if self.retry_at.swap(0, Relaxed) != 0 {
            self.touch();
        }
    }

    fn log(&self, e: LogEntry) {
        let mut log = self.log.lock();
        if log.len() >= LOG_MAX {
            log.pop_front();
        }
        log.push_back((util::now_unix(), e));
        drop(log);
        self.touch();
    }

    /// This session's log, oldest first.
    pub fn log_entries(&self) -> Vec<(i64, LogEntry)> {
        self.log.lock().iter().cloned().collect()
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Relaxed)
    }

    pub fn is_missing(&self) -> bool {
        self.missing.load(Relaxed)
    }

    pub fn version(&self) -> u64 {
        self.version.load(Relaxed)
    }

    fn touch(&self) {
        self.version.fetch_add(1, Relaxed);
        CHANGES.fetch_add(1, Relaxed);
    }

    pub fn user_paused(&self) -> bool {
        self.user_paused.load(Relaxed)
    }
}

// Engine

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Persist {
    next_id: u64,
    downloads: Vec<DownloadRecord>,
    queues: Vec<Queue>,
    settings: Settings,
    /// Bytes downloaded per local day ("YYYY-MM-DD"), for the usage line under the logo.
    usage: std::collections::BTreeMap<String, u64>,
    /// The last lines of each unfinished download's log (id → lines).
    #[serde(skip_serializing_if = "std::collections::HashMap::is_empty")]
    logs: std::collections::HashMap<u64, Vec<(i64, LogEntry)>>,
    /// Downloads removed from the list, oldest first.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    history: Vec<HistoryEntry>,
    /// The data-limit warning already given ("YYYY-MM:limit:percent").
    #[serde(skip_serializing_if = "String::is_empty")]
    month_warned: String,
}

pub struct Inner {
    rt: Handle,
    client: reqwest::Client,
    /// HTTP/1.1 only, for the download connections: over HTTP/2 every part to one server would
    /// share a single connection, which defeats downloading in parallel.
    parts: reqwest::Client,
    items: RwLock<Vec<Arc<Item>>>,
    /// Id → download, rebuilt when `generation` moves (downloads added or removed).
    index: Mutex<(u64, std::collections::HashMap<u64, Arc<Item>>)>,
    queues: RwLock<Vec<Queue>>,
    settings: RwLock<Settings>,
    global: Limiter,
    /// One per queue, shared by its running downloads (rate 0 = no limit).
    queue_limits: RwLock<std::collections::HashMap<u64, Arc<Limiter>>>,
    queue_paces: Mutex<std::collections::HashMap<u64, pace::QueuePace>>,
    events: Mutex<Vec<Event>>,
    next_id: AtomicU64,
    dirty: AtomicBool,
    /// Download progress changed but nothing else: saved on a slower cadence.
    progress_dirty: AtomicBool,
    /// Bumped when downloads are added or removed.
    generation: AtomicU64,
    ctx: OnceLock<egui::Context>,
    /// Called when something needs the user (a link sent from the browser), even if the
    /// window is hidden in the tray and receiving no frames.
    attention: OnceLock<Box<dyn Fn() + Send + Sync>>,
    /// Receives a summary of running downloads every tick while any run (tray tooltip).
    status: OnceLock<Box<dyn Fn(TransferSummary) + Send + Sync>>,
    status_active: AtomicBool,
    /// The browser extension has talked to the integration endpoint this session.
    pub(crate) extension_seen: AtomicBool,
    /// The browsers whose extension has pinged this session: browser → (version, unix time of
    /// its last ping). In memory only.
    pub(crate) extensions: Mutex<std::collections::BTreeMap<String, (String, i64)>>,
    /// Bytes downloaded per local day ("YYYY-MM-DD"), about the last 13 months.
    usage: Mutex<std::collections::BTreeMap<String, u64>>,
    history: Mutex<Vec<HistoryEntry>>,
    update:Mutex<UpdateState>,
    restriction: Mutex<Restriction>,
    /// "Pause for a while" ends then (Unix seconds, 0: not on). Kept until the app quits.
    snooze_until: AtomicI64,
    /// See `Persist::month_warned`.
    month_warned: Mutex<String>,
    /// A reconnection check is in flight.
    net_probe: AtomicBool,
    /// The day's backup whose failure was already said.
    backup_told: Mutex<String>,
    /// The timed speed limit (Settings → Network) applies right now.
    /// The timetable speed applied right now, in KB/s (0: none).
    timed_rate: AtomicU64,
    /// The minute the queue schedules were last looked at (0: not yet).
    schedule_seen: std::sync::atomic::AtomicI64,
    polite: Mutex<polite::Polite>,
    /// The hold while others use the network, bytes/s (0: none).
    polite_cap: AtomicU64,
    /// Bytes downloaded since start.
    received_total: AtomicU64,
    /// A check for moved or deleted files is under way.
    checking_files: AtomicBool,
    data_file: PathBuf,
    /// One save at a time.
    saving: Mutex<()>,
    /// The state file is there but couldn't be read: leave it alone.
    keep_state_file: bool,
    integration: Mutex<IntegrationState>,
    integration_token: Mutex<Option<CancellationToken>>,
    /// The download whose new link the browser is to bring, the names it may come under, and
    /// since when.
    awaiting_link: Mutex<Option<(u64, Vec<String>, Instant)>>,
    /// "Control from your phone" (`remote.rs`).
    phone: crate::remote::Phone,
    /// The video pack's programs: what is being fetched, and what is installed.
    tools: Mutex<video::ToolsState>,
    /// Held for reading while yt-dlp runs, for writing while it is replaced or removed.
    ytdlp_lock: tokio::sync::RwLock<()>,
}

#[derive(Clone)]
pub struct Engine(Arc<Inner>);

/// Isolated mode for testing and measuring: `BYTERUSH_DATA_DIR=<folder>` keeps the data there,
/// and the copy runs next to an installed Downtrail without touching it (no single-instance
/// hand-over, no Start with Windows changes).
pub fn isolated() -> bool {
    std::env::var_os("BYTERUSH_DATA_DIR").is_some()
}

/// How many automatic backups are kept.
const BACKUPS_KEPT: usize = 7;

impl Inner {
    fn export(&self, path: &std::path::Path) -> Result<()> {
        let persist = Persist {
            next_id: self.next_id.load(Relaxed),
            downloads: self
                .items
                .read()
                .iter()
                .map(|i| {
                    let mut rec = i.rec.lock().clone();
                    // A sign-in doesn't belong in a file that may be shared: not in the headers,
                    // and not as a password written into a link.
                    rec.headers.retain(|(k, _)| !is_secret_header(k));
                    for (_, v) in rec.headers.iter_mut() {
                        *v = util::without_password(v);
                    }
                    rec.url = util::without_password(&rec.url);
                    for m in rec.mirrors.iter_mut() {
                        *m = util::without_password(m);
                    }
                    rec.page_url = util::without_password(&rec.page_url);
                    rec
                })
                .collect(),
            queues: self.queues.read().clone(),
            settings: self.settings.read().clone(),
            usage: self.usage.lock().clone(),
            logs: Default::default(),
            // An export is often moved to another PC or shared; what was removed stays here.
            history: Vec::new(),
            month_warned: String::new(),
        };
        // Written beside it first: a full disk must not leave half a file where a whole one was,
        // or a half backup that counts as today's.
        let bytes = serde_json::to_vec_pretty(&persist)?;
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, bytes)
            .and_then(|()| std::fs::rename(&tmp, path))
            .inspect_err(|_| {
                let _ = std::fs::remove_file(&tmp);
            })
            .with_context(|| format!("cannot write {}", path.display()))
    }

    fn backup_dir(&self) -> PathBuf {
        self.data_file.parent().map(|d| d.join("backups")).unwrap_or_else(|| PathBuf::from("backups"))
    }

    /// Writes today's backup if there is none yet, and drops the ones past the last few.
    fn tick_backup(&self) {
        if !self.settings.read().auto_backup {
            return;
        }
        let dir = self.backup_dir();
        let today = dir.join(format!("Downtrail-{}.json", chrono::Local::now().format("%Y-%m-%d")));
        if today.exists() {
            return;
        }
        let written = std::fs::create_dir_all(&dir).map_err(anyhow::Error::from).and_then(|()| self.export(&today));
        if let Err(e) = written {
            // Tried again at the next tick; said once a day, not every time.
            let day = today.to_string_lossy().into_owned();
            let mut told = self.backup_told.lock();
            if *told != day {
                *told = day;
                self.push_event(Event::BackupFailed(format!("{e:#}")));
            }
            return;
        }
        let Ok(files) = std::fs::read_dir(&dir) else { return };
        // Only files this wrote: the dated names sort by age.
        let mut ours: Vec<PathBuf> = files
            .flatten()
            .map(|f| f.path())
            .filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.len() == "Downtrail-0000-00-00.json".len() && n.starts_with("Downtrail-") && n.ends_with(".json")))
            .collect();
        ours.sort();
        for old in ours.iter().rev().skip(BACKUPS_KEPT) {
            let _ = std::fs::remove_file(old);
        }
    }
}

/// Where the saved state lives (see `data_dir`).
pub fn data_file() -> PathBuf {
    data_dir().join("state.json")
}

/// Portable mode: a file named `portable` (or `portable.txt`) next to Downtrail.exe keeps all
/// data in a `data` folder beside the exe instead of in AppData, e.g. on a USB stick.
pub fn portable_dir() -> Option<PathBuf> {
    let exe_dir = std::env::current_exe().ok()?.parent()?.to_path_buf();
    ["portable", "portable.txt"].iter().any(|f| exe_dir.join(f).is_file()).then(|| exe_dir.join("data"))
}

fn data_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("BYTERUSH_DATA_DIR") {
        return PathBuf::from(dir);
    }
    if let Some(dir) = portable_dir() {
        return dir;
    }
    let dir = directories::ProjectDirs::from("app", "Downtrail", "Downtrail")
        .map(|p| p.data_dir().to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."));
    // Renamed from ByteRush in 0.3.0: bring its data along, once, before anything reads it.
    static MOVED: std::sync::Once = std::sync::Once::new();
    MOVED.call_once(|| {
        if let Some(old) = directories::ProjectDirs::from("app", "ByteRush", "ByteRush") {
            move_old_data(old.data_dir(), &dir);
        }
    });
    dir
}

/// Moves the data folder of the app's earlier name (`old`) to `new`, if `new` has no saved
/// state yet and `old` does. Renames the folder when it can (same drive, instant); otherwise
/// copies it and leaves the old one in place, so nothing can be lost halfway. Empty parent
/// folders of the old location are removed.
pub(crate) fn move_old_data(old: &std::path::Path, new: &std::path::Path) {
    if new.join("state.json").exists() || !old.join("state.json").exists() {
        return;
    }
    if let Some(parent) = new.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let remove_empty_parents = |old: &std::path::Path| {
        let mut p = old.parent();
        while let Some(dir) = p {
            if std::fs::remove_dir(dir).is_err() {
                break;
            }
            p = dir.parent();
        }
    };
    // A leftover empty folder at the new place would make the rename fail.
    let _ = std::fs::remove_dir(new);
    if std::fs::rename(old, new).is_ok() {
        remove_empty_parents(old);
        return;
    }
    // The new folder already has something in it (the notification icon is written at start,
    // before the data is read): move what's in the old folder across, item by item, keeping
    // anything already at the new place. Same drive, so each move is instant.
    if new.is_dir() {
        let mut all_moved = true;
        if let Ok(entries) = std::fs::read_dir(old) {
            for e in entries.flatten() {
                let target = new.join(e.file_name());
                if target.exists() {
                    // Already there (written by this version): the old one isn't needed.
                    if e.file_type().is_ok_and(|t| t.is_file()) {
                        let _ = std::fs::remove_file(e.path());
                    } else {
                        all_moved = false;
                    }
                } else if std::fs::rename(e.path(), &target).is_err() {
                    all_moved = false;
                }
            }
        }
        if all_moved && std::fs::remove_dir(old).is_ok() {
            remove_empty_parents(old);
            return;
        }
        if new.join("state.json").exists() {
            return;
        }
    }
    fn copy_all(from: &std::path::Path, to: &std::path::Path) -> std::io::Result<()> {
        std::fs::create_dir_all(to)?;
        for e in std::fs::read_dir(from)? {
            let e = e?;
            let target = to.join(e.file_name());
            if e.file_type()?.is_dir() {
                copy_all(&e.path(), &target)?;
            } else {
                std::fs::copy(e.path(), target)?;
            }
        }
        Ok(())
    }
    let _ = copy_all(old, new);
}

impl Engine {
    pub fn new(rt: Handle) -> Self {
        let e = Self::with_data_file(rt, data_dir().join("state.json"));
        crate::logins::set_rules(&e.settings().site_rules);
        crate::proxy::activate(crate::proxy::Config::of(&e.settings()));
        crate::model::set_custom_categories(&e.settings().custom_categories);
        e
    }

    pub fn with_data_file(rt: Handle, data_file: PathBuf) -> Self {
        let t0 = Instant::now();
        let state_file::Loaded { mut persist, trouble } = state_file::load(&data_file);
        crate::perf::note(&format!(
            "load: {} records, {:.2} MB state file, {:.1} ms",
            persist.downloads.len(),
            std::fs::metadata(&data_file).map_or(0, |m| m.len()) as f64 / 1_048_576.0,
            t0.elapsed().as_secs_f64() * 1000.0
        ));
        let keep_state_file = trouble == Some(StateTrouble::Unreadable);

        // 246 was the default height until 0.4.1; a panel still at it gets the new, shorter one.
        if persist.settings.details_h == 246.0 {
            persist.settings.details_h = 200.0;
        }
        persist.settings.turn_sounds_on_once();
        // Progress saved after the last full save (see `save_progress`) is newer.
        state_file::apply_progress(&data_file.with_file_name(PROGRESS_FILE), &mut persist.downloads);

        let usage = persist.usage;
        let history = persist.history;
        let month_warned = persist.month_warned;
        let mut logs = persist.logs;
        let mut queues = persist.queues;
        if !queues.iter().any(|q| q.id == MAIN_QUEUE) {
            queues.insert(0, Queue::new(MAIN_QUEUE, "Main queue"));
        }
        let mut next_id = persist.next_id.max(MAIN_QUEUE + 1);
        for q in &queues {
            next_id = next_id.max(q.id + 1);
        }
        let items: Vec<Arc<Item>> = persist
            .downloads
            .into_iter()
            .map(|mut r| {
                if matches!(r.status, Status::Connecting | Status::Downloading) {
                    r.status = Status::Stopped;
                }
                if r.status == Status::Completed {
                    r.segments.clear();
                }
                next_id = next_id.max(r.id + 1);
                let item = Item::new(r);
                if let Some(mut lines) = logs.remove(&item.id).filter(|l| !l.is_empty()) {
                    // A retry that was planned before Downtrail closed still happens (at the
                    // planned time, or shortly after opening if that has passed).
                    let last = lines.iter().rev().find(|(_, e)| *e != LogEntry::Reopened);
                    if let (Some((at, LogEntry::RetryLater { attempt, minutes, .. })), true) =
                        (last, matches!(item.rec.lock().status, Status::Failed(_)))
                    {
                        let due = (at + *minutes as i64 * 60).max(util::now_unix() + 30);
                        item.retry_from.store(*at, Relaxed);
                        item.retry_at.store(due, Relaxed);
                        item.retries.store(*attempt, Relaxed);
                    }
                    lines.push((util::now_unix(), LogEntry::Reopened));
                    *item.log.lock() = lines.into();
                }
                item
            })
            .collect();
        let queue_limits = queues
            .iter()
            .map(|q| (q.id, Arc::new(Limiter::new(q.speed_limit_kbps.saturating_mul(1024)))))
            .collect();

        let client = reqwest::Client::builder()
            .user_agent(concat!("Downtrail/", env!("CARGO_PKG_VERSION")))
            .connect_timeout(Duration::from_secs(20))
            .read_timeout(Duration::from_secs(40))
            .pool_max_idle_per_host(32)
            .proxy(crate::proxy::web())
            .build()
            .expect("failed to build HTTP client");
        let parts =reqwest::Client::builder()
            .user_agent(concat!("Downtrail/", env!("CARGO_PKG_VERSION")))
            .connect_timeout(Duration::from_secs(20))
            .read_timeout(Duration::from_secs(40))
            .pool_max_idle_per_host(32)
            .http1_only()
            .proxy(crate::proxy::web())
            .build()
            .expect("failed to build HTTP client");

        let settings = persist.settings;
        let global = Limiter::new(global_rate(&settings));

        Self(Arc::new(Inner {
            rt,
            client,
            parts,
            items: RwLock::new(items),
            queues: RwLock::new(queues),
            usage: Mutex::new(usage),
            history: Mutex::new(history),
            update: Mutex::new(UpdateState::Unknown),
            restriction: Mutex::new(Restriction::default()),
            snooze_until: AtomicI64::new(0),
            month_warned: Mutex::new(month_warned),
            net_probe: AtomicBool::new(false),
            settings: RwLock::new(settings),
            global,
            queue_limits: RwLock::new(queue_limits),
            queue_paces: Mutex::default(),
            events: Mutex::new(trouble.map(Event::StateTrouble).into_iter().collect()),
            next_id: AtomicU64::new(next_id),
            dirty: AtomicBool::new(false),
            progress_dirty: AtomicBool::new(false),
            generation: AtomicU64::new(0),
            index: Mutex::new((u64::MAX, std::collections::HashMap::new())),
            timed_rate: AtomicU64::new(0),
            schedule_seen: Default::default(),
            polite: Mutex::default(),
            polite_cap: AtomicU64::new(0),
            received_total: AtomicU64::new(0),
            checking_files: AtomicBool::new(false),
            ctx: OnceLock::new(),
            attention: OnceLock::new(),
            status: OnceLock::new(),
            status_active: AtomicBool::new(false),
            extension_seen: AtomicBool::new(false),
            extensions: Mutex::new(std::collections::BTreeMap::new()),
            backup_told: Mutex::new(String::new()),
            data_file,
            saving: Mutex::new(()),
            keep_state_file,
            integration: Mutex::new(IntegrationState::Disabled),
            integration_token: Mutex::new(None),
            awaiting_link: Mutex::new(None),
            phone: Default::default(),
            tools: Mutex::new(video::ToolsState::default()),
            ytdlp_lock: tokio::sync::RwLock::new(()),
        }))
    }

    pub fn attach_ctx(&self, ctx: egui::Context) {
        let _ = self.0.ctx.set(ctx);
    }

    pub fn set_attention_handler(&self, f: impl Fn() + Send + Sync + 'static) {
        let _ = self.0.attention.set(Box::new(f));
    }

    /// Bytes downloaded per day for the last `n` days, oldest first, ending today.
    pub fn usage_days(&self, n: usize) -> Vec<(chrono::NaiveDate, u64)> {
        let today = chrono::Local::now().date_naive();
        let usage = self.0.usage.lock();
        (0..n as i64)
            .rev()
            .map(|k| {
                let d = today - chrono::Duration::days(k);
                (d, usage.get(&d.format("%Y-%m-%d").to_string()).copied().unwrap_or(0))
            })
            .collect()
    }

    /// Bytes downloaded per month for the last `n` months, oldest first, ending this month:
    /// ((year, month), bytes).
    pub fn usage_months(&self, n: usize) -> Vec<((i32, u32), u64)> {
        use chrono::Datelike;
        let today = chrono::Local::now().date_naive();
        let usage = self.0.usage.lock();
        (0..n as i32)
            .rev()
            .map(|k| {
                let m0 = today.year() * 12 + today.month0() as i32 - k;
                let (y, m) = (m0.div_euclid(12), m0.rem_euclid(12) as u32 + 1);
                let prefix = format!("{y:04}-{m:02}");
                let total = usage.range(prefix.clone()..).take_while(|(d, _)| d.starts_with(&prefix)).map(|(_, v)| *v).sum();
                ((y, m), total)
            })
            .collect()
    }

    /// Downloads in the list whose link is one of `urls`: (id, file name).
    pub fn existing(&self, urls: &[String]) -> Vec<(u64, String)> {
        self.0
            .items
            .read()
            .iter()
            .filter_map(|i| {
                let r = i.rec.lock();
                urls.iter().any(|u| *u == r.url).then(|| (r.id, r.file_name.clone()))
            })
            .collect()
    }

    /// Which of these links are already in the list (any state).
    pub fn existing_links(&self, urls: &[String]) -> std::collections::HashSet<String> {
        let wanted: std::collections::HashSet<&str> = urls.iter().map(String::as_str).collect();
        self.0.items.read().iter().filter_map(|i| {
            let r = i.rec.lock();
            wanted.contains(r.url.as_str()).then(|| r.url.clone())
        }).collect()
    }

    /// Asks one link's size for the link list in New download (`dialogs::SizeProbes`). It waits
    /// its turn at `gate` (a few at a time), gives up after 8 seconds, and stops when `stop` is
    /// cancelled (the dialog closed). A link that answers with a web page has no size.
    pub fn probe_size(&self, url: String, headers: Headers, gate: Arc<tokio::sync::Semaphore>, stop: CancellationToken, out: Arc<Mutex<std::collections::HashMap<String, Option<u64>>>>) {
        let inner = self.0.clone();
        self.0.rt.spawn(async move {
            let work = async {
                let _turn = gate.acquire().await.ok()?;
                let probed = async {
                    let target = crate::share_links::resolve(&inner.client, &url, &headers).await?;
                    probe_adaptive(&inner.client, &target, &headers).await
                };
                let (info, _) = tokio::time::timeout(Duration::from_secs(8), probed).await.ok()?.ok()?;
                if info.page { None } else { info.size }
            };
            let size = tokio::select! {
                _ = stop.cancelled() => return,
                size = work => size,
            };
            out.lock().insert(url, size);
        });
    }

    /// The `n` most recently finished downloads: (id, file name), newest first.
    pub fn recent_completed(&self, n: usize) -> Vec<(u64, String)> {
        let mut v: Vec<(i64, u64, String)> = self
            .0
            .items
            .read()
            .iter()
            .filter_map(|i| {
                let r = i.rec.lock();
                (r.status == Status::Completed).then(|| (r.completed_at.unwrap_or(0), r.id, r.file_name.clone()))
            })
            .collect();
        v.sort_by(|a, b| b.0.cmp(&a.0));
        v.into_iter().take(n).map(|(_, id, name)| (id, name)).collect()
    }

    pub fn total_size(&self, id: u64) -> Option<u64> {
        self.0.find(id).and_then(|i| i.rec.lock().total_size)
    }

    /// The text of "Copy problem report" for a download.
    pub fn problem_report(&self, id: u64) -> Option<String> {
        let item = self.0.find(id)?;
        let rec = item.rec.lock().clone();
        let downloaded = rec.segments.iter().map(|s| s.downloaded).sum::<u64>();
        let home = std::env::var("USERPROFILE").unwrap_or_default();
        Some(crate::report::problem_report(&rec, downloaded, &item.log_entries(), &crate::win32::windows_version(), &home))
    }

    pub fn file_path(&self, id: u64) -> Option<std::path::PathBuf> {
        self.0.find(id).map(|i| i.rec.lock().path())
    }

    /// Writes the download list, queues, settings and usage to `path` (a backup, or to move
    /// to another PC).
    pub fn export(&self, path: &std::path::Path) -> Result<()> {
        self.0.export(path)
    }

    /// Where the automatic backups go.
    pub fn backup_dir(&self) -> PathBuf {
        self.0.backup_dir()
    }

    /// Adds what an export file has: downloads not already in the list (same link and file),
    /// queues by name, settings (except this PC's window layout and Start with Windows), and
    /// usage. Downloads that were running come in paused.
    ///
    /// `programs`: also take what makes Downtrail run something (commands, the video programs'
    /// paths, "open" or "run" when finished). Only with the person's yes.
    pub fn import(&self, path: &std::path::Path, programs: bool) -> Result<ImportSummary> {
        let p = read_export(path)?;
        let inner = &self.0;
        let mut summary = ImportSummary::default();
        // Queues: same name means the same queue; new ones get new ids.
        let mut queue_map = std::collections::HashMap::new();
        {
            let mut queues = inner.queues.write();
            for mut q in p.queues {
                // Sleeping or shutting down the PC is taken only with the same yes.
                if !programs {
                    q.when_done = 0;
                }
                let same = queues.iter_mut().find(|e| e.name == q.name || q.id == MAIN_QUEUE && e.id == MAIN_QUEUE);
                let id = match same {
                    Some(e) => {
                        // What the file's queue has set comes along; a plain one changes nothing.
                        let plain = Queue::new(e.id, &e.name);
                        if q.schedule.enabled || q.speed_limit_kbps > 0 || q.finish_at.is_some() || q.when_done > 0 || q.max_concurrent != plain.max_concurrent {
                            e.max_concurrent = q.max_concurrent.max(1);
                            e.schedule = q.schedule.clone();
                            e.speed_limit_kbps = q.speed_limit_kbps;
                            e.finish_at = q.finish_at;
                            if programs {
                                e.when_done = q.when_done.min(3);
                            }
                        }
                        e.id
                    }
                    None => {
                        let id = inner.next_id.fetch_add(1, Relaxed);
                        queues.push(Queue { id, active: false, ..q.clone() });
                        summary.queues += 1;
                        id
                    }
                };
                queue_map.insert(q.id, id);
            }
        }
        {
            let mut items = inner.items.write();
            let known: std::collections::HashSet<(String, PathBuf)> =
                items.iter().map(|i| { let r = i.rec.lock(); (util::without_password(&r.url), r.path()) }).collect();
            for mut rec in p.downloads {
                if known.contains(&(util::without_password(&rec.url), rec.path())) {
                    continue;
                }
                rec.id = inner.next_id.fetch_add(1, Relaxed);
                if !programs && runs_something(rec.after) {
                    rec.after = 0;
                }
                rec.queue_id = rec.queue_id.and_then(|q| queue_map.get(&q).copied());
                if matches!(rec.status, Status::Downloading | Status::Connecting) {
                    rec.status = Status::Stopped;
                }
                items.push(Item::new(rec));
                summary.downloads += 1;
            }
        }
        let keep = self.settings();
        let mut p_settings = p.settings;
        if !programs {
            p_settings.allow_commands = keep.allow_commands;
            p_settings.after_command = keep.after_command.clone();
            p_settings.ytdlp_path = keep.ytdlp_path.clone();
            p_settings.ffmpeg_path = keep.ffmpeg_path.clone();
            p_settings.js_path = keep.js_path.clone();
        }
        // Taken up the same way as a change made in Settings: site logins, the proxy, custom
        // categories, the speed limit and the browser integration all follow.
        self.update_settings(Settings {
            window: keep.window,
            columns: keep.columns,
            start_with_windows: keep.start_with_windows,
            onboarding_done: true,
            // Opening a port to the network is this PC's own choice, never a file's.
            phone: keep.phone,
            phone_port: keep.phone_port,
            ..p_settings
        });
        inner.sync_queue_limits();
        {
            let mut usage = inner.usage.lock();
            for (day, bytes) in p.usage {
                let e = usage.entry(day).or_insert(0);
                *e = (*e).max(bytes);
            }
        }
        inner.generation.fetch_add(1, Relaxed);
        inner.mark_dirty();
        inner.repaint();
        Ok(summary)
    }

    /// Whether an export file would change what Downtrail runs, so the person has to be asked.
    pub fn import_runs_programs(&self, path: &std::path::Path) -> Result<bool> {
        let p = read_export(path)?;
        let now = self.settings();
        let s = &p.settings;
        let new_path = |theirs: &str, ours: &str| !theirs.trim().is_empty() && theirs != ours;
        Ok((s.allow_commands && !now.allow_commands)
            || new_path(&s.after_command, &now.after_command)
            || new_path(&s.ytdlp_path, &now.ytdlp_path)
            || new_path(&s.ffmpeg_path, &now.ffmpeg_path)
            || new_path(&s.js_path, &now.js_path)
            || p.queues.iter().any(|q| q.when_done > 0)
            || p.downloads.iter().any(|r| runs_something(r.after)))
    }

    /// What a metered connection, battery power or full screen currently does to downloads.
    pub fn restriction(&self) -> Restriction {
        *self.0.restriction.lock()
    }

    /// Looks again, off this thread, whether finished files are still there.
    pub fn check_files(&self) {
        self.0.tick_files();
    }

    /// Renames and/or moves a finished download's file, off this thread (to another drive it
    /// is copied, which takes as long as the file is big). `state` follows along.
    pub fn move_file(&self, id: u64, name: String, dir: std::path::PathBuf, state: Arc<Mutex<MoveState>>) {
        let inner = self.0.clone();
        *state.lock() = MoveState::Moving;
        self.0.rt.spawn_blocking(move || {
            let result = inner.move_file_now(id, &name, &dir);
            *state.lock() = match result {
                Ok(()) => MoveState::Done,
                Err(e) => MoveState::Failed(e),
            };
            inner.repaint();
        });
    }

    /// Moves finished downloads' files into `dir`, keeping their names, one after another and off
    /// this thread, with the same care as `move_file`: nothing there is replaced, and the Mark of
    /// the Web stays. `state` follows along.
    pub fn move_files(&self, ids: Vec<u64>, dir: std::path::PathBuf, state: Arc<Mutex<MoveBatch>>) {
        let inner = self.0.clone();
        *state.lock() = MoveBatch { total: ids.len(), ..Default::default() };
        self.0.rt.spawn_blocking(move || {
            for id in ids {
                let name = inner.find(id).map(|i| i.rec.lock().file_name.clone());
                let result = match &name {
                    Some(n) => inner.move_file_now(id, n, &dir),
                    None => Err(FileError::Missing),
                };
                {
                    let mut s = state.lock();
                    s.done += 1;
                    match result {
                        Ok(()) => s.moved += 1,
                        Err(e) => s.failed.push((name.unwrap_or_default(), e)),
                    }
                }
                inner.repaint();
            }
            state.lock().finished = true;
            inner.repaint();
        });
    }

    /// Points a finished download at its file again, after it was moved or renamed outside
    /// Downtrail. The file itself isn't touched.
    pub fn locate_file(&self, id: u64, path: &std::path::Path) -> Result<(), FileError> {
        let inner = &self.0;
        let item = inner.find(id).ok_or(FileError::Missing)?;
        let (completed, total, has_checksum) = {
            let r = item.rec.lock();
            (r.status == Status::Completed, r.total_size, r.checksum.is_some())
        };
        if !completed || item.is_running() {
            return Err(FileError::Busy);
        }
        let meta = std::fs::metadata(path).map_err(|_| FileError::Missing)?;
        let (Some(dir), Some(name)) = (path.parent(), path.file_name().and_then(|n| n.to_str())) else {
            return Err(FileError::BadName);
        };
        if !meta.is_file() {
            return Err(FileError::Missing);
        }
        if total.is_some_and(|t| t != meta.len()) {
            return Err(FileError::WrongSize);
        }
        if inner.path_in_list(path, id) {
            return Err(FileError::InList);
        }
        {
            let mut r = item.rec.lock();
            r.save_dir = dir.to_path_buf();
            r.file_name = name.to_string();
        }
        item.missing.store(false, Relaxed);
        item.touch();
        inner.mark_dirty();
        // The same size isn't proof it's the same file; the checksum is.
        if has_checksum {
            self.verify_again(id);
        }
        inner.repaint();
        Ok(())
    }

    /// Looks up the signature of a finished program or installer that has none on record (the
    /// details panel asks, for downloads from before this was checked).
    pub fn check_signature(&self, id: u64) {
        if let Some(item) = self.0.find(id) {
            read_signature(&self.0, &item);
        }
    }

    /// Hashes a finished download again and compares it with its expected checksum (for example
    /// after the file was copied or moved back). False if there's nothing to check against.
    pub fn verify_again(&self, id: u64) -> bool {
        let Some(item) = self.0.find(id) else { return false };
        {
            let mut r = item.rec.lock();
            if r.status != Status::Completed || r.checksum.is_none() || r.checksum_checking {
                return false;
            }
            r.checksum_ok = None;
        }
        verify_checksum(&self.0, &item);
        true
    }

    /// Gives a finished download the checksum it should have, and checks the file against it.
    pub fn set_checksum(&self, id: u64, hash: String) -> bool {
        let Some(item) = self.0.find(id) else { return false };
        {
            let mut r = item.rec.lock();
            if r.status != Status::Completed || r.checksum_checking {
                return false;
            }
            (r.checksum, r.checksum_source, r.checksum_ok) = (Some(hash), None, None);
        }
        item.touch();
        self.0.mark_dirty();
        verify_checksum(&self.0, &item);
        true
    }

    /// Works out a finished file's SHA-256 off the UI thread; the answer comes as `Event::Hashed`.
    pub fn hash_file(&self, id: u64) {
        let Some(path) = self.file_path(id) else { return };
        let inner = self.0.clone();
        std::thread::spawn(move || {
            let hash = util::file_sha256(&path).ok();
            inner.push_event(Event::Hashed(hash));
        });
    }

    /// Sets a speed limit for these downloads (KB/s, 0 for none). Applies at once.
    pub fn set_speed_limit(&self, ids: &[u64], kbps: u64) {
        for id in ids {
            if let Some(item) = self.0.find(*id) {
                item.rec.lock().speed_limit_kbps = kbps;
                self.0.apply_item_rate(&item, item.pace.load(Relaxed));
                item.touch();
            }
        }
        self.0.mark_dirty();
    }

    pub fn pause_all(&self) {
        let ids: Vec<u64> = self.0.items.read().iter().filter(|i| i.is_running()).map(|i| i.rec.lock().id).collect();
        for id in ids {
            self.0.pause(id);
        }
    }

    /// Resumes every paused (stopped, unfinished) download.
    pub fn resume_all(&self) {
        let paused: Vec<(Arc<Item>, Option<u64>)> = self
            .0
            .items
            .read()
            .iter()
            .filter(|i| !i.is_running())
            .filter_map(|i| {
                let r = i.rec.lock();
                // One waiting for its own time keeps waiting.
                (r.status == Status::Stopped && r.start_at.is_none()).then(|| (i.clone(), r.queue_id))
            })
            .collect();
        // Each queue takes only as many as it runs at once; the rest wait their turn in it.
        let mut room: std::collections::HashMap<u64, usize> = self.0.queues.read().iter().map(|q| (q.id, q.max_concurrent.max(1))).collect();
        for item in self.0.items.read().iter().filter(|i| i.is_running()) {
            if let Some(free) = item.rec.lock().queue_id.and_then(|q| room.get_mut(&q)) {
                *free = free.saturating_sub(1);
            }
        }
        let mut waiting = std::collections::HashSet::new();
        for (item, queue) in paused {
            if let Some((q, free)) = queue.and_then(|q| room.get_mut(&q).map(|free| (q, free))) {
                if *free == 0 {
                    item.user_paused.store(false, Relaxed);
                    waiting.insert(q);
                    continue;
                }
                *free -= 1;
            }
            self.0.start(item.id);
        }
        for q in self.0.queues.write().iter_mut().filter(|q| waiting.contains(&q.id) && !q.active) {
            (q.active, q.drain, q.ran, q.resumed) = (true, false, false, true);
        }
    }

    pub fn update_state(&self) -> UpdateState {
        self.0.update.lock().clone()
    }

    /// Checks for a newer release shortly after start, then once a day, while "Check for
    /// updates" is on. One request to GitHub's public API; nothing about the user is sent.
    pub fn start_update_checks(&self) {
        let engine = self.clone();
        self.0.rt.spawn(async move {
            tokio::time::sleep(Duration::from_secs(10)).await;
            loop {
                if engine.0.settings.read().check_updates {
                    engine.check_update().await;
                }
                tokio::time::sleep(Duration::from_secs(24 * 3600)).await;
            }
        });
    }

    /// "Watch for new versions" on or off; turning it on asks GitHub straight away.
    pub fn set_watch(&self, ids: &[u64], on: bool) {
        for item in self.0.items.read().iter().filter(|i| ids.contains(&i.id)) {
            {
                let mut r = item.rec.lock();
                r.watch = on && crate::watch::can_watch(&r.url);
                r.watch_checked = 0;
                if !on {
                    r.newer = None;
                }
            }
            item.touch();
        }
        self.0.mark_dirty();
        if on {
            let engine = self.clone();
            self.0.rt.spawn(async move { engine.check_watched().await });
        }
    }

    /// Asks about every watched download not asked about for a day.
    async fn check_watched(&self) {
        const DAY: i64 = 24 * 3600;
        let now = util::now_unix();
        let due: Vec<(Arc<Item>, String)> = self
            .0
            .items
            .read()
            .iter()
            .filter_map(|i| {
                let r = i.rec.lock();
                (r.watch && now - r.watch_checked >= DAY).then(|| (i.clone(), r.url.clone()))
            })
            .collect();
        for (item, url) in due {
            self.check_one(&item, &url, false).await;
        }
    }

    /// "Check for a new version now": asks about each watched download in `ids` and answers
    /// for each one. Those not watched are left alone.
    pub fn check_now(&self, ids: &[u64]) {
        let watched: Vec<(Arc<Item>, String)> = self
            .0
            .items
            .read()
            .iter()
            .filter(|i| ids.contains(&i.id))
            .filter_map(|i| {
                let r = i.rec.lock();
                r.watch.then(|| (i.clone(), r.url.clone()))
            })
            .collect();
        let engine = self.clone();
        self.0.rt.spawn(async move {
            for (item, url) in watched {
                engine.check_one(&item, &url, true).await;
            }
        });
    }

    async fn check_one(&self, item: &Item, url: &str, asked: bool) {
        let Ok(found) = crate::watch::check(&self.0.client, url, GITHUB_API).await else {
            if asked {
                let name = item.rec.lock().file_name.clone();
                self.0.push_event(Event::WatchFailed { name });
            }
            return;
        };
        let (news, name) = {
            let mut r = item.rec.lock();
            if !r.watch {
                return;
            }
            r.watch_checked = util::now_unix();
            // Said once per version, and again when asked.
            let news = found.clone().filter(|f| asked || r.newer.as_ref().map(|n| &n.tag) != Some(&f.tag));
            r.newer = found;
            (news, r.file_name.clone())
        };
        item.touch();
        self.0.mark_dirty();
        match news {
            Some(n) => self.0.push_event(Event::NewVersion { id: item.id, name: n.name, tag: n.tag }),
            None if asked => self.0.push_event(Event::NoNewVersion { name }),
            None => {}
        }
    }

    /// Looks at watched downloads a little after start, then every hour (each one once a day).
    pub fn start_watch_checks(&self) {
        let engine = self.clone();
        self.0.rt.spawn(async move {
            tokio::time::sleep(Duration::from_secs(20)).await;
            loop {
                engine.check_watched().await;
                tokio::time::sleep(Duration::from_secs(3600)).await;
            }
        });
    }

    /// Whether "Update now" can install over this copy: an installed copy (the uninstaller sits
    /// next to the exe) and a release with an installer and checksums. Portable copies open
    /// the release page instead.
    /// The timed speed limit in effect right now (kbps and when it ends), if it is lower than
    /// the overall limit or that is off.
    pub fn timed_limit_now(&self) -> Option<(u64, u8, u8)> {
        if self.0.timed_rate.load(Relaxed) == 0 {
            return None;
        }
        let s = self.0.settings.read();
        let t = s.timed_on(chrono::Local::now())?;
        (!s.speed_limit_enabled || t.kbps < s.speed_limit_kbps).then_some((t.kbps, t.to_h, t.to_m))
    }

    pub fn can_self_update(&self) -> bool {
        let installed = std::env::current_exe()
            .ok()
            .and_then(|e| e.parent().map(|d| d.join("unins000.exe").exists()))
            .unwrap_or(false);
        installed && matches!(self.update_state(), UpdateState::Available { installer: Some(_), sums: Some(_), .. })
    }

    /// "Update now": downloads the new installer, checks its SHA-256 against the release's
    /// checksum file, and runs it silently. The installer asks Downtrail to save and quit, and
    /// starts the new version when it is done.
    pub fn install_update(&self) {
        let UpdateState::Available { installer: Some(installer), sums: Some(sums), .. } = self.update_state() else { return };
        let engine = self.clone();
        self.0.rt.spawn(async move {
            let inner = &engine.0;
            let before = std::mem::replace(&mut *inner.update.lock(), UpdateState::Downloading);
            inner.repaint();
            let res = async {
                let path = fetch_installer(&inner.client, &installer, &sums).await?;
                let all_users = std::env::current_exe().ok().and_then(|e| e.parent().map(crate::win32::installed_for_all_users)).unwrap_or(false);
                let mode = if all_users { "/ALLUSERS" } else { "/CURRENTUSER" };
                std::process::Command::new(&path)
                    .args(["/SILENT", "/SUPPRESSMSGBOXES", "/NORESTART", mode, "/LAUNCH=1"])
                    .spawn()
                    .context("cannot start the installer")?;
                anyhow::Ok(())
            }
            .await;
            match res {
                // The installer takes over from here; keep showing "Downloading" until it closes us.
                Ok(()) => {}
                Err(e) => {
                    crate::perf::note(&format!("update: {e:#}"));
                    *inner.update.lock() = UpdateState::InstallFailed(short_error(&e));
                    let _ = before;
                }
            }
            inner.repaint();
        });
    }

    /// Loads the latest releases' notes from GitHub into `slot` (Settings → About → Changelog).
    pub fn fetch_releases(&self, slot: Arc<Mutex<ReleasesState>>) {
        *slot.lock() = ReleasesState::Loading;
        let inner = self.0.clone();
        self.0.rt.spawn(async move {
            let req = inner
                .client
                .get(RELEASES_LIST_API)
                .header("User-Agent", concat!("Downtrail/", env!("CARGO_PKG_VERSION")))
                .header("Accept", "application/vnd.github+json");
            let body = match tokio::time::timeout(Duration::from_secs(15), req.send()).await {
                Ok(Ok(r)) if r.status().is_success() => r.text().await.ok(),
                _ => None,
            };
            let notes = body.and_then(|b| serde_json::from_str::<serde_json::Value>(&b).ok()).and_then(|v| {
                Some(
                    v.as_array()?
                        .iter()
                        .filter(|r| !r.get("draft").and_then(|d| d.as_bool()).unwrap_or(false))
                        .filter_map(|r| {
                            Some(ReleaseNote {
                                version: r.get("tag_name")?.as_str()?.trim_start_matches('v').to_string(),
                                date: r.get("published_at").and_then(|d| d.as_str()).unwrap_or("").chars().take(10).collect(),
                                body: r.get("body").and_then(|b| b.as_str()).unwrap_or("").to_string(),
                            })
                        })
                        .collect(),
                )
            });
            *slot.lock() = match notes {
                Some(n) => ReleasesState::Done(n),
                None => ReleasesState::Failed,
            };
            inner.repaint();
        });
    }

    /// "Check for updates" in Settings → About.
    pub fn check_update_now(&self) {
        let engine = self.clone();
        self.0.rt.spawn(async move { engine.check_update().await });
    }

    async fn check_update(&self) {
        let inner = &self.0;
        let was = std::mem::replace(&mut *inner.update.lock(), UpdateState::Checking);
        inner.repaint();
        let req = inner
            .client
            .get(RELEASES_API)
            .header("User-Agent", concat!("Downtrail/", env!("CARGO_PKG_VERSION")))
            .header("Accept", "application/vnd.github+json");
        let body = match tokio::time::timeout(Duration::from_secs(15), req.send()).await {
            Ok(Ok(r)) if r.status().is_success() => r.text().await.ok(),
            _ => None,
        };
        let release = body.and_then(|b| serde_json::from_str::<serde_json::Value>(&b).ok()).and_then(|v| {
            let tag = v.get("tag_name")?.as_str()?.trim_start_matches('v').to_string();
            let url = v.get("html_url").and_then(|u| u.as_str()).unwrap_or(RELEASES_PAGE).to_string();
            let asset = |want: &dyn Fn(&str) -> bool| -> Option<String> {
                v.get("assets")?.as_array()?.iter().find_map(|a| {
                    let name = a.get("name")?.as_str()?;
                    if want(name) {
                        a.get("browser_download_url")?.as_str().map(String::from)
                    } else {
                        None
                    }
                })
            };
            // The installer built for this processor.
            let installer = installer_endings(cfg!(target_arch = "aarch64")).iter().find_map(|end| asset(&|n| n.ends_with(end)));
            let sums = asset(&|n| n.starts_with("SHA256SUMS") && n.ends_with(".txt"));
            Some((tag, url, installer, sums))
        });
        let state = match release {
            // A later check that didn't get through forgets nothing already found.
            None if matches!(was, UpdateState::Available { .. }) => was.clone(),
            None => UpdateState::Failed,
            Some((tag, url, installer, sums)) if util::is_newer_version(&tag, env!("CARGO_PKG_VERSION")) => {
                UpdateState::Available { version: tag, url, installer, sums }
            }
            Some(_) => UpdateState::UpToDate,
        };
        if let UpdateState::Available { version, .. } = &state {
            if !matches!(&was, UpdateState::Available { version: v, .. } if v == version) {
                inner.push_event(Event::UpdateAvailable { version: version.clone() });
            }
        }
        *inner.update.lock() = state;
        inner.repaint();
    }

    /// Bytes downloaded today and this month (local time).
    pub fn usage(&self) -> (u64, u64) {
        let now = chrono::Local::now();
        let (day, month) = (now.format("%Y-%m-%d").to_string(), now.format("%Y-%m").to_string());
        let usage = self.0.usage.lock();
        let today = usage.get(&day).copied().unwrap_or(0);
        let this_month = usage.range(month.clone()..).take_while(|(k, _)| k.starts_with(&month)).map(|(_, v)| *v).sum();
        (today, this_month)
    }

    /// Whether the browser extension has contacted Downtrail this session.
    pub fn extension_seen(&self) -> bool {
        self.0.extension_seen.load(Relaxed)
    }

    /// The browsers whose extension has contacted Downtrail this session: (browser, extension
    /// version, unix time of its last contact), browser being firefox, chrome, edge or other.
    pub fn extensions_seen(&self) -> Vec<(String, String, i64)> {
        self.0.extensions.lock().iter().map(|(b, (v, t))| (b.clone(), v.clone(), *t)).collect()
    }

    /// Called from the engine's tick (every 500 ms, any thread) while downloads run, and once
    /// more when the last one stops.
    pub fn set_status_handler(&self, f: impl Fn(TransferSummary) + Send + Sync + 'static) {
        let _ = self.0.status.set(Box::new(f));
    }

    pub fn start_background(&self) {
        self.0.rt.spawn(tick_loop(self.0.clone()));
        video::remove_old_cookie_files();
        browsers::remove_old_copies();
        // Installers from earlier updates. One that is running now is held by Windows and stays.
        let _ = std::fs::remove_dir_all(std::env::temp_dir().join("Downtrail-update"));
        self.restart_integration();
        self.restart_phone();
    }

    pub(crate) fn phone(&self) -> &crate::remote::Phone {
        &self.0.phone
    }
    /// The folder the list is kept in.
    pub(crate) fn data_dir_path(&self) -> PathBuf {
        self.0.data_file.parent().map(PathBuf::from).unwrap_or_default()
    }
    pub(crate) fn handle(&self) -> &Handle {
        &self.0.rt
    }
    pub(crate) fn repaint(&self) {
        self.0.repaint();
    }
    pub(crate) fn push_event(&self, e: Event) {
        self.0.push_event(e);
    }
    /// The file a link gives, or None for a web page, an error or no answer.
    pub(crate) async fn look_before_start(&self, url: &str) -> Option<ProbeInfo> {
        self.0.look_before_start(url, &Headers::new()).await
    }
    /// Opens the New download dialog with this link, as a link from the browser does.
    pub(crate) fn ask_to_add(&self, url: String) {
        self.0.push_event(Event::AddRequest {
            urls: vec![url],
            name: None,
            headers: Headers::new(),
            checksum: None,
            checksums: Vec::new(),
            page: None,
            silent: false,
            unchecked: Vec::new(),
            title: String::new(),
            cli: None,
            later: None,
        });
    }

    /// Tries to start the browser integration again (after an error, e.g. a busy port).
    pub fn retry_integration(&self) {
        self.restart_integration();
    }

    fn restart_integration(&self) {
        if let Some(t) = self.0.integration_token.lock().take() {
            t.cancel();
        }
        let s = self.settings();
        if s.integration {
            let token = CancellationToken::new();
            *self.0.integration_token.lock() = Some(token.clone());
            self.0.set_integration(IntegrationState::Starting);
            self.0
                .rt
                .spawn(crate::integration::serve(self.0.clone(), s.port, token));
        } else {
            self.0.set_integration(IntegrationState::Disabled);
        }
    }

    /// Changes whenever downloads are added or removed.
    pub fn generation(&self) -> u64 {
        self.0.generation.load(Relaxed)
    }

    pub fn items(&self) -> Vec<Arc<Item>> {
        self.0.items.read().clone()
    }
    pub fn queues(&self) -> Vec<Queue> {
        self.0.queues.read().clone()
    }
    pub fn settings(&self) -> Settings {
        self.0.settings.read().clone()
    }
    /// Whether the video pack is switched on (cheap enough to ask every frame).
    pub fn video_pack_on(&self) -> bool {
        self.0.settings.read().video_pack
    }
    pub fn integration_state(&self) -> IntegrationState {
        self.0.integration.lock().clone()
    }
    pub fn drain_events(&self) -> Vec<Event> {
        std::mem::take(&mut *self.0.events.lock())
    }

    pub fn update_settings(&self, s: Settings) {
        crate::logins::set_rules(&s.site_rules);
        crate::proxy::activate(crate::proxy::Config::of(&s));
        let old = std::mem::replace(&mut *self.0.settings.write(), s.clone());
        if old.custom_categories != s.custom_categories {
            crate::model::set_custom_categories(&s.custom_categories);
            // Every row's category is worked out again.
            self.0.generation.fetch_add(1, Relaxed);
            self.0.repaint();
        }
        self.0.apply_global_rate();
        if old.integration != s.integration || old.port != s.port {
            self.restart_integration();
        }
        // The browser's port and switch too: the two can't share a port.
        if old.phone != s.phone || old.phone_port != s.phone_port || old.port != s.port || old.integration != s.integration {
            self.restart_phone();
        }
        if old.start_with_windows != s.start_with_windows && !isolated() {
            if let Err(e) = crate::autostart::set(s.start_with_windows) {
                crate::perf::note(&format!("start with Windows: {e}"));
            }
        }
        self.0.mark_dirty();
    }

    /// Links from this copy's own command line, with their options (`Inner::deliver_cli`).
    pub fn deliver_cli(&self, urls: Vec<String>, add: crate::cli::CliAdd) {
        self.0.clone().deliver_cli(urls, add);
    }

    pub fn add(&self, o: AddOptions) -> u64 {
        self.add_with(o, None, None, None)
    }

    /// Adds a stream (HLS or DASH): `o.url` is its playlist link, `job` what to take from it.
    pub fn add_stream(&self, o: AddOptions, job: StreamJob) -> u64 {
        self.add_with(o, Some(job), None, None)
    }

    /// Adds a video-site download: `o.url` is the page link, `job` what to take from it.
    pub fn add_video(&self, o: AddOptions, job: VideoJob) -> u64 {
        self.add_with(o, None, Some(job), None)
    }

    /// Adds one file out of a .zip on a server.
    pub fn add_zip(&self, o: AddOptions, job: ZipJob) -> u64 {
        self.add_with(o, None, None, Some(job))
    }

    fn add_with(&self, o: AddOptions, stream: Option<StreamJob>, video: Option<VideoJob>, zip: Option<ZipJob>) -> u64 {
        let inner = &self.0;
        let base = o
            .file_name
            .filter(|n| !n.trim().is_empty())
            .or_else(|| util::filename_from_url(&o.url))
            .unwrap_or_else(|| "download".into());
        let base = util::sanitize_filename(&base);
        let name = {
            let items = inner.items.read();
            let taken: Vec<String> = items
                .iter()
                .filter_map(|i| {
                    let r = i.rec.lock();
                    (r.save_dir == o.save_dir).then(|| r.file_name.to_lowercase())
                })
                .collect();
            let in_list = taken.contains(&base.to_lowercase());
            if o.overwrite && !in_list {
                // Replacing a file on disk is fine; another download in the list keeps its name.
                base.clone()
            } else {
                util::unique_name(&o.save_dir, &base, |c| taken.contains(&c.to_lowercase()))
            }
        };
        let id = inner.next_id.fetch_add(1, Relaxed);
        // Published checksums are looked for on web servers only.
        let web = !crate::ftp::is_ftp(&o.url);
        // The page the link was on, kept apart from the headers so it can be searched and reopened.
        let page_url = o.headers.iter().find(|(k, v)| k.eq_ignore_ascii_case("referer") && (v.starts_with("http://") || v.starts_with("https://"))).map(|(_, v)| v.clone()).unwrap_or_default();
        let rec = DownloadRecord {
            id,
            url: o.url,
            file_name: name,
            save_dir: o.save_dir,
            total_size: o.size_hint,
            resumable: o.resumable_hint,
            segments: Vec::new(),
            status: Status::Stopped,
            added_at: util::now_unix(),
            completed_at: None,
            failed_at: None,
            after: o.after,
            tags: Vec::new(),
            active_secs: 0,
            active_ms: 0,
            connections: o.connections.clamp(1, 32),
            speed_limit_kbps: 0,
            in_order: false,
            queue_id: o.queue_id,
            queue_pos: None,
            headers: o.headers,
            validator: None,
            checksum_lookup: o.checksum.is_none() && o.find_checksum && inner.settings.read().find_checksums && web,
            checksum: o.checksum,
            checksum_ok: None,
            signature: None,
            unpacked_to: None,
            zip,
            mirrors: Vec::new(),
            finish_by: None,
            pace: PaceState::Ok,
            checksum_source: o.checksum_source,
            checksum_checking: false,
            start_at: None,
            start_set_at: None,
            stream,
            video,
            page_url,
            page_title: String::new(),
            watch: false,
            watch_checked: 0,
            newer: None,
            group: None,
        };
        let lookup = rec.checksum_lookup.then(|| (rec.url.clone(), rec.file_name.clone()));
        let found = rec.checksum.clone().zip(rec.checksum_source.clone());
        let item = Item::new(rec);
        item.log(LogEntry::Added);
        if let Some((hash, source)) = found {
            item.log(LogEntry::ChecksumFound { hash, source });
        }
        inner.items.write().push(item.clone());
        if let Some((url, name)) = lookup {
            // Published checksum files and GitHub's asset hash; the server's headers are read
            // when the download starts (`download`).
            let (inner2, item) = (inner.clone(), item.clone());
            inner.rt.spawn(async move {
                let found = tokio::time::timeout(Duration::from_secs(25), checksum::lookup(&inner2.client, &url, &[name], GITHUB_API)).await.ok().flatten();
                if let Some((hash, source)) = found {
                    set_found_checksum(&inner2, &item, hash, source);
                }
            });
        }
        inner.generation.fetch_add(1, Relaxed);
        inner.mark_dirty();
        if o.start {
            inner.start(id);
        }
        inner.repaint();
        id
    }

    pub fn start(&self, id: u64) {
        if let Some(i) = self.0.find(id) {
            i.net_failed.store(false, Relaxed);
            i.policy_paused.store(false, Relaxed);
            i.clear_retry();
        }
        self.0.start(id);
    }
    pub fn pause(&self, id: u64) {
        if let Some(i) = self.0.find(id) {
            i.net_failed.store(false, Relaxed);
            i.policy_paused.store(false, Relaxed);
            i.clear_retry();
            // Pausing a download that waits for its time cancels the wait.
            if i.rec.lock().start_at.take().is_some() {
                i.touch();
                self.0.mark_dirty();
                self.0.repaint();
            }
        }
        self.0.pause(id);
    }
    /// Starts this download by itself at `at` (Unix seconds). It leaves its queue, whose own
    /// times would otherwise decide.
    pub fn schedule(&self, id: u64, at: i64) {
        if let Some(item) = self.0.find(id) {
            {
                let mut r = item.rec.lock();
                if item.is_running() || r.status == Status::Completed {
                    return;
                }
                r.start_at = Some(at);
                r.start_set_at = Some(util::now_unix());
                r.queue_id = None;
            }
            item.touch();
            self.0.mark_dirty();
            self.0.repaint();
        }
    }
    /// Starts every failed download again.
    pub fn retry_failed(&self) {
        let ids: Vec<u64> = self
            .0
            .items
            .read()
            .iter()
            .filter(|i| !i.is_running() && matches!(i.rec.lock().status, Status::Failed(_)))
            .map(|i| i.id)
            .collect();
        for id in ids {
            self.start(id);
        }
    }
    pub fn restart(&self, id: u64) {
        let Some(item) = self.0.find(id) else { return };
        if item.is_running() {
            return;
        }
        item.clear_retry();
        {
            let mut r = item.rec.lock();
            // A video starts over: drop what yt-dlp kept, and let it replace its finished file.
            if r.video.is_some() {
                video::remove_work_dir(&video::work_dir(&r));
                let finished = r.status == Status::Completed;
                if let Some(v) = r.video.as_mut() {
                    v.has_file |= finished;
                }
            }
            r.segments.clear();
            r.total_size = None;
            r.status = Status::Stopped;
            r.completed_at = None;
            r.checksum_ok = None;
            r.signature = None;
            r.unpacked_to = None;
        }
        item.missing.store(false, Relaxed);
        item.touch();
        self.0.start(id);
    }

    /// Adds `tag` to these downloads (or removes it). Case doesn't make a new tag: "Work" and
    /// "work" are the same one, and the first spelling stays.
    pub fn set_tag(&self, ids: &[u64], tag: &str, on: bool) {
        let tag = tag.trim();
        if tag.is_empty() {
            return;
        }
        let id = crate::model::tag_id(tag);
        let existing = self.0.items.read().iter().find_map(|i| i.rec.lock().tags.iter().find(|t| crate::model::tag_id(t) == id).cloned());
        let name = existing.unwrap_or_else(|| tag.to_string());
        for item in self.0.items.read().iter().filter(|i| ids.contains(&i.id)) {
            let mut r = item.rec.lock();
            let has = r.tags.iter().any(|t| crate::model::tag_id(t) == id);
            if on && !has {
                r.tags.push(name.clone());
            } else if !on && has {
                r.tags.retain(|t| crate::model::tag_id(t) != id);
            } else {
                continue;
            }
            drop(r);
            item.touch();
        }
        self.0.mark_dirty();
    }

    pub fn remove(&self, ids: &[u64], delete_files: bool) {
        let wanted: std::collections::HashSet<u64> = ids.iter().copied().collect();
        let removed: Vec<Arc<Item>> = {
            let mut items = self.0.items.write();
            let (rm, keep): (Vec<_>, Vec<_>) =
                items.drain(..).partition(|i| wanted.contains(&i.id));
            *items = keep;
            rm
        };
        self.0.generation.fetch_add(1, Relaxed);
        self.0.remember(&removed);
        self.0.taken_from_queues(removed.iter().filter_map(|i| {
            let r = i.rec.lock();
            (r.status != Status::Completed).then_some(r.queue_id).flatten()
        }));
        for item in removed {
            if let Some(t) = item.task.lock().as_ref() {
                t.cancel();
            }
            if delete_files {
                let (path, work, stream) = {
                    let r = item.rec.lock();
                    (r.path(), r.video.is_some().then(|| video::work_dir(&r)), r.stream.is_some())
                };
                let item = item.clone();
                let permanently = self.0.settings.read().delete_permanently;
                self.0.rt.spawn(async move {
                    for _ in 0..100 {
                        if !item.is_running() {
                            break;
                        }
                        tokio::time::sleep(Duration::from_millis(50)).await;
                    }
                    // Only a file this download wrote: one that never got as far as writing (or
                    // an unfinished video, which only has its work folder) leaves a file of the
                    // same name alone, it is somebody else's. (A video restarted after
                    // finishing still owns the earlier file.)
                    let ours = {
                        let r = item.rec.lock();
                        r.status == Status::Completed
                            || r.video.as_ref().map_or(!r.segments.is_empty(), |v| v.has_file)
                    };
                    if ours {
                        let _ = util::delete_file(&path, permanently);
                    }
                    // A stream's separate picture and sound, or its .mp4 in the making.
                    if stream {
                        for part in ["video.part", "audio.part", "mp4.part"] {
                            let part = streams::sibling(&path, part);
                            if part.is_file() {
                                let _ = util::delete_file(&part, permanently);
                            }
                        }
                    }
                    if let Some(work) = work {
                        // Unfinished pieces go where deleted files go, as the dialog says.
                        if permanently || util::delete_file(&work, false).is_err() {
                            video::remove_work_dir(&work);
                        }
                    }
                });
            }
        }
        self.0.mark_dirty();
    }

    /// Removes downloads from the list (files are kept) and returns what `restore` needs to put
    /// them back: each record, and whether it was running.
    pub fn remove_for_undo(&self, ids: &[u64]) -> Vec<(DownloadRecord, bool)> {
        let wanted: std::collections::HashSet<u64> = ids.iter().copied().collect();
        let snapshot: Vec<(DownloadRecord, bool)> = self
            .0
            .items
            .read()
            .iter()
            .filter(|i| wanted.contains(&i.id))
            .map(|i| {
                let mut rec = i.rec.lock().clone();
                // A running download comes back stopped; its recorded progress is never ahead of
                // the bytes on disk, so resuming from it is safe.
                if matches!(rec.status, Status::Connecting | Status::Downloading) {
                    rec.status = Status::Stopped;
                }
                (rec, i.is_running())
            })
            .collect();
        self.remove(ids, false);
        snapshot
    }

    /// Removed downloads, the newest first.
    pub fn history(&self) -> Vec<HistoryEntry> {
        self.0.history.lock().iter().rev().cloned().collect()
    }

    /// Forgets one entry of the history (by its download's id), or all of them.
    pub fn forget_history(&self, id: Option<u64>) {
        self.0.history.lock().retain(|h| id.is_some_and(|id| h.id != id));
        self.0.mark_dirty();
    }

    /// Puts back downloads removed with `remove_for_undo`, resuming those that were running.
    pub fn restore(&self, records: Vec<(DownloadRecord, bool)>) {
        // Back in the list, so not history any more.
        self.0.history.lock().retain(|h| !records.iter().any(|(r, _)| r.id == h.id));
        let mut resume = Vec::new();
        {
            let mut items = self.0.items.write();
            for (rec, was_running) in records {
                if items.iter().any(|i| i.id == rec.id) {
                    continue;
                }
                if was_running {
                    resume.push(rec.id);
                }
                items.push(Item::new(rec));
            }
            items.sort_by_key(|i| i.id);
        }
        self.0.generation.fetch_add(1, Relaxed);
        self.0.mark_dirty();
        for id in resume {
            self.start(id);
        }
    }

    /// The title of the page a download's link was on.
    pub fn set_page_title(&self, id: u64, title: &str) {
        if let Some(item) = self.0.items.read().iter().find(|i| i.id == id) {
            item.rec.lock().page_title = title.to_string();
            item.touch();
            self.0.mark_dirty();
        }
    }

    /// Keeps these downloads as one group under `name`, or (with None) lets them go their own
    /// ways again.
    pub fn set_group(&self, ids: &[u64], name: Option<&str>) {
        let group = name.zip(ids.iter().min()).map(|(name, &id)| GroupTag { id, name: name.to_string() });
        for item in self.0.items.read().iter().filter(|i| ids.contains(&i.id)) {
            item.rec.lock().group = group.clone();
            item.touch();
        }
        self.0.mark_dirty();
        self.0.repaint();
    }

    /// Whether a download waits its turn in a queue, so it can be moved within it: not one
    /// that is running, paused by hand, failed or finished.
    pub fn can_move_in_queue(&self, id: u64) -> bool {
        self.0.find(id).is_some_and(|i| {
            let r = i.rec.lock();
            r.queue_id.is_some() && r.status == Status::Stopped && !i.is_running() && !i.user_paused()
        })
    }

    /// Moves an unfinished download earlier or later among those waiting in its queue.
    pub fn move_in_queue(&self, id: u64, to: crate::model::QueueMove) {
        use crate::model::QueueMove;
        let items = self.0.items.read();
        let Some(queue) = items.iter().find(|i| i.id == id).and_then(|i| i.rec.lock().queue_id) else { return };
        let mut members: Vec<(i64, u64, &Arc<Item>)> = items
            .iter()
            .filter(|i| !i.is_running() && !i.user_paused())
            .filter_map(|i| {
                let r = i.rec.lock();
                (r.queue_id == Some(queue) && r.status == Status::Stopped).then(|| (r.queue_key(), i.id, i))
            })
            .collect();
        members.sort_by_key(|m| (m.0, m.1));
        let Some(from) = members.iter().position(|m| m.1 == id) else { return };
        let at = match to {
            QueueMove::Next => 0,
            QueueMove::Earlier => from.saturating_sub(1),
            QueueMove::Later => (from + 1).min(members.len() - 1),
        };
        if at == from {
            return;
        }
        // Numbered from just before the first, so ones added later still come after them all.
        let first = members[0].0 - members.len() as i64;
        let moved = members.remove(from);
        members.insert(at, moved);
        for (n, (_, _, item)) in members.iter().enumerate() {
            item.rec.lock().queue_pos = Some(first + n as i64);
            item.touch();
        }
        self.0.mark_dirty();
    }

    /// Whether `id` can be dropped just before or after `target`: two downloads waiting in the
    /// same queue.
    pub fn can_place_in_queue(&self, id: u64, target: u64) -> bool {
        id != target
            && self.can_move_in_queue(id)
            && self.can_move_in_queue(target)
            && self.0.find(id).zip(self.0.find(target)).is_some_and(|(a, b)| {
                let queue = a.rec.lock().queue_id;
                queue == b.rec.lock().queue_id
            })
    }

    /// Moves a waiting download to start just before `target` (`after`: just after it).
    pub fn place_in_queue(&self, id: u64, target: u64, after: bool) {
        if !self.can_place_in_queue(id, target) {
            return;
        }
        let items = self.0.items.read();
        let queue = items.iter().find(|i| i.id == id).and_then(|i| i.rec.lock().queue_id);
        let mut members: Vec<(i64, u64, &Arc<Item>)> = items
            .iter()
            .filter(|i| !i.is_running() && !i.user_paused())
            .filter_map(|i| {
                let r = i.rec.lock();
                (r.queue_id == queue && r.status == Status::Stopped).then(|| (r.queue_key(), i.id, i))
            })
            .collect();
        members.sort_by_key(|m| (m.0, m.1));
        let first = members.first().map_or(0, |m| m.0) - members.len() as i64;
        let Some(from) = members.iter().position(|m| m.1 == id) else { return };
        let moved = members.remove(from);
        let Some(at) = members.iter().position(|m| m.1 == target) else { return };
        members.insert(at + usize::from(after), moved);
        for (n, (_, _, item)) in members.iter().enumerate() {
            item.rec.lock().queue_pos = Some(first + n as i64);
            item.touch();
        }
        self.0.mark_dirty();
        self.0.repaint();
    }

    pub fn set_queue(&self, ids: &[u64], queue: Option<u64>) {
        let wanted: std::collections::HashSet<u64> = ids.iter().copied().collect();
        let mut left = Vec::new();
        for item in self.0.items.read().iter().filter(|i| wanted.contains(&i.id)) {
            {
                let mut r = item.rec.lock();
                if r.queue_id != queue {
                    r.queue_pos = None;
                    left.extend(r.queue_id.filter(|_| r.status != Status::Completed));
                }
                r.queue_id = queue;
                // A queue has its own times.
                if queue.is_some() {
                    r.start_at = None;
                }
            }
            item.touch();
        }
        self.0.taken_from_queues(left.into_iter());
        self.0.mark_dirty();
    }

    pub fn add_queue(&self, name: &str) -> u64 {
        let id = self.0.next_id.fetch_add(1, Relaxed);
        self.0.queues.write().push(Queue::new(id, name));
        self.0.sync_queue_limits();
        self.0.mark_dirty();
        id
    }

    pub fn update_queue(&self, q: &Queue) {
        if let Some(e) = self.0.queues.write().iter_mut().find(|e| e.id == q.id) {
            e.name = q.name.clone();
            e.max_concurrent = q.max_concurrent.max(1);
            e.schedule = q.schedule.clone();
            e.speed_limit_kbps = q.speed_limit_kbps;
            e.when_done = q.when_done.min(3);
            e.finish_at = q.finish_at;
        }
        self.0.sync_queue_limits();
        self.0.mark_dirty();
    }

    pub fn remove_queue(&self, id: u64) {
        if id == MAIN_QUEUE {
            return;
        }
        self.0.stop_queue(id);
        self.0.queues.write().retain(|q| q.id != id);
        for item in self.0.items.read().iter() {
            let mut r = item.rec.lock();
            if r.queue_id == Some(id) {
                r.queue_id = Some(MAIN_QUEUE);
                // A place set by hand was a place in the queue that is gone.
                r.queue_pos = None;
            }
        }
        self.0.sync_queue_limits();
        self.0.mark_dirty();
    }

    pub fn start_queue(&self, id: u64) {
        self.0.start_queue(id);
    }
    pub fn stop_queue(&self, id: u64) {
        self.0.stop_queue(id);
    }

    /// Stops a queue once what it is downloading has finished.
    pub fn drain_queue(&self, id: u64) {
        let running = self.0.items.read().iter().any(|i| i.is_running() && i.rec.lock().queue_id == Some(id));
        if !running {
            self.0.stop_queue(id);
            return;
        }
        if let Some(q) = self.0.queues.write().iter_mut().find(|q| q.id == id && q.active) {
            q.drain = true;
        }
        self.0.repaint();
    }

    /// Pauses everything until `until` (Unix seconds); what was running continues then.
    pub fn pause_for(&self, until: i64) {
        self.0.snooze_until.store(until, Relaxed);
        self.0.tick_restriction();
        self.0.repaint();
    }

    pub fn end_pause(&self) {
        self.pause_for(0);
    }

    /// When the "pause for a while" ends, while one is on.
    pub fn snoozed_until(&self) -> Option<i64> {
        Some(self.0.snooze_until.load(Relaxed)).filter(|t| *t > util::now_unix())
    }

    /// Download these from the front (so they can be played while arriving), or as usual.
    pub fn set_in_order(&self, ids: &[u64], on: bool) {
        for id in ids {
            let Some(item) = self.0.find(*id) else { continue };
            {
                let mut r = item.rec.lock();
                if r.in_order == on || !can_order(&r) {
                    continue;
                }
                r.in_order = on;
            }
            item.touch();
            // The parts are laid out when a download starts: a running one starts again.
            let task = item.task.lock();
            if let Some(t) = task.as_ref() {
                item.restart.store(true, Relaxed);
                t.cancel();
            }
        }
        self.0.mark_dirty();
        self.0.repaint();
    }

    /// Checks a new link (name, size, resume support) into `slot`, then, with Settings → Find
    /// checksums on, looks for its published checksum into `lookup`.
    pub fn probe(&self, url: String, headers: Headers, slot: Arc<Mutex<ProbeState>>, lookup: Arc<Mutex<ChecksumLookup>>) {
        *slot.lock() = ProbeState::Loading(url.clone());
        let find = self.0.settings.read().find_checksums;
        *lookup.lock() = if find { ChecksumLookup::Looking(url.clone()) } else { ChecksumLookup::Idle };
        let inner = self.0.clone();
        self.0.rt.spawn(async move {
            let probed = async {
                let target = crate::share_links::resolve(&inner.client, &url, &headers).await?;
                probe_adaptive(&inner.client, &target, &headers).await
            };
            let res = tokio::time::timeout(Duration::from_secs(20), probed)
                .await
                .map_err(|_| anyhow!("timed out"))
                .and_then(|r| r)
                .map(|(info, _)| info)
                .map_err(|e| short_error(&e));
            let (header_sum, server_name) = match &res {
                Ok(info) => (info.checksum.clone(), info.file_name.clone()),
                Err(_) => (None, None),
            };
            {
                let mut s = slot.lock();
                if matches!(&*s, ProbeState::Loading(u) if *u == url) {
                    *s = ProbeState::Done(url.clone(), res);
                }
            }
            inner.repaint();
            if !find {
                return;
            }
            let found = match header_sum {
                Some(h) => Some((h, ChecksumSource::Server)),
                None => {
                    let names: Vec<String> = server_name.into_iter().collect();
                    tokio::time::timeout(Duration::from_secs(25), checksum::lookup(&inner.client, &url, &names, GITHUB_API))
                        .await
                        .ok()
                        .flatten()
                }
            };
            {
                let mut l = lookup.lock();
                if matches!(&*l, ChecksumLookup::Looking(u) if *u == url) {
                    *l = ChecksumLookup::Done(url, found);
                }
            }
            inner.repaint();
        });
    }

    /// Waits for the browser to send a new link for this download (None: stops waiting). The
    /// next single link from the extension with the same file name goes to it instead of
    /// becoming a new download.
    pub fn await_link(&self, id: Option<u64>) {
        let waiting = id.and_then(|id| {
            let item = self.0.find(id)?;
            let r = item.rec.lock();
            let mut names = vec![r.file_name.to_lowercase()];
            names.extend(util::filename_from_url(&r.url).map(|n| util::sanitize_filename(&n).to_lowercase()));
            Some((id, names, Instant::now()))
        });
        *self.0.awaiting_link.lock() = waiting;
    }

    /// Points a stopped or failed download at a new link (an expired one, typically) and
    /// continues it, if the new link serves the same file: same size, with range support.
    /// Otherwise `slot` says why, and `replace_link` can start it over from the new link.
    /// `sent`: headers that came with the link from the browser, used in place of the old ones.
    pub fn refresh_link(&self, id: u64, url: String, sent: Option<Headers>, slot: Arc<Mutex<LinkCheck>>) {
        *slot.lock() = LinkCheck::Checking;
        let engine = self.clone();
        self.0.rt.spawn(async move {
            let inner = engine.0.clone();
            let Some(item) = inner.find(id) else {
                *slot.lock() = LinkCheck::Failed("download not found".into());
                return;
            };
            let (headers, old_size) = {
                let r = item.rec.lock();
                (sent.unwrap_or_else(|| r.headers.clone()), r.total_size)
            };
            let probed = async {
                let target = crate::share_links::resolve(&inner.client, &url, &headers).await?;
                probe_adaptive(&inner.client, &target, &headers).await
            };
            let probe = tokio::time::timeout(Duration::from_secs(20), probed)
                .await
                .map_err(|_| anyhow!("timed out"))
                .and_then(|r| r);
            let outcome = match probe {
                Err(e) => LinkCheck::Failed(short_error(&e)),
                Ok((info, _)) if old_size.is_some() && info.size != old_size => {
                    LinkCheck::Different { new_size: info.size, old_size }
                }
                Ok((info, _)) if !info.resumable => LinkCheck::NotResumable,
                Ok((_, working)) => {
                    if item.is_running() {
                        LinkCheck::Failed("the download is running".into())
                    } else {
                        {
                            let mut r = item.rec.lock();
                            r.url = url;
                            r.headers = working;
                            if matches!(r.status, Status::Failed(_)) {
                                r.status = Status::Stopped;
                            }
                        }
                        item.touch();
                        inner.mark_dirty();
                        engine.start(id);
                        LinkCheck::Resumed
                    }
                }
            };
            *slot.lock() = outcome;
            inner.repaint();
        });
    }

    /// Starts a download over from a new link (when the old file can't be continued).
    pub fn replace_link(&self, id: u64, url: String) {
        let Some(item) = self.0.find(id) else { return };
        if item.is_running() {
            return;
        }
        item.rec.lock().url = url;
        self.restart(id);
    }

    pub fn shutdown(&self) {
        for item in self.0.items.read().iter() {
            if let Some(t) = item.task.lock().as_ref() {
                t.cancel();
            }
        }
        // Running items are persisted as Stopped; recorded progress is always <= bytes on disk.
        self.0.save();
    }
}

impl Inner {
    /// The overall limit: the user's, tightened to 1 MB/s while "Slow down" is in effect.
    fn apply_global_rate(&self) {
        let user = {
            let s = self.settings.read();
            let kbps = timed_kbps(&s);
            self.timed_rate.store(kbps, Relaxed);
            let manual = global_rate(&s);
            let timed = kbps.saturating_mul(1024);
            match (manual, timed) {
                (0, t) => t,
                (m, 0) => m,
                (m, t) => m.min(t),
            }
        };
        let slow = self.restriction.lock().action == PowerAction::SlowDown;
        let rate = match (slow, user) {
            (false, r) => r,
            (true, 0) => SLOW_RATE,
            (true, r) => r.min(SLOW_RATE),
        };
        self.global.set_rate(pace::tighter(rate, self.polite_cap.load(Relaxed)));
    }

    /// Metered connection / battery / full screen: works out what applies now and acts on a
    /// change.
    fn tick_restriction(self: &Arc<Self>) {
        let s = self.settings.read().clone();
        let when = |set: PowerAction, is: fn() -> bool| if set != PowerAction::Continue && is() { set } else { PowerAction::Continue };
        let mut now = Restriction { action: when(s.on_metered, crate::win32::is_metered), why: Reason::Metered };
        // The strongest wins; between equals, the earlier one is named.
        for (action, why) in [
            (when(s.on_battery, crate::win32::on_battery), Reason::Battery),
            (when(s.on_fullscreen, crate::win32::is_fullscreen), Reason::FullScreen),
        ] {
            if action > now.action {
                now = Restriction { action, why };
            }
        }
        if now.action == PowerAction::Continue {
            now.why = Reason::default();
        }
        if self.check_data_limit(&s) && s.month_limit_pause {
            now = Restriction { action: PowerAction::Pause, why: Reason::DataLimit };
        }
        let until = self.snooze_until.load(Relaxed);
        if until > util::now_unix() {
            now = Restriction { action: PowerAction::Pause, why: Reason::Snooze };
        } else if until != 0 {
            self.snooze_until.store(0, Relaxed);
        }
        let before = std::mem::replace(&mut *self.restriction.lock(), now);
        if before == now {
            return;
        }
        self.apply_global_rate();
        if now.action == PowerAction::Pause && (before.action != PowerAction::Pause || before.why != now.why) {
            // Settings → Network can limit this to big downloads: smaller ones (of a known size)
            // go on, since they cost little data or power. A pause the user asked for, or the
            // data limit, takes everything.
            let all = matches!(now.why, Reason::Snooze | Reason::DataLimit);
            let min_bytes = if all { 0 } else { u64::from(s.policy_min_mb) * 1024 * 1024 };
            let running: Vec<Arc<Item>> = self
                .items
                .read()
                .iter()
                .filter(|i| i.is_running())
                .filter(|i| {
                    let total = i.rec.lock().total_size.unwrap_or(0);
                    min_bytes == 0 || total == 0 || total >= min_bytes
                })
                .cloned()
                .collect();
            for item in running {
                item.policy_paused.store(true, Relaxed);
                self.pause(item.id);
            }
        }
        if before.action == PowerAction::Pause && now.action != PowerAction::Pause {
            let waiting: Vec<u64> = self.items.read().iter().filter(|i| i.policy_paused.swap(false, Relaxed)).map(|i| i.id).collect();
            for id in waiting {
                self.start(id);
            }
        }
        self.push_event(Event::Restriction(now));
    }

    fn month_bytes(&self) -> u64 {
        let month = chrono::Local::now().format("%Y-%m").to_string();
        self.usage.lock().iter().filter(|(d, _)| d.starts_with(&month)).map(|(_, b)| *b).sum()
    }

    /// Says so once when the month passes 80 and 100 percent of the data limit. True once the
    /// limit is used up.
    fn check_data_limit(&self, s: &Settings) -> bool {
        let limit = u64::from(s.month_limit_gb) << 30;
        if limit == 0 {
            return false;
        }
        let used = self.month_bytes();
        let percent: u8 = if used >= limit {
            100
        } else if used >= limit / 5 * 4 {
            80
        } else {
            return false;
        };
        // The limit is part of the mark: a raised or lowered limit is a new one to warn about.
        let mark = format!("{}:{}:{percent}", chrono::Local::now().format("%Y-%m"), s.month_limit_gb);
        let told = std::mem::replace(&mut *self.month_warned.lock(), mark.clone());
        if told != mark {
            self.mark_dirty();
            // At 100% with pausing on, the pause itself says it.
            if percent < 100 || !s.month_limit_pause {
                self.push_event(Event::DataLimit { percent });
            }
        }
        percent == 100
    }

    /// Checks off the tick loop whether finished files are still there: a network drive can
    /// take seconds to answer. One check at a time.
    fn tick_files(self: &Arc<Self>) {
        if self.checking_files.swap(true, Relaxed) {
            return;
        }
        let inner = self.clone();
        self.rt.spawn_blocking(move || {
            inner.check_files_now();
            inner.checking_files.store(false, Relaxed);
        });
    }

    fn check_files_now(&self) {
        let items: Vec<Arc<Item>> = self.items.read().clone();
        let finished: Vec<Option<std::path::PathBuf>> = items
            .iter()
            .map(|item| {
                let r = item.rec.lock();
                (r.status == Status::Completed).then(|| r.path())
            })
            .collect();
        let gone_list = files_gone(&finished);
        let mut changed = false;
        for ((item, finished), gone) in items.iter().zip(finished).zip(gone_list) {
            // It may have been moved or restarted while we looked.
            let r = item.rec.lock();
            if finished.is_some_and(|p| p != r.path()) {
                continue;
            }
            drop(r);
            if item.missing.swap(gone, Relaxed) != gone {
                item.touch();
                changed = true;
            }
        }
        if changed {
            self.repaint();
        }
    }

    /// Whether a download other than `except` uses this file.
    fn path_in_list(&self, path: &std::path::Path, except: u64) -> bool {
        let wanted = path.to_string_lossy().to_lowercase();
        self.items.read().iter().any(|i| i.id != except && i.rec.lock().path().to_string_lossy().to_lowercase() == wanted)
    }

    fn move_file_now(&self, id: u64, name: &str, dir: &std::path::Path) -> Result<(), FileError> {
        let item = self.find(id).ok_or(FileError::Missing)?;
        let (old, ready) = {
            let r = item.rec.lock();
            (r.path(), r.status == Status::Completed && !r.checksum_checking)
        };
        if !ready || item.is_running() {
            return Err(FileError::Busy);
        }
        if name.trim().is_empty() || util::sanitize_filename(name) != name {
            return Err(FileError::BadName);
        }
        if !dir.is_absolute() {
            return Err(FileError::BadFolder);
        }
        let new = dir.join(name);
        if new == old {
            return Ok(());
        }
        if self.path_in_list(&new, id) {
            return Err(FileError::InList);
        }
        if !old.is_file() {
            item.missing.store(true, Relaxed);
            item.touch();
            return Err(FileError::Missing);
        }
        std::fs::create_dir_all(dir).map_err(|e| FileError::Other(e.to_string()))?;
        let mark = util::read_mark(&old);
        util::move_no_replace(&old, &new).map_err(|e| match e.kind() {
            std::io::ErrorKind::AlreadyExists => FileError::Exists,
            _ => FileError::Other(e.to_string()),
        })?;
        // A copy to another drive keeps the Mark of the Web by itself; make sure.
        if let Some(mark) = mark {
            if util::read_mark(&new).is_none() {
                util::write_mark(&new, &mark);
            }
        }
        {
            let mut r = item.rec.lock();
            r.save_dir = dir.to_path_buf();
            r.file_name = name.to_string();
        }
        item.missing.store(false, Relaxed);
        item.touch();
        self.mark_dirty();
        Ok(())
    }

    /// Keeps one limiter per queue, at the queue's rate. Running downloads hold on to theirs,
    /// so a change applies to them straight away.
    fn sync_queue_limits(&self) {
        let queues = self.queues.read();
        let mut limits = self.queue_limits.write();
        limits.retain(|id, _| queues.iter().any(|q| q.id == *id));
        let paces = self.queue_paces.lock();
        for q in queues.iter() {
            let rate = pace::tighter(q.speed_limit_kbps.saturating_mul(1024), paces.get(&q.id).map_or(0, |p| p.rate));
            limits.entry(q.id).or_insert_with(|| Arc::new(Limiter::new(rate))).set_rate(rate);
        }
    }

    /// The limiter of the queue a download belongs to.
    fn queue_limiter(&self, item: &Item) -> Option<Arc<Limiter>> {
        let qid = item.rec.lock().queue_id?;
        self.queue_limits.read().get(&qid).cloned()
    }

    /// Starts downloads whose automatic retry is due (checked every 2 s).
    fn tick_retry(self: &Arc<Self>) {
        if self.restriction.lock().action == PowerAction::Pause {
            return;
        }
        let now = util::now_unix();
        let due: Vec<u64> = self
            .items
            .read()
            .iter()
            .filter(|i| i.retry_at().is_some_and(|t| t <= now) && !i.is_running())
            .map(|i| i.id)
            .collect();
        for id in due {
            if let Some(item) = self.find(id) {
                item.retry_at.store(0, Relaxed);
                if matches!(item.rec.lock().status, Status::Failed(_)) {
                    self.start(id);
                }
            }
        }
    }

    /// Starts downloads whose own time has come (checked every 2 s). One whose time passed
    /// while the app was closed or the PC asleep starts at the next check.
    fn tick_start_at(self: &Arc<Self>) {
        if self.restriction.lock().action == PowerAction::Pause {
            return;
        }
        let now = util::now_unix();
        let due: Vec<u64> = self
            .items
            .read()
            .iter()
            .filter(|i| i.rec.lock().start_at.is_some_and(|t| t <= now))
            .map(|i| i.id)
            .collect();
        for id in due {
            self.start(id);
        }
    }

    /// Pauses running downloads whose drive is almost full (checked every 2 s).
    fn tick_disk(&self) {
        let running: Vec<Arc<Item>> = self.items.read().iter().filter(|i| i.is_running()).cloned().collect();
        let mut low: Option<u64> = None;
        for item in running {
            let dir = item.rec.lock().save_dir.clone();
            if let Some(free) = crate::win32::disk_free(&dir) {
                if free < DISK_RESERVE {
                    self.pause(item.id);
                    low = Some(low.map_or(free, |l| l.min(free)));
                }
            }
        }
        if let Some(free) = low {
            self.push_event(Event::DiskFull { free });
        }
    }

    /// Downloads that failed because the network went away: once their server answers
    /// again, they continue (checked every 5 s, one check at a time).
    fn tick_reconnect(self: &Arc<Self>) {
        if !self.settings.read().auto_resume || self.net_probe.load(Relaxed) {
            return;
        }
        let failed: Vec<(u64, String, String)> = self
            .items
            .read()
            .iter()
            .filter(|i| i.net_failed.load(Relaxed) && !i.is_running())
            .filter_map(|i| {
                let r = i.rec.lock();
                matches!(r.status, Status::Failed(_)).then(|| (i.id, r.url.clone(), r.file_name.clone()))
            })
            .collect();
        // Each server answers for its own downloads: one that stays down holds back no others.
        let mut servers: std::collections::HashMap<(String, u16), Vec<(u64, String)>> = Default::default();
        for (id, url, name) in failed {
            let Ok(u) = url::Url::parse(&url) else { continue };
            let (Some(host), Some(port)) = (u.host_str().map(str::to_string), u.port_or_known_default()) else { continue };
            servers.entry((host, port)).or_default().push((id, name));
        }
        if servers.is_empty() {
            return;
        }
        self.net_probe.store(true, Relaxed);
        let inner = self.clone();
        self.rt.spawn(async move {
            let answered = futures_util::future::join_all(servers.into_iter().map(|((host, port), waiting)| async move {
                let ok = matches!(tokio::time::timeout(Duration::from_secs(4), crate::proxy::connect(&host, port)).await, Ok(Ok(_)));
                if ok { waiting } else { Vec::new() }
            }))
            .await;
            let mut names = Vec::new();
            for (id, name) in answered.into_iter().flatten() {
                if let Some(item) = inner.find(id) {
                    if item.net_failed.swap(false, Relaxed) {
                        inner.start(id);
                        names.push(name);
                    }
                }
            }
            if !names.is_empty() {
                inner.push_event(Event::NetworkResumed { names });
            }
            inner.net_probe.store(false, Relaxed);
        });
    }
}

/// Scans one file with Microsoft Defender's command-line scanner (no window, no automatic
/// removal: the user decides). Exit code 0: clean, 2: a threat was found.
/// From this many files in one folder, listing it once is cheaper than asking about each.
const LIST_FOLDER_FROM: usize = 16;

/// Which of `paths` are no longer there (`None`, a download that isn't finished, never is).
/// Only a clear "no such file" counts; a drive that can't be asked doesn't.
fn files_gone(paths: &[Option<PathBuf>]) -> Vec<bool> {
    use std::collections::{HashMap, HashSet};
    let mut folders: HashMap<&std::path::Path, usize> = HashMap::new();
    for dir in paths.iter().flatten().filter_map(|p| p.parent()) {
        *folders.entry(dir).or_default() += 1;
    }
    // Links are left out: one can be listed while what it points to is gone.
    let listed: HashMap<&std::path::Path, HashSet<String>> = folders
        .into_iter()
        .filter(|&(_, n)| n >= LIST_FOLDER_FROM)
        .filter_map(|(dir, _)| {
            let names = std::fs::read_dir(dir)
                .ok()?
                .flatten()
                .filter(|e| e.file_type().is_ok_and(|t| !t.is_symlink()))
                .map(|e| e.file_name().to_string_lossy().to_lowercase())
                .collect();
            Some((dir, names))
        })
        .collect();
    paths
        .iter()
        .map(|path| {
            let Some(path) = path else { return false };
            let there = path.parent().zip(path.file_name()).is_some_and(|(dir, name)| {
                listed.get(dir).is_some_and(|names| names.contains(&name.to_string_lossy().to_lowercase()))
            });
            // Not in a listing is only a hint: the file itself has the last word.
            !there && matches!(path.try_exists(), Ok(false))
        })
        .collect()
}

fn scan_with_defender(path: &std::path::Path) -> ScanResult {
    let program_files = std::env::var_os("ProgramFiles").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Program Files"));
    let exe = program_files.join("Windows Defender").join("MpCmdRun.exe");
    if !exe.exists() {
        return ScanResult::Unavailable;
    }
    let mut cmd = std::process::Command::new(exe);
    cmd.args(["-Scan", "-ScanType", "3", "-File"]).arg(path).arg("-DisableRemediation");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    match cmd.output().map(|o| o.status.code()) {
        Ok(Some(0)) => ScanResult::Clean,
        Ok(Some(2)) => ScanResult::Threat,
        _ => ScanResult::Unavailable,
    }
}

/// Whether a download failed because the network went away (it can continue once it's back).
fn is_network_error(e: &anyhow::Error) -> bool {
    use std::io::ErrorKind as K;
    let net = e.chain().any(|c| {
        if let Some(p) = c.downcast_ref::<video::Passing>() {
            return p.net;
        }
        if let Some(r) = c.downcast_ref::<reqwest::Error>() {
            return r.is_connect() || r.is_timeout() || r.is_request() || r.is_body();
        }
        if let Some(io) = c.downcast_ref::<std::io::Error>() {
            return matches!(
                io.kind(),
                K::ConnectionRefused | K::ConnectionReset | K::ConnectionAborted | K::TimedOut | K::NotConnected
                    | K::BrokenPipe | K::UnexpectedEof | K::HostUnreachable | K::NetworkUnreachable | K::NetworkDown
            );
        }
        false
    });
    let text = format!("{e:#}");
    net || ["connection failed", "connection lost", "connection closed early", "timed out"].iter().any(|t| text.contains(t))
}

/// Whether a download failed because of the server (5xx, 408, 429, rate limited): worth trying
/// again later, unlike a missing file (404) or a refused login (403).
fn is_server_error(e: &anyhow::Error) -> bool {
    if e.chain().any(|c| c.downcast_ref::<Throttled>().is_some() || c.downcast_ref::<video::Passing>().is_some_and(|p| !p.net)) {
        return true;
    }
    let text = format!("{e:#}");
    text.contains("rate limited")
        || text.contains("FTP server replied 4")
        || text.contains("server responded 408")
        || text.contains("server responded 429")
        || text.contains("server responded 5")
}

/// Whether the server gave a final answer (a 4xx other than 408 and 429: missing file, refused
/// login, expired link) that asking again a moment later won't change.
fn is_final_reply(e: &anyhow::Error) -> bool {
    let text = format!("{e:#}");
    text.contains("server responded 4") && !text.contains("server responded 408") && !text.contains("server responded 429")
}

/// Whether a download failed because its drive is full.
fn is_disk_full(e: &anyhow::Error) -> bool {
    e.chain().any(|c| {
        c.downcast_ref::<std::io::Error>()
            .is_some_and(|io| matches!(io.raw_os_error(), Some(112) | Some(39)) || io.kind() == std::io::ErrorKind::StorageFull)
    })
}

/// The speed timetable's limit right now, in KB/s (0: none).
fn timed_kbps(s: &Settings) -> u64 {
    s.timed_on(chrono::Local::now()).map_or(0, |t| t.kbps.max(1))
}

fn global_rate(s: &Settings) -> u64 {
    if s.speed_limit_enabled {
        s.speed_limit_kbps.max(1).saturating_mul(1024)
    } else {
        0
    }
}

fn short_error(e: &anyhow::Error) -> String {
    let mut msg = format!("{e:#}");
    if msg.len() > 180 {
        let mut cut = 180;
        while !msg.is_char_boundary(cut) {
            cut -= 1;
        }
        msg.truncate(cut);
        msg.push('…');
    }
    msg
}

impl Inner {
    /// Whether a link from the browser extension may start without the dialog: the setting is
    /// on and the link isn't in the list already (`integration::accept`).
    /// Hands a link from the extension to the download waiting for one, if the names match
    /// (`Engine::await_link`; a wait lasts ten minutes).
    pub(crate) fn capture_link(&self, url: &str, name: Option<&str>, headers: &Headers) -> bool {
        let mut waiting = self.awaiting_link.lock();
        let Some((id, names, since)) = waiting.as_ref() else { return false };
        if since.elapsed() > Duration::from_secs(600) {
            *waiting = None;
            return false;
        }
        let sent = [name.map(str::to_string), util::filename_from_url(url)];
        if !sent.into_iter().flatten().any(|n| names.contains(&util::sanitize_filename(&n).to_lowercase())) {
            return false;
        }
        let id = *id;
        *waiting = None;
        drop(waiting);
        self.push_event(Event::LinkCaptured { id, url: url.to_string(), headers: headers.clone() });
        true
    }

    /// The queues the extension offers for "Download later", as JSON.
    pub(crate) fn queues_json(&self) -> String {
        let list: Vec<serde_json::Value> = self.queues.read().iter().map(|q| serde_json::json!({"id": q.id, "name": q.display_name()})).collect();
        serde_json::Value::Array(list).to_string()
    }

    /// Whether "Download later" can add this link without asking: a queue there is, and a
    /// link not already in the list.
    pub(crate) fn may_add_later(&self, url: &str, queue: u64) -> bool {
        self.queues.read().iter().any(|q| q.id == queue) && !self.items.read().iter().any(|i| i.rec.lock().url == url)
    }

    pub(crate) fn may_start_silently(&self, url: &str) -> bool {
        self.settings.read().silent_start && !self.items.read().iter().any(|i| i.rec.lock().url == url)
    }

    /// Links with command-line options. With `--start` and the setting on, each new link to a
    /// file starts; anything else (already in the list, a web page, no answer) opens the New
    /// download dialog with the options filled in.
    pub(crate) fn deliver_cli(self: Arc<Self>, urls: Vec<String>, mut add: crate::cli::CliAdd) {
        let rt = self.rt.clone();
        rt.spawn(async move {
            // A name or a checksum belongs to one file.
            if urls.len() > 1 {
                (add.name, add.checksum) = (None, None);
            }
            let start = add.start && self.settings.read().cli_start;
            let request = |urls: Vec<String>, name: Option<String>, silent: bool| Event::AddRequest {
                urls,
                name,
                headers: Headers::new(),
                checksum: add.checksum.clone(),
                checksums: Vec::new(),
                page: None,
                silent,
                unchecked: Vec::new(),
                title: String::new(),
                cli: Some(add.clone()),
                later: None,
            };
            let mut ask = Vec::new();
            for url in urls {
                if start && !self.items.read().iter().any(|i| i.rec.lock().url == url) {
                    if let Some(info) = self.look_before_start(&url, &Headers::new()).await {
                        self.push_event(request(vec![url], add.name.clone().or(info.file_name), true));
                        continue;
                    }
                }
                ask.push(url);
            }
            if !ask.is_empty() {
                self.push_event(request(ask, add.name.clone(), false));
            }
        });
    }

    /// Whether pages with video can be saved: the video pack is on and yt-dlp is there. The
    /// extension's `/ping` reports it, and shows "Send this page's video" only then.
    pub(crate) fn video_ready(&self) -> bool {
        let s = self.settings.read();
        s.video_pack && crate::tools::locate(crate::tools::Tool::YtDlp, &s.ytdlp_path).is_some()
    }

    /// Looks at a link before it starts without the dialog (`integration::accept`): Some when it
    /// answers with a file, None for a web page (a sign-in or "click here" page), an error, or no
    /// answer within 8 seconds. Those go to the New download dialog, which says what's wrong.
    pub(crate) async fn look_before_start(&self, url: &str, headers: &Headers) -> Option<ProbeInfo> {
        let probed = async {
            let target = crate::share_links::resolve(&self.client, url, headers).await?;
            probe_adaptive(&self.client, &target, headers).await
        };
        let (info, _) = tokio::time::timeout(Duration::from_secs(8), probed).await.ok()?.ok()?;
        (!info.page).then_some(info)
    }

    /// The HTTP client the download connections use.
    #[cfg(test)]
    pub(crate) fn part_client(&self) -> &reqwest::Client {
        &self.parts
    }

    fn find(&self, id: u64) -> Option<Arc<Item>> {
        let generation = self.generation.load(Relaxed);
        {
            let mut ix = self.index.lock();
            if ix.0 != generation {
                ix.1 = self.items.read().iter().map(|i| (i.id, i.clone())).collect();
                ix.0 = generation;
            }
            if let Some(item) = ix.1.get(&id) {
                return Some(item.clone());
            }
        }
        // Added a moment ago, before `generation` moved on.
        self.items.read().iter().find(|i| i.id == id).cloned()
    }

    pub(crate) fn push_event(&self, e: Event) {
        if matches!(e, Event::AddRequest { .. }) {
            if let Some(f) = self.attention.get() {
                f();
            }
        }
        self.events.lock().push(e);
        self.repaint();
    }

    pub(crate) fn repaint(&self) {
        if let Some(c) = self.ctx.get() {
            c.request_repaint();
        }
    }

    pub(crate) fn set_integration(&self, s: IntegrationState) {
        *self.integration.lock() = s;
        self.repaint();
    }

    fn mark_dirty(&self) {
        self.dirty.store(true, Relaxed);
    }

    fn start(self: &Arc<Self>, id: u64) {
        let Some(item) = self.find(id) else { return };
        let mut task = item.task.lock();
        if task.is_some() {
            return;
        }
        {
            let mut rec = item.rec.lock();
            if rec.status == Status::Completed {
                return;
            }
            rec.status = Status::Connecting;
            rec.start_at = None;
        }
        item.user_paused.store(false, Relaxed);
        item.space_needed.store(0, Relaxed);
        let token = CancellationToken::new();
        *task = Some(token.clone());
        item.running.store(true, Relaxed);
        CHANGES.fetch_add(1, Relaxed);
        item.log(LogEntry::Started);
        drop(task);
        // The last run's speed says nothing about this one, and a "Finish by" hold has to be
        // there before the first byte.
        {
            let mut st = item.stats.lock();
            (st.speed, st.samples) = (0.0, 0);
        }
        self.tick_pace();
        self.rt.spawn(run_download(self.clone(), item, token));
        self.mark_dirty();
        self.repaint();
    }

    fn pause(&self, id: u64) {
        if let Some(item) = self.find(id) {
            item.user_paused.store(true, Relaxed);
            if let Some(t) = item.task.lock().as_ref() {
                t.cancel();
            }
        }
    }

    fn start_queue(self: &Arc<Self>, id: u64) {
        if let Some(q) = self.queues.write().iter_mut().find(|q| q.id == id) {
            q.active = true;
            q.ran = false;
            q.drain = false;
            q.resumed = false;
        }
        for item in self.items.read().iter() {
            if item.rec.lock().queue_id == Some(id) {
                item.user_paused.store(false, Relaxed);
            }
        }
        self.tick_queues();
        self.repaint();
    }

    fn stop_queue(&self, id: u64) {
        if let Some(q) = self.queues.write().iter_mut().find(|q| q.id == id) {
            q.active = false;
            q.drain = false;
        }
        for item in self.items.read().iter() {
            if item.rec.lock().queue_id == Some(id) {
                if let Some(t) = item.task.lock().as_ref() {
                    t.cancel();
                }
            }
        }
        self.repaint();
    }

    /// Unfinished downloads were removed from, or moved out of, `queues` by hand. One left with
    /// nothing to do didn't finish its work, so its "when done" action (sleep, shut down)
    /// stays out of it.
    fn taken_from_queues(&self, queues: impl Iterator<Item = u64>) {
        let queues: std::collections::HashSet<u64> = queues.collect();
        for id in queues {
            let waiting = self.items.read().iter().any(|i| {
                let r = i.rec.lock();
                r.queue_id == Some(id)
                    && r.status != Status::Completed
                    && (i.is_running() || i.retry_at().is_some() || r.status == Status::Stopped && !i.user_paused())
            });
            if !waiting {
                if let Some(q) = self.queues.write().iter_mut().find(|q| q.id == id) {
                    q.ran = false;
                }
            }
        }
    }

    fn tick_queues(self: &Arc<Self>) {
        if self.restriction.lock().action == PowerAction::Pause {
            return;
        }
        let active: Vec<(u64, usize, String, bool)> = self
            .queues
            .read()
            .iter()
            .filter(|q| q.active)
            .map(|q| (q.id, q.max_concurrent.max(1), q.display_name().to_string(), q.drain))
            .collect();
        if active.is_empty() {
            return;
        }
        // How many downloads each site has running, when Settings caps that.
        let per_site = self.settings.read().per_site_max as usize;
        let mut busy: std::collections::HashMap<String, usize> = Default::default();
        if per_site > 0 {
            for item in self.items.read().iter().filter(|i| i.is_running()) {
                *busy.entry(site_of(&item.rec.lock().url)).or_insert(0) += 1;
            }
        }
        // Only downloads in some queue: most of a long history is in none, and copying the
        // whole list for each tick cost more than the rest of it.
        let items: Vec<Arc<Item>> = self.items.read().iter().filter(|i| i.rec.lock().queue_id.is_some()).cloned().collect();
        for (qid, max, name, drain) in active {
            let mut members: Vec<&Arc<Item>> = items
                .iter()
                .filter(|i| i.rec.lock().queue_id == Some(qid))
                .collect();
            members.sort_by_key(|i| (i.rec.lock().queue_key(), i.id));
            let running = members.iter().filter(|i| i.is_running()).count();
            let candidates: Vec<u64> = members
                .iter()
                .filter(|i| {
                    !i.is_running() && !i.user_paused() && i.rec.lock().status == Status::Stopped
                })
                .map(|i| i.id)
                .collect();
            if running == 0 && candidates.is_empty() {
                // One is waiting for its automatic retry: the queue isn't done yet.
                if members.iter().any(|i| i.retry_at().is_some()) {
                    continue;
                }
                // Paused by hand part-way: the queue stops, but it hasn't finished, so nothing is
                // announced and its "when done" action doesn't run.
                if members.iter().any(|i| i.user_paused() && i.rec.lock().status == Status::Stopped) {
                    if let Some(q) = self.queues.write().iter_mut().find(|q| q.id == qid) {
                        q.active = false;
                    }
                    continue;
                }
                let mut then = 0;
                if let Some(q) = self.queues.write().iter_mut().find(|q| q.id == qid) {
                    q.active = false;
                    if q.resumed {
                        continue;
                    }
                    then = if q.ran { q.when_done } else { 0 };
                }
                self.push_event(Event::QueueFinished(name, then));
                continue;
            }
            if drain {
                // Stopped by hand once the last one is done: nothing to announce.
                if running == 0 {
                    if let Some(q) = self.queues.write().iter_mut().find(|q| q.id == qid) {
                        (q.active, q.drain) = (false, false);
                    }
                }
                continue;
            }
            let mut free = max.saturating_sub(running);
            let mut started = false;
            for id in candidates {
                if free == 0 {
                    break;
                }
                let Some(item) = self.find(id) else { continue };
                let need = item.space_needed.load(Relaxed);
                if need > 0 && crate::win32::disk_free(&item.rec.lock().save_dir).is_some_and(|f| f < need) {
                    continue;
                }
                if per_site > 0 {
                    let count = busy.entry(site_of(&item.rec.lock().url)).or_insert(0);
                    if *count >= per_site {
                        continue;
                    }
                    *count += 1;
                }
                self.start(id);
                free -= 1;
                started = true;
            }
            if started || running > 0 {
                if let Some(q) = self.queues.write().iter_mut().find(|q| q.id == qid) {
                    q.ran = true;
                }
            }
        }
    }

    /// Adds downloaded bytes to today's usage, keeping about the last 13 months.
    fn add_usage(&self, bytes: u64) {
        if bytes == 0 {
            return;
        }
        let day = chrono::Local::now().format("%Y-%m-%d").to_string();
        let mut usage = self.usage.lock();
        *usage.entry(day).or_insert(0) += bytes;
        while usage.len() > 400 {
            let oldest = usage.keys().next().cloned();
            if let Some(k) = oldest {
                usage.remove(&k);
            }
        }
    }

    fn tick_stats(&self, dt: f64) {
        let mut sum = TransferSummary { sizes_known: true, ..Default::default() };
        let mut received = 0u64;
        for item in self.items.read().iter() {
            // Finished and paused downloads have nothing to measure (their speed was zeroed on stop).
            if !item.is_running() {
                continue;
            }
            {
                let rec = item.rec.lock();
                sum.active += 1;
                sum.done += rec.downloaded();
                match rec.total_size {
                    Some(t) if t > 0 => sum.total += t,
                    _ => sum.sizes_known = false,
                }
            }
            self.progress_dirty.store(true, Relaxed);
            let total = item.counter.load(Relaxed);
            let running = true;
            let mut st = item.stats.lock();
            let delta = total.saturating_sub(st.last_total);
            st.last_total = total;
            received += delta;
            if running {
                let inst = delta as f64 / dt.max(0.05);
                st.speed = if st.samples == 0 {
                    inst
                } else {
                    st.speed * 0.55 + inst * 0.45
                };
                let s = st.speed as f32;
                st.history.push_back(s);
                while st.history.len() > HISTORY_LEN {
                    st.history.pop_front();
                }
                st.samples += 1;
                st.last_sample = Some(Instant::now());
            } else {
                st.speed = 0.0;
            }
            sum.speed += st.speed;
        }
        self.add_usage(received);
        self.received_total.fetch_add(received, Relaxed);
        if let Some(f) = self.status.get() {
            let was_active = self.status_active.swap(sum.active > 0, Relaxed);
            if sum.active > 0 || was_active {
                f(sum);
            }
        }
    }

    /// Puts downloads that left the list into History, if that is kept.
    fn remember(&self, removed: &[Arc<Item>]) {
        if !self.settings.read().keep_history {
            return;
        }
        let now = util::now_unix();
        let mut history = self.history.lock();
        for item in removed {
            let r = item.rec.lock();
            history.push(HistoryEntry {
                id: r.id,
                url: r.url.clone(),
                file_name: r.file_name.clone(),
                save_dir: r.save_dir.clone(),
                size: r.total_size,
                completed_at: r.completed_at.filter(|_| r.status == Status::Completed),
                removed_at: now,
            });
        }
        let extra = history.len().saturating_sub(HISTORY_MAX);
        history.drain(..extra);
    }

    /// Removes finished downloads older than `auto_clear_days` from the list (files are kept).
    fn tick_cleanup(&self) {
        let days = self.settings.read().auto_clear_days;
        if days == 0 {
            return;
        }
        let cutoff = util::now_unix() - days as i64 * 86_400;
        let removed: Vec<Arc<Item>> = {
            let mut items = self.items.write();
            let (old, keep) = items.drain(..).partition(|i| {
                let r = i.rec.lock();
                r.status == Status::Completed && r.completed_at.is_some_and(|t| t < cutoff)
            });
            *items = keep;
            old
        };
        if !removed.is_empty() {
            self.remember(&removed);
            crate::perf::note(&format!("auto-cleanup removed {} finished downloads", removed.len()));
            self.generation.fetch_add(1, Relaxed);
            self.mark_dirty();
        }
    }

    fn tick_schedule(self: &Arc<Self>) {
        self.tick_schedule_at(chrono::Local::now());
    }

    fn tick_schedule_at(self: &Arc<Self>, now: chrono::DateTime<chrono::Local>) {
        use chrono::{Datelike, Local, TimeZone, Timelike};
        let key = now.timestamp() / 60;
        let day = now.weekday().num_days_from_monday() as usize;
        let hm = (now.hour() as u8, now.minute() as u8);
        // The minutes slept through since the last look, newest first (a week is plenty).
        let seen = self.schedule_seen.swap(key, Relaxed);
        let missed: Vec<(usize, (u8, u8))> = if seen > 0 {
            ((seen + 1).max(key - 8 * 24 * 60)..key)
                .rev()
                .filter_map(|m| Local.timestamp_opt(m * 60, 0).single())
                .map(|t| (t.weekday().num_days_from_monday() as usize, (t.hour() as u8, t.minute() as u8)))
                .collect()
        } else {
            Vec::new()
        };
        let mut to_start = Vec::new();
        let mut to_stop = Vec::new();
        for q in self.queues.write().iter_mut() {
            let s = &q.schedule;
            if !s.enabled {
                continue;
            }
            if s.days[day] && hm == (s.start_h, s.start_m) && q.last_start_key != Some(key) {
                q.last_start_key = Some(key);
                to_start.push((q.id, q.display_name().to_string()));
            }
            // A stop time the PC slept through still stops the queue, unless a later start
            // time passed as well.
            let slept_past_stop = q.active
                && s.stop_enabled
                && missed
                    .iter()
                    .find_map(|&(d, t)| {
                        if s.days[d] && t == (s.start_h, s.start_m) {
                            Some(false)
                        } else {
                            (s.stops_on(d) && t == (s.stop_h, s.stop_m)).then_some(true)
                        }
                    })
                    .unwrap_or(false);
            let stops_now = s.stop_enabled && s.stops_on(day) && hm == (s.stop_h, s.stop_m);
            let starts_now = s.days[day] && hm == (s.start_h, s.start_m);
            if (stops_now || slept_past_stop && !starts_now) && q.last_stop_key != Some(key) {
                q.last_stop_key = Some(key);
                to_stop.push((q.id, q.display_name().to_string()));
            }
        }
        for (id, name) in to_stop {
            self.stop_queue(id);
            self.push_event(Event::SchedulerStopped(name));
        }
        for (id, name) in to_start {
            self.push_event(Event::SchedulerStarted(name));
            self.start_queue(id);
        }
    }

    fn save(&self) {
        if self.keep_state_file {
            return;
        }
        let _one_at_a_time = self.saving.lock();
        let downloads: Vec<DownloadRecord> = self.items.read().iter().map(|i| i.rec.lock().clone()).collect();
        self.sync_running();
        let persist = Persist {
            next_id: self.next_id.load(Relaxed),
            downloads,
            queues: self.queues.read().clone(),
            settings: self.settings.read().clone(),
            usage: self.usage.lock().clone(),
            logs: self
                .items
                .read()
                .iter()
                .filter(|i| i.rec.lock().status != Status::Completed)
                .filter_map(|i| {
                    let log = i.log.lock();
                    (!log.is_empty()).then(|| (i.id, log.iter().skip(log.len().saturating_sub(LOG_KEEP)).cloned().collect()))
                })
                .collect(),
            history: self.history.lock().clone(),
            month_warned: self.month_warned.lock().clone(),
        };
        if let Some(dir) = self.data_file.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(bytes) = serde_json::to_vec(&persist) {
            crate::perf::note(&format!("save: {:.2} MB", bytes.len() as f64 / 1_048_576.0));
            if state_file::write(&self.data_file, &bytes, true).is_ok() {
                // The full state now holds everything the progress file had.
                let _ = std::fs::remove_file(self.data_file.with_file_name(PROGRESS_FILE));
            }
        }
    }

    /// Has the running downloads' data reach the disk. Without it a power cut could leave
    /// progress saved for bytes that were still only in memory, and zeros in their place.
    fn sync_running(&self) {
        let paths: Vec<PathBuf> = self.items.read().iter().filter(|i| i.is_running()).map(|i| i.rec.lock().path()).collect();
        for path in paths {
            // Windows only flushes a handle that may write.
            if let Ok(file) = std::fs::OpenOptions::new().write(true).open(&path) {
                let _ = file.sync_data();
            }
        }
    }

    /// Saves just how far the running downloads got (`PROGRESS_FILE`), so a crash loses little
    /// without rewriting the whole history every 15 s. Loading applies it over the state.
    fn save_progress(&self) {
        if self.keep_state_file {
            return;
        }
        let _one_at_a_time = self.saving.lock();
        let parts: std::collections::HashMap<u64, state_file::Progress> = self
            .items
            .read()
            .iter()
            .filter(|i| i.is_running())
            .filter_map(|i| {
                let r = i.rec.lock();
                (!r.segments.is_empty()).then(|| (r.id, state_file::Progress::of(&r)))
            })
            .collect();
        // After the counts were read: everything they count is on the disk before they are.
        self.sync_running();
        if let Ok(bytes) = serde_json::to_vec(&parts) {
            crate::perf::note(&format!("save progress: {} downloads, {:.1} KB", parts.len(), bytes.len() as f64 / 1024.0));
            let _ = state_file::write(&self.data_file.with_file_name(PROGRESS_FILE), &bytes, false);
        }
    }
}

/// Running downloads at a glance (tray tooltip).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TransferSummary {
    pub active: usize,
    /// Bytes per second, all running downloads together.
    pub speed: f64,
    pub done: u64,
    pub total: u64,
    /// False when any running download's size is unknown (no overall percentage then).
    pub sizes_known: bool,
}

async fn tick_loop(inner: Arc<Inner>) {
    let mut iv = tokio::time::interval(Duration::from_millis(500));
    // After the PC has slept, carry on from now instead of replaying every missed tick.
    iv.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    // The save under way, if any. The tick doesn't wait for it: a slow disk would freeze
    // the speeds and the queues.
    let mut saving: Option<tokio::task::JoinHandle<()>> = None;
    let mut last = Instant::now();
    let mut n: u64 = 0;
    let mut progress_due = false;
    loop {
        iv.tick().await;
        let now = Instant::now();
        crate::perf::time("engine.tick_stats", || inner.tick_stats(now.duration_since(last).as_secs_f64()));
        last = now;
        crate::perf::time("engine.tick_queues", || inner.tick_queues());
        // No sleep in the middle of a download (Settings: Keep the PC awake).
        let running = inner.items.read().iter().any(|i| i.is_running());
        crate::win32::keep_awake(running && inner.settings.read().keep_awake);
        n += 1;
        // Automatic cleanup of old finished downloads: shortly after start, then every minute.
        if n % 120 == 6 {
            inner.tick_cleanup();
        }
        if n % 120 == 12 {
            let inner = inner.clone();
            tokio::task::spawn_blocking(move || inner.tick_backup());
        }
        if n % 20 == 1 {
            inner.tick_pace();
        }
        if n % 2 == 0 {
            inner.tick_polite();
        }
        if n % 4 == 0 {
            inner.tick_disk();
        }
        if n % 4 == 2 {
            inner.tick_retry();
            inner.tick_start_at();
        }
        if n % 10 == 5 {
            inner.tick_reconnect();
            inner.tick_restriction();
        }
        // Finished files still there? Shortly after start, then every 5 s while the window is
        // the one in use (the app also asks when it gets focus).
        if n == 3 || (n % 10 == 7 && crate::win32::is_foreground()) {
            inner.tick_files();
        }
        if n % 4 == 0 {
            inner.tick_schedule();
            // The timed speed limit starting or ending.
            if timed_kbps(&inner.settings.read()) != inner.timed_rate.load(Relaxed) {
                inner.apply_global_rate();
                inner.repaint();
            }
            // Structural changes are saved within 2 s; bare progress every 15 s, so a crash
            // loses little without rewriting the whole history twice a second.
            progress_due |= n % 30 == 0;
            // While one save is running the flags are left as they are, for the next tick.
            if saving.as_ref().is_none_or(|s| s.is_finished()) {
                let structural = inner.dirty.swap(false, Relaxed);
                let progress = std::mem::take(&mut progress_due) && inner.progress_dirty.load(Relaxed);
                if structural {
                    inner.progress_dirty.store(false, Relaxed);
                    let i = inner.clone();
                    saving = Some(tokio::task::spawn_blocking(move || crate::perf::time("engine.save", || i.save())));
                } else if progress {
                    // Only the running downloads' parts, in a small file of their own: the whole
                    // history isn't rewritten for it.
                    inner.progress_dirty.store(false, Relaxed);
                    let i = inner.clone();
                    saving = Some(tokio::task::spawn_blocking(move || crate::perf::time("engine.save_progress", || i.save_progress())));
                }
            }
        }
    }
}

// Networking

/// Probes with the browser's headers. Some servers reject a browser user-agent or referer
/// coming from a non-browser client, so on failure it retries with only the cookie and
/// returns the header set that worked.
pub async fn probe_adaptive(client: &reqwest::Client, url: &str, headers: &Headers) -> Result<(ProbeInfo, Headers)> {
    match probe(client, url, headers).await {
        Ok(info) => Ok((info, headers.clone())),
        Err(e) => {
            let reduced: Headers = headers
                .iter()
                .filter(|(k, _)| k.eq_ignore_ascii_case("cookie"))
                .cloned()
                .collect();
            if reduced.len() == headers.len() {
                return Err(e);
            }
            match probe(client, url, &reduced).await {
                Ok(info) => Ok((info, reduced)),
                Err(_) => Err(e),
            }
        }
    }
}

pub async fn probe(client: &reqwest::Client, url: &str, headers: &Headers) -> Result<ProbeInfo> {
    if crate::ftp::is_ftp(url) {
        let u = crate::ftp::parse(url)?;
        let (size, resumable) = crate::ftp::probe(&u).await?;
        return Ok(ProbeInfo { size, resumable, file_name: util::filename_from_url(url).map(|n| util::sanitize_filename(&n)), checksum: None, validator: None, page: false, playlist: false });
    }
    let mut resp = with_headers(client.get(url), headers, url)
        .header(RANGE, "bytes=0-0")
        .send()
        .await
        .context("connection failed")?;
    // An empty file has no first byte to give: ask again for the whole of it.
    if resp.status() == StatusCode::RANGE_NOT_SATISFIABLE {
        resp = with_headers(client.get(url), headers, url).send().await.context("connection failed")?;
    }
    let status = resp.status();
    if status == StatusCode::TOO_MANY_REQUESTS || status == StatusCode::SERVICE_UNAVAILABLE {
        return Err(Throttled(status, retry_after(resp.headers())).into());
    }
    if !status.is_success() {
        bail!("server responded {status}");
    }
    let headers = resp.headers();
    let cd_name = headers
        .get(CONTENT_DISPOSITION)
        .map(|v| util::header_text(v.as_bytes()))
        .and_then(|v| util::parse_content_disposition(&v));
    let url_name = util::filename_from_url(resp.url().as_str());
    let (size, resumable) = if status == StatusCode::PARTIAL_CONTENT {
        let total = headers
            .get(CONTENT_RANGE)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.rsplit('/').next())
            .and_then(|t| t.trim().parse::<u64>().ok());
        (total, total.is_some())
    } else {
        (resp.content_length(), false)
    };
    let info = ProbeInfo {
        size,
        resumable,
        file_name: cd_name.or(url_name).map(|n| util::sanitize_filename(&n)),
        checksum: checksum::from_headers(headers),
        validator: validator_of(headers),
        page: crate::share_links::is_web_page(headers),
        playlist: is_playlist_type(headers) || streams::looks_like_stream(resp.url().as_str()),
    };
    // Read the one byte asked for, which leaves the connection free for the next request.
    if status == StatusCode::PARTIAL_CONTENT && resp.content_length() == Some(1) {
        let _ = resp.bytes().await;
    }
    Ok(info)
}

/// Whether the server's file changed since these parts were fetched. Without a matching tag
/// (load balancers can differ), a few downloaded pieces are compared, so a false alarm keeps progress.
async fn server_file_changed(client: &reqwest::Client, rec: &DownloadRecord, info: &ProbeInfo) -> bool {
    if let (Some(old), Some(new)) = (rec.total_size, info.size) {
        if old != new {
            return true;
        }
    }
    if rec.validator.is_some() && rec.validator == info.validator {
        return false;
    }
    const PIECE: u64 = 16 * 1024;
    // Up to three pieces: the start of the file, and the end of the two longest downloaded runs.
    let mut runs: Vec<(u64, u64)> = rec.segments.iter().filter(|s| s.downloaded > 0).map(|s| (s.start, s.pos())).collect();
    runs.sort_by_key(|(a, b)| std::cmp::Reverse(b - a));
    let mut pieces: Vec<(u64, u64)> = Vec::new();
    if let Some(first) = rec.segments.iter().find(|s| s.start == 0 && s.downloaded > 0) {
        pieces.push((0, first.pos().min(PIECE)));
    }
    for (a, b) in runs.into_iter().take(2) {
        pieces.push((b.saturating_sub(PIECE).max(a), b));
    }
    pieces.retain(|(a, b)| b > a);
    pieces.dedup();
    let Ok(file) = std::fs::File::open(rec.path()) else { return false };
    for (a, b) in pieces {
        let mut local = vec![0u8; (b - a) as usize];
        if read_at(&file, &mut local, a).is_err() {
            return false;
        }
        let req = with_headers(client.get(&rec.url), &rec.headers, &rec.url).header(RANGE, format!("bytes={a}-{}", b - 1));
        let Ok(resp) = req.send().await else { return false };
        if resp.status() != StatusCode::PARTIAL_CONTENT {
            return false;
        }
        let Ok(remote) = resp.bytes().await else { return false };
        if remote.as_ref() != local.as_slice() {
            return true;
        }
    }
    false
}

/// Reads exactly `buf.len()` bytes at `offset`.
fn read_at(file: &std::fs::File, buf: &mut [u8], offset: u64) -> std::io::Result<()> {
    use std::io::{Read, Seek, SeekFrom};
    let mut f = file;
    f.seek(SeekFrom::Start(offset))?;
    f.read_exact(buf)
}

/// Running downloads' parts between full saves, next to the state file.
const PROGRESS_FILE: &str = "progress.json";

/// GitHub's API, for release assets' published checksums.
const GITHUB_API: &str = "https://api.github.com";

/// A checksum found for a download after it was added. If the download has already finished,
/// it is checked right away.
fn set_found_checksum(inner: &Arc<Inner>, item: &Arc<Item>, hash: String, source: ChecksumSource) {
    {
        let mut r = item.rec.lock();
        if r.checksum.is_some() || !r.checksum_lookup {
            return;
        }
        r.checksum = Some(hash.clone());
        r.checksum_source = Some(source.clone());
        r.checksum_lookup = false;
    }
    item.log(LogEntry::ChecksumFound { hash, source });
    inner.mark_dirty();
    inner.repaint();
    verify_checksum(inner, item);
}

/// Asks Windows about a finished program's signature, off the async threads.
fn read_signature(inner: &Arc<Inner>, item: &Arc<Item>) {
    let path = {
        let r = item.rec.lock();
        if r.status != Status::Completed || r.signature.is_some() || !crate::win32::can_be_signed(&r.path()) {
            return;
        }
        r.path()
    };
    let (inner, item) = (inner.clone(), item.clone());
    std::thread::spawn(move || {
        let Some(found) = crate::win32::file_signature(&path) else { return };
        item.rec.lock().signature = Some(found);
        item.touch();
        inner.mark_dirty();
        inner.repaint();
    });
}

/// Hashes a finished download that has an expected checksum (off the async threads) and
/// reports the result. Does nothing if it isn't finished, has no checksum, or was checked.
fn verify_checksum(inner: &Arc<Inner>, item: &Arc<Item>) {
    let (expected, path, name, source) = {
        let mut r = item.rec.lock();
        if r.status != Status::Completed || r.checksum_ok.is_some() || r.checksum_checking {
            return;
        }
        let Some(expected) = r.checksum.clone() else { return };
        r.checksum_checking = true;
        (expected, r.path(), r.file_name.clone(), r.checksum_source.clone())
    };
    item.touch();
    inner.repaint();
    let (inner, item) = (inner.clone(), item.clone());
    std::thread::spawn(move || {
        let ok = util::file_checksum_matches(&path, &expected).ok();
        {
            let mut r = item.rec.lock();
            r.checksum_checking = false;
            r.checksum_ok = ok;
        }
        // A file that can't be read (locked, drive gone) is not a wrong file.
        let Some(ok) = ok else {
            item.touch();
            inner.push_event(Event::Hashed(None));
            return;
        };
        item.log(LogEntry::ChecksumChecked(ok));
        inner.mark_dirty();
        let id = item.id;
        inner.push_event(Event::ChecksumChecked { id, name, ok, algo: checksum::algo_name(&expected), source });
    });
}

/// Waits for the checksum check to finish, then unpacks the archive next to it (and, with
/// Settings → Delete the archive, removes it once that worked).
fn extract_after_check(inner: &Arc<Inner>, item: &Arc<Item>, name: String, path: &std::path::Path) {
    let deadline = Instant::now() + Duration::from_secs(600);
    while item.rec.lock().checksum_checking && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(200));
    }
    // Wrong, or not verified at all: an archive with a checksum is unpacked only once it matched.
    let unverified = {
        let r = item.rec.lock();
        r.checksum.is_some() && r.checksum_ok != Some(true)
    };
    if unverified {
        item.log(LogEntry::ExtractSkipped);
        return;
    }
    match extract_archive(path) {
        Ok((folder, files)) => {
            item.log(LogEntry::Extracted { files, folder: folder.display().to_string() });
            item.rec.lock().unpacked_to = Some(folder.display().to_string());
            inner.mark_dirty();
            // Nothing came out of it (every entry was refused): the archive is all there is.
            // A set of RAR volumes is kept whole: deleting only the first would break it, and
            // nothing says Windows read the others.
            if files > 0 && !is_rar_volume(path) && inner.settings.read().delete_after_extract &&util::delete_file(path, inner.settings.read().delete_permanently).is_ok() {
                // Known now, so the row doesn't wait for the next file check to say "Unpacked".
                item.missing.store(true, Relaxed);
                item.log(LogEntry::ArchiveDeleted);
            }
            inner.push_event(Event::Extracted { id: item.id, name, folder, files });
        }
        Err(e) => {
            let error = short_error(&e);
            item.log(LogEntry::ExtractFailed(error.clone()));
            inner.push_event(Event::ExtractFailed { name, error });
        }
    }
}

/// Whether a .rar is one part of a set: "x.part1.rar", or "x.rar" with "x.r00" beside it.
fn is_rar_volume(path: &std::path::Path) -> bool {
    if !path.extension().is_some_and(|e| e.eq_ignore_ascii_case("rar")) {
        return false;
    }
    let part = path
        .file_stem()
        .and_then(|s| std::path::Path::new(s).extension())
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
        .is_some_and(|e| e.strip_prefix("part").is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())));
    part || path.with_extension("r00").is_file()
}

/// Archives Downtrail can unpack, by file name.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum ArchiveKind {
    Zip,
    Tar,
    TarGz,
    SevenZ,
    /// Unpacked by the tar.exe that ships with Windows (libarchive), which reads RAR.
    Rar,
}

impl ArchiveKind {
    /// The kind, and the name without its archive extension ("data.tar.gz" → "data").
    /// Of a multi-part RAR ("data.part2.rar"), only the first part counts: it pulls in the rest.
    pub(crate) fn of(name: &str) -> Option<(Self, String)> {
        let lower = name.to_lowercase();
        let (kind, mut stem) = [
            (".tar.gz", Self::TarGz),
            (".tgz", Self::TarGz),
            (".tar", Self::Tar),
            (".zip", Self::Zip),
            (".7z", Self::SevenZ),
            (".rar", Self::Rar),
        ]
        .into_iter()
        .find(|(ext, _)| lower.ends_with(ext) && lower.len() > ext.len() && name.is_char_boundary(name.len() - ext.len()))
        .map(|(ext, k)| (k, name[..name.len() - ext.len()].to_string()))?;
        if kind == Self::Rar {
            let lower_stem = stem.to_lowercase();
            if let Some(at) = lower_stem.rfind(".part") {
                let n = &lower_stem[at + 5..];
                if !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()) {
                    if n.trim_start_matches('0') != "1" {
                        return None;
                    }
                    if at > 0 && stem.is_char_boundary(at) {
                        stem.truncate(at);
                    }
                }
            }
        }
        Some((kind, stem))
    }
}

/// Unpacks a RAR into `folder` with the tar.exe that comes with Windows 11 (libarchive reads
/// RAR 4 and 5). It refuses "../" and absolute paths and links that leave the folder by itself;
/// anything that still is a link afterwards is removed. Returns how many files it wrote.
/// What a .tar.gz unpacks to: a gzip file ends with that size, counted up to 4 GB, so a
/// bigger one is only known to be at least the packed size.
fn gzip_unpacked_size(path: &std::path::Path) -> u64 {
    use std::io::{Read, Seek};
    let read = || -> std::io::Result<u64> {
        let mut file = std::fs::File::open(path)?;
        file.seek(std::io::SeekFrom::End(-4))?;
        let mut tail = [0u8; 4];
        file.read_exact(&mut tail)?;
        Ok(u64::from(u32::from_le_bytes(tail)))
    };
    read().unwrap_or(0).max(std::fs::metadata(path).map(|m| m.len()).unwrap_or(0))
}

fn system_tar() -> Option<PathBuf> {
    std::env::var_os("SystemRoot").map(|r| PathBuf::from(r).join("System32").join("tar.exe")).filter(|p| p.exists())
}

/// What a RAR unpacks to, from tar.exe's listing; the packed size when it can't say.
fn rar_unpacked_size(path: &std::path::Path) -> u64 {
    let packed = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    let Some(tar) = system_tar() else { return packed };
    let mut cmd = std::process::Command::new(tar);
    cmd.arg("-tvf").arg(path).stdin(std::process::Stdio::null()).stderr(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let listed = cmd.output().map(|o| listed_size(&String::from_utf8_lossy(&o.stdout))).unwrap_or(0);
    listed.max(packed)
}

/// The sizes in `tar -tv` lines added up: "-rw-rw-r-- 0 0 0 1234 Jan 01 2026 name".
fn listed_size(listing: &str) -> u64 {
    listing.lines().filter_map(|l| l.split_whitespace().nth(4)?.parse::<u64>().ok()).fold(0, u64::saturating_add)
}

fn extract_rar(path: &std::path::Path, folder: &std::path::Path, mark: Option<&[u8]>) -> Result<usize> {
    let Some(tar) = system_tar() else { bail!("this Windows has no tar.exe, which is what unpacks RAR files") };
    let mut cmd = std::process::Command::new(tar);
    cmd.arg("-x").arg("-f").arg(path).arg("-C").arg(folder).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let mut child = cmd.spawn().context("cannot start tar.exe")?;
    // Read the error text on the side so a chatty tar never blocks on a full pipe.
    let err_pipe = child.stderr.take();
    let err_reader = std::thread::spawn(move || {
        let mut s = String::new();
        if let Some(mut p) = err_pipe {
            let _ = std::io::Read::read_to_string(&mut p, &mut s);
        }
        s
    });
    let deadline = Instant::now() + Duration::from_secs(3600);
    let status = loop {
        if let Some(st) = child.try_wait().context("tar.exe stopped unexpectedly")? {
            break st;
        }
        if Instant::now() > deadline {
            let _ = child.kill();
            let _ = child.wait();
            bail!("unpacking took too long and was stopped");
        }
        std::thread::sleep(Duration::from_millis(100));
    };
    let stderr = err_reader.join().unwrap_or_default();
    // Entries that would leave the folder are refused by tar.exe with a message and a nonzero
    // exit; as with zip, that skips them and the rest still counts.
    if !status.success() && !only_refusals(&stderr) {
        let low = stderr.to_lowercase();
        if low.contains("password") || low.contains("encrypt") {
            bail!("the RAR file is password-protected");
        }
        if low.contains("unrecognized") || low.contains("unsupported archive") || low.contains("unknown format") {
            bail!("this Windows can't unpack RAR files (Windows 11 24H2 or later can)");
        }
        if low.contains("truncated") || low.contains("missing volume") || low.contains("next volume") {
            bail!("the RAR file is incomplete or is only one part of a set");
        }
        let first = stderr.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("tar.exe failed");
        bail!("cannot unpack the RAR file: {}", first.trim_start_matches("tar.exe: ").trim_start_matches("tar: "));
    }
    fn finish(dir: &std::path::Path, mark: Option<&[u8]>) -> usize {
        let mut files = 0;
        let Ok(rd) = std::fs::read_dir(dir) else { return 0 };
        for e in rd.flatten() {
            let p = e.path();
            let Ok(meta) = std::fs::symlink_metadata(&p) else { continue };
            if meta.file_type().is_symlink() {
                let _ = std::fs::remove_file(&p).or_else(|_| std::fs::remove_dir(&p));
            } else if meta.is_dir() {
                files += finish(&p, mark);
            } else {
                if let Some(mark) = mark {
                    util::write_mark(&p, mark);
                }
                files += 1;
            }
        }
        files
    }
    Ok(finish(folder, mark))
}

/// Whether all tar.exe complained about is entries it refused to write outside the folder. A
/// failure it says nothing about (it was stopped, or crashed) is not that.
fn only_refusals(stderr: &str) -> bool {
    let refusal = |l: &str| l.contains("Path contains '..'") || l.contains("Absolute path") || l.contains("Refusing");
    let mut lines = stderr.lines().map(str::trim).filter(|l| !l.is_empty());
    lines.clone().any(refusal) && lines.all(|l| refusal(l) || l.contains("Error exit delayed"))
}

/// Where an archive entry goes inside `folder`; None for anything that would land outside it
/// ("../", absolute paths, drive letters).
fn inside(folder: &std::path::Path, entry: &str) -> Option<PathBuf> {
    use std::path::Component;
    let mut out = folder.to_path_buf();
    let mut any = false;
    for c in std::path::Path::new(&entry.replace('\\', "/")).components() {
        match c {
            Component::Normal(part) => {
                // A colon would write into a hidden NTFS stream of an empty file, and Windows
                // refuses the other marks: they become "_".
                let part = part.to_string_lossy();
                if part.contains(['<', '>', ':', '"', '|', '?', '*']) || part.chars().any(char::is_control) || util::is_device_name(&part) {
                    out.push(util::sanitize_filename(&part));
                } else {
                    out.push(&*part);
                }
                any = true;
            }
            Component::CurDir => {}
            _ => return None,
        }
    }
    any.then_some(out)
}

/// What went wrong with a 7z, naming a password when that is what's missing.
fn sevenz_error(what: &str, e: sevenz_rust2::Error) -> anyhow::Error {
    match e {
        sevenz_rust2::Error::PasswordRequired | sevenz_rust2::Error::MaybeBadPassword(_) => anyhow!("the 7z file is password-protected"),
        e => anyhow!("{what}: {e}"),
    }
}

/// Writes one archive entry's bytes to `out`, making its folders, with the archive's Mark of
/// the Web if it had one.
fn write_entry(out: &std::path::Path, data: &mut dyn std::io::Read, mark: Option<&[u8]>) -> Result<()> {
    let mut out = out.to_path_buf();
    if let Some(dir) = out.parent() {
        std::fs::create_dir_all(dir)?;
        // Two entries that end up with one name are both kept.
        if out.is_file() {
            let name = out.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            out = dir.join(util::unique_name(dir, &name, |_| false));
        }
    }
    let out = out.as_path();
    let mut w = std::fs::File::create(out).with_context(|| format!("cannot create {}", out.display()))?;
    std::io::copy(data, &mut w).with_context(|| format!("cannot unpack {}", out.display()))?;
    if let Some(mark) = mark {
        util::write_mark(out, mark);
    }
    Ok(())
}

/// Unpacks a .zip, .tar, .tar.gz/.tgz or .7z into a new folder beside it, named after it
/// ("photos.zip" → "photos", or "photos (2)" if that exists). Entries that would land outside
/// the folder are skipped, and so are links (tar). The archive's Mark of the Web carries over
/// to the files, as when Windows unpacks it. Returns the folder and how many files it wrote.
/// On failure the half-made folder goes.
pub(crate) fn extract_archive(path: &std::path::Path) -> Result<(PathBuf, usize)> {
    const MAX_ENTRIES: usize = 200_000;
    let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let (kind, stem) = ArchiveKind::of(&name).ok_or_else(|| anyhow!("not an archive Downtrail can unpack"))?;
    let parent = path.parent().map(PathBuf::from).unwrap_or_default();
    let stem = util::sanitize_filename(&stem);
    let open = || std::fs::File::open(path).with_context(|| format!("cannot open {}", path.display()));
    // Room for it, with the same reserve downloads keep, by the unpacked size.
    let need: u64 = match kind {
        ArchiveKind::Zip => {
            let mut a = ::zip::ZipArchive::new(std::io::BufReader::new(open()?)).context("not a readable zip file")?;
            if a.len() > MAX_ENTRIES {
                bail!("the archive holds too many files ({})", a.len());
            }
            let mut size = 0;
            for i in 0..a.len() {
                let Ok(entry) = a.by_index_raw(i) else { continue };
                // Said up front: trying would only call the first entry damaged.
                if entry.encrypted() {
                    bail!("the zip file is password-protected");
                }
                size += entry.size();
            }
            size
        }
        ArchiveKind::SevenZ => {
            let r = sevenz_rust2::ArchiveReader::new(open()?, sevenz_rust2::Password::empty()).map_err(|e| sevenz_error("not a readable 7z file", e))?;
            if r.archive().files.len() > MAX_ENTRIES {
                bail!("the archive holds too many files ({})", r.archive().files.len());
            }
            r.archive().files.iter().map(|f| f.size()).sum()
        }
        ArchiveKind::Tar => std::fs::metadata(path).map(|m| m.len()).unwrap_or(0),
        ArchiveKind::TarGz => gzip_unpacked_size(path),
        ArchiveKind::Rar => rar_unpacked_size(path),
    };
    if let Some(free) = crate::win32::disk_free(&parent) {
        if need.saturating_add(DISK_RESERVE) > free {
            bail!("not enough disk space to unpack ({} needed)", util::format_size(need));
        }
    }
    let folder = (1..1000)
        .map(|n| if n == 1 { parent.join(&stem) } else { parent.join(format!("{stem} ({n})")) })
        .find(|p| !p.exists())
        .ok_or_else(|| anyhow!("no free folder name for {stem}"))?;
    std::fs::create_dir_all(&folder).with_context(|| format!("cannot create {}", folder.display()))?;
    let mark = util::read_mark(path);
    let mark = mark.as_deref();
    let result = (|| -> Result<usize> {
        let mut files = 0;
        match kind {
            ArchiveKind::Zip => {
                let mut a = ::zip::ZipArchive::new(std::io::BufReader::new(open()?)).context("not a readable zip file")?;
                for i in 0..a.len() {
                    let mut entry = a.by_index(i).context("damaged zip entry")?;
                    let Some(out) = entry.enclosed_name().and_then(|rel| inside(&folder, &rel.to_string_lossy())) else { continue };
                    if entry.is_dir() {
                        std::fs::create_dir_all(&out)?;
                    } else {
                        write_entry(&out, &mut entry, mark)?;
                        files += 1;
                    }
                }
            }
            ArchiveKind::Tar | ArchiveKind::TarGz => {
                let file = std::io::BufReader::new(open()?);
                let reader: Box<dyn std::io::Read> =
                    if kind == ArchiveKind::TarGz { Box::new(flate2::read::GzDecoder::new(file)) } else { Box::new(file) };
                let mut a = tar::Archive::new(reader);
                for (n, entry) in a.entries().context("not a readable tar file")?.enumerate() {
                    if n >= MAX_ENTRIES {
                        bail!("the archive holds too many files");
                    }
                    let mut entry = entry.context("damaged tar entry")?;
                    let rel = entry.path().context("damaged tar entry")?.to_string_lossy().to_string();
                    let Some(out) = inside(&folder, &rel) else { continue };
                    match entry.header().entry_type() {
                        tar::EntryType::Directory => std::fs::create_dir_all(&out)?,
                        tar::EntryType::Regular | tar::EntryType::Continuous => {
                            write_entry(&out, &mut entry, mark)?;
                            files += 1;
                        }
                        // Links and devices are left out: they could point outside the folder.
                        _ => {}
                    }
                }
            }
            ArchiveKind::Rar => files = extract_rar(path, &folder, mark)?,
            ArchiveKind::SevenZ => {
                let mut r = sevenz_rust2::ArchiveReader::new(open()?, sevenz_rust2::Password::empty()).map_err(|e| anyhow!("not a readable 7z file: {e}"))?;
                let mut failure: Option<anyhow::Error> = None;
                r.for_each_entries(|entry, data| {
                    let Some(out) = inside(&folder, entry.name()) else {
                        std::io::copy(data, &mut std::io::sink())?;
                        return Ok(true);
                    };
                    if entry.is_directory() {
                        std::fs::create_dir_all(&out)?;
                    } else if let Err(e) = write_entry(&out, data, mark) {
                        failure = Some(e);
                        return Ok(false);
                    } else {
                        files += 1;
                    }
                    Ok(true)
                })
                .map_err(|e| sevenz_error("cannot unpack the 7z file", e))?;
                if let Some(e) = failure {
                    return Err(e);
                }
            }
        }
        Ok(files)
    })();
    match result {
        Ok(files) => Ok((folder, files)),
        Err(e) => {
            let _ = std::fs::remove_dir_all(&folder);
            Err(e)
        }
    }
}

/// The site a download comes from, for the per-site limit.
fn site_of(url: &str) -> String {
    url::Url::parse(url).ok().and_then(|u| u.host_str().map(str::to_ascii_lowercase)).unwrap_or_default()
}

/// Whether a download's parts can be fetched from the front: a plain file Downtrail splits
/// itself, not finished.
pub fn can_order(r: &DownloadRecord) -> bool {
    r.status != Status::Completed
        && r.zip.is_none()
        && r.stream.is_none()
        && r.video.is_none()
        && !streams::looks_like_stream(&r.url)
        && (r.resumable || r.segments.is_empty())
}

fn order_part(size: u64) -> u64 {
    (size / ORDER_PARTS).clamp(ORDER_PART, ORDER_PART_MAX)
}

/// Cuts what is left of every part into pieces of `part` bytes, in file order. What has
/// already arrived stays where it is.
fn cut_in_order(segments: &mut Vec<Segment>, part: u64) {
    let mut out = Vec::with_capacity(segments.len());
    for s in segments.drain(..) {
        if s.is_done() || s.is_open() || s.remaining() <= part {
            out.push(s);
            continue;
        }
        let mut at = s.pos() + part;
        out.push(Segment { start: s.start, end: at, downloaded: s.downloaded });
        while at < s.end {
            let end = (at + part).min(s.end);
            out.push(Segment { start: at, end, downloaded: 0 });
            at = end;
        }
    }
    out.sort_by_key(|s| s.start);
    *segments = out;
}

fn build_segments(size: Option<u64>, resumable: bool, conns: u64) -> Vec<Segment> {
    match size {
        Some(sz) if resumable && sz > 0 => {
            let n = conns.min((sz / MIN_PART).max(1)).max(1);
            let part = sz / n;
            (0..n)
                .map(|i| Segment {
                    start: i * part,
                    end: if i == n - 1 { sz } else { (i + 1) * part },
                    downloaded: 0,
                })
                .collect()
        }
        Some(sz) => vec![Segment { start: 0, end: sz, downloaded: 0 }],
        None => vec![Segment { start: 0, end: OPEN_END, downloaded: 0 }],
    }
}

/// Splits the segment with the most bytes left in half, giving the back half to a new connection.
fn split_largest(item: &Item, min: u64) -> Option<usize> {
    let mut r = item.rec.lock();
    if !r.resumable || r.total_size.is_none() {
        return None;
    }
    let (idx, rem) = r
        .segments
        .iter()
        .enumerate()
        .filter(|(_, s)| !s.is_done() && !s.is_open())
        .map(|(i, s)| (i, s.remaining()))
        .max_by_key(|x| x.1)?;
    if rem < min {
        return None;
    }
    let seg = &mut r.segments[idx];
    let mid = seg.pos() + rem / 2;
    let old_end = seg.end;
    seg.end = mid;
    r.segments.push(Segment { start: mid, end: old_end, downloaded: 0 });
    Some(r.segments.len() - 1)
}

async fn run_download(inner: Arc<Inner>, item: Arc<Item>, token: CancellationToken) {
    let started = Instant::now();
    let result = download(&inner, &item, &token).await;
    item.rec.lock().add_active(started.elapsed());
    // The file changed while its parts were coming: start over, as on a resume. Twice at
    // most, so a server that never settles can't loop.
    let changed = result.as_ref().is_err_and(|e| e.is::<FileChanged>()) && !token.is_cancelled();
    if changed && item.file_changes.fetch_add(1, Relaxed) < 2 {
        item.log(LogEntry::ServerFileChanged);
        item.rec.lock().segments.clear();
        item.restart.store(true, Relaxed);
    }
    let starting_over = changed && item.restart.load(Relaxed);
    if result.is_ok() {
        item.file_changes.store(0, Relaxed);
    }
    let (name, path, url, referrer) = {
        let rec = item.rec.lock();
        let referrer = rec.headers.iter().find(|(k, _)| k.eq_ignore_ascii_case("referer")).map(|(_, v)| v.clone());
        (rec.file_name.clone(), rec.path(), rec.url.clone(), referrer)
    };
    // The finished file's own changes, before the record is locked: the window reads the
    // record, and a slow disk or a virus scanner can hold up opening a file.
    if result.is_ok() {
        tokio::task::block_in_place(|| {
            // Fully written now: back to an ordinary file.
            if let Ok(f) = std::fs::OpenOptions::new().write(true).open(&path) {
                util::set_sparse(&f, false);
            }
            util::write_mark(&path, &util::web_mark(&url, referrer.as_deref()));
        });
    }
    let event = {
        let mut rec = item.rec.lock();
        match result {
            Ok(()) => {
                rec.status = Status::Completed;
                rec.completed_at = Some(util::now_unix());
                // Session cookies are only needed while downloading; don't keep them on disk.
                rec.headers.retain(|(k, _)| !k.eq_ignore_ascii_case("cookie"));
                // The part map only matters for resuming; finished downloads keep just their size.
                rec.segments.clear();
                Some(Event::Completed { id: item.id, name, path })
            }
            Err(_) if token.is_cancelled() || starting_over => {
                rec.status = Status::Stopped;
                None
            }
            Err(e) if is_disk_full(&e) => {
                // Not a failure: it can continue once there's space. Paused, with a warning.
                rec.status = Status::Stopped;
                let free = crate::win32::disk_free(&rec.save_dir).unwrap_or(0);
                // A queue leaves it alone until there is room, instead of starting it again at once.
                let left = rec.total_size.map_or(0, |t| t.saturating_sub(if rec.resumable { rec.downloaded() } else { 0 }));
                item.space_needed.store((left + DISK_RESERVE).max(free + 64 * 1024 * 1024), Relaxed);
                Some(Event::DiskFull { free })
            }
            Err(e) => {
                let msg = short_error(&e);
                rec.status = Status::Failed(msg.clone());
                rec.failed_at = Some(util::now_unix());
                let net = is_network_error(&e);
                item.net_failed.store(net, Relaxed);
                // Server trouble (or a lost network with auto-resume off): try again later.
                let (retry, max, resume) = {
                    let s = inner.settings.read();
                    (s.retry_failed, s.retry_max, s.auto_resume)
                };
                let retry_minutes = (retry && (is_server_error(&e) || (net && !resume)))
                    .then(|| item.retries.fetch_add(1, Relaxed) + 1)
                    .filter(|attempt| *attempt <= max)
                    .map(|attempt| {
                        let minutes = RETRY_MINUTES[(attempt as usize - 1).min(RETRY_MINUTES.len() - 1)];
                        item.retry_from.store(util::now_unix(), Relaxed);
                        item.retry_at.store(util::now_unix() + minutes as i64 * 60, Relaxed);
                        (attempt, minutes)
                    });
                if let Some((attempt, minutes)) = retry_minutes {
                    item.log(LogEntry::Failed(msg.clone()));
                    item.log(LogEntry::RetryLater { attempt, max, minutes });
                }
                Some(Event::Failed { id: item.id, name, error: msg, retry_minutes: retry_minutes.map(|r| r.1) })
            }
        }
    };
    {
        let mut task = item.task.lock();
        *task = None;
        item.running.store(false, Relaxed);
        CHANGES.fetch_add(1, Relaxed);
    }
    match &event {
        Some(Event::Completed { .. }) => {
            item.clear_retry();
            item.log(LogEntry::Finished);
        }
        Some(Event::DiskFull { .. }) => item.log(LogEntry::DiskFull),
        // Already logged with its retry.
        Some(Event::Failed { retry_minutes: Some(_), .. }) => {}
        Some(Event::Failed { .. }) if item.net_failed.load(Relaxed) => item.log(LogEntry::NetworkLost),
        Some(Event::Failed { error, .. }) => item.log(LogEntry::Failed(error.clone())),
        _ if starting_over => {}
        _ => item.log(LogEntry::Paused),
    }
    // Count what arrived since the last stats tick (the usage line would miss it otherwise).
    let rest = {
        let mut st = item.stats.lock();
        st.speed = 0.0;
        let total = item.counter.load(Relaxed);
        let rest = total.saturating_sub(st.last_total);
        st.last_total = total;
        rest
    };
    inner.add_usage(rest);
    inner.mark_dirty();
    // Virus scan (optional): Microsoft Defender checks the finished file.
    if let Some(Event::Completed { name, path, .. }) = &event {
        if inner.settings.read().scan_downloads {
            let (events, log, name, path) = (inner.clone(), item.clone(), name.clone(), path.clone());
            item.post_job(&inner, JOB_SCAN, move || {
                let result = scan_with_defender(&path);
                log.log(LogEntry::Scanned(result));
                events.push_event(Event::Scanned { name, result });
            });
        }
    }
    // An expected checksum: hash the file off the async threads and report the result.
    if matches!(&event, Some(Event::Completed { .. })) {
        verify_checksum(&inner, &item);
        read_signature(&inner, &item);
    }
    // Unpack a finished archive (optional), once its checksum (if any) has been checked.
    if let Some(Event::Completed { name, path, .. }) = &event {
        if inner.settings.read().auto_extract && ArchiveKind::of(name).is_some() {
            let (events, unpack, name, path) = (inner.clone(), item.clone(), name.clone(), path.clone());
            item.post_job(&inner, JOB_UNPACK, move || extract_after_check(&events, &unpack, name, &path));
        }
    }
    match event {
        Some(e) => inner.push_event(e),
        None => inner.repaint(),
    }
    inner.tick_queues();
    if item.restart.swap(false, Relaxed) {
        inner.start(item.id);
    }
}

/// Before a download writes for the first time: a file that took its name after it was added
/// (saved by a browser while this one waited for its turn, say) is left alone, and the download
/// takes a free name. A file that was already there when it was added is one the user chose to
/// replace.
fn keep_newer_file(inner: &Inner, item: &Item) {
    let (path, dir, name, added_at) = {
        let r = item.rec.lock();
        // Videos pick their own name when they finish. Anything that has run before may own
        // the file: restarted, or the server's file changed.
        if r.video.is_some() || r.active_ms > 0 || r.active_secs > 0 || !r.segments.is_empty() {
            return;
        }
        (r.path(), r.save_dir.clone(), r.file_name.clone(), r.added_at)
    };
    let Ok(meta) = std::fs::metadata(&path) else { return };
    let secs = |t: std::io::Result<std::time::SystemTime>| {
        t.ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs() as i64)
    };
    // Created as well as modified: a copied file keeps its old modification time.
    if secs(meta.created()).max(secs(meta.modified())) <= added_at + 1 {
        return;
    }
    let taken: std::collections::HashSet<String> = inner
        .items
        .read()
        .iter()
        .filter(|i| i.id != item.id)
        .filter_map(|i| {
            let r = i.rec.lock();
            (r.save_dir == dir).then(|| r.file_name.to_lowercase())
        })
        .collect();
    item.rec.lock().file_name = util::unique_name(&dir, &name, |c| taken.contains(&c.to_lowercase()));
    item.touch();
    inner.mark_dirty();
}

async fn download(inner: &Arc<Inner>, item: &Arc<Item>, token: &CancellationToken) -> Result<()> {
    keep_newer_file(inner, item);
    item.source_fails.lock().clear();
    let (url, path, has_segments, resumable, conns, headers) = {
        let r = item.rec.lock();
        (
            r.url.clone(),
            r.path(),
            !r.segments.is_empty(),
            r.resumable,
            r.connections.max(1) as usize,
            r.headers.clone(),
        )
    };

    // A file out of a .zip on a server: only its own bytes, unpacked as they come.
    let zip = item.rec.lock().zip.clone();
    if let Some(job) = zip {
        return remote_zip::run(inner, item, job, token).await;
    }

    // A video from a site: yt-dlp from the video pack does the fetching.
    if item.rec.lock().video.is_some() {
        return video::run(inner, item, token).await;
    }

    // A stream (HLS or DASH): fetched piece by piece. A playlist link counts too, when it was
    // added without going through the New download dialog's quality picker.
    if item.rec.lock().stream.is_some() || streams::looks_like_stream(&url) {
        item.rec.lock().stream.get_or_insert_with(|| StreamJob { source: url.clone(), ..Default::default() });
        return streams::run(inner, item, token).await;
    }

    // A share link (Google Drive, Dropbox, SharePoint): the file behind it, worked out again at
    // every start because Drive's confirmation expires. The record keeps the link as given.
    let url = if crate::ftp::is_ftp(&url) {
        url
    } else {
        tokio::select! {
            r = crate::share_links::resolve(&inner.client, &url, &headers) => r?,
            _ = token.cancelled() => bail!("cancelled"),
        }
    };
    *item.fetch_url.lock() = Some(url.clone());

    let mut has_segments = has_segments;
    // Resuming: the server must still have the same file, or the parts would mix two versions.
    if has_segments && resumable && path.exists() && !crate::ftp::is_ftp(&url) {
        // Asked over the parts' own client, so that the first part can use the same connection.
        let probed = tokio::select! {
            r = probe(&inner.parts, &url, &headers) => r,
            _ = token.cancelled() => bail!("cancelled"),
        };
        if let Ok(info) = probed {
            let mut rec = item.rec.lock().clone();
            rec.url = url.clone();
            let changed = tokio::select! {
                c = server_file_changed(&inner.parts, &rec, &info) => c,
                _ = token.cancelled() => bail!("cancelled"),
            };
            if changed {
                item.log(LogEntry::ServerFileChanged);
                item.rec.lock().segments.clear();
                has_segments = false;
            } else if info.validator.is_some() {
                item.rec.lock().validator = info.validator;
            }
        }
    }

    let max_retries = inner.settings.read().max_retries;
    if !has_segments || !resumable || !path.exists() {
        let mut attempt = 0u32;
        let (info, working_headers) = loop {
            let res = tokio::select! {
                r = probe_adaptive(&inner.parts, &url, &headers) => r,
                _ = token.cancelled() => bail!("cancelled"),
            };
            match res {
                Ok(found) => break found,
                Err(e) => {
                    attempt += 1;
                    if attempt > max_retries || is_final_reply(&e) {
                        return Err(e);
                    }
                    let asked = e.downcast_ref::<Throttled>().and_then(|t| t.1).unwrap_or_default();
                    let delay = Duration::from_millis(400 * (1u64 << attempt.min(5))).max(asked);
                    tokio::select! {
                        _ = tokio::time::sleep(delay) => {}
                        _ = token.cancelled() => bail!("cancelled"),
                    }
                }
            }
        };
        // Off the async threads: on a network drive these can take seconds.
        tokio::task::block_in_place(|| -> Result<()> {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)
                    .with_context(|| format!("cannot create folder {}", parent.display()))?;
            }
            let file = std::fs::File::create(&path)
                .with_context(|| format!("cannot create {}", path.display()))?;
            if let Some(size) = info.size {
                if info.resumable {
                    util::set_sparse(&file, true);
                }
                file.set_len(size).context("cannot allocate file")?;
            }
            Ok(())
        })?;
        item.same_file_tags.lock().clear();
        let mut r = item.rec.lock();
        if r.checksum_lookup && r.checksum.is_none() {
            if let Some(h) = info.checksum.clone() {
                r.checksum = Some(h.clone());
                r.checksum_source = Some(ChecksumSource::Server);
                r.checksum_lookup = false;
                item.log(LogEntry::ChecksumFound { hash: h, source: ChecksumSource::Server });
            }
        }
        r.headers = working_headers;
        r.total_size = info.size;
        r.resumable = info.resumable;
        r.validator = info.validator.clone();
        r.segments = build_segments(info.size, info.resumable, conns as u64);
        let parts = r.segments.len();
        drop(r);
        item.log(LogEntry::Info { size: info.size, resumable: info.resumable, parts });
    }

    {
        let mut r = item.rec.lock();
        if r.in_order && r.resumable {
            if let Some(size) = r.total_size {
                cut_in_order(&mut r.segments, order_part(size));
            }
        }
        r.status = Status::Downloading;
    }
    item.touch();
    inner.mark_dirty();
    inner.repaint();

    let job = token.child_token();
    let mut sched = Scheduler {
        inner: inner.clone(),
        item: item.clone(),
        job: job.clone(),
        max_retries,
        set: JoinSet::new(),
        active: std::collections::HashMap::new(),
        limit: conns,
        wanted: conns,
        throttled_at: Instant::now(),
        try_more_after: MORE_AFTER,
        watch: stall::Watch::default(),
    };
    sched.refill(Duration::ZERO);

    let mut first_error = None;
    let mut throttle_streak = 0u32;
    let mut asked_wait = Duration::ZERO;
    let mut tick = tokio::time::interval(stall::TICK);
    loop {
        let joined = tokio::select! {
            joined = sched.set.join_next() => match joined {
                Some(joined) => joined,
                None => break,
            },
            _ = tick.tick() => {
                if first_error.is_none() && !job.is_cancelled() {
                    sched.look();
                }
                continue;
            }
        };
        let (idx, res) = match joined {
            Ok(v) => v,
            Err(e) => {
                first_error.get_or_insert_with(|| anyhow!("worker crashed: {e}"));
                job.cancel();
                continue;
            }
        };
        sched.active.remove(&idx);
        let downloaded = item.rec.lock().segments.get(idx).map_or(0, |s| s.downloaded);
        sched.watch.end(idx, downloaded, Instant::now());
        match res {
            Ok(Exit::Done) => throttle_streak = 0,
            // Its part is picked up again below.
            Ok(Exit::Slow) => {}
            Ok(Exit::Throttled(after)) => {
                sched.throttled_at = Instant::now();
                asked_wait = after.unwrap_or_default();
                // Not even one more connection is tried before the time the server named.
                sched.try_more_after = sched.try_more_after.max(asked_wait);
                if sched.active.is_empty() {
                    // Even a single connection is refused: back off, and eventually give up.
                    throttle_streak += 1;
                    sched.limit = 1;
                    if throttle_streak > max_retries.max(3) {
                        first_error.get_or_insert_with(|| anyhow!("server keeps refusing connections (rate limited)"));
                        job.cancel();
                        continue;
                    }
                } else {
                    // Too many connections for this server: keep only the ones that work.
                    // The throttled part is picked up again when one of them frees up.
                    sched.limit = sched.active.len();
                    sched.item.log(LogEntry::Throttled { conns: sched.limit });
                }
            }
            Err(e) => {
                if first_error.is_none() && !job.is_cancelled() {
                    first_error = Some(e);
                }
                job.cancel();
                continue;
            }
        }
        if first_error.is_none() && !job.is_cancelled() {
            let delay = if sched.active.is_empty() && throttle_streak > 0 {
                Duration::from_millis(500 * (1u64 << throttle_streak.min(5))).max(asked_wait)
            } else {
                Duration::ZERO
            };
            sched.refill(delay);
        }
    }

    if token.is_cancelled() {
        bail!("cancelled");
    }
    if let Some(e) = first_error {
        return Err(e);
    }
    let mut r = item.rec.lock();
    if !r.segments.iter().all(|s| s.is_done()) {
        bail!("download incomplete");
    }
    if r.total_size.is_none() {
        r.total_size = Some(r.downloaded());
    }
    Ok(())
}

/// A server answered 429 Too Many Requests or 503 Service Unavailable.
#[derive(Debug)]
struct Throttled(StatusCode, Option<Duration>);

/// The longest a server's `Retry-After` is waited for.
const RETRY_AFTER_AT_MOST: Duration = Duration::from_secs(600);

/// How long the server asks to be left alone: seconds, or the date to come back at.
fn retry_after(headers: &reqwest::header::HeaderMap) -> Option<Duration> {
    let value = headers.get(reqwest::header::RETRY_AFTER)?.to_str().ok()?.trim();
    let secs = value.parse::<u64>().ok().or_else(|| {
        let at = chrono::DateTime::parse_from_rfc2822(value).ok()?;
        u64::try_from(at.timestamp() - util::now_unix()).ok()
    })?;
    Some(Duration::from_secs(secs).min(RETRY_AFTER_AT_MOST))
}

/// The server now hands out a different file than the parts already fetched came from.
#[derive(Debug)]
struct FileChanged;

impl std::fmt::Display for FileChanged {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "the file on the server keeps changing")
    }
}

impl std::error::Error for FileChanged {}

/// A file's version: a strong ETag, else its Last-Modified date. Weak ETags (W/"…") only
/// promise "equivalent", not the same bytes, so they don't count.
fn validator_of(headers: &reqwest::header::HeaderMap) -> Option<String> {
    let etag = headers.get(ETAG).and_then(|v| v.to_str().ok()).filter(|e| !e.starts_with("W/")).map(|e| format!("etag {e}"));
    etag.or_else(|| headers.get(LAST_MODIFIED).and_then(|v| v.to_str().ok()).map(|d| format!("date {d}")))
}

/// The first byte and the whole file's size in `Content-Range: bytes 5-9/100`.
fn content_range(headers: &reqwest::header::HeaderMap) -> Option<(u64, Option<u64>)> {
    let value = headers.get(CONTENT_RANGE)?.to_str().ok()?.trim().strip_prefix("bytes")?.trim();
    let (range, total) = value.split_once('/')?;
    Some((range.split_once('-')?.0.trim().parse().ok()?, total.trim().parse().ok()))
}

/// Checks that a part's reply is the bytes that were asked for, from the file the other parts
/// came from. A different tag alone isn't proof (load balancers can differ), so then the
/// bytes already fetched are compared.
async fn check_part(inner: &Inner, item: &Item, url: &str, headers: &reqwest::header::HeaderMap, pos: u64) -> Result<()> {
    let Some((from, total)) = content_range(headers) else { return Ok(()) };
    if from != pos {
        bail!("server sent the wrong part of the file");
    }
    let (known_size, known) = {
        let r = item.rec.lock();
        (r.total_size, r.validator.clone())
    };
    if let (Some(a), Some(b)) = (known_size, total) {
        if a != b {
            return Err(FileChanged.into());
        }
    }
    let Some(tag) = validator_of(headers) else { return Ok(()) };
    if known.is_none_or(|k| k == tag) || item.same_file_tags.lock().contains(&tag) {
        return Ok(());
    }
    let mut rec = item.rec.lock().clone();
    rec.url = url.to_string();
    if rec.segments.iter().all(|s| s.downloaded == 0) {
        // Nothing to compare yet; the next reply with this tag is looked at again.
        return Ok(());
    }
    let info = ProbeInfo { size: total, resumable: true, file_name: None, checksum: None, validator: Some(tag.clone()), page: false, playlist: false };
    if server_file_changed(&inner.parts, &rec, &info).await {
        return Err(FileChanged.into());
    }
    item.same_file_tags.lock().push(tag);
    Ok(())
}

impl std::fmt::Display for Throttled {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "server responded {} (rate limited)", self.0)
    }
}

impl std::error::Error for Throttled {}

enum Exit {
    /// The part is complete.
    Done,
    /// The server refused this connection; the part is left for another one. With how long
    /// it asked to be left alone, if it said.
    Throttled(Option<Duration>),
    /// Stopped for being far behind the others; the part is left for a fresh connection.
    Slow,
}

/// How long after being refused a connection one more is tried. Doubles at each try.
const MORE_AFTER: Duration = Duration::from_secs(if cfg!(test) { 1 } else { 30 });
const MORE_AFTER_AT_MOST: Duration = Duration::from_secs(600);

/// Hands unfinished parts to connections, up to `limit` at a time.
struct Scheduler {
    inner: Arc<Inner>,
    item: Arc<Item>,
    job: CancellationToken,
    max_retries: u32,
    set: JoinSet<(usize, Result<Exit>)>,
    /// The parts being fetched, each with the switch that stops just its connection.
    active: std::collections::HashMap<usize, CancellationToken>,
    limit: usize,
    /// The connections the download is set to use; `limit` is lower after being refused.
    wanted: usize,
    throttled_at: Instant,
    try_more_after: Duration,
    watch: stall::Watch,
}

impl Scheduler {
    fn launch(&mut self, idx: usize, delay: Duration) {
        let own = self.job.child_token();
        self.active.insert(idx, own.clone());
        let downloaded = self.item.rec.lock().segments[idx].downloaded;
        self.watch.start(idx, downloaded, Instant::now() + delay);
        let (inner, item, job, retries) = (self.inner.clone(), self.item.clone(), self.job.clone(), self.max_retries);
        self.set.spawn(async move {
            let res = match worker(inner, item, idx, own.clone(), retries, delay).await {
                Err(_) if own.is_cancelled() && !job.is_cancelled() => Ok(Exit::Slow),
                res => res,
            };
            (idx, res)
        });
    }

    /// The once-a-second look: try one more connection some time after being refused, and
    /// restart one that has fallen far behind while others have nothing to do.
    fn look(&mut self) {
        let now = Instant::now();
        if self.limit < self.wanted && now.duration_since(self.throttled_at) >= self.try_more_after {
            self.limit += 1;
            self.throttled_at = now;
            self.try_more_after = (self.try_more_after * 2).min(MORE_AFTER_AT_MOST);
            self.refill(Duration::ZERO);
        }

        // Under a speed limit every connection is meant to be slow.
        let limited = self.item.limiter.rate() > 0
            || self.inner.global.rate() > 0
            || self.inner.queue_limiter(&self.item).is_some_and(|q| q.rate() > 0);
        if limited {
            return;
        }
        let running: Vec<(usize, u64, u64)> = {
            let r = self.item.rec.lock();
            if !r.resumable {
                return;
            }
            self.active
                .iter()
                .filter(|(_, own)| !own.is_cancelled())
                .filter_map(|(&i, _)| r.segments.get(i).map(|s| (i, s.downloaded, s.remaining())))
                .collect()
        };
        if let Some(idx) = self.watch.look(&running, self.active.len() < self.limit, now) {
            if let Some(own) = self.active.get(&idx) {
                own.cancel();
                self.item.log(LogEntry::SlowRestart { part: idx + 1 });
            }
        }
    }

    /// Starts connections until the limit is reached: first for parts nobody is working on,
    /// then by splitting the largest remaining part.
    fn refill(&mut self, delay: Duration) {
        while self.active.len() < self.limit {
            let (orphan, in_order) = {
                let r = self.item.rec.lock();
                let open = |i: &usize| !r.segments[*i].is_done() && !self.active.contains_key(i);
                // In order: the last part first (many videos keep their index at the end, and a
                // player needs it), then from the front.
                let last = r.segments.len().checked_sub(1).filter(|i| r.in_order && open(i));
                (last.or_else(|| (0..r.segments.len()).find(open)), r.in_order)
            };
            let split = || {
                if in_order {
                    return None;
                }
                split_largest(&self.item, MIN_SPLIT).or_else(|| split_largest(&self.item, ENDGAME_SPLIT))
            };
            match orphan.or_else(split) {
                Some(idx) => self.launch(idx, delay),
                None => break,
            }
        }
    }
}

async fn worker(
    inner: Arc<Inner>,
    item: Arc<Item>,
    idx: usize,
    token: CancellationToken,
    max_retries: u32,
    start_delay: Duration,
) -> Result<Exit> {
    if !start_delay.is_zero() {
        tokio::select! {
            _ = tokio::time::sleep(start_delay) => {}
            _ = token.cancelled() => bail!("cancelled"),
        }
    }
    let mut attempt = 0u32;
    // With mirrors, which of them this part asks: parts start on different ones, and each try
    // moves to the next.
    let mut turn = idx;
    loop {
        if token.is_cancelled() {
            bail!("cancelled");
        }
        let before = item.rec.lock().segments[idx].downloaded;
        let mut source = String::new();
        match fetch_segment(&inner, &item, idx, &token, turn, &mut source).await {
            Ok(()) => return Ok(Exit::Done),
            Err(e) => {
                if token.is_cancelled() {
                    bail!("cancelled");
                }
                if let Some(t) = e.downcast_ref::<Throttled>() {
                    return Ok(Exit::Throttled(t.1));
                }
                if e.is::<FileChanged>() {
                    return Err(e);
                }
                let (resumable, after) = {
                    let r = item.rec.lock();
                    (r.resumable, r.segments[idx].downloaded)
                };
                if after > before {
                    attempt = 0; // made progress: the connection is flaky, not dead
                }
                turn += 1;
                if mirrors::set_aside(&item, &source, is_final_reply(&e) || e.is::<mirrors::WrongMirror>()) {
                    continue;
                }
                attempt += 1;
                if !resumable || attempt > max_retries || is_final_reply(&e) {
                    return Err(e);
                }
                if !token.is_cancelled() {
                    item.log(LogEntry::Retry { part: idx + 1, error: short_error(&e) });
                }
                let delay = Duration::from_millis(400 * (1u64 << attempt.min(5)));
                tokio::select! {
                    _ = tokio::time::sleep(delay) => {}
                    _ = token.cancelled() => bail!("cancelled"),
                }
            }
        }
    }
}

async fn fetch_segment(
    inner: &Inner,
    item: &Item,
    idx: usize,
    token: &CancellationToken,
    turn: usize,
    source: &mut String,
) -> Result<()> {
    let fetch_url = item.fetch_url.lock().clone();
    let (mut url, path, resumable, pos, end, mut headers, mirrors, size) = {
        let r = item.rec.lock();
        let s = &r.segments[idx];
        (fetch_url.unwrap_or_else(|| r.url.clone()), r.path(), r.resumable, s.pos(), s.end, r.headers.clone(), r.mirrors.clone(), r.total_size)
    };
    if end != OPEN_END && pos >= end {
        return Ok(());
    }
    let mut mirror = false;
    if resumable && !mirrors.is_empty() {
        let chosen = mirrors::pick(item, &url, &mirrors, turn);
        if chosen != url {
            headers = mirrors::headers_for(&headers, &url, &chosen);
            (url, mirror) = (chosen, true);
        }
    }
    source.clone_from(&url);
    if crate::ftp::is_ftp(&url) {
        return fetch_segment_ftp(inner, item, idx, token, &url, &path, pos).await;
    }

    let mut req = with_headers(inner.parts.get(&url), &headers, &url);
    if resumable {
        let range = if end == OPEN_END {
            format!("bytes={pos}-")
        } else {
            format!("bytes={}-{}", pos, end - 1)
        };
        req = req.header(RANGE, range);
    }
    let resp = tokio::select! {
        r = req.send() => r.context("connection failed")?,
        _ = token.cancelled() => bail!("cancelled"),
    };
    let status = resp.status();
    if status == StatusCode::TOO_MANY_REQUESTS || status == StatusCode::SERVICE_UNAVAILABLE {
        return Err(Throttled(status, retry_after(resp.headers())).into());
    }
    if !status.is_success() {
        bail!("server responded {status}");
    }
    if mirror {
        // A mirror has its own tags; what it must get right is the part and the file's size.
        if status != StatusCode::PARTIAL_CONTENT || content_range(resp.headers()) != Some((pos, size)) {
            return Err(mirrors::WrongMirror.into());
        }
    } else if resumable && pos > 0 && status != StatusCode::PARTIAL_CONTENT {
        bail!("server ignored the range request");
    } else if resumable && status == StatusCode::PARTIAL_CONTENT {
        tokio::select! {
            r = check_part(inner, item, &url, resp.headers(), pos) => r?,
            _ = token.cancelled() => bail!("cancelled"),
        }
    }

    let file = std::fs::OpenOptions::new()
        .write(true)
        .open(&path)
        .with_context(|| format!("cannot open {}", path.display()))?;
    let queue_limit = inner.queue_limiter(item);
    let mut stream = resp.bytes_stream();
    // Received bytes are collected and written in bigger pieces (every 256 KB or 150 ms):
    // far fewer disk writes and lock round-trips than one per network chunk. Whatever is
    // buffered is still written when the connection drops or the download is paused.
    let mut buf: Vec<u8> = Vec::with_capacity(WRITE_BUF);
    let mut last_flush = Instant::now();
    loop {
        let next = tokio::select! {
            c = stream.next() => c,
            _ = token.cancelled() => {
                flush_part(item, idx, &file, &mut buf)?;
                bail!("cancelled");
            }
        };
        let chunk = match next {
            Some(Ok(c)) => c,
            Some(Err(e)) => {
                flush_part(item, idx, &file, &mut buf)?;
                return Err(anyhow::Error::from(e).context("connection lost"));
            }
            None => {
                flush_part(item, idx, &file, &mut buf)?;
                break;
            }
        };
        if chunk.is_empty() {
            continue;
        }
        // In slices, so that a low limit still moves steadily and the speed reads true.
        for piece in chunk.chunks(SLICE) {
            item.limiter.acquire(piece.len(), token).await;
            if let Some(q) = &queue_limit {
                q.acquire(piece.len(), token).await;
            }
            inner.global.acquire(piece.len(), token).await;
            buf.extend_from_slice(piece);
            if (buf.len() >= WRITE_BUF || last_flush.elapsed() >= FLUSH_EVERY) && flush_part(item, idx, &file, &mut buf)? {
                // This part is complete (or another connection took over the rest of it).
                return Ok(());
            }
            if buf.is_empty() {
                last_flush = Instant::now();
            }
        }
    }

    let mut r = item.rec.lock();
    let s = &mut r.segments[idx];
    if s.is_open() {
        s.end = s.pos();
        return Ok(());
    }
    if s.pos() < s.end {
        bail!("connection closed early");
    }
    Ok(())
}

/// `fetch_segment` over FTP: one control and one data connection from `pos`.
async fn fetch_segment_ftp(inner: &Inner, item: &Item, idx: usize, token: &CancellationToken, url: &str, path: &std::path::Path, pos: u64) -> Result<()> {
    use tokio::io::AsyncReadExt;
    let u = crate::ftp::parse(url)?;
    let opened = tokio::select! {
        r = crate::ftp::open_at(&u, pos) => r,
        _ = token.cancelled() => bail!("cancelled"),
    };
    // A connection limit is handled like HTTP 429: carry on with fewer connections.
    let (mut control, mut data) = opened.map_err(|e| {
        if e.downcast_ref::<crate::ftp::TooMany>().is_some() {
            anyhow::Error::from(Throttled(StatusCode::SERVICE_UNAVAILABLE, None))
        } else {
            e
        }
    })?;
    let file = std::fs::OpenOptions::new()
        .write(true)
        .open(path)
        .with_context(|| format!("cannot open {}", path.display()))?;
    let queue_limit = inner.queue_limiter(item);
    let mut chunk = vec![0u8; 64 * 1024];
    let mut buf: Vec<u8> = Vec::with_capacity(WRITE_BUF);
    let mut last_flush = Instant::now();
    loop {
        let read = tokio::select! {
            r = tokio::time::timeout(Duration::from_secs(40), data.read(&mut chunk)) => r,
            _ = token.cancelled() => {
                flush_part(item, idx, &file, &mut buf)?;
                bail!("cancelled");
            }
        };
        let n = match read {
            Err(_) => {
                flush_part(item, idx, &file, &mut buf)?;
                bail!("timed out");
            }
            // Many FTPS servers end the data without TLS's goodbye. It counts as the end: the
            // size, or the server's word on the control connection, still has to agree.
            Ok(Err(e)) if e.kind() != std::io::ErrorKind::UnexpectedEof => {
                flush_part(item, idx, &file, &mut buf)?;
                return Err(anyhow::Error::from(e).context("connection lost"));
            }
            Ok(Err(_)) | Ok(Ok(0)) => {
                flush_part(item, idx, &file, &mut buf)?;
                break;
            }
            Ok(Ok(n)) => n,
        };
        // In slices, so that a low limit still moves steadily and the speed reads true.
        for piece in chunk[..n].chunks(SLICE) {
            item.limiter.acquire(piece.len(), token).await;
            if let Some(q) = &queue_limit {
                q.acquire(piece.len(), token).await;
            }
            inner.global.acquire(piece.len(), token).await;
            buf.extend_from_slice(piece);
            if (buf.len() >= WRITE_BUF || last_flush.elapsed() >= FLUSH_EVERY) && flush_part(item, idx, &file, &mut buf)? {
                return Ok(());
            }
            if buf.is_empty() {
                last_flush = Instant::now();
            }
        }
    }
    // With no size to compare against, a dropped connection looks like the end of the file:
    // only the server can say it sent it all.
    if item.rec.lock().segments[idx].is_open() {
        // An encrypted server may wait for our side of the goodbye before it says so.
        use tokio::io::AsyncWriteExt;
        let _ = tokio::time::timeout(Duration::from_secs(5), data.shutdown()).await;
        drop(data);
        tokio::select! {
            r = control.transfer_done() => r.context("connection closed early")?,
            _ = token.cancelled() => bail!("cancelled"),
        }
    }
    let mut r = item.rec.lock();
    let s = &mut r.segments[idx];
    if s.is_open() {
        s.end = s.pos();
        return Ok(());
    }
    if s.pos() < s.end {
        bail!("connection closed early");
    }
    Ok(())
}

/// Writes `buf` at the part's current position and clears it. Returns true when the part is
/// done, including when another connection split it and took over what's left. The write runs
/// with `block_in_place`, so the async runtime moves other tasks off this thread meanwhile.
fn flush_part(item: &Item, idx: usize, file: &std::fs::File, buf: &mut Vec<u8>) -> Result<bool> {
    if buf.is_empty() {
        return Ok(item.rec.lock().segments[idx].is_done());
    }
    let n = buf.len();
    // The part's end can shrink at any time when another connection splits it.
    let (pos, take) = {
        let r = item.rec.lock();
        let s = &r.segments[idx];
        let p = s.pos();
        (p, if s.is_open() { n } else { (s.end.saturating_sub(p) as usize).min(n) })
    };
    if take > 0 {
        tokio::task::block_in_place(|| util::write_all_at(file, &buf[..take], pos)).context("disk write failed")?;
    }
    let done = {
        let mut r = item.rec.lock();
        let s = &mut r.segments[idx];
        s.downloaded += take as u64;
        // A split between reading the end and here can shorten the part below what was just
        // written; the bytes past it are correct but belong to the new part, so cap the count.
        if !s.is_open() {
            s.downloaded = s.downloaded.min(s.end.saturating_sub(s.start));
        }
        s.is_done()
    };
    item.counter.fetch_add(take as u64, Relaxed);
    buf.clear();
    Ok(take < n || done)
}

#[cfg(test)]
#[path = "engine_tests.rs"]
mod tests;

/// Downloads the installer at `url` to a temporary folder after checking it against the
/// release's checksum file (`sums_url`, "sha256  file name" lines).
/// How the installer's file name ends, best first. `-update-` is a copy of `-setup-` that only
/// this updater downloads, so GitHub's download count for it is the number of in-app updates. A
/// release without the copy is updated from the setup file.
fn installer_endings(arm64: bool) -> [&'static str; 2] {
    if arm64 {
        ["-update-arm64.exe", "-setup-arm64.exe"]
    } else {
        ["-update-x64.exe", "-setup-x64.exe"]
    }
}

async fn fetch_installer(client: &reqwest::Client, url: &str, sums_url: &str) -> Result<std::path::PathBuf> {
    let ua = concat!("Downtrail/", env!("CARGO_PKG_VERSION"));
    let name = url.rsplit('/').next().filter(|n| !n.is_empty()).unwrap_or("Downtrail-setup.exe").to_string();
    let sums = client.get(sums_url).header("User-Agent", ua).send().await?.error_for_status()?.text().await?;
    let expected = sums
        .lines()
        .find_map(|l| {
            let (hash, file) = l.split_once(char::is_whitespace)?;
            (file.trim().trim_start_matches('*') == name).then(|| hash.trim().to_lowercase())
        })
        .ok_or_else(|| anyhow!("no checksum for {name}"))?;
    let bytes = client.get(url).header("User-Agent", ua).send().await?.error_for_status()?.bytes().await?;
    if util::sha256_hex(&bytes) != expected {
        bail!("the downloaded installer doesn't match its checksum");
    }
    let dir = std::env::temp_dir().join("Downtrail-update");
    std::fs::create_dir_all(&dir)?;
    let path = dir.join(&name);
    std::fs::write(&path, &bytes)?;
    Ok(path)
}

#[cfg(test)]
mod update_tests {
    #[test]
    fn the_update_copy_comes_before_the_setup_file() {
        assert_eq!(super::installer_endings(false), ["-update-x64.exe", "-setup-x64.exe"]);
        assert_eq!(super::installer_endings(true), ["-update-arm64.exe", "-setup-arm64.exe"]);
        // Older versions look for "-setup-x64.exe" only, which the copy must not end with.
        assert!(!"Downtrail-1.0.0-update-x64.exe".ends_with("-setup-x64.exe"));
    }

    /// Needs the network: downloads the real 0.1.7 installer from GitHub.
    #[test]
    #[ignore]
    fn fetches_and_verifies_release_installer() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        let client = reqwest::Client::new();
        let base = "https://github.com/smirsyad/downtrail/releases/download";
        let exe = format!("{base}/v0.1.7/ByteRush-0.1.7-setup-x64.exe");
        let path = rt.block_on(super::fetch_installer(&client, &exe, &format!("{base}/v0.1.7/SHA256SUMS-0.1.7.txt"))).unwrap();
        assert!(std::fs::metadata(&path).unwrap().len() > 1_000_000);
        // A checksum file without that installer is refused.
        assert!(rt.block_on(super::fetch_installer(&client, &exe, &format!("{base}/v0.1.6/SHA256SUMS-0.1.6.txt"))).is_err());
    }
}

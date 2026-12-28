//! Video sites (YouTube, Vimeo and others), through yt-dlp from the video pack (`tools.rs`).
//! Looking up a page's video or playlist for the New download dialog, and downloading a video as
//! a row of the list: progress, pause, resume, queues and speed limits work as for a file.
//! Pausing ends the program; resuming starts it again and it continues its partial files.

use super::streams::{Quality, StreamInfo};
use super::*;
use crate::tools::{self, Tool};
use std::io::BufRead;

/// What the dialog learns about a link.
#[derive(Clone, Debug, PartialEq)]
pub enum MediaState {
    Idle,
    Looking(String),
    /// An HLS or DASH playlist.
    Stream(String, StreamInfo),
    /// A page with one video (yt-dlp).
    Video(String, VideoInfo),
    /// A page with a playlist or channel (yt-dlp).
    Playlist(String, PlaylistInfo),
    /// A page on a video site while the video pack is off.
    PackOff(String),
    /// The pack is on but the page has no video (or the lookup failed): why, in plain words.
    NotFound(String, String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct VideoInfo {
    pub title: String,
    pub seconds: f64,
    pub site: String,
    pub qualities: Vec<Quality>,
    /// Address of its picture, or empty.
    pub thumbnail: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PlaylistEntry {
    pub url: String,
    pub title: String,
    pub seconds: Option<f64>,
    pub thumbnail: String,
}

/// A small picture, decoded.
pub struct Picture {
    pub size: [usize; 2],
    pub rgba: Vec<u8>,
}

/// The most that is read for one picture, and the widest it is kept.
const PICTURE_MAX_BYTES: usize = 3 * 1024 * 1024;
const PICTURE_MAX_WIDTH: u32 = 320;

/// The address of the picture yt-dlp names for a video: its own pick, or, in a playlist's list
/// (several sizes, smallest first), the first one wide enough.
fn thumbnail_of(info: &serde_json::Value) -> String {
    let web = |u: &str| if u.starts_with("https://") || u.starts_with("http://") { u.to_string() } else { String::new() };
    if let Some(u) = info.get("thumbnail").and_then(|t| t.as_str()) {
        return web(u);
    }
    let Some(list) = info.get("thumbnails").and_then(|t| t.as_array()) else { return String::new() };
    let wide = |t: &&serde_json::Value| t.get("width").and_then(|w| w.as_u64()).is_some_and(|w| w >= 160);
    let pick = list.iter().find(wide).or_else(|| list.last());
    pick.and_then(|t| t.get("url")).and_then(|u| u.as_str()).map(web).unwrap_or_default()
}

pub(crate) fn decode_picture(bytes: &[u8]) -> Option<Picture> {
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format().ok()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    reader.limits(limits);
    let mut img = reader.decode().ok()?;
    if img.width() > PICTURE_MAX_WIDTH {
        img = img.thumbnail(PICTURE_MAX_WIDTH, PICTURE_MAX_WIDTH);
    }
    let img = img.to_rgba8();
    Some(Picture { size: [img.width() as usize, img.height() as usize], rgba: img.into_raw() })
}

#[derive(Clone, Debug, PartialEq)]
pub struct PlaylistInfo {
    pub title: String,
    pub entries: Vec<PlaylistEntry>,
    pub site: String,
    /// How many videos were asked for. Getting that many back means there may be more.
    pub limit: usize,
    /// More are being fetched; the ones already found stay on show meanwhile.
    pub loading: bool,
}

impl PlaylistInfo {
    pub fn may_have_more(&self) -> bool {
        self.entries.len() >= self.limit
    }
}

/// How many playlist entries one lookup asks for, and how many "Load more" adds.
pub const PLAYLIST_STEP: usize = 200;

/// Sites the video pack knows about: a page there with the pack off gets one quiet line.
pub fn is_video_site(url: &str) -> bool {
    let host = url::Url::parse(url).ok().and_then(|u| u.host_str().map(|h| h.to_ascii_lowercase())).unwrap_or_default();
    let host = host.strip_prefix("www.").unwrap_or(&host);
    [
        "youtube.com", "youtu.be", "m.youtube.com", "music.youtube.com", "vimeo.com", "dailymotion.com", "twitch.tv", "facebook.com", "fb.watch",
        "instagram.com", "tiktok.com", "twitter.com", "x.com", "reddit.com", "soundcloud.com", "bilibili.com", "nicovideo.jp", "streamable.com",
        "bandcamp.com", "rumble.com", "odysee.com", "ted.com",
    ]
    .iter()
    .any(|s| host == *s || host.ends_with(&format!(".{s}")))
}

fn yt_command(inner: &Inner, ytdlp: &std::path::Path) -> std::process::Command {
    let s = inner.settings.read();
    let mut cmd = std::process::Command::new(ytdlp);
    cmd.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped());
    cmd.env("PYTHONIOENCODING", "utf-8").env("PYTHONUTF8", "1");
    cmd.args(["--no-colors", "--encoding", "utf-8", "--no-update", "--no-cache-dir"]);
    if let Some(js) = tools::locate(Tool::Deno, &s.js_path) {
        cmd.arg("--js-runtimes").arg(format!("deno:{}", js.path.display()));
    }
    if let Some(ff) = tools::locate(Tool::Ffmpeg, &s.ffmpeg_path) {
        if let Some(dir) = ff.path.parent() {
            cmd.arg("--ffmpeg-location").arg(dir);
        }
    }
    tools::no_window(&mut cmd);
    cmd
}

/// Runs yt-dlp to completion with a time limit, returning its output (stdout, stderr).
fn run_capture(mut cmd: std::process::Command, limit: Duration) -> Result<(String, String)> {
    let mut child = cmd.spawn().context("cannot start yt-dlp")?;
    crate::win32::end_with_us(&child);
    let tree = crate::win32::Tree::of(&child);
    let mut out = child.stdout.take().unwrap();
    let mut err = child.stderr.take().unwrap();
    let t_out = std::thread::spawn(move || {
        let mut s = Vec::new();
        let _ = std::io::Read::read_to_end(&mut out, &mut s);
        s
    });
    let t_err = std::thread::spawn(move || {
        let mut s = Vec::new();
        let _ = std::io::Read::read_to_end(&mut err, &mut s);
        s
    });
    let deadline = Instant::now() + limit;
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(50)),
            _ => {
                // Everything it started too: one holding the pipes would keep the readers waiting.
                drop(tree);
                let _ = child.kill();
                let _ = child.wait();
                let _ = t_out.join();
                let _ = t_err.join();
                bail!("looking for the video took too long");
            }
        }
    }
    drop(tree);
    let out = String::from_utf8_lossy(&t_out.join().unwrap_or_default()).into_owned();
    let err = String::from_utf8_lossy(&t_err.join().unwrap_or_default()).into_owned();
    Ok((out, err))
}

const LIVE: &str = "this is a live stream; Downtrail can't download live streams yet";
const UPCOMING: &str = "this live stream or premiere hasn't started yet";

/// A failure that is worth another try later: the network, or the server being busy.
#[derive(Debug)]
pub(crate) struct Passing {
    pub net: bool,
    words: String,
}

impl std::fmt::Display for Passing {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.words)
    }
}

impl std::error::Error for Passing {}

fn error_line(stderr: &str) -> &str {
    stderr.lines().rev().map(str::trim).find(|l| l.starts_with("ERROR:")).unwrap_or_else(|| stderr.lines().rev().map(str::trim).find(|l| !l.is_empty()).unwrap_or("yt-dlp failed"))
}

/// Whether yt-dlp's error is a passing one: `Some(true)` the network, `Some(false)` the server.
pub(crate) fn passing(stderr: &str) -> Option<bool> {
    let low = error_line(stderr).to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| low.contains(w));
    if has(&["http error 5", "http error 429", "http error 408", "too many requests"]) {
        Some(false)
    } else if has(&[
        "getaddrinfo failed", "failed to resolve", "name resolution", "timed out", "connection reset", "connection refused",
        "connection aborted", "connection broken", "remote end closed", "network is unreachable", "incompleteread",
        "errno 11001", "winerror 10051", "winerror 10054", "winerror 10060", "winerror 10061", "winerror 10065",
    ]) {
        Some(true)
    } else {
        None
    }
}

/// yt-dlp's failure as an error the retry rules understand.
fn failure(stderr: &str) -> anyhow::Error {
    let words = friendly_error(stderr);
    match passing(stderr) {
        Some(net) => anyhow::Error::new(Passing { net, words }),
        None => anyhow!("{words}"),
    }
}

/// The plain-words version of yt-dlp's last error line.
pub(crate) fn friendly_error(stderr: &str) -> String {
    let line = error_line(stderr);
    let low = line.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| low.contains(w));
    if has(&["private video"]) {
        "this video is private".into()
    } else if has(&["not a bot", "sign in to confirm you"]) {
        "the site asks you to sign in to prove you're not a robot; send the video from your browser, where you're signed in".into()
    } else if has(&["confirm your age", "age-restricted", "age restricted", "sign in", "log in", "login required", "members-only", "members only", "join this channel"]) {
        "this video needs you to sign in (age check or members only)".into()
    } else if has(&["in your country", "geo restrict", "geo-restrict", "region"]) {
        "this video isn't available in your region".into()
    } else if has(&["live event will begin", "this live event", "premieres in", "is upcoming", "will begin in"]) {
        UPCOMING.into()
    } else if has(&["is live", "live stream"]) {
        LIVE.into()
    } else if has(&["drm"]) {
        "this video is copy-protected (DRM); it can't be downloaded".into()
    } else if has(&["video unavailable", "has been removed", "no longer available", "does not exist", "been terminated", "this video is unavailable"]) {
        "this video is unavailable or was removed".into()
    } else if has(&["unsupported url", "no video formats found", "no video could be found"]) {
        "no video was found on this page".into()
    } else if let Some(net) = passing(stderr) {
        if net { "connection lost".into() } else { "the site is busy or limiting requests".into() }
    } else if has(&["unable to extract", "nsig", "signature", "http error 403", "player", "challenge", "unable to download webpage: http error 4"]) {
        "the site may have changed; check for updates in Settings → Video".into()
    } else {
        // "ERROR: [vimeo] 123: Something odd" → "Something odd".
        let mut text = line.trim_start_matches("ERROR:").trim();
        if text.starts_with('[') {
            if let Some(i) = text.find("]") {
                let rest = &text[i + 1..];
                text = match rest.find(':') {
                    Some(c) if c < 40 => rest[c + 1..].trim(),
                    _ => rest.trim(),
                };
            }
        }
        text.chars().take(200).collect()
    }
}

fn site_of(url: &str) -> String {
    url::Url::parse(url).ok().and_then(|u| u.host_str().map(|h| h.trim_start_matches("www.").to_string())).unwrap_or_default()
}

/// yt-dlp's format order for "Prefer MP4": the height asked for first, then H.264 video and
/// stereo AAC sound (what plays on any device), then MP4/M4A files.
const SORT_MP4: &str = "res,vcodec:h264,acodec:aac,channels:2,ext:mp4:m4a";

/// The sizes and heights yt-dlp lists, as choices for the dialog.
pub(crate) fn video_qualities(info: &serde_json::Value, can_join: bool) -> Vec<Quality> {
    let formats = info.get("formats").and_then(|f| f.as_array()).cloned().unwrap_or_default();
    let size = |f: &serde_json::Value| f.get("filesize").and_then(|v| v.as_u64()).or_else(|| f.get("filesize_approx").and_then(|v| v.as_f64()).map(|v| v as u64));
    let has = |f: &serde_json::Value, key: &str| f.get(key).and_then(|v| v.as_str()).is_some_and(|c| c != "none");
    let height = |f: &serde_json::Value| f.get("height").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
    let seconds = info.get("duration").and_then(|d| d.as_f64()).unwrap_or(0.0);
    let est_from_rate = |f: &serde_json::Value| f.get("tbr").and_then(|t| t.as_f64()).filter(|t| *t > 0.0 && seconds > 0.0).map(|t| (t * 1000.0 / 8.0 * seconds) as u64);
    // The download prefers H.264 video and stereo AAC sound (`SORT_MP4`), so the estimate follows
    // those when the site has them; taking the biggest of every codec (5.1 sound, AV1) would
    // overstate it by a half or more. Sizes only: a format with no size or bitrate counts for nothing.
    let starts = |f: &serde_json::Value, key: &str, with: &str| f.get(key).and_then(|v| v.as_str()).is_some_and(|c| c.starts_with(with));
    let stereo = |f: &serde_json::Value| f.get("audio_channels").and_then(|c| c.as_u64()).is_none_or(|c| c <= 2);
    // The size of the format the sort would pick from `group`: the preferred codec if any has a size, else any.
    let pick = |group: Vec<&serde_json::Value>, codec_key: &str, codec: &str| -> Option<(u64, bool)> {
        // A bitrate-based guess is only used when no format of the group states its size (the odd
        // ones with only a bitrate are often not picked at all).
        let exact: Vec<_> = group.iter().copied().filter_map(|f| Some((size(f)?, f))).collect();
        let sized: Vec<_> = if exact.is_empty() { group.into_iter().filter_map(|f| Some((est_from_rate(f)?, f))).collect() } else { exact };
        let wanted: Vec<_> = sized.iter().filter(|(_, f)| starts(f, codec_key, codec)).collect();
        let pool: Vec<&(u64, &serde_json::Value)> = if wanted.is_empty() { sized.iter().collect() } else { wanted };
        pool.into_iter().max_by_key(|(s, _)| *s).map(|(s, f)| (*s, has(f, "acodec")))
    };
    let audio_only = || -> Vec<&serde_json::Value> { formats.iter().filter(|f| has(f, "acodec") && !has(f, "vcodec") && stereo(f)).collect() };
    let best_audio = pick(audio_only(), "acodec", "mp4a").map(|(s, _)| s);
    let mut heights: Vec<u32> = formats
        .iter()
        .filter(|f| has(f, "vcodec") && height(f) > 0)
        // Without ffmpeg only formats that already hold the sound can be used.
        .filter(|f| can_join || has(f, "acodec"))
        .map(height)
        .collect();
    heights.sort_unstable_by(|a, b| b.cmp(a));
    heights.dedup();
    let mut out = Vec::new();
    for (i, h) in heights.iter().enumerate() {
        // The file the sort picks at this height: a video-only one gets the audio added; one that
        // holds both stands alone (and is the only kind without ffmpeg).
        let group = formats.iter().filter(|f| has(f, "vcodec") && height(f) == *h && (can_join || has(f, "acodec"))).collect();
        let est = pick(group, "vcodec", "avc1").map(|(s, with_sound)| if with_sound { s } else { s + best_audio.unwrap_or(0) });
        out.push(Quality { choice: if i == 0 { StreamChoice::Best } else { StreamChoice::Height(*h) }, label: format!("{h}p"), est_bytes: est, no_sound: false });
    }
    if formats.iter().any(|f| has(f, "acodec") && !has(f, "vcodec")) {
        out.push(Quality { choice: StreamChoice::AudioOnly, label: "Audio only".into(), est_bytes: best_audio, no_sound: false });
    }
    if out.is_empty() {
        // Sites that list no formats (a single file): one plain choice.
        out.push(Quality { choice: StreamChoice::Best, label: "Best".into(), est_bytes: None, no_sound: false });
    }
    out
}

impl Engine {
    /// Looks at a link for the New download dialog: an HLS or DASH playlist, or (with the video
    /// pack on) a page with a video or playlist. Ordinary file links never get here.
    /// Fetches the picture at `url` into `out`. Nothing but the address is sent; on any failure
    /// `out` simply stays empty.
    pub fn fetch_picture(&self, url: String, out: Arc<Mutex<Option<Picture>>>) {
        let inner = self.0.clone();
        self.0.rt.spawn(async move {
            let got = tokio::time::timeout(Duration::from_secs(10), async {
                let mut res = inner.client.get(&url).send().await.ok()?.error_for_status().ok()?;
                let mut bytes = Vec::new();
                while let Some(chunk) = res.chunk().await.ok()? {
                    bytes.extend_from_slice(&chunk);
                    if bytes.len() > PICTURE_MAX_BYTES {
                        return None;
                    }
                }
                tokio::task::spawn_blocking(move || decode_picture(&bytes)).await.ok()?
            })
            .await;
            if let Ok(Some(picture)) = got {
                *out.lock() = Some(picture);
                inner.repaint();
            }
        });
    }

    pub fn look_for_media(&self, url: String, headers: Headers, probe: ProbeInfo, slot: Arc<Mutex<MediaState>>) {
        let inner = self.0.clone();
        let engine = self.clone();
        let pack = inner.settings.read().video_pack;
        let ytdlp = tools::locate(Tool::YtDlp, &inner.settings.read().ytdlp_path);
        if probe.playlist {
            *slot.lock() = MediaState::Looking(url.clone());
            self.0.rt.spawn(async move {
                let found = tokio::time::timeout(Duration::from_secs(20), streams::inspect(&engine, &url, &headers)).await;
                let state = match found {
                    Ok(Ok(info)) => MediaState::Stream(url.clone(), info),
                    Ok(Err(e)) => MediaState::NotFound(url.clone(), short_error(&e)),
                    Err(_) => MediaState::NotFound(url.clone(), "timed out".into()),
                };
                set_if_current(&slot, &url, state);
                inner.repaint();
            });
            return;
        }
        if !probe.page {
            return;
        }
        if !pack {
            // Only a quiet line, and only where the pack would help.
            if is_video_site(&url) {
                *slot.lock() = MediaState::PackOff(url.clone());
                inner.repaint();
            }
            return;
        }
        let Some(ytdlp) = ytdlp else {
            *slot.lock() = MediaState::NotFound(url.clone(), "yt-dlp isn't set up yet; open Settings → Video".into());
            inner.repaint();
            return;
        };
        let ytdlp = ytdlp.path;
        *slot.lock() = MediaState::Looking(url.clone());
        let can_join = tools::locate(Tool::Ffmpeg, &inner.settings.read().ffmpeg_path).is_some();
        self.0.rt.spawn(async move {
            let res = lookup_json(&inner, ytdlp, &url, &headers, PLAYLIST_STEP).await;
            let state = lookup_state(&url, res, can_join, PLAYLIST_STEP);
            set_if_current(&slot, &url, state);
            inner.repaint();
        });
    }

    /// "Load more" for the playlist on show: asks yt-dlp for another step of videos, keeping the
    /// ones already found in view until the longer list arrives (or the lookup fails).
    pub fn load_more_playlist(&self, url: String, headers: Headers, slot: Arc<Mutex<MediaState>>) {
        let inner = self.0.clone();
        let Some(ytdlp) = tools::locate(Tool::YtDlp, &inner.settings.read().ytdlp_path) else {
            return;
        };
        let limit = match &mut *slot.lock() {
            MediaState::Playlist(u, p) if *u == url && !p.loading => {
                p.loading = true;
                p.limit + PLAYLIST_STEP
            }
            _ => return,
        };
        let can_join = tools::locate(Tool::Ffmpeg, &inner.settings.read().ffmpeg_path).is_some();
        self.0.rt.spawn(async move {
            let res = lookup_json(&inner, ytdlp.path, &url, &headers, limit).await;
            let state = lookup_state(&url, res, can_join, limit);
            let mut s = slot.lock();
            if let MediaState::Playlist(u, old) = &mut *s {
                if *u == url {
                    match state {
                        // Only a longer list replaces it; a failure leaves what was found.
                        MediaState::Playlist(_, longer) if longer.entries.len() >= old.entries.len() => *old = longer,
                        _ => {
                            old.loading = false;
                            // No more offered: either the end was reached or the lookup failed.
                            old.limit = usize::MAX;
                        }
                    }
                }
            }
            drop(s);
            inner.repaint();
        });
    }
}

/// Runs yt-dlp's playlist lookup of a page, for up to `limit` videos, and returns its output.
async fn lookup_json(inner: &Arc<Inner>, ytdlp: PathBuf, url: &str, headers: &Headers, limit: usize) -> Result<Result<(String, String)>, tokio::task::JoinError> {
    let (u2, h2, inner2) = (url.to_string(), headers.clone(), inner.clone());
    let _in_use = inner.ytdlp_lock.read().await;
    tokio::task::spawn_blocking(move || {
        let tmp = std::env::temp_dir().join("Downtrail-video");
        let _ = std::fs::create_dir_all(&tmp);
        let cookies = cookies_file(&h2, &u2, &tmp);
        let mut cmd = yt_command(&inner2, &ytdlp);
        cmd.args(["-J", "--flat-playlist", "--playlist-end"]).arg(limit.to_string()).args(["--skip-download", "--no-warnings"]);
        add_request_headers(&mut cmd, &h2);
        if let Some(c) = &cookies {
            cmd.arg("--cookies").arg(c);
        }
        crate::proxy::apply_to(&mut cmd, &u2);
        cmd.arg("--").arg(&u2);
        let out = run_capture(cmd, Duration::from_secs(40 + (limit / PLAYLIST_STEP) as u64 * 20));
        if let Some(c) = cookies {
            let _ = std::fs::remove_file(c);
        }
        out
    })
    .await
}

/// What the dialog shows for a finished lookup.
fn lookup_state(url: &str, res: Result<Result<(String, String)>, tokio::task::JoinError>, can_join: bool, limit: usize) -> MediaState {
    match res {
        Ok(Ok((out, err))) => match serde_json::from_str::<serde_json::Value>(&out) {
            Ok(json) => parse_lookup(url, &json, can_join, limit),
            Err(_) => MediaState::NotFound(url.to_string(), friendly_error(&err)),
        },
        Ok(Err(e)) => MediaState::NotFound(url.to_string(), short_error(&e)),
        Err(e) => MediaState::NotFound(url.to_string(), e.to_string()),
    }
}

const BUSY: &str = "a video is using it; try again when that finishes";

/// What the video pack is doing, for Settings → Video.
#[derive(Clone, Debug, Default)]
pub struct ToolsState {
    /// The program being fetched now, with bytes so far and its size when known.
    pub fetching: Option<(Tool, u64, Option<u64>)>,
    /// Why the last fetch failed, in plain words.
    pub error: Option<String>,
    /// Versions of the programs in use, filled in by `refresh_tool_versions`.
    pub versions: Vec<(Tool, String)>,
    /// The downloaded programs that have a newer build (checked on request).
    pub newer: Option<Vec<Tool>>,
    pub cancel: Option<CancellationToken>,
}

impl Engine {
    pub fn tools_state(&self) -> ToolsState {
        self.0.tools.lock().clone()
    }

    /// Fetches every program of the pack that isn't there yet (not the ones the user pointed to,
    /// nor the ones on the PATH). Runs in the background; `tools_state` shows progress.
    pub fn install_pack(&self) {
        let inner = self.0.clone();
        let token = {
            let mut t = inner.tools.lock();
            if t.fetching.is_some() {
                return;
            }
            let token = CancellationToken::new();
            t.error = None;
            t.cancel = Some(token.clone());
            t.fetching = Some((tools::ALL[0], 0, None));
            token
        };
        let engine = self.clone();
        self.0.rt.spawn(async move {
            let chosen = {
                let s = inner.settings.read();
                [s.ytdlp_path.clone(), s.ffmpeg_path.clone(), s.js_path.clone()]
            };
            let mut failed = None;
            for (i, tool) in tools::ALL.iter().enumerate() {
                if tools::locate(*tool, &chosen[i]).is_some() {
                    continue;
                }
                inner.tools.lock().fetching = Some((*tool, 0, None));
                inner.repaint();
                let i2 = inner.clone();
                let res = tools::install(&inner.client, *tool, &token, move |got, total| {
                    i2.tools.lock().fetching = Some((*tool, got, total));
                    i2.repaint();
                })
                .await;
                if let Err(e) = res {
                    failed = Some(if token.is_cancelled() { "stopped".to_string() } else { format!("{}: {}", tool.name(), short_error(&e)) });
                    break;
                }
            }
            {
                let mut t = inner.tools.lock();
                t.fetching = None;
                t.cancel = None;
                t.error = failed.filter(|f| f != "stopped");
            }
            inner.repaint();
            engine.refresh_tool_versions();
        });
    }

    /// Replaces the programs found to be out of date with their newest builds (sites change
    /// often and break old ones).
    pub fn update_tools(&self) {
        let inner = self.0.clone();
        let (token, wanted) = {
            let mut t = inner.tools.lock();
            let wanted = t.newer.clone().unwrap_or_default();
            if t.fetching.is_some() || wanted.is_empty() {
                return;
            }
            let token = CancellationToken::new();
            t.error = None;
            t.cancel = Some(token.clone());
            t.fetching = Some((wanted[0], 0, None));
            (token, wanted)
        };
        let engine = self.clone();
        self.0.rt.spawn(async move {
            let mut failed = None;
            match inner.ytdlp_lock.try_write() {
                // No video is running any of them while this is held.
                Ok(_alone) => {
                    for tool in wanted {
                        inner.tools.lock().fetching = Some((tool, 0, None));
                        inner.repaint();
                        let i2 = inner.clone();
                        let res = tools::install(&inner.client, tool, &token, move |got, total| {
                            i2.tools.lock().fetching = Some((tool, got, total));
                            i2.repaint();
                        })
                        .await;
                        match res {
                            Ok(()) => {
                                if let Some(left) = &mut inner.tools.lock().newer {
                                    left.retain(|t| *t != tool);
                                }
                            }
                            Err(e) => {
                                failed = Some(format!("{}: {}", tool.name(), short_error(&e)));
                                break;
                            }
                        }
                    }
                }
                Err(_) => failed = Some(BUSY.to_string()),
            }
            {
                let mut t = inner.tools.lock();
                t.fetching = None;
                t.cancel = None;
                t.error = failed.filter(|_| !token.is_cancelled());
            }
            inner.repaint();
            engine.refresh_tool_versions();
        });
    }

    /// Stops a fetch under way.
    pub fn cancel_tools(&self) {
        if let Some(c) = &self.0.tools.lock().cancel {
            c.cancel();
        }
    }

    /// Looks which of the downloaded programs in use have a newer build published.
    pub fn check_tool_updates(&self) {
        let inner = self.0.clone();
        let chosen = {
            let s = inner.settings.read();
            [s.ytdlp_path.clone(), s.ffmpeg_path.clone(), s.js_path.clone()]
        };
        self.0.rt.spawn(async move {
            let (mut newer, mut failed) = (Vec::new(), false);
            for (tool, chosen) in tools::ALL.into_iter().zip(chosen) {
                if tools::locate(tool, &chosen).is_none_or(|f| f.how != tools::Source::Downloaded) {
                    continue;
                }
                match tools::update_available(&inner.client, tool).await {
                    Ok(true) => newer.push(tool),
                    Ok(false) => {}
                    Err(_) => failed = true,
                }
            }
            // "Up to date" is only said when every program could be asked about.
            inner.tools.lock().newer = (!failed || !newer.is_empty()).then_some(newer);
            inner.repaint();
        });
    }

    /// Deletes what Downtrail downloaded (never the user's own copies).
    pub fn remove_pack(&self) {
        self.cancel_tools();
        let removed = match self.0.ytdlp_lock.try_write() {
            Ok(_alone) => tools::remove_downloaded(),
            Err(_) => Err(anyhow!(BUSY)),
        };
        if let Err(e) = removed {
            self.0.tools.lock().error = Some(short_error(&e));
        }
        self.0.tools.lock().versions.clear();
        self.0.repaint();
        self.refresh_tool_versions();
    }

    /// Reads each program's version (a few hundred milliseconds each, so off the UI thread).
    pub fn refresh_tool_versions(&self) {
        let inner = self.0.clone();
        let chosen = {
            let s = inner.settings.read();
            [s.ytdlp_path.clone(), s.ffmpeg_path.clone(), s.js_path.clone()]
        };
        std::thread::spawn(move || {
            let mut found = Vec::new();
            for (i, tool) in tools::ALL.iter().enumerate() {
                if let Some(f) = tools::locate(*tool, &chosen[i]) {
                    if let Some(v) = tools::version(&f.path, *tool) {
                        found.push((*tool, v));
                    }
                }
            }
            inner.tools.lock().versions = found;
            inner.repaint();
        });
    }
}

fn set_if_current(slot: &Mutex<MediaState>, url: &str, state: MediaState) {
    let mut s = slot.lock();
    if matches!(&*s, MediaState::Looking(u) if u == url) {
        *s = state;
    }
}

pub(crate) fn parse_lookup(url: &str, json: &serde_json::Value, can_join: bool, limit: usize) -> MediaState {
    let title = json.get("title").and_then(|t| t.as_str()).unwrap_or("").to_string();
    let site = site_of(url);
    if json.get("_type").and_then(|t| t.as_str()) == Some("playlist") {
        let entries: Vec<PlaylistEntry> = json
            .get("entries")
            .and_then(|e| e.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|e| {
                        let link = e.get("url").or_else(|| e.get("webpage_url")).and_then(|u| u.as_str())?;
                        Some(PlaylistEntry {
                            url: link.to_string(),
                            title: e.get("title").and_then(|t| t.as_str()).unwrap_or(link).to_string(),
                            seconds: e.get("duration").and_then(|d| d.as_f64()),
                            thumbnail: thumbnail_of(e),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        if entries.is_empty() {
            return MediaState::NotFound(url.to_string(), "no videos were found on this page".into());
        }
        return MediaState::Playlist(url.to_string(), PlaylistInfo { title, entries, site, limit, loading: false });
    }
    // A broadcast under way never ends on its own; one not begun has nothing to fetch.
    match json.get("live_status").and_then(|s| s.as_str()) {
        Some("is_upcoming") => return MediaState::NotFound(url.to_string(), UPCOMING.into()),
        Some("is_live") => return MediaState::NotFound(url.to_string(), LIVE.into()),
        _ => {}
    }
    if json.get("is_live").and_then(|l| l.as_bool()) == Some(true) {
        return MediaState::NotFound(url.to_string(), LIVE.into());
    }
    let seconds = json.get("duration").and_then(|d| d.as_f64()).unwrap_or(0.0);
    MediaState::Video(url.to_string(), VideoInfo { title, seconds, site, qualities: video_qualities(json, can_join), thumbnail: thumbnail_of(json) })
}

fn add_request_headers(cmd: &mut std::process::Command, headers: &Headers) {
    for (k, v) in headers {
        if k.eq_ignore_ascii_case("referer") {
            cmd.arg("--referer").arg(v);
        } else if k.eq_ignore_ascii_case("user-agent") {
            cmd.arg("--user-agent").arg(v);
        }
    }
}

/// The domain a page's cookies are given to: the site itself, so they follow it between its
/// "www.", "m." and short addresses.
pub(crate) fn cookie_domain(host: &str) -> &str {
    let host = host.strip_prefix("www.").or_else(|| host.strip_prefix("m.")).unwrap_or(host);
    if host == "youtu.be" {
        "youtube.com"
    } else {
        host
    }
}

/// A Netscape cookies file for yt-dlp from the browser's `Cookie` header, for this one job.
fn cookies_file(headers: &Headers, page: &str, dir: &std::path::Path) -> Option<PathBuf> {
    let cookie = headers.iter().find(|(k, _)| k.eq_ignore_ascii_case("cookie")).map(|(_, v)| v.clone())?;
    let host = url::Url::parse(page).ok()?.host_str()?.to_string();
    let mut text = String::from("# Netscape HTTP Cookie File\n");
    let domain = cookie_domain(&host);
    for pair in cookie.split(';') {
        let Some((name, value)) = pair.trim().split_once('=') else { continue };
        text.push_str(&format!(".{domain}\tTRUE\t/\tFALSE\t0\t{}\t{}\n", name.trim(), value.trim()));
    }
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let path = dir.join(format!("cookies-{}-{}.txt", std::process::id(), COUNTER.fetch_add(1, Relaxed)));
    std::fs::write(&path, text).ok()?;
    Some(path)
}

/// Deletes cookie files a crash left behind (called at start-up). Only files over a day old, so
/// a second running copy keeps the ones it is using.
pub(crate) fn remove_old_cookie_files() {
    let dir = std::env::temp_dir().join("Downtrail-video");
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let old = e
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.elapsed().ok())
            .is_some_and(|age| age > Duration::from_secs(86_400));
        if old {
            let _ = std::fs::remove_file(e.path());
        }
    }
}

/// yt-dlp's format choice for what the user picked.
fn format_for(choice: StreamChoice, can_join: bool) -> String {
    match (choice, can_join) {
        (StreamChoice::AudioOnly, _) => "ba/b".into(),
        (StreamChoice::Best, true) => "bv*+ba/b".into(),
        (StreamChoice::Best, false) => "b".into(),
        (StreamChoice::Height(h), true) => format!("bv*[height<=?{h}]+ba/b[height<=?{h}]"),
        (StreamChoice::Height(h), false) => format!("b[height<=?{h}]/b"),
    }
}

/// A speed limit changed under a running yt-dlp, which can only be told when it starts.
#[derive(Debug)]
struct LimitChanged;

impl std::fmt::Display for LimitChanged {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the speed limit changed")
    }
}

impl std::error::Error for LimitChanged {}

/// The limits in force on a video, in bytes per second (0: none): its own, the overall one
/// (with the timetable and any slow-down) and its queue's. yt-dlp is another program, so the
/// engine's limiters can't hold it: it is told a rate when it starts.
fn limits(inner: &Inner, item: &Item) -> [u64; 3] {
    [item.limiter.rate(), inner.global.rate(), inner.queue_limiter(item).map_or(0, |q| q.rate())]
}

/// A limit switched on or off, or moved by more than a quarter. Smaller drifts (paced limits
/// move all the time) aren't worth restarting yt-dlp for.
fn limits_changed(was: [u64; 3], now: [u64; 3]) -> bool {
    was.iter().zip(now).any(|(&a, b)| (a == 0) != (b == 0) || a.abs_diff(b) > a / 4)
}

/// The rate to start a video with: the overall and queue limits are shared by the videos under
/// them.
fn video_rate(inner: &Inner, item: &Item) -> Option<u64> {
    let [own, global, queue] = limits(inner, item);
    let queue_id = item.rec.lock().queue_id;
    let (mut all, mut mates) = (0u64, 0u64);
    for other in inner.items.read().iter().filter(|i| i.is_running()) {
        let r = other.rec.lock();
        if r.video.is_some() {
            all += 1;
            mates += u64::from(r.queue_id == queue_id);
        }
    }
    [own, global / all.max(1), queue / mates.max(1)]
        .into_iter()
        .zip([own, global, queue])
        .filter(|&(_, limit)| limit > 0)
        .map(|(share, _)| share.max(1024))
        .min()
}

/// Downloads the video of this record with yt-dlp (called by `download`).
pub(super) async fn run(inner: &Arc<Inner>, item: &Arc<Item>, token: &CancellationToken) -> Result<()> {
    loop {
        match attempt(inner, item, token).await {
            // Start yt-dlp again with the new limit; it carries on from its partial files.
            Err(e) if e.is::<LimitChanged>() => continue,
            result => return result,
        }
    }
}

async fn attempt(inner: &Arc<Inner>, item: &Arc<Item>, token: &CancellationToken) -> Result<()> {
    let (job, headers, conns, save_dir, file_name) = {
        let r = item.rec.lock();
        (r.video.clone().unwrap_or_default(), r.headers.clone(), r.connections.max(1), r.save_dir.clone(), r.file_name.clone())
    };
    let (pack, ytdlp_path, ffmpeg_path, prefer_mp4) = {
        let s = inner.settings.read();
        (s.video_pack, s.ytdlp_path.clone(), s.ffmpeg_path.clone(), s.prefer_mp4)
    };
    if !pack {
        bail!("video downloads are off; turn them on in Settings → Video");
    }
    let Some(ytdlp) = tools::locate(Tool::YtDlp, &ytdlp_path) else {
        bail!("yt-dlp isn't set up yet; open Settings → Video");
    };
    // A downloaded yt-dlp is kept current: checked at most once a day, when a video starts and
    // no other is using it.
    if ytdlp.how == tools::Source::Downloaded {
        let today = (util::now_unix() / 86_400) as u32;
        if inner.settings.read().ytdlp_checked != today {
            if let Ok(_alone) = inner.ytdlp_lock.try_write() {
                inner.settings.write().ytdlp_checked = today;
                inner.mark_dirty();
                if let Ok(Ok(true)) = tokio::time::timeout(Duration::from_secs(8), tools::update_available(&inner.client, Tool::YtDlp)).await {
                    item.rec.lock().video.get_or_insert_with(VideoJob::default).stage = "updating yt-dlp".into();
                    item.touch();
                    let _ = tools::install(&inner.client, Tool::YtDlp, token, |_, _| {}).await;
                }
            }
        }
    }
    let _in_use = tokio::select! {
        guard = inner.ytdlp_lock.read() => guard,
        _ = token.cancelled() => bail!("cancelled"),
    };
    let can_join = tools::locate(Tool::Ffmpeg, &ffmpeg_path).is_some();
    let page = if job.page.is_empty() { item.rec.lock().url.clone() } else { job.page.clone() };
    let stem = std::path::Path::new(&file_name).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "video".into());
    std::fs::create_dir_all(&save_dir).with_context(|| format!("cannot create folder {}", save_dir.display()))?;
    // yt-dlp works in a folder of this download's own: a file already in the save folder is
    // never taken for this video, and everything unfinished is in one place.
    let work = work_dir(&item.rec.lock());
    let began = !work.exists() && !item.rec.lock().segments.is_empty();
    std::fs::create_dir_all(&work).with_context(|| format!("cannot create folder {}", work.display()))?;
    if began {
        adopt_parts(&save_dir, &work, &stem);
    }
    let resumed = std::fs::read_dir(&work).is_ok_and(|mut d| d.next().is_some());

    let tmp = std::env::temp_dir().join("Downtrail-video");
    let _ = std::fs::create_dir_all(&tmp);
    let cookies = cookies_file(&headers, &page, &tmp);
    let mut cmd = yt_command(inner, &ytdlp.path);
    cmd.args(["--no-playlist", "--newline", "--progress", "--no-warnings"]);
    cmd.arg("-f").arg(format_for(job.choice, can_join));
    if job.choice == StreamChoice::AudioOnly {
        // Stereo AAC (M4A) plays everywhere; the 5.1 tracks some sites list are big and rarely wanted.
        cmd.args(["-S", if prefer_mp4 { "acodec:aac,channels:2" } else { "channels:2" }]);
    } else if prefer_mp4 {
        cmd.args(["-S", SORT_MP4]);
        if can_join {
            cmd.args(["--merge-output-format", "mp4"]);
        }
    }
    cmd.arg("-P").arg(format!("home:{}", work.display()));
    // "%" starts a field in yt-dlp's name pattern; doubled, it is just itself.
    cmd.arg("-o").arg(format!("{}.%(ext)s", stem.replace('%', "%%")));
    // A broadcast under way would download until it ends.
    cmd.args(["--break-match-filters", "!is_live"]);
    cmd.arg("--concurrent-fragments").arg(conns.clamp(1, 16).to_string());
    let set_limits = limits(inner, item);
    if let Some(rate) = video_rate(inner, item) {
        cmd.arg("--limit-rate").arg(format!("{}K", (rate / 1024).max(1)));
    }
    if let Some(c) = &cookies {
        cmd.arg("--cookies").arg(c);
    }
    add_request_headers(&mut cmd, &headers);
    cmd.args([
        "--progress-template",
        "download:DT|%(progress.status)s|%(progress.downloaded_bytes)s|%(progress.total_bytes)s|%(progress.total_bytes_estimate)s|%(progress.speed)s",
        "--progress-template",
        "postprocess:DTP|%(progress.postprocessor)s|%(progress.status)s",
        "--print",
        "after_move:DTFILE|%(filepath)s",
    ]);
    crate::proxy::apply_to(&mut cmd, &page);
    cmd.arg("--").arg(&page);

    let mut child = cmd.spawn().context("cannot start yt-dlp")?;
    crate::win32::end_with_us(&child);
    let tree = crate::win32::Tree::of(&child);
    let stdout = child.stdout.take().unwrap();
    let stderr = child.stderr.take().unwrap();
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<String>();
    std::thread::spawn(move || {
        for line in std::io::BufReader::new(stdout).lines().map_while(|l| l.ok()) {
            if tx.send(line).is_err() {
                break;
            }
        }
    });
    let errors = Arc::new(Mutex::new(String::new()));
    let errors2 = errors.clone();
    std::thread::spawn(move || {
        for line in std::io::BufReader::new(stderr).lines().map_while(|l| l.ok()) {
            let mut e = errors2.lock();
            e.push_str(&line);
            e.push('\n');
            if e.len() > 16_000 {
                let cut = e.len() - 8_000;
                let cut = (cut..e.len()).find(|i| e.is_char_boundary(*i)).unwrap_or(e.len());
                e.drain(..cut);
            }
        }
    });

    {
        let mut r = item.rec.lock();
        r.resumable = true;
        r.status = Status::Downloading;
        if let Some(v) = r.video.as_mut() {
            v.stage = "starting".into();
        }
        if r.segments.is_empty() {
            r.segments = vec![Segment { start: 0, end: job.est_bytes.max(1), downloaded: 0 }];
        }
    }
    item.touch();
    inner.mark_dirty();
    inner.repaint();

    // yt-dlp downloads the video and the audio one after the other, each counting from zero;
    // what the finished ones held is added back so the bar only moves forward.
    let mut progress = Progress::new(resumed);
    let mut produced: Option<PathBuf> = None;
    let mut tick = tokio::time::interval(Duration::from_secs(2));
    let status = loop {
        let line = tokio::select! {
            l = rx.recv() => l,
            _ = tick.tick() => {
                if !limits_changed(set_limits, limits(inner, item)) {
                    continue;
                }
                drop(tree);
                let _ = child.kill();
                let _ = child.wait();
                if let Some(c) = &cookies { let _ = std::fs::remove_file(c); }
                return Err(anyhow::Error::new(LimitChanged));
            }
            _ = token.cancelled() => {
                drop(tree);
                let _ = child.kill();
                let _ = child.wait();
                if let Some(c) = &cookies { let _ = std::fs::remove_file(c); }
                bail!("cancelled");
            }
        };
        let Some(line) = line else {
            break tokio::task::block_in_place(|| child.wait()).context("yt-dlp stopped unexpectedly")?;
        };
        if let Some(rest) = line.strip_prefix("DT|") {
            let f: Vec<&str> = rest.split('|').collect();
            let num = |i: usize| f.get(i).and_then(|v| v.parse::<f64>().ok());
            let total = num(2).or(num(3)).unwrap_or(0.0) as u64;
            let first_file = progress.done == 0;
            let step = progress.report(f.first() == Some(&"finished"), num(1).map(|d| d as u64), total);
            if step.new_bytes > 0 {
                item.counter.fetch_add(step.new_bytes, Relaxed);
            }
            let have = step.have;
            let mut r = item.rec.lock();
            let est = r.video.as_ref().map(|v| v.est_bytes).unwrap_or(0);
            let end = est.max(have + 1).max(step.known);
            r.segments = vec![Segment { start: 0, end, downloaded: have }];
            r.total_size = Some(end);
            if let Some(v) = r.video.as_mut() {
                v.stage = if first_file { "video".into() } else { "audio".into() };
                if job.choice == StreamChoice::AudioOnly || !can_join {
                    v.stage = "downloading".into();
                }
            }
        } else if let Some(rest) = line.strip_prefix("DTP|") {
            let name = rest.split('|').next().unwrap_or("");
            let stage = match name {
                "Merger" | "VideoRemuxer" | "FFmpegMerger" => "joining",
                "MoveFiles" => "finishing",
                other if other.contains("Convertor") || other.contains("Extract") => "converting",
                _ => "finishing",
            };
            if let Some(v) = item.rec.lock().video.as_mut() {
                v.stage = stage.into();
            }
        } else if let Some(path) = line.strip_prefix("DTFILE|") {
            produced = Some(PathBuf::from(path.trim()));
        }
    };
    if let Some(c) = &cookies {
        let _ = std::fs::remove_file(c);
    }
    drop(tree);
    // yt-dlp's exit code when the live filter turned the video away.
    if status.code() == Some(101) {
        bail!("{LIVE}");
    }
    if !status.success() {
        let text = errors.lock().clone();
        return Err(failure(&text));
    }
    let made = produced.filter(|p| p.is_file()).ok_or_else(|| anyhow!("yt-dlp finished but no file was made"))?;
    let len = std::fs::metadata(&made).map(|m| m.len()).unwrap_or(0);
    let path = tokio::task::block_in_place(|| keep(inner, item, &made, &save_dir))?;
    remove_work_dir(&work);
    let mut r = item.rec.lock();
    if let Some(name) = path.file_name() {
        r.file_name = name.to_string_lossy().to_string();
    }
    if let Some(dir) = path.parent() {
        r.save_dir = dir.to_path_buf();
    }
    r.segments = vec![Segment { start: 0, end: len, downloaded: len }];
    r.total_size = Some(len);
    if let Some(v) = r.video.as_mut() {
        v.stage.clear();
        v.has_file = false;
    }
    Ok(())
}

/// The folder a video is downloaded in before it moves into the save folder.
pub(crate) fn work_dir(r: &DownloadRecord) -> PathBuf {
    r.save_dir.join(format!("downtrail-video-{}-{}", r.added_at, r.id))
}

/// Deletes a work folder, and nothing that isn't one.
pub(crate) fn remove_work_dir(dir: &std::path::Path) {
    if dir.file_name().is_some_and(|n| n.to_string_lossy().starts_with("downtrail-video-")) {
        let _ = std::fs::remove_dir_all(dir);
    }
}

/// Whether a file beside a download is an unfinished piece of it: "Title.f137.mp4.part",
/// "Title.mp4.ytdl", "Title.f140.m4a".
pub(crate) fn is_part_of(name: &str, stem: &str) -> bool {
    let Some(rest) = name.strip_prefix(stem).and_then(|r| r.strip_prefix('.')) else { return false };
    let first = rest.split('.').next().unwrap_or("");
    let format_id = first.len() > 1 && first.starts_with('f') && first[1..].chars().all(|c| c.is_ascii_digit() || c == '-');
    format_id || rest.ends_with(".part") || rest.ends_with(".ytdl") || rest.contains(".part-Frag")
}

/// Versions up to 0.4.1 left unfinished pieces in the save folder itself: bring them along.
fn adopt_parts(save_dir: &std::path::Path, work: &std::path::Path, stem: &str) {
    let Ok(entries) = std::fs::read_dir(save_dir) else { return };
    for e in entries.flatten() {
        if e.file_type().is_ok_and(|t| t.is_file()) && is_part_of(&e.file_name().to_string_lossy(), stem) {
            let _ = std::fs::rename(e.path(), work.join(e.file_name()));
        }
    }
}

/// Moves the finished video into the save folder. It replaces only the file this download made
/// before it was restarted; any other file of that name stays, and this one is numbered.
fn keep(inner: &Inner, item: &Item, made: &std::path::Path, save_dir: &std::path::Path) -> Result<PathBuf> {
    let name = made.file_name().ok_or_else(|| anyhow!("yt-dlp made a file with no name"))?.to_string_lossy().to_string();
    let taken: std::collections::HashSet<String> = inner
        .items
        .read()
        .iter()
        .filter(|i| i.id != item.id)
        .filter_map(|i| {
            let r = i.rec.lock();
            (r.save_dir == save_dir).then(|| r.file_name.to_lowercase())
        })
        .collect();
    let own = {
        let r = item.rec.lock();
        r.video.as_ref().is_some_and(|v| v.has_file) && r.file_name.to_lowercase() == name.to_lowercase()
    };
    let target = if own && !taken.contains(&name.to_lowercase()) {
        let target = save_dir.join(&name);
        std::fs::rename(made, &target).with_context(|| format!("cannot replace {name}"))?;
        target
    } else {
        let target = save_dir.join(util::unique_name(save_dir, &name, |c| taken.contains(&c.to_lowercase())));
        util::move_no_replace(made, &target).with_context(|| format!("cannot move {name} into place"))?;
        target
    };
    Ok(target)
}

/// Adds up yt-dlp's progress lines. It fetches the video and the sound one after the other, each
/// counting from zero (from what is already on disk, when resuming) and ending with "finished".
pub(crate) struct Progress {
    /// Bytes held by the files already finished.
    done: u64,
    /// The current file: the furthest it got, and its size.
    last: u64,
    total: u64,
    started: bool,
    resumed: bool,
}

pub(crate) struct Step {
    /// Bytes held so far, over all files.
    pub have: u64,
    /// Bytes that arrived since the previous line.
    pub new_bytes: u64,
    /// The size of everything known about so far.
    pub known: u64,
}

impl Progress {
    pub fn new(resumed: bool) -> Self {
        Progress { done: 0, last: 0, total: 0, started: false, resumed }
    }

    pub fn report(&mut self, finished: bool, downloaded: Option<u64>, total: u64) -> Step {
        // A file that was already there is reported as finished, with no byte count.
        let now = downloaded.unwrap_or(total.max(self.last));
        // When resuming, a file's first line holds what was on disk: that isn't new traffic.
        let new_bytes = if !self.started && self.resumed { 0 } else { now.saturating_sub(self.last) };
        self.started = true;
        self.last = self.last.max(now);
        self.total = self.total.max(total);
        let have = self.done + self.last;
        let known = self.done + self.total.max(self.last);
        if finished {
            self.done = known;
            (self.last, self.total, self.started) = (0, 0, false);
        }
        Step { have, new_bytes, known }
    }
}

#[cfg(test)]
mod thumbnail_tests {
    use super::*;

    #[test]
    fn a_videos_picture_is_found_and_a_bad_one_is_dropped() {
        let one = serde_json::json!({ "thumbnail": "https://i.example/a.jpg" });
        assert_eq!(thumbnail_of(&one), "https://i.example/a.jpg");
        let list = serde_json::json!({ "thumbnails": [{ "url": "https://i.example/s.jpg", "width": 120 }, { "url": "https://i.example/m.jpg", "width": 336 }] });
        assert_eq!(thumbnail_of(&list), "https://i.example/m.jpg");
        // Only web addresses are ever fetched.
        assert_eq!(thumbnail_of(&serde_json::json!({ "thumbnail": "file:///c:/x.png" })), "");
        assert_eq!(thumbnail_of(&serde_json::json!({})), "");
        assert!(decode_picture(b"<html>not a picture</html>").is_none());
    }
}

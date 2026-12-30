use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub const MAIN_QUEUE: u64 = 1;
pub const OPEN_END: u64 = u64::MAX;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Category {
    Compressed,
    Documents,
    Music,
    Programs,
    Video,
    Images,
    Other,
    /// One of the user's own (Settings → General), by `CustomCategory::id`.
    Custom(u16),
}

/// A category the user made: its name, the file extensions in it and the subfolder "sort by
/// type" saves them into. Its extensions are taken out of the built-in types.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomCategory {
    pub id: u16,
    pub name: String,
    /// Extensions as typed: "psd ai sketch" or ".psd, .ai".
    pub exts: String,
    /// Subfolder; empty: the category's name.
    pub folder: String,
}

impl CustomCategory {
    /// Its extensions, lower case, without dots.
    pub fn ext_list(&self) -> Vec<String> {
        self.exts
            .split(|c: char| c.is_whitespace() || c == ',' || c == ';')
            .map(|w| w.trim().trim_start_matches('.').to_ascii_lowercase())
            .filter(|w| !w.is_empty())
            .collect()
    }

    pub fn display_name(&self) -> String {
        let n = self.name.trim();
        if n.is_empty() { crate::i18n::tr("cat.unnamed").to_string() } else { n.to_string() }
    }
}

/// The user's categories, read by `Category::from_file_name` and `label` wherever they run.
/// Set from the settings at start and whenever they change (`set_custom_categories`).
static CUSTOM: std::sync::RwLock<Vec<(u16, String, Vec<String>)>> = std::sync::RwLock::new(Vec::new());

pub fn set_custom_categories(list: &[CustomCategory]) {
    let v = list.iter().map(|c| (c.id, c.display_name(), c.ext_list())).collect();
    *CUSTOM.write().unwrap_or_else(|e| e.into_inner()) = v;
}

impl Category {
    /// The built-in types, then the user's own, with Other last: the order of the sidebar.
    pub fn all() -> Vec<Category> {
        let mut v: Vec<Category> = Self::ALL[..6].to_vec();
        v.extend(CUSTOM.read().unwrap_or_else(|e| e.into_inner()).iter().map(|c| Category::Custom(c.0)));
        v.push(Category::Other);
        v
    }

    pub const ALL: [Category; 7] = [
        Category::Compressed,
        Category::Documents,
        Category::Music,
        Category::Programs,
        Category::Video,
        Category::Images,
        Category::Other,
    ];

    /// The subfolder of the download folder this type goes into when sorting by type.
    /// Other files stay in the download folder itself.
    pub fn folder(self) -> Option<&'static str> {
        match self {
            Category::Compressed => Some("Compressed"),
            Category::Documents => Some("Documents"),
            Category::Music => Some("Music"),
            Category::Programs => Some("Programs"),
            Category::Video => Some("Video"),
            Category::Images => Some("Images"),
            // Its folder is in the settings (`Settings::type_folder`).
            Category::Other | Category::Custom(_) => None,
        }
    }

    pub fn from_file_name(name: &str) -> Self {
        let Some((_, ext)) = name.rsplit_once('.') else {
            return Category::Other;
        };
        let ext = ext.to_ascii_lowercase();
        // The user's lists come first: that is how an extension moves out of a built-in type.
        if let Some(c) = CUSTOM.read().unwrap_or_else(|e| e.into_inner()).iter().find(|c| c.2.contains(&ext)) {
            return Category::Custom(c.0);
        }
        match ext.as_str() {
            "zip" | "rar" | "7z" | "tar" | "gz" | "bz2" | "xz" | "tgz" | "zst" | "iso" | "cab"
            | "lz" | "lzma" => Category::Compressed,
            "pdf" | "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx" | "txt" | "rtf" | "odt"
            | "ods" | "odp" | "epub" | "csv" | "md" => Category::Documents,
            "mp3" | "wav" | "flac" | "aac" | "ogg" | "m4a" | "wma" | "opus" | "aiff" => {
                Category::Music
            }
            "exe" | "msi" | "apk" | "dmg" | "pkg" | "deb" | "rpm" | "appimage" | "bat" | "sh"
            | "jar" | "msix" => Category::Programs,
            "mp4" | "mkv" | "avi" | "mov" | "wmv" | "flv" | "webm" | "m4v" | "mpg" | "mpeg"
            | "3gp" | "ts" => Category::Video,
            "jpg" | "jpeg" | "png" | "gif" | "bmp" | "webp" | "svg" | "tiff" | "ico" | "heic"
            | "psd" => Category::Images,
            _ => Category::Other,
        }
    }

    pub fn label(self) -> String {
        let key = match self {
            Category::Compressed => "cat.compressed",
            Category::Documents => "cat.documents",
            Category::Music => "cat.music",
            Category::Programs => "cat.programs",
            Category::Video => "cat.video",
            Category::Images => "cat.images",
            Category::Other => "cat.other",
            Category::Custom(id) => {
                let list = CUSTOM.read().unwrap_or_else(|e| e.into_inner());
                return list.iter().find(|c| c.0 == id).map_or_else(|| crate::i18n::tr("cat.unnamed").to_string(), |c| c.1.clone());
            }
        };
        crate::i18n::tr(key).to_string()
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Status {
    Stopped,
    Connecting,
    Downloading,
    Completed,
    Failed(String),
}

/// A byte range of the target file. `end` is exclusive; `OPEN_END` means unknown length.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Segment {
    pub start: u64,
    pub end: u64,
    pub downloaded: u64,
}

impl Segment {
    pub fn pos(&self) -> u64 {
        self.start + self.downloaded
    }
    pub fn is_open(&self) -> bool {
        self.end == OPEN_END
    }
    pub fn remaining(&self) -> u64 {
        if self.is_open() {
            u64::MAX
        } else {
            self.end.saturating_sub(self.pos())
        }
    }
    pub fn is_done(&self) -> bool {
        !self.is_open() && self.pos() >= self.end
    }
}

/// Downloads added together and kept as one row in the list. The id is the lowest download id
/// of those it was made from.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GroupTag {
    pub id: u64,
    pub name: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DownloadRecord {
    pub id: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<GroupTag>,
    pub url: String,
    pub file_name: String,
    pub save_dir: PathBuf,
    pub total_size: Option<u64>,
    pub resumable: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub segments: Vec<Segment>,
    pub status: Status,
    pub added_at: i64,
    pub completed_at: Option<i64>,
    /// When it last failed, so that a phone can tell one failure from the next.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failed_at: Option<i64>,
    /// When it finishes: 0 nothing, 1 open it, 2 show it in its folder, 3 run the user's command.
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub after: u8,
    /// The user's tags ("work", "course"), in the order added.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// Seconds spent downloading (all runs together), for its average speed.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub active_secs: u64,
    /// The part of a second on top of `active_secs`: short runs add up instead of vanishing.
    #[serde(default, skip_serializing_if = "is_zero_u16")]
    pub active_ms: u16,
    pub connections: u8,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub speed_limit_kbps: u64,
    /// Fetch the file from the front, in small parts, so it can be played while it arrives.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub in_order: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub queue_id: Option<u64>,
    /// Its place in the queue once moved by hand; until then, the time it was added.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub queue_pos: Option<i64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub headers: Headers,
    /// The server's version of the file when it was first probed (a strong ETag, else its
    /// Last-Modified date), so a resume can tell whether the file changed in between.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub validator: Option<String>,
    /// Checksum the user expects (lower-case hex), checked when the download finishes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checksum: Option<String>,
    /// Result of that check.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checksum_ok: Option<bool>,
    /// Filled in for finished programs and installers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signature: Option<Signature>,
    /// The folder this archive was unpacked into.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unpacked_to: Option<String>,
    /// Set when this is one file out of a .zip at `url`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zip: Option<ZipJob>,
    /// Other links that serve the same file; its parts are shared out between them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mirrors: Vec<String>,
    /// Be done by this time (Unix seconds): the speed is held to just enough for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finish_by: Option<i64>,
    #[serde(skip)]
    pub pace: PaceState,
    /// Where `checksum` was found (None: typed in by the user).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checksum_source: Option<ChecksumSource>,
    /// The finished file is being hashed right now.
    #[serde(skip)]
    pub checksum_checking: bool,
    /// No checksum yet, and Downtrail may still find one (from the server's headers or a
    /// published checksum file). Not saved: after a restart, no new lookups start.
    #[serde(skip)]
    pub checksum_lookup: bool,
    /// Starts by itself at this time (Unix seconds); cleared once it starts or is paused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_at: Option<i64>,
    /// When `start_at` was chosen, to show how much of the wait has passed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_set_at: Option<i64>,
    /// A stream (HLS or DASH) that Downtrail fetches piece by piece, not one file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stream: Option<StreamJob>,
    /// A video from a site (YouTube and others), fetched by yt-dlp from the video pack.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video: Option<VideoJob>,
    /// The web page the link was on, and its title (from the browser extension).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub page_url: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub page_title: String,
    /// "Watch for new versions": a GitHub release asset whose repository is asked daily.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub watch: bool,
    /// When it was last asked (Unix seconds).
    #[serde(default, skip_serializing_if = "is_zero_i64")]
    pub watch_checked: i64,
    /// The newer version found, until it is downloaded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub newer: Option<Newer>,
}

impl DownloadRecord {
    /// What a queue sorts by: the smallest starts first.
    pub fn queue_key(&self) -> i64 {
        self.queue_pos.unwrap_or(self.added_at)
    }
}

/// Where "Start next", "Start earlier" and "Start later" move a waiting download.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QueueMove {
    Next,
    Earlier,
    Later,
}

/// A newer version of a watched release asset.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Newer {
    pub tag: String,
    pub name: String,
    pub url: String,
}

fn is_zero_i64(n: &i64) -> bool {
    *n == 0
}

/// One file inside an archive on a server: where its bytes are and what they should add up to.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ZipJob {
    /// Its path inside the archive, made safe (forward slashes).
    pub name: String,
    /// Where its local header starts.
    pub offset: u64,
    /// Bytes in the archive, and unpacked.
    pub comp: u64,
    pub size: u64,
    pub crc: u32,
    /// 0 stored, 8 deflated.
    pub method: u16,
}

/// A video-site download: the page, what was chosen, and what it is doing now.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct VideoJob {
    /// The page link (the row's own link when empty).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub page: String,
    pub choice: StreamChoice,
    /// A size guess from the lookup, for the bar before yt-dlp reports its own.
    #[serde(default)]
    pub est_bytes: u64,
    /// The part being fetched now ("video", "audio", "joining"), for the details panel.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub stage: String,
    /// The quality in words ("1080p").
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub quality: String,
    /// Restarted after finishing: the file of this name is its own, to be replaced.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub has_file: bool,
}

/// What to take from a stream's playlist.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum StreamChoice {
    /// The highest quality.
    #[default]
    Best,
    /// The best quality up to this height in pixels.
    Height(u32),
    /// Only the sound.
    AudioOnly,
}

/// A stream download: where the playlist is, what was chosen from it, and how far it got.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct StreamJob {
    /// The playlist link (an HLS master or media playlist, or a DASH manifest).
    pub source: String,
    pub choice: StreamChoice,
    /// Pieces already in the file, and the file's length with them.
    #[serde(default)]
    pub pieces_done: u32,
    #[serde(default)]
    pub out_len: u64,
    #[serde(default)]
    pub pieces_total: u32,
    /// The same three for a separate sound track.
    #[serde(default)]
    pub audio_done: u32,
    #[serde(default)]
    pub audio_len: u64,
    #[serde(default)]
    pub audio_total: u32,
    /// The part being fetched now ("video", "audio", "joining"), for the details panel.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub stage: String,
    /// The quality in words ("1080p"), once known.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub quality: String,
}

/// Whether a "Finish by" time can be kept.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PaceState {
    #[default]
    Ok,
    /// Not at the speed the line manages.
    Late,
    /// The server didn't say how big it is, so there is nothing to work out.
    SizeUnknown,
}

/// What Windows says about the signature inside a program or installer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Signature {
    /// Signed, and Windows trusts the certificate. The signer's name.
    Signed(String),
    /// Signed, but the certificate isn't one Windows trusts (or has run out unstamped).
    Untrusted(String),
    Unsigned,
    /// The file changed after it was signed.
    Broken,
}

/// Where a download's expected checksum came from when Downtrail found it by itself.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ChecksumSource {
    /// The server's own headers on the download.
    Server,
    /// The SHA-256 GitHub publishes for a release asset.
    GitHub,
    /// A checksum file next to the download (its name, e.g. "SHA256SUMS").
    File(String),
    /// Shown on the page the link came from (found by the browser extension).
    Page,
}

/// Extra request headers, e.g. a browser session's cookie and referer.
pub type Headers = Vec<(String, String)>;

fn is_zero(v: &u64) -> bool {
    *v == 0
}

fn is_zero_u16(v: &u16) -> bool {
    *v == 0
}

/// The list's extra filters: size, when it was added, and site. 0 means "any".
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SmartFilter {
    /// 1: under 10 MB, 2: 10–100 MB, 3: 100 MB–1 GB, 4: over 1 GB.
    pub size: u8,
    /// 1: today, 2: last 7 days, 3: last 30 days, 4: last 12 months.
    pub added: u8,
    /// Part of the site's name ("github").
    pub site: String,
}

impl SmartFilter {
    pub fn is_active(&self) -> bool {
        self.size > 0 || self.added > 0 || !self.site.trim().is_empty()
    }

    /// `today_start`: local midnight today (unix seconds); `host_lc`: the lower-cased host.
    pub fn matches(&self, size: Option<u64>, added_at: i64, host_lc: &str, now: i64, today_start: i64) -> bool {
        const MB: u64 = 1 << 20;
        let size_ok = match self.size {
            1 => size.is_some_and(|s| s < 10 * MB),
            2 => size.is_some_and(|s| (10 * MB..100 * MB).contains(&s)),
            3 => size.is_some_and(|s| (100 * MB..1024 * MB).contains(&s)),
            4 => size.is_some_and(|s| s >= 1024 * MB),
            _ => true,
        };
        let added_ok = match self.added {
            1 => added_at >= today_start,
            2 => added_at >= now - 7 * 86_400,
            3 => added_at >= now - 30 * 86_400,
            4 => added_at >= now - 365 * 86_400,
            _ => true,
        };
        let site = self.site.trim().to_lowercase();
        size_ok && added_ok && (site.is_empty() || host_lc.contains(&site))
    }
}

/// A website's own settings for new downloads (Settings → Rules).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SiteRule {
    /// "github.com" (and its subdomains) or "files.example.org".
    pub site: String,
    /// Save folder; empty: the usual one.
    pub folder: String,
    /// Connections per download; 0: the usual number.
    pub connections: u8,
    /// Speed limit per download (KB/s); 0: none.
    pub limit_kbps: u64,
    /// The queue for "Add to queue"; None: the usual one.
    pub queue: Option<u64>,
    /// Username for the site's login; the password is in Windows Credential Manager.
    pub login_user: String,
    /// Connect to this site without the proxy set in Settings → Network.
    pub direct: bool,
}

/// Where downloads with a matching name are saved (Settings → Rules).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FileRule {
    /// Names to match, separated by spaces or commas: "*.iso", ".iso", "iso", "report*".
    pub pattern: String,
    pub folder: String,
}

impl FileRule {
    /// Whether `name` matches any of the patterns (case ignored). A plain word or ".ext" is an
    /// extension; anything with `*` or `?` matches the whole name.
    pub fn matches(&self, name: &str) -> bool {
        let name: Vec<char> = name.to_lowercase().chars().collect();
        self.pattern.split(|c: char| c.is_whitespace() || c == ',' || c == ';').filter(|p| !p.is_empty()).any(|p| {
            let p = p.to_lowercase();
            let p = if p.contains(['*', '?']) { p } else { format!("*.{}", p.trim_start_matches('.')) };
            wildcard(&p.chars().collect::<Vec<_>>(), &name)
        })
    }
}

/// `wildcard` on strings (the proxy's exception list).
pub fn wildcard_str(pattern: &str, text: &str) -> bool {
    wildcard(&pattern.chars().collect::<Vec<_>>(), &text.chars().collect::<Vec<_>>())
}

/// `*` (any run) and `?` (one character) matching, without recursion.
fn wildcard(pattern: &[char], text: &[char]) -> bool {
    let (mut p, mut t) = (0, 0);
    // Where to go back to: just after the last `*`, and how much it has swallowed.
    let mut star: Option<(usize, usize)> = None;
    while t < text.len() {
        if p < pattern.len() && pattern[p] == '*' {
            star = Some((p + 1, t));
            p += 1;
        } else if p < pattern.len() && (pattern[p] == '?' || pattern[p] == text[t]) {
            p += 1;
            t += 1;
        } else if let Some((after, from)) = star {
            p = after;
            t = from + 1;
            star = Some((after, from + 1));
        } else {
            return false;
        }
    }
    pattern[p..].iter().all(|c| *c == '*')
}

/// Which proxy downloads go through.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProxyMode {
    /// What Windows (or the HTTP_PROXY variables) says.
    #[default]
    System,
    /// None at all.
    Direct,
    /// The address in `proxy_url`.
    Manual,
}

/// A download that was removed from the list, kept so it can be found and fetched again.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HistoryEntry {
    /// The download's id, so that undoing the removal takes it out again.
    pub id: u64,
    pub url: String,
    pub file_name: String,
    pub save_dir: PathBuf,
    pub size: Option<u64>,
    /// None: it was removed before it finished.
    pub completed_at: Option<i64>,
    pub removed_at: i64,
}

/// The most removed downloads remembered; the oldest go first.
pub const HISTORY_MAX: usize = 2000;

/// The site part of a rule, lower-cased, without "*." or "www.".
pub fn site_key(site: &str) -> String {
    site.trim().to_lowercase().trim_start_matches("*.").trim_start_matches("www.").trim_end_matches('/').to_string()
}

/// Whether `host` is the rule's site or one of its subdomains.
pub fn site_matches(site: &str, host: &str) -> bool {
    let s = site_key(site);
    let h = host.to_lowercase();
    !s.is_empty() && (h == s || h.ends_with(&format!(".{s}")))
}

/// The first rule for a link's site.
pub fn rule_for<'a>(rules: &'a [SiteRule], url: &str) -> Option<&'a SiteRule> {
    let host = url::Url::parse(url).ok()?.host_str()?.to_string();
    rules.iter().find(|r| site_matches(&r.site, &host))
}

/// A saved list view: a sidebar choice (`base`, e.g. "completed" or "cat:Video"), the extra
/// filters and a search, under a name the user chose.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SavedView {
    pub name: String,
    pub base: String,
    #[serde(default)]
    pub smart: SmartFilter,
    #[serde(default)]
    pub search: String,
}

/// A stable number for a tag name (case ignored), so the list filter can name a tag and
/// stay `Copy`.
pub fn tag_id(name: &str) -> u64 {
    // FNV-1a over the lower-cased name.
    name.trim().to_lowercase().bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3))
}

impl DownloadRecord {
    /// Time spent downloading, all runs together, in seconds.
    pub fn active_time(&self) -> f64 {
        self.active_secs as f64 + self.active_ms as f64 / 1000.0
    }

    pub fn add_active(&mut self, run: std::time::Duration) {
        let ms = self.active_ms as u64 + run.subsec_millis() as u64;
        self.active_secs += run.as_secs() + ms / 1000;
        self.active_ms = (ms % 1000) as u16;
    }

    pub fn path(&self) -> PathBuf {
        self.save_dir.join(&self.file_name)
    }
    pub fn downloaded(&self) -> u64 {
        // Finished downloads drop their part map; their size is the amount downloaded.
        match (&self.status, self.total_size) {
            (Status::Completed, Some(total)) => total,
            _ => self.segments.iter().map(|s| s.downloaded).sum(),
        }
    }
    pub fn category(&self) -> Category {
        Category::from_file_name(&self.file_name)
    }
    pub fn host(&self) -> String {
        url::Url::parse(&self.url)
            .ok()
            .and_then(|u| u.host_str().map(str::to_owned))
            .unwrap_or_default()
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Schedule {
    pub enabled: bool,
    pub start_h: u8,
    pub start_m: u8,
    pub stop_enabled: bool,
    pub stop_h: u8,
    pub stop_m: u8,
    /// Monday first.
    pub days: [bool; 7],
}

impl Schedule {
    /// Whether the stop time counts on weekday `day` (0 = Monday). A stop at or before the start
    /// time is the next morning's, so it goes with the day before.
    pub fn stops_on(&self, day: usize) -> bool {
        let overnight = (self.stop_h, self.stop_m) <= (self.start_h, self.start_m);
        self.days[if overnight { (day + 6) % 7 } else { day % 7 }]
    }
}

impl Default for Schedule {
    fn default() -> Self {
        Self {
            enabled: false,
            start_h: 2,
            start_m: 0,
            stop_enabled: false,
            stop_h: 7,
            stop_m: 0,
            days: [true; 7],
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Queue {
    pub id: u64,
    pub name: String,
    pub max_concurrent: usize,
    #[serde(default)]
    pub schedule: Schedule,
    /// Shared by all of this queue's running downloads (KB/s, 0 = none).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub speed_limit_kbps: u64,
    /// Be done by this time of day (minutes past midnight) once started.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finish_at: Option<u16>,
    /// When it finishes: 0 nothing, 1 sleep, 2 shut down (after a 30-second countdown that can
    /// be cancelled, and once no other download is running).
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub when_done: u8,
    #[serde(skip)]
    pub active: bool,
    /// Stopping: what is running finishes, nothing more is started.
    #[serde(skip)]
    pub drain: bool,
    /// Started by "Resume all" for those over its limit: finishing them isn't the queue being
    /// run, so "when it finishes" stays out of it.
    #[serde(skip)]
    pub resumed: bool,
    /// A download of this queue ran since it was started (a queue started with nothing to do
    /// doesn't sleep or shut down the PC).
    #[serde(skip)]
    pub ran: bool,
    #[serde(skip)]
    pub last_start_key: Option<i64>,
    #[serde(skip)]
    pub last_stop_key: Option<i64>,
}

impl Queue {
    pub fn new(id: u64, name: &str) -> Self {
        Self {
            id,
            name: name.to_string(),
            max_concurrent: 2,
            schedule: Schedule::default(),
            speed_limit_kbps: 0,
            finish_at: None,
            when_done: 0,
            active: false,
            drain: false,
            resumed: false,
            ran: false,
            last_start_key: None,
            last_stop_key: None,
        }
    }

    /// The name to show: the built-in queue is translated until the user renames it.
    pub fn display_name(&self) -> &str {
        if self.id == MAIN_QUEUE && self.name == "Main queue" {
            crate::i18n::tr("q.main_name")
        } else {
            &self.name
        }
    }
}

/// What downloads do on a metered connection or on battery power.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Default)]
pub enum PowerAction {
    #[default]
    Continue,
    /// Limited to 1 MB/s overall.
    SlowDown,
    Pause,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CloseAction {
    /// Ask the first time (and every time, unless the user ticks "remember").
    Ask,
    /// Hide to the system tray; downloads keep running.
    Tray,
    Quit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ThemeId {
    /// Graphite or Daylight, following the OS setting.
    System,
    #[serde(alias = "Dark")]
    Graphite,
    Midnight,
    Abyss,
    Ember,
    #[serde(alias = "Light")]
    Daylight,
    Paper,
    Frost,
    Contrast,
}

impl ThemeId {
    pub const ALL: [ThemeId; 9] = [
        ThemeId::System,
        ThemeId::Graphite,
        ThemeId::Midnight,
        ThemeId::Abyss,
        ThemeId::Ember,
        ThemeId::Daylight,
        ThemeId::Paper,
        ThemeId::Frost,
        ThemeId::Contrast,
    ];

    pub fn label(self) -> &'static str {
        crate::i18n::tr(match self {
            ThemeId::System => "theme.system",
            ThemeId::Graphite => "theme.graphite",
            ThemeId::Midnight => "theme.midnight",
            ThemeId::Abyss => "theme.abyss",
            ThemeId::Ember => "theme.ember",
            ThemeId::Daylight => "theme.daylight",
            ThemeId::Paper => "theme.paper",
            ThemeId::Frost => "theme.frost",
            ThemeId::Contrast => "theme.contrast",
        })
    }
}

/// The sidebar sections that fold, as bits of `Settings::nav_closed`.
pub const NAV_CATEGORIES: u8 = 1;
pub const NAV_TAGS: u8 = 2;
pub const NAV_VIEWS: u8 = 4;
pub const NAV_QUEUES: u8 = 8;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub download_dir: PathBuf,
    pub connections: u8,
    pub speed_limit_enabled: bool,
    /// Slow down while other apps use the network.
    pub polite: bool,
    pub speed_limit_kbps: u64,
    pub max_retries: u32,
    pub theme: ThemeId,
    pub accent: usize,
    pub anim_speed: f32,
    pub reduce_motion: bool,
    pub notify: bool,
    pub integration: bool,
    pub port: u16,
    /// Answer paired phones on the local network (`remote.rs`). Off unless the user turns it on.
    pub phone: bool,
    pub phone_port: u16,
    pub language: crate::i18n::Language,
    /// Hide the OS title bar and put window controls in the app's own top bar.
    pub compact_titlebar: bool,
    /// What the window's close button does.
    pub close_action: CloseAction,
    /// Windows notifications for finished/failed downloads while Downtrail isn't in front.
    pub desktop_notify: bool,
    /// Which news both kinds of notification carry.
    pub notify_finished: bool,
    pub notify_failed: bool,
    /// No desktop notifications or finish sound between these times (minutes after
    /// midnight; the end may be the next morning).
    pub quiet_hours: bool,
    pub quiet_from: u16,
    pub quiet_to: u16,
    /// The list's sort column (`SortKey`'s number) and whether it ascends.
    pub sort_column: u8,
    pub sort_ascending: bool,
    /// Folders picked in New download, the latest first.
    pub recent_folders: Vec<String>,
    /// Keep a dated copy of the list and settings now and then (`backup`).
    pub auto_backup: bool,
    /// Launch at sign-in (HKCU Run entry, see `autostart`). Re-read from the registry at
    /// startup, so turning it off in Task Manager is reflected here.
    pub start_with_windows: bool,
    /// When launched at sign-in, start in the tray instead of showing the window.
    pub start_minimized: bool,
    /// Where the window was (last normal position and size, in points) and whether it was
    /// maximized, restored at the next start.
    pub window: Option<WindowPlacement>,
    /// Remove finished downloads from the list after this many days (0 = never). Files stay.
    pub auto_clear_days: u32,
    /// The first-run checklist on the empty list was completed or skipped.
    pub onboarding_done: bool,
    /// List columns after Name: order, widths and visibility. Empty = the default layout.
    pub columns: Vec<ColumnPref>,
    /// Smaller list rows (one line per download).
    pub compact_rows: bool,
    /// Offer to download links to files copied in other apps.
    pub clipboard_watch: bool,
    /// Ctrl+Alt+D in any app opens New download with the copied link.
    pub paste_hotkey: bool,
    /// A single link from the browser extension starts at once, without the New download
    /// dialog (`integration::accept` decides). Off unless the user turns it on.
    pub silent_start: bool,
    /// `--start` on the command line adds without the New download dialog. Off unless the
    /// user turns it on.
    pub cli_start: bool,
    /// Save new downloads into subfolders by file type (Video, Music, Documents...).
    pub sort_by_type: bool,
    /// Look for a newer Downtrail release on GitHub (at start, then daily).
    pub check_updates: bool,
    /// Interface zoom (Ctrl + / Ctrl - / Ctrl 0), 1.0 = 100%.
    pub ui_zoom: f32,
    /// Height of the details panel (drag its top edge).
    pub details_h: f32,
    /// Sidebar sections folded shut (`NAV_*` bits).
    pub nav_closed: u8,
    /// The details panel's last tab (Info, Connections, Log).
    pub details_tab: usize,
    /// The fastest total speed seen (bytes/s), for the "New best" moment.
    pub best_speed: f64,
    /// Date groups folded away in the list (bit 0 Today, 1 Yesterday, 2 This week, 3 Earlier).
    pub collapsed_groups: u8,
    /// A victory run up the trail when a download over 1 GB or a whole queue finishes.
    pub celebrate: bool,
    /// A short sound when a download or a queue finishes.
    pub finish_sound: bool,
    /// Another when something needs a look: a failure, a threat, a full disk and the like.
    pub attention_sound: bool,
    /// How loud both are: 0 low, 1 middle, 2 high.
    pub sound_level: u8,
    /// What draws the window (`GRAPHICS_*`). Read once, when the app starts.
    pub graphics: u8,
    /// Which of those alerts stay silent (`ALERT_*` bits).
    pub quiet_alerts: u8,
    /// Both sounds came on by default in 0.6.2, for people updating too: false in a file saved
    /// before, which turns them on once (`turn_sounds_on_once`).
    #[serde(default)]
    pub sounds_introduced: bool,
    /// The version that ran last, to say "updated to ..." once after an update (empty before
    /// this was kept: an existing install then counts as updated too).
    pub last_version: String,
    /// Continue downloads that stopped because the network went away, once it's back.
    pub auto_resume: bool,
    /// Try downloads that failed on a server error (5xx, rate limited) again a few minutes later.
    pub retry_failed: bool,
    /// How many times (then it stays failed).
    pub retry_max: u32,
    /// Unpack finished archives (.zip, .7z, .tar, .tar.gz) into a folder named after them.
    pub auto_extract: bool,
    /// Delete the archive once it was unpacked.
    pub delete_after_extract: bool,
    /// "Delete with file" deletes for good instead of into the Recycle Bin.
    pub delete_permanently: bool,
    /// Saved list views (sidebar "Views").
    pub views: Vec<SavedView>,
    /// Per-site settings for new downloads (Settings → Rules).
    pub site_rules: Vec<SiteRule>,
    /// Command for "When it finishes → Run my command": {file} {folder} {name}.
    pub after_command: String,
    /// Running that command is allowed (an explicit opt-in).
    pub allow_commands: bool,
    /// File name template for downloads the user doesn't name ({name} {ext} {date} {site} {n});
    /// empty: off.
    pub name_template: String,
    pub on_metered: PowerAction,
    pub on_battery: PowerAction,
    /// While a game, video or presentation has the whole screen.
    pub on_fullscreen: PowerAction,
    /// The PC doesn't go to sleep on its own while a download is running (the screen still turns off).
    pub keep_awake: bool,
    /// When a new download's file already exists: replace it (else keep both, renaming).
    pub replace_existing: bool,
    /// Scan finished downloads with Microsoft Defender.
    pub scan_downloads: bool,
    /// Look for a download's published checksum (server headers, GitHub, checksum files next to
    /// it) and check the file against it when it finishes.
    pub find_checksums: bool,
    /// A speed limit for set hours (e.g. while you work). With the overall limit on too, the
    /// lower one applies.
    pub timed_limit: TimedLimit,
    /// Further windows of the speed timetable, after `timed_limit` (whose switch turns the whole
    /// timetable on or off).
    pub more_limits: Vec<TimedLimit>,
    /// Folder names for "sort by type", by the default name ("Video" → "Videos"). Missing or
    /// empty: the default.
    pub type_folders: std::collections::BTreeMap<String, String>,
    /// The user's own categories, after the built-in types in the sidebar.
    pub custom_categories: Vec<CustomCategory>,
    /// Download from video sites (YouTube, Vimeo and others) with yt-dlp. Off until the user
    /// turns it on; nothing is fetched or run before that.
    pub video_pack: bool,
    /// The user's own copies of the video programs ("" = look in Downtrail's tools folder,
    /// then on the PATH).
    pub ytdlp_path: String,
    pub ffmpeg_path: String,
    pub js_path: String,
    /// Videos become MP4 where the streams allow it (else the original file type).
    pub prefer_mp4: bool,
    /// A finished HLS `.ts` is converted to `.mp4`, when the video pack's ffmpeg is there.
    pub streams_mp4: bool,
    /// New download shows a video's picture (one request to the site's image server).
    pub video_thumbs: bool,
    /// While paused for a metered connection or battery: only downloads of at least this many MB
    /// wait; smaller ones go on (0: every download waits).
    pub policy_min_mb: u32,
    /// yt-dlp was checked for a newer version on this day (days since 1970).
    pub ytdlp_checked: u32,
    /// Sorting rules by file name; a site rule's folder wins over these.
    pub file_rules: Vec<FileRule>,
    pub proxy_mode: ProxyMode,
    /// "http://host:port" or "socks5://host:port" (Manual).
    pub proxy_url: String,
    /// The proxy login's name; its password is in Windows Credential Manager.
    pub proxy_user: String,
    /// Sites reached without the manual proxy, separated by spaces or commas.
    pub proxy_bypass: String,
    /// Remember downloads removed from the list.
    pub keep_history: bool,
    /// Queues don't start more than this many downloads from one site at once (0: no limit).
    pub per_site_max: u32,
    /// Data to download in a calendar month, in GB (0: no limit).
    pub month_limit_gb: u32,
    /// At the monthly limit, pause downloads (else only say so).
    pub month_limit_pause: bool,
}

/// A speed limit that applies at set hours on set days.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TimedLimit {
    pub enabled: bool,
    pub from_h: u8,
    pub from_m: u8,
    pub to_h: u8,
    pub to_m: u8,
    pub kbps: u64,
    /// Monday first. For hours past midnight (22:00–06:00), the day it starts on.
    pub days: [bool; 7],
}

impl Default for TimedLimit {
    fn default() -> Self {
        Self { enabled: false, from_h: 9, from_m: 0, to_h: 18, to_m: 0, kbps: 2048, days: [true, true, true, true, true, false, false] }
    }
}

impl TimedLimit {
    /// Whether it applies at `minute` of the day (0–1439) on weekday `day` (Monday = 0).
    pub fn active_at(&self, day: usize, minute: u16) -> bool {
        let from = self.from_h as u16 * 60 + self.from_m as u16;
        let to = self.to_h as u16 * 60 + self.to_m as u16;
        if !self.enabled || from == to {
            return false;
        }
        if from < to {
            self.days[day % 7] && minute >= from && minute < to
        } else {
            // Past midnight: the evening part counts for today, the morning part for yesterday.
            (self.days[day % 7] && minute >= from) || (self.days[(day + 6) % 7] && minute < to)
        }
    }

}

/// The most windows a speed timetable holds.
pub const MAX_LIMIT_WINDOWS: usize = 4;

/// The alerts that can each be silenced, in the order Settings lists them.
pub const ALERT_FAILED: u8 = 1;

/// What draws the window: the app's own pick, or one forced by the user.
pub const GRAPHICS_AUTO: u8 = 0;
pub const GRAPHICS_DX12: u8 = 1;
pub const GRAPHICS_VULKAN: u8 = 2;
pub const ALERT_THREAT: u8 = 2;
pub const ALERT_CHECKSUM: u8 = 4;
pub const ALERT_DISK: u8 = 8;
pub const ALERT_LIMIT: u8 = 16;
pub const ALERT_PHONE: u8 = 32;

impl Settings {
    /// Turns both sounds on for someone updating from a version without them.
    pub fn turn_sounds_on_once(&mut self) {
        if !self.sounds_introduced {
            (self.finish_sound, self.attention_sound, self.sounds_introduced) = (true, true, true);
        }
    }

    /// Whether this kind of alert (`ALERT_*`) makes the attention sound.
    pub fn alerts(&self, alert: u8) -> bool {
        self.attention_sound && self.quiet_alerts & alert == 0
    }

    /// Whether `minute` of the day falls in the quiet hours.
    pub fn quiet_at(&self, minute: u16) -> bool {
        let (from, to) = (self.quiet_from, self.quiet_to);
        self.quiet_hours && if from <= to { (from..to).contains(&minute) } else { minute >= from || minute < to }
    }

    pub fn quiet_now(&self) -> bool {
        use chrono::Timelike;
        let now = chrono::Local::now();
        self.quiet_at((now.hour() * 60 + now.minute()) as u16)
    }

    /// The timetable window in force at `minute` of weekday `day` (Monday = 0): where windows
    /// overlap, the one with the lowest speed.
    pub fn timed_at(&self, day: usize, minute: u16) -> Option<&TimedLimit> {
        if !self.timed_limit.enabled {
            return None;
        }
        std::iter::once(&self.timed_limit)
            .chain(&self.more_limits)
            .filter(|t| t.active_at(day, minute))
            .min_by_key(|t| t.kbps)
    }

    /// `timed_at` for a moment in local time.
    pub fn timed_on(&self, when: chrono::DateTime<chrono::Local>) -> Option<&TimedLimit> {
        use chrono::{Datelike, Timelike};
        self.timed_at(when.weekday().num_days_from_monday() as usize, (when.hour() * 60 + when.minute()) as u16)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ColumnPref {
    /// The column's translation key, e.g. "col.size".
    pub key: String,
    pub width: f32,
    pub visible: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct WindowPlacement {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub maximized: bool,
}

impl Default for Settings {
    fn default() -> Self {
        let download_dir = directories::UserDirs::new()
            .and_then(|u| u.download_dir().map(|p| p.to_path_buf()))
            .or_else(|| directories::UserDirs::new().map(|u| u.home_dir().to_path_buf()))
            .unwrap_or_else(|| PathBuf::from("."));
        Self {
            download_dir,
            connections: 8,
            speed_limit_enabled: false,
            polite: false,
            speed_limit_kbps: 2048,
            max_retries: 5,
            theme: ThemeId::Graphite,
            accent: 0,
            anim_speed: 1.0,
            reduce_motion: false,
            notify: true,
            integration: true,
            port: 15160,
            phone: false,
            phone_port: crate::remote::DEFAULT_PORT,
            language: crate::i18n::Language::System,
            compact_titlebar: true,
            close_action: CloseAction::Ask,
            desktop_notify: true,
            notify_finished: true,
            notify_failed: true,
            quiet_hours: false,
            quiet_from: 22 * 60,
            quiet_to: 7 * 60,
            sort_column: 5,
            sort_ascending: false,
            recent_folders: Vec::new(),
            auto_backup: false,
            start_with_windows: false,
            start_minimized: true,
            window: None,
            auto_clear_days: 0,
            onboarding_done: false,
            columns: Vec::new(),
            compact_rows: false,
            clipboard_watch: false,
            paste_hotkey: false,
            silent_start: false,
            cli_start: false,
            sort_by_type: false,
            check_updates: true,
            ui_zoom: 1.0,
            details_h: 200.0,
            nav_closed: 0,
            details_tab: 0,
            collapsed_groups: 0,
            best_speed: 0.0,
            celebrate: false,
            finish_sound: true,
            attention_sound: true,
            sound_level: 1,
            graphics: GRAPHICS_AUTO,
            quiet_alerts: 0,
            sounds_introduced: true,
            last_version: String::new(),
            auto_resume: true,
            retry_failed: true,
            retry_max: 3,
            auto_extract: false,
            delete_after_extract: false,
            delete_permanently: false,
            views: Vec::new(),
            site_rules: Vec::new(),
            after_command: String::new(),
            allow_commands: false,
            name_template: String::new(),
            on_metered: PowerAction::Continue,
            on_battery: PowerAction::Continue,
            on_fullscreen: PowerAction::Continue,
            keep_awake: true,
            replace_existing: false,
            scan_downloads: false,
            find_checksums: true,
            timed_limit: TimedLimit::default(),
            more_limits: Vec::new(),
            type_folders: Default::default(),
            custom_categories: Vec::new(),
            video_pack: false,
            ytdlp_path: String::new(),
            ffmpeg_path: String::new(),
            js_path: String::new(),
            prefer_mp4: true,
            streams_mp4: true,
            video_thumbs: true,
            policy_min_mb: 0,
            ytdlp_checked: 0,
            file_rules: Vec::new(),
            proxy_mode: ProxyMode::System,
            proxy_url: String::new(),
            proxy_user: String::new(),
            proxy_bypass: String::new(),
            keep_history: true,
            per_site_max: 0,
            month_limit_gb: 0,
            month_limit_pause: false,
        }
    }
}

impl Settings {
    /// The first sorting rule with a folder whose pattern matches `file_name`.
    pub fn file_rule(&self, file_name: &str) -> Option<&FileRule> {
        self.file_rules.iter().find(|r| !r.folder.trim().is_empty() && r.matches(file_name))
    }

    /// A rule's folder as typed. One without a drive ("ISOs") is inside the download folder.
    pub fn rule_folder(&self, typed: &str) -> PathBuf {
        self.download_dir.join(typed.trim())
    }

    /// Where a new download named `file_name` goes by default: a sorting rule's folder, else
    /// the download folder, or with "sort by type" on, its type's subfolder.
    pub fn folder_for(&self, file_name: &str) -> PathBuf {
        if let Some(r) = self.file_rule(file_name) {
            return self.rule_folder(&r.folder);
        }
        match self.type_folder(Category::from_file_name(file_name)) {
            Some(sub) if self.sort_by_type => self.download_dir.join(sub),
            _ => self.download_dir.clone(),
        }
    }

    /// The subfolder "sort by type" uses for `cat`: the user's name for it, or the default.
    /// None for Other, which stays in the download folder.
    pub fn type_folder(&self, cat: Category) -> Option<String> {
        if let Category::Custom(id) = cat {
            // Its own folder, or its name.
            let c = self.custom_categories.iter().find(|c| c.id == id)?;
            let name = if c.folder.trim().is_empty() { c.display_name() } else { c.folder.trim().to_string() };
            return Some(crate::util::sanitize_filename(&name));
        }
        let default = cat.folder()?;
        let custom = self.type_folders.get(default).map(|n| n.trim()).filter(|n| !n.is_empty()).map(crate::util::sanitize_filename);
        Some(custom.unwrap_or_else(|| default.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_runs_add_up_to_their_real_length() {
        let json = r#"{"id":1,"url":"u","file_name":"f","save_dir":"d","total_size":null,"resumable":true,"status":"Completed","added_at":0,"completed_at":null,"connections":1}"#;
        let mut r: DownloadRecord = serde_json::from_str(json).unwrap();
        for _ in 0..3 {
            r.add_active(std::time::Duration::from_millis(700));
        }
        assert!((r.active_time() - 2.1).abs() < 1e-9);
    }

    #[test]
    fn file_rules_match_names() {
        let rule = |p: &str| FileRule { pattern: p.into(), folder: "x".into() };
        for (pattern, name, yes) in [
            ("*.iso", "Ubuntu.ISO", true),
            ("iso img", "disk.img", true),
            (".tar.gz", "a.tar.gz", true),
            ("iso", "isometric.png", false),
            ("report*", "Report-2026.pdf", true),
            ("report*", "annual-report.pdf", false),
            ("*ubuntu*.iso", "xubuntu-24.iso", true),
            ("part?.zip", "part1.zip", true),
            ("part?.zip", "part12.zip", false),
            ("  ,; ", "anything", false),
        ] {
            assert_eq!(rule(pattern).matches(name), yes, "{pattern} {name}");
        }
        let s = Settings { download_dir: PathBuf::from("dl"), sort_by_type: true, file_rules: vec![FileRule { pattern: "iso".into(), folder: "D:/ISOs".into() }], ..Settings::default() };
        assert_eq!(s.folder_for("a.iso"), PathBuf::from("D:/ISOs"));
        assert_eq!(s.folder_for("a.mp4"), PathBuf::from("dl").join("Video"));
    }

    #[test]
    fn sort_by_type_folders() {
        let base = PathBuf::from("dl");
        let mut s = Settings { download_dir: base.clone(), ..Default::default() };
        assert_eq!(s.folder_for("movie.mkv"), base);
        s.sort_by_type = true;
        assert_eq!(s.folder_for("movie.MKV"), base.join("Video"));
        assert_eq!(s.folder_for("setup.exe"), base.join("Programs"));
        assert_eq!(s.folder_for("notes.pdf"), base.join("Documents"));
        assert_eq!(s.folder_for("archive.7z"), base.join("Compressed"));
        // Unknown types and names without an extension stay in the download folder.
        assert_eq!(s.folder_for("data.xyz"), base);
        assert_eq!(s.folder_for("download"), base);
    }

    #[test]
    fn timed_limit_hours() {
        let mut t = TimedLimit { enabled: true, ..TimedLimit::default() }; // weekdays 09:00–18:00
        assert!(t.active_at(0, 9 * 60));
        assert!(t.active_at(4, 17 * 60 + 59));
        assert!(!t.active_at(0, 18 * 60));
        assert!(!t.active_at(5, 12 * 60)); // Saturday
        // Overnight on Friday: Friday evening and Saturday morning.
        (t.from_h, t.to_h, t.days) = (22, 6, [false, false, false, false, true, false, false]);
        assert!(t.active_at(4, 23 * 60));
        assert!(t.active_at(5, 5 * 60));
        assert!(!t.active_at(4, 5 * 60));
        assert!(!t.active_at(5, 23 * 60));
        t.enabled = false;
        assert!(!t.active_at(4, 23 * 60));
    }

    #[test]
    fn overlapping_limit_windows_take_the_lowest() {
        let day = TimedLimit { enabled: true, kbps: 4096, ..TimedLimit::default() }; // weekdays 09:00–18:00
        let lunch = TimedLimit { enabled: true, from_h: 12, to_h: 13, kbps: 512, ..TimedLimit::default() };
        let mut s = Settings { timed_limit: day, more_limits: vec![lunch], ..Settings::default() };
        assert_eq!(s.timed_at(0, 10 * 60).map(|t| t.kbps), Some(4096));
        assert_eq!(s.timed_at(0, 12 * 60 + 30).map(|t| t.kbps), Some(512));
        assert_eq!(s.timed_at(0, 19 * 60), None);
        // The first window's switch turns the whole timetable off.
        s.timed_limit.enabled = false;
        assert_eq!(s.timed_at(0, 12 * 60 + 30), None);
    }

    #[test]
    fn custom_type_folders() {
        let mut s = Settings { download_dir: PathBuf::from("D:/dl"), sort_by_type: true, ..Settings::default() };
        s.type_folders.insert("Video".into(), "Videos".into());
        s.type_folders.insert("Music".into(), "  ".into());
        assert_eq!(s.folder_for("a.mp4"), PathBuf::from("D:/dl").join("Videos"));
        assert_eq!(s.folder_for("a.mp3"), PathBuf::from("D:/dl").join("Music"));
        assert_eq!(s.type_folder(Category::Other), None);
    }

    #[test]
    fn own_categories() {
        // Extensions no other test uses: the list is shared by every test running at once.
        let design = CustomCategory { id: 4, name: "Design".into(), exts: ".PSD, blend;  fig".into(), folder: String::new() };
        let raw = CustomCategory { id: 7, name: "Raw".into(), exts: "cr3 nef".into(), folder: "Camera raw".into() };
        let mut s = Settings { download_dir: PathBuf::from("D:/dl"), sort_by_type: true, ..Settings::default() };
        s.custom_categories = vec![design.clone(), raw];
        set_custom_categories(&s.custom_categories);
        assert_eq!(design.ext_list(), ["psd", "blend", "fig"]);
        // Out of Images and into the user's own.
        assert_eq!(Category::from_file_name("poster.PSD"), Category::Custom(4));
        assert_eq!(Category::from_file_name("scene.blend"), Category::Custom(4));
        assert_eq!(Category::Custom(4).label(), "Design");
        // No folder of its own: its name.
        assert_eq!(s.folder_for("poster.psd"), PathBuf::from("D:/dl").join("Design"));
        assert_eq!(s.folder_for("img.cr3"), PathBuf::from("D:/dl").join("Camera raw"));
        let all = Category::all();
        assert_eq!(all.last(), Some(&Category::Other));
        assert!(all.contains(&Category::Custom(7)));
        set_custom_categories(&[]);
        assert_eq!(Category::from_file_name("poster.psd"), Category::Images);
    }
}

fn is_zero_u8(v: &u8) -> bool {
    *v == 0
}

#[cfg(test)]
mod rule_tests {
    use super::*;

    #[test]
    fn rules_match_site_and_subdomains() {
        let rules = vec![SiteRule { site: "*.Example.com".into(), connections: 4, ..Default::default() }];
        assert!(rule_for(&rules, "https://example.com/a.zip").is_some());
        assert!(rule_for(&rules, "https://dl.example.com/a.zip").is_some());
        assert!(rule_for(&rules, "https://notexample.com/a.zip").is_none());
        assert!(rule_for(&rules, "https://example.com.evil.org/a.zip").is_none());
    }
}

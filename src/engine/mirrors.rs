//! Mirrors: other links that serve the same file. A download's parts are shared out between its
//! link and its mirrors, and one that stops answering is set aside for the rest of the run.
//!
//! A mirror is only taken when its size and samples of its bytes match, and it is never sent
//! the sign-in that belongs to the download's own site.

use super::*;

/// Failures after which a source is left alone until the download is started again.
const FAILS: u32 = 3;
/// How much of the file is compared at each sample.
const SAMPLE: u64 = 64 * 1024;

/// A mirror answered with something other than the part asked for.
#[derive(Debug)]
pub(super) struct WrongMirror;

impl std::fmt::Display for WrongMirror {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the mirror sent a different file")
    }
}
impl std::error::Error for WrongMirror {}

/// Why a link wasn't taken as a mirror.
#[derive(Clone, Debug, PartialEq)]
pub enum MirrorFault {
    /// Not an http or https link.
    NotWeb,
    Size,
    NoResume,
    Content,
    /// The download's own link doesn't answer, so there is nothing to compare with.
    NoOriginal,
    Failed(String),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum MirrorState {
    #[default]
    Idle,
    Checking,
    /// The links now in use, and the ones refused.
    Done { kept: Vec<String>, refused: Vec<(String, MirrorFault)> },
}

/// Whether this download can have mirrors: a plain web file, not finished.
pub fn can_mirror(r: &DownloadRecord) -> bool {
    r.status != Status::Completed && r.video.is_none() && r.stream.is_none() && r.zip.is_none() && !crate::ftp::is_ftp(&r.url) && (r.segments.is_empty() || r.resumable)
}

fn same_site(a: &str, b: &str) -> bool {
    let site = |u: &str| url::Url::parse(u).ok().map(|u| (u.scheme().to_string(), u.host_str().map(str::to_string), u.port_or_known_default()));
    site(a).is_some_and(|x| site(b) == Some(x))
}

/// The headers a mirror gets: all of them on the download's own site, otherwise nothing that
/// says who the user is or where they came from.
pub(super) fn headers_for(headers: &Headers, own: &str, mirror: &str) -> Headers {
    if same_site(own, mirror) {
        return headers.clone();
    }
    headers.iter().filter(|(k, _)| k.eq_ignore_ascii_case("user-agent") || k.eq_ignore_ascii_case("accept-language")).cloned().collect()
}

/// The link for this try: the download's own or a mirror, by turns, leaving out those set aside.
pub(super) fn pick(item: &Item, own: &str, mirrors: &[String], turn: usize) -> String {
    let fails = item.source_fails.lock();
    let good: Vec<&str> = std::iter::once(own)
        .chain(mirrors.iter().map(String::as_str))
        .filter(|u| fails.get(*u).is_none_or(|n| *n < FAILS))
        .collect();
    good.get(turn % good.len().max(1)).map_or_else(|| own.to_string(), |u| u.to_string())
}

/// Counts a failure of `source`. True when it should be retried at once from another one: this
/// one is now set aside (at once when `hard`) and at least one is left.
pub(super) fn set_aside(item: &Item, source: &str, hard: bool) -> bool {
    let (own, mirrors) = {
        let r = item.rec.lock();
        (item.fetch_url.lock().clone().unwrap_or_else(|| r.url.clone()), r.mirrors.clone())
    };
    if mirrors.is_empty() || source.is_empty() {
        return false;
    }
    let mut fails = item.source_fails.lock();
    let n = fails.entry(source.to_string()).or_insert(0);
    let before = *n;
    *n = if hard { FAILS } else { *n + 1 };
    let dropped = *n >= FAILS;
    let left = std::iter::once(&own).chain(&mirrors).any(|u| fails.get(u).is_none_or(|n| *n < FAILS));
    drop(fails);
    if dropped && left && before < FAILS {
        let host = url::Url::parse(source).ok().and_then(|u| u.host_str().map(str::to_string)).unwrap_or_default();
        item.log(LogEntry::SourceDropped { host });
    }
    dropped && left
}

/// `len` bytes from `from`, and the file's whole size as the server states it.
async fn sample(client: &reqwest::Client, url: &str, headers: &Headers, from: u64, len: u64) -> Result<(Vec<u8>, Option<u64>), MirrorFault> {
    let failed = |e: reqwest::Error| MirrorFault::Failed(short_error(&e.into()));
    let resp = with_headers(client.get(url), headers, url)
        .header(RANGE, format!("bytes={from}-{}", from + len - 1))
        .send()
        .await
        .map_err(failed)?;
    if !resp.status().is_success() {
        return Err(MirrorFault::Failed(format!("server responded {}", resp.status())));
    }
    if resp.status() != StatusCode::PARTIAL_CONTENT {
        return Err(MirrorFault::NoResume);
    }
    let total = content_range(resp.headers()).and_then(|r| r.1);
    let mut data = Vec::new();
    let mut stream = resp.bytes_stream();
    while let Some(chunk) = stream.next().await {
        data.extend_from_slice(&chunk.map_err(failed)?);
        if data.len() as u64 >= len {
            break;
        }
    }
    data.truncate(len as usize);
    Ok((data, total))
}

/// Whether `mirror` serves the download's file: the same size, ranges, and the same bytes at the
/// start and the middle. With the original not answering, a download that has a checksum takes
/// the mirror on its size alone, since the finished file is checked.
async fn check(inner: &Inner, rec: &DownloadRecord, mirror: &str) -> Result<(), MirrorFault> {
    if !url::Url::parse(mirror).is_ok_and(|u| matches!(u.scheme(), "http" | "https")) {
        return Err(MirrorFault::NotWeb);
    }
    let headers = headers_for(&rec.headers, &rec.url, mirror);
    let (first, total) = sample(&inner.parts, mirror, &headers, 0, SAMPLE).await?;
    // A share link (Dropbox, SharePoint, Drive) answers with a page; the file is behind it.
    let own_url = crate::share_links::resolve(&inner.client, &rec.url, &rec.headers).await.unwrap_or_else(|_| rec.url.clone());
    let own = sample(&inner.parts, &own_url, &rec.headers, 0, SAMPLE).await;
    let size = rec.total_size.or_else(|| own.as_ref().ok().and_then(|o| o.1));
    let Some(size) = size else { return Err(MirrorFault::NoOriginal) };
    if total != Some(size) {
        return Err(MirrorFault::Size);
    }
    let Ok((own_first, _)) = own else {
        return if rec.checksum.is_some() { Ok(()) } else { Err(MirrorFault::NoOriginal) };
    };
    if first != own_first {
        return Err(MirrorFault::Content);
    }
    if size > SAMPLE * 2 {
        let middle = size / 2;
        let (theirs, _) = sample(&inner.parts, mirror, &headers, middle, SAMPLE).await?;
        let (ours, _) = sample(&inner.parts, &own_url, &rec.headers, middle, SAMPLE).await.map_err(|_| MirrorFault::NoOriginal)?;
        if theirs != ours {
            return Err(MirrorFault::Content);
        }
    }
    Ok(())
}

impl Engine {
    /// A download's mirrors.
    pub fn mirrors(&self, id: u64) -> Vec<String> {
        self.0.find(id).map(|i| i.rec.lock().mirrors.clone()).unwrap_or_default()
    }

    /// Checks `links` and makes the ones that serve the same file this download's mirrors (an
    /// empty list takes them all away). A running download uses them from its next connection.
    pub fn set_mirrors(&self, id: u64, links: Vec<String>, slot: Arc<Mutex<MirrorState>>) {
        *slot.lock() = MirrorState::Checking;
        let inner = self.0.clone();
        self.0.rt.spawn(async move {
            let Some(item) = inner.find(id) else {
                *slot.lock() = MirrorState::Idle;
                return;
            };
            let rec = item.rec.lock().clone();
            let (mut kept, mut refused) = (Vec::new(), Vec::new());
            for link in links.into_iter().take(16) {
                let link = link.trim().to_string();
                if link.is_empty() || link == rec.url || kept.contains(&link) {
                    continue;
                }
                let checked = tokio::time::timeout(Duration::from_secs(30), check(&inner, &rec, &link))
                    .await
                    .unwrap_or_else(|_| Err(MirrorFault::Failed("timed out".into())));
                match checked {
                    Ok(()) => kept.push(link),
                    Err(fault) => refused.push((link, fault)),
                }
            }
            item.rec.lock().mirrors = kept.clone();
            item.source_fails.lock().clear();
            item.touch();
            inner.mark_dirty();
            *slot.lock() = MirrorState::Done { kept, refused };
            inner.repaint();
        });
    }
}

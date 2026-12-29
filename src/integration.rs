//! Localhost HTTP endpoint so browser extensions, bookmarklets or scripts can
//! hand links to the app. Links open the "New download" dialog so the user confirms
//! them. The one exception is opt-in (Settings → Integration, `silent_start`): a single
//! link from the browser extension then starts at once.
//!
//! Who sent a request comes from its `Origin` header, which browsers set themselves and
//! a page can't change: the extension (`chrome-extension://`, `moz-extension://`), a web
//! page (any other origin), or a program on this PC (none). A web page's links say so in
//! the dialog, its `cookie` header is dropped (a page shouldn't pick another site's
//! cookies), and it can open the dialog once every few seconds.
//!
//!   GET  /ping                      -> {"ok":true,"app":"byterush","name":"Downtrail","version":"x.y.z"}
//!                                      ("app" keeps the old id: extension 0.1.5 checks for it)
//!                                      Refused (403) to web pages: the version is none of theirs.
//!   GET  /add?url=<url>&name=<name>
//!   POST /add   {"url": "...", "urls": ["..."], "name": "...", "referrer": "...",
//!                "headers": {"cookie": "...", "referer": "...", "user-agent": "..."},
//!                "checksum": "<hex>"}   (checksum: one link only, e.g. from the download page)
//!                "checksums": {"<url>": "<hex>", …}  (several links: each one's, from the page)
//!               (or plain text, one link per line)
//!
//! Only cookie, referer, user-agent, origin and accept-language headers are accepted.

use crate::engine::{Event, Inner, IntegrationState};
use crate::model::Headers;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio_util::sync::CancellationToken;

pub(crate) async fn serve(inner: Arc<Inner>, port: u16, token: CancellationToken) {
    let listener = match TcpListener::bind(("127.0.0.1", port)).await {
        Ok(l) => l,
        Err(e) => {
            inner.set_integration(IntegrationState::Failed(e.to_string()));
            return;
        }
    };
    inner.set_integration(IntegrationState::Listening(port));
    loop {
        tokio::select! {
            _ = token.cancelled() => break,
            res = listener.accept() => {
                if let Ok((sock, _)) = res {
                    let inner = inner.clone();
                    tokio::spawn(async move {
                        let _ = tokio::time::timeout(Duration::from_secs(10), handle(inner, sock)).await;
                    });
                }
            }
        }
    }
}

fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}

async fn handle(inner: Arc<Inner>, mut sock: TcpStream) -> std::io::Result<()> {
    let mut buf = Vec::with_capacity(4096);
    let mut tmp = [0u8; 4096];
    let head_end = loop {
        let n = sock.read(&mut tmp).await?;
        if n == 0 {
            return Ok(());
        }
        buf.extend_from_slice(&tmp[..n]);
        if let Some(p) = find(&buf, b"\r\n\r\n") {
            break p + 4;
        }
        if buf.len() > 64 * 1024 {
            return Ok(());
        }
    };
    let head = String::from_utf8_lossy(&buf[..head_end]).into_owned();
    let mut lines = head.split("\r\n");
    let mut first = lines.next().unwrap_or("").split_whitespace();
    let method = first.next().unwrap_or("").to_string();
    let target = first.next().unwrap_or("/").to_string();
    let content_len = lines
        .filter_map(|l| l.split_once(':'))
        .find(|(k, _)| k.trim().eq_ignore_ascii_case("content-length"))
        .and_then(|(_, v)| v.trim().parse::<usize>().ok())
        .unwrap_or(0)
        .min(MAX_REQUEST);
    while buf.len() < head_end + content_len {
        let n = sock.read(&mut tmp).await?;
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&tmp[..n]);
    }
    let body_end = (head_end + content_len).min(buf.len());
    let body = String::from_utf8_lossy(&buf[head_end..body_end]).into_owned();
    let (path, query) = target.split_once('?').unwrap_or((target.as_str(), ""));
    let header = |name: &str| {
        head.split("\r\n")
            .filter_map(|l| l.split_once(':'))
            .find(|(k, _)| k.trim().eq_ignore_ascii_case(name))
            .map(|(_, v)| v.trim().to_string())
    };
    let fetch_site = header("sec-fetch-site");
    let mut sender = Sender::of(header("origin").as_deref(), fetch_site.as_deref(), header("referer").as_deref());
    if sender == Sender::Local && path == "/ping" && unsigned_extension_ping(query, fetch_site.as_deref()) {
        sender = Sender::Extension;
    }
    // The first-run checklist notes that the extension has been in touch.
    if sender == Sender::Extension {
        inner.extension_seen.store(true, std::sync::atomic::Ordering::Relaxed);
        if path == "/ping" {
            note_extension(&inner, query);
        }
    }
    let adding = path == "/add" && (method == "GET" || method == "POST");
    if let (true, Sender::Page(site)) = (adding, &sender) {
        if too_soon(site) {
            let payload = r#"{"ok":false,"error":"too many requests"}"#;
            let resp = format!(
                "HTTP/1.1 429 Too Many Requests\r\nContent-Type: application/json\r\nAccess-Control-Allow-Origin: *\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
                payload.len()
            );
            sock.write_all(resp.as_bytes()).await?;
            return sock.shutdown().await;
        }
    }

    // Downtrail's own command line, with options: only from a program that can read the key
    // file (a browser's POST always carries an Origin).
    let cli = (method == "POST" && path == "/add" && header("origin").is_none()).then(|| parse_cli(&body)).flatten();
    if let Some((urls, add)) = cli {
        inner.clone().deliver_cli(urls, add);
        let payload = r#"{"ok":true}"#;
        let resp = format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}", payload.len());
        sock.write_all(resp.as_bytes()).await?;
        return sock.shutdown().await;
    }

    // A web page doesn't get to read which version runs here. (It sends `Origin` when it wants
    // to read a reply; without the allow header the browser hands it nothing.)
    if matches!(path, "/" | "/ping") && matches!(sender, Sender::Page(_)) && header("origin").is_some() {
        sock.write_all(b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").await?;
        return sock.shutdown().await;
    }

    let (status, payload): (&str, String) = match (method.as_str(), path) {
        ("OPTIONS", _) => ("204 No Content", String::new()),
        ("GET", "/") | ("GET", "/ping") => {
            // The queues' names are the user's own: only the extension is told them.
            let queues = if sender == Sender::Extension { format!(r#","queues":{}"#, inner.queues_json()) } else { String::new() };
            let version = env!("CARGO_PKG_VERSION");
            ("200 OK", format!(r#"{{"ok":true,"app":"byterush","name":"Downtrail","version":"{version}","video":{}{queues}}}"#, inner.video_ready()))
        }
        ("GET", "/add") => {
            let mut urls = Vec::new();
            let mut name = None;
            for (k, v) in url::form_urlencoded::parse(query.as_bytes()) {
                match k.as_ref() {
                    "url" => urls.push(v.into_owned()),
                    "name" => name = Some(v.into_owned()),
                    _ => {}
                }
            }
            accept(&inner, &sender, urls, name, Headers::new(), None, Vec::new(), Vec::new(), String::new(), None).await
        }
        ("POST", "/add") => {
            let (urls, name, headers, checksum, checksums) = parse_body(&body);
            let unchecked = parse_unchecked(&body, &urls);
            let title = parse_title(&body);
            let later = serde_json::from_str::<serde_json::Value>(&body).ok().and_then(|v| v.get("later")?.as_u64());
            accept(&inner, &sender, urls, name, headers, checksum, checksums, unchecked, title, later).await
        }
        _ => ("404 Not Found", r#"{"ok":false,"error":"not found"}"#.into()),
    };

    let resp = format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nAccess-Control-Allow-Origin: *\r\n\
         Access-Control-Allow-Methods: GET, POST, OPTIONS\r\nAccess-Control-Allow-Headers: Content-Type\r\n\
         Access-Control-Allow-Private-Network: true\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
        payload.len()
    );
    sock.write_all(resp.as_bytes()).await?;
    sock.shutdown().await
}

/// Header names a client may forward. Everything else is dropped.
const ALLOWED_HEADERS: [&str; 5] = ["cookie", "referer", "user-agent", "origin", "accept-language"];

fn parse_headers(v: &serde_json::Value) -> Headers {
    let mut out = Headers::new();
    if let Some(map) = v.get("headers").and_then(|h| h.as_object()) {
        for (k, val) in map {
            let key = k.trim().to_ascii_lowercase();
            if let Some(s) = val.as_str() {
                if ALLOWED_HEADERS.contains(&key.as_str()) && !s.is_empty() && !s.contains(['\r', '\n']) {
                    out.push((key, s.to_string()));
                }
            }
        }
    }
    // Convenience field used by simple clients.
    if let Some(r) = v.get("referrer").and_then(|r| r.as_str()) {
        if !r.is_empty() && !out.iter().any(|(k, _)| k == "referer") && !r.contains(['\r', '\n']) {
            out.push(("referer".into(), r.to_string()));
        }
    }
    out
}

/// A body's links, name, headers, one link's checksum, and several links' checksums.
type Body = (Vec<String>, Option<String>, Headers, Option<String>, Vec<(String, String)>);

fn parse_body(body: &str) -> Body {
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(body) {
        let mut urls = Vec::new();
        if let Some(u) = v.get("url").and_then(|u| u.as_str()) {
            urls.push(u.to_string());
        }
        if let Some(arr) = v.get("urls").and_then(|u| u.as_array()) {
            urls.extend(arr.iter().filter_map(|x| x.as_str().map(String::from)));
        }
        let name = v
            .get("name")
            .and_then(|n| n.as_str())
            .map(String::from)
            .filter(|n| !n.trim().is_empty());
        // A checksum only makes sense for one link; anything that isn't a hash is dropped.
        let checksum = v
            .get("checksum")
            .and_then(|c| c.as_str())
            .and_then(crate::util::parse_checksum)
            .filter(|_| urls.len() == 1);
        // Several links: each link's own checksum from the page, for links in this request only.
        let checksums = v
            .get("checksums")
            .and_then(|c| c.as_object())
            .map(|m| {
                m.iter()
                    .filter(|(u, _)| urls.contains(*u))
                    .filter_map(|(u, h)| Some((u.clone(), crate::util::parse_checksum(h.as_str()?)?)))
                    .collect()
            })
            .unwrap_or_default();
        return (urls, name, parse_headers(&v), checksum, checksums);
    }
    let urls = body
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect();
    (urls, None, Headers::new(), None, Vec::new())
}

/// The links and options of a command line handed over by a second launch (`cli.rs`).
fn parse_cli(body: &str) -> Option<(Vec<String>, crate::cli::CliAdd)> {
    let v = serde_json::from_str::<serde_json::Value>(body).ok()?;
    let add = serde_json::from_value(v.get("cli")?.clone()).ok()?;
    let key = v.get("key")?.as_str()?;
    if crate::cli::key().as_deref() != Some(key) {
        return None;
    }
    let urls: Vec<String> = serde_json::from_value(v.get("urls")?.clone()).ok()?;
    (!urls.is_empty()).then_some((urls, add))
}

/// Who sent a request, from the headers a browser sets itself.
#[derive(Debug, PartialEq)]
enum Sender {
    /// The Downtrail browser extension.
    Extension,
    /// A web page, named by its site ("example.com"; "a local page" for `null`).
    Page(String),
    /// A program on this PC (Send to, the command line, curl): no origin.
    Local,
}

impl Sender {
    /// A page's image or link request carries no `Origin`, but browsers still say where it
    /// came from (`Sec-Fetch-Site`; "none" is an address typed or a bookmark).
    fn of(origin: Option<&str>, fetch_site: Option<&str>, referer: Option<&str>) -> Self {
        match (origin, fetch_site) {
            (None | Some(""), Some("cross-site" | "same-site" | "same-origin")) => Self::from_origin(Some(referer.unwrap_or("null"))),
            _ => Self::from_origin(origin),
        }
    }

    fn from_origin(origin: Option<&str>) -> Self {
        match origin {
            None | Some("") => Sender::Local,
            Some(o) if o.starts_with("chrome-extension://") || o.starts_with("moz-extension://") => Sender::Extension,
            Some(o) => Sender::Page(
                url::Url::parse(o)
                    .ok()
                    .and_then(|u| u.host_str().map(|h| h.trim_start_matches("www.").to_string()))
                    .unwrap_or_else(|| "a local page".into()),
            ),
        }
    }
}

/// Chromium sends no `Origin` with the extension's `GET /ping`. It still says the request
/// came from no web page (`Sec-Fetch-Site: none`), which a page's script can't claim, and the
/// extension names its version.
fn unsigned_extension_ping(query: &str, fetch_site: Option<&str>) -> bool {
    fetch_site == Some("none") && url::form_urlencoded::parse(query.as_bytes()).any(|(k, _)| k == "ext")
}

/// The most of a request that is read: a thousand long links and their checksums fit.
const MAX_REQUEST: usize = 8 << 20;

/// A web page may open the dialog once every this many seconds; more is refused (429).
const PAGE_GAP: Duration = Duration::from_secs(3);

/// Whether `site` sent links less than `PAGE_GAP` ago (and if not, notes this request).
fn too_soon(site: &str) -> bool {
    static LAST: parking_lot::Mutex<Option<std::collections::HashMap<String, std::time::Instant>>> = parking_lot::Mutex::new(None);
    let mut last = LAST.lock();
    let map = last.get_or_insert_with(Default::default);
    let now = std::time::Instant::now();
    map.retain(|_, t| now.duration_since(*t) < PAGE_GAP);
    if map.contains_key(site) {
        return true;
    }
    map.insert(site.to_string(), now);
    false
}

/// `"title": "..."`: the title of the page the links were on. One line, at most 200 characters.
fn parse_title(body: &str) -> String {
    let title = serde_json::from_str::<serde_json::Value>(body).ok().and_then(|v| v.get("title")?.as_str().map(String::from)).unwrap_or_default();
    let line: String = title.split_whitespace().collect::<Vec<_>>().join(" ");
    line.chars().filter(|c| !c.is_control()).take(200).collect()
}

/// `"unchecked": [links]`: links of this request to show unticked in the dialog's list (the
/// extension sends a page's file links of types outside the capture list this way).
fn parse_unchecked(body: &str, urls: &[String]) -> Vec<String> {
    serde_json::from_str::<serde_json::Value>(body)
        .ok()
        .and_then(|v| v.get("unchecked")?.as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(|u| u.as_str())
        .filter(|u| urls.iter().any(|x| x == u))
        .map(String::from)
        .collect()
}

/// Remembers which browser's extension, and which version, just pinged (`/ping?ext=0.1.9&browser=firefox`),
/// for Settings → Integration. Only what looks like a version and a known browser is kept.
pub(crate) fn note_extension(inner: &Inner, query: &str) {
    let (mut version, mut browser) = (None, None);
    for (k, v) in url::form_urlencoded::parse(query.as_bytes()) {
        match k.as_ref() {
            "ext" => version = Some(v.into_owned()),
            "browser" => browser = Some(v.into_owned()),
            _ => {}
        }
    }
    let (Some(version), Some(browser)) = (version, browser) else { return };
    let version: String = version.chars().filter(|c| c.is_ascii_digit() || *c == '.').take(16).collect();
    if version.is_empty() {
        return;
    }
    let browser = if ["firefox", "chrome", "edge"].contains(&browser.as_str()) { browser } else { "other".to_string() };
    inner.extensions.lock().insert(browser, (version, crate::util::now_unix()));
}

#[allow(clippy::too_many_arguments)]
async fn accept(
    inner: &Inner,
    sender: &Sender,
    urls: Vec<String>,
    mut name: Option<String>,
    mut headers: Headers,
    checksum: Option<String>,
    checksums: Vec<(String, String)>,
    unchecked: Vec<String>,
    title: String,
    later: Option<u64>,
) -> (&'static str, String) {
    let urls: Vec<String> = urls
        .into_iter()
        .map(|u| u.trim().to_string())
        .filter(|u| u.starts_with("http://") || u.starts_with("https://") || crate::ftp::is_ftp(u))
        .collect();
    if urls.is_empty() {
        return ("400 Bad Request", r#"{"ok":false,"error":"no valid url"}"#.into());
    }
    let page = match sender {
        Sender::Page(site) => Some(site.clone()),
        _ => None,
    };
    if page.is_some() {
        headers.retain(|(k, _)| k != "cookie");
    }
    let n = urls.len();
    // A download waiting for its new link (Refresh link → from the browser) takes it.
    if *sender == Sender::Extension && n == 1 && inner.capture_link(&urls[0], name.as_deref(), &headers) {
        return ("200 OK", r#"{"ok":true,"accepted":1,"started":true,"queued":false}"#.into());
    }
    let checksum = checksum.filter(|_| urls.len() == 1);
    let checksums = if urls.len() > 1 { checksums } else { Vec::new() };
    // Without the dialog only when the user turned it on, for one link from the extension that
    // isn't in the list already (a duplicate needs the dialog's choice).
    // "Download later": one new link from the extension waits in its queue, nothing starts
    // now, so it needs no setting. Anything else asks in the dialog.
    let later = later.filter(|q| *sender == Sender::Extension && n == 1 && inner.may_add_later(&urls[0], *q));
    let mut silent = later.is_none() && *sender == Sender::Extension && n == 1 && inner.may_start_silently(&urls[0]);
    if silent {
        // Look at the link first. A file starts (under the name the server gives it); a web page,
        // an error or no answer opens the dialog instead, which warns about it.
        match inner.look_before_start(&urls[0], &headers).await {
            Some(info) => {
                if name.is_none() {
                    name = info.file_name;
                }
            }
            None => silent = false,
        }
    }
    // The same look before "Download later": a web or video page would be saved as a page.
    // Those open the dialog, which offers the video's qualities and warns about pages.
    let mut later = later;
    if later.is_some() {
        match inner.look_before_start(&urls[0], &headers).await {
            Some(info) => name = name.or(info.file_name),
            None => later = None,
        }
    }
    inner.push_event(Event::AddRequest { urls, name, headers, checksum, checksums, page, silent, unchecked, title, cli: None, later });
    let queued = later.is_some();
    ("200 OK", format!(r#"{{"ok":true,"accepted":{n},"started":{silent},"queued":{queued}}}"#))
}

#[cfg(test)]
mod tests {
    use super::{parse_body, too_soon, unsigned_extension_ping, Sender};

    #[test]
    fn chromium_pings_without_an_origin() {
        assert!(unsigned_extension_ping("ext=0.1.16&browser=chrome", Some("none")));
        // A program on this PC, a page's image, and a bare address typed by hand.
        assert!(!unsigned_extension_ping("ext=0.1.16", None));
        assert!(!unsigned_extension_ping("ext=0.1.16", Some("cross-site")));
        assert!(!unsigned_extension_ping("", Some("none")));
    }

    #[test]
    fn senders() {
        assert_eq!(Sender::from_origin(None), Sender::Local);
        assert_eq!(Sender::from_origin(Some("moz-extension://1234-abcd")), Sender::Extension);
        assert_eq!(Sender::from_origin(Some("chrome-extension://abcdef")), Sender::Extension);
        assert_eq!(Sender::from_origin(Some("https://www.example.com")), Sender::Page("example.com".into()));
        assert_eq!(Sender::from_origin(Some("null")), Sender::Page("a local page".into()));
        // No Origin: a page's <img> or link, told apart from curl and from a typed address.
        assert_eq!(Sender::of(None, Some("cross-site"), Some("https://example.com/x")), Sender::Page("example.com".into()));
        assert_eq!(Sender::of(None, Some("cross-site"), None), Sender::Page("a local page".into()));
        assert_eq!(Sender::of(None, Some("none"), None), Sender::Local);
        assert_eq!(Sender::of(None, None, None), Sender::Local);
        assert_eq!(Sender::of(Some("moz-extension://1"), Some("cross-site"), None), Sender::Extension);
    }

    #[test]
    fn pages_wait_between_requests() {
        assert!(!too_soon("throttle-test.example"));
        assert!(too_soon("throttle-test.example"));
        assert!(!too_soon("other-site.example"));
    }

    #[test]
    fn checksum_field() {
        let h = "a".repeat(64);
        let (urls, _, _, ck, _) = parse_body(&format!(r#"{{"urls":["https://x.org/a.zip"],"checksum":"{h}"}}"#));
        assert_eq!((urls.len(), ck.as_deref()), (1, Some(h.as_str())));
        // Not a hash, or more than one link: dropped.
        assert_eq!(parse_body(r#"{"urls":["https://x.org/a.zip"],"checksum":"nope"}"#).3, None);
        assert_eq!(parse_body(&format!(r#"{{"urls":["https://x.org/a","https://x.org/b"],"checksum":"{h}"}}"#)).3, None);
    }

    #[test]
    fn checksums_for_several_links() {
        let (a, b) = ("a".repeat(64), "b".repeat(40));
        let body = format!(
            r#"{{"urls":["https://x.org/a.zip","https://x.org/b.zip"],"checksums":{{"https://x.org/a.zip":"{a}","https://x.org/b.zip":"{b}","https://elsewhere.org/c.zip":"{a}","https://x.org/a.zip#bad":"zz"}}}}"#
        );
        let mut got = parse_body(&body).4;
        got.sort();
        assert_eq!(got, vec![("https://x.org/a.zip".to_string(), a), ("https://x.org/b.zip".to_string(), b)]);
    }
}

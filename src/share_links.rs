//! Share links from file-hosting sites, turned into the address of the file itself. Without
//! this, a pasted share link downloads the site's preview or warning page instead of the file.
//!
//! - Dropbox (`/s/…`, `/scl/fi/…`): `dl=1` asks for the file (a folder comes as a zip).
//! - SharePoint and work OneDrive (`<tenant>.sharepoint.com/:x:/…`): `download=1`.
//! - Google Drive: a large file stops at a "can't scan this file for viruses" page, whose
//!   download form holds the real link. The form's `confirm` and `uuid` can expire, so this runs
//!   again at every start, and the download keeps the link the user gave.
//! - Personal OneDrive (`1drv.ms`) is left out: Microsoft's address for anonymous share links
//!   has refused requests (401) since late 2024.

use crate::model::Headers;
use anyhow::{bail, Context, Result};
use reqwest::header::{HeaderMap, CONTENT_DISPOSITION, CONTENT_TYPE, RANGE};

/// Where Google Drive serves files.
pub const DRIVE_BASE: &str = "https://drive.usercontent.google.com";

/// Error texts, matched by the interface to show them translated (`widgets::error_kind`).
pub const DRIVE_QUOTA: &str = "Google Drive: download limit reached for this file";
pub const DRIVE_SIGN_IN: &str = "Google Drive: this file needs a sign-in";
const DRIVE_UNREADABLE: &str = "Google Drive: unreadable download page";

/// The address to fetch for `link`: the file behind a share link, or `link` itself.
pub async fn resolve(client: &reqwest::Client, link: &str, headers: &Headers) -> Result<String> {
    resolve_with(client, link, headers, DRIVE_BASE).await
}

/// `resolve`, with Google Drive's file server at `drive_base` (a local server in tests).
pub(crate) async fn resolve_with(client: &reqwest::Client, link: &str, headers: &Headers, drive_base: &str) -> Result<String> {
    if let Some(direct) = rewrite(link) {
        return Ok(direct);
    }
    let Some(id) = drive_id(link) else { return Ok(link.to_string()) };
    let mut start = format!("{drive_base}/download?id={id}&export=download");
    // Older shared files only answer with the key their link came with.
    if let Some(key) = drive_key(link) {
        start.push_str("&resourcekey=");
        start.push_str(&key);
    }
    let mut req = client.get(&start).header(RANGE, "bytes=0-0");
    for (k, v) in headers {
        req = req.header(k.as_str(), v.as_str());
    }
    let resp = req.send().await.context("connection failed")?;
    if resp.url().host_str().is_some_and(|h| h.starts_with("accounts.google.")) {
        bail!(DRIVE_SIGN_IN);
    }
    let status = resp.status();
    if !status.is_success() {
        bail!("server responded {status}");
    }
    // A small file, or one Drive has scanned: the file itself.
    if !is_web_page(resp.headers()) {
        return Ok(start);
    }
    let page_url = resp.url().clone();
    let body = read_capped(resp, 2 << 20).await?;
    drive_page_link(&body, &page_url)
}

/// Dropbox and SharePoint share links, rewritten to ask for the file. No request needed.
pub fn rewrite(link: &str) -> Option<String> {
    let mut u = url::Url::parse(link).ok()?;
    let host = u.host_str()?.to_ascii_lowercase();
    let path = u.path().to_string();
    let key = if (host == "dropbox.com" || host == "www.dropbox.com")
        && ["/s/", "/sh/", "/scl/fi/", "/scl/fo/"].iter().any(|p| path.starts_with(p))
    {
        "dl"
    } else if host.ends_with(".sharepoint.com") && path.starts_with("/:") {
        "download"
    } else {
        return None;
    };
    let keep: Vec<(String, String)> = u.query_pairs().filter(|(k, _)| k != key).map(|(k, v)| (k.into_owned(), v.into_owned())).collect();
    u.query_pairs_mut().clear().extend_pairs(keep).append_pair(key, "1");
    Some(u.to_string())
}

/// The file id in a Google Drive link (`/file/d/<id>/…`, `uc?id=<id>`, `open?id=<id>`).
fn drive_id(link: &str) -> Option<String> {
    let u = url::Url::parse(link).ok()?;
    let host = u.host_str()?.to_ascii_lowercase();
    if !matches!(host.as_str(), "drive.google.com" | "docs.google.com" | "drive.usercontent.google.com") {
        return None;
    }
    let segs: Vec<&str> = u.path_segments()?.collect();
    let from_path = (segs.first() == Some(&"file"))
        .then(|| segs.iter().position(|s| *s == "d").and_then(|i| segs.get(i + 1)).map(|s| s.to_string()))
        .flatten();
    let id = from_path.or_else(|| {
        matches!(u.path(), "/uc" | "/open" | "/download")
            .then(|| u.query_pairs().find(|(k, _)| k == "id").map(|(_, v)| v.into_owned()))
            .flatten()
    })?;
    (!id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')).then_some(id)
}

/// The `resourcekey` of a Google Drive link, if it has one.
fn drive_key(link: &str) -> Option<String> {
    let u = url::Url::parse(link).ok()?;
    let key = u.query_pairs().find(|(k, _)| k == "resourcekey")?.1.into_owned();
    (!key.is_empty() && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')).then_some(key)
}

/// Whether a response is a web page rather than a file: HTML, and not sent as an attachment.
pub fn is_web_page(headers: &HeaderMap) -> bool {
    let html = headers
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(|t| t.trim().to_ascii_lowercase())
        .is_some_and(|t| t.starts_with("text/html") || t.starts_with("application/xhtml+xml"));
    let attachment = headers
        .get(CONTENT_DISPOSITION)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|d| d.trim().to_ascii_lowercase().starts_with("attachment"));
    html && !attachment
}

async fn read_capped(mut resp: reqwest::Response, cap: usize) -> Result<String> {
    let mut out = Vec::new();
    while let Some(chunk) = resp.chunk().await.context("connection lost")? {
        out.extend_from_slice(&chunk);
        if out.len() >= cap {
            break;
        }
    }
    Ok(String::from_utf8_lossy(&out).into_owned())
}

/// The real link in Drive's warning page: its download form's address and fields. Drive's
/// other pages (download limit, sign-in) become their errors.
pub(crate) fn drive_page_link(html: &str, page: &url::Url) -> Result<String> {
    // ASCII lower-casing keeps every byte where it was, so positions carry over to `html`.
    let lower = html.to_ascii_lowercase();
    let mut from = 0;
    while let Some(i) = lower[from..].find("<form") {
        let start = from + i;
        let tag_end = lower[start..].find('>').map_or(lower.len(), |e| start + e);
        let tag = &html[start..tag_end];
        let action = attr(tag, "action").map(|a| unescape(&a)).unwrap_or_default();
        let is_download = attr(tag, "id").is_some_and(|id| id == "download-form") || action.contains("/download");
        if !is_download {
            from = tag_end;
            continue;
        }
        let end = lower[tag_end..].find("</form").map_or(lower.len(), |e| tag_end + e);
        let mut fields = Vec::new();
        let mut pos = tag_end;
        while let Some(j) = lower[pos..end].find("<input") {
            let s = pos + j;
            let e = lower[s..end].find('>').map_or(end, |x| s + x);
            if let Some(name) = attr(&html[s..e], "name") {
                fields.push((unescape(&name), unescape(&attr(&html[s..e], "value").unwrap_or_default())));
            }
            pos = e;
        }
        if !fields.iter().any(|(k, _)| k == "id") {
            break;
        }
        let mut target = page.join(&action).context(DRIVE_UNREADABLE)?;
        target.query_pairs_mut().clear().extend_pairs(fields);
        return Ok(target.to_string());
    }
    if lower.contains("too many users have viewed or downloaded") || lower.contains("quota exceeded") {
        bail!(DRIVE_QUOTA);
    }
    if lower.contains("accounts.google.com/servicelogin") || lower.contains("you need access") {
        bail!(DRIVE_SIGN_IN);
    }
    bail!(DRIVE_UNREADABLE)
}

/// An attribute's value in one HTML tag (quoted or not); the name must start a word.
fn attr(tag: &str, name: &str) -> Option<String> {
    let lower = tag.to_ascii_lowercase();
    let pat = format!("{name}=");
    let mut from = 0;
    while let Some(i) = lower[from..].find(&pat) {
        let at = from + i;
        from = at + pat.len();
        if at == 0 || !lower.as_bytes()[at - 1].is_ascii_whitespace() {
            continue;
        }
        let rest = &tag[from..];
        let value = match rest.chars().next() {
            Some(q @ ('"' | '\'')) => rest[1..].split(q).next().unwrap_or(""),
            _ => rest.split(|c: char| c.is_whitespace() || c == '/').next().unwrap_or(""),
        };
        return Some(value.to_string());
    }
    None
}

fn unescape(s: &str) -> String {
    s.replace("&quot;", "\"").replace("&#39;", "'").replace("&#x27;", "'").replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dropbox_and_sharepoint() {
        assert_eq!(rewrite("https://www.dropbox.com/s/abc/file.zip?dl=0").as_deref(), Some("https://www.dropbox.com/s/abc/file.zip?dl=1"));
        assert_eq!(
            rewrite("https://www.dropbox.com/scl/fi/xyz/a.iso?rlkey=k1&dl=0").as_deref(),
            Some("https://www.dropbox.com/scl/fi/xyz/a.iso?rlkey=k1&dl=1")
        );
        assert_eq!(rewrite("https://dropbox.com/s/abc/file.zip").as_deref(), Some("https://dropbox.com/s/abc/file.zip?dl=1"));
        assert_eq!(
            rewrite("https://contoso.sharepoint.com/:u:/g/personal/x/EaBc?e=1").as_deref(),
            Some("https://contoso.sharepoint.com/:u:/g/personal/x/EaBc?e=1&download=1")
        );
        // Not share links.
        assert_eq!(rewrite("https://www.dropbox.com/home"), None);
        assert_eq!(rewrite("https://example.com/s/abc?dl=0"), None);
        assert_eq!(rewrite("https://contoso.sharepoint.com/sites/team"), None);
    }

    #[test]
    fn drive_ids() {
        assert_eq!(drive_id("https://drive.google.com/file/d/1AbC-d_E/view?usp=sharing").as_deref(), Some("1AbC-d_E"));
        assert_eq!(drive_id("https://drive.google.com/file/u/0/d/1AbC/view").as_deref(), Some("1AbC"));
        assert_eq!(drive_id("https://drive.google.com/uc?export=download&id=1AbC").as_deref(), Some("1AbC"));
        assert_eq!(drive_id("https://drive.google.com/open?id=1AbC").as_deref(), Some("1AbC"));
        assert_eq!(drive_id("https://docs.google.com/uc?id=1AbC").as_deref(), Some("1AbC"));
        assert_eq!(drive_id("https://docs.google.com/document/d/1AbC/edit"), None);
        assert_eq!(drive_id("https://drive.google.com/drive/folders/1AbC"), None);
        assert_eq!(drive_id("https://example.com/file/d/1AbC/view"), None);
        assert_eq!(drive_id("https://drive.google.com/uc?id=bad%20id"), None);
    }

    #[test]
    fn drive_warning_page() {
        let page = url::Url::parse("https://drive.usercontent.google.com/download?id=1AbC&export=download").unwrap();
        let html = r#"<html><body><p>Google Drive can't scan this file for viruses.</p>
            <form id="download-form" action="https://drive.usercontent.google.com/download" method="get">
            <input type="submit" id="uc-download-link" class="goog-inline-block" value="Download anyway">
            <input type="hidden" name="id" value="1AbC"><input type="hidden" name="export" value="download">
            <input type="hidden" name="confirm" value="t"><input type="hidden" name="uuid" value="u-1&amp;2">
            </form></body></html>"#;
        assert_eq!(
            drive_page_link(html, &page).unwrap(),
            "https://drive.usercontent.google.com/download?id=1AbC&export=download&confirm=t&uuid=u-1%262"
        );
        // A relative action, single quotes.
        let rel = "<FORM ID='download-form' ACTION='/download'><input type=hidden name=id value=9Z></FORM>";
        assert_eq!(drive_page_link(rel, &page).unwrap(), "https://drive.usercontent.google.com/download?id=9Z");
        let quota = "<title>Google Drive - Quota exceeded</title>Too many users have viewed or downloaded this file recently.";
        assert_eq!(drive_page_link(quota, &page).unwrap_err().to_string(), DRIVE_QUOTA);
        assert_eq!(drive_page_link("<html>something else</html>", &page).unwrap_err().to_string(), DRIVE_UNREADABLE);
        // A search form doesn't count as the download form.
        let other = r#"<form action="/search"><input name="q"></form>"#;
        assert!(drive_page_link(other, &page).is_err());
    }

    #[test]
    fn web_pages() {
        let mut h = HeaderMap::new();
        h.insert(CONTENT_TYPE, "text/html; charset=utf-8".parse().unwrap());
        assert!(is_web_page(&h));
        h.insert(CONTENT_DISPOSITION, "attachment; filename=\"a.html\"".parse().unwrap());
        assert!(!is_web_page(&h));
        let mut f = HeaderMap::new();
        f.insert(CONTENT_TYPE, "application/zip".parse().unwrap());
        assert!(!is_web_page(&f));
        assert!(!is_web_page(&HeaderMap::new()));
    }
}

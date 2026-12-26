//! "Copy problem report": what is worth pasting into an issue about a failed download, with the
//! private parts taken out. It is written in English whatever the app's language.

use crate::engine::LogEntry;
use crate::model::{DownloadRecord, Status};

/// Links keep their site and file name only: no login, no folders, no query.
fn short_link(link: &str) -> String {
    let Some((scheme, rest)) = link.split_once("://") else { return link.to_string() };
    let end = rest.find(['?', '#']).unwrap_or(rest.len());
    let (authority, path) = rest[..end].split_once('/').unwrap_or((&rest[..end], ""));
    let host = authority.rsplit('@').next().unwrap_or(authority);
    let path = path.trim_end_matches('/');
    match path.rsplit_once('/') {
        Some((_, name)) => format!("{scheme}://{host}/…/{name}"),
        None if path.is_empty() => format!("{scheme}://{host}"),
        None => format!("{scheme}://{host}/{path}"),
    }
}

/// Shortens every link in `text` and replaces the user's own folder, which holds their name.
fn scrub(text: &str, home: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find("://") {
        let start = rest[..at].rfind(|c: char| !c.is_ascii_alphabetic()).map_or(0, |i| i + rest[i..].chars().next().map_or(1, char::len_utf8));
        let end = rest[at..].find(|c: char| c.is_whitespace() || matches!(c, '"' | '<' | '>')).map_or(rest.len(), |i| at + i);
        let link = &rest[start..end];
        // A closing bracket or comma after a link belongs to the sentence around it.
        let trimmed = link.trim_end_matches([')', ',', '.', ';', ':']);
        out.push_str(&rest[..start]);
        out.push_str(&short_link(trimmed));
        // Closing brackets that pair with ones inside the link go with it.
        let mut own = trimmed.matches('(').count().saturating_sub(trimmed.matches(')').count());
        out.extend(link[trimmed.len()..].chars().filter(|c| {
            let keep = *c != ')' || own == 0;
            own = own.saturating_sub(usize::from(*c == ')'));
            keep
        }));
        rest = &rest[end..];
    }
    out.push_str(rest);
    if home.len() > 3 {
        for form in [home.to_string(), home.replace('\\', "/"), home.replace('\\', "\\\\")] {
            // ASCII lower-casing keeps every byte where it was, so the positions still fit.
            let needle = form.to_ascii_lowercase();
            while let Some(i) = out.to_ascii_lowercase().find(&needle) {
                out.replace_range(i..i + needle.len(), "%USERPROFILE%");
            }
        }
    }
    out
}

pub fn problem_report(rec: &DownloadRecord, downloaded: u64, log: &[(i64, LogEntry)], windows: &str, home: &str) -> String {
    let status = match &rec.status {
        Status::Failed(e) => format!("Failed: {e}"),
        other => format!("{other:?}"),
    };
    let size = rec.total_size.map_or_else(|| "unknown".into(), |s| s.to_string());
    let mut text = format!(
        "Downtrail {} on {windows}\nFile: {}\nLink: {}\nStatus: {status}\nBytes: {downloaded} of {size}\nResumable: {}, connections: {}\n",
        env!("CARGO_PKG_VERSION"),
        rec.file_name,
        rec.url,
        if rec.resumable { "yes" } else { "no" },
        rec.connections,
    );
    if log.is_empty() {
        text.push_str("Log: nothing since Downtrail started\n");
    } else {
        text.push_str("Log:\n");
        for (t, e) in log {
            let time = chrono::DateTime::from_timestamp(*t, 0).map(|d| d.with_timezone(&chrono::Local).format("%H:%M:%S").to_string()).unwrap_or_default();
            text.push_str(&format!("  {time} {e:?}\n"));
        }
    }
    scrub(&text, home)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_lose_logins_folders_and_queries() {
        assert_eq!(short_link("https://me:secret@example.com:8443/a/token123/file.zip?key=abc#x"), "https://example.com:8443/…/file.zip");
        assert_eq!(short_link("https://example.com/file.zip"), "https://example.com/file.zip");
        assert_eq!(short_link("ftp://example.com"), "ftp://example.com");
    }

    #[test]
    fn scrubs_links_inside_sentences_and_the_home_folder() {
        let text = "error sending request for url (https://h.example/d/f.bin?sig=SECRET&x=(1)).\nsaved to c:\\users\\sam\\Downloads\\f.bin and C:/Users/Sam/x";
        let out = scrub(text, "C:\\Users\\Sam");
        assert!(!out.contains("SECRET") && !out.to_lowercase().contains("sam"), "{out}");
        assert!(out.contains("url (https://h.example/…/f.bin)."), "{out}");
        assert!(out.contains("%USERPROFILE%\\Downloads\\f.bin"), "{out}");
    }
}

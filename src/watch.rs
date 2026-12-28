//! "Watch for new versions" for files downloaded from GitHub releases: asks GitHub for the
//! repository's latest release and finds the file that takes this one's place.

use crate::model::Newer;
use std::time::Duration;

/// The numbers in a tag or file name ("v1.12.0-rc2" → [1, 12, 0, 2]).
fn numbers(s: &str) -> Vec<u64> {
    s.split(|c: char| !c.is_ascii_digit()).filter_map(|p| p.parse().ok()).collect()
}

/// A tag cut into its version and what marks it as a pre-release ("v1.5.0-rc1" → "v1.5.0-", "rc1").
fn split_pre(tag: &str) -> (&str, &str) {
    let lower = tag.to_ascii_lowercase();
    let from = lower.find(|c: char| c.is_ascii_digit()).unwrap_or(0);
    let at = ["alpha", "beta", "rc", "pre", "dev"].iter().filter_map(|m| lower[from..].find(m)).min();
    tag.split_at(at.map_or(tag.len(), |i| from + i))
}

/// Whether release `latest` comes after `current`. By their numbers, so that someone who took
/// a pre-release isn't offered an older full release, but is offered the full release of the
/// same version; tags without numbers only have to differ.
pub fn is_newer(latest: &str, current: &str) -> bool {
    let ((l, l_pre), (c, c_pre)) = (split_pre(latest), split_pre(current));
    let (ln, cn) = (numbers(l), numbers(c));
    if ln.is_empty() || cn.is_empty() {
        return latest != current;
    }
    match ln.cmp(&cn) {
        std::cmp::Ordering::Equal => match (l_pre.is_empty(), c_pre.is_empty()) {
            (true, false) => true,
            (false, false) => numbers(l_pre) > numbers(c_pre),
            _ => false,
        },
        order => order.is_gt(),
    }
}

/// `name` with `old` swapped for `new` where it stands alone: a "6" that is a version isn't
/// the 6 inside "x64".
fn replace_version(name: &str, old: &str, new: &str) -> String {
    let digit = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
    let (mut out, mut from) = (String::new(), 0);
    for (at, _) in name.match_indices(old) {
        let inside = (old.starts_with(|c: char| c.is_ascii_digit()) && digit(name[..at].chars().last()))
            || (old.ends_with(|c: char| c.is_ascii_digit()) && digit(name[at + old.len()..].chars().next()));
        if !inside {
            out.push_str(&name[from..at]);
            out.push_str(new);
            from = at + old.len();
        }
    }
    out.push_str(&name[from..]);
    out
}

/// The asset that takes `old_name`'s place: the same name with the new version in it, or the
/// same name where the name carries no version.
pub fn successor<'a>(old_name: &str, old_tag: &str, new_tag: &str, names: &[&'a str]) -> Option<&'a str> {
    let bare = |t: &str| t.trim_start_matches(|c: char| !c.is_ascii_digit()).to_string();
    let renamed = [(old_tag.to_string(), new_tag.to_string()), (bare(old_tag), bare(new_tag))]
        .into_iter()
        .filter(|(o, _)| !o.is_empty() && old_name.contains(o.as_str()))
        .map(|(o, n)| replace_version(old_name, &o, &n));
    renamed.chain(std::iter::once(old_name.to_string())).find_map(|want| names.iter().copied().find(|n| *n == want))
}

/// Whether a link is a GitHub release asset, the only kind that can be watched.
pub fn can_watch(url: &str) -> bool {
    url::Url::parse(url).ok().and_then(|u| crate::checksum::github_asset(&u)).is_some()
}

/// The newer version of the release asset at `url`, if its repository has released one.
/// Err: GitHub couldn't be asked (try again later). `api_base` is GitHub's API.
pub async fn check(client: &reqwest::Client, url: &str, api_base: &str) -> Result<Option<Newer>, ()> {
    let Some((owner, repo, tag, name)) = url::Url::parse(url).ok().and_then(|u| crate::checksum::github_asset(&u)) else { return Ok(None) };
    let req = client
        .get(format!("{api_base}/repos/{owner}/{repo}/releases/latest"))
        .header("User-Agent", concat!("Downtrail/", env!("CARGO_PKG_VERSION")))
        .header("Accept", "application/vnd.github+json");
    let resp = tokio::time::timeout(Duration::from_secs(15), req.send()).await.map_err(drop)?.map_err(drop)?;
    // No full release to offer (only pre-releases, or none left): an answer, not a failure.
    if resp.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(None);
    }
    if !resp.status().is_success() {
        return Err(());
    }
    let text = resp.text().await.map_err(drop)?;
    let v: serde_json::Value = serde_json::from_str(&text).map_err(drop)?;
    Ok(newer_in(&v, &tag, &name))
}

/// What the "latest release" answer offers in place of `name` from release `tag`.
fn newer_in(release: &serde_json::Value, tag: &str, name: &str) -> Option<Newer> {
    let latest = release.get("tag_name")?.as_str()?;
    if !is_newer(latest, tag) {
        return None;
    }
    let assets: Vec<(&str, &str)> = release
        .get("assets")?
        .as_array()?
        .iter()
        .filter_map(|a| Some((a.get("name")?.as_str()?, a.get("browser_download_url")?.as_str()?)))
        .collect();
    let names: Vec<&str> = assets.iter().map(|a| a.0).collect();
    let found = successor(name, tag, latest, &names)?;
    let url = assets.iter().find(|a| a.0 == found)?.1;
    // Only a release asset on GitHub is offered, whatever the answer says.
    can_watch(url).then(|| Newer { tag: latest.to_string(), name: found.to_string(), url: url.to_string() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newer_tags() {
        assert!(is_newer("v1.10.0", "v1.9.3"));
        assert!(!is_newer("v1.9.3", "v1.10.0"));
        assert!(!is_newer("v2.0.0", "v2.0.0"));
        assert!(!is_newer("v1.4.0", "v1.5.0-rc1"));
        assert!(is_newer("v1.5.0", "v1.5.0-rc1"));
        assert!(is_newer("v1.5.0-rc2", "v1.5.0-rc1"));
        assert!(!is_newer("v1.5.0-rc1", "v1.5.0"));
        assert!(is_newer("nightly-b", "nightly-a"));
    }

    #[test]
    fn the_file_that_takes_its_place() {
        let names = ["app-1.3.0-arm64.zip", "app-1.3.0-x64.zip", "setup.exe"];
        assert_eq!(successor("app-1.2.0-x64.zip", "v1.2.0", "v1.3.0", &names), Some("app-1.3.0-x64.zip"));
        assert_eq!(successor("setup.exe", "v1.2.0", "v1.3.0", &names), Some("setup.exe"));
        assert_eq!(successor("app-1.2.0-x86.zip", "v1.2.0", "v1.3.0", &names), None);
    }

    #[test]
    fn reads_the_latest_release() {
        let v = serde_json::json!({"tag_name": "v2", "assets": [{"name": "a-2.zip", "browser_download_url": "https://github.com/o/r/releases/download/v2/a-2.zip"}]});
        assert_eq!(newer_in(&v, "v1", "a-1.zip").map(|n| n.name), Some("a-2.zip".to_string()));
        assert!(newer_in(&v, "v2", "a-2.zip").is_none());
        let elsewhere = serde_json::json!({"tag_name": "v2", "assets": [{"name": "a-2.zip", "browser_download_url": "https://example.com/a-2.zip"}]});
        assert!(newer_in(&elsewhere, "v1", "a-1.zip").is_none());
    }
}

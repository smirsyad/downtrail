//! The video pack: three programs Downtrail can use for video sites, each run on its own (so
//! Downtrail's MIT licence is unaffected) and never bundled. Off until the user turns it on in
//! Settings → Video; then they are downloaded from their official GitHub releases, each checked
//! against the SHA-256 its release publishes. A copy the user already has (their own setting, or
//! on the PATH) is used instead, and nothing is downloaded for it.

use anyhow::{anyhow, bail, Context, Result};
use futures_util::StreamExt;
use sha2::Digest;
use std::path::{Path, PathBuf};
use tokio_util::sync::CancellationToken;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Tool {
    /// Finds the video on a site and downloads it.
    YtDlp,
    /// Joins video and audio, and changes the file type.
    Ffmpeg,
    /// The JavaScript runtime YouTube's challenges need.
    Deno,
}

pub const ALL: [Tool; 3] = [Tool::YtDlp, Tool::Ffmpeg, Tool::Deno];

const UA: &str = concat!("Downtrail/", env!("CARGO_PKG_VERSION"));

impl Tool {
    pub fn name(self) -> &'static str {
        match self {
            Tool::YtDlp => "yt-dlp",
            Tool::Ffmpeg => "ffmpeg",
            Tool::Deno => "Deno",
        }
    }
    fn dir_name(self) -> &'static str {
        match self {
            Tool::YtDlp => "yt-dlp",
            Tool::Ffmpeg => "ffmpeg",
            Tool::Deno => "deno",
        }
    }
    fn exe(self) -> &'static str {
        match self {
            Tool::YtDlp => "yt-dlp.exe",
            Tool::Ffmpeg => "ffmpeg.exe",
            Tool::Deno => "deno.exe",
        }
    }
    pub fn licence(self) -> &'static str {
        match self {
            Tool::YtDlp => "Unlicense",
            Tool::Ffmpeg => "LGPL 2.1 or later",
            Tool::Deno => "MIT",
        }
    }
    /// Where its source is.
    pub fn source(self) -> &'static str {
        match self {
            Tool::YtDlp => "https://github.com/yt-dlp/yt-dlp",
            Tool::Ffmpeg => "https://github.com/BtbN/FFmpeg-Builds",
            Tool::Deno => "https://github.com/denoland/deno",
        }
    }
    /// What it does, in a few words.
    pub fn purpose_key(self) -> &'static str {
        match self {
            Tool::YtDlp => "vid.tool_ytdlp",
            Tool::Ffmpeg => "vid.tool_ffmpeg",
            Tool::Deno => "vid.tool_deno",
        }
    }
    /// The download's size in megabytes, as measured on 2026-12-20 (it varies a little by release).
    pub fn approx_mb(self) -> u32 {
        match self {
            Tool::YtDlp => 24,
            Tool::Ffmpeg => 81,
            Tool::Deno => 44,
        }
    }
    fn zip_url(self) -> &'static str {
        match self {
            Tool::YtDlp => "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp_win.zip",
            // The LGPL build with shared libraries (a small exe and DLLs): about half the size of
            // the static one.
            Tool::Ffmpeg => "https://github.com/BtbN/FFmpeg-Builds/releases/download/latest/ffmpeg-n8.1-latest-win64-lgpl-shared-8.1.zip",
            Tool::Deno => "https://github.com/denoland/deno/releases/latest/download/deno-x86_64-pc-windows-msvc.zip",
        }
    }
    fn sums_url(self) -> &'static str {
        match self {
            Tool::YtDlp => "https://github.com/yt-dlp/yt-dlp/releases/latest/download/SHA2-256SUMS",
            Tool::Ffmpeg => "https://github.com/BtbN/FFmpeg-Builds/releases/download/latest/checksums.sha256",
            Tool::Deno => "https://github.com/denoland/deno/releases/latest/download/deno-x86_64-pc-windows-msvc.zip.sha256sum",
        }
    }
}

/// Where the downloaded programs live: not the roaming data folder (large, machine specific).
pub fn tools_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("BYTERUSH_DATA_DIR") {
        return PathBuf::from(dir).join("tools");
    }
    directories::ProjectDirs::from("app", "Downtrail", "Downtrail")
        .map(|p| p.data_local_dir().join("tools"))
        .unwrap_or_else(|| PathBuf::from("tools"))
}

/// A program Downtrail can run, and where it came from.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub path: PathBuf,
    pub how: Source,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// Downloaded by Downtrail into its tools folder.
    Downloaded,
    /// A file the user chose in Settings.
    Chosen,
    /// Found on the PATH (winget, Scoop, or installed by hand).
    OnPath,
}

fn downloaded(tool: Tool) -> Option<PathBuf> {
    let p = tools_dir().join(tool.dir_name()).join(tool.exe());
    p.is_file().then_some(p)
}

fn on_path(tool: Tool) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path).map(|d| d.join(tool.exe())).find(|p| p.is_file())
}

/// The program to use: the user's own file from Settings, else Downtrail's download, else one on
/// the PATH.
pub fn locate(tool: Tool, chosen: &str) -> Option<Found> {
    let chosen = chosen.trim();
    if !chosen.is_empty() {
        let p = PathBuf::from(chosen);
        return p.is_file().then_some(Found { path: p, how: Source::Chosen });
    }
    downloaded(tool)
        .map(|path| Found { path, how: Source::Downloaded })
        .or_else(|| on_path(tool).map(|path| Found { path, how: Source::OnPath }))
}

/// Whether Downtrail has downloaded this program (and so may delete it).
pub fn has_download(tool: Tool) -> bool {
    downloaded(tool).is_some()
}

/// The first line a program prints for its version flag, run with no window and a time limit.
pub fn version(path: &Path, tool: Tool) -> Option<String> {
    let arg = match tool {
        Tool::Ffmpeg => "-version",
        _ => "--version",
    };
    let mut cmd = std::process::Command::new(path);
    cmd.arg(arg).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null());
    no_window(&mut cmd);
    let mut child = cmd.spawn().ok()?;
    let out = child.stdout.take()?;
    let reader = std::thread::spawn(move || {
        let mut s = String::new();
        let mut out = out;
        let _ = std::io::Read::read_to_string(&mut out, &mut s);
        s
    });
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if std::time::Instant::now() < deadline => std::thread::sleep(std::time::Duration::from_millis(50)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                break;
            }
        }
    }
    let text = reader.join().ok()?;
    let line = text.lines().map(str::trim).find(|l| !l.is_empty())?;
    // "ffmpeg version n8.1-… Copyright…" → "n8.1-…"; "deno 2.1.4 (…)" → "2.1.4".
    let words: Vec<&str> = line.split_whitespace().collect();
    Some(match tool {
        Tool::Ffmpeg => words.get(2).copied().unwrap_or(line).to_string(),
        Tool::Deno => words.get(1).copied().unwrap_or(line).to_string(),
        Tool::YtDlp => line.to_string(),
    })
}

/// Runs without a console window.
pub fn no_window(cmd: &mut std::process::Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    #[cfg(not(windows))]
    let _ = cmd;
}

/// The hash a release published for `file`: "hash  file", "hash *file", or the PowerShell form
/// ("Hash : …") some releases use.
pub fn published_hash(sums: &str, file: &str) -> Option<String> {
    let is_hex = |h: &str| h.len() == 64 && h.chars().all(|c| c.is_ascii_hexdigit());
    for line in sums.lines() {
        let l = line.trim();
        if let Some((hash, name)) = l.split_once(char::is_whitespace) {
            if is_hex(hash) && name.trim().trim_start_matches('*') == file {
                return Some(hash.to_ascii_lowercase());
            }
        }
    }
    // One hash for the one file: "Hash : ABC…".
    sums.lines().find_map(|l| {
        let (k, v) = l.split_once(':')?;
        (k.trim().eq_ignore_ascii_case("hash") && is_hex(v.trim())).then(|| v.trim().to_ascii_lowercase())
    })
}

async fn get_text(client: &reqwest::Client, url: &str) -> Result<String> {
    let resp = client.get(url).header("User-Agent", UA).send().await.context("cannot reach the download site")?;
    if !resp.status().is_success() {
        bail!("server responded {}", resp.status());
    }
    resp.text().await.context("connection lost")
}

/// Downloads and installs one program, reporting (bytes so far, total). The file is checked
/// against the SHA-256 its release publishes; a mismatch deletes it and fails.
pub async fn install(client: &reqwest::Client, tool: Tool, token: &CancellationToken, progress: impl Fn(u64, Option<u64>)) -> Result<()> {
    let base = tools_dir();
    std::fs::create_dir_all(&base).with_context(|| format!("cannot create {}", base.display()))?;
    let sums = tokio::select! { s = get_text(client, tool.sums_url()) => s?, _ = token.cancelled() => bail!("cancelled") };
    let (zip_url, expected) = pick_build(tool, &sums).ok_or_else(|| anyhow!("the release publishes no checksum for {}", tool.name()))?;

    let part = base.join(format!("{}.zip.part", tool.dir_name()));
    let resp = tokio::select! {
        r = client.get(&zip_url).header("User-Agent", UA).send() => r.context("cannot reach the download site")?,
        _ = token.cancelled() => bail!("cancelled"),
    };
    if !resp.status().is_success() {
        bail!("server responded {}", resp.status());
    }
    let total = resp.content_length();
    let mut file = std::fs::File::create(&part).with_context(|| format!("cannot create {}", part.display()))?;
    let mut hasher = sha2::Sha256::new();
    let mut done = 0u64;
    let mut stream = resp.bytes_stream();
    let fetched: Result<()> = async {
        loop {
            let next = tokio::select! { c = stream.next() => c, _ = token.cancelled() => bail!("cancelled") };
            let Some(chunk) = next else { break };
            let chunk = chunk.context("connection lost")?;
            hasher.update(&chunk);
            std::io::Write::write_all(&mut file, &chunk).context("disk write failed")?;
            done += chunk.len() as u64;
            progress(done, total);
        }
        Ok(())
    }
    .await;
    drop(file);
    if let Err(e) = fetched {
        let _ = std::fs::remove_file(&part);
        return Err(e);
    }
    let got: String = hasher.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if got != expected {
        let _ = std::fs::remove_file(&part);
        bail!("the download of {} doesn't match its published checksum, so it was deleted", tool.name());
    }

    // Unpack beside the final place, then swap in.
    let fresh = base.join(format!("{}.new", tool.dir_name()));
    let _ = std::fs::remove_dir_all(&fresh);
    let unpacked = {
        let (part, fresh) = (part.clone(), fresh.clone());
        tokio::task::spawn_blocking(move || unpack(tool, &part, &fresh)).await.map_err(|e| anyhow!("unpacking stopped: {e}"))?
    };
    let _ = std::fs::remove_file(&part);
    if let Err(e) = unpacked {
        let _ = std::fs::remove_dir_all(&fresh);
        return Err(e);
    }
    let dest = base.join(tool.dir_name());
    swap_in(&fresh, &dest).with_context(|| format!("cannot move {} into place", tool.name()))?;
    // Remember which build this is, to tell later whether a newer one is out.
    let _ = std::fs::write(dest.join(".sha256"), &expected);
    Ok(())
}

/// Puts the folder `fresh` where `dest` is. The old one is moved aside first, never deleted in
/// place: a program still running from it makes the move fail and leaves it whole.
fn swap_in(fresh: &Path, dest: &Path) -> Result<()> {
    let old = dest.with_extension("old");
    let _ = std::fs::remove_dir_all(&old);
    if dest.exists() {
        std::fs::rename(dest, &old).context("it is in use")?;
    }
    if let Err(e) = std::fs::rename(fresh, dest) {
        let _ = std::fs::rename(&old, dest);
        return Err(e.into());
    }
    let _ = std::fs::remove_dir_all(&old);
    Ok(())
}

fn unpack(tool: Tool, zip_path: &Path, dest: &Path) -> Result<()> {
    let mut archive = zip::ZipArchive::new(std::io::BufReader::new(std::fs::File::open(zip_path)?)).context("the download isn't a readable zip file")?;
    std::fs::create_dir_all(dest)?;
    let mut wrote_exe = false;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).context("damaged zip entry")?;
        let Some(rel) = entry.enclosed_name() else { continue };
        if entry.is_dir() {
            continue;
        }
        // ffmpeg: only bin\ (ffmpeg.exe and its DLLs), flattened.
        let rel_path: PathBuf = match tool {
            Tool::Ffmpeg => {
                let comps: Vec<_> = rel.components().collect();
                let in_bin = comps.len() >= 2 && comps[comps.len() - 2].as_os_str().eq_ignore_ascii_case("bin");
                let name = rel.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
                if !in_bin || name == "ffplay.exe" || name == "ffprobe.exe" {
                    continue;
                }
                PathBuf::from(rel.file_name().unwrap())
            }
            _ => rel.to_path_buf(),
        };
        let out = dest.join(&rel_path);
        if let Some(parent) = out.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut w = std::fs::File::create(&out).with_context(|| format!("cannot create {}", out.display()))?;
        std::io::copy(&mut entry, &mut w).with_context(|| format!("cannot unpack {}", out.display()))?;
        if rel_path.file_name().is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case(tool.exe())) {
            wrote_exe = true;
        }
    }
    if !wrote_exe {
        bail!("{} wasn't in the download", tool.exe());
    }
    Ok(())
}

/// ffmpeg's release is rebuilt every day, so a new one is only worth offering once the copy
/// here has this much age.
const FFMPEG_STALE: std::time::Duration = std::time::Duration::from_secs(30 * 24 * 3600);

/// A newer build of a downloaded program is out: the published hash of its zip differs from
/// the one installed.
pub async fn update_available(client: &reqwest::Client, tool: Tool) -> Result<bool> {
    let marker = tools_dir().join(tool.dir_name()).join(".sha256");
    let installed = std::fs::read_to_string(&marker).unwrap_or_default();
    if installed.trim().is_empty() {
        return Ok(false);
    }
    if tool == Tool::Ffmpeg {
        let age = std::fs::metadata(&marker).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok());
        if age.is_some_and(|a| a < FFMPEG_STALE) {
            return Ok(false);
        }
    }
    let sums = get_text(client, tool.sums_url()).await?;
    let (_, latest) = pick_build(tool, &sums).ok_or_else(|| anyhow!("no checksum published"))?;
    Ok(latest != installed.trim())
}

/// The zip to fetch and its published hash. ffmpeg's address names a release series, which is
/// dropped from the download page in time; the newest build is taken then.
fn pick_build(tool: Tool, sums: &str) -> Option<(String, String)> {
    let url = tool.zip_url();
    let (folder, name) = url.rsplit_once('/')?;
    if let Some(hash) = published_hash(sums, name) {
        // A one-line "Hash : …" file has no names, so it can only be for the usual zip.
        return Some((url.to_string(), hash));
    }
    if tool != Tool::Ffmpeg {
        return None;
    }
    let fallback = "ffmpeg-master-latest-win64-lgpl-shared.zip";
    published_hash(sums, fallback).map(|hash| (format!("{folder}/{fallback}"), hash))
}

/// Deletes the programs Downtrail downloaded (never a copy of the user's own).
pub fn remove_downloaded() -> Result<()> {
    let base = tools_dir();
    for tool in ALL {
        let dir = base.join(tool.dir_name());
        if dir.exists() {
            std::fs::remove_dir_all(&dir).with_context(|| format!("cannot delete {}", dir.display()))?;
        }
    }
    // Leftovers of an interrupted download.
    if let Ok(rd) = std::fs::read_dir(&base) {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if n.ends_with(".zip.part") {
                let _ = std::fs::remove_file(e.path());
            } else if n.ends_with(".new") || n.ends_with(".old") {
                let _ = std::fs::remove_dir_all(e.path());
            }
        }
    }
    let _ = std::fs::remove_dir(&base);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn published_hashes_are_read_in_each_release_format() {
        let h = "a".repeat(64);
        let g = "b".repeat(64);
        let sums = format!("{h}  other.zip\n{g} *yt-dlp_win.zip\n");
        assert_eq!(published_hash(&sums, "yt-dlp_win.zip"), Some(g.clone()));
        assert_eq!(published_hash(&sums, "missing.zip"), None);
        let ps = format!("\nAlgorithm : SHA256\nHash      : {}\nPath      : C:\\x\n", g.to_uppercase());
        assert_eq!(published_hash(&ps, "deno.zip"), Some(g));
    }

    #[test]
    fn ffmpeg_falls_back_to_the_newest_build_when_its_series_is_gone() {
        let (a, b) = ("a".repeat(64), "b".repeat(64));
        let both = format!("{a}  ffmpeg-n8.1-latest-win64-lgpl-shared-8.1.zip\n{b}  ffmpeg-master-latest-win64-lgpl-shared.zip\n");
        let (url, hash) = pick_build(Tool::Ffmpeg, &both).unwrap();
        assert!(url.ends_with("/ffmpeg-n8.1-latest-win64-lgpl-shared-8.1.zip") && hash == a);
        let newer = format!("{b}  ffmpeg-master-latest-win64-lgpl-shared.zip\n");
        let (url, hash) = pick_build(Tool::Ffmpeg, &newer).unwrap();
        assert!(url.ends_with("/latest/ffmpeg-master-latest-win64-lgpl-shared.zip") && hash == b);
        assert!(pick_build(Tool::YtDlp, &newer).is_none());
    }

    #[test]
    fn a_chosen_file_wins_and_a_missing_one_means_none() {
        let dir = std::env::temp_dir().join(format!("downtrail-tools-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("my-yt-dlp.exe");
        std::fs::write(&f, b"x").unwrap();
        let found = locate(Tool::YtDlp, &f.display().to_string()).unwrap();
        assert_eq!((found.path.clone(), found.how), (f.clone(), Source::Chosen));
        assert!(locate(Tool::YtDlp, &dir.join("nope.exe").display().to_string()).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(windows)]
    #[test]
    fn a_folder_in_use_is_left_whole() {
        let dir = std::env::temp_dir().join(format!("downtrail-swap-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (dest, fresh) = (dir.join("yt-dlp"), dir.join("yt-dlp.new"));
        std::fs::create_dir_all(&dest).unwrap();
        std::fs::create_dir_all(&fresh).unwrap();
        std::fs::write(dest.join("a"), b"old").unwrap();
        std::fs::write(fresh.join("a"), b"new").unwrap();
        let held = std::fs::File::open(dest.join("a")).unwrap();
        assert!(swap_in(&fresh, &dest).is_err());
        assert_eq!(std::fs::read(dest.join("a")).unwrap(), b"old");
        drop(held);
        swap_in(&fresh, &dest).unwrap();
        assert_eq!(std::fs::read(dest.join("a")).unwrap(), b"new");
        assert!(!dir.join("yt-dlp.old").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn unpacking_keeps_only_the_programs_files() {
        use std::io::Write;
        let dir = std::env::temp_dir().join(format!("downtrail-unpack-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let zip_path = dir.join("ff.zip");
        {
            let mut z = zip::ZipWriter::new(std::fs::File::create(&zip_path).unwrap());
            let opt = zip::write::SimpleFileOptions::default();
            for (name, body) in [
                ("ffmpeg-n8.1/bin/ffmpeg.exe", "exe"),
                ("ffmpeg-n8.1/bin/avcodec-62.dll", "dll"),
                ("ffmpeg-n8.1/bin/ffplay.exe", "no"),
                ("ffmpeg-n8.1/bin/ffprobe.exe", "no"),
                ("ffmpeg-n8.1/LICENSE.txt", "no"),
                ("../evil.txt", "no"),
            ] {
                z.start_file(name, opt).unwrap();
                z.write_all(body.as_bytes()).unwrap();
            }
            z.finish().unwrap();
        }
        let out = dir.join("out");
        unpack(Tool::Ffmpeg, &zip_path, &out).unwrap();
        let mut names: Vec<String> = std::fs::read_dir(&out).unwrap().flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect();
        names.sort();
        assert_eq!(names, ["avcodec-62.dll", "ffmpeg.exe"]);
        assert!(!dir.join("evil.txt").exists());
        // A zip without the program is an error.
        assert!(unpack(Tool::Deno, &zip_path, &dir.join("deno")).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}

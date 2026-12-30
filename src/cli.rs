//! The command line: links, the options that go with them, and the taskbar's tasks.

use crate::win32::command;
use serde::{Deserialize, Serialize};
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// What `--folder`, `--start` and the rest ask of the links they came with.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CliAdd {
    /// Start without the New download dialog (only with the setting on).
    pub start: bool,
    pub folder: Option<PathBuf>,
    /// The file name, for a single link.
    pub name: Option<String>,
    /// A queue's name.
    pub queue: Option<String>,
    pub connections: Option<u8>,
    pub checksum: Option<String>,
}

#[derive(Debug, Default, PartialEq)]
pub struct Cli {
    pub links: Vec<String>,
    pub add: CliAdd,
    /// A `win32::command`.
    pub command: Option<u32>,
}

/// Reads the arguments after the program's name. An option that lacks its value, or has one
/// that makes no sense, is an error: a script must not get something other than it asked for.
/// `cwd` is what relative folders and files are relative to.
pub fn parse(args: impl IntoIterator<Item = OsString>, cwd: &Path) -> Result<Cli, String> {
    let mut cli = Cli::default();
    let mut args = args.into_iter();
    while let Some(a) = args.next() {
        let s = a.to_string_lossy().to_string();
        let mut value = || args.next().ok_or_else(|| format!("{s} needs a value"));
        let text = |v: OsString| v.to_string_lossy().trim().to_string();
        match s.as_str() {
            "--add" => cli.links.extend(crate::dropzone::links_in(&text(value()?))),
            "--start" => cli.add.start = true,
            "--folder" => cli.add.folder = Some(cwd.join(PathBuf::from(value()?))),
            "--name" => cli.add.name = Some(crate::util::sanitize_filename(&text(value()?))),
            "--queue" => cli.add.queue = Some(text(value()?)),
            "--connections" => {
                let n = text(value()?).parse::<u8>().ok().filter(|n| (1..=32).contains(n));
                cli.add.connections = Some(n.ok_or("--connections takes 1 to 32")?);
            }
            "--checksum" => {
                let hash = crate::util::parse_checksum(&text(value()?));
                cli.add.checksum = Some(hash.ok_or("--checksum takes an MD5, SHA-1, SHA-256 or SHA-512")?);
            }
            "--new" => cli.command = Some(command::NEW),
            "--paste" => cli.command = Some(command::PASTE),
            "--open-folder" => cli.command = Some(command::OPEN_FOLDER),
            "--pause-all" => cli.command = Some(command::PAUSE_ALL),
            "--resume-all" => cli.command = Some(command::RESUME_ALL),
            "--autostart" => {}
            // `downtrail:open` from the browser extension: just start (or show) Downtrail.
            _ if crate::autostart::is_app_link(&s) => {}
            _ if is_link(&s) => cli.links.extend(crate::dropzone::links_in(&s)),
            // A misspelt option must not be passed over.
            _ if s.starts_with("--") => return Err(format!("unknown option {s}")),
            _ => {
                let p = cwd.join(PathBuf::from(&a));
                if p.is_file() {
                    cli.links.extend(crate::dropzone::links_in_file(&p));
                }
            }
        }
    }
    // Each link once, wherever it was repeated.
    let mut seen = std::collections::HashSet::new();
    cli.links.retain(|l| seen.insert(l.clone()));
    Ok(cli)
}

/// A link given on its own, in any case ("HTTPS://" as some programs write it).
fn is_link(arg: &str) -> bool {
    let lower = arg.to_ascii_lowercase();
    ["http://", "https://", "ftp://", "ftps://", "ftpes://"].iter().any(|scheme| lower.starts_with(scheme))
}

/// Kept beside the download list. The running app only takes `CliAdd` from a request that
/// carries it: the local port can be reached by any account on the PC, this file can't.
pub fn key_file() -> PathBuf {
    crate::engine::data_file().with_file_name("cli.key")
}

/// The key, made on first use.
pub fn key() -> Option<String> {
    let path = key_file();
    let read = || std::fs::read_to_string(&path).ok().filter(|k| k.len() == 32);
    if let Some(k) = read() {
        return Some(k);
    }
    // Each RandomState is seeded from the system's random numbers.
    use std::hash::{BuildHasher, Hasher};
    let part = || std::collections::hash_map::RandomState::new().build_hasher().finish();
    let _ = std::fs::create_dir_all(path.parent()?);
    std::fs::write(&path, format!("{:016x}{:016x}", part(), part())).ok()?;
    read()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(args: &[&str]) -> Result<Cli, String> {
        parse(args.iter().map(OsString::from), Path::new(r"C:\here"))
    }

    #[test]
    fn options_go_with_the_links() {
        let cli = run(&["https://x.org/a.zip", "--start", "--folder", "out", "--name", "b.zip", "--queue", "Nightly", "--connections", "4"]).unwrap();
        assert_eq!(cli.links, ["https://x.org/a.zip"]);
        assert!(cli.add.start);
        assert_eq!(cli.add.folder.as_deref(), Some(Path::new(r"C:\here\out")));
        assert_eq!((cli.add.name.as_deref(), cli.add.queue.as_deref(), cli.add.connections), (Some("b.zip"), Some("Nightly"), Some(4)));
        assert_eq!(run(&["--pause-all"]).unwrap().command, Some(command::PAUSE_ALL));
    }

    #[test]
    fn links_in_any_case_each_once() {
        let cli = run(&["HTTPS://x.org/a.zip", "http://x.org/b.zip", "HTTPS://x.org/a.zip"]).unwrap();
        assert_eq!(cli.links, ["HTTPS://x.org/a.zip", "http://x.org/b.zip"]);
    }

    #[test]
    fn a_wrong_option_is_refused() {
        assert!(run(&["--folder"]).is_err());
        assert!(run(&["--connections", "99"]).is_err());
        assert!(run(&["--checksum", "nope"]).is_err());
        // Misspelt.
        assert!(run(&["--forlder", "iso", "http://x.org/a"]).is_err());
    }
}

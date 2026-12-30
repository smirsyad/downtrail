//! Downloading over FTP: just what a download manager needs (log in, size, resume, fetch from
//! an offset), on tokio sockets so it pauses and times out like the HTTP connections do.
//! Passive mode only (EPSV, then PASV); the data connection goes to the control connection's
//! own address, never to an address the server names.
//!
//! FTPS (RFC 4217) both ways: `ftps://` is TLS from the first byte (port 990), `ftpes://` (or
//! `ftps://` naming port 21) starts plain and turns to TLS with AUTH TLS. The certificate is
//! always checked, the data connections are encrypted too, and neither falls back to plain.

use anyhow::{anyhow, bail, Context as _, Result};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufReader};
use tokio_rustls::rustls::{self, pki_types::ServerName};
use tokio_rustls::TlsConnector;

const TIMEOUT: Duration = Duration::from_secs(20);

/// A control or data connection, encrypted or not.
pub trait Duplex: AsyncRead + AsyncWrite + Unpin + Send {}
impl<T: AsyncRead + AsyncWrite + Unpin + Send> Duplex for T {}
pub type Stream = Box<dyn Duplex>;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Security {
    Plain,
    /// Starts plain, then AUTH TLS.
    Explicit,
    /// TLS from the first byte.
    Implicit,
}

/// Certificates the tests trust besides the public ones.
#[cfg(test)]
pub static TEST_ROOTS: parking_lot::Mutex<Vec<rustls::pki_types::CertificateDer<'static>>> = parking_lot::Mutex::new(Vec::new());

/// The TLS set-up for one control connection and its data connections, and no others: servers
/// that require the data connection to resume the control connection's session check which.
fn connector() -> Result<TlsConnector> {
    #[allow(unused_mut)]
    let mut roots = rustls::RootCertStore { roots: webpki_roots::TLS_SERVER_ROOTS.to_vec() };
    #[cfg(test)]
    for cert in TEST_ROOTS.lock().iter() {
        roots.add(cert.clone())?;
    }
    let config = rustls::ClientConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
        .with_safe_default_protocol_versions()?
        .with_root_certificates(roots)
        .with_no_client_auth();
    Ok(TlsConnector::from(Arc::new(config)))
}

type Tls = (TlsConnector, ServerName<'static>);

async fn secure(tls: &Tls, plain: Stream) -> Result<Stream> {
    let stream = tokio::time::timeout(TIMEOUT, tls.0.connect(tls.1.clone(), plain))
        .await
        .map_err(|_| anyhow!("connection failed: timed out"))?
        .context("couldn't make a secure connection to the FTP server")?;
    Ok(Box::new(stream))
}

/// The server refused another connection (421, or "too many" users/connections): the
/// scheduler treats it like HTTP 429 and carries on with fewer connections.
#[derive(Debug)]
pub struct TooMany(pub String);

impl std::fmt::Display for TooMany {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "FTP server refused another connection ({})", self.0)
    }
}
impl std::error::Error for TooMany {}

/// An `ftp://[user[:password]@]host[:port]/path` link, or its `ftps://` or `ftpes://` kind.
#[derive(Clone, Debug, PartialEq)]
pub struct FtpUrl {
    pub security: Security,
    pub host: String,
    pub port: u16,
    pub user: String,
    pub pass: String,
    pub path: String,
}

pub fn is_ftp(url: &str) -> bool {
    ["ftp://", "ftps://", "ftpes://"].iter().any(|p| url.get(..p.len()).is_some_and(|s| s.eq_ignore_ascii_case(p)))
}

pub fn parse(url: &str) -> Result<FtpUrl> {
    let u = url::Url::parse(url).context("not a valid FTP link")?;
    let security = match u.scheme() {
        "ftp" => Security::Plain,
        "ftpes" => Security::Explicit,
        // Nothing speaks TLS from the start on the plain port.
        "ftps" if u.port() == Some(21) => Security::Explicit,
        "ftps" => Security::Implicit,
        _ => bail!("not an FTP link"),
    };
    let dec = |s: &str| percent_encoding::percent_decode_str(s).decode_utf8_lossy().to_string();
    let host = u.host_str().ok_or_else(|| anyhow!("the FTP link has no server"))?.to_string();
    let path = dec(u.path());
    if path.is_empty() || path.ends_with('/') {
        bail!("the FTP link points to a folder, not a file");
    }
    // No login in the link: a saved one for the server (Settings → Rules), else anonymous.
    // A name without a password takes the saved password, if it is that name's.
    let saved = match u.password() {
        Some(_) => None,
        None => crate::logins::for_host(&host).filter(|(user, _)| u.username().is_empty() || *user == dec(u.username())),
    };
    let (user, pass) = match saved {
        Some(login) => login,
        None => {
            let user = if u.username().is_empty() { "anonymous".to_string() } else { dec(u.username()) };
            let pass = u.password().map(dec).unwrap_or_else(|| if user == "anonymous" { "downtrail@".into() } else { String::new() });
            (user, pass)
        }
    };
    // Each command is one line: a line break (written %0D%0A in a link) would send another.
    if [&user, &pass, &path].iter().any(|s| s.contains(char::is_control)) {
        bail!("not a valid FTP link");
    }
    let port = u.port().unwrap_or(if security == Security::Implicit { 990 } else { 21 });
    Ok(FtpUrl { security, host, port, user, pass, path })
}

/// A logged-in control connection.
pub struct Control {
    io: BufReader<Stream>,
    peer: String,
    tls: Option<Tls>,
}

impl Control {
    /// Reads one reply (multi-line ones too): (code, text).
    async fn reply(&mut self) -> Result<(u16, String)> {
        let mut raw = Vec::new();
        let mut text = String::new();
        let mut code: Option<(u16, String)> = None;
        loop {
            raw.clear();
            let n = tokio::time::timeout(TIMEOUT, self.io.read_until(b'\n', &mut raw))
                .await
                .map_err(|_| anyhow!("timed out waiting for the FTP server"))?
                .context("connection lost")?;
            if n == 0 {
                bail!("connection closed early");
            }
            // Greetings and file names aren't always UTF-8; only the code and ASCII matter.
            let line = String::from_utf8_lossy(&raw);
            let l = line.trim_end();
            text.push_str(l);
            text.push('\n');
            match &code {
                None if l.len() >= 4 && l.as_bytes()[..3].iter().all(u8::is_ascii_digit) => {
                    let c: u16 = l[..3].parse().unwrap_or(0);
                    if l.as_bytes()[3] == b'-' {
                        code = Some((c, l[..3].to_string()));
                    } else {
                        return Ok((c, text.trim_end().to_string()));
                    }
                }
                None if l.len() == 3 && l.as_bytes().iter().all(u8::is_ascii_digit) => return Ok((l.parse().unwrap_or(0), text)),
                // The last line of a multi-line reply starts with the same code and a space.
                Some((c, prefix)) if l.starts_with(&format!("{prefix} ")) || l == prefix => return Ok((*c, text.trim_end().to_string())),
                _ => {}
            }
        }
    }

    async fn cmd(&mut self, line: &str) -> Result<(u16, String)> {
        let line = format!("{line}\r\n");
        let send = async {
            self.io.write_all(line.as_bytes()).await?;
            self.io.flush().await
        };
        tokio::time::timeout(TIMEOUT, send)
            .await
            .map_err(|_| anyhow!("timed out talking to the FTP server"))?
            .context("connection lost")?;
        self.reply().await
    }

    /// The server's word after the data connection closed: that was the whole file, or an
    /// error. Needed where the size isn't known to check against.
    pub async fn transfer_done(&mut self) -> Result<()> {
        let (code, text) = self.reply().await?;
        if matches!(code, 226 | 250) {
            Ok(())
        } else {
            Err(refusal(code, &text))
        }
    }

    /// Sends `line` and expects a reply in `ok`; otherwise an error naming the reply.
    async fn expect(&mut self, line: &str, ok: &[u16]) -> Result<String> {
        let (code, text) = self.cmd(line).await?;
        if ok.contains(&code) {
            return Ok(text);
        }
        Err(refusal(code, &text))
    }
}

/// An error for an unexpected reply; connection limits become `TooMany`.
fn refusal(code: u16, text: &str) -> anyhow::Error {
    let last = text.lines().last().unwrap_or("").trim().to_string();
    if code == 421 || last.to_lowercase().contains("too many") {
        return TooMany(last).into();
    }
    anyhow!("FTP server replied {last}")
}

/// Connects and logs in, in binary mode.
pub async fn connect(u: &FtpUrl) -> Result<Control> {
    let stream = tokio::time::timeout(TIMEOUT, crate::proxy::connect(&u.host, u.port))
        .await
        .map_err(|_| anyhow!("connection failed: timed out"))??;
    // Where the data connection goes. Through a proxy the other end is the proxy, so the
    // server is named again for it.
    let peer = if crate::proxy::proxied(&u.host) { u.host.clone() } else { stream.peer_addr().context("connection failed")?.ip().to_string() };
    let tls = match u.security {
        Security::Plain => None,
        _ => {
            let name = ServerName::try_from(u.host.trim_start_matches('[').trim_end_matches(']').to_string()).context("not a valid FTP link")?;
            Some((connector()?, name))
        }
    };
    let mut stream: Stream = Box::new(stream);
    if u.security == Security::Implicit {
        stream = secure(tls.as_ref().expect("set above"), stream).await?;
    }
    let mut c = Control { io: BufReader::new(stream), peer, tls };
    let (code, text) = c.reply().await?;
    if code != 220 {
        return Err(refusal(code, &text));
    }
    if u.security == Security::Explicit {
        c.expect("AUTH TLS", &[234]).await?;
        // Anything already waiting was sent before the encryption, by who knows whom.
        if !c.io.buffer().is_empty() {
            bail!("the FTP server sent more than its reply before encrypting");
        }
        let Control { io, peer, tls } = c;
        let stream = secure(tls.as_ref().expect("set above"), io.into_inner()).await?;
        c = Control { io: BufReader::new(stream), peer, tls };
    }
    let (code, text) = c.cmd(&format!("USER {}", u.user)).await?;
    match code {
        230 => {}
        331 | 332 => {
            c.expect(&format!("PASS {}", u.pass), &[230, 202]).await?;
        }
        _ => return Err(refusal(code, &text)),
    }
    // Encrypt the data connections as well, or don't go on.
    if c.tls.is_some() {
        c.expect("PBSZ 0", &[200]).await?;
        c.expect("PROT P", &[200]).await?;
    }
    c.expect("TYPE I", &[200]).await?;
    Ok(c)
}

/// Size, and whether it can resume (REST), of the file at `u`.
pub async fn probe(u: &FtpUrl) -> Result<(Option<u64>, bool)> {
    let mut c = connect(u).await?;
    let size = match c.cmd(&format!("SIZE {}", u.path)).await? {
        (213, text) => text.lines().last().and_then(|l| l.get(4..)).and_then(|s| s.trim().parse().ok()),
        (550, text) => return Err(anyhow!("FTP server replied {}", text.lines().last().unwrap_or("").trim())),
        _ => None,
    };
    let resumable = size.is_some() && matches!(c.cmd("REST 0").await?.0, 350);
    let _ = c.cmd("QUIT").await;
    Ok((size, resumable))
}

/// Opens the file at `u` from byte `offset`: the control connection (keep it until done) and
/// the data stream.
pub async fn open_at(u: &FtpUrl, offset: u64) -> Result<(Control, Stream)> {
    let mut c = connect(u).await?;
    if offset > 0 {
        c.expect(&format!("REST {offset}"), &[350]).await?;
    }
    let port = passive_port(&mut c).await?;
    let data = tokio::time::timeout(TIMEOUT, crate::proxy::connect(&c.peer, port))
        .await
        .map_err(|_| anyhow!("connection failed: timed out"))??;
    c.expect(&format!("RETR {}", u.path), &[125, 150]).await?;
    // The server starts its side of the encryption once it has answered.
    let mut data: Stream = Box::new(data);
    if let Some(tls) = &c.tls {
        data = secure(tls, data).await?;
    }
    Ok((c, data))
}

/// The data port from EPSV ("(|||port|)"), or PASV ("(h1,h2,h3,h4,p1,p2)"), whose address is
/// ignored in favour of the control connection's.
async fn passive_port(c: &mut Control) -> Result<u16> {
    let (code, text) = c.cmd("EPSV").await?;
    if code == 229 {
        if let Some(p) = text.split('|').filter_map(|s| s.trim().parse::<u16>().ok()).next() {
            return Ok(p);
        }
    }
    let text = c.expect("PASV", &[227]).await?;
    pasv_port(&text).ok_or_else(|| anyhow!("FTP server sent an unreadable passive-mode reply"))
}

/// The port in "(h1,h2,h3,h4,p1,p2)": each of the six is one byte.
fn pasv_port(text: &str) -> Option<u16> {
    let inner = text.split('(').nth(1)?.split(')').next()?;
    let nums: Vec<u8> = inner.split(',').map(|s| s.trim().parse().ok()).collect::<Option<_>>()?;
    match nums.as_slice() {
        [_, _, _, _, p1, p2] => Some(u16::from_be_bytes([*p1, *p2])),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passive_replies() {
        assert_eq!(pasv_port("227 Entering Passive Mode (10,0,0,1,19,136)."), Some(5000));
        assert_eq!(pasv_port("227 (10,0,0,1,999,1)"), None);
        assert_eq!(pasv_port("227 (10,0,0,1,x,1,2)"), None);
        assert_eq!(pasv_port("227 nothing"), None);
    }

    #[test]
    fn links() {
        let u = parse("ftp://ftp.example.org/pub/linux/file%20one.iso").unwrap();
        assert_eq!((u.host.as_str(), u.port, u.user.as_str(), u.path.as_str()), ("ftp.example.org", 21, "anonymous", "/pub/linux/file one.iso"));
        let u = parse("ftp://me:p%40ss@10.0.0.2:2121/a.bin").unwrap();
        assert_eq!((u.port, u.user.as_str(), u.pass.as_str()), (2121, "me", "p@ss"));
        assert!(parse("ftp://host/folder/").is_err());
        assert!(is_ftp("FTP://x/y") && !is_ftp("https://x/y"));
        assert!(is_ftp("ftps://x/y") && is_ftp("FTPES://x/y") && !is_ftp("sftp://x/y"));
        let kind = |l: &str| parse(l).map(|u| (u.security, u.port)).unwrap();
        assert_eq!(kind("ftps://host/a"), (Security::Implicit, 990));
        assert_eq!(kind("ftps://host:21/a"), (Security::Explicit, 21));
        assert_eq!(kind("ftpes://host/a"), (Security::Explicit, 21));
        assert_eq!(kind("ftp://host/a"), (Security::Plain, 21));
        // Nothing that would end a command and begin another.
        assert!(parse("ftp://host/a%0D%0ADELE%20b").is_err());
        assert!(parse("ftp://me%0AQUIT:x@host/a").is_err());
        assert!(parse("ftp://me:x%0D@host/a").is_err());
    }
}

//! The proxy downloads go through (Settings → Network).
//!
//! Web clients take `web()`. FTP, and anything else that opens its own connection, uses
//! `connect()`, which follows the manual proxy only. yt-dlp is told through `apply_to()`. A manual address that
//! can't be read blocks connections instead of quietly going direct.

use anyhow::{anyhow, bail, Context as _, Result};
use parking_lot::RwLock;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use crate::model::{site_key, site_matches, ProxyMode, Settings};

/// What the settings come to.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Config {
    pub mode: ProxyMode,
    /// The manual address as typed.
    pub url: String,
    pub user: String,
    pass: String,
    /// Sites reached directly (manual mode).
    pub bypass: Vec<String>,
}

/// The config in force, for the code that isn't handed one (FTP, yt-dlp).
static ACTIVE: RwLock<Option<Config>> = RwLock::new(None);

/// A manual proxy's address, read.
#[derive(Debug, PartialEq)]
pub struct Address {
    pub socks: bool,
    pub host: String,
    pub port: u16,
}

/// Reads "host:port", "http://host:port" or "socks5://host:port". None: not a proxy address.
pub fn parse(text: &str) -> Option<Address> {
    let text = text.trim();
    let whole = if text.contains("://") { text.to_string() } else { format!("http://{text}") };
    let u = url::Url::parse(&whole).ok()?;
    let socks = match u.scheme() {
        "http" => false,
        "socks5" | "socks5h" => true,
        _ => return None,
    };
    if !u.username().is_empty() || u.password().is_some() || !matches!(u.path(), "" | "/") {
        return None;
    }
    let host = u.host_str()?.trim_start_matches('[').trim_end_matches(']').to_string();
    let port = u.port().unwrap_or(if socks { 1080 } else { 80 });
    (!host.is_empty()).then_some(Address { socks, host, port })
}

impl Config {
    pub fn of(s: &Settings) -> Config {
        let mut bypass: Vec<String> = s
            .proxy_bypass
            .split(|c: char| c.is_whitespace() || c == ',' || c == ';')
            .map(site_key)
            .filter(|h| !h.is_empty())
            .collect();
        bypass.extend(s.site_rules.iter().filter(|r| r.direct).map(|r| site_key(&r.site)).filter(|h| !h.is_empty()));
        let manual = s.proxy_mode == ProxyMode::Manual;
        let user = if manual { s.proxy_user.trim().to_string() } else { String::new() };
        let pass = if user.is_empty() { String::new() } else { crate::logins::load_proxy().unwrap_or_default() };
        Config { mode: s.proxy_mode, url: s.proxy_url.trim().to_string(), user, pass, bypass }
    }

    /// Whether `host` is reached without the manual proxy. This computer always is.
    pub fn bypasses(&self, host: &str) -> bool {
        let host = host.trim_start_matches('[').trim_end_matches(']');
        let this_computer = host.eq_ignore_ascii_case("localhost") || host.parse::<std::net::IpAddr>().is_ok_and(|ip| ip.is_loopback());
        this_computer || self.bypass.iter().any(|site| site_matches(site, host))
    }

    /// The manual proxy to use for `host`: None for a direct connection.
    fn via(&self, host: &str) -> Option<Result<Address>> {
        if self.mode != ProxyMode::Manual || self.url.is_empty() || self.bypasses(host) {
            return None;
        }
        Some(parse(&self.url).ok_or_else(|| anyhow!("the proxy address in Settings can't be read")))
    }

    /// The manual proxy as a URL with its login. SOCKS names are looked up by the proxy.
    fn full_url(&self) -> Option<url::Url> {
        let a = parse(&self.url)?;
        let host = if a.host.contains(':') { format!("[{}]", a.host) } else { a.host };
        let scheme = if a.socks { "socks5h" } else { "http" };
        let mut u = url::Url::parse(&format!("{scheme}://{host}:{}", a.port)).ok()?;
        if !self.user.is_empty() {
            u.set_username(&self.user).ok()?;
            u.set_password(Some(&self.pass)).ok()?;
        }
        Some(u)
    }

    /// The proxy for a web request to `url`: None for a direct connection.
    fn for_url(&self, url: &url::Url) -> Option<url::Url> {
        let host = url.host_str().unwrap_or_default();
        match self.mode {
            ProxyMode::Direct => None,
            ProxyMode::System if self.bypasses(host) => None,
            ProxyMode::System => system(url.scheme(), host),
            ProxyMode::Manual if self.url.is_empty() || self.bypasses(host) => None,
            // Nothing listens on port 9, so an unreadable address fails instead of going direct.
            ProxyMode::Manual => self.full_url().or_else(|| url::Url::parse("http://127.0.0.1:9").ok()),
        }
    }
}

/// The proxy every web client uses; it follows the settings as they change.
pub fn web() -> reqwest::Proxy {
    reqwest::Proxy::custom(|url| active().for_url(url))
}

fn env(names: &[&str]) -> Option<String> {
    names.iter().find_map(|n| std::env::var(n).ok()).filter(|v| !v.trim().is_empty())
}

/// What the machine says to use: the proxy variables first, then Windows' own setting.
fn system(scheme: &str, host: &str) -> Option<url::Url> {
    let https = scheme == "https";
    let from_env = if https { env(&["HTTPS_PROXY", "https_proxy"]) } else { env(&["HTTP_PROXY", "http_proxy"]) }.or_else(|| env(&["ALL_PROXY", "all_proxy"]));
    let (server, skip) = match from_env {
        Some(v) => (v, env(&["NO_PROXY", "no_proxy"]).unwrap_or_default()),
        // A setup script has the say when Windows has one; if it can't be run, the fixed
        // server below still counts.
        None => match windows_script().and_then(|script| scripted(&script, scheme, host)) {
            Some(answer) => return answer,
            None => windows_setting()?,
        },
    };
    if skipped(&skip, host) {
        return None;
    }
    let chosen = server_for(&server, scheme)?;
    url::Url::parse(&chosen).ok()
}

/// From a proxy list ("host:port", or "http=a:1;https=b:2;socks=c:3"), the one for `scheme`.
fn server_for(list: &str, scheme: &str) -> Option<String> {
    let entry = if list.contains('=') {
        let find = |key: &str| list.split(';').find_map(|p| p.trim().split_once('=').filter(|(k, _)| k.eq_ignore_ascii_case(key)).map(|(_, v)| v.to_string()));
        find(scheme).or_else(|| find("socks").map(|v| if v.contains("://") { v } else { format!("socks5h://{v}") }))?
    } else {
        list.trim().to_string()
    };
    if entry.is_empty() {
        return None;
    }
    Some(if entry.contains("://") { entry } else { format!("http://{entry}") })
}

/// Whether `host` is on an exceptions list: Windows' patterns ("*.lan;10.*;<local>") or
/// NO_PROXY's sites ("example.com, .lan").
fn skipped(list: &str, host: &str) -> bool {
    let host = host.to_lowercase();
    list.split([';', ',']).map(str::trim).filter(|p| !p.is_empty()).any(|p| {
        let p = p.to_lowercase();
        if p == "<local>" {
            !host.contains('.')
        } else if p.contains('*') {
            crate::model::wildcard_str(&p, &host)
        } else {
            site_matches(p.trim_start_matches('.'), &host)
        }
    })
}

/// The setup script Windows is told to use ("Use setup script"), if any.
#[cfg(windows)]
fn windows_script() -> Option<String> {
    use winreg::{enums::HKEY_CURRENT_USER, RegKey};
    let key = RegKey::predef(HKEY_CURRENT_USER).open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Internet Settings").ok()?;
    key.get_value::<String, _>("AutoConfigURL").ok().filter(|u| !u.trim().is_empty())
}

#[cfg(not(windows))]
fn windows_script() -> Option<String> {
    None
}

/// What the setup script at `script` says for a site: the proxy, or None for a direct
/// connection. The outer None: the script couldn't be fetched or run. Answers are kept for
/// five minutes, since asking blocks.
fn scripted(script: &str, scheme: &str, host: &str) -> Option<Option<url::Url>> {
    type Answer = Option<Option<url::Url>>;
    static KEPT: parking_lot::Mutex<Vec<(String, std::time::Instant, Answer)>> = parking_lot::Mutex::new(Vec::new());
    // Only the site is asked about: the script has no need of the file's address.
    let target = if host.contains(':') { format!("{scheme}://[{host}]/") } else { format!("{scheme}://{host}/") };
    let key = format!("{script}\n{target}");
    // A failure is asked again soon: the first run of the day can be slow to start.
    let fresh = std::time::Duration::from_secs(300);
    let retry = std::time::Duration::from_secs(30);
    if let Some((_, _, answer)) = KEPT.lock().iter().find(|(k, at, a)| *k == key && at.elapsed() < if a.is_some() { fresh } else { retry }) {
        return answer.clone();
    }
    let answer = run_script(script, &target).map(|list| list.and_then(|l| server_for(l.split([';', ' ']).next().unwrap_or(""), scheme)).and_then(|s| url::Url::parse(&s).ok()));
    let mut kept = KEPT.lock();
    kept.retain(|(k, at, _)| *k != key && at.elapsed() < fresh);
    kept.push((key, std::time::Instant::now(), answer.clone()));
    answer
}

/// Runs a setup script through Windows' own engine (WinHTTP): the proxy list it names for
/// `target`, or Some(None) for "DIRECT".
#[cfg(windows)]
fn run_script(script: &str, target: &str) -> Option<Option<String>> {
    use std::ffi::c_void;
    #[repr(C)]
    struct Options {
        flags: u32,
        detect: u32,
        script: *const u16,
        reserved: *mut c_void,
        reserved2: u32,
        logon: i32,
    }
    #[repr(C)]
    struct Info {
        access: u32,
        proxy: *mut u16,
        bypass: *mut u16,
    }
    #[link(name = "winhttp")]
    extern "system" {
        fn WinHttpOpen(agent: *const u16, access: u32, proxy: *const u16, bypass: *const u16, flags: u32) -> *mut c_void;
        fn WinHttpSetTimeouts(h: *mut c_void, resolve: i32, connect: i32, send: i32, receive: i32) -> i32;
        fn WinHttpGetProxyForUrl(h: *mut c_void, url: *const u16, options: *const Options, info: *mut Info) -> i32;
        fn WinHttpCloseHandle(h: *mut c_void) -> i32;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GlobalFree(p: *mut c_void) -> *mut c_void;
    }
    const NO_PROXY: u32 = 1;
    const FROM_SCRIPT_URL: u32 = 2;
    const NAMED_PROXY: u32 = 3;
    let wide = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
    let (agent, script, target) = (wide("Downtrail"), wide(script), wide(target));
    // SAFETY: the strings are NUL-terminated and outlive the calls; what WinHTTP allocates is
    // read and then freed once.
    unsafe {
        let session = WinHttpOpen(agent.as_ptr(), NO_PROXY, std::ptr::null(), std::ptr::null(), 0);
        if session.is_null() {
            return None;
        }
        WinHttpSetTimeouts(session, 8000, 8000, 8000, 8000);
        let options = Options { flags: FROM_SCRIPT_URL, detect: 0, script: script.as_ptr(), reserved: std::ptr::null_mut(), reserved2: 0, logon: 1 };
        let mut info = Info { access: 0, proxy: std::ptr::null_mut(), bypass: std::ptr::null_mut() };
        let ok = WinHttpGetProxyForUrl(session, target.as_ptr(), &options, &mut info) != 0;
        let list = (ok && info.access == NAMED_PROXY && !info.proxy.is_null()).then(|| {
            let len = (0..).take_while(|&i| *info.proxy.add(i) != 0).count();
            String::from_utf16_lossy(std::slice::from_raw_parts(info.proxy, len))
        });
        for p in [info.proxy, info.bypass] {
            if !p.is_null() {
                GlobalFree(p.cast());
            }
        }
        WinHttpCloseHandle(session);
        ok.then_some(list)
    }
}

#[cfg(not(windows))]
fn run_script(_script: &str, _target: &str) -> Option<Option<String>> {
    None
}

/// Windows' proxy (Settings → Network & internet → Proxy): the server list and exceptions.
/// Its setup script, when there is one, is asked first (`scripted`).
#[cfg(windows)]
fn windows_setting() -> Option<(String, String)> {
    use winreg::{enums::HKEY_CURRENT_USER, RegKey};
    let key = RegKey::predef(HKEY_CURRENT_USER).open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Internet Settings").ok()?;
    if key.get_value::<u32, _>("ProxyEnable").unwrap_or(0) == 0 {
        return None;
    }
    let server: String = key.get_value("ProxyServer").ok()?;
    Some((server, key.get_value("ProxyOverride").unwrap_or_default()))
}

#[cfg(not(windows))]
fn windows_setting() -> Option<(String, String)> {
    None
}

/// Makes `config` the one FTP and yt-dlp use.
pub fn activate(config: Config) {
    *ACTIVE.write() = Some(config);
}

fn active() -> Config {
    ACTIVE.read().clone().unwrap_or_default()
}

/// Tells a program (yt-dlp) which proxy to use for `url`. The login goes in its environment,
/// not on its command line. With the Windows setting, it reads that itself.
pub fn apply_to(cmd: &mut std::process::Command, url: &str) {
    let config = active();
    let host = url::Url::parse(url).ok().and_then(|u| u.host_str().map(str::to_string)).unwrap_or_default();
    let direct = match config.mode {
        // yt-dlp reads Windows' fixed proxy itself, but not a setup script.
        ProxyMode::System => {
            let scheme = url.split(':').next().unwrap_or("https");
            if let Some(Some(proxy)) = windows_script().and_then(|script| scripted(&script, scheme, &host)) {
                for name in ["HTTP_PROXY", "HTTPS_PROXY", "ALL_PROXY"] {
                    cmd.env(name, proxy.as_str());
                }
            }
            return;
        }
        ProxyMode::Direct => true,
        ProxyMode::Manual => config.url.is_empty() || config.bypasses(&host),
    };
    if direct {
        cmd.args(["--proxy", ""]);
        return;
    }
    let proxy = config.full_url().map_or_else(|| "http://127.0.0.1:9".to_string(), |u| u.to_string());
    for name in ["HTTP_PROXY", "HTTPS_PROXY", "ALL_PROXY"] {
        cmd.env(name, &proxy);
    }
    cmd.env_remove("NO_PROXY");
}

/// Opens a connection to `host:port`, through the manual proxy when one applies.
pub async fn connect(host: &str, port: u16) -> Result<TcpStream> {
    connect_with(&active(), host, port).await
}

/// Whether connections to `host` go through the manual proxy.
pub fn proxied(host: &str) -> bool {
    active().via(host).is_some()
}

pub(crate) async fn connect_with(config: &Config, host: &str, port: u16) -> Result<TcpStream> {
    let Some(address) = config.via(host) else {
        return TcpStream::connect((host, port)).await.context("connection failed");
    };
    let address = address?;
    let mut s = TcpStream::connect((address.host.as_str(), address.port)).await.context("cannot reach the proxy")?;
    let host = host.trim_start_matches('[').trim_end_matches(']');
    if address.socks {
        socks5(&mut s, config, host, port).await?;
    } else {
        tunnel(&mut s, config, host, port).await?;
    }
    Ok(s)
}

/// SOCKS5 (RFC 1928, and RFC 1929 for the login): the proxy looks the name up.
async fn socks5(s: &mut TcpStream, config: &Config, host: &str, port: u16) -> Result<()> {
    let login = !config.user.is_empty();
    s.write_all(if login { &[5, 2, 0, 2] } else { &[5, 1, 0] }).await?;
    let mut reply = [0u8; 2];
    s.read_exact(&mut reply).await.context("the proxy closed the connection")?;
    match reply {
        [5, 0] => {}
        [5, 2] if login => {
            let (user, pass) = (config.user.as_bytes(), config.pass.as_bytes());
            if user.len() > 255 || pass.len() > 255 {
                bail!("the proxy login is too long");
            }
            let mut ask = vec![1, user.len() as u8];
            ask.extend_from_slice(user);
            ask.push(pass.len() as u8);
            ask.extend_from_slice(pass);
            s.write_all(&ask).await?;
            s.read_exact(&mut reply).await.context("the proxy closed the connection")?;
            if reply[1] != 0 {
                bail!("the proxy refused the login");
            }
        }
        _ => bail!("the proxy wants a login it wasn't given"),
    }
    if host.len() > 255 {
        bail!("the host name is too long for the proxy");
    }
    let mut ask = vec![5, 1, 0, 3, host.len() as u8];
    ask.extend_from_slice(host.as_bytes());
    ask.extend_from_slice(&port.to_be_bytes());
    s.write_all(&ask).await?;
    let mut head = [0u8; 4];
    s.read_exact(&mut head).await.context("the proxy closed the connection")?;
    if head[1] != 0 {
        bail!("the proxy couldn't connect to {host}:{port}");
    }
    // The address it connected from follows; read past it.
    let skip = match head[3] {
        1 => 4,
        4 => 16,
        _ => usize::from(s.read_u8().await?),
    } + 2;
    let mut rest = vec![0u8; skip];
    s.read_exact(&mut rest).await?;
    Ok(())
}

/// An HTTP proxy's CONNECT tunnel.
async fn tunnel(s: &mut TcpStream, config: &Config, host: &str, port: u16) -> Result<()> {
    let target = if host.contains(':') { format!("[{host}]:{port}") } else { format!("{host}:{port}") };
    let auth = if config.user.is_empty() {
        String::new()
    } else {
        format!("Proxy-Authorization: Basic {}\r\n", crate::logins::base64(format!("{}:{}", config.user, config.pass).as_bytes()))
    };
    s.write_all(format!("CONNECT {target} HTTP/1.1\r\nHost: {target}\r\n{auth}\r\n").as_bytes()).await?;
    // Byte by byte: what follows the headers belongs to the server.
    let mut head = Vec::new();
    while !head.ends_with(b"\r\n\r\n") {
        head.push(s.read_u8().await.context("the proxy closed the connection")?);
        if head.len() > 8192 {
            bail!("the proxy sent an unreadable reply");
        }
    }
    let first = String::from_utf8_lossy(&head);
    let first = first.lines().next().unwrap_or_default().to_string();
    if first.split_whitespace().nth(1) != Some("200") {
        bail!("the proxy refused to connect to {target}: {first}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manual(url: &str, bypass: &str) -> Config {
        let s = Settings { proxy_mode: ProxyMode::Manual, proxy_url: url.into(), proxy_bypass: bypass.into(), ..Settings::default() };
        Config::of(&s)
    }

    #[test]
    fn addresses() {
        assert_eq!(parse("10.0.0.2:3128"), Some(Address { socks: false, host: "10.0.0.2".into(), port: 3128 }));
        assert_eq!(parse(" socks5://proxy.lan "), Some(Address { socks: true, host: "proxy.lan".into(), port: 1080 }));
        for bad in ["", "ftp://x:21", "https://x:1", "http://me:pw@x:1", "http://x/path", "two words"] {
            assert_eq!(parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn bypass_covers_sites_and_this_computer() {
        let c = manual("10.0.0.2:3128", "*.example.org, nas.lan");
        for host in ["example.org", "dl.example.org", "nas.lan", "localhost", "127.0.0.1", "[::1]"] {
            assert!(c.bypasses(host), "{host}");
        }
        assert!(!c.bypasses("example.com"));
        // A name that only looks like this computer's address is someone else's site.
        assert!(c.bypasses("127.1.2.3"));
        for host in ["127.example.com", "127.0.0.1.example.com"] {
            assert!(!c.bypasses(host), "{host}");
        }
    }

    /// A tiny proxy that answers one CONNECT or SOCKS5 request and then echoes.
    async fn fake_proxy(socks: bool) -> u16 {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        tokio::spawn(async move {
            let (mut s, _) = listener.accept().await.unwrap();
            let mut buf = [0u8; 1024];
            if socks {
                s.read_exact(&mut buf[..3]).await.unwrap();
                s.write_all(&[5, 0]).await.unwrap();
                s.read_exact(&mut buf[..5]).await.unwrap();
                let n = usize::from(buf[4]) + 2;
                s.read_exact(&mut buf[..n]).await.unwrap();
                s.write_all(&[5, 0, 0, 1, 0, 0, 0, 0, 0, 0]).await.unwrap();
            } else {
                let mut head = Vec::new();
                while !head.ends_with(b"\r\n\r\n") {
                    head.push(s.read_u8().await.unwrap());
                }
                assert!(head.starts_with(b"CONNECT files.invalid:21 "));
                s.write_all(b"HTTP/1.1 200 OK\r\n\r\n").await.unwrap();
            }
            s.write_all(b"220 hello").await.unwrap();
        });
        port
    }

    #[tokio::test]
    async fn connects_through_a_proxy() {
        for socks in [false, true] {
            let port = fake_proxy(socks).await;
            let scheme = if socks { "socks5" } else { "http" };
            // A name that doesn't resolve: only the proxy could reach it.
            let mut s = connect_with(&manual(&format!("{scheme}://127.0.0.1:{port}"), ""), "files.invalid", 21).await.unwrap();
            let mut got = [0u8; 9];
            s.read_exact(&mut got).await.unwrap();
            assert_eq!(&got, b"220 hello", "{scheme}");
        }
    }

    #[test]
    fn windows_lists() {
        assert_eq!(server_for("10.0.0.2:8080", "https").as_deref(), Some("http://10.0.0.2:8080"));
        assert_eq!(server_for("http=a:1;https=b:2", "https").as_deref(), Some("http://b:2"));
        assert_eq!(server_for("socks=c:3", "http").as_deref(), Some("socks5h://c:3"));
        assert_eq!(server_for("ftp=d:4", "http"), None);
        for (list, host, yes) in [("<local>", "nas", true), ("<local>", "a.com", false), ("10.*;*.lan", "10.1.2.3", true), ("*.lan", "x.lan", true), (".example.com", "dl.example.com", true), ("example.com", "notexample.com", false)] {
            assert_eq!(skipped(list, host), yes, "{list} {host}");
        }
    }

    /// A web request goes to the manual proxy, with its login, and not to the named server.
    #[tokio::test]
    async fn web_requests_use_the_manual_proxy() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let seen = tokio::spawn(async move {
            let (mut s, _) = listener.accept().await.unwrap();
            let mut head = Vec::new();
            while !head.ends_with(b"\r\n\r\n") {
                head.push(s.read_u8().await.unwrap());
            }
            s.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok").await.unwrap();
            String::from_utf8_lossy(&head).to_lowercase()
        });
        let mut config = manual(&format!("127.0.0.1:{port}"), "");
        config.user = "me".into();
        config.pass = "secret".into();
        // Its own config, not the shared one, which other tests use at the same time.
        let client = reqwest::Client::builder().proxy(reqwest::Proxy::custom(move |url| config.for_url(url))).build().unwrap();
        let body = client.get("http://files.invalid/a.bin").send().await.unwrap().text().await.unwrap();
        assert_eq!(body, "ok");
        let head = seen.await.unwrap();
        assert!(head.starts_with("get http://files.invalid/a.bin "), "{head}");
        assert!(head.contains("proxy-authorization: basic "), "{head}");
    }

    /// Windows runs a setup script served from this computer: one host goes through the
    /// proxy it names, the rest direct.
    #[cfg(windows)]
    #[test]
    fn a_setup_script_picks_the_proxy() {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        std::thread::spawn(move || {
            let script = "function FindProxyForURL(url, host) { return host == 'files.invalid' ? 'PROXY 10.0.0.2:3128; DIRECT' : 'DIRECT'; }";
            for stream in listener.incoming().flatten() {
                let mut stream = stream;
                let _ = stream.read(&mut [0u8; 2048]);
                let _ = write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: application/x-ns-proxy-autoconfig\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{script}", script.len());
            }
        });
        let at = format!("http://127.0.0.1:{port}/proxy.pac");
        let through = scripted(&at, "http", "files.invalid").expect("the script ran");
        assert_eq!(through.map(|u| u.to_string()), Some("http://10.0.0.2:3128/".to_string()));
        assert_eq!(scripted(&at, "http", "example.com"), Some(None));
        // Nothing to fetch: no answer, so the fixed setting would be used.
        assert_eq!(scripted("http://127.0.0.1:9/none.pac", "http", "files.invalid"), None);
    }

    #[tokio::test]
    async fn an_unreadable_address_does_not_go_direct() {
        assert!(connect_with(&manual("not a proxy", ""), "example.com", 80).await.is_err());
    }
}

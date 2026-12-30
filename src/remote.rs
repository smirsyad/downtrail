//! "Control from your phone" (Settings → Integration): an HTTPS listener on the local network
//! for the Android app. It is off by default and separate from the browser endpoint in
//! `integration.rs`, which stays on 127.0.0.1.
//!
//! The certificate is this PC's own; the phone learns its SHA-256 from the pairing QR code and
//! accepts no other. A pairing code works once, for two minutes, and is traded for a token.
//! Only the token's hash is kept (`phone.json`, beside the list). Requests that carry an
//! `Origin` (a browser) or come from a public address are refused.
//!
//!   POST /pair    {"v":1,"code":"…","name":"…"} -> {"v":1,"token":"…","id":"…","pc":"…"}
//!   GET  /list    Authorization: Bearer <token>  -> the list (android/fixtures/list.json)
//!   GET  /events  the same list as server-sent events, one each time it changes
//!   GET  /news    server-sent events for a phone that isn't showing the list: only what
//!                 finished in the last day and what failed, one each time that changes
//!   POST /add     {"v":1,"url":"…","queue":1,"later":false} -> {"added":true,"id":7}, or
//!                 {"added":false,"asked":true} when the PC has to be asked about the link
//!   POST /action  {"v":1,"id":7,"do":"pause"|"resume"|"retry"|"remove"}  (files stay)
//!   POST /queue   {"v":1,"id":1,"run":true}
//!   POST /pause   {"v":1,"minutes":30|60|120}, or 0 to carry on
//!   POST /unpair  {"v":1}  (the phone takes itself off the list)
//!
//! A phone set to "watch only" may read the list and unpair, and nothing else.

use crate::engine::{Engine, Event, IntegrationState, Item, PhoneDeed};
use crate::model::{Queue, Status};
use parking_lot::Mutex;
use ring::rand::SecureRandom;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, ToSocketAddrs, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio_rustls::rustls::pki_types::{CertificateDer, PrivateKeyDer};
use tokio_rustls::{rustls, TlsAcceptor};
use tokio_util::sync::CancellationToken;

pub const DEFAULT_PORT: u16 = 15161;
/// The protocol's version, in every reply and in the QR code.
const VERSION: u32 = 1;
const CODE_LIFE: Duration = Duration::from_secs(120);
const MAX_HEAD: usize = 8 * 1024;
const MAX_BODY: usize = 16 * 1024;
const MAX_LINK: usize = 8 * 1024;
const MAX_PHONES: usize = 10;
const MAX_CONNECTIONS: usize = 32;
/// Of those, what one address may hold at once.
const PER_ADDRESS: u32 = 8;
/// Wrong codes and tokens from all addresses together, per minute.
const MAX_FAILS_ALL: u32 = 100;
/// Links one phone may add per minute.
const MAX_ADDS: u32 = 30;
/// Wrong codes or tokens an address gets per minute before it is told to wait.
const MAX_FAILS: u32 = 10;
const REQUEST_TIME: Duration = Duration::from_secs(10);

#[derive(Default)]
pub(crate) struct Phone {
    state: Mutex<Option<IntegrationState>>,
    cancel: Mutex<Option<CancellationToken>>,
    /// The code on offer, when it stops working, and the QR code's link.
    pairing: Mutex<Option<(String, Instant, String)>>,
    store: Mutex<Option<Store>>,
    /// The saved file was looked for (so Settings doesn't ask the disk each frame).
    looked: AtomicBool,
    fails: Mutex<HashMap<IpAddr, (u32, Instant)>>,
    adds: Mutex<HashMap<String, (u32, Instant)>>,
    /// Each phone's open event stream.
    streams: Mutex<HashMap<String, CancellationToken>>,
    /// When each phone was last heard from, newer than what is saved.
    seen: Mutex<HashMap<String, i64>>,
    /// What Windows Firewall said, and when it was asked.
    blocked: Mutex<Option<(Instant, bool)>>,
}

/// What is kept in `phone.json`.
#[derive(Clone, Serialize, Deserialize)]
struct Store {
    /// This PC's certificate, and its private key locked to this Windows account (hex).
    cert: String,
    key: String,
    #[serde(default)]
    phones: Vec<Paired>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Paired {
    pub id: String,
    pub name: String,
    /// SHA-256 of its token.
    token: String,
    /// When it was paired (Unix seconds).
    pub paired: i64,
    /// When it was last heard from; saved now and then, 0 for never.
    #[serde(default)]
    pub seen: i64,
    /// It may look, and change nothing.
    #[serde(default)]
    pub watch_only: bool,
}

/// The longest name a phone may have.
const NAME_LEN: usize = 40;

fn clean_name(name: &str) -> String {
    name.chars().filter(|c| !c.is_control()).collect::<String>().trim().chars().take(NAME_LEN).collect()
}

/// Which side has to be updated when a request speaks another protocol version.
fn other_version(theirs: u64) -> &'static str {
    if theirs > u64::from(VERSION) {
        "update Downtrail on your PC"
    } else {
        "update Downtrail on your phone"
    }
}

/// A code waiting to be scanned.
pub struct Pairing {
    /// What the QR code holds.
    pub link: String,
    pub seconds_left: u64,
}

fn hex(data: &[u8]) -> String {
    data.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex(s: &str) -> Option<Vec<u8>> {
    if s.len() % 2 != 0 || !s.is_ascii() {
        return None;
    }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}

fn sha256(data: &[u8]) -> String {
    hex(ring::digest::digest(&ring::digest::SHA256, data).as_ref())
}

fn random<const N: usize>() -> std::io::Result<String> {
    let mut bytes = [0u8; N];
    ring::rand::SystemRandom::new().fill(&mut bytes).map_err(|_| std::io::Error::other("no random numbers"))?;
    Ok(hex(&bytes))
}

/// `phone.json`; in portable mode each PC the stick visits has its own.
fn store_file() -> String {
    if crate::engine::portable_dir().is_none() {
        return "phone.json".into();
    }
    let pc: String = pc_name().chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').collect();
    format!("phone-{pc}.json")
}

fn save_store(dir: &Path, store: &Store) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let tmp = dir.join(format!("{}.tmp", store_file()));
    std::fs::write(&tmp, serde_json::to_vec_pretty(store)?)?;
    std::fs::rename(tmp, dir.join(store_file()))
}

/// The saved store, or a new certificate the first time. A file that can't be read is left
/// alone (Settings offers to start over): writing over it would unpair every phone.
fn open_store(dir: &Path) -> Result<Store, String> {
    let path: PathBuf = dir.join(store_file());
    match std::fs::read(&path) {
        Ok(bytes) => {
            let store: Store = serde_json::from_slice(&bytes).map_err(|e| format!("{}: {e}", path.display()))?;
            private_key(&store)?;
            Ok(store)
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            let made = rcgen::generate_simple_self_signed(vec!["downtrail.local".to_string()]).map_err(|e| e.to_string())?;
            let key = vault::lock(&made.signing_key.serialize_der()).ok_or("Windows couldn't protect the key")?;
            let store = Store { cert: hex(made.cert.der()), key: hex(&key), phones: Vec::new() };
            save_store(dir, &store).map_err(|e| e.to_string())?;
            Ok(store)
        }
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

fn private_key(store: &Store) -> Result<Vec<u8>, String> {
    unhex(&store.key).and_then(|k| vault::open(&k)).ok_or_else(|| "the phone key is damaged, or was made on another PC".into())
}

/// Windows' data protection: what it locks only this account on this PC can open, so a copy
/// of the file is no use elsewhere.
#[cfg(windows)]
mod vault {
    #[repr(C)]
    struct Blob {
        len: u32,
        data: *mut u8,
    }

    type Protect = unsafe extern "system" fn(*const Blob, *const u16, *const Blob, *const u8, *const u8, u32, *mut Blob) -> i32;

    #[link(name = "crypt32")]
    extern "system" {
        fn CryptProtectData(data: *const Blob, name: *const u16, entropy: *const Blob, reserved: *const u8, prompt: *const u8, flags: u32, out: *mut Blob) -> i32;
        fn CryptUnprotectData(data: *const Blob, name: *const u16, entropy: *const Blob, reserved: *const u8, prompt: *const u8, flags: u32, out: *mut Blob) -> i32;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn LocalFree(memory: *mut u8) -> *mut u8;
    }

    const NO_PROMPT: u32 = 1;

    fn run(call: Protect, data: &[u8]) -> Option<Vec<u8>> {
        let input = Blob { len: data.len() as u32, data: data.as_ptr() as *mut u8 };
        let mut out = Blob { len: 0, data: std::ptr::null_mut() };
        let null = std::ptr::null;
        // SAFETY: the input is only read; the output is Windows' own buffer, freed below.
        if unsafe { call(&input, std::ptr::null(), std::ptr::null(), null(), null(), NO_PROMPT, &mut out) } == 0 || out.data.is_null() {
            return None;
        }
        let result = unsafe { std::slice::from_raw_parts(out.data, out.len as usize) }.to_vec();
        unsafe { LocalFree(out.data) };
        Some(result)
    }

    pub fn lock(data: &[u8]) -> Option<Vec<u8>> {
        run(CryptProtectData, data)
    }

    pub fn open(data: &[u8]) -> Option<Vec<u8>> {
        run(CryptUnprotectData, data)
    }
}

#[cfg(not(windows))]
mod vault {
    pub fn lock(data: &[u8]) -> Option<Vec<u8>> {
        Some(data.to_vec())
    }
    pub fn open(data: &[u8]) -> Option<Vec<u8>> {
        Some(data.to_vec())
    }
}

fn tls_config(store: &Store) -> Result<rustls::ServerConfig, String> {
    let bad = || "phone.json holds no usable certificate".to_string();
    let cert = CertificateDer::from(unhex(&store.cert).ok_or_else(bad)?);
    let key = PrivateKeyDer::try_from(private_key(store)?).map_err(|_| bad())?;
    rustls::ServerConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
        .with_safe_default_protocol_versions()
        .map_err(|e| e.to_string())?
        .with_no_client_auth()
        .with_single_cert(vec![cert], key)
        .map_err(|e| e.to_string())
}

/// Where the listener binds. A test copy (`BYTERUSH_DATA_DIR`) may keep it to this PC with
/// `BYTERUSH_PHONE_BIND=127.0.0.1`, which also keeps Windows Firewall from asking.
fn bind_ip() -> IpAddr {
    std::env::var("BYTERUSH_PHONE_BIND")
        .ok()
        .filter(|_| crate::engine::isolated())
        .and_then(|v| v.parse().ok())
        .unwrap_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED))
}

/// This PC's addresses on its local networks, for the phone to try in turn: first the one
/// each private range would be reached from (connecting a UDP socket only picks a route;
/// nothing is sent), then every other adapter's, so a VPN can't hide the home network.
fn lan_addresses() -> Vec<IpAddr> {
    let bound = bind_ip();
    if !bound.is_unspecified() {
        return vec![bound];
    }
    let routed = ["192.168.0.1", "10.0.0.1", "172.16.0.1", "8.8.8.8"].into_iter().filter_map(|target| {
        let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
        socket.connect((target, 9)).ok()?;
        Some(socket.local_addr().ok()?.ip())
    });
    let named = (pc_name().as_str(), 0u16).to_socket_addrs().map(|a| a.map(|a| a.ip()).collect::<Vec<_>>()).unwrap_or_default();
    let mut out = Vec::new();
    for ip in routed.chain(named) {
        let usable = matches!(ip, IpAddr::V4(v) if !v.is_loopback() && !v.is_link_local()) && local_peer(ip);
        if usable && !out.contains(&ip) {
            out.push(ip);
        }
    }
    out.truncate(6);
    out
}

/// Whether one of Windows Firewall's rules (as the registry keeps them) blocks `exe` from
/// being reached.
fn rules_block(rules: impl Iterator<Item = String>, exe: &str) -> bool {
    let expand = |path: &str| {
        let mut out = String::new();
        for (i, part) in path.split('%').enumerate() {
            match std::env::var(part) {
                Ok(v) if i % 2 == 1 => out.push_str(&v),
                _ => out.push_str(part),
            }
        }
        out.to_lowercase()
    };
    let exe = exe.to_lowercase();
    rules.into_iter().any(|rule| {
        let parts: Vec<&str> = rule.split('|').collect();
        ["Action=Block", "Dir=In", "Active=TRUE"].iter().all(|p| parts.contains(p))
            && parts.iter().filter_map(|p| p.strip_prefix("App=")).any(|app| expand(app) == exe)
    })
}

#[cfg(windows)]
fn firewall_blocks() -> bool {
    use winreg::{enums::HKEY_LOCAL_MACHINE, types::FromRegValue, RegKey};
    let Ok(exe) = std::env::current_exe() else { return false };
    let path = r"SYSTEM\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy\FirewallRules";
    let Ok(key) = RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey(path) else { return false };
    let rules = key.enum_values().filter_map(|v| String::from_reg_value(&v.ok()?.1).ok());
    rules_block(rules, &exe.to_string_lossy())
}

#[cfg(not(windows))]
fn firewall_blocks() -> bool {
    false
}

/// The commands that let phones reach `exe`: its own inbound rules go (a "block" one, made by
/// answering Windows' prompt with Cancel, would beat any "allow"), then one allows TCP from
/// this network and the VPN range only.
fn firewall_commands(exe: &str) -> String {
    format!(
        "/d /s /c \"netsh advfirewall firewall delete rule name=all dir=in program=\"{exe}\" & netsh advfirewall firewall add rule name=\"Downtrail phone\" dir=in action=allow program=\"{exe}\" protocol=TCP remoteip=localsubnet,100.64.0.0/10 enable=yes\""
    )
}

/// Loopback, a home or office network, link-local, or the shared range VPNs such as
/// Tailscale use.
fn local_peer(ip: IpAddr) -> bool {
    match ip.to_canonical() {
        IpAddr::V4(v) => v.is_loopback() || v.is_private() || v.is_link_local() || (v.octets()[0] == 100 && (v.octets()[1] & 0xc0) == 64),
        IpAddr::V6(v) => v.is_loopback() || (v.segments()[0] & 0xfe00) == 0xfc00 || (v.segments()[0] & 0xffc0) == 0xfe80,
    }
}

fn pc_name() -> String {
    std::env::var("COMPUTERNAME").unwrap_or_else(|_| "PC".into())
}

impl Engine {
    pub fn phone_state(&self) -> IntegrationState {
        self.phone().state.lock().clone().unwrap_or(IntegrationState::Disabled)
    }

    pub(crate) fn restart_phone(&self) {
        let p = self.phone();
        if let Some(t) = p.cancel.lock().take() {
            t.cancel();
        }
        *p.pairing.lock() = None;
        let s = self.settings();
        if !s.phone {
            *p.state.lock() = Some(IntegrationState::Disabled);
            return;
        }
        if s.integration && s.phone_port == s.port {
            *p.state.lock() = Some(IntegrationState::Failed(crate::i18n::tr("set.phone_same_port").into()));
            return;
        }
        let token = CancellationToken::new();
        *p.cancel.lock() = Some(token.clone());
        *p.state.lock() = Some(IntegrationState::Starting);
        self.handle().spawn(serve(self.clone(), SocketAddr::new(bind_ip(), s.phone_port), token));
    }

    /// The store, opening it the first time.
    fn open_slot<'a>(&self, slot: &'a mut Option<Store>) -> Result<&'a mut Store, String> {
        if slot.is_none() {
            *slot = Some(open_store(&self.data_dir_path())?);
        }
        slot.as_mut().ok_or_else(|| "no pairing file".into())
    }

    /// Runs `change` on the paired phones and saves them.
    fn change_phones(&self, change: impl FnOnce(&mut Vec<Paired>)) -> Result<(), String> {
        let mut slot = self.phone().store.lock();
        let mut store = self.open_slot(&mut slot)?.clone();
        change(&mut store.phones);
        save_store(&self.data_dir_path(), &store).map_err(|e| e.to_string())?;
        *slot = Some(store);
        Ok(())
    }

    /// The paired phones, oldest first.
    pub fn phones(&self) -> Vec<Paired> {
        let mut slot = self.phone().store.lock();
        if slot.is_none() && !self.phone().looked.swap(true, Relaxed) && self.data_dir_path().join(store_file()).exists() {
            let _ = self.open_slot(&mut slot);
        }
        let mut phones = slot.as_ref().map(|s| s.phones.clone()).unwrap_or_default();
        let seen = self.phone().seen.lock();
        for p in &mut phones {
            p.seen = seen.get(&p.id).copied().unwrap_or(0).max(p.seen);
        }
        phones
    }

    /// Notes that a phone was heard from. The file is written at most once a minute for it.
    fn saw_phone(&self, id: &str) {
        let now = crate::util::now_unix();
        self.phone().seen.lock().insert(id.to_string(), now);
        let stale = self.phone().store.lock().as_ref().is_some_and(|s| s.phones.iter().any(|p| p.id == id && now - p.seen >= 60));
        if stale {
            let _ = self.change_phones(|phones| {
                if let Some(p) = phones.iter_mut().find(|p| p.id == id) {
                    p.seen = now;
                }
            });
        }
    }

    /// Whether this phone is showing the list right now.
    pub fn phone_watching(&self, id: &str) -> bool {
        self.phone().streams.lock().get(id).is_some_and(|t| !t.is_cancelled())
    }

    /// How many phones are showing the list right now.
    pub fn phones_watching(&self) -> usize {
        // News streams (a phone in a pocket, waiting to be told) don't count.
        self.phone().streams.lock().iter().filter(|(key, t)| !key.ends_with("/news") && !t.is_cancelled()).count()
    }

    pub fn rename_phone(&self, id: &str, name: &str) -> Result<(), String> {
        let name = clean_name(name);
        if name.is_empty() {
            return Ok(());
        }
        self.change_phones(|phones| {
            if let Some(p) = phones.iter_mut().find(|p| p.id == id) {
                p.name = name;
            }
        })
    }

    pub fn set_watch_only(&self, id: &str, on: bool) -> Result<(), String> {
        self.change_phones(|phones| {
            if let Some(p) = phones.iter_mut().find(|p| p.id == id) {
                p.watch_only = on;
            }
        })
    }

    /// Unpairs a phone: its token stops working, and an open event stream ends.
    pub fn remove_phone(&self, id: &str) -> Result<(), String> {
        self.change_phones(|phones| phones.retain(|p| p.id != id))
    }

    pub fn remove_all_phones(&self) -> Result<(), String> {
        self.change_phones(Vec::clear)
    }

    /// Whether the pairing file is there but can't be used.
    pub fn phone_file_damaged(&self) -> bool {
        matches!(self.phone_state(), IntegrationState::Failed(_))
            && self.phone().store.lock().is_none()
            && self.data_dir_path().join(store_file()).exists()
    }

    /// Sets the unusable pairing file aside and begins again: every phone pairs anew.
    pub fn reset_phones(&self) -> Result<(), String> {
        let path = self.data_dir_path().join(store_file());
        std::fs::rename(&path, path.with_extension("json.bad")).map_err(|e| e.to_string())?;
        *self.phone().store.lock() = None;
        self.phone().looked.store(false, Relaxed);
        self.restart_phone();
        Ok(())
    }

    /// Whether Windows Firewall blocks phones from reaching this copy. Asked every few
    /// seconds at most.
    pub fn phone_blocked(&self) -> bool {
        if !bind_ip().is_unspecified() {
            return false;
        }
        let mut last = self.phone().blocked.lock();
        match *last {
            Some((at, blocked)) if at.elapsed() < Duration::from_secs(5) => blocked,
            _ => {
                let blocked = firewall_blocks();
                *last = Some((Instant::now(), blocked));
                blocked
            }
        }
    }

    /// Adds the firewall rule for this program. Windows asks for an administrator first.
    pub fn allow_through_firewall(&self) {
        let Ok(exe) = std::env::current_exe() else { return };
        // A "%" would be expanded by cmd; such a folder is left to Windows' own settings.
        let exe = exe.to_string_lossy().into_owned();
        if exe.contains(['%', '"']) {
            return;
        }
        crate::win32::run_elevated("cmd.exe", &firewall_commands(&exe));
        *self.phone().blocked.lock() = None;
    }

    /// Makes a new pairing code (the one before it stops working).
    pub fn start_pairing(&self) {
        let IntegrationState::Listening(port) = self.phone_state() else { return };
        let Ok(code) = random::<16>() else { return };
        let Some(cert) = self.phone().store.lock().as_ref().and_then(|s| unhex(&s.cert)) else { return };
        let mut q = url::form_urlencoded::Serializer::new(String::new());
        q.append_pair("v", &VERSION.to_string());
        for ip in lan_addresses() {
            q.append_pair("h", &ip.to_string());
        }
        q.append_pair("p", &port.to_string()).append_pair("f", &sha256(&cert)).append_pair("c", &code).append_pair("n", &pc_name());
        let link = format!("downtrail://pair?{}", q.finish());
        *self.phone().pairing.lock() = Some((code, Instant::now() + CODE_LIFE, link));
    }

    pub fn cancel_pairing(&self) {
        *self.phone().pairing.lock() = None;
    }

    /// The code on offer, if it still works.
    pub fn pairing(&self) -> Option<Pairing> {
        let pairing = self.phone().pairing.lock();
        let (_, until, link) = pairing.as_ref()?;
        let left = until.checked_duration_since(Instant::now())?;
        Some(Pairing { link: link.clone(), seconds_left: left.as_secs() + 1 })
    }

    /// Trades a pairing code for a token. The code is used up by the first right answer.
    fn pair(&self, code: &str, name: &str) -> Result<(String, String), (&'static str, &'static str)> {
        {
            let mut pairing = self.phone().pairing.lock();
            let good = pairing.as_ref().is_some_and(|(c, until, _)| *until > Instant::now() && sha256(c.as_bytes()) == sha256(code.as_bytes()));
            if !good {
                return Err(("403 Forbidden", "that code doesn't work"));
            }
            if self.phones().len() >= MAX_PHONES {
                return Err(("409 Conflict", "too many phones are paired"));
            }
            *pairing = None;
        }
        let failed = ("500 Internal Server Error", "couldn't save the pairing");
        let token = random::<32>().map_err(|_| failed)?;
        let id = random::<8>().map_err(|_| failed)?;
        let clean = clean_name(name);
        let name = if clean.is_empty() { "Phone".to_string() } else { clean };
        let phone = Paired {
            id: id.clone(),
            name: name.clone(),
            token: sha256(token.as_bytes()),
            paired: crate::util::now_unix(),
            seen: crate::util::now_unix(),
            watch_only: false,
        };
        self.change_phones(|phones| phones.push(phone)).map_err(|_| failed)?;
        self.push_event(Event::PhonePaired { id: id.clone(), name });
        Ok((token, id))
    }

    fn paired_with(&self, token_hash: &str) -> Option<Paired> {
        self.phones().into_iter().find(|p| p.token == token_hash)
    }

    /// `POST /add`. A link to a file is added at once, with the folder and site rules the New
    /// download dialog would use; anything else opens that dialog on the PC.
    async fn phone_add(&self, phone: &Paired, body: &Value) -> Result<Value, (&'static str, &'static str)> {
        if !counted(&self.phone().adds, phone.id.clone(), MAX_ADDS) {
            return Err(("429 Too Many Requests", "wait a minute"));
        }
        let url = body["url"].as_str().unwrap_or("").trim().to_string();
        // The parsed scheme is lower case, whatever was typed ("HTTPS://").
        let web = url::Url::parse(&url).is_ok_and(|u| matches!(u.scheme(), "http" | "https" | "ftp" | "ftps" | "ftpes"));
        if !web || url.len() > MAX_LINK || url.chars().any(|c| c.is_control() || c == ' ') {
            return Err(("400 Bad Request", "not a link this can download"));
        }
        let queue = match &body["queue"] {
            Value::Null => None,
            v => Some(v.as_u64().filter(|id| self.queues().iter().any(|q| q.id == *id)).ok_or(("404 Not Found", "no such queue"))?),
        };
        let listed = ("409 Conflict", "already in the list");
        if !self.existing_links(std::slice::from_ref(&url)).is_empty() {
            return Err(listed);
        }
        let Some(info) = self.look_before_start(&url).await else {
            self.ask_to_add(url);
            return Ok(json!({"v": VERSION, "added": false, "asked": true}));
        };
        // Looking took a moment: the same link may have come in meanwhile.
        if !self.existing_links(std::slice::from_ref(&url)).is_empty() {
            return Err(listed);
        }
        let start = body["later"].as_bool() != Some(true);
        let Some((options, limit)) = crate::ui::quick_options(url, info.file_name, &self.settings(), queue, start) else {
            return Err(("400 Bad Request", "not a link this can download"));
        };
        let id = self.add(options);
        if limit > 0 {
            self.set_speed_limit(&[id], limit);
        }
        if let Some(item) = self.items().into_iter().find(|i| i.id == id) {
            let file = item.rec.lock().file_name.clone();
            self.push_event(Event::PhoneAdded { name: phone.name.clone(), file });
        }
        Ok(json!({"v": VERSION, "added": true, "id": id}))
    }

    /// `POST /action`, `/queue` and `/pause`.
    fn phone_command(&self, phone: &Paired, path: &str, body: &Value) -> Result<Value, (&'static str, &'static str)> {
        let tell = |what| self.push_event(Event::PhoneDid { name: phone.name.clone(), what });
        let bad = ("400 Bad Request", "not a command this takes");
        match path {
            "/action" => {
                let id = body["id"].as_u64().ok_or(bad)?;
                let item = self.items().into_iter().find(|i| i.id == id).ok_or(("404 Not Found", "no such download"))?;
                let (status, file) = {
                    let r = item.rec.lock();
                    (r.status.clone(), r.file_name.clone())
                };
                match body["do"].as_str().ok_or(bad)? {
                    "pause" => {
                        self.pause(id);
                        tell(PhoneDeed::Paused(file));
                    }
                    "resume" | "retry" if status != Status::Completed => self.start(id),
                    "resume" | "retry" => return Err(("409 Conflict", "it has finished")),
                    // Off the list only: a phone never deletes a file. The PC can undo it.
                    "remove" => tell(PhoneDeed::Removed(self.remove_for_undo(&[id]))),
                    _ => return Err(bad),
                }
            }
            "/queue" => {
                let (id, run) = (body["id"].as_u64().ok_or(bad)?, body["run"].as_bool().ok_or(bad)?);
                let name = self.queues().iter().find(|q| q.id == id).map(|q| q.display_name().to_string()).ok_or(("404 Not Found", "no such queue"))?;
                if run {
                    self.start_queue(id);
                } else {
                    self.stop_queue(id);
                    tell(PhoneDeed::StoppedQueue(name));
                }
            }
            _ => {
                let minutes = body["minutes"].as_u64().filter(|m| [0, 30, 60, 120].contains(m)).ok_or(bad)?;
                self.pause_for(if minutes == 0 { 0 } else { crate::util::now_unix() + minutes as i64 * 60 });
                if minutes > 0 {
                    tell(PhoneDeed::PausedAll(minutes));
                }
            }
        }
        Ok(json!({"v": VERSION, "ok": true}))
    }

    /// What a phone that isn't showing the list is told: the downloads that finished in the
    /// last day and those that failed, the newest 50 of each. A failure that will be retried
    /// by itself isn't one yet. The phone keeps what it has seen, so what happened while it
    /// was away is still new to it.
    pub(crate) fn phone_news(&self) -> Value {
        let since = crate::util::now_unix() - 24 * 3600;
        let (mut done, mut failed) = (Vec::new(), Vec::new());
        for item in self.items().iter().rev() {
            let retrying = item.retry_at().is_some();
            let r = item.rec.lock();
            match &r.status {
                Status::Completed if done.len() < 50 => {
                    if let Some(at) = r.completed_at.filter(|at| *at >= since) {
                        done.push(json!({"id": r.id, "name": r.file_name, "at": at}));
                    }
                }
                Status::Failed(why) if !retrying && failed.len() < 50 => {
                    failed.push(json!({"id": r.id, "name": r.file_name, "error": scrubbed(why), "at": r.failed_at}));
                }
                _ => {}
            }
        }
        json!({"v": VERSION, "pc": pc_name(), "done": done, "failed": failed})
    }

    /// `phone_list` for one phone: with whether it may only watch.
    fn list_for(&self, id: &str) -> Value {
        let mut list = self.phone_list();
        if self.phones().iter().any(|p| p.id == id && p.watch_only) {
            list["watch_only"] = true.into();
        }
        list
    }

    /// The list as the phone gets it. No cookies, headers, sign-ins or full addresses: only the
    /// site's name, and the last two folders of where the file goes.
    pub(crate) fn phone_list(&self) -> Value {
        let queues = self.queues();
        let mut speed = 0.0;
        let downloads: Vec<Value> = self.items().iter().map(|i| download_json(i, &queues, &mut speed)).collect();
        json!({
            "v": VERSION,
            "pc": pc_name(),
            "app": env!("CARGO_PKG_VERSION"),
            "speed": speed as u64,
            "paused_until": self.snoozed_until(),
            "free": crate::win32::disk_free(&self.settings().download_dir),
            "queues": queues.iter().map(|q| json!({"id": q.id, "name": q.display_name(), "running": q.active})).collect::<Vec<_>>(),
            "downloads": downloads,
        })
    }
}

fn download_json(item: &Item, queues: &[Queue], total_speed: &mut f64) -> Value {
    let running = item.is_running();
    let speed = if running { item.stats.lock().speed } else { 0.0 };
    *total_speed += speed;
    let r = item.rec.lock();
    let done = r.downloaded();
    let queue = r.queue_id.and_then(|id| queues.iter().find(|q| q.id == id));
    let state = match &r.status {
        Status::Completed if item.is_missing() => "missing",
        Status::Completed => "done",
        Status::Failed(_) => "failed",
        Status::Connecting => "connecting",
        Status::Downloading => "downloading",
        Status::Stopped if running => "stopping",
        Status::Stopped if r.start_at.is_some() => "scheduled",
        Status::Stopped if !item.user_paused() && queue.is_some_and(|q| q.active) => "queued",
        Status::Stopped if done == 0 && queue.is_some_and(|q| q.schedule.enabled) => "scheduled",
        Status::Stopped if done > 0 => "paused",
        Status::Stopped => "ready",
    };
    let mut out = json!({
        "id": r.id,
        "name": r.file_name,
        "state": state,
        "done": done,
        "speed": speed as u64,
        "from": r.host(),
        "folder": short_folder(&r.save_dir),
        "added": r.added_at,
        "connections": r.connections,
    });
    let map = out.as_object_mut().expect("an object");
    let mut put = |key: &str, value: Value| {
        map.insert(key.to_string(), value);
    };
    // Its place among those waiting: the lowest starts next.
    if state == "queued" {
        put("next", r.queue_key().into());
    }
    if let Some(size) = r.total_size {
        put("size", size.into());
        if running && speed >= 1.0 {
            put("eta", ((size.saturating_sub(done) as f64 / speed) as u64).into());
        }
    }
    if let Status::Failed(why) = &r.status {
        put("error", scrubbed(why).into());
    }
    if let Some(q) = queue {
        put("queue", q.id.into());
    }
    if let Some(at) = r.completed_at {
        put("finished", at.into());
    }
    if let Some(at) = r.start_at {
        put("starts", at.into());
    }
    // The parts map: how far each connection's part has got.
    if running && r.segments.len() > 1 && r.segments.iter().all(|s| !s.is_open()) {
        let parts: Vec<f64> = r
            .segments
            .iter()
            .map(|s| (s.downloaded as f64 / s.end.saturating_sub(s.start).max(1) as f64).min(1.0))
            .map(|f| (f * 1000.0).round() / 1000.0)
            .collect();
        put("parts", parts.into());
    }
    out
}

/// "Downloads\Compressed": enough to tell where it went, without the account's name.
fn short_folder(dir: &Path) -> String {
    let names: Vec<String> = dir
        .components()
        .filter_map(|c| match c {
            std::path::Component::Normal(n) => Some(n.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect();
    // Under C:\Users\<name>, the name is left out.
    let skip = if names.first().is_some_and(|n| n.eq_ignore_ascii_case("Users")) { 2 } else { 0 };
    let rest = &names[skip.min(names.len())..];
    rest[rest.len().saturating_sub(2)..].join("\\")
}

/// An error message can quote the address, with whatever key is in it, or a file's full path,
/// with the account's name in it. Neither goes to the phone.
fn scrubbed(message: &str) -> String {
    let message = message.split(' ').map(|w| if w.contains("://") { "(link)" } else { w }).collect::<Vec<_>>().join(" ");
    let bytes = message.as_bytes();
    // `C:\…` or `\\server\…`.
    let path_at = |i: usize| match &bytes[i..] {
        [b'\\', b'\\', ..] => true,
        [drive, b':', b'\\' | b'/', ..] => drive.is_ascii_alphabetic() && (i == 0 || !bytes[i - 1].is_ascii_alphanumeric()),
        _ => false,
    };
    let (mut out, mut kept) = (String::new(), 0);
    let mut i = 0;
    while i < bytes.len() {
        if path_at(i) {
            // A path may hold spaces, but never ": ", which is where the reason starts.
            let end = message[i..].find(": ").map_or(message.len(), |n| i + n);
            out.push_str(&message[kept..i]);
            out.push_str("(file)");
            (kept, i) = (end, end);
        } else {
            i += 1;
        }
    }
    out.push_str(&message[kept..]);
    out
}

pub(crate) async fn serve(engine: Engine, addr: SocketAddr, cancel: CancellationToken) {
    let fail = |e: String| {
        *engine.phone().state.lock() = Some(IntegrationState::Failed(e));
        engine.repaint();
    };
    let config = {
        let mut slot = engine.phone().store.lock();
        if slot.is_none() {
            match open_store(&engine.data_dir_path()) {
                Ok(s) => *slot = Some(s),
                Err(e) => return fail(e),
            }
        }
        slot.as_ref().map(tls_config)
    };
    let acceptor = match config {
        Some(Ok(c)) => TlsAcceptor::from(Arc::new(c)),
        Some(Err(e)) => return fail(e),
        None => return,
    };
    let listener = match bind_freed(addr).await {
        Ok(l) => l,
        Err(e) => return fail(e.to_string()),
    };
    if cancel.is_cancelled() {
        return;
    }
    *engine.phone().state.lock() = Some(IntegrationState::Listening(addr.port()));
    engine.repaint();
    let room = Arc::new(tokio::sync::Semaphore::new(MAX_CONNECTIONS));
    let held: Arc<Mutex<HashMap<IpAddr, u32>>> = Default::default();
    loop {
        let (sock, peer) = tokio::select! {
            _ = cancel.cancelled() => break,
            res = listener.accept() => match res {
                Ok(pair) => pair,
                Err(_) => {
                    tokio::time::sleep(Duration::from_millis(100)).await;
                    continue;
                }
            },
        };
        if !local_peer(peer.ip()) {
            continue;
        }
        let Ok(permit) = room.clone().try_acquire_owned() else { continue };
        let Some(share) = Share::take(&held, peer.ip()) else { continue };
        let (engine, acceptor, cancel) = (engine.clone(), acceptor.clone(), cancel.clone());
        tokio::spawn(async move {
            let _held = (permit, share);
            let talk = async {
                let mut tls = tokio::time::timeout(REQUEST_TIME, acceptor.accept(sock)).await??;
                handle(&engine, peer.ip(), &mut tls).await?;
                Ok::<(), std::io::Error>(())
            };
            tokio::select! {
                _ = cancel.cancelled() => {}
                _ = talk => {}
            }
        });
    }
}

/// Binds `addr`, waiting up to a second while it is in use: on a restart the listener before
/// this one may not have closed yet.
async fn bind_freed(addr: SocketAddr) -> std::io::Result<TcpListener> {
    for _ in 0..20 {
        match TcpListener::bind(addr).await {
            Err(e) if e.kind() == std::io::ErrorKind::AddrInUse => tokio::time::sleep(Duration::from_millis(50)).await,
            other => return other,
        }
    }
    TcpListener::bind(addr).await
}

/// One of the connections an address may hold at once; given back when dropped.
struct Share(Arc<Mutex<HashMap<IpAddr, u32>>>, IpAddr);

impl Share {
    fn take(held: &Arc<Mutex<HashMap<IpAddr, u32>>>, ip: IpAddr) -> Option<Self> {
        let mut map = held.lock();
        let n = map.entry(ip).or_insert(0);
        if *n >= PER_ADDRESS {
            return None;
        }
        *n += 1;
        Some(Share(held.clone(), ip))
    }
}

impl Drop for Share {
    fn drop(&mut self) {
        let mut map = self.0.lock();
        if let Some(n) = map.get_mut(&self.1) {
            *n -= 1;
            if *n == 0 {
                map.remove(&self.1);
            }
        }
    }
}

/// Counts one more for `key` this minute; false once that is over `most`.
fn counted(map: &Mutex<HashMap<String, (u32, Instant)>>, key: String, most: u32) -> bool {
    let mut map = map.lock();
    map.retain(|_, (_, since)| since.elapsed() < Duration::from_secs(60));
    let n = &mut map.entry(key).or_insert((0, Instant::now())).0;
    *n += 1;
    *n <= most
}

struct Request {
    method: String,
    path: String,
    origin: bool,
    token: Option<String>,
    body: Vec<u8>,
}

/// Reads one request, or says how to refuse it.
async fn read_request<S: AsyncRead + Unpin>(sock: &mut S) -> std::io::Result<Result<Request, &'static str>> {
    const BAD: &str = "400 Bad Request";
    let mut buf = Vec::with_capacity(1024);
    let mut chunk = [0u8; 1024];
    let head_end = loop {
        if let Some(p) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break p + 4;
        }
        if buf.len() > MAX_HEAD {
            return Ok(Err("431 Request Header Fields Too Large"));
        }
        let n = sock.read(&mut chunk).await?;
        if n == 0 {
            return Ok(Err(BAD));
        }
        buf.extend_from_slice(&chunk[..n]);
    };
    if head_end > MAX_HEAD {
        return Ok(Err("431 Request Header Fields Too Large"));
    }
    let Ok(head) = std::str::from_utf8(&buf[..head_end]) else { return Ok(Err(BAD)) };
    let mut lines = head.split("\r\n");
    let first: Vec<&str> = lines.next().unwrap_or("").split(' ').collect();
    let [method, target, version] = first[..] else { return Ok(Err(BAD)) };
    if !version.starts_with("HTTP/1.") || !target.starts_with('/') {
        return Ok(Err(BAD));
    }
    let (mut origin, mut token, mut length) = (false, None, None);
    for line in lines.filter(|l| !l.is_empty()) {
        let Some((name, value)) = line.split_once(':') else { return Ok(Err(BAD)) };
        let value = value.trim();
        match name.to_ascii_lowercase().as_str() {
            "origin" => origin = true,
            "authorization" => token = value.strip_prefix("Bearer ").map(str::to_string),
            "content-length" => match value.parse::<usize>() {
                Ok(n) if length.is_none() => length = Some(n),
                _ => return Ok(Err(BAD)),
            },
            "transfer-encoding" => return Ok(Err(BAD)),
            _ => {}
        }
    }
    let length = length.unwrap_or(0);
    if length > MAX_BODY {
        return Ok(Err("413 Content Too Large"));
    }
    let (method, path) = (method.to_string(), target.split('?').next().unwrap_or("/").to_string());
    while buf.len() < head_end + length {
        let n = sock.read(&mut chunk).await?;
        if n == 0 {
            return Ok(Err(BAD));
        }
        buf.extend_from_slice(&chunk[..n]);
    }
    Ok(Ok(Request { method, path, origin, token, body: buf[head_end..head_end + length].to_vec() }))
}

async fn reply<S: AsyncWrite + Unpin>(sock: &mut S, status: &str, body: &Value) -> std::io::Result<()> {
    let body = body.to_string();
    let head = format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nCache-Control: no-store\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    tokio::time::timeout(REQUEST_TIME, async {
        sock.write_all(head.as_bytes()).await?;
        sock.write_all(body.as_bytes()).await?;
        sock.shutdown().await
    })
    .await?
}

async fn refuse<S: AsyncWrite + Unpin>(sock: &mut S, status: &str, why: &str) -> std::io::Result<()> {
    reply(sock, status, &json!({"v": VERSION, "error": why})).await
}

/// Whether `peer` has guessed wrong too often in the last minute; `fail` counts one more.
fn too_many(phone: &Phone, peer: IpAddr, fail: bool) -> bool {
    let mut fails = phone.fails.lock();
    fails.retain(|_, (_, since)| since.elapsed() < Duration::from_secs(60));
    if fail {
        fails.entry(peer).or_insert((0, Instant::now())).0 += 1;
    }
    fails.get(&peer).is_some_and(|(n, _)| *n >= MAX_FAILS)
}

async fn handle<S: AsyncRead + AsyncWrite + Unpin>(engine: &Engine, peer: IpAddr, sock: &mut S) -> std::io::Result<()> {
    let request = tokio::time::timeout(REQUEST_TIME, read_request(sock)).await??;
    if too_many(engine.phone(), peer, false) {
        return refuse(sock, "429 Too Many Requests", "wait a minute").await;
    }
    let r = match request {
        Ok(r) => r,
        Err(status) => return refuse(sock, status, "not a request this takes").await,
    };
    // A browser says where it comes from; the app has no reason to.
    if r.origin {
        return refuse(sock, "403 Forbidden", "not for web pages").await;
    }
    if r.method == "POST" && r.path == "/pair" {
        let body: Value = serde_json::from_slice(&r.body).unwrap_or(Value::Null);
        let (Some(v), Some(code)) = (body["v"].as_u64(), body["code"].as_str()) else {
            return refuse(sock, "400 Bad Request", "not a pairing request").await;
        };
        if v != u64::from(VERSION) {
            return refuse(sock, "400 Bad Request", other_version(v)).await;
        }
        if flooded(engine.phone()) {
            return refuse(sock, "429 Too Many Requests", "wait a minute").await;
        }
        return match engine.pair(code, body["name"].as_str().unwrap_or("")) {
            Ok((token, id)) => reply(sock, "200 OK", &json!({"v": VERSION, "token": token, "id": id, "pc": pc_name()})).await,
            Err((status, why)) => {
                too_many(engine.phone(), peer, true);
                refuse(sock, status, why).await
            }
        };
    }
    let token = r.token.as_deref().map(|t| sha256(t.as_bytes()));
    let Some(phone) = token.and_then(|t| engine.paired_with(&t)) else {
        too_many(engine.phone(), peer, true);
        if flooded(engine.phone()) {
            return refuse(sock, "429 Too Many Requests", "wait a minute").await;
        }
        return refuse(sock, "401 Unauthorized", "pair this phone first").await;
    };
    engine.saw_phone(&phone.id);
    let done = match (r.method.as_str(), r.path.as_str()) {
        ("GET", "/list") => return reply(sock, "200 OK", &engine.list_for(&phone.id)).await,
        ("GET", "/events") => {
            let list = || engine.list_for(&phone.id);
            return events(engine, &phone, sock, phone.id.clone(), "list", 15, list).await;
        }
        ("GET", "/news") => {
            // A comment only every 30 seconds: a waiting phone should be woken seldom.
            let news = || engine.phone_news();
            return events(engine, &phone, sock, format!("{}/news", phone.id), "news", 30, news).await;
        }
        ("POST", path @ ("/add" | "/action" | "/queue" | "/pause" | "/unpair")) => {
            let body: Value = serde_json::from_slice(&r.body).unwrap_or(Value::Null);
            match body["v"].as_u64() {
                Some(v) if v != u64::from(VERSION) => Err(("400 Bad Request", other_version(v))),
                None => Err(("400 Bad Request", "not a command this takes")),
                _ if path == "/unpair" => engine
                    .remove_phone(&phone.id)
                    .map(|()| json!({"v": VERSION, "ok": true}))
                    .map_err(|_| ("500 Internal Server Error", "couldn't unpair")),
                _ if phone.watch_only => Err(("403 Forbidden", "this phone may only watch")),
                _ if path == "/add" => engine.phone_add(&phone, &body).await,
                _ => engine.phone_command(&phone, path, &body),
            }
        }
        _ => Err(("404 Not Found", "not found")),
    };
    match done {
        Ok(answer) => reply(sock, "200 OK", &answer).await,
        Err((status, why)) => refuse(sock, status, why).await,
    }
}

/// Whether wrong guesses from everyone together are past the limit. A paired phone is
/// still answered then.
fn flooded(phone: &Phone) -> bool {
    phone.fails.lock().values().map(|(n, _)| n).sum::<u32>() > MAX_FAILS_ALL
}

/// An open event stream: forgotten when it ends, however it ends.
struct Open<'a> {
    engine: &'a Engine,
    phone: &'a str,
    key: String,
    mine: CancellationToken,
}

impl Drop for Open<'_> {
    fn drop(&mut self) {
        // A newer stream under this key cancelled this one, and stays.
        if !self.mine.is_cancelled() {
            self.engine.phone().streams.lock().remove(&self.key);
        }
        self.engine.saw_phone(self.phone);
        self.engine.repaint();
    }
}

/// Server-sent events: what `make` gives, sent as `event` whenever it changes (looked at
/// every second), and a comment after `quiet_for` unchanged seconds so both ends notice a
/// lost connection.
async fn events<S: AsyncWrite + Unpin>(
    engine: &Engine,
    phone: &Paired,
    sock: &mut S,
    key: String,
    event: &str,
    quiet_for: u32,
    make: impl Fn() -> Value,
) -> std::io::Result<()> {
    // One stream of a kind for each phone: a new one ends the one before.
    let mine = CancellationToken::new();
    if let Some(old) = engine.phone().streams.lock().insert(key.clone(), mine.clone()) {
        old.cancel();
    }
    let _open = Open { engine, phone: &phone.id, key, mine: mine.clone() };
    engine.repaint();
    let head = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n";
    sock.write_all(head.as_bytes()).await?;
    let mut last = String::new();
    let mut quiet = 0u32;
    while !mine.is_cancelled() && engine.paired_with(&phone.token).is_some() {
        let now = make().to_string();
        let out = if now != last {
            quiet = 0;
            let out = format!("event: {event}\ndata: {now}\n\n");
            last = now;
            Some(out)
        } else {
            quiet += 1;
            (quiet % quiet_for == 0).then(|| ": still here\n\n".to_string())
        };
        if let Some(out) = out {
            tokio::time::timeout(REQUEST_TIME, async {
                sock.write_all(out.as_bytes()).await?;
                sock.flush().await
            })
            .await??;
        }
        tokio::select! {
            _ = mine.cancelled() => {}
            _ = tokio::time::sleep(Duration::from_secs(1)) => {}
        }
    }
    sock.shutdown().await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_local_addresses_are_answered() {
        for ip in ["127.0.0.1", "192.168.1.20", "10.1.2.3", "172.20.0.9", "169.254.1.1", "100.100.4.4", "::1", "fe80::1", "fd00::1", "::ffff:192.168.0.2"] {
            assert!(local_peer(ip.parse().unwrap()), "{ip}");
        }
        for ip in ["8.8.8.8", "100.128.0.1", "172.32.0.1", "2001:db8::1", "::ffff:8.8.8.8"] {
            assert!(!local_peer(ip.parse().unwrap()), "{ip}");
        }
    }

    #[test]
    fn a_port_still_closing_is_waited_for() {
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let old = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = old.local_addr().unwrap();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(200));
            drop(old);
        });
        assert!(rt.block_on(bind_freed(addr)).is_ok());
    }

    #[test]
    fn the_firewall_commands_name_this_program_only() {
        let c = firewall_commands(r"C:\Apps & more\Downtrail.exe");
        assert_eq!(c.matches(r#"program="C:\Apps & more\Downtrail.exe""#).count(), 2);
        assert!(c.contains("remoteip=localsubnet,100.64.0.0/10"));
    }

    #[test]
    fn a_blocking_firewall_rule_is_noticed() {
        let rule = |action: &str| format!("v2.31|Action={action}|Active=TRUE|Dir=In|Protocol=6|App=C:\\Apps\\Downtrail.exe|Name=x|");
        let exe = r"c:\apps\downtrail.exe";
        assert!(rules_block([rule("Block")].into_iter(), exe));
        assert!(!rules_block([rule("Allow")].into_iter(), exe));
        assert!(!rules_block([rule("Block")].into_iter(), r"c:\apps\other.exe"));
    }

    #[cfg(windows)]
    #[test]
    fn the_key_is_locked_and_opens_again() {
        let locked = vault::lock(b"a secret key").unwrap();
        assert!(!locked.windows(12).any(|w| w == b"a secret key"));
        assert_eq!(vault::open(&locked).unwrap(), b"a secret key");
        assert_eq!(vault::open(b"not locked"), None);
    }

    #[test]
    fn folders_and_errors_give_nothing_away() {
        assert_eq!(short_folder(Path::new(r"C:\Users\someone\Downloads\Compressed")), r"Downloads\Compressed");
        assert_eq!(short_folder(Path::new(r"C:\Users\someone\Downloads")), "Downloads");
        assert_eq!(short_folder(Path::new(r"D:\a\b\c")), r"b\c");
        assert_eq!(short_folder(Path::new(r"D:\")), "");
        assert_eq!(scrubbed("error sending request for url (https://x.org/f?key=abc)"), "error sending request for url (link)");
        assert_eq!(scrubbed(r"cannot create C:\Users\Some One\Downloads\a.zip: Access is denied. (os error 5)"), "cannot create (file): Access is denied. (os error 5)");
        assert_eq!(scrubbed(r"cannot open \\?\C:\Users\someone\a.zip"), "cannot open (file)");
        assert_eq!(scrubbed("the server said 404: not found"), "the server said 404: not found");
        assert_eq!(unhex(&hex(&[0, 15, 255])), Some(vec![0, 15, 255]));
        assert_eq!(unhex("abc"), None);
    }
}

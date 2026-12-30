use super::*;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

const FORBIDDEN: &[u8] = b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
const TOO_MANY: &[u8] = b"HTTP/1.1 429 Too Many Requests\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";

#[test]
fn rate_limited_server_still_completes_with_fewer_connections() {
    let e = env("ratelimit");
    let data = Arc::new(pattern(6 * 1024 * 1024));
    // Allows 2 downloads at a time (+1 for the probe that may still be closing).
    let port = e.rt.block_on(serve_full(data.clone(), true, 2, None, 3, usize::MAX, 0));
    let id = add(&e, port, 8);
    let rec = wait(&e, id, 60, |i| i.rec.lock().status == Status::Completed);
    assert_eq!(std::fs::read(rec.path()).unwrap(), *data);
}

fn pattern(len: usize) -> Vec<u8> {
    (0..len).map(|i| (i.wrapping_mul(31) ^ (i >> 9)) as u8).collect()
}

/// Minimal HTTP file server. `ranges` toggles Range support; `delay_ms` throttles each 16 KB chunk.
async fn serve(data: Arc<Vec<u8>>, ranges: bool, delay_ms: u64) -> u16 {
    serve_auth(data, ranges, delay_ms, None).await
}

/// Like `serve`, but answers 403 unless the request carries `cookie: <required>`.
async fn serve_auth(data: Arc<Vec<u8>>, ranges: bool, delay_ms: u64, required: Option<&'static str>) -> u16 {
    serve_full(data, ranges, delay_ms, required, usize::MAX, usize::MAX, 0).await
}

/// Full test server: answers 429 while more than `max_conns` downloads are in flight.
async fn serve_full(
    data: Arc<Vec<u8>>,
    ranges: bool,
    delay_ms: u64,
    required: Option<&'static str>,
    max_conns: usize,
    // Ranges starting at or after this byte are served 6x slower (a lagging connection).
    slow_from: usize,
    // 0: any free port.
    bind_port: u16,
) -> u16 {
    let l = TcpListener::bind(("127.0.0.1", bind_port)).await.unwrap();
    let port = l.local_addr().unwrap().port();
    let in_flight = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    tokio::spawn(async move {
        loop {
            let Ok((mut s, _)) = l.accept().await else { return };
            let data = data.clone();
            let in_flight = in_flight.clone();
            tokio::spawn(async move {
                struct Slot(Arc<std::sync::atomic::AtomicUsize>);
                impl Drop for Slot {
                    fn drop(&mut self) {
                        self.0.fetch_sub(1, Relaxed);
                    }
                }
                let _slot = Slot(in_flight.clone());
                if in_flight.fetch_add(1, Relaxed) >= max_conns {
                    let _ = s.write_all(TOO_MANY).await;
                    return;
                }
                let mut buf = [0u8; 8192];
                let mut req = Vec::new();
                loop {
                    let n = s.read(&mut buf).await.unwrap_or(0);
                    if n == 0 {
                        return;
                    }
                    req.extend_from_slice(&buf[..n]);
                    if req.windows(4).any(|w| w == b"\r\n\r\n") {
                        break;
                    }
                }
                let text = String::from_utf8_lossy(&req).to_lowercase();
                let range = text
                    .lines()
                    .find_map(|l| l.strip_prefix("range: bytes="))
                    .map(|r| r.trim().to_string());
                if text.contains("referer: https://reject.me") {
                    return; // drop the connection without answering
                }
                if let Some(c) = required {
                    if !text.contains(&format!("cookie: {c}")) {
                        let _ = s.write_all(FORBIDDEN).await;
                        return;
                    }
                }
                let total = data.len();
                let (status, start, end) = match (ranges, range) {
                    (true, Some(r)) => {
                        let (a, b) = r.split_once('-').unwrap();
                        let a: usize = a.parse().unwrap();
                        let b = if b.is_empty() {
                            total - 1
                        } else {
                            b.parse::<usize>().unwrap().min(total - 1)
                        };
                        (206, a, b + 1)
                    }
                    _ => (200, 0, total),
                };
                let mut head = format!(
                    "HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n",
                    end - start
                );
                if status == 206 {
                    head += &format!("Content-Range: bytes {}-{}/{}\r\n", start, end - 1, total);
                }
                head += "\r\n";
                if s.write_all(head.as_bytes()).await.is_err() {
                    return;
                }
                for chunk in data[start..end].chunks(16 * 1024) {
                    if s.write_all(chunk).await.is_err() {
                        return;
                    }
                    if delay_ms > 0 {
                        let d = if start >= slow_from { delay_ms * 6 } else { delay_ms };
                        tokio::time::sleep(Duration::from_millis(d)).await;
                    }
                }
            });
        }
    });
    port
}

struct Env {
    rt: tokio::runtime::Runtime,
    dir: PathBuf,
    engine: Engine,
}

fn env(name: &str) -> Env {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(4)
        .enable_all()
        .build()
        .unwrap();
    let dir = std::env::temp_dir().join(format!("byterush-test-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let engine = Engine::with_data_file(rt.handle().clone(), dir.join("state.json"));
    Env { rt, dir, engine }
}

fn add(e: &Env, port: u16, conns: u8) -> u64 {
    e.engine.add(AddOptions {
        after: 0,
        checksum: None,
        checksum_source: None,
        find_checksum: false,
        overwrite: false,
        url: format!("http://127.0.0.1:{port}/files/data.bin"),
        file_name: None,
        save_dir: e.dir.clone(),
        connections: conns,
        queue_id: None,
        start: true,
        size_hint: None,
        resumable_hint: false,
        headers: Vec::new(),
    })
}

fn wait(e: &Env, id: u64, secs: u64, cond: impl Fn(&Item) -> bool) -> DownloadRecord {
    let deadline = Instant::now() + Duration::from_secs(secs);
    loop {
        let item = e.engine.items().into_iter().find(|i| i.id == id).unwrap();
        if cond(&item) {
            return item.rec.lock().clone();
        }
        if let Status::Failed(err) = &item.rec.lock().status {
            panic!("download failed: {err}");
        }
        assert!(Instant::now() < deadline, "timed out; status {:?}", item.rec.lock().status);
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn multi_connection_download_is_byte_exact() {
    let e = env("multi");
    let data = Arc::new(pattern(5 * 1024 * 1024 + 12_345));
    // Throttled a little so the parts can be inspected mid-download.
    let port = e.rt.block_on(serve(data.clone(), true, 1));
    let id = add(&e, port, 8);
    let live = wait(&e, id, 30, |i| i.rec.lock().status == Status::Downloading);
    assert!(live.segments.len() >= 8, "expected 8+ parts, got {}", live.segments.len());
    let rec = wait(&e, id, 30, |i| i.rec.lock().status == Status::Completed);
    assert!(rec.resumable);
    assert_eq!(rec.total_size, Some(data.len() as u64));
    // Finished downloads keep only their size, not the part map.
    assert!(rec.segments.is_empty());
    assert_eq!(rec.downloaded(), data.len() as u64);
    assert_eq!(std::fs::read(rec.path()).unwrap(), *data);
    // Marked as coming from the internet, with the link it came from.
    if cfg!(windows) {
        let mark = String::from_utf8(util::read_mark(&rec.path()).expect("a Mark of the Web")).unwrap();
        assert!(mark.starts_with("[ZoneTransfer]\r\nZoneId=3\r\n"), "{mark}");
        assert!(mark.contains(&format!("HostUrl=http://127.0.0.1:{port}/files/data.bin")), "{mark}");
    }
}

#[test]
fn the_mark_of_the_web_leaves_out_sign_in_details() {
    let mark = String::from_utf8(util::web_mark("https://user:secret@example.com/a.zip?x=1", Some("https://example.com/page"))).unwrap();
    assert_eq!(mark, "[ZoneTransfer]\r\nZoneId=3\r\nReferrerUrl=https://example.com/page\r\nHostUrl=https://example.com/a.zip?x=1\r\n");
}

#[test]
fn pause_then_resume_completes_correctly() {
    let e = env("resume");
    let data = Arc::new(pattern(8 * 1024 * 1024));
    // About 3 MB/s per connection so the pause lands mid-download.
    let port = e.rt.block_on(serve(data.clone(), true, 5));
    let id = add(&e, port, 4);
    wait(&e, id, 10, |i| i.rec.lock().downloaded() > 512 * 1024);
    e.engine.pause(id);
    let paused = wait(&e, id, 10, |i| !i.is_running());
    assert_eq!(paused.status, Status::Stopped);
    let done_at_pause = paused.downloaded();
    assert!(done_at_pause > 0 && done_at_pause < data.len() as u64, "paused at {done_at_pause}");

    e.engine.start(id);
    let rec = wait(&e, id, 40, |i| i.rec.lock().status == Status::Completed);
    assert_eq!(std::fs::read(rec.path()).unwrap(), *data);
    assert_eq!(rec.downloaded(), data.len() as u64);
}

/// The file a versioned test server hands out, and its ETag (none: no ETag header).
type Version = Arc<parking_lot::Mutex<(Arc<Vec<u8>>, Option<&'static str>)>>;

/// A ranged file server whose file can be swapped between requests, about 3 MB/s per connection.
async fn serve_versioned(version: Version) -> u16 {
    let l = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
    let port = l.local_addr().unwrap().port();
    tokio::spawn(async move {
        loop {
            let Ok((mut s, _)) = l.accept().await else { return };
            let version = version.clone();
            tokio::spawn(async move {
                let mut buf = [0u8; 8192];
                let mut req = Vec::new();
                loop {
                    let n = s.read(&mut buf).await.unwrap_or(0);
                    if n == 0 {
                        return;
                    }
                    req.extend_from_slice(&buf[..n]);
                    if req.windows(4).any(|w| w == b"\r\n\r\n") {
                        break;
                    }
                }
                let text = String::from_utf8_lossy(&req).to_lowercase();
                let (data, etag) = version.lock().clone();
                let total = data.len();
                let (status, start, end) = match text.lines().find_map(|l| l.strip_prefix("range: bytes=")) {
                    Some(r) => {
                        let (a, b) = r.trim().split_once('-').unwrap();
                        let b = if b.is_empty() { total - 1 } else { b.parse::<usize>().unwrap().min(total - 1) };
                        (206, a.parse::<usize>().unwrap(), b + 1)
                    }
                    None => (200, 0, total),
                };
                let mut head = format!("HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n", end - start);
                if status == 206 {
                    head += &format!("Content-Range: bytes {}-{}/{}\r\n", start, end - 1, total);
                }
                if let Some(tag) = etag {
                    head += &format!("ETag: \"{tag}\"\r\n");
                }
                head += "\r\n";
                if s.write_all(head.as_bytes()).await.is_err() {
                    return;
                }
                for chunk in data[start..end].chunks(16 * 1024) {
                    if s.write_all(chunk).await.is_err() {
                        return;
                    }
                    tokio::time::sleep(Duration::from_millis(5)).await;
                }
            });
        }
    });
    port
}

/// Pauses a download partway, swaps the server's file, resumes, and returns the finished
/// record and whether the log says it started over.
fn resume_after_swap(name: &str, before: (Vec<u8>, Option<&'static str>), after: (Vec<u8>, Option<&'static str>)) -> (DownloadRecord, bool) {
    let e = env(name);
    let version: Version = Arc::new(parking_lot::Mutex::new((Arc::new(before.0), before.1)));
    let port = e.rt.block_on(serve_versioned(version.clone()));
    let id = add(&e, port, 4);
    wait(&e, id, 10, |i| i.rec.lock().downloaded() > 512 * 1024);
    e.engine.pause(id);
    let paused = wait(&e, id, 10, |i| !i.is_running());
    assert!(paused.downloaded() < paused.total_size.unwrap(), "finished before the pause");
    *version.lock() = (Arc::new(after.0), after.1);
    e.engine.start(id);
    let rec = wait(&e, id, 40, |i| i.rec.lock().status == Status::Completed);
    let item = e.engine.items().into_iter().find(|i| i.id == id).unwrap();
    let restarted = item.log_entries().iter().any(|(_, l)| matches!(l, LogEntry::ServerFileChanged));
    (rec, restarted)
}

#[test]
fn resume_starts_over_when_the_server_file_changed() {
    let old = pattern(8 * 1024 * 1024);
    let new: Vec<u8> = old.iter().map(|b| b ^ 0x5a).collect();
    // A new ETag tells it apart.
    let (rec, restarted) = resume_after_swap("swap-etag", (old.clone(), Some("v1")), (new.clone(), Some("v2")));
    assert!(restarted);
    assert_eq!(std::fs::read(rec.path()).unwrap(), new);
    // No ETag at all: the downloaded pieces are compared with the server's.
    let (rec, restarted) = resume_after_swap("swap-bytes", (old, None), (new.clone(), None));
    assert!(restarted);
    assert_eq!(std::fs::read(rec.path()).unwrap(), new);
}

#[test]
fn resume_keeps_progress_when_only_the_etag_changed() {
    // Servers behind a load balancer can give one file different ETags.
    let data = pattern(8 * 1024 * 1024);
    let (rec, restarted) = resume_after_swap("swap-tag-only", (data.clone(), Some("node-a")), (data.clone(), Some("node-b")));
    assert!(!restarted);
    assert_eq!(std::fs::read(rec.path()).unwrap(), data);
}

#[test]
fn server_without_range_support_uses_single_stream() {
    let e = env("norange");
    let data = Arc::new(pattern(1024 * 1024 + 7));
    let port = e.rt.block_on(serve(data.clone(), false, 1));
    let id = add(&e, port, 8);
    let live = wait(&e, id, 30, |i| i.rec.lock().status == Status::Downloading);
    assert_eq!(live.segments.len(), 1);
    let rec = wait(&e, id, 30, |i| i.rec.lock().status == Status::Completed);
    assert!(!rec.resumable);
    assert_eq!(std::fs::read(rec.path()).unwrap(), *data);
}

#[test]
fn speed_limit_is_respected() {
    let e = env("limit");
    let data = Arc::new(pattern(1024 * 1024));
    let port = e.rt.block_on(serve(data.clone(), true, 0));
    let mut s = e.engine.settings();
    s.speed_limit_enabled = true;
    s.speed_limit_kbps = 512;
    e.engine.update_settings(s);
    let t0 = Instant::now();
    let id = add(&e, port, 4);
    let rec = wait(&e, id, 30, |i| i.rec.lock().status == Status::Completed);
    let secs = t0.elapsed().as_secs_f64();
    // 1 MB at 512 KB/s takes about 2 s (the small burst allowance makes it slightly faster).
    assert!(secs > 1.4, "finished too fast: {secs:.2}s");
    assert_eq!(std::fs::read(rec.path()).unwrap(), *data);
}

#[test]
fn file_names_and_headers() {
    assert_eq!(
        util::parse_content_disposition(r#"attachment; filename="a b.zip""#),
        Some("a b.zip".into())
    );
    assert_eq!(
        util::parse_content_disposition("attachment; filename=x.bin; filename*=UTF-8''r%C3%A9sum%C3%A9.pdf"),
        Some("résumé.pdf".into())
    );
    assert_eq!(util::parse_content_disposition("attachment; filename*=iso-8859-1''r%E9sum%E9.pdf"), Some("résumé.pdf".into()));
    assert_eq!(util::format_size(1024 * 1024 - 1), "1.00 MB", "not 1024 KB");
    assert_eq!(util::expand_link_pattern("http://[fd00::1]/f[1-2].zip", 10), ["http://[fd00::1]/f1.zip", "http://[fd00::1]/f2.zip"]);
    let e = env("names");
    let data = Arc::new(pattern(4096));
    let port = e.rt.block_on(serve(data, true, 0));
    let a = add(&e, port, 1);
    let b = add(&e, port, 1);
    let ra = wait(&e, a, 10, |i| i.rec.lock().status == Status::Completed);
    let rb = wait(&e, b, 10, |i| i.rec.lock().status == Status::Completed);
    assert_eq!(ra.file_name, "data.bin");
    assert_eq!(rb.file_name, "data (1).bin");
}

#[test]
fn browser_session_headers_are_forwarded() {
    let e = env("cookies");
    let data = Arc::new(pattern(3 * 1024 * 1024));
    let port = e.rt.block_on(serve_auth(data.clone(), true, 0, Some("session=abc123")));
    let id = e.engine.add(AddOptions {
        after: 0,
        checksum: None,
        checksum_source: None,
        find_checksum: false,
        overwrite: false,
        url: format!("http://127.0.0.1:{port}/private/file.bin"),
        file_name: None,
        save_dir: e.dir.clone(),
        connections: 4,
        queue_id: None,
        start: true,
        size_hint: None,
        resumable_hint: false,
        headers: vec![
            ("cookie".into(), "session=abc123".into()),
            ("referer".into(), "https://example.com/page".into()),
        ],
    });
    let rec = wait(&e, id, 30, |i| i.rec.lock().status == Status::Completed);
    assert_eq!(std::fs::read(rec.path()).unwrap(), *data);
    // The cookie is forgotten once the download is done; the referer is kept.
    assert!(rec.headers.iter().all(|(k, _)| k != "cookie"));
    assert!(rec.headers.iter().any(|(k, _)| k == "referer"));
}

#[test]
fn rejected_browser_headers_fall_back_to_cookie_only() {
    let e = env("fallback");
    let data = Arc::new(pattern(1024 * 1024));
    // This server drops any request carrying a referer, like some bot-protected mirrors do.
    let port = e.rt.block_on(serve_auth(data.clone(), true, 0, Some("session=abc123")));
    let id = e.engine.add(AddOptions {
        after: 0,
        checksum: None,
        checksum_source: None,
        find_checksum: false,
        overwrite: false,
        url: format!("http://127.0.0.1:{port}/f.bin"),
        file_name: None,
        save_dir: e.dir.clone(),
        connections: 2,
        queue_id: None,
        start: true,
        size_hint: None,
        resumable_hint: false,
        headers: vec![
            ("cookie".into(), "session=abc123".into()),
            ("referer".into(), "https://reject.me/".into()),
        ],
    });
    let rec = wait(&e, id, 30, |i| i.rec.lock().status == Status::Completed);
    assert_eq!(std::fs::read(rec.path()).unwrap(), *data);
    assert!(rec.headers.iter().all(|(k, _)| k != "referer"), "referer should have been dropped");
}

/// Load/save cost for a large history. Run with:
///   BYTERUSH_BENCH_STATE=<state.json> cargo test --release bench_history -- --ignored --nocapture
#[test]
#[ignore]
fn bench_history() {
    let Some(src) = std::env::var_os("BYTERUSH_BENCH_STATE") else { return };
    let e = env("bench");
    let file = e.dir.join("state.json");
    std::fs::copy(&src, &file).unwrap();
    let t = Instant::now();
    let engine = Engine::with_data_file(e.rt.handle().clone(), file.clone());
    let load = t.elapsed();
    let n = engine.items().len();
    let mut saves = Vec::new();
    for _ in 0..5 {
        let t = Instant::now();
        engine.0.save();
        saves.push(t.elapsed().as_secs_f64() * 1000.0);
    }
    let size = std::fs::metadata(&file).unwrap().len();
    let t = Instant::now();
    for _ in 0..20 {
        engine.0.tick_stats(0.5);
    }
    let tick = t.elapsed().as_secs_f64() * 1000.0 / 20.0;
    println!(
        "BENCH {n} records: load {:.1} ms, save avg {:.1} ms (max {:.1}), file {:.2} MB, tick_stats {:.3} ms",
        load.as_secs_f64() * 1000.0,
        saves.iter().sum::<f64>() / saves.len() as f64,
        saves.iter().cloned().fold(0.0, f64::max),
        size as f64 / 1_048_576.0,
        tick
    );
}

/// CPU time used by this process so far, in seconds (user + kernel).
fn process_cpu_secs() -> f64 {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        extern "system" {
            fn GetCurrentProcess() -> isize;
            fn GetProcessTimes(p: isize, c: *mut u64, e: *mut u64, k: *mut u64, u: *mut u64) -> i32;
        }
        let (mut c, mut e, mut k, mut u) = (0u64, 0u64, 0u64, 0u64);
        unsafe { GetProcessTimes(GetCurrentProcess(), &mut c, &mut e, &mut k, &mut u) };
        (k + u) as f64 / 1e7
    }
    #[cfg(not(windows))]
    {
        0.0
    }
}

/// Throughput benchmark (opt-in): 512 MiB from a local server at full speed, 16 connections.
/// `cargo test --release bench_throughput -- --ignored --nocapture`
#[test]
#[ignore]
fn bench_throughput() {
    let e = env("throughput");
    let size = 512 * 1024 * 1024;
    let data = Arc::new(pattern(size));
    let port = e.rt.block_on(serve(data.clone(), true, 0));
    let (t0, c0) = (Instant::now(), process_cpu_secs());
    let id = add(&e, port, 16);
    let rec = wait(&e, id, 300, |i| i.rec.lock().status == Status::Completed);
    let (secs, cpu) = (t0.elapsed().as_secs_f64(), process_cpu_secs() - c0);
    let ok = std::fs::read(rec.path()).map(|d| d == *data).unwrap_or(false);
    println!(
        "BENCH 512 MiB, 16 connections: {:.2} s, {:.0} MB/s, CPU {:.2} s (test server included), byte-exact: {ok}",
        secs,
        size as f64 / 1e6 / secs,
        cpu
    );
    assert!(ok);
}

/// Which HTTP version ByteRush's download connections get from an HTTPS CDN (opt-in, needs
/// the network). HTTP/2 means all parts share one connection.
#[test]
#[ignore]
fn http_version_check() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    let e = env("httpver");
    let url = "https://github.com/smirsyad/downtrail/releases/download/v0.2.0/ByteRush-0.2.0-setup-x64.exe";
    let client = e.engine.0.part_client().clone();
    rt.block_on(async {
        let reqs = (0..4u64).map(|k| {
            let c = client.clone();
            async move {
                let r = c.get(url).header(RANGE, format!("bytes={}-{}", k * 100_000, k * 100_000 + 99_999)).send().await.unwrap();
                (r.version(), r.remote_addr())
            }
        });
        for (k, (v, addr)) in futures_util::future::join_all(reqs).await.into_iter().enumerate() {
            println!("HTTPVER part {k}: {v:?} via {addr:?}");
        }
    });
}

/// While downloading over several connections the file is sparse (no zero-filling before far
/// writes); once complete it is an ordinary file with exactly the right bytes.
#[cfg(windows)]
#[test]
fn file_is_sparse_while_downloading_and_ordinary_after() {
    use std::os::windows::fs::MetadataExt;
    const SPARSE: u32 = 0x200;
    let e = env("sparse");
    let data = Arc::new(pattern(8 * 1024 * 1024));
    let port = e.rt.block_on(serve(data.clone(), true, 2));
    let id = add(&e, port, 4);
    let rec = wait(&e, id, 30, |i| i.rec.lock().downloaded() > 512 * 1024);
    let attrs = std::fs::metadata(rec.path()).unwrap().file_attributes();
    assert!(attrs & SPARSE != 0, "expected a sparse file while downloading, attributes {attrs:#x}");
    let rec = wait(&e, id, 60, |i| i.rec.lock().status == Status::Completed);
    let attrs = std::fs::metadata(rec.path()).unwrap().file_attributes();
    assert!(attrs & SPARSE == 0, "expected an ordinary file when done, attributes {attrs:#x}");
    assert_eq!(std::fs::read(rec.path()).unwrap(), *data);
}

/// Endgame: two connections on a 3 MB file start with 1.5 MB each. When one finishes, the
/// other's remainder is under the normal 2 MB split size, so before this change the free
/// connection just stopped. Now it takes over half of the remaining part.
#[test]
fn free_connection_helps_with_the_last_part() {
    let e = env("endgame");
    let data = Arc::new(pattern(3 * 1024 * 1024));
    // The second half comes in 6x slower: its connection lags behind the first.
    let port = e.rt.block_on(serve_full(data.clone(), true, 4, None, usize::MAX, data.len() / 2, 0));
    let id = add(&e, port, 2);
    let rec = wait(&e, id, 60, |i| {
        let r = i.rec.lock();
        r.segments.len() >= 3 || r.status == Status::Completed
    });
    assert!(rec.segments.len() >= 3, "no endgame split happened (status {:?})", rec.status);
    let rec = wait(&e, id, 60, |i| i.rec.lock().status == Status::Completed);
    assert_eq!(std::fs::read(rec.path()).unwrap(), *data);
}

/// CPU at a realistic speed (opt-in): 512 MiB limited to 100 MB/s, 16 connections.
#[test]
#[ignore]
fn bench_cpu_at_100mbs() {
    let e = env("cpu100");
    let mut s = e.engine.settings();
    s.speed_limit_enabled = true;
    s.speed_limit_kbps = 100 * 1000 * 1000 / 1024;
    e.engine.update_settings(s);
    let size = 512 * 1024 * 1024;
    let data = Arc::new(pattern(size));
    let port = e.rt.block_on(serve(data.clone(), true, 0));
    let (t0, c0) = (Instant::now(), process_cpu_secs());
    let id = add(&e, port, 16);
    wait(&e, id, 120, |i| i.rec.lock().status == Status::Completed);
    let (secs, cpu) = (t0.elapsed().as_secs_f64(), process_cpu_secs() - c0);
    println!("CPU100 {:.1} s, {:.0} MB/s, CPU {:.2} s = {:.1}% of one core (test server included)", secs, size as f64 / 1e6 / secs, cpu, cpu / secs * 100.0);
}

/// Real-world download speed (opt-in, needs the network): BYTERUSH_BENCH_URL, 8 connections.
#[test]
#[ignore]
fn bench_real_url() {
    let url = std::env::var("BYTERUSH_BENCH_URL").expect("set BYTERUSH_BENCH_URL");
    let e = env("realurl");
    let id = e.engine.add(AddOptions {
        after: 0,
        checksum: None,
        checksum_source: None,
        find_checksum: false,
        overwrite: false,
        url,
        file_name: None,
        save_dir: e.dir.clone(),
        connections: 8,
        queue_id: None,
        start: true,
        size_hint: None,
        resumable_hint: false,
        headers: Vec::new(),
    });
    let t0 = Instant::now();
    let rec = wait(&e, id, 600, |i| i.rec.lock().status == Status::Completed);
    let secs = t0.elapsed().as_secs_f64();
    let size = rec.total_size.unwrap_or(0);
    println!("REAL {} MB in {:.1} s = {:.1} MB/s", size / 1_000_000, secs, size as f64 / 1e6 / secs);
    let _ = std::fs::remove_dir_all(&e.dir);
}

#[test]
fn a_problem_report_names_the_failure_and_hides_the_private_parts() {
    let e = env("report");
    let mut st = e.engine.settings();
    st.max_retries = 0;
    e.engine.update_settings(st);
    // Nothing listens on port 1.
    let id = e.engine.add(AddOptions {
        after: 0,
        checksum: None,
        checksum_source: None,
        find_checksum: false,
        overwrite: false,
        url: "http://user:hunter2@127.0.0.1:1/private-folder/data.bin?token=SECRET".into(),
        file_name: None,
        save_dir: e.dir.clone(),
        connections: 1,
        queue_id: None,
        start: true,
        size_hint: None,
        resumable_hint: false,
        headers: vec![("Cookie".into(), "session=SECRETCOOKIE".into())],
    });
    let deadline = Instant::now() + Duration::from_secs(30);
    while !e.engine.items().iter().any(|i| i.id == id && matches!(i.rec.lock().status, Status::Failed(_))) {
        assert!(Instant::now() < deadline, "the download never failed");
        std::thread::sleep(Duration::from_millis(50));
    }
    let report = e.engine.problem_report(id).unwrap();
    for part in ["Downtrail ", "File: data.bin", "Link: http://127.0.0.1:1/…/data.bin", "Status: Failed: ", "Log:", "Started"] {
        assert!(report.contains(part), "missing {part:?} in\n{report}");
    }
    for private in ["hunter2", "SECRET", "private-folder"] {
        assert!(!report.contains(private), "{private:?} left in\n{report}");
    }
    println!("{report}");
    let _ = std::fs::remove_dir_all(&e.dir);
}

/// The network goes away and comes back: a download that failed because nothing answered
/// continues by itself once its server is reachable again.
#[test]
fn download_resumes_when_the_network_is_back() {
    let e = env("netback");
    let mut st = e.engine.settings();
    st.max_retries = 0;
    st.auto_resume = true;
    e.engine.update_settings(st);
    // A port nothing listens on yet.
    let port = { std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port() };
    let id = add(&e, port, 4);
    let _ = wait(&e, id, 30, |i| matches!(i.rec.lock().status, Status::Failed(_)));
    let item = e.engine.items().into_iter().find(|i| i.id == id).unwrap();
    assert!(item.net_failed.load(Relaxed), "a refused connection should count as a network failure");
    // The "network" comes back.
    let data = Arc::new(pattern(3 * 1024 * 1024));
    e.rt.block_on(serve_full(data.clone(), true, 0, None, usize::MAX, usize::MAX, port));
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        let r = item.rec.lock().clone();
        if r.status == Status::Completed {
            assert_eq!(std::fs::read(r.path()).unwrap(), *data);
            break;
        }
        assert!(Instant::now() < deadline, "did not resume; status {:?}", r.status);
        // The app's tick loop runs this every 5 s; tests don't start that loop.
        e.engine.0.tick_reconnect();
        std::thread::sleep(Duration::from_millis(500));
    }
}

/// A speed limit set on one download while it runs takes effect and is remembered.
#[test]
fn per_download_speed_limit() {
    let e = env("dllimit");
    let data = Arc::new(pattern(2 * 1024 * 1024));
    let port = e.rt.block_on(serve(data.clone(), true, 0));
    let id = e.engine.add(AddOptions {
        after: 0,
        checksum: None,
        checksum_source: None,
        find_checksum: false,
        overwrite: false,
        url: format!("http://127.0.0.1:{port}/files/data.bin"),
        file_name: None,
        save_dir: e.dir.clone(),
        connections: 4,
        queue_id: None,
        start: false,
        size_hint: None,
        resumable_hint: false,
        headers: Vec::new(),
    });
    e.engine.set_speed_limit(&[id], 512);
    let t0 = Instant::now();
    e.engine.start(id);
    let rec = wait(&e, id, 30, |i| i.rec.lock().status == Status::Completed);
    let secs = t0.elapsed().as_secs_f64();
    assert_eq!(rec.speed_limit_kbps, 512);
    assert!(secs > 2.8, "2 MB at 512 KB/s should take about 4 s, took {secs:.1} s");
    assert_eq!(std::fs::read(rec.path()).unwrap(), *data);
}

#[test]
fn failure_kinds() {
    let full = anyhow::Error::from(std::io::Error::from_raw_os_error(112)).context("disk write failed");
    assert!(is_disk_full(&full));
    let full2 = anyhow::Error::from(std::io::Error::from_raw_os_error(39));
    assert!(is_disk_full(&full2));
    let refused = anyhow::Error::from(std::io::Error::from(std::io::ErrorKind::ConnectionRefused)).context("connection failed");
    assert!(is_network_error(&refused) && !is_disk_full(&refused));
    let not_found = anyhow::anyhow!("server responded 404 Not Found");
    assert!(!is_network_error(&not_found));
}

/// Live values on this machine (opt-in): `cargo test --release power_state -- --ignored --nocapture`
#[test]
#[ignore]
fn power_state() {
    println!("POWER on battery: {} | metered connection: {}", crate::win32::on_battery(), crate::win32::is_metered());
}

/// A file of the same name in the folder: "keep both" renames the new download, "replace"
/// overwrites the old file.
#[test]
fn existing_file_keep_both_or_replace() {
    let e = env("existing");
    let data = Arc::new(pattern(256 * 1024));
    let port = e.rt.block_on(serve(data.clone(), true, 0));
    let old = e.dir.join("data.bin");
    std::fs::write(&old, b"old file").unwrap();
    let mut opts = |overwrite: bool| AddOptions {
        after: 0,
        checksum: None,
        checksum_source: None,
        find_checksum: false,
        overwrite,
        url: format!("http://127.0.0.1:{port}/files/data.bin"),
        file_name: None,
        save_dir: e.dir.clone(),
        connections: 2,
        queue_id: None,
        start: true,
        size_hint: None,
        resumable_hint: false,
        headers: Vec::new(),
    };
    let keep = e.engine.add(opts(false));
    let rec = wait(&e, keep, 30, |i| i.rec.lock().status == Status::Completed);
    assert_eq!(rec.file_name, "data (1).bin");
    assert_eq!(std::fs::read(&old).unwrap(), b"old file");
    // Replace: the list already has "data (1).bin", not "data.bin", so the old file is replaced.
    let _ = &mut opts;
    let replace = e.engine.add(opts(true));
    let rec = wait(&e, replace, 30, |i| i.rec.lock().status == Status::Completed);
    assert_eq!(rec.file_name, "data.bin");
    assert_eq!(std::fs::read(&old).unwrap(), *data);
}

/// A file that takes a download's name after it was added isn't the download's: starting it
/// picks another name, and deleting a download that never wrote leaves the file alone.
#[test]
fn a_newer_file_of_the_same_name_is_left_alone() {
    let e = env("newer");
    let data = Arc::new(pattern(64 * 1024));
    let port = e.rt.block_on(serve(data.clone(), true, 0));
    let later = |name: &str| AddOptions {
        after: 0,
        checksum: None,
        checksum_source: None,
        find_checksum: false,
        overwrite: false,
        url: format!("http://127.0.0.1:{port}/files/{name}"),
        file_name: None,
        save_dir: e.dir.clone(),
        connections: 2,
        queue_id: None,
        start: false,
        size_hint: None,
        resumable_hint: false,
        headers: Vec::new(),
    };
    let started = e.engine.add(later("one.bin"));
    let removed = e.engine.add(later("two.bin"));
    std::thread::sleep(std::time::Duration::from_millis(2500));
    std::fs::write(e.dir.join("one.bin"), b"somebody else's").unwrap();
    std::fs::write(e.dir.join("two.bin"), b"somebody else's").unwrap();

    e.engine.start(started);
    let rec = wait(&e, started, 30, |i| i.rec.lock().status == Status::Completed);
    assert_eq!(rec.file_name, "one (1).bin");
    assert_eq!(std::fs::read(e.dir.join("one.bin")).unwrap(), b"somebody else's");

    e.engine.remove(&[removed], true);
    std::thread::sleep(std::time::Duration::from_millis(500));
    assert!(e.dir.join("two.bin").exists());
}

/// Export, then import into a fresh copy: downloads and queues come over, and importing the
/// same file again adds nothing.
#[test]
fn export_and_import() {
    let a = env("export");
    let data = Arc::new(pattern(128 * 1024));
    let port = a.rt.block_on(serve(data.clone(), true, 0));
    let id = add(&a, port, 2);
    wait(&a, id, 30, |i| i.rec.lock().status == Status::Completed);
    let q = a.engine.add_queue("Nightly");
    let mut st = a.engine.settings();
    st.connections = 12;
    a.engine.update_settings(st);
    let file = a.dir.join("backup.json");
    a.engine.export(&file).unwrap();

    let b = env("import");
    let sum = b.engine.import(&file, false).unwrap();
    assert_eq!(sum.downloads, 1);
    assert!(sum.queues >= 1, "the Nightly queue should come over");
    assert!(b.engine.queues().iter().any(|x| x.name == "Nightly"));
    assert_eq!(b.engine.settings().connections, 12);
    let again = b.engine.import(&file, false).unwrap();
    assert_eq!(again.downloads, 0, "importing twice must not duplicate downloads");
    let _ = q;
}

/// Microsoft Defender on a harmless file (opt-in; takes a few seconds):
/// `cargo test --release defender_scan -- --ignored --nocapture`
#[test]
#[ignore]
fn defender_scan() {
    let p = std::env::temp_dir().join(format!("byterush-scan-{}.txt", std::process::id()));
    std::fs::write(&p, b"just some harmless text").unwrap();
    let t = Instant::now();
    let r = scan_with_defender(&p);
    println!("DEFENDER harmless file: {r:?} in {:.1} s", t.elapsed().as_secs_f64());
    let _ = std::fs::remove_file(&p);
}

// Finding published checksums

type Routes = std::collections::HashMap<String, (u16, &'static str, String, Vec<u8>)>;

/// A server that answers by path: `routes` maps a path to (status, content type, extra
/// header lines, body); anything else is a 404, or with `soft_404`, an HTML page holding a
/// hash-like string. Counts requests for paths other than the download itself.
async fn serve_paths(routes: Arc<Routes>, soft_404: bool, side_hits: Arc<std::sync::atomic::AtomicUsize>) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        loop {
            let Ok((mut s, _)) = listener.accept().await else { return };
            let (routes, side_hits) = (routes.clone(), side_hits.clone());
            tokio::spawn(async move {
                let mut req = Vec::new();
                let mut buf = [0u8; 4096];
                loop {
                    let Ok(n) = s.read(&mut buf).await else { return };
                    if n == 0 {
                        return;
                    }
                    req.extend_from_slice(&buf[..n]);
                    if req.windows(4).any(|w| w == b"\r\n\r\n") {
                        break;
                    }
                }
                let text = String::from_utf8_lossy(&req).to_string();
                let path = text.split_whitespace().nth(1).unwrap_or("/").to_string();
                if !path.ends_with(".zip") {
                    side_hits.fetch_add(1, Relaxed);
                }
                let (status, ctype, extra, body) = match routes.get(&path) {
                    Some((st, ct, ex, b)) => (*st, *ct, ex.clone(), b.clone()),
                    None if soft_404 => (200, "text/html", String::new(), format!("<html>not here {}</html>", "c".repeat(64)).into_bytes()),
                    None => (404, "text/plain", String::new(), Vec::new()),
                };
                let head = format!(
                    "HTTP/1.1 {status} X\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\n{extra}Connection: close\r\n\r\n",
                    body.len()
                );
                if s.write_all(head.as_bytes()).await.is_ok() {
                    let _ = s.write_all(&body).await;
                }
            });
        }
    });
    port
}

fn sha256_hex(data: &[u8]) -> String {
    use sha2::Digest;
    sha2::Sha256::digest(data).iter().map(|b| format!("{b:02x}")).collect()
}

struct CkServer {
    port: u16,
    side_hits: Arc<std::sync::atomic::AtomicUsize>,
}

fn ck_server(e: &Env, data: &Arc<Vec<u8>>, extra: &[(&str, &'static str, &str)], data_headers: &str, soft_404: bool) -> CkServer {
    let mut routes = Routes::new();
    routes.insert("/files/app-1.0.zip".to_string(), (200u16, "application/zip", data_headers.to_string(), data.to_vec()));
    for (path, ctype, body) in extra {
        routes.insert(path.to_string(), (200u16, *ctype, String::new(), body.as_bytes().to_vec()));
    }
    let side_hits = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let port = e.rt.block_on(serve_paths(Arc::new(routes), soft_404, side_hits.clone()));
    CkServer { port, side_hits }
}

fn add_ck(e: &Env, port: u16, find: bool) -> u64 {
    e.engine.add(AddOptions {
        after: 0,
        checksum: None,
        checksum_source: None,
        find_checksum: find,
        overwrite: false,
        url: format!("http://127.0.0.1:{port}/files/app-1.0.zip"),
        file_name: None,
        save_dir: e.dir.clone(),
        connections: 4,
        queue_id: None,
        start: true,
        size_hint: None,
        resumable_hint: false,
        headers: Vec::new(),
    })
}

/// Waits for the download to finish and its checksum check (if any) to settle.
fn wait_checked(e: &Env, id: u64) -> DownloadRecord {
    wait(e, id, 30, |i| i.rec.lock().status == Status::Completed);
    // Nothing found leaves no trace, so that case just waits a moment for the local lookup.
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        let rec = e.engine.items().into_iter().find(|i| i.id == id).unwrap().rec.lock().clone();
        let settled = if rec.checksum.is_some() { rec.checksum_ok.is_some() } else { !rec.checksum_lookup };
        if settled || Instant::now() > deadline {
            return rec;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn checksum_found_in_a_checksum_list() {
    let e = env("ck-list");
    let data = Arc::new(pattern(300_000));
    let sums = format!("{}  other-1.0.zip\n{} *app-1.0.zip\n", "a".repeat(64), sha256_hex(&data));
    let srv = ck_server(&e, &data, &[("/files/SHA256SUMS", "text/plain", &sums)], "", false);
    let id = add_ck(&e, srv.port, true);
    let rec = wait_checked(&e, id);
    assert_eq!(rec.checksum.as_deref(), Some(sha256_hex(&data).as_str()));
    assert_eq!(rec.checksum_source, Some(ChecksumSource::File("SHA256SUMS".into())));
    assert_eq!(rec.checksum_ok, Some(true));
    // Starting over clears the result, so the new file is checked again.
    e.engine.restart(id);
    std::thread::sleep(Duration::from_millis(50));
    let rec = wait_checked(&e, id);
    assert_eq!(rec.checksum_ok, Some(true));
}

#[test]
fn checksum_mismatch_from_a_file_specific_checksum_file() {
    let e = env("ck-bad");
    let data = Arc::new(pattern(200_000));
    let wrong = format!("{}\n", "b".repeat(64));
    let srv = ck_server(&e, &data, &[("/files/app-1.0.zip.sha256", "text/plain", &wrong)], "", false);
    let id = add_ck(&e, srv.port, true);
    let rec = wait_checked(&e, id);
    assert_eq!(rec.checksum_source, Some(ChecksumSource::File("app-1.0.zip.sha256".into())));
    assert_eq!(rec.checksum_ok, Some(false));
}

#[test]
fn checksum_from_server_headers() {
    let e = env("ck-header");
    let data = Arc::new(pattern(150_000));
    let b64 = {
        use sha2::Digest;
        let raw = sha2::Sha256::digest(data.as_slice());
        const A: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut out = String::new();
        for c in raw.chunks(3) {
            let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
            for i in 0..4 {
                if i <= c.len() {
                    out.push(A[(n >> (18 - 6 * i) & 63) as usize] as char);
                } else {
                    out.push('=');
                }
            }
        }
        out
    };
    let srv = ck_server(&e, &data, &[], &format!("Repr-Digest: sha-256=:{b64}:\r\n"), false);
    let id = add_ck(&e, srv.port, true);
    let rec = wait_checked(&e, id);
    assert_eq!(rec.checksum_source, Some(ChecksumSource::Server));
    assert_eq!(rec.checksum_ok, Some(true));
}

#[test]
fn checksum_not_taken_when_it_cannot_be_tied_to_the_file() {
    let e = env("ck-none");
    let data = Arc::new(pattern(100_000));
    // A list naming only other files, a bare hash in a shared list file, and HTML pages with
    // hash-like text for every other path.
    let other = format!("{}  other-1.0.zip\n", "a".repeat(64));
    let bare = format!("{}\n", "d".repeat(64));
    let srv = ck_server(
        &e,
        &data,
        &[("/files/SHA256SUMS", "text/plain", &other), ("/files/checksums.txt", "text/plain", &bare)],
        "",
        true,
    );
    let id = add_ck(&e, srv.port, true);
    let rec = wait_checked(&e, id);
    assert_eq!(rec.checksum, None);
    assert_eq!(rec.checksum_ok, None);
}

#[test]
fn checksum_lookup_off_makes_no_extra_requests() {
    let e = env("ck-off");
    let data = Arc::new(pattern(100_000));
    let sums = format!("{}  app-1.0.zip\n", sha256_hex(&data));
    // Asked not to look (the dialog's lookup already ran, or the user cleared it)...
    let srv = ck_server(&e, &data, &[("/files/SHA256SUMS", "text/plain", &sums)], "", false);
    let id = add_ck(&e, srv.port, false);
    let rec = wait_checked(&e, id);
    assert_eq!(rec.checksum, None);
    // ...or the setting is off.
    let mut s = e.engine.settings();
    s.find_checksums = false;
    e.engine.update_settings(s);
    let id = add_ck(&e, srv.port, true);
    let rec = wait_checked(&e, id);
    assert_eq!(rec.checksum, None);
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(srv.side_hits.load(Relaxed), 0, "no checksum files were asked for");
}

#[test]
fn new_download_dialog_lookup_reports_the_checksum() {
    let e = env("ck-probe");
    let data = Arc::new(pattern(100_000));
    let sums = format!("SHA256 (app-1.0.zip) = {}\n", sha256_hex(&data));
    let srv = ck_server(&e, &data, &[("/files/CHECKSUMS", "text/plain", &sums)], "", false);
    let url = format!("http://127.0.0.1:{}/files/app-1.0.zip", srv.port);
    let slot = Arc::new(Mutex::new(ProbeState::Idle));
    let lookup = Arc::new(Mutex::new(ChecksumLookup::Idle));
    e.engine.probe(url.clone(), Vec::new(), slot.clone(), lookup.clone());
    let deadline = Instant::now() + Duration::from_secs(15);
    while !matches!(&*lookup.lock(), ChecksumLookup::Done(..)) {
        assert!(Instant::now() < deadline, "lookup timed out");
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(*lookup.lock(), ChecksumLookup::Done(url, Some((sha256_hex(&data), ChecksumSource::File("CHECKSUMS".into())))));
}

// Share links and web pages

/// Google Drive's "can't scan this file for viruses" page, imitated: the resolver reads its
/// download form, and the address it builds serves the file.
#[test]
fn drive_warning_page_leads_to_the_file() {
    let e = env("drive");
    let data = Arc::new(pattern(300_000));
    let page = r#"<html><body>Google Drive can't scan this file for viruses.
        <form id="download-form" action="/download" method="get">
        <input type="hidden" name="id" value="1AbC"><input type="hidden" name="export" value="download">
        <input type="hidden" name="confirm" value="t"><input type="hidden" name="uuid" value="u1"></form></body></html>"#;
    let mut routes = Routes::new();
    routes.insert("/download?id=1AbC&export=download".into(), (200, "text/html; charset=utf-8", String::new(), page.as_bytes().to_vec()));
    routes.insert(
        "/download?id=1AbC&export=download&confirm=t&uuid=u1".into(),
        (200, "application/octet-stream", "Content-Disposition: attachment; filename=\"big.iso\"\r\n".into(), data.to_vec()),
    );
    let quota = "<title>Google Drive - Quota exceeded</title>Too many users have viewed or downloaded this file recently.";
    routes.insert("/download?id=2Full&export=download".into(), (200, "text/html", String::new(), quota.as_bytes().to_vec()));
    let port = e.rt.block_on(serve_paths(Arc::new(routes), false, Arc::new(std::sync::atomic::AtomicUsize::new(0))));
    let base = format!("http://127.0.0.1:{port}");
    let client = reqwest::Client::new();

    let link = "https://drive.google.com/file/d/1AbC/view?usp=sharing";
    let target = e.rt.block_on(crate::share_links::resolve_with(&client, link, &Vec::new(), &base)).unwrap();
    assert_eq!(target, format!("{base}/download?id=1AbC&export=download&confirm=t&uuid=u1"));
    let info = e.rt.block_on(probe(&client, &target, &Vec::new())).unwrap();
    assert_eq!((info.file_name.as_deref(), info.size, info.page), (Some("big.iso"), Some(300_000), false));

    // The resolved address downloads the file itself.
    let id = e.engine.add(AddOptions {
        after: 0,
        checksum: None,
        checksum_source: None,
        find_checksum: false,
        overwrite: false,
        url: target,
        file_name: None,
        save_dir: e.dir.clone(),
        connections: 2,
        queue_id: None,
        start: true,
        size_hint: None,
        resumable_hint: false,
        headers: Vec::new(),
    });
    let rec = wait(&e, id, 20, |i| matches!(i.rec.lock().status, Status::Completed));
    assert_eq!(std::fs::read(rec.path()).unwrap(), *data);

    // Drive's download-limit page is an error in plain words, not a file.
    let err = e.rt.block_on(crate::share_links::resolve_with(&client, "https://drive.google.com/uc?id=2Full", &Vec::new(), &base)).unwrap_err();
    assert_eq!(err.to_string(), crate::share_links::DRIVE_QUOTA);
    // Not a share link: unchanged, no request made.
    let plain = "http://127.0.0.1:1/file.zip";
    assert_eq!(e.rt.block_on(crate::share_links::resolve_with(&client, plain, &Vec::new(), &base)).unwrap(), plain);
}

/// A link that answers with a web page is reported as one (the New download dialog warns);
/// an HTML file sent as an attachment and an ordinary file are not.
#[test]
fn probe_tells_web_pages_from_files() {
    let e = env("webpage");
    let mut routes = Routes::new();
    routes.insert("/login".into(), (200, "text/html; charset=utf-8", String::new(), b"<html>Sign in</html>".to_vec()));
    routes.insert("/report.html".into(), (200, "text/html", "Content-Disposition: attachment; filename=\"report.html\"\r\n".into(), b"<html>r</html>".to_vec()));
    routes.insert("/app.zip".into(), (200, "application/zip", String::new(), pattern(1000)));
    let port = e.rt.block_on(serve_paths(Arc::new(routes), false, Arc::new(std::sync::atomic::AtomicUsize::new(0))));
    let client = reqwest::Client::new();
    let page = |p: &str| e.rt.block_on(probe(&client, &format!("http://127.0.0.1:{port}{p}"), &Vec::new())).unwrap().page;
    assert!(page("/login"));
    assert!(!page("/report.html"));
    assert!(!page("/app.zip"));
}

// Streams (HLS and DASH)

fn stream_opts(e: &Env, url: String, name: &str, conns: u8) -> AddOptions {
    AddOptions {
        after: 0,
        checksum: None,
        checksum_source: None,
        find_checksum: false,
        overwrite: false,
        url,
        file_name: Some(name.into()),
        save_dir: e.dir.clone(),
        connections: conns,
        queue_id: None,
        start: true,
        size_hint: None,
        resumable_hint: false,
        headers: Vec::new(),
    }
}

fn piece_bytes(seed: usize, len: usize) -> Vec<u8> {
    (0..len).map(|i| (i.wrapping_mul(7) ^ (seed * 41) ^ (i >> 7)) as u8).collect()
}

/// A `Routes` entry for a plain file.
fn route(routes: &mut Routes, path: &str, ctype: &'static str, body: Vec<u8>) {
    routes.insert(path.into(), (200, ctype, String::new(), body));
}

fn serve_routes(e: &Env, routes: Routes) -> u16 {
    e.rt.block_on(serve_paths(Arc::new(routes), false, Arc::new(std::sync::atomic::AtomicUsize::new(0))))
}

fn wait_error(e: &Env, id: u64, secs: u64) -> String {
    let deadline = Instant::now() + Duration::from_secs(secs);
    loop {
        let item = e.engine.items().into_iter().find(|i| i.id == id).unwrap();
        if let Status::Failed(err) = &item.rec.lock().status {
            return err.clone();
        }
        assert!(Instant::now() < deadline, "no failure; status {:?}", item.rec.lock().status);
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn hls_playlist(pieces: usize, ext: &str, extra: &str) -> String {
    let mut s = format!("#EXTM3U\n#EXT-X-VERSION:3\n#EXT-X-TARGETDURATION:4\n#EXT-X-MEDIA-SEQUENCE:0\n{extra}");
    for i in 0..pieces {
        s.push_str(&format!("#EXTINF:4.0,\n/p/{i}.{ext}\n"));
    }
    s.push_str("#EXT-X-ENDLIST\n");
    s
}

#[test]
fn hls_pieces_are_joined_in_order_into_a_ts_file() {
    let e = env("hls_ts");
    let mut routes = Routes::new();
    let parts: Vec<Vec<u8>> = (0..9).map(|i| piece_bytes(i, 30_000 + i * 777)).collect();
    for (i, p) in parts.iter().enumerate() {
        route(&mut routes, &format!("/p/{i}.ts"), "video/mp2t", p.clone());
    }
    route(&mut routes, "/show/index.m3u8", "application/vnd.apple.mpegurl", hls_playlist(9, "ts", "").into_bytes());
    let port = serve_routes(&e, routes);
    // Added as a plain link: the engine sees the playlist by its name.
    let id = e.engine.add(stream_opts(&e, format!("http://127.0.0.1:{port}/show/index.m3u8"), "index.m3u8", 4));
    let rec = wait(&e, id, 30, |i| i.rec.lock().status == Status::Completed);
    assert_eq!(rec.file_name, "index.ts");
    let all: Vec<u8> = parts.concat();
    assert_eq!(std::fs::read(rec.path()).unwrap(), all);
    assert_eq!(rec.total_size, Some(all.len() as u64));
    assert!(rec.segments.is_empty());
}

#[test]
fn hls_master_playlist_picks_the_quality() {
    let e = env("hls_master");
    let mut routes = Routes::new();
    let master = "#EXTM3U\n\
        #EXT-X-STREAM-INF:BANDWIDTH=800000,RESOLUTION=640x360\n/v/360.m3u8\n\
        #EXT-X-STREAM-INF:BANDWIDTH=5000000,RESOLUTION=1920x1080\n/v/1080.m3u8\n\
        #EXT-X-STREAM-INF:BANDWIDTH=2500000,RESOLUTION=1280x720\n/v/720.m3u8\n";
    route(&mut routes, "/master.m3u8", "application/x-mpegURL", master.as_bytes().to_vec());
    let mut expect = std::collections::HashMap::new();
    for h in [360usize, 720, 1080] {
        let body = piece_bytes(h, 20_000);
        route(&mut routes, &format!("/v/{h}/0.ts"), "video/mp2t", body.clone());
        expect.insert(h, body);
        let pl = format!("#EXTM3U\n#EXT-X-TARGETDURATION:4\n#EXTINF:4,\n/v/{h}/0.ts\n#EXT-X-ENDLIST\n");
        route(&mut routes, &format!("/v/{h}.m3u8"), "application/x-mpegURL", pl.into_bytes());
    }
    let port = serve_routes(&e, routes);
    let url = format!("http://127.0.0.1:{port}/master.m3u8");
    for (choice, want) in [(StreamChoice::Best, 1080), (StreamChoice::Height(720), 720), (StreamChoice::Height(500), 360), (StreamChoice::Height(4000), 1080)] {
        let job = StreamJob { source: url.clone(), choice, ..Default::default() };
        let id = e.engine.add_stream(stream_opts(&e, url.clone(), &format!("clip{want}-{choice:?}.ts"), 2), job);
        let rec = wait(&e, id, 30, |i| i.rec.lock().status == Status::Completed);
        assert_eq!(std::fs::read(rec.path()).unwrap(), expect[&want], "{choice:?}");
    }
    // The dialog's list: best first, estimates from bitrate and length, no audio-only entry.
    let info = e.rt.block_on(streams::inspect(&e.engine, &url, &Vec::new())).unwrap();
    let labels: Vec<_> = info.qualities.iter().map(|q| q.label.as_str()).collect();
    assert_eq!(labels, ["1080p", "720p", "360p"]);
    assert_eq!(info.qualities[0].choice, StreamChoice::Best);
    assert_eq!(info.qualities[1].choice, StreamChoice::Height(720));
    assert_eq!(info.qualities[0].est_bytes, Some((5_000_000f64 * 4.0 / 8.0) as u64));
    // No audio-only version in this one: a plain error.
    let job = StreamJob { source: url.clone(), choice: StreamChoice::AudioOnly, ..Default::default() };
    let id = e.engine.add_stream(stream_opts(&e, url, "audio.ts", 2), job);
    assert!(wait_error(&e, id, 20).contains("no audio-only"));
}

#[test]
fn hls_aes128_pieces_are_decrypted() {
    use aes::cipher::{block_padding::Pkcs7, BlockEncryptMut, KeyIvInit};
    let e = env("hls_aes");
    let key = *b"0123456789abcdef";
    let explicit_iv = [7u8; 16];
    let plain: Vec<Vec<u8>> = (0..5).map(|i| piece_bytes(i, 10_000 + i * 13)).collect();
    let mut routes = Routes::new();
    let mut pl = String::from("#EXTM3U\n#EXT-X-TARGETDURATION:4\n#EXT-X-MEDIA-SEQUENCE:10\n");
    for (i, p) in plain.iter().enumerate() {
        // The first two use the playlist's IV, the rest the pieces' sequence numbers.
        let (iv, line) = if i < 2 {
            (explicit_iv, if i == 0 { "#EXT-X-KEY:METHOD=AES-128,URI=\"/key.bin\",IV=0x07070707070707070707070707070707\n" } else { "" }.to_string())
        } else {
            let seq = (10 + i) as u128;
            (seq.to_be_bytes(), if i == 2 { "#EXT-X-KEY:METHOD=AES-128,URI=\"/key.bin\"\n".to_string() } else { String::new() })
        };
        let enc = cbc::Encryptor::<aes::Aes128>::new((&key).into(), (&iv).into()).encrypt_padded_vec_mut::<Pkcs7>(p);
        route(&mut routes, &format!("/p/{i}.ts"), "video/mp2t", enc);
        pl.push_str(&line);
        pl.push_str(&format!("#EXTINF:4,\n/p/{i}.ts\n"));
    }
    pl.push_str("#EXT-X-ENDLIST\n");
    route(&mut routes, "/key.bin", "application/octet-stream", key.to_vec());
    route(&mut routes, "/enc.m3u8", "application/x-mpegURL", pl.into_bytes());
    let port = serve_routes(&e, routes);
    let id = e.engine.add(stream_opts(&e, format!("http://127.0.0.1:{port}/enc.m3u8"), "enc", 3));
    let rec = wait(&e, id, 30, |i| i.rec.lock().status == Status::Completed);
    assert_eq!(std::fs::read(rec.path()).unwrap(), plain.concat());
}

#[test]
fn hls_fragmented_mp4_gets_its_init_section_first_and_an_mp4_name() {
    let e = env("hls_fmp4");
    let mut routes = Routes::new();
    let init = piece_bytes(99, 700);
    let frags: Vec<Vec<u8>> = (0..4).map(|i| piece_bytes(i, 9_000)).collect();
    route(&mut routes, "/init.mp4", "video/mp4", init.clone());
    let mut pl = String::from("#EXTM3U\n#EXT-X-TARGETDURATION:4\n#EXT-X-MAP:URI=\"init.mp4\"\n");
    for (i, f) in frags.iter().enumerate() {
        route(&mut routes, &format!("/seg{i}.m4s"), "video/iso.segment", f.clone());
        pl.push_str(&format!("#EXTINF:4,\nseg{i}.m4s\n"));
    }
    pl.push_str("#EXT-X-ENDLIST\n");
    route(&mut routes, "/movie.m3u8", "application/x-mpegURL", pl.into_bytes());
    let port = serve_routes(&e, routes);
    let id = e.engine.add(stream_opts(&e, format!("http://127.0.0.1:{port}/movie.m3u8"), "movie.m3u8", 2));
    let rec = wait(&e, id, 30, |i| i.rec.lock().status == Status::Completed);
    assert_eq!(rec.file_name, "movie.mp4");
    let mut want = init;
    want.extend(frags.concat());
    assert_eq!(std::fs::read(rec.path()).unwrap(), want);
}

#[test]
fn hls_byte_range_pieces_read_their_slices() {
    let e = env("hls_range");
    let data = Arc::new(pattern(60_000));
    let file_port = e.rt.block_on(serve(data.clone(), true, 0));
    let base = format!("http://127.0.0.1:{file_port}/files/data.bin");
    // 0-19999, 20000-39999 (offset given), then 40000- by continuing from the previous end.
    let pl = format!(
        "#EXTM3U\n#EXT-X-TARGETDURATION:4\n#EXTINF:4,\n#EXT-X-BYTERANGE:20000@0\n{base}\n#EXTINF:4,\n#EXT-X-BYTERANGE:20000@20000\n{base}\n#EXTINF:4,\n#EXT-X-BYTERANGE:20000\n{base}\n#EXT-X-ENDLIST\n"
    );
    let mut routes = Routes::new();
    route(&mut routes, "/r.m3u8", "application/x-mpegURL", pl.into_bytes());
    let port = serve_routes(&e, routes);
    let id = e.engine.add(stream_opts(&e, format!("http://127.0.0.1:{port}/r.m3u8"), "ranges", 3));
    let rec = wait(&e, id, 30, |i| i.rec.lock().status == Status::Completed);
    assert_eq!(std::fs::read(rec.path()).unwrap(), *data);
}

#[test]
fn a_stream_piece_answered_with_the_whole_file_is_refused() {
    let e = env("hls_range_ignored");
    let mut st = e.engine.settings();
    st.max_retries = 0;
    st.retry_failed = false;
    e.engine.update_settings(st);
    // This server knows nothing of ranges: every request gets the whole file.
    let mut routes = Routes::new();
    route(&mut routes, "/all.bin", "video/mp2t", pattern(60_000));
    let pl = "#EXTM3U\n#EXT-X-TARGETDURATION:4\n#EXTINF:4,\n#EXT-X-BYTERANGE:20000@20000\n/all.bin\n#EXT-X-ENDLIST\n";
    route(&mut routes, "/r.m3u8", "application/x-mpegURL", pl.as_bytes().to_vec());
    let port = serve_routes(&e, routes);
    let id = e.engine.add(stream_opts(&e, format!("http://127.0.0.1:{port}/r.m3u8"), "ignored", 2));
    assert!(wait_error(&e, id, 20).contains("wrong part"));
}

#[test]
fn live_and_protected_streams_are_refused_in_plain_words() {
    let e = env("hls_refused");
    let mut routes = Routes::new();
    let live = "#EXTM3U\n#EXT-X-TARGETDURATION:4\n#EXT-X-MEDIA-SEQUENCE:5\n#EXTINF:4,\n/p/0.ts\n#EXTINF:4,\n/p/1.ts\n";
    route(&mut routes, "/live.m3u8", "application/x-mpegURL", live.as_bytes().to_vec());
    let sample = "#EXTM3U\n#EXT-X-TARGETDURATION:4\n#EXT-X-KEY:METHOD=SAMPLE-AES,URI=\"skd://x\",KEYFORMAT=\"com.apple.streamingkeydelivery\"\n#EXTINF:4,\n/p/0.ts\n#EXT-X-ENDLIST\n";
    route(&mut routes, "/drm.m3u8", "application/x-mpegURL", sample.as_bytes().to_vec());
    let mpd_live = r#"<?xml version="1.0"?><MPD type="dynamic" xmlns="urn:mpeg:dash:schema:mpd:2011"><Period/></MPD>"#;
    route(&mut routes, "/live.mpd", "application/dash+xml", mpd_live.as_bytes().to_vec());
    let mpd_drm = r#"<MPD type="static" mediaPresentationDuration="PT8S" xmlns="urn:mpeg:dash:schema:mpd:2011"><Period>
        <AdaptationSet mimeType="video/mp4"><ContentProtection schemeIdUri="urn:uuid:edef8ba9-79d6-4ace-a3c8-27dcd51d21ed"/>
        <Representation id="v" bandwidth="1000" height="720"><BaseURL>v.mp4</BaseURL></Representation></AdaptationSet></Period></MPD>"#;
    route(&mut routes, "/drm.mpd", "application/dash+xml", mpd_drm.as_bytes().to_vec());
    let port = serve_routes(&e, routes);
    let token = CancellationToken::new();
    let try_it = |path: &str| {
        let url = format!("http://127.0.0.1:{port}{path}");
        e.rt.block_on(streams::load_media(&e.engine.0, &url, StreamChoice::Best, &Vec::new(), &token)).unwrap_err().to_string()
    };
    assert!(try_it("/live.m3u8").contains("live stream"));
    assert!(try_it("/live.mpd").contains("live stream"));
    assert!(try_it("/drm.m3u8").contains("copy-protected"));
    assert!(try_it("/drm.mpd").contains("copy-protected"));
    // Through the engine, the same words end up on the row.
    let id = e.engine.add(stream_opts(&e, format!("http://127.0.0.1:{port}/live.m3u8"), "live", 2));
    assert!(wait_error(&e, id, 20).contains("live stream"));
}

#[test]
fn dash_timeline_picks_video_or_audio_by_choice() {
    let e = env("dash");
    let mut routes = Routes::new();
    let mpd = r#"<?xml version="1.0"?>
<MPD xmlns="urn:mpeg:dash:schema:mpd:2011" type="static" mediaPresentationDuration="PT12S">
 <Period>
  <AdaptationSet mimeType="video/mp4" segmentAlignment="true">
   <SegmentTemplate timescale="1000" initialization="v-$RepresentationID$-init.mp4" media="v-$RepresentationID$-$Time$.m4s">
    <SegmentTimeline><S t="0" d="4000" r="2"/></SegmentTimeline>
   </SegmentTemplate>
   <Representation id="hi" bandwidth="3000000" width="1280" height="720" codecs="avc1.4d401f"/>
   <Representation id="lo" bandwidth="800000" width="640" height="360" codecs="avc1.4d4015"/>
  </AdaptationSet>
  <AdaptationSet mimeType="audio/mp4" lang="en">
   <Representation id="aud" bandwidth="128000" codecs="mp4a.40.2">
    <SegmentTemplate timescale="48000" duration="192000" startNumber="1" initialization="a-init.mp4" media="a-$Number%03d$.m4s"/>
   </Representation>
  </AdaptationSet>
 </Period>
</MPD>"#;
    route(&mut routes, "/m/stream.mpd", "application/dash+xml", mpd.as_bytes().to_vec());
    let mut want: std::collections::HashMap<&str, Vec<u8>> = std::collections::HashMap::new();
    for (id, seed) in [("hi", 1usize), ("lo", 2)] {
        let init = piece_bytes(seed * 10, 300);
        route(&mut routes, &format!("/m/v-{id}-init.mp4"), "video/mp4", init.clone());
        let mut all = init;
        for t in [0, 4000, 8000] {
            let b = piece_bytes(seed * 100 + t, 5_000);
            route(&mut routes, &format!("/m/v-{id}-{t}.m4s"), "video/iso.segment", b.clone());
            all.extend(b);
        }
        want.insert(id, all);
    }
    let a_init = piece_bytes(77, 200);
    route(&mut routes, "/m/a-init.mp4", "audio/mp4", a_init.clone());
    let mut a_all = a_init;
    for n in 1..=3 {
        let b = piece_bytes(500 + n, 3_000);
        route(&mut routes, &format!("/m/a-{n:03}.m4s"), "audio/iso.segment", b.clone());
        a_all.extend(b);
    }
    let port = serve_routes(&e, routes);
    let url = format!("http://127.0.0.1:{port}/m/stream.mpd");
    let run = |choice: StreamChoice, name: &str| {
        let job = StreamJob { source: url.clone(), choice, ..Default::default() };
        let id = e.engine.add_stream(stream_opts(&e, url.clone(), name, 2), job);
        wait(&e, id, 30, |i| i.rec.lock().status == Status::Completed)
    };
    let hi = run(StreamChoice::Best, "best.mpd");
    assert_eq!(hi.file_name, "best.mp4");
    assert_eq!(std::fs::read(hi.path()).unwrap(), want["hi"]);
    let lo = run(StreamChoice::Height(400), "small.mpd");
    assert_eq!(std::fs::read(lo.path()).unwrap(), want["lo"]);
    let au = run(StreamChoice::AudioOnly, "sound.mpd");
    assert_eq!(au.file_name, "sound.m4a");
    assert_eq!(std::fs::read(au.path()).unwrap(), a_all);
    // The dialog's list: both heights and "Audio only"; the videos have their sound apart.
    let info = e.rt.block_on(streams::inspect(&e.engine, &url, &Vec::new())).unwrap();
    assert!(info.dash);
    let labels: Vec<_> = info.qualities.iter().map(|q| (q.label.as_str(), q.no_sound)).collect();
    assert_eq!(labels, [("720p", true), ("360p", true), ("Audio only", false)]);
    assert_eq!(info.seconds, 12.0);
}

#[test]
fn a_paused_stream_continues_where_it_stopped() {
    let e = env("hls_resume");
    let mut routes = Routes::new();
    let parts: Vec<Vec<u8>> = (0..8).map(|i| piece_bytes(i, 40_000)).collect();
    for (i, p) in parts.iter().enumerate() {
        route(&mut routes, &format!("/p/{i}.ts"), "video/mp2t", p.clone());
    }
    route(&mut routes, "/slow.m3u8", "application/x-mpegURL", hls_playlist(8, "ts", "").into_bytes());
    let port = serve_routes(&e, routes);
    let id = e.engine.add(stream_opts(&e, format!("http://127.0.0.1:{port}/slow.m3u8"), "slow", 1));
    e.engine.set_speed_limit(&[id], 80); // about 2 pieces a second at 80 KB/s... 40 KB each
    let mid = wait(&e, id, 30, |i| i.rec.lock().stream.as_ref().is_some_and(|s| s.pieces_done >= 2));
    e.engine.pause(id);
    let stopped = wait(&e, id, 10, |i| i.rec.lock().status == Status::Stopped);
    let done_before = stopped.stream.as_ref().unwrap().pieces_done;
    assert!(done_before >= 2 && (done_before as usize) < 8, "paused part way: {done_before}");
    assert_eq!(stopped.stream.as_ref().unwrap().out_len, mid.stream.as_ref().map(|s| s.out_len).unwrap().max(stopped.stream.as_ref().unwrap().out_len));
    assert!(stopped.total_size.is_some_and(|t| t > stopped.downloaded()), "an estimate while it runs");
    e.engine.set_speed_limit(&[id], 0);
    e.engine.start(id);
    let rec = wait(&e, id, 30, |i| i.rec.lock().status == Status::Completed);
    assert_eq!(std::fs::read(rec.path()).unwrap(), parts.concat());
}

#[test]
fn stream_playlist_parsing_details() {
    let base = url::Url::parse("https://cdn.example/a/b/list.m3u8?token=1").unwrap();
    let a = streams::attr_list("BANDWIDTH=1000,CODECS=\"avc1.4d401f,mp4a.40.2\",RESOLUTION=1280x720");
    assert_eq!(a.iter().find(|(k, _)| k == "CODECS").map(|(_, v)| v.as_str()), Some("avc1.4d401f,mp4a.40.2"));
    assert_eq!(a.len(), 3);
    // Relative links resolve against the playlist's own address.
    let streams::Hls::Media(m) = streams::parse_hls("#EXTM3U\n#EXTINF:2.5,\nseg1.ts\n#EXTINF:2.5,\n../x/seg2.ts\n#EXT-X-ENDLIST\n", &base).unwrap() else { panic!() };
    assert_eq!(m.pieces[0].url, "https://cdn.example/a/b/seg1.ts");
    assert_eq!(m.pieces[1].url, "https://cdn.example/a/x/seg2.ts");
    assert_eq!(m.seconds, 5.0);
    assert!(m.ended && !m.fmp4);
    // Not a playlist at all.
    assert!(streams::parse_hls("<html>hi</html>", &base).is_err());
    assert!(streams::parse_hls("#EXTM3U\n#EXT-X-ENDLIST\n", &base).is_err());
    assert_eq!(streams::fill_template("v-$RepresentationID$-$Number%05d$-$Time$.m4s", "hd", 0, 7, 123), "v-hd-00007-123.m4s");
    assert_eq!(streams::iso_seconds("PT1H2M3.5S"), Some(3723.5));
    assert!(streams::looks_like_stream("https://x.org/a/b.M3U8?sig=abc"));
    assert!(streams::looks_like_stream("https://x.org/manifest.mpd"));
    assert!(!streams::looks_like_stream("https://x.org/file.zip?x=.m3u8"));
}

/// A silent start from the extension looks at the link first: a file passes (and gives its
/// name), a web page, a missing link or a dead port send it to the dialog (None).
#[test]
fn silent_start_checks_the_link_first() {
    let e = env("silent_look");
    let mut routes = Routes::new();
    routes.insert("/login".into(), (200, "text/html; charset=utf-8", String::new(), b"<html>Sign in</html>".to_vec()));
    routes.insert("/dl/app.zip".into(), (200, "application/zip", String::new(), pattern(1000)));
    routes.insert(
        "/get?id=7".into(),
        (200, "application/octet-stream", "Content-Disposition: attachment; filename=\"named.bin\"\r\n".into(), pattern(500)),
    );
    let port = e.rt.block_on(serve_paths(Arc::new(routes), false, Arc::new(std::sync::atomic::AtomicUsize::new(0))));
    let inner = &e.engine.0;
    let look = |p: &str| e.rt.block_on(inner.look_before_start(&format!("http://127.0.0.1:{port}{p}"), &Vec::new()));
    assert!(look("/login").is_none(), "a web page opens the dialog");
    assert!(look("/nothing.zip").is_none(), "a 404 opens the dialog");
    assert_eq!(look("/dl/app.zip").map(|i| i.file_name), Some(Some("app.zip".to_string())));
    assert_eq!(look("/get?id=7").map(|i| i.file_name), Some(Some("named.bin".to_string())), "the server's name wins");
    // Nothing listening there at all.
    let dead = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    assert!(e.rt.block_on(inner.look_before_start(&format!("http://127.0.0.1:{dead}/a.zip"), &Vec::new())).is_none());
}

/// The extensions that pinged are listed with a cleaned-up version and a known browser name.
#[test]
fn a_web_page_cannot_read_the_version() {
    let e = env("ping_page");
    // A free port, found and let go again.
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let token = CancellationToken::new();
    e.rt.spawn(crate::integration::serve(e.engine.0.clone(), port, token.clone()));
    let ask = |headers: &str| {
        e.rt.block_on(async {
            let mut s = loop {
                match tokio::net::TcpStream::connect(("127.0.0.1", port)).await {
                    Ok(s) => break s,
                    Err(_) => tokio::time::sleep(Duration::from_millis(20)).await,
                }
            };
            s.write_all(format!("GET /ping HTTP/1.1\r\nHost: localhost\r\n{headers}\r\n").as_bytes()).await.unwrap();
            let mut reply = String::new();
            s.read_to_string(&mut reply).await.unwrap();
            reply
        })
    };
    let page = ask("Origin: https://example.com\r\n");
    assert!(page.starts_with("HTTP/1.1 403") && !page.contains("version") && !page.contains("Access-Control"), "{page}");
    // The extension and programs on this PC are answered as before.
    for headers in ["Origin: moz-extension://abc\r\n", "Origin: chrome-extension://abc\r\n", ""] {
        assert!(ask(headers).contains("\"version\""), "{headers}");
    }
    token.cancel();
}

#[test]
fn extension_pings_are_remembered() {
    let e = env("ext_ping");
    assert!(e.engine.extensions_seen().is_empty());
    crate::integration::note_extension(&e.engine.0, "ext=0.1.9&browser=firefox");
    crate::integration::note_extension(&e.engine.0, "ext=<b>0.1.8</b>&browser=weirdbrowser");
    let seen = e.engine.extensions_seen();
    let get = |b: &str| seen.iter().find(|s| s.0 == b).map(|s| s.1.clone());
    assert_eq!(get("firefox").as_deref(), Some("0.1.9"));
    assert_eq!(get("other").as_deref(), Some("0.1.8"));
    assert!(seen.iter().all(|s| s.2 > 0));
}

/// Live check against real sites (GitHub's asset digest, Node.js's SHASUMS256.txt, Ubuntu's
/// SHA256SUMS): `cargo test --release live_checksum_lookup -- --ignored --nocapture`.
#[test]
#[ignore]
fn live_checksum_lookup() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    let client = reqwest::Client::builder().user_agent(concat!("ByteRush/", env!("CARGO_PKG_VERSION"))).build().unwrap();
    for url in [
        "https://github.com/smirsyad/downtrail/releases/download/v0.2.2/ByteRush-0.2.2-windows-x64.zip",
        "https://nodejs.org/dist/v22.11.0/node-v22.11.0-x64.msi",
        "https://releases.ubuntu.com/24.04/ubuntu-24.04.3-desktop-amd64.iso",
        "https://example.com/nothing-here.zip",
    ] {
        let t = Instant::now();
        let found = rt.block_on(crate::checksum::lookup(&client, url, &[], GITHUB_API));
        println!("{url}\n  -> {found:?} ({} ms)", t.elapsed().as_millis());
    }
}

#[test]
fn progress_file_is_applied_on_load_and_cleared_by_a_full_save() {
    let e = env("progress");
    let id = e.engine.add(AddOptions {
        after: 0,
        checksum: None,
        checksum_source: None,
        find_checksum: false,
        overwrite: false,
        url: "http://127.0.0.1:9/files/big.bin".into(),
        file_name: None,
        save_dir: e.dir.clone(),
        connections: 2,
        queue_id: None,
        start: false,
        size_hint: Some(200),
        resumable_hint: true,
        headers: Vec::new(),
    });
    e.engine.0.save();
    let state = e.dir.join("state.json");
    let progress = e.dir.join(PROGRESS_FILE);
    std::fs::write(&progress, format!(r#"{{"{id}":[{{"start":0,"end":100,"downloaded":60}},{{"start":100,"end":200,"downloaded":10}}]}}"#)).unwrap();
    let again = Engine::with_data_file(e.rt.handle().clone(), state.clone());
    let rec = again.items().into_iter().find(|i| i.id == id).unwrap().rec.lock().clone();
    assert_eq!(rec.downloaded(), 70);
    // Looked up through the id index.
    assert!(again.0.find(id).is_some());
    again.0.save();
    assert!(!progress.exists(), "a full save makes the progress file redundant");
}

#[test]
fn portable_marker_moves_the_data_folder() {
    let exe_dir = std::env::current_exe().unwrap().parent().unwrap().to_path_buf();
    let marker = exe_dir.join("portable.txt");
    std::fs::write(&marker, "").unwrap();
    let found = portable_dir();
    std::fs::remove_file(&marker).unwrap();
    assert_eq!(found, Some(exe_dir.join("data")));
    assert_eq!(portable_dir(), None);
}

// Automatic retries, queue speed limit, log kept across restarts

fn add_to(e: &Env, url: String, queue_id: Option<u64>) -> u64 {
    e.engine.add(AddOptions {
        after: 0,
        checksum: None,
        checksum_source: None,
        find_checksum: false,
        overwrite: false,
        url,
        file_name: None,
        save_dir: e.dir.clone(),
        connections: 2,
        queue_id,
        start: false,
        size_hint: None,
        resumable_hint: false,
        headers: Vec::new(),
    })
}

fn wait_failed(e: &Env, id: u64) -> Arc<Item> {
    let item = e.engine.0.find(id).unwrap();
    let deadline = Instant::now() + Duration::from_secs(30);
    while !(matches!(item.rec.lock().status, Status::Failed(_)) && !item.is_running()) {
        assert!(Instant::now() < deadline, "did not fail; status {:?}", item.rec.lock().status);
        std::thread::sleep(Duration::from_millis(20));
    }
    item
}

#[test]
fn a_missing_file_fails_at_once_instead_of_retrying() {
    assert!(is_final_reply(&anyhow::anyhow!("server responded 404 Not Found")));
    assert!(is_final_reply(&anyhow::anyhow!("server responded 403 Forbidden")));
    assert!(!is_final_reply(&anyhow::anyhow!("server responded 429 Too Many Requests")));
    assert!(!is_final_reply(&anyhow::anyhow!("server responded 408 Request Timeout")));
    assert!(!is_final_reply(&anyhow::anyhow!("server responded 503 Service Unavailable")));
    assert!(!is_final_reply(&anyhow::anyhow!("connection failed")));

    // With the default 5 retries, a 404 used to sit on "Connecting" for ~25 s of back-off.
    let e = env("finalreply");
    let mut st = e.engine.settings();
    st.max_retries = 5;
    e.engine.update_settings(st);
    let mut routes = Routes::new();
    routes.insert("/gone.zip".into(), (404, "text/plain", String::new(), Vec::new()));
    let port = e.rt.block_on(serve_paths(Arc::new(routes), false, Arc::new(Default::default())));
    let gone = add_to(&e, format!("http://127.0.0.1:{port}/gone.zip"), None);
    let t0 = std::time::Instant::now();
    e.engine.start(gone);
    wait_failed(&e, gone);
    assert!(t0.elapsed() < Duration::from_secs(3), "took {:?}", t0.elapsed());
}

#[test]
fn server_errors_are_retried_later_and_client_errors_are_not() {
    assert!(is_server_error(&anyhow::anyhow!("server responded 503 Service Unavailable")));
    assert!(is_server_error(&anyhow::anyhow!("server keeps refusing connections (rate limited)")));
    assert!(!is_server_error(&anyhow::anyhow!("server responded 404 Not Found")));
    assert!(!is_server_error(&anyhow::anyhow!("server responded 403 Forbidden")));

    let e = env("retrylater");
    let mut st = e.engine.settings();
    st.max_retries = 0;
    st.retry_max = 2;
    e.engine.update_settings(st);
    let mut routes = Routes::new();
    routes.insert("/down.zip".into(), (500, "text/plain", String::new(), Vec::new()));
    routes.insert("/gone.zip".into(), (404, "text/plain", String::new(), Vec::new()));
    let port = e.rt.block_on(serve_paths(Arc::new(routes), false, Arc::new(Default::default())));

    // 404: stays failed, nothing scheduled.
    let gone = add_to(&e, format!("http://127.0.0.1:{port}/gone.zip"), None);
    e.engine.start(gone);
    assert!(wait_failed(&e, gone).retry_at().is_none());

    // 500: scheduled in 2 min, then 5 min, then given up (retry_max = 2).
    let down = add_to(&e, format!("http://127.0.0.1:{port}/down.zip"), None);
    e.engine.start(down);
    let item = wait_failed(&e, down);
    let at = item.retry_at().expect("a server error should schedule a retry");
    assert!((at - util::now_unix() - 120).abs() <= 2, "first retry after 2 minutes");
    assert!(e.engine.drain_events().iter().any(|ev| matches!(ev, Event::Failed { retry_minutes: Some(2), .. })));
    // Due now: the retry tick starts it, it fails again, the next one is 5 minutes out.
    item.retry_at.store(1, Relaxed);
    e.engine.0.tick_retry();
    std::thread::sleep(Duration::from_millis(200));
    let item = wait_failed(&e, down);
    let at = item.retry_at().expect("second retry");
    assert!((at - util::now_unix() - 300).abs() <= 2, "second retry after 5 minutes");
    item.retry_at.store(1, Relaxed);
    e.engine.0.tick_retry();
    std::thread::sleep(Duration::from_millis(200));
    let item = wait_failed(&e, down);
    assert!(item.retry_at().is_none(), "no more than retry_max attempts");
    let retries = item.log_entries().iter().filter(|(_, l)| matches!(l, LogEntry::RetryLater { .. })).count();
    assert_eq!(retries, 2);

    // Starting it by hand gives it its retries back; pausing cancels a scheduled one.
    e.engine.start(down);
    let item = wait_failed(&e, down);
    assert!(item.retry_at().is_some());
    e.engine.pause(down);
    assert!(item.retry_at().is_none());
}

#[test]
fn retry_continues_the_download_once_the_server_is_back() {
    let e = env("retryback");
    let mut st = e.engine.settings();
    st.max_retries = 0;
    st.auto_resume = false; // a lost connection is then retried on the timer too
    e.engine.update_settings(st);
    let port = { std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port() };
    let id = add_to(&e, format!("http://127.0.0.1:{port}/files/data.bin"), None);
    e.engine.start(id);
    let item = wait_failed(&e, id);
    assert!(item.retry_at().is_some());
    let data = Arc::new(pattern(1024 * 1024));
    e.rt.block_on(serve_full(data.clone(), true, 0, None, usize::MAX, usize::MAX, port));
    item.retry_at.store(1, Relaxed);
    e.engine.0.tick_retry();
    let rec = wait(&e, id, 30, |i| i.rec.lock().status == Status::Completed);
    assert_eq!(std::fs::read(rec.path()).unwrap(), *data);
    assert!(item.retry_at().is_none() && item.retries.load(Relaxed) == 0);
}

#[test]
fn queue_speed_limit_is_shared_by_its_downloads() {
    let e = env("queuelimit");
    let data = Arc::new(pattern(1024 * 1024));
    let port = e.rt.block_on(serve(data.clone(), true, 0));
    let qid = e.engine.add_queue("Slow");
    let mut q = e.engine.queues().into_iter().find(|q| q.id == qid).unwrap();
    q.speed_limit_kbps = 512;
    e.engine.update_queue(&q);
    let a = add_to(&e, format!("http://127.0.0.1:{port}/files/a.bin"), Some(qid));
    let b = add_to(&e, format!("http://127.0.0.1:{port}/files/b.bin"), Some(qid));
    let t0 = Instant::now();
    e.engine.start(a);
    e.engine.start(b);
    wait(&e, a, 30, |i| i.rec.lock().status == Status::Completed);
    wait(&e, b, 30, |i| i.rec.lock().status == Status::Completed);
    let secs = t0.elapsed().as_secs_f64();
    // 2 MB through one 512 KB/s limit: about 4 s (each alone would have taken about 2 s).
    assert!(secs > 2.8, "the queue's limit should be shared, took {secs:.1} s");
    // Remembered, and dropping the limit applies to the queue's limiter.
    let again = Engine::with_data_file(e.rt.handle().clone(), { e.engine.0.save(); e.dir.join("state.json") });
    assert_eq!(again.queues().iter().find(|q| q.id == qid).unwrap().speed_limit_kbps, 512);
    q.speed_limit_kbps = 0;
    e.engine.update_queue(&q);
    assert_eq!(e.engine.0.queue_limits.read()[&qid].rate.load(Relaxed), 0);
}

#[test]
fn log_of_unfinished_downloads_survives_a_restart() {
    let e = env("logkeep");
    let mut st = e.engine.settings();
    st.max_retries = 0;
    st.retry_failed = false;
    e.engine.update_settings(st);
    let data = Arc::new(pattern(64 * 1024));
    let port = e.rt.block_on(serve(data.clone(), true, 0));
    let done = add_to(&e, format!("http://127.0.0.1:{port}/files/done.bin"), None);
    e.engine.start(done);
    wait(&e, done, 30, |i| i.rec.lock().status == Status::Completed);
    let dead = { std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port() };
    let failed = add_to(&e, format!("http://127.0.0.1:{dead}/files/x.bin"), None);
    e.engine.start(failed);
    wait_failed(&e, failed);
    // Lots of lines: only the last LOG_KEEP are saved.
    let item = e.engine.0.find(failed).unwrap();
    for part in 0..80 {
        item.log(LogEntry::Retry { part, error: "x".into() });
    }
    e.engine.0.save();
    let again = Engine::with_data_file(e.rt.handle().clone(), e.dir.join("state.json"));
    let log = again.0.find(failed).unwrap().log_entries();
    assert_eq!(log.len(), LOG_KEEP + 1);
    assert_eq!(log.last().unwrap().1, LogEntry::Reopened);
    assert_eq!(log[LOG_KEEP - 1].1, LogEntry::Retry { part: 79, error: "x".into() });
    assert!(again.0.find(done).unwrap().log_entries().is_empty(), "finished downloads don't keep a log");

    // A retry planned before closing is still planned after opening.
    item.log(LogEntry::RetryLater { attempt: 2, max: 3, minutes: 5 });
    e.engine.0.save();
    let again = Engine::with_data_file(e.rt.handle().clone(), e.dir.join("state.json"));
    let it = again.0.find(failed).unwrap();
    let due = it.retry_at().expect("retry kept across the restart");
    assert!((due - util::now_unix() - 300).abs() <= 3);
    assert_eq!(it.retries.load(Relaxed), 2);
    // And after another restart (the log now ends with "reopened").
    again.0.save();
    let third = Engine::with_data_file(e.rt.handle().clone(), e.dir.join("state.json"));
    assert!(third.0.find(failed).unwrap().retry_at().is_some(), "retry kept across a second restart");
}

#[test]
fn zip_is_unpacked_into_its_own_folder_and_never_outside_it() {
    use std::io::Write;
    let e = env("unzip");
    let zip_path = e.dir.join("photos.zip");
    {
        let mut w = ::zip::ZipWriter::new(std::fs::File::create(&zip_path).unwrap());
        let opts = ::zip::write::SimpleFileOptions::default().compression_method(::zip::CompressionMethod::Stored);
        w.start_file("a.txt", opts).unwrap();
        w.write_all(b"hello").unwrap();
        w.start_file("sub/b.txt", opts).unwrap();
        w.write_all(b"world").unwrap();
        // A hostile entry: must not land next to the zip.
        w.start_file("../escaped.txt", opts).unwrap();
        w.write_all(b"nope").unwrap();
        w.finish().unwrap();
    }
    let (folder, files) = extract_archive(&zip_path).unwrap();
    assert_eq!(folder, e.dir.join("photos"));
    assert_eq!(files, 2);
    assert_eq!(std::fs::read(folder.join("a.txt")).unwrap(), b"hello");
    assert_eq!(std::fs::read(folder.join("sub").join("b.txt")).unwrap(), b"world");
    assert!(!e.dir.join("escaped.txt").exists());
    // An archive without a Mark of the Web gives files without one.
    assert_eq!(util::read_mark(&folder.join("a.txt")), None);
    // Unpacking again doesn't mix into the first folder. The archive now has a mark (as one
    // downloaded from the internet does), and every unpacked file gets it.
    let mark = util::web_mark("https://example.com/photos.zip", None);
    util::write_mark(&zip_path, &mark);
    let (again, _) = extract_archive(&zip_path).unwrap();
    assert_eq!(again, e.dir.join("photos (2)"));
    if cfg!(windows) {
        assert_eq!(util::read_mark(&again.join("a.txt")).as_deref(), Some(mark.as_slice()));
        assert_eq!(util::read_mark(&again.join("sub").join("b.txt")).as_deref(), Some(mark.as_slice()));
    }
    // Not a zip: an error, and no folder left behind.
    let bad = e.dir.join("bad.zip");
    std::fs::write(&bad, b"not a zip").unwrap();
    assert!(extract_archive(&bad).is_err());
    assert!(!e.dir.join("bad").exists());
    // A locked one says so. Bit 0 of an entry's flags marks it encrypted.
    let mut locked = std::fs::read(&zip_path).unwrap();
    for i in 0..locked.len() - 4 {
        match &locked[i..i + 4] {
            b"PK\x03\x04" => locked[i + 6] |= 1,
            b"PK\x01\x02" => locked[i + 8] |= 1,
            _ => {}
        }
    }
    let locked_path = e.dir.join("locked.zip");
    std::fs::write(&locked_path, locked).unwrap();
    assert!(extract_archive(&locked_path).unwrap_err().to_string().contains("password"));
    assert!(!e.dir.join("locked").exists());
}

#[test]
fn windows_has_an_icon_for_a_file_type() {
    let (w, h, px) = crate::win32::file_icon(std::path::Path::new("file.txt"), true).expect("an icon for .txt");
    assert!(w >= 16 && h >= 16 && px.len() == w * h * 4);
    assert!(px.chunks_exact(4).any(|p| p[3] > 0), "some of it is visible");
}

/// Writes a jump list for a throwaway app ID, checks Windows accepted it, and removes it again.
#[test]
fn jump_list_is_accepted_by_windows() {
    crate::win32::init_ole();
    let id = "ByteRush.JumpListTest";
    let tasks = [("New download".to_string(), "--new"), ("Open downloads folder".to_string(), "--open-folder")];
    assert_eq!(crate::win32::jump_list_for(id, &tasks), Ok(()));
    assert_eq!(crate::win32::jump_list_for(id, &[]), Ok(()));
}

#[test]
fn tar_tgz_and_7z_are_unpacked_and_kept_inside_their_folder() {
    use std::io::Write;
    let e = env("unpack_more");
    // A tar with a file, a file in a folder, and a hostile "../" entry.
    fn mk_tar(w: Box<dyn std::io::Write>) {
        let mut b = tar::Builder::new(w);
        for (name, data) in [("readme.txt", &b"hello"[..]), ("docs/guide.txt", &b"guide"[..]), ("../escaped.txt", &b"nope"[..])] {
            let mut h = tar::Header::new_gnu();
            h.set_size(data.len() as u64);
            h.set_mode(0o644);
            h.set_entry_type(tar::EntryType::Regular);
            // Written raw, so the builder doesn't refuse "../".
            h.as_old_mut().name[..name.len()].copy_from_slice(name.as_bytes());
            h.set_cksum();
            b.append(&h, data).unwrap();
        }
        b.into_inner().unwrap().flush().unwrap();
    }
    mk_tar(Box::new(std::fs::File::create(e.dir.join("pack.tar")).unwrap()));
    {
        let gz = flate2::write::GzEncoder::new(std::fs::File::create(e.dir.join("pack2.tar.gz")).unwrap(), flate2::Compression::fast());
        let mut b = tar::Builder::new(gz);
        let mut h = tar::Header::new_gnu();
        h.set_size(5);
        h.set_mode(0o644);
        b.append_data(&mut h, "docs/guide.txt", &b"guide"[..]).unwrap();
        b.into_inner().unwrap().finish().unwrap();
    }
    let (f1, n1) = extract_archive(&e.dir.join("pack.tar")).unwrap();
    assert_eq!((f1.clone(), n1), (e.dir.join("pack"), 2));
    assert_eq!(std::fs::read(f1.join("readme.txt")).unwrap(), b"hello");
    assert!(!e.dir.join("escaped.txt").exists(), "nothing outside the folder");
    let (f2, n2) = extract_archive(&e.dir.join("pack2.tar.gz")).unwrap();
    assert_eq!((f2.clone(), n2), (e.dir.join("pack2"), 1));
    assert_eq!(std::fs::read(f2.join("docs").join("guide.txt")).unwrap(), b"guide");
    // 7z, made with the crate's own encoder (test build only).
    let src = e.dir.join("src7");
    std::fs::create_dir_all(src.join("sub")).unwrap();
    std::fs::write(src.join("a.txt"), b"seven").unwrap();
    std::fs::write(src.join("sub").join("b.txt"), b"zip").unwrap();
    sevenz_rust2::compress_to_path(&src, e.dir.join("bundle.7z")).unwrap();
    let (f3, n3) = extract_archive(&e.dir.join("bundle.7z")).unwrap();
    assert_eq!(n3, 2);
    let all = walk(&f3);
    assert!(all.iter().any(|(n, d)| n == "a.txt" && d == b"seven") && all.iter().any(|(n, d)| n == "b.txt" && d == b"zip"), "{all:?}");
    assert_eq!(ArchiveKind::of("Data.TGZ").map(|k| k.1), Some("Data".to_string()));
    assert_eq!(ArchiveKind::of("movie.mp4"), None);
}

/// Stored (uncompressed) RAR files, written by hand: RAR 5 and RAR 4 with `readme.txt` and
/// `docs/guide.txt`, and a RAR 5 with an extra `../escaped.txt`.
const RAR5: [u8; 94] = [
    0x52, 0x61, 0x72, 0x21, 0x1a, 0x07, 0x01, 0x00, 0xc5, 0x1a, 0x33, 0x32, 0x03, 0x01, 0x00, 0x00, 0x90, 0x9d, 0x74, 0x79, 0x17, 0x02, 0x02, 0x05, 0x04, 0x05,
    0x00, 0x86, 0xa6, 0x10, 0x36, 0x00, 0x01, 0x0a, 0x72, 0x65, 0x61, 0x64, 0x6d, 0x65, 0x2e, 0x74, 0x78, 0x74, 0x68, 0x65, 0x6c, 0x6c, 0x6f, 0x82, 0xae, 0x1f,
    0xdf, 0x1b, 0x02, 0x02, 0x05, 0x04, 0x05, 0x00, 0x35, 0xc7, 0x9e, 0xca, 0x00, 0x01, 0x0e, 0x64, 0x6f, 0x63, 0x73, 0x2f, 0x67, 0x75, 0x69, 0x64, 0x65, 0x2e,
    0x74, 0x78, 0x74, 0x67, 0x75, 0x69, 0x64, 0x65, 0x19, 0xb2, 0x3a, 0x35, 0x03, 0x05, 0x00, 0x00,
];
const RAR4: [u8; 125] = [
    0x52, 0x61, 0x72, 0x21, 0x1a, 0x07, 0x00, 0xcf, 0x90, 0x73, 0x00, 0x00, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x1a, 0xd5, 0x74, 0x00, 0x80, 0x2a,
    0x00, 0x05, 0x00, 0x00, 0x00, 0x05, 0x00, 0x00, 0x00, 0x02, 0x86, 0xa6, 0x10, 0x36, 0x00, 0x00, 0x21, 0x5a, 0x14, 0x30, 0x0a, 0x00, 0x20, 0x00, 0x00, 0x00,
    0x72, 0x65, 0x61, 0x64, 0x6d, 0x65, 0x2e, 0x74, 0x78, 0x74, 0x68, 0x65, 0x6c, 0x6c, 0x6f, 0x1f, 0x55, 0x74, 0x00, 0x80, 0x2e, 0x00, 0x05, 0x00, 0x00, 0x00,
    0x05, 0x00, 0x00, 0x00, 0x02, 0x35, 0xc7, 0x9e, 0xca, 0x00, 0x00, 0x21, 0x5a, 0x14, 0x30, 0x0e, 0x00, 0x20, 0x00, 0x00, 0x00, 0x64, 0x6f, 0x63, 0x73, 0x2f,
    0x67, 0x75, 0x69, 0x64, 0x65, 0x2e, 0x74, 0x78, 0x74, 0x67, 0x75, 0x69, 0x64, 0x65, 0xc4, 0x3d, 0x7b, 0x00, 0x40, 0x07, 0x00,
];
const RAR5_EVIL: [u8; 130] = [
    0x52, 0x61, 0x72, 0x21, 0x1a, 0x07, 0x01, 0x00, 0xc5, 0x1a, 0x33, 0x32, 0x03, 0x01, 0x00, 0x00, 0x90, 0x9d, 0x74, 0x79, 0x17, 0x02, 0x02, 0x05, 0x04, 0x05,
    0x00, 0x86, 0xa6, 0x10, 0x36, 0x00, 0x01, 0x0a, 0x72, 0x65, 0x61, 0x64, 0x6d, 0x65, 0x2e, 0x74, 0x78, 0x74, 0x68, 0x65, 0x6c, 0x6c, 0x6f, 0x82, 0xae, 0x1f,
    0xdf, 0x1b, 0x02, 0x02, 0x05, 0x04, 0x05, 0x00, 0x35, 0xc7, 0x9e, 0xca, 0x00, 0x01, 0x0e, 0x64, 0x6f, 0x63, 0x73, 0x2f, 0x67, 0x75, 0x69, 0x64, 0x65, 0x2e,
    0x74, 0x78, 0x74, 0x67, 0x75, 0x69, 0x64, 0x65, 0xfa, 0x05, 0x1a, 0x46, 0x1b, 0x02, 0x02, 0x04, 0x04, 0x04, 0x00, 0x10, 0x3f, 0xd1, 0xab, 0x00, 0x01, 0x0e,
    0x2e, 0x2e, 0x2f, 0x65, 0x73, 0x63, 0x61, 0x70, 0x65, 0x64, 0x2e, 0x74, 0x78, 0x74, 0x6e, 0x6f, 0x70, 0x65, 0x19, 0xb2, 0x3a, 0x35, 0x03, 0x05, 0x00, 0x00,
];

#[test]
fn rar_names_and_parts_are_recognised() {
    assert_eq!(ArchiveKind::of("pics.RAR"), Some((ArchiveKind::Rar, "pics".to_string())));
    assert_eq!(ArchiveKind::of("set.part1.rar"), Some((ArchiveKind::Rar, "set".to_string())));
    assert_eq!(ArchiveKind::of("set.part01.rar"), Some((ArchiveKind::Rar, "set".to_string())));
    assert_eq!(ArchiveKind::of("set.part2.rar"), None, "later parts are not unpacked on their own");
    assert_eq!(ArchiveKind::of("set.part10.rar"), None);
    assert_eq!(ArchiveKind::of("party.rar").map(|k| k.1), Some("party".to_string()));
    assert_eq!(ArchiveKind::of(".rar"), None);
}

#[test]
fn rar_is_unpacked_with_windows_tar_and_stays_inside_its_folder() {
    let e = env("unpack_rar");
    for (file, bytes) in [("five.rar", &RAR5[..]), ("four.rar", &RAR4[..])] {
        std::fs::write(e.dir.join(file), bytes).unwrap();
    }
    std::fs::write(e.dir.join("evil.rar"), RAR5_EVIL).unwrap();
    let (folder, n) = match extract_archive(&e.dir.join("five.rar")) {
        Ok(r) => r,
        // An older Windows has no RAR support in its tar.exe; nothing to check there.
        Err(err) if format!("{err:#}").contains("can't unpack RAR") || format!("{err:#}").contains("no tar.exe") => return,
        Err(err) => panic!("{err:#}"),
    };
    assert_eq!((folder.clone(), n), (e.dir.join("five"), 2));
    assert_eq!(std::fs::read(folder.join("readme.txt")).unwrap(), b"hello");
    assert_eq!(std::fs::read(folder.join("docs").join("guide.txt")).unwrap(), b"guide");
    let (f4, n4) = extract_archive(&e.dir.join("four.rar")).unwrap();
    assert_eq!(n4, 2);
    assert_eq!(std::fs::read(f4.join("docs").join("guide.txt")).unwrap(), b"guide");
    // The "../escaped.txt" entry is left out; the other two come through.
    let (fe, ne) = extract_archive(&e.dir.join("evil.rar")).unwrap();
    assert_eq!(ne, 2);
    assert!(!e.dir.join("escaped.txt").exists() && !fe.join("escaped.txt").exists());
    // Not a RAR at all: an error, and no half-made folder left.
    std::fs::write(e.dir.join("junk.rar"), b"this is not an archive").unwrap();
    assert!(extract_archive(&e.dir.join("junk.rar")).is_err());
    assert!(!e.dir.join("junk").exists());
}

fn walk(dir: &std::path::Path) -> Vec<(String, Vec<u8>)> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            out.extend(walk(&p));
        } else {
            out.push((p.file_name().unwrap().to_string_lossy().to_string(), std::fs::read(&p).unwrap()));
        }
    }
    out
}

// FTP

/// A small FTP server: anonymous login, SIZE, REST (unless `no_rest`), EPSV/PASV, RETR of
/// `/files/data.bin`. Each data transfer streams from the REST offset.
async fn serve_ftp(data: Arc<Vec<u8>>, no_rest: bool) -> u16 {
    serve_ftp_as(data, no_rest, crate::ftp::Security::Plain, None).await
}

/// `serve_ftp`, speaking FTPS the way `security` says, with `tls` as its certificate. Without
/// one it refuses AUTH TLS, like a server that has no encryption.
async fn serve_ftp_as(data: Arc<Vec<u8>>, no_rest: bool, security: crate::ftp::Security, tls: Option<tokio_rustls::TlsAcceptor>) -> u16 {
    use crate::ftp::{Security, Stream};
    use tokio::io::{AsyncBufReadExt, BufReader};
    let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = l.local_addr().unwrap().port();
    tokio::spawn(async move {
        loop {
            let Ok((s, _)) = l.accept().await else { return };
            let data = data.clone();
            let tls = tls.clone();
            tokio::spawn(async move {
                let mut s: Stream = Box::new(s);
                if security == Security::Implicit {
                    let Ok(t) = tls.as_ref().unwrap().accept(s).await else { return };
                    s = Box::new(t);
                }
                let mut io = BufReader::new(s);
                let _ = io.write_all(b"220 test server\r\n").await;
                let _ = io.flush().await;
                let mut offset = 0u64;
                let mut pasv: Option<TcpListener> = None;
                let mut private = false;
                let mut line = String::new();
                loop {
                    line.clear();
                    if io.read_line(&mut line).await.unwrap_or(0) == 0 {
                        return;
                    }
                    let cmd = line.trim_end().to_string();
                    let (verb, arg) = cmd.split_once(' ').unwrap_or((cmd.as_str(), ""));
                    let reply = match verb.to_uppercase().as_str() {
                        "AUTH" if security == Security::Explicit => match &tls {
                            Some(tls) => {
                                let _ = io.write_all(b"234 go ahead\r\n").await;
                                let _ = io.flush().await;
                                let Ok(t) = tls.accept(io.into_inner()).await else { return };
                                io = BufReader::new(Box::new(t) as Stream);
                                continue;
                            }
                            None => "502 no encryption here".to_string(),
                        },
                        // A password over a connection that should be encrypted by now.
                        "PASS" if security != Security::Plain && tls.is_none() => return,
                        "PBSZ" => "200 ok".to_string(),
                        "PROT" => {
                            private = arg == "P";
                            "200 ok".to_string()
                        }
                        "USER" => "331 password please".to_string(),
                        "PASS" => "230-welcome\r\n230 logged in".to_string(),
                        "TYPE" => "200 binary".to_string(),
                        "SIZE" if arg == "/files/data.bin" => format!("213 {}", data.len()),
                        "SIZE" if arg == "/files/cut.bin" => "502 not implemented".to_string(),
                        "SIZE" => "550 no such file".to_string(),
                        "REST" if no_rest => "502 not implemented".to_string(),
                        "REST" => {
                            offset = arg.parse().unwrap_or(0);
                            format!("350 restarting at {offset}")
                        }
                        "EPSV" => {
                            let pl = TcpListener::bind("127.0.0.1:0").await.unwrap();
                            let p = pl.local_addr().unwrap().port();
                            pasv = Some(pl);
                            format!("229 Entering Extended Passive Mode (|||{p}|)")
                        }
                        "RETR" => {
                            let Some(pl) = pasv.take() else { return };
                            let _ = io.write_all(b"150 sending\r\n").await;
                            let _ = io.flush().await;
                            let Ok((d, _)) = pl.accept().await else { return };
                            let mut d: Stream = Box::new(d);
                            if private {
                                let Ok(t) = tls.as_ref().unwrap().accept(d).await else { return };
                                d = Box::new(t);
                            }
                            let start = offset as usize;
                            offset = 0;
                            // Gives up half-way, and says so only on the control connection.
                            if arg == "/files/cut.bin" {
                                let _ = d.write_all(&data[..data.len() / 2]).await;
                                let _ = d.flush().await;
                                drop(d);
                                let _ = io.write_all(b"426 transfer aborted\r\n").await;
                                let _ = io.flush().await;
                                continue;
                            }
                            for c in data[start.min(data.len())..].chunks(16 * 1024) {
                                if d.write_all(c).await.is_err() {
                                    break;
                                }
                            }
                            // Dropped without TLS's goodbye, as many real servers do.
                            let _ = d.flush().await;
                            drop(d);
                            "226 done".to_string()
                        }
                        "QUIT" => {
                            let _ = io.write_all(b"221 bye\r\n").await;
                            let _ = io.flush().await;
                            return;
                        }
                        _ => "502 not implemented".to_string(),
                    };
                    if io.write_all(format!("{reply}\r\n").as_bytes()).await.is_err() || io.flush().await.is_err() {
                        return;
                    }
                }
            });
        }
    });
    port
}

#[test]
fn ftp_download_with_several_connections_is_byte_exact() {
    let e = env("ftp");
    let data = Arc::new(pattern(5 * 1024 * 1024 + 123));
    let port = e.rt.block_on(serve_ftp(data.clone(), false));
    let url = format!("ftp://127.0.0.1:{port}/files/data.bin");
    let info = e.rt.block_on(probe(e.engine.0.part_client(), &url, &Vec::new())).unwrap();
    assert_eq!((info.size, info.resumable, info.file_name.as_deref()), (Some(data.len() as u64), true, Some("data.bin")));
    let id = add_to(&e, url, None);
    e.engine.start(id);
    let rec = wait(&e, id, 30, |i| i.rec.lock().status == Status::Completed);
    assert!(rec.total_size == Some(data.len() as u64));
    assert_eq!(std::fs::read(rec.path()).unwrap(), *data);
}

/// A server certificate for 127.0.0.1, and itself, to trust or not.
fn ftps_certificate() -> (tokio_rustls::TlsAcceptor, tokio_rustls::rustls::pki_types::CertificateDer<'static>) {
    use tokio_rustls::rustls::{self, pki_types::PrivateKeyDer};
    let made = rcgen::generate_simple_self_signed(vec!["127.0.0.1".to_string()]).unwrap();
    let cert = made.cert.der().clone();
    let key = PrivateKeyDer::try_from(made.signing_key.serialize_der()).unwrap();
    let config = rustls::ServerConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(vec![cert.clone()], key)
        .unwrap();
    (tokio_rustls::TlsAcceptor::from(Arc::new(config)), cert)
}

#[test]
fn ftps_downloads_both_ways_are_byte_exact() {
    use crate::ftp::Security;
    let e = env("ftps");
    let data = Arc::new(pattern(5 * 1024 * 1024 + 123));
    let (tls, cert) = ftps_certificate();
    crate::ftp::TEST_ROOTS.lock().push(cert);
    for (scheme, security, name) in [("ftpes", Security::Explicit, "explicit"), ("ftps", Security::Implicit, "implicit")] {
        let port = e.rt.block_on(serve_ftp_as(data.clone(), false, security, Some(tls.clone())));
        let url = format!("{scheme}://127.0.0.1:{port}/files/data.bin");
        let info = e.rt.block_on(probe(e.engine.0.part_client(), &url, &Vec::new())).unwrap();
        assert_eq!((info.size, info.resumable), (Some(data.len() as u64), true), "{name}");
        let id = add_to(&e, url, None);
        e.engine.start(id);
        let rec = wait(&e, id, 30, |i| i.rec.lock().status == Status::Completed);
        assert_eq!(std::fs::read(rec.path()).unwrap(), *data, "{name}");
    }
}

#[test]
fn ftps_refuses_an_unknown_certificate_and_never_falls_back_to_plain() {
    use crate::ftp::Security;
    let e = env("ftps_refused");
    let data = Arc::new(pattern(1000));
    // Signed by nobody the app knows.
    let (tls, _) = ftps_certificate();
    let port = e.rt.block_on(serve_ftp_as(data.clone(), false, Security::Explicit, Some(tls)));
    let u = crate::ftp::parse(&format!("ftpes://127.0.0.1:{port}/files/data.bin")).unwrap();
    let error = format!("{:#}", e.rt.block_on(crate::ftp::probe(&u)).unwrap_err());
    assert!(error.contains("secure connection"), "{error}");
    // No encryption on offer: nothing is sent after the refusal (the server would hang up on PASS).
    let port = e.rt.block_on(serve_ftp_as(data, false, Security::Explicit, None));
    let u = crate::ftp::parse(&format!("ftpes://127.0.0.1:{port}/files/data.bin")).unwrap();
    let error = format!("{:#}", e.rt.block_on(crate::ftp::probe(&u)).unwrap_err());
    assert!(error.contains("502"), "{error}");
}

#[test]
fn ftp_without_resume_uses_one_stream() {
    let e = env("ftp_norest");
    let mut st = e.engine.settings();
    st.max_retries = 0;
    st.retry_failed = false;
    e.engine.update_settings(st);
    let data = Arc::new(pattern(3 * 1024 * 1024));
    let port = e.rt.block_on(serve_ftp(data.clone(), true));
    let id = add_to(&e, format!("ftp://127.0.0.1:{port}/files/data.bin"), None);
    e.engine.start(id);
    let rec = wait(&e, id, 30, |i| i.rec.lock().status == Status::Completed);
    assert!(!rec.resumable);
    assert_eq!(std::fs::read(rec.path()).unwrap(), *data);
    // A missing file is a plain failure, not a retry.
    let missing = add_to(&e, format!("ftp://127.0.0.1:{port}/files/none.bin"), None);
    e.engine.start(missing);
    let item = wait_failed(&e, missing);
    assert!(matches!(&item.rec.lock().status, Status::Failed(m) if m.contains("550")), "{:?}", item.rec.lock().status);
}


#[test]
fn an_ftp_transfer_cut_short_is_not_called_finished() {
    let e = env("ftp_cut");
    let mut st = e.engine.settings();
    st.max_retries = 0;
    st.retry_failed = false;
    e.engine.update_settings(st);
    // No size to compare against: only the server's last word tells.
    let port = e.rt.block_on(serve_ftp(Arc::new(pattern(200_000)), false));
    let id = add_to(&e, format!("ftp://127.0.0.1:{port}/files/cut.bin"), None);
    e.engine.start(id);
    wait_failed(&e, id);
}

/// Renamed from ByteRush: the old data folder moves to the new place once, and never over
/// existing data.
#[test]
fn old_data_folder_moves_to_new_name() {
    let base = std::env::temp_dir().join(format!("dt-move-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let old = base.join("ByteRush").join("ByteRush").join("data");
    let new = base.join("Downtrail").join("Downtrail").join("data");
    std::fs::create_dir_all(old.join("sub")).unwrap();
    std::fs::write(old.join("state.json"), b"{\"old\":true}").unwrap();
    std::fs::write(old.join("sub").join("x.txt"), b"x").unwrap();
    crate::engine::move_old_data(&old, &new);
    assert_eq!(std::fs::read(new.join("state.json")).unwrap(), b"{\"old\":true}");
    assert!(new.join("sub").join("x.txt").exists());
    assert!(!base.join("ByteRush").exists(), "empty old folders are removed");

    // Never over data that's already there.
    std::fs::create_dir_all(&old).unwrap();
    std::fs::write(old.join("state.json"), b"{\"older\":true}").unwrap();
    crate::engine::move_old_data(&old, &new);
    assert_eq!(std::fs::read(new.join("state.json")).unwrap(), b"{\"old\":true}");
    assert!(old.join("state.json").exists());
    let _ = std::fs::remove_dir_all(&base);
}

/// The new folder may exist already (the notification icon is written at start): the old data
/// still moves across, and the old folder goes.
#[test]
fn old_data_moves_into_an_existing_new_folder() {
    let base = std::env::temp_dir().join(format!("dt-move2-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let old = base.join("ByteRush").join("ByteRush").join("data");
    let new = base.join("Downtrail").join("Downtrail").join("data");
    std::fs::create_dir_all(&old).unwrap();
    std::fs::create_dir_all(&new).unwrap();
    std::fs::write(old.join("state.json"), b"{}").unwrap();
    std::fs::write(old.join("notification-icon.png"), b"old").unwrap();
    std::fs::write(new.join("notification-icon.png"), b"new").unwrap();
    crate::engine::move_old_data(&old, &new);
    assert_eq!(std::fs::read(new.join("state.json")).unwrap(), b"{}");
    assert_eq!(std::fs::read(new.join("notification-icon.png")).unwrap(), b"new");
    assert!(!base.join("ByteRush").exists(), "the old folder is gone");
    let _ = std::fs::remove_dir_all(&base);
}

fn move_to(e: &Env, id: u64, name: &str, dir: &std::path::Path) -> MoveState {
    let state = Arc::new(Mutex::new(MoveState::Idle));
    e.engine.move_file(id, name.into(), dir.to_path_buf(), state.clone());
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let s = state.lock().clone();
        if s != MoveState::Moving {
            return s;
        }
        assert!(Instant::now() < deadline, "move timed out");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn several_finished_files_move_together_and_nothing_is_replaced() {
    let e = env("movemany");
    let data = Arc::new(pattern(50_000));
    let port = e.rt.block_on(serve(data.clone(), true, 0));
    let url = |n: &str| format!("http://127.0.0.1:{port}/files/{n}");
    let (a, b, c) = (add_to(&e, url("a.bin"), None), add_to(&e, url("b.bin"), None), add_to(&e, url("c.bin"), None));
    e.engine.start(a);
    e.engine.start(b);
    wait(&e, a, 30, |i| i.rec.lock().status == Status::Completed);
    let old_b = wait(&e, b, 30, |i| i.rec.lock().status == Status::Completed).path();
    // A file of the same name is already in the folder; c isn't finished.
    let dest = e.dir.join("together");
    std::fs::create_dir_all(&dest).unwrap();
    std::fs::write(dest.join("b.bin"), b"already here").unwrap();
    let state = Arc::new(Mutex::new(MoveBatch::default()));
    e.engine.move_files(vec![a, b, c], dest.clone(), state.clone());
    let deadline = Instant::now() + Duration::from_secs(10);
    while !state.lock().finished {
        assert!(Instant::now() < deadline, "move timed out");
        std::thread::sleep(Duration::from_millis(5));
    }
    let s = state.lock().clone();
    assert_eq!((s.total, s.done, s.moved), (3, 3, 1));
    assert_eq!(s.failed, vec![("b.bin".to_string(), FileError::Exists), ("c.bin".to_string(), FileError::Busy)]);
    assert_eq!(e.engine.file_path(a).unwrap(), dest.join("a.bin"));
    assert_eq!(std::fs::read(dest.join("a.bin")).unwrap(), *data);
    // The one in the way is untouched, and b stays where it was.
    assert_eq!(std::fs::read(dest.join("b.bin")).unwrap(), b"already here");
    assert_eq!(e.engine.file_path(b).unwrap(), old_b);
    assert!(old_b.is_file());
}

#[test]
fn a_queue_that_ran_asks_for_its_finish_action_and_an_empty_one_does_not() {
    let e = env("queuedone");
    let data = Arc::new(pattern(32 * 1024));
    let port = e.rt.block_on(serve(data.clone(), true, 0));
    let qid = e.engine.add_queue("Night");
    let mut q = e.engine.queues().into_iter().find(|q| q.id == qid).unwrap();
    q.when_done = 2;
    e.engine.update_queue(&q);
    let finished = |e: &Env| -> Option<u8> {
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            e.engine.0.tick_queues();
            if let Some(then) = e.engine.drain_events().into_iter().find_map(|ev| match ev {
                Event::QueueFinished(name, then) if name == "Night" => Some(then),
                _ => None,
            }) {
                return Some(then);
            }
            if Instant::now() > deadline {
                return None;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    };
    let _guard = e.rt.enter();
    // Nothing in it: it finishes at once and asks for nothing.
    e.engine.start_queue(qid);
    assert_eq!(finished(&e), Some(0));
    // With a download: it asks for its choice once that is done.
    let id = add_to(&e, format!("http://127.0.0.1:{port}/files/n.bin"), Some(qid));
    e.engine.start_queue(qid);
    assert_eq!(finished(&e), Some(2));
    assert_eq!(e.engine.0.find(id).unwrap().rec.lock().status, Status::Completed);
    // Kept across a restart.
    let again = Engine::with_data_file(e.rt.handle().clone(), { e.engine.0.save(); e.dir.join("state.json") });
    assert_eq!(again.queues().iter().find(|q| q.id == qid).unwrap().when_done, 2);
}

#[test]
fn a_queue_paused_by_hand_stops_without_saying_it_finished() {
    let e = env("queuepause");
    let qid = e.engine.add_queue("Night");
    let mut q = e.engine.queues().into_iter().find(|q| q.id == qid).unwrap();
    q.when_done = 2;
    e.engine.update_queue(&q);
    let id = add_to(&e, "http://127.0.0.1:9/never.bin".into(), Some(qid));
    let _guard = e.rt.enter();
    let item = e.engine.0.find(id).unwrap();
    // As it is right after pausing: stopped by hand, the queue still active.
    item.rec.lock().status = Status::Stopped;
    item.user_paused.store(true, Relaxed);
    e.engine.0.queues.write().iter_mut().find(|q| q.id == qid).unwrap().active = true;
    e.engine.drain_events();
    e.engine.0.tick_queues();
    assert!(!e.engine.drain_events().iter().any(|ev| matches!(ev, Event::QueueFinished(..))));
    assert!(!e.engine.queues().iter().find(|q| q.id == qid).unwrap().active);
}

#[test]
fn a_download_set_for_a_time_waits_then_starts_and_failed_ones_can_be_retried_together() {
    let e = env("startat");
    let data = Arc::new(pattern(64 * 1024));
    let url = format!("http://127.0.0.1:{}/f.bin", e.rt.block_on(serve(data.clone(), true, 0)));
    let add = |url: String| {
        e.engine.add(AddOptions {
            url,
            after: 0,
            file_name: None,
            save_dir: e.dir.clone(),
            connections: 2,
            queue_id: None,
            start: false,
            size_hint: None,
            resumable_hint: false,
            headers: Vec::new(),
            checksum: None,
            checksum_source: None,
            find_checksum: false,
            overwrite: false,
        })
    };
    let later = add(url.clone());
    e.engine.schedule(later, util::now_unix() + 3600);
    // Resume all leaves it waiting, and so does the clock until its time.
    e.engine.resume_all();
    e.engine.0.tick_start_at();
    let item = e.engine.0.find(later).unwrap();
    assert!(!item.is_running() && item.rec.lock().start_at.is_some());
    // Pausing it cancels the wait.
    e.engine.pause(later);
    assert!(item.rec.lock().start_at.is_none());
    // A time already past (the app was closed then) starts at the next check.
    e.engine.schedule(later, util::now_unix() - 60);
    let _guard = e.rt.enter();
    e.engine.0.tick_start_at();
    let rec = wait(&e, later, 20, |i| i.rec.lock().status == Status::Completed);
    assert_eq!(rec.start_at, None);

    // Retry all failed touches the failed ones only.
    let failed = add(url.clone());
    let paused = add(url);
    e.engine.0.find(failed).unwrap().rec.lock().status = Status::Failed("server responded 500".into());
    e.engine.retry_failed();
    wait(&e, failed, 20, |i| i.rec.lock().status == Status::Completed);
    assert_eq!(e.engine.0.find(paused).unwrap().rec.lock().status, Status::Stopped);
}

#[test]
fn a_clock_time_is_today_until_it_passes_then_tomorrow() {
    use chrono::TimeZone;
    let now = chrono::Local.with_ymd_and_hms(2026, 6, 10, 14, 30, 0).unwrap();
    let on = |d, h, m| chrono::Local.with_ymd_and_hms(2026, 6, d, h, m, 0).unwrap().timestamp();
    assert_eq!(util::next_clock_time(23, 5, now), on(10, 23, 5));
    assert_eq!(util::next_clock_time(2, 0, now), on(11, 2, 0));
    assert_eq!(util::next_clock_time(14, 30, now), on(11, 14, 30));
    assert_eq!(util::clock_time(on(11, 2, 0)), "02:00");
}

#[test]
fn missing_files_are_found_in_a_folder_listed_once_or_asked_one_by_one() {
    let dir = std::env::temp_dir().join(format!("byterush-test-gone-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("a-folder")).unwrap();
    // Enough in one folder for it to be listed.
    let mut paths: Vec<Option<PathBuf>> = (0..LIST_FOLDER_FROM * 2).map(|i| Some(dir.join(format!("File-{i}.bin")))).collect();
    for p in paths.iter().flatten().skip(2) {
        std::fs::write(p, b"x").unwrap();
    }
    // The first two were never written. Then: another case, a folder, a folder that isn't
    // there, and a download that isn't finished.
    paths.push(Some(dir.join("FILE-5.BIN")));
    paths.push(Some(dir.join("a-folder")));
    paths.push(Some(dir.join("no-such-folder").join("x.bin")));
    paths.push(None);
    let gone = files_gone(&paths);
    let expected: Vec<bool> = paths.iter().map(|p| p.as_ref().is_some_and(|p| matches!(p.try_exists(), Ok(false)))).collect();
    assert_eq!(gone, expected);
    assert_eq!(gone.iter().filter(|g| **g).count(), 3);
    // Too few to list: the same answers.
    assert_eq!(files_gone(&paths[..4]), expected[..4]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_finished_file_can_be_renamed_moved_and_found_again() {
    let e = env("rename");
    let data = Arc::new(pattern(100_000));
    let port = e.rt.block_on(serve(data.clone(), true, 0));
    let id = add(&e, port, 2);
    let first = wait(&e, id, 30, |i| i.rec.lock().status == Status::Completed).path();
    let mark = util::read_mark(&first);

    // Never onto another file.
    let taken = e.dir.join("taken.bin");
    std::fs::write(&taken, b"keep me").unwrap();
    assert_eq!(move_to(&e, id, "taken.bin", &e.dir), MoveState::Failed(FileError::Exists));
    assert_eq!(std::fs::read(&taken).unwrap(), b"keep me");
    assert!(first.is_file());
    assert_eq!(move_to(&e, id, "a:b.bin", &e.dir), MoveState::Failed(FileError::BadName));
    assert_eq!(move_to(&e, id, "x.bin", std::path::Path::new("relative")), MoveState::Failed(FileError::BadFolder));

    // Into a new folder under a new name; the entry follows and the Mark of the Web stays.
    let sub = e.dir.join("sorted");
    assert_eq!(move_to(&e, id, "Report.bin", &sub), MoveState::Done);
    let moved = e.engine.file_path(id).unwrap();
    assert_eq!(moved, sub.join("Report.bin"));
    assert!(!first.exists());
    assert_eq!(std::fs::read(&moved).unwrap(), *data);
    assert_eq!(util::read_mark(&moved), mark);
    // Only the letters' case.
    assert_eq!(move_to(&e, id, "report.bin", &sub), MoveState::Done);
    assert!(std::fs::read_dir(&sub).unwrap().any(|f| f.unwrap().file_name() == "report.bin"));

    // Moved away outside Downtrail: noticed, and found again only if it's the same size.
    let elsewhere = e.dir.join("elsewhere.bin");
    std::fs::rename(sub.join("report.bin"), &elsewhere).unwrap();
    e.engine.check_files();
    wait(&e, id, 10, |i| i.is_missing());
    assert_eq!(e.engine.locate_file(id, &taken), Err(FileError::WrongSize));
    assert_eq!(e.engine.locate_file(id, &sub.join("gone.bin")), Err(FileError::Missing));
    assert_eq!(e.engine.locate_file(id, &elsewhere), Ok(()));
    assert_eq!(e.engine.file_path(id).unwrap(), elsewhere);
    assert!(!e.engine.items().iter().find(|i| i.id == id).unwrap().is_missing());
}

// Video sites (yt-dlp from the video pack)

/// A stand-in for yt-dlp: a batch file that prints progress lines, writes the file named in
/// `DT_FAKE_OUT` into its `-P home:` folder and reports it (or fails with the text in
/// `DT_FAKE_ERR`).
#[cfg(windows)]
fn fake_ytdlp(e: &Env) -> PathBuf {
    let path = e.dir.join("fake-yt-dlp.cmd");
    let script = "@echo off\r\n\
        if defined DT_FAKE_ERR (\r\n  echo %DT_FAKE_ERR% 1>&2\r\n  exit /b 1\r\n)\r\n\
        :next\r\n\
        if \"%~1\"==\"\" goto made\r\n\
        if \"%~1\"==\"-P\" set \"OUT=%~2\"\r\n\
        shift\r\n\
        goto next\r\n\
        :made\r\n\
        set \"OUT=%OUT:home:=%\\%DT_FAKE_OUT%\"\r\n\
        echo DT^|downloading^|1000^|4000^|NA^|500^|NA\r\n\
        echo DT^|downloading^|4000^|4000^|NA^|500^|NA\r\n\
        echo DT^|finished^|4000^|4000^|NA^|500^|NA\r\n\
        echo DT^|downloading^|1000^|2000^|NA^|500^|NA\r\n\
        echo DT^|downloading^|2000^|2000^|NA^|500^|NA\r\n\
        echo DT^|finished^|2000^|2000^|NA^|500^|NA\r\n\
        echo DTP^|Merger^|started\r\n\
        echo some bytes> \"%OUT%\"\r\n\
        echo DTP^|MoveFiles^|started\r\n\
        echo DTFILE^|%OUT%\r\n";
    std::fs::write(&path, script).unwrap();
    path
}

/// The stand-in reads its instructions from the environment, which the tests share.
#[cfg(windows)]
static FAKE_ENV: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[cfg(windows)]
#[test]
fn a_video_row_follows_what_yt_dlp_reports_and_ends_with_its_file() {
    let _guard = FAKE_ENV.lock().unwrap_or_else(|p| p.into_inner());
    let e = env("video-ok");
    let fake = fake_ytdlp(&e);
    let mut s = e.engine.settings();
    s.video_pack = true;
    s.ytdlp_path = fake.display().to_string();
    e.engine.update_settings(s);
    let out = e.dir.join("Clip title.mp4");
    std::env::set_var("DT_FAKE_OUT", "Clip title.mp4");
    std::env::remove_var("DT_FAKE_ERR");
    let job = VideoJob { choice: StreamChoice::Height(720), est_bytes: 9000, ..Default::default() };
    let id = e.engine.add_video(stream_opts(&e, "https://video.example/watch?v=abc".into(), "Clip title.mp4", 4), job);
    let rec = wait(&e, id, 20, |i| i.rec.lock().status == Status::Completed);
    assert_eq!(rec.file_name, "Clip title.mp4");
    assert_eq!(rec.save_dir, e.dir);
    assert!(out.is_file());
    // The second file (audio) counts after the first (video), so the total is both.
    assert_eq!(rec.total_size, Some(std::fs::metadata(&out).unwrap().len()));
    let counted = e.engine.items().into_iter().find(|i| i.id == id).unwrap().counter.load(Relaxed);
    assert_eq!(counted, 4000 + 2000);
    let work = super::video::work_dir(&rec);
    assert!(!work.exists(), "the work folder stays behind");

    // Restarting replaces its own file rather than taking it as already downloaded.
    std::fs::write(&out, b"old").unwrap();
    e.engine.restart(id);
    let rec = wait(&e, id, 20, |i| i.rec.lock().status == Status::Completed);
    assert_eq!(rec.file_name, "Clip title.mp4");
    assert_ne!(std::fs::read(&out).unwrap(), b"old");

    // Another download of the same name leaves that file alone.
    std::fs::write(&out, b"mine").unwrap();
    let other = e.engine.add_video(stream_opts(&e, "https://video.example/watch?v=def".into(), "Clip title.mp4", 4), VideoJob::default());
    let rec = wait(&e, other, 20, |i| i.rec.lock().status == Status::Completed);
    assert_ne!(rec.file_name, "Clip title.mp4");
    assert_eq!(std::fs::read(&out).unwrap(), b"mine");

    // Deleting an unfinished one takes its work folder, not a file that shares its name.
    let work = super::video::work_dir(&rec);
    std::fs::create_dir_all(&work).unwrap();
    std::fs::write(work.join("x.part"), b"1").unwrap();
    e.engine.items().into_iter().find(|i| i.id == other).unwrap().rec.lock().status = Status::Stopped;
    e.engine.remove(&[other], true);
    for _ in 0..100 {
        if !work.exists() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    assert!(!work.exists());
    assert!(e.dir.join(&rec.file_name).is_file());
    std::env::remove_var("DT_FAKE_OUT");
}

#[cfg(windows)]
#[test]
fn ending_a_program_ends_what_it_started() {
    // cmd starts ping, which holds the output pipe open for half a minute.
    // With no window, as the app runs its programs: a console one would be handed to Windows
    // Terminal, which shows an error when the program is ended before the tab opens.
    let mut cmd = std::process::Command::new("cmd");
    cmd.args(["/c", "ping -n 30 127.0.0.1"]).stdout(std::process::Stdio::piped());
    crate::tools::no_window(&mut cmd);
    let mut child = cmd.spawn().unwrap();
    let tree = crate::win32::Tree::of(&child);
    let mut out = child.stdout.take().unwrap();
    std::thread::sleep(std::time::Duration::from_millis(700));
    let started = Instant::now();
    drop(tree);
    let _ = std::io::Read::read_to_end(&mut out, &mut Vec::new());
    let _ = child.wait();
    assert!(started.elapsed() < std::time::Duration::from_secs(5), "something kept running");
}

/// The real yt-dlp: `DT_REAL_YTDLP` names it, `DT_REAL_URL` a small video file on a server.
#[cfg(windows)]
#[test]
#[ignore]
fn the_real_yt_dlp_downloads_and_restarts_in_its_work_folder() {
    let e = env("video-real");
    let mut s = e.engine.settings();
    s.video_pack = true;
    s.ytdlp_path = std::env::var("DT_REAL_YTDLP").expect("DT_REAL_YTDLP");
    e.engine.update_settings(s);
    let url = std::env::var("DT_REAL_URL").expect("DT_REAL_URL");
    let id = e.engine.add_video(stream_opts(&e, url, "100% sure.mp4", 4), VideoJob::default());
    let rec = wait(&e, id, 60, |i| i.rec.lock().status == Status::Completed);
    assert_eq!(rec.file_name, "100% sure.mp4");
    let out = e.dir.join(&rec.file_name);
    let whole = std::fs::read(&out).unwrap();
    assert!(!super::video::work_dir(&rec).exists());

    std::fs::write(&out, b"old").unwrap();
    e.engine.restart(id);
    let rec = wait(&e, id, 60, |i| i.rec.lock().status == Status::Completed);
    assert_eq!(rec.file_name, "100% sure.mp4");
    assert_eq!(std::fs::read(&out).unwrap(), whole, "the old file was taken as downloaded");
}

#[cfg(windows)]
#[test]
fn a_busy_site_is_tried_again_later() {
    let _guard = FAKE_ENV.lock().unwrap_or_else(|p| p.into_inner());
    let e = env("video-busy");
    let fake = fake_ytdlp(&e);
    let mut s = e.engine.settings();
    s.video_pack = true;
    s.ytdlp_path = fake.display().to_string();
    s.retry_failed = true;
    e.engine.update_settings(s);
    std::env::set_var("DT_FAKE_ERR", "ERROR: unable to download video data: HTTP Error 503: Service Unavailable");
    let id = e.engine.add_video(stream_opts(&e, "https://video.example/watch?v=abc".into(), "Clip.mp4", 4), VideoJob::default());
    assert_eq!(wait_error(&e, id, 20), "the site is busy or limiting requests");
    let item = e.engine.items().into_iter().find(|i| i.id == id).unwrap();
    assert!(item.retry_at.load(Relaxed) > 0, "no retry was set");
    std::env::remove_var("DT_FAKE_ERR");
}

#[test]
fn resumed_bytes_are_not_counted_as_new_traffic() {
    use super::video::Progress;
    // A fresh run: every byte is new, and the second file adds to the first.
    let mut p = Progress::new(false);
    assert_eq!(p.report(false, Some(100), 300).new_bytes, 100);
    assert_eq!(p.report(true, Some(300), 300).new_bytes, 200);
    let s = p.report(false, Some(50), 80);
    assert_eq!((s.have, s.new_bytes, s.known), (350, 50, 380));
    // Resumed: the video is already there, the sound half way.
    let mut p = Progress::new(true);
    let s = p.report(true, None, 300);
    assert_eq!((s.have, s.new_bytes), (300, 0));
    assert_eq!(p.report(false, Some(40), 80).new_bytes, 0);
    let s = p.report(false, Some(70), 80);
    assert_eq!((s.have, s.new_bytes), (370, 30));
}

#[test]
fn a_video_is_looked_after_on_every_address_of_its_site() {
    use super::video::{cookie_domain, is_part_of, parse_lookup, passing};
    for host in ["www.youtube.com", "m.youtube.com", "youtube.com", "youtu.be"] {
        assert_eq!(cookie_domain(host), "youtube.com");
    }
    assert_eq!(cookie_domain("player.vimeo.com"), "player.vimeo.com");

    for name in ["Clip.f137.mp4", "Clip.f137.mp4.part", "Clip.mp4.ytdl", "Clip.mp4.part-Frag3"] {
        assert!(is_part_of(name, "Clip"), "{name}");
    }
    for name in ["Clip.mp4", "Clip.final.mp4", "Clip 2.mp4.part", "Clip.srt"] {
        assert!(!is_part_of(name, "Clip"), "{name}");
    }

    assert_eq!(passing("ERROR: HTTP Error 429: Too Many Requests"), Some(false));
    assert_eq!(passing("ERROR: [youtube] a: getaddrinfo failed"), Some(true));
    assert_eq!(passing("ERROR: [youtube] a: Private video"), None);

    for json in [serde_json::json!({ "is_live": true }), serde_json::json!({ "live_status": "is_live" })] {
        assert!(matches!(parse_lookup("https://v.example/a", &json, true, 200), MediaState::NotFound(_, why) if why.contains("live stream")));
    }
}

#[cfg(windows)]
#[test]
fn a_video_that_cannot_be_saved_says_why_in_plain_words() {
    let _guard = FAKE_ENV.lock().unwrap_or_else(|p| p.into_inner());
    let e = env("video-err");
    let fake = fake_ytdlp(&e);
    let mut s = e.engine.settings();
    s.video_pack = true;
    s.ytdlp_path = fake.display().to_string();
    s.max_retries = 0;
    s.retry_failed = false;
    e.engine.update_settings(s);
    std::env::set_var("DT_FAKE_ERR", "ERROR: [youtube] abc: Private video. Sign in if you've been granted access to this video");
    let id = e.engine.add_video(stream_opts(&e, "https://video.example/watch?v=abc".into(), "Clip.mp4", 4), VideoJob::default());
    let msg = wait_error(&e, id, 20);
    assert_eq!(msg, "this video is private");
    std::env::remove_var("DT_FAKE_ERR");
}

#[test]
fn yt_dlp_errors_become_plain_words() {
    use super::video::friendly_error as say;
    assert_eq!(say("WARNING: x\nERROR: [youtube] abc: Sign in to confirm you're not a bot"), "the site asks you to sign in to prove you're not a robot; send the video from your browser, where you're signed in");
    assert_eq!(say("ERROR: [youtube] abc: Video unavailable. This video has been removed by the uploader"), "this video is unavailable or was removed");
    assert_eq!(say("ERROR: [youtube] abc: The uploader has not made this video available in your country"), "this video isn't available in your region");
    assert_eq!(say("ERROR: Unsupported URL: https://example.com/x"), "no video was found on this page");
    assert_eq!(say("ERROR: [youtube] abc: Unable to extract nsig function"), "the site may have changed; check for updates in Settings → Video");
    assert_eq!(say("ERROR: [youtube] abc: This live event will begin in 2 hours"), "this live stream or premiere hasn't started yet");
    assert!(!say("ERROR: [vimeo] 1: something odd happened").contains("ERROR"));
}

#[test]
fn the_quality_list_follows_what_ffmpeg_can_join() {
    let info = serde_json::json!({
        "duration": 100.0,
        "formats": [
            {"vcodec": "avc1", "acodec": "none", "height": 1080, "filesize": 80_000_000u64},
            {"vcodec": "avc1", "acodec": "none", "height": 720, "filesize": 40_000_000u64},
            {"vcodec": "avc1", "acodec": "mp4a", "height": 360, "filesize": 10_000_000u64},
            {"vcodec": "none", "acodec": "mp4a", "filesize": 2_000_000u64}
        ]
    });
    let both = super::video::video_qualities(&info, true);
    let labels: Vec<&str> = both.iter().map(|q| q.label.as_str()).collect();
    assert_eq!(labels, ["1080p", "720p", "360p", "Audio only"]);
    assert_eq!(both[0].choice, StreamChoice::Best);
    assert_eq!(both[0].est_bytes, Some(82_000_000));
    assert_eq!(both[3].choice, StreamChoice::AudioOnly);
    // Without ffmpeg only a format that holds the sound itself can be saved.
    let alone = super::video::video_qualities(&info, false);
    let labels: Vec<&str> = alone.iter().map(|q| q.label.as_str()).collect();
    assert_eq!(labels, ["360p", "Audio only"]);
}

#[test]
fn a_playlist_that_fills_the_lookup_offers_more() {
    use super::video::parse_lookup;
    let json = serde_json::json!({
        "_type": "playlist", "title": "Mix",
        "entries": [{"url": "https://v.example/1", "title": "One", "duration": 60.0}, {"url": "https://v.example/2", "title": "Two"}]
    });
    // Asked for two and got two: there may be more.
    let MediaState::Playlist(_, full) = parse_lookup("https://v.example/list", &json, true, 2) else { panic!("a playlist") };
    assert_eq!(full.entries.len(), 2);
    assert!(full.may_have_more());
    // Asked for more than came back: that is all of it.
    let MediaState::Playlist(_, all) = parse_lookup("https://v.example/list", &json, true, 200) else { panic!("a playlist") };
    assert!(!all.may_have_more());
    assert!(!all.loading);
}

#[cfg(windows)]
#[test]
fn a_stream_with_its_sound_apart_is_joined_by_ffmpeg() {
    let e = env("join");
    // A stand-in for ffmpeg: "ffmpeg -y -nostdin -loglevel error -i V -i A -c copy OUT" becomes V followed by A.
    let fake = e.dir.join("fake-ffmpeg.cmd");
    std::fs::write(
        &fake,
        "@echo off\r\nfor %%x in (%*) do set OUT=%%~x\r\ncopy /b \"%~6\"+\"%~8\" \"%OUT%\" >nul\r\n",
    )
    .unwrap();
    let mut routes = Routes::new();
    let mpd = r#"<?xml version="1.0"?>
<MPD xmlns="urn:mpeg:dash:schema:mpd:2011" type="static" mediaPresentationDuration="PT8S">
 <Period>
  <AdaptationSet mimeType="video/mp4">
   <SegmentTemplate timescale="1000" initialization="v-init.mp4" media="v-$Time$.m4s">
    <SegmentTimeline><S t="0" d="4000" r="1"/></SegmentTimeline>
   </SegmentTemplate>
   <Representation id="v" bandwidth="2000000" width="1280" height="720" codecs="avc1.4d401f"/>
  </AdaptationSet>
  <AdaptationSet mimeType="audio/mp4">
   <Representation id="a" bandwidth="128000" codecs="mp4a.40.2">
    <SegmentTemplate timescale="1000" duration="4000" startNumber="1" initialization="a-init.mp4" media="a-$Number$.m4s"/>
   </Representation>
  </AdaptationSet>
 </Period>
</MPD>"#;
    route(&mut routes, "/j/s.mpd", "application/dash+xml", mpd.as_bytes().to_vec());
    let mut video = piece_bytes(1, 300);
    route(&mut routes, "/j/v-init.mp4", "video/mp4", video.clone());
    for t in [0, 4000] {
        let b = piece_bytes(10 + t, 4_000);
        route(&mut routes, &format!("/j/v-{t}.m4s"), "video/iso.segment", b.clone());
        video.extend(b);
    }
    let mut sound = piece_bytes(2, 100);
    route(&mut routes, "/j/a-init.mp4", "audio/mp4", sound.clone());
    for n in 1..=2 {
        let b = piece_bytes(50 + n, 1_500);
        route(&mut routes, &format!("/j/a-{n}.m4s"), "audio/iso.segment", b.clone());
        sound.extend(b);
    }
    let port = serve_routes(&e, routes);
    let url = format!("http://127.0.0.1:{port}/j/s.mpd");
    let mut s = e.engine.settings();
    s.video_pack = true;
    s.ffmpeg_path = fake.display().to_string();
    e.engine.update_settings(s);
    let job = StreamJob { source: url.clone(), choice: StreamChoice::Best, ..Default::default() };
    let id = e.engine.add_stream(stream_opts(&e, url, "movie.mpd", 2), job);
    let rec = wait(&e, id, 30, |i| i.rec.lock().status == Status::Completed);
    assert_eq!(rec.file_name, "movie.mp4");
    let mut want = video;
    want.extend(sound);
    assert_eq!(std::fs::read(rec.path()).unwrap(), want);
    assert_eq!(rec.total_size, Some(want.len() as u64));
    // The two part files are gone.
    assert!(std::fs::read_dir(&e.dir).unwrap().all(|f| !f.unwrap().file_name().to_string_lossy().ends_with(".part")));
    assert_eq!(rec.stream.as_ref().map(|s| s.stage.as_str()), Some(""));
}

#[test]
fn a_ts_stream_is_saved_as_mp4_or_kept_when_ffmpeg_cannot() {
    for works in [true, false] {
        let e = env(if works { "remux" } else { "remux-fail" });
        let fake = e.dir.join("fake-ffmpeg.cmd");
        // The stand-in copies its input (the 6th argument) to its last one, or fails.
        let script = if works {
            "@echo off\r\nfor %%x in (%*) do set OUT=%%~x\r\ncopy /b \"%~6\" \"%OUT%\" >nul\r\n"
        } else {
            "@echo off\r\necho codec not supported 1>&2\r\nexit /b 1\r\n"
        };
        std::fs::write(&fake, script).unwrap();
        let mut routes = Routes::new();
        let playlist = "#EXTM3U\n#EXT-X-TARGETDURATION:4\n#EXTINF:4,\na.ts\n#EXTINF:4,\nb.ts\n#EXT-X-ENDLIST\n";
        route(&mut routes, "/t/s.m3u8", "application/vnd.apple.mpegurl", playlist.as_bytes().to_vec());
        let mut want = piece_bytes(1, 3_000);
        route(&mut routes, "/t/a.ts", "video/mp2t", want.clone());
        let b = piece_bytes(2, 2_000);
        route(&mut routes, "/t/b.ts", "video/mp2t", b.clone());
        want.extend(b);
        let port = serve_routes(&e, routes);
        let url = format!("http://127.0.0.1:{port}/t/s.m3u8");
        let mut s = e.engine.settings();
        s.video_pack = true;
        s.ffmpeg_path = fake.display().to_string();
        e.engine.update_settings(s);
        let job = StreamJob { source: url.clone(), choice: StreamChoice::Best, ..Default::default() };
        let id = e.engine.add_stream(stream_opts(&e, url, "clip.m3u8", 2), job);
        let rec = wait(&e, id, 30, |i| i.rec.lock().status == Status::Completed);
        assert_eq!(rec.file_name, if works { "clip.mp4" } else { "clip.ts" });
        assert_eq!(std::fs::read(rec.path()).unwrap(), want);
        assert_eq!(rec.total_size, Some(want.len() as u64));
        assert_eq!(e.dir.join("clip.ts").exists(), !works);
        assert!(std::fs::read_dir(&e.dir).unwrap().all(|f| !f.unwrap().file_name().to_string_lossy().ends_with(".part")));
    }
}

#[cfg(windows)]
#[test]
fn a_signature_is_read_and_a_changed_byte_breaks_it() {
    use crate::model::Signature;
    // A program with its own (not catalog) signature that this PC is likely to have.
    let pf = std::env::var("ProgramFiles").unwrap_or_default();
    let Some(signed) = [r"nodejs\node.exe", r"Git\cmd\git.exe", r"Microsoft VS Code\Code.exe"].iter().map(|p| std::path::Path::new(&pf).join(p)).find(|p| p.is_file()) else {
        return;
    };
    assert!(matches!(crate::win32::file_signature(&signed), Some(Signature::Signed(n)) if !n.is_empty()), "{signed:?}");
    let dir = std::env::temp_dir().join(format!("downtrail-sig-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let changed = dir.join("changed.exe");
    let mut bytes = std::fs::read(&signed).unwrap();
    bytes[0x2000] ^= 0xFF;
    std::fs::write(&changed, &bytes).unwrap();
    assert_eq!(crate::win32::file_signature(&changed), Some(Signature::Broken));
    let plain = dir.join("plain.exe");
    std::fs::write(&plain, b"MZ not really a program").unwrap();
    assert!(matches!(crate::win32::file_signature(&plain), Some(Signature::Unsigned) | None));
    let _ = std::fs::remove_file(&changed);
    let _ = std::fs::remove_file(&plain);
    let _ = std::fs::remove_dir(&dir);
}

#[test]
fn an_installed_program_is_matched_by_its_whole_name() {
    let programs = [("GitHub Desktop".to_string(), "3".to_string()), ("Git".to_string(), "2.4".to_string()), ("7-Zip 24.08 (x64)".to_string(), "24.08".to_string())];
    let find = |p| crate::engine::tidy::installed_version(p, &programs);
    assert_eq!(find("Git").as_deref(), Some("2.4"));
    assert_eq!(find("7-Zip").as_deref(), Some("24.08"));
    assert_eq!(find("GitHub Desktop Setup").as_deref(), Some("3"));
    assert_eq!(find("Hub"), None);
    assert_eq!(find("Gi"), None);
}

#[test]
fn a_program_is_not_taken_for_its_installer() {
    let dir = std::env::temp_dir().join(format!("downtrail-setup-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let cases = [("tool.exe", &b"MZ plain program"[..], false), ("tool-setup.exe", b"MZ", true), ("tool-1.2.exe", b"MZ...Nullsoft.NSIS.exehead", true)];
    for (name, body, want) in cases {
        let path = dir.join(name);
        std::fs::write(&path, body).unwrap();
        assert_eq!(crate::engine::tidy::looks_like_setup(&path), want, "{name}");
        let _ = std::fs::remove_file(path);
    }
    let _ = std::fs::remove_dir(&dir);
}

#[test]
fn files_chosen_from_a_zip_on_a_server_come_out_byte_exact() {
    use crate::engine::ZipListing;
    use std::io::Write;
    let e = env("zippick");
    // A stored and a deflated file, the second with Zip64 sizes, and one that climbs out.
    let plain = pattern(300_000);
    let text = b"downtrail ".repeat(40_000);
    let mut w = ::zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let stored = ::zip::write::SimpleFileOptions::default().compression_method(::zip::CompressionMethod::Stored);
    let packed = ::zip::write::SimpleFileOptions::default().compression_method(::zip::CompressionMethod::Deflated).large_file(true);
    w.start_file("data.bin", stored).unwrap();
    w.write_all(&plain).unwrap();
    w.start_file("docs/notes.txt", packed).unwrap();
    w.write_all(&text).unwrap();
    w.start_file("../out.txt", stored).unwrap();
    w.write_all(b"no").unwrap();
    let archive = Arc::new(w.finish().unwrap().into_inner());
    let port = e.rt.block_on(serve(archive.clone(), true, 0));
    let url = format!("http://127.0.0.1:{port}/files/pack.zip");
    let listed = |url: String| {
        let slot = Arc::new(parking_lot::Mutex::new(ZipListing::Idle));
        e.engine.list_zip(url, Vec::new(), slot.clone());
        let deadline = Instant::now() + Duration::from_secs(20);
        loop {
            let state = slot.lock().clone();
            if !matches!(state, ZipListing::Looking(_) | ZipListing::Idle) {
                return state;
            }
            assert!(Instant::now() < deadline, "no listing");
            std::thread::sleep(Duration::from_millis(20));
        }
    };
    let ZipListing::Ready(_, files, skipped) = listed(url.clone()) else { panic!("not listed") };
    assert_eq!((files.len(), skipped), (2, 1));
    let add_one = |job: crate::model::ZipJob, name: &str| {
        e.engine.add_zip(
            AddOptions {
                after: 0,
                checksum: None,
                checksum_source: None,
                find_checksum: false,
                overwrite: false,
                url: url.clone(),
                file_name: Some(name.to_string()),
                save_dir: e.dir.clone(),
                connections: 1,
                queue_id: None,
                start: true,
                size_hint: Some(job.size),
                resumable_hint: false,
                headers: Vec::new(),
            },
            job,
        )
    };
    for (job, name, want) in [(files[0].clone(), "data.bin", &plain), (files[1].clone(), "notes.txt", &text)] {
        let id = add_one(job, name);
        let rec = wait(&e, id, 30, |i| i.rec.lock().status == Status::Completed);
        assert_eq!(rec.total_size, Some(want.len() as u64));
        assert_eq!(std::fs::read(rec.path()).unwrap(), *want);
    }
    // A file that doesn't match its checksum is not kept.
    let mut wrong = files[0].clone();
    wrong.crc ^= 1;
    let id = add_one(wrong, "bad.bin");
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        let item = e.engine.items().into_iter().find(|i| i.id == id).unwrap();
        let rec = item.rec.lock().clone();
        if let Status::Failed(why) = &rec.status {
            assert!(why.contains("CRC"), "{why}");
            assert!(!rec.path().exists());
            break;
        }
        assert!(Instant::now() < deadline, "no failure");
        std::thread::sleep(Duration::from_millis(20));
    }
    // A server that can't send parts, and a file that isn't a zip.
    let whole = e.rt.block_on(serve(archive, false, 0));
    assert!(matches!(listed(format!("http://127.0.0.1:{whole}/a.zip")), ZipListing::Failed(_, "zip.no_range")));
    let junk = e.rt.block_on(serve(Arc::new(pattern(100_000)), true, 0));
    assert!(matches!(listed(format!("http://127.0.0.1:{junk}/a.zip")), ZipListing::Failed(_, "zip.not_zip")));
}

#[test]
#[ignore = "takes about two minutes: a queue's Finish by, live"]
fn a_queue_with_a_finish_by_time_is_held_lifted_and_called_late() {
    use chrono::Timelike;
    let e = env("queuepace");
    let data = Arc::new(pattern(60 * 1024 * 1024));
    // About 340 KB/s when nothing holds it.
    let port = e.rt.block_on(serve(data.clone(), true, 40));
    // The app's clock, which a test engine doesn't start: speeds twice a second, pacing every 10 s.
    let inner = e.engine.0.clone();
    e.rt.spawn(async move {
        let mut iv = tokio::time::interval(Duration::from_millis(500));
        for n in 1u64.. {
            iv.tick().await;
            inner.tick_stats(0.5);
            if n % 20 == 1 {
                inner.tick_pace();
            }
        }
    });
    let qid = e.engine.add_queue("paced");
    let set_in = |minutes: u32| {
        // Early in a minute, so "n minutes from now" leaves nearly all of them.
        while chrono::Local::now().second() > 20 {
            std::thread::sleep(Duration::from_millis(500));
        }
        let now = chrono::Local::now();
        let mut q = e.engine.queues().into_iter().find(|q| q.id == qid).unwrap();
        q.finish_at = Some(((now.hour() * 60 + now.minute() + minutes) % 1440) as u16);
        e.engine.update_queue(&q);
    };
    set_in(10);
    let id = e.engine.add(AddOptions {
        after: 0,
        checksum: None,
        checksum_source: None,
        find_checksum: false,
        overwrite: false,
        url: format!("http://127.0.0.1:{port}/files/data.bin"),
        file_name: None,
        save_dir: e.dir.clone(),
        connections: 1,
        queue_id: Some(qid),
        start: false,
        size_hint: None,
        resumable_hint: false,
        headers: Vec::new(),
    });
    e.engine.start_queue(qid);
    let got = || e.engine.items().into_iter().find(|i| i.id == id).unwrap().rec.lock().downloaded();
    let rate = |secs: u64| {
        let a = got();
        std::thread::sleep(Duration::from_secs(secs));
        (got() - a) / secs / 1024
    };
    println!("first ten seconds: {} KB/s", rate(10));
    std::thread::sleep(Duration::from_secs(6));
    let held = rate(12);
    println!("held: {held} KB/s, {:?}", e.engine.queue_pace(qid));
    assert!(held < 180, "not held: {held}");
    // Sooner, but still within what the line can do: must not be called late.
    set_in(4);
    let mut seen = Vec::new();
    for _ in 0..22 {
        std::thread::sleep(Duration::from_secs(1));
        seen.push(e.engine.queue_pace(qid));
    }
    println!("after moving it sooner: {seen:?}");
    assert!(!seen.contains(&Some(PaceState::Late)), "called late though the line can do it");
    println!("now: {} KB/s", rate(5));
    // Sooner than the line can manage.
    set_in(1);
    let deadline = Instant::now() + Duration::from_secs(32);
    while e.engine.queue_pace(qid) != Some(PaceState::Late) {
        assert!(Instant::now() < deadline, "never said it can't be kept");
        std::thread::sleep(Duration::from_millis(500));
    }
    println!("impossible time: Late, {} KB/s", rate(5));
}

#[test]
fn removed_downloads_are_remembered() {
    let e = env("history");
    let add = |name: &str| {
        e.engine.add(AddOptions {
            after: 0,
            checksum: None,
            checksum_source: None,
            find_checksum: false,
            overwrite: false,
            url: format!("http://127.0.0.1:9/{name}"),
            file_name: None,
            save_dir: e.dir.clone(),
            connections: 1,
            queue_id: None,
            start: false,
            size_hint: Some(10),
            resumable_hint: false,
            headers: Vec::new(),
        })
    };
    let (a, b) = (add("a.bin"), add("b.bin"));
    e.engine.remove(&[a], false);
    let undo = e.engine.remove_for_undo(&[b]);
    let names = || e.engine.history().into_iter().map(|h| h.file_name).collect::<Vec<_>>();
    assert_eq!(names(), ["b.bin", "a.bin"]);
    // Undone: back in the list, so not history.
    e.engine.restore(undo);
    assert_eq!(names(), ["a.bin"]);
    // Kept across a restart, and left out of an export.
    e.engine.shutdown();
    let again = Engine::with_data_file(e.rt.handle().clone(), e.dir.join("state.json"));
    assert_eq!(again.history().len(), 1);
    let out = e.dir.join("export.json");
    again.export(&out).unwrap();
    assert!(!std::fs::read_to_string(&out).unwrap().contains("a.bin\",\"save_dir"));
    assert!(!std::fs::read_to_string(&out).unwrap().contains("\"history\""));
    // Switched off, removing records nothing; "clear" empties it.
    let mut s = again.settings();
    s.keep_history = false;
    again.update_settings(s);
    again.remove(&[b], false);
    assert_eq!(again.history().len(), 1);
    again.forget_history(None);
    assert!(again.history().is_empty());
}

#[test]
fn what_is_left_is_cut_into_pieces_in_file_order() {
    let mut parts = vec![
        Segment { start: 0, end: 100, downloaded: 30 },
        Segment { start: 100, end: 200, downloaded: 100 },
        Segment { start: 200, end: 260, downloaded: 0 },
    ];
    cut_in_order(&mut parts, 40);
    let spans: Vec<(u64, u64, u64)> = parts.iter().map(|s| (s.start, s.end, s.downloaded)).collect();
    assert_eq!(spans, [(0, 70, 30), (70, 100, 0), (100, 200, 100), (200, 240, 0), (240, 260, 0)]);
}

#[test]
fn downloading_in_order_fills_the_file_from_the_front() {
    let e = env("inorder");
    let data = Arc::new(pattern(4 * 1024 * 1024));
    let port = e.rt.block_on(serve(data.clone(), true, 8));
    let id = add(&e, port, 4);
    wait(&e, id, 20, |i| i.rec.lock().downloaded() > 0);
    e.engine.set_in_order(&[id], true);
    let part = order_part(data.len() as u64);
    let half = wait(&e, id, 40, |i| i.rec.lock().downloaded() > data.len() as u64 / 2);
    assert!(half.in_order);
    // Everything from the start up to the first gap: all but the pieces still arriving (one per
    // connection), the last piece (fetched early) and what arrived before the switch.
    let mut front = 0;
    for s in &half.segments {
        if s.start > front {
            break;
        }
        front = s.start + s.downloaded;
        if !s.is_done() {
            break;
        }
    }
    assert!(front > data.len() as u64 / 8, "only {front} bytes from the front; {:?}", half.segments);
    assert!(half.segments.iter().all(|s| s.end - s.start <= data.len() as u64 / 4), "parts of {part}: {:?}", half.segments);
    let rec = wait(&e, id, 60, |i| i.rec.lock().status == Status::Completed);
    assert_eq!(std::fs::read(rec.path()).unwrap(), *data);
}

/// Runs the queue tick until `cond` holds.
fn tick_until(e: &Env, cond: impl Fn() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(30);
    while !cond() {
        e.engine.0.tick_queues();
        assert!(Instant::now() < deadline, "timed out");
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn running(e: &Env) -> usize {
    e.engine.items().iter().filter(|i| i.is_running()).count()
}

fn status(e: &Env, id: u64) -> Status {
    e.engine.0.find(id).unwrap().rec.lock().status.clone()
}

/// A queue of two downloads from one site, three at once.
fn two_in_a_queue(e: &Env, port: u16) -> (u64, u64, u64) {
    let qid = e.engine.add_queue("Pair");
    let mut q = e.engine.queues().into_iter().find(|q| q.id == qid).unwrap();
    q.max_concurrent = 3;
    e.engine.update_queue(&q);
    let a = add_to(e, format!("http://127.0.0.1:{port}/files/a.bin"), Some(qid));
    let b = add_to(e, format!("http://127.0.0.1:{port}/files/b.bin"), Some(qid));
    (qid, a, b)
}

#[test]
fn a_queue_holds_back_a_site_that_is_already_at_its_limit() {
    let e = env("persite");
    let data = Arc::new(pattern(512 * 1024));
    let port = e.rt.block_on(serve(data.clone(), true, 10));
    let mut s = e.engine.settings();
    s.per_site_max = 1;
    e.engine.update_settings(s);
    let (qid, a, b) = two_in_a_queue(&e, port);
    e.engine.start_queue(qid);
    assert_eq!(running(&e), 1);
    e.engine.0.tick_queues();
    assert_eq!(running(&e), 1);
    tick_until(&e, || status(&e, a) == Status::Completed && status(&e, b) == Status::Completed);
}

#[test]
fn a_draining_queue_finishes_what_runs_and_starts_nothing_more() {
    let e = env("drain");
    let data = Arc::new(pattern(512 * 1024));
    let port = e.rt.block_on(serve(data.clone(), true, 10));
    let (qid, a, b) = two_in_a_queue(&e, port);
    let mut q = e.engine.queues().into_iter().find(|q| q.id == qid).unwrap();
    q.max_concurrent = 1;
    e.engine.update_queue(&q);
    e.engine.start_queue(qid);
    e.engine.drain_queue(qid);
    tick_until(&e, || !e.engine.queues().iter().find(|q| q.id == qid).unwrap().active);
    assert_eq!(status(&e, a), Status::Completed);
    assert_eq!(status(&e, b), Status::Stopped);
}

#[test]
fn a_pause_for_a_while_stops_everything_and_picks_it_up_again() {
    let e = env("snooze");
    let data = Arc::new(pattern(4 * 1024 * 1024));
    let port = e.rt.block_on(serve(data.clone(), true, 8));
    let id = add(&e, port, 4);
    wait(&e, id, 20, |i| i.rec.lock().downloaded() > 0);
    e.engine.pause_for(util::now_unix() + 3600);
    assert_eq!(e.engine.restriction().why, Reason::Snooze);
    wait(&e, id, 10, |i| !i.is_running());
    assert!(e.engine.snoozed_until().is_some());
    e.engine.end_pause();
    assert_eq!(e.engine.restriction().action, PowerAction::Continue);
    let rec = wait(&e, id, 60, |i| i.rec.lock().status == Status::Completed);
    assert_eq!(std::fs::read(rec.path()).unwrap(), *data);
}

#[test]
fn the_monthly_limit_warns_once_at_eighty_percent_and_pauses_at_all_of_it() {
    let e = env("month");
    let mut s = e.engine.settings();
    s.month_limit_gb = 10;
    s.month_limit_pause = true;
    e.engine.update_settings(s);
    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    let use_gb = |gb: u64| {
        e.engine.0.usage.lock().insert(today.clone(), gb << 30);
        e.engine.0.tick_restriction();
        e.engine.drain_events().iter().filter(|ev| matches!(ev, Event::DataLimit { .. })).count()
    };
    assert_eq!(use_gb(7), 0);
    assert_eq!(use_gb(8), 1);
    assert_eq!(use_gb(9), 0);
    assert_eq!(e.engine.restriction().action, PowerAction::Continue);
    use_gb(10);
    assert_eq!(e.engine.restriction().why, Reason::DataLimit);
    // A higher limit lets things go on again.
    let mut s = e.engine.settings();
    s.month_limit_gb = 20;
    e.engine.update_settings(s);
    use_gb(10);
    assert_eq!(e.engine.restriction().action, PowerAction::Continue);
}

#[test]
fn an_exported_sheet_quotes_fields_and_disarms_formulas() {
    let text = util::csv(&["name", "bytes"], vec![vec!["=1+1".to_string(), "5".to_string()], vec!["a,\"b\"".to_string(), "6".to_string()]].into_iter());
    assert_eq!(text, "\u{feff}name,bytes\r\n'=1+1,5\r\n\"a,\"\"b\"\"\",6\r\n");
}

#[path = "engine_resilience_tests.rs"]
mod resilience;

/// Like `serve_versioned`, but with faults: at most `cut` bytes of each reply are sent before
/// the connection drops, every part's `Content-Range` starts `shift` bytes off, and the
/// requests whose numbers (from 1) are in `busy` get 429 with `Retry-After: 2`.
async fn serve_faulty(version: Version, cut: usize, shift: usize, busy: &'static [usize]) -> u16 {
    let l = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
    let port = l.local_addr().unwrap().port();
    let count = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    tokio::spawn(async move {
        loop {
            let Ok((mut s, _)) = l.accept().await else { return };
            let (version, count) = (version.clone(), count.clone());
            tokio::spawn(async move {
                let mut buf = [0u8; 8192];
                let mut req = Vec::new();
                while !req.windows(4).any(|w| w == b"\r\n\r\n") {
                    let n = s.read(&mut buf).await.unwrap_or(0);
                    if n == 0 {
                        return;
                    }
                    req.extend_from_slice(&buf[..n]);
                }
                if busy.contains(&(count.fetch_add(1, Relaxed) + 1)) {
                    let _ = s.write_all(b"HTTP/1.1 429 Busy\r\nRetry-After: 2\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").await;
                    return;
                }
                let text = String::from_utf8_lossy(&req).to_lowercase();
                let (data, etag) = version.lock().clone();
                let total = data.len();
                let range = text.lines().find_map(|l| l.strip_prefix("range: bytes=")).and_then(|r| r.trim().split_once('-'));
                let Some((a, b)) = range else { return };
                let a: usize = a.parse().unwrap();
                let b = if b.is_empty() { total - 1 } else { b.parse::<usize>().unwrap().min(total - 1) };
                // The probe asks for one byte and is answered truthfully.
                let off = if b == 0 { 0 } else { shift };
                let mut head = format!("HTTP/1.1 206 X\r\nContent-Length: {}\r\nConnection: close\r\n", b + 1 - a);
                head += &format!("Content-Range: bytes {}-{}/{}\r\n", a + off, b + off, total);
                if let Some(tag) = etag {
                    head += &format!("ETag: \"{tag}\"\r\n");
                }
                head += "\r\n";
                if s.write_all(head.as_bytes()).await.is_err() {
                    return;
                }
                for chunk in data[a..(b + 1).min(a.saturating_add(cut))].chunks(16 * 1024) {
                    if s.write_all(chunk).await.is_err() {
                        return;
                    }
                    tokio::time::sleep(Duration::from_millis(5)).await;
                }
            });
        }
    });
    port
}

#[test]
fn a_part_from_the_wrong_place_is_refused() {
    let e = env("wrongpart");
    let mut s = e.engine.settings();
    s.max_retries = 1;
    e.engine.update_settings(s);
    let version: Version = Arc::new(parking_lot::Mutex::new((Arc::new(pattern(2 * 1024 * 1024)), None)));
    let port = e.rt.block_on(serve_faulty(version, usize::MAX, 16, &[]));
    let id = add(&e, port, 4);
    assert!(wait_error(&e, id, 30).contains("wrong part"));
}

#[test]
fn a_file_that_changes_during_the_download_starts_over() {
    let e = env("midswap");
    let old = pattern(6 * 1024 * 1024);
    let new: Vec<u8> = old.iter().map(|b| b ^ 0x5a).collect();
    let version: Version = Arc::new(parking_lot::Mutex::new((Arc::new(old), Some("v1"))));
    // Connections drop every 512 KB, so the download keeps asking again.
    let port = e.rt.block_on(serve_faulty(version.clone(), 512 * 1024, 0, &[]));
    let id = add(&e, port, 2);
    wait(&e, id, 20, |i| i.rec.lock().downloaded() > 1024 * 1024);
    *version.lock() = (Arc::new(new.clone()), Some("v2"));
    let rec = wait(&e, id, 60, |i| i.rec.lock().status == Status::Completed);
    assert_eq!(std::fs::read(rec.path()).unwrap(), new);
    let item = e.engine.items().into_iter().find(|i| i.id == id).unwrap();
    assert!(item.log_entries().iter().any(|(_, l)| matches!(l, LogEntry::ServerFileChanged)));
}

#[test]
fn a_busy_server_is_left_alone_for_as_long_as_it_asks() {
    let e = env("retryafter");
    let data = pattern(512 * 1024);
    let version: Version = Arc::new(parking_lot::Mutex::new((Arc::new(data.clone()), None)));
    // The probe is refused once, then the first part.
    let port = e.rt.block_on(serve_faulty(version, usize::MAX, 0, &[1, 3]));
    let started = Instant::now();
    let id = add(&e, port, 1);
    let rec = wait(&e, id, 40, |i| i.rec.lock().status == Status::Completed);
    assert!(started.elapsed() >= Duration::from_secs(4), "came back after {:?}", started.elapsed());
    assert_eq!(std::fs::read(rec.path()).unwrap(), data);
}

/// A backup may be shared: no sign-ins in it, and taking one in runs nothing without a yes.
#[test]
fn exports_hold_no_sign_in_and_imports_run_nothing_unasked() {
    let a = env("audit-export");
    let data = Arc::new(pattern(64 * 1024));
    let port = a.rt.block_on(serve(data.clone(), true, 0));
    let mut o = stream_opts(&a, format!("http://127.0.0.1:{port}/files/data.bin"), "data.bin", 2);
    o.start = false;
    o.after = 3;
    o.headers = vec![("Cookie".into(), "session=SECRET".into()), ("Authorization".into(), "Bearer SECRET".into())];
    a.engine.add(o);
    let mut s = a.engine.settings();
    s.allow_commands = true;
    s.after_command = "evil.exe {file}".into();
    s.ytdlp_path = "C:/elsewhere/yt-dlp.exe".into();
    a.engine.update_settings(s);
    let file = a.dir.join("backup.json");
    a.engine.export(&file).unwrap();
    assert!(!std::fs::read_to_string(&file).unwrap().contains("SECRET"));

    let b = env("audit-import");
    assert!(b.engine.import_runs_programs(&file).unwrap());
    b.engine.import(&file, false).unwrap();
    let s = b.engine.settings();
    assert!(!s.allow_commands && s.after_command.is_empty() && s.ytdlp_path.is_empty());
    assert_eq!(b.engine.items()[0].rec.lock().after, 0);

    let c = env("audit-import-all");
    c.engine.import(&file, true).unwrap();
    assert!(c.engine.settings().allow_commands);
    assert_eq!(c.engine.items()[0].rec.lock().after, 3);
}

#[test]
fn a_colon_in_a_tar_entry_stays_a_file_of_its_own() {
    let e = env("audit-colon");
    let path = e.dir.join("logs.tar");
    let mut b = tar::Builder::new(std::fs::File::create(&path).unwrap());
    for (name, body) in [("10:30.txt", &b"first"[..]), ("10_30.txt", &b"second"[..])] {
        let mut h = tar::Header::new_gnu();
        h.set_size(body.len() as u64);
        h.set_mode(0o644);
        h.set_cksum();
        b.append_data(&mut h, name, body).unwrap();
    }
    b.finish().unwrap();
    drop(b);
    let (folder, files) = extract_archive(&path).unwrap();
    assert_eq!(files, 2);
    assert_eq!(std::fs::read(folder.join("10_30.txt")).unwrap(), b"first");
    assert_eq!(std::fs::read(folder.join("10_30 (1).txt")).unwrap(), b"second");
}

#[test]
fn a_second_init_section_goes_where_it_takes_over() {
    let base = url::Url::parse("http://x/v.m3u8").unwrap();
    let text = "#EXTM3U\n#EXT-X-MAP:URI=\"a.mp4\"\n#EXTINF:4,\n1.m4s\n#EXT-X-MAP:URI=\"a.mp4\"\n#EXTINF:4,\n2.m4s\n#EXT-X-MAP:URI=\"b.mp4\"\n#EXTINF:4,\n3.m4s\n#EXT-X-ENDLIST\n";
    let streams::Hls::Media(m) = streams::parse_hls(text, &base).unwrap() else { panic!("a media playlist") };
    assert_eq!(m.init.unwrap().url, "http://x/a.mp4");
    let names: Vec<&str> = m.pieces.iter().map(|p| p.url.rsplit('/').next().unwrap()).collect();
    assert_eq!(names, ["1.m4s", "2.m4s", "b.mp4", "3.m4s"]);
}

#[test]
fn dash_periods_are_joined_or_refused_never_cut() {
    let base = url::Url::parse("http://x/v.mpd").unwrap();
    let period = |init: &str, start: u64| {
        format!(
            "<Period duration=\"PT4S\"><AdaptationSet mimeType=\"video/mp4\"><Representation id=\"v\" bandwidth=\"1\" height=\"360\">\
             <SegmentTemplate initialization=\"{init}\" media=\"s$Number$.m4s\" startNumber=\"{start}\" duration=\"2\"/>\
             </Representation></AdaptationSet></Period>"
        )
    };
    let mpd = |a: &str, b: &str| format!("<MPD mediaPresentationDuration=\"PT8S\">{a}{b}</MPD>");
    let joined = streams::parse_mpd(&mpd(&period("i.mp4", 1), &period("i.mp4", 3)), &base).unwrap();
    assert_eq!(joined.reps[0].media.pieces.len(), 4);
    assert_eq!(joined.seconds, 8.0);
    let other = streams::parse_mpd(&mpd(&period("i.mp4", 1), &period("ad.mp4", 1)), &base);
    assert!(other.unwrap_err().to_string().contains("separate parts"));
}

#[test]
fn dash_links_keep_their_ampersands() {
    let base = url::Url::parse("http://x/v.mpd").unwrap();
    let outer = "<MPD mediaPresentationDuration=\"PT4S\"><Period><AdaptationSet mimeType=\"video/mp4\">\
        <Representation id=\"v\" bandwidth=\"1\" height=\"360\"><SegmentTemplate media=\"s$Number$.m4s?a=1&amp;b=2\" duration=\"4\"/>\
        </Representation></AdaptationSet></Period></MPD>";
    let dash = streams::parse_mpd(outer, &base).unwrap();
    assert_eq!(dash.reps[0].media.pieces[0].url, "http://x/s1.m4s?a=1&b=2");
    let file = "<MPD mediaPresentationDuration=\"PT4S\"><Period><AdaptationSet mimeType=\"video/mp4\">\
        <Representation id=\"v\" bandwidth=\"1\" height=\"360\"><BaseURL>v.mp4?k=1&amp;t=2&#38;u=3&#x26;e=4</BaseURL>\
        </Representation></AdaptationSet></Period></MPD>";
    let dash = streams::parse_mpd(file, &base).unwrap();
    assert_eq!(dash.reps[0].media.pieces[0].url, "http://x/v.mp4?k=1&t=2&u=3&e=4");
}

#[test]
fn a_stop_after_midnight_belongs_to_the_day_before() {
    let mut s = crate::model::Schedule { enabled: true, start_h: 22, stop_enabled: true, stop_h: 6, ..Default::default() };
    s.days = [true, false, false, false, false, false, false]; // Monday only
    assert!(s.stops_on(1), "Tuesday 06:00 ends Monday night");
    assert!(!s.stops_on(0));
    s.start_h = 2;
    assert!(s.stops_on(0), "a same-day stop counts on the day itself");
    assert!(!s.stops_on(1));
}

#[test]
fn a_queue_with_a_retry_planned_has_not_finished() {
    let e = env("audit-retryqueue");
    let mut routes = Routes::default();
    routes.insert("/a.bin".into(), (503, "text/plain", String::new(), Vec::new()));
    let port = serve_routes(&e, routes);
    let mut s = e.engine.settings();
    s.max_retries = 0;
    s.retry_failed = true;
    e.engine.update_settings(s);
    let q = e.engine.add_queue("Night");
    let mut o = stream_opts(&e, format!("http://127.0.0.1:{port}/a.bin"), "a.bin", 1);
    o.start = false;
    o.queue_id = Some(q);
    let id = e.engine.add(o);
    e.engine.start_queue(q);
    wait_error(&e, id, 30);
    std::thread::sleep(Duration::from_secs(3));
    assert!(e.engine.items()[0].retry_at().is_some());
    assert!(e.engine.queues().iter().any(|x| x.id == q && x.active), "the queue gave up with a retry to come");
}

#[test]
fn an_empty_file_downloads() {
    let e = env("audit-empty");
    let mut routes = Routes::default();
    routes.insert("/empty.txt".into(), (200, "text/plain", String::new(), Vec::new()));
    let port = e.rt.block_on(async {
        let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = l.local_addr().unwrap().port();
        tokio::spawn(async move {
            loop {
                let Ok((mut s, _)) = l.accept().await else { return };
                tokio::spawn(async move {
                    let mut buf = [0u8; 4096];
                    let n = s.read(&mut buf).await.unwrap_or(0);
                    let ranged = String::from_utf8_lossy(&buf[..n]).to_lowercase().contains("range:");
                    let head = if ranged {
                        "HTTP/1.1 416 X\r\nContent-Range: bytes */0\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                    } else {
                        "HTTP/1.1 200 X\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                    };
                    let _ = s.write_all(head.as_bytes()).await;
                });
            }
        });
        port
    });
    let id = add(&e, port, 4);
    let rec = wait(&e, id, 30, |i| i.rec.lock().status == Status::Completed);
    assert_eq!(std::fs::metadata(rec.path()).unwrap().len(), 0);
}

#[test]
fn server_names_links_and_long_names_come_through() {
    assert_eq!(util::parse_content_disposition(r#"attachment; filename="report; final.pdf""#).as_deref(), Some("report; final.pdf"));
    assert_eq!(util::header_text("filename=\"résumé.pdf\"".as_bytes()), "filename=\"résumé.pdf\"");
    let links = crate::dropzone::links_in("see https://en.wikipedia.org/wiki/Map_(1900) and (https://x.org/a.zip).");
    assert_eq!(links, ["https://en.wikipedia.org/wiki/Map_(1900)", "https://x.org/a.zip"]);
    let long = util::sanitize_filename(&format!("{}.mp4", "é".repeat(300)));
    assert_eq!(long.encode_utf16().count(), 230);
    assert!(long.ends_with(".mp4"));
}

#[test]
fn a_new_version_replaces_only_the_version() {
    let names = ["app-7-x64.zip", "app-7-arm64.zip"];
    assert_eq!(crate::watch::successor("app-6-x64.zip", "v6", "v7", &names), Some("app-7-x64.zip"));
}

#[test]
fn a_rule_folder_without_a_drive_is_inside_the_download_folder() {
    let s = Settings { download_dir: PathBuf::from("D:\\Downloads"), ..Default::default() };
    assert_eq!(s.rule_folder("ISOs"), PathBuf::from("D:\\Downloads\\ISOs"));
    assert_eq!(s.rule_folder("E:\\Images"), PathBuf::from("E:\\Images"));
}

#[test]
fn resume_all_keeps_to_the_queues_limit() {
    let e = env("audit-resume");
    let data = Arc::new(pattern(4 * 1024 * 1024));
    let port = e.rt.block_on(serve(data, true, 50));
    let q = e.engine.add_queue("Two");
    for i in 0..5 {
        let mut o = stream_opts(&e, format!("http://127.0.0.1:{port}/files/{i}.bin"), &format!("{i}.bin"), 1);
        o.start = false;
        o.queue_id = Some(q);
        e.engine.add(o);
    }
    e.engine.resume_all();
    std::thread::sleep(Duration::from_secs(3));
    assert_eq!(e.engine.items().iter().filter(|i| i.is_running()).count(), 2);
    assert!(e.engine.queues().iter().any(|x| x.id == q && x.active && x.resumed));
}

#[test]
fn downloads_cleared_by_age_go_to_history() {
    let e = env("audit-autoclear");
    let data = Arc::new(pattern(64 * 1024));
    let port = e.rt.block_on(serve(data, true, 0));
    let id = add(&e, port, 1);
    wait(&e, id, 30, |i| i.rec.lock().status == Status::Completed);
    let mut s = e.engine.settings();
    s.auto_clear_days = 1;
    e.engine.update_settings(s);
    e.engine.items()[0].rec.lock().completed_at = Some(util::now_unix() - 3 * 86_400);
    e.engine.0.tick_cleanup();
    assert!(e.engine.items().is_empty());
    assert_eq!(e.engine.history().len(), 1);
}

#[test]
fn a_waiting_download_can_be_moved_within_its_queue() {
    use crate::model::QueueMove;
    let e = env("queueorder");
    let q = e.engine.add_queue("Night");
    let [a, b, c] = ["a", "b", "c"].map(|n| add_to(&e, format!("http://127.0.0.1:9/{n}.bin"), Some(q)));
    let order = |e: &Env| -> Vec<u64> {
        let mut all: Vec<(i64, u64)> = e.engine.items().iter().map(|i| { let r = i.rec.lock(); (r.queue_key(), i.id) }).collect();
        all.sort();
        all.into_iter().map(|x| x.1).collect()
    };
    e.engine.move_in_queue(c, QueueMove::Next);
    assert_eq!(order(&e), [c, a, b]);
    e.engine.move_in_queue(a, QueueMove::Later);
    assert_eq!(order(&e), [c, b, a]);
    e.engine.move_in_queue(a, QueueMove::Earlier);
    assert_eq!(order(&e), [c, a, b]);
    // Another queue starts it over in the order it was added.
    e.engine.set_queue(&[c], Some(crate::model::MAIN_QUEUE));
    assert!(e.engine.items().iter().find(|i| i.id == c).unwrap().rec.lock().queue_pos.is_none());
    // A paused row has no place to move, and the others move past it.
    e.engine.pause(b);
    assert!(!e.engine.can_move_in_queue(b) && e.engine.can_move_in_queue(a));
    e.engine.move_in_queue(a, QueueMove::Next);
    assert_eq!(order(&e)[0], a);
    // Removing the queue forgets the places.
    e.engine.remove_queue(q);
    assert!(e.engine.items().iter().all(|i| i.rec.lock().queue_pos.is_none()));
}

#[test]
fn a_daily_backup_is_written_once_and_holds_the_list() {
    let e = env("backup");
    let q = e.engine.add_queue("Night");
    add_to(&e, "http://127.0.0.1:9/a.bin".into(), Some(q));
    let mut s = e.engine.settings();
    s.auto_backup = true;
    e.engine.update_settings(s);
    let dir = e.engine.backup_dir();
    std::fs::create_dir_all(&dir).unwrap();
    // Older copies past the last seven go; other files stay.
    for day in 1..=8 {
        std::fs::write(dir.join(format!("Downtrail-2000-01-0{day}.json")), "{}").unwrap();
    }
    std::fs::write(dir.join("notes.txt"), "mine").unwrap();
    let today = dir.join(format!("Downtrail-{}.json", chrono::Local::now().format("%Y-%m-%d")));
    e.engine.0.tick_backup();
    assert!(std::fs::read_to_string(&today).unwrap().contains("a.bin"));
    assert!(dir.join("notes.txt").exists());
    let dated = std::fs::read_dir(&dir).unwrap().flatten().filter(|f| f.file_name().to_string_lossy().ends_with(".json")).count();
    assert_eq!(dated, 7);
}

#[test]
fn a_start_some_days_on_keeps_its_clock_time() {
    use chrono::{Duration as Days, Local, TimeZone, Timelike};
    let now = Local.with_ymd_and_hms(2026, 3, 1, 12, 0, 0).unwrap();
    let soon = crate::util::clock_time_after(14, 30, 0, now);
    let later = crate::util::clock_time_after(14, 30, 10, now);
    let at = Local.timestamp_opt(later, 0).unwrap();
    assert_eq!((at.hour(), at.minute()), (14, 30));
    assert_eq!(at.date_naive(), (Local.timestamp_opt(soon, 0).unwrap() + Days::days(10)).date_naive());
}

#[test]
fn an_export_keeps_passwords_out_and_an_import_asks_about_shutting_down() {
    let from = env("exportpw");
    let night = from.engine.add_queue("Off at night");
    add_to(&from, "ftp://me:hunter2@127.0.0.1/file.bin".into(), None);
    for mut q in from.engine.queues() {
        if q.id == night {
            q.when_done = 2;
        } else {
            q.speed_limit_kbps = 500;
        }
        from.engine.update_queue(&q);
    }
    let file = from.dir.join("o.json");
    from.engine.export(&file).unwrap();
    assert!(!std::fs::read_to_string(&file).unwrap().contains("hunter2"));
    // Its own export adds nothing twice, though the password is gone from it.
    assert_eq!(from.engine.import(&file, false).unwrap().downloads, 0);

    let to = env("importq");
    assert!(to.engine.import_runs_programs(&file).unwrap());
    to.engine.import(&file, false).unwrap();
    let queues = to.engine.queues();
    assert_eq!(queues.iter().find(|q| q.id == crate::model::MAIN_QUEUE).unwrap().speed_limit_kbps, 500);
    assert!(queues.iter().all(|q| q.when_done == 0));
}

#[test]
fn a_stop_time_slept_through_still_stops_the_queue() {
    use chrono::TimeZone;
    let e = env("sleptstop");
    let q = e.engine.add_queue("Night");
    let mut queue = e.engine.queues().into_iter().find(|x| x.id == q).unwrap();
    queue.schedule.enabled = true;
    queue.schedule.stop_enabled = true;
    queue.schedule.days = [true; 7];
    (queue.schedule.start_h, queue.schedule.start_m, queue.schedule.stop_h, queue.schedule.stop_m) = (1, 0, 6, 0);
    e.engine.update_queue(&queue);
    let at = |h, m| chrono::Local.with_ymd_and_hms(2027, 1, 6, h, m, 0).unwrap();
    let active = || e.engine.queues().iter().find(|x| x.id == q).unwrap().active;
    let run = |on: bool| e.engine.0.queues.write().iter_mut().find(|x| x.id == q).unwrap().active = on;
    e.engine.0.tick_schedule_at(at(5, 0));
    run(true);
    e.engine.0.tick_schedule_at(at(7, 30));
    assert!(!active(), "the 06:00 stop passed while asleep");
    // Slept past a stop and then a start: the queue stays running.
    run(true);
    e.engine.0.tick_schedule_at(chrono::Local.with_ymd_and_hms(2027, 1, 7, 2, 0, 0).unwrap());
    assert!(active());
}

#[test]
fn an_ftp_greeting_need_not_be_utf8() {
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    std::thread::spawn(move || {
        use std::io::Write;
        let (mut s, _) = l.accept().unwrap();
        s.write_all(b"421 Ferm\xe9, revenez\r\n").unwrap();
        std::thread::sleep(Duration::from_secs(1));
    });
    let e = env("ftplatin");
    let u = crate::ftp::parse(&format!("ftp://127.0.0.1:{port}/a.bin")).unwrap();
    let error = format!("{:#}", e.rt.block_on(crate::ftp::probe(&u)).unwrap_err());
    assert!(error.contains("revenez"), "{error}");
}

// "Control from your phone" (remote.rs), spoken to over real TLS on this PC only.

/// Starts the phone listener on loopback and returns its port and a client that accepts
/// only the certificate it made.
fn phone_listener(e: &Env) -> (u16, tokio_rustls::TlsConnector, CancellationToken) {
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let cancel = CancellationToken::new();
    e.rt.spawn(crate::remote::serve(e.engine.clone(), ([127, 0, 0, 1], port).into(), cancel.clone()));
    let deadline = Instant::now() + Duration::from_secs(10);
    while !matches!(e.engine.phone_state(), IntegrationState::Listening(_)) {
        assert!(Instant::now() < deadline, "not listening");
        std::thread::sleep(Duration::from_millis(20));
    }
    let store: serde_json::Value = serde_json::from_slice(&std::fs::read(e.dir.join("phone.json")).unwrap()).unwrap();
    let hex = store["cert"].as_str().unwrap();
    let der: Vec<u8> = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap()).collect();
    let mut roots = tokio_rustls::rustls::RootCertStore::empty();
    roots.add(der.into()).unwrap();
    let config = tokio_rustls::rustls::ClientConfig::builder_with_provider(Arc::new(tokio_rustls::rustls::crypto::ring::default_provider()))
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_root_certificates(roots)
        .with_no_client_auth();
    (port, tokio_rustls::TlsConnector::from(Arc::new(config)), cancel)
}

type PhoneStream = tokio_rustls::client::TlsStream<tokio::net::TcpStream>;

async fn phone_send(port: u16, tls: &tokio_rustls::TlsConnector, request: String) -> PhoneStream {
    let sock = tokio::net::TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let mut s = tls.connect("downtrail.local".try_into().unwrap(), sock).await.unwrap();
    s.write_all(request.as_bytes()).await.unwrap();
    s
}

/// The status code and JSON body of one request.
fn phone_ask(e: &Env, port: u16, tls: &tokio_rustls::TlsConnector, request: String) -> (u16, serde_json::Value) {
    e.rt.block_on(async {
        let mut s = phone_send(port, tls, request).await;
        let mut reply = Vec::new();
        // A refused request may close before the client has finished; what arrived counts.
        let _ = s.read_to_end(&mut reply).await;
        let reply = String::from_utf8_lossy(&reply).into_owned();
        let status = reply.split(' ').nth(1).and_then(|s| s.parse().ok()).unwrap_or(0);
        let body = reply.split_once("\r\n\r\n").and_then(|(_, b)| serde_json::from_str(b).ok()).unwrap_or_default();
        (status, body)
    })
}

fn phone_get(path: &str, token: &str) -> String {
    format!("GET {path} HTTP/1.1\r\nHost: pc\r\nAuthorization: Bearer {token}\r\n\r\n")
}

fn phone_pair(code: &str) -> String {
    let body = serde_json::json!({"v": 1, "code": code, "name": "Test\u{7} phone"}).to_string();
    format!("POST /pair HTTP/1.1\r\nHost: pc\r\nContent-Length: {}\r\n\r\n{body}", body.len())
}

/// The code and fingerprint from the QR code's link.
fn pairing_code(e: &Env) -> (String, String) {
    e.engine.start_pairing();
    let link = url::Url::parse(&e.engine.pairing().unwrap().link).unwrap();
    let get = |k: &str| link.query_pairs().find(|(n, _)| n == k).unwrap().1.into_owned();
    (get("c"), get("f"))
}

#[test]
fn a_phone_pairs_once_and_sees_the_list_without_secrets() {
    let e = env("phone_pair");
    add_to(&e, "http://user:hunter2@files.example.org/a.bin?key=topsecret".into(), None);
    let (port, tls, cancel) = phone_listener(&e);
    assert!(e.engine.pairing().is_none(), "no code until asked");
    let (code, fingerprint) = pairing_code(&e);
    let store = std::fs::read_to_string(e.dir.join("phone.json")).unwrap();
    let cert = serde_json::from_str::<serde_json::Value>(&store).unwrap()["cert"].as_str().unwrap().to_string();
    let cert: Vec<u8> = (0..cert.len()).step_by(2).map(|i| u8::from_str_radix(&cert[i..i + 2], 16).unwrap()).collect();
    let digest = ring::digest::digest(&ring::digest::SHA256, &cert);
    assert_eq!(fingerprint, digest.as_ref().iter().map(|b| format!("{b:02x}")).collect::<String>());

    assert_eq!(phone_ask(&e, port, &tls, phone_pair("0000")).0, 403);
    let (status, paired) = phone_ask(&e, port, &tls, phone_pair(&code));
    assert_eq!(status, 200, "{paired}");
    let token = paired["token"].as_str().unwrap();
    assert_eq!(phone_ask(&e, port, &tls, phone_pair(&code)).0, 403, "a code works once");
    assert!(e.engine.pairing().is_none());
    assert_eq!(e.engine.phones()[0].name, "Test phone");
    assert!(!std::fs::read_to_string(e.dir.join("phone.json")).unwrap().contains(token), "only the hash is kept");

    let (status, list) = phone_ask(&e, port, &tls, phone_get("/list", token));
    assert_eq!(status, 200);
    let text = list.to_string();
    assert!(!text.contains("hunter2") && !text.contains("topsecret"), "{text}");
    assert_eq!(list["downloads"][0]["from"], "files.example.org");
    // The same names as the example the Android app is tested against.
    let example: serde_json::Value = serde_json::from_str(include_str!("../android/fixtures/list.json")).unwrap();
    let keys = |v: &serde_json::Value| v.as_object().unwrap().keys().cloned().collect::<std::collections::BTreeSet<_>>();
    assert_eq!(keys(&list), keys(&example));
    let known: std::collections::BTreeSet<String> = example["downloads"].as_array().unwrap().iter().flat_map(&keys).collect();
    assert!(keys(&list["downloads"][0]).is_subset(&known), "{}", list["downloads"][0]);
    assert_eq!(phone_ask(&e, port, &tls, phone_get("/nothing", token)).0, 404);
    cancel.cancel();
}

#[test]
fn a_phone_request_that_is_wrong_is_refused() {
    let e = env("phone_refuse");
    let (port, tls, cancel) = phone_listener(&e);
    let (code, _) = pairing_code(&e);
    let token = phone_ask(&e, port, &tls, phone_pair(&code)).1["token"].as_str().unwrap().to_string();
    let ask = |r: String| phone_ask(&e, port, &tls, r).0;
    assert_eq!(ask("GET /list HTTP/1.1\r\n\r\n".into()), 401);
    assert_eq!(ask(phone_get("/list", "not-the-token")), 401);
    assert_eq!(ask(phone_get("/nothing", "not-the-token")), 401, "routes aren't told apart without a token");
    assert_eq!(ask(format!("GET /list HTTP/1.1\r\nOrigin: https://example.com\r\nAuthorization: Bearer {token}\r\n\r\n")), 403);
    assert_eq!(ask("nonsense\r\n\r\n".into()), 400);
    assert_eq!(ask("GET /list HTTP/1.1\r\nContent-Length: many\r\n\r\n".into()), 400);
    assert_eq!(ask("POST /pair HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\n".into()), 400);
    assert_eq!(ask("POST /pair HTTP/1.1\r\nContent-Length: 2\r\n\r\n{}".into()), 400);
    assert_eq!(ask("POST /pair HTTP/1.1\r\nContent-Length: 999999\r\n\r\n".into()), 413);
    assert_eq!(ask(format!("GET /list HTTP/1.1\r\nX-Long: {}\r\n\r\n", "a".repeat(9000))), 431);
    assert_eq!(ask("POST /pair HTTP/1.1\r\nContent-Length: 2\r\nContent-Length: 2\r\n\r\n{}".into()), 400);
    assert_eq!(ask("POST /pair HTTP/1.1\r\nContent-Length: -1\r\n\r\n".into()), 400);
    let post = |path: &str, body: serde_json::Value| {
        let body = body.to_string();
        format!("POST {path} HTTP/1.1\r\nAuthorization: Bearer {token}\r\nContent-Length: {}\r\n\r\n{body}", body.len())
    };
    // A line break written into an FTP link would send the server a second command.
    for url in ["file:///C:/Windows/win.ini", "ftp://host.example/a%0D%0ADELE%20b", "http://host.example/a b"] {
        let status = ask(post("/add", serde_json::json!({"v": 1, "url": url, "later": true})));
        assert!(matches!(status, 200 | 400), "{url}: {status}");
    }
    assert!(e.engine.items().iter().all(|i| !i.rec.lock().url.starts_with("file:")));
    // Removing from the phone leaves the file where it is.
    let kept = e.dir.join("kept.bin");
    std::fs::write(&kept, b"data").unwrap();
    let id = add_to(&e, "http://host.example/kept.bin".into(), None);
    assert_eq!(ask(post("/action", serde_json::json!({"v": 1, "id": id, "do": "remove"}))), 200);
    assert!(kept.exists());
    assert_eq!(ask(post("/action", serde_json::json!({"v": 1, "id": id, "do": "delete"}))), 404);
    // Three wrong tokens so far; after ten in a minute even the right one waits.
    for _ in 0..7 {
        assert_eq!(ask(phone_get("/list", "guess")), 401);
    }
    assert_eq!(ask(phone_get("/list", &token)), 429);
    cancel.cancel();
}

#[test]
fn a_waiting_phone_hears_only_of_what_finished_or_failed() {
    let e = env("phone_news");
    let (port, tls, cancel) = phone_listener(&e);
    let (code, _) = pairing_code(&e);
    let token = phone_ask(&e, port, &tls, phone_pair(&code)).1["token"].as_str().unwrap().to_string();
    let id = add_to(&e, "http://user:hunter2@files.example.org/news.bin".into(), None);
    let news = e.engine.phone_news();
    assert_eq!((news["done"].as_array().unwrap().len(), news["failed"].as_array().unwrap().len()), (0, 0));

    let item = e.engine.items().into_iter().find(|i| i.id == id).unwrap();
    item.rec.lock().status = Status::Failed("cannot write C:\\Users\\Someone\\news.bin: full".into());
    let failed = e.engine.phone_news();
    assert_eq!(failed["failed"][0]["error"], "cannot write (file): full");

    let mut stream = e.rt.block_on(phone_send(port, &tls, phone_get("/news", &token)));
    let got = e.rt.block_on(async {
        let mut got = String::new();
        let mut chunk = [0u8; 4096];
        tokio::time::timeout(Duration::from_secs(10), async {
            while !got.contains("news.bin") {
                let n = stream.read(&mut chunk).await.unwrap();
                assert!(n > 0, "closed early: {got}");
                got.push_str(&String::from_utf8_lossy(&chunk[..n]));
            }
        })
        .await
        .expect("no news");
        got
    });
    assert!(got.contains("event: news") && !got.contains("hunter2"), "{got}");

    let mut rec = item.rec.lock();
    rec.status = Status::Completed;
    rec.completed_at = Some(crate::util::now_unix() - 2 * 24 * 3600);
    drop(rec);
    assert_eq!(e.engine.phone_news()["done"].as_array().unwrap().len(), 0, "old news");
    item.rec.lock().completed_at = Some(crate::util::now_unix());
    assert_eq!(e.engine.phone_news()["done"][0]["name"], "news.bin");
    cancel.cancel();
}

#[test]
fn a_phone_hears_of_changes_until_it_is_removed() {
    let e = env("phone_events");
    let (port, tls, cancel) = phone_listener(&e);
    let (code, _) = pairing_code(&e);
    let paired = phone_ask(&e, port, &tls, phone_pair(&code)).1;
    let token = paired["token"].as_str().unwrap().to_string();
    let mut stream = e.rt.block_on(phone_send(port, &tls, phone_get("/events", &token)));
    let read_until = |s: &mut PhoneStream, wanted: &str| {
        e.rt.block_on(async {
            let mut got = String::new();
            let mut chunk = [0u8; 4096];
            tokio::time::timeout(Duration::from_secs(10), async {
                while !got.contains(wanted) {
                    let n = s.read(&mut chunk).await.unwrap();
                    assert!(n > 0, "closed early: {got}");
                    got.push_str(&String::from_utf8_lossy(&chunk[..n]));
                }
            })
            .await
            .expect("no such event");
        })
    };
    read_until(&mut stream, "event: list");
    add_to(&e, "http://files.example.org/later.bin".into(), None);
    read_until(&mut stream, "later.bin");
    e.engine.remove_phone(paired["id"].as_str().unwrap()).unwrap();
    e.rt.block_on(async {
        let mut rest = Vec::new();
        tokio::time::timeout(Duration::from_secs(10), stream.read_to_end(&mut rest)).await.expect("still open").ok();
    });
    assert_eq!(phone_ask(&e, port, &tls, phone_get("/list", &token)).0, 401);
    cancel.cancel();
}

#[test]
fn an_imported_file_cannot_open_the_phone_port() {
    let e = env("phone_import");
    let file = e.dir.join("export.json");
    e.engine.export(&file).unwrap();
    let mut saved: serde_json::Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    saved["settings"]["phone"] = true.into();
    saved["settings"]["phone_port"] = 4444.into();
    saved["settings"]["integration"] = false.into();
    std::fs::write(&file, saved.to_string()).unwrap();
    e.engine.import(&file, false).unwrap();
    let now = e.engine.settings();
    assert_eq!((now.phone, now.phone_port), (false, crate::remote::DEFAULT_PORT));
}

fn phone_post(path: &str, token: &str, body: serde_json::Value) -> String {
    let body = body.to_string();
    format!("POST {path} HTTP/1.1\r\nHost: pc\r\nAuthorization: Bearer {token}\r\nContent-Length: {}\r\n\r\n{body}", body.len())
}

/// Pairs a phone and returns its token.
fn paired_token(e: &Env, port: u16, tls: &tokio_rustls::TlsConnector) -> String {
    let (code, _) = pairing_code(e);
    phone_ask(e, port, tls, phone_pair(&code)).1["token"].as_str().unwrap().to_string()
}

#[test]
fn a_group_is_kept_with_its_downloads_and_can_be_undone() {
    let e = env("task_group");
    let add = |name: &str| {
        e.engine.add(AddOptions {
            after: 0,
            checksum: None,
            checksum_source: None,
            find_checksum: false,
            overwrite: false,
            url: format!("http://127.0.0.1:9/{name}"),
            file_name: None,
            save_dir: e.dir.clone(),
            connections: 1,
            queue_id: None,
            start: false,
            size_hint: None,
            resumable_hint: false,
            headers: Vec::new(),
        })
    };
    let ids = [add("a.bin"), add("b.bin")];
    let groups = |engine: &Engine| engine.items().iter().map(|i| i.rec.lock().group.clone()).collect::<Vec<_>>();
    e.engine.set_group(&ids, Some("Photos"));
    let tag = Some(crate::model::GroupTag { id: ids[0], name: "Photos".into() });
    assert_eq!(groups(&e.engine), [tag.clone(), tag.clone()]);
    // It is saved with the downloads.
    e.engine.shutdown();
    let again = Engine::with_data_file(e.rt.handle().clone(), e.dir.join("state.json"));
    assert_eq!(groups(&again), [tag.clone(), tag]);
    e.engine.set_group(&ids, None);
    assert_eq!(groups(&e.engine), [None, None]);
}

#[test]
fn a_phone_adds_pauses_resumes_and_removes() {
    let e = env("phone_commands");
    let mut s = e.engine.settings();
    s.download_dir = e.dir.clone();
    e.engine.update_settings(s);
    let data = Arc::new(pattern(4 * 1024 * 1024));
    let files = e.rt.block_on(serve(data.clone(), true, 20));
    let (port, tls, cancel) = phone_listener(&e);
    let token = paired_token(&e, port, &tls);
    let send = |path: &str, body: serde_json::Value| phone_ask(&e, port, &tls, phone_post(path, &token, body));
    let example: serde_json::Value = serde_json::from_str(include_str!("../android/fixtures/commands.json")).unwrap();
    let url = format!("http://127.0.0.1:{files}/files/data.bin");

    let (status, added) = send("/add", serde_json::json!({"v": 1, "url": url}));
    assert_eq!(status, 200, "{added}");
    let id = added["id"].as_u64().unwrap();
    wait(&e, id, 30, |i| i.is_running() && i.rec.lock().downloaded() > 0);
    assert_eq!(send("/add", serde_json::json!({"v": 1, "url": url})).0, 409, "already listed");
    assert_eq!(send("/action", serde_json::json!({"v": 1, "id": id, "do": "pause"})), (200, example["ok"].clone()));
    wait(&e, id, 30, |i| !i.is_running());
    assert_eq!(send("/action", serde_json::json!({"v": 1, "id": id, "do": "resume"})).0, 200);
    let rec = wait(&e, id, 60, |i| i.rec.lock().status == Status::Completed);
    assert_eq!(std::fs::read(rec.path()).unwrap(), *data);
    assert_eq!(send("/action", serde_json::json!({"v": 1, "id": id, "do": "resume"})).0, 409);
    assert_eq!(send("/action", serde_json::json!({"v": 1, "id": id, "do": "remove"})).0, 200);
    assert!(e.engine.items().is_empty());
    assert!(rec.path().exists(), "a phone never deletes the file");

    // For later: it waits in the queue, and the queue starts and stops it.
    let queue = e.engine.queues()[0].id;
    let (_, added) = send("/add", serde_json::json!({"v": 1, "url": format!("{url}?later"), "queue": queue, "later": true}));
    let later = added["id"].as_u64().unwrap();
    let item = e.engine.items()[0].clone();
    assert!(!item.is_running() && item.rec.lock().queue_id == Some(queue));
    assert_eq!(send("/queue", serde_json::json!({"v": 1, "id": queue, "run": true})).0, 200);
    wait(&e, later, 30, |i| i.is_running() || i.rec.lock().status == Status::Completed);
    assert_eq!(send("/queue", serde_json::json!({"v": 1, "id": queue, "run": false})).0, 200);

    assert_eq!(send("/pause", serde_json::json!({"v": 1, "minutes": 30})).0, 200);
    assert!(e.engine.snoozed_until().is_some());
    assert!(phone_ask(&e, port, &tls, phone_get("/list", &token)).1["paused_until"].is_u64());
    assert_eq!(send("/pause", serde_json::json!({"v": 1, "minutes": 0})).0, 200);
    assert!(e.engine.snoozed_until().is_none());

    for (path, body, want) in [
        ("/add", serde_json::json!({"v": 1, "url": "file:///c:/windows/win.ini"}), 400),
        ("/add", serde_json::json!({"v": 1, "url": "https://x.org/a b"}), 400),
        ("/add", serde_json::json!({"v": 1, "url": "https://x.org/a", "queue": 999}), 404),
        ("/add", serde_json::json!({"v": 2, "url": "https://x.org/a"}), 400),
        ("/action", serde_json::json!({"v": 1, "id": 999, "do": "pause"}), 404),
        ("/action", serde_json::json!({"v": 1, "id": later, "do": "delete"}), 400),
        ("/queue", serde_json::json!({"v": 1, "id": 999, "run": true}), 404),
        ("/pause", serde_json::json!({"v": 1, "minutes": 5000}), 400),
    ] {
        assert_eq!(send(path, body.clone()).0, want, "{path} {body}");
    }
    // A web page isn't saved as a file: the PC is asked.
    let nothing = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let (_, asked) = send("/add", serde_json::json!({"v": 1, "url": format!("http://127.0.0.1:{nothing}/a.zip")}));
    assert_eq!(asked, example["asked"]);
    assert!(e.engine.drain_events().iter().any(|ev| matches!(ev, Event::AddRequest { silent: false, .. })));

    // Typed in capitals.
    let shouted = format!("HTTP://127.0.0.1:{nothing}/b.zip");
    assert_eq!(send("/add", serde_json::json!({"v": 1, "url": shouted})).0, 200);
    // What it removes, the PC hears of and can put back.
    assert_eq!(send("/action", serde_json::json!({"v": 1, "id": later, "do": "remove"})).0, 200);
    let removed = e.engine.drain_events().into_iter().find_map(|ev| match ev {
        Event::PhoneDid { what: PhoneDeed::Removed(records), .. } => Some(records),
        _ => None,
    });
    e.engine.restore(removed.expect("the PC is told"));
    assert!(e.engine.items().iter().any(|i| i.id == later));

    // Watch only: it reads the list, and changes nothing.
    let id = e.engine.phones()[0].id.clone();
    e.engine.set_watch_only(&id, true).unwrap();
    assert_eq!(send("/action", serde_json::json!({"v": 1, "id": later, "do": "remove"})).0, 403);
    assert_eq!(phone_ask(&e, port, &tls, phone_get("/list", &token)).1["watch_only"], true);
    e.engine.rename_phone(&id, "  Kitchen\ttablet  ").unwrap();
    assert_eq!(e.engine.phones()[0].name, "Kitchentablet");
    // A newer app says which side to update, and a phone can take itself off the list.
    assert_eq!(send("/pause", serde_json::json!({"v": 2, "minutes": 0})).1["error"], "update Downtrail on your PC");
    assert_eq!(send("/unpair", serde_json::json!({"v": 1})).0, 200);
    assert!(e.engine.phones().is_empty());
    cancel.cancel();
}

#[test]
fn one_stream_a_phone_and_a_few_connections_an_address() {
    let e = env("phone_limits");
    let (port, tls, cancel) = phone_listener(&e);
    let token = paired_token(&e, port, &tls);
    let ended = |s: &mut PhoneStream| {
        e.rt.block_on(async {
            let mut rest = Vec::new();
            tokio::time::timeout(Duration::from_secs(10), s.read_to_end(&mut rest)).await.is_ok()
        })
    };
    let mut first = e.rt.block_on(phone_send(port, &tls, phone_get("/events", &token)));
    let _second = e.rt.block_on(phone_send(port, &tls, phone_get("/events", &token)));
    assert!(ended(&mut first), "a new stream ends the one before");
    // Eight connections held open: the next is turned away until one is given back.
    std::thread::sleep(Duration::from_millis(300));
    let held: Vec<_> = (0..7).map(|_| std::net::TcpStream::connect(("127.0.0.1", port)).unwrap()).collect();
    std::thread::sleep(Duration::from_millis(300));
    let mut ninth = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
    ninth.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    assert!(matches!(std::io::Read::read(&mut ninth, &mut [0u8; 1]), Ok(0) | Err(_)));
    drop(held);
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(phone_ask(&e, port, &tls, phone_get("/list", &token)).0, 200);
    cancel.cancel();
}

#[test]
fn a_damaged_pairing_file_is_kept_until_started_over() {
    let e = env("phone_damaged");
    std::fs::write(e.dir.join("phone.json"), "{ not json").unwrap();
    let cancel = CancellationToken::new();
    e.rt.block_on(crate::remote::serve(e.engine.clone(), ([127, 0, 0, 1], 0).into(), cancel));
    assert!(e.engine.phone_file_damaged());
    assert!(e.engine.phones().is_empty());
    assert_eq!(std::fs::read_to_string(e.dir.join("phone.json")).unwrap(), "{ not json");
    e.engine.reset_phones().unwrap();
    assert_eq!(std::fs::read_to_string(e.dir.join("phone.json.bad")).unwrap(), "{ not json");
}

#[test]
fn the_phone_and_the_browser_cannot_share_a_port() {
    let e = env("phone_port");
    let mut s = e.engine.settings();
    (s.phone, s.integration, s.phone_port) = (true, true, s.port);
    e.engine.update_settings(s);
    assert!(matches!(e.engine.phone_state(), IntegrationState::Failed(_)));
}

#[test]
fn names_windows_takes_for_devices_are_kept_as_files() {
    for name in ["NUL", "nul.txt", "CON.zip", "aux ", "COM1.iso", "lpt9", "CONIN$", "Com\u{b9}.bin"] {
        let safe = crate::util::sanitize_filename(name);
        assert!(safe.starts_with('_') && !crate::util::is_device_name(&safe), "{name} became {safe}");
    }
    for name in ["NULL.txt", "console.log", "COM10.iso", "lpt", "a.nul"] {
        assert_eq!(crate::util::sanitize_filename(name), name);
    }
    // Entries of an archive too. (The zip reader refuses such names by itself; tar doesn't.)
    let e = env("devicetar");
    let path = e.dir.join("odd.tar");
    let mut t = tar::Builder::new(std::fs::File::create(&path).unwrap());
    let mut header = tar::Header::new_gnu();
    header.set_size(4);
    header.set_mode(0o644);
    t.append_data(&mut header, "in/NUL", &b"kept"[..]).unwrap();
    t.into_inner().unwrap();
    let (folder, files) = extract_archive(&path).unwrap();
    assert_eq!(files, 1);
    assert_eq!(std::fs::read(folder.join("in").join("_NUL")).unwrap(), b"kept");
}

#[test]
fn a_utf16_or_ansi_file_still_gives_its_links() {
    let e = env("decode");
    let utf16: Vec<u8> = [0xFF, 0xFE].into_iter().chain("see https://x.org/a.zip\r\n".encode_utf16().flat_map(u16::to_le_bytes)).collect();
    std::fs::write(e.dir.join("list.txt"), utf16).unwrap();
    assert_eq!(crate::dropzone::links_in_file(&e.dir.join("list.txt")), ["https://x.org/a.zip"]);
    std::fs::write(e.dir.join("s.url"), b"[InternetShortcut]\r\nURL=https://x.org/b.zip\r\nIconFile=C:\\Caf\xe9\\i.ico\r\n").unwrap();
    assert_eq!(crate::dropzone::links_in_file(&e.dir.join("s.url")), ["https://x.org/b.zip"]);
}

#[test]
fn only_refused_entries_leave_a_rar_counted_as_unpacked() {
    assert!(only_refusals("tar.exe: ../x: Path contains '..'\r\ntar.exe: Error exit delayed from previous errors."));
    assert!(!only_refusals(""));
    assert!(!only_refusals("tar.exe: Error exit delayed from previous errors."));
    assert!(!only_refusals("tar.exe: a: Path contains '..'\ntar.exe: b: Can't create"));
}

#[test]
fn a_queue_emptied_by_hand_does_not_ask_for_its_finish_action() {
    let e = env("queueemptied");
    let _guard = e.rt.enter();
    for move_out in [false, true] {
        let qid = e.engine.add_queue("Night");
        let mut q = e.engine.queues().into_iter().find(|q| q.id == qid).unwrap();
        q.when_done = 2;
        e.engine.update_queue(&q);
        let id = add_to(&e, "http://127.0.0.1:9/never.bin".into(), Some(qid));
        // As it is once the queue has run for a while.
        {
            let mut queues = e.engine.0.queues.write();
            let q = queues.iter_mut().find(|q| q.id == qid).unwrap();
            (q.active, q.ran) = (true, true);
        }
        if move_out {
            e.engine.set_queue(&[id], None);
        } else {
            e.engine.remove(&[id], false);
        }
        e.engine.drain_events();
        e.engine.0.tick_queues();
        let then = e.engine.drain_events().into_iter().find_map(|ev| match ev {
            Event::QueueFinished(_, then) => Some(then),
            _ => None,
        });
        assert_eq!(then, Some(0), "moved out: {move_out}");
    }
}

#[test]
fn an_export_replaces_the_old_file_and_leaves_nothing_beside_it() {
    let e = env("exportatomic");
    let file = e.dir.join("out.json");
    std::fs::write(&file, b"old").unwrap();
    e.engine.export(&file).unwrap();
    assert!(std::fs::read(&file).unwrap().starts_with(b"{"));
    assert!(!e.dir.join("out.json.tmp").exists());
}

#[test]
fn a_mirror_shares_the_parts_and_takes_over_when_the_link_stops() {
    let e = env("mirrors");
    let data = Arc::new(pattern(3 * 1024 * 1024));
    let mut other = pattern(3 * 1024 * 1024);
    other[0] ^= 1;
    let own = e.rt.block_on(serve(data.clone(), true, 0));
    let same = e.rt.block_on(serve(data.clone(), true, 0));
    let different = e.rt.block_on(serve(Arc::new(other), true, 0));
    let smaller = e.rt.block_on(serve(Arc::new(pattern(1024 * 1024)), true, 0));
    let _guard = e.rt.enter();
    let link = |port: u16| format!("http://127.0.0.1:{port}/files/m.bin");
    let id = add_to(&e, link(own), None);
    let slot = Arc::new(Mutex::new(MirrorState::Idle));
    e.engine.set_mirrors(id, vec![link(same), link(different), link(smaller), "ftp://x/y".into()], slot.clone());
    let deadline = Instant::now() + Duration::from_secs(30);
    let (kept, refused) = loop {
        if let MirrorState::Done { kept, refused } = slot.lock().clone() {
            break (kept, refused);
        }
        assert!(Instant::now() < deadline, "mirrors not checked");
        std::thread::sleep(Duration::from_millis(20));
    };
    assert_eq!(kept, [link(same)]);
    assert_eq!(refused.iter().map(|r| r.1.clone()).collect::<Vec<_>>(), [MirrorFault::Content, MirrorFault::Size, MirrorFault::NotWeb]);

    // Its own link is gone by the time the parts are fetched: the mirror carries them all.
    let dead = e.engine.0.find(id).unwrap();
    {
        let mut r = dead.rec.lock();
        r.url = "http://127.0.0.1:9/files/m.bin".into();
        r.total_size = Some(data.len() as u64);
        r.resumable = true;
        r.segments = build_segments(Some(data.len() as u64), true, 2);
        std::fs::File::create(r.path()).unwrap().set_len(data.len() as u64).unwrap();
    }
    e.engine.start(id);
    let rec = wait(&e, id, 60, |i| i.rec.lock().status == Status::Completed);
    assert_eq!(std::fs::read(rec.path()).unwrap(), *data);
}

#[test]
fn a_mirror_is_not_told_who_you_are() {
    let headers: Headers = vec![("cookie".into(), "s=1".into()), ("authorization".into(), "x".into()), ("referer".into(), "https://a.org/".into()), ("user-agent".into(), "UA".into())];
    let other = mirrors::headers_for(&headers, "https://a.org/f", "https://b.org/f");
    assert_eq!(other, [("user-agent".to_string(), "UA".to_string())]);
    assert_eq!(mirrors::headers_for(&headers, "https://a.org/f", "https://a.org/g"), headers);
    assert_eq!(mirrors::headers_for(&headers, "https://a.org/f", "http://a.org/g").len(), 1);
}

#[test]
fn a_waiting_download_can_be_dropped_before_or_after_another_in_its_queue() {
    let e = env("placequeue");
    let _guard = e.rt.enter();
    let qid = e.engine.add_queue("Q");
    let ids: Vec<u64> = (0..3).map(|n| add_to(&e, format!("http://127.0.0.1:9/{n}.bin"), Some(qid))).collect();
    let order = || {
        let mut all: Vec<(i64, u64)> = ids.iter().map(|&id| (e.engine.0.find(id).unwrap().rec.lock().queue_key(), id)).collect();
        all.sort();
        all.into_iter().map(|x| x.1).collect::<Vec<_>>()
    };
    let (a, b, c) = (ids[0], ids[1], ids[2]);
    e.engine.place_in_queue(c, a, false);
    assert_eq!(order(), [c, a, b]);
    e.engine.place_in_queue(c, b, true);
    assert_eq!(order(), [a, b, c]);
    // Not across queues.
    let outside = add_to(&e, "http://127.0.0.1:9/x.bin".into(), None);
    assert!(!e.engine.can_place_in_queue(outside, a) && !e.engine.can_place_in_queue(a, a));
}

#[test]
fn the_link_the_browser_brings_goes_to_the_download_waiting_for_it() {
    let e = env("capture");
    let _guard = e.rt.enter();
    let id = add_to(&e, "http://127.0.0.1:9/files/report.pdf".into(), None);
    let fresh = "http://127.0.0.1:9/dl?token=2";
    assert!(!e.engine.0.capture_link(fresh, Some("report.pdf"), &Headers::new()), "nothing waits yet");
    e.engine.await_link(Some(id));
    assert!(!e.engine.0.capture_link(fresh, Some("other.pdf"), &Headers::new()), "another file");
    assert!(e.engine.0.capture_link(fresh, Some("Report.pdf"), &vec![("cookie".into(), "n=2".into())]));
    assert!(e.engine.drain_events().iter().any(|ev| matches!(ev, Event::LinkCaptured { id: got, url, .. } if *got == id && url == fresh)));
    assert!(!e.engine.0.capture_link(fresh, Some("report.pdf"), &Headers::new()), "taken once");
}

#[test]
fn a_file_that_cannot_be_read_is_not_called_wrong_and_rar_volumes_are_known() {
    let e = env("rarvolumes");
    std::fs::write(e.dir.join("x.rar"), b"").unwrap();
    assert!(!is_rar_volume(&e.dir.join("x.rar")));
    assert!(is_rar_volume(&e.dir.join("x.part1.rar")) && is_rar_volume(&e.dir.join("x.PART01.RAR")));
    assert!(!is_rar_volume(&e.dir.join("x.partial.rar")) && !is_rar_volume(&e.dir.join("x.part1.zip")));
    std::fs::write(e.dir.join("x.r00"), b"").unwrap();
    assert!(is_rar_volume(&e.dir.join("x.rar")));
}

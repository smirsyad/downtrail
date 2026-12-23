//! Damaged state files, stalled and refused connections, connection reuse, and streams that
//! hit a slow piece or are paused during their sound.

use super::*;
use std::collections::HashMap;
use std::sync::atomic::AtomicUsize;

#[derive(Clone, Copy, PartialEq)]
enum Act {
    Answer,
    /// Sends the first 32 KB, then nothing.
    Hang,
    /// Waits this long before answering.
    Late(u64),
}

/// (path, start of the range asked for, how often this path was asked for before).
type Behave = Box<dyn Fn(&str, usize, usize) -> Act + Send + Sync>;

struct Server {
    files: HashMap<String, Vec<u8>>,
    behave: Behave,
    /// Between 16 KB pieces of an answer.
    chunk_ms: u64,
    /// Downloads served at once; more are told 429.
    limit: AtomicUsize,
    busy: AtomicUsize,
    peak: AtomicUsize,
    accepted: AtomicUsize,
    /// Every request: its path, and when it was answered (None: not yet).
    seen: Mutex<Vec<(String, Option<usize>)>>,
}

impl Server {
    fn new(files: HashMap<String, Vec<u8>>) -> Self {
        Self {
            files,
            behave: Box::new(|_, _, _| Act::Answer),
            chunk_ms: 0,
            limit: AtomicUsize::new(usize::MAX),
            busy: AtomicUsize::new(0),
            peak: AtomicUsize::new(0),
            accepted: AtomicUsize::new(0),
            seen: Mutex::default(),
        }
    }

    fn one(data: &[u8]) -> Self {
        Self::new(HashMap::from([("/files/data.bin".to_string(), data.to_vec())]))
    }

    fn asked(&self, path: &str) -> usize {
        self.seen.lock().iter().filter(|(p, _)| p == path).count()
    }

    /// Serves over connections that stay open between requests.
    fn start(self, e: &Env) -> (u16, Arc<Self>) {
        let server = Arc::new(self);
        let l = e.rt.block_on(TcpListener::bind(("127.0.0.1", 0))).unwrap();
        let port = l.local_addr().unwrap().port();
        let shared = server.clone();
        e.rt.spawn(async move {
            loop {
                let Ok((s, _)) = l.accept().await else { return };
                shared.accepted.fetch_add(1, Relaxed);
                tokio::spawn(shared.clone().talk(s));
            }
        });
        (port, server)
    }

    async fn talk(self: Arc<Self>, mut s: tokio::net::TcpStream) {
        let mut buf = [0u8; 8192];
        loop {
            let mut req = Vec::new();
            while !req.windows(4).any(|w| w == b"\r\n\r\n") {
                let n = s.read(&mut buf).await.unwrap_or(0);
                if n == 0 {
                    return;
                }
                req.extend_from_slice(&buf[..n]);
            }
            let text = String::from_utf8_lossy(&req).to_string();
            let path = text.split_whitespace().nth(1).unwrap_or("").to_string();
            let range = text.to_lowercase().lines().find_map(|l| l.strip_prefix("range: bytes=")).map(|r| r.trim().to_string());
            let Some(data) = self.files.get(&path) else {
                let _ = s.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n").await;
                continue;
            };
            let total = data.len();
            let (status, start, end) = match &range {
                Some(r) => {
                    let (a, b) = r.split_once('-').unwrap();
                    let b = if b.is_empty() { total - 1 } else { b.parse::<usize>().unwrap().min(total - 1) };
                    (206, a.parse::<usize>().unwrap(), b + 1)
                }
                None => (200, 0, total),
            };
            // The size check (one byte) isn't a download.
            let download = end - start > 1;
            let act = (self.behave)(&path, start, self.asked(&path));
            let entry = {
                let mut seen = self.seen.lock();
                seen.push((path.clone(), None));
                seen.len() - 1
            };
            if download {
                if self.busy.fetch_add(1, Relaxed) >= self.limit.load(Relaxed) {
                    self.busy.fetch_sub(1, Relaxed);
                    let _ = s.write_all(TOO_MANY).await;
                    return;
                }
                self.peak.fetch_max(self.busy.load(Relaxed), Relaxed);
            }
            let sent = self.answer(&mut s, &data[start..end], status, start, total, act).await;
            // How many requests had come in by the time this one was answered.
            let so_far = self.seen.lock().len();
            self.seen.lock()[entry].1 = Some(so_far);
            if download {
                self.busy.fetch_sub(1, Relaxed);
            }
            if !sent {
                return;
            }
        }
    }

    async fn answer(&self, s: &mut tokio::net::TcpStream, body: &[u8], status: u16, start: usize, total: usize, act: Act) -> bool {
        if let Act::Late(ms) = act {
            tokio::time::sleep(Duration::from_millis(ms)).await;
        }
        let mut head = format!("HTTP/1.1 {status} X\r\nContent-Length: {}\r\n", body.len());
        if status == 206 {
            head += &format!("Content-Range: bytes {}-{}/{}\r\n", start, start + body.len() - 1, total);
        }
        head += "\r\n";
        if s.write_all(head.as_bytes()).await.is_err() {
            return false;
        }
        for (i, chunk) in body.chunks(16 * 1024).enumerate() {
            if act == Act::Hang && i == 2 {
                tokio::time::sleep(Duration::from_secs(120)).await;
                return false;
            }
            if s.write_all(chunk).await.is_err() {
                return false;
            }
            if self.chunk_ms > 0 {
                tokio::time::sleep(Duration::from_millis(self.chunk_ms)).await;
            }
        }
        true
    }
}

fn item_of(e: &Env, id: u64) -> Arc<Item> {
    e.engine.items().into_iter().find(|i| i.id == id).unwrap()
}

fn later(e: &Env) -> Engine {
    Engine::with_data_file(e.rt.handle().clone(), e.dir.join("state.json"))
}

/// An engine with one download in its list, saved twice (so there is a backup too).
fn saved(name: &str) -> (Env, u64) {
    let e = env(name);
    let mut o = stream_opts(&e, "http://127.0.0.1:9/a.bin".into(), "a.bin", 1);
    o.start = false;
    let id = e.engine.add(o);
    e.engine.0.save();
    e.engine.0.save();
    (e, id)
}

#[test]
fn a_damaged_download_list_is_set_aside_and_the_backup_loaded() {
    let (e, id) = saved("damaged");
    let state = e.dir.join("state.json");
    assert!(e.dir.join("state.json.bak").is_file());
    std::fs::write(&state, b"{\"next_id\": 7, \"downl").unwrap();
    let again = later(&e);
    assert_eq!(again.items().iter().map(|i| i.id).collect::<Vec<_>>(), [id]);
    let kept = e.dir.join("state.damaged.json");
    assert_eq!(std::fs::read(&kept).unwrap(), b"{\"next_id\": 7, \"downl");
    assert!(again.drain_events().iter().any(|ev| matches!(ev, Event::StateTrouble(StateTrouble::Restored(p)) if *p == kept)));
    // Already back in place, and a further start is quiet.
    let third = later(&e);
    assert_eq!(third.items().len(), 1);
    assert!(third.drain_events().is_empty());

    // No backup to go back to: empty, but the damaged file is still there.
    std::fs::write(&state, b"not json").unwrap();
    std::fs::remove_file(e.dir.join("state.json.bak")).unwrap();
    let none = later(&e);
    assert!(none.items().is_empty());
    none.0.save();
    assert_eq!(std::fs::read(&kept).unwrap(), b"{\"next_id\": 7, \"downl", "the first one is not written over");
    assert!(none.drain_events().iter().any(|ev| matches!(ev, Event::StateTrouble(StateTrouble::Lost(_)))));
}

#[test]
fn the_backup_holds_nothing_the_list_has_dropped_and_a_deleted_list_stays_deleted() {
    let (e, id) = saved("backup");
    let state = e.dir.join("state.json");
    e.engine.remove(&[id], false);
    e.engine.0.save();
    assert_eq!(std::fs::read(&state).unwrap(), std::fs::read(e.dir.join("state.json.bak")).unwrap());
    std::fs::remove_file(&state).unwrap();
    let again = later(&e);
    assert!(again.items().is_empty() && again.drain_events().is_empty(), "deleting the list still resets it");
}

#[cfg(windows)]
#[test]
fn a_download_list_that_cannot_be_read_is_left_alone() {
    use std::os::windows::fs::OpenOptionsExt;
    let (e, _) = saved("locked");
    let state = e.dir.join("state.json");
    let before = std::fs::read(&state).unwrap();
    let held = std::fs::OpenOptions::new().read(true).share_mode(0).open(&state).unwrap();
    let again = later(&e);
    drop(held);
    assert!(again.drain_events().iter().any(|ev| matches!(ev, Event::StateTrouble(StateTrouble::Unreadable))));
    again.0.save();
    assert_eq!(std::fs::read(&state).unwrap(), before);
}

#[test]
fn a_stalled_connection_is_replaced_long_before_it_times_out() {
    let e = env("stalled");
    let data = pattern(8 * 1024 * 1024);
    let mut server = Server::one(&data);
    server.chunk_ms = 1;
    // The first connection to ask for the third quarter goes silent.
    let hung = AtomicBool::new(false);
    server.behave = Box::new(move |_, start, _| if start == 4 * 1024 * 1024 && !hung.swap(true, Relaxed) { Act::Hang } else { Act::Answer });
    let (port, _) = server.start(&e);
    let began = Instant::now();
    let id = add(&e, port, 4);
    let rec = wait(&e, id, 30, |i| i.rec.lock().status == Status::Completed);
    assert!(began.elapsed() < Duration::from_secs(25), "waited for the read timeout: {:?}", began.elapsed());
    assert_eq!(std::fs::read(rec.path()).unwrap(), data);
    assert!(item_of(&e, id).log_entries().iter().any(|(_, l)| matches!(l, LogEntry::SlowRestart { .. })));
}

#[test]
fn connections_come_back_after_the_server_stops_refusing_them() {
    let e = env("refused-then-not");
    let data = pattern(12 * 1024 * 1024);
    let mut server = Server::one(&data);
    server.chunk_ms = 10;
    server.limit = AtomicUsize::new(1);
    let (port, server) = server.start(&e);
    let id = add(&e, port, 4);
    wait(&e, id, 10, |i| i.log_entries().iter().any(|(_, l)| matches!(l, LogEntry::Throttled { .. })));
    server.limit.store(8, Relaxed);
    let rec = wait(&e, id, 40, |i| i.rec.lock().status == Status::Completed);
    assert_eq!(std::fs::read(rec.path()).unwrap(), data);
    assert!(server.peak.load(Relaxed) > 1, "stayed on one connection");
}

#[test]
fn the_size_check_and_the_first_part_share_a_connection() {
    let e = env("reuse");
    let data = pattern(300 * 1024);
    let (port, server) = Server::one(&data).start(&e);
    let id = add(&e, port, 1);
    let rec = wait(&e, id, 20, |i| i.rec.lock().status == Status::Completed);
    assert_eq!(std::fs::read(rec.path()).unwrap(), data);
    assert_eq!(server.seen.lock().len(), 2);
    assert_eq!(server.accepted.load(Relaxed), 1);
}

#[test]
fn a_slow_piece_does_not_stop_the_ones_after_it() {
    let e = env("slow-piece");
    let pieces: Vec<Vec<u8>> = (0..10).map(|i| piece_bytes(i, 20_000)).collect();
    let mut files: HashMap<String, Vec<u8>> = pieces.iter().enumerate().map(|(i, p)| (format!("/p/{i}.ts"), p.clone())).collect();
    files.insert("/s.m3u8".into(), hls_playlist(10, "ts", "").into_bytes());
    let mut server = Server::new(files);
    server.behave = Box::new(|path, _, _| if path == "/p/0.ts" { Act::Late(1500) } else { Act::Answer });
    let (port, server) = server.start(&e);
    let id = e.engine.add(stream_opts(&e, format!("http://127.0.0.1:{port}/s.m3u8"), "clip", 2));
    let rec = wait(&e, id, 30, |i| i.rec.lock().status == Status::Completed);
    assert_eq!(std::fs::read(rec.path()).unwrap(), pieces.concat());
    let seen = server.seen.lock();
    let by_then = seen.iter().find(|(p, _)| p == "/p/0.ts").unwrap().1.unwrap();
    let asked = seen[..by_then].iter().filter(|(p, _)| p.starts_with("/p/")).count();
    // Two connections: without pieces waiting in memory, only the first two would have been.
    assert!(asked >= 4, "{asked} pieces asked for while the first one was out");
}

#[cfg(windows)]
#[test]
fn a_stream_paused_during_its_sound_keeps_what_it_had() {
    let e = env("sound-resume");
    let fake = e.dir.join("fake-ffmpeg.cmd");
    std::fs::write(&fake, "@echo off\r\nfor %%x in (%*) do set OUT=%%~x\r\ncopy /b \"%~6\"+\"%~8\" \"%OUT%\" >nul\r\n").unwrap();
    let mpd = r#"<?xml version="1.0"?>
<MPD xmlns="urn:mpeg:dash:schema:mpd:2011" type="static" mediaPresentationDuration="PT24S">
 <Period>
  <AdaptationSet mimeType="video/mp4">
   <Representation id="v" bandwidth="2000000" width="1280" height="720" codecs="avc1.4d401f">
    <SegmentTemplate timescale="1000" duration="4000" startNumber="1" initialization="v-init.mp4" media="v-$Number$.m4s"/>
   </Representation>
  </AdaptationSet>
  <AdaptationSet mimeType="audio/mp4">
   <Representation id="a" bandwidth="128000" codecs="mp4a.40.2">
    <SegmentTemplate timescale="1000" duration="4000" startNumber="1" initialization="a-init.mp4" media="a-$Number$.m4s"/>
   </Representation>
  </AdaptationSet>
 </Period>
</MPD>"#;
    let mut files = HashMap::from([("/j/s.mpd".to_string(), mpd.as_bytes().to_vec())]);
    let (mut video, mut sound) = (piece_bytes(1, 300), piece_bytes(2, 100));
    files.insert("/j/v-init.mp4".into(), video.clone());
    files.insert("/j/a-init.mp4".into(), sound.clone());
    for n in 1..=6 {
        let (v, a) = (piece_bytes(10 + n, 2_000), piece_bytes(50 + n, 40_000));
        files.insert(format!("/j/v-{n}.m4s"), v.clone());
        files.insert(format!("/j/a-{n}.m4s"), a.clone());
        video.extend(v);
        sound.extend(a);
    }
    let (port, server) = Server::new(files).start(&e);
    let mut s = e.engine.settings();
    s.video_pack = true;
    s.ffmpeg_path = fake.display().to_string();
    e.engine.update_settings(s);
    let url = format!("http://127.0.0.1:{port}/j/s.mpd");
    let job = StreamJob { source: url.clone(), choice: StreamChoice::Best, ..Default::default() };
    let id = e.engine.add_stream(stream_opts(&e, url, "movie.mpd", 1), job);
    e.engine.set_speed_limit(&[id], 60);
    wait(&e, id, 30, |i| i.rec.lock().stream.as_ref().is_some_and(|s| s.audio_done >= 3));
    e.engine.pause(id);
    wait(&e, id, 10, |i| !i.is_running());
    e.engine.set_speed_limit(&[id], 0);
    e.engine.start(id);
    let rec = wait(&e, id, 30, |i| i.rec.lock().status == Status::Completed);
    let mut want = video;
    want.extend(sound);
    assert_eq!(std::fs::read(rec.path()).unwrap(), want);
    assert_eq!(server.asked("/j/a-1.m4s"), 1, "the sound was fetched from the start again");
}

#[test]
fn progress_saved_between_full_saves_brings_back_a_streams_place() {
    let e = env("stream-progress");
    let url = "http://127.0.0.1:9/s.m3u8".to_string();
    let mut o = stream_opts(&e, url.clone(), "clip.ts", 1);
    o.start = false;
    let id = e.engine.add_stream(o, StreamJob { source: url, ..Default::default() });
    e.engine.0.save();
    // As if it had run on for a while after that save.
    let item = item_of(&e, id);
    {
        let mut r = item.rec.lock();
        r.segments = vec![Segment { start: 0, end: 900, downloaded: 500 }];
        r.total_size = Some(900);
        let s = r.stream.as_mut().unwrap();
        (s.pieces_done, s.pieces_total, s.out_len, s.audio_done) = (5, 9, 500, 2);
    }
    item.running.store(true, Relaxed);
    e.engine.0.save_progress();
    let rec = item_of_engine(&later(&e), id);
    assert_eq!((rec.downloaded(), rec.total_size), (500, Some(900)));
    let s = rec.stream.unwrap();
    assert_eq!((s.pieces_done, s.pieces_total, s.out_len, s.audio_done), (5, 9, 500, 2));
}

fn item_of_engine(engine: &Engine, id: u64) -> DownloadRecord {
    engine.items().into_iter().find(|i| i.id == id).unwrap().rec.lock().clone()
}

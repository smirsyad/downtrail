//! Streams: HLS (`.m3u8`) and DASH (`.mpd`) playlists that Downtrail downloads itself. The pieces
//! are fetched several at a time, with the engine's connections, speed limits and retries, and
//! written to the file in order. The record keeps how many pieces are in the file, so a paused
//! or interrupted stream continues from there.
//!
//! Not handled, and said plainly: live streams (no end) and copy-protected streams (DRM).

use super::*;
use crate::tools;
use aes::cipher::{block_padding::Pkcs7, BlockDecryptMut, KeyIvInit};
use std::collections::HashMap;
use url::Url;

const MAX_PLAYLIST: usize = 8 * 1024 * 1024;
const LIVE: &str = "this is a live stream; Downtrail can't download live streams yet";
const DRM: &str = "this stream is copy-protected (DRM); Downtrail can't download protected streams";

/// One piece of a stream: a link, and perhaps a byte range of it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Piece {
    pub url: String,
    /// (offset, length)
    pub range: Option<(u64, u64)>,
    pub key: Option<KeyRef>,
    pub seconds: f64,
}

/// An AES-128 key (HLS `EXT-X-KEY`): where to get it and the IV for this piece.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct KeyRef {
    pub url: String,
    pub iv: [u8; 16],
}

/// One track's pieces in play order.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Media {
    /// Played before the pieces (HLS `EXT-X-MAP`, DASH initialization).
    pub init: Option<Piece>,
    pub pieces: Vec<Piece>,
    pub ended: bool,
    /// Pieces are fragmented MP4 (init section plus fragments make a valid .mp4).
    pub fmp4: bool,
    pub seconds: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Variant {
    pub url: String,
    pub bandwidth: u64,
    pub height: u32,
    pub codecs: String,
    pub audio_group: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Rendition {
    pub group: String,
    pub name: String,
    pub url: Option<String>,
    pub default: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Hls {
    Master { variants: Vec<Variant>, audio: Vec<Rendition> },
    Media(Media),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct DashRep {
    pub id: String,
    pub audio: bool,
    pub bandwidth: u64,
    pub height: u32,
    pub media: Media,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Dash {
    pub reps: Vec<DashRep>,
    pub seconds: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Loaded {
    Hls(Hls),
    Dash(Dash),
}

/// A choice offered in the New download dialog.
#[derive(Clone, Debug, PartialEq)]
pub struct Quality {
    pub choice: StreamChoice,
    /// "1080p", "720p", "Audio only".
    pub label: String,
    /// From the bitrate and the length: "about".
    pub est_bytes: Option<u64>,
    /// The video's sound is a separate track, which needs joining (the video pack's ffmpeg), so
    /// without it the file has no sound.
    pub no_sound: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct StreamInfo {
    pub seconds: f64,
    pub qualities: Vec<Quality>,
    pub dash: bool,
}

// HLS

pub(crate) fn attr_list(s: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let (mut key, mut val) = (String::new(), String::new());
    let (mut in_key, mut quoted) = (true, false);
    let mut push = |key: &mut String, val: &mut String| {
        if !key.trim().is_empty() {
            out.push((key.trim().to_ascii_uppercase(), val.trim().trim_matches('"').to_string()));
        }
        key.clear();
        val.clear();
    };
    for c in s.chars() {
        match c {
            '=' if in_key => in_key = false,
            '"' => {
                quoted = !quoted;
                if !in_key {
                    val.push(c);
                }
            }
            ',' if !quoted => {
                push(&mut key, &mut val);
                in_key = true;
            }
            _ if in_key => key.push(c),
            _ => val.push(c),
        }
    }
    push(&mut key, &mut val);
    out
}

fn attr<'a>(list: &'a [(String, String)], key: &str) -> Option<&'a str> {
    list.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
}

fn join(base: &Url, link: &str) -> Result<String> {
    Ok(base.join(link.trim()).with_context(|| format!("bad link in the playlist: {link}"))?.to_string())
}

fn parse_iv(s: &str) -> Option<[u8; 16]> {
    let hex = s.trim().trim_start_matches("0x").trim_start_matches("0X");
    if hex.is_empty() || hex.len() > 32 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let padded = format!("{hex:0>32}");
    let mut iv = [0u8; 16];
    for (i, b) in iv.iter_mut().enumerate() {
        *b = u8::from_str_radix(&padded[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(iv)
}

fn parse_range(s: &str, last_end: Option<u64>) -> Option<(u64, u64)> {
    let (len, off) = match s.split_once('@') {
        Some((l, o)) => (l.trim().parse::<u64>().ok()?, o.trim().parse::<u64>().ok()?),
        None => (s.trim().parse::<u64>().ok()?, last_end?),
    };
    Some((off, len))
}

pub(crate) fn parse_hls(text: &str, base: &Url) -> Result<Hls> {
    let text = text.trim_start_matches('\u{feff}');
    if !text.trim_start().starts_with("#EXTM3U") {
        bail!("not a stream playlist");
    }
    let lines: Vec<&str> = text.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    if lines.iter().any(|l| l.starts_with("#EXT-X-STREAM-INF")) {
        return parse_hls_master(&lines, base);
    }
    let mut media = Media::default();
    let mut seq: u64 = 0;
    let mut key: Option<(String, Option<[u8; 16]>)> = None;
    let mut pending_range: Option<String> = None;
    let mut seconds_next = 0.0;
    let mut last_end: HashMap<String, u64> = HashMap::new();
    // Media pieces so far (init sections that change partway are pieces too, but don't count).
    let mut segments: u64 = 0;
    let mut map: Option<Piece> = None;
    for line in &lines {
        if let Some(v) = line.strip_prefix("#EXT-X-MEDIA-SEQUENCE:") {
            seq = v.trim().parse().unwrap_or(0);
        } else if line.starts_with("#EXT-X-ENDLIST") {
            media.ended = true;
        } else if let Some(v) = line.strip_prefix("#EXT-X-PLAYLIST-TYPE:") {
            if v.trim().eq_ignore_ascii_case("VOD") {
                media.ended = true;
            }
        } else if let Some(v) = line.strip_prefix("#EXTINF:") {
            seconds_next = v.split(',').next().and_then(|d| d.trim().parse().ok()).unwrap_or(0.0);
        } else if let Some(v) = line.strip_prefix("#EXT-X-BYTERANGE:") {
            pending_range = Some(v.trim().to_string());
        } else if let Some(v) = line.strip_prefix("#EXT-X-KEY:") {
            let a = attr_list(v);
            let method = attr(&a, "METHOD").unwrap_or("NONE").to_ascii_uppercase();
            let format = attr(&a, "KEYFORMAT").unwrap_or("identity");
            match method.as_str() {
                "NONE" => key = None,
                "AES-128" if format.eq_ignore_ascii_case("identity") => {
                    let uri = attr(&a, "URI").ok_or_else(|| anyhow!("the stream's key has no link"))?;
                    key = Some((join(base, uri)?, attr(&a, "IV").and_then(parse_iv)));
                }
                _ => bail!(DRM),
            }
        } else if let Some(v) = line.strip_prefix("#EXT-X-MAP:") {
            let a = attr_list(v);
            let uri = attr(&a, "URI").ok_or_else(|| anyhow!("the stream's init section has no link"))?;
            let url = join(base, uri)?;
            let range = attr(&a, "BYTERANGE").and_then(|r| parse_range(r, None));
            let piece = Piece { url, range, key: None, seconds: 0.0 };
            if map.as_ref() != Some(&piece) {
                // The first goes before everything; a later one goes where it takes over.
                if media.pieces.is_empty() {
                    media.init = Some(piece.clone());
                } else {
                    media.pieces.push(piece.clone());
                }
                map = Some(piece);
            }
            media.fmp4 = true;
        } else if line.starts_with('#') {
            continue;
        } else {
            let url = join(base, line)?;
            let range = pending_range.take().and_then(|r| parse_range(&r, last_end.get(&url).copied()));
            if let Some((off, len)) = range {
                last_end.insert(url.clone(), off + len);
            }
            let index = segments;
            segments += 1;
            let key = key.as_ref().map(|(k, iv)| KeyRef {
                url: k.clone(),
                iv: iv.unwrap_or_else(|| ((seq + index) as u128).to_be_bytes()),
            });
            media.seconds += seconds_next;
            media.pieces.push(Piece { url, range, key, seconds: seconds_next });
            seconds_next = 0.0;
        }
    }
    if media.pieces.is_empty() {
        bail!("the playlist has no pieces");
    }
    if !media.fmp4 {
        media.fmp4 = media.pieces.iter().all(|p| {
            let path = p.url.split(['?', '#']).next().unwrap_or("").to_ascii_lowercase();
            [".m4s", ".mp4", ".cmfv", ".cmfa", ".m4a", ".m4v"].iter().any(|e| path.ends_with(e))
        });
    }
    Ok(Hls::Media(media))
}

fn parse_hls_master(lines: &[&str], base: &Url) -> Result<Hls> {
    let (mut variants, mut audio) = (Vec::new(), Vec::new());
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        if let Some(v) = line.strip_prefix("#EXT-X-STREAM-INF:") {
            let a = attr_list(v);
            if let Some(next) = lines[i + 1..].iter().find(|l| !l.starts_with('#')) {
                let height = attr(&a, "RESOLUTION").and_then(|r| r.split(['x', 'X']).nth(1)).and_then(|h| h.parse().ok()).unwrap_or(0);
                variants.push(Variant {
                    url: join(base, next)?,
                    bandwidth: attr(&a, "AVERAGE-BANDWIDTH").or(attr(&a, "BANDWIDTH")).and_then(|b| b.parse().ok()).unwrap_or(0),
                    height,
                    codecs: attr(&a, "CODECS").unwrap_or("").to_string(),
                    audio_group: attr(&a, "AUDIO").map(String::from),
                });
            }
        } else if let Some(v) = line.strip_prefix("#EXT-X-MEDIA:") {
            let a = attr_list(v);
            if attr(&a, "TYPE").is_some_and(|t| t.eq_ignore_ascii_case("AUDIO")) {
                audio.push(Rendition {
                    group: attr(&a, "GROUP-ID").unwrap_or("").to_string(),
                    name: attr(&a, "NAME").unwrap_or("").to_string(),
                    url: attr(&a, "URI").and_then(|u| join(base, u).ok()),
                    default: attr(&a, "DEFAULT").is_some_and(|d| d.eq_ignore_ascii_case("YES")),
                });
            }
        }
        i += 1;
    }
    if variants.is_empty() {
        bail!("the playlist lists no qualities");
    }
    variants.sort_by(|a, b| b.bandwidth.cmp(&a.bandwidth));
    Ok(Hls::Master { variants, audio })
}

// DASH

#[derive(Default)]
struct Node {
    name: String,
    attrs: Vec<(String, String)>,
    kids: Vec<Node>,
    text: String,
}

impl Node {
    fn get(&self, key: &str) -> Option<&str> {
        self.attrs.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
    }
    fn kid(&self, name: &str) -> Option<&Node> {
        self.kids.iter().find(|k| k.name == name)
    }
    fn kids_named<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Node> {
        self.kids.iter().filter(move |k| k.name == name)
    }
}

fn parse_xml(text: &str) -> Result<Node> {
    use quick_xml::events::{BytesStart, Event as X};
    fn node(e: &BytesStart) -> Node {
        let mut n = Node { name: String::from_utf8_lossy(e.local_name().as_ref()).into_owned(), ..Default::default() };
        for a in e.attributes().flatten() {
            let key = String::from_utf8_lossy(a.key.local_name().as_ref()).into_owned();
            if let Ok(v) = a.normalized_value(quick_xml::XmlVersion::Implicit1_0) {
                n.attrs.push((key, v.into_owned()));
            }
        }
        n
    }
    let mut reader = quick_xml::Reader::from_str(text);
    let mut stack: Vec<Node> = vec![Node::default()];
    loop {
        match reader.read_event().map_err(|e| anyhow!("not a readable manifest: {e}"))? {
            X::Start(e) => stack.push(node(&e)),
            X::Empty(e) => {
                let n = node(&e);
                stack.last_mut().unwrap().kids.push(n);
            }
            X::End(_) => {
                if stack.len() > 1 {
                    let n = stack.pop().unwrap();
                    stack.last_mut().unwrap().kids.push(n);
                }
            }
            X::Text(t) => {
                if let Ok(s) = t.decode() {
                    stack.last_mut().unwrap().text.push_str(&s);
                }
            }
            // "&amp;" and "&#38;" come on their own, between the pieces of text around them.
            X::GeneralRef(r) => {
                let text = &mut stack.last_mut().unwrap().text;
                if let Ok(Some(c)) = r.resolve_char_ref() {
                    text.push(c);
                } else if let Some(s) = r.decode().ok().and_then(|name| quick_xml::escape::resolve_predefined_entity(&name)) {
                    text.push_str(s);
                }
            }
            X::Eof => break,
            _ => {}
        }
    }
    let mut root = stack.swap_remove(0);
    if root.kids.is_empty() {
        bail!("not a readable manifest");
    }
    Ok(root.kids.swap_remove(0))
}

/// "PT1H2M3.5S" → seconds.
pub(crate) fn iso_seconds(s: &str) -> Option<f64> {
    let t = s.trim().strip_prefix('P')?;
    let (date, time) = t.split_once('T').unwrap_or((t, ""));
    let mut total = 0.0;
    let num = |part: &str, unit: char| -> f64 {
        part.split(|c: char| c.is_ascii_alphabetic())
            .zip(part.chars().filter(|c| c.is_ascii_alphabetic()))
            .find(|(_, u)| *u == unit)
            .and_then(|(n, _)| n.parse().ok())
            .unwrap_or(0.0)
    };
    total += num(date, 'D') * 86400.0;
    total += num(time, 'H') * 3600.0 + num(time, 'M') * 60.0 + num(time, 'S');
    Some(total)
}

/// `$Number$`, `$Time$`, `$Bandwidth$`, `$RepresentationID$` (with `%05d` widths) in a template.
pub(crate) fn fill_template(t: &str, id: &str, bandwidth: u64, number: u64, time: u64) -> String {
    let mut out = String::new();
    let mut parts = t.split('$');
    if let Some(first) = parts.next() {
        out.push_str(first);
    }
    let mut open = true;
    for p in parts {
        if open {
            let (name, fmt) = p.split_once('%').map(|(n, f)| (n, Some(f))).unwrap_or((p, None));
            let value = match name {
                "" => Some("$".to_string()),
                "RepresentationID" => Some(id.to_string()),
                "Number" => Some(number.to_string()),
                "Bandwidth" => Some(bandwidth.to_string()),
                "Time" => Some(time.to_string()),
                _ => None,
            };
            match value {
                Some(v) => {
                    let width = fmt.and_then(|f| f.trim_start_matches('0').trim_end_matches('d').parse::<usize>().ok()).unwrap_or(0);
                    out.push_str(&format!("{v:0>width$}"));
                }
                None => {
                    out.push('$');
                    out.push_str(p);
                    out.push('$');
                }
            }
        } else {
            out.push_str(p);
        }
        open = !open;
    }
    out
}

fn base_of(node: &Node, parent: &Url) -> Url {
    node.kid("BaseURL").and_then(|b| parent.join(b.text.trim()).ok()).unwrap_or_else(|| parent.clone())
}

pub(crate) fn parse_mpd(text: &str, base: &Url) -> Result<Dash> {
    let mpd = parse_xml(text)?;
    if mpd.name != "MPD" {
        bail!("not a DASH manifest");
    }
    if mpd.get("type").is_some_and(|t| t.eq_ignore_ascii_case("dynamic")) {
        bail!(LIVE);
    }
    let total = mpd.get("mediaPresentationDuration").and_then(iso_seconds).unwrap_or(0.0);
    let base0 = base_of(&mpd, base);
    let periods: Vec<&Node> = mpd.kids_named("Period").collect();
    if periods.is_empty() {
        bail!("the manifest has no content");
    }
    // How long each period runs: said outright, or up to where the next one starts.
    let start_of = |p: &Node| p.get("start").and_then(iso_seconds);
    let mut at = 0.0;
    let mut all: Vec<Vec<DashRep>> = Vec::new();
    let mut seconds = 0.0;
    let mut protected = false;
    for (i, period) in periods.iter().enumerate() {
        let start = start_of(period).unwrap_or(at);
        let next = periods.get(i + 1).and_then(|p| start_of(p));
        let length = period
            .get("duration")
            .and_then(iso_seconds)
            .filter(|d| *d > 0.0)
            .or_else(|| next.map(|n| n - start))
            .unwrap_or(total - start)
            .max(0.0);
        at = start + length;
        seconds += length;
        let reps = period_reps(period, &base_of(period, &base0), length, &mut protected)?;
        if !reps.is_empty() {
            all.push(reps);
        }
    }
    let mut all = all.into_iter();
    let mut reps = all.next().unwrap_or_default();
    for later in all {
        for rep in &mut reps {
            append_period(rep, &later)?;
        }
    }
    if reps.is_empty() {
        bail!(if protected { DRM } else { "the manifest has no video or audio" });
    }
    Ok(Dash { reps, seconds })
}

const PERIODS: &str = "this stream is made of separate parts that can't be joined into one file";

/// Adds a later period's pieces to a track. Only a period that carries on the same track (the
/// same init section, in pieces) can be joined; anything else is refused rather than cut short.
fn append_period(rep: &mut DashRep, later: &[DashRep]) -> Result<()> {
    let next = later
        .iter()
        .find(|r| r.audio == rep.audio && r.id == rep.id)
        .or_else(|| later.iter().filter(|r| r.audio == rep.audio && r.height == rep.height).min_by_key(|r| r.bandwidth.abs_diff(rep.bandwidth)))
        .ok_or_else(|| anyhow!(PERIODS))?;
    if rep.media.init.is_none() || rep.media.init != next.media.init {
        bail!(PERIODS);
    }
    rep.media.pieces.extend(next.media.pieces.iter().cloned());
    rep.media.seconds += next.media.seconds;
    Ok(())
}

fn period_reps(period: &Node, base1: &Url, seconds: f64, protected: &mut bool) -> Result<Vec<DashRep>> {
    let mut reps = Vec::new();
    for set in period.kids_named("AdaptationSet") {
        let set_protected = set.kids_named("ContentProtection").next().is_some();
        let base2 = base_of(set, base1);
        for rep in set.kids_named("Representation") {
            let mime = rep.get("mimeType").or(set.get("mimeType")).unwrap_or("");
            let ctype = set.get("contentType").unwrap_or("");
            let audio = mime.starts_with("audio") || ctype == "audio";
            let video = mime.starts_with("video") || ctype == "video";
            if !audio && !video {
                continue; // subtitles, thumbnails
            }
            if set_protected || rep.kids_named("ContentProtection").next().is_some() {
                *protected = true;
                continue;
            }
            let id = rep.get("id").unwrap_or("0").to_string();
            let bandwidth: u64 = rep.get("bandwidth").and_then(|b| b.parse().ok()).unwrap_or(0);
            let height: u32 = rep.get("height").or(set.get("height")).and_then(|h| h.parse().ok()).unwrap_or(0);
            let rep_base = base_of(rep, &base2);
            let mut media = dash_media(rep, set, period, &rep_base, &id, bandwidth, seconds)?;
            media.fmp4 = true;
            reps.push(DashRep { id, audio, bandwidth, height, media });
        }
    }
    Ok(reps)
}

fn dash_media(rep: &Node, set: &Node, period: &Node, base: &Url, id: &str, bandwidth: u64, seconds: f64) -> Result<Media> {
    let mut media = Media { ended: true, seconds, ..Default::default() };
    let template = rep.kid("SegmentTemplate").or(set.kid("SegmentTemplate")).or(period.kid("SegmentTemplate"));
    if let Some(t) = template {
        let timescale: f64 = t.get("timescale").and_then(|s| s.parse().ok()).filter(|s| *s > 0.0).unwrap_or(1.0);
        let start: u64 = t.get("startNumber").and_then(|s| s.parse().ok()).unwrap_or(1);
        let media_t = t.get("media").ok_or_else(|| anyhow!("the manifest's segment template has no media link"))?;
        if let Some(init) = t.get("initialization") {
            let url = base.join(&fill_template(init, id, bandwidth, 0, 0))?.to_string();
            media.init = Some(Piece { url, range: None, key: None, seconds: 0.0 });
        }
        let mut number = start;
        if let Some(tl) = t.kid("SegmentTimeline") {
            let mut time: u64 = 0;
            for s in tl.kids_named("S") {
                if let Some(v) = s.get("t").and_then(|v| v.parse().ok()) {
                    time = v;
                }
                let d: u64 = s.get("d").and_then(|v| v.parse().ok()).unwrap_or(0);
                if d == 0 {
                    continue;
                }
                let repeat: i64 = s.get("r").and_then(|v| v.parse().ok()).unwrap_or(0);
                let count = if repeat < 0 {
                    // Repeats to the end of the period.
                    let left = (seconds * timescale) as i64 - time as i64;
                    (left / d as i64).max(1) as u64
                } else {
                    repeat as u64 + 1
                };
                for _ in 0..count.min(200_000) {
                    let url = base.join(&fill_template(media_t, id, bandwidth, number, time))?.to_string();
                    media.pieces.push(Piece { url, range: None, key: None, seconds: d as f64 / timescale });
                    number += 1;
                    time += d;
                }
            }
        } else {
            let d: f64 = t.get("duration").and_then(|v| v.parse().ok()).unwrap_or(0.0);
            if d <= 0.0 || seconds <= 0.0 {
                bail!("the manifest doesn't say how long its segments are");
            }
            let each = d / timescale;
            let count = (seconds / each).ceil() as u64;
            for _ in 0..count.min(200_000) {
                let url = base.join(&fill_template(media_t, id, bandwidth, number, number.saturating_sub(start) * d as u64))?.to_string();
                media.pieces.push(Piece { url, range: None, key: None, seconds: each });
                number += 1;
            }
        }
    } else if let Some(list) = rep.kid("SegmentList").or(set.kid("SegmentList")).or(period.kid("SegmentList")) {
        if let Some(init) = list.kid("Initialization").and_then(|i| i.get("sourceURL")) {
            media.init = Some(Piece { url: base.join(init)?.to_string(), range: None, key: None, seconds: 0.0 });
        }
        let each = list.get("duration").and_then(|d| d.parse::<f64>().ok()).unwrap_or(0.0)
            / list.get("timescale").and_then(|d| d.parse::<f64>().ok()).filter(|s| *s > 0.0).unwrap_or(1.0);
        for s in list.kids_named("SegmentURL") {
            let url = base.join(s.get("media").unwrap_or(""))?.to_string();
            let range = s.get("mediaRange").and_then(|r| {
                let (a, b) = r.split_once('-')?;
                let (a, b): (u64, u64) = (a.parse().ok()?, b.parse().ok()?);
                Some((a, b + 1 - a))
            });
            media.pieces.push(Piece { url, range, key: None, seconds: each });
        }
    } else {
        // SegmentBase or nothing: the BaseURL is one whole file (a complete MP4).
        media.pieces.push(Piece { url: base.to_string(), range: None, key: None, seconds });
    }
    if media.pieces.is_empty() {
        bail!("the manifest lists no segments");
    }
    Ok(media)
}

// Choosing

fn has_video_codec(codecs: &str) -> bool {
    codecs.split(',').any(|c| {
        let c = c.trim().to_ascii_lowercase();
        ["avc", "hvc", "hev", "vp0", "vp9", "av01", "dvh", "mp4v"].iter().any(|p| c.starts_with(p))
    })
}

/// What a master playlist or manifest lets you pick, best first.
pub(crate) fn qualities(loaded: &Loaded, seconds: f64) -> Vec<Quality> {
    let est = |bw: u64| (bw > 0 && seconds > 0.0).then(|| (bw as f64 * seconds / 8.0) as u64);
    let mut out: Vec<Quality> = Vec::new();
    let mut heights: Vec<(u32, u64, bool)> = Vec::new(); // (height, bandwidth, no_sound)
    let mut audio: Option<u64> = None;
    match loaded {
        Loaded::Hls(Hls::Master { variants, audio: renditions }) => {
            for v in variants {
                let separate = v.audio_group.as_ref().is_some_and(|g| renditions.iter().any(|r| &r.group == g && r.url.is_some()));
                if v.height > 0 || has_video_codec(&v.codecs) {
                    heights.push((v.height, v.bandwidth, separate));
                } else {
                    audio = Some(audio.map_or(v.bandwidth, |a: u64| a.min(v.bandwidth)));
                }
            }
            if renditions.iter().any(|r| r.url.is_some()) {
                audio.get_or_insert(128_000);
            }
        }
        Loaded::Hls(Hls::Media(_)) => {}
        Loaded::Dash(d) => {
            let best_audio = d.reps.iter().filter(|r| r.audio).map(|r| r.bandwidth).max();
            for r in d.reps.iter().filter(|r| !r.audio) {
                heights.push((r.height, r.bandwidth, best_audio.is_some()));
            }
            audio = best_audio;
        }
    }
    let audio_bw = audio.unwrap_or(0);
    let mut seen = std::collections::HashSet::new();
    heights.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.cmp(&a.1)));
    for (i, (h, bw, no_sound)) in heights.iter().enumerate() {
        if *h > 0 && !seen.insert(*h) {
            continue;
        }
        let choice = if i == 0 { StreamChoice::Best } else if *h > 0 { StreamChoice::Height(*h) } else { StreamChoice::Best };
        let label = if *h > 0 { format!("{h}p") } else { format!("{:.1} Mbit/s", *bw as f64 / 1e6) };
        // With the sound joined later, the estimate counts both.
        out.push(Quality { choice, label, est_bytes: est(*bw), no_sound: *no_sound });
        let _ = audio_bw;
    }
    if audio.is_some() {
        out.push(Quality { choice: StreamChoice::AudioOnly, label: "Audio only".into(), est_bytes: est(audio_bw), no_sound: false });
    }
    out
}

/// What `run` downloads: the track's pieces, and whether it lacks sound (a separate audio
/// track would need joining).
pub(crate) enum Picked {
    Url(String),
    Rep(usize),
}

pub(crate) fn pick(loaded: &Loaded, choice: StreamChoice) -> Result<Picked> {
    match loaded {
        Loaded::Hls(Hls::Media(_)) => bail!("internal: a media playlist has nothing to choose"),
        Loaded::Hls(Hls::Master { variants, audio }) => match choice {
            StreamChoice::AudioOnly => {
                let r = audio.iter().filter(|r| r.url.is_some()).find(|r| r.default).or_else(|| audio.iter().find(|r| r.url.is_some()));
                if let Some(u) = r.and_then(|r| r.url.clone()) {
                    return Ok(Picked::Url(u));
                }
                variants
                    .iter()
                    .filter(|v| v.height == 0 && !has_video_codec(&v.codecs))
                    .min_by_key(|v| v.bandwidth)
                    .map(|v| Picked::Url(v.url.clone()))
                    .ok_or_else(|| anyhow!("this stream has no audio-only version"))
            }
            StreamChoice::Best => variants.first().map(|v| Picked::Url(v.url.clone())).ok_or_else(|| anyhow!("no qualities")),
            StreamChoice::Height(h) => {
                let within = variants.iter().filter(|v| v.height > 0 && v.height <= h).max_by_key(|v| (v.height, v.bandwidth));
                let any = variants.iter().filter(|v| v.height > 0).min_by_key(|v| (v.height, std::cmp::Reverse(v.bandwidth)));
                within.or(any).or(variants.first()).map(|v| Picked::Url(v.url.clone())).ok_or_else(|| anyhow!("no qualities"))
            }
        },
        Loaded::Dash(d) => {
            let video: Vec<(usize, &DashRep)> = d.reps.iter().enumerate().filter(|(_, r)| !r.audio).collect();
            let audio: Vec<(usize, &DashRep)> = d.reps.iter().enumerate().filter(|(_, r)| r.audio).collect();
            let best = |v: &[(usize, &DashRep)]| v.iter().max_by_key(|(_, r)| (r.height, r.bandwidth)).map(|(i, _)| *i);
            match choice {
                StreamChoice::AudioOnly => best(&audio).map(Picked::Rep).ok_or_else(|| anyhow!("this stream has no audio-only version")),
                StreamChoice::Best => best(&video).or_else(|| best(&audio)).map(Picked::Rep).ok_or_else(|| anyhow!("no qualities")),
                StreamChoice::Height(h) => {
                    let within: Vec<_> = video.iter().filter(|(_, r)| r.height <= h).cloned().collect();
                    let pool = if within.is_empty() { &video } else { &within };
                    best(pool).or_else(|| best(&audio)).map(Picked::Rep).ok_or_else(|| anyhow!("no qualities"))
                }
            }
        }
    }
}

// Fetching

async fn fetch_text(inner: &Inner, url: &str, headers: &Headers, token: &CancellationToken) -> Result<String> {
    let resp = tokio::select! {
        r = with_headers(inner.client.get(url), headers, url).send() => r.context("connection failed")?,
        _ = token.cancelled() => bail!("cancelled"),
    };
    if !resp.status().is_success() {
        bail!("server responded {}", resp.status());
    }
    let mut out = Vec::new();
    let mut stream = resp.bytes_stream();
    while let Some(chunk) = tokio::select! { c = stream.next() => c, _ = token.cancelled() => bail!("cancelled") } {
        out.extend_from_slice(&chunk.context("connection lost")?);
        if out.len() > MAX_PLAYLIST {
            bail!("the playlist is too large");
        }
    }
    Ok(String::from_utf8_lossy(&out).into_owned())
}

/// Reads a playlist or manifest: HLS or DASH, told apart by what it says.
pub(crate) async fn load(inner: &Inner, url: &str, headers: &Headers, token: &CancellationToken) -> Result<(Loaded, Url)> {
    let text = fetch_text(inner, url, headers, token).await?;
    let base = Url::parse(url).context("bad playlist link")?;
    let head = text.trim_start_matches('\u{feff}').trim_start();
    let loaded = if head.starts_with("#EXTM3U") {
        Loaded::Hls(parse_hls(&text, &base)?)
    } else if head.starts_with('<') {
        Loaded::Dash(parse_mpd(&text, &base)?)
    } else {
        bail!("this link isn't a stream playlist");
    };
    Ok((loaded, base))
}

/// The pieces of the chosen track, loaded.
pub(crate) async fn load_media(inner: &Inner, source: &str, choice: StreamChoice, headers: &Headers, token: &CancellationToken) -> Result<(Media, bool)> {
    let (loaded, _) = load(inner, source, headers, token).await?;
    let audio_only = choice == StreamChoice::AudioOnly;
    let media = match &loaded {
        Loaded::Hls(Hls::Media(m)) => m.clone(),
        Loaded::Hls(Hls::Master { .. }) => match pick(&loaded, choice)? {
            Picked::Url(u) => match load(inner, &u, headers, token).await?.0 {
                Loaded::Hls(Hls::Media(m)) => m,
                _ => bail!("the quality's playlist isn't a list of pieces"),
            },
            Picked::Rep(_) => unreachable!(),
        },
        Loaded::Dash(d) => match pick(&loaded, choice)? {
            Picked::Rep(i) => d.reps[i].media.clone(),
            Picked::Url(_) => unreachable!(),
        },
    };
    if !media.ended {
        bail!(LIVE);
    }
    Ok((media, audio_only))
}

/// For the New download dialog: what's in the playlist at `url`.
pub async fn inspect(client_inner: &Engine, url: &str, headers: &Headers) -> Result<StreamInfo> {
    let inner = &client_inner.0;
    let token = CancellationToken::new();
    let (loaded, _) = load(inner, url, headers, &token).await?;
    let (seconds, dash) = match &loaded {
        Loaded::Dash(d) => (d.seconds, true),
        Loaded::Hls(Hls::Media(m)) => (m.seconds, false),
        Loaded::Hls(Hls::Master { variants, .. }) => {
            // The length is in a quality's own playlist.
            let first = variants.first().map(|v| v.url.clone());
            let m = match first {
                Some(u) => load(inner, &u, headers, &token).await.ok(),
                None => None,
            };
            match m {
                Some((Loaded::Hls(Hls::Media(m)), _)) => {
                    if !m.ended {
                        bail!(LIVE);
                    }
                    (m.seconds, false)
                }
                _ => (0.0, false),
            }
        }
    };
    if let Loaded::Hls(Hls::Media(m)) = &loaded {
        if !m.ended {
            bail!(LIVE);
        }
    }
    let mut q = qualities(&loaded, seconds);
    // With ffmpeg from the video pack, a separate sound track is joined, so no quality lacks sound.
    if joiner(inner).is_some() {
        for quality in &mut q {
            quality.no_sound = false;
        }
    }
    Ok(StreamInfo { seconds, qualities: q, dash })
}

fn decrypt(data: &[u8], key: &[u8; 16], iv: &[u8; 16]) -> Result<Vec<u8>> {
    cbc::Decryptor::<aes::Aes128>::new(key.into(), iv.into())
        .decrypt_padded_vec_mut::<Pkcs7>(data)
        .map_err(|_| anyhow!("a piece of the stream could not be decrypted"))
}

/// One piece's bytes (decrypted), with retries. Counts and limits what arrives like any download.
async fn fetch_piece(
    inner: &Inner,
    item: &Item,
    token: &CancellationToken,
    piece: &Piece,
    keys: &HashMap<String, [u8; 16]>,
    headers: &Headers,
    retries: u32,
) -> Result<Vec<u8>> {
    let queue_limit = inner.queue_limiter(item);
    let mut attempt = 0u32;
    loop {
        // How long a busy server said to wait.
        let mut asked = None;
        let res: Result<Vec<u8>> = async {
            let mut req = with_headers(inner.parts.get(&piece.url), headers, &piece.url);
            if let Some((off, len)) = piece.range {
                req = req.header(RANGE, format!("bytes={}-{}", off, off + len.max(1) - 1));
            }
            let resp = tokio::select! {
                r = req.send() => r.context("connection failed")?,
                _ = token.cancelled() => bail!("cancelled"),
            };
            let status = resp.status();
            if !status.is_success() {
                if status.is_client_error() && status != StatusCode::REQUEST_TIMEOUT && status != StatusCode::TOO_MANY_REQUESTS {
                    bail!("server responded {status} for a piece of the stream (the link may have expired)");
                }
                asked = retry_after(resp.headers());
                bail!("server responded {status}");
            }
            check_range(&resp, piece.range)?;
            let mut data = Vec::with_capacity(resp.content_length().unwrap_or(0).min(64 << 20) as usize);
            let mut stream = resp.bytes_stream();
            loop {
                let next = tokio::select! { c = stream.next() => c, _ = token.cancelled() => bail!("cancelled") };
                let Some(chunk) = next else { break };
                let chunk = chunk.context("connection lost")?;
                for part in chunk.chunks(SLICE) {
                    item.limiter.acquire(part.len(), token).await;
                    if let Some(q) = &queue_limit {
                        q.acquire(part.len(), token).await;
                    }
                    inner.global.acquire(part.len(), token).await;
                    item.counter.fetch_add(part.len() as u64, Relaxed);
                    data.extend_from_slice(part);
                }
            }
            if let Some(k) = &piece.key {
                let key = keys.get(&k.url).ok_or_else(|| anyhow!("the stream's key is missing"))?;
                data = decrypt(&data, key, &k.iv)?;
            }
            Ok(data)
        }
        .await;
        match res {
            Ok(d) => return Ok(d),
            Err(e) => {
                if token.is_cancelled() {
                    bail!("cancelled");
                }
                attempt += 1;
                if attempt > retries || is_final_reply(&e) || e.to_string().contains("decrypted") {
                    return Err(e);
                }
                let delay = Duration::from_millis(400 * (1u64 << attempt.min(5))).max(asked.unwrap_or_default());
                tokio::select! {
                    _ = tokio::time::sleep(delay) => {}
                    _ = token.cancelled() => bail!("cancelled"),
                }
            }
        }
    }
}

/// A piece that is a byte range of a larger file must be answered with that range: a server
/// that ignores the request sends the whole file, which would be saved as the piece.
fn check_range(resp: &reqwest::Response, range: Option<(u64, u64)>) -> Result<()> {
    let Some((off, len)) = range else { return Ok(()) };
    let right = if resp.status() == StatusCode::PARTIAL_CONTENT {
        super::content_range(resp.headers()).is_none_or(|(from, _)| from == off)
    } else {
        // The range asked for was the whole file.
        off == 0 && resp.content_length() == Some(len)
    };
    if !right {
        bail!("server sent the wrong part of the file");
    }
    Ok(())
}

/// The extension a finished stream gets: what its pieces are.
fn extension_for(media: &Media, audio_only: bool) -> &'static str {
    match (media.fmp4, audio_only) {
        (true, true) => "m4a",
        (true, false) => "mp4",
        (false, _) => "ts",
    }
}

/// Downloads the stream of this record into its file (called by `download`).
pub(super) async fn run(inner: &Arc<Inner>, item: &Arc<Item>, token: &CancellationToken) -> Result<()> {
    let (source, choice, headers, conns, job) = {
        let r = item.rec.lock();
        let job = r.stream.clone().unwrap_or_default();
        let source = if job.source.is_empty() { r.url.clone() } else { job.source.clone() };
        (source, job.choice, r.headers.clone(), r.connections.max(1) as usize, job)
    };
    let max_retries = inner.settings.read().max_retries;
    let (media, audio_only) = load_media(inner, &source, choice, &headers, token).await?;
    // Sound kept in a separate track is joined to the video, when the video pack's ffmpeg is there.
    let ffmpeg = if audio_only { None } else { joiner(inner) };
    let companion = match &ffmpeg {
        Some(_) => load_companion_audio(inner, &source, choice, &headers, token).await.unwrap_or(None),
        None => None,
    };

    // The file name's extension says what's inside.
    {
        let mut r = item.rec.lock();
        let ext = if companion.is_some() { "mp4" } else { extension_for(&media, audio_only) };
        let current = std::path::Path::new(&r.file_name).extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
        if matches!(current.as_str(), "" | "m3u8" | "m3u" | "mpd" | "php" | "aspx" | "cgi") {
            let stem = std::path::Path::new(&r.file_name).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "stream".into());
            let wanted = util::sanitize_filename(&format!("{stem}.{ext}"));
            let dir = r.save_dir.clone();
            let name = if r.file_name == wanted { wanted } else { util::unique_name(&dir, &wanted, |_| false) };
            r.file_name = name;
        }
        r.resumable = true;
    }
    let path = item.rec.lock().path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).with_context(|| format!("cannot create folder {}", parent.display()))?;
    }

    let resume_for = |media: &Media, at: &std::path::Path| {
        (job.pieces_done > 0 && job.pieces_total as usize == media.pieces.len() && std::fs::metadata(at).map(|m| m.len() >= job.out_len).unwrap_or(false))
            .then_some((job.pieces_done as usize, job.out_len))
    };
    let (Some(audio), Some(ffmpeg)) = (companion, ffmpeg.as_ref()) else {
        let resume = resume_for(&media, &path);
        fetch_track(inner, item, token, &headers, conns, max_retries, Track { media: &media, path: &path, resume, main: true, base: 0, stage: "video" }).await?;
        // `ffmpeg` is only there for a video, with the video pack on.
        let ts = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("ts"));
        if let Some(ffmpeg) = ffmpeg.filter(|_| ts && inner.settings.read().streams_mp4) {
            save_as_mp4(inner, item, &ffmpeg.path, &path, token).await?;
        }
        return Ok(());
    };

    // Two tracks: each goes to a part file beside the final one, and ffmpeg joins them.
    let video_part = sibling(&path, "video.part");
    let audio_part = sibling(&path, "audio.part");
    let have_both = job.stage == "joining" && video_part.is_file() && audio_part.is_file();
    if !have_both {
        // Video done and waiting for its sound: don't fetch it again.
        // (Also what says the sound's counters belong to this video file.)
        let video_done = job.stage == "audio" && job.pieces_total as usize == media.pieces.len() && job.pieces_done == job.pieces_total && video_part.is_file();
        if !video_done {
            let resume = resume_for(&media, &video_part);
            fetch_track(inner, item, token, &headers, conns, max_retries, Track { media: &media, path: &video_part, resume, main: true, base: 0, stage: "video" }).await?;
        }
        let video_len = std::fs::metadata(&video_part).map(|m| m.len()).unwrap_or(0);
        // The sound continues where it stopped too.
        let resume = (video_done && job.audio_done > 0 && job.audio_total as usize == audio.pieces.len() && std::fs::metadata(&audio_part).is_ok_and(|m| m.len() >= job.audio_len))
            .then_some((job.audio_done as usize, job.audio_len));
        fetch_track(inner, item, token, &headers, conns, max_retries, Track { media: &audio, path: &audio_part, resume, main: false, base: video_len, stage: "audio" }).await?;
    }
    if let Some(s) = item.rec.lock().stream.as_mut() {
        s.stage = "joining".into();
    }
    item.touch();
    inner.mark_dirty();
    inner.repaint();
    join_tracks(&ffmpeg.path, &video_part, &audio_part, &path, token).await?;
    let _ = std::fs::remove_file(&video_part);
    let _ = std::fs::remove_file(&audio_part);
    let len = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
    let mut r = item.rec.lock();
    r.segments = vec![Segment { start: 0, end: len, downloaded: len }];
    r.total_size = Some(len);
    if let Some(s) = r.stream.as_mut() {
        s.stage.clear();
    }
    Ok(())
}

/// The ffmpeg that joins a stream's separate tracks: only with the video pack turned on.
fn joiner(inner: &Inner) -> Option<tools::Found> {
    let s = inner.settings.read();
    if s.video_pack {
        tools::locate(tools::Tool::Ffmpeg, &s.ffmpeg_path)
    } else {
        None
    }
}

/// A name beside `path` with `suffix` added ("clip.mp4" → "clip.mp4.video.part").
pub(super) fn sibling(path: &std::path::Path, suffix: &str) -> PathBuf {
    let mut name = path.file_name().map(|n| n.to_os_string()).unwrap_or_default();
    name.push(".");
    name.push(suffix);
    path.with_file_name(name)
}

/// One track of a download: its pieces, the file they go to, and where to continue from.
struct Track<'a> {
    media: &'a Media,
    path: &'a std::path::Path,
    /// (pieces already in the file, its length) when the file is still there.
    resume: Option<(usize, u64)>,
    /// The track the record's piece count follows (the video, or the only one).
    main: bool,
    /// Bytes of tracks fetched before this one, so the bar only moves forward.
    base: u64,
    stage: &'static str,
}

/// The separate sound track that goes with the picked video quality, if it has one.
async fn load_companion_audio(inner: &Inner, source: &str, choice: StreamChoice, headers: &Headers, token: &CancellationToken) -> Result<Option<Media>> {
    let (loaded, _) = load(inner, source, headers, token).await?;
    match &loaded {
        Loaded::Hls(Hls::Master { variants, audio }) => {
            let Picked::Url(u) = pick(&loaded, choice)? else { return Ok(None) };
            let Some(group) = variants.iter().find(|v| v.url == u).and_then(|v| v.audio_group.clone()) else { return Ok(None) };
            let mine = || audio.iter().filter(|r| r.group == group && r.url.is_some());
            let Some(url) = mine().find(|r| r.default).or_else(|| mine().next()).and_then(|r| r.url.clone()) else { return Ok(None) };
            match load(inner, &url, headers, token).await?.0 {
                Loaded::Hls(Hls::Media(m)) if m.ended => Ok(Some(m)),
                _ => Ok(None),
            }
        }
        Loaded::Dash(d) => {
            if matches!(pick(&loaded, choice)?, Picked::Rep(i) if d.reps[i].audio) {
                return Ok(None);
            }
            Ok(d.reps.iter().filter(|r| r.audio).max_by_key(|r| r.bandwidth).map(|r| r.media.clone()))
        }
        _ => Ok(None),
    }
}

/// Turns a finished `.ts` into an `.mp4` beside it, without re-encoding. The `.ts` goes only once
/// the `.mp4` is whole; when ffmpeg can't do it, the `.ts` stays and the log says why.
async fn save_as_mp4(inner: &Inner, item: &Item, ffmpeg: &std::path::Path, ts: &std::path::Path, token: &CancellationToken) -> Result<()> {
    if let Some(s) = item.rec.lock().stream.as_mut() {
        s.stage = "remuxing".into();
    }
    item.touch();
    inner.mark_dirty();
    inner.repaint();
    let part = sibling(ts, "mp4.part");
    let mut cmd = std::process::Command::new(ffmpeg);
    cmd.args(["-y", "-nostdin", "-loglevel", "error", "-i"]).arg(ts).args(["-c", "copy", "-movflags", "+faststart", "-f", "mp4"]).arg(&part);
    let mut failed = run_ffmpeg(cmd, token).await.err().map(|e| e.to_string());
    if token.is_cancelled() {
        let _ = std::fs::remove_file(&part);
        bail!("cancelled");
    }
    if failed.is_none() {
        let dir = ts.parent().unwrap_or_else(|| std::path::Path::new("."));
        let stem = ts.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "stream".into());
        let name = util::unique_name(dir, &format!("{stem}.mp4"), |_| false);
        match util::move_no_replace(&part, &dir.join(&name)) {
            Ok(()) => {
                let _ = std::fs::remove_file(ts);
                let len = std::fs::metadata(dir.join(&name)).map(|m| m.len()).unwrap_or(0);
                let mut r = item.rec.lock();
                r.file_name = name;
                r.segments = vec![Segment { start: 0, end: len, downloaded: len }];
                r.total_size = Some(len);
            }
            Err(e) => failed = Some(e.to_string()),
        }
    }
    match failed {
        None => item.log(LogEntry::Mp4Saved),
        Some(why) => {
            let _ = std::fs::remove_file(&part);
            item.log(LogEntry::Mp4Kept(why));
        }
    }
    if let Some(s) = item.rec.lock().stream.as_mut() {
        s.stage.clear();
    }
    Ok(())
}

/// Joins a video file and a sound file into one, without re-encoding.
async fn join_tracks(ffmpeg: &std::path::Path, video: &std::path::Path, audio: &std::path::Path, out: &std::path::Path, token: &CancellationToken) -> Result<()> {
    let mut cmd = std::process::Command::new(ffmpeg);
    cmd.args(["-y", "-nostdin", "-loglevel", "error", "-i"]).arg(video).arg("-i").arg(audio).args(["-c", "copy"]).arg(out);
    run_ffmpeg(cmd, token).await.map_err(|e| anyhow::anyhow!("joining the video and sound failed: {e}"))
}

/// Runs ffmpeg to its end (or stops it with the download); the error is its last line.
async fn run_ffmpeg(mut cmd: std::process::Command, token: &CancellationToken) -> Result<()> {
    cmd.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::piped());
    tools::no_window(&mut cmd);
    let mut child = cmd.spawn().context("cannot start ffmpeg")?;
    crate::win32::end_with_us(&child);
    let stderr = child.stderr.take();
    let reader = std::thread::spawn(move || {
        let mut s = String::new();
        if let Some(mut e) = stderr {
            let _ = std::io::Read::read_to_string(&mut e, &mut s);
        }
        s
    });
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break s,
            Ok(None) => {}
            Err(e) => bail!("ffmpeg stopped unexpectedly: {e}"),
        }
        tokio::select! {
            _ = tokio::time::sleep(Duration::from_millis(100)) => {}
            _ = token.cancelled() => {
                let _ = child.kill();
                let _ = child.wait();
                bail!("cancelled");
            }
        }
    };
    let text = reader.join().unwrap_or_default();
    if !status.success() {
        let why = text.lines().rev().map(str::trim).find(|l| !l.is_empty()).unwrap_or("ffmpeg failed");
        bail!("{why}");
    }
    Ok(())
}

/// Fetches one track's pieces into its file, in order, continuing where it stopped when it can.
async fn fetch_track(inner: &Arc<Inner>, item: &Arc<Item>, token: &CancellationToken, headers: &Headers, conns: usize, max_retries: u32, t: Track<'_>) -> Result<()> {
    let Track { media, path, resume: resume_from, main, base, stage } = t;
    let headers = headers.clone();
    let path = path.to_path_buf();
    let path = &path;

    // Keys first (usually one), so the pieces can be decrypted as they arrive.
    let mut keys: HashMap<String, [u8; 16]> = HashMap::new();
    for url in media.pieces.iter().filter_map(|p| p.key.as_ref()).map(|k| k.url.clone()).collect::<std::collections::BTreeSet<_>>() {
        let resp = tokio::select! {
            r = with_headers(inner.client.get(&url), &headers, &url).send() => r.context("cannot reach the stream's key")?,
            _ = token.cancelled() => bail!("cancelled"),
        };
        if !resp.status().is_success() {
            bail!("server responded {} for the stream's key", resp.status());
        }
        let bytes = resp.bytes().await.context("connection lost")?;
        let key: [u8; 16] = bytes.as_ref().try_into().map_err(|_| anyhow!("the stream's key isn't a plain AES-128 key"))?;
        keys.insert(url, key);
    }
    let keys = Arc::new(keys);

    let total_pieces = media.pieces.len();
    // Continue where it stopped when the file is still there and the playlist is the same.
    let (mut done, mut out_len) = resume_from.unwrap_or((0, 0));
    let file = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)
        .with_context(|| format!("cannot create {}", path.display()))?;
    file.set_len(out_len).context("cannot prepare the file")?;

    {
        let mut r = item.rec.lock();
        let s = r.stream.get_or_insert_with(StreamJob::default);
        if main {
            s.pieces_total = total_pieces as u32;
            s.pieces_done = done as u32;
            s.out_len = out_len;
            (s.audio_done, s.audio_len, s.audio_total) = (0, 0, 0);
        } else {
            (s.audio_done, s.audio_len, s.audio_total) = (done as u32, out_len, total_pieces as u32);
        }
        s.stage = stage.into();
        r.segments = vec![Segment { start: 0, end: (base + out_len).max(1), downloaded: base + out_len }];
        r.total_size = None;
        r.status = Status::Downloading;
    }
    item.touch();
    inner.mark_dirty();
    inner.repaint();

    let write = |data: &[u8], at: u64| -> Result<()> {
        tokio::task::block_in_place(|| util::write_all_at(&file, data, at)).context("disk write failed")
    };

    // One piece and no key: the whole file in one go; write it as it arrives instead of
    // holding it in memory.
    if total_pieces == 1 && media.init.is_none() && media.pieces[0].key.is_none() {
        let piece = &media.pieces[0];
        let mut attempt = 0u32;
        loop {
            let res = direct(inner, item, token, piece, &headers, &file, base).await;
            match res {
                Ok(len) => {
                    let mut r = item.rec.lock();
                    r.segments = vec![Segment { start: 0, end: base + len, downloaded: base + len }];
                    r.total_size = Some(base + len);
                    if let (true, Some(s)) = (main, r.stream.as_mut()) {
                        s.pieces_done = 1;
                        s.out_len = len;
                    }
                    return Ok(());
                }
                Err(e) => {
                    if token.is_cancelled() {
                        bail!("cancelled");
                    }
                    attempt += 1;
                    if attempt > max_retries || is_final_reply(&e) {
                        return Err(e);
                    }
                    let delay = Duration::from_millis(400 * (1u64 << attempt.min(5)));
                    tokio::select! { _ = tokio::time::sleep(delay) => {}, _ = token.cancelled() => bail!("cancelled") }
                }
            }
        }
    }

    // The init section goes first.
    if done == 0 {
        if let Some(init) = &media.init {
            let data = fetch_piece(inner, item, token, init, &keys, &headers, max_retries).await?;
            write(&data, 0)?;
            out_len = data.len() as u64;
        }
    }
    let pieces: Arc<Vec<Piece>> = Arc::new(media.pieces.clone());
    let window = conns.clamp(1, 16);
    // Pieces are written in order, but a slow one doesn't stop the others: finished pieces
    // wait in memory, up to a window's worth beyond the ones still coming.
    let fetch = |i: usize| {
        let (inner, item, token, keys, headers, pieces) = (inner.clone(), item.clone(), token.clone(), keys.clone(), headers.clone(), pieces.clone());
        async move { (i, fetch_piece(&inner, &item, &token, &pieces[i], &keys, &headers, max_retries).await) }
    };
    let mut coming = futures_util::stream::FuturesUnordered::new();
    let mut waiting: std::collections::BTreeMap<usize, Result<Vec<u8>>> = std::collections::BTreeMap::new();
    let mut ask = done;
    while done < total_pieces {
        while coming.len() < window && ask < total_pieces && ask < done + window * 2 {
            coming.push(fetch(ask));
            ask += 1;
        }
        let next = tokio::select! { n = coming.next() => n, _ = token.cancelled() => bail!("cancelled") };
        let Some((i, res)) = next else { break };
        waiting.insert(i, res);
        // A failed piece counts when its turn comes, so everything before it is kept.
        while let Some(res) = waiting.remove(&done) {
            let data = res?;
            write(&data, out_len)?;
            out_len += data.len() as u64;
            done += 1;
            let est = (out_len as f64 * total_pieces as f64 / done as f64) as u64;
            let mut r = item.rec.lock();
            if let Some(s) = r.stream.as_mut() {
                if main {
                    (s.pieces_done, s.out_len) = (done as u32, out_len);
                } else {
                    (s.audio_done, s.audio_len) = (done as u32, out_len);
                }
            }
            let end = if done == total_pieces { out_len } else { est.max(out_len + 1) };
            r.segments = vec![Segment { start: 0, end: base + end, downloaded: base + out_len }];
            r.total_size = Some(base + end);
        }
    }
    drop(coming);
    file.set_len(out_len).context("cannot finish the file")?;
    let mut r = item.rec.lock();
    r.segments = vec![Segment { start: 0, end: base + out_len, downloaded: base + out_len }];
    r.total_size = Some(base + out_len);
    Ok(())
}

/// A single-file stream: written straight to disk as it arrives (`base`: bytes of earlier tracks).
async fn direct(inner: &Inner, item: &Item, token: &CancellationToken, piece: &Piece, headers: &Headers, file: &std::fs::File, base: u64) -> Result<u64> {
    let queue_limit = inner.queue_limiter(item);
    let mut req = with_headers(inner.parts.get(&piece.url), headers, &piece.url);
    if let Some((off, len)) = piece.range {
        req = req.header(RANGE, format!("bytes={}-{}", off, off + len.max(1) - 1));
    }
    let resp = tokio::select! {
        r = req.send() => r.context("connection failed")?,
        _ = token.cancelled() => bail!("cancelled"),
    };
    if !resp.status().is_success() {
        bail!("server responded {}", resp.status());
    }
    check_range(&resp, piece.range)?;
    let total = resp.content_length();
    let mut stream = resp.bytes_stream();
    let mut pos: u64 = 0;
    let mut buf: Vec<u8> = Vec::with_capacity(WRITE_BUF);
    let mut last = Instant::now();
    let flush = |buf: &mut Vec<u8>, pos: &mut u64| -> Result<()> {
        if !buf.is_empty() {
            tokio::task::block_in_place(|| util::write_all_at(file, buf, *pos)).context("disk write failed")?;
            *pos += buf.len() as u64;
            buf.clear();
        }
        Ok(())
    };
    loop {
        let next = tokio::select! { c = stream.next() => c, _ = token.cancelled() => { flush(&mut buf, &mut pos)?; bail!("cancelled") } };
        let Some(chunk) = next else { break };
        let chunk = chunk.context("connection lost")?;
        for part in chunk.chunks(SLICE) {
            item.limiter.acquire(part.len(), token).await;
            if let Some(q) = &queue_limit {
                q.acquire(part.len(), token).await;
            }
            inner.global.acquire(part.len(), token).await;
            item.counter.fetch_add(part.len() as u64, Relaxed);
            buf.extend_from_slice(part);
        }
        if buf.len() >= WRITE_BUF || last.elapsed() >= FLUSH_EVERY {
            flush(&mut buf, &mut pos)?;
            last = Instant::now();
            let mut r = item.rec.lock();
            let end = total.unwrap_or(pos + 1).max(pos + 1);
            r.segments = vec![Segment { start: 0, end: base + end, downloaded: base + pos }];
            r.total_size = Some(base + end);
        }
    }
    flush(&mut buf, &mut pos)?;
    file.set_len(pos).context("cannot finish the file")?;
    if total.is_some_and(|t| t != pos) {
        bail!("connection closed early");
    }
    Ok(pos)
}

/// Whether a link points at a stream playlist, going by its file name (the query is ignored).
pub(crate) fn looks_like_stream(url: &str) -> bool {
    let path = url.split(['?', '#']).next().unwrap_or("").to_ascii_lowercase();
    path.ends_with(".m3u8") || path.ends_with(".mpd")
}

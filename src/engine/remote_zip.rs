//! Choosing files inside a .zip on a server that can send parts of a file: its table of
//! contents is read from the end of the archive, and each chosen file becomes a download of just
//! its own bytes, unpacked as they arrive and checked against the archive's CRC-32.

use super::*;
use std::io::Write;

/// The end record with the longest comment it may have, and the Zip64 pointer before it.
const TAIL: u64 = 22 + 65_535 + 20;
const MAX_DIRECTORY: u64 = 32 * 1024 * 1024;
const MAX_ENTRIES: usize = 10_000;

/// What the New download dialog knows about an archive's contents.
#[derive(Clone, Debug, PartialEq)]
pub enum ZipListing {
    Idle,
    Looking(String),
    /// The files that can be fetched, and how many cannot (encrypted, unknown compression or a
    /// name that would leave the folder).
    Ready(String, Vec<ZipJob>, usize),
    /// A translation key saying why the files can't be chosen.
    Failed(String, &'static str),
}

fn u16_at(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?))
}
fn u32_at(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}
fn u64_at(b: &[u8], at: usize) -> Option<u64> {
    Some(u64::from_le_bytes(b.get(at..at + 8)?.try_into().ok()?))
}

/// Where the table of contents is, from the archive's last bytes (`tail` starts at `tail_at`).
/// Returns (offset, size, bytes prepended to the archive), or for Zip64 the offset of the
/// record that holds them.
enum End {
    Directory { at: u64, size: u64, shift: u64 },
    Zip64(u64),
}

fn find_end(tail: &[u8], tail_at: u64) -> Option<End> {
    let at = (0..tail.len().checked_sub(21)?).rev().find(|&i| tail[i..].starts_with(b"PK\x05\x06") && u16_at(tail, i + 20).is_some_and(|c| i + 22 + usize::from(c) == tail.len()))?;
    let count = u16_at(tail, at + 10)?;
    let size = u32_at(tail, at + 12)?;
    let offset = u32_at(tail, at + 16)?;
    if count == u16::MAX || size == u32::MAX || offset == u32::MAX {
        let locator = at.checked_sub(20)?;
        return tail[locator..].starts_with(b"PK\x06\x07").then(|| u64_at(tail, locator + 8)).flatten().map(End::Zip64);
    }
    // A self-extracting archive has a program in front, which the offsets don't count.
    let shift = (tail_at + at as u64).checked_sub(u64::from(size) + u64::from(offset))?;
    Some(End::Directory { at: u64::from(offset) + shift, size: u64::from(size), shift })
}

/// A name from the archive as a relative path that stays inside its folder, or None.
pub(crate) fn safe_name(name: &str) -> Option<String> {
    let name = name.replace('\\', "/");
    if name.starts_with('/') || name.contains(':') {
        return None;
    }
    let parts: Vec<&str> = name.split('/').filter(|p| !p.is_empty() && *p != ".").collect();
    if parts.is_empty() || parts.iter().any(|p| p.trim_end_matches(['.', ' ']).is_empty()) {
        return None;
    }
    Some(parts.iter().map(|p| util::sanitize_filename(p)).collect::<Vec<_>>().join("/"))
}

/// An entry's name. Flag bit 11 says it is UTF-8, and many tools write UTF-8 without saying
/// so; what isn't is in the PC's old character set, which Windows' own zips use.
fn entry_name(raw: &[u8], flags: u16) -> String {
    match std::str::from_utf8(raw) {
        Ok(s) => s.to_string(),
        Err(_) if flags & (1 << 11) == 0 => crate::win32::from_oem(raw),
        Err(_) => String::from_utf8_lossy(raw).into_owned(),
    }
}

/// The files of a table of contents, and how many of them can't be fetched.
fn parse_directory(dir: &[u8], shift: u64) -> Option<(Vec<ZipJob>, usize)> {
    let (mut files, mut skipped, mut at) = (Vec::new(), 0, 0);
    while dir.get(at..at + 4) == Some(b"PK\x01\x02") {
        let flags = u16_at(dir, at + 8)?;
        let method = u16_at(dir, at + 10)?;
        let crc = u32_at(dir, at + 16)?;
        let mut comp = u64::from(u32_at(dir, at + 20)?);
        let mut size = u64::from(u32_at(dir, at + 24)?);
        let name_len = usize::from(u16_at(dir, at + 28)?);
        let extra_len = usize::from(u16_at(dir, at + 30)?);
        let comment_len = usize::from(u16_at(dir, at + 32)?);
        let mut offset = u64::from(u32_at(dir, at + 42)?);
        let mut name = entry_name(dir.get(at + 46..at + 46 + name_len)?, flags);
        let mut extra = dir.get(at + 46 + name_len..at + 46 + name_len + extra_len)?;
        // Zip64: the numbers that didn't fit, in this order.
        while let (Some(id), Some(len)) = (u16_at(extra, 0), u16_at(extra, 2)) {
            let field = extra.get(4..4 + usize::from(len))?;
            if id == 1 {
                let mut next = 0;
                for value in [&mut size, &mut comp, &mut offset] {
                    if *value == u64::from(u32::MAX) {
                        *value = u64_at(field, next)?;
                        next += 8;
                    }
                }
            }
            // Info-ZIP's Unicode name: a version byte, a CRC, then the name in UTF-8.
            if id == 0x7075 && field.first() == Some(&1) {
                if let Some(utf8) = field.get(5..).and_then(|n| std::str::from_utf8(n).ok()) {
                    name = utf8.to_string();
                }
            }
            extra = &extra[4 + usize::from(len)..];
        }
        at += 46 + name_len + extra_len + comment_len;
        if name.ends_with('/') || name.ends_with('\\') {
            continue;
        }
        match safe_name(&name) {
            Some(name) if flags & 1 == 0 && (method == 0 || method == 8) => files.push(ZipJob { name, offset: offset.checked_add(shift)?, comp, size, crc, method }),
            _ => skipped += 1,
        }
        if files.len() > MAX_ENTRIES {
            return None;
        }
    }
    Some((files, skipped))
}

/// The server's bytes from `from` to `to` (inclusive), which must come as a part (206).
async fn part(client: &reqwest::Client, url: &str, headers: &Headers, from: u64, to: u64) -> Result<reqwest::Response> {
    let res = with_headers(client.get(url), headers, url).header(RANGE, format!("bytes={from}-{to}")).send().await.context("connection failed")?;
    match res.status() {
        StatusCode::PARTIAL_CONTENT => Ok(res),
        s if s.is_success() => bail!("the server can't send parts of this file"),
        s => bail!("server responded {s}"),
    }
}

async fn bytes(client: &reqwest::Client, url: &str, headers: &Headers, from: u64, len: u64) -> Result<Vec<u8>> {
    let mut res = part(client, url, headers, from, from + len.max(1) - 1).await?;
    let mut out = Vec::new();
    while let Some(chunk) = res.chunk().await.context("connection lost")? {
        out.extend_from_slice(&chunk);
        if out.len() as u64 > len {
            bail!("the server sent more than was asked for");
        }
    }
    if out.len() as u64 != len {
        bail!("connection closed early");
    }
    Ok(out)
}

async fn list(client: &reqwest::Client, url: &str, headers: &Headers) -> Result<(Vec<ZipJob>, usize), &'static str> {
    let url = crate::share_links::resolve(client, url, headers).await.map_err(|_| "zip.unreachable")?;
    let info = probe(client, &url, headers).await.map_err(|_| "zip.unreachable")?;
    let (Some(total), true) = (info.size, info.resumable) else { return Err("zip.no_range") };
    let tail_at = total.saturating_sub(TAIL);
    let tail = bytes(client, &url, headers, tail_at, total - tail_at).await.map_err(|_| "zip.unreachable")?;
    let (at, size, shift) = match find_end(&tail, tail_at).ok_or("zip.not_zip")? {
        End::Directory { at, size, shift } => (at, size, shift),
        End::Zip64(at) => {
            let record = bytes(client, &url, headers, at, 56).await.map_err(|_| "zip.unreachable")?;
            if !record.starts_with(b"PK\x06\x06") {
                return Err("zip.not_zip");
            }
            let size = u64_at(&record, 40).ok_or("zip.not_zip")?;
            (u64_at(&record, 48).ok_or("zip.not_zip")?, size, 0)
        }
    };
    if size > MAX_DIRECTORY {
        return Err("zip.too_many");
    }
    if size == 0 || at.checked_add(size).is_none_or(|end| end > total) {
        return Err("zip.not_zip");
    }
    let dir = bytes(client, &url, headers, at, size).await.map_err(|_| "zip.unreachable")?;
    let (files, skipped) = parse_directory(&dir, shift).ok_or("zip.too_many")?;
    if files.is_empty() {
        return Err("zip.nothing");
    }
    Ok((files, skipped))
}

impl Engine {
    /// Reads what is inside the .zip at `url` into `slot`.
    pub fn list_zip(&self, url: String, headers: Headers, slot: Arc<Mutex<ZipListing>>) {
        *slot.lock() = ZipListing::Looking(url.clone());
        let inner = self.0.clone();
        self.0.rt.spawn(async move {
            let found = tokio::time::timeout(Duration::from_secs(45), list(&inner.client, &url, &headers)).await.unwrap_or(Err("zip.unreachable"));
            *slot.lock() = match found {
                Ok((files, skipped)) => ZipListing::Ready(url, files, skipped),
                Err(why) => ZipListing::Failed(url, why),
            };
            inner.repaint();
        });
    }
}

/// Unpacked bytes on their way to the file, counted and summed.
struct Out {
    file: std::fs::File,
    crc: flate2::Crc,
    written: u64,
    limit: u64,
}

impl Write for Out {
    fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
        self.written += data.len() as u64;
        if self.written > self.limit {
            return Err(std::io::Error::other("the file is bigger than the archive says"));
        }
        self.file.write_all(data)?;
        self.crc.update(data);
        Ok(data.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.file.flush()
    }
}

enum Unpack {
    Stored(Out),
    Deflated(flate2::write::DeflateDecoder<Out>),
}

/// Downloads one file out of an archive (called by `download`). A paused one starts over: a
/// compressed stream can't be picked up in the middle.
pub(super) async fn run(inner: &Arc<Inner>, item: &Arc<Item>, job: ZipJob, token: &CancellationToken) -> Result<()> {
    let (url, headers, path, dir) = {
        let mut r = item.rec.lock();
        r.total_size = Some(job.comp);
        r.resumable = false;
        r.segments = vec![Segment { start: 0, end: job.comp, downloaded: 0 }];
        (r.url.clone(), r.headers.clone(), r.path(), r.save_dir.clone())
    };
    if let Some(free) = crate::win32::disk_free(&dir) {
        if job.size.saturating_add(DISK_RESERVE) > free {
            bail!("not enough disk space to unpack ({} needed)", util::format_size(job.size));
        }
    }
    std::fs::create_dir_all(&dir).with_context(|| format!("cannot create folder {}", dir.display()))?;
    let cancelled = || anyhow!("cancelled");
    let url = tokio::select! {
        r = crate::share_links::resolve(&inner.client, &url, &headers) => r?,
        _ = token.cancelled() => return Err(cancelled()),
    };
    // The file's own small header says where its data starts.
    let head = tokio::select! {
        r = bytes(&inner.client, &url, &headers, job.offset, 30) => r?,
        _ = token.cancelled() => return Err(cancelled()),
    };
    if !head.starts_with(b"PK\x03\x04") {
        bail!("the archive has changed since its files were chosen");
    }
    let data_at = job.offset + 30 + u64::from(u16_at(&head, 26).unwrap_or(0)) + u64::from(u16_at(&head, 28).unwrap_or(0));

    let file = std::fs::File::create(&path).with_context(|| format!("cannot create {}", path.display()))?;
    let out = Out { file, crc: flate2::Crc::new(), written: 0, limit: job.size };
    let mut unpack = if job.method == 8 { Unpack::Deflated(flate2::write::DeflateDecoder::new(out)) } else { Unpack::Stored(out) };
    let result: Result<()> = async {
        let queue_limit = inner.queue_limiter(item);
        let mut got = 0;
        if job.comp > 0 {
            let mut res = tokio::select! {
                r = part(&inner.client, &url, &headers, data_at, data_at + job.comp - 1) => r?,
                _ = token.cancelled() => return Err(cancelled()),
            };
            item.rec.lock().status = Status::Downloading;
            item.touch();
            loop {
                let chunk = tokio::select! { c = res.chunk() => c.context("connection lost")?, _ = token.cancelled() => return Err(cancelled()) };
                let Some(chunk) = chunk else { break };
                for piece in chunk.chunks(SLICE) {
                    item.limiter.acquire(piece.len(), token).await;
                    if let Some(q) = &queue_limit {
                        q.acquire(piece.len(), token).await;
                    }
                    inner.global.acquire(piece.len(), token).await;
                    match &mut unpack {
                        Unpack::Stored(w) => w.write_all(piece)?,
                        Unpack::Deflated(w) => w.write_all(piece).context("the file in the archive is damaged")?,
                    }
                    got += piece.len() as u64;
                    item.counter.fetch_add(piece.len() as u64, Relaxed);
                    if let Some(s) = item.rec.lock().segments.first_mut() {
                        s.downloaded = got.min(job.comp);
                    }
                }
            }
        }
        if got != job.comp {
            bail!("connection closed early");
        }
        Ok(())
    }
    .await;
    let finished = result.and_then(|()| {
        let out = match unpack {
            Unpack::Stored(w) => w,
            Unpack::Deflated(w) => w.finish().context("the file in the archive is damaged")?,
        };
        if out.written != job.size || out.crc.sum() != job.crc {
            bail!("the file doesn't match the archive's checksum (CRC-32)");
        }
        Ok(())
    });
    if let Err(e) = finished {
        // Half a file is no use: it starts over next time.
        let _ = std::fs::remove_file(&path);
        return Err(e);
    }
    // From here it is an ordinary finished file: its own size, not the packed one.
    item.rec.lock().total_size = Some(job.size);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_archives_contents_are_read_and_unsafe_names_refused() {
        assert_eq!(safe_name("docs\\read me.txt").as_deref(), Some("docs/read me.txt"));
        assert_eq!(safe_name("./a//b.txt").as_deref(), Some("a/b.txt"));
        for bad in ["../x", "a/../../x", "/etc/x", "C:/x", "a/.. /x", ""] {
            assert_eq!(safe_name(bad), None, "{bad}");
        }
        // A real archive, with a program in front of it as a self-extracting one has.
        let mut zip = ::zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let plain = ::zip::write::SimpleFileOptions::default().compression_method(::zip::CompressionMethod::Stored);
        let packed = ::zip::write::SimpleFileOptions::default().compression_method(::zip::CompressionMethod::Deflated);
        zip.start_file("a.txt", plain).unwrap();
        zip.write_all(b"hello").unwrap();
        zip.start_file("dir/b.txt", packed).unwrap();
        zip.write_all(&[b'x'; 4000]).unwrap();
        zip.start_file("../evil.txt", plain).unwrap();
        zip.write_all(b"no").unwrap();
        let mut data = b"MZ program".to_vec();
        data.extend(zip.finish().unwrap().into_inner());
        let Some(End::Directory { at, size, shift }) = find_end(&data, 0) else { panic!("no end record") };
        let (files, skipped) = parse_directory(&data[at as usize..(at + size) as usize], shift).unwrap();
        assert_eq!((files.len(), skipped, shift), (2, 1, 10));
        assert_eq!((files[0].name.as_str(), files[0].size, files[0].method), ("a.txt", 5, 0));
        assert_eq!((files[1].name.as_str(), files[1].size, files[1].method), ("dir/b.txt", 4000, 8));
        assert!(files[1].comp < 100);
        assert!(data[files[1].offset as usize..].starts_with(b"PK\x03\x04"));
        assert!(find_end(b"not a zip file at all, not even close", 0).is_none());
    }
}

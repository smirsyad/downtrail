//! Spots a connection that has stalled or crawls far behind the others, so that the scheduler
//! can give its part to a fresh one instead of letting it hold up the end of the download.

use std::collections::{HashMap, VecDeque};
use std::time::{Duration, Instant};

/// How often the connections are looked at (shorter in tests, so they don't wait).
pub(super) const TICK: Duration = Duration::from_millis(if cfg!(test) { 200 } else { 1000 });
/// The stretch a connection's speed is judged over.
const WINDOW: Duration = Duration::from_millis(if cfg!(test) { 1000 } else { 5000 });
/// Slower than this share of a typical connection counts as stuck.
const SHARE: f64 = 0.25;
/// A part is restarted at most this often: after that the server is just slow there.
const MAX_RESTARTS: u8 = 3;

struct Part {
    since: Instant,
    first_bytes: u64,
    /// (when, bytes of the part downloaded), about one window's worth.
    samples: VecDeque<(Instant, u64)>,
}

impl Part {
    /// Bytes per second over the last window (None until it has run that long).
    fn rate(&self, now: Instant) -> Option<f64> {
        let (at, then) = *self.samples.front()?;
        let (_, latest) = *self.samples.back()?;
        let span = now.duration_since(at);
        (now.duration_since(self.since) >= WINDOW && span >= WINDOW.mul_f64(0.8)).then(|| latest.saturating_sub(then) as f64 / span.as_secs_f64())
    }
}

#[derive(Default)]
pub(super) struct Watch {
    parts: HashMap<usize, Part>,
    restarts: HashMap<usize, u8>,
    /// What a connection of this download has lately managed (bytes/s).
    typical: f64,
}

impl Watch {
    /// A connection started on part `idx`, which holds `downloaded` bytes already.
    pub fn start(&mut self, idx: usize, downloaded: u64, now: Instant) {
        self.parts.insert(idx, Part { since: now, first_bytes: downloaded, samples: VecDeque::from([(now, downloaded)]) });
    }

    /// A connection finished with part `idx`.
    pub fn end(&mut self, idx: usize, downloaded: u64, now: Instant) {
        let Some(p) = self.parts.remove(&idx) else { return };
        let secs = now.duration_since(p.since).as_secs_f64();
        if secs >= 0.5 {
            self.typical = self.typical.max(downloaded.saturating_sub(p.first_bytes) as f64 / secs);
        }
    }

    /// One look at the running parts, as (part, bytes downloaded, bytes left). `idle`: a
    /// connection is free and there is nothing else to give it. Returns a part to restart.
    pub fn look(&mut self, running: &[(usize, u64, u64)], idle: bool, now: Instant) -> Option<usize> {
        let mut rates = Vec::new();
        for &(idx, downloaded, left) in running {
            let Some(p) = self.parts.get_mut(&idx) else { continue };
            p.samples.push_back((now, downloaded));
            while p.samples.len() > 2 && now.duration_since(p.samples[1].0) >= WINDOW {
                p.samples.pop_front();
            }
            if let Some(rate) = p.rate(now) {
                rates.push((idx, rate, left, now.duration_since(p.since)));
            }
        }
        if rates.is_empty() {
            return None;
        }
        let mut sorted: Vec<f64> = rates.iter().map(|r| r.1).collect();
        sorted.sort_by(f64::total_cmp);
        // Fades slowly, so a line that has genuinely slowed down stops looking like a stall.
        self.typical = (self.typical * 0.98).max(sorted[sorted.len() / 2]);
        if !idle {
            return None;
        }
        let stuck = rates
            .iter()
            .filter(|&&(idx, rate, left, age)| {
                if self.restarts.get(&idx).copied().unwrap_or(0) >= MAX_RESTARTS {
                    false
                } else if self.typical > 0.0 {
                    // Not one that will be done shortly anyway: a new connection costs time too.
                    rate < self.typical * SHARE && left as f64 > rate * WINDOW.as_secs_f64() * 2.0
                } else {
                    // Nothing has arrived anywhere to compare with: give it longer.
                    rate == 0.0 && age >= WINDOW * 3
                }
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|r| r.0)?;
        *self.restarts.entry(stuck).or_default() += 1;
        self.parts.remove(&stuck);
        Some(stuck)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Feeds two parts at fixed bytes-per-tick for `ticks`, returning the first restart asked for.
    fn run(a: u64, b: u64, ticks: u32, idle: bool) -> Option<usize> {
        let mut w = Watch::default();
        let t0 = Instant::now();
        w.start(0, 0, t0);
        w.start(1, 0, t0);
        for i in 1..=ticks {
            let now = t0 + TICK * i;
            let parts = [(0, a * u64::from(i), 1 << 30), (1, b * u64::from(i), 1 << 30)];
            if let Some(found) = w.look(&parts, idle, now) {
                return Some(found);
            }
        }
        None
    }

    #[test]
    fn only_a_connection_far_behind_the_others_is_restarted() {
        assert_eq!(run(100_000, 100_000, 40, true), None, "both alike");
        assert_eq!(run(100_000, 60_000, 40, true), None, "a bit slower is left alone");
        assert_eq!(run(100_000, 100, 40, false), None, "no free connection");
        // With two parts the median is the faster one, so the crawling one stands out.
        assert_eq!(run(100_000, 100, 40, true), Some(1));
        assert_eq!(run(0, 100_000, 40, true), Some(0), "silent");
    }
}

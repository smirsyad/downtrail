//! "Finish by": a download or queue gets a time to be done by, and its speed is held to just
//! enough for that (plus some headroom), so it leaves the rest of the line free. When it falls
//! behind, the hold lifts.

use super::*;
use std::collections::HashMap;

/// Above what is strictly needed, so small dips don't make it late.
const HEADROOM: f64 = 1.15;
/// Never pace below this (bytes/s): connections stall and time out.
const FLOOR: u64 = 16 * 1024;
/// Speed samples (two a second) before the measured speed is believed.
const SETTLED: u64 = 20;

/// The speed over the last ten seconds (a held download's reading jumps about, and one low
/// sample must not count as falling behind), and how many samples this run has.
fn steady(stats: &Stats) -> (f64, u64) {
    let n = stats.history.len().min(stats.samples.min(SETTLED) as usize);
    let sum: f64 = stats.history.iter().rev().take(n).map(|s| f64::from(*s)).sum();
    (sum / n.max(1) as f64, stats.samples)
}

/// A hold has just lifted: readings taken under it say nothing about the line.
fn measure_afresh(item: &Item) {
    item.stats.lock().samples = 0;
}

/// The speed to hold to, in bytes/s (0: none), and what to tell the user.
pub(crate) fn plan(remaining: Option<u64>, seconds_left: i64, speed: f64, samples: u64, paced_now: u64) -> (u64, PaceState) {
    let Some(remaining) = remaining else { return (0, PaceState::SizeUnknown) };
    if seconds_left <= 0 {
        return (0, PaceState::Late);
    }
    let strictly = remaining as f64 / seconds_left as f64;
    if paced_now > 0 {
        // Behind, by more than the headroom: what is now needed is above what it was held to.
        // Judged this way and not by the measured speed, which comes in lumps when held low.
        if strictly > paced_now as f64 {
            return (0, PaceState::Ok);
        }
    } else if samples >= SETTLED && speed < strictly {
        // Running free and still too slow: the line isn't fast enough.
        return (0, PaceState::Late);
    }
    (((strictly * HEADROOM) as u64).max(FLOOR), PaceState::Ok)
}

/// The smaller of two limits, where 0 means none.
pub(crate) fn tighter(a: u64, b: u64) -> u64 {
    match (a, b) {
        (0, x) | (x, 0) => x,
        (x, y) => x.min(y),
    }
}

/// The next time the clock reads `minutes` past midnight, as Unix seconds.
pub(crate) fn next_time_of_day(minutes: u16) -> i64 {
    use chrono::{Duration as Days, Local, TimeZone};
    let now = Local::now();
    let at = |day: chrono::NaiveDate| {
        day.and_hms_opt(u32::from(minutes / 60) % 24, u32::from(minutes % 60), 0).and_then(|t| Local.from_local_datetime(&t).earliest()).map(|t| t.timestamp())
    };
    let today = at(now.date_naive()).unwrap_or(0);
    if today > now.timestamp() {
        today
    } else {
        at(now.date_naive() + Days::days(1)).unwrap_or(today + 86_400)
    }
}

/// What the pacing of one queue is up to.
#[derive(Clone, Copy, Default)]
pub(crate) struct QueuePace {
    deadline: i64,
    minutes: u16,
    pub rate: u64,
    pub state: PaceState,
}

impl Engine {
    /// Sets (or clears, with None) the time these downloads should be done by.
    pub fn set_finish_by(&self, ids: &[u64], at: Option<i64>) {
        for id in ids {
            let Some(item) = self.0.find(*id) else { continue };
            {
                let mut r = item.rec.lock();
                if r.status == Status::Completed {
                    continue;
                }
                r.finish_by = at;
                r.pace = PaceState::Ok;
            }
            if at.is_none() {
                self.0.apply_item_rate(&item, 0);
            }
            item.touch();
        }
        self.0.tick_pace();
        self.0.mark_dirty();
        self.0.repaint();
    }

    /// Whether a queue's "Finish by" can be kept (None: it has none, or isn't running).
    pub fn queue_pace(&self, id: u64) -> Option<PaceState> {
        self.0.queue_paces.lock().get(&id).map(|p| p.state)
    }
}

/// How long after a missed "Finish by" time a download still says it was missed.
const MISSED_SHOWN_SECS: i64 = 12 * 3600;

impl Inner {
    /// The download's own limit and its pacing, whichever is tighter.
    pub(super) fn apply_item_rate(&self, item: &Item, pace: u64) {
        item.pace.store(pace, Relaxed);
        let own = item.rec.lock().speed_limit_kbps.saturating_mul(1024);
        item.limiter.set_rate(tighter(own, pace));
    }

    /// Re-works every "Finish by" hold (every 10 s).
    pub(super) fn tick_pace(&self) {
        let now = util::now_unix();
        let items: Vec<Arc<Item>> = self.items.read().clone();
        for item in &items {
            let (by, remaining) = {
                let r = item.rec.lock();
                (r.finish_by, r.total_size.map(|t| t.saturating_sub(r.downloaded())))
            };
            let Some(by) = by else { continue };
            let done = item.rec.lock().status == Status::Completed;
            // A time that was missed says so for a while, then goes.
            let done = done || now >= by.saturating_add(MISSED_SHOWN_SECS);
            if done {
                item.rec.lock().finish_by = None;
            }
            let (rate, state) = if done || !item.is_running() {
                (0, if !done && now >= by { PaceState::Late } else { PaceState::Ok })
            } else {
                let (speed, samples) = steady(&item.stats.lock());
                plan(remaining, by - now, speed, samples, item.pace.load(Relaxed))
            };
            if rate == 0 && item.is_running() && item.pace.load(Relaxed) > 0 {
                measure_afresh(item);
            }
            self.apply_item_rate(item, rate);
            let changed = std::mem::replace(&mut item.rec.lock().pace, state) != state;
            if changed || done {
                item.touch();
                self.repaint();
            }
        }

        let queues = self.queues.read().clone();
        let mut paces = self.queue_paces.lock();
        let mut next = HashMap::new();
        for q in &queues {
            let (Some(minutes), true) = (q.finish_at, q.active) else { continue };
            // A changed time keeps the hold in place, so it is judged against what it now takes:
            // without it, the held speed would read as the line being too slow.
            let held = paces.get(&q.id).map_or(0, |p| p.rate);
            let mut p = paces.get(&q.id).copied().filter(|p| p.minutes == minutes).unwrap_or_else(|| QueuePace { minutes, deadline: next_time_of_day(minutes), rate: held, ..Default::default() });
            let (mut remaining, mut known, mut speed, mut samples) = (0u64, true, 0.0, u64::MAX);
            for item in items.iter() {
                let r = item.rec.lock();
                // What this run of the queue still has to fetch: stopped and failed ones wait
                // for the user, so they don't count.
                let waiting = r.status == Status::Stopped && !item.user_paused();
                if r.queue_id != Some(q.id) || !(waiting || item.is_running()) {
                    continue;
                }
                match r.total_size {
                    Some(t) => remaining += t.saturating_sub(r.downloaded()),
                    None => known = false,
                }
                if item.is_running() {
                    let (s, n) = steady(&item.stats.lock());
                    speed += s;
                    samples = samples.min(n);
                }
            }
            if samples == u64::MAX {
                samples = 0;
            }
            (p.rate, p.state) = plan(known.then_some(remaining), p.deadline - now, speed, samples, p.rate);
            if held > 0 && p.rate == 0 {
                for item in items.iter().filter(|i| i.is_running() && i.rec.lock().queue_id == Some(q.id)) {
                    measure_afresh(item);
                }
            }
            next.insert(q.id, p);
        }
        *paces = next;
        drop(paces);
        self.sync_queue_limits();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_finish_by_time_sets_a_speed_and_says_when_it_cannot() {
        const MB: u64 = 1024 * 1024;
        // 100 MB in 100 s: 1 MB/s plus the headroom.
        assert_eq!(plan(Some(100 * MB), 100, 0.0, 0, 0), ((MB as f64 * HEADROOM) as u64, PaceState::Ok));
        // Behind while held: let it run, no verdict yet. Behind while free: late.
        assert_eq!(plan(Some(100 * MB), 100, 1000.0, SETTLED + 1, MB / 2), (0, PaceState::Ok));
        // A quiet spell while held, with time in hand, is not falling behind.
        assert_eq!(plan(Some(100 * MB), 100, 0.0, SETTLED + 1, 2 * MB).1, PaceState::Ok);
        assert_ne!(plan(Some(100 * MB), 100, 0.0, SETTLED + 1, 2 * MB).0, 0);
        assert_eq!(plan(Some(100 * MB), 100, 1000.0, SETTLED + 1, 0), (0, PaceState::Late));
        assert_eq!(plan(Some(MB), 0, 0.0, 0, 0), (0, PaceState::Late));
        assert_eq!(plan(None, 100, 0.0, 0, 0), (0, PaceState::SizeUnknown));
        // A far-off time never paces below the floor.
        assert_eq!(plan(Some(MB), 86_400, 0.0, 0, 0), (FLOOR, PaceState::Ok));
        assert_eq!((tighter(0, 5), tighter(5, 0), tighter(7, 5), tighter(0, 0)), (5, 5, 5, 0));
        assert!(next_time_of_day(8 * 60) > util::now_unix());
    }
}

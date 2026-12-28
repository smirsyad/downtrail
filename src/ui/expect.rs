//! When queued downloads should start and finish, worked out from their sizes and the speed to
//! expect. An estimate, and only shown where there is enough to go on: a queue that runs or has
//! a schedule, known sizes, and a speed seen before.

use super::rows::RowData;
use crate::model::{Queue, Settings, Status};
use chrono::TimeZone;
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Expected {
    pub start: i64,
    pub finish: i64,
}

/// Start and finish, in seconds from now, for downloads of `bytes` each, taken in order with
/// `slots` at a time and sharing `speed` bytes a second. Stops at the first unknown size: what
/// comes after it can't be told.
pub(crate) fn line_up(bytes: &[Option<u64>], slots: usize, speed: f64) -> Vec<(f64, f64)> {
    let mut sums = vec![0.0f64];
    let mut out = Vec::new();
    if speed < 1.0 {
        return out;
    }
    for (i, b) in bytes.iter().enumerate() {
        let Some(b) = b else { break };
        sums.push(sums[i] + *b as f64);
        // One starts when all but `slots - 1` of those ahead of it are through.
        let start = sums[(i + 1).saturating_sub(slots.max(1))] / speed;
        out.push((start, sums[i + 1] / speed));
    }
    out
}

/// The speed to expect, in bytes a second: what is coming in now, or else the middle of the
/// average speeds of the last few finished downloads.
fn usual_speed(rows: &[RowData], now_speed: f64) -> f64 {
    if now_speed > 1.0 {
        return now_speed;
    }
    let mut done: Vec<(i64, f64)> = rows
        .iter()
        .filter(|r| r.rec.status == Status::Completed)
        .filter_map(|r| {
            let (size, secs) = (r.rec.total_size?, r.rec.active_time());
            (secs >= 3.0).then(|| (r.rec.completed_at.unwrap_or(0), size as f64 / secs))
        })
        .collect();
    done.sort_by_key(|d| std::cmp::Reverse(d.0));
    let mut last: Vec<f64> = done.into_iter().take(10).map(|d| d.1).collect();
    last.sort_by(f64::total_cmp);
    last.get(last.len() / 2).copied().unwrap_or(0.0)
}

/// `speed` held to whichever limits apply at `when`.
fn limited(speed: f64, s: &Settings, queue: Option<&Queue>, when: i64) -> f64 {
    let overall = s.speed_limit_enabled.then_some(s.speed_limit_kbps);
    let timed = chrono::Local.timestamp_opt(when, 0).single().and_then(|t| s.timed_on(t).map(|w| w.kbps));
    let own = queue.map(|q| q.speed_limit_kbps);
    [overall, timed, own].into_iter().flatten().filter(|k| *k > 0).map(|k| k as f64 * 1024.0).fold(speed, f64::min)
}

/// Estimates for every download that is waiting its turn or for its set time.
pub(crate) fn expected(rows: &[RowData], queues: &[Queue], s: &Settings, now_speed: f64, now: chrono::DateTime<chrono::Local>) -> HashMap<u64, Expected> {
    let mut out = HashMap::new();
    let speed = usual_speed(rows, now_speed);
    if speed < 1.0 {
        return out;
    }
    let ts = now.timestamp();
    let left = |r: &RowData| r.rec.total_size.map(|t| t.saturating_sub(r.downloaded));
    for r in rows.iter().filter(|r| r.rec.status == Status::Stopped && !r.running) {
        if let (Some(at), Some(bytes)) = (r.rec.start_at, left(r)) {
            let v = limited(speed, s, None, at.max(ts));
            out.insert(r.id, Expected { start: at, finish: at.max(ts) + (bytes as f64 / v) as i64 });
        }
    }
    for q in queues {
        // When its line starts moving: now if it runs, else at its next scheduled start. A queue
        // started by hand has no time to tell.
        let base = if q.active {
            ts
        } else if let Some(at) = q.schedule.enabled.then(|| super::rows::next_start(&q.schedule, now)).flatten() {
            at
        } else {
            continue;
        };
        let mut members: Vec<&RowData> = rows
            .iter()
            .filter(|r| r.rec.queue_id == Some(q.id) && r.rec.start_at.is_none())
            .filter(|r| r.running || r.waiting || (!q.active && r.rec.status == Status::Stopped && r.downloaded == 0))
            .collect();
        // Those already running first, then the engine's order.
        members.sort_by_key(|r| (!r.running, r.rec.queue_key(), r.id));
        let bytes: Vec<Option<u64>> = members.iter().map(|r| left(r)).collect();
        let v = limited(speed, s, Some(q), base);
        for (r, (start, finish)) in members.iter().zip(line_up(&bytes, q.max_concurrent, v)) {
            if !r.running {
                out.insert(r.id, Expected { start: base + start as i64, finish: base + finish as i64 });
            }
        }
    }
    out
}

/// A time as the list says it: the clock, with the weekday when it is a day or more away.
pub(crate) fn when_text(at: i64, now: i64) -> String {
    let format = if at - now >= 86_400 { "%a %H:%M" } else { "%H:%M" };
    chrono::Local.timestamp_opt(at, 0).single().map(|t| t.format(format).to_string()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_shares_the_speed_and_fills_free_slots() {
        // Two at a time at 10 B/s: the third starts once one file's worth is through.
        let got = line_up(&[Some(100), Some(100), Some(100)], 2, 10.0);
        assert_eq!(got, vec![(0.0, 10.0), (0.0, 20.0), (10.0, 30.0)]);
    }

    #[test]
    fn nothing_is_guessed_past_an_unknown_size_or_without_a_speed() {
        assert_eq!(line_up(&[Some(100), None, Some(100)], 1, 10.0).len(), 1);
        assert!(line_up(&[Some(100)], 1, 0.0).is_empty());
    }
}

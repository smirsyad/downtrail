//! Display rows for the download list, kept incrementally up to date.
//!
//! Rebuilding every row every frame is fine for a few dozen downloads but not for a long
//! history: with 30,000 entries it cost ~25 ms per frame. Instead, the cache copies a row
//! only when its download is running, has just stopped, or its version changed, and it
//! recomputes the filtered/sorted view and the sidebar counts only when something they
//! depend on changed.

use super::anim::lerp_color;
use super::app::{Filter, SortKey};
use super::groups::{group_key, key_group, Line, Set};
use super::theme::Palette;
use crate::engine::{Engine, Item};
use crate::i18n::tr;
use crate::model::*;
use egui::Color32;
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

pub(crate) struct RowData {
    pub id: u64,
    pub rec: DownloadRecord,
    pub speed: f64,
    pub running: bool,
    pub waiting: bool,
    /// Finished, but its file has been moved or deleted since.
    pub missing: bool,
    /// A failed download's automatic retry is due then (unix seconds).
    pub retry_at: Option<i64>,
    /// When that retry's wait began.
    pub retry_from: i64,
    /// Finished, and still being checked, scanned or unpacked: the words for which.
    pub busy: Option<&'static str>,
    /// Finished and unpacked, and the archive itself is gone: what it held is what's left.
    pub unpacked: bool,
    pub downloaded: u64,
    pub category: Category,
    pub host: String,
    lower_name: String,
    lower_url: String,
    /// The page's title and address, for search ("that file from the tax site").
    lower_page: String,
}

impl RowData {
    fn build(item: &Item, active_queues: &HashSet<u64>) -> Self {
        let rec = item.rec.lock().clone();
        let mut row = Self {
            id: item.id,
            category: rec.category(),
            host: rec.host(),
            lower_name: rec.file_name.to_lowercase(),
            lower_url: rec.url.to_lowercase(),
            lower_page: format!("{}\n{}", rec.page_title, rec.page_url).to_lowercase(),
            downloaded: 0,
            speed: 0.0,
            running: false,
            waiting: false,
            missing: false,
            retry_at: None,
            retry_from: 0,
            busy: None,
            unpacked: false,
            rec,
        };
        row.refresh_live(item, active_queues);
        row
    }

    /// Re-reads the record and live stats; derived text is recomputed only if the name changed.
    fn update(&mut self, item: &Item, active_queues: &HashSet<u64>) {
        let rec = item.rec.lock().clone();
        if rec.file_name != self.rec.file_name {
            self.lower_name = rec.file_name.to_lowercase();
            self.category = rec.category();
        }
        if rec.page_title != self.rec.page_title {
            self.lower_page = format!("{}\n{}", rec.page_title, rec.page_url).to_lowercase();
        }
        self.rec = rec;
        self.refresh_live(item, active_queues);
    }

    fn refresh_live(&mut self, item: &Item, active_queues: &HashSet<u64>) {
        self.running = item.is_running();
        let gone = item.is_missing() && self.rec.status == Status::Completed;
        self.unpacked = gone && self.rec.unpacked_to.as_deref().is_some_and(|f| std::path::Path::new(f).is_dir());
        self.missing = gone && !self.unpacked;
        let wait = item.retry_wait().filter(|_| !self.running);
        self.retry_at = wait.map(|w| w.1);
        self.retry_from = wait.map_or(0, |w| w.0);
        let jobs = item.post_jobs();
        self.busy = if self.rec.status != Status::Completed || self.missing {
            None
        } else if self.rec.checksum_checking {
            Some("busy.checksum")
        } else if jobs & crate::engine::JOB_UNPACK != 0 {
            Some("busy.unpack")
        } else if jobs & crate::engine::JOB_SCAN != 0 {
            Some("busy.scan")
        } else {
            None
        };
        self.speed = if self.running { item.stats.lock().speed } else { 0.0 };
        self.downloaded = self.rec.downloaded();
        self.waiting = !self.running
            && self.rec.status == Status::Stopped
            && !item.user_paused()
            && self.rec.queue_id.is_some_and(|q| active_queues.contains(&q));
    }

    /// Everything that affects filtering, counts or a non-live sort order.
    fn structural_key(&self) -> (u8, bool, bool, Option<u64>, Option<u64>, u64, Option<u64>) {
        let tags = self.rec.tags.iter().fold(0u64, |h, t| h.rotate_left(7) ^ crate::model::tag_id(t));
        (self.status_rank(), self.is_active(), self.running, self.rec.queue_id, self.rec.total_size, tags, self.rec.group.as_ref().map(|g| g.id))
    }

    pub fn progress(&self) -> Option<f32> {
        if self.rec.status == Status::Completed {
            return Some(1.0);
        }
        let total = self.rec.total_size?;
        if total == 0 {
            return Some(0.0);
        }
        Some((self.downloaded as f64 / total as f64).min(1.0) as f32)
    }

    pub fn is_failed(&self) -> bool {
        matches!(self.rec.status, Status::Failed(_))
    }

    /// The key (under `prefix`, "det" or "menu") for what starting it does: Retry after a
    /// failure, Start if it has nothing yet, otherwise Resume.
    pub fn start_key(&self, prefix: &str) -> String {
        let what = if self.is_failed() {
            "retry"
        } else if self.downloaded == 0 {
            "start"
        } else {
            "resume"
        };
        format!("{prefix}.{what}")
    }

    pub fn status_text(&self) -> &'static str {
        tr(match &self.rec.status {
            Status::Completed if self.missing => "st.missing",
            Status::Completed if self.unpacked => "st.unpacked",
            Status::Completed => "st.completed",
            Status::Failed(_) => "st.failed",
            Status::Connecting => "st.connecting",
            Status::Downloading => "st.downloading",
            Status::Stopped if self.running => "st.stopping",
            Status::Stopped if self.waiting => "st.queued",
            Status::Stopped if self.downloaded > 0 => "st.paused",
            Status::Stopped => "st.ready",
        })
    }

    /// For a download waiting for a set time (its own, or its queue's schedule): how much of
    /// the wait has passed, 0 to 1. A queue's wait is counted over the last day at most.
    pub fn start_wait(&self, queues: &[Queue], now: chrono::DateTime<chrono::Local>) -> Option<f32> {
        if self.rec.status != Status::Stopped || self.running || self.waiting {
            return None;
        }
        let (from, at) = match self.rec.start_at {
            Some(at) => (self.rec.start_set_at.unwrap_or(self.rec.added_at), at),
            None => {
                let q = self.rec.queue_id.and_then(|id| queues.iter().find(|q| q.id == id))?;
                if self.downloaded > 0 || !q.schedule.enabled || q.active {
                    return None;
                }
                let at = next_start(&q.schedule, now)?;
                (self.rec.added_at.max(at - 86_400), at)
            }
        };
        Some(part_of(from, at, now.timestamp()))
    }

    /// `status_text`, except that a download that hasn't started, waiting in a scheduled queue
    /// that isn't running yet, says when it starts ("Starts 02:00") instead of "Ready".
    pub fn status_label(&self, queues: &[Queue]) -> String {
        if let Some(at) = self.rec.start_at.filter(|_| self.rec.status == Status::Stopped && !self.running) {
            return crate::i18n::trf("q.sub_starts", &[("time", &crate::util::clock_time(at))]);
        }
        if self.rec.status == Status::Stopped && !self.running && !self.waiting && self.downloaded == 0 {
            if let Some(q) = self.rec.queue_id.and_then(|id| queues.iter().find(|q| q.id == id)) {
                if q.schedule.enabled && !q.active {
                    let time = format!("{:02}:{:02}", q.schedule.start_h, q.schedule.start_m);
                    return crate::i18n::trf("q.sub_starts", &[("time", &time)]);
                }
            }
        }
        self.status_text().to_string()
    }

    pub fn status_rank(&self) -> u8 {
        match &self.rec.status {
            Status::Downloading => 0,
            Status::Connecting => 1,
            Status::Stopped if self.waiting => 2,
            Status::Stopped => 3,
            Status::Failed(_) => 4,
            Status::Completed => 5,
        }
    }

    pub fn eta(&self) -> Option<f64> {
        let total = self.rec.total_size?;
        if !self.running || self.speed < 1.0 {
            return None;
        }
        Some(total.saturating_sub(self.downloaded) as f64 / self.speed)
    }

    pub fn is_active(&self) -> bool {
        self.running || matches!(self.rec.status, Status::Downloading | Status::Connecting)
    }
}

pub(crate) fn status_color(pal: &Palette, r: &RowData) -> Color32 {
    match &r.rec.status {
        Status::Completed if r.missing => pal.warning,
        Status::Completed => pal.success,
        Status::Failed(_) => pal.danger,
        Status::Downloading => pal.accent_text,
        Status::Connecting => lerp_color(pal.accent_text, pal.text_dim, 0.35),
        Status::Stopped if r.waiting || r.running => pal.text_dim,
        Status::Stopped if r.downloaded > 0 => pal.warning,
        Status::Stopped => pal.text_dim,
    }
}

/// `status_color` for a progress bar: the brighter shape versions of the status colours.
pub(crate) fn status_bar_color(pal: &Palette, r: &RowData) -> Color32 {
    match &r.rec.status {
        Status::Completed if r.missing => pal.warning_bar,
        Status::Completed => pal.success_bar,
        Status::Failed(_) => pal.danger_bar,
        Status::Downloading | Status::Connecting => pal.accent,
        Status::Stopped if r.running => pal.accent,
        Status::Stopped if r.downloaded > 0 && !r.waiting && !r.running => pal.warning_bar,
        Status::Stopped => pal.text_dim,
    }
}

#[derive(Default)]
pub(crate) struct Counts {
    pub all: usize,
    pub active: usize,
    pub done: usize,
    pub unfinished: usize,
    pub waiting: usize,
    /// Failed downloads waiting for their automatic retry.
    pub retrying: usize,
    /// Failed downloads that aren't running again yet.
    pub failed: usize,
    pub categories: HashMap<Category, usize>,
    /// Tag name (first spelling) and how many downloads have it, by name.
    pub tags: Vec<(String, usize)>,
    pub queues: HashMap<u64, usize>,
    /// Per queue: the downloads that starting it would run (not running, not finished or failed).
    pub queue_ready: HashMap<u64, usize>,
}

#[derive(Default)]
pub(crate) struct RowCache {
    generation: Option<u64>,
    queue_sig: Vec<u64>,
    pub items: Vec<Arc<Item>>,
    versions: Vec<u64>,
    was_running: Vec<bool>,
    /// Indices of the rows that were running at the last full check.
    running_idx: Vec<usize>,
    /// `engine::changes()` at the last full check; while it stays the same, only running rows
    /// need updating (a long history would otherwise cost a pass over every download per frame).
    changes_seen: Option<u64>,
    pub rows: Vec<RowData>,
    pub index: HashMap<u64, usize>,
    /// Bumped by structural changes (status, queue, running state, size, list membership).
    rev: u64,
    /// Bumped by live changes only (progress, speed).
    live_rev: u64,
    counts_rev: Option<u64>,
    /// When queued downloads should start and finish (see `expect`), redone every other second.
    pub expected: HashMap<u64, super::expect::Expected>,
    expected_at: f64,
    /// True on frames where every row was rebuilt (downloads added or removed).
    pub rebuilt: bool,
    pub counts: Counts,
    pub total_speed: f64,
    pub any_running: bool,
    view_key: Option<(u64, Filter, String, SortKey, bool, u8, i32, crate::model::SmartFilter, Vec<u64>, Vec<u64>)>,
    view_live_rev: u64,
    view_live_at: f64,
    /// The list's lines, top to bottom.
    pub lines: Vec<Line>,
    /// What each line is selected and scrolled to by: a download's id, or a group's key.
    pub line_keys: Vec<u64>,
    /// The groups among those lines.
    pub sets: Vec<Set>,
    /// Every download the lines stand for, a shut group's files among them, in order.
    pub visible_ids: Vec<u64>,
    /// Places in `lines` of the running downloads, so finding those out of view doesn't walk
    /// the whole list every frame.
    pub visible_running: Vec<usize>,
    /// While sorted by date added: each line's date group, and how many downloads each group
    /// has (folded groups included).
    pub groups: Option<Groups>,
}

#[derive(Default)]
pub(crate) struct Groups {
    pub of_visible: Vec<u8>,
    pub counts: [usize; GROUP_COUNT],
    /// A running download left out because its group is folded.
    pub hidden_running: Option<u64>,
}

pub(crate) const GROUP_COUNT: usize = 6;
/// The first four are dates added; the last two sit at the head of the trail, ahead of them.
pub(crate) const GROUP_KEYS: [&str; GROUP_COUNT] = ["grp.today", "grp.yesterday", "grp.week", "grp.earlier", "grp.next", "grp.now"];
pub(crate) const GROUP_NEXT: u8 = 4;
pub(crate) const GROUP_NOW: u8 = 5;

/// Where a group comes, newest first: Up next, Now, then today back to earlier.
pub(crate) fn group_place(grp: u8) -> u8 {
    match grp {
        GROUP_NEXT => 0,
        GROUP_NOW => 1,
        g => g + 2,
    }
}

/// How far `now` is from `from` towards `to`, 0 to 1.
pub(crate) fn part_of(from: i64, to: i64, now: i64) -> f32 {
    ((now - from) as f64 / (to - from).max(1) as f64).clamp(0.0, 1.0) as f32
}

/// When a schedule next starts, on one of its days, after `now`.
pub(super) fn next_start(s: &crate::model::Schedule,now: chrono::DateTime<chrono::Local>) -> Option<i64> {
    use chrono::Datelike;
    (0..=7)
        .filter_map(|d| {
            let day = now.date_naive() + chrono::Duration::days(d);
            if !s.days[day.weekday().num_days_from_monday() as usize] {
                return None;
            }
            day.and_hms_opt(s.start_h as u32, s.start_m as u32, 0)?.and_local_timezone(chrono::Local).earliest()
        })
        .find(|t| *t > now)
        .map(|t| t.timestamp())
}

#[cfg(test)]
mod wait_tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn a_schedule_starts_next_on_one_of_its_days() {
        // Thursday 2026-12-24, 12:00.
        let now = chrono::Local.with_ymd_and_hms(2026, 12, 24, 12, 0, 0).unwrap();
        let mut s = crate::model::Schedule { start_h: 14, start_m: 0, ..Default::default() };
        assert_eq!(next_start(&s, now), Some(now.timestamp() + 2 * 3600));
        s.start_h = 9;
        assert_eq!(next_start(&s, now), Some(now.timestamp() + 21 * 3600));
        // Mondays only: the 28th.
        s.days = [true, false, false, false, false, false, false];
        assert_eq!(next_start(&s, now), Some(now.timestamp() + 4 * 86_400 - 3 * 3600));
        s.days = [false; 7];
        assert_eq!(next_start(&s, now), None);
        assert_eq!(part_of(100, 200, 150), 0.5);
        assert_eq!(part_of(100, 100, 150), 1.0);
    }
}

/// The group a download belongs to. `scheduled` are the queues that will start by schedule.
fn group_of(r: &RowData, scheduled: &[u64], today: chrono::NaiveDate) -> u8 {
    if r.is_active() {
        return GROUP_NOW;
    }
    let held = r.rec.status == Status::Stopped
        && (r.waiting || r.rec.start_at.is_some() || r.downloaded == 0 && r.rec.queue_id.is_some_and(|q| scheduled.contains(&q)));
    if held {
        GROUP_NEXT
    } else {
        date_group(r.rec.added_at, today)
    }
}

/// Which date group a download added at `ts` falls in: 0 today, 1 yesterday, 2 the 5 days
/// before, 3 earlier.
pub(crate) fn date_group(ts: i64, today: chrono::NaiveDate) -> u8 {
    let Some(d) = chrono::DateTime::from_timestamp(ts, 0).map(|d| d.with_timezone(&chrono::Local).date_naive()) else { return 3 };
    match (today - d).num_days() {
        i64::MIN..=0 => 0,
        1 => 1,
        2..=6 => 2,
        _ => 3,
    }
}

impl RowCache {
    pub fn row(&self, id: u64) -> Option<&RowData> {
        self.index.get(&id).map(|&i| &self.rows[i])
    }

    pub fn item(&self, id: u64) -> Option<&Arc<Item>> {
        self.index.get(&id).map(|&i| &self.items[i])
    }

    pub fn refresh_expected(&mut self, queues: &[Queue], settings: &crate::model::Settings, now: f64) {
        // The speed wanders all the time; the times needn't follow every frame.
        if now - self.expected_at >= 2.0 || self.rebuilt {
            self.expected_at = now;
            self.expected = super::expect::expected(&self.rows, queues, settings, self.total_speed, chrono::Local::now());
        }
    }

    /// Bumped whenever rows change structurally (status, membership, tags...).
    pub fn rev(&self) -> u64 {
        self.rev
    }

    /// Whether the list shows anything for the trail to run through.
    pub fn has_trail(&self) -> bool {
        !self.lines.is_empty() || self.groups.as_ref().is_some_and(|g| g.counts.iter().any(|c| *c > 0))
    }

    /// The rows of running downloads.
    pub fn running_rows(&self) -> impl Iterator<Item = &RowData> {
        self.running_idx.iter().map(|&i| &self.rows[i])
    }

    pub fn refresh(&mut self, engine: &Engine, queues: &[Queue]) {
        let active: HashSet<u64> = queues.iter().filter(|q| q.active).map(|q| q.id).collect();
        let mut sig: Vec<u64> = active.iter().copied().collect();
        sig.sort_unstable();
        let generation = engine.generation();
        // Read before looking at the rows: a change made while they're read shows next frame.
        let changes = crate::engine::changes();
        let mut full = true;
        self.rebuilt = false;

        let generation_changed = self.generation != Some(generation);
        if generation_changed && self.try_append(engine, &active) {
            // New downloads were appended at the end: only they needed building.
            self.generation = Some(generation);
            self.rev += 1;
            self.rebuilt = true;
        } else if !generation_changed && sig != self.queue_sig {
            // A queue started or stopped: only the "queued" flags change, no records are copied.
            for (row, item) in self.rows.iter_mut().zip(&self.items) {
                row.waiting = !row.running
                    && row.rec.status == Status::Stopped
                    && !item.user_paused()
                    && row.rec.queue_id.is_some_and(|q| active.contains(&q));
            }
            self.queue_sig = sig.clone();
            self.rev += 1;
        }
        if self.generation != Some(generation) || sig != self.queue_sig {
            // Downloads were removed (or the list changed in another way): rebuild everything.
            self.items = engine.items();
            self.rows = self.items.iter().map(|it| RowData::build(it, &active)).collect();
            self.versions = self.items.iter().map(|it| it.version()).collect();
            self.was_running = self.rows.iter().map(|r| r.running).collect();
            self.index = self.rows.iter().enumerate().map(|(i, r)| (r.id, i)).collect();
            self.generation = Some(generation);
            self.queue_sig = sig;
            self.rev += 1;
            self.rebuilt = true;
        } else if self.changes_seen == Some(changes) {
            // Nothing changed anywhere: only running rows move (progress and speed).
            full = false;
            for k in 0..self.running_idx.len() {
                let i = self.running_idx[k];
                let item = &self.items[i];
                let before = self.rows[i].structural_key();
                self.rows[i].update(item, &active);
                if self.rows[i].structural_key() != before {
                    self.rev += 1;
                } else {
                    self.live_rev += 1;
                }
            }
        } else {
            for i in 0..self.items.len() {
                let item = &self.items[i];
                let running = item.is_running();
                let version = item.version();
                // Idle rows (the vast majority of a long history) are skipped entirely.
                if !running && !self.was_running[i] && version == self.versions[i] {
                    continue;
                }
                let before = self.rows[i].structural_key();
                self.rows[i].update(item, &active);
                if self.rows[i].structural_key() != before {
                    self.rev += 1;
                } else {
                    self.live_rev += 1;
                }
                self.versions[i] = version;
                self.was_running[i] = running;
            }
        }

        self.changes_seen = Some(changes);
        if full {
            self.running_idx = self.was_running.iter().enumerate().filter(|(_, r)| **r).map(|(i, _)| i).collect();
        }
        self.total_speed = 0.0;
        self.any_running = !self.running_idx.is_empty();
        for &i in &self.running_idx {
            self.total_speed += self.rows[i].speed;
        }

        if self.counts_rev != Some(self.rev) {
            let mut c = Counts { all: self.rows.len(), ..Default::default() };
            let mut tags: HashMap<u64, (String, usize)> = HashMap::new();
            for r in &self.rows {
                if r.is_active() {
                    c.active += 1;
                }
                if r.rec.status == Status::Completed {
                    c.done += 1;
                } else {
                    c.unfinished += 1;
                }
                if r.waiting {
                    c.waiting += 1;
                }
                if r.retry_at.is_some() {
                    c.retrying += 1;
                }
                if r.is_failed() && !r.running {
                    c.failed += 1;
                }
                *c.categories.entry(r.category).or_default() += 1;
                if let Some(q) = r.rec.queue_id {
                    *c.queues.entry(q).or_default() += 1;
                    if !r.running && r.rec.status == Status::Stopped {
                        *c.queue_ready.entry(q).or_default() += 1;
                    }
                }
                for t in &r.rec.tags {
                    let id = crate::model::tag_id(t);
                    match tags.get_mut(&id) {
                        Some((_, n)) => *n += 1,
                        None => {
                            tags.insert(id, (t.clone(), 1));
                        }
                    }
                }
            }
            let mut tags: Vec<(String, usize)> = tags.into_values().collect();
            tags.sort_by_key(|(n, _)| n.to_lowercase());
            c.tags = tags;
            self.counts = c;
            self.counts_rev = Some(self.rev);
        }
    }

    /// Appends rows for downloads added since the last refresh. Returns false (so the caller
    /// rebuilds) unless the engine's list is exactly the cached list plus new entries.
    fn try_append(&mut self, engine: &Engine, active: &HashSet<u64>) -> bool {
        if self.generation.is_none() || self.items.is_empty() {
            return false;
        }
        let items = engine.items();
        let old = self.items.len();
        let same_prefix = items.len() > old
            && items[0].id == self.items[0].id
            && items[old - 1].id == self.items[old - 1].id;
        if !same_prefix {
            return false;
        }
        for item in &items[old..] {
            let row = RowData::build(item, active);
            self.index.insert(row.id, self.rows.len());
            self.versions.push(item.version());
            self.was_running.push(row.running);
            self.rows.push(row);
        }
        self.items = items;
        true
    }

    /// Every finished download, whatever the view shows.
    pub fn finished_ids(&self) -> Vec<u64> {
        self.rows.iter().filter(|r| r.rec.status == Status::Completed).map(|r| r.id).collect()
    }

    /// The downloads a line stands for: its own, or all of a group's.
    pub fn line_ids(&self, k: usize) -> Vec<u64> {
        match self.lines[k] {
            Line::Row(i) | Line::File(i, _) => vec![self.rows[i].id],
            Line::Head(s) => self.sets[s].rows.iter().map(|&i| self.rows[i].id).collect(),
        }
    }

    /// The line with this key, or else the one that stands for this download (a shut group's
    /// row, for a file inside it).
    pub fn line_of(&self, key: u64) -> Option<usize> {
        self.line_keys.iter().position(|k| *k == key).or_else(|| {
            let i = *self.index.get(&key)?;
            self.lines.iter().position(|l| matches!(l, Line::Head(s) if self.sets[*s].rows.contains(&i)))
        })
    }

    /// The group (as shown) a download or group key belongs to.
    pub fn set_of(&self, key: u64) -> Option<&Set> {
        match key_group(key) {
            Some(g) => self.sets.iter().find(|s| s.id == g),
            None => {
                let i = *self.index.get(&key)?;
                self.sets.iter().find(|s| s.rows.contains(&i))
            }
        }
    }

    /// Recomputes the filtered, sorted view only when its inputs changed. Live sort keys
    /// (progress, speed) re-sort at most four times a second so rows don't jitter.
    /// `expanded` are the groups that show their files: open, or still closing.
    #[allow(clippy::too_many_arguments)]
    pub fn update_view(&mut self, filter: Filter, search: &str, smart: &crate::model::SmartFilter, sort: (SortKey, bool), collapsed: u8, expanded: &HashSet<u64>, queues: &[Queue], now: f64) {
        use chrono::Datelike;
        let today = chrono::Local::now().date_naive();
        let scheduled: Vec<u64> = queues.iter().filter(|q| q.schedule.enabled && !q.active).map(|q| q.id).collect();
        let mut open: Vec<u64> = expanded.iter().copied().collect();
        open.sort_unstable();
        let key = (self.rev, filter, search.trim().to_lowercase(), sort.0, sort.1, collapsed, today.num_days_from_ce(), smart.clone(), scheduled.clone(), open);
        let now_unix = crate::util::now_unix();
        let today_start = today.and_hms_opt(0, 0, 0).and_then(|d| d.and_local_timezone(chrono::Local).single()).map_or(now_unix - 86_400, |d| d.timestamp());
        let live_sort = matches!(sort.0, SortKey::Progress | SortKey::Speed);
        let live_stale = live_sort && self.view_live_rev != self.live_rev && now - self.view_live_at > 0.25;
        if self.view_key.as_ref() == Some(&key) && !live_stale {
            return;
        }
        let q = &key.2;
        let rows = &self.rows;
        let matching = (0..rows.len()).filter(|&i| {
            let r = &rows[i];
            matches_filter(filter, r)
                && (!smart.is_active() || smart.matches(r.rec.total_size, r.rec.added_at, &r.host.to_lowercase(), now_unix, today_start))
                && (q.is_empty()
                    || r.lower_name.contains(q.as_str())
                    || r.lower_url.contains(q.as_str())
                    || r.lower_page.contains(q.as_str())
                    || r.rec.group.as_ref().is_some_and(|g| g.name.to_lowercase().contains(q.as_str()))
                    // Tags too; "#work" looks for the tag only.
                    || r.rec.tags.iter().any(|t| {
                        let t = t.to_lowercase();
                        match q.strip_prefix('#') {
                            Some(tq) => t.starts_with(tq),
                            None => t.contains(q.as_str()),
                        }
                    }))
        });
        // What gets sorted: a download, or the files of a group together.
        let mut entries: Vec<Vec<usize>> = Vec::new();
        let mut of_group: HashMap<u64, usize> = HashMap::new();
        for i in matching {
            match rows[i].rec.group.as_ref() {
                Some(g) => match of_group.get(&g.id) {
                    Some(&e) => entries[e].push(i),
                    None => {
                        of_group.insert(g.id, entries.len());
                        entries.push(vec![i]);
                    }
                },
                None => entries.push(vec![i]),
            }
        }
        let (sort_key, asc) = sort;
        let mut sorted: Vec<Entry> = entries.into_iter().map(|members| Entry::new(rows, members, &scheduled, today)).collect();
        sorted.sort_by(|a, b| {
            let o = match sort_key {
                SortKey::Name => a.name.cmp(&b.name),
                SortKey::Size => a.size.cmp(&b.size),
                SortKey::Progress => a.progress.partial_cmp(&b.progress).unwrap_or(Ordering::Equal),
                SortKey::Speed => a.speed.partial_cmp(&b.speed).unwrap_or(Ordering::Equal),
                SortKey::Status => a.rank.cmp(&b.rank),
                SortKey::Added => group_place(b.date)
                    .cmp(&group_place(a.date))
                    // "Up next" reads in the order its queue starts them, the next one on top.
                    .then_with(|| match a.date {
                        GROUP_NEXT => b.queue_key.cmp(&a.queue_key),
                        _ => a.added.cmp(&b.added),
                    }),
            }
            .then(a.id.cmp(&b.id));
            if asc {
                o
            } else {
                o.reverse()
            }
        });
        // Sorted by date added: headers for Today, Yesterday… and folded groups left out.
        let mut dates = (sort_key == SortKey::Added).then(Groups::default);
        let (mut lines, mut line_keys, mut sets, mut visible_ids) = (Vec::new(), Vec::new(), Vec::<Set>::new(), Vec::new());
        let mut visible_running = Vec::new();
        for e in sorted {
            if let Some(g) = dates.as_mut() {
                g.counts[e.date as usize] += e.rows.len();
                if collapsed & (1 << e.date) != 0 {
                    if let Some(&i) = e.rows.iter().find(|&&i| rows[i].running) {
                        g.hidden_running.get_or_insert(rows[i].id);
                    }
                    continue;
                }
            }
            visible_ids.extend(e.rows.iter().map(|&i| rows[i].id));
            let before = lines.len();
            // One file of a group on its own is an ordinary row.
            match rows[e.rows[0]].rec.group.as_ref().filter(|_| e.rows.len() > 1) {
                Some(group) => {
                    let s = sets.len();
                    if e.rows.iter().any(|&i| rows[i].running) {
                        visible_running.push(lines.len());
                    }
                    lines.push(Line::Head(s));
                    line_keys.push(group_key(group.id));
                    if expanded.contains(&group.id) {
                        for &i in &e.rows {
                            if rows[i].running {
                                visible_running.push(lines.len());
                            }
                            lines.push(Line::File(i, s));
                            line_keys.push(rows[i].id);
                        }
                    }
                    sets.push(Set { id: group.id, name: group.name.clone(), rows: e.rows });
                }
                None => {
                    let i = e.rows[0];
                    if rows[i].running {
                        visible_running.push(lines.len());
                    }
                    lines.push(Line::Row(i));
                    line_keys.push(rows[i].id);
                }
            }
            if let Some(g) = dates.as_mut() {
                g.of_visible.extend(std::iter::repeat_n(e.date, lines.len() - before));
            }
        }
        self.groups = dates;
        self.lines = lines;
        self.line_keys = line_keys;
        self.sets = sets;
        self.visible_ids = visible_ids;
        self.visible_running = visible_running;
        self.view_key = Some(key);
        self.view_live_rev = self.live_rev;
        self.view_live_at = now;
    }
}

/// A download, or a group's files, with what it is sorted by.
struct Entry {
    /// Oldest first.
    rows: Vec<usize>,
    name: String,
    size: Option<u64>,
    progress: Option<f32>,
    speed: f64,
    rank: u8,
    /// Its date group.
    date: u8,
    added: i64,
    queue_key: i64,
    id: u64,
}

impl Entry {
    fn new(rows: &[RowData], mut members: Vec<usize>, scheduled: &[u64], today: chrono::NaiveDate) -> Self {
        members.sort_by_key(|&i| rows[i].id);
        let first = &rows[members[0]];
        if members.len() == 1 {
            return Entry {
                name: first.lower_name.clone(),
                size: first.rec.total_size,
                progress: first.progress(),
                speed: first.speed,
                rank: first.status_rank(),
                date: group_of(first, scheduled, today),
                added: first.rec.added_at,
                queue_key: first.rec.queue_key(),
                id: first.id,
                rows: members,
            };
        }
        let summary = super::groups::Summary::of(members.iter().map(|&i| &rows[i]));
        let dates = members.iter().map(|&i| group_of(&rows[i], scheduled, today));
        // Under "Now" if anything in it is, else "Up next", else by when it was added.
        let date = dates.min_by_key(|&d| match d {
            GROUP_NOW => 0,
            GROUP_NEXT => 1,
            d => 2 + d,
        });
        Entry {
            name: first.rec.group.as_ref().map(|g| g.name.to_lowercase()).unwrap_or_default(),
            size: summary.sized.then_some(summary.size),
            progress: summary.progress(),
            speed: summary.speed,
            rank: members.iter().map(|&i| rows[i].status_rank()).min().unwrap_or(0),
            date: date.unwrap_or(0),
            added: summary.added,
            queue_key: members.iter().map(|&i| rows[i].rec.queue_key()).min().unwrap_or(0),
            id: first.id,
            rows: members,
        }
    }
}

fn matches_filter(filter: Filter, r: &RowData) -> bool {
    match filter {
        Filter::All => true,
        Filter::Active => r.is_active(),
        Filter::Completed => r.rec.status == Status::Completed,
        Filter::Unfinished => r.rec.status != Status::Completed,
        Filter::Category(c) => r.category == c,
        Filter::Queue(q) => r.rec.queue_id == Some(q),
        Filter::Tag(t) => r.rec.tags.iter().any(|x| crate::model::tag_id(x) == t),
        // Resolved to the view's own choice before it gets here.
        Filter::View(_) => true,
    }
}

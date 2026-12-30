//! Task groups: several downloads added together, shown as one row whose files hang on a
//! branch of the trail. This is the part with no drawing in it: what the list's lines are,
//! where they go while a group opens, and what a group's row says.

use super::rows::RowData;
use crate::model::Status;

/// A group line's key: its group id with this bit, so it can't be taken for a download's id.
const GROUP_KEY: u64 = 1 << 63;

pub(crate) fn group_key(group: u64) -> u64 {
    group | GROUP_KEY
}

pub(crate) fn key_group(key: u64) -> Option<u64> {
    (key & GROUP_KEY != 0).then_some(key & !GROUP_KEY)
}

/// One line of the list. Rows are indices into the row cache, sets into `RowCache::sets`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Line {
    Row(usize),
    /// A group's own row.
    Head(usize),
    /// A file of an open group (the row, and its set).
    File(usize, usize),
}

/// A group as the view shows it: only the files that match the view, oldest first.
pub(crate) struct Set {
    pub id: u64,
    pub name: String,
    pub rows: Vec<usize>,
}

/// Where the lines go.
#[derive(Default)]
pub(crate) struct Layout {
    pub ys: Vec<f32>,
    /// For a line in something opening or closing: the band (top, bottom) it shows in, and
    /// how open that is.
    pub bands: Vec<Option<(f32, f32, f32)>>,
    /// Date headings: where, which date group, how many downloads.
    pub heads: Vec<(f32, u8, usize)>,
    /// For a group's row: how much height its files take under it just now.
    pub reach: Vec<f32>,
    pub height: f32,
}

/// Date headings for `layout`, in the order shown.
pub(crate) struct Dates<'a> {
    pub of_line: &'a [u8],
    pub order: &'a [u8],
    pub counts: &'a [usize],
    /// How open each date group is, by group number.
    pub open: &'a [f32],
    pub head_h: f32,
}

/// Whole pixels while something is part open: on fractions, a row's text and boxes round
/// different ways.
fn part(full: f32, open: f32, ppp: f32) -> f32 {
    if open > 0.0 && open < 1.0 {
        (full * open * ppp).round() / ppp
    } else {
        full * open
    }
}

/// Where a list at `from` should end up so that a group just opened (its row at `top`, its
/// last file ending at `bottom`) is seen: as little further as that takes, on to the next
/// row's edge (`edges`, ascending), but never past the group's own row or the list's end.
pub(crate) fn reveal_to(from: f32, view: f32, top: f32, bottom: f32, edges: &[f32], max: f32) -> f32 {
    if top < from {
        return top.clamp(0.0, max);
    }
    let need = (bottom - view).min(top);
    if need <= from + 0.5 {
        return from;
    }
    edges.iter().copied().find(|e| *e >= need - 0.5).map_or(max, |e| e.min(top)).min(max)
}

/// Places every line. A group's files slide out from under its row as it opens, and a date
/// group's lines from under its heading; the two can happen at once.
pub(crate) fn layout(lines: &[Line], h: impl Fn(usize) -> f32, dates: Option<Dates>, set_open: impl Fn(usize) -> f32, ppp: f32) -> Layout {
    let n = lines.len();
    let mut out = Layout { ys: vec![0.0; n], bands: vec![None; n], reach: vec![0.0; n], ..Default::default() };
    // Lays lines `from..to` out from 0 and returns their height; positions are moved after.
    let body = |out: &mut Layout, from: usize, to: usize| {
        let (mut y, mut k) = (0.0, from);
        while k < to {
            out.ys[k] = y;
            y += h(k);
            let Line::Head(s) = lines[k] else {
                k += 1;
                continue;
            };
            let head = k;
            let mut end = k + 1;
            while end < to && matches!(lines[end], Line::File(_, f) if f == s) {
                end += 1;
            }
            let full: f32 = (head + 1..end).map(&h).sum();
            let open = set_open(s).clamp(0.0, 1.0);
            let shown = part(full, open, ppp);
            let mut local = 0.0;
            for j in head + 1..end {
                out.ys[j] = y + local - (full - shown);
                local += h(j);
                if open < 1.0 {
                    out.bands[j] = Some((y, y + shown, open));
                }
            }
            out.reach[head] = shown;
            y += shown;
            k = end;
        }
        y
    };
    let Some(d) = dates else {
        out.height = body(&mut out, 0, n);
        return out;
    };
    let (mut y, mut k) = (0.0, 0);
    for &grp in d.order {
        let count = d.counts[grp as usize];
        if count == 0 {
            continue;
        }
        out.heads.push((y, grp, count));
        y += d.head_h;
        let mut end = k;
        while end < n && d.of_line[end] == grp {
            end += 1;
        }
        let full = body(&mut out, k, end);
        let open = d.open[grp as usize];
        let shown = part(full, open, ppp);
        let shift = full - shown;
        for j in k..end {
            out.ys[j] += y - shift;
            let inner = out.bands[j].map(|(a, b, o)| (a + y - shift, b + y - shift, o));
            out.bands[j] = match inner {
                _ if open >= 1.0 => inner,
                Some((a, b, o)) => Some((a.max(y), b.min(y + shown).max(a.max(y)), o * open)),
                None => Some((y, y + shown, open)),
            };
        }
        y += shown;
        k = end;
    }
    out.height = y;
    out
}

/// What a group's row shows, worked out from its files.
pub(crate) struct Summary {
    pub files: usize,
    pub done: usize,
    pub failed: usize,
    pub running: usize,
    /// Why the first failed file failed.
    pub error: Option<String>,
    /// The sum of the known sizes, and whether all are known.
    pub size: u64,
    pub sized: bool,
    pub downloaded: u64,
    pub speed: f64,
    pub added: i64,
    /// The site all the files come from, if it is one.
    pub host: Option<String>,
}

impl Summary {
    pub fn of<'a>(rows: impl IntoIterator<Item = &'a RowData>) -> Self {
        let mut s = Summary { files: 0, done: 0, failed: 0, running: 0, error: None, size: 0, sized: true, downloaded: 0, speed: 0.0, added: i64::MAX, host: None };
        let mut mixed = false;
        for r in rows {
            s.files += 1;
            match &r.rec.status {
                Status::Completed => s.done += 1,
                Status::Failed(e) if !r.running => {
                    s.failed += 1;
                    s.error.get_or_insert_with(|| e.clone());
                }
                _ => {}
            }
            if r.is_active() {
                s.running += 1;
            }
            match r.rec.total_size {
                Some(t) => s.size += t,
                None => s.sized = false,
            }
            s.downloaded += r.downloaded;
            s.speed += r.speed;
            s.added = s.added.min(r.rec.added_at);
            match &s.host {
                None if !mixed => s.host = Some(r.host.clone()),
                Some(h) if *h != r.host => {
                    s.host = None;
                    mixed = true;
                }
                _ => {}
            }
        }
        s
    }

    pub fn finished(&self) -> bool {
        self.files > 0 && self.done == self.files
    }

    /// The part of the whole that is here, when every size is known.
    pub fn progress(&self) -> Option<f32> {
        if self.finished() {
            return Some(1.0);
        }
        (self.sized && self.size > 0).then(|| (self.downloaded as f64 / self.size as f64).min(1.0) as f32)
    }

    pub fn eta(&self) -> Option<f64> {
        (self.sized && self.running > 0 && self.speed >= 1.0).then(|| self.size.saturating_sub(self.downloaded) as f64 / self.speed)
    }
}

/// One stretch of a group's bar per file: where it starts and how wide it is, in a bar of
/// `width`, as large as its file. None when there are too many files to tell apart.
pub(crate) fn stretches(sizes: &[Option<u64>], width: f32) -> Option<Vec<(f32, f32)>> {
    const GAP: f32 = 2.0;
    const LEAST: f32 = 3.0;
    let n = sizes.len();
    let room = width - GAP * n.saturating_sub(1) as f32;
    if n == 0 || room < LEAST * n as f32 {
        return None;
    }
    // A file of unknown size takes an average share.
    let known: Vec<f64> = sizes.iter().flatten().map(|&s| s as f64).collect();
    let average = if known.is_empty() { 1.0 } else { (known.iter().sum::<f64>() / known.len() as f64).max(1.0) };
    let weights: Vec<f64> = sizes.iter().map(|s| s.map_or(average, |s| s as f64)).collect();
    let total = weights.iter().sum::<f64>().max(1.0);
    let spare = room - LEAST * n as f32;
    let mut x = 0.0;
    Some(
        weights
            .iter()
            .map(|w| {
                let wide = LEAST + spare * (w / total) as f32;
                let at = x;
                x += wide + GAP;
                (at, wide)
            })
            .collect(),
    )
}

/// A name to offer for a group of links: the start their file names share, else their site.
pub(crate) fn suggest_name(names: &[String], host: &str) -> String {
    let mut prefix: Option<&str> = names.first().map(String::as_str);
    for name in names.iter().skip(1) {
        let Some(p) = prefix else { break };
        let same: usize = p.chars().zip(name.chars()).take_while(|(a, b)| a == b).map(|(a, _)| a.len_utf8()).sum();
        prefix = Some(&p[..same]);
    }
    // Numbers at the end are where the files differ, not part of the name.
    let prefix = prefix.unwrap_or_default().trim_end_matches(|c: char| c.is_ascii_digit() || " -_.([".contains(c));
    if prefix.chars().count() >= 3 {
        prefix.replace('_', " ")
    } else {
        host.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opening_a_group_scrolls_once_to_a_whole_row() {
        let edges = [0.0, 50.0, 100.0, 140.0, 180.0, 220.0, 270.0];
        // It all fits where the list is: nothing moves.
        assert_eq!(reveal_to(0.0, 300.0, 50.0, 220.0, &edges, 100.0), 0.0);
        // 60 more is needed: on to the next edge.
        assert_eq!(reveal_to(0.0, 160.0, 100.0, 220.0, &edges, 160.0), 100.0);
        // Never past the group's own row, however many files it has.
        assert_eq!(reveal_to(0.0, 100.0, 50.0, 220.0, &edges, 220.0), 50.0);
        // The last thing in the list ends at the list's end.
        assert_eq!(reveal_to(0.0, 200.0, 180.0, 270.0, &edges, 82.0), 82.0);
        // A group row above the view comes into it.
        assert_eq!(reveal_to(140.0, 200.0, 50.0, 180.0, &edges, 160.0), 50.0);
    }

    #[test]
    fn a_group_opens_like_a_drawer_under_its_row() {
        let lines = [Line::Head(0), Line::File(0, 0), Line::File(1, 0), Line::Row(2)];
        let h = |k: usize| if matches!(lines[k], Line::File(..)) { 40.0 } else { 52.0 };
        let shut = layout(&lines, h, None, |_| 0.0, 1.0);
        assert_eq!((shut.ys[3], shut.height, shut.reach[0]), (52.0, 104.0, 0.0));
        let half = layout(&lines, h, None, |_| 0.5, 1.0);
        // The last file is the one peeking out from under the row.
        assert_eq!((half.ys[1], half.ys[2], half.ys[3]), (12.0, 52.0, 92.0));
        assert_eq!(half.bands[1], Some((52.0, 92.0, 0.5)));
        let open = layout(&lines, h, None, |_| 1.0, 1.0);
        assert_eq!((open.ys[1], open.ys[3], open.height, open.reach[0]), (52.0, 132.0, 184.0, 80.0));
        assert!(open.bands.iter().all(Option::is_none));
    }

    #[test]
    fn a_date_group_folds_an_open_group_with_it() {
        let lines = [Line::Head(0), Line::File(0, 0), Line::Row(1)];
        let h = |k: usize| if matches!(lines[k], Line::File(..)) { 40.0 } else { 50.0 };
        let dates = |open: &'static [f32]| Dates { of_line: &[2, 2, 3], order: &[2, 3], counts: &[0, 0, 1, 1], open, head_h: 30.0 };
        let open = layout(&lines, h, Some(dates(&[1.0; 4])), |_| 1.0, 1.0);
        assert_eq!((open.ys.clone(), open.height), (vec![30.0, 80.0, 150.0], 200.0));
        let folded = layout(&lines, h, Some(dates(&[1.0, 1.0, 0.0, 1.0])), |_| 1.0, 1.0);
        assert_eq!((folded.ys[2], folded.height), (60.0, 110.0));
        assert_eq!(folded.bands[1], Some((30.0, 30.0, 0.0)));
    }

    #[test]
    fn stretches_are_as_wide_as_their_files() {
        let s = stretches(&[Some(100), Some(300)], 100.0).unwrap();
        assert_eq!(s[0].0, 0.0);
        assert!(s[1].1 > s[0].1 * 2.0);
        assert!((s[1].0 + s[1].1 - 100.0).abs() < 0.01);
        assert!(stretches(&[Some(1); 200], 100.0).is_none());
    }

    #[test]
    fn a_group_name_comes_from_the_file_names() {
        let names = |n: &[&str]| n.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(suggest_name(&names(&["holiday_01.jpg", "holiday_02.jpg"]), "x.org"), "holiday");
        assert_eq!(suggest_name(&names(&["a.zip", "b.zip"]), "x.org"), "x.org");
    }

    #[test]
    fn a_group_key_is_not_a_download_id() {
        assert_eq!(key_group(group_key(7)), Some(7));
        assert_eq!(key_group(7), None);
    }
}

use super::anim::{self, fade, lerp_color};
use super::app::{status_color, Action, App, Filter, RowCache, RowData, SortKey, LAUNCH_FLIGHT};
use super::groups::{self, Line};
use super::rows::{GROUP_NEXT, GROUP_NOW};
use super::theme::Palette;
use super::trail::{self, Stop};
use super::widgets::{self, paint_text, Icon, Kind};
use crate::i18n::{tr, trf};
use crate::model::{ColumnPref, Status};
use crate::util;
use egui::{
    pos2, vec2, Align2, CursorIcon, FontId, Id, Modifiers, Pos2, Rect, RichText, ScrollArea, Sense, Shape,
    Stroke, StrokeKind, Ui,
};

/// Where the first-run checklist points for the browser extension.
const EXTENSION_URL: &str = "https://github.com/smirsyad/downtrail#browser-extension";

const ROW_H: f32 = 52.0;
/// Row height with Settings → Appearance → Compact list.
const ROW_H_COMPACT: f32 = 38.0;
/// A file on a group's branch.
const CHILD_H: f32 = 40.0;
const CHILD_H_COMPACT: f32 = 30.0;
const HEADER_H: f32 = 30.0;
/// A date group's heading in the list (Today, Yesterday…).
const GROUP_H: f32 = 30.0;

#[derive(Clone, Copy)]
pub(crate) struct Col {
    pub key: Option<SortKey>,
    pub title: &'static str,
    pub x: f32,
    pub w: f32,
    /// 1 when fully shown; between 0 and 1 while the column folds away or comes back as the
    /// window narrows or widens.
    pub vis: f32,
}

/// The columns after Name, in their default order and widths.
const COLUMN_DEFS: [(&str, Option<SortKey>, f32); 6] = [
    ("col.size", Some(SortKey::Size), 108.0),
    ("col.progress", Some(SortKey::Progress), 180.0),
    ("col.speed", Some(SortKey::Speed), 96.0),
    ("col.eta", None, 82.0),
    ("col.status", Some(SortKey::Status), 122.0),
    ("col.added", Some(SortKey::Added), 112.0),
];
const NAME_MIN_W: f32 = 220.0;

/// The user's column layout, completed with any column it doesn't mention.
pub(crate) fn column_prefs(saved: &[ColumnPref]) -> Vec<ColumnPref> {
    let mut out: Vec<ColumnPref> = saved.iter().filter(|p| COLUMN_DEFS.iter().any(|d| d.0 == p.key)).cloned().collect();
    for (key, _, w) in COLUMN_DEFS {
        if !out.iter().any(|p| p.key == key) {
            // The mark on the trail says the state; the words are there for who wants them.
            out.push(ColumnPref { key: key.to_string(), width: w, visible: key != "col.status" });
        }
    }
    out
}

/// "Added" beside the trail, then Name (it takes the remaining width), then the other visible
/// columns in the user's order. When the window is too narrow, columns are dropped.
/// A ui to paint a row in that takes no room in the list: `Ui::scope` would add its spacing
/// to the list's height, which then changed (and the scroll with it) as the rows settled.
fn aside(ui: &mut Ui) -> Ui {
    ui.new_child(egui::UiBuilder::new())
}

fn columns(ctx: &egui::Context, width: f32, prefs: &[ColumnPref]) -> Vec<Col> {
    let all: Vec<(&'static str, Option<SortKey>, f32)> = prefs
        .iter()
        .filter(|p| p.visible)
        .filter_map(|p| COLUMN_DEFS.iter().find(|d| d.0 == p.key).map(|d| (d.0, d.1, p.width)))
        .collect();
    let mut used = all.clone();
    // Too narrow for all of them: drop the least important first (when added, time left,
    // speed…), keeping progress and status to the last.
    const DROP_ORDER: [&str; 6] = ["col.added", "col.eta", "col.speed", "col.size", "col.status", "col.progress"];
    for key in DROP_ORDER {
        let sum: f32 = used.iter().map(|c| if c.0 == "col.added" { trail::ADDED_W } else { c.2 }).sum();
        if sum + LEAD + TAIL + NAME_MIN_W <= width {
            break;
        }
        used.retain(|c| c.0 != key);
    }
    // Columns fold away (and come back) smoothly instead of popping as the width changes.
    let shown: Vec<(&'static str, Option<SortKey>, f32, f32)> = all
        .into_iter()
        .filter_map(|(title, key, w)| {
            let keep = used.iter().any(|u| u.0 == title);
            let v = anim::ease_in_out(anim::timed_toggle(ctx, egui::Id::new(("col_fit", title)), keep, anim::MOVE));
            let w = if title == "col.added" { trail::ADDED_W } else { w };
            (v > 0.005).then_some((title, key, w * v, v))
        })
        .collect();
    let fixed: f32 = shown.iter().map(|c| c.2).sum();
    let name_w = (width - fixed - LEAD - TAIL).max(NAME_MIN_W);
    // "Added" always leads, beside the line, wherever the saved order has it.
    let mut cols = Vec::new();
    let mut x = LEAD;
    if let Some(&(title, key, w, vis)) = shown.iter().find(|c| c.0 == "col.added") {
        cols.push(Col { key, title, x, w, vis });
        x += w;
    }
    cols.push(Col { key: Some(SortKey::Name), title: "col.name", x, w: name_w, vis: 1.0 });
    x += name_w;
    for (title, key, w, vis) in shown.into_iter().filter(|c| c.0 != "col.added") {
        cols.push(Col { key, title, x, w, vis });
        x += w;
    }
    cols
}

/// Before the first column, for the marks.
const LEAD: f32 = trail::INSET - 2.0;
/// Room after the last column for the button that appears on hover.
const TAIL: f32 = 46.0;

/// When a download was added, short: the time today, the day this year, else the year.
pub(super) fn added_short(ts: i64) -> String {
    use chrono::Datelike;
    let now = chrono::Local::now();
    chrono::DateTime::from_timestamp(ts, 0)
        .map(|d| {
            let d = d.with_timezone(&chrono::Local);
            let format = if d.date_naive() == now.date_naive() {
                "%H:%M"
            } else if d.year() != now.year() {
                "%Y"
            } else if crate::i18n::current() == crate::i18n::Language::En {
                "%b %d"
            } else {
                "%m-%d"
            };
            d.format(format).to_string()
        })
        .unwrap_or_default()
}

/// A checksum mark stamping in: its scale (overshooting, then settling) and, for a mismatch,
/// a sideways shake. `t` from `widgets::appear_t`.
fn stamp(t: f32, ok: bool) -> (f32, f32) {
    if t >= 1.0 {
        return (1.0, 0.0);
    }
    if ok {
        (anim::ease_out_back(t).max(0.05), 0.0)
    } else {
        (1.0, (t * std::f32::consts::PI * 6.0).sin() * (1.0 - t) * 4.0)
    }
}

/// The animated "how open" value of a date group (shared by the list and the row cache).
pub(crate) fn group_open_id(grp: u8) -> Id {
    Id::new(("group_head", grp)).with("o")
}

/// The folded groups whose rows can leave the list: folded and done folding (a group still
/// closing keeps its rows so they can slide away under its heading).
pub(crate) fn fold_hidden(ctx: &egui::Context, collapsed: u8) -> u8 {
    (0..crate::ui::rows::GROUP_COUNT as u8)
        .filter(|g| collapsed & (1 << g) != 0)
        .filter(|g| ctx.data(|d| d.get_temp::<f32>(group_open_id(*g))).is_none_or(|o| o <= 0.001))
        .fold(0u8, |m, g| m | (1 << g))
}

/// The file icon's centre, from the left of the name column.
pub(super) const ICON_DX: f32 = 16.0;

/// How long the run down the trail takes to fade once it has arrived.
const RUN_FADE: f32 = 0.5;
/// The victory run: the check drawing itself, then the line setting off and arriving.
const VICTORY_DRAW: f32 = 0.35;
const VICTORY_DELAY: f32 = 0.25;
const VICTORY_RUN: f32 = 0.6;

/// A lit stretch of the trail from `span.0` down to `span.1`, with a dot at `dot` while it
/// travels. `shapes` were reserved under the headings and under the marks; `top` is where the
/// line passes from the one into the other.
fn paint_run(ui: &Ui, shapes: [egui::layers::ShapeIdx; 2], top: Pos2, span: (f32, f32), dot: Option<f32>, col: egui::Color32) {
    let clip = ui.clip_rect();
    let above = egui::Rect::from_min_max(pos2(top.x - 6.0, 0.0), pos2(top.x + 6.0, top.y));
    for (shape, band) in shapes.into_iter().zip([above, clip]) {
        let (lo, hi) = (span.0.max(band.top()), span.1.min(band.bottom()));
        let mut parts = Vec::new();
        if hi > lo {
            parts.push(Shape::vline(top.x, lo..=hi, Stroke::new(2.0f32, col)));
        }
        if let Some(y) = dot.filter(|y| *y > band.top() && *y <= band.bottom()) {
            parts.push(Shape::circle_filled(pos2(top.x, y), 4.0, col));
        }
        let mut painter = ui.painter().clone();
        painter.set_clip_rect(band);
        painter.set(shape, Shape::Vec(parts));
    }
}

/// The glint around a mark that just stamped in: a ring that grows and fades.
fn stamp_ring(p: &egui::Painter, at: Pos2, t: f32, ok: bool, col: egui::Color32) {
    if ok && t < 1.0 {
        p.circle_stroke(at, 5.0 + 11.0 * t, Stroke::new(1.5f32 * (1.0 - t), fade(col, 0.7 * (1.0 - t))));
    }
}

impl App {
    pub(crate) fn list(&mut self, ui: &mut Ui, pal: &Palette, cache: &RowCache) {
        let ctx = ui.ctx().clone();
        let now = ctx.input(|i| i.time);
        let prefs = self.col_override.clone().unwrap_or_else(|| column_prefs(&self.settings.columns));
        let cols = columns(&ctx, ui.available_width(), &prefs);
        let row_h = if self.settings.compact_rows { ROW_H_COMPACT } else { ROW_H };
        self.file_icons.poll(&ctx);
        // Where the row to keep in view was last frame (on screen), before that is cleared. One
        // that wasn't on screen (End just jumped to it) is scrolled to the ordinary way.
        let keep_id = self.keep_in_view.take();
        let keep = keep_id.and_then(|id| self.row_rects.get(&id).copied());
        if let (Some(id), None) = (keep_id, keep) {
            self.scroll_to = Some(id);
        }
        // While the view changes height, scrolling to a row is immediate: a scroll animation
        // runs on its own and would pull against the position worked out below.
        let instant = keep_id.is_some();
        self.row_rects.clear();
        let head_top = ui.cursor().top();
        // Reserved first, so the line is under the filter bar and the headings.
        let head_line = ui.painter().add(Shape::Noop);
        let head_run = ui.painter().add(Shape::Noop);
        let head_victory = ui.painter().add(Shape::Noop);
        self.filter_bar_ui(ui, pal);
        self.header(ui, pal, &cols, &prefs);

        let n = cache.lines.len();
        let child_h = if self.settings.compact_rows { CHILD_H_COMPACT } else { CHILD_H };
        let any_grouped = cache.groups.as_ref().is_some_and(|g| g.counts.iter().any(|c| *c > 0));
        // Another view picked (sidebar, saved view, size or date filter): the list fades in
        // instead of swapping in one frame. Typing in a search doesn't count.
        let view_key = {
            use std::hash::{Hash, Hasher};
            let mut h = std::collections::hash_map::DefaultHasher::new();
            format!("{:?}", self.filter).hash(&mut h);
            (self.smart.size, self.smart.added).hash(&mut h);
            h.finish()
        };
        ui.multiply_opacity(0.15 + 0.85 * widgets::switch_fade(&ctx, Id::new("list_view_fade"), view_key, 0.22));
        let empty = n == 0 && !any_grouped;
        let empty_t = anim::ease_out_cubic(anim::bool_anim(&ctx, Id::new("empty_in"), empty, 6.0));
        if empty {
            self.empty_state(ui, pal, now, empty_t);
            return;
        }
        let list_rect = ui.available_rect_before_wrap();
        let trail_x = list_rect.left() + trail::X;
        ui.painter().set(head_line, Shape::vline(trail_x, head_top..=list_rect.top(), Stroke::new(2.0f32, trail::line_color(pal))));
        let bar_t = anim::ease_in_out(anim::bool_anim(&ctx, Id::new("selbar"), self.selected.len() >= 2, 10.0));
        // How open each date group is (0 folded .. 1 open). A folding group keeps its rows in the
        // list (see `fold_hidden`) until it has closed like a drawer.
        let collapsed = self.settings.collapsed_groups;
        let fold: [f32; crate::ui::rows::GROUP_COUNT] =
            std::array::from_fn(|g| anim::ease_in_out(anim::bool_anim(&ctx, group_open_id(g as u8), collapsed & (1 << g) == 0, 12.0)));
        // How open each task group is; one that is still shutting keeps its files on screen.
        let set_open: Vec<f32> = cache
            .sets
            .iter()
            .map(|s| anim::ease_in_out(anim::timed_toggle(&ctx, Id::new(("task_group", s.id)), self.open_groups.contains(&s.id), anim::MOVE + 0.06)))
            .collect();
        let shown: std::collections::HashSet<u64> = cache.sets.iter().zip(&set_open).filter(|(_, o)| **o > 0.0).map(|(s, _)| s.id).collect();
        let shown: std::collections::HashSet<u64> = shown.union(&self.open_groups).copied().collect();
        if shown != self.shown_groups {
            self.shown_groups = shown;
            ctx.request_repaint();
        }
        let folding = fold.iter().chain(&set_open).any(|o| *o > 0.0 && *o < 1.0);
        let ppp = ctx.pixels_per_point();

        // The view changes height while the details panel slides or is resized. A scroll area
        // corrects its position only at the end of a frame, so the rows would trail the panel's
        // edge by a frame. Work out the position for the new height here instead: a list
        // scrolled to its end stays at its end, and the row to keep in view stays above the edge.
        let mut scroll = ScrollArea::vertical().drag_to_scroll(false).auto_shrink([false, false]);
        if let Some([offset, view_h, content_h, content_top]) = self.list_scroll {
            let new_h = list_rect.height();
            if (new_h - view_h).abs() > 0.01 {
                let max = (content_h - new_h).max(0.0);
                // Not one that was never scrolled: a list that all fits is at its end too.
                let at_end = offset > 0.5 && offset >= content_h - view_h - 0.5;
                let mut off = if at_end { max } else { offset.min(max) };
                if let Some(r) = keep {
                    off = off.max(r.bottom() - content_top - new_h);
                }
                scroll = scroll.vertical_scroll_offset(off.clamp(0.0, max));
            }
        }

        // Scrolling comes to rest on whole rows. While the pointer is over the list the wheel
        // moves it a row or heading per notch, in place of the scroll area's own movement.
        if let Some([offset, view_h, content_h, _]) = self.list_scroll {
            let over = ui.rect_contains_pointer(list_rect);
            let (notches, held, dt) = ctx.input(|i| {
                let notches: f32 = i
                    .events
                    .iter()
                    .filter_map(|e| match e {
                        egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Line, delta, modifiers } if !modifiers.command && !modifiers.shift => Some(-delta.y),
                        _ => None,
                    })
                    .sum();
                (notches, i.pointer.any_down(), i.stable_dt)
            });
            // egui spreads a notch over several frames: take all of them.
            let wheel_id = Id::new("list_wheel_until");
            if over && notches != 0.0 {
                ctx.data_mut(|d| d.insert_temp(wheel_id, now + 0.4));
            }
            if over && ctx.data(|d| d.get_temp::<f64>(wheel_id)).is_some_and(|t| now < t) {
                ctx.input_mut(|i| i.smooth_scroll_delta.y = 0.0);
            }
            let resized = (list_rect.height() - view_h).abs() > 0.01;
            let busy = held || resized || folding || keep_id.is_some() || self.reveal_group.is_some() || self.scroll_to.is_some() || self.pending_reveal.is_some() || !self.removing.is_empty();
            let max = (content_h - view_h).max(0.0);
            let wheel = if over { notches } else { 0.0 };
            if let Some(next) = self.detent.update(&self.list_edges, offset, max, wheel, busy, now, dt) {
                scroll = scroll.vertical_scroll_offset(next);
                ctx.request_repaint();
            } else if !busy && self.detent.pending(offset, &self.list_edges) && offset < max - 0.5 {
                ctx.request_repaint_after(std::time::Duration::from_millis(60));
            }
        }

        // Toward a group that is opening: set before the rows are placed, so the scrolling
        // and the opening are one movement. The user's own scrolling takes over.
        if let Some(group) = self.reveal_group {
            let theirs = ctx.input(|i| i.pointer.any_down() || i.raw_scroll_delta.y != 0.0);
            if let Some((_, [from, to, p0])) = self.reveal_plan.filter(|p| p.0 == group) {
                let open = cache.sets.iter().position(|s| s.id == group).map_or(1.0, |s| set_open[s]);
                if theirs || !self.open_groups.contains(&group) {
                    self.reveal_group = None;
                } else {
                    let t = if p0 >= 1.0 { 1.0 } else { ((open - p0) / (1.0 - p0)).clamp(0.0, 1.0) };
                    scroll = scroll.vertical_scroll_offset(from + (to - from) * t);
                    ctx.request_repaint();
                    if open >= 1.0 {
                        self.reveal_group = None;
                    }
                }
            }
        }
        if self.reveal_group.is_none() {
            self.reveal_plan = None;
        }

        // The window's own resize handle is its outer 6 px (`topbar.rs`): the scroll bar stays
        // clear of it, or a press there would resize and scroll by turns.
        let margin = ui.spacing().scroll.bar_outer_margin;
        if !ctx.input(|i| i.viewport().maximized.unwrap_or(false)) {
            ui.spacing_mut().scroll.bar_outer_margin = 6.0;
        }
        let out = scroll.show(ui, |ui| {
                ui.spacing_mut().scroll.bar_outer_margin = margin;
                let width = ui.available_width();
                // With no headings, groups or leaving rows, every line is row_h tall and the
                // on-screen range can be computed directly instead of walking the whole list.
                let uniform = cache.groups.is_none() && cache.sets.is_empty() && self.removing.is_empty();
                let heights: Option<Vec<f32>> = (!uniform).then(|| {
                    (0..n)
                        .map(|k| {
                            let full = if matches!(cache.lines[k], Line::File(..)) { child_h } else { row_h };
                            full * (1.0 - self.line_removal(cache, k, now))
                        })
                        .collect()
                });
                let h_of = |k: usize| heights.as_ref().map_or(row_h, |h| h[k]);
                // Where each line goes, with the date headings between them. Lines of something
                // opening or closing get the band they show in.
                let mut order: [u8; crate::ui::rows::GROUP_COUNT] = [GROUP_NEXT, GROUP_NOW, 0, 1, 2, 3];
                if self.sort.1 {
                    order.reverse();
                }
                let placed = (!uniform).then(|| {
                    let dates = cache.groups.as_ref().map(|g| groups::Dates { of_line: &g.of_visible, order: &order, counts: &g.counts, open: &fold, head_h: GROUP_H });
                    groups::layout(&cache.lines, h_of, dates, |s| set_open[s], ppp)
                });
                let group_heads: &[(f32, u8, usize)] = placed.as_ref().map_or(&[], |p| &p.heads);
                let ys: Option<&[f32]> = placed.as_ref().map(|p| &p.ys[..]);
                let content_h = placed.as_ref().map_or(n as f32 * row_h, |p| p.height);
                // Where each row and heading starts: what scrolling comes to rest on. Kept as it
                // was while a group folds or a row leaves.
                if !folding && self.removing.is_empty() {
                    self.list_edges.clear();
                    match ys {
                        Some(ys) => {
                            self.list_edges.extend_from_slice(ys);
                            self.list_edges.extend(group_heads.iter().map(|h| h.0));
                            self.list_edges.sort_by(f32::total_cmp);
                        }
                        None => self.list_edges.extend((0..n).map(|k| k as f32 * row_h)),
                    }
                }
                // Room for the selection bar, so it never covers the last row.
                let total = content_h + 12.0 + 64.0 * bar_t;
                let (area, bg) = ui.allocate_exact_size(vec2(width, total), Sense::CLICK);
                if bg.clicked() {
                    self.selected.clear();
                }
                // A download just added: reveal it once it's in the list (it isn't hidden by the
                // filter or search; those are left as they are).
                if let Some((id, until)) = self.pending_reveal {
                    if cache.visible_ids.contains(&id) {
                        self.scroll_to = Some(id);
                        self.pending_reveal = None;
                    } else if ui.input(|i| i.time) > until {
                        self.pending_reveal = None;
                    }
                }
                if let Some(target) = self.scroll_to.take() {
                    if let Some(k) = cache.line_of(target) {
                        let y = ys.map_or(k as f32 * row_h, |ys| ys[k]);
                        // The first row of a date group brings its heading into view with it:
                        // scrolling only as far as the row left the heading cut off above.
                        let head = if group_heads.iter().any(|(hy, ..)| (hy + GROUP_H - y).abs() < 0.5) { GROUP_H } else { 0.0 };
                        let row = Rect::from_min_size(area.min + vec2(0.0, y - head), vec2(width, h_of(k) + head));
                        if instant {
                            ui.scroll_to_rect_animation(row, None, egui::style::ScrollAnimation::none());
                        } else {
                            ui.scroll_to_rect(row, None);
                        }
                    }
                }
                // A group just opened near the foot of the list: work out once where the list
                // has to end up, on a whole row, for its files to be seen. The scrolling there
                // is done before the rows are placed, in step with the opening (above).
                if let Some(group) = self.reveal_group.filter(|g| self.reveal_plan.is_none_or(|p| p.0 != *g)) {
                    let at = cache.sets.iter().position(|s| s.id == group).zip(cache.line_of(groups::group_key(group)));
                    if let Some((s, k)) = at.filter(|_| self.open_groups.contains(&group)) {
                        // The list as it will be once the group is fully open.
                        let dates = cache.groups.as_ref().map(|g| groups::Dates { of_line: &g.of_visible, order: &order, counts: &g.counts, open: &fold, head_h: GROUP_H });
                        let full = groups::layout(&cache.lines, h_of, dates, |i| if i == s { 1.0 } else { set_open[i] }, ppp);
                        let view = list_rect.height();
                        let max = (full.height + 12.0 + 64.0 * bar_t - view).max(0.0);
                        let mut edges = full.ys.clone();
                        edges.extend(full.heads.iter().map(|h| h.0));
                        edges.sort_by(f32::total_cmp);
                        let from = self.list_scroll.map_or(0.0, |l| l[0]);
                        let to = groups::reveal_to(from, view, full.ys[k], full.ys[k] + h_of(k) + full.reach[k], &edges, max);
                        if (to - from).abs() > 0.5 {
                            self.reveal_plan = Some((group, [from, to, set_open[s]]));
                            ctx.request_repaint();
                        } else {
                            self.reveal_group = None;
                        }
                    } else if !self.open_groups.contains(&group) {
                        self.reveal_group = None;
                    }
                }
                let clip = ui.clip_rect();
                // Rows up to one screen beyond the viewport keep animating; further ones snap.
                let margin = clip.height();
                let (lo, hi) = (clip.top() - area.top() - margin, clip.bottom() - area.top() + margin);
                let max_jump = clip.height() * 1.5;

                // While a group folds, every row follows the drawers exactly (a gliding row would
                // trail into a group that is opening).
                let jump = if folding { 0.0 } else { max_jump };
                // The trail: one line for the whole list, painted once, so gliding rows can't
                // open gaps in it. Dashed over what hasn't started.
                // Reserved first: row highlights go under the line.
                let fills = ui.painter().add(Shape::Noop);
                self.row_fills.clear();
                {
                    let top = clip.top();
                    let last_h = if n > 0 { h_of(n - 1) } else { row_h };
                    let mut end = area.top() + content_h - if group_heads.last().is_some_and(|h| h.0 + GROUP_H >= content_h - 0.5) { GROUP_H / 2.0 } else { last_h / 2.0 };
                    end = end.min(clip.bottom());
                    let next = group_heads.iter().position(|h| h.1 == GROUP_NEXT);
                    let dashed = next.map(|i| {
                        let from = if i == 0 { top } else { area.top() + group_heads[i].0 + GROUP_H / 2.0 };
                        let to = group_heads.get(i + 1).map_or(end, |h| area.top() + h.0 + GROUP_H / 2.0);
                        (from.clamp(top, end.max(top)), to.clamp(top, end.max(top)))
                    });
                    let x = area.left() + trail::X;
                    match dashed {
                        Some((from, to)) => {
                            trail::line(ui.painter(), pal, x, top, from, false);
                            trail::line(ui.painter(), pal, x, from, to, true);
                            trail::line(ui.painter(), pal, x, to, end, false);
                        }
                        None => trail::line(ui.painter(), pal, x, top, end, false),
                    }
                    // Past the last mark it carries on to the foot of the list, so it meets the
                    // details panel (or the status bar) however short the list is.
                    trail::line(ui.painter(), pal, x, end.max(top), clip.bottom(), false);
                }
                // Under the marks, like the line it runs along.
                let list_run = ui.painter().add(Shape::Noop);
                let list_victory = ui.painter().add(Shape::Noop);
                // Groups' branches, filled once their rows have been placed, so they go under
                // the marks of their files.
                let branches: Vec<(usize, egui::layers::ShapeIdx)> = (0..n)
                    .filter(|&k| placed.as_ref().is_some_and(|p| p.reach[k] > 0.0))
                    .map(|k| (k, ui.painter().add(Shape::Noop)))
                    .collect();

                // A download just added takes its place only as far as what is below it has
                // moved down, so it never sits on top of the next row or heading.
                let opening = anim::enabled() && !folding && heights.is_none() && !self.arrived.is_empty();
                let window = f64::from(anim::MOVE / anim::speed().max(0.05)) + 0.1;
                let new_row = |app: &App, k: usize| cache.line_ids(k).iter().any(|id| app.arrived.get(id).is_some_and(|&t0| now - t0 < window));
                let row_y = |k: usize| ys.map_or(k as f32 * row_h, |ys| ys[k]);
                let first_under = |y: f32| ys.map_or(n, |ys| ys.partition_point(|v| *v <= y));
                let new_head = |app: &App, y: f32| {
                    let next = group_heads.iter().find(|h| h.0 > y).map_or(n, |h| first_under(h.0));
                    (first_under(y)..next).all(|k| new_row(app, k))
                };
                // The nearest row or heading below `own` that was already there, as drawn now.
                let below_at = |ctx: &egui::Context, app: &App, own: f32, from: usize| {
                    let row = (from..n).find(|&k| !new_row(app, k)).map(|k| (row_y(k), Id::new(("row_y", cache.line_keys[k]))));
                    let head = group_heads.iter().find(|h| h.0 > own && !new_head(app, h.0)).map(|h| (h.0, Id::new(("group_y", h.1))));
                    let next = row.into_iter().chain(head).min_by(|a, b| a.0.total_cmp(&b.0))?;
                    anim::glide_now(ctx, next.1)
                };

                let draw = |k: usize, target: f32, h: f32, app: &mut App, ui: &mut Ui| {
                    // Rows glide to their new position when sorting, filtering or removing.
                    let sy = anim::glide(&ctx, Id::new(("row_y", cache.line_keys[k])), target, anim::MOVE, jump);
                    let rect = Rect::from_min_size(area.min + vec2(0.0, sy), vec2(width, h));
                    let drawer = placed.as_ref().and_then(|p| p.bands[k]);
                    let band = drawer.map(|(top, bottom, _)| Rect::from_x_y_ranges(clip.x_range(), (area.top() + top)..=(area.top() + bottom)));
                    if rect.height() < 0.5 || !clip.intersects(rect) || band.is_some_and(|b| !b.intersects(rect)) {
                        return;
                    }
                    // A group's row is told apart from an ordinary one; its first file stands
                    // for it where a download is wanted.
                    let (lead, set) = match cache.lines[k] {
                        Line::Row(i) | Line::File(i, _) => (cache.rows[i].id, None),
                        Line::Head(s) => (cache.rows[cache.sets[s].rows[0]].id, Some(s)),
                    };
                    let paint = |app: &mut App, ui: &mut Ui, rect: Rect| match cache.lines[k] {
                        Line::Row(i) => app.row(ui, pal, &cache.rows[i], false, rect, &cols, now, cache),
                        Line::File(i, _) => app.row(ui, pal, &cache.rows[i], true, rect, &cols, now, cache),
                        Line::Head(s) => app.group_row(ui, pal, s, set_open[s], rect, &cols, now, cache),
                    };
                    let name_x = cols.iter().find(|c| c.title == "col.name").map_or(trail::INSET, |c| c.x + ICON_DX);
                    let icon_dx = name_x + if matches!(cache.lines[k], Line::File(..)) { trail::BRANCH_DX } else { 0.0 };
                    let room = (opening && new_row(app, k)).then(|| below_at(&ctx, app, target, k + 1)).flatten();
                    match (drawer, band, room) {
                        (Some((_, _, o)), Some(band), _) => {
                            let rect = app.arrival(ui, pal, lead, rect, icon_dx, now);
                            // In something opening or folding: shown only inside its band,
                            // fading with it.
                            {
                                let ui = &mut aside(ui);
                                ui.set_clip_rect(band.intersect(clip));
                                ui.multiply_opacity(o);
                                paint(app, ui, rect);
                            }
                            if set.is_none() {
                                app.finish_flourish(ui, pal, lead, rect, now);
                            }
                        }
                        (_, _, Some(bottom)) => {
                            // Still making room: the highlight and the row stop at what is below.
                            let ui = &mut aside(ui);
                            let above = Rect::from_x_y_ranges(clip.x_range(), clip.top()..=(area.top() + bottom).max(clip.top()));
                            ui.set_clip_rect(above.intersect(clip));
                            let rect = app.arrival(ui, pal, lead, rect, icon_dx, now);
                            paint(app, ui, rect);
                        }
                        _ => {
                            let rect = app.arrival(ui, pal, lead, rect, icon_dx, now);
                            paint(app, ui, rect);
                            if set.is_none() {
                                app.finish_flourish(ui, pal, lead, rect, now);
                            }
                        }
                    }
                };
                match ys {
                    // While a group folds, its rows slide up past the ones above it, so the
                    // positions aren't in order and a binary search would miss rows (the whole
                    // list went blank until the fold had finished): look at each one.
                    Some(ys) if folding => {
                        for k in 0..n {
                            if ys[k] + row_h >= lo && ys[k] <= hi {
                                draw(k, ys[k], h_of(k), self, ui);
                            }
                        }
                    }
                    Some(ys) => {
                        // Binary search for the rows near the screen, even with 10 000 of them.
                        let first = ys.partition_point(|y| *y + row_h < lo);
                        let last = ys.partition_point(|y| *y <= hi);
                        for k in first..last {
                            draw(k, ys[k], h_of(k), self, ui);
                        }
                    }
                    None => {
                        let first = ((lo / row_h).floor().max(0.0) as usize).min(n);
                        let last = ((hi / row_h).ceil().max(0.0) as usize).min(n);
                        for k in first..last {
                            draw(k, k as f32 * row_h, row_h, self, ui);
                        }
                    }
                }
                // Each open group's branch, from where its row is now to under its last file.
                if let (Some(p), Some(ys)) = (&placed, ys) {
                    let stop_r = if self.settings.compact_rows { 10.0 } else { trail::STOP_R };
                    for &(k, slot) in &branches {
                        let top = area.top() + anim::glide_now(&ctx, Id::new(("row_y", cache.line_keys[k]))).unwrap_or(ys[k]);
                        let cy = top + h_of(k) / 2.0;
                        let end = top + h_of(k) + p.reach[k] - (child_h / 2.0 - 13.0);
                        let Line::Head(s) = cache.lines[k] else { continue };
                        let band = p.bands[k];
                        let alpha = (set_open[s] * 3.0).min(1.0) * band.map_or(1.0, |b| b.2);
                        let mut painter = ui.painter().clone();
                        if let Some((a, b, _)) = band {
                            painter.set_clip_rect(clip.intersect(Rect::from_x_y_ranges(clip.x_range(), (area.top() + a)..=(area.top() + b))));
                        }
                        let shapes = trail::branch(pos2(area.left() + trail::X, cy), stop_r, end, fade(pal.accent, alpha));
                        painter.set(slot, Shape::Vec(shapes));
                    }
                }
                // A group that empties or gets its first row (a paused download leaves "Now")
                // fades its heading out, then the new one in. A new view starts afresh.
                let mut head_alpha = [1.0f32; crate::ui::rows::GROUP_COUNT];
                if cache.groups.is_some() {
                    let base = Id::new(("group_fade", view_key, self.sort.1));
                    for grp in 0..crate::ui::rows::GROUP_COUNT as u8 {
                        let here = group_heads.iter().find(|h| h.1 == grp).map(|h| (h.0, h.2));
                        let v = anim::timed_toggle(&ctx, base.with(grp), here.is_some(), 0.4);
                        // Out in the first half, in during the second: the two can share a place.
                        head_alpha[grp as usize] = (2.0 * v - 1.0).clamp(0.0, 1.0);
                        let was = base.with(("was", grp));
                        match here {
                            Some(at) => ctx.data_mut(|d| d.insert_temp(was, at)),
                            None if head_alpha[grp as usize] > 0.0 => {
                                if let Some((target, count)) = ctx.data(|d| d.get_temp::<(f32, usize)>(was)) {
                                    let rect = Rect::from_min_size(area.min + vec2(0.0, target), vec2(width, GROUP_H));
                                    if clip.intersects(rect) {
                                        let ui = &mut aside(ui);
                                        ui.multiply_opacity(head_alpha[grp as usize]);
                                        self.group_heading(ui, pal, rect, grp, count, fold[grp as usize], true);
                                    }
                                }
                            }
                            None => {}
                        }
                    }
                }
                for &(target, grp, count) in group_heads {
                    // Headings glide with the rows (folding a group, removing rows) instead of
                    // jumping ahead of them.
                    let y = anim::glide(&ctx, Id::new(("group_y", grp)), target, anim::MOVE, jump);
                    let rect = Rect::from_min_size(area.min + vec2(0.0, y), vec2(width, GROUP_H));
                    if clip.intersects(rect) {
                        // A heading that came with a new download opens with it.
                        let room = (opening && new_head(self, target)).then(|| below_at(&ctx, self, target, first_under(target))).flatten();
                        match room {
                            Some(bottom) => {
                                let ui = &mut aside(ui);
                                let above = Rect::from_x_y_ranges(clip.x_range(), clip.top()..=(area.top() + bottom).max(clip.top()));
                                ui.set_clip_rect(above.intersect(clip));
                                self.group_heading(ui, pal, rect, grp, count, fold[grp as usize], false);
                            }
                            None => {
                                let ui = &mut aside(ui);
                                ui.multiply_opacity(head_alpha[grp as usize]);
                                self.group_heading(ui, pal, rect, grp, count, fold[grp as usize], false);
                            }
                        }
                    }
                }
                ui.painter().set(fills, Shape::Vec(std::mem::take(&mut self.row_fills)));
                // Downloads running out of view: an arrow on that end of the line, to go there.
                let (seen_top, seen_bottom) = (clip.top() - area.top(), clip.bottom() - area.top());
                let (mut above, mut below) = (None, None);
                for &k in &cache.visible_running {
                    // Without headings, a row leaving above it moves a row up: summed then.
                    let y = ys.map_or(k as f32 * row_h, |ys| ys[k]);
                    let h = h_of(k);
                    let key = cache.line_keys[k];
                    // One sliding in or out of a group or a date heading isn't off screen.
                    if h < 1.0 || placed.as_ref().is_some_and(|p| p.bands[k].is_some()) {
                        continue;
                    }
                    let mid = y + h / 2.0;
                    if mid < seen_top {
                        above = Some(key);
                    } else if mid > seen_bottom && below.is_none() {
                        below = Some(key);
                    }
                }
                // Folded away, a running download is where its heading is.
                if let Some(id) = cache.groups.as_ref().and_then(|g| g.hidden_running) {
                    if let Some(&(y, ..)) = group_heads.iter().find(|h| h.1 == GROUP_NOW) {
                        if y + GROUP_H / 2.0 < seen_top {
                            above = above.or(Some(id));
                        } else if y + GROUP_H / 2.0 > seen_bottom {
                            below = below.or(Some(id));
                        }
                    }
                }
                let x = area.left() + trail::X;
                if let Some(id) = above {
                    self.offscreen_arrow(ui, pal, pos2(x, clip.top() + 8.0), id, true);
                }
                if let Some(id) = below {
                    self.offscreen_arrow(ui, pal, pos2(x, clip.bottom() - 8.0), id, false);
                }
                let line_top = pos2(area.left() + trail::X, list_rect.top());
                self.paint_trail_run(ui, pal, [head_run, list_run], line_top, now);
                self.paint_victory(ui, pal, [head_victory, list_victory], line_top, now);
                area.top()
            });
        self.list_scroll = Some([out.state.offset.y, out.inner_rect.height(), out.content_size.y, out.inner]);
        ui.spacing_mut().scroll.bar_outer_margin = margin;
        if bar_t > 0.01 {
            self.selection_bar(ui, pal, cache, list_rect, bar_t);
        }
        self.row_drag_step(&ctx, pal, cache);
        // A finished row was dragged out of the window: hand its file to Windows' drag and drop.
        if let Some(id) = self.drag_out.take() {
            self.start_drag_out(id, cache);
        }
    }

    /// Rows being dragged: a small card follows the pointer; let go over a sidebar queue and
    /// they move there; leave the window with a finished one and it becomes a file drag.
    fn row_drag_step(&mut self, ctx: &egui::Context, pal: &Palette, cache: &RowCache) {
        let Some((ids, grabbed)) = self.row_drag.clone() else { return };
        let (pos, released) = ctx.input(|i| (i.pointer.latest_pos(), i.pointer.any_released() || !i.pointer.primary_down()));
        // One waiting download over another of its queue: it can be dropped before or after.
        // Only where the list shows the queue's order (by date added, "Up next").
        let place = pos.filter(|_| ids.len() == 1 && self.drop_queue.is_none() && self.sort.0 == SortKey::Added).and_then(|pos| {
            let (&target, rect) = self.row_rects.iter().find(|(_, r)| r.contains(pos))?;
            self.engine.can_place_in_queue(grabbed, target).then(|| {
                let below = pos.y > rect.center().y;
                // Newest first shows the next to start on top; the other way round it is last.
                let after = below != self.sort.1;
                (target, after, if below { rect.bottom() } else { rect.top() }, rect.x_range())
            })
        });
        if released {
            crate::perf::note(&format!("row drag: released over queue {:?}", self.drop_queue));
            if let Some(q) = self.drop_queue.take() {
                self.actions.push(Action::MoveToQueue(ids, q));
            } else if let Some((target, after, ..)) = place {
                self.actions.push(Action::PlaceInQueue(grabbed, target, after));
            }
            self.row_drag = None;
            return;
        }
        let Some(pos) = pos else { return };
        let finished = cache.row(grabbed).is_some_and(|r| r.rec.status == Status::Completed);
        if !ctx.screen_rect().shrink(2.0).contains(pos) {
            if finished {
                self.drag_out = Some(grabbed);
            }
            self.row_drag = None;
            return;
        }
        let label = match ids.as_slice() {
            [one] => cache.row(*one).map(|r| r.rec.file_name.clone()).unwrap_or_default(),
            many => trf("drag.n", &[("n", &many.len())]),
        };
        let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, Id::new("row_drag")));
        // Where it would land.
        if let Some((.., y, x)) = place {
            p.hline(x.shrink(12.0), y, Stroke::new(2.0f32, pal.accent));
        }
        let g =p.layout_no_wrap(label, FontId::proportional(12.5), pal.text);
        let w = g.size().x.min(260.0) + 20.0;
        let card = Rect::from_min_size(pos + vec2(14.0, 10.0), vec2(w, 26.0));
        p.rect_filled(card.translate(vec2(0.0, 3.0)), super::widgets::RADIUS,fade(pal.shadow, 0.35));
        p.rect_filled(card, super::widgets::RADIUS, pal.surface2);
        p.rect_stroke(card, super::widgets::RADIUS,Stroke::new(1.0f32, if self.drop_queue.is_some() { pal.accent } else { pal.border }), StrokeKind::Inside);
        let clip = p.with_clip_rect(card.shrink(4.0));
        clip.galley(pos2(card.left() + 10.0, card.center().y - g.size().y / 2.0), g, pal.text);
        ctx.request_repaint();
    }

    /// A date group's heading: click to fold it away or back.
    /// `leaving`: its group has just emptied and it is only fading out, so it takes no clicks.
    #[allow(clippy::too_many_arguments)]
    fn group_heading(&mut self, ui: &mut Ui, pal: &Palette, rect: Rect, grp: u8, count: usize, open: f32, leaving: bool) {
        let id = Id::new(("group_head", grp));
        let resp = (!leaving).then(|| ui.interact(unless_sliver(ui, rect), id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand));
        let folded = self.settings.collapsed_groups & (1 << grp) != 0;
        let label = tr(crate::ui::rows::GROUP_KEYS[grp as usize]);
        let spoken = trf(if folded { "grp.a11y_folded" } else { "grp.a11y_open" }, &[("name", &label), ("n", &count)]);
        if let Some(resp) = &resp {
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &spoken));
        }
        let ctx = ui.ctx();
        let hover = if leaving { 0.0 } else { anim::bool_anim(ctx, id.with("h"), resp.as_ref().is_some_and(|r| r.hovered()), 16.0) };
        self.row_fill(ui, rect.shrink2(vec2(8.0, 2.0)), super::widgets::RADIUS, fade(pal.row_hover, hover));
        let p = ui.painter();
        // A marker on the line; "Now" in the accent.
        let now = grp == GROUP_NOW;
        let cy = rect.center().y;
        if trail::whole(ui.clip_rect(), cy, 4.5) {
            p.circle_filled(pos2(rect.left() + trail::X, cy), 4.5, if now { pal.accent } else { pal.text_faint });
        }
        let col = if now { pal.accent_text } else { lerp_color(pal.text_dim, pal.text, hover) };
        let lr = paint_text(p, pos2(rect.left() + trail::INSET + 4.0, cy), Align2::LEFT_CENTER, label, 12.5, col, 200.0);
        let nr = paint_text(p, pos2(lr.right() + 6.0, cy), Align2::LEFT_CENTER, &format!("· {count}"), 12.0, pal.text_faint, 80.0);
        // A chevron that turns from ▸ to ▾.
        let c = pos2(nr.right() + 11.0, cy);
        let a = open * std::f32::consts::FRAC_PI_2;
        let rot = |x: f32, y: f32| c + vec2(x * a.cos() - y * a.sin(), x * a.sin() + y * a.cos());
        let chevron = lerp_color(pal.text_faint, pal.text_dim, hover);
        p.add(Shape::line(vec![rot(-2.0, -4.0), rot(2.0, 0.0), rot(-2.0, 4.0)], Stroke::new(1.5f32, chevron)));
        let rule = if now { fade(pal.accent, 0.45) } else { fade(pal.border, 0.7) };
        p.hline((nr.right() + 24.0)..=(rect.right() - 16.0), cy, Stroke::new(1.0f32, rule));
        if resp.as_ref().is_some_and(|r| r.has_focus()) {
            widgets::focus_ring(p, rect.shrink2(vec2(10.0, 4.0)), super::widgets::RADIUS, pal);
        }
        if resp.is_some_and(|r| r.clicked()) {
            let mut s = self.settings.clone();
            s.collapsed_groups ^= 1 << grp;
            self.engine.update_settings(s.clone());
            self.settings = s;
        }
    }

    /// Several rows selected: a bar floats up from the bottom of the list with their count and
    /// size, and what can be done to all of them.
    fn selection_bar(&mut self, ui: &mut Ui, pal: &Palette, cache: &RowCache, list: Rect, t: f32) {
        let rows: Vec<&RowData> = self.selected.iter().filter_map(|id| cache.row(*id)).collect();
        let ids: Vec<u64> = rows.iter().map(|r| r.id).collect();
        let id = Id::new("selbar_text");
        // While it slides away the selection may already be gone: keep showing what it said.
        let label = if rows.len() >= 2 {
            let size: u64 = rows.iter().filter_map(|r| r.rec.total_size).sum();
            let text = if size > 0 {
                trf("sel.count_size", &[("n", &rows.len()), ("size", &util::format_size(size))])
            } else {
                trf("sel.count", &[("n", &rows.len())])
            };
            ui.ctx().data_mut(|d| d.insert_temp(id, text.clone()));
            text
        } else {
            ui.ctx().data(|d| d.get_temp::<String>(id)).unwrap_or_default()
        };
        let can_resume = rows.iter().any(|r| !r.running && r.rec.status != Status::Completed);
        let can_pause = rows.iter().any(|r| r.running);
        let w = 470.0f32.min(list.width() - 32.0);
        let rect = Rect::from_center_size(
            pos2(list.center().x, list.bottom() - 34.0 + (1.0 - t) * 60.0),
            vec2(w, 46.0),
        );
        let painter = ui.painter().clone();
        painter.rect_filled(rect.translate(vec2(0.0, 4.0)), super::widgets::RADIUS,fade(pal.shadow, 0.3 * t));
        painter.rect_filled(rect, super::widgets::RADIUS, fade(pal.surface2, t));
        painter.rect_stroke(rect, super::widgets::RADIUS,Stroke::new(1.0f32, fade(pal.border, t)), StrokeKind::Inside);
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(rect.shrink2(vec2(14.0, 4.0)))
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        child.multiply_opacity(t);
        if t < 0.99 {
            child.disable();
        }
        child.label(RichText::new(&label).size(13.5).color(pal.text));
        child.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if widgets::icon_button(ui, pal, Id::new("sel_delete"), Icon::Trash, tr("tb.delete_tip"), !ids.is_empty(), false).clicked() {
                self.actions.push(Action::Remove(ids.clone()));
            }
            let queues = self.queues.clone();
            let pad = widgets::menu_icon_pad(ui);
            let r = ui.menu_button(RichText::new(format!("{pad}{}", tr("menu.move"))).size(13.0), |ui| {
                for q in &queues {
                    if ui.button(q.display_name()).clicked() {
                        self.actions.push(Action::MoveToQueue(ids.clone(), q.id));
                        ui.close_menu();
                    }
                }
            });
            widgets::menu_icon(ui, &r.response, Icon::NavQueue, None);
            if widgets::icon_button(ui, pal, Id::new("sel_pause"), Icon::Pause, tr("tb.pause_tip"), can_pause, false).clicked() {
                self.actions.push(Action::Pause(ids.clone()));
            }
            if widgets::icon_button(ui, pal, Id::new("sel_resume"), Icon::Play, tr("tb.resume_tip"), can_resume, false).clicked() {
                self.actions.push(Action::Start(ids.clone()));
            }
        });
        if t < 1.0 {
            ui.ctx().request_repaint();
        }
    }

    fn header(&mut self, ui: &mut Ui, pal: &Palette, cols: &[Col], prefs: &[ColumnPref]) {
        let ctx = ui.ctx().clone();
        let (rect, bar) = ui.allocate_exact_size(vec2(ui.available_width(), HEADER_H), Sense::CLICK);
        ui.painter()
            .hline((rect.left() + trail::INSET)..=(rect.right() - 8.0), rect.bottom() - 0.5, Stroke::new(1.0f32, pal.border));
        // Right-click the header: show or hide columns, or reset the layout.
        bar.context_menu(|ui| self.column_menu(ui, pal, prefs));
        let mut new_prefs: Option<Vec<ColumnPref>> = None;
        let mut released = false;
        let mut grips: Vec<(Rect, Col)> = Vec::new();
        for c in cols {
            let r = Rect::from_min_size(pos2(rect.left() + c.x, rect.top()), vec2(c.w, HEADER_H));
            let id = Id::new(("hdr", c.title));
            let movable = c.title != "col.name" && c.title != "col.added";
            // Drag a header to reorder it; click it to sort.
            // A column that sorts is a Tab stop; Enter sorts by it.
            let mut sense = if c.key.is_some() { Sense::click() } else { Sense::CLICK };
            if movable {
                sense |= Sense::DRAG;
            }
            let resp = ui.interact(r, id, sense);
            if resp.has_focus() {
                widgets::focus_ring(ui.painter(), r.shrink2(vec2(3.0, 6.0)), super::widgets::RADIUS, pal);
            }
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, tr(c.title)));
            resp.context_menu(|ui| self.column_menu(ui, pal, prefs));
            if let (Some(key), true) = (c.key, resp.clicked()) {
                if self.sort.0 == key {
                    self.sort.1 = !self.sort.1;
                } else {
                    self.sort = (key, key == SortKey::Name);
                }
            }
            if movable && resp.dragged() {
                if let Some(px) = resp.interact_pointer_pos().map(|p| p.x - rect.left()) {
                    // Move this column to where the pointer is among the visible ones.
                    let mut order = new_prefs.clone().unwrap_or_else(|| prefs.to_vec());
                    let from = order.iter().position(|p| p.key == c.title);
                    let target = cols.iter().filter(|o| o.title != "col.name" && o.title != "col.added").find(|o| px >= o.x && px < o.x + o.w).map(|o| o.title);
                    if let (Some(from), Some(t)) = (from, target) {
                        if t != c.title {
                            if let Some(to) = order.iter().position(|p| p.key == t) {
                                let item = order.remove(from);
                                order.insert(to, item);
                                new_prefs = Some(order);
                            }
                        }
                    }
                }
                ctx.set_cursor_icon(CursorIcon::Grabbing);
            }
            released |= resp.drag_stopped();
            let hover = anim::bool_anim(&ctx, id.with("h"), resp.hovered() || resp.dragged(), 16.0);
            if resp.dragged() {
                ui.painter().rect_filled(r.shrink2(vec2(2.0, 4.0)), super::widgets::RADIUS,fade(pal.row_hover, 1.4));
            }
            let Some(key) = c.key else {
                paint_text(ui.painter(), pos2(r.left() + 6.0, r.center().y), Align2::LEFT_CENTER, tr(c.title), 12.0, lerp_color(pal.text_faint, pal.text, hover), c.w);
                if movable {
                    grips.push((r, *c));
                }
                continue;
            };
            let active = self.sort.0 == key;
            let act = anim::bool_anim(&ctx, id.with("a"), active, 12.0);
            let col = lerp_color(pal.text_faint, pal.text, hover.max(act));
            let title_rect = paint_text(ui.painter(), pos2(r.left() + 6.0, r.center().y), Align2::LEFT_CENTER, tr(c.title), 12.0, col, c.w - 20.0);
            if act > 0.01 {
                // Sort arrow rotates between ascending and descending.
                let angle = anim::smooth(&ctx, id.with("ang"), if self.sort.1 { 0.0 } else { std::f32::consts::PI }, 12.0);
                let center = pos2(title_rect.right() + 9.0, r.center().y);
                let (s, c2) = angle.sin_cos();
                let rot = |p: egui::Vec2| center + vec2(p.x * c2 - p.y * s, p.x * s + p.y * c2);
                let pts = vec![rot(vec2(0.0, -3.5)), rot(vec2(4.0, 2.5)), rot(vec2(-4.0, 2.5))];
                ui.painter()
                    .add(Shape::convex_polygon(pts, fade(pal.accent, act), Stroke::NONE));
            }
            if movable {
                grips.push((r, *c));
            }
        }
        // Resize grips last, so they sit above the neighbouring header they overlap.
        for (r, c) in grips {
            released |= self.column_resize_handle(ui, pal, r, &c, prefs, &mut new_prefs);
        }
        if let Some(p) = new_prefs {
            self.col_override = Some(p);
        }
        if released {
            if let Some(p) = self.col_override.take() {
                let mut s = self.settings.clone();
                s.columns = p;
                self.engine.update_settings(s);
            }
        }
    }

    /// The grip on a column's right edge. Returns true when a resize ends.
    fn column_resize_handle(&mut self, ui: &mut Ui, pal: &Palette, r: Rect, c: &Col, prefs: &[ColumnPref], new_prefs: &mut Option<Vec<ColumnPref>>) -> bool {
        let grip = Rect::from_center_size(pos2(r.right(), r.center().y), vec2(8.0, HEADER_H));
        let resp = ui.interact(grip, Id::new(("hdr_resize", c.title)), Sense::DRAG);
        if resp.hovered() || resp.dragged() {
            ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
            ui.painter().vline(r.right(), r.y_range().shrink(7.0), Stroke::new(2.0f32, fade(pal.accent, 0.8)));
        }
        if resp.dragged() {
            let dx = resp.drag_delta().x;
            let mut order = new_prefs.clone().or_else(|| self.col_override.clone()).unwrap_or_else(|| prefs.to_vec());
            if let Some(p) = order.iter_mut().find(|p| p.key == c.title) {
                p.width = (p.width + dx).clamp(56.0, 420.0);
            }
            *new_prefs = Some(order);
        }
        resp.drag_stopped()
    }

    /// Right-click menu of the list header.
    fn column_menu(&mut self, ui: &mut Ui, pal: &Palette, prefs: &[ColumnPref]) {
        ui.set_min_width(190.0);
        let mut changed = None;
        for (i, p) in prefs.iter().enumerate() {
            let mut on = p.visible;
            let title = tr(COLUMN_DEFS.iter().find(|d| d.0 == p.key).map(|d| d.0).unwrap_or("col.name"));
            if super::widgets::checkbox(ui, pal, &mut on, false, title, title).changed() {
                let mut v = prefs.to_vec();
                v[i].visible = on;
                changed = Some(v);
            }
        }
        ui.separator();
        if ui.button(tr("col.reset")).clicked() {
            changed = Some(Vec::new());
            ui.close_menu();
        }
        if let Some(v) = changed {
            let mut s = self.settings.clone();
            s.columns = v;
            self.engine.update_settings(s);
        }
    }

    /// Drags finished files out of the window: the dragged row, plus the other selected
    /// finished rows when it is part of the selection.
    fn start_drag_out(&mut self, id: u64, cache: &RowCache) {
        let ids: Vec<u64> = if self.selected.contains(&id) { self.selected.iter().copied().collect() } else { vec![id] };
        let mut paths: Vec<std::path::PathBuf> = vec![];
        if let Some(r) = cache.row(id) {
            paths.push(r.rec.path());
        }
        for other in ids.into_iter().filter(|o| *o != id) {
            if let Some(r) = cache.row(other).filter(|r| r.rec.status == Status::Completed) {
                paths.push(r.rec.path());
            }
        }
        crate::win32::drag_files_out(&paths);
        // The drag's own input loop swallowed the mouse release; tell egui the button is up.
        crate::win32::post_mouse_release();
    }

    #[allow(clippy::too_many_arguments)]
    fn row(&mut self, ui: &mut Ui, pal: &Palette, row: &RowData, child: bool, rect: Rect, cols: &[Col], now: f64, cache: &RowCache) {
        let ctx = ui.ctx().clone();
        let id = Id::new(("row", row.id));
        self.row_rects.insert(row.id, rect);
        // Rows can be dragged onto a queue in the sidebar; finished ones also out of the window,
        // as files, once the pointer leaves it.
        let resp = ui.interact(unless_sliver(ui, rect), id, Sense::CLICK | Sense::DRAG);
        let mut asked_menu = false;
        // Read out as "name, status, 45%" (built only when a screen reader asks).
        let is_selected = self.selected.contains(&row.id);
        resp.widget_info(|| {
            let pct = row.progress().map(|p| format!(", {:.0}%", p * 100.0)).unwrap_or_default();
            egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, is_selected, format!("{}, {}{pct}", row.rec.file_name, row.status_label(&self.queues)))
        });
        if resp.drag_started() {
            let ids: Vec<u64> = if self.selected.contains(&row.id) { self.selected.iter().copied().collect() } else { vec![row.id] };
            crate::perf::note(&format!("row drag: started with {} rows", ids.len()));
            self.row_drag = Some((ids, row.id));
        }
        let compact = self.settings.compact_rows;
        // One line: in the compact list, and for a file on a group's branch.
        let tight = compact || child;
        let indent = if child { trail::BRANCH_DX } else { 0.0 };
        let seen = self.seen.get(&row.id).copied().unwrap_or(0.0);
        let appear = anim::ease_out_cubic(anim::progress(now, seen, 0.5));
        if appear < 1.0 {
            anim::request_frame(&ctx);
        }
        let rem = self.removal_t(row.id, now);
        let alpha = appear * (1.0 - rem);
        let selected = self.selected.contains(&row.id);
        let hovered = ui.rect_contains_pointer(rect);
        let hover = anim::bool_anim(&ctx, id.with("h"), hovered, 18.0);
        // Hover actions (drawn after the columns) cover the status column, which fades out.
        let act = anim::bool_anim(&ctx, id.with("act"), hovered && rem == 0.0 && appear >= 1.0, 20.0);
        let sel = anim::bool_anim(&ctx, id.with("s"), selected, 14.0);

        let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
        let slide = (1.0 - appear) * 40.0 - rem * 24.0;
        // The highlight takes the whole line, mark and all.
        let r = rect.shrink2(vec2(8.0, 2.0)).translate(vec2(slide, 0.0));
        // Columns are measured from here.
        let ox = rect.left() + slide;
        let bg = lerp_color(fade(pal.row_hover, hover), pal.row_sel, sel);
        self.row_fill(ui, r, super::widgets::RADIUS, fade(bg, alpha));
        // What lies behind the mark, so the line doesn't show through a hollow one.
        let behind = over(fade(bg, alpha), pal.bg);
        if self.victory.is_some_and(|v| v.0 == row.id) {
            self.victory_behind = behind;
        }
        // The mark stays on the line while its row slides in or out.
        let stop = match Stop::of(row) {
            Stop::Busy(_) => {
                // Turns while it works; with motion reduced it stands still.
                let turn = if anim::enabled() {
                    anim::request_live_frame(&ctx);
                    ((now * 0.8 * anim::speed() as f64) % 1.0) as f32
                } else {
                    0.0
                };
                Stop::Busy(turn)
            }
            Stop::Waiting => row.start_wait(&self.queues, chrono::Local::now()).map_or_else(
                // Waiting in a named queue: a station on that queue's line.
                || match row.rec.queue_id.filter(|q| *q != crate::model::MAIN_QUEUE) {
                    Some(q) => Stop::Line(super::theme::queue_color(pal, q), false),
                    None => Stop::Waiting,
                },
                Stop::Scheduled,
            ),
            other => other,
        };
        let dot_at = pos2(rect.left() + trail::X + indent, r.center().y);
        // Drawn whole or not at all: a row cut off at the list's foot shows no half a mark.
        let stop_r = if child { 7.5 } else if compact { 10.0 } else { trail::STOP_R };
        if trail::whole(ui.clip_rect(), dot_at.y, stop_r) {
            trail::mark_changing(&painter, &ctx, id.with("mark"), pal, dot_at, stop_r, stop, behind, alpha);
        }
        ui.interact(trail::mark_rect(dot_at).intersect(ui.clip_rect()), id.with("stop"), Sense::hover())
            .on_hover_text(row.busy.map_or_else(|| row.status_label(&self.queues), |key| tr(key).to_string()));
        // The keyboard cursor's row gets a focus outline while navigating by keyboard.
        if widgets::keyboard_nav() && self.cursor == Some(row.id) {
            painter.rect_stroke(r, super::widgets::RADIUS,Stroke::new(2.0f32, fade(pal.accent, alpha)), StrokeKind::Inside);
            self.announce_row(ui, row, r);
        }

        let cy = r.center().y;
        let text = fade(pal.text, alpha);
        let dim = fade(pal.text_dim, alpha);
        let faint = fade(pal.text_faint, alpha);
        let x = |c: &Col| ox + c.x;
        let at = |c: &Col, dy: f32| pos2(ox + c.x + 6.0, cy + dy);
        let has_status = cols.iter().any(|c| c.title == "col.status");

        for c in cols {
            // Each cell stays inside its column, and fades with it while the column folds.
            let painter = {
                let cell = Rect::from_min_max(pos2(ox + c.x, r.top()), pos2(ox + c.x + c.w, r.bottom()));
                let mut p = painter.with_clip_rect(cell.intersect(painter.clip_rect()));
                p.multiply_opacity(c.vis);
                p
            };
            match c.title {
                "col.name" => {
                    let cat = row.category;
                    let quiet = pal.text_dim;
                    let ic = pos2(x(c) + ICON_DX + indent, cy);
                    let grow = 1.0 + hover * 0.06;
                    let radius = if compact && child { 9.0 } else if tight { 11.0 } else { 14.0 } * grow;
                    // A finished program shows its own icon; everything else its type's sign.
                    let own = (row.rec.status == Status::Completed).then(|| self.file_icons.get(&row.rec)).flatten();
                    match own {
                        Some(tex) => widgets::icon_tile(&painter, ic, radius, tex, quiet, alpha),
                        None => widgets::icon_disc(&painter, ic, radius, super::sidebar::cat_icon(cat), quiet, alpha),
                    }
                    let tx = x(c) + 38.0 + indent;
                    if tight {
                        // One line: the name (a failure shows in the status column).
                        let nr = widgets::paint_text_marked(&painter, pos2(tx, cy), Align2::LEFT_CENTER, &row.rec.file_name, 13.5, text, c.w - 66.0 - indent, &self.search, fade(pal.accent_text, alpha));
                        // On a branch there is no second line, so what is wrong follows the name.
                        let wrong = child.then(|| match &row.rec.status {
                            Status::Failed(e) => Some((widgets::friendly_error(e), pal.danger)),
                            Status::Completed if row.missing => Some((tr("list.missing").to_string(), pal.warning)),
                            _ => None,
                        });
                        let room = tx + c.w - 46.0 - indent - (nr.right() + 22.0);
                        if let Some((what, col)) = wrong.flatten().filter(|_| room > 40.0) {
                            paint_text(&painter, pos2(nr.right() + 22.0, cy), Align2::LEFT_CENTER, &what, 11.5, fade(col, alpha), room);
                        }
                        let st = widgets::appear_t(&ctx, Id::new(("ck_stamp", row.id)), row.rec.checksum_ok, now);
                        if let (Status::Completed, Some(ok)) = (&row.rec.status, row.rec.checksum_ok) {
                            let col = fade(if ok { pal.success } else { pal.danger }, alpha);
                            let (scale, dx) = stamp(st, ok);
                            let at = pos2(nr.right() + 10.0 + dx, cy + 0.5);
                            stamp_ring(&painter, at, st, ok, col);
                            widgets::paint_mark(&painter, at, 9.0 * scale, ok, col);
                        }
                        continue;
                    }
                    widgets::paint_text_marked(&painter, pos2(tx, cy - 9.0), Align2::LEFT_CENTER, &row.rec.file_name, 14.0, text, c.w - 52.0, &self.search, fade(pal.accent_text, alpha));
                    let (sub, sub_col) = match &row.rec.status {
                        // Waiting for its automatic retry: when, then why it failed.
                        Status::Failed(e) if row.retry_at.is_some() => {
                            let left = row.retry_at.unwrap_or(0) - util::now_unix();
                            let mins = ((left + 59) / 60).max(1);
                            // Redrawn when the minute changes, not every frame.
                            ui.ctx().request_repaint_after(std::time::Duration::from_secs(((left - 1).rem_euclid(60) + 1) as u64));
                            (format!("{} · {}", trf("list.retry_in", &[("n", &mins)]), widgets::friendly_error(e)), fade(pal.warning, alpha))
                        }
                        Status::Failed(e) => (widgets::friendly_error(e), fade(pal.danger, alpha)),
                        Status::Completed if row.missing => (tr("list.missing").to_string(), fade(pal.warning, alpha)),
                        Status::Completed if row.rec.checksum_ok == Some(false) => (tr("list.ck_bad").to_string(), fade(pal.danger, alpha)),
                        Status::Completed if row.rec.signature == Some(crate::model::Signature::Broken) => (tr("list.sig_broken").to_string(), fade(pal.danger, alpha)),
                        Status::Completed if row.unpacked => (tr("list.unpacked").to_string(), faint),
                        _ => (row.host.clone(), faint),
                    };
                    let st = widgets::appear_t(&ctx, Id::new(("ck_stamp", row.id)), row.rec.checksum_ok, now);
                    let shake = if row.rec.status == Status::Completed && row.rec.checksum_ok == Some(false) { stamp(st, false).1 } else { 0.0 };
                    // The line cross-fades when it comes to say something else; a countdown or
                    // an expected time moving on isn't that.
                    let says = Id::new((std::mem::discriminant(&row.rec.status), std::mem::discriminant(&stop), row.missing, row.unpacked, row.retry_at.is_some())).value();
                    // What the mark can't say by itself, after the host.
                    let note = match stop {
                        _ if has_status => None,
                        Stop::Paused(_) => Some((row.status_label(&self.queues), pal.warning)),
                        Stop::Waiting | Stop::Scheduled(_) => Some((row.status_label(&self.queues), pal.text_dim)),
                        Stop::Running(_) if row.rec.status != Status::Downloading => Some((row.status_label(&self.queues), pal.text_dim)),
                        _ => None,
                    };
                    // A queued one adds when it should start and be done.
                    let note = note.map(|(mut text, col)| {
                        if let Some(e) = cache.expected.get(&row.id) {
                            let now = util::now_unix();
                            // "Starts 01:30" doesn't say which day when it is days away.
                            if !row.waiting && e.start - now >= 86_400 {
                                text = trf("q.sub_starts", &[("time", &super::expect::when_text(e.start, now))]);
                            }
                            if row.waiting && e.start > now + 60 {
                                text = format!("{text}, {}", trf("exp.start", &[("time", &super::expect::when_text(e.start, now))]));
                            }
                            text = format!("{text}, {}", trf("exp.done", &[("time", &super::expect::when_text(e.finish, now))]));
                        }
                        (text, col)
                    });
                    let draw = |sub: &str, sub_col: eframe::egui::Color32, note: &Option<(String, eframe::egui::Color32)>, x: f32, op: f32| {
                        let sr = paint_text(&painter, pos2(x, cy + 10.0), Align2::LEFT_CENTER, sub, 11.5, fade(sub_col, op), c.w - 52.0);
                        if let Some((note, col)) = note {
                            let dot = paint_text(&painter, pos2(sr.right() + 5.0, cy + 10.0), Align2::LEFT_CENTER, "·", 11.5, fade(faint, op), 10.0);
                            let room = tx + c.w - 46.0 - (dot.right() + 5.0);
                            if room > 24.0 {
                                paint_text(&painter, pos2(dot.right() + 5.0, cy + 10.0), Align2::LEFT_CENTER, note, 11.5, fade(*col, alpha * op), room);
                            }
                        }
                        sr
                    };
                    let (old, t) = widgets::change_fade(&ctx, id.with("sub"), says, (sub.clone(), sub_col, note.clone()));
                    let mut op = 1.0;
                    if let Some((sub, sub_col, note)) = old {
                        let (out, into) = widgets::swap_alpha(t);
                        draw(&sub, sub_col, &note, tx, out);
                        op = into;
                    }
                    let sr = draw(&sub, sub_col, &note, tx + shake, op);
                    // A verified download says so after its host.
                    if row.rec.status == Status::Completed && row.rec.checksum_ok == Some(true) && !row.missing && !row.unpacked {
                        if let Some(h) = &row.rec.checksum {
                            let green = fade(pal.success, alpha);
                            let dot = paint_text(&painter, pos2(sr.right() + 6.0, cy + 10.0), Align2::LEFT_CENTER, "·", 11.5, faint, 10.0);
                            let mx = dot.right() + 11.0;
                            let room = c.w - 52.0 - (mx + 8.0 - tx);
                            if room > 30.0 {
                                let (scale, _) = stamp(st, true);
                                stamp_ring(&painter, pos2(mx, cy + 10.5), st, true, green);
                                widgets::paint_mark(&painter, pos2(mx, cy + 10.5), 8.5 * scale, true, green);
                                let label = trf("list.ck_ok", &[("algo", &crate::checksum::algo_name(h))]);
                                paint_text(&painter, pos2(mx + 8.0, cy + 10.0), Align2::LEFT_CENTER, &label, 11.5, green, room);
                            }
                        }
                    }
                }
                "col.size" => {
                    let dl = row.downloaded;
                    match row.rec.total_size {
                        Some(t) if tight => {
                            paint_text(&painter, at(c, 0.0), Align2::LEFT_CENTER, &util::format_size(t), 13.0, text, c.w - 8.0);
                        }
                        Some(t) => {
                            let two = row.rec.status != Status::Completed && dl > 0;
                            let dy = anim::smooth(&ctx, id.with("size_dy"), if two { -8.0 } else { 0.0 }, 12.0);
                            paint_text(&painter, at(c, dy), Align2::LEFT_CENTER, &util::format_size(t), 13.0, text, c.w - 8.0);
                            // Eases between engine updates instead of jumping every half second.
                            let done = two.then(|| {
                                let shown = anim::smooth_live(&ctx, id.with("dl"), dl as f32, 5.0).max(0.0) as u64;
                                trf("list.done", &[("size", &util::format_size(shown))])
                            });
                            if let Some((done, a)) = widgets::lingering(&ctx, id.with("done_line"), done) {
                                paint_text(&painter, at(c, 10.0), Align2::LEFT_CENTER, &done, 11.0, fade(faint, a), c.w - 8.0);
                            }
                        }
                        None if dl > 0 => {
                            paint_text(&painter, at(c, 0.0), Align2::LEFT_CENTER, &util::format_size(dl), 13.0, text, c.w - 8.0);
                        }
                        None => {
                            paint_text(&painter, at(c, 0.0), Align2::LEFT_CENTER, tr("list.unknown"), 13.0, faint, c.w - 8.0);
                        }
                    }
                }
                // A finished download's mark already says so: its bar fades away.
                "col.progress" => {
                    let finished = row.rec.status == Status::Completed;
                    // Nothing to show for a download that has nothing yet (no "0%", no empty
                    // bar); the line and its figure fade in and out as that changes.
                    let shown = row.running || row.downloaded > 0 || finished;
                    let here = anim::ease_in_out(anim::timed_toggle(&ctx, id.with("cell"), shown, 0.2));
                    if here <= 0.0 {
                        continue;
                    }
                    let alpha = alpha * here;
                    // A download that finishes in view arrives at the end of its line first.
                    let since = widgets::since_finished(&ctx, id.with("arrive"), finished, now);
                    if finished && !(anim::enabled() && since.is_some_and(|s| s < widgets::ARRIVAL)) {
                        continue;
                    }
                    let bar_w = c.w - 66.0;
                    let bar = Rect::from_min_size(pos2(x(c) + 6.0, cy - 3.0), vec2(bar_w, 6.0));
                    let scol = anim::smooth_color(&ctx, id.with("pc"), super::rows::status_bar_color(pal, row), 8.0);
                    let failed = matches!(row.rec.status, Status::Failed(_));
                    let broken = anim::bool_anim(&ctx, id.with("brk"), failed, 6.0);
                    // 1 while connecting; the connecting line morphs into the bar when the
                    // answer comes. A cell on its way out keeps the shape it had.
                    let waiting = ctx.data_mut(|d| {
                        let was: &mut bool = d.get_temp_mut_or_default(id.with("waiting"));
                        if shown {
                            *was = row.rec.status == Status::Connecting && row.downloaded == 0;
                        }
                        *was
                    });
                    let wait = anim::ease_in_out(anim::timed_toggle(&ctx, id.with("wait"), waiting, 0.25));
                    if let Some(since) = since {
                        widgets::paint_arrival(&painter, &ctx, id.with("p"), bar, scol, pal.track, pal.surface, since, alpha);
                        anim::request_frame(&ctx);
                    } else if wait > 0.0 {
                        widgets::paint_waiting(&painter, bar, scol, pal.track, now, alpha, wait, 6.0);
                    } else {
                        let pace = if row.running { widgets::flow_pace(row.speed) } else { 0.0 };
                        let look = widgets::Look { pace, hole: pal.surface, broken };
                        widgets::paint_progress(&painter, &ctx, id.with("p"), bar, row.progress(), scol, pal.track, row.running, now, alpha, look);
                    }
                    let pct = row
                        .progress()
                        .map(|p| format!("{:.0}%", anim::smooth_live(&ctx, id.with("pct"), p * 100.0, 5.0).floor()))
                        .unwrap_or_else(|| util::NO_VALUE.into());
                    // The figure leaves with the line it belongs to.
                    let leaving = since.map_or(0.0, |s| ((s - 0.9) / (widgets::ARRIVAL - 0.9)).clamp(0.0, 1.0));
                    paint_text(&painter, pos2(x(c) + c.w - 14.0, cy), Align2::RIGHT_CENTER, &pct, 12.5, fade(pal.text_dim, alpha * (1.0 - leaving)), 50.0);
                }
                // Both fade out with their last figure on a pause or a finish.
                "col.speed" => {
                    let s = (row.running && row.speed > 0.0).then(|| util::format_speed(anim::smooth_live(&ctx, id.with("spd"), row.speed as f32, 4.0) as f64));
                    if let Some((s, a)) = widgets::lingering(&ctx, id.with("spd_cell"), s) {
                        paint_text(&painter, at(c, 0.0), Align2::LEFT_CENTER, &s, 14.0, fade(text, a), c.w - 8.0);
                    }
                }
                "col.eta" => {
                    if let Some((s, a)) = widgets::lingering(&ctx, id.with("eta_cell"), row.eta().map(util::format_eta)) {
                        paint_text(&painter, at(c, 0.0), Align2::LEFT_CENTER, &s, 13.0, fade(text, a), c.w - 8.0);
                    }
                }
                "col.status" => {
                    let scol = anim::smooth_color(&ctx, id.with("sc"), status_color(pal, row), 8.0);
                    let pulse = (row.rec.status == Status::Downloading && anim::enabled())
                        .then(|| ((now * 0.9 + row.id as f64 * 0.13) % 1.0) as f32);
                    widgets::paint_badge(&painter, pos2(x(c) + 4.0, cy), &row.status_label(&self.queues), scol, alpha * (1.0 - act), pulse);
                }
                // A branch's files came with their group: its row says when.
                "col.added" if !child => {
                    paint_text(&painter, at(c, 0.0), Align2::LEFT_CENTER, &added_short(row.rec.added_at), 12.5, dim, c.w - 8.0);
                }
                _ => {}
            }
        }

        // A finished download has no bar, speed or time left: one line about how it went takes
        // their place. A file that has gone says so under its name instead.
        let took = row.rec.active_time();
        if row.rec.status == Status::Completed && !row.missing && took > 0.0 && row.downloaded > 0 {
            let live = |c: &&Col| matches!(c.title, "col.progress" | "col.speed" | "col.eta");
            // The first of those three, and as many as stand beside it (columns can be reordered).
            let first = cols.iter().position(|c| live(&c));
            if let Some(first) = first {
                let room: f32 = cols[first..].iter().take_while(live).map(|c| c.w).sum::<f32>() - 14.0;
                let speed = util::format_speed(row.downloaded as f64 / took);
                let mut line = trf("list.took", &[("time", &util::format_eta(took.max(1.0))), ("speed", &speed)]);
                // Where the whole line doesn't fit, the average alone.
                if painter.layout_no_wrap(line.clone(), egui::FontId::proportional(12.5), faint).size().x > room {
                    line = trf("graph.average_short", &[("speed", &speed)]);
                }
                // It comes in once the bar that just arrived has left the room.
                let done = match widgets::since_finished(&ctx, id.with("arrive"), true, now) {
                    Some(since) if anim::enabled() => {
                        if since < widgets::ARRIVAL + 0.2 {
                            anim::request_frame(&ctx);
                        }
                        ((since - widgets::ARRIVAL + 0.1) / 0.3).clamp(0.0, 1.0)
                    }
                    _ => 1.0,
                };
                paint_text(&painter, at(&cols[first], 0.0), Align2::LEFT_CENTER, &line, 12.5, fade(faint, done), room);
            }
        }

        // On hover, the one thing you'd most likely do: pause, resume, open or find the file.
        // Everything else is in the right-click menu and the details panel.
        if act > 0.01 {
            let mut buttons: Vec<(Icon, &str, Action, f32)> = Vec::new();
            // Pause and resume share one button whose icon morphs between ▶ and ❚❚.
            let pp = anim::bool_anim(&ctx, id.with("pp"), row.running, 11.0);
            if row.missing {
                buttons.push((Icon::Search, tr("menu.locate"), Action::LocateFile(row.id), 0.0));
            } else if row.rec.status == Status::Completed {
                buttons.push((Icon::OpenFile, tr("menu.open"), Action::OpenFile(row.id), 0.0));
                buttons.push((Icon::Folder, tr("menu.folder"), Action::OpenFolder(row.id), 0.0));
            } else if row.running {
                buttons.push((Icon::PlayPause, tr("menu.pause"), Action::Pause(vec![row.id]), pp));
            } else if row.is_failed() {
                // Its own arrow, so that a failed row doesn't look like a paused one.
                buttons.push((Icon::Refresh, tr("menu.retry"), Action::Start(vec![row.id]), 0.0));
            } else {
                let tip = tr(&row.start_key("menu"));
                buttons.push((Icon::PlayPause, tip, Action::Start(vec![row.id]), pp));
            }
            let row_bg = over(fade(bg, alpha), pal.bg);
            asked_menu = self.hover_buttons(ui, pal, &painter, id, r, row_bg, act, alpha, tight, buttons);
        }

        if resp.clicked() {
            let m = ctx.input(|i| i.modifiers);
            self.click_line(row.id, m, cache);
        }
        if resp.double_clicked() {
            self.actions.push(if row.rec.status == Status::Completed {
                Action::OpenFile(row.id)
            } else if row.running {
                Action::Pause(vec![row.id])
            } else {
                Action::Start(vec![row.id])
            });
        }
        resp.context_menu(|ui| self.row_menu(ui, pal, row));
        // Only when the menu came to this row: a right-click on the very edge of another
        // row's open menu also reaches the row under it, and the highlight left that menu.
        if (resp.secondary_clicked() || asked_menu) && resp.context_menu_opened() && !selected {
            self.selected = [row.id].into_iter().collect();
            self.anchor = Some(row.id);
        }
    }

    /// The list's keys don't move egui's focus, so a screen reader hears the cursor's row
    /// through a live region instead. The words are fixed when the cursor arrives, so a
    /// running download isn't read out again with every percent.
    fn announce_row(&self, ui: &mut Ui, row: &RowData, rect: Rect) {
        let id = Id::new("row_announce");
        let said = ui.data(|d| d.get_temp::<(u64, String)>(id)).filter(|(at, _)| *at == row.id);
        let text = said.map(|(_, text)| text).unwrap_or_else(|| {
            let pct = row.progress().map(|p| format!(", {:.0}%", p * 100.0)).unwrap_or_default();
            let text = format!("{}, {}{pct}", row.rec.file_name, row.status_label(&self.queues));
            ui.data_mut(|d| d.insert_temp(id, (row.id, text.clone())));
            text
        });
        let node = ui.interact(Rect::from_min_size(rect.min, vec2(1.0, 1.0)), id, Sense::hover());
        node.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, &text));
        ui.ctx().accesskit_node_builder(node.id, |n| {
            n.set_role(egui::accesskit::Role::Status);
            n.set_live(egui::accesskit::Live::Polite);
        });
    }

    /// A click on a line (a download, or a group's row, which stands for all its files).
    pub(super) fn click_line(&mut self, key: u64, m: Modifiers, cache: &RowCache) {
        let Some(k) = cache.line_of(key) else { return };
        if m.shift {
            if let Some(ia) = self.anchor.and_then(|a| cache.line_of(a)) {
                if !m.command {
                    self.selected.clear();
                }
                for line in ia.min(k)..=ia.max(k) {
                    self.selected.extend(cache.line_ids(line));
                }
                self.cursor = Some(key);
                return;
            }
        }
        let ids = cache.line_ids(k);
        if m.command {
            if ids.iter().all(|id| self.selected.contains(id)) {
                ids.iter().for_each(|id| {
                    self.selected.remove(id);
                });
            } else {
                self.selected.extend(ids);
            }
        } else {
            self.selected = ids.into_iter().collect();
        }
        self.anchor = Some(key);
        self.cursor = Some(key);
    }

    /// How far out of the list a line has gone: a group's row goes only when all its files do.
    fn line_removal(&self, cache: &RowCache, k: usize, now: f64) -> f32 {
        match cache.lines[k] {
            Line::Row(i) | Line::File(i, _) => self.removal_t(cache.rows[i].id, now),
            Line::Head(s) => cache.sets[s].rows.iter().map(|&i| self.removal_t(cache.rows[i].id, now)).fold(1.0, f32::min),
        }
    }

    /// A row's or heading's highlight. It is kept aside and painted under the trail, so the
    /// line runs on across a selected row.
    pub(super) fn row_fill(&mut self, ui: &Ui, rect: Rect, rounding: f32, color: egui::Color32) {
        let seen = rect.intersect(ui.clip_rect());
        if color.a() > 0 && seen.is_positive() {
            self.row_fills.push(Shape::rect_filled(seen, rounding, color.gamma_multiply(ui.opacity())));
        }
    }

    /// The accent arrow at an end of the line, for a running download beyond it. Clicking it
    /// scrolls there.
    fn offscreen_arrow(&mut self, ui: &mut Ui, pal: &Palette, c: Pos2, id: u64, up: bool) {
        let tip = tr(if up { "list.active_above" } else { "list.active_below" });
        let resp = ui.interact(Rect::from_center_size(c, vec2(22.0, 22.0)), Id::new(("offscreen", up)), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, tip));
        let p = ui.painter();
        let plate = Rect::from_center_size(c, vec2(16.0, 16.0));
        p.rect_filled(plate.expand(1.0), super::widgets::RADIUS, pal.bg);
        let h = anim::bool_anim(ui.ctx(), Id::new(("offscreen_h", up)), resp.hovered(), 16.0);
        p.rect_filled(plate, super::widgets::RADIUS, anim::lerp_color(pal.accent_fill, pal.accent_fill_hover(), h));
        if resp.has_focus() {
            p.rect_stroke(plate, super::widgets::RADIUS, Stroke::new(2.0f32, pal.accent), StrokeKind::Outside);
        }
        let d = if up { -1.0 } else { 1.0 };
        p.add(Shape::line(vec![c + vec2(-3.0, -1.5 * d), c + vec2(0.0, 1.5 * d), c + vec2(3.0, -1.5 * d)], Stroke::new(1.6f32, pal.on_accent)));
        if resp.on_hover_text(tip).on_hover_cursor(CursorIcon::PointingHand).clicked() {
            // Only "Now" holds running downloads: folded, it opens first, and the row is
            // scrolled to once the list has it.
            if self.settings.collapsed_groups & (1 << GROUP_NOW) != 0 {
                let mut s = self.settings.clone();
                s.collapsed_groups &= !(1 << GROUP_NOW);
                self.engine.update_settings(s.clone());
                self.settings = s;
                self.pending_reveal = Some((id, ui.input(|i| i.time) + 2.0));
            } else {
                self.scroll_to = Some(id);
            }
        }
    }

    /// A download just added from the dialog: the accent runs down the trail from the Add button
    /// to its mark, getting there as its card lands, then fades while a ring leaves the mark.
    /// `shapes` were reserved under the headings and under the marks; `top` is where the line
    /// passes from the one into the other.
    fn paint_trail_run(&mut self, ui: &Ui, pal: &Palette, shapes: [egui::layers::ShapeIdx; 2], top: Pos2, now: f64) {
        let Some((ids, start)) = &self.trail_run else { return };
        let (ids, start) = (ids.clone(), *start);
        let landed = start + (LAUNCH_FLIGHT / anim::speed().max(0.05)) as f64;
        let out = anim::progress(now, landed, RUN_FADE);
        if !anim::enabled() || out >= 1.0 {
            self.trail_run = None;
            return;
        }
        ui.ctx().request_repaint();
        // A row still in flight has its slot kept in `launch_targets`; a landed one is drawn.
        let marks: Vec<f32> = ids.iter().filter_map(|id| self.launch_targets.get(id).map(|p| p.y).or_else(|| self.row_rects.get(id).map(|r| r.center().y))).collect();
        let Some(to) = marks.iter().copied().reduce(f32::max) else { return };
        let from = self.add_foot;
        let t = anim::progress(now, start, LAUNCH_FLIGHT);
        let head = from + (to - from).max(0.0) * anim::ease_in_out(t);
        let x = top.x;
        let col = fade(pal.accent, 1.0 - out);
        let clip = ui.clip_rect();
        paint_run(ui, shapes, top, (from, head), (t < 1.0).then_some(head), col);
        if t >= 1.0 {
            let r = if self.settings.compact_rows { 10.0 } else { trail::STOP_R };
            let e = anim::ease_out_cubic(out);
            for y in marks {
                if trail::whole(clip, y, r) {
                    ui.painter().circle_stroke(pos2(x, y), r + 1.0 + 7.0 * e, Stroke::new(2.0 * (1.0 - e), fade(pal.accent, 1.0 - e)));
                }
            }
        }
    }

    /// A big download or a queue finished: the mark's ring closes and its check draws itself,
    /// a green line runs from it up the trail to the Add button, and the button gives off a
    /// ring as the line fades. A row out of view starts the run from the list's foot.
    fn paint_victory(&mut self, ui: &Ui, pal: &Palette, shapes: [egui::layers::ShapeIdx; 2], top: Pos2, now: f64) {
        let Some((id, start)) = self.victory else { return };
        let start = start.unwrap_or(now);
        self.victory = Some((id, Some(start)));
        let speed = anim::speed().max(0.05);
        let after = |seconds: f32| start + (seconds / speed) as f64;
        let out = anim::progress(now, after(VICTORY_DELAY + VICTORY_RUN), RUN_FADE);
        if !anim::enabled() || out >= 1.0 {
            self.victory = None;
            return;
        }
        ui.ctx().request_repaint();
        let clip = ui.clip_rect();
        let x = top.x;
        let r = if self.settings.compact_rows { 10.0 } else { trail::STOP_R };
        let row = self.row_rects.get(&id).map(|rect| rect.center().y);
        let drawing = anim::progress(now, start, VICTORY_DRAW);
        // The finished mark again, drawn in over the one the row painted.
        if let Some(y) = row.filter(|y| drawing < 1.0 && trail::whole(clip, *y, r)) {
            let c = pos2(x, y);
            let k = r / trail::STOP_R;
            let p = ui.painter();
            let e = anim::ease_in_out(drawing);
            // Over the row's own colour, so a selected or hovered row gets no dark patch.
            let behind = self.victory_behind;
            p.circle_filled(c, r + 1.0, behind);
            p.circle_filled(c, r, fade(lerp_color(behind, pal.success_bar, 0.2), e));
            let ring: Vec<Pos2> = (0..=48)
                .map(|i| {
                    let a = -std::f32::consts::FRAC_PI_2 + std::f32::consts::TAU * e * i as f32 / 48.0;
                    c + vec2(a.cos(), a.sin()) * (r - 1.25)
                })
                .collect();
            p.add(Shape::line(ring, Stroke::new(2.5f32, fade(pal.success_bar, 1.0 - e * e * e))));
            // The check: its short stroke, then its long one.
            let at = |dx: f32, dy: f32| c + vec2(dx, dy) * k;
            let (a, b, d) = (at(-4.6, 0.3), at(-1.4, 3.5), at(4.8, -3.2));
            let (first, second) = ((e / 0.4).min(1.0), ((e - 0.4) / 0.6).max(0.0));
            let mut points = vec![a, a.lerp(b, first)];
            if second > 0.0 {
                points.push(b.lerp(d, second));
            }
            p.add(Shape::line(points, Stroke::new(1.8 * k.max(0.8), pal.success)));
        }
        let from = row.map_or(clip.bottom(), |y| y.min(clip.bottom()));
        let to = self.add_foot;
        let t = anim::progress(now, after(VICTORY_DELAY), VICTORY_RUN);
        let head = from - (from - to).max(0.0) * anim::ease_in_out(t);
        let col = fade(pal.success_bar, 1.0 - out);
        if t > 0.0 {
            paint_run(ui, shapes, top, (head, from), (t < 1.0).then_some(head), col);
        }
        if t >= 1.0 {
            // Around the Add button's circle, which lies above the list.
            let mut painter = ui.painter().clone();
            painter.set_clip_rect(ui.ctx().screen_rect());
            let e = anim::ease_out_cubic(out);
            painter.circle_stroke(pos2(x, to - 16.0), 17.0 + 7.0 * e, Stroke::new(2.0 * (1.0 - e), fade(pal.success_bar, 1.0 - e)));
        }
    }

    /// A newly added row slides in from the left over a highlight that fades (plays once). One
    /// that a card flew to stays put: it is already where the card set it down.
    fn arrival(&mut self, ui: &Ui, pal: &Palette, id: u64, rect: Rect, icon_dx: f32, now: f64) -> Rect {
        let Some(&t0) = self.arrived.get(&id) else { return rect };
        // Still flying in from the New download dialog: keep the slot empty (the card lands
        // here), and tell the card where that is.
        if now < t0 && anim::enabled() {
            self.launch_targets.insert(id, pos2(rect.left() + icon_dx, rect.center().y));
            ui.ctx().request_repaint();
            return rect.translate(vec2(0.0, 100_000.0));
        }
        self.launch_targets.remove(&id);
        let t = ((now - t0) / 0.9) as f32;
        if !anim::enabled() || !(0.0..1.0).contains(&t) {
            return rect;
        }
        let e = anim::ease_out_cubic(t);
        self.row_fill(ui, rect.shrink2(vec2(8.0, 2.0)), super::widgets::RADIUS, fade(pal.accent_soft, 1.4 * (1.0 - t)));
        ui.ctx().request_repaint();
        let slide = if self.flown.contains(&id) { 0.0 } else { -28.0 * (1.0 - e) };
        rect.translate(vec2(slide, 0.0))
    }

    /// A download that just finished: a soft green sweep crosses its row and a check pops onto
    /// its icon, then both fade (plays once).
    fn finish_flourish(&mut self, ui: &Ui, pal: &Palette, id: u64, rect: Rect, now: f64) {
        let mark = pos2(rect.left() + trail::X, rect.center().y);
        let Some(&t0) = self.finished_at.get(&id) else { return };
        let t = ((now - t0) / 1.3) as f32;
        if !anim::enabled() || !(0.0..1.0).contains(&t) {
            return;
        }
        let p = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
        let x = rect.left() - 140.0 + (rect.width() + 280.0) * anim::ease_in_out(t);
        p.rect_filled(Rect::from_min_max(pos2(x - 140.0, rect.top()), pos2(x + 140.0, rect.bottom())), 0.0, fade(pal.success, 0.12 * (1.0 - t)));
        // A ring spreads from the mark, which has just turned into a check.
        let e = anim::ease_out_cubic((t / 0.6).min(1.0));
        let r = if self.settings.compact_rows { 10.0 } else { trail::STOP_R };
        p.circle_stroke(mark, r + 1.0 + 8.0 * e,Stroke::new(2.0 * (1.0 - e), fade(pal.success_bar, 1.0 - e)));
        ui.ctx().request_repaint();
    }

    fn row_menu(&mut self, ui: &mut Ui, pal: &Palette, row: &RowData) {
        // A long menu on a short window: closer rows first, and scrolling for what still
        // doesn't fit, so no entry ends up below the edge.
        let room = ui.ctx().screen_rect().height();
        if room < 720.0 {
            let spacing = ui.spacing_mut();
            spacing.button_padding.y = 2.0;
            spacing.interact_size.y = 25.0;
            spacing.item_spacing.y = 2.0;
        }
        // The minimum as well as the maximum: otherwise the area takes only what is left below
        // the pointer, and egui never has a reason to move the menu up.
        let most = room - 24.0;
        ScrollArea::vertical().max_height(most).min_scrolled_height(most).show(ui, |ui| self.row_menu_items(ui, pal, row));
    }

    fn row_menu_items(&mut self, ui: &mut Ui, pal: &Palette, row: &RowData) {
        let ids: Vec<u64> = if self.selected.contains(&row.id) {
            self.selected.iter().copied().collect()
        } else {
            vec![row.id]
        };
        let completed = row.rec.status == Status::Completed;
        let running = row.running;
        ui.set_min_width(250.0);
        // The menu leads with what this download is for: opening a finished file, pausing or
        // resuming an unfinished one. Items that don't apply are left out; one that will apply
        // once something else finishes (Download again while running) greys out in its place.
        // Each item's icon is drawn (not an emoji), in room left before its label.
        let pad = widgets::menu_icon_pad(ui);
        let item = |ui: &mut Ui, enabled: bool, icon: Icon, label: &str, keys: &str| -> bool {
            let mut b = egui::Button::new(format!("{pad}{label}"));
            if !keys.is_empty() {
                b = b.shortcut_text(keys);
            }
            let r = ui.add_enabled(enabled, b);
            widgets::menu_icon(ui, &r, icon, None);
            r.clicked()
        };
        // An unpacked archive is gone: its folder is all there is to open.
        if completed && !row.unpacked {
            if item(ui, !row.missing, Icon::OpenFile, tr("menu.open"), "Enter") {
                self.actions.push(Action::OpenFile(row.id));
                ui.close_menu();
            }
            // Programs have nothing to be opened with (Explorer leaves it out for them too).
            let ext = row.rec.file_name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
            let program = matches!(ext.as_str(), "exe" | "msi" | "com" | "scr" | "bat" | "cmd");
            if !row.missing && !program && item(ui, ids.len() == 1, Icon::CatProgram, tr("menu.open_with"), "") {
                self.actions.push(Action::OpenWith(row.id));
                ui.close_menu();
            }
        }
        if running {
            if item(ui, true, Icon::Pause, tr("menu.pause"), "Space") {
                self.actions.push(Action::Pause(ids.clone()));
                ui.close_menu();
            }
        } else if !completed && item(ui, true, Icon::Play, tr(&row.start_key("menu")), "Space") {
            self.actions.push(Action::Start(ids.clone()));
            ui.close_menu();
        }
        if !running && row.rec.start_at.is_some() && item(ui, true, Icon::Calendar, tr("menu.unschedule"), "") {
            self.actions.push(Action::Pause(ids.clone()));
            ui.close_menu();
        }
        if item(ui, true, Icon::Folder, tr("menu.folder"), "Ctrl+Enter") {
            self.actions.push(Action::OpenFolder(row.id));
            ui.close_menu();
        }
        ui.separator();
        if row.missing {
            if item(ui, true, Icon::Search, tr("menu.locate"), "") {
                self.actions.push(Action::LocateFile(row.id));
                ui.close_menu();
            }
        } else if ids.len() > 1 {
            // Any number at once; unfinished ones in the selection stay where they are.
            if item(ui, true, Icon::Folder, tr("menu.move_files"), "") {
                self.actions.push(Action::MoveFiles(ids.clone()));
                ui.close_menu();
            }
        } else if completed && !row.unpacked && item(ui, !row.rec.checksum_checking, Icon::Edit, tr("menu.rename"), "F2") {
            self.actions.push(Action::RenameFile(row.id));
            ui.close_menu();
        }
        if !completed && item(ui, !running, Icon::Link, tr("menu.refresh"), "") {
            self.actions.push(Action::RefreshLink(row.id));
            ui.close_menu();
        }
        if ids.len() == 1 && crate::engine::can_mirror(&row.rec) && item(ui, true, Icon::Link, tr("menu.mirrors"), "") {
            self.actions.push(Action::Mirrors(row.id));
            ui.close_menu();
        }
        if item(ui, !running, Icon::Refresh, tr("menu.again"), "") {
            self.actions.push(Action::Restart(ids.clone()));
            ui.close_menu();
        }
        let has_ck = row.rec.checksum.is_some();
        if has_ck && completed && item(ui, !row.rec.checksum_checking, Icon::NavDone, tr("menu.check_again"), "") {
            self.actions.push(Action::CheckAgain(row.id));
            ui.close_menu();
        }
        // The same place asks for one when there is none to check against.
        if !has_ck && completed && ids.len() == 1 && !row.missing && !row.unpacked && item(ui, true, Icon::NavDone, tr("menu.verify_checksum"), "") {
            self.actions.push(Action::AskChecksum(row.id));
            ui.close_menu();
        }
        if crate::engine::can_order(&row.rec) {
            let on = row.rec.in_order;
            let icon = if on { Icon::NavDone } else { Icon::NavDown };
            if item(ui, true, icon, tr("menu.in_order"), "") {
                self.actions.push(Action::InOrder(ids.clone(), !on));
                ui.close_menu();
            }
            // Only sound and pictures: an unfinished file of any other kind isn't to be opened.
            let playable = matches!(row.category, crate::model::Category::Video | crate::model::Category::Music);
            if on && playable && ids.len() == 1 && row.downloaded > 0 && item(ui, true, Icon::Play, tr("menu.play_now"), "") {
                self.actions.push(Action::PlayNow(row.id));
                ui.close_menu();
            }
        }
        ui.separator();
        // Queue and speed limit mean nothing for one finished file (Download again first).
        let transferring = !completed || ids.len() > 1;
        if transferring {
            let queues = self.queues.clone();
            let r = ui.menu_button(format!("{pad}{}", tr("menu.move")), |ui| {
                for q in &queues {
                    let current = row.rec.queue_id == Some(q.id);
                    if ui.selectable_label(current, q.display_name()).clicked() {
                        self.actions.push(Action::MoveToQueue(ids.clone(), q.id));
                        ui.close_menu();
                    }
                }
                // One waiting in a queue can also move within it.
                if ids.len() == 1 && self.engine.can_move_in_queue(row.id) {
                    use crate::model::QueueMove;
                    ui.separator();
                    for (key, to) in [("menu.start_next", QueueMove::Next), ("menu.earlier", QueueMove::Earlier), ("menu.later", QueueMove::Later)] {
                        if ui.button(tr(key)).clicked() {
                            self.actions.push(Action::MoveInQueue(row.id, to));
                            ui.close_menu();
                        }
                    }
                }
            });
            widgets::menu_icon(ui, &r.response, Icon::NavQueue, None);
        }
        // Tags: tick the ones these downloads should have, or type a new one.
        let all_tags = self.cache_tags.clone();
        let r = ui.menu_button(format!("{pad}{}", tr("menu.tags")), |ui| {
            for (name, _) in &all_tags {
                let id = crate::model::tag_id(name);
                let has = row.rec.tags.iter().any(|t| crate::model::tag_id(t) == id);
                if ui.selectable_label(has, name.as_str()).clicked() {
                    self.engine.set_tag(&ids, name, !has);
                }
            }
            if !all_tags.is_empty() {
                ui.separator();
            }
            let mut edit = egui::TextEdit::singleline(&mut self.new_tag).desired_width(170.0);
            edit = match self.pal {
                Some(pal) => edit.hint_text(widgets::hint(&pal, tr("menu.new_tag"))),
                None => edit.hint_text(tr("menu.new_tag")),
            };
            let resp = ui.add(edit);
            if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && !self.new_tag.trim().is_empty() {
                let t = std::mem::take(&mut self.new_tag);
                self.engine.set_tag(&ids, &t, true);
                ui.close_menu();
            }
        });
        widgets::menu_icon(ui, &r.response, Icon::Tag, None);
        // Speed limit for these downloads (KB/s).
        if transferring {
            let current = row.rec.speed_limit_kbps;
            let r = ui.menu_button(format!("{pad}{}", tr("menu.limit")), |ui| {
                let presets: [(u64, String); 7] = [
                    (0, tr("menu.limit_none").to_string()),
                    (256, "256 KB/s".into()),
                    (512, "512 KB/s".into()),
                    (1024, "1 MB/s".into()),
                    (2 * 1024, "2 MB/s".into()),
                    (5 * 1024, "5 MB/s".into()),
                    (10 * 1024, "10 MB/s".into()),
                ];
                for (kbps, label) in presets {
                    if ui.selectable_label(current == kbps, label).clicked() {
                        self.engine.set_speed_limit(&ids, kbps);
                        ui.close_menu();
                    }
                }
            });
            widgets::menu_icon(ui, &r.response, Icon::Gauge, None);
        }
        if !completed {
            let by = row.rec.finish_by;
            let r = ui.menu_button(format!("{pad}{}", tr("menu.finish_by")), |ui| {
                let now = util::now_unix();
                // Tonight and tomorrow morning are the usual answers; the rest is typed.
                let mut picked: Option<Option<i64>> = None;
                for hours in [1i64, 3, 8] {
                    if ui.button(trf("pace.in_hours", &[("n", &hours)])).clicked() {
                        picked = Some(Some(now + hours * 3600));
                    }
                }
                for minutes in [23 * 60u16, 8 * 60] {
                    let at = crate::engine::next_time_of_day(minutes);
                    if ui.button(trf("pace.at", &[("when", &super::details::short_datetime(at))])).clicked() {
                        picked = Some(Some(at));
                    }
                }
                ui.horizontal(|ui| {
                    let id = egui::Id::new("finish_by_time");
                    let (mut h, mut m) = ui.ctx().data(|d| d.get_temp::<(u8, u8)>(id)).unwrap_or((18, 0));
                    super::dialogs::time_edit(ui, pal, &mut h, &mut m, tr("menu.finish_by"));
                    ui.ctx().data_mut(|d| d.insert_temp(id, (h, m)));
                    if ui.button(tr("pace.set")).clicked() {
                        picked = Some(Some(crate::engine::next_time_of_day(u16::from(h) * 60 + u16::from(m))));
                    }
                });
                if by.is_some() && ui.button(tr("pace.clear")).clicked() {
                    picked = Some(None);
                }
                if let Some(at) = picked {
                    self.engine.set_finish_by(&ids, at);
                    ui.close_menu();
                }
            });
            widgets::menu_icon(ui, &r.response, Icon::Calendar, None);
        }
        let r = ui.menu_button(format!("{pad}{}", tr("menu.copy_group")), |ui| {
            ui.set_min_width(210.0);
            if item(ui, true, Icon::Link, tr("menu.copy"), "Ctrl+C") {
                self.actions.push(Action::CopyLink(ids.clone()));
                ui.close_menu();
            }
            // The file itself, to paste into a folder, a mail or a chat; and where it is.
            if ((completed && !row.missing && !row.unpacked) || ids.len() > 1) && item(ui, true, Icon::OpenFile, tr("menu.copy_file"), "") {
                self.actions.push(Action::CopyFiles(ids.clone()));
                ui.close_menu();
            }
            if item(ui, true, Icon::Folder, tr("menu.copy_path"), "") {
                self.actions.push(Action::CopyPath(ids.clone()));
                ui.close_menu();
            }
            let hashable = completed && ids.len() == 1 && !row.missing && !row.unpacked;
            let label = if has_ck { "menu.copy_checksum" } else { "menu.copy_sha256" };
            if (has_ck || hashable) && item(ui, true, Icon::Hash, tr(label), "") {
                self.actions.push(Action::CopyChecksum(row.id));
                ui.close_menu();
            }
        });
        widgets::menu_icon(ui, &r.response, Icon::CatOther, None);
        if !row.rec.page_url.is_empty() && item(ui, true, Icon::Link, tr("menu.open_page"), "") {
            ui.ctx().open_url(egui::OpenUrl::new_tab(&row.rec.page_url));
            ui.close_menu();
        }
        if let Some(newer) = &row.rec.newer {
            if item(ui, true, Icon::Link, &trf("menu.get_newer", &[("v", &newer.tag)]), "") {
                self.actions.push(Action::GetNewer(row.id));
                ui.close_menu();
            }
        }
        // One entry either way: a watched download keeps its two actions in a submenu.
        if row.rec.watch {
            let r = ui.menu_button(format!("{pad}{}", tr("det.updates")), |ui| {
                ui.set_min_width(210.0);
                if item(ui, true, Icon::Refresh, tr("menu.check_newer"), "") {
                    self.actions.push(Action::CheckNewer(ids.clone()));
                    ui.close_menu();
                }
                if item(ui, true, Icon::Calendar, tr("menu.unwatch"), "") {
                    self.actions.push(Action::Watch(ids.clone(), false));
                    ui.close_menu();
                }
            });
            widgets::menu_icon(ui, &r.response, Icon::Calendar, None);
        } else if crate::watch::can_watch(&row.rec.url) && item(ui, true, Icon::Calendar, tr("menu.watch"), "") {
            self.actions.push(Action::Watch(ids.clone(), true));
            ui.close_menu();
        }
        if item(ui, true, Icon::CatDocument, tr("menu.log"), "") {
            self.actions.push(Action::ShowLog(row.id));
            ui.close_menu();
        }
        if matches!(row.rec.status, Status::Failed(_)) && item(ui, true, Icon::CatDocument, tr("menu.report"), "") {
            self.actions.push(Action::CopyReport(row.id));
            ui.close_menu();
        }
        ui.separator();
        // The bin, as on the toolbar button these rows fly into.
        if item(ui, true, Icon::Trash, tr("menu.remove"), "Del") {
            self.actions.push(Action::Remove(ids.clone()));
            ui.close_menu();
        }
        let danger = ui.visuals().error_fg_color;
        let delete = egui::Button::new(egui::RichText::new(format!("{pad}{}", tr("menu.delete"))).color(danger)).shortcut_text("Shift+Del");
        let dr = ui.add(delete);
        widgets::menu_icon(ui, &dr, Icon::DeleteFile, Some(danger));
        if dr.clicked() {
            self.actions.push(Action::AskDelete(ids, true));
            ui.close_menu();
        }
    }

    /// First run, while the list is empty: a short, optional setup checklist.
    fn onboarding(&mut self, ui: &mut Ui, pal: &Palette, now: f64) {
        let area = ui.available_rect_before_wrap();
        // Seconds since the card came on screen: the card arrives, then its stops in turn.
        let age = {
            let id = Id::new("ob_arrive");
            let pass = ui.ctx().cumulative_pass_nr();
            let (since, _) = ui.ctx().data_mut(|d| {
                let slot = d.get_temp_mut_or_insert_with(id, || (now, pass));
                if pass > slot.1 + 1 {
                    slot.0 = now;
                }
                slot.1 = pass;
                *slot
            });
            if anim::enabled() {
                ((now - since) as f32 * anim::speed()).max(0.0)
            } else {
                1.0
            }
        };
        if age < 0.8 {
            anim::request_frame(ui.ctx());
        }
        let arrive = |delay: f32| anim::ease_out_cubic(((age - delay) / 0.3).clamp(0.0, 1.0));
        let card_t = arrive(0.0);
        let card = Rect::from_center_size(area.center() + vec2(0.0, (1.0 - card_t) * 16.0), vec2(600.0f32.min(area.width() - 32.0), 450.0));
        let mut painter = ui.painter().clone();
        painter.multiply_opacity(card_t);
        painter.rect_filled(card.translate(vec2(0.0, 6.0)), 6.0,fade(pal.shadow, 0.35));
        painter.rect_filled(card, 6.0, pal.surface);
        painter.rect_stroke(card, 6.0,Stroke::new(1.0f32, pal.border), StrokeKind::Inside);
        let t = if anim::enabled() { now } else { 0.0 };
        widgets::paint_logo(&painter, Rect::from_center_size(pos2(card.center().x, card.top() + 50.0), vec2(52.0, 52.0)), t, 0.0);
        painter.text(pos2(card.center().x, card.top() + 96.0), Align2::CENTER_CENTER, tr("ob.title"), FontId::proportional(20.0), pal.text);
        painter.text(pos2(card.center().x, card.top() + 122.0), Align2::CENTER_CENTER, tr("ob.sub"), FontId::proportional(14.0), pal.text_dim);

        let ext = self.engine.extension_seen();
        let mut s = self.settings.clone();
        let mut changed = false;
        // Short enough to fit the smallest window with all four steps.
        let (rows_top, row_h) = (card.top() + 148.0, 58.0);
        let row_rect = |k: usize, t: f32| Rect::from_min_size(pos2(card.left() + 20.0, rows_top + k as f32 * row_h + (1.0 - t) * 10.0), vec2(card.width() - 40.0, row_h - 8.0));
        let row_t = |k: usize| arrive(0.12 + k as f32 * 0.09);
        for k in 0..4 {
            let mut p = painter.clone();
            p.multiply_opacity(row_t(k));
            p.rect_filled(row_rect(k, row_t(k)), super::widgets::RADIUS, pal.surface2);
        }
        // The steps are stops on one line, which draws downward as they arrive.
        let stop = |k: usize| pos2(card.left() + 44.0, row_rect(k, row_t(k)).center().y);
        let drawn = anim::ease_in_out(((age - 0.16) / 0.4).clamp(0.0, 1.0));
        let (first, last) = (stop(0), stop(3));
        painter.line_segment([first, pos2(first.x, egui::lerp(first.y..=last.y, drawn))], Stroke::new(3.0f32, pal.accent));
        for k in 0..4 {
            let r = row_rect(k, row_t(k));
            let mut painter = painter.clone();
            painter.multiply_opacity(row_t(k));
            let done = match k {
                0 => ext,
                2 => s.start_with_windows,
                _ => false,
            };
            // Seeded with what is true already, so only a step completed here pops.
            let done_t = anim::bool_anim(ui.ctx(), Id::new(("ob_done", k)), done, 10.0);
            let mc = stop(k);
            painter.circle_filled(mc, 12.0, pal.surface2);
            painter.circle_stroke(mc, 11.0, Stroke::new(2.5f32, pal.accent));
            painter.text(mc, Align2::CENTER_CENTER, (k + 1).to_string(), FontId::proportional(12.0), fade(pal.text, 1.0 - done_t));
            if done_t > 0.0 {
                // Grows a little past its size and settles.
                let radius = 12.5 * (done_t + (done_t * std::f32::consts::PI).sin() * 0.25);
                painter.circle_filled(mc, radius, pal.success);
                widgets::paint_tick(&painter, mc, radius, pal.surface);
            }
            let (title, sub) = match k {
                0 => (tr("ob.ext"), tr("ob.ext_sub").to_string()),
                1 => (tr("ob.folder"), s.download_dir.display().to_string()),
                2 => (tr("set.startup"), tr("ob.startup_sub").to_string()),
                _ => (tr("ob.import"), tr("ob.import_sub").to_string()),
            };
            // Room for the row's control: a button, or just a toggle.
            let ctl_w = match k {
                0 if ext => 90.0,
                2 => widgets::toggle_width(ui),
                // Wide enough for the longest button text, so the line beside it stops short.
                _ => 150.0,
            };
            let (tx, text_w) = (r.left() + 48.0, r.width() - 48.0 - ctl_w - 12.0);
            paint_text(&painter, pos2(tx, r.center().y - 9.0), Align2::LEFT_CENTER, title, 14.0, pal.text, text_w);
            paint_text(&painter, pos2(tx, r.center().y + 10.0), Align2::LEFT_CENTER, &sub, 12.0, pal.text_dim, text_w);
            let ctl = Rect::from_min_max(pos2(r.right() - 12.0 - ctl_w, r.top()), pos2(r.right() - 12.0, r.bottom()));
            let shown = row_t(k);
            let mut controls = |ui: &mut Ui| match k {
                0 if ext => {
                    ui.label(RichText::new(tr("ob.ext_ok")).size(12.0).color(fade(pal.success, done_t)));
                }
                0 => {
                    if widgets::button(ui, pal, tr("ob.ext_get"), Kind::Secondary, true).clicked() {
                        let _ = open::that(EXTENSION_URL);
                    }
                }
                1 => {
                    if widgets::button(ui, pal, tr("add.browse"), Kind::Secondary, true).clicked() {
                        if let Some(p) = super::file_dialog().set_directory(&s.download_dir).pick_folder() {
                            s.download_dir = p;
                            changed = true;
                        }
                    }
                }
                2 => {
                    if widgets::toggle(ui, pal, &mut s.start_with_windows).changed() {
                        changed = true;
                    }
                }
                _ => {
                    if widgets::button(ui, pal, tr("set.import"), Kind::Secondary, true).clicked() {
                        self.actions.push(Action::OpenImport);
                    }
                }
            };
            ui.scope_builder(egui::UiBuilder::new().max_rect(ctl).layout(egui::Layout::right_to_left(egui::Align::Center)), |ui| {
                ui.multiply_opacity(shown);
                controls(ui);
            });
        }
        let fy = rows_top + 4.0 * row_h + 18.0;
        let footer = Rect::from_min_max(pos2(card.left() + 20.0, fy), pos2(card.right() - 20.0, fy + 36.0));
        ui.scope_builder(egui::UiBuilder::new().max_rect(footer).layout(egui::Layout::right_to_left(egui::Align::Center)), |ui| {
            ui.multiply_opacity(arrive(0.36));
            if widgets::icon_text_button(ui, pal, Icon::Plus, tr("ob.add"), Kind::Primary, true).clicked() {
                self.actions.push(Action::OpenAdd);
            }
            if widgets::button(ui, pal, tr("ob.skip"), Kind::Ghost, true).clicked() {
                s.onboarding_done = true;
                changed = true;
            }
        });
        if changed {
            self.engine.update_settings(s);
        }
    }

    /// `appear` (0..1): fades and rises in as the list empties.
    fn empty_state(&mut self, ui: &mut Ui, pal: &Palette, now: f64, appear: f32) {
        let first_run = !self.settings.onboarding_done && self.filter == Filter::All && self.search.is_empty();
        // Leaving the first-run card (Skip, another view) fades into the usual empty list.
        let after_card = anim::bool_anim(ui.ctx(), Id::new("ob_gone"), !first_run, 6.0);
        if first_run {
            self.onboarding(ui, pal, now);
            return;
        }
        let appear = appear * after_card;
        ui.multiply_opacity(appear);
        let rect = ui.available_rect_before_wrap();
        let c = rect.center() - vec2(0.0, 50.0 - (1.0 - appear) * 14.0);
        let painter = ui.painter();
        widgets::paint_logo_drop(painter, Rect::from_center_size(c, vec2(76.0, 76.0)), now);
        // Each view says what would be there, and offers the one useful next step.
        let searching = !self.search.trim().is_empty();
        let (title, sub): (String, &str) = if searching {
            (trf("empty.search", &[("q", &self.search.trim())]), tr("empty.no_match_sub"))
        } else {
            match self.filter {
                Filter::All => (tr("empty.none").into(), tr("empty.none_sub")),
                Filter::Active => (tr("empty.active").into(), tr("empty.active_sub")),
                Filter::Completed => (tr("empty.done").into(), tr("empty.done_sub")),
                Filter::Unfinished => (tr("empty.unfinished").into(), tr("empty.unfinished_sub")),
                Filter::Category(cat) => (trf("empty.category", &[("cat", &cat.label())]), tr("empty.category_sub")),
                Filter::Queue(_) => (tr("empty.queue").into(), tr("empty.queue_sub")),
                Filter::Tag(_) => (tr("empty.tag").into(), tr("empty.tag_sub")),
                Filter::View(_) => (tr("empty.search").replace("{q}", "").trim().to_string(), tr("empty.no_match_sub")),
            }
        };
        let wrap = rect.width() - 48.0;
        widgets::paint_text(painter, c + vec2(0.0, 72.0), Align2::CENTER_CENTER, &title, 20.0, pal.text, wrap);
        widgets::paint_text(painter, c + vec2(0.0, 100.0), Align2::CENTER_CENTER, sub, 14.0, pal.text_dim, wrap);
        let btn = Rect::from_center_size(c + vec2(0.0, 144.0), vec2(360.0, 36.0));
        let clicked = ui
            .scope_builder(egui::UiBuilder::new().max_rect(btn).layout(egui::Layout::top_down(egui::Align::Center)), |ui| {
                if searching {
                    widgets::button(ui, pal, tr("empty.clear_search"), Kind::Secondary, true).clicked()
                } else {
                    widgets::icon_text_button(ui, pal, Icon::Plus, tr("empty.add"), Kind::Primary, true).clicked()
                }
            })
            .inner;
        if clicked {
            if searching {
                self.search.clear();
            } else {
                self.actions.push(Action::OpenAdd);
            }
        }
    }
}

/// `top` drawn over `bottom` (both premultiplied), as one opaque-equivalent colour.
pub(super) fn over(top: egui::Color32, bottom: egui::Color32) -> egui::Color32 {
    let k = 1.0 - top.a() as f32 / 255.0;
    let ch = |t: u8, b: u8| (t as f32 + b as f32 * k).round().min(255.0) as u8;
    egui::Color32::from_rgba_premultiplied(ch(top.r(), bottom.r()), ch(top.g(), bottom.g()), ch(top.b(), bottom.b()), ch(top.a(), bottom.a()))
}

/// `rect` to click on, or nowhere when only a few pixels of it peek in at the edge of the
/// list: egui gives a tie to such a thin target, so it would take the click from the arrow on
/// it. (A weaker sense isn't enough: opening a context menu adds click sensing back.)
pub(super) fn unless_sliver(ui: &Ui, rect: Rect) -> Rect {
    if rect.intersect(ui.clip_rect()).height() <= 16.0 {
        Rect::NOTHING
    } else {
        rect
    }
}

impl App {
    /// Size, date added and site filters, and saving the whole view under a name.
    /// Slides open below the top bar (and closed again), as one card of matching pills.
    fn filter_bar_ui(&mut self, ui: &mut Ui, pal: &Palette) {
        let ctx = ui.ctx().clone();
        let open = self.filter_bar || self.smart.is_active();
        let t = anim::ease_in_out(anim::bool_anim(&ctx, Id::new("fbar_open"), open, 11.0));
        if t <= 0.001 {
            return;
        }
        let sizes = [tr("flt.any"), tr("flt.s1"), tr("flt.s2"), tr("flt.s3"), tr("flt.s4")];
        let dates = [tr("flt.any"), tr("flt.a1"), tr("flt.a2"), tr("flt.a3"), tr("flt.a4")];
        const GAP: f32 = 8.0;
        const SITE_W: f32 = 170.0;
        const NAME_W: f32 = 150.0;
        const PAD: f32 = 8.0;
        let in_view = matches!(self.filter, Filter::View(_));
        // One row when everything fits, otherwise the saved-view controls go on a second row.
        let left_w = widgets::pill_select_width(ui, tr("flt.size"), &sizes)
            + widgets::pill_select_width(ui, tr("flt.added"), &dates)
            + SITE_W
            + widgets::small_button_width(ui, Some(Icon::Close), tr("flt.clear"))
            + 3.0 * GAP;
        let right_w = NAME_W
            + widgets::small_button_width(ui, Some(Icon::Plus), tr("flt.save"))
            + if in_view { widgets::small_button_width(ui, Some(Icon::Trash), tr("flt.delete")) + GAP } else { 0.0 }
            + GAP;
        // Clear of the trail on the left.
        let lead = trail::INSET - 4.0;
        let outer_w = ui.available_width();
        let full_w = outer_w - lead - 8.0;
        let two_rows = left_w + right_w + 24.0 + 2.0 * (PAD + 4.0) > full_w;
        let rows = if two_rows { 2.0 } else { 1.0 };
        let card_h = rows * widgets::PILL_H + (rows - 1.0) * GAP + 2.0 * PAD;
        let (top_m, bottom_m) = (2.0, 8.0);
        let full_h = top_m + 6.0 + card_h + bottom_m;

        // The gap egui would put after the bar opens with it (added on its own, it would push the
        // list down all at once on the first frame). Whole pixels only: at a fraction of one,
        // the list's text and boxes round different ways and shimmer as it moves.
        let ppp = ctx.pixels_per_point();
        let whole = |v: f32| (v * ppp).round() / ppp;
        let gap = std::mem::replace(&mut ui.spacing_mut().item_spacing.y, 0.0);
        let (outer, _) = ui.allocate_exact_size(vec2(outer_w, whole((full_h + gap) * t)), Sense::hover());
        ui.spacing_mut().item_spacing.y = gap;
        // The card slides down a little as it opens, clipped to the space it has so far.
        let card = Rect::from_min_size(pos2(outer.left() + lead, outer.top() + top_m + 6.0 - whole((1.0 - t) * 10.0)), vec2(full_w, card_h));
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(card.shrink2(vec2(PAD + 4.0, PAD)))
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        child.set_clip_rect(outer.intersect(ui.clip_rect()));
        child.multiply_opacity(t);
        child.painter().rect_filled(card, super::widgets::RADIUS, pal.surface);
        child.painter().rect_stroke(card, super::widgets::RADIUS,Stroke::new(1.0f32, fade(pal.border, 0.7)), egui::StrokeKind::Inside);

        child.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            widgets::pill_select(ui, pal, Id::new("flt_size"), tr("flt.size"), &sizes, &mut self.smart.size);
            widgets::pill_select(ui, pal, Id::new("flt_added"), tr("flt.added"), &dates, &mut self.smart.added);
            let active = !self.smart.site.trim().is_empty();
            widgets::pill_field(ui, pal, Id::new("flt_site"), Some(Icon::Link), &mut self.smart.site, tr("flt.site"), SITE_W, active);
            let any = anim::bool_anim(&ctx, Id::new("flt_clear"), self.smart.is_active(), 14.0);
            if any > 0.01 {
                ui.scope(|ui| {
                    ui.multiply_opacity(any);
                    if widgets::small_button(ui, pal, Some(Icon::Close), tr("flt.clear"), Kind::Ghost, any > 0.5).clicked() {
                        self.smart = Default::default();
                    }
                });
            }
            if !two_rows {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = GAP;
                    self.view_controls(ui, pal, true, NAME_W);
                });
            }
        });
        if two_rows {
            child.add_space(GAP);
            child.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = GAP;
                self.view_controls(ui, pal, false, NAME_W);
            });
        }
    }

    /// Name and save the current view; delete the saved view being shown. `rtl`: laid out from
    /// the right edge, so the order is reversed.
    fn view_controls(&mut self, ui: &mut Ui, pal: &Palette, rtl: bool, name_w: f32) {
        let mut delete = false;
        let mut save = false;
        let can = !self.view_name.trim().is_empty();
        // Enter in the name field saves too.
        let name_field = |ui: &mut Ui, s: &mut Self| -> bool {
            let r = widgets::pill_field(ui, pal, Id::new("flt_view_name"), None, &mut s.view_name, tr("flt.view_name"), name_w, false);
            r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && !s.view_name.trim().is_empty()
        };
        let in_view = matches!(self.filter, Filter::View(_));
        if rtl {
            if in_view && widgets::small_button(ui, pal, Some(Icon::Trash), tr("flt.delete"), Kind::Ghost, true).clicked() {
                delete = true;
            }
            save |= widgets::small_button(ui, pal, Some(Icon::Plus), tr("flt.save"), Kind::Secondary, can).clicked() && can;
            save |= name_field(ui, self);
        } else {
            save |= name_field(ui, self);
            save |= widgets::small_button(ui, pal, Some(Icon::Plus), tr("flt.save"), Kind::Secondary, can).clicked() && can;
            if in_view && widgets::small_button(ui, pal, Some(Icon::Trash), tr("flt.delete"), Kind::Ghost, true).clicked() {
                delete = true;
            }
        }
        if delete {
            if let Filter::View(i) = self.filter {
                let mut s = self.settings.clone();
                if (i as usize) < s.views.len() {
                    s.views.remove(i as usize);
                    self.engine.update_settings(s.clone());
                    self.settings = s;
                }
            }
            self.filter = Filter::All;
            self.smart = Default::default();
            self.search.clear();
        }
        if save {
            let view = crate::model::SavedView {
                name: self.view_name.trim().to_string(),
                base: self.base_filter().key(),
                smart: self.smart.clone(),
                search: self.search.clone(),
            };
            let mut s = self.settings.clone();
            s.views.push(view);
            let i = s.views.len() - 1;
            self.engine.update_settings(s.clone());
            self.settings = s;
            self.view_name.clear();
            self.filter = Filter::View(i as u16);
        }
    }
}

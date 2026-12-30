//! The trail: one line that runs from the Add button down through the list, the details panel
//! and the status bar, with a mark on it for each download's state.

use super::anim::{fade, lerp_color};
use super::app::RowData;
use super::theme::Palette;
use crate::model::Status;
use egui::{pos2, vec2, Color32, Painter, Pos2, Rect, Shape, Stroke};

/// The line's distance from the left edge of the content area. Everything on the trail is
/// centred on it.
pub const X: f32 = 26.0;
/// Where row text and highlights begin, clear of the marks.
pub const INSET: f32 = 44.0;
/// A download's mark.
pub const STOP_R: f32 = 12.0;
/// Width of the "Added" time beside the line.
pub const ADDED_W: f32 = 84.0;

/// The line where it only passes through (the details panel and the status bar under it).
pub fn faint_color(pal: &Palette) -> Color32 {
    line_color(pal).gamma_multiply(0.45)
}

pub fn line_color(pal: &Palette) -> Color32 {
    lerp_color(pal.border, pal.text_faint, 0.25)
}

/// A vertical piece of the line. `dashed`: what hasn't happened yet.
pub fn line(p: &Painter, pal: &Palette, x: f32, top: f32, bottom: f32, dashed: bool) {
    if bottom - top < 0.5 {
        return;
    }
    let stroke = Stroke::new(2.0f32, line_color(pal));
    if dashed {
        p.extend(Shape::dashed_line(&[pos2(x, top), pos2(x, bottom)], stroke, 4.0, 4.0));
    } else {
        p.vline(x, top..=bottom, stroke);
    }
}

/// What a download's mark shows. Each state differs in shape as well as colour.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stop {
    Waiting,
    /// The sidebar's Downloading view with nothing downloading: its arrow, without the colour.
    Idle,
    /// Downloading, with the part done.
    Running(f32),
    /// Stopped part way.
    Paused(f32),
    Done,
    /// Finished, but the file is gone.
    Missing,
    Failed,
    /// Finished, and still being checked, scanned or unpacked: how far round its arc is.
    Busy(f32),
    /// Failed, with an automatic retry coming: the part of the wait that has passed.
    Retrying(f32),
    /// Waiting for a set time: the part of the wait that has passed.
    Scheduled(f32),
    /// A station of a queue's line, in its colour: solid while the queue runs.
    Line(Color32, bool),
    /// A group's station, where its branch leaves the line: a ring and a dot in one colour.
    Interchange(Color32),
}

impl Stop {
    pub fn of(row: &RowData) -> Stop {
        let done = row.progress().unwrap_or(0.0);
        match &row.rec.status {
            Status::Completed if row.missing => Stop::Missing,
            Status::Completed if row.busy.is_some() => Stop::Busy(0.0),
            Status::Completed => Stop::Done,
            Status::Failed(_) => match row.retry_at {
                Some(at) => Stop::Retrying(super::rows::part_of(row.retry_from, at, crate::util::now_unix())),
                None => Stop::Failed,
            },
            Status::Downloading | Status::Connecting => Stop::Running(done),
            Status::Stopped if row.running => Stop::Running(done),
            Status::Stopped if row.waiting || row.downloaded == 0 => Stop::Waiting,
            Status::Stopped => Stop::Paused(done),
        }
    }
}

fn arc(p: &Painter, c: Pos2, r: f32, frac: f32, stroke: Stroke) {
    let frac = frac.clamp(0.0, 1.0);
    if frac <= 0.002 {
        return;
    }
    let steps = (48.0 * frac).ceil().max(2.0) as usize;
    let points = (0..=steps)
        .map(|k| {
            let a = -std::f32::consts::FRAC_PI_2 + std::f32::consts::TAU * frac * k as f32 / steps as f32;
            c + vec2(a.cos(), a.sin()) * r
        })
        .collect();
    p.add(Shape::line(points, stroke));
}

/// Draws a mark of radius `r` at `c`. `back` is what lies behind it, so the line doesn't
/// show through a hollow mark.
pub fn mark(p: &Painter, pal: &Palette, c: Pos2, r: f32, stop: Stop, back: Color32, alpha: f32) {
    let k = r / STOP_R;
    let ring = 2.5 * k.max(0.8);
    let back = back.to_opaque();
    p.circle_filled(c, r + 1.0, fade(back, alpha));
    let sym = |col: Color32| Stroke::new(1.8 * k.max(0.8), fade(col, alpha));
    let at = |x: f32, y: f32| c + vec2(x, y) * k;
    let hollow = |edge: Color32| {
        p.circle_stroke(c, r - ring / 2.0, Stroke::new(ring, fade(edge, alpha)));
    };
    match stop {
        Stop::Waiting => hollow(pal.text_faint),
        Stop::Line(col, running) => {
            hollow(col);
            if running {
                p.circle_filled(c, r - ring - 1.2 * k, fade(col, alpha));
            }
        }
        Stop::Interchange(col) => {
            p.circle_stroke(c, r - 1.5 * k, Stroke::new(3.0 * k.max(0.8), fade(col, alpha)));
            p.circle_filled(c, 5.0 * k, fade(col, alpha));
        }
        Stop::Idle => {
            hollow(pal.text_faint);
            let s = sym(pal.text_dim);
            p.line_segment([at(0.0, -3.6), at(0.0, 3.0)], s);
            p.add(Shape::line(vec![at(-2.8, 0.4), at(0.0, 3.2), at(2.8, 0.4)], s));
        }
        // What is happening now is the strongest mark on the line: a solid accent disc,
        // inside a ring that fills with the part done.
        Stop::Running(done) => {
            hollow(pal.track);
            arc(p, c, r - ring / 2.0, done, Stroke::new(ring, fade(pal.accent, alpha)));
            p.circle_filled(c, r - ring - 0.8 * k, fade(pal.accent_fill, alpha));
            let s = sym(pal.on_accent);
            p.line_segment([at(0.0, -3.6), at(0.0, 3.0)], s);
            p.add(Shape::line(vec![at(-2.8, 0.4), at(0.0, 3.2), at(2.8, 0.4)], s));
        }
        Stop::Paused(done) => {
            hollow(pal.track);
            arc(p, c, r - ring / 2.0, done, Stroke::new(ring, fade(pal.warning_bar, alpha)));
            let s = sym(pal.warning);
            p.line_segment([at(-2.2, -3.6), at(-2.2, 3.6)], s);
            p.line_segment([at(2.2, -3.6), at(2.2, 3.6)], s);
        }
        // Done is behind you: a tinted disc, quieter than what still needs attention.
        Stop::Done => {
            p.circle_filled(c, r, fade(lerp_color(back, pal.success_bar, 0.2), alpha));
            p.add(Shape::line(vec![at(-4.6, 0.3), at(-1.4, 3.5), at(4.8, -3.2)], sym(pal.success)));
        }
        // Done's tinted disc, with an arc going round it until the work on the file is over.
        Stop::Busy(turn) => {
            p.circle_filled(c, r, fade(lerp_color(back, pal.success_bar, 0.2), alpha));
            let start = std::f32::consts::TAU * turn - std::f32::consts::FRAC_PI_2;
            let points = (0..=20)
                .map(|i| {
                    let a = start + std::f32::consts::TAU * 0.3 * i as f32 / 20.0;
                    c + vec2(a.cos(), a.sin()) * (r - ring / 2.0)
                })
                .collect();
            p.add(Shape::line(points, Stroke::new(ring, fade(pal.success_bar, alpha))));
        }
        Stop::Retrying(part) => {
            hollow(pal.track);
            arc(p, c, r - ring / 2.0, part, Stroke::new(ring, fade(pal.danger_bar, alpha)));
            let s = sym(pal.danger);
            p.line_segment([at(-2.8, -2.8), at(2.8, 2.8)], s);
            p.line_segment([at(-2.8, 2.8), at(2.8, -2.8)], s);
        }
        // Clock hands, so it differs from a plain wait by shape.
        Stop::Scheduled(part) => {
            hollow(pal.track);
            arc(p, c, r - ring / 2.0, part, Stroke::new(ring, fade(pal.text_dim, alpha)));
            p.add(Shape::line(vec![at(0.0, -4.2), at(0.0, 0.0), at(3.2, 1.6)], sym(pal.text_dim)));
        }
        Stop::Missing => {
            hollow(pal.warning_bar);
            let s = sym(pal.warning);
            p.line_segment([at(0.0, -4.5), at(0.0, 1.0)], s);
            p.circle_filled(at(0.0, 4.2), 1.2 * k, fade(pal.warning, alpha));
        }
        Stop::Failed => {
            p.circle_filled(c, r, fade(pal.danger_bar, alpha));
            let s = sym(back);
            p.line_segment([at(-3.6, -3.6), at(3.6, 3.6)], s);
            p.line_segment([at(-3.6, 3.6), at(3.6, -3.6)], s);
        }
    }
}

/// `mark` that fades from what it showed into what it shows now. Each mark lays down its own
/// backing disc, so drawing the new one over the old is a true cross-fade, with no dip.
#[allow(clippy::too_many_arguments)]
pub fn mark_changing(p: &Painter, ctx: &egui::Context, id: egui::Id, pal: &Palette, c: Pos2, r: f32, stop: Stop, back: Color32, alpha: f32) {
    // A running queue's line has a dot an idle one hasn't: a change of its own.
    let dot = matches!(stop, Stop::Line(_, true));
    let key = egui::Id::new((std::mem::discriminant(&stop), dot)).value();
    let (old, t) = super::widgets::change_fade(ctx, id, key, stop);
    match old {
        Some(old) => {
            mark(p, pal, c, r, old, back, alpha);
            mark(p, pal, c, r, stop, back, alpha * super::anim::ease_in_out(t));
        }
        None => mark(p, pal, c, r, stop, back, alpha),
    }
}

/// How far right of the line a group's branch runs.
pub const BRANCH_DX: f32 = 36.0;

/// A group's branch: it leaves the line under the station at `from` in an S curve, runs down
/// the side and ends in a buffer stop at `end`. A branch still opening is cut off at `end`,
/// the buffer stop riding on its tip.
pub fn branch(from: Pos2, r: f32, end: f32, color: Color32) -> Vec<Shape> {
    let start = from.y + r - 1.0;
    if end <= start + 1.0 {
        return Vec::new();
    }
    let (x0, x1, bend) = (from.x, from.x + BRANCH_DX, 20.0);
    let points = [pos2(x0, start), pos2(x0, start + bend * 0.7), pos2(x1, start + bend * 0.3), pos2(x1, start + bend)];
    let at = |t: f32| {
        let u = 1.0 - t;
        let w = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
        pos2((0..4).map(|i| w[i] * points[i].x).sum(), (0..4).map(|i| w[i] * points[i].y).sum())
    };
    let stroke = Stroke::new(2.0f32, color);
    let mut path: Vec<Pos2> = (0..=16).map(|i| at(i as f32 / 16.0)).take_while(|q| q.y <= end).collect();
    let tip = path.last().map_or(start, |q| q.y);
    if end > start + bend && tip >= start + bend - 0.5 {
        path.push(pos2(x1, end));
    }
    let Some(&last) = path.last() else { return Vec::new() };
    let stop = Shape::line_segment([pos2(last.x - 7.0, last.y), pos2(last.x + 7.0, last.y)], Stroke::new(3.0f32, color));
    vec![Shape::line(path, stroke), stop]
}

/// Whether a mark of radius `r` centred at height `y` fits inside `clip` without being cut.
pub fn whole(clip: Rect, y: f32, r: f32) -> bool {
    y - r >= clip.top() - 0.5 && y + r <= clip.bottom() + 0.5
}

/// The square a mark takes, for hit testing.
pub fn mark_rect(c: Pos2) -> Rect {
    Rect::from_center_size(c, vec2(STOP_R * 2.0, STOP_R * 2.0))
}

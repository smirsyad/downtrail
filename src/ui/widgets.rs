//! Custom animated widgets and painters.

use super::anim::{self, fade, lerp_color, mix};
use super::theme::Palette;
use crate::engine::HISTORY_LEN;
use crate::model::Segment;
use crate::util;
use egui::epaint::Mesh;
use egui::text::{LayoutJob, TextWrapping};
use egui::{
    pos2, vec2, Align2, Color32, Context, CursorIcon, FontFamily, FontId, Id, Painter, Pos2, Rect, Response,
    Sense, Shape, Stroke, StrokeKind, TextFormat, Ui, Vec2,
};
use std::collections::VecDeque;

/// A small vector check mark (`ok`) or cross centred on `c`, `s` wide. Drawn instead of a ✔/✖
/// glyph, which comes from a fallback font with a taller line and nudges nearby text off its
/// baseline.
pub fn paint_mark(painter: &Painter, c: Pos2, s: f32, ok: bool, color: Color32) {
    let stroke = Stroke::new((s * 0.17).max(1.4), color);
    if ok {
        let pts = vec![c + vec2(-0.42 * s, 0.02 * s), c + vec2(-0.12 * s, 0.3 * s), c + vec2(0.42 * s, -0.3 * s)];
        painter.add(Shape::line(pts, stroke));
    } else {
        let d = 0.3 * s;
        painter.line_segment([c + vec2(-d, -d), c + vec2(d, d)], stroke);
        painter.line_segment([c + vec2(-d, d), c + vec2(d, -d)], stroke);
    }
}

/// Paints single-line text, truncated with an ellipsis at `max_w`. Returns the text rect.
pub fn paint_text(
    painter: &Painter,
    pos: Pos2,
    align: Align2,
    text: &str,
    size: f32,
    color: Color32,
    max_w: f32,
) -> Rect {
    paint_text_font(painter, pos, align, text, FontId::proportional(size), color, max_w)
}

/// `paint_text` in a chosen font.
pub fn paint_text_font(painter: &Painter, pos: Pos2, align: Align2, text: &str, font: FontId, color: Color32, max_w: f32) -> Rect {
    let size = font.size;
    let mut job = LayoutJob::single_section(text.to_owned(), TextFormat::simple(font, color));
    job.wrap = TextWrapping {
        max_width: max_w.max(1.0),
        max_rows: 1,
        break_anywhere: true,
        overflow_character: Some('…'),
    };
    let galley = painter.layout_job(job);
    let pos = pos + vec2(0.0, if align.y() == egui::Align::Center { text_center_dy(painter.ctx(), size) } else { 0.0 });
    let rect = align.anchor_size(pos, galley.size());
    painter.galley(rect.min, galley, color);
    rect
}

/// How far to move text that is centred on a line (`Align::Center` vertically) so its letters,
/// not its line box, sit on that line: the line box includes room for descenders below and
/// accents above, which leaves the letters a pixel or so low beside an icon. Measured from the
/// font's own "H" at `size` on every call (egui caches the layout). Don't cache the result: one
/// taken before the app's fonts are in place would stay wrong. The offset puts the top of the
/// text on a whole pixel from the line: left on a half, it rounds up or down by chance and the
/// label shifts a pixel between frames.
pub fn text_center_dy(ctx: &egui::Context, size: f32) -> f32 {
    let galley = ctx.fonts(|f| f.layout_no_wrap("H".into(), FontId::proportional(size), Color32::WHITE));
    let ppp = ctx.pixels_per_point();
    galley
        .rows
        .first()
        .and_then(|row| row.glyphs.first())
        .map(|g| {
            let top = g.pos.y + g.uv_rect.offset.y;
            let cap_center = top + g.uv_rect.size.y / 2.0;
            // A tie (half a pixel) goes up.
            (galley.size().y / 2.0 - (cap_center * ppp + 0.01).round() / ppp).clamp(-3.0, 3.0)
        })
        .unwrap_or(0.0)
}

/// Corner radius of controls, menus, cards and toasts.
pub const RADIUS: f32 = 4.0;

/// egui's slider with nothing of its own showing: it keeps the dragging, the arrow keys and the
/// screen reader support, and `paint_slider` draws it. A round handle, so that egui places the
/// value where the painted stop is.
fn bare_slider(ui: &mut Ui, slider: egui::Slider) -> Response {
    let old = ui.style().clone();
    let v = ui.visuals_mut();
    v.handle_shape = egui::style::HandleShape::Circle;
    v.slider_trailing_fill = false;
    v.selection.stroke = Stroke::NONE;
    for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active] {
        w.bg_fill = Color32::TRANSPARENT;
        w.bg_stroke = Stroke::NONE;
        w.fg_stroke = Stroke::NONE;
        w.expansion = 0.0;
    }
    let s = ui.add(slider);
    ui.set_style(old);
    s
}

/// A line with a stop to drag, like the switches: blue from its first end up to the value. With
/// few steps (`stops` of them) each has its mark on the line.
fn paint_slider(ui: &Ui, pal: &Palette, s: &Response, t: f32, stops: usize) {
    // As egui measures a round handle: the value runs from one radius in to one radius short.
    let inset = s.rect.height() / 2.5;
    let y = s.rect.center().y;
    let (a, b) = (s.rect.left() + inset, s.rect.right() - inset);
    let x = mix(a, b, t.clamp(0.0, 1.0));
    let hover = anim::bool_anim(ui.ctx(), s.id.with("handle"), s.hovered() || s.dragged(), 16.0);
    let rest = lerp_color(pal.track, pal.text_faint, 0.45);
    let p = ui.painter();
    p.rect_filled(Rect::from_min_max(pos2(a, y - 1.5), pos2(b, y + 1.5)), 0.0, rest);
    p.rect_filled(Rect::from_min_max(pos2(a, y - 1.5), pos2(x, y + 1.5)), 0.0, pal.accent_text);
    p.circle_filled(pos2(a, y), 3.0, pal.accent_text);
    p.circle_filled(pos2(b, y), 3.0, if t >= 1.0 { pal.accent_text } else { rest });
    for i in 1..stops {
        let sx = mix(a, b, i as f32 / stops as f32);
        p.circle_filled(pos2(sx, y), 2.5, if sx <= x { pal.accent_text } else { rest });
    }
    let r = 7.5 + hover * 0.8;
    p.circle(pos2(x, y), r, pal.surface, Stroke::new(2.0f32, pal.accent_text));
    if s.has_focus() {
        p.circle_stroke(pos2(x, y), r + 3.0, Stroke::new(1.5f32, pal.accent_text));
    }
}

/// A text field's placeholder, in faint text (4.5:1 on the field). It must be coloured here: the
/// theme sets one colour for all text, and egui would draw the hint in it, like typed text.
pub fn hint(pal: &Palette, text: impl Into<String>) -> egui::RichText {
    egui::RichText::new(text).color(pal.text_faint)
}

/// Names a widget for screen readers (a text field or number box whose visible label sits
/// beside it). Returns the response, so it can wrap `ui.add(...)`.
pub fn named(resp: Response, name: &str) -> Response {
    let name = name.to_string();
    resp.ctx.accesskit_node_builder(resp.id, |n| n.set_label(name));
    resp
}

/// A slider with its number box, both named for screen readers. (egui's own number box can
/// only be named through a text label after the slider, which would repeat the label beside it.)
pub fn named_slider<N: egui::emath::Numeric>(
    ui: &mut Ui,
    pal: &Palette,
    value: &mut N,
    range: std::ops::RangeInclusive<N>,
    name: &str,
    slider: impl FnOnce(egui::Slider) -> egui::Slider,
    number: impl FnOnce(egui::DragValue) -> egui::DragValue,
) -> Response {
    // In a tight row the slider gives way, so the number box stays inside the dialog.
    let usual = ui.spacing().slider_width;
    ui.spacing_mut().slider_width = usual.min(ui.available_width() - 128.0).max(60.0);
    let s = bare_slider(ui, slider(egui::Slider::new(value, range.clone()).show_value(false)));
    ui.spacing_mut().slider_width = usual;
    let s = named(s, name);
    let (lo, hi) = (range.start().to_f64(), range.end().to_f64());
    let span = hi - lo;
    let step = if span <= 5.0 { 0.05 } else if lo >= 50.0 { 10.0 } else { 1.0 };
    let steps = (span / step).round() as usize;
    paint_slider(ui, pal, &s, ((value.to_f64() - lo) / span) as f32, if steps <= 10 { steps } else { 0 });
    // The one short range is the animation speed, a multiplier.
    let off = if span <= 5.0 { format!("{:.2}×", value.to_f64()) } else { format!("{:.0}", value.to_f64()) };
    let v = number_field_as(ui, pal, value, range, step, 48.0, name, &off, number);
    s.union(v)
}

/// Gives painted text a name for screen readers: an invisible label over `rect`.
pub fn a11y_label(ui: &Ui, rect: Rect, id: Id, text: impl Into<String>) {
    let text = text.into();
    ui.interact(rect, id, Sense::hover())
        .widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, &text));
}

/// An icon's reaction to the pointer: smaller while pressed, a short overshoot just after a
/// click. Returns the factor for its size (1 at rest).
pub fn press_pop(ctx: &egui::Context, resp: &Response) -> f32 {
    let id = resp.id.with("pop");
    let now = ctx.input(|i| i.time);
    if resp.clicked() {
        ctx.data_mut(|d| d.insert_temp(id, now));
    }
    let press = anim::bool_anim(ctx, id.with("press"), resp.is_pointer_button_down_on(), 30.0);
    let at = ctx.data(|d| d.get_temp::<f64>(id)).unwrap_or(f64::NEG_INFINITY);
    let t = anim::progress(now, at, 0.32);
    let pop = if t < 1.0 {
        ctx.request_repaint();
        (t * std::f32::consts::PI).sin() * (1.0 - t)
    } else {
        0.0
    };
    if !anim::enabled() {
        return 1.0;
    }
    1.0 - 0.12 * press + 0.28 * pop
}

/// A result mark appearing: 0 when it just appeared, 1 once settled (and always 1 for a mark
/// that was already there when first drawn). `state` is what the mark shows now.
pub fn appear_t(ctx: &egui::Context, id: Id, state: Option<bool>, now: f64) -> f32 {
    let (prev, since) = ctx.data_mut(|d| {
        let e = d.get_temp_mut_or_insert_with(id, || (state, f64::NEG_INFINITY));
        let prev = e.0;
        if prev.is_none() && state.is_some() {
            e.1 = now;
        }
        e.0 = state;
        (prev, e.1)
    });
    let _ = prev;
    let t = anim::progress(now, since, 0.55);
    if t < 1.0 {
        ctx.request_repaint();
    }
    t
}

/// Where `query` occurs in `text`, ignoring case (byte range into `text`). None for an empty
/// query, no match, or text whose lowercase form doesn't line up byte for byte.
pub fn find_ignore_case(text: &str, query: &str) -> Option<(usize, usize)> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return None;
    }
    let lower = text.to_lowercase();
    if lower.len() != text.len() {
        return None;
    }
    let a = lower.find(&q)?;
    let b = a + q.len();
    (text.is_char_boundary(a) && text.is_char_boundary(b)).then_some((a, b))
}

/// `paint_text` with the part matching `query` highlighted (search results).
#[allow(clippy::too_many_arguments)]
pub fn paint_text_marked(
    painter: &Painter,
    pos: Pos2,
    align: Align2,
    text: &str,
    size: f32,
    color: Color32,
    max_w: f32,
    query: &str,
    mark: Color32,
) -> Rect {
    let Some((a, b)) = find_ignore_case(text, query) else {
        return paint_text(painter, pos, align, text, size, color, max_w);
    };
    let font = FontId::proportional(size);
    let plain = TextFormat::simple(font.clone(), color);
    let marked = TextFormat { font_id: font, color: mark, background: mark.gamma_multiply(0.2), ..Default::default() };
    let mut job = LayoutJob::default();
    job.append(&text[..a], 0.0, plain.clone());
    job.append(&text[a..b], 0.0, marked);
    job.append(&text[b..], 0.0, plain);
    job.wrap = TextWrapping { max_width: max_w.max(1.0), max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
    let galley = painter.layout_job(job);
    let pos = pos + vec2(0.0, if align.y() == egui::Align::Center { text_center_dy(painter.ctx(), size) } else { 0.0 });
    let rect = align.anchor_size(pos, galley.size());
    painter.galley(rect.min, galley, color);
    rect
}

// Buttons

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Primary,
    Secondary,
    Danger,
    Ghost,
}

static KEYBOARD_NAV: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Whether the user is navigating with the keyboard (Tab, arrows) rather than the mouse. Focus
/// outlines only show then, like :focus-visible on the web.
pub fn keyboard_nav() -> bool {
    KEYBOARD_NAV.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn set_keyboard_nav(on: bool) {
    KEYBOARD_NAV.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// Accent outline around a keyboard-focused control.
pub fn focus_ring(painter: &Painter, rect: Rect, radius: f32, pal: &Palette) {
    if keyboard_nav() {
        painter.rect_stroke(rect.expand(2.0), radius + 2.0, Stroke::new(2.0f32, pal.accent_text), StrokeKind::Outside);
    }
}

pub fn button(ui: &mut Ui, pal: &Palette, text: &str, kind: Kind, enabled: bool) -> Response {
    button_with(ui, pal, None, text, kind, enabled)
}

/// A button with a drawn icon before its text (instead of an emoji, which sits off the text's
/// line and differs from font to font).
pub fn icon_text_button(ui: &mut Ui, pal: &Palette, icon: Icon, text: &str, kind: Kind, enabled: bool) -> Response {
    button_with(ui, pal, Some(icon), text, kind, enabled)
}

fn button_with(ui: &mut Ui, pal: &Palette, icon: Option<Icon>, text: &str, kind: Kind, enabled: bool) -> Response {
    button_sized(ui, pal, icon, text, kind, enabled, 34.0, 14.0)
}

/// Height of the compact controls in the filter bar (pills, fields, small buttons).
pub const PILL_H: f32 = 30.0;

/// A button as tall as the filter bar's pills.
pub fn small_button(ui: &mut Ui, pal: &Palette, icon: Option<Icon>, text: &str, kind: Kind, enabled: bool) -> Response {
    button_sized(ui, pal, icon, text, kind, enabled, PILL_H, 13.0)
}

/// The width `small_button` takes for `text`.
pub fn small_button_width(ui: &Ui, icon: Option<Icon>, text: &str) -> f32 {
    text_width(ui, text, &semi(13.0)) + 26.0 + if icon.is_some() { 20.0 } else { 0.0 }
}

/// A square button with only an icon, styled like `icon_text_button` (`kind`), for a row of
/// such buttons that is short of room. `name` is what it does: shown on hover and given to
/// screen readers.
pub fn icon_square_button(ui: &mut Ui, pal: &Palette, icon: Icon, name: &str, kind: Kind, enabled: bool) -> Response {
    let resp = button_sized(ui, pal, Some(icon), "", kind, enabled, 34.0, 14.0);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, name));
    resp.on_hover_text(name)
}

/// The width `button` / `icon_text_button` will take for `text` (and an icon).
pub fn button_width(ui: &Ui, icon: Option<Icon>, text: &str) -> f32 {
    let w = text_width(ui, text, &semi(14.0));
    match icon {
        Some(i) if has_cell(i) => w + CELL_W + 28.0,
        Some(_) => w + 52.0,
        None => w + 30.0,
    }
}

/// The interface font's heavier weight (egui has no weights, so it is a family of its own).
pub fn semi(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(crate::i18n::SEMIBOLD_FONT.into()))
}

/// Width of a sign button's pictogram cell, its divider included.
const CELL_W: f32 = 36.0;

/// Main actions (add, pause, start, stop, delete) set their icon in a cell of its own, like the
/// pictogram on a station sign.
fn has_cell(icon: Icon) -> bool {
    matches!(icon, Icon::Plus | Icon::Play | Icon::Pause | Icon::QueuePlay | Icon::QueueStop | Icon::Trash)
}

fn text_width(ui: &Ui, text: &str, font: &FontId) -> f32 {
    ui.fonts(|f| f.layout_no_wrap(text.to_owned(), font.clone(), Color32::WHITE).size().x)
}

#[allow(clippy::too_many_arguments)]
fn button_sized(ui: &mut Ui, pal: &Palette, icon: Option<Icon>, text: &str, kind: Kind, enabled: bool, height: f32, font_size: f32) -> Response {
    button_morphing(ui, pal, icon, text, kind, enabled, height, font_size, None, None)
}

/// A button that is turning into another: `width` eases from the old one's to this one's, so
/// its neighbours slide instead of jumping, and the new face comes in (`appear`, 0..1).
pub fn morph_button(ui: &mut Ui, pal: &Palette, icon: Option<Icon>, text: &str, kind: Kind, width: f32, appear: f32) -> Response {
    button_morphing(ui, pal, icon, text, kind, true, 34.0, 14.0, Some((width, appear)), None)
}

/// An icon button that opens into its labelled form and back (`open`, 0..1), so that room
/// appearing or running short doesn't swap one button for another. Only for icons without a
/// cell. Closed, it is named on hover.
pub fn folding_button(ui: &mut Ui, pal: &Palette, icon: Icon, text: &str, kind: Kind, open: f32) -> Response {
    if open >= 1.0 {
        return icon_text_button(ui, pal, icon, text, kind, true);
    }
    if open <= 0.0 {
        return icon_square_button(ui, pal, icon, text, kind, true);
    }
    let width = mix(34.0, button_width(ui, Some(icon), text), open);
    button_morphing(ui, pal, Some(icon), text, kind, true, 34.0, 14.0, Some((width, 1.0)), Some(open))
}

#[allow(clippy::too_many_arguments)]
fn button_morphing(ui: &mut Ui, pal: &Palette, icon: Option<Icon>, text: &str, kind: Kind, enabled: bool, height: f32, font_size: f32, morph: Option<(f32, f32)>, opening: Option<f32>) -> Response {
    let font = semi(font_size);
    let width = text_width(ui, text, &font);
    let small = height < 34.0;
    let icon_w: f32 = if small { 20.0 } else { 22.0 };
    let pad = if small { 26.0 } else { 30.0 };
    // No text: a square button with just the icon (see `icon_square_button`).
    let square = text.is_empty() && icon.is_some();
    let cell = !small && !square && icon.is_some_and(has_cell);
    let size = if square {
        vec2(height, height)
    } else if cell {
        vec2(width + CELL_W + 28.0, height)
    } else {
        vec2(width + pad + if icon.is_some() { icon_w } else { 0.0 }, height)
    };
    let size = morph.map_or(size, |(w, _)| vec2(w, size.y));
    let (rect, resp) =
        ui.allocate_exact_size(size, if enabled { Sense::click() } else { Sense::hover() });
    // Screen readers (Narrator, NVDA) get the button's name.
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, text));
    let ctx = ui.ctx();
    let hover = anim::bool_anim(ctx, resp.id.with("h"), enabled && resp.hovered(), 16.0);
    let press = anim::bool_anim(ctx, resp.id.with("p"), enabled && resp.is_pointer_button_down_on(), 30.0);
    let en = anim::bool_anim(ctx, resp.id.with("e"), enabled, 9.0);
    let alpha = mix(0.4, 1.0, en) * morph.map_or(1.0, |(_, appear)| mix(0.3, 1.0, appear));
    let r = rect;

    // Fill, text, sign border, the pictogram cell's divider, the route stripe.
    let (base, txt, stroke, rule, stripe) = match kind {
        Kind::Primary => (pal.accent_fill, pal.on_accent, None, pal.on_accent.gamma_multiply(0.45), pal.on_accent),
        Kind::Danger => {
            let fill = super::theme::fill_under(pal.danger, Color32::WHITE);
            (fill, Color32::WHITE, None, Color32::from_white_alpha(115), Color32::WHITE)
        }
        Kind::Secondary => (Color32::TRANSPARENT, pal.text, Some(pal.border), pal.border, pal.accent_text),
        Kind::Ghost => (
            Color32::TRANSPARENT,
            lerp_color(pal.text_dim, pal.text, hover),
            None,
            Color32::TRANSPARENT,
            pal.accent_text,
        ),
    };
    // Pressed, the whole plate darkens; a clear one takes a shade instead.
    let fill = if base == Color32::TRANSPARENT {
        pal.row_hover.gamma_multiply(press)
    } else {
        lerp_color(base, Color32::BLACK, 0.18 * press)
    };
    let painter = ui.painter();
    painter.rect_filled(r, RADIUS, fade(fill, alpha));
    if let Some(s) = stroke {
        painter.rect_stroke(r, RADIUS, Stroke::new(2.0f32, fade(s, alpha)), StrokeKind::Inside);
    }
    // The route stripe runs along the bottom under the pointer.
    let run = anim::ease_out_cubic(hover.max(press));
    if run > 0.001 {
        let band = Rect::from_min_max(pos2(r.left(), r.bottom() - 3.0), pos2(r.left() + r.width() * run, r.bottom()));
        painter.with_clip_rect(band.intersect(painter.clip_rect())).rect_filled(r, RADIUS, fade(stripe, alpha));
    }
    if resp.has_focus() {
        focus_ring(painter, r, RADIUS, pal);
    }
    // While the width is still on its way, the face stays inside it.
    let painter = &painter.with_clip_rect(r.intersect(painter.clip_rect()));
    let col = fade(txt, alpha);
    let dy = text_center_dy(ui.ctx(), font_size);
    let text_c = if opening.is_some() {
        // Where it will sit once open; the growing button uncovers it.
        pos2(r.left() + 37.0 + width / 2.0, r.center().y + dy)
    } else if cell {
        pos2(r.left() + CELL_W + 14.0 + width / 2.0, r.center().y + dy)
    } else {
        r.center() + vec2(if icon.is_some() { icon_w / 2.0 } else { 0.0 }, dy)
    };
    if let Some(icon) = icon {
        let ic = if let Some(open) = opening {
            pos2(r.left() + mix(17.0, 25.0, open), r.center().y)
        } else if square {
            r.center()
        } else if cell {
            // Short of the edges: a full-height rule reads as two buttons (a menu beside one).
            painter.vline(r.left() + CELL_W - 1.0, r.y_range().shrink(8.0), Stroke::new(2.0f32, fade(rule, alpha)));
            pos2(r.left() + (CELL_W - 2.0) / 2.0, r.center().y)
        } else {
            pos2(text_c.x - width / 2.0 - icon_w / 2.0 - 1.0, r.center().y)
        };
        paint_icon_anim(painter, ic, font_size * press_pop(ui.ctx(), &resp), icon, col, hover, 0.0);
    }
    if !square {
        painter.text(text_c, Align2::CENTER_CENTER, text, font, opening.map_or(col, |open| fade(col, open * open)));
    }
    if enabled {
        resp.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        resp
    }
}

/// The left space a menu item leaves for its drawn icon, in spaces of the menu font.
pub fn menu_icon_pad(ui: &Ui) -> String {
    let font = egui::TextStyle::Button.resolve(ui.style());
    let sp = ui.fonts(|f| f.glyph_width(&font, ' ')).max(1.0);
    " ".repeat((24.0 / sp).ceil() as usize)
}

/// Draws a menu item's icon in the room `menu_icon_pad` left, centred on its text line.
pub fn menu_icon(ui: &Ui, resp: &Response, icon: Icon, col: Option<Color32>) {
    let pad = ui.spacing().button_padding.x;
    let v = ui.visuals();
    let col = col.unwrap_or(if !resp.enabled() {
        v.weak_text_color()
    } else if resp.hovered() || resp.has_focus() {
        v.widgets.hovered.fg_stroke.color
    } else {
        v.widgets.inactive.fg_stroke.color
    });
    let hover = anim::bool_anim(ui.ctx(), resp.id.with("icon_h"), resp.enabled() && (resp.hovered() || resp.has_focus()), 16.0);
    let size = 13.0 * press_pop(ui.ctx(), resp);
    paint_icon_anim(ui.painter(), pos2(resp.rect.left() + pad + 8.0, resp.rect.center().y), size, icon, col, hover, 0.0);
}

/// The length of a switch's line.
const TRACK_W: f32 = 52.0;

/// The room a switch takes: the longer of "On" and "Off" in the current language, and its line.
/// A row with text beside a switch leaves this much, plus a gap, so the two never meet.
pub fn toggle_width(ui: &Ui) -> f32 {
    let font = FontId::proportional(12.0);
    let word_w = [crate::i18n::tr("sw.off"), crate::i18n::tr("sw.on")].iter().map(|w| text_width(ui, w, &font)).fold(0.0, f32::max);
    word_w + 10.0 + TRACK_W
}

/// Animated on/off switch: a two-stop line with a round marker, and the state in words.
pub fn toggle(ui: &mut Ui, pal: &Palette, on: &mut bool) -> Response {
    let font = FontId::proportional(12.0);
    let words = [crate::i18n::tr("sw.off"), crate::i18n::tr("sw.on")];
    let word_w = words.iter().map(|w| text_width(ui, w, &font)).fold(0.0, f32::max);
    let (all, mut resp) = ui.allocate_exact_size(vec2(toggle_width(ui), 24.0), Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let rect = Rect::from_min_max(pos2(all.right() - TRACK_W, all.top()), all.max);
    let ctx = ui.ctx();
    let t = anim::bool_anim(ctx, resp.id.with("t"), *on, 14.0);
    let hover = anim::bool_anim(ctx, resp.id.with("h"), resp.hovered(), 16.0);
    let painter = ui.painter();
    let line = lerp_color(lerp_color(pal.track, pal.text_faint, 0.45), pal.accent_text, t);
    let y = rect.center().y;
    painter.rect_filled(Rect::from_min_max(pos2(rect.left() + 4.0, y - 1.5), pos2(rect.right() - 4.0, y + 1.5)), 0.0, line);
    for x in [rect.left() + 4.0, rect.right() - 4.0] {
        painter.circle_filled(pos2(x, y), 3.0, line);
    }
    let x = mix(rect.left() + 9.0, rect.right() - 9.0, anim::ease_in_out(t));
    let ring = lerp_color(pal.text_faint, pal.accent_text, t);
    let r = 7.5 + hover * 0.8;
    painter.circle(pos2(x, y), r, pal.surface, Stroke::new(2.0f32, ring));
    // On: a check inside, arriving with the knob.
    if t > 0.01 {
        paint_mark(painter, pos2(x, y), 9.0, true, pal.text.gamma_multiply(t));
    }
    painter.text(
        pos2(all.left() + word_w, y + text_center_dy(ui.ctx(), 12.0)),
        Align2::RIGHT_CENTER,
        words[usize::from(*on)],
        font,
        pal.text_dim,
    );
    if resp.has_focus() {
        focus_ring(painter, rect, RADIUS, pal);
    }
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

/// A dot: round, like every station on the trail.
pub fn dot(painter: &Painter, center: Pos2, r: f32, color: Color32) {
    painter.circle_filled(center, r, color);
}

/// The ring around a dot.
pub fn dot_stroke(painter: &Painter, center: Pos2, r: f32, stroke: Stroke) {
    painter.circle_stroke(center, r, stroke);
}

/// Segmented control with a sliding highlight. Returns true when the selection changed.
pub fn segmented(ui: &mut Ui, pal: &Palette, id: Id, options: &[&str], selected: &mut usize, width: f32) -> bool {
    // Up to four choices read as a line map; more, or labels too long for their station, as plates.
    let n = options.len().max(1);
    if (2..=4).contains(&n) && options.iter().all(|o| text_width(ui, o, &semi(13.0)) + 8.0 <= width / n as f32) {
        return line_map(ui, pal, id, options, selected, width);
    }
    let h = 34.0;
    let (rect, _) = ui.allocate_exact_size(vec2(width, h), Sense::hover());
    let font = FontId::proportional(14.0);
    let seg = width / n as f32;
    let pos = anim::smooth(ui.ctx(), id.with("pos"), *selected as f32, 14.0);
    let ind_l = rect.left() + seg * pos;
    let painter = ui.painter();
    painter.rect_filled(rect, RADIUS, pal.input);
    painter.rect_stroke(rect, RADIUS, Stroke::new(2.0f32, pal.border), StrokeKind::Inside);
    let ind = Rect::from_min_size(pos2(ind_l, rect.top()), vec2(seg, h)).shrink(3.0);
    painter.rect_filled(ind, 2.0, pal.accent_fill);
    let mut changed = false;
    for (i, opt) in options.iter().enumerate() {
        let r = Rect::from_min_size(pos2(rect.left() + seg * i as f32, rect.top()), vec2(seg, h));
        let resp = ui.interact(r, id.with(i), Sense::click());
        let is_sel = *selected == i;
        resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, is_sel, *opt));
        if resp.has_focus() {
            focus_ring(ui.painter(), r.shrink(2.0), 2.0, pal);
        }
        if resp.clicked() && *selected != i {
            *selected = i;
            changed = true;
        }
        let closeness = (1.0 - (pos - i as f32).abs()).clamp(0.0, 1.0);
        let hover = anim::bool_anim(ui.ctx(), id.with(("ih", i)), resp.hovered(), 16.0);
        let col = lerp_color(lerp_color(pal.text_dim, pal.text, hover), pal.on_accent, closeness);
        let p = ui.painter().with_clip_rect(r.shrink(2.0).intersect(ui.clip_rect()));
        let dy = text_center_dy(ui.ctx(), 14.0);
        p.text(r.center() + vec2(0.0, dy), Align2::CENTER_CENTER, opt, font.clone(), col);
    }
    changed
}

/// The choices as stations on one line; the chosen one is larger, like an interchange.
fn line_map(ui: &mut Ui, pal: &Palette, id: Id, options: &[&str], selected: &mut usize, width: f32) -> bool {
    let (rect, _) = ui.allocate_exact_size(vec2(width, 44.0), Sense::hover());
    let n = options.len();
    // Stations stay close enough to read as one line, however wide the page is: at most 140
    // apart (more for a longer label). A line shorter than its space starts at the left, with
    // the first label flush with the text above it.
    let widest = options.iter().map(|o| text_width(ui, o, &semi(13.0))).fold(0.0f32, f32::max);
    let full = width / n as f32;
    let step = full.min((widest + 16.0).max(140.0));
    let first = if step < full { (text_width(ui, options[0], &semi(13.0)) / 2.0).max(10.0) } else { step / 2.0 };
    let y = rect.top() + 12.0;
    let x = |i: f32| rect.left() + first + step * i;
    let pos = anim::smooth(ui.ctx(), id.with("pos"), *selected as f32, 14.0);
    let painter = ui.painter();
    let off = lerp_color(pal.track, pal.text_faint, 0.45);
    painter.rect_filled(Rect::from_min_max(pos2(x(0.0), y - 1.5), pos2(x((n - 1) as f32), y + 1.5)), 0.0, off);
    for i in 0..n {
        painter.circle(pos2(x(i as f32), y), 4.5, pal.surface, Stroke::new(2.5f32, pal.text_faint));
    }
    // The interchange slides along the line to the chosen station, its check fading out on
    // the way and in on arrival.
    painter.circle(pos2(x(pos), y), 10.0, pal.surface, Stroke::new(2.0f32, pal.accent_text));
    let shown = 1.0 - ((pos - pos.round()).abs() * 2.0).min(1.0);
    paint_mark(painter, pos2(x(pos), y), 11.0, true, pal.text.gamma_multiply(shown));
    let mut changed = false;
    for (i, opt) in options.iter().enumerate() {
        let r = Rect::from_center_size(pos2(x(i as f32), rect.center().y), vec2(step, rect.height())).intersect(rect);
        let resp = ui.interact(r, id.with(i), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let is_sel = *selected == i;
        resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, is_sel, *opt));
        if resp.has_focus() {
            focus_ring(ui.painter(), r.shrink(2.0), RADIUS, pal);
        }
        if resp.clicked() && !is_sel {
            *selected = i;
            changed = true;
        }
        let hover = anim::bool_anim(ui.ctx(), id.with(("ih", i)), resp.hovered(), 16.0);
        let col = if is_sel { pal.text } else { lerp_color(pal.text_dim, pal.text, hover) };
        let font = if is_sel { semi(13.0) } else { FontId::proportional(13.0) };
        let dy = text_center_dy(ui.ctx(), 13.0);
        ui.painter().text(pos2(x(i as f32), rect.top() + 34.0 + dy), Align2::CENTER_CENTER, opt, font, col);
    }
    changed
}

/// Pages as stops down one line (a dialog's side rail); the open one is larger, like an
/// interchange, and holds its page's icon. The stops close up when the height is short.
/// Returns true when the choice changed.
pub fn line_rail(ui: &mut Ui, pal: &Palette, id: Id, options: &[&str], icons: &[Icon], selected: &mut usize) -> bool {
    let n = options.len();
    let stop = (ui.available_height() / n.max(1) as f32).clamp(32.0, 40.0).floor();
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(width, stop * n as f32), Sense::hover());
    let x = rect.left() + 13.0;
    let y = |i: f32| rect.top() + stop * (i + 0.5);
    let pos = anim::smooth(ui.ctx(), id.with("pos"), *selected as f32, 14.0);
    let off = lerp_color(pal.track, pal.text_faint, 0.45);
    let painter = ui.painter();
    painter.rect_filled(Rect::from_min_max(pos2(x - 1.5, y(0.0)), pos2(x + 1.5, y(n.saturating_sub(1) as f32))), 0.0, off);
    for i in 0..n {
        painter.circle(pos2(x, y(i as f32)), 4.5, pal.surface, Stroke::new(2.5f32, pal.text_faint));
    }
    painter.circle(pos2(x, y(pos)), 10.0, pal.surface, Stroke::new(2.0f32, pal.accent_text));
    // On the way between stops the icon fades out, and the next one in on arrival.
    let near = pos.round();
    if let Some(&icon) = icons.get(near as usize) {
        let shown = 1.0 - ((pos - near).abs() * 2.0).min(1.0);
        paint_icon(painter, pos2(x, y(pos)), 11.0, icon, pal.text.gamma_multiply(shown));
    }
    let mut changed = false;
    for (i, opt) in options.iter().enumerate() {
        let r = Rect::from_min_size(pos2(rect.left(), rect.top() + stop * i as f32), vec2(width, stop));
        let resp = ui.interact(r, id.with(i), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let is_sel = *selected == i;
        resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, is_sel, *opt));
        if resp.has_focus() {
            focus_ring(ui.painter(), r.shrink(2.0), RADIUS, pal);
        }
        if resp.clicked() {
            changed = true;
            *selected = i;
        }
        let hover = anim::bool_anim(ui.ctx(), id.with(("ih", i)), resp.hovered(), 16.0);
        let col = if is_sel { pal.text } else { lerp_color(pal.text_dim, pal.text, hover) };
        let font = if is_sel { semi(14.0) } else { FontId::proportional(14.0) };
        paint_text_font(ui.painter(), pos2(rect.left() + 34.0, r.center().y), Align2::LEFT_CENTER, opt, font, col, width - 36.0);
    }
    changed
}

/// One of several choices, of which one is picked.
pub fn chip(ui: &mut Ui, pal: &Palette, id: Id, text: &str, selected: bool) -> Response {
    chip_as(ui, pal, id, text, selected, egui::WidgetType::RadioButton)
}

/// A chip that is on or off by itself (a weekday).
pub fn toggle_chip(ui: &mut Ui, pal: &Palette, id: Id, text: &str, selected: bool) -> Response {
    chip_as(ui, pal, id, text, selected, egui::WidgetType::Checkbox)
}

fn chip_as(ui: &mut Ui, pal: &Palette, id: Id, text: &str, selected: bool, kind: egui::WidgetType) -> Response {
    let font = if selected { semi(12.0) } else { FontId::proportional(12.0) };
    let w = ui.painter().layout_no_wrap(text.to_owned(), font.clone(), pal.text).size().x + 24.0;
    let (rect, _) = ui.allocate_exact_size(vec2(w.max(44.0), 28.0), Sense::hover());
    let resp = ui.interact(rect, id, Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(kind, true, selected, text));
    let ctx = ui.ctx();
    let s = anim::bool_anim(ctx, id.with("s"), selected, 14.0);
    let h = anim::bool_anim(ctx, id.with("h"), resp.hovered(), 16.0);
    let painter = ui.painter();
    let fill = lerp_color(lerp_color(pal.surface2, pal.row_hover, h), pal.accent_fill, s);
    painter.rect_filled(rect, RADIUS, fill);
    if resp.has_focus() {
        focus_ring(&painter, rect, RADIUS, pal);
    }
    painter.rect_stroke(
        rect,
        RADIUS,
        Stroke::new(2.0f32, lerp_color(pal.border, pal.accent, s.max(h * 0.5))),
        StrokeKind::Inside,
    );
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        text,
        font,
        lerp_color(pal.text_dim, pal.on_accent, s),
    );
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

/// Content that folds open while `show` and shut after: its height and opacity animate
/// together, so what's below slides instead of jumping. For vertical layouts. The height is
/// measured each frame it's drawn (last frame's measure clips the fold).
pub fn reveal<R>(ui: &mut Ui, id: Id, show: bool, add: impl FnOnce(&mut Ui) -> R) -> Option<R> {
    let t = anim::ease_in_out(anim::bool_anim(ui.ctx(), id.with("t"), show, 12.0));
    let h_id = id.with("h");
    let top = ui.cursor().min;
    let w = ui.available_width();
    if t <= 0.001 {
        // Shut, it still takes the spot the gap before it leads to, as it does while it moves.
        // Otherwise the last frame of a fold would shrink what holds it by that gap.
        let gap = std::mem::replace(&mut ui.spacing_mut().item_spacing.y, 0.0);
        ui.allocate_rect(Rect::from_min_size(top, vec2(w, 0.0)), Sense::hover());
        ui.spacing_mut().item_spacing.y = gap;
        return None;
    }
    let last_h = ui.ctx().data(|d| d.get_temp::<f32>(h_id)).unwrap_or(0.0);
    // Whole pixels while it moves: on fractions, text and boxes below round different ways.
    let ppp = ui.ctx().pixels_per_point();
    let whole = move |v: f32| (v * ppp).round() / ppp;
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt(id)
            .max_rect(Rect::from_min_size(top, vec2(w, 100_000.0)))
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    if t < 1.0 {
        let clip = ui.clip_rect();
        child.set_clip_rect(Rect::from_min_max(pos2(clip.left(), clip.top()), pos2(clip.right(), (top.y + whole(last_h * t)).min(clip.bottom()))));
        child.multiply_opacity(t);
    }
    let r = add(&mut child);
    let h = child.min_rect().height();
    ui.ctx().data_mut(|d| d.insert_temp(h_id, h));
    // The gap after it grows in with it, so nothing below jumps by the item spacing. It stays
    // part of the allocated height once open: if it were dropped at the end, whatever holds a
    // fold as its last item (a dialog that centres itself) would shrink by the gap in one frame.
    let gap = std::mem::replace(&mut ui.spacing_mut().item_spacing.y, 0.0);
    let full = h + gap;
    ui.allocate_rect(Rect::from_min_size(top, vec2(w, if t < 1.0 { whole(full * t) } else { full })), Sense::hover());
    ui.spacing_mut().item_spacing.y = gap;
    Some(r)
}

/// One star of a warp field: direction (radians), distance out (0..1 of the field), size,
/// depth (0 far .. 1 near).
pub type Star = (f32, f32, f32, f32);

/// A warp starfield in `field`: stars leave from anywhere along a line `source` tall through
/// `vp` (the logo) and fan out rightward across the field, faster as
/// `warp` (0..1) rises. Each star has a depth: far ones are small, dim, cooler and slow with
/// short streaks; near ones are bigger, brighter and faster and have a soft glow. Near stars
/// are drawn over far ones, so the streaks pass in front of each other.
/// Keeps `target` stars going, all in `tint`. Used behind the top bar's logo while downloading,
/// and by the About logo's easter egg; both fade the painter out and then clear `stars` to end it.
#[allow(clippy::too_many_arguments)]
pub fn warp_stars(ctx: &Context, p: &Painter, field: Rect, vp: Pos2, tint: Color32, stars: &mut Vec<Star>, seed: &mut u64, target: usize, warp: f32, source: f32) {
    // With Reduce motion there is no field at all: a frozen star is just a speck.
    if !anim::enabled() {
        stars.clear();
        return;
    }
    if target == 0 && stars.is_empty() {
        return;
    }
    let dt = ctx.input(|i| i.stable_dt).clamp(0.0, 0.05);
    let mut rnd = || {
        // xorshift64*
        *seed ^= *seed >> 12;
        *seed ^= *seed << 25;
        *seed ^= *seed >> 27;
        (seed.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 40) as f32 / (1u64 << 24) as f32
    };
    let mut new_star = |near: bool| {
        let a = (rnd() - 0.5) * 1.3;
        let d = if near { 0.02 + rnd() * 0.08 } else { 0.05 + rnd() * 0.7 };
        let size = 0.8 + rnd() * 0.4;
        // More far stars than near ones, as in a real field.
        let z = rnd().powf(1.3);
        (a, d, size, z)
    };
    if stars.len() < target {
        // The first ones spread along the way, so the field doesn't start empty.
        let fill = stars.is_empty();
        while stars.len() < target {
            let s = new_star(!fill);
            stars.push(s);
        }
    }
    let reach = (field.right() - vp.x).max(40.0);
    let clip = p.with_clip_rect(field.intersect(p.clip_rect()));
    // Far stars fade toward a cool grey, like distance haze.
    let haze = Color32::from_rgb(150, 160, 190);
    let mut keep = Vec::with_capacity(stars.len());
    let mut draws: Vec<(f32, Shape)> = Vec::with_capacity(stars.len() * 2);
    for &(a, d0, size, z) in stars.iter() {
        // Faster further out, like perspective, and faster the nearer the star; at least a
        // slow drift.
        let d = d0 + (0.12 + 1.6 * warp) * dt * (0.25 + d0) * size * (0.35 + 1.3 * z);
        // A star's angle (-0.65..0.65) picks its place on the source line, end to end, and
        // how steeply it fans out from there (up to 15 degrees: any more and most leave the
        // short band before they've crossed much of it).
        let dir = vec2((a * 0.4).cos(), (a * 0.4).sin());
        let head = vp + vec2(0.0, a / 1.3 * source) + dir * (d * reach);
        if d > 1.0 || !field.expand(4.0).contains(head) {
            // Off the edge: back near the source while it's still wanted, otherwise gone.
            if keep.len() < target {
                keep.push(new_star(true));
            }
            continue;
        }
        // Streaks from the start, longer the further out.
        let len = (2.0 + 26.0 * warp) * (d + 0.15) * size * (0.35 + 1.15 * z);
        let tail = head - dir * len;
        let col = lerp_color(tint, haze, 0.45 * (1.0 - z));
        // Fully lit as soon as it clears the logo, fuller the nearer; never solid behind text.
        let alpha = ((d * 12.0).min(1.0) * (0.34 + 0.71 * z)).min(0.85);
        // Thicker the nearer it is, and growing as it comes closer.
        let width = (0.6 + 1.7 * z) * size * (0.7 + 0.6 * d);
        let glow = ((z - 0.6) / 0.4).clamp(0.0, 1.0);
        if glow > 0.0 {
            let soft = fade(col, alpha * 0.3 * glow);
            let shape = if len < 1.0 {
                Shape::circle_filled(head, width * 1.8, soft)
            } else {
                Shape::line_segment([tail, head], Stroke::new(width * 3.0, soft))
            };
            draws.push((z, shape));
        }
        let shape = if len < 1.0 {
            Shape::circle_filled(head, 0.8 * width, fade(col, alpha))
        } else {
            Shape::line_segment([tail, head], Stroke::new(width, fade(col, alpha)))
        };
        draws.push((z, shape));
        keep.push((a, d, size, z));
    }
    // Far first, so near streaks pass over them. (A stable sort keeps each glow under its star.)
    draws.sort_by(|a, b| a.0.total_cmp(&b.0));
    clip.extend(draws.into_iter().map(|(_, s)| s));
    *stars = keep;
    if !stars.is_empty() {
        // Every refresh of the display, not the 60 a second of progress figures: on a 144 Hz
        // screen those stay up for two refreshes and three by turns, and the streaks stutter.
        // Out of focus this is 30 a second, as before, and on battery it stays at 60.
        if crate::win32::on_battery() {
            anim::request_live_frame(ctx);
        } else {
            anim::request_frame(ctx);
        }
    }
}

/// 0→1 over `secs` each time `key` changes (1 the first time it's seen): fades content in when
/// what it shows is swapped (another tab, another download, another filter).
pub fn switch_fade(ctx: &Context, id: Id, key: u64, secs: f32) -> f32 {
    let now = ctx.input(|i| i.time);
    let since = ctx.data_mut(|d| {
        let slot = d.get_temp_mut_or_insert_with(id, || (key, f64::NEG_INFINITY));
        if slot.0 != key {
            *slot = (key, now);
        }
        slot.1
    });
    if !anim::enabled() {
        return 1.0;
    }
    let t = anim::progress(now, since, secs);
    if t < 1.0 {
        anim::request_frame(ctx);
    }
    anim::ease_out_cubic(t)
}

/// Width of one keycap drawn by `paint_keycap`.
pub fn keycap_width(ui: &Ui, key: &str) -> f32 {
    let w = text_width(ui, key, &FontId::proportional(12.0)) + 14.0;
    // The space bar is drawn wider, like on a keyboard.
    if key == "Space" { w.max(64.0) } else { w.max(24.0) }
}

/// Height of a keycap, including its lip.
pub const KEYCAP_H: f32 = 26.0;

/// A keyboard key: a rounded cap with a darker lip under it and its label in the middle.
/// `left_top` is the cap's top-left corner; returns the cap's rect (without the lip).
pub fn paint_keycap(ui: &Ui, p: &Painter, left_top: Pos2, key: &str, pal: &Palette) -> Rect {
    let rect = Rect::from_min_size(left_top, vec2(keycap_width(ui, key), KEYCAP_H - 2.0));
    p.rect_filled(rect.translate(vec2(0.0, 2.0)), RADIUS, lerp_color(pal.border, pal.bg, 0.25));
    p.rect_filled(rect, RADIUS, pal.surface2);
    p.rect_stroke(rect, RADIUS, Stroke::new(1.0f32, pal.border), StrokeKind::Inside);
    p.text(rect.center() + vec2(0.0, text_center_dy(ui.ctx(), 12.0)), Align2::CENTER_CENTER, key, FontId::proportional(12.0), pal.text);
    rect
}

/// `v`, or while it's `None` the last value it had: what a folding-shut `reveal` keeps showing.
pub fn last_some<T: Clone + Send + Sync + 'static>(ctx: &Context, id: Id, v: Option<T>) -> Option<T> {
    match v {
        Some(v) => {
            ctx.data_mut(|d| d.insert_temp(id, v.clone()));
            Some(v)
        }
        None => ctx.data(|d| d.get_temp::<T>(id)),
    }
}

const PILL_R: f32 = RADIUS;

/// The width `pill_select` takes: sized for its longest option, so it doesn't jump as the
/// choice changes.
pub fn pill_select_width(ui: &Ui, label: &str, options: &[&str]) -> f32 {
    let value_w = options.iter().map(|o| text_width(ui, o, &FontId::proportional(13.0))).fold(0.0, f32::max);
    12.0 + text_width(ui, label, &FontId::proportional(12.5)) + 7.0 + value_w + 30.0
}

/// A compact dropdown for the filter bar: "Label  Value" on a plate, tinted while set to
/// anything but its first option ("Any"). True when the choice changed.
pub fn pill_select(ui: &mut Ui, pal: &Palette, id: Id, label: &str, options: &[&str], selected: &mut u8) -> bool {
    let w = pill_select_width(ui, label, options);
    let cur = (*selected as usize).min(options.len().saturating_sub(1));
    let set = *selected != 0;
    match dropdown(ui, pal, id, label, label, options, cur, vec2(w, PILL_H), set) {
        Some(i) => {
            *selected = i as u8;
            true
        }
        None => false,
    }
}

/// The width a `dropdown` needs for its longest option, so it doesn't jump as the choice changes.
pub fn dropdown_width(ui: &Ui, options: &[&str]) -> f32 {
    let widest = options.iter().map(|o| text_width(ui, o, &semi(13.0))).fold(0.0, f32::max);
    widest + 12.0 + DROP_CELL + 14.0
}

/// The divided cell at the right of a dropdown, with its chevron.
const DROP_CELL: f32 = 30.0;
/// The height of one choice in an open dropdown.
const DROP_ROW: f32 = 34.0;

/// A dropdown: a sign plate with the chevron in its own cell, and when open the choices as
/// stops on a short line. `name` is what a screen reader calls it, `prefix` is written before
/// the value ("" for none). Returns the newly picked choice.
#[allow(clippy::too_many_arguments)]
pub fn dropdown(ui: &mut Ui, pal: &Palette, id: Id, name: &str, prefix: &str, options: &[&str], selected: usize, size: Vec2, tinted: bool) -> Option<usize> {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let cur = options.get(selected).copied().unwrap_or("");
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::ComboBox, true, format!("{name}: {cur}")));
    let popup = id.with("popup");
    if resp.clicked() {
        ui.memory_mut(|m| m.toggle_popup(popup));
    }
    let open = ui.memory(|m| m.is_popup_open(popup));
    let ctx = ui.ctx().clone();
    let lit = anim::bool_anim(&ctx, id.with("h"), resp.hovered() || open, 16.0);
    let set = anim::bool_anim(&ctx, id.with("s"), tinted, 12.0);
    let o = anim::ease_in_out(anim::bool_anim(&ctx, id.with("o"), open, 16.0));
    let p = ui.painter();
    p.rect_filled(rect, RADIUS, lerp_color(pal.surface2, pal.accent_soft, set));
    let cell = rect.right() - DROP_CELL;
    if lit > 0.01 {
        // The route stripe along the foot, as on the buttons.
        let foot = Rect::from_min_max(pos2(rect.left(), rect.bottom() - 2.0 - 3.0 * lit), pos2(cell, rect.bottom() - 2.0));
        p.rect_filled(foot, 0.0, fade(pal.accent, lit));
    }
    let edge = lerp_color(pal.border, pal.accent_text, lit.max(set * 0.7));
    p.rect_stroke(rect, RADIUS, Stroke::new(2.0f32, edge), StrokeKind::Inside);
    p.vline(cell, rect.y_range(), Stroke::new(2.0f32, edge));
    let mut x = rect.left() + 12.0;
    let y = rect.center().y;
    let clip = p.with_clip_rect(Rect::from_min_max(rect.min, pos2(cell - 4.0, rect.bottom())).intersect(p.clip_rect()));
    if !prefix.is_empty() {
        let font = FontId::proportional(12.5);
        clip.text(pos2(x, y + text_center_dy(&ctx, 12.5)), Align2::LEFT_CENTER, prefix, font.clone(), pal.text_dim);
        x += text_width(ui, prefix, &font) + 7.0;
    }
    clip.text(pos2(x, y + text_center_dy(&ctx, 13.0)), Align2::LEFT_CENTER, cur, semi(13.0), pal.text);
    // Chevron: points down, turns to point up while open.
    let c = pos2(cell + DROP_CELL / 2.0, y);
    let k = 1.0 - 2.0 * o;
    p.add(Shape::line(
        vec![pos2(c.x - 4.5, c.y - 2.2 * k), pos2(c.x, c.y + 2.2 * k), pos2(c.x + 4.5, c.y - 2.2 * k)],
        Stroke::new(2.0f32, pal.text),
    ));
    if resp.has_focus() {
        focus_ring(p, rect, RADIUS, pal);
    }
    let mut picked = None;
    let widest = options.iter().map(|o| text_width(ui, o, &semi(13.0))).fold(0.0, f32::max);
    let menu_w = (widest + 46.0).max(size.x - 12.0);
    #[allow(deprecated)]
    egui::popup_below_widget(ui, popup, &resp, egui::PopupCloseBehavior::CloseOnClick, |ui| {
        ui.set_min_width(menu_w);
        ui.spacing_mut().item_spacing.y = 0.0;
        for (i, label) in options.iter().enumerate() {
            let chosen = i == selected;
            let (row, r) = ui.allocate_exact_size(vec2(menu_w, DROP_ROW), Sense::click());
            r.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, chosen, *label));
            let p = ui.painter();
            let h = anim::bool_anim(ui.ctx(), popup.with(("row_h", i)), r.hovered() || r.has_focus(), 18.0);
            if h > 0.001 {
                p.rect_filled(row, RADIUS, fade(pal.row_hover, h));
            }
            let at = pos2(row.left() + 13.0, row.center().y);
            // The line runs from the first stop to the last.
            let top = if i == 0 { at.y } else { row.top() };
            let bottom = if i + 1 == options.len() { at.y } else { row.bottom() };
            p.rect_filled(Rect::from_min_max(pos2(at.x - 1.5, top), pos2(at.x + 1.5, bottom)), 0.0, pal.border);
            if chosen {
                p.circle(at, 8.0, pal.surface, Stroke::new(2.0f32, pal.accent_text));
                paint_tick(p, at, 9.0, pal.accent_text);
            } else {
                p.circle(at, 4.5, pal.surface, Stroke::new(2.5f32, pal.text_faint));
            }
            let font = if chosen { semi(13.0) } else { FontId::proportional(13.0) };
            p.text(pos2(row.left() + 32.0, at.y + text_center_dy(ui.ctx(), 13.0)), Align2::LEFT_CENTER, *label, font, pal.text);
            if r.on_hover_cursor(CursorIcon::PointingHand).clicked() && !chosen {
                picked = Some(i);
            }
        }
    });
    resp.on_hover_cursor(CursorIcon::PointingHand);
    picked
}

/// The box of a checkbox: a square sign, solid with a tick when on, a bar when only some are.
fn paint_checkbox(p: &Painter, rect: Rect, pal: &Palette, on: f32, mixed: bool, hover: f32) {
    let filled = if mixed { 1.0 } else { on };
    p.rect_filled(rect, RADIUS, lerp_color(pal.input, pal.accent_fill, filled));
    let edge = lerp_color(lerp_color(pal.border, pal.text_faint, 0.5), pal.accent_text, hover);
    p.rect_stroke(rect, RADIUS, Stroke::new(2.0f32, lerp_color(edge, pal.accent_fill, filled)), StrokeKind::Inside);
    let c = rect.center();
    if mixed {
        p.rect_filled(Rect::from_center_size(c, vec2(10.0, 3.0)), 0.0, pal.on_accent);
    } else if on > 0.01 {
        let k = 0.6 + 0.4 * on;
        let pts = vec![c + k * vec2(-5.0, 0.2), c + k * vec2(-1.6, 3.6), c + k * vec2(5.2, -3.4)];
        p.add(Shape::line(pts, Stroke::new(2.4f32, fade(pal.on_accent, on))));
    }
}

/// A checkbox and its words (`text` "" for the box alone). `name` is what a screen reader
/// calls it. `mixed` shows the bar for "some of them".
pub fn checkbox(ui: &mut Ui, pal: &Palette, on: &mut bool, mixed: bool, name: &str, text: &str) -> Response {
    const BOX: f32 = 18.0;
    const GAP: f32 = 8.0;
    let galley = (!text.is_empty()).then(|| {
        let wrap = (ui.available_width() - BOX - GAP).max(40.0);
        ui.painter().layout(text.to_owned(), egui::TextStyle::Body.resolve(ui.style()), pal.text, wrap)
    });
    let w = BOX + galley.as_ref().map_or(0.0, |g| GAP + g.size().x);
    let h = galley.as_ref().map_or(BOX, |g| g.size().y.max(BOX)).max(ui.spacing().interact_size.y);
    let (rect, mut resp) = ui.allocate_exact_size(vec2(w, h), Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let enabled = ui.is_enabled();
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, enabled, *on, name));
    let ctx = ui.ctx();
    let t = anim::bool_anim(ctx, resp.id.with("on"), *on, 16.0);
    let hover = anim::bool_anim(ctx, resp.id.with("h"), resp.hovered(), 18.0);
    let line = galley.as_ref().and_then(|g| g.rows.first().map(|r| r.rect.height())).unwrap_or(0.0);
    let text_top = rect.center().y - galley.as_ref().map_or(0.0, |g| g.size().y) / 2.0;
    let mid = if galley.is_some() { text_top + line / 2.0 } else { rect.center().y };
    let sq = Rect::from_center_size(pos2(rect.left() + BOX / 2.0, mid.round()), vec2(BOX, BOX));
    let p = ui.painter();
    paint_checkbox(p, sq, pal, t, mixed, hover);
    if let Some(g) = galley {
        p.galley(pos2(sq.right() + GAP, text_top), g, pal.text);
    }
    if resp.has_focus() {
        focus_ring(p, sq, RADIUS, pal);
    }
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

/// A number field on a plate with a minus cell and a plus cell. The value can still be
/// dragged or typed. `value_w` is the width of the value's cell.
#[allow(clippy::too_many_arguments)]
pub fn number_field<N: egui::emath::Numeric>(
    ui: &mut Ui,
    pal: &Palette,
    value: &mut N,
    range: std::ops::RangeInclusive<N>,
    step: f64,
    value_w: f32,
    name: &str,
    cfg: impl FnOnce(egui::DragValue) -> egui::DragValue,
) -> Response {
    let v = value.to_f64();
    let off = if v.fract() == 0.0 { format!("{v:.0}") } else { format!("{v:.2}") };
    number_field_as(ui, pal, value, range, step, value_w, name, &off, cfg)
}

/// `number_field`, saying what a greyed one reads. egui's number box takes keyboard focus even
/// when greyed and then drops it, which sends Tab back to the start, so a greyed field shows
/// `off` as plain text instead.
#[allow(clippy::too_many_arguments)]
pub fn number_field_as<N: egui::emath::Numeric>(
    ui: &mut Ui,
    pal: &Palette,
    value: &mut N,
    range: std::ops::RangeInclusive<N>,
    step: f64,
    value_w: f32,
    name: &str,
    off: &str,
    cfg: impl FnOnce(egui::DragValue) -> egui::DragValue,
) -> Response {
    const H: f32 = 30.0;
    let cell = if value_w < 40.0 { 22.0 } else { 28.0 };
    let (rect, place) = ui.allocate_exact_size(vec2(value_w + 2.0 * cell, H), Sense::hover());
    let id = place.id.with("number");
    let enabled = ui.is_enabled();
    let dim = if enabled { 1.0 } else { 0.4 };
    let inner = Rect::from_min_max(pos2(rect.left() + cell, rect.top()), pos2(rect.right() - cell, rect.bottom()));
    ui.painter().rect_filled(rect, RADIUS, fade(pal.surface2, dim));
    ui.painter().rect_filled(inner, 0.0, fade(pal.input, dim));
    let (lo, hi) = (range.start().to_f64(), range.end().to_f64());
    let mut stepped = false;
    for (k, x) in [(-1.0, rect.left()), (1.0, inner.right())] {
        let r = Rect::from_min_size(pos2(x, rect.top()), vec2(cell, H));
        let resp = ui.interact(r, id.with(k > 0.0), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, format!("{name} {}", if k > 0.0 { "+" } else { "\u{2212}" })));
        let p = ui.painter();
        let h = anim::bool_anim(ui.ctx(), id.with(("step_h", k > 0.0)), enabled && resp.hovered(), 16.0);
        if h > 0.001 {
            p.rect_filled(r.shrink(2.0), 2.0, fade(pal.row_hover, h));
        }
        let c = r.center();
        let col = fade(pal.text, dim);
        p.rect_filled(Rect::from_center_size(c, vec2(10.0, 2.0)), 0.0, col);
        if k > 0.0 {
            p.rect_filled(Rect::from_center_size(c, vec2(2.0, 10.0)), 0.0, col);
        }
        if resp.has_focus() {
            focus_ring(p, r.shrink(3.0), 2.0, pal);
        }
        if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
            // To the next whole step: 1000 goes to 1024, not 1512.
            let v = value.to_f64() / step;
            let next = if k > 0.0 { (v + 1e-6).floor() + 1.0 } else { (v - 1e-6).ceil() - 1.0 };
            *value = N::from_f64((next * step).clamp(lo, hi));
            stepped = true;
        }
    }
    // A child that leaves the parent's cursor alone: a scope would pull it back to the value's
    // cell, and the next widget would sit on the plus cell.
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner.shrink(2.0)));
    child.spacing_mut().interact_size = vec2(value_w - 4.0, H - 4.0);
    child.spacing_mut().button_padding = vec2(2.0, 0.0);
    let v = child.visuals_mut();
    v.selection.stroke = Stroke::NONE;
    for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active] {
        w.weak_bg_fill = Color32::TRANSPARENT;
        w.bg_fill = Color32::TRANSPARENT;
        w.bg_stroke = Stroke::NONE;
        w.expansion = 0.0;
    }
    let mut field = if enabled {
        child.put(inner.shrink(2.0), cfg(egui::DragValue::new(value).range(range)))
    } else {
        child.put(inner.shrink(2.0), egui::Label::new(off).selectable(false))
    };
    let focused = enabled && field.has_focus();
    let p = ui.painter();
    if focused {
        p.rect_filled(Rect::from_min_max(pos2(inner.left(), inner.bottom() - 5.0), pos2(inner.right(), inner.bottom() - 2.0)), 0.0, pal.accent);
    }
    let lit = focused || (enabled && ui.rect_contains_pointer(rect));
    let edge = fade(lerp_color(pal.border, pal.accent_text, anim::bool_anim(ui.ctx(), id.with("edge"), lit, 16.0)), dim);
    p.rect_stroke(rect, RADIUS, Stroke::new(2.0f32, edge), StrokeKind::Inside);
    p.vline(inner.left(), rect.y_range(), Stroke::new(2.0f32, edge));
    p.vline(inner.right(), rect.y_range(), Stroke::new(2.0f32, edge));
    if stepped {
        field.mark_changed();
    }
    named(field, name)
}

/// A one-line text field in the same pill as `pill_select`: an optional icon, a faint hint, and
/// a small × that empties it. `active` tints it like a set filter.
#[allow(clippy::too_many_arguments)]
pub fn pill_field(ui: &mut Ui, pal: &Palette, id: Id, icon: Option<Icon>, text: &mut String, hint: &str, width: f32, active: bool) -> Response {
    let (rect, bg) = ui.allocate_exact_size(vec2(width, PILL_H), Sense::click());
    let ctx = ui.ctx().clone();
    if bg.clicked() {
        ctx.memory_mut(|m| m.request_focus(id));
    }
    let focused = ctx.memory(|m| m.has_focus(id));
    let f = anim::bool_anim(&ctx, id.with("f"), focused, 14.0);
    let h = anim::bool_anim(&ctx, id.with("h"), ui.rect_contains_pointer(rect), 16.0);
    let set = anim::bool_anim(&ctx, id.with("s"), active, 12.0);
    let p = ui.painter();
    p.rect_filled(rect, PILL_R, lerp_color(lerp_color(pal.input, pal.row_hover, h * (1.0 - f)), pal.accent_soft, set * (1.0 - f)));
    let edge = lerp_color(lerp_color(pal.border, pal.accent, h * 0.45), pal.accent, f.max(set * 0.7));
    p.rect_stroke(rect, PILL_R, Stroke::new(1.0 + f * 0.5, edge), StrokeKind::Inside);
    let mut left = rect.left() + 12.0;
    if let Some(icon) = icon {
        paint_icon_anim(p, pos2(rect.left() + 15.0, rect.center().y), 12.0, icon, lerp_color(pal.text_faint, pal.accent, f.max(set)), f, 0.0);
        left = rect.left() + 28.0;
    }
    let x = anim::bool_anim(&ctx, id.with("x"), !text.is_empty(), 16.0);
    let font = FontId::proportional(13.0);
    let row_h = ui.fonts(|fo| fo.row_height(&font));
    let right = rect.right() - 10.0 - 18.0 * x;
    let edit_rect = Rect::from_min_max(pos2(left, rect.center().y - row_h / 2.0), pos2(right.max(left + 10.0), rect.center().y + row_h / 2.0));
    let resp = named(
        ui.put(
            edit_rect,
            egui::TextEdit::singleline(text)
                .id(id)
                .frame(false)
                .font(font)
                .margin(egui::Margin::ZERO)
                .hint_text(self::hint(pal, hint))
                .desired_width(edit_rect.width()),
        ),
        hint,
    );
    // `put` leaves the layout cursor after the text area; the next widget goes after the pill.
    ui.advance_cursor_after_rect(rect);
    if x > 0.01 {
        let c = pos2(rect.right() - 15.0, rect.center().y);
        let r = Rect::from_center_size(c, vec2(20.0, 20.0));
        let xr = ui.interact(r, id.with("clear"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let xh = anim::bool_anim(&ctx, id.with("xh"), xr.hovered(), 18.0);
        let p = ui.painter();
        p.rect_filled(Rect::from_center_size(c, vec2(16.0, 16.0)), RADIUS, fade(pal.row_hover, xh));
        let col = fade(lerp_color(pal.text_faint, pal.text, xh), x);
        let d = 3.0 * x;
        p.line_segment([c - vec2(d, d), c + vec2(d, d)], Stroke::new(1.3f32, col));
        p.line_segment([c + vec2(-d, d), c + vec2(d, -d)], Stroke::new(1.3f32, col));
        if xr.clicked() {
            text.clear();
        }
    }
    resp
}

// Painters

/// A tick, `size` wide, drawn so it never depends on a font having the character.
pub fn paint_tick(painter: &Painter, c: Pos2, size: f32, color: Color32) {
    let pts = vec![c + size * vec2(-0.45, 0.02), c + size * vec2(-0.12, 0.34), c + size * vec2(0.48, -0.3)];
    painter.add(Shape::line(pts, Stroke::new((size * 0.18).max(1.0), color)));
}

/// What a progress line shows besides how far it is.
#[derive(Clone, Copy)]
pub struct Look {
    /// Pixels per second the chevrons run along the filled part; 0 for none.
    pub pace: f32,
    /// The colour behind the bar, which the chevrons are drawn in.
    pub hole: Color32,
    /// 0..1: how far the line has come apart ahead of a failed download's stop.
    pub broken: f32,
}

/// How fast the chevrons run for a download at `speed` bytes a second. By the logarithm, so
/// 200 KB/s and 2 MB/s look as different as 2 MB/s and 20 MB/s.
pub fn flow_pace(speed: f64) -> f32 {
    if speed <= 0.0 {
        return 0.0;
    }
    12.0 + 60.0 * ((speed / 50_000.0).max(1.0).log10() as f32 / 2.6).min(1.0)
}

/// Seconds a cross-fade takes.
const CHANGE_SECS: f32 = 0.25;

/// What `change_fade` keeps: the key and value last drawn, the value on its way out, and how
/// far the change has got.
#[derive(Clone)]
struct Change<T> {
    key: u64,
    value: T,
    old: Option<T>,
    t: f32,
}

impl<T: Clone> Change<T> {
    /// Takes this frame's key and value, `step` of a change further on.
    fn advance(&mut self, key: u64, value: T, step: f32) {
        if key != self.key {
            self.old = Some(std::mem::replace(&mut self.value, value));
            self.key = key;
            self.t = 0.0;
        } else {
            self.value = value;
        }
        self.t = (self.t + step).min(1.0);
        if self.t >= 1.0 {
            self.old = None;
        }
    }
}

/// For what would otherwise swap in one frame. Call it each frame with what is drawn and a
/// `key` that differs when it is something else (not merely newer). Returns the thing on its
/// way out, while there is one, and how far the change has got (0..1).
pub fn change_fade<T: Clone + Send + Sync + 'static>(ctx: &Context, id: Id, key: u64, value: T) -> (Option<T>, f32) {
    let sp = anim::speed();
    let dt = ctx.input(|i| i.stable_dt).clamp(0.0, 1.0 / 20.0);
    let step = if sp <= 0.01 { 1.0 } else { dt * sp / CHANGE_SECS };
    let (old, t) = ctx.data_mut(|d| {
        let c = d.get_temp_mut_or_insert_with(id, || Change { key, value: value.clone(), old: None, t: 1.0 });
        c.advance(key, value, step);
        (c.old.clone(), c.t)
    });
    if t < 1.0 {
        anim::request_frame(ctx);
    }
    (old, t)
}

/// Words that change place don't overlap: the old ones leave in the first half of a change
/// and the new ones arrive in the second. Their opacities at `t`.
pub fn swap_alpha(t: f32) -> (f32, f32) {
    ((1.0 - 2.0 * t).clamp(0.0, 1.0), (2.0 * t - 1.0).clamp(0.0, 1.0))
}

/// A value that may go away (`None`) and fades instead of vanishing: what to draw, and its
/// opacity.
pub fn lingering<T: Clone + Send + Sync + 'static>(ctx: &Context, id: Id, value: Option<T>) -> Option<(T, f32)> {
    let a = anim::ease_in_out(anim::timed_toggle(ctx, id, value.is_some(), 0.2));
    let shown = ctx.data_mut(|d| {
        if let Some(v) = value {
            d.insert_temp(id.with("last"), v);
        }
        d.get_temp::<T>(id.with("last"))
    });
    shown.filter(|_| a > 0.0).map(|v| (v, a))
}

/// The bar inside the room a progress column gives it: drawn in from the ends, so the ring
/// of an arrival has room at 100%.
fn progress_line(rect: Rect) -> Rect {
    Rect::from_center_size(rect.center(), vec2((rect.width() - 8.0).max(0.0), rect.height().min(6.0)))
}

/// Corner radius of a progress bar: barely rounded, like the rest of the signs.
const BAR_RADIUS: f32 = 2.0;

/// Small direction chevrons, as on a station sign, running along the filled part of a running
/// bar.
fn paint_flow(painter: &Painter, ctx: &Context, id: Id, fill: Rect, pace: f32, color: Color32) {
    const EVERY: f32 = 14.0;
    if pace <= 0.0 || !anim::enabled() {
        return;
    }
    // The distance run is kept, not worked out from the clock, so a change of speed
    // doesn't make the chevrons jump.
    let dt = ctx.input(|i| i.stable_dt).clamp(0.0, 1.0 / 20.0);
    let phase = ctx.data_mut(|d| {
        let v: &mut f32 = d.get_temp_mut_or_default(id);
        *v = (*v + pace * dt) % EVERY;
        *v
    });
    let clipped = painter.with_clip_rect(fill.intersect(painter.clip_rect()));
    let (mid, rise) = (fill.center().y, fill.height() / 2.0);
    let mut x = fill.left() + phase - EVERY;
    while x < fill.right() {
        let chevron = vec![pos2(x, mid - rise), pos2(x + 3.0, mid), pos2(x, mid + rise)];
        clipped.add(Shape::line(chevron, Stroke::new(1.6f32, color)));
        x += EVERY;
    }
    anim::request_live_frame(ctx);
}

/// Seconds since a download whose line was on screen finished; None if it was already finished
/// when first drawn, so opening the list replays nothing.
pub fn since_finished(ctx: &Context, id: Id, finished: bool, time: f64) -> Option<f32> {
    let at = ctx.data_mut(|d| {
        let (was, at) = d.get_temp_mut_or_insert_with(id, || (finished, f64::NEG_INFINITY));
        if finished && !*was {
            *at = time;
        }
        *was = finished;
        *at
    });
    (finished && at.is_finite()).then(|| (time - at) as f32)
}

/// How long `paint_arrival` takes.
pub const ARRIVAL: f32 = 1.3;

/// A download arriving, `since` seconds after it finished: the bar runs from where it stood
/// to the end as its chevrons leave, one outline spreads from it, and it fades. `id` is the
/// one its `paint_progress` had, which is where it stood; `hole` is as in `Look`.
#[allow(clippy::too_many_arguments)]
pub fn paint_arrival(painter: &Painter, ctx: &Context, id: Id, rect: Rect, color: Color32, track: Color32, hole: Color32, since: f32, alpha: f32) {
    let line = progress_line(rect);
    let (from, pace) = ctx.data(|d| (d.get_temp::<f32>(id).unwrap_or(0.0), d.get_temp::<f32>(id.with("pace")).unwrap_or(0.0)));
    let alpha = alpha * (1.0 - ((since - 0.9) / (ARRIVAL - 0.9)).clamp(0.0, 1.0));
    let run = anim::ease_out_cubic((since / 0.3).min(1.0));
    let fill = Rect::from_min_max(line.min, pos2(line.left() + line.width() * mix(from.clamp(0.0, 1.0), 1.0, run), line.bottom()));
    painter.rect_filled(line, BAR_RADIUS, fade(track, alpha));
    painter.rect_filled(fill, BAR_RADIUS, fade(color, alpha));
    let chevrons = 1.0 - since / 0.25;
    if chevrons > 0.0 {
        paint_flow(painter, ctx, id.with("flow"), fill, pace, fade(hole, alpha * 0.7 * chevrons));
    }
    let ring = (since - 0.3) / 0.55;
    if (0.0..1.0).contains(&ring) {
        let out = 4.0 * anim::ease_out_cubic(ring);
        painter.rect_stroke(line.expand(out), BAR_RADIUS + out,Stroke::new(1.5f32, fade(color, alpha * (1.0 - ring) * 0.7)), egui::StrokeKind::Middle);
    }
}

/// A progress bar with a smoothed fill and no handle, so it can't be taken for a slider.
/// Chevrons run along it while it downloads; a stopped one is left as an outline, and
/// picking it up again sends a light along it. An unknown size is a short stretch sliding by.
#[allow(clippy::too_many_arguments)]
pub fn paint_progress(
    painter: &Painter,
    ctx: &Context,
    id: Id,
    rect: Rect,
    frac: Option<f32>,
    color: Color32,
    track: Color32,
    active: bool,
    time: f64,
    alpha: f32,
    look: Look,
) {
    let rect = progress_line(rect);
    let rad = BAR_RADIUS;
    match frac {
        Some(f) => {
            let f = anim::smooth_live(ctx, id, f.clamp(0.0, 1.0), 5.0);
            // Never narrower than it is tall, so a download just begun still shows.
            let head = pos2(rect.left() + (rect.width() * f).max(rect.height()), rect.center().y);
            // A failed download's bar comes apart just past what it got, with a buffer
            // there, so it reads without the colour.
            let gap = head.x + 4.0;
            if look.broken > 0.01 && gap < rect.right() {
                let on = (gap + 7.0 * look.broken).min(rect.right());
                painter.rect_filled(Rect::from_min_max(rect.min, pos2(gap, rect.bottom())), rad, fade(track, alpha));
                painter.rect_filled(Rect::from_min_max(pos2(on, rect.top()), rect.max), rad, fade(track, alpha));
                painter.rect_filled(Rect::from_center_size(pos2(gap, head.y), vec2(2.0, 10.0 * look.broken)), 0.0, fade(color, alpha));
            } else {
                painter.rect_filled(rect, rad, fade(track, alpha));
            }
            // Whether it was running when last drawn, and when it last set off again.
            let resumed = ctx.data_mut(|d| {
                let (was, at) = d.get_temp_mut_or_insert_with(id.with("was"), || (active, f64::NEG_INFINITY));
                if active && !*was {
                    *at = time;
                }
                *was = active;
                (time - *at) as f32 / 0.6
            });
            let live = anim::bool_anim(ctx, id.with("live"), active, 10.0);
            if f <= 0.0005 && !active && live < 0.01 {
                return;
            }
            // Stopped: the fill thins to a tint inside an outline.
            let fill = Rect::from_min_max(rect.min, pos2(head.x, rect.bottom()));
            painter.rect_filled(fill, rad, fade(color, alpha * mix(0.3, 1.0, live)));
            if live < 0.99 {
                painter.rect_stroke(fill, rad, Stroke::new(1.0f32, fade(color, alpha * (1.0 - live))), egui::StrokeKind::Inside);
            }
            // The chevrons fade in and out, still running at the last pace while they leave.
            let flowing = anim::bool_anim(ctx, id.with("flowing"), active && look.pace > 0.0, 10.0);
            let pace = ctx.data_mut(|d| {
                let v: &mut f32 = d.get_temp_mut_or_default(id.with("pace"));
                if look.pace > 0.0 {
                    *v = look.pace;
                }
                *v
            });
            if flowing > 0.01 {
                paint_flow(painter, ctx, id.with("flow"), fill, pace, fade(look.hole, alpha * 0.7 * flowing));
            }
            if active {
                if resumed < 1.0 && anim::enabled() {
                    let x = egui::lerp(fill.left()..=fill.right(), anim::ease_in_out(resumed.max(0.0)));
                    let light = Rect::from_min_max(pos2(x - 24.0, fill.top()), pos2(x, fill.bottom())).intersect(fill);
                    painter.rect_filled(light, rad, fade(Color32::WHITE, alpha * 0.45));
                    anim::request_frame(ctx);
                }
            }
        }
        None => {
            painter.rect_filled(rect, rad, fade(track, alpha));
            let live = anim::bool_anim(ctx, id.with("live"), active, 10.0);
            if live > 0.01 {
                // With no end to measure against, a short stretch slides across, entering and
                // leaving past the ends so the loop has no seam.
                let t = if anim::enabled() { ((time % 1.8) / 1.8) as f32 } else { 0.5 };
                let w = rect.width() * 0.3;
                let x = egui::lerp(rect.left() - w..=rect.right(), anim::ease_in_out(t));
                painter.rect_filled(Rect::from_min_max(pos2(x, rect.top()), pos2(x + w, rect.bottom())).intersect(rect), rad, fade(color, alpha * live));
            }
        }
    }
}

/// The ring a live stop sends out: it leaves the dot and fades as it grows, coming in gently so
/// it doesn't pop on at each turn. One rhythm everywhere; a still dot isn't moving.
pub fn paint_ring(painter: &Painter, head: Pos2, color: Color32, alpha: f32, time: f64) {
    if !anim::enabled() {
        return;
    }
    let t = ((time % 2.8) / 2.8) as f32;
    let glow = 0.32 * (1.0 - t) * (t * 6.0).min(1.0);
    painter.circle_stroke(head, 5.0 + 4.0 * anim::ease_out_cubic(t), Stroke::new(1.5f32, fade(color, alpha * glow)));
}

/// The connecting signal at `u` (0..1 of one turn): where its head and the end of its tail are,
/// as fractions of the line from the first station, and whether it is on the way back. The tail
/// grows out of the station it left and runs into the one it reaches, so it is never longer or
/// shorter from one frame to the next by more than the eye can follow. `cap` limits its length.
fn signal_span(u: f32, cap: f32) -> (f32, f32, bool) {
    let back = u >= 0.5;
    let v = if back { u - 0.5 } else { u };
    // The head takes 0.4 of a turn to cross; the tail follows 0.1 behind and arrives at 0.5.
    let at = |v: f32| anim::ease_in_out((v / 0.4).clamp(0.0, 1.0));
    let head = at(v);
    let tail = at(v - 0.1).max(head - cap);
    if back {
        (1.0 - head, 1.0 - tail, true)
    } else {
        (head, tail, false)
    }
}

/// Connecting: a call and its answer. A signal leaves the first station, reaches the far one
/// (the server, still hollow), rings it, and comes back. With motion off only the two
/// stations are drawn.
///
/// `morph` is 1 while connecting and runs to 0 as this turns into the bar that follows: the
/// line takes that bar's height (`bar_h`), the far station closes and the near one shrinks
/// into the start of the fill.
#[allow(clippy::too_many_arguments)]
pub fn paint_waiting(painter: &Painter, rect: Rect, color: Color32, track: Color32, time: f64, alpha: f32, morph: f32, bar_h: f32) {
    let line = Rect::from_center_size(rect.center(), vec2((rect.width() - 8.0).max(0.0), rect.height().min(mix(bar_h, 4.0, morph))));
    painter.rect_filled(line, 2.0, fade(track, alpha));
    let (from, to) = (pos2(line.left(), line.center().y), pos2(line.right(), line.center().y));
    // Out over the first half of the turn, back over the second.
    let u = ((time % 1.8) / 1.8) as f32;
    let moving = anim::enabled();
    if moving && line.width() > 0.0 {
        let (head, tail, back) = signal_span(u, (48.0 / line.width()).min(0.3));
        let (x, end) = (egui::lerp(from.x..=to.x, head), egui::lerp(from.x..=to.x, tail));
        // The answer is fainter than the call, so the two directions don't read alike.
        let strength = if back { 0.7 } else { 1.0 };
        if (x - end).abs() > 0.5 {
            let span = Rect::from_min_max(pos2(x.min(end), line.top()), pos2(x.max(end), line.bottom()));
            painter.rect_filled(span, 2.0, fade(color, alpha * morph * strength * 0.55));
        }
        // Both stations are drawn over this, so it leaves and arrives from inside them.
        painter.circle_filled(pos2(x, from.y), 3.5 * morph, fade(color, alpha * morph * strength));
    }
    // The far station: hollow, filling for a moment as the signal gets there.
    let hit = if moving && (0.4..0.7).contains(&u) { (u - 0.4) / 0.3 } else { 1.0 };
    let far = 4.0 * morph;
    painter.circle_filled(to, far, fade(track, alpha * morph));
    painter.circle_stroke(to, far, Stroke::new(1.5f32, fade(color, alpha * morph * 0.7)));
    if hit < 1.0 {
        painter.circle_filled(to, far, fade(color, alpha * morph * (1.0 - hit)));
        painter.circle_stroke(to, far + 5.0 * anim::ease_out_cubic(hit), Stroke::new(1.5f32, fade(color, alpha * morph * 0.5 * (1.0 - hit))));
    }
    // The near station ends as the small start of a fill that is just beginning.
    painter.circle_filled(pos2(from.x + 3.0 * (1.0 - morph), from.y), mix(3.0, 5.0, morph), fade(color, alpha));
}

/// Work with nothing to measure (checking a link, looking through folders): a stop going to and
/// fro between two stations. `center` is the middle of the 40 by 10 it takes.
pub fn paint_shuttle(painter: &Painter, center: Pos2, pal: &Palette, time: f64) {
    let half = 16.0;
    painter.rect_filled(Rect::from_center_size(center, vec2(half * 2.0, 4.0)), 2.0, pal.track);
    for x in [-half, half] {
        painter.circle_filled(center + vec2(x, 0.0), 3.0, pal.text_dim);
    }
    let along = if anim::enabled() {
        let u = ((time % 2.2) / 2.2) as f32;
        anim::ease_in_out(if u < 0.5 { u * 2.0 } else { 2.0 - u * 2.0 })
    } else {
        0.5
    };
    painter.circle_filled(pos2(center.x - half + 2.0 * half * along, center.y), 5.0, pal.accent);
}

/// Visualises every connection's byte range and how much of it is done: one line, a tick where
/// each part starts and a stop on each connection at work. The thin bar draws the same, smaller.
#[allow(clippy::too_many_arguments)]
pub fn paint_segments(
    painter: &Painter,
    ctx: &Context,
    id: Id,
    rect: Rect,
    segments: &[Segment],
    total: Option<u64>,
    pal: &Palette,
    active: bool,
    time: f64,
) {
    let Some(total) = total.filter(|t| *t > 0) else {
        paint_progress(painter, ctx, id, rect, None, pal.accent, pal.track, active, time, 1.0, Look { pace: 0.0, hole: pal.surface, broken: 0.0 });
        return;
    };
    let mut segs = segments.to_vec();
    segs.sort_by_key(|s| s.start);
    let line = Rect::from_center_size(rect.center(), vec2(rect.width(), 4.0));
    let thin = rect.height() <= 6.0;
    // Parts closer than this would turn ticks and stops into noise: then it's one line.
    let roomy = rect.width() / segs.len().max(1) as f32 >= 24.0;
    let (tick, stop) = if thin { (8.0, 4.0) } else { (12.0, 5.0) };
    painter.rect_filled(line, 2.0, pal.track);
    let to_x = |b: u64| rect.left() + rect.width() * (b.min(total) as f64 / total as f64) as f32;
    let span = |x0: f32, x1: f32| Rect::from_min_max(pos2(x0, line.top()), pos2(x1.max(x0), line.bottom()));
    // When each part first appeared. Those there when the map was first drawn are simply
    // there; one split off later grows its tick and stop out of the line.
    let born: std::collections::HashMap<u64, f64> = ctx.data_mut(|d| {
        let key = id.with("born");
        let first = d.get_temp::<std::collections::HashMap<u64, f64>>(key).is_none();
        let born = d.get_temp_mut_or_default::<std::collections::HashMap<u64, f64>>(key);
        for s in &segs {
            born.entry(s.start).or_insert(if first { f64::NEG_INFINITY } else { time });
        }
        born.clone()
    });
    let grown = |start: u64| {
        let k = ((time - born.get(&start).copied().unwrap_or(f64::NEG_INFINITY)) / 0.45).clamp(0.0, 1.0) as f32;
        if !anim::enabled() || k >= 1.0 {
            return 1.0;
        }
        anim::request_frame(ctx);
        anim::ease_out_cubic(k)
    };
    // The stops of parts at work shrink away on a pause and grow back on resume.
    let live = anim::bool_anim(ctx, id.with("live"), active, 10.0);
    let mut heads = Vec::new();
    for s in &segs {
        let x0 = to_x(s.start);
        let x1 = to_x(s.end);
        let len = s.end.saturating_sub(s.start).max(1);
        let target = (s.downloaded as f64 / len as f64).min(1.0) as f32;
        let f = anim::smooth_live(ctx, id.with(s.start), target, 6.0);
        let head = x0 + (x1 - x0) * f;
        painter.rect_filled(span(x0, head.min(x1)), 0.0, pal.accent);
        if live > 0.01 && !s.is_done() && s.downloaded > 0 {
            heads.push((pos2(head, line.center().y), grown(s.start)));
        }
    }
    if !roomy {
        return;
    }
    for (x, k) in segs.iter().map(|s| (to_x(s.start), grown(s.start))).chain([(rect.right(), 1.0)]) {
        let c = pos2(x, line.center().y);
        let tick = tick * k;
        painter.rect_filled(Rect::from_center_size(c, vec2(4.0, tick)), 0.0, pal.surface);
        painter.rect_filled(Rect::from_center_size(c, vec2(2.0, tick)), 0.0, pal.text_faint);
    }
    for (i, (head, k)) in heads.into_iter().enumerate() {
        paint_ring(painter, head, pal.accent, live, time + i as f64 * 0.3);
        painter.circle_filled(head, stop * k * live, pal.accent);
    }
}

/// Scrolling speed graph. New samples slide in from the right continuously.
#[allow(clippy::too_many_arguments)]
/// Which plain-words message (a locale key) fits a download's raw error, if any.
pub fn error_kind(raw: &str) -> Option<&'static str> {
    let l = raw.to_ascii_lowercase();
    // What the video engine says (engine/video.rs), by the part that tells each apart.
    const VIDEO: [(&str, &str); 14] = [
        ("no videos were found", "err.vid_none"),
        ("video is private", "err.vid_private"),
        ("not a robot", "err.vid_robot"),
        ("needs you to sign in", "err.vid_signin"),
        ("available in your region", "err.vid_region"),
        ("hasn't started yet", "err.vid_upcoming"),
        ("can't download live streams", "err.vid_live"),
        ("copy-protected", "err.vid_drm"),
        ("unavailable or was removed", "err.vid_gone"),
        ("no video was found", "err.vid_none"),
        ("the site may have changed", "err.vid_changed"),
        ("busy or limiting requests", "err.server"),
        ("video downloads are off", "err.vid_off"),
        ("isn't set up yet", "err.vid_setup"),
    ];
    if let Some((_, key)) = VIDEO.iter().find(|(part, _)| l.contains(part)) {
        return Some(key);
    }
    if l.contains("a video is using it") {
        return Some("vid.busy");
    }
    let code = error_code(&l);
    Some(match code {
        Some(404 | 410 | 550) => "err.gone",
        Some(401 | 530) => "err.auth",
        Some(403) => "err.denied",
        Some(408 | 429 | 500..=599) => "err.server",
        // From share_links.rs.
        _ if l.contains("google drive: download limit") => "err.drive_quota",
        _ if l.contains("google drive: this file needs a sign-in") => "err.drive_sign_in",
        _ if l.contains("google drive: unreadable download page") => "err.drive_page",
        _ if l.contains("rate limited") => "err.server",
        _ if l.contains("keeps changing") => "err.changing",
        _ if ["dns error", "connection failed", "connection lost", "connection closed", "timed out", "error sending request"]
            .iter()
            .any(|t| l.contains(t)) =>
        {
            "err.network"
        }
        _ if l.contains("access is denied") || l.contains("os error 5)") || l.contains("permission denied") => "err.access",
        _ => return None,
    })
}

/// The HTTP status (or FTP reply) code in a raw error ("server responded 404 Not Found").
fn error_code(lower: &str) -> Option<u16> {
    ["responded ", "replied "].iter().find_map(|k| {
        let i = lower.find(k)? + k.len();
        lower.get(i..i + 3)?.parse().ok()
    })
}

/// A download's error in plain words ("The file isn't on the server any more (404)"); the raw
/// text when it's nothing recognised.
pub fn friendly_error(raw: &str) -> String {
    // A tool's own failure ("ffmpeg: …") keeps its name in front.
    if let Some((name, rest)) = raw.split_once(": ") {
        if crate::tools::ALL.iter().any(|t| t.name() == name) {
            return format!("{name}: {}", friendly_error(rest));
        }
    }
    match error_kind(raw) {
        Some(key) => {
            let text = crate::i18n::tr(key);
            match error_code(&raw.to_ascii_lowercase()) {
                Some(c) => format!("{text} ({c})"),
                None => text.to_string(),
            }
        }
        None => raw.to_string(),
    }
}

/// Call last inside a scroll area's contents: when the keyboard moves focus to a control
/// there that is out of view, the area scrolls to it.
pub fn follow_focus(ui: &Ui) {
    let Some(id) = ui.memory(|m| m.focused()) else { return };
    let key = ui.id().with("follow_focus");
    if ui.data(|d| d.get_temp::<Id>(key)) == Some(id) {
        return;
    }
    // A control not seen yet is tried again next frame.
    let Some(r) = ui.ctx().read_response(id) else { return };
    ui.data_mut(|d| d.insert_temp(key, id));
    if r.layer_id == ui.layer_id() && ui.min_rect().contains(r.rect.center()) {
        ui.scroll_to_rect(r.rect.expand(8.0), None);
    }
}

/// A jump requested by a scroll cue's button, to apply when that scroll area is next shown
/// (`ScrollArea::vertical_scroll_offset`).
pub fn take_scroll_jump(ctx: &Context, id: Id) -> Option<f32> {
    ctx.data_mut(|d| d.remove_temp::<f32>(id.with("jump")))
}

/// Shows that a scroll area has more to see: its edge fades where content continues, and a
/// small round arrow, which bobs gently at first, scrolls down most of a view when clicked.
/// `bg` is the colour behind the area; `gutter` is kept clear on the right for the scroll bar.
/// `fade_h` is the height of the faded edge: a taller one (as in the sidebar, where a section
/// heading can sit right at the edge) hides a line that is only half in view. `arrow_y` is a
/// free strip below the view for the arrow, so it covers nothing.
#[allow(clippy::too_many_arguments)]
pub fn scroll_cue(ui: &Ui, pal: &Palette, id: Id, view: Rect, offset_y: f32, content_h: f32, bg: Color32, gutter: f32, fade_h: f32, arrow_y: f32) {
    let ctx = ui.ctx().clone();
    let more_up = anim::smooth(&ctx, id.with("up"), if offset_y > 1.0 { 1.0 } else { 0.0 }, 12.0);
    let more_down = anim::smooth(&ctx, id.with("down"), if offset_y + view.height() < content_h - 1.0 { 1.0 } else { 0.0 }, 12.0);
    // A scroll area draws its content a little past `view` (`clip_rect_margin`): the fade has
    // to cover that strip too, or a sharp sliver of the content shows beyond it.
    let spill = ui.visuals().clip_rect_margin + 1.0;
    let painter = ui.painter().with_clip_rect(view.expand2(vec2(0.0, spill)).intersect(ui.clip_rect()));
    // A little wider than the rows: a control's outline sits right on their edge.
    let band_w = (view.width() - gutter + 3.0).max(0.0);
    for (top, k) in [(true, more_up), (false, more_down)] {
        if k < 0.01 {
            continue;
        }
        let h = fade_h.min(view.height() * 0.3);
        // From clear at the inner side to solid at the edge, eased at both ends and solid a
        // little before the edge, so no line shows where it starts and no ghost text where it ends.
        const STEPS: u32 = 8;
        let (edge, inward) = if top { (view.top(), 1.0) } else { (view.bottom(), -1.0) };
        let mut mesh = Mesh::default();
        let mut row = |y: f32, alpha: f32| {
            mesh.colored_vertex(pos2(view.left(), y), fade(bg, k * alpha));
            mesh.colored_vertex(pos2(view.left() + band_w, y), fade(bg, k * alpha));
        };
        row(edge - inward * spill, 1.0);
        for i in 0..=STEPS {
            let from_edge = i as f32 / STEPS as f32;
            let t = ((1.0 - from_edge) / 0.85).min(1.0);
            row(edge + inward * h * from_edge, t * t * (3.0 - 2.0 * t));
        }
        for i in 0..=STEPS {
            let v = i * 2;
            mesh.add_triangle(v, v + 1, v + 2);
            mesh.add_triangle(v + 1, v + 3, v + 2);
        }
        painter.add(Shape::mesh(mesh));
    }
    if more_down < 0.01 {
        return;
    }
    let c = pos2(view.left() + band_w / 2.0, arrow_y);
    // Outside the view the arrow must not be clipped to it.
    let painter = ui.painter().clone();
    let r = ui.interact(Rect::from_center_size(c, vec2(26.0, 26.0)), id.with("btn"), Sense::click());
    let r = named(r, crate::i18n::tr("set.more_below"));
    let hover = anim::bool_anim(&ctx, r.id.with("h"), r.hovered(), 16.0);
    let plate = Rect::from_center_size(c, vec2(22.0, 22.0));
    painter.rect_filled(plate, RADIUS, fade(lerp_color(pal.surface2, pal.accent, 0.18 + 0.22 * hover), more_down));
    painter.rect_stroke(plate, RADIUS, Stroke::new(2.0f32, fade(pal.border, more_down)), StrokeKind::Inside);
    if r.has_focus() {
        focus_ring(&painter, plate, RADIUS, pal);
    }
    let st = Stroke::new(1.6f32, fade(lerp_color(pal.text_dim, pal.text, hover), more_down));
    let k = 4.0;
    painter.line_segment([pos2(c.x - k, c.y - k * 0.4), pos2(c.x, c.y + k * 0.6)], st);
    painter.line_segment([pos2(c.x, c.y + k * 0.6), pos2(c.x + k, c.y - k * 0.4)], st);
    if r.hovered() {
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if r.clicked() {
        let y = (offset_y + view.height() * 0.8).min(content_h - view.height()).max(0.0);
        ctx.data_mut(|d| d.insert_temp(id.with("jump"), y));
    }
}

/// `text` shortened in the middle with "…" to fit `max_w` at `size`, so its end (a file name)
/// stays visible.
pub fn elide_middle(painter: &Painter, text: &str, size: f32, max_w: f32) -> String {
    let font = FontId::proportional(size);
    let w = |s: &str| painter.layout_no_wrap(s.to_string(), font.clone(), Color32::WHITE).size().x;
    if w(text) <= max_w {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    let make = |k: usize| {
        let head = k * 2 / 5;
        let tail = k - head;
        let a: String = chars[..head].iter().collect();
        let b: String = chars[chars.len() - tail..].iter().collect();
        format!("{a}…{b}")
    };
    let (mut lo, mut hi) = (0usize, chars.len());
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        if w(&make(mid)) <= max_w {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    make(lo)
}

/// What the speed graph shows. Speeds are in bytes per second.
pub struct Graph<'a> {
    pub history: &'a VecDeque<f32>,
    pub since_sample: f32,
    pub active: bool,
    /// The tightest speed limit on this download, if any.
    pub limit: Option<f32>,
    /// A finished download's average speed and the seconds it took.
    pub average: Option<(f64, u64)>,
    pub finished: bool,
    /// Where the pointer is, if it is over the graph.
    pub hover: Option<Pos2>,
}

/// Seconds between two speed samples.
const SAMPLE_SECS: f32 = 0.5;

/// Draws the speed graph and returns what it says, for screen readers.
pub fn paint_graph(painter: &Painter, ctx: &Context, id: Id, rect: Rect, g: Graph, pal: &Palette, time: f64) -> String {
    let Graph { history, since_sample, active, limit, average, finished, hover } = g;
    let small = FontId::proportional(11.0);
    let speed = |v: f32| util::format_speed(v as f64);
    let tr = crate::i18n::tr;
    let trf = crate::i18n::trf;
    // Barely a step off the panel's card, so the graph sits in it rather than on it.
    painter.rect_filled(rect, RADIUS, lerp_color(pal.surface, pal.surface2, 0.35));
    // Nothing to plot yet: words only, with no grid running through them.
    // The words leave and then the plot arrives, rather than one replacing the other.
    let ready = history.len() >= 2;
    let shown = anim::timed_toggle(ctx, id.with("plot"), ready, 0.4);
    let (words, plotted) = swap_alpha(shown);
    if !ready || words > 0.0 {
        let said = match average {
            Some((avg, secs)) => trf("graph.average", &[("speed", &util::format_speed(avg)), ("time", &util::format_eta(secs as f64))]),
            None if finished => tr("graph.none").to_string(),
            None => tr("graph.empty").to_string(),
        };
        // Wraps in a narrow panel instead of running past the graph.
        let color = if average.is_some() { pal.text_dim } else { pal.text_faint };
        let mut job = egui::text::LayoutJob::simple(said.clone(), FontId::proportional(12.0), color, (rect.width() - 24.0).max(40.0));
        job.halign = egui::Align::Center;
        let mut leaving = painter.clone();
        leaving.multiply_opacity(if ready { words } else { 1.0 });
        let text = leaving.layout_job(job);
        leaving.galley(pos2(rect.center().x, rect.center().y - text.size().y / 2.0), text, color);
        if !ready || plotted <= 0.0 {
            return said;
        }
    }
    if !ready {
        return String::new();
    }
    let mut faded = painter.clone();
    if shown < 1.0 {
        faded.multiply_opacity(plotted);
    }
    let painter = &faded;

    // Labels sit above and below the plot, so the curve never crosses one.
    let plot = Rect::from_min_max(rect.min + vec2(12.0, 28.0), rect.max - vec2(12.0, 24.0));
    for k in 1..4 {
        let y = plot.top() + plot.height() * k as f32 / 4.0;
        painter.hline(plot.x_range(), y, Stroke::new(1.0f32, fade(pal.border, 0.45)));
    }
    let real_peak = history.iter().copied().fold(0.0f32, f32::max);
    let peak = real_peak.max(16.0 * 1024.0);
    // The limit joins the scale while it is near the curve; far above, it would flatten it.
    let limit_on_scale = limit.filter(|l| *l <= peak * 3.0);
    let max = anim::smooth_live(ctx, id.with("max"), limit_on_scale.map_or(peak, |l| peak.max(l)) * 1.2, 4.0);
    let y_of = |v: f32| plot.bottom() - (v / max).clamp(0.0, 1.0) * plot.height();

    if let Some(l) = limit_on_scale {
        let line = [pos2(plot.left(), y_of(l)), pos2(plot.right(), y_of(l))];
        painter.extend(Shape::dashed_line(&line, Stroke::new(1.0f32, fade(pal.text_faint, 0.8)), 4.0, 4.0));
    }

    let mut reading = None;
    {
        let dx = plot.width() / (HISTORY_LEN as f32 - 2.0);
        let frac = if active { (since_sample / SAMPLE_SECS).clamp(0.0, 1.0) } else { 1.0 };
        let len = history.len();
        let pts: Vec<Pos2> = history
            .iter()
            .enumerate()
            .map(|(i, v)| {
                let x = plot.right() + dx - (len - 1 - i) as f32 * dx - frac * dx;
                pos2(x, y_of(*v))
            })
            .collect();
        let clip = painter.with_clip_rect(plot.expand2(vec2(0.0, 4.0)).intersect(painter.clip_rect()));

        let mut mesh = Mesh::default();
        // One flat tint under the line.
        let top_c = fade(pal.accent, 0.14);
        let bot_c = top_c;
        for p in &pts {
            mesh.colored_vertex(*p, top_c);
            mesh.colored_vertex(pos2(p.x, plot.bottom()), bot_c);
        }
        for i in 0..(pts.len() as u32 - 1) {
            let a = i * 2;
            mesh.add_triangle(a, a + 1, a + 2);
            mesh.add_triangle(a + 1, a + 3, a + 2);
        }
        clip.add(Shape::mesh(mesh));
        for w in pts.windows(2) {
            clip.line_segment([w[0], w[1]], Stroke::new(2.0f32, pal.accent));
        }

        if active {
            // The live point is where the line crosses the right edge.
            let a = pts[len - 2];
            let b = pts[len - 1];
            let t = if (b.x - a.x).abs() > 0.01 {
                ((plot.right() - a.x) / (b.x - a.x)).clamp(0.0, 1.0)
            } else {
                1.0
            };
            let head = pos2(plot.right(), mix(a.y, b.y, t));
            paint_ring(painter, head, pal.accent, 1.0, time);
            dot(painter, head, 3.5, pal.accent);
        }

        // Pointing at the curve reads off the nearest sample.
        if let Some(p) = hover {
            if let Some((i, at)) = pts.iter().enumerate().filter(|(_, at)| plot.x_range().contains(at.x)).min_by(|a, b| (a.1.x - p.x).abs().total_cmp(&(b.1.x - p.x).abs())) {
                let ago = (len - 1 - i) as f32 * SAMPLE_SECS + if active { since_sample } else { 0.0 };
                painter.vline(at.x, plot.y_range(), Stroke::new(1.0f32, fade(pal.text_faint, 0.6)));
                dot(painter, *at, 3.5, pal.text);
                reading = Some(trf("graph.ago", &[("speed", &speed(history[i])), ("n", &format!("{ago:.0}"))]));
            }
        }
    }

    let (left_top, right_top) = (rect.left_top() + vec2(12.0, 8.0), rect.right_top() + vec2(-12.0, 8.0));
    // Labelled, so the peak doesn't read as a second, different current speed.
    let peak_text = trf("graph.peak", &[("speed", &speed(real_peak))]);
    let latest = match average {
        Some((avg, _)) => trf("graph.average_short", &[("speed", &util::format_speed(avg))]),
        None if active => trf("graph.now", &[("speed", &speed(history.back().copied().unwrap_or(0.0)))]),
        None => String::new(),
    };
    match reading {
        Some(text) => {
            painter.text(left_top, Align2::LEFT_TOP, text, small.clone(), pal.text);
        }
        None => {
            let right = painter.text(right_top, Align2::RIGHT_TOP, &latest, small.clone(), pal.text);
            let left = painter.layout_no_wrap(peak_text.clone(), small.clone(), pal.text_faint);
            // In a narrow graph the two would collide: the current speed stays.
            if latest.is_empty() || left_top.x + left.size().x + 8.0 <= right.left() {
                painter.galley(left_top, left, pal.text_faint);
            }
        }
    }
    let span = trf("graph.span", &[("n", &format!("{:.0}", HISTORY_LEN as f32 * SAMPLE_SECS))]);
    painter.text(rect.left_bottom() + vec2(12.0, -7.0), Align2::LEFT_BOTTOM, span, small.clone(), pal.text_faint);
    let limit_text = limit.map(|l| trf("graph.limit", &[("speed", &speed(l))]));
    if let Some(text) = &limit_text {
        painter.text(rect.right_bottom() + vec2(-12.0, -7.0), Align2::RIGHT_BOTTOM, text, small, pal.text_faint);
    }
    let mut said = vec![tr("graph.label").to_string(), latest, peak_text, limit_text.unwrap_or_default()];
    said.retain(|s| !s.is_empty());
    said.join(", ")
}

/// Status badge with a dot; the dot emits a pulse ring when `pulse` is Some(0..1).
pub fn paint_badge(
    painter: &Painter,
    left_center: Pos2,
    text: &str,
    color: Color32,
    alpha: f32,
    pulse: Option<f32>,
) -> Rect {
    let font = FontId::proportional(12.0);
    let galley = painter.layout_no_wrap(text.to_owned(), font, fade(color, alpha));
    let size = vec2(galley.size().x + 30.0, 22.0);
    let rect = Rect::from_min_size(pos2(left_center.x, left_center.y - 11.0), size);
    painter.rect_filled(rect, RADIUS, fade(color, 0.15 * alpha));
    let dc = pos2(rect.left() + 11.0, rect.center().y);
    if let Some(p) = pulse {
        dot(painter, dc, 3.0 + 4.0 * p, fade(color, 0.4 * (1.0 - p) * alpha));
    }
    dot(painter, dc, 3.0, fade(color, alpha));
    painter.galley(
        pos2(rect.left() + 20.0, rect.center().y - galley.size().y / 2.0),
        galley,
        color,
    );
    rect
}

/// The same tile with a picture on it (Windows' own icon), so both kinds of row look alike.
pub fn icon_tile(painter: &Painter, center: Pos2, radius: f32, tex: egui::TextureId, color: Color32, alpha: f32) {
    sign_tile(painter, center, radius, color, alpha);
    let uv = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
    painter.image(tex, Rect::from_center_size(center, egui::Vec2::splat(radius * 1.25)), uv, Color32::WHITE.gamma_multiply(alpha));
}

/// A file type's mark: its pictogram on a square sign plate.
pub fn icon_disc(painter: &Painter, center: Pos2, radius: f32, icon: Icon, color: Color32, alpha: f32) {
    sign_tile(painter, center, radius, color, alpha);
    paint_icon(painter, center, radius * 1.15, icon, fade(color, alpha));
}

fn sign_tile(painter: &Painter, center: Pos2, radius: f32, color: Color32, alpha: f32) {
    painter.rect_filled(Rect::from_center_size(center, Vec2::splat(2.0 * radius)), RADIUS, fade(color, 0.17 * alpha));
}

// Brand

/// The Downtrail logo (matches assets/icon.svg, or icon-small.svg at 32 px and below): a station
/// exit sign pointing down. With `activity` > 0 bands travel down the arrow, so the logo shows a
/// download is running.
pub fn paint_logo(painter: &Painter, rect: Rect, time: f64, activity: f32) {
    // Still and moving, the logo is a texture computed from its outlines at the exact pixel size:
    // shapes drawn this small get stepped diagonals, and one renderer for both states means
    // nothing changes at the moment the animation starts or stops.
    let ctx = painter.ctx();
    let activity = if anim::enabled() { activity.clamp(0.0, 1.0) } else { 0.0 };
    let ppp = ctx.pixels_per_point();
    let px = (rect.width() * ppp).round().clamp(8.0, 512.0) as u32;
    let moving = activity > 0.0;
    // A still logo is computed once per size. A moving one gets its own texture per layer, so
    // the logo in a dialog doesn't overwrite a still one of the same size behind it.
    let key = Id::new(("logo_texture", px, moving.then(|| painter.layer_id())));
    let cached = ctx.data(|d| d.get_temp::<egui::TextureHandle>(key));
    let tex = match cached {
        Some(mut tex) => {
            if moving {
                tex.set(logo_image(px, time, activity, (0.0, 0.0)), egui::TextureOptions::LINEAR);
            }
            tex
        }
        None => {
            let tex = ctx.load_texture(format!("logo-{px}"), logo_image(px, time, activity, (0.0, 0.0)), egui::TextureOptions::LINEAR);
            ctx.data_mut(|d| d.insert_temp(key, tex.clone()));
            tex
        }
    };
    let snapped = Rect::from_min_size((rect.min.to_vec2() * ppp).round().to_pos2() / ppp, Vec2::splat(px as f32 / ppp));
    painter.image(tex.id(), snapped, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
}

/// Signed distance to a rounded rectangle (negative inside).
fn rounded_box_distance(p: Pos2, r: Rect, radius: f32) -> f32 {
    let q = (p - r.center()).abs() - r.size() / 2.0 + Vec2::splat(radius);
    vec2(q.x.max(0.0), q.y.max(0.0)).length() + q.x.max(q.y).min(0.0) - radius
}

/// Signed distance to a closed polygon (negative inside).
fn polygon_distance(p: Pos2, points: &[Pos2]) -> f32 {
    let mut nearest = f32::MAX;
    let mut inside = false;
    for (i, &a) in points.iter().enumerate() {
        let b = points[(i + 1) % points.len()];
        let ab = b - a;
        let t = ((p - a).dot(ab) / ab.length_sq()).clamp(0.0, 1.0);
        nearest = nearest.min((p - a - ab * t).length());
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / ab.y * ab.x {
            inside = !inside;
        }
    }
    if inside { -nearest } else { nearest }
}

/// Seconds per turn of the empty list's logo: a rest, then one arrow leaving and one arriving.
const DROP_PERIOD: f64 = 3.6;
/// The part of a turn spent at rest, at its start.
const DROP_REST: f32 = 0.55;

/// How far the arrow and its platform are from where they rest, in logo units (512 to the
/// tile), `u` (0..1) through a turn.
fn drop_pose(u: f32) -> (f32, f32) {
    if u < DROP_REST {
        (0.0, 0.0)
    } else if u < 0.70 {
        // Down into the platform, gathering speed.
        let k = (u - DROP_REST) / (0.70 - DROP_REST);
        (300.0 * k * k * k, 0.0)
    } else if u < 0.90 {
        // The next one comes in from above the tile and slows as it lands.
        let k = (u - 0.70) / 0.20;
        (-340.0 * (1.0 - anim::ease_out_cubic(k)), 0.0)
    } else {
        // The platform takes the weight.
        (0.0, 14.0 * ((u - 0.90) / 0.10 * std::f32::consts::PI).sin())
    }
}

/// The logo on an empty list: every few seconds its arrow drops into the platform and a new one
/// arrives. Still with motion off or the window asleep.
pub fn paint_logo_drop(painter: &Painter, rect: Rect, time: f64) {
    let ctx = painter.ctx();
    let u = ((time % DROP_PERIOD) / DROP_PERIOD) as f32;
    if !anim::enabled() || !anim::awake() {
        return paint_logo(painter, rect, 0.0, 0.0);
    }
    if u < DROP_REST {
        // Nothing moves until the rest is over, so nothing is redrawn until then.
        anim::request_after(ctx, (DROP_REST - u) * DROP_PERIOD as f32);
        return paint_logo(painter, rect, 0.0, 0.0);
    }
    paint_drop(painter, rect, u);
}

/// Where the logo of a download in progress is in its turn: `start` is when the run of turns
/// began, None at rest. A turn begins shortly before the arrow drops, so it answers at once,
/// and one that is under way when the downloading stops is finished first.
fn drop_turn(start: Option<f64>, time: f64, active: bool) -> (Option<f64>, f32) {
    let Some(start) = start.or_else(|| active.then(|| time - (DROP_REST - 0.05) as f64 * DROP_PERIOD)) else {
        return (None, 0.0);
    };
    let u = (((time - start) % DROP_PERIOD) / DROP_PERIOD) as f32;
    if !active && u < DROP_REST {
        return (None, 0.0);
    }
    (Some(start), u)
}

/// The logo in the wordmark and on About: while `active` it does what the empty list's does, its
/// arrow dropping into the platform turn after turn.
pub fn paint_logo_live(painter: &Painter, rect: Rect, time: f64, active: bool, id: Id) {
    let ctx = painter.ctx();
    if !anim::enabled() || !anim::awake() {
        return paint_logo(painter, rect, 0.0, 0.0);
    }
    let u = ctx.data_mut(|d| {
        let start = d.get_temp::<Option<f64>>(id).flatten();
        let (start, u) = drop_turn(start, time, active);
        d.insert_temp(id, start);
        start.map(|_| u)
    });
    match u {
        None => paint_logo(painter, rect, 0.0, 0.0),
        Some(u) if u < DROP_REST => {
            anim::request_after(ctx, (DROP_REST - u) * DROP_PERIOD as f32);
            paint_logo(painter, rect, 0.0, 0.0);
        }
        Some(u) => paint_drop(painter, rect, u),
    }
}

/// The logo `u` (0..1) through a turn of the drop.
fn paint_drop(painter: &Painter, rect: Rect, u: f32) {
    let ctx = painter.ctx();
    anim::request_live_frame(ctx);
    let ppp = ctx.pixels_per_point();
    let px = (rect.width() * ppp).round().clamp(8.0, 512.0) as u32;
    let image = logo_image(px, 0.0, 0.0, drop_pose(u));
    // A texture per layer, so a dialog's logo and the one behind it don't overwrite each other.
    let key = Id::new(("logo_drop", px, painter.layer_id()));
    let tex = match ctx.data(|d| d.get_temp::<egui::TextureHandle>(key)) {
        Some(mut tex) => {
            tex.set(image, egui::TextureOptions::LINEAR);
            tex
        }
        None => {
            let tex = ctx.load_texture("logo-drop", image, egui::TextureOptions::LINEAR);
            ctx.data_mut(|d| d.insert_temp(key, tex.clone()));
            tex
        }
    };
    let snapped = Rect::from_min_size((rect.min.to_vec2() * ppp).round().to_pos2() / ppp, Vec2::splat(px as f32 / ppp));
    painter.image(tex.id(), snapped, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
}

/// The logo as `px` by `px` pixels. Edges are anti-aliased from each shape's distance to the
/// pixel, so they stay smooth while the bands move by fractions of a pixel. `(dy, dip)` moves
/// the arrow and the platform down from rest.
fn logo_image(px: u32, time: f64, activity: f32, (dy, dip): (f32, f32)) -> egui::ColorImage {
    let unit = 512.0 / px as f32; // logo units per pixel
    let cover = |distance: f32| (0.5 - distance / unit).clamp(0.0, 1.0);
    let rect = |x: f32, y: f32, w: f32, h: f32| Rect::from_min_size(pos2(x, y), vec2(w, h));
    let body = rect(16.0, 16.0, 480.0, 480.0);
    let small = px <= 32;
    let (stem, head, bar) = if small {
        (
            rect(222.0, 92.0, 68.0, 226.0),
            [(162.0, 192.0), (256.0, 285.9), (350.0, 192.0), (398.0, 240.0), (256.0, 382.1), (114.0, 240.0)],
            rect(108.0, 384.0, 296.0, 56.0),
        )
    } else {
        (
            rect(224.0, 92.0, 64.0, 198.0),
            [(172.6, 179.4), (256.0, 262.7), (339.4, 179.4), (384.6, 224.6), (256.0, 353.3), (127.4, 224.6)],
            rect(128.0, 376.0, 256.0, 48.0),
        )
    };
    let head = head.map(|(x, y)| pos2(x, y));
    let plate = Color32::from_rgb(47, 125, 191);

    // Two bands running down the arrow into the platform, half a pass apart.
    let bands: Vec<(Rect, f32)> = (0..2)
        .filter(|_| activity > 0.0)
        .map(|k| {
            let phase = ((time * 0.9 + k as f64 * 0.5) % 1.0) as f32;
            (rect(96.0, 60.0 + phase * 300.0, 320.0, 40.0), 0.55 * activity * (phase * std::f32::consts::PI).sin())
        })
        .collect();

    let mut pixels = Vec::with_capacity((px * px) as usize);
    for j in 0..px {
        for i in 0..px {
            let p = pos2((i as f32 + 0.5) * unit, (j as f32 + 0.5) * unit);
            let alpha = cover(rounded_box_distance(p, body, 80.0));
            if alpha <= 0.0 {
                pixels.push(Color32::TRANSPARENT);
                continue;
            }
            let mut rgb = [plate.r() as f32, plate.g() as f32, plate.b() as f32];
            let mut over = |col: Color32, a: f32| {
                for (c, to) in rgb.iter_mut().zip([col.r(), col.g(), col.b()]) {
                    *c += (to as f32 - *c) * a;
                }
            };
            // The arrow is measured where it would be at rest, and goes out of sight at the
            // platform's top edge.
            let q = p - vec2(0.0, dy);
            let arrow = rounded_box_distance(q, stem, 0.0).min(polygon_distance(q, &head)).max(p.y - bar.top() - dip);
            over(Color32::WHITE, cover(arrow.min(rounded_box_distance(p - vec2(0.0, dip), bar, 0.0))));
            for (band, opacity) in &bands {
                over(plate, opacity * cover(arrow) * cover(rounded_box_distance(p, *band, 8.0)));
            }
            let byte = |v: f32| v.round().clamp(0.0, 255.0) as u8;
            pixels.push(Color32::from_rgba_unmultiplied(byte(rgb[0]), byte(rgb[1]), byte(rgb[2]), byte(alpha * 255.0)));
        }
    }
    egui::ColorImage { size: [px as usize, px as usize], pixels }
}

/// "Downtrail" wordmark: "Down" in the text colour, "trail" in the accent, one flat colour.
pub fn paint_wordmark(painter: &Painter, left_top: Pos2, size: f32, text_color: Color32, accent: Color32) {
    let font = semi(size);
    let first = painter.layout_no_wrap("Down".into(), font.clone(), text_color);
    let x = left_top.x + first.size().x;
    painter.galley(left_top, first, text_color);
    let trail = painter.layout_no_wrap("trail".into(), font, accent);
    painter.galley(pos2(x, left_top.y), trail, accent);
}

// Vector icons

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Icon {
    /// An "i" in a circle (About).
    Info,
    /// A luggage-style tag with a hole (Tags).
    Tag,
    /// A funnel (filters, saved views).
    Filter,
    Play,
    Pause,
    Trash,
    /// A page with a cross: the file itself goes, not only its row.
    DeleteFile,
    QueuePlay,
    QueueStop,
    Calendar,
    Gear,
    Panel,
    Search,
    Minimize,
    Maximize,
    Restore,
    Close,
    OpenFile,
    Folder,
    Remove,
    /// Clear the list (lines with a cross).
    ClearList,
    /// Play that folds into pause: `on` (0..1) is how far (0 play, 1 pause).
    PlayPause,
    // Menus and buttons.
    Link,
    Edit,
    Refresh,
    Gauge,
    Hash,
    Keyboard,
    Plus,
    // Sidebar: library views, categories, queues.
    NavAll,
    NavDown,
    NavDone,
    NavWaiting,
    NavQueue,
    CatArchive,
    CatDocument,
    CatMusic,
    CatProgram,
    CatVideo,
    CatImage,
    CatOther,
    /// A warning triangle.
    Warn,
    // A task group's menu: the row's own arrow, shut and open, and taking the group apart.
    ChevronRight,
    ChevronDown,
    Ungroup,
}

/// Draws `icon` centred on `c` inside a `size`-pixel box.
pub fn paint_icon(p: &Painter, c: Pos2, size: f32, icon: Icon, col: Color32) {
    paint_icon_anim(p, c, size, icon, col, 0.0, 0.0);
}

/// Like `paint_icon`, with each icon's own small motion: `hover` (0..1, e.g. the hover or focus
/// animation) drives a one-off gesture (the bin's lid lifts, the gear turns, the arrow leaves
/// the box) and `on` (0..1) a toggle's state. Nothing loops, so a still UI draws no frames.
/// Reduce motion keeps the icons still. Hovered end states land on whole pixels at the sizes
/// used, so resting icons stay crisp.
pub fn paint_icon_anim(p: &Painter, c: Pos2, size: f32, icon: Icon, col: Color32, hover: f32, on: f32) {
    let k = if anim::enabled() { anim::ease_out_cubic(hover.clamp(0.0, 1.0)) } else { 0.0 };
    let on = on.clamp(0.0, 1.0);
    let h = size / 2.0;
    let pt = |x: f32, y: f32| c + vec2(x * h, y * h);
    // Icon-space point (x, y) turned by `a` radians (clockwise on screen) around (px, py).
    let rot = |x: f32, y: f32, a: f32, px: f32, py: f32| {
        let (s, co) = a.sin_cos();
        let (dx, dy) = (x - px, y - py);
        pt(px + dx * co - dy * s, py + dx * s + dy * co)
    };
    // The set: 2 px lines with square ends, solid transport marks. Small sizes get a lighter
    // line so their insides stay open.
    let line = Stroke::new(if size < 13.0 { 1.6f32 } else { 2.0 }, col);
    let thin = Stroke::new(1.0f32, col);
    // A point on the set's 24-unit drawing grid.
    let g = |x: f32, y: f32| pt((x - 12.0) / 12.0, (y - 12.0) / 12.0);
    match icon {
        Icon::Play => {
            // Leans forward a little.
            let (s, dx) = (1.0 + 0.08 * k, 1.0 * k);
            let q = |x: f32, y: f32| g(12.0 + (x - 12.0) * s + dx, 12.0 + (y - 12.0) * s);
            p.add(Shape::convex_polygon(vec![q(7.0, 4.0), q(20.0, 12.0), q(7.0, 20.0)], col, Stroke::NONE));
        }
        Icon::PlayPause => {
            // The triangle's two halves slide into the two bars (and back).
            let t = if anim::enabled() { anim::ease_in_out(on) } else { on.round() };
            let lerp = |a: (f32, f32), b: (f32, f32)| g(a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
            let left = [((7.0, 4.0), (6.0, 4.0)), ((13.5, 8.0), (10.0, 4.0)), ((13.5, 16.0), (10.0, 20.0)), ((7.0, 20.0), (6.0, 20.0))];
            let right = [((13.5, 8.0), (14.0, 4.0)), ((20.0, 12.0), (18.0, 4.0)), ((20.0, 12.0), (18.0, 20.0)), ((13.5, 16.0), (14.0, 20.0))];
            p.add(Shape::convex_polygon(left.iter().map(|(a, b)| lerp(*a, *b)).collect(), col, Stroke::NONE));
            p.add(Shape::convex_polygon(right.iter().map(|(a, b)| lerp(*a, *b)).collect(), col, Stroke::NONE));
        }
        Icon::Pause => {
            // The bars step apart.
            let d = 1.0 * k;
            p.rect_filled(Rect::from_min_max(g(6.0 - d, 4.0), g(10.0 - d, 20.0)), 0.0, col);
            p.rect_filled(Rect::from_min_max(g(14.0 + d, 4.0), g(18.0 + d, 20.0)), 0.0, col);
        }
        Icon::Trash => {
            // The lid lifts and tips open from its left end.
            let (ly, a) = (-0.14 * k, -0.32 * k);
            let lid = |x: f32, y: f32| rot((x - 12.0) / 12.0, (y - 12.0) / 12.0 + ly, a, -0.75, -0.5 + ly);
            p.line_segment([lid(3.0, 6.0), lid(21.0, 6.0)], line);
            p.add(Shape::line(vec![lid(9.0, 6.0), lid(9.0, 3.0), lid(15.0, 3.0), lid(15.0, 6.0)], line));
            p.add(Shape::line(vec![g(6.0, 6.0), g(6.0, 21.0), g(18.0, 21.0), g(18.0, 6.0)], line));
            p.line_segment([g(10.0, 10.0), g(10.0, 17.0)], line);
            p.line_segment([g(14.0, 10.0), g(14.0, 17.0)], line);
        }
        Icon::DeleteFile => {
            // The cross turns a quarter, landing on itself.
            p.add(Shape::closed_line(vec![g(5.0, 3.0), g(14.0, 3.0), g(19.0, 8.0), g(19.0, 21.0), g(5.0, 21.0)], line));
            p.add(Shape::line(vec![g(14.0, 3.0), g(14.0, 8.0), g(19.0, 8.0)], line));
            let a = k * std::f32::consts::FRAC_PI_2;
            let at = |x: f32, y: f32| rot(x / 12.0, (y + 2.5) / 12.0, a, 0.0, 2.5 / 12.0);
            p.line_segment([at(-3.0, -3.0), at(3.0, 3.0)], line);
            p.line_segment([at(3.0, -3.0), at(-3.0, 3.0)], line);
        }
        Icon::QueuePlay | Icon::QueueStop => {
            // The list lines slide in; the play mark nudges forward, the stop mark settles.
            let dx = 1.4 * k;
            p.line_segment([g(3.0 + dx, 6.0), g(21.0, 6.0)], line);
            p.line_segment([g(3.0 + dx * 0.5, 12.0), g(12.0, 12.0)], line);
            p.line_segment([g(3.0, 18.0), g(12.0, 18.0)], line);
            if icon == Icon::QueuePlay {
                p.add(Shape::convex_polygon(vec![g(15.0 + dx, 11.0), g(22.0 + dx, 15.5), g(15.0 + dx, 20.0)], col, Stroke::NONE));
            } else {
                let sc = 1.0 - 0.12 * k;
                p.rect_filled(Rect::from_center_size(g(18.0, 15.5), vec2(0.6 * h * sc, 0.6 * h * sc)), 0.0, col);
            }
        }
        Icon::Calendar => {
            // The rings lift as if turning a page.
            let ry = -1.2 * k;
            p.rect_stroke(Rect::from_min_max(g(4.0, 5.0), g(20.0, 21.0)), 0.0, line, StrokeKind::Middle);
            p.line_segment([g(4.0, 10.0), g(20.0, 10.0)], line);
            p.line_segment([g(8.0, 2.0 + ry), g(8.0, 7.0 + ry)], line);
            p.line_segment([g(16.0, 2.0 + ry), g(16.0, 7.0 + ry)], line);
        }
        Icon::Gear => {
            // An eighth of a turn: lands on the same shape, so it can rest there.
            let turn = k * std::f32::consts::FRAC_PI_4;
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::FRAC_PI_4 + turn;
                let d = vec2(a.cos(), a.sin());
                p.line_segment([c + d * h * 0.5, c + d * h * 0.84], Stroke::new(h * 0.3, col));
            }
            p.circle_stroke(c, h * 0.5, line);
            p.circle_stroke(c, h * 0.17, line);
        }
        Icon::Panel => {
            // The details panel rises on hover; solid while it's open.
            let top = 13.0 - 1.6 * k;
            p.rect_stroke(Rect::from_min_max(g(3.0, 4.0), g(21.0, 20.0)), 0.0, line, StrokeKind::Middle);
            p.rect_filled(Rect::from_min_max(g(3.0, top), g(21.0, 20.0)), 0.0, col.gamma_multiply(0.6 + 0.4 * on));
        }
        Icon::Search => {
            // The lens leans in.
            let lc = g(10.5 - 0.5 * k, 10.5 - 0.5 * k);
            p.circle_stroke(lc, h * (6.5 + 0.8 * k) / 12.0, line);
            p.line_segment([g(15.5, 15.5), g(21.0 + 0.6 * k, 21.0 + 0.6 * k)], line);
        }
        Icon::Minimize => {
            p.line_segment([pt(-0.5, 0.2 * k), pt(0.5, 0.2 * k)], thin);
        }
        Icon::OpenFile => {
            // The arrow heads out of the box.
            let d = 0.12 * k;
            p.add(Shape::line(vec![pt(0.05, -0.7), pt(-0.7, -0.7), pt(-0.7, 0.7), pt(0.7, 0.7), pt(0.7, -0.05)], line));
            p.line_segment([pt(-0.1 + d, 0.1 - d), pt(0.72 + d, -0.72 - d)], line);
            p.add(Shape::line(vec![pt(0.2 + d, -0.74 - d), pt(0.74 + d, -0.74 - d), pt(0.74 + d, 0.2 - d)], line));
        }
        Icon::Folder => {
            // The tab lifts, opening the folder.
            let t = -1.6 * k;
            p.add(Shape::closed_line(
                vec![g(3.0, 5.0 + t), g(10.0, 5.0 + t), g(12.0, 8.0 + t * 0.5), g(21.0, 8.0), g(21.0, 19.0), g(3.0, 19.0)],
                line,
            ));
        }
        Icon::Remove | Icon::Close => {
            // A quarter turn, which lands on the same cross.
            let a = k * std::f32::consts::FRAC_PI_2;
            let s = if icon == Icon::Close { thin } else { line };
            p.line_segment([rot(-0.58, -0.58, a, 0.0, 0.0), rot(0.58, 0.58, a, 0.0, 0.0)], s);
            p.line_segment([rot(0.58, -0.58, a, 0.0, 0.0), rot(-0.58, 0.58, a, 0.0, 0.0)], s);
        }
        Icon::Link => {
            // Two chain links that ease apart on hover.
            let gap = 1.0 * k;
            // Two half links with rounded outer ends, joined by a bar.
            let link = |from: f32, outer: f32| {
                let r = 4.0;
                let dir = (outer - from).signum();
                let mut pts = vec![g(from, 7.0)];
                pts.extend((0..=10).map(|i| {
                    let t = i as f32 / 10.0 * std::f32::consts::PI;
                    g(outer - dir * r + dir * r * t.sin(), 12.0 - 5.0 * t.cos())
                }));
                pts.push(g(from, 17.0));
                p.add(Shape::line(pts, line));
            };
            link(10.0 - gap, 3.0 - gap);
            link(14.0 + gap, 21.0 + gap);
            p.line_segment([g(8.0, 12.0), g(16.0, 12.0)], line);
        }
        Icon::Edit => {
            // A pencil, tip at the bottom left; it tilts as if to write.
            let a = -0.25 * k;
            let r = |x: f32, y: f32| rot((x - 12.0) / 12.0, (y - 12.0) / 12.0, a, -0.66, 0.66);
            p.add(Shape::closed_line(vec![r(4.0, 20.0), r(4.0, 16.0), r(16.0, 4.0), r(20.0, 8.0), r(8.0, 20.0)], line));
            p.line_segment([r(13.0, 7.0), r(17.0, 11.0)], line);
        }
        Icon::Refresh => {
            // A circular arrow; it turns a little on hover.
            let turn = k * 0.6;
            let pts: Vec<Pos2> = (0..=20)
                .map(|i| {
                    let t = turn + 0.5 + i as f32 / 20.0 * 4.9;
                    pt(0.72 * t.cos(), 0.72 * t.sin())
                })
                .collect();
            let end = *pts.last().unwrap();
            p.add(Shape::line(pts, line));
            let t = turn + 0.5 + 4.9;
            let (tx, ty) = (-t.sin(), t.cos());
            let (nx, ny) = (t.cos(), t.sin());
            let s = h * 0.38;
            p.add(Shape::convex_polygon(
                vec![end + vec2(tx, ty) * s, end + vec2(nx, ny) * s * 0.75, end - vec2(nx, ny) * s * 0.75],
                col,
                Stroke::NONE,
            ));
        }
        Icon::Gauge => {
            // A dial; the needle swings on hover.
            let pts: Vec<Pos2> = (0..=20)
                .map(|i| {
                    let t = std::f32::consts::PI * (0.85 + 1.3 * i as f32 / 20.0);
                    pt(0.85 * t.cos(), 0.25 + 0.85 * t.sin())
                })
                .collect();
            p.add(Shape::line(pts, line));
            let na = std::f32::consts::PI * (1.3 + 0.35 * k);
            p.line_segment([pt(0.0, 0.25), pt(0.6 * na.cos(), 0.25 + 0.6 * na.sin())], line);
            p.circle_filled(pt(0.0, 0.25), h * 0.13, col);
        }
        Icon::Filter => {
            // The spout narrows a little on hover, as if pouring.
            let w = 2.0 - 0.7 * k;
            let pts = vec![g(3.0, 4.0), g(21.0, 4.0), g(12.0 + w, 12.0), g(12.0 + w, 20.0), g(12.0 - w, 20.0), g(12.0 - w, 12.0)];
            p.add(Shape::closed_line(pts, line));
        }
        Icon::Tag => {
            // Swings a little on hover, from its hole.
            let a = -0.15 * k;
            let r = |x: f32, y: f32| rot((x - 12.0) / 12.0, (y - 12.0) / 12.0, a, -0.46, -0.46);
            let pts = vec![r(3.0, 3.0), r(12.0, 3.0), r(21.0, 12.0), r(12.0, 21.0), r(3.0, 12.0)];
            p.add(Shape::closed_line(pts, line));
            p.add(Shape::convex_polygon(vec![r(6.5, 6.5), r(9.0, 6.5), r(9.0, 9.0), r(6.5, 9.0)], col, Stroke::NONE));
        }
        Icon::Info => {
            // The dot hops up a little on hover.
            p.circle_stroke(c, h * 0.9, line);
            p.circle_filled(pt(0.0, -0.42 - 0.12 * k), h * 0.12, col);
            p.line_segment([pt(0.0, -0.08), pt(0.0, 0.5)], line);
        }
        Icon::Hash => {
            // Leans a little further on hover.
            let a = 0.18 * k;
            let r = |x: f32, y: f32| rot(x, y, a, 0.0, 0.0);
            p.line_segment([r(-0.25, -0.85), r(-0.45, 0.85)], line);
            p.line_segment([r(0.42, -0.85), r(0.22, 0.85)], line);
            p.line_segment([r(-0.8, -0.3), r(0.82, -0.3)], line);
            p.line_segment([r(-0.88, 0.32), r(0.74, 0.32)], line);
        }
        Icon::Keyboard => {
            p.rect_stroke(Rect::from_min_max(g(2.0, 6.0), g(22.0, 18.0)), 0.0, line, StrokeKind::Middle);
            // The keys press in turn on hover.
            for (i, x) in [5.0f32, 9.0, 13.0, 17.0].iter().enumerate() {
                let d = (k * 4.0 - i as f32).clamp(0.0, 1.0);
                let press = (d * std::f32::consts::PI).sin() * 1.4;
                p.rect_filled(Rect::from_min_max(g(*x, 9.0 + press), g(x + 2.0, 11.0 + press)), 0.0, col);
            }
            p.line_segment([g(8.0, 15.0), g(16.0, 15.0)], line);
        }
        Icon::Plus => {
            // Turns a quarter on hover, like the Add button's.
            let a = k * std::f32::consts::FRAC_PI_2;
            p.line_segment([rot(-0.7, 0.0, a, 0.0, 0.0), rot(0.7, 0.0, a, 0.0, 0.0)], line);
            p.line_segment([rot(0.0, -0.7, a, 0.0, 0.0), rot(0.0, 0.7, a, 0.0, 0.0)], line);
        }
        Icon::NavAll => {
            // The rows of a list; the top one slides in a little.
            let dx = 0.1 * k;
            for (i, y) in [-0.6f32, 0.0, 0.6].iter().enumerate() {
                p.line_segment([pt(-0.8 + if i == 0 { dx } else { 0.0 }, *y), pt(0.8, *y)], line);
            }
        }
        Icon::NavDown => {
            // An arrow dropping into a tray; it dips on hover.
            let d = 0.14 * k;
            p.line_segment([pt(0.0, -0.85 + d), pt(0.0, 0.3 + d)], line);
            p.add(Shape::line(vec![pt(-0.42, -0.12 + d), pt(0.0, 0.3 + d), pt(0.42, -0.12 + d)], line));
            p.add(Shape::line(vec![pt(-0.85, 0.3), pt(-0.85, 0.82), pt(0.85, 0.82), pt(0.85, 0.3)], line));
        }
        Icon::NavDone => {
            // A ticked circle; the tick draws a little bolder on hover.
            p.circle_stroke(pt(0.0, 0.0), h * 0.82, line);
            p.add(Shape::line(vec![pt(-0.38, 0.02), pt(-0.1, 0.3), pt(0.42, -0.26)], Stroke::new(line.width + 0.4 * k, col)));
        }
        Icon::NavWaiting => {
            // An hourglass that tips a little on hover.
            let a = 0.35 * k;
            let r = |x: f32, y: f32| rot(x, y, a, 0.0, 0.0);
            p.line_segment([r(-0.6, -0.82), r(0.6, -0.82)], line);
            p.line_segment([r(-0.6, 0.82), r(0.6, 0.82)], line);
            p.add(Shape::line(vec![r(-0.45, -0.82), r(0.45, -0.82), r(0.0, 0.0), r(0.45, 0.82), r(-0.45, 0.82), r(0.0, 0.0), r(-0.45, -0.82)], line));
        }
        Icon::NavQueue => {
            // Rows waiting their turn, the last one led by a small arrow.
            let dx = 0.12 * k;
            p.line_segment([pt(-0.8, -0.6), pt(0.8, -0.6)], line);
            p.line_segment([pt(-0.8, 0.0), pt(0.8, 0.0)], line);
            p.line_segment([pt(-0.8, 0.6), pt(0.1, 0.6)], line);
            p.add(Shape::convex_polygon(vec![pt(0.35 + dx, 0.3), pt(0.85 + dx, 0.6), pt(0.35 + dx, 0.9)], col, Stroke::NONE));
        }
        Icon::CatArchive => {
            // A crate whose lid lifts.
            let l = -1.4 * k;
            p.rect_stroke(Rect::from_min_max(g(3.0, 4.0 + l), g(21.0, 9.0 + l)), 0.0, line, StrokeKind::Middle);
            p.add(Shape::line(vec![g(5.0, 9.0), g(5.0, 20.0), g(19.0, 20.0), g(19.0, 9.0)], line));
            p.line_segment([g(9.0, 13.0), g(15.0, 13.0)], line);
        }
        Icon::CatDocument => {
            // A page with lines; the folded corner lifts.
            let f = 1.0 * k;
            p.add(Shape::closed_line(vec![g(5.0, 3.0), g(14.0, 3.0), g(19.0, 8.0), g(19.0, 21.0), g(5.0, 21.0)], line));
            p.add(Shape::line(vec![g(14.0, 3.0), g(14.0 - f, 8.0 - f), g(19.0, 8.0)], line));
            p.line_segment([g(8.0, 13.0), g(16.0, 13.0)], line);
            p.line_segment([g(8.0, 17.0), g(16.0, 17.0)], line);
        }
        Icon::CatMusic => {
            // Two notes on a beam, their heads round like stations; they bob.
            let b = -1.2 * k;
            p.add(Shape::line(vec![g(9.0, 17.0 + b), g(9.0, 5.0 + b), g(19.0, 5.0 + b), g(19.0, 17.0 + b)], line));
            p.circle_filled(g(6.5, 17.0 + b), h * 0.27, col);
            p.circle_filled(g(16.5, 17.0 + b), h * 0.27, col);
        }
        Icon::CatProgram => {
            // A window; its title bar mark grows.
            p.rect_stroke(Rect::from_min_max(g(3.0, 4.0), g(21.0, 20.0)), 0.0, line, StrokeKind::Middle);
            p.line_segment([g(3.0, 9.0), g(21.0, 9.0)], line);
            p.rect_filled(Rect::from_min_max(g(6.0, 12.0), g(11.0 + 2.0 * k, 17.0)), 0.0, col);
        }
        Icon::CatVideo => {
            // A screen with a play mark that nudges forward.
            let d = 1.0 * k;
            p.rect_stroke(Rect::from_min_max(g(3.0, 5.0), g(21.0, 19.0)), 0.0, line, StrokeKind::Middle);
            p.add(Shape::convex_polygon(vec![g(9.5 + d, 8.5), g(16.0 + d, 12.0), g(9.5 + d, 15.5)], col, Stroke::NONE));
        }
        Icon::CatImage => {
            // A picture; the sun rises a little.
            let u = -1.0 * k;
            p.rect_stroke(Rect::from_min_max(g(3.0, 4.0), g(21.0, 20.0)), 0.0, line, StrokeKind::Middle);
            p.add(Shape::line(vec![g(3.0, 17.0), g(9.0, 11.0), g(14.0, 16.0), g(17.0, 13.0), g(21.0, 17.0)], line));
            p.rect_filled(Rect::from_min_max(g(14.5, 7.0 + u), g(17.5, 10.0 + u)), 0.0, col);
        }
        Icon::CatOther => {
            // A plain page; the corner folds.
            let f = 1.0 * k;
            p.add(Shape::closed_line(vec![g(5.0, 3.0), g(14.0, 3.0), g(19.0, 8.0), g(19.0, 21.0), g(5.0, 21.0)], line));
            p.add(Shape::line(vec![g(14.0, 3.0), g(14.0 - f, 8.0 - f), g(19.0, 8.0)], line));
        }
        Icon::Warn => {
            // A warning triangle; its mark hops a little.
            p.add(Shape::closed_line(vec![g(12.0, 3.0), g(22.0, 20.0), g(2.0, 20.0)], line));
            p.line_segment([g(12.0, 9.0 - k), g(12.0, 14.0 - k)], line);
            p.rect_filled(Rect::from_min_max(g(11.0, 16.0), g(13.0, 18.0)), 0.0, col);
        }
        Icon::ChevronRight => {
            let d = 1.0 * k;
            p.add(Shape::line(vec![g(9.0 + d, 5.0), g(16.0 + d, 12.0), g(9.0 + d, 19.0)], line));
        }
        Icon::ChevronDown => {
            let d = 1.0 * k;
            p.add(Shape::line(vec![g(5.0, 9.0 + d), g(12.0, 16.0 + d), g(19.0, 9.0 + d)], line));
        }
        Icon::Ungroup => {
            // Two squares that were one stack, set apart; they part a little further.
            let d = 1.0 * k;
            p.rect_stroke(Rect::from_min_max(g(3.0 - d, 3.0 - d), g(11.0 - d, 11.0 - d)), 0.0, line, StrokeKind::Middle);
            p.rect_stroke(Rect::from_min_max(g(13.0 + d, 13.0 + d), g(21.0 + d, 21.0 + d)), 0.0, line, StrokeKind::Middle);
        }
        Icon::ClearList => {
            // The list's lines; the cross turns a quarter, landing on itself.
            p.line_segment([pt(-0.9, -0.65), pt(0.9, -0.65)], line);
            p.line_segment([pt(-0.9, -0.05), pt(0.9, -0.05)], line);
            p.line_segment([pt(-0.9, 0.55), pt(0.0, 0.55)], line);
            let a = k * std::f32::consts::FRAC_PI_2;
            let (cx, cy, r) = (0.6, 0.55, 0.3);
            p.line_segment([rot(cx - r, cy - r, a, cx, cy), rot(cx + r, cy + r, a, cx, cy)], line);
            p.line_segment([rot(cx + r, cy - r, a, cx, cy), rot(cx - r, cy + r, a, cx, cy)], line);
        }
        Icon::Maximize => {
            let e = 0.5 + 0.1 * k;
            p.rect_stroke(Rect::from_min_max(pt(-e, -e), pt(e, e)), 1.0, thin, StrokeKind::Middle);
        }
        Icon::Restore => {
            // The two windows step apart.
            let d = 0.1 * k;
            p.rect_stroke(Rect::from_min_max(pt(-0.5 - d, -0.25 + d), pt(0.25 - d, 0.5 + d)), 1.0, thin, StrokeKind::Middle);
            p.add(Shape::line(
                vec![pt(-0.25 + d, -0.25 - d), pt(-0.25 + d, -0.5 - d), pt(0.5 + d, -0.5 - d), pt(0.5 + d, 0.25 - d), pt(0.25 + d, 0.25 - d)],
                thin,
            ));
        }
    }
}

/// Square icon button with animated hover/press, an optional "on" state and a tooltip.
pub fn icon_button(ui: &mut Ui, pal: &Palette, id: Id, icon: Icon, tip: &str, enabled: bool, on: bool) -> Response {
    icon_button_ex(ui, pal, id, icon, tip, enabled, on, 0.0)
}

/// `icon_button` with an extra gesture (0..1) played on its icon, e.g. the bin's lid bumping
/// as removed rows land in it.
#[allow(clippy::too_many_arguments)]
pub fn icon_button_ex(ui: &mut Ui, pal: &Palette, id: Id, icon: Icon, tip: &str, enabled: bool, on: bool, gesture: f32) -> Response {
    let (_, rect) = ui.allocate_space(vec2(34.0, 34.0));
    let resp = ui.interact(rect, id, if enabled { Sense::click() } else { Sense::hover() });
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, tip));
    let ctx = ui.ctx();
    let hover = anim::bool_anim(ctx, id.with("h"), enabled && resp.hovered(), 18.0);
    let press = anim::bool_anim(ctx, id.with("p"), enabled && resp.is_pointer_button_down_on(), 30.0);
    let en = anim::bool_anim(ctx, id.with("e"), enabled, 9.0);
    let onf = anim::bool_anim(ctx, id.with("on"), on, 12.0);
    let painter = ui.painter();
    let bg = rect.shrink(1.0 + press * 2.0);
    let fill = lerp_color(fade(pal.row_hover, hover * 1.6), pal.accent_soft, onf);
    if hover > 0.001 || onf > 0.001 {
        painter.rect_filled(bg, RADIUS, fill);
    }
    let col = lerp_color(lerp_color(pal.text_dim, pal.text, hover), pal.accent, onf);
    paint_icon_anim(painter, rect.center() - vec2(0.0, hover * 0.8), 16.0 - press * 1.5, icon, fade(col, mix(0.3, 1.0, en)), hover.max(gesture), onf);
    if resp.has_focus() {
        focus_ring(painter, rect.shrink(1.0), RADIUS, pal);
    }
    let resp = resp.on_hover_text(tip);
    if enabled {
        resp.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        resp
    }
}

/// Draws `text` with its left-top at `pos`. When the text changes, the old value rolls up and
/// out while the new one rolls in from below (a quarter second), like an odometer. Returns the
/// width of the current text.
pub fn rolling_text(painter: &Painter, ctx: &Context, id: Id, pos: Pos2, text: &str, font: FontId, color: Color32) -> f32 {
    let now = ctx.input(|i| i.time);
    let (prev, since) = ctx.data_mut(|d| {
        let st = d.get_temp_mut_or_insert_with(id, || (text.to_string(), String::new(), f64::NEG_INFINITY));
        if st.0 != text {
            st.1 = std::mem::replace(&mut st.0, text.to_string());
            st.2 = now;
        }
        (st.1.clone(), st.2)
    });
    let galley = painter.layout_no_wrap(text.to_string(), font.clone(), color);
    let (w, h) = (galley.size().x, galley.size().y);
    let t = if anim::enabled() { ((now - since) / 0.25).clamp(0.0, 1.0) as f32 } else { 1.0 };
    if t >= 1.0 {
        painter.galley(pos, galley, color);
        return w;
    }
    let e = anim::ease_out_cubic(t);
    let old = painter.layout_no_wrap(prev, font, color);
    let line = Rect::from_min_size(pos - vec2(2.0, 0.0), vec2(w.max(old.size().x) + 4.0, h));
    let clip = painter.with_clip_rect(line.intersect(painter.clip_rect()));
    clip.galley(pos - vec2(0.0, h * e), old, fade(color, 1.0 - e));
    clip.galley(pos + vec2(0.0, h * (1.0 - e)), galley, fade(color, e));
    ctx.request_repaint();
    w
}

#[cfg(test)]
mod logo_tests {
    use super::{drop_turn, logo_image, DROP_PERIOD, DROP_REST};

    #[test]
    fn a_download_s_logo_finishes_its_drop_and_then_rests() {
        // Idle: nothing moves.
        assert_eq!(drop_turn(None, 10.0, false), (None, 0.0));
        // Starting: just before the arrow drops.
        let (start, u) = drop_turn(None, 10.0, true);
        assert!(start.is_some() && u < DROP_REST && u > DROP_REST - 0.1);
        // Stopping in the middle of a drop finishes it; at the next rest it is over.
        let mid = start.unwrap() + 0.8 * DROP_PERIOD;
        assert_eq!(drop_turn(start, mid, false).0, start);
        assert_eq!(drop_turn(start, start.unwrap() + 1.1 * DROP_PERIOD, false), (None, 0.0));
    }

    fn biggest_change(a: &egui::ColorImage, b: &egui::ColorImage) -> u8 {
        let channels = |c: &egui::Color32| c.to_array();
        a.pixels.iter().zip(&b.pixels).flat_map(|(a, b)| channels(a).into_iter().zip(channels(b)).map(|(a, b)| a.abs_diff(b))).max().unwrap_or(0)
    }

    #[test]
    fn the_logo_starts_moving_from_exactly_how_it_rests() {
        // Any time in the loop: the first moving frame must look like the still one.
        for step in 0..40 {
            let time = step as f64 * 0.137;
            let still = logo_image(78, time, 0.0, (0.0, 0.0));
            assert!(biggest_change(&still, &logo_image(78, time, 0.002, (0.0, 0.0))) <= 2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{error_kind, named_slider, number_field, signal_span, swap_alpha, Change, Palette};

    #[test]
    fn a_change_keeps_the_old_value_until_it_is_over() {
        let mut c = Change { key: 1, value: "a", old: None, t: 1.0 };
        // Newer, not different: nothing to fade.
        c.advance(1, "a2", 0.5);
        assert_eq!((c.value, c.old, c.t), ("a2", None, 1.0));
        // Different: the old one stays for the length of the change.
        c.advance(2, "b", 0.25);
        assert_eq!((c.value, c.old, c.t), ("b", Some("a2"), 0.25));
        c.advance(2, "b", 0.75);
        assert_eq!((c.old, c.t), (None, 1.0));
        // Words leave before the new ones come.
        assert_eq!(swap_alpha(0.0), (1.0, 0.0));
        assert_eq!(swap_alpha(0.5), (0.0, 0.0));
        assert_eq!(swap_alpha(1.0), (0.0, 1.0));
    }
    use crate::model::ThemeId;
    use eframe::egui::{self, pos2, Color32, Event, Modifiers, PointerButton, Pos2, Rect};

    #[test]
    fn connecting_signal_never_jumps() {
        // Two turns at 60 fps (1.8 s each), on a short list bar and a long details bar.
        for cap in [0.3_f32, 0.08] {
            let (mut head, mut tail, _) = signal_span(0.0, cap);
            for step in 1..=216 {
                let (h, t, _) = signal_span((step % 108) as f32 / 108.0, cap);
                let length = (h - t).abs();
                assert!(length <= cap + 1e-4, "tail too long at step {step}: {length}");
                assert!((h - head).abs() < 0.08, "head jumps at step {step}: {head} to {h}");
                assert!((length - (head - tail).abs()).abs() < 0.08, "tail jumps at step {step}");
                (head, tail) = (h, t);
            }
            for u in [0.0, 0.5] {
                let (h, t, _) = signal_span(u, cap);
                assert!((h - t).abs() < 1e-4, "a tail is left at a station at u = {u}");
            }
        }
    }

    fn frame(ctx: &egui::Context, events: Vec<Event>, ui: impl FnMut(&mut egui::Ui)) {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_max(Pos2::ZERO, pos2(600.0, 200.0))),
            events,
            ..Default::default()
        };
        let mut ui = ui;
        let _ = ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |u| ui(u));
        });
    }

    fn press(pos: Pos2, pressed: bool) -> Vec<Event> {
        vec![Event::PointerMoved(pos), Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }]
    }

    #[test]
    fn a_click_on_a_painted_stop_picks_that_value() {
        let ctx = egui::Context::default();
        let pal = Palette::for_theme(ThemeId::Graphite, Color32::BLUE, true);
        let mut value = 1u32;
        let mut rect = Rect::NOTHING;
        let draw = |events: Vec<Event>, value: &mut u32, rect: &mut Rect| {
            frame(&ctx, events, |ui| {
                ui.horizontal(|ui| *rect = named_slider(ui, &pal, value, 1..=10, "test", |s| s, |d| d).rect);
            });
        };
        draw(Vec::new(), &mut value, &mut rect);
        // Where `paint_slider` draws the stop for 7: one inset in from each end.
        let (width, height) = (ctx.style().spacing.slider_width, ctx.style().spacing.interact_size.y);
        let inset = height / 2.5;
        let at = pos2(rect.left() + inset + 6.0 / 9.0 * (width - 2.0 * inset), rect.center().y);
        draw(press(at, true), &mut value, &mut rect);
        draw(press(at, false), &mut value, &mut rect);
        assert_eq!(value, 7);
    }

    #[test]
    fn the_widget_after_a_number_field_clears_its_plus_cell() {
        let ctx = egui::Context::default();
        let pal = Palette::for_theme(ThemeId::Graphite, Color32::BLUE, true);
        let mut value = 5u32;
        let (mut start, mut next) = (0.0, 0.0);
        frame(&ctx, Vec::new(), |ui| {
            ui.horizontal(|ui| {
                start = ui.cursor().left();
                number_field(ui, &pal, &mut value, 0..=9, 1.0, 48.0, "test", |d| d);
                next = ui.label("to").rect.left();
            });
        });
        assert!(next >= start + 48.0 + 2.0 * 28.0, "next widget at {next}, field starts at {start}");
    }

    #[test]
    fn what_the_video_engine_says_has_a_translation() {
        for (raw, key) in [
            ("this video is private", "err.vid_private"),
            ("this video needs you to sign in (age check or members only)", "err.vid_signin"),
            ("this site can't download live streams yet", "err.vid_live"),
            ("no video was found on this page", "err.vid_none"),
            ("video downloads are off; turn them on in Settings → Video", "err.vid_off"),
            ("a video is using it; try again when that finishes", "vid.busy"),
        ] {
            assert_eq!(error_kind(raw), Some(key), "{raw}");
        }
    }
}

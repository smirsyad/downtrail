//! Custom animated widgets and painters.

use super::anim::{self, fade, lerp_color, mix};
use super::theme::Palette;
use crate::engine::HISTORY_LEN;
use crate::model::Segment;
use crate::util;
use egui::epaint::Mesh;
use egui::text::{LayoutJob, TextWrapping};
use egui::{
    pos2, vec2, Align2, Color32, Context, CursorIcon, FontId, Id, Painter, Pos2, Rect, Response,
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
    let mut job =
        LayoutJob::single_section(text.to_owned(), TextFormat::simple(FontId::proportional(size), color));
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

/// Width of a slider handle against its height (see `theme::apply`): upright, so it reads as a
/// grip to drag and not as a box to tick.
pub const SLIDER_HANDLE_ASPECT: f32 = 0.55;

/// A solid upright handle painted over egui's own, whose pale fill and white outline read as an
/// empty checkbox. Placed as egui places a rectangular handle on a horizontal slider.
fn slider_handle(ui: &Ui, s: &Response, value: f64, min: f64, max: f64) {
    // The accent is the visuals' link colour (see `theme::apply`).
    let (accent, text) = (ui.visuals().hyperlink_color, ui.visuals().text_color());
    let half_h = s.rect.height() / 2.5;
    let half_w = half_h * SLIDER_HANDLE_ASPECT;
    let t = ((value - min) / (max - min)).clamp(0.0, 1.0) as f32;
    let x = egui::lerp(s.rect.left() + half_w..=s.rect.right() - half_w, t);
    let c = pos2(x, s.rect.center().y);
    let hover = anim::bool_anim(ui.ctx(), s.id.with("handle"), s.hovered() || s.dragged(), 16.0);
    let p = ui.painter();
    // A little larger than egui's, to cover its outline; it grows a touch under the pointer.
    let handle = Rect::from_center_size(c, 2.0 * vec2(half_w + 1.0 + 0.5 * hover, half_h + 1.5 + 0.5 * hover));
    p.rect_filled(handle, 3.5, lerp_color(accent, text, 0.2 * hover));
    if s.has_focus() {
        p.rect_stroke(handle.expand(3.0), 6.0, Stroke::new(1.5f32, accent), StrokeKind::Middle);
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
    value: &mut N,
    range: std::ops::RangeInclusive<N>,
    name: &str,
    slider: impl FnOnce(egui::Slider) -> egui::Slider,
    number: impl FnOnce(egui::DragValue) -> egui::DragValue,
) -> Response {
    let s = ui.add(slider(egui::Slider::new(value, range.clone()).show_value(false)));
    let s = named(s, name);
    slider_handle(ui, &s, value.to_f64(), range.start().to_f64(), range.end().to_f64());
    let v = ui.add(number(egui::DragValue::new(value).range(range)));
    let v = named(v, name);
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
    text_width(ui, text, &FontId::proportional(13.0)) + 26.0 + if icon.is_some() { 20.0 } else { 0.0 }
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
    text_width(ui, text, &FontId::proportional(14.0)) + 30.0 + if icon.is_some() { 22.0 } else { 0.0 }
}

fn text_width(ui: &Ui, text: &str, font: &FontId) -> f32 {
    ui.fonts(|f| f.layout_no_wrap(text.to_owned(), font.clone(), Color32::WHITE).size().x)
}

#[allow(clippy::too_many_arguments)]
fn button_sized(ui: &mut Ui, pal: &Palette, icon: Option<Icon>, text: &str, kind: Kind, enabled: bool, height: f32, font_size: f32) -> Response {
    let font = FontId::proportional(font_size);
    let width = text_width(ui, text, &font);
    let small = height < 34.0;
    let icon_w: f32 = if small { 20.0 } else { 22.0 };
    let pad = if small { 26.0 } else { 30.0 };
    // No text: a square button with just the icon (see `icon_square_button`).
    let square = text.is_empty() && icon.is_some();
    let size = if square { vec2(height, height) } else { vec2(width + pad + if icon.is_some() { icon_w } else { 0.0 }, height) };
    let (rect, resp) =
        ui.allocate_exact_size(size, if enabled { Sense::click() } else { Sense::hover() });
    // Screen readers (Narrator, NVDA) get the button's name.
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, text));
    let ctx = ui.ctx();
    let hover = anim::bool_anim(ctx, resp.id.with("h"), enabled && resp.hovered(), 16.0);
    let press = anim::bool_anim(ctx, resp.id.with("p"), enabled && resp.is_pointer_button_down_on(), 30.0);
    let en = anim::bool_anim(ctx, resp.id.with("e"), enabled, 9.0);
    let alpha = mix(0.4, 1.0, en);
    let r = rect.shrink(press * 1.5);

    let (base, hov, txt, stroke) = match kind {
        Kind::Primary => (pal.accent_fill, pal.accent_fill_hover(), pal.on_accent, None),
        Kind::Danger => {
            let fill = super::theme::fill_under(pal.danger, Color32::WHITE);
            (fill, super::theme::fill_hover(fill, Color32::WHITE), Color32::WHITE, None)
        }
        Kind::Secondary => (
            pal.surface2,
            lerp_color(pal.surface2, pal.accent, 0.16),
            pal.text,
            Some(pal.border),
        ),
        Kind::Ghost => (
            Color32::TRANSPARENT,
            pal.row_hover,
            lerp_color(pal.text_dim, pal.text, hover),
            None,
        ),
    };
    let painter = ui.painter();
    painter.rect_filled(r, 8.0, fade(lerp_color(base, hov, hover), alpha));
    if resp.has_focus() {
        focus_ring(painter, r, 8.0, pal);
    }
    if let Some(s) = stroke {
        painter.rect_stroke(
            r,
            8.0,
            Stroke::new(1.0f32, fade(lerp_color(s, pal.accent, hover * 0.6), alpha)),
            StrokeKind::Inside,
        );
    }
    let col = fade(txt, alpha);
    let text_c = r.center() + vec2(if icon.is_some() { icon_w / 2.0 } else { 0.0 }, text_center_dy(ui.ctx(), font_size));
    if let Some(icon) = icon {
        let ic = if square { r.center() } else { pos2(text_c.x - width / 2.0 - icon_w / 2.0 - 1.0, r.center().y) };
        paint_icon_anim(painter, ic, font_size * press_pop(ui.ctx(), &resp), icon, col, hover, 0.0);
    }
    if !square {
        painter.text(text_c, Align2::CENTER_CENTER, text, font, col);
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

/// Animated on/off switch.
pub fn toggle(ui: &mut Ui, pal: &Palette, on: &mut bool) -> Response {
    let (rect, mut resp) = ui.allocate_exact_size(vec2(40.0, 22.0), Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let ctx = ui.ctx();
    let t = anim::bool_anim(ctx, resp.id.with("t"), *on, 14.0);
    let hover = anim::bool_anim(ctx, resp.id.with("h"), resp.hovered(), 16.0);
    let painter = ui.painter();
    let off = lerp_color(pal.track, pal.text_faint, 0.45);
    painter.rect_filled(rect, 6.0, lerp_color(off, pal.accent, t));
    if resp.has_focus() {
        focus_ring(&painter, rect, 6.0, pal);
    }
    let x = mix(rect.left() + 11.0, rect.right() - 11.0, anim::ease_in_out(t));
    let c = pos2(x, rect.center().y);
    let r = 8.0 + hover * 0.8;
    let knob = Rect::from_center_size(c, vec2(2.0 * r, 2.0 * r));
    painter.rect_filled(knob.translate(vec2(0.0, 1.0)), 4.0, Color32::from_black_alpha(50));
    painter.rect_filled(knob, 4.0, Color32::WHITE);
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

/// Rounded-square counterpart of `circle_filled`: side `2r`, corners about 28% of the side.
pub fn dot(painter: &Painter, center: Pos2, r: f32, color: Color32) {
    painter.rect_filled(Rect::from_center_size(center, vec2(2.0 * r, 2.0 * r)), r * 0.56, color);
}

/// Rounded-square counterpart of `circle_stroke`.
pub fn dot_stroke(painter: &Painter, center: Pos2, r: f32, stroke: Stroke) {
    painter.rect_stroke(Rect::from_center_size(center, vec2(2.0 * r, 2.0 * r)), r * 0.56, stroke, StrokeKind::Middle);
}

/// Segmented control with a sliding highlight. Returns true when the selection changed.
pub fn segmented(ui: &mut Ui, pal: &Palette, id: Id, options: &[&str], selected: &mut usize, width: f32) -> bool {
    segmented_with(ui, pal, id, options, None, selected, width)
}

/// `segmented` with a drawn icon before each label (it reacts to hover like the sidebar's).
pub fn segmented_icons(ui: &mut Ui, pal: &Palette, id: Id, options: &[&str], icons: &[Icon], selected: &mut usize, width: f32) -> bool {
    segmented_with(ui, pal, id, options, Some(icons), selected, width)
}

fn segmented_with(ui: &mut Ui, pal: &Palette, id: Id, options: &[&str], icons: Option<&[Icon]>, selected: &mut usize, width: f32) -> bool {
    let h = 34.0;
    let (rect, _) = ui.allocate_exact_size(vec2(width, h), Sense::hover());
    let n = options.len().max(1);
    let font = FontId::proportional(14.0);
    let text_w: Vec<f32> = options.iter().map(|o| text_width(ui, o, &font)).collect();
    // With icons (the Settings tabs): each segment as wide as its label, the room left over
    // shared evenly, so a long label ("Appearance", "Darstellung") isn't squeezed by short ones.
    // When even that doesn't fit, the icons go and the labels stay whole.
    const PAD: f32 = 20.0;
    const ICON: f32 = 21.0;
    let with_icons = icons.is_some_and(|_| text_w.iter().map(|w| w + ICON + PAD).sum::<f32>() <= width);
    let natural: Vec<f32> = text_w.iter().map(|w| w + PAD + if with_icons { ICON } else { 0.0 }).collect();
    let widths: Vec<f32> = if icons.is_some() {
        let spare = ((width - natural.iter().sum::<f32>()) / n as f32).max(0.0);
        let total: f32 = natural.iter().map(|w| w + spare).sum();
        // Still too wide: scale every segment down to fit.
        let k = (width / total).min(1.0);
        natural.iter().map(|w| (w + spare) * k).collect()
    } else {
        vec![width / n as f32; n]
    };
    let lefts: Vec<f32> = widths.iter().scan(rect.left(), |x, w| {
        let l = *x;
        *x += w;
        Some(l)
    }).collect();
    let pos = anim::smooth(ui.ctx(), id.with("pos"), *selected as f32, 14.0);
    // The indicator slides between segments of different widths.
    let (a, b) = (pos.floor().clamp(0.0, (n - 1) as f32) as usize, pos.ceil().clamp(0.0, (n - 1) as f32) as usize);
    let f = pos - pos.floor();
    let ind_l = mix(lefts[a], lefts[b], f);
    let ind_w = mix(widths[a], widths[b], f);
    let painter = ui.painter();
    painter.rect_filled(rect, 9.0, pal.input);
    painter.rect_stroke(rect, 9.0, Stroke::new(1.0f32, pal.border), StrokeKind::Inside);
    let ind = Rect::from_min_size(pos2(ind_l, rect.top()), vec2(ind_w, h)).shrink(3.0);
    painter.rect_filled(ind, 7.0, pal.accent_fill);
    let mut changed = false;
    for (i, opt) in options.iter().enumerate() {
        let r = Rect::from_min_size(pos2(lefts[i], rect.top()), vec2(widths[i], h));
        let resp = ui.interact(r, id.with(i), Sense::click());
        let is_sel = *selected == i;
        resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, is_sel, *opt));
        if resp.has_focus() {
            focus_ring(ui.painter(), r.shrink(2.0), 7.0, pal);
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
        match icons.and_then(|ics| ics.get(i)).filter(|_| with_icons) {
            Some(&icon) => {
                // Icon and label centred together; the label on the cap-height centre line.
                let total = 14.0 + 7.0 + text_w[i];
                let x0 = r.center().x - total / 2.0;
                paint_icon_anim(&p, pos2(x0 + 7.0, r.center().y), 14.0, icon, col, hover, 0.0);
                p.text(pos2(x0 + 21.0, r.center().y + dy), Align2::LEFT_CENTER, opt, font.clone(), col);
            }
            None => {
                p.text(r.center() + vec2(0.0, dy), Align2::CENTER_CENTER, opt, font.clone(), col);
            }
        }
    }
    changed
}

/// Pill-shaped toggle chip.
pub fn chip(ui: &mut Ui, pal: &Palette, id: Id, text: &str, selected: bool) -> Response {
    let font = FontId::proportional(12.0);
    let w = ui.painter().layout_no_wrap(text.to_owned(), font.clone(), pal.text).size().x + 24.0;
    let (rect, _) = ui.allocate_exact_size(vec2(w.max(44.0), 28.0), Sense::hover());
    let resp = ui.interact(rect, id, Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, selected, text));
    let ctx = ui.ctx();
    let s = anim::bool_anim(ctx, id.with("s"), selected, 14.0);
    let h = anim::bool_anim(ctx, id.with("h"), resp.hovered(), 16.0);
    let painter = ui.painter();
    let fill = lerp_color(lerp_color(pal.surface2, pal.row_hover, h), pal.accent_fill, s);
    painter.rect_filled(rect, 7.0, fill);
    if resp.has_focus() {
        focus_ring(&painter, rect, 7.0, pal);
    }
    painter.rect_stroke(
        rect,
        7.0,
        Stroke::new(1.0f32, lerp_color(pal.border, pal.accent, s.max(h * 0.5))),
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
/// Keeps `target` stars going. Used behind the top bar's logo while downloading, and by the
/// About logo's easter egg; both fade the painter out and then clear `stars` to end it.
#[allow(clippy::too_many_arguments)]
pub fn warp_stars(ctx: &Context, p: &Painter, field: Rect, vp: Pos2, stars: &mut Vec<Star>, seed: &mut u64, target: usize, warp: f32, source: f32) {
    if target == 0 && stars.is_empty() {
        return;
    }
    let moving = anim::enabled();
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
        let mut d = d0;
        if moving {
            // Faster further out, like perspective, and faster the nearer the star; at least
            // a slow drift.
            d += (0.12 + 1.6 * warp) * dt * (0.25 + d) * size * (0.35 + 1.3 * z);
        }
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
        let len = if moving { (2.0 + 26.0 * warp) * (d + 0.15) * size * (0.35 + 1.15 * z) } else { 0.0 };
        let tail = head - dir * len;
        // Violet at the source to cyan where the flight ends.
        let x = ((head.x - field.left()) / (vp.x - field.left() + reach)).clamp(0.0, 1.0);
        let col = lerp_color(brand_palette(0.15 + 0.75 * x), haze, 0.45 * (1.0 - z));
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
    if moving && !stars.is_empty() {
        anim::request_live_frame(ctx);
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
    p.rect_filled(rect.translate(vec2(0.0, 2.0)), 5.0, lerp_color(pal.border, pal.bg, 0.25));
    p.rect_filled(rect, 5.0, pal.surface2);
    p.rect_stroke(rect, 5.0, Stroke::new(1.0f32, pal.border), StrokeKind::Inside);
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

const PILL_R: f32 = 8.0;

/// The width `pill_select` takes: sized for its longest option, so it doesn't jump as the
/// choice changes.
pub fn pill_select_width(ui: &Ui, label: &str, options: &[&str]) -> f32 {
    let value_w = options.iter().map(|o| text_width(ui, o, &FontId::proportional(13.0))).fold(0.0, f32::max);
    12.0 + text_width(ui, label, &FontId::proportional(12.5)) + 7.0 + value_w + 30.0
}

/// A compact dropdown: "Label  Value ⌄" in one pill, tinted while set to anything but its first
/// option ("Any"). The chevron turns over while the list is open. True when the choice changed.
pub fn pill_select(ui: &mut Ui, pal: &Palette, id: Id, label: &str, options: &[&str], selected: &mut u8) -> bool {
    let w = pill_select_width(ui, label, options);
    let (rect, resp) = ui.allocate_exact_size(vec2(w, PILL_H), Sense::click());
    let cur = options.get(*selected as usize).or(options.first()).copied().unwrap_or("");
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::ComboBox, true, format!("{label}: {cur}")));
    let popup = id.with("popup");
    if resp.clicked() {
        ui.memory_mut(|m| m.toggle_popup(popup));
    }
    let open = ui.memory(|m| m.is_popup_open(popup));
    let ctx = ui.ctx();
    let h = anim::bool_anim(ctx, id.with("h"), resp.hovered() || open, 16.0);
    let set = anim::bool_anim(ctx, id.with("s"), *selected != 0, 12.0);
    let o = anim::ease_in_out(anim::bool_anim(ctx, id.with("o"), open, 16.0));
    let p = ui.painter();
    p.rect_filled(rect, PILL_R, lerp_color(lerp_color(pal.input, pal.row_hover, h), pal.accent_soft, set));
    let edge = lerp_color(lerp_color(pal.border, pal.accent, h * 0.45), pal.accent, (set * 0.7).max(o));
    p.rect_stroke(rect, PILL_R, Stroke::new(1.0f32, edge), StrokeKind::Inside);
    if resp.has_focus() {
        focus_ring(p, rect, PILL_R, pal);
    }
    let lf = FontId::proportional(12.5);
    let label_w = text_width(ui, label, &lf);
    let x = rect.left() + 12.0;
    p.text(pos2(x, rect.center().y + text_center_dy(ctx, 12.5)), Align2::LEFT_CENTER, label, lf, pal.text_dim);
    p.text(
        pos2(x + label_w + 7.0, rect.center().y + text_center_dy(ctx, 13.0)),
        Align2::LEFT_CENTER,
        cur,
        FontId::proportional(13.0),
        lerp_color(pal.text, pal.accent, set),
    );
    // Chevron: points down, turns to point up while open.
    let c = pos2(rect.right() - 14.0, rect.center().y);
    let s = 1.0 - 2.0 * o;
    let col = lerp_color(pal.text_faint, pal.text, h.max(set * 0.6));
    p.add(egui::Shape::line(
        vec![pos2(c.x - 3.5, c.y - 1.8 * s), pos2(c.x, c.y + 1.8 * s), pos2(c.x + 3.5, c.y - 1.8 * s)],
        Stroke::new(1.4f32, col),
    ));
    let mut changed = false;
    #[allow(deprecated)]
    egui::popup_below_widget(ui, popup, &resp, egui::PopupCloseBehavior::CloseOnClick, |ui| {
        ui.set_min_width(w - 12.0);
        for (i, o) in options.iter().enumerate() {
            if ui.selectable_label(*selected as usize == i, *o).clicked() && *selected as usize != i {
                *selected = i as u8;
                changed = true;
            }
        }
    });
    resp.on_hover_cursor(CursorIcon::PointingHand);
    changed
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
        p.circle_filled(c, 8.0, fade(pal.row_hover, xh));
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

/// Horizontal gradient band: transparent -> color -> transparent.
pub fn h_band(painter: &Painter, rect: Rect, color: Color32) {
    let mut mesh = Mesh::default();
    let c = rect.center().x;
    for (x, col) in [(rect.left(), Color32::TRANSPARENT), (c, color), (rect.right(), Color32::TRANSPARENT)] {
        mesh.colored_vertex(pos2(x, rect.top()), col);
        mesh.colored_vertex(pos2(x, rect.bottom()), col);
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 3, 2);
    mesh.add_triangle(2, 3, 4);
    mesh.add_triangle(3, 5, 4);
    painter.add(Shape::mesh(mesh));
}

/// Progress bar with smoothed fill, a moving shimmer while active and an
/// indeterminate sweep when the total size is unknown.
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
) {
    let rad = (rect.height() / 2.0).min(2.0);
    painter.rect_filled(rect, rad, fade(track, alpha));
    match frac {
        Some(f) => {
            let f = anim::smooth_live(ctx, id, f.clamp(0.0, 1.0), 5.0);
            if f <= 0.0005 {
                return;
            }
            let w = (rect.width() * f).max(rect.height());
            let fill = Rect::from_min_size(rect.min, vec2(w, rect.height()));
            painter.rect_filled(fill, rad, fade(color, alpha));
            if active && anim::enabled() {
                let period = 1.8;
                let phase = ((time % period) / period) as f32;
                let band = 50.0;
                let x = fill.left() - band + (fill.width() + band) * phase;
                // Kept off the rounded ends, so the shine never squares off the corners.
                let clip = painter.with_clip_rect(fill.shrink2(vec2(rad, 0.0)).intersect(painter.clip_rect()));
                h_band(
                    &clip,
                    Rect::from_min_max(pos2(x, fill.top()), pos2(x + band, fill.bottom())),
                    fade(Color32::from_white_alpha(110), alpha),
                );
            }
        }
        None => {
            if active {
                let t = ((time * 0.7) % 1.0) as f32;
                let p = anim::ease_in_out(if t < 0.5 { t * 2.0 } else { 2.0 - t * 2.0 });
                let w = rect.width() * 0.3;
                let x = rect.left() + (rect.width() - w) * p;
                painter.rect_filled(
                    Rect::from_min_size(pos2(x, rect.top()), vec2(w, rect.height())),
                    rad,
                    fade(color, alpha),
                );
            }
        }
    }
}

/// Visualises every connection's byte range and how much of it is done.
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
    painter.rect_filled(rect, 4.0, pal.track);
    let Some(total) = total.filter(|t| *t > 0) else {
        paint_progress(painter, ctx, id, rect, None, pal.accent, pal.track, active, time, 1.0);
        return;
    };
    let mut segs = segments.to_vec();
    segs.sort_by_key(|s| s.start);
    let clip = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
    let to_x = |b: u64| rect.left() + rect.width() * (b.min(total) as f64 / total as f64) as f32;
    for (i, s) in segs.iter().enumerate() {
        let x0 = to_x(s.start);
        let x1 = to_x(s.end);
        let len = s.end.saturating_sub(s.start).max(1);
        let target = (s.downloaded as f64 / len as f64).min(1.0) as f32;
        let f = anim::smooth_live(ctx, id.with(s.start), target, 6.0);
        // The accent, like everything that is downloading; neighbours alternate a touch lighter.
        let col = lerp_color(pal.accent, Color32::WHITE, if i % 2 == 0 { 0.0 } else { 0.14 });
        let fill = Rect::from_min_max(pos2(x0, rect.top()), pos2(x0 + (x1 - x0) * f, rect.bottom()));
        clip.rect_filled(fill, 0.0, col);
        // A part that just finished flashes once.
        let done_at = ctx.data_mut(|d| {
            let st = d.get_temp_mut_or_insert_with(id.with(("seg_done", s.start)), || (s.is_done(), f64::NEG_INFINITY));
            if s.is_done() && !st.0 {
                st.1 = time;
            }
            st.0 = s.is_done();
            st.1
        });
        let flash = 1.0 - ((time - done_at) / 0.6).clamp(0.0, 1.0) as f32;
        if flash > 0.0 && anim::enabled() {
            clip.rect_filled(fill, 0.0, fade(Color32::WHITE, 0.55 * flash));
            ctx.request_repaint();
        }
        if active && !s.is_done() && f > 0.0 {
            let pulse = 0.5 + 0.5 * ((time * 5.0 + i as f64 * 0.7).sin() as f32);
            clip.rect_filled(
                Rect::from_min_max(pos2(fill.right() - 2.0, rect.top()), pos2(fill.right() + 1.0, rect.bottom())),
                0.0,
                fade(Color32::WHITE, 0.35 + 0.55 * pulse),
            );
        }
        if i > 0 {
            clip.vline(x0, rect.y_range(), Stroke::new(1.5f32, pal.surface));
        }
    }
    painter.rect_stroke(rect, 4.0, Stroke::new(1.0f32, pal.border), StrokeKind::Outside);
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
    let now = ctx.input(|i| i.time);
    // The bobbing is a hint, then the arrow rests: as long as it moves, the window is redrawn
    // at the full rate. It moves again under the pointer.
    let key = id.with("bob");
    let pass = ctx.cumulative_pass_nr();
    // Not drawn on this pass or the one before: the arrow has just appeared.
    let mut until = match ctx.data(|d| d.get_temp::<(u64, f64)>(key)) {
        Some((seen, until)) if seen + 1 >= pass => until,
        _ => now + BOB_SECONDS,
    };
    let moving = anim::enabled() && now < until;
    let amp = anim::smooth(&ctx, key.with("amp"), if moving { 1.0 } else { 0.0 }, 6.0);
    let bob = if anim::enabled() { ((now * 2.4).sin() as f32) * 1.5 * amp } else { 0.0 };
    let c = pos2(view.left() + band_w / 2.0, arrow_y + bob * more_down);
    // Outside the view the arrow must not be clipped to it.
    let painter = ui.painter().clone();
    let r = ui.interact(Rect::from_center_size(c, vec2(26.0, 26.0)), id.with("btn"), Sense::click());
    let r = named(r, crate::i18n::tr("set.more_below"));
    let hover = anim::bool_anim(&ctx, r.id.with("h"), r.hovered(), 16.0);
    painter.circle_filled(c, 11.0, fade(lerp_color(pal.surface2, pal.accent, 0.18 + 0.22 * hover), more_down));
    painter.circle_stroke(c, 11.0, Stroke::new(1.0f32, fade(pal.border, more_down)));
    if r.has_focus() {
        focus_ring(&painter, Rect::from_center_size(c, vec2(22.0, 22.0)), 11.0, pal);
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
    if r.hovered() {
        until = until.max(now + 0.5);
    }
    ctx.data_mut(|d| d.insert_temp(key, (pass, until)));
    if anim::enabled() && now < until {
        anim::request_live_frame(&ctx);
    }
}

/// How long a scroll cue's arrow bobs after it appears.
const BOB_SECONDS: f64 = 3.0;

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
    painter.rect_filled(rect, 10.0, lerp_color(pal.surface, pal.surface2, 0.35));
    // Nothing to plot yet: words only, with no grid running through them.
    if history.len() < 2 {
        let said = match average {
            Some((avg, secs)) => trf("graph.average", &[("speed", &util::format_speed(avg)), ("time", &util::format_eta(secs as f64))]),
            None if finished => tr("graph.none").to_string(),
            None => tr("graph.empty").to_string(),
        };
        // Wraps in a narrow panel instead of running past the graph.
        let color = if average.is_some() { pal.text_dim } else { pal.text_faint };
        let mut job = egui::text::LayoutJob::simple(said.clone(), FontId::proportional(12.0), color, (rect.width() - 24.0).max(40.0));
        job.halign = egui::Align::Center;
        let text = painter.layout_job(job);
        painter.galley(pos2(rect.center().x, rect.center().y - text.size().y / 2.0), text, color);
        return said;
    }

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
        let top_c = fade(pal.accent, 0.32);
        let bot_c = Color32::TRANSPARENT;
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
            let pulse = ((time * 1.4) % 1.0) as f32;
            dot(painter, head, 3.0 + 8.0 * pulse, fade(pal.accent, 0.35 * (1.0 - pulse)));
            // A soft glow around the live point.
            dot(painter, head, 10.0, fade(pal.accent, 0.08));
            dot(painter, head, 6.5, fade(pal.accent, 0.16));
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

pub fn paint_spinner(painter: &Painter, center: Pos2, radius: f32, color: Color32, time: f64) {
    let t = time as f32;
    let start = t * 4.5;
    let sweep = 1.6 + 0.9 * (t * 2.2).sin();
    let n = 28;
    let pts: Vec<Pos2> = (0..=n)
        .map(|i| {
            let a = start + sweep * i as f32 / n as f32;
            center + vec2(a.cos(), a.sin()) * radius
        })
        .collect();
    painter.add(Shape::line(pts, Stroke::new(2.5f32, color)));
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
    painter.rect_filled(rect, 6.0, fade(color, 0.15 * alpha));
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
    dot(painter, center, radius, fade(color, 0.17 * alpha));
    let uv = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
    painter.image(tex, Rect::from_center_size(center, egui::Vec2::splat(radius * 1.25)), uv, Color32::WHITE.gamma_multiply(alpha));
}

pub fn icon_disc(painter: &Painter, center: Pos2, radius: f32, icon: &str, color: Color32, alpha: f32) {
    dot(painter, center, radius, fade(color, 0.17 * alpha));
    painter.text(
        center,
        Align2::CENTER_CENTER,
        icon,
        FontId::proportional(radius * 0.95),
        fade(color, alpha),
    );
}

// Brand

/// Position (0..1) of a logo-space point along the brand gradient's axis.
fn brand_t(x: f32, y: f32) -> f32 {
    // Same axis as the SVG: (64,24) -> (448,488) in 512-unit logo space.
    let (dx, dy) = (384.0, 464.0);
    (((x - 64.0) * dx + (y - 24.0) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0)
}

/// The brand gradient (violet -> blue -> cyan) at position `t` (0..1).
pub fn brand_palette(t: f32) -> Color32 {
    use super::theme::{BRAND_A, BRAND_B, BRAND_MID};
    if t < 0.55 {
        lerp_color(BRAND_A, BRAND_MID, t / 0.55)
    } else {
        lerp_color(BRAND_MID, BRAND_B, (t - 0.55) / 0.45)
    }
}

/// "Cycle Rush" (the logo easter egg): the brand colours flow slowly along the logo's own
/// violet -> blue -> cyan gradient, so every colour shown is from the brand palette.
#[derive(Clone, Copy, Debug)]
pub struct RushTint {
    /// How far the colours have flowed along the gradient (1.0 = one full pass).
    pub phase: f32,
    /// How strongly the flow applies (fades in and out), 0..1.
    pub amount: f32,
}

impl RushTint {
    /// The colour at gradient position `t`, flowed by `phase` and blended in by `amount`.
    /// The flow goes back and forth (violet -> cyan -> violet) instead of wrapping around, so
    /// it never jumps from one end of the palette to the other.
    fn color_at(&self, t: f32) -> Color32 {
        let base = brand_palette(t);
        if self.amount <= 0.001 {
            return base;
        }
        let x = (t + self.phase).rem_euclid(2.0);
        let flowed = brand_palette(if x > 1.0 { 2.0 - x } else { x });
        lerp_color(base, flowed, self.amount)
    }
}

/// The Downtrail logo (matches assets/icon.svg). With `activity` > 0 the speed streaks stream
/// downward and the arrow bobs, so the logo shows a download is running.
pub fn paint_logo(painter: &Painter, rect: Rect, time: f64, activity: f32) {
    paint_logo_tinted(painter, rect, time, activity, None);
}

/// `paint_logo` with an optional Cycle Rush tint.
pub fn paint_logo_tinted(painter: &Painter, rect: Rect, time: f64, activity: f32, tint: Option<RushTint>) {
    // Still and moving, the logo is a texture computed from its outlines at the exact pixel size:
    // shapes drawn this small get stepped diagonals, and one renderer for both states means
    // nothing changes at the moment the animation starts or stops.
    let ctx = painter.ctx();
    let activity = if anim::enabled() { activity.clamp(0.0, 1.0) } else { 0.0 };
    let ppp = ctx.pixels_per_point();
    let px = (rect.width() * ppp).round().clamp(8.0, 512.0) as u32;
    let moving = activity > 0.0 || tint.is_some();
    // A still logo is computed once per size. A moving one gets its own texture per layer, so
    // the logo in a dialog doesn't overwrite a still one of the same size behind it.
    let key = Id::new(("logo_texture", px, moving.then(|| painter.layer_id())));
    let cached = ctx.data(|d| d.get_temp::<egui::TextureHandle>(key));
    let tex = match cached {
        Some(mut tex) => {
            if moving {
                tex.set(logo_image(px, time, activity, tint), egui::TextureOptions::LINEAR);
            }
            tex
        }
        None => {
            let tex = ctx.load_texture(format!("logo-{px}"), logo_image(px, time, activity, tint), egui::TextureOptions::LINEAR);
            ctx.data_mut(|d| d.insert_temp(key, tex.clone()));
            tex
        }
    };
    let snapped = Rect::from_min_size((rect.min.to_vec2() * ppp).round().to_pos2() / ppp, Vec2::splat(px as f32 / ppp));
    painter.image(tex.id(), snapped, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
}

/// The arrow's outline in the icon's 512-unit space, with its rounded corners as short curves.
fn arrow_outline() -> Vec<Pos2> {
    // (where the curve starts, the corner it rounds, where it ends); a sharp corner repeats it.
    let corners: [[(f32, f32); 3]; 9] = [
        [(290.0, 92.0), (300.0, 92.0), (300.0, 102.0)],
        [(300.0, 280.0), (300.0, 280.0), (300.0, 280.0)],
        [(352.0, 280.0), (374.0, 280.0), (359.5, 296.6)],
        [(263.5, 406.6), (256.0, 415.2), (248.5, 406.6)],
        [(152.5, 296.6), (138.0, 280.0), (160.0, 280.0)],
        [(212.0, 280.0), (212.0, 280.0), (212.0, 280.0)],
        [(212.0, 102.0), (212.0, 92.0), (222.0, 92.0)],
        [(222.0, 92.0), (222.0, 92.0), (222.0, 92.0)],
        [(290.0, 92.0), (290.0, 92.0), (290.0, 92.0)],
    ];
    let mut pts: Vec<Pos2> = Vec::new();
    for [a, c, b] in corners {
        for i in 0..=5 {
            let t = i as f32 / 5.0;
            let u = 1.0 - t;
            let at = |a: f32, c: f32, b: f32| u * u * a + 2.0 * u * t * c + t * t * b;
            let p = pos2(at(a.0, c.0, b.0), at(a.1, c.1, b.1) - 14.0);
            if pts.last().is_none_or(|l| l.distance(p) > 0.01) {
                pts.push(p);
            }
        }
    }
    if pts.len() > 1 && pts[0].distance(pts[pts.len() - 1]) <= 0.01 {
        pts.pop();
    }
    pts
}

/// Signed distance to a rounded rectangle (negative inside).
fn rounded_box_distance(p: Pos2, r: Rect, radius: f32) -> f32 {
    let q = (p - r.center()).abs() - r.size() / 2.0 + Vec2::splat(radius);
    vec2(q.x.max(0.0), q.y.max(0.0)).length() + q.x.max(q.y).min(0.0) - radius
}

/// Signed distance to a closed outline (negative inside).
fn polygon_distance(p: Pos2, pts: &[Pos2]) -> f32 {
    let mut best = f32::INFINITY;
    let mut inside = false;
    let mut a = pts[pts.len() - 1];
    for &b in pts {
        let (e, w) = (b - a, p - a);
        let t = (w.dot(e) / e.length_sq()).clamp(0.0, 1.0);
        best = best.min((w - e * t).length_sq());
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + e.x * (p.y - a.y) / e.y {
            inside = !inside;
        }
        a = b;
    }
    if inside { -best.sqrt() } else { best.sqrt() }
}

/// The logo as `px` by `px` pixels. Edges are anti-aliased from each shape's distance to the
/// pixel, so they stay smooth while the arrow moves by fractions of a pixel.
fn logo_image(px: u32, time: f64, activity: f32, tint: Option<RushTint>) -> egui::ColorImage {
    let unit = 512.0 / px as f32; // logo units per pixel
    let cover = |distance: f32| (0.5 - distance / unit).clamp(0.0, 1.0);
    let rect = |x: f32, y: f32, w: f32, h: f32| Rect::from_min_size(pos2(x, y), vec2(w, h));
    let body = rect(16.0, 16.0, 480.0, 480.0);
    let tray = rect(140.0, 420.0, 232.0, 28.0);
    let arrow = arrow_outline();

    // Streaks as (shape, opacity). While moving, each resting streak fades out as a falling
    // one fades in, so neither of them ever jumps.
    let mut streaks: Vec<(Rect, f32)> = Vec::with_capacity(8);
    let resting = [
        (132.0, 98.0, 34.0, 132.0, 0.45),
        (346.0, 136.0, 34.0, 104.0, 0.45),
        (86.0, 162.0, 24.0, 70.0, 0.25),
        (402.0, 82.0, 24.0, 84.0, 0.25),
    ];
    for (k, (x, y, w, h, a)) in resting.into_iter().enumerate() {
        streaks.push((rect(x, y, w, h), a * (1.0 - activity)));
        if activity > 0.0 {
            let phase = ((time * 1.7 + k as f64 * 0.31) % 1.0) as f32;
            let falling = rect(x, y + phase * 110.0 - 40.0, w, h);
            streaks.push((falling, a * activity * (phase * std::f32::consts::PI).sin()));
        }
    }
    let bob = activity * ((time * 6.0).sin() as f32) * 6.0;

    let mut pixels = Vec::with_capacity((px * px) as usize);
    for j in 0..px {
        for i in 0..px {
            let p = pos2((i as f32 + 0.5) * unit, (j as f32 + 0.5) * unit);
            let alpha = cover(rounded_box_distance(p, body, 116.0));
            if alpha <= 0.0 {
                pixels.push(Color32::TRANSPARENT);
                continue;
            }
            let t = brand_t(p.x, p.y);
            let base = tint.map_or_else(|| brand_palette(t), |tint| tint.color_at(t));
            let mut rgb = [base.r() as f32, base.g() as f32, base.b() as f32];
            let mut white = |a: f32| rgb.iter_mut().for_each(|c| *c += (255.0 - *c) * a);
            // The glossy highlight across the top half.
            white(0.24 * (1.0 - ((p.y - body.top()) / body.height()) / 0.5).max(0.0));
            let inner = cover(rounded_box_distance(p, body.shrink(6.0), 110.0));
            for (streak, opacity) in &streaks {
                white(opacity * inner * cover(rounded_box_distance(p, *streak, streak.width() / 2.0)));
            }
            white(cover(polygon_distance(p - vec2(0.0, bob), &arrow)));
            white(cover(rounded_box_distance(p, tray, 14.0)));
            let byte = |v: f32| v.round().clamp(0.0, 255.0) as u8;
            pixels.push(Color32::from_rgba_unmultiplied(byte(rgb[0]), byte(rgb[1]), byte(rgb[2]), byte(alpha * 255.0)));
        }
    }
    egui::ColorImage { size: [px as usize, px as usize], pixels }
}

/// "Downtrail" wordmark: "Down" in the text colour, "trail" in the accent colour (so it follows
/// the accent chosen in Settings; the logo carries the brand colours). With a Cycle Rush tint,
/// the brand gradient flows through "trail".
pub fn paint_wordmark_tinted(painter: &Painter, left_top: Pos2, size: f32, text_color: Color32, accent: Color32, tint: Option<RushTint>) -> Rect {
    let font = FontId::proportional(size);
    let first = painter.layout_no_wrap("Down".into(), font.clone(), text_color);
    let mut x = left_top.x + first.size().x;
    let h = first.size().y;
    painter.galley(left_top, first, text_color);
    let letters = ['t', 'r', 'a', 'i', 'l'];
    for (i, ch) in letters.iter().enumerate() {
        let t = 0.55 + 0.45 * i as f32 / (letters.len() - 1) as f32;
        let col = match tint {
            Some(tint) => lerp_color(accent, tint.color_at(t), tint.amount.clamp(0.0, 1.0)),
            None => accent,
        };
        let g = painter.layout_no_wrap(ch.to_string(), font.clone(), col);
        let w = g.size().x;
        painter.galley(pos2(x, left_top.y), g, col);
        x += w;
    }
    Rect::from_min_max(left_top, pos2(x, left_top.y + h))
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
    let line = Stroke::new(1.6f32, col);
    let thin = Stroke::new(1.0f32, col);
    match icon {
        Icon::Play => {
            // Leans forward a little.
            let (s, dx) = (1.0 + 0.08 * k, 0.1 * k);
            p.add(Shape::convex_polygon(vec![pt(-0.5 * s + dx, -0.8 * s), pt(0.8 * s + dx, 0.0), pt(-0.5 * s + dx, 0.8 * s)], col, Stroke::NONE));
        }
        Icon::PlayPause => {
            // The triangle's two halves slide into the two bars (and back).
            let t = if anim::enabled() { anim::ease_in_out(on) } else { on.round() };
            let lerp = |a: (f32, f32), b: (f32, f32)| pt(a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
            let left = [((-0.5, -0.8), (-0.65, -0.75)), ((0.15, -0.42), (-0.15, -0.75)), ((0.15, 0.42), (-0.15, 0.75)), ((-0.5, 0.8), (-0.65, 0.75))];
            let right = [((0.15, -0.42), (0.15, -0.75)), ((0.8, 0.0), (0.65, -0.75)), ((0.8, 0.0), (0.65, 0.75)), ((0.15, 0.42), (0.15, 0.75))];
            p.add(Shape::convex_polygon(left.iter().map(|(a, b)| lerp(*a, *b)).collect(), col, Stroke::NONE));
            p.add(Shape::convex_polygon(right.iter().map(|(a, b)| lerp(*a, *b)).collect(), col, Stroke::NONE));
        }
        Icon::Pause => {
            // The bars step apart.
            let g = 0.15 + 0.08 * k;
            p.rect_filled(Rect::from_min_max(pt(-0.5 - g, -0.75), pt(-g, 0.75)), 1.5, col);
            p.rect_filled(Rect::from_min_max(pt(g, -0.75), pt(g + 0.5, 0.75)), 1.5, col);
        }
        Icon::Trash => {
            // The lid lifts and tips open from its left end.
            let (ly, a) = (-0.14 * k, -0.32 * k);
            let lid = |x: f32, y: f32| rot(x, y + ly, a, -0.9, -0.55 + ly);
            p.line_segment([lid(-0.9, -0.55), lid(0.9, -0.55)], line);
            p.add(Shape::line(vec![lid(-0.3, -0.55), lid(-0.3, -0.85), lid(0.3, -0.85), lid(0.3, -0.55)], line));
            p.add(Shape::closed_line(vec![pt(-0.65, -0.55), pt(-0.5, 0.85), pt(0.5, 0.85), pt(0.65, -0.55)], line));
            p.line_segment([pt(-0.17, -0.25), pt(-0.17, 0.55)], thin);
            p.line_segment([pt(0.17, -0.25), pt(0.17, 0.55)], thin);
        }
        Icon::QueuePlay | Icon::QueueStop => {
            // The list lines slide in; the play mark nudges forward, the stop mark settles.
            let dx = 0.12 * k;
            p.line_segment([pt(-0.9 + dx, -0.65), pt(0.9, -0.65)], line);
            p.line_segment([pt(-0.9 + dx * 0.5, -0.05), pt(0.15, -0.05)], line);
            p.line_segment([pt(-0.9, 0.55), pt(0.0, 0.55)], line);
            if icon == Icon::QueuePlay {
                p.add(Shape::convex_polygon(vec![pt(0.35 + dx, 0.1), pt(0.95 + dx, 0.5), pt(0.35 + dx, 0.9)], col, Stroke::NONE));
            } else {
                let sc = 1.0 - 0.12 * k;
                p.rect_filled(Rect::from_center_size(pt(0.62, 0.5), vec2(0.6 * h * sc, 0.7 * h * sc)), 1.0, col);
            }
        }
        Icon::Calendar => {
            // The rings lift as if turning a page, and the marked day moves.
            let ry = -0.1 * k;
            p.rect_stroke(Rect::from_min_max(pt(-0.85, -0.65), pt(0.85, 0.85)), 2.5, line, StrokeKind::Middle);
            p.line_segment([pt(-0.85, -0.2), pt(0.85, -0.2)], line);
            p.line_segment([pt(-0.4, -0.95 + ry), pt(-0.4, -0.45 + ry)], line);
            p.line_segment([pt(0.4, -0.95 + ry), pt(0.4, -0.45 + ry)], line);
            p.circle_filled(pt(0.35 - 0.7 * k, 0.35), h * 0.14, col);
        }
        Icon::Gear => {
            // An eighth of a turn: lands on the same shape, so it can rest there.
            let turn = k * std::f32::consts::FRAC_PI_4;
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::FRAC_PI_4 + turn;
                let d = vec2(a.cos(), a.sin());
                p.line_segment([c + d * h * 0.6, c + d * h * 0.92], Stroke::new(2.6f32, col));
            }
            p.circle_stroke(c, h * 0.62, line);
            p.circle_stroke(c, h * 0.24, line);
        }
        Icon::Panel => {
            // The details panel rises on hover and fills in while it's open.
            let top = 0.2 - 0.15 * k;
            let outer = Rect::from_min_max(pt(-0.9, -0.8), pt(0.9, 0.8));
            p.rect_stroke(outer, 2.5, line, StrokeKind::Middle);
            p.rect_filled(Rect::from_min_max(pt(-0.9, top), pt(0.9, 0.8)), 2.0, col.gamma_multiply(0.45 + 0.35 * on));
            p.line_segment([pt(-0.9, top), pt(0.9, top)], line);
        }
        Icon::Search => {
            // The lens leans in.
            let r = 0.55 + 0.07 * k;
            let lc = (-0.15 - 0.04 * k, -0.15 - 0.04 * k);
            p.circle_stroke(pt(lc.0, lc.1), h * r, line);
            p.line_segment([pt(0.27, 0.27), pt(0.85 + 0.05 * k, 0.85 + 0.05 * k)], Stroke::new(2.0f32, col));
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
            let t = -0.14 * k;
            p.add(Shape::closed_line(
                vec![pt(-0.8, -0.6 + t), pt(-0.22, -0.6 + t), pt(-0.05, -0.38 + t * 0.5), pt(0.8, -0.38), pt(0.8, 0.65), pt(-0.8, 0.65)],
                line,
            ));
        }
        Icon::Remove | Icon::Close => {
            // A quarter turn, which lands on the same cross.
            let a = k * std::f32::consts::FRAC_PI_2;
            let s = if icon == Icon::Close { thin } else { line };
            p.line_segment([rot(-0.5, -0.5, a, 0.0, 0.0), rot(0.5, 0.5, a, 0.0, 0.0)], s);
            p.line_segment([rot(0.5, -0.5, a, 0.0, 0.0), rot(-0.5, 0.5, a, 0.0, 0.0)], s);
        }
        Icon::Link => {
            // Two chain links that ease apart on hover.
            let a = -std::f32::consts::FRAC_PI_4;
            let gap = 0.07 * k;
            let link = |cx: f32, cy: f32| {
                let pts: Vec<Pos2> = (0..=24)
                    .map(|i| {
                        let t = i as f32 / 24.0 * std::f32::consts::TAU;
                        let (x, y) = (0.42 * t.cos() + if t.cos() > 0.0 { 0.18 } else { -0.18 }, 0.26 * t.sin());
                        rot(cx + x, cy + y, a, cx, cy)
                    })
                    .collect();
                p.add(Shape::closed_line(pts, line));
            };
            link(-0.32 - gap, 0.32 + gap);
            link(0.32 + gap, -0.32 - gap);
        }
        Icon::Edit => {
            // A pencil, tip at the bottom left; it tilts as if to write.
            let a = -std::f32::consts::FRAC_PI_4 - 0.25 * k;
            let r = |x: f32, y: f32| rot(x, y, a, 0.0, 0.0);
            p.add(Shape::closed_line(vec![r(-0.85, -0.2), r(0.62, -0.2), r(0.62, 0.2), r(-0.85, 0.2)], line));
            p.add(Shape::line(vec![r(-0.85, -0.2), r(-1.12, 0.0), r(-0.85, 0.2)], line));
            p.line_segment([r(0.35, -0.2), r(0.35, 0.2)], line);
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
            let w = 0.22 - 0.06 * k;
            let pts = vec![pt(-0.9, -0.75), pt(0.9, -0.75), pt(w, 0.1), pt(w, 0.8), pt(-w, 0.55), pt(-w, 0.1)];
            p.add(Shape::closed_line(pts, line));
        }
        Icon::Tag => {
            // Swings a little on hover, from its hole.
            let a = -0.15 * k;
            let r = |x: f32, y: f32| rot(x, y, a, -0.45, -0.45);
            let pts = vec![r(-0.85, -0.2), r(-0.2, -0.85), r(0.85, 0.2), r(0.2, 0.85)];
            p.add(Shape::closed_line(pts, line));
            p.circle_filled(r(-0.45, -0.45), h * 0.12, col);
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
            p.rect_stroke(Rect::from_min_max(pt(-0.95, -0.6), pt(0.95, 0.6)), 2.0, line, StrokeKind::Middle);
            // The keys press in turn on hover.
            for (i, (x, y)) in [(-0.55f32, -0.2f32), (-0.18, -0.2), (0.18, -0.2), (0.55, -0.2)].iter().enumerate() {
                let d = (k * 4.0 - i as f32).clamp(0.0, 1.0);
                let press = (d * std::f32::consts::PI).sin() * 0.12;
                p.circle_filled(pt(*x, y + press), h * 0.08, col);
            }
            p.line_segment([pt(-0.45, 0.25), pt(0.45, 0.25)], line);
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
            p.add(Shape::line(vec![pt(-0.38, 0.02), pt(-0.1, 0.3), pt(0.42, -0.26)], Stroke::new(1.6 + 0.4 * k, col)));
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
            // A box whose lid lifts.
            let l = -0.14 * k;
            p.rect_stroke(Rect::from_min_max(pt(-0.78, -0.3), pt(0.78, 0.82)), 1.5, line, StrokeKind::Middle);
            p.rect_stroke(Rect::from_min_max(pt(-0.9, -0.72 + l), pt(0.9, -0.3 + l)), 1.5, line, StrokeKind::Middle);
            p.line_segment([pt(-0.25, 0.1), pt(0.25, 0.1)], line);
        }
        Icon::CatDocument => {
            // A page with lines; the folded corner lifts.
            let f = 0.08 * k;
            p.add(Shape::closed_line(vec![pt(-0.62, -0.85), pt(0.22, -0.85), pt(0.66, -0.41), pt(0.66, 0.85), pt(-0.62, 0.85)], line));
            p.add(Shape::line(vec![pt(0.22, -0.85), pt(0.22 - f, -0.41 - f), pt(0.66, -0.41)], line));
            p.line_segment([pt(-0.32, 0.05), pt(0.36, 0.05)], line);
            p.line_segment([pt(-0.32, 0.42), pt(0.36, 0.42)], line);
        }
        Icon::CatMusic => {
            // A note that bobs.
            let b = -0.1 * k;
            p.line_segment([pt(0.32, -0.82 + b), pt(0.32, 0.45 + b)], line);
            p.add(Shape::line(vec![pt(0.32, -0.82 + b), pt(0.78, -0.55 + b), pt(0.78, -0.28 + b)], line));
            p.circle_filled(pt(0.0, 0.5 + b), h * 0.34, col);
        }
        Icon::CatProgram => {
            // A window; its title bar lights up.
            p.rect_stroke(Rect::from_min_max(pt(-0.85, -0.72), pt(0.85, 0.76)), 2.0, line, StrokeKind::Middle);
            p.line_segment([pt(-0.85, -0.32), pt(0.85, -0.32)], line);
            p.circle_filled(pt(-0.55, -0.52), h * (0.08 + 0.04 * k), col);
            p.circle_filled(pt(-0.3, -0.52), h * 0.08, col);
        }
        Icon::CatVideo => {
            // A screen with a play mark that nudges forward.
            let d = 0.08 * k;
            p.rect_stroke(Rect::from_min_max(pt(-0.85, -0.62), pt(0.85, 0.62)), 2.5, line, StrokeKind::Middle);
            p.add(Shape::convex_polygon(vec![pt(-0.22 + d, -0.32), pt(0.36 + d, 0.0), pt(-0.22 + d, 0.32)], col, Stroke::NONE));
        }
        Icon::CatImage => {
            // A picture; the sun rises a little.
            let u = -0.1 * k;
            p.rect_stroke(Rect::from_min_max(pt(-0.85, -0.7), pt(0.85, 0.7)), 2.0, line, StrokeKind::Middle);
            p.add(Shape::line(vec![pt(-0.85, 0.48), pt(-0.28, -0.08), pt(0.18, 0.36), pt(0.42, 0.12), pt(0.85, 0.48)], line));
            p.circle_filled(pt(0.42, -0.32 + u), h * 0.13, col);
        }
        Icon::CatOther => {
            // A plain page; the corner folds.
            let f = 0.08 * k;
            p.add(Shape::closed_line(vec![pt(-0.62, -0.85), pt(0.22, -0.85), pt(0.66, -0.41), pt(0.66, 0.85), pt(-0.62, 0.85)], line));
            p.add(Shape::line(vec![pt(0.22, -0.85), pt(0.22 - f, -0.41 - f), pt(0.66, -0.41)], line));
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
        painter.rect_filled(bg, 9.0, fill);
    }
    let col = lerp_color(lerp_color(pal.text_dim, pal.text, hover), pal.accent, onf);
    paint_icon_anim(painter, rect.center() - vec2(0.0, hover * 0.8), 16.0 - press * 1.5, icon, fade(col, mix(0.3, 1.0, en)), hover.max(gesture), onf);
    if resp.has_focus() {
        focus_ring(painter, rect.shrink(1.0), 9.0, pal);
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
    use super::logo_image;

    fn biggest_change(a: &egui::ColorImage, b: &egui::ColorImage) -> u8 {
        let channels = |c: &egui::Color32| c.to_array();
        a.pixels.iter().zip(&b.pixels).flat_map(|(a, b)| channels(a).into_iter().zip(channels(b)).map(|(a, b)| a.abs_diff(b))).max().unwrap_or(0)
    }

    #[test]
    fn the_logo_starts_moving_from_exactly_how_it_rests() {
        // Any time in the loop: the first moving frame must look like the still one.
        for step in 0..40 {
            let time = step as f64 * 0.137;
            let still = logo_image(78, time, 0.0, None);
            assert!(biggest_change(&still, &logo_image(78, time, 0.002, None)) <= 2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::error_kind;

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

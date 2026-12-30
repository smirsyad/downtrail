use super::anim::{self, fade, lerp_color};
use super::settings_find;
use super::thumbs;
use crate::engine::ZipListing;
use super::theme::{self, Palette};
use super::widgets::{self, paint_text, Kind};
use crate::engine::{is_video_site, ChecksumLookup, Engine, FileError, IntegrationState, MediaState, MoveState, ProbeState, ReleasesState, UpdateState};
use crate::model::ChecksumSource;
use crate::i18n::{tr, trf, Language};
use crate::model::*;
use crate::util;
use egui::emath::TSTransform;
use egui::epaint::Shadow;
use egui::{
    pos2, vec2, Align, Align2, Color32, Context, FontId, Frame, Id, Key, Layout, Margin, Order,
    Rect, Response, RichText, ScrollArea, Sense, Stroke, StrokeKind, TextEdit, Ui,
};
use parking_lot::Mutex;
use std::path::PathBuf;
use std::sync::Arc;

// Modal shell: dimmed backdrop, and a dialog that fades in while growing from where it was opened

pub struct ModalOut {
    pub visible: bool,
    /// The close button or the backdrop was clicked.
    pub dismissed: bool,
}

use super::theme::SIGN_BAND;
/// A dialog's header is a station sign: the same dark band in every theme.
const SIGN_RULE: Color32 = Color32::from_rgb(54, 61, 75);
const HEAD_H: f32 = 48.0;
const STRIPE_H: f32 = 3.0;

/// The header: the dialog's pictogram, its title, the close cell and the route stripe under all
/// three. Returns true when the close cell was clicked.
fn sign_header(ui: &mut Ui, pal: &Palette, id: Id, icon: widgets::Icon, title: &str, width: f32) -> bool {
    let (rect, _) = ui.allocate_exact_size(vec2(width, HEAD_H + STRIPE_H), Sense::hover());
    let band = Rect::from_min_size(rect.min, vec2(width, HEAD_H));
    let p = ui.painter();
    p.rect_filled(band, egui::CornerRadius { nw: 5, ne: 5, sw: 0, se: 0 }, SIGN_BAND);
    let stripe = Rect::from_min_max(pos2(rect.left(), band.bottom()), rect.max);
    p.rect_filled(stripe, 0.0, super::theme::on_sign(pal).accent);
    ui.ctx().data_mut(|d| d.insert_temp(Id::new("line_route"), (stripe, true)));
    let p = ui.painter();
    widgets::paint_icon(p, pos2(band.left() + 24.0, band.center().y), 18.0, icon, Color32::WHITE);
    p.vline(band.left() + 48.0, band.y_range(), Stroke::new(2.0f32, SIGN_RULE));
    let title_w = (width - 48.0 - 49.0 - 30.0).max(40.0);
    widgets::paint_text_font(p, pos2(band.left() + 66.0, band.center().y), Align2::LEFT_CENTER, title, widgets::semi(16.0), Color32::WHITE, title_w);
    widgets::a11y_label(ui, Rect::from_min_size(pos2(band.left() + 66.0, band.top()), vec2(title_w, HEAD_H)), id.with("title"), title);
    let cell = Rect::from_min_max(pos2(band.right() - 48.0, band.top()), band.max);
    let resp = ui.interact(cell, id.with("x"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, tr("win.close")));
    let hover = anim::bool_anim(ui.ctx(), id.with("xh"), resp.hovered(), 16.0);
    let p = ui.painter();
    p.rect_filled(cell, egui::CornerRadius { nw: 0, ne: 5, sw: 0, se: 0 }, lerp_color(SIGN_BAND, Color32::from_rgb(38, 45, 57), hover));
    p.vline(cell.left(), cell.y_range(), Stroke::new(2.0f32, SIGN_RULE));
    widgets::paint_icon_anim(p, cell.center(), 16.0, widgets::Icon::Remove, Color32::WHITE, hover, 0.0);
    widgets::focus_ring(p, if resp.has_focus() { cell.shrink(6.0) } else { Rect::NOTHING }, widgets::RADIUS, pal);
    resp.clicked()
}

/// Enter pressed for the dialog's main button: only while no control has the keyboard. A
/// focused switch or button takes Enter for itself (a text field lets go of it first).
fn enter_for_default(ui: &Ui) -> bool {
    ui.input(|i| i.key_pressed(Key::Enter)) && ui.memory(|m| m.focused().is_none())
}

#[allow(clippy::too_many_arguments)]
pub fn modal(
    ctx: &Context,
    pal: &Palette,
    id: Id,
    open: bool,
    width: f32,
    icon: widgets::Icon,
    title: &str,
    add: impl FnOnce(&mut Ui),
) -> ModalOut {
    // An animation starts out at its first target, and a dialog is first drawn when it opens:
    // start it closed, or the first opening skips the grow.
    ctx.data_mut(|d| {
        d.get_temp_mut_or_insert_with(id.with("t"), || 0.0f32);
    });
    // Timed, not an exponential approach: that spent its last third of a second a fraction of a
    // pixel off, text soft, and then snapped sharp.
    let t = anim::timed_toggle(ctx, id.with("t"), open, 0.2);
    let origin_id = id.with("origin");
    if !open && t <= 0.003 {
        ctx.data_mut(|d| d.remove::<Option<egui::Pos2>>(origin_id));
        return ModalOut { visible: false, dismissed: false };
    }
    // Opened by a click (the Add button, the gear…): it grows out of that spot and shrinks back
    // into it. Opened from the keyboard: from the centre.
    let clicked_at = d_last_click(ctx).filter(|(_, at)| ctx.input(|i| i.time) - at < 0.6).map(|(p, _)| p);
    let origin: Option<egui::Pos2> = ctx.data_mut(|d| *d.get_temp_mut_or_insert_with(origin_id, || clicked_at));
    let screen = ctx.screen_rect();
    let mut clicked = false;
    let backdrop = egui::Area::new(id.with("backdrop"))
        .sense(Sense::CLICK)
        .order(Order::Middle)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            // For the pointer only: the dim behind a dialog is no Tab stop.
            let resp = ui.allocate_rect(screen, Sense::CLICK);
            ui.painter()
                .rect_filled(screen, 0.0, Color32::from_black_alpha((150.0 * t) as u8));
            clicked = resp.clicked();
        });
    // While it's open, Tab stays with what is above the backdrop: the dialog, its menus and
    // the notifications, not the window underneath.
    if open {
        ctx.memory_mut(|m| m.set_modal_layer(backdrop.response.layer_id));
    }

    let ease = anim::ease_out_cubic(t);
    let nudge_id = id.with("nudge");
    let nudge: egui::Vec2 = ctx.data(|d| d.get_temp(nudge_id)).unwrap_or_default();
    let mut closed = false;
    let area = egui::Area::new(id)
        .sense(Sense::CLICK)
        .order(Order::Foreground)
        .anchor(Align2::CENTER_CENTER, nudge)
        .show(ctx, |ui| {
            ui.multiply_opacity(t);
            Frame::default()
                .fill(pal.surface)
                .stroke(Stroke::new(1.0f32, pal.border))
                .corner_radius(6.0)
                .shadow(Shadow { offset: [0, 14], blur: 40, spread: 0, color: pal.shadow })
                .show(ui, |ui| {
                    if !open {
                        ui.disable();
                    }
                    let gap = ui.spacing().item_spacing.y;
                    ui.spacing_mut().item_spacing.y = 0.0;
                    closed = sign_header(ui, pal, id, icon, title, width + 48.0);
                    ui.spacing_mut().item_spacing.y = gap;
                    Frame::default().inner_margin(Margin { left: 24, right: 24, top: 16, bottom: 20 }).show(ui, |ui| {
                        ui.set_width(width);
                        add(ui);
                    });
                });
        });
    let rect = area.response.rect;
    let (s, shift) = match origin {
        Some(o) if anim::enabled() => (0.55 + 0.45 * ease, (o - rect.center()) * (1.0 - ease)),
        _ => (0.93 + 0.07 * ease, egui::Vec2::ZERO),
    };
    // Open, it is exactly where it was laid out: nothing left over from the arithmetic.
    let transform = if t >= 1.0 { TSTransform::IDENTITY } else { TSTransform::new(rect.center().to_vec2() * (1.0 - s) + shift, s) };
    ctx.set_transform_layer(area.response.layer_id, transform);
    // Centring can leave the dialog on a half pixel, where boxes and text round different ways
    // and a label ends up a pixel off its box. Move its anchor so it is laid out on whole pixels.
    let ppp = ctx.pixels_per_point();
    let centred = rect.min.to_vec2() - nudge;
    let wanted = (centred * ppp).round() / ppp - centred;
    if (wanted - nudge).length() > 0.01 {
        ctx.data_mut(|d| d.insert_temp(nudge_id, wanted));
        ctx.request_repaint();
    }
    ModalOut { visible: true, dismissed: (clicked || closed) && open }
}

/// Where and when the pointer last clicked (recorded by the app every frame).
fn d_last_click(ctx: &Context) -> Option<(egui::Pos2, f64)> {
    ctx.data(|d| d.get_temp::<(egui::Pos2, f64)>(Id::new("last_click")))
}

/// A field's heading; returns it so the field can point to it as its label.
fn field_label(ui: &mut Ui, pal: &Palette, text: &str) -> Response {
    // The same style as a toggle row's title, so every setting is headed alike.
    ui.add_space(4.0);
    let r = ui.label(RichText::new(text).color(pal.text));
    // With the control under it, when Settings search shows this row.
    settings_find::mark(ui, text, Rect::from_min_size(r.rect.min, vec2(ui.available_width(), r.rect.height() + 36.0)));
    ui.add_space(2.0);
    r
}

/// A speed limit in KB/s for a DragValue: whole megabytes read as MB/s ("5 MB/s"), and the
/// parser takes "5 MB/s", "5mb", "512 KB/s" or a bare number of KB/s.
fn kbps_text(v: f64) -> String {
    if v >= 1024.0 && (v as u64) % 1024 == 0 {
        format!("{} MB/s", v as u64 / 1024)
    } else {
        format!("{v:.0} KB/s")
    }
}

fn kbps_parse(t: &str) -> Option<f64> {
    let t = t.trim().to_ascii_lowercase().replace(' ', "");
    let t = t.trim_end_matches("/s").trim_end_matches("ps");
    if let Some(n) = t.strip_suffix("mb").or_else(|| t.strip_suffix('m')) {
        return n.parse::<f64>().ok().map(|v| (v * 1024.0).round());
    }
    let n = t.strip_suffix("kb").or_else(|| t.strip_suffix('k')).unwrap_or(t);
    n.parse::<f64>().ok()
}

/// "= 23.4 MB/s" beside a limit in KB/s that isn't a whole number of megabytes, in the units the
/// status bar and the list use for speeds.
fn mb_hint(ui: &mut Ui, pal: &Palette, kbps: u64) {
    if kbps >= 1024 && kbps % 1024 != 0 {
        // Extend: at the end of a full row it moves down whole instead of breaking before the unit.
        ui.add(egui::Label::new(RichText::new(format!("= {}", util::format_speed(kbps as f64 * 1024.0))).color(pal.text_dim)).extend());
    }
}

fn help(ui: &mut Ui, pal: &Palette, text: &str) {
    ui.label(RichText::new(text).size(12.0).color(pal.text_faint));
}

/// The heading of a group of settings: its name, then the line running on to the edge.
fn group_title(ui: &mut Ui, pal: &Palette, text: &str) {
    let r = ui
        .horizontal(|ui| {
            let r = ui.label(RichText::new(text).font(widgets::semi(13.0)).color(pal.text));
            let y = r.rect.center().y;
            let line = Rect::from_min_max(pos2(r.rect.right() + 10.0, y - 1.0), pos2(ui.max_rect().right(), y + 1.0));
            ui.painter().rect_filled(line, 0.0, pal.rail());
            r
        })
        .inner;
    settings_find::mark(ui, text, r.rect);
}

/// A further group on the same page: set apart from the one above, then its heading.
fn group(ui: &mut Ui, pal: &Palette, text: &str) {
    ui.add_space(20.0);
    group_title(ui, pal, text);
}

const REPO_URL: &str = "https://github.com/smirsyad/downtrail";
const FIREFOX_ADDON_URL: &str = "https://addons.mozilla.org/firefox/addon/downtrail/";
/// The newest browser extension that goes with this release (bump it with extension/manifest.json).
const LATEST_EXTENSION: &str = "0.1.18";

/// Whether version `a` ("0.1.8") is older than `b` ("0.1.9"), compared number by number.
fn version_older(a: &str, b: &str) -> bool {
    let parse = |v: &str| v.split('.').map(|p| p.parse::<u32>().unwrap_or(0)).collect::<Vec<_>>();
    parse(a) < parse(b)
}
const PRIVACY_URL: &str = "https://smirsyad.github.io/downtrail/privacy-policy.html";
const INSPIRATION_URL: &str = "https://github.com/amir1376/ab-download-manager";

/// Settings → About: version, links, license and credits.
fn about(ui: &mut Ui, pal: &Palette, s: &mut Settings, engine: &Engine, changelog: &mut Option<Arc<Mutex<ReleasesState>>>) {
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        let (_, logo) = ui.allocate_space(vec2(52.0, 52.0));
        // Easter egg: three quick clicks on the logo and it streams as if downloading, for 7 s.
        let now = ui.input(|i| i.time);
        let id = Id::new("about_logo_egg");
        if ui.interact(logo, id, Sense::click()).clicked() {
            let (count, last) = ui.ctx().data(|d| d.get_temp::<(u32, f64)>(id.with("clicks"))).unwrap_or((0, f64::NEG_INFINITY));
            let count = if now - last < 0.6 { count + 1 } else { 1 };
            ui.ctx().data_mut(|d| d.insert_temp(id.with("clicks"), (count, now)));
            if count >= 3 {
                ui.ctx().data_mut(|d| {
                    d.insert_temp(id.with("until"), now + 7.0);
                    d.insert_temp(id.with("clicks"), (0u32, now));
                });
            }
        }
        let until = ui.ctx().data(|d| d.get_temp::<f64>(id.with("until"))).unwrap_or(f64::NEG_INFINITY);
        // Eases in and out of the streaming: the S-curve over the approach starts it gently too.
        // Paced like download progress (60 fps, 30 in the background), not at the screen's
        // full rate, which is far more often on a 120 or 144 Hz screen.
        let ramp = anim::smooth_live(ui.ctx(), id.with("act"), if now < until { 1.0 } else { 0.0 }, 3.0);
        let activity = ramp * ramp * (3.0 - 2.0 * ramp);
        if ramp > 0.0 || now < until {
            anim::request_live_frame(ui.ctx());
        }
        // While it streams, warp stars fly out of the arrow across the logo's band (its
        // height, the page's width), behind the name; they thin out as it eases off.
        // A little taller than the logo, into the space above and below it.
        let field = Rect::from_min_max(pos2(logo.left(), logo.top() - 8.0), pos2(ui.max_rect().right(), logo.bottom() + 8.0));
        let mut stars: Vec<widgets::Star> = ui.ctx().data(|d| d.get_temp(id.with("stars"))).unwrap_or_default();
        let mut seed: u64 = ui.ctx().data(|d| d.get_temp(id.with("seed"))).unwrap_or(0x9E37_79B9_7F4A_7C15);
        let target = if now < until { 110 } else { 0 };
        // They fade with the streaming and go with it: left to drift off, the slowest take half
        // a minute, redrawing the window the whole time.
        if ramp <= 0.0 && now >= until {
            stars.clear();
        }
        let mut sky = ui.painter().clone();
        sky.multiply_opacity(activity);
        widgets::warp_stars(ui.ctx(), &sky, field, logo.center(), pal.accent_text, &mut stars, &mut seed, target, activity, logo.height());
        ui.ctx().data_mut(|d| {
            d.insert_temp(id.with("stars"), stars);
            d.insert_temp(id.with("seed"), seed);
        });
        // As in the wordmark: the arrow drops while something downloads.
        let downloading = ui.ctx().data(|d| d.get_temp::<bool>(Id::new("downloading"))).unwrap_or(false);
        widgets::paint_logo_live(ui.painter(), logo, now, downloading || now < until, id.with("logo"));
        ui.add_space(8.0);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.add_space(5.0);
            ui.label(RichText::new("Downtrail").size(20.0).color(pal.text));
            let version = trf("about.version", &[("v", &env!("CARGO_PKG_VERSION"))]);
            ui.label(RichText::new(version).size(12.0).color(pal.text_dim));
        });
    });
    ui.add_space(10.0);
    ui.label(RichText::new(tr("about.tagline")).color(pal.text));
    if let Some(dir) = crate::engine::portable_dir() {
        ui.add_space(4.0);
        ui.label(RichText::new(trf("about.portable", &[("folder", &dir.display())])).size(12.0).color(pal.text_dim));
    }
    ui.add_space(10.0);
    // Updates: state of the last check, a button, and the automatic check switch.
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        let state = engine.update_state();
        if let UpdateState::Available { version, url, .. } = &state {
            if engine.can_self_update() {
                if widgets::button(ui, pal, tr("upd.now"), Kind::Primary, true).clicked() {
                    engine.install_update();
                }
                if link(ui, pal, tr("upd.notes")).clicked() {
                    let _ = open::that(url);
                }
            } else if widgets::button(ui, pal, &trf("upd.get", &[("v", version)]), Kind::Primary, true).clicked() {
                let _ = open::that(url);
            }
        } else if matches!(state, UpdateState::Downloading) {
            widgets::button(ui, pal, tr("upd.now"), Kind::Primary, false);
        } else if widgets::button(ui, pal, tr("upd.check"), Kind::Secondary, state != UpdateState::Checking).clicked() {
            engine.check_update_now();
        }
        let text = match &state {
            UpdateState::Unknown => String::new(),
            UpdateState::Checking => tr("upd.checking").to_string(),
            UpdateState::UpToDate => tr("upd.latest").to_string(),
            UpdateState::Available { version, .. } => trf("upd.available", &[("v", version)]),
            UpdateState::Failed => tr("upd.failed").to_string(),
            UpdateState::Downloading => tr("upd.downloading").to_string(),
            UpdateState::InstallFailed(e) => trf("upd.install_failed", &[("error", e)]),
        };
        ui.label(RichText::new(text).size(12.0).color(pal.text_dim));
    });
    toggle_row(ui, pal, tr("upd.auto"), tr("upd.auto_sub"), &mut s.check_updates);
    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
        if widgets::button(ui, pal, tr("about.website"), Kind::Secondary, true).clicked() {
            let _ = open::that(REPO_URL);
        }
        if widgets::button(ui, pal, tr("about.issues"), Kind::Secondary, true).clicked() {
            let _ = open::that(format!("{REPO_URL}/issues"));
        }
        if widgets::button(ui, pal, tr("about.privacy"), Kind::Secondary, true).clicked() {
            let _ = open::that(PRIVACY_URL);
        }
        // Changelog: loads the release notes from GitHub on first click, then toggles them.
        let log = widgets::button(ui, pal, tr("about.changelog"), Kind::Secondary, true);
        settings_find::mark(ui, tr("about.changelog"), log.rect);
        if log.clicked() {
            if changelog.is_some() {
                *changelog = None;
            } else {
                let slot = Arc::new(Mutex::new(ReleasesState::Loading));
                engine.fetch_releases(slot.clone());
                *changelog = Some(slot);
            }
        }
    });
    // The release notes fold open under the buttons (and shut again).
    let open = changelog.is_some();
    if let Some(slot) = widgets::last_some(ui.ctx(), Id::new("about_changelog_v"), changelog.clone()) {
        widgets::reveal(ui, Id::new("about_changelog"), open, |ui| {
            ui.add_space(10.0);
            release_notes(ui, pal, &slot.lock().clone());
        });
    }
    ui.add_space(14.0);
    field_label(ui, pal, tr("about.license_title"));
    ui.label(RichText::new(tr("about.license")).color(pal.text));
    if link(ui, pal, tr("about.view_license")).clicked() {
        open_doc("LICENSE.txt", &format!("{REPO_URL}/blob/main/LICENSE"));
    }
    ui.add_space(12.0);
    field_label(ui, pal, tr("about.credits_title"));
    if link(ui, pal, tr("about.inspired")).clicked() {
        let _ = open::that(INSPIRATION_URL);
    }
    ui.add_space(2.0);
    ui.label(RichText::new(tr("about.built_with")).color(pal.text));
    if link(ui, pal, tr("about.third_party")).clicked() {
        open_doc("THIRD-PARTY-LICENSES.txt", &format!("{REPO_URL}/blob/main/THIRD-PARTY-LICENSES.txt"));
    }
    // The programs the video pack runs are not part of Downtrail, so they are named with their
    // own licences and where their source is.
    if s.video_pack {
        ui.add_space(8.0);
        ui.label(RichText::new(tr("about.video_tools")).color(pal.text));
        ui.horizontal_wrapped(|ui| {
            for tool in crate::tools::ALL {
                if link(ui, pal, &format!("{} ({})", tool.name(), tool.licence())).clicked() {
                    let _ = open::that(tool.source());
                }
                ui.add_space(6.0);
            }
        });
    }
}

/// A length as "9:57" or "1:02:03".
fn clock_text(s: f64) -> String {
    let s = s.max(0.0) as u64;
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    } else {
        format!("{}:{:02}", s / 60, s % 60)
    }
}

/// The header of a section that folds: a chevron that turns over while open, the title, and
/// while it is shut a faint line saying what is inside. Click, Enter or Space toggles `open`.
fn disclosure(ui: &mut Ui, pal: &Palette, id: Id, title: &str, summary: &str, open: &mut bool) {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Button, true, *open, if *open { title.to_string() } else { format!("{title}, {summary}") }));
    if resp.clicked() {
        *open = !*open;
    }
    let ctx = ui.ctx().clone();
    let h = anim::bool_anim(&ctx, id.with("h"), resp.hovered(), 16.0);
    let o = anim::ease_in_out(anim::bool_anim(&ctx, id.with("o"), *open, 12.0));
    let p = ui.painter();
    if resp.has_focus() {
        widgets::focus_ring(p, rect, widgets::RADIUS, pal);
    }
    // The chevron and title sit on the dialog's left edge, like the labels above and below; the
    // hover tint reaches a little past it so the text keeps some room inside.
    p.rect_filled(rect.expand2(vec2(8.0, 0.0)), widgets::RADIUS, fade(pal.row_hover, h));
    // Points down while shut, up while open.
    let c = pos2(rect.left() + 5.0, rect.center().y);
    let s = 1.0 - 2.0 * o;
    let col = lerp_color(pal.text_dim, pal.text, h);
    p.add(egui::Shape::line(vec![pos2(c.x - 3.5, c.y - 1.8 * s), pos2(c.x, c.y + 1.8 * s), pos2(c.x + 3.5, c.y - 1.8 * s)], Stroke::new(1.5f32, col)));
    let t = paint_text(p, pos2(rect.left() + 18.0, rect.center().y), Align2::LEFT_CENTER, title, 13.0, lerp_color(pal.text_dim, pal.text, h), rect.width() - 30.0);
    // The summary fades out as the section opens.
    let fade_out = 1.0 - o;
    if fade_out > 0.01 {
        let x = t.right() + 12.0;
        paint_text(p, pos2(x, rect.center().y), Align2::LEFT_CENTER, summary, 12.0, fade(pal.text_faint, fade_out), (rect.right() - 8.0 - x).max(0.0));
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand);
}

/// Accent-coloured text that underlines on hover and acts like a link.
fn link(ui: &mut Ui, pal: &Palette, text: &str) -> Response {
    let hovered = ui.ctx().memory(|m| m.data.get_temp::<bool>(Id::new(("link_h", text))).unwrap_or(false));
    let mut rt = RichText::new(text).color(pal.accent_text);
    if hovered {
        rt = rt.underline();
    }
    let resp = ui.add(egui::Label::new(rt).sense(Sense::click()));
    ui.ctx().memory_mut(|m| m.data.insert_temp(Id::new(("link_h", text)), resp.hovered()));
    if resp.has_focus() {
        widgets::focus_ring(ui.painter(), resp.rect.expand(1.0), 4.0, pal);
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// What a link added without any dialog becomes (a paired phone's, `remote.rs`): the usual
/// folder and connections, a site rule's, sorting by type and the name template. `queue`
/// (else the rule's, else the main one) is where it waits when it doesn't `start`.
pub(crate) fn quick_options(url: String, name: Option<String>, s: &Settings, queue: Option<u64>, start: bool) -> Option<(crate::engine::AddOptions, u64)> {
    let AddResult::Add(req) = AddDialog::quick(url, name, Headers::new(), None, s, queue.unwrap_or(MAIN_QUEUE), None) else { return None };
    let options = crate::engine::AddOptions {
        url: req.urls.into_iter().next()?,
        after: req.after,
        file_name: req.name,
        save_dir: req.dir,
        connections: req.connections,
        queue_id: (!start).then_some(queue.unwrap_or(req.queue)),
        start,
        size_hint: None,
        resumable_hint: false,
        headers: req.headers,
        checksum: req.checksum,
        checksum_source: req.checksum_source,
        find_checksum: req.find_checksum,
        overwrite: req.overwrite,
    };
    Some((options, req.limit_kbps))
}

/// A QR code, always black on white with its quiet margin (a camera needs both, in any theme),
/// its squares on whole pixels.
fn qr_code(ui: &mut Ui, text: &str) {
    let Ok(code) = qrcode::QrCode::new(text.as_bytes()) else { return };
    let width = code.width();
    let cells = width + 8;
    let ppp = ui.ctx().pixels_per_point();
    let cell = (232.0 * ppp / cells as f32).floor().max(1.0) / ppp;
    let (rect, _) = ui.allocate_exact_size(egui::Vec2::splat(cell * cells as f32), Sense::hover());
    let origin = pos2((rect.min.x * ppp).round() / ppp, (rect.min.y * ppp).round() / ppp);
    let painter = ui.painter();
    painter.rect_filled(Rect::from_min_size(origin, rect.size()), widgets::RADIUS, egui::Color32::WHITE);
    for (i, colour) in code.to_colors().into_iter().enumerate() {
        if colour == qrcode::Color::Dark {
            let at = origin + vec2((i % width + 4) as f32, (i / width + 4) as f32) * cell;
            painter.rect_filled(Rect::from_min_size(at, egui::Vec2::splat(cell)), 0.0, egui::Color32::BLACK);
        }
    }
}

/// Opens a document shipped next to the executable (installer and zip), or its online copy.
fn open_doc(file: &str, url: &str) {
    let local = std::env::current_exe().ok().and_then(|exe| exe.parent().map(|d| d.join(file))).filter(|p| p.is_file());
    let _ = match local {
        Some(path) => open::that(path),
        None => open::that(url),
    };
}

fn toggle_row(ui: &mut Ui, pal: &Palette, title: &str, sub: &str, value: &mut bool) -> bool {
    let mut changed = false;
    let row = ui.horizontal(|ui| {
        // 20 clear between the words and the switch, however long "On"/"Off" are.
        let text_w = ui.available_width() - widgets::toggle_width(ui) - ui.spacing().item_spacing.x - 20.0;
        ui.allocate_ui_with_layout(vec2(text_w, 0.0), Layout::top_down(Align::Min), |ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            ui.label(RichText::new(title).color(pal.text));
            ui.label(RichText::new(sub).size(12.0).color(pal.text_dim));
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let r = widgets::toggle(ui, pal, value);
            let on = *value;
            r.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, on, title));
            if r.changed() {
                changed = true;
            }
        });
    });
    settings_find::mark(ui, title, row.response.rect);
    changed
}

fn input(text: &mut String) -> TextEdit<'_> {
    TextEdit::singleline(text)
        .desired_width(f32::INFINITY)
        .margin(Margin::symmetric(10, 7))
}

/// The `desired_width` of a path field that has "Browse" after it on the same row.
fn beside_browse(ui: &Ui) -> f32 {
    // 20: the field's own side margins, which `desired_width` leaves out.
    (ui.available_width() - widgets::button_width(ui, None, tr("add.browse")) - ui.spacing().item_spacing.x - 20.0).max(60.0)
}

pub(super) fn close_requested(ctx: &Context, open: bool, out: &ModalOut) -> bool {
    out.dismissed || (open && ctx.input(|i| i.key_pressed(Key::Escape)))
}

// Add download

pub struct AddRequest {
    /// The folder was typed or picked by hand, so it's one to offer again.
    pub dir_picked: bool,
    pub urls: Vec<String>,
    pub name: Option<String>,
    pub dir: PathBuf,
    pub connections: u8,
    pub queue: u64,
    pub start: bool,
    pub size: Option<u64>,
    pub resumable: bool,
    pub headers: Headers,
    /// Files picked out of a .zip: one per entry of `urls` (which all name the archive), and the
    /// folder they go in.
    pub zip: Vec<ZipJob>,
    pub zip_folder: String,
    /// Sort by type applies: each link's folder follows its file type (`dir` is the folder of
    /// a single link).
    pub sort: Option<Settings>,
    /// Expected checksum of a single link's file (normalized), if one was given.
    pub checksum: Option<String>,
    /// Where that checksum was found (None: typed in).
    pub checksum_source: Option<ChecksumSource>,
    /// Without a checksum, the engine may look for a published one.
    pub find_checksum: bool,
    /// Replace a file of the same name in the folder (else keep both, renaming the new one).
    pub overwrite: bool,
    /// Several links: checksums the page showed for some of them (link → hash).
    pub page_checksums: std::collections::HashMap<String, String>,
    /// Several links: a name for each from the name template (None: the server's name).
    pub names: Vec<Option<String>>,
    /// Speed limit from a site rule (KB/s; 0: none).
    pub limit_kbps: u64,
    /// When it finishes (see `DownloadRecord::after`).
    pub after: u8,
    /// Start at this time (Unix seconds) instead of now (`start` is then false).
    pub start_at: Option<i64>,
    /// Added without the dialog (`AddDialog::quick`): the toast says so and offers Undo.
    pub silent: bool,
    /// The links are a stream or a video page, with the quality picked.
    pub media: Option<MediaPick>,
    /// The title of the page the links were on (empty: not known).
    pub page_title: String,
    /// Several links kept as one group, with this name.
    pub group: Option<String>,
}

/// What was picked for a stream (HLS or DASH) or a video-site page.
#[derive(Clone, Debug)]
pub enum MediaPick {
    Stream { choice: StreamChoice, quality: String },
    Video { choice: StreamChoice, quality: String, est: u64 },
}

pub enum AddResult {
    None,
    Cancel,
    /// Open Settings → Video (the dialog stays).
    VideoSettings,
    Add(AddRequest),
    /// Show a download that is already in the list (and close the dialog).
    Show(u64),
}

pub struct AddDialog {
    pub open: bool,
    pub visible: bool,
    /// The button that added the download(s), on screen: the new rows fly out of it.
    pub launched_from: Option<Rect>,
    urls: String,
    /// The name template from Settings (empty: off).
    template: String,
    /// Site rules from Settings, the site of the rule applied (if any), and its speed limit.
    rules: Vec<crate::model::SiteRule>,
    rule_applied: Option<String>,
    rule_limit: u64,
    /// The usual folder, connections and queue, to go back to when a rule is undone.
    usual: (String, u8, u64),
    /// When it finishes (0 nothing, 1 open, 2 show in folder, 3 run the command).
    after: u8,
    /// Settings allow running a command after a download, and one is set.
    can_run: bool,
    name: String,
    name_edited: bool,
    dir: String,
    connections: u8,
    queue: u64,
    probe: Arc<Mutex<ProbeState>>,
    probed_for: String,
    last_edit: f64,
    focused: bool,
    card_key: u8,
    card_since: f64,
    headers: Headers,
    /// Settings for "sort by type", while it is on and the folder hasn't been changed by hand.
    sort: Option<Settings>,
    /// A site rule chose the folder, so sorting by name or type leaves it alone.
    rule_folder: bool,
    /// The links last checked against the list, and the downloads that already have them.
    dups: (String, Vec<(u64, String)>),
    checksum: String,
    /// Looking for the link's published checksum.
    lookup: Arc<Mutex<ChecksumLookup>>,
    /// The checksum filled in from that lookup, and where it was found.
    checksum_auto: Option<(String, ChecksumSource)>,
    /// The user emptied the filled-in checksum: don't fill or look again.
    checksum_cleared: bool,
    overwrite: bool,
    /// Several links become one group in the list, under this name (empty: the suggested one).
    group_on: bool,
    group_name: String,
    /// Several links from a page: the checksum it showed for each (link → hash).
    page_checksums: std::collections::HashMap<String, String>,
    page_title: String,
    /// Start at a time of day instead of now.
    at_on: bool,
    at_h: u8,
    at_m: u8,
    /// Days after the next time the clock shows `at_h:at_m`.
    at_day: u16,
    /// Folders picked before, the latest first, and whether this one was picked.
    recent: Vec<String>,
    dir_picked: bool,
    /// What the folder has to say: which folder and file, when it was asked, and the answer
    /// (free space, whether the file is there), filled in off the UI thread.
    free: (String, f64, Arc<Mutex<(Option<u64>, bool)>>),
    /// The web page that sent these links (`integration::Sender::Page`), if one did.
    sent_by: Option<String>,
    /// Several links show as a list to tick (links sent from a page, Send to, a drop), until
    /// the user switches to editing them as text.
    list: bool,
    /// The user chose to edit the links as text: links arriving later don't switch back.
    text_chosen: bool,
    /// Links in the list that are unticked: they're left out.
    off: std::collections::HashSet<String>,
    /// The list shows only this type (None: every type).
    list_filter: Option<Category>,
    /// The list's filter box (shown for more than a handful of links).
    list_query: String,
    /// Whether the filter box had the keyboard when the last frame ended (egui drops focus on
    /// Esc before the dialog sees the key, so the dialog has to remember it).
    list_query_focus: bool,
    /// The links last checked against your downloads, and which of them are in it.
    list_dups: (String, std::collections::HashSet<String>),
    /// Links in your downloads that were unticked once already: ticking one again sticks.
    list_dups_off: std::collections::HashSet<String>,
    /// Sizes for the rows in view.
    sizes: SizeProbes,
    /// What the engine found behind the link: a stream, a video, a playlist.
    media: Arc<Mutex<MediaState>>,
    /// The link the media lookup was started for.
    media_for: String,
    /// The video pack's switch as last seen: a change redoes a lookup that came to nothing.
    media_pack: bool,
    /// The "More options" section is open.
    more_open: bool,
    /// The quality chip chosen (an index into the choices shown).
    media_pick: usize,
    /// The links in the list are video pages (from a playlist): one quality applies to all.
    list_media: bool,
    /// What was read of a remote .zip's contents.
    zip: Arc<Mutex<ZipListing>>,
    /// The archive being picked from, and its files by the key each has in the list. Empty
    /// unless the list shows an archive's files.
    zip_url: String,
    zip_jobs: std::collections::HashMap<String, ZipJob>,
    /// Files of the archive that can't be fetched.
    zip_skipped: usize,
    thumbs: thumbs::Thumbs,
    /// A playlist video's link to the address of its picture.
    thumb_urls: std::collections::HashMap<String, String>,
    /// Titles (and lengths in seconds) of the videos in such a list, by link.
    titles: std::collections::HashMap<String, (String, Option<f64>)>,
    /// A link in the dialog asked for Settings → Video.
    want_video_settings: bool,
    /// "Load more" was clicked on the playlist shown.
    want_more_videos: bool,
}

/// Sizes for the link list's rows, asked a few at a time as rows scroll into view. Each link is
/// asked once; leaving the dialog stops what is still waiting.
struct SizeProbes {
    /// link → its size, once answered (None: the server didn't say).
    sizes: Arc<Mutex<std::collections::HashMap<String, Option<u64>>>>,
    asked: std::collections::HashSet<String>,
    gate: Arc<tokio::sync::Semaphore>,
    stop: tokio_util::sync::CancellationToken,
}

impl SizeProbes {
    fn new() -> Self {
        Self {
            sizes: Arc::new(Mutex::new(std::collections::HashMap::new())),
            asked: std::collections::HashSet::new(),
            gate: Arc::new(tokio::sync::Semaphore::new(4)),
            stop: tokio_util::sync::CancellationToken::new(),
        }
    }

    fn ask(&mut self, engine: &Engine, url: &str, headers: &Headers) {
        if self.asked.insert(url.to_string()) {
            engine.probe_size(url.to_string(), headers.clone(), self.gate.clone(), self.stop.clone(), self.sizes.clone());
        }
    }

    /// None: not answered yet. Some(None): answered without a size.
    fn get(&self, url: &str) -> Option<Option<u64>> {
        self.sizes.lock().get(url).copied()
    }

    fn waiting(&self) -> bool {
        self.asked.len() > self.sizes.lock().len()
    }
}

impl Drop for SizeProbes {
    fn drop(&mut self) {
        self.stop.cancel();
    }
}

/// The link list shows a filter box above this many links.
const FILTER_FROM: usize = 8;

/// How an expected checksum is described: "SHA-256 from SHA256SUMS", "MD5 you entered".
pub(crate) fn checksum_what(algo: &str, source: Option<&ChecksumSource>) -> String {
    match source {
        None => trf("ck.typed", &[("algo", &algo)]),
        Some(s) => {
            let src = match s {
                ChecksumSource::Server => tr("ck.server").to_string(),
                ChecksumSource::GitHub => "GitHub".to_string(),
                ChecksumSource::File(f) => f.clone(),
                ChecksumSource::Page => tr("ck.page").to_string(),
            };
            trf("ck.from", &[("algo", &algo), ("source", &src)])
        }
    }
}

/// The links in the text, with ranges like `photo[001-120].jpg` expanded (up to
/// `util::MAX_LINKS` in all).
fn parse_urls(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for l in text
        .split(|c: char| c.is_whitespace())
        .map(str::trim)
        .filter(|l| l.starts_with("http://") || l.starts_with("https://") || crate::ftp::is_ftp(l))
    {
        let room = util::MAX_LINKS.saturating_sub(out.len());
        if room == 0 {
            break;
        }
        out.extend(util::expand_link_pattern(l, room));
    }
    out
}

/// How many links were typed or pasted, before ranges are expanded.
fn typed_links(text: &str) -> usize {
    text.split(|c: char| c.is_whitespace())
        .filter(|l| l.starts_with("http://") || l.starts_with("https://") || crate::ftp::is_ftp(l))
        .count()
}

impl AddDialog {
    pub fn new(text: String, name: Option<String>, headers: Headers, s: &Settings, queue: u64) -> Self {
        Self {
            open: true,
            visible: true,
            template: s.name_template.trim().to_string(),
            rules: s
                .site_rules
                .iter()
                .map(|r| {
                    let mut r = r.clone();
                    if !r.folder.trim().is_empty() {
                        r.folder = s.rule_folder(&r.folder).display().to_string();
                    }
                    r
                })
                .collect(),
            rule_applied: None,
            rule_limit: 0,
            usual: (s.download_dir.display().to_string(), s.connections, queue),
            after: 0,
            can_run: s.allow_commands && !s.after_command.trim().is_empty(),
            name_edited: name.is_some(),
            name: name.unwrap_or_default(),
            dir: s.download_dir.display().to_string(),
            connections: s.connections,
            queue,
            probe: Arc::new(Mutex::new(ProbeState::Idle)),
            probed_for: String::new(),
            last_edit: f64::NEG_INFINITY,
            focused: false,
            card_key: 255,
            card_since: 0.0,
            headers,
            sort: (s.sort_by_type || !s.file_rules.is_empty()).then(|| s.clone()),
            rule_folder: false,
            dups: (String::new(), Vec::new()),
            checksum: String::new(),
            lookup: Arc::new(Mutex::new(ChecksumLookup::Idle)),
            checksum_auto: None,
            checksum_cleared: false,
            overwrite: s.replace_existing,
            page_checksums: std::collections::HashMap::new(),
            page_title: String::new(),
            launched_from: None,
            at_on: false,
            at_h: 2,
            at_m: 0,
            at_day: 0,
            recent: s.recent_folders.clone(),
            dir_picked: false,
            free: (String::new(), 0.0, Default::default()),
            sent_by: None,
            list: parse_urls(&text).len() > 1,
            text_chosen: false,
            off: std::collections::HashSet::new(),
            list_filter: None,
            list_query: String::new(),
            list_query_focus: false,
            list_dups: (String::new(), std::collections::HashSet::new()),
            list_dups_off: std::collections::HashSet::new(),
            sizes: SizeProbes::new(),
            media: Arc::new(Mutex::new(MediaState::Idle)),
            media_for: String::new(),
            media_pack: false,
            more_open: false,
            media_pick: 0,
            list_media: false,
            zip: Arc::new(Mutex::new(ZipListing::Idle)),
            zip_url: String::new(),
            zip_jobs: Default::default(),
            zip_skipped: 0,
            thumbs: Default::default(),
            thumb_urls: Default::default(),
            titles: std::collections::HashMap::new(),
            want_video_settings: false,
            want_more_videos: false,
            group_on: true,
            group_name: String::new(),
            urls: text,
        }
    }

    /// In the link list, links already in your downloads start unticked (once: ticking one
    /// again adds it again).
    fn mark_added_before(&mut self, engine: &Engine, all: &[String]) {
        let key = all.join("\n");
        if self.list_dups.0 == key {
            return;
        }
        let found = engine.existing_links(all);
        for u in &found {
            if self.list_dups_off.insert(u.clone()) {
                self.off.insert(u.clone());
            }
        }
        self.list_dups = (key, found);
    }

    /// Links to show unticked (the extension sends a page's other file links this way).
    pub fn untick(&mut self, links: Vec<String>) {
        self.off.extend(links);
    }

    /// Links in this dialog came from a web page (named in the dialog).
    pub fn set_sent_by(&mut self, site: String) {
        self.sent_by = Some(site);
    }

    /// The title of the page these links were on.
    pub fn set_page_title(&mut self, title: String) {
        self.page_title = title;
    }

    /// Checksums the page showed for several of its links ("Download all links").
    pub fn set_page_checksums(&mut self, checksums: Vec<(String, String)>) {
        self.page_checksums = checksums.into_iter().collect();
    }

    /// A checksum found before the dialog looked (the download page's, from the extension).
    pub fn set_found_checksum(&mut self, hash: String, source: ChecksumSource) {
        if self.checksum.trim().is_empty() {
            self.checksum = hash.clone();
            self.checksum_auto = Some((hash, source));
        }
    }

    pub fn append(&mut self, text: &str) {
        if !self.urls.trim().is_empty() {
            self.urls.push('\n');
        }
        self.urls.push_str(text);
        if !self.text_chosen && parse_urls(&self.urls).len() > 1 {
            self.list = true;
        }
    }

    /// A site rule's folder, connections, queue and speed limit.
    fn apply_rule(&mut self, r: &crate::model::SiteRule) {
        if !r.folder.trim().is_empty() {
            self.dir = r.folder.trim().to_string();
            self.rule_folder = true;
        }
        if r.connections > 0 {
            self.connections = r.connections;
        }
        if let Some(q) = r.queue {
            self.queue = q;
        }
        self.rule_limit = r.limit_kbps;
        self.rule_applied = Some(r.site.clone());
    }

    /// What the dialog would add for one link if nothing in it were changed: the usual folder,
    /// connections and queue, a site rule's, sorting by type and the name template. For a link
    /// that starts without the dialog (Settings → Integration, `silent_start`).
    pub fn quick(url: String, name: Option<String>, headers: Headers, checksum: Option<String>, s: &Settings, queue: u64, cli: Option<&crate::cli::CliAdd>) -> AddResult {
        let mut d = Self::new(url.clone(), name, headers, s, queue);
        if let Some(r) = crate::model::rule_for(&d.rules, &url).cloned() {
            d.apply_rule(&r);
        }
        if let Some(sort) = d.sort.as_ref().filter(|_| !d.rule_folder) {
            let guess = Some(d.name.trim()).filter(|n| !n.is_empty()).map(String::from).or_else(|| util::filename_from_url(&url));
            d.dir = sort.folder_for(&guess.unwrap_or_default()).display().to_string();
        }
        if let Some(hash) = checksum {
            d.set_found_checksum(hash, ChecksumSource::Page);
        }
        if let Some(c) = cli {
            d.apply_cli(c, None);
        }
        d.build(&[url], true, &ProbeState::Idle, &ChecksumLookup::Idle)
    }

    /// What the command line asked for (`--folder` and so on), over the usual choices and a
    /// site rule's. `queue`: the queue `--queue` named.
    pub fn apply_cli(&mut self, c: &crate::cli::CliAdd, queue: Option<u64>) {
        // The rule first: once marked as applied, the dialog doesn't lay it over these.
        let first = parse_urls(&self.urls).into_iter().next();
        if let Some(r) = first.and_then(|u| crate::model::rule_for(&self.rules, &u).cloned()) {
            if self.rule_applied.is_none() {
                self.apply_rule(&r);
            }
        }
        if let Some(folder) = &c.folder {
            self.dir = folder.display().to_string();
            // Keeps sorting by type from moving it.
            self.rule_folder = true;
        }
        if let Some(n) = c.connections {
            self.connections = n;
        }
        if let Some(q) = queue {
            self.queue = q;
        }
        if let Some(hash) = &c.checksum {
            // As if typed: it isn't one a page showed.
            self.checksum = hash.clone();
            self.checksum_auto = None;
        }
    }

    /// Back to the usual folder, connections and queue (a rule was undone or no longer fits).
    fn undo_rule(&mut self) {
        self.dir = self.usual.0.clone();
        self.connections = self.usual.1;
        self.queue = self.usual.2;
        self.rule_limit = 0;
        self.rule_applied = None;
        self.rule_folder = false;
    }

    /// Names from the template, one per link (None where there's no name to start from, or
    /// no template).
    fn template_names(&self, urls: &[String]) -> Vec<Option<String>> {
        if self.template.is_empty() {
            return vec![None; urls.len()];
        }
        urls.iter()
            .enumerate()
            .map(|(i, u)| {
                let base = if urls.len() == 1 && !self.name.trim().is_empty() {
                    Some(self.name.trim().to_string())
                } else {
                    util::filename_from_url(u)
                };
                base.map(|b| util::apply_name_template(&self.template, &b, i + 1, urls.len(), u))
            })
            .collect()
    }

    /// The quality choices for videos picked from a playlist (their own are only known one by one).
    fn playlist_choices() -> [(StreamChoice, &'static str); 5] {
        [
            (StreamChoice::Best, "add.media_best"),
            (StreamChoice::Height(1080), ""),
            (StreamChoice::Height(720), ""),
            (StreamChoice::Height(480), ""),
            (StreamChoice::AudioOnly, "add.media_audio"),
        ]
    }

    /// The stream or video these links are, with the chosen quality.
    /// Turns the list of links into the list of an archive's files.
    fn show_zip(&mut self, url: String, files: Vec<ZipJob>, skipped: usize) {
        self.zip_url = url;
        self.zip_skipped = skipped;
        let mut keys = Vec::with_capacity(files.len());
        for (i, f) in files.into_iter().enumerate() {
            // The part after # is never sent; it only tells the rows apart.
            let key = format!("{}#zip={i}", self.zip_url.split('#').next().unwrap_or_default());
            self.titles.insert(key.clone(), (f.name.clone(), None));
            self.sizes.asked.insert(key.clone());
            self.sizes.sizes.lock().insert(key.clone(), Some(f.size));
            self.zip_jobs.insert(key.clone(), f);
            keys.push(key);
        }
        self.urls = keys.join("\n");
        self.list = true;
        self.text_chosen = false;
        self.off.clear();
    }

    fn leave_zip(&mut self) {
        self.zip_jobs.clear();
        *self.zip.lock() = ZipListing::Idle;
        self.list = false;
        self.off.clear();
        self.list_filter = None;
        self.list_query.clear();
    }

    /// The folder an archive's files go in: its name without ".zip".
    fn zip_folder(&self) -> String {
        let name = util::filename_from_url(&self.zip_url).unwrap_or_default();
        let stem = match name.len().checked_sub(4) {
            Some(at) if name.is_char_boundary(at) && name[at..].eq_ignore_ascii_case(".zip") => &name[..at],
            _ => &name,
        };
        let stem = util::sanitize_filename(stem);
        if stem.is_empty() { "archive".to_string() } else { stem }
    }

    /// For one link to a .zip on a server that sends parts: offers to choose from what is inside.
    fn zip_block(&mut self, ui: &mut Ui, pal: &Palette, engine: &Engine, urls: &[String], probe: &ProbeState) {
        let [url] = urls else { return };
        let ProbeState::Done(u, Ok(info)) = probe else { return };
        let is_zip = |n: &str| n.split(['?', '#']).next().unwrap_or_default().to_ascii_lowercase().ends_with(".zip");
        let zip = is_zip(url) || info.file_name.as_deref().is_some_and(is_zip);
        if u != url || !zip || info.page || crate::ftp::is_ftp(url) {
            return;
        }
        let state = self.zip.lock().clone();
        let note = |ui: &mut Ui, text: &str, color| {
            ui.label(RichText::new(text).size(12.0).color(color));
        };
        ui.add_space(6.0);
        match state {
            _ if !info.resumable => note(ui, tr("zip.no_range"), pal.text_dim),
            ZipListing::Looking(z) if z == *url => {
                note(ui, tr("zip.reading"), pal.text_dim);
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(250));
            }
            ZipListing::Failed(z, why) if z == *url => note(ui, tr(why), pal.warning),
            _ => {
                if widgets::button(ui, pal, tr("zip.choose"), Kind::Secondary, true).clicked() {
                    engine.list_zip(url.clone(), self.headers.clone(), self.zip.clone());
                }
            }
        }
    }

    fn media_pick_now(&self, urls: &[String]) -> Option<MediaPick> {
        if self.list_media {
            let (choice, _) = Self::playlist_choices()[self.media_pick.min(4)];
            let quality = match choice {
                StreamChoice::Height(h) => format!("{h}p"),
                StreamChoice::AudioOnly => "audio".into(),
                StreamChoice::Best => String::new(),
            };
            return Some(MediaPick::Video { choice, quality, est: 0 });
        }
        let [url] = urls else { return None };
        match &*self.media.lock() {
            MediaState::Stream(u, info) if u == url => {
                let q = info.qualities.get(self.media_pick).or(info.qualities.first())?;
                let quality = if q.choice == StreamChoice::AudioOnly { "audio".to_string() } else { q.label.clone() };
                Some(MediaPick::Stream { choice: q.choice, quality })
            }
            MediaState::Video(u, info) if u == url => {
                let q = info.qualities.get(self.media_pick).or(info.qualities.first())?;
                let quality = if q.choice == StreamChoice::AudioOnly { "audio".to_string() } else { q.label.clone() };
                Some(MediaPick::Video { choice: q.choice, quality, est: q.est_bytes.unwrap_or(0) })
            }
            _ => None,
        }
    }

    /// What a group of these links is called unless the user says otherwise: the page they
    /// were on, the archive they come out of, or what their file names share.
    fn suggested_group(&self, urls: &[String]) -> String {
        if !self.page_title.trim().is_empty() {
            return self.page_title.trim().chars().take(80).collect();
        }
        if !self.zip_jobs.is_empty() {
            return util::filename_from_url(&self.zip_url).unwrap_or_default();
        }
        let names: Vec<String> = urls
            .iter()
            .filter_map(|u| self.titles.get(u).map(|(t, _)| t.clone()).or_else(|| util::filename_from_url(u)))
            .map(|n| n.rsplit_once('.').map_or(n.clone(), |(stem, _)| stem.to_string()))
            .collect();
        let host = urls.first().and_then(|u| reqwest::Url::parse(u).ok()).and_then(|u| u.host_str().map(str::to_string)).unwrap_or_default();
        super::groups::suggest_name(&names, &host)
    }

    /// The file name for a video: its title, ending in the type it will most likely have.
    fn video_file_name(title: &str, choice: StreamChoice) -> String {
        let ext = if choice == StreamChoice::AudioOnly { "m4a" } else { "mp4" };
        format!("{}.{ext}", title.trim())
    }

    fn build(&self, urls: &[String], start: bool, probe: &ProbeState, lookup: &ChecksumLookup) -> AddResult {
        let (size, resumable) = match probe {
            ProbeState::Done(u, Ok(info)) if urls.len() == 1 && *u == urls[0] => (info.size, info.resumable),
            _ => (None, false),
        };
        let checksum = if urls.len() == 1 { util::parse_checksum(&self.checksum) } else { None };
        let checksum_source = match (&checksum, &self.checksum_auto) {
            (Some(c), Some((h, s))) if c == h => Some(s.clone()),
            _ => None,
        };
        // Several links: each is looked up after it's added. One link: only if the dialog's
        // own lookup hasn't finished (and the user didn't clear what it found).
        let find_checksum = urls.len() > 1
            || (checksum.is_none() && !self.checksum_cleared && !matches!(lookup, ChecksumLookup::Done(u, _) if *u == urls[0]));
        let start_at = self.at_on.then(|| self.start_time());
        let media = self.media_pick_now(urls);
        // A stream or a video has no file of its own to size or checksum.
        let (size, resumable, find_checksum) = if media.is_some() { (None, false, false) } else { (size, resumable, find_checksum) };
        let checksum = if media.is_some() { None } else { checksum };
        let checksum_source = if media.is_some() { None } else { checksum_source };
        // Files out of an archive: each is a download of the archive's link, with its place in it.
        let zip: Vec<ZipJob> = urls.iter().filter_map(|u| self.zip_jobs.get(u).cloned()).collect();
        let zipped = !zip.is_empty();
        // Videos from a playlist are named after their titles.
        let names = match (&media, self.list_media) {
            (Some(MediaPick::Video { choice, .. }), true) => urls
                .iter()
                .map(|u| self.titles.get(u).map(|(t, _)| Self::video_file_name(t, *choice)))
                .collect(),
            _ if urls.len() > 1 => self.template_names(urls),
            _ => Vec::new(),
        };
        let group = (urls.len() > 1 && self.group_on).then(|| match self.group_name.trim() {
            "" => self.suggested_group(urls),
            name => name.to_string(),
        });
        AddResult::Add(AddRequest {
            group,
            dir_picked: self.dir_picked,
            start_at,
            silent: false,
            page_title: self.page_title.clone(),
            media,
            urls: if zipped { vec![self.zip_url.clone(); zip.len()] } else { urls.to_vec() },
            zip_folder: if zipped { self.zip_folder() } else { String::new() },
            zip,
            name: if zipped {
                None
            } else if urls.len() == 1 && !self.name_edited && !self.template.is_empty() {
                self.template_names(urls).into_iter().next().flatten()
            } else {
                (urls.len() == 1 && !self.name.trim().is_empty()).then(|| self.name.trim().to_string())
            },
            names,
            limit_kbps: if self.rule_applied.is_some() { self.rule_limit } else { 0 },
            after: self.after,
            dir: PathBuf::from(self.dir.trim()),
            connections: self.connections,
            queue: self.queue,
            start: start && start_at.is_none(),
            size: if zipped { None } else { size },
            resumable: resumable && !zipped,
            headers: self.headers.clone(),
            sort: if zipped || self.rule_folder { None } else { self.sort.clone() },
            checksum: if zipped { None } else { checksum },
            checksum_source: if zipped { None } else { checksum_source },
            find_checksum: find_checksum && !zipped,
            overwrite: self.overwrite,
            page_checksums: self.page_checksums.iter().filter(|(u, _)| urls.contains(u)).map(|(u, h)| (u.clone(), h.clone())).collect(),
        })
    }

    /// When "Later" starts it.
    fn start_time(&self) -> i64 {
        util::clock_time_after(self.at_h, self.at_m, self.at_day, chrono::Local::now())
    }

    /// "Today 14:00", "Tomorrow 02:00", or the date for one further off.
    fn start_text(&self) -> String {
        let at = self.start_time();
        let today = chrono::Local::now().date_naive();
        let days = chrono::TimeZone::timestamp_opt(&chrono::Local, at, 0).single().map(|t| (t.date_naive() - today).num_days());
        let time = util::clock_time(at);
        match days {
            Some(0) => trf("add.today", &[("time", &time)]),
            Some(1) => trf("sb.tomorrow", &[("time", &time)]),
            _ => super::details::short_datetime(at),
        }
    }

    pub fn show(&mut self, ctx: &Context, pal: &Palette, engine: &Engine, queues: &[Queue]) -> AddResult {
        let now = ctx.input(|i| i.time);
        let all_urls = parse_urls(&self.urls);
        let mut all_urls = all_urls;
        if self.zip_jobs.is_empty() {
            let ready = match &*self.zip.lock() {
                ZipListing::Ready(u, files, skipped) if all_urls.len() == 1 && all_urls[0] == *u => Some((u.clone(), files.clone(), *skipped)),
                _ => None,
            };
            if let Some((url, files, skipped)) = ready {
                self.show_zip(url, files, skipped);
                all_urls = parse_urls(&self.urls);
            }
        }
        let zipped = !self.zip_jobs.is_empty();
        let list_mode = self.list && (all_urls.len() > 1 || zipped);
        if list_mode {
            self.mark_added_before(engine, &all_urls);
        }
        // Links unticked in the list are left out of everything below.
        let urls: Vec<String> = if list_mode { all_urls.iter().filter(|u| !self.off.contains(*u)).cloned().collect() } else { all_urls.clone() };
        // A site rule for the (first) link: its folder, connections, queue and limit.
        let rule = urls.first().and_then(|u| crate::model::rule_for(&self.rules, u)).cloned();
        match (&rule, &self.rule_applied) {
            (Some(r), applied) if applied.as_deref() != Some(r.site.as_str()) && applied.as_deref() != Some("-") => self.apply_rule(r),
            (None, Some(applied)) if applied != "-" => self.undo_rule(),
            _ => {}
        }
        if !zipped && urls.len() == 1 && urls[0] != self.probed_for && now - self.last_edit > 0.45 {
            // A checksum found for the previous link doesn't belong to this one (the first link
            // keeps one handed over with it).
            let first = self.probed_for.is_empty();
            self.probed_for = urls[0].clone();
            if let Some((h, _)) = self.checksum_auto.take_if(|_| !first) {
                if self.checksum.trim().eq_ignore_ascii_case(&h) {
                    self.checksum.clear();
                }
            }
            self.checksum_cleared = false;
            // What was found behind the previous link doesn't belong to this one.
            if !self.list_media {
                *self.media.lock() = MediaState::Idle;
                self.media_for.clear();
                self.media_pick = 0;
            }
            engine.probe(urls[0].clone(), self.headers.clone(), self.probe.clone(), self.lookup.clone());
        }
        let probe = self.probe.lock().clone();
        // The video pack was switched on or off (Settings opened from here): ask again.
        let pack = engine.video_pack_on();
        if pack != self.media_pack {
            self.media_pack = pack;
            if matches!(*self.media.lock(), MediaState::PackOff(_) | MediaState::NotFound(..)) {
                self.media_for.clear();
            }
        }
        // A playlist link or a web page: look for a stream or video behind it.
        if !self.list_media && !zipped && urls.len() == 1 {
            if let ProbeState::Done(u, Ok(info)) = &probe {
                if *u == urls[0] && self.media_for != *u {
                    self.media_for = u.clone();
                    engine.look_for_media(u.clone(), self.headers.clone(), info.clone(), self.media.clone());
                }
            }
        }
        if std::mem::take(&mut self.want_more_videos) && !self.list_media {
            engine.load_more_playlist(self.media_for.clone(), self.headers.clone(), self.media.clone());
        }
        let media = self.media.lock().clone();
        let lookup = self.lookup.lock().clone();
        if let ChecksumLookup::Done(u, Some(found)) = &lookup {
            if urls.len() == 1 && *u == urls[0] && self.checksum.trim().is_empty() && !self.checksum_cleared && self.checksum_auto.is_none() {
                self.checksum = found.0.clone();
                self.checksum_auto = Some(found.clone());
            }
        }
        // A video is saved under its title.
        let video_title = match &media {
            MediaState::Video(u, info) if urls.len() == 1 && *u == urls[0] && !info.title.trim().is_empty() => Some(info.title.clone()),
            _ => None,
        };
        if let ProbeState::Done(u, Ok(info)) = &probe {
            if urls.len() == 1 && *u == urls[0] && !self.name_edited {
                if let Some(title) = &video_title {
                    let choice = match self.media_pick_now(&urls) {
                        Some(MediaPick::Video { choice, .. }) => choice,
                        _ => StreamChoice::Best,
                    };
                    let want = Self::video_file_name(title, choice);
                    if self.name != want {
                        self.name = want;
                    }
                } else if let Some(n) = &info.file_name {
                    // A stream's playlist name ("master.m3u8") isn't the file's: the extension
                    // follows what the pieces are (.ts, .mp4) once it starts.
                    let is_stream = matches!(&media, MediaState::Stream(m, _) if *m == urls[0]);
                    let n = match std::path::Path::new(n).extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase).as_deref() {
                        Some("m3u8" | "m3u" | "mpd") if is_stream => std::path::Path::new(n).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| n.clone()),
                        _ => n.clone(),
                    };
                    if self.name != n {
                        self.name = n;
                    }
                }
            }
        }

        // Sorting by type: the folder follows the file name until it's changed by hand.
        let mut sorted_into = None;
        if let Some(s) = self.sort.as_ref().filter(|_| !self.rule_folder) {
            let dir = match urls.as_slice() {
                [url] => {
                    let name = Some(self.name.trim()).filter(|n| !n.is_empty()).map(String::from).or_else(|| util::filename_from_url(url));
                    let name = name.unwrap_or_default();
                    sorted_into = match s.file_rule(&name) {
                        Some(r) => Some((false, r.folder.trim().to_string())),
                        None => s.type_folder(Category::from_file_name(&name)).filter(|_| s.sort_by_type).map(|f| (true, f)),
                    };
                    s.folder_for(&name)
                }
                _ => s.download_dir.clone(),
            };
            let dir = dir.display().to_string();
            if self.dir != dir {
                self.dir = dir;
            }
        }

        // Links already in the list (checked when the links change, not every frame).
        let key = urls.join("\n");
        if self.dups.0 != key {
            let found = if urls.is_empty() { Vec::new() } else { engine.existing(&urls) };
            self.dups = (key, found);
        }

        let mut result = AddResult::None;
        let open = self.open;
        let out = modal(ctx, pal, Id::new("add_dialog"), open, 540.0, widgets::Icon::NavDown, tr("add.title"), |ui| {
            // The fields scroll when the window is too short for all of them; the buttons below
            // stay in view.
            let body_max = (ui.ctx().screen_rect().height() - 230.0).max(160.0);
            // min_scrolled_height: without it a first opening is only as tall as the frame before
            // allowed, and the dialog stretches downwards step by step.
            let cue_id = Id::new("add_cue");
            let mut area = ScrollArea::vertical().id_salt("add_body").max_height(body_max).min_scrolled_height(body_max).auto_shrink([false, true]);
            if let Some(y) = widgets::take_scroll_jump(ui.ctx(), cue_id) {
                area = area.vertical_scroll_offset(y);
            }
            let body = area.show(ui, |ui| {
            let lbl_add_links = field_label(ui, pal, tr(if zipped { "zip.files" } else if list_mode { "add.links_list" } else { "add.links" }));
            if list_mode {
                self.link_list(ui, pal, engine, &all_urls);
                self.focused = true;
            } else {
            // One link per line, never wrapped: a long one runs past the edge (scroll sideways,
            // like an address bar) instead of making the dialog taller. At most 4 lines show.
            let links_id = Id::new("add_links");
            // One line for one link; it grows as lines are added.
            let link_rows = self.urls.split('\n').count().clamp(1, 4);
            let focused = ui.memory(|m| m.has_focus(links_id));
            let vis = ui.visuals().clone();
            let font = egui::TextStyle::Body.resolve(ui.style());
            let row_h = ui.fonts(|f| f.row_height(&font));
            let text_col = vis.text_color();
            let stroke = if focused { vis.selection.stroke } else { vis.widgets.inactive.bg_stroke };
            // A frame's size includes its border, and the focused one is thinner: the padding
            // makes up the difference, or the box and the dialog shrink when it takes focus.
            let pad = vis.widgets.inactive.bg_stroke.width - stroke.width;
            let resp = Frame::default()
                .fill(vis.extreme_bg_color)
                .stroke(stroke)
                .corner_radius(vis.widgets.inactive.corner_radius)
                .inner_margin(egui::Margin::symmetric(10 + pad as i8, 8 + pad as i8))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ScrollArea::both()
                        .id_salt("add_links_scroll")
                        .max_height(row_h * 4.0 + 2.0)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            let mut layouter = |ui: &Ui, text: &str, _wrap: f32| {
                                let job = egui::text::LayoutJob::simple(text.to_owned(), font.clone(), text_col, f32::INFINITY);
                                ui.fonts(|f| f.layout_job(job))
                            };
                            ui.add(
                                TextEdit::multiline(&mut self.urls)
                                    .id(links_id)
                                    .frame(false)
                                    .desired_rows(link_rows)
                                    .desired_width(f32::INFINITY)
                                    .margin(Margin::ZERO)
                                    .hint_text(widgets::hint(pal, "https://example.com/file.zip"))
                                    .layouter(&mut layouter),
                            )
                        })
                        .inner
                })
                .inner;
            let resp = widgets::named(resp, tr("add.links")).labelled_by(lbl_add_links.id);
            if !self.focused {
                resp.request_focus();
                self.focused = true;
            }
            if resp.changed() {
                self.last_edit = now;
            }
            }
            // Several links: a list to tick, or the plain text to edit.
            if zipped {
                if link(ui, pal, tr("zip.back")).clicked() {
                    self.urls = self.zip_url.clone();
                    self.leave_zip();
                }
            } else if all_urls.len() > 1 {
                let label = if list_mode { tr("add.as_text") } else { tr("add.as_list") };
                if link(ui, pal, label).clicked() {
                    if list_mode {
                        // Editing as text keeps only the ticked links.
                        self.urls = urls.join("\n");
                        self.off.clear();
                        self.list = false;
                        self.text_chosen = true;
                    } else {
                        self.list = true;
                        self.text_chosen = false;
                    }
                }
            }
            // Notes below fold open and shut (keeping their last text while they fold away).
            let ctx = ui.ctx().clone();
            let note = |ui: &mut Ui, key: &str, v: Option<(String, Color32)>| {
                let show = v.is_some();
                let id = Id::new(("add_note", key));
                if let Some((text, col)) = widgets::last_some(&ctx, id.with("v"), v) {
                    widgets::reveal(ui, id, show, |ui| ui.label(RichText::new(text).size(12.0).color(col)));
                }
            };
            // A range in a link: how many it became (and whether it hit the limit).
            note(
                ui,
                "range",
                (all_urls.len() > typed_links(&self.urls)).then(|| {
                    if all_urls.len() >= util::MAX_LINKS {
                        (trf("add.pattern_cap", &[("n", &all_urls.len())]), pal.warning)
                    } else {
                        (trf("add.pattern", &[("n", &all_urls.len())]), pal.text_dim)
                    }
                }),
            );
            // The site rule in use, with a way out.
            let rule_site = self.rule_applied.clone().filter(|s| s != "-");
            let shown_site = widgets::last_some(&ctx, Id::new("add_rule_site"), rule_site.clone());
            if let Some(site) = shown_site {
                let mut undo = false;
                widgets::reveal(ui, Id::new("add_rule_line"), rule_site.is_some(), |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(trf("add.rule", &[("site", &site)])).size(12.0).color(pal.accent_text));
if link(ui, pal, tr("add.rule_off")).clicked() {
                            undo = true;
                        }
                    });
                });
                if undo && rule_site.is_some() {
                    self.undo_rule();
                    self.rule_applied = Some("-".into());
                }
            }
            // The name template, previewed on the first link.
            let preview = (!self.template.is_empty() && !urls.is_empty() && !(urls.len() == 1 && self.name_edited))
                .then(|| self.template_names(&urls).into_iter().next().flatten())
                .flatten()
                .map(|first| (trf("add.template_preview", &[("name", &first)]), pal.text_dim));
            note(ui, "template", preview);
            // Links a web page sent, rather than the extension or the user: name the page.
            note(ui, "sent_by", self.sent_by.as_ref().map(|site| (trf("add.sent_by", &[("site", site)]), pal.warning)));
            ui.add_space(6.0);
            // The list above already says what the links are; the card is for one link or a text of links.
            if !list_mode {
                self.info_card(ui, pal, engine, &urls, &probe, &media, now);
            }
            self.media_block(ui, pal, &urls, &media);
            if !list_mode {
                self.zip_block(ui, pal, engine, &urls, &probe);
            }
            let dup = self.dups.1.first().map(|(id, name)| {
                let text = if self.dups.1.len() == 1 { trf("add.dup_one", &[("name", name)]) } else { trf("add.dup_many", &[("n", &self.dups.1.len())]) };
                (*id, text)
            });
            let has_dup = dup.is_some();
            if let Some((id, text)) = widgets::last_some(&ctx, Id::new("add_dup_v"), dup) {
                widgets::reveal(ui, Id::new("add_dup"), has_dup, |ui| {
                    ui.add_space(2.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(text).size(12.0).color(pal.warning));
                        if link(ui, pal, tr("add.dup_show")).clicked() && has_dup {
                            result = AddResult::Show(id);
                        }
                    });
                });
            }
            if self.headers.iter().any(|(k, _)| k == "cookie") {
                ui.label(RichText::new(tr("add.session")).size(12.0).color(pal.text_dim));
            }
            ui.add_space(10.0);

            // Where it goes: the name and the folder, each labelled on its own line.
            let label_w = [tr("add.save_as"), tr("add.save_to")]
                .iter()
                .map(|t| ui.painter().layout_no_wrap((*t).to_owned(), egui::TextStyle::Body.resolve(ui.style()), pal.text_dim).size().x)
                .fold(0.0, f32::max)
                + 14.0;
            // A label of the same width on both lines, so the fields start at the same place.
            let inline_label = |ui: &mut Ui, text: &str| {
                let (rect, resp) = ui.allocate_exact_size(vec2(label_w, 30.0), Sense::hover());
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, text));
                paint_text(ui.painter(), pos2(rect.left(), rect.center().y), Align2::LEFT_CENTER, text, 13.0, pal.text_dim, label_w);
                resp
            };
            if urls.len() <= 1 && !zipped {
                ui.horizontal(|ui| {
                    let lbl = inline_label(ui, tr("add.save_as"));
                    let r = ui.add(input(&mut self.name).desired_width(ui.available_width()).hint_text(widgets::hint(pal, tr("add.save_as_hint"))));
                    if widgets::named(r, tr("add.save_as")).labelled_by(lbl.id).changed() {
                        self.name_edited = true;
                    }
                });
            }
            ui.horizontal(|ui| {
                let lbl = inline_label(ui, tr("add.save_to"));
                let others: Vec<String> = self.recent.iter().filter(|f| f.as_str() != self.dir.trim()).cloned().collect();
                let recent_w = if others.is_empty() { 0.0 } else { widgets::button_width(ui, None, tr("add.recent")) + ui.spacing().item_spacing.x };
                let w = (beside_browse(ui) - recent_w).max(60.0);
                // Not being typed in, a path too long for the box loses its middle, not the
                // folder's own name at the end.
                let id = Id::new("add_dir");
                let typing = ui.memory(|m| m.has_focus(id));
                let color = pal.text;
                let mut layout = |ui: &Ui, text: &str, _wrap: f32| {
                    let shown = if typing { text.to_string() } else { widgets::elide_middle(ui.painter(), text, egui::TextStyle::Body.resolve(ui.style()).size, w) };
                    let font = egui::TextStyle::Body.resolve(ui.style());
                    ui.fonts(|f| f.layout_job(egui::text::LayoutJob::simple_singleline(shown, font, color)))
                };
                if widgets::named(ui.add(input(&mut self.dir).id(id).desired_width(w).layouter(&mut layout)), tr("add.save_to")).labelled_by(lbl.id).changed() {
                    self.sort = None;
                    self.dir_picked = true;
                }
                if !others.is_empty() {
                    ui.menu_button(tr("add.recent"), |ui| {
                        for folder in &others {
                            if ui.button(widgets::elide_middle(ui.painter(), folder, 13.0, 360.0)).clicked() {
                                self.dir = folder.clone();
                                (self.sort, self.dir_picked) = (None, true);
                                ui.close_menu();
                            }
                        }
                    });
                }
                if widgets::button(ui, pal, tr("add.browse"), Kind::Secondary, true).clicked() {
                    if let Some(p) = super::file_dialog().set_directory(&self.dir).pick_folder() {
                        self.dir = p.display().to_string();
                        (self.sort, self.dir_picked) = (None, true);
                    }
                }
            });
            // Says where sorting puts it: the end of a long path is often scrolled out of view.
            let hint = match sorted_into {
                _ if zipped && self.zip_skipped > 0 => Some(format!("{}. {}", trf("zip.folder", &[("folder", &self.zip_folder())]), trf("zip.skipped", &[("n", &self.zip_skipped)]))),
                _ if zipped => Some(trf("zip.folder", &[("folder", &self.zip_folder())])),
                _ if self.rule_folder => None,
                _ if urls.len() > 1 => self.sort.as_ref().map(|s| tr(if s.file_rules.is_empty() { "add.sorted_many" } else { "add.sorted_rules" }).to_string()),
                Some((true, folder)) => Some(trf("add.sorted", &[("folder", &folder)])),
                Some((false, folder)) => Some(trf("add.sorted_rule", &[("folder", &folder)])),
                None => None,
            };
            note(ui, "sorted", hint.map(|h| (h, pal.text_dim)));
            // Room left there, and a warning when what is known of the size won't fit.
            // Asked off this thread: a network folder that doesn't answer takes many seconds.
            let dir = self.dir.trim().to_string();
            let name = self.name.trim().to_string();
            let file = if zipped || urls.len() != 1 || name.is_empty() { None } else { Some(std::path::Path::new(&dir).join(&name)) };
            let key = format!("{dir}\n{}", file.as_ref().map(|f| f.display().to_string()).unwrap_or_default());
            // One question at a time about the same place.
            if self.free.0 != key || now - self.free.1 > 2.0 && Arc::strong_count(&self.free.2) == 1 {
                // The last answer stands until the new one is in.
                if self.free.0 != key {
                    let last = *self.free.2.lock();
                    self.free.2 = Arc::new(Mutex::new(last));
                }
                (self.free.0, self.free.1) = (key, now);
                let (slot, ctx) = (self.free.2.clone(), ctx.clone());
                std::thread::spawn(move || {
                    // A folder not made yet has the room of the nearest one that is.
                    let free = std::path::Path::new(&dir).ancestors().find(|p| p.is_dir()).and_then(crate::win32::disk_free);
                    let exists = file.is_some_and(|f| f.exists());
                    *slot.lock() = (free, exists);
                    ctx.request_repaint();
                });
            }
            let (free_now, exists) = *self.free.2.lock();
            let need = match (urls.as_slice(), &media, &probe) {
                ([u], MediaState::Video(m, info), _) if u == m => info.qualities.get(self.media_pick).and_then(|q| q.est_bytes),
                ([u], _, ProbeState::Done(p, Ok(info))) if u == p => info.size,
                _ => None,
            };
            let room = free_now.map(|free| match need {
                Some(need) if need > free => (trf("add.no_room", &[("size", &util::format_size(need)), ("free", &util::format_size(free))]), pal.warning),
                _ => (trf("add.free", &[("free", &util::format_size(free))]), pal.text_faint),
            });
            note(ui, "space", room);
            // A file of that name is already there: keep both (rename the new one) or replace it.
            let name = self.name.trim().to_string();
            if let Some(name) = widgets::last_some(&ctx, Id::new("add_exists_v"), exists.then_some(name)) {
                widgets::reveal(ui, Id::new("add_exists"), exists, |ui| {
                    ui.add_space(4.0);
                    ui.label(RichText::new(trf("add.exists", &[("name", &name)])).size(12.0).color(pal.warning));
                    let mut idx = usize::from(self.overwrite);
                    if widgets::segmented(ui, pal, Id::new("add_existing"), &[tr("existing.rename"), tr("existing.replace")], &mut idx, 280.0) && exists {
                        self.overwrite = idx == 1;
                    }
                });
            }
            // Several links can stay together in the list.
            let many = urls.len() > 1;
            let mut on = self.group_on;
            let suggested = many.then(|| self.suggested_group(&urls)).unwrap_or_default();
            widgets::reveal(ui, Id::new("add_group"), many, |ui| {
                ui.add_space(8.0);
                toggle_row(ui, pal, tr("add.group"), tr("add.group_sub"), &mut on);
                widgets::reveal(ui, Id::new("add_group_name"), on, |ui| {
                    ui.add_space(4.0);
                    let lbl = ui.label(RichText::new(tr("add.group_name")).size(12.0).color(pal.text_dim));
                    let field = input(&mut self.group_name).hint_text(widgets::hint(pal, &suggested));
                    widgets::named(ui.add(field), tr("add.group_name")).labelled_by(lbl.id);
                });
            });
            self.group_on = on;
            ui.add_space(6.0);

            // The rest folds away: what finishing does, the checksum, connections, and when it starts.
            // A checksum that can't be right opens it, since the Download button waits on that.
            // A video or stream is put together from pieces, so there is no checksum to check.
            let media_found = self.list_media || matches!((urls.as_slice(), &media), ([u], MediaState::Stream(m, _) | MediaState::Video(m, _)) if u == m);
            let with_checksum = urls.len() == 1 && !media_found && !zipped;
            let checksum_typed = with_checksum && !self.checksum.trim().is_empty();
            let checksum_bad = checksum_typed && util::parse_checksum(&self.checksum).is_none();
            let when_text = if self.at_on {
                trf("add.sum_at", &[("when", &self.start_text())])
            } else {
                tr("add.sum_now").to_string()
            };
            let mut summary = vec![trf("add.sum_conn", &[("n", &self.connections)]), when_text];
            if !self.at_on && queues.len() > 1 {
                if let Some(q) = queues.iter().find(|q| q.id == self.queue) {
                    summary.push(q.display_name().to_string());
                }
            }
            if checksum_typed && !checksum_bad {
                summary.push(tr("add.sum_checksum").to_string());
            }
            if self.after != 0 {
                summary.push([tr("add.after_none"), tr("add.after_open"), tr("add.after_show"), tr("add.after_run")][(self.after as usize).min(3)].to_lowercase());
            }
            if checksum_bad {
                self.more_open = true;
            }
            let more_open = self.more_open;
            disclosure(ui, pal, Id::new("add_more"), tr("add.more"), &summary.join("  ·  "), &mut self.more_open);
            widgets::reveal(ui, Id::new("add_more_body"), more_open, |ui| {
                ui.add_space(4.0);
                // When it finishes: nothing, open it, show it, or run the user's command.
                ui.horizontal(|ui| {
                    ui.label(RichText::new(tr("add.after")).color(pal.text_dim));
                    let labels = [tr("add.after_none"), tr("add.after_open"), tr("add.after_show"), tr("add.after_run")];
                    let n = if self.can_run { 4 } else { 3 };
                    let choices = &labels[..n];
                    let w = widgets::dropdown_width(ui, choices).max(190.0);
                    if let Some(i) = widgets::dropdown(ui, pal, Id::new("add_after"), tr("add.after"), "", choices, (self.after as usize).min(n - 1), vec2(w, 34.0), false) {
                        self.after = i as u8;
                    }
                });
                if with_checksum {
                    ui.add_space(4.0);
                    let lbl_add_checksum = field_label(ui, pal, tr("add.checksum"));
                    let r = widgets::named(ui.add(input(&mut self.checksum).hint_text(widgets::hint(pal, tr("add.checksum_hint")))), tr("add.checksum")).labelled_by(lbl_add_checksum.id);
                    if r.changed() && self.checksum.trim().is_empty() && self.checksum_auto.is_some() {
                        self.checksum_cleared = true;
                    }
                    let parsed = util::parse_checksum(&self.checksum);
                    let status = if !self.checksum.trim().is_empty() && parsed.is_none() {
                        Some((tr("add.checksum_bad").to_string(), pal.danger))
                    } else if let (Some(p), Some((h, src))) = (&parsed, &self.checksum_auto) {
                        (p == h).then(|| {
                            let what = checksum_what(crate::checksum::algo_name(h), Some(src));
                            (trf("add.checksum_found", &[("what", &what)]), pal.success)
                        })
                    } else if self.checksum.trim().is_empty() && matches!(&lookup, ChecksumLookup::Looking(u) if urls.first() == Some(u)) {
                        Some((tr("add.checksum_looking").to_string(), pal.text_faint))
                    } else {
                        None
                    };
                    note(ui, "checksum", status);
                }
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(tr("add.connections")).color(pal.text_dim));
                    widgets::named_slider(ui, pal, &mut self.connections, 1..=32, tr("add.connections"), |s| s, |d| d);
                });
                // Now, or later: at a time of day, the next time it comes or some days on.
                ui.add_space(4.0);
                // The row is as tall as the switch from the start, so the label centres on it.
                ui.allocate_ui_with_layout(vec2(ui.available_width(), 34.0), Layout::left_to_right(Align::Center), |ui| {
                    ui.set_min_height(34.0);
                    ui.label(RichText::new(tr("add.start")).color(pal.text_dim));
                    let mut idx = usize::from(self.at_on);
                    if widgets::segmented(ui, pal, Id::new("add_when"), &[tr("add.start_now"), tr("add.start_later")], &mut idx, 280.0) {
                        self.at_on = idx == 1;
                    }
                });
                widgets::reveal(ui, Id::new("add_at"), self.at_on, |ui| {
                    ui.horizontal(|ui| {
                        time_edit(ui, pal, &mut self.at_h, &mut self.at_m, tr("add.start"));
                        ui.add_space(8.0);
                        ui.label(RichText::new(self.start_text()).size(12.0).color(pal.text_dim));
                    });
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(tr("add.days_later")).color(pal.text_dim));
                        widgets::number_field(ui, pal, &mut self.at_day, 0..=365, 1.0, 40.0, tr("add.days_later"), |d| d.speed(0.1));
                    });
                });
                // A download with its own time doesn't wait in a queue.
                if queues.len() > 1 {
                    widgets::reveal(ui, Id::new("add_queues"), !self.at_on, |ui| {
                        field_label(ui, pal, tr("add.queue"));
                        ui.horizontal_wrapped(|ui| {
                            for q in queues {
                                if widgets::chip(ui, pal, Id::new(("add_q", q.id)), q.display_name(), self.queue == q.id).clicked() {
                                    self.queue = q.id;
                                }
                            }
                        });
                    });
                }
            });
            widgets::follow_focus(ui);
            });
            // The buttons fill the bottom row, so the arrow for "more below" needs a strip of its
            // own above them.
            // Measured against the most the body may take, not its height a frame ago: while a
            // section folds open the content is always a little taller than last frame's body,
            // which would add the strip during the fold and take it away at the end (a snap).
            let more = body.content_size.y > body_max + 1.0;
            // The body is as tall as its content was a frame ago. When a fold or note has just
            // changed the content, one more frame is needed to catch up; without asking for it
            // the last few pixels wait for the next input (the "snap" at the end of a fold).
            if !more && (body.content_size.y - body.inner_rect.height()).abs() > 0.5 {
                ui.ctx().request_repaint();
            }
            // The strip for the arrow grows in and out, so it never jumps either.
            let strip = anim::smooth(ui.ctx(), Id::new("add_cue_strip"), if more { 1.0 } else { 0.0 }, 12.0);
            // (The body's last item, the More options fold, keeps the item spacing below it.)
            ui.add_space(6.0 + 14.0 * strip);
            widgets::scroll_cue(ui, pal, cue_id, body.inner_rect, body.state.offset.y, body.content_size.y, pal.surface, 14.0, 40.0, body.inner_rect.bottom() + 14.0);
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let checksum_ok = urls.len() != 1 || self.checksum.trim().is_empty() || util::parse_checksum(&self.checksum).is_some();
                    let can = !urls.is_empty() && !self.dir.trim().is_empty() && checksum_ok;
                    let submit = ui.input(|i| i.modifiers.command && i.key_pressed(Key::Enter));
                    let (icon, label) = if self.at_on { (widgets::Icon::Calendar, tr("add.schedule")) } else { (widgets::Icon::NavDown, tr("add.download")) };
                    let dl = widgets::icon_text_button(ui, pal, icon, label, Kind::Primary, can);
                    if dl.clicked() || (submit && can) {
                        self.launched_from = Some(dl.rect);
                        result = self.build(&urls, true, &probe, &lookup);
                    }
                    if !self.at_on {
                        let q = widgets::button(ui, pal, tr("add.to_queue"), Kind::Secondary, can);
                        if q.clicked() {
                            self.launched_from = Some(q.rect);
                            result = self.build(&urls, false, &probe, &lookup);
                        }
                    }
                    if widgets::button(ui, pal, tr("add.cancel"), Kind::Ghost, true).clicked() {
                        result = AddResult::Cancel;
                    }
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        // "…to start" would be wrong for one that starts later.
                        if !self.at_on {
                            // Where the words are long, the hint takes two lines rather than
                            // running into the buttons.
                            ui.set_max_width((ui.available_width() - 14.0).max(60.0));
                            ui.add(egui::Label::new(RichText::new(tr("add.shortcut")).size(11.0).color(pal.text_faint)).wrap());
                        }
                    });
                });
            });
        });
        self.visible = out.visible;
        if close_requested(ctx, self.open, &out) {
            result = AddResult::Cancel;
        }
        if std::mem::take(&mut self.want_video_settings) && matches!(result, AddResult::None) {
            result = AddResult::VideoSettings;
        }
        result
    }

    /// What was found behind the link: a stream or video with its qualities, a playlist to pick
    /// from, or one line saying why there is none.
    fn media_block(&mut self, ui: &mut Ui, pal: &Palette, urls: &[String], media: &MediaState) {
        let ctx = ui.ctx().clone();
        let url = if urls.len() == 1 { urls[0].as_str() } else { "" };
        // Only what belongs to this link; a lookup for a link since changed is ignored.
        let relevant = self.list_media
            || match media {
                MediaState::Looking(u) | MediaState::Stream(u, _) | MediaState::Video(u, _) | MediaState::Playlist(u, _) | MediaState::PackOff(u) => u == url,
                // Said only where a video was to be expected; any other web page just isn't one.
                MediaState::NotFound(u, _) => {
                    let low = url.to_ascii_lowercase();
                    u == url && (is_video_site(url) || low.contains(".m3u8") || low.contains(".mpd"))
                }
                MediaState::Idle => false,
            };
        let shown = relevant.then(|| (self.list_media, media.clone()));
        let kept = widgets::last_some(&ctx, Id::new("add_media_v"), shown.clone());
        let Some((list_media, media)) = kept else { return };
        widgets::reveal(ui, Id::new("add_media"), shown.is_some(), |ui| {
            ui.add_space(6.0);
            let line = |ui: &mut Ui, text: String, col: Color32| {
                ui.label(RichText::new(text).size(12.0).color(col));
            };
            if list_media {
                field_label(ui, pal, tr("add.media_pick"));
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    for (i, (choice, key)) in Self::playlist_choices().iter().enumerate() {
                        let label = match choice {
                            StreamChoice::Height(h) => format!("{h}p"),
                            _ => tr(key).to_string(),
                        };
                        if widgets::chip(ui, pal, Id::new(("add_media_q", i)), &label, self.media_pick == i).clicked() {
                            self.media_pick = i;
                        }
                    }
                });
                return;
            }
            // The qualities as short chips (a height each); the size of the one picked is said once below.
            let chips = |this: &mut Self, ui: &mut Ui, qs: &[crate::engine::Quality]| {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    for (i, q) in qs.iter().enumerate() {
                        let mut label = if q.choice == StreamChoice::AudioOnly { tr("add.media_audio").to_string() } else { q.label.clone() };
                        if q.no_sound {
                            label = format!("{label}  ·  {}", tr("add.media_no_sound"));
                        }
                        if widgets::chip(ui, pal, Id::new(("add_media_q", i)), &label, this.media_pick == i).clicked() {
                            this.media_pick = i;
                        }
                    }
                });
                if let Some(b) = qs.get(this.media_pick.min(qs.len().saturating_sub(1))).and_then(|q| q.est_bytes).filter(|b| *b > 0) {
                    ui.add_space(2.0);
                    line(ui, trf("add.media_size", &[("size", &util::format_size(b))]), pal.text_dim);
                }
            };
            match &media {
                MediaState::Looking(_) => {
                    line(ui, tr("add.media_looking").to_string(), pal.text_faint);
                    ctx.request_repaint_after(std::time::Duration::from_millis(250));
                }
                MediaState::Stream(_, info) => {
                    chips(self, ui, &info.qualities);
                    if info.dash && info.qualities.iter().any(|q| q.no_sound) {
                        ui.add_space(2.0);
                        line(ui, tr("add.media_split_note").to_string(), pal.text_faint);
                    }
                }
                MediaState::Video(_, info) => {
                    chips(self, ui, &info.qualities);
                }
                MediaState::Playlist(_, p) => {
                    line(ui, trf("add.media_playlist", &[("n", &p.entries.len())]), pal.text_dim);
                    if p.entries.len() >= 200 {
                        line(ui, trf("add.media_first", &[("n", &p.entries.len())]), pal.text_faint);
                    }
                    ui.add_space(4.0);
                    // A playlist or channel can hold more than one lookup returns.
                    let more_clicked = p.may_have_more() && {
                        let label = if p.loading { tr("add.media_loading_more").to_string() } else { trf("add.media_more", &[("n", &crate::engine::PLAYLIST_STEP)]) };
                        let clicked = widgets::button(ui, pal, &label, Kind::Ghost, !p.loading).clicked();
                        if p.loading {
                            ctx.request_repaint_after(std::time::Duration::from_millis(250));
                        }
                        ui.add_space(4.0);
                        clicked
                    };
                    if more_clicked {
                        self.want_more_videos = true;
                    }
                    if widgets::button(ui, pal, tr("add.media_choose"), Kind::Secondary, true).clicked() {
                        self.urls = p.entries.iter().map(|e| e.url.clone()).collect::<Vec<_>>().join("\n");
                        self.titles = p.entries.iter().map(|e| (e.url.clone(), (e.title.clone(), e.seconds))).collect();
                        self.thumb_urls = p.entries.iter().map(|e| (e.url.clone(), e.thumbnail.clone())).collect();
                        self.list_media = true;
                        self.list = true;
                        self.text_chosen = false;
                        self.media_pick = 0;
                        self.off.clear();
                    }
                }
                MediaState::PackOff(_) => {
                    // The card above says it is a video site; this is the way to turn it on.
                    if widgets::button(ui, pal, tr("add.video_off_open"), Kind::Secondary, true).clicked() {
                        self.want_video_settings = true;
                    }
                }
                MediaState::NotFound(_, why) => {
                    line(ui, trf("add.media_none", &[("why", &widgets::friendly_error(why))]), pal.warning);
                    if why.contains("Settings") && link(ui, pal, tr("add.video_off_open")).clicked() {
                        self.want_video_settings = true;
                    }
                }
                MediaState::Idle => {}
            }
        });
    }

    fn info_card(&mut self, ui: &mut Ui, pal: &Palette, engine: &Engine, urls: &[String], probe: &ProbeState, media: &MediaState, now: f64) {
        let (rect, card) = ui.allocate_exact_size(vec2(ui.available_width(), 60.0), Sense::hover());
        // A stream, video or playlist behind the link: the card names that, not the page's file.
        let found = match (urls, media) {
            ([u], MediaState::Stream(m, _) | MediaState::Video(m, _) | MediaState::Playlist(m, _)) if u == m => Some(media),
            _ => None,
        };
        let found_title = found.map(|m| match m {
            MediaState::Video(_, v) if !v.title.trim().is_empty() => v.title.clone(),
            MediaState::Playlist(_, p) if !p.title.trim().is_empty() => p.title.clone(),
            _ => match probe {
                ProbeState::Done(_, Ok(info)) => info.file_name.clone().unwrap_or_else(|| "download".into()),
                _ => "download".into(),
            },
        });
        // The site (or "Video stream") and, once known, the length.
        let with_len = |base: String, seconds: f64| if seconds > 0.0 { format!("{base}  ·  {}", clock_text(seconds)) } else { base };
        let found_sub = found.map(|m| match m {
            MediaState::Video(_, v) => with_len(v.site.clone(), v.seconds),
            MediaState::Playlist(_, p) => p.site.clone(),
            MediaState::Stream(_, s) => with_len(tr("add.media_stream_nolen").to_string(), s.seconds),
            _ => tr("add.media_stream_nolen").to_string(),
        });
        // A video site while the video pack is off: the card says so, instead of warning about a web page.
        let video_off = matches!((urls, media), ([u], MediaState::PackOff(m)) if u == m);
        let off_site = urls.first().and_then(|u| url::Url::parse(u).ok()).and_then(|u| u.host_str().map(|h| h.trim_start_matches("www.").to_string())).unwrap_or_default();
        let spoken = match (urls.len(), probe) {
            (0, _) => tr("add.card_hint").to_string(),
            (1, _) if found.is_some() => format!("{}, {}", found_title.clone().unwrap_or_default(), found_sub.clone().unwrap_or_default()),
            (1, ProbeState::Done(u, Ok(info))) if *u == urls[0] && info.page && video_off => format!("{off_site}, {}", tr("add.video_off_card")),
            (1, ProbeState::Done(u, Ok(info))) if *u == urls[0] && info.page && matches!(media, MediaState::Looking(m) if *m == urls[0]) => tr("add.media_looking").to_string(),
            (1, ProbeState::Done(u, Ok(info))) if *u == urls[0] && info.page => {
                let name = info.file_name.clone().unwrap_or_else(|| "download".into());
                format!("{name}, {}. {}", tr("add.web_page"), tr("add.web_page_tip"))
            }
            (1, ProbeState::Done(u, Ok(info))) if *u == urls[0] => {
                let name = info.file_name.clone().unwrap_or_else(|| "download".into());
                let size = info.size.map(util::format_size).unwrap_or_else(|| tr("add.unknown_size").into());
                let resume = tr(if info.resumable { "add.resumable" } else { "add.no_resume" });
                format!("{name}, {size}, {resume}")
            }
            (1, ProbeState::Done(u, Err(e))) if *u == urls[0] => format!("{}: {}", tr("add.cant_read"), widgets::friendly_error(e)),
            (1, _) => tr("add.fetching").to_string(),
            (n, _) => trf("add.links_ready", &[("n", &n)]),
        };
        card.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, &spoken));
        let painter = ui.painter().clone();
        painter.rect_filled(rect, widgets::RADIUS, pal.surface2);
        painter.rect_stroke(rect, widgets::RADIUS, Stroke::new(1.0f32, pal.border), StrokeKind::Inside);

        let key: u8 = match (urls.len(), probe) {
            (0, _) => 0,
            (1, ProbeState::Done(u, Ok(_))) if *u == urls[0] && found.is_some() => 5,
            // A page that may hold a video: the card keeps spinning until the lookup answers,
            // rather than flashing a "web page" warning first.
            (1, ProbeState::Done(u, Ok(info))) if *u == urls[0] && info.page && matches!(media, MediaState::Looking(m) if *m == urls[0]) => 1,
            (1, ProbeState::Done(u, Ok(info))) if *u == urls[0] && info.page && video_off => 6,
            (1, ProbeState::Done(u, Ok(_))) if *u == urls[0] => 2,
            (1, ProbeState::Done(u, Err(_))) if *u == urls[0] => 3,
            (1, _) => 1,
            _ => 4,
        };
        if key != self.card_key {
            self.card_key = key;
            self.card_since = now;
        }
        // Each state change cross-fades the card content and nudges it upward.
        let a = anim::ease_out_cubic(anim::progress(now, self.card_since, 0.3));
        if a < 1.0 {
            ui.ctx().request_repaint();
        }
        let dy = (1.0 - a) * 6.0;
        let left = pos2(rect.left() + 16.0, rect.center().y + dy);
        let tx = rect.left() + 56.0;
        let maxw = rect.width() - 72.0;
        match key {
            0 => {
                paint_text(&painter, left, Align2::LEFT_CENTER, tr("add.card_hint"), 12.0, fade(pal.text_faint, a), rect.width() - 32.0);
            }
            1 => {
                widgets::paint_shuttle(&painter, pos2(rect.left() + 28.0, rect.center().y), pal, now);
                paint_text(&painter, pos2(tx, rect.center().y + dy), Align2::LEFT_CENTER, tr("add.fetching"), 14.0, fade(pal.text_dim, a), maxw);
                anim::request_live_frame(ui.ctx());
            }
            2 => {
                if let ProbeState::Done(_, Ok(info)) = probe.clone() {
                    // A web page where a file was expected: saying so beats saving the page
                    // under the file's name. Adding it anyway stays possible.
                    if info.page {
                        let name = info.file_name.clone().unwrap_or_else(|| "download".into());
                        widgets::icon_disc(&painter, pos2(rect.left() + 30.0, rect.center().y), 17.0, widgets::Icon::Warn, pal.warning, a);
                        paint_text(&painter, pos2(tx, rect.center().y - 9.0 + dy), Align2::LEFT_CENTER, &name, 14.0, fade(pal.text, a), maxw);
                        paint_text(&painter, pos2(tx, rect.center().y + 11.0 + dy), Align2::LEFT_CENTER, tr("add.web_page"), 12.0, fade(pal.warning, a), maxw);
                        card.clone().on_hover_text(tr("add.web_page_tip"));
                        return;
                    }
                }
                if let ProbeState::Done(_, Ok(info)) = probe {
                    let name = info.file_name.clone().unwrap_or_else(|| "download".into());
                    let cat = Category::from_file_name(&name);
                    widgets::icon_disc(&painter, pos2(rect.left() + 30.0, rect.center().y), 17.0, super::sidebar::cat_icon(cat), pal.text_dim, a);
                    paint_text(&painter, pos2(tx, rect.center().y - 9.0 + dy), Align2::LEFT_CENTER, &name, 14.0, fade(pal.text, a), maxw);
                    let size = info.size.map(util::format_size).unwrap_or_else(|| tr("add.unknown_size").into());
                    let sr = paint_text(&painter, pos2(tx, rect.center().y + 11.0 + dy), Align2::LEFT_CENTER, &size, 12.0, fade(pal.text_dim, a), 140.0);
                    let (txt, col) = if info.resumable {
                        (tr("add.resumable"), pal.success)
                    } else {
                        (tr("add.no_resume"), pal.warning)
                    };
                    paint_text(&painter, pos2(sr.right() + 12.0, rect.center().y + 11.0 + dy), Align2::LEFT_CENTER, txt, 12.0, fade(col, a), maxw - sr.width() - 12.0);
                }
            }
            5 => {
                // The video's picture stands in for the icon once it has arrived.
                let url = match media {
                    MediaState::Video(_, v) if engine.settings().video_thumbs => v.thumbnail.as_str(),
                    _ => "",
                };
                let (tx, maxw) = match self.thumbs.get(ui.ctx(), engine, url) {
                    Some(texture) => {
                        let pic = Rect::from_min_size(pos2(rect.left() + 8.0, rect.top() + 6.0), vec2(85.0, 48.0));
                        thumbs::paint(ui, &texture, pic, 6.0, a);
                        (pic.right() + 12.0, rect.right() - pic.right() - 24.0)
                    }
                    None => {
                        widgets::icon_disc(&painter, pos2(rect.left() + 30.0, rect.center().y), 17.0, widgets::Icon::CatVideo, pal.text_dim, a);
                        (tx, maxw)
                    }
                };
                paint_text(&painter, pos2(tx, rect.center().y - 9.0 + dy), Align2::LEFT_CENTER, &found_title.unwrap_or_default(), 14.0, fade(pal.text, a), maxw);
                paint_text(&painter, pos2(tx, rect.center().y + 11.0 + dy), Align2::LEFT_CENTER, &found_sub.unwrap_or_default(), 12.0, fade(pal.text_dim, a), maxw);
            }
            6 => {
                widgets::icon_disc(&painter, pos2(rect.left() + 30.0, rect.center().y), 17.0, widgets::Icon::CatVideo, pal.text_dim, a);
                paint_text(&painter, pos2(tx, rect.center().y - 9.0 + dy), Align2::LEFT_CENTER, &off_site, 14.0, fade(pal.text, a), maxw);
                paint_text(&painter, pos2(tx, rect.center().y + 11.0 + dy), Align2::LEFT_CENTER, tr("add.video_off_card"), 12.0, fade(pal.text_dim, a), maxw);
            }
            3 => {
                if let ProbeState::Done(_, Err(e)) = probe {
                    widgets::icon_disc(&painter, pos2(rect.left() + 30.0, rect.center().y), 17.0, widgets::Icon::Warn, pal.danger, a);
                    paint_text(&painter, pos2(tx, rect.center().y - 9.0 + dy), Align2::LEFT_CENTER, tr("add.cant_read"), 14.0, fade(pal.text, a), maxw);
                    // In plain words; the technical message is in the tooltip.
                    paint_text(&painter, pos2(tx, rect.center().y + 11.0 + dy), Align2::LEFT_CENTER, &widgets::friendly_error(e), 12.0, fade(pal.danger, a), maxw);
                    card.clone().on_hover_text(e.as_str());
                }
            }
            _ => {
                widgets::icon_disc(&painter, pos2(rect.left() + 30.0, rect.center().y), 17.0, widgets::Icon::Link, pal.accent, a);
                paint_text(&painter, pos2(tx, rect.center().y - 9.0 + dy), Align2::LEFT_CENTER, &trf("add.links_ready", &[("n", &urls.len())]), 14.0, fade(pal.text, a), maxw);
                let names: Vec<String> = urls.iter().take(3).filter_map(|u| util::filename_from_url(u)).collect();
                paint_text(&painter, pos2(tx, rect.center().y + 11.0 + dy), Align2::LEFT_CENTER, &names.join(", "), 12.0, fade(pal.text_dim, a), maxw);
            }
        }
    }

    /// Several links as a list to tick: a filter by type, All and None for the links shown,
    /// and a row per link with its file name and site. Space ticks the focused row; Ctrl+A
    /// ticks every link shown.
    fn link_list(&mut self, ui: &mut Ui, pal: &Palette, engine: &Engine, all: &[String]) {
        let rows: Vec<(String, String, String, Category)> = all
            .iter()
            .map(|u| {
                let name = self.titles.get(u).map(|(t, _)| t.clone()).or_else(|| util::filename_from_url(u)).unwrap_or_else(|| u.clone());
                let site = url::Url::parse(u).ok().and_then(|p| p.host_str().map(|h| h.trim_start_matches("www.").to_string())).unwrap_or_default();
                let cat = Category::from_file_name(&name);
                (u.clone(), name, site, cat)
            })
            .collect();
        // Types present, in the sidebar's order.
        let cats: Vec<Category> = Category::all().into_iter().filter(|c| rows.iter().any(|r| r.3 == *c)).collect();
        if self.list_filter.is_some_and(|f| !cats.contains(&f)) {
            self.list_filter = None;
        }
        if cats.len() > 1 {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                if widgets::chip(ui, pal, Id::new("pick_every"), tr("add.pick_every_type"), self.list_filter.is_none()).clicked() {
                    self.list_filter = None;
                }
                for c in &cats {
                    let n = rows.iter().filter(|r| r.3 == *c).count();
                    let label = format!("{} {n}", c.label());
                    if widgets::chip(ui, pal, Id::new(("pick_cat", format!("{c:?}"))), &label, self.list_filter == Some(*c)).clicked() {
                        self.list_filter = Some(*c);
                    }
                }
            });
            ui.add_space(6.0);
        }
        // The filter box, for a long list: narrows the rows by name or site, along with the chips.
        if rows.len() > FILTER_FROM {
            let id = Id::new("pick_filter");
            if ui.input(|i| i.modifiers.command && i.key_pressed(Key::F)) {
                ui.memory_mut(|m| m.request_focus(id));
            }
            // Esc empties the box first; only then does it close the dialog. egui has already
            // dropped the box's focus by now (Esc does that), so go by the last frame's.
            if !self.list_query.is_empty()
                && self.list_query_focus
                && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape))
            {
                self.list_query.clear();
                ui.memory_mut(|m| m.request_focus(id));
            }
            let field = TextEdit::singleline(&mut self.list_query)
                .id(id)
                .hint_text(widgets::hint(pal, tr("add.pick_filter")))
                .desired_width(f32::INFINITY)
                .margin(Margin::symmetric(10, 5));
            let field = widgets::named(ui.add(field), tr("add.pick_filter"));
            self.list_query_focus = field.has_focus();
            ui.add_space(6.0);
        } else if !self.list_query.is_empty() {
            self.list_query.clear();
        }
        let query = self.list_query.trim().to_lowercase();
        let filter = self.list_filter;
        let shown: Vec<&(String, String, String, Category)> = rows
            .iter()
            .filter(|r| filter.is_none_or(|f| r.3 == f))
            .filter(|r| query.is_empty() || r.1.to_lowercase().contains(&query) || r.2.to_lowercase().contains(&query))
            .collect();
        let ticked = rows.iter().filter(|r| !self.off.contains(&r.0)).count();
        // The ticked files' sizes, as far as they are known ("or more" while some aren't).
        let (mut total, mut unknown) = (0u64, false);
        for r in rows.iter().filter(|r| !self.off.contains(&r.0)) {
            match self.sizes.get(&r.0) {
                Some(Some(n)) => total += n,
                _ => unknown = true,
            }
        }
        let count_text = if total == 0 {
            trf("add.pick_count", &[("n", &ticked), ("total", &rows.len())])
        } else {
            let size = util::format_size(total);
            let key = if unknown { "add.pick_count_size_min" } else { "add.pick_count_size" };
            trf(key, &[("n", &ticked), ("total", &rows.len()), ("size", &size)])
        };
        // One box for all the links shown: on, off, or a bar when only some are ticked.
        ui.horizontal(|ui| {
            // Lines up with the rows' boxes, inside their frame.
            ui.add_space(8.0);
            let on_shown = shown.iter().filter(|r| !self.off.contains(&r.0)).count();
            let mut all = !shown.is_empty() && on_shown == shown.len();
            let mixed = on_shown > 0 && !all;
            let name = if all { tr("add.pick_none") } else { tr("add.pick_all") };
            if widgets::checkbox(ui, pal, &mut all, mixed, name, "").on_hover_text(name).clicked() {
                for r in &shown {
                    // From "some", the first press ticks the rest.
                    if all || mixed {
                        self.off.remove(&r.0);
                    } else {
                        self.off.insert(r.0.clone());
                    }
                }
            }
            ui.label(RichText::new(count_text).size(12.0).color(pal.text_dim));
        });
        ui.add_space(4.0);
        // Videos get their pictures, small, for the rows in view; the place is kept for all.
        let pictures = self.list_media && engine.settings().video_thumbs;
        let row_h = if pictures { 32.0 } else { 26.0 };
        let mut list_focused = false;
        Frame::default().fill(pal.input).corner_radius(widgets::RADIUS).inner_margin(Margin::symmetric(8, 4)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            if shown.is_empty() {
                ui.add_space(6.0);
                ui.label(RichText::new(tr("add.pick_no_match")).size(12.0).color(pal.text_dim));
                ui.add_space(6.0);
            }
            ScrollArea::vertical().id_salt("pick_list").max_height(row_h * 7.0).auto_shrink([false, true]).show_rows(ui, row_h, shown.len(), |ui, range| {
                // Sizes are asked for the rows in view only, so a long page doesn't contact
                // every site on it.
                if !self.list_media {
                    for r in &shown[range.clone()] {
                        self.sizes.ask(engine, &r.0, &self.headers);
                    }
                }
                for r in &shown[range] {
                    let mut on = !self.off.contains(&r.0);
                    let before = on;
                    let mut row_focused = false;
                    let added = self.list_dups.1.contains(&r.0);
                    // Videos from a playlist show their length where a file shows its size.
                    let size_text = if self.list_media {
                        match self.titles.get(&r.0).and_then(|(_, s)| *s) {
                            Some(s) if s >= 3600.0 => format!("{}:{:02}:{:02}", s as u64 / 3600, s as u64 / 60 % 60, s as u64 % 60),
                            Some(s) => format!("{}:{:02}", s as u64 / 60, s as u64 % 60),
                            None => String::new(),
                        }
                    } else {
                        match self.sizes.get(&r.0) {
                            Some(Some(n)) => util::format_size(n),
                            Some(None) => String::new(),
                            None => "…".to_string(),
                        }
                    };
                    let row = ui.horizontal(|ui| {
                        ui.set_height(row_h);
                        let label = if added { format!("{}, {}", r.1, tr("add.added_before")) } else { r.1.clone() };
                        let check = widgets::checkbox(ui, pal, &mut on, false, &label, "");
                        row_focused = check.has_focus();
                        if pictures {
                            let (pic, _) = ui.allocate_exact_size(vec2(46.0, 26.0), Sense::hover());
                            let url = self.thumb_urls.get(&r.0).cloned().unwrap_or_default();
                            match self.thumbs.get(ui.ctx(), engine, &url) {
                                Some(texture) => thumbs::paint(ui, &texture, pic, 4.0, 1.0),
                                None => {
                                    ui.painter().rect_filled(pic, 4.0, pal.surface2);
                                }
                            }
                        }
                        let site_w = 150.0_f32.min(ui.available_width() * 0.4);
                        let size_w = 72.0;
                        let name_w = (ui.available_width() - site_w - size_w - 16.0).max(40.0);
                        let name = ui
                            .allocate_ui_with_layout(vec2(name_w, row_h), Layout::left_to_right(Align::Center), |ui| {
                                // The full width, so the sites line up in a column.
                                ui.set_min_width(name_w);
                                // Clickable but not a Tab stop: the row's checkbox is the one.
                                ui.add(egui::Label::new(RichText::new(&r.1).color(pal.text)).truncate().sense(Sense::CLICK))
                            })
                            .inner;
                        if name.clicked() {
                            on = !on;
                        }
                        name.on_hover_text(&r.0);
                        ui.allocate_ui_with_layout(vec2(size_w, row_h), Layout::right_to_left(Align::Center), |ui| {
                            ui.add(egui::Label::new(RichText::new(size_text).size(12.0).color(pal.text_dim)).truncate());
                        });
                        ui.allocate_ui_with_layout(vec2(site_w, row_h), Layout::right_to_left(Align::Center), |ui| {
                            // A link already in your downloads says so in place of its site.
                            if added {
                                ui.add(egui::Label::new(RichText::new(tr("add.added_before")).size(12.0).color(pal.text_dim)).truncate()).on_hover_text(&r.2);
                            } else {
                                ui.add(egui::Label::new(RichText::new(&r.2).size(12.0).color(pal.text_faint)).truncate());
                            }
                        });
                    });
                    if row_focused {
                        list_focused = true;
                        // Drawn just inside the row, so the list's edges don't clip it.
                        widgets::focus_ring(ui.painter(), row.response.rect.shrink(3.0), 4.0, pal);
                    }
                    if on != before {
                        if on {
                            self.off.remove(&r.0);
                        } else {
                            self.off.insert(r.0.clone());
                        }
                    }
                }
            });
        });
        if list_focused && ui.input(|i| i.modifiers.command && i.key_pressed(Key::A)) {
            for r in &shown {
                self.off.remove(&r.0);
            }
        }
        if self.sizes.waiting() {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(150));
        }
    }
}

// Settings

/// A list row that folds open when added and shut when removed. True once a `leaving` row has
/// folded away and can be taken out of its list.
fn fold_row(ui: &mut Ui, id: Id, leaving: bool, add: impl FnOnce(&mut Ui)) -> bool {
    widgets::reveal(ui, id, !leaving, add).is_none() && leaving
}

/// Marks a newly added row shut, so it folds open.
fn start_shut(ctx: &Context, id: Id) {
    if anim::enabled() {
        ctx.data_mut(|d| d.insert_temp(id.with("t"), 0.0f32));
    }
}

/// After a removal the rows below move up a place: keeps them, and the place left over, fully
/// open instead of taking over the removed row's shut state.
fn settle_rows(ctx: &Context, key: &str, len: usize) {
    ctx.data_mut(|d| {
        for i in 0..=len {
            d.insert_temp(Id::new((key, i)).with("t"), 1.0f32);
        }
    });
}

/// One window of the speed timetable: hours, speed and days. Returns true when its remove
/// button was pressed (the first window has none; the switch above turns it off).
fn timed_window(ui: &mut Ui, pal: &Palette, n: usize, t: &mut crate::model::TimedLimit) -> bool {
    let mut remove = false;
    ui.push_id(("timed", n), |ui| {
        // As tall as the fields from the start, so the first label centres on them too.
        ui.spacing_mut().interact_size.y = 28.0;
        // Wrapped: the fields with their step cells are wider than the page in one row.
        ui.horizontal_wrapped(|ui| {
            ui.add_space(4.0);
            ui.label(RichText::new(tr("set.timed_from")).color(pal.text_dim));
            time_edit(ui, pal, &mut t.from_h, &mut t.from_m, tr("set.timed_from"));
            ui.add_space(6.0);
            ui.label(RichText::new(tr("set.timed_to")).color(pal.text_dim));
            time_edit(ui, pal, &mut t.to_h, &mut t.to_m, tr("set.timed_to"));
            ui.add_space(12.0);
            ui.end_row();
            ui.add_space(4.0);
            ui.label(RichText::new(tr("set.max_speed")).color(pal.text_dim));
            widgets::number_field(ui, pal, &mut t.kbps, 16..=10_000_000, 512.0, 100.0, tr("set.max_speed"), |d| d.speed(16.0).custom_formatter(|v, _| kbps_text(v)).custom_parser(kbps_parse));
            mb_hint(ui, pal, t.kbps);
            if n > 0 {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    remove = widgets::icon_button(ui, pal, Id::new(("timed_remove", n)), widgets::Icon::Remove, tr("set.timed_remove"), true, false).clicked();
                });
            }
        });
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            ui.add_space(4.0);
            for (label, v) in [("512 KB/s", 512), ("2 MB/s", 2048), ("10 MB/s", 10240)] {
                if widgets::chip(ui, pal, Id::new(("timed_preset", n, v)), label, t.kbps == v).clicked() {
                    t.kbps = v;
                }
            }
        });
        ui.add_space(2.0);
        // The week on its own line, whole.
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            ui.add_space(4.0);
            let days = ["day.mon", "day.tue", "day.wed", "day.thu", "day.fri", "day.sat", "day.sun"];
            for (i, d) in days.iter().enumerate() {
                if widgets::toggle_chip(ui, pal, Id::new(("timed_day", n, i)), tr(d), t.days[i]).clicked() {
                    t.days[i] = !t.days[i];
                }
            }
        });
    });
    remove
}

/// A queue's daily run on a 24-hour line in its colour: from the start station to the stop
/// station, over midnight if need be, or to the end of the day without a stop time.
fn run_line(ui: &mut Ui, pal: &Palette, colour: Color32, s: &crate::model::Schedule) {
    let width = (ui.available_width() - 16.0).max(120.0);
    let (rect, _) = ui.allocate_exact_size(vec2(width + 16.0, 32.0), Sense::hover());
    let (left, y) = (rect.left() + 8.0, rect.top() + 9.0);
    let x = |minute: u16| left + width * minute as f32 / 1440.0;
    let p = ui.painter();
    p.rect_filled(Rect::from_min_max(pos2(left, y - 1.5), pos2(left + width, y + 1.5)), 0.0, pal.track);
    let start =u16::from(s.start_h) * 60 + u16::from(s.start_m);
    let stop = s.stop_enabled.then(|| u16::from(s.stop_h) * 60 + u16::from(s.stop_m));
    let run = |a: u16, b: u16| {
        p.rect_filled(Rect::from_min_max(pos2(x(a), y - 1.5), pos2(x(b), y + 1.5)), 0.0, colour);
    };
    match stop {
        Some(stop) if stop < start => {
            run(start, 1440);
            run(0, stop);
        }
        Some(stop) => run(start, stop),
        None => run(start, 1440),
    }
    for at in [Some(start), stop].into_iter().flatten() {
        p.circle(pos2(x(at), y), 4.5, pal.surface, Stroke::new(2.5f32, colour));
    }
    for h in [0u16, 6, 12, 18, 24] {
        let align = match h {
            0 => Align2::LEFT_TOP,
            24 => Align2::RIGHT_TOP,
            _ => Align2::CENTER_TOP,
        };
        p.text(pos2(x(h * 60), y + 9.0), align, format!("{h:02}:00"), FontId::proportional(10.5), pal.text_faint);
    }
}

/// Today on one 24-hour line: the stretches the timetable limits, and where the day is now.
fn day_line(ui: &mut Ui, pal: &Palette, s: &Settings) {
    use chrono::{Datelike, Timelike};
    let now = chrono::Local::now();
    let day = now.weekday().num_days_from_monday() as usize;
    let width = (ui.available_width() - 8.0).max(120.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width + 8.0, 40.0), Sense::hover());
    let (left, y) = (rect.left() + 4.0, rect.top() + 10.0);
    let x = |minute: u16| left + width * minute as f32 / 1440.0;
    let p = ui.painter();
    p.rect_filled(Rect::from_min_max(egui::pos2(left, y - 1.5), egui::pos2(left + width, y + 1.5)), 0.0, pal.track);
    // Each run of the same speed is one stretch; the slower, the more solid.
    let mut said = Vec::new();
    let mut from = 0u16;
    let mut kbps = s.timed_at(day, 0).map(|t| t.kbps);
    let top = std::iter::once(&s.timed_limit).chain(&s.more_limits).map(|t| t.kbps).max().unwrap_or(1).max(1);
    for minute in 1..=1440u16 {
        let next = (minute < 1440).then(|| s.timed_at(day, minute).map(|t| t.kbps)).flatten();
        if next == kbps && minute < 1440 {
            continue;
        }
        if let Some(k) = kbps {
            let share = 1.0 - 0.55 * (k as f32 / top as f32).clamp(0.0, 1.0);
            let col = pal.accent_text.gamma_multiply(0.45 + 0.55 * share.min(1.0));
            p.rect_filled(Rect::from_min_max(egui::pos2(x(from), y - 1.5), egui::pos2(x(minute), y + 1.5)), 0.0, col);
            for at in [from, minute] {
                p.circle(egui::pos2(x(at), y), 4.5,pal.surface, egui::Stroke::new(2.5f32, pal.accent_text));
            }
            let clock = |m: u16| format!("{:02}:{:02}", m / 60, m % 60);
            said.push(format!("{}–{} {}", clock(from), clock(minute), util::format_speed(k as f64 * 1024.0)));
        }
        (from, kbps) = (minute, next);
    }
    // Now: a tick through the line.
    let at = x((now.hour() * 60 + now.minute()) as u16);
    p.vline(at, y - 8.0..=y + 8.0, egui::Stroke::new(2.0f32, pal.text));
    for h in [0u16, 6, 12, 18, 24] {
        let align = match h {
            0 => Align2::LEFT_TOP,
            24 => Align2::RIGHT_TOP,
            _ => Align2::CENTER_TOP,
        };
        p.text(egui::pos2(x(h * 60), y + 12.0), align, format!("{h:02}:00"), egui::FontId::proportional(11.0), pal.text_dim);
    }
    widgets::a11y_label(ui, rect, Id::new("timed_day_line"), said.join(", "));
}

/// The preview of another download manager's list.
struct ListPick {
    list: crate::engine::ImportList,
    chosen: Vec<bool>,
    open: bool,
    show_skipped: bool,
    /// Scrolled into view until this time.
    bring: Option<f64>,
}

impl ListPick {
    /// Returns how many were added once it is done with, by adding or cancelling.
    fn show(&mut self, ui: &mut Ui, pal: &Palette, engine: &Engine) -> Option<usize> {
        use crate::engine::SkipReason;
        const ROW: f32 = 40.0;
        let mut done = None;
        let entries = &self.list.entries;
        if !entries.is_empty() {
            ui.label(RichText::new(trf("set.list_found", &[("n", &entries.len())])).color(pal.text));
            ui.add_space(6.0);
            let chosen = &mut self.chosen;
            ScrollArea::vertical().id_salt("list_rows").max_height(ROW * 6.0).auto_shrink([false, true]).show_rows(ui, ROW, entries.len(), |ui, range| {
                for i in range {
                    let e = &entries[i];
                    let link = crate::util::without_password(&e.url);
                    let name = e.name.clone().or_else(|| crate::util::filename_from_url(&e.url)).unwrap_or_else(|| link.clone());
                    let note = if e.listed {
                        tr("set.list_listed")
                    } else if e.done.is_some() {
                        tr("set.list_finished")
                    } else if e.stopped {
                        tr("set.list_stopped")
                    } else if e.gone {
                        tr("set.list_gone")
                    } else {
                        ""
                    };
                    ui.allocate_ui_with_layout(vec2(ui.available_width(), ROW), Layout::left_to_right(Align::Center), |ui| {
                        ui.add_enabled_ui(!e.listed, |ui| {
                            let said = if note.is_empty() { name.clone() } else { format!("{name}, {note}") };
                            // Only the rows in view exist: bringing the focused one to the
                            // middle keeps the next there for Tab to reach.
                            let r = widgets::checkbox(ui, pal, &mut chosen[i], false, &said, "");
                            if r.gained_focus() {
                                r.scroll_to_me(Some(Align::Center));
                            }
                        });
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            ui.add(egui::Label::new(RichText::new(&name).color(if e.listed { pal.text_dim } else { pal.text })).truncate());
                            let under = if note.is_empty() { link.clone() } else { format!("{note} · {link}") };
                            ui.add(egui::Label::new(RichText::new(under).size(11.0).color(pal.text_faint)).truncate());
                        });
                    });
                }
            });
        }
        if self.list.over_limit > 0 {
            ui.label(RichText::new(trf("set.list_over", &[("n", &self.list.over_limit)])).size(12.0).color(pal.text_dim));
        }
        if self.list.skipped_count > 0 {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(trf("set.list_skipped", &[("n", &self.list.skipped_count)])).size(12.0).color(pal.text_dim));
                if !self.show_skipped && widgets::button(ui, pal, tr("set.list_show"), Kind::Secondary, true).clicked() {
                    self.show_skipped = true;
                }
            });
            let skipped = &self.list.skipped;
            widgets::reveal(ui, Id::new("list_skipped"), self.show_skipped, |ui| {
                ScrollArea::vertical().id_salt("list_left_out").max_height(100.0).auto_shrink([false, true]).show(ui, |ui| {
                    for s in skipped {
                        let why = tr(match s.reason {
                            SkipReason::NotALink => "set.list_not_link",
                            SkipReason::Unsupported => "set.list_unsupported",
                            SkipReason::Repeated => "set.list_repeated",
                        });
                        ui.label(RichText::new(trf("set.list_line", &[("line", &s.line), ("why", &why)])).size(12.0).color(pal.text_dim));
                        ui.add(egui::Label::new(RichText::new(&s.text).size(11.0).color(pal.text_faint)).truncate());
                    }
                });
            });
        }
        ui.add_space(10.0);
        let picked = self.chosen.iter().filter(|c| **c).count();
        ui.horizontal_wrapped(|ui| {
            if !self.list.entries.is_empty() {
                if widgets::button(ui, pal, &trf("set.list_add", &[("n", &picked)]), Kind::Primary, picked > 0).clicked() {
                    let take: Vec<_> = self.list.entries.iter().zip(&self.chosen).filter(|(_, c)| **c).map(|(e, _)| e.clone()).collect();
                    done = Some(engine.add_list(&take));
                }
                if widgets::button(ui, pal, tr("set.list_all"), Kind::Secondary, true).clicked() {
                    // Also the ones whose file is gone, which start unticked.
                    for (c, e) in self.chosen.iter_mut().zip(&self.list.entries) {
                        *c = !e.listed;
                    }
                }
                if widgets::button(ui, pal, tr("set.list_none"), Kind::Secondary, true).clicked() {
                    self.chosen.iter_mut().for_each(|c| *c = false);
                }
            }
            if widgets::button(ui, pal, tr("vid.confirm_cancel"), Kind::Secondary, true).clicked() {
                done = Some(0);
            }
        });
        done
    }
}

pub struct SettingsDialog {
    pub open: bool,
    pub visible: bool,
    pub s: Settings,
    tab: usize,
    dir_text: String,
    /// Settings → About → Changelog, once loaded (or loading).
    changelog: Option<Arc<Mutex<ReleasesState>>>,
    /// Result of the last export or import.
    backup_msg: Option<String>,
    /// A file picked for import that would change what Downtrail runs, waiting for the answer.
    import_ask: Option<std::path::PathBuf>,
    /// Another program's list, being looked over.
    list_pick: Option<ListPick>,
    /// The browsers that have a download list, looked for when first shown.
    browsers: Option<Vec<crate::engine::BrowserSource>>,
    /// A browser's list being read; filled in by the thread that reads it.
    reading: Option<Arc<Mutex<Option<anyhow::Result<crate::engine::ImportList>>>>>,
    /// What came of the last such list.
    list_msg: Option<String>,
    /// Passwords typed in the Rules tab, per rule, until saved to Credential Manager.
    rule_pw: Vec<String>,
    /// Which rules have a saved password (checked when the tab opens).
    rule_saved: Vec<bool>,
    /// A rule card folding shut, removed once it has.
    rule_removing: Option<usize>,
    /// A row of another list folding shut before it is removed: the list, and the row's index
    /// (the category's id for categories).
    folding: Option<(&'static str, u64)>,
    /// The Video tab's switch was turned on and the list of programs awaits a yes.
    video_confirm: bool,
    /// The Video tab has read the programs' versions.
    video_loaded: bool,
    find: settings_find::Find,
    /// The proxy password being typed, until saved to Credential Manager.
    proxy_pw: String,
    /// Whether a proxy password is saved (looked up when first shown).
    proxy_saved: Option<bool>,
    /// "Show history" was pressed; the app opens it.
    pub want_history: bool,
}

impl SettingsDialog {
    /// Opens on a given tab (0 General … 3 Integration, 4 Rules, 5 Video, 6 About).
    pub fn at_tab(mut self, tab: usize) -> Self {
        self.tab = tab;
        self
    }

    /// Opens on General, scrolled to "From another download manager" (the first-run card).
    pub fn at_import(mut self) -> Self {
        if let Some(entry) = settings_find::INDEX.iter().find(|e| e.title == "set.group_import") {
            self.tab = entry.tab;
            self.find.show_section(entry);
        }
        self
    }

    /// Opens with the release notes (About) already unfolded, loading into `slot`.
    pub fn with_changelog(mut self, slot: Arc<Mutex<ReleasesState>>) -> Self {
        self.changelog = Some(slot);
        self
    }

    pub fn new(s: Settings) -> Self {
        Self { open: true, visible: true, dir_text: s.download_dir.display().to_string(), s, tab: 0, changelog: None, backup_msg: None, import_ask: None, list_pick: None, browsers: None, reading: None, list_msg: None,rule_pw: Vec::new(), rule_saved: Vec::new(), rule_removing: None, folding: None, video_confirm: false, video_loaded: false, find: Default::default(), proxy_pw: String::new(), proxy_saved: None, want_history: false }
    }

    /// Returns true when the dialog asks to close.
    pub fn show(&mut self, ctx: &Context, pal: &Palette, engine: &Engine) -> bool {
        let mut close = false;
        let open = self.open;
        // The page rail beside the page; narrower in a small window.
        const RAIL: f32 = 160.0;
        let width = (ctx.screen_rect().width() - 96.0).clamp(560.0, 768.0).floor();
        let out = modal(ctx, pal, Id::new("settings_dialog"), open, width, widgets::Icon::Gear, tr("set.title"), |ui| {
            let tabs = [
                tr("set.tab_general"),
                tr("set.tab_network"),
                tr("set.tab_appearance"),
                tr("set.tab_integration"),
                tr("set.tab_rules"),
                tr("set.tab_video"),
                tr("set.tab_about"),
            ];
            // Search: every setting on every tab, by its title and description.
            let texts: Vec<(String, String)> = settings_find::INDEX.iter().map(|e| settings_find::words(e, self.s.retry_max)).collect();
            let found = settings_find::matches(&self.find.query, &texts);
            let enter = settings_find::keys(ui, &mut self.find, found.len());
            let field = Id::new("settings_search");
            if ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, Key::F)) {
                ui.memory_mut(|m| m.request_focus(field));
            }
            // A short window or a large interface size gets a shorter page that scrolls, so
            // the header and Done stay on screen (210: the dialog around the page).
            let body_h = (ui.ctx().screen_rect().height() - 210.0).clamp(240.0, 480.0).floor();
            let top = ui.cursor().min;
            let mut rail_edge = 0.0;
            let body = ui.horizontal_top(|ui| {
            // The rail's edge falls 8 px into this gap, leaving 24 px before the page's
            // text: the same as the dialog's own margin on the rail's other side.
            ui.spacing_mut().item_spacing.x = 32.0;
            ui.allocate_ui_with_layout(vec2(RAIL, body_h), Layout::top_down(Align::Min), |ui| {
                ui.set_width(RAIL);
                ui.set_min_height(body_h);
                // 28: the field's own side margins (20) and 8 more, which leaves it 16 px from
                // the rail's edge, so it runs well past the longest page name.
                // 8: with the dialog's own 16, the field is 24 px from the header too.
                ui.add_space(8.0);
                let typed = ui.add(input(&mut self.find.query).id(field).margin(Margin::symmetric(10, 10)).desired_width(RAIL - 28.0).hint_text(widgets::hint(pal, tr("set.search"))));
                if widgets::named(typed, tr("set.search")).changed() {
                    self.find.typed();
                }
                ui.add_space(8.0);
                use widgets::Icon as I;
                let icons = [I::Gear, I::Gauge, I::Panel, I::Link, I::Filter, I::CatVideo, I::Info];
                if widgets::line_rail(ui, pal, Id::new("settings_tabs"), &tabs, &icons, &mut self.tab) {
                    // Choosing a page leaves the search.
                    self.find.query.clear();
                }
            });
            // Where the rail's edge goes; drawn once the footer rule's height is known.
            rail_edge = ui.cursor().left() - 24.0;
            ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let found = settings_find::matches(&self.find.query, &texts);
            let searching = !self.find.query.trim().is_empty();
            let mut picked = None;
            if searching {
                ui.allocate_ui(vec2(ui.available_width(), body_h), |ui| {
                    ui.set_min_height(body_h);
                    ScrollArea::vertical().id_salt("settings_results").max_height(body_h).min_scrolled_height(body_h).auto_shrink([false, true]).show(ui, |ui| {
                        picked = settings_find::results(ui, pal, &mut self.find, &found, &texts, &tabs, enter);
                    });
                });
            }
            if let Some(i) = picked {
                let entry = &settings_find::INDEX[i];
                self.tab = entry.tab;
                self.find.show_row(entry);
                ui.ctx().request_repaint();
            }
            // A newly chosen page rises into place in a fixed time. An exponential approach
            // took its last pixel well after the rest had stopped, which showed as a settle.
            let now = ui.input(|i| i.time);
            let page_in = Id::new("settings_page_in");
            let (shown, mut since) = ui.data(|d| d.get_temp::<(usize, f64)>(page_in)).unwrap_or((self.tab, now - 1.0));
            if shown != self.tab {
                since = now;
            }
            ui.data_mut(|d| d.insert_temp(page_in, (self.tab, since)));
            let dist = 1.0 - anim::ease_out_cubic(anim::progress(now, since, 0.16));
            if dist > 0.0 {
                anim::request_frame(ui.ctx());
            }
            // Whole screen pixels, so that every line of text moves together.
            let ppp = ui.ctx().pixels_per_point();
            let rise = (dist * 14.0 * ppp).round() / ppp;
            let body = (!searching).then(|| ui.allocate_ui(vec2(ui.available_width(), body_h), |ui| {
                ui.set_min_height(body_h);
                let cue_id = Id::new(("settings_cue", self.tab));
                let jump = widgets::take_scroll_jump(ui.ctx(), cue_id);
                let mut area = ScrollArea::vertical()
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded);
                if let Some(y) = jump {
                    area = area.vertical_scroll_offset(y);
                }
                let sc = area
                    .drag_to_scroll(false)
                    .id_salt(("settings_scroll", self.tab))
                    .max_height(body_h)
                    .min_scrolled_height(body_h)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.multiply_opacity(1.0 - dist);
                        ui.add_space(rise);
                        // Every row ends 14 px short of the edge: room for the scroll bar,
                        // and one right edge for toggles, buttons and fields alike.
                        egui::Frame::NONE.inner_margin(Margin { right: 14, ..Default::default() }).show(ui, |ui| {
                            settings_find::arm(ui, &self.find);
                            match self.tab {
                                0 => self.general(ui, pal, engine),
                                1 => self.network(ui, pal),
                                2 => self.appearance(ui, pal),
                                3 => self.integration(ui, pal, engine),
                                4 => self.rules(ui, pal, engine),
                                5 => self.video(ui, pal, engine),
                                _ => about(ui, pal, &mut self.s, engine, &mut self.changelog),
                            }
                            settings_find::show_target(ui, pal, &mut self.find, dist < 0.05);
                        });
                        widgets::follow_focus(ui);
                    });
                (cue_id, sc.inner_rect, sc.state.offset.y, sc.content_size.y)
            }));
            body
            })
            .inner
            })
            .inner;
            // The footer stays put under a full-width rule.
            ui.add_space(8.0);
            let y = ui.cursor().top();
            ui.painter().hline(ui.max_rect().left() - 24.0..=ui.max_rect().right() + 24.0, y, Stroke::new(2.0f32, pal.border));
            // The rail's edge meets the header above and this rule below.
            ui.painter().vline(rail_edge, top.y - 16.0..=y, Stroke::new(2.0f32, pal.border));
            ui.add_space(14.0);
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if widgets::button(ui, pal, tr("set.done"), Kind::Primary, true).clicked() {
                        close = true;
                    }
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        ui.label(RichText::new(tr("set.instant")).size(11.0).color(pal.text_faint));
                    });
                });
            });
            // More above or below: the edge fades and a round arrow, in the middle of the
            // bottom row, offers the rest.
            if let Some(body) = body {
                let (cue_id, view, offset, content_h) = body.inner;
                // The arrow sits on the rule under the content it speaks for, covering none of
                // it; a short fade, so a row above isn't half there and taken for switched off.
                widgets::scroll_cue(ui, pal, cue_id, view, offset, content_h, pal.surface, 14.0, 26.0, y);
            }
        });
        self.visible = out.visible;
        close || close_requested(ctx, self.open, &out)
    }

    /// Settings → Rules: per-site folder, connections, speed limit, queue and login.
    /// Removes a rule whose card is still folding shut (the dialog is closing).
    pub fn finish_rule_removal(&mut self) {
        self.finish_fold();
        if let Some(i) = self.rule_removing.take().filter(|i| *i < self.s.site_rules.len()) {
            let site = self.s.site_rules[i].site.clone();
            if !site.trim().is_empty() {
                crate::logins::delete(&site);
            }
            self.s.site_rules.remove(i);
            self.rule_pw.remove(i);
            self.rule_saved.remove(i);
        }
    }

    /// Removes the row in `folding`.
    fn finish_fold(&mut self) {
        let Some((list, key)) = self.folding.take() else { return };
        let i = key as usize;
        match list {
            "file" if i < self.s.file_rules.len() => {
                self.s.file_rules.remove(i);
            }
            "limit" if i < self.s.more_limits.len() => {
                self.s.more_limits.remove(i);
            }
            "cat" => self.s.custom_categories.retain(|c| u64::from(c.id) != key),
            _ => {}
        }
    }

    fn rules(&mut self, ui: &mut Ui, pal: &Palette, engine: &Engine) {
        help(ui, pal, tr("set.rules_sub"));
        settings_find::mark(ui, tr("set.tab_rules"), ui.min_rect());
        ui.add_space(6.0);
        let queues = engine.queues();
        if self.rule_saved.len() != self.s.site_rules.len() {
            self.rule_saved = self.s.site_rules.iter().map(|r| !r.site.trim().is_empty() && crate::logins::load(&r.site).is_some()).collect();
        }
        self.rule_pw.resize(self.s.site_rules.len(), String::new());
        let mut remove = None;
        let mut gone = None;
        let card_id = |i: usize| Id::new(("rule_card", i));
        let manual_proxy = self.s.proxy_mode == ProxyMode::Manual;
        for i in 0..self.s.site_rules.len() {
            // Cards fold open when added and shut when removed (removed once folded away).
            let leaving = self.rule_removing == Some(i);
            let shown = widgets::reveal(ui, card_id(i), !leaving, |ui| {
            Frame::default().fill(pal.surface2).corner_radius(widgets::RADIUS).inner_margin(Margin::same(10)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                let r = &mut self.s.site_rules[i];
                ui.horizontal(|ui| {
                    ui.label(RichText::new(tr("rule.site")).color(pal.text_dim));
                    ui.add(input(&mut r.site).hint_text(widgets::hint(pal, "github.com")).desired_width(200.0));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::button(ui, pal, tr("rule.remove"), Kind::Ghost, true).clicked() {
                            remove = Some(i);
                        }
                    });
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new(tr("rule.folder")).color(pal.text_dim));
                    let w = beside_browse(ui);
                    ui.add(input(&mut r.folder).hint_text(widgets::hint(pal, tr("rule.usual"))).desired_width(w));
                    if widgets::button(ui, pal, tr("add.browse"), Kind::Secondary, true).clicked() {
                        if let Some(p) = super::file_dialog().pick_folder() {
                            r.folder = p.display().to_string();
                        }
                    }
                });
                // Wrapped: in longer languages these two rows are wider than the card.
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(tr("rule.connections")).color(pal.text_dim));
                    widgets::number_field(ui, pal, &mut r.connections, 0..=32, 1.0, 64.0, tr("rule.connections"), |d| d.custom_formatter(|v, _| if v < 1.0 { tr("rule.usual").to_string() } else { format!("{v:.0}") }));
                    ui.add_space(12.0);
                    ui.label(RichText::new(tr("rule.limit")).color(pal.text_dim));
                    widgets::number_field(ui, pal, &mut r.limit_kbps, 0..=10_000_000, 512.0, 100.0, tr("rule.limit"), |d| {
                        d.speed(16.0)
                            .custom_formatter(|v, _| if v < 1.0 { tr("menu.limit_none").to_string() } else { kbps_text(v) })
                            .custom_parser(|t| kbps_parse(t).or(Some(0.0)))
                    });
                    ui.add_space(12.0);
                    let mut names = vec![tr("rule.usual")];
                    names.extend(queues.iter().map(|q| q.display_name()));
                    let at = r.queue.and_then(|q| queues.iter().position(|x| x.id == q)).map_or(0, |p| p + 1);
                    // A dropdown doesn't wrap by itself: the label and it go to the next line
                    // together when both don't fit.
                    let label_w = ui.painter().layout_no_wrap(tr("rule.queue").to_string(), egui::TextStyle::Body.resolve(ui.style()), pal.text).size().x;
                    let drop_w = widgets::dropdown_width(ui, &names);
                    if ui.available_size_before_wrap().x < label_w + ui.spacing().item_spacing.x + drop_w {
                        ui.end_row();
                    }
                    ui.label(RichText::new(tr("rule.queue")).color(pal.text_dim));
                    if let Some(p) = widgets::dropdown(ui, pal, Id::new(("rule_q", i)), tr("rule.queue"), "", &names, at, vec2(drop_w, 34.0), false) {
                        r.queue = p.checked_sub(1).and_then(|p| queues.get(p)).map(|q| q.id);
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(tr("rule.login")).color(pal.text_dim));
                    ui.add(input(&mut r.login_user).hint_text(widgets::hint(pal, tr("rule.user"))).desired_width(140.0));
                    let hint = if self.rule_saved[i] { tr("rule.pw_saved") } else { tr("rule.pw") };
                    ui.add(egui::TextEdit::singleline(&mut self.rule_pw[i]).password(true).hint_text(widgets::hint(pal, hint)).desired_width(140.0).margin(Margin::symmetric(10, 7)));
                    let can = !r.site.trim().is_empty() && !r.login_user.trim().is_empty() && !self.rule_pw[i].is_empty();
                    if widgets::button(ui, pal, tr("rule.save_pw"), Kind::Secondary, can).clicked() && can {
                        let pw = std::mem::take(&mut self.rule_pw[i]);
                        if crate::logins::save(&r.site, r.login_user.trim(), &pw).is_ok() {
                            self.rule_saved[i] = true;
                        }
                    }
                    if self.rule_saved[i] && widgets::button(ui, pal, tr("rule.forget_pw"), Kind::Ghost, true).clicked() {
                        crate::logins::delete(&r.site);
                        self.rule_saved[i] = false;
                    }
                });
                if manual_proxy {
                    ui.add_space(6.0);
                    toggle_row(ui, pal, tr("rule.direct"), tr("rule.direct_sub"), &mut r.direct);
                }
            });
            ui.add_space(8.0);
            });
            if leaving && shown.is_none() {
                gone = Some(i);
            }
        }
        if let Some(i) = remove {
            if self.rule_removing.is_some_and(|r| r != i) {
                // Another card was already folding away: finish that one at once.
                gone = self.rule_removing;
            }
            self.rule_removing = Some(i);
        }
        if let Some(i) = gone.or_else(|| self.rule_removing.filter(|_| !anim::enabled())) {
            let site = self.s.site_rules[i].site.clone();
            if !site.trim().is_empty() {
                crate::logins::delete(&site);
            }
            self.s.site_rules.remove(i);
            self.rule_pw.remove(i);
            self.rule_saved.remove(i);
            self.rule_removing = None;
            // The cards after it move up a place: they keep being fully open.
            ui.ctx().data_mut(|d| {
                for j in i..=self.s.site_rules.len() {
                    d.insert_temp(card_id(j).with("t"), 1.0f32);
                }
            });
        }
        if widgets::icon_text_button(ui, pal, widgets::Icon::Plus, tr("rule.add"), Kind::Secondary, true).clicked() {
            self.s.site_rules.push(crate::model::SiteRule::default());
            // The new card folds open.
            let n = self.s.site_rules.len() - 1;
            ui.ctx().data_mut(|d| d.insert_temp(card_id(n).with("t"), 0.0f32));
        }
        ui.add_space(6.0);
        help(ui, pal, tr("rule.pw_note"));
        self.file_rules(ui, pal);
    }

    /// Settings → Rules → By file name: where names like "*.iso" are saved.
    fn file_rules(&mut self, ui: &mut Ui, pal: &Palette) {
        group(ui, pal, tr("set.file_rules"));
        help(ui, pal, tr("set.file_rules_sub"));
        ui.add_space(4.0);
        let mut remove = None;
        let folding = self.folding;
        let mut gone = false;
        for (i, r) in self.s.file_rules.iter_mut().enumerate() {
            let leaving = folding == Some(("file", i as u64));
            gone |= fold_row(ui, Id::new(("file_row", i)), leaving, |ui| {
            ui.horizontal(|ui| {
                let field = ui.add(input(&mut r.pattern).hint_text(widgets::hint(pal, "*.iso")).desired_width(110.0));
                widgets::named(field, tr("filerule.pattern"));
                // The buttons take their places from the right and the folder fills what's left,
                // so every row ends at the same edge.
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if widgets::icon_button(ui, pal, Id::new(("file_rule_remove", i)), widgets::Icon::Close, tr("rule.remove"), true, false).clicked() {
                        remove = Some(i);
                    }
                    if widgets::button(ui, pal, tr("add.browse"), Kind::Secondary, true).clicked() {
                        if let Some(p) = super::file_dialog().pick_folder() {
                            r.folder = p.display().to_string();
                        }
                    }
                    let w = (ui.available_width() - 20.0).max(60.0);
                    let field = ui.add(input(&mut r.folder).hint_text(widgets::hint(pal, tr("rule.folder"))).desired_width(w));
                    // A long path is cut off in the field; the whole of it on hover.
                    let field = if r.folder.is_empty() { field } else { field.on_hover_text(r.folder.as_str()) };
                    widgets::named(field, tr("rule.folder"));
                });
            });
            });
        }
        if gone {
            self.finish_fold();
            settle_rows(ui.ctx(), "file_row", self.s.file_rules.len());
        }
        if let Some(i) = remove.filter(|_| self.folding.is_none()) {
            self.folding = Some(("file", i as u64));
        }
        ui.add_space(4.0);
        if widgets::icon_text_button(ui, pal, widgets::Icon::Plus, tr("filerule.add"), Kind::Secondary, true).clicked() {
            self.s.file_rules.push(FileRule::default());
            start_shut(ui.ctx(), Id::new(("file_row", self.s.file_rules.len() - 1)));
        }
    }

    fn general(&mut self, ui: &mut Ui, pal: &Palette, engine: &Engine) {
        group_title(ui, pal, tr("set.group_app"));
        field_label(ui, pal, tr("set.language"));
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            for lang in Language::ALL {
                let label = if lang == Language::System { tr("set.lang_system") } else { lang.native_name() };
                if widgets::chip(ui, pal, Id::new(("lang", format!("{lang:?}"))), label, self.s.language == lang).clicked() {
                    self.s.language = lang;
                }
            }
        });
        ui.add_space(10.0);
        field_label(ui, pal, tr("set.close"));
        let actions = [CloseAction::Ask, CloseAction::Tray, CloseAction::Quit];
        let mut idx = actions.iter().position(|a| *a == self.s.close_action).unwrap_or(0);
        let labels = [tr("set.close_ask"), tr("set.close_tray"), tr("set.close_quit")];
        if widgets::segmented(ui, pal, Id::new("close_action"), &labels, &mut idx, ui.available_width()) {
            self.s.close_action = actions[idx];
        }
        if cfg!(windows) {
            ui.add_space(12.0);
            toggle_row(ui, pal, tr("set.startup"), tr("set.startup_sub"), &mut self.s.start_with_windows);
            // "Start minimized" only applies to sign-in launches, so it unfolds under its parent.
            let on = self.s.start_with_windows;
            widgets::reveal(ui, Id::new("start_min_reveal"), on, |ui| {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.add_space(18.0);
                    ui.vertical(|ui| {
                        ui.add_enabled_ui(on, |ui| {
                            toggle_row(ui, pal, tr("set.start_min"), tr("set.start_min_sub"), &mut self.s.start_minimized);
                        });
                    });
                });
            });
        }
        ui.add_space(8.0);
        toggle_row(ui, pal, tr("set.clipboard"), tr("set.clipboard_sub"), &mut self.s.clipboard_watch);
        ui.add_space(8.0);
        toggle_row(ui, pal, tr("set.hotkey"), tr("set.hotkey_sub"), &mut self.s.paste_hotkey);

        group(ui, pal, tr("set.group_files"));
        let lbl_set_folder = field_label(ui, pal, tr("set.folder"));
        ui.horizontal(|ui| {
            let w = beside_browse(ui);
            if widgets::named(ui.add(input(&mut self.dir_text).desired_width(w)), tr("set.folder")).labelled_by(lbl_set_folder.id).changed() {
                self.s.download_dir = PathBuf::from(self.dir_text.trim());
            }
            if widgets::button(ui, pal, tr("add.browse"), Kind::Secondary, true).clicked() {
                if let Some(p) = super::file_dialog().set_directory(&self.dir_text).pick_folder() {
                    self.dir_text = p.display().to_string();
                    self.s.download_dir = p;
                }
            }
        });
        ui.add_space(6.0);
        toggle_row(ui, pal, tr("set.sort_type"), tr("set.sort_type_sub"), &mut self.s.sort_by_type);
        {
            let on = self.s.sort_by_type;
            widgets::reveal(ui, Id::new("type_folders_reveal"), on, |ui| {
                if !on {
                    ui.disable();
                }
                ui.label(RichText::new(tr("set.folder_names")).size(12.0).color(pal.text_dim));
                // Two per line: the category's name, then its folder name (hint: the default).
                let cats: Vec<Category> = Category::ALL.into_iter().filter(|c| c.folder().is_some()).collect();
                for pair in cats.chunks(2) {
                    ui.horizontal(|ui| {
                        for cat in pair {
                            let default = cat.folder().unwrap_or_default();
                            ui.allocate_ui_with_layout(vec2(92.0, 24.0), Layout::left_to_right(Align::Center), |ui| {
                                ui.set_min_width(92.0);
                                ui.add(egui::Label::new(RichText::new(cat.label()).size(12.0).color(pal.text_faint)).truncate());
                            });
                            let name = self.s.type_folders.entry(default.to_string()).or_default();
                            let r = ui.add(TextEdit::singleline(name).hint_text(widgets::hint(pal, default)).desired_width(140.0));
                            widgets::named(r, &cat.label());
                            ui.add_space(12.0);
                        }
                    });
                }
                // Empty entries mean "the default"; they aren't kept.
                self.s.type_folders.retain(|_, v| !v.trim().is_empty());
            });
        }
        // The user's own categories: a name, its extensions (taken out of the built-in types)
        // and its folder for "sort by type".
        ui.add_space(8.0);
        field_label(ui, pal, tr("set.own_cats"));
        help(ui, pal, tr("set.own_cats_sub"));
        ui.add_space(2.0);
        // Column names over the fields, since a filled-in field shows no hint. Each field is
        // its text width plus TextEdit's 4 px margin on either side.
        widgets::reveal(ui, Id::new("cat_columns"), !self.s.custom_categories.is_empty(), |ui| {
            ui.horizontal(|ui| {
                for (w, key) in [(110.0, "set.cat_name"), (170.0, "set.cat_exts"), (110.0, "set.cat_folder")] {
                    ui.allocate_ui_with_layout(vec2(w + 8.0, 16.0), Layout::left_to_right(Align::Center), |ui| {
                        ui.set_min_width(w + 8.0);
                        ui.add_space(4.0);
                        ui.add(egui::Label::new(RichText::new(tr(key)).size(12.0).color(pal.text_faint)).truncate());
                    });
                }
            });
        });
        let mut remove = None;
        let folding = self.folding;
        let mut gone = false;
        for c in self.s.custom_categories.iter_mut() {
            let leaving = folding == Some(("cat", u64::from(c.id)));
            gone |= fold_row(ui, Id::new(("cat_row", c.id)), leaving, |ui| {
            ui.horizontal(|ui| {
                let r = ui.add(TextEdit::singleline(&mut c.name).hint_text(widgets::hint(pal, tr("set.cat_name"))).desired_width(110.0));
                widgets::named(r, tr("set.cat_name"));
                let r = ui.add(TextEdit::singleline(&mut c.exts).hint_text(widgets::hint(pal, tr("set.cat_exts_hint"))).desired_width(170.0));
                widgets::named(r, tr("set.cat_exts"));
                let hint = c.display_name();
                let r = ui.add(TextEdit::singleline(&mut c.folder).hint_text(widgets::hint(pal, hint)).desired_width(110.0));
                widgets::named(r, tr("set.cat_folder"));
                if widgets::icon_button(ui, pal, Id::new(("cat_remove", c.id)), widgets::Icon::Close, tr("set.cat_remove"), true, false).clicked() {
                    remove = Some(u64::from(c.id));
                }
            });
            });
        }
        if gone {
            self.finish_fold();
        }
        if let Some(id) = remove.filter(|_| self.folding.is_none()) {
            self.folding = Some(("cat", id));
        }
        if widgets::icon_text_button(ui, pal, widgets::Icon::Plus, tr("set.cat_add"), Kind::Secondary, true).clicked() {
            let id = self.s.custom_categories.iter().map(|c| c.id).max().map_or(1, |m| m.saturating_add(1));
            self.s.custom_categories.push(CustomCategory { id, ..Default::default() });
            start_shut(ui.ctx(), Id::new(("cat_row", id)));
        }
        ui.add_space(8.0);
        field_label(ui, pal, tr("set.template"));
        let tl = ui.add(input(&mut self.s.name_template).hint_text(widgets::hint(pal, tr("set.template_hint"))));
        widgets::named(tl, tr("set.template"));
        help(ui, pal, tr("set.template_sub"));
        ui.add_space(8.0);
        field_label(ui, pal, tr("set.existing"));
        let mut idx = usize::from(self.s.replace_existing);
        if widgets::segmented(ui, pal, Id::new("set_existing"), &[tr("existing.rename"), tr("existing.replace")], &mut idx, ui.available_width()) {
            self.s.replace_existing = idx == 1;
        }
        ui.add_space(8.0);
        toggle_row(ui, pal, tr("set.delete_perm"), tr("set.delete_perm_sub"), &mut self.s.delete_permanently);

        group(ui, pal, tr("set.group_download"));
        field_label(ui, pal, tr("set.connections"));
        ui.horizontal(|ui| widgets::named_slider(ui, pal, &mut self.s.connections,1..=32, tr("set.connections"), |s| s, |d| d));
        help(ui, pal, tr("set.connections_help"));
        ui.add_space(8.0);
        toggle_row(ui, pal, tr("set.auto_resume"), tr("set.auto_resume_sub"), &mut self.s.auto_resume);
        ui.add_space(6.0);
        let sub = trf("set.retry_sub", &[("n", &self.s.retry_max)]);
        toggle_row(ui, pal, tr("set.retry"), &sub, &mut self.s.retry_failed);
        ui.add_space(6.0);
        toggle_row(ui, pal, tr("set.keep_awake"), tr("set.keep_awake_sub"), &mut self.s.keep_awake);
        // Metered connection, battery and full screen: keep going, slow down, or pause.
        let actions = [PowerAction::Continue, PowerAction::SlowDown, PowerAction::Pause];
        let labels = [tr("power.continue"), tr("power.slow"), tr("power.pause")];
        for (title, id, value) in [
            (tr("set.metered"), "power_metered", &mut self.s.on_metered),
            (tr("set.battery"), "power_battery", &mut self.s.on_battery),
            (tr("set.fullscreen"), "power_fullscreen", &mut self.s.on_fullscreen),
        ] {
            ui.add_space(8.0);
            field_label(ui, pal, title);
            let mut idx = actions.iter().position(|a| a == value).unwrap_or(0);
            if widgets::segmented(ui, pal, Id::new(id), &labels, &mut idx, ui.available_width()) {
                *value = actions[idx];
            }
        }
        // Only worth asking when something pauses: which downloads wait (the big ones) and which go on.
        if [self.s.on_metered, self.s.on_battery, self.s.on_fullscreen].contains(&PowerAction::Pause) {
            ui.add_space(8.0);
            field_label(ui, pal, tr("set.policy_min"));
            let sizes = [0u32, 10, 100, 1000];
            let mut idx = sizes.iter().position(|m| *m == self.s.policy_min_mb).unwrap_or(0);
            let labels = [tr("set.policy_all"), tr("set.policy_10"), tr("set.policy_100"), tr("set.policy_1000")];
            if widgets::segmented(ui, pal, Id::new("policy_min"), &labels, &mut idx, ui.available_width()) {
                self.s.policy_min_mb = sizes[idx];
            }
            help(ui, pal, tr("set.policy_min_sub"));
        }
        ui.label(RichText::new(tr("set.power_sub")).size(12.0).color(pal.text_faint));

        group(ui, pal, tr("set.group_finish"));
        toggle_row(ui, pal, tr("set.scan"), tr("set.scan_sub"), &mut self.s.scan_downloads);
        ui.add_space(6.0);
        toggle_row(ui, pal, tr("set.find_ck"), tr("set.find_ck_sub"), &mut self.s.find_checksums);
        ui.add_space(6.0);
        toggle_row(ui, pal, tr("set.extract"), tr("set.extract_sub"), &mut self.s.auto_extract);
        if self.s.auto_extract {
            ui.add_space(6.0);
            toggle_row(ui, pal, tr("set.extract_delete"), tr("set.extract_delete_sub"), &mut self.s.delete_after_extract);
        }
        ui.add_space(8.0);
        field_label(ui, pal, tr("set.command"));
        let cl = ui.add(input(&mut self.s.after_command).hint_text(widgets::hint(pal, "\"C:\\Tools\\scan.exe\" {file}")));
        widgets::named(cl, tr("set.command"));
        help(ui, pal, tr("set.command_sub"));
        ui.add_space(4.0);
        toggle_row(ui, pal, tr("set.allow_commands"), tr("set.allow_commands_sub"), &mut self.s.allow_commands);

        group(ui, pal, tr("set.group_notify"));
        toggle_row(ui, pal, tr("set.notify"), tr("set.notify_sub"), &mut self.s.notify);
        ui.add_space(6.0);
        toggle_row(ui, pal, tr("set.desktop"), tr("set.desktop_sub"), &mut self.s.desktop_notify);
        // What those two are used for.
        ui.add_space(6.0);
        toggle_row(ui, pal, tr("set.notify_finished"), tr("set.notify_finished_sub"), &mut self.s.notify_finished);
        ui.add_space(6.0);
        toggle_row(ui, pal, tr("set.notify_failed"), tr("set.notify_failed_sub"), &mut self.s.notify_failed);
        ui.add_space(6.0);
        self.sound_rows(ui, pal);
        ui.add_space(6.0);
        toggle_row(ui, pal, tr("set.quiet"), tr("set.quiet_sub"), &mut self.s.quiet_hours);
        widgets::reveal(ui, egui::Id::new("quiet_times"), self.s.quiet_hours, |ui| {
            for (label, minutes) in [(tr("set.quiet_from"), &mut self.s.quiet_from), (tr("set.quiet_to"), &mut self.s.quiet_to)] {
                ui.horizontal(|ui| {
                    ui.label(label);
                    let (mut h, mut m) = ((*minutes / 60) as u8, (*minutes % 60) as u8);
                    time_edit(ui, pal, &mut h, &mut m, label);
                    *minutes = u16::from(h) * 60 + u16::from(m);
                });
            }
        });
        ui.add_space(8.0);
        field_label(ui, pal, tr("set.auto_clear"));
        let days = [0u32, 1, 7, 30];
        let mut idx = days.iter().position(|d| *d == self.s.auto_clear_days).unwrap_or(0);
        let labels = [tr("set.auto_never"), tr("set.auto_1"), tr("set.auto_7"), tr("set.auto_30")];
        if widgets::segmented(ui, pal, Id::new("auto_clear"), &labels, &mut idx, ui.available_width()) {
            self.s.auto_clear_days = days[idx];
        }
        help(ui, pal, tr("set.auto_clear_help"));
        ui.add_space(8.0);
        toggle_row(ui, pal, tr("set.history"), tr("set.history_sub"), &mut self.s.keep_history);
        ui.add_space(4.0);
        if widgets::button(ui, pal, tr("set.history_show"), Kind::Secondary, true).clicked() {
            self.want_history = true;
        }

        // Back up / move to another PC.
        group(ui, pal, tr("set.group_backup"));
        toggle_row(ui, pal, tr("set.auto_backup"), tr("set.auto_backup_sub"), &mut self.s.auto_backup);
        if self.s.auto_backup && engine.backup_dir().is_dir() && widgets::button(ui, pal, tr("set.backup_folder"), Kind::Secondary, true).clicked() {
            let _ = open::that_detached(engine.backup_dir());
        }
        ui.add_space(8.0);
        ui.label(RichText::new(tr("set.backup_sub")).size(12.0).color(pal.text_faint));
        ui.horizontal(|ui| {
            if widgets::button(ui, pal, tr("set.export"), Kind::Secondary, true).clicked() {
                if let Some(path) = super::file_dialog().set_file_name("Downtrail-backup.json").add_filter("Downtrail backup", &["json"]).save_file() {
                    self.backup_msg = Some(match engine.export(&path) {
                        Ok(()) => trf("set.exported", &[("file", &path.display())]),
                        Err(e) => trf("set.backup_failed", &[("error", &format!("{e:#}"))]),
                    });
                }
            }
            if widgets::button(ui, pal, tr("set.import"), Kind::Secondary, true).clicked() {
                if let Some(path) = super::file_dialog().add_filter("Downtrail backup", &["json"]).pick_file() {
                    match engine.import_runs_programs(&path) {
                        Ok(true) => (self.import_ask, self.backup_msg) = (Some(path), None),
                        Ok(false) => self.run_import(engine, &path, false),
                        Err(e) => self.backup_msg = Some(trf("set.backup_failed", &[("error", &format!("{e:#}"))])),
                    }
                }
            }
        });
        if let Some(path) = self.import_ask.clone() {
            ui.add_space(8.0);
            Frame::default().fill(pal.input).corner_radius(widgets::RADIUS).inner_margin(Margin::same(12)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(tr("set.import_asks")).color(pal.text));
                ui.add_space(2.0);
                ui.label(RichText::new(tr("set.import_asks_sub")).size(12.0).color(pal.text_dim));
                ui.add_space(12.0);
                ui.horizontal_wrapped(|ui| {
                    if widgets::button(ui, pal, tr("set.import_safe"), Kind::Primary, true).clicked() {
                        self.import_ask = None;
                        self.run_import(engine, &path, false);
                    }
                    if widgets::button(ui, pal, tr("set.import_all"), Kind::Secondary, true).clicked() {
                        self.import_ask = None;
                        self.run_import(engine, &path, true);
                    }
                    if widgets::button(ui, pal, tr("vid.confirm_cancel"), Kind::Secondary, true).clicked() {
                        self.import_ask = None;
                    }
                });
            });
        }
        if let Some(msg) = &self.backup_msg {
            ui.label(RichText::new(msg).size(12.0).color(pal.text_dim));
        }

        self.list_rows(ui, pal, engine);
    }

    /// Another download manager's list: pick a file, see what is in it, choose what to take.
    fn list_rows(&mut self, ui: &mut Ui, pal: &Palette, engine: &Engine) {
        group(ui, pal, tr("set.group_import"));
        ui.label(RichText::new(tr("set.import_list_sub")).size(12.0).color(pal.text_faint));
        if widgets::button(ui, pal, tr("set.import_list"), Kind::Secondary, true).clicked() {
            let file = super::file_dialog()
                .add_filter("aria2, IDM, Gopeed, AB, links", &["ef2", "txt", "session", "aria2", "list", "db", "json"])
                .add_filter("*", &["*"])
                .pick_file();
            if let Some(path) = file {
                self.read_list(engine, &path);
            }
        }
        // A long history takes a while, so it is read away from the window's own thread.
        if let Some(read) = self.reading.as_ref().and_then(|slot| slot.lock().take()) {
            self.reading = None;
            self.show_list(read);
        }
        let idle = self.reading.is_none();
        let browsers = self.browsers.get_or_insert_with(crate::engine::browser_sources);
        let mut picked = None;
        if !browsers.is_empty() {
            ui.add_space(6.0);
            ui.label(RichText::new(tr("set.import_browser")).size(12.0).color(pal.text_faint));
            ui.horizontal_wrapped(|ui| {
                for source in browsers.iter() {
                    if widgets::button(ui, pal, &source.label, Kind::Secondary, idle).clicked() {
                        picked = Some(source.clone());
                    }
                }
            });
        }
        if let Some(source) = picked {
            self.list_msg = None;
            self.list_pick = None;
            let slot = Arc::new(Mutex::new(None));
            self.reading = Some(slot.clone());
            let (engine, ctx) = (engine.clone(), ui.ctx().clone());
            std::thread::spawn(move || {
                *slot.lock() = Some(engine.read_browser(&source));
                ctx.request_repaint();
            });
        }
        if self.reading.is_some() {
            ui.label(RichText::new(tr("set.list_reading")).size(12.0).color(pal.text_faint));
        }
        let open = self.list_pick.as_ref().is_some_and(|p| p.open);
        if let Some(pick) = self.list_pick.as_mut() {
            let mut added = None;
            widgets::reveal(ui, Id::new("list_pick"), open, |ui| {
                ui.add_space(8.0);
                let panel = Frame::default().fill(pal.input).corner_radius(widgets::RADIUS).inner_margin(Margin::same(12)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    added = pick.show(ui, pal, engine);
                });
                // It opens at the foot of the page: brought into view while it unfolds.
                let now = ui.input(|i| i.time);
                if now < *pick.bring.get_or_insert(now + 0.4) {
                    panel.response.scroll_to_me(None);
                }
            });
            if let Some(n) = added {
                pick.open = false;
                self.list_msg = (n > 0).then(|| trf("set.list_added", &[("n", &n)]));
            }
        }
        if let Some(msg) = &self.list_msg {
            ui.label(RichText::new(msg).size(12.0).color(pal.text_dim));
        }
    }

    /// Reads a chosen list and opens its preview, or says why there is none.
    pub fn read_list(&mut self, engine: &Engine, path: &std::path::Path) {
        self.list_msg = None;
        self.show_list(engine.read_list(path));
    }

    fn show_list(&mut self, read: anyhow::Result<crate::engine::ImportList>) {
        match read {
            Ok(list) if list.entries.is_empty() && list.skipped_count == 0 => {
                self.list_pick = None;
                self.list_msg = Some(tr("set.list_empty").to_string());
            }
            Ok(list) => {
                let chosen = list.entries.iter().map(|e| !e.listed && !e.gone && !e.stopped).collect();
                self.list_pick = Some(ListPick { list, chosen, open: true, show_skipped: false, bring: None });
            }
            Err(e) => {
                self.list_pick = None;
                self.list_msg = Some(trf("set.backup_failed", &[("error", &format!("{e:#}"))]));
            }
        }
    }

    fn run_import(&mut self, engine: &Engine, path: &std::path::Path, programs: bool) {
        self.backup_msg = Some(match engine.import(path, programs) {
            Ok(sum) => {
                // The imported settings are now the current ones; don't overwrite them.
                self.s = engine.settings();
                self.dir_text = self.s.download_dir.display().to_string();
                trf("set.imported", &[("n", &sum.downloads), ("q", &sum.queues)])
            }
            Err(e) => trf("set.backup_failed", &[("error", &format!("{e:#}"))]),
        });
    }

    /// The finish sounds and the alert sounds, how loud, and a way to hear them.
    fn sound_rows(&mut self, ui: &mut Ui, pal: &Palette) {
        use crate::model::*;
        use crate::sound::{play, set_level, Tone};
        let was = (self.s.finish_sound, self.s.attention_sound);
        toggle_row(ui, pal, tr("set.finish_sound"), tr("set.finish_sound_sub"), &mut self.s.finish_sound);
        ui.add_space(6.0);
        toggle_row(ui, pal, tr("set.alert_sound"), tr("set.alert_sound_sub"), &mut self.s.attention_sound);
        // Turning one on lets you hear it.
        let turned_on = [(Tone::Finish, self.s.finish_sound && !was.0), (Tone::Failed, self.s.attention_sound && !was.1)];
        let mut hear = turned_on.into_iter().find(|t| t.1).map(|t| t.0);
        widgets::reveal(ui, Id::new("alert_kinds"), self.s.attention_sound, |ui| {
            for (bit, key, tone) in [
                (ALERT_FAILED, "set.alert_failed", Tone::Failed),
                (ALERT_THREAT, "set.alert_threat", Tone::Unsafe),
                (ALERT_CHECKSUM, "set.alert_checksum", Tone::Unsafe),
                (ALERT_DISK, "set.alert_disk", Tone::Limit),
                (ALERT_LIMIT, "set.alert_limit", Tone::Limit),
                (ALERT_PHONE, "set.alert_phone", Tone::Phone),
            ] {
                let mut on = self.s.quiet_alerts & bit == 0;
                if widgets::checkbox(ui, pal, &mut on, false, tr(key), tr(key)).changed() {
                    self.s.quiet_alerts ^= bit;
                    if on {
                        hear = Some(tone);
                    }
                }
            }
        });
        widgets::reveal(ui, Id::new("sound_level"), self.s.finish_sound || self.s.attention_sound, |ui| {
            ui.add_space(4.0);
            field_label(ui, pal, tr("set.sound_level"));
            let labels = [tr("set.level_low"), tr("set.level_mid"), tr("set.level_high")];
            let mut idx = usize::from(self.s.sound_level.min(2));
            if widgets::segmented(ui, pal, Id::new("sound_level_choice"), &labels, &mut idx, ui.available_width()) {
                self.s.sound_level = idx as u8;
                hear = Some(if self.s.finish_sound { Tone::Finish } else { Tone::Failed });
            }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if widgets::button(ui, pal, tr("set.play_finish"), Kind::Secondary, true).clicked() {
                    hear = Some(Tone::Finish);
                }
                if widgets::button(ui, pal, tr("set.play_alert"), Kind::Secondary, true).clicked() {
                    hear = Some(Tone::Failed);
                }
            });
        });
        if let Some(tone) = hear {
            set_level(self.s.sound_level);
            play(tone);
        }
    }

    fn network(&mut self, ui: &mut Ui, pal: &Palette) {
        toggle_row(ui, pal, tr("set.limit"), tr("set.limit_sub"), &mut self.s.speed_limit_enabled);
        {
            let on = self.s.speed_limit_enabled;
            widgets::reveal(ui, Id::new("limit_reveal"), on, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(tr("set.max_speed")).color(pal.text_dim));
                    ui.add_enabled_ui(self.s.speed_limit_enabled, |ui| {
                        let off = kbps_text(self.s.speed_limit_kbps as f64);
                        widgets::number_field_as(ui, pal, &mut self.s.speed_limit_kbps, 16..=10_000_000, 512.0, 100.0, tr("set.max_speed"), &off, |d| {
                            d.speed(16.0).custom_formatter(|v, _| kbps_text(v)).custom_parser(kbps_parse)
                        });
                    });
                    for (label, v) in [("512 KB/s", 512), ("2 MB/s", 2048), ("10 MB/s", 10240)] {
                        if widgets::chip(ui, pal, Id::new(("preset", v)), label, self.s.speed_limit_kbps == v).clicked() {
                            self.s.speed_limit_kbps = v;
                        }
                    }
                });
                // A line of its own, kept even when empty, so the page below doesn't move.
                ui.horizontal(|ui| {
                    ui.set_min_height(25.0);
                    mb_hint(ui, pal, self.s.speed_limit_kbps);
                });
            });
        }
        ui.add_space(4.0);
        toggle_row(ui, pal, tr("set.timed"), tr("set.timed_sub"), &mut self.s.timed_limit.enabled);
        {
            let on = self.s.timed_limit.enabled;
            let folding = self.folding;
            let mut gone = false;
            widgets::reveal(ui, Id::new("timed_reveal"), on, |ui| {
                if !on {
                    ui.disable();
                }
                day_line(ui, pal, &self.s);
                timed_window(ui, pal, 0, &mut self.s.timed_limit);
                let mut remove = None;
                for (i, t) in self.s.more_limits.iter_mut().enumerate() {
                    let leaving = folding == Some(("limit", i as u64));
                    gone |= fold_row(ui, Id::new(("limit_row", i)), leaving, |ui| {
                        ui.add_space(10.0);
                        if timed_window(ui, pal, i + 1, t) {
                            remove = Some(i);
                        }
                    });
                }
                if let Some(i) = remove.filter(|_| self.folding.is_none()) {
                    self.folding = Some(("limit", i as u64));
                }
                if self.s.more_limits.len() + 1 < crate::model::MAX_LIMIT_WINDOWS {
                    ui.add_space(8.0);
                    if widgets::button(ui, pal, tr("set.timed_add"), widgets::Kind::Secondary, true).clicked() {
                        // Starts as the night after the first window, at a higher speed.
                        self.s.more_limits.push(crate::model::TimedLimit { enabled: true, from_h: 22, to_h: 6, kbps: 10240, days: [true; 7], ..Default::default() });
                        start_shut(ui.ctx(), Id::new(("limit_row", self.s.more_limits.len() - 1)));
                    }
                }
            });
            if gone {
                self.finish_fold();
                settle_rows(ui.ctx(), "limit_row", self.s.more_limits.len());
            }
        }
        ui.add_space(10.0);
        toggle_row(ui, pal, tr("set.polite"), tr("set.polite_sub"), &mut self.s.polite);
        ui.add_space(12.0);
        field_label(ui, pal, tr("set.retries"));
        ui.horizontal(|ui| widgets::named_slider(ui, pal, &mut self.s.max_retries,0..=20, tr("set.retries"), |s| s, |d| d));
        help(ui, pal, tr("set.retries_help"));
        ui.add_space(12.0);
        field_label(ui, pal, tr("set.per_site"));
        let caps = [0u32, 1, 2, 3, 5];
        let mut idx = caps.iter().position(|c| *c == self.s.per_site_max).unwrap_or(0);
        let labels = [tr("set.per_site_off"), "1", "2", "3", "5"];
        if widgets::segmented(ui, pal, Id::new("per_site"), &labels, &mut idx, ui.available_width()) {
            self.s.per_site_max = caps[idx];
        }
        help(ui, pal, tr("set.per_site_sub"));
        ui.add_space(12.0);
        field_label(ui, pal, tr("set.month"));
        ui.horizontal(|ui| {
            widgets::number_field(ui, pal, &mut self.s.month_limit_gb, 0..=100_000, 1.0, 80.0, tr("set.month"), |d| d.suffix(" GB"));
        });
        help(ui, pal, tr("set.month_sub"));
        if self.s.month_limit_gb > 0 {
            ui.add_space(6.0);
            toggle_row(ui, pal, tr("set.month_pause"), tr("set.month_pause_sub"), &mut self.s.month_limit_pause);
        }
        self.proxy(ui, pal);
    }

    /// Settings → Network → Proxy.
    fn proxy(&mut self, ui: &mut Ui, pal: &Palette) {
        group(ui, pal, tr("set.proxy"));
        const MODES: [ProxyMode; 3] = [ProxyMode::System, ProxyMode::Direct, ProxyMode::Manual];
        let labels = [tr("set.proxy_system"), tr("set.proxy_none"), tr("set.proxy_manual")];
        let mut mode = MODES.iter().position(|m| *m == self.s.proxy_mode).unwrap_or(0);
        if widgets::segmented(ui, pal, Id::new("proxy_mode"), &labels, &mut mode, ui.available_width()) {
            self.s.proxy_mode = MODES[mode];
        }
        help(ui, pal, tr(match self.s.proxy_mode {
            ProxyMode::System => "set.proxy_system_sub",
            ProxyMode::Direct => "set.proxy_none_sub",
            ProxyMode::Manual => "set.proxy_manual_sub",
        }));
        let manual = self.s.proxy_mode == ProxyMode::Manual;
        widgets::reveal(ui, Id::new("proxy_reveal"), manual, |ui| {
            if !manual {
                ui.disable();
            }
            ui.add_space(6.0);
            let label = field_label(ui, pal, tr("set.proxy_address"));
            let r = ui.add(input(&mut self.s.proxy_url).hint_text(widgets::hint(pal, "socks5://127.0.0.1:1080")).desired_width(ui.available_width() - 20.0));
            widgets::named(r, tr("set.proxy_address")).labelled_by(label.id);
            if !self.s.proxy_url.trim().is_empty() && crate::proxy::parse(&self.s.proxy_url).is_none() {
                ui.label(RichText::new(tr("set.proxy_bad")).size(12.0).color(pal.danger));
            }
            field_label(ui, pal, tr("set.proxy_login"));
            let saved = *self.proxy_saved.get_or_insert_with(|| crate::logins::load_proxy().is_some());
            ui.horizontal_wrapped(|ui| {
                let r = ui.add(input(&mut self.s.proxy_user).hint_text(widgets::hint(pal, tr("rule.user"))).desired_width(140.0));
                widgets::named(r, tr("rule.user"));
                let hint = if saved { tr("rule.pw_saved") } else { tr("rule.pw") };
                let r = ui.add(TextEdit::singleline(&mut self.proxy_pw).password(true).hint_text(widgets::hint(pal, hint)).desired_width(140.0).margin(Margin::symmetric(10, 7)));
                widgets::named(r, tr("rule.pw"));
                let can = !self.s.proxy_user.trim().is_empty() && !self.proxy_pw.is_empty();
                if widgets::button(ui, pal, tr("rule.save_pw"), Kind::Secondary, can).clicked() && can {
                    let pw = std::mem::take(&mut self.proxy_pw);
                    if crate::logins::save_proxy(self.s.proxy_user.trim(), &pw).is_ok() {
                        self.proxy_saved = Some(true);
                        crate::proxy::activate(crate::proxy::Config::of(&self.s));
                    }
                }
                if saved && widgets::button(ui, pal, tr("rule.forget_pw"), Kind::Ghost, true).clicked() {
                    crate::logins::delete_proxy();
                    self.proxy_saved = Some(false);
                    crate::proxy::activate(crate::proxy::Config::of(&self.s));
                }
            });
            let label = field_label(ui, pal, tr("set.proxy_bypass"));
            let r = ui.add(input(&mut self.s.proxy_bypass).hint_text(widgets::hint(pal, "example.com, nas.lan")).desired_width(ui.available_width() - 20.0));
            widgets::named(r, tr("set.proxy_bypass")).labelled_by(label.id);
            help(ui, pal, tr("set.proxy_bypass_sub"));
        });
    }

    fn appearance(&mut self, ui: &mut Ui, pal: &Palette) {
        group_title(ui, pal, tr("set.group_colors"));
        if crate::win32::contrast_colors().is_some() {
            help(ui, pal, tr("set.contrast_on"));
        }
        field_label(ui, pal, tr("set.theme"));
        let system_dark = ui.ctx().system_theme().is_none_or(|t| t == egui::Theme::Dark);
        let accent = theme::accent_color(self.s.accent, theme::is_dark(self.s.theme, system_dark));
        let gap = 10.0;
        let card_w = ((ui.available_width() - 2.0 * gap) / 3.0).floor();
        for chunk in ThemeId::ALL.chunks(3) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for id in chunk {
                    if theme_card(ui, pal, *id, self.s.theme == *id, accent, system_dark, card_w).clicked() {
                        self.s.theme = *id;
                    }
                }
            });
            ui.add_space(4.0);
        }
        ui.add_space(8.0);
        field_label(ui, pal, tr("set.accent"));
        ui.horizontal(|ui| {
            // First swatch: follow the Windows accent colour (marked with a small Windows logo).
            {
                let dark = theme::is_dark(self.s.theme, system_dark);
                let col = theme::accent_color(theme::ACCENT_SYSTEM, dark);
                let (rect, resp) = ui.allocate_exact_size(vec2(36.0, 36.0), Sense::click());
                let id = Id::new(("swatch", "system"));
                let s = anim::bool_anim(ui.ctx(), id, self.s.accent == theme::ACCENT_SYSTEM, 14.0);
                let h = anim::bool_anim(ui.ctx(), id.with("h"), resp.hovered(), 16.0);
                let painter = ui.painter();
                let c = rect.center();
                widgets::dot(painter, c, 11.0 + h * 1.5, col);
                if s > 0.01 {
                    widgets::dot_stroke(painter, c, 13.5 + 2.5 * s, Stroke::new(2.0f32, fade(col, s)));
                    widgets::paint_tick(painter, c, 11.0 * s.max(0.3), fade(Color32::WHITE, s));
                } else {
                    for (dx, dy) in [(-2.3, -2.3), (2.3, -2.3), (-2.3, 2.3), (2.3, 2.3)] {
                        painter.rect_filled(Rect::from_center_size(c + vec2(dx, dy), vec2(3.6, 3.6)), 0.5, Color32::WHITE);
                    }
                }
                if resp.has_focus() {
                    widgets::focus_ring(painter, Rect::from_center_size(c, vec2(26.0, 26.0)), widgets::RADIUS, pal);
                }
                if resp.clicked() {
                    self.s.accent = theme::ACCENT_SYSTEM;
                }
                resp.on_hover_text(tr("accent.system"));
            }
            for (i, (key, col)) in theme::ACCENTS.iter().enumerate() {
                let (rect, resp) = ui.allocate_exact_size(vec2(36.0, 36.0), Sense::click());
                let id = Id::new(("swatch", i));
                let s = anim::bool_anim(ui.ctx(), id, self.s.accent == i, 14.0);
                let h = anim::bool_anim(ui.ctx(), id.with("h"), resp.hovered(), 16.0);
                let painter = ui.painter();
                let c = rect.center();
                widgets::dot(painter, c, 11.0 + h * 1.5, *col);
                if s > 0.01 {
                    widgets::dot_stroke(painter, c, 13.5 + 2.5 * s, Stroke::new(2.0f32, fade(*col, s)));
                    widgets::paint_tick(painter, c, 11.0 * s.max(0.3), fade(Color32::WHITE, s));
                }
                if resp.has_focus() {
                    widgets::focus_ring(painter, Rect::from_center_size(c, vec2(26.0, 26.0)), widgets::RADIUS, pal);
                }
                if resp.clicked() {
                    self.s.accent = i;
                }
                resp.on_hover_text(tr(key));
            }
        });
        group(ui, pal, tr("set.group_layout"));
        toggle_row(ui, pal, tr("set.compact"), tr("set.compact_sub"), &mut self.s.compact_titlebar);
        ui.add_space(6.0);
        toggle_row(ui, pal, tr("set.compact_rows"), tr("set.compact_rows_sub"), &mut self.s.compact_rows);
        ui.add_space(8.0);
        field_label(ui, pal, tr("set.zoom"));
        ui.horizontal(|ui| {
            let mut pct = (self.s.ui_zoom * 100.0).round();
            if widgets::named_slider(ui, pal, &mut pct,70.0..=160.0, tr("set.zoom"), |s| s.step_by(10.0), |d| d.suffix("%").speed(1.0).max_decimals(0)).changed() {
                self.s.ui_zoom = pct / 100.0;
            }
            ui.add_space(6.0);
            ui.label(RichText::new(tr("set.zoom_keys")).size(12.0).color(pal.text_faint));
        });
        group(ui, pal, tr("set.group_motion"));
        toggle_row(ui, pal, tr("set.celebrate"), tr("set.celebrate_sub"), &mut self.s.celebrate);
        ui.add_space(6.0);
        // Windows' own "Animation effects" switch wins: shown on, and changed there.
        let os_off = anim::os_motion_off(ui.ctx());
        if os_off {
            ui.add_enabled_ui(false, |ui| toggle_row(ui, pal, tr("set.reduce"), tr("set.reduce_os"), &mut true));
        } else {
            toggle_row(ui, pal, tr("set.reduce"), tr("set.reduce_sub"), &mut self.s.reduce_motion);
        }
        ui.add_space(6.0);
        field_label(ui, pal, tr("set.anim_speed"));
        ui.add_enabled_ui(!self.s.reduce_motion && !os_off, |ui| {
            ui.horizontal(|ui| {
                widgets::named_slider(ui, pal, &mut self.s.anim_speed,0.25..=2.5, tr("set.anim_speed"), |s| s, |d| d.suffix("×").fixed_decimals(2).speed(0.01))
            })
        });
        group(ui, pal, tr("set.group_graphics"));
        field_label(ui, pal, tr("set.graphics"));
        // In the order of the `GRAPHICS_*` values.
        let labels = [tr("set.graphics_auto"), "DirectX 12", "Vulkan"];
        let mut idx = usize::from(self.s.graphics.min(GRAPHICS_VULKAN));
        if widgets::segmented(ui, pal, Id::new("graphics_choice"), &labels, &mut idx, ui.available_width()) {
            self.s.graphics = idx as u8;
        }
        ui.add_space(4.0);
        if let Some(now) = super::DRAWN_WITH.get() {
            help(ui, pal, &trf("set.graphics_now", &[("name", now)]));
        }
        help(ui, pal, tr("set.graphics_restart"));
        widgets::reveal(ui, Id::new("graphics_warning"), self.s.graphics != GRAPHICS_AUTO, |ui| {
            ui.label(RichText::new(tr("set.graphics_warn")).size(12.0).color(pal.warning));
        });
    }

    fn integration(&mut self, ui: &mut Ui, pal: &Palette, engine: &Engine) {
        toggle_row(ui, pal, tr("set.integration"), tr("set.integration_sub"), &mut self.s.integration);
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let l = ui.label(RichText::new(tr("set.port")).color(pal.text_dim));
            settings_find::mark(ui, tr("set.port"), l.rect);
            widgets::number_field(ui, pal, &mut self.s.port, 1024..=65535, 1.0, 60.0, tr("set.port"), |d| d);
            let (col, txt) = match engine.integration_state() {
                IntegrationState::Listening(p) => (pal.success, trf("set.listening", &[("port", &p)])),
                IntegrationState::Starting => (pal.warning, tr("set.starting").to_string()),
                IntegrationState::Disabled => (pal.text_faint, tr("set.off").to_string()),
                IntegrationState::Failed(e) => (pal.danger, e),
            };
            ui.add_space(8.0);
            let (dot_rect, _) = ui.allocate_exact_size(vec2(10.0, 10.0), Sense::hover());
            widgets::dot(ui.painter(), dot_rect.center(), 3.5, col);
            ui.label(RichText::new(txt).size(12.0).color(pal.text_dim));
        });
        ui.add_space(12.0);
        // Opt-in: links normally wait in the New download dialog for the user's OK.
        ui.add_enabled_ui(self.s.integration, |ui| {
            toggle_row(ui, pal, tr("set.silent"), tr("set.silent_sub"), &mut self.s.silent_start);
        });
        toggle_row(ui, pal, tr("set.cli_start"), tr("set.cli_start_sub"), &mut self.s.cli_start);
        // The browsers whose extension has been in touch since Downtrail started.
        group(ui, pal, tr("set.ext_title"));
        ui.add_space(6.0);
        let seen = engine.extensions_seen();
        if seen.is_empty() {
            help(ui, pal, tr("set.ext_none"));
        }
        for (browser, version, at) in &seen {
            let name = match browser.as_str() {
                "firefox" => "Firefox".to_string(),
                "edge" => "Edge".to_string(),
                "chrome" => tr("set.ext_chromium").to_string(),
                _ => tr("set.ext_other").to_string(),
            };
            ui.horizontal_wrapped(|ui| {
                let ago = super::topbar::relative_time(*at);
                ui.label(RichText::new(trf("set.ext_line", &[("browser", &name), ("v", version), ("ago", &ago)])).size(12.0).color(pal.text_dim));
                if version_older(version, LATEST_EXTENSION) {
                    ui.label(RichText::new(trf("set.ext_old", &[("v", &LATEST_EXTENSION)])).size(12.0).color(pal.warning));
                }
            });
        }
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            if link(ui, pal, tr("set.ext_get_firefox")).clicked() {
                let _ = open::that(FIREFOX_ADDON_URL);
            }
            ui.add_space(8.0);
            if link(ui, pal, tr("set.ext_get_chromium")).clicked() {
                let _ = open::that(format!("{REPO_URL}/releases/latest"));
            }
        });
        ui.add_space(10.0);
        field_label(ui, pal, tr("set.send_from"));
        let sample = format!(
            "curl -X POST http://127.0.0.1:{}/add \\\n  -d '{{\"url\":\"https://example.com/file.zip\"}}'\n\nGET  http://127.0.0.1:{}/add?url=<link>",
            self.s.port, self.s.port
        );
        Frame::default()
            .fill(pal.input)
            .corner_radius(widgets::RADIUS)
            .inner_margin(Margin::same(10))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(sample).monospace().size(12.0).color(pal.text_dim));
            });
        ui.add_space(6.0);
        help(ui, pal, tr("set.integration_note"));
        self.phone(ui, pal, engine);
    }

    /// Settings → Integration: "Control from your phone" (`remote.rs`).
    fn phone(&mut self, ui: &mut Ui, pal: &Palette, engine: &Engine) {
        ui.add_space(20.0);
        toggle_row(ui, pal, tr("set.phone"), tr("set.phone_sub"), &mut self.s.phone);
        if !self.s.phone {
            return;
        }
        ui.add_space(8.0);
        let state = engine.phone_state();
        let listening = matches!(state, IntegrationState::Listening(_));
        ui.horizontal(|ui| {
            let l = ui.label(RichText::new(tr("set.phone_port")).color(pal.text_dim));
            settings_find::mark(ui, tr("set.phone_port"), l.rect);
            widgets::number_field(ui, pal, &mut self.s.phone_port, 1024..=65535, 1.0, 60.0, tr("set.phone_port"), |d| d);
        });
        let (col, txt) = match state {
            IntegrationState::Listening(p) => (pal.success, trf("set.phone_listening", &[("port", &p)])),
            IntegrationState::Starting => (pal.warning, tr("set.starting").to_string()),
            IntegrationState::Disabled => (pal.text_faint, tr("set.off").to_string()),
            IntegrationState::Failed(e) => (pal.danger, e),
        };
        ui.horizontal_wrapped(|ui| {
            let (dot_rect, _) = ui.allocate_exact_size(vec2(10.0, 10.0), Sense::hover());
            widgets::dot(ui.painter(), dot_rect.center(), 3.5, col);
            ui.label(RichText::new(txt).size(12.0).color(pal.text_dim));
        });
        if listening && engine.phone_blocked() {
            ui.label(RichText::new(tr("set.phone_blocked")).size(12.0).color(pal.warning));
        } else {
            help(ui, pal, tr("set.phone_firewall"));
        }
        if listening && widgets::small_button(ui, pal, None, tr("set.phone_allow"), Kind::Secondary, true).on_hover_text(tr("set.phone_allow_tip")).clicked() {
            engine.allow_through_firewall();
        }
        // What went wrong with the last change to the paired phones.
        let failed = egui::Id::new("phone_failed");
        let change = |ui: &mut Ui, result: Result<(), String>| {
            let error = result.err();
            ui.data_mut(|d| match error {
                Some(e) => d.insert_temp(failed, e),
                None => d.remove::<String>(failed),
            });
        };
        if let Some(e) = ui.data(|d| d.get_temp::<String>(failed)) {
            ui.label(RichText::new(trf("set.phone_save_failed", &[("error", &e)])).size(12.0).color(pal.danger));
        }
        if engine.phone_file_damaged() {
            help(ui, pal, tr("set.phone_reset_sub"));
            if widgets::small_button(ui, pal, None, tr("set.phone_reset"), Kind::Secondary, true).clicked() {
                change(ui, engine.reset_phones());
            }
            return;
        }
        ui.add_space(8.0);
        match engine.pairing() {
            Some(pairing) => {
                if pairing.link.contains("&h=") {
                    qr_code(ui, &pairing.link);
                    ui.add_space(4.0);
                    ui.label(RichText::new(tr("set.phone_scan")).color(pal.text));
                    let left = format!("{}:{:02}", pairing.seconds_left / 60, pairing.seconds_left % 60);
                    help(ui, pal, &trf("set.phone_left", &[("time", &left)]));
                } else {
                    ui.label(RichText::new(tr("set.phone_no_network")).color(pal.warning));
                }
                ui.add_space(4.0);
                let cancel = widgets::small_button(ui, pal, None, tr("add.cancel"), Kind::Secondary, true);
                if cancel.clicked() {
                    engine.cancel_pairing();
                }
                // A new code opens below the edge: bring it into view, once.
                if ui.data_mut(|d| d.remove_temp::<bool>(egui::Id::new("show_pairing"))).is_some() {
                    // With the rows under it, clear of the fade at the edge.
                    ui.scroll_to_rect(cancel.rect.expand2(vec2(0.0, 48.0)), None);
                }
                // The countdown, and the code going once a phone has used it.
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(250));
            }
            None => {
                let pair = widgets::small_button(ui, pal, None, tr("set.phone_pair"), Kind::Secondary, listening);
                settings_find::mark(ui, tr("set.phone_pair"), pair.rect);
                if pair.clicked() {
                    engine.start_pairing();
                    ui.data_mut(|d| d.insert_temp(egui::Id::new("show_pairing"), true));
                }
            }
        }
        ui.add_space(8.0);
        let phones = engine.phones();
        if phones.is_empty() {
            help(ui, pal, tr("set.phone_none"));
        }
        for phone in &phones {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                // The name is typed over in place, and kept when the field is left.
                let id = egui::Id::new(("phone_name", &phone.id));
                let mut name = ui.data(|d| d.get_temp::<String>(id)).unwrap_or_else(|| phone.name.clone());
                let field = ui.add(TextEdit::singleline(&mut name).id_salt(id).char_limit(40).desired_width(260.0));
                field.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::TextEdit, true, tr("set.phone_name")));
                if field.has_focus() {
                    ui.data_mut(|d| d.insert_temp(id, name));
                } else {
                    if field.lost_focus() && name != phone.name {
                        change(ui, engine.rename_phone(&phone.id, &name));
                    }
                    ui.data_mut(|d| d.remove::<String>(id));
                }
                ui.add_space(8.0);
                if widgets::small_button(ui, pal, None, tr("set.phone_remove"), Kind::Ghost, true).clicked() {
                    change(ui, engine.remove_phone(&phone.id));
                }
            });
            let ago = super::topbar::relative_time(phone.paired);
            let mut line = trf("set.phone_line", &[("ago", &ago)]);
            if engine.phone_watching(&phone.id) {
                line = format!("{line} · {}", tr("set.phone_here"));
            } else if phone.seen > 0 {
                line = format!("{line} · {}", trf("set.phone_seen", &[("ago", &super::topbar::relative_time(phone.seen))]));
            }
            ui.label(RichText::new(line).size(12.0).color(pal.text_dim));
            let mut watch = phone.watch_only;
            let label = tr("set.phone_watch");
            if widgets::checkbox(ui, pal, &mut watch, false, label, label).on_hover_text(tr("set.phone_watch_tip")).changed() {
                change(ui, engine.set_watch_only(&phone.id, watch));
            }
        }
        if phones.len() > 1 && widgets::small_button(ui, pal, None, tr("set.phone_unpair_all"), Kind::Secondary, true).clicked() {
            change(ui, engine.remove_all_phones());
        }
    }

    /// Settings → Video: the switch for video-site downloads and the programs it needs.
    fn video(&mut self, ui: &mut Ui, pal: &Palette, engine: &Engine) {
        use crate::tools;
        if !self.video_loaded {
            self.video_loaded = true;
            engine.refresh_tool_versions();
        }
        let st = engine.tools_state();
        let busy = st.fetching.is_some();
        let total_mb: u32 = tools::ALL.iter().map(|t| t.approx_mb()).sum();
        let mut on = self.s.video_pack || self.video_confirm;
        if toggle_row(ui, pal, tr("vid.toggle"), &trf("vid.toggle_sub", &[("mb", &total_mb)]), &mut on) {
            if on && tools::ALL.iter().all(|t| tools::locate(*t, self.tool_path(*t)).is_some()) {
                // Everything is on this PC already (kept from before, or your own copies): nothing to fetch.
                self.s.video_pack = true;
                engine.update_settings(self.s.clone());
            } else if on {
                self.video_confirm = true;
            } else {
                self.video_confirm = false;
                self.s.video_pack = false;
                engine.cancel_tools();
            }
        }
        // Nothing is fetched until the person has seen what, how big and from whom.
        if self.video_confirm && !self.s.video_pack {
            ui.add_space(8.0);
            Frame::default().fill(pal.input).corner_radius(widgets::RADIUS).inner_margin(Margin::same(12)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(tr("vid.confirm_title")).color(pal.text));
                ui.add_space(2.0);
                ui.label(RichText::new(tr("vid.confirm_text")).size(12.0).color(pal.text_dim));
                for tool in tools::ALL {
                    ui.add_space(8.0);
                    ui.label(RichText::new(tool.name()).color(pal.text));
                    ui.label(RichText::new(tr(tool.purpose_key())).size(12.0).color(pal.text_dim));
                    ui.horizontal_wrapped(|ui| {
                        let have = tools::locate(tool, self.tool_path(tool)).is_some();
                        let size = if have { tr("vid.have").to_string() } else { trf("vid.size", &[("mb", &tool.approx_mb())]) };
                        ui.label(RichText::new(format!("{size}  ·  {}", trf("vid.licence", &[("licence", &tool.licence())]))).size(12.0).color(pal.text_dim));
                        if link(ui, pal, tr("vid.source")).clicked() {
                            let _ = open::that(tool.source());
                        }
                    });
                }
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if widgets::button(ui, pal, tr("vid.confirm_go"), Kind::Primary, true).clicked() {
                        self.s.video_pack = true;
                        self.video_confirm = false;
                        engine.update_settings(self.s.clone());
                        engine.install_pack();
                    }
                    if widgets::button(ui, pal, tr("vid.confirm_cancel"), Kind::Secondary, true).clicked() {
                        self.video_confirm = false;
                    }
                });
            });
        }
        if let Some((tool, got, total)) = st.fetching {
            ui.add_space(10.0);
            let text = match total {
                Some(t) => trf("vid.fetching", &[("name", &tool.name()), ("got", &util::format_size(got)), ("total", &util::format_size(t))]),
                None => trf("vid.fetching_nosize", &[("name", &tool.name()), ("got", &util::format_size(got))]),
            };
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(text).size(12.0).color(pal.text_dim));
                if widgets::button(ui, pal, tr("vid.stop"), Kind::Secondary, true).clicked() {
                    engine.cancel_tools();
                }
            });
            let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 6.0), Sense::hover());
            ui.painter().rect_filled(rect, 3.0, pal.input);
            let frac = total.filter(|t| *t > 0).map(|t| (got as f32 / t as f32).clamp(0.0, 1.0)).unwrap_or(0.0);
            let mut done = rect;
            done.set_width((rect.width() * frac).max(if got > 0 { 6.0 } else { 0.0 }));
            ui.painter().rect_filled(done, 3.0, pal.accent);
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(200));
        }
        if let Some(err) = &st.error {
            ui.add_space(10.0);
            let shown = widgets::friendly_error(err);
            ui.label(RichText::new(trf("vid.failed", &[("error", &shown)])).size(12.0).color(pal.danger));
            ui.add_space(4.0);
            if !busy && self.s.video_pack && widgets::button(ui, pal, tr("vid.retry"), Kind::Secondary, true).clicked() {
                engine.update_settings(self.s.clone());
                engine.install_pack();
            }
        }

        if self.s.video_pack {
            group(ui, pal, tr("vid.programs"));
            ui.add_space(6.0);
            for tool in tools::ALL {
                let found = tools::locate(tool, self.tool_path(tool));
                let version = st.versions.iter().find(|(t, _)| *t == tool).map(|(_, v)| v.clone());
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(tool.name()).color(pal.text));
                    let (col, text) = match &found {
                        Some(f) => {
                            let how = match f.how {
                                tools::Source::Downloaded => tr("vid.from_dl"),
                                tools::Source::Chosen => tr("vid.from_own"),
                                tools::Source::OnPath => tr("vid.from_path"),
                            };
                            let v = version.map(|v| format!("  ·  {}", trf("vid.ver", &[("v", &v)]))).unwrap_or_default();
                            (pal.success, format!("{}  ·  {how}{v}", tr("vid.status_ready")))
                        }
                        None => (pal.warning, tr("vid.status_missing").to_string()),
                    };
                    let (dot_rect, _) = ui.allocate_exact_size(vec2(10.0, 10.0), Sense::hover());
                    widgets::dot(ui.painter(), dot_rect.center(), 3.5, col);
                    ui.label(RichText::new(text).size(12.0).color(pal.text_dim));
                });
                ui.label(RichText::new(tr(tool.purpose_key())).size(12.0).color(pal.text_faint));
                ui.add_space(6.0);
            }
            ui.add_space(6.0);
            toggle_row(ui, pal, tr("vid.prefer_mp4"), tr("vid.prefer_mp4_sub"), &mut self.s.prefer_mp4);
            toggle_row(ui, pal, tr("vid.streams_mp4"), tr("vid.streams_mp4_sub"), &mut self.s.streams_mp4);
            toggle_row(ui, pal, tr("vid.thumbs"), tr("vid.thumbs_sub"), &mut self.s.video_thumbs);

            ui.add_space(12.0);
            field_label(ui, pal, tr("vid.own_title"));
            help(ui, pal, tr("vid.own_help"));
            ui.add_space(4.0);
            let mut changed = false;
            for tool in tools::ALL {
                ui.horizontal(|ui| {
                    // As tall as the buttons, so the name sits on their line; left-aligned
                    // with the text above.
                    ui.allocate_ui_with_layout(vec2(62.0, 34.0), Layout::left_to_right(Align::Center), |ui| {
                        ui.set_min_width(62.0);
                        ui.label(RichText::new(tool.name()).color(pal.text_dim));
                    });
                    let path = self.tool_path(tool).to_string();
                    let shown = if path.is_empty() { "-".to_string() } else { path.clone() };
                    // The buttons take their room first; the path is cut to what is left (in full
                    // on hover), so a long one can't run under them or widen the dialog.
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if !path.is_empty() && widgets::button(ui, pal, tr("vid.clear"), Kind::Secondary, true).clicked() {
                            self.tool_path_mut(tool).clear();
                            changed = true;
                        }
                        if widgets::button(ui, pal, tr("vid.choose"), Kind::Secondary, true).clicked() {
                            if let Some(p) = super::file_dialog().add_filter(tool.name(), &["exe"]).pick_file() {
                                *self.tool_path_mut(tool) = p.display().to_string();
                                changed = true;
                            }
                        }
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            ui.add(egui::Label::new(RichText::new(shown).size(12.0).color(pal.text_dim)).truncate());
                        });
                    });
                });
            }
            if changed {
                engine.update_settings(self.s.clone());
                engine.refresh_tool_versions();
            }

            ui.add_space(12.0);
            ui.horizontal_wrapped(|ui| {
                let outdated = st.newer.as_ref().is_some_and(|n| !n.is_empty());
                let note = st.newer.as_ref().map(|_| if outdated { (pal.warning, tr("vid.newer")) } else { (pal.text_dim, tr("vid.current")) });
                if let Some((col, text)) = note {
                    ui.label(RichText::new(text).size(12.0).color(col));
                }
                if outdated {
                    if widgets::button(ui, pal, tr("vid.update"), Kind::Primary, !busy).clicked() {
                        engine.update_tools();
                    }
                } else if widgets::button(ui, pal, tr("vid.check"), Kind::Secondary, !busy).clicked() {
                    engine.check_tool_updates();
                }
            });
        }

        // Kept after the switch goes off, so the choice to free the space is theirs.
        let downloaded_mb: u32 = tools::ALL.iter().filter(|t| tools::has_download(**t)).map(|t| t.approx_mb()).sum();
        if downloaded_mb > 0 {
            ui.add_space(12.0);
            if !self.s.video_pack {
                help(ui, pal, tr("vid.kept"));
                ui.add_space(4.0);
            }
            ui.horizontal_wrapped(|ui| {
                if widgets::button(ui, pal, tr("vid.remove"), Kind::Danger, !busy).clicked() {
                    engine.remove_pack();
                }
                ui.label(RichText::new(trf("vid.remove_sub", &[("mb", &downloaded_mb)])).size(12.0).color(pal.text_faint));
            });
        }
        ui.add_space(12.0);
        help(ui, pal, tr("vid.note"));
    }

    fn tool_path(&self, tool: crate::tools::Tool) -> &str {
        match tool {
            crate::tools::Tool::YtDlp => &self.s.ytdlp_path,
            crate::tools::Tool::Ffmpeg => &self.s.ffmpeg_path,
            crate::tools::Tool::Deno => &self.s.js_path,
        }
    }

    fn tool_path_mut(&mut self, tool: crate::tools::Tool) -> &mut String {
        match tool {
            crate::tools::Tool::YtDlp => &mut self.s.ytdlp_path,
            crate::tools::Tool::Ffmpeg => &mut self.s.ffmpeg_path,
            crate::tools::Tool::Deno => &mut self.s.js_path,
        }
    }
}

/// A clickable miniature of a theme: sidebar, list rows, an accent button and its name.
fn theme_card(ui: &mut Ui, pal: &Palette, id: ThemeId, selected: bool, accent: Color32, system_dark: bool, width: f32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(width, 104.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, selected, id.label()));
    let key = Id::new(("theme_card", format!("{id:?}")));
    let ctx = ui.ctx();
    let hover = anim::bool_anim(ctx, key.with("h"), resp.hovered(), 16.0);
    let sel = anim::bool_anim(ctx, key.with("s"), selected, 14.0);
    let card = rect.translate(vec2(0.0, -2.0 * hover));
    let preview = Rect::from_min_size(card.min, vec2(card.width(), 74.0));
    let painter = ui.painter();

    if hover > 0.01 {
        painter.rect_filled(preview.translate(vec2(0.0, 4.0)), widgets::RADIUS,fade(pal.shadow, 0.35 * hover));
    }
    let draw = |p: &egui::Painter, th: &Palette| {
        p.rect_filled(preview, widgets::RADIUS, th.bg);
        let side = Rect::from_min_max(preview.min, pos2(preview.left() + preview.width() * 0.28, preview.bottom()));
        p.rect_filled(side, egui::CornerRadius { nw: 4, sw: 4, ne: 0, se: 0 }, th.sidebar);
        for k in 0..3 {
            let y = side.top() + 14.0 + k as f32 * 12.0;
            let c = if k == 0 { th.accent } else { th.text_faint };
            p.rect_filled(Rect::from_min_size(pos2(side.left() + 8.0, y), vec2(side.width() - 16.0, 4.0)), 2.0, fade(c, 0.8));
        }
        let main_x = side.right() + 8.0;
        for k in 0..3 {
            let row = Rect::from_min_size(pos2(main_x, preview.top() + 10.0 + k as f32 * 17.0), vec2(preview.right() - main_x - 8.0, 13.0));
            p.rect_filled(row, 4.0, if k == 0 { th.row_sel } else { th.surface });
            p.rect_filled(Rect::from_min_size(row.min + vec2(5.0, 4.5), vec2(row.width() * 0.45, 4.0)), 2.0, fade(th.text, 0.75));
        }
        p.rect_filled(Rect::from_min_size(pos2(main_x, preview.bottom() - 13.0), vec2(28.0, 7.0)), 3.5, th.accent);
    };
    if id == ThemeId::System {
        // Half dark, half light.
        let dark = Palette::for_theme(ThemeId::Graphite, accent, true);
        let light = Palette::for_theme(ThemeId::Daylight, accent, false);
        let mid = preview.center().x;
        draw(&painter.with_clip_rect(Rect::from_min_max(preview.min, pos2(mid, preview.bottom()))), &dark);
        draw(&painter.with_clip_rect(Rect::from_min_max(pos2(mid, preview.top()), preview.max)), &light);
    } else {
        draw(painter, &Palette::for_theme(id, accent, system_dark));
    }
    // The same corner as the preview's fill: a rounder outline left slivers of it showing.
    painter.rect_stroke(
        preview,
        widgets::RADIUS,
        Stroke::new(1.0 + 1.5 * sel, lerp_color(lerp_color(pal.border, pal.text_faint, hover), pal.accent, sel)),
        StrokeKind::Outside,
    );
    if resp.has_focus() {
        widgets::focus_ring(painter, preview.expand(1.0), widgets::RADIUS, pal);
    }
    let label_col = lerp_color(pal.text_dim, pal.text, sel.max(hover));
    let lr =paint_text(painter, pos2(card.center().x, preview.bottom() + 15.0), Align2::CENTER_CENTER, id.label(), 12.0, label_col, card.width() - 24.0);
    if sel > 0.01 {
        let c = pos2(lr.left() - 10.0, lr.center().y);
        widgets::dot(painter, c, 6.0 * sel, pal.accent);
        widgets::paint_tick(painter, c, 8.0 * sel, Color32::WHITE);
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

// Queues & scheduler

/// A setting in the queue editor: its name in the label column, its controls beside it (wrapping
/// within their own column). Returns the whole row, for a hover text.
fn queue_row<R>(ui: &mut Ui, pal: &Palette, label_w: f32, label: &str, add: impl FnOnce(&mut Ui) -> R) -> Response {
    ui.horizontal_top(|ui| {
        let (rect, resp) = ui.allocate_exact_size(vec2(label_w, 29.0), Sense::hover());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, label));
        let font = egui::TextStyle::Body.resolve(ui.style());
        paint_text(ui.painter(), pos2(rect.left(), rect.center().y), Align2::LEFT_CENTER, label, font.size, pal.text_dim, label_w);
        ui.vertical(add);
    })
    .response
}

pub struct QueueDialog {
    pub open: bool,
    pub visible: bool,
    selected: u64,
    edit: Option<Queue>,
}

impl QueueDialog {
    pub fn new(selected: u64) -> Self {
        Self { open: true, visible: true, selected, edit: None }
    }

    pub fn show(
        &mut self,
        ctx: &Context,
        pal: &Palette,
        engine: &Engine,
        queues: &[Queue],
        counts: &std::collections::HashMap<u64, usize>,
    ) -> bool {
        if !queues.iter().any(|q| q.id == self.selected) {
            self.selected = MAIN_QUEUE;
        }
        if self.edit.as_ref().map(|e| e.id) != Some(self.selected) {
            self.edit = queues.iter().find(|q| q.id == self.selected).cloned();
        }
        let mut close = false;
        let open = self.open;
        let out = modal(ctx, pal, Id::new("queue_dialog"), open, 660.0, widgets::Icon::Calendar, tr("q.title"), |ui| {
            ui.horizontal_top(|ui| {
                // Queue list
                ui.vertical(|ui| {
                    // Wide enough for the built-in queue's name in the longest language.
                    ui.set_width(202.0);
                    for q in queues {
                        let (_, rect) = ui.allocate_space(vec2(202.0, 34.0));
                        let id = Id::new(("qd_item", q.id));
                        let resp = ui.interact(rect, id, Sense::click());
                        let count = counts.get(&q.id).copied().unwrap_or(0);
                        let spoken = format!("{}, {count}", q.display_name());
                        resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, self.selected == q.id, &spoken));
                        let sel = anim::bool_anim(ui.ctx(), id.with("s"), self.selected == q.id, 14.0);
                        let h = anim::bool_anim(ui.ctx(), id.with("h"), resp.hovered(), 16.0);
                        let painter = ui.painter();
                        painter.rect_filled(rect, widgets::RADIUS, lerp_color(fade(pal.row_hover, h * 1.6), pal.accent_soft, sel));
                        // Each queue is a stop on its own line.
                        let line = theme::queue_color(pal, q.id);
                        let at = pos2(rect.left() + 17.0, rect.center().y);
                        painter.vline(at.x, rect.y_range(), Stroke::new(3.0f32, line));
                        // A running queue's stop is solid, a stopped one hollow. The chosen
                        // one grows into a ring that says which with an icon.
                        let fill = if q.active { lerp_color(line, pal.surface, sel) } else { pal.surface };
                        painter.circle(at, 5.0 + 4.5 * sel, fill, Stroke::new(2.5 - 0.5 * sel, line));
                        if sel > 0.01 {
                            let icon = if q.active { widgets::Icon::Play } else { widgets::Icon::NavQueue };
                            widgets::paint_icon(painter, at, 10.0, icon, pal.text.gamma_multiply(sel));
                        }
                        paint_text(painter, pos2(rect.left() + 36.0, rect.center().y), Align2::LEFT_CENTER, q.display_name(), 14.0, lerp_color(pal.text_dim, pal.text, sel.max(h)), if !q.active && q.schedule.enabled { 122.0 } else { 142.0 });
                        paint_text(painter, pos2(rect.right() - 10.0, rect.center().y), Align2::RIGHT_CENTER, &count.to_string(), 12.0, pal.text_faint, 30.0);
                        if !q.active && q.schedule.enabled {
                            widgets::paint_icon(painter, pos2(rect.right() - 34.0, rect.center().y), 12.0, widgets::Icon::Calendar, pal.text_faint);
                        }
                        if resp.has_focus() {
                            widgets::focus_ring(painter, rect.shrink(2.0), widgets::RADIUS, pal);
                        }
                        if resp.clicked() {
                            self.selected = q.id;
                        }
                    }
                    ui.add_space(6.0);
                    if widgets::icon_text_button(ui, pal, widgets::Icon::Plus, tr("q.new"), Kind::Secondary, true).clicked() {
                        let n = queues.len() + 1;
                        self.selected = engine.add_queue(&trf("q.new_name", &[("n", &n)]));
                        self.edit = None;
                    }
                });
                ui.add_space(14.0);
                // Editor
                ui.vertical(|ui| {
                    // Another queue picked: its settings fade in rather than swap.
                    ui.multiply_opacity(widgets::switch_fade(ui.ctx(), Id::new("qd_edit_fade"), self.selected, 0.18));
                    let Some(edit) = self.edit.as_mut() else { return };
                    let live = queues.iter().find(|q| q.id == edit.id);
                    let active = live.is_some_and(|q| q.active);
                    // On a short window the settings scroll; the buttons under them stay put.
                    let most = (ui.ctx().screen_rect().height() - 210.0).max(160.0);
                    ScrollArea::vertical().id_salt("queue_body").max_height(most).min_scrolled_height(most).auto_shrink([false, true]).show(ui, |ui| {
                        let lbl_q_name = field_label(ui, pal, tr("q.name"));
                        // The built-in queue shows its translated name here too; what is stored
                        // changes only when you type.
                        let mut name = edit.display_name().to_string();
                        let r = ui.add(input(&mut name));
                        if r.changed() {
                            edit.name = name;
                        }
                        widgets::named(r, tr("q.name")).labelled_by(lbl_q_name.id);
                        ui.add_space(4.0);
                        // One label column for the three settings, so their controls start at one x.
                        let label_w = ["q.at_once", "q.limit", "q.when_done"]
                            .iter()
                            .map(|k| ui.painter().layout_no_wrap(tr(k).to_owned(), egui::TextStyle::Body.resolve(ui.style()), pal.text_dim).size().x)
                            .fold(0.0, f32::max)
                            + 14.0;
                        queue_row(ui, pal, label_w, tr("q.at_once"), |ui| {
                            ui.horizontal(|ui| widgets::named_slider(ui, pal, &mut edit.max_concurrent, 1..=10, tr("q.at_once"), |s| s, |d| d));
                        });
                        // One limit shared by the queue's running downloads.
                        ui.add_space(4.0);
                        queue_row(ui, pal, label_w, tr("q.limit"), |ui| ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            let id = edit.id;
                            for (label, v) in [(tr("menu.limit_none").to_string(), 0), ("512 KB/s".into(), 512), ("2 MB/s".into(), 2048), ("10 MB/s".into(), 10240)] {
                                if widgets::chip(ui, pal, Id::new(("q_limit", id, v)), &label, edit.speed_limit_kbps == v).clicked() {
                                    edit.speed_limit_kbps = v;
                                }
                            }
                            ui.add_space(4.0);
                            let mut kbps = edit.speed_limit_kbps;
                            // The "No limit" chip already says it; this is where to type another.
                            let r = widgets::number_field(ui, pal, &mut kbps, 0..=10_000_000, 512.0, 100.0, tr("q.limit"), |d| {
                                d.speed(16.0)
                                    .custom_formatter(|v, _| if v < 1.0 { tr("q.limit_custom").to_string() } else { kbps_text(v) })
                                    .custom_parser(|t| kbps_parse(t).or(Some(0.0)))
                            });
                            if r.changed() {
                                edit.speed_limit_kbps = kbps;
                            }
                            mb_hint(ui, pal, edit.speed_limit_kbps);
                        })
                        .response)
                        .on_hover_text(tr("q.limit_tip"));
                        // What the PC does once this queue has nothing left.
                        ui.add_space(4.0);
                        queue_row(ui, pal, label_w, tr("q.when_done"), |ui| ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            let id = edit.id;
                            for (v, key) in [(0u8, "tray.after_none"), (1, "tray.after_sleep"), (3, "tray.after_hibernate"), (2, "tray.after_shutdown")] {
                                if widgets::chip(ui, pal, Id::new(("q_when", id, v)), tr(key), edit.when_done == v).clicked() {
                                    edit.when_done = v;
                                }
                            }
                        })
                        .response)
                        .on_hover_text(tr("q.when_done_tip"));
                        ui.add_space(8.0);
                        let mut timed = edit.finish_at.is_some();
                        if toggle_row(ui, pal, tr("q.finish_by"), tr("q.finish_by_sub"), &mut timed) {
                            edit.finish_at = timed.then_some(8 * 60);
                        }
                        if let Some(at) = edit.finish_at.as_mut() {
                            ui.horizontal(|ui| {
                                let (mut h, mut m) = ((*at / 60) as u8, (*at % 60) as u8);
                                time_edit(ui, pal, &mut h, &mut m, tr("q.finish_by"));
                                *at = u16::from(h) * 60 + u16::from(m);
                                let warn = match engine.queue_pace(edit.id) {
                                    Some(PaceState::Late) => Some("pace.queue_late"),
                                    Some(PaceState::SizeUnknown) => Some("pace.queue_unknown"),
                                    _ => None,
                                };
                                if let Some(key) = warn {
                                    ui.label(RichText::new(tr(key)).size(12.0).color(pal.warning));
                                }
                            });
                        }
                        ui.add_space(8.0);
                        toggle_row(ui, pal, tr("q.scheduler"), tr("q.scheduler_sub"), &mut edit.schedule.enabled);
                        let reveal = anim::bool_anim(ui.ctx(), Id::new(("sched_reveal", edit.id)), edit.schedule.enabled, 12.0);
                        ui.scope(|ui| {
                            // Off, it is set back but still read, and can be filled in: the times
                            // and days are what you look at before turning it on.
                            ui.multiply_opacity(0.65 + 0.35 * reveal);
                            let id = edit.id;
                            let sch = &mut edit.schedule;
                            run_line(ui, pal, theme::queue_color(pal, id), sch);
                            // Longer languages get the stop time on a line of its own rather
                            // than pushing the dialog wider than its header. The two time boxes,
                            // the chip's padding and the gaps take about 352.
                            let text_w = |ui: &Ui, key: &str| {
                                let font = egui::TextStyle::Body.resolve(ui.style());
                                ui.fonts(|f| f.layout_no_wrap(tr(key).to_string(), font, pal.text).size().x)
                            };
                            let one_line = text_w(ui, "q.start_at") + text_w(ui, "q.stop_at") + 352.0 <= ui.available_width();
                            let start = |ui: &mut Ui, sch: &mut crate::model::Schedule| {
                                ui.label(RichText::new(tr("q.start_at")).color(pal.text_dim));
                                time_edit(ui, pal, &mut sch.start_h, &mut sch.start_m, tr("q.start_at"));
                            };
                            let stop = |ui: &mut Ui, sch: &mut crate::model::Schedule| {
                                if widgets::toggle_chip(ui, pal, Id::new(("stop_at", id)), tr("q.stop_at"), sch.stop_enabled).clicked() {
                                    sch.stop_enabled = !sch.stop_enabled;
                                }
                                ui.add_enabled_ui(sch.stop_enabled, |ui| time_edit(ui, pal, &mut sch.stop_h, &mut sch.stop_m, tr("q.stop_at")));
                            };
                            if one_line {
                                ui.horizontal(|ui| {
                                    start(ui, sch);
                                    ui.add_space(10.0);
                                    stop(ui, sch);
                                });
                            } else {
                                ui.horizontal(|ui| start(ui, sch));
                                ui.add_space(4.0);
                                ui.horizontal(|ui| stop(ui, sch));
                            }
                            ui.add_space(4.0);
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing.x = 4.0;
                                let days = ["day.mon", "day.tue", "day.wed", "day.thu", "day.fri", "day.sat", "day.sun"];
                                for (i, d) in days.iter().enumerate() {
                                    if widgets::toggle_chip(ui, pal, Id::new(("day", id, i)), tr(d), sch.days[i]).clicked() {
                                        sch.days[i] = !sch.days[i];
                                    }
                                }
                            });
                        });
                    });
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if active {
                            if widgets::icon_text_button(ui, pal, widgets::Icon::QueueStop, tr("q.stop"), Kind::Secondary, true).clicked() {
                                engine.stop_queue(edit.id);
                            }
                        } else if widgets::icon_text_button(ui, pal, widgets::Icon::QueuePlay, tr("q.start"), Kind::Primary, true).clicked() {
                            engine.start_queue(edit.id);
                        }
                        let deletable = edit.id != MAIN_QUEUE;
                        if widgets::button(ui, pal, tr("q.delete"), Kind::Ghost, deletable).clicked() {
                            engine.remove_queue(edit.id);
                            self.selected = MAIN_QUEUE;
                        }
                    });
                    if let Some(l) = live {
                        if l.name != edit.name
                            || l.max_concurrent != edit.max_concurrent
                            || l.schedule != edit.schedule
                            || l.speed_limit_kbps != edit.speed_limit_kbps
                            || l.when_done != edit.when_done
                            || l.finish_at != edit.finish_at
                        {
                            engine.update_queue(edit);
                        }
                    }
                    widgets::follow_focus(ui);
                });
            });
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if widgets::button(ui, pal, tr("q.done"), Kind::Primary, true).clicked() {
                        close = true;
                    }
                });
            });
        });
        self.visible = out.visible;
        close || close_requested(ctx, self.open, &out)
    }
}

pub(super) fn time_edit(ui: &mut Ui, pal: &Palette, h: &mut u8, m: &mut u8, what: &str) {
    fn two(d: egui::DragValue<'_>) -> egui::DragValue<'_> {
        d.custom_formatter(|n, _| format!("{:02}", n as u8))
    }
    // Hours, colon and minutes sit close; the rest of the row keeps its own spacing.
    let gap = std::mem::replace(&mut ui.spacing_mut().item_spacing.x, 2.0);
    let off = format!("{h:02}");
    widgets::number_field_as(ui, pal, h, 0..=23, 1.0, 28.0, &trf("a11y.hours", &[("what", &what)]), &off, two);
    ui.label(":");
    ui.spacing_mut().item_spacing.x = gap;
    let off = format!("{m:02}");
    widgets::number_field_as(ui, pal, m, 0..=59, 5.0, 28.0, &trf("a11y.minutes", &[("what", &what)]), &off, two);
}

// Delete confirmation

pub struct DeleteDialog {
    pub open: bool,
    pub visible: bool,
    pub ids: Vec<u64>,
    pub delete_files: bool,
    /// Files are deleted for good (Settings), not moved to the Recycle Bin.
    pub permanently: bool,
}

impl DeleteDialog {
    pub fn new(ids: Vec<u64>) -> Self {
        Self { open: true, visible: true, ids, delete_files: false, permanently: false }
    }

    /// Some(true) = confirmed, Some(false) = cancelled.
    pub fn show(&mut self, ctx: &Context, pal: &Palette) -> Option<bool> {
        let mut res = None;
        let n = self.ids.len();
        let title = if n == 1 { tr("del.title_one").to_string() } else { trf("del.title_n", &[("n", &n)]) };
        let open = self.open;
        let out = modal(ctx, pal, Id::new("delete_dialog"), open, 440.0, widgets::Icon::Trash, &title, |ui| {
            ui.label(RichText::new(tr("del.body")).color(pal.text_dim));
            ui.add_space(10.0);
            let sub = tr(if self.permanently { "del.files_sub" } else { "del.files_sub_bin" });
            toggle_row(ui, pal, tr("del.files"), sub, &mut self.delete_files);
            ui.add_space(14.0);
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let label = tr(if self.delete_files { "del.delete_files" } else { "del.remove" });
                    if widgets::button(ui, pal, label, Kind::Danger, true).clicked() || enter_for_default(ui) {
                        res = Some(true);
                    }
                    if widgets::button(ui, pal, tr("del.cancel"), Kind::Ghost, true).clicked() {
                        res = Some(false);
                    }
                });
            });
        });
        self.visible = out.visible;
        if close_requested(ctx, self.open, &out) {
            res = Some(false);
        }
        if !self.open {
            return None;
        }
        res
    }
}

// Refresh link

/// What the refresh dialog ended with.
pub enum RefreshOutcome {
    Cancelled,
    Resumed(String),
    Restarted(String),
}

/// Gives a stopped or failed download a new link (for links that expire) and continues it if
/// the new link is the same file.
pub struct RefreshDialog {
    pub open: bool,
    pub visible: bool,
    id: u64,
    name: String,
    url: String,
    check: Arc<Mutex<crate::engine::LinkCheck>>,
    focused: bool,
    /// The check result shown last frame (to notice a new one).
    last: crate::engine::LinkCheck,
    /// The page the link was on, to reopen it.
    page: String,
    /// The browser extension can reach the app, so it can bring the new link.
    can_browser: bool,
    /// Waiting for it to do so.
    waiting: bool,
}

impl RefreshDialog {
    /// The id of the download this gives a new link.
    pub fn id(&self) -> u64 {
        self.id
    }

    /// The new link arrived from the browser.
    pub fn captured(&mut self, engine: &Engine, url: String, headers: Headers) {
        self.url = url.clone();
        self.waiting = false;
        engine.refresh_link(self.id, url, Some(headers), self.check.clone());
    }

    pub fn new(id: u64, name: String, url: String, page: String, can_browser: bool) -> Self {
        Self {
            page,
            can_browser: can_browser && !crate::ftp::is_ftp(&url),
            waiting: false,
            open: true,
            visible: true,
            id,
            name,
            url,
            check: Arc::new(Mutex::new(crate::engine::LinkCheck::Idle)),
            focused: false,
            last: crate::engine::LinkCheck::Idle,
        }
    }

    pub fn show(&mut self, ctx: &Context, pal: &Palette, engine: &Engine) -> Option<RefreshOutcome> {
        use crate::engine::LinkCheck;
        let state = self.check.lock().clone();
        if state == LinkCheck::Resumed {
            // Reported once; the dialog then just animates closed.
            *self.check.lock() = LinkCheck::Idle;
            self.open = false;
            return Some(RefreshOutcome::Resumed(self.name.clone()));
        }
        // A failed check puts the cursor back in the link field (Enter took it away).
        let refocus = state != self.last && matches!(state, LinkCheck::Different { .. } | LinkCheck::NotResumable | LinkCheck::Failed(_));
        self.last = state.clone();
        let mut res = None;
        let open = self.open;
        let out = modal(ctx, pal, Id::new("refresh_dialog"), open, 500.0, widgets::Icon::Refresh, tr("ref.title"), |ui| {
            ui.label(RichText::new(trf("ref.body", &[("name", &self.name)])).color(pal.text_dim));
            ui.add_space(10.0);
            let lbl_ref_link = field_label(ui, pal, tr("ref.link"));
            let edit = widgets::named(ui.add(input(&mut self.url).desired_width(ui.available_width())), tr("ref.link")).labelled_by(lbl_ref_link.id);
            if !self.focused || refocus {
                edit.request_focus();
                self.focused = true;
            }
            ui.add_space(6.0);
            let (msg, col) = match &state {
                LinkCheck::Checking => (tr("ref.checking").to_string(), pal.text_dim),
                LinkCheck::Different { new_size, old_size } => {
                    let fmt = |s: &Option<u64>| s.map(crate::util::format_size).unwrap_or_else(|| tr("list.unknown").to_string());
                    (trf("ref.different", &[("new", &fmt(new_size)), ("old", &fmt(old_size))]), pal.danger)
                }
                LinkCheck::NotResumable => (tr("ref.no_resume").to_string(), pal.danger),
                LinkCheck::Failed(e) => (trf("ref.failed", &[("error", e)]), pal.danger),
                _ if self.waiting => (tr("ref.waiting").to_string(), pal.text_dim),
                _ => (String::new(), pal.text_dim),
            };
            if !msg.is_empty() {
                ui.label(RichText::new(msg).size(12.0).color(col));
            }
            if self.can_browser && !self.waiting && state != LinkCheck::Checking {
                ui.add_space(4.0);
                if widgets::button(ui, pal, tr("ref.from_browser"), Kind::Secondary, true).clicked() {
                    self.waiting = true;
                    engine.await_link(Some(self.id));
                    if !self.page.is_empty() {
                        let _ = open::that(&self.page);
                    }
                }
            }
            ui.add_space(12.0);
            let url = self.url.trim().to_string();
            let can = !url.is_empty() && state != LinkCheck::Checking;
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let enter = enter_for_default(ui);
                    if widgets::button(ui, pal, tr("ref.check"), Kind::Primary, can).clicked() || (enter && can) {
                        engine.refresh_link(self.id, url.clone(), None, self.check.clone());
                    }
                    if matches!(state, LinkCheck::Different { .. } | LinkCheck::NotResumable)
                        && widgets::button(ui, pal, tr("ref.restart"), Kind::Secondary, can).clicked()
                    {
                        engine.replace_link(self.id, url.clone());
                        res = Some(RefreshOutcome::Restarted(self.name.clone()));
                    }
                    if widgets::button(ui, pal, tr("del.cancel"), Kind::Ghost, true).clicked() {
                        res = Some(RefreshOutcome::Cancelled);
                    }
                });
            });
        });
        self.visible = out.visible;
        if close_requested(ctx, self.open, &out) && res.is_none() {
            res = Some(RefreshOutcome::Cancelled);
        }
        if res.is_some() {
            self.open = false;
            engine.await_link(None);
        }
        res
    }
}

// Mirrors

/// Other links that serve the same file, one per line.
pub struct MirrorsDialog {
    pub open: bool,
    pub visible: bool,
    id: u64,
    name: String,
    links: String,
    state: Arc<Mutex<crate::engine::MirrorState>>,
    focused: bool,
}

impl MirrorsDialog {
    pub fn new(id: u64, name: String, mirrors: Vec<String>) -> Self {
        Self { open: true, visible: true, id, name, links: mirrors.join("\n"), state: Arc::default(), focused: false }
    }

    pub fn show(&mut self, ctx: &Context, pal: &Palette, engine: &Engine) {
        use crate::engine::{MirrorFault, MirrorState};
        let state = self.state.lock().clone();
        let checking = state == MirrorState::Checking;
        let mut close = false;
        let open = self.open;
        let out = modal(ctx, pal, Id::new("mirrors_dialog"), open, 500.0, widgets::Icon::Link, tr("mir.title"), |ui| {
            ui.label(RichText::new(trf("mir.body", &[("name", &self.name)])).color(pal.text_dim));
            ui.add_space(10.0);
            let lbl = field_label(ui, pal, tr("mir.links"));
            let edit = TextEdit::multiline(&mut self.links).desired_width(ui.available_width()).desired_rows(4).margin(Margin::symmetric(10, 7)).interactive(!checking).show(ui);
            let resp = widgets::named(edit.response, tr("mir.links")).labelled_by(lbl.id);
            if !self.focused {
                resp.request_focus();
                self.focused = true;
            }
            ui.add_space(6.0);
            match &state {
                MirrorState::Checking => {
                    ui.label(RichText::new(tr("mir.checking")).size(12.0).color(pal.text_dim));
                }
                MirrorState::Done { kept, refused } => {
                    ui.label(RichText::new(trf("mir.kept", &[("n", &kept.len())])).size(12.0).color(if refused.is_empty() { pal.success } else { pal.text_dim }));
                    for (link, fault) in refused {
                        let why = match fault {
                            MirrorFault::NotWeb => tr("mir.not_web").to_string(),
                            MirrorFault::Size => tr("mir.size").to_string(),
                            MirrorFault::NoResume => tr("ref.no_resume").to_string(),
                            MirrorFault::Content => tr("mir.content").to_string(),
                            MirrorFault::NoOriginal => tr("mir.no_original").to_string(),
                            MirrorFault::Failed(e) => e.clone(),
                        };
                        let host = url::Url::parse(link).ok().and_then(|u| u.host_str().map(str::to_string)).unwrap_or_else(|| link.clone());
                        ui.label(RichText::new(format!("{host}: {why}")).size(12.0).color(pal.danger));
                    }
                }
                MirrorState::Idle => {}
            }
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if widgets::button(ui, pal, tr("mir.save"), Kind::Primary, !checking).clicked() {
                        let links = self.links.lines().map(str::to_string).collect();
                        engine.set_mirrors(self.id, links, self.state.clone());
                    }
                    if widgets::button(ui, pal, tr("del.cancel"), Kind::Ghost, true).clicked() {
                        close = true;
                    }
                });
            });
        });
        self.visible = out.visible;
        if close || close_requested(ctx, self.open, &out) {
            self.open = false;
        }
    }
}

// Rename or move a finished file

/// Gives a finished download's file another name or folder; the list entry follows it.
pub struct RenameDialog {
    pub open: bool,
    pub visible: bool,
    id: u64,
    name: String,
    dir: String,
    old: PathBuf,
    state: Arc<Mutex<MoveState>>,
    focused: bool,
    /// What was shown last frame (to notice a new failure).
    last: MoveState,
}

impl RenameDialog {
    pub fn new(id: u64, old: PathBuf) -> Self {
        Self {
            open: true,
            visible: true,
            id,
            name: old.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
            dir: old.parent().map(|d| d.display().to_string()).unwrap_or_default(),
            old,
            state: Arc::default(),
            focused: false,
            last: MoveState::Idle,
        }
    }

    /// Where the file is now, once it has moved (reported once).
    pub fn show(&mut self, ctx: &Context, pal: &Palette, engine: &Engine) -> Option<PathBuf> {
        let state = self.state.lock().clone();
        let mut moved = None;
        if state == MoveState::Done {
            *self.state.lock() = MoveState::Idle;
            self.open = false;
            let new = PathBuf::from(self.dir.trim()).join(self.name.trim());
            moved = (new != self.old).then_some(new);
        }
        let moving = state == MoveState::Moving;
        // A refusal puts the cursor back in the name (Enter took it away).
        if state != self.last && matches!(state, MoveState::Failed(_)) {
            self.focused = false;
        }
        self.last = state.clone();
        let mut cancel = false;
        let open = self.open;
        let out = modal(ctx, pal, Id::new("rename_dialog"), open, 500.0, widgets::Icon::Edit, tr("ren.title"), |ui| {
            let lbl = field_label(ui, pal, tr("ren.name"));
            let edit = TextEdit::singleline(&mut self.name).desired_width(ui.available_width()).margin(Margin::symmetric(10, 7)).interactive(!moving).show(ui);
            let resp = widgets::named(edit.response, tr("ren.name")).labelled_by(lbl.id);
            if !self.focused {
                // As in Explorer: the name is selected, the extension stays.
                resp.request_focus();
                let stem = self.name.rfind('.').filter(|i| *i > 0).map_or(self.name.chars().count(), |i| self.name[..i].chars().count());
                let mut st = edit.state;
                st.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(stem))));
                st.store(ui.ctx(), resp.id);
                self.focused = true;
            }
            ui.add_space(6.0);
            let lbl = field_label(ui, pal, tr("ren.folder"));
            ui.horizontal(|ui| {
                let w = (ui.available_width() - widgets::button_width(ui, None, tr("add.browse")) - ui.spacing().item_spacing.x).max(80.0);
                let edit = ui.add_enabled(!moving, input(&mut self.dir).desired_width(w - 20.0));
                widgets::named(edit, tr("ren.folder")).labelled_by(lbl.id);
                if widgets::button(ui, pal, tr("add.browse"), Kind::Secondary, !moving).clicked() {
                    if let Some(p) = super::file_dialog().set_directory(&self.dir).pick_folder() {
                        self.dir = p.display().to_string();
                    }
                }
            });
            ui.add_space(6.0);
            let (msg, col) = match &state {
                MoveState::Moving => (tr("ren.moving").to_string(), pal.text_dim),
                MoveState::Failed(e) => (file_error_text(e), pal.danger),
                _ => (String::new(), pal.text_dim),
            };
            if !msg.is_empty() {
                ui.label(RichText::new(msg).size(12.0).color(col));
            }
            ui.add_space(12.0);
            let (name, dir) = (self.name.trim().to_string(), self.dir.trim().to_string());
            let can = !moving && !name.is_empty() && !dir.is_empty();
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let enter = enter_for_default(ui);
                    if widgets::button(ui, pal, tr("ren.save"), Kind::Primary, can).clicked() || (enter && can && open) {
                        engine.move_file(self.id, name.clone(), PathBuf::from(&dir), self.state.clone());
                        // The answer can be in before the next frame: it still counts as new.
                        self.last = MoveState::Moving;
                    }
                    if widgets::button(ui, pal, tr("del.cancel"), Kind::Ghost, !moving).clicked() {
                        cancel = true;
                    }
                });
            });
        });
        self.visible = out.visible;
        // A move that has started is seen through.
        if !moving && (cancel || close_requested(ctx, self.open, &out)) {
            self.open = false;
        }
        moved
    }
}

/// "Verify checksum…": the checksum a finished file should have, typed or pasted.
pub struct ChecksumDialog {
    pub open: bool,
    pub visible: bool,
    id: u64,
    name: String,
    text: String,
    focused: bool,
}

impl ChecksumDialog {
    pub fn new(id: u64, name: String) -> Self {
        Self { open: true, visible: true, id, name, text: String::new(), focused: false }
    }

    /// True once the check has been started.
    pub fn show(&mut self, ctx: &Context, pal: &Palette, engine: &Engine) -> bool {
        let (mut started, mut cancel) = (false, false);
        let open = self.open;
        let out = modal(ctx, pal, Id::new("checksum_dialog"), open, 500.0, widgets::Icon::Hash, tr("ck.title"), |ui| {
            ui.add(egui::Label::new(RichText::new(&self.name).color(pal.text_dim)).truncate());
            ui.add_space(8.0);
            let lbl = field_label(ui, pal, tr("ck.field"));
            let edit = ui.add(input(&mut self.text).desired_width(f32::INFINITY));
            let edit = widgets::named(edit, tr("ck.field")).labelled_by(lbl.id);
            if !self.focused {
                edit.request_focus();
                self.focused = true;
            }
            let hash = util::parse_checksum(&self.text);
            ui.add_space(4.0);
            if hash.is_none() && !self.text.trim().is_empty() {
                ui.label(RichText::new(tr("ck.bad")).size(12.0).color(pal.danger));
            } else {
                help(ui, pal, tr("ck.sub"));
            }
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let enter = enter_for_default(ui);
                    let go = widgets::button(ui, pal, tr("ck.go"), Kind::Primary, hash.is_some()).clicked();
                    if let Some(hash) = hash.filter(|_| go || (enter && open)) {
                        started = engine.set_checksum(self.id, hash);
                        cancel = true;
                    }
                    if widgets::button(ui, pal, tr("del.cancel"), Kind::Ghost, true).clicked() {
                        cancel = true;
                    }
                });
            });
        });
        self.visible = out.visible;
        if cancel || close_requested(ctx, self.open, &out) {
            self.open = false;
        }
        started
    }
}

/// What went wrong with a file, in words.
pub fn file_error_text(e: &FileError) -> String {
    match e {
        FileError::BadName => tr("file.bad_name").to_string(),
        FileError::BadFolder => tr("file.bad_folder").to_string(),
        FileError::Exists => tr("file.exists").to_string(),
        FileError::InList => tr("file.in_list").to_string(),
        FileError::Missing => tr("toast.file_missing").to_string(),
        FileError::WrongSize => tr("file.wrong_size").to_string(),
        FileError::Busy => tr("file.busy").to_string(),
        FileError::Other(e) => trf("file.failed", &[("error", e)]),
    }
}

// Close: minimize to tray or quit

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CloseChoice {
    Tray,
    Quit,
    Cancel,
}

pub struct CloseDialog {
    pub open: bool,
    pub visible: bool,
    /// Save the choice so the dialog doesn't come back.
    pub remember: bool,
}

impl CloseDialog {
    pub fn new() -> Self {
        Self { open: true, visible: true, remember: true }
    }

    pub fn show(&mut self, ctx: &Context, pal: &Palette, active_downloads: usize) -> Option<CloseChoice> {
        let mut res = None;
        let open = self.open;
        let out = modal(ctx, pal, Id::new("close_dialog"), open, 460.0, widgets::Icon::Info, tr("close.title"), |ui| {
            ui.label(RichText::new(tr("close.body")).color(pal.text_dim));
            if active_downloads > 0 {
                ui.add_space(4.0);
                let text = if active_downloads == 1 { tr("close.active_one").to_string() } else { trf("close.active", &[("n", &active_downloads)]) };
                ui.label(RichText::new(text).size(12.0).color(pal.warning));
            }
            ui.add_space(10.0);
            toggle_row(ui, pal, tr("close.remember"), tr("close.remember_sub"), &mut self.remember);
            ui.add_space(14.0);
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if widgets::button(ui, pal, tr("close.tray"), Kind::Primary, true).clicked() || enter_for_default(ui) {
                        res = Some(CloseChoice::Tray);
                    }
                    if widgets::button(ui, pal, tr("close.quit"), Kind::Secondary, true).clicked() {
                        res = Some(CloseChoice::Quit);
                    }
                    if widgets::button(ui, pal, tr("close.cancel"), Kind::Ghost, true).clicked() {
                        res = Some(CloseChoice::Cancel);
                    }
                });
            });
        });
        self.visible = out.visible;
        if close_requested(ctx, self.open, &out) {
            res = Some(CloseChoice::Cancel);
        }
        if !self.open {
            return None;
        }
        res
    }
}

// Download usage (opened from the line under the logo)

/// Three columns under the usage chart: top sites, file types, busiest hours.
fn breakdown_section(ui: &mut Ui, pal: &Palette, b: &Breakdown) {
    let gap = 18.0;
    let w = (ui.available_width() - gap * 2.0) / 3.0;
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 128.0), Sense::hover());
    let p = ui.painter();
    let col = |i: usize| Rect::from_min_size(pos2(rect.left() + i as f32 * (w + gap), rect.top()), vec2(w, rect.height()));
    // Each heading's line runs on to the end of its column, as in the sidebar.
    let heading = |r: Rect, text: &str| {
        let t = paint_text(p, pos2(r.left(), r.top()), Align2::LEFT_TOP, text, 12.0, pal.text_dim, r.width());
        if r.right() > t.right() + 14.0 {
            let y = t.center().y;
            p.rect_filled(Rect::from_min_max(pos2(t.right() + 10.0, y - 1.0), pos2(r.right(), y + 1.0)), 0.0, pal.rail());
        }
    };
    // A row: name, amount, and a thin bar for its share.
    let row = |r: Rect, k: usize, name: &str, right: &str, share: f32| {
        let y = r.top() + 22.0 + k as f32 * 24.0;
        let rw = p.layout_no_wrap(right.to_string(), FontId::proportional(12.0), pal.text_dim).size().x;
        let shown = widgets::elide_middle(p, name, 12.5, r.width() - rw - 10.0);
        paint_text(p, pos2(r.left(), y), Align2::LEFT_TOP, &shown, 12.5, pal.text, r.width() - rw - 10.0);
        paint_text(p, pos2(r.right(), y + 1.0), Align2::RIGHT_TOP, right, 12.0, pal.text_dim, rw + 4.0);
        let track = Rect::from_min_size(pos2(r.left(), y + 17.0), vec2(r.width(), 2.0));
        p.rect_filled(track, 1.0, pal.track);
        p.rect_filled(Rect::from_min_size(track.min, vec2(track.width() * share.clamp(0.0, 1.0), 2.0)), 1.0, pal.accent);
    };
    let empty = |r: Rect| {
        paint_text(p, pos2(r.left(), r.top() + 24.0), Align2::LEFT_TOP, tr("usage.none"), 12.0, pal.text_faint, r.width());
    };

    let r = col(0);
    heading(r, tr("usage.sites"));
    let top = b.sites.first().map_or(1, |s| s.1.max(1)) as f32;
    for (k, (site, bytes, speed)) in b.sites.iter().take(4).enumerate() {
        let right = match speed {
            Some(s) => format!("{} · {}", util::format_size(*bytes), util::format_speed(*s)),
            None => util::format_size(*bytes),
        };
        row(r, k, site, &right, *bytes as f32 / top);
    }
    if b.sites.is_empty() {
        empty(r);
    }

    let r = col(1);
    heading(r, tr("usage.types"));
    let top = b.types.first().map_or(1, |t| t.1.max(1)) as f32;
    for (k, (cat, bytes)) in b.types.iter().take(4).enumerate() {
        row(r, k, &cat.label(), &util::format_size(*bytes), *bytes as f32 / top);
    }
    if b.types.is_empty() {
        empty(r);
    }

    // 24 small bars, one per hour, the busiest in the accent.
    let r = col(2);
    heading(r, tr("usage.hours"));
    let max = b.hours.iter().copied().max().unwrap_or(0);
    if max == 0 {
        empty(r);
        return;
    }
    let peak = b.hours.iter().position(|v| *v == max).unwrap_or(0);
    let chart = Rect::from_min_max(pos2(r.left(), r.top() + 26.0), pos2(r.right(), r.bottom() - 38.0));
    let slot = chart.width() / 24.0;
    for (h, v) in b.hours.iter().enumerate() {
        let x = chart.left() + h as f32 * slot;
        if *v == 0 {
            p.circle_filled(pos2(x + slot / 2.0, chart.bottom() - 1.0), 1.0, fade(pal.text_faint, 0.6));
            continue;
        }
        let hgt = (*v as f32 / max as f32 * chart.height()).max(2.0);
        let bar = Rect::from_min_max(pos2(x + slot * 0.2, chart.bottom() - hgt), pos2(x + slot * 0.8, chart.bottom()));
        p.rect_filled(bar, 1.5, if h == peak { pal.accent } else { lerp_color(pal.accent, pal.surface, 0.55) });
    }
    for (h, a) in [(0usize, Align2::LEFT_TOP), (12, Align2::CENTER_TOP), (23, Align2::RIGHT_TOP)] {
        let x = match a {
            Align2::LEFT_TOP => chart.left(),
            Align2::RIGHT_TOP => chart.right(),
            _ => chart.left() + (h as f32 + 0.5) * slot,
        };
        paint_text(p, pos2(x, chart.bottom() + 4.0), a, &format!("{h:02}"), 10.5, pal.text_faint, 30.0);
    }
    let text = trf("usage.peak_hours", &[("from", &format!("{peak:02}:00")), ("to", &format!("{:02}:00", (peak + 1) % 24))]);
    paint_text(p, pos2(r.left(), r.bottom() - 7.0), Align2::LEFT_CENTER, &text, 12.0, pal.text_dim, r.width());
}

pub struct UsageDialog {
    pub open: bool,
    pub visible: bool,
    /// 0: last 7 days, 1: last 30 days, 2: last 12 months.
    range: usize,
    /// When the chart last (re)started its grow-in.
    grown_at: Option<f64>,
    /// Sites, file types and hours for the range shown (worked out when the range changes).
    breakdown: Option<(usize, Breakdown)>,
}

/// What was downloaded in a period, by site, by file type and by hour of the day.
#[derive(Default)]
struct Breakdown {
    /// Site, bytes, average speed (bytes/s) where the time spent is known; biggest first.
    sites: Vec<(String, u64, Option<f64>)>,
    types: Vec<(crate::model::Category, u64)>,
    hours: [u64; 24],
}

impl Breakdown {
    /// Finished downloads that completed in the last `days` days.
    fn of(engine: &Engine, days: i64) -> Self {
        use chrono::Timelike;
        let since = util::now_unix() - days * 86_400;
        let mut sites: std::collections::HashMap<String, (u64, u64, u64)> = std::collections::HashMap::new();
        let mut types: std::collections::HashMap<crate::model::Category, u64> = std::collections::HashMap::new();
        let mut hours = [0u64; 24];
        for item in engine.items() {
            let r = item.rec.lock();
            let (Status::Completed, Some(done)) = (&r.status, r.completed_at) else { continue };
            if done < since {
                continue;
            }
            let size = r.total_size.unwrap_or(0);
            let host = url::Url::parse(&r.url)
                .ok()
                .and_then(|u| u.host_str().map(|h| h.trim_start_matches("www.").to_string()))
                .unwrap_or_default();
            let e = sites.entry(host).or_default();
            e.0 += size;
            if r.active_time() > 0.0 {
                e.1 += size;
                e.2 += r.active_secs * 1000 + r.active_ms as u64;
            }
            *types.entry(r.category()).or_default() += size;
            if let Some(t) = chrono::DateTime::from_timestamp(done, 0) {
                hours[t.with_timezone(&chrono::Local).hour() as usize] += size;
            }
        }
        let mut sites: Vec<_> = sites
            .into_iter()
            .filter(|(h, _)| !h.is_empty())
            .map(|(h, (b, timed, ms))| (h, b, (ms > 0).then(|| timed as f64 * 1000.0 / ms as f64)))
            .collect();
        sites.sort_by(|a, b| b.1.cmp(&a.1));
        let mut types: Vec<_> = types.into_iter().collect();
        types.sort_by(|a, b| b.1.cmp(&a.1));
        Self { sites, types, hours }
    }
}

impl UsageDialog {
    pub fn new() -> Self {
        Self { open: true, visible: true, range: 1, grown_at: None, breakdown: None }
    }

    pub fn show(&mut self, ctx: &Context, pal: &Palette, engine: &Engine) {
        let now = ctx.input(|i| i.time);
        let (today, month) = engine.usage();
        // One bar per day, or per month for the year view: (label for the hover card, short
        // axis label, bytes).
        let bars: Vec<(String, String, u64)> = if self.range == 2 {
            engine
                .usage_months(12)
                .into_iter()
                .map(|((y, m), v)| {
                    let d = chrono::NaiveDate::from_ymd_opt(y, m, 1).unwrap_or_default();
                    // Month names are English only; other languages get numbers.
                    let (long, short) = if crate::i18n::current() == Language::En { ("%B %Y", "%b") } else { ("%Y-%m", "%m") };
                    (d.format(long).to_string(), d.format(short).to_string(), v)
                })
                .collect()
        } else {
            let n = if self.range == 0 { 7 } else { 30 };
            let english = crate::i18n::current() == Language::En;
            engine
                .usage_days(n)
                .into_iter()
                .map(|(d, v)| {
                    let weekday = tr(["day.mon", "day.tue", "day.wed", "day.thu", "day.fri", "day.sat", "day.sun"][chrono::Datelike::weekday(&d).num_days_from_monday() as usize]);
                    let date = d.format(if english { "%b %-d" } else { "%m-%d" }).to_string();
                    let axis = if n == 7 { weekday.to_string() } else { date.clone() };
                    (format!("{weekday}, {date}"), axis, v)
                })
                .collect()
        };
        let total: u64 = bars.iter().map(|b| b.2).sum();
        let avg = total / bars.len().max(1) as u64;
        let grown_at = *self.grown_at.get_or_insert(now);
        if self.breakdown.as_ref().is_none_or(|(r, _)| *r != self.range) {
            let days = [7, 30, 365][self.range];
            self.breakdown = Some((self.range, Breakdown::of(engine, days)));
        }
        let mut close = false;
        let mut range = self.range;
        let out = modal(ctx, pal, Id::new("usage_dialog"), self.open, 620.0, widgets::Icon::Gauge, tr("usage.title"), |ui| {
            // Range switch.
            ui.horizontal(|ui| {
                for (i, key) in ["usage.r7", "usage.r30", "usage.r12"].into_iter().enumerate() {
                    if widgets::chip(ui, pal, Id::new(("usage_range", i)), tr(key), range == i).clicked() {
                        range = i;
                    }
                }
            });
            ui.add_space(12.0);

            // In a short window or at a large interface size the page scrolls; the range
            // switch and Done stay in view.
            let body_max = (ui.ctx().screen_rect().height() - 240.0).max(160.0);
            let cue_id = Id::new("usage_cue");
            let mut area = ScrollArea::vertical().id_salt("usage_body").max_height(body_max).min_scrolled_height(body_max).auto_shrink([false, true]);
            if let Some(y) = widgets::take_scroll_jump(ui.ctx(), cue_id) {
                area = area.vertical_scroll_offset(y);
            }
            let body = area.show(ui, |ui| {
            // Totals: today, this month, the average and the total of the range shown.
            let gap = 10.0;
            let w = (ui.available_width() - gap * 3.0) / 4.0;
            let avg_label = if range == 2 { tr("usage.avg_month") } else { tr("usage.avg_day") };
            let total_label = [tr("usage.r7"), tr("usage.r30"), tr("usage.r12")][range];
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for (i, (label, v)) in [(tr("usage.today"), today), (tr("usage.month"), month), (avg_label, avg), (total_label, total)].into_iter().enumerate() {
                    let (r, _) = ui.allocate_exact_size(vec2(w, 66.0), Sense::hover());
                    let p = ui.painter();
                    p.rect_filled(r, widgets::RADIUS, pal.surface2);
                    p.rect_stroke(r, widgets::RADIUS,Stroke::new(2.0f32, pal.border), StrokeKind::Inside);
                    // The route stripe marks the range total.
                    if i == 3 {
                        p.rect_filled(Rect::from_min_max(pos2(r.left(), r.bottom() - 3.0), r.max), egui::CornerRadius { nw: 0, ne: 0, sw: 4, se: 4 }, pal.accent);
                    }
                    paint_text(p, pos2(r.left() + 14.0, r.top() + 20.0), Align2::LEFT_CENTER, label, 12.0, pal.text_dim, w - 24.0);
                    widgets::rolling_text(p, ui.ctx(), Id::new(("usage_tile", i)), pos2(r.left() + 14.0, r.top() + 32.0), &util::format_size(v), egui::FontId::proportional(20.0), pal.text);
                }
            });
            ui.add_space(14.0);

            // The chart: gridlines with sizes, the bars (they grow in when the page opens or the
            // range changes), a dashed average line, and a card for the bar under the pointer.
            let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 200.0), Sense::hover());
            let p = ui.painter().with_clip_rect(rect.expand(4.0));
            let axis_w = 58.0;
            let chart = Rect::from_min_max(pos2(rect.left() + axis_w, rect.top() + 8.0), pos2(rect.right(), rect.bottom() - 22.0));
            let max = bars.iter().map(|b| b.2).max().unwrap_or(0).max(1) as f32;
            for k in 0..=2 {
                let f = k as f32 / 2.0;
                let y = chart.bottom() - f * chart.height();
                let col = if k == 0 { pal.border } else { fade(pal.border, 0.6) };
                p.hline(chart.x_range(), y.round() + 0.5, Stroke::new(1.0f32, col));
                if k > 0 && total > 0 {
                    paint_text(&p, pos2(rect.left(), y), Align2::LEFT_CENTER, &util::format_size((max * f) as u64), 11.0, pal.text_faint, axis_w - 6.0);
                }
            }
            let n = bars.len().max(1);
            let slot = chart.width() / n as f32;
            let hover_x = resp.hover_pos().filter(|h| chart.expand2(vec2(0.0, 20.0)).contains(*h)).map(|h| h.x);
            let mut hovered = None;
            let anim_on = anim::enabled();
            for (i, (_, _, v)) in bars.iter().enumerate() {
                let x = chart.left() + i as f32 * slot;
                let on = hover_x.is_some_and(|hx| hx >= x && hx < x + slot);
                if on {
                    hovered = Some(i);
                }
                let hv = anim::bool_anim(ui.ctx(), Id::new(("usage_bar_h", i)), on, 20.0);
                if hv > 0.01 {
                    p.rect_filled(Rect::from_min_max(pos2(x + 1.0, chart.top()), pos2(x + slot - 1.0, chart.bottom())), 4.0, fade(pal.row_hover, 1.6 * hv));
                }
                if *v == 0 {
                    // An empty day is a small dot on the baseline, so gaps read as "nothing".
                    p.circle_filled(pos2(x + slot / 2.0, chart.bottom() - 2.0), 1.5, fade(pal.text_faint, 0.6));
                    continue;
                }
                // Grow in, left to right, over about half a second.
                let delay = i as f64 * 0.012;
                let g = if anim_on { anim::ease_out_cubic(((now - grown_at - delay) / 0.45).clamp(0.0, 1.0) as f32) } else { 1.0 };
                let h = (*v as f32 / max * chart.height()).max(3.0) * g;
                let bw = (slot * 0.62).clamp(3.0, 28.0);
                let cx = x + slot / 2.0;
                let bar = Rect::from_min_max(pos2(cx - bw / 2.0, chart.bottom() - h), pos2(cx + bw / 2.0, chart.bottom()));
                let last = i + 1 == bars.len();
                let col = if last { pal.accent } else { lerp_color(lerp_color(pal.accent, pal.surface, 0.35), pal.accent, hv) };
                let r = (bw / 2.0).min(2.0) as u8;
                p.rect_filled(bar, egui::CornerRadius { nw: r, ne: r, sw: 0, se: 0 }, col);
            }
            if anim_on && now - grown_at < 0.45 + n as f64 * 0.012 {
                ctx.request_repaint();
            }
            // Average: dashed line across the chart.
            if total > 0 {
                // Glides to its new height when the range changes, as the bars regrow.
                let y = chart.bottom() - anim::smooth(ui.ctx(), Id::new("usage_avg_f"), avg as f32 / max, 10.0) * chart.height();
                let dash = 6.0;
                let mut x = chart.left();
                while x < chart.right() {
                    p.line_segment([pos2(x, y), pos2((x + dash).min(chart.right()), y)], Stroke::new(1.0f32, fade(pal.text_dim, 0.7)));
                    x += dash * 2.0;
                }
            } else {
                paint_text(&p, chart.center(), Align2::CENTER_CENTER, tr("usage.empty_range"), 14.0, pal.text_faint, chart.width());
            }
            // Axis labels: first, middle and last bar (every bar in the 7-day view).
            let label_at = |i: usize| bars.len() <= 7 || i == 0 || i + 1 == bars.len() || i == bars.len() / 2;
            for (i, (_, short, _)) in bars.iter().enumerate() {
                if label_at(i) {
                    let x = chart.left() + (i as f32 + 0.5) * slot;
                    let text = if i + 1 == bars.len() && range != 2 { tr("usage.today") } else { short.as_str() };
                    // Kept inside the chart: centred under an end bar, a word can be cut off.
                    let half = p.layout_no_wrap(text.to_owned(), egui::FontId::proportional(11.0), pal.text_faint).size().x / 2.0;
                    let x = x.min(rect.right() - half).max(rect.left() + half);
                    paint_text(&p, pos2(x, rect.bottom() - 8.0), Align2::CENTER_CENTER, text, 11.0, pal.text_faint, slot.max(60.0));
                }
            }
            // Hover card: fades in, glides from bar to bar, and fades out where it was.
            let card_a = anim::bool_anim(ui.ctx(), Id::new("usage_card_a"), hovered.is_some(), 18.0);
            let shown = widgets::last_some(ui.ctx(), Id::new("usage_card_i"), hovered).filter(|i| *i < bars.len());
            if let Some(i) = shown.filter(|_| card_a > 0.01) {
                let (long, _, v) = &bars[i];
                let x = chart.left() + (i as f32 + 0.5) * slot;
                let title = p.layout_no_wrap(long.clone(), egui::FontId::proportional(12.0), pal.text_dim);
                let value = p.layout_no_wrap(util::format_size(*v), egui::FontId::proportional(14.0), pal.text);
                let w = title.size().x.max(value.size().x) + 20.0;
                let target = (x - w / 2.0).clamp(chart.left(), chart.right() - w);
                let left = anim::glide(ui.ctx(), Id::new("usage_card_x"), target, anim::MOVE, if card_a < 0.05 { 0.0 } else { f32::INFINITY });
                let card = Rect::from_min_size(pos2(left, chart.top() + (1.0 - card_a) * 4.0), vec2(w, 44.0));
                let mut p = p.clone();
                p.multiply_opacity(card_a);
                p.rect_filled(card.translate(vec2(0.0, 2.0)), widgets::RADIUS,fade(pal.shadow, 0.5));
                p.rect_filled(card, widgets::RADIUS, pal.surface);
                p.rect_stroke(card, widgets::RADIUS,Stroke::new(1.0f32, pal.border), StrokeKind::Inside);
                p.galley(card.min + vec2(10.0, 6.0), title, pal.text_dim);
                p.galley(card.min + vec2(10.0, 22.0), value, pal.text);
            }

            // Where it came from, what it was, and when.
            if let Some((r, b)) = &self.breakdown {
                ui.add_space(14.0);
                // Another range: the lists fade in with the regrowing bars.
                ui.scope(|ui| {
                    ui.multiply_opacity(widgets::switch_fade(ui.ctx(), Id::new("usage_breakdown_fade"), *r as u64, 0.25));
                    breakdown_section(ui, pal, b);
                });
            }
            });

            ui.add_space(10.0);
            let footer = ui.horizontal(|ui| {
                ui.label(RichText::new(tr("usage.note")).size(12.0).color(pal.text_faint));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if widgets::button(ui, pal, tr("set.done"), Kind::Primary, true).clicked() {
                        close = true;
                    }
                    if widgets::button(ui, pal, tr("csv.export"), Kind::Secondary, true).clicked() {
                        // Every day counted, not only the ones in the chart.
                        let days = engine.usage_days(400).into_iter().filter(|(_, b)| *b > 0).map(|(d, b)| vec![d.format("%Y-%m-%d").to_string(), b.to_string()]);
                        save_csv(ui.ctx(), "Downtrail-usage.csv",&["date", "bytes"], days);
                    }
                });
            });
            // More below: the edge fades and the round arrow sits in the bottom row, as in Settings.
            widgets::scroll_cue(ui, pal, cue_id, body.inner_rect, body.state.offset.y, body.content_size.y, pal.surface, 14.0, 40.0, footer.response.rect.center().y);
        });
        if range != self.range {
            self.range = range;
            self.grown_at = Some(now);
        }
        self.visible = out.visible;
        if close || close_requested(ctx, self.open, &out) {
            self.open = false;
        }
    }
}

/// Downloads that were removed from the list, so they can be found and downloaded again.
pub struct HistoryDialog {
    pub open: bool,
    pub visible: bool,
    query: String,
    /// "Clear history" was pressed and waits for a second press.
    clearing: bool,
    /// Where an entry was just removed (its place in the list shown) and when: the rows below
    /// slide up into it.
    slid: Option<(usize, f64)>,
}

impl HistoryDialog {
    pub fn new() -> Self {
        Self { open: true, visible: true, query: String::new(), clearing: false, slid: None }
    }

    /// Returns the link to download again.
    pub fn show(&mut self, ctx: &Context, pal: &Palette, engine: &Engine) -> Option<String> {
        const ROW_H: f32 = 52.0;
        let entries = engine.history();
        let mut close = false;
        let mut again = None;
        let mut forget = None;
        let out = modal(ctx, pal, Id::new("history_dialog"), self.open, 620.0, widgets::Icon::Calendar, tr("hist.title"), |ui| {
            let id = Id::new("history_search");
            let field = TextEdit::singleline(&mut self.query)
                .id(id)
                .hint_text(widgets::hint(pal, tr("hist.search")))
                .desired_width(f32::INFINITY)
                .margin(Margin::symmetric(10, 5));
            widgets::named(ui.add(field), tr("hist.search"));
            ui.add_space(8.0);
            let query = self.query.trim().to_lowercase();
            let shown: Vec<&crate::model::HistoryEntry> = entries
                .iter()
                .filter(|e| query.is_empty() || e.file_name.to_lowercase().contains(&query) || e.url.to_lowercase().contains(&query))
                .collect();
            let body_h = (ui.ctx().screen_rect().height() - 260.0).clamp(ROW_H * 2.0, ROW_H * 7.0);
            // Cleared, the list gives way to the empty message with a fade.
            let fade_in = widgets::switch_fade(ui.ctx(), Id::new("history_empty_fade"), u64::from(entries.is_empty()), 0.25);
            if shown.is_empty() {
                let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), body_h), Sense::hover());
                let text = if entries.is_empty() { tr("hist.empty") } else { tr("hist.no_match") };
                paint_text(ui.painter(), r.center(), Align2::CENTER_CENTER, text, 14.0, fade(pal.text_dim, fade_in), r.width());
                widgets::a11y_label(ui, r, Id::new("history_empty"), text.to_string());
            } else {
                ui.scope(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ScrollArea::vertical().id_salt("history_body").max_height(body_h).min_scrolled_height(body_h).auto_shrink([false, false]).show_rows(ui, ROW_H, shown.len(), |ui, range| {
                        let now = ui.input(|i| i.time);
                        for (at, e) in range.clone().zip(&shown[range]) {
                            let (mut row, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::hover());
                            if let Some((from, since)) = self.slid.filter(|_| anim::enabled()) {
                                let t = anim::progress(now, since, 0.22);
                                if at >= from && t < 1.0 {
                                    row = row.translate(vec2(0.0, ROW_H * (1.0 - anim::ease_out_cubic(t))));
                                    anim::request_frame(ui.ctx());
                                }
                            }
                            let buttons = Rect::from_min_max(pos2(row.right() - 230.0, row.top()), pos2(row.right() - 10.0, row.bottom()));
                            ui.scope_builder(egui::UiBuilder::new().max_rect(buttons).id_salt(("history_row", e.id)).layout(Layout::right_to_left(Align::Center)), |ui| {
                                if widgets::icon_button(ui, pal, Id::new(("history_remove", e.id)), widgets::Icon::Remove, tr("hist.remove"), true, false).clicked() {
                                    forget = Some(e.id);
                                    self.slid = Some((at, now));
                                }
                                if widgets::button(ui, pal, tr("hist.again"), Kind::Secondary, true).clicked() {
                                    again = Some(e.url.clone());
                                }
                            });
                            let host = url::Url::parse(&e.url).ok().and_then(|u| u.host_str().map(|h| h.trim_start_matches("www.").to_string()));
                            let date = chrono::DateTime::from_timestamp(e.removed_at, 0).map(|t| t.with_timezone(&chrono::Local).format("%Y-%m-%d").to_string());
                            let mut facts: Vec<String> = host.into_iter().collect();
                            facts.extend(date.map(|d| trf("hist.removed_on", &[("date", &d)])));
                            facts.extend(e.size.map(util::format_size));
                            if e.completed_at.is_none() {
                                facts.push(tr("hist.unfinished").to_string());
                            }
                            let facts = facts.join(" · ");
                            let w = (buttons.left() - row.left() - 16.0).max(0.0);
                            let p = ui.painter();
                            paint_text(p, pos2(row.left() + 4.0, row.top() + 17.0), Align2::LEFT_CENTER, &e.file_name, 14.0, pal.text, w);
                            paint_text(p, pos2(row.left() + 4.0, row.top() + 36.0), Align2::LEFT_CENTER, &facts, 12.0, pal.text_dim, w);
                            p.hline(row.x_range(), row.bottom() - 0.5, Stroke::new(1.0f32, fade(pal.border, 0.6)));
                            let text_rect = Rect::from_min_max(row.min, pos2(buttons.left(), row.bottom()));
                            widgets::a11y_label(ui, text_rect, Id::new(("history_text", e.id)), format!("{}, {facts}", e.file_name));
                        }
                    });
                });
            }
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                // The buttons are laid out first and the note wraps in what they leave: in
                // some languages the three of them take most of the row.
                let note = if self.clearing {
                    RichText::new(trf("hist.clear_ask", &[("n", &entries.len())])).size(12.0).color(pal.warning)
                } else {
                    RichText::new(tr("hist.note")).size(12.0).color(pal.text_faint)
                };
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if self.clearing {
                        if widgets::button(ui, pal, tr("hist.clear"), Kind::Danger, true).clicked() {
                            engine.forget_history(None);
                            self.clearing = false;
                        }
                        if widgets::button(ui, pal, tr("hist.keep"), Kind::Secondary, true).clicked() {
                            self.clearing = false;
                        }
                    } else {
                        if widgets::button(ui, pal, tr("set.done"), Kind::Primary, true).clicked() {
                            close = true;
                        }
                        if widgets::button(ui, pal, tr("hist.clear"), Kind::Secondary, !entries.is_empty()).clicked() {
                            self.clearing = true;
                        }
                        if widgets::button(ui, pal, tr("csv.export"), Kind::Secondary, !entries.is_empty()).clicked() {
                            let day = |t: i64| chrono::DateTime::from_timestamp(t, 0).map(|t| t.with_timezone(&chrono::Local).format("%Y-%m-%d %H:%M").to_string()).unwrap_or_default();
                            let rows = engine.history().into_iter().map(|e| {
                                vec![e.file_name, e.url, e.save_dir.display().to_string(), e.size.map(|s| s.to_string()).unwrap_or_default(), e.completed_at.map(day).unwrap_or_default(), day(e.removed_at)]
                            });
                            save_csv(ui.ctx(), "Downtrail-history.csv",&["name", "link", "folder", "bytes", "finished", "removed"], rows);
                        }
                    }
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        ui.add(egui::Label::new(note).wrap());
                    });
                });
            });
        });
        if let Some(id) = forget {
            engine.forget_history(Some(id));
        }
        self.visible = out.visible;
        if close || again.is_some() || close_requested(ctx, self.open, &out) {
            self.open = false;
        }
        again
    }
}

/// Asks where, and writes a spreadsheet-readable file.
fn save_csv(ctx: &Context, name: &str, head: &[&str], rows: impl Iterator<Item = Vec<String>>) {
    let Some(path) = super::file_dialog().set_file_name(name).add_filter("CSV", &["csv"]).save_file() else { return };
    // Most often the file is open in a spreadsheet; the app says why nothing was written.
    if let Err(e) = std::fs::write(path, util::csv(head, rows)) {
        ctx.data_mut(|d| d.insert_temp(save_failed_id(), e.to_string()));
        ctx.request_repaint();
    }
}

/// Where a failed save is left for the app to show.
pub(super) fn save_failed_id() -> egui::Id {
    egui::Id::new("save-failed")
}

/// The changelog in Settings → About: each release's "What's new" part, as plain text.
fn release_notes(ui: &mut Ui, pal: &Palette, state: &ReleasesState) {
    let notes = match state {
        ReleasesState::Loading => {
            ui.label(RichText::new(tr("about.changelog_loading")).color(pal.text_dim));
            return;
        }
        ReleasesState::Failed => {
            ui.horizontal(|ui| {
                ui.label(RichText::new(tr("about.changelog_failed")).color(pal.text_dim));
                if link(ui, pal, tr("about.changelog_open")).clicked() {
                    let _ = open::that(format!("{REPO_URL}/releases"));
                }
            });
            return;
        }
        ReleasesState::Done(n) => n,
    };
    egui::Frame::new().fill(pal.surface2).stroke(Stroke::new(1.0f32, pal.border)).corner_radius(widgets::RADIUS).inner_margin(Margin::symmetric(14, 12)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        for (i, note) in notes.iter().enumerate() {
            if i > 0 {
                ui.add_space(12.0);
            }
            ui.horizontal(|ui| {
                let current = note.version == env!("CARGO_PKG_VERSION");
                ui.label(RichText::new(format!("Downtrail {}", note.version)).size(15.0).color(pal.text));
                ui.label(RichText::new(&note.date).size(12.0).color(pal.text_faint));
                if current {
                    ui.label(RichText::new(tr("about.changelog_current")).size(12.0).color(pal.accent_text));
                }
            });
            for (kind, text) in release_lines(&note.body) {
                match kind {
                    LineKind::Heading => {
                        ui.add_space(4.0);
                        ui.label(RichText::new(text).size(12.5).strong().color(pal.text));
                    }
                    LineKind::Bullet => {
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            ui.label(RichText::new("•").color(pal.text_faint));
                            ui.label(RichText::new(text).size(12.5).color(pal.text_dim));
                        });
                    }
                    LineKind::Text => {
                        ui.label(RichText::new(text).size(12.5).color(pal.text_dim));
                    }
                }
            }
        }
        ui.add_space(8.0);
        if link(ui, pal, tr("about.changelog_open")).clicked() {
            let _ = open::that(format!("{REPO_URL}/releases"));
        }
    });
}

#[derive(Debug, PartialEq)]
enum LineKind {
    Heading,
    Bullet,
    Text,
}

/// Release notes (GitHub Markdown) as plain lines: only the "What's new" part when there is
/// one (the rest is install instructions), without images, links' URLs or emphasis marks.
fn release_lines(body: &str) -> Vec<(LineKind, String)> {
    let body = match body.find("## What's new") {
        Some(i) => &body[i + "## What's new".len()..],
        None => body,
    };
    let plain = |s: &str| -> String {
        // [text](url) -> text
        let mut out = String::new();
        let mut rest = s;
        while let Some(open) = rest.find('[') {
            match (rest[open..].find("]("), rest[open..].find(')')) {
                (Some(mid), Some(close)) if mid < close => {
                    out.push_str(&rest[..open]);
                    out.push_str(&rest[open + 1..open + mid]);
                    rest = &rest[open + close + 1..];
                }
                _ => break,
            }
        }
        out.push_str(rest);
        out.replace("**", "").replace('`', "").trim().to_string()
    };
    body.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with("![") && !l.starts_with('>'))
        .map(|l| {
            if let Some(h) = l.strip_prefix("### ").or_else(|| l.strip_prefix("## ")) {
                (LineKind::Heading, plain(h))
            } else if let Some(b) = l.strip_prefix("- ").or_else(|| l.strip_prefix("* ")) {
                (LineKind::Bullet, plain(b))
            } else if l.starts_with("**") && l.ends_with("**") && l.len() > 4 {
                (LineKind::Heading, plain(l))
            } else {
                (LineKind::Text, plain(l))
            }
        })
        .collect()
}

// Keyboard shortcuts (Ctrl+/ or ?)

pub struct ShortcutsDialog {
    pub open: bool,
    pub visible: bool,
}

impl ShortcutsDialog {
    pub fn new() -> Self {
        Self { open: true, visible: true }
    }

    pub fn show(&mut self, ctx: &Context, pal: &Palette) {
        // Each row: its key combinations (alternatives), each a list of keys pressed together.
        // Left column: adding, finding and moving through downloads; right: acting on them,
        // panels and dialogs.
        type Combo = &'static [&'static str];
        const ROWS: [(&[Combo], &str); 23] = [
            (&[&["Ctrl", "N"]], "keys.add"),
            (&[&["Ctrl", "V"]], "keys.paste"),
            (&[&["Ctrl", "Enter"]], "keys.start"),
            (&[&["Ctrl", "F"]], "keys.search"),
            (&[&["Ctrl", "A"]], "keys.select_all"),
            (&[&["↑"], &["↓"], &["Home"], &["End"], &["PgUp"], &["PgDn"]], "keys.move"),
            (&[&["Shift", "↑"], &["Shift", "↓"]], "keys.extend"),
            (&[&["Enter"]], "keys.enter"),
            (&[&["Ctrl", "Enter"]], "keys.folder"),
            (&[&["Space"]], "keys.space"),
            (&[&["Ctrl", "C"]], "keys.copy"),
            (&[&["F2"]], "keys.rename"),
            (&[&["Del"]], "keys.remove"),
            (&[&["Ctrl", "Z"]], "keys.undo"),
            (&[&["Shift", "Del"]], "keys.delete"),
            (&[&["Ctrl", "D"]], "keys.details"),
            (&[&["Ctrl", "Q"]], "keys.queues"),
            (&[&["Ctrl", "H"]], "keys.history"),
            (&[&["Ctrl", ","]], "keys.settings"),
            (&[&["Ctrl", "K"]], "keys.palette"),
            (&[&["Ctrl", "+"], &["Ctrl", "−"], &["Ctrl", "0"]], "keys.zoom"),
            (&[&["Esc"]], "keys.esc"),
            (&[&["F1"], &["?"]], "keys.help"),
        ];
        let mut close = false;
        // Narrower and scrolling in a small window or at a large interface size.
        let screen = ctx.screen_rect().size();
        let width = (screen.x - 80.0).min(820.0);
        let body_h = (screen.y - 190.0).max(160.0).floor();
        let out = modal(ctx, pal, Id::new("keys_dialog"), self.open, width, widgets::Icon::Keyboard, tr("keys.title"), |ui| {
            const COL_GAP: f32 = 28.0;
            const KEYS_W: f32 = 184.0;
            const LINE: f32 = 32.0;
            let cue_id = Id::new("keys_cue");
            let mut area = ScrollArea::vertical().id_salt("keys_body").max_height(body_h).min_scrolled_height(body_h).auto_shrink([false, true]);
            if let Some(y) = widgets::take_scroll_jump(ui.ctx(), cue_id) {
                area = area.vertical_scroll_offset(y);
            }
            let body = area.show(ui, |ui| {
            let w = ui.available_width() - 14.0;
            let col_w = (w - COL_GAP) / 2.0;
            let label_w = col_w - KEYS_W - 12.0;
            let top = ui.cursor().min;
            let painter = ui.painter().clone();
            let faint = FontId::proportional(12.0);
            let half = ROWS.len().div_ceil(2);
            let mut bottom = top.y;
            for (c, rows) in [&ROWS[..half], &ROWS[half..]].into_iter().enumerate() {
                let x0 = top.x + c as f32 * (col_w + COL_GAP);
                let mut y = top.y;
                for (i, (combos, what)) in rows.iter().enumerate() {
                    // Keycaps flow left to right, onto another line when they don't fit.
                    let (mut x, mut line) = (0.0f32, 0.0f32);
                    for (ci, combo) in combos.iter().enumerate() {
                        let plus = 12.0;
                        let combo_w: f32 = combo.iter().map(|k| widgets::keycap_width(ui, k)).sum::<f32>() + plus * (combo.len() as f32 - 1.0);
                        let sep = if ci > 0 { 16.0 } else { 0.0 };
                        if x > 0.0 && x + sep + combo_w > KEYS_W {
                            x = 0.0;
                            line += 1.0;
                        } else if ci > 0 {
                            painter.text(pos2(x0 + x + sep / 2.0, y + line * LINE + 12.0), Align2::CENTER_CENTER, "/", faint.clone(), pal.text_faint);
                            x += sep;
                        }
                        for (ki, key) in combo.iter().enumerate() {
                            if ki > 0 {
                                painter.text(pos2(x0 + x + plus / 2.0, y + line * LINE + 12.0), Align2::CENTER_CENTER, "+", faint.clone(), pal.text_faint);
                                x += plus;
                            }
                            let r = widgets::paint_keycap(ui, &painter, pos2(x0 + x, y + line * LINE), key, pal);
                            x += r.width();
                        }
                    }
                    let keys_h = line * LINE + widgets::KEYCAP_H;
                    let label = painter.layout(tr(what).to_string(), FontId::proportional(13.5), pal.text_dim, label_w);
                    let label_h = label.size().y;
                    // The label sits on the first line of keys, so it starts a little down: a
                    // label of two lines ends that much lower, and the divider goes under that.
                    let lx = x0 + KEYS_W + 12.0;
                    let drop = 12.0 - label.rows.first().map_or(label_h, |r| r.rect.height()) / 2.0;
                    painter.galley(pos2(lx, y + drop), label, pal.text_dim);
                    let row_h = keys_h.max(label_h + 2.0 * drop.max(0.0));
                    let spoken = combos.iter().map(|c| c.join("+")).collect::<Vec<_>>().join(" / ");
                    widgets::a11y_label(ui, Rect::from_min_size(pos2(x0, y), vec2(col_w, row_h)), Id::new(("keys_row", c, i)), format!("{spoken}: {}", tr(what)));
                    y += row_h + 8.0;
                    if i + 1 < rows.len() {
                        painter.hline(x0..=(x0 + col_w), y - 1.0, Stroke::new(1.0f32, fade(pal.border, 0.5)));
                        y += 8.0;
                    }
                }
                bottom = bottom.max(y);
            }
            // A thin line between the two columns.
            painter.vline(top.x + col_w + COL_GAP / 2.0, top.y..=(bottom - 8.0), Stroke::new(1.0f32, fade(pal.border, 0.5)));
            ui.allocate_space(vec2(w, bottom - top.y));
            });
            ui.add_space(6.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if widgets::button(ui, pal, tr("set.done"), Kind::Primary, true).clicked() {
                    close = true;
                }
            });
            // More below: the arrow sits just under the list, as on the rule in Settings.
            widgets::scroll_cue(ui, pal, cue_id, body.inner_rect, body.state.offset.y, body.content_size.y, pal.surface, 14.0, 26.0, body.inner_rect.bottom() + 5.0);
        });
        self.visible = out.visible;
        if close || close_requested(ctx, self.open, &out) {
            self.open = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{release_lines, LineKind};

    #[test]
    fn keeps_whats_new_as_plain_lines() {
        let body = "Intro line.\n\n## Install\n\nDownload it.\n\n## What's new\n\n**Downloads**\n- **Refresh link…**: see the [README](https://x/y).\n- `code` here\n\n![shot](https://x/s.png)\n";
        assert_eq!(
            release_lines(body),
            vec![
                (LineKind::Heading, "Downloads".to_string()),
                (LineKind::Bullet, "Refresh link…: see the README.".to_string()),
                (LineKind::Bullet, "code here".to_string()),
            ]
        );
    }

    /// Enter on a focused switch flips it and nothing more; with nothing focused it confirms.
    #[test]
    fn enter_on_a_switch_does_not_confirm_deleting() {
        use egui::{Event, Key, Modifiers};
        let ctx = egui::Context::default();
        crate::i18n::install_fonts(&ctx, crate::i18n::Language::En);
        let pal = crate::ui::theme::Palette::for_theme(crate::model::ThemeId::System, egui::Color32::BLUE, true);
        let mut switched = false;
        for tabs in 0..=4 {
            let mut d = super::DeleteDialog::new(vec![1]);
            let mut t = (tabs + 1) as f64 * 100.0;
            let mut run = |d: &mut super::DeleteDialog, key: Option<Key>| {
                t += 0.5;
                let events = key.into_iter().map(|key| Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }).collect();
                let screen = egui::Rect::from_min_size(Default::default(), egui::vec2(1200.0, 800.0));
                let mut res = None;
                let _ = ctx.run(egui::RawInput { events, time: Some(t), screen_rect: Some(screen), ..Default::default() }, |ctx| res = d.show(ctx, &pal));
                res
            };
            // Dropped focus from the round before.
            ctx.memory_mut(|m| if let Some(id) = m.focused() { m.surrender_focus(id) });
            for _ in 0..4 {
                run(&mut d, None);
            }
            for _ in 0..tabs {
                run(&mut d, Some(Key::Tab));
                run(&mut d, None);
            }
            let res = run(&mut d, Some(Key::Enter));
            if d.delete_files {
                switched = true;
                assert_eq!(res, None, "tabs={tabs}: the switch confirmed");
            }
            if tabs == 0 {
                assert_eq!(res, Some(true));
            }
        }
        assert!(switched, "the switch was never reached");
    }
}

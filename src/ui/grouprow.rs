//! Drawing a task group's row and its menu, and the buttons a row shows under the pointer.

use super::anim::{self, fade, lerp_color};
use super::app::{Action, App, RowCache, RowData};
use super::groups::{group_key, stretches, Summary};
use super::list::{added_short, over, unless_sliver, Col, ICON_DX};
use super::theme::Palette;
use super::trail::{self, Stop};
use super::widgets::{self, paint_text, Icon};
use crate::i18n::{tr, trf};
use crate::model::Status;
use crate::util;
use egui::{pos2, vec2, Align2, Color32, CursorIcon, Id, Painter, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Ui};

pub(super) type Button<'a> = (Icon, &'a str, Action, f32);

/// The ids of the files a group's action is for.
fn ids_where(rows: &[&RowData], keep: impl Fn(&RowData) -> bool) -> Vec<u64> {
    rows.iter().filter(|r| keep(r)).map(|r| r.id).collect()
}

/// Running, to be paused; failed, to be retried; neither done nor any of those, to be resumed.
fn doable(rows: &[&RowData]) -> (Vec<u64>, Vec<u64>, Vec<u64>) {
    let running = ids_where(rows, |r| r.running);
    let failed = ids_where(rows, |r| !r.running && r.is_failed());
    let resting = ids_where(rows, |r| !r.running && !r.is_failed() && r.rec.status != Status::Completed);
    (running, failed, resting)
}

/// The colour that says how a group is doing: its station and its status.
fn state_color(pal: &Palette, sum: &Summary, resting: bool) -> Color32 {
    if sum.running > 0 {
        pal.accent
    } else if sum.failed > 0 {
        pal.danger_bar
    } else if sum.finished() {
        pal.success_bar
    } else if resting && sum.downloaded > 0 {
        pal.warning_bar
    } else {
        pal.text_faint
    }
}

/// A control lying on a row takes the pointer from it, right button included: a right-click on
/// one opens the row's own menu (`row` is the row's id). True when it did.
fn open_row_menu(control: &egui::Response, row: Id) -> bool {
    if !control.secondary_clicked() {
        return false;
    }
    let ctx = &control.ctx;
    // egui's one slot for context menus (the id is its `CONTEXT_MENU_ID_STR`).
    let slot = Id::new("__egui::context_menu");
    let Some(pos) = control.interact_pointer_pos() else { return false };
    let mut state = egui::menu::BarState::load(ctx, slot);
    egui::menu::MenuRoot::handle_menu_response(&mut state, egui::menu::MenuResponse::Create(pos, row));
    state.store(ctx, slot);
    true
}

fn chevron(p: &Painter, c: Pos2, open: f32, color: Color32) {
    let a = open * std::f32::consts::FRAC_PI_2;
    let rot = |x: f32, y: f32| c + vec2(x * a.cos() - y * a.sin(), x * a.sin() + y * a.cos());
    p.add(Shape::line(vec![rot(-2.0, -4.0), rot(2.0, 0.0), rot(-2.0, 4.0)], Stroke::new(1.5f32, color)));
}

/// One stretch per file, each filling as its file arrives.
#[allow(clippy::too_many_arguments)]
fn paint_stretches(ctx: &egui::Context, p: &Painter, pal: &Palette, bar: Rect, rows: &[&RowData], at: &[(f32, f32)], now: f64, alpha: f32) {
    for (r, &(x, w)) in rows.iter().zip(at) {
        let id = Id::new(("stretch", r.id));
        let seg = Rect::from_min_size(pos2(bar.left() + x, bar.top()), vec2(w, bar.height()));
        p.rect_filled(seg, 1.5, fade(pal.track, alpha));
        let failed = !r.running && r.is_failed();
        // A failed file's whole stretch turns, so it is found at a glance.
        let target = if failed || r.rec.status == Status::Completed { 1.0 } else { r.progress().unwrap_or(0.0) };
        let part = anim::smooth_live(ctx, id, target, 5.0).clamp(0.0, 1.0);
        if part <= 0.0 {
            continue;
        }
        let color = anim::smooth_color(ctx, id.with("c"), super::rows::status_bar_color(pal, r), 8.0);
        let fill = Rect::from_min_size(seg.min, vec2((w * part).max(1.5), seg.height()));
        p.rect_filled(fill, 1.5, fade(color, alpha));
        // Light runs along what is arriving, as on a single file's bar.
        if r.running && anim::enabled() && fill.width() > 6.0 {
            let ph = ((now * 0.9 * anim::speed() as f64 + r.id as f64 * 0.37) % 1.0) as f32;
            let glint = 10.0f32.min(fill.width());
            let gx = fill.left() - glint + (fill.width() + glint) * ph;
            let lit = Rect::from_min_max(pos2(gx.max(fill.left()), fill.top()), pos2((gx + glint).min(fill.right()), fill.bottom()));
            if lit.width() > 0.5 {
                p.rect_filled(lit, 1.5, fade(Color32::WHITE, 0.22 * (ph * std::f32::consts::PI).sin() * alpha));
            }
            anim::request_live_frame(ctx);
        }
    }
}

impl App {
    /// The buttons over the right end of a row under the pointer, on their own plate. True when
    /// one was right-clicked, which opens the row's menu.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn hover_buttons(&mut self, ui: &mut Ui, pal: &Palette, painter: &Painter, id: Id, r: Rect, row_bg: Color32, act: f32, alpha: f32, small: bool, buttons: Vec<Button>) -> bool {
        let mut right_clicked = false;
        if buttons.is_empty() {
            return right_clicked;
        }
        let ctx = ui.ctx().clone();
        let cy = r.center().y;
        let (size, gap) = (if small { 26.0 } else { 30.0 }, 2.0);
        let inner = buttons.len() as f32 * size + (buttons.len() - 1) as f32 * gap;
        // Left of where the scroll bar runs.
        let right = r.right() - 16.0;
        let pad = if small { 3.0 } else { 4.0 };
        let pill = Rect::from_min_max(pos2(right - inner - 5.0, cy - size / 2.0 - pad), pos2(right + 5.0, cy + size / 2.0 + pad))
            .translate(vec2((1.0 - act) * 10.0, 0.0));
        let a = act * alpha;
        // Under the plate, the row's own background hides whichever column is there.
        let solid = Rect::from_min_max(pos2(pill.left() - 4.0, r.top()), r.max);
        painter.rect_filled(solid, egui::CornerRadius { nw: 0, sw: 0, ne: 4, se: 4 }, fade(row_bg, act));
        painter.rect_filled(pill.translate(vec2(0.0, 2.0)), widgets::RADIUS, fade(pal.shadow, 0.3 * a));
        painter.rect_filled(pill, widgets::RADIUS, fade(pal.surface2, a));
        painter.rect_stroke(pill, widgets::RADIUS, Stroke::new(1.0f32, fade(pal.border, a)), StrokeKind::Inside);
        for (k, (icon, tip, action, on)) in buttons.into_iter().enumerate() {
            let br = Rect::from_min_size(pos2(pill.left() + 5.0 + k as f32 * (size + gap), cy - size / 2.0), vec2(size, size));
            let bid = id.with(("quick", k));
            let b = ui.interact(br, bid, Sense::CLICK);
            right_clicked |= open_row_menu(&b, id);
            b.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, tip));
            let bh = anim::bool_anim(&ctx, bid.with("h"), b.hovered(), 20.0);
            if bh > 0.01 {
                painter.rect_filled(br, widgets::RADIUS, fade(pal.accent_soft, bh * a));
            }
            // Pause becoming Open (a download finishing under the pointer) cross-fades.
            let (old, t) = widgets::change_fade(&ctx, bid.with("icon"), Id::new(std::mem::discriminant(&icon)).value(), icon);
            let col = lerp_color(pal.text_dim, pal.text, bh);
            if let Some(old) = old {
                widgets::paint_icon_anim(painter, br.center(), 15.0, old, fade(col, a * (1.0 - t)), bh, on);
            }
            widgets::paint_icon_anim(painter, br.center(), 15.0, icon, fade(col, a * t), bh, on);
            if act > 0.5 {
                let b = b.on_hover_text(tip).on_hover_cursor(CursorIcon::PointingHand);
                if b.clicked() {
                    self.actions.push(action);
                }
            }
        }
        right_clicked
    }

    /// A group's own row: an interchange station, the group's name, and its files summed up.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn group_row(&mut self, ui: &mut Ui, pal: &Palette, s: usize, open: f32, rect: Rect, cols: &[Col], now: f64, cache: &RowCache) {
        let set = &cache.sets[s];
        let rows: Vec<&RowData> = set.rows.iter().map(|&i| &cache.rows[i]).collect();
        let sum = Summary::of(rows.iter().copied());
        let key = group_key(set.id);
        let lead = rows[0].id;
        let ctx = ui.ctx().clone();
        let id = Id::new(("group_row", set.id));
        let is_open = self.open_groups.contains(&set.id);
        self.row_rects.insert(lead, rect);
        let resp = ui.interact(unless_sliver(ui, rect), id, Sense::CLICK | Sense::DRAG);
        let selected = rows.iter().all(|r| self.selected.contains(&r.id));
        // What the second line says, and in which colour.
        let failed = sum.failed > 0 && sum.running == 0;
        let (sub, sub_col) = if failed {
            let why = sum.error.as_deref().map(widgets::friendly_error).unwrap_or_default();
            (trf("group.failed", &[("n", &sum.failed), ("total", &sum.files), ("why", &why)]), pal.danger)
        } else {
            let count = if sum.finished() {
                trf("group.files", &[("n", &sum.files)])
            } else {
                trf("group.done", &[("done", &sum.done), ("total", &sum.files)])
            };
            (sum.host.as_ref().map_or_else(|| count.clone(), |h| format!("{h} · {count}")), pal.text_faint)
        };
        resp.widget_info(|| {
            let how = tr(if is_open { "group.a11y_open" } else { "group.a11y_shut" });
            egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, selected, format!("{}, {how}, {sub}", set.name))
        });
        if resp.drag_started() {
            let ids: Vec<u64> = if selected { self.selected.iter().copied().collect() } else { rows.iter().map(|r| r.id).collect() };
            self.row_drag = Some((ids, lead));
        }
        // Files still on their way from the Add dialog fly to this row.
        for r in &rows[1..] {
            if self.arrived.get(&r.id).is_some_and(|&t0| now < t0) && anim::enabled() {
                let x = cols.iter().find(|c| c.title == "col.name").map_or(trail::INSET, |c| c.x + ICON_DX);
                self.launch_targets.insert(r.id, pos2(rect.left() + x, rect.center().y));
            } else {
                self.launch_targets.remove(&r.id);
            }
        }
        let compact = self.settings.compact_rows;
        let seen = self.seen.get(&lead).copied().unwrap_or(0.0);
        let appear = anim::ease_out_cubic(anim::progress(now, seen, 0.5));
        if appear < 1.0 {
            anim::request_frame(&ctx);
        }
        let rem = rows.iter().map(|r| self.removal_t(r.id, now)).fold(1.0, f32::min);
        let alpha = appear * (1.0 - rem);
        let hovered = ui.rect_contains_pointer(rect);
        let hover = anim::bool_anim(&ctx, id.with("h"), hovered, 18.0);
        let act = anim::bool_anim(&ctx, id.with("act"), hovered && rem == 0.0 && appear >= 1.0, 20.0);
        let sel = anim::bool_anim(&ctx, id.with("s"), selected, 14.0);

        let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
        let slide = (1.0 - appear) * 40.0 - rem * 24.0;
        let r = rect.shrink2(vec2(8.0, 2.0)).translate(vec2(slide, 0.0));
        let ox = rect.left() + slide;
        let bg = lerp_color(fade(pal.row_hover, hover), pal.row_sel, sel);
        self.row_fill(ui, r, widgets::RADIUS, fade(bg, alpha));
        let behind = over(fade(bg, alpha), pal.bg);

        // The interchange: where this group's branch leaves the line.
        let (running_ids, failed_ids, resting_ids) = doable(&rows);
        let color = anim::smooth_color(&ctx, id.with("color"), state_color(pal, &sum, !resting_ids.is_empty()), 8.0);
        let dot_at = pos2(rect.left() + trail::X, r.center().y);
        let stop_r = if compact { 10.0 } else { trail::STOP_R };
        if trail::whole(ui.clip_rect(), dot_at.y, stop_r) {
            trail::mark_changing(&painter, &ctx, id.with("mark"), pal, dot_at, stop_r, Stop::Interchange(color), behind, alpha);
        }
        let toggle_tip = tr(if is_open { "group.close" } else { "group.open" });
        let station = ui.interact(trail::mark_rect(dot_at).intersect(ui.clip_rect()), id.with("stop"), Sense::CLICK);
        station.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, toggle_tip));
        let mut asked_menu = open_row_menu(&station, id);
        let mut toggle = station.on_hover_text(toggle_tip).on_hover_cursor(CursorIcon::PointingHand).clicked();
        if widgets::keyboard_nav() && self.cursor == Some(key) {
            painter.rect_stroke(r, widgets::RADIUS, Stroke::new(2.0f32, fade(pal.accent, alpha)), StrokeKind::Inside);
        }

        let cy = r.center().y;
        let text = fade(pal.text, alpha);
        let faint = fade(pal.text_faint, alpha);
        let at = |c: &Col, dy: f32| pos2(ox + c.x + 6.0, cy + dy);
        let finished = sum.finished();
        for c in cols {
            let painter = {
                let cell = Rect::from_min_max(pos2(ox + c.x, r.top()), pos2(ox + c.x + c.w, r.bottom()));
                let mut p = painter.with_clip_rect(cell.intersect(painter.clip_rect()));
                p.multiply_opacity(c.vis);
                p
            };
            let x = ox + c.x;
            match c.title {
                "col.name" => {
                    let radius = if compact { 11.0 } else { 14.0 } * (1.0 + hover * 0.06);
                    widgets::icon_disc(&painter, pos2(x + ICON_DX, cy), radius, Icon::Folder, pal.text_dim, alpha);
                    let tx = x + 38.0;
                    let ny = if compact { cy } else { cy - 9.0 };
                    let name = widgets::paint_text_marked(&painter, pos2(tx, ny), Align2::LEFT_CENTER, &set.name, 14.0, text, c.w - 80.0, &self.search, fade(pal.accent_text, alpha));
                    let chev = pos2(name.right() + 13.0, ny);
                    let hit = Rect::from_center_size(chev, vec2(24.0, 24.0));
                    let b = ui.interact(hit.intersect(ui.clip_rect()), id.with("chevron"), Sense::click());
                    let bh = anim::bool_anim(&ctx, id.with("chev_h"), b.hovered(), 16.0);
                    painter.rect_filled(hit.shrink(2.0), widgets::RADIUS, fade(pal.accent_soft, bh * alpha));
                    chevron(&painter, chev, open, fade(lerp_color(pal.text_dim, pal.text, bh), alpha));
                    asked_menu |= open_row_menu(&b, id);
                    toggle |= b.on_hover_cursor(CursorIcon::PointingHand).clicked();
                    if compact {
                        let sx = chev.x + 16.0;
                        paint_text(&painter, pos2(sx, cy), Align2::LEFT_CENTER, &sub, 11.5, fade(sub_col, alpha), x + c.w - sx - 8.0);
                    } else {
                        let says = Id::new((failed, finished)).value();
                        let (old, t) = widgets::change_fade(&ctx, id.with("sub"), says, (sub.clone(), sub_col));
                        let mut op = 1.0;
                        if let Some((was, col)) = old {
                            let (out, into) = widgets::swap_alpha(t);
                            paint_text(&painter, pos2(tx, cy + 10.0), Align2::LEFT_CENTER, &was, 11.5, fade(col, alpha * out), c.w - 52.0);
                            op = into;
                        }
                        paint_text(&painter, pos2(tx, cy + 10.0), Align2::LEFT_CENTER, &sub, 11.5, fade(sub_col, alpha * op), c.w - 52.0);
                    }
                }
                "col.size" if sum.size > 0 => {
                    let two = !compact && !finished && sum.downloaded > 0;
                    let dy = anim::smooth(&ctx, id.with("size_dy"), if two { -8.0 } else { 0.0 }, 12.0);
                    paint_text(&painter, at(c, dy), Align2::LEFT_CENTER, &util::format_size(sum.size), 13.0, text, c.w - 8.0);
                    let done = two.then(|| {
                        let shown = anim::smooth_live(&ctx, id.with("dl"), sum.downloaded as f32, 5.0).max(0.0) as u64;
                        trf("list.done", &[("size", &util::format_size(shown))])
                    });
                    if let Some((done, a)) = widgets::lingering(&ctx, id.with("done_line"), done) {
                        paint_text(&painter, at(c, 10.0), Align2::LEFT_CENTER, &done, 11.0, fade(faint, a), c.w - 8.0);
                    }
                }
                "col.progress" => {
                    let shown = !finished && (sum.running > 0 || sum.downloaded > 0 || sum.failed > 0 || sum.done > 0);
                    let here = anim::ease_in_out(anim::timed_toggle(&ctx, id.with("cell"), shown, 0.3));
                    if here <= 0.0 {
                        continue;
                    }
                    let a = alpha * here;
                    let bar = Rect::from_min_size(pos2(x + 6.0, cy - 3.0), vec2(c.w - 66.0, 6.0));
                    let sizes: Vec<Option<u64>> = rows.iter().map(|r| r.rec.total_size).collect();
                    let part = sum.progress().unwrap_or_else(|| sum.done as f32 / sum.files.max(1) as f32);
                    match stretches(&sizes, bar.width()) {
                        Some(places) => paint_stretches(&ctx, &painter, pal, bar, &rows, &places, now, a),
                        // Too many files to tell apart: one bar for the lot.
                        None => {
                            painter.rect_filled(bar, 1.5, fade(pal.track, a));
                            let w = bar.width() * anim::smooth_live(&ctx, id.with("all"), part, 5.0).clamp(0.0, 1.0);
                            painter.rect_filled(Rect::from_min_size(bar.min, vec2(w, bar.height())), 1.5, fade(color, a));
                        }
                    }
                    let pct = format!("{:.0}%", anim::smooth_live(&ctx, id.with("pct"), part * 100.0, 5.0).floor());
                    paint_text(&painter, pos2(x + c.w - 14.0, cy), Align2::RIGHT_CENTER, &pct, 12.5, fade(pal.text_dim, a), 50.0);
                }
                "col.speed" => {
                    let s = (sum.speed > 0.0).then(|| util::format_speed(anim::smooth_live(&ctx, id.with("spd"), sum.speed as f32, 4.0) as f64));
                    if let Some((s, a)) = widgets::lingering(&ctx, id.with("spd_cell"), s) {
                        paint_text(&painter, at(c, 0.0), Align2::LEFT_CENTER, &s, 14.0, fade(text, a), c.w - 8.0);
                    }
                }
                "col.eta" => {
                    if let Some((s, a)) = widgets::lingering(&ctx, id.with("eta_cell"), sum.eta().map(util::format_eta)) {
                        paint_text(&painter, at(c, 0.0), Align2::LEFT_CENTER, &s, 13.0, fade(text, a), c.w - 8.0);
                    }
                }
                "col.status" => {
                    let status = tr(if sum.running > 0 {
                        "st.downloading"
                    } else if sum.failed > 0 {
                        "st.failed"
                    } else if finished {
                        "st.completed"
                    } else if sum.downloaded > 0 {
                        "st.paused"
                    } else {
                        "st.ready"
                    });
                    widgets::paint_badge(&painter, pos2(x + 4.0, cy), status, color, alpha * (1.0 - act), None);
                }
                "col.added" => {
                    paint_text(&painter, at(c, 0.0), Align2::LEFT_CENTER, &added_short(sum.added), 12.5, fade(pal.text_dim, alpha), c.w - 8.0);
                }
                _ => {}
            }
        }

        // The last file arriving: the same green sweep a single download gets.
        if let Some(t) = widgets::since_finished(&ctx, id.with("all_done"), finished, now).map(|s| s / 1.3).filter(|t| *t < 1.0 && anim::enabled()) {
            let p = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
            let x = rect.left() - 140.0 + (rect.width() + 280.0) * anim::ease_in_out(t);
            p.rect_filled(Rect::from_min_max(pos2(x - 140.0, rect.top()), pos2(x + 140.0, rect.bottom())), 0.0, fade(pal.success, 0.12 * (1.0 - t)));
            let e = anim::ease_out_cubic((t / 0.6).min(1.0));
            p.circle_stroke(dot_at, stop_r + 1.0 + 8.0 * e, Stroke::new(2.0 * (1.0 - e), fade(pal.success_bar, 1.0 - e)));
            ctx.request_repaint();
        }

        if act > 0.01 {
            let mut buttons: Vec<Button> = Vec::new();
            if !running_ids.is_empty() {
                buttons.push((Icon::PlayPause, tr("menu.pause"), Action::Pause(running_ids), 1.0));
            } else if !failed_ids.is_empty() {
                buttons.push((Icon::Refresh, tr("group.retry"), Action::Start(failed_ids), 0.0));
            } else if !resting_ids.is_empty() {
                buttons.push((Icon::PlayPause, tr("menu.resume"), Action::Start(resting_ids), 0.0));
            }
            let there = rows.iter().find(|r| r.rec.status == Status::Completed).map_or(lead, |r| r.id);
            buttons.push((Icon::Folder, tr("menu.folder"), Action::OpenFolder(there), 0.0));
            let row_bg = over(fade(bg, alpha), pal.bg);
            asked_menu |= self.hover_buttons(ui, pal, &painter, id, r, row_bg, act, alpha, compact, buttons);
        }

        if toggle {
            self.set_group_open(set.id, !is_open);
        } else if resp.double_clicked() {
            self.set_group_open(set.id, !is_open);
        } else if resp.clicked() {
            let m = ctx.input(|i| i.modifiers);
            self.click_line(key, m, cache);
        }
        resp.context_menu(|ui| self.group_menu(ui, pal, set.id, &rows, cache));
        // As for a file's row: only when the menu came here.
        if (resp.secondary_clicked() || asked_menu) && resp.context_menu_opened() && !selected {
            self.selected = rows.iter().map(|r| r.id).collect();
            self.anchor = Some(key);
        }
    }

    /// What can be done to a whole group. Anything for one file alone is in that file's own menu.
    fn group_menu(&mut self, ui: &mut Ui, pal: &Palette, group: u64, rows: &[&RowData], cache: &RowCache) {
        ui.set_min_width(250.0);
        let own: Vec<u64> = rows.iter().map(|r| r.id).collect();
        // As in a file's menu: a group that is part of the selection stands for all of it.
        // Opening, showing the folder and ungrouping are still this group's alone.
        let ids: Vec<u64> = if own.iter().all(|id| self.selected.contains(id)) { self.selected.iter().copied().collect() } else { own.clone() };
        let targets: Vec<&RowData> = ids.iter().filter_map(|&id| cache.row(id)).collect();
        let (running, failed, resting) = doable(&targets);
        let pad = widgets::menu_icon_pad(ui);
        let item = |ui: &mut Ui, icon: Icon, label: &str, keys: &str| -> bool {
            let mut b = egui::Button::new(format!("{pad}{label}"));
            if !keys.is_empty() {
                b = b.shortcut_text(keys);
            }
            let r = ui.add(b);
            widgets::menu_icon(ui, &r, icon, None);
            r.clicked()
        };
        let open = self.open_groups.contains(&group);
        let mut done = false;
        if item(ui, if open { Icon::ChevronDown } else { Icon::ChevronRight },tr(if open { "group.close" } else { "group.open" }), "Enter") {
            self.set_group_open(group, !open);
            done = true;
        }
        if !running.is_empty() && item(ui, Icon::Pause, tr("menu.pause"), "Space") {
            self.actions.push(Action::Pause(running));
            done = true;
        }
        if !resting.is_empty() && item(ui, Icon::Play, tr("menu.resume"), "") {
            self.actions.push(Action::Start(resting.clone()));
            done = true;
        }
        if !failed.is_empty() && item(ui, Icon::Refresh, tr("group.retry"), "") {
            self.actions.push(Action::Start(failed));
            done = true;
        }
        if item(ui, Icon::Folder, tr("menu.folder"), "Ctrl+Enter") {
            let there = rows.iter().find(|r| r.rec.status == Status::Completed).map_or(rows[0].id, |r| r.id);
            self.actions.push(Action::OpenFolder(there));
            done = true;
        }
        ui.separator();
        if targets.iter().any(|r| r.rec.status != Status::Completed) {
            let queues = self.queues.clone();
            let r = ui.menu_button(format!("{pad}{}", tr("menu.move")), |ui| {
                for q in &queues {
                    if ui.button(q.display_name()).clicked() {
                        self.actions.push(Action::MoveToQueue(ids.clone(), q.id));
                        ui.close_menu();
                    }
                }
            });
            widgets::menu_icon(ui, &r.response, Icon::NavQueue, None);
        }
        if item(ui, Icon::Ungroup, tr("group.ungroup"), "") {
            self.actions.push(Action::Ungroup(own));
            done = true;
        }
        ui.separator();
        if item(ui, Icon::Trash, tr("menu.remove"), "Del") {
            self.actions.push(Action::Remove(ids.clone()));
            done = true;
        }
        if item(ui, Icon::Trash, tr("menu.delete"), "Shift+Del") {
            self.actions.push(Action::AskDelete(ids, true));
            done = true;
        }
        let _ = pal;
        if done {
            ui.close_menu();
        }
    }
}

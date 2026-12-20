//! Top bar (brand, actions, search, window controls in compact mode) and status bar.

use super::anim::{self, fade, lerp_color, mix};
use super::app::{Action, App, Filter, RowCache, RowData};
use super::theme::Palette;
use super::widgets::{self, icon_button, paint_icon, Icon};
use crate::engine::IntegrationState;
use crate::i18n::{tr, trf};
use crate::model::Status;
use crate::util;
use egui::{
    pos2, vec2, Align, Align2, Color32, Context, CursorIcon, FontId, Id, LayerId, Layout, Order, Rect,
    ResizeDirection, Sense, Stroke, StrokeKind, TextEdit, Ui, ViewportCommand,
};


const CLOSE_RED: Color32 = Color32::from_rgb(232, 17, 35);

impl App {
    pub(crate) fn top_bar(&mut self, ui: &mut Ui, pal: &Palette, cache: &RowCache, compact: bool) {
        let ctx = ui.ctx().clone();
        let now = ctx.input(|i| i.time);
        let bar = ui.max_rect();
        let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));

        // In compact mode the empty parts of the bar move the window. Registered first, so
        // every widget placed afterwards takes priority over it.
        if compact {
            let drag = ui.interact(bar, Id::new("titlebar_drag"), Sense::CLICK | Sense::DRAG);
            if drag.drag_started_by(egui::PointerButton::Primary) {
                ctx.send_viewport_cmd(ViewportCommand::StartDrag);
            }
            if drag.double_clicked() {
                ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized));
            }
        }

        // Brand zone, aligned with the sidebar below it.
        let brand = Rect::from_min_max(bar.min, pos2(bar.left() + self.nav_w, bar.bottom()));
        // Narrow window: the brand folds to the logo, like the sidebar below it.
        let wide = 1.0 - self.nav_narrow;
        {
            let p = &ui.painter().with_clip_rect(brand.intersect(ui.clip_rect()));
            p.rect_filled(brand, 0.0, pal.sidebar);
            p.vline(brand.right(), bar.y_range(), Stroke::new(1.0f32, pal.border));
            p.hline(bar.x_range(), bar.bottom() - 0.5, Stroke::new(1.0f32, pal.border));
            let active = cache.any_running;
            let act = anim::bool_anim(&ctx, Id::new("brand_act"), active, 4.0);
            let logo = Rect::from_center_size(pos2(brand.left() + 30.0, brand.center().y), vec2(28.0, 28.0));
            // Intro, once per start: the logo drops in with a little overshoot, then the
            // wordmark slides in beside it.
            let start = *self.intro_at.get_or_insert(now);
            let it = if anim::enabled() { ((now - start) / 0.9) as f32 } else { 1.0 };
            let (logo_dy, text_dx, text_a) = if it < 1.0 {
                ctx.request_repaint();
                let drop = anim::ease_out_back((it / 0.6).min(1.0));
                let tt = anim::ease_out_cubic(((it - 0.3) / 0.7).clamp(0.0, 1.0));
                (-24.0 * (1.0 - drop), 14.0 * (1.0 - tt), tt)
            } else {
                (0.0, 0.0, 1.0)
            };
            // "All done": when the last running download finishes, the logo hops once and a
            // green ring spreads from it.
            if self.was_running && !cache.any_running && cache.counts.active == 0 && now - self.last_completed_at < 3.0 {
                self.done_at = Some(now);
            }
            if self.was_running && !cache.any_running && self.best_speed > self.settings.best_speed {
                // The session's best is kept once downloads stop.
                let mut s = self.settings.clone();
                s.best_speed = self.best_speed;
                self.engine.update_settings(s.clone());
                self.settings = s;
            }
            self.was_running = cache.any_running;
            let mut logo_dy = logo_dy;
            if let Some(d) = self.done_at {
                let t = anim::progress(now, d, 0.9);
                if t < 1.0 {
                    logo_dy -= 7.0 * (t * std::f32::consts::PI).sin() * (1.0 - t);
                    p.circle_stroke(logo.center(), 15.0 + 16.0 * t, Stroke::new(2.0 * (1.0 - t), fade(pal.success, 0.7 * (1.0 - t))));
                    ctx.request_repaint();
                } else {
                    self.done_at = None;
                }
            }
            let logo = logo.translate(vec2(0.0, logo_dy));
            if wide > 0.01 {
                self.brand_starfield(&ctx, p, brand, logo, cache);
            }
            let tint = self.rush_tint(now);
            widgets::paint_logo_tinted(p, logo, now, act, tint);
            // Wordmark above, a small status line below.
            let text_x = logo.right() + 10.0 + text_dx;
            let mut text_p = p.clone();
            text_p.multiply_opacity(wide * text_a);
            // A soft patch of the bar's own colour, sized once the small line is drawn, so the
            // stars don't run through it. Under both lines, so it never covers the wordmark.
            let backing = text_p.add(egui::Shape::Noop);
            let wm = widgets::paint_wordmark_tinted(&text_p, pos2(text_x, brand.center().y - 19.0), 16.5, pal.text, pal.accent, tint);
            if wide > 0.01 {
                let end = self.brand_status(&ctx, &text_p, pos2(text_x, brand.center().y + 9.0), brand.right() - 12.0 - text_x, pal, cache, now);
                let behind = Rect::from_min_max(pos2(text_x - 2.0, brand.center().y + 2.0), pos2(end + 4.0, brand.center().y + 16.0));
                text_p.set(backing, egui::epaint::RectShape::filled(behind, 6.0, fade(pal.sidebar, 0.85)).with_blur_width(6.0));
            }
            // Easter egg: clicking the logo or wordmark starts a "Cycle Rush". Click-only, so
            // dragging the window by this area still works.
            let hit = Rect::from_min_max(logo.min - vec2(4.0, 4.0), pos2(wm.right() + 4.0, logo.max.y + 4.0));
            if ui.interact(hit, Id::new("brand_rush"), Sense::CLICK).clicked() {
                self.start_rush(now);
            }
            // The line under the wordmark is about one file: clicking opens it (the last one
            // finished) or shows it in the list (registered last, so it wins over the logo's).
            if let Some((id, open)) = self.brand_target {
                let line_hit = Rect::from_min_size(pos2(text_x - 2.0, brand.center().y + 1.0), vec2((brand.right() - 10.0 - text_x).max(0.0), 17.0));
                let r = ui
                    .interact(line_hit, Id::new("brand_line"), Sense::CLICK)
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text(tr(if open { "brand.tip_open" } else { "brand.tip_show" }));
                if r.clicked() {
                    if open && !ui.input(|i| i.modifiers.ctrl) {
                        self.actions.push(Action::OpenFile(id));
                    } else {
                        self.show_row(id, cache);
                    }
                }
            }
            if tint.is_some() {
                ctx.request_repaint();
            }
            // Otherwise no repaint request here: while downloading, the frame pacing in `update`
            // keeps the logo animating; forcing repaints made every frame run at the display
            // refresh rate.
        }

        let toolbar = Rect::from_min_max(pos2(brand.right() + 1.0, bar.top()), bar.max);
        ui.scope_builder(egui::UiBuilder::new().max_rect(toolbar).layout(Layout::left_to_right(Align::Center)), |ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            ui.add_space(12.0);
            self.actions_left(ui, pal, cache);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                if compact {
                    self.window_controls(ui, pal, maximized);
                    let (r, _) = ui.allocate_exact_size(vec2(9.0, 24.0), Sense::hover());
                    ui.painter().vline(r.center().x, r.y_range(), Stroke::new(1.0f32, pal.border));
                } else {
                    ui.add_space(8.0);
                }
                // Dialogs at the far end; the panel toggle, which changes the layout, beside
                // the search box with a small gap between the two kinds.
                if icon_button(ui, pal, Id::new("tb_settings"), Icon::Gear, tr("tb.settings_tip"), true, false).clicked() {
                    self.actions.push(Action::OpenSettings);
                }
                // Keyboard shortcuts (also F1).
                let keys_tip = format!("{} (F1)", tr("keys.title"));
                if icon_button(ui, pal, Id::new("tb_keys"), Icon::Keyboard, &keys_tip, true, false).clicked() {
                    self.actions.push(Action::ShowShortcuts);
                }
                if icon_button(ui, pal, Id::new("tb_queues"), Icon::Calendar, tr("tb.queues_tip"), true, false).clicked() {
                    self.actions.push(Action::OpenQueues);
                }
                ui.add_space(8.0);
                if icon_button(ui, pal, Id::new("tb_details"), Icon::Panel, tr("tb.details_tip"), true, self.details_open).clicked() {
                    self.actions.push(Action::ToggleDetails);
                }
                ui.add_space(6.0);
                // Filters (size, date added, site) and saved views, next to the search they refine.
                let on = self.filter_bar || self.smart.is_active();
                if icon_button(ui, pal, Id::new("tb_filter"), Icon::Filter, tr("tb.filter_tip"), true, on).clicked() {
                    self.filter_bar = !self.filter_bar;
                }
                ui.add_space(6.0);
                self.search_box(ui, pal, cache);
            });
        });
    }

    fn actions_left(&mut self, ui: &mut Ui, pal: &Palette, cache: &RowCache) {
        let sel: Vec<&RowData> = self.selected.iter().filter_map(|id| cache.row(*id)).collect();
        let ids: Vec<u64> = sel.iter().map(|r| r.id).collect();
        // Nothing selected: ▶ and ❚❚ act on everything (Resume all / Pause all).
        let none = ids.is_empty();
        let (can_resume, can_pause) = if none {
            (cache.counts.unfinished > cache.counts.active, cache.counts.active > 0)
        } else {
            (sel.iter().any(|r| !r.running && r.rec.status != Status::Completed), sel.iter().any(|r| r.running))
        };
        let (resume_tip, pause_tip) = if none { (tr("tray.resume_all"), tr("tray.pause_all")) } else { (tr("tb.resume_tip"), tr("tb.pause_tip")) };

        if add_button(ui, pal).clicked() {
            self.actions.push(Action::OpenAdd);
        }
        ui.add_space(8.0);

        // Selection actions share one subtle pill.
        let slot = ui.painter().add(egui::Shape::Noop);
        let start = ui.cursor().left();
        if icon_button(ui, pal, Id::new("tb_resume"), Icon::Play, resume_tip, can_resume, false).clicked() {
            if none {
                self.engine.resume_all();
            } else {
                self.actions.push(Action::Start(ids.clone()));
            }
        }
        if icon_button(ui, pal, Id::new("tb_pause"), Icon::Pause, pause_tip, can_pause, false).clicked() {
            if none {
                self.engine.pause_all();
            } else {
                self.actions.push(Action::Pause(ids.clone()));
            }
        }
        // The bin's lid bumps as removed rows land in it.
        let now = ui.ctx().input(|i| i.time);
        let bump_t = ((now - self.bin_bump_at) / 0.45) as f32;
        let bump = if (0.0..1.0).contains(&bump_t) {
            ui.ctx().request_repaint();
            (bump_t * std::f32::consts::PI).sin()
        } else {
            0.0
        };
        let del = widgets::icon_button_ex(ui, pal, Id::new("tb_delete"), Icon::Trash, tr("tb.delete_tip"), !ids.is_empty(), false, bump);
        self.bin_rect = Some(del.rect);
        if del.clicked() {
            self.actions.push(Action::Remove(ids.clone()));
        }
        let end = ui.cursor().left() - 4.0;
        let group = Rect::from_min_max(pos2(start - 3.0, ui.max_rect().center().y - 17.0), pos2(end + 3.0, ui.max_rect().center().y + 17.0));
        ui.painter().set(slot, egui::Shape::rect_filled(group, 12.0, pal.surface2));

        // Start (or stop) the queue in view: shown only while that does something, i.e. the
        // queue runs or has downloads waiting to start. It says what it does and how many.
        if let Some(q) = self.target_queue().cloned() {
            let ready = cache.counts.queue_ready.get(&q.id).copied().unwrap_or(0);
            let show = q.active || ready > 0;
            let ctx = ui.ctx().clone();
            let a = anim::ease_in_out(anim::bool_anim(&ctx, Id::new("tb_queue_vis"), show, 12.0));
            if a > 0.01 {
                ui.add_space(6.0 * a);
                let (icon, tip, label) = if q.active {
                    (Icon::QueueStop, trf("tb.stop_queue_tip", &[("name", &q.display_name())]), tr("q.stop").to_string())
                } else {
                    (Icon::QueuePlay, trf("tb.start_queue_tip", &[("name", &q.display_name())]), trf("tb.queue_start_n", &[("n", &ready)]))
                };
                // Labelled while there's room for it beside the search box and buttons.
                let label = (ui.available_width() > 640.0).then_some(label);
                let resp = ui
                    .scope(|ui| {
                        ui.multiply_opacity(a);
                        queue_chip(ui, pal, Id::new("tb_queue"), icon, label.as_deref(), &tip, q.active, a)
                    })
                    .inner;
                if q.active && cache.any_running && anim::enabled() {
                    // A ring pulses while the queue runs.
                    let t = ((ctx.input(|i| i.time) * 0.8) % 1.0) as f32;
                    ui.painter().rect_stroke(
                        resp.rect.expand(1.0 + 3.0 * t),
                        10.0 + 3.0 * t,
                        Stroke::new(1.5f32, fade(pal.accent, 0.5 * (1.0 - t) * a)),
                        StrokeKind::Outside,
                    );
                }
                if resp.clicked() && show {
                    self.actions.push(if q.active { Action::StopQueue(q.id) } else { Action::StartQueue(q.id) });
                }
            }
        }
        // In the Completed view: clear it (files stay; Undo on the notification).
        if self.filter == Filter::Completed && !cache.visible.is_empty() {
            let tip = trf("tb.clear_tip", &[("n", &cache.visible.len())]);
            if icon_button(ui, pal, Id::new("tb_clear"), Icon::ClearList, &tip, true, false).clicked() {
                self.actions.push(Action::Remove(cache.visible_ids.to_vec()));
            }
        }
    }

    fn search_box(&mut self, ui: &mut Ui, pal: &Palette, cache: &RowCache) {
        let ctx = ui.ctx().clone();
        let id = Id::new("search_box");
        let focused = ctx.memory(|m| m.has_focus(id));
        let wide = focused || !self.search.is_empty();
        let room = (ui.available_width() - 20.0).max(120.0);
        let w = anim::smooth(&ctx, id.with("w"), if wide { 300.0f32.min(room) } else { 250.0f32.min(room) }, 14.0);
        let f = anim::bool_anim(&ctx, id.with("f"), focused, 14.0);
        let (rect, _) = ui.allocate_exact_size(vec2(w, 34.0), Sense::hover());
        let painter = ui.painter();
        painter.rect_filled(rect, 9.0, pal.input);
        painter.rect_stroke(
            rect,
            9.0,
            Stroke::new(1.0 + f * 0.5, lerp_color(pal.border, pal.accent, f)),
            StrokeKind::Inside,
        );
        widgets::paint_icon_anim(painter, pos2(rect.left() + 18.0, rect.center().y), 13.0, Icon::Search, lerp_color(pal.text_faint, pal.accent, f), f, 0.0);
        // A field exactly one text row tall, centred on the icon's line, so the text and
        // placeholder share the icon's centre in every language and font.
        let font = FontId::proportional(14.0);
        let row_h = ui.fonts(|f| f.row_height(&font));
        // While searching: how many of this view's downloads match, before the clear button.
        let total = match self.filter {
            Filter::All => cache.counts.all,
            Filter::Active => cache.counts.active,
            Filter::Completed => cache.counts.done,
            Filter::Unfinished => cache.counts.unfinished,
            Filter::Category(c) => cache.counts.categories.get(&c).copied().unwrap_or(0),
            Filter::Queue(q) => cache.counts.queues.get(&q).copied().unwrap_or(0),
            Filter::Tag(t) => cache.counts.tags.iter().find(|(n, _)| crate::model::tag_id(n) == t).map_or(0, |x| x.1),
            Filter::View(_) => cache.counts.all,
        };
        let count = (!self.search.trim().is_empty())
            .then(|| painter.layout_no_wrap(trf("search.count", &[("n", &cache.visible.len()), ("total", &total)]), FontId::proportional(11.5), pal.text_faint));
        let count_w = count.as_ref().map_or(0.0, |g| g.size().x + 8.0);
        let (left, right) = (rect.left() + 32.0, rect.right() - 30.0 - count_w);
        let edit_rect = Rect::from_min_max(
            pos2(left, rect.center().y - row_h / 2.0),
            pos2(right, rect.center().y + row_h / 2.0),
        );
        if std::mem::take(&mut self.focus_search) {
            ui.ctx().memory_mut(|m| m.request_focus(id));
        }
        // In a narrow box the placeholder gets shorter ("Search"), or goes (the magnifier says
        // it), rather than being cut mid-word.
        let fits = |s: &str| ui.fonts(|f| f.layout_no_wrap(s.to_owned(), font.clone(), pal.text).size().x) <= edit_rect.width();
        let hint = [tr("search.hint"), tr("search.hint_short")].into_iter().find(|h| fits(h)).unwrap_or("");
        widgets::named(ui.put(
            edit_rect,
            TextEdit::singleline(&mut self.search)
                .id(id)
                .frame(false)
                .font(font)
                .margin(egui::Margin::ZERO)
                .hint_text(widgets::hint(pal, hint))
                .desired_width(edit_rect.width()),
        ), tr("search.hint"));
        if let Some(g) = count {
            // Fades in with the first letter typed.
            let a = anim::bool_anim(&ctx, id.with("count_a"), true, 14.0);
            let at = pos2(rect.right() - 30.0 - g.size().x, rect.center().y - g.size().y / 2.0);
            ui.painter().galley_with_override_text_color(at, g, fade(pal.text_faint, a));
        } else {
            anim::bool_anim(&ctx, id.with("count_a"), false, 100.0);
        }
        // Empty and not in use: a faint keycap says Ctrl+F gets you here.
        let cap = anim::bool_anim(&ctx, id.with("cap"), self.search.is_empty() && !focused, 12.0);
        if cap > 0.01 && rect.width() > 200.0 {
            let g = ui.painter().layout_no_wrap("Ctrl+F".into(), FontId::proportional(10.5), pal.text_faint);
            let kr = Rect::from_center_size(pos2(rect.right() - 12.0 - g.size().x / 2.0 - 5.0, rect.center().y), g.size() + vec2(10.0, 4.0));
            ui.painter().rect_stroke(kr, 4.0, Stroke::new(1.0f32, fade(pal.border, cap)), StrokeKind::Inside);
            ui.painter().galley_with_override_text_color(kr.center() - g.size() / 2.0, g, fade(pal.text_faint, cap));
        }
        let has = anim::bool_anim(&ctx, id.with("clear"), !self.search.is_empty(), 16.0);
        if has > 0.01 {
            let c = pos2(rect.right() - 17.0, rect.center().y);
            let r = Rect::from_center_size(c, vec2(22.0, 22.0));
            let resp = ui.interact(r, id.with("x"), Sense::click());
            let painter = ui.painter();
            if resp.hovered() {
                painter.rect_filled(r.shrink(1.0), 5.0, fade(pal.row_hover, has * 2.0));
            }
            paint_icon(painter, c, 14.0 * (0.6 + 0.4 * has), Icon::Close, fade(pal.text_dim, has));
            if resp.has_focus() {
                widgets::focus_ring(painter, r.shrink(1.0), 5.0, pal);
            }
            if resp.clicked() {
                self.search.clear();
            }
        }
    }

    /// The warp starfield behind the logo and wordmark: stars fly out of the logo as if flying
    /// forward, stretching into streaks further out. Speed sets how fast they fly and how long
    /// the streaks are; every active part (connection) of every running download adds stars.
    /// When the last download stops the field fades out and is cleared, so nothing is drawn
    /// (or animated) idle.
    fn brand_starfield(&mut self, ctx: &egui::Context, p: &egui::Painter, brand: Rect, logo: Rect, cache: &RowCache) {
        let running = cache.any_running;
        let fade_in = anim::bool_anim(ctx, Id::new("warp_on"), running, 3.0);
        if !running && fade_in <= 0.0 {
            self.stars.clear();
            return;
        }
        let parts: usize = cache
            .running_rows()
            .map(|r| r.rec.segments.iter().filter(|s| !s.is_done()).count().max(1))
            .sum();
        let target = if running { (24 + parts * 2).min(44) } else { 0 };
        // Warp factor from the total speed (smoothed): 0.4 at a trickle, 1 at full warp.
        let speed = anim::smooth_live(ctx, Id::new("warp_speed"), cache.total_speed as f32, 2.5);
        let warp = 0.4 + 0.6 * (1.0 - (-speed / (6.0 * 1024.0 * 1024.0)).exp());
        let mut sky = p.clone();
        sky.multiply_opacity(fade_in);
        widgets::warp_stars(ctx, &sky, brand, logo.center(), &mut self.stars, &mut self.star_seed, target, warp, logo.height());
    }

    /// The line under the wordmark, about one file: a download that just failed (for a few
    /// seconds), else the running download that will finish next, else the last one finished.
    /// Returns where its text ends (x).
    #[allow(clippy::too_many_arguments)]
    fn brand_status(&mut self, ctx: &egui::Context, p: &egui::Painter, at: egui::Pos2, max_w: f32, pal: &Palette, cache: &RowCache, now: f64) -> f32 {
        // (kind, text, colour, target): kind 0 failed, 1 downloading, 2 last finished, 3 ready.
        let fail = self.brand_fail.clone().filter(|f| now < f.2);
        if fail.is_none() {
            self.brand_fail = None;
        }
        let (kind, text, col, target) = if let Some((id, name, until)) = fail {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64((until - now).max(0.05)));
            (0u8, trf("brand.failed", &[("name", &name)]), pal.danger, Some((id, false)))
        } else if cache.any_running {
            // The one that will finish first (by time left), and how many others run.
            let running: Vec<&RowData> = cache.running_rows().collect();
            let first = running
                .iter()
                .min_by(|a, b| a.eta().unwrap_or(f64::MAX).partial_cmp(&b.eta().unwrap_or(f64::MAX)).unwrap_or(std::cmp::Ordering::Equal))
                .copied();
            match first {
                Some(r) => {
                    // The name gets whatever room the rest of the line leaves.
                    let rest = if running.len() > 1 { trf("brand.more", &[("name", &""), ("n", &(running.len() - 1))]) } else { " · 100%".to_string() };
                    let rest_w = p.layout_no_wrap(rest, egui::FontId::proportional(12.0), pal.text).size().x;
                    let name = widgets::elide_middle(p, &r.rec.file_name, 12.0, (max_w - rest_w - 2.0).max(40.0));
                    let text = if running.len() > 1 {
                        trf("brand.more", &[("name", &name), ("n", &(running.len() - 1))])
                    } else {
                        match r.progress() {
                            Some(f) => format!("{name} · {:.0}%", anim::smooth_live(ctx, Id::new(("brand_pct", r.id)), f * 100.0, 5.0).floor()),
                            None => name,
                        }
                    };
                    (1, text, pal.text_dim, Some((r.id, false)))
                }
                None => (3, tr("brand.ready").to_string(), pal.text_dim, None),
            }
        } else {
            // The last finished one, looked up only when the list changes.
            let rev = cache.rev();
            if self.brand_last.is_none_or(|(r, _)| r != rev) {
                let last = cache
                    .rows
                    .iter()
                    .filter(|r| r.rec.status == Status::Completed)
                    .max_by_key(|r| r.rec.completed_at.unwrap_or(0))
                    .map(|r| r.id);
                self.brand_last = Some((rev, last));
            }
            match self.brand_last.and_then(|(_, id)| id).and_then(|id| cache.row(id)) {
                Some(r) => {
                    let ago = relative_time(r.rec.completed_at.unwrap_or(0));
                    let rest = trf("brand.last", &[("name", &""), ("ago", &ago)]);
                    let rest_w = p.layout_no_wrap(rest, egui::FontId::proportional(12.0), pal.text).size().x;
                    let name = widgets::elide_middle(p, &r.rec.file_name, 12.0, (max_w - rest_w - 2.0).max(40.0));
                    // The "ago" moves on once a minute.
                    ctx.request_repaint_after(std::time::Duration::from_secs(30));
                    (2, trf("brand.last", &[("name", &name), ("ago", &ago)]), pal.text_dim, Some((r.id, true)))
                }
                None => (3, tr("brand.ready").to_string(), pal.text_dim, None),
            }
        };
        self.brand_target = target;
        // A short cross-fade when what it's about changes.
        let key = Id::new("brand_line_kind");
        let (last_kind, changed) = ctx.data(|d| d.get_temp::<(u8, f64)>(key)).unwrap_or((kind, f64::NEG_INFINITY));
        if last_kind != kind {
            ctx.data_mut(|d| d.insert_temp(key, (kind, now)));
        }
        let a = if last_kind != kind { 0.0 } else { anim::progress(now, changed, 0.25) };
        if a < 1.0 {
            anim::request_frame(ctx);
        }
        widgets::paint_text(p, at, Align2::LEFT_CENTER, &text, 12.0, fade(col, a.max(0.05)), max_w).right()
    }

    /// Starts a Cycle Rush, or extends a running one (up to 8 s from now).
    fn start_rush(&mut self, now: f64) {
        self.rush = Some(match self.rush {
            Some((start, end)) if now < end => (start, (end + 2.0).min(now + 8.0)),
            _ => (now, now + 4.0),
        });
    }

    /// The current Cycle Rush tint, if one is running: a slow flow of the brand colours.
    fn rush_tint(&mut self, now: f64) -> Option<widgets::RushTint> {
        let (start, end) = self.rush?;
        if now >= end {
            self.rush = None;
            return None;
        }
        if !anim::enabled() {
            // Reduce motion: a still shift to the other end of the palette, no flowing.
            return Some(widgets::RushTint { phase: 0.5, amount: 1.0 });
        }
        let t = (now - start) as f32;
        let left = (end - now) as f32;
        let fade = ((t / 0.6).min(1.0) * (left / 1.0).min(1.0)).clamp(0.0, 1.0);
        let amount = fade * fade * (3.0 - 2.0 * fade);
        // About a third of a pass per second: violet -> cyan takes ~3 s.
        Some(widgets::RushTint { phase: t * 0.32, amount })
    }

    fn window_controls(&mut self, ui: &mut Ui, pal: &Palette, maximized: bool) {
        let ctx = ui.ctx().clone();
        let h = ui.available_height();
        let buttons = [
            ("close", Icon::Close, tr("win.close")),
            (
                "max",
                if maximized { Icon::Restore } else { Icon::Maximize },
                if maximized { tr("win.restore") } else { tr("win.maximize") },
            ),
            ("min", Icon::Minimize, tr("win.minimize")),
        ];
        let spacing = ui.spacing().item_spacing.x;
        ui.spacing_mut().item_spacing.x = 0.0;
        for (key, icon, tip) in buttons {
            let (_, rect) = ui.allocate_space(vec2(46.0, h));
            let id = Id::new(("winctl", key));
            let resp = ui.interact(rect, id, Sense::click());
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, tip));
            let hover = anim::bool_anim(&ctx, id.with("h"), resp.hovered(), 20.0);
            let press = anim::bool_anim(&ctx, id.with("p"), resp.is_pointer_button_down_on(), 30.0);
            let painter = ui.painter();
            let is_close = key == "close";
            let bg = if is_close {
                fade(CLOSE_RED, hover * mix(1.0, 0.8, press))
            } else {
                fade(lerp_color(pal.row_hover, pal.text, 0.06), hover * 1.6 + press * 0.6)
            };
            if hover > 0.001 {
                painter.rect_filled(rect, 0.0, bg);
            }
            let col = if is_close { lerp_color(pal.text_dim, Color32::WHITE, hover) } else { lerp_color(pal.text_dim, pal.text, hover) };
            // Windows 11 caption glyphs are 10 px (paint_icon's size is twice the glyph extent),
            // centred on a pixel boundary so the 1 px strokes land on whole pixels.
            let ppp = ctx.pixels_per_point();
            let snap = |v: f32| ((v * ppp).floor() + 0.5) / ppp;
            let center = egui::pos2(snap(rect.center().x), snap(rect.center().y));
            widgets::paint_icon_anim(painter, center, 20.0, icon, col, hover, 0.0);
            if resp.has_focus() {
                widgets::focus_ring(painter, rect.shrink(4.0), 4.0, pal);
            }
            if resp.on_hover_text(tip).clicked() {
                match key {
                    "close" => ctx.send_viewport_cmd(ViewportCommand::Close),
                    "max" => ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized)),
                    _ => ctx.send_viewport_cmd(ViewportCommand::Minimized(true)),
                }
            }
        }
        ui.spacing_mut().item_spacing.x = spacing;
    }

    /// Compact mode only: a thin border and resize edges, since the OS frame is gone.
    pub(crate) fn window_frame(&mut self, ctx: &Context, pal: &Palette) {
        if self.dwm_round && self.dwm_border != Some(pal.border) {
            // Windows 11 draws the border along the rounded edge; give it the theme's colour.
            crate::win32::set_border_color(pal.border.r(), pal.border.g(), pal.border.b());
            self.dwm_border = Some(pal.border);
        }
        let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        if maximized {
            return;
        }
        let screen = ctx.screen_rect();
        if !self.dwm_round {
            // No rounded corners (Windows 10): draw a square border ourselves.
            ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("window_border")))
                .rect_stroke(screen, 0.0, Stroke::new(1.0f32, pal.border), StrokeKind::Inside);
        }

        let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) else { return };
        let m = 6.0;
        let (l, r, t, b) = (
            pos.x <= screen.left() + m,
            pos.x >= screen.right() - m,
            pos.y <= screen.top() + m,
            pos.y >= screen.bottom() - m,
        );
        let dir = match (l, r, t, b) {
            (true, _, true, _) => ResizeDirection::NorthWest,
            (_, true, true, _) => ResizeDirection::NorthEast,
            (true, _, _, true) => ResizeDirection::SouthWest,
            (_, true, _, true) => ResizeDirection::SouthEast,
            (true, ..) => ResizeDirection::West,
            (_, true, ..) => ResizeDirection::East,
            (_, _, true, _) => ResizeDirection::North,
            (_, _, _, true) => ResizeDirection::South,
            _ => return,
        };
        ctx.set_cursor_icon(match dir {
            ResizeDirection::North | ResizeDirection::South => CursorIcon::ResizeVertical,
            ResizeDirection::East | ResizeDirection::West => CursorIcon::ResizeHorizontal,
            ResizeDirection::NorthWest | ResizeDirection::SouthEast => CursorIcon::ResizeNwSe,
            ResizeDirection::NorthEast | ResizeDirection::SouthWest => CursorIcon::ResizeNeSw,
        });
        if ctx.input(|i| i.pointer.primary_pressed()) {
            ctx.send_viewport_cmd(ViewportCommand::BeginResize(dir));
        }
    }

    pub(crate) fn status_bar(&mut self, ui: &mut Ui, pal: &Palette, cache: &RowCache, now: f64) {
        let ctx = ui.ctx().clone();
        let rect = ui.max_rect();
        ui.allocate_rect(rect, Sense::hover());
        let painter = ui.painter().clone();
        let font = FontId::proportional(12.0);
        let text_h = ctx.fonts(|f| f.row_height(&font));
        // Everything sits on one baseline: one text size, with the arrow, separators and dots
        // drawn at the text's optical middle.
        let top = (rect.center().y - text_h / 2.0).round();
        let mid = top + text_h * 0.55;
        let narrow = self.nav_narrow > 0.5;
        let c = &cache.counts;
        let (active, waiting, done) = (c.active, c.waiting, c.done);
        let lit = anim::bool_anim(&ctx, Id::new("sb_lit"), active > 0, 8.0);

        // Overall progress of the running downloads (with known sizes) and what's left in total.
        let (mut got, mut size, mut remaining) = (0u64, 0u64, 0u64);
        for r in &cache.rows {
            if r.rec.status == Status::Completed {
                continue;
            }
            if let Some(t) = r.rec.total_size.filter(|t| *t > 0) {
                remaining += t.saturating_sub(r.downloaded);
                if r.running {
                    got += r.downloaded.min(t);
                    size += t;
                }
            }
        }
        // A thin line along the top edge: all running downloads together, in the brand gradient.
        if size > 0 && lit > 0.01 {
            let f = anim::smooth_live(&ctx, Id::new("sb_progress"), got as f32 / size as f32, 4.0);
            let full = ctx.screen_rect().x_range();
            let line = Rect::from_min_max(pos2(full.min, rect.top() - 0.5), pos2(full.min + (full.max - full.min) * f, rect.top() + 1.5));
            widgets::paint_brand_gradient(&painter, line, lit);
        }

        // A clickable piece of the bar: highlight on hover (painted under its text), pointer,
        // tooltip.
        let hit = |ui: &mut Ui, key: &str, r: Rect, tip: &str| -> egui::Response {
            let area = r.expand2(vec2(6.0, 4.0));
            let resp = ui.interact(area, Id::new(("sb", key)), Sense::click());
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, tip));
            let h = anim::bool_anim(ui.ctx(), Id::new(("sb_h", key)), resp.hovered(), 18.0);
            if h > 0.01 {
                ui.painter().rect_filled(area, 6.0, fade(pal.row_hover, h * 1.8));
            }
            resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tip)
        };
        let galley = |text: String, col: Color32| painter.layout_no_wrap(text, font.clone(), col);
        let s = self.settings.clone();

        // ---- Right side first (it decides how much room the left has), right to left.
        let mut rx = rect.right();
        let mut right_start: f32;
        // Integration: dot and text (dot only in narrow windows); click for settings or retry.
        {
            let (col, text, pulse, failed) = match self.engine.integration_state() {
                IntegrationState::Listening(p) => (pal.success, trf("sb.int_on", &[("port", &p)]), true, false),
                IntegrationState::Starting => (pal.warning, tr("sb.int_starting").to_string(), true, false),
                IntegrationState::Disabled => (pal.text_faint, tr("sb.int_off").to_string(), false, false),
                IntegrationState::Failed(e) => (pal.danger, trf("sb.int_error", &[("error", &e)]), false, true),
            };
            let tip = match self.engine.integration_state() {
                IntegrationState::Listening(p) => {
                    let ext = if self.engine.extension_seen() { tr("sb.ext_seen") } else { tr("sb.ext_not_seen") };
                    trf("sb.int_tip", &[("port", &p), ("ext", &ext)])
                }
                IntegrationState::Failed(_) => tr("sb.int_retry_tip").to_string(),
                _ => tr("sb.int_settings_tip").to_string(),
            };
            let g = galley(text, pal.text_dim);
            let w = if narrow { 8.0 } else { g.size().x + 13.0 };
            let r = Rect::from_min_max(pos2(rx - w, top), pos2(rx, top + text_h));
            if hit(ui, "int", r, &tip).clicked() {
                if failed {
                    self.engine.retry_integration();
                } else {
                    self.actions.push(Action::OpenSettingsTab(3));
                }
            }
            let dc = pos2(r.left() + 4.0, mid);
            if !narrow {
                painter.galley(pos2(r.left() + 13.0, top), g, pal.text_dim);
            }
            // The ring pulses only while downloads keep the app redrawing anyway.
            if pulse && cache.any_running && anim::enabled() {
                let p = ((now * 0.8) % 1.0) as f32;
                widgets::dot(&painter, dc, 3.5 + 5.0 * p, fade(col, 0.4 * (1.0 - p)));
            }
            widgets::dot(&painter, dc, 3.5, col);
            rx = r.left() - 18.0;
            right_start = r.left();
        }
        // Free space on the download folder's drive (read every 10 s); amber when the
        // remaining downloads wouldn't fit.
        if now - self.disk_free.0 > 10.0 {
            self.disk_free = (now, crate::win32::disk_free(&s.download_dir));
        }
        let low = self.disk_free.1.is_some_and(|free| remaining > free);
        let disk_text = match (self.disk_free.1, narrow) {
            (Some(free), false) => Some(trf("sb.disk", &[("size", &util::format_size(free))])),
            _ => None,
        };
        if let Some((text, a)) = self.sb_fade(&ctx, "disk", disk_text) {
            let col = fade(if low { pal.warning } else { pal.text_faint }, a);
            let g = galley(text, col);
            let x0 = anim::smooth(&ctx, Id::new("sb_x_disk"), rx - g.size().x, 14.0);
            let r = Rect::from_min_size(pos2(x0, top), g.size());
            let tip = if low { trf("sb.disk_low_tip", &[("size", &util::format_size(remaining))]) } else { tr("sb.disk_tip").to_string() };
            if hit(ui, "disk", r, &tip).clicked() {
                let _ = open::that(&s.download_dir);
            }
            painter.galley(r.min, g, col);
            rx = r.left() - 18.0;
            right_start = r.left();
        }
        // Next scheduled queue start.
        let next_text = match (next_queue_start(&self.queues), narrow) {
            (Some((name, when)), false) => {
                let today = chrono::Local::now().date_naive();
                let time = when.format("%H:%M").to_string();
                let when_text = if when.date() == today {
                    time
                } else if when.date() == today.succ_opt().unwrap_or(today) {
                    trf("sb.tomorrow", &[("time", &time)])
                } else {
                    when.format("%a %H:%M").to_string()
                };
                Some(trf("sb.next", &[("name", &name), ("when", &when_text)]))
            }
            _ => None,
        };
        if let Some((text, a)) = self.sb_fade(&ctx, "next", next_text) {
            let g = galley(text, fade(pal.text_faint, a));
            let x0 = anim::smooth(&ctx, Id::new("sb_x_next"), rx - g.size().x, 14.0);
            let r = Rect::from_min_size(pos2(x0, top), g.size());
            if r.left() > rect.left() + 360.0 {
                if hit(ui, "next", r, tr("sb.next_tip")).clicked() {
                    self.actions.push(Action::OpenQueues);
                }
                painter.galley(r.min, g, pal.text_faint);
                rx = r.left() - 18.0;
                right_start = r.left();
            }
        }
        // Failed downloads waiting for their automatic retry (click: the unfinished ones).
        let retry_text = (cache.counts.retrying > 0).then(|| trf("sb.retrying", &[("n", &cache.counts.retrying)]));
        if let Some((text, a)) = self.sb_fade(&ctx, "retry", retry_text) {
            let g = galley(text, fade(pal.warning, a));
            let x0 = anim::smooth(&ctx, Id::new("sb_x_retry"), rx - g.size().x, 14.0);
            let r = Rect::from_min_size(pos2(x0, top), g.size());
            if r.left() > rect.left() + 360.0 {
                if hit(ui, "retry", r, tr("sb.retrying_tip")).clicked() {
                    self.filter = Filter::Unfinished;
                }
                painter.galley(r.min, g, pal.warning);
                rx = r.left() - 18.0;
                right_start = r.left();
            }
        }
        // Failed downloads: one click tries them all again.
        let failed_text = (cache.counts.failed > 0).then(|| trf("sb.retry_failed", &[("n", &cache.counts.failed)]));
        if let Some((text, a)) = self.sb_fade(&ctx, "failed", failed_text) {
            let g = galley(text, fade(pal.danger, a));
            let x0 = anim::smooth(&ctx, Id::new("sb_x_failed"), rx - g.size().x, 14.0);
            let r = Rect::from_min_size(pos2(x0, top), g.size());
            if r.left() > rect.left() + 360.0 {
                if hit(ui, "failed", r, tr("sb.retry_failed_tip")).clicked() {
                    self.engine.retry_failed();
                }
                painter.galley(r.min, g, pal.danger);
                rx = r.left() - 18.0;
                right_start = r.left();
            }
        }
        // Metered connection / battery / full screen in effect: "Paused: on battery" (click:
        // the settings).
        let policy = self.engine.restriction();
        let policy_text = {
            use crate::engine::Reason;
            use crate::model::PowerAction;
            let key = match (policy.action, policy.why) {
                (PowerAction::Continue, _) => None,
                (PowerAction::SlowDown, Reason::Metered) => Some("sb.policy_slow_metered"),
                (PowerAction::SlowDown, Reason::Battery) => Some("sb.policy_slow_battery"),
                (PowerAction::SlowDown, Reason::FullScreen) => Some("sb.policy_slow_fullscreen"),
                (PowerAction::Pause, Reason::Metered) => Some("sb.policy_pause_metered"),
                (PowerAction::Pause, Reason::Battery) => Some("sb.policy_pause_battery"),
                (PowerAction::Pause, Reason::FullScreen) => Some("sb.policy_pause_fullscreen"),
            };
            key.map(|k| tr(k).to_string())
        };
        if let Some((text, a)) = self.sb_fade(&ctx, "policy", policy_text) {
            let g = galley(text, fade(pal.warning, a));
            let x0 = anim::smooth(&ctx, Id::new("sb_x_policy"), rx - g.size().x, 14.0);
            let r = Rect::from_min_size(pos2(x0, top), g.size());
            if hit(ui, "policy", r, tr("sb.policy_tip")).clicked() {
                self.actions.push(Action::OpenSettingsTab(0));
            }
            painter.galley(r.min, g, pal.warning);
            rx = r.left() - 18.0;
            right_start = r.left();
        }
        // "Then: shut down" while that's armed in the tray menu; click to cancel.
        let after = super::tray::after_done();
        let after_text = (after != 0).then(|| format!("{}  ✕", if after == 2 { tr("sb.after_shutdown") } else { tr("sb.after_sleep") }));
        if let Some((text, a)) = self.sb_fade(&ctx, "after", after_text) {
            let g = galley(text, fade(pal.warning, a));
            let x0 = anim::smooth(&ctx, Id::new("sb_x_after"), rx - g.size().x, 14.0);
            let r = Rect::from_min_size(pos2(x0, top), g.size());
            if hit(ui, "after", r, tr("sb.after_tip")).clicked() {
                super::tray::set_after_done(0);
            }
            painter.rect_filled(r.expand2(vec2(6.0, 3.0)), 6.0, fade(pal.warning, 0.14 * a));
            painter.galley(r.min, g, pal.warning);
            right_start = r.left();
        }

        // ---- Left side.
        let mut x = rect.left();
        // Speed (click: speed limit menu).
        let shown = anim::smooth_live(&ctx, Id::new("total_speed"), cache.total_speed as f32, 4.0);
        let speed = galley(util::format_speed(shown as f64), pal.text);
        // Live pacing: the width changes with the digits for as long as downloads run, and a
        // transition-paced animation here kept the whole window at the display's refresh rate.
        let speed_w = anim::smooth_live(&ctx, Id::new("sb_speed_w"), speed.size().x, 12.0);
        let speed_r = Rect::from_min_size(pos2(x, top), vec2(15.0 + speed_w, text_h));
        let popup_id = Id::new("sb_limit_popup");
        let speed_resp = hit(ui, "speed", speed_r, tr("sb.speed_tip"));
        if speed_resp.clicked() {
            ui.memory_mut(|m| m.toggle_popup(popup_id));
        }
        let arrow = lerp_color(pal.text_faint, pal.accent, lit);
        let stroke = Stroke::new(1.5f32, arrow);
        let ax = x + 4.5;
        painter.line_segment([pos2(ax, mid - 5.0), pos2(ax, mid + 3.5)], stroke);
        painter.add(egui::Shape::line(vec![pos2(ax - 3.5, mid), pos2(ax, mid + 3.8), pos2(ax + 3.5, mid)], stroke));
        painter.galley(pos2(x + 15.0, top), speed, pal.text);
        x += 15.0 + speed_w;
        // A new best total speed (held for 2 s, above 1 MB/s): "New best" glints by the speed.
        let total = cache.total_speed;
        if total > self.best_speed.max(1024.0 * 1024.0) {
            let since = *self.record_since.get_or_insert(now);
            if now - since >= 2.0 {
                let first = self.settings.best_speed > 0.0;
                self.best_speed = total;
                // Once a minute at most, and not for the very first measurement ever.
                if first && self.record_shown.is_none_or(|(at, _)| now - at > 60.0) {
                    self.record_shown = Some((now, total));
                }
            }
        } else {
            self.record_since = None;
            if self.settings.best_speed == 0.0 && total > 1024.0 * 1024.0 {
                self.best_speed = self.best_speed.max(total);
            }
        }
        let record_text = self
            .record_shown
            .filter(|(at, _)| now - at < 5.0)
            .map(|(_, sp)| trf("sb.new_best", &[("speed", &util::format_speed(sp))]));
        if let Some((text, a)) = self.sb_fade(&ctx, "record", record_text) {
            x += 10.0 * a;
            let g = galley(text, fade(pal.success, a));
            let r = Rect::from_min_size(pos2(x, top), g.size());
            let pill = r.expand2(vec2(6.0, 3.0));
            painter.rect_filled(pill, 6.0, fade(pal.success, 0.14 * a));
            // One glint sweeps across it.
            if let Some((at, _)) = self.record_shown {
                let gt = anim::progress(now, at, 0.9);
                if gt < 1.0 {
                    let gx = pill.left() + (pill.width() + 24.0) * gt - 12.0;
                    let glint = Rect::from_min_max(pos2(gx - 10.0, pill.top()), pos2(gx + 10.0, pill.bottom())).intersect(pill);
                    painter.rect_filled(glint, 4.0, fade(egui::Color32::WHITE, 0.18 * a * (1.0 - gt)));
                    ctx.request_repaint();
                }
            }
            let w = g.size().x;
            painter.galley(r.min, g, pal.success);
            x += w * a;
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
        }
        // The limit, when one is on (click: the same menu).
        // The timed limit, while it applies and is the lower one, says until when.
        let limit_text = match self.engine.timed_limit_now() {
            Some((kbps, h, m)) => Some(trf(
                "sb.limit_until",
                &[("speed", &util::format_speed(kbps as f64 * 1024.0)), ("time", &format!("{h:02}:{m:02}"))],
            )),
            None => (s.speed_limit_enabled && s.speed_limit_kbps > 0)
                .then(|| trf("sb.limit", &[("speed", &util::format_speed(s.speed_limit_kbps as f64 * 1024.0))])),
        };
        if let Some((text, a)) = self.sb_fade(&ctx, "limit", limit_text) {
            x += 10.0 * a;
            let g = galley(text, fade(pal.accent_text, a));
            let r = Rect::from_min_size(pos2(x, top), g.size());
            if hit(ui, "limit", r, tr("sb.speed_tip")).clicked() {
                ui.memory_mut(|m| m.toggle_popup(popup_id));
            }
            painter.rect_filled(r.expand2(vec2(6.0, 3.0)), 6.0, fade(pal.accent_soft, a));
            let w = g.size().x;
            painter.galley(r.min, g, pal.accent_text);
            // The counts after it slide over as it fades in or out.
            x += w * a;
        }
        // A queue's own limit, while some of its downloads run: "Night downloads: 512 KB/s".
        let limited: Vec<&crate::model::Queue> = self
            .queues
            .iter()
            .filter(|q| q.speed_limit_kbps > 0 && cache.rows.iter().any(|r| r.running && r.rec.queue_id == Some(q.id)))
            .collect();
        let queue_text = match limited.as_slice() {
            [] => None,
            [q] => Some(trf("sb.queue_limit", &[("name", &q.display_name()), ("speed", &util::format_speed(q.speed_limit_kbps as f64 * 1024.0))])),
            many => Some(trf("sb.queue_limits", &[("n", &many.len())])),
        };
        if let Some((text, a)) = self.sb_fade(&ctx, "qlimit", queue_text) {
            x += 10.0 * a;
            let g = galley(text, fade(pal.accent_text, a));
            let r = Rect::from_min_size(pos2(x, top), g.size());
            if hit(ui, "qlimit", r, tr("sb.queue_limit_tip")).clicked() {
                self.actions.push(Action::OpenQueues);
            }
            painter.rect_filled(r.expand2(vec2(6.0, 3.0)), 6.0, fade(pal.accent_soft, a));
            let w = g.size().x;
            painter.galley(r.min, g, pal.accent_text);
            x += w * a;
        }
        #[allow(deprecated)]
        egui::popup_above_or_below_widget(ui, popup_id, &speed_resp, egui::AboveOrBelow::Above, egui::PopupCloseBehavior::CloseOnClickOutside, |ui| {
            ui.set_min_width(190.0);
            ui.label(egui::RichText::new(tr("sb.limit_title")).size(12.0).color(pal.text_dim));
            let current = s.speed_limit_enabled.then_some(s.speed_limit_kbps);
            let presets: [(Option<u64>, String); 5] = [
                (None, tr("sb.limit_off").to_string()),
                (Some(1024), "1 MB/s".into()),
                (Some(5 * 1024), "5 MB/s".into()),
                (Some(10 * 1024), "10 MB/s".into()),
                (Some(25 * 1024), "25 MB/s".into()),
            ];
            let mut pick: Option<Option<u64>> = None;
            for (v, label) in presets {
                if ui.selectable_label(current == v, label).clicked() {
                    pick = Some(v);
                }
            }
            ui.separator();
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(tr("sb.limit_custom")).size(12.0).color(pal.text_dim));
                let mut mbps = s.speed_limit_kbps as f64 / 1024.0;
                if widgets::named(ui.add(egui::DragValue::new(&mut mbps).range(0.1..=1000.0).speed(0.1).max_decimals(1)), tr("sb.limit_custom")).changed() {
                    pick = Some(Some((mbps * 1024.0).round().max(1.0) as u64));
                }
            });
            if let Some(v) = pick {
                let mut ns = self.settings.clone();
                ns.speed_limit_enabled = v.is_some();
                if let Some(k) = v {
                    ns.speed_limit_kbps = k;
                }
                self.engine.update_settings(ns.clone());
                self.settings = ns;
            }
        });

        // Counts: each opens its view; numbers roll when they change. Narrow: icons only.
        let sep = |x: f32| {
            painter.galley(pos2(x, top), galley("·".into(), pal.text_faint), pal.text_faint);
            x + 14.0
        };
        x = sep(x + 8.0);
        let counts = [
            ("active", active, "sb.active", "↓", "sb.show_active", Filter::Active),
            ("queued", waiting, "sb.queued", "⏸", "sb.show_queued", Filter::Unfinished),
            ("done", done, "sb.done", "✓", "sb.show_done", Filter::Completed),
        ];
        for (i, (key, n, label, icon, tip, filter)) in counts.into_iter().enumerate() {
            let text = if narrow { format!("{icon}{n}") } else { trf(label, &[("n", &n)]) };
            let w = painter.layout_no_wrap(text.clone(), font.clone(), pal.text_dim).size().x;
            let r = Rect::from_min_size(pos2(x, top), vec2(w, text_h));
            if hit(ui, key, r, tr(tip)).clicked() {
                self.filter = filter;
                self.search.clear();
            }
            let w = widgets::rolling_text(&painter, &ctx, Id::new(("sb_count", key)), pos2(x, top), &text, font.clone(), pal.text_dim);
            x += w;
            if i < 2 {
                x = if narrow { x + 12.0 } else { sep(x + 6.0) };
            }
        }
        // Time left for everything running, at the current speed (if there's room).
        let eta_text = (!narrow && active > 0 && size > got && cache.total_speed > 1.0).then(|| {
            let secs = (size - got) as f64 / cache.total_speed;
            format!("·  {}", trf("sb.left", &[("time", &util::format_eta(secs))]))
        });
        if let Some((text, a)) = self.sb_fade(&ctx, "eta", eta_text) {
            let g = galley(text, fade(pal.text_faint, a));
            if x + 10.0 + g.size().x < right_start - 16.0 {
                painter.galley(pos2(x + 10.0, top), g, pal.text_faint);
            }
        }
    }
}

/// The primary "Add" pill: plus icon and label, with hover and press feedback.
/// The queue button: its icon and, with room, the queue's name ("▶ Main queue").
/// `appear` (0..1) scales its width while it fades in or out.
#[allow(clippy::too_many_arguments)]
fn queue_chip(ui: &mut Ui, pal: &Palette, id: Id, icon: Icon, label: Option<&str>, tip: &str, on: bool, appear: f32) -> egui::Response {
    let font = FontId::proportional(13.0);
    let text_w = label.map_or(0.0, |l| ui.painter().layout_no_wrap(l.to_owned(), font.clone(), pal.text).size().x.min(170.0));
    let w = anim::smooth(ui.ctx(), id.with("w"), if label.is_some() { 34.0 + text_w + 12.0 } else { 34.0 }, 14.0) * appear;
    let (_, rect) = ui.allocate_space(vec2(w, 34.0));
    let resp = ui.interact(rect, id, Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, tip));
    let ctx = ui.ctx();
    let hover = anim::bool_anim(ctx, id.with("h"), resp.hovered(), 18.0);
    let onf = anim::bool_anim(ctx, id.with("on"), on, 12.0);
    let painter = ui.painter();
    let bg = lerp_color(fade(pal.row_hover, hover * 1.6), pal.accent_soft, onf);
    painter.rect_filled(rect, 10.0, bg);
    if resp.has_focus() {
        widgets::focus_ring(painter, rect, 10.0, pal);
    }
    let col = lerp_color(lerp_color(pal.text_dim, pal.text, hover), pal.accent, onf);
    widgets::paint_icon_anim(painter, pos2(rect.left() + 17.0, rect.center().y), 16.0, icon, col, hover, onf);
    if let Some(l) = label {
        let room = rect.width() - 34.0 - 8.0;
        if room > 8.0 {
            let clip = painter.with_clip_rect(rect.shrink(2.0));
            widgets::paint_text(&clip, pos2(rect.left() + 32.0, rect.center().y), Align2::LEFT_CENTER, l, 13.0, col, room);
        }
    }
    resp.on_hover_text(tip).on_hover_cursor(CursorIcon::PointingHand)
}

fn add_button(ui: &mut Ui, pal: &Palette) -> egui::Response {
    let label = tr("tb.add");
    let font = FontId::proportional(14.0);
    let text_w = ui.painter().layout_no_wrap(label.to_owned(), font.clone(), pal.on_accent).size().x;
    let (_, rect) = ui.allocate_space(vec2(text_w + 46.0, 34.0));
    let id = Id::new("tb_add");
    let resp = ui.interact(rect, id, Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    let ctx = ui.ctx();
    let hover = anim::bool_anim(ctx, id.with("h"), resp.hovered(), 16.0);
    let press = anim::bool_anim(ctx, id.with("p"), resp.is_pointer_button_down_on(), 30.0);
    let r = rect.shrink(press * 1.5);
    let painter = ui.painter();
    painter.rect_filled(r, 10.0, lerp_color(pal.accent_fill, pal.accent_fill_hover(), hover));
    if resp.has_focus() {
        widgets::focus_ring(painter, r, 10.0, pal);
    }
    // The plus turns a quarter on hover.
    let c = pos2(r.left() + 17.0, r.center().y);
    let angle = hover * std::f32::consts::FRAC_PI_2;
    let (s, co) = angle.sin_cos();
    let rot = |x: f32, y: f32| c + vec2(x * co - y * s, x * s + y * co);
    let st = Stroke::new(2.0f32, pal.on_accent);
    painter.line_segment([rot(-5.5, 0.0), rot(5.5, 0.0)], st);
    painter.line_segment([rot(0.0, -5.5), rot(0.0, 5.5)], st);
    painter.text(pos2(r.left() + 31.0, r.center().y), Align2::LEFT_CENTER, label, font, pal.on_accent);
    resp.on_hover_text(tr("tb.add_tip")).on_hover_cursor(CursorIcon::PointingHand)
}

/// The next scheduled queue start in the coming week: (queue name, when).
fn next_queue_start(queues: &[crate::model::Queue]) -> Option<(String, chrono::NaiveDateTime)> {
    use chrono::Datelike;
    let now = chrono::Local::now().naive_local();
    queues
        .iter()
        .filter(|q| q.schedule.enabled && !q.active && q.schedule.days.iter().any(|d| *d))
        .filter_map(|q| {
            (0..8)
                .find_map(|d| {
                    let day = now.date() + chrono::Duration::days(d);
                    if !q.schedule.days[day.weekday().num_days_from_monday() as usize] {
                        return None;
                    }
                    let t = day.and_hms_opt(q.schedule.start_h as u32, q.schedule.start_m as u32, 0)?;
                    (t > now).then_some(t)
                })
                .map(|t| (q.display_name().to_string(), t))
        })
        .min_by_key(|(_, t)| *t)
}

impl App {
    /// A status bar item that fades in and out. It remembers its last text, so it can still fade
    /// out after it's gone. Returns the text and its opacity while it's visible at all.
    fn sb_fade(&mut self, ctx: &egui::Context, key: &'static str, text: Option<String>) -> Option<(String, f32)> {
        let a = anim::bool_anim(ctx, Id::new(("sb_fade", key)), text.is_some(), 10.0);
        if let Some(t) = text {
            self.sb_texts.insert(key, t);
        }
        if a < 0.01 {
            return None;
        }
        self.sb_texts.get(key).map(|t| (t.clone(), a))
    }
}

/// "just now", "5 min ago", "3 h ago", "2 d ago" or the date, for a unix time.
pub(super) fn relative_time(t: i64) -> String {
    let secs = (util::now_unix() - t).max(0);
    match secs {
        0..=59 => tr("brand.ago_now").to_string(),
        60..=3599 => trf("brand.ago_min", &[("n", &(secs / 60))]),
        3600..=86_399 => trf("brand.ago_h", &[("n", &(secs / 3600))]),
        86_400..=604_799 => trf("brand.ago_d", &[("n", &(secs / 86_400))]),
        _ => chrono::DateTime::from_timestamp(t, 0)
            .map(|d| d.with_timezone(&chrono::Local).format("%b %-d").to_string())
            .unwrap_or_default(),
    }
}

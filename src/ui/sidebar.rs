use super::anim::{self, fade, lerp_color};
use super::trail::{self, Stop};
use super::app::{Action, App, Filter, RowCache};
use super::theme::Palette;
use super::widgets::{self, paint_text, Icon};
use crate::i18n::{tr, trf};
use crate::util;
use crate::model::{NAV_CATEGORIES, NAV_QUEUES, NAV_TAGS, NAV_VIEWS};
use crate::model::Category;
use egui::{pos2, vec2, Align2, Color32, FontId, Id, Rect, ScrollArea, Sense, Shape, Ui, Vec2};

const ITEM_H: f32 = 30.0;
/// The usage card's height (with its margins): full, and as a one-line strip.
const USAGE_FULL_H: f32 = 64.0;
/// The one-line strip is as tall as the status bar, so their top lines meet.
const USAGE_SMALL_H: f32 = 30.0;

struct NavItem<'a> {
    filter: Filter,
    icon: Icon,
    label: &'a str,
    count: usize,
    live: bool,
    /// Hidden items fold away smoothly instead of popping out of the list.
    visible: bool,
    /// Shown on hover (e.g. a queue's speed limit).
    tip: Option<String>,
    /// Overall progress (0..1) drawn as a ring around the icon (Downloading, while running).
    ring: Option<f32>,
    /// A second, smaller line under the label (a queue's state).
    sub: Option<String>,
    /// A queue's start/stop button, shown on hover: (queue id, running). None when starting
    /// it would do nothing.
    queue_toggle: Option<(u64, bool)>,
}

/// The drawn icon for a category, in the sidebar and on a file's sign plate.
pub(super) fn cat_icon(c: Category) -> Icon {
    match c {
        Category::Compressed => Icon::CatArchive,
        Category::Documents => Icon::CatDocument,
        Category::Music => Icon::CatMusic,
        Category::Programs => Icon::CatProgram,
        Category::Video => Icon::CatVideo,
        Category::Images => Icon::CatImage,
        Category::Other => Icon::CatOther,
        Category::Custom(_) => Icon::Tag,
    }
}

impl App {
    pub(crate) fn sidebar(&mut self, ui: &mut Ui, pal: &Palette, cache: &RowCache) {
        let ctx = ui.ctx().clone();
        let now = ctx.input(|i| i.time);
        let any_active = cache.any_running;
        ui.painter().vline(
            ui.max_rect().right() + 12.0,
            ui.max_rect().y_range(),
            egui::Stroke::new(1.0f32, pal.border),
        );

        self.drop_queue = None;
        let c = &cache.counts;
        let (all, active, done, unfinished) = (c.all, c.active, c.done, c.unfinished);
        // The usage card is always at the bottom. Full size (two lines and the week's bars) when
        // the items above still fit beside it; otherwise a one-line strip, so it takes less room
        // from the list (which scrolls). It grows and shrinks between the two.
        let fits = self.nav_content_h + USAGE_FULL_H <= ui.available_height();
        let card_full = anim::ease_in_out(anim::bool_anim(&ctx, Id::new("usage_card_full"), self.nav_narrow < 0.5 && fits, 10.0));
        let card_h = egui::lerp(USAGE_SMALL_H..=USAGE_FULL_H, card_full);
        // How far the running downloads are together (those with a known size).
        let ring = cache.any_running.then(|| {
            let (got, total) = cache
                .rows
                .iter()
                .filter(|r| r.running)
                .filter_map(|r| r.rec.total_size.map(|t| (r.downloaded, t)))
                .fold((0u64, 0u64), |(g, t), (d, s)| (g + d.min(s), t + s));
            if total > 0 { got as f32 / total as f32 } else { 0.0 }
        });

        // More items than fit (queues below the fold): the edge fades and a round arrow
        // scrolls to them, as in Settings.
        let cue_id = Id::new("nav_cue");
        // When they don't all fit, a strip is left under the list for that arrow.
        let overflows = self.nav_content_h > ui.available_height() - card_h;
        let arrow_strip = if overflows { 24.0 } else { 0.0 };
        let mut area = ScrollArea::vertical()
            .drag_to_scroll(false)
            .auto_shrink([false, false])
            .max_height((ui.available_height() - card_h - arrow_strip).max(80.0));
        if let Some(y) = widgets::take_scroll_jump(&ctx, cue_id) {
            area = area.vertical_scroll_offset(y);
        }
        let out = area
            .show(ui, |ui| {
                // Rows sit close together, so the queues at the bottom fit a small window.
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.add_space(6.0);
                let origin = ui.min_rect().top();
                let slot = ui.painter().add(Shape::Noop);
                let mut sel_rect = None;
                let mut track = |r: Option<Rect>, f: Filter, this: &App| {
                    if this.filter == f {
                        if let Some(r) = r {
                            sel_rect = Some(r);
                        }
                    }
                };

                let narrow = self.nav_narrow;
                section(ui, pal, tr("nav.library"), None, None, narrow, None);
                let library = [
                    (Filter::All, Icon::NavAll, tr("nav.all"), all, false),
                    (Filter::Active, Icon::NavDown, tr("nav.downloading"), active, any_active),
                    (Filter::Completed, Icon::NavDone, tr("nav.completed"), done, false),
                    (Filter::Unfinished, Icon::NavWaiting, tr("nav.unfinished"), unfinished, false),
                ];
                for (filter, icon, label, count, live) in library {
                    let r = self.nav_item(ui, pal, NavItem { filter, icon, label, count, live, visible: true, tip: None, ring: (filter == Filter::Active).then_some(ring).flatten(), sub: None, queue_toggle: None }, now);
                    track(r, filter, self);
                }

                // Folding applies to the full sidebar; the narrow one has dividers, not headings.
                let closed = self.settings.nav_closed;
                let open = |bit: u8| closed & bit == 0 || narrow > 0.5;
                let mut toggled = 0u8;
                if section(ui, pal, tr("nav.categories"), None, None, narrow, Some(open(NAV_CATEGORIES))).2 {
                    toggled |= NAV_CATEGORIES;
                }
                widgets::reveal(ui, Id::new("nav_cats_fold"), open(NAV_CATEGORIES), |ui| {
                for c in Category::all() {
                    let count = cache.counts.categories.get(&c).copied().unwrap_or(0);
                    let filter = Filter::Category(c);
                    let label = c.label();
                    let item = NavItem {
                        filter,
                        icon: cat_icon(c),
                        label: &label,
                        count,
                        live: false,
                        visible: count > 0 || self.filter == filter,
                        tip: None,
                        ring: None,
                        sub: None,
                        queue_toggle: None,
                    };
                    let r = self.nav_item(ui, pal, item, now);
                    track(r, filter, self);
                }
                });

                // Tags, once any download has one (or a tag view is open). The section folds in
                // and out instead of appearing in one frame.
                let tags = cache.counts.tags.clone();
                let show_tags = !tags.is_empty() || matches!(self.filter, Filter::Tag(_));
                widgets::reveal(ui, Id::new("nav_tags_sec"), show_tags, |ui| {
                    if section(ui, pal, tr("nav.tags"), None, None, narrow, Some(open(NAV_TAGS))).2 {
                        toggled |= NAV_TAGS;
                    }
                    widgets::reveal(ui, Id::new("nav_tags_fold"), open(NAV_TAGS), |ui| {
                    for (name, count) in &tags {
                        let filter = Filter::Tag(crate::model::tag_id(name));
                        let item = NavItem { filter, icon: Icon::Tag, label: name, count: *count, live: false, visible: true, tip: None, ring: None, sub: None, queue_toggle: None };
                        let r = self.nav_item(ui, pal, item, now);
                        track(r, filter, self);
                    }
                    });
                });

                // Saved views.
                let views = self.settings.views.clone();
                widgets::reveal(ui, Id::new("nav_views_sec"), !views.is_empty(), |ui| {
                    if section(ui, pal, tr("nav.views"), None, None, narrow, Some(open(NAV_VIEWS))).2 {
                        toggled |= NAV_VIEWS;
                    }
                    widgets::reveal(ui, Id::new("nav_views_fold"), open(NAV_VIEWS), |ui| {
                    for (i, v) in views.iter().enumerate() {
                        let filter = Filter::View(i as u16);
                        // While a view is open, its count is how many downloads it shows.
                        let count = if self.filter == filter { cache.visible_ids.len() } else { 0 };
                        let item = NavItem { filter, icon: Icon::Filter, label: &v.name, count, live: false, visible: true, tip: None, ring: None, sub: None, queue_toggle: None };
                        let r = self.nav_item(ui, pal, item, now);
                        track(r, filter, self);
                    }
                    });
                });

                let (gear, plus, fold) = section(ui, pal, tr("nav.queues"), Some(tr("nav.manage_queues")), Some(tr("nav.add_queue")), narrow, Some(open(NAV_QUEUES)));
                if fold {
                    toggled |= NAV_QUEUES;
                }
                if gear {
                    self.actions.push(Action::OpenQueues);
                }
                if plus {
                    // A new queue, opened in the Queues dialog ready to name.
                    if !open(NAV_QUEUES) {
                        toggled |= NAV_QUEUES;
                    }
                    let n = self.queues.len() + 1;
                    let id = self.engine.add_queue(&trf("q.new_name", &[("n", &n)]));
                    self.queues = self.engine.queues();
                    self.queue_dialog = Some(super::dialogs::QueueDialog::new(id));
                }
                widgets::reveal(ui, Id::new("nav_queues_fold"), open(NAV_QUEUES), |ui| {
                for q in self.queues.clone() {
                    let count = cache.counts.queues.get(&q.id).copied().unwrap_or(0);
                    let filter = Filter::Queue(q.id);
                    let tip = (q.speed_limit_kbps > 0)
                        .then(|| trf("q.limit_on", &[("speed", &util::format_speed(q.speed_limit_kbps as f64 * 1024.0))]));
                    // Under the name: running, when it starts, or its limit.
                    let sub = if q.active {
                        let running = cache.rows.iter().filter(|r| r.running && r.rec.queue_id == Some(q.id)).count();
                        Some(if q.drain {
                            trf("q.sub_draining", &[("n", &running)])
                        } else {
                            trf("q.sub_running", &[("n", &running), ("max", &q.max_concurrent.max(1))])
                        })
                    } else if q.schedule.enabled {
                        Some(trf("q.sub_starts", &[("time", &format!("{:02}:{:02}", q.schedule.start_h, q.schedule.start_m))]))
                    } else if q.speed_limit_kbps > 0 {
                        Some(trf("q.sub_limit", &[("speed", &util::format_speed(q.speed_limit_kbps as f64 * 1024.0))]))
                    } else {
                        None
                    };
                    let ready = cache.counts.queue_ready.get(&q.id).copied().unwrap_or(0);
                    let queue_toggle = (q.active || ready > 0).then_some((q.id, q.active));
                    let item = NavItem { filter, icon: Icon::NavQueue, label: q.display_name(), count, live: q.active, visible: true, tip, ring: None, sub, queue_toggle };
                    let r = self.nav_item(ui, pal, item, now);
                    track(r, filter, self);
                }
                });
                if toggled != 0 {
                    let mut st = self.settings.clone();
                    st.nav_closed ^= toggled;
                    self.engine.update_settings(st.clone());
                    self.settings = st;
                }
                ui.add_space(12.0);

                // Sliding selection indicator, painted beneath the items.
                if let Some(sr) = sel_rect {
                    let top = origin + anim::smooth(&ctx, Id::new("nav_ind"), sr.top() - origin, 16.0);
                    let h = anim::smooth(&ctx, Id::new("nav_ind_h"), sr.height(), 16.0);
                    let rect = Rect::from_min_size(pos2(sr.left(), top), vec2(sr.width(), h));
                    // The route stripe along the foot, as on a sign-plate button.
                    let foot = Rect::from_min_max(pos2(rect.left(), rect.bottom() - 3.0), rect.max);
                    let r = super::widgets::RADIUS as u8;
                    ui.painter().set(slot, Shape::Vec(vec![
                        Shape::rect_filled(rect, super::widgets::RADIUS, pal.accent_soft),
                        Shape::rect_filled(foot, egui::CornerRadius { nw: 0, ne: 0, sw: r, se: r }, pal.accent),
                    ]));
                }
                widgets::follow_focus(ui);
            });
        self.nav_content_h = out.content_size.y;
        widgets::scroll_cue(ui, pal, cue_id, out.inner_rect, out.state.offset.y, out.content_size.y, pal.sidebar, 0.0, 52.0, out.inner_rect.bottom() + 12.0);
        self.usage_card(ui, pal, card_h, card_full);
    }

    /// At the bottom: today's and this month's downloaded amount over a week of small bars.
    /// Opens the usage page.
    /// `full` (0..1): 1 shows both lines, 0 only today's (a short strip). In the narrow sidebar
    /// only the bars are left, and the tooltip carries the amounts.
    fn usage_card(&mut self, ui: &mut Ui, pal: &Palette, h: f32, full: f32) {
        let avail = ui.available_rect_before_wrap();
        // The strip has less air around it than the full card.
        let inset = egui::lerp(3.0..=6.0, full);
        let rect = Rect::from_min_max(pos2(avail.left() + 4.0, avail.bottom() - h + inset), pos2(avail.right() - 4.0, avail.bottom() - inset));
        if rect.width() < 30.0 {
            return;
        }
        let n = self.nav_narrow;
        let words = 1.0 - n;
        let id = Id::new("usage_card");
        let resp = ui.interact(rect, id, Sense::click());
        let (today, month) = self.engine.usage();
        let spoken = format!("{}. {}", trf("brand.today", &[("size", &util::format_size(today))]), trf("brand.month", &[("size", &util::format_size(month))]));
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &spoken));
        let hover = anim::bool_anim(ui.ctx(), id.with("h"), resp.hovered(), 16.0);
        let p = ui.painter();
        // As a strip, on the same pixel row as the status bar's top line.
        p.hline(rect.x_range(), rect.top() - egui::lerp(2.5..=3.0, full),egui::Stroke::new(1.0f32, pal.border));
        p.rect_filled(rect, super::widgets::RADIUS, fade(pal.row_hover, hover));
        if resp.has_focus() {
            widgets::focus_ring(p, rect, super::widgets::RADIUS, pal);
        }
        // The words fade out as the sidebar narrows; the month line also as the card shrinks.
        if words > 0.01 {
            let x = rect.left() + 12.0;
            let max_w = rect.width() - 90.0;
            let today_y = egui::lerp(rect.center().y..=rect.top() + 16.0, full);
            let today_txt = trf("brand.today", &[("size", &util::format_size(today))]);
            paint_text(p, pos2(x, today_y), Align2::LEFT_CENTER, &today_txt, 12.5, fade(pal.text, words), max_w);
            if full > 0.01 {
                let month_txt = trf("brand.month", &[("size", &util::format_size(month))]);
                let mut faded = p.clone();
                faded.set_clip_rect(rect.intersect(p.clip_rect()));
                paint_text(&faded, pos2(x, rect.top() + 34.0), Align2::LEFT_CENTER, &month_txt, 11.0, fade(pal.text_faint, words * full), max_w);
            }
        }
        // The last 7 days, today on the right; centred and a little thinner in the narrow sidebar.
        let days = self.engine.usage_days(7);
        let max = days.iter().map(|d| d.1).max().unwrap_or(0).max(1) as f32;
        let (bw, gap) = (egui::lerp(6.0..=4.0, n), egui::lerp(3.0..=2.0, n));
        let natural = days.len() as f32 * (bw + gap) - gap;
        // In the narrow sidebar the card is barely wider than the bars: shrink them to fit.
        let k = ((rect.width() - 10.0) / natural).clamp(0.3, 1.0);
        let (bw, gap) = (bw * k, gap * k);
        let bars_w = natural * k;
        let left = egui::lerp(rect.right() - 12.0 - bars_w..=rect.center().x - bars_w / 2.0, n);
        let base = rect.bottom() - egui::lerp(5.0..=11.0, full);
        let top = rect.top() + egui::lerp(5.0..=11.0, full);
        for (k, (_, v)) in days.iter().enumerate() {
            let bx = left + k as f32 * (bw + gap);
            let bh = ((*v as f32 / max) * (base - top)).max(2.0);
            let col = if k + 1 == days.len() { pal.accent } else { fade(pal.accent, 0.4) };
            p.rect_filled(Rect::from_min_max(pos2(bx, base - bh), pos2(bx + bw, base)), (bw / 3.0).min(2.0), col);
        }
        // Without the words on the card, the tooltip says them.
        let tip = if n > 0.5 {
            format!(
                "{}\n{}\n{}",
                trf("brand.today", &[("size", &util::format_size(today))]),
                trf("brand.month", &[("size", &util::format_size(month))]),
                tr("usage.hint")
            )
        } else {
            tr("usage.hint").to_string()
        };
        if resp.on_hover_text(tip).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            self.usage_dialog = Some(super::dialogs::UsageDialog::new());
        }
    }

    fn nav_item(&mut self, ui: &mut Ui, pal: &Palette, item: NavItem, now: f64) -> Option<Rect> {
        let ctx = ui.ctx().clone();
        let id = Id::new(("nav", format!("{:?}", item.filter)));
        let shown = anim::bool_anim(&ctx, id.with("vis"), item.visible, 14.0);
        if shown < 0.01 {
            return None;
        }
        let item_h = if item.sub.is_some() && self.nav_narrow < 0.5 { ITEM_H + 12.0 } else { ITEM_H };
        let height = item_h * anim::ease_in_out(shown);
        let (_, full) = ui.allocate_space(vec2(ui.available_width(), height));
        let rect = Rect::from_min_size(full.min, vec2(full.width(), item_h));
        let painter = ui.painter().with_clip_rect(full.intersect(ui.clip_rect()));
        let resp = ui.interact(full, id, Sense::click());
        let selected = self.filter == item.filter;
        // Rows dragged over a queue: it lights up, and they move there when dropped.
        let drop_here = matches!(item.filter, Filter::Queue(_)) && self.row_drag.is_some() && resp.contains_pointer();
        if let (true, Filter::Queue(q)) = (drop_here, item.filter) {
            self.drop_queue = Some(q);
        }
        let drop_t = anim::bool_anim(&ctx, id.with("drop"), drop_here, 16.0);
        resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, selected, format!("{}, {}", item.label, item.count)));
        let hover = anim::bool_anim(&ctx, id.with("h"), resp.hovered(), 18.0);
        let s = anim::bool_anim(&ctx, id.with("s"), selected, 14.0);
        let alpha = shown;
        if hover > 0.01 && !selected {
            painter.rect_filled(rect, super::widgets::RADIUS, fade(pal.row_hover, hover * 1.6 * alpha));
        }
        if resp.has_focus() {
            // The ring is drawn 4 px outside what it is given, and the row clips to itself (for
            // the fold animation): given the row itself, only its corners would show.
            super::widgets::focus_ring(&painter, rect.shrink(4.0), super::widgets::RADIUS - 2.0, pal);
        }
        // Narrow window: icon centred, label and count fold away (the tooltip names it).
        let n = self.nav_narrow;
        let wide = 1.0 - n;
        let nudge = (hover * 2.0 + s * 2.0) * wide;
        let icon_at = pos2(egui::lerp(rect.left() + 18.0..=rect.center().x, n) + nudge, rect.center().y);
        // The views and queues that are about state wear the same marks as the trail; the
        // Downloading ring fills with the running downloads' overall progress.
        let state = match item.icon {
            // Accent only while something is downloading.
            Icon::NavDown if !item.live => Some(Stop::Idle),
            Icon::NavDown => {
                let frac = anim::smooth_live(&ctx, id.with("ring_p"), item.ring.unwrap_or(0.0), 3.0).clamp(0.0, 1.0);
                Some(Stop::Running(frac))
            }
            Icon::NavDone => Some(Stop::Done),
            // Unfinished also holds failed and not-started downloads, so it isn't the pause
            // mark: amber means paused and nothing else.
            Icon::NavWaiting => Some(Stop::Waiting),
            Icon::NavQueue => {
                let queue = match item.filter {
                    Filter::Queue(q) => q,
                    _ => crate::model::MAIN_QUEUE,
                };
                Some(Stop::Line(super::theme::queue_color(pal, queue), item.live))
            }
            _ => None,
        };
        if drop_t > 0.01 {
            painter.rect_filled(rect.shrink(1.0), super::widgets::RADIUS,fade(pal.accent_soft, drop_t));
            painter.rect_stroke(rect.shrink(1.0), super::widgets::RADIUS,egui::Stroke::new(1.5f32, fade(pal.accent, drop_t)), egui::StrokeKind::Inside);
        }
        // Monochrome: quiet grey, a little brighter on hover, the accent on the selected item.
        // The shapes tell the items apart; colour is kept for state (the marks).
        let idle = lerp_color(pal.text_dim, pal.text, hover * 0.6);
        let icon_col = lerp_color(idle, pal.accent, s);
        let pop = widgets::press_pop(&ctx, &resp);
        match state {
            Some(stop) => trail::mark_changing(&painter, &ctx, id.with("mark"), pal, icon_at, 8.0 * pop, stop,if selected { pal.accent_soft } else { pal.sidebar }, alpha),
            None => widgets::paint_icon_anim(&painter, icon_at, 15.0 * pop, item.icon, fade(icon_col, alpha), hover, 0.0),
        }
        // The count rolls smoothly towards its new value.
        let count = anim::smooth(&ctx, id.with("cnt"), item.count as f32, 9.0).round() as i64;
        let galley = painter.layout_no_wrap(count.to_string(), FontId::proportional(11.0), pal.text_faint);
        // The pill pops briefly when its count goes up (e.g. Completed, as a download finishes).
        let popped_at = ctx.data_mut(|d| {
            let st = d.get_temp_mut_or_insert_with(id.with("pop"), || (item.count, f64::NEG_INFINITY));
            if item.count > st.0 {
                st.1 = now;
            }
            st.0 = item.count;
            st.1
        });
        let pt = ((now - popped_at) / 0.5).clamp(0.0, 1.0) as f32;
        let bump = if anim::enabled() { (1.0 - pt) * (1.0 - pt) } else { 0.0 };
        if bump > 0.0 {
            ctx.request_repaint();
        }
        let pill = Rect::from_center_size(
            pos2(rect.right() - 8.0 - (galley.size().x + 12.0) / 2.0, rect.center().y),
            vec2(galley.size().x + 12.0, 18.0),
        )
        .expand(3.0 * bump);

        // A queue that can start or stop: a button takes the count's place on hover, or while the
        // keyboard is on the row or on the button itself (Tab goes from the row to it).
        let qbtn_id = id.with("qbtn_hit");
        let at_keys = widgets::keyboard_nav() && (resp.has_focus() || ctx.memory(|m| m.has_focus(qbtn_id)));
        let at_pointer = resp.hovered() || ctx.rect_contains_pointer(ui.layer_id(), rect);
        let toggle_a = anim::bool_anim(&ctx, id.with("qbtn"), item.queue_toggle.is_some() && (at_pointer || at_keys) && wide > 0.5, 16.0);
        // Where the right-hand things start: the count pill, or the button while it shows.
        let right_edge = pill.left().min(egui::lerp(pill.left()..=rect.right() - 34.0, toggle_a));
        // The label gets all the room up to the count pill.
        let label_x = rect.left() + 38.0 + nudge;
        let label_end = right_edge - 8.0;
        let label_col = fade(lerp_color(pal.text_dim, pal.text, s.max(hover)), alpha * wide);
        // A zero count says nothing; it fades away (kept on the selected item).
        let pill_a = anim::bool_anim(&ctx, id.with("pill"), item.count > 0 || selected, 10.0) * (1.0 - toggle_a);
        if wide > 0.01 && label_end > label_x {
            let (ly, sub_y) = match &item.sub {
                Some(_) => (rect.center().y - 7.0, rect.center().y + 9.0),
                None => (rect.center().y, 0.0),
            };
            paint_text(&painter, pos2(label_x, ly), Align2::LEFT_CENTER, item.label, 14.0, label_col, label_end - label_x);
            if let Some(sub) = &item.sub {
                paint_text(&painter, pos2(label_x, sub_y), Align2::LEFT_CENTER, sub, 11.0, fade(pal.text_faint, alpha * wide), label_end - label_x);
            }
            if pill_a > 0.01 {
                painter.rect_filled(pill, super::widgets::RADIUS,fade(lerp_color(lerp_color(pal.surface2, pal.surface, s), pal.accent_soft, bump), alpha * wide * pill_a));
                painter.galley_with_override_text_color(pill.center() - galley.size() / 2.0, galley, fade(pal.text_faint, alpha * wide * pill_a));
            }
        }

        // There even while it is faded out, so Shift+Tab from the next row finds it too.
        if wide > 0.5 {
            if let Some((qid, running)) = item.queue_toggle {
                let c = pos2(rect.right() - 20.0, rect.center().y);
                let br = Rect::from_center_size(c, vec2(26.0, 26.0));
                let tip = trf(if running { "tb.stop_queue_tip" } else { "tb.start_queue_tip" }, &[("name", &item.label)]);
                let b = ui.interact(br, qbtn_id, Sense::click()).on_hover_text(&tip).on_hover_cursor(egui::CursorIcon::PointingHand);
                b.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &tip));
                let bh = anim::bool_anim(&ctx, id.with("qbtn_h"), b.hovered(), 20.0);
                let a = toggle_a * alpha;
                let plate = Rect::from_center_size(c, Vec2::splat(24.0 * (0.85 + 0.15 * toggle_a)));
                painter.rect_filled(plate, widgets::RADIUS, fade(lerp_color(pal.surface2, pal.accent_fill, bh), a));
                painter.rect_stroke(plate, widgets::RADIUS, egui::Stroke::new(1.0f32, fade(lerp_color(pal.border, pal.accent, bh), a)), egui::StrokeKind::Inside);
                let icon = if running { Icon::QueueStop } else { Icon::QueuePlay };
                widgets::paint_icon_anim(&painter, c, 13.0, icon, fade(lerp_color(pal.text, pal.on_accent, bh), a), bh, 0.0);
                if b.has_focus() {
                    // Inside the row's clip, like the row's own ring.
                    widgets::focus_ring(&painter, br.shrink(2.0), widgets::RADIUS, pal);
                }
                // Enter and Space count as a click on the focused button.
                if b.clicked() {
                    self.actions.push(if running { Action::StopQueue(qid) } else { Action::StartQueue(qid) });
                }
                if running {
                    b.context_menu(|ui| {
                        if ui.button(tr("q.drain")).clicked() {
                            self.actions.push(Action::DrainQueue(qid));
                            ui.close_menu();
                        }
                    });
                }
            }
        }

        // Keyboard: the arrow keys move the focus along the sidebar (egui does that for focused
        // widgets); Enter or Space opens the focused item.
        let open = resp.clicked() || (resp.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Space)));
        if open {
            match item.filter {
                Filter::View(i) => self.open_view(i as usize),
                f => {
                    // Leaving a saved view: its filters and search go with it.
                    if matches!(self.filter, Filter::View(_)) {
                        self.smart = Default::default();
                        self.search.clear();
                    }
                    self.filter = f;
                }
            }
        }
        let resp = match (&item.tip, n > 0.5) {
            (Some(t), true) => resp.on_hover_text(format!("{}  ({})\n{t}", item.label, item.count)),
            (Some(t), false) => resp.on_hover_text(t),
            (None, true) => resp.on_hover_text(format!("{}  ({})", item.label, item.count)),
            (None, false) => resp,
        };
        resp.on_hover_cursor(egui::CursorIcon::PointingHand);
        (shown > 0.99).then_some(rect)
    }
}

/// Section heading; with `action_tip` it gets a gear button and returns true when clicked.
/// In a narrow window (`narrow` 1) the heading becomes a short divider and the button hides.
/// Section heading. With `action_tip` it gets a gear button, with `add_tip` a "+" beside it;
/// returns whether each was clicked. In a narrow window (`narrow` 1) the heading becomes a
/// short divider and the buttons hide.
fn section(ui: &mut Ui, pal: &Palette, title: &str, action_tip: Option<&str>, add_tip: Option<&str>, narrow: f32, open: Option<bool>) -> (bool, bool, bool) {
    ui.add_space(6.0);
    let (r, head) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::hover());
    head.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, title));
    let wide = 1.0 - narrow;
    // A heading that folds its section: the whole title side is the button.
    let mut toggled = false;
    let mut lit = 0.0;
    let mut hit = r;
    if let Some(open) = open.filter(|_| narrow <= 0.5) {
        hit.max.x -= if action_tip.is_some() { 50.0 } else { 0.0 };
        let id = Id::new(("section_fold", title));
        let resp = ui.interact(hit, id, Sense::click());
        resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::CollapsingHeader, true, open, title));
        lit = anim::bool_anim(ui.ctx(), id.with("h"), resp.hovered(), 16.0);
        if resp.has_focus() {
            super::widgets::focus_ring(ui.painter(), hit, super::widgets::RADIUS, pal);
        }
        toggled = resp.clicked();
    }
    if wide > 0.01 {
        let col = fade(lerp_color(pal.text_faint, pal.text_dim, lit), wide);
        let text = ui.painter().text(pos2(r.left() + 8.0, r.center().y), Align2::LEFT_CENTER, title, FontId::proportional(12.0), col);
        if let Some(open) = open {
            // A chevron: down when open, turning to point right when folded.
            let t = anim::bool_anim(ui.ctx(), Id::new(("section_chev", title)), open, 16.0);
            let (s, c) = ((1.0 - t) * -std::f32::consts::FRAC_PI_2).sin_cos();
            let at = pos2(text.right() + 10.0, r.center().y);
            let rot = |x: f32, y: f32| at + vec2(x * c - y * s, x * s + y * c);
            let st = egui::Stroke::new(1.4f32, col);
            ui.painter().line_segment([rot(-3.5, -1.5), rot(0.0, 2.0)], st);
            ui.painter().line_segment([rot(0.0, 2.0), rot(3.5, -1.5)], st);
        }
        // The line running on from the heading, as in the dialogs; it stops short of the buttons.
        let from = text.right() + if open.is_some() { 22.0 } else { 10.0 };
        let to = r.right() - if add_tip.is_some() { 52.0 } else if action_tip.is_some() { 28.0 } else { 8.0 };
        if to > from + 8.0 {
            let line = Rect::from_min_max(pos2(from, r.center().y - 1.0), pos2(to, r.center().y + 1.0));
            ui.painter().rect_filled(line, 0.0, fade(pal.rail(), wide));
        }
    }
    if narrow > 0.01 {
        let half = 10.0;
        ui.painter().hline((r.center().x - half)..=(r.center().x + half), r.center().y, egui::Stroke::new(1.0f32, fade(pal.rail(), narrow)));
    }
    if narrow > 0.5 {
        return (false, false, false);
    }
    let button = |x: f32, tip: &str, key: &str, draw: &dyn Fn(&egui::Painter, egui::Pos2, f32, Color32)| -> bool {
        let br = Rect::from_center_size(pos2(x, r.center().y), vec2(22.0, 22.0));
        let id = Id::new(("section_btn", title, key));
        let resp = ui.interact(br, id, Sense::click());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, tip));
        let h = anim::bool_anim(ui.ctx(), id.with("h"), resp.hovered(), 16.0);
        let painter = ui.painter();
        painter.rect_filled(br, super::widgets::RADIUS, fade(pal.row_hover, h * 1.6));
        if resp.has_focus() {
            super::widgets::focus_ring(painter, br, super::widgets::RADIUS, pal);
        }
        draw(painter, br.center(), h, lerp_color(pal.text_faint, pal.accent, h));
        resp.on_hover_text(tip).clicked()
    };
    // Left to right, which is also the order Tab reaches them in.
    let plus = add_tip.is_some_and(|tip| {
        button(r.right() - 36.0, tip, "add", &|p, c, h, col| {
            // The plus turns a quarter on hover, like the Add button's.
            let a = h * std::f32::consts::FRAC_PI_2;
            let (s, co) = a.sin_cos();
            let rot = |x: f32, y: f32| c + vec2(x * co - y * s, x * s + y * co);
            let st = egui::Stroke::new(1.6f32, col);
            p.line_segment([rot(-5.0, 0.0), rot(5.0, 0.0)], st);
            p.line_segment([rot(0.0, -5.0), rot(0.0, 5.0)], st);
        })
    });
    let gear = action_tip.is_some_and(|tip| {
        button(r.right() - 12.0, tip, "gear", &|p, c, h, col| super::widgets::paint_icon_anim(p, c, 12.0, Icon::Gear, col, h, 0.0))
    });
    (gear, plus, toggled)
}

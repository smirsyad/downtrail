use super::anim;
use super::app::{Action, App, RowCache, RowData};
use super::theme::Palette;
use super::trail;
use super::widgets::{self, icon_button, paint_text, Icon, Kind};
use crate::i18n::{tr, trf};
use crate::model::Status;
use crate::util;
use crate::engine::{LogEntry, ScanResult};
use crate::model::Signature;
use egui::{pos2, vec2, Align, Align2, Color32, Context, CursorIcon, FontId, Frame, Id, Layout, Rect, RichText, ScrollArea, Sense, Stroke, Ui, UiBuilder};

/// Default and smallest height of the details panel.
const PANEL_H: f32 = 200.0;
/// From this height the panel also has room for the connections map.
const MAP_H: f32 = 246.0;
/// The height a click on the thin parts bar gives the panel: the full map with room to spare.
const MAP_PANEL_H: f32 = 270.0;
const MIN_H: f32 = 200.0;
/// The tallest it can be dragged; past MAP_H by enough for the connections map to breathe.
const MAX_H: f32 = 280.0;
/// Windows lower than this get the panel at `SHORT_H`, with less padding.
const SHORT_WINDOW: f32 = 640.0;
const SHORT_H: f32 = 172.0;
/// Between the panel's three columns.
const COL_GAP: f32 = 24.0;
/// How long the panel takes to slide open or shut.
const PANEL_SECS: f32 = 0.22;

impl App {
    /// Bottom panel that slides up when exactly one download is selected.
    pub(crate) fn details(&mut self, ctx: &Context, pal: &Palette, cache: &RowCache) {
        if self.selected.len() == 1 {
            self.details_id = self.selected.iter().next().copied();
        }
        let row = self.details_id.and_then(|id| cache.row(id));
        let open = self.details_open && self.selected.len() == 1 && row.is_some();
        // A constant-rate timer eased once: it arrives exactly, so the list that follows the
        // panel's edge doesn't creep for a while and then jump the last pixels.
        let t = anim::timed_toggle(ctx, Id::new("details_t"), open, PANEL_SECS);
        self.details_shown = 0.0;
        if t <= 0.0 {
            return;
        }
        let Some(row) = row else { return };
        // The panel takes its height from the bottom of the list: a selected row near the
        // bottom would end up underneath. While the panel slides up, or its edge is dragged
        // higher, the list keeps the row above it, in the same frame (see `App::list`).
        if open && (t < 1.0 || self.details_drag.is_some()) {
            self.keep_in_view = Some(row.id);
        }
        let ease = anim::ease_in_out(t);
        // Drag the top edge to resize; the height is remembered (double-click: back to default).
        // No taller than its contents can use, and on a short window no more than 55% of it.
        // On the shortest windows it has one tighter height, so the list keeps more of its rows.
        let short = ctx.screen_rect().height() < SHORT_WINDOW;
        let max_h = (ctx.screen_rect().height() * 0.55).clamp(MIN_H + 20.0, MAX_H);
        let panel_h = if short { SHORT_H } else { self.details_drag.unwrap_or(self.settings.details_h).clamp(MIN_H, max_h) };
        let (pad_top, pad_bottom) = if short { (12.0, 10.0) } else { (18.0, 16.0) };
        // A change from elsewhere (a click on the thin parts bar, a double-click on the edge)
        // glides there; a drag is followed as it goes.
        let panel_h = anim::smooth(ctx, Id::new("det_panel_h"), panel_h, if self.details_drag.is_some() { 400.0 } else { 14.0 });

        // In whole pixels: on fractions, the rows above it round different ways each frame.
        let ppp = ctx.pixels_per_point();
        let shown = ((panel_h * ease * ppp).round() / ppp).max(1.0);
        self.details_shown = shown;
        egui::TopBottomPanel::bottom("details")
            .exact_height(shown)
            .resizable(false)
            .show_separator_line(false)
            .frame(Frame::default().fill(pal.bg))
            .show(ctx, |ui| {
                let max = ui.max_rect();
                ui.set_clip_rect(max.intersect(ui.clip_rect()));
                let full = Rect::from_min_size(max.min, vec2(max.width(), panel_h));
                // What the row doesn't say, on a neutral card. The row has the mark, the time
                // and the numbers; they aren't repeated here. The trail crosses it faintly on its
                // way to the speed: there are no marks on this stretch.
                let card = Rect::from_min_max(pos2(full.left() + 8.0, full.top() + 8.0), pos2(full.right() - 8.0, full.bottom() - 8.0));
                ui.painter().rect_filled(card, super::widgets::RADIUS, pal.surface);
                ui.painter().vline(full.left() + trail::X, full.top()..=max.bottom(), Stroke::new(2.0f32, trail::faint_color(pal)));
                // Nothing to drag while the window allows only one height.
                let grip = if short { Rect::NOTHING } else { Rect::from_min_max(pos2(max.left(), max.top() - 3.0), pos2(max.right(), max.top() + 4.0)) };
                let sense = if short { egui::Sense::hover() } else { egui::Sense::click_and_drag() };
                let g = ui.interact(grip, Id::new("details_grip"), sense);
                let g = g.on_hover_cursor(egui::CursorIcon::ResizeVertical);
                g.widget_info(|| egui::WidgetInfo::slider(true, panel_h as f64, tr("det.grip")));
                // From the keyboard: Up and Down size the panel, Enter puts it back.
                let mut keyed = None;
                if !short && g.has_focus() {
                    ui.memory_mut(|m| m.set_focus_lock_filter(g.id, egui::EventFilter { vertical_arrows: true, ..Default::default() }));
                    let (up, down, enter) = ui.input(|i| (i.key_pressed(egui::Key::ArrowUp), i.key_pressed(egui::Key::ArrowDown), i.key_pressed(egui::Key::Enter)));
                    if up || down {
                        keyed = Some((panel_h + if up { 20.0 } else { -20.0 }).clamp(MIN_H, max_h));
                    } else if enter {
                        keyed = Some(PANEL_H);
                    }
                }
                if let Some(h) = keyed {
                    let mut s = self.settings.clone();
                    s.details_h = h;
                    self.engine.update_settings(s.clone());
                    self.settings = s;
                }
                let at_keys = g.has_focus() && super::widgets::keyboard_nav();
                let lit = anim::bool_anim(ui.ctx(), Id::new("details_grip_lit"), g.hovered() || g.dragged() || at_keys, 16.0);
                if lit > 0.001 {
                    // It grows from the middle as it fades in.
                    let w = 36.0 * (0.6 + 0.4 * lit);
                    ui.painter().line_segment(
                        [pos2(max.center().x - w, max.top() + 1.0), pos2(max.center().x + w, max.top() + 1.0)],
                        Stroke::new(3.0f32, anim::fade(pal.accent, lit)),
                    );
                }
                if g.dragged() {
                    self.details_drag = Some((panel_h - g.drag_delta().y).clamp(MIN_H, max_h));
                }
                let reset = g.double_clicked();
                if g.drag_stopped() || reset {
                    let mut s = self.settings.clone();
                    s.details_h = if reset { PANEL_H } else { self.details_drag.unwrap_or(panel_h) };
                    self.engine.update_settings(s.clone());
                    self.settings = s;
                    self.details_drag = None;
                }
                let left = full.left() + trail::X + 18.0;
                let inner = Rect::from_min_max(pos2(left, full.top() + pad_top), pos2(full.right() - 18.0, full.bottom() - pad_bottom));
                ui.scope_builder(UiBuilder::new().max_rect(inner), |ui| {
                    // Another download selected: its details fade in rather than swap.
                    ui.multiply_opacity(t * widgets::switch_fade(ui.ctx(), Id::new("det_row_fade"), row.id, 0.18));
                    // The speed history is read for this one download only, not copied for every row.
                    let item = cache.item(row.id);
                    let (history, since) = item
                        .map(|it| {
                            let st = it.stats.lock();
                            (st.history.clone(), st.last_sample.map_or(1.0, |t| t.elapsed().as_secs_f32()))
                        })
                        .unwrap_or_default();
                    // The log is only copied while its tab is showing.
                    let log = if self.details_tab == 2 { item.map(|it| it.log_entries()).unwrap_or_default() } else { Vec::new() };
                    self.details_content(ui, pal, row, &history, since, &log, cache.expected.get(&row.id).copied());
                });
                let close = Rect::from_min_size(pos2(full.right() - 44.0, full.top() + 8.0), vec2(34.0, 34.0));
                ui.scope_builder(UiBuilder::new().max_rect(close), |ui| {
                    ui.multiply_opacity(t);
                    if icon_button(ui, pal, Id::new("details_close"), Icon::Close, tr("det.hide"), true, false).clicked() {
                        self.actions.push(Action::ToggleDetails);
                    }
                });
            });
    }

    #[allow(clippy::too_many_arguments)]
    fn details_content(&mut self, ui: &mut Ui, pal: &Palette, row: &RowData, history: &std::collections::VecDeque<f32>, since_sample: f32, log: &[(i64, LogEntry)], expected: Option<super::expect::Expected>) {
        let ctx = ui.ctx().clone();
        let now = ctx.input(|i| i.time);
        let area = ui.max_rect();
        // Room beyond the default height goes to the speed graph and the connection map.
        let extra = (area.height() - (MAP_H - 36.0)).max(0.0);
        let map = area.height() >= MAP_H - 36.0 - 0.5;
        let painter = ui.painter().clone();
        // Three columns of one width: the name and buttons, the facts, the speed graph.
        let right = area.right() - 6.0;
        let col_w = (right - area.left() - 2.0 * COL_GAP) / 3.0;
        let completed = row.rec.status == Status::Completed;

        // The name, as the panel's title (the list may be scrolled elsewhere), and any tags.
        let name_w = col_w.max(80.0);
        let name_r = paint_text(&painter, pos2(area.left(), area.top() + 1.0), Align2::LEFT_TOP, &row.rec.file_name, 16.0, pal.text, name_w);
        let tags: Vec<String> = row.rec.tags.iter().map(|t| format!("#{t}")).collect();
        let tags = tags.join(" ");
        let title_r = if tags.is_empty() { name_r } else { name_r.union(paint_text(&painter, pos2(area.left(), area.top() + 24.0), Align2::LEFT_TOP, &tags, 12.0, pal.text_dim, name_w)) };
        widgets::a11y_label(ui, title_r, Id::new(("a11y_det_name", row.id)), format!("{}, {} {tags}", row.rec.file_name, row.status_label(&self.queues)));
        let refresh = matches!(&row.rec.status, Status::Failed(e) if matches!(widgets::error_kind(e), Some("err.denied" | "err.gone")));
        let first = if row.running {
            widgets::button_width(ui, Some(Icon::Pause), tr("det.pause"))
        } else if !completed {
            widgets::button_width(ui, Some(Icon::Play), tr(&row.start_key("det")))
        } else if row.missing {
            widgets::button_width(ui, Some(Icon::Search), tr("menu.locate"))
        } else {
            widgets::button_width(ui, None, tr("det.open"))
        };
        // In a narrow window the buttons can need more than a third even with Folder and
        // Copy link as icons. There is no graph then, so the column takes what they need.
        let narrow = col_w < 240.0;
        let least = first
            + if row.missing { 3.0 * 40.0 } else { 2.0 * 40.0 }
            + if refresh { widgets::button_width(ui, Some(Icon::Edit), tr("menu.refresh")) + 6.0 } else { 0.0 };
        let btn_w = if narrow { col_w.max(least) } else { col_w };
        // Info · Connections · Log head the area they switch, on the right.
        let sx = area.left() + btn_w + COL_GAP;
        self.details_tabs(ui, pal, sx, area.top() + 9.0);
        let top = area.top() + 30.0;

        // Programs from before signatures were checked get theirs when first shown (once).
        if completed && !row.missing && row.rec.signature.is_none() && crate::win32::can_be_signed(&row.rec.path()) {
            let key = Id::new(("sig_asked", row.id, row.rec.completed_at));
            if !ctx.data(|d| d.get_temp::<bool>(key).unwrap_or(false)) {
                ctx.data_mut(|d| d.insert_temp(key, true));
                self.engine.check_signature(row.id);
            }
        }
        let btn_y = area.top() + 48.0;

        // The buttons stay in the first column. When they don't all
        // fit as words, Folder and Copy link become icon buttons, named on hover.
        let btn_rect = Rect::from_min_size(pos2(area.left(), btn_y), vec2(btn_w, 34.0));
        // `tight`: even with those two as icons, Locate and Download again don't both fit.
        let (compact, tight) = {
            let mut ws = vec![first];
            if row.missing {
                ws.push(widgets::button_width(ui, Some(Icon::Refresh), tr("menu.again")));
            }
            if refresh {
                ws.push(widgets::button_width(ui, Some(Icon::Edit), tr("menu.refresh")));
            }
            ws.push(widgets::button_width(ui, Some(Icon::Folder), tr("det.folder")));
            ws.push(widgets::button_width(ui, Some(Icon::Link), tr("det.copy")));
            let total: f32 = ws.iter().sum::<f32>() + 6.0 * (ws.len() - 1) as f32;
            // 86: two 34 px squares and the three gaps between four buttons.
            let tight = row.missing && ws[0] + ws[1] + 86.0 > btn_rect.width();
            (total > btn_rect.width(), tight)
        };
        ui.scope_builder(UiBuilder::new().max_rect(btn_rect).layout(Layout::left_to_right(Align::Center)), |ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            // The first button is Pause, Resume, Open or Locate by turns. It eases from one
            // into the next, width and all, so the buttons beside it don't jump.
            let (icon, label, kind, action) = if row.running {
                (Some(Icon::Pause), tr("det.pause"), Kind::Secondary, Action::Pause(vec![row.id]))
            } else if !completed {
                (Some(Icon::Play), tr(&row.start_key("det")), Kind::Primary, Action::Start(vec![row.id]))
            } else if row.missing {
                (Some(Icon::Search), tr("menu.locate"), Kind::Primary, Action::LocateFile(row.id))
            } else {
                (None, tr("det.open"), Kind::Primary, Action::OpenFile(row.id))
            };
            let target = widgets::button_width(ui, icon, label);
            let width = anim::smooth(ui.ctx(), Id::new(("det_first_w", row.id)), target, 16.0);
            let (_, t) = widgets::change_fade(ui.ctx(), Id::new(("det_first", row.id)), Id::new(&label).value(), ());
            if widgets::morph_button(ui, pal, icon, label, kind, width, anim::ease_in_out(t)).clicked() {
                self.actions.push(action);
            }
            if row.missing {
                let again = if tight {
                    widgets::icon_square_button(ui, pal, Icon::Refresh, tr("menu.again"), Kind::Secondary, true)
                } else {
                    widgets::icon_text_button(ui, pal, Icon::Refresh, tr("menu.again"), Kind::Secondary, true)
                };
                if again.clicked() {
                    self.actions.push(Action::Restart(vec![row.id]));
                }
            }
            // A refused or missing file usually needs a fresh link from the site.
            if refresh && widgets::icon_text_button(ui, pal, Icon::Edit, tr("menu.refresh"), Kind::Secondary, true).clicked() {
                self.actions.push(Action::RefreshLink(row.id));
            }
            let open = anim::ease_in_out(anim::timed_toggle(ui.ctx(), Id::new(("det_labels", row.id)), !compact, 0.25));
            if widgets::folding_button(ui, pal, Icon::Folder, tr("det.folder"), Kind::Secondary, open).clicked() {
                self.actions.push(Action::OpenFolder(row.id));
            }
            if widgets::folding_button(ui, pal, Icon::Link, tr("det.copy"), Kind::Secondary, open).clicked() {
                self.actions.push(Action::CopyLink(vec![row.id]));
            }
        });

        // Facts in the middle column, the speed graph in the third. In a narrow window, or
        // with the file gone, there is no graph and the facts take both.
        let graph_on = !row.missing && !narrow;
        let facts_w = if graph_on { col_w } else { right - sx };
        let parts_left = row.rec.segments.iter().filter(|s| !s.is_done()).count();
        let max = row.rec.connections;
        let seg_top = area.top() + 172.0 + extra;
        // Too short for the full map: a thin bar of the parts along the card's foot, under
        // every tab. A finished download has nothing left to show there.
        let thin_bar = !map && !completed && !row.rec.segments.is_empty();
        // At the finish the thin bar fades where it was.
        if !map {
            // Asked while it runs too, so that there is something to fade.
            if let (here @ 0.001.., Some((segments, size))) = leaving_parts(&ctx, row, completed) {
                let mut thin = painter.clone();
                thin.multiply_opacity(here);
                let bar = Rect::from_min_max(pos2(area.left(), area.bottom() - 3.0), pos2(right, area.bottom() + 2.0));
                widgets::paint_segments(&thin, &ctx, Id::new(("segs", row.id)), bar, &segments, size, pal, false, now);
            }
        }
        // The lists on the other tabs stop above that bar.
        let foot = area.bottom() - if thin_bar { 6.0 } else { 0.0 };
        if thin_bar {
            let bar = Rect::from_min_max(pos2(area.left(), area.bottom() - 3.0), pos2(right, area.bottom() + 2.0));
            widgets::paint_segments(&painter, &ctx, Id::new(("segs", row.id)), bar, &row.rec.segments, row.rec.total_size, pal, row.running, now);
            let pct = row.progress().map(|p| format!("{:.1}%", p * 100.0)).unwrap_or_else(|| util::NO_VALUE.into());
            let summary = trf("det.parts", &[("pct", &pct), ("n", &row.rec.segments.len())]);
            let spoken = format!("{}: {summary}", tr("det.map"));
            // A click makes the panel tall enough for the full map, where the window allows it.
            let screen = ui.ctx().screen_rect().height();
            let grows = screen >= SHORT_WINDOW && screen * 0.55 >= MAP_PANEL_H;
            let sense = if grows { Sense::click() } else { Sense::hover() };
            let tip = if grows { format!("{summary}\n{}", tr("det.map_open")) } else { summary };
            let hit = ui.interact(bar.expand2(vec2(0.0, 6.0)), Id::new(("det_thin_map", row.id)), sense).on_hover_text(tip);
            hit.widget_info(|| egui::WidgetInfo::labeled(if grows { egui::WidgetType::Button } else { egui::WidgetType::Label }, true, &spoken));
            if grows && hit.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                let mut s = self.settings.clone();
                s.details_h = MAP_PANEL_H;
                self.engine.update_settings(s.clone());
                self.settings = s;
            }
        }
        // Another tab: what it shows fades in (the underline slides meanwhile).
        let ft = widgets::switch_fade(&ctx, Id::new("det_tab_fade"), self.details_tab as u64, 0.2);
        let painter = {
            let mut p = painter.clone();
            p.multiply_opacity(ft);
            p
        };
        ui.multiply_opacity(ft);
        match self.details_tab {
            1 => {
                let bottom = if map { seg_top - 10.0 } else { foot };
                parts_table(ui, pal, row, Rect::from_min_max(pos2(sx, top), pos2(right, bottom)));
                if map {
                    self.segment_map(&painter, &ctx, pal, row, area, seg_top, completed, now);
                }
                return;
            }
            2 => {
                log_list(ui, pal, row.id, log, Rect::from_min_max(pos2(sx, top), pos2(right, foot)), thin_bar);
                return;
            }
            _ => {}
        }
        // Label, value, its colour, and more to say on hover.
        let mut facts: Vec<(&str, String, Color32, Option<String>)> = vec![
            (tr("det.link"), row.rec.url.clone(), pal.text, None),
            (tr("det.saved_to"), row.rec.path().display().to_string(), pal.text, None),
        ];
        // The page the link was on, by its title where the extension sent one.
        if !row.rec.page_url.is_empty() {
            let shown = if row.rec.page_title.is_empty() { &row.rec.page_url } else { &row.rec.page_title };
            facts.push((tr("det.from_page"), shown.clone(), pal.text, Some(row.rec.page_url.clone())));
        }
        if row.rec.watch {
            let said = match &row.rec.newer {
                Some(n) => super::super::i18n::trf("det.newer", &[("v", &n.tag)]),
                None => tr("det.watching").to_string(),
            };
            facts.push((tr("det.updates"), said, pal.text, None));
        }
        // What the mark can't say: what went wrong or what it is waiting for, and what to do.
        let hint = wait_note(row, &self.queues).map(|h| match expected {
            Some(e) => {
                let time = super::expect::when_text(e.finish, util::now_unix());
                format!("{h} {}", trf("det.exp", &[("time", &time)]))
            }
            None => h,
        });
        let with_hint = |what: String| hint.as_ref().map_or_else(|| what.clone(), |h| format!("{what}  ·  {h}"));
        if let Status::Failed(e) = &row.rec.status {
            // In plain words; the server's own message on hover (and in the Log tab).
            let said = with_hint(widgets::friendly_error(e));
            facts.push((tr("col.status"), said.clone(), pal.danger, Some(format!("{said}\n{e}"))));
        } else if row.missing {
            facts.push((tr("col.status"), with_hint(tr("list.missing").to_string()), pal.warning, None));
        } else if let Some(folder) = row.rec.unpacked_to.as_ref().filter(|_| row.unpacked) {
            facts.push((tr("col.status"), trf("tidy.into", &[("folder", folder)]), pal.text, None));
        } else if let Some(h) = &hint {
            facts.push((tr("col.status"), h.clone(), pal.text, None));
        }
        facts.push(
            // A stream or a video has no connections to count: its quality and what it is doing.
            if let Some((quality, stage, choice)) = row.rec.video.as_ref().map(|v| (&v.quality, &v.stage, v.choice)).or_else(|| row.rec.stream.as_ref().map(|s| (&s.quality, &s.stage, s.choice))) {
                let q = match (quality.as_str(), choice) {
                    ("audio", _) | ("", crate::model::StreamChoice::AudioOnly) => tr("add.media_audio").to_string(),
                    ("", crate::model::StreamChoice::Height(h)) => format!("{h}p"),
                    ("", crate::model::StreamChoice::Best) => tr("add.media_best").to_string(),
                    (q, _) => q.to_string(),
                };
                let what = match stage.as_str() {
                    _ if !row.running => "",
                    "video" => "det.st_video",
                    "audio" => "det.st_audio",
                    "joining" => "det.st_joining",
                    "remuxing" => "det.st_remuxing",
                    "finishing" => "det.st_finishing",
                    "converting" => "det.st_converting",
                    "starting" => "det.st_starting",
                    "updating yt-dlp" => "det.st_updating",
                    _ => "",
                };
                (tr("det.quality"), if what.is_empty() { q } else { format!("{q}  ·  {}", tr(what)) }, pal.text, None)
            } else {
                (
                    tr("det.connections"),
                    if row.running {
                        trf("det.conn_active", &[("active", &parts_left), ("max", &max)])
                    } else if completed {
                        // How many it used; "max" only means something while it can still run.
                        max.to_string()
                    } else {
                        trf("det.conn_max", &[("max", &max)])
                    },
                    pal.text,
                    None,
                )
            },
        );
        if completed {
            let when = row.rec.completed_at.map(short_datetime).unwrap_or_else(|| util::NO_VALUE.into());
            facts.push((tr("det.finished"), when, pal.text, None));
        } else {
            let resume = tr(if row.rec.segments.is_empty() && !row.rec.resumable {
                "det.not_checked"
            } else if row.rec.resumable {
                "det.supported"
            } else {
                "det.not_supported"
            });
            facts.push((tr("det.resume_support"), resume.to_string(), pal.text, None));
        }
        // A download with a time to be done by: that time, or that it won't make it.
        if let Some(by) = row.rec.finish_by.filter(|_| !completed) {
            let (key, col) = match row.rec.pace {
                crate::model::PaceState::Ok => ("pace.by", pal.text),
                crate::model::PaceState::Late => ("pace.late", pal.warning),
                crate::model::PaceState::SizeUnknown => ("pace.unknown", pal.warning),
            };
            facts.push(("", trf(key, &[("when", &short_datetime(by))]), col, None));
        }
        if let Some((text, col)) = checksum_line(pal, row) {
            facts.push((tr("det.checksum"), text, col, row.rec.checksum.as_ref().map(|h| trf("det.ck_tip", &[("hash", h)]))));
        }
        if let Some(sig) = row.rec.signature.as_ref().filter(|_| completed && !row.missing) {
            let (text, col) = match sig {
                Signature::Signed(who) => (trf("sig.by", &[("name", who)]), pal.text),
                Signature::Untrusted(who) => (trf("sig.untrusted", &[("name", who)]), pal.warning),
                Signature::Unsigned => (tr("sig.none").to_string(), pal.text_dim),
                Signature::Broken => (tr("sig.broken").to_string(), pal.danger),
            };
            // A sentence of its own, so it takes the whole line.
            facts.push(("", text.clone(), col, Some(text)));
        }
        let label_w = 84.0;
        // The facts cross-fade when the download's state changes: lines come and go and their
        // values change together, and rows would otherwise jump.
        let state = Id::new((std::mem::discriminant(&row.rec.status), row.running, row.missing, facts.len())).value();
        let lines: Vec<(String, String, Color32)> = facts.iter().map(|(k, v, c, _)| (k.to_string(), v.clone(), *c)).collect();
        let (old, t) = widgets::change_fade(&ctx, Id::new(("det_facts", row.id)), state, lines);
        let (out, into) = widgets::swap_alpha(t);
        if let Some(old) = old {
            let mut ghost = painter.clone();
            ghost.multiply_opacity(out);
            let mut y = top + 4.0;
            for (k, v, col) in &old {
                let x = if k.is_empty() { sx } else { sx + label_w };
                if !k.is_empty() {
                    paint_text(&ghost, pos2(sx, y), Align2::LEFT_TOP, k, 12.0, pal.text_dim, label_w - 6.0);
                }
                // The status sentence may take two lines, as it did.
                let room = sx + facts_w - x;
                // Cut as it was while it stood there.
                let text = if k == tr("col.status") { v.clone() } else { widgets::elide_middle(&ghost, v, 12.0, room) };
                let mut job = egui::text::LayoutJob::simple(text, FontId::proportional(12.0), *col, room);
                job.wrap.max_rows = if k == tr("col.status") { 2 } else { 1 };
                let galley = ghost.layout_job(job);
                let rows = galley.rows.len().max(1);
                ghost.galley(pos2(x, y), galley, *col);
                y += 18.0 + (rows - 1) as f32 * 15.0;
            }
        }
        // For the facts only: the graph and the parts map below keep their own.
        let fading = {
            let mut p = painter.clone();
            // Never quite gone while nothing is leaving.
            p.multiply_opacity(if t < 1.0 { into } else { 1.0 });
            p
        };
        let mut y = top + 4.0;
        for (i, (k, v, col, tip)) in facts.iter().enumerate() {
            let labelled = !k.is_empty();
            let a = labelled.then(|| paint_text(&fading, pos2(sx, y), Align2::LEFT_TOP, k, 12.0, pal.text_dim, label_w - 6.0));
            let mut x = if labelled { sx + label_w } else { sx };
            if let Some(ok) = row.rec.checksum_ok.filter(|_| *k == tr("det.checksum") && row.rec.checksum.is_some()) {
                // Stamps in when the check finishes (the list's mark does the same).
                let st = widgets::appear_t(&ctx, Id::new(("ck_stamp_det", row.id)), Some(ok), now);
                let scale = if ok && st < 1.0 { anim::ease_out_back(st).max(0.05) } else { 1.0 };
                widgets::paint_mark(&fading, pos2(x + 4.5, y + 8.0), 9.0 * scale, ok, *col);
                x += 15.0;
            }
            let room = sx + facts_w - x;
            // What it is waiting for, or what went wrong, is a sentence: it may take two lines.
            let (shown, b, rows) = if *k == tr("col.status") {
                let mut job = egui::text::LayoutJob::simple(v.clone(), FontId::proportional(12.0), *col, room);
                job.wrap.max_rows = 2;
                let galley = fading.layout_job(job);
                let shown = if galley.elided { String::new() } else { v.clone() };
                let b = Rect::from_min_size(pos2(x, y), galley.size());
                let rows = galley.rows.len().max(1);
                fading.galley(b.min, galley, *col);
                (shown, b, rows)
            } else {
                let shown = widgets::elide_middle(&fading, v, 12.0, room);
                let b = paint_text(&fading, pos2(x, y), Align2::LEFT_TOP, &shown, 12.0, *col, room);
                (shown, b, 1)
            };
            y += 18.0 + (rows - 1) as f32 * 15.0;
            let whole = a.map_or(b, |a| a.union(b));
            let spoken = if labelled { format!("{k}: {v}") } else { v.clone() };
            widgets::a11y_label(ui, whole, Id::new(("a11y_fact", row.id, i)), spoken);
            let hint = tip.clone().or_else(|| (shown != *v).then(|| v.clone()));
            if let Some(hint) = hint {
                ui.interact(b, Id::new(("det_fact_tip", i)), Sense::hover()).on_hover_text(hint);
            }
        }

        // Speed graph (leaves room for the hide button in the corner)
        if graph_on {
            let low = (area.top() + 154.0 + extra).min(area.bottom() - if thin_bar { 8.0 } else { 0.0 });
            let graph = Rect::from_min_max(pos2(sx + col_w + COL_GAP, top), pos2(right, low));
            // The tightest of the limits on it: its own, its queue's, the overall or timed one.
            let overall = self.engine.timed_limit_now().map(|(kbps, ..)| kbps).or_else(|| self.settings.speed_limit_enabled.then_some(self.settings.speed_limit_kbps));
            let queue = self.queues.iter().find(|q| Some(q.id) == row.rec.queue_id).map(|q| q.speed_limit_kbps);
            let limit = [Some(row.rec.speed_limit_kbps), queue, overall].into_iter().flatten().filter(|k| *k > 0).min();
            let took = row.rec.active_time();
            // Also for one that is stopped: what it has managed so far.
            let average = (!row.running && took > 0.0 && row.downloaded > 0).then(|| (row.downloaded as f64 / took, took.round().max(1.0) as u64));
            let hover = ui.interact(graph, Id::new(("det_graph", row.id)), Sense::hover());
            let said = widgets::paint_graph(
                &painter,
                &ctx,
                Id::new(("graph", row.id)),
                graph,
                widgets::Graph {
                    history,
                    since_sample,
                    active: row.running,
                    limit: limit.map(|k| k as f32 * 1024.0),
                    average,
                    finished: completed,
                    hover: hover.hover_pos(),
                },
                pal,
                now,
            );
            hover.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, &said));
        }

        if map {
            self.segment_map(&painter, &ctx, pal, row, area, seg_top, completed, now);
        }
    }

    /// Info · Connections · Log, at the top of the area they switch (from `left`, centred on `y`).
    fn details_tabs(&mut self, ui: &mut Ui, pal: &Palette, left: f32, y: f32) {
        let ctx = ui.ctx().clone();
        let painter = ui.painter().clone();
        let labels = [tr("det.tab_info"), tr("det.tab_parts"), tr("det.tab_log")];
        let font = FontId::proportional(12.5);
        let widths: Vec<f32> = labels.iter().map(|l| painter.layout_no_wrap(l.to_string(), font.clone(), pal.text).size().x).collect();
        let gap = 16.0;
        let mut x = left;
        let mut xs = Vec::new();
        for (i, label) in labels.iter().enumerate() {
            let r = Rect::from_min_size(pos2(x, y - 11.0), vec2(widths[i], 22.0));
            let selected = self.details_tab == i;
            let resp = ui
                .interact(r.expand2(vec2(6.0, 0.0)), Id::new(("det_tab", i)), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, selected, *label));
            if resp.has_focus() {
                super::widgets::focus_ring(&painter, r.expand2(vec2(4.0, 0.0)), super::widgets::RADIUS, pal);
            }
            if resp.clicked() {
                self.set_details_tab(i);
            }
            let h = anim::bool_anim(&ctx, Id::new(("det_tab_h", i)), resp.hovered(), 18.0);
            let col = if selected { pal.text } else { anim::lerp_color(pal.text_faint, pal.text, h * 0.6) };
            painter.text(pos2(x, y), Align2::LEFT_CENTER, *label, font.clone(), col);
            xs.push(x);
            x += widths[i] + gap;
        }
        // The underline slides to the chosen tab.
        let sel = self.details_tab.min(labels.len() - 1);
        let ux = anim::smooth(&ctx, Id::new("det_tab_ux"), xs[sel], 16.0);
        let uw = anim::smooth(&ctx, Id::new("det_tab_uw"), widths[sel], 16.0);
        painter.rect_filled(Rect::from_min_size(pos2(ux, y + 9.0), vec2(uw, 2.0)), 1.0, pal.accent);
    }

    #[allow(clippy::too_many_arguments)]
    fn segment_map(&self, painter: &egui::Painter, ctx: &Context, pal: &Palette, row: &RowData, area: Rect, seg_top: f32, completed: bool, now: f64) {
        let painter = painter.clone();
        let ctx = ctx.clone();
        // A finished download has no parts left, and its row already says how it went: the map
        // as it last was fades out.
        let (here, was) = leaving_parts(&ctx, row, completed);
        if completed {
            if let Some((segments, size)) = was.filter(|_| here > 0.0) {
                let mut map = painter.clone();
                map.multiply_opacity(here);
                paint_text(&map, pos2(area.left(), seg_top), Align2::LEFT_TOP, tr("det.map"), 12.0, pal.text_faint, 260.0);
                let bar = Rect::from_min_max(pos2(area.left(), seg_top + 20.0), pos2(area.right(), seg_top + 36.0));
                widgets::paint_segments(&map, &ctx, Id::new(("segs", row.id)), bar, &segments, size, pal, false, now);
            }
            return;
        }
        paint_text(&painter, pos2(area.left(), seg_top), Align2::LEFT_TOP, tr("det.map"), 12.0, pal.text_faint, 260.0);
        let bar = Rect::from_min_max(pos2(area.left(), seg_top + 20.0), pos2(area.right(), seg_top + 36.0));
        if row.rec.segments.is_empty() && !row.running {
            painter.text(bar.center(), Align2::CENTER_CENTER, tr("det.map_empty"), egui::FontId::proportional(11.0), pal.text_faint);
        } else {
            // Same cross-fade as the list row, from the connecting signal to the parts map.
            let waiting = row.rec.status == Status::Connecting && row.downloaded == 0;
            let wait = anim::ease_in_out(anim::timed_toggle(&ctx, Id::new(("wait", row.id)), waiting, 0.2));
            if wait < 1.0 {
                let mut map = painter.clone();
                map.multiply_opacity(1.0 - wait);
                let pct = row.progress().map(|p| format!("{:.1}%", p * 100.0)).unwrap_or_else(|| util::NO_VALUE.into());
                let summary = trf("det.parts", &[("pct", &pct), ("n", &row.rec.segments.len())]);
                paint_text(&map, pos2(area.right(), seg_top), Align2::RIGHT_TOP, &summary, 12.0, pal.text_dim, 260.0);
                widgets::paint_segments(&map, &ctx, Id::new(("segs", row.id)), bar, &row.rec.segments, row.rec.total_size, pal, row.running, now);
            }
            if wait > 0.0 {
                // Its track fades so the map shows through; the map's line is 4 high.
                widgets::paint_waiting(&painter, bar, pal.accent, anim::fade(pal.track, wait), now, 1.0, wait, 4.0);
            }
        }
    }
}

/// The parts a download last had before it finished, and how much of them still shows (1
/// while it runs, then down to 0).
fn leaving_parts(ctx: &Context, row: &RowData, completed: bool) -> (f32, Option<(Vec<crate::model::Segment>, Option<u64>)>) {
    let id = Id::new(("parts_were", row.id));
    let here = anim::ease_in_out(anim::timed_toggle(ctx, id, !completed, 0.35));
    if !completed {
        ctx.data_mut(|d| d.insert_temp(id.with("parts"), (row.rec.segments.clone(), row.rec.total_size)));
        return (here, None);
    }
    (here, ctx.data(|d| d.get_temp(id.with("parts"))))
}

/// A quiet "nothing here" in the middle of an area: an icon over one line of text.
fn empty_state(painter: &egui::Painter, pal: &Palette, region: Rect, icon: Icon, text: &str) {
    let c = region.center();
    widgets::paint_icon(painter, pos2(c.x, c.y - 12.0), 18.0, icon, pal.text_faint);
    paint_text(painter, pos2(c.x, c.y + 12.0), Align2::CENTER_CENTER, text, 12.0, pal.text_faint, region.width() - 16.0);
}

/// A date and time as the list's Added column shows it.
pub(super) fn short_datetime(ts: i64) -> String {
    chrono::DateTime::from_timestamp(ts, 0)
        .map(|d| {
            let fmt = if crate::i18n::current() == crate::i18n::Language::En { "%b %d, %H:%M" } else { "%Y-%m-%d %H:%M" };
            d.with_timezone(&chrono::Local).format(fmt).to_string()
        })
        .unwrap_or_default()
}

/// Why a download that isn't running is waiting, and what starts it (for the details panel):
/// waiting for a free slot in a running queue, in a queue that starts at a set time, in a
/// queue that isn't running, not started yet, or paused part-way; for a failed one, what to
/// do next. None while it's running or once it's finished.
fn wait_note(row: &RowData, queues: &[crate::model::Queue]) -> Option<String> {
    if row.running {
        return None;
    }
    if row.missing {
        return Some(tr("det.missing_hint").to_string());
    }
    // Failed: what to do about it (what went wrong is already in red on the left).
    if let Status::Failed(e) = &row.rec.status {
        return Some(if matches!(widgets::error_kind(e), Some("err.denied" | "err.gone")) {
            tr("det.fail_refresh").to_string()
        } else if row.retry_at.is_some() {
            tr("det.fail_auto").to_string()
        } else if row.downloaded > 0 {
            tr("det.fail_retry_resume").to_string()
        } else {
            tr("det.fail_retry").to_string()
        });
    }
    if row.rec.status != Status::Stopped {
        return None;
    }
    if let Some(at) = row.rec.start_at {
        return Some(trf("det.wait_at", &[("time", &util::clock_time(at))]));
    }
    let queue = row.rec.queue_id.and_then(|id| queues.iter().find(|q| q.id == id));
    if let Some(q) = queue {
        let name = q.display_name();
        if row.waiting {
            return Some(trf("det.wait_slot", &[("queue", &name)]));
        }
        if q.schedule.enabled && !q.active && row.downloaded == 0 {
            let time = format!("{:02}:{:02}", q.schedule.start_h, q.schedule.start_m);
            return Some(trf("det.wait_sched", &[("queue", &name), ("time", &time)]));
        }
    }
    if row.downloaded > 0 {
        let pct = row.progress().map(|f| format!("{:.0}%", f * 100.0)).unwrap_or_else(|| util::format_size(row.downloaded));
        return Some(trf("det.wait_paused", &[("done", &pct)]));
    }
    Some(match queue {
        Some(q) => trf("det.wait_queue", &[("queue", &q.display_name())]),
        None => tr("det.wait_start").to_string(),
    })
}

/// The details panel's checksum line: what the file is checked against, and the result.
fn checksum_line(pal: &Palette, row: &RowData) -> Option<(String, Color32)> {
    let r = &row.rec;
    let completed = r.status == Status::Completed;
    let Some(hash) = &r.checksum else {
        return completed.then(|| (tr("det.ck_none").to_string(), pal.text_faint));
    };
    let what = super::dialogs::checksum_what(crate::checksum::algo_name(hash), r.checksum_source.as_ref());
    Some(match r.checksum_ok {
        Some(true) => (trf("det.ck_ok", &[("what", &what)]), pal.success),
        Some(false) => (trf("det.ck_bad", &[("what", &what)]), pal.danger),
        None if r.checksum_checking => (trf("det.ck_checking", &[("what", &what)]), pal.text_dim),
        None => (trf("det.ck_pending", &[("what", &what)]), pal.text_dim),
    })
}

/// Connections tab: one line per part, with its byte range, progress and state.
fn parts_table(ui: &mut Ui, pal: &Palette, row: &RowData, region: Rect) {
    let painter = ui.painter().clone();
    let segs = &row.rec.segments;
    if segs.is_empty() {
        let msg = if row.rec.status == Status::Completed { tr("det.parts_done") } else { tr("det.parts_none") };
        empty_state(&painter, pal, region, Icon::Hash, msg);
        return;
    }
    // Columns: part, range, progress bar + percent, state. A narrow panel (small window or
    // large interface size) draws them closer instead of losing the last one.
    let k = (region.width() / 520.0).min(1.0);
    let cols = [0.0, 52.0, 250.0, 420.0].map(|x: f32| (x * k).floor());
    let bar_w = (110.0 * k).floor();
    let heads = [tr("det.col_part"), tr("det.col_range"), tr("det.col_progress"), tr("det.col_state")];
    for (x, h) in cols.iter().zip(heads) {
        paint_text(&painter, pos2(region.left() + x, region.top()), Align2::LEFT_TOP, h, 11.0, pal.text_faint, 160.0);
    }
    let mut list = Rect::from_min_max(pos2(region.left(), region.top() + 20.0), region.max);
    // More parts than fit: a strip under them is the arrow's, so it covers neither a row nor
    // the part bar below.
    if segs.len() as f32 * (20.0 + ui.spacing().item_spacing.y) > list.height() + ui.spacing().item_spacing.y {
        list.max.y -= 20.0;
    }
    ui.scope_builder(UiBuilder::new().max_rect(list), |ui| {
        let cue = Id::new(("parts_cue", row.id));
        let mut sa = ScrollArea::vertical().id_salt(("parts", row.id)).auto_shrink([false, false]);
        if let Some(y) = widgets::take_scroll_jump(ui.ctx(), cue) {
            sa = sa.vertical_scroll_offset(y);
        }
        let out = sa.show(ui, |ui| {
            for (i, s) in segs.iter().enumerate() {
                let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 20.0), Sense::hover());
                let p = ui.painter();
                let y = r.center().y;
                let at = |k: usize| pos2(r.left() + cols[k], y);
                paint_text(p, at(0), Align2::LEFT_CENTER, &format!("{}", i + 1), 12.0, pal.text_dim, 44.0);
                let end = if s.is_open() { tr("list.unknown").to_string() } else { util::format_size(s.end) };
                paint_text(p, at(1), Align2::LEFT_CENTER, &format!("{} – {}", util::format_size(s.start), end), 12.0, pal.text_dim, cols[2] - cols[1] - 8.0);
                let len = s.end.saturating_sub(s.start);
                let frac = if s.is_done() { 1.0 } else if len > 0 && !s.is_open() { (s.downloaded as f32 / len as f32).clamp(0.0, 1.0) } else { 0.0 };
                // The same bar as the list's: chevrons on a part at work, an outline on one
                // that stopped part-way.
                let bar = Rect::from_min_size(pos2(r.left() + cols[2], y - 3.0), vec2(bar_w, 6.0));
                let col = if s.is_done() { pal.success } else { pal.accent };
                let live = s.is_done() || (row.running && s.downloaded > 0);
                let working = segs.iter().filter(|s| !s.is_done() && s.downloaded > 0).count().max(1);
                let pace = if row.running && !s.is_done() { widgets::flow_pace(row.speed / working as f64) } else { 0.0 };
                let look = widgets::Look { pace, hole: pal.surface, broken: 0.0 };
                let id = Id::new(("part_bar", row.id, s.start));
                // A part finishing turns green rather than switching to it.
                let col = anim::smooth_color(ui.ctx(), id.with("col"), col, 8.0);
                widgets::paint_progress(p, ui.ctx(), id, bar, Some(frac), col, pal.track, live, ui.input(|i| i.time), 1.0, look);
                paint_text(p, pos2(bar.right() + 8.0, y), Align2::LEFT_CENTER, &format!("{:.0}%", frac * 100.0), 12.0, pal.text_dim, 44.0);
                let (state, scol) = if s.is_done() {
                    (tr("det.part_done"), pal.success)
                } else if row.running && s.downloaded > 0 {
                    (tr("det.part_active"), pal.accent)
                } else {
                    (tr("det.part_waiting"), pal.text_faint)
                };
                let (old, t) = widgets::change_fade(ui.ctx(), id.with("state"), Id::new(state).value(), (state, scol));
                let (out, into) = widgets::swap_alpha(t);
                if let Some((was, col)) = old {
                    paint_text(p, at(3), Align2::LEFT_CENTER, was, 12.0, anim::fade(col, out), 120.0);
                }
                paint_text(p, at(3), Align2::LEFT_CENTER, state, 12.0, anim::fade(scol, if t < 1.0 { into } else { 1.0 }), 120.0);
                let spoken = trf("det.part_a11y", &[("n", &(i + 1)), ("from", &util::format_size(s.start)), ("to", &end), ("pct", &format!("{:.0}", frac * 100.0)), ("state", &state)]);
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, &spoken));
            }
        });
        let below = list.bottom() + 9.0;
        widgets::scroll_cue(ui, pal, cue, out.inner_rect, out.state.offset.y, out.content_size.y, pal.surface, 10.0, 28.0, below);
    });
}

/// Log tab: this session's events for the download, newest at the bottom.
/// Width of the Log tab's time column ("23:59:59" and a gap).
const TIME_W: f32 = 58.0;

fn log_list(ui: &mut Ui, pal: &Palette, id: u64, log: &[(i64, LogEntry)], region: Rect, bar_below: bool) {
    if log.is_empty() {
        empty_state(ui.painter(), pal, region, Icon::CatDocument, tr("det.log_empty"));
        return;
    }
    ui.scope_builder(UiBuilder::new().max_rect(region), |ui| {
        let cue = Id::new(("log_cue", id));
        let mut sa = ScrollArea::vertical().id_salt(("log", id)).auto_shrink([false, false]).stick_to_bottom(true);
        if let Some(y) = widgets::take_scroll_jump(ui.ctx(), cue) {
            sa = sa.vertical_scroll_offset(y);
        }
        let out = sa.show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 3.0;
            for (t, e) in log {
                let (text, col) = log_text(pal, e);
                let time = chrono::DateTime::from_timestamp(*t, 0)
                    .map(|d| d.with_timezone(&chrono::Local).format("%H:%M:%S").to_string())
                    .unwrap_or_default();
                // The time in the same font as the message (a monospace font sits on a different
                // baseline), in a fixed-width column so the messages line up.
                ui.horizontal_top(|ui| {
                    ui.allocate_ui_with_layout(vec2(TIME_W, 0.0), Layout::left_to_right(Align::TOP), |ui| {
                        ui.set_min_width(TIME_W);
                        ui.label(RichText::new(time).size(12.0).color(pal.text_faint));
                    });
                    ui.add(egui::Label::new(RichText::new(text).size(12.0).color(col)).wrap());
                });
            }
        });
        // Scrolled up from the newest line: the arrow (in the panel's bottom margin, so it
        // covers no line) takes you back down. With the part bar there, it sits above that.
        let below = out.inner_rect.bottom() + if bar_below { -11.0 } else { 9.0 };
        widgets::scroll_cue(ui, pal, cue, out.inner_rect, out.state.offset.y, out.content_size.y, pal.surface, 10.0, 28.0, below);
    });
}

impl App {
    /// Switches the details panel's tab and remembers it.
    pub(crate) fn set_details_tab(&mut self, tab: usize) {
        self.details_tab = tab;
        if self.settings.details_tab != tab {
            let mut s = self.settings.clone();
            s.details_tab = tab;
            self.engine.update_settings(s.clone());
            self.settings = s;
        }
    }
}

/// A log entry in words, and its colour.
fn log_text(pal: &Palette, e: &LogEntry) -> (String, Color32) {
    match e {
        LogEntry::Added => (tr("log.added").into(), pal.text_dim),
        LogEntry::Started => (tr("log.started").into(), pal.text_dim),
        LogEntry::Info { size, resumable, parts } => {
            let size = size.map(util::format_size).unwrap_or_else(|| tr("list.unknown").into());
            let resume = tr(if *resumable { "log.resumable" } else { "log.not_resumable" });
            (trf("log.info", &[("size", &size), ("resume", &resume), ("n", parts)]), pal.text_dim)
        }
        LogEntry::Retry { part, error } => (trf("log.retry", &[("part", part), ("error", error)]), pal.warning),
        LogEntry::Throttled { conns } => (trf("log.throttled", &[("n", conns)]), pal.warning),
        LogEntry::SlowRestart { part } => (trf("log.slow", &[("part", part)]), pal.warning),
        LogEntry::SourceDropped { host } => (trf("log.source_dropped", &[("host", host)]), pal.warning),
        LogEntry::Paused => (tr("log.paused").into(), pal.text_dim),
        LogEntry::Finished => (tr("log.finished").into(), pal.success),
        LogEntry::Failed(err) => (trf("log.failed", &[("error", err)]), pal.danger),
        LogEntry::NetworkLost => (tr("log.network").into(), pal.warning),
        LogEntry::DiskFull => (tr("log.disk_full").into(), pal.warning),
        LogEntry::ChecksumFound { hash, source } => {
            let what = super::dialogs::checksum_what(crate::checksum::algo_name(hash), Some(source));
            (trf("log.ck_found", &[("what", &what)]), pal.text_dim)
        }
        LogEntry::ChecksumChecked(true) => (tr("log.ck_ok").into(), pal.success),
        LogEntry::ChecksumChecked(false) => (tr("log.ck_bad").into(), pal.danger),
        LogEntry::Scanned(ScanResult::Clean) => (tr("log.scan_clean").into(), pal.success),
        LogEntry::Scanned(ScanResult::Threat) => (tr("log.scan_threat").into(), pal.danger),
        LogEntry::Scanned(ScanResult::Unavailable) => (tr("log.scan_na").into(), pal.text_faint),
        LogEntry::RetryLater { attempt, max, minutes } => {
            (trf("log.retry_later", &[("n", minutes), ("k", attempt), ("max", max)]), pal.warning)
        }
        LogEntry::Reopened => (tr("log.reopened").into(), pal.text_faint),
        LogEntry::Extracted { files, folder } => (trf("log.extracted", &[("n", files), ("folder", folder)]), pal.success),
        LogEntry::ExtractFailed(e) => (trf("log.extract_failed", &[("error", e)]), pal.danger),
        LogEntry::ExtractSkipped => (tr("log.extract_skipped").into(), pal.warning),
        LogEntry::ArchiveDeleted => (tr("log.archive_deleted").into(), pal.text_dim),
        LogEntry::ServerFileChanged => (tr("log.server_changed").into(), pal.warning),
        LogEntry::Mp4Saved => (tr("log.mp4_saved").into(), pal.success),
        LogEntry::Mp4Kept(e) => (trf("log.mp4_kept", &[("error", e)]), pal.warning),
    }
}

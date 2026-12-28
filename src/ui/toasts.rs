use super::anim::{self, fade, lerp_color};
use super::theme::Palette;
use super::widgets::Icon;
use egui::{pos2, vec2, Align2, Area, Context, CursorIcon, FontId, Id, LayerId, Order, Rect, Sense, Stroke, StrokeKind};

#[derive(Clone, Copy, PartialEq)]
pub enum ToastKind {
    Info,
    Success,
    Error,
}

/// What a toast button does; the app picks these up with `take_triggered`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ToastAction {
    /// Put back the downloads of an undo batch.
    Undo(u64),
    OpenFile(u64),
    OpenFolder(u64),
    /// Open the page of the release the update check found.
    OpenUpdate,
    /// Show the Completed view (on a grouped "n downloads finished").
    ShowCompleted,
    /// Download it again (a checksum mismatch).
    Restart(u64),
    /// Ask to delete it with its file (a checksum mismatch).
    AskDelete(u64),
    /// Open the details panel on its Log tab (a failure).
    ShowLog(u64),
    /// Open the folder a download's zip was unpacked into.
    OpenExtracted(u64),
    /// Take back a download started without the dialog: remove it and its file.
    CancelAdded(u64),
    /// Open Settings → About with the release notes unfolded (after an update).
    WhatsNew,
    /// Download the newer version of a watched download.
    GetNewer(u64),
    /// Copy the SHA-256 that was worked out after something else had been copied.
    CopyHash,
    /// Unpair the phone that just paired (its id as a number).
    Unpair(u64),
}

struct Toast {
    /// Toasts of one group (e.g. "finished") merge while they are showing.
    group: Option<&'static str>,
    count: usize,
    id: u64,
    text: String,
    /// A smaller second line, up to two rows (wrapped).
    detail: Option<String>,
    kind: ToastKind,
    /// When it appeared: drives the slide-in and fade-in.
    born: f64,
    /// Time spent under the pointer, which doesn't count toward `life`. Kept apart from
    /// `born`, so hovering a toast while it slides in doesn't freeze it half-way.
    paused: f64,
    life: f64,
    dismissed: Option<f64>,
    actions: Vec<(String, ToastAction)>,
}

impl Toast {
    /// How long it has counted down (time on screen, not counting time under the pointer).
    fn elapsed(&self, now: f64) -> f64 {
        now - self.born - self.paused
    }
}

#[derive(Default)]
pub struct Toasts {
    list: Vec<Toast>,
    next: u64,
    triggered: Vec<ToastAction>,
}

const LIFE: f64 = 4.5;
/// Toasts with buttons stay longer, so there is time to use them.
const ACTION_LIFE: f64 = 7.0;
const W: f32 = 350.0;
const H: f32 = 58.0;
/// Height with a row of buttons under the text.
const H_ACTIONS: f32 = 92.0;

impl Toasts {
    /// Closes the toasts whose buttons act on download `id` (it was just removed), such as
    /// "Finished" with Open and Show in folder after an Undo.
    pub fn dismiss_for(&mut self, id: u64, now: f64) {
        for t in &mut self.list {
            let about = t.actions.iter().any(|(_, a)| {
                matches!(a, ToastAction::OpenFile(i) | ToastAction::OpenFolder(i) | ToastAction::Restart(i) | ToastAction::AskDelete(i)
                    | ToastAction::ShowLog(i) | ToastAction::OpenExtracted(i) | ToastAction::CancelAdded(i) if *i == id)
            });
            if about && t.dismissed.is_none() {
                t.dismissed = Some(now);
            }
        }
    }

    pub fn push(&mut self, text: impl Into<String>, kind: ToastKind, now: f64) {
        self.push_with(text, kind, now, Vec::new());
    }

    /// A toast with buttons (shown right-aligned under the text).
    pub fn push_with(&mut self, text: impl Into<String>, kind: ToastKind, now: f64, actions: Vec<(String, ToastAction)>) {
        self.next += 1;
        let life = if actions.is_empty() { LIFE } else { ACTION_LIFE };
        self.list.push(Toast { id: self.next, text: text.into(), detail: None, kind, born: now, paused: 0.0, life, dismissed: None, actions, group: None, count: 1 });
        let live = self.list.iter().filter(|t| t.dismissed.is_none()).count();
        if live > 4 {
            if let Some(t) = self.list.iter_mut().find(|t| t.dismissed.is_none()) {
                t.dismissed = Some(now);
            }
        }
    }

    /// Like `push_with`, but merges into a toast of the same `group` that is still showing
    /// (shown in the last 6 s): that one then counts the items, says `many(n)`, offers
    /// `many_actions` and stays a while longer. Several downloads finishing together make one
    /// "3 downloads finished" instead of a stack.
    #[allow(clippy::too_many_arguments)]
    pub fn push_grouped(
        &mut self,
        group: &'static str,
        text: impl Into<String>,
        kind: ToastKind,
        now: f64,
        actions: Vec<(String, ToastAction)>,
        many: impl Fn(usize) -> String,
        many_actions: Vec<(String, ToastAction)>,
    ) {
        if let Some(t) = self.list.iter_mut().find(|t| t.dismissed.is_none() && t.group == Some(group) && t.elapsed(now) < 6.0) {
            t.count += 1;
            t.text = many(t.count);
            t.actions = many_actions;
            t.life = t.elapsed(now) + ACTION_LIFE;
            return;
        }
        self.push_with(text, kind, now, actions);
        if let Some(t) = self.list.last_mut() {
            t.group = Some(group);
        }
    }

    /// Gives the toast just pushed a second line, and a little longer on screen to read it.
    pub fn set_detail(&mut self, detail: impl Into<String>) {
        if let Some(t) = self.list.last_mut() {
            t.detail = Some(detail.into());
            t.life += 3.0;
        }
    }

    /// Buttons clicked since the last call.
    pub fn take_triggered(&mut self) -> Vec<ToastAction> {
        std::mem::take(&mut self.triggered)
    }

    /// `lift`: height to keep clear above the status bar (the details panel).
    pub fn show(&mut self, ctx: &Context, pal: &Palette, now: f64, lift: f32) {
        let dt = ctx.input(|i| i.unstable_dt).clamp(0.0, 0.1) as f64;
        for t in &mut self.list {
            if t.dismissed.is_none() && t.elapsed(now) > t.life {
                t.dismissed = Some(now);
            }
        }
        self.list
            .retain(|t| t.dismissed.is_none_or(|d| anim::progress(now, d, 0.35) < 1.0));
        if self.list.is_empty() {
            return;
        }
        // Sliding in or out runs at the display's refresh rate; the countdown bar in between
        // only needs live pacing (60 fps), not 120+ for the toast's whole life.
        let moving = self.list.iter().any(|t| t.dismissed.is_some() || anim::progress(now, t.born, 0.5) < 1.0);
        if moving {
            anim::request_frame(ctx);
        } else {
            anim::request_live_frame(ctx);
        }

        let painter = ctx.layer_painter(LayerId::new(Order::Tooltip, Id::new("toasts")));
        let screen = ctx.screen_rect();
        let mut y = screen.bottom() - 44.0 - lift;

        let one_row = painter.layout_no_wrap("Ag".into(), FontId::proportional(14.0), pal.text).size().y;
        for t in self.list.iter_mut().rev() {
            // The message wraps to a second line rather than losing its end (often the file
            // name), and the toast grows to fit.
            let mut job = egui::text::LayoutJob::single_section(t.text.clone(), egui::TextFormat::simple(FontId::proportional(14.0), pal.text));
            job.wrap = egui::text::TextWrapping { max_width: W - 70.0, max_rows: 2, break_anywhere: false, overflow_character: Some('…') };
            let title = painter.layout_job(job);
            let extra = (title.size().y - one_row).max(0.0);
            let title_h = title.size().y;
            // The reason under the message (one or two lines); the toast is as tall as its text.
            let detail = t.detail.as_ref().map(|d| {
                let mut job = egui::text::LayoutJob::single_section(d.clone(), egui::TextFormat::simple(FontId::proportional(12.0), pal.text_dim));
                job.wrap = egui::text::TextWrapping { max_width: W - 70.0, max_rows: 2, break_anywhere: false, overflow_character: Some('…') };
                painter.layout_job(job)
            });
            let base = if t.actions.is_empty() { H } else { H_ACTIONS };
            let h = match &detail {
                Some(g) => base.max(24.0 + extra / 2.0 + title_h / 2.0 + 3.0 + g.size().y + if t.actions.is_empty() { 16.0 } else { 46.0 }),
                None => base + extra,
            };
            let inn = anim::ease_out_cubic(anim::progress(now, t.born, 0.4));
            let out = t.dismissed.map_or(0.0, |d| anim::ease_in_out(anim::progress(now, d, 0.35)));
            let target = y - h;
            y -= (h + 10.0) * (1.0 - out);
            // Toasts restack smoothly when one above or below leaves.
            let sy = anim::smooth(ctx, Id::new(("toast_y", t.id)), target, 14.0);
            let x = screen.right() - 16.0 - W + (1.0 - inn) * (W + 40.0) + out * (W + 40.0);
            let alpha = anim::progress(now, t.born, 0.2) * (1.0 - out);
            let rect = Rect::from_min_size(pos2(x, sy), vec2(W, h));

            // An interactive area under the painted toast, so clicks don't reach the list below.
            let live = t.dismissed.is_none();
            let mut body_clicked = false;
            let mut hovered = false;
            let mut focused: Option<Option<usize>> = None;
            let mut button_rects = Vec::new();
            if live {
                let mut bx = rect.right() - 14.0;
                for (label, _) in t.actions.iter().rev() {
                    let w = painter.layout_no_wrap(label.clone(), FontId::proportional(12.0), pal.text).size().x + 24.0;
                    button_rects.push(Rect::from_min_size(pos2(bx - w, rect.bottom() - 40.0), vec2(w, 28.0)));
                    bx -= w + 8.0;
                }
                button_rects.reverse();
                let area = Area::new(Id::new(("toast_area", t.id))).order(Order::Tooltip).fixed_pos(rect.min).interactable(true);
                area.show(ctx, |ui| {
                    ui.set_min_size(rect.size());
                    let body = ui.interact(rect, Id::new(("toast_body", t.id)), Sense::click());
                    // Named after what it says, and announced when it appears (a live region), so
                    // screen readers read it without moving the focus.
                    let spoken = match &t.detail {
                        Some(d) => format!("{}. {d}", t.text),
                        None => t.text.clone(),
                    };
                    body.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, &spoken));
                    let urgent = t.kind == ToastKind::Error;
                    ui.ctx().accesskit_node_builder(body.id, |node| {
                        use egui::accesskit::{Live, Role};
                        node.set_role(if urgent { Role::Alert } else { Role::Status });
                        node.set_live(if urgent { Live::Assertive } else { Live::Polite });
                    });
                    hovered = body.hovered();
                    if body.has_focus() {
                        focused = Some(None);
                    }
                    for (i, br) in button_rects.iter().enumerate() {
                        let b = ui.interact(*br, Id::new(("toast_btn", t.id, i)), Sense::click());
                        let label = t.actions[i].0.clone();
                        b.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &label));
                        hovered |= b.hovered();
                        if b.has_focus() {
                            focused = Some(Some(i));
                        }
                        if b.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        }
                        if b.clicked() {
                            self.triggered.push(t.actions[i].1);
                            t.dismissed = Some(now);
                        }
                    }
                    body_clicked = body.clicked();
                });
                if body_clicked && t.dismissed.is_none() {
                    t.dismissed = Some(now);
                }
                // Hovering or keyboard focus pauses the countdown, so a toast doesn't vanish
                // while someone is reading or about to press its button.
                if (hovered || focused.is_some()) && t.dismissed.is_none() {
                    t.paused += dt;
                }
            }

            let col = match t.kind {
                ToastKind::Info => pal.accent,
                ToastKind::Success => pal.success,
                ToastKind::Error => pal.danger,
            };
            let icon = match t.kind {
                ToastKind::Info => Icon::Info,
                ToastKind::Success => Icon::NavDone,
                ToastKind::Error => Icon::Warn,
            };
            painter.rect_filled(rect.translate(vec2(0.0, 6.0)).expand(2.0), super::widgets::RADIUS,fade(pal.shadow, 0.5 * alpha));
            painter.rect_filled(rect, super::widgets::RADIUS, fade(pal.surface, alpha));
            painter.rect_stroke(rect, super::widgets::RADIUS,Stroke::new(1.0f32, fade(pal.border, alpha)), StrokeKind::Inside);
            // The middle of the message (one or two lines).
            let text_y = rect.top() + if t.detail.is_some() { 24.0 } else { H / 2.0 } + extra / 2.0;
            let ic = pos2(rect.left() + 22.0, text_y);
            // A dark sign cell the height of the message, the kind's colour along its edge.
            let cell = Rect::from_min_max(rect.min, pos2(rect.left() + 44.0, rect.bottom()));
            let r = super::widgets::RADIUS as u8;
            painter.rect_filled(cell, egui::CornerRadius { nw: r, sw: r, ne: 0, se: 0 }, fade(super::theme::SIGN_BAND, alpha));
            painter.rect_filled(Rect::from_min_max(pos2(cell.right(), cell.top()), pos2(cell.right() + 3.0, cell.bottom())), 0.0, fade(col, alpha));
            super::widgets::paint_icon(&painter, pos2(cell.center().x, ic.y), 17.0, icon, fade(egui::Color32::WHITE, alpha));
            painter.galley_with_override_text_color(pos2(rect.left() + 54.0, text_y - title_h / 2.0), title, fade(pal.text, alpha));
            if let Some(g) = detail {
                painter.galley_with_override_text_color(pos2(rect.left() + 54.0, text_y + title_h / 2.0 + 3.0), g, fade(pal.text_dim, alpha));
            }

            for (i, (label, _)) in t.actions.iter().enumerate() {
                let Some(br) = button_rects.get(i) else { continue };
                let hover = anim::bool_anim(ctx, Id::new(("toast_btn_h", t.id, i)), ctx.pointer_hover_pos().is_some_and(|p| br.contains(p)), 18.0);
                let fill = lerp_color(pal.surface2, lerp_color(pal.surface2, col, 0.25), hover);
                painter.rect_filled(*br, super::widgets::RADIUS, fade(fill, alpha));
                painter.text(br.center(), Align2::CENTER_CENTER, label, FontId::proportional(12.0), fade(lerp_color(pal.text_dim, pal.text, hover), alpha));
                if focused == Some(Some(i)) {
                    super::widgets::focus_ring(&painter, *br, super::widgets::RADIUS, pal);
                }
            }
            if focused == Some(None) {
                super::widgets::focus_ring(&painter, rect, super::widgets::RADIUS, pal);
            }

            if t.dismissed.is_none() {
                let life = (1.0 - t.elapsed(now) / t.life).clamp(0.0, 1.0) as f32;
                let bar = Rect::from_min_size(pos2(rect.left() + 54.0, rect.bottom() - 5.0), vec2((W - 68.0) * life, 2.0));
                painter.rect_filled(bar, 1.0, fade(col, 0.6 * alpha));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn live(t: &Toasts) -> Vec<(String, usize)> {
        t.list.iter().filter(|x| x.dismissed.is_none()).map(|x| (x.text.clone(), x.actions.len())).collect()
    }

    #[test]
    fn finished_toasts_merge_while_showing() {
        let mut t = Toasts::default();
        let one = vec![("Open".to_string(), ToastAction::OpenFile(1)), ("Folder".to_string(), ToastAction::OpenFolder(1))];
        let many = || vec![("Show".to_string(), ToastAction::ShowCompleted)];
        let n = |n: usize| format!("{n} downloads finished");
        t.push_grouped("finished", "Finished: a.zip", ToastKind::Success, 0.0, one.clone(), n, many());
        assert_eq!(live(&t), vec![("Finished: a.zip".to_string(), 2)]);
        t.push_grouped("finished", "Finished: b.zip", ToastKind::Success, 2.0, one.clone(), n, many());
        t.push_grouped("finished", "Finished: c.zip", ToastKind::Success, 4.0, one.clone(), n, many());
        assert_eq!(live(&t), vec![("3 downloads finished".to_string(), 1)]);
        // Much later: a new toast of its own.
        t.push_grouped("finished", "Finished: d.zip", ToastKind::Success, 60.0, one, n, many());
        assert_eq!(live(&t).last().unwrap().0, "Finished: d.zip");
    }
}

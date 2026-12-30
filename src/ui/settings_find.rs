//! Search in Settings: every setting by its title and description in the current language. Picking
//! a result opens its tab, scrolls to the row and tints it once.

use super::anim;
use super::theme::Palette;
use super::widgets::{self, paint_text};
use crate::i18n::{tr, trf};
use egui::{pos2, vec2, Align, Align2, Id, Key, Modifiers, Rect, Sense, Ui};

/// A setting that can be found: its tab, title, description, and the row to show instead when
/// its own is folded away (because the switch above it is off).
pub(super) struct Entry {
    pub tab: usize,
    pub title: &'static str,
    pub sub: Option<&'static str>,
    pub anchor: Option<&'static str>,
}

const fn e(tab: usize, title: &'static str, sub: &'static str) -> Entry {
    Entry { tab, title, sub: if sub.is_empty() { None } else { Some(sub) }, anchor: None }
}

const fn under(tab: usize, title: &'static str, sub: &'static str, anchor: &'static str) -> Entry {
    Entry { anchor: Some(anchor), ..e(tab, title, sub) }
}

pub(super) const INDEX: &[Entry] = &[
    e(0, "set.language", ""),
    e(0, "set.close", ""),
    e(0, "set.startup", "set.startup_sub"),
    under(0, "set.start_min", "set.start_min_sub", "set.startup"),
    e(0, "set.clipboard", "set.clipboard_sub"),
    e(0, "set.hotkey", "set.hotkey_sub"),
    e(0, "set.folder", ""),
    e(0, "set.sort_type", "set.sort_type_sub"),
    e(0, "set.own_cats", "set.own_cats_sub"),
    e(0, "set.template", "set.template_sub"),
    e(0, "set.existing", ""),
    e(0, "set.delete_perm", "set.delete_perm_sub"),
    e(0, "set.connections", "set.connections_help"),
    e(0, "set.auto_resume", "set.auto_resume_sub"),
    e(0, "set.retry", "set.retry_sub"),
    e(0, "set.keep_awake", "set.keep_awake_sub"),
    e(0, "set.metered", "set.power_sub"),
    e(0, "set.battery", "set.power_sub"),
    e(0, "set.fullscreen", "set.power_sub"),
    under(0, "set.policy_min", "set.policy_min_sub", "set.fullscreen"),
    e(0, "set.scan", "set.scan_sub"),
    e(0, "set.find_ck", "set.find_ck_sub"),
    e(0, "set.extract", "set.extract_sub"),
    under(0, "set.extract_delete", "set.extract_delete_sub", "set.extract"),
    e(0, "set.command", "set.command_sub"),
    e(0, "set.allow_commands", "set.allow_commands_sub"),
    e(0, "set.notify", "set.notify_sub"),
    e(0, "set.notify_finished", "set.notify_finished_sub"),
    e(0, "set.notify_failed", "set.notify_failed_sub"),
    e(0, "set.finish_sound", "set.finish_sound_sub"),
    e(0, "set.alert_sound", "set.alert_sound_sub"),
    under(0, "set.sound_level", "", "set.alert_sound"),
    e(0, "set.quiet", "set.quiet_sub"),
    e(0, "set.desktop", "set.desktop_sub"),
    e(0, "set.auto_clear", "set.auto_clear_help"),
    e(0, "set.history", "set.history_sub"),
    e(0, "set.auto_backup", "set.auto_backup_sub"),
    e(0, "set.group_backup", "set.backup_sub"),
    e(0, "set.group_import", "set.import_list_sub"),
    e(1, "set.proxy", "set.proxy_system_sub"),
    under(1, "set.proxy_address", "", "set.proxy"),
    under(1, "set.proxy_login", "", "set.proxy"),
    under(1, "set.proxy_bypass", "set.proxy_bypass_sub", "set.proxy"),
    e(4, "set.file_rules", "set.file_rules_sub"),
    under(4, "rule.direct", "rule.direct_sub", "set.tab_rules"),
    e(1, "set.limit", "set.limit_sub"),
    e(1, "set.timed", "set.timed_sub"),
    e(1, "set.polite", "set.polite_sub"),
    e(1, "set.retries", "set.retries_help"),
    e(1, "set.per_site", "set.per_site_sub"),
    e(1, "set.month", "set.month_sub"),
    under(1, "set.month_pause", "set.month_pause_sub", "set.month"),
    e(2, "set.theme", ""),
    e(2, "set.accent", ""),
    e(2, "set.compact", "set.compact_sub"),
    e(2, "set.compact_rows", "set.compact_rows_sub"),
    e(2, "set.zoom", "set.zoom_keys"),
    e(2, "set.celebrate", "set.celebrate_sub"),
    e(2, "set.reduce", "set.reduce_sub"),
    e(2, "set.anim_speed", ""),
    e(2, "set.graphics", "set.graphics_restart"),
    e(3, "set.integration", "set.integration_sub"),
    under(3, "set.port", "", "set.integration"),
    e(3, "set.silent", "set.silent_sub"),
    e(3, "set.cli_start", "set.cli_start_sub"),
    e(3, "set.ext_title", ""),
    e(3, "set.send_from", "set.integration_note"),
    e(3, "set.phone", "set.phone_sub"),
    under(3, "set.phone_port", "", "set.phone"),
    under(3, "set.phone_pair", "", "set.phone"),
    e(4, "set.tab_rules", "set.rules_sub"),
    e(5, "vid.toggle", "vid.toggle_sub"),
    under(5, "vid.prefer_mp4", "vid.prefer_mp4_sub", "vid.toggle"),
    under(5, "vid.streams_mp4", "vid.streams_mp4_sub", "vid.toggle"),
    under(5, "vid.thumbs", "vid.thumbs_sub", "vid.toggle"),
    under(5, "vid.programs", "", "vid.toggle"),
    under(5, "vid.own_title", "vid.own_help", "vid.toggle"),
    e(6, "upd.auto", "upd.auto_sub"),
    e(6, "about.changelog", ""),
    e(6, "about.license_title", "about.license"),
    e(6, "about.credits_title", "about.built_with"),
];

/// An entry's title and description as shown, with the numbers filled in.
pub(super) fn words(entry: &Entry, retries: u32) -> (String, String) {
    let mb: u32 = crate::tools::ALL.iter().map(|t| t.approx_mb()).sum();
    // Only these two have a number to fill in ({n} elsewhere is the name template's own).
    let sub = entry.sub.map_or_else(String::new, |k| match k {
        "set.retry_sub" => trf(k, &[("n", &retries)]),
        "vid.toggle_sub" => trf(k, &[("mb", &mb)]),
        _ => tr(k).to_string(),
    });
    (tr(entry.title).to_string(), sub)
}

/// Every word of `query` appears in the title or the description; title matches come first.
pub(super) fn matches(query: &str, texts: &[(String, String)]) -> Vec<usize> {
    let terms: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    if terms.is_empty() {
        return Vec::new();
    }
    let mut found: Vec<(bool, usize)> = texts
        .iter()
        .enumerate()
        .filter_map(|(i, (title, sub))| {
            let title = title.to_lowercase();
            let all = format!("{title} {}", sub.to_lowercase());
            terms.iter().all(|t| all.contains(t)).then(|| (!terms.iter().all(|t| title.contains(t)), i))
        })
        .collect();
    found.sort();
    found.into_iter().map(|(_, i)| i).collect()
}

/// The row being shown after a result is picked.
#[derive(Clone)]
pub(super) struct Target {
    title: String,
    anchor: String,
    /// When it was scrolled to; None until then.
    since: Option<f64>,
    /// Put it at the top, for a heading with its whole section under it; else in the middle.
    top: bool,
}

#[derive(Default)]
pub(super) struct Find {
    pub query: String,
    selected: usize,
    pub target: Option<Target>,
}

fn want_id() -> Id {
    Id::new("settings_find_want")
}

fn hit_id(anchor: bool) -> Id {
    Id::new(("settings_find_hit", anchor))
}

/// Called by each Settings row once it is laid out.
pub(super) fn mark(ui: &Ui, title: &str, rect: Rect) {
    let Some((want, anchor)) = ui.ctx().data(|d| d.get_temp::<(String, String)>(want_id())) else { return };
    let which = if title == want {
        false
    } else if title == anchor {
        true
    } else {
        return;
    };
    ui.ctx().data_mut(|d| d.insert_temp(hit_id(which), rect));
}

/// Tells the rows which one is wanted, before the page is drawn.
pub(super) fn arm(ui: &Ui, find: &Find) {
    ui.ctx().data_mut(|d| {
        d.remove::<Rect>(hit_id(false));
        d.remove::<Rect>(hit_id(true));
        match &find.target {
            Some(t) => d.insert_temp(want_id(), (t.title.clone(), t.anchor.clone())),
            None => d.remove::<(String, String)>(want_id()),
        }
    });
}

/// After the page is drawn: scrolls to the wanted row once, and tints it for a moment.
/// `settled` is false while the tab is still sliding in.
pub(super) fn show_target(ui: &mut Ui, pal: &Palette, find: &mut Find, settled: bool) {
    const HOLD: f64 = 1.6;
    let Some(target) = &mut find.target else { return };
    let rect = ui.ctx().data(|d| d.get_temp::<Rect>(hit_id(false)).or_else(|| d.get_temp::<Rect>(hit_id(true))));
    ui.ctx().data_mut(|d| d.remove::<(String, String)>(want_id()));
    let now = ui.input(|i| i.time);
    let Some(rect) = rect else {
        // Folded away with no stand-in: nothing to show.
        if settled {
            find.target = None;
        }
        return;
    };
    if !settled {
        ui.ctx().request_repaint();
        return;
    }
    let since = *target.since.get_or_insert(now);
    let age = now - since;
    // Asked again for a moment: in a window that has only just opened, the page isn't at its
    // full height yet and the first scroll stops short.
    if age < 0.35 {
        ui.scroll_to_rect(rect, Some(if target.top { Align::Min } else { Align::Center }));
    }
    if age >= HOLD {
        find.target = None;
        return;
    }
    // Fades out at the end; with Reduce motion it is simply there, then gone.
    let strength = if anim::enabled() { ((HOLD - age) / 0.6).min(1.0) as f32 } else { 1.0 };
    let around = rect.expand2(vec2(7.0, 2.0));
    ui.painter().rect_filled(around, super::widgets::RADIUS,anim::fade(pal.accent, 0.14 * strength));
    ui.painter().rect_stroke(around, super::widgets::RADIUS,egui::Stroke::new(1.0f32, anim::fade(pal.accent, strength)), egui::StrokeKind::Inside);
    ui.ctx().request_repaint();
}

/// The keys that move through the results. Call before the search field, which would use them.
/// Returns true when Enter picks the selected one; Esc clears the search.
pub(super) fn keys(ui: &mut Ui, find: &mut Find, count: usize) -> bool {
    if find.query.is_empty() {
        return false;
    }
    let (up, down, enter, esc) = ui.input_mut(|i| {
        (
            i.consume_key(Modifiers::NONE, Key::ArrowUp),
            i.consume_key(Modifiers::NONE, Key::ArrowDown),
            i.consume_key(Modifiers::NONE, Key::Enter),
            i.consume_key(Modifiers::NONE, Key::Escape),
        )
    });
    if esc {
        find.query.clear();
        return false;
    }
    if count > 0 {
        if down {
            find.selected = (find.selected + 1) % count;
        }
        if up {
            find.selected = (find.selected + count - 1) % count;
        }
        find.selected = find.selected.min(count - 1);
    }
    enter && count > 0
}

/// The list of results. Returns the picked entry (by click, or `enter`).
pub(super) fn results(ui: &mut Ui, pal: &Palette, find: &mut Find, found: &[usize], texts: &[(String, String)], tabs: &[&str], enter: bool) -> Option<usize> {
    if found.is_empty() {
        ui.add_space(24.0);
        ui.vertical_centered(|ui| ui.label(egui::RichText::new(tr("set.search_none")).color(pal.text_dim)));
        return None;
    }
    let moved = ui.input(|i| i.key_down(Key::ArrowUp) || i.key_down(Key::ArrowDown));
    let mut picked = enter.then(|| found[find.selected.min(found.len() - 1)]);
    // The highlight slides to the chosen row, as in the command palette.
    let hl = ui.painter().add(egui::Shape::Noop);
    let top0 = ui.cursor().top();
    for (row, &i) in found.iter().enumerate() {
        let (title, sub) = &texts[i];
        let tab = tabs[INDEX[i].tab];
        let h = if sub.is_empty() { 34.0 } else { 48.0 };
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width() - 14.0, h), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, format!("{title}, {tab}")));
        if resp.hovered() && ui.input(|i| i.pointer.delta() != egui::Vec2::ZERO) {
            find.selected = row;
        }
        let on = find.selected == row;
        if on && moved {
            ui.scroll_to_rect(rect, None);
        }
        let p = ui.painter();
        if on {
            let y = super::anim::smooth(ui.ctx(), Id::new("find_hl_y"), rect.top() - top0, 22.0);
            let h = super::anim::smooth(ui.ctx(), Id::new("find_hl_h"), rect.height(), 22.0);
            let at = egui::Rect::from_min_size(pos2(rect.left(), top0 + y), vec2(rect.width(), h));
            p.set(hl, egui::Shape::rect_filled(at, super::widgets::RADIUS, pal.row_hover));
        }
        if resp.has_focus() {
            widgets::focus_ring(p, rect, widgets::RADIUS, pal);
        }
        let top = if sub.is_empty() { rect.center().y } else { rect.top() + 15.0 };
        let name = paint_text(p, pos2(rect.right() - 10.0, top), Align2::RIGHT_CENTER, tab, 12.0, pal.text_dim, 160.0);
        paint_text(p, pos2(rect.left() + 10.0, top), Align2::LEFT_CENTER, title, 13.0, pal.text, (name.left() - rect.left() - 22.0).max(0.0));
        if !sub.is_empty() {
            paint_text(p, pos2(rect.left() + 10.0, rect.top() + 34.0), Align2::LEFT_CENTER, sub, 12.0, pal.text_dim, rect.width() - 20.0);
        }
        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            picked = Some(i);
        }
    }
    picked
}

impl Find {
    /// Back to the first result when the words change.
    pub fn typed(&mut self) {
        self.selected = 0;
        self.target = None;
    }

    pub fn show_row(&mut self, entry: &Entry) {
        self.target = Some(Target { title: tr(entry.title).to_string(), anchor: entry.anchor.map_or_else(String::new, |k| tr(k).to_string()), since: None, top: false });
        self.query.clear();
        self.selected = 0;
    }

    /// The same for a section: its heading goes to the top, so what is under it shows.
    pub fn show_section(&mut self, entry: &Entry) {
        self.show_row(entry);
        if let Some(target) = &mut self.target {
            target.top = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_settings_row_can_be_found() {
        // The rows drawn with these helpers, read from the source, must all be in the index.
        let source = include_str!("dialogs.rs");
        let from = source.find("// Settings\n").or_else(|| source.find("// Settings\r\n")).expect("the Settings part");
        let to = source.find("fn theme_card(").expect("the end of it");
        let mut rows = 0;
        for call in ["toggle_row(ui, pal, tr(\"", "field_label(ui, pal, tr(\""] {
            for part in source[from..to].split(call).skip(1) {
                let key = part.split('"').next().unwrap_or_default();
                assert!(INDEX.iter().any(|e| e.title == key), "{key} is not in the search index");
                rows += 1;
            }
        }
        assert!(rows > 30, "only {rows} rows read");
        for entry in INDEX {
            for key in [Some(entry.title), entry.sub, entry.anchor].into_iter().flatten() {
                assert_ne!(crate::i18n::tr(key), key, "no text for {key}");
            }
        }
    }

    #[test]
    fn a_search_needs_every_word_and_puts_title_matches_first() {
        let texts = vec![("Theme".to_string(), "Colours of the window".to_string()), ("Window size".to_string(), String::new()), ("Sound".to_string(), "Beep".to_string())];
        assert_eq!(matches("window", &texts), vec![1, 0]);
        assert_eq!(matches("theme window", &texts), vec![0]);
        assert_eq!(matches("  ", &texts), Vec::<usize>::new());
        assert_eq!(matches("zzz", &texts), Vec::<usize>::new());
    }
}

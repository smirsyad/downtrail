//! The Leftovers dialog: duplicate files, installers of installed programs and unpacked
//! archives. Nothing goes without a tick and the usual delete confirmation.

use super::dialogs::{close_requested, modal};
use super::theme::Palette;
use super::widgets::{self, Kind};
use crate::engine::{Engine, TidyFile, TidyReport, TidySlot};
use crate::i18n::{tr, trf};
use crate::util;
use egui::{Context, Id, RichText, ScrollArea, Ui};
use std::collections::HashSet;
use std::sync::atomic::Ordering::Relaxed;

pub struct TidyDialog {
    pub open: bool,
    pub visible: bool,
    slot: TidySlot,
    picked: HashSet<u64>,
    /// The older copies were ticked once the look finished.
    preticked: bool,
}

impl TidyDialog {
    pub fn new(engine: &Engine) -> Self {
        Self { open: true, visible: true, slot: engine.find_leftovers(), picked: HashSet::new(), preticked: false }
    }

    /// Returns the downloads to delete, once asked for.
    pub fn show(&mut self, ctx: &Context, pal: &Palette) -> Option<Vec<u64>> {
        // A closed window stops the comparing it asked for.
        if !self.open {
            self.slot.stop.store(true, Relaxed);
        }
        let (done, total) = (self.slot.done.load(Relaxed), self.slot.total.load(Relaxed));
        let report = self.slot.report.lock();
        if let Some(r) = report.as_ref().filter(|_| !self.preticked) {
            self.picked = r.duplicates.iter().flat_map(|g| g.iter().skip(1).map(|f| f.id)).collect();
            self.preticked = true;
        }
        let picked = &mut self.picked;
        let mut close = false;
        let mut delete = None;
        let open = self.open;
        let out = modal(ctx, pal, Id::new("tidy_dialog"), open, 560.0, widgets::Icon::Folder, tr("tidy.title"), |ui| {
            let max = (ui.ctx().screen_rect().height() - 220.0).max(160.0);
            // The waiting line folds away as the findings fold in, so the dialog grows to its new
            // size instead of jumping there.
            super::widgets::reveal(ui, Id::new("tidy_looking"), report.is_none(), |ui| {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(egui::vec2(42.0, 18.0), egui::Sense::hover());
                    super::widgets::paint_shuttle(ui.painter(), r.center(), pal, ui.input(|i| i.time));
                    super::anim::request_live_frame(ui.ctx());
                    ui.label(RichText::new(tr("tidy.looking")).color(pal.text_dim));
                    if total > 0 {
                        ui.label(RichText::new(format!("{}%", done.min(total) * 100 / total)).color(pal.text_faint));
                    }
                });
            });
            super::widgets::reveal(ui, Id::new("tidy_found"), report.is_some(), |ui| match report.as_ref() {
                Some(r) if empty(r) => {
                    ui.label(RichText::new(tr("tidy.none")).color(pal.text_dim));
                }
                Some(r) => {
                    ScrollArea::vertical().max_height(max).auto_shrink([false, true]).show(ui, |ui| sections(ui, pal, r, picked));
                }
                None => {}
            });
            ui.add_space(14.0);
            let all = report.as_ref().is_some_and(|r| every_copy_picked(r, picked));
            super::widgets::reveal(ui, Id::new("tidy_all_copies"), all, |ui| {
                ui.label(RichText::new(tr("tidy.all_copies")).size(12.0).color(pal.warning));
                ui.add_space(6.0);
            });
            ui.horizontal(|ui| {
                let n = picked.len();
                if n > 0 && widgets::button(ui, pal, &trf("tidy.delete", &[("n", &n)]), Kind::Danger, true).clicked() {
                    delete = Some(picked.iter().copied().collect());
                    close = true;
                }
                if widgets::button(ui, pal, tr("tidy.close"), Kind::Secondary, true).clicked() {
                    close = true;
                }
            });
        });
        drop(report);
        self.visible = out.visible;
        if close || close_requested(ctx, self.open, &out) {
            self.open = false;
        }
        delete
    }
}

/// Replaced by a new one, or the app closing.
impl Drop for TidyDialog {
    fn drop(&mut self) {
        self.slot.stop.store(true, Relaxed);
    }
}

fn empty(r: &TidyReport) -> bool {
    r.duplicates.is_empty() && r.installers.is_empty() && r.unpacked.is_empty()
}

/// Whether some file is ticked in all its copies, so deleting would leave none of it.
fn every_copy_picked(r: &TidyReport, picked: &HashSet<u64>) -> bool {
    r.duplicates.iter().any(|group| group.iter().all(|f| picked.contains(&f.id)))
}

fn sections(ui: &mut Ui, pal: &Palette, r: &TidyReport, picked: &mut HashSet<u64>) {
    let heading = |ui: &mut Ui, text: &str, sub: &str| {
        ui.add_space(8.0);
        ui.label(RichText::new(text).size(15.0).color(pal.text));
        ui.label(RichText::new(sub).size(12.0).color(pal.text_faint));
    };
    let row = |ui: &mut Ui, picked: &mut HashSet<u64>, f: &TidyFile, note: &str| {
        let mut on = picked.contains(&f.id);
        let label = format!("{}  ·  {}", f.name, util::format_size(f.size));
        if widgets::checkbox(ui, pal, &mut on, false, &label, &label).changed() {
            if on {
                picked.insert(f.id);
            } else {
                picked.remove(&f.id);
            }
        }
        ui.indent(("tidy_note", f.id), |ui| {
            ui.label(RichText::new(note).size(11.5).color(pal.text_faint));
        });
    };
    if !r.duplicates.is_empty() {
        heading(ui, tr("tidy.dup"), tr("tidy.dup_sub"));
        for group in &r.duplicates {
            ui.add_space(6.0);
            for f in group {
                row(ui, picked, f, &f.folder);
            }
        }
    }
    if !r.installers.is_empty() {
        heading(ui, tr("tidy.inst"), tr("tidy.inst_sub"));
        for (f, version) in &r.installers {
            let note = if version.is_empty() { tr("tidy.installed").to_string() } else { trf("tidy.version", &[("v", version)]) };
            row(ui, picked, f, &format!("{note}  ·  {}", f.folder));
        }
    }
    if !r.unpacked.is_empty() {
        heading(ui, tr("tidy.arch"), tr("tidy.arch_sub"));
        for (f, folder) in &r.unpacked {
            row(ui, picked, f, &trf("tidy.into", &[("folder", folder)]));
        }
    }
}

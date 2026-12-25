//! A finished program's own icon (an installer's, a shortcut's), loaded on a worker thread and
//! kept as a texture by path. Other files show their type's sign (`widgets::icon_disc`), so the
//! list keeps one look.

use crate::model::DownloadRecord;
use egui::{ColorImage, Context, TextureHandle, TextureId, TextureOptions};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};

/// Files whose icon is their own, not their type's.
const OWN_ICON: [&str; 5] = ["exe", "msi", "ico", "lnk", "appx"];

enum Slot {
    Loading,
    Ready(TextureHandle),
    Missing,
}

pub(crate) struct FileIcons {
    slots: HashMap<String, Slot>,
    requests: Sender<(String, PathBuf, bool)>,
    results: Receiver<(String, Option<ColorImage>)>,
}

impl FileIcons {
    pub fn new(ctx: &Context) -> Self {
        let (requests, rx) = channel::<(String, PathBuf, bool)>();
        let (tx, results) = channel();
        let ctx = ctx.clone();
        std::thread::Builder::new()
            .name("file-icons".into())
            .spawn(move || {
                for (key, path, by_type) in rx {
                    let img = crate::win32::file_icon(&path, by_type)
                        .map(|(w, h, px)| ColorImage::from_rgba_unmultiplied([w, h], &px));
                    if tx.send((key, img)).is_err() {
                        return;
                    }
                    ctx.request_repaint();
                }
            })
            .ok();
        Self { slots: HashMap::new(), requests, results }
    }

    /// Takes in icons the worker has finished (once a frame).
    pub fn poll(&mut self, ctx: &Context) {
        while let Ok((key, img)) = self.results.try_recv() {
            let slot = match img {
                Some(img) => Slot::Ready(ctx.load_texture(format!("icon:{key}"), img, TextureOptions::LINEAR)),
                None => Slot::Missing,
            };
            self.slots.insert(key, slot);
        }
    }

    /// The icon for a finished download, once loaded (None meanwhile, or if Windows has none).
    pub fn get(&mut self, rec: &DownloadRecord) -> Option<TextureId> {
        let ext = std::path::Path::new(&rec.file_name)
            .extension()
            .map(|e| e.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        if !OWN_ICON.contains(&ext.as_str()) {
            return None;
        }
        let path = rec.path();
        let key = path.to_string_lossy().to_lowercase();
        match self.slots.get(&key) {
            Some(Slot::Ready(t)) => Some(t.id()),
            Some(_) => None,
            None => {
                self.slots.insert(key.clone(), Slot::Loading);
                let _ = self.requests.send((key, path, false));
                None
            }
        }
    }
}

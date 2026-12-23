//! Video thumbnails in New download: fetched once per link, and only while Settings → Video
//! says so. A picture that is slow or fails changes nothing on screen.

use crate::engine::{Engine, Picture};
use egui::{ColorImage, Context, Rect, TextureHandle, TextureOptions, Ui};
use parking_lot::Mutex;
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Default)]
pub(super) struct Thumbs {
    all: HashMap<String, Thumb>,
}

struct Thumb {
    fetched: Arc<Mutex<Option<Picture>>>,
    texture: Option<TextureHandle>,
}

impl Thumbs {
    /// The picture at `url`, once it has arrived; asks for it the first time.
    pub fn get(&mut self, ctx: &Context, engine: &Engine, url: &str) -> Option<TextureHandle> {
        if url.is_empty() {
            return None;
        }
        let thumb = self.all.entry(url.to_string()).or_insert_with(|| {
            let fetched = Arc::new(Mutex::new(None));
            engine.fetch_picture(url.to_string(), fetched.clone());
            Thumb { fetched, texture: None }
        });
        if thumb.texture.is_none() {
            if let Some(p) = thumb.fetched.lock().take() {
                let image = ColorImage::from_rgba_unmultiplied(p.size, &p.rgba);
                thumb.texture = Some(ctx.load_texture(format!("thumb:{url}"), image, TextureOptions::LINEAR));
            }
        }
        thumb.texture.clone()
    }
}

/// Paints the picture over `rect`, cropped to its shape (never stretched).
pub(super) fn paint(ui: &Ui, texture: &TextureHandle, rect: Rect, radius: f32, opacity: f32) {
    let have = texture.size_vec2();
    let (mut w, mut h) = (1.0, 1.0);
    let ratio = (rect.width() / rect.height()) / (have.x / have.y.max(1.0));
    if ratio > 1.0 {
        h = 1.0 / ratio;
    } else {
        w = ratio;
    }
    let uv = Rect::from_center_size(egui::pos2(0.5, 0.5), egui::vec2(w, h));
    egui::Image::new((texture.id(), rect.size()))
        .uv(uv)
        .corner_radius(radius)
        .tint(egui::Color32::WHITE.gamma_multiply(opacity))
        .paint_at(ui, rect);
}

pub mod canvas;
pub mod device;
pub mod feature_graphic;
pub mod icon;
pub mod screenshot;
pub mod text;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
pub use canvas::render_svg_bytes_to_pixmap;
pub use tiny_skia::Pixmap;

use crate::model::HexColor;

pub struct RenderEngine {
    pub font_system: cosmic_text::FontSystem,
    pub swash_cache: cosmic_text::SwashCache,
    pub image_cache: HashMap<PathBuf, Arc<image::RgbaImage>>,
}

impl Default for RenderEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderEngine {
    pub fn new() -> Self {
        Self {
            font_system: cosmic_text::FontSystem::new(),
            swash_cache: cosmic_text::SwashCache::new(),
            image_cache: HashMap::new(),
        }
    }

    pub fn clear_image_cache(&mut self) {
        self.image_cache.clear();
    }
}

/// Converts a premultiplied RGBA `tiny_skia::Pixmap` to strictly opaque 24-bit RGB8 bytes
/// by compositing onto `bg_fallback` and unpremultiplying. Zero alpha channel.
pub fn pixmap_to_rgb8(pixmap: &Pixmap, bg_fallback: HexColor) -> Vec<u8> {
    let data = pixmap.data();
    let count = (pixmap.width() as usize) * (pixmap.height() as usize);
    let mut out = Vec::with_capacity(count * 3);
    let br = bg_fallback.r as f32 / 255.0;
    let bg = bg_fallback.g as f32 / 255.0;
    let bb = bg_fallback.b as f32 / 255.0;
    for px in data.as_chunks::<4>().0 {
        let a = px[3] as f32 / 255.0;
        let inv = 1.0 - a;
        let r = ((px[0] as f32 / 255.0) + br * inv).clamp(0.0, 1.0) * 255.0;
        let g = ((px[1] as f32 / 255.0) + bg * inv).clamp(0.0, 1.0) * 255.0;
        let b = ((px[2] as f32 / 255.0) + bb * inv).clamp(0.0, 1.0) * 255.0;
        out.push(r.round() as u8);
        out.push(g.round() as u8);
        out.push(b.round() as u8);
    }
    out
}

/// Converts a premultiplied RGBA `tiny_skia::Pixmap` to straight (unpremultiplied) 32-bit RGBA8 bytes.
pub fn pixmap_to_rgba8(pixmap: &Pixmap) -> Vec<u8> {
    let data = pixmap.data();
    let mut out = Vec::with_capacity(data.len());
    for px in data.as_chunks::<4>().0 {
        let a = px[3];
        if a == 0 {
            out.extend_from_slice(&[0, 0, 0, 0]);
        } else if a == 255 {
            out.extend_from_slice(px);
        } else {
            let af = a as f32 / 255.0;
            let r = ((px[0] as f32 / af).round()).clamp(0.0, 255.0) as u8;
            let g = ((px[1] as f32 / af).round()).clamp(0.0, 255.0) as u8;
            let b = ((px[2] as f32 / af).round()).clamp(0.0, 255.0) as u8;
            out.extend_from_slice(&[r, g, b, a]);
        }
    }
    out
}

/// Converts a premultiplied RGBA `tiny_skia::Pixmap` to straight BGRA8 bytes
/// required by `gpui::RenderImage` on all backends.
pub fn pixmap_to_bgra8(pixmap: &Pixmap) -> Vec<u8> {
    let data = pixmap.data();
    let mut out = Vec::with_capacity(data.len());
    for px in data.as_chunks::<4>().0 {
        let a = px[3];
        if a == 0 {
            out.extend_from_slice(&[0, 0, 0, 0]);
        } else if a == 255 {
            out.extend_from_slice(&[px[2], px[1], px[0], 255]);
        } else {
            let af = a as f32 / 255.0;
            let r = ((px[0] as f32 / af).round()).clamp(0.0, 255.0) as u8;
            let g = ((px[1] as f32 / af).round()).clamp(0.0, 255.0) as u8;
            let b = ((px[2] as f32 / af).round()).clamp(0.0, 255.0) as u8;
            out.extend_from_slice(&[b, g, r, a]);
        }
    }
    out
}

pub fn scale_dimensions(w: u32, h: u32, max_dim: Option<u32>) -> (u32, u32) {
    let Some(max_d) = max_dim else {
        return (w.max(1), h.max(1));
    };
    let longest = w.max(h);
    if longest <= max_d || longest == 0 {
        return (w.max(1), h.max(1));
    }
    let scale = max_d as f32 / longest as f32;
    let sw = ((w as f32 * scale).round() as u32).max(1);
    let sh = ((h as f32 * scale).round() as u32).max(1);
    (sw, sh)
}

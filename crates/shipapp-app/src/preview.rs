use gpui_kit::RenderImage;
use shipapp_core::render::{Pixmap, pixmap_to_bgra8};
use smallvec::smallvec;
use std::sync::Arc;

/// Converts a `tiny_skia::Pixmap` (premultiplied RGBA) into a `gpui::RenderImage` (straight BGRA).
pub fn pixmap_to_render_image(pixmap: &Pixmap) -> Option<Arc<RenderImage>> {
    let bgra = pixmap_to_bgra8(pixmap);
    let buf = image::RgbaImage::from_raw(pixmap.width(), pixmap.height(), bgra)?;
    let frame = image::Frame::new(buf);
    Some(Arc::new(RenderImage::new(smallvec![frame])))
}

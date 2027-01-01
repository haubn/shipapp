use gpui_kit::RenderImage;
use shipapp_core::render::{Pixmap, pixmap_to_bgra8};
use smallvec::smallvec;
use std::sync::Arc;

const BRAND_LOGO_SVG: &[u8] = include_bytes!("../../../assets/icon/shipapp-icon.svg");

/// Converts a `tiny_skia::Pixmap` (premultiplied RGBA) into a `gpui::RenderImage` (straight BGRA).
pub fn pixmap_to_render_image(pixmap: &Pixmap) -> Option<Arc<RenderImage>> {
    let bgra = pixmap_to_bgra8(pixmap);
    let buf = image::RgbaImage::from_raw(pixmap.width(), pixmap.height(), bgra)?;
    let frame = image::Frame::new(buf);
    Some(Arc::new(RenderImage::new(smallvec![frame])))
}

/// Rasterizes the embedded ShipApp brand SVG into a crisp `64x64` GPUI `RenderImage`.
pub fn load_brand_logo_image() -> Option<Arc<RenderImage>> {
    let pixmap = shipapp_core::render::render_svg_bytes_to_pixmap(BRAND_LOGO_SVG, 64).ok()?;
    pixmap_to_render_image(&pixmap)
}

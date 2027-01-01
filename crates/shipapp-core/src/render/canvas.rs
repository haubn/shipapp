use anyhow::{Context, Result};
use image::imageops::FilterType;
use image::{ImageReader, RgbaImage};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tiny_skia::{
    BlendMode, Color, FillRule, FilterQuality, GradientStop, LinearGradient, Mask, Paint, Path as SkPath,
    PathBuilder, Pixmap, PixmapPaint, Point, RadialGradient, Rect, SpreadMode, Stroke, Transform,
};

use crate::model::{BackgroundStyle, DecorationStyle, HexColor};

pub fn rounded_rect_path(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<SkPath> {
    let r = r.max(0.0).min(w * 0.5).min(h * 0.5);
    if r <= 0.1 {
        let rect = Rect::from_xywh(x, y, w, h)?;
        return Some(PathBuilder::from_rect(rect));
    }
    let k = 0.552_284_8 * r;
    let mut pb = PathBuilder::new();
    pb.move_to(x + r, y);
    pb.line_to(x + w - r, y);
    pb.cubic_to(x + w - r + k, y, x + w, y + r - k, x + w, y + r);
    pb.line_to(x + w, y + h - r);
    pb.cubic_to(x + w, y + h - r + k, x + w - r + k, y + h, x + w - r, y + h);
    pb.line_to(x + r, y + h);
    pb.cubic_to(x + r - k, y + h, x, y + h - r + k, x, y + h - r);
    pb.line_to(x, y + r);
    pb.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
    pb.close();
    pb.finish()
}

/// Approximates Apple's continuous-curvature superellipse (squircle).
pub fn squircle_path(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<SkPath> {
    let r = r.max(0.0).min(w * 0.5).min(h * 0.5);
    if r <= 0.1 {
        let rect = Rect::from_xywh(x, y, w, h)?;
        return Some(PathBuilder::from_rect(rect));
    }
    // Continuous corner factor stretches bezier shoulders slightly beyond circular arcs.
    let shoulder = (r * 1.28).min(w * 0.5).min(h * 0.5);
    let ctrl = r * 0.36;
    let mut pb = PathBuilder::new();
    pb.move_to(x + shoulder, y);
    pb.line_to(x + w - shoulder, y);
    pb.cubic_to(x + w - ctrl, y, x + w, y + ctrl, x + w, y + shoulder);
    pb.line_to(x + w, y + h - shoulder);
    pb.cubic_to(
        x + w,
        y + h - ctrl,
        x + w - ctrl,
        y + h,
        x + w - shoulder,
        y + h,
    );
    pb.line_to(x + shoulder, y + h);
    pb.cubic_to(x + ctrl, y + h, x, y + h - ctrl, x, y + h - shoulder);
    pb.line_to(x, y + shoulder);
    pb.cubic_to(x, y + ctrl, x + ctrl, y, x + shoulder, y);
    pb.close();
    pb.finish()
}

pub fn circle_path(cx: f32, cy: f32, r: f32) -> Option<SkPath> {
    PathBuilder::from_circle(cx, cy, r)
}

pub fn fill_rect_color(pixmap: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, color: Color) {
    let Some(rect) = Rect::from_xywh(x, y, w, h) else {
        return;
    };
    let mut paint = Paint::default();
    paint.set_color(color);
    paint.anti_alias = true;
    pixmap.fill_rect(rect, &paint, Transform::identity(), None);
}

#[allow(clippy::too_many_arguments)]
pub fn fill_rounded_rect(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    color: Color,
    transform: Transform,
) {
    let Some(path) = rounded_rect_path(x, y, w, h, r) else {
        return;
    };
    let mut paint = Paint::default();
    paint.set_color(color);
    paint.anti_alias = true;
    pixmap.fill_path(&path, &paint, FillRule::Winding, transform, None);
}

#[allow(clippy::too_many_arguments)]
pub fn stroke_rounded_rect(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    stroke_width: f32,
    color: Color,
    transform: Transform,
) {
    let Some(path) = rounded_rect_path(x, y, w, h, r) else {
        return;
    };
    let mut paint = Paint::default();
    paint.set_color(color);
    paint.anti_alias = true;
    let stroke = Stroke {
        width: stroke_width.max(0.5),
        ..Default::default()
    };
    pixmap.stroke_path(&path, &paint, &stroke, transform, None);
}

pub fn paint_background(pixmap: &mut Pixmap, bg: &BackgroundStyle) {
    let w = pixmap.width() as f32;
    let h = pixmap.height() as f32;
    let full = match Rect::from_xywh(0.0, 0.0, w, h) {
        Some(r) => r,
        None => return,
    };

    match bg {
        BackgroundStyle::Solid { color } => {
            pixmap.fill(color.to_skia_color());
        }
        BackgroundStyle::LinearGradient {
            start,
            mid,
            end,
            angle_deg,
        } => {
            let rad = (angle_deg - 90.0).to_radians();
            let dx = rad.cos();
            let dy = rad.sin();
            let half_len = 0.5 * (w * dx.abs() + h * dy.abs());
            let cx = w * 0.5;
            let cy = h * 0.5;
            let p0 = Point::from_xy(cx - dx * half_len, cy - dy * half_len);
            let p1 = Point::from_xy(cx + dx * half_len, cy + dy * half_len);
            let stops = if let Some(m) = mid {
                vec![
                    GradientStop::new(0.0, start.to_skia_color()),
                    GradientStop::new(0.5, m.to_skia_color()),
                    GradientStop::new(1.0, end.to_skia_color()),
                ]
            } else {
                vec![
                    GradientStop::new(0.0, start.to_skia_color()),
                    GradientStop::new(1.0, end.to_skia_color()),
                ]
            };
            if let Some(shader) =
                LinearGradient::new(p0, p1, stops, SpreadMode::Pad, Transform::identity())
            {
                let paint = Paint {
                    shader,
                    ..Default::default()
                };
                pixmap.fill_rect(full, &paint, Transform::identity(), None);
            } else {
                pixmap.fill(start.to_skia_color());
            }
        }
        BackgroundStyle::MeshGlow {
            base,
            glow_primary,
            glow_secondary,
            show_grid,
        } => {
            pixmap.fill(base.to_skia_color());
            let light = base.is_light();
            let alpha_main = if light { 125 } else { 145 };
            let alpha_sec = if light { 110 } else { 120 };
            let max_side = w.max(h);

            // Top-left / upper-right glow orb
            draw_radial_orb(
                pixmap,
                w * 0.2,
                h * 0.12,
                max_side * 0.62,
                glow_primary.with_alpha(alpha_main).to_skia_color(),
                glow_primary.with_alpha(0).to_skia_color(),
            );
            // Lower-right glow orb
            draw_radial_orb(
                pixmap,
                w * 0.85,
                h * 0.78,
                max_side * 0.68,
                glow_secondary.with_alpha(alpha_sec).to_skia_color(),
                glow_secondary.with_alpha(0).to_skia_color(),
            );
            // Subtle center accent highlight
            draw_radial_orb(
                pixmap,
                w * 0.55,
                h * 0.42,
                max_side * 0.42,
                glow_primary.with_alpha(if light { 50 } else { 60 }).to_skia_color(),
                glow_primary.with_alpha(0).to_skia_color(),
            );

            if *show_grid {
                let step = (w.min(h) / 14.0).max(20.0);
                let grid_color = if light {
                    Color::from_rgba8(15, 23, 42, 16)
                } else {
                    Color::from_rgba8(255, 255, 255, 18)
                };
                let mut paint = Paint::default();
                paint.set_color(grid_color);
                paint.anti_alias = true;
                let stroke = Stroke {
                    width: (w.min(h) / 720.0).max(0.8),
                    ..Default::default()
                };
                let mut pb = PathBuilder::new();
                let mut x = 0.0;
                while x <= w {
                    pb.move_to(x, 0.0);
                    pb.line_to(x, h);
                    x += step;
                }
                let mut y = 0.0;
                while y <= h {
                    pb.move_to(0.0, y);
                    pb.line_to(w, y);
                    y += step;
                }
                if let Some(path) = pb.finish() {
                    pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
                }
            }
        }
    }
}

pub fn paint_decoration(
    pixmap: &mut Pixmap,
    decoration: DecorationStyle,
    accent: HexColor,
    light_surface: bool,
) {
    let w = pixmap.width() as f32;
    let h = pixmap.height() as f32;
    let min_d = w.min(h);
    let max_d = w.max(h);

    match decoration {
        DecorationStyle::None => {}
        DecorationStyle::DotMatrix => {
            let step = (min_d / 16.0).max(16.0);
            let dot_r = (step * 0.065).max(1.2);
            let col = if light_surface {
                Color::from_rgba8(15, 23, 42, 24)
            } else {
                Color::from_rgba8(255, 255, 255, 26)
            };
            let mut paint = Paint::default();
            paint.set_color(col);
            paint.anti_alias = true;
            let mut y = step * 0.5;
            while y < h {
                let mut x = step * 0.5;
                while x < w {
                    if let Some(p) = circle_path(x, y, dot_r) {
                        pixmap.fill_path(&p, &paint, FillRule::Winding, Transform::identity(), None);
                    }
                    x += step;
                }
                y += step;
            }
        }
        DecorationStyle::DiagonalStripes => {
            let band_w = (min_d * 0.085).max(18.0);
            let step = band_w * 2.4;
            let col = if light_surface {
                accent.with_alpha(16).to_skia_color()
            } else {
                Color::from_rgba8(255, 255, 255, 13)
            };
            let mut paint = Paint::default();
            paint.set_color(col);
            paint.anti_alias = true;
            let rot = Transform::from_rotate_at(-32.0, w * 0.5, h * 0.5);
            let mut x = -max_d * 0.6;
            while x < max_d * 1.4 {
                if let Some(rect) = Rect::from_xywh(x, -max_d * 0.6, band_w, max_d * 2.2) {
                    let path = PathBuilder::from_rect(rect);
                    pixmap.fill_path(&path, &paint, FillRule::Winding, rot, None);
                }
                x += step;
            }
        }
        DecorationStyle::ConcentricRings => {
            let cx = w * 0.5;
            let cy = h * 0.54;
            let col = if light_surface {
                accent.with_alpha(30).to_skia_color()
            } else {
                Color::from_rgba8(255, 255, 255, 24)
            };
            let mut paint = Paint::default();
            paint.set_color(col);
            paint.anti_alias = true;
            let stroke = Stroke {
                width: (min_d / 360.0).max(1.2),
                ..Default::default()
            };
            for mult in [0.28_f32, 0.44, 0.62, 0.82] {
                if let Some(path) = circle_path(cx, cy, min_d * mult) {
                    pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
                }
            }
        }
        DecorationStyle::CornerOrbs => {
            let a1 = if light_surface { 34 } else { 42 };
            let a2 = if light_surface { 26 } else { 32 };
            draw_radial_orb(
                pixmap,
                w * 0.92,
                h * 0.08,
                min_d * 0.55,
                accent.with_alpha(a1).to_skia_color(),
                accent.with_alpha(0).to_skia_color(),
            );
            draw_radial_orb(
                pixmap,
                w * 0.08,
                h * 0.90,
                min_d * 0.60,
                accent.with_alpha(a2).to_skia_color(),
                accent.with_alpha(0).to_skia_color(),
            );
        }
        DecorationStyle::BottomWave => {
            let mut pb = PathBuilder::new();
            pb.move_to(0.0, h * 0.78);
            pb.cubic_to(w * 0.28, h * 0.66, w * 0.62, h * 0.88, w, h * 0.74);
            pb.line_to(w, h);
            pb.line_to(0.0, h);
            pb.close();
            if let Some(path) = pb.finish() {
                let mut paint = Paint::default();
                paint.set_color(if light_surface {
                    accent.with_alpha(26).to_skia_color()
                } else {
                    accent.with_alpha(48).to_skia_color()
                });
                paint.anti_alias = true;
                pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
            }
            let mut pb2 = PathBuilder::new();
            pb2.move_to(0.0, h * 0.86);
            pb2.cubic_to(w * 0.35, h * 0.94, w * 0.70, h * 0.76, w, h * 0.84);
            pb2.line_to(w, h);
            pb2.line_to(0.0, h);
            pb2.close();
            if let Some(path) = pb2.finish() {
                let mut paint = Paint::default();
                paint.set_color(if light_surface {
                    accent.with_alpha(18).to_skia_color()
                } else {
                    Color::from_rgba8(255, 255, 255, 16)
                });
                paint.anti_alias = true;
                pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
            }
        }
        DecorationStyle::GeometricSplit => {
            let mut pb = PathBuilder::new();
            pb.move_to(0.0, h * 0.56);
            pb.line_to(w, h * 0.34);
            pb.line_to(w, h);
            pb.line_to(0.0, h);
            pb.close();
            if let Some(path) = pb.finish() {
                let mut paint = Paint::default();
                paint.set_color(if light_surface {
                    accent.with_alpha(18).to_skia_color()
                } else {
                    Color::from_rgba8(255, 255, 255, 12)
                });
                paint.anti_alias = true;
                pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
            }
            let mut line = PathBuilder::new();
            line.move_to(0.0, h * 0.56);
            line.line_to(w, h * 0.34);
            if let Some(path) = line.finish() {
                let mut paint = Paint::default();
                paint.set_color(accent.with_alpha(if light_surface { 44 } else { 64 }).to_skia_color());
                paint.anti_alias = true;
                let stroke = Stroke {
                    width: (min_d / 320.0).max(1.2),
                    ..Default::default()
                };
                pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
            }
        }
        DecorationStyle::GlowGrid => {
            let step = (min_d / 14.0).max(20.0);
            let grid_color = if light_surface {
                Color::from_rgba8(15, 23, 42, 16)
            } else {
                Color::from_rgba8(255, 255, 255, 18)
            };
            let mut paint = Paint::default();
            paint.set_color(grid_color);
            paint.anti_alias = true;
            let stroke = Stroke {
                width: (min_d / 720.0).max(0.8),
                ..Default::default()
            };
            let mut pb = PathBuilder::new();
            let mut x = 0.0;
            while x <= w {
                pb.move_to(x, 0.0);
                pb.line_to(x, h);
                x += step;
            }
            let mut y = 0.0;
            while y <= h {
                pb.move_to(0.0, y);
                pb.line_to(w, y);
                y += step;
            }
            if let Some(path) = pb.finish() {
                pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
            }
            draw_radial_orb(
                pixmap,
                w * 0.5,
                h * 0.32,
                min_d * 0.58,
                accent.with_alpha(if light_surface { 26 } else { 42 }).to_skia_color(),
                accent.with_alpha(0).to_skia_color(),
            );
        }
    }
}

pub fn draw_radial_orb(
    pixmap: &mut Pixmap,
    cx: f32,
    cy: f32,
    radius: f32,
    inner: Color,
    outer: Color,
) {
    let Some(full) = Rect::from_xywh(0.0, 0.0, pixmap.width() as f32, pixmap.height() as f32)
    else {
        return;
    };
    let center = Point::from_xy(cx, cy);
    let stops = vec![GradientStop::new(0.0, inner), GradientStop::new(1.0, outer)];
    if let Some(shader) = RadialGradient::new(
        center,
        0.0,
        center,
        radius.max(1.0),
        stops,
        SpreadMode::Pad,
        Transform::identity(),
    ) {
        let paint = Paint {
            shader,
            blend_mode: BlendMode::SourceOver,
            ..Default::default()
        };
        pixmap.fill_rect(full, &paint, Transform::identity(), None);
    }
}

#[allow(clippy::too_many_arguments)]
pub fn draw_soft_shadow(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    radius: f32,
    spread: f32,
    offset_y: f32,
    passes: usize,
    base_alpha: u8,
    transform: Transform,
) {
    let passes = passes.max(1);
    let mut paint = Paint {
        anti_alias: true,
        ..Default::default()
    };
    for i in (0..passes).rev() {
        let t = (i + 1) as f32 / passes as f32;
        let pad = spread * t;
        let alpha = ((base_alpha as f32) * (1.0 - t * 0.72) / (passes as f32 * 0.42))
            .clamp(2.0, 60.0) as u8;
        paint.set_color(Color::from_rgba8(6, 8, 18, alpha));
        if let Some(path) = rounded_rect_path(
            x - pad,
            y - pad * 0.5 + offset_y * t,
            w + pad * 2.0,
            h + pad * 1.6,
            radius + pad * 0.65,
        ) {
            pixmap.fill_path(&path, &paint, FillRule::Winding, transform, None);
        }
    }
}

pub fn rgba_image_to_pixmap(img: &RgbaImage) -> Option<Pixmap> {
    let (w, h) = img.dimensions();
    let mut pixmap = Pixmap::new(w, h)?;
    let dst = pixmap.data_mut();
    for (src_px, dst_px) in img
        .as_raw()
        .as_chunks::<4>()
        .0
        .iter()
        .zip(dst.as_chunks_mut::<4>().0.iter_mut())
    {
        let a = src_px[3] as u16;
        dst_px[0] = ((src_px[0] as u16 * a + 127) / 255) as u8;
        dst_px[1] = ((src_px[1] as u16 * a + 127) / 255) as u8;
        dst_px[2] = ((src_px[2] as u16 * a + 127) / 255) as u8;
        dst_px[3] = a as u8;
    }
    Some(pixmap)
}

pub fn load_source_image(
    cache: &mut HashMap<PathBuf, Arc<RgbaImage>>,
    path: &Path,
    target_svg_size: u32,
) -> Result<Arc<RgbaImage>> {
    let is_svg = path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("svg"));

    if !is_svg {
        if let Some(cached) = cache.get(path) {
            return Ok(cached.clone());
        }
        let img = ImageReader::open(path)
            .with_context(|| format!("Failed to open image {}", path.display()))?
            .decode()
            .with_context(|| format!("Failed to decode image {}", path.display()))?
            .to_rgba8();
        let arc = Arc::new(img);
        cache.insert(path.to_path_buf(), arc.clone());
        return Ok(arc);
    }

    // For SVG rasterize at target resolution for razor-sharp output.
    let svg_bytes =
        fs::read(path).with_context(|| format!("Failed to read SVG {}", path.display()))?;
    let pixmap = render_svg_bytes_to_pixmap(&svg_bytes, target_svg_size)
        .with_context(|| format!("Failed to render SVG {}", path.display()))?;
    let out_w = pixmap.width();
    let out_h = pixmap.height();
    let straight = crate::render::pixmap_to_rgba8(&pixmap);
    let img = RgbaImage::from_raw(out_w, out_h, straight)
        .context("Failed to construct RGBA image from SVG")?;
    Ok(Arc::new(img))
}

/// Rasterizes raw SVG bytes into a premultiplied `tiny_skia::Pixmap` scaled so its
/// longest edge equals `target_size` (minimum 64px) for razor-sharp vector output.
pub fn render_svg_bytes_to_pixmap(svg_bytes: &[u8], target_size: u32) -> Result<Pixmap> {
    let opts = resvg::usvg::Options::default();
    let resolvers = resvg::usvg::Resolvers::default();
    let tree = resvg::usvg::Tree::from_data(svg_bytes, &opts, &resolvers)
        .context("Failed to parse SVG bytes")?;
    let size = tree.size();
    let max_dim = size.width().max(size.height()).max(1.0);
    let scale = target_size.max(64) as f32 / max_dim;
    let out_w = ((size.width() * scale).round() as u32).max(1);
    let out_h = ((size.height() * scale).round() as u32).max(1);
    let mut pixmap = Pixmap::new(out_w, out_h).context("Failed to allocate SVG pixmap")?;
    let transform = Transform::from_scale(scale, scale);
    resvg::render(&tree, transform, &mut pixmap.as_mut());
    Ok(pixmap)
}

#[allow(clippy::too_many_arguments)]
pub fn blit_image_cover(
    pixmap: &mut Pixmap,
    src: &RgbaImage,
    dx: f32,
    dy: f32,
    dw: f32,
    dh: f32,
    clip_radius: f32,
    transform: Transform,
    fast_preview: bool,
) {
    let target_w = dw.round().max(1.0) as u32;
    let target_h = dh.round().max(1.0) as u32;
    let (sw, sh) = src.dimensions();
    if sw == 0 || sh == 0 {
        return;
    }

    let scale = (target_w as f32 / sw as f32).max(target_h as f32 / sh as f32);
    let crop_w = ((target_w as f32 / scale).round() as u32).clamp(1, sw);
    let crop_h = ((target_h as f32 / scale).round() as u32).clamp(1, sh);
    let crop_x = (sw.saturating_sub(crop_w)) / 2;
    let crop_y = (sh.saturating_sub(crop_h)) / 2;

    let cropped = image::imageops::crop_imm(src, crop_x, crop_y, crop_w, crop_h).to_image();
    let filter = if fast_preview {
        FilterType::Triangle
    } else {
        FilterType::Lanczos3
    };
    let resized = image::imageops::resize(&cropped, target_w, target_h, filter);
    let Some(src_pm) = rgba_image_to_pixmap(&resized) else {
        return;
    };

    let mut mask = Mask::new(pixmap.width(), pixmap.height());
    if let (Some(m), Some(path)) = (mask.as_mut(), rounded_rect_path(dx, dy, dw, dh, clip_radius)) {
        m.fill_path(&path, FillRule::Winding, true, transform);
    }

    let paint = PixmapPaint {
        opacity: 1.0,
        blend_mode: BlendMode::SourceOver,
        quality: FilterQuality::Bilinear,
    };
    let draw_tx = transform.pre_translate(dx, dy);
    pixmap.draw_pixmap(0, 0, src_pm.as_ref(), &paint, draw_tx, mask.as_ref());
}

pub fn blit_image_contain(
    pixmap: &mut Pixmap,
    src: &RgbaImage,
    dx: f32,
    dy: f32,
    dw: f32,
    dh: f32,
    fast_preview: bool,
) {
    let (sw, sh) = src.dimensions();
    if sw == 0 || sh == 0 || dw <= 1.0 || dh <= 1.0 {
        return;
    }
    let scale = (dw / sw as f32).min(dh / sh as f32);
    let tw = ((sw as f32 * scale).round() as u32).max(1);
    let th = ((sh as f32 * scale).round() as u32).max(1);
    let filter = if fast_preview {
        FilterType::Triangle
    } else {
        FilterType::Lanczos3
    };
    let resized = image::imageops::resize(src, tw, th, filter);
    let Some(src_pm) = rgba_image_to_pixmap(&resized) else {
        return;
    };
    let ox = dx + (dw - tw as f32) * 0.5;
    let oy = dy + (dh - th as f32) * 0.5;
    let paint = PixmapPaint {
        opacity: 1.0,
        blend_mode: BlendMode::SourceOver,
        quality: FilterQuality::Bilinear,
    };
    pixmap.draw_pixmap(
        0,
        0,
        src_pm.as_ref(),
        &paint,
        Transform::from_translate(ox, oy),
        None,
    );
}

/// Renders a polished wireframe app screen inside `screen_rect` when no screenshot is uploaded.
#[allow(clippy::too_many_arguments)]
pub fn draw_placeholder_app_ui(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    clip_radius: f32,
    slide_index: usize,
    accent: HexColor,
    is_dark_bg: bool,
    transform: Transform,
) {
    let uw = w.round().max(1.0) as u32;
    let uh = h.round().max(1.0) as u32;
    let Some(mut ui) = Pixmap::new(uw, uh) else {
        return;
    };

    let sf = uw as f32;
    let sh = uh as f32;
    let dark_ui = is_dark_bg || slide_index.is_multiple_of(2);
    let surface = if dark_ui {
        Color::from_rgba8(15, 20, 34, 255)
    } else {
        Color::from_rgba8(246, 248, 252, 255)
    };
    let card_bg = if dark_ui {
        Color::from_rgba8(26, 33, 54, 255)
    } else {
        Color::from_rgba8(255, 255, 255, 255)
    };
    let border = if dark_ui {
        Color::from_rgba8(255, 255, 255, 22)
    } else {
        Color::from_rgba8(15, 23, 42, 18)
    };
    let text_hi = if dark_ui {
        Color::from_rgba8(241, 245, 249, 240)
    } else {
        Color::from_rgba8(15, 23, 42, 235)
    };
    let text_muted = if dark_ui {
        Color::from_rgba8(148, 163, 184, 150)
    } else {
        Color::from_rgba8(100, 116, 139, 140)
    };
    let acc = accent.to_skia_color();
    let acc_soft = accent.with_alpha(if dark_ui { 65 } else { 42 }).to_skia_color();
    let id_tx = Transform::identity();

    ui.fill(surface);
    // Ambient top glow inside mock screen
    draw_radial_orb(
        &mut ui,
        sf * 0.78,
        sh * 0.08,
        sf * 0.75,
        accent.with_alpha(if dark_ui { 68 } else { 36 }).to_skia_color(),
        accent.with_alpha(0).to_skia_color(),
    );

    let pad = sf * 0.068;
    // Status bar placeholders
    fill_rounded_rect(&mut ui, pad, sh * 0.025, sf * 0.14, sh * 0.012, sh * 0.006, text_hi, id_tx);
    fill_rounded_rect(
        &mut ui,
        sf - pad - sf * 0.16,
        sh * 0.025,
        sf * 0.16,
        sh * 0.012,
        sh * 0.006,
        text_muted,
        id_tx,
    );

    // Header greeting bars
    let header_y = sh * 0.075;
    fill_rounded_rect(&mut ui, pad, header_y, sf * 0.34, sh * 0.013, 6.0, text_muted, id_tx);
    fill_rounded_rect(
        &mut ui,
        pad,
        header_y + sh * 0.024,
        sf * 0.56,
        sh * 0.026,
        8.0,
        text_hi,
        id_tx,
    );
    // Avatar circle
    if let Some(av) = circle_path(sf - pad - sf * 0.06, header_y + sh * 0.028, sf * 0.056) {
        let mut p = Paint::default();
        p.set_color(acc);
        p.anti_alias = true;
        ui.fill_path(&av, &p, FillRule::Winding, id_tx, None);
    }

    // Hero feature card
    let hero_y = sh * 0.165;
    let hero_h = sh * 0.21;
    fill_rounded_rect(&mut ui, pad, hero_y, sf - pad * 2.0, hero_h, sf * 0.055, card_bg, id_tx);
    stroke_rounded_rect(
        &mut ui,
        pad,
        hero_y,
        sf - pad * 2.0,
        hero_h,
        sf * 0.055,
        1.5,
        border,
        id_tx,
    );
    // Accent pill inside hero card
    fill_rounded_rect(
        &mut ui,
        pad + sf * 0.055,
        hero_y + sh * 0.028,
        sf * 0.28,
        sh * 0.024,
        sh * 0.012,
        acc_soft,
        id_tx,
    );
    fill_rounded_rect(
        &mut ui,
        pad + sf * 0.055,
        hero_y + sh * 0.072,
        sf * 0.45,
        sh * 0.032,
        8.0,
        text_hi,
        id_tx,
    );
    // Progress track & fill
    let bar_w = sf - pad * 2.0 - sf * 0.11;
    let bar_y = hero_y + sh * 0.138;
    fill_rounded_rect(&mut ui, pad + sf * 0.055, bar_y, bar_w, sh * 0.018, sh * 0.009, border, id_tx);
    let fill_pct = [0.76, 0.62, 0.88, 0.71][slide_index % 4];
    fill_rounded_rect(
        &mut ui,
        pad + sf * 0.055,
        bar_y,
        bar_w * fill_pct,
        sh * 0.018,
        sh * 0.009,
        acc,
        id_tx,
    );

    // Chart or 2-column KPI tiles depending on slide index
    let mid_y = hero_y + hero_h + sh * 0.03;
    if slide_index % 2 == 1 {
        let chart_h = sh * 0.23;
        fill_rounded_rect(&mut ui, pad, mid_y, sf - pad * 2.0, chart_h, sf * 0.05, card_bg, id_tx);
        stroke_rounded_rect(
            &mut ui,
            pad,
            mid_y,
            sf - pad * 2.0,
            chart_h,
            sf * 0.05,
            1.5,
            border,
            id_tx,
        );
        let bars = [0.35, 0.58, 0.44, 0.78, 0.66, 0.92, 0.74];
        let inner_w = sf - pad * 2.0 - sf * 0.12;
        let slot = inner_w / bars.len() as f32;
        let bw = slot * 0.58;
        let base_y = mid_y + chart_h - sh * 0.032;
        let max_bh = chart_h - sh * 0.075;
        for (i, frac) in bars.iter().enumerate() {
            let bh = max_bh * frac;
            let bx = pad + sf * 0.06 + i as f32 * slot + (slot - bw) * 0.5;
            let c = if i == 5 { acc } else { acc_soft };
            fill_rounded_rect(&mut ui, bx, base_y - bh, bw, bh, bw * 0.35, c, id_tx);
        }
    } else {
        let tile_gap = sf * 0.038;
        let tile_w = (sf - pad * 2.0 - tile_gap) * 0.5;
        let tile_h = sh * 0.14;
        for i in 0..2 {
            let tx = pad + i as f32 * (tile_w + tile_gap);
            fill_rounded_rect(&mut ui, tx, mid_y, tile_w, tile_h, sf * 0.048, card_bg, id_tx);
            stroke_rounded_rect(&mut ui, tx, mid_y, tile_w, tile_h, sf * 0.048, 1.5, border, id_tx);
            fill_rounded_rect(
                &mut ui,
                tx + sf * 0.04,
                mid_y + sh * 0.022,
                sf * 0.09,
                sf * 0.09,
                sf * 0.026,
                if i == 0 { acc } else { acc_soft },
                id_tx,
            );
            fill_rounded_rect(
                &mut ui,
                tx + sf * 0.04,
                mid_y + sh * 0.082,
                tile_w * 0.62,
                sh * 0.022,
                6.0,
                text_hi,
                id_tx,
            );
            fill_rounded_rect(
                &mut ui,
                tx + sf * 0.04,
                mid_y + sh * 0.112,
                tile_w * 0.42,
                sh * 0.011,
                5.0,
                text_muted,
                id_tx,
            );
        }
    }

    // List rows
    let mut row_y = mid_y + if slide_index % 2 == 1 { sh * 0.258 } else { sh * 0.168 };
    let row_h = sh * 0.072;
    let row_gap = sh * 0.018;
    for idx in 0..3 {
        if row_y + row_h > sh * 0.89 {
            break;
        }
        fill_rounded_rect(&mut ui, pad, row_y, sf - pad * 2.0, row_h, sf * 0.036, card_bg, id_tx);
        stroke_rounded_rect(
            &mut ui,
            pad,
            row_y,
            sf - pad * 2.0,
            row_h,
            sf * 0.036,
            1.2,
            border,
            id_tx,
        );
        fill_rounded_rect(
            &mut ui,
            pad + sf * 0.035,
            row_y + row_h * 0.24,
            row_h * 0.52,
            row_h * 0.52,
            row_h * 0.18,
            if idx == 0 { acc } else { acc_soft },
            id_tx,
        );
        fill_rounded_rect(
            &mut ui,
            pad + sf * 0.145,
            row_y + row_h * 0.27,
            sf * (0.42 - idx as f32 * 0.04),
            row_h * 0.18,
            5.0,
            text_hi,
            id_tx,
        );
        fill_rounded_rect(
            &mut ui,
            pad + sf * 0.145,
            row_y + row_h * 0.57,
            sf * 0.26,
            row_h * 0.13,
            4.0,
            text_muted,
            id_tx,
        );
        row_y += row_h + row_gap;
    }

    // Bottom tab bar
    let nav_h = sh * 0.075;
    let nav_y = sh - nav_h;
    fill_rect_color(
        &mut ui,
        0.0,
        nav_y,
        sf,
        nav_h,
        if dark_ui {
            Color::from_rgba8(18, 24, 42, 245)
        } else {
            Color::from_rgba8(255, 255, 255, 245)
        },
    );
    let active_tab = slide_index % 4;
    for i in 0..4 {
        let tx = sf * (0.125 + i as f32 * 0.25);
        let dot_r = sf * 0.026;
        if let Some(c) = circle_path(tx, nav_y + nav_h * 0.42, dot_r) {
            let mut p = Paint::default();
            p.set_color(if i == active_tab { acc } else { text_muted });
            p.anti_alias = true;
            ui.fill_path(&c, &p, FillRule::Winding, id_tx, None);
        }
    }

    // Composite mock screen clipped to rounded rect with transform
    let mut mask = Mask::new(pixmap.width(), pixmap.height());
    if let (Some(m), Some(path)) = (mask.as_mut(), rounded_rect_path(x, y, w, h, clip_radius)) {
        m.fill_path(&path, FillRule::Winding, true, transform);
    }
    let paint = PixmapPaint {
        opacity: 1.0,
        blend_mode: BlendMode::SourceOver,
        quality: FilterQuality::Bilinear,
    };
    pixmap.draw_pixmap(
        0,
        0,
        ui.as_ref(),
        &paint,
        transform.pre_translate(x, y),
        mask.as_ref(),
    );
}

#[cfg(test)]
mod tests {
    use super::render_svg_bytes_to_pixmap;

    #[test]
    fn brand_logo_svgs_render_non_empty_with_resvg() {
        let master = include_bytes!("../../../../assets/icon/shipapp-icon.svg");
        let macos = include_bytes!("../../../../assets/icon/shipapp-icon-macos.svg");

        for (name, bytes) in [("master", master.as_slice()), ("macos", macos.as_slice())] {
            let pixmap = render_svg_bytes_to_pixmap(bytes, 64)
                .unwrap_or_else(|e| panic!("failed to render {name} SVG: {e}"));
            assert_eq!(pixmap.width(), 64, "{name} width");
            assert_eq!(pixmap.height(), 64, "{name} height");
            let opaque_pixels = pixmap
                .data()
                .as_chunks::<4>()
                .0
                .iter()
                .filter(|px| px[3] > 200)
                .count();
            assert!(
                opaque_pixels > 1800,
                "{name} SVG rendered too few opaque pixels: {opaque_pixels}"
            );
        }
    }
}

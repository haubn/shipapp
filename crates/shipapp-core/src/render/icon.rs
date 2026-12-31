use anyhow::{Context, Result};
use cosmic_text::Align;
use std::path::Path;
use tiny_skia::{
    BlendMode, Color, FillRule, FilterQuality, GradientStop, LinearGradient, Mask, Paint, Pixmap,
    PixmapPaint, Point, SpreadMode, Stroke, Transform,
};

use crate::model::{HexColor, ShipProject};
use crate::project_io::resolve_asset_path;
use crate::render::RenderEngine;
use crate::render::canvas::{blit_image_contain, circle_path, load_source_image, rounded_rect_path, squircle_path};
use crate::render::text::{TextDrawParams, draw_text};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconMask {
    RawSquare,
    IosSquircle,
    AndroidCircle,
    AndroidRoundedSquare,
    AdaptiveForeground,
}

impl RenderEngine {
    pub fn render_icon(
        &mut self,
        project: &ShipProject,
        size: u32,
        project_dir: Option<&Path>,
        mask: IconMask,
        flatten_alpha: bool,
    ) -> Result<Pixmap> {
        let size = size.max(16);
        let sf = size as f32;
        let mut content = Pixmap::new(size, size).context("Failed to allocate icon pixmap")?;
        let cfg = &project.icon;
        let is_adaptive_fg = mask == IconMask::AdaptiveForeground;

        if !is_adaptive_fg {
            // Paint background fill or subtle diagonal gradient for default monogram
            if cfg.source_path.is_some() {
                content.fill(cfg.background_color.with_alpha(255).to_skia_color());
            } else {
                let stops = vec![
                    GradientStop::new(0.0, cfg.background_color.with_alpha(255).to_skia_color()),
                    GradientStop::new(1.0, cfg.monogram_accent.with_alpha(255).to_skia_color()),
                ];
                if let Some(shader) = LinearGradient::new(
                    Point::from_xy(0.0, 0.0),
                    Point::from_xy(sf, sf),
                    stops,
                    SpreadMode::Pad,
                    Transform::identity(),
                ) {
                    let p = Paint {
                        shader,
                        ..Default::default()
                    };
                    if let Some(rect) = tiny_skia::Rect::from_xywh(0.0, 0.0, sf, sf) {
                        content.fill_rect(rect, &p, Transform::identity(), None);
                    }
                } else {
                    content.fill(cfg.background_color.with_alpha(255).to_skia_color());
                }
            }
        }

        let effective_pad = if is_adaptive_fg {
            // Android Adaptive Icons keep critical artwork inside the central 66% safe zone.
            (0.18 + (cfg.padding_pct / 100.0) * 0.25).clamp(0.16, 0.34)
        } else {
            (cfg.padding_pct / 100.0).clamp(0.0, 0.35)
        };
        let inset = sf * effective_pad;
        let inner = (sf - inset * 2.0).max(8.0);

        let src_img = cfg
            .source_path
            .as_ref()
            .filter(|s| !s.trim().is_empty())
            .map(|raw| resolve_asset_path(raw, project_dir))
            .and_then(|p| load_source_image(&mut self.image_cache, &p, size).ok());

        if let Some(img) = src_img {
            blit_image_contain(&mut content, &img, inset, inset, inner, inner, size <= 256);
        } else {
            self.draw_default_monogram(&mut content, project, inset, inner, is_adaptive_fg);
        }

        // Apply mask if requested
        let mut out = Pixmap::new(size, size).context("Failed to allocate masked icon pixmap")?;
        if flatten_alpha && mask == IconMask::RawSquare {
            out.fill(cfg.background_color.with_alpha(255).to_skia_color());
        }

        let mask_shape = match mask {
            IconMask::RawSquare | IconMask::AdaptiveForeground => None,
            IconMask::IosSquircle => squircle_path(0.0, 0.0, sf, sf, sf * 0.225),
            IconMask::AndroidCircle => circle_path(sf * 0.5, sf * 0.5, sf * 0.5),
            IconMask::AndroidRoundedSquare => rounded_rect_path(0.0, 0.0, sf, sf, sf * 0.16),
        };

        if let Some(path) = mask_shape {
            let mut m = Mask::new(size, size).context("Failed to allocate icon mask")?;
            m.fill_path(&path, FillRule::Winding, true, Transform::identity());
            let paint = PixmapPaint {
                opacity: 1.0,
                blend_mode: BlendMode::SourceOver,
                quality: FilterQuality::Bilinear,
            };
            out.draw_pixmap(0, 0, content.as_ref(), &paint, Transform::identity(), Some(&m));
        } else {
            let paint = PixmapPaint {
                opacity: 1.0,
                blend_mode: BlendMode::SourceOver,
                quality: FilterQuality::Bilinear,
            };
            out.draw_pixmap(0, 0, content.as_ref(), &paint, Transform::identity(), None);
        }

        Ok(out)
    }

    fn draw_default_monogram(
        &mut self,
        pixmap: &mut Pixmap,
        project: &ShipProject,
        inset: f32,
        inner: f32,
        transparent_bg: bool,
    ) {
        let sf = pixmap.width() as f32;
        if !transparent_bg {
            // Subtle decorative inner ring + highlight orb
            if let Some(ring) = circle_path(sf * 0.5, sf * 0.5, inner * 0.50) {
                let mut paint = Paint::default();
                paint.set_color(Color::from_rgba8(255, 255, 255, 38));
                paint.anti_alias = true;
                let stroke = Stroke {
                    width: (sf * 0.028).max(1.2),
                    ..Default::default()
                };
                pixmap.stroke_path(&ring, &paint, &stroke, Transform::identity(), None);
            }
        } else {
            // Solid emblem backing for adaptive foreground layer
            if let Some(disc) = squircle_path(inset, inset, inner, inner, inner * 0.28) {
                let mut paint = Paint::default();
                paint.set_color(project.icon.monogram_accent.to_skia_color());
                paint.anti_alias = true;
                pixmap.fill_path(&disc, &paint, FillRule::Winding, Transform::identity(), None);
            }
        }

        // Geometric rocket / sparkle card shape behind initial
        if let Some(card) = squircle_path(
            inset + inner * 0.14,
            inset + inner * 0.14,
            inner * 0.72,
            inner * 0.72,
            inner * 0.2,
        ) {
            let mut paint = Paint::default();
            paint.set_color(Color::from_rgba8(255, 255, 255, 34));
            paint.anti_alias = true;
            pixmap.fill_path(&card, &paint, FillRule::Winding, Transform::identity(), None);
        }

        // Initials from app_name
        let initials = extract_initials(&project.app_name);
        let font_size = inner * if initials.chars().count() == 1 { 0.54 } else { 0.42 };
        let line_height = font_size * 1.08;
        let text_y = inset + (inner - line_height) * 0.46;
        draw_text(
            pixmap,
            &mut self.font_system,
            &mut self.swash_cache,
            &initials,
            TextDrawParams {
                x: inset,
                y: text_y,
                max_width: inner,
                font_size,
                line_height,
                color: HexColor::WHITE,
                family: "DejaVu Sans",
                bold: true,
                align: Align::Center,
                max_lines: Some(1),
            },
        );
    }
}

fn extract_initials(app_name: &str) -> String {
    let words: Vec<&str> = app_name.split_whitespace().collect();
    if words.len() >= 2 {
        let mut s = String::new();
        if let Some(c) = words[0].chars().next() {
            s.push(c.to_ascii_uppercase());
        }
        if let Some(c) = words[1].chars().next() {
            s.push(c.to_ascii_uppercase());
        }
        if !s.is_empty() {
            return s;
        }
    }
    let trimmed = app_name.trim();
    if let Some(c) = trimmed.chars().next() {
        c.to_uppercase().collect()
    } else {
        "S".into()
    }
}

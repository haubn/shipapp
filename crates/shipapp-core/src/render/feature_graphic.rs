use anyhow::{Context, Result};
use cosmic_text::Align;
use std::path::Path;
use tiny_skia::{Color, Paint, PathBuilder, Pixmap, Stroke, StrokeDash, Transform};

use crate::model::{BannerLayout, DeviceFrameStyle, ShipProject};
use crate::project_io::resolve_asset_path;
use crate::render::canvas::{blit_image_cover, load_source_image, paint_background};
use crate::render::device::{DeviceRenderParams, draw_device_mockup};
use crate::render::icon::IconMask;
use crate::render::text::{
    TextDrawParams, draw_badge_pill, draw_text, measure_text_height, resolve_locale_font,
};
use crate::render::{RenderEngine, scale_dimensions};
use crate::specs::{DeviceKind, GOOGLE_PLAY_FEATURE_GRAPHIC, is_rtl_locale};

impl RenderEngine {
    /// Renders Google Play Feature Graphic (1024×500).
    /// Always pass `show_guides = false` during export!
    pub fn render_feature_graphic(
        &mut self,
        project: &ShipProject,
        locale: &str,
        project_dir: Option<&Path>,
        show_guides: bool,
        max_preview_dim: Option<u32>,
    ) -> Result<Pixmap> {
        let (target_w, target_h) = GOOGLE_PLAY_FEATURE_GRAPHIC;
        let (canvas_w, canvas_h) = scale_dimensions(target_w, target_h, max_preview_dim);
        let mut pixmap =
            Pixmap::new(canvas_w, canvas_h).context("Failed to allocate feature graphic pixmap")?;
        let fast_preview = max_preview_dim.is_some();

        let fg = &project.feature_graphic;
        paint_background(&mut pixmap, &fg.background);

        let w = canvas_w as f32;
        let h = canvas_h as f32;
        if let Some(resolved) = project.resolve_feature_background_image(locale, project_dir)
            && let Ok(bg_img) =
                load_source_image(&mut self.image_cache, &resolved, canvas_w.max(canvas_h))
        {
            blit_image_cover(
                &mut pixmap,
                &bg_img,
                0.0,
                0.0,
                w,
                h,
                0.0,
                Transform::identity(),
                fast_preview,
            );
        }
        let dark_bg = !fg.background.is_light_surface();
        let accent = fg.background.accent_color();
        let copy = project.resolve_banner_text(locale);
        let rtl = is_rtl_locale(locale);

        let icon_pm = if fg.show_icon {
            let icon_px = (h * 0.24).round().max(32.0) as u32;
            self.render_icon(project, icon_px, project_dir, IconMask::IosSquircle, false)
                .ok()
        } else {
            None
        };

        let screenshot = fg
            .preview_screenshot_path
            .as_ref()
            .filter(|s| !s.trim().is_empty())
            .map(|raw| resolve_asset_path(raw, project_dir))
            .or_else(|| project.resolve_slide_screenshot(0, locale, project_dir))
            .and_then(|p| load_source_image(&mut self.image_cache, &p, canvas_w).ok());

        let base_font = project
            .slides
            .first()
            .map(|s| s.font_family.as_str())
            .unwrap_or("Sans-Serif");
        let resolved_font = resolve_locale_font(&self.font_system, base_font, locale);
        let font = resolved_font.as_str();

        let pad_x = w * 0.068;
        let show_phone = fg.show_phone_preview && fg.layout != BannerLayout::CenteredMinimal;

        if show_phone {
            let phone_h = h * 1.18;
            let phone_w = phone_h * 0.465;
            let (phone_x, angle) = match fg.layout {
                BannerLayout::PhoneLeftTextRight => (pad_x * 0.55, 6.0),
                _ => (w - pad_x * 0.55 - phone_w, -6.0),
            };
            let phone_y = h * 0.08;
            draw_device_mockup(
                &mut pixmap,
                DeviceRenderParams {
                    x: phone_x,
                    y: phone_y,
                    width: phone_w,
                    height: phone_h,
                    angle_deg: angle,
                    frame: DeviceFrameStyle::AndroidDark,
                    kind: DeviceKind::Phone,
                    show_shadow: true,
                    screenshot: screenshot.as_deref(),
                    slide_index: 0,
                    accent,
                    dark_bg,
                    fast_preview,
                },
            );
        }

        let (text_x, text_w, align) = match fg.layout {
            BannerLayout::CenteredMinimal => (w * 0.12, w * 0.76, Align::Center),
            BannerLayout::PhoneLeftTextRight => {
                let x = if show_phone { w * 0.41 } else { pad_x };
                let a = if rtl { Align::Right } else { Align::Left };
                (x, w - x - pad_x, a)
            }
            BannerLayout::IconLeftPhoneRight => {
                let tw = if show_phone { w * 0.57 } else { w - pad_x * 2.0 };
                let a = if rtl { Align::Right } else { Align::Left };
                (pad_x, tw, a)
            }
        };

        let badge_fs = h * 0.036;
        let head_fs = h * 0.088;
        let head_lh = head_fs * 1.18;
        let tag_fs = h * 0.046;
        let tag_lh = tag_fs * 1.32;
        let icon_h = icon_pm.as_ref().map(|p| p.height() as f32).unwrap_or(0.0);

        let badge_h = if !copy.badge.trim().is_empty() {
            badge_fs * 2.16
        } else {
            0.0
        };
        let head_h = measure_text_height(
            &mut self.font_system,
            &copy.headline,
            text_w,
            head_fs,
            head_lh,
            font,
            true,
            align,
            Some(3),
        );
        let tag_h = measure_text_height(
            &mut self.font_system,
            &copy.tagline,
            text_w,
            tag_fs,
            tag_lh,
            font,
            false,
            align,
            Some(2),
        );

        let gap_icon = if icon_pm.is_some() { h * 0.04 } else { 0.0 };
        let gap_bh = if badge_h > 0.0 && head_h > 0.0 { h * 0.032 } else { 0.0 };
        let gap_ht = if head_h > 0.0 && tag_h > 0.0 { h * 0.025 } else { 0.0 };
        let top_row_h = if align != Align::Center && icon_pm.is_some() {
            icon_h.max(badge_h)
        } else {
            icon_h + gap_icon + badge_h
        };
        let total_h = top_row_h + gap_bh + head_h + gap_ht + tag_h;
        let mut cy = (h - total_h) * 0.5;

        if align == Align::Center {
            if let Some(pm) = icon_pm.as_ref() {
                let ix = (w - pm.width() as f32) * 0.5;
                let paint = tiny_skia::PixmapPaint {
                    opacity: 1.0,
                    blend_mode: tiny_skia::BlendMode::SourceOver,
                    quality: tiny_skia::FilterQuality::Bilinear,
                };
                pixmap.draw_pixmap(0, 0, pm.as_ref(), &paint, Transform::from_translate(ix, cy), None);
                cy += pm.height() as f32 + gap_icon;
            }
            if badge_h > 0.0 {
                let bh = draw_badge_pill(
                    &mut pixmap,
                    &mut self.font_system,
                    &mut self.swash_cache,
                    &copy.badge,
                    w * 0.5,
                    cy,
                    text_w,
                    badge_fs,
                    fg.badge_bg,
                    fg.badge_text_color,
                    font,
                    true,
                );
                cy += bh + gap_bh;
            }
        } else {
            let mut bx = text_x;
            if let Some(pm) = icon_pm.as_ref() {
                let paint = tiny_skia::PixmapPaint {
                    opacity: 1.0,
                    blend_mode: tiny_skia::BlendMode::SourceOver,
                    quality: tiny_skia::FilterQuality::Bilinear,
                };
                pixmap.draw_pixmap(0, 0, pm.as_ref(), &paint, Transform::from_translate(bx, cy), None);
                bx += pm.width() as f32 + w * 0.022;
            }
            if badge_h > 0.0 {
                let by = cy + (top_row_h - badge_h) * 0.5;
                draw_badge_pill(
                    &mut pixmap,
                    &mut self.font_system,
                    &mut self.swash_cache,
                    &copy.badge,
                    bx,
                    by,
                    (text_x + text_w - bx).max(60.0),
                    badge_fs,
                    fg.badge_bg,
                    fg.badge_text_color,
                    font,
                    false,
                );
            }
            cy += top_row_h + gap_bh;
        }

        let hh = draw_text(
            &mut pixmap,
            &mut self.font_system,
            &mut self.swash_cache,
            &copy.headline,
            TextDrawParams {
                x: text_x,
                y: cy,
                max_width: text_w,
                font_size: head_fs,
                line_height: head_lh,
                color: fg.headline_color,
                family: font,
                bold: true,
                align,
                max_lines: Some(3),
            },
        );
        cy += hh + gap_ht;
        draw_text(
            &mut pixmap,
            &mut self.font_system,
            &mut self.swash_cache,
            &copy.tagline,
            TextDrawParams {
                x: text_x,
                y: cy,
                max_width: text_w,
                font_size: tag_fs,
                line_height: tag_lh,
                color: fg.tagline_color,
                family: font,
                bold: false,
                align,
                max_lines: Some(2),
            },
        );

        if show_guides {
            draw_safe_zone_guides(&mut pixmap, w, h);
        }

        Ok(pixmap)
    }
}

fn draw_safe_zone_guides(pixmap: &mut Pixmap, w: f32, h: f32) {
    let margin_x = w * 0.06;
    let margin_y = h * 0.12;
    let mut pb = PathBuilder::new();
    if let Some(rect) = tiny_skia::Rect::from_xywh(margin_x, margin_y, w - margin_x * 2.0, h - margin_y * 2.0) {
        pb.push_rect(rect);
    }
    if let Some(path) = pb.finish() {
        let mut paint = Paint::default();
        paint.set_color(Color::from_rgba8(56, 189, 248, 210));
        paint.anti_alias = true;
        let stroke = Stroke {
            width: 1.5,
            dash: StrokeDash::new(vec![8.0, 6.0], 0.0),
            ..Default::default()
        };
        pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
    }

    // Center video play-button zone indicator
    if let Some(circle) = PathBuilder::from_circle(w * 0.5, h * 0.5, h * 0.13) {
        let mut paint = Paint::default();
        paint.set_color(Color::from_rgba8(251, 191, 36, 175));
        paint.anti_alias = true;
        let stroke = Stroke {
            width: 1.4,
            dash: StrokeDash::new(vec![6.0, 5.0], 0.0),
            ..Default::default()
        };
        pixmap.stroke_path(&circle, &paint, &stroke, Transform::identity(), None);
    }
}

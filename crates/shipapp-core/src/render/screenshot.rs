use anyhow::{Context, Result};
use cosmic_text::Align;
use std::path::Path;
use tiny_skia::{
    BlendMode, Color, FillRule, FilterQuality, Paint, PathBuilder, Pixmap, PixmapPaint, Stroke,
    Transform,
};

use crate::model::{
    DesignOverlay, OverlayContent, ShapeKind, ShipProject, SlideConfig, SlideLayout,
};
use crate::render::canvas::{
    blit_image_contain, blit_image_cover, circle_path, draw_radial_orb, draw_soft_shadow,
    fill_rounded_rect, load_source_image, paint_background, paint_decoration, stroke_rounded_rect,
};
use crate::render::device::{DeviceRenderParams, draw_device_mockup, resolve_frame_style};
use crate::render::text::{
    TextDrawParams, draw_badge_pill, draw_text, measure_text_height, resolve_locale_font,
};
use crate::render::{RenderEngine, scale_dimensions};
use crate::specs::{DeviceKind, DeviceTarget, is_rtl_locale};

impl RenderEngine {
    pub fn render_slide(
        &mut self,
        project: &ShipProject,
        slide_idx: usize,
        target: DeviceTarget,
        locale: &str,
        project_dir: Option<&Path>,
        max_preview_dim: Option<u32>,
    ) -> Result<Pixmap> {
        let slide = project
            .slides
            .get(slide_idx)
            .context("Slide index out of bounds")?;
        let (canvas_w, canvas_h) = scale_dimensions(target.width(), target.height(), max_preview_dim);
        let mut pixmap = Pixmap::new(canvas_w, canvas_h).context("Failed to allocate slide pixmap")?;
        let fast_preview = max_preview_dim.is_some();

        paint_background(&mut pixmap, &slide.background);

        let w = canvas_w as f32;
        let h = canvas_h as f32;
        if let Some(resolved) =
            project.resolve_slide_background_image(slide_idx, locale, project_dir)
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
        let is_landscape = target.is_landscape();
        let is_tablet = target.kind() == DeviceKind::Tablet;
        let dark_bg = !slide.background.is_light_surface();
        let accent = slide.background.accent_color();
        paint_decoration(&mut pixmap, slide.decoration, accent, !dark_bg);

        let copy = project.resolve_slide_text(slide_idx, locale);
        let resolved_font = resolve_locale_font(&self.font_system, &slide.font_family, locale);
        let rtl = is_rtl_locale(locale);

        let screenshot = project
            .resolve_slide_screenshot(slide_idx, locale, project_dir)
            .and_then(|p| load_source_image(&mut self.image_cache, &p, canvas_w.max(canvas_h)).ok());

        let frame = resolve_frame_style(
            slide.device_frame,
            target,
            project.export.google_play_frameless_override,
        );
        let device_aspect = if is_landscape {
            16.0 / 9.0
        } else if is_tablet {
            0.73
        } else {
            0.465
        };

        if is_landscape {
            self.render_landscape_slide(
                &mut pixmap,
                w,
                h,
                slide,
                &copy.badge,
                &copy.headline,
                &copy.subtitle,
                &resolved_font,
                rtl,
                frame,
                target.kind(),
                device_aspect,
                screenshot.as_deref(),
                slide_idx,
                accent,
                dark_bg,
                fast_preview,
            );
        } else {
            self.render_portrait_slide(
                &mut pixmap,
                w,
                h,
                slide,
                &copy.badge,
                &copy.headline,
                &copy.subtitle,
                &resolved_font,
                rtl,
                frame,
                target.kind(),
                is_tablet,
                device_aspect,
                screenshot.as_deref(),
                slide_idx,
                accent,
                dark_bg,
                fast_preview,
            );
        }

        if !slide.overlays.is_empty() {
            self.render_overlays(&mut pixmap, slide, &resolved_font, project_dir, fast_preview);
        }

        Ok(pixmap)
    }

    #[allow(clippy::too_many_arguments)]
    fn render_portrait_slide(
        &mut self,
        pixmap: &mut Pixmap,
        w: f32,
        h: f32,
        slide: &SlideConfig,
        badge: &str,
        headline: &str,
        subtitle: &str,
        font_family: &str,
        rtl: bool,
        frame: crate::model::DeviceFrameStyle,
        kind: DeviceKind,
        is_tablet: bool,
        device_aspect: f32,
        screenshot: Option<&image::RgbaImage>,
        slide_index: usize,
        accent: crate::model::HexColor,
        dark_bg: bool,
        fast_preview: bool,
    ) {
        let side_pad = w * 0.065;
        let text_w = w - side_pad * 2.0;

        let hero_boost = if slide.layout == SlideLayout::HeroPeek {
            1.12
        } else {
            1.0
        };
        let badge_fs = w * 0.025;
        let head_fs = w
            * (if is_tablet { 0.052 } else { 0.064 })
            * hero_boost
            * slide.headline_scale.clamp(0.65, 1.45);
        let head_lh = head_fs * 1.18;
        let sub_fs = w * (if is_tablet { 0.026 } else { 0.031 });
        let sub_lh = sub_fs * 1.38;

        let text_align = match slide.layout {
            SlideLayout::SplitLeft => {
                if rtl {
                    Align::Right
                } else {
                    Align::Left
                }
            }
            SlideLayout::SplitRight => {
                if rtl {
                    Align::Left
                } else {
                    Align::Right
                }
            }
            _ => Align::Center,
        };
        let block_w = match slide.layout {
            SlideLayout::SplitLeft | SlideLayout::SplitRight => text_w * 0.92,
            _ => text_w,
        };
        let block_x = match slide.layout {
            SlideLayout::SplitRight => w - side_pad - block_w,
            _ => side_pad,
        };

        let has_badge = !badge.trim().is_empty();
        let has_head = !headline.trim().is_empty();
        let has_sub = !subtitle.trim().is_empty();

        let badge_h = if has_badge { badge_fs * 2.16 } else { 0.0 };
        let head_h = if has_head {
            measure_text_height(
                &mut self.font_system,
                headline,
                block_w,
                head_fs,
                head_lh,
                font_family,
                true,
                text_align,
                Some(3),
            )
        } else {
            0.0
        };
        let sub_h = if has_sub {
            measure_text_height(
                &mut self.font_system,
                subtitle,
                block_w * 0.94,
                sub_fs,
                sub_lh,
                font_family,
                false,
                text_align,
                Some(3),
            )
        } else {
            0.0
        };

        let gap_bh = if has_badge && has_head { h * 0.016 } else { 0.0 };
        let gap_hs = if has_head && has_sub { h * 0.012 } else { 0.0 };
        let total_text_h = badge_h + gap_bh + head_h + gap_hs + sub_h;

        let draw_text_block = |this: &mut Self, pm: &mut Pixmap, start_y: f32| {
            let mut cy = start_y;
            if has_badge {
                let (anchor_x, centered) = match text_align {
                    Align::Left => (block_x, false),
                    Align::Right => {
                        let est = (badge.chars().count() as f32 * badge_fs * 0.68 + badge_fs * 2.2)
                            .min(block_w);
                        (block_x + block_w - est, false)
                    }
                    _ => (w * 0.5, true),
                };
                let bh = draw_badge_pill(
                    pm,
                    &mut this.font_system,
                    &mut this.swash_cache,
                    badge,
                    anchor_x,
                    cy,
                    block_w,
                    badge_fs,
                    slide.badge_bg,
                    slide.badge_text_color,
                    font_family,
                    centered,
                );
                cy += bh + gap_bh;
            }
            if has_head {
                let hh = draw_text(
                    pm,
                    &mut this.font_system,
                    &mut this.swash_cache,
                    headline,
                    TextDrawParams {
                        x: block_x,
                        y: cy,
                        max_width: block_w,
                        font_size: head_fs,
                        line_height: head_lh,
                        color: slide.headline_color,
                        family: font_family,
                        bold: true,
                        align: text_align,
                        max_lines: Some(3),
                    },
                );
                cy += hh + gap_hs;
            }
            if has_sub {
                let sub_w = block_w * 0.94;
                let sub_x = match text_align {
                    Align::Left => block_x,
                    Align::Right => block_x + block_w - sub_w,
                    _ => (w - sub_w) * 0.5,
                };
                draw_text(
                    pm,
                    &mut this.font_system,
                    &mut this.swash_cache,
                    subtitle,
                    TextDrawParams {
                        x: sub_x,
                        y: cy,
                        max_width: sub_w,
                        font_size: sub_fs,
                        line_height: sub_lh,
                        color: slide.subtitle_color,
                        family: font_family,
                        bold: false,
                        align: text_align,
                        max_lines: Some(3),
                    },
                );
            }
        };

        let scale = slide.device_scale.clamp(0.65, 1.35);
        let offset_x = slide.device_offset_x * w;
        let offset_y = slide.device_offset_y * h;
        let text_dy = slide.text_offset_y * h;

        match slide.layout {
            SlideLayout::DeviceOnly => {
                let max_dw = w * (if is_tablet { 0.80 } else { 0.72 }) * scale;
                let max_dh = h * 0.82 * scale;
                let (dw, dh) = fit_aspect(max_dw, max_dh, device_aspect);
                let dx = (w - dw) * 0.5 + offset_x;
                let dy = (h - dh) * 0.5 + offset_y;
                draw_device_mockup(
                    pixmap,
                    DeviceRenderParams {
                        x: dx,
                        y: dy,
                        width: dw,
                        height: dh,
                        angle_deg: 0.0,
                        frame,
                        kind,
                        show_shadow: slide.show_shadow,
                        screenshot,
                        slide_index,
                        accent,
                        dark_bg,
                        fast_preview,
                    },
                );
            }
            SlideLayout::TextBottom => {
                let text_bottom_pad = h * 0.052;
                let text_y = (h - text_bottom_pad - total_text_h).max(h * 0.62);
                let avail_top = h * 0.048;
                let gap_dev_text = h * 0.042;
                let avail_h = (text_y - avail_top - gap_dev_text).max(h * 0.35);
                let max_dw = w * (if is_tablet { 0.80 } else { 0.72 }) * scale;
                let (dw, dh) = fit_aspect(max_dw, avail_h * scale, device_aspect);
                let dx = (w - dw) * 0.5 + offset_x;
                let max_dy = text_y - gap_dev_text - dh;
                let dy = (avail_top + (avail_h - dh) * 0.5 + offset_y).min(max_dy);

                draw_device_mockup(
                    pixmap,
                    DeviceRenderParams {
                        x: dx,
                        y: dy,
                        width: dw,
                        height: dh,
                        angle_deg: 0.0,
                        frame,
                        kind,
                        show_shadow: slide.show_shadow,
                        screenshot,
                        slide_index,
                        accent,
                        dark_bg,
                        fast_preview,
                    },
                );
                draw_text_block(self, pixmap, (text_y + text_dy).clamp(h * 0.04, h * 0.90));
            }
            SlideLayout::SplitLeft | SlideLayout::SplitRight => {
                let text_top = h * 0.068;
                let angle_deg: f32 = if slide.layout == SlideLayout::SplitLeft {
                    3.5
                } else {
                    -3.5
                };
                let shift_x = if slide.layout == SlideLayout::SplitLeft {
                    w * 0.085
                } else {
                    -w * 0.085
                };
                let dev_top = (text_top + total_text_h + h * 0.045).max(h * 0.24);
                let avail_h = h - dev_top + h * 0.10;
                let max_dw = w * (if is_tablet { 0.78 } else { 0.76 }) * scale;
                let (dw, dh) = fit_aspect(max_dw, avail_h * scale, device_aspect);
                let dx = (w - dw) * 0.5 + shift_x + offset_x;
                let dy = dev_top + offset_y;

                draw_device_mockup(
                    pixmap,
                    DeviceRenderParams {
                        x: dx,
                        y: dy,
                        width: dw,
                        height: dh,
                        angle_deg,
                        frame,
                        kind,
                        show_shadow: slide.show_shadow,
                        screenshot,
                        slide_index,
                        accent,
                        dark_bg,
                        fast_preview,
                    },
                );
                draw_text_block(self, pixmap, (text_top + text_dy).clamp(h * 0.02, h * 0.75));
            }
            SlideLayout::HeroPeek => {
                let text_top = h * 0.062;
                let dev_top = (text_top + total_text_h + h * 0.048).max(h * 0.25);
                let peek_scale = (scale * 1.14).clamp(0.75, 1.48);
                let max_dw = w * (if is_tablet { 0.88 } else { 0.86 }) * peek_scale;
                let max_dh = h * 0.96 * peek_scale;
                let (dw, dh) = fit_aspect(max_dw, max_dh, device_aspect);
                let dx = (w - dw) * 0.5 + offset_x;
                let dy = dev_top + offset_y;

                draw_device_mockup(
                    pixmap,
                    DeviceRenderParams {
                        x: dx,
                        y: dy,
                        width: dw,
                        height: dh,
                        angle_deg: 0.0,
                        frame,
                        kind,
                        show_shadow: slide.show_shadow,
                        screenshot,
                        slide_index,
                        accent,
                        dark_bg,
                        fast_preview,
                    },
                );
                draw_text_block(self, pixmap, (text_top + text_dy).clamp(h * 0.02, h * 0.75));
            }
            SlideLayout::TextTop | SlideLayout::TiltedLeft | SlideLayout::TiltedRight => {
                let text_top = h * 0.058;
                let angle_deg: f32 = match slide.layout {
                    SlideLayout::TiltedLeft => -6.5,
                    SlideLayout::TiltedRight => 6.5,
                    _ => 0.0,
                };
                let dev_top = (text_top + total_text_h + h * 0.042).max(h * 0.22);
                let avail_h = h - dev_top + h * 0.08;
                let max_dw = w * (if is_tablet { 0.80 } else { 0.78 }) * scale;
                let (dw, dh) = fit_aspect(max_dw, avail_h * scale, device_aspect);
                let dx = (w - dw) * 0.5 + offset_x;
                let dy =
                    dev_top + (if angle_deg.abs() > 0.1 { h * 0.015 } else { 0.0 }) + offset_y;

                draw_device_mockup(
                    pixmap,
                    DeviceRenderParams {
                        x: dx,
                        y: dy,
                        width: dw,
                        height: dh,
                        angle_deg,
                        frame,
                        kind,
                        show_shadow: slide.show_shadow,
                        screenshot,
                        slide_index,
                        accent,
                        dark_bg,
                        fast_preview,
                    },
                );
                draw_text_block(self, pixmap, (text_top + text_dy).clamp(h * 0.02, h * 0.75));
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn render_landscape_slide(
        &mut self,
        pixmap: &mut Pixmap,
        w: f32,
        h: f32,
        slide: &SlideConfig,
        badge: &str,
        headline: &str,
        subtitle: &str,
        font_family: &str,
        rtl: bool,
        frame: crate::model::DeviceFrameStyle,
        kind: DeviceKind,
        device_aspect: f32,
        screenshot: Option<&image::RgbaImage>,
        slide_index: usize,
        accent: crate::model::HexColor,
        dark_bg: bool,
        fast_preview: bool,
    ) {
        let pad_x = w * 0.055;
        let text_w = w * 0.34;
        let badge_fs = h * 0.028;
        let head_fs = h * 0.072 * slide.headline_scale.clamp(0.65, 1.4);
        let head_lh = head_fs * 1.16;
        let sub_fs = h * 0.036;
        let sub_lh = sub_fs * 1.38;
        let text_align = if rtl { Align::Right } else { Align::Left };

        let scale = slide.device_scale.clamp(0.65, 1.25);
        let max_dw = w * 0.54 * scale;
        let max_dh = h * 0.80 * scale;
        let (dw, dh) = fit_aspect(max_dw, max_dh, device_aspect);
        let angle = match slide.layout {
            SlideLayout::TiltedLeft | SlideLayout::SplitRight => -4.0,
            SlideLayout::TiltedRight | SlideLayout::SplitLeft => 4.0,
            _ => 0.0,
        };
        let text_on_right = slide.layout == SlideLayout::SplitRight;
        let dx = if slide.layout == SlideLayout::DeviceOnly {
            (w - dw) * 0.5 + slide.device_offset_x * w
        } else if text_on_right {
            pad_x + slide.device_offset_x * w
        } else {
            w - pad_x - dw + slide.device_offset_x * w
        };
        let dy = (h - dh) * 0.5 + slide.device_offset_y * h;

        draw_device_mockup(
            pixmap,
            DeviceRenderParams {
                x: dx,
                y: dy,
                width: dw,
                height: dh,
                angle_deg: angle,
                frame,
                kind,
                show_shadow: slide.show_shadow,
                screenshot,
                slide_index,
                accent,
                dark_bg,
                fast_preview,
            },
        );

        if slide.layout == SlideLayout::DeviceOnly {
            return;
        }

        let tx = if text_on_right { w - pad_x - text_w } else { pad_x };
        let badge_h = if !badge.trim().is_empty() { badge_fs * 2.16 } else { 0.0 };
        let head_h = measure_text_height(
            &mut self.font_system,
            headline,
            text_w,
            head_fs,
            head_lh,
            font_family,
            true,
            text_align,
            Some(3),
        );
        let sub_h = measure_text_height(
            &mut self.font_system,
            subtitle,
            text_w,
            sub_fs,
            sub_lh,
            font_family,
            false,
            text_align,
            Some(3),
        );
        let total = badge_h + head_h + sub_h + h * 0.045;
        let mut cy = ((h - total) * 0.5 + slide.text_offset_y * h).clamp(h * 0.05, h * 0.85);
        if !badge.trim().is_empty() {
            let bx = if rtl {
                let est = (badge.chars().count() as f32 * badge_fs * 0.68 + badge_fs * 2.2)
                    .min(text_w);
                tx + text_w - est
            } else {
                tx
            };
            let bh = draw_badge_pill(
                pixmap,
                &mut self.font_system,
                &mut self.swash_cache,
                badge,
                bx,
                cy,
                text_w,
                badge_fs,
                slide.badge_bg,
                slide.badge_text_color,
                font_family,
                false,
            );
            cy += bh + h * 0.025;
        }
        let hh = draw_text(
            pixmap,
            &mut self.font_system,
            &mut self.swash_cache,
            headline,
            TextDrawParams {
                x: tx,
                y: cy,
                max_width: text_w,
                font_size: head_fs,
                line_height: head_lh,
                color: slide.headline_color,
                family: font_family,
                bold: true,
                align: text_align,
                max_lines: Some(3),
            },
        );
        cy += hh + h * 0.02;
        draw_text(
            pixmap,
            &mut self.font_system,
            &mut self.swash_cache,
            subtitle,
            TextDrawParams {
                x: tx,
                y: cy,
                max_width: text_w,
                font_size: sub_fs,
                line_height: sub_lh,
                color: slide.subtitle_color,
                family: font_family,
                bold: false,
                align: text_align,
                max_lines: Some(3),
            },
        );
    }

    fn render_overlays(
        &mut self,
        pixmap: &mut Pixmap,
        slide: &SlideConfig,
        font_family: &str,
        project_dir: Option<&Path>,
        fast_preview: bool,
    ) {
        let w = pixmap.width() as f32;
        let h = pixmap.height() as f32;
        for overlay in slide.overlays.iter().filter(|o| o.visible) {
            self.render_single_overlay(pixmap, w, h, overlay, font_family, project_dir, fast_preview);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn render_single_overlay(
        &mut self,
        target: &mut Pixmap,
        canvas_w: f32,
        canvas_h: f32,
        ov: &DesignOverlay,
        font_family: &str,
        project_dir: Option<&Path>,
        fast_preview: bool,
    ) {
        let cx = ov.x.clamp(0.0, 1.0) * canvas_w;
        let cy = ov.y.clamp(0.0, 1.0) * canvas_h;
        let ow = (ov.width.clamp(0.08, 0.95) * canvas_w).max(24.0);
        let oh = (ov.height.clamp(0.04, 0.60) * canvas_h).max(20.0);
        let pad = (ow.max(oh) * 0.22).max(12.0);
        let scratch_w = (ow + pad * 2.0).ceil().max(4.0) as u32;
        let scratch_h = (oh + pad * 2.0).ceil().max(4.0) as u32;
        let Some(mut scratch) = Pixmap::new(scratch_w, scratch_h) else {
            return;
        };

        let x = pad;
        let y = pad;

        match &ov.content {
            OverlayContent::BadgePill { text } => {
                let r = oh * 0.5;
                if !fast_preview {
                    draw_soft_shadow(
                        &mut scratch,
                        x,
                        y,
                        ow,
                        oh,
                        r,
                        pad * 0.45,
                        oh * 0.14,
                        4,
                        42,
                        Transform::identity(),
                    );
                } else {
                    draw_soft_shadow(
                        &mut scratch,
                        x,
                        y,
                        ow,
                        oh,
                        r,
                        pad * 0.30,
                        oh * 0.10,
                        2,
                        36,
                        Transform::identity(),
                    );
                }
                fill_rounded_rect(
                    &mut scratch,
                    x,
                    y,
                    ow,
                    oh,
                    r,
                    ov.bg_color.to_skia_color(),
                    Transform::identity(),
                );
                stroke_rounded_rect(
                    &mut scratch,
                    x,
                    y,
                    ow,
                    oh,
                    r,
                    (oh * 0.03).max(1.0),
                    Color::from_rgba8(255, 255, 255, 58),
                    Transform::identity(),
                );
                let fs = (oh * 0.34 * ov.font_scale.clamp(0.6, 1.8)).clamp(4.0, (oh * 0.62).max(4.0));
                let lh = fs * 1.2;
                let ty = y + (oh - lh) * 0.5;
                draw_text(
                    &mut scratch,
                    &mut self.font_system,
                    &mut self.swash_cache,
                    text,
                    TextDrawParams {
                        x: x + ow * 0.06,
                        y: ty,
                        max_width: ow * 0.88,
                        font_size: fs,
                        line_height: lh,
                        color: ov.text_color,
                        family: font_family,
                        bold: true,
                        align: Align::Center,
                        max_lines: Some(1),
                    },
                );
            }
            OverlayContent::TextCallout { text, show_card } => {
                let r = oh * 0.24;
                if *show_card {
                    draw_soft_shadow(
                        &mut scratch,
                        x,
                        y,
                        ow,
                        oh,
                        r,
                        pad * 0.35,
                        oh * 0.10,
                        if fast_preview { 2 } else { 4 },
                        38,
                        Transform::identity(),
                    );
                    fill_rounded_rect(
                        &mut scratch,
                        x,
                        y,
                        ow,
                        oh,
                        r,
                        ov.bg_color.to_skia_color(),
                        Transform::identity(),
                    );
                    stroke_rounded_rect(
                        &mut scratch,
                        x,
                        y,
                        ow,
                        oh,
                        r,
                        (oh * 0.025).max(1.0),
                        Color::from_rgba8(255, 255, 255, 52),
                        Transform::identity(),
                    );
                }
                let fs = (oh * 0.30 * ov.font_scale.clamp(0.6, 1.8)).clamp(4.0, (oh * 0.55).max(4.0));
                let lh = fs * 1.24;
                let max_tw = ow * 0.86;
                let measured = measure_text_height(
                    &mut self.font_system,
                    text,
                    max_tw,
                    fs,
                    lh,
                    font_family,
                    true,
                    Align::Center,
                    Some(2),
                );
                let ty = y + (oh - measured.max(lh)) * 0.5;
                draw_text(
                    &mut scratch,
                    &mut self.font_system,
                    &mut self.swash_cache,
                    text,
                    TextDrawParams {
                        x: x + ow * 0.07,
                        y: ty,
                        max_width: max_tw,
                        font_size: fs,
                        line_height: lh,
                        color: ov.text_color,
                        family: font_family,
                        bold: true,
                        align: Align::Center,
                        max_lines: Some(2),
                    },
                );
            }
            OverlayContent::MetricCard { value, label } => {
                let r = oh * 0.22;
                draw_soft_shadow(
                    &mut scratch,
                    x,
                    y,
                    ow,
                    oh,
                    r,
                    pad * 0.42,
                    oh * 0.12,
                    if fast_preview { 2 } else { 4 },
                    48,
                    Transform::identity(),
                );
                fill_rounded_rect(
                    &mut scratch,
                    x,
                    y,
                    ow,
                    oh,
                    r,
                    ov.bg_color.to_skia_color(),
                    Transform::identity(),
                );
                let border_alpha = if ov.bg_color.is_light() { 26 } else { 54 };
                let border_col = if ov.bg_color.is_light() {
                    Color::from_rgba8(15, 23, 42, border_alpha)
                } else {
                    Color::from_rgba8(255, 255, 255, border_alpha)
                };
                stroke_rounded_rect(
                    &mut scratch,
                    x,
                    y,
                    ow,
                    oh,
                    r,
                    (oh * 0.018).max(1.0),
                    border_col,
                    Transform::identity(),
                );
                // Vertical accent bar on the left edge
                let bar_w = (ow * 0.022).max(3.0);
                fill_rounded_rect(
                    &mut scratch,
                    x + ow * 0.065,
                    y + oh * 0.22,
                    bar_w,
                    oh * 0.56,
                    bar_w * 0.5,
                    ov.text_color.with_alpha(190).to_skia_color(),
                    Transform::identity(),
                );
                let tx = x + ow * 0.12;
                let max_tw = ow * 0.80;
                let val_fs = (oh * 0.34 * ov.font_scale.clamp(0.6, 1.8)).clamp(5.0, (oh * 0.50).max(5.0));
                let val_lh = val_fs * 1.15;
                let lbl_fs = (oh * 0.17 * ov.font_scale.clamp(0.6, 1.8)).clamp(3.5, (oh * 0.28).max(3.5));
                let lbl_lh = lbl_fs * 1.25;
                let total_h = val_lh + lbl_lh + oh * 0.04;
                let vy = y + (oh - total_h) * 0.5;
                draw_text(
                    &mut scratch,
                    &mut self.font_system,
                    &mut self.swash_cache,
                    value,
                    TextDrawParams {
                        x: tx,
                        y: vy,
                        max_width: max_tw,
                        font_size: val_fs,
                        line_height: val_lh,
                        color: ov.text_color,
                        family: font_family,
                        bold: true,
                        align: Align::Left,
                        max_lines: Some(1),
                    },
                );
                draw_text(
                    &mut scratch,
                    &mut self.font_system,
                    &mut self.swash_cache,
                    label,
                    TextDrawParams {
                        x: tx,
                        y: vy + val_lh + oh * 0.03,
                        max_width: max_tw,
                        font_size: lbl_fs,
                        line_height: lbl_lh,
                        color: ov.text_color.with_alpha(188),
                        family: font_family,
                        bold: false,
                        align: Align::Left,
                        max_lines: Some(1),
                    },
                );
            }
            OverlayContent::Shape { shape } => {
                let sx = x + ow * 0.5;
                let sy = y + oh * 0.5;
                let min_d = ow.min(oh);
                match shape {
                    ShapeKind::GlowOrb => {
                        draw_radial_orb(
                            &mut scratch,
                            sx,
                            sy,
                            min_d * 0.55,
                            ov.bg_color.to_skia_color(),
                            ov.bg_color.with_alpha(0).to_skia_color(),
                        );
                    }
                    ShapeKind::RoundedCard => {
                        let r = min_d * 0.24;
                        fill_rounded_rect(
                            &mut scratch,
                            x,
                            y,
                            ow,
                            oh,
                            r,
                            ov.bg_color.to_skia_color(),
                            Transform::identity(),
                        );
                        stroke_rounded_rect(
                            &mut scratch,
                            x,
                            y,
                            ow,
                            oh,
                            r,
                            (min_d * 0.025).max(1.0),
                            ov.text_color.with_alpha(90).to_skia_color(),
                            Transform::identity(),
                        );
                    }
                    ShapeKind::Ring => {
                        if let Some(path) = circle_path(sx, sy, min_d * 0.44) {
                            let mut paint = Paint::default();
                            paint.set_color(ov.bg_color.to_skia_color());
                            paint.anti_alias = true;
                            let stroke = Stroke {
                                width: (min_d * 0.09).max(2.0),
                                ..Default::default()
                            };
                            scratch.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
                        }
                    }
                    ShapeKind::StarBadge => {
                        let points = 12usize;
                        let outer_r = min_d * 0.48;
                        let inner_r = min_d * 0.34;
                        let mut pb = PathBuilder::new();
                        for i in 0..(points * 2) {
                            let angle =
                                (i as f32 * std::f32::consts::PI / points as f32) - std::f32::consts::FRAC_PI_2;
                            let rad = if i % 2 == 0 { outer_r } else { inner_r };
                            let px = sx + angle.cos() * rad;
                            let py = sy + angle.sin() * rad;
                            if i == 0 {
                                pb.move_to(px, py);
                            } else {
                                pb.line_to(px, py);
                            }
                        }
                        pb.close();
                        if let Some(path) = pb.finish() {
                            let mut paint = Paint::default();
                            paint.set_color(ov.bg_color.to_skia_color());
                            paint.anti_alias = true;
                            scratch.fill_path(
                                &path,
                                &paint,
                                FillRule::Winding,
                                Transform::identity(),
                                None,
                            );
                            let mut stroke_paint = Paint::default();
                            stroke_paint.set_color(ov.text_color.with_alpha(120).to_skia_color());
                            stroke_paint.anti_alias = true;
                            let stroke = Stroke {
                                width: (min_d * 0.025).max(1.0),
                                ..Default::default()
                            };
                            scratch.stroke_path(
                                &path,
                                &stroke_paint,
                                &stroke,
                                Transform::identity(),
                                None,
                            );
                        }
                    }
                }
            }
            OverlayContent::ImageSticker { path } => {
                let resolved = (!path.trim().is_empty())
                    .then(|| crate::project_io::resolve_asset_path(path, project_dir));
                let loaded = resolved.and_then(|p| {
                    load_source_image(&mut self.image_cache, &p, ow.max(oh).ceil() as u32).ok()
                });
                if let Some(img) = loaded {
                    blit_image_contain(&mut scratch, &img, x, y, ow, oh, fast_preview);
                } else {
                    let r = oh.min(ow) * 0.20;
                    fill_rounded_rect(
                        &mut scratch,
                        x,
                        y,
                        ow,
                        oh,
                        r,
                        ov.bg_color.with_alpha(180).to_skia_color(),
                        Transform::identity(),
                    );
                    stroke_rounded_rect(
                        &mut scratch,
                        x,
                        y,
                        ow,
                        oh,
                        r,
                        1.5,
                        Color::from_rgba8(255, 255, 255, 110),
                        Transform::identity(),
                    );
                    let fs = (oh.min(ow) * 0.24).clamp(9.0, 28.0);
                    let lh = fs * 1.2;
                    draw_text(
                        &mut scratch,
                        &mut self.font_system,
                        &mut self.swash_cache,
                        "STICKER",
                        TextDrawParams {
                            x,
                            y: y + (oh - lh) * 0.5,
                            max_width: ow,
                            font_size: fs,
                            line_height: lh,
                            color: ov.text_color,
                            family: font_family,
                            bold: true,
                            align: Align::Center,
                            max_lines: Some(1),
                        },
                    );
                }
            }
        }

        let draw_tx = Transform::from_translate(cx - scratch_w as f32 * 0.5, cy - scratch_h as f32 * 0.5)
            .post_concat(Transform::from_rotate_at(ov.rotation_deg, cx, cy));
        let paint = PixmapPaint {
            opacity: ov.opacity.clamp(0.05, 1.0),
            blend_mode: BlendMode::SourceOver,
            quality: FilterQuality::Bilinear,
        };
        target.draw_pixmap(0, 0, scratch.as_ref(), &paint, draw_tx, None);
    }
}

fn fit_aspect(max_w: f32, max_h: f32, aspect_w_over_h: f32) -> (f32, f32) {
    let w_from_h = max_h * aspect_w_over_h;
    if w_from_h <= max_w {
        (w_from_h, max_h)
    } else {
        (max_w, max_w / aspect_w_over_h)
    }
}

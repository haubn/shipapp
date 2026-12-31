use anyhow::{Context, Result};
use cosmic_text::Align;
use std::path::Path;
use tiny_skia::Pixmap;

use crate::model::{ShipProject, SlideLayout};
use crate::render::canvas::{load_source_image, paint_background};
use crate::render::device::{DeviceRenderParams, draw_device_mockup, resolve_frame_style};
use crate::render::text::{TextDrawParams, draw_badge_pill, draw_text, measure_text_height};
use crate::render::{RenderEngine, scale_dimensions};
use crate::specs::{DeviceKind, DeviceTarget};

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
        let is_landscape = target.is_landscape();
        let is_tablet = target.kind() == DeviceKind::Tablet;
        let dark_bg = !slide.background.is_light_surface();
        let accent = slide.background.accent_color();
        let copy = project.resolve_slide_text(slide_idx, locale);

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

        Ok(pixmap)
    }

    #[allow(clippy::too_many_arguments)]
    fn render_portrait_slide(
        &mut self,
        pixmap: &mut Pixmap,
        w: f32,
        h: f32,
        slide: &crate::model::SlideConfig,
        badge: &str,
        headline: &str,
        subtitle: &str,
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

        let badge_fs = w * 0.025;
        let head_fs = w * (if is_tablet { 0.052 } else { 0.064 }) * slide.headline_scale.clamp(0.65, 1.45);
        let head_lh = head_fs * 1.18;
        let sub_fs = w * (if is_tablet { 0.026 } else { 0.031 });
        let sub_lh = sub_fs * 1.38;

        let has_badge = !badge.trim().is_empty();
        let has_head = !headline.trim().is_empty();
        let has_sub = !subtitle.trim().is_empty();

        let badge_h = if has_badge { badge_fs * 2.16 } else { 0.0 };
        let head_h = if has_head {
            measure_text_height(
                &mut self.font_system,
                headline,
                text_w,
                head_fs,
                head_lh,
                &slide.font_family,
                true,
                Align::Center,
                Some(3),
            )
        } else {
            0.0
        };
        let sub_h = if has_sub {
            measure_text_height(
                &mut self.font_system,
                subtitle,
                text_w * 0.94,
                sub_fs,
                sub_lh,
                &slide.font_family,
                false,
                Align::Center,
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
                let bh = draw_badge_pill(
                    pm,
                    &mut this.font_system,
                    &mut this.swash_cache,
                    badge,
                    w * 0.5,
                    cy,
                    text_w,
                    badge_fs,
                    slide.badge_bg,
                    slide.badge_text_color,
                    &slide.font_family,
                    true,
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
                        x: side_pad,
                        y: cy,
                        max_width: text_w,
                        font_size: head_fs,
                        line_height: head_lh,
                        color: slide.headline_color,
                        family: &slide.font_family,
                        bold: true,
                        align: Align::Center,
                        max_lines: Some(3),
                    },
                );
                cy += hh + gap_hs;
            }
            if has_sub {
                let sub_w = text_w * 0.94;
                let sub_x = (w - sub_w) * 0.5;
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
                        family: &slide.font_family,
                        bold: false,
                        align: Align::Center,
                        max_lines: Some(3),
                    },
                );
            }
        };

        let scale = slide.device_scale.clamp(0.65, 1.35);
        let offset_y = slide.device_offset_y * h;

        match slide.layout {
            SlideLayout::DeviceOnly => {
                let max_dw = w * (if is_tablet { 0.80 } else { 0.72 }) * scale;
                let max_dh = h * 0.82 * scale;
                let (dw, dh) = fit_aspect(max_dw, max_dh, device_aspect);
                let dx = (w - dw) * 0.5;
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
                let dx = (w - dw) * 0.5;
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
                draw_text_block(self, pixmap, text_y);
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
                let dx = (w - dw) * 0.5;
                let dy = dev_top + (if angle_deg.abs() > 0.1 { h * 0.015 } else { 0.0 }) + offset_y;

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
                draw_text_block(self, pixmap, text_top);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn render_landscape_slide(
        &mut self,
        pixmap: &mut Pixmap,
        w: f32,
        h: f32,
        slide: &crate::model::SlideConfig,
        badge: &str,
        headline: &str,
        subtitle: &str,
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

        let scale = slide.device_scale.clamp(0.65, 1.25);
        let max_dw = w * 0.54 * scale;
        let max_dh = h * 0.80 * scale;
        let (dw, dh) = fit_aspect(max_dw, max_dh, device_aspect);
        let angle = match slide.layout {
            SlideLayout::TiltedLeft => -4.0,
            SlideLayout::TiltedRight => 4.0,
            _ => 0.0,
        };
        let dx = if slide.layout == SlideLayout::DeviceOnly {
            (w - dw) * 0.5
        } else {
            w - pad_x - dw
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

        let badge_h = if !badge.trim().is_empty() { badge_fs * 2.16 } else { 0.0 };
        let head_h = measure_text_height(
            &mut self.font_system,
            headline,
            text_w,
            head_fs,
            head_lh,
            &slide.font_family,
            true,
            Align::Left,
            Some(3),
        );
        let sub_h = measure_text_height(
            &mut self.font_system,
            subtitle,
            text_w,
            sub_fs,
            sub_lh,
            &slide.font_family,
            false,
            Align::Left,
            Some(3),
        );
        let total = badge_h + head_h + sub_h + h * 0.045;
        let mut cy = (h - total) * 0.5;
        if !badge.trim().is_empty() {
            let bh = draw_badge_pill(
                pixmap,
                &mut self.font_system,
                &mut self.swash_cache,
                badge,
                pad_x,
                cy,
                text_w,
                badge_fs,
                slide.badge_bg,
                slide.badge_text_color,
                &slide.font_family,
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
                x: pad_x,
                y: cy,
                max_width: text_w,
                font_size: head_fs,
                line_height: head_lh,
                color: slide.headline_color,
                family: &slide.font_family,
                bold: true,
                align: Align::Left,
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
                x: pad_x,
                y: cy,
                max_width: text_w,
                font_size: sub_fs,
                line_height: sub_lh,
                color: slide.subtitle_color,
                family: &slide.font_family,
                bold: false,
                align: Align::Left,
                max_lines: Some(3),
            },
        );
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

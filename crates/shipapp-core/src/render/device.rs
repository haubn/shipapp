use image::RgbaImage;
use tiny_skia::{Color, FillRule, Paint, Pixmap, Transform};

use crate::model::{DeviceFrameStyle, HexColor};
use crate::render::canvas::{
    blit_image_cover, circle_path, draw_placeholder_app_ui, draw_soft_shadow, fill_rounded_rect,
    stroke_rounded_rect,
};
use crate::specs::{DeviceKind, DeviceTarget, StorePlatform};

pub fn resolve_frame_style(
    requested: DeviceFrameStyle,
    target: DeviceTarget,
    play_frameless_override: bool,
) -> DeviceFrameStyle {
    if play_frameless_override && target.platform() == StorePlatform::GooglePlay {
        return DeviceFrameStyle::Frameless;
    }
    match requested {
        DeviceFrameStyle::Auto => match (target.platform(), target.kind()) {
            (StorePlatform::AppStore, DeviceKind::Phone) => DeviceFrameStyle::IPhoneTitaniumDark,
            (StorePlatform::AppStore, DeviceKind::Tablet) => DeviceFrameStyle::IPhoneTitaniumDark,
            (StorePlatform::GooglePlay, _) => DeviceFrameStyle::AndroidDark,
        },
        other => other,
    }
}

pub struct DeviceRenderParams<'a> {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub angle_deg: f32,
    pub frame: DeviceFrameStyle,
    pub kind: DeviceKind,
    pub show_shadow: bool,
    pub screenshot: Option<&'a RgbaImage>,
    pub slide_index: usize,
    pub accent: HexColor,
    pub dark_bg: bool,
    pub fast_preview: bool,
}

pub fn draw_device_mockup(pixmap: &mut Pixmap, params: DeviceRenderParams<'_>) {
    let w = params.width;
    let h = params.height;
    if w < 12.0 || h < 12.0 {
        return;
    }

    let cx = params.x + w * 0.5;
    let cy = params.y + h * 0.5;
    let transform = if params.angle_deg.abs() > 0.05 {
        Transform::from_rotate_at(params.angle_deg, cx, cy)
    } else {
        Transform::identity()
    };

    let (outer_r, bezel, body_color, rim_color, inner_rim, is_iphone) = match params.frame {
        DeviceFrameStyle::Frameless => (
            w * 0.055,
            0.0,
            Color::TRANSPARENT,
            Color::TRANSPARENT,
            Color::TRANSPARENT,
            false,
        ),
        DeviceFrameStyle::IPhoneTitaniumDark | DeviceFrameStyle::Auto => (
            if params.kind == DeviceKind::Tablet {
                w * 0.048
            } else {
                w * 0.14
            },
            if params.kind == DeviceKind::Tablet {
                w * 0.036
            } else {
                w * 0.032
            },
            Color::from_rgba8(18, 19, 24, 255),
            Color::from_rgba8(82, 86, 102, 235),
            Color::from_rgba8(255, 255, 255, 42),
            true,
        ),
        DeviceFrameStyle::IPhoneSilver => (
            if params.kind == DeviceKind::Tablet {
                w * 0.048
            } else {
                w * 0.14
            },
            if params.kind == DeviceKind::Tablet {
                w * 0.036
            } else {
                w * 0.032
            },
            Color::from_rgba8(228, 231, 238, 255),
            Color::from_rgba8(168, 175, 190, 245),
            Color::from_rgba8(255, 255, 255, 190),
            true,
        ),
        DeviceFrameStyle::AndroidDark => (
            if params.kind == DeviceKind::Tablet {
                w * 0.045
            } else {
                w * 0.095
            },
            if params.kind == DeviceKind::Tablet {
                w * 0.034
            } else {
                w * 0.025
            },
            Color::from_rgba8(14, 16, 20, 255),
            Color::from_rgba8(72, 76, 86, 230),
            Color::from_rgba8(255, 255, 255, 34),
            false,
        ),
        DeviceFrameStyle::AndroidLight => (
            if params.kind == DeviceKind::Tablet {
                w * 0.045
            } else {
                w * 0.095
            },
            if params.kind == DeviceKind::Tablet {
                w * 0.034
            } else {
                w * 0.025
            },
            Color::from_rgba8(236, 240, 245, 255),
            Color::from_rgba8(180, 188, 200, 230),
            Color::from_rgba8(255, 255, 255, 180),
            false,
        ),
    };

    if params.show_shadow {
        let passes = if params.fast_preview { 6 } else { 12 };
        draw_soft_shadow(
            pixmap,
            params.x,
            params.y,
            w,
            h,
            outer_r,
            w * 0.085,
            h * 0.024,
            passes,
            if params.dark_bg { 140 } else { 90 },
            transform,
        );
    }

    if params.frame != DeviceFrameStyle::Frameless {
        // Side hardware buttons for phones
        if params.kind == DeviceKind::Phone {
            let btn_w = (w * 0.012).max(2.0);
            fill_rounded_rect(
                pixmap,
                params.x - btn_w * 0.65,
                params.y + h * 0.21,
                btn_w,
                h * 0.068,
                btn_w * 0.5,
                rim_color,
                transform,
            );
            fill_rounded_rect(
                pixmap,
                params.x - btn_w * 0.65,
                params.y + h * 0.30,
                btn_w,
                h * 0.068,
                btn_w * 0.5,
                rim_color,
                transform,
            );
            fill_rounded_rect(
                pixmap,
                params.x + w - btn_w * 0.35,
                params.y + h * 0.25,
                btn_w,
                h * 0.105,
                btn_w * 0.5,
                rim_color,
                transform,
            );
        }

        // Outer metallic frame
        fill_rounded_rect(pixmap, params.x, params.y, w, h, outer_r, body_color, transform);
        stroke_rounded_rect(
            pixmap,
            params.x,
            params.y,
            w,
            h,
            outer_r,
            (w * 0.009).max(1.2),
            rim_color,
            transform,
        );
        // Inner specular edge
        stroke_rounded_rect(
            pixmap,
            params.x + w * 0.007,
            params.y + w * 0.007,
            w - w * 0.014,
            h - w * 0.014,
            (outer_r - w * 0.006).max(1.0),
            (w * 0.004).max(0.7),
            inner_rim,
            transform,
        );
    }

    let screen_x = params.x + bezel;
    let screen_y = params.y + bezel;
    let screen_w = (w - bezel * 2.0).max(4.0);
    let screen_h = (h - bezel * 2.0).max(4.0);
    let screen_r = (outer_r - bezel * 0.92).max(2.0);

    // Dark screen backing to prevent edge bleeding
    fill_rounded_rect(
        pixmap,
        screen_x,
        screen_y,
        screen_w,
        screen_h,
        screen_r,
        Color::from_rgba8(10, 12, 20, 255),
        transform,
    );

    if let Some(shot) = params.screenshot {
        blit_image_cover(
            pixmap,
            shot,
            screen_x,
            screen_y,
            screen_w,
            screen_h,
            screen_r,
            transform,
            params.fast_preview,
        );
    } else {
        draw_placeholder_app_ui(
            pixmap,
            screen_x,
            screen_y,
            screen_w,
            screen_h,
            screen_r,
            params.slide_index,
            params.accent,
            params.dark_bg,
            transform,
        );
    }

    // Subtle crisp screen outline
    if params.frame == DeviceFrameStyle::Frameless {
        stroke_rounded_rect(
            pixmap,
            screen_x,
            screen_y,
            screen_w,
            screen_h,
            screen_r,
            (w * 0.004).max(0.8),
            Color::from_rgba8(255, 255, 255, 58),
            transform,
        );
    } else {
        stroke_rounded_rect(
            pixmap,
            screen_x,
            screen_y,
            screen_w,
            screen_h,
            screen_r,
            (w * 0.003).max(0.7),
            Color::from_rgba8(0, 0, 0, 120),
            transform,
        );
    }

    // Hardware camera / Dynamic Island
    if params.frame != DeviceFrameStyle::Frameless {
        if is_iphone && params.kind == DeviceKind::Phone {
            let pill_w = screen_w * 0.28;
            let pill_h = screen_w * 0.082;
            let pill_x = screen_x + (screen_w - pill_w) * 0.5;
            let pill_y = screen_y + screen_w * 0.028;
            fill_rounded_rect(
                pixmap,
                pill_x,
                pill_y,
                pill_w,
                pill_h,
                pill_h * 0.5,
                Color::from_rgba8(5, 6, 8, 255),
                transform,
            );
            // Tiny camera lens reflection dot inside Dynamic Island
            if let Some(lens) = circle_path(
                pill_x + pill_w * 0.77,
                pill_y + pill_h * 0.5,
                pill_h * 0.22,
            ) {
                let mut p = Paint::default();
                p.set_color(Color::from_rgba8(36, 48, 86, 220));
                p.anti_alias = true;
                pixmap.fill_path(&lens, &p, FillRule::Winding, transform, None);
            }
            if let Some(glint) = circle_path(
                pill_x + pill_w * 0.79,
                pill_y + pill_h * 0.43,
                pill_h * 0.08,
            ) {
                let mut p = Paint::default();
                p.set_color(Color::from_rgba8(140, 180, 255, 190));
                p.anti_alias = true;
                pixmap.fill_path(&glint, &p, FillRule::Winding, transform, None);
            }
            // Home indicator bar
            let home_w = screen_w * 0.34;
            let home_h = (screen_w * 0.014).max(1.5);
            fill_rounded_rect(
                pixmap,
                screen_x + (screen_w - home_w) * 0.5,
                screen_y + screen_h - home_h * 2.2,
                home_w,
                home_h,
                home_h * 0.5,
                Color::from_rgba8(255, 255, 255, 110),
                transform,
            );
        } else if params.kind == DeviceKind::Phone {
            // Android punch-hole camera
            let r = (screen_w * 0.022).max(2.0);
            let cam_x = screen_x + screen_w * 0.5;
            let cam_y = screen_y + screen_w * 0.055;
            if let Some(dot) = circle_path(cam_x, cam_y, r) {
                let mut p = Paint::default();
                p.set_color(Color::from_rgba8(6, 7, 10, 255));
                p.anti_alias = true;
                pixmap.fill_path(&dot, &p, FillRule::Winding, transform, None);
            }
            if let Some(lens) = circle_path(cam_x, cam_y, r * 0.48) {
                let mut p = Paint::default();
                p.set_color(Color::from_rgba8(48, 66, 110, 210));
                p.anti_alias = true;
                pixmap.fill_path(&lens, &p, FillRule::Winding, transform, None);
            }
        } else {
            // Tablet top-center camera
            let r = (bezel * 0.24).max(2.0);
            let cam_x = params.x + w * 0.5;
            let cam_y = params.y + bezel * 0.5;
            if let Some(dot) = circle_path(cam_x, cam_y, r) {
                let mut p = Paint::default();
                p.set_color(Color::from_rgba8(32, 38, 52, 240));
                p.anti_alias = true;
                pixmap.fill_path(&dot, &p, FillRule::Winding, transform, None);
            }
        }
    }
}

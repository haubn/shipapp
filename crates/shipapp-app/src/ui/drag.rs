use gpui_kit::{
    App, AppContext, Context, FontWeight, IntoElement, ParentElement, Render, SharedString, Styled,
    Window, div, rgb, rgba,
};
use shipapp_core::{
    DesignOverlay, DesignTemplate, HexColor, OverlayContent, ShapeKind, UiLang, next_overlay_id,
};

use crate::ui::helpers::ui_icon;

// ---------------------------------------------------------------------------
// Typed Drag Payloads
// ---------------------------------------------------------------------------

#[derive(Clone)]
pub struct DraggedTemplate {
    pub template: DesignTemplate,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct DraggedPaletteItem {
    pub preset: OverlayPreset,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CanvasDragTarget {
    Overlay(usize),
    Device,
    TextBlock,
}

#[derive(Clone, Copy)]
pub struct DraggedCanvasTarget {
    pub target: CanvasDragTarget,
    pub start_offset_x: f32,
    pub start_offset_y: f32,
}

#[derive(Clone, Copy)]
pub struct DraggedSlide {
    pub index: usize,
}

// ---------------------------------------------------------------------------
// Drag Ghost View
// ---------------------------------------------------------------------------

pub struct DragGhost {
    pub label: SharedString,
    pub icon: &'static str,
}

impl Render for DragGhost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .gap_1p5()
            .px_3()
            .py_1p5()
            .rounded_full()
            .border_1()
            .border_color(rgb(0x8b5cf6))
            .bg(rgba(0x131622ee))
            .text_color(rgb(0xf5f3ff))
            .text_xs()
            .font_weight(FontWeight::SEMIBOLD)
            .shadow_lg()
            .child(ui_icon(self.icon, 13.0, rgb(0xc4b5fd).into()))
            .child(self.label.clone())
    }
}

pub fn spawn_drag_ghost(
    label: impl Into<SharedString>,
    icon: &'static str,
    cx: &mut App,
) -> gpui_kit::Entity<DragGhost> {
    let label = label.into();
    cx.new(|_| DragGhost { label, icon })
}

// ---------------------------------------------------------------------------
// Magnetic Center Snap
// ---------------------------------------------------------------------------

pub const SNAP_CENTER_THRESHOLD: f32 = 0.018;

pub fn snap_axis(val: f32) -> (f32, Option<f32>) {
    if (val - 0.5).abs() <= SNAP_CENTER_THRESHOLD {
        (0.5, Some(0.5))
    } else {
        (val, None)
    }
}

// ---------------------------------------------------------------------------
// Palette Presets for Drag-and-Drop Design Elements
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlayPreset {
    RatingPill,
    TopChartPill,
    FreeBadge,
    MetricUsers,
    MetricSpeed,
    FloatingText,
    AccentStar,
    GlowCard,
    ImageSticker,
}

impl OverlayPreset {
    pub const ALL: &'static [OverlayPreset] = &[
        Self::RatingPill,
        Self::TopChartPill,
        Self::FreeBadge,
        Self::MetricUsers,
        Self::MetricSpeed,
        Self::FloatingText,
        Self::AccentStar,
        Self::GlowCard,
        Self::ImageSticker,
    ];

    pub fn label(self, lang: UiLang) -> &'static str {
        match self {
            Self::RatingPill => lang.pick("Đánh giá 4.9★", "4.9★ Rating"),
            Self::TopChartPill => lang.pick("Huy hiệu #1", "#1 Chart Pill"),
            Self::FreeBadge => lang.pick("Nhãn Miễn phí", "Free Badge"),
            Self::MetricUsers => lang.pick("Chỉ số Users", "Users Metric"),
            Self::MetricSpeed => lang.pick("Chỉ số Tốc độ", "Speed Metric"),
            Self::FloatingText => lang.pick("Chữ nổi", "Callout Text"),
            Self::AccentStar => lang.pick("Ngôi sao", "Starburst"),
            Self::GlowCard => lang.pick("Thẻ kính mờ", "Glass Card"),
            Self::ImageSticker => lang.pick("Sticker ảnh", "Image Sticker"),
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::RatingPill => "icons/star.svg",
            Self::TopChartPill => "icons/crown.svg",
            Self::FreeBadge => "icons/badge-check.svg",
            Self::MetricUsers => "icons/activity.svg",
            Self::MetricSpeed => "icons/sparkles.svg",
            Self::FloatingText => "icons/type.svg",
            Self::AccentStar => "icons/shapes.svg",
            Self::GlowCard => "icons/layout-grid.svg",
            Self::ImageSticker => "icons/sticker.svg",
        }
    }

    pub fn to_overlay(
        self,
        x: f32,
        y: f32,
        accent: HexColor,
        dark_bg: bool,
        lang: UiLang,
    ) -> DesignOverlay {
        let x = x.clamp(0.08, 0.92);
        let y = y.clamp(0.06, 0.94);
        let id = next_overlay_id("ov");
        let card_bg = if dark_bg {
            HexColor::rgba(15, 23, 42, 230)
        } else {
            HexColor::rgba(255, 255, 255, 240)
        };
        let card_fg = if dark_bg {
            HexColor::WHITE
        } else {
            HexColor::rgb(15, 23, 42)
        };

        match self {
            Self::RatingPill => DesignOverlay {
                id,
                content: OverlayContent::BadgePill {
                    text: "4.9 ★ App Store".to_string(),
                },
                x,
                y,
                width: 0.42,
                height: 0.056,
                rotation_deg: -2.5,
                opacity: 0.97,
                bg_color: accent.with_alpha(236),
                text_color: if accent.is_light() {
                    HexColor::rgb(15, 23, 42)
                } else {
                    HexColor::WHITE
                },
                font_scale: 1.0,
                visible: true,
            },
            Self::TopChartPill => DesignOverlay {
                id,
                content: OverlayContent::BadgePill {
                    text: lang.pick("TOP #1 ỨNG DỤNG", "#1 TOP APP").to_string(),
                },
                x,
                y,
                width: 0.44,
                height: 0.056,
                rotation_deg: 2.0,
                opacity: 0.98,
                bg_color: HexColor::rgba(245, 158, 11, 240),
                text_color: HexColor::rgb(15, 23, 42),
                font_scale: 1.0,
                visible: true,
            },
            Self::FreeBadge => DesignOverlay {
                id,
                content: OverlayContent::BadgePill {
                    text: lang.pick("MIỄN PHÍ 2026", "FREE TO TRY").to_string(),
                },
                x,
                y,
                width: 0.38,
                height: 0.052,
                rotation_deg: 0.0,
                opacity: 0.96,
                bg_color: HexColor::rgba(16, 185, 129, 236),
                text_color: HexColor::WHITE,
                font_scale: 1.0,
                visible: true,
            },
            Self::MetricUsers => DesignOverlay {
                id,
                content: OverlayContent::MetricCard {
                    value: "1M+".to_string(),
                    label: lang.pick("Người dùng", "Happy Users").to_string(),
                },
                x,
                y,
                width: 0.38,
                height: 0.11,
                rotation_deg: 2.0,
                opacity: 0.97,
                bg_color: card_bg,
                text_color: card_fg,
                font_scale: 1.0,
                visible: true,
            },
            Self::MetricSpeed => DesignOverlay {
                id,
                content: OverlayContent::MetricCard {
                    value: "3×".to_string(),
                    label: lang.pick("Nhanh hơn", "Faster Sync").to_string(),
                },
                x,
                y,
                width: 0.38,
                height: 0.11,
                rotation_deg: -2.0,
                opacity: 0.97,
                bg_color: card_bg,
                text_color: card_fg,
                font_scale: 1.0,
                visible: true,
            },
            Self::FloatingText => DesignOverlay {
                id,
                content: OverlayContent::TextCallout {
                    text: lang.pick("Tính năng nổi bật", "Feature Spotlight").to_string(),
                    show_card: true,
                },
                x,
                y,
                width: 0.44,
                height: 0.072,
                rotation_deg: 0.0,
                opacity: 0.96,
                bg_color: card_bg,
                text_color: card_fg,
                font_scale: 1.0,
                visible: true,
            },
            Self::AccentStar => DesignOverlay {
                id,
                content: OverlayContent::Shape {
                    shape: ShapeKind::StarBadge,
                },
                x,
                y,
                width: 0.24,
                height: 0.11,
                rotation_deg: 12.0,
                opacity: 0.92,
                bg_color: accent.with_alpha(232),
                text_color: HexColor::WHITE,
                font_scale: 1.0,
                visible: true,
            },
            Self::GlowCard => DesignOverlay {
                id,
                content: OverlayContent::Shape {
                    shape: ShapeKind::RoundedCard,
                },
                x,
                y,
                width: 0.42,
                height: 0.12,
                rotation_deg: 0.0,
                opacity: 0.80,
                bg_color: accent.with_alpha(52),
                text_color: HexColor::WHITE,
                font_scale: 1.0,
                visible: true,
            },
            Self::ImageSticker => DesignOverlay {
                id,
                content: OverlayContent::ImageSticker {
                    path: String::new(),
                },
                x,
                y,
                width: 0.28,
                height: 0.13,
                rotation_deg: 0.0,
                opacity: 1.0,
                bg_color: accent.with_alpha(120),
                text_color: HexColor::WHITE,
                font_scale: 1.0,
                visible: true,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snap_axis_locks_near_center_only() {
        assert_eq!(snap_axis(0.505), (0.5, Some(0.5)));
        assert_eq!(snap_axis(0.483), (0.5, Some(0.5)));
        assert_eq!(snap_axis(0.32), (0.32, None));
        assert_eq!(snap_axis(0.80), (0.80, None));
    }

    #[test]
    fn all_overlay_presets_produce_valid_bounds() {
        for &preset in OverlayPreset::ALL {
            let ov = preset.to_overlay(0.5, 0.5, HexColor::rgb(124, 58, 237), true, UiLang::Vi);
            assert!(ov.width >= 0.08 && ov.width <= 0.95);
            assert!(ov.height >= 0.04 && ov.height <= 0.60);
            assert!(ov.opacity >= 0.05 && ov.opacity <= 1.0);
        }
    }
}

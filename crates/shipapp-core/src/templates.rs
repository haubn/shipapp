use crate::i18n::UiLang;
use crate::model::{BackgroundStyle, HexColor, ShipProject, SlideConfig};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TemplateId {
    MidnightViolet,
    AppleMinimalLight,
    SunsetCoral,
    EmeraldFintech,
    PlayCleanLight,
    OceanCyan,
}

#[derive(Debug, Clone)]
pub struct DesignTemplate {
    pub id: TemplateId,
    pub name_vi: &'static str,
    pub name_en: &'static str,
    pub swatch_start: HexColor,
    pub swatch_end: HexColor,
    pub accent: HexColor,
    pub background: BackgroundStyle,
    pub headline_color: HexColor,
    pub subtitle_color: HexColor,
    pub badge_bg: HexColor,
    pub badge_text_color: HexColor,
}

impl DesignTemplate {
    pub fn name(&self, lang: UiLang) -> &'static str {
        lang.pick(self.name_vi, self.name_en)
    }

    pub fn apply_to_slide(&self, slide: &mut SlideConfig) {
        slide.background = self.background.clone();
        slide.headline_color = self.headline_color;
        slide.subtitle_color = self.subtitle_color;
        slide.badge_bg = self.badge_bg;
        slide.badge_text_color = self.badge_text_color;
    }

    pub fn apply_to_all(&self, project: &mut ShipProject) {
        for slide in &mut project.slides {
            self.apply_to_slide(slide);
        }
        project.feature_graphic.background = self.background.clone();
        project.feature_graphic.headline_color = self.headline_color;
        project.feature_graphic.tagline_color = self.subtitle_color;
        project.feature_graphic.badge_bg = self.badge_bg;
        project.feature_graphic.badge_text_color = self.badge_text_color;
    }
}

pub fn built_in_templates() -> Vec<DesignTemplate> {
    vec![
        DesignTemplate {
            id: TemplateId::MidnightViolet,
            name_vi: "Đêm Tím",
            name_en: "Midnight Violet",
            swatch_start: HexColor::rgb(13, 12, 34),
            swatch_end: HexColor::rgb(124, 58, 237),
            accent: HexColor::rgb(139, 92, 246),
            background: BackgroundStyle::MeshGlow {
                base: HexColor::rgb(13, 12, 34),
                glow_primary: HexColor::rgb(124, 58, 237),
                glow_secondary: HexColor::rgb(14, 165, 233),
                show_grid: true,
            },
            headline_color: HexColor::WHITE,
            subtitle_color: HexColor::rgba(226, 232, 240, 232),
            badge_bg: HexColor::rgba(139, 92, 246, 95),
            badge_text_color: HexColor::rgb(237, 233, 254),
        },
        DesignTemplate {
            id: TemplateId::AppleMinimalLight,
            name_vi: "Tối giản Sáng",
            name_en: "Apple Light",
            swatch_start: HexColor::rgb(248, 250, 252),
            swatch_end: HexColor::rgb(226, 232, 240),
            accent: HexColor::rgb(15, 23, 42),
            background: BackgroundStyle::LinearGradient {
                start: HexColor::rgb(248, 250, 252),
                mid: Some(HexColor::rgb(241, 245, 249)),
                end: HexColor::rgb(226, 232, 240),
                angle_deg: 165.0,
            },
            headline_color: HexColor::rgb(15, 23, 42),
            subtitle_color: HexColor::rgb(71, 85, 105),
            badge_bg: HexColor::rgba(15, 23, 42, 24),
            badge_text_color: HexColor::rgb(30, 41, 59),
        },
        DesignTemplate {
            id: TemplateId::SunsetCoral,
            name_vi: "Hoàng hôn San hô",
            name_en: "Sunset Coral",
            swatch_start: HexColor::rgb(244, 63, 94),
            swatch_end: HexColor::rgb(249, 115, 22),
            accent: HexColor::rgb(251, 146, 60),
            background: BackgroundStyle::LinearGradient {
                start: HexColor::rgb(76, 5, 25),
                mid: Some(HexColor::rgb(190, 18, 60)),
                end: HexColor::rgb(249, 115, 22),
                angle_deg: 145.0,
            },
            headline_color: HexColor::WHITE,
            subtitle_color: HexColor::rgba(255, 237, 213, 235),
            badge_bg: HexColor::rgba(255, 255, 255, 48),
            badge_text_color: HexColor::WHITE,
        },
        DesignTemplate {
            id: TemplateId::EmeraldFintech,
            name_vi: "Ngọc lục bảo",
            name_en: "Emerald Fintech",
            swatch_start: HexColor::rgb(6, 78, 59),
            swatch_end: HexColor::rgb(16, 185, 129),
            accent: HexColor::rgb(52, 211, 153),
            background: BackgroundStyle::LinearGradient {
                start: HexColor::rgb(6, 78, 59),
                mid: Some(HexColor::rgb(4, 120, 87)),
                end: HexColor::rgb(16, 185, 129),
                angle_deg: 155.0,
            },
            headline_color: HexColor::WHITE,
            subtitle_color: HexColor::rgba(209, 250, 229, 235),
            badge_bg: HexColor::rgba(255, 255, 255, 42),
            badge_text_color: HexColor::WHITE,
        },
        DesignTemplate {
            id: TemplateId::PlayCleanLight,
            name_vi: "Play Sạch sẽ",
            name_en: "Play Clean",
            swatch_start: HexColor::rgb(240, 253, 244),
            swatch_end: HexColor::rgb(220, 252, 231),
            accent: HexColor::rgb(22, 163, 74),
            background: BackgroundStyle::MeshGlow {
                base: HexColor::rgb(248, 250, 252),
                glow_primary: HexColor::rgb(134, 239, 172),
                glow_secondary: HexColor::rgb(125, 211, 252),
                show_grid: true,
            },
            headline_color: HexColor::rgb(17, 24, 39),
            subtitle_color: HexColor::rgb(55, 65, 81),
            badge_bg: HexColor::rgba(22, 163, 74, 36),
            badge_text_color: HexColor::rgb(21, 128, 61),
        },
        DesignTemplate {
            id: TemplateId::OceanCyan,
            name_vi: "Đại dương Xanh",
            name_en: "Ocean Cyan",
            swatch_start: HexColor::rgb(15, 23, 42),
            swatch_end: HexColor::rgb(6, 182, 212),
            accent: HexColor::rgb(34, 211, 238),
            background: BackgroundStyle::LinearGradient {
                start: HexColor::rgb(15, 23, 42),
                mid: Some(HexColor::rgb(30, 58, 138)),
                end: HexColor::rgb(6, 182, 212),
                angle_deg: 140.0,
            },
            headline_color: HexColor::WHITE,
            subtitle_color: HexColor::rgba(224, 242, 254, 235),
            badge_bg: HexColor::rgba(56, 189, 248, 62),
            badge_text_color: HexColor::rgb(224, 242, 254),
        },
    ]
}

pub const COLOR_SWATCHES: &[HexColor] = &[
    HexColor::rgb(13, 12, 34),
    HexColor::rgb(124, 58, 237),
    HexColor::rgb(37, 99, 235),
    HexColor::rgb(6, 182, 212),
    HexColor::rgb(16, 185, 129),
    HexColor::rgb(245, 158, 11),
    HexColor::rgb(249, 115, 22),
    HexColor::rgb(244, 63, 94),
    HexColor::rgb(15, 23, 42),
    HexColor::rgb(248, 250, 252),
];

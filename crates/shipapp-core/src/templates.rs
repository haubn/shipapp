use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::i18n::UiLang;
use crate::model::{
    BackgroundStyle, DecorationStyle, DesignOverlay, DeviceFrameStyle, HexColor, OverlayContent,
    ShapeKind, ShipProject, SlideConfig, SlideLayout,
};

static OVERLAY_ID_SEQ: AtomicU64 = AtomicU64::new(1);

pub fn next_overlay_id(prefix: &str) -> String {
    let n = OVERLAY_ID_SEQ.fetch_add(1, Ordering::Relaxed);
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() % 1_000_000)
        .unwrap_or(0);
    format!("{prefix}_{ts}_{n}")
}

pub mod template_ids {
    pub const MIDNIGHT_VIOLET: &str = "productivity_01_midnight_violet";
    pub const APPLE_MINIMAL_LIGHT: &str = "minimal_01_apple_light";
    pub const SUNSET_CORAL: &str = "social_01_sunset_coral";
    pub const EMERALD_FINTECH: &str = "fintech_01_emerald_fintech";
    pub const PLAY_CLEAN_LIGHT: &str = "productivity_02_play_clean";
    pub const OCEAN_CYAN: &str = "ai_02_ocean_cyan";
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TemplateCategory {
    Fintech,
    Social,
    Productivity,
    AiTech,
    Ecommerce,
    HealthFitness,
    Gaming,
    Education,
    TravelFood,
    MinimalLuxury,
    Custom,
}

impl TemplateCategory {
    pub const BUILT_IN: &'static [TemplateCategory] = &[
        Self::Fintech,
        Self::Social,
        Self::Productivity,
        Self::AiTech,
        Self::Ecommerce,
        Self::HealthFitness,
        Self::Gaming,
        Self::Education,
        Self::TravelFood,
        Self::MinimalLuxury,
    ];

    pub const ALL_WITH_CUSTOM: &'static [TemplateCategory] = &[
        Self::Fintech,
        Self::Social,
        Self::Productivity,
        Self::AiTech,
        Self::Ecommerce,
        Self::HealthFitness,
        Self::Gaming,
        Self::Education,
        Self::TravelFood,
        Self::MinimalLuxury,
        Self::Custom,
    ];

    pub fn label(self, lang: UiLang) -> &'static str {
        match self {
            Self::Fintech => lang.pick("Tài chính", "Fintech"),
            Self::Social => lang.pick("Mạng xã hội", "Social"),
            Self::Productivity => lang.pick("Năng suất", "Productivity"),
            Self::AiTech => lang.pick("AI & Công nghệ", "AI & Tech"),
            Self::Ecommerce => lang.pick("Thương mại", "E-Commerce"),
            Self::HealthFitness => lang.pick("Sức khỏe", "Health"),
            Self::Gaming => lang.pick("Game", "Gaming"),
            Self::Education => lang.pick("Giáo dục", "Education"),
            Self::TravelFood => lang.pick("Du lịch & Ẩm thực", "Travel & Food"),
            Self::MinimalLuxury => lang.pick("Tối giản & Cao cấp", "Minimal & Luxury"),
            Self::Custom => lang.pick("Tự thiết kế", "Custom"),
        }
    }

    pub fn short_label(self, lang: UiLang) -> &'static str {
        match self {
            Self::Fintech => lang.pick("Tài chính", "Fintech"),
            Self::Social => lang.pick("Xã hội", "Social"),
            Self::Productivity => lang.pick("Năng suất", "Work"),
            Self::AiTech => lang.pick("AI/Tech", "AI/Tech"),
            Self::Ecommerce => lang.pick("Shop", "Shop"),
            Self::HealthFitness => lang.pick("Sức khỏe", "Health"),
            Self::Gaming => lang.pick("Game", "Game"),
            Self::Education => lang.pick("Học tập", "Edu"),
            Self::TravelFood => lang.pick("Du lịch", "Travel"),
            Self::MinimalLuxury => lang.pick("Tối giản", "Minimal"),
            Self::Custom => lang.pick("Của tôi", "Custom"),
        }
    }
}

fn default_device_scale() -> f32 {
    1.0
}
fn default_one() -> f32 {
    1.0
}
fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DesignTemplate {
    pub id: String,
    pub name_vi: String,
    pub name_en: String,
    pub category: TemplateCategory,
    #[serde(default)]
    pub is_custom: bool,
    pub swatch_start: HexColor,
    pub swatch_end: HexColor,
    pub accent: HexColor,
    pub background: BackgroundStyle,
    #[serde(default)]
    pub decoration: DecorationStyle,
    #[serde(default)]
    pub layout: SlideLayout,
    #[serde(default)]
    pub device_frame: DeviceFrameStyle,
    #[serde(default = "default_device_scale")]
    pub device_scale: f32,
    #[serde(default)]
    pub device_offset_x: f32,
    #[serde(default)]
    pub device_offset_y: f32,
    #[serde(default)]
    pub text_offset_y: f32,
    pub headline_color: HexColor,
    pub subtitle_color: HexColor,
    pub badge_bg: HexColor,
    pub badge_text_color: HexColor,
    #[serde(default = "default_one")]
    pub headline_scale: f32,
    #[serde(default = "default_true")]
    pub show_shadow: bool,
    #[serde(default)]
    pub overlays: Vec<DesignOverlay>,
}

impl DesignTemplate {
    pub fn name(&self, lang: UiLang) -> &str {
        lang.pick(&self.name_vi, &self.name_en)
    }

    pub fn is_light(&self) -> bool {
        self.background.is_light_surface()
    }

    pub fn apply_to_slide(&self, slide: &mut SlideConfig) {
        slide.background = self.background.clone();
        slide.decoration = self.decoration;
        slide.layout = self.layout;
        slide.device_frame = self.device_frame;
        slide.device_scale = self.device_scale;
        slide.device_offset_x = self.device_offset_x;
        slide.device_offset_y = self.device_offset_y;
        slide.text_offset_y = self.text_offset_y;
        slide.headline_color = self.headline_color;
        slide.subtitle_color = self.subtitle_color;
        slide.badge_bg = self.badge_bg;
        slide.badge_text_color = self.badge_text_color;
        slide.headline_scale = self.headline_scale;
        slide.show_shadow = self.show_shadow;
        slide.overlays = self
            .overlays
            .iter()
            .map(|o| {
                let mut cloned = o.clone();
                cloned.id = next_overlay_id("ov");
                cloned
            })
            .collect();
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

    pub fn from_slide(name: String, category: TemplateCategory, slide: &SlideConfig) -> Self {
        let clean = name.trim();
        let display = if clean.is_empty() {
            "Mẫu tự thiết kế".to_string()
        } else {
            clean.to_string()
        };
        let (swatch_start, swatch_end, accent) = match &slide.background {
            BackgroundStyle::Solid { color } => (*color, *color, slide.badge_text_color),
            BackgroundStyle::LinearGradient { start, end, .. } => (*start, *end, *end),
            BackgroundStyle::MeshGlow {
                base,
                glow_primary,
                glow_secondary,
                ..
            } => (*base, *glow_primary, *glow_secondary),
        };
        Self {
            id: next_overlay_id("custom"),
            name_vi: display.clone(),
            name_en: display,
            category,
            is_custom: true,
            swatch_start,
            swatch_end,
            accent,
            background: slide.background.clone(),
            decoration: slide.decoration,
            layout: slide.layout,
            device_frame: slide.device_frame,
            device_scale: slide.device_scale,
            device_offset_x: slide.device_offset_x,
            device_offset_y: slide.device_offset_y,
            text_offset_y: slide.text_offset_y,
            headline_color: slide.headline_color,
            subtitle_color: slide.subtitle_color,
            badge_bg: slide.badge_bg,
            badge_text_color: slide.badge_text_color,
            headline_scale: slide.headline_scale,
            show_shadow: slide.show_shadow,
            overlays: slide.overlays.clone(),
        }
    }
}

pub fn user_templates_path() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("APPDATA")
            .map(|p| PathBuf::from(p).join("ShipApp").join("custom_templates.json"))
    }
    #[cfg(not(target_os = "windows"))]
    {
        if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME")
            && !xdg.is_empty()
        {
            return Some(PathBuf::from(xdg).join("shipapp").join("custom_templates.json"));
        }
        std::env::var_os("HOME").map(|h| {
            PathBuf::from(h)
                .join(".config")
                .join("shipapp")
                .join("custom_templates.json")
        })
    }
}

pub fn load_user_templates() -> Vec<DesignTemplate> {
    let Some(path) = user_templates_path() else {
        return Vec::new();
    };
    let Ok(raw) = fs::read_to_string(path) else {
        return Vec::new();
    };
    serde_json::from_str::<Vec<DesignTemplate>>(&raw).unwrap_or_default()
}

pub fn save_user_templates(templates: &[DesignTemplate]) -> Result<PathBuf> {
    let path = user_templates_path()
        .ok_or_else(|| anyhow::anyhow!("Could not determine user config directory"))?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(templates)?;
    fs::write(&path, json)?;
    Ok(path)
}

pub fn merge_custom_templates(
    project: &[DesignTemplate],
    user_lib: &[DesignTemplate],
) -> Vec<DesignTemplate> {
    let mut out = Vec::with_capacity(project.len() + user_lib.len());
    for t in project {
        out.push(t.clone());
    }
    for t in user_lib {
        if !out.iter().any(|existing| existing.id == t.id) {
            out.push(t.clone());
        }
    }
    out
}

#[derive(Clone, Copy)]
enum BgKind {
    Mesh(u32, u32, u32, bool),
    Grad2(u32, u32, f32),
    Grad3(u32, u32, u32, f32),
    Solid(u32),
}

#[derive(Clone, Copy)]
enum StarterOv {
    None,
    Rating,
    Metric(&'static str, &'static str),
    Star,
    Callout(&'static str),
}

fn c(rgb: u32) -> HexColor {
    HexColor::rgb(((rgb >> 16) & 0xFF) as u8, ((rgb >> 8) & 0xFF) as u8, (rgb & 0xFF) as u8)
}

fn ca(rgb: u32, a: u8) -> HexColor {
    c(rgb).with_alpha(a)
}

fn relative_luminance(col: HexColor) -> f32 {
    let ch = |v: u8| -> f32 {
        let s = v as f32 / 255.0;
        if s <= 0.03928 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * ch(col.r) + 0.7152 * ch(col.g) + 0.0722 * ch(col.b)
}

struct TplSpec {
    id: &'static str,
    name_vi: &'static str,
    name_en: &'static str,
    cat: TemplateCategory,
    bg: BgKind,
    accent: u32,
    light: bool,
    deco: DecorationStyle,
    layout: SlideLayout,
    frame: DeviceFrameStyle,
    ov: StarterOv,
}

fn build_spec(s: TplSpec) -> DesignTemplate {
    let (background, swatch_start, swatch_end) = match s.bg {
        BgKind::Mesh(base, p, sec, grid) => (
            BackgroundStyle::MeshGlow {
                base: c(base),
                glow_primary: c(p),
                glow_secondary: c(sec),
                show_grid: grid,
            },
            c(base),
            c(p),
        ),
        BgKind::Grad2(a, b, ang) => (
            BackgroundStyle::LinearGradient {
                start: c(a),
                mid: None,
                end: c(b),
                angle_deg: ang,
            },
            c(a),
            c(b),
        ),
        BgKind::Grad3(a, m, b, ang) => (
            BackgroundStyle::LinearGradient {
                start: c(a),
                mid: Some(c(m)),
                end: c(b),
                angle_deg: ang,
            },
            c(a),
            c(b),
        ),
        BgKind::Solid(col) => (BackgroundStyle::Solid { color: c(col) }, c(col), c(col)),
    };

    let accent = c(s.accent);
    let (headline_color, subtitle_color, badge_bg, badge_text_color) = if s.light {
        let dark_ink = c(0x0F172A);
        let sub_ink = c(0x334155);
        // Darken badge text slightly if accent is bright
        let badge_fg = if relative_luminance(accent) > 0.35 {
            dark_ink
        } else {
            accent
        };
        (dark_ink, sub_ink, accent.with_alpha(34), badge_fg)
    } else {
        let badge_fg = if relative_luminance(accent) < 0.25 {
            HexColor::WHITE
        } else {
            accent
        };
        (
            HexColor::WHITE,
            ca(0xE2E8F0, 232),
            accent.with_alpha(78),
            badge_fg,
        )
    };

    let overlays = match s.ov {
        StarterOv::None => Vec::new(),
        StarterOv::Rating => vec![DesignOverlay {
            id: format!("{}_ov1", s.id),
            content: OverlayContent::BadgePill {
                text: "4.9 ★ App Store".to_string(),
            },
            x: 0.72,
            y: 0.84,
            width: 0.42,
            height: 0.055,
            rotation_deg: -3.0,
            opacity: 0.96,
            bg_color: if s.light {
                c(0x0F172A).with_alpha(232)
            } else {
                accent.with_alpha(232)
            },
            text_color: HexColor::WHITE,
            font_scale: 1.0,
            visible: true,
        }],
        StarterOv::Metric(val, lbl) => vec![DesignOverlay {
            id: format!("{}_ov1", s.id),
            content: OverlayContent::MetricCard {
                value: val.to_string(),
                label: lbl.to_string(),
            },
            x: 0.73,
            y: 0.78,
            width: 0.38,
            height: 0.11,
            rotation_deg: 2.5,
            opacity: 0.97,
            bg_color: if s.light {
                c(0xFFFFFF).with_alpha(242)
            } else {
                c(0x0F172A).with_alpha(228)
            },
            text_color: if s.light { c(0x0F172A) } else { HexColor::WHITE },
            font_scale: 1.0,
            visible: true,
        }],
        StarterOv::Star => vec![DesignOverlay {
            id: format!("{}_ov1", s.id),
            content: OverlayContent::Shape {
                shape: ShapeKind::StarBadge,
            },
            x: 0.82,
            y: 0.34,
            width: 0.22,
            height: 0.10,
            rotation_deg: 12.0,
            opacity: 0.92,
            bg_color: accent.with_alpha(230),
            text_color: HexColor::WHITE,
            font_scale: 1.0,
            visible: true,
        }],
        StarterOv::Callout(txt) => vec![DesignOverlay {
            id: format!("{}_ov1", s.id),
            content: OverlayContent::TextCallout {
                text: txt.to_string(),
                show_card: true,
            },
            x: 0.26,
            y: 0.80,
            width: 0.38,
            height: 0.068,
            rotation_deg: -2.0,
            opacity: 0.96,
            bg_color: if s.light {
                c(0xFFFFFF).with_alpha(238)
            } else {
                c(0x111827).with_alpha(220)
            },
            text_color: if s.light { c(0x0F172A) } else { HexColor::WHITE },
            font_scale: 1.0,
            visible: true,
        }],
    };

    DesignTemplate {
        id: s.id.to_string(),
        name_vi: s.name_vi.to_string(),
        name_en: s.name_en.to_string(),
        category: s.cat,
        is_custom: false,
        swatch_start,
        swatch_end,
        accent,
        background,
        decoration: s.deco,
        layout: s.layout,
        device_frame: s.frame,
        device_scale: if s.layout == SlideLayout::HeroPeek { 1.08 } else { 1.0 },
        device_offset_x: 0.0,
        device_offset_y: 0.0,
        text_offset_y: 0.0,
        headline_color,
        subtitle_color,
        badge_bg,
        badge_text_color,
        headline_scale: 1.0,
        show_shadow: true,
        overlays,
    }
}

pub fn built_in_templates() -> Vec<DesignTemplate> {
    use BgKind::*;
    use DecorationStyle as D;
    use DeviceFrameStyle as F;
    use SlideLayout as L;
    use StarterOv as O;
    use TemplateCategory as C;

    let specs: Vec<TplSpec> = vec![
        // ==================== 1. FINTECH (10) ====================
        TplSpec { id: "fintech_01_emerald_fintech", name_vi: "Ngọc lục bảo", name_en: "Emerald Fintech", cat: C::Fintech, bg: Grad3(0x064E3B, 0x047857, 0x065F46, 155.0), accent: 0x34D399, light: false, deco: D::GlowGrid, layout: L::TextTop, frame: F::IPhoneTitaniumDark, ov: O::Metric("+18.4%", "Lợi nhuận năm") },
        TplSpec { id: "fintech_02_navy_wealth", name_vi: "Quản gia Navy", name_en: "Navy Wealth", cat: C::Fintech, bg: Grad2(0x0B132B, 0x1C2541, 145.0), accent: 0x38BDF8, light: false, deco: D::ConcentricRings, layout: L::TiltedRight, frame: F::IPhoneTitaniumDark, ov: O::None },
        TplSpec { id: "fintech_03_gold_private", name_vi: "Vàng Private", name_en: "Private Gold", cat: C::Fintech, bg: Mesh(0x0C0C0E, 0x78350F, 0x451A03, false), accent: 0xFBBF24, light: false, deco: D::DiagonalStripes, layout: L::HeroPeek, frame: F::IPhoneTitaniumDark, ov: O::Rating },
        TplSpec { id: "fintech_04_mint_bank", name_vi: "Ngân hàng Bạc hà", name_en: "Mint Bank Light", cat: C::Fintech, bg: Grad2(0xECFDF5, 0xD1FAE5, 165.0), accent: 0x047857, light: true, deco: D::DotMatrix, layout: L::TextTop, frame: F::IPhoneSilver, ov: O::None },
        TplSpec { id: "fintech_05_carbon_crypto", name_vi: "Crypto Carbon", name_en: "Carbon Crypto", cat: C::Fintech, bg: Mesh(0x09090B, 0x1D4ED8, 0x0F766E, true), accent: 0x22D3EE, light: false, deco: D::GeometricSplit, layout: L::SplitLeft, frame: F::IPhoneTitaniumDark, ov: O::Metric("0.01%", "Phí giao dịch") },
        TplSpec { id: "fintech_06_slate_ledger", name_vi: "Sổ cái Xám", name_en: "Slate Ledger", cat: C::Fintech, bg: Grad2(0xF8FAFC, 0xE2E8F0, 175.0), accent: 0x0F766E, light: true, deco: D::BottomWave, layout: L::TextBottom, frame: F::IPhoneSilver, ov: O::None },
        TplSpec { id: "fintech_07_cobalt_pay", name_vi: "Thanh toán Cobalt", name_en: "Cobalt Pay", cat: C::Fintech, bg: Grad3(0x0F172A, 0x1E3A8A, 0x172554, 135.0), accent: 0x60A5FA, light: false, deco: D::CornerOrbs, layout: L::TiltedLeft, frame: F::AndroidDark, ov: O::None },
        TplSpec { id: "fintech_08_ivory_tax", name_vi: "Thuế Ngà voi", name_en: "Ivory Finance", cat: C::Fintech, bg: Solid(0xF5F5F0), accent: 0x065F46, light: true, deco: D::ConcentricRings, layout: L::SplitRight, frame: F::IPhoneSilver, ov: O::None },
        TplSpec { id: "fintech_09_teal_vault", name_vi: "Két an toàn Teal", name_en: "Teal Vault", cat: C::Fintech, bg: Grad2(0x042F2E, 0x115E59, 150.0), accent: 0x2DD4BF, light: false, deco: D::DotMatrix, layout: L::DeviceOnly, frame: F::IPhoneTitaniumDark, ov: O::None },
        TplSpec { id: "fintech_10_sky_invoice", name_vi: "Hóa đơn Xanh mây", name_en: "Sky Invoice", cat: C::Fintech, bg: Grad2(0xF0F9FF, 0xE0F2FE, 160.0), accent: 0x0369A1, light: true, deco: D::None, layout: L::TextTop, frame: F::AndroidLight, ov: O::None },

        // ==================== 2. SOCIAL (10) ====================
        TplSpec { id: "social_01_sunset_coral", name_vi: "Hoàng hôn San hô", name_en: "Sunset Coral", cat: C::Social, bg: Grad3(0x4C0519, 0x881337, 0x7C2D12, 145.0), accent: 0xFB923C, light: false, deco: D::CornerOrbs, layout: L::TextTop, frame: F::IPhoneTitaniumDark, ov: O::Rating },
        TplSpec { id: "social_02_blush_feed", name_vi: "Bảng tin Hồng phấn", name_en: "Blush Feed", cat: C::Social, bg: Grad2(0xFFF1F2, 0xFFE4E6, 160.0), accent: 0xBE123C, light: true, deco: D::DotMatrix, layout: L::TiltedRight, frame: F::IPhoneSilver, ov: O::None },
        TplSpec { id: "social_03_berry_chat", name_vi: "Trò chuyện Dâu", name_en: "Berry Chat", cat: C::Social, bg: Mesh(0x1E0B24, 0x9D174D, 0x6D28D9, false), accent: 0xF472B6, light: false, deco: D::ConcentricRings, layout: L::SplitLeft, frame: F::IPhoneTitaniumDark, ov: O::Callout("Chat tức thì") },
        TplSpec { id: "social_04_peach_story", name_vi: "Story Quả đào", name_en: "Peach Story", cat: C::Social, bg: Grad2(0xFFF7ED, 0xFFEDD5, 170.0), accent: 0xC2410C, light: true, deco: D::BottomWave, layout: L::HeroPeek, frame: F::IPhoneSilver, ov: O::None },
        TplSpec { id: "social_05_indigo_pulse", name_vi: "Nhịp đập Chàm", name_en: "Indigo Pulse", cat: C::Social, bg: Grad2(0x1E1B4B, 0x312E81, 130.0), accent: 0xA78BFA, light: false, deco: D::GlowGrid, layout: L::TextBottom, frame: F::IPhoneTitaniumDark, ov: O::None },
        TplSpec { id: "social_06_lavender_dm", name_vi: "Tin nhắn Oải hương", name_en: "Lavender DM", cat: C::Social, bg: Grad2(0xF5F3FF, 0xEDE9FE, 155.0), accent: 0x6D28D9, light: true, deco: D::CornerOrbs, layout: L::TextTop, frame: F::IPhoneSilver, ov: O::Star },
        TplSpec { id: "social_07_ruby_live", name_vi: "Livestream Ruby", name_en: "Ruby Live", cat: C::Social, bg: Grad3(0x18181B, 0x450A0A, 0x7F1D1D, 150.0), accent: 0xFB7185, light: false, deco: D::DiagonalStripes, layout: L::TiltedLeft, frame: F::IPhoneTitaniumDark, ov: O::None },
        TplSpec { id: "social_08_mint_group", name_vi: "Nhóm Xanh mát", name_en: "Mint Group", cat: C::Social, bg: Solid(0xF0FDF4), accent: 0x15803D, light: true, deco: D::GeometricSplit, layout: L::SplitRight, frame: F::AndroidLight, ov: O::None },
        TplSpec { id: "social_09_plum_audio", name_vi: "Phòng thoại Mận", name_en: "Plum Audio", cat: C::Social, bg: Mesh(0x140E21, 0x581C87, 0xBE185D, true), accent: 0xE879F9, light: false, deco: D::DotMatrix, layout: L::DeviceOnly, frame: F::IPhoneTitaniumDark, ov: O::None },
        TplSpec { id: "social_10_cream_club", name_vi: "Câu lạc bộ Kem", name_en: "Cream Club", cat: C::Social, bg: Grad2(0xFEFCE8, 0xFEF3C7, 165.0), accent: 0x92400E, light: true, deco: D::None, layout: L::TextTop, frame: F::IPhoneSilver, ov: O::None },

        // ==================== 3. PRODUCTIVITY (10) ====================
        TplSpec { id: "productivity_01_midnight_violet", name_vi: "Đêm Tím", name_en: "Midnight Violet", cat: C::Productivity, bg: Mesh(0x0D0C22, 0x5B21B6, 0x0369A1, true), accent: 0xA78BFA, light: false, deco: D::None, layout: L::TextTop, frame: F::IPhoneTitaniumDark, ov: O::None },
        TplSpec { id: "productivity_02_play_clean", name_vi: "Play Sạch sẽ", name_en: "Play Clean", cat: C::Productivity, bg: Mesh(0xF8FAFC, 0xBBF7D0, 0xBAE6FD, true), accent: 0x15803D, light: true, deco: D::None, layout: L::TextTop, frame: F::AndroidLight, ov: O::None },
        TplSpec { id: "productivity_03_focus_ink", name_vi: "Mực Tập trung", name_en: "Focus Ink", cat: C::Productivity, bg: Solid(0x0F172A), accent: 0x818CF8, light: false, deco: D::DotMatrix, layout: L::SplitLeft, frame: F::IPhoneTitaniumDark, ov: O::Metric("3×", "Năng suất ngày") },
        TplSpec { id: "productivity_04_paper_note", name_vi: "Ghi chú Giấy", name_en: "Paper Notes", cat: C::Productivity, bg: Grad2(0xFAF8F5, 0xEDEAE2, 180.0), accent: 0x1E293B, light: true, deco: D::DiagonalStripes, layout: L::TextTop, frame: F::IPhoneSilver, ov: O::None },
        TplSpec { id: "productivity_05_cobalt_board", name_vi: "Bảng việc Cobalt", name_en: "Cobalt Board", cat: C::Productivity, bg: Grad2(0x111827, 0x1E3A8A, 140.0), accent: 0x38BDF8, light: false, deco: D::GlowGrid, layout: L::TiltedRight, frame: F::IPhoneTitaniumDark, ov: O::None },
        TplSpec { id: "productivity_06_sage_calendar", name_vi: "Lịch Xanh xô", name_en: "Sage Calendar", cat: C::Productivity, bg: Grad2(0xF2F7F4, 0xDCE8E0, 160.0), accent: 0x166534, light: true, deco: D::BottomWave, layout: L::TextBottom, frame: F::IPhoneSilver, ov: O::Callout("Đồng bộ lịch") },
        TplSpec { id: "productivity_07_obsidian_tasks", name_vi: "Tác vụ Obsidian", name_en: "Obsidian Tasks", cat: C::Productivity, bg: Mesh(0x0B0B10, 0x4C1D95, 0x1E1B4B, false), accent: 0xC084FC, light: false, deco: D::ConcentricRings, layout: L::HeroPeek, frame: F::IPhoneTitaniumDark, ov: O::None },
        TplSpec { id: "productivity_08_graphite_docs", name_vi: "Tài liệu Than chì", name_en: "Graphite Docs", cat: C::Productivity, bg: Grad2(0x18181B, 0x27272A, 170.0), accent: 0xE4E4E7, light: false, deco: D::GeometricSplit, layout: L::SplitRight, frame: F::IPhoneTitaniumDark, ov: O::None },
        TplSpec { id: "productivity_09_ice_sprint", name_vi: "Sprint Băng", name_en: "Ice Sprint", cat: C::Productivity, bg: Grad2(0xF1F5F9, 0xE0E7FF, 150.0), accent: 0x4338CA, light: true, deco: D::CornerOrbs, layout: L::TiltedLeft, frame: F::IPhoneSilver, ov: O::Rating },
        TplSpec { id: "productivity_10_dusk_timer", name_vi: "Hẹn giờ Chạng vạng", name_en: "Dusk Timer", cat: C::Productivity, bg: Grad3(0x1E1B4B, 0x3730A3, 0x0F172A, 155.0), accent: 0x93C5FD, light: false, deco: D::None, layout: L::DeviceOnly, frame: F::IPhoneTitaniumDark, ov: O::None },

        // ==================== 4. AI & TECH (10) ====================
        TplSpec { id: "ai_01_neural_prism", name_vi: "Lăng kính Neural", name_en: "Neural Prism", cat: C::AiTech, bg: Mesh(0x070B19, 0x4338CA, 0x0E7490, true), accent: 0x38BDF8, light: false, deco: D::GlowGrid, layout: L::HeroPeek, frame: F::IPhoneTitaniumDark, ov: O::Star },
        TplSpec { id: "ai_02_ocean_cyan", name_vi: "Đại dương Xanh", name_en: "Ocean Cyan", cat: C::AiTech, bg: Grad3(0x0F172A, 0x1E3A8A, 0x0E7490, 140.0), accent: 0x22D3EE, light: false, deco: D::DotMatrix, layout: L::TextTop, frame: F::IPhoneTitaniumDark, ov: O::None },
        TplSpec { id: "ai_03_matrix_terminal", name_vi: "Terminal Xanh lá", name_en: "Matrix Terminal", cat: C::AiTech, bg: Solid(0x05140C), accent: 0x4ADE80, light: false, deco: D::GlowGrid, layout: L::SplitLeft, frame: F::AndroidDark, ov: O::Metric("0.2s", "Phản hồi AI") },
        TplSpec { id: "ai_04_quantum_violet", name_vi: "Tím Lượng tử", name_en: "Quantum Violet", cat: C::AiTech, bg: Grad2(0x0F0524, 0x3B0764, 150.0), accent: 0xD8B4FE, light: false, deco: D::ConcentricRings, layout: L::TiltedRight, frame: F::IPhoneTitaniumDark, ov: O::None },
        TplSpec { id: "ai_05_frost_sdk", name_vi: "SDK Băng tuyết", name_en: "Frost SDK", cat: C::AiTech, bg: Grad2(0xECFEFF, 0xE0F2FE, 165.0), accent: 0x0E7490, light: true, deco: D::DotMatrix, layout: L::TextTop, frame: F::IPhoneSilver, ov: O::None },
        TplSpec { id: "ai_06_cyber_blue", name_vi: "Xanh Cyber", name_en: "Cyber Blue", cat: C::AiTech, bg: Grad3(0x020617, 0x0C4A6E, 0x1E1B4B, 130.0), accent: 0x7DD3FC, light: false, deco: D::GeometricSplit, layout: L::TextBottom, frame: F::IPhoneTitaniumDark, ov: O::Callout("AI Gen 4") },
        TplSpec { id: "ai_07_void_agent", name_vi: "Tác nhân Hư không", name_en: "Void Agent", cat: C::AiTech, bg: Mesh(0x05050A, 0x6D28D9, 0x9D174D, false), accent: 0xF472B6, light: false, deco: D::DiagonalStripes, layout: L::TiltedLeft, frame: F::IPhoneTitaniumDark, ov: O::None },
        TplSpec { id: "ai_08_silver_cloud", name_vi: "Đám mây Bạc", name_en: "Silver Cloud", cat: C::AiTech, bg: Solid(0xF8FAFC), accent: 0x1D4ED8, light: true, deco: D::CornerOrbs, layout: L::SplitRight, frame: F::IPhoneSilver, ov: O::None },
        TplSpec { id: "ai_09_deep_radar", name_vi: "Radar Sâu", name_en: "Deep Radar", cat: C::AiTech, bg: Grad2(0x06202B, 0x0F3D4C, 160.0), accent: 0x5EEAD4, light: false, deco: D::ConcentricRings, layout: L::DeviceOnly, frame: F::IPhoneTitaniumDark, ov: O::None },
        TplSpec { id: "ai_10_ember_gpu", name_vi: "Hạt nhân Ember", name_en: "Ember Core", cat: C::AiTech, bg: Mesh(0x110C0B, 0x9A3412, 0x5B21B6, true), accent: 0xFDBA74, light: false, deco: D::None, layout: L::TextTop, frame: F::IPhoneTitaniumDark, ov: O::None },

        // ==================== 5. E-COMMERCE (10) ====================
        TplSpec { id: "shop_01_cream_boutique", name_vi: "Boutique Kem", name_en: "Cream Boutique", cat: C::Ecommerce, bg: Grad2(0xFFFBF5, 0xF5EBD8, 170.0), accent: 0x9A3412, light: true, deco: D::CornerOrbs, layout: L::TextTop, frame: F::IPhoneSilver, ov: O::Rating },
        TplSpec { id: "shop_02_flash_crimson", name_vi: "Sale Đỏ rực", name_en: "Flash Crimson", cat: C::Ecommerce, bg: Grad2(0x450A0A, 0x991B1B, 145.0), accent: 0xFDE047, light: false, deco: D::DiagonalStripes, layout: L::TiltedRight, frame: F::IPhoneTitaniumDark, ov: O::Star },
        TplSpec { id: "shop_03_rose_beauty", name_vi: "Mỹ phẩm Hoa hồng", name_en: "Rose Beauty", cat: C::Ecommerce, bg: Grad2(0xFFF1F2, 0xFCE7F3, 155.0), accent: 0x9D174D, light: true, deco: D::BottomWave, layout: L::HeroPeek, frame: F::IPhoneSilver, ov: O::None },
        TplSpec { id: "shop_04_noir_fashion", name_vi: "Thời trang Noir", name_en: "Noir Fashion", cat: C::Ecommerce, bg: Solid(0x121214), accent: 0xF59E0B, light: false, deco: D::GeometricSplit, layout: L::SplitLeft, frame: F::IPhoneTitaniumDark, ov: O::None },
        TplSpec { id: "shop_05_matcha_organic", name_vi: "Hữu cơ Matcha", name_en: "Matcha Organic", cat: C::Ecommerce, bg: Grad2(0xF7FEE7, 0xECFCCB, 160.0), accent: 0x3F6212, light: true, deco: D::DotMatrix, layout: L::TextBottom, frame: F::AndroidLight, ov: O::Callout("Giao nhanh 2h") },
        TplSpec { id: "shop_06_cobalt_deals", name_vi: "Ưu đãi Cobalt", name_en: "Cobalt Deals", cat: C::Ecommerce, bg: Grad2(0x0F172A, 0x1D4ED8, 135.0), accent: 0x38BDF8, light: false, deco: D::GlowGrid, layout: L::TextTop, frame: F::IPhoneTitaniumDark, ov: O::None },
        TplSpec { id: "shop_07_sand_home", name_vi: "Nội thất Cát ấm", name_en: "Warm Sand Home", cat: C::Ecommerce, bg: Solid(0xF5F0E6), accent: 0x78350F, light: true, deco: D::ConcentricRings, layout: L::SplitRight, frame: F::IPhoneSilver, ov: O::None },
        TplSpec { id: "shop_08_apricot_mart", name_vi: "Siêu thị Mơ", name_en: "Apricot Mart", cat: C::Ecommerce, bg: Grad2(0xFFF7ED, 0xFED7AA, 165.0), accent: 0xC2410C, light: true, deco: D::None, layout: L::TiltedLeft, frame: F::AndroidLight, ov: O::None },
        TplSpec { id: "shop_09_emerald_cart", name_vi: "Giỏ hàng Ngọc", name_en: "Emerald Cart", cat: C::Ecommerce, bg: Grad2(0x064E3B, 0x0F766E, 150.0), accent: 0x6EE7B7, light: false, deco: D::CornerOrbs, layout: L::TextTop, frame: F::IPhoneTitaniumDark, ov: O::None },
        TplSpec { id: "shop_10_lilac_drop", name_vi: "Bộ sưu tập Lilac", name_en: "Lilac Drop", cat: C::Ecommerce, bg: Grad2(0xFAF5FF, 0xF3E8FF, 175.0), accent: 0x7E22CE, light: true, deco: D::DotMatrix, layout: L::DeviceOnly, frame: F::IPhoneSilver, ov: O::None },

        // ==================== 6. HEALTH & FITNESS (10) ====================
        TplSpec { id: "health_01_vital_green", name_vi: "Sức sống Xanh", name_en: "Vital Green", cat: C::HealthFitness, bg: Grad2(0x052E16, 0x14532D, 150.0), accent: 0x86EFAC, light: false, deco: D::ConcentricRings, layout: L::TextTop, frame: F::IPhoneTitaniumDark, ov: O::Metric("8,420", "Bước hôm nay") },
        TplSpec { id: "health_02_zen_sage", name_vi: "Thiền Xô thơm", name_en: "Zen Sage", cat: C::HealthFitness, bg: Grad2(0xF0FDF4, 0xCCFBF1, 165.0), accent: 0x0F766E, light: true, deco: D::BottomWave, layout: L::TextBottom, frame: F::IPhoneSilver, ov: O::None },
        TplSpec { id: "health_03_pulse_orange", name_vi: "Nhịp tim Cam", name_en: "Pulse Orange", cat: C::HealthFitness, bg: Mesh(0x180C07, 0x9A3412, 0x991B1B, false), accent: 0xFB923C, light: false, deco: D::DiagonalStripes, layout: L::TiltedRight, frame: F::IPhoneTitaniumDark, ov: O::None },
        TplSpec { id: "health_04_sky_breathe", name_vi: "Hít thở Xanh trời", name_en: "Sky Breathe", cat: C::HealthFitness, bg: Grad2(0xF0F9FF, 0xE0F2FE, 180.0), accent: 0x0369A1, light: true, deco: D::CornerOrbs, layout: L::SplitLeft, frame: F::IPhoneSilver, ov: O::Callout("Hít thở sâu") },
        TplSpec { id: "health_05_sleep_indigo", name_vi: "Giấc ngủ Chàm", name_en: "Sleep Indigo", cat: C::HealthFitness, bg: Mesh(0x0A0E27, 0x312E81, 0x075985, true), accent: 0xA5B4FC, light: false, deco: D::DotMatrix, layout: L::HeroPeek, frame: F::IPhoneTitaniumDark, ov: O::None },
        TplSpec { id: "health_06_yoga_peach", name_vi: "Yoga Bình minh", name_en: "Yoga Dawn", cat: C::HealthFitness, bg: Grad2(0xFFF7ED, 0xFFE4E6, 160.0), accent: 0xBE123C, light: true, deco: D::ConcentricRings, layout: L::TextTop, frame: F::IPhoneSilver, ov: O::None },
        TplSpec { id: "health_07_aqua_run", name_vi: "Chạy bộ Aqua", name_en: "Aqua Run", cat: C::HealthFitness, bg: Grad2(0x083344, 0x0E7490, 140.0), accent: 0x67E8F9, light: false, deco: D::GeometricSplit, layout: L::TiltedLeft, frame: F::AndroidDark, ov: O::Rating },
        TplSpec { id: "health_08_clinic_white", name_vi: "Phòng khám Sáng", name_en: "Clean Clinic", cat: C::HealthFitness, bg: Solid(0xF8FAFC), accent: 0x0D9488, light: true, deco: D::DotMatrix, layout: L::SplitRight, frame: F::IPhoneSilver, ov: O::None },
        TplSpec { id: "health_09_forest_hike", name_vi: "Rừng sâu", name_en: "Forest Hike", cat: C::HealthFitness, bg: Grad3(0x062019, 0x0F3D2E, 0x164E63, 155.0), accent: 0x4ADE80, light: false, deco: D::None, layout: L::DeviceOnly, frame: F::IPhoneTitaniumDark, ov: O::None },
        TplSpec { id: "health_10_blossom_calm", name_vi: "An nhiên Anh đào", name_en: "Blossom Calm", cat: C::HealthFitness, bg: Grad2(0xFDF2F8, 0xFCE7F3, 170.0), accent: 0x9D174D, light: true, deco: D::BottomWave, layout: L::TextTop, frame: F::IPhoneSilver, ov: O::None },

        // ==================== 7. GAMING (10) ====================
        TplSpec { id: "game_01_neon_arcade", name_vi: "Arcade Neon", name_en: "Neon Arcade", cat: C::Gaming, bg: Mesh(0x090418, 0x7E22CE, 0x0369A1, true), accent: 0xF472B6, light: false, deco: D::GlowGrid, layout: L::TiltedRight, frame: F::IPhoneTitaniumDark, ov: O::Star },
        TplSpec { id: "game_02_magma_boss", name_vi: "Dung nham Boss", name_en: "Magma Boss", cat: C::Gaming, bg: Grad3(0x0F0505, 0x7F1D1D, 0x9A3412, 135.0), accent: 0xFACC15, light: false, deco: D::DiagonalStripes, layout: L::HeroPeek, frame: F::AndroidDark, ov: O::Metric("60 FPS", "Siêu mượt") },
        TplSpec { id: "game_03_cyber_lime", name_vi: "Chanh Cyber", name_en: "Cyber Lime", cat: C::Gaming, bg: Solid(0x0A0F0D), accent: 0xA3E635, light: false, deco: D::GeometricSplit, layout: L::SplitLeft, frame: F::AndroidDark, ov: O::None },
        TplSpec { id: "game_04_frost_arena", name_vi: "Đấu trường Băng", name_en: "Frost Arena", cat: C::Gaming, bg: Grad2(0x082F49, 0x1E3A8A, 150.0), accent: 0x38BDF8, light: false, deco: D::ConcentricRings, layout: L::TextTop, frame: F::IPhoneTitaniumDark, ov: O::None },
        TplSpec { id: "game_05_toxic_violet", name_vi: "Độc tố Tím", name_en: "Toxic Violet", cat: C::Gaming, bg: Mesh(0x10051F, 0x6B21A8, 0x15803D, false), accent: 0xC084FC, light: false, deco: D::CornerOrbs, layout: L::TiltedLeft, frame: F::AndroidDark, ov: O::None },
        TplSpec { id: "game_06_retro_pixel", name_vi: "Pixel Cổ điển", name_en: "Retro Pixel", cat: C::Gaming, bg: Grad2(0x172554, 0x312E81, 160.0), accent: 0xFBBF24, light: false, deco: D::DotMatrix, layout: L::TextBottom, frame: F::Frameless, ov: O::Callout("Top 1 RPG") },
        TplSpec { id: "game_07_crimson_fps", name_vi: "Đỏ Chiến thuật", name_en: "Crimson Ops", cat: C::Gaming, bg: Grad2(0x111113, 0x450A0A, 145.0), accent: 0xF87171, light: false, deco: D::DiagonalStripes, layout: L::SplitRight, frame: F::IPhoneTitaniumDark, ov: O::None },
        TplSpec { id: "game_08_galactic_rpg", name_vi: "Thiên hà RPG", name_en: "Galactic RPG", cat: C::Gaming, bg: Mesh(0x050814, 0x1D4ED8, 0x6D28D9, true), accent: 0x818CF8, light: false, deco: D::None, layout: L::DeviceOnly, frame: F::IPhoneTitaniumDark, ov: O::None },
        TplSpec { id: "game_09_ember_clash", name_vi: "Hỏa diệm Clash", name_en: "Ember Clash", cat: C::Gaming, bg: Grad2(0x1C0F04, 0x7C2D12, 130.0), accent: 0xFB923C, light: false, deco: D::CornerOrbs, layout: L::TextTop, frame: F::AndroidDark, ov: O::None },
        TplSpec { id: "game_10_arcade_cream", name_vi: "Casual Sáng vui", name_en: "Casual Pop", cat: C::Gaming, bg: Grad2(0xFEF9C3, 0xFFEDD5, 165.0), accent: 0xB45309, light: true, deco: D::DotMatrix, layout: L::TextTop, frame: F::IPhoneSilver, ov: O::None },

        // ==================== 8. EDUCATION (10) ====================
        TplSpec { id: "edu_01_campus_sky", name_vi: "Giảng đường Xanh", name_en: "Campus Sky", cat: C::Education, bg: Grad2(0xEFF6FF, 0xDBEAFE, 165.0), accent: 0x1D4ED8, light: true, deco: D::DotMatrix, layout: L::TextTop, frame: F::IPhoneSilver, ov: O::Rating },
        TplSpec { id: "edu_02_library_navy", name_vi: "Thư viện Navy", name_en: "Library Navy", cat: C::Education, bg: Grad2(0x0F172A, 0x1E3A8A, 150.0), accent: 0x93C5FD, light: false, deco: D::GlowGrid, layout: L::SplitLeft, frame: F::IPhoneTitaniumDark, ov: O::None },
        TplSpec { id: "edu_03_chalk_board", name_vi: "Bảng phấn Xanh", name_en: "Chalkboard", cat: C::Education, bg: Grad2(0x062C22, 0x064E3B, 160.0), accent: 0xFDE68A, light: false, deco: D::DotMatrix, layout: L::TextBottom, frame: F::AndroidDark, ov: O::None },
        TplSpec { id: "edu_04_sun_vocab", name_vi: "Từ vựng Nắng ấm", name_en: "Sunny Vocab", cat: C::Education, bg: Grad2(0xFEFCE8, 0xFEF08A, 170.0), accent: 0x854D0E, light: true, deco: D::BottomWave, layout: L::TiltedRight, frame: F::IPhoneSilver, ov: O::Callout("Học 10p/ngày") },
        TplSpec { id: "edu_05_study_violet", name_vi: "Ôn thi Tím", name_en: "Study Violet", cat: C::Education, bg: Mesh(0x161233, 0x5B21B6, 0x0E7490, false), accent: 0xC4B5FD, light: false, deco: D::ConcentricRings, layout: L::HeroPeek, frame: F::IPhoneTitaniumDark, ov: O::None },
        TplSpec { id: "edu_06_notebook_clean", name_vi: "Vở ghi Sáng", name_en: "Notebook Clean", cat: C::Education, bg: Solid(0xFAF9F6), accent: 0x334155, light: true, deco: D::DiagonalStripes, layout: L::SplitRight, frame: F::IPhoneSilver, ov: O::None },
        TplSpec { id: "edu_07_kids_mint", name_vi: "Thiếu nhi Bạc hà", name_en: "Kids Mint", cat: C::Education, bg: Grad2(0xECFDF5, 0xE0F2FE, 155.0), accent: 0x047857, light: true, deco: D::CornerOrbs, layout: L::TextTop, frame: F::AndroidLight, ov: O::Star },
        TplSpec { id: "edu_08_code_slate", name_vi: "Lập trình Slate", name_en: "Code Slate", cat: C::Education, bg: Grad2(0x0B1120, 0x1E293B, 145.0), accent: 0x38BDF8, light: false, deco: D::GeometricSplit, layout: L::TiltedLeft, frame: F::IPhoneTitaniumDark, ov: O::None },
        TplSpec { id: "edu_09_pastel_quiz", name_vi: "Quiz Pastel", name_en: "Pastel Quiz", cat: C::Education, bg: Grad2(0xF5F3FF, 0xFCE7F3, 160.0), accent: 0x6D28D9, light: true, deco: D::None, layout: L::TextTop, frame: F::IPhoneSilver, ov: O::None },
        TplSpec { id: "edu_10_ivory_atlas", name_vi: "Atlas Ngà voi", name_en: "Ivory Atlas", cat: C::Education, bg: Solid(0xF4F1EA), accent: 0x7C2D12, light: true, deco: D::ConcentricRings, layout: L::DeviceOnly, frame: F::IPhoneSilver, ov: O::None },

        // ==================== 9. TRAVEL & FOOD (10) ====================
        TplSpec { id: "travel_01_coastal_blue", name_vi: "Biển xanh Ngắt", name_en: "Coastal Blue", cat: C::TravelFood, bg: Grad3(0x082F49, 0x0369A1, 0x0E7490, 155.0), accent: 0x7DD3FC, light: false, deco: D::BottomWave, layout: L::TextTop, frame: F::IPhoneTitaniumDark, ov: O::Rating },
        TplSpec { id: "travel_02_latte_cafe", name_vi: "Cà phê Latte", name_en: "Latte Cafe", cat: C::TravelFood, bg: Grad2(0xFDF8F3, 0xF3E5D0, 165.0), accent: 0x78350F, light: true, deco: D::CornerOrbs, layout: L::TiltedRight, frame: F::IPhoneSilver, ov: O::None },
        TplSpec { id: "travel_03_bistro_wine", name_vi: "Ẩm thực Vang đỏ", name_en: "Bistro Wine", cat: C::TravelFood, bg: Mesh(0x1F0911, 0x881337, 0x7C2D12, false), accent: 0xFDBA74, light: false, deco: D::DiagonalStripes, layout: L::HeroPeek, frame: F::IPhoneTitaniumDark, ov: O::None },
        TplSpec { id: "travel_04_tropical_sand", name_vi: "Cát nhiệt đới", name_en: "Tropical Sand", cat: C::TravelFood, bg: Grad2(0xFFFBEB, 0xDCFCE7, 150.0), accent: 0x15803D, light: true, deco: D::BottomWave, layout: L::SplitLeft, frame: F::IPhoneSilver, ov: O::Callout("Đặt ngay") },
        TplSpec { id: "travel_05_tokyo_night", name_vi: "Đêm Tokyo", name_en: "Tokyo Night", cat: C::TravelFood, bg: Mesh(0x0B0B1A, 0x3730A3, 0x9D174D, true), accent: 0xF472B6, light: false, deco: D::GlowGrid, layout: L::TextBottom, frame: F::IPhoneTitaniumDark, ov: O::None },
        TplSpec { id: "travel_06_citrus_food", name_vi: "Cam chanh Tươi", name_en: "Citrus Fresh", cat: C::TravelFood, bg: Grad2(0xFFF7ED, 0xFEF9C3, 170.0), accent: 0xB45309, light: true, deco: D::DotMatrix, layout: L::TextTop, frame: F::AndroidLight, ov: O::None },
        TplSpec { id: "travel_07_alpine_mist", name_vi: "Sương núi Alpine", name_en: "Alpine Mist", cat: C::TravelFood, bg: Grad2(0xF1F5F9, 0xCCFBF1, 160.0), accent: 0x0F766E, light: true, deco: D::GeometricSplit, layout: L::SplitRight, frame: F::IPhoneSilver, ov: O::None },
        TplSpec { id: "travel_08_spice_ember", name_vi: "Gia vị Ấm nóng", name_en: "Spice Ember", cat: C::TravelFood, bg: Grad2(0x270D04, 0x7C2D12, 145.0), accent: 0xFBBF24, light: false, deco: D::ConcentricRings, layout: L::TiltedLeft, frame: F::AndroidDark, ov: O::Metric("4.9 ★", "Thực khách") },
        TplSpec { id: "travel_09_nordic_fjord", name_vi: "Vịnh Bắc Âu", name_en: "Nordic Fjord", cat: C::TravelFood, bg: Grad2(0x0F172A, 0x155E75, 165.0), accent: 0x67E8F9, light: false, deco: D::None, layout: L::DeviceOnly, frame: F::IPhoneTitaniumDark, ov: O::None },
        TplSpec { id: "travel_10_linen_stay", name_vi: "Nghỉ dưỡng Linen", name_en: "Linen Stay", cat: C::TravelFood, bg: Solid(0xF7F4EE), accent: 0x57534E, light: true, deco: D::CornerOrbs, layout: L::TextTop, frame: F::IPhoneSilver, ov: O::None },

        // ==================== 10. MINIMAL & LUXURY (10) ====================
        TplSpec { id: "minimal_01_apple_light", name_vi: "Tối giản Sáng", name_en: "Apple Light", cat: C::MinimalLuxury, bg: Grad3(0xF8FAFC, 0xF1F5F9, 0xE2E8F0, 165.0), accent: 0x0F172A, light: true, deco: D::None, layout: L::TextTop, frame: F::IPhoneSilver, ov: O::None },
        TplSpec { id: "minimal_02_pure_noir", name_vi: "Đen Tuyền Noir", name_en: "Pure Noir", cat: C::MinimalLuxury, bg: Solid(0x09090B), accent: 0xE4E4E7, light: false, deco: D::None, layout: L::HeroPeek, frame: F::IPhoneTitaniumDark, ov: O::None },
        TplSpec { id: "minimal_03_champagne_silk", name_vi: "Lụa Champagne", name_en: "Champagne Silk", cat: C::MinimalLuxury, bg: Grad2(0xFAF7F2, 0xEAE0D0, 160.0), accent: 0x78350F, light: true, deco: D::ConcentricRings, layout: L::TextTop, frame: F::IPhoneSilver, ov: O::None },
        TplSpec { id: "minimal_04_titanium_dark", name_vi: "Titan Đậm", name_en: "Titanium Dark", cat: C::MinimalLuxury, bg: Grad2(0x18181B, 0x09090B, 175.0), accent: 0xA1A1AA, light: false, deco: D::DiagonalStripes, layout: L::SplitLeft, frame: F::IPhoneTitaniumDark, ov: O::None },
        TplSpec { id: "minimal_05_marble_white", name_vi: "Cẩm thạch Trắng", name_en: "Marble White", cat: C::MinimalLuxury, bg: Solid(0xFFFFFF), accent: 0x1E293B, light: true, deco: D::DotMatrix, layout: L::TiltedRight, frame: F::Frameless, ov: O::Rating },
        TplSpec { id: "minimal_06_espresso_gold", name_vi: "Espresso Vàng", name_en: "Espresso Gold", cat: C::MinimalLuxury, bg: Grad2(0x1A130E, 0x2E1F14, 150.0), accent: 0xFBBF24, light: false, deco: D::CornerOrbs, layout: L::TextBottom, frame: F::IPhoneTitaniumDark, ov: O::None },
        TplSpec { id: "minimal_07_pearl_studio", name_vi: "Ngọc trai Studio", name_en: "Pearl Studio", cat: C::MinimalLuxury, bg: Grad2(0xF8F7FA, 0xECE9F1, 155.0), accent: 0x4C1D95, light: true, deco: D::GeometricSplit, layout: L::SplitRight, frame: F::IPhoneSilver, ov: O::None },
        TplSpec { id: "minimal_08_midnight_velvet", name_vi: "Nhung Nửa đêm", name_en: "Midnight Velvet", cat: C::MinimalLuxury, bg: Mesh(0x0D0D12, 0x2E1065, 0x1E293B, false), accent: 0xE9D5FF, light: false, deco: D::ConcentricRings, layout: L::TiltedLeft, frame: F::IPhoneTitaniumDark, ov: O::None },
        TplSpec { id: "minimal_09_warm_stone", name_vi: "Đá ấm", name_en: "Warm Stone", cat: C::MinimalLuxury, bg: Solid(0xF2EFE9), accent: 0x44403C, light: true, deco: D::None, layout: L::DeviceOnly, frame: F::IPhoneSilver, ov: O::None },
        TplSpec { id: "minimal_10_onyx_minimal", name_vi: "Onyx Tối giản", name_en: "Onyx Minimal", cat: C::MinimalLuxury, bg: Solid(0x111827), accent: 0xF3F4F6, light: false, deco: D::GlowGrid, layout: L::TextTop, frame: F::IPhoneTitaniumDark, ov: O::Star },
    ];

    let _ = BackgroundStyle::Solid { color: HexColor::BLACK };
    specs.into_iter().map(build_spec).collect()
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

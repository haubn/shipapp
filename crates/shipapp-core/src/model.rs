use crate::i18n::UiLang;
use crate::project_io::resolve_asset_path;
use crate::specs::DeviceTarget;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const CURRENT_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HexColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl HexColor {
    pub const WHITE: Self = Self::rgb(255, 255, 255);
    pub const BLACK: Self = Self::rgb(0, 0, 0);

    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub fn from_hex(s: &str) -> Option<Self> {
        let trimmed = s.trim().trim_start_matches('#');
        match trimmed.len() {
            3 => {
                let r = u8::from_str_radix(&trimmed[0..1], 16).ok()?;
                let g = u8::from_str_radix(&trimmed[1..2], 16).ok()?;
                let b = u8::from_str_radix(&trimmed[2..3], 16).ok()?;
                Some(Self::rgb(r * 17, g * 17, b * 17))
            }
            6 => {
                let r = u8::from_str_radix(&trimmed[0..2], 16).ok()?;
                let g = u8::from_str_radix(&trimmed[2..4], 16).ok()?;
                let b = u8::from_str_radix(&trimmed[4..6], 16).ok()?;
                Some(Self::rgb(r, g, b))
            }
            8 => {
                let r = u8::from_str_radix(&trimmed[0..2], 16).ok()?;
                let g = u8::from_str_radix(&trimmed[2..4], 16).ok()?;
                let b = u8::from_str_radix(&trimmed[4..6], 16).ok()?;
                let a = u8::from_str_radix(&trimmed[6..8], 16).ok()?;
                Some(Self::rgba(r, g, b, a))
            }
            _ => None,
        }
    }

    pub fn to_hex_rgb(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }

    pub fn to_hex_string(self) -> String {
        if self.a == 255 {
            self.to_hex_rgb()
        } else {
            format!("#{:02X}{:02X}{:02X}{:02X}", self.r, self.g, self.b, self.a)
        }
    }

    pub fn to_u32(self) -> u32 {
        ((self.r as u32) << 16) | ((self.g as u32) << 8) | (self.b as u32)
    }

    pub fn to_skia_color(self) -> tiny_skia::Color {
        tiny_skia::Color::from_rgba8(self.r, self.g, self.b, self.a)
    }

    pub fn with_alpha(self, a: u8) -> Self {
        Self { a, ..self }
    }

    pub fn is_light(self) -> bool {
        let lum = 0.2126 * (self.r as f32) + 0.7152 * (self.g as f32) + 0.0722 * (self.b as f32);
        lum > 155.0
    }
}

impl Serialize for HexColor {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_hex_string())
    }
}

impl<'de> Deserialize<'de> for HexColor {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        HexColor::from_hex(&s)
            .ok_or_else(|| serde::de::Error::custom(format!("Invalid hex color: {s}")))
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum BackgroundStyle {
    Solid {
        color: HexColor,
    },
    LinearGradient {
        start: HexColor,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        mid: Option<HexColor>,
        end: HexColor,
        angle_deg: f32,
    },
    MeshGlow {
        base: HexColor,
        glow_primary: HexColor,
        glow_secondary: HexColor,
        #[serde(default)]
        show_grid: bool,
    },
}

impl BackgroundStyle {
    pub fn primary_color(&self) -> HexColor {
        match self {
            Self::Solid { color } => *color,
            Self::LinearGradient { start, .. } => *start,
            Self::MeshGlow { base, .. } => *base,
        }
    }

    pub fn accent_color(&self) -> HexColor {
        match self {
            Self::Solid { color } => *color,
            Self::LinearGradient { end, .. } => *end,
            Self::MeshGlow { glow_primary, .. } => *glow_primary,
        }
    }

    pub fn is_light_surface(&self) -> bool {
        match self {
            Self::Solid { color } => color.is_light(),
            Self::LinearGradient { start, end, .. } => start.is_light() && end.is_light(),
            Self::MeshGlow { base, .. } => base.is_light(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DecorationStyle {
    #[default]
    None,
    DotMatrix,
    DiagonalStripes,
    ConcentricRings,
    CornerOrbs,
    BottomWave,
    GeometricSplit,
    GlowGrid,
}

impl DecorationStyle {
    pub const ALL: &'static [DecorationStyle] = &[
        Self::None,
        Self::DotMatrix,
        Self::DiagonalStripes,
        Self::ConcentricRings,
        Self::CornerOrbs,
        Self::BottomWave,
        Self::GeometricSplit,
        Self::GlowGrid,
    ];

    pub fn label(self, lang: UiLang) -> &'static str {
        match self {
            Self::None => lang.pick("Trơn", "None"),
            Self::DotMatrix => lang.pick("Chấm bi", "Dots"),
            Self::DiagonalStripes => lang.pick("Sọc chéo", "Stripes"),
            Self::ConcentricRings => lang.pick("Vòng tròn", "Rings"),
            Self::CornerOrbs => lang.pick("Quả cầu", "Orbs"),
            Self::BottomWave => lang.pick("Sóng đáy", "Wave"),
            Self::GeometricSplit => lang.pick("Cắt chéo", "Split"),
            Self::GlowGrid => lang.pick("Lưới sáng", "Glow Grid"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SlideLayout {
    #[default]
    TextTop,
    TextBottom,
    DeviceOnly,
    TiltedLeft,
    TiltedRight,
    SplitLeft,
    SplitRight,
    HeroPeek,
}

impl SlideLayout {
    pub const ALL: &'static [SlideLayout] = &[
        Self::TextTop,
        Self::TextBottom,
        Self::DeviceOnly,
        Self::TiltedLeft,
        Self::TiltedRight,
        Self::SplitLeft,
        Self::SplitRight,
        Self::HeroPeek,
    ];

    pub fn label(self, lang: UiLang) -> &'static str {
        match self {
            Self::TextTop => lang.pick("Chữ trên", "Text Top"),
            Self::TextBottom => lang.pick("Chữ dưới", "Text Bottom"),
            Self::DeviceOnly => lang.pick("Chỉ máy", "Centered"),
            Self::TiltedLeft => lang.pick("Nghiêng trái", "Tilt Left"),
            Self::TiltedRight => lang.pick("Nghiêng phải", "Tilt Right"),
            Self::SplitLeft => lang.pick("Chữ trái", "Split Left"),
            Self::SplitRight => lang.pick("Chữ phải", "Split Right"),
            Self::HeroPeek => lang.pick("Cận cảnh", "Hero Peek"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShapeKind {
    #[default]
    GlowOrb,
    RoundedCard,
    Ring,
    StarBadge,
}

impl ShapeKind {
    pub const ALL: &'static [ShapeKind] = &[
        Self::GlowOrb,
        Self::RoundedCard,
        Self::Ring,
        Self::StarBadge,
    ];

    pub fn label(self, lang: UiLang) -> &'static str {
        match self {
            Self::GlowOrb => lang.pick("Ánh sáng", "Glow Orb"),
            Self::RoundedCard => lang.pick("Thẻ bo góc", "Card"),
            Self::Ring => lang.pick("Vòng nhẫn", "Ring"),
            Self::StarBadge => lang.pick("Ngôi sao", "Starburst"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum OverlayContent {
    BadgePill {
        text: String,
    },
    TextCallout {
        text: String,
        #[serde(default = "default_true")]
        show_card: bool,
    },
    MetricCard {
        value: String,
        label: String,
    },
    Shape {
        shape: ShapeKind,
    },
    ImageSticker {
        path: String,
    },
}

fn default_overlay_width() -> f32 {
    0.36
}
fn default_overlay_height() -> f32 {
    0.08
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DesignOverlay {
    pub id: String,
    pub content: OverlayContent,
    /// Normalized center X on the slide canvas (0.0..=1.0).
    pub x: f32,
    /// Normalized center Y on the slide canvas (0.0..=1.0).
    pub y: f32,
    #[serde(default = "default_overlay_width")]
    pub width: f32,
    #[serde(default = "default_overlay_height")]
    pub height: f32,
    #[serde(default)]
    pub rotation_deg: f32,
    #[serde(default = "default_one")]
    pub opacity: f32,
    #[serde(default = "default_badge_bg")]
    pub bg_color: HexColor,
    #[serde(default = "default_white")]
    pub text_color: HexColor,
    #[serde(default = "default_one")]
    pub font_scale: f32,
    #[serde(default = "default_true")]
    pub visible: bool,
}

impl DesignOverlay {
    pub fn display_label(&self, lang: UiLang) -> String {
        match &self.content {
            OverlayContent::BadgePill { text } => {
                let t = text.trim();
                if t.is_empty() {
                    lang.pick("Nhãn Pill", "Badge Pill").to_string()
                } else {
                    t.to_string()
                }
            }
            OverlayContent::TextCallout { text, .. } => {
                let t = text.lines().next().unwrap_or("").trim();
                if t.is_empty() {
                    lang.pick("Chữ nổi", "Callout").to_string()
                } else {
                    t.to_string()
                }
            }
            OverlayContent::MetricCard { value, label } => {
                if label.trim().is_empty() {
                    value.trim().to_string()
                } else {
                    format!("{} • {}", value.trim(), label.trim())
                }
            }
            OverlayContent::Shape { shape } => shape.label(lang).to_string(),
            OverlayContent::ImageSticker { path } => {
                if path.trim().is_empty() {
                    lang.pick("Sticker ảnh", "Image Sticker").to_string()
                } else {
                    Path::new(path)
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or("Sticker")
                        .to_string()
                }
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceFrameStyle {
    #[default]
    Auto,
    IPhoneTitaniumDark,
    IPhoneSilver,
    AndroidDark,
    AndroidLight,
    Frameless,
}

impl DeviceFrameStyle {
    pub const ALL: &'static [DeviceFrameStyle] = &[
        Self::Auto,
        Self::IPhoneTitaniumDark,
        Self::IPhoneSilver,
        Self::AndroidDark,
        Self::AndroidLight,
        Self::Frameless,
    ];

    pub fn label(self, lang: UiLang) -> &'static str {
        match self {
            Self::Auto => lang.pick("Tự động", "Auto"),
            Self::IPhoneTitaniumDark => lang.pick("iPhone Tối", "iPhone Dark"),
            Self::IPhoneSilver => lang.pick("iPhone Bạc", "iPhone Silver"),
            Self::AndroidDark => lang.pick("Android Tối", "Android Dark"),
            Self::AndroidLight => lang.pick("Android Sáng", "Android Light"),
            Self::Frameless => lang.pick("Không khung", "Frameless"),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct LocalizedSlideText {
    #[serde(default)]
    pub badge: String,
    #[serde(default)]
    pub headline: String,
    #[serde(default)]
    pub subtitle: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SlideConfig {
    pub id: String,
    #[serde(default)]
    pub screenshot_path: Option<String>,
    #[serde(default)]
    pub localized_screenshots: BTreeMap<String, String>,
    #[serde(default)]
    pub texts: BTreeMap<String, LocalizedSlideText>,
    pub background: BackgroundStyle,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background_image_path: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub localized_background_images: BTreeMap<String, String>,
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
    #[serde(default = "default_white")]
    pub headline_color: HexColor,
    #[serde(default = "default_subtitle_color")]
    pub subtitle_color: HexColor,
    #[serde(default = "default_badge_bg")]
    pub badge_bg: HexColor,
    #[serde(default = "default_white")]
    pub badge_text_color: HexColor,
    #[serde(default = "default_one")]
    pub headline_scale: f32,
    #[serde(default = "default_font_family")]
    pub font_family: String,
    #[serde(default = "default_true")]
    pub show_shadow: bool,
    #[serde(default)]
    pub overlays: Vec<DesignOverlay>,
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
fn default_white() -> HexColor {
    HexColor::WHITE
}
fn default_subtitle_color() -> HexColor {
    HexColor::rgba(226, 232, 240, 230)
}
fn default_badge_bg() -> HexColor {
    HexColor::rgba(255, 255, 255, 42)
}
fn default_font_family() -> String {
    "Sans-Serif".to_string()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BannerLayout {
    #[default]
    IconLeftPhoneRight,
    CenteredMinimal,
    PhoneLeftTextRight,
}

impl BannerLayout {
    pub const ALL: &'static [BannerLayout] = &[
        Self::IconLeftPhoneRight,
        Self::CenteredMinimal,
        Self::PhoneLeftTextRight,
    ];

    pub fn label(self, lang: UiLang) -> &'static str {
        match self {
            Self::IconLeftPhoneRight => lang.pick("Chữ trái • Máy phải", "Text Left • Phone Right"),
            Self::CenteredMinimal => lang.pick("Trung tâm tối giản", "Centered Minimal"),
            Self::PhoneLeftTextRight => lang.pick("Máy trái • Chữ phải", "Phone Left • Text Right"),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct LocalizedBannerText {
    #[serde(default)]
    pub badge: String,
    #[serde(default)]
    pub headline: String,
    #[serde(default)]
    pub tagline: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FeatureGraphicConfig {
    #[serde(default)]
    pub texts: BTreeMap<String, LocalizedBannerText>,
    pub background: BackgroundStyle,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background_image_path: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub localized_background_images: BTreeMap<String, String>,
    #[serde(default)]
    pub layout: BannerLayout,
    #[serde(default)]
    pub preview_screenshot_path: Option<String>,
    #[serde(default = "default_true")]
    pub show_icon: bool,
    #[serde(default = "default_true")]
    pub show_phone_preview: bool,
    #[serde(default)]
    pub show_safe_zone_guide: bool,
    #[serde(default = "default_white")]
    pub headline_color: HexColor,
    #[serde(default = "default_subtitle_color")]
    pub tagline_color: HexColor,
    #[serde(default = "default_badge_bg")]
    pub badge_bg: HexColor,
    #[serde(default = "default_white")]
    pub badge_text_color: HexColor,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AppIconConfig {
    #[serde(default)]
    pub source_path: Option<String>,
    #[serde(default = "default_icon_bg")]
    pub background_color: HexColor,
    #[serde(default = "default_icon_padding")]
    pub padding_pct: f32,
    #[serde(default = "default_true")]
    pub flatten_alpha_for_app_store: bool,
    #[serde(default = "default_icon_accent")]
    pub monogram_accent: HexColor,
}

fn default_icon_bg() -> HexColor {
    HexColor::rgb(26, 22, 64)
}
fn default_icon_accent() -> HexColor {
    HexColor::rgb(124, 58, 237)
}
fn default_icon_padding() -> f32 {
    12.0
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExportLayout {
    Standard,
    Fastlane,
    #[default]
    Both,
}

impl ExportLayout {
    pub const ALL: &'static [ExportLayout] = &[Self::Standard, Self::Fastlane, Self::Both];

    pub fn label(self, lang: UiLang) -> &'static str {
        match self {
            Self::Standard => lang.pick("Chuẩn (Standard)", "Standard"),
            Self::Fastlane => lang.pick("Fastlane", "Fastlane"),
            Self::Both => lang.pick("Cả hai (Both)", "Both"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[derive(Default)]
pub enum OutputFormat {
    #[default]
    Png,
    Jpeg { quality: u8 },
}


impl OutputFormat {
    pub fn extension(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg { .. } => "jpg",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Png => "PNG (24-bit)",
            Self::Jpeg { .. } => "JPEG (92%)",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExportConfig {
    #[serde(default = "default_output_dir")]
    pub output_dir: String,
    #[serde(default)]
    pub layout: ExportLayout,
    #[serde(default)]
    pub image_format: OutputFormat,
    #[serde(default = "default_true")]
    pub create_zip: bool,
    #[serde(default = "default_true")]
    pub include_screenshots: bool,
    #[serde(default = "default_true")]
    pub include_feature_graphic: bool,
    #[serde(default = "default_true")]
    pub include_app_store_icon: bool,
    #[serde(default = "default_true")]
    pub include_google_play_icon: bool,
    #[serde(default = "default_true")]
    pub include_ios_iconset: bool,
    #[serde(default = "default_true")]
    pub include_android_mipmap: bool,
    #[serde(default)]
    pub google_play_frameless_override: bool,
}

fn default_output_dir() -> String {
    "./dist/store_assets".to_string()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocaleEntry {
    pub code: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalizedStoreListing {
    #[serde(default)]
    pub app_store_name: String,
    #[serde(default)]
    pub app_store_subtitle: String,
    #[serde(default)]
    pub app_store_keywords: String,
    #[serde(default)]
    pub app_store_promotional_text: String,
    #[serde(default)]
    pub app_store_description: String,
    #[serde(default)]
    pub app_store_whats_new: String,
    #[serde(default)]
    pub play_title: String,
    #[serde(default)]
    pub play_short_description: String,
    #[serde(default)]
    pub play_full_description: String,
}

impl LocalizedStoreListing {
    pub fn has_google_play(&self) -> bool {
        !self.play_title.trim().is_empty()
            || !self.play_short_description.trim().is_empty()
            || !self.play_full_description.trim().is_empty()
    }

    pub fn has_app_store_info(&self) -> bool {
        !self.app_store_name.trim().is_empty() || !self.app_store_subtitle.trim().is_empty()
    }

    pub fn has_app_store_version(&self) -> bool {
        !self.app_store_keywords.trim().is_empty()
            || !self.app_store_promotional_text.trim().is_empty()
            || !self.app_store_description.trim().is_empty()
            || !self.app_store_whats_new.trim().is_empty()
    }

    pub fn is_empty(&self) -> bool {
        !self.has_google_play() && !self.has_app_store_info() && !self.has_app_store_version()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReleaseStatus {
    #[default]
    Draft,
    InReview,
    Released,
    Archived,
}

impl ReleaseStatus {
    pub const ALL: &'static [ReleaseStatus] = &[
        Self::Draft,
        Self::InReview,
        Self::Released,
        Self::Archived,
    ];

    pub fn code(&self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::InReview => "in_review",
            Self::Released => "released",
            Self::Archived => "archived",
        }
    }

    pub fn from_code(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "draft" => Some(Self::Draft),
            "in_review" | "in-review" | "review" => Some(Self::InReview),
            "released" | "live" | "published" => Some(Self::Released),
            "archived" | "archive" => Some(Self::Archived),
            _ => None,
        }
    }

    pub fn label(self, lang: UiLang) -> &'static str {
        match self {
            Self::Draft => lang.pick("Bản nháp", "Draft"),
            Self::InReview => lang.pick("Đang duyệt", "In Review"),
            Self::Released => lang.pick("Đã phát hành", "Released"),
            Self::Archived => lang.pick("Lưu trữ", "Archived"),
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Draft => Self::InReview,
            Self::InReview => Self::Released,
            Self::Released => Self::Archived,
            Self::Archived => Self::Draft,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VersionSnapshot {
    pub active_locale: String,
    #[serde(default)]
    pub locales: Vec<LocaleEntry>,
    #[serde(default)]
    pub enabled_targets: Vec<DeviceTarget>,
    #[serde(default)]
    pub slides: Vec<SlideConfig>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub store_listings: BTreeMap<String, LocalizedStoreListing>,
    pub feature_graphic: FeatureGraphicConfig,
    pub icon: AppIconConfig,
    pub export: ExportConfig,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AppVersionEntry {
    pub version: String,
    #[serde(default = "default_build_number")]
    pub build_number: String,
    #[serde(default)]
    pub status: ReleaseStatus,
    #[serde(default)]
    pub notes: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub apple_version_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub play_track: Option<String>,
    #[serde(default)]
    pub created_at: u64,
    #[serde(default)]
    pub updated_at: u64,
    pub snapshot: VersionSnapshot,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjectPlatformPreset {
    #[default]
    Both,
    AppStoreOnly,
    GooglePlayOnly,
}

impl ProjectPlatformPreset {
    pub const ALL: &'static [Self] = &[Self::Both, Self::AppStoreOnly, Self::GooglePlayOnly];

    pub fn includes_app_store(self) -> bool {
        matches!(self, Self::Both | Self::AppStoreOnly)
    }

    pub fn includes_google_play(self) -> bool {
        matches!(self, Self::Both | Self::GooglePlayOnly)
    }

    pub fn label(self, lang: UiLang) -> &'static str {
        match self {
            Self::Both => "iOS & Google Play",
            Self::AppStoreOnly => lang.pick("Chỉ iOS App Store", "iOS App Store Only"),
            Self::GooglePlayOnly => lang.pick("Chỉ Google Play", "Google Play Only"),
        }
    }

    pub fn short_badge(self) -> &'static str {
        match self {
            Self::Both => "iOS • Play",
            Self::AppStoreOnly => "iOS",
            Self::GooglePlayOnly => "Play",
        }
    }

    pub fn default_targets(self) -> Vec<DeviceTarget> {
        match self {
            Self::Both => vec![
                DeviceTarget::IosPhone63,
                DeviceTarget::IosPhone69,
                DeviceTarget::PlayPhonePortrait,
            ],
            Self::AppStoreOnly => vec![DeviceTarget::IosPhone63, DeviceTarget::IosPhone69],
            Self::GooglePlayOnly => vec![DeviceTarget::PlayPhonePortrait],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjectInitTemplate {
    #[default]
    StarterCopy,
    BlankMinimal,
}

impl ProjectInitTemplate {
    pub const ALL: &'static [Self] = &[Self::StarterCopy, Self::BlankMinimal];

    pub fn label(self, lang: UiLang) -> &'static str {
        match self {
            Self::StarterCopy => lang.pick(
                "Bộ mẫu khởi đầu (4 slides)",
                "Starter Template (4 slides)",
            ),
            Self::BlankMinimal => lang.pick("Dự án trống gọn nhẹ", "Clean Blank Project"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShipProject {
    #[serde(default = "default_schema_version")]
    pub schema_version: u32,
    pub app_name: String,
    #[serde(default)]
    pub bundle_id: String,
    #[serde(default = "default_app_version")]
    pub app_version: String,
    #[serde(default = "default_build_number")]
    pub build_number: String,
    #[serde(default)]
    pub target_platforms: ProjectPlatformPreset,
    #[serde(default = "default_locale")]
    pub active_locale: String,
    #[serde(default)]
    pub locales: Vec<LocaleEntry>,
    #[serde(default)]
    pub enabled_targets: Vec<DeviceTarget>,
    #[serde(default)]
    pub slides: Vec<SlideConfig>,
    #[serde(default)]
    pub custom_templates: Vec<crate::templates::DesignTemplate>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub store_listings: BTreeMap<String, LocalizedStoreListing>,
    pub feature_graphic: FeatureGraphicConfig,
    pub icon: AppIconConfig,
    pub export: ExportConfig,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub versions: Vec<AppVersionEntry>,
}

fn default_schema_version() -> u32 {
    CURRENT_SCHEMA_VERSION
}
fn default_app_version() -> String {
    "1.0.0".to_string()
}
fn default_build_number() -> String {
    "1".to_string()
}
fn default_locale() -> String {
    "en-US".to_string()
}

pub fn now_unix_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

impl ShipProject {
    pub fn demo_project() -> Self {
        let mut slide1_texts = BTreeMap::new();
        slide1_texts.insert(
            "vi".into(),
            LocalizedSlideText {
                badge: "RA MẮT 2026".into(),
                headline: "Quản lý công việc\nsiêu mượt mỗi ngày".into(),
                subtitle: "Lập kế hoạch, theo dõi tiến độ và cộng tác tức thì trên mọi thiết bị."
                    .into(),
            },
        );
        slide1_texts.insert(
            "en-US".into(),
            LocalizedSlideText {
                badge: "NEW IN 2026".into(),
                headline: "Plan your day\nwith total clarity".into(),
                subtitle: "Organize tasks, track focus streaks, and ship faster from anywhere."
                    .into(),
            },
        );

        let mut slide2_texts = BTreeMap::new();
        slide2_texts.insert(
            "vi".into(),
            LocalizedSlideText {
                badge: "ĐỒNG BỘ TỨC THÌ".into(),
                headline: "Báo cáo trực quan\ntheo thời gian thực".into(),
                subtitle: "Theo dõi KPI, biểu đồ năng suất và nhận cảnh báo thông minh.".into(),
            },
        );
        slide2_texts.insert(
            "en-US".into(),
            LocalizedSlideText {
                badge: "REAL-TIME SYNC".into(),
                headline: "Smart insights\nat a single glance".into(),
                subtitle: "Visual metrics, weekly velocity charts, and intelligent reminders."
                    .into(),
            },
        );

        let mut slide3_texts = BTreeMap::new();
        slide3_texts.insert(
            "vi".into(),
            LocalizedSlideText {
                badge: "TIẾT KIỆM THỜI GIAN".into(),
                headline: "Tự động hóa lịch\nvà nhắc nhở thông minh".into(),
                subtitle: "Hỗ trợ đầy đủ iPhone, iPad và Android — luôn sẵn sàng ngoại tuyến."
                    .into(),
            },
        );
        slide3_texts.insert(
            "en-US".into(),
            LocalizedSlideText {
                badge: "SAVE HOURS".into(),
                headline: "Automate schedules\n& smart reminders".into(),
                subtitle: "Built for iPhone, iPad, and Android — seamless offline mode included."
                    .into(),
            },
        );

        let mut slide4_texts = BTreeMap::new();
        slide4_texts.insert(
            "vi".into(),
            LocalizedSlideText {
                badge: "BẢO MẬT TỐI ĐA".into(),
                headline: "Dữ liệu riêng tư\nđồng bộ đa nền tảng".into(),
                subtitle: "Mã hóa đầu cuối, đăng nhập sinh trắc học và sao lưu tự động.".into(),
            },
        );
        slide4_texts.insert(
            "en-US".into(),
            LocalizedSlideText {
                badge: "PRIVACY FIRST".into(),
                headline: "Encrypted sync\nacross every device".into(),
                subtitle: "End-to-end encryption, biometric lock, and effortless cloud backup."
                    .into(),
            },
        );

        let mut banner_texts = BTreeMap::new();
        banner_texts.insert(
            "vi".into(),
            LocalizedBannerText {
                badge: "NĂNG SUẤT & TẬP TRUNG".into(),
                headline: "ShipApp Studio\nLàm việc thông minh hơn".into(),
                tagline: "Kế hoạch rõ ràng • Đồng bộ tức thì • Sẵn sàng đa nền tảng".into(),
            },
        );
        banner_texts.insert(
            "en-US".into(),
            LocalizedBannerText {
                badge: "PRODUCTIVITY".into(),
                headline: "ShipApp Studio\nWork with focus".into(),
                tagline: "Clear plans • Real-time sync • Built for every screen".into(),
            },
        );

        let make_slide = |id: &str,
                          texts: BTreeMap<String, LocalizedSlideText>,
                          bg: BackgroundStyle,
                          layout: SlideLayout,
                          headline_color: HexColor,
                          subtitle_color: HexColor,
                          badge_bg: HexColor,
                          badge_text_color: HexColor| SlideConfig {
            id: id.into(),
            screenshot_path: None,
            localized_screenshots: BTreeMap::new(),
            texts,
            background: bg,
            background_image_path: None,
            localized_background_images: BTreeMap::new(),
            decoration: DecorationStyle::None,
            layout,
            device_frame: DeviceFrameStyle::Auto,
            device_scale: 1.0,
            device_offset_x: 0.0,
            device_offset_y: 0.0,
            text_offset_y: 0.0,
            headline_color,
            subtitle_color,
            badge_bg,
            badge_text_color,
            headline_scale: 1.0,
            font_family: default_font_family(),
            show_shadow: true,
            overlays: Vec::new(),
        };

        let mut proj = Self {
            schema_version: CURRENT_SCHEMA_VERSION,
            app_name: "ShipApp".into(),
            bundle_id: "vn.haubn.shipapp".into(),
            app_version: default_app_version(),
            build_number: default_build_number(),
            target_platforms: ProjectPlatformPreset::Both,
            active_locale: "en-US".into(),
            locales: vec![
                LocaleEntry {
                    code: "en-US".into(),
                    name: "English (US)".into(),
                },
                LocaleEntry {
                    code: "vi".into(),
                    name: "Tiếng Việt".into(),
                },
            ],
            enabled_targets: vec![
                DeviceTarget::IosPhone63,
                DeviceTarget::IosPhone69,
                DeviceTarget::PlayPhonePortrait,
            ],
            custom_templates: Vec::new(),
            store_listings: BTreeMap::new(),
            slides: vec![
                make_slide(
                    "slide_01",
                    slide1_texts,
                    BackgroundStyle::MeshGlow {
                        base: HexColor::rgb(13, 12, 34),
                        glow_primary: HexColor::rgb(124, 58, 237),
                        glow_secondary: HexColor::rgb(14, 165, 233),
                        show_grid: true,
                    },
                    SlideLayout::TextTop,
                    HexColor::WHITE,
                    HexColor::rgba(226, 232, 240, 230),
                    HexColor::rgba(139, 92, 246, 90),
                    HexColor::rgb(237, 233, 254),
                ),
                make_slide(
                    "slide_02",
                    slide2_texts,
                    BackgroundStyle::LinearGradient {
                        start: HexColor::rgb(15, 23, 42),
                        mid: Some(HexColor::rgb(30, 58, 138)),
                        end: HexColor::rgb(6, 182, 212),
                        angle_deg: 145.0,
                    },
                    SlideLayout::TiltedRight,
                    HexColor::WHITE,
                    HexColor::rgba(224, 242, 254, 230),
                    HexColor::rgba(255, 255, 255, 42),
                    HexColor::WHITE,
                ),
                make_slide(
                    "slide_03",
                    slide3_texts,
                    BackgroundStyle::LinearGradient {
                        start: HexColor::rgb(6, 78, 59),
                        mid: Some(HexColor::rgb(4, 120, 87)),
                        end: HexColor::rgb(16, 185, 129),
                        angle_deg: 160.0,
                    },
                    SlideLayout::TextBottom,
                    HexColor::WHITE,
                    HexColor::rgba(209, 250, 229, 235),
                    HexColor::rgba(255, 255, 255, 42),
                    HexColor::WHITE,
                ),
                make_slide(
                    "slide_04",
                    slide4_texts,
                    BackgroundStyle::MeshGlow {
                        base: HexColor::rgb(24, 24, 38),
                        glow_primary: HexColor::rgb(244, 63, 94),
                        glow_secondary: HexColor::rgb(249, 115, 22),
                        show_grid: false,
                    },
                    SlideLayout::TiltedLeft,
                    HexColor::WHITE,
                    HexColor::rgba(255, 237, 213, 230),
                    HexColor::rgba(249, 115, 22, 95),
                    HexColor::WHITE,
                ),
            ],
            feature_graphic: FeatureGraphicConfig {
                texts: banner_texts,
                background: BackgroundStyle::MeshGlow {
                    base: HexColor::rgb(13, 12, 34),
                    glow_primary: HexColor::rgb(124, 58, 237),
                    glow_secondary: HexColor::rgb(14, 165, 233),
                    show_grid: true,
                },
                layout: BannerLayout::IconLeftPhoneRight,
                background_image_path: None,
                localized_background_images: BTreeMap::new(),
                preview_screenshot_path: None,
                show_icon: true,
                show_phone_preview: true,
                show_safe_zone_guide: true,
                headline_color: HexColor::WHITE,
                tagline_color: HexColor::rgba(226, 232, 240, 235),
                badge_bg: HexColor::rgba(139, 92, 246, 95),
                badge_text_color: HexColor::rgb(237, 233, 254),
            },
            icon: AppIconConfig {
                source_path: None,
                background_color: HexColor::rgb(26, 22, 64),
                padding_pct: 12.0,
                flatten_alpha_for_app_store: true,
                monogram_accent: HexColor::rgb(124, 58, 237),
            },
            export: ExportConfig {
                output_dir: default_output_dir(),
                layout: ExportLayout::Both,
                image_format: OutputFormat::Png,
                create_zip: true,
                include_screenshots: true,
                include_feature_graphic: true,
                include_app_store_icon: true,
                include_google_play_icon: true,
                include_ios_iconset: true,
                include_android_mipmap: true,
                google_play_frameless_override: false,
            },
            versions: Vec::new(),
        };
        proj.ensure_active_version_entry();
        proj
    }

    pub fn demo_project_for_locale(locale: &str) -> Self {
        let trimmed = locale.trim();
        let (code, name) = if let Some(spec) = crate::specs::find_store_locale(trimmed) {
            (spec.code.to_string(), spec.native_name.to_string())
        } else {
            (trimmed.to_string(), trimmed.to_string())
        };
        let mut proj = Self::demo_project();
        if code.is_empty() || code == "en-US" {
            return proj;
        }
        if code == "vi" {
            if let Some(pos) = proj.locales.iter().position(|l| l.code == "vi") {
                let entry = proj.locales.remove(pos);
                proj.locales.insert(0, entry);
            }
            proj.active_locale = "vi".into();
            proj.sync_active_to_versions();
            return proj;
        }
        proj.locales.retain(|l| l.code != "vi");
        if !proj.locales.iter().any(|l| l.code == code) {
            proj.locales.insert(0, LocaleEntry {
                code: code.clone(),
                name,
            });
        }
        proj.active_locale = code.clone();
        proj.fill_starter_copy_for_locale(&code);
        proj.sync_active_to_versions();
        proj
    }

    pub fn apply_platform_preset(&mut self, preset: ProjectPlatformPreset) {
        self.target_platforms = preset;
        self.enabled_targets = preset.default_targets();
        self.export.include_app_store_icon = preset.includes_app_store();
        self.export.include_ios_iconset = preset.includes_app_store();
        self.export.include_google_play_icon = preset.includes_google_play();
        self.export.include_feature_graphic = preset.includes_google_play();
        self.export.include_android_mipmap = preset.includes_google_play();
    }

    pub fn new_configured(
        app_name: &str,
        bundle_id: &str,
        version: &str,
        build_number: &str,
        primary_locale: &str,
        platforms: ProjectPlatformPreset,
        template: ProjectInitTemplate,
    ) -> Self {
        let name = app_name.trim();
        let trimmed_loc = primary_locale.trim();
        let (loc_code, loc_name) = if let Some(spec) = crate::specs::find_store_locale(trimmed_loc) {
            (spec.code.to_string(), spec.native_name.to_string())
        } else if trimmed_loc.is_empty() {
            ("en-US".to_string(), "English (US)".to_string())
        } else {
            (trimmed_loc.to_string(), trimmed_loc.to_string())
        };
        let ver = if version.trim().is_empty() {
            "1.0.0".to_string()
        } else {
            version.trim().to_string()
        };
        let build = if build_number.trim().is_empty() {
            "1".to_string()
        } else {
            build_number.trim().to_string()
        };

        let mut project = match template {
            ProjectInitTemplate::StarterCopy => {
                let mut proj = Self::demo_project_for_locale(&loc_code);
                proj.app_name = name.to_string();
                proj.bundle_id = bundle_id.trim().to_string();
                proj.app_version = ver;
                proj.build_number = build;
                let locales_list: Vec<String> =
                    proj.locales.iter().map(|l| l.code.clone()).collect();
                proj.feature_graphic.texts.clear();
                for lc in locales_list {
                    proj.feature_graphic
                        .texts
                        .insert(lc.clone(), starter_banner_text(&lc, name));
                }
                proj
            }
            ProjectInitTemplate::BlankMinimal => {
                let mut proj = Self::demo_project();
                proj.app_name = name.to_string();
                proj.bundle_id = bundle_id.trim().to_string();
                proj.app_version = ver;
                proj.build_number = build;
                proj.active_locale = loc_code.clone();
                proj.locales = vec![LocaleEntry {
                    code: loc_code.clone(),
                    name: loc_name,
                }];
                proj.store_listings.clear();
                proj.custom_templates.clear();

                let slide_count = if platforms.includes_google_play() {
                    2
                } else {
                    1
                };
                let mut slides = Vec::with_capacity(slide_count);
                for idx in 0..slide_count {
                    let mut texts = BTreeMap::new();
                    texts.insert(
                        loc_code.clone(),
                        LocalizedSlideText {
                            badge: String::new(),
                            headline: if idx == 0 {
                                name.to_string()
                            } else {
                                String::new()
                            },
                            subtitle: String::new(),
                        },
                    );
                    let background = if idx == 0 {
                        BackgroundStyle::MeshGlow {
                            base: HexColor::rgb(13, 12, 34),
                            glow_primary: HexColor::rgb(124, 58, 237),
                            glow_secondary: HexColor::rgb(14, 165, 233),
                            show_grid: true,
                        }
                    } else {
                        BackgroundStyle::LinearGradient {
                            start: HexColor::rgb(15, 23, 42),
                            mid: Some(HexColor::rgb(30, 58, 138)),
                            end: HexColor::rgb(6, 182, 212),
                            angle_deg: 145.0,
                        }
                    };
                    slides.push(SlideConfig {
                        id: format!("slide_{:02}", idx + 1),
                        screenshot_path: None,
                        localized_screenshots: BTreeMap::new(),
                        texts,
                        background,
                        background_image_path: None,
                        localized_background_images: BTreeMap::new(),
                        decoration: DecorationStyle::None,
                        layout: SlideLayout::TextTop,
                        device_frame: DeviceFrameStyle::Auto,
                        device_scale: 1.0,
                        device_offset_x: 0.0,
                        device_offset_y: 0.0,
                        text_offset_y: 0.0,
                        headline_color: HexColor::WHITE,
                        subtitle_color: default_subtitle_color(),
                        badge_bg: HexColor::rgba(139, 92, 246, 90),
                        badge_text_color: HexColor::rgb(237, 233, 254),
                        headline_scale: 1.0,
                        font_family: default_font_family(),
                        show_shadow: true,
                        overlays: Vec::new(),
                    });
                }
                proj.slides = slides;
                proj.feature_graphic.texts.clear();
                proj.feature_graphic.texts.insert(
                    loc_code,
                    LocalizedBannerText {
                        badge: String::new(),
                        headline: name.to_string(),
                        tagline: String::new(),
                    },
                );
                proj
            }
        };

        project.apply_platform_preset(platforms);
        project.versions.clear();
        project.ensure_active_version_entry();
        project
    }

    pub fn app_slug(&self) -> String {
        let s: String = self
            .app_name
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() {
                    c.to_ascii_lowercase()
                } else {
                    '_'
                }
            })
            .collect();
        let trimmed = s.trim_matches('_');
        if trimmed.is_empty() {
            "shipapp".to_string()
        } else {
            trimmed.to_string()
        }
    }

    pub fn resolve_slide_text(&self, slide_idx: usize, locale: &str) -> LocalizedSlideText {
        let Some(slide) = self.slides.get(slide_idx) else {
            return LocalizedSlideText::default();
        };
        if let Some(t) = slide.texts.get(locale)
            && (!t.headline.is_empty() || !t.subtitle.is_empty() || !t.badge.is_empty()) {
                return t.clone();
            }
        if let Some(first_locale) = self.locales.first()
            && let Some(t) = slide.texts.get(&first_locale.code) {
                return t.clone();
            }
        slide.texts.values().next().cloned().unwrap_or_default()
    }

    pub fn resolve_banner_text(&self, locale: &str) -> LocalizedBannerText {
        if let Some(t) = self.feature_graphic.texts.get(locale)
            && (!t.headline.is_empty() || !t.tagline.is_empty() || !t.badge.is_empty()) {
                return t.clone();
            }
        if let Some(first_locale) = self.locales.first()
            && let Some(t) = self.feature_graphic.texts.get(&first_locale.code) {
                return t.clone();
            }
        self.feature_graphic
            .texts
            .values()
            .next()
            .cloned()
            .unwrap_or_default()
    }

    pub fn resolve_slide_screenshot(
        &self,
        slide_idx: usize,
        locale: &str,
        project_dir: Option<&Path>,
    ) -> Option<PathBuf> {
        let slide = self.slides.get(slide_idx)?;
        let raw = slide
            .localized_screenshots
            .get(locale)
            .filter(|s| !s.trim().is_empty())
            .or_else(|| slide.screenshot_path.as_ref().filter(|s| !s.trim().is_empty()))?;
        Some(resolve_asset_path(raw, project_dir))
    }

    pub fn store_listing_for_locale(&self, locale: &str) -> Option<&LocalizedStoreListing> {
        if let Some(exact) = self.store_listings.get(locale) {
            return Some(exact);
        }
        self.store_listings
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(locale))
            .map(|(_, v)| v)
    }

    pub fn resolve_slide_background_image(
        &self,
        slide_idx: usize,
        locale: &str,
        project_dir: Option<&Path>,
    ) -> Option<PathBuf> {
        let slide = self.slides.get(slide_idx)?;
        let raw = slide
            .localized_background_images
            .get(locale)
            .filter(|s| !s.trim().is_empty())
            .or_else(|| {
                slide
                    .background_image_path
                    .as_ref()
                    .filter(|s| !s.trim().is_empty())
            })?;
        Some(resolve_asset_path(raw, project_dir))
    }

    pub fn resolve_feature_background_image(
        &self,
        locale: &str,
        project_dir: Option<&Path>,
    ) -> Option<PathBuf> {
        let raw = self
            .feature_graphic
            .localized_background_images
            .get(locale)
            .filter(|s| !s.trim().is_empty())
            .or_else(|| {
                self.feature_graphic
                    .background_image_path
                    .as_ref()
                    .filter(|s| !s.trim().is_empty())
            })?;
        Some(resolve_asset_path(raw, project_dir))
    }

    pub fn ensure_locale(&mut self, code: &str, name: &str) {
        let code = code.trim();
        if code.is_empty() {
            return;
        }
        if !self.locales.iter().any(|l| l.code == code) {
            self.locales.push(LocaleEntry {
                code: code.to_string(),
                name: if name.trim().is_empty() {
                    code.to_string()
                } else {
                    name.trim().to_string()
                },
            });
        }
        for slide in &mut self.slides {
            slide.texts.entry(code.to_string()).or_default();
        }
        self.feature_graphic
            .texts
            .entry(code.to_string())
            .or_default();
    }

    pub fn fill_starter_copy_for_locale(&mut self, code: &str) {
        let code = code.trim();
        if code.is_empty() {
            return;
        }
        for (idx, slide) in self.slides.iter_mut().enumerate() {
            let entry = slide.texts.entry(code.to_string()).or_default();
            if entry.headline.trim().is_empty()
                && entry.subtitle.trim().is_empty()
                && entry.badge.trim().is_empty()
            {
                *entry = starter_slide_text(code, idx);
            }
        }
        let fg_entry = self
            .feature_graphic
            .texts
            .entry(code.to_string())
            .or_default();
        if fg_entry.headline.trim().is_empty()
            && fg_entry.tagline.trim().is_empty()
            && fg_entry.badge.trim().is_empty()
        {
            *fg_entry = starter_banner_text(code, &self.app_name);
        }
    }

    pub fn ensure_locale_with_starter(&mut self, code: &str, name: &str) {
        self.ensure_locale(code, name);
        self.fill_starter_copy_for_locale(code);
    }

    pub fn remove_locale(&mut self, code: &str) -> bool {
        if self.locales.len() <= 1 {
            return false;
        }
        let before = self.locales.len();
        self.locales.retain(|l| l.code != code);
        if self.locales.len() == before {
            return false;
        }
        self.store_listings.remove(code);
        for slide in &mut self.slides {
            slide.localized_background_images.remove(code);
        }
        self.feature_graphic
            .localized_background_images
            .remove(code);
        if self.active_locale == code
            && let Some(first) = self.locales.first() {
                self.active_locale = first.code.clone();
            }
        true
    }

    pub fn add_slide(&mut self) -> usize {
        let next_num = self.slides.len() + 1;
        let id = format!("slide_{next_num:02}");
        let mut texts = BTreeMap::new();
        for loc in &self.locales {
            texts.insert(loc.code.clone(), starter_slide_text(&loc.code, next_num - 1));
        }

        let base_style = self
            .slides
            .last()
            .map(|s| s.background.clone())
            .unwrap_or(BackgroundStyle::MeshGlow {
                base: HexColor::rgb(13, 12, 34),
                glow_primary: HexColor::rgb(124, 58, 237),
                glow_secondary: HexColor::rgb(14, 165, 233),
                show_grid: true,
            });
        let (h_col, s_col, b_bg, b_txt) = self
            .slides
            .last()
            .map(|s| (s.headline_color, s.subtitle_color, s.badge_bg, s.badge_text_color))
            .unwrap_or((
                HexColor::WHITE,
                default_subtitle_color(),
                default_badge_bg(),
                HexColor::WHITE,
            ));

        self.slides.push(SlideConfig {
            id,
            screenshot_path: None,
            localized_screenshots: BTreeMap::new(),
            texts,
            background: base_style,
            background_image_path: None,
            localized_background_images: BTreeMap::new(),
            decoration: DecorationStyle::None,
            layout: SlideLayout::TextTop,
            device_frame: DeviceFrameStyle::Auto,
            device_scale: 1.0,
            device_offset_x: 0.0,
            device_offset_y: 0.0,
            text_offset_y: 0.0,
            headline_color: h_col,
            subtitle_color: s_col,
            badge_bg: b_bg,
            badge_text_color: b_txt,
            headline_scale: 1.0,
            font_family: default_font_family(),
            show_shadow: true,
            overlays: Vec::new(),
        });
        self.slides.len() - 1
    }

    pub fn duplicate_slide(&mut self, index: usize) -> Option<usize> {
        let mut cloned = self.slides.get(index)?.clone();
        cloned.id = format!("slide_{:02}_copy", self.slides.len() + 1);
        let insert_at = index + 1;
        self.slides.insert(insert_at, cloned);
        Some(insert_at)
    }

    pub fn toggle_target(&mut self, target: DeviceTarget) {
        if let Some(pos) = self.enabled_targets.iter().position(|&t| t == target) {
            self.enabled_targets.remove(pos);
        } else {
            self.enabled_targets.push(target);
        }
    }

    pub fn is_target_enabled(&self, target: DeviceTarget) -> bool {
        self.enabled_targets.contains(&target)
    }

    pub fn locale_headline_coverage(&self, locale: &str) -> (usize, usize) {
        let total = self.slides.len();
        let filled = self
            .slides
            .iter()
            .filter(|s| {
                s.texts
                    .get(locale)
                    .is_some_and(|t| !t.headline.trim().is_empty())
            })
            .count();
        (filled, total)
    }

    pub fn apply_slide_style_to_all(&mut self, source_idx: usize) {
        let Some(src) = self.slides.get(source_idx).cloned() else {
            return;
        };
        for (idx, slide) in self.slides.iter_mut().enumerate() {
            if idx == source_idx {
                continue;
            }
            slide.background = src.background.clone();
            slide.decoration = src.decoration;
            slide.device_offset_x = src.device_offset_x;
            slide.text_offset_y = src.text_offset_y;
            slide.headline_color = src.headline_color;
            slide.subtitle_color = src.subtitle_color;
            slide.badge_bg = src.badge_bg;
            slide.badge_text_color = src.badge_text_color;
            slide.device_frame = src.device_frame;
            slide.show_shadow = src.show_shadow;
            slide.font_family = src.font_family.clone();
        }
    }

    pub fn capture_snapshot(&self) -> VersionSnapshot {
        VersionSnapshot {
            active_locale: self.active_locale.clone(),
            locales: self.locales.clone(),
            enabled_targets: self.enabled_targets.clone(),
            slides: self.slides.clone(),
            store_listings: self.store_listings.clone(),
            feature_graphic: self.feature_graphic.clone(),
            icon: self.icon.clone(),
            export: self.export.clone(),
        }
    }

    pub fn apply_snapshot(&mut self, snap: &VersionSnapshot) {
        self.active_locale = snap.active_locale.clone();
        self.locales = snap.locales.clone();
        self.enabled_targets = snap.enabled_targets.clone();
        self.slides = snap.slides.clone();
        self.store_listings = snap.store_listings.clone();
        self.feature_graphic = snap.feature_graphic.clone();
        self.icon = snap.icon.clone();
        self.export = snap.export.clone();
    }

    pub fn ensure_active_version_entry(&mut self) {
        if self.app_version.trim().is_empty() {
            self.app_version = default_app_version();
        }
        if self.build_number.trim().is_empty() {
            self.build_number = default_build_number();
        }
        let active = self.app_version.clone();
        if !self
            .versions
            .iter()
            .any(|v| v.version.eq_ignore_ascii_case(&active))
        {
            let now = now_unix_secs();
            let snap = self.capture_snapshot();
            self.versions.push(AppVersionEntry {
                version: active,
                build_number: self.build_number.clone(),
                status: ReleaseStatus::Draft,
                notes: String::new(),
                apple_version_id: None,
                play_track: None,
                created_at: now,
                updated_at: now,
                snapshot: snap,
            });
        }
    }

    pub fn sync_active_to_versions(&mut self) {
        self.ensure_active_version_entry();
        let active = self.app_version.clone();
        let build = self.build_number.clone();
        let snap = self.capture_snapshot();
        let now = now_unix_secs();
        if let Some(entry) = self
            .versions
            .iter_mut()
            .find(|v| v.version.eq_ignore_ascii_case(&active))
        {
            entry.build_number = build;
            entry.snapshot = snap;
            entry.updated_at = now;
        }
    }

    pub fn active_version_entry(&self) -> Option<&AppVersionEntry> {
        self.versions
            .iter()
            .find(|v| v.version.eq_ignore_ascii_case(&self.app_version))
    }

    pub fn active_version_entry_mut(&mut self) -> Option<&mut AppVersionEntry> {
        let active = self.app_version.clone();
        self.versions
            .iter_mut()
            .find(|v| v.version.eq_ignore_ascii_case(&active))
    }

    pub fn suggest_next_version(&self) -> (String, String) {
        let max_build = self
            .versions
            .iter()
            .filter_map(|v| v.build_number.trim().parse::<u64>().ok())
            .chain(self.build_number.trim().parse::<u64>().ok())
            .max();
        let next_build = max_build.map(|n| (n + 1).to_string()).unwrap_or_else(|| "2".to_string());

        let base = self.app_version.trim();
        let parts: Vec<&str> = base.split('.').collect();
        let (major, mut minor, patch) = if parts.len() >= 2 {
            let maj = parts[0].parse::<u64>().unwrap_or(1);
            let min = parts[1].parse::<u64>().unwrap_or(0);
            let pat = parts
                .get(2)
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(0);
            (maj, min + 1, if parts.len() >= 3 { 0 } else { pat })
        } else {
            (1, 1, 0)
        };
        let mut candidate = format!("{major}.{minor}.{patch}");
        while self
            .versions
            .iter()
            .any(|v| v.version.eq_ignore_ascii_case(&candidate))
        {
            minor += 1;
            candidate = format!("{major}.{minor}.{patch}");
        }
        (candidate, next_build)
    }

    pub fn create_version(
        &mut self,
        version: &str,
        build_number: &str,
        notes: &str,
        clone_from: Option<&str>,
    ) -> anyhow::Result<()> {
        let ver = version.trim();
        if ver.is_empty() {
            anyhow::bail!("Version string cannot be empty");
        }
        self.sync_active_to_versions();
        if self
            .versions
            .iter()
            .any(|v| v.version.eq_ignore_ascii_case(ver))
        {
            anyhow::bail!("Version '{ver}' already exists in this project");
        }

        let build = if build_number.trim().is_empty() {
            self.suggest_next_version().1
        } else {
            build_number.trim().to_string()
        };

        let base_snapshot = match clone_from.map(str::trim).filter(|s| !s.is_empty()) {
            Some("__blank__") => {
                let fresh = Self::demo_project_for_locale(&self.active_locale);
                fresh.capture_snapshot()
            }
            Some(src_ver) => self
                .versions
                .iter()
                .find(|v| v.version.eq_ignore_ascii_case(src_ver))
                .map(|v| v.snapshot.clone())
                .ok_or_else(|| anyhow::anyhow!("Source version '{src_ver}' not found"))?,
            None => self.capture_snapshot(),
        };

        let now = now_unix_secs();
        self.versions.push(AppVersionEntry {
            version: ver.to_string(),
            build_number: build.clone(),
            status: ReleaseStatus::Draft,
            notes: notes.trim().to_string(),
            apple_version_id: None,
            play_track: None,
            created_at: now,
            updated_at: now,
            snapshot: base_snapshot.clone(),
        });
        self.app_version = ver.to_string();
        self.build_number = build;
        self.apply_snapshot(&base_snapshot);
        Ok(())
    }

    pub fn switch_version(&mut self, version: &str) -> anyhow::Result<()> {
        let target = version.trim();
        self.sync_active_to_versions();
        let entry = self
            .versions
            .iter()
            .find(|v| v.version.eq_ignore_ascii_case(target))
            .cloned()
            .ok_or_else(|| anyhow::anyhow!("Version '{target}' not found"))?;
        self.app_version = entry.version;
        self.build_number = entry.build_number;
        self.apply_snapshot(&entry.snapshot);
        Ok(())
    }

    pub fn duplicate_version(
        &mut self,
        source_version: &str,
        new_version: &str,
        new_build: &str,
    ) -> anyhow::Result<()> {
        self.create_version(new_version, new_build, "", Some(source_version))
    }

    pub fn delete_version(&mut self, version: &str) -> anyhow::Result<()> {
        self.sync_active_to_versions();
        if self.versions.len() <= 1 {
            anyhow::bail!("Cannot delete the last remaining version of a project");
        }
        let target = version.trim();
        let Some(pos) = self
            .versions
            .iter()
            .position(|v| v.version.eq_ignore_ascii_case(target))
        else {
            anyhow::bail!("Version '{target}' not found");
        };
        let was_active = self.versions[pos]
            .version
            .eq_ignore_ascii_case(&self.app_version);
        self.versions.remove(pos);
        if was_active
            && let Some(fallback) = self.versions.last().cloned()
        {
            self.app_version = fallback.version;
            self.build_number = fallback.build_number;
            self.apply_snapshot(&fallback.snapshot);
        }
        Ok(())
    }

    pub fn update_version_meta(
        &mut self,
        version: &str,
        build_number: Option<&str>,
        status: Option<ReleaseStatus>,
        notes: Option<&str>,
        apple_version_id: Option<Option<String>>,
        play_track: Option<Option<String>>,
    ) -> anyhow::Result<()> {
        self.ensure_active_version_entry();
        let target = version.trim();
        let is_active = target.eq_ignore_ascii_case(&self.app_version);
        let entry = self
            .versions
            .iter_mut()
            .find(|v| v.version.eq_ignore_ascii_case(target))
            .ok_or_else(|| anyhow::anyhow!("Version '{target}' not found"))?;
        if let Some(b) = build_number {
            let trimmed = b.trim();
            if !trimmed.is_empty() {
                entry.build_number = trimmed.to_string();
                if is_active {
                    self.build_number = trimmed.to_string();
                }
            }
        }
        if let Some(st) = status {
            entry.status = st;
        }
        if let Some(n) = notes {
            entry.notes = n.to_string();
        }
        if let Some(vid_opt) = apple_version_id {
            entry.apple_version_id = vid_opt
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
        }
        if let Some(track_opt) = play_track {
            entry.play_track = track_opt
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
        }
        entry.updated_at = now_unix_secs();
        Ok(())
    }

    pub fn rename_version(&mut self, old_version: &str, new_version: &str) -> anyhow::Result<()> {
        self.ensure_active_version_entry();
        let old_t = old_version.trim();
        let new_t = new_version.trim();
        if new_t.is_empty() {
            anyhow::bail!("New version string cannot be empty");
        }
        if old_t.eq_ignore_ascii_case(new_t) {
            return Ok(());
        }
        if self
            .versions
            .iter()
            .any(|v| v.version.eq_ignore_ascii_case(new_t))
        {
            anyhow::bail!("Version '{new_t}' already exists");
        }
        let is_active = old_t.eq_ignore_ascii_case(&self.app_version);
        let entry = self
            .versions
            .iter_mut()
            .find(|v| v.version.eq_ignore_ascii_case(old_t))
            .ok_or_else(|| anyhow::anyhow!("Version '{old_t}' not found"))?;
        entry.version = new_t.to_string();
        entry.updated_at = now_unix_secs();
        if is_active {
            self.app_version = new_t.to_string();
        }
        Ok(())
    }
}

/// Generates natural, App Store / Google Play ready starter slide copy
/// for all 32 popular locales, rotating messaging by slide index.
pub fn starter_slide_text(locale: &str, slide_index: usize) -> LocalizedSlideText {
    let lower = locale.trim().to_ascii_lowercase().replace('_', "-");
    let variant = slide_index % 4;
    let (badge, headline, subtitle) = match lower.as_str() {
        l if l.starts_with("vi") => match variant {
            0 => ("RA MẮT 2026", "Quản lý công việc\nsiêu mượt mỗi ngày", "Lập kế hoạch, theo dõi tiến độ và cộng tác tức thì."),
            1 => ("ĐỒNG BỘ TỨC THÌ", "Báo cáo trực quan\ntheo thời gian thực", "Biểu đồ năng suất rõ nét và nhắc nhở thông minh."),
            2 => ("BẢO MẬT CAO", "Dữ liệu luôn riêng tư\nvà an toàn tuyệt đối", "Mã hóa đầu cuối, sao lưu tự động trên đám mây."),
            _ => ("TỐI ƯU HIỆU SUẤT", "Hoàn thành mục tiêu\nnhanh gấp đôi", "Tự động hóa tác vụ lặp lại chỉ với một chạm."),
        },
        l if l.starts_with("zh-hant") || l.starts_with("zh-tw") || l.starts_with("zh-hk") => match variant {
            0 => ("2026 全新推出", "掌控每一天\n效率倍增", "規劃任務、追蹤進度，隨時隨地流暢協作。"),
            1 => ("即時同步", "數據一目了然\n掌握關鍵洞察", "視覺化圖表與智慧提醒，讓決策更快更準。"),
            2 => ("隱私安全", "端對端加密\n守護您的資料", "自動雲端備份，離線也能安心順暢使用。"),
            _ => ("極速體驗", "一鍵自動化\n專注重要目標", "簡化繁瑣流程，釋放更多寶貴時間。"),
        },
        l if l.starts_with("zh") => match variant {
            0 => ("2026 全新上线", "掌控每一天\n效率翻倍", "规划任务、追踪进度，随时随地流畅协作。"),
            1 => ("实时同步", "数据一目了然\n洞察关键趋势", "可视化图表与智能提醒，让决策更快更准。"),
            2 => ("隐私安全", "端到端加密\n守护你的数据", "自动云端备份，离线也能安心流畅使用。"),
            _ => ("极速体验", "一键自动化\n专注核心目标", "简化繁琐流程，释放更多宝贵时间。"),
        },
        l if l.starts_with("ja") => match variant {
            0 => ("2026年 新登場", "毎日をもっと\nスマートに整理", "タスク管理と進捗確認をいつでも快適に。"),
            1 => ("リアルタイム同期", "ひと目でわかる\n分析ダッシュボード", "視覚的なグラフとスマート通知で生産性向上。"),
            2 => ("高い安全性", "大切なデータを\nしっかり保護", "エンドツーエンド暗号化と自動バックアップ対応。"),
            _ => ("爆速ワークフロー", "ワンタップで自動化\n目標を最速達成", "面倒な作業を減らし、本当に大切なことに集中。"),
        },
        l if l.starts_with("ko") => match variant {
            0 => ("2026 신규 출시", "하루의 모든 일정을\n한눈에 관리하세요", "어디서나 빠르고 간편한 일정 및 협업 관리."),
            1 => ("실시간 동기화", "스마트한 인사이트\n바로 확인하기", "직관적인 차트와 맞춤 알림으로 생산성 극대화."),
            2 => ("강력한 보안", "안전하게 보호되는\n나만의 데이터", "종단간 암호화와 자동 클라우드 백업 지원."),
            _ => ("빠른 워크플로우", "한 번의 터치로\n더 빠르게 완료", "반복 작업을 자동화하고 핵심 목표에 집중하세요."),
        },
        l if l.starts_with("es-mx") || l.starts_with("es-419") => match variant {
            0 => ("NUEVO EN 2026", "Organiza tu día\ncon total claridad", "Planifica tareas, mide avances y avanza sin límites."),
            1 => ("SYNC EN VIVO", "Métricas claras\nen un solo vistazo", "Gráficos visuales y recordatorios inteligentes."),
            2 => ("PRIVACIDAD", "Tus datos siempre\nprotegidos", "Cifrado seguro y respaldo automático en la nube."),
            _ => ("MÁS RÁPIDO", "Logra tus metas\nen la mitad de tiempo", "Automatiza tareas repetitivas con un solo toque."),
        },
        l if l.starts_with("es") => match variant {
            0 => ("NOVEDAD 2026", "Planifica tu día\ncon total claridad", "Organiza tareas, sigue tu progreso y colabora al instante."),
            1 => ("TIEMPO REAL", "Información clave\nde un vistazo", "Paneles visuales y alertas inteligentes cada semana."),
            2 => ("SEGURIDAD", "Privacidad total\nen cada dispositivo", "Cifrado de extremo a extremo y copia automática."),
            _ => ("PRODUCTIVIDAD", "Consigue más\nen menos tiempo", "Flujos ágiles diseñados para tu ritmo diario."),
        },
        l if l.starts_with("fr") => match variant {
            0 => ("NOUVEAU 2026", "Organisez vos journées\nsans effort", "Planifiez vos tâches et collaborez partout."),
            1 => ("SYNCHRO DIRECTE", "Vos indicateurs clés\nen un coup d’œil", "Graphiques clairs et rappels intelligents."),
            2 => ("CONFIDENTIALITÉ", "Vos données restent\n100 % protégées", "Chiffrement sécurisé et sauvegarde cloud auto."),
            _ => ("PERFORMANCE", "Atteignez vos objectifs\nplus rapidement", "Automatisez vos routines en un seul geste."),
        },
        l if l.starts_with("de") => match variant {
            0 => ("NEU IN 2026", "Deinen Tag klar\nund smart planen", "Aufgaben organisieren und Fortschritte live verfolgen."),
            1 => ("ECHTZEIT-SYNC", "Alle Kennzahlen\nauf einen Blick", "Anschauliche Diagramme und clevere Erinnerungen."),
            2 => ("DATENSCHUTZ", "Deine Daten sind\njederzeit geschützt", "Ende-zu-Ende-Verschlüsselung & Cloud-Backup."),
            _ => ("EFFIZIENZ", "Ziele doppelt\nso schnell erreichen", "Wiederkehrende Schritte mit einem Tipp automatisieren."),
        },
        l if l.starts_with("pt") => match variant {
            0 => ("NOVO EM 2026", "Planeje seu dia\ncom total clareza", "Organize tarefas, acompanhe metas e evolua rápido."),
            1 => ("TEMPO REAL", "Indicadores claros\nem um só lugar", "Gráficos visuais e alertas inteligentes para você."),
            2 => ("SEGURANÇA", "Seus dados sempre\nprivados e seguros", "Criptografia avançada e backup automático na nuvem."),
            _ => ("ALTA PERFORMANCE", "Entregue mais\nem menos tempo", "Automatize rotinas com apenas um toque."),
        },
        l if l.starts_with("it") => match variant {
            0 => ("NOVITÀ 2026", "Organizza la giornata\ncon semplicità", "Pianifica attività e collabora ovunque ti trovi."),
            1 => ("SYNC IMMEDIATO", "Tutti i tuoi dati\na colpo d’occhio", "Grafici chiari e promemoria intelligenti."),
            2 => ("PRIVACY TOTALE", "I tuoi dati sono\nsempre al sicuro", "Crittografia avanzata e backup automatico."),
            _ => ("PIÙ VELOCE", "Raggiungi gli obiettivi\ncon un tocco", "Automatizza il lavoro ripetitivo ogni giorno."),
        },
        l if l.starts_with("ru") => match variant {
            0 => ("НОВИНКА 2026", "Планируйте день\nлегко и чётко", "Задачи, прогресс и командная работа в одном месте."),
            1 => ("ОНЛАЙН-СИНК", "Наглядная аналитика\nс первого взгляда", "Графики продуктивности и умные напоминания."),
            2 => ("БЕЗОПАСНОСТЬ", "Ваши данные всегда\nпод защитой", "Шифрование и автоматическое облачное копирование."),
            _ => ("ЭФФЕКТИВНОСТЬ", "Достигайте целей\nвдвое быстрее", "Автоматизируйте рутину одним нажатием."),
        },
        l if l.starts_with("id") => match variant {
            0 => ("BARU 2026", "Atur harimu lebih\nrapi dan fokus", "Kelola tugas, pantau progres, dan kolaborasi cepat."),
            1 => ("SINKRON LANGSUNG", "Wawasan cerdas\ndalam satu layar", "Grafik visual jelas dan pengingat otomatis."),
            2 => ("PRIVASI AMAN", "Datamu selalu\nterlindungi penuh", "Enkripsi aman serta cadangan cloud otomatis."),
            _ => ("LEBIH CEPAT", "Capai targetmu\ntanpa ribet", "Otomatisasi tugas harian hanya dengan satu sentuhan."),
        },
        l if l.starts_with("th") => match variant {
            0 => ("ใหม่ปี 2026", "จัดการวันของคุณ\nได้ง่ายและลงตัว", "วางแผนงาน ติดตามความคืบหน้า และทำงานร่วมกันทันที"),
            1 => ("ซิงก์เรียลไทม์", "ดูข้อมูลสำคัญ\nได้ในพริบตา", "กราฟสวยงามเข้าใจง่ายพร้อมการแจ้งเตือนอัจฉริยะ"),
            2 => ("ปลอดภัยสูง", "ข้อมูลของคุณ\nเป็นส่วนตัวเสมอ", "เข้ารหัสเต็มรูปแบบและสำรองข้อมูลบนคลาวด์อัตโนมัติ"),
            _ => ("เร็วกว่าเดิม", "บรรลุทุกเป้าหมาย\nได้ไวขึ้นสองเท่า", "ลดงานซ้ำซ้อนด้วยการทำงานอัตโนมัติในแตะเดียว"),
        },
        l if l.starts_with("ms") => match variant {
            0 => ("BAHARU 2026", "Urus hari anda\ndengan lebih jelas", "Rancang tugasan dan pantau kemajuan di mana sahaja."),
            1 => ("SEGERA SYNC", "Laporan pintar\ndalam satu pandangan", "Carta visual dan peringatan pintar setiap hari."),
            2 => ("SELAMAT & PRIVAT", "Data anda sentiasa\ndilindungi rapi", "Penyulitan penuh dan sandaran awan automatik."),
            _ => ("LEBIH PANTAS", "Capai matlamat\ndengan satu sentuhan", "Automatikkan tugasan harian untuk jimat masa."),
        },
        l if l.starts_with("ar") => match variant {
            0 => ("جديد 2026", "نظّم يومك\nبوضوح وسهولة", "خطط لمهامك وتابع تقدمك من أي مكان وفي أي وقت."),
            1 => ("مزامنة فورية", "رؤى ذكية\nفي نظرة واحدة", "رسوم بيانية واضحة وتنبيهات ذكية لرفع إنتاجيتك."),
            2 => ("أمان كامل", "بياناتك محمية\nوخاصة دائماً", "تشفير متقدم ونسخ احتياطي تلقائي عبر السحابة."),
            _ => ("أداء أسرع", "حقق أهدافك\nبلمسة واحدة", "أتمت المهام اليومية وركز على ما يهم حقاً."),
        },
        l if l.starts_with("hi") => match variant {
            0 => ("नया 2026", "अपने दिन को\nस्मार्ट तरीके से संवारें", "कार्य योजना, प्रगति ट्रैकिंग और त्वरित सहयोग एक साथ।"),
            1 => ("रियल-टाइम सिंक", "महत्वपूर्ण आँकड़े\nएक ही नज़र में", "स्पष्ट चार्ट और स्मार्ट रिमाइंडर से बढ़ाएँ उत्पादकता।"),
            2 => ("सुरक्षित डेटा", "आपकी निजता\nहमेशा सुरक्षित", "एन्क्रिप्टेड स्टोरेज और ऑटो क्लाउड बैकअप।"),
            _ => ("तेज़ अनुभव", "लक्ष्य पाएँ\nदोगुनी तेज़ी से", "रोज़ाना के काम एक टैप में ऑटोमेट करें।"),
        },
        l if l.starts_with("tr") => match variant {
            0 => ("2026 YENİ", "Gününü net ve\nkolay planla", "Görevleri yönet, ilerlemeyi takip et ve hızlan."),
            1 => ("ANLIK SENK", "Tüm veriler\ntek bakışta", "Görsel grafikler ve akıllı hatırlatmalarla öne çık."),
            2 => ("GÜVENLİ", "Verilerin her zaman\nkoruma altında", "Uçtan uca şifreleme ve otomatik bulut yedekleme."),
            _ => ("DAHA HIZLI", "Hedeflerine\ntek dokunuşla ulaş", "Tekrarlayan işleri kolayca otomatikleştir."),
        },
        l if l.starts_with("nl") => match variant {
            0 => ("NIEUW IN 2026", "Plan je dag\nmet volledig overzicht", "Organiseer taken, volg voortgang en werk sneller."),
            1 => ("LIVE SYNC", "Slimme inzichten\nin één oogopslag", "Heldere grafieken en handige herinneringen."),
            2 => ("PRIVACY FIRST", "Jouw gegevens\naltijd veilig", "Sterke versleuteling en automatische cloudback-up."),
            _ => ("PRODUCTIVITEIT", "Bereik doelen\nin minder tijd", "Automatiseer terugkerende taken met één tik."),
        },
        l if l.starts_with("pl") => match variant {
            0 => ("NOWOŚĆ 2026", "Planuj dzień\nz pełną jasnością", "Zadania, postępy i współpraca w jednym miejscu."),
            1 => ("SYNC NA ŻYWO", "Czytelne statystyki\nna pierwszy rzut oka", "Wykresy produktywności i inteligentne przypomnienia."),
            2 => ("BEZPIECZEŃSTWO", "Twoje dane są\nzawsze chronione", "Szyfrowanie i automatyczna kopia w chmurze."),
            _ => ("SZYBSZA PRACA", "Osiągaj cele\ndwa razy szybciej", "Automatyzuj codzienne zadania jednym dotknięciem."),
        },
        l if l.starts_with("uk") => match variant {
            0 => ("НОВИНКА 2026", "Плануйте день\nлегко та чітко", "Завдання, прогрес і співпраця в одному місці."),
            1 => ("СИНХРОНІЗАЦІЯ", "Наочна аналітика\nз першого погляду", "Зручні графіки та розумні нагадування."),
            2 => ("ЗАХИСТ ДАНИХ", "Ваші дані завжди\nу безпеці", "Надійне шифрування та автокопіювання в хмару."),
            _ => ("ЕФЕКТИВНІСТЬ", "Досягайте цілей\nудвічі швидше", "Автоматизуйте рутину одним дотиком."),
        },
        l if l.starts_with("sv") => match variant {
            0 => ("NYTT 2026", "Planera din dag\nmed full överblick", "Samla uppgifter, mål och samarbete i en app."),
            1 => ("REALTIDSSYNK", "Smarta insikter\ndirekt på skärmen", "Tydliga grafer och intelligenta påminnelser."),
            2 => ("SÄKERHET", "Din data är alltid\ntryggt skyddad", "Kryptering och automatisk molnbackup ingår."),
            _ => ("SNABBARE FLÖDE", "Nå dina mål\npå halva tiden", "Automatisera vardagsuppgifter med ett tryck."),
        },
        l if l.starts_with("he") || l.starts_with("iw") => match variant {
            0 => ("חדש ב-2026", "תכננו את היום\nבבהירות מלאה", "ניהול משימות, מעקב התקדמות ושיתוף פעולה מיידי."),
            1 => ("סנכרון חי", "תובנות חכמות\nבמבט אחד", "גרפים ברורים ותזכורות מותאמות לפוקוס מרבי."),
            2 => ("פרטיות מלאה", "הנתונים שלכם\nמוגנים תמיד", "הצפנה מתקדמת וגיבוי אוטומטי בענן."),
            _ => ("מהיר יותר", "השיגו כל יעד\nבחצי מהזמן", "אוטומציה של פעולות יומיומיות בלחיצה אחת."),
        },
        l if l.starts_with("el") => match variant {
            0 => ("ΝΕΟ ΤΟ 2026", "Οργανώστε τη μέρα\nμε απόλυτη σαφήνεια", "Σχεδιάστε εργασίες και συνεργαστείτε από παντού."),
            1 => ("ΑΜΕΣΟΣ ΣΥΓΧΡ.", "Έξυπνες αναλύσεις\nμε μία ματιά", "Καθαρά γραφήματα και έξυπνες υπενθυμίσεις."),
            2 => ("ΑΣΦΑΛΕΙΑ", "Τα δεδομένα σας\nπάντα προστατευμένα", "Κρυπτογράφηση και αυτόματο backup στο cloud."),
            _ => ("ΤΑΧΥΤΗΤΑ", "Πετύχετε στόχους\nστον μισό χρόνο", "Αυτοματοποιήστε την καθημερινότητα με ένα άγγιγμα."),
        },
        l if l.starts_with("cs") => match variant {
            0 => ("NOVINKA 2026", "Plánujte svůj den\ns naprostým přehledem", "Organizujte úkoly, sledujte pokrok a spolupracujte."),
            1 => ("ŽIVÁ SYNCHR.", "Chytré přehledy\nna první pohled", "Přehledné grafy a inteligentní připomínky."),
            2 => ("SOUKROMÍ", "Vaše data jsou\nvždy v bezpečí", "Šifrování a automatické zálohování do cloudu."),
            _ => ("RYCHLEJI", "Splňte své cíle\nza polovinu času", "Automatizujte opakované kroky jedním klepnutím."),
        },
        l if l.starts_with("ro") => match variant {
            0 => ("NOU ÎN 2026", "Planifică-ți ziua\ncu claritate totală", "Organizează sarcini și colaborează de oriunde."),
            1 => ("SINCRO LIVE", "Date inteligente\ndintr-o privire", "Grafice clare și mementouri inteligente zilnic."),
            2 => ("SIGURANȚĂ", "Datele tale sunt\nmereu protejate", "Criptare avansată și backup automat în cloud."),
            _ => ("MAI RAPID", "Atinge obiectivele\nîn jumătate de timp", "Automatizează rutina printr-o singură atingere."),
        },
        l if l.starts_with("da") => match variant {
            0 => ("NYT I 2026", "Planlæg din dag\nmed fuldt overblik", "Styr opgaver, følg fremskridt og arbejd sammen."),
            1 => ("LIVE SYNC", "Smarte indsigter\nmed ét blik", "Klare grafer og intelligente påmindelser."),
            2 => ("SIKKERHED", "Dine data er altid\ntrygt beskyttet", "Kryptering og automatisk cloud-backup indbygget."),
            _ => ("HURTIGERE", "Nå dine mål\npå den halve tid", "Automatiser hverdagsopgaver med ét tryk."),
        },
        _ => match variant {
            0 => ("NEW IN 2026", "Plan your day\nwith total clarity", "Organize tasks, track progress, and ship faster anywhere."),
            1 => ("REAL-TIME SYNC", "Smart insights\nat a single glance", "Visual charts and intelligent reminders built for focus."),
            2 => ("PRIVACY FIRST", "Your data stays\nsafe and encrypted", "Automatic cloud backup with seamless offline support."),
            _ => ("FASTER WORKFLOW", "Reach every goal\nin half the time", "Automate routine steps with a single tap."),
        },
    };
    LocalizedSlideText {
        badge: badge.to_string(),
        headline: headline.to_string(),
        subtitle: subtitle.to_string(),
    }
}

/// Generates localized starter copy for Google Play Feature Graphic (1024×500).
pub fn starter_banner_text(locale: &str, app_name: &str) -> LocalizedBannerText {
    let lower = locale.trim().to_ascii_lowercase().replace('_', "-");
    let title = if app_name.trim().is_empty() {
        "ShipApp".to_string()
    } else {
        app_name.trim().to_string()
    };
    let (badge, headline, tagline) = match lower.as_str() {
        l if l.starts_with("vi") => ("NĂNG SUẤT 2026", format!("{title}\nMọi mục tiêu gọn trong tầm tay"), "Đơn giản • Nhanh chóng • Đồng bộ đa thiết bị"),
        l if l.starts_with("zh-hant") || l.starts_with("zh-tw") || l.starts_with("zh-hk") => ("效率首選 2026", format!("{title}\n讓每一天更高效"), "簡潔設計 • 極速同步 • 跨裝置協作"),
        l if l.starts_with("zh") => ("效率首选 2026", format!("{title}\n让每一天更高效"), "简洁设计 • 极速同步 • 跨设备协作"),
        l if l.starts_with("ja") => ("2026年 注目", format!("{title}\n毎日をスマートに加速"), "シンプル • 高速同期 • マルチデバイス対応"),
        l if l.starts_with("ko") => ("2026 추천 앱", format!("{title}\n더 스마트한 하루의 시작"), "간편함 • 실시간 동기화 • 모든 기기 지원"),
        l if l.starts_with("es") => ("PRODUCTIVIDAD 2026", format!("{title}\nTu día bajo control"), "Simple • Rápido • Sincronizado en vivo"),
        l if l.starts_with("fr") => ("PRODUCTIVITÉ 2026", format!("{title}\nMaîtrisez chaque journée"), "Simple • Rapide • Synchro multi-appareils"),
        l if l.starts_with("de") => ("PRODUKTIVITÄT 2026", format!("{title}\nKlarheit für jeden Tag"), "Einfach • Schnell • Überall synchron"),
        l if l.starts_with("pt") => ("PRODUTIVIDADE 2026", format!("{title}\nSeus objetivos em foco"), "Simples • Rápido • Sincronizado na nuvem"),
        l if l.starts_with("it") => ("PRODUTTIVITÀ 2026", format!("{title}\nOgni giorno più chiaro"), "Semplice • Veloce • Sempre sincronizzato"),
        l if l.starts_with("ru") => ("ПРОДУКТИВНОСТЬ", format!("{title}\nВсе цели под рукой"), "Просто • Быстро • Облачная синхронизация"),
        l if l.starts_with("id") => ("PRODUKTIVITAS 2026", format!("{title}\nSemua target dalam genggaman"), "Simpel • Cepat • Sinkron lintas perangkat"),
        l if l.starts_with("th") => ("ผลิตภาพ 2026", format!("{title}\nทุกเป้าหมายอยู่ในมือคุณ"), "เรียบง่าย • รวดเร็ว • ซิงก์ทุกอุปกรณ์"),
        l if l.starts_with("ms") => ("PRODUKTIVITI 2026", format!("{title}\nCapai setiap matlamat"), "Ringkas • Pantas • Segerak semua peranti"),
        l if l.starts_with("ar") => ("إنتاجية 2026", format!("{title}\nكل أهدافك في متناول يدك"), "بسيط • سريع • مزامنة سحابية فورية"),
        l if l.starts_with("hi") => ("उत्पादकता 2026", format!("{title}\nहर लक्ष्य आपकी पहुँच में"), "सरल • तेज़ • सभी डिवाइस पर सिंक"),
        l if l.starts_with("tr") => ("VERİMLİLİK 2026", format!("{title}\nTüm hedeflerin elinde"), "Sade • Hızlı • Her cihazda senkron"),
        l if l.starts_with("nl") => ("PRODUCTIVITEIT", format!("{title}\nElke dag overzichtelijk"), "Simpel • Snel • Altijd gesynchroniseerd"),
        l if l.starts_with("pl") => ("PRODUKTYWNOŚĆ", format!("{title}\nWszystkie cele pod ręką"), "Prosto • Szybko • Synchronizacja w chmurze"),
        l if l.starts_with("uk") => ("ПРОДУКТИВНІСТЬ", format!("{title}\nУсі цілі під контролем"), "Просто • Швидко • Хмарна синхронізація"),
        l if l.starts_with("sv") => ("PRODUKTIVITET", format!("{title}\nAlla mål nära till hands"), "Enkel • Snabb • Synkad överallt"),
        l if l.starts_with("he") || l.starts_with("iw") => ("פרודוקטיביות 2026", format!("{title}\nכל היעדים במקום אחד"), "פשוט • מהיר • מסונכרן בכל מכשיר"),
        l if l.starts_with("el") => ("ΠΑΡΑΓΩΓΙΚΟΤΗΤΑ 2026", format!("{title}\nΚάθε στόχος υπό έλεγχο"), "Απλό • Γρήγορο • Συγχρονισμένο παντού"),
        l if l.starts_with("cs") => ("PRODUKTIVITA 2026", format!("{title}\nVšechny cíle pod kontrolou"), "Jednoduché • Rychlé • Všude synchronní"),
        l if l.starts_with("ro") => ("PRODUCTIVITATE 2026", format!("{title}\nToate obiectivele la îndemână"), "Simplu • Rapid • Sincronizat peste tot"),
        l if l.starts_with("da") => ("PRODUKTIVITET 2026", format!("{title}\nAlle mål samlet ét sted"), "Enkel • Hurtig • Synkroniseret overalt"),
        _ => ("PRODUCTIVITY 2026", format!("{title}\nEvery goal in one workspace"), "Simple • Fast • Synced across devices"),
    };
    LocalizedBannerText {
        badge: badge.to_string(),
        headline,
        tagline: tagline.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_project_for_locale_populates_expected_copy() {
        let ja = ShipProject::demo_project_for_locale("ja");
        assert_eq!(ja.active_locale, "ja");
        assert_eq!(ja.locales[0].code, "ja");
        assert!(ja.locales.iter().any(|l| l.code == "en-US"));
        assert!(!ja.locales.iter().any(|l| l.code == "vi"));
        for slide in &ja.slides {
            let txt = slide.texts.get("ja").expect("missing ja slide text");
            assert!(!txt.badge.trim().is_empty());
            assert!(!txt.headline.trim().is_empty());
            assert!(!txt.subtitle.trim().is_empty());
        }
        let fg = ja
            .feature_graphic
            .texts
            .get("ja")
            .expect("missing ja feature graphic text");
        assert!(!fg.headline.trim().is_empty());
        assert!(!fg.tagline.trim().is_empty());

        let en = ShipProject::demo_project_for_locale("en");
        assert_eq!(en.active_locale, "en-US");
        assert_eq!(en.locales[0].code, "en-US");

        let en_us = ShipProject::demo_project_for_locale("en-US");
        assert_eq!(en_us.active_locale, "en-US");
        assert_eq!(en_us.locales[0].code, "en-US");

        let vi = ShipProject::demo_project_for_locale("vi");
        assert_eq!(vi.active_locale, "vi");
        assert_eq!(vi.locales[0].code, "vi");
        assert_eq!(vi.locales[1].code, "en-US");
    }
}

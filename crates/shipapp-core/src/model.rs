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
pub enum SlideLayout {
    #[default]
    TextTop,
    TextBottom,
    DeviceOnly,
    TiltedLeft,
    TiltedRight,
}

impl SlideLayout {
    pub const ALL: &'static [SlideLayout] = &[
        Self::TextTop,
        Self::TextBottom,
        Self::DeviceOnly,
        Self::TiltedLeft,
        Self::TiltedRight,
    ];

    pub fn label(self, lang: UiLang) -> &'static str {
        match self {
            Self::TextTop => lang.pick("Chữ trên", "Text Top"),
            Self::TextBottom => lang.pick("Chữ dưới", "Text Bottom"),
            Self::DeviceOnly => lang.pick("Chỉ máy", "Centered"),
            Self::TiltedLeft => lang.pick("Nghiêng trái", "Tilt Left"),
            Self::TiltedRight => lang.pick("Nghiêng phải", "Tilt Right"),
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
    #[serde(default)]
    pub layout: SlideLayout,
    #[serde(default)]
    pub device_frame: DeviceFrameStyle,
    #[serde(default = "default_device_scale")]
    pub device_scale: f32,
    #[serde(default)]
    pub device_offset_y: f32,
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
    "DejaVu Sans".to_string()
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShipProject {
    #[serde(default = "default_schema_version")]
    pub schema_version: u32,
    pub app_name: String,
    #[serde(default)]
    pub bundle_id: String,
    #[serde(default = "default_locale")]
    pub active_locale: String,
    #[serde(default)]
    pub locales: Vec<LocaleEntry>,
    #[serde(default)]
    pub enabled_targets: Vec<DeviceTarget>,
    #[serde(default)]
    pub slides: Vec<SlideConfig>,
    pub feature_graphic: FeatureGraphicConfig,
    pub icon: AppIconConfig,
    pub export: ExportConfig,
}

fn default_schema_version() -> u32 {
    CURRENT_SCHEMA_VERSION
}
fn default_locale() -> String {
    "vi".to_string()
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
            layout,
            device_frame: DeviceFrameStyle::Auto,
            device_scale: 1.0,
            device_offset_y: 0.0,
            headline_color,
            subtitle_color,
            badge_bg,
            badge_text_color,
            headline_scale: 1.0,
            font_family: default_font_family(),
            show_shadow: true,
        };

        Self {
            schema_version: CURRENT_SCHEMA_VERSION,
            app_name: "ShipApp".into(),
            bundle_id: "vn.haubn.shipapp".into(),
            active_locale: "vi".into(),
            locales: vec![
                LocaleEntry {
                    code: "vi".into(),
                    name: "Tiếng Việt".into(),
                },
                LocaleEntry {
                    code: "en-US".into(),
                    name: "English (US)".into(),
                },
            ],
            enabled_targets: vec![
                DeviceTarget::IosPhone63,
                DeviceTarget::IosPhone69,
                DeviceTarget::PlayPhonePortrait,
            ],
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
        }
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

    pub fn remove_locale(&mut self, code: &str) -> bool {
        if self.locales.len() <= 1 {
            return false;
        }
        let before = self.locales.len();
        self.locales.retain(|l| l.code != code);
        if self.locales.len() == before {
            return false;
        }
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
            let (badge, headline, subtitle) = if loc.code.starts_with("vi") {
                (
                    "TÍNH NĂNG MỚI".to_string(),
                    format!("Trải nghiệm nổi bật\nsố {next_num}"),
                    "Thêm mô tả ngắn gọn để làm nổi bật giá trị sản phẩm.".to_string(),
                )
            } else {
                (
                    "HIGHLIGHT".to_string(),
                    format!("Key feature\nnumber {next_num}"),
                    "Add a concise caption that highlights your app's value.".to_string(),
                )
            };
            texts.insert(
                loc.code.clone(),
                LocalizedSlideText {
                    badge,
                    headline,
                    subtitle,
                },
            );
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
            layout: SlideLayout::TextTop,
            device_frame: DeviceFrameStyle::Auto,
            device_scale: 1.0,
            device_offset_y: 0.0,
            headline_color: h_col,
            subtitle_color: s_col,
            badge_bg: b_bg,
            badge_text_color: b_txt,
            headline_scale: 1.0,
            font_family: default_font_family(),
            show_shadow: true,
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
            slide.headline_color = src.headline_color;
            slide.subtitle_color = src.subtitle_color;
            slide.badge_bg = src.badge_bg;
            slide.badge_text_color = src.badge_text_color;
            slide.device_frame = src.device_frame;
            slide.show_shadow = src.show_shadow;
            slide.font_family = src.font_family.clone();
        }
    }
}

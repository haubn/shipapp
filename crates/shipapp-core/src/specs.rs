use crate::i18n::UiLang;
use serde::{Deserialize, Serialize};

pub const APP_STORE_ICON_SIZE: u32 = 1024;
pub const GOOGLE_PLAY_ICON_SIZE: u32 = 512;
pub const GOOGLE_PLAY_ICON_MAX_BYTES: u64 = 1_048_576; // 1024 KB
pub const GOOGLE_PLAY_SCREENSHOT_MAX_BYTES: u64 = 8 * 1024 * 1024; // 8 MB
pub const GOOGLE_PLAY_FEATURE_GRAPHIC: (u32, u32) = (1024, 500);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StorePlatform {
    AppStore,
    GooglePlay,
}

impl StorePlatform {
    pub fn label(self, lang: UiLang) -> &'static str {
        match self {
            Self::AppStore => lang.pick("Apple App Store", "Apple App Store"),
            Self::GooglePlay => lang.pick("Google Play", "Google Play"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceKind {
    Phone,
    Tablet,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceTarget {
    IosPhone63,
    IosPhone69,
    IosPhone65,
    IosIpad13,
    IosIpad11,
    PlayPhonePortrait,
    PlayPhoneLandscape,
    PlayTablet7,
    PlayTablet10,
}

impl DeviceTarget {
    pub const ALL: &'static [DeviceTarget] = &[
        Self::IosPhone63,
        Self::IosPhone69,
        Self::IosPhone65,
        Self::IosIpad13,
        Self::IosIpad11,
        Self::PlayPhonePortrait,
        Self::PlayPhoneLandscape,
        Self::PlayTablet7,
        Self::PlayTablet10,
    ];

    pub const APP_STORE_ALL: &'static [DeviceTarget] = &[
        Self::IosPhone63,
        Self::IosPhone69,
        Self::IosPhone65,
        Self::IosIpad13,
        Self::IosIpad11,
    ];

    pub const GOOGLE_PLAY_ALL: &'static [DeviceTarget] = &[
        Self::PlayPhonePortrait,
        Self::PlayPhoneLandscape,
        Self::PlayTablet7,
        Self::PlayTablet10,
    ];

    pub fn platform(self) -> StorePlatform {
        match self {
            Self::IosPhone63
            | Self::IosPhone69
            | Self::IosPhone65
            | Self::IosIpad13
            | Self::IosIpad11 => StorePlatform::AppStore,
            Self::PlayPhonePortrait
            | Self::PlayPhoneLandscape
            | Self::PlayTablet7
            | Self::PlayTablet10 => StorePlatform::GooglePlay,
        }
    }

    pub fn kind(self) -> DeviceKind {
        match self {
            Self::IosPhone63
            | Self::IosPhone69
            | Self::IosPhone65
            | Self::PlayPhonePortrait
            | Self::PlayPhoneLandscape => DeviceKind::Phone,
            Self::IosIpad13 | Self::IosIpad11 | Self::PlayTablet7 | Self::PlayTablet10 => {
                DeviceKind::Tablet
            }
        }
    }

    pub fn width(self) -> u32 {
        self.dimensions().0
    }

    pub fn height(self) -> u32 {
        self.dimensions().1
    }

    pub fn dimensions(self) -> (u32, u32) {
        match self {
            Self::IosPhone63 => (1206, 2622),
            Self::IosPhone69 => (1320, 2868),
            Self::IosPhone65 => (1284, 2778),
            Self::IosIpad13 => (2064, 2752),
            Self::IosIpad11 => (1668, 2388),
            Self::PlayPhonePortrait => (1080, 1920),
            Self::PlayPhoneLandscape => (1920, 1080),
            Self::PlayTablet7 => (1200, 1920),
            Self::PlayTablet10 => (1600, 2560),
        }
    }

    pub fn is_required_default(self) -> bool {
        matches!(self, Self::IosPhone63 | Self::PlayPhonePortrait)
    }

    pub fn is_landscape(self) -> bool {
        self.width() > self.height()
    }

    pub fn slug(self) -> &'static str {
        match self {
            Self::IosPhone63 => "ios_phone_63",
            Self::IosPhone69 => "ios_phone_69",
            Self::IosPhone65 => "ios_phone_65",
            Self::IosIpad13 => "ios_ipad_13",
            Self::IosIpad11 => "ios_ipad_11",
            Self::PlayPhonePortrait => "play_phone_portrait",
            Self::PlayPhoneLandscape => "play_phone_landscape",
            Self::PlayTablet7 => "play_tablet_7",
            Self::PlayTablet10 => "play_tablet_10",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::IosPhone63 => "iPhone 6.3\"",
            Self::IosPhone69 => "iPhone 6.9\"",
            Self::IosPhone65 => "iPhone 6.5\"",
            Self::IosIpad13 => "iPad 13\"",
            Self::IosIpad11 => "iPad 11\"",
            Self::PlayPhonePortrait => "Play Phone",
            Self::PlayPhoneLandscape => "Play 16:9",
            Self::PlayTablet7 => "Play Tab 7\"",
            Self::PlayTablet10 => "Play Tab 10\"",
        }
    }

    pub fn display_name(self, lang: UiLang) -> &'static str {
        match self {
            Self::IosPhone63 => lang.pick(
                "iPhone 6.3\" Dynamic Island (1206×2622)",
                "iPhone 6.3\" Dynamic Island (1206×2622)",
            ),
            Self::IosPhone69 => lang.pick(
                "iPhone 6.9\" Pro Max (1320×2868)",
                "iPhone 6.9\" Pro Max (1320×2868)",
            ),
            Self::IosPhone65 => lang.pick(
                "iPhone 6.5\" Face ID (1284×2778)",
                "iPhone 6.5\" Face ID (1284×2778)",
            ),
            Self::IosIpad13 => lang.pick(
                "iPad 13\" Pro/Air (2064×2752)",
                "iPad 13\" Pro/Air (2064×2752)",
            ),
            Self::IosIpad11 => lang.pick("iPad 11\" (1668×2388)", "iPad 11\" (1668×2388)"),
            Self::PlayPhonePortrait => lang.pick(
                "Google Play Điện thoại dọc (1080×1920)",
                "Google Play Phone Portrait (1080×1920)",
            ),
            Self::PlayPhoneLandscape => lang.pick(
                "Google Play Điện thoại ngang (1920×1080)",
                "Google Play Phone Landscape (1920×1080)",
            ),
            Self::PlayTablet7 => lang.pick(
                "Google Play Tablet 7\" (1200×1920)",
                "Google Play Tablet 7\" (1200×1920)",
            ),
            Self::PlayTablet10 => lang.pick(
                "Google Play Tablet 10\" (1600×2560)",
                "Google Play Tablet 10\" (1600×2560)",
            ),
        }
    }

    pub fn fastlane_prefix_or_dir(self) -> &'static str {
        match self {
            Self::IosPhone63 => "APP_IPHONE_63",
            Self::IosPhone69 => "APP_IPHONE_69",
            Self::IosPhone65 => "APP_IPHONE_65",
            Self::IosIpad13 => "APP_IPAD_PRO_3GEN_129",
            Self::IosIpad11 => "APP_IPAD_PRO_11",
            Self::PlayPhonePortrait | Self::PlayPhoneLandscape => "phoneScreenshots",
            Self::PlayTablet7 => "sevenInchScreenshots",
            Self::PlayTablet10 => "tenInchScreenshots",
        }
    }

    pub fn max_bytes(self) -> Option<u64> {
        match self.platform() {
            StorePlatform::AppStore => None,
            StorePlatform::GooglePlay => Some(GOOGLE_PLAY_SCREENSHOT_MAX_BYTES),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct IosIconSpec {
    pub idiom: &'static str,
    pub size_pt: &'static str,
    pub scale: &'static str,
    pub pixel_size: u32,
    pub filename: &'static str,
}

pub const IOS_APPICONSET_SIZES: &[IosIconSpec] = &[
    IosIconSpec { idiom: "iphone", size_pt: "20x20", scale: "2x", pixel_size: 40, filename: "Icon-20@2x.png" },
    IosIconSpec { idiom: "iphone", size_pt: "20x20", scale: "3x", pixel_size: 60, filename: "Icon-20@3x.png" },
    IosIconSpec { idiom: "iphone", size_pt: "29x29", scale: "2x", pixel_size: 58, filename: "Icon-29@2x.png" },
    IosIconSpec { idiom: "iphone", size_pt: "29x29", scale: "3x", pixel_size: 87, filename: "Icon-29@3x.png" },
    IosIconSpec { idiom: "iphone", size_pt: "40x40", scale: "2x", pixel_size: 80, filename: "Icon-40@2x.png" },
    IosIconSpec { idiom: "iphone", size_pt: "40x40", scale: "3x", pixel_size: 120, filename: "Icon-40@3x.png" },
    IosIconSpec { idiom: "iphone", size_pt: "60x60", scale: "2x", pixel_size: 120, filename: "Icon-60@2x.png" },
    IosIconSpec { idiom: "iphone", size_pt: "60x60", scale: "3x", pixel_size: 180, filename: "Icon-60@3x.png" },
    IosIconSpec { idiom: "ipad", size_pt: "20x20", scale: "1x", pixel_size: 20, filename: "Icon-20.png" },
    IosIconSpec { idiom: "ipad", size_pt: "20x20", scale: "2x", pixel_size: 40, filename: "Icon-20@2x-ipad.png" },
    IosIconSpec { idiom: "ipad", size_pt: "29x29", scale: "1x", pixel_size: 29, filename: "Icon-29.png" },
    IosIconSpec { idiom: "ipad", size_pt: "29x29", scale: "2x", pixel_size: 58, filename: "Icon-29@2x-ipad.png" },
    IosIconSpec { idiom: "ipad", size_pt: "40x40", scale: "1x", pixel_size: 40, filename: "Icon-40.png" },
    IosIconSpec { idiom: "ipad", size_pt: "40x40", scale: "2x", pixel_size: 80, filename: "Icon-40@2x-ipad.png" },
    IosIconSpec { idiom: "ipad", size_pt: "76x76", scale: "1x", pixel_size: 76, filename: "Icon-76.png" },
    IosIconSpec { idiom: "ipad", size_pt: "76x76", scale: "2x", pixel_size: 152, filename: "Icon-76@2x.png" },
    IosIconSpec { idiom: "ipad", size_pt: "83.5x83.5", scale: "2x", pixel_size: 167, filename: "Icon-83.5@2x.png" },
    IosIconSpec { idiom: "ios-marketing", size_pt: "1024x1024", scale: "1x", pixel_size: 1024, filename: "Icon-1024.png" },
];

#[derive(Debug, Clone, Copy)]
pub struct AndroidMipmapDensity {
    pub folder: &'static str,
    pub launcher_px: u32,
    pub foreground_px: u32,
}

pub const ANDROID_MIPMAP_DENSITIES: &[AndroidMipmapDensity] = &[
    AndroidMipmapDensity { folder: "mipmap-mdpi", launcher_px: 48, foreground_px: 108 },
    AndroidMipmapDensity { folder: "mipmap-hdpi", launcher_px: 72, foreground_px: 162 },
    AndroidMipmapDensity { folder: "mipmap-xhdpi", launcher_px: 96, foreground_px: 216 },
    AndroidMipmapDensity { folder: "mipmap-xxhdpi", launcher_px: 144, foreground_px: 324 },
    AndroidMipmapDensity { folder: "mipmap-xxxhdpi", launcher_px: 192, foreground_px: 432 },
];

pub const PRESET_LOCALES: &[(&str, &str)] = &[
    ("vi", "Tiếng Việt"),
    ("en-US", "English (US)"),
    ("ja", "日本語"),
    ("ko", "한국어"),
    ("zh-Hans", "简体中文"),
    ("fr-FR", "Français"),
    ("de-DE", "Deutsch"),
    ("es-ES", "Español"),
];

pub fn apple_fastlane_locale(code: &str) -> &str {
    match code {
        "en" => "en-US",
        "zh-CN" => "zh-Hans",
        "zh-TW" => "zh-Hant",
        "fr" => "fr-FR",
        "de" => "de-DE",
        "es" => "es-ES",
        other => other,
    }
}

pub fn play_fastlane_locale(code: &str) -> &str {
    match code {
        "ja" => "ja-JP",
        "ko" => "ko-KR",
        "zh-Hans" => "zh-CN",
        "zh-Hant" => "zh-TW",
        "en" => "en-US",
        "fr" => "fr-FR",
        "de" => "de-DE",
        "es" => "es-ES",
        other => other,
    }
}

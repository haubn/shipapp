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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StoreLocaleSpec {
    pub code: &'static str,
    pub native_name: &'static str,
    pub english_name: &'static str,
    pub apple_fastlane: &'static str,
    pub play_fastlane: &'static str,
    pub rtl: bool,
}

pub const POPULAR_STORE_LOCALES: &[StoreLocaleSpec] = &[
    StoreLocaleSpec { code: "en-US", native_name: "English (US)", english_name: "English (US)", apple_fastlane: "en-US", play_fastlane: "en-US", rtl: false },
    StoreLocaleSpec { code: "en-GB", native_name: "English (UK)", english_name: "English (UK)", apple_fastlane: "en-GB", play_fastlane: "en-GB", rtl: false },
    StoreLocaleSpec { code: "en-AU", native_name: "English (AU)", english_name: "English (Australia)", apple_fastlane: "en-AU", play_fastlane: "en-AU", rtl: false },
    StoreLocaleSpec { code: "zh-Hans", native_name: "简体中文", english_name: "Chinese (Simplified)", apple_fastlane: "zh-Hans", play_fastlane: "zh-CN", rtl: false },
    StoreLocaleSpec { code: "zh-Hant", native_name: "繁體中文", english_name: "Chinese (Traditional)", apple_fastlane: "zh-Hant", play_fastlane: "zh-TW", rtl: false },
    StoreLocaleSpec { code: "ja", native_name: "日本語", english_name: "Japanese", apple_fastlane: "ja", play_fastlane: "ja-JP", rtl: false },
    StoreLocaleSpec { code: "ko", native_name: "한국어", english_name: "Korean", apple_fastlane: "ko", play_fastlane: "ko-KR", rtl: false },
    StoreLocaleSpec { code: "es-ES", native_name: "Español (ES)", english_name: "Spanish (Spain)", apple_fastlane: "es-ES", play_fastlane: "es-ES", rtl: false },
    StoreLocaleSpec { code: "es-MX", native_name: "Español (MX)", english_name: "Spanish (Mexico)", apple_fastlane: "es-MX", play_fastlane: "es-419", rtl: false },
    StoreLocaleSpec { code: "pt-BR", native_name: "Português (BR)", english_name: "Portuguese (Brazil)", apple_fastlane: "pt-BR", play_fastlane: "pt-BR", rtl: false },
    StoreLocaleSpec { code: "pt-PT", native_name: "Português (PT)", english_name: "Portuguese (Portugal)", apple_fastlane: "pt-PT", play_fastlane: "pt-PT", rtl: false },
    StoreLocaleSpec { code: "fr-FR", native_name: "Français (FR)", english_name: "French (France)", apple_fastlane: "fr-FR", play_fastlane: "fr-FR", rtl: false },
    StoreLocaleSpec { code: "fr-CA", native_name: "Français (CA)", english_name: "French (Canada)", apple_fastlane: "fr-CA", play_fastlane: "fr-CA", rtl: false },
    StoreLocaleSpec { code: "de-DE", native_name: "Deutsch", english_name: "German", apple_fastlane: "de-DE", play_fastlane: "de-DE", rtl: false },
    StoreLocaleSpec { code: "it", native_name: "Italiano", english_name: "Italian", apple_fastlane: "it", play_fastlane: "it-IT", rtl: false },
    StoreLocaleSpec { code: "ru", native_name: "Русский", english_name: "Russian", apple_fastlane: "ru", play_fastlane: "ru-RU", rtl: false },
    StoreLocaleSpec { code: "ar", native_name: "العربية", english_name: "Arabic", apple_fastlane: "ar-SA", play_fastlane: "ar", rtl: true },
    StoreLocaleSpec { code: "he", native_name: "עברית", english_name: "Hebrew", apple_fastlane: "he", play_fastlane: "iw-IL", rtl: true },
    StoreLocaleSpec { code: "hi", native_name: "हिन्दी", english_name: "Hindi", apple_fastlane: "hi", play_fastlane: "hi-IN", rtl: false },
    StoreLocaleSpec { code: "vi", native_name: "Tiếng Việt", english_name: "Vietnamese", apple_fastlane: "vi", play_fastlane: "vi", rtl: false },
    StoreLocaleSpec { code: "id", native_name: "Bahasa Indonesia", english_name: "Indonesian", apple_fastlane: "id", play_fastlane: "id", rtl: false },
    StoreLocaleSpec { code: "th", native_name: "ภาษาไทย", english_name: "Thai", apple_fastlane: "th", play_fastlane: "th", rtl: false },
    StoreLocaleSpec { code: "ms", native_name: "Bahasa Melayu", english_name: "Malay", apple_fastlane: "ms", play_fastlane: "ms", rtl: false },
    StoreLocaleSpec { code: "tr", native_name: "Türkçe", english_name: "Turkish", apple_fastlane: "tr", play_fastlane: "tr-TR", rtl: false },
    StoreLocaleSpec { code: "nl-NL", native_name: "Nederlands", english_name: "Dutch", apple_fastlane: "nl-NL", play_fastlane: "nl-NL", rtl: false },
    StoreLocaleSpec { code: "pl", native_name: "Polski", english_name: "Polish", apple_fastlane: "pl", play_fastlane: "pl-PL", rtl: false },
    StoreLocaleSpec { code: "uk", native_name: "Українська", english_name: "Ukrainian", apple_fastlane: "uk", play_fastlane: "uk", rtl: false },
    StoreLocaleSpec { code: "sv", native_name: "Svenska", english_name: "Swedish", apple_fastlane: "sv", play_fastlane: "sv-SE", rtl: false },
    StoreLocaleSpec { code: "da", native_name: "Dansk", english_name: "Danish", apple_fastlane: "da", play_fastlane: "da-DK", rtl: false },
    StoreLocaleSpec { code: "el", native_name: "Ελληνικά", english_name: "Greek", apple_fastlane: "el", play_fastlane: "el-GR", rtl: false },
    StoreLocaleSpec { code: "cs", native_name: "Čeština", english_name: "Czech", apple_fastlane: "cs", play_fastlane: "cs-CZ", rtl: false },
    StoreLocaleSpec { code: "ro", native_name: "Română", english_name: "Romanian", apple_fastlane: "ro", play_fastlane: "ro", rtl: false },
];

pub const PRESET_LOCALES: &[(&str, &str)] = &[
    ("en-US", "English (US)"),
    ("en-GB", "English (UK)"),
    ("en-AU", "English (AU)"),
    ("zh-Hans", "简体中文"),
    ("zh-Hant", "繁體中文"),
    ("ja", "日本語"),
    ("ko", "한국어"),
    ("es-ES", "Español (ES)"),
    ("es-MX", "Español (MX)"),
    ("pt-BR", "Português (BR)"),
    ("pt-PT", "Português (PT)"),
    ("fr-FR", "Français (FR)"),
    ("fr-CA", "Français (CA)"),
    ("de-DE", "Deutsch"),
    ("it", "Italiano"),
    ("ru", "Русский"),
    ("ar", "العربية"),
    ("he", "עברית"),
    ("hi", "हिन्दी"),
    ("vi", "Tiếng Việt"),
    ("id", "Bahasa Indonesia"),
    ("th", "ภาษาไทย"),
    ("ms", "Bahasa Melayu"),
    ("tr", "Türkçe"),
    ("nl-NL", "Nederlands"),
    ("pl", "Polski"),
    ("uk", "Українська"),
    ("sv", "Svenska"),
    ("da", "Dansk"),
    ("el", "Ελληνικά"),
    ("cs", "Čeština"),
    ("ro", "Română"),
];

pub const LOCALE_PACK_GLOBAL_TOP5: &[&str] = &["en-US", "zh-Hans", "ja", "ko", "es-ES"];
pub const LOCALE_PACK_AMERICAS: &[&str] = &["en-US", "es-MX", "pt-BR", "fr-CA"];
pub const LOCALE_PACK_SEA: &[&str] = &["vi", "en-US", "id", "th", "ms"];
pub const LOCALE_PACK_EUROPE: &[&str] = &["en-GB", "fr-FR", "de-DE", "es-ES", "it", "pt-BR", "nl-NL"];
pub const LOCALE_PACK_EAST_ASIA: &[&str] = &["zh-Hans", "zh-Hant", "ja", "ko"];

pub fn find_store_locale(code: &str) -> Option<&'static StoreLocaleSpec> {
    let trimmed = code.trim();
    if let Some(spec) = POPULAR_STORE_LOCALES
        .iter()
        .find(|s| s.code.eq_ignore_ascii_case(trimmed))
    {
        return Some(spec);
    }
    let lower = trimmed.to_ascii_lowercase().replace('_', "-");
    let alias = match lower.as_str() {
        "en" => "en-US",
        "en-au" => "en-AU",
        "zh-cn" | "zh" => "zh-Hans",
        "zh-tw" | "zh-hk" => "zh-Hant",
        "ja-jp" => "ja",
        "ko-kr" => "ko",
        "es" => "es-ES",
        "es-419" => "es-MX",
        "fr" => "fr-FR",
        "fr-ca" => "fr-CA",
        "de" => "de-DE",
        "pt" => "pt-BR",
        "it-it" => "it",
        "ru-ru" => "ru",
        "ar-sa" => "ar",
        "iw" | "iw-il" => "he",
        "hi-in" => "hi",
        "tr-tr" => "tr",
        "nl" => "nl-NL",
        "pl-pl" => "pl",
        "uk-ua" => "uk",
        "sv-se" => "sv",
        "da-dk" => "da",
        "el-gr" => "el",
        "cs-cz" => "cs",
        _ => return None,
    };
    POPULAR_STORE_LOCALES.iter().find(|s| s.code == alias)
}

pub fn is_rtl_locale(code: &str) -> bool {
    let lower = code.trim().to_ascii_lowercase();
    ["ar", "he", "fa", "ur"].iter().any(|p| {
        lower == *p || lower.starts_with(&format!("{p}-")) || lower.starts_with(&format!("{p}_"))
    })
}

pub fn apple_fastlane_locale(code: &str) -> &str {
    if let Some(spec) = find_store_locale(code) {
        return spec.apple_fastlane;
    }
    code
}

pub fn play_fastlane_locale(code: &str) -> &str {
    if let Some(spec) = find_store_locale(code) {
        return spec.play_fastlane;
    }
    code
}

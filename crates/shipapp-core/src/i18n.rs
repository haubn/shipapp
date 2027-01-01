use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum UiLang {
    #[default]
    #[serde(rename = "en")]
    En,
    #[serde(rename = "zh-Hans", alias = "zh-CN", alias = "zh_cn", alias = "zh")]
    ZhHans,
    #[serde(rename = "zh-Hant", alias = "zh-TW", alias = "zh_tw", alias = "zh-HK")]
    ZhHant,
    #[serde(rename = "ja", alias = "ja-JP")]
    Ja,
    #[serde(rename = "ko", alias = "ko-KR")]
    Ko,
    #[serde(rename = "es", alias = "es-ES", alias = "es-MX")]
    Es,
    #[serde(rename = "pt", alias = "pt-BR", alias = "pt-PT")]
    Pt,
    #[serde(rename = "fr", alias = "fr-FR")]
    Fr,
    #[serde(rename = "de", alias = "de-DE")]
    De,
    #[serde(rename = "it", alias = "it-IT")]
    It,
    #[serde(rename = "ru", alias = "ru-RU")]
    Ru,
    #[serde(rename = "ar", alias = "ar-SA")]
    Ar,
    #[serde(rename = "hi", alias = "hi-IN")]
    Hi,
    #[serde(rename = "vi")]
    Vi,
    #[serde(rename = "id")]
    Id,
    #[serde(rename = "th")]
    Th,
    #[serde(rename = "tr", alias = "tr-TR")]
    Tr,
    #[serde(rename = "nl", alias = "nl-NL")]
    Nl,
    #[serde(rename = "pl", alias = "pl-PL")]
    Pl,
    #[serde(rename = "ms")]
    Ms,
}

impl UiLang {
    pub const ALL: &'static [UiLang] = &[
        Self::En,
        Self::ZhHans,
        Self::ZhHant,
        Self::Ja,
        Self::Ko,
        Self::Es,
        Self::Pt,
        Self::Fr,
        Self::De,
        Self::It,
        Self::Ru,
        Self::Ar,
        Self::Hi,
        Self::Vi,
        Self::Id,
        Self::Th,
        Self::Tr,
        Self::Nl,
        Self::Pl,
        Self::Ms,
    ];

    pub fn next(self) -> Self {
        let pos = Self::ALL
            .iter()
            .position(|&l| l == self)
            .unwrap_or(0);
        Self::ALL[(pos + 1) % Self::ALL.len()]
    }

    pub fn toggle(self) -> Self {
        self.next()
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::ZhHans => "zh-Hans",
            Self::ZhHant => "zh-Hant",
            Self::Ja => "ja",
            Self::Ko => "ko",
            Self::Es => "es",
            Self::Pt => "pt",
            Self::Fr => "fr",
            Self::De => "de",
            Self::It => "it",
            Self::Ru => "ru",
            Self::Ar => "ar",
            Self::Hi => "hi",
            Self::Vi => "vi",
            Self::Id => "id",
            Self::Th => "th",
            Self::Tr => "tr",
            Self::Nl => "nl",
            Self::Pl => "pl",
            Self::Ms => "ms",
        }
    }

    pub fn short_badge(self) -> &'static str {
        match self {
            Self::En => "EN",
            Self::ZhHans => "简中",
            Self::ZhHant => "繁中",
            Self::Ja => "JA",
            Self::Ko => "KO",
            Self::Es => "ES",
            Self::Pt => "PT",
            Self::Fr => "FR",
            Self::De => "DE",
            Self::It => "IT",
            Self::Ru => "RU",
            Self::Ar => "AR",
            Self::Hi => "HI",
            Self::Vi => "VI",
            Self::Id => "ID",
            Self::Th => "TH",
            Self::Tr => "TR",
            Self::Nl => "NL",
            Self::Pl => "PL",
            Self::Ms => "MS",
        }
    }

    pub fn native_name(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::ZhHans => "简体中文",
            Self::ZhHant => "繁體中文",
            Self::Ja => "日本語",
            Self::Ko => "한국어",
            Self::Es => "Español",
            Self::Pt => "Português",
            Self::Fr => "Français",
            Self::De => "Deutsch",
            Self::It => "Italiano",
            Self::Ru => "Русский",
            Self::Ar => "العربية",
            Self::Hi => "हिन्दी",
            Self::Vi => "Tiếng Việt",
            Self::Id => "Bahasa Indonesia",
            Self::Th => "ภาษาไทย",
            Self::Tr => "Türkçe",
            Self::Nl => "Nederlands",
            Self::Pl => "Polski",
            Self::Ms => "Bahasa Melayu",
        }
    }

    pub fn english_name(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::ZhHans => "Chinese (Simplified)",
            Self::ZhHant => "Chinese (Traditional)",
            Self::Ja => "Japanese",
            Self::Ko => "Korean",
            Self::Es => "Spanish",
            Self::Pt => "Portuguese",
            Self::Fr => "French",
            Self::De => "German",
            Self::It => "Italian",
            Self::Ru => "Russian",
            Self::Ar => "Arabic",
            Self::Hi => "Hindi",
            Self::Vi => "Vietnamese",
            Self::Id => "Indonesian",
            Self::Th => "Thai",
            Self::Tr => "Turkish",
            Self::Nl => "Dutch",
            Self::Pl => "Polish",
            Self::Ms => "Malay",
        }
    }

    pub fn from_code(raw: &str) -> Option<Self> {
        let lower = raw.trim().to_ascii_lowercase().replace('_', "-");
        if lower.is_empty() {
            return None;
        }
        if lower.starts_with("en") {
            Some(Self::En)
        } else if lower.starts_with("zh-hant")
            || lower.starts_with("zh-tw")
            || lower.starts_with("zh-hk")
            || lower.starts_with("zh-mo")
        {
            Some(Self::ZhHant)
        } else if lower.starts_with("zh") {
            Some(Self::ZhHans)
        } else if lower.starts_with("ja") {
            Some(Self::Ja)
        } else if lower.starts_with("ko") {
            Some(Self::Ko)
        } else if lower.starts_with("es") {
            Some(Self::Es)
        } else if lower.starts_with("pt") {
            Some(Self::Pt)
        } else if lower.starts_with("fr") {
            Some(Self::Fr)
        } else if lower.starts_with("de") {
            Some(Self::De)
        } else if lower.starts_with("it") {
            Some(Self::It)
        } else if lower.starts_with("ru") {
            Some(Self::Ru)
        } else if lower.starts_with("ar") {
            Some(Self::Ar)
        } else if lower.starts_with("hi") {
            Some(Self::Hi)
        } else if lower.starts_with("vi") {
            Some(Self::Vi)
        } else if lower.starts_with("id") {
            Some(Self::Id)
        } else if lower.starts_with("th") {
            Some(Self::Th)
        } else if lower.starts_with("tr") {
            Some(Self::Tr)
        } else if lower.starts_with("nl") {
            Some(Self::Nl)
        } else if lower.starts_with("pl") {
            Some(Self::Pl)
        } else if lower.starts_with("ms") {
            Some(Self::Ms)
        } else {
            None
        }
    }

    pub fn detect_system_lang() -> Self {
        for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
            if let Ok(val) = std::env::var(var) {
                let tag = val.split('.').next().unwrap_or(&val);
                if let Some(lang) = Self::from_code(tag) {
                    return lang;
                }
            }
        }
        Self::En
    }

    pub fn pick<'a>(self, vi: &'a str, en: &'a str) -> &'a str {
        match self {
            Self::Vi => vi,
            Self::En => en,
            other => crate::i18n_catalog::translate_phrase(other, en).unwrap_or(en),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct UiPrefs {
    ui_lang: UiLang,
}

pub fn ui_prefs_path() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("APPDATA").map(|p| PathBuf::from(p).join("ShipApp").join("ui_prefs.json"))
    }
    #[cfg(not(target_os = "windows"))]
    {
        if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME")
            && !xdg.is_empty()
        {
            return Some(PathBuf::from(xdg).join("shipapp").join("ui_prefs.json"));
        }
        std::env::var_os("HOME").map(|h| {
            PathBuf::from(h)
                .join(".config")
                .join("shipapp")
                .join("ui_prefs.json")
        })
    }
}

pub fn load_ui_lang() -> UiLang {
    let Some(path) = ui_prefs_path() else {
        return UiLang::En;
    };
    let Ok(raw) = fs::read_to_string(&path) else {
        return UiLang::En;
    };
    serde_json::from_str::<UiPrefs>(&raw)
        .map(|p| p.ui_lang)
        .unwrap_or(UiLang::En)
}

pub fn save_ui_lang(lang: UiLang) -> Result<()> {
    let Some(path) = ui_prefs_path() else {
        return Ok(());
    };
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).with_context(|| {
            format!("Failed to create config directory {}", parent.display())
        })?;
    }
    let json = serde_json::to_string_pretty(&UiPrefs { ui_lang: lang })
        .context("Failed to serialize UI preferences")?;
    fs::write(&path, json)
        .with_context(|| format!("Failed to write UI preferences to {}", path.display()))?;
    Ok(())
}

pub fn format_export_complete(lang: UiLang, count: usize, elapsed_ms: u128) -> String {
    match lang {
        UiLang::En => format!("Exported {count} files in {elapsed_ms} ms!"),
        UiLang::ZhHans => format!("已在 {elapsed_ms} 毫秒内导出 {count} 个文件！"),
        UiLang::ZhHant => format!("已在 {elapsed_ms} 毫秒內匯出 {count} 個檔案！"),
        UiLang::Ja => format!("{count} 件のファイルを {elapsed_ms} ms で書き出しました！"),
        UiLang::Ko => format!("{elapsed_ms}ms 만에 파일 {count}개를 내보냈습니다!"),
        UiLang::Es => format!("¡{count} archivos exportados en {elapsed_ms} ms!"),
        UiLang::Pt => format!("{count} arquivos exportados em {elapsed_ms} ms!"),
        UiLang::Fr => format!("{count} fichiers exportés en {elapsed_ms} ms !"),
        UiLang::De => format!("{count} Dateien in {elapsed_ms} ms exportiert!"),
        UiLang::It => format!("{count} file esportati in {elapsed_ms} ms!"),
        UiLang::Ru => format!("Экспортировано файлов: {count} за {elapsed_ms} мс!"),
        UiLang::Ar => format!("تم تصدير {count} ملفاً خلال {elapsed_ms} مللي ثانية!"),
        UiLang::Hi => format!("{elapsed_ms} ms में {count} फ़ाइलें निर्यात हो गईं!"),
        UiLang::Vi => format!("Đã xuất xong {count} file trong {elapsed_ms} ms!"),
        UiLang::Id => format!("Berhasil mengekspor {count} file dalam {elapsed_ms} md!"),
        UiLang::Th => format!("ส่งออก {count} ไฟล์เสร็จสิ้นใน {elapsed_ms} มิลลิวินาที!"),
        UiLang::Tr => format!("{count} dosya {elapsed_ms} ms içinde dışa aktarıldı!"),
        UiLang::Nl => format!("{count} bestanden geëxporteerd in {elapsed_ms} ms!"),
        UiLang::Pl => format!("Wyeksportowano {count} plików w {elapsed_ms} ms!"),
        UiLang::Ms => format!("{count} fail berjaya dieksport dalam {elapsed_ms} ms!"),
    }
}

#[derive(Debug, Clone, Copy)]
pub enum TextKey {
    TabScreenshots,
    TabFeatureGraphic,
    TabAppIcon,
    TabExport,
    ActionOpen,
    ActionSave,
    ActionSaveAs,
    ActionNew,
    ActionExport,
    ActionAddSlide,
    ActionDuplicate,
    ActionDelete,
    ActionPickImage,
    ActionClear,
    ActionSyncColors,
    ActionApplySlide,
    ActionApplyAll,
    ActionRevealFolder,
    ActionAddLocale,
    SectionSlides,
    SectionTemplates,
    SectionScreenshotImage,
    SectionLocalizedCopy,
    SectionLayoutFrame,
    SectionBackgroundColors,
    SectionDeviceTargets,
    SectionLocalizations,
    SectionExportSettings,
    SectionValidation,
    LabelAppName,
    LabelBundleId,
    LabelBadge,
    LabelHeadline,
    LabelSubtitle,
    LabelTagline,
    LabelLayout,
    LabelDeviceFrame,
    LabelDeviceScale,
    LabelDeviceOffsetY,
    LabelHeadlineScale,
    LabelShadow,
    LabelBgMode,
    LabelBgSolid,
    LabelBgGradient,
    LabelBgMesh,
    LabelGradientAngle,
    LabelShowGrid,
    LabelShowIcon,
    LabelShowPhonePreview,
    LabelSafeZoneGuide,
    LabelIconPadding,
    LabelFlattenAlpha,
    LabelIosIconset,
    LabelAndroidMipmap,
    LabelOutputDir,
    LabelExportLayout,
    LabelImageFormat,
    LabelCreateZip,
    LabelPlayFrameless,
    LabelRequired,
    LabelPlaceholderNote,
    StatusReady,
    StatusExporting,
    StatusDirty,
    StatusSaved,
}

impl TextKey {
    pub const ALL: &'static [TextKey] = &[
        Self::TabScreenshots,
        Self::TabFeatureGraphic,
        Self::TabAppIcon,
        Self::TabExport,
        Self::ActionOpen,
        Self::ActionSave,
        Self::ActionSaveAs,
        Self::ActionNew,
        Self::ActionExport,
        Self::ActionAddSlide,
        Self::ActionDuplicate,
        Self::ActionDelete,
        Self::ActionPickImage,
        Self::ActionClear,
        Self::ActionSyncColors,
        Self::ActionApplySlide,
        Self::ActionApplyAll,
        Self::ActionRevealFolder,
        Self::ActionAddLocale,
        Self::SectionSlides,
        Self::SectionTemplates,
        Self::SectionScreenshotImage,
        Self::SectionLocalizedCopy,
        Self::SectionLayoutFrame,
        Self::SectionBackgroundColors,
        Self::SectionDeviceTargets,
        Self::SectionLocalizations,
        Self::SectionExportSettings,
        Self::SectionValidation,
        Self::LabelAppName,
        Self::LabelBundleId,
        Self::LabelBadge,
        Self::LabelHeadline,
        Self::LabelSubtitle,
        Self::LabelTagline,
        Self::LabelLayout,
        Self::LabelDeviceFrame,
        Self::LabelDeviceScale,
        Self::LabelDeviceOffsetY,
        Self::LabelHeadlineScale,
        Self::LabelShadow,
        Self::LabelBgMode,
        Self::LabelBgSolid,
        Self::LabelBgGradient,
        Self::LabelBgMesh,
        Self::LabelGradientAngle,
        Self::LabelShowGrid,
        Self::LabelShowIcon,
        Self::LabelShowPhonePreview,
        Self::LabelSafeZoneGuide,
        Self::LabelIconPadding,
        Self::LabelFlattenAlpha,
        Self::LabelIosIconset,
        Self::LabelAndroidMipmap,
        Self::LabelOutputDir,
        Self::LabelExportLayout,
        Self::LabelImageFormat,
        Self::LabelCreateZip,
        Self::LabelPlayFrameless,
        Self::LabelRequired,
        Self::LabelPlaceholderNote,
        Self::StatusReady,
        Self::StatusExporting,
        Self::StatusDirty,
        Self::StatusSaved,
    ];
}

pub fn tr(lang: UiLang, key: TextKey) -> &'static str {
    use TextKey::*;
    match key {
        TabScreenshots => lang.pick("Ảnh chụp màn hình", "Screenshots"),
        TabFeatureGraphic => lang.pick("Feature Graphic", "Feature Graphic"),
        TabAppIcon => lang.pick("Biểu tượng ứng dụng", "App Icon"),
        TabExport => lang.pick("Kiểm tra & Xuất", "Validate & Export"),
        ActionOpen => lang.pick("Mở", "Open"),
        ActionSave => lang.pick("Lưu", "Save"),
        ActionSaveAs => lang.pick("Lưu thành…", "Save As…"),
        ActionNew => lang.pick("Mới", "New"),
        ActionExport => lang.pick("Xuất ảnh", "Export"),
        ActionAddSlide => lang.pick("Thêm slide", "Add slide"),
        ActionDuplicate => lang.pick("Nhân bản", "Duplicate"),
        ActionDelete => lang.pick("Xóa", "Delete"),
        ActionPickImage => lang.pick("Chọn ảnh…", "Pick Image…"),
        ActionClear => lang.pick("Xóa ảnh", "Clear"),
        ActionSyncColors => lang.pick("Đồng bộ màu từ Slide 1", "Sync colors from Slide 1"),
        ActionApplySlide => lang.pick("Slide này", "This slide"),
        ActionApplyAll => lang.pick("Tất cả", "Apply all"),
        ActionRevealFolder => lang.pick("Mở thư mục xuất", "Reveal Folder"),
        ActionAddLocale => lang.pick("Thêm ngôn ngữ", "Add Locale"),
        SectionSlides => lang.pick("Danh sách slide", "Slides"),
        SectionTemplates => lang.pick("Mẫu thiết kế", "Templates"),
        SectionScreenshotImage => lang.pick("Ảnh chụp nguồn", "Source Screenshot"),
        SectionLocalizedCopy => lang.pick("Nội dung theo ngôn ngữ", "Localized Copy"),
        SectionLayoutFrame => lang.pick("Bố cục & Khung máy", "Layout & Device Frame"),
        SectionBackgroundColors => lang.pick("Nền & Màu sắc", "Background & Colors"),
        SectionDeviceTargets => lang.pick("Kích thước xuất (Chuẩn 2026)", "Export Targets (2026 Specs)"),
        SectionLocalizations => lang.pick("Quản lý ngôn ngữ", "Localizations"),
        SectionExportSettings => lang.pick("Cài đặt xuất file", "Export Settings"),
        SectionValidation => lang.pick("Kiểm tra chuẩn Store", "Store Compliance Check"),
        LabelAppName => lang.pick("Tên ứng dụng", "App Name"),
        LabelBundleId => lang.pick("Bundle / Package ID", "Bundle / Package ID"),
        LabelBadge => lang.pick("Nhãn ngắn (Badge)", "Badge"),
        LabelHeadline => lang.pick("Tiêu đề chính", "Headline"),
        LabelSubtitle => lang.pick("Mô tả phụ", "Subtitle"),
        LabelTagline => lang.pick("Thông điệp ngắn", "Tagline"),
        LabelLayout => lang.pick("Bố cục", "Layout"),
        LabelDeviceFrame => lang.pick("Khung thiết bị", "Device Frame"),
        LabelDeviceScale => lang.pick("Tỉ lệ khung máy", "Device Scale"),
        LabelDeviceOffsetY => lang.pick("Vị trí dọc (Y)", "Vertical Offset (Y)"),
        LabelHeadlineScale => lang.pick("Cỡ tiêu đề", "Headline Size"),
        LabelShadow => lang.pick("Đổ bóng studio", "Studio Shadow"),
        LabelBgMode => lang.pick("Kiểu nền", "Background Style"),
        LabelBgSolid => lang.pick("Màu đơn", "Solid"),
        LabelBgGradient => lang.pick("Gradient", "Gradient"),
        LabelBgMesh => lang.pick("Mesh Glow", "Mesh Glow"),
        LabelGradientAngle => lang.pick("Góc gradient", "Gradient Angle"),
        LabelShowGrid => lang.pick("Lưới trang trí", "Subtle Grid"),
        LabelShowIcon => lang.pick("Hiện App Icon", "Show App Icon"),
        LabelShowPhonePreview => lang.pick("Hiện khung điện thoại", "Show Phone Preview"),
        LabelSafeZoneGuide => lang.pick("Lưới vùng an toàn (chỉ xem trước)", "Safe-Zone Guide (preview only)"),
        LabelIconPadding => lang.pick("Lề biểu tượng (%)", "Icon Padding (%)"),
        LabelFlattenAlpha => lang.pick("Loại bỏ kênh alpha cho App Store", "Flatten alpha for App Store"),
        LabelIosIconset => lang.pick("Xuất Xcode AppIcon.appiconset", "Export Xcode AppIcon.appiconset"),
        LabelAndroidMipmap => lang.pick("Xuất Android res/mipmap-*", "Export Android res/mipmap-*"),
        LabelOutputDir => lang.pick("Thư mục đầu ra", "Output Directory"),
        LabelExportLayout => lang.pick("Cấu trúc thư mục", "Folder Structure"),
        LabelImageFormat => lang.pick("Định dạng ảnh", "Image Format"),
        LabelCreateZip => lang.pick("Đóng gói thêm file .ZIP", "Create .ZIP archive"),
        LabelPlayFrameless => lang.pick("Google Play: tự động bỏ khung máy", "Google Play: frameless screenshots"),
        LabelRequired => lang.pick("Bắt buộc", "Required"),
        LabelPlaceholderNote => lang.pick(
            "Đang hiển thị giao diện mẫu — hãy chọn ảnh chụp thật để xuất bản chính thức.",
            "Showing built-in placeholder UI — pick a real screenshot before publishing.",
        ),
        StatusReady => lang.pick("Sẵn sàng xuất", "Ready to export"),
        StatusExporting => lang.pick("Đang xuất bộ ảnh…", "Exporting store assets…"),
        StatusDirty => lang.pick("Chưa lưu", "Unsaved"),
        StatusSaved => lang.pick("Đã lưu", "Saved"),
    }
}

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UiLang {
    #[default]
    Vi,
    En,
}

impl UiLang {
    pub fn toggle(self) -> Self {
        match self {
            Self::Vi => Self::En,
            Self::En => Self::Vi,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::Vi => "vi",
            Self::En => "en",
        }
    }

    pub fn pick<'a>(self, vi: &'a str, en: &'a str) -> &'a str {
        match self {
            Self::Vi => vi,
            Self::En => en,
        }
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

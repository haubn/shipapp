use anyhow::{Context, Result};
use image::{ColorType, ImageReader};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

use crate::i18n::UiLang;
use crate::model::{DeviceFrameStyle, ShipProject};
use crate::project_io::resolve_asset_path;
use crate::specs::{DeviceTarget, StorePlatform};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ValidationSeverity {
    Pass,
    Warning,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationItem {
    pub code: String,
    pub severity: ValidationSeverity,
    pub platform: Option<StorePlatform>,
    pub title_vi: String,
    pub title_en: String,
    pub detail_vi: String,
    pub detail_en: String,
}

impl ValidationItem {
    pub fn title(&self, lang: UiLang) -> &str {
        lang.pick(&self.title_vi, &self.title_en)
    }

    pub fn detail(&self, lang: UiLang) -> &str {
        lang.pick(&self.detail_vi, &self.detail_en)
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ValidationReport {
    pub items: Vec<ValidationItem>,
}

impl ValidationReport {
    pub fn error_count(&self) -> usize {
        self.items
            .iter()
            .filter(|i| i.severity == ValidationSeverity::Error)
            .count()
    }

    pub fn warning_count(&self) -> usize {
        self.items
            .iter()
            .filter(|i| i.severity == ValidationSeverity::Warning)
            .count()
    }

    pub fn pass_count(&self) -> usize {
        self.items
            .iter()
            .filter(|i| i.severity == ValidationSeverity::Pass)
            .count()
    }

    pub fn is_ready(&self) -> bool {
        self.error_count() == 0
    }
}

pub fn validate_project(project: &ShipProject, project_dir: Option<&Path>) -> ValidationReport {
    let mut items = Vec::new();

    // App name check
    if project.app_name.trim().is_empty() {
        items.push(ValidationItem {
            code: "APP_NAME_EMPTY".into(),
            severity: ValidationSeverity::Warning,
            platform: None,
            title_vi: "Tên ứng dụng đang trống".into(),
            title_en: "App name is empty".into(),
            detail_vi: "Nên đặt tên ứng dụng để đặt tên file ZIP và monogram biểu tượng.".into(),
            detail_en: "Set an app name for ZIP naming and default icon monogram.".into(),
        });
    }

    // Slide count checks
    let slide_count = project.slides.len();
    if slide_count == 0 {
        items.push(ValidationItem {
            code: "NO_SLIDES".into(),
            severity: ValidationSeverity::Error,
            platform: None,
            title_vi: "Chưa có slide ảnh chụp nào".into(),
            title_en: "No screenshot slides".into(),
            detail_vi: "Cần ít nhất 1 slide để xuất cho App Store và ít nhất 2 slide cho Google Play.".into(),
            detail_en: "At least 1 slide is required for App Store and 2 for Google Play.".into(),
        });
    } else if project.target_platforms.includes_app_store() {
        if slide_count > 10 {
            items.push(ValidationItem {
                code: "APP_STORE_TOO_MANY_SLIDES".into(),
                severity: ValidationSeverity::Error,
                platform: Some(StorePlatform::AppStore),
                title_vi: format!("App Store vượt giới hạn ảnh ({slide_count}/10)"),
                title_en: format!("App Store screenshot limit exceeded ({slide_count}/10)"),
                detail_vi: "App Store Connect chỉ cho phép tối đa 10 ảnh mỗi kích thước thiết bị.".into(),
                detail_en: "App Store Connect allows at most 10 screenshots per device size.".into(),
            });
        } else {
            items.push(ValidationItem {
                code: "APP_STORE_SLIDE_COUNT".into(),
                severity: ValidationSeverity::Pass,
                platform: Some(StorePlatform::AppStore),
                title_vi: format!("Số lượng ảnh App Store hợp lệ ({slide_count}/10)"),
                title_en: format!("App Store slide count valid ({slide_count}/10)"),
                detail_vi: "Đáp ứng chuẩn 1–10 ảnh mỗi kích thước màn hình.".into(),
                detail_en: "Meets the 1–10 screenshot limit per display size.".into(),
            });
        }
    }

    // App Store checks
    if project.target_platforms.includes_app_store() {
        // App Store required iPhone target (2026: 6.3" 1206×2622 or 6.9" 1320×2868)
        let has_ios_primary = project.is_target_enabled(DeviceTarget::IosPhone63)
            || project.is_target_enabled(DeviceTarget::IosPhone69);
        if has_ios_primary {
            items.push(ValidationItem {
                code: "IOS_REQUIRED_TARGET".into(),
                severity: ValidationSeverity::Pass,
                platform: Some(StorePlatform::AppStore),
                title_vi: "Đã bật kích thước iPhone chuẩn 2026".into(),
                title_en: "Required 2026 iPhone target enabled".into(),
                detail_vi: "App Store Connect yêu cầu bộ iPhone 6.3\" (1206×2622) hoặc 6.9\" (1320×2868).".into(),
                detail_en: "App Store Connect accepts iPhone 6.3\" (1206×2622) or 6.9\" (1320×2868).".into(),
            });
        } else {
            items.push(ValidationItem {
                code: "IOS_MISSING_REQUIRED_TARGET".into(),
                severity: ValidationSeverity::Error,
                platform: Some(StorePlatform::AppStore),
                title_vi: "Thiếu kích thước iPhone bắt buộc".into(),
                title_en: "Missing required iPhone target".into(),
                detail_vi: "Hãy bật ít nhất iPhone 6.3\" (1206×2622) hoặc iPhone 6.9\" (1320×2868).".into(),
                detail_en: "Enable iPhone 6.3\" (1206×2622) or iPhone 6.9\" (1320×2868).".into(),
            });
        }

        // App Store icon alpha flattening
        if project.export.include_app_store_icon {
            if project.icon.flatten_alpha_for_app_store {
                items.push(ValidationItem {
                    code: "IOS_ICON_NO_ALPHA".into(),
                    severity: ValidationSeverity::Pass,
                    platform: Some(StorePlatform::AppStore),
                    title_vi: "App Store Icon 1024×1024 không có kênh alpha".into(),
                    title_en: "App Store 1024×1024 Icon has no alpha".into(),
                    detail_vi: "Sẽ xuất định dạng PNG 24-bit RGB chuẩn Xcode / App Store Connect.".into(),
                    detail_en: "Exported as opaque 24-bit RGB PNG per App Store Connect rules.".into(),
                });
            } else {
                items.push(ValidationItem {
                    code: "IOS_ICON_ALPHA_WARN".into(),
                    severity: ValidationSeverity::Warning,
                    platform: Some(StorePlatform::AppStore),
                    title_vi: "Chưa bật làm phẳng alpha cho App Store Icon".into(),
                    title_en: "Alpha flattening disabled for App Store Icon".into(),
                    detail_vi: "App Store từ chối icon 1024×1024 có kênh trong suốt (alpha).".into(),
                    detail_en: "App Store rejects 1024×1024 icons containing alpha transparency.".into(),
                });
            }
        }
    }

    // Google Play checks
    if project.target_platforms.includes_google_play() {
        if project.is_target_enabled(DeviceTarget::PlayPhonePortrait) {
            items.push(ValidationItem {
                code: "PLAY_REQUIRED_TARGET".into(),
                severity: ValidationSeverity::Pass,
                platform: Some(StorePlatform::GooglePlay),
                title_vi: "Đã bật Google Play Phone 1080×1920".into(),
                title_en: "Google Play Phone 1080×1920 enabled".into(),
                detail_vi: "Tỉ lệ 9:16, xuất PNG 24-bit không alpha, giới hạn <= 8 MB.".into(),
                detail_en: "9:16 aspect, 24-bit RGB PNG without alpha, <= 8 MB limit.".into(),
            });
        } else {
            items.push(ValidationItem {
                code: "PLAY_MISSING_PHONE".into(),
                severity: ValidationSeverity::Error,
                platform: Some(StorePlatform::GooglePlay),
                title_vi: "Thiếu ảnh Google Play Phone (1080×1920)".into(),
                title_en: "Missing Google Play Phone target (1080×1920)".into(),
                detail_vi: "Google Play Console yêu cầu ít nhất 2 ảnh chụp màn hình điện thoại.".into(),
                detail_en: "Google Play Console requires at least 2 phone screenshots.".into(),
            });
        }

        if (2..=8).contains(&slide_count) {
            items.push(ValidationItem {
                code: "PLAY_SLIDE_COUNT".into(),
                severity: ValidationSeverity::Pass,
                platform: Some(StorePlatform::GooglePlay),
                title_vi: format!("Số lượng ảnh Google Play hợp lệ ({slide_count}/8)"),
                title_en: format!("Google Play slide count valid ({slide_count}/8)"),
                detail_vi: "Đáp ứng khuyến nghị 2–8 ảnh mỗi loại thiết bị.".into(),
                detail_en: "Meets Google Play's 2–8 screenshots guideline per device.".into(),
            });
        } else if slide_count == 1 || slide_count > 8 {
            items.push(ValidationItem {
                code: "PLAY_SLIDE_COUNT_WARN".into(),
                severity: ValidationSeverity::Warning,
                platform: Some(StorePlatform::GooglePlay),
                title_vi: format!("Số lượng ảnh Google Play ngoài chuẩn 2–8 ({slide_count})"),
                title_en: format!("Google Play slide count outside 2–8 ({slide_count})"),
                detail_vi: "Google Play yêu cầu 2–8 ảnh điện thoại; exporter sẽ lấy tối đa 8 ảnh đầu cho thư mục Fastlane supply.".into(),
                detail_en: "Google Play expects 2–8 phone screenshots; Fastlane supply export uses the first 8.".into(),
            });
        }

        if project.export.include_feature_graphic {
            items.push(ValidationItem {
                code: "PLAY_FEATURE_GRAPHIC".into(),
                severity: ValidationSeverity::Pass,
                platform: Some(StorePlatform::GooglePlay),
                title_vi: "Sẽ xuất Feature Graphic 1024×500 (không alpha)".into(),
                title_en: "Feature Graphic 1024×500 enabled (no alpha)".into(),
                detail_vi: "Đường lưới vùng an toàn tự động ẩn khi xuất file thật.".into(),
                detail_en: "Safe-zone guide lines are automatically excluded on export.".into(),
            });
        } else {
            items.push(ValidationItem {
                code: "PLAY_FEATURE_GRAPHIC_MISSING".into(),
                severity: ValidationSeverity::Warning,
                platform: Some(StorePlatform::GooglePlay),
                title_vi: "Chưa bật xuất Feature Graphic 1024×500".into(),
                title_en: "Feature Graphic 1024×500 disabled".into(),
                detail_vi: "Google Play bắt buộc có Feature Graphic để phát hành Store Listing.".into(),
                detail_en: "Google Play requires a Feature Graphic to publish a store listing.".into(),
            });
        }

        if project.export.include_google_play_icon {
            items.push(ValidationItem {
                code: "PLAY_ICON_OK".into(),
                severity: ValidationSeverity::Pass,
                platform: Some(StorePlatform::GooglePlay),
                title_vi: "Sẽ xuất Google Play Icon 512×512 (RGBA <= 1024 KB)".into(),
                title_en: "Google Play 512×512 Icon enabled (RGBA <= 1024 KB)".into(),
                detail_vi: "Đúng chuẩn 32-bit PNG có alpha và kiểm tra dung lượng sau xuất.".into(),
                detail_en: "32-bit PNG with alpha; size checked automatically after export.".into(),
            });
        }

        // Play frameless recommendation
        let any_framed = project
            .slides
            .iter()
            .any(|s| s.device_frame != DeviceFrameStyle::Frameless);
        if any_framed && !project.export.google_play_frameless_override {
            items.push(ValidationItem {
                code: "PLAY_FRAME_TIP".into(),
                severity: ValidationSeverity::Warning,
                platform: Some(StorePlatform::GooglePlay),
                title_vi: "Mẹo Google Play: nên cân nhắc chế độ không khung".into(),
                title_en: "Google Play tip: consider frameless screenshots".into(),
                detail_vi: "Một số kiểm duyệt Play khuyến khích ảnh UI thực tế ít khung máy. Bật tùy chọn 'Google Play: bỏ khung máy' nếu cần.".into(),
                detail_en: "Google Play guidelines favor clean UI screenshots. Enable 'Google Play: frameless override' if needed.".into(),
            });
        }
    }

    // Asset file checks & placeholder detection
    let mut placeholders = 0usize;
    let mut missing_files = 0usize;
    for (idx, slide) in project.slides.iter().enumerate() {
        let mut has_real = false;
        if let Some(raw) = slide.screenshot_path.as_ref().filter(|s| !s.trim().is_empty()) {
            let p = resolve_asset_path(raw, project_dir);
            if p.is_file() {
                has_real = true;
            } else {
                missing_files += 1;
                items.push(ValidationItem {
                    code: format!("MISSING_SHOT_{}", idx + 1),
                    severity: ValidationSeverity::Error,
                    platform: None,
                    title_vi: format!("Không tìm thấy ảnh nguồn Slide {}", idx + 1),
                    title_en: format!("Missing screenshot file on Slide {}", idx + 1),
                    detail_vi: format!("Đường dẫn không tồn tại: {}", p.display()),
                    detail_en: format!("Path does not exist: {}", p.display()),
                });
            }
        }
        for (loc, raw) in &slide.localized_screenshots {
            if !raw.trim().is_empty() {
                let p = resolve_asset_path(raw, project_dir);
                if p.is_file() {
                    has_real = true;
                } else {
                    missing_files += 1;
                    items.push(ValidationItem {
                        code: format!("MISSING_LOC_SHOT_{}_{}", idx + 1, loc),
                        severity: ValidationSeverity::Error,
                        platform: None,
                        title_vi: format!("Thiếu ảnh locale '{loc}' ở Slide {}", idx + 1),
                        title_en: format!("Missing '{loc}' screenshot on Slide {}", idx + 1),
                        detail_vi: format!("Đường dẫn không tồn tại: {}", p.display()),
                        detail_en: format!("Path does not exist: {}", p.display()),
                    });
                }
            }
        }
        if !has_real {
            placeholders += 1;
        }
    }

    if let Some(raw) = project.icon.source_path.as_ref().filter(|s| !s.trim().is_empty()) {
        let p = resolve_asset_path(raw, project_dir);
        if !p.is_file() {
            missing_files += 1;
            items.push(ValidationItem {
                code: "MISSING_ICON_FILE".into(),
                severity: ValidationSeverity::Error,
                platform: None,
                title_vi: "Không tìm thấy file App Icon nguồn".into(),
                title_en: "Missing source App Icon file".into(),
                detail_vi: format!("Đường dẫn không tồn tại: {}", p.display()),
                detail_en: format!("Path does not exist: {}", p.display()),
            });
        }
    }

    if placeholders > 0 && missing_files == 0 {
        items.push(ValidationItem {
            code: "PLACEHOLDER_SLIDES".into(),
            severity: ValidationSeverity::Warning,
            platform: None,
            title_vi: format!("{placeholders} slide đang dùng giao diện mẫu"),
            title_en: format!("{placeholders} slide(s) using built-in placeholder UI"),
            detail_vi: "Có thể xuất thử ngay, nhưng hãy thay bằng ảnh chụp màn hình thật trước khi nộp Store.".into(),
            detail_en: "Fine for previews, but replace with real app screenshots before submitting.".into(),
        });
    }

    // Empty localized headlines warning
    let mut empty_copy = 0usize;
    for loc in &project.locales {
        for slide in &project.slides {
            let empty = slide
                .texts
                .get(&loc.code)
                .map(|t| t.headline.trim().is_empty())
                .unwrap_or(true);
            if empty {
                empty_copy += 1;
            }
        }
    }
    if empty_copy > 0 {
        items.push(ValidationItem {
            code: "EMPTY_LOCALE_HEADLINES".into(),
            severity: ValidationSeverity::Warning,
            platform: None,
            title_vi: format!("Có {empty_copy} tiêu đề slide trống theo ngôn ngữ"),
            title_en: format!("{empty_copy} empty localized slide headline(s)"),
            detail_vi: "Khi xuất sẽ tự động fallback sang ngôn ngữ chính đầu tiên.".into(),
            detail_en: "Missing translations will fall back to the primary locale on export.".into(),
        });
    }

    if !project.store_listings.is_empty() {
        let mut seo_errors = 0usize;
        for (loc, listing) in &project.store_listings {
            let checks: &[(&str, &str, usize, Option<StorePlatform>)] = &[
                ("play_title", &listing.play_title, 30, Some(StorePlatform::GooglePlay)),
                ("play_short_description", &listing.play_short_description, 80, Some(StorePlatform::GooglePlay)),
                ("play_full_description", &listing.play_full_description, 4000, Some(StorePlatform::GooglePlay)),
                ("app_store_name", &listing.app_store_name, 30, Some(StorePlatform::AppStore)),
                ("app_store_subtitle", &listing.app_store_subtitle, 30, Some(StorePlatform::AppStore)),
                ("app_store_keywords", &listing.app_store_keywords, 100, Some(StorePlatform::AppStore)),
                ("app_store_promotional_text", &listing.app_store_promotional_text, 170, Some(StorePlatform::AppStore)),
                ("app_store_description", &listing.app_store_description, 4000, Some(StorePlatform::AppStore)),
                ("app_store_whats_new", &listing.app_store_whats_new, 4000, Some(StorePlatform::AppStore)),
            ];
            for &(field, val, limit, platform) in checks {
                let len = val.chars().count();
                if len > limit {
                    seo_errors += 1;
                    items.push(ValidationItem {
                        code: format!("SEO_LIMIT_{}_{}", loc, field.to_ascii_uppercase()),
                        severity: ValidationSeverity::Error,
                        platform,
                        title_vi: format!("Vượt giới hạn ký tự {field} ({loc}): {len}/{limit}"),
                        title_en: format!("{field} exceeds limit ({loc}): {len}/{limit}"),
                        detail_vi: format!("Rút gọn xuống tối đa {limit} ký tự trước khi cập nhật lên Store."),
                        detail_en: format!("Shorten to at most {limit} characters before publishing to the store."),
                    });
                }
            }
        }
        if seo_errors == 0 {
            items.push(ValidationItem {
                code: "STORE_LISTING_SEO_VALID".into(),
                severity: ValidationSeverity::Pass,
                platform: None,
                title_vi: format!(
                    "Metadata SEO hợp lệ cho {} ngôn ngữ",
                    project.store_listings.len()
                ),
                title_en: format!(
                    "SEO store listings valid across {} locale(s)",
                    project.store_listings.len()
                ),
                detail_vi: "Tất cả tiêu đề, phụ đề, từ khóa và mô tả đều nằm trong giới hạn 2026.".into(),
                detail_en: "All titles, subtitles, keywords, and descriptions meet 2026 store limits.".into(),
            });
        }
    }

    items.push(ValidationItem {
        code: "NO_ALPHA_SCREENSHOTS".into(),
        severity: ValidationSeverity::Pass,
        platform: None,
        title_vi: "Tự động xuất ảnh RGB 24-bit không kênh alpha".into(),
        title_en: "Automatic 24-bit RGB no-alpha screenshot export".into(),
        detail_vi: "Tránh lỗi 'Images can't include alpha channels' trên cả App Store và Google Play.".into(),
        detail_en: "Prevents alpha-channel rejection on both App Store and Google Play.".into(),
    });

    ValidationReport { items }
}

pub fn validate_exported_file(
    path: &Path,
    expected_w: u32,
    expected_h: u32,
    allow_alpha: bool,
    max_bytes: Option<u64>,
    platform: Option<StorePlatform>,
) -> Result<ValidationItem> {
    let meta = fs::metadata(path)
        .with_context(|| format!("Missing exported file {}", path.display()))?;
    let bytes = meta.len();
    let reader = ImageReader::open(path)
        .with_context(|| format!("Cannot open exported file {}", path.display()))?
        .with_guessed_format()
        .context("Cannot detect image format")?;
    let img = reader
        .decode()
        .with_context(|| format!("Cannot decode exported image {}", path.display()))?;
    let (w, h) = (img.width(), img.height());
    let color = img.color();
    let has_alpha = matches!(
        color,
        ColorType::Rgba8 | ColorType::Rgba16 | ColorType::La8 | ColorType::La16
    );
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("asset");

    let mut errors = Vec::new();
    if w != expected_w || h != expected_h {
        errors.push(format!("size {w}×{h} != {expected_w}×{expected_h}"));
    }
    if !allow_alpha && has_alpha {
        errors.push(format!("unexpected alpha channel ({color:?})"));
    }
    if let Some(limit) = max_bytes
        && bytes > limit {
            errors.push(format!("size {bytes} B > max {limit} B"));
        }

    if errors.is_empty() {
        Ok(ValidationItem {
            code: format!("FILE_OK_{name}"),
            severity: ValidationSeverity::Pass,
            platform,
            title_vi: format!("File chuẩn: {name} ({w}×{h})"),
            title_en: format!("Verified: {name} ({w}×{h})"),
            detail_vi: format!("{:?} • {:.1} KB", color, bytes as f64 / 1024.0),
            detail_en: format!("{:?} • {:.1} KB", color, bytes as f64 / 1024.0),
        })
    } else {
        Ok(ValidationItem {
            code: format!("FILE_ERR_{name}"),
            severity: ValidationSeverity::Error,
            platform,
            title_vi: format!("File lỗi: {name}"),
            title_en: format!("Verification failed: {name}"),
            detail_vi: errors.join(", "),
            detail_en: errors.join(", "),
        })
    }
}

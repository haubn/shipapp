use image::{ColorType, ImageReader, Rgba, RgbaImage};
use shipapp_core::{
    APP_STORE_ICON_SIZE, BackgroundStyle, DecorationStyle, DesignOverlay, DesignTemplate,
    DeviceTarget, ExportLayout, GOOGLE_PLAY_FEATURE_GRAPHIC, GOOGLE_PLAY_ICON_MAX_BYTES,
    GOOGLE_PLAY_ICON_SIZE, HexColor, LocalizedStoreListing, OutputFormat, OverlayContent, POPULAR_STORE_LOCALES,
    RenderEngine, ShapeKind, ShipProject, SlideLayout, TemplateCategory, TextKey, UiLang,
    ValidationSeverity, apple_fastlane_locale, built_in_templates, export_project, is_rtl_locale,
    load_project, play_fastlane_locale, save_project, starter_banner_text, starter_slide_text,
    template_ids, tr, validate_project,
};
use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::path::PathBuf;
use zip::ZipArchive;

fn temp_test_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "shipapp_test_{name}_{}_{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn rel_luminance(col: HexColor) -> f32 {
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

fn contrast_ratio(a: HexColor, b: HexColor) -> f32 {
    let la = rel_luminance(a);
    let lb = rel_luminance(b);
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

#[test]
fn spec_dimensions_match_2026_store_rules() {
    assert_eq!(DeviceTarget::IosPhone63.dimensions(), (1206, 2622));
    assert_eq!(DeviceTarget::IosPhone69.dimensions(), (1320, 2868));
    assert_eq!(DeviceTarget::IosPhone65.dimensions(), (1284, 2778));
    assert_eq!(DeviceTarget::IosIpad13.dimensions(), (2064, 2752));
    assert_eq!(DeviceTarget::IosIpad11.dimensions(), (1668, 2388));
    assert_eq!(DeviceTarget::PlayPhonePortrait.dimensions(), (1080, 1920));
    assert_eq!(DeviceTarget::PlayPhoneLandscape.dimensions(), (1920, 1080));
    assert_eq!(DeviceTarget::PlayTablet7.dimensions(), (1200, 1920));
    assert_eq!(DeviceTarget::PlayTablet10.dimensions(), (1600, 2560));
    assert_eq!(APP_STORE_ICON_SIZE, 1024);
    assert_eq!(GOOGLE_PLAY_ICON_SIZE, 512);
    assert_eq!(GOOGLE_PLAY_FEATURE_GRAPHIC, (1024, 500));
}

#[test]
fn built_in_templates_has_100_distinct_entries_and_readable_contrast() {
    let templates = built_in_templates();
    assert_eq!(templates.len(), 100, "Must provide exactly 100 built-in templates");

    let mut ids = HashSet::new();
    let mut vi_names = HashSet::new();
    let mut en_names = HashSet::new();
    let mut per_cat: HashMap<TemplateCategory, usize> = HashMap::new();

    for tpl in &templates {
        assert!(ids.insert(tpl.id.as_str()), "Duplicate template id: {}", tpl.id);
        assert!(
            vi_names.insert(tpl.name_vi.as_str()),
            "Duplicate VI name: {}",
            tpl.name_vi
        );
        assert!(
            en_names.insert(tpl.name_en.as_str()),
            "Duplicate EN name: {}",
            tpl.name_en
        );
        *per_cat.entry(tpl.category).or_default() += 1;

        let primary_bg = match &tpl.background {
            BackgroundStyle::Solid { color } => *color,
            BackgroundStyle::LinearGradient { start, .. } => *start,
            BackgroundStyle::MeshGlow { base, .. } => *base,
        };
        let ratio = contrast_ratio(tpl.headline_color, primary_bg);
        assert!(
            ratio >= 4.0,
            "Template {} has low headline contrast ratio: {:.2}",
            tpl.id,
            ratio
        );
    }

    for &cat in TemplateCategory::BUILT_IN {
        assert_eq!(
            per_cat.get(&cat).copied().unwrap_or(0),
            10,
            "Category {cat:?} should have 10 templates"
        );
    }

    // Confirm all 8 layouts & 8 decorations are used across the catalog
    assert!(SlideLayout::ALL.iter().all(|&l| templates.iter().any(|t| t.layout == l)));
    assert!(DecorationStyle::ALL.iter().all(|&d| templates.iter().any(|t| t.decoration == d)));
}

#[test]
fn custom_template_overlays_and_decorations_roundtrip_and_render() {
    let dir = temp_test_dir("custom_tpl");
    let proj_path = dir.join("custom.shipapp.json");
    let mut project = ShipProject::demo_project();

    let s0 = &mut project.slides[0];
    s0.layout = SlideLayout::SplitLeft;
    s0.decoration = DecorationStyle::BottomWave;
    s0.device_offset_x = 0.05;
    s0.device_offset_y = -0.02;
    s0.text_offset_y = 0.03;
    s0.overlays = vec![
        DesignOverlay {
            id: "ov_pill".into(),
            content: OverlayContent::BadgePill { text: "4.9 ★".into() },
            x: 0.72,
            y: 0.80,
            width: 0.36,
            height: 0.06,
            rotation_deg: -3.0,
            opacity: 0.95,
            bg_color: HexColor::rgb(124, 58, 237),
            text_color: HexColor::WHITE,
            font_scale: 1.0,
            visible: true,
        },
        DesignOverlay {
            id: "ov_metric".into(),
            content: OverlayContent::MetricCard {
                value: "+18%".into(),
                label: "Tốc độ".into(),
            },
            x: 0.28,
            y: 0.78,
            width: 0.40,
            height: 0.11,
            rotation_deg: 2.0,
            opacity: 1.0,
            bg_color: HexColor::rgb(15, 23, 42),
            text_color: HexColor::WHITE,
            font_scale: 1.0,
            visible: true,
        },
        DesignOverlay {
            id: "ov_star".into(),
            content: OverlayContent::Shape {
                shape: ShapeKind::StarBadge,
            },
            x: 0.82,
            y: 0.32,
            width: 0.20,
            height: 0.10,
            rotation_deg: 10.0,
            opacity: 0.9,
            bg_color: HexColor::rgb(245, 158, 11),
            text_color: HexColor::WHITE,
            font_scale: 1.0,
            visible: true,
        },
        DesignOverlay {
            id: "ov_callout".into(),
            content: OverlayContent::TextCallout {
                text: "Mới 2026".into(),
                show_card: true,
            },
            x: 0.50,
            y: 0.90,
            width: 0.34,
            height: 0.06,
            rotation_deg: 0.0,
            opacity: 1.0,
            bg_color: HexColor::rgb(6, 78, 59),
            text_color: HexColor::WHITE,
            font_scale: 1.0,
            visible: true,
        },
    ];

    let custom = DesignTemplate::from_slide(
        "Thiết kế riêng của tôi".into(),
        TemplateCategory::Custom,
        &project.slides[0],
    );
    assert!(custom.is_custom);
    custom.apply_to_slide(&mut project.slides[1]);
    project.custom_templates.push(custom);

    save_project(&proj_path, &project).unwrap();
    let loaded = load_project(&proj_path).unwrap();
    assert_eq!(loaded.custom_templates.len(), 1);
    assert_eq!(loaded.slides[1].overlays.len(), 4);
    assert_eq!(loaded.slides[1].decoration, DecorationStyle::BottomWave);
    assert_eq!(loaded.slides[1].layout, SlideLayout::SplitLeft);

    // Render all 8 layouts & decorations at small preview size without panicking
    let mut engine = RenderEngine::new();
    for (&layout, &deco) in SlideLayout::ALL.iter().zip(DecorationStyle::ALL.iter()) {
        let mut proj = loaded.clone();
        proj.slides[0].layout = layout;
        proj.slides[0].decoration = deco;
        let pm = engine
            .render_slide(&proj, 0, DeviceTarget::IosPhone63, "vi", None, Some(260))
            .unwrap();
        assert!(pm.width() > 0 && pm.height() > 0);
    }
    // Regression: tiny left-rail thumbnails (120px-180px) with MetricCard/BadgePill/TextCallout overlays must never panic on font-size clamps
    for dim in [120, 180] {
        let pm = engine
            .render_slide(&loaded, 0, DeviceTarget::IosPhone63, "vi", None, Some(dim))
            .unwrap();
        assert!(pm.width() > 0 && pm.height() > 0);
    }

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn project_roundtrip_and_templates() {
    let dir = temp_test_dir("roundtrip");
    let proj_path = dir.join("test.shipapp.json");
    let mut project = ShipProject::demo_project();
    project.app_name = "Sóng Việt".into();
    project.ensure_locale("ja", "日本語");

    let templates = built_in_templates();
    assert_eq!(templates.len(), 100);
    let emerald = templates
        .iter()
        .find(|t| t.id == template_ids::EMERALD_FINTECH)
        .unwrap();
    emerald.apply_to_slide(&mut project.slides[0]);
    save_project(&proj_path, &project).unwrap();

    let loaded = load_project(&proj_path).unwrap();
    assert_eq!(loaded.app_name, "Sóng Việt");
    assert_eq!(loaded.locales.len(), 3);
    assert_eq!(loaded.slides[0].background, emerald.background);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn validator_catches_errors_and_passes_demo() {
    let demo = ShipProject::demo_project();
    let ok_report = validate_project(&demo, None);
    assert!(ok_report.is_ready());
    assert_eq!(ok_report.error_count(), 0);
    assert!(ok_report.pass_count() >= 5);

    let mut broken = demo.clone();
    broken.enabled_targets.clear();
    broken.slides.clear();
    broken.icon.source_path = Some("/nonexistent/icon_does_not_exist.png".into());
    let bad_report = validate_project(&broken, None);
    assert!(!bad_report.is_ready());
    assert!(bad_report.error_count() >= 4);
    assert!(
        bad_report
            .items
            .iter()
            .any(|i| i.code == "NO_SLIDES" && i.severity == ValidationSeverity::Error)
    );
    assert!(
        bad_report
            .items
            .iter()
            .any(|i| i.code == "IOS_MISSING_REQUIRED_TARGET")
    );
    assert!(
        bad_report
            .items
            .iter()
            .any(|i| i.code == "PLAY_MISSING_PHONE")
    );
    assert!(
        bad_report
            .items
            .iter()
            .any(|i| i.code == "MISSING_ICON_FILE")
    );
}

#[test]
fn export_both_with_zip_and_verify_headers() {
    let dir = temp_test_dir("export");
    let out_dir = dir.join("out");

    // Create a crisp synthetic screenshot with alpha and a synthetic SVG icon
    let shot_path = dir.join("shot.png");
    let mut shot = RgbaImage::new(400, 860);
    for (x, y, px) in shot.enumerate_pixels_mut() {
        let r = ((x as f32 / 400.0) * 180.0) as u8;
        let g = ((y as f32 / 860.0) * 140.0 + 40.0) as u8;
        let b = 220u8;
        *px = Rgba([r, g, b, 255]);
    }
    shot.save(&shot_path).unwrap();

    let svg_icon_path = dir.join("icon.svg");
    fs::write(
        &svg_icon_path,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256">
  <rect x="24" y="24" width="208" height="208" rx="48" fill="#7C3AED"/>
  <circle cx="128" cy="128" r="56" fill="#38BDF8"/>
  <rect x="108" y="108" width="40" height="40" rx="8" fill="#FFFFFF"/>
</svg>"##,
    )
    .unwrap();

    let mut project = ShipProject::demo_project();
    project.enabled_targets = vec![
        DeviceTarget::IosPhone63,
        DeviceTarget::IosPhone69,
        DeviceTarget::IosIpad13,
        DeviceTarget::PlayPhonePortrait,
    ];
    project.slides.truncate(2);
    project.slides[0].screenshot_path = Some("shot.png".into());
    project.slides[0].texts.get_mut("vi").unwrap().headline =
        "Quản lý công việc siêu mượt\nĐồng bộ tức thì — ế ệ ộ ử ữ đ Đ".into();
    project.icon.source_path = Some("icon.svg".into());
    project.export.output_dir = out_dir.to_string_lossy().to_string();
    project.export.layout = ExportLayout::Both;
    project.export.image_format = OutputFormat::Png;
    project.export.create_zip = true;

    let mut engine = RenderEngine::new();
    let mut progress_ticks = 0usize;
    let summary = export_project(&mut engine, &project, Some(&dir), |_| {
        progress_ticks += 1;
    })
    .unwrap();

    assert!(progress_ticks > 20);
    assert!(summary.validation.is_ready());
    assert_eq!(summary.validation.error_count(), 0);

    // Check strict RGB8 (no alpha) + exact dimensions on screenshots & feature graphic & App Store icon
    let checks = [
        (
            out_dir.join("app_store/vi/ios_phone_63/01_slide.png"),
            1206,
            2622,
            false,
        ),
        (
            out_dir.join("app_store/en-US/ios_phone_69/02_slide.png"),
            1320,
            2868,
            false,
        ),
        (
            out_dir.join("app_store/vi/ios_ipad_13/01_slide.png"),
            2064,
            2752,
            false,
        ),
        (
            out_dir.join("google_play/vi/play_phone_portrait/01_slide.png"),
            1080,
            1920,
            false,
        ),
        (
            out_dir.join("google_play/vi/feature_graphic_1024x500.png"),
            1024,
            500,
            false,
        ),
        (
            out_dir.join("icons/app_store/AppStore_1024x1024.png"),
            1024,
            1024,
            false,
        ),
        (
            out_dir.join("icons/google_play/PlayStore_512x512.png"),
            512,
            512,
            true,
        ),
    ];

    for (path, ew, eh, expect_alpha) in checks {
        assert!(path.is_file(), "Missing expected file: {}", path.display());
        let img = ImageReader::open(&path).unwrap().decode().unwrap();
        assert_eq!(img.width(), ew, "Wrong width for {}", path.display());
        assert_eq!(img.height(), eh, "Wrong height for {}", path.display());
        if expect_alpha {
            assert_eq!(img.color(), ColorType::Rgba8, "Expected RGBA8 for {}", path.display());
            assert!(fs::metadata(&path).unwrap().len() <= GOOGLE_PLAY_ICON_MAX_BYTES);
        } else {
            assert_eq!(
                img.color(),
                ColorType::Rgb8,
                "Expected opaque RGB8 (no alpha) for {}",
                path.display()
            );
        }

        // Verify non-blank variance
        let rgb = img.to_rgb8();
        let first = rgb.get_pixel(0, 0);
        let differs = rgb
            .pixels()
            .step_by(97)
            .any(|p| p != first);
        assert!(differs, "Rendered image looks blank: {}", path.display());
    }

    // Verify Fastlane files exist
    assert!(out_dir.join("fastlane/screenshots/vi/APP_IPHONE_63_01.png").is_file());
    assert!(out_dir.join("fastlane/screenshots/en-US/APP_IPHONE_69_02.png").is_file());
    assert!(out_dir.join("fastlane/metadata/android/vi/images/phoneScreenshots/1.png").is_file());
    assert!(out_dir.join("fastlane/metadata/android/vi/images/featureGraphic.png").is_file());
    assert!(out_dir.join("fastlane/metadata/android/en-US/images/icon.png").is_file());

    // Verify Xcode AppIcon.appiconset/Contents.json and Android mipmaps
    let contents_raw =
        fs::read_to_string(out_dir.join("icons/ios/AppIcon.appiconset/Contents.json")).unwrap();
    let contents_json: serde_json::Value = serde_json::from_str(&contents_raw).unwrap();
    assert_eq!(contents_json["images"].as_array().unwrap().len(), 18);
    assert!(
        out_dir
            .join("icons/android/res/mipmap-xxxhdpi/ic_launcher_foreground.png")
            .is_file()
    );

    // Verify validation_report.json
    let report_raw = fs::read_to_string(out_dir.join("validation_report.json")).unwrap();
    let _: serde_json::Value = serde_json::from_str(&report_raw).unwrap();

    // Verify ZIP archive contains both standard and fastlane entries
    let zip_path = summary.zip_path.expect("ZIP should have been generated");
    assert!(zip_path.is_file());
    let mut archive = ZipArchive::new(File::open(&zip_path).unwrap()).unwrap();
    let mut names = Vec::new();
    for i in 0..archive.len() {
        names.push(archive.by_index(i).unwrap().name().unwrap().to_string());
    }
    assert!(names.iter().any(|n| n.ends_with("app_store/vi/ios_phone_63/01_slide.png")));
    assert!(names.iter().any(|n| n.ends_with("fastlane/metadata/android/vi/images/featureGraphic.png")));
    assert!(names.iter().any(|n| n.ends_with("icons/ios/AppIcon.appiconset/Contents.json")));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn ui_lang_20_languages_complete_and_serde_roundtrip() {
    assert_eq!(UiLang::default(), UiLang::En, "English must be default UI language");
    assert_eq!(UiLang::ALL.len(), 20, "Expected 20 UI languages");
    assert_eq!(UiLang::ALL[0], UiLang::En, "English should be listed first");

    let mut codes = HashSet::new();
    let mut names = HashSet::new();
    for &lang in UiLang::ALL {
        assert!(codes.insert(lang.code()), "Duplicate UI lang code: {}", lang.code());
        assert!(
            names.insert(lang.native_name()),
            "Duplicate UI lang native name: {}",
            lang.native_name()
        );

        let json = serde_json::to_string(&lang).unwrap();
        let back: UiLang = serde_json::from_str(&json).unwrap();
        assert_eq!(back, lang, "Serde roundtrip mismatch for {lang:?}");

        for &key in TextKey::ALL {
            let val = tr(lang, key);
            assert!(!val.trim().is_empty(), "Empty translation for {lang:?} / {key:?}");
        }
    }

    assert_eq!(UiLang::from_code("zh-CN"), Some(UiLang::ZhHans));
    assert_eq!(UiLang::from_code("zh"), Some(UiLang::ZhHans));
    assert_eq!(UiLang::from_code("zh-TW"), Some(UiLang::ZhHant));
    assert_eq!(UiLang::from_code("zh-HK"), Some(UiLang::ZhHant));
    assert_eq!(UiLang::from_code("ja-JP"), Some(UiLang::Ja));
    assert_eq!(UiLang::from_code("ko-KR"), Some(UiLang::Ko));
    assert_eq!(UiLang::from_code("es-ES"), Some(UiLang::Es));
    assert_eq!(UiLang::from_code("es-MX"), Some(UiLang::Es));
    assert_eq!(UiLang::from_code("pt-BR"), Some(UiLang::Pt));
    assert_eq!(UiLang::from_code("pt-PT"), Some(UiLang::Pt));
    assert_eq!(UiLang::from_code("fr-FR"), Some(UiLang::Fr));
    assert_eq!(UiLang::from_code("de-DE"), Some(UiLang::De));
    assert_eq!(UiLang::from_code("it-IT"), Some(UiLang::It));
    assert_eq!(UiLang::from_code("ru-RU"), Some(UiLang::Ru));
    assert_eq!(UiLang::from_code("ar-SA"), Some(UiLang::Ar));
    assert_eq!(UiLang::from_code("hi-IN"), Some(UiLang::Hi));
    assert_eq!(UiLang::from_code("tr-TR"), Some(UiLang::Tr));
    assert_eq!(UiLang::from_code("nl-NL"), Some(UiLang::Nl));
    assert_eq!(UiLang::from_code("pl-PL"), Some(UiLang::Pl));
    assert_eq!(UiLang::from_code("ms"), Some(UiLang::Ms));

    let en_tab = tr(UiLang::En, TextKey::TabScreenshots);
    for &lang in UiLang::ALL {
        assert_ne!(
            tr(lang, TextKey::ActionExport),
            "",
            "ActionExport should be non-empty for {lang:?}"
        );
        if !matches!(lang, UiLang::En | UiLang::De | UiLang::Nl) {
            assert_ne!(
                tr(lang, TextKey::TabScreenshots),
                en_tab,
                "Expected localized TabScreenshots for {lang:?}"
            );
        }
    }
}

#[test]
fn popular_32_store_locales_fastlane_and_multilingual_render() {
    assert_eq!(
        ShipProject::demo_project().active_locale,
        "en-US",
        "Demo project should default to en-US"
    );
    assert_eq!(
        ShipProject::demo_project().locales[0].code,
        "en-US",
        "en-US should be the first locale in demo_project"
    );
    assert_eq!(
        POPULAR_STORE_LOCALES.len(),
        32,
        "Expected 32 popular store locales"
    );
    assert_eq!(
        POPULAR_STORE_LOCALES[0].code,
        "en-US",
        "en-US should be the first popular store locale"
    );

    let mut codes = HashSet::new();
    for spec in POPULAR_STORE_LOCALES {
        assert!(codes.insert(spec.code), "Duplicate store locale: {}", spec.code);
        assert!(!apple_fastlane_locale(spec.code).is_empty());
        assert!(!play_fastlane_locale(spec.code).is_empty());

        let slide_txt = starter_slide_text(spec.code, 0);
        assert!(!slide_txt.badge.trim().is_empty());
        assert!(!slide_txt.headline.trim().is_empty());
        assert!(!slide_txt.subtitle.trim().is_empty());

        let banner_txt = starter_banner_text(spec.code, "ShipApp");
        assert!(!banner_txt.badge.trim().is_empty());
        assert!(!banner_txt.headline.trim().is_empty());
        assert!(!banner_txt.tagline.trim().is_empty());
    }

    assert_eq!(apple_fastlane_locale("en"), "en-US");
    assert_eq!(apple_fastlane_locale("en-AU"), "en-AU");
    assert_eq!(apple_fastlane_locale("fr-CA"), "fr-CA");
    assert_eq!(apple_fastlane_locale("zh-CN"), "zh-Hans");
    assert_eq!(apple_fastlane_locale("zh-TW"), "zh-Hant");
    assert_eq!(play_fastlane_locale("ja-JP"), "ja-JP");
    assert_eq!(play_fastlane_locale("ko-KR"), "ko-KR");
    assert_eq!(apple_fastlane_locale("ar-SA"), "ar-SA");
    assert_eq!(play_fastlane_locale("he"), "iw-IL");
    assert_eq!(apple_fastlane_locale("iw"), "he");
    assert_eq!(play_fastlane_locale("el"), "el-GR");
    assert_eq!(play_fastlane_locale("cs"), "cs-CZ");
    assert_eq!(play_fastlane_locale("da"), "da-DK");
    assert!(is_rtl_locale("ar"));
    assert!(is_rtl_locale("ar-SA"));
    assert!(is_rtl_locale("he"));
    assert!(!is_rtl_locale("vi"));
    assert!(!is_rtl_locale("en-US"));

    let mut project = ShipProject::demo_project();
    let sample_locales = [
        "en-US", "zh-Hans", "zh-Hant", "ja", "ko", "es-ES", "pt-BR", "fr-FR", "de-DE", "ru",
        "ar", "hi", "th", "he", "el", "vi",
    ];
    for loc in sample_locales {
        project.ensure_locale_with_starter(loc, loc);
    }

    let mut engine = RenderEngine::new();
    for loc in sample_locales {
        let pm = engine
            .render_slide(&project, 0, DeviceTarget::IosPhone63, loc, None, Some(280))
            .unwrap();
        assert!(pm.width() > 0 && pm.height() > 0);
        let data = pm.data();
        let first = &data[0..4];
        let has_variance = data.as_chunks::<4>().0.iter().any(|px| px != first);
        assert!(has_variance, "Rendered slide for locale '{loc}' appears blank");
    }
}

#[test]
fn localized_seo_listings_backgrounds_and_metadata_export() {
    let dir = temp_test_dir("seo_localized");
    let bg_en = dir.join("bg_en.png");
    let bg_vi = dir.join("bg_vi.png");
    let img_en = RgbaImage::from_pixel(64, 128, Rgba([20, 40, 220, 255]));
    let img_vi = RgbaImage::from_pixel(64, 128, Rgba([220, 40, 40, 255]));
    img_en.save(&bg_en).unwrap();
    img_vi.save(&bg_vi).unwrap();

    let mut project = ShipProject::demo_project();
    project.slides.truncate(1);
    project.enabled_targets = vec![DeviceTarget::IosPhone63, DeviceTarget::PlayPhonePortrait];
    project.export.include_app_store_icon = false;
    project.export.include_google_play_icon = false;
    project.export.include_ios_iconset = false;
    project.export.include_android_mipmap = false;
    project.export.create_zip = false;
    project.export.layout = ExportLayout::Both;
    project.export.output_dir = dir.join("out").to_string_lossy().to_string();

    project.slides[0]
        .localized_background_images
        .insert("en-US".into(), "bg_en.png".into());
    project.slides[0]
        .localized_background_images
        .insert("vi".into(), "bg_vi.png".into());

    project.store_listings.insert(
        "en-US".into(),
        LocalizedStoreListing {
            app_store_name: "ShipApp".into(),
            app_store_subtitle: "Focus & Plan Daily".into(),
            app_store_keywords: "planner,habits,focus,tasks".into(),
            app_store_promotional_text: "Ship faster in 2026.".into(),
            app_store_description: "Full English description.".into(),
            app_store_whats_new: "New AI Studio.".into(),
            play_title: "ShipApp Daily Planner".into(),
            play_short_description: "Organize tasks and habits fast.".into(),
            play_full_description: "Full Google Play English description.".into(),
        },
    );
    project.store_listings.insert(
        "vi".into(),
        LocalizedStoreListing {
            app_store_name: "ShipApp".into(),
            app_store_subtitle: "Lập kế hoạch mỗi ngày".into(),
            app_store_keywords: "kế hoạch,công việc,tập trung".into(),
            app_store_promotional_text: "Ra mắt AI Studio 2026.".into(),
            app_store_description: "Mô tả đầy đủ tiếng Việt.".into(),
            app_store_whats_new: "Thêm AI Studio.".into(),
            play_title: "ShipApp - Lập Kế Hoạch".into(),
            play_short_description: "Quản lý công việc và thói quen hiệu quả.".into(),
            play_full_description: "Mô tả đầy đủ trên Google Play.".into(),
        },
    );

    let proj_path = dir.join("seo.shipapp.json");
    save_project(&proj_path, &project).unwrap();
    let loaded = load_project(&proj_path).unwrap();
    assert_eq!(loaded.store_listings.len(), 2);
    assert_eq!(
        loaded.store_listing_for_locale("EN-US").unwrap().play_title,
        "ShipApp Daily Planner"
    );
    assert!(loaded.store_listing_for_locale("ja").is_none());

    let ok_report = validate_project(&loaded, Some(&dir));
    assert!(
        ok_report
            .items
            .iter()
            .any(|i| i.code == "STORE_LISTING_SEO_VALID" && i.severity == ValidationSeverity::Pass)
    );

    // Overflowing play_title & app_store_keywords must fail validation
    let mut bad = loaded.clone();
    bad.store_listings.get_mut("en-US").unwrap().play_title = "A".repeat(35);
    bad.store_listings.get_mut("en-US").unwrap().app_store_keywords = "k".repeat(105);
    let bad_report = validate_project(&bad, Some(&dir));
    assert!(!bad_report.is_ready());
    assert!(bad_report.error_count() >= 2);

    // Verify per-locale AI background images render differently
    let mut engine = RenderEngine::new();
    let pm_en = engine
        .render_slide(&loaded, 0, DeviceTarget::IosPhone63, "en-US", Some(&dir), Some(180))
        .unwrap();
    let pm_vi = engine
        .render_slide(&loaded, 0, DeviceTarget::IosPhone63, "vi", Some(&dir), Some(180))
        .unwrap();
    assert_ne!(pm_en.data(), pm_vi.data());

    // Verify Standard JSON + Fastlane metadata files are exported
    let summary = export_project(&mut engine, &loaded, Some(&dir), |_| {}).unwrap();
    assert!(summary.output_dir.join("metadata/en-US/store_listing.json").is_file());
    assert!(summary.output_dir.join("metadata/vi/store_listing.json").is_file());
    assert_eq!(
        fs::read_to_string(summary.output_dir.join("fastlane/metadata/android/en-US/title.txt"))
            .unwrap(),
        "ShipApp Daily Planner"
    );
    assert_eq!(
        fs::read_to_string(summary.output_dir.join("fastlane/metadata/android/vi/short_description.txt"))
            .unwrap(),
        "Quản lý công việc và thói quen hiệu quả."
    );
    assert_eq!(
        fs::read_to_string(summary.output_dir.join("fastlane/metadata/en-US/keywords.txt"))
            .unwrap(),
        "planner,habits,focus,tasks"
    );
    assert_eq!(
        fs::read_to_string(summary.output_dir.join("fastlane/metadata/vi/release_notes.txt"))
            .unwrap(),
        "Thêm AI Studio."
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn multi_project_workspace_and_app_version_management() {
    let dir = temp_test_dir("multi_proj");
    let root_dir = dir.join("projects");
    let ws_path = dir.join("projects_workspace.json");

    let mut ws = shipapp_core::ProjectWorkspace::default();
    let (fit_rec, mut fit_proj) = ws
        .create_managed_project(&root_dir, "FitPulse", "com.example.fitpulse", "1.0.0", "1", "en-US")
        .unwrap();
    let (bud_rec, _bud_proj) = ws
        .create_managed_project(&root_dir, "BudgetZen", "com.example.budgetzen", "1.0.0", "1", "vi")
        .unwrap();
    assert!(fit_rec.path.is_file());
    assert!(bud_rec.path.is_file());
    assert_eq!(ws.projects.len(), 2);

    // Pin BudgetZen so it sorts first after save/load round-trip.
    ws.toggle_pin(&bud_rec.id);
    shipapp_core::save_workspace_to(&ws_path, &ws).unwrap();
    let reloaded_ws = shipapp_core::load_workspace_from(&ws_path);
    assert_eq!(reloaded_ws.projects.len(), 2);
    assert_eq!(reloaded_ws.sorted_projects()[0].app_name, "BudgetZen");

    // Duplicate FitPulse and safely remove duplicate from workspace (keeping file on disk).
    let (dup_rec, _dup_proj) = ws
        .duplicate_managed_project(&fit_rec.id, &root_dir, "", "")
        .unwrap();
    assert!(dup_rec.path.is_file());
    assert_eq!(ws.projects.len(), 3);
    ws.remove_project(&dup_rec.id, false).unwrap();
    assert!(dup_rec.path.is_file());
    assert_eq!(ws.projects.len(), 2);

    // Version management & snapshot isolation on FitPulse.
    let (next_ver, next_build) = fit_proj.suggest_next_version();
    assert_eq!(next_ver, "1.1.0");
    assert_eq!(next_build, "2");

    let orig_headline = fit_proj.slides[0].texts["en-US"].headline.clone();
    fit_proj
        .create_version("1.1.0", "2", "Added dark theme & AI coaching", Some("1.0.0"))
        .unwrap();
    assert_eq!(fit_proj.app_version, "1.1.0");
    assert_eq!(fit_proj.build_number, "2");
    assert_eq!(fit_proj.versions.len(), 2);

    // Mutate v1.1.0 headline, store listing, and release metadata.
    fit_proj.slides[0]
        .texts
        .get_mut("en-US")
        .unwrap()
        .headline = "FitPulse v1.1 AI Coaching".into();
    fit_proj.store_listings.insert(
        "en-US".into(),
        LocalizedStoreListing {
            app_store_name: "FitPulse AI".into(),
            app_store_whats_new: "New AI coaching plans.".into(),
            ..Default::default()
        },
    );
    fit_proj
        .update_version_meta(
            "1.1.0",
            Some("22"),
            Some(shipapp_core::ReleaseStatus::InReview),
            Some("Submitted for review"),
            Some(Some("asc-ver-110".into())),
            Some(Some("beta".into())),
        )
        .unwrap();

    // Switching back to 1.0.0 must preserve its untouched snapshot.
    fit_proj.switch_version("1.0.0").unwrap();
    assert_eq!(fit_proj.app_version, "1.0.0");
    assert_eq!(fit_proj.slides[0].texts["en-US"].headline, orig_headline);
    assert!(fit_proj.store_listings.is_empty());

    // Switch back to 1.1.0, persist to disk, and verify reload.
    fit_proj.switch_version("1.1.0").unwrap();
    assert_eq!(fit_proj.slides[0].texts["en-US"].headline, "FitPulse v1.1 AI Coaching");
    assert_eq!(fit_proj.build_number, "22");
    save_project(&fit_rec.path, &fit_proj).unwrap();
    let reloaded_fit = load_project(&fit_rec.path).unwrap();
    assert_eq!(reloaded_fit.app_version, "1.1.0");
    assert_eq!(reloaded_fit.build_number, "22");
    assert_eq!(reloaded_fit.versions.len(), 2);
    let v11 = reloaded_fit.active_version_entry().unwrap();
    assert_eq!(v11.status, shipapp_core::ReleaseStatus::InReview);
    assert_eq!(v11.apple_version_id.as_deref(), Some("asc-ver-110"));
    assert_eq!(v11.play_track.as_deref(), Some("beta"));

    // Rename & delete version; deleting the last remaining version must fail.
    let mut ver_ops = reloaded_fit;
    ver_ops.rename_version("1.1.0", "1.2.0").unwrap();
    assert_eq!(ver_ops.app_version, "1.2.0");
    ver_ops.delete_version("1.2.0").unwrap();
    assert_eq!(ver_ops.versions.len(), 1);
    assert_eq!(ver_ops.app_version, "1.0.0");
    assert!(ver_ops.delete_version("1.0.0").is_err());

    // Legacy .shipapp.json missing app_version/build_number/versions upgrades automatically.
    let legacy = ShipProject::demo_project();
    let mut raw_val = serde_json::to_value(&legacy).unwrap();
    let obj = raw_val.as_object_mut().unwrap();
    obj.remove("app_version");
    obj.remove("build_number");
    obj.remove("versions");
    let legacy_path = dir.join("legacy.shipapp.json");
    fs::write(&legacy_path, serde_json::to_string_pretty(&raw_val).unwrap()).unwrap();
    let upgraded = load_project(&legacy_path).unwrap();
    assert_eq!(upgraded.app_version, "1.0.0");
    assert_eq!(upgraded.build_number, "1");
    assert_eq!(upgraded.versions.len(), 1);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn project_creation_presets_workspace_lifecycle_and_safe_delete() {
    use shipapp_core::{
        CreateProjectOptions, ProjectInitTemplate, ProjectPlatformPreset, ProjectSortOrder,
        ProjectWorkspace, is_managed_path, is_valid_bundle_id, suggest_bundle_id,
    };

    assert_eq!(suggest_bundle_id("FitPulse Pro"), "com.example.fitpulsepro");
    assert!(is_valid_bundle_id("com.example.fitpulse"));
    assert!(!is_valid_bundle_id("fitpulse"));
    assert!(!is_valid_bundle_id("com.bad id.app"));

    let dir = temp_test_dir("proj_presets_lifecycle");
    let root_dir = dir.join("managed");
    let ext_dir = dir.join("external");
    fs::create_dir_all(&root_dir).unwrap();
    fs::create_dir_all(&ext_dir).unwrap();

    let mut ws = ProjectWorkspace::default();

    // 1. StarterCopy replaces hardcoded "ShipApp Studio" with real app_name in feature graphic.
    let (starter_rec, starter_proj) = ws
        .create_project_with_options(
            &root_dir,
            &CreateProjectOptions {
                app_name: "AquaTrack".into(),
                bundle_id: "".into(),
                version: "1.0.0".into(),
                build_number: "1".into(),
                primary_locale: "vi".into(),
                platforms: ProjectPlatformPreset::Both,
                init_template: ProjectInitTemplate::StarterCopy,
                custom_dir: None,
            },
        )
        .unwrap();
    assert_eq!(starter_proj.bundle_id, "com.example.aquatrack");
    assert_eq!(starter_rec.platforms, ProjectPlatformPreset::Both);
    for (loc, fg) in &starter_proj.feature_graphic.texts {
        assert!(
            fg.headline.contains("AquaTrack"),
            "feature_graphic[{loc}] missing AquaTrack: {}",
            fg.headline
        );
        assert!(
            !fg.headline.contains("ShipApp Studio"),
            "feature_graphic[{loc}] still contains hardcoded ShipApp Studio: {}",
            fg.headline
        );
    }

    // 2. BlankMinimal + AppStoreOnly => 1 slide, iOS-only targets, 0 validation errors.
    let (ios_rec, ios_proj) = ws
        .create_project_with_options(
            &root_dir,
            &CreateProjectOptions {
                app_name: "ZenCam".into(),
                bundle_id: "com.zen.cam".into(),
                version: "2.0.0".into(),
                build_number: "10".into(),
                primary_locale: "en-US".into(),
                platforms: ProjectPlatformPreset::AppStoreOnly,
                init_template: ProjectInitTemplate::BlankMinimal,
                custom_dir: None,
            },
        )
        .unwrap();
    assert_eq!(ios_proj.slides.len(), 1);
    assert_eq!(ios_proj.locales.len(), 1);
    assert_eq!(ios_proj.target_platforms, ProjectPlatformPreset::AppStoreOnly);
    assert!(ios_proj.enabled_targets.contains(&DeviceTarget::IosPhone63));
    assert!(!ios_proj.enabled_targets.contains(&DeviceTarget::PlayPhonePortrait));
    assert!(!ios_proj.export.include_google_play_icon);
    let ios_report = validate_project(&ios_proj, ios_rec.path.parent());
    assert_eq!(ios_report.error_count(), 0);
    assert!(!ios_report.items.iter().any(|i| i.code == "PLAY_MISSING_PHONE"));

    // 3. GooglePlayOnly => Play-only targets, 0 validation errors (no false IOS error).
    let (play_rec, play_proj) = ws
        .create_project_with_options(
            &root_dir,
            &CreateProjectOptions {
                app_name: "BetaNotes".into(),
                bundle_id: "com.beta.notes".into(),
                version: "1.2.0".into(),
                build_number: "4".into(),
                primary_locale: "en-US".into(),
                platforms: ProjectPlatformPreset::GooglePlayOnly,
                init_template: ProjectInitTemplate::BlankMinimal,
                custom_dir: None,
            },
        )
        .unwrap();
    assert_eq!(play_proj.slides.len(), 2);
    assert!(play_proj.enabled_targets.contains(&DeviceTarget::PlayPhonePortrait));
    assert!(!play_proj.enabled_targets.contains(&DeviceTarget::IosPhone63));
    assert!(!play_proj.export.include_app_store_icon);
    let play_report = validate_project(&play_proj, play_rec.path.parent());
    assert_eq!(play_report.error_count(), 0);
    assert!(
        !play_report
            .items
            .iter()
            .any(|i| i.code == "IOS_MISSING_REQUIRED_TARGET")
    );

    // 4. Custom directory creation with same app name never overwrites the first file.
    fs::write(ext_dir.join("keep_me.txt"), "external repo file").unwrap();
    let (ext1, _) = ws
        .create_project_with_options(
            &root_dir,
            &CreateProjectOptions {
                app_name: "MyRepoApp".into(),
                bundle_id: "com.repo.app".into(),
                version: "1.0.0".into(),
                build_number: "1".into(),
                primary_locale: "en-US".into(),
                platforms: ProjectPlatformPreset::Both,
                init_template: ProjectInitTemplate::StarterCopy,
                custom_dir: Some(ext_dir.clone()),
            },
        )
        .unwrap();
    let (ext2, _) = ws
        .create_project_with_options(
            &root_dir,
            &CreateProjectOptions {
                app_name: "MyRepoApp".into(),
                bundle_id: "com.repo.app2".into(),
                version: "1.0.0".into(),
                build_number: "1".into(),
                primary_locale: "en-US".into(),
                platforms: ProjectPlatformPreset::Both,
                init_template: ProjectInitTemplate::StarterCopy,
                custom_dir: Some(ext_dir.clone()),
            },
        )
        .unwrap();
    assert_ne!(ext1.path, ext2.path);
    assert!(ext1.path.is_file() && ext2.path.is_file());
    assert!(is_managed_path(&starter_rec.path, Some(&root_dir)));
    assert!(!is_managed_path(&ext1.path, Some(&root_dir)));

    // 5. Save scratch project to workspace & sorting modes.
    let mut scratch = ShipProject::demo_project();
    scratch.app_name = "AlphaScratch".into();
    let scratch_rec = ws
        .save_scratch_project_to_workspace(&root_dir, &scratch)
        .unwrap();
    assert!(scratch_rec.path.is_file());
    assert!(is_managed_path(&scratch_rec.path, Some(&root_dir)));

    ws.toggle_pin(&ios_rec.id);
    // Force distinct timestamps for deterministic Recent sort assertion.
    for p in &mut ws.projects {
        p.last_opened_at = if p.id == play_rec.id { 9999 } else { 100 };
    }
    assert_eq!(ws.sorted_projects_by(ProjectSortOrder::PinnedFirst)[0].id, ios_rec.id);
    assert_eq!(ws.sorted_projects_by(ProjectSortOrder::Recent)[0].id, play_rec.id);
    assert_eq!(
        ws.sorted_projects_by(ProjectSortOrder::NameAsc)[0].app_name,
        "AlphaScratch"
    );

    // 6. Duplicate managed project copies sibling asset files.
    let asset_path = starter_rec.path.parent().unwrap().join("shot.png");
    fs::write(&asset_path, b"fake-png-bytes").unwrap();
    let (dup_rec, _) = ws
        .duplicate_managed_project(&starter_rec.id, &root_dir, "AquaTrack Copy", "com.aqua.copy")
        .unwrap();
    let dup_asset = dup_rec.path.parent().unwrap().join("shot.png");
    assert!(dup_asset.is_file(), "Sibling asset should be copied on managed duplicate");
    assert_eq!(fs::read(&dup_asset).unwrap(), b"fake-png-bytes");

    // 7. Relink moved project & prune missing entries.
    let moved_path = dir.join("moved_alpha.shipapp.json");
    fs::rename(&scratch_rec.path, &moved_path).unwrap();
    assert!(!ws.find_by_id(&scratch_rec.id).unwrap().is_file_present());
    let (relinked, _) = ws.relink_project_path(&scratch_rec.id, &moved_path).unwrap();
    assert!(relinked.is_file_present());
    assert_eq!(relinked.id, scratch_rec.id);

    fs::remove_file(&ext2.path).unwrap();
    let pruned = ws.prune_missing_projects();
    assert_eq!(pruned, 1);
    assert!(ws.find_by_id(&ext2.id).is_none());

    // 8. Safe delete: managed project deletes its folder; external project deletes only JSON file.
    let dup_dir = dup_rec.path.parent().unwrap().to_path_buf();
    ws.remove_project_in_root(&dup_rec.id, true, Some(&root_dir))
        .unwrap();
    assert!(!dup_dir.exists(), "Managed project dir should be deleted");

    ws.remove_project_in_root(&ext1.id, true, Some(&root_dir))
        .unwrap();
    assert!(!ext1.path.exists(), "External project JSON should be deleted");
    assert!(
        ext_dir.join("keep_me.txt").is_file(),
        "External sibling file must NEVER be deleted"
    );

    let _ = fs::remove_dir_all(&dir);
}

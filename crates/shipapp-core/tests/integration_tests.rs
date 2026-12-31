use image::{ColorType, ImageReader, Rgba, RgbaImage};
use shipapp_core::{
    APP_STORE_ICON_SIZE, BackgroundStyle, DecorationStyle, DesignOverlay, DesignTemplate,
    DeviceTarget, ExportLayout, GOOGLE_PLAY_FEATURE_GRAPHIC, GOOGLE_PLAY_ICON_MAX_BYTES,
    GOOGLE_PLAY_ICON_SIZE, HexColor, OutputFormat, OverlayContent, POPULAR_STORE_LOCALES,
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
fn ui_lang_12_languages_complete_and_serde_roundtrip() {
    assert_eq!(UiLang::ALL.len(), 12, "Expected 12 UI languages");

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
    assert_eq!(UiLang::from_code("zh-TW"), Some(UiLang::ZhHant));
    assert_eq!(UiLang::from_code("ja-JP"), Some(UiLang::Ja));
    assert_eq!(UiLang::from_code("pt-BR"), Some(UiLang::Pt));

    let en_tab = tr(UiLang::En, TextKey::TabScreenshots);
    for &lang in &[
        UiLang::ZhHans,
        UiLang::ZhHant,
        UiLang::Ja,
        UiLang::Ko,
        UiLang::Es,
        UiLang::Fr,
        UiLang::De,
        UiLang::Pt,
        UiLang::Id,
        UiLang::Th,
    ] {
        assert_ne!(
            tr(lang, TextKey::ActionExport),
            "",
            "ActionExport should be non-empty for {lang:?}"
        );
        if lang != UiLang::De {
            assert_ne!(
                tr(lang, TextKey::TabScreenshots),
                en_tab,
                "Expected localized TabScreenshots for {lang:?}"
            );
        }
    }
}

#[test]
fn popular_25_store_locales_fastlane_and_multilingual_render() {
    assert_eq!(
        POPULAR_STORE_LOCALES.len(),
        25,
        "Expected 25 popular store locales"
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
    assert_eq!(apple_fastlane_locale("zh-CN"), "zh-Hans");
    assert_eq!(apple_fastlane_locale("zh-TW"), "zh-Hant");
    assert_eq!(play_fastlane_locale("ja-JP"), "ja-JP");
    assert_eq!(play_fastlane_locale("ko-KR"), "ko-KR");
    assert_eq!(apple_fastlane_locale("ar-SA"), "ar-SA");
    assert!(is_rtl_locale("ar"));
    assert!(is_rtl_locale("ar-SA"));
    assert!(!is_rtl_locale("vi"));
    assert!(!is_rtl_locale("en-US"));

    let mut project = ShipProject::demo_project();
    let sample_locales = [
        "vi", "en-US", "ja", "ko", "zh-Hans", "zh-Hant", "th", "ar", "ru", "es-ES", "fr-FR",
        "de-DE", "pt-BR", "id", "hi",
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

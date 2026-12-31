use image::{ColorType, ImageReader, Rgba, RgbaImage};
use shipapp_core::{
    APP_STORE_ICON_SIZE, DeviceTarget, ExportLayout, GOOGLE_PLAY_FEATURE_GRAPHIC,
    GOOGLE_PLAY_ICON_MAX_BYTES, GOOGLE_PLAY_ICON_SIZE, OutputFormat, RenderEngine, ShipProject,
    TemplateId, ValidationSeverity, built_in_templates, export_project, load_project, save_project,
    validate_project,
};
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
fn project_roundtrip_and_templates() {
    let dir = temp_test_dir("roundtrip");
    let proj_path = dir.join("test.shipapp.json");
    let mut project = ShipProject::demo_project();
    project.app_name = "Sóng Việt".into();
    project.ensure_locale("ja", "日本語");

    let templates = built_in_templates();
    assert_eq!(templates.len(), 6);
    let emerald = templates
        .iter()
        .find(|t| t.id == TemplateId::EmeraldFintech)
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

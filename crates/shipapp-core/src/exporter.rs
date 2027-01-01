use anyhow::{Context, Result};
use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::PngEncoder;
use image::{ColorType, ImageEncoder};
use serde::Serialize;
use std::fs::{self, File};
use std::io::{BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::time::Instant;
use tiny_skia::Pixmap;
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

use crate::model::{ExportLayout, OutputFormat, ShipProject};
use crate::project_io::resolve_asset_path;
use crate::render::icon::IconMask;
use crate::render::{RenderEngine, pixmap_to_rgb8, pixmap_to_rgba8};
use crate::specs::{
    ANDROID_MIPMAP_DENSITIES, APP_STORE_ICON_SIZE, GOOGLE_PLAY_FEATURE_GRAPHIC,
    GOOGLE_PLAY_ICON_MAX_BYTES, GOOGLE_PLAY_ICON_SIZE, IOS_APPICONSET_SIZES, StorePlatform,
    apple_fastlane_locale, play_fastlane_locale,
};
use crate::validator::{ValidationReport, validate_exported_file, validate_project};

#[derive(Debug, Clone)]
pub struct ExportProgress {
    pub completed: usize,
    pub total: usize,
    pub current_item: String,
}

#[derive(Debug, Clone)]
pub struct ExportSummary {
    pub output_dir: PathBuf,
    pub zip_path: Option<PathBuf>,
    pub files_written: Vec<PathBuf>,
    pub total_bytes: u64,
    pub validation: ValidationReport,
    pub elapsed_ms: u128,
}

pub fn estimate_export_count(project: &ShipProject) -> usize {
    let locales = project.locales.len().max(1);
    let mult = match project.export.layout {
        ExportLayout::Standard | ExportLayout::Fastlane => 1,
        ExportLayout::Both => 2,
    };
    let mut total = 0usize;
    if project.export.include_screenshots {
        total += locales * project.enabled_targets.len() * project.slides.len() * mult;
    }
    if project.export.include_feature_graphic {
        total += locales * mult;
    }
    if project.export.include_app_store_icon {
        total += 1;
    }
    if project.export.include_google_play_icon {
        total += 1;
    }
    if project.export.include_ios_iconset {
        total += IOS_APPICONSET_SIZES.len() + 1;
    }
    if project.export.include_android_mipmap {
        total += ANDROID_MIPMAP_DENSITIES.len() * 3;
    }
    if !project.store_listings.is_empty() {
        for listing in project.store_listings.values() {
            if listing.is_empty() {
                continue;
            }
            if matches!(project.export.layout, ExportLayout::Standard | ExportLayout::Both) {
                total += 1;
            }
            if matches!(project.export.layout, ExportLayout::Fastlane | ExportLayout::Both) {
                for field in [
                    &listing.play_title,
                    &listing.play_short_description,
                    &listing.play_full_description,
                    &listing.app_store_name,
                    &listing.app_store_subtitle,
                    &listing.app_store_keywords,
                    &listing.app_store_promotional_text,
                    &listing.app_store_description,
                    &listing.app_store_whats_new,
                ] {
                    if !field.trim().is_empty() {
                        total += 1;
                    }
                }
            }
        }
    }
    total + 1 // validation_report.json
}

pub fn export_project(
    engine: &mut RenderEngine,
    project: &ShipProject,
    project_dir: Option<&Path>,
    mut on_progress: impl FnMut(ExportProgress),
) -> Result<ExportSummary> {
    let started = Instant::now();
    let out_dir = resolve_asset_path(&project.export.output_dir, project_dir);
    fs::create_dir_all(&out_dir)
        .with_context(|| format!("Failed to create output directory {}", out_dir.display()))?;

    let mut report = validate_project(project, project_dir);
    let mut files_written: Vec<PathBuf> = Vec::new();
    let mut total_bytes: u64 = 0;
    let total = estimate_export_count(project).max(1);
    let mut completed = 0usize;

    let write_std = matches!(project.export.layout, ExportLayout::Standard | ExportLayout::Both);
    let write_fastlane = matches!(project.export.layout, ExportLayout::Fastlane | ExportLayout::Both);
    let format = project.export.image_format;
    let ext = format.extension();

    let mut tick = |label: String, path: &Path, files: &mut Vec<PathBuf>, bytes: &mut u64| {
        completed += 1;
        if let Ok(m) = fs::metadata(path) {
            *bytes += m.len();
        }
        files.push(path.to_path_buf());
        on_progress(ExportProgress {
            completed: completed.min(total),
            total,
            current_item: label,
        });
    };

    // Keep track of representative files for post-export verification
    type VerifyTarget = (PathBuf, u32, u32, bool, Option<u64>, Option<StorePlatform>);
    let mut verify_targets: Vec<VerifyTarget> = Vec::new();

    // 1. Screenshots
    if project.export.include_screenshots {
        for locale_entry in &project.locales {
            let loc = &locale_entry.code;
            let apple_loc = apple_fastlane_locale(loc);
            let play_loc = play_fastlane_locale(loc);

            for &target in &project.enabled_targets {
                let mut verified_this_target = false;
                for slide_idx in 0..project.slides.len() {
                    let slide_num = slide_idx + 1;
                    let pixmap = engine.render_slide(
                        project,
                        slide_idx,
                        target,
                        loc,
                        project_dir,
                        None,
                    )?;
                    let bg_fallback = project.slides[slide_idx].background.primary_color();

                    if write_std {
                        let platform_dir = match target.platform() {
                            StorePlatform::AppStore => "app_store",
                            StorePlatform::GooglePlay => "google_play",
                        };
                        let dest = out_dir
                            .join(platform_dir)
                            .join(loc)
                            .join(target.slug())
                            .join(format!("{slide_num:02}_slide.{ext}"));
                        save_rgb_no_alpha(&pixmap, &dest, format, bg_fallback)?;
                        if !verified_this_target {
                            verify_targets.push((
                                dest.clone(),
                                target.width(),
                                target.height(),
                                false,
                                target.max_bytes(),
                                Some(target.platform()),
                            ));
                            verified_this_target = true;
                        }
                        tick(
                            format!("{loc} / {} #{slide_num}", target.short_label()),
                            &dest,
                            &mut files_written,
                            &mut total_bytes,
                        );
                    }

                    if write_fastlane {
                        let dest = match target.platform() {
                            StorePlatform::AppStore => out_dir
                                .join("fastlane")
                                .join("screenshots")
                                .join(apple_loc)
                                .join(format!(
                                    "{}_{slide_num:02}.{ext}",
                                    target.fastlane_prefix_or_dir()
                                )),
                            StorePlatform::GooglePlay => {
                                // Play supply supports max 8 screenshots per folder
                                if slide_num > 8 {
                                    continue;
                                }
                                out_dir
                                    .join("fastlane")
                                    .join("metadata")
                                    .join("android")
                                    .join(play_loc)
                                    .join("images")
                                    .join(target.fastlane_prefix_or_dir())
                                    .join(format!("{slide_num}.{ext}"))
                            }
                        };
                        save_rgb_no_alpha(&pixmap, &dest, format, bg_fallback)?;
                        if !verified_this_target {
                            verify_targets.push((
                                dest.clone(),
                                target.width(),
                                target.height(),
                                false,
                                target.max_bytes(),
                                Some(target.platform()),
                            ));
                            verified_this_target = true;
                        }
                        tick(
                            format!("fastlane {loc} / {} #{slide_num}", target.short_label()),
                            &dest,
                            &mut files_written,
                            &mut total_bytes,
                        );
                    }
                }
            }
        }
    }

    // 2. Google Play Feature Graphic (1024×500, no alpha, NEVER draw guides)
    if project.export.include_feature_graphic {
        let fg_bg = project.feature_graphic.background.primary_color();
        let mut verified_fg = false;
        for locale_entry in &project.locales {
            let loc = &locale_entry.code;
            let play_loc = play_fastlane_locale(loc);
            let pixmap = engine.render_feature_graphic(project, loc, project_dir, false, None)?;
            if write_std {
                let dest = out_dir
                    .join("google_play")
                    .join(loc)
                    .join(format!("feature_graphic_1024x500.{ext}"));
                save_rgb_no_alpha(&pixmap, &dest, format, fg_bg)?;
                if !verified_fg {
                    verify_targets.push((
                        dest.clone(),
                        GOOGLE_PLAY_FEATURE_GRAPHIC.0,
                        GOOGLE_PLAY_FEATURE_GRAPHIC.1,
                        false,
                        Some(15 * 1024 * 1024),
                        Some(StorePlatform::GooglePlay),
                    ));
                    verified_fg = true;
                }
                tick(
                    format!("Feature Graphic ({loc})"),
                    &dest,
                    &mut files_written,
                    &mut total_bytes,
                );
            }
            if write_fastlane {
                let dest = out_dir
                    .join("fastlane")
                    .join("metadata")
                    .join("android")
                    .join(play_loc)
                    .join("images")
                    .join(format!("featureGraphic.{ext}"));
                save_rgb_no_alpha(&pixmap, &dest, format, fg_bg)?;
                if !verified_fg {
                    verify_targets.push((
                        dest.clone(),
                        GOOGLE_PLAY_FEATURE_GRAPHIC.0,
                        GOOGLE_PLAY_FEATURE_GRAPHIC.1,
                        false,
                        Some(15 * 1024 * 1024),
                        Some(StorePlatform::GooglePlay),
                    ));
                    verified_fg = true;
                }
                tick(
                    format!("fastlane featureGraphic ({loc})"),
                    &dest,
                    &mut files_written,
                    &mut total_bytes,
                );
            }
        }
    }

    // 3. App Store 1024×1024 icon (24-bit RGB PNG, no alpha)
    if project.export.include_app_store_icon {
        let pm = engine.render_icon(
            project,
            APP_STORE_ICON_SIZE,
            project_dir,
            IconMask::RawSquare,
            project.icon.flatten_alpha_for_app_store,
        )?;
        let dest = out_dir
            .join("icons")
            .join("app_store")
            .join("AppStore_1024x1024.png");
        if project.icon.flatten_alpha_for_app_store {
            save_rgb_no_alpha(&pm, &dest, OutputFormat::Png, project.icon.background_color)?;
        } else {
            save_rgba_png(&pm, &dest)?;
        }
        verify_targets.push((
            dest.clone(),
            APP_STORE_ICON_SIZE,
            APP_STORE_ICON_SIZE,
            !project.icon.flatten_alpha_for_app_store,
            None,
            Some(StorePlatform::AppStore),
        ));
        tick(
            "AppStore_1024x1024.png".into(),
            &dest,
            &mut files_written,
            &mut total_bytes,
        );
    }

    // 4. Google Play 512×512 icon (32-bit RGBA PNG <= 1024 KB)
    if project.export.include_google_play_icon {
        let pm = engine.render_icon(
            project,
            GOOGLE_PLAY_ICON_SIZE,
            project_dir,
            IconMask::RawSquare,
            false,
        )?;
        let dest = out_dir
            .join("icons")
            .join("google_play")
            .join("PlayStore_512x512.png");
        save_rgba_png(&pm, &dest)?;
        verify_targets.push((
            dest.clone(),
            GOOGLE_PLAY_ICON_SIZE,
            GOOGLE_PLAY_ICON_SIZE,
            true,
            Some(GOOGLE_PLAY_ICON_MAX_BYTES),
            Some(StorePlatform::GooglePlay),
        ));
        tick(
            "PlayStore_512x512.png".into(),
            &dest,
            &mut files_written,
            &mut total_bytes,
        );

        // Also mirror icon to Fastlane Android supply metadata if enabled
        if write_fastlane {
            for locale_entry in &project.locales {
                let play_loc = play_fastlane_locale(&locale_entry.code);
                let fastlane_icon = out_dir
                    .join("fastlane")
                    .join("metadata")
                    .join("android")
                    .join(play_loc)
                    .join("images")
                    .join("icon.png");
                save_rgba_png(&pm, &fastlane_icon)?;
                files_written.push(fastlane_icon);
            }
        }
    }

    // 5. Xcode AppIcon.appiconset
    if project.export.include_ios_iconset {
        let set_dir = out_dir.join("icons").join("ios").join("AppIcon.appiconset");
        fs::create_dir_all(&set_dir)?;
        let mut contents_images = Vec::new();
        for spec in IOS_APPICONSET_SIZES {
            let pm = engine.render_icon(
                project,
                spec.pixel_size,
                project_dir,
                IconMask::RawSquare,
                true,
            )?;
            let dest = set_dir.join(spec.filename);
            save_rgb_no_alpha(&pm, &dest, OutputFormat::Png, project.icon.background_color)?;
            contents_images.push(XcodeIconImage {
                filename: spec.filename,
                idiom: spec.idiom,
                scale: spec.scale,
                size: spec.size_pt,
            });
            tick(
                format!("iOS {}", spec.filename),
                &dest,
                &mut files_written,
                &mut total_bytes,
            );
        }
        let contents = XcodeContents {
            images: contents_images,
            info: XcodeInfo {
                author: "shipapp",
                version: 1,
            },
        };
        let contents_path = set_dir.join("Contents.json");
        fs::write(&contents_path, serde_json::to_string_pretty(&contents)?)?;
        tick(
            "AppIcon.appiconset/Contents.json".into(),
            &contents_path,
            &mut files_written,
            &mut total_bytes,
        );
    }

    // 6. Android res/mipmap-*
    if project.export.include_android_mipmap {
        let res_dir = out_dir.join("icons").join("android").join("res");
        for density in ANDROID_MIPMAP_DENSITIES {
            let dir = res_dir.join(density.folder);
            fs::create_dir_all(&dir)?;

            let sq = engine.render_icon(
                project,
                density.launcher_px,
                project_dir,
                IconMask::AndroidRoundedSquare,
                false,
            )?;
            let sq_path = dir.join("ic_launcher.png");
            save_rgba_png(&sq, &sq_path)?;
            tick(
                format!("{}/ic_launcher.png", density.folder),
                &sq_path,
                &mut files_written,
                &mut total_bytes,
            );

            let rnd = engine.render_icon(
                project,
                density.launcher_px,
                project_dir,
                IconMask::AndroidCircle,
                false,
            )?;
            let rnd_path = dir.join("ic_launcher_round.png");
            save_rgba_png(&rnd, &rnd_path)?;
            tick(
                format!("{}/ic_launcher_round.png", density.folder),
                &rnd_path,
                &mut files_written,
                &mut total_bytes,
            );

            let fg = engine.render_icon(
                project,
                density.foreground_px,
                project_dir,
                IconMask::AdaptiveForeground,
                false,
            )?;
            let fg_path = dir.join("ic_launcher_foreground.png");
            save_rgba_png(&fg, &fg_path)?;
            tick(
                format!("{}/ic_launcher_foreground.png", density.folder),
                &fg_path,
                &mut files_written,
                &mut total_bytes,
            );
        }
    }

    // 7. Localized SEO Store Listing Metadata (Standard JSON + Fastlane text files)
    if !project.store_listings.is_empty() {
        for (loc, listing) in &project.store_listings {
            if listing.is_empty() {
                continue;
            }
            if write_std {
                let meta_dir = out_dir.join("metadata").join(loc);
                fs::create_dir_all(&meta_dir)?;
                let meta_path = meta_dir.join("store_listing.json");
                fs::write(&meta_path, serde_json::to_string_pretty(listing)?)?;
                tick(
                    format!("metadata/{loc}/store_listing.json"),
                    &meta_path,
                    &mut files_written,
                    &mut total_bytes,
                );
            }
            if write_fastlane {
                let play_loc = play_fastlane_locale(loc);
                let play_dir = out_dir
                    .join("fastlane")
                    .join("metadata")
                    .join("android")
                    .join(play_loc);
                let play_fields = [
                    ("title.txt", &listing.play_title),
                    ("short_description.txt", &listing.play_short_description),
                    ("full_description.txt", &listing.play_full_description),
                ];
                for (fname, val) in play_fields {
                    if !val.trim().is_empty() {
                        fs::create_dir_all(&play_dir)?;
                        let fpath = play_dir.join(fname);
                        fs::write(&fpath, val)?;
                        tick(
                            format!("fastlane android/{play_loc}/{fname}"),
                            &fpath,
                            &mut files_written,
                            &mut total_bytes,
                        );
                    }
                }

                let apple_loc = apple_fastlane_locale(loc);
                let apple_dir = out_dir.join("fastlane").join("metadata").join(apple_loc);
                let apple_fields = [
                    ("name.txt", &listing.app_store_name),
                    ("subtitle.txt", &listing.app_store_subtitle),
                    ("keywords.txt", &listing.app_store_keywords),
                    ("promotional_text.txt", &listing.app_store_promotional_text),
                    ("description.txt", &listing.app_store_description),
                    ("release_notes.txt", &listing.app_store_whats_new),
                ];
                for (fname, val) in apple_fields {
                    if !val.trim().is_empty() {
                        fs::create_dir_all(&apple_dir)?;
                        let fpath = apple_dir.join(fname);
                        fs::write(&fpath, val)?;
                        tick(
                            format!("fastlane ios/{apple_loc}/{fname}"),
                            &fpath,
                            &mut files_written,
                            &mut total_bytes,
                        );
                    }
                }
            }
        }
    }

    // Run post-export file compliance checks
    for (path, ew, eh, allow_alpha, max_b, platform) in verify_targets {
        if let Ok(item) = validate_exported_file(&path, ew, eh, allow_alpha, max_b, platform) {
            report.items.push(item);
        }
    }

    // Write validation_report.json
    let report_path = out_dir.join("validation_report.json");
    fs::write(&report_path, serde_json::to_string_pretty(&report)?)?;
    tick(
        "validation_report.json".into(),
        &report_path,
        &mut files_written,
        &mut total_bytes,
    );

    // Optional ZIP packaging
    let zip_path = if project.export.create_zip {
        let zname = format!("{}_store_assets.zip", project.app_slug());
        let zpath = out_dir.join(zname);
        create_zip_archive(&out_dir, &files_written, &zpath)?;
        Some(zpath)
    } else {
        None
    };

    Ok(ExportSummary {
        output_dir: out_dir,
        zip_path,
        files_written,
        total_bytes,
        validation: report,
        elapsed_ms: started.elapsed().as_millis(),
    })
}

pub fn save_rgb_no_alpha(
    pixmap: &Pixmap,
    path: &Path,
    format: OutputFormat,
    bg_fallback: crate::model::HexColor,
) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let rgb = pixmap_to_rgb8(pixmap, bg_fallback);
    let file = File::create(path).with_context(|| format!("Cannot create {}", path.display()))?;
    let writer = BufWriter::new(file);
    match format {
        OutputFormat::Png => {
            let encoder = PngEncoder::new(writer);
            encoder
                .write_image(&rgb, pixmap.width(), pixmap.height(), ColorType::Rgb8.into())
                .with_context(|| format!("Failed to encode RGB PNG {}", path.display()))?;
        }
        OutputFormat::Jpeg { quality } => {
            let encoder = JpegEncoder::new_with_quality(writer, quality.clamp(50, 100));
            encoder
                .write_image(&rgb, pixmap.width(), pixmap.height(), ColorType::Rgb8.into())
                .with_context(|| format!("Failed to encode RGB JPEG {}", path.display()))?;
        }
    }
    Ok(())
}

pub fn save_rgba_png(pixmap: &Pixmap, path: &Path) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let rgba = pixmap_to_rgba8(pixmap);
    let file = File::create(path).with_context(|| format!("Cannot create {}", path.display()))?;
    let writer = BufWriter::new(file);
    let encoder = PngEncoder::new(writer);
    encoder
        .write_image(&rgba, pixmap.width(), pixmap.height(), ColorType::Rgba8.into())
        .with_context(|| format!("Failed to encode RGBA PNG {}", path.display()))?;
    Ok(())
}

fn create_zip_archive(base_dir: &Path, files: &[PathBuf], zip_path: &Path) -> Result<()> {
    let file = File::create(zip_path)
        .with_context(|| format!("Cannot create ZIP {}", zip_path.display()))?;
    let mut zip = ZipWriter::new(file);
    let opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let mut buf = Vec::new();

    for path in files {
        let rel = match path.strip_prefix(base_dir) {
            Ok(r) => r,
            Err(_) => continue,
        };
        let entry_name = rel
            .components()
            .map(|c| c.as_os_str().to_string_lossy())
            .collect::<Vec<_>>()
            .join("/");
        zip.start_file(&entry_name, opts)?;
        buf.clear();
        File::open(path)?.read_to_end(&mut buf)?;
        zip.write_all(&buf)?;
    }
    zip.finish()?;
    Ok(())
}

#[derive(Serialize)]
struct XcodeContents {
    images: Vec<XcodeIconImage>,
    info: XcodeInfo,
}

#[derive(Serialize)]
struct XcodeIconImage {
    filename: &'static str,
    idiom: &'static str,
    scale: &'static str,
    size: &'static str,
}

#[derive(Serialize)]
struct XcodeInfo {
    author: &'static str,
    version: u32,
}

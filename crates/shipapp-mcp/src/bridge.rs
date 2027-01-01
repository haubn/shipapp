use anyhow::{Context, Result, bail};
use serde_json::{Value, json};
use shipapp_ai::{
    AiClient, LocalizedPackRequest, apply_localized_pack_to_project, expand_locale_selector,
    generate_localized_store_pack,
};
use shipapp_core::{
    DeviceTarget, ExportLayout, LocalizedStoreListing, OutputFormat, RenderEngine, StorePlatform,
    UiLang, ValidationSeverity, apple_fastlane_locale, export_project, load_project,
    play_fastlane_locale, save_project, validate_project,
};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::app_store::AppStoreConnectClient;
use crate::google_play::GooglePlayClient;

pub fn validate_shipapp_project(project_path: &Path, lang_code: Option<&str>) -> Result<Value> {
    let ui_lang = lang_code
        .and_then(UiLang::from_code)
        .unwrap_or(UiLang::En);
    let project = load_project(project_path)?;
    let report = validate_project(&project, project_path.parent());
    let items: Vec<Value> = report
        .items
        .iter()
        .map(|item| {
            let sev = match item.severity {
                ValidationSeverity::Pass => "pass",
                ValidationSeverity::Warning => "warning",
                ValidationSeverity::Error => "error",
            };
            json!({
                "severity": sev,
                "title": item.title(ui_lang),
                "detail": item.detail(ui_lang),
            })
        })
        .collect();
    Ok(json!({
        "project_path": project_path.display().to_string(),
        "app_name": project.app_name,
        "bundle_id": project.bundle_id,
        "language": ui_lang.code(),
        "is_ready": report.is_ready(),
        "pass_count": report.pass_count(),
        "warning_count": report.warning_count(),
        "error_count": report.error_count(),
        "items": items,
    }))
}

pub fn export_shipapp_assets(
    project_path: &Path,
    out_dir: Option<&Path>,
    layout: Option<&str>,
    format: Option<&str>,
    create_zip: Option<bool>,
    play_frameless: Option<bool>,
) -> Result<Value> {
    let mut project = load_project(project_path)?;
    if let Some(dir) = out_dir {
        project.export.output_dir = dir.to_string_lossy().to_string();
    }
    if let Some(l) = layout {
        project.export.layout = match l.trim().to_ascii_lowercase().as_str() {
            "standard" => ExportLayout::Standard,
            "fastlane" => ExportLayout::Fastlane,
            "both" => ExportLayout::Both,
            other => bail!("Invalid export layout '{other}' (expected standard, fastlane, or both)"),
        };
    }
    if let Some(f) = format {
        project.export.image_format = match f.trim().to_ascii_lowercase().as_str() {
            "png" => OutputFormat::Png,
            "jpeg" | "jpg" => OutputFormat::Jpeg { quality: 92 },
            other => bail!("Invalid image format '{other}' (expected png or jpeg)"),
        };
    }
    if let Some(z) = create_zip {
        project.export.create_zip = z;
    }
    if let Some(pf) = play_frameless {
        project.export.google_play_frameless_override = pf;
    }
    let mut engine = RenderEngine::new();
    // Silent progress callback — NEVER write non-JSON-RPC output to stdout in MCP stdio mode.
    let summary = export_project(&mut engine, &project, project_path.parent(), |_| {})?;
    let files: Vec<String> = summary
        .files_written
        .iter()
        .map(|p| p.display().to_string())
        .collect();
    Ok(json!({
        "project_path": project_path.display().to_string(),
        "output_dir": summary.output_dir.display().to_string(),
        "zip_path": summary.zip_path.as_ref().map(|p| p.display().to_string()),
        "files_written_count": files.len(),
        "files_written": files,
        "total_bytes": summary.total_bytes,
        "elapsed_ms": summary.elapsed_ms,
        "validation": {
            "is_ready": summary.validation.is_ready(),
            "pass_count": summary.validation.pass_count(),
            "warning_count": summary.validation.warning_count(),
            "error_count": summary.validation.error_count(),
        }
    }))
}

fn temp_export_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    std::env::temp_dir().join(format!("shipapp_mcp_{tag}_{nanos}"))
}

fn sorted_image_files(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| {
            p.is_file()
                && matches!(
                    p.extension()
                        .and_then(|x| x.to_str())
                        .map(|s| s.to_ascii_lowercase())
                        .as_deref(),
                    Some("png") | Some("jpg") | Some("jpeg")
                )
        })
        .collect();
    files.sort();
    files
}

fn ensure_fastlane_export(
    project_path: &Path,
    export_dir: Option<&Path>,
    tag: &str,
) -> Result<(PathBuf, bool)> {
    if let Some(existing) = export_dir {
        if !existing.exists() {
            bail!("Provided export_dir does not exist: {}", existing.display());
        }
        return Ok((existing.to_path_buf(), false));
    }
    let dir = temp_export_dir(tag);
    let _ = export_shipapp_assets(
        project_path,
        Some(&dir),
        Some("fastlane"),
        Some("png"),
        Some(false),
        None,
    )?;
    Ok((dir, true))
}

fn non_empty_str(s: &str) -> Option<&str> {
    let t = s.trim();
    if t.is_empty() { None } else { Some(t) }
}

#[allow(clippy::too_many_arguments)]
pub async fn sync_google_play_assets(
    gplay: &GooglePlayClient,
    project_path: &Path,
    package_name: Option<&str>,
    export_dir: Option<&Path>,
    locales_filter: Option<Vec<String>>,
    include_metadata: bool,
    include_screenshots: bool,
    include_feature_graphic: bool,
    include_icon: bool,
    ai_generated_state: Option<&str>,
    replace_existing: bool,
    commit: bool,
    dry_run: bool,
) -> Result<Value> {
    let project = load_project(project_path)?;
    let needs_files = include_screenshots || include_feature_graphic || include_icon;
    let (resolved_dir, is_temp) = if needs_files {
        ensure_fastlane_export(project_path, export_dir, "gplay")?
    } else {
        (PathBuf::new(), false)
    };
    let pkg = package_name
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&project.bundle_id)
        .to_string();

    let selected_locales: Vec<String> = match locales_filter {
        Some(list) if !list.is_empty() => list,
        _ => project.locales.iter().map(|l| l.code.clone()).collect(),
    };

    let mut metadata_plan: Vec<(String, LocalizedStoreListing)> = Vec::new();
    if include_metadata {
        for loc in &selected_locales {
            if let Some(listing) = project.store_listing_for_locale(loc)
                && listing.has_google_play()
            {
                let play_loc = play_fastlane_locale(loc).to_string();
                metadata_plan.push((play_loc, listing.clone()));
            }
        }
    }

    // Build upload plan: (play_locale, image_type, Vec<PathBuf>)
    let mut plan: Vec<(String, String, Vec<PathBuf>)> = Vec::new();
    if needs_files {
        for loc in &selected_locales {
            let play_loc = play_fastlane_locale(loc).to_string();
            let images_root = resolved_dir
                .join("fastlane")
                .join("metadata")
                .join("android")
                .join(&play_loc)
                .join("images");
            if include_screenshots {
                for folder in ["phoneScreenshots", "sevenInchScreenshots", "tenInchScreenshots"] {
                    let files = sorted_image_files(&images_root.join(folder));
                    if !files.is_empty() {
                        plan.push((play_loc.clone(), folder.to_string(), files));
                    }
                }
            }
            if include_feature_graphic {
                let fg_png = images_root.join("featureGraphic.png");
                let fg_jpg = images_root.join("featureGraphic.jpg");
                let fg = if fg_png.is_file() {
                    Some(fg_png)
                } else if fg_jpg.is_file() {
                    Some(fg_jpg)
                } else {
                    None
                };
                if let Some(p) = fg {
                    plan.push((play_loc.clone(), "featureGraphic".to_string(), vec![p]));
                }
            }
            if include_icon {
                let icon_p = images_root.join("icon.png");
                if icon_p.is_file() {
                    plan.push((play_loc.clone(), "icon".to_string(), vec![icon_p]));
                }
            }
        }
    }

    let plan_json: Vec<Value> = plan
        .iter()
        .map(|(loc, itype, files)| {
            json!({
                "play_locale": loc,
                "image_type": itype,
                "files": files.iter().map(|f| f.display().to_string()).collect::<Vec<_>>(),
            })
        })
        .collect();
    let metadata_plan_json: Vec<Value> = metadata_plan
        .iter()
        .map(|(play_loc, listing)| {
            json!({
                "play_locale": play_loc,
                "title": listing.play_title,
                "short_description": listing.play_short_description,
                "full_description": listing.play_full_description,
                "char_counts": {
                    "title": listing.play_title.chars().count(),
                    "short_description": listing.play_short_description.chars().count(),
                    "full_description": listing.play_full_description.chars().count(),
                }
            })
        })
        .collect();

    if dry_run {
        if is_temp {
            let _ = fs::remove_dir_all(&resolved_dir);
        }
        return Ok(json!({
            "dry_run": true,
            "package_name": pkg,
            "project_path": project_path.display().to_string(),
            "planned_metadata": metadata_plan_json,
            "planned_uploads": plan_json,
            "total_files": plan.iter().map(|(_, _, f)| f.len()).sum::<usize>(),
        }));
    }

    let created = gplay.create_edit(Some(&pkg)).await?;
    let edit_id = created
        .get("id")
        .and_then(Value::as_str)
        .context("Google Play edits.insert response missing id")?
        .to_string();

    let mut metadata_updated: Vec<Value> = Vec::new();
    let mut uploaded_results: Vec<Value> = Vec::new();
    let sync_res: Result<()> = async {
        for (play_loc, listing) in &metadata_plan {
            let _ = gplay
                .update_listing(
                    Some(&pkg),
                    Some(&edit_id),
                    play_loc,
                    non_empty_str(&listing.play_title),
                    non_empty_str(&listing.play_short_description),
                    non_empty_str(&listing.play_full_description),
                    None,
                    false,
                )
                .await?;
            metadata_updated.push(json!({
                "play_locale": play_loc,
                "title_chars": listing.play_title.chars().count(),
                "short_description_chars": listing.play_short_description.chars().count(),
                "full_description_chars": listing.play_full_description.chars().count(),
            }));
        }
        for (play_loc, image_type, files) in &plan {
            if replace_existing {
                let _ = gplay
                    .delete_all_images(Some(&pkg), &edit_id, play_loc, image_type)
                    .await?;
            }
            let mut uploaded_files = Vec::new();
            for file in files {
                let r = gplay
                    .upload_image(
                        Some(&pkg),
                        Some(&edit_id),
                        play_loc,
                        image_type,
                        file,
                        false,
                        ai_generated_state,
                        false,
                    )
                    .await?;
                uploaded_files.push(r);
            }
            uploaded_results.push(json!({
                "play_locale": play_loc,
                "image_type": image_type,
                "count": uploaded_files.len(),
            }));
        }
        Ok(())
    }
    .await;

    if is_temp {
        let _ = fs::remove_dir_all(&resolved_dir);
    }
    if let Err(err) = sync_res {
        let _ = gplay.delete_edit(Some(&pkg), &edit_id).await;
        return Err(err);
    }

    let validated = gplay.validate_edit(Some(&pkg), &edit_id).await?;
    let commit_result = if commit {
        Some(gplay.commit_edit(Some(&pkg), &edit_id, None).await?)
    } else {
        None
    };

    Ok(json!({
        "dry_run": false,
        "package_name": pkg,
        "edit_id": edit_id,
        "committed": commit,
        "validation": validated,
        "commit_result": commit_result,
        "metadata_updated": metadata_updated,
        "uploaded": uploaded_results,
    }))
}

fn device_target_to_asc_display_type(target: DeviceTarget) -> Option<&'static str> {
    match target {
        DeviceTarget::IosPhone63 | DeviceTarget::IosPhone69 => Some("APP_IPHONE_67"),
        DeviceTarget::IosPhone65 => Some("APP_IPHONE_65"),
        DeviceTarget::IosIpad13 => Some("APP_IPAD_PRO_3GEN_129"),
        DeviceTarget::IosIpad11 => Some("APP_IPAD_PRO_3GEN_11"),
        _ => None,
    }
}

fn parse_device_target(name: &str) -> Result<DeviceTarget> {
    match name.trim().to_ascii_lowercase().as_str() {
        "ios_phone_63" => Ok(DeviceTarget::IosPhone63),
        "ios_phone_69" => Ok(DeviceTarget::IosPhone69),
        "ios_phone_65" => Ok(DeviceTarget::IosPhone65),
        "ios_ipad_13" => Ok(DeviceTarget::IosIpad13),
        "ios_ipad_11" => Ok(DeviceTarget::IosIpad11),
        other => bail!("Unsupported App Store target '{other}'"),
    }
}

#[allow(clippy::too_many_arguments)]
pub async fn sync_app_store_assets(
    asc: &AppStoreConnectClient,
    project_path: &Path,
    app_id: Option<&str>,
    app_info_id: Option<&str>,
    version_id: Option<&str>,
    export_dir: Option<&Path>,
    locales_filter: Option<Vec<String>>,
    targets_filter: Option<Vec<String>>,
    include_metadata: bool,
    include_screenshots: bool,
    replace_existing: bool,
    dry_run: bool,
) -> Result<Value> {
    let project = load_project(project_path)?;
    let (resolved_dir, is_temp) = if include_screenshots {
        ensure_fastlane_export(project_path, export_dir, "asc")?
    } else {
        (PathBuf::new(), false)
    };

    let selected_locales: Vec<String> = match locales_filter {
        Some(list) if !list.is_empty() => list,
        _ => project.locales.iter().map(|l| l.code.clone()).collect(),
    };

    let mut metadata_plan: Vec<(String, LocalizedStoreListing)> = Vec::new();
    if include_metadata {
        for loc in &selected_locales {
            if let Some(listing) = project.store_listing_for_locale(loc)
                && (listing.has_app_store_info() || listing.has_app_store_version())
            {
                let apple_loc = apple_fastlane_locale(loc).to_string();
                metadata_plan.push((apple_loc, listing.clone()));
            }
        }
    }

    let targets: Vec<DeviceTarget> = match targets_filter {
        Some(list) if !list.is_empty() => list
            .iter()
            .map(|t| parse_device_target(t))
            .collect::<Result<Vec<_>>>()?,
        _ => project
            .enabled_targets
            .iter()
            .copied()
            .filter(|t| t.platform() == StorePlatform::AppStore)
            .collect(),
    };

    // Group exported screenshots by (apple_locale, asc_display_type)
    // Prefer the first target if both IosPhone63 and IosPhone69 map to APP_IPHONE_67.
    let mut plan: BTreeMap<(String, String), Vec<PathBuf>> = BTreeMap::new();
    if include_screenshots {
        for loc in &selected_locales {
            let apple_loc = apple_fastlane_locale(loc).to_string();
            let dir = resolved_dir
                .join("fastlane")
                .join("screenshots")
                .join(&apple_loc);
            let all_files = sorted_image_files(&dir);
            for &target in &targets {
                let Some(display_type) = device_target_to_asc_display_type(target) else {
                    continue;
                };
                let prefix = format!("{}_", target.fastlane_prefix_or_dir());
                let matched: Vec<PathBuf> = all_files
                    .iter()
                    .filter(|p| {
                        p.file_name()
                            .and_then(|n| n.to_str())
                            .is_some_and(|n| n.starts_with(&prefix))
                    })
                    .cloned()
                    .collect();
                if !matched.is_empty() {
                    plan.entry((apple_loc.clone(), display_type.to_string()))
                        .or_insert(matched);
                }
            }
        }
    }

    let plan_json: Vec<Value> = plan
        .iter()
        .map(|((loc, dtype), files)| {
            json!({
                "apple_locale": loc,
                "screenshot_display_type": dtype,
                "files": files.iter().map(|f| f.display().to_string()).collect::<Vec<_>>(),
            })
        })
        .collect();
    let metadata_plan_json: Vec<Value> = metadata_plan
        .iter()
        .map(|(apple_loc, listing)| {
            json!({
                "apple_locale": apple_loc,
                "name": listing.app_store_name,
                "subtitle": listing.app_store_subtitle,
                "keywords": listing.app_store_keywords,
                "promotional_text": listing.app_store_promotional_text,
                "description": listing.app_store_description,
                "whats_new": listing.app_store_whats_new,
                "char_counts": {
                    "name": listing.app_store_name.chars().count(),
                    "subtitle": listing.app_store_subtitle.chars().count(),
                    "keywords": listing.app_store_keywords.chars().count(),
                    "promotional_text": listing.app_store_promotional_text.chars().count(),
                    "description": listing.app_store_description.chars().count(),
                    "whats_new": listing.app_store_whats_new.chars().count(),
                }
            })
        })
        .collect();

    if dry_run {
        if is_temp {
            let _ = fs::remove_dir_all(&resolved_dir);
        }
        return Ok(json!({
            "dry_run": true,
            "app_id": app_id,
            "app_info_id": app_info_id,
            "version_id": version_id,
            "project_path": project_path.display().to_string(),
            "planned_metadata": metadata_plan_json,
            "planned_uploads": plan_json,
            "total_files": plan.values().map(|v| v.len()).sum::<usize>(),
        }));
    }

    let vid = version_id
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            anyhow::anyhow!("version_id is required when dry_run=false for App Store Connect sync")
        })?;

    let mut metadata_updated = Vec::new();
    let mut app_info_updated = Vec::new();
    let mut warnings = Vec::new();
    let mut results = Vec::new();
    let sync_res: Result<()> = async {
        // Resolve/create version localization ID per apple_locale
        let existing_locs = asc.list_version_localizations(vid).await?;
        let mut loc_ids: BTreeMap<String, String> = BTreeMap::new();
        if let Some(arr) = existing_locs.get("data").and_then(Value::as_array) {
            for item in arr {
                if let (Some(id), Some(locale)) = (
                    item.get("id").and_then(Value::as_str),
                    item.get("attributes")
                        .and_then(|a| a.get("locale"))
                        .and_then(Value::as_str),
                ) {
                    loc_ids.insert(locale.to_string(), id.to_string());
                }
            }
        }

        let has_app_info_target =
            app_id.map(str::trim).is_some_and(|s| !s.is_empty())
                || asc.default_app_id().is_some()
                || app_info_id.map(str::trim).is_some_and(|s| !s.is_empty());

        for (apple_loc, listing) in &metadata_plan {
            if listing.has_app_store_version() {
                let existing_id = loc_ids.get(apple_loc).map(String::as_str);
                let up = asc
                    .upsert_version_localization(
                        existing_id,
                        Some(vid),
                        Some(apple_loc),
                        non_empty_str(&listing.app_store_description),
                        non_empty_str(&listing.app_store_keywords),
                        non_empty_str(&listing.app_store_promotional_text),
                        non_empty_str(&listing.app_store_whats_new),
                        None,
                        None,
                    )
                    .await?;
                if let Some(id) = up
                    .get("data")
                    .and_then(|d| d.get("id"))
                    .and_then(Value::as_str)
                {
                    loc_ids.insert(apple_loc.clone(), id.to_string());
                }
                metadata_updated.push(json!({
                    "apple_locale": apple_loc,
                    "keywords_chars": listing.app_store_keywords.chars().count(),
                    "description_chars": listing.app_store_description.chars().count(),
                }));
            }
            if listing.has_app_store_info() {
                if has_app_info_target {
                    let _ = asc
                        .upsert_app_info_localization(
                            app_id,
                            app_info_id,
                            apple_loc,
                            non_empty_str(&listing.app_store_name),
                            non_empty_str(&listing.app_store_subtitle),
                            None,
                            None,
                        )
                        .await?;
                    app_info_updated.push(json!({
                        "apple_locale": apple_loc,
                        "name_chars": listing.app_store_name.chars().count(),
                        "subtitle_chars": listing.app_store_subtitle.chars().count(),
                    }));
                } else {
                    warnings.push(format!(
                        "Skipped appInfoLocalization (name/subtitle) for '{apple_loc}': provide app_id, app_info_id, or APPLE_ASC_APP_ID."
                    ));
                }
            }
        }

        for ((apple_loc, display_type), files) in &plan {
            let loc_id = if let Some(id) = loc_ids.get(apple_loc) {
                id.clone()
            } else {
                let created = asc
                    .upsert_version_localization(
                        None,
                        Some(vid),
                        Some(apple_loc),
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                    )
                    .await?;
                let id = created
                    .get("data")
                    .and_then(|d| d.get("id"))
                    .and_then(Value::as_str)
                    .context("Created appStoreVersionLocalization missing id")?
                    .to_string();
                loc_ids.insert(apple_loc.clone(), id.clone());
                id
            };
            let (set_id, existing_shot_ids) =
                asc.ensure_screenshot_set(&loc_id, display_type).await?;
            if replace_existing {
                for sid in existing_shot_ids {
                    let _ = asc.delete_screenshot(&sid).await?;
                }
            }
            let mut uploaded_ids = Vec::new();
            for file in files {
                let up = asc
                    .upload_screenshot_to_set(&set_id, display_type, file)
                    .await?;
                if let Some(sid) = up.get("screenshot_id").and_then(Value::as_str) {
                    uploaded_ids.push(sid.to_string());
                }
            }
            results.push(json!({
                "apple_locale": apple_loc,
                "version_localization_id": loc_id,
                "screenshot_set_id": set_id,
                "display_type": display_type,
                "uploaded_count": uploaded_ids.len(),
                "screenshot_ids": uploaded_ids,
            }));
        }
        Ok(())
    }
    .await;

    if is_temp {
        let _ = fs::remove_dir_all(&resolved_dir);
    }
    sync_res?;

    Ok(json!({
        "dry_run": false,
        "app_id": app_id,
        "app_info_id": app_info_id,
        "version_id": vid,
        "metadata_updated": metadata_updated,
        "app_info_updated": app_info_updated,
        "warnings": warnings,
        "uploaded": results,
    }))
}

#[derive(Debug, Clone)]
pub struct AutopublishOptions {
    pub project_path: PathBuf,
    pub app_description: String,
    pub locales: String,
    pub platforms: Vec<String>,
    pub package_name: Option<String>,
    pub app_id: Option<String>,
    pub app_info_id: Option<String>,
    pub version_id: Option<String>,
    pub tone: String,
    pub keywords_hint: Option<String>,
    pub whats_new_hint: Option<String>,
    pub generate_seo: bool,
    pub generate_images: bool,
    pub image_style_hint: Option<String>,
    pub apply_slide_bg_to_all_slides: bool,
    pub replace_existing: bool,
    pub save_project: bool,
    pub commit_google_play: bool,
    pub dry_run: bool,
}

pub async fn autopublish_localized_store_update(
    ai: &AiClient,
    gplay: &GooglePlayClient,
    asc: &AppStoreConnectClient,
    opts: &AutopublishOptions,
) -> Result<Value> {
    let mut project = load_project(&opts.project_path)?;
    let target_locales = expand_locale_selector(&opts.locales, &project);
    if target_locales.is_empty() {
        bail!("No target locales resolved from '{}'", opts.locales);
    }

    let proj_dir = opts
        .project_path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .map(Path::to_path_buf);
    let mut temp_proj_dir: Option<PathBuf> = None;
    let mut effective_project_path = opts.project_path.clone();
    let mut saved_project = false;
    let mut seo_pack_summary: Option<Value> = None;

    if opts.generate_seo || opts.generate_images {
        let assets_root = proj_dir.as_deref().unwrap_or_else(|| Path::new("."));
        let req = LocalizedPackRequest {
            app_name: project.app_name.clone(),
            app_description: opts.app_description.clone(),
            locales: target_locales.clone(),
            slide_count: project.slides.len(),
            tone: opts.tone.clone(),
            keywords_hint: opts.keywords_hint.clone(),
            whats_new_hint: opts.whats_new_hint.clone(),
            generate_images: opts.generate_images,
            image_style_hint: opts.image_style_hint.clone(),
            image_targets: vec!["slide_bg".into(), "feature_bg".into()],
            slide_indices: vec![0],
            apply_slide_bg_to_all_slides: opts.apply_slide_bg_to_all_slides,
        };
        let pack = generate_localized_store_pack(ai, &req, Some(assets_root)).await?;
        let count = apply_localized_pack_to_project(
            &mut project,
            &pack,
            proj_dir.as_deref(),
            opts.apply_slide_bg_to_all_slides,
        );
        let mut images_count = 0usize;
        for entry in pack.locales.values() {
            images_count += entry.generated_images.slide_backgrounds.len();
            if entry.generated_images.feature_background.is_some() {
                images_count += 1;
            }
        }
        seo_pack_summary = Some(json!({
            "locales_generated": pack.locales.keys().collect::<Vec<_>>(),
            "locales_applied": count,
            "images_generated": images_count,
        }));

        if opts.save_project || !opts.dry_run {
            save_project(&opts.project_path, &project)?;
            saved_project = true;
        } else {
            let td = temp_export_dir("autopub_proj");
            fs::create_dir_all(&td)?;
            let tmp_file = td.join("preview.shipapp.json");
            save_project(&tmp_file, &project)?;
            effective_project_path = tmp_file;
            temp_proj_dir = Some(td);
        }
    }

    let report = validate_project(&project, proj_dir.as_deref());
    let validation_json = json!({
        "is_ready": report.is_ready(),
        "pass_count": report.pass_count(),
        "warning_count": report.warning_count(),
        "error_count": report.error_count(),
    });
    if !opts.dry_run && !report.is_ready() {
        let errs: Vec<String> = report
            .items
            .iter()
            .filter(|i| i.severity == ValidationSeverity::Error)
            .map(|i| format!("{}: {}", i.code, i.title(UiLang::En)))
            .collect();
        if let Some(td) = temp_proj_dir {
            let _ = fs::remove_dir_all(&td);
        }
        bail!("Project validation failed before live publish: {}", errs.join("; "));
    }

    let export_dir = temp_export_dir("autopub_export");
    let export_res = (|| -> Result<()> {
        let mut exp_proj = project.clone();
        exp_proj.export.output_dir = export_dir.to_string_lossy().to_string();
        exp_proj.export.layout = ExportLayout::Fastlane;
        exp_proj.export.create_zip = false;
        let mut engine = RenderEngine::new();
        let _ = export_project(&mut engine, &exp_proj, proj_dir.as_deref(), |_| {})?;
        Ok(())
    })();
    if let Err(err) = export_res {
        let _ = fs::remove_dir_all(&export_dir);
        if let Some(td) = temp_proj_dir {
            let _ = fs::remove_dir_all(&td);
        }
        return Err(err);
    }

    let want_play = opts.platforms.iter().any(|p| {
        matches!(
            p.trim().to_ascii_lowercase().as_str(),
            "google_play" | "play" | "android" | "both" | "all"
        )
    });
    let want_asc = opts.platforms.iter().any(|p| {
        matches!(
            p.trim().to_ascii_lowercase().as_str(),
            "app_store" | "apple" | "ios" | "both" | "all"
        )
    });

    let gplay_res = if want_play {
        Some(
            sync_google_play_assets(
                gplay,
                &effective_project_path,
                opts.package_name.as_deref(),
                Some(&export_dir),
                Some(target_locales.clone()),
                true,
                true,
                true,
                true,
                if opts.generate_images {
                    Some("aiGeneratedStateAiGeneratedDeveloperAttested")
                } else {
                    None
                },
                opts.replace_existing,
                opts.commit_google_play,
                opts.dry_run,
            )
            .await,
        )
    } else {
        None
    };

    let asc_res = if want_asc {
        Some(
            sync_app_store_assets(
                asc,
                &effective_project_path,
                opts.app_id.as_deref(),
                opts.app_info_id.as_deref(),
                opts.version_id.as_deref(),
                Some(&export_dir),
                Some(target_locales.clone()),
                None,
                true,
                true,
                opts.replace_existing,
                opts.dry_run,
            )
            .await,
        )
    } else {
        None
    };

    let _ = fs::remove_dir_all(&export_dir);
    if let Some(td) = temp_proj_dir {
        let _ = fs::remove_dir_all(&td);
    }

    let gplay_json = match gplay_res {
        Some(Ok(v)) => Some(v),
        Some(Err(e)) => Some(json!({ "error": e.to_string() })),
        None => None,
    };
    let asc_json = match asc_res {
        Some(Ok(v)) => Some(v),
        Some(Err(e)) => Some(json!({ "error": e.to_string() })),
        None => None,
    };

    Ok(json!({
        "dry_run": opts.dry_run,
        "saved_project": saved_project,
        "project_path": opts.project_path.display().to_string(),
        "locales": target_locales,
        "seo_pack_summary": seo_pack_summary,
        "validation": validation_json,
        "google_play": gplay_json,
        "app_store": asc_json,
    }))
}


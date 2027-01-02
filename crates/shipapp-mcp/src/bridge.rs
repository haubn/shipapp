use anyhow::{Context, Result, bail};
use serde::Serialize;
use serde_json::{Value, json};
use shipapp_ai::{
    AiClient, LocalizedPackRequest, apply_localized_pack_to_project, expand_locale_selector,
    generate_localized_store_pack,
};
use shipapp_core::{
    DeviceTarget, ExportLayout, LocalizedStoreListing, OutputFormat, RenderEngine, ShipProject,
    StorePlatform, UiLang, ValidationSeverity, apple_fastlane_locale, export_project, load_project,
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
        "app_version": project.app_version,
        "build_number": project.build_number,
        "version_count": project.versions.len(),
        "language": ui_lang.code(),
        "is_ready": report.is_ready(),
        "pass_count": report.pass_count(),
        "warning_count": report.warning_count(),
        "error_count": report.error_count(),
        "items": items,
    }))
}

pub fn list_workspace_projects() -> Result<Value> {
    let ws = shipapp_core::load_workspace();
    let projects: Vec<Value> = ws
        .sorted_projects()
        .into_iter()
        .map(|p| serde_json::to_value(p).unwrap_or_else(|_| json!({ "id": p.id })))
        .collect();
    Ok(json!({
        "total": projects.len(),
        "last_active_project_id": ws.last_active_project_id,
        "projects": projects,
    }))
}

#[allow(clippy::too_many_arguments)]
pub fn manage_project_versions(
    project_path: &Path,
    action: &str,
    version: Option<&str>,
    build_number: Option<&str>,
    status: Option<&str>,
    notes: Option<&str>,
    clone_from: Option<&str>,
    apple_version_id: Option<&str>,
    play_track: Option<&str>,
) -> Result<Value> {
    let mut project = load_project(project_path)?;
    let act = action.trim().to_ascii_lowercase();
    let mut mutated = false;
    match act.as_str() {
        "list" => {}
        "create" => {
            let (def_ver, def_build) = project.suggest_next_version();
            let v_str = version
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or(&def_ver);
            let b_str = build_number
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or(&def_build);
            project.create_version(v_str, b_str, notes.unwrap_or(""), clone_from)?;
            mutated = true;
        }
        "switch" => {
            let target = version
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .context("Missing 'version' for switch action")?;
            project.switch_version(target)?;
            mutated = true;
        }
        "update_status" | "update" => {
            let target = version
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or(&project.app_version)
                .to_string();
            let parsed_status = match status.map(str::trim).filter(|s| !s.is_empty()) {
                Some(raw) => Some(shipapp_core::ReleaseStatus::from_code(raw).ok_or_else(|| {
                    anyhow::anyhow!(
                        "Invalid status '{raw}'. Expected one of: draft, in_review, released, archived"
                    )
                })?),
                None => None,
            };
            project.update_version_meta(
                &target,
                build_number,
                parsed_status,
                notes,
                apple_version_id.map(|s| Some(s.to_string())),
                play_track.map(|s| Some(s.to_string())),
            )?;
            mutated = true;
        }
        "delete" => {
            let target = version
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .context("Missing 'version' for delete action")?;
            project.delete_version(target)?;
            mutated = true;
        }
        other => bail!(
            "Unsupported version action '{other}'. Expected: list, create, switch, update_status, delete"
        ),
    }

    if mutated {
        save_project(project_path, &project)?;
        let mut ws = shipapp_core::load_workspace();
        ws.register_or_update_project(project_path, &project);
        let _ = shipapp_core::save_workspace(&ws);
    }

    let versions_json: Vec<Value> = project
        .versions
        .iter()
        .map(|v| {
            json!({
                "version": v.version,
                "build_number": v.build_number,
                "status": v.status.code(),
                "notes": v.notes,
                "apple_version_id": v.apple_version_id,
                "play_track": v.play_track,
                "active": v.version.eq_ignore_ascii_case(&project.app_version),
                "slide_count": v.snapshot.slides.len(),
                "locale_count": v.snapshot.locales.len(),
                "listing_count": v.snapshot.store_listings.len(),
                "updated_at": v.updated_at,
            })
        })
        .collect();

    Ok(json!({
        "project_path": project_path.display().to_string(),
        "app_name": project.app_name,
        "action": act,
        "active_version": project.app_version,
        "active_build": project.build_number,
        "version_count": versions_json.len(),
        "versions": versions_json,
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

fn ensure_fastlane_export_for_project(
    project: &ShipProject,
    assets_base_dir: Option<&Path>,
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
    let mut exp_proj = project.clone();
    exp_proj.export.output_dir = dir.to_string_lossy().to_string();
    exp_proj.export.layout = ExportLayout::Fastlane;
    exp_proj.export.image_format = OutputFormat::Png;
    exp_proj.export.create_zip = false;
    let mut engine = RenderEngine::new();
    let _ = export_project(&mut engine, &exp_proj, assets_base_dir, |_| {})?;
    Ok((dir, true))
}

fn non_empty_str(s: &str) -> Option<&str> {
    let t = s.trim();
    if t.is_empty() { None } else { Some(t) }
}

#[derive(Debug, Clone, Serialize)]
pub struct AppStoreVersionSummary {
    pub id: String,
    pub version_string: String,
    pub platform: String,
    pub state: String,
    pub editable: bool,
}

pub fn is_editable_app_store_state(state: &str) -> bool {
    matches!(
        state,
        "PREPARE_FOR_SUBMISSION"
            | "DEVELOPER_REJECTED"
            | "REJECTED"
            | "METADATA_REJECTED"
            | "WAITING_FOR_REVIEW"
    )
}

pub async fn fetch_app_store_versions(
    asc: &AppStoreConnectClient,
    app_id: Option<&str>,
) -> Result<Vec<AppStoreVersionSummary>> {
    let resp = asc.list_versions(app_id, Some("IOS"), None, Some(20)).await?;
    let mut versions = Vec::new();
    if let Some(arr) = resp.get("data").and_then(Value::as_array) {
        for item in arr {
            let Some(id) = item.get("id").and_then(Value::as_str) else {
                continue;
            };
            let attrs = item.get("attributes");
            let version_string = attrs
                .and_then(|a| a.get("versionString"))
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let platform = attrs
                .and_then(|a| a.get("platform"))
                .and_then(Value::as_str)
                .unwrap_or("IOS")
                .to_string();
            let state = attrs
                .and_then(|a| a.get("appStoreState"))
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let editable = is_editable_app_store_state(&state);
            versions.push(AppStoreVersionSummary {
                id: id.to_string(),
                version_string,
                platform,
                state,
                editable,
            });
        }
    }
    Ok(versions)
}

pub async fn resolve_editable_version_id(
    asc: &AppStoreConnectClient,
    app_id: Option<&str>,
    explicit_version_id: Option<&str>,
) -> Result<String> {
    if let Some(v) = explicit_version_id.map(str::trim).filter(|s| !s.is_empty()) {
        return Ok(v.to_string());
    }
    let versions = fetch_app_store_versions(asc, app_id).await?;
    if let Some(v) = versions
        .iter()
        .find(|v| v.state == "PREPARE_FOR_SUBMISSION")
    {
        return Ok(v.id.clone());
    }
    if let Some(v) = versions.iter().find(|v| v.editable) {
        return Ok(v.id.clone());
    }
    bail!(
        "No editable iOS App Store version found. Provide version_id explicitly or create a new version in App Store Connect."
    )
}

#[allow(clippy::too_many_arguments)]
pub async fn sync_google_play_project_data(
    gplay: &GooglePlayClient,
    project: &ShipProject,
    assets_base_dir: Option<&Path>,
    project_label: &str,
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
    sync_google_play_project_data_with_progress(
        gplay,
        project,
        assets_base_dir,
        project_label,
        package_name,
        export_dir,
        locales_filter,
        include_metadata,
        include_screenshots,
        include_feature_graphic,
        include_icon,
        ai_generated_state,
        replace_existing,
        commit,
        dry_run,
        None,
    )
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn sync_google_play_project_data_with_progress(
    gplay: &GooglePlayClient,
    project: &ShipProject,
    assets_base_dir: Option<&Path>,
    project_label: &str,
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
    progress: Option<&crate::pipeline::StepProgressHandle>,
) -> Result<Value> {
    use crate::pipeline::McpLogLevel;
    let needs_files = include_screenshots || include_feature_graphic || include_icon;
    let (resolved_dir, is_temp) = if needs_files {
        ensure_fastlane_export_for_project(project, assets_base_dir, export_dir, "gplay")?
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

    let total_files: usize = plan.iter().map(|(_, _, f)| f.len()).sum();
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
        if let Some(p) = progress {
            p.log(
                McpLogLevel::Info,
                Some("shipapp_sync_google_play_assets"),
                format!(
                    "Dry-run plan for {pkg}: {} metadata locale(s), {total_files} image file(s)",
                    metadata_plan.len()
                ),
            );
        }
        if is_temp {
            let _ = fs::remove_dir_all(&resolved_dir);
        }
        return Ok(json!({
            "dry_run": true,
            "package_name": pkg,
            "project_path": project_label,
            "planned_metadata": metadata_plan_json,
            "planned_uploads": plan_json,
            "total_files": total_files,
        }));
    }

    if let Some(p) = progress {
        p.check_cancelled()?;
        p.log(
            McpLogLevel::Rpc,
            Some("gplay_create_edit"),
            format!("Creating Google Play edit for {pkg}…"),
        );
    }
    let created = gplay.create_edit(Some(&pkg)).await?;
    let edit_id = created
        .get("id")
        .and_then(Value::as_str)
        .context("Google Play edits.insert response missing id")?
        .to_string();
    if let Some(p) = progress {
        p.log(
            McpLogLevel::Success,
            Some("gplay_create_edit"),
            format!("Opened edit_id={edit_id}"),
        );
    }

    let total_ops = metadata_plan.len() + total_files + 1 + usize::from(commit);
    let mut done_ops = 0usize;

    let mut metadata_updated: Vec<Value> = Vec::new();
    let mut uploaded_results: Vec<Value> = Vec::new();
    let sync_res: Result<()> = async {
        for (play_loc, listing) in &metadata_plan {
            if let Some(p) = progress {
                p.check_cancelled()?;
                p.progress(
                    done_ops,
                    total_ops,
                    format!("Updating Play listing [{play_loc}]…"),
                );
            }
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
            done_ops += 1;
            if let Some(p) = progress {
                p.log(
                    McpLogLevel::Rpc,
                    Some("gplay_update_listing"),
                    format!("Updated listing [{play_loc}]"),
                );
                p.progress(done_ops, total_ops, format!("Listing [{play_loc}] updated"));
            }
            metadata_updated.push(json!({
                "play_locale": play_loc,
                "title_chars": listing.play_title.chars().count(),
                "short_description_chars": listing.play_short_description.chars().count(),
                "full_description_chars": listing.play_full_description.chars().count(),
            }));
        }
        for (play_loc, image_type, files) in &plan {
            if replace_existing {
                if let Some(p) = progress {
                    p.check_cancelled()?;
                    p.log(
                        McpLogLevel::Rpc,
                        Some("gplay_delete_all_images"),
                        format!("Clearing existing {image_type} for [{play_loc}]"),
                    );
                }
                let _ = gplay
                    .delete_all_images(Some(&pkg), &edit_id, play_loc, image_type)
                    .await?;
            }
            let mut uploaded_files = Vec::new();
            for (idx, file) in files.iter().enumerate() {
                if let Some(p) = progress {
                    p.check_cancelled()?;
                    p.progress(
                        done_ops,
                        total_ops,
                        format!(
                            "Uploading {image_type} [{play_loc}] {}/{}…",
                            idx + 1,
                            files.len()
                        ),
                    );
                }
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
                done_ops += 1;
                if let Some(p) = progress {
                    p.log(
                        McpLogLevel::Rpc,
                        Some("gplay_upload_image"),
                        format!(
                            "Uploaded {image_type} [{play_loc}] {}/{}",
                            idx + 1,
                            files.len()
                        ),
                    );
                    p.progress(
                        done_ops,
                        total_ops,
                        format!("Uploaded {image_type} [{play_loc}] {}/{}", idx + 1, files.len()),
                    );
                }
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
        if let Some(p) = progress {
            p.log(
                McpLogLevel::Warn,
                Some("gplay_delete_edit"),
                format!("Rolling back edit_id={edit_id} due to: {err}"),
            );
        }
        let _ = gplay.delete_edit(Some(&pkg), &edit_id).await;
        return Err(err);
    }

    if let Some(p) = progress {
        p.check_cancelled()?;
        p.progress(done_ops, total_ops, format!("Validating Play edit {edit_id}…"));
    }
    let validated = gplay.validate_edit(Some(&pkg), &edit_id).await?;
    done_ops += 1;
    if let Some(p) = progress {
        p.log(
            McpLogLevel::Rpc,
            Some("gplay_validate_edit"),
            format!("Validated edit_id={edit_id}"),
        );
    }
    let commit_result = if commit {
        if let Some(p) = progress {
            p.check_cancelled()?;
            p.progress(done_ops, total_ops, format!("Committing Play edit {edit_id}…"));
        }
        let res = gplay.commit_edit(Some(&pkg), &edit_id, None).await?;
        if let Some(p) = progress {
            p.log(
                McpLogLevel::Success,
                Some("gplay_commit_edit"),
                format!("Committed edit_id={edit_id}"),
            );
        }
        Some(res)
    } else {
        if let Some(p) = progress {
            p.log(
                McpLogLevel::Info,
                Some("gplay_validate_edit"),
                format!("Edit {edit_id} left uncommitted (safe default)"),
            );
        }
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
    sync_google_play_project_data(
        gplay,
        &project,
        project_path.parent(),
        &project_path.display().to_string(),
        package_name,
        export_dir,
        locales_filter,
        include_metadata,
        include_screenshots,
        include_feature_graphic,
        include_icon,
        ai_generated_state,
        replace_existing,
        commit,
        dry_run,
    )
    .await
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
pub async fn sync_app_store_project_data(
    asc: &AppStoreConnectClient,
    project: &ShipProject,
    assets_base_dir: Option<&Path>,
    project_label: &str,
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
    sync_app_store_project_data_with_progress(
        asc,
        project,
        assets_base_dir,
        project_label,
        app_id,
        app_info_id,
        version_id,
        export_dir,
        locales_filter,
        targets_filter,
        include_metadata,
        include_screenshots,
        replace_existing,
        dry_run,
        None,
    )
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn sync_app_store_project_data_with_progress(
    asc: &AppStoreConnectClient,
    project: &ShipProject,
    assets_base_dir: Option<&Path>,
    project_label: &str,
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
    progress: Option<&crate::pipeline::StepProgressHandle>,
) -> Result<Value> {
    use crate::pipeline::McpLogLevel;
    let (resolved_dir, is_temp) = if include_screenshots {
        ensure_fastlane_export_for_project(project, assets_base_dir, export_dir, "asc")?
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

    let total_files: usize = plan.values().map(Vec::len).sum();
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

    let effective_version_id: Option<&str> = version_id
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| {
            project
                .active_version_entry()
                .and_then(|v| v.apple_version_id.as_deref())
                .map(str::trim)
                .filter(|s| !s.is_empty())
        });

    if dry_run {
        if let Some(p) = progress {
            p.log(
                McpLogLevel::Info,
                Some("shipapp_sync_app_store_assets"),
                format!(
                    "Dry-run plan for app_id={}: {} metadata locale(s), {total_files} screenshot(s)",
                    app_id.unwrap_or("default"),
                    metadata_plan.len()
                ),
            );
        }
        if is_temp {
            let _ = fs::remove_dir_all(&resolved_dir);
        }
        return Ok(json!({
            "dry_run": true,
            "app_id": app_id,
            "app_info_id": app_info_id,
            "version_id": effective_version_id,
            "version_auto_resolve": effective_version_id.is_none(),
            "project_path": project_label,
            "planned_metadata": metadata_plan_json,
            "planned_uploads": plan_json,
            "total_files": total_files,
        }));
    }

    if let Some(p) = progress {
        p.check_cancelled()?;
        p.log(
            McpLogLevel::Rpc,
            Some("appstore_list_versions"),
            "Resolving editable App Store Connect version ID…",
        );
    }
    let vid_res = resolve_editable_version_id(asc, app_id, effective_version_id).await;
    let vid = match vid_res {
        Ok(v) => v,
        Err(e) => {
            if is_temp {
                let _ = fs::remove_dir_all(&resolved_dir);
            }
            return Err(e);
        }
    };
    if let Some(p) = progress {
        p.log(
            McpLogLevel::Success,
            Some("appstore_list_versions"),
            format!("Resolved version_id={vid}"),
        );
    }

    let total_ops = metadata_plan.len() + total_files + 1;
    let mut done_ops = 0usize;

    let mut metadata_updated = Vec::new();
    let mut app_info_updated = Vec::new();
    let mut warnings = Vec::new();
    let mut results = Vec::new();
    let sync_res: Result<()> = async {
        // Resolve/create version localization ID per apple_locale
        if let Some(p) = progress {
            p.check_cancelled()?;
            p.progress(done_ops, total_ops, "Listing App Store version localizations…");
        }
        let existing_locs = asc.list_version_localizations(&vid).await?;
        done_ops += 1;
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
        if let Some(p) = progress {
            p.log(
                McpLogLevel::Rpc,
                Some("appstore_list_version_localizations"),
                format!("Found {} existing localization(s) on version {vid}", loc_ids.len()),
            );
        }

        let has_app_info_target =
            app_id.map(str::trim).is_some_and(|s| !s.is_empty())
                || asc.default_app_id().is_some()
                || app_info_id.map(str::trim).is_some_and(|s| !s.is_empty());

        for (apple_loc, listing) in &metadata_plan {
            if let Some(p) = progress {
                p.check_cancelled()?;
                p.progress(
                    done_ops,
                    total_ops,
                    format!("Updating App Store metadata [{apple_loc}]…"),
                );
            }
            if listing.has_app_store_version() {
                let existing_id = loc_ids.get(apple_loc).map(String::as_str);
                let up = asc
                    .upsert_version_localization(
                        existing_id,
                        Some(&vid),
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
                if let Some(p) = progress {
                    p.log(
                        McpLogLevel::Rpc,
                        Some("appstore_upsert_version_localization"),
                        format!("Upserted version localization [{apple_loc}]"),
                    );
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
                    if let Some(p) = progress {
                        p.log(
                            McpLogLevel::Rpc,
                            Some("appstore_upsert_app_info_localization"),
                            format!("Upserted appInfo localization [{apple_loc}]"),
                        );
                    }
                    app_info_updated.push(json!({
                        "apple_locale": apple_loc,
                        "name_chars": listing.app_store_name.chars().count(),
                        "subtitle_chars": listing.app_store_subtitle.chars().count(),
                    }));
                } else {
                    let warn_msg = format!(
                        "Skipped appInfoLocalization (name/subtitle) for '{apple_loc}': provide app_id, app_info_id, or APPLE_ASC_APP_ID."
                    );
                    if let Some(p) = progress {
                        p.log(
                            McpLogLevel::Warn,
                            Some("appstore_upsert_app_info_localization"),
                            &warn_msg,
                        );
                    }
                    warnings.push(warn_msg);
                }
            }
            done_ops += 1;
            if let Some(p) = progress {
                p.progress(
                    done_ops,
                    total_ops,
                    format!("App Store metadata [{apple_loc}] updated"),
                );
            }
        }

        for ((apple_loc, display_type), files) in &plan {
            if let Some(p) = progress {
                p.check_cancelled()?;
            }
            let loc_id = if let Some(id) = loc_ids.get(apple_loc) {
                id.clone()
            } else {
                let created = asc
                    .upsert_version_localization(
                        None,
                        Some(&vid),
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
            if let Some(p) = progress {
                p.log(
                    McpLogLevel::Rpc,
                    Some("appstore_ensure_screenshot_set"),
                    format!("Screenshot set {set_id} ({display_type}, [{apple_loc}])"),
                );
            }
            if replace_existing {
                for sid in existing_shot_ids {
                    if let Some(p) = progress {
                        p.check_cancelled()?;
                    }
                    let _ = asc.delete_screenshot(&sid).await?;
                }
                if let Some(p) = progress {
                    p.log(
                        McpLogLevel::Rpc,
                        Some("appstore_delete_screenshot"),
                        format!("Cleared existing {display_type} screenshots [{apple_loc}]"),
                    );
                }
            }
            let mut uploaded_ids = Vec::new();
            for (idx, file) in files.iter().enumerate() {
                if let Some(p) = progress {
                    p.check_cancelled()?;
                    p.progress(
                        done_ops,
                        total_ops,
                        format!(
                            "Uploading {display_type} [{apple_loc}] {}/{}…",
                            idx + 1,
                            files.len()
                        ),
                    );
                }
                let up = asc
                    .upload_screenshot_to_set(&set_id, display_type, file)
                    .await?;
                done_ops += 1;
                if let Some(p) = progress {
                    p.log(
                        McpLogLevel::Rpc,
                        Some("appstore_upload_screenshot"),
                        format!(
                            "Uploaded {display_type} [{apple_loc}] {}/{}",
                            idx + 1,
                            files.len()
                        ),
                    );
                    p.progress(
                        done_ops,
                        total_ops,
                        format!(
                            "Uploaded {display_type} [{apple_loc}] {}/{}",
                            idx + 1,
                            files.len()
                        ),
                    );
                }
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
    sync_app_store_project_data(
        asc,
        &project,
        project_path.parent(),
        &project_path.display().to_string(),
        app_id,
        app_info_id,
        version_id,
        export_dir,
        locales_filter,
        targets_filter,
        include_metadata,
        include_screenshots,
        replace_existing,
        dry_run,
    )
    .await
}

#[derive(Debug, Clone)]
pub struct SyncBothStoresOptions {
    pub platforms: Vec<String>,
    pub locales: Option<Vec<String>>,
    pub package_name: Option<String>,
    pub app_id: Option<String>,
    pub app_info_id: Option<String>,
    pub version_id: Option<String>,
    pub targets: Option<Vec<String>>,
    pub include_metadata: bool,
    pub include_screenshots: bool,
    pub include_feature_graphic: bool,
    pub include_icon: bool,
    pub replace_existing: bool,
    pub commit_google_play: bool,
    pub dry_run: bool,
    pub skip_validation: bool,
}

impl Default for SyncBothStoresOptions {
    fn default() -> Self {
        Self {
            platforms: vec!["both".to_string()],
            locales: None,
            package_name: None,
            app_id: None,
            app_info_id: None,
            version_id: None,
            targets: None,
            include_metadata: true,
            include_screenshots: true,
            include_feature_graphic: true,
            include_icon: true,
            replace_existing: false,
            commit_google_play: false,
            dry_run: true,
            skip_validation: false,
        }
    }
}

fn platform_flags(platforms: &[String]) -> (bool, bool) {
    if platforms.is_empty() {
        return (true, true);
    }
    let want_play = platforms.iter().any(|p| {
        matches!(
            p.trim().to_ascii_lowercase().as_str(),
            "google_play" | "play" | "android" | "both" | "all"
        )
    });
    let want_asc = platforms.iter().any(|p| {
        matches!(
            p.trim().to_ascii_lowercase().as_str(),
            "app_store" | "apple" | "ios" | "both" | "all"
        )
    });
    (want_play, want_asc)
}

/// Exports Fastlane assets once and syncs metadata + images across both Google Play and App Store Connect.
pub async fn sync_both_stores_for_project(
    gplay: &GooglePlayClient,
    asc: &AppStoreConnectClient,
    project: &ShipProject,
    assets_base_dir: Option<&Path>,
    project_label: &str,
    opts: &SyncBothStoresOptions,
) -> Result<Value> {
    let (want_play, want_asc) = platform_flags(&opts.platforms);
    if !want_play && !want_asc {
        bail!("No valid target platforms specified (use google_play, app_store, or both)");
    }

    let report = validate_project(project, assets_base_dir);
    let validation_json = json!({
        "is_ready": report.is_ready(),
        "pass_count": report.pass_count(),
        "warning_count": report.warning_count(),
        "error_count": report.error_count(),
    });
    if !opts.dry_run && !opts.skip_validation && !report.is_ready() {
        let errs: Vec<String> = report
            .items
            .iter()
            .filter(|i| i.severity == ValidationSeverity::Error)
            .map(|i| format!("{}: {}", i.code, i.title(UiLang::En)))
            .collect();
        bail!(
            "Project validation failed before live store sync: {}",
            errs.join("; ")
        );
    }

    let needs_files =
        opts.include_screenshots || (want_play && (opts.include_feature_graphic || opts.include_icon));
    let (shared_export_dir, is_temp) = if needs_files {
        ensure_fastlane_export_for_project(project, assets_base_dir, None, "sync_both")?
    } else {
        (PathBuf::new(), false)
    };
    let shared_opt = needs_files.then_some(shared_export_dir.as_path());

    let selected_locales: Vec<String> = match &opts.locales {
        Some(list) if !list.is_empty() => list.clone(),
        _ => project.locales.iter().map(|l| l.code.clone()).collect(),
    };

    let mut all_succeeded = true;
    let gplay_json = if want_play {
        match sync_google_play_project_data(
            gplay,
            project,
            assets_base_dir,
            project_label,
            opts.package_name.as_deref(),
            shared_opt,
            Some(selected_locales.clone()),
            opts.include_metadata,
            opts.include_screenshots,
            opts.include_feature_graphic,
            opts.include_icon,
            None,
            opts.replace_existing,
            opts.commit_google_play,
            opts.dry_run,
        )
        .await
        {
            Ok(v) => Some(v),
            Err(e) => {
                all_succeeded = false;
                Some(json!({ "error": e.to_string() }))
            }
        }
    } else {
        None
    };

    let asc_json = if want_asc {
        match sync_app_store_project_data(
            asc,
            project,
            assets_base_dir,
            project_label,
            opts.app_id.as_deref(),
            opts.app_info_id.as_deref(),
            opts.version_id.as_deref(),
            shared_opt,
            Some(selected_locales.clone()),
            opts.targets.clone(),
            opts.include_metadata,
            opts.include_screenshots,
            opts.replace_existing,
            opts.dry_run,
        )
        .await
        {
            Ok(v) => Some(v),
            Err(e) => {
                all_succeeded = false;
                Some(json!({ "error": e.to_string() }))
            }
        }
    } else {
        None
    };

    if is_temp {
        let _ = fs::remove_dir_all(&shared_export_dir);
    }

    Ok(json!({
        "dry_run": opts.dry_run,
        "project": project_label,
        "platforms": opts.platforms,
        "locales": selected_locales,
        "validation": validation_json,
        "google_play": gplay_json,
        "app_store": asc_json,
        "all_succeeded": all_succeeded,
    }))
}

pub async fn sync_both_stores(
    gplay: &GooglePlayClient,
    asc: &AppStoreConnectClient,
    project_path: &Path,
    opts: &SyncBothStoresOptions,
) -> Result<Value> {
    let project = load_project(project_path)?;
    sync_both_stores_for_project(
        gplay,
        asc,
        &project,
        project_path.parent(),
        &project_path.display().to_string(),
        opts,
    )
    .await
}

#[derive(Debug, Clone)]
pub struct PullListingsResult {
    pub listings: BTreeMap<String, LocalizedStoreListing>,
    pub summary: Value,
}

/// Pulls existing localized store listings (titles, subtitles, descriptions, keywords, what's new)
/// from Google Play Console and/or Apple App Store Connect into ShipApp's unified format.
pub async fn pull_store_listings(
    gplay: &GooglePlayClient,
    asc: &AppStoreConnectClient,
    package_name: Option<&str>,
    app_id: Option<&str>,
    app_info_id: Option<&str>,
    version_id: Option<&str>,
    platforms: &[String],
) -> Result<PullListingsResult> {
    let (want_play, want_asc) = platform_flags(platforms);
    let mut listings: BTreeMap<String, LocalizedStoreListing> = BTreeMap::new();
    let mut play_locales = Vec::new();
    let mut apple_locales = Vec::new();
    let mut errors = Vec::new();
    let mut resolved_vid: Option<String> = None;

    if want_play {
        match gplay.list_listings(package_name, None, None).await {
            Ok(resp) => {
                if let Some(arr) = resp.get("listings").and_then(Value::as_array) {
                    for item in arr {
                        let Some(lang) = item.get("language").and_then(Value::as_str) else {
                            continue;
                        };
                        let entry = listings.entry(lang.to_string()).or_default();
                        if let Some(v) = item.get("title").and_then(Value::as_str) {
                            entry.play_title = v.to_string();
                        }
                        if let Some(v) = item.get("shortDescription").and_then(Value::as_str) {
                            entry.play_short_description = v.to_string();
                        }
                        if let Some(v) = item.get("fullDescription").and_then(Value::as_str) {
                            entry.play_full_description = v.to_string();
                        }
                        play_locales.push(lang.to_string());
                    }
                }
            }
            Err(e) => errors.push(format!("Google Play: {e}")),
        }
    }

    if want_asc {
        match asc.list_app_info_localizations(app_id, app_info_id).await {
            Ok(resp) => {
                if let Some(arr) = resp.get("data").and_then(Value::as_array) {
                    for item in arr {
                        let Some(attrs) = item.get("attributes") else {
                            continue;
                        };
                        let Some(loc) = attrs.get("locale").and_then(Value::as_str) else {
                            continue;
                        };
                        let entry = listings.entry(loc.to_string()).or_default();
                        if let Some(v) = attrs.get("name").and_then(Value::as_str) {
                            entry.app_store_name = v.to_string();
                        }
                        if let Some(v) = attrs.get("subtitle").and_then(Value::as_str) {
                            entry.app_store_subtitle = v.to_string();
                        }
                        if !apple_locales.contains(&loc.to_string()) {
                            apple_locales.push(loc.to_string());
                        }
                    }
                }
            }
            Err(e) => errors.push(format!("App Store appInfo: {e}")),
        }

        match resolve_editable_version_id(asc, app_id, version_id).await {
            Ok(vid) => {
                resolved_vid = Some(vid.clone());
                match asc.list_version_localizations(&vid).await {
                    Ok(resp) => {
                        if let Some(arr) = resp.get("data").and_then(Value::as_array) {
                            for item in arr {
                                let Some(attrs) = item.get("attributes") else {
                                    continue;
                                };
                                let Some(loc) = attrs.get("locale").and_then(Value::as_str) else {
                                    continue;
                                };
                                let entry = listings.entry(loc.to_string()).or_default();
                                if let Some(v) = attrs.get("description").and_then(Value::as_str) {
                                    entry.app_store_description = v.to_string();
                                }
                                if let Some(v) = attrs.get("keywords").and_then(Value::as_str) {
                                    entry.app_store_keywords = v.to_string();
                                }
                                if let Some(v) =
                                    attrs.get("promotionalText").and_then(Value::as_str)
                                {
                                    entry.app_store_promotional_text = v.to_string();
                                }
                                if let Some(v) = attrs.get("whatsNew").and_then(Value::as_str) {
                                    entry.app_store_whats_new = v.to_string();
                                }
                                if !apple_locales.contains(&loc.to_string()) {
                                    apple_locales.push(loc.to_string());
                                }
                            }
                        }
                    }
                    Err(e) => errors.push(format!("App Store versionLocalizations: {e}")),
                }
            }
            Err(e) => errors.push(format!("App Store version: {e}")),
        }
    }

    Ok(PullListingsResult {
        summary: json!({
            "google_play_locales": play_locales,
            "app_store_locales": apple_locales,
            "resolved_version_id": resolved_vid,
            "total_merged_locales": listings.len(),
            "errors": errors,
        }),
        listings,
    })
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


use crate::model::{CURRENT_SCHEMA_VERSION, LocaleEntry, ShipProject};
use anyhow::{Context, Result, bail};
use std::fs;
use std::path::{Path, PathBuf};

pub fn save_project(path: &Path, project: &ShipProject) -> Result<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).with_context(|| {
                format!("Failed to create project directory {}", parent.display())
            })?;
        }
    let mut synced = project.clone();
    synced.sync_active_to_versions();
    let json = serde_json::to_string_pretty(&synced).context("Failed to serialize project")?;
    fs::write(path, json)
        .with_context(|| format!("Failed to write project file {}", path.display()))?;
    Ok(())
}

pub fn load_project(path: &Path) -> Result<ShipProject> {
    let raw = fs::read_to_string(path)
        .with_context(|| format!("Failed to read project file {}", path.display()))?;
    let mut project: ShipProject = serde_json::from_str(&raw)
        .with_context(|| format!("Invalid project JSON in {}", path.display()))?;

    if project.schema_version > CURRENT_SCHEMA_VERSION {
        bail!(
            "Unsupported project schema version {} (max supported: {})",
            project.schema_version,
            CURRENT_SCHEMA_VERSION
        );
    }

    if project.locales.is_empty() {
        project.locales.push(LocaleEntry {
            code: "en-US".into(),
            name: "English (US)".into(),
        });
    }

    if !project.locales.iter().any(|l| l.code == project.active_locale) {
        project.active_locale = project.locales[0].code.clone();
    }

    if project.slides.is_empty() {
        let _ = project.add_slide();
    }

    project.ensure_active_version_entry();

    Ok(project)
}

pub fn resolve_asset_path(raw: &str, project_dir: Option<&Path>) -> PathBuf {
    let p = PathBuf::from(raw.trim());
    if p.is_absolute() {
        p
    } else if let Some(base) = project_dir {
        base.join(p)
    } else {
        p
    }
}

pub fn make_relative_if_possible(path: &Path, project_dir: Option<&Path>) -> String {
    if let Some(base) = project_dir
        && let Ok(rel) = path.strip_prefix(base) {
            return rel.to_string_lossy().to_string();
        }
    path.to_string_lossy().to_string()
}

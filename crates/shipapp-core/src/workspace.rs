use crate::i18n::UiLang;
use crate::model::{CURRENT_SCHEMA_VERSION, ReleaseStatus, ShipProject, now_unix_secs};
use crate::project_io::{load_project, save_project};
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static PROJECT_ID_SEQ: AtomicU64 = AtomicU64::new(1);

fn next_project_id() -> String {
    let ts = now_unix_secs();
    let seq = PROJECT_ID_SEQ.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    format!("proj_{ts}_{pid}_{seq}")
}

fn default_workspace_schema_version() -> u32 {
    CURRENT_SCHEMA_VERSION
}

fn default_accent_hex() -> String {
    "#7C3AED".to_string()
}

pub fn shipapp_config_dir() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("APPDATA").map(|p| PathBuf::from(p).join("ShipApp"))
    }
    #[cfg(not(target_os = "windows"))]
    {
        if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME")
            && !xdg.is_empty()
        {
            return Some(PathBuf::from(xdg).join("shipapp"));
        }
        std::env::var_os("HOME").map(|p| PathBuf::from(p).join(".config").join("shipapp"))
    }
}

pub fn workspace_registry_path() -> Option<PathBuf> {
    shipapp_config_dir().map(|d| d.join("projects_workspace.json"))
}

pub fn managed_projects_dir() -> Option<PathBuf> {
    shipapp_config_dir().map(|d| d.join("projects"))
}

fn normalize_path(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

fn slugify_name(raw: &str) -> String {
    let s: String = raw
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    let mut out = String::new();
    let mut prev_dash = false;
    for ch in s.chars() {
        if ch == '-' {
            if !prev_dash && !out.is_empty() {
                out.push('-');
            }
            prev_dash = true;
        } else {
            out.push(ch);
            prev_dash = false;
        }
    }
    let trimmed = out.trim_matches('-');
    if trimmed.is_empty() {
        "shipapp-project".to_string()
    } else {
        trimmed.to_string()
    }
}

fn unique_project_dir(root_dir: &Path, app_name: &str) -> PathBuf {
    let base = slugify_name(app_name);
    let candidate = root_dir.join(&base);
    if !candidate.exists() {
        return candidate;
    }
    for n in 2..=9999 {
        let next = root_dir.join(format!("{base}-{n}"));
        if !next.exists() {
            return next;
        }
    }
    root_dir.join(format!("{base}-{}", now_unix_secs()))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionBrief {
    pub version: String,
    #[serde(default)]
    pub build_number: String,
    #[serde(default)]
    pub status: ReleaseStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectRecord {
    pub id: String,
    pub app_name: String,
    #[serde(default)]
    pub bundle_id: String,
    pub path: PathBuf,
    #[serde(default)]
    pub active_version: String,
    #[serde(default)]
    pub active_build: String,
    #[serde(default)]
    pub version_count: usize,
    #[serde(default)]
    pub versions_summary: Vec<VersionBrief>,
    #[serde(default)]
    pub locale_count: usize,
    #[serde(default)]
    pub slide_count: usize,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default)]
    pub created_at: u64,
    #[serde(default)]
    pub last_opened_at: u64,
    #[serde(default = "default_accent_hex")]
    pub accent_hex: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectWorkspace {
    #[serde(default = "default_workspace_schema_version")]
    pub schema_version: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_active_project_id: Option<String>,
    #[serde(default)]
    pub projects: Vec<ProjectRecord>,
}

impl Default for ProjectWorkspace {
    fn default() -> Self {
        Self {
            schema_version: CURRENT_SCHEMA_VERSION,
            last_active_project_id: None,
            projects: Vec::new(),
        }
    }
}

pub fn load_workspace_from(path: &Path) -> ProjectWorkspace {
    let Ok(raw) = fs::read_to_string(path) else {
        return ProjectWorkspace::default();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

pub fn save_workspace_to(path: &Path, ws: &ProjectWorkspace) -> Result<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).with_context(|| {
            format!("Failed to create workspace directory {}", parent.display())
        })?;
    }
    let json = serde_json::to_string_pretty(ws).context("Failed to serialize workspace")?;
    fs::write(path, json)
        .with_context(|| format!("Failed to write workspace registry {}", path.display()))?;
    Ok(())
}

pub fn load_workspace() -> ProjectWorkspace {
    workspace_registry_path()
        .map(|p| load_workspace_from(&p))
        .unwrap_or_default()
}

pub fn save_workspace(ws: &ProjectWorkspace) -> Result<()> {
    let path = workspace_registry_path()
        .context("Could not determine config directory for projects_workspace.json")?;
    save_workspace_to(&path, ws)
}

impl ProjectWorkspace {
    pub fn sorted_projects(&self) -> Vec<&ProjectRecord> {
        let mut items: Vec<&ProjectRecord> = self.projects.iter().collect();
        items.sort_by(|a, b| {
            b.pinned
                .cmp(&a.pinned)
                .then_with(|| b.last_opened_at.cmp(&a.last_opened_at))
                .then_with(|| {
                    a.app_name
                        .to_ascii_lowercase()
                        .cmp(&b.app_name.to_ascii_lowercase())
                })
        });
        items
    }

    pub fn find_by_id(&self, id: &str) -> Option<&ProjectRecord> {
        self.projects.iter().find(|p| p.id == id)
    }

    pub fn find_by_path(&self, path: &Path) -> Option<&ProjectRecord> {
        let norm = normalize_path(path);
        self.projects.iter().find(|p| normalize_path(&p.path) == norm)
    }

    pub fn register_or_update_project(
        &mut self,
        path: &Path,
        project: &ShipProject,
    ) -> ProjectRecord {
        let norm = normalize_path(path);
        let now = now_unix_secs();
        let versions_summary: Vec<VersionBrief> = if project.versions.is_empty() {
            vec![VersionBrief {
                version: project.app_version.clone(),
                build_number: project.build_number.clone(),
                status: ReleaseStatus::Draft,
            }]
        } else {
            project
                .versions
                .iter()
                .map(|v| VersionBrief {
                    version: v.version.clone(),
                    build_number: v.build_number.clone(),
                    status: v.status,
                })
                .collect()
        };
        let version_count = versions_summary.len();
        let accent_hex = project.icon.monogram_accent.to_hex_rgb();

        if let Some(existing) = self
            .projects
            .iter_mut()
            .find(|p| normalize_path(&p.path) == norm)
        {
            existing.app_name = project.app_name.clone();
            existing.bundle_id = project.bundle_id.clone();
            existing.path = norm;
            existing.active_version = project.app_version.clone();
            existing.active_build = project.build_number.clone();
            existing.version_count = version_count;
            existing.versions_summary = versions_summary;
            existing.locale_count = project.locales.len();
            existing.slide_count = project.slides.len();
            existing.last_opened_at = now;
            existing.accent_hex = accent_hex;
            let cloned = existing.clone();
            self.last_active_project_id = Some(cloned.id.clone());
            return cloned;
        }

        let record = ProjectRecord {
            id: next_project_id(),
            app_name: project.app_name.clone(),
            bundle_id: project.bundle_id.clone(),
            path: norm,
            active_version: project.app_version.clone(),
            active_build: project.build_number.clone(),
            version_count,
            versions_summary,
            locale_count: project.locales.len(),
            slide_count: project.slides.len(),
            pinned: false,
            created_at: now,
            last_opened_at: now,
            accent_hex,
        };
        self.last_active_project_id = Some(record.id.clone());
        self.projects.push(record.clone());
        record
    }

    pub fn create_managed_project(
        &mut self,
        root_dir: &Path,
        app_name: &str,
        bundle_id: &str,
        version: &str,
        build_number: &str,
        primary_locale: &str,
    ) -> Result<(ProjectRecord, ShipProject)> {
        let name = app_name.trim();
        if name.is_empty() {
            bail!("App name cannot be empty");
        }
        let ver = if version.trim().is_empty() {
            "1.0.0"
        } else {
            version.trim()
        };
        let build = if build_number.trim().is_empty() {
            "1"
        } else {
            build_number.trim()
        };
        let loc = if primary_locale.trim().is_empty() {
            "en-US"
        } else {
            primary_locale.trim()
        };
        let bundle = if bundle_id.trim().is_empty() {
            format!("com.example.{}", slugify_name(name).replace('-', ""))
        } else {
            bundle_id.trim().to_string()
        };

        let mut project = ShipProject::demo_project_for_locale(loc);
        project.app_name = name.to_string();
        project.bundle_id = bundle;
        project.app_version = ver.to_string();
        project.build_number = build.to_string();
        project.versions.clear();
        project.ensure_active_version_entry();

        let dir = unique_project_dir(root_dir, name);
        fs::create_dir_all(&dir)
            .with_context(|| format!("Failed to create project directory {}", dir.display()))?;
        let file_path = dir.join("project.shipapp.json");
        save_project(&file_path, &project)?;
        let record = self.register_or_update_project(&file_path, &project);
        Ok((record, project))
    }

    pub fn duplicate_managed_project(
        &mut self,
        source_id: &str,
        root_dir: &Path,
        new_name: &str,
        new_bundle_id: &str,
    ) -> Result<(ProjectRecord, ShipProject)> {
        let source = self
            .find_by_id(source_id)
            .cloned()
            .with_context(|| format!("Project '{source_id}' not found in workspace"))?;
        let mut proj = load_project(&source.path)?;
        let name = if new_name.trim().is_empty() {
            format!("{} Copy", source.app_name)
        } else {
            new_name.trim().to_string()
        };
        proj.app_name = name.clone();
        if !new_bundle_id.trim().is_empty() {
            proj.bundle_id = new_bundle_id.trim().to_string();
        }
        proj.sync_active_to_versions();

        let dir = unique_project_dir(root_dir, &name);
        fs::create_dir_all(&dir)
            .with_context(|| format!("Failed to create duplicate project dir {}", dir.display()))?;
        let file_path = dir.join("project.shipapp.json");
        save_project(&file_path, &proj)?;
        let record = self.register_or_update_project(&file_path, &proj);
        Ok((record, proj))
    }

    pub fn toggle_pin(&mut self, id: &str) -> bool {
        if let Some(p) = self.projects.iter_mut().find(|p| p.id == id) {
            p.pinned = !p.pinned;
            return p.pinned;
        }
        false
    }

    pub fn remove_project(&mut self, id: &str, delete_files: bool) -> Result<()> {
        let Some(pos) = self.projects.iter().position(|p| p.id == id) else {
            bail!("Project '{id}' not found in workspace");
        };
        let removed = self.projects.remove(pos);
        if self.last_active_project_id.as_deref() == Some(id) {
            self.last_active_project_id = self.projects.first().map(|p| p.id.clone());
        }
        if delete_files && removed.path.exists() {
            let norm_file = normalize_path(&removed.path);
            let _ = fs::remove_file(&norm_file);
            if let (Some(parent), Some(managed_root)) =
                (norm_file.parent(), managed_projects_dir())
            {
                let norm_root = normalize_path(&managed_root);
                if parent.starts_with(&norm_root) && parent != norm_root {
                    let _ = fs::remove_dir_all(parent);
                }
            }
        }
        Ok(())
    }
}

pub fn release_status_label(status: ReleaseStatus, lang: UiLang) -> &'static str {
    status.label(lang)
}

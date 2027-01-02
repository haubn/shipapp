use crate::i18n::UiLang;
use crate::model::{
    CURRENT_SCHEMA_VERSION, ProjectInitTemplate, ProjectPlatformPreset, ReleaseStatus,
    ShipProject, now_unix_secs,
};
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

pub fn is_managed_path(path: &Path, managed_root: Option<&Path>) -> bool {
    let Some(root) = managed_root else {
        return false;
    };
    let norm_file = normalize_path(path);
    let norm_root = normalize_path(root);
    norm_file
        .parent()
        .is_some_and(|parent| parent.starts_with(&norm_root) && parent != norm_root)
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

pub fn suggest_bundle_id(app_name: &str) -> String {
    let compact: String = slugify_name(app_name).replace('-', "");
    if compact.is_empty() || compact == "shipappproject" {
        "com.example.myapp".to_string()
    } else {
        format!("com.example.{compact}")
    }
}

pub fn is_valid_bundle_id(raw: &str) -> bool {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.chars().any(char::is_whitespace) || !trimmed.contains('.') {
        return false;
    }
    trimmed.split('.').all(|seg| {
        !seg.is_empty()
            && seg
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    })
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

fn unique_project_file_in_dir(dir: &Path, app_name: &str) -> PathBuf {
    let base = slugify_name(app_name);
    let candidate = dir.join(format!("{base}.shipapp.json"));
    if !candidate.exists() {
        return candidate;
    }
    for n in 2..=9999 {
        let next = dir.join(format!("{base}-{n}.shipapp.json"));
        if !next.exists() {
            return next;
        }
    }
    dir.join(format!("{base}-{}.shipapp.json", now_unix_secs()))
}

fn copy_dir_siblings(src_dir: &Path, dst_dir: &Path, skip_root_files: &[&str]) -> Result<()> {
    for entry in fs::read_dir(src_dir)
        .with_context(|| format!("Failed to read directory {}", src_dir.display()))?
    {
        let entry = entry?;
        let file_name = entry.file_name();
        let name_str = file_name.to_string_lossy();
        if skip_root_files.iter().any(|skip| name_str == *skip) {
            continue;
        }
        let src_path = entry.path();
        let dst_path = dst_dir.join(&file_name);
        let file_type = entry.file_type()?;
        if file_type.is_dir() {
            fs::create_dir_all(&dst_path)?;
            copy_dir_siblings(&src_path, &dst_path, &[".git", "dist", "target"])?;
        } else if file_type.is_file() {
            fs::copy(&src_path, &dst_path).with_context(|| {
                format!(
                    "Failed to copy asset {} to {}",
                    src_path.display(),
                    dst_path.display()
                )
            })?;
        }
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjectSortOrder {
    #[default]
    PinnedFirst,
    Recent,
    NameAsc,
}

#[derive(Debug, Clone)]
pub struct CreateProjectOptions {
    pub app_name: String,
    pub bundle_id: String,
    pub version: String,
    pub build_number: String,
    pub primary_locale: String,
    pub platforms: ProjectPlatformPreset,
    pub init_template: ProjectInitTemplate,
    pub custom_dir: Option<PathBuf>,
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
    pub platforms: ProjectPlatformPreset,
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

impl ProjectRecord {
    pub fn is_file_present(&self) -> bool {
        self.path.is_file()
    }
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
        self.sorted_projects_by(ProjectSortOrder::PinnedFirst)
    }

    pub fn sorted_projects_by(&self, order: ProjectSortOrder) -> Vec<&ProjectRecord> {
        let mut items: Vec<&ProjectRecord> = self.projects.iter().collect();
        items.sort_by(|a, b| match order {
            ProjectSortOrder::PinnedFirst => b
                .pinned
                .cmp(&a.pinned)
                .then_with(|| b.last_opened_at.cmp(&a.last_opened_at))
                .then_with(|| {
                    a.app_name
                        .to_ascii_lowercase()
                        .cmp(&b.app_name.to_ascii_lowercase())
                }),
            ProjectSortOrder::Recent => b
                .last_opened_at
                .cmp(&a.last_opened_at)
                .then_with(|| b.pinned.cmp(&a.pinned))
                .then_with(|| {
                    a.app_name
                        .to_ascii_lowercase()
                        .cmp(&b.app_name.to_ascii_lowercase())
                }),
            ProjectSortOrder::NameAsc => a
                .app_name
                .to_ascii_lowercase()
                .cmp(&b.app_name.to_ascii_lowercase())
                .then_with(|| b.last_opened_at.cmp(&a.last_opened_at)),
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
            existing.platforms = project.target_platforms;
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
            platforms: project.target_platforms,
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

    pub fn create_project_with_options(
        &mut self,
        root_dir: &Path,
        opts: &CreateProjectOptions,
    ) -> Result<(ProjectRecord, ShipProject)> {
        let name = opts.app_name.trim();
        if name.is_empty() {
            bail!("App name cannot be empty");
        }
        let ver = if opts.version.trim().is_empty() {
            "1.0.0"
        } else {
            opts.version.trim()
        };
        let build = if opts.build_number.trim().is_empty() {
            "1"
        } else {
            opts.build_number.trim()
        };
        let loc = if opts.primary_locale.trim().is_empty() {
            "en-US"
        } else {
            opts.primary_locale.trim()
        };
        let bundle = if opts.bundle_id.trim().is_empty() {
            suggest_bundle_id(name)
        } else {
            opts.bundle_id.trim().to_string()
        };

        let project = ShipProject::new_configured(
            name,
            &bundle,
            ver,
            build,
            loc,
            opts.platforms,
            opts.init_template,
        );

        let file_path = if let Some(ref target) = opts.custom_dir {
            if target
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("json"))
            {
                if let Some(parent) = target.parent()
                    && !parent.as_os_str().is_empty()
                {
                    fs::create_dir_all(parent).with_context(|| {
                        format!("Failed to create project directory {}", parent.display())
                    })?;
                }
                target.clone()
            } else {
                fs::create_dir_all(target).with_context(|| {
                    format!("Failed to create project directory {}", target.display())
                })?;
                unique_project_file_in_dir(target, name)
            }
        } else {
            let dir = unique_project_dir(root_dir, name);
            fs::create_dir_all(&dir)
                .with_context(|| format!("Failed to create project directory {}", dir.display()))?;
            dir.join("project.shipapp.json")
        };

        save_project(&file_path, &project)?;
        let record = self.register_or_update_project(&file_path, &project);
        Ok((record, project))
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
        self.create_project_with_options(
            root_dir,
            &CreateProjectOptions {
                app_name: app_name.to_string(),
                bundle_id: bundle_id.to_string(),
                version: version.to_string(),
                build_number: build_number.to_string(),
                primary_locale: primary_locale.to_string(),
                platforms: ProjectPlatformPreset::Both,
                init_template: ProjectInitTemplate::StarterCopy,
                custom_dir: None,
            },
        )
    }

    pub fn save_scratch_project_to_workspace(
        &mut self,
        root_dir: &Path,
        project: &ShipProject,
    ) -> Result<ProjectRecord> {
        let dir = unique_project_dir(root_dir, &project.app_name);
        fs::create_dir_all(&dir)
            .with_context(|| format!("Failed to create project directory {}", dir.display()))?;
        let file_path = dir.join("project.shipapp.json");
        save_project(&file_path, project)?;
        Ok(self.register_or_update_project(&file_path, project))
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

        // Copy sibling managed assets only when the source lives inside managed root_dir.
        if is_managed_path(&source.path, Some(root_dir))
            && let Some(src_parent) = source.path.parent()
        {
            copy_dir_siblings(
                src_parent,
                &dir,
                &["project.shipapp.json", ".git", "dist", "target"],
            )?;
        }

        let file_path = dir.join("project.shipapp.json");
        save_project(&file_path, &proj)?;
        let record = self.register_or_update_project(&file_path, &proj);
        Ok((record, proj))
    }

    pub fn relink_project_path(
        &mut self,
        id: &str,
        new_path: &Path,
    ) -> Result<(ProjectRecord, ShipProject)> {
        if !self.projects.iter().any(|p| p.id == id) {
            bail!("Project '{id}' not found in workspace");
        }
        let proj = load_project(new_path)?;
        let norm = normalize_path(new_path);
        let now = now_unix_secs();

        // Remove any other duplicate entry pointing to the same normalized file path.
        self.projects
            .retain(|p| p.id == id || normalize_path(&p.path) != norm);

        let versions_summary: Vec<VersionBrief> = if proj.versions.is_empty() {
            vec![VersionBrief {
                version: proj.app_version.clone(),
                build_number: proj.build_number.clone(),
                status: ReleaseStatus::Draft,
            }]
        } else {
            proj.versions
                .iter()
                .map(|v| VersionBrief {
                    version: v.version.clone(),
                    build_number: v.build_number.clone(),
                    status: v.status,
                })
                .collect()
        };

        let existing = self
            .projects
            .iter_mut()
            .find(|p| p.id == id)
            .with_context(|| format!("Project '{id}' not found in workspace"))?;
        existing.app_name = proj.app_name.clone();
        existing.bundle_id = proj.bundle_id.clone();
        existing.path = norm;
        existing.platforms = proj.target_platforms;
        existing.active_version = proj.app_version.clone();
        existing.active_build = proj.build_number.clone();
        existing.version_count = versions_summary.len();
        existing.versions_summary = versions_summary;
        existing.locale_count = proj.locales.len();
        existing.slide_count = proj.slides.len();
        existing.last_opened_at = now;
        existing.accent_hex = proj.icon.monogram_accent.to_hex_rgb();
        let updated = existing.clone();
        self.last_active_project_id = Some(updated.id.clone());
        Ok((updated, proj))
    }

    pub fn prune_missing_projects(&mut self) -> usize {
        let before = self.projects.len();
        self.projects.retain(|p| p.path.is_file());
        let removed = before.saturating_sub(self.projects.len());
        if let Some(ref last_id) = self.last_active_project_id
            && !self.projects.iter().any(|p| p.id == *last_id)
        {
            self.last_active_project_id = self.projects.first().map(|p| p.id.clone());
        }
        removed
    }

    pub fn toggle_pin(&mut self, id: &str) -> bool {
        if let Some(p) = self.projects.iter_mut().find(|p| p.id == id) {
            p.pinned = !p.pinned;
            return p.pinned;
        }
        false
    }

    pub fn remove_project_in_root(
        &mut self,
        id: &str,
        delete_files: bool,
        managed_root: Option<&Path>,
    ) -> Result<ProjectRecord> {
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
            if let (Some(parent), Some(root)) = (norm_file.parent(), managed_root) {
                let norm_root = normalize_path(root);
                if parent.starts_with(&norm_root) && parent != norm_root {
                    let _ = fs::remove_dir_all(parent);
                }
            }
        }
        Ok(removed)
    }

    pub fn remove_project(&mut self, id: &str, delete_files: bool) -> Result<()> {
        self.remove_project_in_root(id, delete_files, managed_projects_dir().as_deref())
            .map(|_| ())
    }
}

pub fn release_status_label(status: ReleaseStatus, lang: UiLang) -> &'static str {
    status.label(lang)
}

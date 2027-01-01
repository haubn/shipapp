pub mod exporter;
pub mod i18n;
mod i18n_catalog;
pub mod model;
pub mod project_io;
pub mod render;
pub mod specs;
pub mod templates;
pub mod validator;
pub mod workspace;

pub use exporter::{ExportProgress, ExportSummary, estimate_export_count, export_project};
pub use i18n::{
    TextKey, UiLang, format_export_complete, load_ui_lang, save_ui_lang, tr, ui_prefs_path,
};
pub use model::*;
pub use project_io::{load_project, make_relative_if_possible, resolve_asset_path, save_project};
pub use render::{RenderEngine, icon::IconMask, pixmap_to_bgra8, pixmap_to_rgb8, pixmap_to_rgba8};
pub use specs::*;
pub use templates::{
    COLOR_SWATCHES, DesignTemplate, TemplateCategory, built_in_templates, load_user_templates,
    merge_custom_templates, next_overlay_id, save_user_templates, template_ids,
    user_templates_path,
};
pub use validator::{
    ValidationItem, ValidationReport, ValidationSeverity, validate_exported_file, validate_project,
};
pub use workspace::*;

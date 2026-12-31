pub mod exporter;
pub mod i18n;
pub mod model;
pub mod project_io;
pub mod render;
pub mod specs;
pub mod templates;
pub mod validator;

pub use exporter::{ExportProgress, ExportSummary, estimate_export_count, export_project};
pub use i18n::{TextKey, UiLang, tr};
pub use model::*;
pub use project_io::{load_project, make_relative_if_possible, resolve_asset_path, save_project};
pub use render::{RenderEngine, icon::IconMask, pixmap_to_bgra8, pixmap_to_rgb8, pixmap_to_rgba8};
pub use specs::*;
pub use templates::{COLOR_SWATCHES, DesignTemplate, TemplateId, built_in_templates};
pub use validator::{ValidationItem, ValidationReport, ValidationSeverity, validate_exported_file, validate_project};

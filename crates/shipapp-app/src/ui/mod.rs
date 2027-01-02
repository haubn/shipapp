use gpui_kit::component::color_picker::{ColorPickerEvent, ColorPickerState};
use gpui_kit::component::input::{InputEvent, InputState, TextareaState};
use gpui_kit::component::notification::Notification;
use gpui_kit::component::slider::{SliderEvent, SliderState};
use gpui_kit::component::{ActiveTheme, Theme, ThemeMode, WindowExt};
use gpui_kit::{
    App, AppContext, Bounds, Context, DragMoveEvent, Entity, ExternalPaths, FocusHandle, Focusable,
    InteractiveElement, IntoElement, ObjectFit, ParentElement, PathPromptOptions, Pixels, Render,
    RenderImage, Styled, StyledImage, Subscription, Window, div, px,
};
use shipapp_core::{
    BackgroundStyle, DesignTemplate, DeviceTarget, ExportProgress, ExportSummary, HexColor,
    IconMask, OverlayContent, RenderEngine, ShipProject, TemplateCategory, UiLang,
    ValidationReport, built_in_templates, export_project, find_store_locale,
    format_export_complete, load_project, load_ui_lang, load_user_templates,
    make_relative_if_possible, merge_custom_templates, save_project, save_ui_lang,
    save_user_templates, validate_project,
};
use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::actions::{
    AddSlideAction, DuplicateSlideAction, ExportAction, NewAction, NextSlideAction, OpenAction,
    PrevSlideAction, RedoAction, SaveAction, SaveAsAction, TabAiStudioAction, TabAppIconAction,
    TabExportAction, TabFeatureGraphicAction, TabMcpAction, TabProjectsAction,
    TabScreenshotsAction, ToggleLangAction, ToggleStorefrontAction, ToggleThemeAction, UndoAction,
    ZoomInAction, ZoomOutAction, ZoomResetAction,
};
use crate::history::UndoHistory;
use crate::preview::pixmap_to_render_image;
use crate::ui::drag::{CanvasDragTarget, DraggedCanvasTarget, OverlayPreset, snap_axis};
use crate::ui::helpers::{hex_to_hsla, hsla_to_hex};
use shipapp_ai::{
    AccountTier, AiClient, AiConfig, AiProviderKind, GatewayHandle, ImageTargetKind,
    RoutingStrategy,
};

pub mod ai_view;
pub mod drag;
pub mod export_view;
pub mod feature_graphic_view;
pub mod header;
pub mod helpers;
pub mod icon_view;
pub mod layers_inspector;
pub mod mcp_view;
pub mod projects_view;
pub mod publish_view;
pub mod screenshots_view;
pub mod status_bar;
pub mod templates_gallery;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveTab {
    Projects,
    Screenshots,
    FeatureGraphic,
    AppIcon,
    Export,
    AiStudio,
    McpConfig,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AiSubTab {
    #[default]
    Workflows,
    Router,
    Quotas,
    Gateway,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum McpCredScope {
    #[default]
    Project,
    Global,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ExportSubTab {
    #[default]
    ExportAndValidate,
    PublishMcp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum McpLogFilter {
    #[default]
    All,
    StepsAndRpc,
    ErrorsAndWarnings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum McpSyncPlatform {
    #[default]
    Both,
    GooglePlay,
    AppStore,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ProjectDetailTab {
    #[default]
    Overview,
    Versions,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProjectModalMode {
    CreateProject,
    DuplicateProject {
        source_id: String,
        source_name: String,
    },
    ConfirmDeleteProject {
        id: String,
        app_name: String,
        is_managed: bool,
        has_mcp_vault: bool,
    },
    ConfirmDeleteVersion {
        version: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeftRailTab {
    Slides,
    Templates,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenshotInspectorTab {
    Content,
    Design,
    Layers,
    Device,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FgInspectorTab {
    Content,
    Design,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StageMode {
    Editor,
    StorefrontAppStore,
    StorefrontGooglePlay,
    TemplateGallery,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValidationFilter {
    All,
    IssuesOnly,
    PassedOnly,
}

#[derive(Default)]
pub struct IconPreviews {
    pub ios_squircle: Option<Arc<RenderImage>>,
    pub raw_square: Option<Arc<RenderImage>>,
    pub play_rounded: Option<Arc<RenderImage>>,
    pub play_circle: Option<Arc<RenderImage>>,
    pub adaptive_fg: Option<Arc<RenderImage>>,
}

pub struct ShipAppView {
    pub focus_handle: FocusHandle,
    pub project: ShipProject,
    pub project_path: Option<PathBuf>,
    pub dirty: bool,
    pub ui_lang: UiLang,
    pub dark_mode: bool,

    // Studio UI state
    pub active_tab: ActiveTab,
    pub left_rail_tab: LeftRailTab,
    pub screenshot_inspector_tab: ScreenshotInspectorTab,
    pub fg_inspector_tab: FgInspectorTab,
    pub stage_mode: StageMode,
    pub canvas_zoom: Option<f32>,
    pub validation_filter: ValidationFilter,
    pub selected_slide: usize,
    pub preview_target: DeviceTarget,

    // 100+ Template catalog & custom template library
    pub built_in_templates: Vec<DesignTemplate>,
    pub user_templates: Vec<DesignTemplate>,
    pub template_category_filter: Option<TemplateCategory>,
    pub template_tone_filter: Option<bool>,
    pub template_search_query: String,

    // Interactive drag-and-drop & overlay layer state
    pub selected_overlay: Option<usize>,
    pub canvas_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    pub active_drag_target: Option<CanvasDragTarget>,
    pub drag_undo_recorded: bool,
    pub drag_start_pointer: Option<(f32, f32)>,
    pub snap_guide_x: Option<f32>,
    pub snap_guide_y: Option<f32>,
    pub show_canvas_handles: bool,
    pub drag_render_gen: u64,

    // Undo / Redo history
    pub history: UndoHistory,

    // Background rendering engine & cached images
    pub engine: Arc<Mutex<RenderEngine>>,
    pub main_preview: Option<Arc<RenderImage>>,
    pub slide_thumbs: Vec<Option<Arc<RenderImage>>>,
    pub storefront_thumbs: Vec<Option<Arc<RenderImage>>>,
    pub feature_graphic_preview: Option<Arc<RenderImage>>,
    pub icon_previews: IconPreviews,
    pub brand_logo: Option<Arc<RenderImage>>,
    pub preview_gen: u64,
    pub is_rendering: bool,

    // Validation & Export
    pub validation: ValidationReport,
    pub is_exporting: bool,
    pub export_progress: Option<ExportProgress>,
    pub export_progress_shared: Arc<Mutex<Option<ExportProgress>>>,
    pub last_export_summary: Option<ExportSummary>,
    pub export_error: Option<String>,

    // AI Studio state
    pub ai_config: AiConfig,
    pub ai_busy: bool,
    pub ai_busy_label: String,
    pub ai_status_message: Option<String>,
    pub ai_error: Option<String>,
    pub ai_last_output: Option<String>,
    pub ai_tone: String,
    pub ai_design_tone_pref: Option<bool>,
    pub ai_image_target: usize,
    pub ai_translate_pack: usize,
    pub ai_pack_with_images: bool,
    pub ai_image_locale_only: bool,
    pub ai_sub_tab: AiSubTab,
    pub ai_selected_account_idx: Option<usize>,
    pub ai_acct_provider: AiProviderKind,
    pub ai_acct_tier: AccountTier,
    pub ai_acct_enforce_quota: bool,
    pub ai_selected_combo_idx: Option<usize>,
    pub ai_combo_strategy: RoutingStrategy,
    pub ai_combo_free_first: bool,
    pub ai_combo_max_failover: usize,
    pub ai_combo_selected_accounts: Vec<String>,
    pub ai_gateway_handle: Option<GatewayHandle>,
    pub ai_gateway_error: Option<String>,
    pub ai_last_route_info: Option<String>,

    // MCP & Encrypted Vault state
    pub mcp_profile: shipapp_mcp::McpProfileConfig,
    pub mcp_vault_status: shipapp_mcp::VaultStatusKind,
    pub mcp_vault_passphrase: Option<String>,
    pub mcp_vault_path: Option<PathBuf>,
    pub mcp_auth_snapshot: serde_json::Value,
    pub mcp_status_message: Option<String>,
    pub mcp_error: Option<String>,
    pub mcp_selected_client: shipapp_mcp::McpClientKind,
    pub mcp_snippet_use_vault: bool,
    pub mcp_encrypt_source_path: Option<PathBuf>,
    pub mcp_binary_cmd: String,
    pub mcp_binary_args: Vec<String>,
    pub mcp_cred_scope: McpCredScope,
    pub mcp_project_profile: shipapp_mcp::McpProfileConfig,
    pub mcp_project_vault_status: shipapp_mcp::VaultStatusKind,
    pub mcp_project_vault_path: Option<PathBuf>,
    pub mcp_project_passphrases: std::collections::HashMap<String, String>,
    pub mcp_has_project_vault: bool,
    pub export_sub_tab: ExportSubTab,
    pub mcp_process: shipapp_mcp::McpProcessSnapshot,
    pub mcp_process_shared: Arc<Mutex<shipapp_mcp::McpProcessTracker>>,
    pub mcp_process_cancel: Arc<std::sync::atomic::AtomicBool>,
    pub mcp_process_run_seq: u64,
    pub mcp_log_filter: McpLogFilter,
    pub mcp_publish_show_listings: bool,
    pub mcp_sync_platform: McpSyncPlatform,
    pub mcp_sync_all_locales: bool,
    pub mcp_sync_include_metadata: bool,
    pub mcp_sync_include_screenshots: bool,
    pub mcp_sync_include_feature_graphic: bool,
    pub mcp_sync_include_icon: bool,
    pub mcp_sync_replace_existing: bool,
    pub mcp_sync_commit_play: bool,
    pub mcp_sync_busy: bool,
    pub mcp_sync_busy_label: String,
    pub mcp_sync_last_report: Option<String>,
    pub mcp_apple_versions: Vec<shipapp_mcp::AppStoreVersionSummary>,

    // Multi-project workspace & per-app version state
    pub workspace: shipapp_core::ProjectWorkspace,
    pub project_search_query: String,
    pub project_detail_tab: ProjectDetailTab,
    pub project_sort_order: shipapp_core::ProjectSortOrder,
    pub project_modal: Option<ProjectModalMode>,
    pub proj_new_locale: String,
    pub proj_new_platforms: shipapp_core::ProjectPlatformPreset,
    pub proj_new_template: shipapp_core::ProjectInitTemplate,
    pub proj_new_custom_dir: Option<PathBuf>,
    pub proj_new_open_after_create: bool,
    pub proj_new_show_all_locales: bool,
    pub proj_delete_files_on_disk: bool,
    pub proj_delete_mcp_vault: bool,
    pub ver_clone_source: Option<String>,
    pub ver_show_create_panel: bool,
    pub ver_editing_version: Option<String>,
    pub project_mgr_status: Option<String>,
    pub project_mgr_error: Option<String>,

    // Guard against recursive programmatic updates
    pub syncing_inputs: bool,
    _subscriptions: Vec<Subscription>,

    // Text inputs (single-line) & textareas (multi-line)
    pub app_name_input: Entity<InputState>,
    pub bundle_id_input: Entity<InputState>,
    pub slide_badge_input: Entity<InputState>,
    pub slide_headline_input: Entity<TextareaState>,
    pub slide_subtitle_input: Entity<TextareaState>,
    pub fg_badge_input: Entity<InputState>,
    pub fg_headline_input: Entity<TextareaState>,
    pub fg_tagline_input: Entity<TextareaState>,
    pub new_locale_input: Entity<InputState>,
    pub output_dir_input: Entity<InputState>,
    pub template_search_input: Entity<InputState>,
    pub custom_template_name_input: Entity<InputState>,
    pub overlay_text_input: Entity<InputState>,
    pub overlay_subtext_input: Entity<InputState>,
    pub ai_api_key_input: Entity<InputState>,
    pub ai_base_url_input: Entity<InputState>,
    pub ai_model_input: Entity<InputState>,
    pub ai_image_api_key_input: Entity<InputState>,
    pub ai_image_model_input: Entity<InputState>,
    pub ai_app_desc_input: Entity<TextareaState>,
    pub ai_image_prompt_input: Entity<TextareaState>,
    pub ai_acct_label_input: Entity<InputState>,
    pub ai_acct_key_input: Entity<InputState>,
    pub ai_acct_base_url_input: Entity<InputState>,
    pub ai_acct_model_input: Entity<InputState>,
    pub ai_acct_image_model_input: Entity<InputState>,
    pub ai_acct_proxy_input: Entity<InputState>,
    pub ai_acct_rpm_input: Entity<InputState>,
    pub ai_acct_rpd_input: Entity<InputState>,
    pub ai_acct_monthly_req_input: Entity<InputState>,
    pub ai_acct_tpm_input: Entity<InputState>,
    pub ai_acct_tpd_input: Entity<InputState>,
    pub ai_acct_monthly_tok_input: Entity<InputState>,
    pub ai_acct_daily_budget_input: Entity<InputState>,
    pub ai_acct_monthly_budget_input: Entity<InputState>,
    pub ai_acct_price_in_input: Entity<InputState>,
    pub ai_acct_price_out_input: Entity<InputState>,
    pub ai_acct_price_img_input: Entity<InputState>,
    pub ai_acct_warn_pct_input: Entity<InputState>,
    pub ai_acct_cooldown_input: Entity<InputState>,
    pub ai_acct_priority_input: Entity<InputState>,
    pub ai_acct_weight_input: Entity<InputState>,
    pub ai_proxy_pool_input: Entity<TextareaState>,
    pub ai_combo_id_input: Entity<InputState>,
    pub ai_combo_name_input: Entity<InputState>,
    pub ai_gw_port_input: Entity<InputState>,
    pub ai_gw_key_input: Entity<InputState>,
    pub mcp_vault_pass_input: Entity<InputState>,
    pub mcp_vault_pass_confirm_input: Entity<InputState>,
    pub mcp_file_pass_input: Entity<InputState>,
    pub mcp_quick_unlock_input: Entity<InputState>,
    pub mcp_gp_pkg_input: Entity<InputState>,
    pub mcp_gp_sa_path_input: Entity<InputState>,
    pub mcp_gp_base_url_input: Entity<InputState>,
    pub mcp_apple_issuer_input: Entity<InputState>,
    pub mcp_apple_key_id_input: Entity<InputState>,
    pub mcp_apple_key_path_input: Entity<InputState>,
    pub mcp_apple_app_id_input: Entity<InputState>,
    pub mcp_apple_base_url_input: Entity<InputState>,
    pub mcp_binary_path_input: Entity<InputState>,
    pub mcp_sync_version_id_input: Entity<InputState>,
    pub mcp_play_title_input: Entity<InputState>,
    pub mcp_play_short_desc_input: Entity<InputState>,
    pub mcp_play_full_desc_input: Entity<TextareaState>,
    pub mcp_apple_name_input: Entity<InputState>,
    pub mcp_apple_subtitle_input: Entity<InputState>,
    pub mcp_apple_keywords_input: Entity<InputState>,
    pub mcp_apple_promo_input: Entity<InputState>,
    pub mcp_apple_desc_input: Entity<TextareaState>,
    pub mcp_apple_whats_new_input: Entity<TextareaState>,
    pub proj_search_input: Entity<InputState>,
    pub proj_new_name_input: Entity<InputState>,
    pub proj_new_bundle_input: Entity<InputState>,
    pub proj_new_ver_input: Entity<InputState>,
    pub proj_new_build_input: Entity<InputState>,
    pub proj_dup_name_input: Entity<InputState>,
    pub proj_dup_bundle_input: Entity<InputState>,
    pub ver_new_name_input: Entity<InputState>,
    pub ver_new_build_input: Entity<InputState>,
    pub ver_new_notes_input: Entity<TextareaState>,
    pub ver_edit_name_input: Entity<InputState>,
    pub ver_edit_build_input: Entity<InputState>,
    pub ver_edit_apple_id_input: Entity<InputState>,
    pub ver_edit_play_track_input: Entity<InputState>,
    pub ver_edit_notes_input: Entity<TextareaState>,

    // Color pickers
    pub slide_bg_primary_picker: Entity<ColorPickerState>,
    pub slide_bg_secondary_picker: Entity<ColorPickerState>,
    pub slide_bg_tertiary_picker: Entity<ColorPickerState>,
    pub slide_headline_color_picker: Entity<ColorPickerState>,
    pub slide_subtitle_color_picker: Entity<ColorPickerState>,
    pub slide_badge_bg_picker: Entity<ColorPickerState>,
    pub fg_bg_primary_picker: Entity<ColorPickerState>,
    pub fg_bg_secondary_picker: Entity<ColorPickerState>,
    pub fg_headline_color_picker: Entity<ColorPickerState>,
    pub fg_tagline_color_picker: Entity<ColorPickerState>,
    pub icon_bg_picker: Entity<ColorPickerState>,
    pub icon_accent_picker: Entity<ColorPickerState>,
    pub overlay_bg_picker: Entity<ColorPickerState>,
    pub overlay_text_picker: Entity<ColorPickerState>,

    // Sliders
    pub device_scale_slider: Entity<SliderState>,
    pub device_offset_x_slider: Entity<SliderState>,
    pub device_offset_y_slider: Entity<SliderState>,
    pub headline_scale_slider: Entity<SliderState>,
    pub gradient_angle_slider: Entity<SliderState>,
    pub icon_padding_slider: Entity<SliderState>,
    pub overlay_width_slider: Entity<SliderState>,
    pub overlay_opacity_slider: Entity<SliderState>,
    pub overlay_rotation_slider: Entity<SliderState>,
}

impl Focusable for ShipAppView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl ShipAppView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let workspace = shipapp_core::load_workspace();
        let (project, initial_project_path) = if let Some(loc) = std::env::var("SHIPAPP_STORE_LOCALE")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
        {
            (ShipProject::demo_project_for_locale(&loc), None)
        } else if let Some(last_id) = workspace.last_active_project_id.as_deref()
            && let Some(rec) = workspace.find_by_id(last_id)
            && rec.path.is_file()
            && let Ok(loaded) = load_project(&rec.path)
        {
            (loaded, Some(rec.path.clone()))
        } else {
            (ShipProject::demo_project(), None)
        };
        let validation = validate_project(&project, initial_project_path.as_deref().and_then(|p| p.parent()));
        let engine = Arc::new(Mutex::new(RenderEngine::new()));
        let focus_handle = cx.focus_handle();
        let initial_lang = std::env::var("SHIPAPP_UI_LANG")
            .ok()
            .and_then(|v| UiLang::from_code(&v))
            .unwrap_or_else(load_ui_lang);

        let mk_input = |window: &mut Window, cx: &mut Context<Self>, placeholder: &str| {
            let ph = placeholder.to_string();
            cx.new(|cx| InputState::new(window, cx).placeholder(ph))
        };
        let mk_textarea = |window: &mut Window, cx: &mut Context<Self>, placeholder: &str, rows: usize| {
            let ph = placeholder.to_string();
            cx.new(|cx| TextareaState::new(window, cx).rows(rows).placeholder(ph))
        };
        let mk_color = |window: &mut Window, cx: &mut Context<Self>, col: HexColor| {
            cx.new(|cx| ColorPickerState::new(window, cx).default_value(hex_to_hsla(col)))
        };

        let app_name_input = mk_input(window, cx, "ShipApp");
        let bundle_id_input = mk_input(window, cx, "com.example.app");
        let slide_badge_input = mk_input(
            window,
            cx,
            initial_lang.pick("RA MẮT 2026", "NEW IN 2026"),
        );
        let slide_headline_input = mk_textarea(
            window,
            cx,
            initial_lang.pick("Tiêu đề nổi bật…", "Catchy headline…"),
            2,
        );
        let slide_subtitle_input = mk_textarea(
            window,
            cx,
            initial_lang.pick("Mô tả ngắn gọn tính năng…", "Short feature description…"),
            2,
        );
        let fg_badge_input = mk_input(
            window,
            cx,
            initial_lang.pick("NĂNG SUẤT", "PRODUCTIVITY"),
        );
        let fg_headline_input = mk_textarea(
            window,
            cx,
            initial_lang.pick("Tiêu đề banner…", "Banner headline…"),
            2,
        );
        let fg_tagline_input = mk_textarea(
            window,
            cx,
            initial_lang.pick("Thông điệp ngắn…", "Short tagline…"),
            2,
        );
        let new_locale_input = mk_input(window, cx, "pt-BR, th, id…");
        let output_dir_input = mk_input(window, cx, "./dist/store_assets");
        let template_search_input = mk_input(
            window,
            cx,
            initial_lang.pick(
                "Tìm mẫu (vd: fintech, tím, sáng)…",
                "Search templates (e.g. fintech, dark, light)…",
            ),
        );
        let custom_template_name_input = mk_input(
            window,
            cx,
            initial_lang.pick("Tên mẫu của bạn…", "Your preset name…"),
        );
        let overlay_text_input = mk_input(
            window,
            cx,
            initial_lang.pick("Nội dung nhãn / giá trị…", "Badge text / value…"),
        );
        let overlay_subtext_input = mk_input(
            window,
            cx,
            initial_lang.pick("Nhãn phụ…", "Sub-label…"),
        );
        let ai_config = AiConfig::load();
        let ai_api_key_input = mk_input(window, cx, "sk-… / AIza… / sk-ant-…");
        let ai_base_url_input = mk_input(window, cx, ai_config.provider.default_base_url());
        let ai_model_input = mk_input(window, cx, ai_config.provider.default_model());
        let ai_image_api_key_input = mk_input(
            window,
            cx,
            initial_lang.pick(
                "Khóa riêng cho tạo ảnh (tùy chọn)…",
                "Optional image provider API key…",
            ),
        );
        let ai_image_model_input = mk_input(window, cx, "gpt-image-1 / imagen-3.0-generate-002");
        let ai_app_desc_input = mk_textarea(
            window,
            cx,
            initial_lang.pick(
                "Mô tả tính năng chính, đối tượng người dùng, điểm nổi bật…",
                "Describe core features, target audience, and key benefits…",
            ),
            4,
        );
        let ai_image_prompt_input = mk_textarea(
            window,
            cx,
            initial_lang.pick(
                "Ví dụ: Nền tím xanh trừu tượng tối giản, ánh sáng dịu…",
                "e.g. Abstract minimal violet-blue gradient glow, smooth glass waves…",
            ),
            2,
        );
        let ai_acct_label_input = mk_input(window, cx, "e.g. Gemini Free #1");
        let ai_acct_key_input = mk_input(window, cx, "AIza… / gsk_… / sk-or-…");
        let ai_acct_base_url_input = mk_input(window, cx, "https://api.groq.com/openai/v1");
        let ai_acct_model_input = mk_input(window, cx, "gemini-2.5-flash / llama-3.3-70b-versatile");
        let ai_acct_image_model_input = mk_input(window, cx, "imagen-3.0-generate-002 / gpt-image-1");
        let ai_acct_proxy_input = mk_input(window, cx, "http://user:pass@host:8080");
        let ai_acct_rpm_input = mk_input(window, cx, "10");
        let ai_acct_rpd_input = mk_input(window, cx, "250");
        let ai_acct_monthly_req_input = mk_input(window, cx, "0");
        let ai_acct_tpm_input = mk_input(window, cx, "0");
        let ai_acct_tpd_input = mk_input(window, cx, "0");
        let ai_acct_monthly_tok_input = mk_input(window, cx, "0");
        let ai_acct_daily_budget_input = mk_input(window, cx, "0.0");
        let ai_acct_monthly_budget_input = mk_input(window, cx, "0.0");
        let ai_acct_price_in_input = mk_input(window, cx, "0.0");
        let ai_acct_price_out_input = mk_input(window, cx, "0.0");
        let ai_acct_price_img_input = mk_input(window, cx, "0.0");
        let ai_acct_warn_pct_input = mk_input(window, cx, "80");
        let ai_acct_cooldown_input = mk_input(window, cx, "60");
        let ai_acct_priority_input = mk_input(window, cx, "10");
        let ai_acct_weight_input = mk_input(window, cx, "1");
        let ai_proxy_pool_input = mk_textarea(
            window,
            cx,
            "http://user:pass@proxy1.example:8080\nhttp://user:pass@proxy2.example:8080",
            3,
        );
        let ai_combo_id_input = mk_input(window, cx, "my-free-combo");
        let ai_combo_name_input = mk_input(window, cx, "Free Fast Pool");
        let ai_gw_port_input = mk_input(window, cx, "8787");
        let ai_gw_key_input = mk_input(window, cx, "shipapp-gw-…");
        let mk_masked_input = |window: &mut Window, cx: &mut Context<Self>, placeholder: &str| {
            let ph = placeholder.to_string();
            cx.new(|cx| InputState::new(window, cx).masked(true).placeholder(ph))
        };
        let mcp_vault_pass_input = mk_masked_input(
            window,
            cx,
            initial_lang.pick("Nhập Master Passphrase…", "Enter Master Passphrase…"),
        );
        let mcp_vault_pass_confirm_input = mk_masked_input(
            window,
            cx,
            initial_lang.pick("Nhập lại Master Passphrase…", "Confirm Master Passphrase…"),
        );
        let mcp_file_pass_input = mk_masked_input(
            window,
            cx,
            initial_lang.pick("Tùy chọn (mặc định dùng Vault)…", "Optional (defaults to Vault)…"),
        );
        let mcp_quick_unlock_input = mk_masked_input(
            window,
            cx,
            initial_lang.pick("Nhập mật khẩu Vault để mở khóa…", "Enter Vault passphrase to unlock…"),
        );
        let mcp_gp_pkg_input = mk_input(window, cx, "com.example.app");
        let mcp_gp_sa_path_input = mk_input(window, cx, "/path/to/play-service-account.json");
        let mcp_gp_base_url_input = mk_input(
            window,
            cx,
            shipapp_mcp::config::DEFAULT_GOOGLE_PLAY_API_BASE_URL,
        );
        let mcp_apple_issuer_input =
            mk_masked_input(window, cx, "00000000-0000-0000-0000-000000000000");
        let mcp_apple_key_id_input = mk_input(window, cx, "ABC123DEF4");
        let mcp_apple_key_path_input = mk_input(window, cx, "/path/to/AuthKey_XXXXXXXXXX.p8");
        let mcp_apple_app_id_input = mk_input(window, cx, "1234567890");
        let mcp_apple_base_url_input = mk_input(
            window,
            cx,
            shipapp_mcp::config::DEFAULT_APPLE_ASC_API_BASE_URL,
        );
        let mcp_binary_path_input = mk_input(window, cx, "shipapp-mcp");
        let mcp_sync_version_id_input = mk_input(
            window,
            cx,
            initial_lang.pick(
                "Tự động tìm bản editable (hoặc nhập version ID)",
                "Auto-resolve editable version (or paste ID)",
            ),
        );
        let mcp_play_title_input = mk_input(window, cx, "Max 30 chars");
        let mcp_play_short_desc_input = mk_input(window, cx, "Max 80 chars");
        let mcp_play_full_desc_input = mk_textarea(window, cx, "Max 4000 chars…", 4);
        let mcp_apple_name_input = mk_input(window, cx, "Max 30 chars");
        let mcp_apple_subtitle_input = mk_input(window, cx, "Max 30 chars");
        let mcp_apple_keywords_input = mk_input(window, cx, "keyword1,keyword2 (max 100)");
        let mcp_apple_promo_input = mk_input(window, cx, "Max 170 chars");
        let mcp_apple_desc_input = mk_textarea(window, cx, "Max 4000 chars…", 4);
        let mcp_apple_whats_new_input = mk_textarea(window, cx, "Release notes / What's New…", 3);
        let proj_search_input = mk_input(
            window,
            cx,
            initial_lang.pick(
                "Tìm dự án theo tên, bundle ID, version…",
                "Search projects by name, bundle ID, version…",
            ),
        );
        let proj_new_name_input = mk_input(window, cx, "e.g. FitPulse");
        let proj_new_bundle_input = mk_input(window, cx, "com.example.fitpulse");
        let proj_new_ver_input = mk_input(window, cx, "1.0.0");
        let proj_new_build_input = mk_input(window, cx, "1");
        let proj_dup_name_input = mk_input(window, cx, "e.g. FitPulse Copy");
        let proj_dup_bundle_input = mk_input(window, cx, "com.example.fitpulsecopy");
        let ver_new_name_input = mk_input(window, cx, "1.1.0");
        let ver_new_build_input = mk_input(window, cx, "2");
        let ver_new_notes_input = mk_textarea(
            window,
            cx,
            initial_lang.pick("Tóm tắt thay đổi của phiên bản…", "Summary of release changes…"),
            2,
        );
        let ver_edit_name_input = mk_input(window, cx, "1.0.0");
        let ver_edit_build_input = mk_input(window, cx, "1");
        let ver_edit_apple_id_input = mk_input(
            window,
            cx,
            initial_lang.pick("Tùy chọn (auto-resolve)", "Optional (auto-resolve)"),
        );
        let ver_edit_play_track_input = mk_input(window, cx, "internal / beta / production");
        let ver_edit_notes_input = mk_textarea(
            window,
            cx,
            initial_lang.pick("Ghi chú phiên bản hiện tại…", "Active version notes…"),
            2,
        );

        let slide_bg_primary_picker = mk_color(window, cx, HexColor::rgb(13, 12, 34));
        let slide_bg_secondary_picker = mk_color(window, cx, HexColor::rgb(124, 58, 237));
        let slide_bg_tertiary_picker = mk_color(window, cx, HexColor::rgb(14, 165, 233));
        let slide_headline_color_picker = mk_color(window, cx, HexColor::WHITE);
        let slide_subtitle_color_picker = mk_color(window, cx, HexColor::rgba(226, 232, 240, 230));
        let slide_badge_bg_picker = mk_color(window, cx, HexColor::rgba(139, 92, 246, 90));
        let fg_bg_primary_picker = mk_color(window, cx, HexColor::rgb(13, 12, 34));
        let fg_bg_secondary_picker = mk_color(window, cx, HexColor::rgb(124, 58, 237));
        let fg_headline_color_picker = mk_color(window, cx, HexColor::WHITE);
        let fg_tagline_color_picker = mk_color(window, cx, HexColor::rgba(226, 232, 240, 235));
        let icon_bg_picker = mk_color(window, cx, project.icon.background_color);
        let icon_accent_picker = mk_color(window, cx, project.icon.monogram_accent);
        let overlay_bg_picker = mk_color(window, cx, HexColor::rgba(124, 58, 237, 232));
        let overlay_text_picker = mk_color(window, cx, HexColor::WHITE);

        let device_scale_slider = cx.new(|_| {
            SliderState::new()
                .min(0.70)
                .max(1.28)
                .step(0.02)
                .default_value(1.0)
        });
        let device_offset_x_slider = cx.new(|_| {
            SliderState::new()
                .min(-0.24)
                .max(0.24)
                .step(0.005)
                .default_value(0.0)
        });
        let device_offset_y_slider = cx.new(|_| {
            SliderState::new()
                .min(-0.12)
                .max(0.16)
                .step(0.005)
                .default_value(0.0)
        });
        let headline_scale_slider = cx.new(|_| {
            SliderState::new()
                .min(0.72)
                .max(1.32)
                .step(0.02)
                .default_value(1.0)
        });
        let gradient_angle_slider = cx.new(|_| {
            SliderState::new()
                .min(0.0)
                .max(360.0)
                .step(5.0)
                .default_value(145.0)
        });
        let icon_padding_slider = cx.new(|_| {
            SliderState::new()
                .min(0.0)
                .max(30.0)
                .step(1.0)
                .default_value(12.0)
        });
        let overlay_width_slider = cx.new(|_| {
            SliderState::new()
                .min(0.10)
                .max(0.92)
                .step(0.01)
                .default_value(0.40)
        });
        let overlay_opacity_slider = cx.new(|_| {
            SliderState::new()
                .min(0.15)
                .max(1.0)
                .step(0.02)
                .default_value(0.96)
        });
        let overlay_rotation_slider = cx.new(|_| {
            SliderState::new()
                .min(-25.0)
                .max(25.0)
                .step(0.5)
                .default_value(0.0)
        });

        let mut subscriptions = Vec::new();

        // Single-line inputs
        let sub_input = |entity: &Entity<InputState>,
                         cx: &mut Context<Self>,
                         f: fn(&mut ShipAppView, String, &mut Context<ShipAppView>)| {
            cx.subscribe(entity, move |this, state, event: &InputEvent, cx| {
                if this.syncing_inputs {
                    return;
                }
                if matches!(event, InputEvent::Change) {
                    let val = state.read(cx).value().to_string();
                    f(this, val, cx);
                }
            })
        };

        // Multi-line textareas
        let sub_area = |entity: &Entity<TextareaState>,
                        cx: &mut Context<Self>,
                        f: fn(&mut ShipAppView, String, &mut Context<ShipAppView>)| {
            cx.subscribe(entity, move |this, state, event: &InputEvent, cx| {
                if this.syncing_inputs {
                    return;
                }
                if matches!(event, InputEvent::Change) {
                    let val = state.read(cx).value().to_string();
                    f(this, val, cx);
                }
            })
        };

        // Color pickers
        let sub_color = |entity: &Entity<ColorPickerState>,
                         cx: &mut Context<Self>,
                         f: fn(&mut ShipAppView, HexColor, &mut Context<ShipAppView>)| {
            cx.subscribe(entity, move |this, _, event: &ColorPickerEvent, cx| {
                if this.syncing_inputs {
                    return;
                }
                let ColorPickerEvent::Change(Some(hsla)) = event else {
                    return;
                };
                f(this, hsla_to_hex(*hsla), cx);
            })
        };

        subscriptions.push(sub_input(&app_name_input, cx, |this, val, cx| {
            this.record_undo_coalesced("app_name");
            this.project.app_name = val;
            this.mark_dirty(cx);
            this.schedule_render_all(cx);
        }));
        subscriptions.push(sub_input(&bundle_id_input, cx, |this, val, cx| {
            this.record_undo_coalesced("bundle_id");
            this.project.bundle_id = val;
            this.mark_dirty(cx);
        }));
        subscriptions.push(sub_input(&slide_badge_input, cx, |this, val, cx| {
            this.record_undo_coalesced("slide_badge");
            let loc = this.project.active_locale.clone();
            if let Some(slide) = this.project.slides.get_mut(this.selected_slide) {
                slide.texts.entry(loc).or_default().badge = val;
                this.mark_dirty(cx);
                this.schedule_render_all(cx);
            }
        }));
        subscriptions.push(sub_area(&slide_headline_input, cx, |this, val, cx| {
            this.record_undo_coalesced("slide_headline");
            let loc = this.project.active_locale.clone();
            if let Some(slide) = this.project.slides.get_mut(this.selected_slide) {
                slide.texts.entry(loc).or_default().headline = val;
                this.mark_dirty(cx);
                this.schedule_render_all(cx);
            }
        }));
        subscriptions.push(sub_area(&slide_subtitle_input, cx, |this, val, cx| {
            this.record_undo_coalesced("slide_subtitle");
            let loc = this.project.active_locale.clone();
            if let Some(slide) = this.project.slides.get_mut(this.selected_slide) {
                slide.texts.entry(loc).or_default().subtitle = val;
                this.mark_dirty(cx);
                this.schedule_render_all(cx);
            }
        }));
        subscriptions.push(sub_input(&fg_badge_input, cx, |this, val, cx| {
            this.record_undo_coalesced("fg_badge");
            let loc = this.project.active_locale.clone();
            this.project
                .feature_graphic
                .texts
                .entry(loc)
                .or_default()
                .badge = val;
            this.mark_dirty(cx);
            this.schedule_render_all(cx);
        }));
        subscriptions.push(sub_area(&fg_headline_input, cx, |this, val, cx| {
            this.record_undo_coalesced("fg_headline");
            let loc = this.project.active_locale.clone();
            this.project
                .feature_graphic
                .texts
                .entry(loc)
                .or_default()
                .headline = val;
            this.mark_dirty(cx);
            this.schedule_render_all(cx);
        }));
        subscriptions.push(sub_area(&fg_tagline_input, cx, |this, val, cx| {
            this.record_undo_coalesced("fg_tagline");
            let loc = this.project.active_locale.clone();
            this.project
                .feature_graphic
                .texts
                .entry(loc)
                .or_default()
                .tagline = val;
            this.mark_dirty(cx);
            this.schedule_render_all(cx);
        }));
        subscriptions.push(sub_input(&output_dir_input, cx, |this, val, cx| {
            this.record_undo_coalesced("output_dir");
            this.project.export.output_dir = val;
            this.mark_dirty(cx);
        }));

        // Slide ColorPickers
        subscriptions.push(sub_color(&slide_bg_primary_picker, cx, |this, col, cx| {
            this.record_undo_coalesced("slide_bg_p");
            if let Some(slide) = this.project.slides.get_mut(this.selected_slide) {
                match &mut slide.background {
                    BackgroundStyle::Solid { color } => *color = col,
                    BackgroundStyle::LinearGradient { start, .. } => *start = col,
                    BackgroundStyle::MeshGlow { base, .. } => *base = col,
                }
                this.mark_dirty(cx);
                this.schedule_render_all(cx);
            }
        }));
        subscriptions.push(sub_color(&slide_bg_secondary_picker, cx, |this, col, cx| {
            this.record_undo_coalesced("slide_bg_s");
            if let Some(slide) = this.project.slides.get_mut(this.selected_slide) {
                match &mut slide.background {
                    BackgroundStyle::Solid { .. } => {}
                    BackgroundStyle::LinearGradient { end, .. } => *end = col,
                    BackgroundStyle::MeshGlow { glow_primary, .. } => *glow_primary = col,
                }
                this.mark_dirty(cx);
                this.schedule_render_all(cx);
            }
        }));
        subscriptions.push(sub_color(&slide_bg_tertiary_picker, cx, |this, col, cx| {
            this.record_undo_coalesced("slide_bg_t");
            if let Some(slide) = this.project.slides.get_mut(this.selected_slide) {
                match &mut slide.background {
                    BackgroundStyle::Solid { .. } => {}
                    BackgroundStyle::LinearGradient { mid, .. } => *mid = Some(col),
                    BackgroundStyle::MeshGlow { glow_secondary, .. } => *glow_secondary = col,
                }
                this.mark_dirty(cx);
                this.schedule_render_all(cx);
            }
        }));
        subscriptions.push(sub_color(&slide_headline_color_picker, cx, |this, col, cx| {
            this.record_undo_coalesced("slide_head_col");
            if let Some(slide) = this.project.slides.get_mut(this.selected_slide) {
                slide.headline_color = col;
                this.mark_dirty(cx);
                this.schedule_render_all(cx);
            }
        }));
        subscriptions.push(sub_color(&slide_subtitle_color_picker, cx, |this, col, cx| {
            this.record_undo_coalesced("slide_sub_col");
            if let Some(slide) = this.project.slides.get_mut(this.selected_slide) {
                slide.subtitle_color = col;
                this.mark_dirty(cx);
                this.schedule_render_all(cx);
            }
        }));
        subscriptions.push(sub_color(&slide_badge_bg_picker, cx, |this, col, cx| {
            this.record_undo_coalesced("slide_badge_bg");
            if let Some(slide) = this.project.slides.get_mut(this.selected_slide) {
                slide.badge_bg = col;
                this.mark_dirty(cx);
                this.schedule_render_all(cx);
            }
        }));

        // Feature Graphic ColorPickers
        subscriptions.push(sub_color(&fg_bg_primary_picker, cx, |this, col, cx| {
            this.record_undo_coalesced("fg_bg_p");
            match &mut this.project.feature_graphic.background {
                BackgroundStyle::Solid { color } => *color = col,
                BackgroundStyle::LinearGradient { start, .. } => *start = col,
                BackgroundStyle::MeshGlow { base, .. } => *base = col,
            }
            this.mark_dirty(cx);
            this.schedule_render_all(cx);
        }));
        subscriptions.push(sub_color(&fg_bg_secondary_picker, cx, |this, col, cx| {
            this.record_undo_coalesced("fg_bg_s");
            match &mut this.project.feature_graphic.background {
                BackgroundStyle::Solid { .. } => {}
                BackgroundStyle::LinearGradient { end, .. } => *end = col,
                BackgroundStyle::MeshGlow { glow_primary, .. } => *glow_primary = col,
            }
            this.mark_dirty(cx);
            this.schedule_render_all(cx);
        }));
        subscriptions.push(sub_color(&fg_headline_color_picker, cx, |this, col, cx| {
            this.record_undo_coalesced("fg_head_col");
            this.project.feature_graphic.headline_color = col;
            this.mark_dirty(cx);
            this.schedule_render_all(cx);
        }));
        subscriptions.push(sub_color(&fg_tagline_color_picker, cx, |this, col, cx| {
            this.record_undo_coalesced("fg_tag_col");
            this.project.feature_graphic.tagline_color = col;
            this.mark_dirty(cx);
            this.schedule_render_all(cx);
        }));

        // Icon ColorPickers
        subscriptions.push(sub_color(&icon_bg_picker, cx, |this, col, cx| {
            this.record_undo_coalesced("icon_bg");
            this.project.icon.background_color = col;
            this.mark_dirty(cx);
            this.schedule_render_all(cx);
        }));
        subscriptions.push(sub_color(&icon_accent_picker, cx, |this, col, cx| {
            this.record_undo_coalesced("icon_accent");
            this.project.icon.monogram_accent = col;
            this.mark_dirty(cx);
            this.schedule_render_all(cx);
        }));

        // Sliders
        let sub_slider = |entity: &Entity<SliderState>,
                          cx: &mut Context<Self>,
                          f: fn(&mut ShipAppView, f32, &mut Context<ShipAppView>)| {
            cx.subscribe(entity, move |this, _, event: &SliderEvent, cx| {
                if this.syncing_inputs {
                    return;
                }
                let val = match event {
                    SliderEvent::Change(v) | SliderEvent::Release(v) => v.end(),
                };
                f(this, val, cx);
            })
        };

        subscriptions.push(sub_slider(&device_scale_slider, cx, |this, v, cx| {
            this.record_undo_coalesced("dev_scale");
            if let Some(slide) = this.project.slides.get_mut(this.selected_slide) {
                slide.device_scale = v;
                this.mark_dirty(cx);
                this.schedule_render_all(cx);
            }
        }));
        subscriptions.push(sub_slider(&device_offset_y_slider, cx, |this, v, cx| {
            this.record_undo_coalesced("dev_oy");
            if let Some(slide) = this.project.slides.get_mut(this.selected_slide) {
                slide.device_offset_y = v;
                this.mark_dirty(cx);
                this.schedule_render_all(cx);
            }
        }));
        subscriptions.push(sub_slider(&headline_scale_slider, cx, |this, v, cx| {
            this.record_undo_coalesced("head_scale");
            if let Some(slide) = this.project.slides.get_mut(this.selected_slide) {
                slide.headline_scale = v;
                this.mark_dirty(cx);
                this.schedule_render_all(cx);
            }
        }));
        subscriptions.push(sub_slider(&gradient_angle_slider, cx, |this, v, cx| {
            this.record_undo_coalesced("grad_angle");
            if let Some(slide) = this.project.slides.get_mut(this.selected_slide)
                && let BackgroundStyle::LinearGradient { angle_deg, .. } = &mut slide.background
            {
                *angle_deg = v;
                this.mark_dirty(cx);
                this.schedule_render_all(cx);
            }
        }));
        subscriptions.push(sub_slider(&icon_padding_slider, cx, |this, v, cx| {
            this.record_undo_coalesced("icon_pad");
            this.project.icon.padding_pct = v;
            this.mark_dirty(cx);
            this.schedule_render_all(cx);
        }));
        subscriptions.push(sub_slider(&device_offset_x_slider, cx, |this, v, cx| {
            this.record_undo_coalesced("dev_ox");
            if let Some(slide) = this.project.slides.get_mut(this.selected_slide) {
                slide.device_offset_x = v;
                this.mark_dirty(cx);
                this.schedule_render_all(cx);
            }
        }));
        subscriptions.push(sub_input(&template_search_input, cx, |this, val, cx| {
            this.template_search_query = val;
            cx.notify();
        }));
        subscriptions.push(sub_input(&overlay_text_input, cx, |this, val, cx| {
            this.record_undo_coalesced("ov_text");
            if let Some(ov_idx) = this.selected_overlay
                && let Some(ov) = this
                    .project
                    .slides
                    .get_mut(this.selected_slide)
                    .and_then(|s| s.overlays.get_mut(ov_idx))
            {
                match &mut ov.content {
                    OverlayContent::BadgePill { text }
                    | OverlayContent::TextCallout { text, .. } => *text = val,
                    OverlayContent::MetricCard { value, .. } => *value = val,
                    _ => {}
                }
                this.mark_dirty(cx);
                this.schedule_render_all(cx);
            }
        }));
        subscriptions.push(sub_input(&overlay_subtext_input, cx, |this, val, cx| {
            this.record_undo_coalesced("ov_sub");
            if let Some(ov_idx) = this.selected_overlay
                && let Some(OverlayContent::MetricCard { label, .. }) = this
                    .project
                    .slides
                    .get_mut(this.selected_slide)
                    .and_then(|s| s.overlays.get_mut(ov_idx))
                    .map(|o| &mut o.content)
            {
                *label = val;
                this.mark_dirty(cx);
                this.schedule_render_all(cx);
            }
        }));
        subscriptions.push(sub_color(&overlay_bg_picker, cx, |this, col, cx| {
            this.record_undo_coalesced("ov_bg");
            if let Some(ov_idx) = this.selected_overlay
                && let Some(ov) = this
                    .project
                    .slides
                    .get_mut(this.selected_slide)
                    .and_then(|s| s.overlays.get_mut(ov_idx))
            {
                ov.bg_color = col;
                this.mark_dirty(cx);
                this.schedule_render_all(cx);
            }
        }));
        subscriptions.push(sub_color(&overlay_text_picker, cx, |this, col, cx| {
            this.record_undo_coalesced("ov_fg");
            if let Some(ov_idx) = this.selected_overlay
                && let Some(ov) = this
                    .project
                    .slides
                    .get_mut(this.selected_slide)
                    .and_then(|s| s.overlays.get_mut(ov_idx))
            {
                ov.text_color = col;
                this.mark_dirty(cx);
                this.schedule_render_all(cx);
            }
        }));
        subscriptions.push(sub_slider(&overlay_width_slider, cx, |this, v, cx| {
            this.record_undo_coalesced("ov_w");
            if let Some(ov_idx) = this.selected_overlay
                && let Some(ov) = this
                    .project
                    .slides
                    .get_mut(this.selected_slide)
                    .and_then(|s| s.overlays.get_mut(ov_idx))
            {
                ov.width = v;
                this.mark_dirty(cx);
                this.schedule_render_all(cx);
            }
        }));
        subscriptions.push(sub_slider(&overlay_opacity_slider, cx, |this, v, cx| {
            this.record_undo_coalesced("ov_op");
            if let Some(ov_idx) = this.selected_overlay
                && let Some(ov) = this
                    .project
                    .slides
                    .get_mut(this.selected_slide)
                    .and_then(|s| s.overlays.get_mut(ov_idx))
            {
                ov.opacity = v;
                this.mark_dirty(cx);
                this.schedule_render_all(cx);
            }
        }));
        subscriptions.push(sub_slider(&overlay_rotation_slider, cx, |this, v, cx| {
            this.record_undo_coalesced("ov_rot");
            if let Some(ov_idx) = this.selected_overlay
                && let Some(ov) = this
                    .project
                    .slides
                    .get_mut(this.selected_slide)
                    .and_then(|s| s.overlays.get_mut(ov_idx))
            {
                ov.rotation_deg = v;
                this.mark_dirty(cx);
                this.schedule_render_all(cx);
            }
        }));

        subscriptions.push(sub_input(&ai_api_key_input, cx, |this, val, _| {
            this.ai_config.api_key = val;
        }));
        subscriptions.push(sub_input(&ai_base_url_input, cx, |this, val, _| {
            this.ai_config.base_url = val;
        }));
        subscriptions.push(sub_input(&ai_model_input, cx, |this, val, _| {
            this.ai_config.model = val;
        }));
        subscriptions.push(sub_input(&ai_image_api_key_input, cx, |this, val, _| {
            let trimmed = val.trim().to_string();
            this.ai_config.image_api_key = if trimmed.is_empty() {
                None
            } else {
                Some(trimmed)
            };
        }));
        subscriptions.push(sub_input(&ai_image_model_input, cx, |this, val, _| {
            this.ai_config.image_model = val;
        }));
        subscriptions.push(sub_input(&mcp_vault_pass_input, cx, |_this, _val, cx| {
            cx.notify();
        }));
        subscriptions.push(sub_input(&mcp_play_title_input, cx, |this, val, cx| {
            this.record_undo_coalesced("listing_play_title");
            let loc = this.project.active_locale.clone();
            this.project
                .store_listings
                .entry(loc)
                .or_default()
                .play_title = val;
            this.mark_dirty(cx);
        }));
        subscriptions.push(sub_input(&mcp_play_short_desc_input, cx, |this, val, cx| {
            this.record_undo_coalesced("listing_play_short");
            let loc = this.project.active_locale.clone();
            this.project
                .store_listings
                .entry(loc)
                .or_default()
                .play_short_description = val;
            this.mark_dirty(cx);
        }));
        subscriptions.push(sub_area(&mcp_play_full_desc_input, cx, |this, val, cx| {
            this.record_undo_coalesced("listing_play_full");
            let loc = this.project.active_locale.clone();
            this.project
                .store_listings
                .entry(loc)
                .or_default()
                .play_full_description = val;
            this.mark_dirty(cx);
        }));
        subscriptions.push(sub_input(&mcp_apple_name_input, cx, |this, val, cx| {
            this.record_undo_coalesced("listing_asc_name");
            let loc = this.project.active_locale.clone();
            this.project
                .store_listings
                .entry(loc)
                .or_default()
                .app_store_name = val;
            this.mark_dirty(cx);
        }));
        subscriptions.push(sub_input(&mcp_apple_subtitle_input, cx, |this, val, cx| {
            this.record_undo_coalesced("listing_asc_sub");
            let loc = this.project.active_locale.clone();
            this.project
                .store_listings
                .entry(loc)
                .or_default()
                .app_store_subtitle = val;
            this.mark_dirty(cx);
        }));
        subscriptions.push(sub_input(&mcp_apple_keywords_input, cx, |this, val, cx| {
            this.record_undo_coalesced("listing_asc_kw");
            let loc = this.project.active_locale.clone();
            this.project
                .store_listings
                .entry(loc)
                .or_default()
                .app_store_keywords = val;
            this.mark_dirty(cx);
        }));
        subscriptions.push(sub_input(&mcp_apple_promo_input, cx, |this, val, cx| {
            this.record_undo_coalesced("listing_asc_promo");
            let loc = this.project.active_locale.clone();
            this.project
                .store_listings
                .entry(loc)
                .or_default()
                .app_store_promotional_text = val;
            this.mark_dirty(cx);
        }));
        subscriptions.push(sub_area(&mcp_apple_desc_input, cx, |this, val, cx| {
            this.record_undo_coalesced("listing_asc_desc");
            let loc = this.project.active_locale.clone();
            this.project
                .store_listings
                .entry(loc)
                .or_default()
                .app_store_description = val;
            this.mark_dirty(cx);
        }));
        subscriptions.push(sub_area(&mcp_apple_whats_new_input, cx, |this, val, cx| {
            this.record_undo_coalesced("listing_asc_wn");
            let loc = this.project.active_locale.clone();
            this.project
                .store_listings
                .entry(loc)
                .or_default()
                .app_store_whats_new = val;
            this.mark_dirty(cx);
        }));
        subscriptions.push(sub_input(&proj_search_input, cx, |this, val, cx| {
            this.project_search_query = val;
            cx.notify();
        }));
        subscriptions.push(sub_input(&proj_new_name_input, cx, |_this, _val, cx| {
            cx.notify();
        }));
        subscriptions.push(sub_input(&proj_new_bundle_input, cx, |_this, _val, cx| {
            cx.notify();
        }));

        let built_in = built_in_templates();
        let user_tpls = load_user_templates();
        let env_vault_pass = shipapp_mcp::config::resolve_vault_passphrase_from_env();
        let loaded_mcp = shipapp_mcp::load_mcp_profile(env_vault_pass.as_deref());
        let (mcp_binary_cmd, mcp_binary_args) = shipapp_mcp::detect_mcp_binary_command();
        let mcp_initial_use_vault = matches!(
            loaded_mcp.status,
            shipapp_mcp::VaultStatusKind::EncryptedLocked
                | shipapp_mcp::VaultStatusKind::EncryptedUnlocked
                | shipapp_mcp::VaultStatusKind::InvalidPassphrase
        );
        let mcp_initial_pass = if loaded_mcp.status == shipapp_mcp::VaultStatusKind::EncryptedUnlocked
        {
            env_vault_pass.clone()
        } else {
            None
        };
        let mut mcp_initial_cfg = shipapp_mcp::StoreConfig::from_profile(
            &loaded_mcp.profile,
            mcp_initial_pass.clone(),
            loaded_mcp.status,
        );
        mcp_initial_cfg.vault_error = loaded_mcp.error.clone();
        mcp_initial_cfg.vault_path = loaded_mcp.vault_path.clone();

        let mut mcp_project_passphrases = std::collections::HashMap::new();
        let (mcp_proj_profile, mcp_proj_status, mcp_proj_vault_path, mcp_has_proj_vault, mcp_proj_err) =
            if let Some(ref p) = initial_project_path {
                let loaded_proj = shipapp_mcp::load_project_mcp_profile(p, env_vault_pass.as_deref());
                let has_vault = loaded_proj.status != shipapp_mcp::VaultStatusKind::None;
                let pass_for_proj = if loaded_proj.status == shipapp_mcp::VaultStatusKind::EncryptedUnlocked
                    && let Some(ref ep) = env_vault_pass
                {
                    let key = shipapp_mcp::project_vault_key_for_path(p);
                    mcp_project_passphrases.insert(key, ep.clone());
                    Some(ep.clone())
                } else {
                    None
                };
                if has_vault {
                    mcp_initial_cfg = shipapp_mcp::merge_project_over_global_store_config(
                        mcp_initial_cfg,
                        &loaded_proj,
                        pass_for_proj,
                    );
                }
                (
                    loaded_proj.profile,
                    loaded_proj.status,
                    loaded_proj.vault_path,
                    has_vault,
                    loaded_proj.error,
                )
            } else {
                (
                    shipapp_mcp::McpProfileConfig::default(),
                    shipapp_mcp::VaultStatusKind::None,
                    None,
                    false,
                    None,
                )
            };
        let mcp_initial_cred_scope = if initial_project_path.is_some() {
            McpCredScope::Project
        } else {
            McpCredScope::Global
        };
        let mcp_initial_error = mcp_proj_err.or(loaded_mcp.error);
        let mcp_auth_snapshot = mcp_initial_cfg.auth_status_json();

        let (initial_tab, initial_stage) = match std::env::var("SHIPAPP_INITIAL_VIEW")
            .ok()
            .map(|s| s.trim().to_ascii_lowercase())
            .as_deref()
        {
            Some("templates") => (ActiveTab::Screenshots, StageMode::TemplateGallery),
            Some("storefront") => (ActiveTab::Screenshots, StageMode::StorefrontAppStore),
            Some("feature") => (ActiveTab::FeatureGraphic, StageMode::Editor),
            Some("icon") => (ActiveTab::AppIcon, StageMode::Editor),
            Some("export") => (ActiveTab::Export, StageMode::Editor),
            Some("ai") => (ActiveTab::AiStudio, StageMode::Editor),
            Some("mcp") => (ActiveTab::McpConfig, StageMode::Editor),
            Some("projects") => (ActiveTab::Projects, StageMode::Editor),
            _ => (ActiveTab::Screenshots, StageMode::Editor),
        };

        let mut view = Self {
            focus_handle,
            project,
            project_path: initial_project_path,
            dirty: false,
            ui_lang: initial_lang,
            dark_mode: true,
            active_tab: initial_tab,
            left_rail_tab: LeftRailTab::Slides,
            screenshot_inspector_tab: ScreenshotInspectorTab::Content,
            fg_inspector_tab: FgInspectorTab::Content,
            stage_mode: initial_stage,
            canvas_zoom: None,
            validation_filter: ValidationFilter::All,
            selected_slide: 0,
            preview_target: DeviceTarget::IosPhone63,
            built_in_templates: built_in,
            user_templates: user_tpls,
            template_category_filter: None,
            template_tone_filter: None,
            template_search_query: String::new(),
            selected_overlay: None,
            canvas_bounds: Rc::new(Cell::new(None)),
            active_drag_target: None,
            drag_undo_recorded: false,
            drag_start_pointer: None,
            snap_guide_x: None,
            snap_guide_y: None,
            show_canvas_handles: true,
            drag_render_gen: 0,
            history: UndoHistory::new(),
            engine,
            main_preview: None,
            slide_thumbs: Vec::new(),
            storefront_thumbs: Vec::new(),
            feature_graphic_preview: None,
            icon_previews: IconPreviews::default(),
            brand_logo: crate::preview::load_brand_logo_image(),
            preview_gen: 0,
            is_rendering: false,
            validation,
            is_exporting: false,
            export_progress: None,
            export_progress_shared: Arc::new(Mutex::new(None)),
            last_export_summary: None,
            export_error: None,
            ai_config,
            ai_busy: false,
            ai_busy_label: String::new(),
            ai_status_message: None,
            ai_error: None,
            ai_last_output: None,
            ai_tone: "Professional".to_string(),
            ai_design_tone_pref: None,
            ai_image_target: 0,
            ai_translate_pack: 1,
            ai_pack_with_images: false,
            ai_image_locale_only: false,
            ai_sub_tab: AiSubTab::Workflows,
            ai_selected_account_idx: None,
            ai_acct_provider: AiProviderKind::Gemini,
            ai_acct_tier: AccountTier::Free,
            ai_acct_enforce_quota: true,
            ai_selected_combo_idx: None,
            ai_combo_strategy: RoutingStrategy::FreeFirstRoundRobin,
            ai_combo_free_first: true,
            ai_combo_max_failover: 8,
            ai_combo_selected_accounts: Vec::new(),
            ai_gateway_handle: None,
            ai_gateway_error: None,
            ai_last_route_info: None,
            mcp_profile: loaded_mcp.profile,
            mcp_vault_status: loaded_mcp.status,
            mcp_vault_passphrase: mcp_initial_pass,
            mcp_vault_path: loaded_mcp.vault_path,
            mcp_auth_snapshot,
            mcp_status_message: None,
            mcp_error: mcp_initial_error,
            mcp_selected_client: shipapp_mcp::McpClientKind::Antigravity,
            mcp_snippet_use_vault: mcp_initial_use_vault,
            mcp_encrypt_source_path: None,
            mcp_binary_cmd,
            mcp_binary_args,
            mcp_cred_scope: mcp_initial_cred_scope,
            mcp_project_profile: mcp_proj_profile,
            mcp_project_vault_status: mcp_proj_status,
            mcp_project_vault_path: mcp_proj_vault_path,
            mcp_project_passphrases,
            mcp_has_project_vault: mcp_has_proj_vault,
            export_sub_tab: ExportSubTab::ExportAndValidate,
            mcp_process: shipapp_mcp::McpProcessSnapshot::default(),
            mcp_process_shared: Arc::new(Mutex::new(shipapp_mcp::McpProcessTracker::idle())),
            mcp_process_cancel: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            mcp_process_run_seq: 0,
            mcp_log_filter: McpLogFilter::All,
            mcp_publish_show_listings: true,
            mcp_sync_platform: McpSyncPlatform::Both,
            mcp_sync_all_locales: true,
            mcp_sync_include_metadata: true,
            mcp_sync_include_screenshots: true,
            mcp_sync_include_feature_graphic: true,
            mcp_sync_include_icon: true,
            mcp_sync_replace_existing: false,
            mcp_sync_commit_play: false,
            mcp_sync_busy: false,
            mcp_sync_busy_label: String::new(),
            mcp_sync_last_report: None,
            mcp_apple_versions: Vec::new(),
            workspace,
            project_search_query: String::new(),
            project_detail_tab: ProjectDetailTab::Overview,
            project_sort_order: shipapp_core::ProjectSortOrder::PinnedFirst,
            project_modal: None,
            proj_new_locale: "en-US".to_string(),
            proj_new_platforms: shipapp_core::ProjectPlatformPreset::Both,
            proj_new_template: shipapp_core::ProjectInitTemplate::StarterCopy,
            proj_new_custom_dir: None,
            proj_new_open_after_create: true,
            proj_new_show_all_locales: false,
            proj_delete_files_on_disk: false,
            proj_delete_mcp_vault: true,
            ver_clone_source: None,
            ver_show_create_panel: false,
            ver_editing_version: None,
            project_mgr_status: None,
            project_mgr_error: None,
            syncing_inputs: false,
            _subscriptions: subscriptions,
            app_name_input,
            bundle_id_input,
            slide_badge_input,
            slide_headline_input,
            slide_subtitle_input,
            fg_badge_input,
            fg_headline_input,
            fg_tagline_input,
            new_locale_input,
            output_dir_input,
            template_search_input,
            custom_template_name_input,
            overlay_text_input,
            overlay_subtext_input,
            ai_api_key_input,
            ai_base_url_input,
            ai_model_input,
            ai_image_api_key_input,
            ai_image_model_input,
            ai_app_desc_input,
            ai_image_prompt_input,
            ai_acct_label_input,
            ai_acct_key_input,
            ai_acct_base_url_input,
            ai_acct_model_input,
            ai_acct_image_model_input,
            ai_acct_proxy_input,
            ai_acct_rpm_input,
            ai_acct_rpd_input,
            ai_acct_monthly_req_input,
            ai_acct_tpm_input,
            ai_acct_tpd_input,
            ai_acct_monthly_tok_input,
            ai_acct_daily_budget_input,
            ai_acct_monthly_budget_input,
            ai_acct_price_in_input,
            ai_acct_price_out_input,
            ai_acct_price_img_input,
            ai_acct_warn_pct_input,
            ai_acct_cooldown_input,
            ai_acct_priority_input,
            ai_acct_weight_input,
            ai_proxy_pool_input,
            ai_combo_id_input,
            ai_combo_name_input,
            ai_gw_port_input,
            ai_gw_key_input,
            mcp_vault_pass_input,
            mcp_vault_pass_confirm_input,
            mcp_file_pass_input,
            mcp_quick_unlock_input,
            mcp_gp_pkg_input,
            mcp_gp_sa_path_input,
            mcp_gp_base_url_input,
            mcp_apple_issuer_input,
            mcp_apple_key_id_input,
            mcp_apple_key_path_input,
            mcp_apple_app_id_input,
            mcp_apple_base_url_input,
            mcp_binary_path_input,
            mcp_sync_version_id_input,
            mcp_play_title_input,
            mcp_play_short_desc_input,
            mcp_play_full_desc_input,
            mcp_apple_name_input,
            mcp_apple_subtitle_input,
            mcp_apple_keywords_input,
            mcp_apple_promo_input,
            mcp_apple_desc_input,
            mcp_apple_whats_new_input,
            proj_search_input,
            proj_new_name_input,
            proj_new_bundle_input,
            proj_new_ver_input,
            proj_new_build_input,
            proj_dup_name_input,
            proj_dup_bundle_input,
            ver_new_name_input,
            ver_new_build_input,
            ver_new_notes_input,
            ver_edit_name_input,
            ver_edit_build_input,
            ver_edit_apple_id_input,
            ver_edit_play_track_input,
            ver_edit_notes_input,
            slide_bg_primary_picker,
            slide_bg_secondary_picker,
            slide_bg_tertiary_picker,
            slide_headline_color_picker,
            slide_subtitle_color_picker,
            slide_badge_bg_picker,
            fg_bg_primary_picker,
            fg_bg_secondary_picker,
            fg_headline_color_picker,
            fg_tagline_color_picker,
            icon_bg_picker,
            icon_accent_picker,
            overlay_bg_picker,
            overlay_text_picker,
            device_scale_slider,
            device_offset_x_slider,
            device_offset_y_slider,
            headline_scale_slider,
            gradient_angle_slider,
            icon_padding_slider,
            overlay_width_slider,
            overlay_opacity_slider,
            overlay_rotation_slider,
        };

        view.sync_controls_from_model(window, cx);
        view.proj_new_ver_input
            .update(cx, |s, cx| s.set_value("1.0.0", window, cx));
        view.proj_new_build_input
            .update(cx, |s, cx| s.set_value("1", window, cx));
        view.sync_ai_inputs(window, cx);
        view.sync_ai_router_inputs(window, cx);
        view.sync_mcp_inputs_from_active_scope(window, cx);
        shipapp_ai::global_router().update_config(view.ai_config.clone());
        if view.ai_config.gateway.enabled {
            match shipapp_ai::start_gateway_background(view.ai_config.clone()) {
                Ok(handle) => {
                    view.ai_gateway_handle = Some(handle);
                }
                Err(err) => {
                    view.ai_gateway_error = Some(err.to_string());
                }
            }
        }
        view.schedule_render_all(cx);
        window.focus(&view.focus_handle, cx);
        view
    }

    pub fn project_dir(&self) -> Option<PathBuf> {
        self.project_path
            .as_ref()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()))
    }

    pub fn record_undo(&mut self) {
        self.history.record_discrete(self.project.clone());
    }

    pub fn record_undo_coalesced(&mut self, key: &str) {
        self.history.record_coalesced(key, self.project.clone());
    }

    pub fn perform_undo(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(prev) = self.history.undo(self.project.clone()) {
            self.project = prev;
            self.selected_slide = self
                .selected_slide
                .min(self.project.slides.len().saturating_sub(1));
            self.sync_controls_from_model(window, cx);
            self.mark_dirty(cx);
            self.schedule_render_all(cx);
        }
    }

    pub fn perform_redo(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(next) = self.history.redo(self.project.clone()) {
            self.project = next;
            self.selected_slide = self
                .selected_slide
                .min(self.project.slides.len().saturating_sub(1));
            self.sync_controls_from_model(window, cx);
            self.mark_dirty(cx);
            self.schedule_render_all(cx);
        }
    }

    pub fn zoom_in(&mut self, cx: &mut Context<Self>) {
        let cur = self.canvas_zoom.unwrap_or(1.0);
        self.canvas_zoom = Some((cur + 0.1).min(1.5));
        cx.notify();
    }

    pub fn zoom_out(&mut self, cx: &mut Context<Self>) {
        let cur = self.canvas_zoom.unwrap_or(1.0);
        self.canvas_zoom = Some((cur - 0.1).max(0.5));
        cx.notify();
    }

    pub fn zoom_reset(&mut self, cx: &mut Context<Self>) {
        self.canvas_zoom = None;
        cx.notify();
    }

    pub fn auto_contrast_current_slide(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.record_undo();
        if let Some(s) = self.project.slides.get_mut(self.selected_slide) {
            if s.background.is_light_surface() {
                s.headline_color = HexColor::rgb(15, 23, 42);
                s.subtitle_color = HexColor::rgb(51, 65, 85);
                s.badge_bg = HexColor::rgba(15, 23, 42, 26);
                s.badge_text_color = HexColor::rgb(30, 41, 59);
            } else {
                s.headline_color = HexColor::WHITE;
                s.subtitle_color = HexColor::rgba(226, 232, 240, 235);
                s.badge_bg = HexColor::rgba(255, 255, 255, 48);
                s.badge_text_color = HexColor::WHITE;
            }
            self.sync_controls_from_model(window, cx);
            self.mark_dirty(cx);
            self.schedule_render_all(cx);
        }
    }

    pub fn mark_dirty(&mut self, cx: &mut Context<Self>) {
        self.dirty = true;
        self.validation = validate_project(&self.project, self.project_dir().as_deref());
        cx.notify();
    }

    pub fn refresh_validation(&mut self, cx: &mut Context<Self>) {
        self.validation = validate_project(&self.project, self.project_dir().as_deref());
        cx.notify();
    }

    pub fn sync_controls_from_model(&mut self, window: &mut Window, cx: &mut App) {
        self.syncing_inputs = true;
        let app_name = self.project.app_name.clone();
        let bundle_id = self.project.bundle_id.clone();
        let out_dir = self.project.export.output_dir.clone();
        let icon_bg = self.project.icon.background_color;
        let icon_acc = self.project.icon.monogram_accent;
        let icon_pad = self.project.icon.padding_pct;

        let loc = self.project.active_locale.clone();
        let slide_txt = self.project.resolve_slide_text(self.selected_slide, &loc);
        let fg_txt = self.project.resolve_banner_text(&loc);

        let (
            bg_p,
            bg_s,
            bg_t,
            head_c,
            sub_c,
            badge_bg,
            dev_scale,
            dev_ox,
            dev_oy,
            head_scale,
            grad_angle,
        ) = self
            .project
            .slides
            .get(self.selected_slide)
            .map(|s| {
                let (p, sec, ter, ang) = match &s.background {
                    BackgroundStyle::Solid { color } => (*color, *color, *color, 145.0),
                    BackgroundStyle::LinearGradient {
                        start,
                        mid,
                        end,
                        angle_deg,
                    } => (*start, *end, mid.unwrap_or(*end), *angle_deg),
                    BackgroundStyle::MeshGlow {
                        base,
                        glow_primary,
                        glow_secondary,
                        ..
                    } => (*base, *glow_primary, *glow_secondary, 145.0),
                };
                (
                    p,
                    sec,
                    ter,
                    s.headline_color,
                    s.subtitle_color,
                    s.badge_bg,
                    s.device_scale,
                    s.device_offset_x,
                    s.device_offset_y,
                    s.headline_scale,
                    ang,
                )
            })
            .unwrap_or((
                HexColor::rgb(13, 12, 34),
                HexColor::rgb(124, 58, 237),
                HexColor::rgb(14, 165, 233),
                HexColor::WHITE,
                HexColor::rgba(226, 232, 240, 230),
                HexColor::rgba(255, 255, 255, 48),
                1.0,
                0.0,
                0.0,
                1.0,
                145.0,
            ));

        let ov_sync = self.selected_overlay.and_then(|oi| {
            self.project
                .slides
                .get(self.selected_slide)
                .and_then(|s| s.overlays.get(oi))
                .map(|o| {
                    let (t1, t2) = match &o.content {
                        OverlayContent::BadgePill { text }
                        | OverlayContent::TextCallout { text, .. } => (text.clone(), String::new()),
                        OverlayContent::MetricCard { value, label } => {
                            (value.clone(), label.clone())
                        }
                        _ => (String::new(), String::new()),
                    };
                    (t1, t2, o.bg_color, o.text_color, o.width, o.opacity, o.rotation_deg)
                })
        });

        let (fg_p, fg_s) = match &self.project.feature_graphic.background {
            BackgroundStyle::Solid { color } => (*color, *color),
            BackgroundStyle::LinearGradient { start, end, .. } => (*start, *end),
            BackgroundStyle::MeshGlow {
                base, glow_primary, ..
            } => (*base, *glow_primary),
        };
        let fg_head_c = self.project.feature_graphic.headline_color;
        let fg_tag_c = self.project.feature_graphic.tagline_color;

        self.app_name_input
            .update(cx, |s, cx| s.set_value(app_name, window, cx));
        self.bundle_id_input
            .update(cx, |s, cx| s.set_value(bundle_id, window, cx));
        self.slide_badge_input
            .update(cx, |s, cx| s.set_value(slide_txt.badge, window, cx));
        self.slide_headline_input
            .update(cx, |s, cx| s.set_value(slide_txt.headline, window, cx));
        self.slide_subtitle_input
            .update(cx, |s, cx| s.set_value(slide_txt.subtitle, window, cx));
        self.fg_badge_input
            .update(cx, |s, cx| s.set_value(fg_txt.badge, window, cx));
        self.fg_headline_input
            .update(cx, |s, cx| s.set_value(fg_txt.headline, window, cx));
        self.fg_tagline_input
            .update(cx, |s, cx| s.set_value(fg_txt.tagline, window, cx));
        self.output_dir_input
            .update(cx, |s, cx| s.set_value(out_dir, window, cx));

        self.slide_bg_primary_picker
            .update(cx, |s, cx| s.set_value(hex_to_hsla(bg_p), window, cx));
        self.slide_bg_secondary_picker
            .update(cx, |s, cx| s.set_value(hex_to_hsla(bg_s), window, cx));
        self.slide_bg_tertiary_picker
            .update(cx, |s, cx| s.set_value(hex_to_hsla(bg_t), window, cx));
        self.slide_headline_color_picker
            .update(cx, |s, cx| s.set_value(hex_to_hsla(head_c), window, cx));
        self.slide_subtitle_color_picker
            .update(cx, |s, cx| s.set_value(hex_to_hsla(sub_c), window, cx));
        self.slide_badge_bg_picker
            .update(cx, |s, cx| s.set_value(hex_to_hsla(badge_bg), window, cx));
        self.fg_bg_primary_picker
            .update(cx, |s, cx| s.set_value(hex_to_hsla(fg_p), window, cx));
        self.fg_bg_secondary_picker
            .update(cx, |s, cx| s.set_value(hex_to_hsla(fg_s), window, cx));
        self.fg_headline_color_picker
            .update(cx, |s, cx| s.set_value(hex_to_hsla(fg_head_c), window, cx));
        self.fg_tagline_color_picker
            .update(cx, |s, cx| s.set_value(hex_to_hsla(fg_tag_c), window, cx));
        self.icon_bg_picker
            .update(cx, |s, cx| s.set_value(hex_to_hsla(icon_bg), window, cx));
        self.icon_accent_picker
            .update(cx, |s, cx| s.set_value(hex_to_hsla(icon_acc), window, cx));

        self.device_scale_slider
            .update(cx, |s, cx| s.set_value(dev_scale, window, cx));
        self.device_offset_x_slider
            .update(cx, |s, cx| s.set_value(dev_ox, window, cx));
        self.device_offset_y_slider
            .update(cx, |s, cx| s.set_value(dev_oy, window, cx));
        self.headline_scale_slider
            .update(cx, |s, cx| s.set_value(head_scale, window, cx));
        self.gradient_angle_slider
            .update(cx, |s, cx| s.set_value(grad_angle, window, cx));
        self.icon_padding_slider
            .update(cx, |s, cx| s.set_value(icon_pad, window, cx));

        if let Some((t1, t2, obg, ofg, ow, oop, orot)) = ov_sync {
            self.overlay_text_input
                .update(cx, |s, cx| s.set_value(t1, window, cx));
            self.overlay_subtext_input
                .update(cx, |s, cx| s.set_value(t2, window, cx));
            self.overlay_bg_picker
                .update(cx, |s, cx| s.set_value(hex_to_hsla(obg), window, cx));
            self.overlay_text_picker
                .update(cx, |s, cx| s.set_value(hex_to_hsla(ofg), window, cx));
            self.overlay_width_slider
                .update(cx, |s, cx| s.set_value(ow, window, cx));
            self.overlay_opacity_slider
                .update(cx, |s, cx| s.set_value(oop, window, cx));
            self.overlay_rotation_slider
                .update(cx, |s, cx| s.set_value(orot, window, cx));
        }

        self.sync_mcp_listing_inputs(window, cx);
        self.sync_version_inputs(window, cx);
        self.syncing_inputs = false;
    }

    pub fn toggle_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.dark_mode = !self.dark_mode;
        let mode = if self.dark_mode {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
        Theme::change(mode, Some(window), cx);
        cx.notify();
    }

    pub fn schedule_render_all(&mut self, cx: &mut Context<Self>) {
        self.preview_gen = self.preview_gen.wrapping_add(1);
        let render_gen = self.preview_gen;
        self.is_rendering = true;

        let project = self.project.clone();
        let project_dir = self.project_dir();
        let target = self.preview_target;
        let selected_slide = self
            .selected_slide
            .min(project.slides.len().saturating_sub(1));
        let locale = project.active_locale.clone();
        let show_guides = project.feature_graphic.show_safe_zone_guide;
        let storefront_target = match self.stage_mode {
            StageMode::StorefrontGooglePlay => DeviceTarget::PlayPhonePortrait,
            _ => DeviceTarget::IosPhone63,
        };
        let render_storefront = self.stage_mode != StageMode::Editor;
        let engine = self.engine.clone();

        let task = cx.background_executor().spawn(async move {
            let mut guard = match engine.lock() {
                Ok(g) => g,
                Err(_) => return None,
            };
            let main_pm = guard
                .render_slide(
                    &project,
                    selected_slide,
                    target,
                    &locale,
                    project_dir.as_deref(),
                    Some(680),
                )
                .ok();
            let main_img = main_pm.as_ref().and_then(pixmap_to_render_image);

            let mut thumbs = Vec::with_capacity(project.slides.len());
            let mut storefront = Vec::with_capacity(project.slides.len());
            for idx in 0..project.slides.len() {
                let t = guard
                    .render_slide(
                        &project,
                        idx,
                        DeviceTarget::IosPhone63,
                        &locale,
                        project_dir.as_deref(),
                        Some(180),
                    )
                    .ok()
                    .and_then(|pm| pixmap_to_render_image(&pm));
                thumbs.push(t.clone());
                if render_storefront {
                    let sf = guard
                        .render_slide(
                            &project,
                            idx,
                            storefront_target,
                            &locale,
                            project_dir.as_deref(),
                            Some(300),
                        )
                        .ok()
                        .and_then(|pm| pixmap_to_render_image(&pm));
                    storefront.push(sf);
                } else {
                    storefront.push(t);
                }
            }

            let fg_img = guard
                .render_feature_graphic(&project, &locale, project_dir.as_deref(), show_guides, Some(820))
                .ok()
                .and_then(|pm| pixmap_to_render_image(&pm));

            let ios_sq = guard
                .render_icon(&project, 180, project_dir.as_deref(), IconMask::IosSquircle, false)
                .ok()
                .and_then(|pm| pixmap_to_render_image(&pm));
            let raw_sq = guard
                .render_icon(
                    &project,
                    180,
                    project_dir.as_deref(),
                    IconMask::RawSquare,
                    project.icon.flatten_alpha_for_app_store,
                )
                .ok()
                .and_then(|pm| pixmap_to_render_image(&pm));
            let play_rnd = guard
                .render_icon(
                    &project,
                    180,
                    project_dir.as_deref(),
                    IconMask::AndroidRoundedSquare,
                    false,
                )
                .ok()
                .and_then(|pm| pixmap_to_render_image(&pm));
            let play_cir = guard
                .render_icon(&project, 180, project_dir.as_deref(), IconMask::AndroidCircle, false)
                .ok()
                .and_then(|pm| pixmap_to_render_image(&pm));
            let adaptive_fg = guard
                .render_icon(
                    &project,
                    180,
                    project_dir.as_deref(),
                    IconMask::AdaptiveForeground,
                    false,
                )
                .ok()
                .and_then(|pm| pixmap_to_render_image(&pm));

            Some((
                render_gen,
                main_img,
                thumbs,
                storefront,
                fg_img,
                IconPreviews {
                    ios_squircle: ios_sq,
                    raw_square: raw_sq,
                    play_rounded: play_rnd,
                    play_circle: play_cir,
                    adaptive_fg,
                },
            ))
        });

        cx.spawn(async move |this, cx| {
            if let Some((res_gen, main_img, thumbs, storefront, fg_img, icons)) = task.await {
                let _ = this.update(cx, |view, cx| {
                    if res_gen == view.preview_gen {
                        view.main_preview = main_img;
                        view.slide_thumbs = thumbs;
                        view.storefront_thumbs = storefront;
                        view.feature_graphic_preview = fg_img;
                        view.icon_previews = icons;
                        view.is_rendering = false;
                        cx.notify();
                    }
                });
            }
        })
        .detach();
    }

    pub fn reset_transient_project_state(&mut self) {
        self.selected_slide = 0;
        self.selected_overlay = None;
        self.active_drag_target = None;
        self.drag_undo_recorded = false;
        self.drag_start_pointer = None;
        self.snap_guide_x = None;
        self.snap_guide_y = None;
        self.history.clear();
        self.dirty = false;
        self.last_export_summary = None;
        self.export_error = None;
        self.ver_clone_source = None;
        self.ver_show_create_panel = false;
        self.ver_editing_version = None;
        self.project_modal = None;
        self.mcp_apple_versions.clear();
        self.mcp_sync_last_report = None;
        if !self.mcp_sync_busy {
            self.mcp_process = shipapp_mcp::McpProcessSnapshot::default();
            if let Ok(mut tracker) = self.mcp_process_shared.lock() {
                *tracker = shipapp_mcp::McpProcessTracker::idle();
            }
        }
        if let Ok(mut eng) = self.engine.lock() {
            eng.clear_image_cache();
        }
    }

    pub fn action_new_project(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_create_project_modal(window, cx);
    }

    pub fn action_open_project(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let prompt = self
            .ui_lang
            .pick("Chọn file dự án .shipapp.json", "Open .shipapp.json project");
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(prompt.into()),
        });
        let open_lang = self.ui_lang;
        let win_handle = window.window_handle();
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await
                && let Some(path) = paths.into_iter().next()
            {
                match load_project(&path) {
                    Ok(proj) => {
                        let _ = this.update(cx, |view, cx| {
                            view.autosave_current_if_dirty();
                            view.reset_transient_project_state();
                            view.project = proj;
                            view.project_path = Some(path.clone());
                            view.sync_workspace_for_current_project();
                            let _ = win_handle.update(cx, |_, window, cx| {
                                view.sync_controls_from_model(window, cx);
                                view.reload_mcp_vault_for_active_project(window, cx);
                                let msg = format!(
                                    "{}: {}",
                                    view.ui_lang.pick("Đã mở", "Opened"),
                                    view.project.app_name
                                );
                                window.push_notification(Notification::success(msg), cx);
                            });
                            view.refresh_validation(cx);
                            view.schedule_render_all(cx);
                        });
                    }
                    Err(err) => {
                        let _ = win_handle.update(cx, |_, window, cx| {
                            window.push_notification(
                                crate::ui::helpers::error_notification(
                                    format!("{err}"),
                                    open_lang,
                                ),
                                cx,
                            );
                        });
                    }
                }
            }
        })
        .detach();
    }

    pub fn action_save_project(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(path) = self.project_path.clone() {
            match save_project(&path, &self.project) {
                Ok(()) => {
                    self.dirty = false;
                    self.sync_workspace_for_current_project();
                    let msg = self.ui_lang.pick("Đã lưu dự án", "Project saved");
                    window.push_notification(Notification::success(msg), cx);
                    cx.notify();
                }
                Err(err) => {
                    window.push_notification(
                        crate::ui::helpers::error_notification(format!("{err}"), self.ui_lang),
                        cx,
                    );
                }
            }
        } else {
            self.action_save_project_as(window, cx);
        }
    }

    pub fn action_save_project_as(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let dir = self
            .project_dir()
            .or_else(shipapp_core::managed_projects_dir)
            .unwrap_or_else(|| PathBuf::from("."));
        let suggested = format!("{}.shipapp.json", self.project.app_slug());
        let rx = cx.prompt_for_new_path(&dir, Some(&suggested));
        let win_handle = window.window_handle();
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(path))) = rx.await {
                let _ = this.update(cx, |view, cx| match save_project(&path, &view.project) {
                    Ok(()) => {
                        view.project_path = Some(path);
                        view.dirty = false;
                        view.sync_workspace_for_current_project();
                        let _ = win_handle.update(cx, |_, window, cx| {
                            view.reload_mcp_vault_for_active_project(window, cx);
                            let msg = view
                                .ui_lang
                                .pick("Đã lưu dự án thành công", "Saved project");
                            window.push_notification(Notification::success(msg), cx);
                        });
                        cx.notify();
                    }
                    Err(err) => {
                        let lang = view.ui_lang;
                        let _ = win_handle.update(cx, |_, window, cx| {
                            window.push_notification(
                                crate::ui::helpers::error_notification(format!("{err}"), lang),
                                cx,
                            );
                        });
                    }
                });
            }
        })
        .detach();
    }

    pub fn add_slide_action(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.record_undo();
        let new_idx = self.project.add_slide();
        self.selected_slide = new_idx;
        self.sync_controls_from_model(window, cx);
        self.mark_dirty(cx);
        self.schedule_render_all(cx);
    }

    pub fn duplicate_selected_slide(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.record_undo();
        if let Some(new_idx) = self.project.duplicate_slide(self.selected_slide) {
            self.selected_slide = new_idx;
            self.sync_controls_from_model(window, cx);
            self.mark_dirty(cx);
            self.schedule_render_all(cx);
        }
    }

    pub fn select_slide(&mut self, idx: usize, window: &mut Window, cx: &mut Context<Self>) {
        let clamped = idx.min(self.project.slides.len().saturating_sub(1));
        self.selected_slide = clamped;
        self.sync_controls_from_model(window, cx);
        self.schedule_render_all(cx);
        cx.notify();
    }

    fn is_supported_raster(path: &std::path::Path) -> bool {
        path.extension()
            .and_then(|e| e.to_str())
            .is_some_and(|ext| {
                matches!(
                    ext.to_ascii_lowercase().as_str(),
                    "png" | "jpg" | "jpeg" | "webp"
                )
            })
    }

    fn is_supported_icon(path: &std::path::Path) -> bool {
        Self::is_supported_raster(path)
            || path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|ext| ext.eq_ignore_ascii_case("svg"))
    }

    pub fn handle_drop_image_for_slide(
        &mut self,
        paths: &ExternalPaths,
        localized: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(path) = paths.paths().iter().find(|p| Self::is_supported_raster(p)) else {
            let msg = self.ui_lang.pick(
                "Vui lòng thả file PNG, JPG hoặc WebP",
                "Please drop a PNG, JPG, or WebP image",
            );
            window.push_notification(Notification::warning(msg), cx);
            return;
        };
        self.record_undo();
        let stored = make_relative_if_possible(path, self.project_dir().as_deref());
        let loc = self.project.active_locale.clone();
        if let Some(slide) = self.project.slides.get_mut(self.selected_slide) {
            if localized {
                slide.localized_screenshots.insert(loc, stored);
            } else {
                slide.screenshot_path = Some(stored);
            }
            if let Ok(mut eng) = self.engine.lock() {
                eng.clear_image_cache();
            }
            self.mark_dirty(cx);
            self.schedule_render_all(cx);
            let msg = self.ui_lang.pick("Đã gắn ảnh vào slide", "Screenshot applied");
            window.push_notification(Notification::success(msg), cx);
        }
    }

    pub fn handle_drop_image_for_fg(
        &mut self,
        paths: &ExternalPaths,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(path) = paths.paths().iter().find(|p| Self::is_supported_raster(p)) else {
            let msg = self.ui_lang.pick(
                "Vui lòng thả file PNG, JPG hoặc WebP",
                "Please drop a PNG, JPG, or WebP image",
            );
            window.push_notification(Notification::warning(msg), cx);
            return;
        };
        self.record_undo();
        let stored = make_relative_if_possible(path, self.project_dir().as_deref());
        self.project.feature_graphic.preview_screenshot_path = Some(stored);
        if let Ok(mut eng) = self.engine.lock() {
            eng.clear_image_cache();
        }
        self.mark_dirty(cx);
        self.schedule_render_all(cx);
        let msg = self.ui_lang.pick("Đã cập nhật ảnh Feature Graphic", "Banner screenshot updated");
        window.push_notification(Notification::success(msg), cx);
    }

    pub fn handle_drop_image_for_icon(
        &mut self,
        paths: &ExternalPaths,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(path) = paths.paths().iter().find(|p| Self::is_supported_icon(p)) else {
            let msg = self.ui_lang.pick(
                "Vui lòng thả file PNG, JPG, WebP hoặc SVG",
                "Please drop a PNG, JPG, WebP, or SVG icon",
            );
            window.push_notification(Notification::warning(msg), cx);
            return;
        };
        self.record_undo();
        let stored = make_relative_if_possible(path, self.project_dir().as_deref());
        self.project.icon.source_path = Some(stored);
        if let Ok(mut eng) = self.engine.lock() {
            eng.clear_image_cache();
        }
        self.mark_dirty(cx);
        self.schedule_render_all(cx);
        let msg = self.ui_lang.pick("Đã cập nhật App Icon nguồn", "Source icon updated");
        window.push_notification(Notification::success(msg), cx);
    }

    pub fn pick_slide_screenshot(
        &mut self,
        localized: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let prompt = self
            .ui_lang
            .pick("Chọn ảnh chụp màn hình (PNG/JPG/WebP)", "Pick screenshot image");
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(prompt.into()),
        });
        let slide_idx = self.selected_slide;
        let locale = self.project.active_locale.clone();
        let win_handle = window.window_handle();
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await
                && let Some(path) = paths.into_iter().next()
            {
                let _ = this.update(cx, |view, cx| {
                    view.record_undo();
                    let stored = make_relative_if_possible(&path, view.project_dir().as_deref());
                    if let Some(slide) = view.project.slides.get_mut(slide_idx) {
                        if localized {
                            slide.localized_screenshots.insert(locale, stored);
                        } else {
                            slide.screenshot_path = Some(stored);
                        }
                        if let Ok(mut eng) = view.engine.lock() {
                            eng.clear_image_cache();
                        }
                        view.mark_dirty(cx);
                        view.schedule_render_all(cx);
                        let _ = win_handle.update(cx, |_, window, cx| {
                            let msg = view
                                .ui_lang
                                .pick("Đã cập nhật ảnh nguồn", "Screenshot updated");
                            window.push_notification(Notification::success(msg), cx);
                        });
                    }
                });
            }
        })
        .detach();
    }

    pub fn pick_feature_screenshot(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let prompt = self.ui_lang.pick(
            "Chọn ảnh xem trước cho Feature Graphic",
            "Pick Feature Graphic screenshot",
        );
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(prompt.into()),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await
                && let Some(path) = paths.into_iter().next()
            {
                let _ = this.update(cx, |view, cx| {
                    view.record_undo();
                    let stored = make_relative_if_possible(&path, view.project_dir().as_deref());
                    view.project.feature_graphic.preview_screenshot_path = Some(stored);
                    if let Ok(mut eng) = view.engine.lock() {
                        eng.clear_image_cache();
                    }
                    view.mark_dirty(cx);
                    view.schedule_render_all(cx);
                });
            }
        })
        .detach();
        let _ = window;
    }

    pub fn pick_icon_source(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let prompt = self
            .ui_lang
            .pick("Chọn App Icon nguồn (PNG/JPG/SVG)", "Pick source App Icon (PNG/JPG/SVG)");
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(prompt.into()),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await
                && let Some(path) = paths.into_iter().next()
            {
                let _ = this.update(cx, |view, cx| {
                    view.record_undo();
                    let stored = make_relative_if_possible(&path, view.project_dir().as_deref());
                    view.project.icon.source_path = Some(stored);
                    if let Ok(mut eng) = view.engine.lock() {
                        eng.clear_image_cache();
                    }
                    view.mark_dirty(cx);
                    view.schedule_render_all(cx);
                });
            }
        })
        .detach();
        let _ = window;
    }

    pub fn pick_output_dir(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let prompt = self.ui_lang.pick("Chọn thư mục xuất", "Pick export directory");
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some(prompt.into()),
        });
        let win_handle = window.window_handle();
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await
                && let Some(path) = paths.into_iter().next()
            {
                let _ = this.update(cx, |view, cx| {
                    view.record_undo();
                    let s = path.to_string_lossy().to_string();
                    view.project.export.output_dir = s.clone();
                    view.syncing_inputs = true;
                    let _ = win_handle.update(cx, |_, window, cx| {
                        view.output_dir_input
                            .update(cx, |st, cx| st.set_value(s, window, cx));
                    });
                    view.syncing_inputs = false;
                    view.mark_dirty(cx);
                });
            }
        })
        .detach();
    }

    pub fn run_export(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_exporting {
            return;
        }
        let init_prog = ExportProgress {
            completed: 0,
            total: shipapp_core::estimate_export_count(&self.project).max(1),
            current_item: self.ui_lang.pick("Đang khởi tạo…", "Preparing…").to_string(),
        };
        self.is_exporting = true;
        self.export_error = None;
        self.export_progress = Some(init_prog.clone());
        if let Ok(mut slot) = self.export_progress_shared.lock() {
            *slot = Some(init_prog);
        }
        cx.notify();

        let project = self.project.clone();
        let project_dir = self.project_dir();
        let engine = self.engine.clone();
        let progress_shared = self.export_progress_shared.clone();
        let progress_poll = self.export_progress_shared.clone();
        let win_handle = window.window_handle();
        let bg_exec = cx.background_executor().clone();

        // Foreground progress polling loop synced with background export
        cx.spawn(async move |this, cx| {
            loop {
                bg_exec.timer(Duration::from_millis(80)).await;
                let snap = progress_poll.lock().ok().and_then(|g| g.clone());
                let keep_going = this
                    .update(cx, |view, cx| {
                        if !view.is_exporting {
                            return false;
                        }
                        if let Some(p) = snap {
                            view.export_progress = Some(p);
                            cx.notify();
                        }
                        true
                    })
                    .unwrap_or(false);
                if !keep_going {
                    break;
                }
            }
        })
        .detach();

        let task = cx.background_executor().spawn(async move {
            let mut guard = engine
                .lock()
                .map_err(|_| anyhow::anyhow!("Render engine lock poisoned"))?;
            export_project(&mut guard, &project, project_dir.as_deref(), |p| {
                if let Ok(mut slot) = progress_shared.lock() {
                    *slot = Some(p);
                }
            })
        });

        cx.spawn(async move |this, cx| {
            let res = task.await;
            let _ = this.update(cx, |view, cx| {
                view.is_exporting = false;
                view.export_progress = None;
                if let Ok(mut slot) = view.export_progress_shared.lock() {
                    *slot = None;
                }
                match res {
                    Ok(summary) => {
                        let count = summary.files_written.len();
                        let ms = summary.elapsed_ms;
                        view.validation = summary.validation.clone();
                        view.last_export_summary = Some(summary);
                        let msg = format_export_complete(view.ui_lang, count, ms);
                        let _ = win_handle.update(cx, |_, window, cx| {
                            window.push_notification(Notification::success(msg), cx);
                        });
                    }
                    Err(err) => {
                        view.export_error = Some(format!("{err}"));
                        let lang = view.ui_lang;
                        let _ = win_handle.update(cx, |_, window, cx| {
                            window.push_notification(
                                crate::ui::helpers::error_notification(format!("{err}"), lang),
                                cx,
                            );
                        });
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn reveal_export_folder(&self, cx: &App) {
        if let Some(summary) = &self.last_export_summary {
            cx.reveal_path(&summary.output_dir);
        } else {
            let p = shipapp_core::resolve_asset_path(
                &self.project.export.output_dir,
                self.project_dir().as_deref(),
            );
            cx.reveal_path(&p);
        }
    }

    pub fn sync_placeholders_for_lang(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let lang = self.ui_lang;
        self.slide_badge_input.update(cx, |s, cx| {
            s.set_placeholder(lang.pick("RA MẮT 2026", "NEW IN 2026"), window, cx);
        });
        self.slide_headline_input.update(cx, |s, cx| {
            s.set_placeholder(lang.pick("Tiêu đề nổi bật…", "Catchy headline…"), window, cx);
        });
        self.slide_subtitle_input.update(cx, |s, cx| {
            s.set_placeholder(
                lang.pick("Mô tả ngắn gọn tính năng…", "Short feature description…"),
                window,
                cx,
            );
        });
        self.fg_badge_input.update(cx, |s, cx| {
            s.set_placeholder(lang.pick("NĂNG SUẤT", "PRODUCTIVITY"), window, cx);
        });
        self.fg_headline_input.update(cx, |s, cx| {
            s.set_placeholder(lang.pick("Tiêu đề banner…", "Banner headline…"), window, cx);
        });
        self.fg_tagline_input.update(cx, |s, cx| {
            s.set_placeholder(lang.pick("Thông điệp ngắn…", "Short tagline…"), window, cx);
        });
        self.template_search_input.update(cx, |s, cx| {
            s.set_placeholder(
                lang.pick(
                    "Tìm mẫu (vd: fintech, tím, sáng)…",
                    "Search templates (e.g. fintech, dark, light)…",
                ),
                window,
                cx,
            );
        });
        self.custom_template_name_input.update(cx, |s, cx| {
            s.set_placeholder(lang.pick("Tên mẫu của bạn…", "Your preset name…"), window, cx);
        });
        self.overlay_text_input.update(cx, |s, cx| {
            s.set_placeholder(
                lang.pick("Nội dung nhãn / giá trị…", "Badge text / value…"),
                window,
                cx,
            );
        });
        self.overlay_subtext_input.update(cx, |s, cx| {
            s.set_placeholder(lang.pick("Nhãn phụ…", "Sub-label…"), window, cx);
        });
    }

    pub fn set_ui_lang(&mut self, lang: UiLang, window: &mut Window, cx: &mut Context<Self>) {
        if self.ui_lang != lang {
            self.ui_lang = lang;
            self.sync_placeholders_for_lang(window, cx);
            let _ = save_ui_lang(lang);
            cx.notify();
        }
    }

    pub fn switch_locale(&mut self, code: String, window: &mut Window, cx: &mut Context<Self>) {
        if self.project.active_locale == code {
            return;
        }
        self.project.active_locale = code;
        self.sync_controls_from_model(window, cx);
        self.schedule_render_all(cx);
        cx.notify();
    }

    pub fn add_locale_with_starter(
        &mut self,
        code: &str,
        name: &str,
        switch: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let code = code.trim();
        if code.is_empty() {
            return;
        }
        self.record_undo();
        self.project.ensure_locale_with_starter(code, name);
        if switch {
            self.project.active_locale = code.to_string();
        }
        self.sync_controls_from_model(window, cx);
        self.mark_dirty(cx);
        self.schedule_render_all(cx);
    }

    pub fn add_locale_pack(
        &mut self,
        codes: &[&str],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.record_undo();
        let mut added = 0usize;
        for &code in codes {
            let existed = self.project.locales.iter().any(|l| l.code == code);
            if let Some(spec) = find_store_locale(code) {
                self.project
                    .ensure_locale_with_starter(spec.code, spec.native_name);
            } else {
                self.project.ensure_locale_with_starter(code, code);
            }
            if !existed {
                added += 1;
            }
        }
        self.sync_controls_from_model(window, cx);
        self.mark_dirty(cx);
        self.refresh_validation(cx);
        self.schedule_render_all(cx);
        let msg = if added > 0 {
            format!("+{added} {}", self.ui_lang.pick("ngôn ngữ đã thêm", "locales added"))
        } else {
            self.ui_lang
                .pick("Các ngôn ngữ trong gói đã có sẵn", "All locales in pack already added")
                .to_string()
        };
        window.push_notification(Notification::success(msg), cx);
    }

    pub fn fill_starter_for_active_locale(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.record_undo();
        let loc = self.project.active_locale.clone();
        self.project.fill_starter_copy_for_locale(&loc);
        self.sync_controls_from_model(window, cx);
        self.mark_dirty(cx);
        self.schedule_render_all(cx);
    }

    pub fn select_recommended_targets(&mut self, cx: &mut Context<Self>) {
        self.record_undo();
        self.project.enabled_targets = vec![
            DeviceTarget::IosPhone63,
            DeviceTarget::IosPhone69,
            DeviceTarget::PlayPhonePortrait,
        ];
        self.mark_dirty(cx);
    }

    // -----------------------------------------------------------------------
    // 100+ Template Catalog & Custom Template Library
    // -----------------------------------------------------------------------

    pub fn custom_templates_all(&self) -> Vec<DesignTemplate> {
        merge_custom_templates(&self.project.custom_templates, &self.user_templates)
    }

    pub fn all_templates(&self) -> Vec<DesignTemplate> {
        let mut all = self.custom_templates_all();
        all.extend(self.built_in_templates.iter().cloned());
        all
    }

    pub fn filtered_templates(&self) -> Vec<DesignTemplate> {
        let q = self.template_search_query.trim().to_lowercase();
        let active_lang = self.ui_lang;
        let all = self.all_templates();
        all.into_iter()
            .filter(|tpl| {
                if let Some(cat) = self.template_category_filter {
                    if cat == TemplateCategory::Custom {
                        if !tpl.is_custom {
                            return false;
                        }
                    } else if tpl.category != cat {
                        return false;
                    }
                }
                if let Some(want_light) = self.template_tone_filter
                    && tpl.is_light() != want_light
                {
                    return false;
                }
                if !q.is_empty() {
                    let hay = format!(
                        "{} {} {} {} {} {} {}",
                        tpl.name_vi,
                        tpl.name_en,
                        tpl.category.label(UiLang::Vi),
                        tpl.category.label(UiLang::En),
                        tpl.category.label(active_lang),
                        tpl.layout.label(UiLang::Vi),
                        tpl.layout.label(active_lang),
                    )
                    .to_lowercase();
                    if !hay.contains(&q) {
                        return false;
                    }
                }
                true
            })
            .collect()
    }

    pub fn apply_template_to_slide(
        &mut self,
        tpl: &DesignTemplate,
        slide_idx: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.record_undo();
        if let Some(slide) = self.project.slides.get_mut(slide_idx) {
            tpl.apply_to_slide(slide);
            self.selected_slide = slide_idx;
            self.selected_overlay = None;
            self.sync_controls_from_model(window, cx);
            self.mark_dirty(cx);
            self.schedule_render_all(cx);
        }
    }

    pub fn apply_template_to_all(
        &mut self,
        tpl: &DesignTemplate,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.record_undo();
        tpl.apply_to_all(&mut self.project);
        self.selected_overlay = None;
        self.sync_controls_from_model(window, cx);
        self.mark_dirty(cx);
        self.schedule_render_all(cx);
    }

    pub fn save_current_slide_as_custom_template(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(slide) = self.project.slides.get(self.selected_slide).cloned() else {
            return;
        };
        let raw_name = self.custom_template_name_input.read(cx).value().to_string();
        let name = if raw_name.trim().is_empty() {
            format!(
                "{} #{}",
                self.ui_lang.pick("Mẫu của tôi", "My Preset"),
                self.custom_templates_all().len() + 1
            )
        } else {
            raw_name.trim().to_string()
        };
        let tpl = DesignTemplate::from_slide(name.clone(), TemplateCategory::Custom, &slide);
        self.record_undo();
        self.project.custom_templates.insert(0, tpl.clone());
        self.user_templates.insert(0, tpl);
        let _ = save_user_templates(&self.user_templates);
        self.syncing_inputs = true;
        self.custom_template_name_input
            .update(cx, |s, cx| s.set_value("", window, cx));
        self.syncing_inputs = false;
        self.mark_dirty(cx);
        window.push_notification(
            Notification::success(format!(
                "{}: {name}",
                self.ui_lang
                    .pick("Đã lưu mẫu tự thiết kế", "Saved custom template")
            )),
            cx,
        );
    }

    pub fn duplicate_template_as_custom(
        &mut self,
        tpl: &DesignTemplate,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.record_undo();
        let mut custom = tpl.clone();
        custom.id = shipapp_core::next_overlay_id("custom");
        custom.is_custom = true;
        custom.category = TemplateCategory::Custom;
        custom.name_vi = format!("{} (Tùy biến)", tpl.name_vi);
        custom.name_en = format!("{} (Custom)", tpl.name_en);
        if let Some(slide) = self.project.slides.get_mut(self.selected_slide) {
            custom.apply_to_slide(slide);
        }
        self.project.custom_templates.insert(0, custom.clone());
        self.user_templates.insert(0, custom);
        let _ = save_user_templates(&self.user_templates);
        self.selected_overlay = self
            .project
            .slides
            .get(self.selected_slide)
            .and_then(|s| (!s.overlays.is_empty()).then_some(0));
        self.sync_controls_from_model(window, cx);
        self.mark_dirty(cx);
        self.schedule_render_all(cx);
        window.push_notification(
            Notification::success(self.ui_lang.pick(
                "Đã sao chép sang Mẫu tự thiết kế để tùy chỉnh",
                "Duplicated to Custom Templates for editing",
            )),
            cx,
        );
    }

    pub fn delete_custom_template(&mut self, id: &str, cx: &mut Context<Self>) {
        self.record_undo();
        self.project.custom_templates.retain(|t| t.id != id);
        self.user_templates.retain(|t| t.id != id);
        let _ = save_user_templates(&self.user_templates);
        self.mark_dirty(cx);
    }

    // -----------------------------------------------------------------------
    // Overlay Layers & Slide Reordering
    // -----------------------------------------------------------------------

    pub fn add_overlay_at(
        &mut self,
        preset: OverlayPreset,
        nx: f32,
        ny: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.record_undo();
        let lang = self.ui_lang;
        if let Some(slide) = self.project.slides.get_mut(self.selected_slide) {
            let accent = slide.background.accent_color();
            let dark_bg = !slide.background.is_light_surface();
            let ov = preset.to_overlay(nx, ny, accent, dark_bg, lang);
            slide.overlays.push(ov);
            self.selected_overlay = Some(slide.overlays.len() - 1);
            self.screenshot_inspector_tab = ScreenshotInspectorTab::Layers;
            self.sync_controls_from_model(window, cx);
            self.mark_dirty(cx);
            self.schedule_render_all(cx);
        }
    }

    pub fn select_overlay(
        &mut self,
        idx: Option<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.selected_overlay = idx;
        if idx.is_some() {
            self.screenshot_inspector_tab = ScreenshotInspectorTab::Layers;
        }
        self.sync_controls_from_model(window, cx);
        cx.notify();
    }

    pub fn delete_overlay(
        &mut self,
        idx: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.record_undo();
        if let Some(slide) = self.project.slides.get_mut(self.selected_slide)
            && idx < slide.overlays.len()
        {
            slide.overlays.remove(idx);
            self.selected_overlay = if slide.overlays.is_empty() {
                None
            } else {
                Some(idx.min(slide.overlays.len() - 1))
            };
            self.sync_controls_from_model(window, cx);
            self.mark_dirty(cx);
            self.schedule_render_all(cx);
        }
    }

    pub fn duplicate_overlay(
        &mut self,
        idx: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.record_undo();
        if let Some(slide) = self.project.slides.get_mut(self.selected_slide)
            && let Some(orig) = slide.overlays.get(idx).cloned()
        {
            let mut copy = orig;
            copy.id = shipapp_core::next_overlay_id("ov");
            copy.x = (copy.x + 0.04).clamp(0.06, 0.94);
            copy.y = (copy.y + 0.04).clamp(0.06, 0.94);
            slide.overlays.push(copy);
            self.selected_overlay = Some(slide.overlays.len() - 1);
            self.sync_controls_from_model(window, cx);
            self.mark_dirty(cx);
            self.schedule_render_all(cx);
        }
    }

    pub fn move_overlay_z(
        &mut self,
        idx: usize,
        forward: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let len = self
            .project
            .slides
            .get(self.selected_slide)
            .map(|s| s.overlays.len())
            .unwrap_or(0);
        let target_idx = if forward && idx + 1 < len {
            idx + 1
        } else if !forward && idx > 0 && idx < len {
            idx - 1
        } else {
            return;
        };
        self.record_undo();
        if let Some(slide) = self.project.slides.get_mut(self.selected_slide) {
            slide.overlays.swap(idx, target_idx);
            self.selected_overlay = Some(target_idx);
            self.sync_controls_from_model(window, cx);
            self.mark_dirty(cx);
            self.schedule_render_all(cx);
        }
    }

    pub fn pick_overlay_sticker_image(
        &mut self,
        ov_idx: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(
                self.ui_lang
                    .pick("Chọn ảnh sticker PNG/JPG/WebP/SVG", "Select sticker image")
                    .into(),
            ),
        });
        let base_dir = self.project_dir();
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let stored = make_relative_if_possible(&path, base_dir.as_deref());
            let _ = this.update(cx, |view, cx| {
                view.record_undo();
                if let Some(OverlayContent::ImageSticker { path: p }) = view
                    .project
                    .slides
                    .get_mut(view.selected_slide)
                    .and_then(|s| s.overlays.get_mut(ov_idx))
                    .map(|o| &mut o.content)
                {
                    *p = stored;
                    view.mark_dirty(cx);
                    view.schedule_render_all(cx);
                }
            });
        })
        .detach();
    }

    pub fn reorder_slide(
        &mut self,
        from: usize,
        to: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let len = self.project.slides.len();
        if from == to || from >= len || to >= len {
            return;
        }
        self.record_undo();
        let moved = self.project.slides.remove(from);
        self.project.slides.insert(to, moved);
        self.selected_slide = to;
        self.selected_overlay = None;
        self.sync_controls_from_model(window, cx);
        self.mark_dirty(cx);
        self.schedule_render_all(cx);
    }

    // -----------------------------------------------------------------------
    // Interactive Canvas Drag-and-Drop Coordinates & Snapping
    // -----------------------------------------------------------------------

    pub fn normalized_drop_point(&self, window: &Window) -> (f32, f32) {
        let Some(bounds) = self.canvas_bounds.get() else {
            return (0.5, 0.5);
        };
        let bw: f32 = bounds.size.width.into();
        let bh: f32 = bounds.size.height.into();
        if bw <= 1.0 || bh <= 1.0 {
            return (0.5, 0.5);
        }
        let mp = window.mouse_position();
        let ox: f32 = bounds.origin.x.into();
        let oy: f32 = bounds.origin.y.into();
        let mx: f32 = mp.x.into();
        let my: f32 = mp.y.into();
        let nx = ((mx - ox) / bw).clamp(0.08, 0.92);
        let ny = ((my - oy) / bh).clamp(0.06, 0.94);
        (nx, ny)
    }

    pub fn handle_canvas_drag_move(
        &mut self,
        drag: &DraggedCanvasTarget,
        ev: &DragMoveEvent<DraggedCanvasTarget>,
        cx: &mut Context<Self>,
    ) {
        let Some(bounds) = self.canvas_bounds.get() else {
            return;
        };
        let bw: f32 = bounds.size.width.into();
        let bh: f32 = bounds.size.height.into();
        if bw <= 1.0 || bh <= 1.0 {
            return;
        }
        let ox: f32 = bounds.origin.x.into();
        let oy: f32 = bounds.origin.y.into();
        let mx: f32 = ev.event.position.x.into();
        let my: f32 = ev.event.position.y.into();
        let nx = ((mx - ox) / bw).clamp(0.05, 0.95);
        let ny = ((my - oy) / bh).clamp(0.04, 0.96);

        if self.active_drag_target != Some(drag.target) {
            self.active_drag_target = Some(drag.target);
            self.drag_undo_recorded = false;
            self.drag_start_pointer = Some((nx, ny));
        }
        if !self.drag_undo_recorded {
            self.record_undo();
            self.drag_undo_recorded = true;
        }
        let (sx, sy) = self.drag_start_pointer.unwrap_or((nx, ny));
        let dx = nx - sx;
        let dy = ny - sy;

        self.snap_guide_x = None;
        self.snap_guide_y = None;

        if let Some(slide) = self.project.slides.get_mut(self.selected_slide) {
            match drag.target {
                CanvasDragTarget::Overlay(ov_idx) => {
                    if let Some(ov) = slide.overlays.get_mut(ov_idx) {
                        let (snapped_x, gx) = snap_axis(nx);
                        let (snapped_y, gy) = snap_axis(ny);
                        ov.x = snapped_x;
                        ov.y = snapped_y;
                        self.snap_guide_x = gx;
                        self.snap_guide_y = gy;
                        self.selected_overlay = Some(ov_idx);
                    }
                }
                CanvasDragTarget::Device => {
                    let raw_ox = (drag.start_offset_x + dx).clamp(-0.24, 0.24);
                    let raw_oy = (drag.start_offset_y + dy).clamp(-0.12, 0.16);
                    if raw_ox.abs() <= 0.015 {
                        slide.device_offset_x = 0.0;
                        self.snap_guide_x = Some(0.5);
                    } else {
                        slide.device_offset_x = raw_ox;
                    }
                    slide.device_offset_y = raw_oy;
                }
                CanvasDragTarget::TextBlock => {
                    let raw_ty = (drag.start_offset_y + dy).clamp(-0.08, 0.25);
                    if raw_ty.abs() <= 0.012 {
                        slide.text_offset_y = 0.0;
                        self.snap_guide_y = Some(0.14);
                    } else {
                        slide.text_offset_y = raw_ty;
                    }
                }
            }
        }
        self.dirty = true;
        self.schedule_drag_preview_render(cx);
        cx.notify();
    }

    pub fn schedule_drag_preview_render(&mut self, cx: &mut Context<Self>) {
        self.drag_render_gen = self.drag_render_gen.wrapping_add(1);
        let gen_id = self.drag_render_gen;
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(90))
                .await;
            let _ = this.update(cx, |view, cx| {
                if view.drag_render_gen == gen_id {
                    view.schedule_render_all(cx);
                }
            });
        })
        .detach();
    }

    pub fn finish_canvas_drag(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.active_drag_target.is_some() {
            self.active_drag_target = None;
            self.drag_undo_recorded = false;
            self.drag_start_pointer = None;
            self.snap_guide_x = None;
            self.snap_guide_y = None;
            self.sync_controls_from_model(window, cx);
            self.mark_dirty(cx);
            self.schedule_render_all(cx);
        }
    }

    pub fn render_canvas_image(
        &self,
        img_opt: Option<&Arc<RenderImage>>,
        width_px: f32,
        height_px: f32,
    ) -> impl IntoElement {
        if let Some(im) = img_opt {
            div()
                .w(px(width_px))
                .h(px(height_px))
                .flex()
                .items_center()
                .justify_center()
                .overflow_hidden()
                .child(
                    gpui_kit::img(im.clone())
                        .w(px(width_px))
                        .h(px(height_px))
                        .object_fit(ObjectFit::Contain),
                )
        } else {
            div()
                .w(px(width_px))
                .h(px(height_px))
                .rounded_xl()
                .bg(gpui_kit::rgba(0x1f293760))
                .flex()
                .items_center()
                .justify_center()
                .text_xs()
                .child(self.ui_lang.pick("Đang dựng xem trước…", "Rendering preview…"))
        }
    }
    pub fn sync_ai_inputs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.syncing_inputs = true;
        self.ai_api_key_input
            .update(cx, |s, cx| s.set_value(self.ai_config.api_key.clone(), window, cx));
        self.ai_base_url_input
            .update(cx, |s, cx| s.set_value(self.ai_config.base_url.clone(), window, cx));
        self.ai_model_input
            .update(cx, |s, cx| s.set_value(self.ai_config.model.clone(), window, cx));
        self.ai_image_api_key_input.update(cx, |s, cx| {
            s.set_value(
                self.ai_config.image_api_key.clone().unwrap_or_default(),
                window,
                cx,
            )
        });
        self.ai_image_model_input.update(cx, |s, cx| {
            s.set_value(self.ai_config.effective_image_model(), window, cx)
        });
        self.syncing_inputs = false;
    }

    pub fn set_ai_provider(
        &mut self,
        provider: AiProviderKind,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.ai_config.provider = provider;
        self.ai_config.base_url = provider.default_base_url().to_string();
        self.ai_config.model = provider.default_model().to_string();
        if self.ai_config.image_provider.is_none() {
            self.ai_config.image_model = provider.default_image_model().to_string();
        }
        self.ai_error = None;
        self.sync_ai_inputs(window, cx);
        cx.notify();
    }

    pub fn set_ai_image_provider(
        &mut self,
        opt: Option<AiProviderKind>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.ai_config.image_provider = opt;
        let eff = self.ai_config.effective_image_provider();
        self.ai_config.image_model = eff.default_image_model().to_string();
        self.sync_ai_inputs(window, cx);
        cx.notify();
    }

    pub fn save_ai_settings(&mut self, cx: &mut Context<Self>) {
        self.ai_config.normalize();
        shipapp_ai::global_router().update_config(self.ai_config.clone());
        if let Some(ref gw) = self.ai_gateway_handle {
            gw.update_config(self.ai_config.clone());
        }
        match shipapp_ai::save_ai_config(&self.ai_config) {
            Ok(path) => {
                self.ai_error = None;
                self.ai_status_message = Some(format!("Saved AI config to {}", path.display()));
            }
            Err(err) => {
                self.ai_status_message = None;
                self.ai_error = Some(err.to_string());
            }
        }
        cx.notify();
    }

    pub fn test_ai_connection(&mut self, cx: &mut Context<Self>) {
        if self.ai_busy {
            return;
        }
        self.ai_config.normalize();
        let cfg = self.ai_config.clone();
        self.ai_busy = true;
        self.ai_busy_label = "Testing…".to_string();
        self.ai_error = None;
        self.ai_status_message = None;
        cx.notify();

        let task = cx.background_executor().spawn(async move {
            let client = AiClient::new(cfg);
            shipapp_ai::block_on(client.test_connection())
        });
        cx.spawn(async move |this, cx| {
            let res = task.await;
            let _ = this.update(cx, |view, cx| {
                view.ai_busy = false;
                match res {
                    Ok(msg) => {
                        view.ai_status_message = Some(msg.clone());
                        view.ai_last_output = Some(msg);
                    }
                    Err(err) => {
                        view.ai_error = Some(err.to_string());
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn ai_app_description(&self, cx: &App) -> String {
        let raw = self.ai_app_desc_input.read(cx).value().to_string();
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            format!("{} — cross-platform mobile app", self.project.app_name)
        } else {
            trimmed.to_string()
        }
    }

    pub fn run_ai_aso_copy(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.ai_busy {
            return;
        }
        self.ai_config.normalize();
        let cfg = self.ai_config.clone();
        let locale = self.project.active_locale.clone();
        let req = shipapp_ai::AsoCopyRequest {
            app_name: self.project.app_name.clone(),
            app_description: self.ai_app_description(cx),
            locale: locale.clone(),
            slide_count: self.project.slides.len(),
            tone: self.ai_tone.clone(),
            keywords_hint: None,
        };
        self.ai_busy = true;
        self.ai_busy_label = "Generating ASO…".to_string();
        self.ai_error = None;
        self.ai_status_message = None;
        cx.notify();

        let task = cx.background_executor().spawn(async move {
            let client = AiClient::new(cfg);
            shipapp_ai::block_on(shipapp_ai::generate_aso_copy(&client, &req))
        });
        cx.spawn_in(window, async move |this, cx| {
            let res = task.await;
            let _ = this.update_in(cx, |view, window, cx| {
                view.ai_busy = false;
                match res {
                    Ok(copy) => {
                        view.record_undo();
                        shipapp_ai::apply_aso_copy_to_project(&mut view.project, &locale, &copy);
                        view.ai_status_message = Some(format!(
                            "Applied ASO copy for {} slides + Feature Graphic ({locale}).",
                            copy.slides.len()
                        ));
                        view.ai_last_output = serde_json::to_string_pretty(&copy).ok();
                        view.sync_controls_from_model(window, cx);
                        view.mark_dirty(cx);
                        view.schedule_render_all(cx);
                    }
                    Err(err) => {
                        view.ai_error = Some(err.to_string());
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn run_ai_translate(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.ai_busy {
            return;
        }
        self.ai_config.normalize();
        let selector = match self.ai_translate_pack {
            0 => "project",
            1 => "global_top5",
            2 => "americas",
            3 => "europe",
            4 => "east_asia",
            5 => "sea",
            _ => "all_32",
        };
        let targets = shipapp_ai::expand_locale_selector(selector, &self.project);
        let source = self.project.active_locale.clone();
        let project_snap = self.project.clone();
        let cfg = self.ai_config.clone();

        self.ai_busy = true;
        self.ai_busy_label = format!("Translating ({})…", targets.len());
        self.ai_error = None;
        self.ai_status_message = None;
        cx.notify();

        let task = cx.background_executor().spawn(async move {
            let client = AiClient::new(cfg);
            shipapp_ai::block_on(shipapp_ai::translate_project_locales(
                &client,
                &project_snap,
                &source,
                &targets,
            ))
        });
        cx.spawn_in(window, async move |this, cx| {
            let res = task.await;
            let _ = this.update_in(cx, |view, window, cx| {
                view.ai_busy = false;
                match res {
                    Ok(tr) => {
                        view.record_undo();
                        let count =
                            shipapp_ai::apply_translations_to_project(&mut view.project, &tr, true);
                        let keys: Vec<String> = tr.translations.keys().cloned().collect();
                        view.ai_status_message = Some(format!(
                            "Translated and applied {count} locales: {}",
                            keys.join(", ")
                        ));
                        view.ai_last_output = serde_json::to_string_pretty(&tr).ok();
                        view.sync_controls_from_model(window, cx);
                        view.mark_dirty(cx);
                        view.schedule_render_all(cx);
                    }
                    Err(err) => {
                        view.ai_error = Some(err.to_string());
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn run_ai_seo_pack(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.ai_busy {
            return;
        }
        self.ai_config.normalize();
        let with_images = self.ai_pack_with_images && self.ai_config.is_image_ready();
        let selector = match self.ai_translate_pack {
            0 => "project",
            1 => "global_top5",
            2 => "americas",
            3 => "europe",
            4 => "east_asia",
            5 => "sea",
            _ => "all_32",
        };
        let targets = shipapp_ai::expand_locale_selector(selector, &self.project);
        let proj_dir = self.project_dir();
        let assets_root = proj_dir
            .clone()
            .unwrap_or_else(|| PathBuf::from(&self.project.export.output_dir));
        let req = shipapp_ai::LocalizedPackRequest {
            app_name: self.project.app_name.clone(),
            app_description: self.ai_app_description(cx),
            locales: targets.clone(),
            slide_count: self.project.slides.len(),
            tone: self.ai_tone.clone(),
            keywords_hint: None,
            whats_new_hint: None,
            generate_images: with_images,
            image_style_hint: None,
            image_targets: vec!["slide_bg".into(), "feature_bg".into()],
            slide_indices: vec![0],
            apply_slide_bg_to_all_slides: true,
        };
        let cfg = self.ai_config.clone();

        self.ai_busy = true;
        self.ai_busy_label = if with_images {
            format!("SEO Pack + Img ({})…", targets.len())
        } else {
            format!("SEO Pack ({})…", targets.len())
        };
        self.ai_error = None;
        self.ai_status_message = None;
        cx.notify();

        let task = cx.background_executor().spawn(async move {
            let client = AiClient::new(cfg);
            shipapp_ai::block_on(shipapp_ai::generate_localized_store_pack(
                &client,
                &req,
                Some(&assets_root),
            ))
        });
        cx.spawn_in(window, async move |this, cx| {
            let res = task.await;
            let _ = this.update_in(cx, |view, window, cx| {
                view.ai_busy = false;
                match res {
                    Ok(pack) => {
                        view.record_undo();
                        let pdir = view.project_dir();
                        let count = shipapp_ai::apply_localized_pack_to_project(
                            &mut view.project,
                            &pack,
                            pdir.as_deref(),
                            true,
                        );
                        let img_count: usize = pack
                            .locales
                            .values()
                            .map(|e| {
                                e.generated_images.slide_backgrounds.len()
                                    + usize::from(e.generated_images.feature_background.is_some())
                            })
                            .sum();
                        if img_count > 0
                            && let Ok(mut eng) = view.engine.lock()
                        {
                            eng.clear_image_cache();
                        }
                        let keys: Vec<String> = pack.locales.keys().cloned().collect();
                        view.ai_status_message = Some(format!(
                            "Applied SEO pack for {count} locale(s) ({img_count} AI images): {}",
                            keys.join(", ")
                        ));
                        view.ai_last_output = serde_json::to_string_pretty(&pack).ok();
                        view.sync_controls_from_model(window, cx);
                        view.mark_dirty(cx);
                        view.schedule_render_all(cx);
                    }
                    Err(err) => {
                        view.ai_error = Some(err.to_string());
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn run_ai_suggest_design(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.ai_busy {
            return;
        }
        self.ai_config.normalize();
        let cfg = self.ai_config.clone();
        let templates = self.built_in_templates.clone();
        let req = shipapp_ai::DesignSuggestRequest {
            app_name: self.project.app_name.clone(),
            app_description: self.ai_app_description(cx),
            slide_count: self.project.slides.len(),
            prefer_dark: self.ai_design_tone_pref,
        };
        self.ai_busy = true;
        self.ai_busy_label = "Designing…".to_string();
        self.ai_error = None;
        self.ai_status_message = None;
        cx.notify();

        let task = cx.background_executor().spawn(async move {
            let client = AiClient::new(cfg);
            shipapp_ai::block_on(shipapp_ai::suggest_design_plan(
                &client, &req, &templates,
            ))
        });
        cx.spawn_in(window, async move |this, cx| {
            let res = task.await;
            let _ = this.update_in(cx, |view, window, cx| {
                view.ai_busy = false;
                match res {
                    Ok(suggestion) => {
                        view.record_undo();
                        let tpls = view.built_in_templates.clone();
                        let tid = shipapp_ai::apply_design_suggestion_to_project(
                            &mut view.project,
                            &suggestion,
                            &tpls,
                        );
                        view.ai_status_message = Some(format!(
                            "Applied AI design (template: {tid}). {}",
                            suggestion.rationale
                        ));
                        view.ai_last_output = serde_json::to_string_pretty(&suggestion).ok();
                        view.sync_controls_from_model(window, cx);
                        view.mark_dirty(cx);
                        view.schedule_render_all(cx);
                    }
                    Err(err) => {
                        view.ai_error = Some(err.to_string());
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn run_ai_generate_image(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.ai_busy {
            return;
        }
        self.ai_config.normalize();
        let cfg = self.ai_config.clone();
        let prompt = self.ai_image_prompt_input.read(cx).value().to_string();
        if prompt.trim().is_empty() {
            self.ai_error = Some("Enter an image prompt first.".to_string());
            cx.notify();
            return;
        }
        let target_kind = match self.ai_image_target {
            0 => ImageTargetKind::SlideBackground,
            1 => ImageTargetKind::FeatureGraphicBackground,
            _ => ImageTargetKind::AppIcon,
        };
        let slide_idx = self.selected_slide;
        let locale_only = self.ai_image_locale_only;
        let active_loc = self.project.active_locale.clone();
        let base_dir = self
            .project_dir()
            .unwrap_or_else(|| PathBuf::from(&self.project.export.output_dir));
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let out_path = if locale_only && !matches!(target_kind, ImageTargetKind::AppIcon) {
            base_dir
                .join("ai_assets")
                .join(&active_loc)
                .join(format!("{}_{ts}.png", target_kind.code()))
        } else {
            base_dir
                .join("ai_assets")
                .join(format!("{}_{ts}.png", target_kind.code()))
        };

        self.ai_busy = true;
        self.ai_busy_label = "Generating image…".to_string();
        self.ai_error = None;
        self.ai_status_message = None;
        cx.notify();

        let task = cx.background_executor().spawn(async move {
            let client = AiClient::new(cfg);
            shipapp_ai::block_on(shipapp_ai::generate_store_image(
                &client,
                target_kind,
                &prompt,
                &out_path,
            ))
        });
        cx.spawn_in(window, async move |this, cx| {
            let res = task.await;
            let _ = this.update_in(cx, |view, window, cx| {
                view.ai_busy = false;
                match res {
                    Ok(gen_file) => {
                        view.record_undo();
                        let stored = make_relative_if_possible(
                            std::path::Path::new(&gen_file.path),
                            view.project_dir().as_deref(),
                        );
                        match target_kind {
                            ImageTargetKind::SlideBackground => {
                                if let Some(s) = view.project.slides.get_mut(slide_idx) {
                                    if locale_only {
                                        s.localized_background_images
                                            .insert(active_loc.clone(), stored);
                                    } else {
                                        s.background_image_path = Some(stored);
                                    }
                                }
                            }
                            ImageTargetKind::FeatureGraphicBackground => {
                                if locale_only {
                                    view.project
                                        .feature_graphic
                                        .localized_background_images
                                        .insert(active_loc.clone(), stored);
                                } else {
                                    view.project.feature_graphic.background_image_path =
                                        Some(stored);
                                }
                            }
                            ImageTargetKind::AppIcon => {
                                view.project.icon.source_path = Some(stored);
                            }
                        }
                        if let Ok(mut eng) = view.engine.lock() {
                            eng.clear_image_cache();
                        }
                        let scope_tag = if locale_only
                            && !matches!(target_kind, ImageTargetKind::AppIcon)
                        {
                            format!(" [{active_loc}]")
                        } else {
                            String::new()
                        };
                        view.ai_status_message = Some(format!(
                            "Generated {}{scope_tag} ({} KB) → {}",
                            gen_file.target,
                            gen_file.bytes / 1024,
                            gen_file.path
                        ));
                        view.ai_last_output = serde_json::to_string_pretty(&gen_file).ok();
                        view.sync_controls_from_model(window, cx);
                        view.mark_dirty(cx);
                        view.schedule_render_all(cx);
                    }
                    Err(err) => {
                        view.ai_error = Some(err.to_string());
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn clear_ai_background_for_target(&mut self, cx: &mut Context<Self>) {
        self.record_undo();
        let loc = self.project.active_locale.clone();
        match self.ai_image_target {
            0 => {
                if let Some(s) = self.project.slides.get_mut(self.selected_slide)
                    && s.localized_background_images.remove(&loc).is_none()
                {
                    s.background_image_path = None;
                }
            }
            1 => {
                if self
                    .project
                    .feature_graphic
                    .localized_background_images
                    .remove(&loc)
                    .is_none()
                {
                    self.project.feature_graphic.background_image_path = None;
                }
            }
            _ => {
                self.project.icon.source_path = None;
            }
        }
        if let Ok(mut eng) = self.engine.lock() {
            eng.clear_image_cache();
        }
        self.ai_status_message = Some("Cleared AI background image.".to_string());
        self.mark_dirty(cx);
        self.schedule_render_all(cx);
    }
}

impl Render for ShipAppView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (bg, fg) = {
            let t = cx.theme();
            (t.background, t.foreground)
        };
        let body = match self.active_tab {
            ActiveTab::Projects => {
                projects_view::render_projects_view(self, cx).into_any_element()
            }
            ActiveTab::Screenshots => {
                screenshots_view::render_screenshots_view(self, cx).into_any_element()
            }
            ActiveTab::FeatureGraphic => {
                feature_graphic_view::render_feature_graphic_view(self, cx).into_any_element()
            }
            ActiveTab::AppIcon => icon_view::render_icon_view(self, cx).into_any_element(),
            ActiveTab::Export => export_view::render_export_view(self, cx).into_any_element(),
            ActiveTab::AiStudio => ai_view::render_ai_view(self, cx).into_any_element(),
            ActiveTab::McpConfig => mcp_view::render_mcp_view(self, cx).into_any_element(),
        };

        div()
            .id("shipapp-root")
            .key_context("ShipApp")
            .track_focus(&self.focus_handle)
            .size_full()
            .flex()
            .flex_col()
            .bg(bg)
            .text_color(fg)
            .overflow_hidden()
            .on_action(cx.listener(|this, _: &UndoAction, window, cx| {
                this.perform_undo(window, cx);
            }))
            .on_action(cx.listener(|this, _: &RedoAction, window, cx| {
                this.perform_redo(window, cx);
            }))
            .on_action(cx.listener(|this, _: &SaveAction, window, cx| {
                this.action_save_project(window, cx);
            }))
            .on_action(cx.listener(|this, _: &SaveAsAction, window, cx| {
                this.action_save_project_as(window, cx);
            }))
            .on_action(cx.listener(|this, _: &OpenAction, window, cx| {
                this.action_open_project(window, cx);
            }))
            .on_action(cx.listener(|this, _: &NewAction, window, cx| {
                this.action_new_project(window, cx);
            }))
            .on_action(cx.listener(|this, _: &ExportAction, _, cx| {
                this.active_tab = ActiveTab::Export;
                this.refresh_validation(cx);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &AddSlideAction, window, cx| {
                this.add_slide_action(window, cx);
            }))
            .on_action(cx.listener(|this, _: &DuplicateSlideAction, window, cx| {
                this.duplicate_selected_slide(window, cx);
            }))
            .on_action(cx.listener(|this, _: &PrevSlideAction, window, cx| {
                if this.selected_slide > 0 {
                    this.select_slide(this.selected_slide - 1, window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &NextSlideAction, window, cx| {
                if this.selected_slide + 1 < this.project.slides.len() {
                    this.select_slide(this.selected_slide + 1, window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &TabScreenshotsAction, _, cx| {
                this.active_tab = ActiveTab::Screenshots;
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &TabFeatureGraphicAction, _, cx| {
                this.active_tab = ActiveTab::FeatureGraphic;
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &TabAppIconAction, _, cx| {
                this.active_tab = ActiveTab::AppIcon;
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &TabExportAction, _, cx| {
                this.active_tab = ActiveTab::Export;
                this.refresh_validation(cx);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &TabAiStudioAction, _, cx| {
                this.active_tab = ActiveTab::AiStudio;
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &TabMcpAction, _, cx| {
                this.active_tab = ActiveTab::McpConfig;
                this.refresh_mcp_auth_status(cx);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &TabProjectsAction, _, cx| {
                this.active_tab = ActiveTab::Projects;
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ZoomInAction, _, cx| {
                this.zoom_in(cx);
            }))
            .on_action(cx.listener(|this, _: &ZoomOutAction, _, cx| {
                this.zoom_out(cx);
            }))
            .on_action(cx.listener(|this, _: &ZoomResetAction, _, cx| {
                this.zoom_reset(cx);
            }))
            .on_action(cx.listener(|this, _: &ToggleStorefrontAction, _, cx| {
                this.stage_mode = match this.stage_mode {
                    StageMode::Editor => StageMode::StorefrontAppStore,
                    StageMode::StorefrontAppStore => StageMode::StorefrontGooglePlay,
                    StageMode::StorefrontGooglePlay => StageMode::TemplateGallery,
                    StageMode::TemplateGallery => StageMode::Editor,
                };
                this.schedule_render_all(cx);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ToggleThemeAction, window, cx| {
                this.toggle_theme(window, cx);
            }))
            .on_action(cx.listener(|this, _: &ToggleLangAction, window, cx| {
                this.set_ui_lang(this.ui_lang.next(), window, cx);
            }))
            .on_drop(cx.listener(|this, _: &DraggedCanvasTarget, window, cx| {
                this.finish_canvas_drag(window, cx);
            }))
            .child(header::render_header(self, cx))
            .child(div().flex_1().min_h_0().w_full().overflow_hidden().child(body))
            .child(status_bar::render_status_bar(self, cx))
    }
}

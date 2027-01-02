use anyhow::{Result, bail};
use serde_json::{Value, json};
use shipapp_ai::{
    AiClient, AsoCopyRequest, DesignSuggestRequest, ImageTargetKind, LocalizedPackRequest,
    OptimizeMetadataRequest, ReviewInput, apply_aso_copy_to_project,
    apply_design_suggestion_to_project, apply_localized_pack_to_project,
    apply_translations_to_project, draft_review_replies, expand_locale_selector, generate_aso_copy,
    generate_localized_store_pack, generate_store_image, optimize_store_metadata,
    suggest_design_plan, translate_project_locales,
};
use shipapp_core::{
    APP_STORE_ICON_SIZE, DeviceTarget, GOOGLE_PLAY_FEATURE_GRAPHIC, GOOGLE_PLAY_ICON_MAX_BYTES,
    GOOGLE_PLAY_ICON_SIZE, GOOGLE_PLAY_SCREENSHOT_MAX_BYTES, POPULAR_STORE_LOCALES,
    built_in_templates, load_project, make_relative_if_possible, save_project,
};
use std::path::Path;
use std::sync::Arc;
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncWrite, AsyncWriteExt};

use crate::app_store::AppStoreConnectClient;
use crate::bridge::{
    AutopublishOptions, SyncBothStoresOptions, autopublish_localized_store_update,
    export_shipapp_assets, list_workspace_projects, manage_project_versions, sync_app_store_assets,
    sync_both_stores, sync_google_play_assets, validate_shipapp_project,
};
use crate::config::StoreConfig;
use crate::google_play::GooglePlayClient;
use crate::protocol::{
    DEFAULT_PROTOCOL_VERSION, INVALID_PARAMS, JsonRpcRequest, JsonRpcResponse, METHOD_NOT_FOUND,
    PARSE_ERROR, PromptArgument, PromptDefinition, ResourceDefinition, SUPPORTED_PROTOCOL_VERSIONS,
    ToolAnnotations, ToolDefinition, error_tool_result, text_tool_result,
};

pub struct McpServer {
    config: StoreConfig,
    http: reqwest::Client,
    gplay: GooglePlayClient,
    asc: AppStoreConnectClient,
    ai: AiClient,
}

impl McpServer {
    pub fn new(config: StoreConfig) -> Self {
        let http = reqwest::Client::builder()
            .user_agent(concat!("shipapp-mcp/", env!("CARGO_PKG_VERSION")))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        let gplay = GooglePlayClient::new(config.google_play.clone(), http.clone());
        let asc = AppStoreConnectClient::new(config.app_store.clone(), http.clone());
        let ai = AiClient::new(config.ai.clone());
        Self {
            config,
            http,
            gplay,
            asc,
            ai,
        }
    }

    fn resolve_project_config(&self, project_path: Option<&Path>) -> Option<StoreConfig> {
        let path = project_path?;
        let ignore_local = std::env::var("SHIPAPP_MCP_IGNORE_LOCAL_CONFIG")
            .ok()
            .is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("true"));
        if ignore_local || !crate::config::has_project_mcp_vault(path) {
            return None;
        }
        let pass = self
            .config
            .google_play
            .vault_passphrase
            .clone()
            .or_else(|| self.config.app_store.vault_passphrase.clone())
            .or_else(crate::config::resolve_vault_passphrase_from_env);
        let proj_loaded = crate::config::load_project_mcp_profile(path, pass.as_deref());
        let mut merged = crate::config::merge_project_over_global_store_config(
            self.config.clone(),
            &proj_loaded,
            pass,
        );
        let _ = merged.apply_env_overrides();
        Some(merged)
    }

    pub fn tool_definitions() -> Vec<ToolDefinition> {
        vec![
            // === Diagnostics (1) ===
            ToolDefinition {
                name: "store_auth_status",
                description: "Check configuration and key validity for Google Play Console and Apple App Store Connect (never returns secrets or private keys). Optionally pass project_path to inspect a project's dedicated encrypted vault merged with global defaults.",
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "project_path": {
                            "type": "string",
                            "description": "Optional .shipapp.json path to check its per-project encrypted vault."
                        }
                    },
                    "additionalProperties": false
                }),
                annotations: ToolAnnotations::read_only(false),
            },
            // === Google Play Console (15) ===
            ToolDefinition {
                name: "gplay_create_edit",
                description: "Create a new Google Play Android Publisher v3 edit transaction for an app.",
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "package_name": { "type": "string", "description": "Android package name (defaults to GOOGLE_PLAY_PACKAGE_NAME)." }
                    }
                }),
                annotations: ToolAnnotations::write(false, false, true),
            },
            ToolDefinition {
                name: "gplay_validate_edit",
                description: "Validate an open Google Play edit without committing it live.",
                input_schema: json!({
                    "type": "object",
                    "required": ["edit_id"],
                    "properties": {
                        "package_name": { "type": "string" },
                        "edit_id": { "type": "string" }
                    }
                }),
                annotations: ToolAnnotations::read_only(true),
            },
            ToolDefinition {
                name: "gplay_commit_edit",
                description: "Commit a Google Play edit transaction. Changes may be sent for review unless changes_not_sent_for_review=true.",
                input_schema: json!({
                    "type": "object",
                    "required": ["edit_id"],
                    "properties": {
                        "package_name": { "type": "string" },
                        "edit_id": { "type": "string" },
                        "changes_not_sent_for_review": { "type": "boolean" }
                    }
                }),
                annotations: ToolAnnotations::write(true, false, true),
            },
            ToolDefinition {
                name: "gplay_delete_edit",
                description: "Discard and delete an uncommitted Google Play edit transaction.",
                input_schema: json!({
                    "type": "object",
                    "required": ["edit_id"],
                    "properties": {
                        "package_name": { "type": "string" },
                        "edit_id": { "type": "string" }
                    }
                }),
                annotations: ToolAnnotations::write(true, true, true),
            },
            ToolDefinition {
                name: "gplay_get_app_details",
                description: "Get Google Play app details (defaultLanguage, contactEmail, contactWebsite, contactPhone).",
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "package_name": { "type": "string" },
                        "edit_id": { "type": "string", "description": "Optional existing edit ID; creates & deletes a temporary edit if omitted." }
                    }
                }),
                annotations: ToolAnnotations::read_only(true),
            },
            ToolDefinition {
                name: "gplay_list_listings",
                description: "List localized Google Play store listings (or fetch a single language).",
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "package_name": { "type": "string" },
                        "edit_id": { "type": "string" },
                        "language": { "type": "string", "description": "Optional BCP-47 language tag (e.g. en-US, vi, ja-JP)." }
                    }
                }),
                annotations: ToolAnnotations::read_only(true),
            },
            ToolDefinition {
                name: "gplay_update_listing",
                description: "Patch localized Google Play store listing metadata (title, shortDescription, fullDescription, video). Leaves edit uncommitted unless commit=true.",
                input_schema: json!({
                    "type": "object",
                    "required": ["language"],
                    "properties": {
                        "package_name": { "type": "string" },
                        "edit_id": { "type": "string" },
                        "language": { "type": "string" },
                        "title": { "type": "string" },
                        "short_description": { "type": "string" },
                        "full_description": { "type": "string" },
                        "video": { "type": "string" },
                        "commit": { "type": "boolean", "default": false }
                    }
                }),
                annotations: ToolAnnotations::write(false, true, true),
            },
            ToolDefinition {
                name: "gplay_list_images",
                description: "List uploaded images for a Google Play store listing language and imageType.",
                input_schema: json!({
                    "type": "object",
                    "required": ["language", "image_type"],
                    "properties": {
                        "package_name": { "type": "string" },
                        "edit_id": { "type": "string" },
                        "language": { "type": "string" },
                        "image_type": { "type": "string", "enum": ["phoneScreenshots", "sevenInchScreenshots", "tenInchScreenshots", "tvScreenshots", "wearScreenshots", "icon", "featureGraphic", "tvBanner"] }
                    }
                }),
                annotations: ToolAnnotations::read_only(true),
            },
            ToolDefinition {
                name: "gplay_upload_image",
                description: "Upload a PNG or JPEG image to Google Play Console (screenshots, featureGraphic, icon). Supports optional ai_generated_state attestation and leaves edit uncommitted unless commit=true.",
                input_schema: json!({
                    "type": "object",
                    "required": ["language", "image_type", "file_path"],
                    "properties": {
                        "package_name": { "type": "string" },
                        "edit_id": { "type": "string" },
                        "language": { "type": "string" },
                        "image_type": { "type": "string", "enum": ["phoneScreenshots", "sevenInchScreenshots", "tenInchScreenshots", "tvScreenshots", "wearScreenshots", "icon", "featureGraphic", "tvBanner"] },
                        "file_path": { "type": "string" },
                        "replace_existing": { "type": "boolean", "default": false },
                        "ai_generated_state": { "type": "string", "enum": ["aiGeneratedStateUnspecified", "aiGeneratedStateNotAiGenerated", "aiGeneratedStateAiGeneratedDeveloperAttested"] },
                        "commit": { "type": "boolean", "default": false }
                    }
                }),
                annotations: ToolAnnotations::write(false, false, true),
            },
            ToolDefinition {
                name: "gplay_list_tracks",
                description: "List Google Play release tracks (internal, alpha, beta, production) or fetch a single track.",
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "package_name": { "type": "string" },
                        "edit_id": { "type": "string" },
                        "track": { "type": "string" }
                    }
                }),
                annotations: ToolAnnotations::read_only(true),
            },
            ToolDefinition {
                name: "gplay_update_track",
                description: "Update releases on a Google Play track (status, versionCodes, rollout userFraction, releaseNotes). Leaves edit uncommitted unless commit=true.",
                input_schema: json!({
                    "type": "object",
                    "required": ["track", "releases"],
                    "properties": {
                        "package_name": { "type": "string" },
                        "edit_id": { "type": "string" },
                        "track": { "type": "string" },
                        "releases": { "type": "array", "items": { "type": "object" } },
                        "commit": { "type": "boolean", "default": false }
                    }
                }),
                annotations: ToolAnnotations::write(true, false, true),
            },
            ToolDefinition {
                name: "gplay_list_bundles",
                description: "List Android App Bundles (AAB) uploaded in a Google Play edit.",
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "package_name": { "type": "string" },
                        "edit_id": { "type": "string" }
                    }
                }),
                annotations: ToolAnnotations::read_only(true),
            },
            ToolDefinition {
                name: "gplay_upload_bundle",
                description: "Upload an Android App Bundle (.aab) to Google Play Console. Leaves edit uncommitted unless commit=true.",
                input_schema: json!({
                    "type": "object",
                    "required": ["file_path"],
                    "properties": {
                        "package_name": { "type": "string" },
                        "edit_id": { "type": "string" },
                        "file_path": { "type": "string" },
                        "commit": { "type": "boolean", "default": false }
                    }
                }),
                annotations: ToolAnnotations::write(false, false, true),
            },
            ToolDefinition {
                name: "gplay_list_reviews",
                description: "List recent production user reviews with comments from Google Play Console.",
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "package_name": { "type": "string" },
                        "max_results": { "type": "integer", "minimum": 1, "maximum": 100 },
                        "token": { "type": "string" },
                        "translation_language": { "type": "string" }
                    }
                }),
                annotations: ToolAnnotations::read_only(true),
            },
            ToolDefinition {
                name: "gplay_reply_review",
                description: "Reply to a Google Play user review (max 350 characters).",
                input_schema: json!({
                    "type": "object",
                    "required": ["review_id", "reply_text"],
                    "properties": {
                        "package_name": { "type": "string" },
                        "review_id": { "type": "string" },
                        "reply_text": { "type": "string", "maxLength": 350 }
                    }
                }),
                annotations: ToolAnnotations::write(false, true, true),
            },
            // === Apple App Store Connect (16) ===
            ToolDefinition {
                name: "appstore_list_apps",
                description: "List apps in Apple App Store Connect with optional bundleId, name, or sku filters.",
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "bundle_id": { "type": "string" },
                        "name": { "type": "string" },
                        "sku": { "type": "string" },
                        "limit": { "type": "integer", "minimum": 1, "maximum": 200 }
                    }
                }),
                annotations: ToolAnnotations::read_only(true),
            },
            ToolDefinition {
                name: "appstore_get_app",
                description: "Get detailed App Store Connect app metadata including appStoreVersions and appInfos.",
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "app_id": { "type": "string", "description": "Apple numeric app ID (defaults to APPLE_ASC_APP_ID)." }
                    }
                }),
                annotations: ToolAnnotations::read_only(true),
            },
            ToolDefinition {
                name: "appstore_list_versions",
                description: "List App Store versions for an app with optional platform and state filters.",
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "app_id": { "type": "string" },
                        "platform": { "type": "string", "enum": ["IOS", "MAC_OS", "TV_OS", "VISION_OS"] },
                        "state": { "type": "string" },
                        "limit": { "type": "integer", "minimum": 1, "maximum": 200 }
                    }
                }),
                annotations: ToolAnnotations::read_only(true),
            },
            ToolDefinition {
                name: "appstore_create_version",
                description: "Create a new App Store version for an app.",
                input_schema: json!({
                    "type": "object",
                    "required": ["version_string", "platform"],
                    "properties": {
                        "app_id": { "type": "string" },
                        "version_string": { "type": "string" },
                        "platform": { "type": "string", "enum": ["IOS", "MAC_OS", "TV_OS", "VISION_OS"] },
                        "release_type": { "type": "string", "enum": ["MANUAL", "AFTER_APPROVAL", "SCHEDULED"] },
                        "copyright": { "type": "string" }
                    }
                }),
                annotations: ToolAnnotations::write(false, false, true),
            },
            ToolDefinition {
                name: "appstore_list_version_localizations",
                description: "List all localized metadata records for an App Store version.",
                input_schema: json!({
                    "type": "object",
                    "required": ["version_id"],
                    "properties": {
                        "version_id": { "type": "string" }
                    }
                }),
                annotations: ToolAnnotations::read_only(true),
            },
            ToolDefinition {
                name: "appstore_upsert_version_localization",
                description: "Create or update an App Store version localization (description, keywords, promotionalText, whatsNew, URLs).",
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "localization_id": { "type": "string" },
                        "version_id": { "type": "string" },
                        "locale": { "type": "string" },
                        "description": { "type": "string" },
                        "keywords": { "type": "string" },
                        "promotional_text": { "type": "string" },
                        "whats_new": { "type": "string" },
                        "marketing_url": { "type": "string" },
                        "support_url": { "type": "string" }
                    }
                }),
                annotations: ToolAnnotations::write(false, true, true),
            },
            ToolDefinition {
                name: "appstore_list_app_info_localizations",
                description: "List localized App Info records (app name, subtitle, privacy URLs).",
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "app_id": { "type": "string" },
                        "app_info_id": { "type": "string" }
                    }
                }),
                annotations: ToolAnnotations::read_only(true),
            },
            ToolDefinition {
                name: "appstore_update_app_info_localization",
                description: "Update an App Store appInfoLocalization (name, subtitle, privacyPolicyUrl, privacyChoicesUrl).",
                input_schema: json!({
                    "type": "object",
                    "required": ["localization_id"],
                    "properties": {
                        "localization_id": { "type": "string" },
                        "name": { "type": "string" },
                        "subtitle": { "type": "string" },
                        "privacy_policy_url": { "type": "string" },
                        "privacy_choices_url": { "type": "string" }
                    }
                }),
                annotations: ToolAnnotations::write(false, true, true),
            },
            ToolDefinition {
                name: "appstore_list_screenshot_sets",
                description: "List all App Store screenshot sets and included screenshots for a version localization.",
                input_schema: json!({
                    "type": "object",
                    "required": ["version_localization_id"],
                    "properties": {
                        "version_localization_id": { "type": "string" }
                    }
                }),
                annotations: ToolAnnotations::read_only(true),
            },
            ToolDefinition {
                name: "appstore_upload_screenshot",
                description: "Upload a screenshot to App Store Connect using the full 3-step reserve -> uploadOperations -> MD5 commit flow.",
                input_schema: json!({
                    "type": "object",
                    "required": ["version_localization_id", "display_type", "file_path"],
                    "properties": {
                        "version_localization_id": { "type": "string" },
                        "display_type": { "type": "string", "description": "e.g. APP_IPHONE_67, APP_IPHONE_65, APP_IPAD_PRO_3GEN_129, APP_IPAD_PRO_3GEN_11" },
                        "file_path": { "type": "string" },
                        "replace_existing": { "type": "boolean", "default": false }
                    }
                }),
                annotations: ToolAnnotations::write(false, false, true),
            },
            ToolDefinition {
                name: "appstore_list_builds",
                description: "List TestFlight/App Store builds with optional version and processingState filters.",
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "app_id": { "type": "string" },
                        "version": { "type": "string" },
                        "processing_state": { "type": "string", "enum": ["PROCESSING", "FAILED", "INVALID", "VALID"] },
                        "limit": { "type": "integer", "minimum": 1, "maximum": 200 }
                    }
                }),
                annotations: ToolAnnotations::read_only(true),
            },
            ToolDefinition {
                name: "appstore_attach_build_to_version",
                description: "Attach a processed build to an App Store version.",
                input_schema: json!({
                    "type": "object",
                    "required": ["version_id", "build_id"],
                    "properties": {
                        "version_id": { "type": "string" },
                        "build_id": { "type": "string" }
                    }
                }),
                annotations: ToolAnnotations::write(false, true, true),
            },
            ToolDefinition {
                name: "appstore_list_beta_groups",
                description: "List TestFlight beta groups for an app.",
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "app_id": { "type": "string" },
                        "limit": { "type": "integer", "minimum": 1, "maximum": 200 }
                    }
                }),
                annotations: ToolAnnotations::read_only(true),
            },
            ToolDefinition {
                name: "appstore_list_customer_reviews",
                description: "List App Store customer reviews (including existing developer responses).",
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "app_id": { "type": "string" },
                        "rating": { "type": "integer", "minimum": 1, "maximum": 5 },
                        "territory": { "type": "string" },
                        "sort": { "type": "string" },
                        "limit": { "type": "integer", "minimum": 1, "maximum": 200 }
                    }
                }),
                annotations: ToolAnnotations::read_only(true),
            },
            ToolDefinition {
                name: "appstore_reply_customer_review",
                description: "Publish or update a developer response to an App Store customer review.",
                input_schema: json!({
                    "type": "object",
                    "required": ["review_id", "response_body"],
                    "properties": {
                        "review_id": { "type": "string" },
                        "response_body": { "type": "string" }
                    }
                }),
                annotations: ToolAnnotations::write(false, true, true),
            },
            ToolDefinition {
                name: "appstore_submit_for_review",
                description: "Create a review submission for an App Store version. Creates a draft unless confirm_submit=true.",
                input_schema: json!({
                    "type": "object",
                    "required": ["version_id", "platform"],
                    "properties": {
                        "app_id": { "type": "string" },
                        "version_id": { "type": "string" },
                        "platform": { "type": "string", "enum": ["IOS", "MAC_OS", "TV_OS", "VISION_OS"] },
                        "confirm_submit": { "type": "boolean", "default": false }
                    }
                }),
                annotations: ToolAnnotations::write(true, false, true),
            },
            // === ShipApp Studio Bridge (7) ===
            ToolDefinition {
                name: "shipapp_validate_project",
                description: "Validate a local .shipapp.json project against 2026 App Store & Google Play asset compliance rules.",
                input_schema: json!({
                    "type": "object",
                    "required": ["project_path"],
                    "properties": {
                        "project_path": { "type": "string" },
                        "lang": { "type": "string", "default": "en" }
                    }
                }),
                annotations: ToolAnnotations::read_only(false),
            },
            ToolDefinition {
                name: "shipapp_export_assets",
                description: "Headlessly render and export screenshots, Feature Graphic, and icon packs from a .shipapp.json project.",
                input_schema: json!({
                    "type": "object",
                    "required": ["project_path"],
                    "properties": {
                        "project_path": { "type": "string" },
                        "out_dir": { "type": "string" },
                        "layout": { "type": "string", "enum": ["standard", "fastlane", "both"] },
                        "format": { "type": "string", "enum": ["png", "jpeg"] },
                        "zip": { "type": "boolean" },
                        "play_frameless": { "type": "boolean" }
                    }
                }),
                annotations: ToolAnnotations::write(false, true, false),
            },
            ToolDefinition {
                name: "shipapp_sync_google_play_assets",
                description: "Export (or reuse an export_dir) and upload ShipApp localized SEO listings, screenshots, Feature Graphic, and icon to Google Play Console in one edit transaction. Defaults to dry_run=true and commit=false for safety.",
                input_schema: json!({
                    "type": "object",
                    "required": ["project_path"],
                    "properties": {
                        "project_path": { "type": "string" },
                        "package_name": { "type": "string" },
                        "export_dir": { "type": "string" },
                        "locales": { "type": "array", "items": { "type": "string" } },
                        "include_metadata": { "type": "boolean", "default": true },
                        "include_screenshots": { "type": "boolean", "default": true },
                        "include_feature_graphic": { "type": "boolean", "default": true },
                        "include_icon": { "type": "boolean", "default": true },
                        "ai_generated_state": { "type": "string", "enum": ["aiGeneratedStateUnspecified", "aiGeneratedStateNotAiGenerated", "aiGeneratedStateAiGeneratedDeveloperAttested"] },
                        "replace_existing": { "type": "boolean", "default": false },
                        "commit": { "type": "boolean", "default": false },
                        "dry_run": { "type": "boolean", "default": true }
                    }
                }),
                annotations: ToolAnnotations::write(false, false, true),
            },
            ToolDefinition {
                name: "shipapp_sync_app_store_assets",
                description: "Export (or reuse an export_dir) and upload ShipApp localized SEO metadata (appInfo name/subtitle + version keywords/promo/description/whatsNew) and iOS/iPadOS screenshots to Apple App Store Connect. Auto-resolves editable version_id if omitted. Defaults to dry_run=true for safety.",
                input_schema: json!({
                    "type": "object",
                    "required": ["project_path"],
                    "properties": {
                        "project_path": { "type": "string" },
                        "app_id": { "type": "string" },
                        "app_info_id": { "type": "string" },
                        "version_id": { "type": "string" },
                        "export_dir": { "type": "string" },
                        "locales": { "type": "array", "items": { "type": "string" } },
                        "targets": { "type": "array", "items": { "type": "string" } },
                        "include_metadata": { "type": "boolean", "default": true },
                        "include_screenshots": { "type": "boolean", "default": true },
                        "replace_existing": { "type": "boolean", "default": false },
                        "dry_run": { "type": "boolean", "default": true }
                    }
                }),
                annotations: ToolAnnotations::write(false, false, true),
            },
            ToolDefinition {
                name: "shipapp_sync_both_stores",
                description: "Export once and sync localized store listings (titles, subtitles, short/full descriptions, keywords, promotional text, what's new) AND images (screenshots, Google Play Feature Graphic & App Icon) to BOTH Apple App Store Connect and Google Play Console in one call. Auto-resolves editable App Store version_id if omitted. Defaults to dry_run=true and commit_google_play=false.",
                input_schema: json!({
                    "type": "object",
                    "required": ["project_path"],
                    "properties": {
                        "project_path": { "type": "string" },
                        "platforms": { "type": "array", "items": { "type": "string", "enum": ["both", "google_play", "app_store"] }, "default": ["both"] },
                        "locales": { "type": "array", "items": { "type": "string" } },
                        "package_name": { "type": "string" },
                        "app_id": { "type": "string" },
                        "app_info_id": { "type": "string" },
                        "version_id": { "type": "string" },
                        "targets": { "type": "array", "items": { "type": "string" } },
                        "include_metadata": { "type": "boolean", "default": true },
                        "include_screenshots": { "type": "boolean", "default": true },
                        "include_feature_graphic": { "type": "boolean", "default": true },
                        "include_icon": { "type": "boolean", "default": true },
                        "replace_existing": { "type": "boolean", "default": false },
                        "commit_google_play": { "type": "boolean", "default": false },
                        "dry_run": { "type": "boolean", "default": true },
                        "skip_validation": { "type": "boolean", "default": false }
                    }
                }),
                annotations: ToolAnnotations::write(false, false, true),
            },
            ToolDefinition {
                name: "shipapp_list_projects",
                description: "List all registered ShipApp Studio workspace projects with active version, build number, release status summaries, pinned state, and file paths.",
                input_schema: json!({
                    "type": "object",
                    "properties": {},
                    "additionalProperties": false
                }),
                annotations: ToolAnnotations::read_only(false),
            },
            ToolDefinition {
                name: "shipapp_manage_versions",
                description: "List, create/clone, switch, update status/notes/store links (Apple version_id, Play track), or delete per-app release versions inside a .shipapp.json project.",
                input_schema: json!({
                    "type": "object",
                    "required": ["project_path"],
                    "properties": {
                        "project_path": { "type": "string" },
                        "action": { "type": "string", "enum": ["list", "create", "switch", "update_status", "delete"], "default": "list" },
                        "version": { "type": "string" },
                        "build_number": { "type": "string" },
                        "status": { "type": "string", "enum": ["draft", "in_review", "released", "archived"] },
                        "notes": { "type": "string" },
                        "clone_from": { "type": "string", "description": "Source version to clone from (or \"__blank__\" for a fresh starter)." },
                        "apple_version_id": { "type": "string" },
                        "play_track": { "type": "string" }
                    }
                }),
                annotations: ToolAnnotations::write(false, false, false),
            },
            // === AI Assistant (12) ===
            ToolDefinition {
                name: "ai_config_status",
                description: "Inspect configured AI provider, model, base URL, and image generation readiness (never exposes API keys).",
                input_schema: json!({
                    "type": "object",
                    "properties": {},
                    "additionalProperties": false
                }),
                annotations: ToolAnnotations::read_only(false),
            },
            ToolDefinition {
                name: "ai_generate_aso_copy",
                description: "Generate SEO-optimized ASO screenshot copy, Feature Graphic copy, and App Store / Google Play listing metadata. Optionally apply and save to a .shipapp.json project (including store_listings).",
                input_schema: json!({
                    "type": "object",
                    "required": ["app_description"],
                    "properties": {
                        "project_path": { "type": "string" },
                        "app_name": { "type": "string" },
                        "app_description": { "type": "string" },
                        "locale": { "type": "string", "default": "en-US" },
                        "slide_count": { "type": "integer", "minimum": 1, "maximum": 10, "default": 4 },
                        "tone": { "type": "string", "default": "Professional" },
                        "keywords_hint": { "type": "string" },
                        "apply_to_project": { "type": "boolean", "default": false }
                    }
                }),
                annotations: ToolAnnotations::write(false, false, true),
            },
            ToolDefinition {
                name: "ai_translate_project",
                description: "Batch-translate a .shipapp.json project (including store_listings SEO metadata if present) into target store locales or packs (project, global_top5, americas, europe, east_asia, sea, all_32). Defaults to dry_run=true.",
                input_schema: json!({
                    "type": "object",
                    "required": ["project_path"],
                    "properties": {
                        "project_path": { "type": "string" },
                        "source_locale": { "type": "string" },
                        "locales": { "type": "string", "description": "CSV locale list or pack name: project, global_top5, americas, europe, east_asia, sea, all_32" },
                        "add_missing_locales": { "type": "boolean", "default": true },
                        "dry_run": { "type": "boolean", "default": true }
                    }
                }),
                annotations: ToolAnnotations::write(false, false, true),
            },
            ToolDefinition {
                name: "ai_suggest_design",
                description: "Recommend a template from ShipApp's 100 built-in presets, hex color palette, decoration, and slide layouts. Applies to .shipapp.json only when apply=true.",
                input_schema: json!({
                    "type": "object",
                    "required": ["app_description"],
                    "properties": {
                        "project_path": { "type": "string" },
                        "app_name": { "type": "string" },
                        "app_description": { "type": "string" },
                        "slide_count": { "type": "integer", "minimum": 1, "maximum": 10, "default": 4 },
                        "prefer_dark": { "type": "boolean" },
                        "apply": { "type": "boolean", "default": false }
                    }
                }),
                annotations: ToolAnnotations::write(false, false, true),
            },
            ToolDefinition {
                name: "ai_generate_image",
                description: "Generate a store-safe AI backdrop or app icon PNG via OpenAI Images or Google Gemini Imagen / native image models. Optionally attach to .shipapp.json (pass `locale` to attach only for a specific language).",
                input_schema: json!({
                    "type": "object",
                    "required": ["target", "prompt", "output_path"],
                    "properties": {
                        "target": { "type": "string", "enum": ["slide_bg", "feature_bg", "icon"] },
                        "prompt": { "type": "string" },
                        "output_path": { "type": "string" },
                        "project_path": { "type": "string" },
                        "slide_index": { "type": "integer", "minimum": 0, "default": 0 },
                        "locale": { "type": "string", "description": "Optional locale code to attach background exclusively for that language" },
                        "attach_to_project": { "type": "boolean", "default": false }
                    }
                }),
                annotations: ToolAnnotations::write(false, false, true),
            },
            ToolDefinition {
                name: "ai_draft_review_replies",
                description: "Draft polite, localized replies for Google Play or App Store reviews (never posts automatically; enforces 350-char limit for Google Play). Accepts inline reviews or fetches live reviews via source.",
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "platform": { "type": "string", "enum": ["google_play", "app_store"], "default": "google_play" },
                        "app_name": { "type": "string", "default": "ShipApp" },
                        "tone": { "type": "string", "default": "Helpful and concise" },
                        "source": { "type": "string", "enum": ["inline", "google_play", "app_store"], "default": "inline" },
                        "package_name": { "type": "string" },
                        "app_id": { "type": "string" },
                        "max_results": { "type": "integer", "minimum": 1, "maximum": 50, "default": 10 },
                        "reviews": {
                            "type": "array",
                            "items": {
                                "type": "object",
                                "required": ["review_id", "text"],
                                "properties": {
                                    "review_id": { "type": "string" },
                                    "rating": { "type": "integer" },
                                    "author": { "type": "string" },
                                    "text": { "type": "string" }
                                }
                            }
                        }
                    }
                }),
                annotations: ToolAnnotations::read_only(true),
            },
            ToolDefinition {
                name: "ai_optimize_store_metadata",
                description: "Optimize Apple App Store or Google Play listing metadata & keywords within official character limits and return ASO recommendations.",
                input_schema: json!({
                    "type": "object",
                    "required": ["platform", "locale", "app_name", "current_metadata"],
                    "properties": {
                        "platform": { "type": "string", "enum": ["google_play", "app_store"] },
                        "locale": { "type": "string" },
                        "app_name": { "type": "string" },
                        "current_metadata": { "type": "object" },
                        "goals": { "type": "string" }
                    }
                }),
                annotations: ToolAnnotations::read_only(true),
            },
            ToolDefinition {
                name: "ai_generate_localized_store_pack",
                description: "Generate native SEO titles, subtitles, keywords, descriptions, slide/banner copy, and optional culturally tailored AI background images per locale. Defaults to dry_run=true.",
                input_schema: json!({
                    "type": "object",
                    "required": ["project_path", "app_description"],
                    "properties": {
                        "project_path": { "type": "string" },
                        "app_description": { "type": "string" },
                        "locales": { "type": "string", "default": "project", "description": "CSV locales or pack name: project, global_top5, americas, europe, east_asia, sea, all_32" },
                        "tone": { "type": "string", "default": "Professional" },
                        "keywords_hint": { "type": "string" },
                        "whats_new_hint": { "type": "string" },
                        "generate_images": { "type": "boolean", "default": false },
                        "image_style_hint": { "type": "string" },
                        "image_targets": { "type": "array", "items": { "type": "string", "enum": ["slide_bg", "feature_bg"] } },
                        "slide_indices": { "type": "array", "items": { "type": "integer", "minimum": 0 } },
                        "apply_slide_bg_to_all_slides": { "type": "boolean", "default": true },
                        "dry_run": { "type": "boolean", "default": true }
                    }
                }),
                annotations: ToolAnnotations::write(false, false, true),
            },
            ToolDefinition {
                name: "ai_autopublish_to_stores",
                description: "End-to-end automated pipeline: generate localized SEO listings & optional per-locale AI background images, validate 2026 rules, export Fastlane assets + metadata, and sync to Google Play Console & Apple App Store Connect. Defaults to dry_run=true and commit_google_play=false.",
                input_schema: json!({
                    "type": "object",
                    "required": ["project_path"],
                    "properties": {
                        "project_path": { "type": "string" },
                        "app_description": { "type": "string" },
                        "locales": { "type": "string", "default": "project" },
                        "platforms": { "type": "array", "items": { "type": "string", "enum": ["google_play", "app_store", "both"] }, "default": ["both"] },
                        "package_name": { "type": "string" },
                        "app_id": { "type": "string" },
                        "app_info_id": { "type": "string" },
                        "version_id": { "type": "string" },
                        "tone": { "type": "string", "default": "Professional" },
                        "keywords_hint": { "type": "string" },
                        "whats_new_hint": { "type": "string" },
                        "generate_seo": { "type": "boolean", "default": true },
                        "generate_images": { "type": "boolean", "default": false },
                        "image_style_hint": { "type": "string" },
                        "apply_slide_bg_to_all_slides": { "type": "boolean", "default": true },
                        "replace_existing": { "type": "boolean", "default": false },
                        "save_project": { "type": "boolean", "default": false },
                        "commit_google_play": { "type": "boolean", "default": false },
                        "dry_run": { "type": "boolean", "default": true }
                    }
                }),
                annotations: ToolAnnotations::write(false, false, true),
            },
            ToolDefinition {
                name: "ai_router_status",
                description: "Inspect multi-account AI router health, combo models, active account/proxy cooldowns, and proxy pool count (never exposes API keys or proxy passwords).",
                input_schema: json!({
                    "type": "object",
                    "properties": {},
                    "additionalProperties": false
                }),
                annotations: ToolAnnotations::read_only(false),
            },
            ToolDefinition {
                name: "ai_quota_status",
                description: "Inspect live and persisted per-API AI quota usage (RPM/RPD/monthly requests, TPM/TPD/monthly tokens, USD budgets, alert levels, UTC reset timers, and upstream rate-limit headers).",
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "account_id": { "type": "string", "description": "Optional account ID to inspect only one account" }
                    },
                    "additionalProperties": false
                }),
                annotations: ToolAnnotations::read_only(false),
            },
            ToolDefinition {
                name: "ai_quota_reset",
                description: "Reset persisted AI quota counters (daily, monthly, all, or cooldowns) for one or all configured AI accounts.",
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "account_id": { "type": "string", "description": "Optional account ID (omit to reset all accounts)" },
                        "scope": { "type": "string", "enum": ["daily", "monthly", "all", "cooldowns"], "default": "daily" }
                    },
                    "additionalProperties": false
                }),
                annotations: ToolAnnotations::write(false, true, false),
            },
        ]
    }

    pub fn resource_definitions() -> Vec<ResourceDefinition> {
        vec![
            ResourceDefinition {
                uri: "shipapp://specs/2026",
                name: "2026 Store Asset Specifications",
                description: "Apple App Store & Google Play 2026 screenshot, feature graphic, and icon specifications.",
                mime_type: "application/json",
            },
            ResourceDefinition {
                uri: "shipapp://locales/popular",
                name: "32 Popular Store Locales",
                description: "ShipApp's 32 popular store locales with Apple/Play Fastlane codes and RTL flags.",
                mime_type: "application/json",
            },
            ResourceDefinition {
                uri: "shipapp://auth/setup-guide",
                name: "Store Credentials Setup Guide",
                description: "Quick setup guide for Google Play Service Account and Apple App Store Connect .p8 API keys.",
                mime_type: "text/markdown",
            },
            ResourceDefinition {
                uri: "shipapp://ai/setup-guide",
                name: "AI Provider Setup Guide",
                description: "Setup guide for OpenAI, Google Gemini, Anthropic Claude, Ollama local, and custom OpenAI-compatible endpoints.",
                mime_type: "text/markdown",
            },
        ]
    }

    pub fn prompt_definitions() -> Vec<PromptDefinition> {
        vec![
            PromptDefinition {
                name: "prepare_store_release",
                description: "Guide a safe pre-release audit across Google Play Console and Apple App Store Connect.",
                arguments: vec![
                    PromptArgument {
                        name: "project_path",
                        description: "Optional path to a .shipapp.json project file.",
                        required: false,
                    },
                    PromptArgument {
                        name: "package_name",
                        description: "Android package name for Google Play.",
                        required: false,
                    },
                    PromptArgument {
                        name: "app_id",
                        description: "Apple numeric App ID for App Store Connect.",
                        required: false,
                    },
                ],
            },
            PromptDefinition {
                name: "triage_store_reviews",
                description: "Fetch recent reviews from both stores, categorize bugs/requests, and draft polite replies before sending.",
                arguments: vec![
                    PromptArgument {
                        name: "package_name",
                        description: "Android package name.",
                        required: false,
                    },
                    PromptArgument {
                        name: "app_id",
                        description: "Apple numeric App ID.",
                        required: false,
                    },
                ],
            },
            PromptDefinition {
                name: "sync_shipapp_to_stores",
                description: "Validate, dry-run export, confirm upload plan, and sync ShipApp assets to Google Play and App Store Connect.",
                arguments: vec![
                    PromptArgument {
                        name: "project_path",
                        description: "Path to the .shipapp.json project file.",
                        required: true,
                    },
                    PromptArgument {
                        name: "version_id",
                        description: "Apple App Store version ID to upload screenshots into.",
                        required: false,
                    },
                ],
            },
            PromptDefinition {
                name: "ai_localize_and_publish",
                description: "Generate ASO copy, recommend design, translate into target store locales, validate, and dry-run sync to stores.",
                arguments: vec![
                    PromptArgument {
                        name: "project_path",
                        description: "Path to the .shipapp.json project file.",
                        required: true,
                    },
                    PromptArgument {
                        name: "app_description",
                        description: "Short description of the app and its key value proposition.",
                        required: true,
                    },
                    PromptArgument {
                        name: "locales",
                        description: "Target locales or pack (e.g. global_top5, americas, all_32).",
                        required: false,
                    },
                ],
            },
        ]
    }

    pub async fn handle_request(&self, line: &str) -> Option<String> {
        let req: JsonRpcRequest = match serde_json::from_str(line) {
            Ok(r) => r,
            Err(e) => {
                let resp = JsonRpcResponse::err(Value::Null, PARSE_ERROR, format!("Invalid JSON: {e}"));
                return serde_json::to_string(&resp).ok();
            }
        };

        // Notifications omit `id` and never receive a response.
        let id = req.id.clone()?;
        let params = req.params.unwrap_or_else(|| json!({}));

        let resp = match req.method.as_str() {
            "initialize" => {
                let requested = params
                    .get("protocolVersion")
                    .and_then(Value::as_str)
                    .unwrap_or(DEFAULT_PROTOCOL_VERSION);
                let version = if SUPPORTED_PROTOCOL_VERSIONS.contains(&requested) {
                    requested
                } else {
                    DEFAULT_PROTOCOL_VERSION
                };
                JsonRpcResponse::ok(
                    id,
                    json!({
                        "protocolVersion": version,
                        "capabilities": {
                            "tools": { "listChanged": false },
                            "resources": { "subscribe": false, "listChanged": false },
                            "prompts": { "listChanged": false }
                        },
                        "serverInfo": {
                            "name": "shipapp-mcp",
                            "version": env!("CARGO_PKG_VERSION")
                        },
                        "instructions": "Manage Google Play Console (Android Publisher API v3), Apple App Store Connect API v1, and ShipApp store assets. Write tools default to uncommitted/draft/dry_run modes for safety—review outputs before committing or submitting."
                    }),
                )
            }
            "ping" => JsonRpcResponse::ok(id, json!({})),
            "tools/list" => JsonRpcResponse::ok(id, json!({ "tools": Self::tool_definitions() })),
            "tools/call" => {
                let Some(name) = params.get("name").and_then(Value::as_str) else {
                    return serde_json::to_string(&JsonRpcResponse::err(
                        id,
                        INVALID_PARAMS,
                        "tools/call requires a string 'name'",
                    ))
                    .ok();
                };
                let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
                let result = match self.dispatch_tool(name, &args).await {
                    Ok(val) => text_tool_result(&val, false),
                    Err(err) => error_tool_result(err.to_string()),
                };
                JsonRpcResponse::ok(id, result)
            }
            "resources/list" => {
                JsonRpcResponse::ok(id, json!({ "resources": Self::resource_definitions() }))
            }
            "resources/read" => {
                let Some(uri) = params.get("uri").and_then(Value::as_str) else {
                    return serde_json::to_string(&JsonRpcResponse::err(
                        id,
                        INVALID_PARAMS,
                        "resources/read requires a string 'uri'",
                    ))
                    .ok();
                };
                match Self::read_resource(uri) {
                    Ok((mime, text)) => JsonRpcResponse::ok(
                        id,
                        json!({
                            "contents": [{ "uri": uri, "mimeType": mime, "text": text }]
                        }),
                    ),
                    Err(err) => JsonRpcResponse::err(id, INVALID_PARAMS, err.to_string()),
                }
            }
            "prompts/list" => {
                JsonRpcResponse::ok(id, json!({ "prompts": Self::prompt_definitions() }))
            }
            "prompts/get" => {
                let Some(name) = params.get("name").and_then(Value::as_str) else {
                    return serde_json::to_string(&JsonRpcResponse::err(
                        id,
                        INVALID_PARAMS,
                        "prompts/get requires a string 'name'",
                    ))
                    .ok();
                };
                let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
                match Self::get_prompt(name, &args) {
                    Ok(val) => JsonRpcResponse::ok(id, val),
                    Err(err) => JsonRpcResponse::err(id, INVALID_PARAMS, err.to_string()),
                }
            }
            other => JsonRpcResponse::err(id, METHOD_NOT_FOUND, format!("Unknown method: {other}")),
        };

        serde_json::to_string(&resp).ok()
    }

    async fn dispatch_tool(&self, name: &str, args: &Value) -> Result<Value> {
        let opt_str = |k: &str| args.get(k).and_then(Value::as_str);
        let req_str = |k: &str| -> Result<&str> {
            opt_str(k)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| anyhow::anyhow!("Missing required string argument '{k}'"))
        };
        let opt_bool = |k: &str, default: bool| args.get(k).and_then(Value::as_bool).unwrap_or(default);
        let opt_u32 = |k: &str| args.get(k).and_then(Value::as_u64).map(|n| n as u32);
        let opt_str_vec = |k: &str| -> Option<Vec<String>> {
            args.get(k).and_then(Value::as_array).map(|arr| {
                arr.iter()
                    .filter_map(Value::as_str)
                    .map(ToString::to_string)
                    .collect()
            })
        };

        match name {
            "store_auth_status" => {
                let proj_path = opt_str("project_path").map(Path::new);
                if let Some(merged) = self.resolve_project_config(proj_path) {
                    Ok(merged.auth_status_json())
                } else {
                    Ok(self.config.auth_status_json())
                }
            }

            // Google Play Console
            "gplay_create_edit" => self.gplay.create_edit(opt_str("package_name")).await,
            "gplay_validate_edit" => {
                self.gplay
                    .validate_edit(opt_str("package_name"), req_str("edit_id")?)
                    .await
            }
            "gplay_commit_edit" => {
                self.gplay
                    .commit_edit(
                        opt_str("package_name"),
                        req_str("edit_id")?,
                        args.get("changes_not_sent_for_review")
                            .and_then(Value::as_bool),
                    )
                    .await
            }
            "gplay_delete_edit" => {
                self.gplay
                    .delete_edit(opt_str("package_name"), req_str("edit_id")?)
                    .await
            }
            "gplay_get_app_details" => {
                self.gplay
                    .get_app_details(opt_str("package_name"), opt_str("edit_id"))
                    .await
            }
            "gplay_list_listings" => {
                self.gplay
                    .list_listings(
                        opt_str("package_name"),
                        opt_str("edit_id"),
                        opt_str("language"),
                    )
                    .await
            }
            "gplay_update_listing" => {
                self.gplay
                    .update_listing(
                        opt_str("package_name"),
                        opt_str("edit_id"),
                        req_str("language")?,
                        opt_str("title"),
                        opt_str("short_description"),
                        opt_str("full_description"),
                        opt_str("video"),
                        opt_bool("commit", false),
                    )
                    .await
            }
            "gplay_list_images" => {
                self.gplay
                    .list_images(
                        opt_str("package_name"),
                        opt_str("edit_id"),
                        req_str("language")?,
                        req_str("image_type")?,
                    )
                    .await
            }
            "gplay_upload_image" => {
                self.gplay
                    .upload_image(
                        opt_str("package_name"),
                        opt_str("edit_id"),
                        req_str("language")?,
                        req_str("image_type")?,
                        Path::new(req_str("file_path")?),
                        opt_bool("replace_existing", false),
                        opt_str("ai_generated_state"),
                        opt_bool("commit", false),
                    )
                    .await
            }
            "gplay_list_tracks" => {
                self.gplay
                    .list_tracks(
                        opt_str("package_name"),
                        opt_str("edit_id"),
                        opt_str("track"),
                    )
                    .await
            }
            "gplay_update_track" => {
                let releases = args
                    .get("releases")
                    .cloned()
                    .ok_or_else(|| anyhow::anyhow!("Missing required array argument 'releases'"))?;
                self.gplay
                    .update_track(
                        opt_str("package_name"),
                        opt_str("edit_id"),
                        req_str("track")?,
                        releases,
                        opt_bool("commit", false),
                    )
                    .await
            }
            "gplay_list_bundles" => {
                self.gplay
                    .list_bundles(opt_str("package_name"), opt_str("edit_id"))
                    .await
            }
            "gplay_upload_bundle" => {
                self.gplay
                    .upload_bundle(
                        opt_str("package_name"),
                        opt_str("edit_id"),
                        Path::new(req_str("file_path")?),
                        opt_bool("commit", false),
                    )
                    .await
            }
            "gplay_list_reviews" => {
                self.gplay
                    .list_reviews(
                        opt_str("package_name"),
                        opt_u32("max_results"),
                        opt_str("token"),
                        opt_str("translation_language"),
                    )
                    .await
            }
            "gplay_reply_review" => {
                self.gplay
                    .reply_review(
                        opt_str("package_name"),
                        req_str("review_id")?,
                        req_str("reply_text")?,
                    )
                    .await
            }

            // Apple App Store Connect
            "appstore_list_apps" => {
                self.asc
                    .list_apps(
                        opt_str("bundle_id"),
                        opt_str("name"),
                        opt_str("sku"),
                        opt_u32("limit"),
                    )
                    .await
            }
            "appstore_get_app" => self.asc.get_app(opt_str("app_id")).await,
            "appstore_list_versions" => {
                self.asc
                    .list_versions(
                        opt_str("app_id"),
                        opt_str("platform"),
                        opt_str("state"),
                        opt_u32("limit"),
                    )
                    .await
            }
            "appstore_create_version" => {
                self.asc
                    .create_version(
                        opt_str("app_id"),
                        req_str("version_string")?,
                        req_str("platform")?,
                        opt_str("release_type"),
                        opt_str("copyright"),
                    )
                    .await
            }
            "appstore_list_version_localizations" => {
                self.asc
                    .list_version_localizations(req_str("version_id")?)
                    .await
            }
            "appstore_upsert_version_localization" => {
                self.asc
                    .upsert_version_localization(
                        opt_str("localization_id"),
                        opt_str("version_id"),
                        opt_str("locale"),
                        opt_str("description"),
                        opt_str("keywords"),
                        opt_str("promotional_text"),
                        opt_str("whats_new"),
                        opt_str("marketing_url"),
                        opt_str("support_url"),
                    )
                    .await
            }
            "appstore_list_app_info_localizations" => {
                self.asc
                    .list_app_info_localizations(opt_str("app_id"), opt_str("app_info_id"))
                    .await
            }
            "appstore_update_app_info_localization" => {
                self.asc
                    .update_app_info_localization(
                        req_str("localization_id")?,
                        opt_str("name"),
                        opt_str("subtitle"),
                        opt_str("privacy_policy_url"),
                        opt_str("privacy_choices_url"),
                    )
                    .await
            }
            "appstore_list_screenshot_sets" => {
                self.asc
                    .list_screenshot_sets(req_str("version_localization_id")?)
                    .await
            }
            "appstore_upload_screenshot" => {
                self.asc
                    .upload_screenshot(
                        req_str("version_localization_id")?,
                        req_str("display_type")?,
                        Path::new(req_str("file_path")?),
                        opt_bool("replace_existing", false),
                    )
                    .await
            }
            "appstore_list_builds" => {
                self.asc
                    .list_builds(
                        opt_str("app_id"),
                        opt_str("version"),
                        opt_str("processing_state"),
                        opt_u32("limit"),
                    )
                    .await
            }
            "appstore_attach_build_to_version" => {
                self.asc
                    .attach_build_to_version(req_str("version_id")?, req_str("build_id")?)
                    .await
            }
            "appstore_list_beta_groups" => {
                self.asc
                    .list_beta_groups(opt_str("app_id"), opt_u32("limit"))
                    .await
            }
            "appstore_list_customer_reviews" => {
                self.asc
                    .list_customer_reviews(
                        opt_str("app_id"),
                        opt_u32("rating").map(|r| r as u8),
                        opt_str("territory"),
                        opt_str("sort"),
                        opt_u32("limit"),
                    )
                    .await
            }
            "appstore_reply_customer_review" => {
                self.asc
                    .reply_customer_review(req_str("review_id")?, req_str("response_body")?)
                    .await
            }
            "appstore_submit_for_review" => {
                self.asc
                    .submit_for_review(
                        opt_str("app_id"),
                        req_str("version_id")?,
                        req_str("platform")?,
                        opt_bool("confirm_submit", false),
                    )
                    .await
            }

            // ShipApp Bridge
            "shipapp_validate_project" => {
                let path = Path::new(req_str("project_path")?).to_path_buf();
                let lang = opt_str("lang").map(ToString::to_string);
                tokio::task::spawn_blocking(move || validate_shipapp_project(&path, lang.as_deref()))
                    .await?
            }
            "shipapp_export_assets" => {
                let path = Path::new(req_str("project_path")?).to_path_buf();
                let out_dir = opt_str("out_dir").map(|p| Path::new(p).to_path_buf());
                let layout = opt_str("layout").map(ToString::to_string);
                let format = opt_str("format").map(ToString::to_string);
                let zip = args.get("zip").and_then(Value::as_bool);
                let play_frameless = args.get("play_frameless").and_then(Value::as_bool);
                tokio::task::spawn_blocking(move || {
                    export_shipapp_assets(
                        &path,
                        out_dir.as_deref(),
                        layout.as_deref(),
                        format.as_deref(),
                        zip,
                        play_frameless,
                    )
                })
                .await?
            }
            "shipapp_sync_google_play_assets" => {
                let proj_path = Path::new(req_str("project_path")?);
                let proj_gplay = self.resolve_project_config(Some(proj_path)).map(|cfg| {
                    GooglePlayClient::new(cfg.google_play, self.http.clone())
                });
                let gplay_ref = proj_gplay.as_ref().unwrap_or(&self.gplay);
                sync_google_play_assets(
                    gplay_ref,
                    proj_path,
                    opt_str("package_name"),
                    opt_str("export_dir").map(Path::new),
                    opt_str_vec("locales"),
                    opt_bool("include_metadata", true),
                    opt_bool("include_screenshots", true),
                    opt_bool("include_feature_graphic", true),
                    opt_bool("include_icon", true),
                    opt_str("ai_generated_state"),
                    opt_bool("replace_existing", false),
                    opt_bool("commit", false),
                    opt_bool("dry_run", true),
                )
                .await
            }
            "shipapp_sync_app_store_assets" => {
                let proj_path = Path::new(req_str("project_path")?);
                let proj_asc = self.resolve_project_config(Some(proj_path)).map(|cfg| {
                    AppStoreConnectClient::new(cfg.app_store, self.http.clone())
                });
                let asc_ref = proj_asc.as_ref().unwrap_or(&self.asc);
                sync_app_store_assets(
                    asc_ref,
                    proj_path,
                    opt_str("app_id"),
                    opt_str("app_info_id"),
                    opt_str("version_id"),
                    opt_str("export_dir").map(Path::new),
                    opt_str_vec("locales"),
                    opt_str_vec("targets"),
                    opt_bool("include_metadata", true),
                    opt_bool("include_screenshots", true),
                    opt_bool("replace_existing", false),
                    opt_bool("dry_run", true),
                )
                .await
            }
            "shipapp_sync_both_stores" => {
                let proj_path = Path::new(req_str("project_path")?);
                let proj_clients = self.resolve_project_config(Some(proj_path)).map(|cfg| {
                    (
                        GooglePlayClient::new(cfg.google_play, self.http.clone()),
                        AppStoreConnectClient::new(cfg.app_store, self.http.clone()),
                    )
                });
                let (gplay_ref, asc_ref) = match proj_clients.as_ref() {
                    Some((gp, asc)) => (gp, asc),
                    None => (&self.gplay, &self.asc),
                };
                let platforms = opt_str_vec("platforms").unwrap_or_else(|| vec!["both".to_string()]);
                let opts = SyncBothStoresOptions {
                    platforms,
                    locales: opt_str_vec("locales"),
                    package_name: opt_str("package_name").map(ToString::to_string),
                    app_id: opt_str("app_id").map(ToString::to_string),
                    app_info_id: opt_str("app_info_id").map(ToString::to_string),
                    version_id: opt_str("version_id").map(ToString::to_string),
                    targets: opt_str_vec("targets"),
                    include_metadata: opt_bool("include_metadata", true),
                    include_screenshots: opt_bool("include_screenshots", true),
                    include_feature_graphic: opt_bool("include_feature_graphic", true),
                    include_icon: opt_bool("include_icon", true),
                    replace_existing: opt_bool("replace_existing", false),
                    commit_google_play: opt_bool("commit_google_play", false),
                    dry_run: opt_bool("dry_run", true),
                    skip_validation: opt_bool("skip_validation", false),
                };
                sync_both_stores(gplay_ref, asc_ref, proj_path, &opts).await
            }
            "shipapp_list_projects" => tokio::task::spawn_blocking(list_workspace_projects).await?,
            "shipapp_manage_versions" => {
                let project_path = std::path::PathBuf::from(req_str("project_path")?);
                let action = opt_str("action").unwrap_or("list").to_string();
                let version = opt_str("version").map(ToString::to_string);
                let build_number = opt_str("build_number").map(ToString::to_string);
                let status = opt_str("status").map(ToString::to_string);
                let notes = opt_str("notes").map(ToString::to_string);
                let clone_from = opt_str("clone_from").map(ToString::to_string);
                let apple_version_id = opt_str("apple_version_id").map(ToString::to_string);
                let play_track = opt_str("play_track").map(ToString::to_string);
                tokio::task::spawn_blocking(move || {
                    manage_project_versions(
                        &project_path,
                        &action,
                        version.as_deref(),
                        build_number.as_deref(),
                        status.as_deref(),
                        notes.as_deref(),
                        clone_from.as_deref(),
                        apple_version_id.as_deref(),
                        play_track.as_deref(),
                    )
                })
                .await?
            }

            // AI Assistant
            "ai_config_status" => Ok(self.ai.config().status_json()),
            "ai_router_status" => {
                let router = shipapp_ai::AiRouter::with_shared_metrics(
                    self.ai.config().clone(),
                    shipapp_ai::global_router_state().clone(),
                );
                Ok(serde_json::to_value(router.status_snapshot())?)
            }
            "ai_quota_status" => {
                let router = shipapp_ai::AiRouter::with_shared_metrics(
                    self.ai.config().clone(),
                    shipapp_ai::global_router_state().clone(),
                );
                let snap = router.quota_snapshot();
                if let Some(acc_id) = opt_str("account_id") {
                    let needle = acc_id.trim().to_ascii_lowercase();
                    let found = snap
                        .accounts
                        .iter()
                        .find(|a| a.id.eq_ignore_ascii_case(&needle))
                        .ok_or_else(|| anyhow::anyhow!("No account found with id '{needle}'"))?;
                    Ok(serde_json::to_value(found)?)
                } else {
                    Ok(serde_json::to_value(snap)?)
                }
            }
            "ai_quota_reset" => {
                let account_id = opt_str("account_id");
                let scope_raw = opt_str("scope").unwrap_or("daily");
                let scope = shipapp_ai::QuotaResetScope::from_code(scope_raw).ok_or_else(|| {
                    anyhow::anyhow!(
                        "Invalid scope '{scope_raw}'. Use daily, monthly, all, or cooldowns."
                    )
                })?;
                let router = shipapp_ai::AiRouter::with_shared_metrics(
                    self.ai.config().clone(),
                    shipapp_ai::global_router_state().clone(),
                );
                router.reset_quota(account_id, scope);
                let snap = router.quota_snapshot();
                Ok(json!({
                    "ok": true,
                    "scope": scope.code(),
                    "account_id": account_id,
                    "quotas": snap,
                }))
            }
            "ai_generate_aso_copy" => {
                let apply = opt_bool("apply_to_project", false);
                let proj_path = opt_str("project_path").map(Path::new);
                let loaded = proj_path.map(load_project).transpose()?;
                let app_name = opt_str("app_name")
                    .map(ToString::to_string)
                    .or_else(|| loaded.as_ref().map(|p| p.app_name.clone()))
                    .unwrap_or_else(|| "ShipApp".to_string());
                let locale = opt_str("locale")
                    .map(ToString::to_string)
                    .or_else(|| loaded.as_ref().map(|p| p.active_locale.clone()))
                    .unwrap_or_else(|| "en-US".to_string());
                let slide_count = opt_u32("slide_count")
                    .map(|n| n as usize)
                    .or_else(|| loaded.as_ref().map(|p| p.slides.len()))
                    .unwrap_or(4);
                let req = AsoCopyRequest {
                    app_name,
                    app_description: req_str("app_description")?.to_string(),
                    locale: locale.clone(),
                    slide_count,
                    tone: opt_str("tone").unwrap_or("Professional").to_string(),
                    keywords_hint: opt_str("keywords_hint").map(ToString::to_string),
                };
                let result = generate_aso_copy(&self.ai, &req).await?;
                let mut saved = false;
                if apply
                    && let (Some(p), Some(mut proj)) = (proj_path, loaded)
                {
                    apply_aso_copy_to_project(&mut proj, &locale, &result);
                    save_project(p, &proj)?;
                    saved = true;
                }
                Ok(json!({
                    "locale": locale,
                    "applied_to_project": saved,
                    "result": result,
                }))
            }
            "ai_translate_project" => {
                let proj_path = Path::new(req_str("project_path")?);
                let mut proj = load_project(proj_path)?;
                let source = opt_str("source_locale")
                    .unwrap_or(&proj.active_locale)
                    .to_string();
                let selector = opt_str("locales").unwrap_or("project");
                let targets = expand_locale_selector(selector, &proj);
                let add_missing = opt_bool("add_missing_locales", true);
                let dry_run = opt_bool("dry_run", true);
                let tr = translate_project_locales(&self.ai, &proj, &source, &targets).await?;
                let updated = if !dry_run {
                    let count = apply_translations_to_project(&mut proj, &tr, add_missing);
                    save_project(proj_path, &proj)?;
                    count
                } else {
                    0
                };
                Ok(json!({
                    "dry_run": dry_run,
                    "source_locale": source,
                    "locales_translated": tr.translations.keys().collect::<Vec<_>>(),
                    "locales_updated_in_project": updated,
                    "translations": tr.translations,
                }))
            }
            "ai_suggest_design" => {
                let apply = opt_bool("apply", false);
                let proj_path = opt_str("project_path").map(Path::new);
                let loaded = proj_path.map(load_project).transpose()?;
                let app_name = opt_str("app_name")
                    .map(ToString::to_string)
                    .or_else(|| loaded.as_ref().map(|p| p.app_name.clone()))
                    .unwrap_or_else(|| "ShipApp".to_string());
                let slide_count = opt_u32("slide_count")
                    .map(|n| n as usize)
                    .or_else(|| loaded.as_ref().map(|p| p.slides.len()))
                    .unwrap_or(4);
                let templates = built_in_templates();
                let req = DesignSuggestRequest {
                    app_name,
                    app_description: req_str("app_description")?.to_string(),
                    slide_count,
                    prefer_dark: args.get("prefer_dark").and_then(Value::as_bool),
                };
                let suggestion = suggest_design_plan(&self.ai, &req, &templates).await?;
                let mut applied_template = None;
                if apply
                    && let (Some(p), Some(mut proj)) = (proj_path, loaded)
                {
                    let tid = apply_design_suggestion_to_project(&mut proj, &suggestion, &templates);
                    save_project(p, &proj)?;
                    applied_template = Some(tid);
                }
                Ok(json!({
                    "applied": applied_template.is_some(),
                    "applied_template_id": applied_template,
                    "suggestion": suggestion,
                }))
            }
            "ai_generate_image" => {
                let target = ImageTargetKind::from_code(req_str("target")?)?;
                let out_path = Path::new(req_str("output_path")?);
                let locale_opt = opt_str("locale")
                    .map(str::trim)
                    .filter(|s| !s.is_empty());
                let generated =
                    generate_store_image(&self.ai, target, req_str("prompt")?, out_path).await?;
                let mut attached = false;
                if opt_bool("attach_to_project", false)
                    && let Some(p_str) = opt_str("project_path")
                {
                    let proj_path = Path::new(p_str);
                    let mut proj = load_project(proj_path)?;
                    let stored = make_relative_if_possible(
                        Path::new(&generated.path),
                        proj_path.parent(),
                    );
                    match target {
                        ImageTargetKind::SlideBackground => {
                            let idx = opt_u32("slide_index").unwrap_or(0) as usize;
                            if let Some(slide) = proj.slides.get_mut(idx) {
                                if let Some(loc) = locale_opt {
                                    slide
                                        .localized_background_images
                                        .insert(loc.to_string(), stored);
                                } else {
                                    slide.background_image_path = Some(stored);
                                }
                                attached = true;
                            }
                        }
                        ImageTargetKind::FeatureGraphicBackground => {
                            if let Some(loc) = locale_opt {
                                proj.feature_graphic
                                    .localized_background_images
                                    .insert(loc.to_string(), stored);
                            } else {
                                proj.feature_graphic.background_image_path = Some(stored);
                            }
                            attached = true;
                        }
                        ImageTargetKind::AppIcon => {
                            proj.icon.source_path = Some(stored);
                            attached = true;
                        }
                    }
                    if attached {
                        save_project(proj_path, &proj)?;
                    }
                }
                Ok(json!({
                    "attached_to_project": attached,
                    "locale": locale_opt,
                    "image": generated,
                }))
            }
            "ai_draft_review_replies" => {
                let platform = opt_str("platform").unwrap_or("google_play");
                let app_name = opt_str("app_name").unwrap_or("ShipApp");
                let tone = opt_str("tone").unwrap_or("Helpful and concise");
                let source = opt_str("source").unwrap_or("inline");
                let reviews: Vec<ReviewInput> = match source {
                    "google_play" => {
                        let resp = self
                            .gplay
                            .list_reviews(
                                opt_str("package_name"),
                                Some(opt_u32("max_results").unwrap_or(10)),
                                None,
                                None,
                            )
                            .await?;
                        resp.get("reviews")
                            .and_then(Value::as_array)
                            .map(|arr| {
                                arr.iter()
                                    .filter_map(|item| {
                                        let id = item.get("reviewId").and_then(Value::as_str)?;
                                        let comment = item["comments"][0]["userComment"]["text"]
                                            .as_str()
                                            .unwrap_or("")
                                            .to_string();
                                        if comment.is_empty() {
                                            return None;
                                        }
                                        let rating = item["comments"][0]["userComment"]["starRating"]
                                            .as_u64()
                                            .map(|r| r as u8);
                                        let author = item
                                            .get("authorName")
                                            .and_then(Value::as_str)
                                            .map(ToString::to_string);
                                        Some(ReviewInput {
                                            review_id: id.to_string(),
                                            rating,
                                            author,
                                            text: comment,
                                        })
                                    })
                                    .collect()
                            })
                            .unwrap_or_default()
                    }
                    "app_store" => {
                        let resp = self
                            .asc
                            .list_customer_reviews(
                                opt_str("app_id"),
                                None,
                                None,
                                None,
                                Some(opt_u32("max_results").unwrap_or(10)),
                            )
                            .await?;
                        resp.get("data")
                            .and_then(Value::as_array)
                            .map(|arr| {
                                arr.iter()
                                    .filter_map(|item| {
                                        let id = item.get("id").and_then(Value::as_str)?;
                                        let attrs = item.get("attributes")?;
                                        let body = attrs.get("body").and_then(Value::as_str)?;
                                        Some(ReviewInput {
                                            review_id: id.to_string(),
                                            rating: attrs.get("rating").and_then(Value::as_u64).map(|r| r as u8),
                                            author: attrs.get("reviewerNickname").and_then(Value::as_str).map(ToString::to_string),
                                            text: body.to_string(),
                                        })
                                    })
                                    .collect()
                            })
                            .unwrap_or_default()
                    }
                    _ => {
                        let raw = args
                            .get("reviews")
                            .cloned()
                            .unwrap_or_else(|| json!([]));
                        serde_json::from_value(raw)?
                    }
                };
                let replies =
                    draft_review_replies(&self.ai, platform, app_name, tone, &reviews).await?;
                Ok(json!({
                    "platform": platform,
                    "source": source,
                    "reviews_processed": reviews.len(),
                    "auto_posted": false,
                    "drafts": replies,
                }))
            }
            "ai_optimize_store_metadata" => {
                let req = OptimizeMetadataRequest {
                    platform: req_str("platform")?.to_string(),
                    locale: req_str("locale")?.to_string(),
                    app_name: req_str("app_name")?.to_string(),
                    current_metadata: args
                        .get("current_metadata")
                        .cloned()
                        .unwrap_or_else(|| json!({})),
                    goals: opt_str("goals").map(ToString::to_string),
                };
                optimize_store_metadata(&self.ai, &req).await
            }
            "ai_generate_localized_store_pack" => {
                let proj_path = Path::new(req_str("project_path")?);
                let mut proj = load_project(proj_path)?;
                let selector = opt_str("locales").unwrap_or("project");
                let locales = expand_locale_selector(selector, &proj);
                let slide_indices: Vec<usize> = args
                    .get("slide_indices")
                    .and_then(Value::as_array)
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|v| v.as_u64().map(|n| n as usize))
                            .collect()
                    })
                    .unwrap_or_default();
                let apply_all_slides = opt_bool("apply_slide_bg_to_all_slides", true);
                let req = LocalizedPackRequest {
                    app_name: proj.app_name.clone(),
                    app_description: req_str("app_description")?.to_string(),
                    locales,
                    slide_count: proj.slides.len(),
                    tone: opt_str("tone").unwrap_or("Professional").to_string(),
                    keywords_hint: opt_str("keywords_hint").map(ToString::to_string),
                    whats_new_hint: opt_str("whats_new_hint").map(ToString::to_string),
                    generate_images: opt_bool("generate_images", false),
                    image_style_hint: opt_str("image_style_hint").map(ToString::to_string),
                    image_targets: opt_str_vec("image_targets").unwrap_or_default(),
                    slide_indices,
                    apply_slide_bg_to_all_slides: apply_all_slides,
                };
                let assets_root = proj_path.parent().filter(|p| !p.as_os_str().is_empty());
                let pack = generate_localized_store_pack(&self.ai, &req, assets_root).await?;
                let dry_run = opt_bool("dry_run", true);
                let updated = if !dry_run {
                    let count = apply_localized_pack_to_project(
                        &mut proj,
                        &pack,
                        assets_root,
                        apply_all_slides,
                    );
                    save_project(proj_path, &proj)?;
                    count
                } else {
                    0
                };
                Ok(json!({
                    "dry_run": dry_run,
                    "locales_applied_in_project": updated,
                    "pack": pack,
                }))
            }
            "ai_autopublish_to_stores" => {
                let proj_path = Path::new(req_str("project_path")?).to_path_buf();
                let platforms = opt_str_vec("platforms")
                    .unwrap_or_else(|| vec!["both".to_string()]);
                let opts = AutopublishOptions {
                    project_path: proj_path,
                    app_description: opt_str("app_description")
                        .unwrap_or("Cross-platform mobile app")
                        .to_string(),
                    locales: opt_str("locales").unwrap_or("project").to_string(),
                    platforms,
                    package_name: opt_str("package_name").map(ToString::to_string),
                    app_id: opt_str("app_id").map(ToString::to_string),
                    app_info_id: opt_str("app_info_id").map(ToString::to_string),
                    version_id: opt_str("version_id").map(ToString::to_string),
                    tone: opt_str("tone").unwrap_or("Professional").to_string(),
                    keywords_hint: opt_str("keywords_hint").map(ToString::to_string),
                    whats_new_hint: opt_str("whats_new_hint").map(ToString::to_string),
                    generate_seo: opt_bool("generate_seo", true),
                    generate_images: opt_bool("generate_images", false),
                    image_style_hint: opt_str("image_style_hint").map(ToString::to_string),
                    apply_slide_bg_to_all_slides: opt_bool("apply_slide_bg_to_all_slides", true),
                    replace_existing: opt_bool("replace_existing", false),
                    save_project: opt_bool("save_project", false),
                    commit_google_play: opt_bool("commit_google_play", false),
                    dry_run: opt_bool("dry_run", true),
                };
                let proj_clients = self.resolve_project_config(Some(&opts.project_path)).map(|cfg| {
                    (
                        GooglePlayClient::new(cfg.google_play, self.http.clone()),
                        AppStoreConnectClient::new(cfg.app_store, self.http.clone()),
                    )
                });
                let (gplay_ref, asc_ref) = match proj_clients.as_ref() {
                    Some((gp, asc)) => (gp, asc),
                    None => (&self.gplay, &self.asc),
                };
                autopublish_localized_store_update(&self.ai, gplay_ref, asc_ref, &opts).await
            }

            unknown => bail!("Unknown tool: {unknown}"),
        }
    }

    fn read_resource(uri: &str) -> Result<(&'static str, String)> {
        match uri {
            "shipapp://specs/2026" => {
                let targets: Vec<Value> = DeviceTarget::ALL
                    .iter()
                    .map(|t| {
                        json!({
                            "slug": t.slug(),
                            "platform": format!("{:?}", t.platform()),
                            "width": t.width(),
                            "height": t.height(),
                            "required_default": t.is_required_default(),
                            "fastlane_key": t.fastlane_prefix_or_dir(),
                            "max_bytes": t.max_bytes(),
                        })
                    })
                    .collect();
                let body = json!({
                    "screenshot_targets": targets,
                    "google_play_feature_graphic": {
                        "width": GOOGLE_PLAY_FEATURE_GRAPHIC.0,
                        "height": GOOGLE_PLAY_FEATURE_GRAPHIC.1,
                        "alpha_allowed": false
                    },
                    "google_play_screenshot_max_bytes": GOOGLE_PLAY_SCREENSHOT_MAX_BYTES,
                    "icons": {
                        "app_store_px": APP_STORE_ICON_SIZE,
                        "app_store_alpha_allowed": false,
                        "google_play_px": GOOGLE_PLAY_ICON_SIZE,
                        "google_play_max_bytes": GOOGLE_PLAY_ICON_MAX_BYTES
                    }
                });
                Ok(("application/json", serde_json::to_string_pretty(&body)?))
            }
            "shipapp://locales/popular" => {
                let locales: Vec<Value> = POPULAR_STORE_LOCALES
                    .iter()
                    .map(|l| {
                        json!({
                            "code": l.code,
                            "native_name": l.native_name,
                            "english_name": l.english_name,
                            "apple_fastlane": l.apple_fastlane,
                            "play_fastlane": l.play_fastlane,
                            "rtl": l.rtl,
                        })
                    })
                    .collect();
                Ok(("application/json", serde_json::to_string_pretty(&locales)?))
            }
            "shipapp://auth/setup-guide" => Ok((
                "text/markdown",
                "# ShipApp MCP Authentication Setup\n\n\
                 ## Google Play Console (Android Publisher API v3)\n\
                 - `GOOGLE_PLAY_SERVICE_ACCOUNT_PATH` (or `GOOGLE_APPLICATION_CREDENTIALS`): Path to service account JSON key.\n\
                 - `GOOGLE_PLAY_SERVICE_ACCOUNT_JSON`: Alternative inline or base64-encoded service account JSON.\n\
                 - `GOOGLE_PLAY_ACCESS_TOKEN`: Optional pre-minted OAuth2 Bearer token.\n\
                 - `GOOGLE_PLAY_PACKAGE_NAME`: Optional default Android package name.\n\n\
                 ## Apple App Store Connect API (v1)\n\
                 - `APPLE_ASC_ISSUER_ID`: Issuer UUID from Users and Access > Integrations > App Store Connect API.\n\
                 - `APPLE_ASC_KEY_ID`: 10-character Key ID.\n\
                 - `APPLE_ASC_PRIVATE_KEY_PATH`: Path to `AuthKey_XXXXXXXXXX.p8`.\n\
                 - `APPLE_ASC_PRIVATE_KEY`: Alternative inline or base64-encoded PEM key.\n\
                 - `APPLE_ASC_APP_ID`: Optional default numeric Apple App ID.\n\
                 - `APPLE_ASC_SCOPE`: Optional comma-separated token scopes.\n\n\
                 Run `shipapp-mcp --check-auth` or call `store_auth_status` to verify key parsing without printing secrets.\n"
                    .to_string(),
            )),
            "shipapp://ai/setup-guide" => Ok((
                "text/markdown",
                "# ShipApp AI Provider Setup\n\n\
                 Configure via the **AI Studio** tab (`Ctrl/Cmd+5`, saved to `~/.config/shipapp/ai_config.json` with `0600` permissions) or environment variables:\n\n\
                 - `SHIPAPP_AI_PROVIDER`: `openai` | `gemini` | `claude` | `ollama` | `openai_compatible`\n\
                 - `SHIPAPP_AI_API_KEY`: API key (fallback: `OPENAI_API_KEY`, `GEMINI_API_KEY`/`GOOGLE_API_KEY`, `ANTHROPIC_API_KEY`)\n\
                 - `SHIPAPP_AI_BASE_URL`: Custom endpoint URL (or `OLLAMA_HOST` for Ollama)\n\
                 - `SHIPAPP_AI_MODEL`: Chat model override\n\
                 - `SHIPAPP_AI_IMAGE_PROVIDER`: `openai` | `gemini` (required for image gen when text provider is Claude or Ollama)\n\
                 - `SHIPAPP_AI_IMAGE_API_KEY` / `SHIPAPP_AI_IMAGE_BASE_URL` / `SHIPAPP_AI_IMAGE_MODEL`\n\n\
                 Run `shipapp ai status` or call `ai_config_status` to check readiness safely.\n"
                    .to_string(),
            )),
            other => bail!("Unknown resource URI: {other}"),
        }
    }

    fn get_prompt(name: &str, args: &Value) -> Result<Value> {
        let opt = |k: &str| args.get(k).and_then(Value::as_str).unwrap_or("<unspecified>");
        let (desc, text) = match name {
            "prepare_store_release" => (
                "Pre-release audit across Google Play Console and Apple App Store Connect.",
                format!(
                    "Run a safe pre-release audit:\n1. Call `store_auth_status`.\n2. If project_path is provided ({}), call `shipapp_validate_project`.\n3. For Google Play ({}), call `gplay_list_tracks` and `gplay_list_listings`.\n4. For App Store Connect ({}), call `appstore_list_versions` and `appstore_list_builds`.\n5. Summarize missing metadata, screenshots, or build issues. Do NOT commit or submit anything without explicit confirmation.",
                    opt("project_path"),
                    opt("package_name"),
                    opt("app_id"),
                ),
            ),
            "triage_store_reviews" => (
                "Fetch and triage recent reviews from both stores.",
                format!(
                    "Triage recent reviews:\n1. Call `gplay_list_reviews` for package `{}`.\n2. Call `appstore_list_customer_reviews` for app `{}`.\n3. Group reviews into crashes/bugs, feature requests, and praise.\n4. Draft concise, polite replies (<= 350 chars for Google Play) and ask for approval before calling `gplay_reply_review` or `appstore_reply_customer_review`.",
                    opt("package_name"),
                    opt("app_id"),
                ),
            ),
            "sync_shipapp_to_stores" => (
                "Validate and sync ShipApp assets safely to Google Play and App Store Connect.",
                format!(
                    "Sync ShipApp project `{}` to stores:\n1. Call `shipapp_validate_project`.\n2. Call `shipapp_sync_google_play_assets` with `dry_run=true` and `shipapp_sync_app_store_assets` with `dry_run=true` (version_id: `{}`).\n3. Show the exact file plan and wait for confirmation before uploading with `dry_run=false` (keep `commit=false` on Play until validated).",
                    opt("project_path"),
                    opt("version_id"),
                ),
            ),
            "ai_localize_and_publish" => (
                "Use AI to generate localized SEO metadata, culturally tailored backgrounds, validate, and publish to both stores.",
                format!(
                    "Run end-to-end AI localization & store publishing for `{}`:\n1. Call `ai_config_status` and `store_auth_status`.\n2. Call `ai_generate_localized_store_pack` (or `ai_autopublish_to_stores` with `dry_run=true`) using app_description `{}` and locales `{}` (set `generate_images=true` if per-locale AI backgrounds are desired).\n3. Review every locale's SEO titles, keywords, descriptions, and image plan.\n4. After explicit confirmation, call `ai_autopublish_to_stores` with `dry_run=false` (keep `commit_google_play=false` until validated).",
                    opt("project_path"),
                    opt("app_description"),
                    opt("locales"),
                ),
            ),
            other => bail!("Unknown prompt: {other}"),
        };
        Ok(json!({
            "description": desc,
            "messages": [
                {
                    "role": "user",
                    "content": { "type": "text", "text": text }
                }
            ]
        }))
    }
}

pub async fn serve_stdio<R, W>(server: Arc<McpServer>, mut reader: R, mut writer: W) -> Result<()>
where
    R: AsyncBufRead + Unpin,
    W: AsyncWrite + Unpin,
{
    let mut line = String::new();
    loop {
        line.clear();
        let n = reader.read_line(&mut line).await?;
        if n == 0 {
            break;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(reply) = server.handle_request(trimmed).await {
            writer.write_all(reply.as_bytes()).await?;
            writer.write_all(b"\n").await?;
            writer.flush().await?;
        }
    }
    Ok(())
}

pub mod app_store;
pub mod auth;
pub mod bridge;
pub mod config;
pub mod google_play;
pub mod pipeline;
pub mod protocol;
pub mod server;
pub mod vault;

use anyhow::Result;
use std::sync::Arc;
use tokio::io::BufReader;

pub use app_store::AppStoreConnectClient;
pub use bridge::{AppStoreVersionSummary, PullListingsResult, SyncBothStoresOptions};
pub use config::{
    AppStoreConnectConfig, GooglePlayConfig, LoadedMcpProfile, McpClientKind, McpProfileConfig,
    StoreConfig, VaultStatusKind, delete_project_mcp_configs, delete_project_mcp_configs_in_dir,
    delete_saved_mcp_configs, detect_mcp_binary_command, generate_client_config_snippet,
    has_project_encrypted_vault, has_project_mcp_vault, load_mcp_profile,
    load_project_mcp_profile, load_project_mcp_profile_in_dir, mcp_config_dir,
    mcp_plain_config_path, mcp_project_plain_config_path, mcp_project_plain_config_path_in_dir,
    mcp_project_vault_path, mcp_project_vault_path_in_dir, mcp_project_vaults_dir, mcp_vault_path,
    merge_project_over_global_store_config, project_vault_key_for_path,
    save_mcp_profile_encrypted, save_mcp_profile_plain_paths, save_project_mcp_profile_encrypted,
    save_project_mcp_profile_encrypted_in_dir, save_project_mcp_profile_plain_paths,
    save_project_mcp_profile_plain_paths_in_dir,
};
pub use google_play::GooglePlayClient;
pub use pipeline::{
    McpLogLevel, McpProcessLogEntry, McpProcessSnapshot, McpProcessStep, McpProcessTracker,
    McpRunState, McpStepStatus, StepProgressHandle, format_plain_log, run_mcp_publish_pipeline,
    run_mcp_publish_pipeline_blocking,
};
pub use server::{McpServer, serve_stdio};
pub use vault::{
    ENCRYPTED_FILE_EXT, PassphraseStrength, ShipAppEncryptedEnvelope, decrypt_file, encrypt_file,
    evaluate_passphrase_strength, is_encrypted_envelope_bytes,
};

/// Checks configured store credentials from local vault and environment variables, returning safe JSON diagnostics.
pub fn check_auth_json() -> serde_json::Value {
    StoreConfig::from_env().auth_status_json()
}

/// Checks store credentials merged with an optional project's dedicated encrypted vault.
pub fn check_auth_for_project_json(project_path: Option<&std::path::Path>) -> serde_json::Value {
    match project_path {
        Some(p) => StoreConfig::from_env_for_project(p).auth_status_json(),
        None => check_auth_json(),
    }
}

/// Runs the ShipApp MCP stdio server on a dedicated multi-threaded Tokio runtime.
pub fn run_stdio_blocking() -> Result<()> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    let config = StoreConfig::from_env();
    let server = Arc::new(McpServer::new(config));
    runtime.block_on(async move {
        let stdin = BufReader::new(tokio::io::stdin());
        let stdout = tokio::io::stdout();
        serve_stdio(server, stdin, stdout).await
    })
}

fn build_http_client() -> reqwest::Client {
    reqwest::Client::builder()
        .user_agent(concat!("shipapp-mcp/", env!("CARGO_PKG_VERSION")))
        .build()
        .unwrap_or_else(|_| reqwest::Client::new())
}

/// Runs the end-to-end localized AI SEO + store auto-publish pipeline synchronously from CLI callers.
pub fn autopublish_blocking(
    config: StoreConfig,
    opts: &bridge::AutopublishOptions,
) -> Result<serde_json::Value> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    let http = build_http_client();
    let gplay = GooglePlayClient::new(config.google_play, http.clone());
    let asc = AppStoreConnectClient::new(config.app_store, http);
    let ai = shipapp_ai::AiClient::new(config.ai);
    runtime.block_on(bridge::autopublish_localized_store_update(
        &ai, &gplay, &asc, opts,
    ))
}

/// Exports Fastlane assets once and syncs metadata + images for an in-memory project to Play and/or App Store.
pub fn sync_project_to_stores_blocking(
    config: StoreConfig,
    project: shipapp_core::ShipProject,
    assets_base_dir: Option<std::path::PathBuf>,
    project_label: String,
    opts: &bridge::SyncBothStoresOptions,
) -> Result<serde_json::Value> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    let http = build_http_client();
    let gplay = GooglePlayClient::new(config.google_play, http.clone());
    let asc = AppStoreConnectClient::new(config.app_store, http);
    runtime.block_on(bridge::sync_both_stores_for_project(
        &gplay,
        &asc,
        &project,
        assets_base_dir.as_deref(),
        &project_label,
        opts,
    ))
}

/// Lists iOS App Store versions so Studio UI can display/select an editable version ID.
pub fn fetch_app_store_versions_blocking(
    config: StoreConfig,
    app_id: Option<String>,
) -> Result<Vec<bridge::AppStoreVersionSummary>> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    let asc = AppStoreConnectClient::new(config.app_store, build_http_client());
    runtime.block_on(bridge::fetch_app_store_versions(&asc, app_id.as_deref()))
}

/// Pulls live localized store listings from Google Play and/or App Store Connect synchronously.
pub fn pull_store_listings_blocking(
    config: StoreConfig,
    package_name: Option<String>,
    app_id: Option<String>,
    version_id: Option<String>,
    platforms: Vec<String>,
) -> Result<bridge::PullListingsResult> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    let http = build_http_client();
    let gplay = GooglePlayClient::new(config.google_play, http.clone());
    let asc = AppStoreConnectClient::new(config.app_store, http);
    runtime.block_on(bridge::pull_store_listings(
        &gplay,
        &asc,
        package_name.as_deref(),
        app_id.as_deref(),
        None,
        version_id.as_deref(),
        &platforms,
    ))
}

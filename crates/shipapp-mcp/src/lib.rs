pub mod app_store;
pub mod auth;
pub mod bridge;
pub mod config;
pub mod google_play;
pub mod protocol;
pub mod server;

use anyhow::Result;
use std::sync::Arc;
use tokio::io::BufReader;

pub use app_store::AppStoreConnectClient;
pub use config::{AppStoreConnectConfig, GooglePlayConfig, StoreConfig};
pub use google_play::GooglePlayClient;
pub use server::{McpServer, serve_stdio};

/// Checks configured store credentials from environment variables and returns safe JSON diagnostics.
pub fn check_auth_json() -> serde_json::Value {
    StoreConfig::from_env().auth_status_json()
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

/// Runs the end-to-end localized AI SEO + store auto-publish pipeline synchronously from CLI callers.
pub fn autopublish_blocking(
    config: StoreConfig,
    opts: &bridge::AutopublishOptions,
) -> Result<serde_json::Value> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    let http = reqwest::Client::builder()
        .user_agent(concat!("shipapp-mcp/", env!("CARGO_PKG_VERSION")))
        .build()
        .unwrap_or_else(|_| reqwest::Client::new());
    let gplay = GooglePlayClient::new(config.google_play, http.clone());
    let asc = AppStoreConnectClient::new(config.app_store, http);
    let ai = shipapp_ai::AiClient::new(config.ai);
    runtime.block_on(bridge::autopublish_localized_store_update(
        &ai, &gplay, &asc, opts,
    ))
}

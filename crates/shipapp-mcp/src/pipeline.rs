use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use shipapp_core::{
    ExportLayout, OutputFormat, RenderEngine, ShipProject, UiLang, ValidationSeverity,
    export_project, validate_project,
};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use crate::app_store::AppStoreConnectClient;
use crate::bridge::{
    SyncBothStoresOptions, sync_app_store_project_data_with_progress,
    sync_google_play_project_data_with_progress,
};
use crate::config::StoreConfig;
use crate::google_play::GooglePlayClient;
use crate::protocol::DEFAULT_PROTOCOL_VERSION;
use crate::server::McpServer;

const MAX_LOG_ENTRIES: usize = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum McpStepStatus {
    #[default]
    Pending,
    Running,
    Succeeded,
    Warning,
    Failed,
    Skipped,
    Cancelled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum McpLogLevel {
    Info,
    Step,
    Rpc,
    Success,
    Warn,
    Error,
}

impl McpLogLevel {
    pub fn tag(self) -> &'static str {
        match self {
            Self::Info => "INFO",
            Self::Step => "STEP",
            Self::Rpc => "RPC",
            Self::Success => "OK",
            Self::Warn => "WARN",
            Self::Error => "ERR",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum McpRunState {
    #[default]
    Idle,
    Running,
    Succeeded,
    PartialError,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpProcessStep {
    pub id: String,
    pub title_en: String,
    pub title_vi: String,
    pub mcp_tool: Option<String>,
    pub status: McpStepStatus,
    pub detail: String,
    pub progress_done: usize,
    pub progress_total: usize,
    pub started_at_ms: Option<u64>,
    pub elapsed_ms: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpProcessLogEntry {
    pub seq: u64,
    pub timestamp_label: String,
    pub elapsed_ms: u64,
    pub level: McpLogLevel,
    pub stage: String,
    pub mcp_tool: Option<String>,
    pub message: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct McpProcessSnapshot {
    pub run_id: u64,
    pub mode_label: String,
    pub dry_run: bool,
    pub project_name: String,
    pub app_version: String,
    pub credential_scope: String,
    pub state: McpRunState,
    pub overall_pct: f32,
    pub active_step_id: Option<String>,
    pub active_message: String,
    pub elapsed_ms: u64,
    pub steps: Vec<McpProcessStep>,
    pub logs: Vec<McpProcessLogEntry>,
    pub final_report: Option<Value>,
    pub error_summary: Option<String>,
}

pub struct McpProcessTracker {
    started_at: Instant,
    next_seq: u64,
    snapshot: McpProcessSnapshot,
}

impl Default for McpProcessTracker {
    fn default() -> Self {
        Self {
            started_at: Instant::now(),
            next_seq: 1,
            snapshot: McpProcessSnapshot::default(),
        }
    }
}

impl McpProcessTracker {
    pub fn idle() -> Self {
        Self::default()
    }

    #[allow(clippy::too_many_arguments)]
    pub fn new_publish_run(
        run_id: u64,
        dry_run: bool,
        project_name: String,
        app_version: String,
        credential_scope: String,
        want_play: bool,
        want_asc: bool,
        needs_export: bool,
    ) -> Self {
        let mk_step = |id: &str,
                       title_en: &str,
                       title_vi: &str,
                       tool: Option<&str>,
                       skip: bool,
                       skip_msg: &str| {
            McpProcessStep {
                id: id.to_string(),
                title_en: title_en.to_string(),
                title_vi: title_vi.to_string(),
                mcp_tool: tool.map(str::to_string),
                status: if skip {
                    McpStepStatus::Skipped
                } else {
                    McpStepStatus::Pending
                },
                detail: if skip {
                    skip_msg.to_string()
                } else {
                    String::new()
                },
                progress_done: 0,
                progress_total: 0,
                started_at_ms: None,
                elapsed_ms: None,
            }
        };

        let steps = vec![
            mk_step(
                "mcp_handshake",
                "MCP Session Handshake",
                "Khởi tạo phiên MCP",
                Some("initialize"),
                false,
                "",
            ),
            mk_step(
                "auth_verify",
                "Verify Store Auth & Vault",
                "Xác thực khóa & Vault mã hóa",
                Some("store_auth_status"),
                false,
                "",
            ),
            mk_step(
                "validate",
                "Store Compliance Check",
                "Kiểm tra tuân thủ Store",
                Some("shipapp_validate_project"),
                false,
                "",
            ),
            mk_step(
                "export_assets",
                "Render Fastlane Asset Pack",
                "Xuất gói ảnh Fastlane",
                Some("shipapp_export_assets"),
                !needs_export,
                "Metadata only — no images to render",
            ),
            mk_step(
                "google_play",
                "Sync Google Play Console",
                "Đồng bộ Google Play Console",
                Some("shipapp_sync_google_play_assets"),
                !want_play,
                "Platform not selected",
            ),
            mk_step(
                "app_store",
                "Sync Apple App Store Connect",
                "Đồng bộ Apple App Store Connect",
                Some("shipapp_sync_app_store_assets"),
                !want_asc,
                "Platform not selected",
            ),
            mk_step(
                "finalize",
                "Finalize & Cleanup",
                "Hoàn tất & Dọn file tạm",
                None,
                false,
                "",
            ),
        ];

        let mut tracker = Self {
            started_at: Instant::now(),
            next_seq: 1,
            snapshot: McpProcessSnapshot {
                run_id,
                mode_label: if dry_run {
                    "DRY-RUN".to_string()
                } else {
                    "LIVE".to_string()
                },
                dry_run,
                project_name: project_name.clone(),
                app_version: app_version.clone(),
                credential_scope: credential_scope.clone(),
                state: McpRunState::Running,
                overall_pct: 2.0,
                active_step_id: Some("mcp_handshake".to_string()),
                active_message: "Initializing MCP publish pipeline…".to_string(),
                elapsed_ms: 0,
                steps,
                logs: Vec::new(),
                final_report: None,
                error_summary: None,
            },
        };
        tracker.log(
            McpLogLevel::Info,
            "pipeline",
            None,
            format!(
                "Run #{run_id} started ({}) for {project_name} v{app_version} [scope: {credential_scope}]",
                if dry_run { "DRY-RUN" } else { "LIVE" }
            ),
        );
        tracker
    }

    pub fn elapsed_ms(&self) -> u64 {
        self.started_at.elapsed().as_millis() as u64
    }

    fn recompute_pct(&mut self) {
        if self.snapshot.steps.is_empty() {
            return;
        }
        let mut active_weight = 0.0f32;
        let mut total_weight = 0.0f32;
        for step in &self.snapshot.steps {
            if step.status == McpStepStatus::Skipped {
                continue;
            }
            total_weight += 1.0;
            active_weight += match step.status {
                McpStepStatus::Succeeded | McpStepStatus::Warning | McpStepStatus::Failed => 1.0,
                McpStepStatus::Running => {
                    if step.progress_total > 0 {
                        (step.progress_done as f32 / step.progress_total as f32).clamp(0.05, 0.95)
                    } else {
                        0.35
                    }
                }
                McpStepStatus::Pending | McpStepStatus::Skipped | McpStepStatus::Cancelled => 0.0,
            };
        }
        if total_weight > 0.0 {
            self.snapshot.overall_pct = ((active_weight / total_weight) * 100.0).clamp(0.0, 100.0);
        }
    }

    pub fn start_step(&mut self, step_id: &str, detail: impl Into<String>) {
        let now = self.elapsed_ms();
        let detail_s = detail.into();
        let mut tool_name = None;
        if let Some(step) = self.snapshot.steps.iter_mut().find(|s| s.id == step_id) {
            step.status = McpStepStatus::Running;
            step.started_at_ms = Some(now);
            step.detail = detail_s.clone();
            tool_name = step.mcp_tool.clone();
        }
        self.snapshot.active_step_id = Some(step_id.to_string());
        self.snapshot.active_message = detail_s.clone();
        self.snapshot.elapsed_ms = now;
        self.recompute_pct();
        self.log(McpLogLevel::Step, step_id, tool_name.as_deref(), detail_s);
    }

    pub fn update_step_progress(
        &mut self,
        step_id: &str,
        done: usize,
        total: usize,
        detail: impl Into<String>,
    ) {
        let detail_s = detail.into();
        if let Some(step) = self.snapshot.steps.iter_mut().find(|s| s.id == step_id) {
            step.progress_done = done;
            step.progress_total = total;
            step.detail = detail_s.clone();
        }
        self.snapshot.active_message = detail_s;
        self.snapshot.elapsed_ms = self.elapsed_ms();
        self.recompute_pct();
    }

    pub fn finish_step(&mut self, step_id: &str, status: McpStepStatus, detail: impl Into<String>) {
        let now = self.elapsed_ms();
        let detail_s = detail.into();
        let mut tool_name = None;
        if let Some(step) = self.snapshot.steps.iter_mut().find(|s| s.id == step_id) {
            step.status = status;
            step.detail = detail_s.clone();
            let started = step.started_at_ms.unwrap_or(now);
            step.elapsed_ms = Some(now.saturating_sub(started));
            if matches!(status, McpStepStatus::Succeeded | McpStepStatus::Warning)
                && step.progress_total > 0
            {
                step.progress_done = step.progress_total;
            }
            tool_name = step.mcp_tool.clone();
        }
        self.snapshot.elapsed_ms = now;
        self.recompute_pct();
        let level = match status {
            McpStepStatus::Succeeded => McpLogLevel::Success,
            McpStepStatus::Warning | McpStepStatus::Cancelled => McpLogLevel::Warn,
            McpStepStatus::Failed => McpLogLevel::Error,
            McpStepStatus::Pending | McpStepStatus::Running | McpStepStatus::Skipped => {
                McpLogLevel::Info
            }
        };
        if !detail_s.is_empty() {
            self.log(level, step_id, tool_name.as_deref(), detail_s);
        }
    }

    pub fn mark_remaining_cancelled(&mut self) {
        for step in &mut self.snapshot.steps {
            if matches!(step.status, McpStepStatus::Pending | McpStepStatus::Running) {
                step.status = McpStepStatus::Cancelled;
                if step.detail.is_empty() {
                    step.detail = "Cancelled by user".to_string();
                }
            }
        }
    }

    pub fn log(
        &mut self,
        level: McpLogLevel,
        stage: &str,
        mcp_tool: Option<&str>,
        message: impl Into<String>,
    ) {
        let elapsed_ms = self.elapsed_ms();
        let entry = McpProcessLogEntry {
            seq: self.next_seq,
            timestamp_label: format!("+{:.2}s", elapsed_ms as f64 / 1000.0),
            elapsed_ms,
            level,
            stage: stage.to_string(),
            mcp_tool: mcp_tool.map(str::to_string),
            message: message.into(),
        };
        self.next_seq += 1;
        if self.snapshot.logs.len() >= MAX_LOG_ENTRIES {
            let overflow = self.snapshot.logs.len() + 1 - MAX_LOG_ENTRIES;
            self.snapshot.logs.drain(0..overflow);
        }
        self.snapshot.logs.push(entry);
        self.snapshot.elapsed_ms = elapsed_ms;
    }

    pub fn finish_run(
        &mut self,
        state: McpRunState,
        final_report: Option<Value>,
        error_summary: Option<String>,
    ) {
        let now = self.elapsed_ms();
        self.snapshot.state = state;
        self.snapshot.elapsed_ms = now;
        self.snapshot.active_step_id = None;
        self.snapshot.final_report = final_report;
        self.snapshot.error_summary = error_summary.clone();
        if matches!(state, McpRunState::Succeeded | McpRunState::PartialError) {
            self.snapshot.overall_pct = 100.0;
        }
        self.snapshot.active_message = match state {
            McpRunState::Succeeded => format!("Completed in {:.2}s", now as f64 / 1000.0),
            McpRunState::PartialError => {
                error_summary.unwrap_or_else(|| "Completed with errors on one or more stores".into())
            }
            McpRunState::Failed => error_summary.unwrap_or_else(|| "Publish pipeline failed".into()),
            McpRunState::Cancelled => "Cancelled by user".to_string(),
            McpRunState::Running => "Running…".to_string(),
            McpRunState::Idle => String::new(),
        };
    }

    pub fn snapshot(&self) -> McpProcessSnapshot {
        let mut snap = self.snapshot.clone();
        if snap.state == McpRunState::Running {
            snap.elapsed_ms = self.elapsed_ms();
        }
        snap
    }
}

/// Formats a process snapshot's steps and logs into a clean plaintext dump suitable for clipboard copy.
pub fn format_plain_log(snap: &McpProcessSnapshot) -> String {
    let mut lines = Vec::new();
    lines.push(format!(
        "=== ShipApp MCP Publish Log (Run #{} | {} | {:?} | {:.2}s | scope={}) ===",
        snap.run_id,
        snap.mode_label,
        snap.state,
        snap.elapsed_ms as f64 / 1000.0,
        snap.credential_scope
    ));
    lines.push(format!("Project: {} v{}", snap.project_name, snap.app_version));
    lines.push(String::new());
    lines.push("-- Steps --".to_string());
    for (idx, s) in snap.steps.iter().enumerate() {
        let dur = s
            .elapsed_ms
            .map(|ms| format!(" ({ms} ms)"))
            .unwrap_or_default();
        let tool = s
            .mcp_tool
            .as_deref()
            .map(|t| format!(" [{t}]"))
            .unwrap_or_default();
        lines.push(format!(
            "{}. [{:?}] {}{}{}: {}",
            idx + 1,
            s.status,
            s.title_en,
            tool,
            dur,
            s.detail
        ));
    }
    lines.push(String::new());
    lines.push("-- Live Logs --".to_string());
    for entry in &snap.logs {
        let tool = entry
            .mcp_tool
            .as_deref()
            .map(|t| format!(" [{t}]"))
            .unwrap_or_default();
        lines.push(format!(
            "[{}] {} ({}){} {}",
            entry.timestamp_label,
            entry.level.tag(),
            entry.stage,
            tool,
            entry.message
        ));
    }
    if let Some(err) = &snap.error_summary {
        lines.push(String::new());
        lines.push(format!("ERROR: {err}"));
    }
    lines.join("\n")
}

/// Lightweight handle passed into sync bridge functions to emit live logs, step progress, and honor cancellation.
#[derive(Clone)]
pub struct StepProgressHandle {
    tracker: Arc<Mutex<McpProcessTracker>>,
    cancel: Arc<AtomicBool>,
    stage: &'static str,
}

impl StepProgressHandle {
    pub fn new(
        tracker: Arc<Mutex<McpProcessTracker>>,
        cancel: Arc<AtomicBool>,
        stage: &'static str,
    ) -> Self {
        Self {
            tracker,
            cancel,
            stage,
        }
    }

    pub fn log(&self, level: McpLogLevel, mcp_tool: Option<&str>, message: impl Into<String>) {
        if let Ok(mut guard) = self.tracker.lock() {
            guard.log(level, self.stage, mcp_tool, message);
        }
    }

    pub fn progress(&self, done: usize, total: usize, detail: impl Into<String>) {
        if let Ok(mut guard) = self.tracker.lock() {
            guard.update_step_progress(self.stage, done, total, detail);
        }
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancel.load(Ordering::SeqCst)
    }

    pub fn check_cancelled(&self) -> Result<()> {
        if self.is_cancelled() {
            bail!("MCP publish cancelled by user");
        }
        Ok(())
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

fn temp_pipeline_export_dir() -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    std::env::temp_dir().join(format!("shipapp_mcp_pub_{nanos}"))
}

fn parse_tool_result_json(rpc_reply: &str) -> Result<Value> {
    let envelope: Value = serde_json::from_str(rpc_reply)?;
    if let Some(err) = envelope.get("error") {
        let msg = err
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or("MCP JSON-RPC error");
        bail!("{msg}");
    }
    let is_err = envelope
        .pointer("/result/isError")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let text = envelope
        .pointer("/result/content/0/text")
        .and_then(Value::as_str)
        .unwrap_or("{}");
    if is_err {
        bail!("{text}");
    }
    serde_json::from_str(text).or_else(|_| Ok(json!({ "text": text })))
}

fn abort_cancelled(
    tracker: &Arc<Mutex<McpProcessTracker>>,
    temp_dir: Option<&PathBuf>,
) -> Value {
    if let Some(dir) = temp_dir
        && dir.exists()
    {
        let _ = fs::remove_dir_all(dir);
    }
    if let Ok(mut t) = tracker.lock() {
        t.mark_remaining_cancelled();
        t.log(
            McpLogLevel::Warn,
            "pipeline",
            None,
            "MCP publish pipeline cancelled cleanly (temp files removed).",
        );
        t.finish_run(McpRunState::Cancelled, None, Some("Cancelled by user".into()));
    }
    json!({
        "cancelled": true,
        "all_succeeded": false,
    })
}

/// Runs the instrumented 7-stage MCP publish pipeline asynchronously.
/// Executes real JSON-RPC 2.0 handshake & auth checks on `McpServer`, renders Fastlane assets once,
/// and streams live per-locale/per-image progress into `tracker`.
#[allow(clippy::too_many_arguments)]
pub async fn run_mcp_publish_pipeline(
    config: StoreConfig,
    project: ShipProject,
    assets_base_dir: Option<PathBuf>,
    project_label: String,
    opts: &SyncBothStoresOptions,
    tracker: Arc<Mutex<McpProcessTracker>>,
    cancel: Arc<AtomicBool>,
) -> Result<Value> {
    let (want_play, want_asc) = platform_flags(&opts.platforms);
    if !want_play && !want_asc {
        let msg = "No valid target platforms specified (use google_play, app_store, or both)";
        if let Ok(mut t) = tracker.lock() {
            t.finish_step("mcp_handshake", McpStepStatus::Failed, msg);
            t.finish_run(McpRunState::Failed, None, Some(msg.to_string()));
        }
        bail!("{msg}");
    }

    let needs_files =
        opts.include_screenshots || (want_play && (opts.include_feature_graphic || opts.include_icon));

    if cancel.load(Ordering::SeqCst) {
        return Ok(abort_cancelled(&tracker, None));
    }

    // ---- Stage 1: Real MCP JSON-RPC 2.0 Handshake ----
    if let Ok(mut t) = tracker.lock() {
        t.start_step("mcp_handshake", "Sending JSON-RPC 2.0 initialize to McpServer…");
    }
    let server = McpServer::new(config.clone());
    let init_req = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {
            "protocolVersion": DEFAULT_PROTOCOL_VERSION,
            "capabilities": {},
            "clientInfo": { "name": "shipapp-studio", "version": env!("CARGO_PKG_VERSION") }
        }
    })
    .to_string();
    let init_reply = server.handle_request(&init_req).await;
    let init_ok = init_reply.as_deref().and_then(|r| serde_json::from_str::<Value>(r).ok());
    let proto_ver = init_ok
        .as_ref()
        .and_then(|v| v.pointer("/result/protocolVersion"))
        .and_then(Value::as_str)
        .unwrap_or(DEFAULT_PROTOCOL_VERSION)
        .to_string();
    let server_name = init_ok
        .as_ref()
        .and_then(|v| v.pointer("/result/serverInfo/name"))
        .and_then(Value::as_str)
        .unwrap_or("shipapp-mcp")
        .to_string();
    let server_ver = init_ok
        .as_ref()
        .and_then(|v| v.pointer("/result/serverInfo/version"))
        .and_then(Value::as_str)
        .unwrap_or(env!("CARGO_PKG_VERSION"))
        .to_string();

    let initialized_note = json!({
        "jsonrpc": "2.0",
        "method": "notifications/initialized",
        "params": {}
    })
    .to_string();
    let _ = server.handle_request(&initialized_note).await;

    if let Ok(mut t) = tracker.lock() {
        t.log(
            McpLogLevel::Rpc,
            "mcp_handshake",
            Some("initialize"),
            format!("← {server_name} v{server_ver} (protocol {proto_ver})"),
        );
        t.finish_step(
            "mcp_handshake",
            McpStepStatus::Succeeded,
            format!("Connected: {server_name} v{server_ver} (MCP {proto_ver})"),
        );
    }

    if cancel.load(Ordering::SeqCst) {
        return Ok(abort_cancelled(&tracker, None));
    }

    // ---- Stage 2: Verify Store Auth & Encrypted Vault via MCP tool ----
    if let Ok(mut t) = tracker.lock() {
        t.start_step("auth_verify", "Calling MCP tool store_auth_status (redacted)…");
    }
    let auth_req = json!({
        "jsonrpc": "2.0",
        "id": 2,
        "method": "tools/call",
        "params": {
            "name": "store_auth_status",
            "arguments": {}
        }
    })
    .to_string();
    let auth_reply = server
        .handle_request(&auth_req)
        .await
        .unwrap_or_else(|| "{}".to_string());
    let auth_status = parse_tool_result_json(&auth_reply).unwrap_or_else(|_| config.auth_status_json());

    let gp_ok = auth_status["google_play"]["key_valid"] == true;
    let asc_ok = auth_status["app_store_connect"]["key_valid"] == true;
    let vault_locked = auth_status["vault"]["locked"] == true;
    let vault_scope = auth_status["vault"]["scope"]
        .as_str()
        .unwrap_or("none")
        .to_string();
    let gp_email = auth_status["google_play"]["client_email"]
        .as_str()
        .unwrap_or("unset");
    let asc_issuer = auth_status["app_store_connect"]["issuer_id_masked"]
        .as_str()
        .unwrap_or("unset");

    if let Ok(mut t) = tracker.lock() {
        t.log(
            McpLogLevel::Rpc,
            "auth_verify",
            Some("store_auth_status"),
            format!(
                "scope={vault_scope} | vault_locked={vault_locked} | play_ready={gp_ok} ({gp_email}) | apple_ready={asc_ok} ({asc_issuer})"
            ),
        );
    }

    if !opts.dry_run {
        if vault_locked {
            let msg = "Encrypted vault is locked. Unlock the vault before running a live MCP publish.";
            if let Ok(mut t) = tracker.lock() {
                t.finish_step("auth_verify", McpStepStatus::Failed, msg);
                t.finish_run(McpRunState::Failed, None, Some(msg.to_string()));
            }
            bail!("{msg}");
        }
        let no_ready_platform = (!want_play || !gp_ok) && (!want_asc || !asc_ok);
        if no_ready_platform {
            let msg = "No valid credentials found for the selected store platform(s). Configure keys in MCP tab or unlock the project vault.";
            if let Ok(mut t) = tracker.lock() {
                t.finish_step("auth_verify", McpStepStatus::Failed, msg);
                t.finish_run(McpRunState::Failed, None, Some(msg.to_string()));
            }
            bail!("{msg}");
        }
        if (want_play && !gp_ok) || (want_asc && !asc_ok) {
            let missing = if want_play && !gp_ok {
                "Google Play key missing/invalid — Apple sync will still proceed."
            } else {
                "Apple App Store key missing/invalid — Google Play sync will still proceed."
            };
            if let Ok(mut t) = tracker.lock() {
                t.finish_step("auth_verify", McpStepStatus::Warning, missing);
            }
        } else if let Ok(mut t) = tracker.lock() {
            t.finish_step(
                "auth_verify",
                McpStepStatus::Succeeded,
                format!("Credentials ready (scope: {vault_scope})"),
            );
        }
    } else if let Ok(mut t) = tracker.lock() {
        let status = if vault_locked {
            McpStepStatus::Warning
        } else {
            McpStepStatus::Succeeded
        };
        let detail = if vault_locked {
            format!("Dry-run OK (vault locked; scope: {vault_scope})")
        } else {
            format!("Auth checked (scope: {vault_scope}, Play={gp_ok}, Apple={asc_ok})")
        };
        t.finish_step("auth_verify", status, detail);
    }

    if cancel.load(Ordering::SeqCst) {
        return Ok(abort_cancelled(&tracker, None));
    }

    // ---- Stage 3: Store Compliance Check ----
    if let Ok(mut t) = tracker.lock() {
        t.start_step(
            "validate",
            "Validating project against 2026 Apple & Google Play rules…",
        );
    }
    let report = validate_project(&project, assets_base_dir.as_deref());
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
        let msg = format!(
            "Project validation failed before live store publish: {}",
            errs.join("; ")
        );
        if let Ok(mut t) = tracker.lock() {
            t.finish_step("validate", McpStepStatus::Failed, &msg);
            t.finish_run(McpRunState::Failed, None, Some(msg.clone()));
        }
        bail!("{msg}");
    }
    if let Ok(mut t) = tracker.lock() {
        let st = if report.error_count() > 0 {
            McpStepStatus::Warning
        } else {
            McpStepStatus::Succeeded
        };
        t.finish_step(
            "validate",
            st,
            format!(
                "{} pass • {} warn • {} error",
                report.pass_count(),
                report.warning_count(),
                report.error_count()
            ),
        );
    }

    if cancel.load(Ordering::SeqCst) {
        return Ok(abort_cancelled(&tracker, None));
    }

    // ---- Stage 4: Render Fastlane Asset Pack Once ----
    let (shared_export_dir, is_temp) = if needs_files {
        let dir = temp_pipeline_export_dir();
        if let Ok(mut t) = tracker.lock() {
            t.start_step("export_assets", "Rendering Fastlane PNG asset pack…");
        }
        let mut exp_proj = project.clone();
        exp_proj.export.output_dir = dir.to_string_lossy().to_string();
        exp_proj.export.layout = ExportLayout::Fastlane;
        exp_proj.export.image_format = OutputFormat::Png;
        exp_proj.export.create_zip = false;
        let base_dir = assets_base_dir.clone();
        let tracker_exp = tracker.clone();
        let cancel_exp = cancel.clone();
        let exp_res = tokio::task::spawn_blocking(move || {
            let mut engine = RenderEngine::new();
            export_project(&mut engine, &exp_proj, base_dir.as_deref(), |p| {
                if !cancel_exp.load(Ordering::SeqCst)
                    && let Ok(mut t) = tracker_exp.lock()
                {
                    t.update_step_progress(
                        "export_assets",
                        p.completed,
                        p.total.max(1),
                        format!("[{}/{}] {}", p.completed, p.total, p.current_item),
                    );
                }
            })
        })
        .await;

        let summary = match exp_res {
            Ok(Ok(s)) => s,
            Ok(Err(e)) => {
                let _ = fs::remove_dir_all(&dir);
                let msg = format!("Fastlane export failed: {e}");
                if let Ok(mut t) = tracker.lock() {
                    t.finish_step("export_assets", McpStepStatus::Failed, &msg);
                    t.finish_run(McpRunState::Failed, None, Some(msg.clone()));
                }
                return Err(e);
            }
            Err(join_err) => {
                let _ = fs::remove_dir_all(&dir);
                let msg = format!("Fastlane export worker panicked: {join_err}");
                if let Ok(mut t) = tracker.lock() {
                    t.finish_step("export_assets", McpStepStatus::Failed, &msg);
                    t.finish_run(McpRunState::Failed, None, Some(msg.clone()));
                }
                bail!("{msg}");
            }
        };

        if let Ok(mut t) = tracker.lock() {
            t.finish_step(
                "export_assets",
                McpStepStatus::Succeeded,
                format!(
                    "Rendered {} files ({:.2} MB) in {} ms",
                    summary.files_written.len(),
                    summary.total_bytes as f64 / (1024.0 * 1024.0),
                    summary.elapsed_ms
                ),
            );
        }
        (dir, true)
    } else {
        (PathBuf::new(), false)
    };
    let shared_opt = needs_files.then_some(shared_export_dir.as_path());
    let temp_guard = is_temp.then_some(&shared_export_dir);

    if cancel.load(Ordering::SeqCst) {
        return Ok(abort_cancelled(&tracker, temp_guard));
    }

    let selected_locales: Vec<String> = match &opts.locales {
        Some(list) if !list.is_empty() => list.clone(),
        _ => project.locales.iter().map(|l| l.code.clone()).collect(),
    };

    let http = crate::build_http_client();
    let gplay = GooglePlayClient::new(config.google_play.clone(), http.clone());
    let asc = AppStoreConnectClient::new(config.app_store.clone(), http);

    let mut all_succeeded = true;

    // ---- Stage 5: Google Play Console Sync ----
    let gplay_json = if want_play {
        if let Ok(mut t) = tracker.lock() {
            t.start_step(
                "google_play",
                if opts.dry_run {
                    "Building Google Play dry-run plan…"
                } else {
                    "Syncing listings & images to Google Play Console…"
                },
            );
        }
        let gp_progress = StepProgressHandle::new(tracker.clone(), cancel.clone(), "google_play");
        match sync_google_play_project_data_with_progress(
            &gplay,
            &project,
            assets_base_dir.as_deref(),
            &project_label,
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
            Some(&gp_progress),
        )
        .await
        {
            Ok(v) => {
                let summary_msg = if opts.dry_run {
                    format!(
                        "Planned {} metadata locale(s), {} image file(s)",
                        v.get("planned_metadata")
                            .and_then(Value::as_array)
                            .map_or(0, Vec::len),
                        v.get("total_files").and_then(Value::as_u64).unwrap_or(0)
                    )
                } else {
                    format!(
                        "Edit {} ({})",
                        v.get("edit_id").and_then(Value::as_str).unwrap_or("ok"),
                        if v.get("committed").and_then(Value::as_bool) == Some(true) {
                            "committed"
                        } else {
                            "validated, uncommitted"
                        }
                    )
                };
                if let Ok(mut t) = tracker.lock() {
                    t.finish_step("google_play", McpStepStatus::Succeeded, summary_msg);
                }
                Some(v)
            }
            Err(e) => {
                if cancel.load(Ordering::SeqCst) {
                    return Ok(abort_cancelled(&tracker, temp_guard));
                }
                all_succeeded = false;
                let msg = e.to_string();
                if let Ok(mut t) = tracker.lock() {
                    t.finish_step("google_play", McpStepStatus::Failed, &msg);
                }
                Some(json!({ "error": msg }))
            }
        }
    } else {
        None
    };

    if cancel.load(Ordering::SeqCst) {
        return Ok(abort_cancelled(&tracker, temp_guard));
    }

    // ---- Stage 6: Apple App Store Connect Sync ----
    let asc_json = if want_asc {
        if let Ok(mut t) = tracker.lock() {
            t.start_step(
                "app_store",
                if opts.dry_run {
                    "Building App Store Connect dry-run plan…"
                } else {
                    "Syncing metadata & screenshots to App Store Connect…"
                },
            );
        }
        let asc_progress = StepProgressHandle::new(tracker.clone(), cancel.clone(), "app_store");
        match sync_app_store_project_data_with_progress(
            &asc,
            &project,
            assets_base_dir.as_deref(),
            &project_label,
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
            Some(&asc_progress),
        )
        .await
        {
            Ok(v) => {
                let summary_msg = if opts.dry_run {
                    format!(
                        "Planned {} metadata locale(s), {} screenshot(s)",
                        v.get("planned_metadata")
                            .and_then(Value::as_array)
                            .map_or(0, Vec::len),
                        v.get("total_files").and_then(Value::as_u64).unwrap_or(0)
                    )
                } else {
                    format!(
                        "Version {} synced ({} localization(s))",
                        v.get("version_id").and_then(Value::as_str).unwrap_or("ok"),
                        v.get("metadata_updated")
                            .and_then(Value::as_array)
                            .map_or(0, Vec::len)
                    )
                };
                if let Ok(mut t) = tracker.lock() {
                    t.finish_step("app_store", McpStepStatus::Succeeded, summary_msg);
                }
                Some(v)
            }
            Err(e) => {
                if cancel.load(Ordering::SeqCst) {
                    return Ok(abort_cancelled(&tracker, temp_guard));
                }
                all_succeeded = false;
                let msg = e.to_string();
                if let Ok(mut t) = tracker.lock() {
                    t.finish_step("app_store", McpStepStatus::Failed, &msg);
                }
                Some(json!({ "error": msg }))
            }
        }
    } else {
        None
    };

    // ---- Stage 7: Finalize & Cleanup ----
    if let Ok(mut t) = tracker.lock() {
        t.start_step("finalize", "Cleaning temporary export files & building report…");
    }
    if is_temp {
        let _ = fs::remove_dir_all(&shared_export_dir);
    }

    let elapsed_ms = tracker.lock().map(|t| t.elapsed_ms()).unwrap_or(0);
    let final_report = json!({
        "dry_run": opts.dry_run,
        "project": project_label,
        "app_version": project.app_version,
        "credential_scope": config.credential_scope,
        "platforms": opts.platforms,
        "locales": selected_locales,
        "validation": validation_json,
        "google_play": gplay_json,
        "app_store": asc_json,
        "all_succeeded": all_succeeded,
        "elapsed_ms": elapsed_ms,
    });

    if let Ok(mut t) = tracker.lock() {
        if all_succeeded {
            t.finish_step(
                "finalize",
                McpStepStatus::Succeeded,
                format!("Report ready ({} ms total, temp cleaned)", elapsed_ms),
            );
            t.finish_run(McpRunState::Succeeded, Some(final_report.clone()), None);
        } else {
            let err_summary = "One or more store targets reported an error. Inspect the failed step or report JSON.".to_string();
            t.finish_step("finalize", McpStepStatus::Warning, &err_summary);
            t.finish_run(
                McpRunState::PartialError,
                Some(final_report.clone()),
                Some(err_summary),
            );
        }
    }

    Ok(final_report)
}

/// Blocking wrapper around `run_mcp_publish_pipeline` for GPUI background executors.
#[allow(clippy::too_many_arguments)]
pub fn run_mcp_publish_pipeline_blocking(
    config: StoreConfig,
    project: ShipProject,
    assets_base_dir: Option<PathBuf>,
    project_label: String,
    opts: &SyncBothStoresOptions,
    tracker: Arc<Mutex<McpProcessTracker>>,
    cancel: Arc<AtomicBool>,
) -> Result<Value> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    runtime.block_on(run_mcp_publish_pipeline(
        config,
        project,
        assets_base_dir,
        project_label,
        opts,
        tracker,
        cancel,
    ))
}

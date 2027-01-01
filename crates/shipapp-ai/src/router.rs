use anyhow::{Result, bail};
use serde::Serialize;
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock, RwLock};
use std::time::{Duration, Instant};

use crate::client::{
    AiClient, ChatMessage, ChatOptions, GeneratedImage, ImageAspect, ProviderRateLimitHeaders,
    TokenUsage, UpstreamError, build_http_client,
};
use crate::config::{
    AccountTier, AiAccount, AiConfig, AiProviderKind, ComboModel, RoutingStrategy, ai_quota_path,
    mask_proxy_url, mask_secret,
};
use crate::quota::{
    AccountQuotaSnapshot, AccountQuotaUsage, QuotaAlertLevel, QuotaLedgerFile, QuotaResetScope,
    QuotaSummarySnapshot, current_utc_period_keys, evaluate_quota_status, load_quota_ledger,
    save_quota_ledger, seconds_until_next_utc_day, seconds_until_next_utc_month, unix_now_secs,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailureKind {
    RateLimited,
    QuotaOrBillingExhausted,
    AuthOrBanned,
    TransientUpstream,
    ModelNotFound,
    BadRequest,
}

impl FailureKind {
    pub fn should_failover(self) -> bool {
        !matches!(self, Self::BadRequest)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::RateLimited => "rate_limited",
            Self::QuotaOrBillingExhausted => "quota_exhausted",
            Self::AuthOrBanned => "auth_or_banned",
            Self::TransientUpstream => "transient_error",
            Self::ModelNotFound => "model_not_found",
            Self::BadRequest => "bad_request",
        }
    }
}

pub fn classify_error(err: &anyhow::Error) -> (FailureKind, Option<u64>) {
    if let Some(up) = err.downcast_ref::<UpstreamError>() {
        let lower = up.message.to_ascii_lowercase();
        let retry_after = up.retry_after_secs;
        match up.status {
            Some(429) => return (FailureKind::RateLimited, retry_after),
            Some(402) => return (FailureKind::QuotaOrBillingExhausted, retry_after),
            Some(401) | Some(403) => return (FailureKind::AuthOrBanned, retry_after),
            Some(404) => return (FailureKind::ModelNotFound, retry_after),
            Some(500..=599) => return (FailureKind::TransientUpstream, retry_after),
            Some(400) => {
                if looks_like_rate_limit(&lower) {
                    return (FailureKind::RateLimited, retry_after);
                }
                if looks_like_quota(&lower) {
                    return (FailureKind::QuotaOrBillingExhausted, retry_after);
                }
                return (FailureKind::BadRequest, None);
            }
            _ => {
                if up.is_network_or_proxy {
                    return (FailureKind::TransientUpstream, retry_after);
                }
            }
        }
        if looks_like_rate_limit(&lower) {
            return (FailureKind::RateLimited, retry_after);
        }
        if looks_like_quota(&lower) {
            return (FailureKind::QuotaOrBillingExhausted, retry_after);
        }
        return (FailureKind::TransientUpstream, retry_after);
    }

    let lower = err.to_string().to_ascii_lowercase();
    if looks_like_rate_limit(&lower) {
        (FailureKind::RateLimited, None)
    } else if looks_like_quota(&lower) {
        (FailureKind::QuotaOrBillingExhausted, None)
    } else {
        (FailureKind::TransientUpstream, None)
    }
}

fn looks_like_rate_limit(lower: &str) -> bool {
    lower.contains("rate limit")
        || lower.contains("rate_limit")
        || lower.contains("too many requests")
        || lower.contains("resource_exhausted")
        || lower.contains("429")
}

fn looks_like_quota(lower: &str) -> bool {
    lower.contains("insufficient_quota")
        || lower.contains("quota")
        || lower.contains("credit balance")
        || lower.contains("billing")
        || lower.contains("exceeded your current")
        || lower.contains("overloaded")
}

#[derive(Debug, Default)]
struct AccountRuntimeState {
    cooldown_until: Option<Instant>,
    cooldown_reason: Option<String>,
    recent_minute_hits: VecDeque<Instant>,
    recent_minute_tokens: VecDeque<(Instant, u64)>,
    usage: AccountQuotaUsage,
    last_latency_ms: Option<u64>,
    last_model: Option<String>,
    last_error: Option<String>,
}

impl AccountRuntimeState {
    fn prune_minute_windows(&mut self, now: Instant) {
        while let Some(&front) = self.recent_minute_hits.front() {
            if now.duration_since(front) >= Duration::from_secs(60) {
                self.recent_minute_hits.pop_front();
            } else {
                break;
            }
        }
        while let Some(&(ts, _)) = self.recent_minute_tokens.front() {
            if now.duration_since(ts) >= Duration::from_secs(60) {
                self.recent_minute_tokens.pop_front();
            } else {
                break;
            }
        }
    }

    fn tpm_used(&self) -> u64 {
        self.recent_minute_tokens
            .iter()
            .fold(0u64, |acc, &(_, t)| acc.saturating_add(t))
    }

    fn sync_periods(&mut self, day_key: &str, month_key: &str) {
        self.usage.sync_periods(day_key, month_key);
    }

    fn cooldown_remaining_secs(&self, now: Instant) -> u64 {
        self.cooldown_until
            .and_then(|until| until.checked_duration_since(now))
            .map(|d| d.as_secs().max(1))
            .unwrap_or(0)
    }

    fn availability_blocker(&mut self, account: &AiAccount, now: Instant) -> Option<String> {
        if !account.enabled {
            return Some("disabled".to_string());
        }
        if !account.is_ready() {
            return Some("missing_key".to_string());
        }
        let cd = self.cooldown_remaining_secs(now);
        if cd > 0 {
            let reason = self.cooldown_reason.as_deref().unwrap_or("cooldown");
            return Some(format!("cooldown ({cd}s, {reason})"));
        }
        self.prune_minute_windows(now);
        let (day_key, month_key) = current_utc_period_keys();
        self.sync_periods(&day_key, &month_key);
        if account.quota.enforce_limits {
            let rpm_used = self.recent_minute_hits.len() as u32;
            let tpm_used = self.tpm_used();
            let (_pct, _alert, exceeded_reason) =
                evaluate_quota_status(account, &self.usage, rpm_used, tpm_used);
            if let Some(reason) = exceeded_reason {
                return Some(reason);
            }
        }
        None
    }

    fn record_attempt(&mut self, now: Instant) {
        self.prune_minute_windows(now);
        let (day_key, month_key) = current_utc_period_keys();
        self.sync_periods(&day_key, &month_key);
        self.recent_minute_hits.push_back(now);
        self.usage.day_requests = self.usage.day_requests.saturating_add(1);
        self.usage.month_requests = self.usage.month_requests.saturating_add(1);
    }

    fn record_chat_success(
        &mut self,
        account: &AiAccount,
        latency_ms: u64,
        model: &str,
        token_usage: TokenUsage,
        rate_limits: ProviderRateLimitHeaders,
        now: Instant,
    ) -> (f64, f32) {
        self.prune_minute_windows(now);
        let (day_key, month_key) = current_utc_period_keys();
        self.sync_periods(&day_key, &month_key);

        let cost = account
            .quota
            .estimate_chat_cost(token_usage.prompt_tokens, token_usage.completion_tokens);
        self.recent_minute_tokens
            .push_back((now, token_usage.total_tokens));

        self.usage.day_prompt_tokens = self
            .usage
            .day_prompt_tokens
            .saturating_add(token_usage.prompt_tokens);
        self.usage.day_completion_tokens = self
            .usage
            .day_completion_tokens
            .saturating_add(token_usage.completion_tokens);
        self.usage.day_total_tokens = self
            .usage
            .day_total_tokens
            .saturating_add(token_usage.total_tokens);
        self.usage.day_cost_usd += cost;

        self.usage.month_prompt_tokens = self
            .usage
            .month_prompt_tokens
            .saturating_add(token_usage.prompt_tokens);
        self.usage.month_completion_tokens = self
            .usage
            .month_completion_tokens
            .saturating_add(token_usage.completion_tokens);
        self.usage.month_total_tokens = self
            .usage
            .month_total_tokens
            .saturating_add(token_usage.total_tokens);
        self.usage.month_cost_usd += cost;

        self.usage.lifetime_requests = self.usage.lifetime_requests.saturating_add(1);
        self.usage.lifetime_tokens = self
            .usage
            .lifetime_tokens
            .saturating_add(token_usage.total_tokens);
        self.usage.lifetime_cost_usd += cost;
        self.usage.last_used_unix = Some(unix_now_secs());
        if !rate_limits.is_empty() {
            self.usage.last_provider_limits = Some(rate_limits);
        }

        self.last_latency_ms = Some(latency_ms);
        self.last_model = Some(model.to_string());
        self.last_error = None;
        self.cooldown_until = None;
        self.cooldown_reason = None;

        let rpm_used = self.recent_minute_hits.len() as u32;
        let tpm_used = self.tpm_used();
        let (max_pct, _alert, _reason) =
            evaluate_quota_status(account, &self.usage, rpm_used, tpm_used);
        (cost, max_pct)
    }

    fn record_image_success(&mut self, account: &AiAccount, latency_ms: u64, model: &str) -> f64 {
        let (day_key, month_key) = current_utc_period_keys();
        self.sync_periods(&day_key, &month_key);

        let cost = account.quota.cost_per_image_usd;
        self.usage.day_images = self.usage.day_images.saturating_add(1);
        self.usage.day_cost_usd += cost;
        self.usage.month_images = self.usage.month_images.saturating_add(1);
        self.usage.month_cost_usd += cost;
        self.usage.lifetime_requests = self.usage.lifetime_requests.saturating_add(1);
        self.usage.lifetime_images = self.usage.lifetime_images.saturating_add(1);
        self.usage.lifetime_cost_usd += cost;
        self.usage.last_used_unix = Some(unix_now_secs());

        self.last_latency_ms = Some(latency_ms);
        self.last_model = Some(model.to_string());
        self.last_error = None;
        self.cooldown_until = None;
        self.cooldown_reason = None;
        cost
    }

    fn record_failure(
        &mut self,
        account: &AiAccount,
        kind: FailureKind,
        retry_after_secs: Option<u64>,
        err_msg: &str,
        now: Instant,
    ) {
        self.usage.lifetime_errors = self.usage.lifetime_errors.saturating_add(1);
        self.last_error = Some(err_msg.chars().take(200).collect());

        let cooldown_secs = match kind {
            FailureKind::RateLimited => {
                self.usage.lifetime_rate_limit_hits =
                    self.usage.lifetime_rate_limit_hits.saturating_add(1);
                retry_after_secs.unwrap_or(account.cooldown_secs.max(10))
            }
            FailureKind::QuotaOrBillingExhausted => {
                self.usage.lifetime_rate_limit_hits =
                    self.usage.lifetime_rate_limit_hits.saturating_add(1);
                retry_after_secs.unwrap_or(900)
            }
            FailureKind::AuthOrBanned => 1800,
            FailureKind::TransientUpstream => retry_after_secs.unwrap_or(30),
            FailureKind::ModelNotFound => 300,
            FailureKind::BadRequest => 0,
        };
        if cooldown_secs > 0 {
            self.cooldown_until = Some(now + Duration::from_secs(cooldown_secs));
            self.cooldown_reason = Some(kind.label().to_string());
        }
    }
}

const MAX_REQUEST_LOGS: usize = 200;

#[derive(Debug, Clone, Serialize)]
pub struct RouterRequestLogEntry {
    pub timestamp_unix: u64,
    pub kind: String,
    pub combo_model: String,
    pub account_id: Option<String>,
    pub account_label: Option<String>,
    pub provider: Option<String>,
    pub model_used: Option<String>,
    pub proxy_hint: Option<String>,
    pub prompt_tokens: u64,
    pub completion_tokens: u64,
    pub total_tokens: u64,
    pub estimated_cost_usd: f64,
    pub latency_ms: u64,
    pub failover_attempts: usize,
    pub ok: bool,
    pub error: Option<String>,
    pub failover_notes: Vec<String>,
}

#[derive(Default)]
struct MetricsInner {
    accounts: HashMap<String, AccountRuntimeState>,
    cursors: HashMap<String, usize>,
    proxy_cursor: usize,
    http_clients: HashMap<String, reqwest::Client>,
    recent_logs: VecDeque<RouterRequestLogEntry>,
    proxy_cooldowns: HashMap<String, Instant>,
}

/// Shared runtime counters, quota ledgers, cooldowns, round-robin cursors, and pooled HTTP/proxy clients.
#[derive(Default)]
pub struct SharedRouterMetrics {
    inner: Mutex<MetricsInner>,
    persistence_path: Option<PathBuf>,
    save_lock: Mutex<()>,
}

impl SharedRouterMetrics {
    /// Creates an isolated in-memory metrics store (does not write to disk).
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a metrics store persisted to `path` (`ai_quota_usage.json`).
    pub fn with_persistence(path: PathBuf) -> Self {
        let mut inner = MetricsInner::default();
        if let Ok(Some(ledger)) = load_quota_ledger(&path) {
            let (day_key, month_key) = current_utc_period_keys();
            for (acc_id, mut usage) in ledger.accounts {
                usage.sync_periods(&day_key, &month_key);
                inner.accounts.insert(
                    acc_id,
                    AccountRuntimeState {
                        usage,
                        ..AccountRuntimeState::default()
                    },
                );
            }
        }
        Self {
            inner: Mutex::new(inner),
            persistence_path: Some(path),
            save_lock: Mutex::new(()),
        }
    }

    pub fn persistence_path(&self) -> Option<&PathBuf> {
        self.persistence_path.as_ref()
    }

    fn persist_if_configured(&self) {
        let Some(ref path) = self.persistence_path else {
            return;
        };
        let snapshot_map: HashMap<String, AccountQuotaUsage> = {
            let guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            guard
                .accounts
                .iter()
                .map(|(k, v)| (k.clone(), v.usage.clone()))
                .collect()
        };
        let _save_guard = self.save_lock.lock().unwrap_or_else(|e| e.into_inner());
        let ledger = QuotaLedgerFile {
            version: 1,
            updated_unix: unix_now_secs(),
            accounts: snapshot_map,
        };
        let _ = save_quota_ledger(path, &ledger);
    }

    pub fn reset_cooldowns(&self) {
        self.reset_quota(None, QuotaResetScope::Cooldowns);
    }

    pub fn reset_quota(&self, account_id: Option<&str>, scope: QuotaResetScope) {
        let (day_key, month_key) = current_utc_period_keys();
        let needle = account_id.map(|s| s.trim().to_ascii_lowercase());
        let clear_runtime = matches!(scope, QuotaResetScope::Cooldowns | QuotaResetScope::All);
        {
            let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            for (id, state) in guard.accounts.iter_mut() {
                if let Some(ref target) = needle
                    && !id.eq_ignore_ascii_case(target)
                {
                    continue;
                }
                if clear_runtime {
                    state.cooldown_until = None;
                    state.cooldown_reason = None;
                    state.recent_minute_hits.clear();
                    state.recent_minute_tokens.clear();
                }
                state.usage.reset(scope, &day_key, &month_key);
            }
            if clear_runtime && needle.is_none() {
                guard.proxy_cooldowns.clear();
            }
        }
        if !matches!(scope, QuotaResetScope::Cooldowns) {
            self.persist_if_configured();
        }
    }

    pub fn record_log(&self, entry: RouterRequestLogEntry) {
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        guard.recent_logs.push_back(entry);
        while guard.recent_logs.len() > MAX_REQUEST_LOGS {
            guard.recent_logs.pop_front();
        }
    }

    pub fn recent_logs(&self, limit: usize) -> Vec<RouterRequestLogEntry> {
        let guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        guard
            .recent_logs
            .iter()
            .rev()
            .take(limit.clamp(1, MAX_REQUEST_LOGS))
            .cloned()
            .collect()
    }

    pub fn clear_logs(&self) {
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        guard.recent_logs.clear();
    }

    pub fn mark_proxy_unhealthy(&self, proxy_url: &str, cooldown_secs: u64) {
        let key = proxy_url.trim();
        if key.is_empty() || cooldown_secs == 0 {
            return;
        }
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        guard
            .proxy_cooldowns
            .insert(key.to_string(), Instant::now() + Duration::from_secs(cooldown_secs));
    }

    fn pooled_client(&self, proxy_url: Option<&str>) -> Result<reqwest::Client> {
        let key = proxy_url
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("direct")
            .to_string();
        if let Some(existing) = self
            .inner
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .http_clients
            .get(&key)
            .cloned()
        {
            return Ok(existing);
        }
        let client = build_http_client(if key == "direct" { None } else { Some(&key) })?;
        self.inner
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .http_clients
            .insert(key, client.clone());
        Ok(client)
    }

    fn next_proxy_from_pool(&self, pool: &[String]) -> Option<String> {
        if pool.is_empty() {
            return None;
        }
        let now = Instant::now();
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        guard.proxy_cooldowns.retain(|_, until| *until > now);

        let len = pool.len();
        let start = guard.proxy_cursor % len;
        for offset in 0..len {
            let idx = (start + offset) % len;
            let cand = &pool[idx];
            if !guard.proxy_cooldowns.contains_key(cand.trim()) {
                guard.proxy_cursor = (idx + 1) % len;
                return Some(cand.clone());
            }
        }
        // All proxies are cooling down: fall back round-robin so requests still attempt.
        let fallback = pool[start].clone();
        guard.proxy_cursor = (start + 1) % len;
        Some(fallback)
    }
}

pub fn global_router_state() -> &'static Arc<SharedRouterMetrics> {
    static STATE: OnceLock<Arc<SharedRouterMetrics>> = OnceLock::new();
    STATE.get_or_init(|| {
        let metrics = ai_quota_path()
            .map(SharedRouterMetrics::with_persistence)
            .unwrap_or_default();
        Arc::new(metrics)
    })
}

pub fn global_router() -> &'static AiRouter {
    static ROUTER: OnceLock<AiRouter> = OnceLock::new();
    ROUTER.get_or_init(|| {
        AiRouter::with_shared_metrics(AiConfig::default(), global_router_state().clone())
    })
}

#[derive(Debug, Clone)]
pub struct RoutedChatResult {
    pub content: String,
    pub account_id: String,
    pub account_label: String,
    pub provider: AiProviderKind,
    pub model_used: String,
    pub proxy_hint: Option<String>,
    pub latency_ms: u64,
    pub failover_attempts: usize,
    pub failover_notes: Vec<String>,
    pub usage: TokenUsage,
    pub estimated_cost_usd: f64,
    pub quota_usage_pct: f32,
}

#[derive(Debug, Clone)]
pub struct RoutedImageResult {
    pub image: GeneratedImage,
    pub account_id: String,
    pub account_label: String,
    pub provider: AiProviderKind,
    pub model_used: String,
    pub proxy_hint: Option<String>,
    pub latency_ms: u64,
    pub failover_attempts: usize,
    pub failover_notes: Vec<String>,
    pub estimated_cost_usd: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct AccountHealthSnapshot {
    pub id: String,
    pub label: String,
    pub provider: String,
    pub tier: String,
    pub model: String,
    pub image_model: String,
    pub enabled: bool,
    pub has_api_key: bool,
    pub api_key_hint: Option<String>,
    pub proxy_hint: Option<String>,
    pub status: String,
    pub cooldown_remaining_secs: u64,
    pub rpm_used: u32,
    pub rpm_limit: u32,
    pub rpd_used: u32,
    pub rpd_limit: u32,
    pub tpm_used: u64,
    pub tpm_limit: u64,
    pub tpd_used: u64,
    pub tpd_limit: u64,
    pub monthly_requests_used: u32,
    pub monthly_request_limit: u32,
    pub monthly_tokens_used: u64,
    pub monthly_token_limit: u64,
    pub daily_cost_usd: f64,
    pub daily_budget_usd: f64,
    pub monthly_cost_usd: f64,
    pub monthly_budget_usd: f64,
    pub quota_usage_pct: f32,
    pub quota_alert: QuotaAlertLevel,
    pub enforce_limits: bool,
    pub provider_rate_limits: Option<ProviderRateLimitHeaders>,
    pub total_requests: u64,
    pub total_errors: u64,
    pub rate_limit_hits: u64,
    pub last_latency_ms: Option<u64>,
    pub last_error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RouterStatusSnapshot {
    pub router_enabled: bool,
    pub active_combo_model: Option<String>,
    pub proxy_pool_count: usize,
    pub active_proxy_cooldowns: usize,
    pub rotate_proxy_pool: bool,
    pub healthy_accounts: usize,
    pub total_accounts: usize,
    pub accounts: Vec<AccountHealthSnapshot>,
    pub combo_models: Vec<ComboModel>,
}

#[derive(Clone)]
struct Candidate {
    account: AiAccount,
    model_override: Option<String>,
    weight: u32,
}

pub struct AiRouter {
    config: RwLock<AiConfig>,
    metrics: Arc<SharedRouterMetrics>,
}

impl AiRouter {
    /// Creates an isolated router with fresh runtime cooldowns and round-robin cursors.
    pub fn new(mut config: AiConfig) -> Self {
        config.normalize();
        Self {
            config: RwLock::new(config),
            metrics: Arc::new(SharedRouterMetrics::new()),
        }
    }

    /// Creates a router backed by a shared metrics store (e.g., global GUI + gateway sync).
    pub fn with_shared_metrics(mut config: AiConfig, metrics: Arc<SharedRouterMetrics>) -> Self {
        config.normalize();
        Self {
            config: RwLock::new(config),
            metrics,
        }
    }

    pub fn update_config(&self, mut config: AiConfig) {
        config.normalize();
        let mut guard = self.config.write().unwrap_or_else(|e| e.into_inner());
        *guard = config;
    }

    pub fn config(&self) -> AiConfig {
        self.config.read().unwrap_or_else(|e| e.into_inner()).clone()
    }

    pub fn reset_cooldowns(&self) {
        self.metrics.reset_cooldowns();
    }

    pub fn reset_quota(&self, account_id: Option<&str>, scope: QuotaResetScope) {
        self.metrics.reset_quota(account_id, scope);
    }

    pub fn recent_logs(&self, limit: usize) -> Vec<RouterRequestLogEntry> {
        self.metrics.recent_logs(limit)
    }

    pub fn clear_logs(&self) {
        self.metrics.clear_logs();
    }

    pub async fn chat(
        &self,
        combo_model_id: Option<&str>,
        messages: &[ChatMessage],
        opts: &ChatOptions,
    ) -> Result<RoutedChatResult> {
        let cfg = self.config();
        self.chat_with_config(&cfg, combo_model_id, messages, opts)
            .await
    }

    pub async fn chat_with_config(
        &self,
        config: &AiConfig,
        combo_model_id: Option<&str>,
        messages: &[ChatMessage],
        opts: &ChatOptions,
    ) -> Result<RoutedChatResult> {
        let (combo_key, max_attempts, ordered, skipped_notes) =
            self.select_candidates(config, combo_model_id, false);

        if ordered.is_empty() {
            let err_msg = if !skipped_notes.is_empty() {
                format!(
                    "All configured AI accounts for '{combo_key}' are currently unavailable or rate-limited: {}",
                    skipped_notes.join("; ")
                )
            } else {
                format!("No enabled ready AI accounts configured for '{combo_key}'.")
            };
            self.metrics.record_log(RouterRequestLogEntry {
                timestamp_unix: unix_now_secs(),
                kind: "chat".to_string(),
                combo_model: combo_key,
                account_id: None,
                account_label: None,
                provider: None,
                model_used: None,
                proxy_hint: None,
                prompt_tokens: 0,
                completion_tokens: 0,
                total_tokens: 0,
                estimated_cost_usd: 0.0,
                latency_ms: 0,
                failover_attempts: 0,
                ok: false,
                error: Some(err_msg.chars().take(240).collect()),
                failover_notes: skipped_notes,
            });
            bail!("{err_msg}");
        }

        let mut failover_notes = skipped_notes;
        let mut attempts = 0usize;

        for cand in ordered.into_iter().take(max_attempts) {
            attempts += 1;
            let now = Instant::now();
            let eff_model = cand
                .model_override
                .clone()
                .unwrap_or_else(|| cand.account.model.clone());
            let eff_proxy = self.resolve_proxy(config, &cand.account);
            let proxy_hint = eff_proxy.as_deref().and_then(mask_proxy_url);

            let http = match self.metrics.pooled_client(eff_proxy.as_deref()) {
                Ok(c) => c,
                Err(err) => {
                    let msg = err.to_string();
                    if let Some(ref p) = eff_proxy {
                        self.metrics.mark_proxy_unhealthy(p, 120);
                    }
                    self.metrics
                        .inner
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .accounts
                        .entry(cand.account.id.clone())
                        .or_default()
                        .record_failure(&cand.account, FailureKind::TransientUpstream, None, &msg, now);
                    self.metrics.persist_if_configured();
                    failover_notes.push(format!("{}: proxy error ({msg})", cand.account.label));
                    continue;
                }
            };

            let temp = opts.temperature.unwrap_or(config.temperature);
            let direct = AiClient::from_account_with_http(
                &cand.account,
                cand.model_override.as_deref(),
                http,
                temp,
            );

            self.metrics
                .inner
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .accounts
                .entry(cand.account.id.clone())
                .or_default()
                .record_attempt(now);

            let started = Instant::now();
            match direct.chat_messages_direct_with_usage(messages, opts).await {
                Ok(direct_resp) => {
                    let latency_ms = started.elapsed().as_millis() as u64;
                    let done_now = Instant::now();
                    let (estimated_cost_usd, quota_usage_pct) = self
                        .metrics
                        .inner
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .accounts
                        .entry(cand.account.id.clone())
                        .or_default()
                        .record_chat_success(
                            &cand.account,
                            latency_ms,
                            &eff_model,
                            direct_resp.usage,
                            direct_resp.rate_limits,
                            done_now,
                        );
                    self.metrics.persist_if_configured();
                    self.metrics.record_log(RouterRequestLogEntry {
                        timestamp_unix: unix_now_secs(),
                        kind: "chat".to_string(),
                        combo_model: combo_key,
                        account_id: Some(cand.account.id.clone()),
                        account_label: Some(cand.account.label.clone()),
                        provider: Some(cand.account.provider.code().to_string()),
                        model_used: Some(eff_model.clone()),
                        proxy_hint: proxy_hint.clone(),
                        prompt_tokens: direct_resp.usage.prompt_tokens,
                        completion_tokens: direct_resp.usage.completion_tokens,
                        total_tokens: direct_resp.usage.total_tokens,
                        estimated_cost_usd,
                        latency_ms,
                        failover_attempts: attempts,
                        ok: true,
                        error: None,
                        failover_notes: failover_notes.clone(),
                    });

                    return Ok(RoutedChatResult {
                        content: direct_resp.content,
                        account_id: cand.account.id,
                        account_label: cand.account.label,
                        provider: cand.account.provider,
                        model_used: eff_model,
                        proxy_hint,
                        latency_ms,
                        failover_attempts: attempts,
                        failover_notes,
                        usage: direct_resp.usage,
                        estimated_cost_usd,
                        quota_usage_pct,
                    });
                }
                Err(err) => {
                    let (kind, retry_after) = classify_error(&err);
                    let err_text = err.to_string();
                    if let Some(ref p) = eff_proxy
                        && err
                            .downcast_ref::<UpstreamError>()
                            .is_some_and(|u| u.is_network_or_proxy)
                    {
                        self.metrics.mark_proxy_unhealthy(p, 120);
                    }
                    let fail_now = Instant::now();
                    self.metrics
                        .inner
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .accounts
                        .entry(cand.account.id.clone())
                        .or_default()
                        .record_failure(&cand.account, kind, retry_after, &err_text, fail_now);
                    self.metrics.persist_if_configured();

                    failover_notes.push(format!(
                        "{} [{}] failed ({}): {}",
                        cand.account.label,
                        eff_model,
                        kind.label(),
                        err_text.chars().take(120).collect::<String>()
                    ));

                    if !kind.should_failover() {
                        self.metrics.record_log(RouterRequestLogEntry {
                            timestamp_unix: unix_now_secs(),
                            kind: "chat".to_string(),
                            combo_model: combo_key,
                            account_id: Some(cand.account.id),
                            account_label: Some(cand.account.label),
                            provider: Some(cand.account.provider.code().to_string()),
                            model_used: Some(eff_model),
                            proxy_hint,
                            prompt_tokens: 0,
                            completion_tokens: 0,
                            total_tokens: 0,
                            estimated_cost_usd: 0.0,
                            latency_ms: started.elapsed().as_millis() as u64,
                            failover_attempts: attempts,
                            ok: false,
                            error: Some(err_text.chars().take(240).collect()),
                            failover_notes,
                        });
                        return Err(err);
                    }
                }
            }
        }

        let err_msg = format!(
            "All {attempts} failover attempt(s) for '{combo_key}' failed: {}",
            failover_notes.join(" | ")
        );
        self.metrics.record_log(RouterRequestLogEntry {
            timestamp_unix: unix_now_secs(),
            kind: "chat".to_string(),
            combo_model: combo_key,
            account_id: None,
            account_label: None,
            provider: None,
            model_used: None,
            proxy_hint: None,
            prompt_tokens: 0,
            completion_tokens: 0,
            total_tokens: 0,
            estimated_cost_usd: 0.0,
            latency_ms: 0,
            failover_attempts: attempts,
            ok: false,
            error: Some(err_msg.chars().take(240).collect()),
            failover_notes,
        });
        bail!("{err_msg}")
    }

    pub async fn generate_image(
        &self,
        combo_model_id: Option<&str>,
        prompt: &str,
        aspect: ImageAspect,
    ) -> Result<RoutedImageResult> {
        let cfg = self.config();
        self.generate_image_with_config(&cfg, combo_model_id, prompt, aspect)
            .await
    }

    pub async fn generate_image_with_config(
        &self,
        config: &AiConfig,
        combo_model_id: Option<&str>,
        prompt: &str,
        aspect: ImageAspect,
    ) -> Result<RoutedImageResult> {
        let (combo_key, max_attempts, ordered, skipped_notes) =
            self.select_candidates(config, combo_model_id, true);

        if ordered.is_empty() {
            let err_msg = if !skipped_notes.is_empty() {
                format!(
                    "All image-capable AI accounts for '{combo_key}' are unavailable: {}",
                    skipped_notes.join("; ")
                )
            } else {
                format!("No enabled image-capable AI accounts configured for '{combo_key}'.")
            };
            self.metrics.record_log(RouterRequestLogEntry {
                timestamp_unix: unix_now_secs(),
                kind: "image".to_string(),
                combo_model: combo_key,
                account_id: None,
                account_label: None,
                provider: None,
                model_used: None,
                proxy_hint: None,
                prompt_tokens: 0,
                completion_tokens: 0,
                total_tokens: 0,
                estimated_cost_usd: 0.0,
                latency_ms: 0,
                failover_attempts: 0,
                ok: false,
                error: Some(err_msg.chars().take(240).collect()),
                failover_notes: skipped_notes,
            });
            bail!("{err_msg}");
        }

        let mut failover_notes = skipped_notes;
        let mut attempts = 0usize;

        for cand in ordered.into_iter().take(max_attempts) {
            attempts += 1;
            let now = Instant::now();
            let eff_proxy = self.resolve_proxy(config, &cand.account);
            let proxy_hint = eff_proxy.as_deref().and_then(mask_proxy_url);
            let img_model = cand.account.effective_image_model().to_string();

            let http = match self.metrics.pooled_client(eff_proxy.as_deref()) {
                Ok(c) => c,
                Err(err) => {
                    if let Some(ref p) = eff_proxy {
                        self.metrics.mark_proxy_unhealthy(p, 120);
                    }
                    failover_notes.push(format!("{}: proxy error ({err})", cand.account.label));
                    continue;
                }
            };
            let direct = AiClient::from_account_with_http(
                &cand.account,
                None,
                http,
                config.temperature,
            );

            self.metrics
                .inner
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .accounts
                .entry(cand.account.id.clone())
                .or_default()
                .record_attempt(now);

            let started = Instant::now();
            match direct.generate_image_direct(prompt, aspect).await {
                Ok(image) => {
                    let latency_ms = started.elapsed().as_millis() as u64;
                    let estimated_cost_usd = self
                        .metrics
                        .inner
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .accounts
                        .entry(cand.account.id.clone())
                        .or_default()
                        .record_image_success(&cand.account, latency_ms, &img_model);
                    self.metrics.persist_if_configured();
                    self.metrics.record_log(RouterRequestLogEntry {
                        timestamp_unix: unix_now_secs(),
                        kind: "image".to_string(),
                        combo_model: combo_key,
                        account_id: Some(cand.account.id.clone()),
                        account_label: Some(cand.account.label.clone()),
                        provider: Some(cand.account.provider.code().to_string()),
                        model_used: Some(img_model.clone()),
                        proxy_hint: proxy_hint.clone(),
                        prompt_tokens: 0,
                        completion_tokens: 0,
                        total_tokens: 0,
                        estimated_cost_usd,
                        latency_ms,
                        failover_attempts: attempts,
                        ok: true,
                        error: None,
                        failover_notes: failover_notes.clone(),
                    });
                    return Ok(RoutedImageResult {
                        image,
                        account_id: cand.account.id,
                        account_label: cand.account.label,
                        provider: cand.account.provider,
                        model_used: img_model,
                        proxy_hint,
                        latency_ms,
                        failover_attempts: attempts,
                        failover_notes,
                        estimated_cost_usd,
                    });
                }
                Err(err) => {
                    let (kind, retry_after) = classify_error(&err);
                    let err_text = err.to_string();
                    if let Some(ref p) = eff_proxy
                        && err
                            .downcast_ref::<UpstreamError>()
                            .is_some_and(|u| u.is_network_or_proxy)
                    {
                        self.metrics.mark_proxy_unhealthy(p, 120);
                    }
                    self.metrics
                        .inner
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .accounts
                        .entry(cand.account.id.clone())
                        .or_default()
                        .record_failure(
                            &cand.account,
                            kind,
                            retry_after,
                            &err_text,
                            Instant::now(),
                        );
                    self.metrics.persist_if_configured();
                    failover_notes.push(format!(
                        "{} [{}] failed ({})",
                        cand.account.label,
                        img_model,
                        kind.label()
                    ));
                    if !kind.should_failover() {
                        self.metrics.record_log(RouterRequestLogEntry {
                            timestamp_unix: unix_now_secs(),
                            kind: "image".to_string(),
                            combo_model: combo_key,
                            account_id: Some(cand.account.id),
                            account_label: Some(cand.account.label),
                            provider: Some(cand.account.provider.code().to_string()),
                            model_used: Some(img_model),
                            proxy_hint,
                            prompt_tokens: 0,
                            completion_tokens: 0,
                            total_tokens: 0,
                            estimated_cost_usd: 0.0,
                            latency_ms: started.elapsed().as_millis() as u64,
                            failover_attempts: attempts,
                            ok: false,
                            error: Some(err_text.chars().take(240).collect()),
                            failover_notes,
                        });
                        return Err(err);
                    }
                }
            }
        }

        let err_msg = format!(
            "All {attempts} image failover attempt(s) for '{combo_key}' failed: {}",
            failover_notes.join(" | ")
        );
        self.metrics.record_log(RouterRequestLogEntry {
            timestamp_unix: unix_now_secs(),
            kind: "image".to_string(),
            combo_model: combo_key,
            account_id: None,
            account_label: None,
            provider: None,
            model_used: None,
            proxy_hint: None,
            prompt_tokens: 0,
            completion_tokens: 0,
            total_tokens: 0,
            estimated_cost_usd: 0.0,
            latency_ms: 0,
            failover_attempts: attempts,
            ok: false,
            error: Some(err_msg.chars().take(240).collect()),
            failover_notes,
        });
        bail!("{err_msg}")
    }

    fn resolve_proxy(&self, config: &AiConfig, account: &AiAccount) -> Option<String> {
        if let Some(ref p) = account.proxy_url
            && !p.trim().is_empty()
        {
            return Some(p.trim().to_string());
        }
        if config.rotate_proxy_pool && !config.proxy_pool.is_empty() {
            return self.metrics.next_proxy_from_pool(&config.proxy_pool);
        }
        None
    }

    fn resolve_combo(&self, config: &AiConfig, requested: Option<&str>) -> (Option<AiAccount>, ComboModel) {
        if let Some(req) = requested.map(str::trim).filter(|s| !s.is_empty()) {
            if let Some(acc_id) = req.strip_prefix("account:") {
                let acc = config
                    .accounts
                    .iter()
                    .find(|a| a.id.eq_ignore_ascii_case(acc_id))
                    .cloned();
                return (acc, AiConfig::default_free_combo());
            }
            if let Some(combo) = config
                .combo_models
                .iter()
                .find(|c| c.enabled && c.id.eq_ignore_ascii_case(req))
            {
                return (None, combo.clone());
            }
        }
        if let Some(combo) = config.active_combo() {
            return (None, combo.clone());
        }
        (None, AiConfig::default_free_combo())
    }

    fn select_candidates(
        &self,
        config: &AiConfig,
        combo_model_id: Option<&str>,
        images_only: bool,
    ) -> (String, usize, Vec<Candidate>, Vec<String>) {
        let now = Instant::now();
        let (pinned_account, combo) = self.resolve_combo(config, combo_model_id);
        let combo_key = if let Some(ref acc) = pinned_account {
            format!("account:{}", acc.id)
        } else {
            combo.id.clone()
        };

        let raw_candidates: Vec<Candidate> = if let Some(acc) = pinned_account {
            vec![Candidate {
                weight: acc.weight.clamp(1, 5),
                account: acc,
                model_override: None,
            }]
        } else if combo.targets.is_empty() {
            config
                .accounts
                .iter()
                .cloned()
                .map(|acc| Candidate {
                    weight: acc.weight.clamp(1, 5),
                    account: acc,
                    model_override: None,
                })
                .collect()
        } else {
            let mut out = Vec::new();
            for target in &combo.targets {
                if let Some(acc) = config
                    .accounts
                    .iter()
                    .find(|a| a.id.eq_ignore_ascii_case(&target.account_id))
                {
                    out.push(Candidate {
                        account: acc.clone(),
                        model_override: target.model_override.clone(),
                        weight: target.weight.clamp(1, 5),
                    });
                }
            }
            out
        };

        let mut skipped = Vec::new();
        let mut healthy: Vec<(Candidate, u64)> = Vec::new();
        {
            let mut guard = self.metrics.inner.lock().unwrap_or_else(|e| e.into_inner());
            for cand in raw_candidates {
                if images_only && !cand.account.is_image_ready() {
                    continue;
                }
                let state = guard.accounts.entry(cand.account.id.clone()).or_default();
                if let Some(reason) = state.availability_blocker(&cand.account, now) {
                    skipped.push(format!("{}: {reason}", cand.account.label));
                    continue;
                }
                let total_reqs = state.usage.day_requests as u64;
                healthy.push((cand, total_reqs));
            }
        }

        let ordered = self.order_candidates(&combo_key, &combo, healthy);
        let max_attempts = combo.max_failover_attempts.max(1);
        (combo_key, max_attempts, ordered, skipped)
    }

    fn order_candidates(
        &self,
        combo_key: &str,
        combo: &ComboModel,
        mut healthy: Vec<(Candidate, u64)>,
    ) -> Vec<Candidate> {
        if healthy.is_empty() {
            return Vec::new();
        }
        match combo.strategy {
            RoutingStrategy::PriorityFailover => {
                healthy.sort_by(|(a, _), (b, _)| {
                    let ta = if combo.free_first { a.account.tier } else { AccountTier::Free };
                    let tb = if combo.free_first { b.account.tier } else { AccountTier::Free };
                    (ta, a.account.priority, &a.account.id)
                        .cmp(&(tb, b.account.priority, &b.account.id))
                });
                healthy.into_iter().map(|(c, _)| c).collect()
            }
            RoutingStrategy::LeastUsed => {
                healthy.sort_by(|(a, ua), (b, ub)| {
                    let ta = if combo.free_first { a.account.tier } else { AccountTier::Free };
                    let tb = if combo.free_first { b.account.tier } else { AccountTier::Free };
                    (ta, *ua, a.account.priority, &a.account.id)
                        .cmp(&(tb, *ub, b.account.priority, &b.account.id))
                });
                healthy.into_iter().map(|(c, _)| c).collect()
            }
            RoutingStrategy::FreeFirstRoundRobin => {
                let mut result = Vec::new();
                for &tier in AccountTier::ALL {
                    let tier_items: Vec<Candidate> = healthy
                        .iter()
                        .filter(|(c, _)| c.account.tier == tier)
                        .map(|(c, _)| c.clone())
                        .collect();
                    if tier_items.is_empty() {
                        continue;
                    }
                    let cursor_key = format!("{combo_key}::{}", tier.code());
                    result.extend(self.rotate_weighted_unique(&cursor_key, tier_items));
                }
                result
            }
            RoutingStrategy::RoundRobin => {
                if combo.free_first {
                    let free_group: Vec<Candidate> = healthy
                        .iter()
                        .filter(|(c, _)| {
                            matches!(c.account.tier, AccountTier::Free | AccountTier::Local)
                        })
                        .map(|(c, _)| c.clone())
                        .collect();
                    let paid_group: Vec<Candidate> = healthy
                        .iter()
                        .filter(|(c, _)| {
                            !matches!(c.account.tier, AccountTier::Free | AccountTier::Local)
                        })
                        .map(|(c, _)| c.clone())
                        .collect();
                    let mut out = self.rotate_weighted_unique(&format!("{combo_key}::free"), free_group);
                    out.extend(self.rotate_weighted_unique(&format!("{combo_key}::paid"), paid_group));
                    out
                } else {
                    let all: Vec<Candidate> = healthy.into_iter().map(|(c, _)| c).collect();
                    self.rotate_weighted_unique(combo_key, all)
                }
            }
        }
    }

    fn rotate_weighted_unique(&self, cursor_key: &str, items: Vec<Candidate>) -> Vec<Candidate> {
        if items.is_empty() {
            return Vec::new();
        }
        // Build expanded slot ring capped at weight 1..=5 per account.
        let mut ring: Vec<usize> = Vec::new();
        for (idx, item) in items.iter().enumerate() {
            let w = item.weight.clamp(1, 5) as usize;
            for _ in 0..w {
                ring.push(idx);
            }
        }
        let start = {
            let mut guard = self.metrics.inner.lock().unwrap_or_else(|e| e.into_inner());
            let cur = guard.cursors.entry(cursor_key.to_string()).or_insert(0);
            let idx = *cur % ring.len();
            *cur = cur.wrapping_add(1);
            idx
        };

        let mut seen = HashSet::new();
        let mut ordered = Vec::with_capacity(items.len());
        for offset in 0..ring.len() {
            let item_idx = ring[(start + offset) % ring.len()];
            if seen.insert(item_idx) {
                ordered.push(items[item_idx].clone());
            }
        }
        ordered
    }

    pub fn status_snapshot(&self) -> RouterStatusSnapshot {
        let cfg = self.config();
        let now = Instant::now();
        let (day_key, month_key) = current_utc_period_keys();
        let mut guard = self.metrics.inner.lock().unwrap_or_else(|e| e.into_inner());
        let mut healthy_count = 0usize;
        let mut accounts = Vec::with_capacity(cfg.accounts.len());

        for acc in &cfg.accounts {
            let state = guard.accounts.entry(acc.id.clone()).or_default();
            state.prune_minute_windows(now);
            state.sync_periods(&day_key, &month_key);
            let cd = state.cooldown_remaining_secs(now);
            let rpm_used = state.recent_minute_hits.len() as u32;
            let tpm_used = state.tpm_used();
            let (quota_usage_pct, quota_alert, exceeded_reason) =
                evaluate_quota_status(acc, &state.usage, rpm_used, tpm_used);

            let status = if !acc.enabled {
                "disabled"
            } else if !acc.is_ready() {
                "missing_key"
            } else if cd > 0 {
                "cooldown"
            } else if acc.quota.enforce_limits
                && let Some(ref reason) = exceeded_reason
            {
                if reason.starts_with("rpm_limited") {
                    "rpm_limited"
                } else if reason.starts_with("rpd_limited") {
                    "rpd_limited"
                } else if reason.starts_with("tpm_limited") {
                    "tpm_limited"
                } else if reason.starts_with("tpd_limited") {
                    "tpd_limited"
                } else if reason.starts_with("monthly_req_limited") {
                    "monthly_req_limited"
                } else if reason.starts_with("monthly_tok_limited") {
                    "monthly_tok_limited"
                } else {
                    "budget_exceeded"
                }
            } else {
                healthy_count += 1;
                "healthy"
            };

            accounts.push(AccountHealthSnapshot {
                id: acc.id.clone(),
                label: acc.label.clone(),
                provider: acc.provider.code().to_string(),
                tier: acc.tier.code().to_string(),
                model: acc.model.clone(),
                image_model: acc.image_model.clone(),
                enabled: acc.enabled,
                has_api_key: !acc.api_key.trim().is_empty(),
                api_key_hint: mask_secret(&acc.api_key),
                proxy_hint: acc.proxy_url.as_deref().and_then(mask_proxy_url),
                status: status.to_string(),
                cooldown_remaining_secs: cd,
                rpm_used,
                rpm_limit: acc.rpm_limit,
                rpd_used: state.usage.day_requests,
                rpd_limit: acc.rpd_limit,
                tpm_used,
                tpm_limit: acc.quota.tpm_limit,
                tpd_used: state.usage.day_total_tokens,
                tpd_limit: acc.quota.tpd_limit,
                monthly_requests_used: state.usage.month_requests,
                monthly_request_limit: acc.quota.monthly_request_limit,
                monthly_tokens_used: state.usage.month_total_tokens,
                monthly_token_limit: acc.quota.monthly_token_limit,
                daily_cost_usd: state.usage.day_cost_usd,
                daily_budget_usd: acc.quota.daily_budget_usd,
                monthly_cost_usd: state.usage.month_cost_usd,
                monthly_budget_usd: acc.quota.monthly_budget_usd,
                quota_usage_pct,
                quota_alert,
                enforce_limits: acc.quota.enforce_limits,
                provider_rate_limits: state.usage.last_provider_limits.clone(),
                total_requests: state.usage.lifetime_requests,
                total_errors: state.usage.lifetime_errors,
                rate_limit_hits: state.usage.lifetime_rate_limit_hits,
                last_latency_ms: state.last_latency_ms,
                last_error: state.last_error.clone(),
            });
        }

        guard.proxy_cooldowns.retain(|_, until| *until > now);
        let active_proxy_cooldowns = guard.proxy_cooldowns.len();

        RouterStatusSnapshot {
            router_enabled: cfg.use_router,
            active_combo_model: cfg.active_combo_model.clone(),
            proxy_pool_count: cfg.proxy_pool.len(),
            active_proxy_cooldowns,
            rotate_proxy_pool: cfg.rotate_proxy_pool,
            healthy_accounts: healthy_count,
            total_accounts: cfg.accounts.len(),
            accounts,
            combo_models: cfg.combo_models,
        }
    }

    pub fn quota_snapshot(&self) -> QuotaSummarySnapshot {
        let cfg = self.config();
        let now = Instant::now();
        let now_unix = unix_now_secs();
        let (day_key, month_key) = current_utc_period_keys();
        let mut guard = self.metrics.inner.lock().unwrap_or_else(|e| e.into_inner());

        let mut healthy_accounts = 0usize;
        let mut warning_accounts = 0usize;
        let mut exceeded_accounts = 0usize;
        let mut total_day_requests = 0u64;
        let mut total_day_tokens = 0u64;
        let mut total_day_cost_usd = 0.0_f64;
        let mut total_month_requests = 0u64;
        let mut total_month_tokens = 0u64;
        let mut total_month_cost_usd = 0.0_f64;
        let mut accounts = Vec::with_capacity(cfg.accounts.len());

        for acc in &cfg.accounts {
            let state = guard.accounts.entry(acc.id.clone()).or_default();
            state.prune_minute_windows(now);
            state.sync_periods(&day_key, &month_key);
            let cd = state.cooldown_remaining_secs(now);
            let rpm_used = state.recent_minute_hits.len() as u32;
            let tpm_used = state.tpm_used();
            let (max_usage_pct, alert_level, exceeded_reason) =
                evaluate_quota_status(acc, &state.usage, rpm_used, tpm_used);

            let status = if !acc.enabled {
                "disabled"
            } else if !acc.is_ready() {
                "missing_key"
            } else if cd > 0 {
                "cooldown"
            } else if acc.quota.enforce_limits && exceeded_reason.is_some() {
                "quota_exceeded"
            } else {
                "healthy"
            };

            match alert_level {
                QuotaAlertLevel::Exceeded => exceeded_accounts += 1,
                QuotaAlertLevel::Warning => warning_accounts += 1,
                QuotaAlertLevel::Ok => {
                    if status == "healthy" {
                        healthy_accounts += 1;
                    }
                }
            }

            total_day_requests = total_day_requests.saturating_add(state.usage.day_requests as u64);
            total_day_tokens = total_day_tokens.saturating_add(state.usage.day_total_tokens);
            total_day_cost_usd += state.usage.day_cost_usd;
            total_month_requests =
                total_month_requests.saturating_add(state.usage.month_requests as u64);
            total_month_tokens = total_month_tokens.saturating_add(state.usage.month_total_tokens);
            total_month_cost_usd += state.usage.month_cost_usd;

            accounts.push(AccountQuotaSnapshot {
                id: acc.id.clone(),
                label: acc.label.clone(),
                provider: acc.provider.code().to_string(),
                tier: acc.tier.code().to_string(),
                model: acc.model.clone(),
                enabled: acc.enabled,
                status: status.to_string(),
                cooldown_remaining_secs: cd,
                warn_threshold_pct: acc.quota.warn_threshold_pct,
                enforce_limits: acc.quota.enforce_limits,
                rpm_used,
                rpm_limit: acc.rpm_limit,
                tpm_used,
                tpm_limit: acc.quota.tpm_limit,
                day_requests: state.usage.day_requests,
                rpd_limit: acc.rpd_limit,
                day_tokens: state.usage.day_total_tokens,
                tpd_limit: acc.quota.tpd_limit,
                day_images: state.usage.day_images,
                day_cost_usd: state.usage.day_cost_usd,
                daily_budget_usd: acc.quota.daily_budget_usd,
                month_requests: state.usage.month_requests,
                monthly_request_limit: acc.quota.monthly_request_limit,
                month_tokens: state.usage.month_total_tokens,
                monthly_token_limit: acc.quota.monthly_token_limit,
                month_images: state.usage.month_images,
                month_cost_usd: state.usage.month_cost_usd,
                monthly_budget_usd: acc.quota.monthly_budget_usd,
                cost_per_1m_input_usd: acc.quota.cost_per_1m_input_usd,
                cost_per_1m_output_usd: acc.quota.cost_per_1m_output_usd,
                cost_per_image_usd: acc.quota.cost_per_image_usd,
                lifetime_requests: state.usage.lifetime_requests,
                lifetime_tokens: state.usage.lifetime_tokens,
                lifetime_images: state.usage.lifetime_images,
                lifetime_cost_usd: state.usage.lifetime_cost_usd,
                lifetime_errors: state.usage.lifetime_errors,
                lifetime_rate_limit_hits: state.usage.lifetime_rate_limit_hits,
                last_used_unix: state.usage.last_used_unix,
                max_usage_pct,
                alert_level,
                exceeded_reason,
                provider_rate_limits: state.usage.last_provider_limits.clone(),
            });
        }

        QuotaSummarySnapshot {
            day_key,
            month_key,
            daily_reset_in_secs: seconds_until_next_utc_day(now_unix),
            monthly_reset_in_secs: seconds_until_next_utc_month(now_unix),
            total_accounts: cfg.accounts.len(),
            healthy_accounts,
            warning_accounts,
            exceeded_accounts,
            total_day_requests,
            total_day_tokens,
            total_day_cost_usd,
            total_month_requests,
            total_month_tokens,
            total_month_cost_usd,
            accounts,
            ledger_path: self
                .metrics
                .persistence_path()
                .map(|p| p.display().to_string()),
        }
    }
}

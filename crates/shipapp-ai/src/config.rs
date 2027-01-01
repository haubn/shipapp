use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AiProviderKind {
    #[default]
    #[serde(alias = "openai")]
    OpenAi,
    Gemini,
    Claude,
    Ollama,
    #[serde(alias = "openai-compatible", alias = "custom")]
    OpenAiCompatible,
}

impl AiProviderKind {
    pub const ALL: &'static [AiProviderKind] = &[
        Self::OpenAi,
        Self::Gemini,
        Self::Claude,
        Self::Ollama,
        Self::OpenAiCompatible,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Self::OpenAi => "openai",
            Self::Gemini => "gemini",
            Self::Claude => "claude",
            Self::Ollama => "ollama",
            Self::OpenAiCompatible => "openai_compatible",
        }
    }

    pub fn from_code(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().replace('-', "_").as_str() {
            "openai" | "gpt" => Some(Self::OpenAi),
            "gemini" | "google" | "google_gemini" => Some(Self::Gemini),
            "claude" | "anthropic" => Some(Self::Claude),
            "ollama" | "local" => Some(Self::Ollama),
            "openai_compatible" | "compatible" | "custom" | "groq" | "openrouter" | "cerebras"
            | "github" | "github_models" | "mistral" => Some(Self::OpenAiCompatible),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::OpenAi => "OpenAI",
            Self::Gemini => "Gemini",
            Self::Claude => "Claude",
            Self::Ollama => "Ollama",
            Self::OpenAiCompatible => "Custom",
        }
    }

    pub fn default_base_url(self) -> &'static str {
        match self {
            Self::OpenAi | Self::OpenAiCompatible => "https://api.openai.com/v1",
            Self::Gemini => "https://generativelanguage.googleapis.com/v1beta",
            Self::Claude => "https://api.anthropic.com/v1",
            Self::Ollama => "http://127.0.0.1:11434",
        }
    }

    pub fn default_model(self) -> &'static str {
        match self {
            Self::OpenAi | Self::OpenAiCompatible => "gpt-4o-mini",
            Self::Gemini => "gemini-2.5-flash",
            Self::Claude => "claude-sonnet-4-20250514",
            Self::Ollama => "llama3.2",
        }
    }

    pub fn default_image_model(self) -> &'static str {
        match self {
            Self::OpenAi | Self::OpenAiCompatible => "gpt-image-1",
            Self::Gemini => "imagen-3.0-generate-002",
            Self::Claude | Self::Ollama => "",
        }
    }

    pub fn requires_api_key(self) -> bool {
        !matches!(self, Self::Ollama)
    }

    pub fn supports_images(self) -> bool {
        matches!(self, Self::OpenAi | Self::Gemini | Self::OpenAiCompatible)
    }
}

/// Billing tier ordered so free tiers are automatically preferred first (`Free < Local < Freemium < Paid`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccountTier {
    #[default]
    Free,
    Local,
    Freemium,
    Paid,
}

impl AccountTier {
    pub const ALL: &'static [AccountTier] =
        &[Self::Free, Self::Local, Self::Freemium, Self::Paid];

    pub fn code(self) -> &'static str {
        match self {
            Self::Free => "free",
            Self::Local => "local",
            Self::Freemium => "freemium",
            Self::Paid => "paid",
        }
    }

    pub fn from_code(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "free" => Some(Self::Free),
            "local" => Some(Self::Local),
            "freemium" | "trial" | "credit" => Some(Self::Freemium),
            "paid" | "pro" => Some(Self::Paid),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Free => "FREE",
            Self::Local => "LOCAL",
            Self::Freemium => "FREEMIUM",
            Self::Paid => "PAID",
        }
    }

    pub fn default_priority(self) -> u32 {
        match self {
            Self::Free => 10,
            Self::Local => 20,
            Self::Freemium => 50,
            Self::Paid => 100,
        }
    }
}

/// Preconfigured free-first provider profile for quick onboarding.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct FreeProviderPreset {
    pub id: &'static str,
    pub label: &'static str,
    pub provider: AiProviderKind,
    pub tier: AccountTier,
    pub base_url: &'static str,
    pub model: &'static str,
    pub image_model: &'static str,
    pub rpm_limit: u32,
    pub rpd_limit: u32,
    pub tpm_limit: u64,
    pub tpd_limit: u64,
    pub monthly_token_limit: u64,
    pub cooldown_secs: u64,
    pub notes: &'static str,
}

pub const FREE_PRESETS: &[FreeProviderPreset] = &[
    FreeProviderPreset {
        id: "gemini_free",
        label: "Gemini Free",
        provider: AiProviderKind::Gemini,
        tier: AccountTier::Free,
        base_url: "https://generativelanguage.googleapis.com/v1beta",
        model: "gemini-2.5-flash",
        image_model: "imagen-3.0-generate-002",
        rpm_limit: 10,
        rpd_limit: 250,
        tpm_limit: 250_000,
        tpd_limit: 1_000_000,
        monthly_token_limit: 0,
        cooldown_secs: 60,
        notes: "Google AI Studio free tier (multiple keys supported; rotate proxies per account)",
    },
    FreeProviderPreset {
        id: "gemini_lite_free",
        label: "Gemini Lite",
        provider: AiProviderKind::Gemini,
        tier: AccountTier::Free,
        base_url: "https://generativelanguage.googleapis.com/v1beta",
        model: "gemini-2.5-flash-lite",
        image_model: "imagen-3.0-generate-002",
        rpm_limit: 15,
        rpd_limit: 1000,
        tpm_limit: 250_000,
        tpd_limit: 2_000_000,
        monthly_token_limit: 0,
        cooldown_secs: 45,
        notes: "High-RPD Google AI Studio free tier for fast copy & translation",
    },
    FreeProviderPreset {
        id: "groq_free",
        label: "Groq Free",
        provider: AiProviderKind::OpenAiCompatible,
        tier: AccountTier::Free,
        base_url: "https://api.groq.com/openai/v1",
        model: "llama-3.3-70b-versatile",
        image_model: "",
        rpm_limit: 25,
        rpd_limit: 1000,
        tpm_limit: 12_000,
        tpd_limit: 100_000,
        monthly_token_limit: 0,
        cooldown_secs: 60,
        notes: "Ultra-fast free Llama 3.3 70B via OpenAI-compatible API",
    },
    FreeProviderPreset {
        id: "openrouter_free",
        label: "OpenRouter Free",
        provider: AiProviderKind::OpenAiCompatible,
        tier: AccountTier::Free,
        base_url: "https://openrouter.ai/api/v1",
        model: "openrouter/free",
        image_model: "",
        rpm_limit: 18,
        rpd_limit: 200,
        tpm_limit: 0,
        tpd_limit: 0,
        monthly_token_limit: 0,
        cooldown_secs: 60,
        notes: "OpenRouter automatic :free model pool (no credit card required)",
    },
    FreeProviderPreset {
        id: "cerebras_free",
        label: "Cerebras Free",
        provider: AiProviderKind::OpenAiCompatible,
        tier: AccountTier::Free,
        base_url: "https://api.cerebras.ai/v1",
        model: "llama-3.3-70b",
        image_model: "",
        rpm_limit: 25,
        rpd_limit: 1000,
        tpm_limit: 60_000,
        tpd_limit: 1_000_000,
        monthly_token_limit: 0,
        cooldown_secs: 60,
        notes: "High-speed free inference endpoint (OpenAI-compatible)",
    },
    FreeProviderPreset {
        id: "github_models_free",
        label: "GitHub Models",
        provider: AiProviderKind::OpenAiCompatible,
        tier: AccountTier::Free,
        base_url: "https://models.github.ai/inference",
        model: "openai/gpt-4o-mini",
        image_model: "",
        rpm_limit: 10,
        rpd_limit: 150,
        tpm_limit: 8_000,
        tpd_limit: 150_000,
        monthly_token_limit: 0,
        cooldown_secs: 60,
        notes: "Free GitHub Models quota using a personal access token (models:read)",
    },
    FreeProviderPreset {
        id: "mistral_free",
        label: "Mistral Free",
        provider: AiProviderKind::OpenAiCompatible,
        tier: AccountTier::Free,
        base_url: "https://api.mistral.ai/v1",
        model: "mistral-small-latest",
        image_model: "",
        rpm_limit: 15,
        rpd_limit: 500,
        tpm_limit: 500_000,
        tpd_limit: 0,
        monthly_token_limit: 1_000_000_000,
        cooldown_secs: 60,
        notes: "Mistral Experiment free plan (OpenAI-compatible endpoint)",
    },
    FreeProviderPreset {
        id: "ollama_local",
        label: "Ollama Local",
        provider: AiProviderKind::Ollama,
        tier: AccountTier::Local,
        base_url: "http://127.0.0.1:11434",
        model: "llama3.2",
        image_model: "",
        rpm_limit: 0,
        rpd_limit: 0,
        tpm_limit: 0,
        tpd_limit: 0,
        monthly_token_limit: 0,
        cooldown_secs: 15,
        notes: "Unlimited local fallback — zero API key, zero rate limit, offline ready",
    },
];

impl FreeProviderPreset {
    pub fn find(id: &str) -> Option<&'static FreeProviderPreset> {
        let needle = id.trim().to_ascii_lowercase().replace('-', "_");
        FREE_PRESETS
            .iter()
            .find(|p| p.id == needle || p.label.to_ascii_lowercase().replace(' ', "_") == needle)
    }

    pub fn to_account(
        &self,
        id: String,
        label: Option<String>,
        api_key: String,
        proxy_url: Option<String>,
    ) -> AiAccount {
        let mut acc = AiAccount {
            id,
            label: label.unwrap_or_else(|| self.label.to_string()),
            provider: self.provider,
            tier: self.tier,
            api_key,
            base_url: self.base_url.to_string(),
            model: self.model.to_string(),
            image_model: self.image_model.to_string(),
            proxy_url,
            enabled: true,
            priority: self.tier.default_priority(),
            weight: 1,
            cooldown_secs: self.cooldown_secs,
            rpm_limit: self.rpm_limit,
            rpd_limit: self.rpd_limit,
            quota: AccountQuota {
                tpm_limit: self.tpm_limit,
                tpd_limit: self.tpd_limit,
                monthly_token_limit: self.monthly_token_limit,
                ..AccountQuota::default()
            },
            notes: self.notes.to_string(),
        };
        acc.normalize();
        acc
    }
}

fn default_true() -> bool {
    true
}

fn default_warn_threshold_pct() -> u8 {
    80
}

fn default_weight() -> u32 {
    1
}

fn default_cooldown_secs() -> u64 {
    60
}

fn default_max_failover() -> usize {
    8
}

fn default_temperature() -> f32 {
    0.7
}

fn default_gateway_host() -> String {
    "127.0.0.1".to_string()
}

fn default_gateway_port() -> u16 {
    8787
}

fn default_combo_id() -> String {
    "shipapp-free-auto".to_string()
}

/// Masks a proxy URL so embedded credentials (`user:pass@`) are never printed in logs or JSON.
pub fn mask_proxy_url(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Ok(mut parsed) = url::Url::parse(trimmed) {
        let has_auth = !parsed.username().is_empty() || parsed.password().is_some();
        if has_auth {
            let _ = parsed.set_username("***");
            let _ = parsed.set_password(Some("***"));
        }
        return Some(parsed.to_string().trim_end_matches('/').to_string());
    }
    if let Some((scheme_user, host)) = trimmed.rsplit_once('@') {
        let scheme = scheme_user
            .split_once("://")
            .map(|(s, _)| format!("{s}://"))
            .unwrap_or_default();
        return Some(format!("{scheme}***:***@{host}"));
    }
    Some(trimmed.to_string())
}

/// Per-account quota policy covering request, token, and USD budget limits.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AccountQuota {
    #[serde(default)]
    pub monthly_request_limit: u32,
    #[serde(default)]
    pub tpm_limit: u64,
    #[serde(default)]
    pub tpd_limit: u64,
    #[serde(default)]
    pub monthly_token_limit: u64,
    #[serde(default)]
    pub daily_budget_usd: f64,
    #[serde(default)]
    pub monthly_budget_usd: f64,
    #[serde(default)]
    pub cost_per_1m_input_usd: f64,
    #[serde(default)]
    pub cost_per_1m_output_usd: f64,
    #[serde(default)]
    pub cost_per_image_usd: f64,
    #[serde(default = "default_warn_threshold_pct")]
    pub warn_threshold_pct: u8,
    #[serde(default = "default_true", alias = "auto_failover_on_quota")]
    pub enforce_limits: bool,
}

impl Default for AccountQuota {
    fn default() -> Self {
        Self {
            monthly_request_limit: 0,
            tpm_limit: 0,
            tpd_limit: 0,
            monthly_token_limit: 0,
            daily_budget_usd: 0.0,
            monthly_budget_usd: 0.0,
            cost_per_1m_input_usd: 0.0,
            cost_per_1m_output_usd: 0.0,
            cost_per_image_usd: 0.0,
            warn_threshold_pct: default_warn_threshold_pct(),
            enforce_limits: true,
        }
    }
}

fn sanitize_non_negative(val: f64) -> f64 {
    if val.is_finite() && val > 0.0 {
        val
    } else {
        0.0
    }
}

impl AccountQuota {
    pub fn normalize(&mut self) {
        self.daily_budget_usd = sanitize_non_negative(self.daily_budget_usd);
        self.monthly_budget_usd = sanitize_non_negative(self.monthly_budget_usd);
        self.cost_per_1m_input_usd = sanitize_non_negative(self.cost_per_1m_input_usd);
        self.cost_per_1m_output_usd = sanitize_non_negative(self.cost_per_1m_output_usd);
        self.cost_per_image_usd = sanitize_non_negative(self.cost_per_image_usd);
        self.warn_threshold_pct = if self.warn_threshold_pct == 0 {
            default_warn_threshold_pct()
        } else {
            self.warn_threshold_pct.clamp(1, 99)
        };
    }

    pub fn estimate_chat_cost(&self, prompt_tokens: u64, completion_tokens: u64) -> f64 {
        let in_cost = (prompt_tokens as f64 / 1_000_000.0) * self.cost_per_1m_input_usd;
        let out_cost = (completion_tokens as f64 / 1_000_000.0) * self.cost_per_1m_output_usd;
        in_cost + out_cost
    }

    pub fn has_any_limit(&self, rpm_limit: u32, rpd_limit: u32) -> bool {
        rpm_limit > 0
            || rpd_limit > 0
            || self.monthly_request_limit > 0
            || self.tpm_limit > 0
            || self.tpd_limit > 0
            || self.monthly_token_limit > 0
            || self.daily_budget_usd > 0.0
            || self.monthly_budget_usd > 0.0
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct AiAccount {
    pub id: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub provider: AiProviderKind,
    #[serde(default)]
    pub tier: AccountTier,
    #[serde(default)]
    pub api_key: String,
    #[serde(default)]
    pub base_url: String,
    #[serde(default)]
    pub model: String,
    #[serde(default)]
    pub image_model: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proxy_url: Option<String>,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub priority: u32,
    #[serde(default = "default_weight")]
    pub weight: u32,
    #[serde(default = "default_cooldown_secs")]
    pub cooldown_secs: u64,
    #[serde(default)]
    pub rpm_limit: u32,
    #[serde(default)]
    pub rpd_limit: u32,
    #[serde(default)]
    pub quota: AccountQuota,
    #[serde(default)]
    pub notes: String,
}

impl Default for AiAccount {
    fn default() -> Self {
        let provider = AiProviderKind::default();
        let tier = AccountTier::default();
        Self {
            id: String::new(),
            label: String::new(),
            provider,
            tier,
            api_key: String::new(),
            base_url: provider.default_base_url().to_string(),
            model: provider.default_model().to_string(),
            image_model: String::new(),
            proxy_url: None,
            enabled: true,
            priority: tier.default_priority(),
            weight: default_weight(),
            cooldown_secs: default_cooldown_secs(),
            rpm_limit: 0,
            rpd_limit: 0,
            quota: AccountQuota::default(),
            notes: String::new(),
        }
    }
}

impl fmt::Debug for AiAccount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AiAccount")
            .field("id", &self.id)
            .field("label", &self.label)
            .field("provider", &self.provider)
            .field("tier", &self.tier)
            .field(
                "api_key",
                &if self.api_key.trim().is_empty() {
                    "<empty>"
                } else {
                    "<redacted>"
                },
            )
            .field("base_url", &self.base_url)
            .field("model", &self.model)
            .field("image_model", &self.image_model)
            .field(
                "proxy_url",
                &self.proxy_url.as_deref().and_then(mask_proxy_url),
            )
            .field("enabled", &self.enabled)
            .field("priority", &self.priority)
            .field("weight", &self.weight)
            .field("cooldown_secs", &self.cooldown_secs)
            .field("rpm_limit", &self.rpm_limit)
            .field("rpd_limit", &self.rpd_limit)
            .field("quota", &self.quota)
            .finish()
    }
}

impl AiAccount {
    pub fn normalize(&mut self) {
        self.id = self
            .id
            .trim()
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                    c.to_ascii_lowercase()
                } else {
                    '-'
                }
            })
            .collect();
        if self.id.is_empty() {
            self.id = format!("{}-acct", self.provider.code());
        }
        if self.label.trim().is_empty() {
            self.label = self.id.clone();
        } else {
            self.label = self.label.trim().to_string();
        }
        self.api_key = self.api_key.trim().to_string();
        if self.base_url.trim().is_empty() {
            self.base_url = self.provider.default_base_url().to_string();
        }
        self.base_url = self.base_url.trim().trim_end_matches('/').to_string();
        if self.model.trim().is_empty() {
            self.model = self.provider.default_model().to_string();
        } else {
            self.model = self.model.trim().to_string();
        }
        self.image_model = self.image_model.trim().to_string();
        if let Some(ref mut p) = self.proxy_url {
            let trimmed = p.trim().to_string();
            if trimmed.is_empty() {
                self.proxy_url = None;
            } else {
                *p = trimmed;
            }
        }
        if self.priority == 0 {
            self.priority = self.tier.default_priority();
        }
        self.weight = self.weight.clamp(1, 5);
        self.cooldown_secs = self.cooldown_secs.clamp(5, 86_400);
        self.quota.normalize();
        self.notes = self.notes.trim().to_string();
    }

    pub fn is_ready(&self) -> bool {
        !self.provider.requires_api_key() || !self.api_key.trim().is_empty()
    }

    pub fn is_image_ready(&self) -> bool {
        self.provider.supports_images()
            && self.is_ready()
            && !self.effective_image_model().is_empty()
    }

    pub fn effective_image_model(&self) -> &str {
        let m = self.image_model.trim();
        if !m.is_empty() {
            m
        } else {
            ""
        }
    }

    pub fn redacted_json(&self) -> Value {
        json!({
            "id": self.id,
            "label": self.label,
            "provider": self.provider.code(),
            "provider_label": self.provider.label(),
            "tier": self.tier.code(),
            "tier_label": self.tier.label(),
            "base_url": self.base_url,
            "model": self.model,
            "image_model": self.image_model,
            "has_api_key": !self.api_key.trim().is_empty(),
            "api_key_hint": mask_secret(&self.api_key),
            "proxy_hint": self.proxy_url.as_deref().and_then(mask_proxy_url),
            "has_proxy": self.proxy_url.as_deref().is_some_and(|s| !s.trim().is_empty()),
            "enabled": self.enabled,
            "priority": self.priority,
            "weight": self.weight,
            "cooldown_secs": self.cooldown_secs,
            "rpm_limit": self.rpm_limit,
            "rpd_limit": self.rpd_limit,
            "quota": &self.quota,
            "ready": self.is_ready(),
            "image_ready": self.is_image_ready(),
            "notes": self.notes,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoutingStrategy {
    #[default]
    FreeFirstRoundRobin,
    RoundRobin,
    PriorityFailover,
    LeastUsed,
}

impl RoutingStrategy {
    pub const ALL: &'static [RoutingStrategy] = &[
        Self::FreeFirstRoundRobin,
        Self::RoundRobin,
        Self::PriorityFailover,
        Self::LeastUsed,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Self::FreeFirstRoundRobin => "free_first_round_robin",
            Self::RoundRobin => "round_robin",
            Self::PriorityFailover => "priority_failover",
            Self::LeastUsed => "least_used",
        }
    }

    pub fn from_code(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().replace('-', "_").as_str() {
            "free_first_round_robin" | "free_first" | "free" => Some(Self::FreeFirstRoundRobin),
            "round_robin" | "rr" | "rotate" => Some(Self::RoundRobin),
            "priority_failover" | "priority" | "failover" => Some(Self::PriorityFailover),
            "least_used" | "least" => Some(Self::LeastUsed),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::FreeFirstRoundRobin => "Free-First RR",
            Self::RoundRobin => "Round-Robin",
            Self::PriorityFailover => "Priority",
            Self::LeastUsed => "Least Used",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComboTarget {
    pub account_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_override: Option<String>,
    #[serde(default = "default_weight")]
    pub weight: u32,
}

impl ComboTarget {
    pub fn normalize(&mut self) {
        self.account_id = self.account_id.trim().to_ascii_lowercase();
        if let Some(ref mut m) = self.model_override {
            let trimmed = m.trim().to_string();
            if trimmed.is_empty() {
                self.model_override = None;
            } else {
                *m = trimmed;
            }
        }
        self.weight = self.weight.clamp(1, 5);
    }
}

/// Virtual model combining multiple provider accounts with automatic rotation and failover.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComboModel {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub strategy: RoutingStrategy,
    #[serde(default = "default_true")]
    pub free_first: bool,
    /// When empty, targets all enabled ready accounts automatically.
    #[serde(default)]
    pub targets: Vec<ComboTarget>,
    #[serde(default = "default_max_failover")]
    pub max_failover_attempts: usize,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

impl ComboModel {
    pub fn normalize(&mut self) {
        self.id = self
            .id
            .trim()
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' {
                    c.to_ascii_lowercase()
                } else {
                    '-'
                }
            })
            .collect();
        if self.id.is_empty() {
            self.id = default_combo_id();
        }
        if self.name.trim().is_empty() {
            self.name = self.id.clone();
        } else {
            self.name = self.name.trim().to_string();
        }
        for t in &mut self.targets {
            t.normalize();
        }
        self.targets.retain(|t| !t.account_id.is_empty());
        self.max_failover_attempts = self.max_failover_attempts.clamp(1, 24);
    }
}

/// Settings for exposing ShipApp's AI Router as a local or LAN OpenAI-compatible HTTP server.
#[derive(Clone, Serialize, Deserialize)]
pub struct LocalGatewayConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "default_gateway_host")]
    pub bind_host: String,
    #[serde(default = "default_gateway_port")]
    pub port: u16,
    #[serde(default)]
    pub public_lan: bool,
    #[serde(default)]
    pub require_auth: bool,
    #[serde(default)]
    pub api_key: String,
    #[serde(default = "default_true")]
    pub allow_cors: bool,
    #[serde(default = "default_combo_id")]
    pub default_model: String,
}

impl Default for LocalGatewayConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            bind_host: default_gateway_host(),
            port: default_gateway_port(),
            public_lan: false,
            require_auth: false,
            api_key: String::new(),
            allow_cors: true,
            default_model: default_combo_id(),
        }
    }
}

impl fmt::Debug for LocalGatewayConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LocalGatewayConfig")
            .field("enabled", &self.enabled)
            .field("bind_host", &self.bind_host)
            .field("port", &self.port)
            .field("public_lan", &self.public_lan)
            .field("require_auth", &self.require_auth)
            .field(
                "api_key",
                &if self.api_key.trim().is_empty() {
                    "<empty>"
                } else {
                    "<redacted>"
                },
            )
            .field("allow_cors", &self.allow_cors)
            .field("default_model", &self.default_model)
            .finish()
    }
}

impl LocalGatewayConfig {
    pub fn normalize(&mut self) {
        if self.bind_host.trim().is_empty() {
            self.bind_host = default_gateway_host();
        } else {
            self.bind_host = self.bind_host.trim().to_string();
        }
        if self.port == 0 {
            self.port = default_gateway_port();
        }
        self.api_key = self.api_key.trim().to_string();
        if self.default_model.trim().is_empty() {
            self.default_model = default_combo_id();
        } else {
            self.default_model = self.default_model.trim().to_string();
        }
    }

    pub fn effective_bind_addr(&self) -> String {
        let host = if self.public_lan {
            "0.0.0.0"
        } else {
            self.bind_host.trim()
        };
        let host = if host.is_empty() { "127.0.0.1" } else { host };
        let port = if self.port == 0 {
            default_gateway_port()
        } else {
            self.port
        };
        format!("{host}:{port}")
    }

    pub fn redacted_json(&self) -> Value {
        json!({
            "enabled": self.enabled,
            "bind_host": self.bind_host,
            "port": self.port,
            "public_lan": self.public_lan,
            "effective_bind_addr": self.effective_bind_addr(),
            "require_auth": self.require_auth,
            "has_api_key": !self.api_key.trim().is_empty(),
            "api_key_hint": mask_secret(&self.api_key),
            "allow_cors": self.allow_cors,
            "default_model": self.default_model,
        })
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct AiConfig {
    #[serde(default)]
    pub provider: AiProviderKind,
    #[serde(default)]
    pub api_key: String,
    #[serde(default)]
    pub base_url: String,
    #[serde(default)]
    pub model: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_provider: Option<AiProviderKind>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_api_key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_base_url: Option<String>,
    #[serde(default)]
    pub image_model: String,
    #[serde(default = "default_temperature")]
    pub temperature: f32,

    // Multi-provider router, account pool, proxy pool & local OpenAI gateway
    #[serde(default)]
    pub use_router: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_combo_model: Option<String>,
    #[serde(default)]
    pub accounts: Vec<AiAccount>,
    #[serde(default)]
    pub combo_models: Vec<ComboModel>,
    #[serde(default)]
    pub proxy_pool: Vec<String>,
    #[serde(default)]
    pub rotate_proxy_pool: bool,
    #[serde(default)]
    pub gateway: LocalGatewayConfig,
}

impl Default for AiConfig {
    fn default() -> Self {
        let p = AiProviderKind::OpenAi;
        Self {
            provider: p,
            api_key: String::new(),
            base_url: p.default_base_url().to_string(),
            model: p.default_model().to_string(),
            image_provider: None,
            image_api_key: None,
            image_base_url: None,
            image_model: p.default_image_model().to_string(),
            temperature: default_temperature(),
            use_router: false,
            active_combo_model: None,
            accounts: Vec::new(),
            combo_models: Vec::new(),
            proxy_pool: Vec::new(),
            rotate_proxy_pool: false,
            gateway: LocalGatewayConfig::default(),
        }
    }
}

impl fmt::Debug for AiConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AiConfig")
            .field("provider", &self.provider)
            .field(
                "api_key",
                &if self.api_key.is_empty() {
                    "<empty>"
                } else {
                    "<redacted>"
                },
            )
            .field("base_url", &self.base_url)
            .field("model", &self.model)
            .field("image_provider", &self.image_provider)
            .field(
                "image_api_key",
                &self
                    .image_api_key
                    .as_ref()
                    .filter(|s| !s.is_empty())
                    .map(|_| "<redacted>"),
            )
            .field("image_base_url", &self.image_base_url)
            .field("image_model", &self.image_model)
            .field("temperature", &self.temperature)
            .field("use_router", &self.use_router)
            .field("active_combo_model", &self.active_combo_model)
            .field("accounts", &self.accounts)
            .field("combo_models", &self.combo_models)
            .field(
                "proxy_pool",
                &self
                    .proxy_pool
                    .iter()
                    .filter_map(|p| mask_proxy_url(p))
                    .collect::<Vec<_>>(),
            )
            .field("rotate_proxy_pool", &self.rotate_proxy_pool)
            .field("gateway", &self.gateway)
            .finish()
    }
}

pub fn mask_secret(secret: &str) -> Option<String> {
    let trimmed = secret.trim();
    if trimmed.is_empty() {
        return None;
    }
    let chars: Vec<char> = trimmed.chars().collect();
    if chars.len() <= 8 {
        return Some("****".to_string());
    }
    let head: String = chars[..3].iter().collect();
    let tail: String = chars[chars.len() - 4..].iter().collect();
    Some(format!("{head}…{tail}"))
}

fn non_empty_env(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

pub fn ai_config_path() -> Option<PathBuf> {
    if let Some(xdg) = non_empty_env("XDG_CONFIG_HOME") {
        return Some(PathBuf::from(xdg).join("shipapp").join("ai_config.json"));
    }
    #[cfg(target_os = "windows")]
    {
        if let Some(appdata) = non_empty_env("APPDATA") {
            return Some(PathBuf::from(appdata).join("shipapp").join("ai_config.json"));
        }
    }
    non_empty_env("HOME").map(|h| {
        PathBuf::from(h)
            .join(".config")
            .join("shipapp")
            .join("ai_config.json")
    })
}

/// Returns the persistent quota usage ledger path next to `ai_config.json`.
pub fn ai_quota_path() -> Option<PathBuf> {
    ai_config_path()
        .and_then(|p| p.parent().map(|dir| dir.join("ai_quota_usage.json")))
}

pub fn load_ai_config_from_path(path: &Path) -> Result<Option<AiConfig>> {
    if !path.is_file() {
        return Ok(None);
    }
    let raw = fs::read_to_string(path)
        .with_context(|| format!("Failed to read AI config at {}", path.display()))?;
    let mut cfg: AiConfig = serde_json::from_str(&raw)
        .with_context(|| format!("Failed to parse AI config JSON at {}", path.display()))?;
    cfg.normalize();
    Ok(Some(cfg))
}

pub fn save_ai_config_to_path(path: &Path, cfg: &AiConfig) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("Failed to create config dir {}", parent.display()))?;
    }
    let mut normalized = cfg.clone();
    normalized.normalize();
    let data = serde_json::to_string_pretty(&normalized)?;
    fs::write(path, data)
        .with_context(|| format!("Failed to write AI config to {}", path.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let perms = fs::Permissions::from_mode(0o600);
        let _ = fs::set_permissions(path, perms);
    }
    Ok(())
}

pub fn save_ai_config(cfg: &AiConfig) -> Result<PathBuf> {
    let path =
        ai_config_path().context("Could not determine OS config directory for ai_config.json")?;
    save_ai_config_to_path(&path, cfg)?;
    Ok(path)
}

impl AiConfig {
    pub fn for_provider(provider: AiProviderKind) -> Self {
        Self {
            provider,
            api_key: String::new(),
            base_url: provider.default_base_url().to_string(),
            model: provider.default_model().to_string(),
            image_provider: None,
            image_api_key: None,
            image_base_url: None,
            image_model: provider.default_image_model().to_string(),
            temperature: default_temperature(),
            use_router: false,
            active_combo_model: None,
            accounts: Vec::new(),
            combo_models: Vec::new(),
            proxy_pool: Vec::new(),
            rotate_proxy_pool: false,
            gateway: LocalGatewayConfig::default(),
        }
    }

    pub fn default_free_combo() -> ComboModel {
        ComboModel {
            id: default_combo_id(),
            name: "Free Auto Pool".to_string(),
            strategy: RoutingStrategy::FreeFirstRoundRobin,
            free_first: true,
            targets: Vec::new(),
            max_failover_attempts: default_max_failover(),
            enabled: true,
        }
    }

    pub fn ensure_default_combo(&mut self) {
        if self.combo_models.is_empty() {
            let combo = Self::default_free_combo();
            if self.active_combo_model.is_none() {
                self.active_combo_model = Some(combo.id.clone());
            }
            self.combo_models.push(combo);
        } else if self.active_combo_model.is_none() {
            self.active_combo_model = self
                .combo_models
                .iter()
                .find(|c| c.enabled)
                .map(|c| c.id.clone());
        }
    }

    pub fn should_use_router(&self) -> bool {
        self.use_router && self.accounts.iter().any(|a| a.enabled && a.is_ready())
    }

    pub fn active_combo(&self) -> Option<&ComboModel> {
        if let Some(ref id) = self.active_combo_model
            && let Some(c) = self.combo_models.iter().find(|c| c.enabled && c.id == *id)
        {
            return Some(c);
        }
        self.combo_models.iter().find(|c| c.enabled)
    }

    pub fn normalize(&mut self) {
        if self.base_url.trim().is_empty() {
            self.base_url = self.provider.default_base_url().to_string();
        }
        self.base_url = self.base_url.trim().trim_end_matches('/').to_string();
        if self.model.trim().is_empty() {
            self.model = self.provider.default_model().to_string();
        } else {
            self.model = self.model.trim().to_string();
        }
        if let Some(ref mut base) = self.image_base_url {
            let trimmed = base.trim().trim_end_matches('/').to_string();
            if trimmed.is_empty() {
                self.image_base_url = None;
            } else {
                *base = trimmed;
            }
        }
        if let Some(ref mut k) = self.image_api_key {
            let trimmed = k.trim().to_string();
            if trimmed.is_empty() {
                self.image_api_key = None;
            } else {
                *k = trimmed;
            }
        }
        let eff_img = self.effective_image_provider();
        if self.image_model.trim().is_empty() {
            self.image_model = eff_img.default_image_model().to_string();
        } else {
            self.image_model = self.image_model.trim().to_string();
        }
        self.api_key = self.api_key.trim().to_string();
        self.temperature = self.temperature.clamp(0.0, 2.0);

        for acc in &mut self.accounts {
            acc.normalize();
        }
        for combo in &mut self.combo_models {
            combo.normalize();
        }
        self.proxy_pool = self
            .proxy_pool
            .iter()
            .map(|p| p.trim().to_string())
            .filter(|p| !p.is_empty())
            .collect();
        if let Some(ref mut active) = self.active_combo_model {
            let trimmed = active.trim().to_string();
            if trimmed.is_empty() {
                self.active_combo_model = None;
            } else {
                *active = trimmed;
            }
        }
        self.gateway.normalize();
        if self.use_router || !self.accounts.is_empty() {
            self.ensure_default_combo();
        }
    }

    pub fn load() -> Self {
        let mut cfg = ai_config_path()
            .and_then(|p| load_ai_config_from_path(&p).ok().flatten())
            .unwrap_or_default();

        // Explicit SHIPAPP_AI_* overrides
        if let Some(p_raw) = non_empty_env("SHIPAPP_AI_PROVIDER")
            && let Some(p) = AiProviderKind::from_code(&p_raw)
            && p != cfg.provider
        {
            cfg.provider = p;
            cfg.base_url = p.default_base_url().to_string();
            cfg.model = p.default_model().to_string();
            if cfg.image_provider.is_none() {
                cfg.image_model = p.default_image_model().to_string();
            }
        }
        if let Some(k) = non_empty_env("SHIPAPP_AI_API_KEY") {
            cfg.api_key = k;
        }
        if let Some(u) = non_empty_env("SHIPAPP_AI_BASE_URL") {
            cfg.base_url = u;
        }
        if let Some(m) = non_empty_env("SHIPAPP_AI_MODEL") {
            cfg.model = m;
        }
        if let Some(ip_raw) = non_empty_env("SHIPAPP_AI_IMAGE_PROVIDER")
            && let Some(ip) = AiProviderKind::from_code(&ip_raw)
        {
            cfg.image_provider = Some(ip);
            cfg.image_model = ip.default_image_model().to_string();
        }
        if let Some(ik) = non_empty_env("SHIPAPP_AI_IMAGE_API_KEY") {
            cfg.image_api_key = Some(ik);
        }
        if let Some(iu) = non_empty_env("SHIPAPP_AI_IMAGE_BASE_URL") {
            cfg.image_base_url = Some(iu);
        }
        if let Some(im) = non_empty_env("SHIPAPP_AI_IMAGE_MODEL") {
            cfg.image_model = im;
        }
        if let Some(combo) = non_empty_env("SHIPAPP_AI_COMBO") {
            cfg.active_combo_model = Some(combo);
            cfg.use_router = true;
        }

        // Standard provider env fallbacks when key is still empty
        if cfg.api_key.is_empty() {
            cfg.api_key = match cfg.provider {
                AiProviderKind::OpenAi | AiProviderKind::OpenAiCompatible => {
                    non_empty_env("OPENAI_API_KEY").unwrap_or_default()
                }
                AiProviderKind::Gemini => non_empty_env("GEMINI_API_KEY")
                    .or_else(|| non_empty_env("GOOGLE_API_KEY"))
                    .unwrap_or_default(),
                AiProviderKind::Claude => non_empty_env("ANTHROPIC_API_KEY").unwrap_or_default(),
                AiProviderKind::Ollama => String::new(),
            };
        }
        if cfg.provider == AiProviderKind::Ollama
            && non_empty_env("SHIPAPP_AI_BASE_URL").is_none()
            && let Some(host) = non_empty_env("OLLAMA_HOST")
        {
            cfg.base_url = host;
        }
        if cfg.image_api_key.is_none()
            && let Some(ip) = cfg.image_provider
            && ip != cfg.provider
        {
            cfg.image_api_key = match ip {
                AiProviderKind::OpenAi | AiProviderKind::OpenAiCompatible => {
                    non_empty_env("OPENAI_API_KEY")
                }
                AiProviderKind::Gemini => {
                    non_empty_env("GEMINI_API_KEY").or_else(|| non_empty_env("GOOGLE_API_KEY"))
                }
                _ => None,
            };
        }
        cfg.normalize();
        cfg
    }

    pub fn effective_image_provider(&self) -> AiProviderKind {
        self.image_provider.unwrap_or(self.provider)
    }

    pub fn effective_image_base_url(&self) -> String {
        if let Some(ref custom) = self.image_base_url
            && !custom.trim().is_empty()
        {
            return custom.trim().trim_end_matches('/').to_string();
        }
        let eff = self.effective_image_provider();
        if eff == self.provider && !self.base_url.trim().is_empty() {
            self.base_url.trim().trim_end_matches('/').to_string()
        } else {
            eff.default_base_url().to_string()
        }
    }

    pub fn effective_image_api_key(&self) -> &str {
        if let Some(ref k) = self.image_api_key
            && !k.trim().is_empty()
        {
            return k.trim();
        }
        if self.effective_image_provider() == self.provider {
            self.api_key.trim()
        } else {
            ""
        }
    }

    pub fn effective_image_model(&self) -> String {
        let m = self.image_model.trim();
        if !m.is_empty() {
            m.to_string()
        } else {
            self.effective_image_provider()
                .default_image_model()
                .to_string()
        }
    }

    pub fn is_ready(&self) -> bool {
        if self.should_use_router() {
            return true;
        }
        !self.provider.requires_api_key() || !self.api_key.trim().is_empty()
    }

    pub fn is_image_ready(&self) -> bool {
        if self.use_router && self.accounts.iter().any(|a| a.enabled && a.is_image_ready()) {
            return true;
        }
        let eff = self.effective_image_provider();
        eff.supports_images()
            && (!eff.requires_api_key() || !self.effective_image_api_key().is_empty())
            && !self.effective_image_model().is_empty()
    }

    pub fn status_json(&self) -> Value {
        let eff_img = self.effective_image_provider();
        json!({
            "configured": self.is_ready(),
            "provider": self.provider.code(),
            "provider_label": self.provider.label(),
            "base_url": self.base_url,
            "model": self.model,
            "has_api_key": !self.api_key.trim().is_empty(),
            "api_key_hint": mask_secret(&self.api_key),
            "image_provider": eff_img.code(),
            "image_model": self.effective_image_model(),
            "image_ready": self.is_image_ready(),
            "router_enabled": self.use_router,
            "active_combo_model": self.active_combo_model,
            "accounts": self.accounts.iter().map(AiAccount::redacted_json).collect::<Vec<_>>(),
            "combo_models": self.combo_models,
            "proxy_pool_count": self.proxy_pool.len(),
            "rotate_proxy_pool": self.rotate_proxy_pool,
            "gateway": self.gateway.redacted_json(),
            "config_path": ai_config_path().map(|p| p.display().to_string()),
        })
    }
}

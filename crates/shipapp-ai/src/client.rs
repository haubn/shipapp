use anyhow::{Context, Result, bail};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde::{Deserialize, Serialize};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use std::fmt;
use std::time::{Duration, Instant};

use crate::config::{AiAccount, AiConfig, AiProviderKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageAspect {
    Square1x1,
    Portrait9x16,
    Landscape16x9,
}

impl ImageAspect {
    pub fn gemini_ratio(self) -> &'static str {
        match self {
            Self::Square1x1 => "1:1",
            Self::Portrait9x16 => "9:16",
            Self::Landscape16x9 => "16:9",
        }
    }

    pub fn openai_size(self, model: &str) -> &'static str {
        let lower = model.to_ascii_lowercase();
        if lower.contains("dall-e-3") {
            match self {
                Self::Square1x1 => "1024x1024",
                Self::Portrait9x16 => "1024x1792",
                Self::Landscape16x9 => "1792x1024",
            }
        } else {
            match self {
                Self::Square1x1 => "1024x1024",
                Self::Portrait9x16 => "1024x1536",
                Self::Landscape16x9 => "1536x1024",
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct GeneratedImage {
    pub bytes: Vec<u8>,
    pub mime_type: String,
    pub revised_prompt: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

impl ChatMessage {
    pub fn system(content: impl Into<String>) -> Self {
        Self {
            role: "system".to_string(),
            content: content.into(),
        }
    }

    pub fn user(content: impl Into<String>) -> Self {
        Self {
            role: "user".to_string(),
            content: content.into(),
        }
    }

    pub fn assistant(content: impl Into<String>) -> Self {
        Self {
            role: "assistant".to_string(),
            content: content.into(),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct ChatOptions {
    pub temperature: Option<f32>,
    pub max_tokens: Option<u32>,
    pub expect_json: bool,
}

/// Typed upstream error so the failover router can inspect HTTP status codes and Retry-After.
#[derive(Debug, Clone)]
pub struct UpstreamError {
    pub status: Option<u16>,
    pub retry_after_secs: Option<u64>,
    pub message: String,
    pub is_network_or_proxy: bool,
}

impl UpstreamError {
    pub fn http(
        provider_label: &str,
        status: reqwest::StatusCode,
        retry_after_secs: Option<u64>,
        body: &str,
    ) -> Self {
        Self {
            status: Some(status.as_u16()),
            retry_after_secs,
            message: format!("{provider_label} API error ({status}): {}", short_error_message(body)),
            is_network_or_proxy: false,
        }
    }

    pub fn network(context: impl Into<String>, err: &reqwest::Error) -> Self {
        Self {
            status: err.status().map(|s| s.as_u16()),
            retry_after_secs: None,
            message: format!("{}: {err}", context.into()),
            is_network_or_proxy: true,
        }
    }
}

impl fmt::Display for UpstreamError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for UpstreamError {}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TokenUsage {
    pub prompt_tokens: u64,
    pub completion_tokens: u64,
    pub total_tokens: u64,
    #[serde(default)]
    pub estimated: bool,
}

impl TokenUsage {
    pub fn estimate(messages: &[ChatMessage], completion: &str) -> Self {
        let prompt_chars: usize = messages.iter().map(|m| m.content.chars().count()).sum();
        let prompt_tokens = (prompt_chars as u64).div_ceil(4);
        let completion_tokens = (completion.chars().count() as u64).div_ceil(4);
        Self {
            prompt_tokens,
            completion_tokens,
            total_tokens: prompt_tokens.saturating_add(completion_tokens),
            estimated: true,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderRateLimitHeaders {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remaining_requests: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit_requests: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remaining_tokens: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit_tokens: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reset_requests: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reset_tokens: Option<String>,
}

impl ProviderRateLimitHeaders {
    pub fn is_empty(&self) -> bool {
        self.remaining_requests.is_none()
            && self.limit_requests.is_none()
            && self.remaining_tokens.is_none()
            && self.limit_tokens.is_none()
            && self.reset_requests.is_none()
            && self.reset_tokens.is_none()
    }
}

pub(crate) struct DirectChatResponse {
    pub content: String,
    pub usage: TokenUsage,
    pub rate_limits: ProviderRateLimitHeaders,
}

pub fn parse_retry_after(headers: &reqwest::header::HeaderMap) -> Option<u64> {
    let val = headers.get("retry-after")?.to_str().ok()?.trim();
    val.parse::<u64>().ok().filter(|&secs| secs > 0)
}

fn header_u64(headers: &reqwest::header::HeaderMap, names: &[&str]) -> Option<u64> {
    for name in names {
        if let Some(raw) = headers.get(*name).and_then(|v| v.to_str().ok())
            && let Ok(val) = raw.trim().parse::<u64>()
        {
            return Some(val);
        }
    }
    None
}

fn header_string(headers: &reqwest::header::HeaderMap, names: &[&str]) -> Option<String> {
    for name in names {
        if let Some(raw) = headers.get(*name).and_then(|v| v.to_str().ok()) {
            let trimmed = raw.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
    }
    None
}

pub fn parse_rate_limit_headers(headers: &reqwest::header::HeaderMap) -> ProviderRateLimitHeaders {
    ProviderRateLimitHeaders {
        remaining_requests: header_u64(
            headers,
            &[
                "x-ratelimit-remaining-requests",
                "anthropic-ratelimit-requests-remaining",
            ],
        ),
        limit_requests: header_u64(
            headers,
            &[
                "x-ratelimit-limit-requests",
                "anthropic-ratelimit-requests-limit",
            ],
        ),
        remaining_tokens: header_u64(
            headers,
            &[
                "x-ratelimit-remaining-tokens",
                "anthropic-ratelimit-tokens-remaining",
            ],
        ),
        limit_tokens: header_u64(
            headers,
            &[
                "x-ratelimit-limit-tokens",
                "anthropic-ratelimit-tokens-limit",
            ],
        ),
        reset_requests: header_string(
            headers,
            &[
                "x-ratelimit-reset-requests",
                "anthropic-ratelimit-requests-reset",
            ],
        ),
        reset_tokens: header_string(
            headers,
            &[
                "x-ratelimit-reset-tokens",
                "anthropic-ratelimit-tokens-reset",
            ],
        ),
    }
}

pub(crate) fn build_http_client(proxy_url: Option<&str>) -> Result<reqwest::Client> {
    let mut builder = reqwest::Client::builder()
        .user_agent(concat!("shipapp-ai/", env!("CARGO_PKG_VERSION")))
        .timeout(Duration::from_secs(120));

    if let Some(raw) = proxy_url.map(str::trim).filter(|s| !s.is_empty()) {
        let lower = raw.to_ascii_lowercase();
        if lower.starts_with("socks5://")
            || lower.starts_with("socks5h://")
            || lower.starts_with("socks4://")
            || lower.starts_with("socks4a://")
        {
            bail!(
                "SOCKS proxy URLs are not supported without extra dependencies. Use an HTTP/HTTPS proxy URL (e.g. http://[user:pass@]host:port or https://host:port)."
            );
        }
        let proxy = reqwest::Proxy::all(raw).with_context(|| {
            let masked = crate::config::mask_proxy_url(raw).unwrap_or_else(|| "<invalid>".into());
            format!("Invalid proxy URL: {masked}")
        })?;
        builder = builder.proxy(proxy);
    }

    builder
        .build()
        .context("Failed to initialize HTTP client for AI provider")
}

#[derive(Debug, Clone, Serialize)]
pub struct ProxyCheckResult {
    pub masked_proxy: String,
    pub ok: bool,
    pub status_code: Option<u16>,
    pub latency_ms: u64,
    pub error: Option<String>,
}

/// Checks connectivity through an HTTP/HTTPS proxy without leaking embedded credentials.
pub async fn test_proxy_connectivity(proxy_url: &str, test_url: Option<&str>) -> ProxyCheckResult {
    let trimmed = proxy_url.trim();
    let masked = crate::config::mask_proxy_url(trimmed).unwrap_or_else(|| "<invalid>".to_string());
    if trimmed.is_empty() {
        return ProxyCheckResult {
            masked_proxy: masked,
            ok: false,
            status_code: None,
            latency_ms: 0,
            error: Some("Proxy URL is empty".to_string()),
        };
    }
    let client = match build_http_client(Some(trimmed)) {
        Ok(c) => c,
        Err(err) => {
            return ProxyCheckResult {
                masked_proxy: masked,
                ok: false,
                status_code: None,
                latency_ms: 0,
                error: Some(err.to_string()),
            };
        }
    };
    let target = test_url
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("https://clients3.google.com/generate_204");
    let started = Instant::now();
    match client
        .get(target)
        .timeout(Duration::from_secs(10))
        .send()
        .await
    {
        Ok(resp) => {
            let status = resp.status().as_u16();
            let latency_ms = started.elapsed().as_millis() as u64;
            if status == 407 {
                ProxyCheckResult {
                    masked_proxy: masked,
                    ok: false,
                    status_code: Some(status),
                    latency_ms,
                    error: Some("Proxy authentication required (407)".to_string()),
                }
            } else if status >= 500 {
                ProxyCheckResult {
                    masked_proxy: masked,
                    ok: false,
                    status_code: Some(status),
                    latency_ms,
                    error: Some(format!("Target returned HTTP {status}")),
                }
            } else {
                ProxyCheckResult {
                    masked_proxy: masked,
                    ok: true,
                    status_code: Some(status),
                    latency_ms,
                    error: None,
                }
            }
        }
        Err(err) => {
            let latency_ms = started.elapsed().as_millis() as u64;
            let raw_err = err.to_string();
            let safe_err = if let Ok(parsed) = url::Url::parse(trimmed)
                && let Some(pw) = parsed.password()
                && !pw.is_empty()
            {
                raw_err.replace(pw, "***")
            } else {
                raw_err
            };
            ProxyCheckResult {
                masked_proxy: masked,
                ok: false,
                status_code: err.status().map(|s| s.as_u16()),
                latency_ms,
                error: Some(safe_err),
            }
        }
    }
}

#[derive(Clone)]
pub struct AiClient {
    http: reqwest::Client,
    config: AiConfig,
    allow_routing: bool,
}

impl AiClient {
    pub fn new(mut config: AiConfig) -> Self {
        config.normalize();
        let http = build_http_client(None).unwrap_or_else(|_| reqwest::Client::new());
        Self {
            http,
            config,
            allow_routing: true,
        }
    }

    /// Builds a direct (non-routed) client pinned to a single account and optional proxy override.
    pub fn from_account(
        account: &AiAccount,
        model_override: Option<&str>,
        proxy_override: Option<&str>,
        temperature: f32,
    ) -> Result<Self> {
        let eff_proxy = proxy_override
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .or_else(|| account.proxy_url.as_deref().map(str::trim).filter(|s| !s.is_empty()));
        let http = build_http_client(eff_proxy)?;
        Ok(Self::from_account_with_http(
            account,
            model_override,
            http,
            temperature,
        ))
    }

    pub(crate) fn from_account_with_http(
        account: &AiAccount,
        model_override: Option<&str>,
        http: reqwest::Client,
        temperature: f32,
    ) -> Self {
        let mut cfg = AiConfig::for_provider(account.provider);
        cfg.api_key = account.api_key.trim().to_string();
        cfg.base_url = if account.base_url.trim().is_empty() {
            account.provider.default_base_url().to_string()
        } else {
            account.base_url.trim().trim_end_matches('/').to_string()
        };
        cfg.model = model_override
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| {
                if account.model.trim().is_empty() {
                    account.provider.default_model()
                } else {
                    account.model.trim()
                }
            })
            .to_string();
        cfg.image_provider = Some(account.provider);
        cfg.image_api_key = if cfg.api_key.is_empty() {
            None
        } else {
            Some(cfg.api_key.clone())
        };
        cfg.image_base_url = Some(cfg.base_url.clone());
        cfg.image_model = account.image_model.trim().to_string();
        cfg.temperature = temperature.clamp(0.0, 2.0);
        cfg.use_router = false;

        Self {
            http,
            config: cfg,
            allow_routing: false,
        }
    }

    pub fn config(&self) -> &AiConfig {
        &self.config
    }

    fn ensure_text_key(&self) -> Result<()> {
        if self.config.provider.requires_api_key() && self.config.api_key.trim().is_empty() {
            bail!(
                "{} API key is not configured. Open AI Studio settings or set SHIPAPP_AI_API_KEY.",
                self.config.provider.label()
            );
        }
        Ok(())
    }

    pub async fn chat(&self, system: &str, user: &str, expect_json: bool) -> Result<String> {
        let messages = [ChatMessage::system(system), ChatMessage::user(user)];
        let opts = ChatOptions {
            temperature: Some(self.config.temperature),
            max_tokens: None,
            expect_json,
        };
        self.chat_messages(&messages, &opts).await
    }

    pub async fn chat_messages(
        &self,
        messages: &[ChatMessage],
        opts: &ChatOptions,
    ) -> Result<String> {
        if self.allow_routing && self.config.should_use_router() {
            let res = crate::router::global_router()
                .chat_with_config(
                    &self.config,
                    self.config.active_combo_model.as_deref(),
                    messages,
                    opts,
                )
                .await?;
            return Ok(res.content);
        }
        self.chat_messages_direct(messages, opts).await
    }

    pub(crate) async fn chat_messages_direct(
        &self,
        messages: &[ChatMessage],
        opts: &ChatOptions,
    ) -> Result<String> {
        Ok(self.chat_messages_direct_with_usage(messages, opts).await?.content)
    }

    pub(crate) async fn chat_messages_direct_with_usage(
        &self,
        messages: &[ChatMessage],
        opts: &ChatOptions,
    ) -> Result<DirectChatResponse> {
        self.ensure_text_key()?;
        match self.config.provider {
            AiProviderKind::OpenAi | AiProviderKind::OpenAiCompatible => {
                self.chat_openai_messages(messages, opts).await
            }
            AiProviderKind::Gemini => self.chat_gemini_messages(messages, opts).await,
            AiProviderKind::Claude => self.chat_claude_messages(messages, opts).await,
            AiProviderKind::Ollama => self.chat_ollama_messages(messages, opts).await,
        }
    }

    pub async fn chat_json<T: DeserializeOwned>(&self, system: &str, user: &str) -> Result<T> {
        let raw = self.chat(system, user, true).await?;
        let extracted = extract_json_payload(&raw)?;
        serde_json::from_str::<T>(&extracted).with_context(|| {
            let preview: String = extracted.chars().take(400).collect();
            format!("Failed to parse AI JSON output: {preview}")
        })
    }

    pub async fn test_connection(&self) -> Result<String> {
        let started = Instant::now();
        if self.allow_routing && self.config.should_use_router() {
            let msgs = [
                ChatMessage::system("You are a connectivity check. Reply briefly."),
                ChatMessage::user("Reply with OK."),
            ];
            let opts = ChatOptions {
                temperature: Some(0.2),
                max_tokens: Some(32),
                expect_json: false,
            };
            let res = crate::router::global_router()
                .chat_with_config(
                    &self.config,
                    self.config.active_combo_model.as_deref(),
                    &msgs,
                    &opts,
                )
                .await?;
            let trimmed: String = res.content.trim().chars().take(40).collect();
            let failover_note = if res.failover_attempts > 1 {
                format!(" (after {} attempts)", res.failover_attempts)
            } else {
                String::new()
            };
            return Ok(format!(
                "Router OK via {} [{} / {}] in {} ms{} — \"{}\"",
                res.account_label,
                res.provider.label(),
                res.model_used,
                res.latency_ms,
                failover_note,
                trimmed
            ));
        }

        if self.config.provider == AiProviderKind::Ollama {
            let url = format!("{}/api/tags", self.config.base_url);
            let mut req = self.http.get(&url);
            if !self.config.api_key.is_empty() {
                req = req.bearer_auth(&self.config.api_key);
            }
            let resp = req
                .send()
                .await
                .map_err(|e| UpstreamError::network(format!("Failed to reach Ollama at {url}"), &e))?;
            let status = resp.status();
            let retry_after = parse_retry_after(resp.headers());
            let text = resp.text().await.unwrap_or_default();
            if !status.is_success() {
                return Err(UpstreamError::http("Ollama", status, retry_after, &text).into());
            }
            let ms = started.elapsed().as_millis();
            return Ok(format!(
                "Connected to {} ({}) in {} ms",
                self.config.provider.label(),
                self.config.model,
                ms
            ));
        }
        let reply = self
            .chat(
                "You are a connectivity check. Reply briefly.",
                "Reply with OK.",
                false,
            )
            .await?;
        let ms = started.elapsed().as_millis();
        let trimmed: String = reply.trim().chars().take(40).collect();
        Ok(format!(
            "Connected to {} ({}) in {} ms — \"{}\"",
            self.config.provider.label(),
            self.config.model,
            ms,
            trimmed
        ))
    }

    async fn chat_openai_messages(
        &self,
        messages: &[ChatMessage],
        opts: &ChatOptions,
    ) -> Result<DirectChatResponse> {
        let url = format!("{}/chat/completions", self.config.base_url);
        let temp = opts.temperature.unwrap_or(self.config.temperature);
        let msg_json: Vec<Value> = messages
            .iter()
            .map(|m| {
                let role = if m.role.eq_ignore_ascii_case("developer") {
                    "system"
                } else {
                    m.role.as_str()
                };
                json!({ "role": role, "content": m.content })
            })
            .collect();
        let mut payload = json!({
            "model": self.config.model,
            "temperature": temp,
            "messages": msg_json,
        });
        if let Some(max_tok) = opts.max_tokens {
            payload["max_tokens"] = json!(max_tok);
        }
        if opts.expect_json {
            payload["response_format"] = json!({ "type": "json_object" });
        }

        let (status, retry_after, rate_limits, text) = self.post_openai_chat(&url, &payload).await?;
        // Fallback if an OpenAI-compatible provider rejects response_format.
        let (status, retry_after, rate_limits, text) = if opts.expect_json
            && status.as_u16() == 400
            && text.to_ascii_lowercase().contains("response_format")
        {
            if let Some(obj) = payload.as_object_mut() {
                obj.remove("response_format");
            }
            self.post_openai_chat(&url, &payload).await?
        } else {
            (status, retry_after, rate_limits, text)
        };

        if !status.is_success() {
            return Err(
                UpstreamError::http(self.config.provider.label(), status, retry_after, &text).into(),
            );
        }
        let parsed: Value =
            serde_json::from_str(&text).context("Invalid JSON from OpenAI chat API")?;
        let content = parsed["choices"][0]["message"]["content"]
            .as_str()
            .map(ToString::to_string)
            .ok_or_else(|| anyhow::anyhow!("OpenAI response missing choices[0].message.content"))?;
        let usage = if let Some(u) = parsed.get("usage").filter(|v| v.is_object()) {
            let prompt_tokens = u.get("prompt_tokens").and_then(Value::as_u64).unwrap_or(0);
            let completion_tokens = u
                .get("completion_tokens")
                .and_then(Value::as_u64)
                .unwrap_or(0);
            let total_tokens = u
                .get("total_tokens")
                .and_then(Value::as_u64)
                .unwrap_or_else(|| prompt_tokens.saturating_add(completion_tokens));
            if prompt_tokens == 0 && completion_tokens == 0 && total_tokens == 0 {
                TokenUsage::estimate(messages, &content)
            } else {
                TokenUsage {
                    prompt_tokens,
                    completion_tokens,
                    total_tokens,
                    estimated: false,
                }
            }
        } else {
            TokenUsage::estimate(messages, &content)
        };
        Ok(DirectChatResponse {
            content,
            usage,
            rate_limits,
        })
    }

    async fn post_openai_chat(
        &self,
        url: &str,
        payload: &Value,
    ) -> Result<(reqwest::StatusCode, Option<u64>, ProviderRateLimitHeaders, String)> {
        let mut req = self
            .http
            .post(url)
            .header("Accept", "application/json")
            .json(payload);
        if !self.config.api_key.is_empty() {
            req = req.bearer_auth(&self.config.api_key);
        }
        let resp = req.send().await.map_err(|e| {
            UpstreamError::network(format!("Failed to call {}", self.config.provider.label()), &e)
        })?;
        let status = resp.status();
        let retry_after = parse_retry_after(resp.headers());
        let rate_limits = parse_rate_limit_headers(resp.headers());
        let text = resp.text().await.unwrap_or_default();
        Ok((status, retry_after, rate_limits, text))
    }

    async fn chat_gemini_messages(
        &self,
        messages: &[ChatMessage],
        opts: &ChatOptions,
    ) -> Result<DirectChatResponse> {
        let url = format!(
            "{}/models/{}:generateContent",
            self.config.base_url, self.config.model
        );
        let temp = opts.temperature.unwrap_or(self.config.temperature);
        let mut gen_cfg = json!({
            "temperature": temp,
        });
        if let Some(max_tok) = opts.max_tokens {
            gen_cfg["maxOutputTokens"] = json!(max_tok);
        }
        if opts.expect_json {
            gen_cfg["responseMimeType"] = json!("application/json");
        }

        let mut system_parts: Vec<Value> = Vec::new();
        let mut contents: Vec<Value> = Vec::new();
        for m in messages {
            if m.role.eq_ignore_ascii_case("system") || m.role.eq_ignore_ascii_case("developer") {
                if !m.content.trim().is_empty() {
                    system_parts.push(json!({ "text": m.content }));
                }
            } else {
                let role = if m.role.eq_ignore_ascii_case("assistant")
                    || m.role.eq_ignore_ascii_case("model")
                {
                    "model"
                } else {
                    "user"
                };
                contents.push(json!({
                    "role": role,
                    "parts": [{ "text": m.content }]
                }));
            }
        }
        if contents.is_empty() {
            contents.push(json!({
                "role": "user",
                "parts": [{ "text": "" }]
            }));
        }

        let mut payload = json!({
            "contents": contents,
            "generationConfig": gen_cfg,
        });
        if !system_parts.is_empty() {
            payload["system_instruction"] = json!({ "parts": system_parts });
        }

        let resp = self
            .http
            .post(&url)
            .header("x-goog-api-key", &self.config.api_key)
            .header("Accept", "application/json")
            .json(&payload)
            .send()
            .await
            .map_err(|e| UpstreamError::network("Failed to call Gemini API", &e))?;
        let status = resp.status();
        let retry_after = parse_retry_after(resp.headers());
        let rate_limits = parse_rate_limit_headers(resp.headers());
        let text = resp.text().await.unwrap_or_default();
        if !status.is_success() {
            return Err(UpstreamError::http("Gemini", status, retry_after, &text).into());
        }
        let parsed: Value =
            serde_json::from_str(&text).context("Invalid JSON from Gemini API")?;
        let parts = parsed["candidates"][0]["content"]["parts"]
            .as_array()
            .ok_or_else(|| anyhow::anyhow!("Gemini response missing candidates[0].content.parts"))?;
        let mut out = String::new();
        for part in parts {
            if let Some(t) = part.get("text").and_then(Value::as_str) {
                out.push_str(t);
            }
        }
        if out.is_empty() {
            bail!("Gemini response contained no text output");
        }
        let usage = if let Some(u) = parsed.get("usageMetadata").filter(|v| v.is_object()) {
            let prompt_tokens = u.get("promptTokenCount").and_then(Value::as_u64).unwrap_or(0);
            let completion_tokens = u
                .get("candidatesTokenCount")
                .and_then(Value::as_u64)
                .unwrap_or(0);
            let total_tokens = u
                .get("totalTokenCount")
                .and_then(Value::as_u64)
                .unwrap_or_else(|| prompt_tokens.saturating_add(completion_tokens));
            if prompt_tokens == 0 && completion_tokens == 0 && total_tokens == 0 {
                TokenUsage::estimate(messages, &out)
            } else {
                TokenUsage {
                    prompt_tokens,
                    completion_tokens,
                    total_tokens,
                    estimated: false,
                }
            }
        } else {
            TokenUsage::estimate(messages, &out)
        };
        Ok(DirectChatResponse {
            content: out,
            usage,
            rate_limits,
        })
    }

    async fn chat_claude_messages(
        &self,
        messages: &[ChatMessage],
        opts: &ChatOptions,
    ) -> Result<DirectChatResponse> {
        let url = format!("{}/messages", self.config.base_url);
        let temp = opts.temperature.unwrap_or(self.config.temperature);
        let mut system_blocks: Vec<&str> = Vec::new();
        let mut conv: Vec<Value> = Vec::new();
        for m in messages {
            if m.role.eq_ignore_ascii_case("system") || m.role.eq_ignore_ascii_case("developer") {
                if !m.content.trim().is_empty() {
                    system_blocks.push(m.content.as_str());
                }
            } else {
                let role = if m.role.eq_ignore_ascii_case("assistant") {
                    "assistant"
                } else {
                    "user"
                };
                conv.push(json!({ "role": role, "content": m.content }));
            }
        }
        if conv.is_empty() {
            conv.push(json!({ "role": "user", "content": "" }));
        }
        let mut payload = json!({
            "model": self.config.model,
            "max_tokens": opts.max_tokens.unwrap_or(4096),
            "temperature": temp,
            "messages": conv,
        });
        if !system_blocks.is_empty() {
            payload["system"] = json!(system_blocks.join("\n\n"));
        }

        let resp = self
            .http
            .post(&url)
            .header("x-api-key", &self.config.api_key)
            .header("anthropic-version", "2023-06-01")
            .header("Accept", "application/json")
            .json(&payload)
            .send()
            .await
            .map_err(|e| UpstreamError::network("Failed to call Anthropic Claude API", &e))?;
        let status = resp.status();
        let retry_after = parse_retry_after(resp.headers());
        let rate_limits = parse_rate_limit_headers(resp.headers());
        let text = resp.text().await.unwrap_or_default();
        if !status.is_success() {
            return Err(UpstreamError::http("Claude", status, retry_after, &text).into());
        }
        let parsed: Value =
            serde_json::from_str(&text).context("Invalid JSON from Claude API")?;
        let content = parsed["content"]
            .as_array()
            .ok_or_else(|| anyhow::anyhow!("Claude response missing content array"))?;
        let mut out = String::new();
        for block in content {
            if block.get("type").and_then(Value::as_str) == Some("text")
                && let Some(t) = block.get("text").and_then(Value::as_str)
            {
                out.push_str(t);
            }
        }
        if out.is_empty() {
            bail!("Claude response contained no text output");
        }
        let usage = if let Some(u) = parsed.get("usage").filter(|v| v.is_object()) {
            let prompt_tokens = u.get("input_tokens").and_then(Value::as_u64).unwrap_or(0);
            let completion_tokens = u.get("output_tokens").and_then(Value::as_u64).unwrap_or(0);
            let total_tokens = prompt_tokens.saturating_add(completion_tokens);
            if total_tokens == 0 {
                TokenUsage::estimate(messages, &out)
            } else {
                TokenUsage {
                    prompt_tokens,
                    completion_tokens,
                    total_tokens,
                    estimated: false,
                }
            }
        } else {
            TokenUsage::estimate(messages, &out)
        };
        Ok(DirectChatResponse {
            content: out,
            usage,
            rate_limits,
        })
    }

    async fn chat_ollama_messages(
        &self,
        messages: &[ChatMessage],
        opts: &ChatOptions,
    ) -> Result<DirectChatResponse> {
        let url = format!("{}/api/chat", self.config.base_url);
        let temp = opts.temperature.unwrap_or(self.config.temperature);
        let mut options = json!({ "temperature": temp });
        if let Some(max_tok) = opts.max_tokens {
            options["num_predict"] = json!(max_tok);
        }
        let msg_json: Vec<Value> = messages
            .iter()
            .map(|m| {
                let role = if m.role.eq_ignore_ascii_case("developer") {
                    "system"
                } else {
                    m.role.as_str()
                };
                json!({ "role": role, "content": m.content })
            })
            .collect();
        let mut payload = json!({
            "model": self.config.model,
            "stream": false,
            "options": options,
            "messages": msg_json,
        });
        if opts.expect_json {
            payload["format"] = json!("json");
        }
        let mut req = self
            .http
            .post(&url)
            .header("Accept", "application/json")
            .json(&payload);
        if !self.config.api_key.is_empty() {
            req = req.bearer_auth(&self.config.api_key);
        }
        let resp = req
            .send()
            .await
            .map_err(|e| UpstreamError::network("Failed to call Ollama API", &e))?;
        let status = resp.status();
        let retry_after = parse_retry_after(resp.headers());
        let rate_limits = parse_rate_limit_headers(resp.headers());
        let text = resp.text().await.unwrap_or_default();
        if !status.is_success() {
            return Err(UpstreamError::http("Ollama", status, retry_after, &text).into());
        }
        let parsed: Value =
            serde_json::from_str(&text).context("Invalid JSON from Ollama API")?;
        let content = parsed["message"]["content"]
            .as_str()
            .map(ToString::to_string)
            .ok_or_else(|| anyhow::anyhow!("Ollama response missing message.content"))?;
        let prompt_tokens = parsed
            .get("prompt_eval_count")
            .and_then(Value::as_u64)
            .unwrap_or(0);
        let completion_tokens = parsed
            .get("eval_count")
            .and_then(Value::as_u64)
            .unwrap_or(0);
        let usage = if prompt_tokens == 0 && completion_tokens == 0 {
            TokenUsage::estimate(messages, &content)
        } else {
            TokenUsage {
                prompt_tokens,
                completion_tokens,
                total_tokens: prompt_tokens.saturating_add(completion_tokens),
                estimated: false,
            }
        };
        Ok(DirectChatResponse {
            content,
            usage,
            rate_limits,
        })
    }

    pub async fn generate_image(
        &self,
        prompt: &str,
        aspect: ImageAspect,
    ) -> Result<GeneratedImage> {
        if self.allow_routing
            && self.config.use_router
            && self
                .config
                .accounts
                .iter()
                .any(|a| a.enabled && a.is_image_ready())
        {
            let res = crate::router::global_router()
                .generate_image_with_config(
                    &self.config,
                    self.config.active_combo_model.as_deref(),
                    prompt,
                    aspect,
                )
                .await?;
            return Ok(res.image);
        }
        self.generate_image_direct(prompt, aspect).await
    }

    pub(crate) async fn generate_image_direct(
        &self,
        prompt: &str,
        aspect: ImageAspect,
    ) -> Result<GeneratedImage> {
        let provider = self.config.effective_image_provider();
        let key = self.config.effective_image_api_key();
        let base_url = self.config.effective_image_base_url();
        let model = self.config.effective_image_model();

        if !provider.supports_images() {
            bail!(
                "{} does not provide an image generation endpoint. Select OpenAI or Gemini as Image Provider in AI Studio settings (or set SHIPAPP_AI_IMAGE_PROVIDER).",
                provider.label()
            );
        }
        if provider.requires_api_key() && key.is_empty() {
            bail!(
                "Image API key is not configured for {}. Set an API key or SHIPAPP_AI_IMAGE_API_KEY.",
                provider.label()
            );
        }
        if model.is_empty() {
            bail!(
                "Image model is empty for {}. Set SHIPAPP_AI_IMAGE_MODEL.",
                provider.label()
            );
        }

        match provider {
            AiProviderKind::OpenAi | AiProviderKind::OpenAiCompatible => {
                self.generate_image_openai(&base_url, key, &model, prompt, aspect)
                    .await
            }
            AiProviderKind::Gemini => {
                self.generate_image_gemini(&base_url, key, &model, prompt, aspect)
                    .await
            }
            AiProviderKind::Claude | AiProviderKind::Ollama => unreachable!(),
        }
    }

    async fn generate_image_openai(
        &self,
        base_url: &str,
        api_key: &str,
        model: &str,
        prompt: &str,
        aspect: ImageAspect,
    ) -> Result<GeneratedImage> {
        let url = format!("{base_url}/images/generations");
        let size = aspect.openai_size(model);
        let mut payload = json!({
            "model": model,
            "prompt": prompt,
            "n": 1,
            "size": size,
        });
        if model.to_ascii_lowercase().contains("dall-e-3") {
            payload["response_format"] = json!("b64_json");
        }
        let mut req = self
            .http
            .post(&url)
            .header("Accept", "application/json")
            .json(&payload);
        if !api_key.is_empty() {
            req = req.bearer_auth(api_key);
        }
        let resp = req
            .send()
            .await
            .map_err(|e| UpstreamError::network("Failed to call OpenAI Images API", &e))?;
        let status = resp.status();
        let retry_after = parse_retry_after(resp.headers());
        let text = resp.text().await.unwrap_or_default();
        if !status.is_success() {
            return Err(UpstreamError::http("OpenAI Images", status, retry_after, &text).into());
        }
        let parsed: Value =
            serde_json::from_str(&text).context("Invalid JSON from OpenAI Images API")?;
        let item = &parsed["data"][0];
        let revised_prompt = item
            .get("revised_prompt")
            .and_then(Value::as_str)
            .map(ToString::to_string);
        if let Some(b64) = item.get("b64_json").and_then(Value::as_str) {
            let bytes = STANDARD
                .decode(b64)
                .context("Failed to decode base64 image from OpenAI Images API")?;
            return Ok(GeneratedImage {
                bytes,
                mime_type: "image/png".to_string(),
                revised_prompt,
            });
        }
        if let Some(img_url) = item.get("url").and_then(Value::as_str) {
            let dl = self
                .http
                .get(img_url)
                .send()
                .await
                .map_err(|e| UpstreamError::network("Failed to download generated image URL", &e))?;
            if !dl.status().is_success() {
                bail!("Generated image URL returned HTTP {}", dl.status());
            }
            let mime = dl
                .headers()
                .get("content-type")
                .and_then(|v| v.to_str().ok())
                .unwrap_or("image/png")
                .to_string();
            let bytes = dl.bytes().await?.to_vec();
            return Ok(GeneratedImage {
                bytes,
                mime_type: mime,
                revised_prompt,
            });
        }
        bail!("OpenAI Images response contained neither b64_json nor url")
    }

    async fn generate_image_gemini(
        &self,
        base_url: &str,
        api_key: &str,
        model: &str,
        prompt: &str,
        aspect: ImageAspect,
    ) -> Result<GeneratedImage> {
        if model.to_ascii_lowercase().starts_with("imagen") {
            let url = format!("{base_url}/models/{model}:predict");
            let payload = json!({
                "instances": [{ "prompt": prompt }],
                "parameters": {
                    "sampleCount": 1,
                    "aspectRatio": aspect.gemini_ratio(),
                }
            });
            let resp = self
                .http
                .post(&url)
                .header("x-goog-api-key", api_key)
                .header("Accept", "application/json")
                .json(&payload)
                .send()
                .await
                .map_err(|e| UpstreamError::network("Failed to call Gemini Imagen API", &e))?;
            let status = resp.status();
            let retry_after = parse_retry_after(resp.headers());
            let text = resp.text().await.unwrap_or_default();
            if !status.is_success() {
                return Err(UpstreamError::http("Gemini Imagen", status, retry_after, &text).into());
            }
            let parsed: Value =
                serde_json::from_str(&text).context("Invalid JSON from Gemini Imagen API")?;
            let pred = &parsed["predictions"][0];
            let b64 = pred
                .get("bytesBase64Encoded")
                .and_then(Value::as_str)
                .ok_or_else(|| {
                    anyhow::anyhow!("Gemini Imagen response missing predictions[0].bytesBase64Encoded")
                })?;
            let mime = pred
                .get("mimeType")
                .and_then(Value::as_str)
                .unwrap_or("image/png")
                .to_string();
            let bytes = STANDARD
                .decode(b64)
                .context("Failed to decode base64 image from Gemini Imagen")?;
            return Ok(GeneratedImage {
                bytes,
                mime_type: mime,
                revised_prompt: None,
            });
        }

        // Gemini native image generation (e.g. gemini-2.5-flash-image)
        let url = format!("{base_url}/models/{model}:generateContent");
        let payload = json!({
            "contents": [{
                "parts": [{ "text": prompt }]
            }],
            "generationConfig": {
                "responseModalities": ["IMAGE"]
            }
        });
        let resp = self
            .http
            .post(&url)
            .header("x-goog-api-key", api_key)
            .header("Accept", "application/json")
            .json(&payload)
            .send()
            .await
            .map_err(|e| {
                UpstreamError::network("Failed to call Gemini image generation API", &e)
            })?;
        let status = resp.status();
        let retry_after = parse_retry_after(resp.headers());
        let text = resp.text().await.unwrap_or_default();
        if !status.is_success() {
            return Err(
                UpstreamError::http("Gemini image generation", status, retry_after, &text).into(),
            );
        }
        let parsed: Value =
            serde_json::from_str(&text).context("Invalid JSON from Gemini image API")?;
        let parts = parsed["candidates"][0]["content"]["parts"]
            .as_array()
            .ok_or_else(|| anyhow::anyhow!("Gemini image response missing content parts"))?;
        for part in parts {
            let inline = part.get("inlineData").or_else(|| part.get("inline_data"));
            if let Some(obj) = inline
                && let Some(b64) = obj.get("data").and_then(Value::as_str)
            {
                let mime = obj
                    .get("mimeType")
                    .or_else(|| obj.get("mime_type"))
                    .and_then(Value::as_str)
                    .unwrap_or("image/png")
                    .to_string();
                let bytes = STANDARD
                    .decode(b64)
                    .context("Failed to decode inlineData image from Gemini")?;
                return Ok(GeneratedImage {
                    bytes,
                    mime_type: mime,
                    revised_prompt: None,
                });
            }
        }
        bail!("Gemini image response contained no inlineData image")
    }
}

/// Strips markdown code fences and extracts the outermost JSON object or array.
pub fn extract_json_payload(raw: &str) -> Result<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        bail!("AI returned an empty response when JSON was expected");
    }
    let unfenced = if let Some(rest) = trimmed.strip_prefix("```") {
        let after_lang = rest
            .split_once('\n')
            .map(|(_, body)| body)
            .unwrap_or(rest);
        if let Some(end) = after_lang.rfind("```") {
            after_lang[..end].trim()
        } else {
            after_lang.trim()
        }
    } else {
        trimmed
    };

    if (unfenced.starts_with('{') && unfenced.ends_with('}'))
        || (unfenced.starts_with('[') && unfenced.ends_with(']'))
    {
        return Ok(unfenced.to_string());
    }

    let first_obj = unfenced.find('{');
    let first_arr = unfenced.find('[');
    let start = match (first_obj, first_arr) {
        (Some(o), Some(a)) => o.min(a),
        (Some(o), None) => o,
        (None, Some(a)) => a,
        (None, None) => {
            bail!(
                "AI response did not contain JSON: {}",
                short_body(unfenced)
            )
        }
    };
    let close_ch = if unfenced.as_bytes()[start] == b'{' {
        '}'
    } else {
        ']'
    };
    let end = unfenced
        .rfind(close_ch)
        .ok_or_else(|| anyhow::anyhow!("AI response had unclosed JSON delimiter"))?;
    if end < start {
        bail!("AI response JSON delimiters were out of order");
    }
    Ok(unfenced[start..=end].to_string())
}

fn short_body(text: &str) -> String {
    text.trim().chars().take(400).collect()
}

fn short_error_message(text: &str) -> String {
    if let Ok(v) = serde_json::from_str::<Value>(text) {
        if let Some(msg) = v["error"]["message"].as_str() {
            return msg.to_string();
        }
        if let Some(msg) = v["error"].as_str() {
            return msg.to_string();
        }
        if let Some(msg) = v["message"].as_str() {
            return msg.to_string();
        }
    }
    short_body(text)
}

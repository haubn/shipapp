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
            "openai_compatible" | "compatible" | "custom" => Some(Self::OpenAiCompatible),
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
            Self::Ollama => "http://localhost:11434",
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

fn default_temperature() -> f32 {
    0.7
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
        }
    }
}

impl fmt::Debug for AiConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AiConfig")
            .field("provider", &self.provider)
            .field("api_key", &if self.api_key.is_empty() { "<empty>" } else { "<redacted>" })
            .field("base_url", &self.base_url)
            .field("model", &self.model)
            .field("image_provider", &self.image_provider)
            .field(
                "image_api_key",
                &self.image_api_key.as_ref().filter(|s| !s.is_empty()).map(|_| "<redacted>"),
            )
            .field("image_base_url", &self.image_base_url)
            .field("image_model", &self.image_model)
            .field("temperature", &self.temperature)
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
    non_empty_env("HOME").map(|h| PathBuf::from(h).join(".config").join("shipapp").join("ai_config.json"))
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
    let path = ai_config_path()
        .context("Could not determine OS config directory for ai_config.json")?;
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
        }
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
        !self.provider.requires_api_key() || !self.api_key.trim().is_empty()
    }

    pub fn is_image_ready(&self) -> bool {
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
            "config_path": ai_config_path().map(|p| p.display().to_string()),
        })
    }
}

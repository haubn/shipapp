use anyhow::{Context, Result};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::fmt;
use std::fs;
use std::path::PathBuf;

pub const DEFAULT_GOOGLE_PLAY_API_BASE_URL: &str = "https://androidpublisher.googleapis.com";
pub const DEFAULT_GOOGLE_OAUTH_TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
pub const DEFAULT_APPLE_ASC_API_BASE_URL: &str = "https://api.appstoreconnect.apple.com";

#[derive(Clone, Default)]
pub struct StoreConfig {
    pub google_play: GooglePlayConfig,
    pub app_store: AppStoreConnectConfig,
    pub ai: shipapp_ai::AiConfig,
}

impl fmt::Debug for StoreConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StoreConfig")
            .field("google_play", &self.google_play)
            .field("app_store", &self.app_store)
            .field("ai", &self.ai)
            .finish()
    }
}

#[derive(Clone)]
pub struct GooglePlayConfig {
    pub service_account_path: Option<PathBuf>,
    pub service_account_json: Option<String>,
    pub access_token: Option<String>,
    pub default_package_name: Option<String>,
    pub api_base_url: String,
    pub token_url_override: Option<String>,
}

impl Default for GooglePlayConfig {
    fn default() -> Self {
        Self {
            service_account_path: None,
            service_account_json: None,
            access_token: None,
            default_package_name: None,
            api_base_url: DEFAULT_GOOGLE_PLAY_API_BASE_URL.to_string(),
            token_url_override: None,
        }
    }
}

impl fmt::Debug for GooglePlayConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GooglePlayConfig")
            .field("service_account_path", &self.service_account_path)
            .field(
                "service_account_json",
                &self.service_account_json.as_ref().map(|_| "<redacted>"),
            )
            .field(
                "access_token",
                &self.access_token.as_ref().map(|_| "<redacted>"),
            )
            .field("default_package_name", &self.default_package_name)
            .field("api_base_url", &self.api_base_url)
            .field("token_url_override", &self.token_url_override)
            .finish()
    }
}

#[derive(Clone)]
pub struct AppStoreConnectConfig {
    pub issuer_id: Option<String>,
    pub key_id: Option<String>,
    pub private_key_path: Option<PathBuf>,
    pub private_key_pem: Option<String>,
    pub scopes: Vec<String>,
    pub default_app_id: Option<String>,
    pub api_base_url: String,
}

impl Default for AppStoreConnectConfig {
    fn default() -> Self {
        Self {
            issuer_id: None,
            key_id: None,
            private_key_path: None,
            private_key_pem: None,
            scopes: Vec::new(),
            default_app_id: None,
            api_base_url: DEFAULT_APPLE_ASC_API_BASE_URL.to_string(),
        }
    }
}

impl fmt::Debug for AppStoreConnectConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AppStoreConnectConfig")
            .field(
                "issuer_id",
                &self.issuer_id.as_deref().map(mask_identifier),
            )
            .field("key_id", &self.key_id)
            .field("private_key_path", &self.private_key_path)
            .field(
                "private_key_pem",
                &self.private_key_pem.as_ref().map(|_| "<redacted>"),
            )
            .field("scopes", &self.scopes)
            .field("default_app_id", &self.default_app_id)
            .field("api_base_url", &self.api_base_url)
            .finish()
    }
}

#[derive(Clone, Deserialize, Serialize)]
pub struct GoogleServiceAccount {
    pub client_email: String,
    pub private_key: String,
    #[serde(default)]
    pub token_uri: Option<String>,
    #[serde(default)]
    pub project_id: Option<String>,
}

impl fmt::Debug for GoogleServiceAccount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GoogleServiceAccount")
            .field("client_email", &self.client_email)
            .field("private_key", &"<redacted>")
            .field("token_uri", &self.token_uri)
            .field("project_id", &self.project_id)
            .finish()
    }
}

fn non_empty_env(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

fn strip_trailing_slash(url: String) -> String {
    url.trim_end_matches('/').to_string()
}

pub fn mask_identifier(value: &str) -> String {
    let chars: Vec<char> = value.chars().collect();
    if chars.len() <= 8 {
        return "****".to_string();
    }
    let head: String = chars[..4].iter().collect();
    let tail: String = chars[chars.len() - 4..].iter().collect();
    format!("{head}…{tail}")
}

impl StoreConfig {
    pub fn from_env() -> Self {
        let gp_sa_path = non_empty_env("GOOGLE_PLAY_SERVICE_ACCOUNT_PATH")
            .or_else(|| non_empty_env("GOOGLE_APPLICATION_CREDENTIALS"))
            .map(PathBuf::from);
        let gp_sa_json = non_empty_env("GOOGLE_PLAY_SERVICE_ACCOUNT_JSON");
        let gp_access_token = non_empty_env("GOOGLE_PLAY_ACCESS_TOKEN");
        let gp_pkg = non_empty_env("GOOGLE_PLAY_PACKAGE_NAME");
        let gp_base = non_empty_env("GOOGLE_PLAY_API_BASE_URL")
            .map(strip_trailing_slash)
            .unwrap_or_else(|| DEFAULT_GOOGLE_PLAY_API_BASE_URL.to_string());
        let gp_token_override = non_empty_env("GOOGLE_OAUTH_TOKEN_URL");

        let asc_issuer = non_empty_env("APPLE_ASC_ISSUER_ID");
        let asc_key_id = non_empty_env("APPLE_ASC_KEY_ID");
        let asc_key_path = non_empty_env("APPLE_ASC_PRIVATE_KEY_PATH").map(PathBuf::from);
        let asc_key_pem = non_empty_env("APPLE_ASC_PRIVATE_KEY");
        let asc_scopes = non_empty_env("APPLE_ASC_SCOPE")
            .map(|raw| {
                raw.split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let asc_app_id = non_empty_env("APPLE_ASC_APP_ID");
        let asc_base = non_empty_env("APPLE_ASC_API_BASE_URL")
            .map(strip_trailing_slash)
            .unwrap_or_else(|| DEFAULT_APPLE_ASC_API_BASE_URL.to_string());

        Self {
            google_play: GooglePlayConfig {
                service_account_path: gp_sa_path,
                service_account_json: gp_sa_json,
                access_token: gp_access_token,
                default_package_name: gp_pkg,
                api_base_url: gp_base,
                token_url_override: gp_token_override,
            },
            app_store: AppStoreConnectConfig {
                issuer_id: asc_issuer,
                key_id: asc_key_id,
                private_key_path: asc_key_path,
                private_key_pem: asc_key_pem,
                scopes: asc_scopes,
                default_app_id: asc_app_id,
                api_base_url: asc_base,
            },
            ai: shipapp_ai::AiConfig::load(),
        }
    }

    pub fn auth_status_json(&self) -> Value {
        let gp_status = self.google_play.status_json();
        let asc_status = self.app_store.status_json();
        let ai_status = self.ai.status_json();
        json!({
            "google_play": gp_status,
            "app_store_connect": asc_status,
            "ai": ai_status,
        })
    }
}

impl GooglePlayConfig {
    pub fn load_service_account(&self) -> Result<Option<GoogleServiceAccount>> {
        let raw = if let Some(inline) = &self.service_account_json {
            decode_inline_or_base64_utf8(inline, "GOOGLE_PLAY_SERVICE_ACCOUNT_JSON")?
        } else if let Some(path) = &self.service_account_path {
            fs::read_to_string(path).with_context(|| {
                format!(
                    "Failed to read Google Play service account file at {}",
                    path.display()
                )
            })?
        } else {
            return Ok(None);
        };
        let mut sa: GoogleServiceAccount = serde_json::from_str(&raw)
            .context("Google Play service account JSON is invalid")?;
        sa.private_key = sa.private_key.replace("\\n", "\n");
        if sa.client_email.trim().is_empty() {
            anyhow::bail!("Google Play service account JSON is missing client_email");
        }
        if sa.private_key.trim().is_empty() {
            anyhow::bail!("Google Play service account JSON is missing private_key");
        }
        Ok(Some(sa))
    }

    pub fn status_json(&self) -> Value {
        if self.access_token.is_some() {
            return json!({
                "configured": true,
                "auth_mode": "access_token",
                "key_valid": true,
                "default_package_name": self.default_package_name,
                "api_base_url": self.api_base_url,
            });
        }
        if self.service_account_json.is_some() || self.service_account_path.is_some() {
            let source = if self.service_account_json.is_some() {
                "service_account_json_env"
            } else {
                "service_account_file"
            };
            match self.load_service_account() {
                Ok(Some(sa)) => match crate::auth::validate_google_rsa_key(&sa.private_key) {
                    Ok(()) => json!({
                        "configured": true,
                        "auth_mode": source,
                        "key_valid": true,
                        "client_email": sa.client_email,
                        "project_id": sa.project_id,
                        "default_package_name": self.default_package_name,
                        "api_base_url": self.api_base_url,
                    }),
                    Err(e) => json!({
                        "configured": true,
                        "auth_mode": source,
                        "key_valid": false,
                        "client_email": sa.client_email,
                        "error": e.to_string(),
                        "default_package_name": self.default_package_name,
                        "api_base_url": self.api_base_url,
                    }),
                },
                Ok(None) => json!({
                    "configured": false,
                    "auth_mode": "none",
                    "key_valid": false,
                    "default_package_name": self.default_package_name,
                    "api_base_url": self.api_base_url,
                }),
                Err(e) => json!({
                    "configured": true,
                    "auth_mode": source,
                    "key_valid": false,
                    "error": e.to_string(),
                    "default_package_name": self.default_package_name,
                    "api_base_url": self.api_base_url,
                }),
            }
        } else {
            json!({
                "configured": false,
                "auth_mode": "none",
                "key_valid": false,
                "expected_env": [
                    "GOOGLE_PLAY_SERVICE_ACCOUNT_PATH (or GOOGLE_APPLICATION_CREDENTIALS)",
                    "GOOGLE_PLAY_SERVICE_ACCOUNT_JSON",
                    "GOOGLE_PLAY_ACCESS_TOKEN"
                ],
                "default_package_name": self.default_package_name,
                "api_base_url": self.api_base_url,
            })
        }
    }
}

impl AppStoreConnectConfig {
    pub fn load_private_key_pem(&self) -> Result<Option<String>> {
        let raw = if let Some(inline) = &self.private_key_pem {
            let unescaped = inline.replace("\\n", "\n");
            if unescaped.contains("-----BEGIN ") {
                unescaped
            } else {
                decode_inline_or_base64_utf8(inline, "APPLE_ASC_PRIVATE_KEY")?
            }
        } else if let Some(path) = &self.private_key_path {
            fs::read_to_string(path).with_context(|| {
                format!(
                    "Failed to read App Store Connect private key file at {}",
                    path.display()
                )
            })?
        } else {
            return Ok(None);
        };
        Ok(Some(raw.replace("\\n", "\n")))
    }

    pub fn status_json(&self) -> Value {
        let has_issuer = self.issuer_id.is_some();
        let has_key_id = self.key_id.is_some();
        let has_key = self.private_key_pem.is_some() || self.private_key_path.is_some();
        if !has_issuer && !has_key_id && !has_key {
            return json!({
                "configured": false,
                "key_valid": false,
                "expected_env": [
                    "APPLE_ASC_ISSUER_ID",
                    "APPLE_ASC_KEY_ID",
                    "APPLE_ASC_PRIVATE_KEY_PATH (or APPLE_ASC_PRIVATE_KEY)"
                ],
                "default_app_id": self.default_app_id,
                "api_base_url": self.api_base_url,
            });
        }
        let mut missing = Vec::new();
        if !has_issuer {
            missing.push("APPLE_ASC_ISSUER_ID");
        }
        if !has_key_id {
            missing.push("APPLE_ASC_KEY_ID");
        }
        if !has_key {
            missing.push("APPLE_ASC_PRIVATE_KEY_PATH or APPLE_ASC_PRIVATE_KEY");
        }
        if !missing.is_empty() {
            return json!({
                "configured": false,
                "key_valid": false,
                "missing_env": missing,
                "issuer_id_masked": self.issuer_id.as_deref().map(mask_identifier),
                "key_id": self.key_id,
                "default_app_id": self.default_app_id,
                "api_base_url": self.api_base_url,
            });
        }
        let source = if self.private_key_pem.is_some() {
            "inline_private_key_env"
        } else {
            "private_key_file"
        };
        match self.load_private_key_pem() {
            Ok(Some(pem)) => match crate::auth::validate_apple_p256_key(&pem) {
                Ok(()) => json!({
                    "configured": true,
                    "auth_mode": source,
                    "key_valid": true,
                    "issuer_id_masked": self.issuer_id.as_deref().map(mask_identifier),
                    "key_id": self.key_id,
                    "scopes": self.scopes,
                    "default_app_id": self.default_app_id,
                    "api_base_url": self.api_base_url,
                }),
                Err(e) => json!({
                    "configured": true,
                    "auth_mode": source,
                    "key_valid": false,
                    "issuer_id_masked": self.issuer_id.as_deref().map(mask_identifier),
                    "key_id": self.key_id,
                    "error": e.to_string(),
                    "default_app_id": self.default_app_id,
                    "api_base_url": self.api_base_url,
                }),
            },
            Ok(None) => json!({
                "configured": false,
                "key_valid": false,
                "default_app_id": self.default_app_id,
                "api_base_url": self.api_base_url,
            }),
            Err(e) => json!({
                "configured": true,
                "auth_mode": source,
                "key_valid": false,
                "issuer_id_masked": self.issuer_id.as_deref().map(mask_identifier),
                "key_id": self.key_id,
                "error": e.to_string(),
                "default_app_id": self.default_app_id,
                "api_base_url": self.api_base_url,
            }),
        }
    }
}

fn decode_inline_or_base64_utf8(raw: &str, env_name: &str) -> Result<String> {
    let trimmed = raw.trim();
    if trimmed.starts_with('{') {
        return Ok(trimmed.to_string());
    }
    if trimmed.contains("-----BEGIN ") {
        return Ok(trimmed.replace("\\n", "\n"));
    }
    let compact: String = trimmed.chars().filter(|c| !c.is_whitespace()).collect();
    let decoded = STANDARD
        .decode(compact)
        .with_context(|| format!("{env_name} is neither plain JSON/PEM nor valid base64"))?;
    let text = String::from_utf8(decoded)
        .with_context(|| format!("{env_name} decoded base64 is not valid UTF-8"))?;
    if text.trim_start().starts_with('{') {
        Ok(text)
    } else {
        Ok(text.replace("\\n", "\n"))
    }
}

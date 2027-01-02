use anyhow::{Context, Result};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

pub const DEFAULT_GOOGLE_PLAY_API_BASE_URL: &str = "https://androidpublisher.googleapis.com";
pub const DEFAULT_GOOGLE_OAUTH_TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
pub const DEFAULT_APPLE_ASC_API_BASE_URL: &str = "https://api.appstoreconnect.apple.com";

#[derive(Clone, Default)]
pub struct StoreConfig {
    pub google_play: GooglePlayConfig,
    pub app_store: AppStoreConnectConfig,
    pub ai: shipapp_ai::AiConfig,
    pub vault_status: VaultStatusKind,
    pub vault_error: Option<String>,
    pub vault_path: Option<PathBuf>,
    pub credential_scope: String,
}

impl fmt::Debug for StoreConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StoreConfig")
            .field("google_play", &self.google_play)
            .field("app_store", &self.app_store)
            .field("ai", &self.ai)
            .field("vault_status", &self.vault_status)
            .field("vault_error", &self.vault_error)
            .field("vault_path", &self.vault_path)
            .field("credential_scope", &self.credential_scope)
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
    pub vault_passphrase: Option<String>,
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
            vault_passphrase: None,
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
            .field(
                "vault_passphrase",
                &self.vault_passphrase.as_ref().map(|_| "<redacted>"),
            )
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
    pub vault_passphrase: Option<String>,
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
            vault_passphrase: None,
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
            .field(
                "vault_passphrase",
                &self.vault_passphrase.as_ref().map(|_| "<redacted>"),
            )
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

pub fn mcp_config_dir() -> Option<PathBuf> {
    if let Some(custom) = non_empty_env("SHIPAPP_MCP_CONFIG_DIR") {
        return Some(PathBuf::from(custom));
    }
    if let Some(xdg) = non_empty_env("XDG_CONFIG_HOME") {
        return Some(PathBuf::from(xdg).join("shipapp"));
    }
    #[cfg(target_os = "windows")]
    {
        if let Some(appdata) = non_empty_env("APPDATA") {
            return Some(PathBuf::from(appdata).join("shipapp"));
        }
    }
    non_empty_env("HOME").map(|h| PathBuf::from(h).join(".config").join("shipapp"))
}

pub fn mcp_vault_path() -> Option<PathBuf> {
    if let Some(custom) = non_empty_env("SHIPAPP_MCP_VAULT_PATH") {
        return Some(PathBuf::from(custom));
    }
    mcp_config_dir().map(|d| d.join("mcp_vault.enc"))
}

pub fn mcp_plain_config_path() -> Option<PathBuf> {
    mcp_config_dir().map(|d| d.join("mcp_config.json"))
}

pub fn mcp_project_vaults_dir() -> Option<PathBuf> {
    mcp_config_dir().map(|d| d.join("project_vaults"))
}

pub fn project_vault_key_for_path(project_path: &Path) -> String {
    let norm = fs::canonicalize(project_path).unwrap_or_else(|_| project_path.to_path_buf());
    let norm_str = norm.to_string_lossy();
    let digest = ring::digest::digest(&ring::digest::SHA256, norm_str.as_bytes());
    let hash16 = hex::encode(&digest.as_ref()[..8]);

    let raw_name = {
        let stem = project_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("");
        if stem.eq_ignore_ascii_case("project.shipapp") || stem.eq_ignore_ascii_case("project") {
            project_path
                .parent()
                .and_then(|p| p.file_name())
                .and_then(|s| s.to_str())
                .unwrap_or("app")
        } else {
            stem.strip_suffix(".shipapp").unwrap_or(stem)
        }
    };
    let mut slug: String = raw_name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    while slug.contains("--") {
        slug = slug.replace("--", "-");
    }
    let slug = slug.trim_matches(|c| c == '-' || c == '_');
    let slug: String = if slug.is_empty() {
        "app".to_string()
    } else {
        slug.chars().take(24).collect()
    };
    format!("{slug}_{hash16}")
}

pub fn mcp_project_vault_path_in_dir(config_dir: &Path, project_path: &Path) -> PathBuf {
    let key = project_vault_key_for_path(project_path);
    config_dir.join("project_vaults").join(format!("{key}.enc"))
}

pub fn mcp_project_plain_config_path_in_dir(config_dir: &Path, project_path: &Path) -> PathBuf {
    let key = project_vault_key_for_path(project_path);
    config_dir
        .join("project_vaults")
        .join(format!("{key}.json"))
}

pub fn mcp_project_vault_path(project_path: &Path) -> Option<PathBuf> {
    let key = project_vault_key_for_path(project_path);
    mcp_project_vaults_dir().map(|d| d.join(format!("{key}.enc")))
}

pub fn mcp_project_plain_config_path(project_path: &Path) -> Option<PathBuf> {
    let key = project_vault_key_for_path(project_path);
    mcp_project_vaults_dir().map(|d| d.join(format!("{key}.json")))
}

pub fn has_project_encrypted_vault(project_path: &Path) -> bool {
    mcp_project_vault_path(project_path).is_some_and(|p| p.is_file())
}

pub fn has_project_mcp_vault(project_path: &Path) -> bool {
    has_project_encrypted_vault(project_path)
        || mcp_project_plain_config_path(project_path).is_some_and(|p| p.is_file())
}

pub fn resolve_vault_passphrase_from_env() -> Option<String> {
    if let Ok(pass) = std::env::var("SHIPAPP_VAULT_PASSPHRASE")
        && !pass.is_empty()
    {
        return Some(pass);
    }
    if let Some(path) = non_empty_env("SHIPAPP_VAULT_PASSPHRASE_FILE")
        && let Ok(raw) = fs::read_to_string(path)
    {
        let trimmed = raw.trim_end_matches(&['\r', '\n'][..]).to_string();
        if !trimmed.is_empty() {
            return Some(trimmed);
        }
    }
    None
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
pub enum VaultStatusKind {
    #[default]
    None,
    PlainPathsOnly,
    EncryptedLocked,
    EncryptedUnlocked,
    InvalidPassphrase,
}

impl VaultStatusKind {
    pub fn code(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::PlainPathsOnly => "plain_paths_only",
            Self::EncryptedLocked => "encrypted_locked",
            Self::EncryptedUnlocked => "encrypted_unlocked",
            Self::InvalidPassphrase => "invalid_passphrase",
        }
    }
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct McpProfileConfig {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_path: Option<String>,

    #[serde(default)]
    pub google_play_service_account_path: Option<String>,
    #[serde(default)]
    pub google_play_service_account_json: Option<String>,
    #[serde(default)]
    pub google_play_access_token: Option<String>,
    #[serde(default)]
    pub google_play_default_package_name: Option<String>,
    #[serde(default)]
    pub google_play_api_base_url: Option<String>,
    #[serde(default)]
    pub google_play_token_url_override: Option<String>,

    #[serde(default)]
    pub apple_issuer_id: Option<String>,
    #[serde(default)]
    pub apple_key_id: Option<String>,
    #[serde(default)]
    pub apple_private_key_path: Option<String>,
    #[serde(default)]
    pub apple_private_key_pem: Option<String>,
    #[serde(default)]
    pub apple_scopes: Vec<String>,
    #[serde(default)]
    pub apple_default_app_id: Option<String>,
    #[serde(default)]
    pub apple_api_base_url: Option<String>,
}

impl fmt::Debug for McpProfileConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("McpProfileConfig")
            .field("project_label", &self.project_label)
            .field("project_path", &self.project_path)
            .field(
                "google_play_service_account_path",
                &self.google_play_service_account_path,
            )
            .field(
                "google_play_service_account_json",
                &self
                    .google_play_service_account_json
                    .as_ref()
                    .map(|_| "<redacted>"),
            )
            .field(
                "google_play_access_token",
                &self.google_play_access_token.as_ref().map(|_| "<redacted>"),
            )
            .field(
                "google_play_default_package_name",
                &self.google_play_default_package_name,
            )
            .field("google_play_api_base_url", &self.google_play_api_base_url)
            .field(
                "apple_issuer_id",
                &self.apple_issuer_id.as_deref().map(mask_identifier),
            )
            .field("apple_key_id", &self.apple_key_id)
            .field("apple_private_key_path", &self.apple_private_key_path)
            .field(
                "apple_private_key_pem",
                &self.apple_private_key_pem.as_ref().map(|_| "<redacted>"),
            )
            .field("apple_default_app_id", &self.apple_default_app_id)
            .field("apple_api_base_url", &self.apple_api_base_url)
            .finish()
    }
}

impl McpProfileConfig {
    pub fn has_google_play_auth(&self) -> bool {
        self.google_play_service_account_json
            .as_deref()
            .is_some_and(|s| !s.trim().is_empty())
            || self
                .google_play_service_account_path
                .as_deref()
                .is_some_and(|s| !s.trim().is_empty())
            || self
                .google_play_access_token
                .as_deref()
                .is_some_and(|s| !s.trim().is_empty())
    }

    pub fn has_apple_auth(&self) -> bool {
        self.apple_issuer_id
            .as_deref()
            .is_some_and(|s| !s.trim().is_empty())
            || self
                .apple_key_id
                .as_deref()
                .is_some_and(|s| !s.trim().is_empty())
            || self
                .apple_private_key_pem
                .as_deref()
                .is_some_and(|s| !s.trim().is_empty())
            || self
                .apple_private_key_path
                .as_deref()
                .is_some_and(|s| !s.trim().is_empty())
    }

    pub fn has_embedded_secrets(&self) -> bool {
        self.google_play_service_account_json
            .as_deref()
            .is_some_and(|s| !s.trim().is_empty())
            || self
                .google_play_access_token
                .as_deref()
                .is_some_and(|s| !s.trim().is_empty())
            || self
                .apple_private_key_pem
                .as_deref()
                .is_some_and(|s| !s.trim().is_empty())
    }

    pub fn scrub_secrets(&mut self) {
        if let Some(ref mut s) = self.google_play_service_account_json {
            crate::vault::zeroize_string(s);
        }
        self.google_play_service_account_json = None;
        if let Some(ref mut s) = self.google_play_access_token {
            crate::vault::zeroize_string(s);
        }
        self.google_play_access_token = None;
        if let Some(ref mut s) = self.apple_private_key_pem {
            crate::vault::zeroize_string(s);
        }
        self.apple_private_key_pem = None;
    }

    fn strip_empty(&mut self) {
        fn clean_opt(opt: &mut Option<String>) {
            if let Some(v) = opt.as_mut() {
                let t = v.trim();
                if t.is_empty() {
                    *opt = None;
                } else if t.len() != v.len() {
                    *v = t.to_string();
                }
            }
        }
        clean_opt(&mut self.project_label);
        clean_opt(&mut self.project_path);
        clean_opt(&mut self.google_play_service_account_path);
        clean_opt(&mut self.google_play_service_account_json);
        clean_opt(&mut self.google_play_access_token);
        clean_opt(&mut self.google_play_default_package_name);
        clean_opt(&mut self.google_play_api_base_url);
        clean_opt(&mut self.google_play_token_url_override);
        clean_opt(&mut self.apple_issuer_id);
        clean_opt(&mut self.apple_key_id);
        clean_opt(&mut self.apple_private_key_path);
        clean_opt(&mut self.apple_private_key_pem);
        clean_opt(&mut self.apple_default_app_id);
        clean_opt(&mut self.apple_api_base_url);
    }
}

pub struct LoadedMcpProfile {
    pub profile: McpProfileConfig,
    pub status: VaultStatusKind,
    pub vault_path: Option<PathBuf>,
    pub plain_path: Option<PathBuf>,
    pub error: Option<String>,
}

pub fn load_mcp_profile(passphrase: Option<&str>) -> LoadedMcpProfile {
    load_mcp_profile_from_paths(
        mcp_vault_path().as_deref(),
        mcp_plain_config_path().as_deref(),
        passphrase,
    )
}

pub fn load_mcp_profile_from_paths(
    vault_path: Option<&std::path::Path>,
    plain_path: Option<&std::path::Path>,
    passphrase: Option<&str>,
) -> LoadedMcpProfile {
    let vp_owned = vault_path.map(PathBuf::from);
    let pp_owned = plain_path.map(PathBuf::from);

    if let Some(vp) = vault_path
        && vp.is_file()
    {
        let Some(pass) = passphrase.filter(|s| !s.is_empty()) else {
            return LoadedMcpProfile {
                profile: McpProfileConfig::default(),
                status: VaultStatusKind::EncryptedLocked,
                vault_path: vp_owned,
                plain_path: pp_owned,
                error: Some(
                    "Encrypted MCP Vault is locked. Unlock it in ShipApp Studio → MCP or set SHIPAPP_VAULT_PASSPHRASE."
                        .to_string(),
                ),
            };
        };
        let bytes = match fs::read(vp) {
            Ok(b) => b,
            Err(e) => {
                return LoadedMcpProfile {
                    profile: McpProfileConfig::default(),
                    status: VaultStatusKind::InvalidPassphrase,
                    vault_path: vp_owned,
                    plain_path: pp_owned,
                    error: Some(format!("Failed to read vault {}: {e}", vp.display())),
                };
            }
        };
        let mut decrypted = match crate::vault::decrypt_from_json_bytes(&bytes, pass) {
            Ok(d) => d,
            Err(e) => {
                return LoadedMcpProfile {
                    profile: McpProfileConfig::default(),
                    status: VaultStatusKind::InvalidPassphrase,
                    vault_path: vp_owned,
                    plain_path: pp_owned,
                    error: Some(e.to_string()),
                };
            }
        };
        let parsed = serde_json::from_slice::<McpProfileConfig>(&decrypted);
        crate::vault::zeroize_bytes(&mut decrypted);
        return match parsed {
            Ok(mut profile) => {
                profile.strip_empty();
                LoadedMcpProfile {
                    profile,
                    status: VaultStatusKind::EncryptedUnlocked,
                    vault_path: vp_owned,
                    plain_path: pp_owned,
                    error: None,
                }
            }
            Err(e) => LoadedMcpProfile {
                profile: McpProfileConfig::default(),
                status: VaultStatusKind::InvalidPassphrase,
                vault_path: vp_owned,
                plain_path: pp_owned,
                error: Some(format!("Corrupted vault profile JSON: {e}")),
            },
        };
    }

    if let Some(pp) = plain_path
        && pp.is_file()
    {
        match fs::read_to_string(pp)
            .with_context(|| format!("Failed to read MCP config at {}", pp.display()))
            .and_then(|raw| {
                serde_json::from_str::<McpProfileConfig>(&raw)
                    .context("Failed to parse MCP config JSON")
            }) {
            Ok(mut profile) => {
                // Defense-in-depth: never trust embedded secrets inside an unencrypted plain config file.
                profile.scrub_secrets();
                profile.strip_empty();
                return LoadedMcpProfile {
                    profile,
                    status: VaultStatusKind::PlainPathsOnly,
                    vault_path: vp_owned,
                    plain_path: pp_owned,
                    error: None,
                };
            }
            Err(e) => {
                return LoadedMcpProfile {
                    profile: McpProfileConfig::default(),
                    status: VaultStatusKind::None,
                    vault_path: vp_owned,
                    plain_path: pp_owned,
                    error: Some(e.to_string()),
                };
            }
        }
    }

    LoadedMcpProfile {
        profile: McpProfileConfig::default(),
        status: VaultStatusKind::None,
        vault_path: vp_owned,
        plain_path: pp_owned,
        error: None,
    }
}

pub fn save_mcp_profile_encrypted(profile: &McpProfileConfig, passphrase: &str) -> Result<PathBuf> {
    let vp = mcp_vault_path().context("Could not determine MCP vault config path")?;
    let pp = mcp_plain_config_path();
    save_mcp_profile_encrypted_to(&vp, pp.as_deref(), profile, passphrase)?;
    Ok(vp)
}

pub fn save_mcp_profile_encrypted_to(
    vault_path: &std::path::Path,
    plain_path: Option<&std::path::Path>,
    profile: &McpProfileConfig,
    passphrase: &str,
) -> Result<()> {
    let mut cleaned = profile.clone();
    cleaned.strip_empty();
    let mut json_bytes =
        serde_json::to_vec_pretty(&cleaned).context("Failed to serialize MCP profile JSON")?;
    cleaned.scrub_secrets();
    let enc_res = crate::vault::encrypt_to_json_bytes(&json_bytes, passphrase);
    crate::vault::zeroize_bytes(&mut json_bytes);
    let enc_bytes = enc_res?;
    crate::vault::write_secret_file(vault_path, &enc_bytes)?;
    if let Some(pp) = plain_path
        && pp.exists()
    {
        let _ = fs::remove_file(pp);
    }
    Ok(())
}

pub fn save_mcp_profile_plain_paths(profile: &McpProfileConfig) -> Result<PathBuf> {
    let pp = mcp_plain_config_path().context("Could not determine MCP config path")?;
    save_mcp_profile_plain_paths_to(&pp, profile)?;
    Ok(pp)
}

pub fn save_mcp_profile_plain_paths_to(
    plain_path: &std::path::Path,
    profile: &McpProfileConfig,
) -> Result<()> {
    if profile.has_embedded_secrets() {
        anyhow::bail!(
            "Embedded private keys/tokens cannot be saved unencrypted. Enter a Master Passphrase and save to the Encrypted Vault instead."
        );
    }
    let mut cleaned = profile.clone();
    cleaned.strip_empty();
    let json_bytes =
        serde_json::to_vec_pretty(&cleaned).context("Failed to serialize MCP profile JSON")?;
    crate::vault::write_secret_file(plain_path, &json_bytes)
}

pub fn delete_saved_mcp_configs() -> Result<()> {
    if let Some(vp) = mcp_vault_path()
        && vp.exists()
    {
        fs::remove_file(&vp)
            .with_context(|| format!("Failed to delete encrypted vault {}", vp.display()))?;
    }
    if let Some(pp) = mcp_plain_config_path()
        && pp.exists()
    {
        fs::remove_file(&pp)
            .with_context(|| format!("Failed to delete MCP config {}", pp.display()))?;
    }
    Ok(())
}

pub fn load_project_mcp_profile_in_dir(
    config_dir: &Path,
    project_path: &Path,
    passphrase: Option<&str>,
) -> LoadedMcpProfile {
    let vp = mcp_project_vault_path_in_dir(config_dir, project_path);
    let pp = mcp_project_plain_config_path_in_dir(config_dir, project_path);
    load_mcp_profile_from_paths(Some(&vp), Some(&pp), passphrase)
}

pub fn load_project_mcp_profile(project_path: &Path, passphrase: Option<&str>) -> LoadedMcpProfile {
    let vp = mcp_project_vault_path(project_path);
    let pp = mcp_project_plain_config_path(project_path);
    load_mcp_profile_from_paths(vp.as_deref(), pp.as_deref(), passphrase)
}

pub fn save_project_mcp_profile_encrypted_in_dir(
    config_dir: &Path,
    project_path: &Path,
    profile: &McpProfileConfig,
    passphrase: &str,
) -> Result<PathBuf> {
    let vp = mcp_project_vault_path_in_dir(config_dir, project_path);
    let pp = mcp_project_plain_config_path_in_dir(config_dir, project_path);
    save_mcp_profile_encrypted_to(&vp, Some(&pp), profile, passphrase)?;
    Ok(vp)
}

pub fn save_project_mcp_profile_encrypted(
    project_path: &Path,
    profile: &McpProfileConfig,
    passphrase: &str,
) -> Result<PathBuf> {
    let vp = mcp_project_vault_path(project_path)
        .context("Could not determine per-project MCP vault path")?;
    let pp = mcp_project_plain_config_path(project_path);
    save_mcp_profile_encrypted_to(&vp, pp.as_deref(), profile, passphrase)?;
    Ok(vp)
}

pub fn save_project_mcp_profile_plain_paths_in_dir(
    config_dir: &Path,
    project_path: &Path,
    profile: &McpProfileConfig,
) -> Result<PathBuf> {
    let pp = mcp_project_plain_config_path_in_dir(config_dir, project_path);
    save_mcp_profile_plain_paths_to(&pp, profile)?;
    Ok(pp)
}

pub fn save_project_mcp_profile_plain_paths(
    project_path: &Path,
    profile: &McpProfileConfig,
) -> Result<PathBuf> {
    let pp = mcp_project_plain_config_path(project_path)
        .context("Could not determine per-project MCP config path")?;
    save_mcp_profile_plain_paths_to(&pp, profile)?;
    Ok(pp)
}

pub fn delete_project_mcp_configs_in_dir(config_dir: &Path, project_path: &Path) -> Result<()> {
    let vp = mcp_project_vault_path_in_dir(config_dir, project_path);
    if vp.exists() {
        fs::remove_file(&vp).with_context(|| {
            format!("Failed to delete project encrypted vault {}", vp.display())
        })?;
    }
    let pp = mcp_project_plain_config_path_in_dir(config_dir, project_path);
    if pp.exists() {
        fs::remove_file(&pp)
            .with_context(|| format!("Failed to delete project MCP config {}", pp.display()))?;
    }
    Ok(())
}

pub fn delete_project_mcp_configs(project_path: &Path) -> Result<()> {
    if let Some(vp) = mcp_project_vault_path(project_path)
        && vp.exists()
    {
        fs::remove_file(&vp).with_context(|| {
            format!("Failed to delete project encrypted vault {}", vp.display())
        })?;
    }
    if let Some(pp) = mcp_project_plain_config_path(project_path)
        && pp.exists()
    {
        fs::remove_file(&pp)
            .with_context(|| format!("Failed to delete project MCP config {}", pp.display()))?;
    }
    Ok(())
}

fn is_path_encrypted_file(path: Option<&PathBuf>) -> bool {
    let Some(p) = path else {
        return false;
    };
    if !p.is_file() {
        return false;
    }
    let Ok(bytes) = fs::read(p) else {
        return false;
    };
    crate::vault::is_encrypted_envelope_bytes(&bytes)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpClientKind {
    Antigravity,
    Cursor,
    ClaudeDesktop,
    ClaudeCode,
    VsCode,
}

impl McpClientKind {
    pub const ALL: [Self; 5] = [
        Self::Antigravity,
        Self::Cursor,
        Self::ClaudeDesktop,
        Self::ClaudeCode,
        Self::VsCode,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Self::Antigravity => "antigravity",
            Self::Cursor => "cursor",
            Self::ClaudeDesktop => "claude_desktop",
            Self::ClaudeCode => "claude_code",
            Self::VsCode => "vscode",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Antigravity => "Antigravity",
            Self::Cursor => "Cursor",
            Self::ClaudeDesktop => "Claude Desktop",
            Self::ClaudeCode => "Claude Code",
            Self::VsCode => "VS Code",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        match code.trim().to_ascii_lowercase().as_str() {
            "antigravity" => Some(Self::Antigravity),
            "cursor" => Some(Self::Cursor),
            "claude_desktop" | "claude-desktop" | "claude" => Some(Self::ClaudeDesktop),
            "claude_code" | "claude-code" => Some(Self::ClaudeCode),
            "vscode" | "vs_code" | "vs-code" => Some(Self::VsCode),
            _ => None,
        }
    }
}

pub fn detect_mcp_binary_command() -> (String, Vec<String>) {
    if let Ok(exe) = std::env::current_exe() {
        let sibling_name = if cfg!(windows) {
            "shipapp-mcp.exe"
        } else {
            "shipapp-mcp"
        };
        if let Some(dir) = exe.parent() {
            let sibling = dir.join(sibling_name);
            if sibling.is_file() {
                return (sibling.display().to_string(), Vec::new());
            }
        }
        return (exe.display().to_string(), vec!["mcp".to_string()]);
    }
    ("shipapp-mcp".to_string(), Vec::new())
}

/// Generates a secret-free client configuration snippet for supported MCP hosts.
pub fn generate_client_config_snippet(
    client: McpClientKind,
    binary_cmd: &str,
    binary_args: &[String],
    profile: &McpProfileConfig,
    use_encrypted_vault: bool,
) -> String {
    let cmd = if binary_cmd.trim().is_empty() {
        "shipapp-mcp"
    } else {
        binary_cmd.trim()
    };

    let mut env_pairs: Vec<(&'static str, String)> = Vec::new();
    if use_encrypted_vault {
        let pass_placeholder = if client == McpClientKind::VsCode {
            "${env:SHIPAPP_VAULT_PASSPHRASE}"
        } else {
            "<YOUR_VAULT_PASSPHRASE>"
        };
        env_pairs.push(("SHIPAPP_VAULT_PASSPHRASE", pass_placeholder.to_string()));
        if let Some(pkg) = profile
            .google_play_default_package_name
            .as_deref()
            .filter(|s| !s.trim().is_empty())
        {
            env_pairs.push(("GOOGLE_PLAY_PACKAGE_NAME", pkg.trim().to_string()));
        }
        if let Some(app_id) = profile
            .apple_default_app_id
            .as_deref()
            .filter(|s| !s.trim().is_empty())
        {
            env_pairs.push(("APPLE_ASC_APP_ID", app_id.trim().to_string()));
        }
    } else {
        let gp_path = profile
            .google_play_service_account_path
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(if client == McpClientKind::VsCode {
                "${env:GOOGLE_PLAY_SERVICE_ACCOUNT_PATH}"
            } else {
                "/path/to/play-service-account.json"
            });
        env_pairs.push(("GOOGLE_PLAY_SERVICE_ACCOUNT_PATH", gp_path.to_string()));
        if let Some(pkg) = profile
            .google_play_default_package_name
            .as_deref()
            .filter(|s| !s.trim().is_empty())
        {
            env_pairs.push(("GOOGLE_PLAY_PACKAGE_NAME", pkg.trim().to_string()));
        }
        let issuer = profile
            .apple_issuer_id
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(|_| {
                if client == McpClientKind::VsCode {
                    "${env:APPLE_ASC_ISSUER_ID}"
                } else {
                    "<YOUR_APPLE_ISSUER_ID>"
                }
            })
            .unwrap_or(if client == McpClientKind::VsCode {
                "${env:APPLE_ASC_ISSUER_ID}"
            } else {
                "00000000-0000-0000-0000-000000000000"
            });
        env_pairs.push(("APPLE_ASC_ISSUER_ID", issuer.to_string()));
        let key_id = profile
            .apple_key_id
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(if client == McpClientKind::VsCode {
                "${env:APPLE_ASC_KEY_ID}"
            } else {
                "ABC123DEF4"
            });
        env_pairs.push(("APPLE_ASC_KEY_ID", key_id.to_string()));
        let p8_path = profile
            .apple_private_key_path
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(if client == McpClientKind::VsCode {
                "${env:APPLE_ASC_PRIVATE_KEY_PATH}"
            } else {
                "/path/to/AuthKey_XXXXXXXXXX.p8"
            });
        env_pairs.push(("APPLE_ASC_PRIVATE_KEY_PATH", p8_path.to_string()));
        if let Some(app_id) = profile
            .apple_default_app_id
            .as_deref()
            .filter(|s| !s.trim().is_empty())
        {
            env_pairs.push(("APPLE_ASC_APP_ID", app_id.trim().to_string()));
        }
    }

    match client {
        McpClientKind::ClaudeCode => {
            let mut parts = vec!["claude mcp add shipapp-stores".to_string()];
            parts.push(format!("\"{cmd}\""));
            if !binary_args.is_empty() {
                parts.push("--".to_string());
                for a in binary_args {
                    parts.push(a.clone());
                }
            }
            for (k, v) in env_pairs {
                parts.push(format!("\\\n  -e {k}=\"{v}\""));
            }
            parts.join(" ")
        }
        McpClientKind::VsCode => {
            let mut env_obj = serde_json::Map::new();
            for (k, v) in env_pairs {
                env_obj.insert(k.to_string(), Value::String(v));
            }
            serde_json::to_string_pretty(&json!({
                "servers": {
                    "shipapp-stores": {
                        "type": "stdio",
                        "command": cmd,
                        "args": binary_args,
                        "env": env_obj,
                    }
                }
            }))
            .unwrap_or_default()
        }
        McpClientKind::Antigravity | McpClientKind::Cursor | McpClientKind::ClaudeDesktop => {
            let mut env_obj = serde_json::Map::new();
            for (k, v) in env_pairs {
                env_obj.insert(k.to_string(), Value::String(v));
            }
            serde_json::to_string_pretty(&json!({
                "mcpServers": {
                    "shipapp-stores": {
                        "command": cmd,
                        "args": binary_args,
                        "env": env_obj,
                    }
                }
            }))
            .unwrap_or_default()
        }
    }
}

impl StoreConfig {
    pub fn from_profile(
        profile: &McpProfileConfig,
        vault_passphrase: Option<String>,
        vault_status: VaultStatusKind,
    ) -> Self {
        let gp_base = profile
            .google_play_api_base_url
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(|s| strip_trailing_slash(s.trim().to_string()))
            .unwrap_or_else(|| DEFAULT_GOOGLE_PLAY_API_BASE_URL.to_string());
        let asc_base = profile
            .apple_api_base_url
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(|s| strip_trailing_slash(s.trim().to_string()))
            .unwrap_or_else(|| DEFAULT_APPLE_ASC_API_BASE_URL.to_string());

        Self {
            google_play: GooglePlayConfig {
                service_account_path: profile
                    .google_play_service_account_path
                    .as_deref()
                    .filter(|s| !s.trim().is_empty())
                    .map(|s| PathBuf::from(s.trim())),
                service_account_json: profile
                    .google_play_service_account_json
                    .as_deref()
                    .filter(|s| !s.trim().is_empty())
                    .map(str::to_string),
                access_token: profile
                    .google_play_access_token
                    .as_deref()
                    .filter(|s| !s.trim().is_empty())
                    .map(str::to_string),
                default_package_name: profile
                    .google_play_default_package_name
                    .as_deref()
                    .filter(|s| !s.trim().is_empty())
                    .map(|s| s.trim().to_string()),
                api_base_url: gp_base,
                token_url_override: profile
                    .google_play_token_url_override
                    .as_deref()
                    .filter(|s| !s.trim().is_empty())
                    .map(|s| s.trim().to_string()),
                vault_passphrase: vault_passphrase.clone(),
            },
            app_store: AppStoreConnectConfig {
                issuer_id: profile
                    .apple_issuer_id
                    .as_deref()
                    .filter(|s| !s.trim().is_empty())
                    .map(|s| s.trim().to_string()),
                key_id: profile
                    .apple_key_id
                    .as_deref()
                    .filter(|s| !s.trim().is_empty())
                    .map(|s| s.trim().to_string()),
                private_key_path: profile
                    .apple_private_key_path
                    .as_deref()
                    .filter(|s| !s.trim().is_empty())
                    .map(|s| PathBuf::from(s.trim())),
                private_key_pem: profile
                    .apple_private_key_pem
                    .as_deref()
                    .filter(|s| !s.trim().is_empty())
                    .map(str::to_string),
                scopes: profile.apple_scopes.clone(),
                default_app_id: profile
                    .apple_default_app_id
                    .as_deref()
                    .filter(|s| !s.trim().is_empty())
                    .map(|s| s.trim().to_string()),
                api_base_url: asc_base,
                vault_passphrase,
            },
            ai: shipapp_ai::AiConfig::load(),
            vault_status,
            vault_error: None,
            vault_path: mcp_vault_path(),
            credential_scope: match vault_status {
                VaultStatusKind::EncryptedLocked
                | VaultStatusKind::EncryptedUnlocked
                | VaultStatusKind::InvalidPassphrase => "global_vault".to_string(),
                VaultStatusKind::PlainPathsOnly => "global_plain".to_string(),
                VaultStatusKind::None => "none".to_string(),
            },
        }
    }

    pub fn apply_env_overrides(&mut self) -> bool {
        let mut any_cred = false;
        // Environment variables always override local vault / plain config values.
        if let Some(v) = non_empty_env("GOOGLE_PLAY_SERVICE_ACCOUNT_PATH")
            .or_else(|| non_empty_env("GOOGLE_APPLICATION_CREDENTIALS"))
        {
            self.google_play.service_account_path = Some(PathBuf::from(v));
            any_cred = true;
        }
        if let Some(v) = non_empty_env("GOOGLE_PLAY_SERVICE_ACCOUNT_JSON") {
            self.google_play.service_account_json = Some(v);
            any_cred = true;
        }
        if let Some(v) = non_empty_env("GOOGLE_PLAY_ACCESS_TOKEN") {
            self.google_play.access_token = Some(v);
            any_cred = true;
        }
        if let Some(v) = non_empty_env("GOOGLE_PLAY_PACKAGE_NAME") {
            self.google_play.default_package_name = Some(v);
        }
        if let Some(v) = non_empty_env("GOOGLE_PLAY_API_BASE_URL") {
            self.google_play.api_base_url = strip_trailing_slash(v);
        }
        if let Some(v) = non_empty_env("GOOGLE_OAUTH_TOKEN_URL") {
            self.google_play.token_url_override = Some(v);
        }

        if let Some(v) = non_empty_env("APPLE_ASC_ISSUER_ID") {
            self.app_store.issuer_id = Some(v);
            any_cred = true;
        }
        if let Some(v) = non_empty_env("APPLE_ASC_KEY_ID") {
            self.app_store.key_id = Some(v);
            any_cred = true;
        }
        if let Some(v) = non_empty_env("APPLE_ASC_PRIVATE_KEY_PATH") {
            self.app_store.private_key_path = Some(PathBuf::from(v));
            any_cred = true;
        }
        if let Some(v) = non_empty_env("APPLE_ASC_PRIVATE_KEY") {
            self.app_store.private_key_pem = Some(v);
            any_cred = true;
        }
        if let Some(raw) = non_empty_env("APPLE_ASC_SCOPE") {
            self.app_store.scopes = raw
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
        }
        if let Some(v) = non_empty_env("APPLE_ASC_APP_ID") {
            self.app_store.default_app_id = Some(v);
        }
        if let Some(v) = non_empty_env("APPLE_ASC_API_BASE_URL") {
            self.app_store.api_base_url = strip_trailing_slash(v);
        }
        any_cred
    }

    pub fn from_env() -> Self {
        let ignore_local = non_empty_env("SHIPAPP_MCP_IGNORE_LOCAL_CONFIG")
            .is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("true"));
        let vault_pass = resolve_vault_passphrase_from_env();

        let (base_profile, vault_status, vault_error, vault_path) = if ignore_local {
            (
                McpProfileConfig::default(),
                VaultStatusKind::None,
                None,
                None,
            )
        } else {
            let loaded = load_mcp_profile(vault_pass.as_deref());
            (loaded.profile, loaded.status, loaded.error, loaded.vault_path)
        };

        let mut cfg = Self::from_profile(&base_profile, vault_pass, vault_status);
        cfg.vault_error = vault_error;
        cfg.vault_path = vault_path;

        let env_overrode = cfg.apply_env_overrides();
        if env_overrode && cfg.credential_scope == "none" {
            cfg.credential_scope = "env".to_string();
        }
        cfg
    }

    pub fn from_env_for_project(project_path: &Path) -> Self {
        let ignore_local = non_empty_env("SHIPAPP_MCP_IGNORE_LOCAL_CONFIG")
            .is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("true"));
        let vault_pass = resolve_vault_passphrase_from_env();

        let mut cfg = if ignore_local {
            let mut c = Self::from_profile(&McpProfileConfig::default(), vault_pass, VaultStatusKind::None);
            c.vault_path = None;
            c
        } else {
            let global_loaded = load_mcp_profile(vault_pass.as_deref());
            let mut global_cfg =
                Self::from_profile(&global_loaded.profile, vault_pass.clone(), global_loaded.status);
            global_cfg.vault_error = global_loaded.error;
            global_cfg.vault_path = global_loaded.vault_path;

            let proj_loaded = load_project_mcp_profile(project_path, vault_pass.as_deref());
            merge_project_over_global_store_config(global_cfg, &proj_loaded, vault_pass)
        };

        let env_overrode = cfg.apply_env_overrides();
        if env_overrode && cfg.credential_scope == "none" {
            cfg.credential_scope = "env".to_string();
        }
        cfg
    }

    pub fn auth_status_json(&self) -> Value {
        let gp_status = self.google_play.status_json();
        let asc_status = self.app_store.status_json();
        let ai_status = self.ai.status_json();
        let encrypted = matches!(
            self.vault_status,
            VaultStatusKind::EncryptedLocked
                | VaultStatusKind::EncryptedUnlocked
                | VaultStatusKind::InvalidPassphrase
        );
        let locked = matches!(
            self.vault_status,
            VaultStatusKind::EncryptedLocked | VaultStatusKind::InvalidPassphrase
        );
        let scope = if self.credential_scope.is_empty() {
            match self.vault_status {
                VaultStatusKind::EncryptedLocked
                | VaultStatusKind::EncryptedUnlocked
                | VaultStatusKind::InvalidPassphrase => "global_vault",
                VaultStatusKind::PlainPathsOnly => "global_plain",
                VaultStatusKind::None => "none",
            }
        } else {
            self.credential_scope.as_str()
        };
        json!({
            "google_play": gp_status,
            "app_store_connect": asc_status,
            "ai": ai_status,
            "vault": {
                "scope": scope,
                "mode": self.vault_status.code(),
                "encrypted": encrypted,
                "locked": locked,
                "cipher": crate::vault::VAULT_CIPHER,
                "kdf": crate::vault::VAULT_KDF,
                "iterations": crate::vault::DEFAULT_PBKDF2_ITERATIONS,
                "vault_path": self.vault_path.as_ref().map(|p| p.display().to_string()),
                "error": self.vault_error,
            }
        })
    }
}

/// Merges a project-scoped MCP profile over a global `StoreConfig` with strict per-store auth isolation.
/// When a project vault defines any Google Play or Apple auth credential, the entire credential bundle
/// for that store is replaced so project and global keys never cross-contaminate.
pub fn merge_project_over_global_store_config(
    mut global_cfg: StoreConfig,
    project_loaded: &LoadedMcpProfile,
    project_passphrase: Option<String>,
) -> StoreConfig {
    let proj_status = project_loaded.status;
    if proj_status == VaultStatusKind::None {
        if global_cfg.credential_scope.is_empty() {
            global_cfg.credential_scope = match global_cfg.vault_status {
                VaultStatusKind::EncryptedLocked
                | VaultStatusKind::EncryptedUnlocked
                | VaultStatusKind::InvalidPassphrase => "global_vault".to_string(),
                VaultStatusKind::PlainPathsOnly => "global_plain".to_string(),
                VaultStatusKind::None => "none".to_string(),
            };
        }
        return global_cfg;
    }

    let proj_profile = &project_loaded.profile;
    let is_locked = matches!(
        proj_status,
        VaultStatusKind::EncryptedLocked | VaultStatusKind::InvalidPassphrase
    );

    if is_locked {
        // Never silently fall back to global store keys when this app has a locked dedicated vault.
        global_cfg.google_play = GooglePlayConfig {
            api_base_url: global_cfg.google_play.api_base_url,
            default_package_name: global_cfg.google_play.default_package_name,
            ..Default::default()
        };
        global_cfg.app_store = AppStoreConnectConfig {
            api_base_url: global_cfg.app_store.api_base_url,
            default_app_id: global_cfg.app_store.default_app_id,
            ..Default::default()
        };
    } else {
        if proj_profile.has_google_play_auth() {
            global_cfg.google_play.service_account_path = proj_profile
                .google_play_service_account_path
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .map(|s| PathBuf::from(s.trim()));
            global_cfg.google_play.service_account_json = proj_profile
                .google_play_service_account_json
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .map(str::to_string);
            global_cfg.google_play.access_token = proj_profile
                .google_play_access_token
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .map(str::to_string);
            if let Some(tok_url) = proj_profile
                .google_play_token_url_override
                .as_deref()
                .filter(|s| !s.trim().is_empty())
            {
                global_cfg.google_play.token_url_override = Some(tok_url.trim().to_string());
            } else {
                global_cfg.google_play.token_url_override = None;
            }
            global_cfg.google_play.vault_passphrase = project_passphrase.clone();
        }
        if let Some(pkg) = proj_profile
            .google_play_default_package_name
            .as_deref()
            .filter(|s| !s.trim().is_empty())
        {
            global_cfg.google_play.default_package_name = Some(pkg.trim().to_string());
        }
        if let Some(gp_url) = proj_profile
            .google_play_api_base_url
            .as_deref()
            .filter(|s| !s.trim().is_empty())
        {
            global_cfg.google_play.api_base_url = strip_trailing_slash(gp_url.trim().to_string());
        }

        if proj_profile.has_apple_auth() {
            global_cfg.app_store.issuer_id = proj_profile
                .apple_issuer_id
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .map(|s| s.trim().to_string());
            global_cfg.app_store.key_id = proj_profile
                .apple_key_id
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .map(|s| s.trim().to_string());
            global_cfg.app_store.private_key_path = proj_profile
                .apple_private_key_path
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .map(|s| PathBuf::from(s.trim()));
            global_cfg.app_store.private_key_pem = proj_profile
                .apple_private_key_pem
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .map(str::to_string);
            global_cfg.app_store.scopes = proj_profile.apple_scopes.clone();
            global_cfg.app_store.vault_passphrase = project_passphrase;
        }
        if let Some(app_id) = proj_profile
            .apple_default_app_id
            .as_deref()
            .filter(|s| !s.trim().is_empty())
        {
            global_cfg.app_store.default_app_id = Some(app_id.trim().to_string());
        }
        if let Some(asc_url) = proj_profile
            .apple_api_base_url
            .as_deref()
            .filter(|s| !s.trim().is_empty())
        {
            global_cfg.app_store.api_base_url = strip_trailing_slash(asc_url.trim().to_string());
        }
    }

    global_cfg.vault_status = proj_status;
    global_cfg.vault_path = project_loaded
        .vault_path
        .clone()
        .or_else(|| project_loaded.plain_path.clone());
    global_cfg.vault_error = project_loaded.error.clone();
    global_cfg.credential_scope = match proj_status {
        VaultStatusKind::EncryptedLocked
        | VaultStatusKind::EncryptedUnlocked
        | VaultStatusKind::InvalidPassphrase => "project_vault".to_string(),
        VaultStatusKind::PlainPathsOnly => "project_plain".to_string(),
        VaultStatusKind::None => "none".to_string(),
    };
    global_cfg
}

impl GooglePlayConfig {
    pub fn load_service_account(&self) -> Result<Option<GoogleServiceAccount>> {
        let raw = if let Some(inline) = &self.service_account_json {
            decode_inline_or_base64_utf8(inline, "GOOGLE_PLAY_SERVICE_ACCOUNT_JSON")?
        } else if let Some(path) = &self.service_account_path {
            crate::vault::read_maybe_encrypted_utf8(
                path,
                self.vault_passphrase.as_deref(),
                "Google Play service account",
            )?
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
        let key_file_encrypted = is_path_encrypted_file(self.service_account_path.as_ref());
        if self.access_token.is_some() {
            return json!({
                "configured": true,
                "auth_mode": "access_token",
                "key_valid": true,
                "key_file_encrypted": key_file_encrypted,
                "default_package_name": self.default_package_name,
                "api_base_url": self.api_base_url,
            });
        }
        if self.service_account_json.is_some() || self.service_account_path.is_some() {
            let source = if self.service_account_json.is_some() {
                "service_account_json_vault_or_env"
            } else if key_file_encrypted {
                "service_account_encrypted_file"
            } else {
                "service_account_file"
            };
            match self.load_service_account() {
                Ok(Some(sa)) => match crate::auth::validate_google_rsa_key(&sa.private_key) {
                    Ok(()) => json!({
                        "configured": true,
                        "auth_mode": source,
                        "key_valid": true,
                        "key_file_encrypted": key_file_encrypted,
                        "client_email": sa.client_email,
                        "project_id": sa.project_id,
                        "default_package_name": self.default_package_name,
                        "api_base_url": self.api_base_url,
                    }),
                    Err(e) => json!({
                        "configured": true,
                        "auth_mode": source,
                        "key_valid": false,
                        "key_file_encrypted": key_file_encrypted,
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
                    "key_file_encrypted": key_file_encrypted,
                    "default_package_name": self.default_package_name,
                    "api_base_url": self.api_base_url,
                }),
                Err(e) => json!({
                    "configured": true,
                    "auth_mode": source,
                    "key_valid": false,
                    "key_file_encrypted": key_file_encrypted,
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
                "key_file_encrypted": false,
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
            crate::vault::read_maybe_encrypted_utf8(
                path,
                self.vault_passphrase.as_deref(),
                "App Store Connect private key",
            )?
        } else {
            return Ok(None);
        };
        Ok(Some(raw.replace("\\n", "\n")))
    }

    pub fn status_json(&self) -> Value {
        let key_file_encrypted = is_path_encrypted_file(self.private_key_path.as_ref());
        let has_issuer = self.issuer_id.is_some();
        let has_key_id = self.key_id.is_some();
        let has_key = self.private_key_pem.is_some() || self.private_key_path.is_some();
        if !has_issuer && !has_key_id && !has_key {
            return json!({
                "configured": false,
                "key_valid": false,
                "key_file_encrypted": false,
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
                "key_file_encrypted": key_file_encrypted,
                "missing_env": missing,
                "issuer_id_masked": self.issuer_id.as_deref().map(mask_identifier),
                "key_id": self.key_id,
                "default_app_id": self.default_app_id,
                "api_base_url": self.api_base_url,
            });
        }
        let source = if self.private_key_pem.is_some() {
            "inline_private_key_vault_or_env"
        } else if key_file_encrypted {
            "private_key_encrypted_file"
        } else {
            "private_key_file"
        };
        match self.load_private_key_pem() {
            Ok(Some(pem)) => match crate::auth::validate_apple_p256_key(&pem) {
                Ok(()) => json!({
                    "configured": true,
                    "auth_mode": source,
                    "key_valid": true,
                    "key_file_encrypted": key_file_encrypted,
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
                    "key_file_encrypted": key_file_encrypted,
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
                "key_file_encrypted": key_file_encrypted,
                "default_app_id": self.default_app_id,
                "api_base_url": self.api_base_url,
            }),
            Err(e) => json!({
                "configured": true,
                "auth_mode": source,
                "key_valid": false,
                "key_file_encrypted": key_file_encrypted,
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

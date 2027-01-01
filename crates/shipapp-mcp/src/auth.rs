use anyhow::{Context, Result, bail};
use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use p256::SecretKey;
use p256::ecdsa::{Signature as P256Signature, SigningKey, signature::Signer};
use p256::pkcs8::DecodePrivateKey;
use ring::rand::SystemRandom;
use ring::signature::{RSA_PKCS1_SHA256, RsaKeyPair};
use serde::Deserialize;
use serde_json::json;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::sync::Mutex;

use crate::config::{
    AppStoreConnectConfig, DEFAULT_GOOGLE_OAUTH_TOKEN_URL, GooglePlayConfig, GoogleServiceAccount,
};

pub const GOOGLE_PLAY_SCOPE: &str = "https://www.googleapis.com/auth/androidpublisher";

/// Decodes the first PEM armor block found in `pem`, returning `(label, der_bytes)`.
pub fn decode_pem_block(pem: &str) -> Result<(String, Vec<u8>)> {
    let normalized = pem.replace("\r\n", "\n").replace('\r', "\n");
    let begin_prefix = "-----BEGIN ";
    let begin_pos = normalized
        .find(begin_prefix)
        .context("PEM input does not contain a BEGIN header")?;
    let after_begin = &normalized[begin_pos + begin_prefix.len()..];
    let header_end = after_begin
        .find("-----")
        .context("Malformed PEM BEGIN header")?;
    let label = after_begin[..header_end].trim().to_string();
    let body_start = &after_begin[header_end + 5..];
    let end_marker = format!("-----END {label}-----");
    let end_pos = body_start
        .find(&end_marker)
        .with_context(|| format!("PEM input is missing closing marker for {label}"))?;
    let compact: String = body_start[..end_pos]
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    let der = STANDARD
        .decode(compact)
        .with_context(|| format!("Failed to base64-decode PEM block for {label}"))?;
    Ok((label, der))
}

pub fn load_google_rsa_key(pem: &str) -> Result<RsaKeyPair> {
    let (label, der) = decode_pem_block(pem)?;
    match label.as_str() {
        "PRIVATE KEY" => RsaKeyPair::from_pkcs8(&der)
            .map_err(|_| anyhow::anyhow!("Invalid PKCS#8 RSA private key for Google Play")),
        "RSA PRIVATE KEY" => RsaKeyPair::from_der(&der)
            .map_err(|_| anyhow::anyhow!("Invalid PKCS#1 RSA private key for Google Play")),
        other => bail!("Unsupported Google Play private key PEM type: {other}"),
    }
}

pub fn validate_google_rsa_key(pem: &str) -> Result<()> {
    let _ = load_google_rsa_key(pem)?;
    Ok(())
}

/// Loads an Apple App Store Connect P-256 private key (.p8 PKCS#8 or SEC1).
/// Uses `p256` instead of `ring` so real Apple `.p8` keys that omit the optional
/// RFC 5915 `[1] publicKey` field parse cleanly.
pub fn load_apple_p256_key(pem: &str) -> Result<SigningKey> {
    let normalized = pem.replace("\r\n", "\n").replace("\\n", "\n");
    if let Ok(key) = SigningKey::from_pkcs8_pem(&normalized) {
        return Ok(key);
    }
    if let Ok(secret) = SecretKey::from_sec1_pem(&normalized) {
        return Ok(SigningKey::from(&secret));
    }
    bail!("Failed to parse Apple App Store Connect P-256 private key (expected PKCS#8 .p8 or SEC1 PEM)")
}

pub fn validate_apple_p256_key(pem: &str) -> Result<()> {
    let _ = load_apple_p256_key(pem)?;
    Ok(())
}

fn unix_now_secs() -> Result<u64> {
    Ok(SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .context("System clock is before UNIX_EPOCH")?
        .as_secs())
}

struct CachedToken {
    value: String,
    expires_at: Instant,
}

#[derive(Deserialize)]
struct OAuthTokenResponse {
    access_token: String,
    #[serde(default = "default_expires_in")]
    expires_in: u64,
}

fn default_expires_in() -> u64 {
    3600
}

pub struct GooglePlayAuth {
    config: GooglePlayConfig,
    http: reqwest::Client,
    cache: Mutex<Option<CachedToken>>,
}

impl GooglePlayAuth {
    pub fn new(config: GooglePlayConfig, http: reqwest::Client) -> Self {
        Self {
            config,
            http,
            cache: Mutex::new(None),
        }
    }

    pub fn build_service_account_jwt(sa: &GoogleServiceAccount, audience: &str) -> Result<String> {
        let now = unix_now_secs()?;
        let header = json!({
            "alg": "RS256",
            "typ": "JWT",
        });
        let claims = json!({
            "iss": sa.client_email,
            "scope": GOOGLE_PLAY_SCOPE,
            "aud": audience,
            "iat": now,
            "exp": now + 3600,
        });
        let signing_input = format!(
            "{}.{}",
            URL_SAFE_NO_PAD.encode(serde_json::to_vec(&header)?),
            URL_SAFE_NO_PAD.encode(serde_json::to_vec(&claims)?),
        );
        let key_pair = load_google_rsa_key(&sa.private_key)?;
        let rng = SystemRandom::new();
        let mut signature = vec![0u8; key_pair.public().modulus_len()];
        key_pair
            .sign(&RSA_PKCS1_SHA256, &rng, signing_input.as_bytes(), &mut signature)
            .map_err(|_| anyhow::anyhow!("Failed to sign Google Play OAuth2 JWT with RS256"))?;
        Ok(format!(
            "{signing_input}.{}",
            URL_SAFE_NO_PAD.encode(&signature)
        ))
    }

    pub async fn access_token(&self) -> Result<String> {
        if let Some(direct) = &self.config.access_token {
            return Ok(direct.clone());
        }
        let mut guard = self.cache.lock().await;
        if let Some(cached) = guard.as_ref()
            && cached.expires_at > Instant::now() + Duration::from_secs(60)
        {
            return Ok(cached.value.clone());
        }
        let sa = self.config.load_service_account()?.ok_or_else(|| {
            anyhow::anyhow!(
                "Google Play credentials are not configured. Set GOOGLE_PLAY_SERVICE_ACCOUNT_PATH (or GOOGLE_APPLICATION_CREDENTIALS), GOOGLE_PLAY_SERVICE_ACCOUNT_JSON, or GOOGLE_PLAY_ACCESS_TOKEN."
            )
        })?;
        let token_url = self
            .config
            .token_url_override
            .as_deref()
            .or(sa.token_uri.as_deref())
            .unwrap_or(DEFAULT_GOOGLE_OAUTH_TOKEN_URL);
        let assertion = Self::build_service_account_jwt(&sa, token_url)?;
        let form_body = url::form_urlencoded::Serializer::new(String::new())
            .append_pair("grant_type", "urn:ietf:params:oauth:grant-type:jwt-bearer")
            .append_pair("assertion", &assertion)
            .finish();
        let resp = self
            .http
            .post(token_url)
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(form_body)
            .send()
            .await
            .context("Failed to request Google OAuth2 access token")?;
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        if !status.is_success() {
            bail!("Google OAuth2 token exchange failed ({status}): {body}");
        }
        let parsed: OAuthTokenResponse = serde_json::from_str(&body)
            .context("Failed to parse Google OAuth2 token response")?;
        let ttl = parsed.expires_in.max(120);
        let token = parsed.access_token;
        *guard = Some(CachedToken {
            value: token.clone(),
            expires_at: Instant::now() + Duration::from_secs(ttl),
        });
        Ok(token)
    }
}

pub struct AppStoreConnectAuth {
    config: AppStoreConnectConfig,
    cache: Mutex<Option<CachedToken>>,
}

impl AppStoreConnectAuth {
    pub fn new(config: AppStoreConnectConfig) -> Self {
        Self {
            config,
            cache: Mutex::new(None),
        }
    }

    pub fn build_jwt(
        issuer_id: &str,
        key_id: &str,
        private_key_pem: &str,
        scopes: &[String],
    ) -> Result<(String, u64)> {
        let now = unix_now_secs()?;
        let ttl_secs = 1140u64; // 19 minutes (Apple max is 20 minutes)
        let header = json!({
            "alg": "ES256",
            "kid": key_id,
            "typ": "JWT",
        });
        let mut claims = json!({
            "iss": issuer_id,
            "iat": now,
            "exp": now + ttl_secs,
            "aud": "appstoreconnect-v1",
        });
        if !scopes.is_empty() {
            claims["scope"] = json!(scopes);
        }
        let signing_input = format!(
            "{}.{}",
            URL_SAFE_NO_PAD.encode(serde_json::to_vec(&header)?),
            URL_SAFE_NO_PAD.encode(serde_json::to_vec(&claims)?),
        );
        let signing_key = load_apple_p256_key(private_key_pem)?;
        let signature: P256Signature = signing_key.sign(signing_input.as_bytes());
        let raw_rs = signature.to_bytes(); // 64-byte IEEE P1363 r || s
        Ok((
            format!("{signing_input}.{}", URL_SAFE_NO_PAD.encode(raw_rs)),
            ttl_secs,
        ))
    }

    pub async fn bearer_token(&self) -> Result<String> {
        let mut guard = self.cache.lock().await;
        if let Some(cached) = guard.as_ref()
            && cached.expires_at > Instant::now() + Duration::from_secs(120)
        {
            return Ok(cached.value.clone());
        }
        let issuer_id = self.config.issuer_id.as_deref().ok_or_else(|| {
            anyhow::anyhow!("APPLE_ASC_ISSUER_ID is not configured")
        })?;
        let key_id = self.config.key_id.as_deref().ok_or_else(|| {
            anyhow::anyhow!("APPLE_ASC_KEY_ID is not configured")
        })?;
        let pem = self.config.load_private_key_pem()?.ok_or_else(|| {
            anyhow::anyhow!(
                "App Store Connect private key is not configured. Set APPLE_ASC_PRIVATE_KEY_PATH or APPLE_ASC_PRIVATE_KEY."
            )
        })?;
        let (jwt, ttl_secs) = Self::build_jwt(issuer_id, key_id, &pem, &self.config.scopes)?;
        *guard = Some(CachedToken {
            value: jwt.clone(),
            expires_at: Instant::now() + Duration::from_secs(ttl_secs),
        });
        Ok(jwt)
    }
}

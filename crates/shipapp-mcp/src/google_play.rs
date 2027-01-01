use anyhow::{Context, Result, bail};
use reqwest::Method;
use serde_json::{Value, json};
use std::path::Path;
use tokio::fs;

use crate::auth::GooglePlayAuth;
use crate::config::GooglePlayConfig;

pub fn encode_path_segment(segment: &str) -> String {
    let mut out = String::with_capacity(segment.len());
    for byte in segment.bytes() {
        let is_unreserved = byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~');
        if is_unreserved {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

pub fn detect_image_mime(path: &Path, bytes: &[u8]) -> &'static str {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        return "image/png";
    }
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return "image/jpeg";
    }
    match path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .as_deref()
    {
        Some("jpg") | Some("jpeg") => "image/jpeg",
        _ => "image/png",
    }
}

pub struct GooglePlayClient {
    http: reqwest::Client,
    config: GooglePlayConfig,
    auth: GooglePlayAuth,
}

impl GooglePlayClient {
    pub fn new(config: GooglePlayConfig, http: reqwest::Client) -> Self {
        let auth = GooglePlayAuth::new(config.clone(), http.clone());
        Self { http, config, auth }
    }

    pub fn resolve_package_name<'a>(&'a self, override_pkg: Option<&'a str>) -> Result<&'a str> {
        override_pkg
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .or(self.config.default_package_name.as_deref())
            .ok_or_else(|| {
                anyhow::anyhow!(
                    "Missing package_name. Provide it in tool arguments or set GOOGLE_PLAY_PACKAGE_NAME."
                )
            })
    }

    fn api_url(&self, path: &str) -> String {
        format!("{}{path}", self.config.api_base_url)
    }

    async fn send_json(
        &self,
        method: Method,
        url: &str,
        body: Option<&Value>,
        query: &[(&str, &str)],
    ) -> Result<Value> {
        let token = self.auth.access_token().await?;
        let mut req = self
            .http
            .request(method, url)
            .bearer_auth(token)
            .header("Accept", "application/json");
        if !query.is_empty() {
            req = req.query(query);
        }
        if let Some(payload) = body {
            req = req.json(payload);
        }
        let resp = req.send().await.context("Google Play API request failed")?;
        Self::parse_response(resp).await
    }

    async fn parse_response(resp: reqwest::Response) -> Result<Value> {
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        if !status.is_success() {
            let detail = serde_json::from_str::<Value>(&text)
                .ok()
                .and_then(|v| {
                    v.get("error").map(|e| {
                        let msg = e.get("message").and_then(Value::as_str).unwrap_or("");
                        let code = e.get("code").and_then(Value::as_i64).unwrap_or(status.as_u16() as i64);
                        format!("code={code} message={msg}")
                    })
                })
                .unwrap_or_else(|| text.chars().take(600).collect());
            bail!("Google Play API error ({status}): {detail}");
        }
        if text.trim().is_empty() {
            return Ok(json!({}));
        }
        serde_json::from_str(&text)
            .with_context(|| format!("Failed to parse Google Play JSON response: {text}"))
    }

    pub async fn create_edit(&self, package_name: Option<&str>) -> Result<Value> {
        let pkg = self.resolve_package_name(package_name)?;
        let url = self.api_url(&format!(
            "/androidpublisher/v3/applications/{}/edits",
            encode_path_segment(pkg)
        ));
        self.send_json(Method::POST, &url, Some(&json!({})), &[]).await
    }

    pub async fn validate_edit(&self, package_name: Option<&str>, edit_id: &str) -> Result<Value> {
        let pkg = self.resolve_package_name(package_name)?;
        let url = self.api_url(&format!(
            "/androidpublisher/v3/applications/{}/edits/{}:validate",
            encode_path_segment(pkg),
            encode_path_segment(edit_id)
        ));
        self.send_json(Method::POST, &url, None, &[]).await
    }

    pub async fn commit_edit(
        &self,
        package_name: Option<&str>,
        edit_id: &str,
        changes_not_sent_for_review: Option<bool>,
    ) -> Result<Value> {
        let pkg = self.resolve_package_name(package_name)?;
        let url = self.api_url(&format!(
            "/androidpublisher/v3/applications/{}/edits/{}:commit",
            encode_path_segment(pkg),
            encode_path_segment(edit_id)
        ));
        let query: Vec<(&str, &str)> = match changes_not_sent_for_review {
            Some(true) => vec![("changesNotSentForReview", "true")],
            Some(false) => vec![("changesNotSentForReview", "false")],
            None => Vec::new(),
        };
        self.send_json(Method::POST, &url, None, &query).await
    }

    pub async fn delete_edit(&self, package_name: Option<&str>, edit_id: &str) -> Result<Value> {
        let pkg = self.resolve_package_name(package_name)?;
        let url = self.api_url(&format!(
            "/androidpublisher/v3/applications/{}/edits/{}",
            encode_path_segment(pkg),
            encode_path_segment(edit_id)
        ));
        self.send_json(Method::DELETE, &url, None, &[]).await
    }

    /// Runs a read operation using an existing edit or a temporary edit that is deleted afterward.
    async fn resolve_read_edit(
        &self,
        pkg: &str,
        edit_id: Option<&str>,
    ) -> Result<(String, bool)> {
        if let Some(id) = edit_id.map(str::trim).filter(|s| !s.is_empty()) {
            return Ok((id.to_string(), false));
        }
        let created = self.create_edit(Some(pkg)).await?;
        let id = created
            .get("id")
            .and_then(Value::as_str)
            .ok_or_else(|| anyhow::anyhow!("Google Play edits.insert response missing id"))?
            .to_string();
        Ok((id, true))
    }

    async fn resolve_write_edit(
        &self,
        pkg: &str,
        edit_id: Option<&str>,
    ) -> Result<(String, bool)> {
        if let Some(id) = edit_id.map(str::trim).filter(|s| !s.is_empty()) {
            return Ok((id.to_string(), false));
        }
        let created = self.create_edit(Some(pkg)).await?;
        let id = created
            .get("id")
            .and_then(Value::as_str)
            .ok_or_else(|| anyhow::anyhow!("Google Play edits.insert response missing id"))?
            .to_string();
        Ok((id, true))
    }

    pub async fn get_app_details(
        &self,
        package_name: Option<&str>,
        edit_id: Option<&str>,
    ) -> Result<Value> {
        let pkg = self.resolve_package_name(package_name)?;
        let (eid, ephemeral) = self.resolve_read_edit(pkg, edit_id).await?;
        let url = self.api_url(&format!(
            "/androidpublisher/v3/applications/{}/edits/{}/details",
            encode_path_segment(pkg),
            encode_path_segment(&eid)
        ));
        let res = self.send_json(Method::GET, &url, None, &[]).await;
        if ephemeral {
            let _ = self.delete_edit(Some(pkg), &eid).await;
        }
        res
    }

    pub async fn list_listings(
        &self,
        package_name: Option<&str>,
        edit_id: Option<&str>,
        language: Option<&str>,
    ) -> Result<Value> {
        let pkg = self.resolve_package_name(package_name)?;
        let (eid, ephemeral) = self.resolve_read_edit(pkg, edit_id).await?;
        let path = match language.map(str::trim).filter(|s| !s.is_empty()) {
            Some(lang) => format!(
                "/androidpublisher/v3/applications/{}/edits/{}/listings/{}",
                encode_path_segment(pkg),
                encode_path_segment(&eid),
                encode_path_segment(lang)
            ),
            None => format!(
                "/androidpublisher/v3/applications/{}/edits/{}/listings",
                encode_path_segment(pkg),
                encode_path_segment(&eid)
            ),
        };
        let res = self.send_json(Method::GET, &self.api_url(&path), None, &[]).await;
        if ephemeral {
            let _ = self.delete_edit(Some(pkg), &eid).await;
        }
        res
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn update_listing(
        &self,
        package_name: Option<&str>,
        edit_id: Option<&str>,
        language: &str,
        title: Option<&str>,
        short_description: Option<&str>,
        full_description: Option<&str>,
        video: Option<&str>,
        commit: bool,
    ) -> Result<Value> {
        let pkg = self.resolve_package_name(package_name)?;
        let (eid, _created) = self.resolve_write_edit(pkg, edit_id).await?;
        let mut body = serde_json::Map::new();
        body.insert("language".to_string(), json!(language));
        if let Some(v) = title {
            body.insert("title".to_string(), json!(v));
        }
        if let Some(v) = short_description {
            body.insert("shortDescription".to_string(), json!(v));
        }
        if let Some(v) = full_description {
            body.insert("fullDescription".to_string(), json!(v));
        }
        if let Some(v) = video {
            body.insert("video".to_string(), json!(v));
        }
        let url = self.api_url(&format!(
            "/androidpublisher/v3/applications/{}/edits/{}/listings/{}",
            encode_path_segment(pkg),
            encode_path_segment(&eid),
            encode_path_segment(language)
        ));
        let full_upsert = title.is_some_and(|s| !s.trim().is_empty())
            && short_description.is_some_and(|s| !s.trim().is_empty())
            && full_description.is_some_and(|s| !s.trim().is_empty());
        let method = if full_upsert {
            Method::PUT
        } else {
            Method::PATCH
        };
        let listing = self
            .send_json(method, &url, Some(&Value::Object(body)), &[])
            .await?;
        let committed = if commit {
            Some(self.commit_edit(Some(pkg), &eid, None).await?)
        } else {
            None
        };
        Ok(json!({
            "package_name": pkg,
            "edit_id": eid,
            "committed": commit,
            "commit_result": committed,
            "listing": listing,
        }))
    }

    pub async fn list_images(
        &self,
        package_name: Option<&str>,
        edit_id: Option<&str>,
        language: &str,
        image_type: &str,
    ) -> Result<Value> {
        let pkg = self.resolve_package_name(package_name)?;
        let (eid, ephemeral) = self.resolve_read_edit(pkg, edit_id).await?;
        let url = self.api_url(&format!(
            "/androidpublisher/v3/applications/{}/edits/{}/listings/{}/{}",
            encode_path_segment(pkg),
            encode_path_segment(&eid),
            encode_path_segment(language),
            encode_path_segment(image_type)
        ));
        let res = self.send_json(Method::GET, &url, None, &[]).await;
        if ephemeral {
            let _ = self.delete_edit(Some(pkg), &eid).await;
        }
        res
    }

    pub async fn delete_all_images(
        &self,
        package_name: Option<&str>,
        edit_id: &str,
        language: &str,
        image_type: &str,
    ) -> Result<Value> {
        let pkg = self.resolve_package_name(package_name)?;
        let url = self.api_url(&format!(
            "/androidpublisher/v3/applications/{}/edits/{}/listings/{}/{}",
            encode_path_segment(pkg),
            encode_path_segment(edit_id),
            encode_path_segment(language),
            encode_path_segment(image_type)
        ));
        self.send_json(Method::DELETE, &url, None, &[]).await
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn upload_image(
        &self,
        package_name: Option<&str>,
        edit_id: Option<&str>,
        language: &str,
        image_type: &str,
        file_path: &Path,
        replace_existing: bool,
        ai_generated_state: Option<&str>,
        commit: bool,
    ) -> Result<Value> {
        let pkg = self.resolve_package_name(package_name)?;
        let bytes = fs::read(file_path).await.with_context(|| {
            format!("Failed to read image file {}", file_path.display())
        })?;
        let mime = detect_image_mime(file_path, &bytes);
        let (eid, _) = self.resolve_write_edit(pkg, edit_id).await?;
        if replace_existing {
            let _ = self
                .delete_all_images(Some(pkg), &eid, language, image_type)
                .await?;
        }
        let token = self.auth.access_token().await?;
        let url = self.api_url(&format!(
            "/upload/androidpublisher/v3/applications/{}/edits/{}/listings/{}/{}",
            encode_path_segment(pkg),
            encode_path_segment(&eid),
            encode_path_segment(language),
            encode_path_segment(image_type)
        ));
        let mut query = vec![("uploadType", "media")];
        if let Some(state) = ai_generated_state.map(str::trim).filter(|s| !s.is_empty()) {
            query.push(("aiGeneratedState", state));
        }
        let resp = self
            .http
            .post(&url)
            .bearer_auth(token)
            .query(&query)
            .header("Content-Type", mime)
            .header("Accept", "application/json")
            .body(bytes)
            .send()
            .await
            .context("Google Play image upload request failed")?;
        let uploaded = Self::parse_response(resp).await?;
        let committed = if commit {
            Some(self.commit_edit(Some(pkg), &eid, None).await?)
        } else {
            None
        };
        Ok(json!({
            "package_name": pkg,
            "edit_id": eid,
            "language": language,
            "image_type": image_type,
            "committed": commit,
            "commit_result": committed,
            "result": uploaded,
        }))
    }

    pub async fn list_tracks(
        &self,
        package_name: Option<&str>,
        edit_id: Option<&str>,
        track: Option<&str>,
    ) -> Result<Value> {
        let pkg = self.resolve_package_name(package_name)?;
        let (eid, ephemeral) = self.resolve_read_edit(pkg, edit_id).await?;
        let path = match track.map(str::trim).filter(|s| !s.is_empty()) {
            Some(t) => format!(
                "/androidpublisher/v3/applications/{}/edits/{}/tracks/{}",
                encode_path_segment(pkg),
                encode_path_segment(&eid),
                encode_path_segment(t)
            ),
            None => format!(
                "/androidpublisher/v3/applications/{}/edits/{}/tracks",
                encode_path_segment(pkg),
                encode_path_segment(&eid)
            ),
        };
        let res = self.send_json(Method::GET, &self.api_url(&path), None, &[]).await;
        if ephemeral {
            let _ = self.delete_edit(Some(pkg), &eid).await;
        }
        res
    }

    pub async fn update_track(
        &self,
        package_name: Option<&str>,
        edit_id: Option<&str>,
        track: &str,
        releases: Value,
        commit: bool,
    ) -> Result<Value> {
        let pkg = self.resolve_package_name(package_name)?;
        let (eid, _) = self.resolve_write_edit(pkg, edit_id).await?;
        let payload = json!({
            "track": track,
            "releases": releases,
        });
        let url = self.api_url(&format!(
            "/androidpublisher/v3/applications/{}/edits/{}/tracks/{}",
            encode_path_segment(pkg),
            encode_path_segment(&eid),
            encode_path_segment(track)
        ));
        let updated = self
            .send_json(Method::PUT, &url, Some(&payload), &[])
            .await?;
        let committed = if commit {
            Some(self.commit_edit(Some(pkg), &eid, None).await?)
        } else {
            None
        };
        Ok(json!({
            "package_name": pkg,
            "edit_id": eid,
            "committed": commit,
            "commit_result": committed,
            "track": updated,
        }))
    }

    pub async fn list_bundles(
        &self,
        package_name: Option<&str>,
        edit_id: Option<&str>,
    ) -> Result<Value> {
        let pkg = self.resolve_package_name(package_name)?;
        let (eid, ephemeral) = self.resolve_read_edit(pkg, edit_id).await?;
        let url = self.api_url(&format!(
            "/androidpublisher/v3/applications/{}/edits/{}/bundles",
            encode_path_segment(pkg),
            encode_path_segment(&eid)
        ));
        let res = self.send_json(Method::GET, &url, None, &[]).await;
        if ephemeral {
            let _ = self.delete_edit(Some(pkg), &eid).await;
        }
        res
    }

    pub async fn upload_bundle(
        &self,
        package_name: Option<&str>,
        edit_id: Option<&str>,
        file_path: &Path,
        commit: bool,
    ) -> Result<Value> {
        let pkg = self.resolve_package_name(package_name)?;
        let bytes = fs::read(file_path).await.with_context(|| {
            format!("Failed to read AAB bundle file {}", file_path.display())
        })?;
        let (eid, _) = self.resolve_write_edit(pkg, edit_id).await?;
        let token = self.auth.access_token().await?;
        let url = self.api_url(&format!(
            "/upload/androidpublisher/v3/applications/{}/edits/{}/bundles",
            encode_path_segment(pkg),
            encode_path_segment(&eid)
        ));
        let resp = self
            .http
            .post(&url)
            .bearer_auth(token)
            .query(&[("uploadType", "media")])
            .header("Content-Type", "application/octet-stream")
            .header("Accept", "application/json")
            .body(bytes)
            .send()
            .await
            .context("Google Play bundle upload request failed")?;
        let bundle = Self::parse_response(resp).await?;
        let committed = if commit {
            Some(self.commit_edit(Some(pkg), &eid, None).await?)
        } else {
            None
        };
        Ok(json!({
            "package_name": pkg,
            "edit_id": eid,
            "committed": commit,
            "commit_result": committed,
            "bundle": bundle,
        }))
    }

    pub async fn list_reviews(
        &self,
        package_name: Option<&str>,
        max_results: Option<u32>,
        token: Option<&str>,
        translation_language: Option<&str>,
    ) -> Result<Value> {
        let pkg = self.resolve_package_name(package_name)?;
        let url = self.api_url(&format!(
            "/androidpublisher/v3/applications/{}/reviews",
            encode_path_segment(pkg)
        ));
        let mut owned_query: Vec<(&str, String)> = Vec::new();
        if let Some(n) = max_results {
            owned_query.push(("maxResults", n.clamp(1, 100).to_string()));
        }
        if let Some(t) = token.map(str::trim).filter(|s| !s.is_empty()) {
            owned_query.push(("token", t.to_string()));
        }
        if let Some(lang) = translation_language
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            owned_query.push(("translationLanguage", lang.to_string()));
        }
        let query: Vec<(&str, &str)> = owned_query
            .iter()
            .map(|(k, v)| (*k, v.as_str()))
            .collect();
        self.send_json(Method::GET, &url, None, &query).await
    }

    pub async fn reply_review(
        &self,
        package_name: Option<&str>,
        review_id: &str,
        reply_text: &str,
    ) -> Result<Value> {
        let pkg = self.resolve_package_name(package_name)?;
        let trimmed = reply_text.trim();
        if trimmed.is_empty() {
            bail!("reply_text cannot be empty");
        }
        if trimmed.chars().count() > 350 {
            bail!(
                "Google Play review reply exceeds 350 characters (got {})",
                trimmed.chars().count()
            );
        }
        let url = self.api_url(&format!(
            "/androidpublisher/v3/applications/{}/reviews/{}:reply",
            encode_path_segment(pkg),
            encode_path_segment(review_id)
        ));
        self.send_json(Method::POST, &url, Some(&json!({ "replyText": trimmed })), &[])
            .await
    }
}

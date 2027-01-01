use anyhow::{Context, Result, bail};
use md5::{Digest, Md5};
use reqwest::Method;
use serde::Deserialize;
use serde_json::{Value, json};
use std::path::Path;
use tokio::fs;

use crate::auth::AppStoreConnectAuth;
use crate::config::AppStoreConnectConfig;
use crate::google_play::encode_path_segment;

#[derive(Debug, Deserialize)]
struct UploadOperation {
    method: String,
    url: String,
    length: usize,
    offset: usize,
    #[serde(default, rename = "requestHeaders")]
    request_headers: Vec<UploadHeader>,
}

#[derive(Debug, Deserialize)]
struct UploadHeader {
    name: String,
    value: String,
}

pub struct AppStoreConnectClient {
    http: reqwest::Client,
    config: AppStoreConnectConfig,
    auth: AppStoreConnectAuth,
}

impl AppStoreConnectClient {
    pub fn new(config: AppStoreConnectConfig, http: reqwest::Client) -> Self {
        let auth = AppStoreConnectAuth::new(config.clone());
        Self { http, config, auth }
    }

    pub fn resolve_app_id<'a>(&'a self, override_id: Option<&'a str>) -> Result<&'a str> {
        override_id
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .or(self.config.default_app_id.as_deref())
            .ok_or_else(|| {
                anyhow::anyhow!(
                    "Missing app_id. Provide it in tool arguments or set APPLE_ASC_APP_ID."
                )
            })
    }

    pub fn default_app_id(&self) -> Option<&str> {
        self.config
            .default_app_id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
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
        let jwt = self.auth.bearer_token().await?;
        let mut req = self
            .http
            .request(method, url)
            .bearer_auth(jwt)
            .header("Accept", "application/json");
        if !query.is_empty() {
            req = req.query(query);
        }
        if let Some(payload) = body {
            req = req
                .header("Content-Type", "application/json")
                .json(payload);
        }
        let resp = req
            .send()
            .await
            .context("App Store Connect API request failed")?;
        Self::parse_response(resp).await
    }

    async fn parse_response(resp: reqwest::Response) -> Result<Value> {
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        if !status.is_success() {
            let detail = serde_json::from_str::<Value>(&text)
                .ok()
                .and_then(|v| v.get("errors").and_then(Value::as_array).cloned())
                .map(|errs| {
                    errs.iter()
                        .map(|e| {
                            let title = e.get("title").and_then(Value::as_str).unwrap_or("");
                            let detail = e.get("detail").and_then(Value::as_str).unwrap_or("");
                            format!("{title}: {detail}")
                        })
                        .collect::<Vec<_>>()
                        .join("; ")
                })
                .unwrap_or_else(|| text.chars().take(600).collect());
            bail!("App Store Connect API error ({status}): {detail}");
        }
        if text.trim().is_empty() {
            return Ok(json!({}));
        }
        serde_json::from_str(&text)
            .with_context(|| format!("Failed to parse App Store Connect JSON response: {text}"))
    }

    pub async fn list_apps(
        &self,
        bundle_id: Option<&str>,
        name: Option<&str>,
        sku: Option<&str>,
        limit: Option<u32>,
    ) -> Result<Value> {
        let mut owned_query: Vec<(&str, String)> = Vec::new();
        if let Some(v) = bundle_id.map(str::trim).filter(|s| !s.is_empty()) {
            owned_query.push(("filter[bundleId]", v.to_string()));
        }
        if let Some(v) = name.map(str::trim).filter(|s| !s.is_empty()) {
            owned_query.push(("filter[name]", v.to_string()));
        }
        if let Some(v) = sku.map(str::trim).filter(|s| !s.is_empty()) {
            owned_query.push(("filter[sku]", v.to_string()));
        }
        if let Some(n) = limit {
            owned_query.push(("limit", n.clamp(1, 200).to_string()));
        }
        let query: Vec<(&str, &str)> = owned_query.iter().map(|(k, v)| (*k, v.as_str())).collect();
        self.send_json(Method::GET, &self.api_url("/v1/apps"), None, &query)
            .await
    }

    pub async fn get_app(&self, app_id: Option<&str>) -> Result<Value> {
        let id = self.resolve_app_id(app_id)?;
        let url = self.api_url(&format!("/v1/apps/{}", encode_path_segment(id)));
        self.send_json(
            Method::GET,
            &url,
            None,
            &[("include", "appStoreVersions,appInfos")],
        )
        .await
    }

    pub async fn list_versions(
        &self,
        app_id: Option<&str>,
        platform: Option<&str>,
        state: Option<&str>,
        limit: Option<u32>,
    ) -> Result<Value> {
        let id = self.resolve_app_id(app_id)?;
        let url = self.api_url(&format!(
            "/v1/apps/{}/appStoreVersions",
            encode_path_segment(id)
        ));
        let mut owned_query: Vec<(&str, String)> = Vec::new();
        if let Some(v) = platform.map(str::trim).filter(|s| !s.is_empty()) {
            owned_query.push(("filter[platform]", v.to_string()));
        }
        if let Some(v) = state.map(str::trim).filter(|s| !s.is_empty()) {
            owned_query.push(("filter[appStoreState]", v.to_string()));
        }
        if let Some(n) = limit {
            owned_query.push(("limit", n.clamp(1, 200).to_string()));
        }
        let query: Vec<(&str, &str)> = owned_query.iter().map(|(k, v)| (*k, v.as_str())).collect();
        self.send_json(Method::GET, &url, None, &query).await
    }

    pub async fn create_version(
        &self,
        app_id: Option<&str>,
        version_string: &str,
        platform: &str,
        release_type: Option<&str>,
        copyright: Option<&str>,
    ) -> Result<Value> {
        let id = self.resolve_app_id(app_id)?;
        let mut attributes = serde_json::Map::new();
        attributes.insert("platform".to_string(), json!(platform));
        attributes.insert("versionString".to_string(), json!(version_string));
        if let Some(v) = release_type.map(str::trim).filter(|s| !s.is_empty()) {
            attributes.insert("releaseType".to_string(), json!(v));
        }
        if let Some(v) = copyright.map(str::trim).filter(|s| !s.is_empty()) {
            attributes.insert("copyright".to_string(), json!(v));
        }
        let payload = json!({
            "data": {
                "type": "appStoreVersions",
                "attributes": attributes,
                "relationships": {
                    "app": {
                        "data": { "type": "apps", "id": id }
                    }
                }
            }
        });
        self.send_json(
            Method::POST,
            &self.api_url("/v1/appStoreVersions"),
            Some(&payload),
            &[],
        )
        .await
    }

    pub async fn list_version_localizations(&self, version_id: &str) -> Result<Value> {
        let url = self.api_url(&format!(
            "/v1/appStoreVersions/{}/appStoreVersionLocalizations",
            encode_path_segment(version_id)
        ));
        self.send_json(Method::GET, &url, None, &[]).await
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn upsert_version_localization(
        &self,
        localization_id: Option<&str>,
        version_id: Option<&str>,
        locale: Option<&str>,
        description: Option<&str>,
        keywords: Option<&str>,
        promotional_text: Option<&str>,
        whats_new: Option<&str>,
        marketing_url: Option<&str>,
        support_url: Option<&str>,
    ) -> Result<Value> {
        let mut attributes = serde_json::Map::new();
        if let Some(v) = description {
            attributes.insert("description".to_string(), json!(v));
        }
        if let Some(v) = keywords {
            attributes.insert("keywords".to_string(), json!(v));
        }
        if let Some(v) = promotional_text {
            attributes.insert("promotionalText".to_string(), json!(v));
        }
        if let Some(v) = whats_new {
            attributes.insert("whatsNew".to_string(), json!(v));
        }
        if let Some(v) = marketing_url {
            attributes.insert("marketingUrl".to_string(), json!(v));
        }
        if let Some(v) = support_url {
            attributes.insert("supportUrl".to_string(), json!(v));
        }

        let target_id = if let Some(id) = localization_id.map(str::trim).filter(|s| !s.is_empty()) {
            Some(id.to_string())
        } else {
            let vid = version_id.map(str::trim).filter(|s| !s.is_empty()).ok_or_else(|| {
                anyhow::anyhow!(
                    "Provide either localization_id, or both version_id and locale"
                )
            })?;
            let loc = locale.map(str::trim).filter(|s| !s.is_empty()).ok_or_else(|| {
                anyhow::anyhow!("locale is required when localization_id is omitted")
            })?;
            let existing = self.list_version_localizations(vid).await?;
            existing
                .get("data")
                .and_then(Value::as_array)
                .and_then(|arr| {
                    arr.iter().find(|item| {
                        item.get("attributes")
                            .and_then(|a| a.get("locale"))
                            .and_then(Value::as_str)
                            == Some(loc)
                    })
                })
                .and_then(|item| item.get("id").and_then(Value::as_str))
                .map(ToString::to_string)
        };

        if let Some(id) = target_id {
            let url = self.api_url(&format!(
                "/v1/appStoreVersionLocalizations/{}",
                encode_path_segment(&id)
            ));
            let payload = json!({
                "data": {
                    "type": "appStoreVersionLocalizations",
                    "id": id,
                    "attributes": attributes,
                }
            });
            self.send_json(Method::PATCH, &url, Some(&payload), &[])
                .await
        } else {
            let vid = version_id.unwrap().trim();
            let loc = locale.unwrap().trim();
            attributes.insert("locale".to_string(), json!(loc));
            let payload = json!({
                "data": {
                    "type": "appStoreVersionLocalizations",
                    "attributes": attributes,
                    "relationships": {
                        "appStoreVersion": {
                            "data": { "type": "appStoreVersions", "id": vid }
                        }
                    }
                }
            });
            self.send_json(
                Method::POST,
                &self.api_url("/v1/appStoreVersionLocalizations"),
                Some(&payload),
                &[],
            )
            .await
        }
    }

    pub async fn resolve_app_info_id(
        &self,
        app_id: Option<&str>,
        app_info_id: Option<&str>,
    ) -> Result<String> {
        if let Some(id) = app_info_id.map(str::trim).filter(|s| !s.is_empty()) {
            return Ok(id.to_string());
        }
        let aid = self.resolve_app_id(app_id)?;
        let url = self.api_url(&format!(
            "/v1/apps/{}/appInfos",
            encode_path_segment(aid)
        ));
        let infos = self.send_json(Method::GET, &url, None, &[]).await?;
        let arr = infos
            .get("data")
            .and_then(Value::as_array)
            .ok_or_else(|| anyhow::anyhow!("No appInfos found for app {aid}"))?;
        let editable = arr.iter().find(|item| {
            let state = item
                .get("attributes")
                .and_then(|a| a.get("appStoreState"))
                .and_then(Value::as_str)
                .unwrap_or("");
            matches!(
                state,
                "PREPARE_FOR_SUBMISSION"
                    | "DEVELOPER_REJECTED"
                    | "REJECTED"
                    | "METADATA_REJECTED"
                    | "WAITING_FOR_REVIEW"
            )
        });
        editable
            .or_else(|| arr.first())
            .and_then(|item| item.get("id").and_then(Value::as_str))
            .map(ToString::to_string)
            .ok_or_else(|| anyhow::anyhow!("No appInfos found for app {aid}"))
    }

    pub async fn list_app_info_localizations(
        &self,
        app_id: Option<&str>,
        app_info_id: Option<&str>,
    ) -> Result<Value> {
        let info_id = self.resolve_app_info_id(app_id, app_info_id).await?;
        let url = self.api_url(&format!(
            "/v1/appInfos/{}/appInfoLocalizations",
            encode_path_segment(&info_id)
        ));
        self.send_json(Method::GET, &url, None, &[]).await
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn upsert_app_info_localization(
        &self,
        app_id: Option<&str>,
        app_info_id: Option<&str>,
        locale: &str,
        name: Option<&str>,
        subtitle: Option<&str>,
        privacy_policy_url: Option<&str>,
        privacy_choices_url: Option<&str>,
    ) -> Result<Value> {
        let info_id = self.resolve_app_info_id(app_id, app_info_id).await?;
        let existing = self
            .list_app_info_localizations(app_id, Some(&info_id))
            .await?;
        let loc_trimmed = locale.trim();
        let existing_id = existing
            .get("data")
            .and_then(Value::as_array)
            .and_then(|arr| {
                arr.iter().find(|item| {
                    item.get("attributes")
                        .and_then(|a| a.get("locale"))
                        .and_then(Value::as_str)
                        == Some(loc_trimmed)
                })
            })
            .and_then(|item| item.get("id").and_then(Value::as_str))
            .map(ToString::to_string);
        if let Some(id) = existing_id {
            return self
                .update_app_info_localization(
                    &id,
                    name,
                    subtitle,
                    privacy_policy_url,
                    privacy_choices_url,
                )
                .await;
        }
        let mut attributes = serde_json::Map::new();
        attributes.insert("locale".to_string(), json!(loc_trimmed));
        if let Some(v) = name {
            attributes.insert("name".to_string(), json!(v));
        }
        if let Some(v) = subtitle {
            attributes.insert("subtitle".to_string(), json!(v));
        }
        if let Some(v) = privacy_policy_url {
            attributes.insert("privacyPolicyUrl".to_string(), json!(v));
        }
        if let Some(v) = privacy_choices_url {
            attributes.insert("privacyChoicesUrl".to_string(), json!(v));
        }
        let payload = json!({
            "data": {
                "type": "appInfoLocalizations",
                "attributes": attributes,
                "relationships": {
                    "appInfo": {
                        "data": { "type": "appInfos", "id": info_id }
                    }
                }
            }
        });
        self.send_json(
            Method::POST,
            &self.api_url("/v1/appInfoLocalizations"),
            Some(&payload),
            &[],
        )
        .await
    }

    pub async fn update_app_info_localization(
        &self,
        localization_id: &str,
        name: Option<&str>,
        subtitle: Option<&str>,
        privacy_policy_url: Option<&str>,
        privacy_choices_url: Option<&str>,
    ) -> Result<Value> {
        let mut attributes = serde_json::Map::new();
        if let Some(v) = name {
            attributes.insert("name".to_string(), json!(v));
        }
        if let Some(v) = subtitle {
            attributes.insert("subtitle".to_string(), json!(v));
        }
        if let Some(v) = privacy_policy_url {
            attributes.insert("privacyPolicyUrl".to_string(), json!(v));
        }
        if let Some(v) = privacy_choices_url {
            attributes.insert("privacyChoicesUrl".to_string(), json!(v));
        }
        let url = self.api_url(&format!(
            "/v1/appInfoLocalizations/{}",
            encode_path_segment(localization_id)
        ));
        let payload = json!({
            "data": {
                "type": "appInfoLocalizations",
                "id": localization_id,
                "attributes": attributes,
            }
        });
        self.send_json(Method::PATCH, &url, Some(&payload), &[])
            .await
    }

    pub async fn list_screenshot_sets(&self, version_localization_id: &str) -> Result<Value> {
        let url = self.api_url(&format!(
            "/v1/appStoreVersionLocalizations/{}/appScreenshotSets",
            encode_path_segment(version_localization_id)
        ));
        self.send_json(
            Method::GET,
            &url,
            None,
            &[("include", "appScreenshots")],
        )
        .await
    }

    pub async fn ensure_screenshot_set(
        &self,
        version_localization_id: &str,
        display_type: &str,
    ) -> Result<(String, Vec<String>)> {
        let sets = self.list_screenshot_sets(version_localization_id).await?;
        if let Some(existing) = sets.get("data").and_then(Value::as_array).and_then(|arr| {
            arr.iter().find(|s| {
                s.get("attributes")
                    .and_then(|a| a.get("screenshotDisplayType"))
                    .and_then(Value::as_str)
                    == Some(display_type)
            })
        }) {
            let set_id = existing
                .get("id")
                .and_then(Value::as_str)
                .ok_or_else(|| anyhow::anyhow!("Screenshot set missing id"))?
                .to_string();
            let shot_ids = existing
                .get("relationships")
                .and_then(|r| r.get("appScreenshots"))
                .and_then(|a| a.get("data"))
                .and_then(Value::as_array)
                .map(|items| {
                    items
                        .iter()
                        .filter_map(|i| i.get("id").and_then(Value::as_str).map(ToString::to_string))
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            return Ok((set_id, shot_ids));
        }

        let payload = json!({
            "data": {
                "type": "appScreenshotSets",
                "attributes": {
                    "screenshotDisplayType": display_type
                },
                "relationships": {
                    "appStoreVersionLocalization": {
                        "data": {
                            "type": "appStoreVersionLocalizations",
                            "id": version_localization_id
                        }
                    }
                }
            }
        });
        let created = self
            .send_json(
                Method::POST,
                &self.api_url("/v1/appScreenshotSets"),
                Some(&payload),
                &[],
            )
            .await?;
        let set_id = created
            .get("data")
            .and_then(|d| d.get("id"))
            .and_then(Value::as_str)
            .ok_or_else(|| anyhow::anyhow!("Created appScreenshotSet response missing id"))?
            .to_string();
        Ok((set_id, Vec::new()))
    }

    pub async fn delete_screenshot(&self, screenshot_id: &str) -> Result<Value> {
        let url = self.api_url(&format!(
            "/v1/appScreenshots/{}",
            encode_path_segment(screenshot_id)
        ));
        self.send_json(Method::DELETE, &url, None, &[]).await
    }

    /// Executes Apple's 3-step screenshot upload flow:
    /// 1. Reserve slot (`POST /v1/appScreenshots`)
    /// 2. Upload each chunk to pre-signed `uploadOperations` URLs WITHOUT Bearer auth
    /// 3. Commit upload (`PATCH /v1/appScreenshots/{id}` with MD5 `sourceFileChecksum`)
    pub async fn upload_screenshot(
        &self,
        version_localization_id: &str,
        display_type: &str,
        file_path: &Path,
        replace_existing: bool,
    ) -> Result<Value> {
        let (set_id, existing_shot_ids) = self
            .ensure_screenshot_set(version_localization_id, display_type)
            .await?;
        if replace_existing {
            for sid in existing_shot_ids {
                let _ = self.delete_screenshot(&sid).await?;
            }
        }
        self.upload_screenshot_to_set(&set_id, display_type, file_path)
            .await
    }

    pub async fn upload_screenshot_to_set(
        &self,
        set_id: &str,
        display_type: &str,
        file_path: &Path,
    ) -> Result<Value> {
        let bytes = fs::read(file_path).await.with_context(|| {
            format!("Failed to read screenshot file {}", file_path.display())
        })?;
        let file_name = file_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("screenshot.png");
        let file_size = bytes.len();
        let md5_hex = hex::encode(Md5::digest(&bytes));

        // Step 1: Reserve
        let reserve_payload = json!({
            "data": {
                "type": "appScreenshots",
                "attributes": {
                    "fileName": file_name,
                    "fileSize": file_size,
                },
                "relationships": {
                    "appScreenshotSet": {
                        "data": {
                            "type": "appScreenshotSets",
                            "id": set_id
                        }
                    }
                }
            }
        });
        let reserved = self
            .send_json(
                Method::POST,
                &self.api_url("/v1/appScreenshots"),
                Some(&reserve_payload),
                &[],
            )
            .await?;
        let screenshot_id = reserved
            .get("data")
            .and_then(|d| d.get("id"))
            .and_then(Value::as_str)
            .ok_or_else(|| anyhow::anyhow!("App Store screenshot reservation missing id"))?
            .to_string();
        let ops_val = reserved
            .get("data")
            .and_then(|d| d.get("attributes"))
            .and_then(|a| a.get("uploadOperations"))
            .cloned()
            .unwrap_or_else(|| json!([]));
        let operations: Vec<UploadOperation> = serde_json::from_value(ops_val)
            .context("Failed to parse uploadOperations from App Store reservation")?;

        // Step 2: Upload chunks to pre-signed URLs (MUST NOT include Apple Bearer JWT)
        for op in &operations {
            let end = op
                .offset
                .checked_add(op.length)
                .ok_or_else(|| anyhow::anyhow!("uploadOperation offset+length overflow"))?;
            if end > bytes.len() {
                bail!(
                    "uploadOperation range {}..{} exceeds file size {}",
                    op.offset,
                    end,
                    bytes.len()
                );
            }
            let chunk = bytes[op.offset..end].to_vec();
            let method = Method::from_bytes(op.method.as_bytes())
                .with_context(|| format!("Invalid uploadOperation HTTP method: {}", op.method))?;
            let mut req = self.http.request(method, &op.url).body(chunk);
            for hdr in &op.request_headers {
                // Ensure we never forward an Authorization header even if malformed data appears.
                if hdr.name.eq_ignore_ascii_case("authorization") {
                    continue;
                }
                req = req.header(&hdr.name, &hdr.value);
            }
            let resp = req
                .send()
                .await
                .with_context(|| format!("App Store chunk upload failed for {file_name}"))?;
            if !resp.status().is_success() {
                let status = resp.status();
                let body = resp.text().await.unwrap_or_default();
                bail!("App Store chunk upload error ({status}): {body}");
            }
        }

        // Step 3: Commit with MD5 checksum
        let commit_payload = json!({
            "data": {
                "type": "appScreenshots",
                "id": screenshot_id,
                "attributes": {
                    "uploaded": true,
                    "sourceFileChecksum": md5_hex,
                }
            }
        });
        let commit_url = self.api_url(&format!(
            "/v1/appScreenshots/{}",
            encode_path_segment(&screenshot_id)
        ));
        let committed = self
            .send_json(Method::PATCH, &commit_url, Some(&commit_payload), &[])
            .await?;

        Ok(json!({
            "screenshot_set_id": set_id,
            "screenshot_id": screenshot_id,
            "display_type": display_type,
            "file_name": file_name,
            "file_size": file_size,
            "source_file_checksum_md5": md5_hex,
            "operations_executed": operations.len(),
            "committed": committed,
        }))
    }

    pub async fn list_builds(
        &self,
        app_id: Option<&str>,
        version: Option<&str>,
        processing_state: Option<&str>,
        limit: Option<u32>,
    ) -> Result<Value> {
        let mut owned_query: Vec<(&str, String)> = Vec::new();
        if let Some(id) = app_id
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .or(self.config.default_app_id.as_deref())
        {
            owned_query.push(("filter[app]", id.to_string()));
        }
        if let Some(v) = version.map(str::trim).filter(|s| !s.is_empty()) {
            owned_query.push(("filter[version]", v.to_string()));
        }
        if let Some(s) = processing_state.map(str::trim).filter(|s| !s.is_empty()) {
            owned_query.push(("filter[processingState]", s.to_string()));
        }
        if let Some(n) = limit {
            owned_query.push(("limit", n.clamp(1, 200).to_string()));
        }
        let query: Vec<(&str, &str)> = owned_query.iter().map(|(k, v)| (*k, v.as_str())).collect();
        self.send_json(Method::GET, &self.api_url("/v1/builds"), None, &query)
            .await
    }

    pub async fn attach_build_to_version(&self, version_id: &str, build_id: &str) -> Result<Value> {
        let url = self.api_url(&format!(
            "/v1/appStoreVersions/{}/relationships/build",
            encode_path_segment(version_id)
        ));
        let payload = json!({
            "data": {
                "type": "builds",
                "id": build_id,
            }
        });
        let res = self
            .send_json(Method::PATCH, &url, Some(&payload), &[])
            .await?;
        Ok(json!({
            "version_id": version_id,
            "build_id": build_id,
            "attached": true,
            "response": res,
        }))
    }

    pub async fn list_beta_groups(&self, app_id: Option<&str>, limit: Option<u32>) -> Result<Value> {
        let id = self.resolve_app_id(app_id)?;
        let url = self.api_url(&format!(
            "/v1/apps/{}/betaGroups",
            encode_path_segment(id)
        ));
        let mut owned_query: Vec<(&str, String)> = Vec::new();
        if let Some(n) = limit {
            owned_query.push(("limit", n.clamp(1, 200).to_string()));
        }
        let query: Vec<(&str, &str)> = owned_query.iter().map(|(k, v)| (*k, v.as_str())).collect();
        self.send_json(Method::GET, &url, None, &query).await
    }

    pub async fn list_customer_reviews(
        &self,
        app_id: Option<&str>,
        rating: Option<u8>,
        territory: Option<&str>,
        sort: Option<&str>,
        limit: Option<u32>,
    ) -> Result<Value> {
        let id = self.resolve_app_id(app_id)?;
        let url = self.api_url(&format!(
            "/v1/apps/{}/customerReviews",
            encode_path_segment(id)
        ));
        let mut owned_query: Vec<(&str, String)> =
            vec![("include", "response".to_string())];
        if let Some(r) = rating {
            owned_query.push(("filter[rating]", r.clamp(1, 5).to_string()));
        }
        if let Some(t) = territory.map(str::trim).filter(|s| !s.is_empty()) {
            owned_query.push(("filter[territory]", t.to_string()));
        }
        if let Some(s) = sort.map(str::trim).filter(|s| !s.is_empty()) {
            owned_query.push(("sort", s.to_string()));
        }
        if let Some(n) = limit {
            owned_query.push(("limit", n.clamp(1, 200).to_string()));
        }
        let query: Vec<(&str, &str)> = owned_query.iter().map(|(k, v)| (*k, v.as_str())).collect();
        self.send_json(Method::GET, &url, None, &query).await
    }

    pub async fn reply_customer_review(
        &self,
        review_id: &str,
        response_body: &str,
    ) -> Result<Value> {
        let trimmed = response_body.trim();
        if trimmed.is_empty() {
            bail!("response_body cannot be empty");
        }
        let payload = json!({
            "data": {
                "type": "customerReviewResponses",
                "attributes": {
                    "responseBody": trimmed,
                },
                "relationships": {
                    "review": {
                        "data": {
                            "type": "customerReviews",
                            "id": review_id,
                        }
                    }
                }
            }
        });
        self.send_json(
            Method::POST,
            &self.api_url("/v1/customerReviewResponses"),
            Some(&payload),
            &[],
        )
        .await
    }

    pub async fn submit_for_review(
        &self,
        app_id: Option<&str>,
        version_id: &str,
        platform: &str,
        confirm_submit: bool,
    ) -> Result<Value> {
        let id = self.resolve_app_id(app_id)?;
        // 1. Create reviewSubmission
        let create_sub_payload = json!({
            "data": {
                "type": "reviewSubmissions",
                "attributes": {
                    "platform": platform,
                },
                "relationships": {
                    "app": {
                        "data": { "type": "apps", "id": id }
                    }
                }
            }
        });
        let submission = self
            .send_json(
                Method::POST,
                &self.api_url("/v1/reviewSubmissions"),
                Some(&create_sub_payload),
                &[],
            )
            .await?;
        let submission_id = submission
            .get("data")
            .and_then(|d| d.get("id"))
            .and_then(Value::as_str)
            .ok_or_else(|| anyhow::anyhow!("reviewSubmissions response missing id"))?
            .to_string();

        // 2. Attach appStoreVersion as a reviewSubmissionItem
        let item_payload = json!({
            "data": {
                "type": "reviewSubmissionItems",
                "relationships": {
                    "reviewSubmission": {
                        "data": { "type": "reviewSubmissions", "id": submission_id }
                    },
                    "appStoreVersion": {
                        "data": { "type": "appStoreVersions", "id": version_id }
                    }
                }
            }
        });
        let item = self
            .send_json(
                Method::POST,
                &self.api_url("/v1/reviewSubmissionItems"),
                Some(&item_payload),
                &[],
            )
            .await?;

        // 3. Submit only when explicitly confirmed
        if !confirm_submit {
            return Ok(json!({
                "submission_id": submission_id,
                "version_id": version_id,
                "platform": platform,
                "submitted": false,
                "item": item,
                "message": "Draft review submission created with version attached. Re-run with confirm_submit=true to submit to Apple App Review."
            }));
        }

        let submit_payload = json!({
            "data": {
                "type": "reviewSubmissions",
                "id": submission_id,
                "attributes": {
                    "submitted": true
                }
            }
        });
        let patch_url = self.api_url(&format!(
            "/v1/reviewSubmissions/{}",
            encode_path_segment(&submission_id)
        ));
        let final_sub = self
            .send_json(Method::PATCH, &patch_url, Some(&submit_payload), &[])
            .await?;
        Ok(json!({
            "submission_id": submission_id,
            "version_id": version_id,
            "platform": platform,
            "submitted": true,
            "submission": final_sub,
        }))
    }
}

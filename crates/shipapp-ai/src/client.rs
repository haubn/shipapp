use anyhow::{Context, Result, bail};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use std::time::{Duration, Instant};

use crate::config::{AiConfig, AiProviderKind};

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

#[derive(Clone)]
pub struct AiClient {
    http: reqwest::Client,
    config: AiConfig,
}

impl AiClient {
    pub fn new(mut config: AiConfig) -> Self {
        config.normalize();
        let http = reqwest::Client::builder()
            .user_agent(concat!("shipapp-ai/", env!("CARGO_PKG_VERSION")))
            .timeout(Duration::from_secs(120))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        Self { http, config }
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
        self.ensure_text_key()?;
        match self.config.provider {
            AiProviderKind::OpenAi | AiProviderKind::OpenAiCompatible => {
                self.chat_openai(system, user, expect_json).await
            }
            AiProviderKind::Gemini => self.chat_gemini(system, user, expect_json).await,
            AiProviderKind::Claude => self.chat_claude(system, user).await,
            AiProviderKind::Ollama => self.chat_ollama(system, user, expect_json).await,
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
        if self.config.provider == AiProviderKind::Ollama {
            let url = format!("{}/api/tags", self.config.base_url);
            let mut req = self.http.get(&url);
            if !self.config.api_key.is_empty() {
                req = req.bearer_auth(&self.config.api_key);
            }
            let resp = req
                .send()
                .await
                .with_context(|| format!("Failed to reach Ollama at {url}"))?;
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            if !status.is_success() {
                bail!("Ollama check failed ({status}): {}", short_body(&text));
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
            .chat("You are a connectivity check. Reply briefly.", "Reply with OK.", false)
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

    async fn chat_openai(&self, system: &str, user: &str, expect_json: bool) -> Result<String> {
        let url = format!("{}/chat/completions", self.config.base_url);
        let mut payload = json!({
            "model": self.config.model,
            "temperature": self.config.temperature,
            "messages": [
                { "role": "system", "content": system },
                { "role": "user", "content": user }
            ]
        });
        if expect_json {
            payload["response_format"] = json!({ "type": "json_object" });
        }

        let (status, text) = self.post_openai_chat(&url, &payload).await?;
        // Fallback if an OpenAI-compatible provider rejects response_format.
        let (status, text) = if expect_json
            && status.as_u16() == 400
            && text.to_ascii_lowercase().contains("response_format")
        {
            if let Some(obj) = payload.as_object_mut() {
                obj.remove("response_format");
            }
            self.post_openai_chat(&url, &payload).await?
        } else {
            (status, text)
        };

        if !status.is_success() {
            bail!(
                "{} API error ({status}): {}",
                self.config.provider.label(),
                short_error_message(&text)
            );
        }
        let parsed: Value =
            serde_json::from_str(&text).context("Invalid JSON from OpenAI chat API")?;
        parsed["choices"][0]["message"]["content"]
            .as_str()
            .map(ToString::to_string)
            .ok_or_else(|| anyhow::anyhow!("OpenAI response missing choices[0].message.content"))
    }

    async fn post_openai_chat(
        &self,
        url: &str,
        payload: &Value,
    ) -> Result<(reqwest::StatusCode, String)> {
        let mut req = self
            .http
            .post(url)
            .header("Accept", "application/json")
            .json(payload);
        if !self.config.api_key.is_empty() {
            req = req.bearer_auth(&self.config.api_key);
        }
        let resp = req
            .send()
            .await
            .with_context(|| format!("Failed to call {}", self.config.provider.label()))?;
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        Ok((status, text))
    }

    async fn chat_gemini(&self, system: &str, user: &str, expect_json: bool) -> Result<String> {
        let url = format!(
            "{}/models/{}:generateContent",
            self.config.base_url, self.config.model
        );
        let mut gen_cfg = json!({
            "temperature": self.config.temperature,
        });
        if expect_json {
            gen_cfg["responseMimeType"] = json!("application/json");
        }
        let payload = json!({
            "system_instruction": {
                "parts": [{ "text": system }]
            },
            "contents": [{
                "role": "user",
                "parts": [{ "text": user }]
            }],
            "generationConfig": gen_cfg,
        });
        let resp = self
            .http
            .post(&url)
            .header("x-goog-api-key", &self.config.api_key)
            .header("Accept", "application/json")
            .json(&payload)
            .send()
            .await
            .context("Failed to call Gemini API")?;
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        if !status.is_success() {
            bail!("Gemini API error ({status}): {}", short_error_message(&text));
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
        Ok(out)
    }

    async fn chat_claude(&self, system: &str, user: &str) -> Result<String> {
        let url = format!("{}/messages", self.config.base_url);
        let payload = json!({
            "model": self.config.model,
            "max_tokens": 4096,
            "temperature": self.config.temperature,
            "system": system,
            "messages": [
                { "role": "user", "content": user }
            ]
        });
        let resp = self
            .http
            .post(&url)
            .header("x-api-key", &self.config.api_key)
            .header("anthropic-version", "2023-06-01")
            .header("Accept", "application/json")
            .json(&payload)
            .send()
            .await
            .context("Failed to call Anthropic Claude API")?;
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        if !status.is_success() {
            bail!("Claude API error ({status}): {}", short_error_message(&text));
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
        Ok(out)
    }

    async fn chat_ollama(&self, system: &str, user: &str, expect_json: bool) -> Result<String> {
        let url = format!("{}/api/chat", self.config.base_url);
        let mut payload = json!({
            "model": self.config.model,
            "stream": false,
            "options": {
                "temperature": self.config.temperature,
            },
            "messages": [
                { "role": "system", "content": system },
                { "role": "user", "content": user }
            ]
        });
        if expect_json {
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
        let resp = req.send().await.context("Failed to call Ollama API")?;
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        if !status.is_success() {
            bail!("Ollama API error ({status}): {}", short_error_message(&text));
        }
        let parsed: Value =
            serde_json::from_str(&text).context("Invalid JSON from Ollama API")?;
        parsed["message"]["content"]
            .as_str()
            .map(ToString::to_string)
            .ok_or_else(|| anyhow::anyhow!("Ollama response missing message.content"))
    }

    pub async fn generate_image(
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
            .context("Failed to call OpenAI Images API")?;
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        if !status.is_success() {
            bail!(
                "OpenAI Images API error ({status}): {}",
                short_error_message(&text)
            );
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
                .context("Failed to download generated image URL")?;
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
                .context("Failed to call Gemini Imagen API")?;
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            if !status.is_success() {
                bail!(
                    "Gemini Imagen API error ({status}): {}",
                    short_error_message(&text)
                );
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
            .context("Failed to call Gemini image generation API")?;
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        if !status.is_success() {
            bail!(
                "Gemini image generation error ({status}): {}",
                short_error_message(&text)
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

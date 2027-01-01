use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};
use shipapp_ai::{
    AiClient, AiConfig, AiProviderKind, AsoCopyRequest, DesignSuggestRequest, ImageAspect,
    ImageTargetKind, LocalizedPackRequest, OptimizeMetadataRequest, ReviewInput,
    StoreListingDraft, apply_aso_copy_to_project, apply_design_suggestion_to_project,
    apply_localized_pack_to_project, apply_translations_to_project, draft_review_replies,
    expand_locale_selector, generate_aso_copy, generate_localized_store_pack,
    generate_store_image, load_ai_config_from_path, optimize_store_metadata,
    sanitize_store_listing, save_ai_config_to_path, suggest_design_plan,
    translate_project_locales,
};
use shipapp_core::{DeviceTarget, RenderEngine, ShipProject, built_in_templates};
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::Mutex;

fn run_async<F: std::future::Future<Output = ()>>(fut: F) {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(fut);
}

fn minimal_png_b64() -> &'static str {
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg=="
}

fn unique_temp_path(name: &str) -> std::path::PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!("shipapp_ai_test_{name}_{nanos}"))
}

#[derive(Debug, Clone)]
struct RecordedReq {
    method: String,
    path_and_query: String,
    headers: HashMap<String, String>,
    body: String,
}

async fn spawn_mock_http<F>(handler: F) -> (String, Arc<Mutex<Vec<RecordedReq>>>)
where
    F: Fn(&RecordedReq) -> (u16, String) + Send + Sync + 'static,
{
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let base_url = format!("http://127.0.0.1:{}", addr.port());
    let recorded = Arc::new(Mutex::new(Vec::new()));
    let recorded_c = recorded.clone();
    let handler = Arc::new(handler);

    tokio::spawn(async move {
        loop {
            let Ok((mut stream, _)) = listener.accept().await else {
                break;
            };
            let rec = recorded_c.clone();
            let h = handler.clone();
            tokio::spawn(async move {
                let mut buf = vec![0u8; 65536];
                let mut total = 0usize;
                let header_end = loop {
                    if total >= buf.len() {
                        buf.resize(buf.len() * 2, 0);
                    }
                    let Ok(n) = stream.read(&mut buf[total..]).await else {
                        return;
                    };
                    if n == 0 {
                        return;
                    }
                    total += n;
                    if let Some(pos) = buf[..total].windows(4).position(|w| w == b"\r\n\r\n") {
                        break pos + 4;
                    }
                };
                let head = String::from_utf8_lossy(&buf[..header_end]).to_string();
                let mut lines = head.split("\r\n");
                let req_line = lines.next().unwrap_or("");
                let mut parts = req_line.split_whitespace();
                let method = parts.next().unwrap_or("").to_string();
                let path_and_query = parts.next().unwrap_or("").to_string();
                let mut headers = HashMap::new();
                let mut content_length = 0usize;
                for line in lines {
                    if let Some((k, v)) = line.split_once(':') {
                        let key = k.trim().to_ascii_lowercase();
                        let val = v.trim().to_string();
                        if key == "content-length" {
                            content_length = val.parse().unwrap_or(0);
                        }
                        headers.insert(key, val);
                    }
                }
                let mut body = buf[header_end..total].to_vec();
                while body.len() < content_length {
                    let mut tmp = vec![0u8; (content_length - body.len()).min(8192)];
                    let Ok(n) = stream.read(&mut tmp).await else {
                        return;
                    };
                    if n == 0 {
                        break;
                    }
                    body.extend_from_slice(&tmp[..n]);
                }
                body.truncate(content_length);
                let req = RecordedReq {
                    method,
                    path_and_query,
                    headers,
                    body: String::from_utf8_lossy(&body).to_string(),
                };
                rec.lock().await.push(req.clone());
                let (status, resp_body) = h(&req);
                let reason = match status {
                    200 => "OK",
                    400 => "Bad Request",
                    _ => "OK",
                };
                let resp = format!(
                    "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{resp_body}",
                    resp_body.len()
                );
                let _ = stream.write_all(resp.as_bytes()).await;
            });
        }
    });
    (base_url, recorded)
}

async fn spawn_mock_http_with_headers<F>(handler: F) -> (String, Arc<Mutex<Vec<RecordedReq>>>)
where
    F: Fn(&RecordedReq) -> (u16, Vec<(&'static str, String)>, String) + Send + Sync + 'static,
{
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let base_url = format!("http://127.0.0.1:{}", addr.port());
    let recorded = Arc::new(Mutex::new(Vec::new()));
    let recorded_c = recorded.clone();
    let handler = Arc::new(handler);

    tokio::spawn(async move {
        loop {
            let Ok((mut stream, _)) = listener.accept().await else {
                break;
            };
            let rec = recorded_c.clone();
            let h = handler.clone();
            tokio::spawn(async move {
                let mut buf = vec![0u8; 65536];
                let mut total = 0usize;
                let header_end = loop {
                    if total >= buf.len() {
                        buf.resize(buf.len() * 2, 0);
                    }
                    let Ok(n) = stream.read(&mut buf[total..]).await else {
                        return;
                    };
                    if n == 0 {
                        return;
                    }
                    total += n;
                    if let Some(pos) = buf[..total].windows(4).position(|w| w == b"\r\n\r\n") {
                        break pos + 4;
                    }
                };
                let head = String::from_utf8_lossy(&buf[..header_end]).to_string();
                let mut lines = head.split("\r\n");
                let req_line = lines.next().unwrap_or("");
                let mut parts = req_line.split_whitespace();
                let method = parts.next().unwrap_or("").to_string();
                let path_and_query = parts.next().unwrap_or("").to_string();
                let mut headers = HashMap::new();
                let mut content_length = 0usize;
                for line in lines {
                    if let Some((k, v)) = line.split_once(':') {
                        let key = k.trim().to_ascii_lowercase();
                        let val = v.trim().to_string();
                        if key == "content-length" {
                            content_length = val.parse().unwrap_or(0);
                        }
                        headers.insert(key, val);
                    }
                }
                let mut body = buf[header_end..total].to_vec();
                while body.len() < content_length {
                    let mut tmp = vec![0u8; (content_length - body.len()).min(8192)];
                    let Ok(n) = stream.read(&mut tmp).await else {
                        return;
                    };
                    if n == 0 {
                        break;
                    }
                    body.extend_from_slice(&tmp[..n]);
                }
                body.truncate(content_length);
                let req = RecordedReq {
                    method,
                    path_and_query,
                    headers,
                    body: String::from_utf8_lossy(&body).to_string(),
                };
                rec.lock().await.push(req.clone());
                let (status, extra_headers, resp_body) = h(&req);
                let reason = match status {
                    200 => "OK",
                    400 => "Bad Request",
                    429 => "Too Many Requests",
                    _ => "OK",
                };
                let mut resp = format!(
                    "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n",
                    resp_body.len()
                );
                for (k, v) in extra_headers {
                    resp.push_str(&format!("{k}: {v}\r\n"));
                }
                resp.push_str("\r\n");
                resp.push_str(&resp_body);
                let _ = stream.write_all(resp.as_bytes()).await;
            });
        }
    });
    (base_url, recorded)
}

#[test]
fn config_redacts_secrets_and_saves_with_0600_on_unix() {
    let mut cfg = AiConfig::for_provider(AiProviderKind::OpenAi);
    cfg.api_key = "sk-test-secret-value-123456".to_string();
    cfg.image_api_key = Some("sk-img-secret-9999".to_string());

    let dbg = format!("{cfg:?}");
    assert!(!dbg.contains("sk-test-secret-value"));
    assert!(!dbg.contains("sk-img-secret"));
    assert!(dbg.contains("<redacted>"));

    let status = cfg.status_json().to_string();
    assert!(!status.contains("sk-test-secret-value"));
    assert!(status.contains("sk-…3456"));

    let path = unique_temp_path("cfg.json");
    save_ai_config_to_path(&path, &cfg).unwrap();
    let loaded = load_ai_config_from_path(&path).unwrap().unwrap();
    assert_eq!(loaded.api_key, "sk-test-secret-value-123456");

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600, "ai_config.json must be chmod 0600");
    }
    let _ = std::fs::remove_file(&path);
}

#[test]
fn openai_chat_fallback_images_and_aso_workflow() {
    run_async(async {
        let chat_calls = Arc::new(AtomicUsize::new(0));
        let cc = chat_calls.clone();
        let (base, recorded) = spawn_mock_http(move |req| {
            if req.path_and_query == "/v1/chat/completions" {
                let n = cc.fetch_add(1, Ordering::SeqCst);
                let body: Value = serde_json::from_str(&req.body).unwrap();
                if n == 0 && body.get("response_format").is_some() {
                    return (
                        400,
                        json!({ "error": { "message": "response_format is not supported" } }).to_string(),
                    );
                }
                let content = json!({
                    "slides": [
                        { "badge": "NEW", "headline": "Ship Faster", "subtitle": "Automate store assets." }
                    ],
                    "feature_graphic": { "badge": "2026", "headline": "ShipApp", "tagline": "Store visuals in minutes" },
                    "store_listing": {
                        "app_store_name": "ShipApp",
                        "app_store_subtitle": "Store Asset Studio",
                        "app_store_keywords": "aso,screenshots,icons",
                        "app_store_promotional_text": "Launch on iOS and Android.",
                        "app_store_description": "Full studio.",
                        "play_title": "ShipApp",
                        "play_short_description": "Create store screenshots fast.",
                        "play_full_description": "Complete toolkit."
                    }
                });
                return (
                    200,
                    json!({
                        "choices": [{ "message": { "content": format!("```json\n{content}\n```") } }]
                    })
                    .to_string(),
                );
            }
            if req.path_and_query == "/v1/images/generations" {
                return (
                    200,
                    json!({ "data": [{ "b64_json": minimal_png_b64(), "revised_prompt": "violet backdrop" }] }).to_string(),
                );
            }
            (404, "{}".to_string())
        })
        .await;

        let mut cfg = AiConfig::for_provider(AiProviderKind::OpenAiCompatible);
        cfg.api_key = "sk-mock".to_string();
        cfg.base_url = format!("{base}/v1");
        cfg.image_model = "gpt-image-1".to_string();
        let client = AiClient::new(cfg.clone());

        let aso = generate_aso_copy(
            &client,
            &AsoCopyRequest {
                app_name: "ShipApp".into(),
                app_description: "Screenshot generator".into(),
                locale: "en-US".into(),
                slide_count: 1,
                tone: "Professional".into(),
                keywords_hint: None,
            },
        )
        .await
        .unwrap();
        assert_eq!(chat_calls.load(Ordering::SeqCst), 2, "must retry without response_format");
        let mut proj = ShipProject::demo_project();
        proj.slides.truncate(1);
        apply_aso_copy_to_project(&mut proj, "en-US", &aso);
        assert_eq!(proj.resolve_slide_text(0, "en-US").headline, "Ship Faster");

        // gpt-image-1 must NOT send response_format and uses 1024x1536 for portrait
        let img_out = unique_temp_path("oai_bg.png");
        let generated = generate_store_image(&client, ImageTargetKind::SlideBackground, "violet glow", &img_out)
            .await
            .unwrap();
        assert_eq!(generated.bytes, STANDARD.decode(minimal_png_b64()).unwrap().len());
        proj.slides[0].background_image_path = Some(generated.path.clone());

        // Verify ShipApp Core renders AI background_image_path cleanly
        let mut engine = RenderEngine::new();
        let pm = engine
            .render_slide(&proj, 0, DeviceTarget::IosPhone63, "en-US", None, Some(240))
            .unwrap();
        assert!(pm.width() > 0 && pm.height() > 0);

        // dall-e-3 sends response_format=b64_json and 1792x1024 for landscape
        let mut cfg_dalle = cfg;
        cfg_dalle.image_model = "dall-e-3".to_string();
        let _ = AiClient::new(cfg_dalle)
            .generate_image("wide wave", ImageAspect::Landscape16x9)
            .await
            .unwrap();

        let reqs = recorded.lock().await;
        let img_reqs: Vec<&RecordedReq> = reqs
            .iter()
            .filter(|r| r.path_and_query == "/v1/images/generations")
            .collect();
        let b1: Value = serde_json::from_str(&img_reqs[0].body).unwrap();
        assert_eq!(b1["size"], "1024x1536");
        assert!(b1.get("response_format").is_none());
        let b2: Value = serde_json::from_str(&img_reqs[1].body).unwrap();
        assert_eq!(b2["size"], "1792x1024");
        assert_eq!(b2["response_format"], "b64_json");

        let _ = std::fs::remove_file(&img_out);
    });
}

#[test]
fn gemini_uses_header_not_query_and_supports_imagen_and_native_image() {
    run_async(async {
        let (base, recorded) = spawn_mock_http(|req| {
            if req.path_and_query.ends_with(":predict") {
                return (
                    200,
                    json!({
                        "predictions": [{ "bytesBase64Encoded": minimal_png_b64(), "mimeType": "image/png" }]
                    })
                    .to_string(),
                );
            }
            if req.path_and_query.contains("flash-image:generateContent") {
                return (
                    200,
                    json!({
                        "candidates": [{
                            "content": {
                                "parts": [{ "inlineData": { "mimeType": "image/png", "data": minimal_png_b64() } }]
                            }
                        }]
                    })
                    .to_string(),
                );
            }
            (
                200,
                json!({
                    "candidates": [{
                        "content": {
                            "parts": [{
                                "text": json!({
                                    "recommended_template_id": "fintech_01_emerald_fintech",
                                    "rationale": "Clean dark emerald style.",
                                    "decoration": "glow_grid",
                                    "slide_layouts": ["text_top"],
                                    "palette": {
                                        "primary_hex": "#064E3B",
                                        "secondary_hex": "#10B981",
                                        "accent_hex": "#34D399",
                                        "headline_hex": "#FFFFFF",
                                        "subtitle_hex": "#D1FAE5",
                                        "icon_bg_hex": "#065F46",
                                        "icon_accent_hex": "#10B981"
                                    }
                                }).to_string()
                            }]
                        }
                    }]
                })
                .to_string(),
            )
        })
        .await;

        let mut cfg = AiConfig::for_provider(AiProviderKind::Gemini);
        cfg.api_key = "AIza-mock-key".to_string();
        cfg.base_url = format!("{base}/v1beta");
        cfg.image_model = "imagen-3.0-generate-002".to_string();
        let client = AiClient::new(cfg.clone());

        let tpls = built_in_templates();
        let sug = suggest_design_plan(
            &client,
            &DesignSuggestRequest {
                app_name: "FinApp".into(),
                app_description: "Personal finance".into(),
                slide_count: 1,
                prefer_dark: Some(true),
            },
            &tpls,
        )
        .await
        .unwrap();
        let mut proj = ShipProject::demo_project();
        let applied = apply_design_suggestion_to_project(&mut proj, &sug, &tpls);
        assert_eq!(applied, "fintech_01_emerald_fintech");

        let _ = client.generate_image("emerald orb", ImageAspect::Square1x1).await.unwrap();

        let mut cfg_native = cfg;
        cfg_native.image_model = "gemini-2.5-flash-image".to_string();
        let _ = AiClient::new(cfg_native)
            .generate_image("emerald orb", ImageAspect::Square1x1)
            .await
            .unwrap();

        let reqs = recorded.lock().await;
        assert_eq!(reqs.len(), 3);
        for r in reqs.iter() {
            assert!(!r.path_and_query.contains("key="), "must NEVER put API key in URL query");
            assert_eq!(r.headers.get("x-goog-api-key").map(String::as_str), Some("AIza-mock-key"));
        }
    });
}

#[test]
fn claude_translate_batching_and_review_reply_limit() {
    run_async(async {
        let translate_batches = Arc::new(AtomicUsize::new(0));
        let tb = translate_batches.clone();
        let (base, recorded) = spawn_mock_http(move |req| {
            if req.path_and_query == "/v1/messages" {
                let body: Value = serde_json::from_str(&req.body).unwrap();
                let user = body["messages"][0]["content"].as_str().unwrap_or("");
                if user.contains("Translate the following") {
                    let b = tb.fetch_add(1, Ordering::SeqCst);
                    let locales = if b == 0 {
                        vec!["es-ES", "ja", "ko", "fr-FR"]
                    } else {
                        vec!["de-DE"]
                    };
                    let mut map = serde_json::Map::new();
                    for loc in locales {
                        map.insert(
                            loc.to_string(),
                            json!({
                                "slides": [{ "badge": "NEW", "headline": format!("Hello {loc}"), "subtitle": "Sub" }],
                                "feature_graphic": { "badge": "2026", "headline": loc, "tagline": "Tag" }
                            }),
                        );
                    }
                    return (
                        200,
                        json!({ "content": [{ "type": "text", "text": json!({ "translations": map }).to_string() }] }).to_string(),
                    );
                }
                if user.contains("Reviews:") {
                    let long_reply = "Thank you for the feedback! ".repeat(20);
                    return (
                        200,
                        json!({
                            "content": [{
                                "type": "text",
                                "text": json!({
                                    "replies": [{
                                        "review_id": "r1",
                                        "language": "en",
                                        "category": "bug",
                                        "reply_text": long_reply
                                    }]
                                }).to_string()
                            }]
                        })
                        .to_string(),
                    );
                }
                return (
                    200,
                    json!({
                        "content": [{
                            "type": "text",
                            "text": json!({
                                "optimized": { "title": "ShipApp Pro" },
                                "recommendations": ["Add keyword"],
                                "char_counts": { "title": 11 }
                            }).to_string()
                        }]
                    })
                    .to_string(),
                );
            }
            (404, "{}".to_string())
        })
        .await;

        let mut cfg = AiConfig::for_provider(AiProviderKind::Claude);
        cfg.api_key = "sk-ant-mock".to_string();
        cfg.base_url = format!("{base}/v1");
        let client = AiClient::new(cfg);

        let mut proj = ShipProject::demo_project();
        proj.slides.truncate(1);
        let targets = vec!["es-ES", "ja", "ko", "fr-FR", "de-DE"]
            .into_iter()
            .map(String::from)
            .collect::<Vec<_>>();
        let tr = translate_project_locales(&client, &proj, "en-US", &targets)
            .await
            .unwrap();
        assert_eq!(translate_batches.load(Ordering::SeqCst), 2, "5 locales must batch into 4+1");
        let added = apply_translations_to_project(&mut proj, &tr, true);
        assert_eq!(added, 5);
        assert_eq!(expand_locale_selector("all_32", &proj).len(), 32);

        let drafts = draft_review_replies(
            &client,
            "google_play",
            "ShipApp",
            "Helpful",
            &[ReviewInput {
                review_id: "r1".into(),
                rating: Some(2),
                author: Some("Alex".into()),
                text: "App crashes on export".into(),
            }],
        )
        .await
        .unwrap();
        assert!(drafts[0].reply_text.chars().count() <= 350, "Play reply must cap at 350 chars");

        let opt = optimize_store_metadata(
            &client,
            &OptimizeMetadataRequest {
                platform: "google_play".into(),
                locale: "en-US".into(),
                app_name: "ShipApp".into(),
                current_metadata: json!({ "title": "ShipApp" }),
                goals: None,
            },
        )
        .await
        .unwrap();
        assert_eq!(opt["optimized"]["title"], "ShipApp Pro");

        let reqs = recorded.lock().await;
        assert_eq!(reqs[0].headers.get("x-api-key").map(String::as_str), Some("sk-ant-mock"));
        assert_eq!(reqs[0].headers.get("anthropic-version").map(String::as_str), Some("2023-06-01"));
    });
}

#[test]
fn ollama_tags_and_chat_work_without_api_key() {
    run_async(async {
        let (base, _) = spawn_mock_http(|req| {
            if req.method == "GET" && req.path_and_query == "/api/tags" {
                return (200, json!({ "models": [{ "name": "llama3.2" }] }).to_string());
            }
            if req.method == "POST" && req.path_and_query == "/api/chat" {
                return (200, json!({ "message": { "content": "OK from Ollama" } }).to_string());
            }
            (404, "{}".to_string())
        })
        .await;

        let mut cfg = AiConfig::for_provider(AiProviderKind::Ollama);
        cfg.base_url = base;
        assert!(cfg.is_ready(), "Ollama requires no API key");
        assert!(!cfg.is_image_ready(), "Ollama alone does not support image generation");
        let client = AiClient::new(cfg);
        let msg = client.test_connection().await.unwrap();
        assert!(msg.contains("Ollama"));
        let reply = client.chat("sys", "hi", false).await.unwrap();
        assert_eq!(reply, "OK from Ollama");
        assert!(client.generate_image("x", ImageAspect::Square1x1).await.is_err());
    });
}

#[test]
fn localized_seo_sanitizer_translation_and_image_pack() {
    // 1. Direct sanitizer checks
    let mut dirty = StoreListingDraft {
        app_store_name: "ShipApp Ultra Productivity Suite Pro".into(),
        app_store_subtitle: "Focus & Daily Task Planner Studio".into(),
        app_store_keywords: "Planner, planner, habits 、 focus，tasks, calendar, schedule, notes, checklist, routine, streak, timer, goals, daily, work, office, team".into(),
        app_store_promotional_text: "P".repeat(190),
        app_store_description: "D".repeat(4050),
        app_store_whats_new: "W".repeat(4050),
        play_title: "ShipApp Smart Habit & Task Tracker".into(),
        play_short_description: "Organize every day with smart reminders, focus timers, analytics, and effortless cloud sync!".into(),
        play_full_description: "F".repeat(4050),
    };
    sanitize_store_listing(&mut dirty);
    assert!(dirty.app_store_name.chars().count() <= 30);
    assert!(dirty.app_store_subtitle.chars().count() <= 30);
    assert!(dirty.app_store_keywords.chars().count() <= 100);
    assert!(!dirty.app_store_keywords.contains(", "));
    assert_eq!(dirty.app_store_keywords.to_lowercase().matches("planner").count(), 1);
    assert!(dirty.app_store_promotional_text.chars().count() <= 170);
    assert!(dirty.app_store_description.chars().count() <= 4000);
    assert!(dirty.app_store_whats_new.chars().count() <= 4000);
    assert!(dirty.play_title.chars().count() <= 30);
    assert!(dirty.play_short_description.chars().count() <= 80);
    assert!(dirty.play_full_description.chars().count() <= 4000);

    run_async(async {
        let img_counter = Arc::new(AtomicUsize::new(0));
        let img_counter_c = img_counter.clone();
        let (base, _) = spawn_mock_http(move |req| {
            if req.path_and_query == "/v1/chat/completions" {
                let body: Value = serde_json::from_str(&req.body).unwrap();
                let user = body["messages"][1]["content"].as_str().unwrap_or("");
                let content = if user.contains("Create localized SEO store listings") {
                    json!({
                        "locales": {
                            "en-US": {
                                "slides": [{"badge": "FOCUS", "headline": "Win Your Day", "subtitle": "Plan effortlessly."}],
                                "feature_graphic": {"badge": "NEW", "headline": "ShipApp Studio", "tagline": "Daily clarity"},
                                "store_listing": {
                                    "app_store_name": "ShipApp Focus",
                                    "app_store_subtitle": "Daily Tasks & Habits",
                                    "app_store_keywords": "tasks, planner, habits, focus",
                                    "app_store_promotional_text": "Launch special 2026.",
                                    "app_store_description": "Full EN SEO description.",
                                    "app_store_whats_new": "Localized AI pack.",
                                    "play_title": "ShipApp: Task Planner",
                                    "play_short_description": "Plan tasks and build habits daily.",
                                    "play_full_description": "Google Play EN SEO description."
                                },
                                "visual_brief": {
                                    "slide_bg_prompt": "Deep indigo minimal gradient",
                                    "feature_bg_prompt": "Wide indigo horizon glow"
                                }
                            },
                            "vi": {
                                "slides": [{"badge": "TẬP TRUNG", "headline": "Làm chủ mỗi ngày", "subtitle": "Lập kế hoạch dễ dàng."}],
                                "feature_graphic": {"badge": "MỚI", "headline": "ShipApp Studio", "tagline": "Rõ ràng mỗi ngày"},
                                "store_listing": {
                                    "app_store_name": "ShipApp Tập Trung",
                                    "app_store_subtitle": "Lịch & Thói Quen",
                                    "app_store_keywords": "công việc, lịch trình, thói quen, tập trung",
                                    "app_store_promotional_text": "Phiên bản AI 2026.",
                                    "app_store_description": "Mô tả đầy đủ chuẩn SEO tiếng Việt.",
                                    "app_store_whats_new": "Tích hợp AI đa ngôn ngữ.",
                                    "play_title": "ShipApp: Lập Kế Hoạch",
                                    "play_short_description": "Quản lý công việc và thói quen hiệu quả.",
                                    "play_full_description": "Mô tả Google Play chuẩn SEO tiếng Việt."
                                },
                                "visual_brief": {
                                    "slide_bg_prompt": "Warm coral gold soft abstract glow",
                                    "feature_bg_prompt": "Wide warm coral sunrise backdrop"
                                }
                            }
                        }
                    })
                } else if user.contains("Translate the following app store screenshot") {
                    assert!(user.contains("\"store_listing\""), "source store_listing must be sent");
                    json!({
                        "translations": {
                            "ja": {
                                "slides": [{"badge": "集中", "headline": "毎日を整理", "subtitle": "タスクを簡単に管理。"}],
                                "feature_graphic": {"badge": "新機能", "headline": "ShipApp", "tagline": "集中と計画"},
                                "store_listing": {
                                    "app_store_name": "ShipApp タスク管理",
                                    "app_store_subtitle": "習慣と集中タイマー",
                                    "app_store_keywords": "タスク, 習慣, 集中, 予定",
                                    "app_store_promotional_text": "2026年最新バージョン",
                                    "app_store_description": "日本語のApp Store説明文。",
                                    "app_store_whats_new": "AIローカライズに対応。",
                                    "play_title": "ShipApp タスク・習慣",
                                    "play_short_description": "毎日のタスクと習慣をすっきり管理。",
                                    "play_full_description": "日本語のGoogle Play説明文。"
                                }
                            }
                        }
                    })
                } else {
                    json!({
                        "slides": [{"badge": "NEW", "headline": "Ship Fast", "subtitle": "Build daily."}],
                        "feature_graphic": {"badge": "PRO", "headline": "ShipApp", "tagline": "Fast plans"},
                        "store_listing": {
                            "app_store_name": "ShipApp",
                            "app_store_subtitle": "Daily Planner",
                            "app_store_keywords": "planner, focus, tasks",
                            "app_store_promotional_text": "Try 2026.",
                            "app_store_description": "English description.",
                            "app_store_whats_new": "v2 release.",
                            "play_title": "ShipApp Planner",
                            "play_short_description": "Organize your day fast.",
                            "play_full_description": "Full Play EN text."
                        }
                    })
                };
                return (
                    200,
                    json!({ "choices": [{ "message": { "content": content.to_string() } }] })
                        .to_string(),
                );
            }
            if req.path_and_query == "/v1/images/generations" {
                let n = img_counter_c.fetch_add(1, Ordering::SeqCst);
                let b64 = if n < 2 {
                    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAIAAACQd1PeAAAADElEQVR4nGMQ0bgDAAFsARn2X0bfAAAAAElFTkSuQmCC"
                } else {
                    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAIAAACQd1PeAAAADElEQVR4nGO4YyMHAAMuATdOb0vLAAAAAElFTkSuQmCC"
                };
                return (200, json!({ "data": [{ "b64_json": b64 }] }).to_string());
            }
            (404, "{}".to_string())
        })
        .await;

        let mut cfg = AiConfig::for_provider(AiProviderKind::OpenAi);
        cfg.base_url = format!("{base}/v1");
        cfg.api_key = "sk-test-seo".into();
        let client = AiClient::new(cfg);

        // 2. apply_aso_copy_to_project persists store_listings
        let mut proj = ShipProject::demo_project();
        proj.slides.truncate(1);
        let aso = generate_aso_copy(
            &client,
            &AsoCopyRequest {
                app_name: "ShipApp".into(),
                app_description: "Task planner".into(),
                locale: "en-US".into(),
                slide_count: 1,
                tone: "Professional".into(),
                keywords_hint: None,
            },
        )
        .await
        .unwrap();
        apply_aso_copy_to_project(&mut proj, "en-US", &aso);
        assert_eq!(proj.store_listings["en-US"].play_title, "ShipApp Planner");

        // 3. translate_project_locales propagates store_listing
        let tr = translate_project_locales(&client, &proj, "en-US", &["ja".to_string()])
            .await
            .unwrap();
        apply_translations_to_project(&mut proj, &tr, true);
        assert_eq!(proj.store_listings["ja"].app_store_keywords, "タスク,習慣,集中,予定");

        // 4. generate_localized_store_pack generates SEO listings + distinct per-locale backgrounds
        let pack_dir = unique_temp_path("seo_pack_dir");
        std::fs::create_dir_all(&pack_dir).unwrap();
        let pack = generate_localized_store_pack(
            &client,
            &LocalizedPackRequest {
                app_name: "ShipApp".into(),
                app_description: "Smart planner and habit tracker".into(),
                locales: vec!["en-US".into(), "vi".into()],
                slide_count: 1,
                tone: "Professional".into(),
                keywords_hint: Some("tasks,habits".into()),
                whats_new_hint: Some("AI localization".into()),
                generate_images: true,
                image_style_hint: Some("glassmorphism".into()),
                image_targets: vec![],
                slide_indices: vec![0],
                apply_slide_bg_to_all_slides: true,
            },
            Some(&pack_dir),
        )
        .await
        .unwrap();
        assert_eq!(img_counter.load(Ordering::SeqCst), 4);
        assert_eq!(pack.locales["en-US"].store_listing.app_store_keywords, "tasks,planner,habits,focus");
        assert_eq!(pack.locales["vi"].store_listing.play_title, "ShipApp: Lập Kế Hoạch");

        apply_localized_pack_to_project(&mut proj, &pack, Some(&pack_dir), true);
        assert!(proj.slides[0].localized_background_images.contains_key("en-US"));
        assert!(proj.slides[0].localized_background_images.contains_key("vi"));
        assert!(proj.feature_graphic.localized_background_images.contains_key("vi"));

        let mut engine = RenderEngine::new();
        let pm_en = engine
            .render_slide(&proj, 0, DeviceTarget::IosPhone63, "en-US", Some(&pack_dir), Some(180))
            .unwrap();
        let pm_vi = engine
            .render_slide(&proj, 0, DeviceTarget::IosPhone63, "vi", Some(&pack_dir), Some(180))
            .unwrap();
        assert_ne!(pm_en.data(), pm_vi.data());

        let _ = std::fs::remove_dir_all(&pack_dir);
    });
}

#[test]
fn router_round_robin_and_automatic_429_failover_with_cooldown() {
    run_async(async {
        let hits_a = Arc::new(AtomicUsize::new(0));
        let hits_a_c = hits_a.clone();
        let (url_a, _) = spawn_mock_http(move |_req| {
            let n = hits_a_c.fetch_add(1, Ordering::SeqCst);
            if n == 0 {
                // First call hits 429 rate limit
                (
                    429,
                    json!({ "error": { "message": "Rate limit exceeded (RPM)" } }).to_string(),
                )
            } else {
                (
                    200,
                    json!({
                        "choices": [{ "message": { "content": "from-acct-a" } }]
                    })
                    .to_string(),
                )
            }
        })
        .await;

        let hits_b = Arc::new(AtomicUsize::new(0));
        let hits_b_c = hits_b.clone();
        let (url_b, _) = spawn_mock_http(move |_req| {
            hits_b_c.fetch_add(1, Ordering::SeqCst);
            (
                200,
                json!({
                    "choices": [{ "message": { "content": "from-acct-b" } }]
                })
                .to_string(),
            )
        })
        .await;

        let cfg = AiConfig {
            use_router: true,
            accounts: vec![
                shipapp_ai::AiAccount {
                    id: "acct-a".into(),
                    label: "Free A".into(),
                    provider: AiProviderKind::OpenAiCompatible,
                    tier: shipapp_ai::AccountTier::Free,
                    api_key: "key-a".into(),
                    base_url: url_a,
                    model: "free-model-a".into(),
                    image_model: String::new(),
                    proxy_url: None,
                    enabled: true,
                    priority: 10,
                    weight: 1,
                    cooldown_secs: 60,
                    rpm_limit: 0,
                    rpd_limit: 0,
                    quota: Default::default(),
                    notes: String::new(),
                },
                shipapp_ai::AiAccount {
                    id: "acct-b".into(),
                    label: "Free B".into(),
                    provider: AiProviderKind::OpenAiCompatible,
                    tier: shipapp_ai::AccountTier::Free,
                    api_key: "key-b".into(),
                    base_url: url_b,
                    model: "free-model-b".into(),
                    image_model: String::new(),
                    proxy_url: None,
                    enabled: true,
                    priority: 10,
                    weight: 1,
                    cooldown_secs: 60,
                    rpm_limit: 0,
                    rpd_limit: 0,
                    quota: Default::default(),
                    notes: String::new(),
                },
            ],
            combo_models: vec![shipapp_ai::ComboModel {
                id: "combo-free".into(),
                name: "Combo Free".into(),
                strategy: shipapp_ai::RoutingStrategy::FreeFirstRoundRobin,
                free_first: true,
                targets: vec![],
                max_failover_attempts: 4,
                enabled: true,
            }],
            active_combo_model: Some("combo-free".into()),
            ..Default::default()
        };

        let router = shipapp_ai::AiRouter::new(cfg);
        let msgs = [shipapp_ai::ChatMessage::user("hi")];
        let opts = shipapp_ai::ChatOptions::default();

        // Call 1: hits acct-a -> 429 -> automatically fails over to acct-b!
        let r1 = router.chat(Some("combo-free"), &msgs, &opts).await.unwrap();
        assert_eq!(r1.content, "from-acct-b");
        assert_eq!(r1.account_id, "acct-b");
        assert_eq!(r1.failover_attempts, 2);
        assert_eq!(hits_a.load(Ordering::SeqCst), 1);

        // Call 2: acct-a is now in cooldown, so it goes straight to acct-b without wasting a call
        let r2 = router.chat(Some("combo-free"), &msgs, &opts).await.unwrap();
        assert_eq!(r2.account_id, "acct-b");
        assert_eq!(r2.failover_attempts, 1);
        assert_eq!(hits_a.load(Ordering::SeqCst), 1);

        // Reset cooldowns -> round-robin can use acct-a again
        router.reset_cooldowns();
        let snap = router.status_snapshot();
        assert_eq!(snap.healthy_accounts, 2);
        let mut saw_a = false;
        for _ in 0..3 {
            let r = router.chat(Some("combo-free"), &msgs, &opts).await.unwrap();
            if r.account_id == "acct-a" {
                saw_a = true;
                break;
            }
        }
        assert!(saw_a, "expected round-robin to call acct-a after cooldown reset");
    });
}

#[test]
fn router_proactive_rpm_cap_and_proxy_routing() {
    run_async(async {
        let (proxy_url, proxy_reqs) = spawn_mock_http(|req| {
            // Verify HTTP proxy received absolute target URL + Proxy-Authorization header
            if req.path_and_query.starts_with("http://") {
                (
                    200,
                    json!({
                        "choices": [{ "message": { "content": "via-proxy" } }]
                    })
                    .to_string(),
                )
            } else {
                (400, json!({ "error": { "message": "not proxied" } }).to_string())
            }
        })
        .await;

        let (fallback_url, _) = spawn_mock_http(|_req| {
            (
                200,
                json!({
                    "choices": [{ "message": { "content": "via-fallback" } }]
                })
                .to_string(),
            )
        })
        .await;

        let auth_proxy = proxy_url.replace("http://", "http://alice:secretpw@");
        let cfg = AiConfig {
            use_router: true,
            accounts: vec![
                shipapp_ai::AiAccount {
                    id: "proxied-1".into(),
                    label: "Proxied Free".into(),
                    provider: AiProviderKind::OpenAiCompatible,
                    tier: shipapp_ai::AccountTier::Free,
                    api_key: "key-p".into(),
                    base_url: "http://upstream-target.local/v1".into(),
                    model: "m1".into(),
                    image_model: String::new(),
                    proxy_url: Some(auth_proxy),
                    enabled: true,
                    priority: 1,
                    weight: 1,
                    cooldown_secs: 60,
                    rpm_limit: 1, // Cap at 1 req/min!
                    rpd_limit: 0,
                    quota: Default::default(),
                    notes: String::new(),
                },
                shipapp_ai::AiAccount {
                    id: "backup-2".into(),
                    label: "Backup Local".into(),
                    provider: AiProviderKind::OpenAiCompatible,
                    tier: shipapp_ai::AccountTier::Local,
                    api_key: "key-b".into(),
                    base_url: fallback_url,
                    model: "m2".into(),
                    image_model: String::new(),
                    proxy_url: None,
                    enabled: true,
                    priority: 20,
                    weight: 1,
                    cooldown_secs: 60,
                    rpm_limit: 0,
                    rpd_limit: 0,
                    quota: Default::default(),
                    notes: String::new(),
                },
            ],
            combo_models: vec![shipapp_ai::ComboModel {
                id: "rpm-combo".into(),
                name: "RPM Combo".into(),
                strategy: shipapp_ai::RoutingStrategy::PriorityFailover,
                free_first: true,
                targets: vec![],
                max_failover_attempts: 4,
                enabled: true,
            }],
            ..Default::default()
        };

        let router = shipapp_ai::AiRouter::new(cfg);
        let msgs = [shipapp_ai::ChatMessage::user("test proxy")];
        let opts = shipapp_ai::ChatOptions::default();

        // First call routes through authenticated HTTP proxy and masks creds in proxy_hint
        let r1 = router.chat(Some("rpm-combo"), &msgs, &opts).await.unwrap();
        assert_eq!(r1.content, "via-proxy");
        let hint = r1.proxy_hint.unwrap();
        assert!(!hint.contains("secretpw"));
        assert!(hint.contains("***"));
        let recorded = proxy_reqs.lock().await;
        assert_eq!(recorded.len(), 1);
        assert!(recorded[0].path_and_query.starts_with("http://upstream-target.local/v1/chat/completions"));
        assert!(recorded[0].headers.contains_key("proxy-authorization"));
        drop(recorded);

        // Second call sees proxied-1 at RPM 1/1 and proactively jumps to backup-2
        let r2 = router.chat(Some("rpm-combo"), &msgs, &opts).await.unwrap();
        assert_eq!(r2.content, "via-fallback");
        assert_eq!(r2.account_id, "backup-2");

        // SOCKS proxy URLs are rejected clearly
        let err = shipapp_ai::AiClient::from_account(
            &shipapp_ai::AiAccount {
                id: "s".into(),
                label: "s".into(),
                provider: AiProviderKind::OpenAiCompatible,
                tier: shipapp_ai::AccountTier::Free,
                api_key: "k".into(),
                base_url: "https://example.com/v1".into(),
                model: "m".into(),
                image_model: String::new(),
                proxy_url: Some("socks5://127.0.0.1:1080".into()),
                enabled: true,
                priority: 10,
                weight: 1,
                cooldown_secs: 60,
                rpm_limit: 0,
                rpd_limit: 0,
                quota: Default::default(),
                    notes: String::new(),
            },
            None,
            None,
            0.7,
        )
        .err()
        .unwrap();
        assert!(err.to_string().contains("SOCKS"));
    });
}

#[test]
fn local_openai_gateway_models_chat_streaming_auth_and_failover() {
    run_async(async {
        let (limited_url, _) = spawn_mock_http(|_req| {
            (
                429,
                json!({ "error": { "message": "quota exceeded" } }).to_string(),
            )
        })
        .await;
        let (ok_url, _) = spawn_mock_http(|_req| {
            (
                200,
                json!({
                    "choices": [{ "message": { "content": "Hello from local ShipApp gateway!" } }]
                })
                .to_string(),
            )
        })
        .await;

        let probe = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = probe.local_addr().unwrap().port();
        drop(probe);
        let token = shipapp_ai::generate_gateway_token();
        let cfg = AiConfig {
            use_router: true,
            accounts: vec![
                shipapp_ai::AiAccount {
                    id: "lim-1".into(),
                    label: "Limited".into(),
                    provider: AiProviderKind::OpenAiCompatible,
                    tier: shipapp_ai::AccountTier::Free,
                    api_key: "k1".into(),
                    base_url: limited_url,
                    model: "m-lim".into(),
                    image_model: String::new(),
                    proxy_url: None,
                    enabled: true,
                    priority: 1,
                    weight: 1,
                    cooldown_secs: 60,
                    rpm_limit: 0,
                    rpd_limit: 0,
                    quota: Default::default(),
                    notes: String::new(),
                },
                shipapp_ai::AiAccount {
                    id: "ok-2".into(),
                    label: "Healthy".into(),
                    provider: AiProviderKind::OpenAiCompatible,
                    tier: shipapp_ai::AccountTier::Free,
                    api_key: "k2".into(),
                    base_url: ok_url,
                    model: "m-ok".into(),
                    image_model: String::new(),
                    proxy_url: None,
                    enabled: true,
                    priority: 2,
                    weight: 1,
                    cooldown_secs: 60,
                    rpm_limit: 0,
                    rpd_limit: 0,
                    quota: Default::default(),
                    notes: String::new(),
                },
            ],
            combo_models: vec![shipapp_ai::ComboModel {
                id: "shipapp-free-auto".into(),
                name: "Free Auto".into(),
                strategy: shipapp_ai::RoutingStrategy::PriorityFailover,
                free_first: true,
                targets: vec![],
                max_failover_attempts: 4,
                enabled: true,
            }],
            active_combo_model: Some("shipapp-free-auto".into()),
            gateway: shipapp_ai::LocalGatewayConfig {
                bind_host: "127.0.0.1".into(),
                port,
                require_auth: true,
                api_key: token.clone(),
                ..Default::default()
            },
            ..Default::default()
        };

        let router = Arc::new(shipapp_ai::AiRouter::new(cfg));
        let handle = shipapp_ai::start_gateway(router).await.unwrap();
        let base = handle.local_base_url();
        let http = reqwest::Client::new();

        // 1. Unauthorized without token
        let unauth = http.get(format!("{base}/models")).send().await.unwrap();
        assert_eq!(unauth.status().as_u16(), 401);

        // 2. Authorized /v1/models lists combo + accounts
        let models_resp = http
            .get(format!("{base}/models"))
            .bearer_auth(&token)
            .send()
            .await
            .unwrap();
        assert_eq!(models_resp.status().as_u16(), 200);
        let models_json: Value = models_resp.json().await.unwrap();
        let ids: Vec<&str> = models_json["data"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|v| v["id"].as_str())
            .collect();
        assert!(ids.contains(&"shipapp-free-auto"));
        assert!(ids.contains(&"account:ok-2"));

        // 3. Non-streaming chat triggers 429 failover -> ok-2 and emits X-ShipApp-* headers
        let chat_resp = http
            .post(format!("{base}/chat/completions"))
            .bearer_auth(&token)
            .json(&json!({
                "model": "shipapp-free-auto",
                "messages": [{ "role": "user", "content": "hello" }]
            }))
            .send()
            .await
            .unwrap();
        assert_eq!(chat_resp.status().as_u16(), 200);
        assert_eq!(
            chat_resp.headers().get("x-shipapp-account").unwrap().to_str().unwrap(),
            "ok-2"
        );
        let chat_json: Value = chat_resp.json().await.unwrap();
        assert_eq!(
            chat_json["choices"][0]["message"]["content"].as_str().unwrap(),
            "Hello from local ShipApp gateway!"
        );

        // 4. Streaming SSE returns chunks + data: [DONE]
        let sse_resp = http
            .post(format!("{base}/chat/completions"))
            .bearer_auth(&token)
            .json(&json!({
                "model": "shipapp-free-auto",
                "stream": true,
                "messages": [{ "role": "user", "content": "stream" }]
            }))
            .send()
            .await
            .unwrap();
        assert_eq!(sse_resp.status().as_u16(), 200);
        let sse_text = sse_resp.text().await.unwrap();
        assert!(sse_text.contains("chat.completion.chunk"));
        assert!(sse_text.contains("Hello from local ShipApp gateway!"));
        assert!(sse_text.contains("data: [DONE]"));

        // 5. Status snapshot contains zero raw API keys
        let st_text = http
            .get(format!("{base}/router/status"))
            .bearer_auth(&token)
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        assert!(!st_text.contains("k1"));
        assert!(!st_text.contains("k2"));
        assert!(!st_text.contains(&token));

        handle.stop();
    });
}

#[test]
fn config_redacts_account_keys_and_proxy_passwords_and_preserves_legacy_json() {
    let path = unique_temp_path("legacy_router.json");
    let legacy = json!({
        "provider": "gemini",
        "api_key": "AIzaSySecretLegacyKey1234",
        "base_url": "https://generativelanguage.googleapis.com/v1beta",
        "model": "gemini-2.5-flash"
    });
    std::fs::write(&path, serde_json::to_string_pretty(&legacy).unwrap()).unwrap();
    let loaded = load_ai_config_from_path(&path).unwrap().unwrap();
    assert_eq!(loaded.provider, AiProviderKind::Gemini);
    assert!(!loaded.use_router);
    assert!(loaded.accounts.is_empty());
    assert_eq!(loaded.gateway.port, 8787);

    let mut cfg = loaded;
    cfg.use_router = true;
    cfg.accounts.push(shipapp_ai::AiAccount {
        id: "gem-1".into(),
        label: "Gemini Free #1".into(),
        provider: AiProviderKind::Gemini,
        tier: shipapp_ai::AccountTier::Free,
        api_key: "AIzaSySuperSecretAccountKey9999".into(),
        base_url: "https://generativelanguage.googleapis.com/v1beta".into(),
        model: "gemini-2.5-flash".into(),
        image_model: "imagen-3.0-generate-002".into(),
        proxy_url: Some("http://proxyuser:UltraSecretPass@10.0.0.5:8080".into()),
        enabled: true,
        priority: 10,
        weight: 2,
        cooldown_secs: 60,
        rpm_limit: 10,
        rpd_limit: 250,
        quota: Default::default(),
                    notes: String::new(),
    });
    cfg.gateway.api_key = "shipapp-gw-supersecret".into();
    cfg.gateway.require_auth = true;
    save_ai_config_to_path(&path, &cfg).unwrap();

    let dbg = format!("{cfg:?}");
    let status = serde_json::to_string(&cfg.status_json()).unwrap();
    for secret in [
        "AIzaSySecretLegacyKey1234",
        "AIzaSySuperSecretAccountKey9999",
        "UltraSecretPass",
        "shipapp-gw-supersecret",
    ] {
        assert!(!dbg.contains(secret), "Debug leaked {secret}");
        assert!(!status.contains(secret), "status_json leaked {secret}");
    }
    let _ = std::fs::remove_file(&path);
}

#[test]
fn quota_token_budget_enforcement_failover_persistence_and_reset() {
    run_async(async {
        let ledger_path = unique_temp_path("quota_ledger.json");
        let (url_a, _) = spawn_mock_http_with_headers(|_req| {
            let hdrs = vec![
                ("x-ratelimit-limit-requests", "100".into()),
                ("x-ratelimit-remaining-requests", "99".into()),
                ("x-ratelimit-limit-tokens", "10000".into()),
                ("x-ratelimit-remaining-tokens", "9100".into()),
                ("x-ratelimit-reset-requests", "1m0s".into()),
            ];
            let body = json!({
                "choices": [{ "message": { "content": "ok-a" } }],
                "usage": {
                    "prompt_tokens": 500,
                    "completion_tokens": 400,
                    "total_tokens": 900
                }
            })
            .to_string();
            (200, hdrs, body)
        })
        .await;

        let (url_b, _) = spawn_mock_http(|_req| {
            (
                200,
                json!({
                    "choices": [{ "message": { "content": "ok-b" } }],
                    "usage": {
                        "prompt_tokens": 100,
                        "completion_tokens": 50,
                        "total_tokens": 150
                    }
                })
                .to_string(),
            )
        })
        .await;

        let cfg = AiConfig {
            use_router: true,
            accounts: vec![
                shipapp_ai::AiAccount {
                    id: "acct-a".into(),
                    label: "Metered A".into(),
                    provider: AiProviderKind::OpenAiCompatible,
                    tier: shipapp_ai::AccountTier::Free,
                    api_key: "key-a".into(),
                    base_url: url_a,
                    model: "m-a".into(),
                    priority: 1,
                    quota: shipapp_ai::AccountQuota {
                        tpd_limit: 1000, // 900/1000 -> 90% warning on call 1
                        daily_budget_usd: 0.01,
                        cost_per_1m_input_usd: 2.0,   // 500 tok => $0.001
                        cost_per_1m_output_usd: 10.0, // 400 tok => $0.004 => total $0.005
                        warn_threshold_pct: 80,
                        enforce_limits: true,
                        ..Default::default()
                    },
                    ..Default::default()
                },
                shipapp_ai::AiAccount {
                    id: "acct-b".into(),
                    label: "Backup B".into(),
                    provider: AiProviderKind::OpenAiCompatible,
                    tier: shipapp_ai::AccountTier::Free,
                    api_key: "key-b".into(),
                    base_url: url_b,
                    model: "m-b".into(),
                    priority: 10,
                    quota: shipapp_ai::AccountQuota {
                        tpd_limit: 100,
                        enforce_limits: false, // monitor-only
                        ..Default::default()
                    },
                    ..Default::default()
                },
            ],
            combo_models: vec![shipapp_ai::ComboModel {
                id: "quota-combo".into(),
                name: "Quota Combo".into(),
                strategy: shipapp_ai::RoutingStrategy::PriorityFailover,
                free_first: true,
                targets: vec![],
                max_failover_attempts: 4,
                enabled: true,
            }],
            active_combo_model: Some("quota-combo".into()),
            ..Default::default()
        };

        let metrics = Arc::new(shipapp_ai::SharedRouterMetrics::with_persistence(
            ledger_path.clone(),
        ));
        let router = shipapp_ai::AiRouter::with_shared_metrics(cfg.clone(), metrics);
        let msgs = [shipapp_ai::ChatMessage::user("hello quota")];
        let opts = shipapp_ai::ChatOptions::default();

        // Call 1: succeeds on acct-a (900/1000 tokens => 90% warning, $0.005 cost, headers captured)
        let r1 = router.chat(Some("quota-combo"), &msgs, &opts).await.unwrap();
        assert_eq!(r1.account_id, "acct-a");
        assert_eq!(r1.usage.total_tokens, 900);
        assert!(!r1.usage.estimated);
        assert!((r1.estimated_cost_usd - 0.005).abs() < 1e-6);
        assert!(r1.quota_usage_pct >= 89.9);

        let snap1 = router.quota_snapshot();
        let qa1 = snap1.accounts.iter().find(|a| a.id == "acct-a").unwrap();
        assert_eq!(qa1.alert_level, shipapp_ai::QuotaAlertLevel::Warning);
        assert_eq!(
            qa1.provider_rate_limits.as_ref().unwrap().remaining_tokens,
            Some(9100)
        );

        // Call 2: succeeds on acct-a -> hits 1800/1000 TPD -> Exceeded
        let r2 = router.chat(Some("quota-combo"), &msgs, &opts).await.unwrap();
        assert_eq!(r2.account_id, "acct-a");

        // Call 3: acct-a is enforced & exceeded -> proactively fails over to acct-b
        let r3 = router.chat(Some("quota-combo"), &msgs, &opts).await.unwrap();
        assert_eq!(r3.account_id, "acct-b");
        assert_eq!(r3.failover_attempts, 1);

        // Call 4: acct-b is 150/100 TPD, yet enforce_limits=false (monitor-only) -> still allowed!
        let r4 = router.chat(Some("quota-combo"), &msgs, &opts).await.unwrap();
        assert_eq!(r4.account_id, "acct-b");
        let snap2 = router.quota_snapshot();
        let qb2 = snap2.accounts.iter().find(|a| a.id == "acct-b").unwrap();
        assert_eq!(qb2.alert_level, shipapp_ai::QuotaAlertLevel::Exceeded);
        assert!(!qb2.enforce_limits);

        // Persistence round-trip into a brand-new SharedRouterMetrics
        let reloaded_metrics = Arc::new(shipapp_ai::SharedRouterMetrics::with_persistence(
            ledger_path.clone(),
        ));
        let reloaded_router = shipapp_ai::AiRouter::with_shared_metrics(cfg, reloaded_metrics);
        let rsnap = reloaded_router.quota_snapshot();
        let rqa = rsnap.accounts.iter().find(|a| a.id == "acct-a").unwrap();
        assert_eq!(rqa.day_requests, 2);
        assert_eq!(rqa.day_tokens, 1800);
        assert!((rqa.day_cost_usd - 0.01).abs() < 1e-6);

        // Daily reset clears day counters while preserving monthly & lifetime totals
        reloaded_router.reset_quota(Some("acct-a"), shipapp_ai::QuotaResetScope::Daily);
        let after_rst = reloaded_router.quota_snapshot();
        let rqa_rst = after_rst.accounts.iter().find(|a| a.id == "acct-a").unwrap();
        assert_eq!(rqa_rst.day_requests, 0);
        assert_eq!(rqa_rst.day_tokens, 0);
        assert_eq!(rqa_rst.month_requests, 2);
        assert_eq!(rqa_rst.month_tokens, 1800);
        assert_eq!(rqa_rst.lifetime_tokens, 1800);

        let _ = std::fs::remove_file(&ledger_path);
    });
}

#[test]
fn local_openai_gateway_quota_endpoints_and_real_usage() {
    run_async(async {
        let (ok_url, _) = spawn_mock_http(|_req| {
            (
                200,
                json!({
                    "choices": [{ "message": { "content": "usage check" } }],
                    "usage": {
                        "prompt_tokens": 120,
                        "completion_tokens": 30,
                        "total_tokens": 150
                    }
                })
                .to_string(),
            )
        })
        .await;

        let probe = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = probe.local_addr().unwrap().port();
        drop(probe);
        let token = shipapp_ai::generate_gateway_token();
        let cfg = AiConfig {
            use_router: true,
            accounts: vec![shipapp_ai::AiAccount {
                id: "gw-q-1".into(),
                label: "GW Quota Account".into(),
                provider: AiProviderKind::OpenAiCompatible,
                tier: shipapp_ai::AccountTier::Free,
                api_key: "super-secret-gw-upstream".into(),
                base_url: ok_url,
                model: "m-gw".into(),
                quota: shipapp_ai::AccountQuota {
                    tpd_limit: 1000,
                    ..Default::default()
                },
                ..Default::default()
            }],
            combo_models: vec![shipapp_ai::ComboModel {
                id: "shipapp-free-auto".into(),
                name: "Free Auto".into(),
                strategy: shipapp_ai::RoutingStrategy::PriorityFailover,
                free_first: true,
                targets: vec![],
                max_failover_attempts: 2,
                enabled: true,
            }],
            active_combo_model: Some("shipapp-free-auto".into()),
            gateway: shipapp_ai::LocalGatewayConfig {
                bind_host: "127.0.0.1".into(),
                port,
                require_auth: true,
                api_key: token.clone(),
                ..Default::default()
            },
            ..Default::default()
        };

        let router = Arc::new(shipapp_ai::AiRouter::new(cfg));
        let handle = shipapp_ai::start_gateway(router).await.unwrap();
        let base = handle.local_base_url();
        let http = reqwest::Client::new();

        let chat_resp = http
            .post(format!("{base}/chat/completions"))
            .bearer_auth(&token)
            .json(&json!({
                "model": "shipapp-free-auto",
                "messages": [{ "role": "user", "content": "count tokens" }]
            }))
            .send()
            .await
            .unwrap();
        assert_eq!(chat_resp.status().as_u16(), 200);
        assert_eq!(
            chat_resp
                .headers()
                .get("x-shipapp-tokens-used")
                .unwrap()
                .to_str()
                .unwrap(),
            "150"
        );
        let chat_json: Value = chat_resp.json().await.unwrap();
        assert_eq!(chat_json["usage"]["prompt_tokens"], 120);
        assert_eq!(chat_json["usage"]["completion_tokens"], 30);
        assert_eq!(chat_json["usage"]["total_tokens"], 150);

        let q_resp = http
            .get(format!("{base}/router/quotas"))
            .bearer_auth(&token)
            .send()
            .await
            .unwrap();
        assert_eq!(q_resp.status().as_u16(), 200);
        let q_text = q_resp.text().await.unwrap();
        assert!(!q_text.contains("super-secret-gw-upstream"));
        let q_json: Value = serde_json::from_str(&q_text).unwrap();
        assert_eq!(q_json["total_day_tokens"], 150);
        assert_eq!(q_json["accounts"][0]["tpd_limit"], 1000);

        let rst_resp = http
            .post(format!("{base}/router/quotas/reset"))
            .bearer_auth(&token)
            .json(&json!({ "account_id": "gw-q-1", "scope": "daily" }))
            .send()
            .await
            .unwrap();
        assert_eq!(rst_resp.status().as_u16(), 200);
        let rst_json: Value = rst_resp.json().await.unwrap();
        assert_eq!(rst_json["ok"], true);
        assert_eq!(rst_json["quotas"]["total_day_tokens"], 0);
        assert_eq!(rst_json["quotas"]["accounts"][0]["lifetime_tokens"], 150);

        handle.stop();
    });
}

#[test]
fn router_request_logs_proxy_cooldown_and_quota_csv_export() {
    run_async(async {
        let (healthy_proxy_url, healthy_reqs) = spawn_mock_http(|req| {
            if req.path_and_query.starts_with("http://") {
                if req.method == "GET" {
                    return (204, String::new());
                }
                (
                    200,
                    json!({
                        "choices": [{ "message": { "content": "ok-via-healthy-proxy" } }],
                        "usage": {
                            "prompt_tokens": 40,
                            "completion_tokens": 10,
                            "total_tokens": 50
                        }
                    })
                    .to_string(),
                )
            } else {
                (400, json!({ "error": { "message": "not proxied" } }).to_string())
            }
        })
        .await;

        let dead_listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let dead_port = dead_listener.local_addr().unwrap().port();
        drop(dead_listener);

        let healthy_auth_proxy = healthy_proxy_url.replace("http://", "http://u:mysecretpw@");
        let dead_auth_proxy = format!("http://deaduser:deadpass@127.0.0.1:{dead_port}");

        // 1. Proxy connectivity helper checks
        let ok_chk = shipapp_ai::test_proxy_connectivity(
            &healthy_auth_proxy,
            Some("http://upstream-target.local/ping"),
        )
        .await;
        assert!(ok_chk.ok, "expected healthy proxy ok, got: {:?}", ok_chk.error);
        assert!(ok_chk.masked_proxy.contains("***"));
        assert!(!ok_chk.masked_proxy.contains("mysecretpw"));

        let socks_chk = shipapp_ai::test_proxy_connectivity("socks5://127.0.0.1:1080", None).await;
        assert!(!socks_chk.ok);
        assert!(socks_chk.error.unwrap_or_default().contains("SOCKS"));

        let dead_chk = shipapp_ai::test_proxy_connectivity(
            &dead_auth_proxy,
            Some("http://upstream-target.local/ping"),
        )
        .await;
        assert!(!dead_chk.ok);
        assert!(!dead_chk.masked_proxy.contains("deadpass"));
        assert!(
            !dead_chk
                .error
                .unwrap_or_default()
                .contains("deadpass"),
            "proxy password must be redacted from error text"
        );

        // 2. Proxy pool cooldown + failover + request logs + CSV export
        let cfg = AiConfig {
            use_router: true,
            rotate_proxy_pool: true,
            proxy_pool: vec![dead_auth_proxy, healthy_auth_proxy],
            accounts: vec![
                shipapp_ai::AiAccount {
                    id: "pool-1".into(),
                    label: "Pool Account 1".into(),
                    provider: AiProviderKind::OpenAiCompatible,
                    tier: shipapp_ai::AccountTier::Free,
                    api_key: "secret-key-xyz".into(),
                    base_url: "http://upstream-target.local/v1".into(),
                    model: "m-pool-1".into(),
                    enabled: true,
                    priority: 1,
                    weight: 1,
                    cooldown_secs: 60,
                    ..Default::default()
                },
                shipapp_ai::AiAccount {
                    id: "pool-2".into(),
                    label: "Pool Account 2".into(),
                    provider: AiProviderKind::OpenAiCompatible,
                    tier: shipapp_ai::AccountTier::Free,
                    api_key: "secret-key-xyz".into(),
                    base_url: "http://upstream-target.local/v1".into(),
                    model: "m-pool-2".into(),
                    enabled: true,
                    priority: 2,
                    weight: 1,
                    cooldown_secs: 60,
                    ..Default::default()
                },
            ],
            combo_models: vec![shipapp_ai::ComboModel {
                id: "pool-combo".into(),
                name: "Pool Combo".into(),
                strategy: shipapp_ai::RoutingStrategy::PriorityFailover,
                free_first: true,
                targets: vec![],
                max_failover_attempts: 4,
                enabled: true,
            }],
            active_combo_model: Some("pool-combo".into()),
            ..Default::default()
        };

        let router = shipapp_ai::AiRouter::new(cfg);
        let msgs = [shipapp_ai::ChatMessage::user("hello pool")];
        let opts = shipapp_ai::ChatOptions::default();

        // Call 1: hits dead proxy on pool-1 -> cools down dead proxy -> fails over to pool-2 via healthy proxy
        let r1 = router.chat(Some("pool-combo"), &msgs, &opts).await.unwrap();
        assert_eq!(r1.content, "ok-via-healthy-proxy");
        assert_eq!(r1.failover_attempts, 2);
        assert!(router.status_snapshot().active_proxy_cooldowns >= 1);

        // Call 2: skips cooled-down dead proxy and succeeds in 1 attempt
        let r2 = router.chat(Some("pool-combo"), &msgs, &opts).await.unwrap();
        assert_eq!(r2.content, "ok-via-healthy-proxy");
        assert_eq!(r2.failover_attempts, 1);
        assert!(healthy_reqs.lock().await.len() >= 2);

        // 3. Verify request logs (newest-first, zero secrets)
        let logs = router.recent_logs(10);
        assert_eq!(logs.len(), 2);
        assert!(logs[0].ok);
        assert_eq!(logs[0].total_tokens, 50);
        assert_eq!(logs[0].failover_attempts, 1);
        assert_eq!(logs[1].failover_attempts, 2);
        let logs_json = serde_json::to_string(&logs).unwrap();
        assert!(!logs_json.contains("secret-key-xyz"));
        assert!(!logs_json.contains("deadpass"));
        assert!(!logs_json.contains("mysecretpw"));

        // 4. Verify CSV export (header + account rows + zero secrets)
        let csv = router.quota_snapshot().to_csv();
        assert!(csv.starts_with("day_key,month_key,account_id,label,provider,tier,model,"));
        assert!(csv.contains("pool-2,Pool Account 2,"));
        assert!(!csv.contains("secret-key-xyz"));
        assert!(!csv.contains("deadpass"));
        assert!(!csv.contains("mysecretpw"));

        // 5. Clear logs
        router.clear_logs();
        assert!(router.recent_logs(10).is_empty());
    });
}

#[test]
fn local_gateway_anthropic_messages_models_by_id_and_logs() {
    run_async(async {
        let saw_developer_role = Arc::new(AtomicBool::new(false));
        let saw_system_role = Arc::new(AtomicBool::new(false));
        let saw_dev_c = saw_developer_role.clone();
        let saw_sys_c = saw_system_role.clone();

        let (ok_url, _) = spawn_mock_http(move |req| {
            if let Ok(body) = serde_json::from_str::<Value>(&req.body)
                && let Some(msgs) = body["messages"].as_array()
            {
                for m in msgs {
                    if m["role"].as_str() == Some("developer") {
                        saw_dev_c.store(true, Ordering::SeqCst);
                    }
                    if m["role"].as_str() == Some("system") {
                        saw_sys_c.store(true, Ordering::SeqCst);
                    }
                }
            }
            (
                200,
                json!({
                    "choices": [{ "message": { "content": "Anthropic compatible reply!" } }],
                    "usage": {
                        "prompt_tokens": 25,
                        "completion_tokens": 15,
                        "total_tokens": 40
                    }
                })
                .to_string(),
            )
        })
        .await;

        let probe = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = probe.local_addr().unwrap().port();
        drop(probe);
        let token = shipapp_ai::generate_gateway_token();
        let cfg = AiConfig {
            use_router: true,
            accounts: vec![shipapp_ai::AiAccount {
                id: "anth-acc-1".into(),
                label: "Anthropic Compat Upstream".into(),
                provider: AiProviderKind::OpenAiCompatible,
                tier: shipapp_ai::AccountTier::Free,
                api_key: "upstream-secret-999".into(),
                base_url: ok_url,
                model: "m-anth".into(),
                ..Default::default()
            }],
            combo_models: vec![shipapp_ai::ComboModel {
                id: "shipapp-free-auto".into(),
                name: "Free Auto".into(),
                strategy: shipapp_ai::RoutingStrategy::PriorityFailover,
                free_first: true,
                targets: vec![],
                max_failover_attempts: 2,
                enabled: true,
            }],
            active_combo_model: Some("shipapp-free-auto".into()),
            gateway: shipapp_ai::LocalGatewayConfig {
                bind_host: "127.0.0.1".into(),
                port,
                require_auth: true,
                api_key: token.clone(),
                ..Default::default()
            },
            ..Default::default()
        };

        let router = Arc::new(shipapp_ai::AiRouter::new(cfg));
        let handle = shipapp_ai::start_gateway(router).await.unwrap();
        let base = handle.local_base_url();
        let http = reqwest::Client::new();

        // GET /v1/models/<id>
        let m_ok = http
            .get(format!("{base}/models/shipapp-free-auto"))
            .bearer_auth(&token)
            .send()
            .await
            .unwrap();
        assert_eq!(m_ok.status().as_u16(), 200);
        let m_ok_json: Value = m_ok.json().await.unwrap();
        assert_eq!(m_ok_json["id"], "shipapp-free-auto");

        let m_acct = http
            .get(format!("{base}/models/account%3Aanth-acc-1"))
            .bearer_auth(&token)
            .send()
            .await
            .unwrap();
        assert_eq!(m_acct.status().as_u16(), 200);
        let m_acct_json: Value = m_acct.json().await.unwrap();
        assert_eq!(m_acct_json["id"], "account:anth-acc-1");

        let m_missing = http
            .get(format!("{base}/models/does-not-exist"))
            .bearer_auth(&token)
            .send()
            .await
            .unwrap();
        assert_eq!(m_missing.status().as_u16(), 404);

        // POST /v1/messages (non-streaming Anthropic Messages API)
        let anth_resp = http
            .post(format!("{base}/messages"))
            .header("x-api-key", &token)
            .header("anthropic-version", "2023-06-01")
            .json(&json!({
                "model": "shipapp-free-auto",
                "max_tokens": 128,
                "system": "Be brief",
                "messages": [{
                    "role": "user",
                    "content": [{ "type": "text", "text": "Hi Claude compat" }]
                }]
            }))
            .send()
            .await
            .unwrap();
        assert_eq!(anth_resp.status().as_u16(), 200);
        let anth_json: Value = anth_resp.json().await.unwrap();
        assert_eq!(anth_json["type"], "message");
        assert_eq!(anth_json["role"], "assistant");
        assert_eq!(anth_json["content"][0]["type"], "text");
        assert_eq!(anth_json["content"][0]["text"], "Anthropic compatible reply!");
        assert_eq!(anth_json["usage"]["input_tokens"], 25);
        assert_eq!(anth_json["usage"]["output_tokens"], 15);
        assert_eq!(anth_json["stop_reason"], "end_turn");

        // POST /v1/messages (streaming SSE)
        let sse_resp = http
            .post(format!("{base}/messages"))
            .header("x-api-key", &token)
            .header("anthropic-version", "2023-06-01")
            .json(&json!({
                "model": "shipapp-free-auto",
                "stream": true,
                "max_tokens": 128,
                "messages": [{ "role": "user", "content": "Stream test" }]
            }))
            .send()
            .await
            .unwrap();
        assert_eq!(sse_resp.status().as_u16(), 200);
        let ctype = sse_resp
            .headers()
            .get("content-type")
            .unwrap()
            .to_str()
            .unwrap()
            .to_string();
        assert!(ctype.contains("text/event-stream"), "unexpected content-type: {ctype}");
        let sse_body = sse_resp.text().await.unwrap();
        assert!(sse_body.contains("event: message_start"));
        assert!(sse_body.contains("event: content_block_delta"));
        assert!(sse_body.contains("Anthropic compatible reply!"));
        assert!(sse_body.contains("event: message_stop"));

        // POST /v1/chat/completions with role: "developer" -> normalized to "system"
        saw_developer_role.store(false, Ordering::SeqCst);
        saw_system_role.store(false, Ordering::SeqCst);
        let dev_resp = http
            .post(format!("{base}/chat/completions"))
            .bearer_auth(&token)
            .json(&json!({
                "model": "shipapp-free-auto",
                "messages": [
                    { "role": "developer", "content": "Act concisely." },
                    { "role": "user", "content": "Test developer role" }
                ]
            }))
            .send()
            .await
            .unwrap();
        assert_eq!(dev_resp.status().as_u16(), 200);
        assert!(
            !saw_developer_role.load(Ordering::SeqCst),
            "role 'developer' must be normalized before upstream"
        );
        assert!(
            saw_system_role.load(Ordering::SeqCst),
            "normalized 'system' role expected upstream"
        );

        // GET /v1/router/logs?limit=10 (no secrets)
        let logs_resp = http
            .get(format!("{base}/router/logs?limit=10"))
            .bearer_auth(&token)
            .send()
            .await
            .unwrap();
        assert_eq!(logs_resp.status().as_u16(), 200);
        let logs_text = logs_resp.text().await.unwrap();
        assert!(!logs_text.contains("upstream-secret-999"));
        assert!(!logs_text.contains(&token));
        let logs_json: Value = serde_json::from_str(&logs_text).unwrap();
        assert!(logs_json["count"].as_u64().unwrap_or(0) >= 3);

        // POST /v1/router/logs/clear
        let clr_resp = http
            .post(format!("{base}/router/logs/clear"))
            .bearer_auth(&token)
            .send()
            .await
            .unwrap();
        assert_eq!(clr_resp.status().as_u16(), 200);
        let clr_json: Value = clr_resp.json().await.unwrap();
        assert_eq!(clr_json["ok"], true);

        let after_resp = http
            .get(format!("{base}/router/logs?limit=10"))
            .bearer_auth(&token)
            .send()
            .await
            .unwrap();
        let after_json: Value = after_resp.json().await.unwrap();
        assert_eq!(after_json["count"], 0);

        handle.stop();
    });
}





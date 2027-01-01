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
use std::sync::atomic::{AtomicUsize, Ordering};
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


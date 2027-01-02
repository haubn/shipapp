use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use md5::{Digest, Md5};
use p256::SecretKey;
use p256::ecdsa::{Signature as P256Signature, VerifyingKey, signature::Verifier};
use ring::signature::{RSA_PKCS1_2048_8192_SHA256, UnparsedPublicKey};
use serde_json::{Value, json};
use shipapp_core::{DeviceTarget, ShipProject, load_project, save_project};
use shipapp_mcp::auth::{AppStoreConnectAuth, GooglePlayAuth};
use shipapp_mcp::config::{
    AppStoreConnectConfig, GooglePlayConfig, GoogleServiceAccount, StoreConfig,
};
use shipapp_mcp::{McpServer, serve_stdio};
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;
use tokio::sync::Mutex;

fn run_async<F: std::future::Future<Output = ()>>(fut: F) {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(fut);
}

// Synthetic test-only RSA-2048 PKCS#8 DER (base64, assembled at runtime without PEM literals).
const TEST_SYNTHETIC_RSA_PKCS8_B64: &[&str] = &[
    "MIIEvgIBADANBgkqhkiG9w0BAQEFAASCBKgwggSkAgEAAoIBAQDPWlKbgM07hO2HAeAVkVVfzQJT",
    "YgyaVmyAIJzfHz96zGeOkoTYk6g+8sUJmkpPNykmwAEkbxsND0OSdKN57mtGPwFccy/LFkomIg/R",
    "Bqb1iNLWOwsstaD65T1Dqe562o15jE4TVIq7vfeG4djq8L2ofe1RuXHNoQ75Bs329SS0KmPqBzeh",
    "k3vNekawL9giORDqfccjg2eo0RgJDu/Nac8ny7O32lVimssVU06VV3tbMKYBIZsqK7iPsac+0fAV",
    "GU2qtsQ0TPpmhzLx4UBN3AqEo6WPdTW81yLYxdeZPAZbInM8CX9Ffzh36wGKO7Ptbfu+f2/qpJXr",
    "7BiPDxn3+so9AgMBAAECggEAVB+caRtZ6F5XMZFYtNdYMDxPx719SHZsoZTZoAog6nSYRPb7r5RE",
    "S3mZ5/nxUO8bom1+aSYsbuF09CufET5hxkeUiUnwJ3A9F/h0u0R8IxxmEWU19OchTvkHIHcGWlBl",
    "2lzKZjxD5sQ88ruZEkQmZf/k8uWOHrNLjEuu7xTo1bCrhmxKG5RGtoXTy3kTmsMqcbEjE9iD6/j2",
    "bq2qcI5QX0v+ErzvIzf3ESYHPD/NlkjQJnDofaFamtsvOARrrwLvBSbJ2WqHmw2pV4stN4SEgh3Y",
    "7m3Sg/Ajdk7eHz/JMfCA1Nkd7B+j5lks3ZbgoUoyshXo93iJ7mHSFwsLvEaE3wKBgQD4wAAl+5XW",
    "t0YduK+wc/IN5o9A8k6gp8g4AlqE2fdrWpRfGI8XjFnVuO2e6HAN2RR1wKnnoP0Sm2ZiqZwJGhHq",
    "1e8B+pxG+5JLjhR6YnfUXL3x1mXQEaNt8hSJ5y0FI1p6GjKQtBDWYydRO675XHLoTaWqQge4nhHh",
    "FcO+qWlyGwKBgQDVZXH2D1u+VXhtBpvITh4jUwCzHh9D7O/We7cxwxJ7207vdgquQmgVtLJcmHo0",
    "79CmoN1iuJQh3Nd5Lg1sXGrNTdZ5tVs2LsXbR8bapHLNiMcgjYdMRZWQZXCt9lLXR64kkkOWryXp",
    "SRkPYgtmfvLh6Rd6l+XqLEk3RxnjlOi6hwKBgQCfw1FVE90M5vFVrYTJo+5XFzny0K3HaXui3YAd",
    "y5Cplqes3C0rRq18IyYa5dbyTfZiGrgFWNSx2rVLsPvSrLfNSFIVx0wQGwu/EyX75Lpp3pbweG8z",
    "z+BTgSPH3n5/ylEWEzVe0wftagmaluauqb3zjctVKsuiu4NoOX5bOpvK+QKBgQCOZlyu2z7Ye0aa",
    "Un+gIejgn6Hm5SHt/O1rDjGIRmlON2GsT/P+pxe37FXdjm52ZtWwa8Zv+0X2dt1e4wlYFy+6Asgt",
    "fYT5Wir0EiizfGuTlkNzCJ6RmhmdOuP/YlGTkSS3CNeLdSNyUjIj3sRGyE4hzJ67UyO8qYLOHWc8",
    "RAEtfwKBgBzzpBZHNZOm+qIlrNBb4UsEbmOT0tWjq9+Lmjr1XCWawHId2WvetLDxr1A7dbGxAuoy",
    "jzZtUgHrbSu0K8DxDEaOybzyFYEAlGyweCynbmdj+rmrvtYBVoUmHou9TsMzf+bUuHpcWUZzQc/Y",
    "CZ2jnKaicDYCJJENV6nmbSuB7PfW",
];

fn wrap_pem(label: &str, der: &[u8]) -> String {
    let b64 = STANDARD.encode(der);
    let mut out = format!("-----BEGIN {label}-----\n");
    for chunk in b64.as_bytes().chunks(64) {
        out.push_str(std::str::from_utf8(chunk).unwrap());
        out.push('\n');
    }
    out.push_str(&format!("-----END {label}-----\n"));
    out
}

fn synthetic_google_rsa_pem() -> String {
    let joined = TEST_SYNTHETIC_RSA_PKCS8_B64.concat();
    let der = STANDARD.decode(joined).unwrap();
    wrap_pem("PRIVATE KEY", &der)
}

/// Builds a deterministic P-256 PKCS#8 v1 PrivateKeyInfo DER **without** the optional
/// RFC 5915 `[1] publicKey` field (matching Apple `.p8` keys that `ring 0.17` rejects).
fn synthetic_apple_p8_without_pubkey() -> (SecretKey, String) {
    let scalar: [u8; 32] = [
        0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff,
        0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f,
        0x10, 0x20,
    ];
    let secret = SecretKey::from_bytes((&scalar).into()).unwrap();
    // Inner RFC 5915 ECPrivateKey ::= SEQUENCE { version(1), privateKey(OCTET STRING 32 bytes) }
    let mut ec_priv = vec![0x30, 0x25, 0x02, 0x01, 0x01, 0x04, 0x20];
    ec_priv.extend_from_slice(&scalar);
    // AlgorithmIdentifier: id-ecPublicKey (1.2.840.10045.2.1), prime256v1 (1.2.840.10045.3.1.7)
    let alg_id: &[u8] = &[
        0x30, 0x13, 0x06, 0x07, 0x2a, 0x86, 0x48, 0xce, 0x3d, 0x02, 0x01, 0x06, 0x08, 0x2a, 0x86,
        0x48, 0xce, 0x3d, 0x03, 0x01, 0x07,
    ];
    // PKCS#8 PrivateKeyInfo ::= SEQUENCE { version(0), alg_id, OCTET STRING(ec_priv) }
    let mut inner = vec![0x02, 0x01, 0x00];
    inner.extend_from_slice(alg_id);
    inner.push(0x04);
    inner.push(ec_priv.len() as u8);
    inner.extend_from_slice(&ec_priv);
    let mut der = vec![0x30, inner.len() as u8];
    der.extend_from_slice(&inner);
    (secret, wrap_pem("PRIVATE KEY", &der))
}

fn minimal_png_bytes() -> Vec<u8> {
    // 1x1 RGB PNG
    STANDARD
        .decode("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==")
        .unwrap()
}

fn unique_temp_path(name: &str) -> std::path::PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!("shipapp_mcp_test_{name}_{nanos}"))
}

#[derive(Debug, Clone)]
struct RecordedRequest {
    method: String,
    path_and_query: String,
    headers: HashMap<String, String>,
    body: Vec<u8>,
}

async fn spawn_mock_http<F>(handler: F) -> (String, Arc<Mutex<Vec<RecordedRequest>>>)
where
    F: Fn(&RecordedRequest) -> (u16, String, Vec<(String, String)>) + Send + Sync + 'static,
{
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let base_url = format!("http://127.0.0.1:{}", addr.port());
    let recorded = Arc::new(Mutex::new(Vec::new()));
    let recorded_clone = recorded.clone();
    let handler = Arc::new(handler);

    tokio::spawn(async move {
        loop {
            let Ok((mut stream, _)) = listener.accept().await else {
                break;
            };
            let recorded_c = recorded_clone.clone();
            let handler_c = handler.clone();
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

                let req = RecordedRequest {
                    method,
                    path_and_query,
                    headers,
                    body,
                };
                recorded_c.lock().await.push(req.clone());

                let (status, resp_body, extra_headers) = handler_c(&req);
                let reason = match status {
                    200 => "OK",
                    201 => "Created",
                    204 => "No Content",
                    400 => "Bad Request",
                    404 => "Not Found",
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

async fn call_tool_json(server: &McpServer, id: u64, name: &str, args: Value) -> (Value, bool) {
    let req = json!({
        "jsonrpc": "2.0",
        "id": id,
        "method": "tools/call",
        "params": { "name": name, "arguments": args }
    });
    let raw = server.handle_request(&req.to_string()).await.unwrap();
    let parsed: Value = serde_json::from_str(&raw).unwrap();
    let res = &parsed["result"];
    let is_err = res["isError"].as_bool().unwrap_or(false);
    let text = res["content"][0]["text"].as_str().unwrap_or("{}");
    let body = serde_json::from_str::<Value>(text).unwrap_or_else(|_| json!({ "raw": text }));
    (body, is_err)
}

#[test]
fn apple_es256_jwt_supports_p8_without_public_key_and_verifies() {
    let (secret, pem) = synthetic_apple_p8_without_pubkey();
    let (jwt, ttl) = AppStoreConnectAuth::build_jwt(
        "12345678-1234-1234-1234-1234567890ab",
        "KEY1234567",
        &pem,
        &["GET /v1/apps".to_string()],
    )
    .expect("p256 must parse Apple .p8 without RFC 5915 [1] publicKey");
    assert_eq!(ttl, 1140);

    let parts: Vec<&str> = jwt.split('.').collect();
    assert_eq!(parts.len(), 3);
    let header: Value = serde_json::from_slice(&URL_SAFE_NO_PAD.decode(parts[0]).unwrap()).unwrap();
    let claims: Value = serde_json::from_slice(&URL_SAFE_NO_PAD.decode(parts[1]).unwrap()).unwrap();
    assert_eq!(header["alg"], "ES256");
    assert_eq!(header["kid"], "KEY1234567");
    assert_eq!(claims["aud"], "appstoreconnect-v1");
    assert_eq!(claims["iss"], "12345678-1234-1234-1234-1234567890ab");
    assert_eq!(claims["scope"][0], "GET /v1/apps");

    let sig_bytes = URL_SAFE_NO_PAD.decode(parts[2]).unwrap();
    assert_eq!(sig_bytes.len(), 64);
    let sig = P256Signature::from_slice(&sig_bytes).unwrap();
    let verifying = VerifyingKey::from(secret.public_key());
    let signing_input = format!("{}.{}", parts[0], parts[1]);
    verifying
        .verify(signing_input.as_bytes(), &sig)
        .expect("ES256 signature must verify cleanly");
}

#[test]
fn google_play_rs256_jwt_signs_and_verifies() {
    let pem = synthetic_google_rsa_pem();
    let sa = GoogleServiceAccount {
        client_email: "bot@example.iam.gserviceaccount.com".to_string(),
        private_key: pem.clone(),
        token_uri: Some("https://oauth2.googleapis.com/token".to_string()),
        project_id: Some("example-proj".to_string()),
    };
    let jwt =
        GooglePlayAuth::build_service_account_jwt(&sa, "https://oauth2.googleapis.com/token")
            .expect("RS256 JWT signing must succeed");

    let parts: Vec<&str> = jwt.split('.').collect();
    assert_eq!(parts.len(), 3);
    let header: Value = serde_json::from_slice(&URL_SAFE_NO_PAD.decode(parts[0]).unwrap()).unwrap();
    let claims: Value = serde_json::from_slice(&URL_SAFE_NO_PAD.decode(parts[1]).unwrap()).unwrap();
    assert_eq!(header["alg"], "RS256");
    assert_eq!(claims["iss"], "bot@example.iam.gserviceaccount.com");
    assert_eq!(claims["scope"], "https://www.googleapis.com/auth/androidpublisher");

    let key_pair = shipapp_mcp::auth::load_google_rsa_key(&pem).unwrap();
    use ring::signature::KeyPair;
    let pub_key = UnparsedPublicKey::new(
        &RSA_PKCS1_2048_8192_SHA256,
        key_pair.public_key().as_ref(),
    );
    let sig_bytes = URL_SAFE_NO_PAD.decode(parts[2]).unwrap();
    let signing_input = format!("{}.{}", parts[0], parts[1]);
    pub_key
        .verify(signing_input.as_bytes(), &sig_bytes)
        .expect("RS256 signature must verify cleanly");
}

#[test]
fn google_play_mock_end_to_end_caches_token_and_uploads_media() {
    run_async(async {
    let token_hits = Arc::new(AtomicUsize::new(0));
    let token_hits_c = token_hits.clone();
    let png = minimal_png_bytes();
    let png_path = unique_temp_path("gplay.png");
    std::fs::write(&png_path, &png).unwrap();

    let (base_url, recorded) = spawn_mock_http(move |req| {
        if req.path_and_query == "/oauth/token" {
            token_hits_c.fetch_add(1, Ordering::SeqCst);
            return (
                200,
                json!({ "access_token": "mock-gplay-tok", "expires_in": 3600 }).to_string(),
                vec![],
            );
        }
        if req.method == "POST" && req.path_and_query.ends_with("/edits") {
            return (200, json!({ "id": "edit-42" }).to_string(), vec![]);
        }
        if req.method == "GET" && req.path_and_query.ends_with("/edits/edit-42/listings") {
            return (
                200,
                json!({ "listings": [{ "language": "en-US", "title": "ShipApp" }] }).to_string(),
                vec![],
            );
        }
        if req.method == "PATCH" && req.path_and_query.ends_with("/edits/edit-42/listings/en-US") {
            return (
                200,
                json!({ "language": "en-US", "title": "ShipApp Pro" }).to_string(),
                vec![],
            );
        }
        if req.method == "POST"
            && req
                .path_and_query
                .starts_with("/upload/androidpublisher/v3/applications/com.test.app/edits/edit-42/listings/en-US/phoneScreenshots")
        {
            return (
                200,
                json!({ "image": { "id": "img-1", "url": "https://cdn.example/img-1.png" } }).to_string(),
                vec![],
            );
        }
        if req.method == "GET" && req.path_and_query.ends_with("/edits/edit-42/tracks") {
            return (200, json!({ "tracks": [{ "track": "production" }] }).to_string(), vec![]);
        }
        if req.method == "PUT" && req.path_and_query.ends_with("/edits/edit-42/tracks/internal") {
            return (200, json!({ "track": "internal" }).to_string(), vec![]);
        }
        if req.method == "GET" && req.path_and_query.contains("/reviews") {
            return (200, json!({ "reviews": [{ "reviewId": "r1" }] }).to_string(), vec![]);
        }
        if req.method == "POST" && req.path_and_query.ends_with("/reviews/r1:reply") {
            return (200, json!({ "result": { "replyText": "Thanks!" } }).to_string(), vec![]);
        }
        if req.method == "POST" && req.path_and_query.ends_with("/edits/edit-42:validate") {
            return (200, json!({ "id": "edit-42" }).to_string(), vec![]);
        }
        if req.method == "POST" && req.path_and_query.ends_with("/edits/edit-42:commit") {
            return (200, json!({ "id": "edit-42" }).to_string(), vec![]);
        }
        (404, json!({ "error": { "code": 404, "message": "not found" } }).to_string(), vec![])
    })
    .await;

    let sa = GoogleServiceAccount {
        client_email: "bot@example.iam.gserviceaccount.com".to_string(),
        private_key: synthetic_google_rsa_pem(),
        token_uri: Some(format!("{base_url}/oauth/token")),
        project_id: Some("mock-proj".to_string()),
    };
    let server = McpServer::new(StoreConfig {
        google_play: GooglePlayConfig {
            service_account_json: Some(serde_json::to_string(&sa).unwrap()),
            default_package_name: Some("com.test.app".to_string()),
            api_base_url: base_url.clone(),
            token_url_override: Some(format!("{base_url}/oauth/token")),
            ..Default::default()
        },
        app_store: AppStoreConnectConfig::default(),
        ai: shipapp_ai::AiConfig::default(),
        ..Default::default()
    });

    let (edit, err) = call_tool_json(&server, 1, "gplay_create_edit", json!({})).await;
    assert!(!err, "create_edit failed: {edit}");
    assert_eq!(edit["id"], "edit-42");

    let (_, err) = call_tool_json(&server, 2, "gplay_list_listings", json!({ "edit_id": "edit-42" })).await;
    assert!(!err);

    let (upd, err) = call_tool_json(
        &server,
        3,
        "gplay_update_listing",
        json!({ "edit_id": "edit-42", "language": "en-US", "title": "ShipApp Pro" }),
    )
    .await;
    assert!(!err && upd["committed"] == false);

    let (img, err) = call_tool_json(
        &server,
        4,
        "gplay_upload_image",
        json!({
            "edit_id": "edit-42",
            "language": "en-US",
            "image_type": "phoneScreenshots",
            "file_path": png_path.display().to_string(),
            "ai_generated_state": "aiGeneratedStateNotAiGenerated"
        }),
    )
    .await;
    assert!(!err, "upload_image failed: {img}");

    let (_, err) = call_tool_json(&server, 5, "gplay_list_tracks", json!({ "edit_id": "edit-42" })).await;
    assert!(!err);
    let (_, err) = call_tool_json(
        &server,
        6,
        "gplay_update_track",
        json!({ "edit_id": "edit-42", "track": "internal", "releases": [{ "status": "completed", "versionCodes": ["1"] }] }),
    )
    .await;
    assert!(!err);
    let (_, err) = call_tool_json(&server, 7, "gplay_list_reviews", json!({ "max_results": 10 })).await;
    assert!(!err);
    let (_, err) = call_tool_json(
        &server,
        8,
        "gplay_reply_review",
        json!({ "review_id": "r1", "reply_text": "Thanks!" }),
    )
    .await;
    assert!(!err);
    // Reject >350 char reply client-side
    let (_, too_long_err) = call_tool_json(
        &server,
        9,
        "gplay_reply_review",
        json!({ "review_id": "r1", "reply_text": "a".repeat(351) }),
    )
    .await;
    assert!(too_long_err);
    let (_, err) = call_tool_json(&server, 10, "gplay_validate_edit", json!({ "edit_id": "edit-42" })).await;
    assert!(!err);
    let (_, err) = call_tool_json(&server, 11, "gplay_commit_edit", json!({ "edit_id": "edit-42" })).await;
    assert!(!err);

    assert_eq!(token_hits.load(Ordering::SeqCst), 1, "OAuth2 token must be cached");
    let reqs = recorded.lock().await;
    let upload_req = reqs
        .iter()
        .find(|r| r.path_and_query.starts_with("/upload/androidpublisher/v3/"))
        .expect("upload request must be recorded");
    assert!(upload_req.path_and_query.contains("uploadType=media"));
    assert!(upload_req.path_and_query.contains("aiGeneratedState=aiGeneratedStateNotAiGenerated"));
    assert_eq!(upload_req.headers.get("content-type").map(String::as_str), Some("image/png"));
    assert_eq!(upload_req.body, png);

    let _ = std::fs::remove_file(&png_path);
    });
}

#[test]
fn app_store_mock_end_to_end_verifies_3step_upload_and_no_bearer_on_presigned() {
    run_async(async {
    let (_secret, pem) = synthetic_apple_p8_without_pubkey();
    let png = minimal_png_bytes();
    let expected_md5 = hex::encode(Md5::digest(&png));
    let png_path = unique_temp_path("asc.png");
    std::fs::write(&png_path, &png).unwrap();

    // Separate mock host for pre-signed chunk upload URLs to verify zero Authorization leakage.
    let (upload_base, upload_recorded) = spawn_mock_http(|req| {
        if req.method == "PUT" && req.path_and_query == "/presigned/shot-1" {
            return (200, "{}".to_string(), vec![]);
        }
        (404, "{}".to_string(), vec![])
    })
    .await;

    let upload_url = format!("{upload_base}/presigned/shot-1");
    let png_len = png.len();

    let (asc_base, asc_recorded) = spawn_mock_http(move |req| {
        if !req
            .headers
            .get("authorization")
            .is_some_and(|v| v.starts_with("Bearer "))
        {
            return (
                401,
                json!({ "errors": [{ "title": "Unauthorized", "detail": "Missing bearer" }] }).to_string(),
                vec![],
            );
        }
        if req.method == "GET" && req.path_and_query.starts_with("/v1/apps?") {
            return (200, json!({ "data": [{ "id": "1001", "type": "apps" }] }).to_string(), vec![]);
        }
        if req.method == "GET" && req.path_and_query.starts_with("/v1/apps/1001/appStoreVersions") {
            return (200, json!({ "data": [{ "id": "ver-1" }] }).to_string(), vec![]);
        }
        if req.method == "GET" && req.path_and_query == "/v1/appStoreVersions/ver-1/appStoreVersionLocalizations" {
            return (
                200,
                json!({
                    "data": [{ "id": "loc-en", "attributes": { "locale": "en-US" } }]
                })
                .to_string(),
                vec![],
            );
        }
        if req.method == "PATCH" && req.path_and_query == "/v1/appStoreVersionLocalizations/loc-en" {
            return (200, json!({ "data": { "id": "loc-en" } }).to_string(), vec![]);
        }
        if req.method == "GET" && req.path_and_query.starts_with("/v1/appStoreVersionLocalizations/loc-en/appScreenshotSets") {
            return (200, json!({ "data": [] }).to_string(), vec![]);
        }
        if req.method == "POST" && req.path_and_query == "/v1/appScreenshotSets" {
            return (201, json!({ "data": { "id": "set-67" } }).to_string(), vec![]);
        }
        if req.method == "POST" && req.path_and_query == "/v1/appScreenshots" {
            return (
                201,
                json!({
                    "data": {
                        "id": "shot-1",
                        "attributes": {
                            "uploadOperations": [{
                                "method": "PUT",
                                "url": upload_url,
                                "length": png_len,
                                "offset": 0,
                                "requestHeaders": [{ "name": "Content-Type", "value": "image/png" }]
                            }]
                        }
                    }
                })
                .to_string(),
                vec![],
            );
        }
        if req.method == "PATCH" && req.path_and_query == "/v1/appScreenshots/shot-1" {
            return (200, json!({ "data": { "id": "shot-1" } }).to_string(), vec![]);
        }
        if req.method == "GET" && req.path_and_query.starts_with("/v1/apps/1001/customerReviews") {
            return (200, json!({ "data": [{ "id": "rev-99" }] }).to_string(), vec![]);
        }
        if req.method == "POST" && req.path_and_query == "/v1/customerReviewResponses" {
            return (201, json!({ "data": { "id": "resp-99" } }).to_string(), vec![]);
        }
        if req.method == "POST" && req.path_and_query == "/v1/reviewSubmissions" {
            return (201, json!({ "data": { "id": "sub-1" } }).to_string(), vec![]);
        }
        if req.method == "POST" && req.path_and_query == "/v1/reviewSubmissionItems" {
            return (201, json!({ "data": { "id": "item-1" } }).to_string(), vec![]);
        }
        if req.method == "PATCH" && req.path_and_query == "/v1/reviewSubmissions/sub-1" {
            return (200, json!({ "data": { "id": "sub-1", "attributes": { "state": "WAITING_FOR_REVIEW" } } }).to_string(), vec![]);
        }
        (404, json!({ "errors": [{ "title": "Not Found", "detail": req.path_and_query }] }).to_string(), vec![])
    })
    .await;

    let server = McpServer::new(StoreConfig {
        google_play: GooglePlayConfig::default(),
        app_store: AppStoreConnectConfig {
            issuer_id: Some("12345678-1234-1234-1234-1234567890ab".to_string()),
            key_id: Some("KEY1234567".to_string()),
            private_key_pem: Some(pem),
            default_app_id: Some("1001".to_string()),
            api_base_url: asc_base,
            ..Default::default()
        },
        ai: shipapp_ai::AiConfig::default(),
        ..Default::default()
    });

    let (_, err) = call_tool_json(&server, 1, "appstore_list_apps", json!({ "limit": 10 })).await;
    assert!(!err);
    let (_, err) = call_tool_json(&server, 2, "appstore_list_versions", json!({ "platform": "IOS" })).await;
    assert!(!err);
    let (_, err) = call_tool_json(
        &server,
        3,
        "appstore_upsert_version_localization",
        json!({ "version_id": "ver-1", "locale": "en-US", "whats_new": "Bug fixes" }),
    )
    .await;
    assert!(!err);

    let (up, err) = call_tool_json(
        &server,
        4,
        "appstore_upload_screenshot",
        json!({
            "version_localization_id": "loc-en",
            "display_type": "APP_IPHONE_67",
            "file_path": png_path.display().to_string(),
        }),
    )
    .await;
    assert!(!err, "upload_screenshot failed: {up}");
    assert_eq!(up["source_file_checksum_md5"], expected_md5);
    assert_eq!(up["operations_executed"], 1);

    let (_, err) = call_tool_json(&server, 5, "appstore_list_customer_reviews", json!({})).await;
    assert!(!err);
    let (_, err) = call_tool_json(
        &server,
        6,
        "appstore_reply_customer_review",
        json!({ "review_id": "rev-99", "response_body": "Thank you!" }),
    )
    .await;
    assert!(!err);

    let (draft, err) = call_tool_json(
        &server,
        7,
        "appstore_submit_for_review",
        json!({ "version_id": "ver-1", "platform": "IOS", "confirm_submit": false }),
    )
    .await;
    assert!(!err && draft["submitted"] == false);

    let (live, err) = call_tool_json(
        &server,
        8,
        "appstore_submit_for_review",
        json!({ "version_id": "ver-1", "platform": "IOS", "confirm_submit": true }),
    )
    .await;
    assert!(!err && live["submitted"] == true);

    // Ensure pre-signed chunk upload URL never received Apple Bearer JWT
    let presigned_reqs = upload_recorded.lock().await;
    assert_eq!(presigned_reqs.len(), 1);
    assert!(
        !presigned_reqs[0].headers.contains_key("authorization"),
        "Pre-signed upload URL must NEVER receive Authorization header"
    );
    assert_eq!(presigned_reqs[0].body, png);

    // Verify commit PATCH included matching MD5 checksum
    let asc_reqs = asc_recorded.lock().await;
    let commit_req = asc_reqs
        .iter()
        .find(|r| r.method == "PATCH" && r.path_and_query == "/v1/appScreenshots/shot-1")
        .unwrap();
    let commit_json: Value = serde_json::from_slice(&commit_req.body).unwrap();
    assert_eq!(commit_json["data"]["attributes"]["uploaded"], true);
    assert_eq!(
        commit_json["data"]["attributes"]["sourceFileChecksum"],
        expected_md5
    );

    let _ = std::fs::remove_file(&png_path);
    });
}

#[test]
fn mcp_stdio_protocol_tools_resources_prompts_and_bridge() {
    run_async(async {
    let tmp_dir = unique_temp_path("bridge");
    std::fs::create_dir_all(&tmp_dir).unwrap();
    let proj_path = tmp_dir.join("demo.shipapp.json");
    let out_dir = tmp_dir.join("dist");
    let mut demo = ShipProject::demo_project();
    demo.locales.truncate(1);
    demo.slides.truncate(1);
    demo.enabled_targets = vec![
        shipapp_core::DeviceTarget::IosPhone63,
        shipapp_core::DeviceTarget::PlayPhonePortrait,
    ];
    demo.export.include_ios_iconset = false;
    demo.export.include_android_mipmap = false;
    save_project(&proj_path, &demo).unwrap();

    let server = Arc::new(McpServer::new(StoreConfig::default()));
    let requests = [
        json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": { "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": "test", "version": "1" } } }),
        json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
        json!({ "jsonrpc": "2.0", "id": 2, "method": "ping" }),
        json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/list" }),
        json!({ "jsonrpc": "2.0", "id": 4, "method": "resources/list" }),
        json!({ "jsonrpc": "2.0", "id": 5, "method": "resources/read", "params": { "uri": "shipapp://specs/2026" } }),
        json!({ "jsonrpc": "2.0", "id": 6, "method": "resources/read", "params": { "uri": "shipapp://locales/popular" } }),
        json!({ "jsonrpc": "2.0", "id": 7, "method": "resources/read", "params": { "uri": "shipapp://auth/setup-guide" } }),
        json!({ "jsonrpc": "2.0", "id": 8, "method": "prompts/list" }),
        json!({ "jsonrpc": "2.0", "id": 9, "method": "prompts/get", "params": { "name": "sync_shipapp_to_stores", "arguments": { "project_path": "demo.shipapp.json" } } }),
        json!({ "jsonrpc": "2.0", "id": 10, "method": "tools/call", "params": { "name": "store_auth_status", "arguments": {} } }),
        json!({ "jsonrpc": "2.0", "id": 11, "method": "tools/call", "params": { "name": "shipapp_validate_project", "arguments": { "project_path": proj_path.display().to_string(), "lang": "en" } } }),
        json!({ "jsonrpc": "2.0", "id": 12, "method": "tools/call", "params": { "name": "shipapp_export_assets", "arguments": { "project_path": proj_path.display().to_string(), "out_dir": out_dir.display().to_string(), "layout": "fastlane", "format": "png", "zip": false } } }),
        json!({ "jsonrpc": "2.0", "id": 13, "method": "tools/call", "params": { "name": "shipapp_sync_google_play_assets", "arguments": { "project_path": proj_path.display().to_string(), "export_dir": out_dir.display().to_string(), "dry_run": true } } }),
        json!({ "jsonrpc": "2.0", "id": 14, "method": "tools/call", "params": { "name": "shipapp_sync_app_store_assets", "arguments": { "project_path": proj_path.display().to_string(), "export_dir": out_dir.display().to_string(), "dry_run": true } } }),
    ];
    let mut input = String::new();
    for r in &requests {
        input.push_str(&r.to_string());
        input.push('\n');
    }

    let mut output = Vec::new();
    serve_stdio(server, BufReader::new(input.as_bytes()), &mut output)
        .await
        .unwrap();
    let lines: Vec<Value> = String::from_utf8(output)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    // 15 messages minus 1 notification = 14 responses
    assert_eq!(lines.len(), 14);
    assert_eq!(lines[0]["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(lines[2]["result"]["tools"].as_array().unwrap().len(), 51);
    assert_eq!(lines[3]["result"]["resources"].as_array().unwrap().len(), 4);
    assert_eq!(lines[7]["result"]["prompts"].as_array().unwrap().len(), 4);

    // Confirm export wrote zero garbage and dry-run sync discovered files
    let export_text = lines[11]["result"]["content"][0]["text"].as_str().unwrap();
    let export_json: Value = serde_json::from_str(export_text).unwrap();
    assert!(export_json["files_written_count"].as_u64().unwrap() > 0);

    let gplay_dry: Value =
        serde_json::from_str(lines[12]["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(gplay_dry["dry_run"], true);
    assert!(gplay_dry["total_files"].as_u64().unwrap() > 0);

    let asc_dry: Value =
        serde_json::from_str(lines[13]["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(asc_dry["dry_run"], true);
    assert!(asc_dry["total_files"].as_u64().unwrap() > 0);

    let _ = std::fs::remove_dir_all(&tmp_dir);
    });
}

#[test]
fn mcp_ai_tools_execute_against_mock_openai() {
    run_async(async {
        let (base_url, _) = spawn_mock_http(|req| {
            if req.path_and_query == "/v1/chat/completions" {
                let body: Value = serde_json::from_slice(&req.body).unwrap();
                let user = body["messages"][1]["content"].as_str().unwrap_or("");
                let content = if user.contains("Reviews:") {
                    json!({
                        "replies": [{
                            "review_id": "rv1",
                            "language": "en",
                            "category": "praise",
                            "reply_text": "Thanks for using ShipApp!"
                        }]
                    })
                } else if user.contains("Optimize the listing") || user.contains("Current metadata:") {
                    json!({
                        "optimized": { "title": "ShipApp Studio" },
                        "recommendations": ["Add keyword"],
                        "char_counts": { "title": 14 }
                    })
                } else {
                    json!({
                        "slides": [{ "badge": "NEW", "headline": "AI Copy", "subtitle": "Fast assets." }],
                        "feature_graphic": { "badge": "PRO", "headline": "ShipApp", "tagline": "Ship faster" },
                        "store_listing": {}
                    })
                };
                return (
                    200,
                    json!({ "choices": [{ "message": { "content": content.to_string() } }] }).to_string(),
                    vec![],
                );
            }
            (404, "{}".to_string(), vec![])
        })
        .await;

        let mut ai = shipapp_ai::AiConfig::for_provider(shipapp_ai::AiProviderKind::OpenAi);
        ai.api_key = "sk-mcp-mock-123456".to_string();
        ai.base_url = format!("{base_url}/v1");

        let server = McpServer::new(StoreConfig {
            ai,
            ..Default::default()
        });

        let (st, err) = call_tool_json(&server, 1, "ai_config_status", json!({})).await;
        assert!(!err);
        assert_eq!(st["configured"], true);
        assert!(!st.to_string().contains("sk-mcp-mock-123456"));

        let (rst, err) = call_tool_json(&server, 10, "ai_router_status", json!({})).await;
        assert!(!err && rst.get("healthy_accounts").is_some());
        assert!(!rst.to_string().contains("sk-mcp-mock-123456"));

        let (qst, err) = call_tool_json(&server, 11, "ai_quota_status", json!({})).await;
        assert!(!err && qst.get("day_key").is_some() && qst.get("month_key").is_some());
        assert!(!qst.to_string().contains("sk-mcp-mock-123456"));

        let (qrst, err) = call_tool_json(
            &server,
            12,
            "ai_quota_reset",
            json!({ "scope": "cooldowns" }),
        )
        .await;
        assert!(!err && qrst["ok"] == true && qrst["scope"] == "cooldowns");

        let (aso, err) = call_tool_json(
            &server,
            2,
            "ai_generate_aso_copy",
            json!({ "app_description": "App store screenshot maker", "slide_count": 1 }),
        )
        .await;
        assert!(!err && aso["result"]["slides"][0]["headline"] == "AI Copy");

        let (drafts, err) = call_tool_json(
            &server,
            3,
            "ai_draft_review_replies",
            json!({
                "platform": "google_play",
                "reviews": [{ "review_id": "rv1", "text": "Love this app!" }]
            }),
        )
        .await;
        assert!(!err && drafts["auto_posted"] == false && drafts["drafts"].as_array().unwrap().len() == 1);

        let (opt, err) = call_tool_json(
            &server,
            4,
            "ai_optimize_store_metadata",
            json!({
                "platform": "google_play",
                "locale": "en-US",
                "app_name": "ShipApp",
                "current_metadata": { "title": "ShipApp" }
            }),
        )
        .await;
        assert!(!err && opt["optimized"]["title"] == "ShipApp Studio");
    });
}

#[test]
fn mcp_ai_autopublish_end_to_end_updates_google_play_and_app_store() {
    run_async(async {
        use base64::Engine;
        use base64::engine::general_purpose::STANDARD;

        let tmp = unique_temp_path("autopub_e2e");
        std::fs::create_dir_all(&tmp).unwrap();
        let proj_path = tmp.join("app.shipapp.json");
        let mut proj = ShipProject::demo_project();
        proj.slides.truncate(1);
        proj.enabled_targets = vec![DeviceTarget::IosPhone63, DeviceTarget::PlayPhonePortrait];
        proj.export.include_app_store_icon = false;
        proj.export.include_google_play_icon = false;
        proj.export.include_ios_iconset = false;
        proj.export.include_android_mipmap = false;
        proj.export.create_zip = false;
        save_project(&proj_path, &proj).unwrap();

        let png_b64 = STANDARD.encode(minimal_png_bytes());
        let png_b64_c = png_b64.clone();
        let base_slot = Arc::new(tokio::sync::Mutex::new(String::new()));
        let base_slot_c = base_slot.clone();

        let (base_url, recorded) = spawn_mock_http(move |req| {
            let path = req.path_and_query.as_str();
            // OpenAI chat completions
            if path == "/v1/chat/completions" {
                let content = json!({
                    "locales": {
                        "en-US": {
                            "slides": [{"badge": "FOCUS", "headline": "Win Your Day", "subtitle": "Plan smart."}],
                            "feature_graphic": {"badge": "NEW", "headline": "ShipApp", "tagline": "Daily focus"},
                            "store_listing": {
                                "app_store_name": "ShipApp Focus",
                                "app_store_subtitle": "Daily Tasks",
                                "app_store_keywords": "tasks,focus,planner",
                                "app_store_promotional_text": "Promo EN",
                                "app_store_description": "Full EN App Store description",
                                "app_store_whats_new": "AI SEO Pack",
                                "play_title": "ShipApp EN",
                                "play_short_description": "Plan tasks fast in EN.",
                                "play_full_description": "Full EN Play Store description."
                            },
                            "visual_brief": {
                                "slide_bg_prompt": "Deep indigo glow",
                                "feature_bg_prompt": "Indigo horizon banner"
                            }
                        },
                        "vi": {
                            "slides": [{"badge": "TẬP TRUNG", "headline": "Làm chủ ngày mới", "subtitle": "Kế hoạch thông minh."}],
                            "feature_graphic": {"badge": "MỚI", "headline": "ShipApp", "tagline": "Tập trung mỗi ngày"},
                            "store_listing": {
                                "app_store_name": "ShipApp Việt",
                                "app_store_subtitle": "Quản lý công việc",
                                "app_store_keywords": "công việc,tập trung,kế hoạch",
                                "app_store_promotional_text": "Ưu đãi VI",
                                "app_store_description": "Mô tả App Store tiếng Việt.",
                                "app_store_whats_new": "Tối ưu SEO AI.",
                                "play_title": "ShipApp VI",
                                "play_short_description": "Quản lý công việc nhanh gọn.",
                                "play_full_description": "Mô tả Google Play tiếng Việt."
                            },
                            "visual_brief": {
                                "slide_bg_prompt": "Warm coral glow",
                                "feature_bg_prompt": "Coral sunrise banner"
                            }
                        }
                    }
                });
                return (
                    200,
                    json!({ "choices": [{ "message": { "content": content.to_string() } }] })
                        .to_string(),
                    vec![],
                );
            }
            if path == "/v1/images/generations" {
                return (200, json!({ "data": [{ "b64_json": png_b64_c }] }).to_string(), vec![]);
            }
            // Google Play OAuth & Android Publisher v3
            if path == "/oauth/token" {
                return (
                    200,
                    json!({ "access_token": "tok-auto", "expires_in": 3600 }).to_string(),
                    vec![],
                );
            }
            if req.method == "POST" && path.ends_with("/edits") {
                return (200, json!({ "id": "edit-auto" }).to_string(), vec![]);
            }
            if req.method == "PUT" && path.contains("/edits/edit-auto/listings/") {
                return (200, json!({ "ok": true }).to_string(), vec![]);
            }
            if req.method == "POST" && path.starts_with("/upload/androidpublisher/v3/") {
                return (200, json!({ "image": { "id": "gp-img" } }).to_string(), vec![]);
            }
            if req.method == "POST" && path.ends_with("/edits/edit-auto:validate") {
                return (200, json!({ "id": "edit-auto" }).to_string(), vec![]);
            }
            // Apple App Store Connect v1
            if req.method == "GET" && path.ends_with("/appStoreVersionLocalizations") {
                return (
                    200,
                    json!({
                        "data": [{ "id": "vl-en", "attributes": { "locale": "en-US" } }]
                    })
                    .to_string(),
                    vec![],
                );
            }
            if req.method == "PATCH" && path.starts_with("/v1/appStoreVersionLocalizations/") {
                return (200, json!({ "data": { "id": "vl-en" } }).to_string(), vec![]);
            }
            if req.method == "POST" && path == "/v1/appStoreVersionLocalizations" {
                return (201, json!({ "data": { "id": "vl-vi" } }).to_string(), vec![]);
            }
            if req.method == "GET" && path.ends_with("/appInfos") {
                return (
                    200,
                    json!({
                        "data": [{ "id": "info-1", "attributes": { "appStoreState": "PREPARE_FOR_SUBMISSION" } }]
                    })
                    .to_string(),
                    vec![],
                );
            }
            if req.method == "GET" && path.ends_with("/appInfoLocalizations") {
                return (
                    200,
                    json!({
                        "data": [{ "id": "ail-en", "attributes": { "locale": "en-US" } }]
                    })
                    .to_string(),
                    vec![],
                );
            }
            if req.method == "PATCH" && path.starts_with("/v1/appInfoLocalizations/") {
                return (200, json!({ "data": { "id": "ail-en" } }).to_string(), vec![]);
            }
            if req.method == "POST" && path == "/v1/appInfoLocalizations" {
                return (201, json!({ "data": { "id": "ail-vi" } }).to_string(), vec![]);
            }
            if req.method == "GET" && path.contains("/appScreenshotSets") {
                return (200, json!({ "data": [] }).to_string(), vec![]);
            }
            if req.method == "POST" && path == "/v1/appScreenshotSets" {
                return (201, json!({ "data": { "id": "set-auto" } }).to_string(), vec![]);
            }
            if req.method == "POST" && path == "/v1/appScreenshots" {
                let b = base_slot_c.try_lock().map(|g| g.clone()).unwrap_or_default();
                let req_json: Value = serde_json::from_slice(&req.body).unwrap_or_default();
                let file_size = req_json["data"]["attributes"]["fileSize"]
                    .as_u64()
                    .unwrap_or(0);
                return (
                    201,
                    json!({
                        "data": {
                            "id": "shot-auto",
                            "attributes": {
                                "uploadOperations": [{
                                    "method": "PUT",
                                    "url": format!("{b}/presigned/shot"),
                                    "offset": 0,
                                    "length": file_size,
                                    "requestHeaders": []
                                }]
                            }
                        }
                    })
                    .to_string(),
                    vec![],
                );
            }
            if req.method == "PUT" && path == "/presigned/shot" {
                return (200, "".to_string(), vec![]);
            }
            if req.method == "PATCH" && path.starts_with("/v1/appScreenshots/") {
                return (200, json!({ "data": { "id": "shot-auto" } }).to_string(), vec![]);
            }
            (404, json!({ "error": format!("unmocked {} {}", req.method, path) }).to_string(), vec![])
        })
        .await;
        *base_slot.lock().await = base_url.clone();

        let sa = GoogleServiceAccount {
            client_email: "bot@example.iam.gserviceaccount.com".to_string(),
            private_key: synthetic_google_rsa_pem(),
            token_uri: Some(format!("{base_url}/oauth/token")),
            project_id: Some("mock-proj".to_string()),
        };
        let mut ai = shipapp_ai::AiConfig::for_provider(shipapp_ai::AiProviderKind::OpenAi);
        ai.base_url = format!("{base_url}/v1");
        ai.api_key = "sk-auto-mock".to_string();

        let server = McpServer::new(StoreConfig {
            google_play: GooglePlayConfig {
                service_account_json: Some(serde_json::to_string(&sa).unwrap()),
                default_package_name: Some("com.test.auto".to_string()),
                api_base_url: base_url.clone(),
                token_url_override: Some(format!("{base_url}/oauth/token")),
                ..Default::default()
            },
            app_store: AppStoreConnectConfig {
                issuer_id: Some("12345678-1234-1234-1234-1234567890ab".to_string()),
                key_id: Some("KEY1234567".to_string()),
                private_key_pem: Some(synthetic_apple_p8_without_pubkey().1),
                default_app_id: Some("1001".to_string()),
                api_base_url: base_url.clone(),
                ..Default::default()
            },
            ai,
            ..Default::default()
        });

        // 1. Dry-run must NOT mutate the project or hit store write APIs
        let (dry, err) = call_tool_json(
            &server,
            1,
            "ai_autopublish_to_stores",
            json!({
                "project_path": proj_path.display().to_string(),
                "app_description": "Smart planner",
                "locales": "en-US,vi",
                "version_id": "ver-1",
                "generate_seo": true,
                "generate_images": true,
                "dry_run": true
            }),
        )
        .await;
        assert!(!err, "dry_run failed: {dry}");
        assert_eq!(dry["dry_run"], true);
        assert_eq!(dry["saved_project"], false);
        assert_eq!(dry["seo_pack_summary"]["images_generated"], 4);
        assert_eq!(dry["google_play"]["planned_metadata"].as_array().unwrap().len(), 2);
        assert_eq!(dry["app_store"]["planned_metadata"].as_array().unwrap().len(), 2);
        assert!(load_project(&proj_path).unwrap().store_listings.is_empty());

        // 2. Live run (commit_google_play=false) updates both Play & App Store Connect
        recorded.lock().await.clear();
        let (live, err) = call_tool_json(
            &server,
            2,
            "ai_autopublish_to_stores",
            json!({
                "project_path": proj_path.display().to_string(),
                "app_description": "Smart planner",
                "locales": "en-US,vi",
                "version_id": "ver-1",
                "generate_seo": true,
                "generate_images": false,
                "dry_run": false,
                "commit_google_play": false
            }),
        )
        .await;
        assert!(!err, "live failed: {live}");
        assert_eq!(live["saved_project"], true);
        assert_eq!(live["google_play"]["committed"], false);
        assert_eq!(live["google_play"]["metadata_updated"].as_array().unwrap().len(), 2);
        assert_eq!(live["app_store"]["metadata_updated"].as_array().unwrap().len(), 2);
        assert_eq!(live["app_store"]["app_info_updated"].as_array().unwrap().len(), 2);

        let reqs = recorded.lock().await;
        assert!(reqs.iter().any(|r| r.method == "PUT" && r.path_and_query.ends_with("/edits/edit-auto/listings/en-US")));
        assert!(reqs.iter().any(|r| r.method == "PUT" && r.path_and_query.ends_with("/edits/edit-auto/listings/vi")));
        assert!(!reqs.iter().any(|r| r.path_and_query.ends_with(":commit")));
        assert!(reqs.iter().any(|r| r.method == "PATCH" && r.path_and_query == "/v1/appInfoLocalizations/ail-en"));
        assert!(reqs.iter().any(|r| r.method == "POST" && r.path_and_query == "/v1/appInfoLocalizations"));
        assert!(reqs.iter().any(|r| r.method == "PATCH" && r.path_and_query == "/v1/appStoreVersionLocalizations/vl-en"));
        assert!(reqs.iter().any(|r| r.method == "POST" && r.path_and_query == "/v1/appStoreVersionLocalizations"));

        // Presigned upload must never carry Authorization header
        for pr in reqs.iter().filter(|r| r.path_and_query == "/presigned/shot") {
            assert!(!pr.headers.contains_key("authorization"));
        }

        // Project file now contains persisted localized SEO listings
        let reloaded = load_project(&proj_path).unwrap();
        assert_eq!(reloaded.store_listings.len(), 2);

        let _ = std::fs::remove_dir_all(&tmp);
    });
}

#[test]
fn mcp_encrypted_vault_transparent_enc_files_and_client_snippets() {
    use shipapp_mcp::config::{
        McpClientKind, McpProfileConfig, VaultStatusKind, generate_client_config_snippet,
        load_mcp_profile_from_paths, save_mcp_profile_encrypted_to,
        save_mcp_profile_plain_paths_to,
    };

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("shipapp_mcp_vault_it_{nanos}"));
    std::fs::create_dir_all(&dir).unwrap();

    let vault_path = dir.join("mcp_vault.enc");
    let plain_path = dir.join("mcp_config.json");
    std::fs::write(&plain_path, "{}").unwrap();

    let rsa_pem = synthetic_google_rsa_pem();
    let sa_json = serde_json::to_string(&GoogleServiceAccount {
        client_email: "vault-bot@example.iam.gserviceaccount.com".to_string(),
        private_key: rsa_pem,
        token_uri: None,
        project_id: Some("vault-proj".to_string()),
    })
    .unwrap();
    let apple_pem = synthetic_apple_p8_without_pubkey().1;
    let pass = "UltraStrong!Vault2027";
    let issuer_id = "abcdef12-3456-7890-abcd-ef1234567890";

    let profile = McpProfileConfig {
        google_play_service_account_json: Some(sa_json.clone()),
        google_play_default_package_name: Some("com.shipapp.vault".to_string()),
        apple_issuer_id: Some(issuer_id.to_string()),
        apple_key_id: Some("KEY9998887".to_string()),
        apple_private_key_pem: Some(apple_pem.clone()),
        apple_default_app_id: Some("987654321".to_string()),
        ..Default::default()
    };

    // 1. Plain config MUST refuse embedded private keys
    assert!(save_mcp_profile_plain_paths_to(&plain_path, &profile).is_err());

    // 2. Saving encrypted vault removes stale plain config and hides all secrets on disk
    save_mcp_profile_encrypted_to(&vault_path, Some(&plain_path), &profile, pass).unwrap();
    assert!(vault_path.is_file());
    assert!(!plain_path.exists(), "plain config must be removed after saving encrypted vault");

    let on_disk = std::fs::read_to_string(&vault_path).unwrap();
    assert!(!on_disk.contains("vault-bot@example.iam.gserviceaccount.com"));
    assert!(!on_disk.contains("BEGIN PRIVATE KEY"));
    assert!(!on_disk.contains(issuer_id));
    assert!(!on_disk.contains(pass));

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&vault_path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }

    // 3. Load locked (no passphrase), wrong passphrase, and valid passphrase
    let locked = load_mcp_profile_from_paths(Some(&vault_path), Some(&plain_path), None);
    assert_eq!(locked.status, VaultStatusKind::EncryptedLocked);
    assert!(!locked.profile.has_embedded_secrets());

    let wrong = load_mcp_profile_from_paths(Some(&vault_path), Some(&plain_path), Some("wrong!"));
    assert_eq!(wrong.status, VaultStatusKind::InvalidPassphrase);
    assert!(!wrong.profile.has_embedded_secrets());

    let unlocked = load_mcp_profile_from_paths(Some(&vault_path), Some(&plain_path), Some(pass));
    assert_eq!(unlocked.status, VaultStatusKind::EncryptedUnlocked);
    assert!(unlocked.profile.has_embedded_secrets());

    // 4. Diagnostics & Debug must verify both RSA & P-256 keys without leaking secrets
    let cfg = StoreConfig::from_profile(&unlocked.profile, Some(pass.to_string()), unlocked.status);
    let diag = cfg.auth_status_json();
    assert_eq!(diag["google_play"]["key_valid"], true);
    assert_eq!(diag["app_store_connect"]["key_valid"], true);
    assert_eq!(diag["vault"]["encrypted"], true);
    assert_eq!(diag["vault"]["locked"], false);
    assert_eq!(diag["vault"]["cipher"], "AES-256-GCM");

    let diag_str = diag.to_string();
    let dbg_str = format!("{cfg:?} {:?}", unlocked.profile);
    for forbidden in ["BEGIN PRIVATE KEY", issuer_id, pass] {
        assert!(!diag_str.contains(forbidden), "diag leaked {forbidden}");
        assert!(!dbg_str.contains(forbidden), "Debug leaked {forbidden}");
    }

    // 5. Transparent .shipapp.enc file reading for both Google Play & Apple keys
    let sa_plain = dir.join("sa.json");
    let sa_enc = dir.join("sa.json.shipapp.enc");
    let p8_plain = dir.join("AuthKey.p8");
    let p8_enc = dir.join("AuthKey.p8.shipapp.enc");
    std::fs::write(&sa_plain, &sa_json).unwrap();
    std::fs::write(&p8_plain, &apple_pem).unwrap();
    shipapp_mcp::encrypt_file(&sa_plain, &sa_enc, pass).unwrap();
    shipapp_mcp::encrypt_file(&p8_plain, &p8_enc, pass).unwrap();

    let gp_locked = GooglePlayConfig {
        service_account_path: Some(sa_enc.clone()),
        vault_passphrase: None,
        ..Default::default()
    };
    assert!(gp_locked.load_service_account().is_err());

    let gp_unlocked = GooglePlayConfig {
        service_account_path: Some(sa_enc),
        vault_passphrase: Some(pass.to_string()),
        ..Default::default()
    };
    assert_eq!(gp_unlocked.status_json()["key_valid"], true);
    assert_eq!(gp_unlocked.status_json()["key_file_encrypted"], true);

    let asc_locked = AppStoreConnectConfig {
        issuer_id: Some(issuer_id.to_string()),
        key_id: Some("KEY9998887".to_string()),
        private_key_path: Some(p8_enc.clone()),
        vault_passphrase: None,
        ..Default::default()
    };
    assert!(asc_locked.load_private_key_pem().is_err());

    let asc_unlocked = AppStoreConnectConfig {
        issuer_id: Some(issuer_id.to_string()),
        key_id: Some("KEY9998887".to_string()),
        private_key_path: Some(p8_enc),
        vault_passphrase: Some(pass.to_string()),
        ..Default::default()
    };
    assert_eq!(asc_unlocked.status_json()["key_valid"], true);
    assert_eq!(asc_unlocked.status_json()["key_file_encrypted"], true);

    // 6. Client config snippets for all 5 clients in both Vault & Paths modes must never leak secrets
    for kind in McpClientKind::ALL {
        for use_vault in [true, false] {
            let snippet = generate_client_config_snippet(
                kind,
                "/usr/local/bin/shipapp-mcp",
                &[],
                &unlocked.profile,
                use_vault,
            );
            assert!(!snippet.contains("BEGIN PRIVATE KEY"));
            assert!(!snippet.contains(issuer_id));
            assert!(!snippet.contains(pass));
            if kind != McpClientKind::ClaudeCode {
                let parsed: Value = serde_json::from_str(&snippet)
                    .unwrap_or_else(|e| panic!("invalid JSON for {:?}: {e}\n{snippet}", kind));
                assert!(parsed.is_object());
            } else {
                assert!(snippet.contains("claude mcp add shipapp-stores"));
            }
        }
    }

    // 7. Scrubbing secrets wipes embedded values in memory
    let mut to_wipe = unlocked.profile;
    to_wipe.scrub_secrets();
    assert!(!to_wipe.has_embedded_secrets());

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn mcp_sync_both_stores_auto_version_and_pull_listings() {
    run_async(async {
        use shipapp_core::LocalizedStoreListing;
        use shipapp_mcp::{AppStoreConnectClient, GooglePlayClient, bridge};

        let tmp = unique_temp_path("dual_sync");
        std::fs::create_dir_all(&tmp).unwrap();
        let proj_path = tmp.join("app.shipapp.json");
        let mut proj = ShipProject::demo_project();
        proj.bundle_id = "com.test.dualsync".to_string();
        proj.slides.truncate(2);
        proj.enabled_targets = vec![DeviceTarget::IosPhone63, DeviceTarget::PlayPhonePortrait];
        proj.export.include_app_store_icon = false;
        proj.export.include_google_play_icon = false;
        proj.export.include_ios_iconset = false;
        proj.export.include_android_mipmap = false;
        proj.export.create_zip = false;
        proj.store_listings.insert(
            "en-US".to_string(),
            LocalizedStoreListing {
                app_store_name: "DualSync EN".to_string(),
                app_store_subtitle: "Sync fast".to_string(),
                app_store_keywords: "sync,store,mcp".to_string(),
                app_store_promotional_text: "Promo EN".to_string(),
                app_store_description: "Full EN App Store description.".to_string(),
                app_store_whats_new: "Dual-store MCP sync.".to_string(),
                play_title: "DualSync Play EN".to_string(),
                play_short_description: "Fast Play sync EN.".to_string(),
                play_full_description: "Full EN Google Play description.".to_string(),
            },
        );
        proj.store_listings.insert(
            "vi".to_string(),
            LocalizedStoreListing {
                app_store_name: "DualSync VI".to_string(),
                app_store_subtitle: "Đồng bộ nhanh".to_string(),
                app_store_keywords: "dongbo,store,mcp".to_string(),
                app_store_promotional_text: "Ưu đãi VI".to_string(),
                app_store_description: "Mô tả đầy đủ App Store tiếng Việt.".to_string(),
                app_store_whats_new: "Đồng bộ 2 Store qua MCP.".to_string(),
                play_title: "DualSync Play VI".to_string(),
                play_short_description: "Đồng bộ Play nhanh VI.".to_string(),
                play_full_description: "Mô tả đầy đủ Google Play tiếng Việt.".to_string(),
            },
        );
        save_project(&proj_path, &proj).unwrap();

        let base_slot = Arc::new(tokio::sync::Mutex::new(String::new()));
        let base_slot_c = base_slot.clone();

        let (base_url, recorded) = spawn_mock_http(move |req| {
            let path = req.path_and_query.as_str();
            let path_only = path.split('?').next().unwrap_or(path);

            // Google Play OAuth & Android Publisher v3
            if path_only == "/oauth/token" {
                return (
                    200,
                    json!({ "access_token": "tok-dual", "expires_in": 3600 }).to_string(),
                    vec![],
                );
            }
            if req.method == "POST" && path_only.ends_with("/edits") {
                return (200, json!({ "id": "edit-dual" }).to_string(), vec![]);
            }
            if req.method == "GET" && path_only.ends_with("/edits/edit-dual/listings") {
                return (
                    200,
                    json!({
                        "listings": [
                            {
                                "language": "en-US",
                                "title": "Remote Play EN",
                                "shortDescription": "Remote Play short EN",
                                "fullDescription": "Remote Play full EN"
                            },
                            {
                                "language": "vi",
                                "title": "Remote Play VI",
                                "shortDescription": "Remote Play short VI",
                                "fullDescription": "Remote Play full VI"
                            }
                        ]
                    })
                    .to_string(),
                    vec![],
                );
            }
            if req.method == "PUT" && path_only.contains("/edits/edit-dual/listings/") {
                return (200, json!({ "ok": true }).to_string(), vec![]);
            }
            if req.method == "POST" && path_only.starts_with("/upload/androidpublisher/v3/") {
                return (200, json!({ "image": { "id": "gp-dual-img" } }).to_string(), vec![]);
            }
            if req.method == "POST" && path_only.ends_with("/edits/edit-dual:validate") {
                return (200, json!({ "id": "edit-dual" }).to_string(), vec![]);
            }
            if req.method == "POST" && path_only.ends_with("/edits/edit-dual:commit") {
                return (200, json!({ "id": "edit-dual" }).to_string(), vec![]);
            }
            if req.method == "DELETE" && path_only.ends_with("/edits/edit-dual") {
                return (204, String::new(), vec![]);
            }

            // Apple App Store Connect v1
            if req.method == "GET" && path_only == "/v1/apps/1001/appStoreVersions" {
                return (
                    200,
                    json!({
                        "data": [
                            {
                                "id": "ver-live",
                                "attributes": {
                                    "versionString": "1.0.0",
                                    "platform": "IOS",
                                    "appStoreState": "READY_FOR_SALE"
                                }
                            },
                            {
                                "id": "ver-auto-1",
                                "attributes": {
                                    "versionString": "1.1.0",
                                    "platform": "IOS",
                                    "appStoreState": "PREPARE_FOR_SUBMISSION"
                                }
                            }
                        ]
                    })
                    .to_string(),
                    vec![],
                );
            }
            if req.method == "GET" && path_only.ends_with("/appInfos") {
                return (
                    200,
                    json!({
                        "data": [{ "id": "info-1", "attributes": { "appStoreState": "PREPARE_FOR_SUBMISSION" } }]
                    })
                    .to_string(),
                    vec![],
                );
            }
            if req.method == "GET" && path_only.ends_with("/appInfoLocalizations") {
                return (
                    200,
                    json!({
                        "data": [{
                            "id": "ail-en",
                            "attributes": {
                                "locale": "en-US",
                                "name": "Remote Apple EN",
                                "subtitle": "Remote Apple sub"
                            }
                        }]
                    })
                    .to_string(),
                    vec![],
                );
            }
            if req.method == "PATCH" && path_only.starts_with("/v1/appInfoLocalizations/") {
                return (200, json!({ "data": { "id": "ail-en" } }).to_string(), vec![]);
            }
            if req.method == "POST" && path_only == "/v1/appInfoLocalizations" {
                return (201, json!({ "data": { "id": "ail-vi" } }).to_string(), vec![]);
            }
            if req.method == "GET"
                && path_only == "/v1/appStoreVersions/ver-auto-1/appStoreVersionLocalizations"
            {
                return (
                    200,
                    json!({
                        "data": [{
                            "id": "vl-en",
                            "attributes": {
                                "locale": "en-US",
                                "description": "Remote Apple desc EN",
                                "keywords": "remote,apple,kw",
                                "promotionalText": "Remote promo",
                                "whatsNew": "Remote notes"
                            }
                        }]
                    })
                    .to_string(),
                    vec![],
                );
            }
            if req.method == "PATCH" && path_only.starts_with("/v1/appStoreVersionLocalizations/") {
                return (200, json!({ "data": { "id": "vl-en" } }).to_string(), vec![]);
            }
            if req.method == "POST" && path_only == "/v1/appStoreVersionLocalizations" {
                return (201, json!({ "data": { "id": "vl-vi" } }).to_string(), vec![]);
            }
            if req.method == "GET" && path_only.contains("/appScreenshotSets") {
                return (200, json!({ "data": [] }).to_string(), vec![]);
            }
            if req.method == "POST" && path_only == "/v1/appScreenshotSets" {
                return (201, json!({ "data": { "id": "set-dual" } }).to_string(), vec![]);
            }
            if req.method == "POST" && path_only == "/v1/appScreenshots" {
                let b = base_slot_c.try_lock().map(|g| g.clone()).unwrap_or_default();
                let req_json: Value = serde_json::from_slice(&req.body).unwrap_or_default();
                let file_size = req_json["data"]["attributes"]["fileSize"]
                    .as_u64()
                    .unwrap_or(0);
                return (
                    201,
                    json!({
                        "data": {
                            "id": "shot-dual",
                            "attributes": {
                                "uploadOperations": [{
                                    "method": "PUT",
                                    "url": format!("{b}/presigned/shot"),
                                    "offset": 0,
                                    "length": file_size,
                                    "requestHeaders": []
                                }]
                            }
                        }
                    })
                    .to_string(),
                    vec![],
                );
            }
            if req.method == "PUT" && path_only == "/presigned/shot" {
                return (200, String::new(), vec![]);
            }
            if req.method == "PATCH" && path_only.starts_with("/v1/appScreenshots/") {
                return (200, json!({ "data": { "id": "shot-dual" } }).to_string(), vec![]);
            }
            (
                404,
                json!({ "error": format!("unmocked {} {}", req.method, path) }).to_string(),
                vec![],
            )
        })
        .await;
        *base_slot.lock().await = base_url.clone();

        let sa = GoogleServiceAccount {
            client_email: "dual-bot@example.iam.gserviceaccount.com".to_string(),
            private_key: synthetic_google_rsa_pem(),
            token_uri: Some(format!("{base_url}/oauth/token")),
            project_id: Some("mock-dual".to_string()),
        };
        let cfg = StoreConfig {
            google_play: GooglePlayConfig {
                service_account_json: Some(serde_json::to_string(&sa).unwrap()),
                default_package_name: Some("com.test.dualsync".to_string()),
                api_base_url: base_url.clone(),
                token_url_override: Some(format!("{base_url}/oauth/token")),
                ..Default::default()
            },
            app_store: AppStoreConnectConfig {
                issuer_id: Some("12345678-1234-1234-1234-1234567890ab".to_string()),
                key_id: Some("KEY1234567".to_string()),
                private_key_pem: Some(synthetic_apple_p8_without_pubkey().1),
                default_app_id: Some("1001".to_string()),
                api_base_url: base_url.clone(),
                ..Default::default()
            },
            ..Default::default()
        };
        let server = McpServer::new(cfg.clone());

        // 1. Dry-run preview must make zero write HTTP calls and mark version_auto_resolve=true
        let (dry, err) = call_tool_json(
            &server,
            1,
            "shipapp_sync_both_stores",
            json!({
                "project_path": proj_path.display().to_string(),
                "platforms": ["both"],
                "dry_run": true
            }),
        )
        .await;
        assert!(!err, "dry_run failed: {dry}");
        assert_eq!(dry["all_succeeded"], true);
        assert_eq!(dry["dry_run"], true);
        assert_eq!(dry["google_play"]["planned_metadata"].as_array().unwrap().len(), 2);
        assert_eq!(dry["app_store"]["planned_metadata"].as_array().unwrap().len(), 2);
        assert_eq!(dry["app_store"]["version_auto_resolve"], true);
        {
            let reqs = recorded.lock().await;
            assert!(
                !reqs
                    .iter()
                    .any(|r| matches!(r.method.as_str(), "PUT" | "POST" | "PATCH")),
                "dry_run must not issue write requests, got: {reqs:?}"
            );
        }

        // 2. Live sync omitting version_id auto-resolves ver-auto-1 and commits Play edit
        recorded.lock().await.clear();
        let (live, err) = call_tool_json(
            &server,
            2,
            "shipapp_sync_both_stores",
            json!({
                "project_path": proj_path.display().to_string(),
                "platforms": ["both"],
                "dry_run": false,
                "commit_google_play": true
            }),
        )
        .await;
        assert!(!err, "live dual sync failed: {live}");
        assert_eq!(live["all_succeeded"], true);
        assert_eq!(live["google_play"]["committed"], true);
        assert_eq!(live["app_store"]["version_id"], "ver-auto-1");
        assert_eq!(live["google_play"]["metadata_updated"].as_array().unwrap().len(), 2);
        assert_eq!(live["app_store"]["metadata_updated"].as_array().unwrap().len(), 2);
        assert_eq!(live["app_store"]["app_info_updated"].as_array().unwrap().len(), 2);
        {
            let reqs = recorded.lock().await;
            assert!(reqs.iter().any(|r| {
                r.method == "GET" && r.path_and_query.starts_with("/v1/apps/1001/appStoreVersions")
            }));
            assert!(reqs.iter().any(|r| r.path_and_query.ends_with("/edits/edit-dual:commit")));
            assert!(reqs.iter().any(|r| {
                r.method == "PUT" && r.path_and_query.ends_with("/edits/edit-dual/listings/en-US")
            }));
            assert!(reqs.iter().any(|r| {
                r.method == "PUT" && r.path_and_query.ends_with("/edits/edit-dual/listings/vi")
            }));
            assert!(reqs.iter().any(|r| {
                r.method == "PATCH" && r.path_and_query == "/v1/appInfoLocalizations/ail-en"
            }));
            assert!(reqs.iter().any(|r| {
                r.method == "POST" && r.path_and_query == "/v1/appInfoLocalizations"
            }));
            assert!(reqs.iter().any(|r| {
                r.method == "PATCH"
                    && r.path_and_query == "/v1/appStoreVersionLocalizations/vl-en"
            }));
            assert!(reqs.iter().any(|r| {
                r.method == "POST" && r.path_and_query == "/v1/appStoreVersionLocalizations"
            }));
            for pr in reqs.iter().filter(|r| r.path_and_query == "/presigned/shot") {
                assert!(!pr.headers.contains_key("authorization"));
            }
        }

        // 3. Pull merged listings from both stores (also auto-resolving ver-auto-1)
        let http = reqwest::Client::new();
        let gplay = GooglePlayClient::new(cfg.google_play.clone(), http.clone());
        let asc = AppStoreConnectClient::new(cfg.app_store.clone(), http);
        let pulled = bridge::pull_store_listings(
            &gplay,
            &asc,
            Some("com.test.dualsync"),
            Some("1001"),
            None,
            None,
            &["both".to_string()],
        )
        .await
        .expect("pull_store_listings failed");
        assert_eq!(pulled.summary["resolved_version_id"], "ver-auto-1");
        assert!(pulled.summary["errors"].as_array().unwrap().is_empty());
        let en = pulled.listings.get("en-US").expect("missing merged en-US");
        assert_eq!(en.play_title, "Remote Play EN");
        assert_eq!(en.play_short_description, "Remote Play short EN");
        assert_eq!(en.play_full_description, "Remote Play full EN");
        assert_eq!(en.app_store_name, "Remote Apple EN");
        assert_eq!(en.app_store_subtitle, "Remote Apple sub");
        assert_eq!(en.app_store_description, "Remote Apple desc EN");
        assert_eq!(en.app_store_keywords, "remote,apple,kw");
        assert_eq!(en.app_store_promotional_text, "Remote promo");
        assert_eq!(en.app_store_whats_new, "Remote notes");

        let _ = std::fs::remove_dir_all(&tmp);
    });
}

#[test]
fn mcp_project_versions_and_apple_version_id_fallback() {
    run_async(async {
        let tmp = unique_temp_path("mcp_versions_dir");
        std::fs::create_dir_all(&tmp).unwrap();
        let proj_path = tmp.join("ver_app.shipapp.json");
        let demo = ShipProject::demo_project();
        save_project(&proj_path, &demo).unwrap();

        let server = McpServer::new(StoreConfig::default());

        let (listed, err) = call_tool_json(
            &server,
            1,
            "shipapp_manage_versions",
            json!({ "project_path": proj_path.display().to_string(), "action": "list" }),
        )
        .await;
        assert!(!err, "list versions failed: {listed}");
        assert_eq!(listed["version_count"], 1);
        assert_eq!(listed["active_version"], "1.0.0");

        let (created, err) = call_tool_json(
            &server,
            2,
            "shipapp_manage_versions",
            json!({
                "project_path": proj_path.display().to_string(),
                "action": "create",
                "version": "2.0.0",
                "build_number": "20",
                "notes": "Major launch"
            }),
        )
        .await;
        assert!(!err, "create version failed: {created}");
        assert_eq!(created["version_count"], 2);
        assert_eq!(created["active_version"], "2.0.0");

        let (updated, err) = call_tool_json(
            &server,
            3,
            "shipapp_manage_versions",
            json!({
                "project_path": proj_path.display().to_string(),
                "action": "update_status",
                "version": "2.0.0",
                "status": "in_review",
                "apple_version_id": "ver-linked-99",
                "play_track": "beta"
            }),
        )
        .await;
        assert!(!err, "update_status failed: {updated}");
        let v2 = updated["versions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|v| v["version"] == "2.0.0")
            .expect("missing 2.0.0");
        assert_eq!(v2["status"], "in_review");
        assert_eq!(v2["apple_version_id"], "ver-linked-99");
        assert_eq!(v2["play_track"], "beta");

        let (validated, err) = call_tool_json(
            &server,
            4,
            "shipapp_validate_project",
            json!({ "project_path": proj_path.display().to_string() }),
        )
        .await;
        assert!(!err, "validate failed: {validated}");
        assert_eq!(validated["app_version"], "2.0.0");
        assert_eq!(validated["build_number"], "20");
        assert_eq!(validated["version_count"], 2);

        // Omitting version_id must fall back to active version's linked apple_version_id.
        let (dry_sync, err) = call_tool_json(
            &server,
            5,
            "shipapp_sync_app_store_assets",
            json!({
                "project_path": proj_path.display().to_string(),
                "app_id": "1001",
                "include_screenshots": false,
                "dry_run": true
            }),
        )
        .await;
        assert!(!err, "dry_run sync failed: {dry_sync}");
        assert_eq!(dry_sync["version_id"], "ver-linked-99");
        assert_eq!(dry_sync["version_auto_resolve"], false);

        let (switched, err) = call_tool_json(
            &server,
            6,
            "shipapp_manage_versions",
            json!({
                "project_path": proj_path.display().to_string(),
                "action": "switch",
                "version": "1.0.0"
            }),
        )
        .await;
        assert!(!err, "switch failed: {switched}");
        assert_eq!(switched["active_version"], "1.0.0");

        let (ws_list, err) = call_tool_json(&server, 7, "shipapp_list_projects", json!({})).await;
        assert!(!err, "list_projects failed: {ws_list}");
        let canon = std::fs::canonicalize(&proj_path).unwrap_or_else(|_| proj_path.clone());
        let found_id = ws_list["projects"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["path"].as_str() == Some(canon.to_string_lossy().as_ref()))
            .and_then(|p| p["id"].as_str())
            .map(ToString::to_string);
        assert!(found_id.is_some(), "temp project should be registered in workspace: {ws_list}");

        // Clean up temp workspace entry so tests leave ~/.config/shipapp clean.
        if let Some(id) = found_id {
            let mut ws = shipapp_core::load_workspace();
            let _ = ws.remove_project(&id, false);
            let _ = shipapp_core::save_workspace(&ws);
        }
        let _ = std::fs::remove_dir_all(&tmp);
    });
}

#[test]
fn per_project_encrypted_vaults_isolation_fallback_and_mcp_server_resolution() {
    run_async(async {
        use shipapp_mcp::{
            McpProfileConfig, VaultStatusKind, delete_project_mcp_configs_in_dir,
            load_project_mcp_profile_in_dir, mcp_project_vault_path_in_dir,
            merge_project_over_global_store_config, project_vault_key_for_path,
            save_project_mcp_profile_encrypted_in_dir,
        };

        let cfg_dir = unique_temp_path("proj_vaults_cfg");
        let work_dir = unique_temp_path("proj_vaults_apps");
        std::fs::create_dir_all(&cfg_dir).unwrap();
        std::fs::create_dir_all(&work_dir).unwrap();

        let proj_a = work_dir.join("app_alpha.shipapp.json");
        let proj_b = work_dir.join("app_beta.shipapp.json");
        let proj_c = work_dir.join("app_gamma.shipapp.json");
        std::fs::write(&proj_a, "{}").unwrap();
        std::fs::write(&proj_b, "{}").unwrap();
        std::fs::write(&proj_c, "{}").unwrap();

        let key_a = project_vault_key_for_path(&proj_a);
        let key_b = project_vault_key_for_path(&proj_b);
        assert_ne!(key_a, key_b);
        assert_eq!(key_a, project_vault_key_for_path(&proj_a));

        let rsa_pem = synthetic_google_rsa_pem();
        let (_, p8_pem) = synthetic_apple_p8_without_pubkey();
        let sa_a = serde_json::to_string(&GoogleServiceAccount {
            client_email: "alpha-play@test.iam.gserviceaccount.com".to_string(),
            private_key: rsa_pem.clone(),
            token_uri: None,
            project_id: Some("alpha-proj".to_string()),
        })
        .unwrap();

        let pass_a = "AlphaVault!2027#";
        let pass_b = "BetaVault!2027#";

        let profile_a = McpProfileConfig {
            project_label: Some("Alpha App (com.app.a)".to_string()),
            project_path: Some(proj_a.display().to_string()),
            google_play_default_package_name: Some("com.app.a".to_string()),
            google_play_service_account_json: Some(sa_a),
            apple_issuer_id: Some("11111111-1111-1111-1111-111111111111".to_string()),
            apple_key_id: Some("ALPHAKEY01".to_string()),
            apple_private_key_pem: Some(p8_pem.clone()),
            apple_default_app_id: Some("1111".to_string()),
            ..Default::default()
        };
        let profile_b = McpProfileConfig {
            project_label: Some("Beta App (com.app.b)".to_string()),
            project_path: Some(proj_b.display().to_string()),
            google_play_default_package_name: Some("com.app.b".to_string()),
            apple_default_app_id: Some("2222".to_string()),
            ..Default::default()
        };

        let vp_a =
            save_project_mcp_profile_encrypted_in_dir(&cfg_dir, &proj_a, &profile_a, pass_a)
                .unwrap();
        let vp_b =
            save_project_mcp_profile_encrypted_in_dir(&cfg_dir, &proj_b, &profile_b, pass_b)
                .unwrap();
        assert_ne!(vp_a, vp_b);
        assert!(vp_a.is_file());
        assert!(vp_b.is_file());

        let enc_raw = std::fs::read_to_string(&vp_a).unwrap();
        assert!(!enc_raw.contains("BEGIN PRIVATE KEY"));
        assert!(!enc_raw.contains("alpha-play@test.iam.gserviceaccount.com"));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&vp_a).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
        }

        // Cross-passphrase isolation
        let wrong_a = load_project_mcp_profile_in_dir(&cfg_dir, &proj_a, Some(pass_b));
        assert_eq!(wrong_a.status, VaultStatusKind::InvalidPassphrase);
        let ok_a = load_project_mcp_profile_in_dir(&cfg_dir, &proj_a, Some(pass_a));
        assert_eq!(ok_a.status, VaultStatusKind::EncryptedUnlocked);
        assert_eq!(ok_a.profile.apple_default_app_id.as_deref(), Some("1111"));

        let wrong_b = load_project_mcp_profile_in_dir(&cfg_dir, &proj_b, Some(pass_a));
        assert_eq!(wrong_b.status, VaultStatusKind::InvalidPassphrase);
        let ok_b = load_project_mcp_profile_in_dir(&cfg_dir, &proj_b, Some(pass_b));
        assert_eq!(ok_b.status, VaultStatusKind::EncryptedUnlocked);
        assert_eq!(ok_b.profile.google_play_default_package_name.as_deref(), Some("com.app.b"));
        assert!(ok_b.profile.google_play_service_account_json.is_none());

        // Build global StoreConfig with global credentials
        let global_sa = serde_json::to_string(&GoogleServiceAccount {
            client_email: "global-play@test.iam.gserviceaccount.com".to_string(),
            private_key: rsa_pem,
            token_uri: None,
            project_id: Some("global-proj".to_string()),
        })
        .unwrap();
        let global_cfg = StoreConfig {
            google_play: GooglePlayConfig {
                service_account_json: Some(global_sa),
                default_package_name: Some("com.global.app".to_string()),
                ..Default::default()
            },
            app_store: AppStoreConnectConfig {
                issuer_id: Some("99999999-9999-9999-9999-999999999999".to_string()),
                key_id: Some("GLOBALKEY9".to_string()),
                private_key_pem: Some(p8_pem),
                default_app_id: Some("9999".to_string()),
                ..Default::default()
            },
            vault_status: VaultStatusKind::EncryptedUnlocked,
            credential_scope: "global_vault".to_string(),
            ..Default::default()
        };

        // 1) Locked project vault must NOT fall back to global keys
        let locked_a = load_project_mcp_profile_in_dir(&cfg_dir, &proj_a, None);
        assert_eq!(locked_a.status, VaultStatusKind::EncryptedLocked);
        let merged_locked =
            merge_project_over_global_store_config(global_cfg.clone(), &locked_a, None);
        let locked_json = merged_locked.auth_status_json();
        assert_eq!(locked_json["vault"]["locked"], true);
        assert_eq!(locked_json["vault"]["scope"], "project_vault");
        assert_eq!(locked_json["google_play"]["key_valid"], false);
        assert_eq!(locked_json["app_store_connect"]["key_valid"], false);

        // 2) Auth-bundle isolation: overriding Play with service_account_path clears global inline JSON
        let path_override_loaded = shipapp_mcp::LoadedMcpProfile {
            profile: McpProfileConfig {
                google_play_service_account_path: Some("/tmp/nonexistent-override.json".to_string()),
                ..Default::default()
            },
            status: VaultStatusKind::PlainPathsOnly,
            vault_path: None,
            plain_path: Some(cfg_dir.join("proj_override.json")),
            error: None,
        };
        let merged_override =
            merge_project_over_global_store_config(global_cfg.clone(), &path_override_loaded, None);
        assert!(merged_override.google_play.service_account_json.is_none());
        assert_eq!(
            merged_override
                .google_play
                .service_account_path
                .as_deref()
                .and_then(|p| p.to_str()),
            Some("/tmp/nonexistent-override.json")
        );
        // Apple not overridden -> inherits global Apple key cleanly
        assert_eq!(merged_override.app_store.key_id.as_deref(), Some("GLOBALKEY9"));

        // 3) Project C (no vault) inherits Global Default cleanly
        let none_c = load_project_mcp_profile_in_dir(&cfg_dir, &proj_c, None);
        assert_eq!(none_c.status, VaultStatusKind::None);
        let merged_c = merge_project_over_global_store_config(global_cfg, &none_c, None);
        let c_json = merged_c.auth_status_json();
        assert_eq!(c_json["vault"]["scope"], "global_vault");
        assert_eq!(c_json["google_play"]["client_email"], "global-play@test.iam.gserviceaccount.com");
        assert_eq!(c_json["app_store_connect"]["key_id"], "GLOBALKEY9");

        // 4) McpServer store_auth_status accepts {} and { project_path } and exposes vault.scope
        let server = McpServer::new(StoreConfig::default());
        let (st_default, is_err) = call_tool_json(&server, 1, "store_auth_status", json!({})).await;
        assert!(!is_err, "store_auth_status failed: {st_default}");
        assert!(st_default["vault"]["scope"].is_string());

        let (st_proj, is_err) = call_tool_json(
            &server,
            2,
            "store_auth_status",
            json!({ "project_path": proj_c.display().to_string() }),
        )
        .await;
        assert!(!is_err, "store_auth_status(project_path) failed: {st_proj}");
        assert!(st_proj["vault"]["scope"].is_string());

        // Cleanup helper check
        delete_project_mcp_configs_in_dir(&cfg_dir, &proj_b).unwrap();
        assert!(!mcp_project_vault_path_in_dir(&cfg_dir, &proj_b).exists());

        let _ = std::fs::remove_dir_all(&cfg_dir);
        let _ = std::fs::remove_dir_all(&work_dir);
    });
}

#[test]
fn mcp_publish_pipeline_dry_run_live_and_cancellation_telemetry() {
    run_async(async {
        use shipapp_core::LocalizedStoreListing;
        use shipapp_mcp::{
            McpLogLevel, McpProcessTracker, McpRunState, McpStepStatus, SyncBothStoresOptions,
            format_plain_log, run_mcp_publish_pipeline,
        };
        use std::sync::atomic::AtomicBool;

        let mut proj = ShipProject::demo_project();
        proj.bundle_id = "com.test.pipeline".to_string();
        proj.slides.truncate(1);
        proj.locales.truncate(1);
        proj.active_locale = "en-US".to_string();
        proj.enabled_targets = vec![DeviceTarget::IosPhone63, DeviceTarget::PlayPhonePortrait];
        proj.export.include_app_store_icon = false;
        proj.export.include_google_play_icon = false;
        proj.export.include_ios_iconset = false;
        proj.export.include_android_mipmap = false;
        proj.export.create_zip = false;
        proj.store_listings.insert(
            "en-US".to_string(),
            LocalizedStoreListing {
                app_store_name: "PipelineApp".to_string(),
                app_store_subtitle: "Fast MCP publish".to_string(),
                app_store_keywords: "mcp,publish,store".to_string(),
                app_store_promotional_text: "Try now".to_string(),
                app_store_description: "Full App Store description.".to_string(),
                app_store_whats_new: "Live journey logs.".to_string(),
                play_title: "PipelineApp".to_string(),
                play_short_description: "Fast Play publish.".to_string(),
                play_full_description: "Full Google Play description.".to_string(),
            },
        );

        let rsa_pem = synthetic_google_rsa_pem();
        let (_, p8_pem) = synthetic_apple_p8_without_pubkey();
        let gp_sa_json = serde_json::to_string(&GoogleServiceAccount {
            client_email: "pipeline-play@test.iam.gserviceaccount.com".to_string(),
            private_key: rsa_pem,
            token_uri: None,
            project_id: Some("pipeline-proj".to_string()),
        })
        .unwrap();

        let (base_url, recorded) = spawn_mock_http(move |req| {
            let path_only = req
                .path_and_query
                .split('?')
                .next()
                .unwrap_or(&req.path_and_query);
            if path_only == "/oauth/token" {
                return (
                    200,
                    json!({ "access_token": "tok-pipe", "expires_in": 3600 }).to_string(),
                    vec![],
                );
            }
            if req.method == "POST" && path_only.ends_with("/edits") {
                return (200, json!({ "id": "edit-pipe-1" }).to_string(), vec![]);
            }
            if req.method == "PUT" && path_only.contains("/edits/edit-pipe-1/listings/") {
                return (200, json!({ "ok": true }).to_string(), vec![]);
            }
            if req.method == "POST" && path_only.ends_with("/edits/edit-pipe-1:validate") {
                return (200, json!({ "id": "edit-pipe-1" }).to_string(), vec![]);
            }
            if req.method == "POST" && path_only.ends_with("/edits/edit-pipe-1:commit") {
                return (200, json!({ "id": "edit-pipe-1" }).to_string(), vec![]);
            }
            if req.method == "DELETE" && path_only.ends_with("/edits/edit-pipe-1") {
                return (204, String::new(), vec![]);
            }
            if req.method == "GET" && path_only == "/v1/apps/2002/appStoreVersions" {
                return (
                    200,
                    json!({
                        "data": [{
                            "id": "ver-pipe-1",
                            "attributes": {
                                "versionString": "1.0.0",
                                "platform": "IOS",
                                "appStoreState": "PREPARE_FOR_SUBMISSION"
                            }
                        }]
                    })
                    .to_string(),
                    vec![],
                );
            }
            if req.method == "GET" && path_only.ends_with("/appStoreVersionLocalizations") {
                return (
                    200,
                    json!({
                        "data": [{
                            "id": "vloc-en",
                            "attributes": { "locale": "en-US" }
                        }]
                    })
                    .to_string(),
                    vec![],
                );
            }
            if req.method == "PATCH" && path_only == "/v1/appStoreVersionLocalizations/vloc-en" {
                return (
                    200,
                    json!({ "data": { "id": "vloc-en" } }).to_string(),
                    vec![],
                );
            }
            if req.method == "GET" && path_only.ends_with("/appInfos") {
                return (
                    200,
                    json!({
                        "data": [{
                            "id": "info-pipe-1",
                            "attributes": { "appStoreState": "PREPARE_FOR_SUBMISSION" }
                        }]
                    })
                    .to_string(),
                    vec![],
                );
            }
            if req.method == "GET" && path_only.ends_with("/appInfoLocalizations") {
                return (
                    200,
                    json!({
                        "data": [{
                            "id": "iloc-en",
                            "attributes": { "locale": "en-US" }
                        }]
                    })
                    .to_string(),
                    vec![],
                );
            }
            if req.method == "PATCH" && path_only == "/v1/appInfoLocalizations/iloc-en" {
                return (
                    200,
                    json!({ "data": { "id": "iloc-en" } }).to_string(),
                    vec![],
                );
            }
            (404, json!({ "error": format!("unmocked {} {}", req.method, path_only) }).to_string(), vec![])
        })
        .await;

        let cfg = StoreConfig {
            google_play: GooglePlayConfig {
                service_account_json: Some(gp_sa_json),
                default_package_name: Some("com.test.pipeline".to_string()),
                api_base_url: base_url.clone(),
                token_url_override: Some(format!("{base_url}/oauth/token")),
                ..Default::default()
            },
            app_store: AppStoreConnectConfig {
                issuer_id: Some("22222222-2222-2222-2222-222222222222".to_string()),
                key_id: Some("PIPEKEY123".to_string()),
                private_key_pem: Some(p8_pem),
                default_app_id: Some("2002".to_string()),
                api_base_url: base_url,
                ..Default::default()
            },
            credential_scope: "project_vault".to_string(),
            ..Default::default()
        };

        // Run 1: Dry-Run
        let dry_opts = SyncBothStoresOptions {
            platforms: vec!["both".to_string()],
            include_metadata: true,
            include_screenshots: false,
            include_feature_graphic: false,
            include_icon: false,
            commit_google_play: false,
            dry_run: true,
            ..Default::default()
        };
        let dry_tracker = Arc::new(std::sync::Mutex::new(McpProcessTracker::new_publish_run(
            1,
            true,
            proj.app_name.clone(),
            proj.app_version.clone(),
            cfg.credential_scope.clone(),
            true,
            true,
            false,
        )));
        let dry_cancel = Arc::new(AtomicBool::new(false));
        let dry_res = run_mcp_publish_pipeline(
            cfg.clone(),
            proj.clone(),
            None,
            "pipeline_dry.shipapp.json".to_string(),
            &dry_opts,
            dry_tracker.clone(),
            dry_cancel,
        )
        .await
        .unwrap();
        assert_eq!(dry_res["all_succeeded"], true);
        let dry_snap = dry_tracker.lock().unwrap().snapshot();
        assert_eq!(dry_snap.state, McpRunState::Succeeded);
        assert_eq!(dry_snap.steps.len(), 7);
        assert_eq!(dry_snap.steps[0].status, McpStepStatus::Succeeded);
        assert_eq!(dry_snap.steps[1].status, McpStepStatus::Succeeded);
        assert!(dry_snap.logs.iter().any(|l| l.level == McpLogLevel::Rpc && l.mcp_tool.as_deref() == Some("initialize")));
        assert!(dry_snap.logs.iter().any(|l| l.level == McpLogLevel::Rpc && l.mcp_tool.as_deref() == Some("store_auth_status")));
        let plain_log = format_plain_log(&dry_snap);
        assert!(!plain_log.contains("BEGIN PRIVATE KEY"));
        assert!(!plain_log.contains("tok-pipe"));
        assert_eq!(recorded.lock().await.len(), 0, "dry-run must make zero HTTP requests");

        // Run 2: Live
        let live_opts = SyncBothStoresOptions {
            platforms: vec!["both".to_string()],
            include_metadata: true,
            include_screenshots: false,
            include_feature_graphic: false,
            include_icon: false,
            commit_google_play: true,
            dry_run: false,
            skip_validation: true,
            ..Default::default()
        };
        let live_tracker = Arc::new(std::sync::Mutex::new(McpProcessTracker::new_publish_run(
            2,
            false,
            proj.app_name.clone(),
            proj.app_version.clone(),
            cfg.credential_scope.clone(),
            true,
            true,
            false,
        )));
        let live_cancel = Arc::new(AtomicBool::new(false));
        let live_res = run_mcp_publish_pipeline(
            cfg.clone(),
            proj.clone(),
            None,
            "pipeline_live.shipapp.json".to_string(),
            &live_opts,
            live_tracker.clone(),
            live_cancel,
        )
        .await
        .unwrap();
        assert_eq!(live_res["all_succeeded"], true, "live_res={live_res}");
        let live_snap = live_tracker.lock().unwrap().snapshot();
        assert_eq!(live_snap.state, McpRunState::Succeeded);
        assert!((live_snap.overall_pct - 100.0).abs() < 0.01);
        assert_eq!(
            live_snap.steps.iter().find(|s| s.id == "google_play").unwrap().status,
            McpStepStatus::Succeeded
        );
        assert_eq!(
            live_snap.steps.iter().find(|s| s.id == "app_store").unwrap().status,
            McpStepStatus::Succeeded
        );
        assert!(live_snap.logs.iter().any(|l| l.mcp_tool.as_deref() == Some("gplay_create_edit")));
        assert!(live_snap.logs.iter().any(|l| l.mcp_tool.as_deref() == Some("gplay_commit_edit")));
        assert!(live_snap.logs.iter().any(|l| l.mcp_tool.as_deref() == Some("appstore_list_versions")));

        // Run 3: Cancellation before start
        let reqs_before_cancel = recorded.lock().await.len();
        let cancel_tracker = Arc::new(std::sync::Mutex::new(McpProcessTracker::new_publish_run(
            3,
            false,
            proj.app_name.clone(),
            proj.app_version.clone(),
            cfg.credential_scope.clone(),
            true,
            true,
            false,
        )));
        let cancel_flag = Arc::new(AtomicBool::new(true));
        let cancel_res = run_mcp_publish_pipeline(
            cfg,
            proj,
            None,
            "pipeline_cancel.shipapp.json".to_string(),
            &live_opts,
            cancel_tracker.clone(),
            cancel_flag,
        )
        .await
        .unwrap();
        assert_eq!(cancel_res["cancelled"], true);
        let cancel_snap = cancel_tracker.lock().unwrap().snapshot();
        assert_eq!(cancel_snap.state, McpRunState::Cancelled);
        assert_eq!(
            recorded.lock().await.len(),
            reqs_before_cancel,
            "cancelled run must not hit store endpoints"
        );
    });
}






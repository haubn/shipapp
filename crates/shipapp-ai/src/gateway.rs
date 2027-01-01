use anyhow::{Context, Result, bail};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::net::{SocketAddr, UdpSocket};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;

use crate::client::{ChatMessage, ChatOptions, ImageAspect};
use crate::config::AiConfig;
use crate::router::{AiRouter, global_router_state};

const MAX_HEADER_BYTES: usize = 64 * 1024;
const MAX_BODY_BYTES: usize = 16 * 1024 * 1024;

/// Detects the primary outbound LAN IPv4 address for sharing the local gateway on the network.
pub fn detect_lan_ipv4() -> Option<String> {
    let sock = UdpSocket::bind("0.0.0.0:0").ok()?;
    let _ = sock.connect("8.8.8.8:80");
    let ip = sock.local_addr().ok()?.ip();
    if ip.is_ipv4() && !ip.is_loopback() && !ip.is_unspecified() {
        Some(ip.to_string())
    } else {
        None
    }
}

/// Generates a random local gateway API token (`shipapp-gw-<32 hex chars>`) with zero extra deps.
pub fn generate_gateway_token() -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(1);
    let mut buf = [0u8; 16];
    let filled_os = {
        #[cfg(unix)]
        {
            use std::io::Read;
            std::fs::File::open("/dev/urandom")
                .and_then(|mut f| f.read_exact(&mut buf))
                .is_ok()
        }
        #[cfg(not(unix))]
        {
            false
        }
    };
    if !filled_os {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9e37_79b9_7f4a_7c15);
        let ctr = COUNTER.fetch_add(1, Ordering::Relaxed);
        let pid = std::process::id() as u64;
        let mut s1 = nanos ^ (pid << 17) ^ ctr.wrapping_mul(0xbf58_476d_1ce4_e5b9);
        let mut s2 = nanos.rotate_left(29) ^ ctr.wrapping_mul(0x94d0_49bb_1331_11eb);
        for chunk in buf[..8].iter_mut() {
            s1 ^= s1 << 13;
            s1 ^= s1 >> 7;
            s1 ^= s1 << 17;
            *chunk = (s1 & 0xff) as u8;
            s1 = s1.rotate_right(8);
        }
        for chunk in buf[8..].iter_mut() {
            s2 ^= s2 << 13;
            s2 ^= s2 >> 7;
            s2 ^= s2 << 17;
            *chunk = (s2 & 0xff) as u8;
            s2 = s2.rotate_right(8);
        }
    }
    let mut hex = String::with_capacity(32);
    for b in buf {
        hex.push_str(&format!("{b:02x}"));
    }
    format!("shipapp-gw-{hex}")
}

/// Handle to a running OpenAI-compatible local/LAN HTTP gateway server.
pub struct GatewayHandle {
    bind_addr: SocketAddr,
    router: Arc<AiRouter>,
    requests_served: Arc<AtomicU64>,
    shutdown_tx: watch::Sender<bool>,
}

impl GatewayHandle {
    pub fn bind_addr(&self) -> SocketAddr {
        self.bind_addr
    }

    pub fn local_base_url(&self) -> String {
        format!("http://127.0.0.1:{}/v1", self.bind_addr.port())
    }

    pub fn lan_base_url(&self) -> Option<String> {
        if self.bind_addr.ip().is_unspecified() {
            detect_lan_ipv4().map(|ip| format!("http://{ip}:{}/v1", self.bind_addr.port()))
        } else if !self.bind_addr.ip().is_loopback() {
            Some(format!("http://{}/v1", self.bind_addr))
        } else {
            None
        }
    }

    pub fn update_config(&self, cfg: AiConfig) {
        self.router.update_config(cfg);
    }

    pub fn router(&self) -> Arc<AiRouter> {
        self.router.clone()
    }

    pub fn requests_served(&self) -> u64 {
        self.requests_served.load(Ordering::Relaxed)
    }

    pub fn stop(&self) {
        let _ = self.shutdown_tx.send(true);
    }
}

impl Drop for GatewayHandle {
    fn drop(&mut self) {
        let _ = self.shutdown_tx.send(true);
    }
}

/// Starts the OpenAI-compatible gateway on the caller's Tokio runtime.
pub async fn start_gateway(router: Arc<AiRouter>) -> Result<GatewayHandle> {
    let bind_str = router.config().gateway.effective_bind_addr();
    let listener = TcpListener::bind(&bind_str)
        .await
        .with_context(|| format!("Failed to bind local AI gateway at {bind_str}"))?;
    let bind_addr = listener.local_addr()?;
    let (shutdown_tx, shutdown_rx) = watch::channel(false);
    let requests_served = Arc::new(AtomicU64::new(0));
    let req_counter = requests_served.clone();
    let router_loop = router.clone();

    tokio::spawn(async move {
        loop {
            if *shutdown_rx.borrow() {
                break;
            }
            match tokio::time::timeout(Duration::from_millis(200), listener.accept()).await {
                Ok(Ok((stream, _peer))) => {
                    let r = router_loop.clone();
                    let counter = req_counter.clone();
                    tokio::spawn(async move {
                        let _ = handle_connection(stream, r, counter).await;
                    });
                }
                Ok(Err(_)) => {
                    tokio::time::sleep(Duration::from_millis(25)).await;
                }
                Err(_) => {
                    // Timeout tick: re-check shutdown_rx
                }
            }
        }
    });

    Ok(GatewayHandle {
        bind_addr,
        router,
        requests_served,
        shutdown_tx,
    })
}

/// Starts the gateway on `shipapp-ai`'s shared Tokio runtime using shared live router metrics.
pub fn start_gateway_background(config: AiConfig) -> Result<GatewayHandle> {
    let router = Arc::new(AiRouter::with_shared_metrics(
        config,
        global_router_state().clone(),
    ));
    crate::block_on(start_gateway(router))
}

struct HttpRequest {
    method: String,
    path: String,
    query: String,
    headers: HashMap<String, String>,
    body: Vec<u8>,
}

async fn read_http_request(stream: &mut TcpStream) -> Result<Option<HttpRequest>> {
    let mut buf = Vec::with_capacity(4096);
    let mut tmp = [0u8; 4096];

    let header_end = loop {
        let n = tokio::time::timeout(Duration::from_secs(30), stream.read(&mut tmp))
            .await
            .context("Timed out reading HTTP request headers")??;
        if n == 0 {
            if buf.is_empty() {
                return Ok(None);
            }
            bail!("Unexpected EOF while reading HTTP headers");
        }
        buf.extend_from_slice(&tmp[..n]);
        if let Some(pos) = find_header_end(&buf) {
            break pos;
        }
        if buf.len() > MAX_HEADER_BYTES {
            bail!("HTTP header section exceeded 64 KiB");
        }
    };

    let head_str = String::from_utf8_lossy(&buf[..header_end]);
    let mut lines = head_str.split("\r\n");
    let req_line = lines.next().context("Missing HTTP request line")?;
    let mut parts = req_line.split_whitespace();
    let method = parts
        .next()
        .context("Missing HTTP method")?
        .to_ascii_uppercase();
    let target = parts.next().context("Missing HTTP target")?;
    let (path, query) = match target.split_once('?') {
        Some((p, q)) => (p.to_string(), q.to_string()),
        None => (target.to_string(), String::new()),
    };

    let mut headers = HashMap::new();
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
        }
    }

    let mut body = buf[header_end + 4..].to_vec();
    let is_chunked = headers
        .get("transfer-encoding")
        .is_some_and(|v| v.to_ascii_lowercase().contains("chunked"));

    if is_chunked {
        while !is_chunked_complete(&body) {
            if body.len() > MAX_BODY_BYTES {
                bail!("BODY_TOO_LARGE");
            }
            let n = tokio::time::timeout(Duration::from_secs(30), stream.read(&mut tmp))
                .await
                .context("Timed out reading chunked HTTP body")??;
            if n == 0 {
                break;
            }
            body.extend_from_slice(&tmp[..n]);
        }
        body = decode_chunked(&body)?;
    } else if let Some(cl_raw) = headers.get("content-length") {
        let content_len = cl_raw.parse::<usize>().context("Invalid Content-Length")?;
        if content_len > MAX_BODY_BYTES {
            bail!("BODY_TOO_LARGE");
        }
        while body.len() < content_len {
            let n = tokio::time::timeout(Duration::from_secs(30), stream.read(&mut tmp))
                .await
                .context("Timed out reading HTTP body")??;
            if n == 0 {
                bail!("Unexpected EOF while reading HTTP body");
            }
            body.extend_from_slice(&tmp[..n]);
        }
        body.truncate(content_len);
    }

    Ok(Some(HttpRequest {
        method,
        path,
        query,
        headers,
        body,
    }))
}

fn find_header_end(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|w| w == b"\r\n\r\n")
}

fn is_chunked_complete(buf: &[u8]) -> bool {
    buf.windows(5).any(|w| w == b"0\r\n\r\n")
}

fn decode_chunked(raw: &[u8]) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    let mut pos = 0;
    while pos < raw.len() {
        let line_end = raw[pos..]
            .windows(2)
            .position(|w| w == b"\r\n")
            .map(|rel| pos + rel)
            .context("Malformed chunked encoding")?;
        let size_str = String::from_utf8_lossy(&raw[pos..line_end]);
        let size_hex = size_str.split(';').next().unwrap_or("").trim();
        let size = usize::from_str_radix(size_hex, 16).context("Invalid chunk size")?;
        pos = line_end + 2;
        if size == 0 {
            break;
        }
        if pos + size > raw.len() {
            bail!("Truncated chunked body");
        }
        out.extend_from_slice(&raw[pos..pos + size]);
        pos += size + 2;
    }
    Ok(out)
}

fn check_auth(headers: &HashMap<String, String>, cfg: &AiConfig) -> bool {
    if !cfg.gateway.require_auth || cfg.gateway.api_key.trim().is_empty() {
        return true;
    }
    let expected = cfg.gateway.api_key.trim();
    if let Some(auth) = headers.get("authorization")
        && let Some(token) = auth
            .strip_prefix("Bearer ")
            .or_else(|| auth.strip_prefix("bearer "))
        && token.trim() == expected
    {
        return true;
    }
    if let Some(xkey) = headers.get("x-api-key")
        && xkey.trim() == expected
    {
        return true;
    }
    false
}

fn cors_headers(allow_cors: bool) -> &'static str {
    if allow_cors {
        "Access-Control-Allow-Origin: *\r\nAccess-Control-Allow-Methods: GET, POST, OPTIONS\r\nAccess-Control-Allow-Headers: Content-Type, Authorization, x-api-key, anthropic-version\r\nAccess-Control-Expose-Headers: X-ShipApp-Account, X-ShipApp-Provider, X-ShipApp-Model, X-ShipApp-Failovers, X-ShipApp-Tokens-Used, X-ShipApp-Quota-Pct\r\n"
    } else {
        ""
    }
}

async fn write_json(
    stream: &mut TcpStream,
    status_code: u16,
    reason: &str,
    allow_cors: bool,
    extra_headers: &[(&str, String)],
    payload: &Value,
) -> Result<()> {
    let body = serde_json::to_vec(payload)?;
    let mut head = format!(
        "HTTP/1.1 {status_code} {reason}\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n{}",
        body.len(),
        cors_headers(allow_cors)
    );
    for (k, v) in extra_headers {
        let safe_v = v.replace(['\r', '\n'], " ");
        head.push_str(&format!("{k}: {safe_v}\r\n"));
    }
    head.push_str("\r\n");
    stream.write_all(head.as_bytes()).await?;
    stream.write_all(&body).await?;
    stream.flush().await?;
    Ok(())
}

async fn write_openai_error(
    stream: &mut TcpStream,
    status_code: u16,
    reason: &str,
    allow_cors: bool,
    err_type: &str,
    message: impl Into<String>,
) -> Result<()> {
    let body = json!({
        "error": {
            "message": message.into(),
            "type": err_type,
            "code": status_code,
        }
    });
    write_json(stream, status_code, reason, allow_cors, &[], &body).await
}

fn unix_now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

async fn handle_connection(
    mut stream: TcpStream,
    router: Arc<AiRouter>,
    counter: Arc<AtomicU64>,
) -> Result<()> {
    let cfg = router.config();
    let allow_cors = cfg.gateway.allow_cors;

    let req = match read_http_request(&mut stream).await {
        Ok(Some(r)) => r,
        Ok(None) => return Ok(()),
        Err(err) if err.to_string().contains("BODY_TOO_LARGE") => {
            return write_openai_error(
                &mut stream,
                413,
                "Payload Too Large",
                allow_cors,
                "invalid_request_error",
                "Request body exceeded 16 MiB limit",
            )
            .await;
        }
        Err(err) => {
            return write_openai_error(
                &mut stream,
                400,
                "Bad Request",
                allow_cors,
                "invalid_request_error",
                err.to_string(),
            )
            .await;
        }
    };

    if req.method == "OPTIONS" {
        let resp = format!(
            "HTTP/1.1 204 No Content\r\nContent-Length: 0\r\nConnection: close\r\n{}\r\n",
            cors_headers(allow_cors)
        );
        stream.write_all(resp.as_bytes()).await?;
        stream.flush().await?;
        return Ok(());
    }

    if req.path == "/health" && req.method == "GET" {
        let snap = router.status_snapshot();
        return write_json(
            &mut stream,
            200,
            "OK",
            allow_cors,
            &[],
            &json!({
                "status": "ok",
                "service": "shipapp-ai-gateway",
                "healthy_accounts": snap.healthy_accounts,
                "total_accounts": snap.total_accounts,
                "active_combo_model": snap.active_combo_model,
                "requests_served": counter.load(Ordering::Relaxed),
            }),
        )
        .await;
    }

    if !check_auth(&req.headers, &cfg) {
        return write_openai_error(
            &mut stream,
            401,
            "Unauthorized",
            allow_cors,
            "authentication_error",
            "Missing or invalid Bearer API key for ShipApp Local AI Gateway",
        )
        .await;
    }

    match (req.method.as_str(), req.path.as_str()) {
        ("GET", "/v1/models") | ("GET", "/models") => {
            handle_list_models(&mut stream, &cfg, allow_cors).await
        }
        ("GET", p) if p.starts_with("/v1/models/") || p.starts_with("/models/") => {
            let model_id = p
                .strip_prefix("/v1/models/")
                .or_else(|| p.strip_prefix("/models/"))
                .unwrap_or("")
                .trim();
            handle_get_model(&mut stream, &cfg, allow_cors, model_id).await
        }
        ("POST", "/v1/chat/completions") | ("POST", "/chat/completions") => {
            counter.fetch_add(1, Ordering::Relaxed);
            handle_chat_completions(&mut stream, &router, &cfg, allow_cors, &req.body).await
        }
        ("POST", "/v1/messages") | ("POST", "/messages") => {
            counter.fetch_add(1, Ordering::Relaxed);
            handle_anthropic_messages(&mut stream, &router, &cfg, allow_cors, &req.body).await
        }
        ("POST", "/v1/images/generations") | ("POST", "/images/generations") => {
            counter.fetch_add(1, Ordering::Relaxed);
            handle_images(&mut stream, &router, &cfg, allow_cors, &req.body).await
        }
        ("GET", "/v1/router/status") | ("GET", "/router/status") => {
            let snap = router.status_snapshot();
            write_json(
                &mut stream,
                200,
                "OK",
                allow_cors,
                &[],
                &serde_json::to_value(snap)?,
            )
            .await
        }
        ("POST", "/v1/router/reset-cooldowns") | ("POST", "/router/reset-cooldowns") => {
            router.reset_cooldowns();
            write_json(
                &mut stream,
                200,
                "OK",
                allow_cors,
                &[],
                &json!({ "ok": true, "message": "Cooldowns and RPM windows cleared" }),
            )
            .await
        }
        ("GET", "/v1/router/quotas") | ("GET", "/router/quotas") => {
            let snap = router.quota_snapshot();
            write_json(
                &mut stream,
                200,
                "OK",
                allow_cors,
                &[],
                &serde_json::to_value(snap)?,
            )
            .await
        }
        ("POST", "/v1/router/quotas/reset") | ("POST", "/router/quotas/reset") => {
            let parsed: Value = if req.body.iter().all(|b| b.is_ascii_whitespace()) {
                json!({})
            } else {
                match serde_json::from_slice(&req.body) {
                    Ok(v) => v,
                    Err(err) => {
                        return write_openai_error(
                            &mut stream,
                            400,
                            "Bad Request",
                            allow_cors,
                            "invalid_request_error",
                            format!("Invalid JSON body: {err}"),
                        )
                        .await;
                    }
                }
            };
            let account_id = parsed["account_id"]
                .as_str()
                .map(str::trim)
                .filter(|s| !s.is_empty());
            let scope_raw = parsed["scope"].as_str().unwrap_or("daily");
            let scope = match crate::quota::QuotaResetScope::from_code(scope_raw) {
                Some(s) => s,
                None => {
                    return write_openai_error(
                        &mut stream,
                        400,
                        "Bad Request",
                        allow_cors,
                        "invalid_request_error",
                        format!("Invalid scope '{scope_raw}'. Use daily, monthly, all, or cooldowns."),
                    )
                    .await;
                }
            };
            router.reset_quota(account_id, scope);
            let snap = router.quota_snapshot();
            write_json(
                &mut stream,
                200,
                "OK",
                allow_cors,
                &[],
                &json!({
                    "ok": true,
                    "scope": scope.code(),
                    "account_id": account_id,
                    "quotas": snap,
                }),
            )
            .await
        }
        ("GET", "/v1/router/logs") | ("GET", "/router/logs") => {
            let limit = parse_query_limit(&req.query, 50);
            let logs = router.recent_logs(limit);
            write_json(
                &mut stream,
                200,
                "OK",
                allow_cors,
                &[],
                &json!({ "count": logs.len(), "logs": logs }),
            )
            .await
        }
        ("POST", "/v1/router/logs/clear") | ("POST", "/router/logs/clear") => {
            router.clear_logs();
            write_json(
                &mut stream,
                200,
                "OK",
                allow_cors,
                &[],
                &json!({ "ok": true }),
            )
            .await
        }
        _ => {
            write_openai_error(
                &mut stream,
                404,
                "Not Found",
                allow_cors,
                "invalid_request_error",
                format!("Unknown endpoint: {} {}", req.method, req.path),
            )
            .await
        }
    }
}

async fn handle_list_models(
    stream: &mut TcpStream,
    cfg: &AiConfig,
    allow_cors: bool,
) -> Result<()> {
    let created = unix_now_secs();
    let mut data: Vec<Value> = Vec::new();
    let mut seen_ids = std::collections::HashSet::new();

    for combo in &cfg.combo_models {
        if combo.enabled && seen_ids.insert(combo.id.clone()) {
            data.push(json!({
                "id": combo.id,
                "object": "model",
                "created": created,
                "owned_by": "shipapp-router",
                "strategy": combo.strategy.code(),
                "free_first": combo.free_first,
            }));
        }
    }
    if seen_ids.is_empty() {
        let def = AiConfig::default_free_combo();
        data.push(json!({
            "id": def.id,
            "object": "model",
            "created": created,
            "owned_by": "shipapp-router",
            "strategy": def.strategy.code(),
            "free_first": def.free_first,
        }));
    }
    for acc in &cfg.accounts {
        if acc.enabled {
            data.push(json!({
                "id": format!("account:{}", acc.id),
                "object": "model",
                "created": created,
                "owned_by": acc.provider.code(),
                "tier": acc.tier.code(),
                "upstream_model": acc.model,
            }));
        }
    }

    write_json(
        stream,
        200,
        "OK",
        allow_cors,
        &[],
        &json!({ "object": "list", "data": data }),
    )
    .await
}

async fn handle_chat_completions(
    stream: &mut TcpStream,
    router: &Arc<AiRouter>,
    cfg: &AiConfig,
    allow_cors: bool,
    body: &[u8],
) -> Result<()> {
    let parsed: Value = match serde_json::from_slice(body) {
        Ok(v) => v,
        Err(err) => {
            return write_openai_error(
                stream,
                400,
                "Bad Request",
                allow_cors,
                "invalid_request_error",
                format!("Invalid JSON body: {err}"),
            )
            .await;
        }
    };

    let raw_messages = match parsed["messages"].as_array() {
        Some(arr) if !arr.is_empty() => arr,
        _ => {
            return write_openai_error(
                stream,
                400,
                "Bad Request",
                allow_cors,
                "invalid_request_error",
                "Missing or empty 'messages' array",
            )
            .await;
        }
    };

    let mut messages = Vec::with_capacity(raw_messages.len());
    for item in raw_messages {
        let role = item["role"].as_str().unwrap_or("user").to_string();
        let content = if let Some(s) = item["content"].as_str() {
            s.to_string()
        } else if let Some(parts) = item["content"].as_array() {
            parts
                .iter()
                .filter_map(|p| p.get("text").and_then(Value::as_str))
                .collect::<Vec<_>>()
                .join("\n")
        } else {
            String::new()
        };
        messages.push(ChatMessage { role, content });
    }

    let req_model = parsed["model"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .unwrap_or_else(|| cfg.gateway.default_model.clone());
    let stream_flag = parsed["stream"].as_bool().unwrap_or(false);
    let expect_json = parsed["response_format"]["type"]
        .as_str()
        .is_some_and(|t| t.eq_ignore_ascii_case("json_object"));
    let opts = ChatOptions {
        temperature: parsed["temperature"].as_f64().map(|v| v as f32),
        max_tokens: parsed["max_tokens"]
            .as_u64()
            .or_else(|| parsed["max_completion_tokens"].as_u64())
            .map(|v| v as u32),
        expect_json,
    };

    let routed = match router
        .chat_with_config(cfg, Some(&req_model), &messages, &opts)
        .await
    {
        Ok(res) => res,
        Err(err) => {
            let msg = err.to_string();
            let lower = msg.to_ascii_lowercase();
            let is_limit = lower.contains("unavailable")
                || lower.contains("rate-limited")
                || lower.contains("rate_limited")
                || lower.contains("quota")
                || lower.contains("cooldown")
                || lower.contains("rpm_limited")
                || lower.contains("rpd_limited")
                || lower.contains("tpm_limited")
                || lower.contains("tpd_limited")
                || lower.contains("monthly_req_limited")
                || lower.contains("monthly_tok_limited")
                || lower.contains("budget_exceeded");
            let (code, reason, err_type) = if is_limit {
                (429, "Too Many Requests", "rate_limit_error")
            } else {
                (502, "Bad Gateway", "upstream_error")
            };
            return write_openai_error(stream, code, reason, allow_cors, err_type, msg).await;
        }
    };

    let created = unix_now_secs();
    let completion_id = format!("chatcmpl-shipapp-{created}-{}", routed.latency_ms);
    let extra_headers = [
        ("X-ShipApp-Account", routed.account_id.clone()),
        ("X-ShipApp-Provider", routed.provider.code().to_string()),
        ("X-ShipApp-Model", routed.model_used.clone()),
        (
            "X-ShipApp-Failovers",
            routed.failover_attempts.saturating_sub(1).to_string(),
        ),
        (
            "X-ShipApp-Tokens-Used",
            routed.usage.total_tokens.to_string(),
        ),
        (
            "X-ShipApp-Quota-Pct",
            format!("{:.1}", routed.quota_usage_pct),
        ),
    ];

    if stream_flag {
        let mut head = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream; charset=utf-8\r\nCache-Control: no-cache\r\nConnection: close\r\n{}",
            cors_headers(allow_cors)
        );
        for (k, v) in &extra_headers {
            let safe_v = v.replace(['\r', '\n'], " ");
            head.push_str(&format!("{k}: {safe_v}\r\n"));
        }
        head.push_str("\r\n");
        stream.write_all(head.as_bytes()).await?;

        let role_chunk = json!({
            "id": completion_id,
            "object": "chat.completion.chunk",
            "created": created,
            "model": req_model,
            "choices": [{
                "index": 0,
                "delta": { "role": "assistant", "content": "" },
                "finish_reason": null,
            }]
        });
        stream
            .write_all(format!("data: {role_chunk}\n\n").as_bytes())
            .await?;

        let chars: Vec<char> = routed.content.chars().collect();
        for piece in chars.chunks(64) {
            let text_piece: String = piece.iter().collect();
            let chunk = json!({
                "id": completion_id,
                "object": "chat.completion.chunk",
                "created": created,
                "model": req_model,
                "choices": [{
                    "index": 0,
                    "delta": { "content": text_piece },
                    "finish_reason": null,
                }]
            });
            stream
                .write_all(format!("data: {chunk}\n\n").as_bytes())
                .await?;
        }

        let end_chunk = json!({
            "id": completion_id,
            "object": "chat.completion.chunk",
            "created": created,
            "model": req_model,
            "choices": [{
                "index": 0,
                "delta": {},
                "finish_reason": "stop",
            }]
        });
        stream
            .write_all(format!("data: {end_chunk}\n\ndata: [DONE]\n\n").as_bytes())
            .await?;
        stream.flush().await?;
        return Ok(());
    }

    let resp_json = json!({
        "id": completion_id,
        "object": "chat.completion",
        "created": created,
        "model": req_model,
        "choices": [{
            "index": 0,
            "message": {
                "role": "assistant",
                "content": routed.content,
            },
            "finish_reason": "stop",
        }],
        "usage": {
            "prompt_tokens": routed.usage.prompt_tokens,
            "completion_tokens": routed.usage.completion_tokens,
            "total_tokens": routed.usage.total_tokens,
        },
        "shipapp_router": {
            "account_id": routed.account_id,
            "account_label": routed.account_label,
            "provider": routed.provider.code(),
            "model_used": routed.model_used,
            "proxy": routed.proxy_hint,
            "latency_ms": routed.latency_ms,
            "failover_attempts": routed.failover_attempts,
            "failover_notes": routed.failover_notes,
            "usage": routed.usage,
            "estimated_cost_usd": routed.estimated_cost_usd,
            "quota_usage_pct": routed.quota_usage_pct,
        }
    });
    write_json(stream, 200, "OK", allow_cors, &extra_headers, &resp_json).await
}

async fn handle_images(
    stream: &mut TcpStream,
    router: &Arc<AiRouter>,
    cfg: &AiConfig,
    allow_cors: bool,
    body: &[u8],
) -> Result<()> {
    let parsed: Value = match serde_json::from_slice(body) {
        Ok(v) => v,
        Err(err) => {
            return write_openai_error(
                stream,
                400,
                "Bad Request",
                allow_cors,
                "invalid_request_error",
                format!("Invalid JSON body: {err}"),
            )
            .await;
        }
    };
    let prompt = match parsed["prompt"].as_str().map(str::trim).filter(|s| !s.is_empty()) {
        Some(p) => p,
        None => {
            return write_openai_error(
                stream,
                400,
                "Bad Request",
                allow_cors,
                "invalid_request_error",
                "Missing 'prompt' field",
            )
            .await;
        }
    };
    let size_str = parsed["size"].as_str().unwrap_or("1024x1024");
    let aspect = if size_str.contains("1792x1024") || size_str.contains("1536x1024") {
        ImageAspect::Landscape16x9
    } else if size_str.contains("1024x1792") || size_str.contains("1024x1536") {
        ImageAspect::Portrait9x16
    } else {
        ImageAspect::Square1x1
    };
    let req_model = parsed["model"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let routed = match router
        .generate_image_with_config(cfg, req_model, prompt, aspect)
        .await
    {
        Ok(r) => r,
        Err(err) => {
            return write_openai_error(
                stream,
                429,
                "Too Many Requests",
                allow_cors,
                "rate_limit_error",
                err.to_string(),
            )
            .await;
        }
    };

    let b64 = STANDARD.encode(&routed.image.bytes);
    let extra_headers = [
        ("X-ShipApp-Account", routed.account_id),
        ("X-ShipApp-Provider", routed.provider.code().to_string()),
        ("X-ShipApp-Model", routed.model_used),
    ];
    write_json(
        stream,
        200,
        "OK",
        allow_cors,
        &extra_headers,
        &json!({
            "created": unix_now_secs(),
            "data": [{
                "b64_json": b64,
                "revised_prompt": routed.image.revised_prompt,
            }]
        }),
    )
    .await
}

fn parse_query_limit(query: &str, default_limit: usize) -> usize {
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=')
            && k.eq_ignore_ascii_case("limit")
            && let Ok(n) = v.trim().parse::<usize>()
        {
            return n.clamp(1, 200);
        }
    }
    default_limit
}

fn is_limit_error_msg(lower: &str) -> bool {
    lower.contains("unavailable")
        || lower.contains("rate-limited")
        || lower.contains("rate_limited")
        || lower.contains("quota")
        || lower.contains("cooldown")
        || lower.contains("rpm_limited")
        || lower.contains("rpd_limited")
        || lower.contains("tpm_limited")
        || lower.contains("tpd_limited")
        || lower.contains("monthly_req_limited")
        || lower.contains("monthly_tok_limited")
        || lower.contains("budget_exceeded")
}

async fn write_anthropic_error(
    stream: &mut TcpStream,
    status_code: u16,
    reason: &str,
    allow_cors: bool,
    err_type: &str,
    message: impl Into<String>,
) -> Result<()> {
    let body = json!({
        "type": "error",
        "error": {
            "type": err_type,
            "message": message.into(),
        }
    });
    write_json(stream, status_code, reason, allow_cors, &[], &body).await
}

async fn handle_get_model(
    stream: &mut TcpStream,
    cfg: &AiConfig,
    allow_cors: bool,
    raw_model_id: &str,
) -> Result<()> {
    let model_id = raw_model_id
        .replace("%3A", ":")
        .replace("%3a", ":");
    let created = unix_now_secs();
    for combo in &cfg.combo_models {
        if combo.enabled && combo.id.eq_ignore_ascii_case(&model_id) {
            return write_json(
                stream,
                200,
                "OK",
                allow_cors,
                &[],
                &json!({
                    "id": combo.id,
                    "object": "model",
                    "created": created,
                    "owned_by": "shipapp-router",
                    "strategy": combo.strategy.code(),
                    "free_first": combo.free_first,
                }),
            )
            .await;
        }
    }
    if cfg.combo_models.is_empty() {
        let def = AiConfig::default_free_combo();
        if def.id.eq_ignore_ascii_case(&model_id) {
            return write_json(
                stream,
                200,
                "OK",
                allow_cors,
                &[],
                &json!({
                    "id": def.id,
                    "object": "model",
                    "created": created,
                    "owned_by": "shipapp-router",
                    "strategy": def.strategy.code(),
                    "free_first": def.free_first,
                }),
            )
            .await;
        }
    }
    if let Some(acc_id) = model_id.strip_prefix("account:")
        && let Some(acc) = cfg
            .accounts
            .iter()
            .find(|a| a.enabled && a.id.eq_ignore_ascii_case(acc_id))
    {
        return write_json(
            stream,
            200,
            "OK",
            allow_cors,
            &[],
            &json!({
                "id": format!("account:{}", acc.id),
                "object": "model",
                "created": created,
                "owned_by": acc.provider.code(),
                "tier": acc.tier.code(),
                "upstream_model": acc.model,
            }),
        )
        .await;
    }

    write_openai_error(
        stream,
        404,
        "Not Found",
        allow_cors,
        "invalid_request_error",
        format!("Model '{model_id}' not found"),
    )
    .await
}

async fn handle_anthropic_messages(
    stream: &mut TcpStream,
    router: &Arc<AiRouter>,
    cfg: &AiConfig,
    allow_cors: bool,
    body: &[u8],
) -> Result<()> {
    let parsed: Value = match serde_json::from_slice(body) {
        Ok(v) => v,
        Err(err) => {
            return write_anthropic_error(
                stream,
                400,
                "Bad Request",
                allow_cors,
                "invalid_request_error",
                format!("Invalid JSON body: {err}"),
            )
            .await;
        }
    };

    let raw_messages = match parsed["messages"].as_array() {
        Some(arr) if !arr.is_empty() => arr,
        _ => {
            return write_anthropic_error(
                stream,
                400,
                "Bad Request",
                allow_cors,
                "invalid_request_error",
                "Missing or empty 'messages' array",
            )
            .await;
        }
    };

    let mut messages = Vec::with_capacity(raw_messages.len() + 1);
    if let Some(sys_str) = parsed.get("system").and_then(Value::as_str) {
        if !sys_str.trim().is_empty() {
            messages.push(ChatMessage::system(sys_str));
        }
    } else if let Some(sys_arr) = parsed.get("system").and_then(Value::as_array) {
        let joined = sys_arr
            .iter()
            .filter_map(|b| b.get("text").and_then(Value::as_str))
            .collect::<Vec<_>>()
            .join("\n\n");
        if !joined.trim().is_empty() {
            messages.push(ChatMessage::system(joined));
        }
    }

    for item in raw_messages {
        let role = item["role"].as_str().unwrap_or("user").to_string();
        let content = if let Some(s) = item["content"].as_str() {
            s.to_string()
        } else if let Some(blocks) = item["content"].as_array() {
            blocks
                .iter()
                .filter_map(|b| {
                    let ty = b.get("type").and_then(Value::as_str).unwrap_or("text");
                    if ty == "text" {
                        b.get("text").and_then(Value::as_str)
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>()
                .join("\n")
        } else {
            String::new()
        };
        messages.push(ChatMessage { role, content });
    }

    let req_model = parsed["model"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .unwrap_or_else(|| cfg.gateway.default_model.clone());
    let stream_flag = parsed["stream"].as_bool().unwrap_or(false);
    let opts = ChatOptions {
        temperature: parsed["temperature"].as_f64().map(|v| v as f32),
        max_tokens: parsed["max_tokens"].as_u64().map(|v| v as u32),
        expect_json: false,
    };

    let routed = match router
        .chat_with_config(cfg, Some(&req_model), &messages, &opts)
        .await
    {
        Ok(res) => res,
        Err(err) => {
            let msg = err.to_string();
            let lower = msg.to_ascii_lowercase();
            let (code, reason, err_type) = if is_limit_error_msg(&lower) {
                (429, "Too Many Requests", "rate_limit_error")
            } else {
                (502, "Bad Gateway", "api_error")
            };
            return write_anthropic_error(stream, code, reason, allow_cors, err_type, msg).await;
        }
    };

    let created = unix_now_secs();
    let msg_id = format!("msg_shipapp_{created}_{}", routed.latency_ms);
    let extra_headers = [
        ("X-ShipApp-Account", routed.account_id.clone()),
        ("X-ShipApp-Provider", routed.provider.code().to_string()),
        ("X-ShipApp-Model", routed.model_used.clone()),
        (
            "X-ShipApp-Failovers",
            routed.failover_attempts.saturating_sub(1).to_string(),
        ),
        (
            "X-ShipApp-Tokens-Used",
            routed.usage.total_tokens.to_string(),
        ),
        (
            "X-ShipApp-Quota-Pct",
            format!("{:.1}", routed.quota_usage_pct),
        ),
    ];

    if stream_flag {
        let mut head = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream; charset=utf-8\r\nCache-Control: no-cache\r\nConnection: close\r\n{}",
            cors_headers(allow_cors)
        );
        for (k, v) in &extra_headers {
            let safe_v = v.replace(['\r', '\n'], " ");
            head.push_str(&format!("{k}: {safe_v}\r\n"));
        }
        head.push_str("\r\n");
        stream.write_all(head.as_bytes()).await?;

        let msg_start = json!({
            "type": "message_start",
            "message": {
                "id": msg_id,
                "type": "message",
                "role": "assistant",
                "content": [],
                "model": req_model,
                "stop_reason": null,
                "stop_sequence": null,
                "usage": {
                    "input_tokens": routed.usage.prompt_tokens,
                    "output_tokens": 0,
                }
            }
        });
        let block_start = json!({
            "type": "content_block_start",
            "index": 0,
            "content_block": { "type": "text", "text": "" }
        });
        stream
            .write_all(
                format!(
                    "event: message_start\ndata: {msg_start}\n\nevent: content_block_start\ndata: {block_start}\n\n"
                )
                .as_bytes(),
            )
            .await?;

        let chars: Vec<char> = routed.content.chars().collect();
        for piece in chars.chunks(64) {
            let text_piece: String = piece.iter().collect();
            let delta = json!({
                "type": "content_block_delta",
                "index": 0,
                "delta": { "type": "text_delta", "text": text_piece }
            });
            stream
                .write_all(format!("event: content_block_delta\ndata: {delta}\n\n").as_bytes())
                .await?;
        }

        let block_stop = json!({ "type": "content_block_stop", "index": 0 });
        let msg_delta = json!({
            "type": "message_delta",
            "delta": { "stop_reason": "end_turn", "stop_sequence": null },
            "usage": { "output_tokens": routed.usage.completion_tokens }
        });
        let msg_stop = json!({ "type": "message_stop" });
        stream
            .write_all(
                format!(
                    "event: content_block_stop\ndata: {block_stop}\n\nevent: message_delta\ndata: {msg_delta}\n\nevent: message_stop\ndata: {msg_stop}\n\n"
                )
                .as_bytes(),
            )
            .await?;
        stream.flush().await?;
        return Ok(());
    }

    let resp_json = json!({
        "id": msg_id,
        "type": "message",
        "role": "assistant",
        "model": req_model,
        "content": [{
            "type": "text",
            "text": routed.content,
        }],
        "stop_reason": "end_turn",
        "stop_sequence": null,
        "usage": {
            "input_tokens": routed.usage.prompt_tokens,
            "output_tokens": routed.usage.completion_tokens,
        },
        "shipapp_router": {
            "account_id": routed.account_id,
            "account_label": routed.account_label,
            "provider": routed.provider.code(),
            "model_used": routed.model_used,
            "proxy": routed.proxy_hint,
            "latency_ms": routed.latency_ms,
            "failover_attempts": routed.failover_attempts,
            "failover_notes": routed.failover_notes,
            "usage": routed.usage,
            "estimated_cost_usd": routed.estimated_cost_usd,
            "quota_usage_pct": routed.quota_usage_pct,
        }
    });
    write_json(stream, 200, "OK", allow_cors, &extra_headers, &resp_json).await
}

# ShipApp AI Integration (`shipapp-ai`)

`shipapp-ai` is ShipApp's pure-Rust, multi-provider AI engine (`reqwest` + `rustls` + `tokio`, zero OpenSSL and zero new external Cargo dependencies). It powers AI workflows across:

- **ShipApp Studio GUI** (`AI Studio` tab, shortcut `Cmd/Ctrl+5`)
- **Headless CLI** (`shipapp ai ...`)
- **MCP Server** (`shipapp-mcp` / `shipapp mcp`, adding 12 AI Assistant tools — **48 tools total**)

---

## 1. Supported Providers & Default Models

| Provider | Code | Default Base URL | Default Text Model | Default Image Model | API Key Required |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **OpenAI** | `openai` | `https://api.openai.com/v1` | `gpt-4o-mini` | `gpt-image-1` | Yes |
| **Google Gemini** | `gemini` | `https://generativelanguage.googleapis.com/v1beta` | `gemini-2.5-flash` | `imagen-3.0-generate-002` | Yes |
| **Anthropic Claude** | `claude` | `https://api.anthropic.com/v1` | `claude-sonnet-4-20250514` | *(use Image Provider override)* | Yes |
| **Ollama (Local)** | `ollama` | `http://localhost:11434` | `llama3.2` | *(use Image Provider override)* | No |
| **OpenAI-Compatible** | `openai_compatible` | `https://api.openai.com/v1` | `gpt-4o-mini` | `gpt-image-1` | Yes |

> **Image Generation Compatibility:**
> - **OpenAI**: supports both `gpt-image-1` (`1024×1536` / `1536×1024` / `1024×1024`, no `response_format` param) and `dall-e-3` (`1024×1792` / `1792×1024` / `1024×1024`, `response_format=b64_json`).
> - **Google Gemini**: supports Imagen (`:predict` endpoint, e.g. `imagen-3.0-generate-002`) and native Gemini image models (`:generateContent`, e.g. `gemini-2.0-flash-exp-image-generation` / `gemini-2.5-flash-image`).
> - **Claude & Ollama**: set **Image Provider** to `openai` or `gemini` (in AI Studio Settings or via `SHIPAPP_AI_IMAGE_PROVIDER`) to generate backgrounds and icons while keeping Claude/Ollama for text & design planning.

---

## 2. Configuration & Security

Configuration is loaded in priority order:

1. **Config file**: `~/.config/shipapp/ai_config.json` (or `$XDG_CONFIG_HOME/shipapp/ai_config.json` on Linux, `%APPDATA%\shipapp\ai_config.json` on Windows).
   - Written by the **Save Settings** button in `AI Studio` with restrictive **`0600`** permissions on Unix.
   - API keys are **never** saved inside `.shipapp.json` project files and **never** printed in `Debug` output, CLI status, or MCP responses (only a masked hint like `sk-…abcd`).
2. **Explicit environment variable overrides**:
   | Variable | Description |
   | :--- | :--- |
   | `SHIPAPP_AI_PROVIDER` | `openai`, `gemini`, `claude`, `ollama`, or `openai_compatible` |
   | `SHIPAPP_AI_API_KEY` | Primary API key |
   | `SHIPAPP_AI_BASE_URL` | Base URL override (e.g. local proxy, vLLM, OpenRouter, Groq) |
   | `SHIPAPP_AI_MODEL` | Text model override |
   | `SHIPAPP_AI_IMAGE_PROVIDER` | Separate image provider (`openai`, `gemini`, `openai_compatible`) |
   | `SHIPAPP_AI_IMAGE_API_KEY` | API key for the image provider override |
   | `SHIPAPP_AI_IMAGE_BASE_URL` | Base URL override for the image provider |
   | `SHIPAPP_AI_IMAGE_MODEL` | Image model override |
3. **Standard provider env fallbacks** (used when `api_key` / `base_url` are unset):
   - `OPENAI_API_KEY` (`openai`, `openai_compatible`)
   - `GEMINI_API_KEY` or `GOOGLE_API_KEY` (`gemini`)
   - `ANTHROPIC_API_KEY` (`claude`)
   - `OLLAMA_HOST` (`ollama`, when `SHIPAPP_AI_BASE_URL` is unset)

Security details:
- Gemini requests send the key via the **`x-goog-api-key`** HTTP header (never in the URL query string).
- Anthropic Claude requests send **`x-api-key`** and **`anthropic-version: 2023-06-01`**.
- OpenAI chat requests retry automatically without `response_format` if a compatible endpoint returns HTTP `400`.

---

## 3. Studio UI (`AI Studio` — `Cmd/Ctrl+5`)

Open the **AI Studio** tab (a green status dot appears when a provider is ready):

- **Left panel**:
  - Provider selector pills (`OpenAI`, `Gemini`, `Claude`, `Ollama`, `Custom`).
  - Masked API Key input (with visibility toggle), Base URL, Model, Image Provider override, Image Model, and optional Image API Key.
  - **Save Settings** (persists to `ai_config.json` with `0600`) and **Test Connection**.
  - Shared **App Brief** textarea and brand **Tone** chips (`Professional`, `Playful`, `Minimal`, `Bold`).
- **Right panel (2×2 workflow cards + output preview)**:
  1. **ASO Copywriter**: generates screenshot headlines/subtitles, Feature Graphic copy, and SEO store listing metadata (persisted in `store_listings[locale]`, showing live `Play /30 • Short /80 • iOS KW /100` status badge).
  2. **1-Click Translate & SEO Pack**: batch-translates slides, Feature Graphic, and existing `store_listings` (4 locales/request), or runs **Full SEO Pack** (2 locales/request) to write native SEO copy + optional **With AI BG** culturally tailored backgrounds per locale (`project`, `global_top5`, `americas`, `sea`, `europe`, `east_asia`, or `all_32`).
  3. **Design & Layout Director**: picks a template from ShipApp's **100 built-in presets**, hex palette, background pattern, and per-slide layouts (fully **undoable** via `Cmd/Ctrl+Z`).
  4. **AI Image Generator**: generates full-bleed PNG backgrounds for slides or the Feature Graphic — scoped to **`All Locales`** or **`Only <active_locale>`** (`localized_background_images[locale]`, clearable via the `"AI Background Active • Clear"` chip) — or a `1024×1024` App Icon.

---

## 4. Headless CLI (`shipapp ai`)

```bash
# Inspect safe redacted AI configuration status
shipapp ai status

# Generate ASO copy & SEO store listing (add --apply to save into .shipapp.json)
shipapp ai aso ./demo.shipapp.json \
  --description "Smart habit tracker with daily streaks and focus timer" \
  --locale en-US \
  --tone Professional \
  --apply

# Translate project (slides, Feature Graphic & store_listings) into a pack or CSV locales
shipapp ai translate ./demo.shipapp.json \
  --locales global_top5 \
  --source en-US \
  --apply

# Generate native localized SEO listings + optional per-locale AI background images
shipapp ai seo-pack ./demo.shipapp.json \
  --description "Smart habit tracker with daily streaks and focus timer" \
  --locales en-US,vi,ja \
  --with-images \
  --apply

# End-to-end auto-publish (AI SEO + per-locale images -> validate -> Fastlane export -> Google Play & App Store Connect)
# Dry-run by default! Add --live (and optionally --commit-play) only after reviewing the plan.
shipapp ai publish ./demo.shipapp.json \
  --description "Smart habit tracker with daily streaks and focus timer" \
  --locales en-US,vi \
  --platform both \
  --version-id <APPLE_VERSION_ID> \
  --with-images

# Recommend template, palette & layouts from 100 built-in presets
shipapp ai design ./demo.shipapp.json \
  --description "Minimalist personal finance & budget planner" \
  --dark \
  --apply

# Generate a PNG image (target: slide-bg, feature-bg, or icon)
shipapp ai image \
  --target slide-bg \
  --prompt "Clean deep indigo abstract gradient mesh, subtle glow, minimal, no text" \
  --out ./assets/ai_slide_bg.png
```

---

## 5. MCP AI Assistant Tools (12)

When running `shipapp-mcp` (or `shipapp mcp`), 12 AI tools are exposed alongside the 36 store & sync tools (**48 tools total**):

| Tool | Purpose | Safety Default |
| :--- | :--- | :--- |
| `ai_config_status` | Safe provider, model, base URL, and image readiness check. | Read-only, keys masked |
| `ai_generate_aso_copy` | Generate screenshot, Feature Graphic, and SEO listing copy (`store_listings`). | `apply_to_project=false` |
| `ai_translate_project` | Batch-translate `.shipapp.json` (including `store_listings`) across locales or packs. | `dry_run=true` |
| `ai_suggest_design` | Pick from 100 templates, palette, decoration & layouts. | `apply=false` |
| `ai_generate_image` | Generate `slide_bg`, `feature_bg`, or `icon` PNG (optional `locale` scope). | `attach_to_project=false` |
| `ai_draft_review_replies` | Draft localized replies (`inline`, `google_play`, or `app_store` source; caps Play replies at 350 chars). | Never posts automatically |
| `ai_optimize_store_metadata` | Optimize title, subtitle, keywords & descriptions within store limits. | Read-only recommendations |
| `ai_generate_localized_store_pack` | Generate native SEO titles, subtitles, keywords, descriptions, slide copy & optional per-locale AI backgrounds. | `dry_run=true` |
| `ai_autopublish_to_stores` | End-to-end AI SEO + per-locale image + validation + Fastlane export + Google Play & App Store Connect auto-updater. | `dry_run=true`, `commit_google_play=false` |
| `ai_router_status` | Inspect multi-account router health, active proxy cooldowns, and combo status (secrets redacted). | Read-only |
| `ai_quota_status` | Inspect per-account RPM/RPD/TPM/TPD, monthly usage, USD budgets, and UTC reset timers. | Read-only |
| `ai_quota_reset` | Reset quota counters (`daily`, `monthly`, `all`, or `cooldowns`) globally or for one account. | Defaults to `cooldowns` scope |

Plus resource **`shipapp://ai/setup-guide`** and prompt **`ai_localize_and_publish`**. See **[docs/MCP.md](MCP.md)** for full MCP client configuration.

---

## 6. Multi-Account Router, Free-Tier Pool, Proxy & Local OpenAI / Anthropic Gateway

`shipapp-ai` includes a built-in **Smart Router** and **OpenAI- & Anthropic-compatible Local / Public-LAN HTTP Gateway** (zero extra dependencies — pure `tokio` + `reqwest` + `rustls`):

### Free-Tier Quick-Add Presets (`shipapp ai presets`)

| Preset ID | Provider | Default Model | Tier | RPM / RPD Cap | Notes |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `gemini_free` | Gemini | `gemini-2.5-flash` | `free` | 10 / 250 | Google AI Studio free tier (supports `imagen-3.0-generate-002`) |
| `gemini_lite_free` | Gemini | `gemini-2.5-flash-lite` | `free` | 15 / 1000 | High-RPD free Gemini model |
| `groq_free` | OpenAI-Compatible | `llama-3.3-70b-versatile` | `free` | 25 / 1000 | `https://api.groq.com/openai/v1` |
| `openrouter_free` | OpenAI-Compatible | `openrouter/free` | `free` | 18 / 200 | `https://openrouter.ai/api/v1` (automatic `:free` pool) |
| `cerebras_free` | OpenAI-Compatible | `llama-3.3-70b` | `free` | 25 / 1000 | `https://api.cerebras.ai/v1` |
| `github_models_free` | OpenAI-Compatible | `openai/gpt-4o-mini` | `free` | 10 / 150 | `https://models.github.ai/inference` (`models:read` token) |
| `mistral_free` | OpenAI-Compatible | `mistral-small-latest` | `free` | 15 / 500 | `https://api.mistral.ai/v1` |
| `ollama_local` | Ollama | `llama3.2` | `local` | Unlimited | `http://127.0.0.1:11434` (offline fallback, no key) |

### Anti-Ban Proxy & Automatic Failover
- Assign a dedicated HTTP/HTTPS proxy per account (`http://[user:pass@]host:port` or `https://host:port`), or populate the shared **Global Proxy Pool** and enable rotation (`rotate_proxy_pool: true`).
- Failing proxies enter an automatic **120s cooldown** so subsequent requests skip unhealthy entries until recovery; click **Test Proxies** in **AI Studio → Router & Accounts** or run `shipapp ai proxy-test` to verify connectivity safely.
- Proxy passwords and API keys are always redacted in `Debug`, `status_json()`, `GET /v1/router/status`, `GET /v1/router/logs`, CSV exports, and UI logs.
- Incoming `role: "developer"` messages are normalized to `"system"` across all providers (OpenAI, Gemini, Claude, Ollama) for seamless compatibility with newer OpenAI SDK clients.
- On `429` / `Retry-After`, quota exhaustion (`402` / `RESOURCE_EXHAUSTED` / `insufficient_quota`), auth/ban (`401`/`403`), or transient `5xx`/proxy errors, the router puts that account on cooldown and **immediately retries the next healthy model/account** inside the same request (no manual retry needed).
- Proactive rolling 60s **RPM** and UTC **RPD** limits skip saturated accounts before calling upstream.
- Supports virtual **Combo Models** (`shipapp-free-auto` by default) with 4 strategies: `free_first_round_robin`, `round_robin`, `priority_failover`, and `least_used`.
- *(Note: `socks5://` / `socks4://` proxies are intentionally rejected with a clear message to keep zero external dependencies; use HTTP/HTTPS proxies.)*

### CLI Setup & Local/LAN Server (`shipapp ai serve`)

```bash
# List all built-in free-first presets
shipapp ai presets

# Add multiple free accounts with dedicated HTTP proxies
shipapp ai account-add --preset gemini_free --label "Gemini #1" --api-key "AIza..." --proxy "http://user:pass@proxy1:8080"
shipapp ai account-add --preset groq_free --label "Groq #1" --api-key "gsk_..." --proxy "http://user:pass@proxy2:8080"
shipapp ai account-add --preset openrouter_free --label "OpenRouter #1" --api-key "sk-or-..."
shipapp ai account-add --preset ollama_local --label "Ollama Fallback"

# Test connectivity for configured proxy pool or a single proxy (credentials masked)
shipapp ai proxy-test
shipapp ai proxy-test --proxy "http://user:pass@proxy1:8080" --target "https://clients3.google.com/generate_204"

# Inspect redacted account list & live router config
shipapp ai accounts

# Create a custom virtual combo model
shipapp ai combo-save --id my-free-pool --name "Free Fast Combo" --strategy free_first_round_robin --max-retries 8

# Start OpenAI + Anthropic-compatible server on localhost (127.0.0.1:8787)
shipapp ai serve --port 8787

# Or expose on local LAN (0.0.0.0:8787) protected with a Bearer / x-api-key token
shipapp ai serve --port 8787 --public-lan --api-key "shipapp-gw-my-secret-token"
```

### Connecting External Apps (Cursor, Claude Code, Open WebUI, Continue, Python SDK, `curl`)
- **OpenAI Base URL**: `http://127.0.0.1:8787/v1` (or `http://<LAN-IP>:8787/v1` with `--public-lan`)
- **Anthropic Base URL**: `http://127.0.0.1:8787` (e.g. `ANTHROPIC_BASE_URL=http://127.0.0.1:8787` for Claude Code; supports `x-api-key` + `anthropic-version: 2023-06-01`)
- **Model**: `shipapp-free-auto` (or any custom combo ID, or `account:<id>` to pin one account)
- **Gateway Auto-Start & Live Logs**: enabling the server in **AI Studio → Local API** persists `gateway.enabled: true` so it auto-starts on next app launch, with 1-click Copy buttons and a 200-entry **Live Request & Failover Log**.
- **Endpoints**: `GET /health`, `GET /v1/models`, `GET /v1/models/<id>`, `POST /v1/chat/completions` (`stream: true` SSE), `POST /v1/messages` (Anthropic JSON & SSE), `POST /v1/images/generations`, `GET /v1/router/status`, `POST /v1/router/reset-cooldowns`, `GET /v1/router/quotas`, `POST /v1/router/quotas/reset`, `GET /v1/router/logs?limit=50`, `POST /v1/router/logs/clear`

```bash
# OpenAI Chat Completions
curl http://127.0.0.1:8787/v1/chat/completions \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer shipapp-gw-my-secret-token" \
  -d '{
    "model": "shipapp-free-auto",
    "messages": [{"role": "user", "content": "Write 3 App Store taglines"}]
  }'

# Anthropic Messages API
curl http://127.0.0.1:8787/v1/messages \
  -H "Content-Type: application/json" \
  -H "anthropic-version: 2023-06-01" \
  -H "x-api-key: shipapp-gw-my-secret-token" \
  -d '{
    "model": "shipapp-free-auto",
    "max_tokens": 256,
    "messages": [{"role": "user", "content": "Write 3 App Store taglines"}]
  }'
```

### Per-API Quota Management (Requests, Tokens, USD Budgets & CSV Export)
Each configured account tracks and optionally enforces 8 quota dimensions inside a persistent local ledger (`ai_quota_usage.json`, Unix mode `0600`, UTC daily/monthly rollovers):

- **Request limits**: `RPM` (rolling 60s), `RPD` (UTC day), `monthly_request_limit` (UTC month)
- **Token limits**: `TPM` (rolling 60s), `TPD` (UTC day), `monthly_token_limit` (UTC month) — parsed from real provider responses (`usage`, `usageMetadata`, `eval_count`) with a 4-chars/token fallback estimate
- **USD Budgets & pricing**: `daily_budget_usd`, `monthly_budget_usd`, `cost_per_1m_input_usd`, `cost_per_1m_output_usd`, `cost_per_image_usd` (editable via **`$/Img`** in AI Studio)
- **Warning & enforcement**: `warn_threshold_pct` (default `80%`) flags accounts as `warning`; `enforce_limits` (`true` by default) skips saturated accounts and fails over automatically inside the same call, or set `false` (monitor-only) to warn without blocking.
- **Upstream rate-limit headers**: Captures `x-ratelimit-*` and `anthropic-ratelimit-*` remaining/limit/reset headers for live visibility in the **AI Studio → Quotas** tab.
- **Gateway headers**: `/v1/chat/completions` and `/v1/messages` emit `X-ShipApp-Tokens-Used` and `X-ShipApp-Quota-Pct` along with real `usage` counts and `shipapp_router.estimated_cost_usd`.

```bash
# View live & persisted quota usage for all accounts (or one account)
shipapp ai quotas
shipapp ai quotas --account gemini-free-1

# Export quota report to CSV or JSON (zero secrets)
shipapp ai quota-export --out ./quotas.csv
shipapp ai quota-export --out ./quotas.json

# Update limits/pricing without touching API key or proxy credentials
shipapp ai quota-set gemini-free-1 --rpm 10 --rpd 250 --tpd 500000 --daily-budget 0.50 --warn-pct 80

# Monitor-only mode (warn without blocking/failing over)
shipapp ai quota-set groq-free-1 --tpd 100000 --enforce false

# Reset counters (daily | monthly | all | cooldowns)
shipapp ai quota-reset --scope daily
shipapp ai quota-reset --account gemini-free-1 --scope all

# Gateway HTTP API
curl http://127.0.0.1:8787/v1/router/quotas
curl -X POST http://127.0.0.1:8787/v1/router/quotas/reset -H "Content-Type: application/json" -d '{"scope":"daily"}'
curl "http://127.0.0.1:8787/v1/router/logs?limit=20"
```

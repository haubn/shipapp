# ShipApp AI Integration (`shipapp-ai`)

`shipapp-ai` is ShipApp's pure-Rust, multi-provider AI engine (`reqwest` + `rustls` + `tokio`, zero OpenSSL and zero new external Cargo dependencies). It powers AI workflows across:

- **ShipApp Studio GUI** (`AI Studio` tab, shortcut `Cmd/Ctrl+5`)
- **Headless CLI** (`shipapp ai ...`)
- **MCP Server** (`shipapp-mcp` / `shipapp mcp`, adding 9 AI Assistant tools — **45 tools total**)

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

## 5. MCP AI Assistant Tools (9)

When running `shipapp-mcp` (or `shipapp mcp`), 9 AI tools are exposed alongside the 36 store & sync tools (**45 tools total**):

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

Plus resource **`shipapp://ai/setup-guide`** and prompt **`ai_localize_and_publish`**. See **[docs/MCP.md](MCP.md)** for full MCP client configuration.

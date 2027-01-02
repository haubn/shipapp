# ShipApp User Guide

**English** · [简体中文](guides/USER_GUIDE.zh-Hans.md) · [繁體中文](guides/USER_GUIDE.zh-Hant.md) · [日本語](guides/USER_GUIDE.ja.md) · [한국어](guides/USER_GUIDE.ko.md) · [Español](guides/USER_GUIDE.es.md) · [Português](guides/USER_GUIDE.pt.md) · [Français](guides/USER_GUIDE.fr.md) · [Deutsch](guides/USER_GUIDE.de.md) · [Italiano](guides/USER_GUIDE.it.md) · [Русский](guides/USER_GUIDE.ru.md) · [العربية](guides/USER_GUIDE.ar.md) · [हिन्दी](guides/USER_GUIDE.hi.md) · [Tiếng Việt](guides/USER_GUIDE.vi.md) · [Bahasa Indonesia](guides/USER_GUIDE.id.md) · [ภาษาไทย](guides/USER_GUIDE.th.md) · [Türkçe](guides/USER_GUIDE.tr.md) · [Nederlands](guides/USER_GUIDE.nl.md) · [Polski](guides/USER_GUIDE.pl.md) · [Bahasa Melayu](guides/USER_GUIDE.ms.md)

[README](../README.md) · [AI Integration Reference](AI.md) · [MCP Server Reference](MCP.md)

Welcome to the illustrated step-by-step **ShipApp User Guide**. ShipApp is a cross-platform Rust desktop studio built with **GPUI 0.3 / GPUI Kit 1.2** (plus a headless CLI and **MCP server**) for designing, validating, translating, and publishing **Apple App Store Connect** and **Google Play Console** assets (2026 specifications).

## Table of Contents

1. [Getting Started & Installation](#1-getting-started--installation)
2. [Workspace Overview & Keyboard Shortcuts](#2-workspace-overview--keyboard-shortcuts)
3. [Designing App Store & Google Play Screenshots](#3-designing-app-store--google-play-screenshots)
4. [100+ Templates, Custom Designs & Drag-and-Drop Overlays](#4-100-templates-custom-designs--drag-and-drop-overlays)
5. [Storefront Preview — App Store & Google Play](#5-storefront-preview--app-store--google-play)
6. [Google Play Feature Graphic Studio (`1024 × 500`)](#6-google-play-feature-graphic-studio-1024--500)
7. [App Icon Pack Generator](#7-app-icon-pack-generator)
8. [Localization (32 Store Locales), Compliance Checks & Export](#8-localization-32-store-locales-compliance-checks--export)
9. [AI Studio — ASO/SEO Copy, Translation, Design & AI Backgrounds](#9-ai-studio--asoseo-copy-translation-design--ai-backgrounds)
10. [Headless CLI & CI/CD Automation](#10-headless-cli--cicd-automation)
11. [Auto-Publishing with MCP Server (`shipapp-mcp`)](#11-auto-publishing-with-mcp-server-shipapp-mcp)

---

## 1. Getting Started & Installation

### Option A: Download Prebuilt Releases
Download the archive for your platform from **GitHub Releases** (every archive includes both the `shipapp` Studio/CLI and the headless `shipapp-mcp` server, plus `SHA256SUMS.txt`):
- **macOS (Apple Silicon & Intel)**: `shipapp-<version>-macos-arm64.tar.gz` or `shipapp-<version>-macos-x64.tar.gz` (contains `ShipApp.app` and `shipapp-mcp`).
- **Windows (x64 & ARM64)**: `shipapp-<version>-windows-x64.zip` (`shipapp.exe` and `shipapp-mcp.exe`).
- **Windows ARM64**: `shipapp-<version>-windows-arm64.zip`.
- **Linux (x64)**: `shipapp-<version>-linux-x64.tar.gz` (`shipapp` and `shipapp-mcp`).

> [!NOTE]
> **macOS Gatekeeper ("ShipApp is damaged and can't be opened")**: Releases built without Apple Developer ID notarization are ad-hoc signed. If macOS displays this warning after downloading, clear the quarantine attribute once in Terminal:
> ```bash
> xattr -cr /Applications/ShipApp.app
> xattr -cr /path/to/shipapp-mcp
> ```

### Option B: Build from Source
Requirements: Rust toolchain (edition 2024, tested with `rustc 1.100`).
- **Linux (Ubuntu/Debian)**:
  ```bash
  sudo apt-get install -y pkg-config libxkbcommon-dev libxkbcommon-x11-dev \
    libwayland-dev libvulkan-dev libxcb-xkb-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxcb-render0-dev libxcb-randr0-dev \
    libxcb-present-dev libxcb-shm0-dev libfontconfig1-dev libfreetype-dev
  ```
- **macOS**: `xcode-select --install`
- **Windows**: Visual Studio C++ Build Tools (*Desktop development with C++*).

```bash
# Launch the GPUI desktop studio
cargo run

# Build optimized release binaries (studio + MCP server)
cargo build --release -p shipapp-app -p shipapp-mcp
```

### First Launch & Project Files
1. **Switch Studio UI language** (20 languages, **English** default): click the language badge (`EN`) in the top-right header bar to open the 3-column language popover. Your choice persists automatically across restarts.
2. **Toggle Dark / Light theme**: click the sun/moon icon in the top-right header bar.
3. **Create, open, or save a `.shipapp.json` project**:
   - Use the **New / Open / Save** icons in the header bar or press `Cmd/Ctrl+O` (Open), `Cmd/Ctrl+S` (Save), and `Cmd/Ctrl+Shift+S` (Save As).
   - You can also launch a localized starter project directly from the CLI:
     ```bash
     shipapp init-demo ./my-app.shipapp.json --locale en-US
     ```

---

## 2. Workspace Overview & Keyboard Shortcuts

<p align="center">
  <img src="images/en/studio-screenshots.png" alt="ShipApp Studio Workspace Overview" width="100%" />
</p>

The ShipApp workspace is organized into five clear regions:
1. **Top Header Bar**: App title, **Undo / Redo** buttons, primary tabs (**Screenshots**, **Feature**, **Icon**, **Export**, **AI Studio**), active **Content Locale** popover (`en-US`), **New / Open / Save** buttons, **UI Language** selector (`EN`), **Theme** toggle, and quick **Export** button.
2. **Left Rail**: Switches between `Slides (1–10)` (add, duplicate, drag-and-drop reorder, delete) and `Presets (100+)` quick palette.
3. **Center Stage**: Live canvas with mode switcher (`Editor | App Store | Play | 100+ Presets`), device target chips (`6.3"`, `6.9"`, `iPad`, `Play`, `Tab`), and a floating bottom HUD for slide navigation, **Zoom (`Fit / +/-`)**, drag-handle toggle, and **Pick Image…**.
4. **Right Inspector**: Context-sensitive controls organized into tabs (`Content | Design | Layers | Device` on Screenshots; `Content | Design` on Feature Graphic).
5. **Bottom Status Bar**: Displays current project file and unsaved dot, active locale, selected slide, target dimensions, undo depth, and live compliance summary (`Pass / Warn / Error`).

### Keyboard Shortcuts

| Action | macOS | Windows / Linux |
| :--- | :--- | :--- |
| Undo / Redo | `Cmd+Z` / `Cmd+Shift+Z` (`Cmd+Y`) | `Ctrl+Z` / `Ctrl+Shift+Z` (`Ctrl+Y`) |
| Save / Save As | `Cmd+S` / `Cmd+Shift+S` | `Ctrl+S` / `Ctrl+Shift+S` |
| Open Project | `Cmd+O` | `Ctrl+O` |
| Export Asset Pack | `Cmd+E` | `Ctrl+E` |
| Add / Duplicate Slide | `Cmd+N` / `Cmd+D` | `Ctrl+N` / `Ctrl+D` |
| Switch Studio Tabs (1–5) | `Cmd+1` .. `Cmd+5` | `Ctrl+1` .. `Ctrl+5` |
| Zoom In / Out / Reset | `Cmd+=` / `Cmd+-` / `Cmd+0` | `Ctrl+=` / `Ctrl+-` / `Ctrl+0` |

*(Text typing is automatically coalesced inside Undo/Redo so pressing `Cmd/Ctrl+Z` reverts logical edits smoothly.)*

---

## 3. Designing App Store & Google Play Screenshots

1. **Manage slides (1–10)**
   - Click **+ Add slide** (or press `Cmd/Ctrl+N`) to create a slide.
   - Drag any slide card in the left rail to reorder it; use the card buttons to duplicate or delete.
   - Apple App Store accepts **1–10** screenshots per display size; Google Play recommends **2–8** screenshots per device type.
2. **Import app screenshots**
   - Drag and drop a **PNG / JPG / WebP** screenshot directly onto the center canvas, or click **Pick Image…** in the bottom HUD.
   - In the right **`Content`** tab, use **Base screenshot** for the shared default image, or **Locale override** to supply a separate localized app screenshot for the active language.
3. **Edit localized copy & typography**
   - Select the active store locale from the header globe dropdown (e.g., `en-US`, `vi`, `ja`).
   - Edit **Badge**, **Headline** (press `Enter` for manual line breaks), and **Subtitle**.
   - Choose **`Auto (Multilingual)`** typography (recommended) so ShipApp automatically selects native system fonts for CJK, Thai, Devanagari, Greek, Cyrillic, Arabic, and Hebrew. Adjust **Headline Size** with the slider.
4. **Customize backgrounds (`Design` tab)**
   - Switch between **Solid**, **Linear Gradient** (with angle slider), and **Mesh Glow** styles using `ColorSelect` pickers.
   - Apply any of the **8 background patterns**: `None`, `Dots`, `Stripes`, `Rings`, `Orbs`, `Wave`, `Split`, and `Glow Grid`.
   - Click **Apply to All** to copy styling across every slide without overwriting localized text.
5. **Choose layout & device frame (`Device` tab)**
   - Pick from **8 layouts**: `Text Top`, `Text Bottom`, `Centered`, `Tilt Left`, `Tilt Right`, `Split Left`, `Split Right`, and `Hero Peek`.
   - Switch device frames (**iPhone Dynamic Island**, **Android Punch-Hole**, **iPad/Tablet**, or **Frameless**) and fine-tune scale, shadow, and X/Y offsets.
   - You can also toggle **drag handles** in the bottom HUD and drag text blocks or device frames directly on the canvas with magnetic center-snap guides.

---

## 4. 100+ Templates, Custom Designs & Drag-and-Drop Overlays

<p align="center">
  <img src="images/en/studio-templates.png" alt="ShipApp 100+ Template Gallery & Custom Designs" width="100%" />
</p>

1. **Browse & filter 100 built-in presets**
   - Click **`100+ Presets`** in the center mode bar (or the **`Presets (100+)`** tab in the left rail).
   - Filter by **10 categories**: `Fintech`, `Social`, `Productivity`, `AI & Tech`, `E-Commerce`, `Health`, `Gaming`, `Education`, `Travel & Food`, and `Minimal & Luxury`.
   - Combine search keywords with **All / Dark / Light** tone pills to narrow down styles rapidly.
2. **Apply or drag templates onto slides**
   - Click **Apply** to style the current slide, or **All** to theme the entire slide deck while keeping your text intact.
   - Drag any template card directly onto a slide card in the left rail or onto the canvas editor.
3. **Create & save custom templates**
   - Enter a name in the preset bar and click **Save Slide Preset** to store your current slide design as a reusable template (persisted in both `.shipapp.json` and `~/.config/shipapp/custom_templates.json`).
   - Click the customize/duplicate icon on any built-in preset to copy it into **Custom** templates for further tweaking.
4. **Drag-and-drop overlay elements (`Layers` tab)**
   - Open the **`Layers`** tab in the right inspector to add or drag any of the **9 overlay elements** directly onto exact canvas coordinates: `BadgePill`, `MetricCard`, `TextCallout`, `Shape`, and `ImageSticker` (PNG/JPG/WebP/SVG).
   - Adjust overlay text, colors, width, opacity, and rotation; drag elements on canvas with magnetic center-snap guides; or click delete to remove.

---

## 5. Storefront Preview — App Store & Google Play

<p align="center">
  <img src="images/en/studio-storefront.png" alt="Simulated App Store & Google Play Storefront Preview" width="100%" />
</p>

1. Click **`App Store`** or **`Play`** in the center mode bar to simulate how your full screenshot carousel appears on a real store listing page.
2. Check visual rhythm across adjacent slides: alternating background colors, headline length balance, and readability at thumbnail scale.
3. Click any screenshot in the simulated storefront gallery to jump straight back to editing that slide.
4. Change the active store locale in the top header dropdown to inspect translated galleries and **RTL** layouts (`ar`, `he`) side by side.

---

## 6. Google Play Feature Graphic Studio (`1024 × 500`)

<p align="center">
  <img src="images/en/studio-feature-graphic.png" alt="Google Play Feature Graphic Studio with Safe-Zone Guide" width="100%" />
</p>

1. Open the **`Feature`** tab (`Cmd/Ctrl+2`).
2. Select one of the **3 banner layouts** (`Text Left • Phone Right`, `Centered Minimal`, `Phone Left • Text Right`).
3. Edit the localized **Badge**, **Headline**, and **Tagline** for the active store locale.
4. Toggle **Show App Icon** and **Show Phone Preview**. By default, the phone preview automatically uses Slide 1; drop or pick a custom screenshot if desired.
5. Switch to the **`Design`** tab to customize colors/patterns, or click **Sync colors from Slide 1** at the bottom to match your screenshots automatically.
6. The dashed **Safe-Zone Guide** helps keep headlines and icons clear of Google Play cropping regions — it is **preview-only** and is **never** baked into exported files.

<p align="center">
  <img src="images/en/output-feature-graphic.png" alt="Exported Google Play Feature Graphic 1024x500" width="80%" />
</p>

---

## 7. App Icon Pack Generator

<p align="center">
  <img src="images/en/studio-icon-pack.png" alt="App Icon Pack Generator and Store Mockups" width="100%" />
</p>

1. Open the **`Icon`** tab (`Cmd/Ctrl+3`).
2. Drop or browse a square source icon (**PNG / JPG / WebP / SVG** via `resvg`), or keep the built-in monogram emblem customized with your **App Name** and colors.
3. Inspect your icon across **5 masks**: `iOS Squircle`, `App Store Raw`, `Google Play`, `Android Round`, and `Adaptive FG` (66% safe zone).
4. Review real-world placement in the **iOS Home Screen** and **Google Play Listing** mockups, plus the **Small-size legibility check** strip (`96px`, `64px`, `48px`, `32px`).
5. Toggle export options on the right:
   - **Flatten alpha for App Store**: exports `icons/app_store/AppStore_1024x1024.png` as opaque 24-bit RGB PNG (prevents App Store Connect rejection).
   - **Export Xcode `AppIcon.appiconset`**: generates 18 sized iOS icons plus `Contents.json`.
   - **Export Android `res/mipmap-*`**: generates `ic_launcher.png`, `ic_launcher_round.png`, and `ic_launcher_foreground.png` across `mdpi` → `xxxhdpi`.
   - Also exports `icons/google_play/PlayStore_512x512.png` (32-bit RGBA PNG, `<= 1024 KB`).

---

## 8. Localization (32 Store Locales), Compliance Checks & Export

<p align="center">
  <img src="images/en/studio-export.png" alt="Export Targets, 32 Store Locales & Compliance Check" width="100%" />
</p>

1. Open the **`Export`** tab (`Cmd/Ctrl+4`).
2. **Choose Export Targets (2026 Specs)**:
   - **Apple App Store Connect**: iPhone `6.3"` (`1206×2622`, required default), `6.9"` (`1320×2868`), `6.5"` (`1284×2778`), iPad `13"` (`2064×2752`), iPad `11"` (`1668×2388`).
   - **Google Play Console**: Phone Portrait (`1080×1920`, required), Phone Landscape (`1920×1080`), Tablet `7"` (`1200×1920`), Tablet `10"` (`1600×2560`).
   - Click **Recommended** to enable the standard 2026 defaults in one click.
3. **Add & manage up to 32 Store Locales**:
   - Click any of the **5 one-click regional packs**: `Global Top 5`, `Americas`, `Southeast Asia`, `Europe`, `East Asia`.
   - Or click individual chips from the **32 popular App Store & Google Play locales** (including `ar` and `he` with automatic **RTL** alignment, plus `zh-Hans`, `zh-Hant`, `ja`, `ko`, `hi`, `th`, `vi`, `ru`, `el`, and European/Americas locales).
   - Each row displays slide headline coverage (e.g., `4/4`) and mapped Apple/Google Fastlane codes.
4. **Review Store Compliance Check**:
   - Inspect the **Launch Readiness** banner (`Pass / Warn / Error`) and filter between `All`, `Issues`, and `Pass`.
   - ShipApp verifies slide counts, required device targets, opaque 24-bit RGB channels (zero alpha rejection), Google Play byte caps, Feature Graphic dimensions, and missing source paths.
   - Click **Re-check** at any time after making edits.
5. **Export Full Asset Pack**:
   - Click **Export Full Asset Pack** (or press `Cmd/Ctrl+E`) and monitor the live progress bar.
   - ShipApp writes both **`Standard`** (`app_store/`, `google_play/`, `icons/`), **`Fastlane`** (`fastlane/screenshots/<apple_locale>/`, `fastlane/metadata/android/<play_locale>/images/` and SEO text files when `store_listings` exist), **`validation_report.json`**, and an optional **`<app>_store_assets.zip`**.
   - Click **Reveal Folder** to inspect the exported files.

<p align="center">
  <img src="images/en/output-screenshots.png" alt="Sample App Store iPhone 6.3 Screenshots Exported by ShipApp" width="100%" />
</p>

---

## 9. AI Studio — ASO/SEO Copy, Translation, Design & AI Backgrounds

<p align="center">
  <img src="images/en/studio-ai.png" alt="ShipApp AI Studio Workspace" width="100%" />
</p>

Open the **`AI Studio`** tab (`Cmd/Ctrl+5`) to connect your preferred AI provider and automate copywriting, localization, design selection, and background artwork. *(For full environment variables and model details, see [AI Integration Reference](AI.md).)*

### Step 1: Configure a Provider (Secure Local Storage)
- **Left panel → AI Provider Settings**: choose `OpenAI`, `Gemini`, `Claude`, `Ollama` (local, no API key required), or `Custom` (any OpenAI-compatible endpoint such as OpenRouter, Groq, or vLLM).
- Enter your **API Key**, **Base URL**, and **Model**.
- For text-only providers (`Claude`, `Ollama`), set **Image Provider Override** to `OpenAI` or `Gemini` if you also want AI image generation.
- Click **Save Settings** — credentials are stored strictly in `~/.config/shipapp/ai_config.json` with **`0600`** permissions on Unix. **API keys are never written into `.shipapp.json`.**
- Click **Test Connection** to confirm the green `READY` badge.

### Step 2: Fill in Your App Brief & Brand Tone
- Describe your app's core features, target audience, and key differentiators in **What does your app do?**.
- Choose a **Brand Tone** chip: `Professional`, `Playful`, `Minimal`, or `Bold`.

### Step 3: Run Any of the 4 AI Workflows
1. **ASO Copywriter**: rewrites badges, headlines, and subtitles for all slides plus the Feature Graphic in the active locale, and saves SEO store listing metadata (`store_listings[locale]`, showing live `Play /30 • Short /80 • iOS KW /100` character limits).
2. **1-Click Translate & SEO Pack**: pick a locale pack (`Project`, `Global Top 5`, `Americas`, `Europe`, `East Asia`, `SEA`, `All 32`), then click:
   - **Translate** to translate existing slides, Feature Graphic, and SEO listings.
   - **Full SEO Pack** (optionally toggle **With AI BG**) to write native SEO copy and culturally tailored per-locale AI backgrounds.
3. **AI Design Director**: picks the strongest match from ShipApp's **100 built-in templates**, generates a cohesive hex palette and per-slide layouts, and applies them in **one undoable step** (`Cmd/Ctrl+Z`).
4. **AI Image Generator**: choose `Slide BG`, `Feature BG`, or `App Icon`, pick **`All Locales`** or **`Only <active_locale>`** (`localized_background_images[locale]`), enter a visual prompt (avoid putting text inside backgrounds), and click **Generate & Apply**. Use **Clear BG** to revert.

All generated SEO metadata, design rationales, and translation summaries appear immediately in the **AI Output Preview** panel.

### Router & Accounts (Free-Tier Presets & Proxy Pool)
- Open **`AI Studio → Router & Accounts`** to add multiple free-tier or local accounts (`Gemini`, `Groq`, `OpenRouter`, `Cerebras`, `GitHub Models`, `Mistral`, `Ollama`) in one click.
- Group accounts into virtual **Combo Models** (default: `shipapp-free-auto`) using `free_first_round_robin`, `round_robin`, `priority_failover`, or `least_used` so `429`/quota errors automatically fail over inside the same request.
- Assign a dedicated HTTP/HTTPS proxy per account or populate the **Global Proxy Pool** with rotation enabled; dead proxies enter a 120s auto-cooldown. Click **Test Proxies** (or run `shipapp ai proxy-test`) to verify connectivity with masked credentials.

### Quotas (Limits, Budgets & CSV Export)
- Open **`AI Studio → Quotas`** to monitor and enforce per-account **RPM**, **RPD**, monthly requests, **TPM**, **TPD**, monthly tokens, USD budgets, and **`$/Img`** image pricing (persisted locally in `ai_quota_usage.json`, mode `0600`).
- Toggle **Enforce & Auto-Failover** per account, inspect UTC reset timers and upstream rate-limit headers, reset daily/monthly/cooldown counters, or click **Export CSV** (or run `shipapp ai quota-export --out ./quotas.csv`).

### Local API Gateway (OpenAI + Anthropic & Live Request Log)
- Open **`AI Studio → Local API`** to start the built-in server on `127.0.0.1` or `0.0.0.0` (LAN) with optional CORS and Bearer / `x-api-key` auth. When enabled, ShipApp automatically restarts the gateway on launch.
- Connect external tools using either **OpenAI** (`POST /v1/chat/completions`, SSE streaming, `GET /v1/models/<id>`, `POST /v1/images/generations`) or **Anthropic Messages** (`POST /v1/messages`, JSON/SSE, e.g., Claude Code with `ANTHROPIC_BASE_URL`).
- Use the 1-click **Copy** buttons for Local URL, LAN URL, and ready-to-run `curl` snippets, and monitor or clear recent traffic in the **Live Request & Failover Log** (`GET /v1/router/logs`, `POST /v1/router/logs/clear`).

---

## 10. Headless CLI & CI/CD Automation

Use the `shipapp` CLI directly in scripts or CI/CD pipelines:

```bash
# 1. Create a localized demo project
shipapp init-demo ./demo.shipapp.json --locale en-US

# 2. Validate against 2026 App Store & Google Play rules (supports all 20 UI lang codes)
shipapp validate ./demo.shipapp.json --lang en

# 3. Export Standard + Fastlane layouts + ZIP archive
shipapp export ./demo.shipapp.json --out ./dist/store_assets --layout both --format png --zip

# 4. Inspect redacted AI configuration status (no secrets printed)
shipapp ai status

# 5. Generate ASO copy & SEO metadata for one locale and save back to project
shipapp ai aso ./demo.shipapp.json \
  --description "Smart habit tracker with daily streaks" \
  --locale en-US --tone Professional --apply

# 6. Batch-translate slides, Feature Graphic & SEO listings
shipapp ai translate ./demo.shipapp.json \
  --locales global_top5 --source en-US --apply

# 7. Generate native localized SEO pack + optional per-locale AI background images
shipapp ai seo-pack ./demo.shipapp.json \
  --description "Smart habit tracker with daily streaks" \
  --locales en-US,vi,ja --with-images --apply

# 8. End-to-end automated pipeline (dry-run by default; add --live after reviewing!)
shipapp ai publish ./demo.shipapp.json \
  --description "Smart habit tracker with daily streaks" \
  --locales en-US,vi --platform both \
  --version-id <APPLE_VERSION_ID> --with-images
```

Fastlane directories generated automatically with `--layout both` (or `fastlane`):
- **iOS (`deliver`)**: set `screenshots_path` to `<out>/fastlane/screenshots`.
- **Android (`supply`)**: set `metadata_path` to `<out>/fastlane/metadata/android`.

---

## 11. MCP Configuration Tab (`Cmd/Ctrl+6`), Encrypted Vault & Auto-Publishing

ShipApp includes a dedicated **`MCP`** Studio tab (**`Cmd/Ctrl+6`**) plus a pure-Rust headless **Model Context Protocol (MCP)** stdio server (`shipapp-mcp` or `shipapp mcp`) with **51 tools**, **4 resources**, and **4 prompts** connecting AI assistants (Antigravity, Cursor, Claude Desktop, Claude Code, VS Code) directly to **Google Play Console** and **Apple App Store Connect**.

### Configuring & Syncing Stores Safely Inside ShipApp Studio
1. Open the **`MCP`** tab (**`Cmd/Ctrl+6`**).
2. **`Sync & Update Stores` sub-tab**: edit localized titles, subtitles, short/full descriptions, keywords, promotional text, and What's New with live character counters (`X/30`, `X/80`, `X/100`, `X/170`, `X/4000`), use **Play → Apple** / **Apple → Play** mirroring or **Pull from Store(s)**, select platforms & content toggles (metadata, screenshots, Feature Graphic, icon), click **Fetch Versions** to pick an Apple version (or leave blank to auto-resolve the editable version), then run **Dry-Run Preview** before **Sync Live to Store(s)**.
3. **`Credentials & Clients` sub-tab**: manage **Encrypted Credential Vault (`AES-256-GCM`)** (`~/.config/shipapp/mcp_vault.enc`, `PBKDF2-HMAC-SHA256` 210k rounds, atomic `0600` write), configure Google Play & Apple keys (or **Import into Vault**), click **Lock & Wipe RAM** anytime, inspect redacted diagnostics, and copy 1-click secret-free client configs for `Antigravity`, `Cursor`, `Claude Desktop`, `Claude Code`, or `VS Code`.
4. **Standalone File Encryptor (`.shipapp.enc`)**: pick any `.json` or `.p8` key file in the left sidebar card to encrypt it with `AES-256-GCM` or decrypt it back to `0600`. `shipapp-mcp` decrypts `.shipapp.enc` files directly in memory when `SHIPAPP_VAULT_PASSPHRASE` is set.

### Quick Verification, Encryption & Dual-Store CLI Sync
```bash
# Safely validate Google Play, App Store Connect, and Vault status (zero secrets printed)
shipapp mcp check-auth
# or: shipapp-mcp --check-auth

# Encrypt / decrypt standalone credential files (reads SHIPAPP_VAULT_PASSPHRASE)
shipapp mcp encrypt-file ./play-service-account.json
shipapp mcp decrypt-file ./play-service-account.json.shipapp.enc --out ./play-sa.json

# Dry-run sync of metadata + images to BOTH Apple App Store & Google Play (auto-resolves Apple version_id)
shipapp mcp sync-stores ./my-app.shipapp.json --platform both
# Add --live (and optionally --commit-play) for live uploads

# Print a secret-free client config snippet
shipapp mcp client-config --client antigravity --vault-mode

# Start MCP stdio server
shipapp-mcp
# or: shipapp mcp
```

### Safe Publishing Workflow
1. Unlock your encrypted vault via `SHIPAPP_VAULT_PASSPHRASE` (or configure `GOOGLE_PLAY_SERVICE_ACCOUNT_PATH` and Apple `.p8` env vars).
2. Add `shipapp-mcp` to your MCP client config (see exact JSON snippets in [MCP Server Reference](MCP.md)).
3. Always run **dry-run first** (`dry_run=true`, default): review generated titles, keywords, descriptions, image dimensions, and planned API calls.
4. Run live upload only when ready (`dry_run=false` or CLI `--live`). Google Play edits stay uncommitted by default (`commit_google_play=false` / omit `--commit-play`), and Apple App Review submissions remain draft (`confirm_submit=false`) until you explicitly confirm.

---

## 12. Multi-Project Workspace (`Cmd/Ctrl+7`), Per-App Versions & Copyable Errors

1. **Projects Tab (`Cmd/Ctrl+7`)**: create managed projects under `~/.config/shipapp/projects/` (tracked in `~/.config/shipapp/projects_workspace.json`), search, pin, duplicate, or safely remove projects from the workspace without deleting files on disk.
2. **Header Quick Switcher & Status Bar Pill**: click the project title popover in the top header to switch versions or jump between up to 8 recent/pinned projects; click the **`v{version} (b{build})`** pill in the bottom status bar to open the **`Projects`** tab directly.
3. **Per-App Release Versions**: create/clone isolated release snapshots (`v1.0.0`, `v1.1.0`, `v2.0.0`), track build numbers, statuses (`draft`, `in_review`, `released`, `archived`), release notes, Google Play tracks, and linked Apple `version_id`. `shipapp_sync_app_store_assets` and `shipapp_sync_both_stores` automatically use the active version's linked `apple_version_id` when no override is passed.
4. **CLI & MCP Support**:
   ```bash
   shipapp projects list
   shipapp projects create --name "FitPulse" --bundle-id com.example.fitpulse --version 1.0.0 --build 1
   shipapp projects versions ./fitpulse.shipapp.json
   shipapp projects new-version ./fitpulse.shipapp.json --notes "AI coaching release"
   shipapp projects switch-version ./fitpulse.shipapp.json --version 1.0.0
   shipapp projects set-status ./fitpulse.shipapp.json --version 1.1.0 --status in_review --apple-version-id ver-123 --play-track beta
   ```
5. **1-Click Copy Error**: every error toast, error banner (`Projects`, `AI Studio`, `AI Gateway`, `MCP`, `Export`), inline credential error, validation Warning/Error issue (plus bulk **Copy Issues**), and AI Router error log row includes a **Copy Error** button that copies the full untruncated message to your clipboard.

---

### Related Documentation
- **[README](../README.md)** — Project overview, 2026 store specs table, and CI/CD badges.
- **[AI Integration Reference](AI.md)** — All 5 AI providers, environment variables, `ai_config.json` (`0600`), and CLI flags.
- **[MCP Server Reference](MCP.md)** — Credential setup, IDE/agent configs, and full 51-tool reference.

<p align="center">
  <img src="assets/icon/shipapp-icon-256.png" alt="ShipApp Logo" width="108" />
</p>

# ShipApp — App Store & Google Play Studio on GPUI

[![CI](https://github.com/haubn/shipapp/actions/workflows/ci.yml/badge.svg)](https://github.com/haubn/shipapp/actions/workflows/ci.yml)

**English** · [简体中文](docs/i18n/README.zh-Hans.md) · [繁體中文](docs/i18n/README.zh-Hant.md) · [日本語](docs/i18n/README.ja.md) · [한국어](docs/i18n/README.ko.md) · [Español](docs/i18n/README.es.md) · [Português](docs/i18n/README.pt.md) · [Français](docs/i18n/README.fr.md) · [Deutsch](docs/i18n/README.de.md) · [Italiano](docs/i18n/README.it.md) · [Русский](docs/i18n/README.ru.md) · [العربية](docs/i18n/README.ar.md) · [हिन्दी](docs/i18n/README.hi.md) · [Tiếng Việt](docs/i18n/README.vi.md) · [Bahasa Indonesia](docs/i18n/README.id.md) · [ภาษาไทย](docs/i18n/README.th.md) · [Türkçe](docs/i18n/README.tr.md) · [Nederlands](docs/i18n/README.nl.md) · [Polski](docs/i18n/README.pl.md) · [Bahasa Melayu](docs/i18n/README.ms.md)

📖 **[User Guide — Illustrated Step-by-Step Documentation](docs/USER_GUIDE.md)**

**ShipApp** is a cross-platform Rust desktop studio built with **GPUI 0.3 / GPUI Kit 1.2** (plus a headless CLI and **MCP server**) that generates, validates, and publishes complete asset packs for **Apple App Store Connect** and **Google Play Console** (2026 dimensions).

<p align="center">
  <img src="docs/images/en/studio-screenshots.png" alt="ShipApp — Screenshot Studio on GPUI" width="100%" />
</p>

## Studio Interface

| 100+ Template Gallery & Custom Designs (Drag & Drop) | Storefront Preview (App Store / Google Play) |
| :---: | :---: |
| ![100+ Template Gallery](docs/images/en/studio-templates.png) | ![Storefront Preview](docs/images/en/studio-storefront.png) |

| Feature Graphic Studio (`1024 × 500`) | App Icon Pack & Real Mockups |
| :---: | :---: |
| ![Feature Graphic Studio](docs/images/en/studio-feature-graphic.png) | ![App Icon Pack](docs/images/en/studio-icon-pack.png) |

### Export, Launch Readiness & 32 Store Locales
<p align="center">
  <img src="docs/images/en/studio-export.png" alt="Export, Launch Readiness & 32 Store Locales" width="100%" />
</p>

## Sample Assets Exported Directly from ShipApp

### App Store Screenshots — iPhone 6.3" (`1206 × 2622 px`)
<p align="center">
  <img src="docs/images/en/output-screenshots.png" alt="Sample App Store iPhone 6.3 screenshots exported by ShipApp" width="100%" />
</p>

### Google Play Feature Graphic (`1024 × 500 px`, safe-zone guides auto-hidden)
<p align="center">
  <img src="docs/images/en/output-feature-graphic.png" alt="Google Play Feature Graphic 1024x500 exported by ShipApp" width="80%" />
</p>

## Key Features

1. **Screenshot Studio, 100+ Templates & Drag-and-Drop Canvas**
   - Manage 1–10 slides: add, duplicate, **drag-and-drop reorder**, and delete; left sidebar switches between `Slides | Presets (100+)`.
   - Center mode bar switches between `Editor | App Store | Play | 100+ Presets` with floating zoom HUD (`Fit / +/-`) and drag-frame toggle.
   - **100 built-in templates** across **10 categories** (`Fintech`, `Social`, `Productivity`, `AI & Tech`, `E-Commerce`, `Health`, `Gaming`, `Education`, `Travel & Food`, `Minimal & Luxury`) with search, dark/light filters, and **8 background patterns** (`None`, `Dots`, `Stripes`, `Rings`, `Orbs`, `Wave`, `Split`, `Glow Grid`).
   - **Custom Templates**: save any slide as a reusable template or duplicate any preset (persisted in `.shipapp.json` and `~/.config/shipapp/custom_templates.json`).
   - **Canva-style Drag & Drop**: drag templates onto the canvas or slide cards; drag **9 overlay elements** (`BadgePill`, `MetricCard`, `TextCallout`, `Shape`, `ImageSticker`) from the **`Layers`** tab directly to exact coordinates; move text blocks, device frames, and overlays with **magnetic center-snap guides** and quick delete.
   - **8 schematic layouts** (`Text Top`, `Text Bottom`, `Centered`, `Tilt Left`, `Tilt Right`, `Split Left`, `Split Right`, `Hero Peek`) with iPhone Dynamic Island, Android punch-hole, iPad/Tablet, and **Frameless** modes.
   - Solid, Linear Gradient, and Mesh Glow backgrounds with `ColorSelect` and drag-and-drop **PNG / JPG / WebP** image import.
2. **Google Play Feature Graphic Studio (`1024 × 500`)**
   - 3 visual banner layout cards, one-click color sync from Slide 1, multiline `Textarea`, `ColorSelect`, and direct drag-and-drop screenshot import.
   - Safe-Zone Guides are **preview-only** and automatically hidden during export.
3. **App Icon Pack Generator**
   - Drag-and-drop or browse PNG / JPG / WebP / **SVG** (`resvg`) source artwork.
   - Instant preview across 5 masks (`iOS Squircle`, `App Store Raw`, `Google Play`, `Android Round`, `Adaptive FG`), **iOS Home Screen & Google Play Store mockups**, and small-size legibility strip.
   - Exports:
     - `icons/app_store/AppStore_1024x1024.png` (24-bit RGB PNG, no alpha)
     - `icons/google_play/PlayStore_512x512.png` (32-bit RGBA PNG, `<= 1024 KB`)
     - `icons/ios/AppIcon.appiconset/` with Xcode `Contents.json` (18 sizes)
     - `icons/android/res/mipmap-{mdpi,hdpi,xhdpi,xxhdpi,xxxhdpi}/` (`ic_launcher.png`, `ic_launcher_round.png`, `ic_launcher_foreground.png`)
4. **Multilingual: 32 Popular Store Locales & Multi-Script / RTL Rendering**
   - Supports **32 popular App Store Connect & Google Play Console locales** (`en-US` default, `en-GB`, `en-AU`, `zh-Hans`, `zh-Hant`, `ja`, `ko`, `es-ES`, `es-MX`, `pt-BR`, `pt-PT`, `fr-FR`, `fr-CA`, `de-DE`, `it`, `ru`, `ar`, `he`, `hi`, `vi`, `id`, `th`, `ms`, `tr`, `nl-NL`, `pl`, `uk`, `sv`, `da`, `el`, `cs`, `ro`) plus custom BCP-47 tags.
   - **5 one-click regional packs**: `Global Top 5`, `Americas`, `Southeast Asia`, `Europe`, `East Asia`.
   - Starter copy per locale, **Fastlane iOS/Play code mapping**, slide coverage matrix, and per-locale screenshot overrides.
   - Automatic system font selection for **CJK**, **Thai**, **Devanagari**, **Greek**, **Cyrillic**, **Vietnamese**, plus automatic **RTL** alignment for **Arabic** (`ar`) and **Hebrew** (`he`).
5. **Automated Compliance Validator & Launch Readiness**
   - Launch Readiness banner with `All / Error / Warn / Pass` filters and post-export binary header checks (dimensions, RGB8/RGBA8 alpha channels, byte caps, source image paths).
   - Writes `validation_report.json` alongside exported assets.
6. **Standard / Fastlane (`deliver` & `supply`) / Both + ZIP Export**
   - Real-time export progress bar inside the Export tab.
   - Standard: `app_store/<locale>/<target>/01_slide.png`, `google_play/<locale>/...`, `icons/...`
   - Fastlane: `fastlane/screenshots/<apple_locale>/APP_IPHONE_63_01.png` and `fastlane/metadata/android/<play_locale>/images/{phoneScreenshots,featureGraphic,icon}.png`
   - Optional `<app>_store_assets.zip` archive.
7. **Desktop Studio UX: 20 UI Languages (English Default), Undo/Redo, Shortcuts, Status Bar & Themes**
   - **20 Studio UI languages** (default **English**) via a 3-column header popover with live placeholder updates and persistence: `English`, `简体中文`, `繁體中文`, `日本語`, `한국어`, `Español`, `Português`, `Français`, `Deutsch`, `Italiano`, `Русский`, `العربية`, `हिन्दी`, `Tiếng Việt`, `Bahasa Indonesia`, `ภาษาไทย`, `Türkçe`, `Nederlands`, `Polski`, `Bahasa Melayu`.
   - Bounded **Undo / Redo** with typing coalescing (`Ctrl/Cmd+Z`, `Ctrl/Cmd+Shift+Z` / `Ctrl/Cmd+Y`).
   - Shortcuts: `Cmd/Ctrl+S` (Save), `Cmd/Ctrl+Shift+S` (Save As), `Cmd/Ctrl+O` (Open), `Cmd/Ctrl+E` (Export), `Cmd/Ctrl+N` (New slide), `Cmd/Ctrl+D` (Duplicate slide), `Cmd/Ctrl+1..7` (Tabs), `Cmd/Ctrl+=/- /0` (Zoom).
   - Bottom Status Bar showing project file / dirty state, clickable active version pill (`v{version} (b{build})`), locale, target spec, undo depth, and compliance badge.
   - Instant **Dark / Light theme** switcher and **1-click Copy Error** button on all error toasts, banners, inline credential errors, validation issues (`Copy Issues`), and AI router error logs.
8. **MCP Server, Studio Config Tab (`Cmd/Ctrl+6`) & AES-256-GCM Vault (`shipapp-mcp`)**
   - Dedicated **`MCP`** Studio tab (**`Cmd/Ctrl+6`**) with **`Sync & Update Stores`** (localized listing editor for titles, descriptions, keywords & What's New with `Play ↔ Apple` mirroring, live pull, Apple version picker, and dry-run/live dual-store sync) plus **`Credentials & Clients`** with an **`AES-256-GCM` + `PBKDF2-HMAC-SHA256` (210k)** encrypted vault (`mcp_vault.enc`, atomic `0600` writes), standalone **`.shipapp.enc`** key file encryptor/decryptor (`shipapp mcp encrypt-file` / `decrypt-file`), **Lock & Wipe RAM**, live redacted diagnostics, and **1-click secret-free client config copy** (Antigravity, Cursor, Claude Desktop, Claude Code, VS Code).
   - Pure-Rust headless **Model Context Protocol (MCP)** stdio server (`rustls`, `ring` RS256, `p256` ES256 — zero OpenSSL or GUI dependencies) packaged as both `shipapp-mcp` and `shipapp mcp`.
   - Exposes **51 tools**, **4 resources**, and **4 prompts** covering Google Play Android Publisher API v3 (edits, listings, screenshots/icons/Feature Graphic uploads, tracks, AAB bundles, reviews), Apple App Store Connect API v1 (apps, versions, localizations, 3-step screenshot uploads with MD5 verification, builds, TestFlight beta groups, reviews, review submissions), ShipApp validation/export/sync/workspace bridges (`shipapp_sync_both_stores`, `shipapp_list_projects`, `shipapp_manage_versions`), and **12 AI Assistant tools** (including `ai_generate_localized_store_pack`, `ai_autopublish_to_stores`, `ai_router_status`, `ai_quota_status`, and `ai_quota_reset`).
   - Safe defaults: uncommitted edits (`commit=false` / `commit_google_play=false`), dry-run asset sync & AI autopublish (`dry_run=true`), draft App Review submissions (`confirm_submit=false`), zero secret logging, and zero Bearer-token forwarding to pre-signed Apple upload URLs. See **[docs/MCP.md](docs/MCP.md)** for full setup and client configs.
9. **Multi-Provider AI Studio, Smart Router, Quotas & Local Gateway (`shipapp-ai`)**
   - Connect **OpenAI**, **Google Gemini**, **Anthropic Claude**, **Ollama** (local), or any **OpenAI-compatible** endpoint via the **`AI Studio`** tab (`Cmd/Ctrl+5`), `~/.config/shipapp/ai_config.json` (`0600`), or environment variables (`SHIPAPP_AI_*`, `OPENAI_API_KEY`, `GEMINI_API_KEY`, `ANTHROPIC_API_KEY`, `OLLAMA_HOST`).
   - **Multi-Account Free-First Router & Anti-Ban Proxy Pool**: 1-click free-tier presets (`Gemini`, `Groq`, `OpenRouter`, `Cerebras`, `GitHub Models`, `Mistral`, `Ollama`), virtual **Combo Models** with automatic 429/quota failover, per-account or rotating HTTP/HTTPS proxy pool with 120s auto-cooldown and **Test Proxies** (`shipapp ai proxy-test`), and `role: "developer"` normalization.
   - **Per-API Quota Manager & CSV Export**: tracks RPM, RPD, monthly requests, TPM, TPD, monthly tokens, USD budgets & `$/Img` pricing in a local `0600` ledger (`ai_quota_usage.json`) with **Export CSV** (`shipapp ai quota-export`).
   - **Local / LAN OpenAI & Anthropic Gateway**: built-in HTTP server (auto-starts when enabled) exposing `/v1/chat/completions` (SSE), `/v1/messages` (Anthropic JSON/SSE), `/v1/models/<id>`, `/v1/images/generations`, `/v1/router/quotas`, and `/v1/router/logs` with 1-click copy snippets and live request/failover logs.
   - Built-in workflows: **ASO/SEO Copywriter**, **1-Click Translate & Full SEO Pack** (32 locales + per-locale AI backgrounds), **Design & Layout Director** (100 presets, undoable), **AI Image Generation**, **automated Google Play & App Store Connect publishing**, **review reply drafting**, and **metadata optimization**. See **[docs/AI.md](docs/AI.md)**.
10. **Multi-Project Workspace & Per-App Version Management (`Projects`, `Cmd/Ctrl+7`)**
    - Manage multiple apps side-by-side inside the **`Projects`** Studio tab (**`Cmd/Ctrl+7`**) backed by `~/.config/shipapp/projects_workspace.json` and managed project folders under `~/.config/shipapp/projects/`: search, pin, duplicate, safely remove from workspace (preserving files on disk), and switch immediately via the **header project/version popover** or clickable **status bar version pill**.
    - Track isolated per-app release snapshots (`v1.0.0`, `v1.1.0`, `v2.0.0`, etc.) with build numbers, release statuses (`draft`, `in_review`, `released`, `archived`), release notes, Google Play track labels, and linked Apple `version_id` (used automatically by `shipapp_sync_app_store_assets` and `shipapp_sync_both_stores`).
    - Headless CLI (`shipapp projects list|create|versions|new-version|switch-version|set-status`) and MCP tools (`shipapp_list_projects`, `shipapp_manage_versions`). Legacy `.shipapp.json` files without version history upgrade seamlessly in memory to `v1.0.0` (build `1`).

## 2026 Store Asset Specifications

| Platform | Target | Dimensions | Export Format |
| :--- | :--- | :--- | :--- |
| Apple App Store | iPhone 6.3" Dynamic Island *(required)* | `1206 × 2622` | 24-bit RGB PNG / JPEG (no alpha) |
| Apple App Store | iPhone 6.9" Pro Max | `1320 × 2868` | 24-bit RGB PNG / JPEG (no alpha) |
| Apple App Store | iPhone 6.5" Face ID | `1284 × 2778` | 24-bit RGB PNG / JPEG (no alpha) |
| Apple App Store | iPad 13" Pro/Air | `2064 × 2752` | 24-bit RGB PNG / JPEG (no alpha) |
| Apple App Store | iPad 11" | `1668 × 2388` | 24-bit RGB PNG / JPEG (no alpha) |
| Google Play | Phone Portrait *(required 2–8 images)* | `1080 × 1920` | 24-bit RGB PNG / JPEG (`<= 8 MB`) |
| Google Play | Phone Landscape | `1920 × 1080` | 24-bit RGB PNG / JPEG (`<= 8 MB`) |
| Google Play | Tablet 7" / 10" | `1200 × 1920` / `1600 × 2560` | 24-bit RGB PNG / JPEG (`<= 8 MB`) |
| Google Play | Feature Graphic | `1024 × 500` | 24-bit RGB PNG / JPEG (no alpha) |
| Store Icons | App Store / Google Play | `1024 × 1024` / `512 × 512` | RGB8 (no alpha) / RGBA8 (`<= 1024 KB`) |

## System Requirements

- **Rust** toolchain (edition 2024, tested with `rustc 1.100`).
- **Linux (Ubuntu/Debian)**:
  ```bash
  sudo apt-get install -y pkg-config libxkbcommon-dev libxkbcommon-x11-dev \
    libwayland-dev libvulkan-dev libxcb-xkb-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxcb-render0-dev libxcb-randr0-dev \
    libxcb-present-dev libxcb-shm0-dev libfontconfig1-dev libfreetype-dev
  ```
- **macOS**: Xcode Command Line Tools (`xcode-select --install`).
- **Windows**: Visual Studio C++ Build Tools (Desktop development with C++).

## Usage

### Launch the GPUI Desktop Studio
```bash
cargo run
```

### Headless CLI for CI/CD
```bash
# Generate a demo project (English en-US default, with VI sample translation)
cargo run -- init-demo ./demo.shipapp.json

# Validate against 2026 App Store & Google Play rules (supports all 20 UI language codes)
cargo run -- validate ./demo.shipapp.json --lang en

# Export full asset pack (Standard + Fastlane + ZIP)
cargo run -- export ./demo.shipapp.json --out ./dist/store_assets --layout both --format png --zip
```

Fastlane integration:
- **iOS (`deliver`)**: set `screenshots_path` to `<out>/fastlane/screenshots`.
- **Android (`supply`)**: set `metadata_path` to `<out>/fastlane/metadata/android`.

### MCP Server Quickstart (`shipapp-mcp`)
```bash
# Build headless MCP binary (no GUI dependencies)
cargo build -p shipapp-mcp --release

# Validate Google Play & App Store Connect credentials safely (no secrets printed)
./target/release/shipapp-mcp --check-auth

# Run stdio MCP server (standalone or via main binary)
./target/release/shipapp-mcp
# or: cargo run -- mcp
```

Full setup instructions, environment variables, Antigravity/Claude/Cursor/VS Code configs, and the 51-tool reference live in **[docs/MCP.md](docs/MCP.md)**.

### AI CLI Quickstart (`shipapp ai`)
```bash
# Inspect safe redacted AI configuration status
shipapp ai status

# Generate ASO screenshot, Feature Graphic, and SEO listing copy
shipapp ai aso ./demo.shipapp.json --description "Smart habit tracker" --locale en-US --tone Professional --apply

# Batch-translate into regional packs or CSV locales
shipapp ai translate ./demo.shipapp.json --locales global_top5 --source en-US --apply

# Generate localized SEO listings + optional per-locale AI backgrounds
shipapp ai seo-pack ./demo.shipapp.json --description "Smart habit tracker" --locales en-US,vi,ja --with-images --apply

# End-to-end auto-publish (dry-run by default; add --live after reviewing)
shipapp ai publish ./demo.shipapp.json --description "Smart habit tracker" --locales en-US,vi --platform both --version-id <APPLE_VERSION_ID> --with-images

# Recommend template, palette & layouts from 100 built-in presets
shipapp ai design ./demo.shipapp.json --description "Minimalist habit tracker" --dark --apply

# Generate a PNG background or app icon (slide-bg, feature-bg, icon)
shipapp ai image --target slide-bg --prompt "Clean deep indigo abstract gradient mesh, no text" --out ./assets/bg.png
```

See **[docs/AI.md](docs/AI.md)** for all 5 providers (`OpenAI`, `Gemini`, `Claude`, `Ollama`, `OpenAI-compatible`), environment variables, and `ai_config.json` (`0600`) setup.

## Testing

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## GitHub Actions (CI & Release)

Two automated workflows build **macOS (ARM64 & Intel)**, **Windows (x64 & ARM64)**, and **Linux (x64)** across **5 parallel runners**:

- **[.github/workflows/ci.yml](.github/workflows/ci.yml)**: Runs on pushes to `main`, Pull Requests (ignoring `docs/**` and `*.md`), and `workflow_dispatch`.
  - `lint-and-test`: runs `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -p shipapp-core --release --locked`, `cargo test -p shipapp-ai --locked`, `cargo test -p shipapp-mcp --release --locked`, and `cargo test -p shipapp-app --locked`.
  - `build`: compiles binaries for both `shipapp` and `shipapp-mcp` in parallel across **4 runners** — `macOS ARM64` and `macOS Intel` (each on `macos-15-intel` with `lipo -archs`), `windows-latest`, and `ubuntu-latest` — runs CLI + `--check-auth` smoke tests, and uploads archives with `.sha256` checksums. Uses `opt-level=1` in CI for fast feedback (`release.yml` uses full `opt-level=3`).
  - Supports `workflow_dispatch` input `macos_runner` (`macos-15-intel`, `macos-26-intel`, `macos-15`, `macos-26`, `macos-latest`, `self-hosted`).
- **[.github/workflows/release.yml](.github/workflows/release.yml)**: Runs on `v*` tags (or `workflow_dispatch`), packages `shipapp` + `shipapp-mcp` archives with `SHA256SUMS.txt`, and publishes a **GitHub Release**:
  ```bash
  git tag v0.1.0
  git push origin v0.1.0
  ```
- **[scripts/package-macos.sh](scripts/package-macos.sh)**: Builds and validates `ShipApp.app/Contents/Info.plist`, strips host extended attributes, signs inside-out (`codesign` for `shipapp-mcp`, `ShipApp.app/Contents/MacOS/shipapp`, and `ShipApp.app`), and archives with `COPYFILE_DISABLE=1` (rejecting any `._*` AppleDouble entries).
  - Uses **Apple Developer ID + Hardened Runtime** (and optional `notarytool` notarization + stapling) when `APPLE_CERTIFICATE_P12_BASE64`, `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY`, plus either App Store Connect API key (`APPLE_NOTARY_KEY_BASE64`, `APPLE_NOTARY_KEY_ID`, `APPLE_NOTARY_ISSUER_ID`) or Apple ID (`APPLE_ID`, `APPLE_TEAM_ID`, `APPLE_APP_SPECIFIC_PASSWORD`) secrets are set in `release.yml`.
  - Falls back to ad-hoc signing otherwise (if macOS Gatekeeper flags a downloaded ad-hoc build as damaged, run `xattr -dr com.apple.quarantine /Applications/ShipApp.app`).

## Workspace Architecture

- `crates/shipapp-core`: Project model (`.shipapp.json`), 2026 store specs, 20-language UI i18n (English default), 32 store locales, 100+ templates, CPU renderer (`tiny-skia` + `cosmic-text` + `resvg`), compliance validator, and batch exporter/ZIP.
- `crates/shipapp-ai`: Multi-provider AI client & workflows for OpenAI, Google Gemini, Anthropic Claude, Ollama local, and OpenAI-compatible endpoints (pure-Rust `reqwest` + `rustls`, zero OpenSSL).
- `crates/shipapp-mcp`: Headless MCP stdio server (`shipapp-mcp`) for Google Play Android Publisher API v3, Apple App Store Connect API v1, ShipApp asset sync bridges, and AI Assistant tools (pure-Rust `rustls` + `ring` + `p256`).
- `crates/shipapp-app`: GPUI desktop studio (`gpui-kit`) + CLI (`clap`, including `shipapp mcp` and `shipapp ai`).

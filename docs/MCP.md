# ShipApp MCP Server (`shipapp-mcp`)

`shipapp-mcp` is a headless **Model Context Protocol (MCP)** stdio server written in pure Rust (`rustls` + `ring` + `p256`, zero OpenSSL / zero GUI dependencies). It connects AI assistants and CI agents directly to:

- **Google Play Console** (`androidpublisher.googleapis.com` — Android Publisher API v3)
- **Apple App Store Connect** (`api.appstoreconnect.apple.com` — App Store Connect API v1)
- **ShipApp Studio** (`.shipapp.json` validation, headless rendering/export, and dry-run/live store asset sync)

You can run it either as the standalone binary `shipapp-mcp` (packaged alongside `shipapp` in release archives) or via `shipapp mcp`.

---

## 1. Credentials Setup

Run `shipapp-mcp --check-auth` (or `shipapp mcp check-auth`, or call `store_auth_status`) at any time to verify configuration and private key parsing. **Private keys, JWTs, access tokens, and vault passphrases are never logged or returned.**

### ShipApp Studio MCP Tab (`Cmd/Ctrl+6`) & Encrypted Credential Vault (`AES-256-GCM`)

ShipApp Studio includes a dedicated **`MCP`** tab (**`Cmd/Ctrl+6`**) with two sub-tabs:
- **`Sync & Update Stores`**: edit localized Google Play & Apple App Store listings (title/name, subtitle, short/full descriptions, keywords, promotional text, What's New) with live character counters, `Play → Apple` / `Apple → Play` mirroring, `Pull from Store(s)`, Apple version picker, dry-run preview, and one-click dual-store sync.
- **`Credentials & Clients`**: manage store keys safely inside an AES-256-GCM encrypted vault without editing JSON files manually.

- **Encrypted Vault (`~/.config/shipapp/mcp_vault.enc`)**: encrypts embedded Google Play Service Account JSON and Apple `.p8` PEM keys with **`AES-256-GCM`** + **`PBKDF2-HMAC-SHA256`** (`210,000` rounds, random 16-byte salt & 12-byte nonce, AAD-bound header, atomic `0600` writes). Saving an encrypted vault automatically removes any leftover plaintext `mcp_config.json`.
- **Plain Paths Mode (`~/.config/shipapp/mcp_config.json`)**: stores only file paths and non-secret IDs (`0600`). Embedded private keys are **refused** in unencrypted config files.
- **Passphrase Environment Variables**: set `SHIPAPP_VAULT_PASSPHRASE` (or `SHIPAPP_VAULT_PASSPHRASE_FILE`) when running `shipapp-mcp` / `shipapp mcp` headless so encrypted vaults and `.shipapp.enc` files decrypt strictly in memory. Explicit `GOOGLE_PLAY_*` / `APPLE_ASC_*` env vars always override saved vault defaults.
- **Transparent `.shipapp.enc` File Encryption**: encrypt standalone `.json` or `.p8` key files via the Studio **Credential File Encryptor** card or CLI:

```bash
# Encrypt a credential file with AES-256-GCM (reads passphrase from SHIPAPP_VAULT_PASSPHRASE)
shipapp mcp encrypt-file ./play-service-account.json
# -> creates ./play-service-account.json.shipapp.enc (mode 0600)

# Decrypt back to a 0600 file when needed
shipapp mcp decrypt-file ./play-service-account.json.shipapp.enc --out ./play-sa.json

# Print a secret-free client config snippet (antigravity | cursor | claude_desktop | claude_code | vscode)
shipapp mcp client-config --client antigravity --vault-mode

# Verify vault & store key validity (zero secrets printed)
shipapp mcp check-auth

# Dry-run sync of metadata + images to BOTH Apple App Store & Google Play (auto-resolves Apple version_id)
shipapp mcp sync-stores ./my-app.shipapp.json --platform both
# Add --live (and optionally --commit-play) for live uploads
```

- **Lock & Wipe RAM**: clicking **Lock & Wipe RAM** in the `MCP` tab volatile-zeroizes in-memory passphrases and embedded keys immediately.

### Google Play Console (Android Publisher API v3)

1. In **Google Cloud Console**, enable the **Google Play Android Developer API** (`androidpublisher.googleapis.com`).
2. Create a **Service Account** and download its JSON key file (or use Workload Identity Federation / a short-lived OAuth2 access token).
3. In **Google Play Console** → **Users and permissions**, invite the service account `client_email` with the **minimum required permissions** for your tasks (e.g., *Manage store presence* for listings/screenshots, *Release to testing tracks* / *Release apps to production* for tracks/AABs, *Reply to reviews* for reviews).
4. Set one of the following environment variable options:

| Variable | Description |
| :--- | :--- |
| `GOOGLE_PLAY_SERVICE_ACCOUNT_PATH` | Path to the service account JSON key file (falls back to `GOOGLE_APPLICATION_CREDENTIALS`). |
| `GOOGLE_PLAY_SERVICE_ACCOUNT_JSON` | Inline JSON string or base64-encoded JSON key (alternative to file path). |
| `GOOGLE_PLAY_ACCESS_TOKEN` | Pre-minted OAuth2 Bearer token (e.g., from CI/WIF). |
| `GOOGLE_PLAY_PACKAGE_NAME` | Optional default Android package name (e.g., `com.example.app`). |
| `GOOGLE_PLAY_API_BASE_URL` | Optional API endpoint override (defaults to `https://androidpublisher.googleapis.com`). |
| `GOOGLE_OAUTH_TOKEN_URL` | Optional OAuth2 token endpoint override (defaults to `https://oauth2.googleapis.com/token`). |

### Apple App Store Connect API (v1)

1. In **App Store Connect** → **Users and Access** → **Integrations** → **App Store Connect API**, generate a Team API Key (e.g., **App Manager** role for uploads/metadata/submissions, or **Customer Support** for reviews).
2. Download the one-time `AuthKey_XXXXXXXXXX.p8` file, and note the **Issuer ID** (UUID) and **Key ID** (10 characters).
3. Set the following environment variables:

| Variable | Description |
| :--- | :--- |
| `APPLE_ASC_ISSUER_ID` | Issuer ID UUID from App Store Connect. |
| `APPLE_ASC_KEY_ID` | 10-character Key ID. |
| `APPLE_ASC_PRIVATE_KEY_PATH` | Path to `AuthKey_XXXXXXXXXX.p8`. |
| `APPLE_ASC_PRIVATE_KEY` | Inline PEM (literal `\n` supported) or base64-encoded PEM (alternative to file path). |
| `APPLE_ASC_APP_ID` | Optional default numeric Apple App ID. |
| `APPLE_ASC_SCOPE` | Optional comma-separated JWT scopes. |
| `APPLE_ASC_API_BASE_URL` | Optional API endpoint override (defaults to `https://api.appstoreconnect.apple.com`). |

> **Compatibility note:** Apple `.p8` keys are signed using `p256` (ES256 raw IEEE P1363 `r || s`, 19-minute JWT TTL). Keys that omit the optional RFC 5915 `[1] publicKey` field are fully supported.

---

## 2. Client Configuration

Replace `/path/to/shipapp-mcp` with the installed binary path (or use `shipapp` with `"args": ["mcp"]`).

### Antigravity / Cursor / Claude Desktop

```json
{
  "mcpServers": {
    "shipapp-stores": {
      "command": "/path/to/shipapp-mcp",
      "args": [],
      "env": {
        "GOOGLE_PLAY_SERVICE_ACCOUNT_PATH": "/secrets/play-service-account.json",
        "GOOGLE_PLAY_PACKAGE_NAME": "com.example.app",
        "APPLE_ASC_ISSUER_ID": "00000000-0000-0000-0000-000000000000",
        "APPLE_ASC_KEY_ID": "ABC123DEF4",
        "APPLE_ASC_PRIVATE_KEY_PATH": "/secrets/AuthKey_ABC123DEF4.p8",
        "APPLE_ASC_APP_ID": "1234567890"
      }
    }
  }
}
```

### Claude Code

```bash
claude mcp add shipapp-stores /path/to/shipapp-mcp \
  -e GOOGLE_PLAY_SERVICE_ACCOUNT_PATH=/secrets/play-service-account.json \
  -e GOOGLE_PLAY_PACKAGE_NAME=com.example.app \
  -e APPLE_ASC_ISSUER_ID=00000000-0000-0000-0000-000000000000 \
  -e APPLE_ASC_KEY_ID=ABC123DEF4 \
  -e APPLE_ASC_PRIVATE_KEY_PATH=/secrets/AuthKey_ABC123DEF4.p8 \
  -e APPLE_ASC_APP_ID=1234567890
```

### VS Code (`.vscode/mcp.json`)

```json
{
  "servers": {
    "shipapp-stores": {
      "type": "stdio",
      "command": "/path/to/shipapp-mcp",
      "args": [],
      "env": {
        "GOOGLE_PLAY_SERVICE_ACCOUNT_PATH": "${env:GOOGLE_PLAY_SERVICE_ACCOUNT_PATH}",
        "GOOGLE_PLAY_PACKAGE_NAME": "${env:GOOGLE_PLAY_PACKAGE_NAME}",
        "APPLE_ASC_ISSUER_ID": "${env:APPLE_ASC_ISSUER_ID}",
        "APPLE_ASC_KEY_ID": "${env:APPLE_ASC_KEY_ID}",
        "APPLE_ASC_PRIVATE_KEY_PATH": "${env:APPLE_ASC_PRIVATE_KEY_PATH}",
        "APPLE_ASC_APP_ID": "${env:APPLE_ASC_APP_ID}"
      }
    }
  }
}
```

---

## 3. Available Tools (51)

### Diagnostics (1)

| Tool | Description |
| :--- | :--- |
| `store_auth_status` | Validate Google Play & App Store Connect configuration and key parsing (never reveals secrets). |

### Google Play Console (15)

| Tool | Description |
| :--- | :--- |
| `gplay_create_edit` | Create a new Android Publisher v3 edit transaction. |
| `gplay_validate_edit` | Validate an open edit without committing live. |
| `gplay_commit_edit` | Commit an edit (supports `changes_not_sent_for_review`). |
| `gplay_delete_edit` | Discard an uncommitted edit. |
| `gplay_get_app_details` | Get `defaultLanguage` and contact details (uses temporary read edit if omitted). |
| `gplay_list_listings` | List all localized store listings or fetch one language. |
| `gplay_update_listing` | Patch localized listing metadata (`commit=false` by default). |
| `gplay_list_images` | List uploaded images for a language and `image_type`. |
| `gplay_upload_image` | Upload PNG/JPEG to `/upload/androidpublisher/v3/...?uploadType=media` (supports `replace_existing`, `ai_generated_state`, `commit=false` default). |
| `gplay_list_tracks` | List release tracks (`internal`, `alpha`, `beta`, `production`) or fetch one track. |
| `gplay_update_track` | Update track releases (`commit=false` by default). |
| `gplay_list_bundles` | List Android App Bundles (AAB) in an edit. |
| `gplay_upload_bundle` | Upload an `.aab` bundle (`commit=false` by default). |
| `gplay_list_reviews` | List recent production user reviews with comments. |
| `gplay_reply_review` | Reply to a review (enforces Play's 350-character limit). |

### Apple App Store Connect (16)

| Tool | Description |
| :--- | :--- |
| `appstore_list_apps` | List apps (filter by `bundle_id`, `name`, `sku`). |
| `appstore_get_app` | Fetch app details including `appStoreVersions` and `appInfos`. |
| `appstore_list_versions` | List App Store versions (filter by `platform`, `state`). |
| `appstore_create_version` | Create a new App Store version. |
| `appstore_list_version_localizations` | List localized metadata records for a version. |
| `appstore_upsert_version_localization` | Create or update a version localization (description, keywords, promotionalText, whatsNew, URLs). |
| `appstore_list_app_info_localizations` | List localized App Info records (name, subtitle, privacy URLs). |
| `appstore_update_app_info_localization` | Patch an `appInfoLocalization`. |
| `appstore_list_screenshot_sets` | List screenshot sets and screenshots for a version localization. |
| `appstore_upload_screenshot` | Execute Apple's 3-step upload: reserve → pre-signed `uploadOperations` (no Bearer token forwarded) → PATCH commit with MD5 `sourceFileChecksum`. |
| `appstore_list_builds` | List builds (filter by `version`, `processing_state`). |
| `appstore_attach_build_to_version` | Attach a processed build to an App Store version. |
| `appstore_list_beta_groups` | List TestFlight beta groups for an app. |
| `appstore_list_customer_reviews` | List App Store customer reviews with included responses. |
| `appstore_reply_customer_review` | Publish or replace a developer response to a review. |
| `appstore_submit_for_review` | Create a review submission and attach a version (draft unless `confirm_submit=true`). |

### ShipApp Studio Sync Bridge (7)

| Tool | Description |
| :--- | :--- |
| `shipapp_validate_project` | Validate a local `.shipapp.json` project against 2026 App Store & Google Play rules (returns active `app_version`, `build_number`, `version_count`, and localized SEO `store_listings` character limits). |
| `shipapp_export_assets` | Headlessly render & export assets + Fastlane metadata text files without polluting stdout. |
| `shipapp_sync_google_play_assets` | Export (or reuse `export_dir`) and upload localized SEO listings (`include_metadata=true`), screenshots, Feature Graphic & icon to Google Play in one edit (`dry_run=true`, `commit=false` by default). |
| `shipapp_sync_app_store_assets` | Export (or reuse `export_dir`) and upload localized SEO metadata (`appInfo` name/subtitle + version keywords/promo/description/whatsNew) and iOS/iPadOS screenshots to App Store Connect (falls back to the active version's linked `apple_version_id`, then auto-resolves editable `version_id` if omitted; `dry_run=true` by default). |
| `shipapp_sync_both_stores` | Export Fastlane assets once and sync metadata (titles, subtitles, descriptions, keywords, promotional text, What's New) + images (screenshots, Play Feature Graphic & icon) to **both** Apple App Store Connect and Google Play Console in one call (falls back to the active version's linked `apple_version_id`, then auto-resolves editable `version_id` if omitted; `dry_run=true`, `commit_google_play=false` by default). |
| `shipapp_list_projects` | List all registered ShipApp Studio workspace projects with active version, build number, release status summaries, pinned state, and file paths. |
| `shipapp_manage_versions` | List, create/clone, switch, update status/notes/store links (`apple_version_id`, `play_track`), or delete per-app release versions inside a `.shipapp.json` project. |

### AI Assistant (12)

Powered by `shipapp-ai` (OpenAI, Google Gemini, Anthropic Claude, Ollama local, and custom OpenAI-compatible endpoints). See **[docs/AI.md](AI.md)** for full provider & environment variable setup.

| Tool | Description |
| :--- | :--- |
| `ai_config_status` | Inspect configured AI provider, model, base URL, and image generation readiness (never exposes API keys). |
| `ai_generate_aso_copy` | Generate SEO-optimized ASO screenshot copy, Feature Graphic copy, and store listing metadata (`store_listings`; `apply_to_project=false` by default). |
| `ai_translate_project` | Batch-translate a `.shipapp.json` project (including `store_listings`) into target locales or packs (`project`, `global_top5`, `americas`, `europe`, `east_asia`, `sea`, `all_32`; `dry_run=true` by default). |
| `ai_suggest_design` | Recommend a template from ShipApp's 100 built-in presets, hex color palette, decoration, and slide layouts (`apply=false` by default). |
| `ai_generate_image` | Generate a store-safe AI backdrop (`slide_bg`, `feature_bg`) or app `icon` PNG via OpenAI Images or Google Gemini (pass `locale` for language-specific background; `attach_to_project=false` by default). |
| `ai_draft_review_replies` | Draft polite, localized replies for inline or live Google Play / App Store reviews (enforces 350-char limit for Play; never posts automatically). |
| `ai_optimize_store_metadata` | Optimize Apple App Store or Google Play listing metadata & keywords within official character limits. |
| `ai_generate_localized_store_pack` | Generate native SEO titles, subtitles, keywords, descriptions, slide/banner copy & optional per-locale AI backgrounds (`dry_run=true` by default). |
| `ai_autopublish_to_stores` | End-to-end automated pipeline: AI localized SEO + per-locale images → validate → Fastlane export → sync to Google Play Console & Apple App Store Connect (`dry_run=true`, `commit_google_play=false` by default). |
| `ai_router_status` | Inspect multi-account router health, active proxy cooldowns, and combo configuration (read-only; secrets masked). |
| `ai_quota_status` | Inspect per-account RPM/RPD/TPM/TPD, monthly usage, USD budgets, and UTC reset timers (read-only). |
| `ai_quota_reset` | Reset quota counters (`daily`, `monthly`, `all`, or `cooldowns`) globally or for a single account (defaults to `cooldowns`). |

---

## 4. Resources (4) & Prompts (4)

**Resources:**
- `shipapp://specs/2026` — Official 2026 dimensions, alpha rules, and byte limits (JSON).
- `shipapp://locales/popular` — ShipApp's 32 popular locales with Apple/Play Fastlane mapping and RTL flags (JSON).
- `shipapp://auth/setup-guide` — Quick credential setup instructions (Markdown).
- `shipapp://ai/setup-guide` — AI provider setup guide for OpenAI, Gemini, Claude, Ollama & custom endpoints (Markdown).

**Prompts:**
- `prepare_store_release` — Guided pre-release audit across both stores.
- `triage_store_reviews` — Fetch, classify, and draft replies for recent reviews.
- `sync_shipapp_to_stores` — Validate, dry-run plan, and safely sync ShipApp assets.
- `ai_localize_and_publish` — Generate localized SEO metadata & per-locale AI backgrounds, validate, and safely autopublish to both stores.

---

## 5. Safety Defaults

- Write tools that publish live (**Google Play** `update_listing`, `upload_image`, `update_track`, `upload_bundle`, `sync_google_play_assets`, `shipapp_sync_both_stores`, `ai_autopublish_to_stores`) default to **`commit=false`** / **`commit_google_play=false`**.
- **ShipApp sync & AI mutation tools** default to **`dry_run=true`** (`shipapp_sync_*`, `ai_translate_project`, `ai_generate_localized_store_pack`, `ai_autopublish_to_stores`), **`apply=false`** (`ai_suggest_design`), **`apply_to_project=false`** (`ai_generate_aso_copy`), and **`attach_to_project=false`** (`ai_generate_image`).
- **`ai_draft_review_replies`** never posts replies automatically and enforces Google Play's 350-character cap.
- **`appstore_submit_for_review`** creates a draft submission unless **`confirm_submit=true`**.
- **Pre-signed Apple upload URLs** never receive your App Store Connect `Authorization: Bearer` header.
- **Zero secret echoing** in `--check-auth`, `store_auth_status`, `ai_config_status`, or `Debug` formatting.

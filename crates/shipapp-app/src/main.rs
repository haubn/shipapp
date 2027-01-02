use anyhow::Result;
use clap::{Parser, Subcommand, ValueEnum};
use gpui_kit::component::{Theme, ThemeMode};
use gpui_kit::{AppContext, Bounds, TaskExt, TitlebarOptions, WindowBounds, WindowOptions, px, size};
use shipapp_core::{
    ExportLayout, OutputFormat, RenderEngine, ShipProject, UiLang, ValidationSeverity,
    export_project, load_project, save_project, validate_project,
};
use std::path::PathBuf;

mod actions;
mod history;
mod preview;
mod ui;

use ui::ShipAppView;

#[derive(Parser)]
#[command(
    name = "shipapp",
    version,
    about = "ShipApp — GPUI Studio for App Store & Google Play assets"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Generate a bilingual demo .shipapp.json project file
    InitDemo {
        /// Destination path for the project file
        path: PathBuf,
        /// Primary store locale for the demo project (e.g. en-US, vi, ja, ar)
        #[arg(long)]
        locale: Option<String>,
    },
    /// Validate a .shipapp.json project against 2026 App Store & Google Play rules
    Validate {
        /// Path to the .shipapp.json project file
        project: PathBuf,
        /// Output language (e.g. en, zh-Hans, zh-Hant, ja, ko, es, pt, fr, de, it, ru, ar, hi, vi, id, th, tr, nl, pl, ms)
        #[arg(long, default_value = "en")]
        lang: String,
    },
    /// Headless batch export of screenshots, Feature Graphic, and icon packs
    Export {
        /// Path to the .shipapp.json project file
        project: PathBuf,
        /// Output directory
        #[arg(long)]
        out: PathBuf,
        /// Export folder layout
        #[arg(long, default_value = "both")]
        layout: LayoutArg,
        /// Output image format for screenshots and feature graphic
        #[arg(long, default_value = "png")]
        format: FormatArg,
        /// Package all exported assets into a .zip archive
        #[arg(long, default_value_t = false)]
        zip: bool,
        /// Use frameless override for Google Play screenshots
        #[arg(long, default_value_t = false)]
        play_frameless: bool,
    },
    /// Run the MCP (Model Context Protocol) stdio server or manage the encrypted MCP vault
    Mcp {
        #[command(subcommand)]
        action: Option<McpCommands>,
    },
    /// Multi-provider AI utilities (ASO copy, 32-locale translation, design suggestion, image generation)
    Ai {
        #[command(subcommand)]
        action: Box<AiCommands>,
    },
    /// Manage multiple ShipApp projects and per-app release versions
    Projects {
        #[command(subcommand)]
        action: ProjectCommands,
    },
}

#[derive(Subcommand)]
enum ProjectCommands {
    /// List all registered projects in the ShipApp workspace
    List,
    /// Create a new managed project (or write to a custom --out path)
    Create {
        /// App display name
        #[arg(long)]
        name: String,
        /// Bundle / Package ID
        #[arg(long, default_value = "")]
        bundle_id: String,
        /// Initial semantic version (e.g. 1.0.0)
        #[arg(long, default_value = "1.0.0")]
        version: String,
        /// Initial build number
        #[arg(long, default_value = "1")]
        build: String,
        /// Primary store locale (e.g. en-US, vi, ja)
        #[arg(long, default_value = "en-US")]
        locale: String,
        /// Optional custom output .shipapp.json path
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// List all app versions inside a .shipapp.json project file
    Versions {
        /// Path to the .shipapp.json project file
        project: PathBuf,
    },
    /// Create a new app version snapshot inside a project (auto-bumps minor if --version omitted)
    NewVersion {
        /// Path to the .shipapp.json project file
        project: PathBuf,
        /// New semantic version string
        #[arg(long)]
        version: Option<String>,
        /// Build number
        #[arg(long)]
        build: Option<String>,
        /// Release notes / summary
        #[arg(long)]
        notes: Option<String>,
        /// Source version to clone from (or "__blank__" for fresh starter)
        #[arg(long)]
        from: Option<String>,
    },
    /// Switch the active version snapshot of a project
    SwitchVersion {
        /// Path to the .shipapp.json project file
        project: PathBuf,
        /// Target version string to activate
        #[arg(long)]
        version: String,
    },
    /// Update status, notes, Apple version ID, or Google Play track for a version
    SetStatus {
        /// Path to the .shipapp.json project file
        project: PathBuf,
        /// Target version string
        #[arg(long)]
        version: String,
        /// Release status: draft | in_review | released | archived
        #[arg(long)]
        status: String,
        /// Optional release notes override
        #[arg(long)]
        notes: Option<String>,
        /// Optional Apple App Store version ID to link with MCP sync
        #[arg(long)]
        apple_version_id: Option<String>,
        /// Optional Google Play track label (e.g. internal, beta, production)
        #[arg(long)]
        play_track: Option<String>,
    },
}

#[derive(Subcommand)]
enum McpCommands {
    /// Validate Google Play, App Store Connect, and encrypted vault status (no secrets printed)
    CheckAuth {
        /// Optional .shipapp.json project path to inspect its per-project encrypted vault
        #[arg(long)]
        project: Option<PathBuf>,
    },
    /// Encrypt a credential file (e.g. Play service account JSON or Apple .p8) with AES-256-GCM
    EncryptFile {
        /// Source plaintext file path
        src: PathBuf,
        /// Destination encrypted file path (defaults to <src>.shipapp.enc)
        #[arg(long)]
        out: Option<PathBuf>,
        /// Environment variable containing the master passphrase
        #[arg(long, default_value = "SHIPAPP_VAULT_PASSPHRASE")]
        passphrase_env: String,
        /// Optional path to a file containing the master passphrase
        #[arg(long)]
        passphrase_file: Option<PathBuf>,
    },
    /// Decrypt a .shipapp.enc credential file to a 0600 file
    DecryptFile {
        /// Source .shipapp.enc encrypted file path
        src: PathBuf,
        /// Destination plaintext file path (written with 0600 permissions on Unix)
        #[arg(long)]
        out: PathBuf,
        /// Environment variable containing the master passphrase
        #[arg(long, default_value = "SHIPAPP_VAULT_PASSPHRASE")]
        passphrase_env: String,
        /// Optional path to a file containing the master passphrase
        #[arg(long)]
        passphrase_file: Option<PathBuf>,
    },
    /// Print a secret-free MCP client configuration snippet
    ClientConfig {
        /// Target client: antigravity | cursor | claude_desktop | claude_code | vscode
        #[arg(long, default_value = "antigravity")]
        client: String,
        /// Emit encrypted-vault mode (SHIPAPP_VAULT_PASSPHRASE placeholder) instead of file paths
        #[arg(long, default_value_t = false)]
        vault_mode: bool,
    },
    /// Export once and sync listings + images to BOTH Apple App Store Connect and Google Play Console (dry-run by default)
    SyncStores {
        /// Path to the .shipapp.json project file
        project: PathBuf,
        /// Target platform: both | google_play | app_store
        #[arg(long, default_value = "both")]
        platform: String,
        /// Optional comma-separated locale codes (defaults to all project locales)
        #[arg(long)]
        locales: Option<String>,
        /// Optional Android package name override
        #[arg(long)]
        package_name: Option<String>,
        /// Optional Apple App ID override
        #[arg(long)]
        app_id: Option<String>,
        /// Optional Apple App Store version ID (auto-resolves editable version if omitted)
        #[arg(long)]
        version_id: Option<String>,
        /// Skip syncing metadata (titles, descriptions, keywords, what's new)
        #[arg(long, default_value_t = false)]
        no_metadata: bool,
        /// Skip uploading screenshots
        #[arg(long, default_value_t = false)]
        no_screenshots: bool,
        /// Skip uploading Google Play Feature Graphic
        #[arg(long, default_value_t = false)]
        no_feature_graphic: bool,
        /// Skip uploading Google Play App Icon
        #[arg(long, default_value_t = false)]
        no_icon: bool,
        /// Replace existing screenshots/images on the store
        #[arg(long, default_value_t = false)]
        replace_existing: bool,
        /// Commit the Google Play edit (defaults to uncommitted edit for safety)
        #[arg(long, default_value_t = false)]
        commit_play: bool,
        /// Execute live uploads (omit for safe dry-run preview)
        #[arg(long, default_value_t = false)]
        live: bool,
    },
}

#[derive(Subcommand)]
enum AiCommands {
    /// Print safe redacted AI provider configuration status
    Status,
    /// Generate ASO screenshot, Feature Graphic, and store listing copy
    Aso {
        /// Path to .shipapp.json project file
        project: PathBuf,
        /// Short description of the app
        #[arg(long)]
        description: String,
        /// Target locale (defaults to project's active_locale)
        #[arg(long)]
        locale: Option<String>,
        /// Brand tone (e.g. Professional, Playful, Minimal)
        #[arg(long, default_value = "Professional")]
        tone: String,
        /// Save generated copy back into the project file
        #[arg(long, default_value_t = false)]
        apply: bool,
    },
    /// Batch-translate project copy into target locales or packs (global_top5, americas, europe, east_asia, sea, all_32)
    Translate {
        /// Path to .shipapp.json project file
        project: PathBuf,
        /// CSV locales or pack name
        #[arg(long)]
        locales: String,
        /// Source locale (defaults to project's active_locale)
        #[arg(long)]
        source: Option<String>,
        /// Save translated copy back into the project file
        #[arg(long, default_value_t = false)]
        apply: bool,
    },
    /// Recommend a template, palette, and slide layouts from ShipApp's 100 built-in presets
    Design {
        /// Path to .shipapp.json project file
        project: PathBuf,
        /// Short description of the app
        #[arg(long)]
        description: String,
        /// Prefer dark templates
        #[arg(long, default_value_t = false)]
        dark: bool,
        /// Prefer light templates
        #[arg(long, default_value_t = false)]
        light: bool,
        /// Apply and save the suggested design to the project file
        #[arg(long, default_value_t = false)]
        apply: bool,
    },
    /// Generate an AI background or app icon PNG via OpenAI Images or Google Gemini Imagen
    Image {
        /// Target asset type: slide-bg, feature-bg, or icon
        #[arg(long)]
        target: String,
        /// Prompt describing the visual concept
        #[arg(long)]
        prompt: String,
        /// Destination PNG file path
        #[arg(long)]
        out: PathBuf,
    },
    /// Generate localized SEO store listings (titles, keywords, descriptions) and optional per-locale AI backgrounds
    SeoPack {
        /// Path to .shipapp.json project file
        project: PathBuf,
        /// Short description of the app
        #[arg(long)]
        description: String,
        /// CSV locales or pack name (project, global_top5, americas, europe, east_asia, sea, all_32)
        #[arg(long, default_value = "project")]
        locales: String,
        /// Brand tone
        #[arg(long, default_value = "Professional")]
        tone: String,
        /// Optional SEO keyword hints
        #[arg(long)]
        keywords: Option<String>,
        /// Optional release notes / What's New hint
        #[arg(long)]
        whats_new: Option<String>,
        /// Also generate culturally tailored AI background images per locale
        #[arg(long, default_value_t = false)]
        with_images: bool,
        /// Optional extra visual style hint for generated backgrounds
        #[arg(long)]
        image_style: Option<String>,
        /// Save generated SEO listings, copy, and backgrounds into the project file
        #[arg(long, default_value_t = false)]
        apply: bool,
    },
    /// End-to-end automated pipeline: AI localized SEO + images -> validate -> export -> Google Play & App Store Connect
    Publish {
        /// Path to .shipapp.json project file
        project: PathBuf,
        /// Short description of the app (used when generating SEO copy)
        #[arg(long, default_value = "Cross-platform mobile app")]
        description: String,
        /// CSV locales or pack name (project, global_top5, americas, europe, east_asia, sea, all_32)
        #[arg(long, default_value = "project")]
        locales: String,
        /// Target platform: google_play, app_store, or both
        #[arg(long, default_value = "both")]
        platform: String,
        /// Optional Google Play package name override
        #[arg(long)]
        package_name: Option<String>,
        /// Optional Apple numeric App ID override
        #[arg(long)]
        app_id: Option<String>,
        /// Optional Apple App Info ID override
        #[arg(long)]
        app_info_id: Option<String>,
        /// Optional Apple App Store version ID (required for live App Store uploads)
        #[arg(long)]
        version_id: Option<String>,
        /// Brand tone
        #[arg(long, default_value = "Professional")]
        tone: String,
        /// Optional SEO keyword hints
        #[arg(long)]
        keywords: Option<String>,
        /// Optional release notes / What's New hint
        #[arg(long)]
        whats_new: Option<String>,
        /// Skip generating new SEO copy (reuse existing store_listings in project)
        #[arg(long, default_value_t = false)]
        skip_seo: bool,
        /// Generate culturally tailored AI background images per locale
        #[arg(long, default_value_t = false)]
        with_images: bool,
        /// Optional extra visual style hint for generated backgrounds
        #[arg(long)]
        image_style: Option<String>,
        /// Replace existing remote store screenshots/images
        #[arg(long, default_value_t = false)]
        replace_existing: bool,
        /// Persist generated SEO/images into .shipapp.json even on dry-run
        #[arg(long, default_value_t = false)]
        save_project: bool,
        /// Actually upload to Google Play / App Store Connect (defaults to dry-run)
        #[arg(long, default_value_t = false)]
        live: bool,
        /// Commit the Google Play edit live (only takes effect with --live)
        #[arg(long, default_value_t = false)]
        commit_play: bool,
    },
    /// List built-in free-first AI provider presets
    Presets,
    /// List configured AI accounts and live redacted status
    Accounts,
    /// Add or update an AI account in the multi-account failover pool
    AccountAdd {
        /// Optional built-in free preset (e.g. gemini_free, groq_free, openrouter_free, cerebras_free, github_models_free, mistral_free, ollama_local)
        #[arg(long)]
        preset: Option<String>,
        /// Unique account ID (auto-generated if omitted)
        #[arg(long)]
        id: Option<String>,
        /// Human-readable display label
        #[arg(long)]
        label: Option<String>,
        /// Provider kind: openai, gemini, claude, ollama, openai_compatible
        #[arg(long)]
        provider: Option<String>,
        /// Tier priority: free, local, freemium, paid
        #[arg(long)]
        tier: Option<String>,
        /// API key (stored locally in ai_config.json with mode 0600)
        #[arg(long)]
        api_key: Option<String>,
        /// Custom API base URL
        #[arg(long)]
        base_url: Option<String>,
        /// Primary text model ID
        #[arg(long)]
        model: Option<String>,
        /// Optional image generation model ID
        #[arg(long)]
        image_model: Option<String>,
        /// Optional HTTP/HTTPS proxy URL (e.g. http://user:pass@host:8080)
        #[arg(long)]
        proxy: Option<String>,
        /// Proactive requests-per-minute cap (0 = unlimited)
        #[arg(long)]
        rpm: Option<u32>,
        /// Proactive requests-per-day cap (0 = unlimited)
        #[arg(long)]
        rpd: Option<u32>,
        /// Proactive requests-per-month cap (0 = unlimited)
        #[arg(long)]
        monthly_req: Option<u32>,
        /// Proactive tokens-per-minute cap (0 = unlimited)
        #[arg(long)]
        tpm: Option<u64>,
        /// Proactive tokens-per-day cap (0 = unlimited)
        #[arg(long)]
        tpd: Option<u64>,
        /// Proactive tokens-per-month cap (0 = unlimited)
        #[arg(long)]
        monthly_tokens: Option<u64>,
        /// Daily USD budget cap (0 = unlimited)
        #[arg(long)]
        daily_budget: Option<f64>,
        /// Monthly USD budget cap (0 = unlimited)
        #[arg(long)]
        monthly_budget: Option<f64>,
        /// Price per 1M input tokens (USD)
        #[arg(long)]
        price_in: Option<f64>,
        /// Price per 1M output tokens (USD)
        #[arg(long)]
        price_out: Option<f64>,
        /// Price per generated image (USD)
        #[arg(long)]
        price_img: Option<f64>,
        /// Warning alert threshold percentage (1..=99, default 80)
        #[arg(long)]
        warn_pct: Option<u8>,
        /// Monitor-only mode: warn without blocking/failing over when quota is exceeded
        #[arg(long, default_value_t = false)]
        monitor_only: bool,
        /// Cooldown seconds after hitting 429 rate limit
        #[arg(long)]
        cooldown: Option<u64>,
        /// Priority number (lower runs first)
        #[arg(long)]
        priority: Option<u32>,
        /// Round-robin weight (1..=5)
        #[arg(long)]
        weight: Option<u32>,
    },
    /// Remove an AI account from the failover pool
    AccountRemove {
        /// Account ID to remove
        id: String,
    },
    /// Inspect live and persisted per-API quota usage, tokens, costs, and reset timers
    Quotas {
        /// Filter to a single account ID
        #[arg(long)]
        account: Option<String>,
    },
    /// Update quota limits and pricing on an existing AI account without touching credentials
    QuotaSet {
        /// Account ID to update
        id: String,
        #[arg(long)]
        rpm: Option<u32>,
        #[arg(long)]
        rpd: Option<u32>,
        #[arg(long)]
        monthly_req: Option<u32>,
        #[arg(long)]
        tpm: Option<u64>,
        #[arg(long)]
        tpd: Option<u64>,
        #[arg(long)]
        monthly_tokens: Option<u64>,
        #[arg(long)]
        daily_budget: Option<f64>,
        #[arg(long)]
        monthly_budget: Option<f64>,
        #[arg(long)]
        price_in: Option<f64>,
        #[arg(long)]
        price_out: Option<f64>,
        #[arg(long)]
        price_img: Option<f64>,
        #[arg(long)]
        warn_pct: Option<u8>,
        /// Set true to enforce automatic failover on limit, false for monitor-only
        #[arg(long)]
        enforce: Option<bool>,
    },
    /// Reset persisted quota counters for one or all AI accounts
    QuotaReset {
        /// Account ID to reset (omit to reset all accounts)
        #[arg(long)]
        account: Option<String>,
        /// Reset scope: daily, monthly, all, or cooldowns
        #[arg(long, default_value = "daily")]
        scope: String,
    },
    /// Test connectivity through one or all configured HTTP/HTTPS proxies
    ProxyTest {
        /// Optional single proxy URL to test (defaults to all pool & account proxies)
        #[arg(long)]
        proxy: Option<String>,
        /// Optional target URL (defaults to https://clients3.google.com/generate_204)
        #[arg(long)]
        target: Option<String>,
    },
    /// Export persisted per-API quota usage snapshot to CSV (.csv) or JSON (.json)
    QuotaExport {
        /// Output file path (ends with .csv for CSV, otherwise JSON)
        #[arg(long)]
        out: PathBuf,
    },
    /// Create or update a virtual combo model that rotates across multiple accounts
    ComboSave {
        /// Virtual model ID exposed in AI Studio and /v1/models
        #[arg(long)]
        id: String,
        /// Display name
        #[arg(long)]
        name: Option<String>,
        /// Strategy: free_first_round_robin, round_robin, priority_failover, least_used
        #[arg(long, default_value = "free_first_round_robin")]
        strategy: String,
        /// Comma-separated account IDs (omit to include all enabled accounts)
        #[arg(long)]
        accounts: Option<String>,
        /// Prioritize free & local tiers before paid accounts
        #[arg(long, default_value_t = true)]
        free_first: bool,
        /// Maximum failover attempts per request
        #[arg(long, default_value_t = 8)]
        max_retries: usize,
        /// Set this combo as active immediately
        #[arg(long, default_value_t = true)]
        activate: bool,
    },
    /// Remove a virtual combo model
    ComboRemove {
        /// Combo model ID to remove
        id: String,
    },
    /// Run the OpenAI-compatible Local / Public-LAN AI Gateway in the foreground
    Serve {
        /// Bind host override (e.g. 127.0.0.1 or 0.0.0.0)
        #[arg(long)]
        host: Option<String>,
        /// Port override (default 8787)
        #[arg(long)]
        port: Option<u16>,
        /// Expose on all local network interfaces (0.0.0.0) for LAN apps
        #[arg(long, default_value_t = false)]
        public_lan: bool,
        /// Default combo model ID
        #[arg(long)]
        model: Option<String>,
        /// Bearer API key override for authenticating clients
        #[arg(long)]
        api_key: Option<String>,
        /// Require Bearer token authentication on /v1/* endpoints
        #[arg(long, default_value_t = false)]
        require_auth: bool,
        /// Disable permissive CORS headers
        #[arg(long, default_value_t = false)]
        no_cors: bool,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum LayoutArg {
    Standard,
    Fastlane,
    Both,
}

#[derive(Clone, Copy, ValueEnum)]
enum FormatArg {
    Png,
    Jpeg,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Some(Commands::InitDemo { path, locale }) => {
            let project = match locale.as_deref() {
                Some(loc) if !loc.trim().is_empty() => ShipProject::demo_project_for_locale(loc),
                _ => ShipProject::demo_project(),
            };
            save_project(&path, &project)?;
            println!("Created demo project: {}", path.display());
            Ok(())
        }
        Some(Commands::Validate { project, lang }) => {
            let ui_lang = UiLang::from_code(&lang).unwrap_or(UiLang::En);
            let proj = load_project(&project)?;
            let dir = project.parent();
            let report = validate_project(&proj, dir);
            println!(
                "Validation: {} pass, {} warnings, {} errors",
                report.pass_count(),
                report.warning_count(),
                report.error_count()
            );
            for item in &report.items {
                let tag = match item.severity {
                    ValidationSeverity::Pass => "PASS",
                    ValidationSeverity::Warning => "WARN",
                    ValidationSeverity::Error => "ERR ",
                };
                println!("[{tag}] {} — {}", item.title(ui_lang), item.detail(ui_lang));
            }
            if !report.is_ready() {
                std::process::exit(1);
            }
            Ok(())
        }
        Some(Commands::Export {
            project,
            out,
            layout,
            format,
            zip,
            play_frameless,
        }) => {
            let mut proj = load_project(&project)?;
            proj.export.output_dir = out.to_string_lossy().to_string();
            proj.export.layout = match layout {
                LayoutArg::Standard => ExportLayout::Standard,
                LayoutArg::Fastlane => ExportLayout::Fastlane,
                LayoutArg::Both => ExportLayout::Both,
            };
            proj.export.image_format = match format {
                FormatArg::Png => OutputFormat::Png,
                FormatArg::Jpeg => OutputFormat::Jpeg { quality: 92 },
            };
            proj.export.create_zip = zip;
            if play_frameless {
                proj.export.google_play_frameless_override = true;
            }
            let dir = project.parent();
            let mut engine = RenderEngine::new();
            let summary = export_project(&mut engine, &proj, dir, |p| {
                println!("[{}/{}] {}", p.completed, p.total, p.current_item);
            })?;
            println!(
                "Exported {} files ({:.2} MB) to {} in {} ms",
                summary.files_written.len(),
                summary.total_bytes as f64 / (1024.0 * 1024.0),
                summary.output_dir.display(),
                summary.elapsed_ms
            );
            if let Some(zp) = &summary.zip_path {
                println!("ZIP archive: {}", zp.display());
            }
            println!(
                "Post-export validation: {} pass, {} warnings, {} errors",
                summary.validation.pass_count(),
                summary.validation.warning_count(),
                summary.validation.error_count()
            );
            if !summary.validation.is_ready() {
                std::process::exit(1);
            }
            Ok(())
        }
        Some(Commands::Mcp { action }) => match action {
            None => shipapp_mcp::run_stdio_blocking(),
            Some(cmd) => run_mcp_cli(cmd),
        },
        Some(Commands::Ai { action }) => run_ai_cli(*action),
        Some(Commands::Projects { action }) => run_projects_cli(action),
        None => {
            launch_gui();
            Ok(())
        }
    }
}

fn resolve_cli_passphrase(
    passphrase_env: &str,
    passphrase_file: Option<&std::path::Path>,
) -> Result<String> {
    if let Some(path) = passphrase_file {
        let raw = std::fs::read_to_string(path).map_err(|e| {
            anyhow::anyhow!("Failed to read passphrase file {}: {e}", path.display())
        })?;
        let trimmed = raw.trim_end_matches(&['\r', '\n'][..]).to_string();
        if trimmed.is_empty() {
            anyhow::bail!("Passphrase file {} is empty", path.display());
        }
        return Ok(trimmed);
    }
    if let Ok(val) = std::env::var(passphrase_env)
        && !val.is_empty()
    {
        return Ok(val);
    }
    anyhow::bail!(
        "Missing master passphrase. Set environment variable {passphrase_env} or pass --passphrase-file <PATH>."
    )
}

fn run_mcp_cli(action: McpCommands) -> Result<()> {
    match action {
        McpCommands::CheckAuth { project } => {
            println!(
                "{}",
                serde_json::to_string_pretty(&shipapp_mcp::check_auth_for_project_json(
                    project.as_deref()
                ))?
            );
            Ok(())
        }
        McpCommands::EncryptFile {
            src,
            out,
            passphrase_env,
            passphrase_file,
        } => {
            let mut pass = resolve_cli_passphrase(&passphrase_env, passphrase_file.as_deref())?;
            let dst = out.unwrap_or_else(|| {
                let mut p = src.as_os_str().to_os_string();
                p.push(shipapp_mcp::ENCRYPTED_FILE_EXT);
                PathBuf::from(p)
            });
            let res = shipapp_mcp::encrypt_file(&src, &dst, &pass);
            shipapp_mcp::vault::zeroize_string(&mut pass);
            res?;
            println!(
                "Encrypted {} → {} (AES-256-GCM, mode 0600)",
                src.display(),
                dst.display()
            );
            Ok(())
        }
        McpCommands::DecryptFile {
            src,
            out,
            passphrase_env,
            passphrase_file,
        } => {
            let mut pass = resolve_cli_passphrase(&passphrase_env, passphrase_file.as_deref())?;
            let res = shipapp_mcp::decrypt_file(&src, &out, &pass);
            shipapp_mcp::vault::zeroize_string(&mut pass);
            res?;
            println!(
                "Decrypted {} → {} (mode 0600)",
                src.display(),
                out.display()
            );
            Ok(())
        }
        McpCommands::ClientConfig { client, vault_mode } => {
            let kind = shipapp_mcp::McpClientKind::from_code(&client).ok_or_else(|| {
                anyhow::anyhow!(
                    "Unknown client '{client}'. Expected one of: antigravity, cursor, claude_desktop, claude_code, vscode"
                )
            })?;
            let loaded = shipapp_mcp::load_mcp_profile(
                shipapp_mcp::config::resolve_vault_passphrase_from_env().as_deref(),
            );
            let (cmd, args) = shipapp_mcp::detect_mcp_binary_command();
            println!(
                "{}",
                shipapp_mcp::generate_client_config_snippet(
                    kind,
                    &cmd,
                    &args,
                    &loaded.profile,
                    vault_mode,
                )
            );
            Ok(())
        }
        McpCommands::SyncStores {
            project,
            platform,
            locales,
            package_name,
            app_id,
            version_id,
            no_metadata,
            no_screenshots,
            no_feature_graphic,
            no_icon,
            replace_existing,
            commit_play,
            live,
        } => {
            let cfg = shipapp_mcp::StoreConfig::from_env_for_project(&project);
            let proj = load_project(&project)?;
            let parsed_locales = locales.map(|csv| {
                csv.split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>()
            });
            let opts = shipapp_mcp::SyncBothStoresOptions {
                platforms: vec![platform],
                locales: parsed_locales,
                package_name,
                app_id,
                app_info_id: None,
                version_id,
                targets: None,
                include_metadata: !no_metadata,
                include_screenshots: !no_screenshots,
                include_feature_graphic: !no_feature_graphic,
                include_icon: !no_icon,
                replace_existing,
                commit_google_play: commit_play,
                dry_run: !live,
                skip_validation: false,
            };
            let result = shipapp_mcp::sync_project_to_stores_blocking(
                cfg,
                proj,
                project.parent().map(PathBuf::from),
                project.display().to_string(),
                &opts,
            )?;
            println!("{}", serde_json::to_string_pretty(&result)?);
            Ok(())
        }
    }
}

fn run_ai_cli(action: AiCommands) -> Result<()> {
    let cfg = shipapp_ai::AiConfig::load();
    match action {
        AiCommands::Status => {
            println!("{}", serde_json::to_string_pretty(&cfg.status_json())?);
            Ok(())
        }
        AiCommands::Aso {
            project,
            description,
            locale,
            tone,
            apply,
        } => {
            let mut proj = load_project(&project)?;
            let loc = locale.unwrap_or_else(|| proj.active_locale.clone());
            let req = shipapp_ai::AsoCopyRequest {
                app_name: proj.app_name.clone(),
                app_description: description,
                locale: loc.clone(),
                slide_count: proj.slides.len(),
                tone,
                keywords_hint: None,
            };
            let client = shipapp_ai::AiClient::new(cfg);
            let res = shipapp_ai::block_on(shipapp_ai::generate_aso_copy(&client, &req))?;
            if apply {
                shipapp_ai::apply_aso_copy_to_project(&mut proj, &loc, &res);
                save_project(&project, &proj)?;
            }
            println!("{}", serde_json::to_string_pretty(&res)?);
            Ok(())
        }
        AiCommands::Translate {
            project,
            locales,
            source,
            apply,
        } => {
            let mut proj = load_project(&project)?;
            let src = source.unwrap_or_else(|| proj.active_locale.clone());
            let targets = shipapp_ai::expand_locale_selector(&locales, &proj);
            let client = shipapp_ai::AiClient::new(cfg);
            let res = shipapp_ai::block_on(shipapp_ai::translate_project_locales(
                &client, &proj, &src, &targets,
            ))?;
            if apply {
                let n = shipapp_ai::apply_translations_to_project(&mut proj, &res, true);
                save_project(&project, &proj)?;
                eprintln!("Updated {n} locales in {}", project.display());
            }
            println!("{}", serde_json::to_string_pretty(&res)?);
            Ok(())
        }
        AiCommands::Design {
            project,
            description,
            dark,
            light,
            apply,
        } => {
            let mut proj = load_project(&project)?;
            let templates = shipapp_core::built_in_templates();
            let prefer_dark = if dark {
                Some(true)
            } else if light {
                Some(false)
            } else {
                None
            };
            let req = shipapp_ai::DesignSuggestRequest {
                app_name: proj.app_name.clone(),
                app_description: description,
                slide_count: proj.slides.len(),
                prefer_dark,
            };
            let client = shipapp_ai::AiClient::new(cfg);
            let res = shipapp_ai::block_on(shipapp_ai::suggest_design_plan(
                &client, &req, &templates,
            ))?;
            if apply {
                let tid = shipapp_ai::apply_design_suggestion_to_project(
                    &mut proj, &res, &templates,
                );
                save_project(&project, &proj)?;
                eprintln!("Applied template {tid} to {}", project.display());
            }
            println!("{}", serde_json::to_string_pretty(&res)?);
            Ok(())
        }
        AiCommands::Image {
            target,
            prompt,
            out,
        } => {
            let kind = shipapp_ai::ImageTargetKind::from_code(&target)?;
            let client = shipapp_ai::AiClient::new(cfg);
            let res = shipapp_ai::block_on(shipapp_ai::generate_store_image(
                &client, kind, &prompt, &out,
            ))?;
            println!("{}", serde_json::to_string_pretty(&res)?);
            Ok(())
        }
        AiCommands::SeoPack {
            project,
            description,
            locales,
            tone,
            keywords,
            whats_new,
            with_images,
            image_style,
            apply,
        } => {
            let mut proj = load_project(&project)?;
            let target_locales = shipapp_ai::expand_locale_selector(&locales, &proj);
            let req = shipapp_ai::LocalizedPackRequest {
                app_name: proj.app_name.clone(),
                app_description: description,
                locales: target_locales,
                slide_count: proj.slides.len(),
                tone,
                keywords_hint: keywords,
                whats_new_hint: whats_new,
                generate_images: with_images,
                image_style_hint: image_style,
                image_targets: vec!["slide_bg".into(), "feature_bg".into()],
                slide_indices: vec![0],
                apply_slide_bg_to_all_slides: true,
            };
            let proj_dir = project.parent().filter(|p| !p.as_os_str().is_empty());
            let client = shipapp_ai::AiClient::new(cfg);
            let res = shipapp_ai::block_on(shipapp_ai::generate_localized_store_pack(
                &client, &req, proj_dir,
            ))?;
            if apply {
                let n = shipapp_ai::apply_localized_pack_to_project(&mut proj, &res, proj_dir, true);
                save_project(&project, &proj)?;
                eprintln!("Applied localized SEO pack for {n} locale(s) to {}", project.display());
            }
            println!("{}", serde_json::to_string_pretty(&res)?);
            Ok(())
        }
        AiCommands::Publish {
            project,
            description,
            locales,
            platform,
            package_name,
            app_id,
            app_info_id,
            version_id,
            tone,
            keywords,
            whats_new,
            skip_seo,
            with_images,
            image_style,
            replace_existing,
            save_project: save_proj,
            live,
            commit_play,
        } => {
            let mut store_cfg = shipapp_mcp::StoreConfig::from_env();
            store_cfg.ai = cfg;
            let opts = shipapp_mcp::bridge::AutopublishOptions {
                project_path: project,
                app_description: description,
                locales,
                platforms: vec![platform],
                package_name,
                app_id,
                app_info_id,
                version_id,
                tone,
                keywords_hint: keywords,
                whats_new_hint: whats_new,
                generate_seo: !skip_seo,
                generate_images: with_images,
                image_style_hint: image_style,
                apply_slide_bg_to_all_slides: true,
                replace_existing,
                save_project: save_proj,
                commit_google_play: live && commit_play,
                dry_run: !live,
            };
            let report = shipapp_mcp::autopublish_blocking(store_cfg, &opts)?;
            println!("{}", serde_json::to_string_pretty(&report)?);
            Ok(())
        }
        AiCommands::Presets => {
            println!(
                "{}",
                serde_json::to_string_pretty(shipapp_ai::FREE_PRESETS)?
            );
            Ok(())
        }
        AiCommands::Accounts => {
            let router = shipapp_ai::AiRouter::with_shared_metrics(
                cfg,
                shipapp_ai::global_router_state().clone(),
            );
            let snap = router.status_snapshot();
            println!("{}", serde_json::to_string_pretty(&snap)?);
            Ok(())
        }
        AiCommands::AccountAdd {
            preset,
            id,
            label,
            provider,
            tier,
            api_key,
            base_url,
            model,
            image_model,
            proxy,
            rpm,
            rpd,
            monthly_req,
            tpm,
            tpd,
            monthly_tokens,
            daily_budget,
            monthly_budget,
            price_in,
            price_out,
            price_img,
            warn_pct,
            monitor_only,
            cooldown,
            priority,
            weight,
        } => {
            let mut cfg = cfg;
            let mut acc = if let Some(preset_id) = preset.as_deref() {
                let p = shipapp_ai::FreeProviderPreset::find(preset_id).ok_or_else(|| {
                    anyhow::anyhow!(
                        "Unknown preset '{preset_id}'. Run `shipapp ai presets` to list valid IDs."
                    )
                })?;
                let eff_id = id.unwrap_or_else(|| {
                    let base = p.id.replace('_', "-");
                    let mut n = 1usize;
                    loop {
                        let cand = format!("{base}-{n}");
                        if !cfg.accounts.iter().any(|a| a.id == cand) {
                            break cand;
                        }
                        n += 1;
                    }
                });
                p.to_account(eff_id, label, api_key.unwrap_or_default(), proxy)
            } else {
                let prov = provider
                    .as_deref()
                    .and_then(shipapp_ai::AiProviderKind::from_code)
                    .unwrap_or(shipapp_ai::AiProviderKind::OpenAiCompatible);
                let acc_tier = tier
                    .as_deref()
                    .and_then(shipapp_ai::AccountTier::from_code)
                    .unwrap_or(shipapp_ai::AccountTier::Free);
                let eff_id = id.unwrap_or_else(|| {
                    format!("{}-{}", prov.code(), cfg.accounts.len() + 1)
                });
                shipapp_ai::AiAccount {
                    id: eff_id.clone(),
                    label: label.unwrap_or(eff_id),
                    provider: prov,
                    tier: acc_tier,
                    api_key: api_key.unwrap_or_default(),
                    base_url: base_url.clone().unwrap_or_default(),
                    model: model.clone().unwrap_or_default(),
                    image_model: image_model.clone().unwrap_or_default(),
                    proxy_url: proxy,
                    enabled: true,
                    priority: acc_tier.default_priority(),
                    weight: 1,
                    cooldown_secs: 60,
                    rpm_limit: 0,
                    rpd_limit: 0,
                    quota: shipapp_ai::AccountQuota::default(),
                    notes: String::new(),
                }
            };
            if let Some(p_raw) = provider.as_deref()
                && let Some(p) = shipapp_ai::AiProviderKind::from_code(p_raw)
            {
                acc.provider = p;
            }
            if let Some(t_raw) = tier.as_deref()
                && let Some(t) = shipapp_ai::AccountTier::from_code(t_raw)
            {
                acc.tier = t;
            }
            if let Some(u) = base_url {
                acc.base_url = u;
            }
            if let Some(m) = model {
                acc.model = m;
            }
            if let Some(im) = image_model {
                acc.image_model = im;
            }
            if let Some(v) = rpm {
                acc.rpm_limit = v;
            }
            if let Some(v) = rpd {
                acc.rpd_limit = v;
            }
            if let Some(v) = monthly_req {
                acc.quota.monthly_request_limit = v;
            }
            if let Some(v) = tpm {
                acc.quota.tpm_limit = v;
            }
            if let Some(v) = tpd {
                acc.quota.tpd_limit = v;
            }
            if let Some(v) = monthly_tokens {
                acc.quota.monthly_token_limit = v;
            }
            if let Some(v) = daily_budget {
                acc.quota.daily_budget_usd = v;
            }
            if let Some(v) = monthly_budget {
                acc.quota.monthly_budget_usd = v;
            }
            if let Some(v) = price_in {
                acc.quota.cost_per_1m_input_usd = v;
            }
            if let Some(v) = price_out {
                acc.quota.cost_per_1m_output_usd = v;
            }
            if let Some(v) = price_img {
                acc.quota.cost_per_image_usd = v;
            }
            if let Some(v) = warn_pct {
                acc.quota.warn_threshold_pct = v;
            }
            if monitor_only {
                acc.quota.enforce_limits = false;
            }
            if let Some(v) = cooldown {
                acc.cooldown_secs = v;
            }
            if let Some(v) = priority {
                acc.priority = v;
            }
            if let Some(v) = weight {
                acc.weight = v;
            }
            if let Some(ref p) = acc.proxy_url {
                let lower = p.trim().to_ascii_lowercase();
                if lower.starts_with("socks") {
                    anyhow::bail!(
                        "SOCKS proxies are not supported without extra deps; use http:// or https:// proxy URLs."
                    );
                }
            }
            acc.normalize();
            let redacted = acc.redacted_json();
            if let Some(pos) = cfg.accounts.iter().position(|a| a.id == acc.id) {
                cfg.accounts[pos] = acc;
            } else {
                cfg.accounts.push(acc);
            }
            cfg.use_router = true;
            cfg.ensure_default_combo();
            let path = shipapp_ai::save_ai_config(&cfg)?;
            println!(
                "{}",
                serde_json::to_string_pretty(&serde_json::json!({
                    "saved_to": path.display().to_string(),
                    "router_enabled": cfg.use_router,
                    "account": redacted,
                }))?
            );
            Ok(())
        }
        AiCommands::AccountRemove { id } => {
            let mut cfg = cfg;
            let needle = id.trim().to_ascii_lowercase();
            let before = cfg.accounts.len();
            cfg.accounts.retain(|a| a.id != needle);
            for combo in &mut cfg.combo_models {
                combo.targets.retain(|t| t.account_id != needle);
            }
            if cfg.accounts.len() == before {
                anyhow::bail!("No account found with id '{needle}'");
            }
            let path = shipapp_ai::save_ai_config(&cfg)?;
            println!("Removed account '{needle}' and updated {}", path.display());
            Ok(())
        }
        AiCommands::Quotas { account } => {
            let router = shipapp_ai::AiRouter::with_shared_metrics(
                cfg,
                shipapp_ai::global_router_state().clone(),
            );
            let snap = router.quota_snapshot();
            if let Some(ref acc_id) = account {
                let needle = acc_id.trim().to_ascii_lowercase();
                let found = snap
                    .accounts
                    .iter()
                    .find(|a| a.id.eq_ignore_ascii_case(&needle))
                    .ok_or_else(|| anyhow::anyhow!("No account found with id '{needle}'"))?;
                println!("{}", serde_json::to_string_pretty(found)?);
            } else {
                println!("{}", serde_json::to_string_pretty(&snap)?);
            }
            Ok(())
        }
        AiCommands::QuotaSet {
            id,
            rpm,
            rpd,
            monthly_req,
            tpm,
            tpd,
            monthly_tokens,
            daily_budget,
            monthly_budget,
            price_in,
            price_out,
            price_img,
            warn_pct,
            enforce,
        } => {
            let mut cfg = cfg;
            let needle = id.trim().to_ascii_lowercase();
            let acc = cfg
                .accounts
                .iter_mut()
                .find(|a| a.id.eq_ignore_ascii_case(&needle))
                .ok_or_else(|| anyhow::anyhow!("No account found with id '{needle}'"))?;
            if let Some(v) = rpm {
                acc.rpm_limit = v;
            }
            if let Some(v) = rpd {
                acc.rpd_limit = v;
            }
            if let Some(v) = monthly_req {
                acc.quota.monthly_request_limit = v;
            }
            if let Some(v) = tpm {
                acc.quota.tpm_limit = v;
            }
            if let Some(v) = tpd {
                acc.quota.tpd_limit = v;
            }
            if let Some(v) = monthly_tokens {
                acc.quota.monthly_token_limit = v;
            }
            if let Some(v) = daily_budget {
                acc.quota.daily_budget_usd = v;
            }
            if let Some(v) = monthly_budget {
                acc.quota.monthly_budget_usd = v;
            }
            if let Some(v) = price_in {
                acc.quota.cost_per_1m_input_usd = v;
            }
            if let Some(v) = price_out {
                acc.quota.cost_per_1m_output_usd = v;
            }
            if let Some(v) = price_img {
                acc.quota.cost_per_image_usd = v;
            }
            if let Some(v) = warn_pct {
                acc.quota.warn_threshold_pct = v;
            }
            if let Some(v) = enforce {
                acc.quota.enforce_limits = v;
            }
            acc.normalize();
            let redacted = acc.redacted_json();
            let path = shipapp_ai::save_ai_config(&cfg)?;
            println!(
                "{}",
                serde_json::to_string_pretty(&serde_json::json!({
                    "saved_to": path.display().to_string(),
                    "account": redacted,
                }))?
            );
            Ok(())
        }
        AiCommands::QuotaReset { account, scope } => {
            let parsed_scope = shipapp_ai::QuotaResetScope::from_code(&scope).ok_or_else(|| {
                anyhow::anyhow!(
                    "Invalid scope '{scope}'. Use daily, monthly, all, or cooldowns."
                )
            })?;
            let router = shipapp_ai::AiRouter::with_shared_metrics(
                cfg,
                shipapp_ai::global_router_state().clone(),
            );
            router.reset_quota(account.as_deref(), parsed_scope);
            let snap = router.quota_snapshot();
            println!(
                "{}",
                serde_json::to_string_pretty(&serde_json::json!({
                    "ok": true,
                    "scope": parsed_scope.code(),
                    "account": account,
                    "quotas": snap,
                }))?
            );
            Ok(())
        }
        AiCommands::ProxyTest { proxy, target } => {
            let mut proxies: Vec<String> = Vec::new();
            if let Some(p) = proxy.map(|s| s.trim().to_string()).filter(|s| !s.is_empty()) {
                proxies.push(p);
            } else {
                for p in &cfg.proxy_pool {
                    let t = p.trim();
                    if !t.is_empty() && !proxies.iter().any(|x| x == t) {
                        proxies.push(t.to_string());
                    }
                }
                for acc in &cfg.accounts {
                    if let Some(ref p) = acc.proxy_url {
                        let t = p.trim();
                        if !t.is_empty() && !proxies.iter().any(|x| x == t) {
                            proxies.push(t.to_string());
                        }
                    }
                }
            }
            if proxies.is_empty() {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "tested": 0,
                        "results": [],
                        "message": "No proxies configured. Pass --proxy http://host:port or populate proxy_pool."
                    }))?
                );
                return Ok(());
            }
            let results = shipapp_ai::block_on(async {
                let mut out = Vec::with_capacity(proxies.len());
                for p in &proxies {
                    out.push(shipapp_ai::test_proxy_connectivity(p, target.as_deref()).await);
                }
                out
            });
            let ok_count = results.iter().filter(|r| r.ok).count();
            println!(
                "{}",
                serde_json::to_string_pretty(&serde_json::json!({
                    "tested": results.len(),
                    "healthy": ok_count,
                    "results": results,
                }))?
            );
            Ok(())
        }
        AiCommands::QuotaExport { out } => {
            let router = shipapp_ai::AiRouter::with_shared_metrics(
                cfg,
                shipapp_ai::global_router_state().clone(),
            );
            let snap = router.quota_snapshot();
            if let Some(parent) = out.parent()
                && !parent.as_os_str().is_empty()
            {
                std::fs::create_dir_all(parent)?;
            }
            let is_csv = out
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("csv"));
            let content = if is_csv {
                snap.to_csv()
            } else {
                serde_json::to_string_pretty(&snap)?
            };
            std::fs::write(&out, content)?;
            println!(
                "Exported quota snapshot ({} accounts, format: {}) to {}",
                snap.total_accounts,
                if is_csv { "csv" } else { "json" },
                out.display()
            );
            Ok(())
        }
        AiCommands::ComboSave {
            id,
            name,
            strategy,
            accounts,
            free_first,
            max_retries,
            activate,
        } => {
            let mut cfg = cfg;
            let strat = shipapp_ai::RoutingStrategy::from_code(&strategy).ok_or_else(|| {
                anyhow::anyhow!(
                    "Unknown strategy '{strategy}'. Use free_first_round_robin, round_robin, priority_failover, or least_used."
                )
            })?;
            let targets: Vec<shipapp_ai::ComboTarget> = accounts
                .as_deref()
                .map(|csv| {
                    csv.split(',')
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(|acc_id| shipapp_ai::ComboTarget {
                            account_id: acc_id.to_string(),
                            model_override: None,
                            weight: 1,
                        })
                        .collect()
                })
                .unwrap_or_default();
            let mut combo = shipapp_ai::ComboModel {
                id,
                name: name.unwrap_or_default(),
                strategy: strat,
                free_first,
                targets,
                max_failover_attempts: max_retries,
                enabled: true,
            };
            combo.normalize();
            let cid = combo.id.clone();
            if let Some(pos) = cfg.combo_models.iter().position(|c| c.id == cid) {
                cfg.combo_models[pos] = combo.clone();
            } else {
                cfg.combo_models.push(combo.clone());
            }
            if activate {
                cfg.active_combo_model = Some(cid);
                cfg.use_router = true;
            }
            let path = shipapp_ai::save_ai_config(&cfg)?;
            println!(
                "{}",
                serde_json::to_string_pretty(&serde_json::json!({
                    "saved_to": path.display().to_string(),
                    "combo": combo,
                    "active_combo_model": cfg.active_combo_model,
                }))?
            );
            Ok(())
        }
        AiCommands::ComboRemove { id } => {
            let mut cfg = cfg;
            let needle = id.trim().to_ascii_lowercase();
            let before = cfg.combo_models.len();
            cfg.combo_models.retain(|c| c.id != needle);
            if cfg.combo_models.len() == before {
                anyhow::bail!("No combo model found with id '{needle}'");
            }
            if cfg.active_combo_model.as_deref() == Some(needle.as_str()) {
                cfg.active_combo_model = cfg
                    .combo_models
                    .iter()
                    .find(|c| c.enabled)
                    .map(|c| c.id.clone());
            }
            let path = shipapp_ai::save_ai_config(&cfg)?;
            println!("Removed combo '{needle}' and updated {}", path.display());
            Ok(())
        }
        AiCommands::Serve {
            host,
            port,
            public_lan,
            model,
            api_key,
            require_auth,
            no_cors,
        } => {
            let mut cfg = cfg;
            if let Some(h) = host {
                cfg.gateway.bind_host = h;
            }
            if let Some(p) = port {
                cfg.gateway.port = p;
            }
            if public_lan {
                cfg.gateway.public_lan = true;
            }
            if let Some(m) = model {
                cfg.gateway.default_model = m;
            }
            if let Some(k) = api_key {
                cfg.gateway.api_key = k;
                cfg.gateway.require_auth = true;
            }
            if require_auth {
                cfg.gateway.require_auth = true;
            }
            if no_cors {
                cfg.gateway.allow_cors = false;
            }
            cfg.gateway.enabled = true;
            cfg.normalize();

            let handle = shipapp_ai::start_gateway_background(cfg.clone())?;
            let local_url = handle.local_base_url();
            println!("ShipApp Local AI Gateway running (OpenAI-compatible)");
            println!("  Local Base URL : {local_url}");
            if let Some(lan_url) = handle.lan_base_url() {
                println!("  LAN Base URL   : {lan_url}");
            }
            println!(
                "  Default Model  : {} | Auth: {} | CORS: {}",
                cfg.gateway.default_model,
                if cfg.gateway.require_auth && !cfg.gateway.api_key.is_empty() {
                    "Bearer token required"
                } else {
                    "open"
                },
                if cfg.gateway.allow_cors { "on" } else { "off" }
            );
            println!("  Endpoints      : /health, /v1/models, /v1/models/<id>, /v1/chat/completions, /v1/messages (Anthropic), /v1/images/generations, /v1/router/status, /v1/router/quotas, /v1/router/quotas/reset, /v1/router/logs");
            println!(
                "  Example        : curl {local_url}/chat/completions -H \"Content-Type: application/json\" -d '{{\"model\":\"{}\",\"messages\":[{{\"role\":\"user\",\"content\":\"Hello\"}}]}}'",
                cfg.gateway.default_model
            );
            println!("Press Ctrl+C to stop.");
            shipapp_ai::block_on(std::future::pending::<()>());
            #[allow(unreachable_code)]
            Ok(())
        }
    }
}

fn run_projects_cli(action: ProjectCommands) -> Result<()> {
    let format_versions = |proj: &ShipProject| -> serde_json::Value {
        let versions: Vec<serde_json::Value> = proj
            .versions
            .iter()
            .map(|v| {
                serde_json::json!({
                    "version": v.version,
                    "build_number": v.build_number,
                    "status": v.status.code(),
                    "notes": v.notes,
                    "apple_version_id": v.apple_version_id,
                    "play_track": v.play_track,
                    "active": v.version.eq_ignore_ascii_case(&proj.app_version),
                    "slide_count": v.snapshot.slides.len(),
                    "locale_count": v.snapshot.locales.len(),
                    "listing_count": v.snapshot.store_listings.len(),
                    "updated_at": v.updated_at,
                })
            })
            .collect();
        serde_json::json!({
            "app_name": proj.app_name,
            "bundle_id": proj.bundle_id,
            "active_version": proj.app_version,
            "active_build": proj.build_number,
            "version_count": versions.len(),
            "versions": versions,
        })
    };

    match action {
        ProjectCommands::List => {
            let ws = shipapp_core::load_workspace();
            let projects: Vec<serde_json::Value> = ws
                .sorted_projects()
                .into_iter()
                .map(|p| serde_json::to_value(p).unwrap_or_else(|_| serde_json::json!({ "id": p.id })))
                .collect();
            println!(
                "{}",
                serde_json::to_string_pretty(&serde_json::json!({
                    "total": projects.len(),
                    "last_active_project_id": ws.last_active_project_id,
                    "projects": projects,
                }))?
            );
            Ok(())
        }
        ProjectCommands::Create {
            name,
            bundle_id,
            version,
            build,
            locale,
            out,
        } => {
            let mut ws = shipapp_core::load_workspace();
            let rec = if let Some(path) = out {
                let proj = ShipProject::new_configured(
                    &name,
                    &bundle_id,
                    &version,
                    &build,
                    &locale,
                    shipapp_core::ProjectPlatformPreset::Both,
                    shipapp_core::ProjectInitTemplate::StarterCopy,
                );
                save_project(&path, &proj)?;
                ws.register_or_update_project(&path, &proj)
            } else {
                let root_dir = shipapp_core::managed_projects_dir().ok_or_else(|| {
                    anyhow::anyhow!("Could not resolve managed projects directory")
                })?;
                let (rec, _proj) = ws.create_managed_project(
                    &root_dir,
                    &name,
                    &bundle_id,
                    &version,
                    &build,
                    &locale,
                )?;
                rec
            };
            shipapp_core::save_workspace(&ws)?;
            println!(
                "{}",
                serde_json::to_string_pretty(&serde_json::json!({
                    "id": rec.id,
                    "app_name": rec.app_name,
                    "bundle_id": rec.bundle_id,
                    "path": rec.path,
                    "active_version": rec.active_version,
                    "active_build": rec.active_build,
                }))?
            );
            Ok(())
        }
        ProjectCommands::Versions { project } => {
            let proj = load_project(&project)?;
            let mut out = format_versions(&proj);
            out["project_path"] = serde_json::json!(project.display().to_string());
            println!("{}", serde_json::to_string_pretty(&out)?);
            Ok(())
        }
        ProjectCommands::NewVersion {
            project,
            version,
            build,
            notes,
            from,
        } => {
            let mut proj = load_project(&project)?;
            let (def_ver, def_build) = proj.suggest_next_version();
            let v_str = version
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or(&def_ver);
            let b_str = build
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or(&def_build);
            proj.create_version(
                v_str,
                b_str,
                notes.as_deref().unwrap_or(""),
                from.as_deref(),
            )?;
            save_project(&project, &proj)?;
            let mut ws = shipapp_core::load_workspace();
            ws.register_or_update_project(&project, &proj);
            shipapp_core::save_workspace(&ws)?;
            let mut out = format_versions(&proj);
            out["project_path"] = serde_json::json!(project.display().to_string());
            println!("{}", serde_json::to_string_pretty(&out)?);
            Ok(())
        }
        ProjectCommands::SwitchVersion { project, version } => {
            let mut proj = load_project(&project)?;
            proj.switch_version(&version)?;
            save_project(&project, &proj)?;
            let mut ws = shipapp_core::load_workspace();
            ws.register_or_update_project(&project, &proj);
            shipapp_core::save_workspace(&ws)?;
            let mut out = format_versions(&proj);
            out["project_path"] = serde_json::json!(project.display().to_string());
            println!("{}", serde_json::to_string_pretty(&out)?);
            Ok(())
        }
        ProjectCommands::SetStatus {
            project,
            version,
            status,
            notes,
            apple_version_id,
            play_track,
        } => {
            let parsed = shipapp_core::ReleaseStatus::from_code(status.trim()).ok_or_else(|| {
                anyhow::anyhow!(
                    "Invalid status '{}'. Expected one of: draft, in_review, released, archived",
                    status.trim()
                )
            })?;
            let mut proj = load_project(&project)?;
            proj.update_version_meta(
                &version,
                None,
                Some(parsed),
                notes.as_deref(),
                apple_version_id.map(Some),
                play_track.map(Some),
            )?;
            save_project(&project, &proj)?;
            let mut ws = shipapp_core::load_workspace();
            ws.register_or_update_project(&project, &proj);
            shipapp_core::save_workspace(&ws)?;
            let mut out = format_versions(&proj);
            out["project_path"] = serde_json::json!(project.display().to_string());
            println!("{}", serde_json::to_string_pretty(&out)?);
            Ok(())
        }
    }
}

fn launch_gui() {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(move |cx| {
            gpui_kit::init(cx);
            actions::bind_shortcuts(cx);
            Theme::change(ThemeMode::Dark, None, cx);

            let bounds = Bounds::centered(None, size(px(1440.0), px(900.0)), cx);
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(TitlebarOptions {
                        title: Some("ShipApp — App Store & Google Play Studio".into()),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                cx,
                |window, cx| cx.new(|cx| ShipAppView::new(window, cx)),
            )
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}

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
    /// Run the MCP (Model Context Protocol) stdio server for Google Play Console & Apple App Store Connect
    Mcp,
    /// Multi-provider AI utilities (ASO copy, 32-locale translation, design suggestion, image generation)
    Ai {
        #[command(subcommand)]
        action: Box<AiCommands>,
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
        Some(Commands::Mcp) => shipapp_mcp::run_stdio_blocking(),
        Some(Commands::Ai { action }) => run_ai_cli(*action),
        None => {
            launch_gui();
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

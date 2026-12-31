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
    },
    /// Validate a .shipapp.json project against 2026 App Store & Google Play rules
    Validate {
        /// Path to the .shipapp.json project file
        project: PathBuf,
        /// Output language (vi or en)
        #[arg(long, default_value = "vi")]
        lang: LangArg,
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
}

#[derive(Clone, Copy, ValueEnum)]
enum LangArg {
    Vi,
    En,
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
        Some(Commands::InitDemo { path }) => {
            let project = ShipProject::demo_project();
            save_project(&path, &project)?;
            println!("Created demo project: {}", path.display());
            Ok(())
        }
        Some(Commands::Validate { project, lang }) => {
            let ui_lang = match lang {
                LangArg::Vi => UiLang::Vi,
                LangArg::En => UiLang::En,
            };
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
        None => {
            launch_gui();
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

pub mod client;
pub mod config;
pub mod workflows;

use std::future::Future;
use std::sync::OnceLock;

pub use client::{AiClient, GeneratedImage, ImageAspect, extract_json_payload};
pub use config::{
    AiConfig, AiProviderKind, ai_config_path, load_ai_config_from_path, mask_secret,
    save_ai_config, save_ai_config_to_path,
};
pub use workflows::{
    AsoCopyRequest, AsoCopyResult, BannerCopyDraft, DesignSuggestRequest, DesignSuggestion,
    DraftedReply, GeneratedImageFile, ImageTargetKind, LocaleGeneratedImages, LocalePackEntry,
    LocaleTranslation, LocaleVisualBrief, LocalizedPackRequest, LocalizedPackResult,
    OptimizeMetadataRequest, PaletteSuggestion, ReviewInput, SlideCopyDraft, StoreListingDraft,
    TranslationResult, apply_aso_copy_to_project, apply_design_suggestion_to_project,
    apply_localized_pack_to_project, apply_translations_to_project, draft_review_replies,
    expand_locale_selector, generate_aso_copy, generate_localized_store_pack,
    generate_store_image, optimize_store_metadata, sanitize_store_listing, suggest_design_plan,
    translate_project_locales,
};

fn shared_runtime() -> &'static tokio::runtime::Runtime {
    static RT: OnceLock<tokio::runtime::Runtime> = OnceLock::new();
    RT.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .expect("Failed to initialize Tokio runtime for shipapp-ai")
    })
}

/// Executes an async AI request safely from synchronous CLI commands or GPUI background threads.
pub fn block_on<F: Future>(future: F) -> F::Output {
    shared_runtime().block_on(future)
}

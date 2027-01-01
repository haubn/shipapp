pub mod client;
pub mod config;
pub mod gateway;
pub mod quota;
pub mod router;
pub mod workflows;

use std::future::Future;
use std::sync::OnceLock;

pub use client::{
    AiClient, ChatMessage, ChatOptions, GeneratedImage, ImageAspect, ProviderRateLimitHeaders,
    ProxyCheckResult, TokenUsage, UpstreamError, extract_json_payload, parse_rate_limit_headers,
    test_proxy_connectivity,
};
pub use config::{
    AccountQuota, AccountTier, AiAccount, AiConfig, AiProviderKind, ComboModel, ComboTarget,
    FREE_PRESETS, FreeProviderPreset, LocalGatewayConfig, RoutingStrategy, ai_config_path,
    ai_quota_path, load_ai_config_from_path, mask_proxy_url, mask_secret, save_ai_config,
    save_ai_config_to_path,
};
pub use gateway::{
    GatewayHandle, detect_lan_ipv4, generate_gateway_token, start_gateway,
    start_gateway_background,
};
pub use quota::{
    AccountQuotaSnapshot, AccountQuotaUsage, QuotaAlertLevel, QuotaLedgerFile, QuotaResetScope,
    QuotaSummarySnapshot, civil_from_days, current_utc_period_keys, days_from_civil,
    evaluate_quota_status, format_duration_compact, load_quota_ledger, save_quota_ledger,
    seconds_until_next_utc_day, seconds_until_next_utc_month, utc_period_keys_at,
};
pub use router::{
    AccountHealthSnapshot, AiRouter, FailureKind, RoutedChatResult, RoutedImageResult,
    RouterRequestLogEntry, RouterStatusSnapshot, SharedRouterMetrics, classify_error,
    global_router, global_router_state,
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
            .worker_threads(4)
            .enable_all()
            .build()
            .expect("Failed to initialize Tokio runtime for shipapp-ai")
    })
}

/// Executes an async AI request safely from synchronous CLI commands or GPUI background threads.
pub fn block_on<F: Future>(future: F) -> F::Output {
    shared_runtime().block_on(future)
}

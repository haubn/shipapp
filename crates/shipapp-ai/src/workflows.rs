use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use shipapp_core::{
    BackgroundStyle, DecorationStyle, DesignTemplate, HexColor, LocaleEntry, LocalizedBannerText,
    LocalizedSlideText, LocalizedStoreListing, ShipProject, SlideLayout, find_store_locale,
    make_relative_if_possible,
};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::client::{AiClient, ImageAspect};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AsoCopyRequest {
    pub app_name: String,
    pub app_description: String,
    pub locale: String,
    pub slide_count: usize,
    pub tone: String,
    #[serde(default)]
    pub keywords_hint: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SlideCopyDraft {
    pub badge: String,
    pub headline: String,
    pub subtitle: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BannerCopyDraft {
    pub badge: String,
    pub headline: String,
    pub tagline: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StoreListingDraft {
    #[serde(default)]
    pub app_store_name: String,
    #[serde(default)]
    pub app_store_subtitle: String,
    #[serde(default)]
    pub app_store_keywords: String,
    #[serde(default)]
    pub app_store_promotional_text: String,
    #[serde(default)]
    pub app_store_description: String,
    #[serde(default)]
    pub app_store_whats_new: String,
    #[serde(default)]
    pub play_title: String,
    #[serde(default)]
    pub play_short_description: String,
    #[serde(default)]
    pub play_full_description: String,
}

impl StoreListingDraft {
    pub fn is_empty(&self) -> bool {
        self.app_store_name.trim().is_empty()
            && self.app_store_subtitle.trim().is_empty()
            && self.app_store_keywords.trim().is_empty()
            && self.app_store_promotional_text.trim().is_empty()
            && self.app_store_description.trim().is_empty()
            && self.app_store_whats_new.trim().is_empty()
            && self.play_title.trim().is_empty()
            && self.play_short_description.trim().is_empty()
            && self.play_full_description.trim().is_empty()
    }

    pub fn to_core_listing(&self) -> LocalizedStoreListing {
        LocalizedStoreListing {
            app_store_name: self.app_store_name.clone(),
            app_store_subtitle: self.app_store_subtitle.clone(),
            app_store_keywords: self.app_store_keywords.clone(),
            app_store_promotional_text: self.app_store_promotional_text.clone(),
            app_store_description: self.app_store_description.clone(),
            app_store_whats_new: self.app_store_whats_new.clone(),
            play_title: self.play_title.clone(),
            play_short_description: self.play_short_description.clone(),
            play_full_description: self.play_full_description.clone(),
        }
    }

    pub fn from_core_listing(src: &LocalizedStoreListing) -> Self {
        Self {
            app_store_name: src.app_store_name.clone(),
            app_store_subtitle: src.app_store_subtitle.clone(),
            app_store_keywords: src.app_store_keywords.clone(),
            app_store_promotional_text: src.app_store_promotional_text.clone(),
            app_store_description: src.app_store_description.clone(),
            app_store_whats_new: src.app_store_whats_new.clone(),
            play_title: src.play_title.clone(),
            play_short_description: src.play_short_description.clone(),
            play_full_description: src.play_full_description.clone(),
        }
    }
}

fn truncate_chars_clean(s: &str, max_chars: usize) -> String {
    let trimmed = s.trim();
    if trimmed.chars().count() <= max_chars {
        return trimmed.to_string();
    }
    let slice: String = trimmed.chars().take(max_chars).collect();
    if let Some((idx, _)) = slice
        .char_indices()
        .rev()
        .find(|(_, c)| c.is_whitespace())
        && slice[..idx].chars().count() >= max_chars / 2
    {
        return slice[..idx].trim_end().to_string();
    }
    slice.trim_end().to_string()
}

fn sanitize_apple_keywords(raw: &str) -> String {
    let mut seen: Vec<String> = Vec::new();
    let mut kept: Vec<String> = Vec::new();
    let mut total_chars = 0usize;
    for part in raw.split([',', '、', '，']) {
        let kw = part.trim();
        if kw.is_empty() {
            continue;
        }
        let key = kw.to_lowercase();
        if seen.contains(&key) {
            continue;
        }
        let sep = if kept.is_empty() { 0 } else { 1 };
        let kw_len = kw.chars().count();
        if total_chars + sep + kw_len > 100 {
            if kept.is_empty() {
                kept.push(truncate_chars_clean(kw, 100));
            }
            break;
        }
        total_chars += sep + kw_len;
        seen.push(key);
        kept.push(kw.to_string());
    }
    kept.join(",")
}

pub fn sanitize_store_listing(draft: &mut StoreListingDraft) {
    draft.app_store_name = truncate_chars_clean(&draft.app_store_name, 30);
    draft.app_store_subtitle = truncate_chars_clean(&draft.app_store_subtitle, 30);
    draft.app_store_keywords = sanitize_apple_keywords(&draft.app_store_keywords);
    draft.app_store_promotional_text = truncate_chars_clean(&draft.app_store_promotional_text, 170);
    draft.app_store_description = truncate_chars_clean(&draft.app_store_description, 4000);
    draft.app_store_whats_new = truncate_chars_clean(&draft.app_store_whats_new, 4000);
    draft.play_title = truncate_chars_clean(&draft.play_title, 30);
    draft.play_short_description = truncate_chars_clean(&draft.play_short_description, 80);
    draft.play_full_description = truncate_chars_clean(&draft.play_full_description, 4000);
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AsoCopyResult {
    pub slides: Vec<SlideCopyDraft>,
    pub feature_graphic: BannerCopyDraft,
    #[serde(default)]
    pub store_listing: StoreListingDraft,
}

pub async fn generate_aso_copy(
    client: &AiClient,
    req: &AsoCopyRequest,
) -> Result<AsoCopyResult> {
    let slide_count = req.slide_count.clamp(1, 10);
    let system = "You are a senior App Store & Google Play ASO/SEO copywriter. \
                  Return ONLY valid JSON matching the exact requested schema. \
                  Keep screenshot headlines punchy (2-6 words, optional single newline '\\n' for balanced wrap), \
                  badges crisp uppercase (1-3 words), subtitles concise (1 short sentence), \
                  maximize natural high-intent search keywords without stuffing, \
                  and strictly respect 2026 store limits (App Store name<=30, subtitle<=30, keywords<=100 comma-separated with no spaces after commas and no duplicate words, promotional_text<=170, description<=4000, whats_new<=4000; Google Play title<=30, short_description<=80, full_description<=4000).";
    let kw_line = req
        .keywords_hint
        .as_deref()
        .map(|k| format!("\nKeyword hints: {k}"))
        .unwrap_or_default();
    let user = format!(
        "Write SEO-optimized ASO screenshot copy, Feature Graphic copy, and store listing metadata in locale `{}`.\n\
         App name: {}\n\
         App description: {}\n\
         Brand tone: {}\n\
         Number of slides: {}{kw_line}\n\n\
         Return JSON with exact keys:\n\
         {{\n\
           \"slides\": [{{\"badge\":\"...\",\"headline\":\"...\",\"subtitle\":\"...\"}}],\n\
           \"feature_graphic\": {{\"badge\":\"...\",\"headline\":\"...\",\"tagline\":\"...\"}},\n\
           \"store_listing\": {{\n\
             \"app_store_name\":\"...\",\"app_store_subtitle\":\"...\",\"app_store_keywords\":\"...\",\n\
             \"app_store_promotional_text\":\"...\",\"app_store_description\":\"...\",\"app_store_whats_new\":\"...\",\n\
             \"play_title\":\"...\",\"play_short_description\":\"...\",\"play_full_description\":\"...\"\n\
           }}\n\
         }}",
        req.locale, req.app_name, req.app_description, req.tone, slide_count
    );
    let mut res: AsoCopyResult = client.chat_json(system, &user).await?;
    sanitize_store_listing(&mut res.store_listing);
    Ok(res)
}

pub fn apply_aso_copy_to_project(project: &mut ShipProject, locale: &str, result: &AsoCopyResult) {
    if !project.locales.iter().any(|l| l.code == locale) {
        let name = find_store_locale(locale)
            .map(|s| s.native_name.to_string())
            .unwrap_or_else(|| locale.to_string());
        project.locales.push(LocaleEntry {
            code: locale.to_string(),
            name,
        });
    }
    for (idx, draft) in result.slides.iter().enumerate() {
        if let Some(slide) = project.slides.get_mut(idx) {
            slide.texts.insert(
                locale.to_string(),
                LocalizedSlideText {
                    badge: draft.badge.clone(),
                    headline: draft.headline.clone(),
                    subtitle: draft.subtitle.clone(),
                },
            );
        }
    }
    project.feature_graphic.texts.insert(
        locale.to_string(),
        LocalizedBannerText {
            badge: result.feature_graphic.badge.clone(),
            headline: result.feature_graphic.headline.clone(),
            tagline: result.feature_graphic.tagline.clone(),
        },
    );
    if !result.store_listing.is_empty() {
        let mut clean = result.store_listing.clone();
        sanitize_store_listing(&mut clean);
        project
            .store_listings
            .insert(locale.to_string(), clean.to_core_listing());
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocaleTranslation {
    pub slides: Vec<SlideCopyDraft>,
    pub feature_graphic: BannerCopyDraft,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub store_listing: Option<StoreListingDraft>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslationResult {
    pub source_locale: String,
    pub translations: BTreeMap<String, LocaleTranslation>,
}

#[derive(Deserialize)]
struct BatchTranslationEnvelope {
    translations: BTreeMap<String, LocaleTranslation>,
}

pub fn expand_locale_selector(raw: &str, project: &ShipProject) -> Vec<String> {
    let trimmed = raw.trim();
    match trimmed.to_ascii_lowercase().replace('-', "_").as_str() {
        "project" | "" => project.locales.iter().map(|l| l.code.clone()).collect(),
        "global_top5" | "top5" => shipapp_core::LOCALE_PACK_GLOBAL_TOP5
            .iter()
            .map(|s| s.to_string())
            .collect(),
        "americas" => shipapp_core::LOCALE_PACK_AMERICAS
            .iter()
            .map(|s| s.to_string())
            .collect(),
        "sea" | "southeast_asia" => shipapp_core::LOCALE_PACK_SEA
            .iter()
            .map(|s| s.to_string())
            .collect(),
        "europe" => shipapp_core::LOCALE_PACK_EUROPE
            .iter()
            .map(|s| s.to_string())
            .collect(),
        "east_asia" => shipapp_core::LOCALE_PACK_EAST_ASIA
            .iter()
            .map(|s| s.to_string())
            .collect(),
        "all_32" | "all32" | "all" => shipapp_core::POPULAR_STORE_LOCALES
            .iter()
            .map(|s| s.code.to_string())
            .collect(),
        _ => trimmed
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToString::to_string)
            .collect(),
    }
}

pub async fn translate_project_locales(
    client: &AiClient,
    project: &ShipProject,
    source_locale: &str,
    target_locales: &[String],
) -> Result<TranslationResult> {
    let targets: Vec<String> = target_locales
        .iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case(source_locale))
        .collect();
    if targets.is_empty() {
        bail!("No target locales selected (target locales must differ from source locale '{source_locale}')");
    }

    let source_slides: Vec<SlideCopyDraft> = (0..project.slides.len())
        .map(|i| {
            let t = project.resolve_slide_text(i, source_locale);
            SlideCopyDraft {
                badge: t.badge,
                headline: t.headline,
                subtitle: t.subtitle,
            }
        })
        .collect();
    let fg = project.resolve_banner_text(source_locale);
    let source_fg = BannerCopyDraft {
        badge: fg.badge,
        headline: fg.headline,
        tagline: fg.tagline,
    };
    let source_listing = project
        .store_listing_for_locale(source_locale)
        .filter(|l| !l.is_empty())
        .map(StoreListingDraft::from_core_listing);
    let mut source_payload = json!({
        "app_name": project.app_name,
        "source_locale": source_locale,
        "slides": source_slides,
        "feature_graphic": source_fg,
    });
    if let Some(ref sl) = source_listing {
        source_payload["store_listing"] = serde_json::to_value(sl)?;
    }
    let source_json = serde_json::to_string_pretty(&source_payload)?;

    let system = "You are an expert mobile app localization & ASO/SEO translator for Apple App Store & Google Play. \
                  Adapt marketing copy idiomatically for each target locale (preserve line breaks '\\n' cleanly, keep copy punchy and compact so it fits screenshot frames, keep brand names intact). \
                  When store_listing is present, adapt keywords naturally for local search intent and strictly obey store limits (App Store name<=30, subtitle<=30, keywords<=100 comma-separated no spaces after commas, promotional_text<=170, description<=4000, whats_new<=4000; Google Play title<=30, short_description<=80, full_description<=4000). \
                  Return ONLY valid JSON matching the exact schema.";

    let mut combined: BTreeMap<String, LocaleTranslation> = BTreeMap::new();
    let store_listing_schema = if source_listing.is_some() {
        ",\n       \"store_listing\": {\"app_store_name\":\"...\",\"app_store_subtitle\":\"...\",\"app_store_keywords\":\"...\",\"app_store_promotional_text\":\"...\",\"app_store_description\":\"...\",\"app_store_whats_new\":\"...\",\"play_title\":\"...\",\"play_short_description\":\"...\",\"play_full_description\":\"...\"}"
    } else {
        ""
    };
    // Batch in groups of 4 locales to keep model output compact and reliable across all 32 locales.
    for chunk in targets.chunks(4) {
        let locale_descriptions: Vec<String> = chunk
            .iter()
            .map(|code| match find_store_locale(code) {
                Some(spec) => format!("`{}` ({})", code, spec.english_name),
                None => format!("`{code}`"),
            })
            .collect();
        let user = format!(
            "Translate the following app store screenshot, banner, and SEO listing copy into these locales: {}.\n\n\
             Source copy JSON:\n{source_json}\n\n\
             Return JSON with exact structure:\n\
             {{\n\
               \"translations\": {{\n\
                 \"<locale_code>\": {{\n\
                   \"slides\": [{{\"badge\":\"...\",\"headline\":\"...\",\"subtitle\":\"...\"}}],\n\
                   \"feature_graphic\": {{\"badge\":\"...\",\"headline\":\"...\",\"tagline\":\"...\"}}{store_listing_schema}\n\
                 }}\n\
               }}\n\
             }}",
            locale_descriptions.join(", ")
        );
        let env: BatchTranslationEnvelope = client.chat_json(system, &user).await?;
        for (loc_code, mut tr) in env.translations {
            if let Some(ref mut sl) = tr.store_listing {
                sanitize_store_listing(sl);
            }
            combined.insert(loc_code, tr);
        }
    }

    Ok(TranslationResult {
        source_locale: source_locale.to_string(),
        translations: combined,
    })
}

pub fn apply_translations_to_project(
    project: &mut ShipProject,
    result: &TranslationResult,
    add_missing_locales: bool,
) -> usize {
    let mut updated_count = 0usize;
    for (loc, tr) in &result.translations {
        let exists = project.locales.iter().any(|l| l.code == *loc);
        if !exists && add_missing_locales {
            let name = find_store_locale(loc)
                .map(|s| s.native_name.to_string())
                .unwrap_or_else(|| loc.clone());
            project.locales.push(LocaleEntry {
                code: loc.clone(),
                name,
            });
        }
        if !exists && !add_missing_locales {
            continue;
        }
        for (idx, slide_copy) in tr.slides.iter().enumerate() {
            if let Some(slide) = project.slides.get_mut(idx) {
                slide.texts.insert(
                    loc.clone(),
                    LocalizedSlideText {
                        badge: slide_copy.badge.clone(),
                        headline: slide_copy.headline.clone(),
                        subtitle: slide_copy.subtitle.clone(),
                    },
                );
            }
        }
        project.feature_graphic.texts.insert(
            loc.clone(),
            LocalizedBannerText {
                badge: tr.feature_graphic.badge.clone(),
                headline: tr.feature_graphic.headline.clone(),
                tagline: tr.feature_graphic.tagline.clone(),
            },
        );
        if let Some(ref sl) = tr.store_listing
            && !sl.is_empty()
        {
            let mut clean = sl.clone();
            sanitize_store_listing(&mut clean);
            project
                .store_listings
                .insert(loc.clone(), clean.to_core_listing());
        }
        updated_count += 1;
    }
    updated_count
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DesignSuggestRequest {
    pub app_name: String,
    pub app_description: String,
    pub slide_count: usize,
    #[serde(default)]
    pub prefer_dark: Option<bool>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PaletteSuggestion {
    #[serde(default)]
    pub primary_hex: String,
    #[serde(default)]
    pub secondary_hex: String,
    #[serde(default)]
    pub accent_hex: String,
    #[serde(default)]
    pub headline_hex: String,
    #[serde(default)]
    pub subtitle_hex: String,
    #[serde(default)]
    pub icon_bg_hex: String,
    #[serde(default)]
    pub icon_accent_hex: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DesignSuggestion {
    pub recommended_template_id: String,
    #[serde(default)]
    pub rationale: String,
    #[serde(default)]
    pub decoration: String,
    #[serde(default)]
    pub slide_layouts: Vec<String>,
    #[serde(default)]
    pub palette: PaletteSuggestion,
}

pub async fn suggest_design_plan(
    client: &AiClient,
    req: &DesignSuggestRequest,
    templates: &[DesignTemplate],
) -> Result<DesignSuggestion> {
    let catalog: Vec<String> = templates
        .iter()
        .filter(|t| !t.is_custom)
        .map(|t| {
            format!(
                "{} | {:?} | {} | {:?}",
                t.id,
                t.category,
                if t.is_light() { "light" } else { "dark" },
                t.layout
            )
        })
        .collect();
    let pref = match req.prefer_dark {
        Some(true) => "Prefer dark templates.",
        Some(false) => "Prefer light templates.",
        None => "Choose dark or light to best fit the app.",
    };
    let system = "You are a mobile app visual design director. \
                  Pick the single best template ID verbatim from the catalog, propose a cohesive high-contrast hex palette, \
                  a decoration style (none|dot_matrix|diagonal_stripes|concentric_rings|corner_orbs|bottom_wave|geometric_split|glow_grid), \
                  and varied per-slide layouts (text_top|text_bottom|device_only|tilted_left|tilted_right|split_left|split_right|hero_peek). \
                  Return ONLY valid JSON.";
    let user = format!(
        "App name: {}\nDescription: {}\nSlide count: {}\nPreference: {pref}\n\n\
         Catalog (id | category | tone | layout):\n{}\n\n\
         Return JSON with exact keys:\n\
         {{\n\
           \"recommended_template_id\": \"...\",\n\
           \"rationale\": \"...\",\n\
           \"decoration\": \"glow_grid\",\n\
           \"slide_layouts\": [\"text_top\", \"tilted_right\", ...],\n\
           \"palette\": {{\n\
             \"primary_hex\": \"#0D0C22\",\n\
             \"secondary_hex\": \"#7C3AED\",\n\
             \"accent_hex\": \"#0EA5E9\",\n\
             \"headline_hex\": \"#FFFFFF\",\n\
             \"subtitle_hex\": \"#E2E8F0\",\n\
             \"icon_bg_hex\": \"#1A1640\",\n\
             \"icon_accent_hex\": \"#7C3AED\"\n\
           }}\n\
         }}",
        req.app_name,
        req.app_description,
        req.slide_count.clamp(1, 10),
        catalog.join("\n")
    );
    client.chat_json(system, &user).await
}

fn parse_decoration(raw: &str) -> Option<DecorationStyle> {
    match raw.trim().to_ascii_lowercase().replace('-', "_").as_str() {
        "none" => Some(DecorationStyle::None),
        "dot_matrix" | "dots" => Some(DecorationStyle::DotMatrix),
        "diagonal_stripes" | "stripes" => Some(DecorationStyle::DiagonalStripes),
        "concentric_rings" | "rings" => Some(DecorationStyle::ConcentricRings),
        "corner_orbs" | "orbs" => Some(DecorationStyle::CornerOrbs),
        "bottom_wave" | "wave" => Some(DecorationStyle::BottomWave),
        "geometric_split" | "split" => Some(DecorationStyle::GeometricSplit),
        "glow_grid" | "grid" => Some(DecorationStyle::GlowGrid),
        _ => None,
    }
}

fn parse_layout(raw: &str) -> Option<SlideLayout> {
    match raw.trim().to_ascii_lowercase().replace('-', "_").as_str() {
        "text_top" => Some(SlideLayout::TextTop),
        "text_bottom" => Some(SlideLayout::TextBottom),
        "device_only" | "centered" => Some(SlideLayout::DeviceOnly),
        "tilted_left" | "tilt_left" => Some(SlideLayout::TiltedLeft),
        "tilted_right" | "tilt_right" => Some(SlideLayout::TiltedRight),
        "split_left" => Some(SlideLayout::SplitLeft),
        "split_right" => Some(SlideLayout::SplitRight),
        "hero_peek" => Some(SlideLayout::HeroPeek),
        _ => None,
    }
}

/// Applies the AI design recommendation cleanly and returns the template ID actually applied.
pub fn apply_design_suggestion_to_project(
    project: &mut ShipProject,
    suggestion: &DesignSuggestion,
    templates: &[DesignTemplate],
) -> String {
    let tpl = templates
        .iter()
        .find(|t| t.id == suggestion.recommended_template_id)
        .or_else(|| templates.first());
    let applied_id = if let Some(t) = tpl {
        t.apply_to_all(project);
        t.id.clone()
    } else {
        String::new()
    };

    let pal = &suggestion.palette;
    let p_col = HexColor::from_hex(&pal.primary_hex);
    let s_col = HexColor::from_hex(&pal.secondary_hex);
    let a_col = HexColor::from_hex(&pal.accent_hex);
    if let (Some(base), Some(glow1), Some(glow2)) = (p_col, s_col, a_col) {
        let style = BackgroundStyle::MeshGlow {
            base,
            glow_primary: glow1,
            glow_secondary: glow2,
            show_grid: suggestion.decoration.to_ascii_lowercase().contains("grid"),
        };
        for slide in &mut project.slides {
            slide.background = style.clone();
            slide.background_image_path = None;
        }
        project.feature_graphic.background = style;
        project.feature_graphic.background_image_path = None;
    }
    if let Some(h) = HexColor::from_hex(&pal.headline_hex) {
        for slide in &mut project.slides {
            slide.headline_color = h;
        }
        project.feature_graphic.headline_color = h;
    }
    if let Some(sub) = HexColor::from_hex(&pal.subtitle_hex) {
        for slide in &mut project.slides {
            slide.subtitle_color = sub;
        }
        project.feature_graphic.tagline_color = sub;
    }
    if let Some(deco) = parse_decoration(&suggestion.decoration) {
        for slide in &mut project.slides {
            slide.decoration = deco;
        }
    }
    for (idx, layout_name) in suggestion.slide_layouts.iter().enumerate() {
        if let (Some(slide), Some(layout)) = (project.slides.get_mut(idx), parse_layout(layout_name))
        {
            slide.layout = layout;
        }
    }
    if let Some(ibg) = HexColor::from_hex(&pal.icon_bg_hex) {
        project.icon.background_color = ibg;
    }
    if let Some(iacc) = HexColor::from_hex(&pal.icon_accent_hex) {
        project.icon.monogram_accent = iacc;
    }
    applied_id
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageTargetKind {
    SlideBackground,
    FeatureGraphicBackground,
    AppIcon,
}

impl ImageTargetKind {
    pub fn from_code(raw: &str) -> Result<Self> {
        match raw.trim().to_ascii_lowercase().replace('_', "-").as_str() {
            "slide-bg" | "slide" | "screenshot-bg" => Ok(Self::SlideBackground),
            "feature-bg" | "feature" | "banner" => Ok(Self::FeatureGraphicBackground),
            "icon" | "app-icon" => Ok(Self::AppIcon),
            other => bail!("Invalid image target '{other}' (expected slide-bg, feature-bg, or icon)"),
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::SlideBackground => "slide_bg",
            Self::FeatureGraphicBackground => "feature_bg",
            Self::AppIcon => "icon",
        }
    }

    pub fn aspect(self) -> ImageAspect {
        match self {
            Self::SlideBackground => ImageAspect::Portrait9x16,
            Self::FeatureGraphicBackground => ImageAspect::Landscape16x9,
            Self::AppIcon => ImageAspect::Square1x1,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratedImageFile {
    pub target: String,
    pub path: String,
    pub bytes: usize,
    pub mime_type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revised_prompt: Option<String>,
}

pub async fn generate_store_image(
    client: &AiClient,
    target: ImageTargetKind,
    user_prompt: &str,
    output_path: &Path,
) -> Result<GeneratedImageFile> {
    let prompt_clean = user_prompt.trim();
    if prompt_clean.is_empty() {
        bail!("Image prompt cannot be empty");
    }
    let enhanced = match target {
        ImageTargetKind::SlideBackground => format!(
            "Abstract modern App Store screenshot background backdrop, smooth gradients and soft ambient lighting, generous clean negative space in the upper area for readable headline text, NO text, NO letters, NO phone mockups, NO watermarks. Style brief: {prompt_clean}"
        ),
        ImageTargetKind::FeatureGraphicBackground => format!(
            "Wide horizontal Google Play Feature Graphic background artwork (16:9), balanced ambient depth keeping the central safe zone clean and uncluttered for text and app icon overlay, NO text, NO letters, NO logos, NO watermarks. Style brief: {prompt_clean}"
        ),
        ImageTargetKind::AppIcon => format!(
            "Minimalist flat-to-subtle-3D mobile app icon artwork, centered bold geometric emblem on a rich solid or gradient full-bleed square canvas, crisp silhouette legible at 48x48px, NO text, NO words, NO rounded border frame, NO drop shadow border. Concept: {prompt_clean}"
        ),
    };
    let generated = client.generate_image(&enhanced, target.aspect()).await?;
    if let Some(parent) = output_path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).with_context(|| {
            format!("Failed to create output directory {}", parent.display())
        })?;
    }
    fs::write(output_path, &generated.bytes)
        .with_context(|| format!("Failed to write AI image to {}", output_path.display()))?;
    let abs: PathBuf = output_path
        .canonicalize()
        .unwrap_or_else(|_| output_path.to_path_buf());
    Ok(GeneratedImageFile {
        target: target.code().to_string(),
        path: abs.display().to_string(),
        bytes: generated.bytes.len(),
        mime_type: generated.mime_type,
        revised_prompt: generated.revised_prompt,
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewInput {
    pub review_id: String,
    #[serde(default)]
    pub rating: Option<u8>,
    #[serde(default)]
    pub author: Option<String>,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DraftedReply {
    pub review_id: String,
    #[serde(default)]
    pub language: String,
    pub category: String,
    pub reply_text: String,
}

#[derive(Deserialize)]
struct ReviewRepliesEnvelope {
    replies: Vec<DraftedReply>,
}

pub async fn draft_review_replies(
    client: &AiClient,
    platform: &str,
    app_name: &str,
    tone: &str,
    reviews: &[ReviewInput],
) -> Result<Vec<DraftedReply>> {
    if reviews.is_empty() {
        return Ok(Vec::new());
    }
    let is_play = platform.to_ascii_lowercase().contains("play")
        || platform.to_ascii_lowercase().contains("android");
    let char_rule = if is_play {
        "CRITICAL: Every reply_text MUST be <= 350 characters (Google Play limit)."
    } else {
        "Keep every reply_text concise, empathetic, and <= 600 characters."
    };
    let system = format!(
        "You are a customer support lead for the mobile app `{app_name}`. \
         Classify each user review (bug|feature_request|praise|billing|other) and draft a warm, helpful reply in the SAME language as the review. \
         {char_rule} Do not make false promises or reveal private information. Return ONLY valid JSON."
    );
    let user = format!(
        "Tone: {tone}\nPlatform: {platform}\nReviews:\n{}\n\n\
         Return JSON:\n\
         {{\"replies\":[{{\"review_id\":\"...\",\"language\":\"...\",\"category\":\"...\",\"reply_text\":\"...\"}}]}}",
        serde_json::to_string_pretty(reviews)?
    );
    let mut env: ReviewRepliesEnvelope = client.chat_json(&system, &user).await?;
    if is_play {
        for r in &mut env.replies {
            if r.reply_text.chars().count() > 350 {
                let mut trimmed: String = r.reply_text.chars().take(347).collect();
                trimmed.push_str("...");
                r.reply_text = trimmed;
            }
        }
    }
    Ok(env.replies)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptimizeMetadataRequest {
    pub platform: String,
    pub locale: String,
    pub app_name: String,
    #[serde(default)]
    pub current_metadata: Value,
    #[serde(default)]
    pub goals: Option<String>,
}

pub async fn optimize_store_metadata(
    client: &AiClient,
    req: &OptimizeMetadataRequest,
) -> Result<Value> {
    let is_play = req.platform.to_ascii_lowercase().contains("play")
        || req.platform.to_ascii_lowercase().contains("android");
    let limits = if is_play {
        "Google Play limits: title <= 30 chars, short_description <= 80 chars, full_description <= 4000 chars."
    } else {
        "Apple App Store limits: name <= 30 chars, subtitle <= 30 chars, keywords <= 100 chars (comma-separated, no spaces after commas), promotional_text <= 170 chars, description <= 4000 chars."
    };
    let system = format!(
        "You are an App Store Optimization (ASO) specialist. \
         Optimize the listing metadata for maximum conversion and search visibility while strictly obeying: {limits} \
         Return ONLY valid JSON with `optimized`, `recommendations` (string array), and `char_counts` (object)."
    );
    let user = format!(
        "Platform: {}\nLocale: {}\nApp name: {}\nGoals: {}\nCurrent metadata:\n{}\n\n\
         Return JSON with keys: `optimized`, `recommendations`, `char_counts`.",
        req.platform,
        req.locale,
        req.app_name,
        req.goals.as_deref().unwrap_or("Improve conversion and keyword reach"),
        serde_json::to_string_pretty(&req.current_metadata)?
    );
    client.chat_json(&system, &user).await
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalizedPackRequest {
    pub app_name: String,
    pub app_description: String,
    pub locales: Vec<String>,
    pub slide_count: usize,
    pub tone: String,
    #[serde(default)]
    pub keywords_hint: Option<String>,
    #[serde(default)]
    pub whats_new_hint: Option<String>,
    #[serde(default)]
    pub generate_images: bool,
    #[serde(default)]
    pub image_style_hint: Option<String>,
    #[serde(default)]
    pub image_targets: Vec<String>,
    #[serde(default)]
    pub slide_indices: Vec<usize>,
    #[serde(default = "default_true")]
    pub apply_slide_bg_to_all_slides: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LocaleVisualBrief {
    #[serde(default)]
    pub slide_bg_prompt: String,
    #[serde(default)]
    pub feature_bg_prompt: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LocaleGeneratedImages {
    #[serde(default)]
    pub slide_backgrounds: BTreeMap<usize, GeneratedImageFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub feature_background: Option<GeneratedImageFile>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalePackEntry {
    #[serde(default)]
    pub slides: Vec<SlideCopyDraft>,
    #[serde(default)]
    pub feature_graphic: BannerCopyDraft,
    #[serde(default)]
    pub store_listing: StoreListingDraft,
    #[serde(default)]
    pub visual_brief: LocaleVisualBrief,
    #[serde(default)]
    pub generated_images: LocaleGeneratedImages,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LocalizedPackResult {
    pub locales: BTreeMap<String, LocalePackEntry>,
}

#[derive(Deserialize)]
struct LocalizedPackEnvelope {
    locales: BTreeMap<String, LocalePackEntry>,
}

fn sanitize_locale_dir(loc: &str) -> String {
    let s: String = loc
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if s.is_empty() {
        "default".to_string()
    } else {
        s
    }
}

pub async fn generate_localized_store_pack(
    client: &AiClient,
    req: &LocalizedPackRequest,
    assets_dir: Option<&Path>,
) -> Result<LocalizedPackResult> {
    let mut locales: Vec<String> = Vec::new();
    for raw in &req.locales {
        let trimmed = raw.trim();
        if !trimmed.is_empty() && !locales.iter().any(|x| x.eq_ignore_ascii_case(trimmed)) {
            locales.push(trimmed.to_string());
        }
    }
    if locales.is_empty() {
        bail!("At least one target locale is required for generate_localized_store_pack");
    }

    let slide_count = req.slide_count.clamp(1, 10);
    let kw_line = req
        .keywords_hint
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|k| format!("\nKeyword hints: {k}"))
        .unwrap_or_default();
    let wn_line = req
        .whats_new_hint
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|w| format!("\nRelease notes / What's New hint: {w}"))
        .unwrap_or_default();

    let system = "You are a principal App Store Optimization (ASO/SEO) strategist and creative director. \
                  For each requested locale, write native high-converting store copy and SEO metadata directly in that language (never literal word-for-word translation), \
                  plus a culturally tailored English visual_brief describing abstract, text-free background artwork matching that market's aesthetic preferences. \
                  Strictly obey 2026 store limits: App Store name<=30, subtitle<=30, keywords<=100 (comma-separated, NO spaces after commas, NO duplicates), promotional_text<=170, description<=4000, whats_new<=4000; Google Play title<=30, short_description<=80, full_description<=4000. \
                  Return ONLY valid JSON matching the exact schema.";

    let mut combined: BTreeMap<String, LocalePackEntry> = BTreeMap::new();
    // Batch 2 locales per request so SEO full descriptions + visual briefs stay complete.
    for chunk in locales.chunks(2) {
        let loc_desc: Vec<String> = chunk
            .iter()
            .map(|code| match find_store_locale(code) {
                Some(spec) => format!("`{}` ({})", code, spec.english_name),
                None => format!("`{code}`"),
            })
            .collect();
        let user = format!(
            "Create localized SEO store listings, screenshot copy, Feature Graphic copy, and text-free visual briefs for locales: {}.\n\
             App name: {}\n\
             App description: {}\n\
             Brand tone: {}\n\
             Number of slides: {}{kw_line}{wn_line}\n\n\
             Return JSON with exact keys:\n\
             {{\n\
               \"locales\": {{\n\
                 \"<locale_code>\": {{\n\
                   \"slides\": [{{\"badge\":\"...\",\"headline\":\"...\",\"subtitle\":\"...\"}}],\n\
                   \"feature_graphic\": {{\"badge\":\"...\",\"headline\":\"...\",\"tagline\":\"...\"}},\n\
                   \"store_listing\": {{\n\
                     \"app_store_name\":\"...\",\"app_store_subtitle\":\"...\",\"app_store_keywords\":\"...\",\n\
                     \"app_store_promotional_text\":\"...\",\"app_store_description\":\"...\",\"app_store_whats_new\":\"...\",\n\
                     \"play_title\":\"...\",\"play_short_description\":\"...\",\"play_full_description\":\"...\"\n\
                   }},\n\
                   \"visual_brief\": {{\n\
                     \"slide_bg_prompt\":\"English prompt for abstract portrait backdrop, no text\",\n\
                     \"feature_bg_prompt\":\"English prompt for abstract wide 16:9 banner backdrop, no text\"\n\
                   }}\n\
                 }}\n\
               }}\n\
             }}",
            loc_desc.join(", "),
            req.app_name,
            req.app_description,
            req.tone,
            slide_count
        );
        let env: LocalizedPackEnvelope = client.chat_json(system, &user).await?;
        for (code, mut entry) in env.locales {
            sanitize_store_listing(&mut entry.store_listing);
            combined.insert(code, entry);
        }
    }

    if req.generate_images {
        let root = assets_dir.unwrap_or_else(|| Path::new("."));
        let want_slide_bg = req.image_targets.is_empty()
            || req.image_targets.iter().any(|t| {
                matches!(
                    t.trim().to_ascii_lowercase().replace('-', "_").as_str(),
                    "slide_bg" | "slide" | "screenshot_bg"
                )
            });
        let want_feature_bg = req.image_targets.is_empty()
            || req.image_targets.iter().any(|t| {
                matches!(
                    t.trim().to_ascii_lowercase().replace('-', "_").as_str(),
                    "feature_bg" | "feature" | "banner"
                )
            });
        let slide_indices: Vec<usize> = if req.slide_indices.is_empty() {
            vec![0]
        } else {
            req.slide_indices
                .iter()
                .copied()
                .filter(|&idx| idx < slide_count)
                .collect()
        };
        let style_suffix = req
            .image_style_hint
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| format!(" Additional style guidance: {s}"))
            .unwrap_or_default();

        for (loc, entry) in &mut combined {
            let loc_dir = root.join("ai_assets").join(sanitize_locale_dir(loc));
            if want_slide_bg {
                let base_prompt = if entry.visual_brief.slide_bg_prompt.trim().is_empty() {
                    format!(
                        "Modern abstract mobile app backdrop tailored for {} audience, clean gradient depth for {}",
                        loc, req.app_name
                    )
                } else {
                    entry.visual_brief.slide_bg_prompt.trim().to_string()
                };
                let full_prompt = format!("{base_prompt}{style_suffix}");
                for &idx in &slide_indices {
                    let out_path = loc_dir.join(format!("slide_{}_bg.png", idx + 1));
                    let file = generate_store_image(
                        client,
                        ImageTargetKind::SlideBackground,
                        &full_prompt,
                        &out_path,
                    )
                    .await?;
                    entry.generated_images.slide_backgrounds.insert(idx, file);
                }
            }
            if want_feature_bg {
                let base_prompt = if entry.visual_brief.feature_bg_prompt.trim().is_empty() {
                    format!(
                        "Wide modern abstract app store banner artwork tailored for {} audience for {}",
                        loc, req.app_name
                    )
                } else {
                    entry.visual_brief.feature_bg_prompt.trim().to_string()
                };
                let full_prompt = format!("{base_prompt}{style_suffix}");
                let out_path = loc_dir.join("feature_bg.png");
                let file = generate_store_image(
                    client,
                    ImageTargetKind::FeatureGraphicBackground,
                    &full_prompt,
                    &out_path,
                )
                .await?;
                entry.generated_images.feature_background = Some(file);
            }
        }
    }

    Ok(LocalizedPackResult { locales: combined })
}

pub fn apply_localized_pack_to_project(
    project: &mut ShipProject,
    result: &LocalizedPackResult,
    project_dir: Option<&Path>,
    apply_slide_bg_to_all_slides: bool,
) -> usize {
    let mut updated = 0usize;
    for (loc, entry) in &result.locales {
        if !project.locales.iter().any(|l| l.code == *loc) {
            let name = find_store_locale(loc)
                .map(|s| s.native_name.to_string())
                .unwrap_or_else(|| loc.clone());
            project.locales.push(LocaleEntry {
                code: loc.clone(),
                name,
            });
        }
        for (idx, draft) in entry.slides.iter().enumerate() {
            if let Some(slide) = project.slides.get_mut(idx) {
                slide.texts.insert(
                    loc.clone(),
                    LocalizedSlideText {
                        badge: draft.badge.clone(),
                        headline: draft.headline.clone(),
                        subtitle: draft.subtitle.clone(),
                    },
                );
            }
        }
        if !entry.feature_graphic.headline.trim().is_empty()
            || !entry.feature_graphic.tagline.trim().is_empty()
            || !entry.feature_graphic.badge.trim().is_empty()
        {
            project.feature_graphic.texts.insert(
                loc.clone(),
                LocalizedBannerText {
                    badge: entry.feature_graphic.badge.clone(),
                    headline: entry.feature_graphic.headline.clone(),
                    tagline: entry.feature_graphic.tagline.clone(),
                },
            );
        }
        if !entry.store_listing.is_empty() {
            let mut clean = entry.store_listing.clone();
            sanitize_store_listing(&mut clean);
            project
                .store_listings
                .insert(loc.clone(), clean.to_core_listing());
        }
        if entry.generated_images.slide_backgrounds.len() == 1 && apply_slide_bg_to_all_slides {
            if let Some(only) = entry.generated_images.slide_backgrounds.values().next() {
                let stored = make_relative_if_possible(Path::new(&only.path), project_dir);
                for slide in &mut project.slides {
                    slide
                        .localized_background_images
                        .insert(loc.clone(), stored.clone());
                }
            }
        } else {
            for (&idx, img) in &entry.generated_images.slide_backgrounds {
                if let Some(slide) = project.slides.get_mut(idx) {
                    let stored = make_relative_if_possible(Path::new(&img.path), project_dir);
                    slide
                        .localized_background_images
                        .insert(loc.clone(), stored);
                }
            }
        }
        if let Some(ref fg_img) = entry.generated_images.feature_background {
            let stored = make_relative_if_possible(Path::new(&fg_img.path), project_dir);
            project
                .feature_graphic
                .localized_background_images
                .insert(loc.clone(), stored);
        }
        updated += 1;
    }
    updated
}


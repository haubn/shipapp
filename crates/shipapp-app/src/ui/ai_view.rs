use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Input, Textarea};
use gpui_kit::component::{ActiveTheme, Disableable, Sizable};
use gpui_kit::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder, px, rgb, rgba,
};
use shipapp_ai::AiProviderKind;
use shipapp_core::UiLang;

use crate::ui::ShipAppView;
use crate::ui::helpers::{
    accent_violet, accent_violet_soft, accent_violet_text, badge_tag, field_label, pill_chip,
    section_card, section_header, ui_icon,
};

const TONES: &[(&str, &str)] = &[
    ("Professional", "Chuyên nghiệp"),
    ("Playful", "Vui nhộn"),
    ("Minimal", "Tối giản"),
    ("Bold", "Mạnh mẽ"),
];

const TRANSLATE_PACKS: &[(&str, &str)] = &[
    ("Project", "Dự án"),
    ("Global Top 5", "Top 5"),
    ("Americas", "Châu Mỹ"),
    ("Europe", "Châu Âu"),
    ("East Asia", "Đông Á"),
    ("SEA", "Đông Nam Á"),
    ("All 32", "Tất cả 32"),
];

fn pick<'a>(lang: UiLang, en: &'a str, vi: &'a str) -> &'a str {
    lang.pick(vi, en)
}

pub fn render_ai_view(view: &ShipAppView, cx: &mut Context<ShipAppView>) -> impl IntoElement {
    let t = cx.theme();
    let dark = view.dark_mode;
    let lang = view.ui_lang;
    let busy = view.ai_busy;
    let cur_provider = view.ai_config.provider;
    let cur_img_provider = view.ai_config.image_provider;
    let key_hint = shipapp_ai::mask_secret(&view.ai_config.api_key);
    let ai_ready = view.ai_config.is_ready();
    let img_ready = view.ai_config.is_image_ready();
    let active_loc = view.project.active_locale.clone();
    let has_slide_bg = view
        .project
        .slides
        .get(view.selected_slide)
        .is_some_and(|s| {
            s.localized_background_images
                .get(&active_loc)
                .is_some_and(|p| !p.trim().is_empty())
                || s.background_image_path.is_some()
        });
    let has_fg_bg = view
        .project
        .feature_graphic
        .localized_background_images
        .get(&active_loc)
        .is_some_and(|p| !p.trim().is_empty())
        || view.project.feature_graphic.background_image_path.is_some();
    let seo_summary_badge = view
        .project
        .store_listing_for_locale(&active_loc)
        .filter(|l| !l.is_empty())
        .map(|l| {
            format!(
                "Play {}/30 • Short {}/80 • iOS KW {}/100",
                l.play_title.chars().count(),
                l.play_short_description.chars().count(),
                l.app_store_keywords.chars().count()
            )
        });

    let border_col = t.border;
    let muted_fg = t.muted_foreground;
    let fg_col = t.foreground;
    let bg_col = t.background;
    let sec_bg = t.secondary;

    // ------------------------------------------------------------------
    // Left Column: AI Provider Settings & App Brief
    // ------------------------------------------------------------------
    let provider_chips = AiProviderKind::ALL.iter().map(|&kind| {
        let active = cur_provider == kind;
        pill_chip(
            format!("ai-prov-{}", kind.code()),
            kind.label(),
            active,
            dark,
            cx,
        )
        .on_click(cx.listener(move |this, _, window, cx| {
            this.set_ai_provider(kind, window, cx);
        }))
    });

    let img_override_chips = [
        (None, pick(lang, "Same", "Theo chính")),
        (Some(AiProviderKind::OpenAi), "OpenAI"),
        (Some(AiProviderKind::Gemini), "Gemini"),
    ]
    .into_iter()
    .map(|(opt, label)| {
        let active = cur_img_provider == opt;
        let id = match opt {
            None => "ai-img-prov-same".to_string(),
            Some(p) => format!("ai-img-prov-{}", p.code()),
        };
        pill_chip(id, label, active, dark, cx).on_click(cx.listener(move |this, _, window, cx| {
            this.set_ai_image_provider(opt, window, cx);
        }))
    });

    let tone_chips = TONES.iter().map(|&(en, vi)| {
        let active = view.ai_tone == en;
        let tone_val = en.to_string();
        pill_chip(
            format!("ai-tone-{en}"),
            pick(lang, en, vi),
            active,
            dark,
            cx,
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            this.ai_tone = tone_val.clone();
            cx.notify();
        }))
    });

    let left_col = div()
        .id("ai-left-panel")
        .w(px(390.0))
        .flex_shrink_0()
        .h_full()
        .overflow_y_scroll()
        .border_r_1()
        .border_color(border_col)
        .bg(t.sidebar)
        .p_3p5()
        .flex()
        .flex_col()
        .gap_3()
        // Settings card
        .child(
            section_card(cx)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(section_header(
                            "icons/settings.svg",
                            pick(lang, "AI Provider Settings", "Cài đặt AI Provider"),
                            cx,
                        ))
                        .child(badge_tag(
                            if ai_ready {
                                pick(lang, "READY", "SẴN SÀNG")
                            } else {
                                pick(lang, "NO KEY", "THIẾU KEY")
                            },
                            if ai_ready {
                                rgba(0x10b98126).into()
                            } else {
                                rgba(0xf59e0b26).into()
                            },
                            if ai_ready {
                                rgb(0x34d399).into()
                            } else {
                                rgb(0xfbbf24).into()
                            },
                        )),
                )
                .child(field_label(pick(lang, "Provider", "Nhà cung cấp"), cx))
                .child(div().flex().flex_wrap().gap_1p5().children(provider_chips))
                .when(cur_provider.requires_api_key(), |d| {
                    d.child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(field_label("API Key", cx))
                            .when_some(key_hint.clone(), |row, hint| {
                                row.child(
                                    div()
                                        .text_size(px(10.0))
                                        .text_color(muted_fg)
                                        .child(hint),
                                )
                            }),
                    )
                    .child(Input::new(&view.ai_api_key_input).small().mask_toggle())
                })
                .child(field_label("Base URL", cx))
                .child(Input::new(&view.ai_base_url_input).small())
                .child(field_label(pick(lang, "Model", "Mô hình"), cx))
                .child(Input::new(&view.ai_model_input).small())
                .child(
                    div()
                        .h(px(1.0))
                        .w_full()
                        .bg(border_col.opacity(0.6))
                        .my_0p5(),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(field_label(
                            pick(lang, "Image Provider Override", "Provider tạo ảnh"),
                            cx,
                        ))
                        .child(badge_tag(
                            if img_ready {
                                pick(lang, "IMG OK", "ẢNH OK")
                            } else {
                                pick(lang, "TEXT ONLY", "CHỈ TEXT")
                            },
                            if img_ready {
                                rgba(0x10b98120).into()
                            } else {
                                rgba(0x64748b28).into()
                            },
                            if img_ready {
                                rgb(0x34d399).into()
                            } else {
                                muted_fg
                            },
                        )),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_1p5()
                        .children(img_override_chips),
                )
                .child(field_label(pick(lang, "Image Model", "Mô hình ảnh"), cx))
                .child(Input::new(&view.ai_image_model_input).small())
                .when(cur_img_provider.is_some(), |d| {
                    d.child(field_label(
                        pick(lang, "Image API Key (optional)", "Image API Key (tùy chọn)"),
                        cx,
                    ))
                    .child(Input::new(&view.ai_image_api_key_input).small().mask_toggle())
                })
                .child(
                    div()
                        .text_size(px(10.0))
                        .text_color(muted_fg)
                        .child(pick(
                            lang,
                            "Stored locally in ai_config.json (0600). Never saved in .shipapp.json.",
                            "Lưu cục bộ tại ai_config.json (0600). Không bao giờ lưu vào .shipapp.json.",
                        )),
                )
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .pt_1()
                        .child(
                            div().flex_1().child(
                                Button::new("btn-ai-save-cfg")
                                    .primary()
                                    .small()
                                    .w_full()
                                    .label(pick(lang, "Save Settings", "Lưu cấu hình"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.save_ai_settings(cx);
                                    })),
                            ),
                        )
                        .child(
                            div().flex_1().child(
                                Button::new("btn-ai-test-cfg")
                                    .outline()
                                    .small()
                                    .w_full()
                                    .disabled(busy)
                                    .label(pick(lang, "Test Connection", "Kiểm tra kết nối"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.test_ai_connection(cx);
                                    })),
                            ),
                        ),
                ),
        )
        // App Brief card
        .child(
            section_card(cx)
                .child(section_header(
                    "icons/sparkles.svg",
                    pick(lang, "App Brief", "Mô tả ứng dụng"),
                    cx,
                ))
                .child(field_label(
                    pick(lang, "What does your app do?", "Ứng dụng của bạn làm gì?"),
                    cx,
                ))
                .child(Textarea::new(&view.ai_app_desc_input).small())
                .child(field_label(pick(lang, "Brand Tone", "Giọng điệu"), cx))
                .child(div().flex().flex_wrap().gap_1p5().children(tone_chips)),
        );

    // ------------------------------------------------------------------
    // Right Column: 4 AI Action Cards + Live Output Preview
    // ------------------------------------------------------------------
    let translate_chips = TRANSLATE_PACKS.iter().enumerate().map(|(idx, &(en, vi))| {
        let active = view.ai_translate_pack == idx;
        pill_chip(format!("ai-tr-pack-{idx}"), pick(lang, en, vi), active, dark, cx).on_click(
            cx.listener(move |this, _, _, cx| {
                this.ai_translate_pack = idx;
                cx.notify();
            }),
        )
    });

    let design_tone_chips = [
        (None, pick(lang, "Auto", "Tự động")),
        (Some(true), pick(lang, "Dark", "Tối")),
        (Some(false), pick(lang, "Light", "Sáng")),
    ]
    .into_iter()
    .map(|(pref, label)| {
        let active = view.ai_design_tone_pref == pref;
        let id = match pref {
            None => "ai-des-auto",
            Some(true) => "ai-des-dark",
            Some(false) => "ai-des-light",
        };
        pill_chip(id, label, active, dark, cx).on_click(cx.listener(move |this, _, _, cx| {
            this.ai_design_tone_pref = pref;
            cx.notify();
        }))
    });

    let img_target_chips = [
        (0usize, pick(lang, "Slide BG", "Nền slide")),
        (1usize, pick(lang, "Feature BG", "Nền Feature")),
        (2usize, pick(lang, "App Icon", "App Icon")),
    ]
    .into_iter()
    .map(|(idx, label)| {
        let active = view.ai_image_target == idx;
        pill_chip(format!("ai-img-tgt-{idx}"), label, active, dark, cx).on_click(cx.listener(
            move |this, _, _, cx| {
                this.ai_image_target = idx;
                cx.notify();
            },
        ))
    });

    let right_col = div()
        .id("ai-right-panel")
        .flex_1()
        .min_w_0()
        .h_full()
        .overflow_y_scroll()
        .bg(bg_col)
        .p_5()
        .flex()
        .flex_col()
        .gap_4()
        // Header banner
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap_3()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(ui_icon("icons/sparkles.svg", 18.0, accent_violet()))
                                .child(
                                    div()
                                        .text_lg()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(fg_col)
                                        .child(pick(lang, "AI Studio", "AI Studio")),
                                )
                                .child(badge_tag(
                                    format!("{} • {}", cur_provider.label(), view.ai_config.model),
                                    accent_violet_soft(dark),
                                    accent_violet_text(dark),
                                )),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(muted_fg)
                                .child(pick(
                                    lang,
                                    "Generate ASO copy, translate up to 32 store locales, pick designs from 100+ presets, and create AI backgrounds & icons.",
                                    "Viết nội dung ASO, dịch sang 32 ngôn ngữ Store, đề xuất mẫu từ 100+ template và tạo nền / icon bằng AI.",
                                )),
                        ),
                )
                .when(busy, |d| {
                    d.child(badge_tag(
                        view.ai_busy_label.clone(),
                        rgba(0x3b82f628).into(),
                        rgb(0x60a5fa).into(),
                    ))
                }),
        )
        // Status / Error banner
        .when_some(view.ai_error.clone(), |d, err| {
            d.child(
                div()
                    .px_3()
                    .py_2()
                    .rounded_lg()
                    .border_1()
                    .border_color(rgba(0xef444466))
                    .bg(rgba(0xef44441a))
                    .flex()
                    .items_start()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(ui_icon("icons/triangle-alert.svg", 14.0, rgb(0xf87171).into()))
                            .child(div().text_xs().text_color(rgb(0xfca5a5)).child(err)),
                    )
                    .child(
                        div()
                            .id("ai-dismiss-err")
                            .cursor_pointer()
                            .child(ui_icon("icons/x.svg", 13.0, muted_fg))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.ai_error = None;
                                cx.notify();
                            })),
                    ),
            )
        })
        .when_some(view.ai_status_message.clone(), |d, msg| {
            d.child(
                div()
                    .px_3()
                    .py_2()
                    .rounded_lg()
                    .border_1()
                    .border_color(rgba(0x10b98155))
                    .bg(rgba(0x10b98118))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(ui_icon("icons/circle-check.svg", 14.0, rgb(0x34d399).into()))
                            .child(div().text_xs().text_color(rgb(0x6ee7b7)).child(msg)),
                    ),
            )
        })
        // 2x2 grid of AI workflow cards
        .child(
            div()
                .flex()
                .gap_3()
                // Card 1: ASO Copywriter
                .child(
                    div().flex_1().min_w_0().child(
                        section_card(cx)
                            .h_full()
                            .child(section_header(
                                "icons/type.svg",
                                pick(lang, "ASO Copywriter", "Viết nội dung ASO"),
                                cx,
                            ))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(muted_fg)
                                    .child(pick(
                                        lang,
                                        "Rewrites badges, headlines & subtitles for all slides + Feature Graphic in active locale, and saves SEO store listing metadata.",
                                        "Tạo nhãn, tiêu đề & phụ đề cho tất cả slide + Feature Graphic theo ngôn ngữ đang chọn, và lưu metadata SEO Store.",
                                    )),
                            )
                            .when_some(seo_summary_badge.clone(), |d, summary| {
                                d.child(badge_tag(
                                    summary,
                                    rgba(0x10b98120).into(),
                                    rgb(0x34d399).into(),
                                ))
                            })
                            .child(
                                div().pt_1().child(
                                    Button::new("btn-ai-gen-aso")
                                        .primary()
                                        .small()
                                        .w_full()
                                        .disabled(busy)
                                        .label(format!(
                                            "{} ({})",
                                            pick(lang, "Generate ASO Copy", "Tạo nội dung ASO"),
                                            view.project.active_locale
                                        ))
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.run_ai_aso_copy(window, cx);
                                        })),
                                ),
                            ),
                    ),
                )
                // Card 2: 1-Click 32-Locale Translate & Full SEO Pack
                .child(
                    div().flex_1().min_w_0().child(
                        section_card(cx)
                            .h_full()
                            .child(section_header(
                                "icons/languages.svg",
                                pick(lang, "1-Click Translate & SEO Pack", "Dịch & Gói SEO (32 ngôn ngữ)"),
                                cx,
                            ))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(muted_fg)
                                    .child(pick(
                                        lang,
                                        "Translate slides & SEO metadata, or generate a native SEO pack with optional per-locale AI backgrounds.",
                                        "Dịch slide & metadata SEO, hoặc tạo trọn bộ SEO bản địa kèm nền AI riêng cho từng ngôn ngữ.",
                                    )),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .gap_1()
                                    .children(translate_chips)
                                    .when(img_ready, |row| {
                                        row.child(
                                            pill_chip(
                                                "ai-pack-with-img",
                                                pick(lang, "With AI BG", "Kèm nền AI"),
                                                view.ai_pack_with_images,
                                                dark,
                                                cx,
                                            )
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.ai_pack_with_images =
                                                    !this.ai_pack_with_images;
                                                cx.notify();
                                            })),
                                        )
                                    }),
                            )
                            .child(
                                div()
                                    .flex()
                                    .gap_2()
                                    .child(
                                        div().flex_1().child(
                                            Button::new("btn-ai-translate")
                                                .outline()
                                                .small()
                                                .w_full()
                                                .disabled(busy)
                                                .label(pick(lang, "Translate", "Dịch"))
                                                .on_click(cx.listener(|this, _, window, cx| {
                                                    this.run_ai_translate(window, cx);
                                                })),
                                        ),
                                    )
                                    .child(
                                        div().flex_1().child(
                                            Button::new("btn-ai-seo-pack")
                                                .primary()
                                                .small()
                                                .w_full()
                                                .disabled(busy)
                                                .label(pick(lang, "Full SEO Pack", "Gói SEO đầy đủ"))
                                                .on_click(cx.listener(|this, _, window, cx| {
                                                    this.run_ai_seo_pack(window, cx);
                                                })),
                                        ),
                                    ),
                            ),
                    ),
                ),
        )
        .child(
            div()
                .flex()
                .gap_3()
                // Card 3: AI Design Director
                .child(
                    div().flex_1().min_w_0().child(
                        section_card(cx)
                            .h_full()
                            .child(section_header(
                                "icons/palette.svg",
                                pick(lang, "AI Design Director", "Đề xuất thiết kế AI"),
                                cx,
                            ))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(muted_fg)
                                    .child(pick(
                                        lang,
                                        "Picks the best match from 100 built-in templates, crafts a cohesive palette & per-slide layouts, and applies in 1 undoable step.",
                                        "Chọn mẫu phù hợp nhất từ 100 template, phối màu đồng bộ & bố cục từng slide (có thể Undo).",
                                    )),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .gap_1()
                                    .children(design_tone_chips),
                            )
                            .child(
                                Button::new("btn-ai-design")
                                    .outline()
                                    .small()
                                    .w_full()
                                    .disabled(busy)
                                    .label(pick(
                                        lang,
                                        "Suggest & Apply Design",
                                        "Đề xuất & Áp dụng thiết kế",
                                    ))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.run_ai_suggest_design(window, cx);
                                    })),
                            ),
                    ),
                )
                // Card 4: AI Image Generator
                .child(
                    div().flex_1().min_w_0().child(
                        section_card(cx)
                            .h_full()
                            .child(section_header(
                                "icons/image.svg",
                                pick(lang, "AI Image Generator", "Tạo ảnh nền & Icon AI"),
                                cx,
                            ))
                            .child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .gap_1()
                                    .children(img_target_chips),
                            )
                            .when(view.ai_image_target != 2, |card| {
                                card.child(
                                    div()
                                        .flex()
                                        .flex_wrap()
                                        .gap_1()
                                        .child(
                                            pill_chip(
                                                "ai-img-scope-all",
                                                pick(lang, "All Locales", "Mọi ngôn ngữ"),
                                                !view.ai_image_locale_only,
                                                dark,
                                                cx,
                                            )
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.ai_image_locale_only = false;
                                                cx.notify();
                                            })),
                                        )
                                        .child(
                                            pill_chip(
                                                "ai-img-scope-loc",
                                                format!(
                                                    "{} {}",
                                                    pick(lang, "Only", "Riêng"),
                                                    active_loc
                                                ),
                                                view.ai_image_locale_only,
                                                dark,
                                                cx,
                                            )
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.ai_image_locale_only = true;
                                                cx.notify();
                                            })),
                                        ),
                                )
                            })
                            .child(Textarea::new(&view.ai_image_prompt_input).small())
                            .child(
                                div()
                                    .flex()
                                    .gap_2()
                                    .child(
                                        div().flex_1().child(
                                            Button::new("btn-ai-gen-img")
                                                .primary()
                                                .small()
                                                .w_full()
                                                .disabled(busy || !img_ready)
                                                .label(pick(lang, "Generate & Apply", "Tạo & Áp dụng"))
                                                .on_click(cx.listener(|this, _, window, cx| {
                                                    this.run_ai_generate_image(window, cx);
                                                })),
                                        ),
                                    )
                                    .when(has_slide_bg || has_fg_bg, |d| {
                                        d.child(
                                            Button::new("btn-ai-clear-bg")
                                                .outline()
                                                .small()
                                                .label(pick(lang, "Clear BG", "Xóa nền"))
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.clear_ai_background_for_target(cx);
                                                })),
                                        )
                                    }),
                            ),
                    ),
                ),
        )
        // Output Preview
        .child(
            section_card(cx)
                .child(section_header(
                    "icons/bot.svg",
                    pick(lang, "AI Output Preview", "Kết quả AI"),
                    cx,
                ))
                .child(
                    div()
                        .id("ai-output-scroll")
                        .min_h(px(130.0))
                        .max_h(px(280.0))
                        .overflow_y_scroll()
                        .p_3()
                        .rounded_lg()
                        .border_1()
                        .border_color(border_col)
                        .bg(sec_bg.opacity(0.35))
                        .text_xs()
                        .text_color(if view.ai_last_output.is_some() {
                            fg_col
                        } else {
                            muted_fg
                        })
                        .child(
                            view.ai_last_output
                                .clone()
                                .unwrap_or_else(|| {
                                    pick(
                                        lang,
                                        "Configure an AI provider on the left (OpenAI, Gemini, Claude, Ollama, or Custom OpenAI-compatible) and run any action above. Store listing metadata, design rationale, and translation summaries appear here.",
                                        "Cấu hình nhà cung cấp AI bên trái (OpenAI, Gemini, Claude, Ollama hoặc Custom OpenAI-compatible) và chạy tác vụ phía trên. Metadata Store, lý do chọn mẫu và kết quả dịch sẽ hiển thị ở đây.",
                                    )
                                    .to_string()
                                }),
                        ),
                ),
        );

    div()
        .size_full()
        .flex()
        .overflow_hidden()
        .child(left_col)
        .child(right_col)
}

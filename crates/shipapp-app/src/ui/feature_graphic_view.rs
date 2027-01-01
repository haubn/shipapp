use gpui_kit::component::ActiveTheme;
use gpui_kit::component::input::{Input, Textarea};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::switch::Switch;
use gpui_kit::{
    Context, ExternalPaths, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder, px, rgb, rgba,
};
use shipapp_core::{BackgroundStyle, BannerLayout, HexColor, TextKey, tr};

use crate::ui::helpers::{
    accent_violet_soft, accent_violet_text, action_chip, badge_tag, canvas_well_bg,
    color_picker_row, drop_zone_card, field_label, hud_bg, icon_btn, section_card, section_header,
    seg_item, ui_icon, visual_banner_layout_card,
};
use crate::ui::{FgInspectorTab, ShipAppView};

pub fn render_feature_graphic_view(
    view: &ShipAppView,
    cx: &mut Context<ShipAppView>,
) -> impl IntoElement {
    let t = cx.theme();
    let lang = view.ui_lang;
    let dark = view.dark_mode;
    let fg = &view.project.feature_graphic;
    let loc = view.project.active_locale.clone();

    let shot_file = fg
        .preview_screenshot_path
        .as_deref()
        .and_then(|s| s.rsplit(['/', '\\']).next())
        .filter(|s| !s.is_empty());

    let layout_cards = BannerLayout::ALL.iter().map(|&l| {
        visual_banner_layout_card(
            format!("fg-lay-{l:?}"),
            l,
            l.label(lang),
            l == fg.layout,
            dark,
            cx,
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            this.record_undo();
            this.project.feature_graphic.layout = l;
            this.mark_dirty(cx);
            this.schedule_render_all(cx);
        }))
    });

    let ins_tabs = div()
        .flex()
        .gap_0p5()
        .p(px(3.0))
        .rounded_lg()
        .border_1()
        .border_color(t.border)
        .bg(t.secondary.opacity(0.4))
        .child(
            div().flex_1().child(
                seg_item(
                    "fg-tab-content",
                    Some("icons/type.svg"),
                    lang.pick("Nội dung", "Content"),
                    view.fg_inspector_tab == FgInspectorTab::Content,
                    dark,
                    cx,
                )
                .w_full()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.fg_inspector_tab = FgInspectorTab::Content;
                    cx.notify();
                })),
            ),
        )
        .child(
            div().flex_1().child(
                seg_item(
                    "fg-tab-design",
                    Some("icons/palette.svg"),
                    lang.pick("Thiết kế", "Design"),
                    view.fg_inspector_tab == FgInspectorTab::Design,
                    dark,
                    cx,
                )
                .w_full()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.fg_inspector_tab = FgInspectorTab::Design;
                    cx.notify();
                })),
            ),
        );

    let inspector_body = match view.fg_inspector_tab {
        FgInspectorTab::Content => div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                section_card(cx)
                    .child(section_header(
                        "icons/layout-template.svg",
                        lang.pick("Bố cục Banner", "Banner Layout"),
                        cx,
                    ))
                    .child(div().flex().flex_wrap().gap_1p5().children(layout_cards)),
            )
            .child(
                section_card(cx)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(section_header(
                                "icons/type.svg",
                                tr(lang, TextKey::SectionLocalizedCopy),
                                cx,
                            ))
                            .child(badge_tag(
                                loc,
                                accent_violet_soft(dark),
                                accent_violet_text(dark),
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(field_label(tr(lang, TextKey::LabelBadge), cx))
                            .child(Input::new(&view.fg_badge_input)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(field_label(
                                lang.pick(
                                    "Tiêu đề chính (hỗ trợ Enter)",
                                    "Headline (Enter for new line)",
                                ),
                                cx,
                            ))
                            .child(Textarea::new(&view.fg_headline_input).h(px(68.0))),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(field_label(tr(lang, TextKey::LabelTagline), cx))
                            .child(Textarea::new(&view.fg_tagline_input).h(px(58.0))),
                    ),
            )
            .child(
                section_card(cx)
                    .child(section_header(
                        "icons/smartphone.svg",
                        lang.pick("Thành phần hiển thị", "Components"),
                        cx,
                    ))
                    .child(
                        Switch::new("fg-show-icon")
                            .checked(fg.show_icon)
                            .label(tr(lang, TextKey::LabelShowIcon))
                            .on_click(cx.listener(|this, checked: &bool, _, cx| {
                                this.record_undo();
                                this.project.feature_graphic.show_icon = *checked;
                                this.mark_dirty(cx);
                                this.schedule_render_all(cx);
                            })),
                    )
                    .child(
                        Switch::new("fg-show-phone")
                            .checked(fg.show_phone_preview)
                            .label(tr(lang, TextKey::LabelShowPhonePreview))
                            .on_click(cx.listener(|this, checked: &bool, _, cx| {
                                this.record_undo();
                                this.project.feature_graphic.show_phone_preview = *checked;
                                this.mark_dirty(cx);
                                this.schedule_render_all(cx);
                            })),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .child(
                                div().flex_1().min_w_0().child(
                                    drop_zone_card(
                                        "fg-dz-shot",
                                        "icons/image.svg",
                                        shot_file.unwrap_or_else(|| {
                                            lang.pick("Tự động dùng Slide 1", "Auto uses Slide 1")
                                        }),
                                        lang.pick(
                                            "Bấm hoặc kéo thả ảnh xem trước",
                                            "Click or drop preview screenshot",
                                        ),
                                        shot_file.is_some(),
                                        dark,
                                        cx,
                                    )
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.pick_feature_screenshot(window, cx);
                                    }))
                                    .on_drop(cx.listener(
                                        |this, paths: &ExternalPaths, window, cx| {
                                            this.handle_drop_image_for_fg(paths, window, cx);
                                        },
                                    )),
                                ),
                            )
                            .when(shot_file.is_some(), |d| {
                                d.child(icon_btn("fg-clr-shot", "icons/x.svg", true, cx).on_click(
                                    cx.listener(|this, _, _, cx| {
                                        this.record_undo();
                                        this.project.feature_graphic.preview_screenshot_path = None;
                                        this.mark_dirty(cx);
                                        this.schedule_render_all(cx);
                                    }),
                                ))
                            }),
                    ),
            )
            .into_any_element(),
        FgInspectorTab::Design => {
            let (bg_mode_idx, show_grid) = match &fg.background {
                BackgroundStyle::Solid { .. } => (0, false),
                BackgroundStyle::LinearGradient { .. } => (1, false),
                BackgroundStyle::MeshGlow { show_grid, .. } => (2, *show_grid),
            };
            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(
                    section_card(cx)
                        .child(section_header(
                            "icons/palette.svg",
                            tr(lang, TextKey::SectionBackgroundColors),
                            cx,
                        ))
                        .when(
                            fg.localized_background_images
                                .get(&view.project.active_locale)
                                .is_some_and(|s| !s.trim().is_empty())
                                || fg.background_image_path.is_some(),
                            |card| {
                                let is_loc_bg = fg
                                    .localized_background_images
                                    .get(&view.project.active_locale)
                                    .is_some_and(|s| !s.trim().is_empty());
                                let active_loc = view.project.active_locale.clone();
                                card.child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .px_2()
                                        .py_1()
                                        .rounded_md()
                                        .border_1()
                                        .border_color(rgba(0x7c3aed66))
                                        .bg(rgba(0x7c3aed1a))
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .gap_1p5()
                                                .child(ui_icon(
                                                    "icons/sparkles.svg",
                                                    12.0,
                                                    rgb(0xc4b5fd).into(),
                                                ))
                                                .child(
                                                    div()
                                                        .text_size(px(11.0))
                                                        .text_color(rgb(0xc4b5fd))
                                                        .child(if is_loc_bg {
                                                            format!(
                                                                "{} ({active_loc})",
                                                                lang.pick(
                                                                    "Đã bật nền AI",
                                                                    "AI Background Active"
                                                                )
                                                            )
                                                        } else {
                                                            lang.pick(
                                                                "Đã bật nền AI",
                                                                "AI Background Active",
                                                            )
                                                            .to_string()
                                                        }),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .id("clear-fg-ai-bg")
                                                .cursor_pointer()
                                                .text_size(px(11.0))
                                                .text_color(rgb(0xfca5a5))
                                                .child(lang.pick("Xóa", "Clear"))
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.record_undo();
                                                    let loc = this.project.active_locale.clone();
                                                    if this
                                                        .project
                                                        .feature_graphic
                                                        .localized_background_images
                                                        .remove(&loc)
                                                        .is_none()
                                                    {
                                                        this.project
                                                            .feature_graphic
                                                            .background_image_path = None;
                                                    }
                                                    if let Ok(mut eng) = this.engine.lock() {
                                                        eng.clear_image_cache();
                                                    }
                                                    this.mark_dirty(cx);
                                                    this.schedule_render_all(cx);
                                                })),
                                        ),
                                )
                            },
                        )
                        .child(
                            div()
                                .flex()
                                .gap_0p5()
                                .p(px(2.0))
                                .rounded_lg()
                                .border_1()
                                .border_color(t.border)
                                .bg(t.secondary.opacity(0.4))
                                .child(
                                    div().flex_1().child(
                                        seg_item(
                                            "fg-bg-solid",
                                            None,
                                            tr(lang, TextKey::LabelBgSolid),
                                            bg_mode_idx == 0,
                                            dark,
                                            cx,
                                        )
                                        .w_full()
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.record_undo();
                                            let c = this
                                                .project
                                                .feature_graphic
                                                .background
                                                .primary_color();
                                            this.project.feature_graphic.background =
                                                BackgroundStyle::Solid { color: c };
                                            this.sync_controls_from_model(window, cx);
                                            this.mark_dirty(cx);
                                            this.schedule_render_all(cx);
                                        })),
                                    ),
                                )
                                .child(
                                    div().flex_1().child(
                                        seg_item(
                                            "fg-bg-grad",
                                            None,
                                            "Gradient",
                                            bg_mode_idx == 1,
                                            dark,
                                            cx,
                                        )
                                        .w_full()
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.record_undo();
                                            let c = this
                                                .project
                                                .feature_graphic
                                                .background
                                                .primary_color();
                                            let e = this
                                                .project
                                                .feature_graphic
                                                .background
                                                .accent_color();
                                            this.project.feature_graphic.background =
                                                BackgroundStyle::LinearGradient {
                                                    start: c,
                                                    mid: None,
                                                    end: if c == e {
                                                        HexColor::rgb(124, 58, 237)
                                                    } else {
                                                        e
                                                    },
                                                    angle_deg: 135.0,
                                                };
                                            this.sync_controls_from_model(window, cx);
                                            this.mark_dirty(cx);
                                            this.schedule_render_all(cx);
                                        })),
                                    ),
                                )
                                .child(
                                    div().flex_1().child(
                                        seg_item(
                                            "fg-bg-mesh",
                                            None,
                                            "Mesh",
                                            bg_mode_idx == 2,
                                            dark,
                                            cx,
                                        )
                                        .w_full()
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.record_undo();
                                            let c = this
                                                .project
                                                .feature_graphic
                                                .background
                                                .primary_color();
                                            this.project.feature_graphic.background =
                                                BackgroundStyle::MeshGlow {
                                                    base: c,
                                                    glow_primary: HexColor::rgb(124, 58, 237),
                                                    glow_secondary: HexColor::rgb(14, 165, 233),
                                                    show_grid: true,
                                                };
                                            this.sync_controls_from_model(window, cx);
                                            this.mark_dirty(cx);
                                            this.schedule_render_all(cx);
                                        })),
                                    ),
                                ),
                        )
                        .child(color_picker_row(
                            lang.pick("Màu chính", "Primary Color"),
                            &view.fg_bg_primary_picker,
                            cx,
                        ))
                        .when(bg_mode_idx != 0, |d| {
                            d.child(color_picker_row(
                                lang.pick("Màu phụ / Glow", "Secondary / Glow"),
                                &view.fg_bg_secondary_picker,
                                cx,
                            ))
                        })
                        .when(bg_mode_idx == 2, |d| {
                            d.child(
                                Switch::new("fg-sw-grid")
                                    .checked(show_grid)
                                    .label(tr(lang, TextKey::LabelShowGrid))
                                    .on_click(cx.listener(|this, checked: &bool, _, cx| {
                                        this.record_undo();
                                        if let BackgroundStyle::MeshGlow { show_grid, .. } =
                                            &mut this.project.feature_graphic.background
                                        {
                                            *show_grid = *checked;
                                            this.mark_dirty(cx);
                                            this.schedule_render_all(cx);
                                        }
                                    })),
                            )
                        }),
                )
                .child(
                    section_card(cx)
                        .child(section_header(
                            "icons/wand-sparkles.svg",
                            lang.pick("Màu chữ Banner", "Banner Text Colors"),
                            cx,
                        ))
                        .child(color_picker_row(
                            lang.pick("Màu tiêu đề", "Headline Color"),
                            &view.fg_headline_color_picker,
                            cx,
                        ))
                        .child(color_picker_row(
                            lang.pick("Màu thông điệp", "Tagline Color"),
                            &view.fg_tagline_color_picker,
                            cx,
                        ))
                        .child(
                            action_chip(
                                "fg-sync-colors-ins",
                                "icons/palette.svg",
                                tr(lang, TextKey::ActionSyncColors),
                                true,
                                cx,
                            )
                            .w_full()
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.record_undo();
                                if let Some(s0) = this.project.slides.first() {
                                    this.project.feature_graphic.background = s0.background.clone();
                                    this.project.feature_graphic.headline_color = s0.headline_color;
                                    this.project.feature_graphic.tagline_color = s0.subtitle_color;
                                    this.project.feature_graphic.badge_bg = s0.badge_bg;
                                    this.project.feature_graphic.badge_text_color =
                                        s0.badge_text_color;
                                    this.sync_controls_from_model(window, cx);
                                    this.mark_dirty(cx);
                                    this.schedule_render_all(cx);
                                }
                            })),
                        ),
                )
                .into_any_element()
        }
    };

    div()
        .size_full()
        .flex()
        .overflow_hidden()
        // Center recessed canvas stage
        .child(
            div()
                .id("fg-drop-stage")
                .flex_1()
                .min_w_0()
                .h_full()
                .flex()
                .flex_col()
                .bg(canvas_well_bg(dark))
                .drag_over::<ExternalPaths>(|s, _, _, _| {
                    s.border_2()
                        .border_color(rgb(0x8b5cf6))
                        .bg(rgba(0x7c3aed18))
                })
                .on_drop(cx.listener(|this, paths: &ExternalPaths, window, cx| {
                    this.handle_drop_image_for_fg(paths, window, cx);
                }))
                .child(
                    div()
                        .flex_1()
                        .min_h_0()
                        .w_full()
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap_4()
                        .p_5()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child("Google Play Feature Graphic"),
                                )
                                .child(badge_tag(
                                    "1024 × 500 px",
                                    rgba(0x10b98128).into(),
                                    rgb(0x34d399).into(),
                                ))
                                .child(badge_tag(
                                    "PNG 24-bit • No Alpha",
                                    rgba(0x38bdf828).into(),
                                    rgb(0x38bdf8).into(),
                                )),
                        )
                        .child(
                            div()
                                .p_2()
                                .rounded_2xl()
                                .border_1()
                                .border_color(if dark {
                                    rgba(0xffffff1a).into()
                                } else {
                                    t.border
                                })
                                .shadow_xl()
                                .child(
                                    div()
                                        .rounded_xl()
                                        .overflow_hidden()
                                        .child(view.render_canvas_image(
                                            view.feature_graphic_preview.as_ref(),
                                            800.0,
                                            391.0,
                                        )),
                                ),
                        )
                        .child(
                            div()
                                .text_size(px(11.0))
                                .text_color(t.muted_foreground)
                                .child(lang.pick(
                                    "Đường đứt nét chỉ dùng căn bố cục — KHÔNG bao giờ xuất vào ảnh thành phẩm.",
                                    "Dashed safe-zone guides are preview-only and NEVER baked into exported files.",
                                )),
                        ),
                )
                // Dedicated bottom HUD pill row (no overlap with canvas note)
                .child(
                    div()
                        .flex_shrink_0()
                        .w_full()
                        .pt_1()
                        .pb_3()
                        .flex()
                        .justify_center()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .px_3()
                                .py_1p5()
                                .rounded_full()
                                .border_1()
                                .border_color(t.border)
                                .bg(hud_bg(dark))
                                .shadow_lg()
                                .child(
                                    action_chip(
                                        "fg-toggle-guide",
                                        if fg.show_safe_zone_guide {
                                            "icons/eye.svg"
                                        } else {
                                            "icons/eye-off.svg"
                                        },
                                        tr(lang, TextKey::LabelSafeZoneGuide),
                                        fg.show_safe_zone_guide,
                                        cx,
                                    )
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.project.feature_graphic.show_safe_zone_guide =
                                            !this.project.feature_graphic.show_safe_zone_guide;
                                        this.schedule_render_all(cx);
                                        cx.notify();
                                    })),
                                )
                                .child(
                                    action_chip(
                                        "fg-sync-colors",
                                        "icons/palette.svg",
                                        tr(lang, TextKey::ActionSyncColors),
                                        false,
                                        cx,
                                    )
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.record_undo();
                                        if let Some(s0) = this.project.slides.first() {
                                            this.project.feature_graphic.background =
                                                s0.background.clone();
                                            this.project.feature_graphic.headline_color =
                                                s0.headline_color;
                                            this.project.feature_graphic.tagline_color =
                                                s0.subtitle_color;
                                            this.project.feature_graphic.badge_bg = s0.badge_bg;
                                            this.project.feature_graphic.badge_text_color =
                                                s0.badge_text_color;
                                            this.sync_controls_from_model(window, cx);
                                            this.mark_dirty(cx);
                                            this.schedule_render_all(cx);
                                        }
                                    })),
                                ),
                        ),
                ),
        )
        // Tabbed Right Inspector
        .child(
            div()
                .w(px(360.0))
                .h_full()
                .flex_shrink_0()
                .flex()
                .flex_col()
                .border_l_1()
                .border_color(t.border)
                .bg(t.background)
                .child(div().p_2p5().border_b_1().border_color(t.border).child(ins_tabs))
                .child(
                    div()
                        .id("fg-inspector-scroll")
                        .flex_1()
                        .min_h_0()
                        .p_3()
                        .overflow_y_scrollbar()
                        .child(inspector_body),
                ),
        )
}

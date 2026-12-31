use gpui_kit::component::ActiveTheme;
use gpui_kit::component::input::Input;
use gpui_kit::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div, prelude::FluentBuilder, px,
};
use shipapp_core::TemplateCategory;

use crate::ui::drag::{DraggedTemplate, spawn_drag_ghost};
use crate::ui::helpers::{
    accent_violet, accent_violet_soft, accent_violet_text, action_chip, badge_tag, field_label,
    icon_btn, pill_chip, section_card, section_header, template_mini_preview, ui_icon,
};
use crate::ui::{LeftRailTab, ScreenshotInspectorTab, ShipAppView, StageMode};

pub fn render_left_rail_templates(
    view: &ShipAppView,
    cx: &mut Context<ShipAppView>,
) -> impl IntoElement {
    let t = cx.theme();
    let lang = view.ui_lang;
    let dark = view.dark_mode;
    let filtered = view.filtered_templates();
    let custom_count = view.custom_templates_all().len();
    let total_count = view.built_in_templates.len() + custom_count;

    let cat_chips = {
        let mut items = Vec::new();
        items.push(
            pill_chip(
                "lrcat-all",
                lang.pick("Tất cả", "All"),
                view.template_category_filter.is_none(),
                dark,
                cx,
            )
            .px_2()
            .py(px(2.0))
            .text_size(px(10.0))
            .on_click(cx.listener(|this, _, _, cx| {
                this.template_category_filter = None;
                cx.notify();
            })),
        );
        items.push(
            pill_chip(
                "lrcat-custom",
                format!("{} ({custom_count})", TemplateCategory::Custom.short_label(lang)),
                view.template_category_filter == Some(TemplateCategory::Custom),
                dark,
                cx,
            )
            .px_2()
            .py(px(2.0))
            .text_size(px(10.0))
            .on_click(cx.listener(|this, _, _, cx| {
                this.template_category_filter = Some(TemplateCategory::Custom);
                cx.notify();
            })),
        );
        for &cat in TemplateCategory::BUILT_IN {
            items.push(
                pill_chip(
                    format!("lrcat-{cat:?}"),
                    cat.short_label(lang),
                    view.template_category_filter == Some(cat),
                    dark,
                    cx,
                )
                .px_2()
                .py(px(2.0))
                .text_size(px(10.0))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.template_category_filter = Some(cat);
                    cx.notify();
                })),
            );
        }
        items
    };

    let cards = filtered.into_iter().map(|tpl| {
        let tpl_drag = tpl.clone();
        let tpl_click = tpl.clone();
        let tpl_all = tpl.clone();
        let tpl_id = tpl.id.clone();
        let del_id = tpl.id.clone();
        let is_custom = tpl.is_custom;
        let drag_name = tpl.name(lang).to_string();

        div()
            .id(format!("lrtpl-{tpl_id}"))
            .w(px(114.0))
            .cursor_grab()
            .flex()
            .flex_col()
            .gap_1p5()
            .p_1p5()
            .rounded_xl()
            .border_1()
            .border_color(if is_custom {
                accent_violet().opacity(0.65)
            } else {
                t.border
            })
            .bg(t.secondary.opacity(0.26))
            .hover(|s| s.border_color(accent_violet()).bg(t.secondary.opacity(0.45)))
            .on_drag(
                DraggedTemplate { template: tpl_drag },
                move |_, _, _, cx| spawn_drag_ghost(drag_name.clone(), "icons/palette.svg", cx),
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                this.apply_template_to_slide(&tpl_click, this.selected_slide, window, cx);
            }))
            .child(template_mini_preview(&tpl, 62.0, lang, cx))
            .child(
                div()
                    .text_size(px(10.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .truncate()
                    .child(tpl.name(lang).to_string()),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_1()
                    .child(
                        div()
                            .text_size(px(9.0))
                            .text_color(t.muted_foreground)
                            .truncate()
                            .child(tpl.category.short_label(lang)),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_0p5()
                            .child(
                                icon_btn(
                                    format!("lrtpl-all-{tpl_id}"),
                                    "icons/check-check.svg",
                                    false,
                                    cx,
                                )
                                .size(px(18.0))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    cx.stop_propagation();
                                    this.apply_template_to_all(&tpl_all, window, cx);
                                })),
                            )
                            .when(is_custom, |d| {
                                d.child(
                                    icon_btn(
                                        format!("lrtpl-del-{tpl_id}"),
                                        "icons/trash.svg",
                                        true,
                                        cx,
                                    )
                                    .size(px(18.0))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        cx.stop_propagation();
                                        this.delete_custom_template(&del_id, cx);
                                    })),
                                )
                            }),
                    ),
            )
    });

    div()
        .flex()
        .flex_col()
        .gap_2p5()
        .child(
            action_chip(
                "btn-open-full-gallery",
                "icons/layout-grid.svg",
                format!(
                    "{} ({total_count})",
                    lang.pick("Mở thư viện mẫu", "Open Gallery")
                ),
                view.stage_mode == StageMode::TemplateGallery,
                cx,
            )
            .w_full()
            .on_click(cx.listener(|this, _, _, cx| {
                this.stage_mode = if this.stage_mode == StageMode::TemplateGallery {
                    StageMode::Editor
                } else {
                    StageMode::TemplateGallery
                };
                cx.notify();
            })),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1p5()
                .p_2()
                .rounded_xl()
                .border_1()
                .border_color(t.border)
                .bg(t.secondary.opacity(0.24))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .text_size(px(10.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(accent_violet_text(dark))
                        .child(ui_icon("icons/bookmark-plus.svg", 12.0, accent_violet_text(dark)))
                        .child(lang.pick("Lưu Slide thành Mẫu", "Save Slide as Preset")),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .child(div().flex_1().min_w_0().child(Input::new(&view.custom_template_name_input)))
                        .child(
                            icon_btn("lr-save-custom-tpl", "icons/bookmark-plus.svg", false, cx)
                                .size(px(28.0))
                                .bg(accent_violet_soft(dark))
                                .border_color(accent_violet())
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.save_current_slide_as_custom_template(window, cx);
                                })),
                        ),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap_1p5()
                .child(div().flex_1().min_w_0().child(Input::new(&view.template_search_input))),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap_1()
                .child(
                    pill_chip(
                        "lrtone-all",
                        lang.pick("Tất cả", "All"),
                        view.template_tone_filter.is_none(),
                        dark,
                        cx,
                    )
                    .px_2()
                    .py(px(2.0))
                    .text_size(px(10.0))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.template_tone_filter = None;
                        cx.notify();
                    })),
                )
                .child(
                    pill_chip(
                        "lrtone-dark",
                        lang.pick("Tối", "Dark"),
                        view.template_tone_filter == Some(false),
                        dark,
                        cx,
                    )
                    .px_2()
                    .py(px(2.0))
                    .text_size(px(10.0))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.template_tone_filter = Some(false);
                        cx.notify();
                    })),
                )
                .child(
                    pill_chip(
                        "lrtone-light",
                        lang.pick("Sáng", "Light"),
                        view.template_tone_filter == Some(true),
                        dark,
                        cx,
                    )
                    .px_2()
                    .py(px(2.0))
                    .text_size(px(10.0))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.template_tone_filter = Some(true);
                        cx.notify();
                    })),
                ),
        )
        .child(div().flex().flex_wrap().gap_1().children(cat_chips))
        .child(
            div()
                .flex()
                .items_center()
                .gap_1()
                .text_size(px(10.0))
                .text_color(t.muted_foreground)
                .child(ui_icon("icons/move.svg", 11.0, t.muted_foreground))
                .child(lang.pick(
                    "Bấm áp dụng hoặc kéo thả vào Slide",
                    "Click to apply or drag onto a Slide",
                )),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_2()
                .children(cards),
        )
}

pub fn render_full_template_gallery(
    view: &ShipAppView,
    cx: &mut Context<ShipAppView>,
) -> impl IntoElement {
    let t = cx.theme();
    let lang = view.ui_lang;
    let dark = view.dark_mode;
    let filtered = view.filtered_templates();
    let custom_count = view.custom_templates_all().len();
    let total_count = view.built_in_templates.len() + custom_count;
    let shown_count = filtered.len();

    let cat_chips = {
        let mut items = Vec::new();
        items.push(
            pill_chip(
                "galcat-all",
                format!("{} ({total_count})", lang.pick("Tất cả", "All")),
                view.template_category_filter.is_none(),
                dark,
                cx,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.template_category_filter = None;
                cx.notify();
            })),
        );
        items.push(
            pill_chip(
                "galcat-custom",
                format!("{} ({custom_count})", TemplateCategory::Custom.label(lang)),
                view.template_category_filter == Some(TemplateCategory::Custom),
                dark,
                cx,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.template_category_filter = Some(TemplateCategory::Custom);
                cx.notify();
            })),
        );
        for &cat in TemplateCategory::BUILT_IN {
            items.push(
                pill_chip(
                    format!("galcat-{cat:?}"),
                    cat.short_label(lang),
                    view.template_category_filter == Some(cat),
                    dark,
                    cx,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.template_category_filter = Some(cat);
                    cx.notify();
                })),
            );
        }
        items
    };

    let empty_custom = shown_count == 0;
    let cards = filtered.into_iter().map(|tpl| {
        let tpl_drag = tpl.clone();
        let tpl_one = tpl.clone();
        let tpl_all = tpl.clone();
        let tpl_dup = tpl.clone();
        let del_id = tpl.id.clone();
        let tpl_id = tpl.id.clone();
        let is_custom = tpl.is_custom;
        let drag_name = tpl.name(lang).to_string();

        div()
            .id(format!("galtpl-{tpl_id}"))
            .w(px(184.0))
            .cursor_grab()
            .flex()
            .flex_col()
            .gap_2()
            .p_2p5()
            .rounded_xl()
            .border_1()
            .border_color(if is_custom {
                accent_violet().opacity(0.7)
            } else {
                t.border
            })
            .bg(t.background)
            .shadow_sm()
            .hover(|s| s.border_color(accent_violet()))
            .on_drag(
                DraggedTemplate { template: tpl_drag },
                move |_, _, _, cx| spawn_drag_ghost(drag_name.clone(), "icons/palette.svg", cx),
            )
            .child(template_mini_preview(&tpl, 118.0, lang, cx))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_0p5()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_1()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .truncate()
                                    .child(tpl.name(lang).to_string()),
                            )
                            .when(is_custom, |d| {
                                d.child(badge_tag(
                                    lang.pick("CỦA TÔI", "CUSTOM"),
                                    accent_violet_soft(dark),
                                    accent_violet_text(dark),
                                ))
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .text_size(px(10.0))
                            .text_color(t.muted_foreground)
                            .child(tpl.category.label(lang))
                            .child(tpl.layout.label(lang)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(
                        div().flex_1().child(
                            pill_chip(
                                format!("gal-one-{tpl_id}"),
                                lang.pick("Áp dụng", "Apply"),
                                false,
                                dark,
                                cx,
                            )
                            .px_2()
                            .py(px(3.0))
                            .text_size(px(10.5))
                            .flex()
                            .justify_center()
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.apply_template_to_slide(
                                    &tpl_one,
                                    this.selected_slide,
                                    window,
                                    cx,
                                );
                                this.stage_mode = StageMode::Editor;
                                cx.notify();
                            })),
                        ),
                    )
                    .child(
                        pill_chip(
                            format!("gal-all-{tpl_id}"),
                            lang.pick("Hết", "All"),
                            true,
                            dark,
                            cx,
                        )
                        .px_2()
                        .py(px(3.0))
                        .text_size(px(10.5))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.apply_template_to_all(&tpl_all, window, cx);
                            this.stage_mode = StageMode::Editor;
                            cx.notify();
                        })),
                    )
                    .child(
                        icon_btn(
                            format!("gal-dup-{tpl_id}"),
                            "icons/wand-sparkles.svg",
                            false,
                            cx,
                        )
                        .size(px(24.0))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.duplicate_template_as_custom(&tpl_dup, window, cx);
                            this.stage_mode = StageMode::Editor;
                            this.screenshot_inspector_tab = ScreenshotInspectorTab::Layers;
                            this.left_rail_tab = LeftRailTab::Slides;
                            cx.notify();
                        })),
                    )
                    .when(is_custom, |d| {
                        d.child(
                            icon_btn(format!("gal-del-{tpl_id}"), "icons/trash.svg", true, cx)
                                .size(px(24.0))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.delete_custom_template(&del_id, cx);
                                })),
                        )
                    }),
            )
    });

    div()
        .id("full-template-gallery-scroll")
        .size_full()
        .flex()
        .flex_col()
        .gap_4()
        .p_5()
        .child(
            section_card(cx)
                .bg(t.background)
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_0p5()
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_2()
                                        .child(
                                            section_header(
                                                "icons/layout-grid.svg",
                                                lang.pick(
                                                    "Thư viện 100+ Mẫu Thiết Kế",
                                                    "100+ Template Gallery",
                                                ),
                                                cx,
                                            ),
                                        )
                                        .child(badge_tag(
                                            format!("{shown_count} / {total_count}"),
                                            accent_violet_soft(dark),
                                            accent_violet_text(dark),
                                        )),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(t.muted_foreground)
                                        .child(lang.pick(
                                            "Kéo thả bất kỳ mẫu nào trực tiếp vào Slide bên trái, hoặc bấm nút Tùy biến (✨) để tạo mẫu riêng.",
                                            "Drag any template onto a Slide on the left, or click Customize (✨) to create your own.",
                                        )),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(div().w(px(190.0)).child(Input::new(&view.custom_template_name_input)))
                                .child(
                                    action_chip(
                                        "gal-save-custom",
                                        "icons/bookmark-plus.svg",
                                        lang.pick("Lưu Slide thành Mẫu", "Save Slide Preset"),
                                        true,
                                        cx,
                                    )
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.save_current_slide_as_custom_template(window, cx);
                                    })),
                                ),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_1p5()
                                .child(div().w(px(230.0)).child(Input::new(&view.template_search_input)))
                                .child(
                                    pill_chip(
                                        "galtone-all",
                                        lang.pick("Tất cả", "All"),
                                        view.template_tone_filter.is_none(),
                                        dark,
                                        cx,
                                    )
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.template_tone_filter = None;
                                        cx.notify();
                                    })),
                                )
                                .child(
                                    pill_chip(
                                        "galtone-dark",
                                        lang.pick("Tối", "Dark"),
                                        view.template_tone_filter == Some(false),
                                        dark,
                                        cx,
                                    )
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.template_tone_filter = Some(false);
                                        cx.notify();
                                    })),
                                )
                                .child(
                                    pill_chip(
                                        "galtone-light",
                                        lang.pick("Sáng", "Light"),
                                        view.template_tone_filter == Some(true),
                                        dark,
                                        cx,
                                    )
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.template_tone_filter = Some(true);
                                        cx.notify();
                                    })),
                                ),
                        ),
                )
                .child(div().flex().flex_wrap().gap_1p5().children(cat_chips)),
        )
        .when(empty_custom, |d| {
            d.child(
                section_card(cx)
                    .bg(t.background)
                    .items_center()
                    .py_10()
                    .child(ui_icon("icons/folder-heart.svg", 28.0, t.muted_foreground))
                    .child(
                        field_label(
                            if view.template_category_filter == Some(TemplateCategory::Custom) {
                                lang.pick(
                                    "Chưa có mẫu tự thiết kế nào — hãy chỉnh slide rồi bấm 'Lưu Slide thành Mẫu' ở trên.",
                                    "No custom templates yet — customize a slide and click 'Save Slide Preset' above.",
                                )
                            } else {
                                lang.pick(
                                    "Không tìm thấy mẫu phù hợp với bộ lọc hiện tại.",
                                    "No templates match the current search or filters.",
                                )
                            },
                            cx,
                        ),
                    ),
            )
        })
        .when(!empty_custom, |d| {
            d.child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_3()
                    .pb_6()
                    .children(cards),
            )
        })
}

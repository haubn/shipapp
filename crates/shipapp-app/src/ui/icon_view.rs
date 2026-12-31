use gpui_kit::component::ActiveTheme;
use gpui_kit::component::input::Input;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::slider::Slider;
use gpui_kit::component::switch::Switch;
use gpui_kit::{
    Context, ExternalPaths, FontWeight, InteractiveElement, IntoElement, ParentElement,
    RenderImage, StatefulInteractiveElement, Styled, div, prelude::FluentBuilder, px, rgb, rgba,
};
use shipapp_core::{TextKey, tr};
use std::sync::Arc;

use crate::ui::ShipAppView;
use crate::ui::helpers::{
    accent_violet_soft, accent_violet_text, badge_tag, canvas_well_bg, color_picker_row,
    drop_zone_card, field_label, icon_btn, section_card, section_header,
};

pub fn render_icon_view(view: &ShipAppView, cx: &mut Context<ShipAppView>) -> impl IntoElement {
    let t = cx.theme();
    let lang = view.ui_lang;
    let dark = view.dark_mode;
    let icon_cfg = &view.project.icon;

    let src_file = icon_cfg
        .source_path
        .as_deref()
        .and_then(|s| s.rsplit(['/', '\\']).next())
        .filter(|s| !s.is_empty());

    let preview_card = |title: &'static str,
                        spec: &'static str,
                        im: Option<&Arc<RenderImage>>,
                        tinted: bool| {
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap_2()
            .p_3p5()
            .rounded_2xl()
            .border_1()
            .border_color(t.border)
            .bg(t.background)
            .shadow_md()
            .child(
                div()
                    .p_2p5()
                    .rounded_xl()
                    .bg(if tinted {
                        rgba(0x33415538)
                    } else {
                        rgba(0x02061722)
                    })
                    .child(view.render_canvas_image(im, 124.0, 124.0)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_0p5()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(title),
                    )
                    .child(
                        div()
                            .text_size(px(10.0))
                            .text_color(t.muted_foreground)
                            .child(spec),
                    ),
            )
    };

    // Real-world iOS Home Screen context mockup
    let ios_home_mockup = div()
        .flex()
        .flex_col()
        .gap_2()
        .p_4()
        .rounded_2xl()
        .border_1()
        .border_color(t.border)
        .bg(rgb(0x1e293b))
        .shadow_lg()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(10.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgba(0xffffffb0))
                        .child("iOS Home Screen"),
                )
                .child(
                    div()
                        .text_size(px(10.0))
                        .text_color(rgba(0xffffff80))
                        .child("9:41"),
                ),
        )
        .child(
            div()
                .flex()
                .items_start()
                .gap_4()
                .pt_2()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap_1()
                        .child(
                            div()
                                .rounded_xl()
                                .overflow_hidden()
                                .shadow_md()
                                .child(view.render_canvas_image(
                                    view.icon_previews.ios_squircle.as_ref(),
                                    58.0,
                                    58.0,
                                )),
                        )
                        .child(
                            div()
                                .text_size(px(10.0))
                                .text_color(rgb(0xffffff))
                                .max_w(px(62.0))
                                .truncate()
                                .child(view.project.app_name.clone()),
                        ),
                )
                .children(
                    [
                        ("Mail", 0x2563eb),
                        ("Notes", 0xf59e0b),
                        ("Photos", 0xec4899),
                    ]
                    .into_iter()
                    .map(|(lbl, col)| {
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap_1()
                            .child(
                                div()
                                    .size(px(58.0))
                                    .rounded_xl()
                                    .bg(rgb(col))
                                    .opacity(0.65),
                            )
                            .child(
                                div()
                                    .text_size(px(10.0))
                                    .text_color(rgba(0xffffffb0))
                                    .child(lbl),
                            )
                    }),
                ),
        );

    // Real-world Google Play Store Listing Card mockup
    let play_card_mockup = div()
        .flex()
        .flex_col()
        .gap_2()
        .p_4()
        .rounded_2xl()
        .border_1()
        .border_color(t.border)
        .bg(t.background)
        .shadow_lg()
        .child(
            div()
                .text_size(px(10.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.muted_foreground)
                .child("Google Play Listing"),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap_3p5()
                .pt_1()
                .child(
                    div()
                        .rounded_xl()
                        .overflow_hidden()
                        .shadow_sm()
                        .child(view.render_canvas_image(
                            view.icon_previews.play_rounded.as_ref(),
                            62.0,
                            62.0,
                        )),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_0p5()
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::BOLD)
                                .child(view.project.app_name.clone()),
                        )
                        .child(
                            div()
                                .text_size(px(11.0))
                                .text_color(t.muted_foreground)
                                .child(if view.project.bundle_id.is_empty() {
                                    "vn.haubn.shipapp".to_string()
                                } else {
                                    view.project.bundle_id.clone()
                                }),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .mt_1()
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(0xfbbf24))
                                        .child("4.9 ★"),
                                )
                                .child(
                                    div()
                                        .px_3()
                                        .py(px(3.0))
                                        .rounded_full()
                                        .bg(rgb(0x01875f))
                                        .text_color(rgb(0xffffff))
                                        .text_size(px(11.0))
                                        .font_weight(FontWeight::BOLD)
                                        .child(lang.pick("Cài đặt", "Install")),
                                ),
                        ),
                ),
        );

    div()
        .size_full()
        .flex()
        .overflow_hidden()
        // Main preview well
        .child(
            div()
                .id("icon-stage-scroll")
                .flex_1()
                .min_w_0()
                .h_full()
                .bg(canvas_well_bg(dark))
                .overflow_y_scrollbar()
                .drag_over::<ExternalPaths>(|s, _, _, _| {
                    s.border_2()
                        .border_color(rgb(0x8b5cf6))
                        .bg(rgba(0x7c3aed18))
                })
                .on_drop(cx.listener(|this, paths: &ExternalPaths, window, cx| {
                    this.handle_drop_image_for_icon(paths, window, cx);
                }))
                .child(
                    div()
                        .w_full()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap_5()
                        .p_6()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child(tr(lang, TextKey::TabAppIcon)),
                                )
                                .child(badge_tag(
                                    "App Store 1024×1024 RGB",
                                    accent_violet_soft(dark),
                                    accent_violet_text(dark),
                                ))
                                .child(badge_tag(
                                    "Google Play 512×512 RGBA",
                                    rgba(0x10b98128).into(),
                                    rgb(0x34d399).into(),
                                )),
                        )
                        // 5 mask preview cards
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .justify_center()
                                .gap_3()
                                .child(preview_card(
                                    "iOS Squircle",
                                    "AppIcon.appiconset",
                                    view.icon_previews.ios_squircle.as_ref(),
                                    true,
                                ))
                                .child(preview_card(
                                    "App Store Raw",
                                    "1024×1024 • No Alpha",
                                    view.icon_previews.raw_square.as_ref(),
                                    false,
                                ))
                                .child(preview_card(
                                    "Google Play",
                                    "512×512 • ≤ 1024 KB",
                                    view.icon_previews.play_rounded.as_ref(),
                                    true,
                                ))
                                .child(preview_card(
                                    "Android Round",
                                    "mipmap-*/round",
                                    view.icon_previews.play_circle.as_ref(),
                                    true,
                                ))
                                .child(preview_card(
                                    "Adaptive FG",
                                    "66% safe zone • RGBA",
                                    view.icon_previews.adaptive_fg.as_ref(),
                                    true,
                                )),
                        )
                        // Real-world context showcase
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .justify_center()
                                .gap_4()
                                .child(ios_home_mockup)
                                .child(play_card_mockup),
                        )
                        // Small-size legibility strip
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .items_center()
                                .gap_2()
                                .px_5()
                                .py_3p5()
                                .rounded_2xl()
                                .border_1()
                                .border_color(t.border)
                                .bg(t.background)
                                .child(field_label(
                                    lang.pick(
                                        "Kiểm tra độ rõ ở kích thước nhỏ",
                                        "Small-size legibility check",
                                    ),
                                    cx,
                                ))
                                .child(
                                    div()
                                        .flex()
                                        .items_end()
                                        .gap_5()
                                        .children([96.0f32, 64.0, 48.0, 32.0].into_iter().map(
                                            |sz| {
                                                div()
                                                    .flex()
                                                    .flex_col()
                                                    .items_center()
                                                    .gap_1()
                                                    .child(view.render_canvas_image(
                                                        view.icon_previews.ios_squircle.as_ref(),
                                                        sz,
                                                        sz,
                                                    ))
                                                    .child(
                                                        div()
                                                            .text_size(px(10.0))
                                                            .text_color(t.muted_foreground)
                                                            .child(format!("{sz:.0}px")),
                                                    )
                                            },
                                        )),
                                ),
                        ),
                ),
        )
        // Right Inspector
        .child(
            div()
                .id("icon-inspector-scroll")
                .w(px(360.0))
                .h_full()
                .flex_shrink_0()
                .border_l_1()
                .border_color(t.border)
                .bg(t.background)
                .p_3()
                .overflow_y_scrollbar()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(
                            section_card(cx)
                                .child(section_header(
                                    "icons/star.svg",
                                    lang.pick("File biểu tượng nguồn", "Source Icon File"),
                                    cx,
                                ))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_1p5()
                                        .child(
                                            div().flex_1().min_w_0().child(
                                                drop_zone_card(
                                                    "icon-dz",
                                                    if src_file.is_some() {
                                                        "icons/check.svg"
                                                    } else {
                                                        "icons/upload.svg"
                                                    },
                                                    src_file.unwrap_or_else(|| {
                                                        lang.pick(
                                                            "Biểu tượng chữ cái mặc định",
                                                            "Built-in monogram emblem",
                                                        )
                                                    }),
                                                    lang.pick(
                                                        "Bấm hoặc kéo thả PNG / JPG / SVG",
                                                        "Click or drop PNG / JPG / SVG",
                                                    ),
                                                    src_file.is_some(),
                                                    dark,
                                                    cx,
                                                )
                                                .on_click(cx.listener(|this, _, window, cx| {
                                                    this.pick_icon_source(window, cx);
                                                }))
                                                .on_drop(cx.listener(
                                                    |this, paths: &ExternalPaths, window, cx| {
                                                        this.handle_drop_image_for_icon(
                                                            paths, window, cx,
                                                        );
                                                    },
                                                )),
                                            ),
                                        )
                                        .when(src_file.is_some(), |d| {
                                            d.child(
                                                icon_btn("icon-clr-src", "icons/x.svg", true, cx)
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.record_undo();
                                                        this.project.icon.source_path = None;
                                                        this.mark_dirty(cx);
                                                        this.schedule_render_all(cx);
                                                    })),
                                            )
                                        }),
                                ),
                        )
                        .child(
                            section_card(cx)
                                .child(section_header(
                                    "icons/type.svg",
                                    lang.pick("Thông tin ứng dụng", "App Identity"),
                                    cx,
                                ))
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap_1()
                                        .child(field_label(tr(lang, TextKey::LabelAppName), cx))
                                        .child(Input::new(&view.app_name_input)),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap_1()
                                        .child(field_label(tr(lang, TextKey::LabelBundleId), cx))
                                        .child(Input::new(&view.bundle_id_input)),
                                ),
                        )
                        .child(
                            section_card(cx)
                                .child(section_header(
                                    "icons/palette.svg",
                                    tr(lang, TextKey::SectionBackgroundColors),
                                    cx,
                                ))
                                .child(color_picker_row(
                                    lang.pick("Màu nền biểu tượng", "Icon Background"),
                                    &view.icon_bg_picker,
                                    cx,
                                ))
                                .when(icon_cfg.source_path.is_none(), |d| {
                                    d.child(color_picker_row(
                                        lang.pick("Màu nhấn Monogram", "Monogram Accent"),
                                        &view.icon_accent_picker,
                                        cx,
                                    ))
                                })
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap_1()
                                        .child(
                                            div()
                                                .flex()
                                                .justify_between()
                                                .child(field_label(
                                                    tr(lang, TextKey::LabelIconPadding),
                                                    cx,
                                                ))
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .text_color(t.muted_foreground)
                                                        .child(format!(
                                                            "{:.0}%",
                                                            icon_cfg.padding_pct
                                                        )),
                                                ),
                                        )
                                        .child(Slider::new(&view.icon_padding_slider)),
                                ),
                        )
                        .child(
                            section_card(cx)
                                .child(section_header(
                                    "icons/package.svg",
                                    lang.pick("Tùy chọn xuất Icon Pack", "Icon Pack Output"),
                                    cx,
                                ))
                                .child(
                                    Switch::new("sw-flatten-alpha")
                                        .checked(icon_cfg.flatten_alpha_for_app_store)
                                        .label(tr(lang, TextKey::LabelFlattenAlpha))
                                        .on_click(cx.listener(|this, checked: &bool, _, cx| {
                                            this.record_undo();
                                            this.project.icon.flatten_alpha_for_app_store =
                                                *checked;
                                            this.mark_dirty(cx);
                                            this.schedule_render_all(cx);
                                        })),
                                )
                                .child(
                                    Switch::new("sw-ios-iconset")
                                        .checked(view.project.export.include_ios_iconset)
                                        .label(tr(lang, TextKey::LabelIosIconset))
                                        .on_click(cx.listener(|this, checked: &bool, _, cx| {
                                            this.record_undo();
                                            this.project.export.include_ios_iconset = *checked;
                                            this.mark_dirty(cx);
                                        })),
                                )
                                .child(
                                    Switch::new("sw-android-mipmap")
                                        .checked(view.project.export.include_android_mipmap)
                                        .label(tr(lang, TextKey::LabelAndroidMipmap))
                                        .on_click(cx.listener(|this, checked: &bool, _, cx| {
                                            this.record_undo();
                                            this.project.export.include_android_mipmap = *checked;
                                            this.mark_dirty(cx);
                                        })),
                                ),
                        ),
                ),
        )
}

use gpui_kit::component::ActiveTheme;
use gpui_kit::component::input::Input;
use gpui_kit::component::slider::Slider;
use gpui_kit::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div, prelude::FluentBuilder, px, rgba,
};
use shipapp_core::{OverlayContent, ShapeKind};

use crate::ui::ShipAppView;
use crate::ui::drag::{DraggedPaletteItem, OverlayPreset, spawn_drag_ghost};
use crate::ui::helpers::{
    accent_violet, accent_violet_soft, accent_violet_text, action_chip, color_picker_row,
    drop_zone_card, field_label, icon_btn, pill_chip, section_card, section_header, ui_icon,
};

pub fn render_layers_inspector(
    view: &ShipAppView,
    cx: &mut Context<ShipAppView>,
) -> impl IntoElement {
    let t = cx.theme();
    let lang = view.ui_lang;
    let dark = view.dark_mode;
    let Some(slide) = view.project.slides.get(view.selected_slide) else {
        return div().into_any_element();
    };
    let overlay_count = slide.overlays.len();
    let has_offsets = slide.device_offset_x.abs() > 0.002
        || slide.device_offset_y.abs() > 0.002
        || slide.text_offset_y.abs() > 0.002;

    // 1. Draggable Elements Palette
    let palette_items = OverlayPreset::ALL.iter().map(|&preset| {
        let label = preset.label(lang);
        let icon = preset.icon();
        div()
            .id(format!("pal-{preset:?}"))
            .w(px(142.0))
            .cursor_grab()
            .flex()
            .items_center()
            .gap_1p5()
            .px_2()
            .py_1p5()
            .rounded_lg()
            .border_1()
            .border_color(t.border)
            .bg(t.secondary.opacity(0.32))
            .hover(|s| s.border_color(accent_violet()).bg(accent_violet_soft(dark)))
            .on_drag(
                DraggedPaletteItem { preset },
                move |_, _, _, cx| spawn_drag_ghost(label, icon, cx),
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                this.add_overlay_at(preset, 0.5, 0.72, window, cx);
            }))
            .child(ui_icon(icon, 13.0, accent_violet_text(dark)))
            .child(
                div()
                    .text_size(px(10.5))
                    .font_weight(FontWeight::MEDIUM)
                    .truncate()
                    .child(label),
            )
    });

    // 2. Layers list (topmost first)
    let layer_rows: Vec<_> = slide
        .overlays
        .iter()
        .enumerate()
        .rev()
        .map(|(idx, ov)| {
            let selected = view.selected_overlay == Some(idx);
            let visible = ov.visible;
            let label = ov.display_label(lang);
            let icon = match &ov.content {
                OverlayContent::BadgePill { .. } => "icons/badge-check.svg",
                OverlayContent::TextCallout { .. } => "icons/type.svg",
                OverlayContent::MetricCard { .. } => "icons/activity.svg",
                OverlayContent::Shape { .. } => "icons/shapes.svg",
                OverlayContent::ImageSticker { .. } => "icons/sticker.svg",
            };
            div()
                .id(format!("layer-row-{idx}"))
                .cursor_pointer()
                .flex()
                .items_center()
                .gap_1p5()
                .px_2()
                .py_1p5()
                .rounded_lg()
                .border_1()
                .border_color(if selected { accent_violet() } else { t.border })
                .bg(if selected {
                    accent_violet_soft(dark)
                } else {
                    t.secondary.opacity(0.24)
                })
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.select_overlay(Some(idx), window, cx);
                }))
                .child(ui_icon(
                    icon,
                    12.0,
                    if selected {
                        accent_violet_text(dark)
                    } else {
                        t.muted_foreground
                    },
                ))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_size(px(11.0))
                        .font_weight(if selected {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::MEDIUM
                        })
                        .truncate()
                        .text_color(if visible {
                            t.foreground
                        } else {
                            t.muted_foreground
                        })
                        .child(label),
                )
                .child(
                    icon_btn(
                        format!("lv-{idx}"),
                        if visible {
                            "icons/eye.svg"
                        } else {
                            "icons/eye-off.svg"
                        },
                        false,
                        cx,
                    )
                    .size(px(20.0))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.record_undo();
                        if let Some(ov_mut) = this
                            .project
                            .slides
                            .get_mut(this.selected_slide)
                            .and_then(|s| s.overlays.get_mut(idx))
                        {
                            ov_mut.visible = !ov_mut.visible;
                            this.mark_dirty(cx);
                            this.schedule_render_all(cx);
                        }
                    })),
                )
                .child(
                    icon_btn(format!("lzup-{idx}"), "icons/arrow-up.svg", false, cx)
                        .size(px(20.0))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            cx.stop_propagation();
                            this.move_overlay_z(idx, true, window, cx);
                        })),
                )
                .child(
                    icon_btn(format!("ldup-{idx}"), "icons/copy.svg", false, cx)
                        .size(px(20.0))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            cx.stop_propagation();
                            this.duplicate_overlay(idx, window, cx);
                        })),
                )
                .child(
                    icon_btn(format!("ldel-{idx}"), "icons/trash.svg", true, cx)
                        .size(px(20.0))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            cx.stop_propagation();
                            this.delete_overlay(idx, window, cx);
                        })),
                )
        })
        .collect();

    // 3. Selected Layer Properties
    let props_card = view
        .selected_overlay
        .and_then(|idx| slide.overlays.get(idx).map(|ov| (idx, ov.clone())))
        .map(|(sel_idx, ov)| {
            let content_editor = match &ov.content {
                OverlayContent::BadgePill { .. } => div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(field_label(lang.pick("Nội dung nhãn", "Badge Text"), cx))
                    .child(Input::new(&view.overlay_text_input))
                    .into_any_element(),
                OverlayContent::TextCallout { show_card, .. } => div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(field_label(lang.pick("Nội dung chữ nổi", "Callout Text"), cx))
                            .child(Input::new(&view.overlay_text_input)),
                    )
                    .child(
                        pill_chip(
                            "ov-toggle-card",
                            lang.pick("Hiện khung nền", "Show Card Frame"),
                            *show_card,
                            dark,
                            cx,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.record_undo();
                            if let Some(OverlayContent::TextCallout { show_card, .. }) = this
                                .project
                                .slides
                                .get_mut(this.selected_slide)
                                .and_then(|s| s.overlays.get_mut(sel_idx))
                                .map(|o| &mut o.content)
                            {
                                *show_card = !*show_card;
                                this.mark_dirty(cx);
                                this.schedule_render_all(cx);
                            }
                        })),
                    )
                    .into_any_element(),
                OverlayContent::MetricCard { .. } => div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(field_label(lang.pick("Giá trị (vd: 1M+)", "Metric Value"), cx))
                            .child(Input::new(&view.overlay_text_input)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(field_label(lang.pick("Nhãn phụ", "Metric Label"), cx))
                            .child(Input::new(&view.overlay_subtext_input)),
                    )
                    .into_any_element(),
                OverlayContent::Shape { shape } => {
                    let cur = *shape;
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_1()
                        .children(ShapeKind::ALL.iter().map(|&sk| {
                            pill_chip(
                                format!("ov-shape-{sk:?}"),
                                sk.label(lang),
                                sk == cur,
                                dark,
                                cx,
                            )
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.record_undo();
                                if let Some(OverlayContent::Shape { shape }) = this
                                    .project
                                    .slides
                                    .get_mut(this.selected_slide)
                                    .and_then(|s| s.overlays.get_mut(sel_idx))
                                    .map(|o| &mut o.content)
                                {
                                    *shape = sk;
                                    this.mark_dirty(cx);
                                    this.schedule_render_all(cx);
                                }
                            }))
                        }))
                        .into_any_element()
                }
                OverlayContent::ImageSticker { path } => {
                    let subtitle = if path.trim().is_empty() {
                        lang.pick("Bấm chọn PNG / JPG / WebP / SVG", "Click to pick PNG / JPG / SVG")
                            .to_string()
                    } else {
                        path.clone()
                    };
                    drop_zone_card(
                        "ov-pick-sticker",
                        "icons/sticker.svg",
                        lang.pick("Ảnh Sticker", "Sticker Image"),
                        subtitle,
                        !path.trim().is_empty(),
                        dark,
                        cx,
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.pick_overlay_sticker_image(sel_idx, window, cx);
                    }))
                    .into_any_element()
                }
            };

            section_card(cx)
                .child(section_header(
                    "icons/sliders-horizontal.svg",
                    lang.pick("Thuộc tính lớp đang chọn", "Selected Layer"),
                    cx,
                ))
                .child(content_editor)
                .child(color_picker_row(
                    lang.pick("Màu nền", "Background"),
                    &view.overlay_bg_picker,
                    cx,
                ))
                .child(color_picker_row(
                    lang.pick("Màu chữ / Viền", "Text / Stroke"),
                    &view.overlay_text_picker,
                    cx,
                ))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            div()
                                .flex()
                                .justify_between()
                                .child(field_label(lang.pick("Chiều rộng", "Width"), cx))
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(t.muted_foreground)
                                        .child(format!("{:.0}%", ov.width * 100.0)),
                                ),
                        )
                        .child(Slider::new(&view.overlay_width_slider)),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            div()
                                .flex()
                                .justify_between()
                                .child(field_label(lang.pick("Độ mờ (Opacity)", "Opacity"), cx))
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(t.muted_foreground)
                                        .child(format!("{:.0}%", ov.opacity * 100.0)),
                                ),
                        )
                        .child(Slider::new(&view.overlay_opacity_slider)),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            div()
                                .flex()
                                .justify_between()
                                .child(field_label(lang.pick("Góc xoay", "Rotation"), cx))
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(t.muted_foreground)
                                        .child(format!("{:.0}°", ov.rotation_deg)),
                                ),
                        )
                        .child(Slider::new(&view.overlay_rotation_slider)),
                )
                .child(
                    div()
                        .flex()
                        .gap_1p5()
                        .child(
                            div().flex_1().child(
                                action_chip(
                                    "ov-center-x",
                                    "icons/align-center-horizontal.svg",
                                    lang.pick("Căn giữa X", "Center X"),
                                    false,
                                    cx,
                                )
                                .w_full()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.record_undo();
                                    if let Some(o) = this
                                        .project
                                        .slides
                                        .get_mut(this.selected_slide)
                                        .and_then(|s| s.overlays.get_mut(sel_idx))
                                    {
                                        o.x = 0.5;
                                        this.mark_dirty(cx);
                                        this.schedule_render_all(cx);
                                    }
                                })),
                            ),
                        )
                        .child(
                            div().flex_1().child(
                                action_chip(
                                    "ov-center-y",
                                    "icons/align-center-vertical.svg",
                                    lang.pick("Căn giữa Y", "Center Y"),
                                    false,
                                    cx,
                                )
                                .w_full()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.record_undo();
                                    if let Some(o) = this
                                        .project
                                        .slides
                                        .get_mut(this.selected_slide)
                                        .and_then(|s| s.overlays.get_mut(sel_idx))
                                    {
                                        o.y = 0.5;
                                        this.mark_dirty(cx);
                                        this.schedule_render_all(cx);
                                    }
                                })),
                            ),
                        ),
                )
        });

    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(
            section_card(cx)
                .child(section_header(
                    "icons/shapes.svg",
                    lang.pick("Thành phần kéo thả (hoặc bấm)", "Drag Elements (or Click)"),
                    cx,
                ))
                .child(div().flex().flex_wrap().gap_1p5().children(palette_items)),
        )
        .child(
            section_card(cx)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(section_header(
                            "icons/layers.svg",
                            format!(
                                "{} ({overlay_count})",
                                lang.pick("Lớp trên Slide", "Slide Layers")
                            ),
                            cx,
                        ))
                        .when(has_offsets, |d| {
                            d.child(
                                pill_chip(
                                    "btn-reset-offsets",
                                    lang.pick("Đặt lại vị trí", "Reset Pos"),
                                    false,
                                    dark,
                                    cx,
                                )
                                .px_2()
                                .py(px(2.0))
                                .text_size(px(10.0))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.record_undo();
                                    if let Some(s) = this.project.slides.get_mut(this.selected_slide)
                                    {
                                        s.device_offset_x = 0.0;
                                        s.device_offset_y = 0.0;
                                        s.text_offset_y = 0.0;
                                        this.sync_controls_from_model(window, cx);
                                        this.mark_dirty(cx);
                                        this.schedule_render_all(cx);
                                    }
                                })),
                            )
                        }),
                )
                .when(overlay_count == 0, |d| {
                    d.child(
                        div()
                            .p_3()
                            .rounded_lg()
                            .border_1()
                            .border_color(t.border)
                            .bg(rgba(0x00000018))
                            .text_size(px(11.0))
                            .text_color(t.muted_foreground)
                            .child(lang.pick(
                                "Kéo thả thẻ/nhãn từ trên vào Canvas để tự thiết kế bố cục của riêng bạn.",
                                "Drag any element above onto the Canvas to build your custom layout.",
                            )),
                    )
                })
                .when(overlay_count > 0, |d| {
                    d.child(div().flex().flex_col().gap_1p5().children(layer_rows))
                }),
        )
        .when_some(props_card, |d, card| d.child(card))
        .child(
            section_card(cx)
                .child(section_header(
                    "icons/bookmark-plus.svg",
                    lang.pick("Lưu thiết kế thành Mẫu", "Save as Custom Preset"),
                    cx,
                ))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1p5()
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .child(Input::new(&view.custom_template_name_input)),
                        )
                        .child(
                            action_chip(
                                "btn-save-custom-tpl-ins",
                                "icons/bookmark-plus.svg",
                                lang.pick("Lưu", "Save"),
                                true,
                                cx,
                            )
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.save_current_slide_as_custom_template(window, cx);
                            })),
                        ),
                ),
        )
        .into_any_element()
}

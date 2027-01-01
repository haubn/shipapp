use gpui_kit::component::ActiveTheme;
use gpui_kit::component::input::{Input, Textarea};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::slider::Slider;
use gpui_kit::component::switch::Switch;
use gpui_kit::{
    Context, DragMoveEvent, ExternalPaths, FontWeight, InteractiveElement, IntoElement, ObjectFit,
    ParentElement, StatefulInteractiveElement, Styled, StyledImage, div, prelude::FluentBuilder,
    px, rgb, rgba,
};
use shipapp_core::{
    BackgroundStyle, DecorationStyle, DeviceFrameStyle, DeviceTarget, HexColor, SlideLayout,
    TextKey, tr,
};

use crate::ui::drag::{
    CanvasDragTarget, DraggedCanvasTarget, DraggedPaletteItem, DraggedSlide, DraggedTemplate,
    spawn_drag_ghost,
};
use crate::ui::helpers::{
    accent_violet, accent_violet_soft, accent_violet_text, action_chip, badge_tag, canvas_well_bg,
    color_picker_row, drop_zone_card, field_label, hud_bg, icon_btn, pill_chip, section_card,
    section_header, seg_item, toolbar_icon_btn, ui_icon, visual_slide_layout_card,
};
use crate::ui::layers_inspector::render_layers_inspector;
use crate::ui::templates_gallery::{render_full_template_gallery, render_left_rail_templates};
use crate::ui::{LeftRailTab, ScreenshotInspectorTab, ShipAppView, StageMode};

pub fn render_screenshots_view(
    view: &ShipAppView,
    cx: &mut Context<ShipAppView>,
) -> impl IntoElement {
    div()
        .size_full()
        .flex()
        .overflow_hidden()
        .child(render_left_rail(view, cx))
        .child(render_center_stage(view, cx))
        .child(render_right_inspector(view, cx))
}

// ---------------------------------------------------------------------------
// Left Rail: Slides | Templates
// ---------------------------------------------------------------------------

fn render_left_rail(view: &ShipAppView, cx: &mut Context<ShipAppView>) -> impl IntoElement {
    let (border_col, bg_col, sec_col, fg_col, muted_fg) = {
        let t = cx.theme();
        (t.border, t.background, t.secondary, t.foreground, t.muted_foreground)
    };
    let lang = view.ui_lang;
    let dark = view.dark_mode;
    let loc = view.project.active_locale.clone();
    let slide_count = view.project.slides.len();

    let rail_tabs = div()
        .flex()
        .gap_0p5()
        .p(px(3.0))
        .rounded_lg()
        .border_1()
        .border_color(border_col)
        .bg(sec_col.opacity(0.4))
        .child(
            div().flex_1().child(
                seg_item(
                    "rail-slides",
                    Some("icons/layers.svg"),
                    format!("Slides ({slide_count})"),
                    view.left_rail_tab == LeftRailTab::Slides,
                    dark,
                    cx,
                )
                .w_full()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.left_rail_tab = LeftRailTab::Slides;
                    cx.notify();
                })),
            ),
        )
        .child(
            div().flex_1().child(
                seg_item(
                    "rail-tpls",
                    Some("icons/palette.svg"),
                    format!(
                        "{} ({}+)",
                        lang.pick("Mẫu", "Presets"),
                        view.built_in_templates.len()
                    ),
                    view.left_rail_tab == LeftRailTab::Templates,
                    dark,
                    cx,
                )
                .w_full()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.left_rail_tab = LeftRailTab::Templates;
                    cx.notify();
                })),
            ),
        );

    let scroll_body = match view.left_rail_tab {
        LeftRailTab::Slides => {
            let slide_items = (0..slide_count).map(|idx| {
                let selected = idx == view.selected_slide;
                let thumb = view.slide_thumbs.get(idx).and_then(|o| o.clone());
                let txt = view.project.resolve_slide_text(idx, &loc);
                let headline_one = txt.headline.lines().next().unwrap_or("—").to_string();
                let slide_drag_lbl = format!("Slide {:02}", idx + 1);
                let has_real = view.project.slides[idx]
                    .screenshot_path
                    .as_ref()
                    .is_some_and(|s| !s.trim().is_empty())
                    || view.project.slides[idx]
                        .localized_screenshots
                        .contains_key(&loc);

                div()
                    .id(format!("slide-card-{idx}"))
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .gap_2p5()
                    .p_2()
                    .rounded_xl()
                    .border_1()
                    .border_color(if selected { accent_violet() } else { border_col })
                    .bg(if selected {
                        accent_violet_soft(dark)
                    } else {
                        sec_col.opacity(0.24)
                    })
                    .hover(|s| {
                        s.bg(if selected {
                            accent_violet_soft(dark)
                        } else {
                            sec_col.opacity(0.55)
                        })
                    })
                    .on_drag(DraggedSlide { index: idx }, move |_, _, _, cx| {
                        spawn_drag_ghost(slide_drag_lbl.clone(), "icons/grip-vertical.svg", cx)
                    })
                    .drag_over::<DraggedSlide>(|s, _, _, _| {
                        s.border_2().border_color(rgb(0x8b5cf6))
                    })
                    .on_drop(cx.listener(move |this, dragged: &DraggedSlide, window, cx| {
                        this.reorder_slide(dragged.index, idx, window, cx);
                    }))
                    .drag_over::<DraggedTemplate>(|s, _, _, _| {
                        s.border_2()
                            .border_color(rgb(0x10b981))
                            .bg(rgba(0x10b98120))
                    })
                    .on_drop(cx.listener(move |this, dragged: &DraggedTemplate, window, cx| {
                        this.apply_template_to_slide(&dragged.template, idx, window, cx);
                    }))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.select_slide(idx, window, cx);
                    }))
                    .child(
                        div()
                            .w(px(44.0))
                            .h(px(90.0))
                            .flex_shrink_0()
                            .rounded_md()
                            .overflow_hidden()
                            .border_1()
                            .border_color(if selected {
                                accent_violet()
                            } else {
                                border_col
                            })
                            .bg(rgb(0x0f172a))
                            .shadow_sm()
                            .when_some(thumb, |d, im| {
                                d.child(
                                    gpui_kit::img(im)
                                        .size_full()
                                        .object_fit(ObjectFit::Cover),
                                )
                            }),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap_1p5()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_1p5()
                                            .child(
                                                div()
                                                    .px_1p5()
                                                    .py(px(1.0))
                                                    .rounded_sm()
                                                    .bg(if selected {
                                                        accent_violet()
                                                    } else {
                                                        sec_col
                                                    })
                                                    .text_size(px(10.0))
                                                    .font_weight(FontWeight::BOLD)
                                                    .text_color(if selected {
                                                        rgb(0xffffff).into()
                                                    } else {
                                                        fg_col
                                                    })
                                                    .child(format!("{:02}", idx + 1)),
                                            )
                                            .child(if has_real {
                                                badge_tag(
                                                    "IMG",
                                                    rgba(0x10b98128).into(),
                                                    rgb(0x34d399).into(),
                                                )
                                            } else {
                                                badge_tag(
                                                    lang.pick("MẪU", "DEMO"),
                                                    sec_col,
                                                    muted_fg,
                                                )
                                            }),
                                    ),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .truncate()
                                    .child(headline_one),
                            )
                            .child(
                                div()
                                    .text_size(px(10.0))
                                    .text_color(muted_fg)
                                    .child(view.project.slides[idx].layout.label(lang)),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_0p5()
                                    .child(
                                        icon_btn(format!("up-{idx}"), "icons/arrow-up.svg", false, cx)
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                if idx > 0 {
                                                    this.record_undo();
                                                    this.project.slides.swap(idx, idx - 1);
                                                    if this.selected_slide == idx {
                                                        this.selected_slide = idx - 1;
                                                    }
                                                    this.sync_controls_from_model(window, cx);
                                                    this.mark_dirty(cx);
                                                    this.schedule_render_all(cx);
                                                }
                                            })),
                                    )
                                    .child(
                                        icon_btn(
                                            format!("dn-{idx}"),
                                            "icons/arrow-down.svg",
                                            false,
                                            cx,
                                        )
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            if idx + 1 < this.project.slides.len() {
                                                this.record_undo();
                                                this.project.slides.swap(idx, idx + 1);
                                                if this.selected_slide == idx {
                                                    this.selected_slide = idx + 1;
                                                }
                                                this.sync_controls_from_model(window, cx);
                                                this.mark_dirty(cx);
                                                this.schedule_render_all(cx);
                                            }
                                        })),
                                    )
                                    .child(
                                        icon_btn(format!("dup-{idx}"), "icons/copy.svg", false, cx)
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                this.record_undo();
                                                if let Some(new_idx) =
                                                    this.project.duplicate_slide(idx)
                                                {
                                                    this.selected_slide = new_idx;
                                                    this.sync_controls_from_model(window, cx);
                                                    this.mark_dirty(cx);
                                                    this.schedule_render_all(cx);
                                                }
                                            })),
                                    )
                                    .child(
                                        icon_btn(format!("del-{idx}"), "icons/trash.svg", true, cx)
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                if this.project.slides.len() > 1 {
                                                    this.record_undo();
                                                    this.project.slides.remove(idx);
                                                    this.selected_slide = this
                                                        .selected_slide
                                                        .min(this.project.slides.len().saturating_sub(1));
                                                    this.sync_controls_from_model(window, cx);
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
                .gap_2()
                .children(slide_items)
                .child(
                    action_chip(
                        "btn-add-slide",
                        "icons/plus.svg",
                        tr(lang, TextKey::ActionAddSlide),
                        true,
                        cx,
                    )
                    .w_full()
                    .py_2()
                    .mt_1()
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.add_slide_action(window, cx);
                    })),
                )
                .into_any_element()
        }
        LeftRailTab::Templates => render_left_rail_templates(view, cx).into_any_element(),
    };

    div()
        .w(px(262.0))
        .h_full()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .border_r_1()
        .border_color(border_col)
        .bg(bg_col)
        .child(div().p_2p5().border_b_1().border_color(border_col).child(rail_tabs))
        .child(
            div()
                .id("left-rail-scroll")
                .flex_1()
                .min_h_0()
                .p_2p5()
                .overflow_y_scrollbar()
                .child(scroll_body),
        )
}

// ---------------------------------------------------------------------------
// Center Stage: Editor Mode OR Live Storefront Preview
// ---------------------------------------------------------------------------

fn render_center_stage(view: &ShipAppView, cx: &mut Context<ShipAppView>) -> impl IntoElement {
    let (border_col, bg_col, sec_col) = {
        let t = cx.theme();
        (t.border, t.background, t.secondary)
    };
    let lang = view.ui_lang;
    let dark = view.dark_mode;
    let target = view.preview_target;

    let stage_switcher = div()
        .flex()
        .items_center()
        .gap_0p5()
        .p(px(2.0))
        .rounded_lg()
        .border_1()
        .border_color(border_col)
        .bg(sec_col.opacity(0.4))
        .child(
            seg_item(
                "st-editor",
                Some("icons/sliders-horizontal.svg"),
                lang.pick("Thiết kế", "Editor"),
                view.stage_mode == StageMode::Editor,
                dark,
                cx,
            )
            .px_2()
            .on_click(cx.listener(|this, _, _, cx| {
                this.stage_mode = StageMode::Editor;
                cx.notify();
            })),
        )
        .child(
            seg_item(
                "st-ios",
                Some("icons/store.svg"),
                "App Store",
                view.stage_mode == StageMode::StorefrontAppStore,
                dark,
                cx,
            )
            .px_2()
            .on_click(cx.listener(|this, _, _, cx| {
                this.stage_mode = StageMode::StorefrontAppStore;
                this.schedule_render_all(cx);
                cx.notify();
            })),
        )
        .child(
            seg_item(
                "st-play",
                Some("icons/store.svg"),
                "Play",
                view.stage_mode == StageMode::StorefrontGooglePlay,
                dark,
                cx,
            )
            .px_2()
            .on_click(cx.listener(|this, _, _, cx| {
                this.stage_mode = StageMode::StorefrontGooglePlay;
                this.schedule_render_all(cx);
                cx.notify();
            })),
        )
        .child(
            seg_item(
                "st-gallery",
                Some("icons/layout-grid.svg"),
                lang.pick("100+ Mẫu", "100+ Presets"),
                view.stage_mode == StageMode::TemplateGallery,
                dark,
                cx,
            )
            .px_2()
            .on_click(cx.listener(|this, _, _, cx| {
                this.stage_mode = StageMode::TemplateGallery;
                cx.notify();
            })),
        );

    let preview_targets = [
        (DeviceTarget::IosPhone63, "6.3\""),
        (DeviceTarget::IosPhone69, "6.9\""),
        (DeviceTarget::IosIpad13, "iPad"),
        (DeviceTarget::PlayPhonePortrait, "Play"),
        (DeviceTarget::PlayTablet10, "Tab"),
    ];

    let target_chips: Vec<_> = preview_targets
        .iter()
        .map(|&(tgt, short)| {
            let active = tgt == target;
            seg_item(format!("pt-{tgt:?}"), None, short, active, dark, cx)
                .px_2()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.preview_target = tgt;
                    this.schedule_render_all(cx);
                    cx.notify();
                }))
        })
        .collect();

    let stage_body = match view.stage_mode {
        StageMode::Editor => render_editor_canvas(view, cx).into_any_element(),
        StageMode::StorefrontAppStore => {
            render_storefront_preview(view, false, cx).into_any_element()
        }
        StageMode::StorefrontGooglePlay => {
            render_storefront_preview(view, true, cx).into_any_element()
        }
        StageMode::TemplateGallery => div()
            .id("gallery-stage-scroll")
            .size_full()
            .overflow_y_scrollbar()
            .child(render_full_template_gallery(view, cx))
            .into_any_element(),
    };

    div()
        .flex_1()
        .min_w_0()
        .h_full()
        .flex()
        .flex_col()
        .bg(canvas_well_bg(dark))
        .child(
            div()
                .flex_shrink_0()
                .px_3()
                .py_2()
                .border_b_1()
                .border_color(border_col)
                .bg(bg_col)
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap_2()
                .child(stage_switcher)
                .when(view.stage_mode == StageMode::Editor, |d| {
                    d.child(div().flex().flex_wrap().items_center().gap_1().children(target_chips))
                })
                .when(
                    matches!(
                        view.stage_mode,
                        StageMode::StorefrontAppStore | StageMode::StorefrontGooglePlay
                    ),
                    |d| {
                        d.child(badge_tag(
                            lang.pick("Mô phỏng trang Store thực tế", "Simulated Storefront Preview"),
                            accent_violet_soft(dark),
                            accent_violet_text(dark),
                        ))
                    },
                )
                .when(view.stage_mode == StageMode::TemplateGallery, |d| {
                    d.child(badge_tag(
                        format!(
                            "{}+ {}",
                            view.built_in_templates.len(),
                            lang.pick("mẫu kéo thả", "draggable presets")
                        ),
                        accent_violet_soft(dark),
                        accent_violet_text(dark),
                    ))
                }),
        )
        .child(div().flex_1().min_h_0().w_full().overflow_hidden().child(stage_body))
}

fn render_editor_canvas(view: &ShipAppView, cx: &mut Context<ShipAppView>) -> impl IntoElement {
    let t = cx.theme();
    let lang = view.ui_lang;
    let dark = view.dark_mode;
    let target = view.preview_target;
    let zoom = view.canvas_zoom.unwrap_or(1.0);
    let zoom_label = match view.canvas_zoom {
        None => "Fit".to_string(),
        Some(z) => format!("{:.0}%", z * 100.0),
    };

    let aspect = target.width() as f32 / target.height() as f32;
    let base_max_h = 540.0f32 * zoom;
    let base_max_w = 560.0f32 * zoom;
    let (canvas_w, canvas_h) = {
        let w = base_max_h * aspect;
        if w <= base_max_w {
            (w, base_max_h)
        } else {
            (base_max_w, base_max_w / aspect)
        }
    };

    let slide_has_real_img = view
        .project
        .resolve_slide_screenshot(
            view.selected_slide,
            &view.project.active_locale,
            view.project_dir().as_deref(),
        )
        .is_some();

    let can_prev = view.selected_slide > 0;
    let can_next = view.selected_slide + 1 < view.project.slides.len();

    let slide_opt = view.project.slides.get(view.selected_slide);
    let (
        slide_layout,
        slide_dev_ox,
        slide_dev_oy,
        slide_text_oy,
        overlay_handles,
    ) = if let Some(slide) = slide_opt {
        let ovs: Vec<_> = slide
            .overlays
            .iter()
            .enumerate()
            .filter(|(_, ov)| ov.visible)
            .map(|(oi, ov)| (oi, ov.x, ov.y, ov.width, ov.height, ov.display_label(lang)))
            .collect();
        (
            slide.layout,
            slide.device_offset_x,
            slide.device_offset_y,
            slide.text_offset_y,
            ovs,
        )
    } else {
        (SlideLayout::TextTop, 0.0, 0.0, 0.0, Vec::new())
    };
    let bounds_cell = view.canvas_bounds.clone();
    let text_drag_lbl = lang.pick("Kéo khối chữ", "Drag text block").to_string();
    let dev_drag_lbl = lang.pick("Kéo khung thiết bị", "Drag device frame").to_string();
    let selected_ov = view.selected_overlay;
    let show_handles = view.show_canvas_handles;
    let snap_x = view.snap_guide_x;
    let snap_y = view.snap_guide_y;

    let (tx_frac, ty_frac, tw_frac, th_frac, dx_frac, dy_frac, dw_frac, dh_frac) =
        match slide_layout {
            SlideLayout::TextBottom => (
                0.08,
                0.70 + slide_text_oy,
                0.84,
                0.24,
                0.20 + slide_dev_ox,
                0.08 + slide_dev_oy,
                0.60,
                0.60,
            ),
            SlideLayout::SplitLeft => (
                0.04,
                0.08 + slide_text_oy,
                0.56,
                0.24,
                0.26 + slide_dev_ox,
                0.30 + slide_dev_oy,
                0.62,
                0.62,
            ),
            SlideLayout::SplitRight => (
                0.40,
                0.08 + slide_text_oy,
                0.56,
                0.24,
                0.12 + slide_dev_ox,
                0.30 + slide_dev_oy,
                0.62,
                0.62,
            ),
            _ => (
                0.08,
                0.05 + slide_text_oy,
                0.84,
                0.24,
                0.20 + slide_dev_ox,
                0.30 + slide_dev_oy,
                0.60,
                0.62,
            ),
        };

    let ov_handle_els: Vec<_> = overlay_handles
        .into_iter()
        .map(|(oi, ox, oy, ow, oh, label)| {
            let bw = (ow * canvas_w).max(36.0);
            let bh = (oh * canvas_h).max(24.0);
            let left = (ox * canvas_w - bw * 0.5).clamp(0.0, (canvas_w - bw).max(0.0));
            let top = (oy * canvas_h - bh * 0.5).clamp(0.0, (canvas_h - bh).max(0.0));
            let is_sel = selected_ov == Some(oi);
            let ghost_lbl = label.clone();

            div()
                .id(format!("canvas-ov-{oi}"))
                .absolute()
                .left(px(left))
                .top(px(top))
                .w(px(bw))
                .h(px(bh))
                .rounded_md()
                .cursor_grab()
                .border_color(if is_sel {
                    rgb(0x8b5cf6)
                } else {
                    rgba(0xffffff00)
                })
                .when(is_sel, |d| d.border_2().bg(rgba(0x8b5cf614)))
                .when(!is_sel, |d| {
                    d.border_1().hover(|s| {
                        s.border_color(rgba(0x8b5cf6aa))
                            .bg(rgba(0x8b5cf610))
                    })
                })
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.select_overlay(Some(oi), window, cx);
                }))
                .on_drag(
                    DraggedCanvasTarget {
                        target: CanvasDragTarget::Overlay(oi),
                        start_offset_x: ox,
                        start_offset_y: oy,
                    },
                    move |_, _, _, cx| spawn_drag_ghost(ghost_lbl.clone(), "icons/move.svg", cx),
                )
                .when(is_sel, |d| {
                    d.child(
                        div()
                            .id(format!("canvas-ov-del-{oi}"))
                            .absolute()
                            .top(px(-9.0))
                            .right(px(-9.0))
                            .size(px(18.0))
                            .rounded_full()
                            .bg(rgb(0xef4444))
                            .text_color(rgb(0xffffff))
                            .text_size(px(11.0))
                            .font_weight(FontWeight::BOLD)
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .shadow_sm()
                            .on_click(cx.listener(move |this, _, window, cx| {
                                cx.stop_propagation();
                                this.delete_overlay(oi, window, cx);
                            }))
                            .child("×"),
                    )
                })
        })
        .collect();

    div()
        .id("editor-drop-stage")
        .size_full()
        .flex()
        .flex_col()
        .drag_over::<ExternalPaths>(|s, _, _, _| {
            s.border_2()
                .border_color(rgb(0x8b5cf6))
                .bg(rgba(0x7c3aed18))
        })
        .on_drop(cx.listener(|this, paths: &ExternalPaths, window, cx| {
            this.handle_drop_image_for_slide(paths, false, window, cx);
        }))
        .drag_over::<DraggedTemplate>(|s, _, _, _| {
            s.border_2()
                .border_color(rgb(0x10b981))
                .bg(rgba(0x10b98114))
        })
        .on_drop(cx.listener(|this, dragged: &DraggedTemplate, window, cx| {
            let idx = this.selected_slide;
            this.apply_template_to_slide(&dragged.template, idx, window, cx);
        }))
        .child(
            div()
                .id("editor-canvas-scroll")
                .flex_1()
                .min_h_0()
                .overflow_y_scrollbar()
                .child(
                    div()
                        .w_full()
                        .min_h_full()
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap_2p5()
                        .py_3()
                        .px_5()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .when(target.is_required_default(), |d| {
                                    d.child(badge_tag(
                                        tr(lang, TextKey::LabelRequired),
                                        accent_violet_soft(dark),
                                        accent_violet_text(dark),
                                    ))
                                })
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(t.muted_foreground)
                                        .child(format!("{} × {} px", target.width(), target.height())),
                                ),
                        )
                        .child(
                            div()
                                .p_1p5()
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
                                        .id("interactive-preview-canvas")
                                        .relative()
                                        .w(px(canvas_w))
                                        .h(px(canvas_h))
                                        .rounded_xl()
                                        .overflow_hidden()
                                        .drag_over::<DraggedTemplate>(|s, _, _, _| {
                                            s.border_2().border_color(rgb(0x10b981))
                                        })
                                        .on_drop(cx.listener(
                                            |this, dragged: &DraggedTemplate, window, cx| {
                                                let idx = this.selected_slide;
                                                this.apply_template_to_slide(
                                                    &dragged.template,
                                                    idx,
                                                    window,
                                                    cx,
                                                );
                                            },
                                        ))
                                        .drag_over::<DraggedPaletteItem>(|s, _, _, _| {
                                            s.border_2()
                                                .border_color(rgb(0x8b5cf6))
                                                .bg(rgba(0x8b5cf618))
                                        })
                                        .on_drop(cx.listener(
                                            |this, dragged: &DraggedPaletteItem, window, cx| {
                                                let (nx, ny) = this.normalized_drop_point(window);
                                                this.add_overlay_at(
                                                    dragged.preset,
                                                    nx,
                                                    ny,
                                                    window,
                                                    cx,
                                                );
                                            },
                                        ))
                                        .on_drag_move(cx.listener(
                                            |this,
                                             ev: &DragMoveEvent<DraggedCanvasTarget>,
                                             _,
                                             cx| {
                                                let drag = *ev.drag(cx);
                                                this.handle_canvas_drag_move(&drag, ev, cx);
                                            },
                                        ))
                                        .on_drop(cx.listener(
                                            |this, _: &DraggedCanvasTarget, window, cx| {
                                                this.finish_canvas_drag(window, cx);
                                            },
                                        ))
                                        .child(view.render_canvas_image(
                                            view.main_preview.as_ref(),
                                            canvas_w,
                                            canvas_h,
                                        ))
                                        .child(
                                            gpui_kit::canvas(
                                                move |bounds, _, _| {
                                                    bounds_cell.set(Some(bounds));
                                                },
                                                |_, _, _, _| {},
                                            )
                                            .absolute()
                                            .inset_0(),
                                        )
                                        .when(show_handles, |d| {
                                            let t_left = (tx_frac * canvas_w)
                                                .clamp(0.0, canvas_w * 0.8);
                                            let t_top = (ty_frac * canvas_h)
                                                .clamp(0.0, canvas_h * 0.82);
                                            let d_left = (dx_frac * canvas_w)
                                                .clamp(0.0, canvas_w * 0.72);
                                            let d_top = (dy_frac * canvas_h)
                                                .clamp(0.0, canvas_h * 0.72);
                                            let t_lbl = text_drag_lbl.clone();
                                            let d_lbl = dev_drag_lbl.clone();

                                            d.child(
                                                div()
                                                    .id("canvas-drag-text")
                                                    .absolute()
                                                    .left(px(t_left))
                                                    .top(px(t_top))
                                                    .w(px(tw_frac * canvas_w))
                                                    .h(px(th_frac * canvas_h))
                                                    .rounded_md()
                                                    .cursor_grab()
                                                    .border_1()
                                                    .border_color(rgba(0xffffff00))
                                                    .hover(|s| {
                                                        s.border_color(rgba(0x8b5cf6aa))
                                                            .bg(rgba(0x8b5cf60d))
                                                    })
                                                    .on_drag(
                                                        DraggedCanvasTarget {
                                                            target: CanvasDragTarget::TextBlock,
                                                            start_offset_x: 0.0,
                                                            start_offset_y: slide_text_oy,
                                                        },
                                                        move |_, _, _, cx| {
                                                            spawn_drag_ghost(
                                                                t_lbl.clone(),
                                                                "icons/type.svg",
                                                                cx,
                                                            )
                                                        },
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .id("canvas-drag-device")
                                                    .absolute()
                                                    .left(px(d_left))
                                                    .top(px(d_top))
                                                    .w(px(dw_frac * canvas_w))
                                                    .h(px(dh_frac * canvas_h))
                                                    .rounded_xl()
                                                    .cursor_grab()
                                                    .border_1()
                                                    .border_color(rgba(0xffffff00))
                                                    .hover(|s| {
                                                        s.border_color(rgba(0x38bdf8aa))
                                                            .bg(rgba(0x38bdf80d))
                                                    })
                                                    .on_drag(
                                                        DraggedCanvasTarget {
                                                            target: CanvasDragTarget::Device,
                                                            start_offset_x: slide_dev_ox,
                                                            start_offset_y: slide_dev_oy,
                                                        },
                                                        move |_, _, _, cx| {
                                                            spawn_drag_ghost(
                                                                d_lbl.clone(),
                                                                "icons/smartphone.svg",
                                                                cx,
                                                            )
                                                        },
                                                    ),
                                            )
                                            .children(ov_handle_els)
                                            .when_some(snap_x, |d2, gx| {
                                                d2.child(
                                                    div()
                                                        .absolute()
                                                        .left(px(gx * canvas_w))
                                                        .top_0()
                                                        .w(px(1.5))
                                                        .h_full()
                                                        .bg(rgb(0xec4899)),
                                                )
                                            })
                                            .when_some(snap_y, |d2, gy| {
                                                d2.child(
                                                    div()
                                                        .absolute()
                                                        .left_0()
                                                        .top(px(gy * canvas_h))
                                                        .w_full()
                                                        .h(px(1.5))
                                                        .bg(rgb(0xec4899)),
                                                )
                                            })
                                        }),
                                ),
                        )
                        .when(!slide_has_real_img, |d| {
                            d.child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .text_size(px(11.0))
                                    .text_color(t.muted_foreground)
                                    .child(ui_icon("icons/upload.svg", 12.0, t.muted_foreground))
                                    .child(lang.pick(
                                        "Kéo thả ảnh PNG/JPG trực tiếp vào canvas để thay giao diện mẫu",
                                        "Drop a PNG/JPG screenshot directly onto the canvas",
                                    )),
                            )
                        }),
                ),
        )
        // Dedicated Bottom Studio HUD Pill row (no overlap with canvas or hint)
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
                        .gap_1p5()
                        .px_2p5()
                        .py_1p5()
                        .rounded_full()
                        .border_1()
                        .border_color(t.border)
                        .bg(hud_bg(dark))
                        .shadow_lg()
                        .child(
                            toolbar_icon_btn(
                                "hud-prev",
                                "icons/arrow-up.svg",
                                false,
                                !can_prev,
                                lang.pick("Slide trước", "Previous slide"),
                                None,
                                dark,
                                cx,
                            )
                            .when(can_prev, |d| {
                                d.on_click(cx.listener(|this, _, window, cx| {
                                    this.select_slide(this.selected_slide - 1, window, cx);
                                }))
                            }),
                        )
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .px_1()
                                .child(format!(
                                    "{} / {}",
                                    view.selected_slide + 1,
                                    view.project.slides.len()
                                )),
                        )
                        .child(
                            toolbar_icon_btn(
                                "hud-next",
                                "icons/arrow-down.svg",
                                false,
                                !can_next,
                                lang.pick("Slide sau", "Next slide"),
                                None,
                                dark,
                                cx,
                            )
                            .when(can_next, |d| {
                                d.on_click(cx.listener(|this, _, window, cx| {
                                    this.select_slide(this.selected_slide + 1, window, cx);
                                }))
                            }),
                        )
                        .child(div().w(px(1.0)).h(px(18.0)).bg(t.border).mx_1())
                        .child(
                            toolbar_icon_btn(
                                "hud-zoom-out",
                                "icons/zoom-out.svg",
                                false,
                                false,
                                lang.pick("Thu nhỏ", "Zoom out"),
                                None,
                                dark,
                                cx,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.zoom_out(cx);
                            })),
                        )
                        .child(
                            div()
                                .id("hud-zoom-reset")
                                .cursor_pointer()
                                .px_1p5()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(t.muted_foreground)
                                .hover(|s| s.text_color(t.foreground))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.zoom_reset(cx);
                                }))
                                .child(zoom_label),
                        )
                        .child(
                            toolbar_icon_btn(
                                "hud-zoom-in",
                                "icons/zoom-in.svg",
                                false,
                                false,
                                lang.pick("Phóng to", "Zoom in"),
                                None,
                                dark,
                                cx,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.zoom_in(cx);
                            })),
                        )
                        .child(div().w(px(1.0)).h(px(18.0)).bg(t.border).mx_1())
                        .child(
                            toolbar_icon_btn(
                                "hud-toggle-handles",
                                "icons/move.svg",
                                view.show_canvas_handles,
                                false,
                                lang.pick(
                                    "Bật/tắt khung kéo thả trên canvas",
                                    "Toggle canvas drag handles",
                                ),
                                None,
                                dark,
                                cx,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.show_canvas_handles = !this.show_canvas_handles;
                                cx.notify();
                            })),
                        )
                        .child(div().w(px(1.0)).h(px(18.0)).bg(t.border).mx_1())
                        .child(
                            action_chip(
                                "hud-pick-shot",
                                "icons/image.svg",
                                tr(lang, TextKey::ActionPickImage),
                                !slide_has_real_img,
                                cx,
                            )
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.pick_slide_screenshot(false, window, cx);
                            })),
                        ),
                ),
        )
}

fn render_storefront_preview(
    view: &ShipAppView,
    is_play: bool,
    cx: &mut Context<ShipAppView>,
) -> impl IntoElement {
    let t = cx.theme();
    let lang = view.ui_lang;
    let icon_img = if is_play {
        view.icon_previews.play_rounded.as_ref()
    } else {
        view.icon_previews.ios_squircle.as_ref()
    };
    let cta_bg = if is_play {
        rgb(0x01875f)
    } else {
        rgb(0x007aff)
    };
    let cta_label = if is_play {
        lang.pick("Cài đặt", "Install")
    } else {
        lang.pick("NHẬN", "GET")
    };
    let loc = &view.project.active_locale;
    let slide_h = if is_play { 310.0 } else { 330.0 };
    let slide_w = if is_play {
        slide_h * (1080.0 / 1920.0)
    } else {
        slide_h * (1206.0 / 2622.0)
    };

    let gallery_cards = (0..view.project.slides.len()).map(|idx| {
        let im = view.storefront_thumbs.get(idx).and_then(|o| o.clone());
        let selected = idx == view.selected_slide;
        div()
            .id(format!("sf-slide-{idx}"))
            .cursor_pointer()
            .flex_shrink_0()
            .rounded_2xl()
            .overflow_hidden()
            .border_2()
            .border_color(if selected { accent_violet() } else { t.border })
            .shadow_md()
            .hover(|s| s.border_color(accent_violet()))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.select_slide(idx, window, cx);
                this.stage_mode = StageMode::Editor;
                cx.notify();
            }))
            .child(view.render_canvas_image(im.as_ref(), slide_w, slide_h))
    });

    div()
        .id("storefront-scroll")
        .size_full()
        .overflow_y_scrollbar()
        .child(
            div()
                .w_full()
                .p_6()
                .flex()
                .flex_col()
                .items_center()
                .gap_5()
                .child(
                    div()
                        .w_full()
                        .max_w(px(860.0))
                        .p_5()
                        .rounded_2xl()
                        .border_1()
                        .border_color(t.border)
                        .bg(t.background)
                        .shadow_lg()
                        .flex()
                        .flex_col()
                        .gap_5()
                        // Store Listing Header
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_4()
                                .child(
                                    div()
                                        .size(px(82.0))
                                        .flex_shrink_0()
                                        .rounded_2xl()
                                        .overflow_hidden()
                                        .shadow_md()
                                        .child(view.render_canvas_image(icon_img, 82.0, 82.0)),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .flex()
                                        .flex_col()
                                        .gap_1()
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .gap_2()
                                                .child(
                                                    div()
                                                        .text_xl()
                                                        .font_weight(FontWeight::BOLD)
                                                        .child(view.project.app_name.clone()),
                                                )
                                                .child(badge_tag(
                                                    loc.clone(),
                                                    t.secondary,
                                                    t.muted_foreground,
                                                )),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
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
                                                .gap_3()
                                                .mt_1()
                                                .child(
                                                    div()
                                                        .px_4()
                                                        .py_1()
                                                        .rounded_full()
                                                        .bg(cta_bg)
                                                        .text_color(rgb(0xffffff))
                                                        .text_xs()
                                                        .font_weight(FontWeight::BOLD)
                                                        .child(cta_label),
                                                )
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .text_color(rgb(0xfbbf24))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .child("4.9 ★"),
                                                )
                                                .child(
                                                    div()
                                                        .text_size(px(11.0))
                                                        .text_color(t.muted_foreground)
                                                        .child(if is_play {
                                                            "Google Play Store"
                                                        } else {
                                                            "Apple App Store"
                                                        }),
                                                ),
                                        ),
                                ),
                        )
                        // Feature Graphic Banner (Google Play only)
                        .when(is_play, |d| {
                            d.child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .child(field_label("Feature Graphic (1024 × 500)", cx))
                                    .child(
                                        div()
                                            .w_full()
                                            .rounded_xl()
                                            .overflow_hidden()
                                            .border_1()
                                            .border_color(t.border)
                                            .child(view.render_canvas_image(
                                                view.feature_graphic_preview.as_ref(),
                                                615.0,
                                                300.0,
                                            )),
                                    ),
                            )
                        })
                        // Screenshots Strip
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_2()
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .child(field_label(
                                            lang.pick(
                                                "Bộ ảnh hiển thị trên Store (bấm vào ảnh để chỉnh sửa)",
                                                "Store Listing Gallery (click any slide to edit)",
                                            ),
                                            cx,
                                        ))
                                        .child(
                                            div()
                                                .text_size(px(11.0))
                                                .text_color(t.muted_foreground)
                                                .child(format!(
                                                    "{} slides",
                                                    view.project.slides.len()
                                                )),
                                        ),
                                )
                                .child(
                                    div()
                                        .id("sf-gallery-row")
                                        .flex()
                                        .flex_wrap()
                                        .gap_3()
                                        .children(gallery_cards),
                                ),
                        ),
                ),
        )
}

// ---------------------------------------------------------------------------
// Right Inspector: Content | Design | Device
// ---------------------------------------------------------------------------

fn render_right_inspector(view: &ShipAppView, cx: &mut Context<ShipAppView>) -> impl IntoElement {
    let (border_col, bg_col, sec_col, muted_fg) = {
        let t = cx.theme();
        (t.border, t.background, t.secondary, t.muted_foreground)
    };
    let lang = view.ui_lang;
    let dark = view.dark_mode;
    let loc = view.project.active_locale.clone();
    let Some(slide) = view.project.slides.get(view.selected_slide) else {
        return div().w(px(348.0)).into_any_element();
    };

    let ov_count = slide.overlays.len();
    let layers_lbl = if ov_count > 0 {
        format!("{}·{ov_count}", lang.pick("Lớp", "Layers"))
    } else {
        lang.pick("Lớp", "Layers").to_string()
    };

    let ins_tabs = div()
        .flex()
        .gap_0p5()
        .p(px(2.0))
        .rounded_lg()
        .border_1()
        .border_color(border_col)
        .bg(sec_col.opacity(0.4))
        .child(
            div().flex_1().min_w_0().child(
                seg_item(
                    "ins-tab-content",
                    Some("icons/type.svg"),
                    lang.pick("Nội dung", "Content"),
                    view.screenshot_inspector_tab == ScreenshotInspectorTab::Content,
                    dark,
                    cx,
                )
                .w_full()
                .px_1()
                .py_1()
                .text_size(px(11.0))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.screenshot_inspector_tab = ScreenshotInspectorTab::Content;
                    cx.notify();
                })),
            ),
        )
        .child(
            div().flex_1().min_w_0().child(
                seg_item(
                    "ins-tab-design",
                    Some("icons/palette.svg"),
                    lang.pick("Thiết kế", "Design"),
                    view.screenshot_inspector_tab == ScreenshotInspectorTab::Design,
                    dark,
                    cx,
                )
                .w_full()
                .px_1()
                .py_1()
                .text_size(px(11.0))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.screenshot_inspector_tab = ScreenshotInspectorTab::Design;
                    cx.notify();
                })),
            ),
        )
        .child(
            div().flex_1().min_w_0().child(
                seg_item(
                    "ins-tab-layers",
                    Some("icons/layers.svg"),
                    layers_lbl,
                    view.screenshot_inspector_tab == ScreenshotInspectorTab::Layers,
                    dark,
                    cx,
                )
                .w_full()
                .px_1()
                .py_1()
                .text_size(px(11.0))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.screenshot_inspector_tab = ScreenshotInspectorTab::Layers;
                    cx.notify();
                })),
            ),
        )
        .child(
            div().flex_1().min_w_0().child(
                seg_item(
                    "ins-tab-device",
                    Some("icons/smartphone.svg"),
                    lang.pick("Thiết bị", "Device"),
                    view.screenshot_inspector_tab == ScreenshotInspectorTab::Device,
                    dark,
                    cx,
                )
                .w_full()
                .px_1()
                .py_1()
                .text_size(px(11.0))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.screenshot_inspector_tab = ScreenshotInspectorTab::Device;
                    cx.notify();
                })),
            ),
        );

    let panel_content = match view.screenshot_inspector_tab {
        ScreenshotInspectorTab::Content => {
            let base_file = slide
                .screenshot_path
                .as_deref()
                .and_then(|s| s.rsplit(['/', '\\']).next())
                .filter(|s| !s.is_empty());
            let loc_file = slide
                .localized_screenshots
                .get(&loc)
                .and_then(|s| s.rsplit(['/', '\\']).next())
                .filter(|s| !s.is_empty());
            let cur_font = slide.font_family.clone();
            let head_scale = slide.headline_scale;
            let loc_is_rtl = shipapp_core::is_rtl_locale(&loc);
            let loc_head_empty = slide
                .texts
                .get(&loc)
                .is_none_or(|tx| tx.headline.trim().is_empty());

            let font_chips = [
                (
                    "Sans-Serif",
                    lang.pick("Auto (Đa ngôn ngữ)", "Auto (Multilingual)"),
                ),
                ("DejaVu Sans", "DejaVu Sans"),
                ("Liberation Sans", "Liberation Sans"),
            ]
            .into_iter()
            .map(|(fam, lbl)| {
                let active = cur_font.eq_ignore_ascii_case(fam)
                    || (fam == "Sans-Serif" && cur_font.trim().is_empty());
                pill_chip(format!("font-{fam}"), lbl, active, dark, cx).on_click(cx.listener(
                    move |this, _, _, cx| {
                        this.record_undo();
                        if let Some(s) = this.project.slides.get_mut(this.selected_slide) {
                            s.font_family = fam.to_string();
                            this.mark_dirty(cx);
                            this.schedule_render_all(cx);
                        }
                    },
                ))
            });

            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(
                    section_card(cx)
                        .child(section_header(
                            "icons/image.svg",
                            tr(lang, TextKey::SectionScreenshotImage),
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
                                            "dz-base",
                                            if base_file.is_some() {
                                                "icons/check.svg"
                                            } else {
                                                "icons/upload.svg"
                                            },
                                            base_file.unwrap_or_else(|| {
                                                lang.pick("Ảnh gốc (mọi ngôn ngữ)", "Base screenshot")
                                            }),
                                            lang.pick(
                                                "Bấm hoặc kéo thả PNG/JPG/WebP",
                                                "Click or drop PNG/JPG/WebP",
                                            ),
                                            base_file.is_some(),
                                            dark,
                                            cx,
                                        )
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.pick_slide_screenshot(false, window, cx);
                                        }))
                                        .on_drop(cx.listener(
                                            |this, paths: &ExternalPaths, window, cx| {
                                                this.handle_drop_image_for_slide(
                                                    paths, false, window, cx,
                                                );
                                            },
                                        )),
                                    ),
                                )
                                .when(base_file.is_some(), |d| {
                                    d.child(icon_btn("ins-clr-base", "icons/x.svg", true, cx).on_click(
                                        cx.listener(|this, _, _, cx| {
                                            this.record_undo();
                                            if let Some(s) =
                                                this.project.slides.get_mut(this.selected_slide)
                                            {
                                                s.screenshot_path = None;
                                                this.mark_dirty(cx);
                                                this.schedule_render_all(cx);
                                            }
                                        }),
                                    ))
                                }),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_1p5()
                                .child(
                                    div().flex_1().min_w_0().child(
                                        drop_zone_card(
                                            "dz-loc",
                                            "icons/globe.svg",
                                            loc_file.map(|s| s.to_string()).unwrap_or_else(|| {
                                                format!(
                                                    "{} ({loc})",
                                                    lang.pick("Ảnh riêng", "Locale override")
                                                )
                                            }),
                                            lang.pick(
                                                "Ghi đè ảnh chỉ cho ngôn ngữ này",
                                                "Override screenshot for this locale",
                                            ),
                                            loc_file.is_some(),
                                            dark,
                                            cx,
                                        )
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.pick_slide_screenshot(true, window, cx);
                                        }))
                                        .on_drop(cx.listener(
                                            |this, paths: &ExternalPaths, window, cx| {
                                                this.handle_drop_image_for_slide(
                                                    paths, true, window, cx,
                                                );
                                            },
                                        )),
                                    ),
                                )
                                .when(loc_file.is_some(), |d| {
                                    d.child(icon_btn("ins-clr-loc", "icons/x.svg", true, cx).on_click(
                                        cx.listener(|this, _, _, cx| {
                                            this.record_undo();
                                            let l = this.project.active_locale.clone();
                                            if let Some(s) =
                                                this.project.slides.get_mut(this.selected_slide)
                                            {
                                                s.localized_screenshots.remove(&l);
                                                this.mark_dirty(cx);
                                                this.schedule_render_all(cx);
                                            }
                                        }),
                                    ))
                                }),
                        ),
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
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_1()
                                        .when(loc_is_rtl, |d| {
                                            d.child(badge_tag(
                                                "RTL",
                                                rgba(0xf59e0b2e).into(),
                                                rgb(0xfbbf24).into(),
                                            ))
                                        })
                                        .when(loc_head_empty, |d| {
                                            d.child(
                                                pill_chip(
                                                    "btn-fill-starter",
                                                    lang.pick("Điền mẫu", "Fill Starter"),
                                                    false,
                                                    dark,
                                                    cx,
                                                )
                                                .px_2()
                                                .py(px(1.0))
                                                .text_size(px(10.0))
                                                .on_click(cx.listener(|this, _, window, cx| {
                                                    this.fill_starter_for_active_locale(window, cx);
                                                })),
                                            )
                                        })
                                        .child(badge_tag(
                                            loc,
                                            accent_violet_soft(dark),
                                            accent_violet_text(dark),
                                        )),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(field_label(tr(lang, TextKey::LabelBadge), cx))
                                .child(Input::new(&view.slide_badge_input)),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(field_label(
                                    lang.pick(
                                        "Tiêu đề chính (hỗ trợ Enter xuống dòng)",
                                        "Headline (press Enter for new line)",
                                    ),
                                    cx,
                                ))
                                .child(Textarea::new(&view.slide_headline_input).h(px(68.0))),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(field_label(tr(lang, TextKey::LabelSubtitle), cx))
                                .child(Textarea::new(&view.slide_subtitle_input).h(px(62.0))),
                        ),
                )
                .child(
                    section_card(cx)
                        .child(section_header(
                            "icons/sparkles.svg",
                            lang.pick("Kiểu chữ & Cỡ tiêu đề", "Typography"),
                            cx,
                        ))
                        .child(div().flex().flex_wrap().gap_1p5().children(font_chips))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(
                                    div()
                                        .flex()
                                        .justify_between()
                                        .child(field_label(tr(lang, TextKey::LabelHeadlineScale), cx))
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(muted_fg)
                                                .child(format!("{:.0}%", head_scale * 100.0)),
                                        ),
                                )
                                .child(Slider::new(&view.headline_scale_slider)),
                        ),
                )
                .into_any_element()
        }
        ScreenshotInspectorTab::Design => {
            let (bg_mode_idx, grad_angle, show_grid) = match &slide.background {
                BackgroundStyle::Solid { .. } => (0, 145.0, false),
                BackgroundStyle::LinearGradient { angle_deg, .. } => (1, *angle_deg, false),
                BackgroundStyle::MeshGlow { show_grid, .. } => (2, 145.0, *show_grid),
            };

            let angle_presets = [135.0f32, 145.0, 180.0, 225.0].into_iter().map(|ang| {
                let active = (grad_angle - ang).abs() < 2.5;
                pill_chip(format!("ang-{ang:.0}"), format!("{ang:.0}°"), active, dark, cx).on_click(
                    cx.listener(move |this, _, window, cx| {
                        this.record_undo();
                        if let Some(s) = this.project.slides.get_mut(this.selected_slide)
                            && let BackgroundStyle::LinearGradient { angle_deg, .. } =
                                &mut s.background
                        {
                            *angle_deg = ang;
                            this.sync_controls_from_model(window, cx);
                            this.mark_dirty(cx);
                            this.schedule_render_all(cx);
                        }
                    }),
                )
            });

            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(
                    section_card(cx)
                        .child(section_header(
                            "icons/palette.svg",
                            tr(lang, TextKey::LabelBgMode),
                            cx,
                        ))
                        .when(
                            slide
                                .localized_background_images
                                .get(&view.project.active_locale)
                                .is_some_and(|s| !s.trim().is_empty())
                                || slide.background_image_path.is_some(),
                            |card| {
                                let is_loc_bg = slide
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
                                                .id("clear-slide-ai-bg")
                                                .cursor_pointer()
                                                .text_size(px(11.0))
                                                .text_color(rgb(0xfca5a5))
                                                .child(lang.pick("Xóa", "Clear"))
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.record_undo();
                                                    let loc = this.project.active_locale.clone();
                                                    if let Some(s) = this
                                                        .project
                                                        .slides
                                                        .get_mut(this.selected_slide)
                                                    {
                                                        if s.localized_background_images
                                                            .remove(&loc)
                                                            .is_none()
                                                        {
                                                            s.background_image_path = None;
                                                        }
                                                        if let Ok(mut eng) = this.engine.lock() {
                                                            eng.clear_image_cache();
                                                        }
                                                        this.mark_dirty(cx);
                                                        this.schedule_render_all(cx);
                                                    }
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
                                .border_color(border_col)
                                .bg(sec_col.opacity(0.4))
                                .child(
                                    div().flex_1().child(
                                        seg_item(
                                            "bg-solid",
                                            None,
                                            tr(lang, TextKey::LabelBgSolid),
                                            bg_mode_idx == 0,
                                            dark,
                                            cx,
                                        )
                                        .w_full()
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.record_undo();
                                            if let Some(s) =
                                                this.project.slides.get_mut(this.selected_slide)
                                            {
                                                let c = s.background.primary_color();
                                                s.background = BackgroundStyle::Solid { color: c };
                                                this.sync_controls_from_model(window, cx);
                                                this.mark_dirty(cx);
                                                this.schedule_render_all(cx);
                                            }
                                        })),
                                    ),
                                )
                                .child(
                                    div().flex_1().child(
                                        seg_item(
                                            "bg-grad",
                                            None,
                                            tr(lang, TextKey::LabelBgGradient),
                                            bg_mode_idx == 1,
                                            dark,
                                            cx,
                                        )
                                        .w_full()
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.record_undo();
                                            if let Some(s) =
                                                this.project.slides.get_mut(this.selected_slide)
                                            {
                                                let c = s.background.primary_color();
                                                let e = s.background.accent_color();
                                                s.background = BackgroundStyle::LinearGradient {
                                                    start: c,
                                                    mid: None,
                                                    end: if c == e {
                                                        HexColor::rgb(124, 58, 237)
                                                    } else {
                                                        e
                                                    },
                                                    angle_deg: 145.0,
                                                };
                                                this.sync_controls_from_model(window, cx);
                                                this.mark_dirty(cx);
                                                this.schedule_render_all(cx);
                                            }
                                        })),
                                    ),
                                )
                                .child(
                                    div().flex_1().child(
                                        seg_item(
                                            "bg-mesh",
                                            None,
                                            "Mesh",
                                            bg_mode_idx == 2,
                                            dark,
                                            cx,
                                        )
                                        .w_full()
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.record_undo();
                                            if let Some(s) =
                                                this.project.slides.get_mut(this.selected_slide)
                                            {
                                                let c = s.background.primary_color();
                                                s.background = BackgroundStyle::MeshGlow {
                                                    base: c,
                                                    glow_primary: HexColor::rgb(124, 58, 237),
                                                    glow_secondary: HexColor::rgb(14, 165, 233),
                                                    show_grid: true,
                                                };
                                                this.sync_controls_from_model(window, cx);
                                                this.mark_dirty(cx);
                                                this.schedule_render_all(cx);
                                            }
                                        })),
                                    ),
                                ),
                        )
                        .child(color_picker_row(
                            lang.pick("Màu chính / Nền", "Primary / Base"),
                            &view.slide_bg_primary_picker,
                            cx,
                        ))
                        .when(bg_mode_idx != 0, |d| {
                            d.child(color_picker_row(
                                if bg_mode_idx == 2 {
                                    lang.pick("Glow chính", "Primary Glow")
                                } else {
                                    lang.pick("Màu kết thúc", "End Color")
                                },
                                &view.slide_bg_secondary_picker,
                                cx,
                            ))
                            .child(color_picker_row(
                                if bg_mode_idx == 2 {
                                    lang.pick("Glow phụ", "Secondary Glow")
                                } else {
                                    lang.pick("Màu giữa (tùy chọn)", "Mid Stop")
                                },
                                &view.slide_bg_tertiary_picker,
                                cx,
                            ))
                        })
                        .when(bg_mode_idx == 1, |d| {
                            d.child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_1p5()
                                    .child(
                                        div()
                                            .flex()
                                            .justify_between()
                                            .child(field_label(
                                                tr(lang, TextKey::LabelGradientAngle),
                                                cx,
                                            ))
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(muted_fg)
                                                    .child(format!("{grad_angle:.0}°")),
                                            ),
                                    )
                                    .child(Slider::new(&view.gradient_angle_slider))
                                    .child(div().flex().gap_1p5().children(angle_presets)),
                            )
                        })
                        .when(bg_mode_idx == 2, |d| {
                            d.child(
                                Switch::new("sw-grid")
                                    .checked(show_grid)
                                    .label(tr(lang, TextKey::LabelShowGrid))
                                    .on_click(cx.listener(|this, checked: &bool, _, cx| {
                                        this.record_undo();
                                        if let Some(s) =
                                            this.project.slides.get_mut(this.selected_slide)
                                            && let BackgroundStyle::MeshGlow { show_grid, .. } =
                                                &mut s.background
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
                            lang.pick("Màu chữ & Nhãn", "Text & Badge Colors"),
                            cx,
                        ))
                        .child(color_picker_row(
                            lang.pick("Màu tiêu đề", "Headline Color"),
                            &view.slide_headline_color_picker,
                            cx,
                        ))
                        .child(color_picker_row(
                            lang.pick("Màu mô tả phụ", "Subtitle Color"),
                            &view.slide_subtitle_color_picker,
                            cx,
                        ))
                        .child(color_picker_row(
                            lang.pick("Nền nhãn Badge", "Badge Background"),
                            &view.slide_badge_bg_picker,
                            cx,
                        ))
                        .child(
                            div()
                                .flex()
                                .gap_2()
                                .mt_1()
                                .child(
                                    div().flex_1().child(
                                        action_chip(
                                            "btn-auto-contrast",
                                            "icons/wand-sparkles.svg",
                                            lang.pick("Tự cân tương phản", "Auto Contrast"),
                                            false,
                                            cx,
                                        )
                                        .w_full()
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.auto_contrast_current_slide(window, cx);
                                        })),
                                    ),
                                )
                                .child(
                                    div().flex_1().child(
                                        action_chip(
                                            "btn-sync-all-style",
                                            "icons/check-check.svg",
                                            lang.pick("Áp dụng mọi slide", "Apply to All"),
                                            true,
                                            cx,
                                        )
                                        .w_full()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.record_undo();
                                            this.project
                                                .apply_slide_style_to_all(this.selected_slide);
                                            this.mark_dirty(cx);
                                            this.schedule_render_all(cx);
                                        })),
                                    ),
                                ),
                        ),
                )
                .child({
                    let cur_deco = slide.decoration;
                    let deco_chips = DecorationStyle::ALL.iter().map(|&deco| {
                        pill_chip(
                            format!("deco-{deco:?}"),
                            deco.label(lang),
                            cur_deco == deco,
                            dark,
                            cx,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.record_undo();
                            if let Some(s) = this.project.slides.get_mut(this.selected_slide) {
                                s.decoration = deco;
                                this.mark_dirty(cx);
                                this.schedule_render_all(cx);
                            }
                        }))
                    });
                    section_card(cx)
                        .child(section_header(
                            "icons/grid-3x3.svg",
                            lang.pick("Họa tiết nền", "Background Pattern"),
                            cx,
                        ))
                        .child(div().flex().flex_wrap().gap_1p5().children(deco_chips))
                })
                .into_any_element()
        }
        ScreenshotInspectorTab::Layers => render_layers_inspector(view, cx).into_any_element(),
        ScreenshotInspectorTab::Device => {
            let layout = slide.layout;
            let frame = slide.device_frame;
            let show_shadow = slide.show_shadow;
            let dev_scale = slide.device_scale;
            let dev_ox = slide.device_offset_x;
            let dev_oy = slide.device_offset_y;

            let layout_cards = SlideLayout::ALL.iter().map(|&l| {
                visual_slide_layout_card(
                    format!("lay-{l:?}"),
                    l,
                    l.label(lang),
                    l == layout,
                    dark,
                    cx,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.record_undo();
                    if let Some(s) = this.project.slides.get_mut(this.selected_slide) {
                        s.layout = l;
                        this.mark_dirty(cx);
                        this.schedule_render_all(cx);
                    }
                }))
            });

            let frame_chips = DeviceFrameStyle::ALL.iter().map(|&f| {
                pill_chip(format!("frm-{f:?}"), f.label(lang), f == frame, dark, cx).on_click(
                    cx.listener(move |this, _, _, cx| {
                        this.record_undo();
                        if let Some(s) = this.project.slides.get_mut(this.selected_slide) {
                            s.device_frame = f;
                            this.mark_dirty(cx);
                            this.schedule_render_all(cx);
                        }
                    }),
                )
            });

            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(
                    section_card(cx)
                        .child(section_header(
                            "icons/layout-grid.svg",
                            tr(lang, TextKey::LabelLayout),
                            cx,
                        ))
                        .child(div().flex().flex_wrap().gap_1p5().children(layout_cards)),
                )
                .child(
                    section_card(cx)
                        .child(section_header(
                            "icons/smartphone.svg",
                            tr(lang, TextKey::LabelDeviceFrame),
                            cx,
                        ))
                        .child(div().flex().flex_wrap().gap_1p5().children(frame_chips))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(
                                    div()
                                        .flex()
                                        .justify_between()
                                        .child(field_label(tr(lang, TextKey::LabelDeviceScale), cx))
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(muted_fg)
                                                .child(format!("{:.0}%", dev_scale * 100.0)),
                                        ),
                                )
                                .child(Slider::new(&view.device_scale_slider)),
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
                                        .child(field_label(
                                            lang.pick("Dịch ngang (X)", "Horizontal Offset (X)"),
                                            cx,
                                        ))
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(muted_fg)
                                                .child(format!("{:+.2}", dev_ox)),
                                        ),
                                )
                                .child(Slider::new(&view.device_offset_x_slider)),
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
                                        .child(field_label(
                                            tr(lang, TextKey::LabelDeviceOffsetY),
                                            cx,
                                        ))
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(muted_fg)
                                                .child(format!("{:+.2}", dev_oy)),
                                        ),
                                )
                                .child(Slider::new(&view.device_offset_y_slider)),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(
                                    Switch::new("sw-shadow")
                                        .checked(show_shadow)
                                        .label(tr(lang, TextKey::LabelShadow))
                                        .on_click(cx.listener(|this, checked: &bool, _, cx| {
                                            this.record_undo();
                                            if let Some(s) =
                                                this.project.slides.get_mut(this.selected_slide)
                                            {
                                                s.show_shadow = *checked;
                                                this.mark_dirty(cx);
                                                this.schedule_render_all(cx);
                                            }
                                        })),
                                )
                                .child(
                                    pill_chip(
                                        "btn-reset-dev",
                                        lang.pick("Đặt lại", "Reset"),
                                        false,
                                        dark,
                                        cx,
                                    )
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.record_undo();
                                        if let Some(s) =
                                            this.project.slides.get_mut(this.selected_slide)
                                        {
                                            s.device_scale = 1.0;
                                            s.device_offset_x = 0.0;
                                            s.device_offset_y = 0.0;
                                            s.text_offset_y = 0.0;
                                            this.sync_controls_from_model(window, cx);
                                            this.mark_dirty(cx);
                                            this.schedule_render_all(cx);
                                        }
                                    })),
                                ),
                        ),
                )
                .into_any_element()
        }
    };

    div()
        .w(px(348.0))
        .h_full()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .border_l_1()
        .border_color(border_col)
        .bg(bg_col)
        .child(div().p_2p5().border_b_1().border_color(border_col).child(ins_tabs))
        .child(
            div()
                .id("right-inspector-scroll")
                .flex_1()
                .min_h_0()
                .p_3()
                .overflow_y_scrollbar()
                .child(panel_content),
        )
        .into_any_element()
}

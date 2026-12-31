use gpui_kit::component::ActiveTheme;
use gpui_kit::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder, px, rgb, rgba,
};
use shipapp_core::{TextKey, UiLang, tr};

use crate::actions::{
    ExportAction, NewAction, OpenAction, RedoAction, SaveAction, UndoAction,
};
use crate::ui::helpers::{
    accent_color_badge, action_chip, seg_item, toolbar_icon_btn, tooltip_builder, ui_icon,
};
use crate::ui::{ActiveTab, ShipAppView};

pub fn render_header(view: &ShipAppView, cx: &mut Context<ShipAppView>) -> impl IntoElement {
    let t = cx.theme();
    let lang = view.ui_lang;
    let dark = view.dark_mode;
    let err_count = view.validation.error_count();
    let warn_count = view.validation.warning_count();
    let can_undo = view.history.can_undo();
    let can_redo = view.history.can_redo();

    let project_title = view
        .project_path
        .as_ref()
        .and_then(|p| p.file_stem())
        .and_then(|s| s.to_str())
        .unwrap_or(&view.project.app_name)
        .to_string();

    let nav = div()
        .flex()
        .items_center()
        .gap_0p5()
        .p(px(3.0))
        .rounded_lg()
        .border_1()
        .border_color(t.border)
        .bg(t.secondary.opacity(if dark { 0.45 } else { 0.65 }))
        .child(
            seg_item(
                "nav-shots",
                Some("icons/smartphone.svg"),
                tr(lang, TextKey::TabScreenshots),
                view.active_tab == ActiveTab::Screenshots,
                dark,
                cx,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.active_tab = ActiveTab::Screenshots;
                cx.notify();
            })),
        )
        .child(
            seg_item(
                "nav-fg",
                Some("icons/layout-template.svg"),
                lang.pick("Feature", "Feature"),
                view.active_tab == ActiveTab::FeatureGraphic,
                dark,
                cx,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.active_tab = ActiveTab::FeatureGraphic;
                cx.notify();
            })),
        )
        .child(
            seg_item(
                "nav-icon",
                Some("icons/star.svg"),
                lang.pick("Icon", "Icon"),
                view.active_tab == ActiveTab::AppIcon,
                dark,
                cx,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.active_tab = ActiveTab::AppIcon;
                cx.notify();
            })),
        )
        .child(
            seg_item(
                "nav-export",
                Some("icons/shield-check.svg"),
                lang.pick("Xuất & Kiểm tra", "Export"),
                view.active_tab == ActiveTab::Export,
                dark,
                cx,
            )
            .when(err_count > 0 || warn_count > 0, |d| {
                d.child(
                    div()
                        .size(px(6.0))
                        .rounded_full()
                        .bg(if err_count > 0 {
                            rgb(0xef4444)
                        } else {
                            rgb(0xf59e0b)
                        }),
                )
            })
            .on_click(cx.listener(|this, _, _, cx| {
                this.active_tab = ActiveTab::Export;
                this.refresh_validation(cx);
                cx.notify();
            })),
        );

    let active_locale = view.project.active_locale.clone();
    let locales_for_cycle: Vec<String> = view.project.locales.iter().map(|l| l.code.clone()).collect();

    div()
        .h(px(52.0))
        .w_full()
        .flex_shrink_0()
        .px_3()
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .border_b_1()
        .border_color(t.border)
        .bg(t.secondary.opacity(if dark { 0.24 } else { 0.42 }))
        // Left: Brand + Project + Undo/Redo
        .child(
            div()
                .flex()
                .items_center()
                .gap_2p5()
                .child(accent_color_badge())
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_1p5()
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(FontWeight::BOLD)
                                        .child("ShipApp"),
                                )
                                .when(view.dirty, |d| {
                                    d.child(
                                        div()
                                            .size(px(7.0))
                                            .rounded_full()
                                            .bg(rgb(0xf59e0b))
                                            .id("dirty-dot")
                                            .tooltip(tooltip_builder(
                                                tr(lang, TextKey::StatusDirty),
                                                None,
                                            )),
                                    )
                                }),
                        )
                        .child(
                            div()
                                .text_size(px(10.0))
                                .text_color(t.muted_foreground)
                                .max_w(px(140.0))
                                .truncate()
                                .child(project_title),
                        ),
                )
                .child(div().w(px(1.0)).h(px(20.0)).bg(t.border).mx_1())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_0p5()
                        .child(
                            toolbar_icon_btn(
                                "btn-undo",
                                "icons/undo-2.svg",
                                false,
                                !can_undo,
                                lang.pick("Hoàn tác", "Undo"),
                                Some(Box::new(UndoAction)),
                                dark,
                                cx,
                            )
                            .when(can_undo, |d| {
                                d.on_click(cx.listener(|this, _, window, cx| {
                                    this.perform_undo(window, cx);
                                }))
                            }),
                        )
                        .child(
                            toolbar_icon_btn(
                                "btn-redo",
                                "icons/redo-2.svg",
                                false,
                                !can_redo,
                                lang.pick("Làm lại", "Redo"),
                                Some(Box::new(RedoAction)),
                                dark,
                                cx,
                            )
                            .when(can_redo, |d| {
                                d.on_click(cx.listener(|this, _, window, cx| {
                                    this.perform_redo(window, cx);
                                }))
                            }),
                        ),
                ),
        )
        // Center: Segmented Studio Nav
        .child(nav)
        // Right: Locale cycle, File icons, Lang, Theme, Primary Export
        .child(
            div()
                .flex()
                .items_center()
                .gap_1p5()
                .child(
                    div()
                        .id("btn-cycle-locale")
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .gap_1()
                        .px_2()
                        .py_1()
                        .rounded_md()
                        .border_1()
                        .border_color(t.border)
                        .bg(t.secondary.opacity(0.45))
                        .hover(|s| s.bg(t.secondary))
                        .tooltip(tooltip_builder(
                            lang.pick("Đổi ngôn ngữ nội dung ảnh", "Cycle slide locale"),
                            None,
                        ))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            if locales_for_cycle.len() > 1
                                && let Some(pos) = locales_for_cycle
                                    .iter()
                                    .position(|c| c == &this.project.active_locale)
                            {
                                let next = locales_for_cycle[(pos + 1) % locales_for_cycle.len()]
                                    .clone();
                                this.switch_locale(next, window, cx);
                            } else {
                                this.active_tab = ActiveTab::Export;
                                cx.notify();
                            }
                        }))
                        .child(ui_icon("icons/globe.svg", 12.0, t.muted_foreground))
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(active_locale),
                        ),
                )
                .child(div().w(px(1.0)).h(px(20.0)).bg(t.border).mx_0p5())
                .child(
                    toolbar_icon_btn(
                        "btn-new",
                        "icons/file-plus.svg",
                        false,
                        false,
                        tr(lang, TextKey::ActionNew),
                        Some(Box::new(NewAction)),
                        dark,
                        cx,
                    )
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.action_new_project(window, cx);
                    })),
                )
                .child(
                    toolbar_icon_btn(
                        "btn-open",
                        "icons/folder-open.svg",
                        false,
                        false,
                        tr(lang, TextKey::ActionOpen),
                        Some(Box::new(OpenAction)),
                        dark,
                        cx,
                    )
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.action_open_project(window, cx);
                    })),
                )
                .child(
                    toolbar_icon_btn(
                        "btn-save",
                        "icons/save.svg",
                        false,
                        false,
                        tr(lang, TextKey::ActionSave),
                        Some(Box::new(SaveAction)),
                        dark,
                        cx,
                    )
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.action_save_project(window, cx);
                    })),
                )
                .child(
                    div()
                        .id("btn-lang")
                        .cursor_pointer()
                        .h(px(28.0))
                        .px_2()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_md()
                        .border_1()
                        .border_color(t.border)
                        .bg(t.secondary.opacity(0.45))
                        .hover(|s| s.bg(t.secondary))
                        .text_size(px(11.0))
                        .font_weight(FontWeight::BOLD)
                        .tooltip(tooltip_builder(
                            lang.pick("Đổi ngôn ngữ giao diện VI / EN", "Switch UI language"),
                            None,
                        ))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.ui_lang = this.ui_lang.toggle();
                            cx.notify();
                        }))
                        .child(match lang {
                            UiLang::Vi => "VI",
                            UiLang::En => "EN",
                        }),
                )
                .child(
                    toolbar_icon_btn(
                        "btn-theme",
                        if dark {
                            "icons/sun.svg"
                        } else {
                            "icons/moon.svg"
                        },
                        false,
                        false,
                        lang.pick("Đổi giao diện Sáng / Tối", "Toggle Light / Dark theme"),
                        None,
                        dark,
                        cx,
                    )
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.toggle_theme(window, cx);
                    })),
                )
                .child(
                    action_chip(
                        "btn-hdr-export",
                        "icons/download.svg",
                        if err_count > 0 {
                            format!("{} ({err_count})", tr(lang, TextKey::ActionExport))
                        } else {
                            tr(lang, TextKey::ActionExport).to_string()
                        },
                        true,
                        cx,
                    )
                    .tooltip(tooltip_builder(
                        lang.pick("Mở trung tâm xuất ảnh", "Open Export Hub"),
                        Some(Box::new(ExportAction)),
                    ))
                    .when(err_count > 0, |d| d.border_color(rgba(0xf8717188)))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.active_tab = ActiveTab::Export;
                        this.refresh_validation(cx);
                        cx.notify();
                    })),
                ),
        )
}

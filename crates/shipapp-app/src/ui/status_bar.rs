use gpui_kit::component::ActiveTheme;
use gpui_kit::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px, rgb, rgba,
};

use crate::ui::helpers::ui_icon;
use crate::ui::{ActiveTab, ShipAppView};

pub fn render_status_bar(view: &ShipAppView, cx: &mut Context<ShipAppView>) -> impl IntoElement {
    let t = cx.theme();
    let lang = view.ui_lang;
    let dark = view.dark_mode;

    let app_title = {
        let trimmed = view.project.app_name.trim();
        if trimmed.is_empty() {
            lang.pick("Chưa đặt tên", "Untitled").to_string()
        } else {
            trimmed.to_string()
        }
    };
    let loc_hint = view
        .project_path
        .as_ref()
        .map(|p| {
            let fname = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
            if fname == "project.shipapp.json" {
                p.parent()
                    .and_then(|d| d.file_name())
                    .and_then(|s| s.to_str())
                    .map(|s| format!("{s}/"))
                    .unwrap_or_else(|| fname.to_string())
            } else {
                fname.to_string()
            }
        })
        .unwrap_or_else(|| lang.pick("Chưa lưu", "Unsaved").to_string());
    let file_label = format!("{app_title} • {loc_hint}");

    let locale_name = view
        .project
        .locales
        .iter()
        .find(|l| l.code == view.project.active_locale)
        .map(|l| format!("{} • {}", l.code, l.name))
        .unwrap_or_else(|| view.project.active_locale.clone());

    let slide_pos = format!(
        "Slide {}/{}",
        view.selected_slide + 1,
        view.project.slides.len()
    );
    let target_spec = format!(
        "{} ({}×{})",
        view.preview_target.short_label(),
        view.preview_target.width(),
        view.preview_target.height()
    );

    let pass = view.validation.pass_count();
    let warn = view.validation.warning_count();
    let err = view.validation.error_count();

    let shortcut_hint = if cfg!(target_os = "macos") {
        "⌘Z Undo  •  ⌘S Save  •  ⌘D Dup  •  ⌘E Export"
    } else {
        "Ctrl+Z Undo  •  Ctrl+S Save  •  Ctrl+D Dup  •  Ctrl+E Export"
    };

    div()
        .h(px(28.0))
        .w_full()
        .flex_shrink_0()
        .px_3()
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .border_t_1()
        .border_color(t.border)
        .bg(t.secondary.opacity(if dark { 0.22 } else { 0.4 }))
        .text_size(px(11.0))
        .text_color(t.muted_foreground)
        // Left metadata
        .child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .child(
                    div()
                        .id("status-project-btn")
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .gap_1p5()
                        .px_1()
                        .py(px(1.0))
                        .rounded_sm()
                        .hover(|s| s.bg(t.secondary))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.active_tab = ActiveTab::Projects;
                            cx.notify();
                        }))
                        .child(div().size(px(6.0)).rounded_full().bg(if view.dirty {
                            rgb(0xf59e0b)
                        } else if view.project_path.is_none() {
                            rgb(0xfbbf24)
                        } else {
                            rgb(0x10b981)
                        }))
                        .child(div().max_w(px(210.0)).truncate().child(file_label)),
                )
                .child(
                    div()
                        .id("status-version-btn")
                        .cursor_pointer()
                        .px_1p5()
                        .py(px(1.0))
                        .rounded_sm()
                        .bg(rgba(0x7c3aed24))
                        .text_color(if dark { rgb(0xc4b5fd) } else { rgb(0x6d28d9) })
                        .font_weight(FontWeight::SEMIBOLD)
                        .hover(|s| s.opacity(0.8))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.active_tab = ActiveTab::Projects;
                            this.project_detail_tab = crate::ui::ProjectDetailTab::Versions;
                            cx.notify();
                        }))
                        .child(format!(
                            "v{} (b{})",
                            view.project.app_version, view.project.build_number
                        )),
                )
                .child(div().text_color(t.border).child("|"))
                .child(div().child(locale_name))
                .child(div().text_color(t.border).child("|"))
                .child(div().child(slide_pos))
                .child(div().text_color(t.border).child("|"))
                .child(div().child(target_spec)),
        )
        // Center render & history indicator
        .child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1p5()
                        .child(div().size(px(6.0)).rounded_full().bg(if view.is_rendering {
                            rgb(0x38bdf8)
                        } else {
                            rgb(0x10b981)
                        }))
                        .child(if view.is_rendering {
                            lang.pick("Đang dựng ảnh…", "Rendering…")
                        } else {
                            lang.pick("Sẵn sàng", "Ready")
                        }),
                )
                .child(div().child(format!(
                    "Undo: {}/{}",
                    view.history.undo_len(),
                    view.history.redo_len()
                ))),
        )
        // Right compliance quick pill + shortcuts
        .child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .child(
                    div()
                        .text_size(px(10.0))
                        .text_color(t.muted_foreground.opacity(0.8))
                        .child(shortcut_hint),
                )
                .child(
                    div()
                        .id("status-compliance-btn")
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .gap_1p5()
                        .px_2()
                        .py(px(2.0))
                        .rounded_md()
                        .bg(if err > 0 {
                            rgba(0xef444424)
                        } else if warn > 0 {
                            rgba(0xf59e0b22)
                        } else {
                            rgba(0x10b98122)
                        })
                        .hover(|s| s.opacity(0.85))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.active_tab = ActiveTab::Export;
                            this.refresh_validation(cx);
                            cx.notify();
                        }))
                        .child(ui_icon(
                            if err > 0 {
                                "icons/circle-alert.svg"
                            } else if warn > 0 {
                                "icons/triangle-alert.svg"
                            } else {
                                "icons/circle-check.svg"
                            },
                            11.0,
                            if err > 0 {
                                rgb(0xf87171).into()
                            } else if warn > 0 {
                                rgb(0xfbbf24).into()
                            } else {
                                rgb(0x34d399).into()
                            },
                        ))
                        .child(
                            div()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(if err > 0 {
                                    rgb(0xf87171)
                                } else if warn > 0 {
                                    rgb(0xfbbf24)
                                } else {
                                    rgb(0x34d399)
                                })
                                .child(format!("{pass} OK • {warn}W • {err}E")),
                        ),
                ),
        )
}

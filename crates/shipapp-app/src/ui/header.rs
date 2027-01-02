use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::popover::Popover;
use gpui_kit::component::{ActiveTheme, Sizable};
use gpui_kit::{
    Anchor, Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder, px, rgb, rgba,
};
use shipapp_core::{TextKey, UiLang, is_rtl_locale, tr};

use crate::actions::{
    ExportAction, NewAction, OpenAction, RedoAction, SaveAction, UndoAction,
};
use crate::ui::helpers::{
    accent_color_badge, accent_violet, accent_violet_soft, accent_violet_text, action_chip,
    badge_tag, seg_item, toolbar_icon_btn, tooltip_builder, ui_icon,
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
    let view_entity = cx.entity();

    let project_title = {
        let trimmed = view.project.app_name.trim();
        if trimmed.is_empty() {
            lang.pick("Dự án chưa đặt tên", "Untitled App").to_string()
        } else {
            trimmed.to_string()
        }
    };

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
                "nav-projects",
                Some("icons/folders.svg"),
                lang.pick("Dự án", "Projects"),
                view.active_tab == ActiveTab::Projects,
                dark,
                cx,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.active_tab = ActiveTab::Projects;
                cx.notify();
            })),
        )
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
        )
        .child(
            seg_item(
                "nav-ai",
                Some("icons/sparkles.svg"),
                lang.pick("AI Studio", "AI Studio"),
                view.active_tab == ActiveTab::AiStudio,
                dark,
                cx,
            )
            .when(view.ai_config.is_ready(), |d| {
                d.child(
                    div()
                        .size(px(6.0))
                        .rounded_full()
                        .bg(rgb(0x10b981)),
                )
            })
            .on_click(cx.listener(|this, _, _, cx| {
                this.active_tab = ActiveTab::AiStudio;
                cx.notify();
            })),
        )
        .child(
            seg_item(
                "nav-mcp",
                Some("icons/plug.svg"),
                lang.pick("MCP", "MCP"),
                view.active_tab == ActiveTab::McpConfig,
                dark,
                cx,
            )
            .when(
                view.is_mcp_any_store_ready() || view.is_active_vault_locked(),
                |d| {
                    d.child(div().size(px(6.0)).rounded_full().bg(
                        if view.is_mcp_any_store_ready() {
                            rgb(0x10b981)
                        } else {
                            rgb(0xf59e0b)
                        },
                    ))
                },
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.active_tab = ActiveTab::McpConfig;
                this.refresh_mcp_auth_status(cx);
                cx.notify();
            })),
        );

    let active_locale = view.project.active_locale.clone();
    let project_locales_data: Vec<(String, String, usize, usize, bool)> = view
        .project
        .locales
        .iter()
        .map(|l| {
            let (filled, total) = view.project.locale_headline_coverage(&l.code);
            let rtl = is_rtl_locale(&l.code);
            (l.code.clone(), l.name.clone(), filled, total, rtl)
        })
        .collect();
    let fg_muted = t.muted_foreground;
    let border_col = t.border;
    let sec_bg = t.secondary;
    let active_loc_for_pop = active_locale.clone();
    let view_for_loc = view_entity.clone();
    let view_for_lang = view_entity.clone();
    let view_for_pv_outer = view_entity;

    let locale_popover = Popover::new("content-locale-popover")
        .anchor(Anchor::TopRight)
        .trigger(
            Button::new("btn-cycle-locale")
                .outline()
                .compact()
                .small()
                .tooltip(lang.pick("Đổi ngôn ngữ nội dung ảnh", "Cycle slide locale"))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .child(ui_icon("icons/globe.svg", 12.0, fg_muted))
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(active_locale.clone()),
                        )
                        .child(ui_icon("icons/chevron-down.svg", 11.0, fg_muted)),
                ),
        )
        .content(move |pop_state, _, cx| {
            let pop_weak = cx.weak_entity();
            let items = project_locales_data.iter().map(|(code, name, filled, total, rtl)| {
                let is_cur = *code == active_loc_for_pop;
                let code_sel = code.clone();
                let view_sel = view_for_loc.clone();
                let pop_sel = pop_weak.clone();
                let full = *filled == *total && *total > 0;

                div()
                    .id(format!("pop-loc-{code}"))
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .px_2p5()
                    .py_1p5()
                    .rounded_md()
                    .border_1()
                    .border_color(if is_cur {
                        accent_violet()
                    } else {
                        rgba(0x00000000).into()
                    })
                    .bg(if is_cur {
                        accent_violet_soft(dark)
                    } else {
                        rgba(0x00000000).into()
                    })
                    .hover(|s| s.bg(sec_bg.opacity(0.6)))
                    .on_click(move |_, window, cx| {
                        view_sel.update(cx, |this, cx| {
                            this.switch_locale(code_sel.clone(), window, cx);
                        });
                        let _ = pop_sel.update(cx, |st, cx| st.dismiss(window, cx));
                    })
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_1()
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(if is_cur {
                                                FontWeight::BOLD
                                            } else {
                                                FontWeight::MEDIUM
                                            })
                                            .child(name.clone()),
                                    )
                                    .when(*rtl, |d| {
                                        d.child(badge_tag(
                                            "RTL",
                                            rgba(0xf59e0b2e).into(),
                                            rgb(0xfbbf24).into(),
                                        ))
                                    }),
                            )
                            .child(
                                div()
                                    .text_size(px(10.0))
                                    .text_color(fg_muted)
                                    .child(code.clone()),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .child(badge_tag(
                                format!("{filled}/{total}"),
                                if full {
                                    rgba(0x10b98124).into()
                                } else {
                                    rgba(0xf59e0b24).into()
                                },
                                if full {
                                    rgb(0x34d399).into()
                                } else {
                                    rgb(0xfbbf24).into()
                                },
                            ))
                            .when(is_cur, |d| {
                                d.child(ui_icon("icons/check.svg", 12.0, accent_violet_text(dark)))
                            }),
                    )
            });

            let view_mgr = view_for_loc.clone();
            let pop_mgr = pop_weak.clone();
            let _ = pop_state;

            div()
                .w(px(268.0))
                .flex()
                .flex_col()
                .gap_1p5()
                .child(
                    div()
                        .text_size(px(11.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(fg_muted)
                        .px_1()
                        .child(lang.pick("Ngôn ngữ nội dung ảnh", "Slide Locale")),
                )
                .child(div().flex().flex_col().gap_1().children(items))
                .child(div().h(px(1.0)).w_full().bg(border_col).my_0p5())
                .child(
                    div()
                        .id("pop-manage-locales")
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap_1p5()
                        .px_2()
                        .py_1p5()
                        .rounded_md()
                        .bg(accent_violet_soft(dark))
                        .text_color(accent_violet_text(dark))
                        .text_size(px(11.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .hover(|s| s.opacity(0.85))
                        .on_click(move |_, window, cx| {
                            view_mgr.update(cx, |this, cx| {
                                this.active_tab = ActiveTab::Export;
                                this.refresh_validation(cx);
                                cx.notify();
                            });
                            let _ = pop_mgr.update(cx, |st, cx| st.dismiss(window, cx));
                        })
                        .child(ui_icon("icons/globe.svg", 12.0, accent_violet_text(dark)))
                        .child(lang.pick(
                            "Quản lý 30+ ngôn ngữ Store…",
                            "Manage 30+ Store Locales…",
                        )),
                )
        });

    let ui_lang_popover = Popover::new("ui-lang-popover")
        .anchor(Anchor::TopRight)
        .trigger(
            Button::new("btn-lang")
                .outline()
                .compact()
                .small()
                .tooltip(lang.pick("Đổi ngôn ngữ giao diện", "Switch UI language"))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .child(ui_icon("icons/languages.svg", 12.0, fg_muted))
                        .child(
                            div()
                                .text_size(px(11.0))
                                .font_weight(FontWeight::BOLD)
                                .child(lang.short_badge()),
                        )
                        .child(ui_icon("icons/chevron-down.svg", 10.0, fg_muted)),
                ),
        )
        .content(move |_, _, cx| {
            let pop_weak = cx.weak_entity();
            let lang_items = UiLang::ALL.iter().map(|&opt| {
                let is_cur = opt == lang;
                let view_sel = view_for_lang.clone();
                let pop_sel = pop_weak.clone();

                div()
                    .id(format!("pop-ui-lang-{}", opt.code()))
                    .w(px(132.0))
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_1()
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .border_1()
                    .border_color(if is_cur {
                        accent_violet()
                    } else {
                        rgba(0x00000000).into()
                    })
                    .bg(if is_cur {
                        accent_violet_soft(dark)
                    } else {
                        rgba(0x00000000).into()
                    })
                    .hover(|s| s.bg(sec_bg.opacity(0.6)))
                    .on_click(move |_, window, cx| {
                        view_sel.update(cx, |this, cx| {
                            this.set_ui_lang(opt, window, cx);
                        });
                        let _ = pop_sel.update(cx, |st, cx| st.dismiss(window, cx));
                    })
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .min_w_0()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(if is_cur {
                                        FontWeight::BOLD
                                    } else {
                                        FontWeight::MEDIUM
                                    })
                                    .truncate()
                                    .child(opt.native_name()),
                            )
                            .child(
                                div()
                                    .text_size(px(10.0))
                                    .text_color(fg_muted)
                                    .child(opt.short_badge()),
                            ),
                    )
                    .when(is_cur, |d| {
                        d.child(ui_icon("icons/check.svg", 12.0, accent_violet_text(dark)))
                    })
            });

            div()
                .w(px(428.0))
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .text_size(px(11.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(fg_muted)
                        .px_1()
                        .child(lang.pick("Ngôn ngữ giao diện", "UI Language")),
                )
                .child(div().flex().flex_wrap().gap_1p5().children(lang_items))
        });

    div()
        .h(px(52.0))
        .w_full()
        .flex_shrink_0()
        .px_3()
        .flex()
        .items_center()
        .justify_between()
        .gap_2()
        .border_b_1()
        .border_color(t.border)
        .bg(t.secondary.opacity(if dark { 0.24 } else { 0.42 }))
        // Left: Brand + Project + Undo/Redo
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(match view.brand_logo.as_ref() {
                    Some(im) => div()
                        .size(px(28.0))
                        .rounded_lg()
                        .border_1()
                        .border_color(rgba(0xa78bfa55))
                        .overflow_hidden()
                        .flex_shrink_0()
                        .shadow_sm()
                        .child(
                            gpui_kit::img(im.clone())
                                .size(px(28.0))
                                .rounded_lg()
                                .flex_shrink_0(),
                        )
                        .into_any_element(),
                    None => accent_color_badge().into_any_element(),
                })
                .child({
                    let view_for_pv = view_for_pv_outer.clone();
                    let versions_list: Vec<(String, String, shipapp_core::ReleaseStatus)> = view
                        .project
                        .versions
                        .iter()
                        .rev()
                        .map(|v| (v.version.clone(), v.build_number.clone(), v.status))
                        .collect();
                    let active_ver_hdr = view.project.app_version.clone();
                    let projects_list: Vec<(String, String, String, String, bool, bool)> = view
                        .workspace
                        .sorted_projects()
                        .into_iter()
                        .take(8)
                        .map(|p| {
                            let has_key = shipapp_mcp::has_project_encrypted_vault(&p.path);
                            let missing = !p.path.is_file();
                            (
                                p.id.clone(),
                                p.app_name.clone(),
                                p.bundle_id.clone(),
                                p.active_version.clone(),
                                has_key,
                                missing,
                            )
                        })
                        .collect();
                    let is_scratch_project = view.project_path.is_none();
                    let header_subtitle = if is_scratch_project {
                        lang.pick("Bản tạm chưa lưu", "Unsaved scratch").to_string()
                    } else if !view.project.bundle_id.trim().is_empty() {
                        view.project.bundle_id.trim().to_string()
                    } else {
                        "ShipApp Studio".to_string()
                    };
                    let cur_proj_path = view.project_path.as_ref().map(|p| {
                        std::fs::canonicalize(p).unwrap_or_else(|_| p.clone())
                    });
                    let cur_ws_id = cur_proj_path.as_ref().and_then(|cp| {
                        view.workspace
                            .find_by_path(cp)
                            .map(|r| r.id.clone())
                    });

                    Popover::new("project-version-popover")
                        .anchor(Anchor::TopLeft)
                        .trigger(
                            Button::new("btn-project-switcher")
                                .ghost()
                                .compact()
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .items_start()
                                        .px_1()
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .gap_1p5()
                                                .child(
                                                    div()
                                                        .text_sm()
                                                        .font_weight(FontWeight::BOLD)
                                                        .max_w(px(150.0))
                                                        .truncate()
                                                        .child(project_title),
                                                )
                                                .child(badge_tag(
                                                    format!("v{active_ver_hdr}"),
                                                    accent_violet_soft(dark),
                                                    accent_violet_text(dark),
                                                ))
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
                                                })
                                                .child(ui_icon("icons/chevron-down.svg", 10.0, fg_muted)),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(10.0))
                                                .text_color(if is_scratch_project {
                                                    rgb(0xfbbf24).into()
                                                } else {
                                                    t.muted_foreground
                                                })
                                                .max_w(px(190.0))
                                                .truncate()
                                                .child(header_subtitle),
                                        ),
                                ),
                        )
                        .content(move |_, _, cx| {
                            let pop_weak = cx.weak_entity();
                            let ver_items = versions_list.iter().map(|(ver, build, st)| {
                                let is_cur = ver.eq_ignore_ascii_case(&active_ver_hdr);
                                let ver_sel = ver.clone();
                                let view_sel = view_for_pv.clone();
                                let pop_sel = pop_weak.clone();
                                let (st_bg, st_fg) =
                                    crate::ui::projects_view::status_badge_colors(*st);

                                div()
                                    .id(format!("pop-ver-{ver}"))
                                    .cursor_pointer()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap_2()
                                    .px_2()
                                    .py_1()
                                    .rounded_md()
                                    .border_1()
                                    .border_color(if is_cur {
                                        accent_violet()
                                    } else {
                                        rgba(0x00000000).into()
                                    })
                                    .bg(if is_cur {
                                        accent_violet_soft(dark)
                                    } else {
                                        rgba(0x00000000).into()
                                    })
                                    .hover(|s| s.bg(sec_bg.opacity(0.6)))
                                    .on_click(move |_, window, cx| {
                                        view_sel.update(cx, |this, cx| {
                                            this.switch_app_version_action(
                                                ver_sel.clone(),
                                                window,
                                                cx,
                                            );
                                        });
                                        let _ = pop_sel.update(cx, |st, cx| st.dismiss(window, cx));
                                    })
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_1p5()
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_weight(if is_cur {
                                                        FontWeight::BOLD
                                                    } else {
                                                        FontWeight::MEDIUM
                                                    })
                                                    .child(format!("v{ver}")),
                                            )
                                            .child(
                                                div()
                                                    .text_size(px(10.0))
                                                    .text_color(fg_muted)
                                                    .child(format!("b{build}")),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_1()
                                            .child(badge_tag(st.label(lang), st_bg, st_fg))
                                            .when(is_cur, |d| {
                                                d.child(ui_icon(
                                                    "icons/check.svg",
                                                    11.0,
                                                    accent_violet_text(dark),
                                                ))
                                            }),
                                    )
                            });

                            let proj_items = projects_list.iter().map(|(id, name, bundle, ver, has_key, missing)| {
                                let is_cur = cur_ws_id.as_deref() == Some(id.as_str());
                                let id_sel = id.clone();
                                let view_sel = view_for_pv.clone();
                                let pop_sel = pop_weak.clone();

                                div()
                                    .id(format!("pop-proj-{id}"))
                                    .cursor_pointer()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap_2()
                                    .px_2()
                                    .py_1()
                                    .rounded_md()
                                    .bg(if is_cur {
                                        accent_violet_soft(dark)
                                    } else {
                                        rgba(0x00000000).into()
                                    })
                                    .hover(|s| s.bg(sec_bg.opacity(0.6)))
                                    .on_click(move |_, window, cx| {
                                        view_sel.update(cx, |this, cx| {
                                            this.switch_to_project_by_id(
                                                id_sel.clone(),
                                                window,
                                                cx,
                                            );
                                        });
                                        let _ = pop_sel.update(cx, |st, cx| st.dismiss(window, cx));
                                    })
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .min_w_0()
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_weight(if is_cur {
                                                        FontWeight::BOLD
                                                    } else {
                                                        FontWeight::MEDIUM
                                                    })
                                                    .truncate()
                                                    .child(name.clone()),
                                            )
                                            .when(!bundle.is_empty(), |d| {
                                                d.child(
                                                    div()
                                                        .text_size(px(9.5))
                                                        .text_color(fg_muted)
                                                        .truncate()
                                                        .child(bundle.clone()),
                                                )
                                            }),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_1()
                                            .flex_shrink_0()
                                            .when(*missing, |d| {
                                                d.child(badge_tag(
                                                    "MISSING",
                                                    rgba(0xef44442c).into(),
                                                    rgb(0xf87171).into(),
                                                ))
                                            })
                                            .when(*has_key && !*missing, |d| {
                                                d.child(badge_tag(
                                                    "KEY",
                                                    rgba(0x10b98126).into(),
                                                    rgb(0x34d399).into(),
                                                ))
                                            })
                                            .child(badge_tag(
                                                format!("v{ver}"),
                                                accent_violet_soft(dark),
                                                accent_violet_text(dark),
                                            )),
                                    )
                            });

                            let view_mgr = view_for_pv.clone();
                            let pop_mgr = pop_weak.clone();
                            let view_new = view_for_pv.clone();
                            let pop_new = pop_weak.clone();

                            div()
                                .w(px(310.0))
                                .flex()
                                .flex_col()
                                .gap_1p5()
                                .child(
                                    div()
                                        .text_size(px(10.5))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(fg_muted)
                                        .px_1()
                                        .child(lang.pick(
                                            "Phiên bản ứng dụng hiện tại",
                                            "Current App Versions",
                                        )),
                                )
                                .child(div().flex().flex_col().gap_1().children(ver_items))
                                .when(!projects_list.is_empty(), |d| {
                                    d.child(div().h(px(1.0)).w_full().bg(border_col).my_0p5())
                                        .child(
                                            div()
                                                .text_size(px(10.5))
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(fg_muted)
                                                .px_1()
                                                .child(lang.pick(
                                                    "Dự án trong Workspace",
                                                    "Workspace Projects",
                                                )),
                                        )
                                        .child(
                                            div().flex().flex_col().gap_1().children(proj_items),
                                        )
                                })
                                .child(div().h(px(1.0)).w_full().bg(border_col).my_0p5())
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_1p5()
                                        .child(
                                            div()
                                                .id("pop-new-project")
                                                .flex_1()
                                                .cursor_pointer()
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .gap_1()
                                                .px_2()
                                                .py_1p5()
                                                .rounded_md()
                                                .bg(accent_violet())
                                                .text_color(rgb(0xffffff))
                                                .text_size(px(11.0))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .hover(|s| s.opacity(0.9))
                                                .on_click(move |_, window, cx| {
                                                    view_new.update(cx, |this, cx| {
                                                        this.open_create_project_modal(window, cx);
                                                    });
                                                    let _ = pop_new
                                                        .update(cx, |st, cx| st.dismiss(window, cx));
                                                })
                                                .child(ui_icon(
                                                    "icons/folder-plus.svg",
                                                    12.0,
                                                    rgb(0xffffff).into(),
                                                ))
                                                .child(lang.pick("Dự án mới…", "New Project…")),
                                        )
                                        .child(
                                            div()
                                                .id("pop-manage-projects")
                                                .flex_1()
                                                .cursor_pointer()
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .gap_1()
                                                .px_2()
                                                .py_1p5()
                                                .rounded_md()
                                                .bg(accent_violet_soft(dark))
                                                .text_color(accent_violet_text(dark))
                                                .text_size(px(11.0))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .hover(|s| s.opacity(0.85))
                                                .on_click(move |_, window, cx| {
                                                    view_mgr.update(cx, |this, cx| {
                                                        this.active_tab = ActiveTab::Projects;
                                                        cx.notify();
                                                    });
                                                    let _ = pop_mgr
                                                        .update(cx, |st, cx| st.dismiss(window, cx));
                                                })
                                                .child(ui_icon(
                                                    "icons/folders.svg",
                                                    12.0,
                                                    accent_violet_text(dark),
                                                ))
                                                .child(lang.pick("Quản lý…", "Manage…")),
                                        ),
                                )
                        })
                })
                .child(div().w(px(1.0)).h(px(20.0)).bg(t.border).mx_0p5())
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
        // Right: Locale popover, File icons, 20-Language UI popover, Theme, Export
        .child(
            div()
                .flex()
                .items_center()
                .gap_1p5()
                .child(locale_popover)
                .child(div().w(px(1.0)).h(px(20.0)).bg(t.border).mx_0p5())
                .child(
                    toolbar_icon_btn(
                        "btn-new",
                        "icons/file-plus.svg",
                        false,
                        false,
                        lang.pick("Tạo dự án mới", "New Project"),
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
                .child(ui_lang_popover)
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

use gpui_kit::component::ActiveTheme;
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::Input;
use gpui_kit::component::progress::Progress;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::WindowExt;
use gpui_kit::component::notification::Notification;
use gpui_kit::{
    ClipboardItem, Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder, px, rgb, rgba,
};
use shipapp_core::{
    DeviceTarget, ExportLayout, LOCALE_PACK_AMERICAS, LOCALE_PACK_EAST_ASIA, LOCALE_PACK_EUROPE,
    LOCALE_PACK_GLOBAL_TOP5, LOCALE_PACK_SEA, OutputFormat, POPULAR_STORE_LOCALES, TextKey,
    ValidationSeverity, apple_fastlane_locale, estimate_export_count, find_store_locale,
    is_rtl_locale, play_fastlane_locale, tr,
};

use crate::ui::helpers::{
    accent_violet_soft, accent_violet_text, action_chip, badge_tag, compact_copy_error_btn,
    error_banner, field_label, icon_btn, pill_chip, section_card, section_header, seg_item,
    stat_pill, ui_icon,
};
use crate::ui::{ExportSubTab, ShipAppView, ValidationFilter};

pub fn render_export_view(view: &ShipAppView, cx: &mut Context<ShipAppView>) -> impl IntoElement {
    let t = cx.theme();
    let lang = view.ui_lang;
    let dark = view.dark_mode;
    let est_files = estimate_export_count(&view.project);
    let pass_n = view.validation.pass_count();
    let warn_n = view.validation.warning_count();
    let err_n = view.validation.error_count();
    let is_ready = view.validation.is_ready();

    // Real-time progress calculation
    let (prog_pct, prog_label) = if let Some(p) = &view.export_progress {
        let pct = if p.total > 0 {
            (p.completed as f32 / p.total as f32) * 100.0
        } else {
            0.0
        };
        (
            pct.clamp(0.0, 100.0),
            format!("[{}/{}] {}", p.completed, p.total, p.current_item),
        )
    } else {
        (0.0, String::new())
    };

    // Launch Readiness Hero Banner
    let hero_banner = div()
        .w_full()
        .flex_shrink_0()
        .px_5()
        .py_3p5()
        .border_b_1()
        .border_color(t.border)
        .bg(if is_ready {
            rgba(0x10b98114)
        } else {
            rgba(0xef444418)
        })
        .flex()
        .flex_col()
        .gap_2p5()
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
                        .items_center()
                        .gap_3()
                        .child(
                            div()
                                .size(px(40.0))
                                .rounded_xl()
                                .bg(if is_ready {
                                    rgba(0x10b98128)
                                } else {
                                    rgba(0xef444428)
                                })
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(ui_icon(
                                    if is_ready {
                                        "icons/shield-check.svg"
                                    } else {
                                        "icons/circle-alert.svg"
                                    },
                                    20.0,
                                    if is_ready {
                                        rgb(0x34d399).into()
                                    } else {
                                        rgb(0xf87171).into()
                                    },
                                )),
                        )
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
                                            div()
                                                .text_base()
                                                .font_weight(FontWeight::BOLD)
                                                .child(if is_ready {
                                                    lang.pick(
                                                        "Sẵn sàng xuất bản lên Store",
                                                        "Ready for Store Submission",
                                                    )
                                                } else {
                                                    lang.pick(
                                                        "Cần khắc phục lỗi trước khi nộp",
                                                        "Action required before publishing",
                                                    )
                                                }),
                                        )
                                        .child(badge_tag(
                                            format!("~{est_files} files"),
                                            accent_violet_soft(dark),
                                            accent_violet_text(dark),
                                        )),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_2()
                                        .child(stat_pill(
                                            lang.pick("Đạt", "Pass"),
                                            pass_n.to_string(),
                                            rgb(0x34d399).into(),
                                            rgba(0x10b98122).into(),
                                        ))
                                        .child(stat_pill(
                                            lang.pick("Cảnh báo", "Warn"),
                                            warn_n.to_string(),
                                            rgb(0xfbbf24).into(),
                                            rgba(0xf59e0b22).into(),
                                        ))
                                        .child(stat_pill(
                                            lang.pick("Lỗi", "Error"),
                                            err_n.to_string(),
                                            rgb(0xf87171).into(),
                                            rgba(0xef444422).into(),
                                        )),
                                ),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .when(
                            view.mcp_sync_busy && view.export_sub_tab == ExportSubTab::ExportAndValidate,
                            |d| {
                                d.child(
                                    pill_chip(
                                        "btn-mcp-live-pill",
                                        format!(
                                            "{} ({:.0}%)",
                                            lang.pick("MCP đang chạy", "MCP Running"),
                                            view.mcp_process.overall_pct
                                        ),
                                        true,
                                        dark,
                                        cx,
                                    )
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.export_sub_tab = ExportSubTab::PublishMcp;
                                        this.refresh_mcp_auth_status(cx);
                                        cx.notify();
                                    })),
                                )
                            },
                        )
                        .when(view.export_sub_tab == ExportSubTab::ExportAndValidate, |d| {
                            d.child(
                                action_chip(
                                    "btn-goto-publish-mcp",
                                    "icons/plug.svg",
                                    lang.pick("Publish bằng MCP →", "Publish via MCP →"),
                                    false,
                                    cx,
                                )
                                .py_2()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.export_sub_tab = ExportSubTab::PublishMcp;
                                    this.refresh_mcp_auth_status(cx);
                                    cx.notify();
                                })),
                            )
                        })
                        .child(
                            action_chip(
                                "btn-reveal-out",
                                "icons/folder-open.svg",
                                tr(lang, TextKey::ActionRevealFolder),
                                false,
                                cx,
                            )
                            .py_2()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.reveal_export_folder(cx);
                            })),
                        )
                        .child(
                            action_chip(
                                "btn-run-export",
                                if view.is_exporting {
                                    "icons/refresh-cw.svg"
                                } else {
                                    "icons/package.svg"
                                },
                                if view.is_exporting {
                                    format!("{} ({:.0}%)", tr(lang, TextKey::StatusExporting), prog_pct)
                                } else {
                                    lang.pick("Xuất trọn bộ ảnh ngay", "Export Full Asset Pack")
                                        .to_string()
                                },
                                view.export_sub_tab == ExportSubTab::ExportAndValidate,
                                cx,
                            )
                            .py_2()
                            .px_4()
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.run_export(window, cx);
                            })),
                        ),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap_1()
                .p(px(2.0))
                .rounded_lg()
                .border_1()
                .border_color(t.border)
                .bg(t.secondary.opacity(if dark { 0.35 } else { 0.55 }))
                .self_start()
                .child(
                    seg_item(
                        "exp-subtab-export",
                        Some("icons/package.svg"),
                        lang.pick("Xuất ảnh & Kiểm tra", "Export & Validate"),
                        view.export_sub_tab == ExportSubTab::ExportAndValidate,
                        dark,
                        cx,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.export_sub_tab = ExportSubTab::ExportAndValidate;
                        this.refresh_validation(cx);
                        cx.notify();
                    })),
                )
                .child(
                    seg_item(
                        "exp-subtab-publish",
                        Some("icons/plug.svg"),
                        lang.pick("Publish bằng MCP", "Publish via MCP"),
                        view.export_sub_tab == ExportSubTab::PublishMcp,
                        dark,
                        cx,
                    )
                    .when(
                        view.mcp_sync_busy
                            || view.is_active_vault_locked()
                            || view.mcp_process.state != shipapp_mcp::McpRunState::Idle,
                        |d| {
                            let dot_color = if view.mcp_sync_busy {
                                rgb(0x60a5fa)
                            } else if view.mcp_process.state == shipapp_mcp::McpRunState::Succeeded
                            {
                                rgb(0x10b981)
                            } else if matches!(
                                view.mcp_process.state,
                                shipapp_mcp::McpRunState::Failed
                                    | shipapp_mcp::McpRunState::PartialError
                            ) {
                                rgb(0xef4444)
                            } else {
                                rgb(0xf59e0b)
                            };
                            d.child(div().size(px(6.0)).rounded_full().bg(dot_color))
                        },
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.export_sub_tab = ExportSubTab::PublishMcp;
                        this.refresh_mcp_auth_status(cx);
                        cx.notify();
                    })),
                ),
        )
        .when(view.is_exporting, |d| {
            d.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(Progress::new("exp-prog").value(prog_pct))
                    .child(
                        div()
                            .flex()
                            .justify_between()
                            .text_size(px(11.0))
                            .text_color(t.muted_foreground)
                            .child(prog_label)
                            .child(format!("{:.0}%", prog_pct)),
                    ),
            )
        });

    let ios_checks = DeviceTarget::APP_STORE_ALL.iter().map(|&tgt| {
        let checked = view.project.is_target_enabled(tgt);
        div()
            .flex()
            .items_center()
            .justify_between()
            .child(
                Checkbox::new(format!("chk-{tgt:?}"))
                    .checked(checked)
                    .label(tgt.display_name(lang))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.record_undo();
                        this.project.toggle_target(tgt);
                        this.mark_dirty(cx);
                    })),
            )
            .when(tgt.is_required_default(), |d| {
                d.child(badge_tag(
                    tr(lang, TextKey::LabelRequired),
                    accent_violet_soft(dark),
                    accent_violet_text(dark),
                ))
            })
    });

    let play_checks = DeviceTarget::GOOGLE_PLAY_ALL.iter().map(|&tgt| {
        let checked = view.project.is_target_enabled(tgt);
        div()
            .flex()
            .items_center()
            .justify_between()
            .child(
                Checkbox::new(format!("chk-{tgt:?}"))
                    .checked(checked)
                    .label(tgt.display_name(lang))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.record_undo();
                        this.project.toggle_target(tgt);
                        this.mark_dirty(cx);
                    })),
            )
            .when(tgt.is_required_default(), |d| {
                d.child(badge_tag(
                    tr(lang, TextKey::LabelRequired),
                    rgba(0x10b98128).into(),
                    rgb(0x34d399).into(),
                ))
            })
    });

    // Localization coverage matrix
    let locale_rows = view.project.locales.iter().map(|entry| {
        let code = entry.code.clone();
        let code_del = code.clone();
        let code_sw = code.clone();
        let code_fill = code.clone();
        let is_cur = code == view.project.active_locale;
        let can_del = view.project.locales.len() > 1;
        let (filled, total) = view.project.locale_headline_coverage(&code);
        let full = filled == total && total > 0;
        let rtl = is_rtl_locale(&code);
        let apple_code = apple_fastlane_locale(&code);
        let play_code = play_fastlane_locale(&code);

        div()
            .flex()
            .items_center()
            .justify_between()
            .gap_2()
            .p_2()
            .rounded_lg()
            .border_1()
            .border_color(if is_cur {
                rgb(0x7c3aed).into()
            } else {
                t.border
            })
            .bg(if is_cur {
                accent_violet_soft(dark)
            } else {
                t.secondary.opacity(0.22)
            })
            .child(
                div()
                    .id(format!("exp-loc-{code}"))
                    .cursor_pointer()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap_2()
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.switch_locale(code_sw.clone(), window, cx);
                    }))
                    .child(ui_icon("icons/globe.svg", 13.0, t.muted_foreground))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .min_w_0()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .truncate()
                                            .child(format!("{} ({code})", entry.name)),
                                    )
                                    .when(rtl, |d| {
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
                                    .text_color(t.muted_foreground)
                                    .child(format!("iOS: {apple_code} • Play: {play_code}")),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .when(!full, |d| {
                        d.child(
                            icon_btn(
                                format!("fill-loc-{code}"),
                                "icons/wand-sparkles.svg",
                                false,
                                cx,
                            )
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.record_undo();
                                this.project.fill_starter_copy_for_locale(&code_fill);
                                this.sync_controls_from_model(window, cx);
                                this.mark_dirty(cx);
                                this.schedule_render_all(cx);
                            })),
                        )
                    })
                    .child(badge_tag(
                        format!("{filled}/{total}"),
                        if full {
                            rgba(0x10b98128).into()
                        } else {
                            rgba(0xf59e0b2e).into()
                        },
                        if full {
                            rgb(0x34d399).into()
                        } else {
                            rgb(0xfbbf24).into()
                        },
                    ))
                    .when(can_del, |d| {
                        d.child(
                            icon_btn(format!("del-loc-{code}"), "icons/x.svg", true, cx).on_click(
                                cx.listener(move |this, _, window, cx| {
                                    this.record_undo();
                                    if this.project.remove_locale(&code_del) {
                                        this.sync_controls_from_model(window, cx);
                                        this.mark_dirty(cx);
                                        this.schedule_render_all(cx);
                                    }
                                }),
                            ),
                        )
                    }),
            )
    });

    let pack_defs: &[(&str, &str, &[&str])] = &[
        ("pack-top5", lang.pick("Top 5 toàn cầu", "Global Top 5"), LOCALE_PACK_GLOBAL_TOP5),
        ("pack-americas", lang.pick("Châu Mỹ", "Americas"), LOCALE_PACK_AMERICAS),
        ("pack-sea", lang.pick("Đông Nam Á", "Southeast Asia"), LOCALE_PACK_SEA),
        ("pack-eu", lang.pick("Châu Âu", "Europe"), LOCALE_PACK_EUROPE),
        ("pack-ea", lang.pick("Đông Á", "East Asia"), LOCALE_PACK_EAST_ASIA),
    ];
    let pack_chips: Vec<_> = pack_defs
        .iter()
        .map(|&(id, label, codes)| {
            action_chip(id, "icons/plus.svg", label, false, cx).on_click(cx.listener(
                move |this, _, window, cx| {
                    this.add_locale_pack(codes, window, cx);
                },
            ))
        })
        .collect();

    let preset_add_chips = POPULAR_STORE_LOCALES
        .iter()
        .filter(|spec| !view.project.locales.iter().any(|l| l.code == spec.code))
        .map(|spec| {
            let code = spec.code;
            let name = spec.native_name;
            let label = if spec.rtl {
                format!("+ {name} ({code} • RTL)")
            } else {
                format!("+ {name} ({code})")
            };
            pill_chip(format!("add-loc-{code}"), label, false, dark, cx).on_click(cx.listener(
                move |this, _, window, cx| {
                    this.add_locale_with_starter(code, name, false, window, cx);
                },
            ))
        });

    let filter = view.validation_filter;
    let filtered_rows = view
        .validation
        .items
        .iter()
        .filter(|item| match filter {
            ValidationFilter::All => true,
            ValidationFilter::IssuesOnly => item.severity != ValidationSeverity::Pass,
            ValidationFilter::PassedOnly => item.severity == ValidationSeverity::Pass,
        })
        .enumerate()
        .map(|(idx, item)| {
            let (icon, fg, bg) = match item.severity {
                ValidationSeverity::Pass => (
                    "icons/circle-check.svg",
                    rgb(0x34d399),
                    rgba(0x10b98114),
                ),
                ValidationSeverity::Warning => (
                    "icons/triangle-alert.svg",
                    rgb(0xfbbf24),
                    rgba(0xf59e0b18),
                ),
                ValidationSeverity::Error => (
                    "icons/circle-alert.svg",
                    rgb(0xf87171),
                    rgba(0xef44441c),
                ),
            };
            let copy_payload = (item.severity != ValidationSeverity::Pass).then(|| {
                format!("[{}] {}: {}", item.code, item.title(lang), item.detail(lang))
            });
            div()
                .flex()
                .items_start()
                .gap_2p5()
                .p_2p5()
                .rounded_lg()
                .border_1()
                .border_color(t.border)
                .bg(bg)
                .child(ui_icon(icon, 15.0, fg.into()))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap_0p5()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(fg)
                                .child(item.title(lang).to_string()),
                        )
                        .child(
                            div()
                                .text_size(px(11.0))
                                .text_color(t.muted_foreground)
                                .child(item.detail(lang).to_string()),
                        ),
                )
                .when_some(copy_payload, |row, payload| {
                    row.child(compact_copy_error_btn(
                        format!("val-issue-copy-{idx}"),
                        payload,
                        lang,
                    ))
                })
        });

    let layout_chips = ExportLayout::ALL.iter().map(|&lay| {
        pill_chip(
            format!("exp-lay-{lay:?}"),
            lay.label(lang),
            view.project.export.layout == lay,
            dark,
            cx,
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            this.record_undo();
            this.project.export.layout = lay;
            this.mark_dirty(cx);
        }))
    });

    let is_png = matches!(view.project.export.image_format, OutputFormat::Png);

    if view.export_sub_tab == ExportSubTab::PublishMcp {
        return div()
            .size_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(hero_banner)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .overflow_hidden()
                    .child(crate::ui::publish_view::render_publish_mcp_view(view, cx)),
            )
            .into_any_element();
    }

    div()
        .size_full()
        .flex()
        .flex_col()
        .overflow_hidden()
        .child(hero_banner)
        .child(
            div()
                .flex_1()
                .min_h_0()
                .w_full()
                .flex()
                .overflow_hidden()
                // Left column: Targets, Localization Matrix, Export Settings
                .child(
                    div()
                        .id("export-left-scroll")
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .p_4()
                        .overflow_y_scrollbar()
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_3()
                                .child(
                                    section_card(cx)
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .justify_between()
                                                .child(section_header(
                                                    "icons/smartphone.svg",
                                                    tr(lang, TextKey::SectionDeviceTargets),
                                                    cx,
                                                ))
                                                .child(
                                                    pill_chip(
                                                        "btn-rec-targets",
                                                        lang.pick(
                                                            "Chọn chuẩn 2026",
                                                            "Recommended",
                                                        ),
                                                        false,
                                                        dark,
                                                        cx,
                                                    )
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.select_recommended_targets(cx);
                                                    })),
                                                ),
                                        )
                                        .child(field_label("Apple App Store Connect (2026)", cx))
                                        .child(div().flex().flex_col().gap_2().children(ios_checks))
                                        .child(div().h(px(1.0)).w_full().bg(t.border).my_1())
                                        .child(field_label("Google Play Console (2026)", cx))
                                        .child(
                                            div().flex().flex_col().gap_2().children(play_checks),
                                        ),
                                )
                                .child(
                                    section_card(cx)
                                        .child(section_header(
                                            "icons/globe.svg",
                                            tr(lang, TextKey::SectionLocalizations),
                                            cx,
                                        ))
                                        .child(
                                            div().flex().flex_col().gap_1p5().children(locale_rows),
                                        )
                                        .child(field_label(
                                            lang.pick(
                                                "Gói ngôn ngữ phổ biến (thêm 1 chạm)",
                                                "Popular Language Packs",
                                            ),
                                            cx,
                                        ))
                                        .child(
                                            div()
                                                .flex()
                                                .flex_wrap()
                                                .gap_1p5()
                                                .children(pack_chips),
                                        )
                                        .child(field_label(
                                            lang.pick(
                                                "Thêm nhanh (32 ngôn ngữ Store)",
                                                "Quick add (32 Store Locales)",
                                            ),
                                            cx,
                                        ))
                                        .child(
                                            div()
                                                .flex()
                                                .flex_wrap()
                                                .gap_1p5()
                                                .children(preset_add_chips),
                                        )
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .gap_2()
                                                .child(
                                                    div()
                                                        .flex_1()
                                                        .child(Input::new(&view.new_locale_input)),
                                                )
                                                .child(
                                                    action_chip(
                                                        "btn-add-custom-loc",
                                                        "icons/plus.svg",
                                                        tr(lang, TextKey::ActionAddLocale),
                                                        false,
                                                        cx,
                                                    )
                                                    .on_click(cx.listener(
                                                        |this, _, window, cx| {
                                                            let raw = this
                                                                .new_locale_input
                                                                .read(cx)
                                                                .value()
                                                                .to_string();
                                                            let code = raw.trim();
                                                            if !code.is_empty() {
                                                                let (canonical, name) =
                                                                    if let Some(spec) =
                                                                        find_store_locale(code)
                                                                    {
                                                                        (
                                                                            spec.code,
                                                                            spec.native_name,
                                                                        )
                                                                    } else {
                                                                        (code, code)
                                                                    };
                                                                this.add_locale_with_starter(
                                                                    canonical,
                                                                    name,
                                                                    false,
                                                                    window,
                                                                    cx,
                                                                );
                                                                this.new_locale_input.update(
                                                                    cx,
                                                                    |s, cx| {
                                                                        s.set_value("", window, cx)
                                                                    },
                                                                );
                                                            }
                                                        },
                                                    )),
                                                ),
                                        ),
                                )
                                .child(
                                    section_card(cx)
                                        .child(section_header(
                                            "icons/sliders-horizontal.svg",
                                            tr(lang, TextKey::SectionExportSettings),
                                            cx,
                                        ))
                                        .child(field_label(tr(lang, TextKey::LabelOutputDir), cx))
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .gap_2()
                                                .child(
                                                    div()
                                                        .flex_1()
                                                        .child(Input::new(&view.output_dir_input)),
                                                )
                                                .child(
                                                    action_chip(
                                                        "btn-pick-out",
                                                        "icons/folder-open.svg",
                                                        lang.pick("Chọn…", "Browse…"),
                                                        false,
                                                        cx,
                                                    )
                                                    .on_click(cx.listener(
                                                        |this, _, window, cx| {
                                                            this.pick_output_dir(window, cx);
                                                        },
                                                    )),
                                                ),
                                        )
                                        .child(field_label(
                                            tr(lang, TextKey::LabelExportLayout),
                                            cx,
                                        ))
                                        .child(
                                            div()
                                                .flex()
                                                .flex_wrap()
                                                .gap_1p5()
                                                .children(layout_chips),
                                        )
                                        .child(field_label(
                                            tr(lang, TextKey::LabelImageFormat),
                                            cx,
                                        ))
                                        .child(
                                            div()
                                                .flex()
                                                .gap_1p5()
                                                .child(
                                                    pill_chip(
                                                        "fmt-png",
                                                        "PNG (24-bit)",
                                                        is_png,
                                                        dark,
                                                        cx,
                                                    )
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.record_undo();
                                                        this.project.export.image_format =
                                                            OutputFormat::Png;
                                                        this.mark_dirty(cx);
                                                    })),
                                                )
                                                .child(
                                                    pill_chip(
                                                        "fmt-jpg",
                                                        "JPEG (92%)",
                                                        !is_png,
                                                        dark,
                                                        cx,
                                                    )
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.record_undo();
                                                        this.project.export.image_format =
                                                            OutputFormat::Jpeg { quality: 92 };
                                                        this.mark_dirty(cx);
                                                    })),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .flex()
                                                .flex_col()
                                                .gap_2()
                                                .mt_1()
                                                .child(
                                                    Switch::new("exp-zip")
                                                        .checked(view.project.export.create_zip)
                                                        .label(tr(lang, TextKey::LabelCreateZip))
                                                        .on_click(cx.listener(
                                                            |this, checked: &bool, _, cx| {
                                                                this.record_undo();
                                                                this.project.export.create_zip =
                                                                    *checked;
                                                                this.mark_dirty(cx);
                                                            },
                                                        )),
                                                )
                                                .child(
                                                    Switch::new("exp-play-frameless")
                                                        .checked(
                                                            view.project
                                                                .export
                                                                .google_play_frameless_override,
                                                        )
                                                        .label(tr(
                                                            lang,
                                                            TextKey::LabelPlayFrameless,
                                                        ))
                                                        .on_click(cx.listener(
                                                            |this, checked: &bool, _, cx| {
                                                                this.record_undo();
                                                                this.project
                                                                    .export
                                                                    .google_play_frameless_override =
                                                                    *checked;
                                                                this.mark_dirty(cx);
                                                                this.schedule_render_all(cx);
                                                            },
                                                        )),
                                                )
                                                .child(
                                                    Switch::new("exp-inc-shots")
                                                        .checked(
                                                            view.project.export.include_screenshots,
                                                        )
                                                        .label(lang.pick(
                                                            "Bao gồm Screenshots",
                                                            "Include Screenshots",
                                                        ))
                                                        .on_click(cx.listener(
                                                            |this, checked: &bool, _, cx| {
                                                                this.record_undo();
                                                                this.project
                                                                    .export
                                                                    .include_screenshots = *checked;
                                                                this.mark_dirty(cx);
                                                            },
                                                        )),
                                                )
                                                .child(
                                                    Switch::new("exp-inc-fg")
                                                        .checked(
                                                            view.project
                                                                .export
                                                                .include_feature_graphic,
                                                        )
                                                        .label(lang.pick(
                                                            "Bao gồm Feature Graphic 1024×500",
                                                            "Include Feature Graphic 1024×500",
                                                        ))
                                                        .on_click(cx.listener(
                                                            |this, checked: &bool, _, cx| {
                                                                this.record_undo();
                                                                this.project
                                                                    .export
                                                                    .include_feature_graphic =
                                                                    *checked;
                                                                this.mark_dirty(cx);
                                                            },
                                                        )),
                                                )
                                                .child(
                                                    Switch::new("exp-inc-icons")
                                                        .checked(
                                                            view.project
                                                                .export
                                                                .include_app_store_icon
                                                                && view
                                                                    .project
                                                                    .export
                                                                    .include_google_play_icon,
                                                        )
                                                        .label(lang.pick(
                                                            "Bao gồm Store Icons (1024 & 512)",
                                                            "Include Store Icons (1024 & 512)",
                                                        ))
                                                        .on_click(cx.listener(
                                                            |this, checked: &bool, _, cx| {
                                                                this.record_undo();
                                                                this.project
                                                                    .export
                                                                    .include_app_store_icon =
                                                                    *checked;
                                                                this.project
                                                                    .export
                                                                    .include_google_play_icon =
                                                                    *checked;
                                                                this.mark_dirty(cx);
                                                            },
                                                        )),
                                                ),
                                        ),
                                ),
                        ),
                )
                // Right column: Last summary + Filterable Compliance Checklist
                .child(
                    div()
                        .id("export-right-scroll")
                        .w(px(440.0))
                        .h_full()
                        .flex_shrink_0()
                        .border_l_1()
                        .border_color(t.border)
                        .p_4()
                        .overflow_y_scrollbar()
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_3()
                                .when_some(view.export_error.clone(), |d, err| {
                                    let dismiss = div()
                                        .id("export-dismiss-err")
                                        .cursor_pointer()
                                        .child(ui_icon("icons/x.svg", 13.0, t.muted_foreground))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.export_error = None;
                                            cx.notify();
                                        }))
                                        .into_any_element();
                                    d.child(error_banner("export-err", err, lang, Some(dismiss)))
                                })
                                .when_some(view.last_export_summary.clone(), |d, sum| {
                                    d.child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap_1p5()
                                            .p_3p5()
                                            .rounded_xl()
                                            .bg(rgba(0x10b98118))
                                            .border_1()
                                            .border_color(rgba(0x10b98155))
                                            .child(
                                                div()
                                                    .flex()
                                                    .items_center()
                                                    .gap_2()
                                                    .child(ui_icon(
                                                        "icons/circle-check.svg",
                                                        15.0,
                                                        rgb(0x34d399).into(),
                                                    ))
                                                    .child(
                                                        div()
                                                            .text_xs()
                                                            .font_weight(FontWeight::BOLD)
                                                            .text_color(rgb(0x34d399))
                                                            .child(format!(
                                                                "{} {} files • {:.2} MB • {} ms",
                                                                lang.pick(
                                                                    "Xuất thành công:",
                                                                    "Export complete:",
                                                                ),
                                                                sum.files_written.len(),
                                                                sum.total_bytes as f64
                                                                    / (1024.0 * 1024.0),
                                                                sum.elapsed_ms
                                                            )),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .text_size(px(11.0))
                                                    .text_color(t.muted_foreground)
                                                    .child(sum.output_dir.display().to_string()),
                                            )
                                            .when_some(sum.zip_path, |d2, zp| {
                                                d2.child(
                                                    div()
                                                        .text_size(px(11.0))
                                                        .text_color(rgb(0x38bdf8))
                                                        .child(format!("ZIP: {}", zp.display())),
                                                )
                                            }),
                                    )
                                })
                                .child(
                                    section_card(cx)
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .justify_between()
                                                .child(section_header(
                                                    "icons/shield-check.svg",
                                                    tr(lang, TextKey::SectionValidation),
                                                    cx,
                                                ))
                                                .child(
                                                    div()
                                                        .flex()
                                                        .items_center()
                                                        .gap_1p5()
                                                        .when(err_n + warn_n > 0, |r| {
                                                            let all_issues = view
                                                                .validation
                                                                .items
                                                                .iter()
                                                                .filter(|it| {
                                                                    it.severity
                                                                        != ValidationSeverity::Pass
                                                                })
                                                                .map(|it| {
                                                                    format!(
                                                                        "[{}] {}: {}",
                                                                        it.code,
                                                                        it.title(lang),
                                                                        it.detail(lang)
                                                                    )
                                                                })
                                                                .collect::<Vec<_>>()
                                                                .join("\n");
                                                            r.child(
                                                                action_chip(
                                                                    "btn-copy-issues",
                                                                    "icons/copy.svg",
                                                                    lang.pick(
                                                                        "Copy tất cả lỗi",
                                                                        "Copy Issues",
                                                                    ),
                                                                    false,
                                                                    cx,
                                                                )
                                                                .on_click(move |_, window, cx| {
                                                                    cx.write_to_clipboard(
                                                                        ClipboardItem::new_string(
                                                                            all_issues.clone(),
                                                                        ),
                                                                    );
                                                                    window.push_notification(
                                                                        Notification::success(
                                                                            lang.pick(
                                                                                "Đã sao chép tất cả lỗi & cảnh báo",
                                                                                "Copied all issues to clipboard",
                                                                            ),
                                                                        ),
                                                                        cx,
                                                                    );
                                                                }),
                                                            )
                                                        })
                                                        .child(
                                                            action_chip(
                                                                "btn-revalidate",
                                                                "icons/refresh-cw.svg",
                                                                lang.pick("Quét lại", "Re-check"),
                                                                false,
                                                                cx,
                                                            )
                                                            .on_click(cx.listener(
                                                                |this, _, _, cx| {
                                                                    this.refresh_validation(cx);
                                                                },
                                                            )),
                                                        ),
                                                ),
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
                                                            "flt-all",
                                                            None,
                                                            format!(
                                                                "{} ({})",
                                                                lang.pick("Tất cả", "All"),
                                                                view.validation.items.len()
                                                            ),
                                                            filter == ValidationFilter::All,
                                                            dark,
                                                            cx,
                                                        )
                                                        .w_full()
                                                        .on_click(cx.listener(|this, _, _, cx| {
                                                            this.validation_filter =
                                                                ValidationFilter::All;
                                                            cx.notify();
                                                        })),
                                                    ),
                                                )
                                                .child(
                                                    div().flex_1().child(
                                                        seg_item(
                                                            "flt-issues",
                                                            None,
                                                            format!(
                                                                "{} ({})",
                                                                lang.pick("Chú ý", "Issues"),
                                                                warn_n + err_n
                                                            ),
                                                            filter == ValidationFilter::IssuesOnly,
                                                            dark,
                                                            cx,
                                                        )
                                                        .w_full()
                                                        .on_click(cx.listener(|this, _, _, cx| {
                                                            this.validation_filter =
                                                                ValidationFilter::IssuesOnly;
                                                            cx.notify();
                                                        })),
                                                    ),
                                                )
                                                .child(
                                                    div().flex_1().child(
                                                        seg_item(
                                                            "flt-pass",
                                                            None,
                                                            format!(
                                                                "{} ({pass_n})",
                                                                lang.pick("Đạt", "Pass")
                                                            ),
                                                            filter == ValidationFilter::PassedOnly,
                                                            dark,
                                                            cx,
                                                        )
                                                        .w_full()
                                                        .on_click(cx.listener(|this, _, _, cx| {
                                                            this.validation_filter =
                                                                ValidationFilter::PassedOnly;
                                                            cx.notify();
                                                        })),
                                                    ),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .flex()
                                                .flex_col()
                                                .gap_2()
                                                .children(filtered_rows),
                                        ),
                                ),
                        ),
                ),
        )
        .into_any_element()
}

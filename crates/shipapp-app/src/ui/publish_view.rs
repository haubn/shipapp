use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Input, Textarea};
use gpui_kit::component::notification::Notification;
use gpui_kit::component::progress::Progress;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{ActiveTheme, Disableable, Sizable, WindowExt};
use gpui_kit::{
    App, ClipboardItem, Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px, rgb, rgba,
};
use shipapp_core::{LocaleEntry, UiLang, find_store_locale};
use shipapp_mcp::{
    McpLogLevel, McpProcessTracker, McpRunState, McpStepStatus, SyncBothStoresOptions,
    format_plain_log,
};
use std::sync::atomic::Ordering;
use std::time::Duration;

use crate::ui::helpers::{
    accent_violet_soft, accent_violet_text, badge_tag, compact_copy_error_btn, error_banner,
    error_notification, field_label, pill_chip, section_card, section_header, seg_item, ui_icon,
};
use crate::ui::{ActiveTab, McpLogFilter, McpSyncPlatform, ShipAppView};

fn pick<'a>(lang: UiLang, en: &'a str, vi: &'a str) -> &'a str {
    lang.pick(vi, en)
}

fn opt_non_empty(raw: String) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn truncate_chars(s: &str, max: usize) -> String {
    s.chars().take(max).collect()
}

fn sync_platform_code(p: McpSyncPlatform) -> &'static str {
    match p {
        McpSyncPlatform::Both => "both",
        McpSyncPlatform::GooglePlay => "google_play",
        McpSyncPlatform::AppStore => "app_store",
    }
}

fn counter_field_label(
    label: &str,
    len: usize,
    max: usize,
    cx: &Context<ShipAppView>,
) -> impl IntoElement {
    let muted = cx.theme().muted_foreground;
    let color: gpui_kit::Hsla = if len > max {
        rgb(0xf87171).into()
    } else if len > 0 {
        rgb(0x34d399).into()
    } else {
        muted
    };
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap_2()
        .child(field_label(label, cx))
        .child(
            div()
                .text_size(px(10.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(color)
                .child(format!("{len}/{max}")),
        )
}

fn run_state_style(
    state: McpRunState,
    lang: UiLang,
) -> (&'static str, gpui_kit::Hsla, gpui_kit::Hsla) {
    match state {
        McpRunState::Idle => (
            pick(lang, "IDLE", "CHỜ CHẠY"),
            rgba(0x64748b28).into(),
            rgb(0x94a3b8).into(),
        ),
        McpRunState::Running => (
            pick(lang, "RUNNING", "ĐANG CHẠY"),
            rgba(0x3b82f628).into(),
            rgb(0x60a5fa).into(),
        ),
        McpRunState::Succeeded => (
            pick(lang, "SUCCEEDED", "HOÀN TẤT"),
            rgba(0x10b98126).into(),
            rgb(0x34d399).into(),
        ),
        McpRunState::PartialError => (
            pick(lang, "PARTIAL", "LỖI MỘT PHẦN"),
            rgba(0xf59e0b26).into(),
            rgb(0xfbbf24).into(),
        ),
        McpRunState::Failed => (
            pick(lang, "FAILED", "THẤT BẠI"),
            rgba(0xef444428).into(),
            rgb(0xf87171).into(),
        ),
        McpRunState::Cancelled => (
            pick(lang, "CANCELLED", "ĐÃ HỦY"),
            rgba(0xf59e0b24).into(),
            rgb(0xfbbf24).into(),
        ),
    }
}

fn step_status_visual(
    status: McpStepStatus,
) -> (&'static str, gpui_kit::Hsla, gpui_kit::Hsla) {
    match status {
        McpStepStatus::Pending => (
            "icons/check.svg",
            rgba(0x64748b1c).into(),
            rgb(0x64748b).into(),
        ),
        McpStepStatus::Running => (
            "icons/refresh-cw.svg",
            rgba(0x7c3aed28).into(),
            rgb(0xa78bfa).into(),
        ),
        McpStepStatus::Succeeded => (
            "icons/circle-check.svg",
            rgba(0x10b98120).into(),
            rgb(0x34d399).into(),
        ),
        McpStepStatus::Warning => (
            "icons/triangle-alert.svg",
            rgba(0xf59e0b20).into(),
            rgb(0xfbbf24).into(),
        ),
        McpStepStatus::Failed => (
            "icons/circle-alert.svg",
            rgba(0xef444422).into(),
            rgb(0xf87171).into(),
        ),
        McpStepStatus::Skipped => (
            "icons/x.svg",
            rgba(0x64748b14).into(),
            rgb(0x64748b).into(),
        ),
        McpStepStatus::Cancelled => (
            "icons/x.svg",
            rgba(0xf59e0b1a).into(),
            rgb(0xfbbf24).into(),
        ),
    }
}

fn log_level_colors(level: McpLogLevel) -> (gpui_kit::Hsla, gpui_kit::Hsla) {
    match level {
        McpLogLevel::Info => (rgba(0x64748b22).into(), rgb(0x94a3b8).into()),
        McpLogLevel::Step => (rgba(0x7c3aed28).into(), rgb(0xc4b5fd).into()),
        McpLogLevel::Rpc => (rgba(0x3b82f624).into(), rgb(0x60a5fa).into()),
        McpLogLevel::Success => (rgba(0x10b98126).into(), rgb(0x34d399).into()),
        McpLogLevel::Warn => (rgba(0xf59e0b26).into(), rgb(0xfbbf24).into()),
        McpLogLevel::Error => (rgba(0xef444428).into(), rgb(0xf87171).into()),
    }
}

// ---------------------------------------------------------------------------
// Publish via MCP, Store Listings, and Process Log Actions on ShipAppView
// ---------------------------------------------------------------------------
impl ShipAppView {
    pub fn sync_mcp_listing_inputs(&mut self, window: &mut Window, cx: &mut App) {
        let prev = self.syncing_inputs;
        self.syncing_inputs = true;
        let loc = self.project.active_locale.clone();
        let listing = self
            .project
            .store_listings
            .get(&loc)
            .cloned()
            .unwrap_or_default();

        self.mcp_play_title_input
            .update(cx, |s, cx| s.set_value(listing.play_title, window, cx));
        self.mcp_play_short_desc_input.update(cx, |s, cx| {
            s.set_value(listing.play_short_description, window, cx)
        });
        self.mcp_play_full_desc_input.update(cx, |s, cx| {
            s.set_value(listing.play_full_description, window, cx)
        });
        self.mcp_apple_name_input
            .update(cx, |s, cx| s.set_value(listing.app_store_name, window, cx));
        self.mcp_apple_subtitle_input.update(cx, |s, cx| {
            s.set_value(listing.app_store_subtitle, window, cx)
        });
        self.mcp_apple_keywords_input.update(cx, |s, cx| {
            s.set_value(listing.app_store_keywords, window, cx)
        });
        self.mcp_apple_promo_input.update(cx, |s, cx| {
            s.set_value(listing.app_store_promotional_text, window, cx)
        });
        self.mcp_apple_desc_input.update(cx, |s, cx| {
            s.set_value(listing.app_store_description, window, cx)
        });
        self.mcp_apple_whats_new_input.update(cx, |s, cx| {
            s.set_value(listing.app_store_whats_new, window, cx)
        });

        self.syncing_inputs = prev;
    }

    pub fn mirror_play_to_apple_listing(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.record_undo_coalesced("mirror_play_to_apple");
        let loc = self.project.active_locale.clone();
        let entry = self.project.store_listings.entry(loc.clone()).or_default();
        if !entry.play_title.trim().is_empty() {
            entry.app_store_name = truncate_chars(&entry.play_title, 30);
        }
        if !entry.play_short_description.trim().is_empty() {
            entry.app_store_subtitle = truncate_chars(&entry.play_short_description, 30);
            entry.app_store_promotional_text = truncate_chars(&entry.play_short_description, 170);
        }
        if !entry.play_full_description.trim().is_empty() {
            entry.app_store_description = truncate_chars(&entry.play_full_description, 4000);
        }
        self.mark_dirty(cx);
        self.sync_mcp_listing_inputs(window, cx);
        self.mcp_error = None;
        self.mcp_status_message = Some(format!(
            "{} ({loc})",
            pick(
                self.ui_lang,
                "Copied Google Play listing fields → Apple App Store (auto-fit limits)",
                "Đã sao chép nội dung Google Play → Apple App Store (tự cắt theo giới hạn ký tự)",
            )
        ));
        cx.notify();
    }

    pub fn mirror_apple_to_play_listing(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.record_undo_coalesced("mirror_apple_to_play");
        let loc = self.project.active_locale.clone();
        let entry = self.project.store_listings.entry(loc.clone()).or_default();
        if !entry.app_store_name.trim().is_empty() {
            entry.play_title = truncate_chars(&entry.app_store_name, 30);
        }
        let short_src = if !entry.app_store_subtitle.trim().is_empty() {
            entry.app_store_subtitle.as_str()
        } else {
            entry.app_store_promotional_text.as_str()
        };
        if !short_src.trim().is_empty() {
            entry.play_short_description = truncate_chars(short_src, 80);
        }
        if !entry.app_store_description.trim().is_empty() {
            entry.play_full_description = truncate_chars(&entry.app_store_description, 4000);
        }
        self.mark_dirty(cx);
        self.sync_mcp_listing_inputs(window, cx);
        self.mcp_error = None;
        self.mcp_status_message = Some(format!(
            "{} ({loc})",
            pick(
                self.ui_lang,
                "Copied Apple App Store listing fields → Google Play (auto-fit limits)",
                "Đã sao chép nội dung Apple App Store → Google Play (tự cắt theo giới hạn ký tự)",
            )
        ));
        cx.notify();
    }

    fn append_mcp_ad_hoc_log(
        &mut self,
        level: McpLogLevel,
        stage: &str,
        tool: Option<&str>,
        message: impl Into<String>,
    ) {
        if let Ok(mut t) = self.mcp_process_shared.lock() {
            t.log(level, stage, tool, message);
            self.mcp_process = t.snapshot();
        }
    }

    pub fn cancel_mcp_publish_process(&mut self, cx: &mut Context<Self>) {
        if !self.mcp_sync_busy {
            return;
        }
        self.mcp_process_cancel.store(true, Ordering::SeqCst);
        self.append_mcp_ad_hoc_log(
            McpLogLevel::Warn,
            "pipeline",
            None,
            "Cancellation requested — finishing active request and cleaning up…",
        );
        cx.notify();
    }

    pub fn clear_mcp_publish_process(&mut self, cx: &mut Context<Self>) {
        if self.mcp_sync_busy {
            return;
        }
        if let Ok(mut t) = self.mcp_process_shared.lock() {
            *t = McpProcessTracker::idle();
            self.mcp_process = t.snapshot();
        }
        self.mcp_sync_last_report = None;
        cx.notify();
    }

    pub fn fetch_mcp_apple_versions(&mut self, cx: &mut Context<Self>) {
        if self.mcp_sync_busy {
            return;
        }
        let cfg = self.effective_store_config_for_sync(cx);
        let app_id = cfg.app_store.default_app_id.clone();
        self.mcp_sync_busy = true;
        self.mcp_sync_busy_label = pick(
            self.ui_lang,
            "Fetching App Store versions…",
            "Đang tải danh sách phiên bản App Store…",
        )
        .to_string();
        self.mcp_error = None;
        self.append_mcp_ad_hoc_log(
            McpLogLevel::Rpc,
            "app_store",
            Some("appstore_list_versions"),
            format!(
                "Fetching iOS App Store versions (app_id={})…",
                app_id.as_deref().unwrap_or("default")
            ),
        );
        cx.notify();

        let task = cx.background_executor().spawn(async move {
            shipapp_mcp::fetch_app_store_versions_blocking(cfg, app_id)
        });
        cx.spawn(async move |this, cx| {
            let res = task.await;
            let _ = this.update(cx, |view, cx| {
                view.mcp_sync_busy = false;
                view.mcp_sync_busy_label.clear();
                match res {
                    Ok(versions) => {
                        let count = versions.len();
                        let editable_hint = versions
                            .iter()
                            .find(|v| v.editable)
                            .map(|v| format!(" — editable: {} ({})", v.version_string, v.id))
                            .unwrap_or_default();
                        view.mcp_apple_versions = versions;
                        view.mcp_error = None;
                        let msg = format!(
                            "{} {count}{editable_hint}",
                            pick(
                                view.ui_lang,
                                "Loaded App Store versions:",
                                "Đã tải số phiên bản App Store:",
                            )
                        );
                        view.append_mcp_ad_hoc_log(
                            McpLogLevel::Success,
                            "app_store",
                            Some("appstore_list_versions"),
                            msg.clone(),
                        );
                        view.mcp_status_message = Some(msg);
                    }
                    Err(err) => {
                        let msg = err.to_string();
                        view.append_mcp_ad_hoc_log(
                            McpLogLevel::Error,
                            "app_store",
                            Some("appstore_list_versions"),
                            msg.clone(),
                        );
                        view.mcp_error = Some(msg);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn pull_mcp_store_listings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.mcp_sync_busy {
            return;
        }
        let cfg = self.effective_store_config_for_sync(cx);
        let pkg = cfg
            .google_play
            .default_package_name
            .clone()
            .or_else(|| opt_non_empty(self.project.bundle_id.clone()));
        let app_id = cfg.app_store.default_app_id.clone();
        let version_id = opt_non_empty(self.mcp_sync_version_id_input.read(cx).value().to_string());
        let platforms = vec![sync_platform_code(self.mcp_sync_platform).to_string()];

        self.mcp_sync_busy = true;
        self.mcp_sync_busy_label = pick(
            self.ui_lang,
            "Pulling live store listings…",
            "Đang kéo nội dung hiện có từ Store…",
        )
        .to_string();
        self.mcp_error = None;
        self.append_mcp_ad_hoc_log(
            McpLogLevel::Rpc,
            "pull_listings",
            Some("gplay_list_listings"),
            format!("Pulling live listings ({})…", platforms.join(",")),
        );
        cx.notify();

        let win_handle = window.window_handle();
        let task = cx.background_executor().spawn(async move {
            shipapp_mcp::pull_store_listings_blocking(cfg, pkg, app_id, version_id, platforms)
        });
        cx.spawn(async move |this, cx| {
            let res = task.await;
            let _ = this.update(cx, |view, cx| {
                view.mcp_sync_busy = false;
                view.mcp_sync_busy_label.clear();
                match res {
                    Ok(pulled) => {
                        let summary_str = serde_json::to_string_pretty(&pulled.summary)
                            .unwrap_or_else(|_| "{}".to_string());
                        view.mcp_sync_last_report = Some(summary_str);
                        if !pulled.listings.is_empty() {
                            view.record_undo_coalesced("pull_store_listings");
                            let mut merged_count = 0usize;
                            for (loc, remote) in pulled.listings {
                                if !view.project.locales.iter().any(|l| l.code == loc) {
                                    let name = find_store_locale(&loc)
                                        .map(|l| l.english_name.to_string())
                                        .unwrap_or_else(|| loc.clone());
                                    view.project.locales.push(LocaleEntry {
                                        code: loc.clone(),
                                        name,
                                    });
                                }
                                let entry = view.project.store_listings.entry(loc).or_default();
                                if !remote.play_title.is_empty() {
                                    entry.play_title = remote.play_title;
                                }
                                if !remote.play_short_description.is_empty() {
                                    entry.play_short_description = remote.play_short_description;
                                }
                                if !remote.play_full_description.is_empty() {
                                    entry.play_full_description = remote.play_full_description;
                                }
                                if !remote.app_store_name.is_empty() {
                                    entry.app_store_name = remote.app_store_name;
                                }
                                if !remote.app_store_subtitle.is_empty() {
                                    entry.app_store_subtitle = remote.app_store_subtitle;
                                }
                                if !remote.app_store_keywords.is_empty() {
                                    entry.app_store_keywords = remote.app_store_keywords;
                                }
                                if !remote.app_store_promotional_text.is_empty() {
                                    entry.app_store_promotional_text =
                                        remote.app_store_promotional_text;
                                }
                                if !remote.app_store_description.is_empty() {
                                    entry.app_store_description = remote.app_store_description;
                                }
                                if !remote.app_store_whats_new.is_empty() {
                                    entry.app_store_whats_new = remote.app_store_whats_new;
                                }
                                merged_count += 1;
                            }
                            view.mark_dirty(cx);
                            let _ = win_handle.update(cx, |_, window, cx| {
                                view.sync_mcp_listing_inputs(window, cx);
                            });
                            let msg = format!(
                                "{} {merged_count} {}",
                                pick(view.ui_lang, "Pulled & merged", "Đã kéo & gộp"),
                                pick(
                                    view.ui_lang,
                                    "locale(s) from store(s).",
                                    "ngôn ngữ từ Store."
                                )
                            );
                            view.append_mcp_ad_hoc_log(
                                McpLogLevel::Success,
                                "pull_listings",
                                Some("gplay_list_listings"),
                                msg.clone(),
                            );
                            view.mcp_status_message = Some(msg);
                        }
                        if let Some(errs) = pulled.summary.get("errors").and_then(|v| v.as_array())
                            && !errs.is_empty()
                        {
                            let msg = errs
                                .iter()
                                .filter_map(|v| v.as_str())
                                .collect::<Vec<_>>()
                                .join(" | ");
                            view.append_mcp_ad_hoc_log(
                                McpLogLevel::Error,
                                "pull_listings",
                                None,
                                msg.clone(),
                            );
                            view.mcp_error = Some(msg);
                        } else {
                            view.mcp_error = None;
                        }
                    }
                    Err(err) => {
                        let msg = err.to_string();
                        view.append_mcp_ad_hoc_log(
                            McpLogLevel::Error,
                            "pull_listings",
                            None,
                            msg.clone(),
                        );
                        view.mcp_error = Some(msg);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn run_mcp_store_publish(
        &mut self,
        dry_run: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.mcp_sync_busy {
            return;
        }
        let cfg = self.effective_store_config_for_sync(cx);
        let project = self.project.clone();
        let assets_base_dir = self.project_dir();
        let project_label = self
            .project_path
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| format!("{} (unsaved)", self.project.app_name));
        let pkg = cfg
            .google_play
            .default_package_name
            .clone()
            .or_else(|| opt_non_empty(self.project.bundle_id.clone()));
        let app_id = cfg.app_store.default_app_id.clone();
        let version_id = opt_non_empty(self.mcp_sync_version_id_input.read(cx).value().to_string());
        let locales = if self.mcp_sync_all_locales {
            None
        } else {
            Some(vec![self.project.active_locale.clone()])
        };
        let want_play = matches!(
            self.mcp_sync_platform,
            McpSyncPlatform::Both | McpSyncPlatform::GooglePlay
        );
        let want_asc = matches!(
            self.mcp_sync_platform,
            McpSyncPlatform::Both | McpSyncPlatform::AppStore
        );
        let opts = SyncBothStoresOptions {
            platforms: vec![sync_platform_code(self.mcp_sync_platform).to_string()],
            locales,
            package_name: pkg,
            app_id,
            app_info_id: None,
            version_id,
            targets: None,
            include_metadata: self.mcp_sync_include_metadata,
            include_screenshots: self.mcp_sync_include_screenshots,
            include_feature_graphic: self.mcp_sync_include_feature_graphic,
            include_icon: self.mcp_sync_include_icon,
            replace_existing: self.mcp_sync_replace_existing,
            commit_google_play: self.mcp_sync_commit_play,
            dry_run,
            skip_validation: false,
        };
        let needs_export = opts.include_screenshots
            || (want_play && (opts.include_feature_graphic || opts.include_icon));

        self.mcp_process_run_seq += 1;
        let run_id = self.mcp_process_run_seq;
        self.mcp_process_cancel.store(false, Ordering::SeqCst);

        let tracker = McpProcessTracker::new_publish_run(
            run_id,
            dry_run,
            project.app_name.clone(),
            project.app_version.clone(),
            cfg.credential_scope.clone(),
            want_play,
            want_asc,
            needs_export,
        );
        let initial_snap = tracker.snapshot();
        if let Ok(mut slot) = self.mcp_process_shared.lock() {
            *slot = tracker;
        }
        self.mcp_process = initial_snap;
        self.mcp_sync_busy = true;
        self.mcp_sync_busy_label = if dry_run {
            pick(
                self.ui_lang,
                "Running MCP dry-run publish pipeline…",
                "Đang chạy tiến trình MCP dry-run…",
            )
            .to_string()
        } else {
            pick(
                self.ui_lang,
                "Publishing metadata & assets via MCP…",
                "Đang publish nội dung & hình ảnh qua MCP…",
            )
            .to_string()
        };
        self.mcp_error = None;
        self.mcp_status_message = None;
        cx.notify();

        let tracker_poll = self.mcp_process_shared.clone();
        let tracker_bg = self.mcp_process_shared.clone();
        let cancel_bg = self.mcp_process_cancel.clone();
        let bg_exec = cx.background_executor().clone();
        let win_handle = window.window_handle();

        // Real-time 80ms polling loop synced with background MCP publish pipeline
        cx.spawn(async move |this, cx| {
            loop {
                bg_exec.timer(Duration::from_millis(80)).await;
                let snap = tracker_poll.lock().ok().map(|g| g.snapshot());
                let keep_going = this
                    .update(cx, |view, cx| {
                        if let Some(s) = snap {
                            view.mcp_process = s;
                            cx.notify();
                        }
                        view.mcp_sync_busy
                    })
                    .unwrap_or(false);
                if !keep_going {
                    break;
                }
            }
        })
        .detach();

        let task = cx.background_executor().spawn(async move {
            shipapp_mcp::run_mcp_publish_pipeline_blocking(
                cfg,
                project,
                assets_base_dir,
                project_label,
                &opts,
                tracker_bg,
                cancel_bg,
            )
        });
        cx.spawn(async move |this, cx| {
            let res = task.await;
            let _ = this.update(cx, |view, cx| {
                view.mcp_sync_busy = false;
                view.mcp_sync_busy_label.clear();
                if let Ok(g) = view.mcp_process_shared.lock() {
                    view.mcp_process = g.snapshot();
                }
                let lang = view.ui_lang;
                match res {
                    Ok(val) => {
                        let cancelled = val.get("cancelled").and_then(|v| v.as_bool()) == Some(true);
                        let ok = val.get("all_succeeded").and_then(|v| v.as_bool()) == Some(true);
                        let report =
                            serde_json::to_string_pretty(&val).unwrap_or_else(|_| "{}".to_string());
                        view.mcp_sync_last_report = Some(report);
                        if cancelled {
                            view.mcp_status_message = Some(
                                pick(
                                    lang,
                                    "MCP publish pipeline cancelled cleanly.",
                                    "Đã hủy tiến trình publish MCP an toàn.",
                                )
                                .to_string(),
                            );
                        } else if ok {
                            view.mcp_error = None;
                            let msg = if dry_run {
                                pick(
                                    lang,
                                    "Dry-run preview ready! Review journey & report before live publish.",
                                    "Xem trước dry-run hoàn tất! Kiểm tra hành trình & báo cáo trước khi publish live.",
                                )
                            } else {
                                pick(
                                    lang,
                                    "Live publish via MCP completed! Review the journey & store report.",
                                    "Publish live qua MCP hoàn tất! Xem hành trình & báo cáo chi tiết bên phải.",
                                )
                            }
                            .to_string();
                            view.mcp_status_message = Some(msg.clone());
                            let _ = win_handle.update(cx, |_, window, cx| {
                                window.push_notification(Notification::success(msg), cx);
                            });
                        } else {
                            let msg = pick(
                                lang,
                                "One or more store targets reported an error. Check the MCP journey log & report.",
                                "Có lỗi trên ít nhất một Store. Xem chi tiết trong log hành trình MCP và báo cáo JSON.",
                            )
                            .to_string();
                            view.mcp_error = Some(msg.clone());
                            let _ = win_handle.update(cx, |_, window, cx| {
                                window.push_notification(error_notification(msg, lang), cx);
                            });
                        }
                    }
                    Err(err) => {
                        let msg = err.to_string();
                        view.mcp_error = Some(msg.clone());
                        let _ = win_handle.update(cx, |_, window, cx| {
                            window.push_notification(error_notification(msg, lang), cx);
                        });
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }
}

// ---------------------------------------------------------------------------
// Main Render Entry for Export & Validate → Publish via MCP
// ---------------------------------------------------------------------------
pub fn render_publish_mcp_view(
    view: &ShipAppView,
    cx: &mut Context<ShipAppView>,
) -> impl IntoElement {
    let t = cx.theme();
    let dark = view.dark_mode;
    let lang = view.ui_lang;
    let border_col = t.border;
    let muted_fg = t.muted_foreground;
    let fg_col = t.foreground;
    let sec_bg = t.secondary;
    let active_loc = view.project.active_locale.clone();
    let busy = view.mcp_sync_busy;

    let gp_ok = view.mcp_auth_snapshot["google_play"]["key_valid"] == true;
    let apple_ok = view.mcp_auth_snapshot["app_store_connect"]["key_valid"] == true;
    let vault_locked = view.is_active_vault_locked();
    let scope_code = view.mcp_auth_snapshot["vault"]["scope"]
        .as_str()
        .unwrap_or("none");
    let scope_label = match scope_code {
        "project_vault" => pick(lang, "Project Encrypted Key", "Khóa riêng dự án · AES-256"),
        "project_plain" => pick(lang, "Project Key Paths", "Đường dẫn khóa dự án"),
        "global_vault" => pick(lang, "Global Encrypted Key", "Khóa Global · AES-256"),
        "global_plain" => pick(lang, "Global Key Paths", "Đường dẫn khóa Global"),
        "env" => "Environment Variables",
        _ => pick(lang, "No Key Configured", "Chưa cấu hình khóa"),
    };

    let want_play = matches!(
        view.mcp_sync_platform,
        McpSyncPlatform::Both | McpSyncPlatform::GooglePlay
    );
    let want_asc = matches!(
        view.mcp_sync_platform,
        McpSyncPlatform::Both | McpSyncPlatform::AppStore
    );

    let pkg_display = view
        .active_project_vault_key()
        .and_then(|_| {
            view.mcp_project_profile
                .google_play_default_package_name
                .as_deref()
                .filter(|s| !s.trim().is_empty())
        })
        .or_else(|| {
            view.mcp_profile
                .google_play_default_package_name
                .as_deref()
                .filter(|s| !s.trim().is_empty())
        })
        .or_else(|| {
            (!view.project.bundle_id.trim().is_empty()).then_some(view.project.bundle_id.as_str())
        })
        .unwrap_or("(unset)")
        .to_string();
    let app_id_display = view
        .mcp_project_profile
        .apple_default_app_id
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| {
            view.mcp_profile
                .apple_default_app_id
                .as_deref()
                .filter(|s| !s.trim().is_empty())
        })
        .unwrap_or("(unset)")
        .to_string();

    // Live character counters for Store Listing Editor
    let play_title_len = view.mcp_play_title_input.read(cx).value().chars().count();
    let play_short_len = view
        .mcp_play_short_desc_input
        .read(cx)
        .value()
        .chars()
        .count();
    let play_full_len = view
        .mcp_play_full_desc_input
        .read(cx)
        .value()
        .chars()
        .count();
    let asc_name_len = view.mcp_apple_name_input.read(cx).value().chars().count();
    let asc_sub_len = view
        .mcp_apple_subtitle_input
        .read(cx)
        .value()
        .chars()
        .count();
    let asc_kw_len = view
        .mcp_apple_keywords_input
        .read(cx)
        .value()
        .chars()
        .count();
    let asc_promo_len = view.mcp_apple_promo_input.read(cx).value().chars().count();
    let asc_desc_len = view.mcp_apple_desc_input.read(cx).value().chars().count();
    let asc_wn_len = view
        .mcp_apple_whats_new_input
        .read(cx)
        .value()
        .chars()
        .count();

    let locales_snapshot: Vec<(String, String)> = view
        .project
        .locales
        .iter()
        .map(|l| (l.code.clone(), l.name.clone()))
        .collect();
    let locale_count = locales_snapshot.len();
    let locale_chips = locales_snapshot
        .into_iter()
        .map(|(code, name)| {
            let active = code == active_loc;
            let label = format!("{code} · {name}");
            let code_click = code.clone();
            pill_chip(format!("pub-loc-{code}"), label, active, dark, cx).on_click(cx.listener(
                move |this, _, window, cx| {
                    this.switch_locale(code_click.clone(), window, cx);
                },
            ))
        })
        .collect::<Vec<_>>();

    let versions_snapshot = view.mcp_apple_versions.clone();
    let typed_vid = view.mcp_sync_version_id_input.read(cx).value().to_string();
    let version_chips = versions_snapshot
        .into_iter()
        .map(|v| {
            let active = typed_vid.trim() == v.id;
            let tag = if v.editable {
                format!("{} · {} ★", v.version_string, v.state)
            } else {
                format!("{} · {}", v.version_string, v.state)
            };
            let vid = v.id.clone();
            pill_chip(format!("pub-asc-ver-{}", v.id), tag, active, dark, cx).on_click(
                cx.listener(move |this, _, window, cx| {
                    let v_clone = vid.clone();
                    this.mcp_sync_version_id_input
                        .update(cx, |s, cx| s.set_value(v_clone, window, cx));
                    cx.notify();
                }),
            )
        })
        .collect::<Vec<_>>();

    let snap = &view.mcp_process;
    let (state_lbl, state_bg, state_fg) = run_state_style(snap.state, lang);
    let plain_log_copy = format_plain_log(snap);
    let has_process_data = snap.state != McpRunState::Idle || !snap.logs.is_empty();
    let elapsed_txt = format!("{:.2}s", snap.elapsed_ms as f64 / 1000.0);
    let prog_pct = snap.overall_pct.clamp(0.0, 100.0);

    let report_text = snap
        .final_report
        .as_ref()
        .and_then(|v| serde_json::to_string_pretty(v).ok())
        .or_else(|| view.mcp_sync_last_report.clone());
    let report_copy = report_text.clone();

    let show_listings = view.mcp_publish_show_listings;
    let slide_count = view.project.slides.len();

    // Pre-build Journey step rows
    let step_rows = snap
        .steps
        .iter()
        .enumerate()
        .map(|(idx, step)| {
            let (icon_path, s_bg, s_fg) = step_status_visual(step.status);
            let title = if lang == UiLang::Vi {
                step.title_vi.clone()
            } else {
                step.title_en.clone()
            };
            let is_running = step.status == McpStepStatus::Running;
            let dur_txt = step.elapsed_ms.map(|ms| format!("{ms} ms"));
            let prog_badge = (step.progress_total > 0)
                .then(|| format!("{}/{}", step.progress_done, step.progress_total));
            let err_copy = (step.status == McpStepStatus::Failed && !step.detail.is_empty())
                .then(|| step.detail.clone());

            div()
                .p_2()
                .rounded_lg()
                .border_1()
                .border_color(if is_running {
                    rgb(0x7c3aed).into()
                } else {
                    border_col
                })
                .bg(s_bg)
                .flex()
                .items_start()
                .gap_2()
                .child(ui_icon(icon_path, 14.0, s_fg))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap_0p5()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap_1p5()
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_1p5()
                                        .min_w_0()
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(fg_col)
                                                .truncate()
                                                .child(format!("{}. {title}", idx + 1)),
                                        )
                                        .when_some(step.mcp_tool.clone(), |r, tool| {
                                            r.child(badge_tag(
                                                tool,
                                                rgba(0x3b82f620).into(),
                                                rgb(0x93c5fd).into(),
                                            ))
                                        }),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_1()
                                        .flex_shrink_0()
                                        .when_some(prog_badge, |r, pb| {
                                            r.child(badge_tag(
                                                pb,
                                                accent_violet_soft(dark),
                                                accent_violet_text(dark),
                                            ))
                                        })
                                        .when_some(dur_txt, |r, dt| {
                                            r.child(
                                                div()
                                                    .text_size(px(10.0))
                                                    .text_color(muted_fg)
                                                    .child(dt),
                                            )
                                        }),
                                ),
                        )
                        .when(!step.detail.is_empty(), |c| {
                            c.child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(if step.status == McpStepStatus::Failed {
                                        rgb(0xfca5a5).into()
                                    } else {
                                        muted_fg
                                    })
                                    .child(step.detail.clone()),
                            )
                        }),
                )
                .when_some(err_copy, |r, payload| {
                    r.child(compact_copy_error_btn(
                        format!("mcp-step-err-copy-{idx}"),
                        payload,
                        lang,
                    ))
                })
        })
        .collect::<Vec<_>>();

    // Pre-build filtered log rows
    let log_filter = view.mcp_log_filter;
    let filtered_logs = snap
        .logs
        .iter()
        .filter(|entry| match log_filter {
            McpLogFilter::All => true,
            McpLogFilter::StepsAndRpc => matches!(
                entry.level,
                McpLogLevel::Step | McpLogLevel::Rpc | McpLogLevel::Success
            ),
            McpLogFilter::ErrorsAndWarnings => {
                matches!(entry.level, McpLogLevel::Warn | McpLogLevel::Error)
            }
        })
        .collect::<Vec<_>>();
    let log_count = snap.logs.len();
    let warn_err_count = snap
        .logs
        .iter()
        .filter(|e| matches!(e.level, McpLogLevel::Warn | McpLogLevel::Error))
        .count();

    let log_rows = filtered_logs
        .into_iter()
        .map(|entry| {
            let (lvl_bg, lvl_fg) = log_level_colors(entry.level);
            let err_payload = (entry.level == McpLogLevel::Error).then(|| {
                format!(
                    "[{}] {} ({}) {}",
                    entry.timestamp_label,
                    entry.level.tag(),
                    entry.stage,
                    entry.message
                )
            });
            div()
                .flex()
                .items_start()
                .gap_1p5()
                .py(px(2.0))
                .child(
                    div()
                        .text_size(px(10.0))
                        .text_color(muted_fg)
                        .flex_shrink_0()
                        .child(entry.timestamp_label.clone()),
                )
                .child(badge_tag(entry.level.tag(), lvl_bg, lvl_fg))
                .when_some(entry.mcp_tool.clone(), |r, tool| {
                    r.child(
                        div()
                            .text_size(px(10.0))
                            .text_color(rgb(0x93c5fd))
                            .flex_shrink_0()
                            .child(format!("[{tool}]")),
                    )
                })
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_size(px(10.5))
                        .text_color(if entry.level == McpLogLevel::Error {
                            rgb(0xfca5a5).into()
                        } else {
                            fg_col
                        })
                        .child(entry.message.clone()),
                )
                .when_some(err_payload, |r, payload| {
                    r.child(compact_copy_error_btn(
                        format!("mcp-log-err-copy-{}", entry.seq),
                        payload,
                        lang,
                    ))
                })
        })
        .collect::<Vec<_>>();

    // ------------------------------------------------------------------
    // Left Column: Key Readiness, Publish Controls & Store Listing Editor
    // ------------------------------------------------------------------
    let left_col = div()
        .id("publish-left-scroll")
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
                // Card 1: Active Project, Version & Key Readiness (+ quick unlock if locked)
                .child(
                    section_card(cx)
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .flex_wrap()
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_2()
                                        .flex_wrap()
                                        .child(ui_icon(
                                            if vault_locked {
                                                "icons/lock.svg"
                                            } else {
                                                "icons/key-round.svg"
                                            },
                                            14.0,
                                            if vault_locked {
                                                rgb(0xfbbf24).into()
                                            } else {
                                                rgb(0x34d399).into()
                                            },
                                        ))
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(fg_col)
                                                .child(format!(
                                                    "{} v{} (b{})",
                                                    view.project.app_name,
                                                    view.project.app_version,
                                                    view.project.build_number
                                                )),
                                        )
                                        .child(badge_tag(
                                            scope_label,
                                            if vault_locked {
                                                rgba(0xf59e0b26).into()
                                            } else if scope_code == "project_vault" {
                                                rgba(0x10b98126).into()
                                            } else {
                                                rgba(0x3b82f624).into()
                                            },
                                            if vault_locked {
                                                rgb(0xfbbf24).into()
                                            } else if scope_code == "project_vault" {
                                                rgb(0x34d399).into()
                                            } else {
                                                rgb(0x60a5fa).into()
                                            },
                                        ))
                                        .child(badge_tag(
                                            if gp_ok { "PLAY OK" } else { "PLAY --" },
                                            if gp_ok {
                                                rgba(0x10b98126).into()
                                            } else {
                                                rgba(0x64748b28).into()
                                            },
                                            if gp_ok {
                                                rgb(0x34d399).into()
                                            } else {
                                                muted_fg
                                            },
                                        ))
                                        .child(badge_tag(
                                            if apple_ok { "APPLE OK" } else { "APPLE --" },
                                            if apple_ok {
                                                rgba(0x10b98126).into()
                                            } else {
                                                rgba(0x64748b28).into()
                                            },
                                            if apple_ok {
                                                rgb(0x34d399).into()
                                            } else {
                                                muted_fg
                                            },
                                        )),
                                )
                                .child(
                                    Button::new("btn-pub-goto-mcp")
                                        .outline()
                                        .xsmall()
                                        .label(pick(lang, "Configure MCP Keys…", "Cấu hình khóa MCP…"))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.active_tab = ActiveTab::McpConfig;
                                            this.refresh_mcp_auth_status(cx);
                                            cx.notify();
                                        })),
                                ),
                        )
                        .when(vault_locked, |c| {
                            c.child(
                                div()
                                    .pt_1()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .flex_1()
                                            .child(
                                                Input::new(&view.mcp_quick_unlock_input)
                                                    .small()
                                                    .mask_toggle(),
                                            ),
                                    )
                                    .child(
                                        Button::new("btn-pub-quick-unlock")
                                            .primary()
                                            .small()
                                            .label(pick(lang, "Unlock Vault", "Mở khóa ngay"))
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                let pass = this
                                                    .mcp_quick_unlock_input
                                                    .read(cx)
                                                    .value()
                                                    .to_string();
                                                this.unlock_active_vault_with_passphrase(
                                                    pass, window, cx,
                                                );
                                            })),
                                    ),
                            )
                        }),
                )
                // Error & Status Banners
                .when_some(view.mcp_error.clone(), |d, err| {
                    let dismiss = div()
                        .id("pub-dismiss-err")
                        .cursor_pointer()
                        .child(ui_icon("icons/x.svg", 13.0, muted_fg))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.mcp_error = None;
                            cx.notify();
                        }))
                        .into_any_element();
                    d.child(error_banner("pub-err", err, lang, Some(dismiss)))
                })
                .when_some(view.mcp_status_message.clone(), |d, msg| {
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
                                    .child(ui_icon(
                                        "icons/circle-check.svg",
                                        14.0,
                                        rgb(0x34d399).into(),
                                    ))
                                    .child(div().text_xs().text_color(rgb(0x6ee7b7)).child(msg)),
                            )
                            .child(
                                div()
                                    .id("pub-dismiss-ok")
                                    .cursor_pointer()
                                    .child(ui_icon("icons/x.svg", 13.0, muted_fg))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.mcp_status_message = None;
                                        cx.notify();
                                    })),
                            ),
                    )
                })
                // Card 2: MCP Publish Controls
                .child(
                    section_card(cx)
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .flex_wrap()
                                .child(section_header(
                                    "icons/plug.svg",
                                    pick(
                                        lang,
                                        "Publish to Stores via MCP",
                                        "Xuất bản lên Store bằng MCP",
                                    ),
                                    cx,
                                ))
                                .child(badge_tag(
                                    "JSON-RPC 2.0 · shipapp-mcp",
                                    accent_violet_soft(dark),
                                    accent_violet_text(dark),
                                )),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .gap_2()
                                .text_size(px(11.0))
                                .text_color(muted_fg)
                                .child(format!("Google Play: {pkg_display}"))
                                .child("•")
                                .child(format!("App Store App ID: {app_id_display}"))
                                .child("•")
                                .child(format!(
                                    "{slide_count} {} / {locale_count} {}",
                                    pick(lang, "slides", "slide"),
                                    pick(lang, "locales", "ngôn ngữ")
                                )),
                        )
                        // Platform & Locale Scope
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap_2()
                                .child(
                                    div()
                                        .flex()
                                        .flex_wrap()
                                        .gap_1p5()
                                        .child(
                                            pill_chip(
                                                "pub-plat-both",
                                                pick(lang, "Both Stores", "Cả 2 Store"),
                                                view.mcp_sync_platform == McpSyncPlatform::Both,
                                                dark,
                                                cx,
                                            )
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.mcp_sync_platform = McpSyncPlatform::Both;
                                                cx.notify();
                                            })),
                                        )
                                        .child(
                                            pill_chip(
                                                "pub-plat-play",
                                                "Google Play",
                                                view.mcp_sync_platform
                                                    == McpSyncPlatform::GooglePlay,
                                                dark,
                                                cx,
                                            )
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.mcp_sync_platform =
                                                    McpSyncPlatform::GooglePlay;
                                                cx.notify();
                                            })),
                                        )
                                        .child(
                                            pill_chip(
                                                "pub-plat-apple",
                                                "Apple App Store",
                                                view.mcp_sync_platform == McpSyncPlatform::AppStore,
                                                dark,
                                                cx,
                                            )
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.mcp_sync_platform = McpSyncPlatform::AppStore;
                                                cx.notify();
                                            })),
                                        ),
                                )
                                .child(div().w(px(1.0)).h(px(16.0)).bg(border_col))
                                .child(
                                    div()
                                        .flex()
                                        .gap_1p5()
                                        .child(
                                            pill_chip(
                                                "pub-scope-all",
                                                format!(
                                                    "{} ({locale_count})",
                                                    pick(lang, "All Locales", "Tất cả ngôn ngữ")
                                                ),
                                                view.mcp_sync_all_locales,
                                                dark,
                                                cx,
                                            )
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.mcp_sync_all_locales = true;
                                                cx.notify();
                                            })),
                                        )
                                        .child(
                                            pill_chip(
                                                "pub-scope-active",
                                                format!(
                                                    "{} ({active_loc})",
                                                    pick(lang, "Active Only", "Chỉ")
                                                ),
                                                !view.mcp_sync_all_locales,
                                                dark,
                                                cx,
                                            )
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.mcp_sync_all_locales = false;
                                                cx.notify();
                                            })),
                                        ),
                                ),
                        )
                        // Content toggles
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .gap_1p5()
                                .child(
                                    pill_chip(
                                        "pub-tog-meta",
                                        pick(lang, "Metadata & Copy", "Tiêu đề & Mô tả"),
                                        view.mcp_sync_include_metadata,
                                        dark,
                                        cx,
                                    )
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.mcp_sync_include_metadata =
                                            !this.mcp_sync_include_metadata;
                                        cx.notify();
                                    })),
                                )
                                .child(
                                    pill_chip(
                                        "pub-tog-shots",
                                        pick(lang, "Screenshots", "Ảnh chụp màn hình"),
                                        view.mcp_sync_include_screenshots,
                                        dark,
                                        cx,
                                    )
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.mcp_sync_include_screenshots =
                                            !this.mcp_sync_include_screenshots;
                                        cx.notify();
                                    })),
                                )
                                .when(want_play, |r| {
                                    r.child(
                                        pill_chip(
                                            "pub-tog-fg",
                                            "Feature Graphic (Play)",
                                            view.mcp_sync_include_feature_graphic,
                                            dark,
                                            cx,
                                        )
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.mcp_sync_include_feature_graphic =
                                                !this.mcp_sync_include_feature_graphic;
                                            cx.notify();
                                        })),
                                    )
                                    .child(
                                        pill_chip(
                                            "pub-tog-icon",
                                            "App Icon (Play)",
                                            view.mcp_sync_include_icon,
                                            dark,
                                            cx,
                                        )
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.mcp_sync_include_icon =
                                                !this.mcp_sync_include_icon;
                                            cx.notify();
                                        })),
                                    )
                                })
                                .child(
                                    pill_chip(
                                        "pub-tog-replace",
                                        pick(lang, "Replace Existing Images", "Thay thế ảnh cũ"),
                                        view.mcp_sync_replace_existing,
                                        dark,
                                        cx,
                                    )
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.mcp_sync_replace_existing =
                                            !this.mcp_sync_replace_existing;
                                        cx.notify();
                                    })),
                                )
                                .when(want_play, |r| {
                                    r.child(
                                        pill_chip(
                                            "pub-tog-commit",
                                            "Commit Google Play Edit",
                                            view.mcp_sync_commit_play,
                                            dark,
                                            cx,
                                        )
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.mcp_sync_commit_play = !this.mcp_sync_commit_play;
                                            cx.notify();
                                        })),
                                    )
                                }),
                        )
                        // Apple Version ID override
                        .when(want_asc, |c| {
                            c.child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_1p5()
                                    .child(
                                        div()
                                            .flex()
                                            .items_end()
                                            .gap_2()
                                            .child(
                                                div()
                                                    .flex_1()
                                                    .flex()
                                                    .flex_col()
                                                    .gap_1()
                                                    .child(field_label(
                                                        pick(
                                                            lang,
                                                            "Apple Version ID (optional — auto-resolves editable version)",
                                                            "Apple Version ID (tùy chọn — tự tìm bản editable nếu bỏ trống)",
                                                        ),
                                                        cx,
                                                    ))
                                                    .child(
                                                        Input::new(&view.mcp_sync_version_id_input)
                                                            .small(),
                                                    ),
                                            )
                                            .child(
                                                Button::new("btn-pub-fetch-versions")
                                                    .outline()
                                                    .small()
                                                    .disabled(busy)
                                                    .label(pick(
                                                        lang,
                                                        "Fetch Versions",
                                                        "Lấy phiên bản",
                                                    ))
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.fetch_mcp_apple_versions(cx);
                                                    })),
                                            ),
                                    )
                                    .when(!version_chips.is_empty(), |r| {
                                        r.child(
                                            div()
                                                .flex()
                                                .flex_wrap()
                                                .gap_1p5()
                                                .children(version_chips),
                                        )
                                    }),
                            )
                        })
                        // Actions row
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap_2()
                                .pt_1()
                                .child(
                                    Button::new("btn-pub-dry-run")
                                        .outline()
                                        .small()
                                        .disabled(busy)
                                        .label(pick(
                                            lang,
                                            "Dry-Run Preview (MCP)",
                                            "Xem trước Dry-Run (MCP)",
                                        ))
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.run_mcp_store_publish(true, window, cx);
                                        })),
                                )
                                .child(
                                    Button::new("btn-pub-live")
                                        .primary()
                                        .small()
                                        .disabled(busy)
                                        .label(pick(
                                            lang,
                                            "Publish Live via MCP",
                                            "Publish Live bằng MCP",
                                        ))
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.run_mcp_store_publish(false, window, cx);
                                        })),
                                )
                                .when(busy, |r| {
                                    r.child(
                                        Button::new("btn-pub-cancel")
                                            .outline()
                                            .small()
                                            .label(pick(lang, "Cancel Process", "Hủy tiến trình"))
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.cancel_mcp_publish_process(cx);
                                            })),
                                    )
                                }),
                        )
                        .child(
                            div()
                                .text_size(px(10.5))
                                .text_color(muted_fg)
                                .child(pick(
                                    lang,
                                    "Safe defaults: Google Play edits stay uncommitted unless toggled on. Apple updates only the editable version (never auto-submits for review). Real JSON-RPC 2.0 handshake & live upload steps stream to the panel on the right.",
                                    "Mặc định an toàn: chỉnh sửa Google Play giữ chưa commit trừ khi bật công tắc. Apple chỉ cập nhật bản editable (không tự gửi review). Quá trình handshake JSON-RPC 2.0 và từng bước upload hiển thị trực tiếp bên phải.",
                                )),
                        ),
                )
                // Card 3: Collapsible Localized Store Listing Editor
                .child(
                    section_card(cx)
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .flex_wrap()
                                .child(section_header(
                                    "icons/globe.svg",
                                    pick(
                                        lang,
                                        "Localized Store Listing Editor",
                                        "Biên tập nội dung cửa hàng theo ngôn ngữ",
                                    ),
                                    cx,
                                ))
                                .child(
                                    div()
                                        .flex()
                                        .flex_wrap()
                                        .gap_1p5()
                                        .child(
                                            Button::new("btn-pub-mirror-p2a")
                                                .outline()
                                                .xsmall()
                                                .label("Play → Apple")
                                                .on_click(cx.listener(|this, _, window, cx| {
                                                    this.mirror_play_to_apple_listing(window, cx);
                                                })),
                                        )
                                        .child(
                                            Button::new("btn-pub-mirror-a2p")
                                                .outline()
                                                .xsmall()
                                                .label("Apple → Play")
                                                .on_click(cx.listener(|this, _, window, cx| {
                                                    this.mirror_apple_to_play_listing(window, cx);
                                                })),
                                        )
                                        .child(
                                            Button::new("btn-pub-pull-listings")
                                                .outline()
                                                .xsmall()
                                                .disabled(busy)
                                                .label(pick(
                                                    lang,
                                                    "Pull from Store(s)",
                                                    "Kéo từ Store",
                                                ))
                                                .on_click(cx.listener(|this, _, window, cx| {
                                                    this.pull_mcp_store_listings(window, cx);
                                                })),
                                        )
                                        .child(
                                            Button::new("btn-pub-toggle-listings")
                                                .outline()
                                                .xsmall()
                                                .label(if show_listings {
                                                    pick(lang, "Hide", "Thu gọn")
                                                } else {
                                                    pick(lang, "Expand", "Mở rộng")
                                                })
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.mcp_publish_show_listings =
                                                        !this.mcp_publish_show_listings;
                                                    cx.notify();
                                                })),
                                        ),
                                ),
                        )
                        .when(show_listings, |c| {
                            c.child(div().flex().flex_wrap().gap_1p5().children(locale_chips))
                                .child(
                                    div()
                                        .flex()
                                        .gap_3()
                                        .pt_1()
                                        // Google Play listing form
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .p_3()
                                                .rounded_lg()
                                                .border_1()
                                                .border_color(border_col)
                                                .bg(sec_bg.opacity(0.22))
                                                .flex()
                                                .flex_col()
                                                .gap_2()
                                                .child(
                                                    div()
                                                        .flex()
                                                        .items_center()
                                                        .justify_between()
                                                        .child(
                                                            div()
                                                                .text_xs()
                                                                .font_weight(FontWeight::SEMIBOLD)
                                                                .text_color(fg_col)
                                                                .child("Google Play Store"),
                                                        )
                                                        .child(badge_tag(
                                                            if gp_ok { "READY" } else { "NO KEY" },
                                                            if gp_ok {
                                                                rgba(0x10b98126).into()
                                                            } else {
                                                                rgba(0x64748b28).into()
                                                            },
                                                            if gp_ok {
                                                                rgb(0x34d399).into()
                                                            } else {
                                                                muted_fg
                                                            },
                                                        )),
                                                )
                                                .child(counter_field_label(
                                                    pick(lang, "App Title", "Tiêu đề ứng dụng"),
                                                    play_title_len,
                                                    30,
                                                    cx,
                                                ))
                                                .child(
                                                    Input::new(&view.mcp_play_title_input).small(),
                                                )
                                                .child(counter_field_label(
                                                    pick(lang, "Short Description", "Mô tả ngắn"),
                                                    play_short_len,
                                                    80,
                                                    cx,
                                                ))
                                                .child(
                                                    Input::new(&view.mcp_play_short_desc_input)
                                                        .small(),
                                                )
                                                .child(counter_field_label(
                                                    pick(
                                                        lang,
                                                        "Full Description & Features",
                                                        "Mô tả đầy đủ & Tính năng",
                                                    ),
                                                    play_full_len,
                                                    4000,
                                                    cx,
                                                ))
                                                .child(
                                                    Textarea::new(&view.mcp_play_full_desc_input)
                                                        .small()
                                                        .h(px(120.0)),
                                                ),
                                        )
                                        // Apple App Store listing form
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .p_3()
                                                .rounded_lg()
                                                .border_1()
                                                .border_color(border_col)
                                                .bg(sec_bg.opacity(0.22))
                                                .flex()
                                                .flex_col()
                                                .gap_2()
                                                .child(
                                                    div()
                                                        .flex()
                                                        .items_center()
                                                        .justify_between()
                                                        .child(
                                                            div()
                                                                .text_xs()
                                                                .font_weight(FontWeight::SEMIBOLD)
                                                                .text_color(fg_col)
                                                                .child("Apple App Store"),
                                                        )
                                                        .child(badge_tag(
                                                            if apple_ok {
                                                                "READY"
                                                            } else {
                                                                "NO KEY"
                                                            },
                                                            if apple_ok {
                                                                rgba(0x10b98126).into()
                                                            } else {
                                                                rgba(0x64748b28).into()
                                                            },
                                                            if apple_ok {
                                                                rgb(0x34d399).into()
                                                            } else {
                                                                muted_fg
                                                            },
                                                        )),
                                                )
                                                .child(counter_field_label(
                                                    pick(lang, "Name", "Tên ứng dụng"),
                                                    asc_name_len,
                                                    30,
                                                    cx,
                                                ))
                                                .child(
                                                    Input::new(&view.mcp_apple_name_input).small(),
                                                )
                                                .child(counter_field_label(
                                                    pick(lang, "Subtitle", "Phụ đề"),
                                                    asc_sub_len,
                                                    30,
                                                    cx,
                                                ))
                                                .child(
                                                    Input::new(&view.mcp_apple_subtitle_input)
                                                        .small(),
                                                )
                                                .child(counter_field_label(
                                                    pick(
                                                        lang,
                                                        "Keywords (comma-separated)",
                                                        "Từ khóa ASO",
                                                    ),
                                                    asc_kw_len,
                                                    100,
                                                    cx,
                                                ))
                                                .child(
                                                    Input::new(&view.mcp_apple_keywords_input)
                                                        .small(),
                                                )
                                                .child(counter_field_label(
                                                    pick(
                                                        lang,
                                                        "Promotional Text",
                                                        "Văn bản quảng bá",
                                                    ),
                                                    asc_promo_len,
                                                    170,
                                                    cx,
                                                ))
                                                .child(
                                                    Input::new(&view.mcp_apple_promo_input).small(),
                                                )
                                                .child(counter_field_label(
                                                    pick(
                                                        lang,
                                                        "Description & Features",
                                                        "Mô tả & Tính năng",
                                                    ),
                                                    asc_desc_len,
                                                    4000,
                                                    cx,
                                                ))
                                                .child(
                                                    Textarea::new(&view.mcp_apple_desc_input)
                                                        .small()
                                                        .h(px(96.0)),
                                                )
                                                .child(counter_field_label(
                                                    pick(
                                                        lang,
                                                        "What's New / Release Notes",
                                                        "Tính năng mới / Release Notes",
                                                    ),
                                                    asc_wn_len,
                                                    4000,
                                                    cx,
                                                ))
                                                .child(
                                                    Textarea::new(&view.mcp_apple_whats_new_input)
                                                        .small()
                                                        .h(px(72.0)),
                                                ),
                                        ),
                                )
                        }),
                ),
        );

    // ------------------------------------------------------------------
    // Right Column: Live MCP Process, 7-Step Journey & Log Console
    // ------------------------------------------------------------------
    let right_col = div()
        .id("publish-right-scroll")
        .w(px(480.0))
        .h_full()
        .flex_shrink_0()
        .border_l_1()
        .border_color(border_col)
        .p_4()
        .overflow_y_scrollbar()
        .child(
            div()
                .flex()
                .flex_col()
                .gap_3()
                // 1. Live Process Status & Progress Card
                .child(
                    section_card(cx)
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_1p5()
                                        .child(section_header(
                                            "icons/activity.svg",
                                            pick(
                                                lang,
                                                "MCP Process & Journey",
                                                "Tiến trình & Hành trình MCP",
                                            ),
                                            cx,
                                        ))
                                        .child(badge_tag(state_lbl, state_bg, state_fg))
                                        .when(!snap.mode_label.is_empty(), |r| {
                                            r.child(badge_tag(
                                                snap.mode_label.clone(),
                                                accent_violet_soft(dark),
                                                accent_violet_text(dark),
                                            ))
                                        }),
                                )
                                .child(
                                    div()
                                        .text_size(px(11.0))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(muted_fg)
                                        .child(elapsed_txt),
                                ),
                        )
                        .child(Progress::new("mcp-proc-prog").value(prog_pct))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .text_size(px(11.0))
                                .text_color(muted_fg)
                                .child(div().flex_1().min_w_0().truncate().child(
                                    if snap.active_message.is_empty() {
                                        pick(
                                            lang,
                                            "Ready — click Dry-Run Preview or Publish Live to start.",
                                            "Sẵn sàng — nhấn Xem trước Dry-Run hoặc Publish Live để bắt đầu.",
                                        )
                                        .to_string()
                                    } else {
                                        snap.active_message.clone()
                                    },
                                ))
                                .child(format!("{:.0}%", prog_pct)),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .gap_1p5()
                                .child(
                                    Button::new("btn-mcp-copy-log")
                                        .outline()
                                        .xsmall()
                                        .disabled(!has_process_data)
                                        .label(pick(lang, "Copy Log", "Copy Log"))
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            cx.write_to_clipboard(ClipboardItem::new_string(
                                                plain_log_copy.clone(),
                                            ));
                                            let msg = pick(
                                                this.ui_lang,
                                                "Copied MCP process log to clipboard.",
                                                "Đã sao chép nhật ký hành trình MCP.",
                                            );
                                            window.push_notification(
                                                Notification::success(msg),
                                                cx,
                                            );
                                        })),
                                )
                                .when(!busy && has_process_data, |r| {
                                    r.child(
                                        Button::new("btn-mcp-clear-log")
                                            .outline()
                                            .xsmall()
                                            .label(pick(lang, "Clear", "Xóa"))
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.clear_mcp_publish_process(cx);
                                            })),
                                    )
                                })
                                .when(busy, |r| {
                                    r.child(
                                        Button::new("btn-mcp-cancel-side")
                                            .outline()
                                            .xsmall()
                                            .label(pick(lang, "Cancel", "Hủy"))
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.cancel_mcp_publish_process(cx);
                                            })),
                                    )
                                }),
                        ),
                )
                // 2. Step-by-Step Journey Card
                .child(
                    section_card(cx)
                        .child(section_header(
                            "icons/shield-check.svg",
                            pick(
                                lang,
                                "Execution Journey (7 Steps)",
                                "Hành trình xử lý (7 bước)",
                            ),
                            cx,
                        ))
                        .when(step_rows.is_empty(), |c| {
                            c.child(
                                div()
                                    .text_xs()
                                    .text_color(muted_fg)
                                    .child(pick(
                                        lang,
                                        "Each MCP handshake, auth check, Fastlane export, Play edit, and App Store upload step will appear here live.",
                                        "Từng bước handshake MCP, kiểm tra khóa, xuất ảnh Fastlane, cập nhật Play & App Store sẽ hiển thị theo thời gian thực tại đây.",
                                    )),
                            )
                        })
                        .child(div().flex().flex_col().gap_1p5().children(step_rows)),
                )
                // 3. Live Process Log Console
                .child(
                    section_card(cx)
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(section_header(
                                    "icons/terminal.svg",
                                    pick(lang, "Live MCP Log", "Nhật ký MCP (Live Log)"),
                                    cx,
                                ))
                                .child(
                                    div()
                                        .text_size(px(10.0))
                                        .text_color(muted_fg)
                                        .child(format!("{log_count} lines")),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .gap_0p5()
                                .p(px(2.0))
                                .rounded_lg()
                                .border_1()
                                .border_color(border_col)
                                .bg(sec_bg.opacity(0.4))
                                .child(
                                    div().flex_1().child(
                                        seg_item(
                                            "log-flt-all",
                                            None,
                                            format!("{} ({log_count})", pick(lang, "All", "Tất cả")),
                                            log_filter == McpLogFilter::All,
                                            dark,
                                            cx,
                                        )
                                        .w_full()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.mcp_log_filter = McpLogFilter::All;
                                            cx.notify();
                                        })),
                                    ),
                                )
                                .child(
                                    div().flex_1().child(
                                        seg_item(
                                            "log-flt-rpc",
                                            None,
                                            pick(lang, "Steps & RPC", "Bước & RPC"),
                                            log_filter == McpLogFilter::StepsAndRpc,
                                            dark,
                                            cx,
                                        )
                                        .w_full()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.mcp_log_filter = McpLogFilter::StepsAndRpc;
                                            cx.notify();
                                        })),
                                    ),
                                )
                                .child(
                                    div().flex_1().child(
                                        seg_item(
                                            "log-flt-err",
                                            None,
                                            format!(
                                                "{} ({warn_err_count})",
                                                pick(lang, "Warn/Err", "Cảnh báo/Lỗi")
                                            ),
                                            log_filter == McpLogFilter::ErrorsAndWarnings,
                                            dark,
                                            cx,
                                        )
                                        .w_full()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.mcp_log_filter = McpLogFilter::ErrorsAndWarnings;
                                            cx.notify();
                                        })),
                                    ),
                                ),
                        )
                        .child(
                            div()
                                .id("mcp-live-log-scroll")
                                .max_h(px(280.0))
                                .overflow_y_scroll()
                                .p_2p5()
                                .rounded_lg()
                                .border_1()
                                .border_color(border_col)
                                .bg(rgba(0x0b0f19cc))
                                .flex()
                                .flex_col()
                                .gap_1()
                                .when(log_rows.is_empty(), |c| {
                                    c.child(
                                        div()
                                            .text_size(px(10.5))
                                            .text_color(muted_fg)
                                            .child(pick(
                                                lang,
                                                "No log entries matching the selected filter.",
                                                "Chưa có dòng log nào phù hợp bộ lọc.",
                                            )),
                                    )
                                })
                                .children(log_rows),
                        ),
                )
                // 4. Final JSON Report Card
                .when_some(report_text, |c, report| {
                    c.child(
                        section_card(cx)
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(section_header(
                                        "icons/copy.svg",
                                        pick(
                                            lang,
                                            "Publish Plan & Store Report (JSON)",
                                            "Báo cáo Publish & Store (JSON)",
                                        ),
                                        cx,
                                    ))
                                    .when_some(report_copy, |r, txt| {
                                        r.child(
                                            Button::new("btn-pub-copy-report")
                                                .outline()
                                                .xsmall()
                                                .label(pick(lang, "Copy JSON", "Copy báo cáo"))
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.copy_mcp_text(
                                                        "MCP publish report",
                                                        txt.clone(),
                                                        cx,
                                                    );
                                                })),
                                        )
                                    }),
                            )
                            .child(
                                div()
                                    .id("pub-report-scroll")
                                    .max_h(px(240.0))
                                    .overflow_y_scroll()
                                    .p_2p5()
                                    .rounded_lg()
                                    .border_1()
                                    .border_color(border_col)
                                    .bg(sec_bg.opacity(0.35))
                                    .text_size(px(10.5))
                                    .text_color(fg_col)
                                    .child(report),
                            ),
                    )
                }),
        );

    div()
        .size_full()
        .flex()
        .overflow_hidden()
        .child(left_col)
        .child(right_col)
}

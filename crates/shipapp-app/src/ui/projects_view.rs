use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Input, Textarea};
use gpui_kit::component::notification::Notification;
use gpui_kit::component::{ActiveTheme, Sizable, WindowExt};
use gpui_kit::{
    App, Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px, rgb, rgba,
};
use shipapp_core::{
    HexColor, ReleaseStatus, UiLang, load_project, managed_projects_dir, save_project,
    save_workspace,
};

use crate::ui::helpers::{
    accent_violet, accent_violet_soft, accent_violet_text, badge_tag, error_banner,
    error_notification, field_label, pill_chip, section_card, section_header, ui_icon,
};
use crate::ui::{ActiveTab, ShipAppView};

const NEW_PROJECT_LOCALES: &[(&str, &str)] = &[
    ("en-US", "EN"),
    ("vi", "VI"),
    ("ja", "JA"),
    ("ko", "KO"),
    ("zh-Hans", "ZH"),
    ("es-ES", "ES"),
];

fn pick<'a>(lang: UiLang, en: &'a str, vi: &'a str) -> &'a str {
    lang.pick(vi, en)
}

pub fn status_badge_colors(status: ReleaseStatus) -> (gpui_kit::Hsla, gpui_kit::Hsla) {
    match status {
        ReleaseStatus::Draft => (rgba(0x64748b2c).into(), rgb(0x94a3b8).into()),
        ReleaseStatus::InReview => (rgba(0xf59e0b26).into(), rgb(0xfbbf24).into()),
        ReleaseStatus::Released => (rgba(0x10b98126).into(), rgb(0x34d399).into()),
        ReleaseStatus::Archived => (rgba(0x6366f124).into(), rgb(0xa5b4fc).into()),
    }
}

fn opt_trimmed(raw: String) -> Option<String> {
    let t = raw.trim();
    if t.is_empty() {
        None
    } else {
        Some(t.to_string())
    }
}

// ---------------------------------------------------------------------------
// Workspace & Version Actions on ShipAppView
// ---------------------------------------------------------------------------
impl ShipAppView {
    pub fn sync_version_inputs(&mut self, window: &mut Window, cx: &mut App) {
        let prev = self.syncing_inputs;
        self.syncing_inputs = true;

        let (edit_build, edit_apple_id, edit_play_track, edit_notes) = self
            .project
            .active_version_entry()
            .map(|v| {
                (
                    v.build_number.clone(),
                    v.apple_version_id.clone().unwrap_or_default(),
                    v.play_track.clone().unwrap_or_default(),
                    v.notes.clone(),
                )
            })
            .unwrap_or_else(|| {
                (
                    self.project.build_number.clone(),
                    String::new(),
                    String::new(),
                    String::new(),
                )
            });

        let (next_ver, next_build) = self.project.suggest_next_version();

        self.ver_edit_build_input
            .update(cx, |s, cx| s.set_value(edit_build, window, cx));
        self.ver_edit_apple_id_input
            .update(cx, |s, cx| s.set_value(edit_apple_id.clone(), window, cx));
        self.ver_edit_play_track_input
            .update(cx, |s, cx| s.set_value(edit_play_track, window, cx));
        self.ver_edit_notes_input
            .update(cx, |s, cx| s.set_value(edit_notes, window, cx));
        self.ver_new_name_input
            .update(cx, |s, cx| s.set_value(next_ver, window, cx));
        self.ver_new_build_input
            .update(cx, |s, cx| s.set_value(next_build, window, cx));

        if !edit_apple_id.trim().is_empty() {
            self.mcp_sync_version_id_input
                .update(cx, |s, cx| s.set_value(edit_apple_id, window, cx));
        }

        self.syncing_inputs = prev;
    }

    pub fn sync_workspace_for_current_project(&mut self) {
        if let Some(ref path) = self.project_path {
            self.workspace.register_or_update_project(path, &self.project);
            let _ = save_workspace(&self.workspace);
        }
    }

    fn autosave_current_if_dirty(&mut self) {
        if self.dirty
            && let Some(ref path) = self.project_path
            && save_project(path, &self.project).is_ok()
        {
            self.dirty = false;
            self.workspace.register_or_update_project(path, &self.project);
            let _ = save_workspace(&self.workspace);
        }
    }

    pub fn create_managed_project_action(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.proj_new_name_input.read(cx).value().trim().to_string();
        if name.is_empty() {
            self.project_mgr_error = Some(
                pick(
                    self.ui_lang,
                    "Enter an App Name before creating a project.",
                    "Vui lòng nhập Tên ứng dụng trước khi tạo dự án.",
                )
                .to_string(),
            );
            cx.notify();
            return;
        }
        let bundle = self
            .proj_new_bundle_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        let ver = self.proj_new_ver_input.read(cx).value().trim().to_string();
        let build = self
            .proj_new_build_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        let locale = self.proj_new_locale.clone();

        let Some(root_dir) = managed_projects_dir() else {
            self.project_mgr_error = Some(
                pick(
                    self.ui_lang,
                    "Could not resolve managed projects directory.",
                    "Không thể xác định thư mục lưu trữ dự án.",
                )
                .to_string(),
            );
            cx.notify();
            return;
        };

        self.autosave_current_if_dirty();
        match self.workspace.create_managed_project(
            &root_dir, &name, &bundle, &ver, &build, &locale,
        ) {
            Ok((rec, proj)) => {
                let _ = save_workspace(&self.workspace);
                self.project = proj;
                self.project_path = Some(rec.path.clone());
                self.selected_slide = 0;
                self.history.clear();
                self.dirty = false;
                self.last_export_summary = None;
                self.ver_clone_source = None;
                if let Ok(mut eng) = self.engine.lock() {
                    eng.clear_image_cache();
                }
                self.proj_new_name_input
                    .update(cx, |s, cx| s.set_value("", window, cx));
                self.proj_new_bundle_input
                    .update(cx, |s, cx| s.set_value("", window, cx));
                self.sync_controls_from_model(window, cx);
                self.reload_mcp_vault_for_active_project(window, cx);
                self.refresh_validation(cx);
                self.schedule_render_all(cx);
                let msg = format!(
                    "{} {} (v{})",
                    pick(self.ui_lang, "Created project", "Đã tạo dự án"),
                    rec.app_name,
                    rec.active_version
                );
                self.project_mgr_error = None;
                self.project_mgr_status = Some(msg.clone());
                window.push_notification(Notification::success(msg), cx);
                cx.notify();
            }
            Err(err) => {
                let msg = format!("{err}");
                self.project_mgr_error = Some(msg.clone());
                window.push_notification(error_notification(msg, self.ui_lang), cx);
                cx.notify();
            }
        }
    }

    pub fn switch_to_project_by_id(
        &mut self,
        id: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(rec) = self.workspace.find_by_id(&id).cloned() else {
            return;
        };
        if !rec.path.is_file() {
            let msg = format!(
                "{}: {}",
                pick(
                    self.ui_lang,
                    "Project file not found on disk",
                    "Không tìm thấy tệp dự án trên ổ đĩa"
                ),
                rec.path.display()
            );
            self.project_mgr_error = Some(msg.clone());
            window.push_notification(error_notification(msg, self.ui_lang), cx);
            cx.notify();
            return;
        }
        self.autosave_current_if_dirty();
        match load_project(&rec.path) {
            Ok(proj) => {
                self.project = proj;
                self.project_path = Some(rec.path.clone());
                self.selected_slide = 0;
                self.history.clear();
                self.dirty = false;
                self.last_export_summary = None;
                self.ver_clone_source = None;
                if let Ok(mut eng) = self.engine.lock() {
                    eng.clear_image_cache();
                }
                self.sync_workspace_for_current_project();
                self.sync_controls_from_model(window, cx);
                self.reload_mcp_vault_for_active_project(window, cx);
                self.refresh_validation(cx);
                self.schedule_render_all(cx);
                let msg = format!(
                    "{} {} (v{})",
                    pick(self.ui_lang, "Switched to", "Đã chuyển sang"),
                    self.project.app_name,
                    self.project.app_version
                );
                self.project_mgr_error = None;
                self.project_mgr_status = Some(msg.clone());
                window.push_notification(Notification::success(msg), cx);
                cx.notify();
            }
            Err(err) => {
                let msg = format!("{err}");
                self.project_mgr_error = Some(msg.clone());
                window.push_notification(error_notification(msg, self.ui_lang), cx);
                cx.notify();
            }
        }
    }

    pub fn duplicate_workspace_project(
        &mut self,
        id: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(root_dir) = managed_projects_dir() else {
            return;
        };
        let Some(src) = self.workspace.find_by_id(&id).cloned() else {
            return;
        };
        let copy_name = format!("{} Copy", src.app_name);
        match self
            .workspace
            .duplicate_managed_project(&id, &root_dir, &copy_name, "")
        {
            Ok((rec, _)) => {
                let _ = save_workspace(&self.workspace);
                let msg = format!(
                    "{} {}",
                    pick(self.ui_lang, "Duplicated project →", "Đã nhân bản dự án →"),
                    rec.app_name
                );
                self.project_mgr_error = None;
                self.project_mgr_status = Some(msg.clone());
                window.push_notification(Notification::success(msg), cx);
                cx.notify();
            }
            Err(err) => {
                let msg = format!("{err}");
                self.project_mgr_error = Some(msg.clone());
                window.push_notification(error_notification(msg, self.ui_lang), cx);
                cx.notify();
            }
        }
    }

    pub fn toggle_pin_workspace_project(&mut self, id: String, cx: &mut Context<Self>) {
        self.workspace.toggle_pin(&id);
        let _ = save_workspace(&self.workspace);
        cx.notify();
    }

    pub fn remove_workspace_project(&mut self, id: String, cx: &mut Context<Self>) {
        match self.workspace.remove_project(&id, false) {
            Ok(()) => {
                let _ = save_workspace(&self.workspace);
                self.project_mgr_error = None;
                self.project_mgr_status = Some(
                    pick(
                        self.ui_lang,
                        "Removed project from workspace list (files on disk kept intact).",
                        "Đã gỡ dự án khỏi danh sách (tệp trên ổ đĩa vẫn được giữ nguyên).",
                    )
                    .to_string(),
                );
            }
            Err(err) => {
                self.project_mgr_error = Some(format!("{err}"));
            }
        }
        cx.notify();
    }

    fn persist_version_change(&mut self, cx: &mut Context<Self>) {
        self.project.sync_active_to_versions();
        if let Some(ref path) = self.project_path {
            match save_project(path, &self.project) {
                Ok(()) => {
                    self.dirty = false;
                    self.sync_workspace_for_current_project();
                }
                Err(err) => {
                    self.project_mgr_error = Some(format!("{err}"));
                    self.mark_dirty(cx);
                }
            }
        } else {
            self.mark_dirty(cx);
        }
    }

    pub fn create_app_version_action(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let ver = self.ver_new_name_input.read(cx).value().trim().to_string();
        let build = self.ver_new_build_input.read(cx).value().trim().to_string();
        let notes = self.ver_new_notes_input.read(cx).value().trim().to_string();
        let clone_from = self.ver_clone_source.clone();

        self.record_undo();
        match self
            .project
            .create_version(&ver, &build, &notes, clone_from.as_deref())
        {
            Ok(()) => {
                self.selected_slide = 0;
                self.ver_new_notes_input
                    .update(cx, |s, cx| s.set_value("", window, cx));
                self.persist_version_change(cx);
                self.sync_controls_from_model(window, cx);
                self.refresh_validation(cx);
                self.schedule_render_all(cx);
                let msg = format!(
                    "{} v{} (build {})",
                    pick(
                        self.ui_lang,
                        "Created & switched to",
                        "Đã tạo & chuyển sang",
                    ),
                    self.project.app_version,
                    self.project.build_number
                );
                self.project_mgr_error = None;
                self.project_mgr_status = Some(msg.clone());
                window.push_notification(Notification::success(msg), cx);
                cx.notify();
            }
            Err(err) => {
                let msg = format!("{err}");
                self.project_mgr_error = Some(msg.clone());
                window.push_notification(error_notification(msg, self.ui_lang), cx);
                cx.notify();
            }
        }
    }

    pub fn switch_app_version_action(
        &mut self,
        version: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if version.eq_ignore_ascii_case(&self.project.app_version) {
            return;
        }
        self.record_undo();
        match self.project.switch_version(&version) {
            Ok(()) => {
                self.selected_slide = 0;
                self.persist_version_change(cx);
                self.sync_controls_from_model(window, cx);
                self.refresh_validation(cx);
                self.schedule_render_all(cx);
                let msg = format!(
                    "{} v{} (build {})",
                    pick(self.ui_lang, "Switched to version", "Đã chuyển sang phiên bản"),
                    self.project.app_version,
                    self.project.build_number
                );
                self.project_mgr_error = None;
                self.project_mgr_status = Some(msg.clone());
                window.push_notification(Notification::success(msg), cx);
                cx.notify();
            }
            Err(err) => {
                let msg = format!("{err}");
                self.project_mgr_error = Some(msg.clone());
                window.push_notification(error_notification(msg, self.ui_lang), cx);
                cx.notify();
            }
        }
    }

    pub fn save_active_version_meta_action(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let build = self
            .ver_edit_build_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        let apple_id = opt_trimmed(self.ver_edit_apple_id_input.read(cx).value().to_string());
        let play_track = opt_trimmed(self.ver_edit_play_track_input.read(cx).value().to_string());
        let notes = self.ver_edit_notes_input.read(cx).value().to_string();
        let active_ver = self.project.app_version.clone();

        self.record_undo();
        match self.project.update_version_meta(
            &active_ver,
            Some(&build),
            None,
            Some(&notes),
            Some(apple_id.clone()),
            Some(play_track),
        ) {
            Ok(()) => {
                self.persist_version_change(cx);
                if let Some(aid) = apple_id {
                    self.mcp_sync_version_id_input
                        .update(cx, |s, cx| s.set_value(aid, window, cx));
                }
                let msg = format!(
                    "{} v{}",
                    pick(
                        self.ui_lang,
                        "Saved metadata for",
                        "Đã lưu thông tin cho",
                    ),
                    active_ver
                );
                self.project_mgr_error = None;
                self.project_mgr_status = Some(msg.clone());
                window.push_notification(Notification::success(msg), cx);
                cx.notify();
            }
            Err(err) => {
                let msg = format!("{err}");
                self.project_mgr_error = Some(msg.clone());
                window.push_notification(error_notification(msg, self.ui_lang), cx);
                cx.notify();
            }
        }
    }

    pub fn set_version_status_action(
        &mut self,
        version: String,
        status: ReleaseStatus,
        cx: &mut Context<Self>,
    ) {
        self.record_undo();
        match self
            .project
            .update_version_meta(&version, None, Some(status), None, None, None)
        {
            Ok(()) => {
                self.persist_version_change(cx);
                self.project_mgr_error = None;
                self.project_mgr_status = Some(format!(
                    "v{version} → {}",
                    status.label(self.ui_lang)
                ));
            }
            Err(err) => {
                self.project_mgr_error = Some(format!("{err}"));
            }
        }
        cx.notify();
    }

    pub fn quick_clone_version_action(
        &mut self,
        source_version: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (next_ver, next_build) = self.project.suggest_next_version();
        self.record_undo();
        match self
            .project
            .duplicate_version(&source_version, &next_ver, &next_build)
        {
            Ok(()) => {
                self.selected_slide = 0;
                self.persist_version_change(cx);
                self.sync_controls_from_model(window, cx);
                self.refresh_validation(cx);
                self.schedule_render_all(cx);
                let msg = format!(
                    "{} v{source_version} → v{next_ver}",
                    pick(self.ui_lang, "Cloned", "Đã nhân bản")
                );
                self.project_mgr_error = None;
                self.project_mgr_status = Some(msg.clone());
                window.push_notification(Notification::success(msg), cx);
                cx.notify();
            }
            Err(err) => {
                let msg = format!("{err}");
                self.project_mgr_error = Some(msg.clone());
                window.push_notification(error_notification(msg, self.ui_lang), cx);
                cx.notify();
            }
        }
    }

    pub fn delete_app_version_action(
        &mut self,
        version: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.record_undo();
        match self.project.delete_version(&version) {
            Ok(()) => {
                self.selected_slide = 0;
                self.persist_version_change(cx);
                self.sync_controls_from_model(window, cx);
                self.refresh_validation(cx);
                self.schedule_render_all(cx);
                self.project_mgr_error = None;
                self.project_mgr_status = Some(format!(
                    "{} v{version}",
                    pick(self.ui_lang, "Deleted version", "Đã xóa phiên bản")
                ));
            }
            Err(err) => {
                let msg = format!("{err}");
                self.project_mgr_error = Some(msg.clone());
                window.push_notification(error_notification(msg, self.ui_lang), cx);
            }
        }
        cx.notify();
    }
}

// ---------------------------------------------------------------------------
// Main Render Entry
// ---------------------------------------------------------------------------
pub fn render_projects_view(
    view: &ShipAppView,
    cx: &mut Context<ShipAppView>,
) -> impl IntoElement {
    let t = cx.theme();
    let dark = view.dark_mode;
    let lang = view.ui_lang;
    let border_col = t.border;
    let muted_fg = t.muted_foreground;
    let fg_col = t.foreground;
    let bg_col = t.background;
    let sec_bg = t.secondary;

    let query = view.project_search_query.trim().to_ascii_lowercase();
    let active_path_norm = view
        .project_path
        .as_ref()
        .map(|p| std::fs::canonicalize(p).unwrap_or_else(|_| p.clone()));

    let filtered_projects = view
        .workspace
        .sorted_projects()
        .into_iter()
        .filter(|rec| {
            if query.is_empty() {
                return true;
            }
            rec.app_name.to_ascii_lowercase().contains(&query)
                || rec.bundle_id.to_ascii_lowercase().contains(&query)
                || rec.active_version.to_ascii_lowercase().contains(&query)
        })
        .cloned()
        .collect::<Vec<_>>();
    let total_projects = view.workspace.projects.len();

    // Pre-collect iterators capturing `cx` before subsequent `cx.listener(...)` calls.
    let locale_chips = NEW_PROJECT_LOCALES
        .iter()
        .map(|&(code, short)| {
            let active = view.proj_new_locale == code;
            let code_s = code.to_string();
            pill_chip(format!("proj-loc-{code}"), short, active, dark, cx).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.proj_new_locale = code_s.clone();
                    cx.notify();
                },
            ))
        })
        .collect::<Vec<_>>();

    let project_cards = filtered_projects
        .into_iter()
        .map(|rec| {
            let rec_norm =
                std::fs::canonicalize(&rec.path).unwrap_or_else(|_| rec.path.clone());
            let is_active = active_path_norm
                .as_ref()
                .is_some_and(|cur| *cur == rec_norm);
            let dot_hex = HexColor::from_hex(&rec.accent_hex)
                .map(|c| c.to_u32())
                .unwrap_or(0x7c3aed);
            let has_proj_key = shipapp_mcp::has_project_encrypted_vault(&rec.path);
            let id_open = rec.id.clone();
            let id_pin = rec.id.clone();
            let id_dup = rec.id.clone();
            let id_rm = rec.id.clone();

            div()
                .id(format!("proj-card-{}", rec.id))
                .cursor_pointer()
                .p_2p5()
                .rounded_lg()
                .border_1()
                .border_color(if is_active {
                    accent_violet()
                } else {
                    border_col
                })
                .bg(if is_active {
                    accent_violet_soft(dark)
                } else {
                    sec_bg.opacity(0.24)
                })
                .hover(|s| s.border_color(accent_violet().opacity(0.65)))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.switch_to_project_by_id(id_open.clone(), window, cx);
                }))
                .flex()
                .flex_col()
                .gap_1p5()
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
                                .gap_2()
                                .min_w_0()
                                .child(
                                    div()
                                        .size(px(10.0))
                                        .rounded_full()
                                        .flex_shrink_0()
                                        .bg(rgb(dot_hex)),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(fg_col)
                                        .truncate()
                                        .child(rec.app_name.clone()),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_1()
                                .flex_shrink_0()
                                .when(has_proj_key, |r| {
                                    r.child(badge_tag(
                                        "KEY",
                                        rgba(0x10b98126).into(),
                                        rgb(0x34d399).into(),
                                    ))
                                })
                                .when(rec.pinned, |r| {
                                    r.child(badge_tag(
                                        "PIN",
                                        rgba(0xf59e0b26).into(),
                                        rgb(0xfbbf24).into(),
                                    ))
                                })
                                .child(badge_tag(
                                    format!("v{}", rec.active_version),
                                    accent_violet_soft(dark),
                                    accent_violet_text(dark),
                                )),
                        ),
                )
                .child(
                    div()
                        .text_size(px(10.5))
                        .text_color(muted_fg)
                        .truncate()
                        .child(if rec.bundle_id.is_empty() {
                            rec.path.display().to_string()
                        } else {
                            rec.bundle_id.clone()
                        }),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_1()
                        .child(
                            div()
                                .text_size(px(10.0))
                                .text_color(muted_fg)
                                .child(format!(
                                    "{} ver • {} loc • {} slides",
                                    rec.version_count, rec.locale_count, rec.slide_count
                                )),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_1()
                                .child(
                                    Button::new(format!("btn-proj-pin-{}", rec.id))
                                        .outline()
                                        .xsmall()
                                        .label(if rec.pinned { "Unpin" } else { "Pin" })
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            cx.stop_propagation();
                                            this.toggle_pin_workspace_project(id_pin.clone(), cx);
                                        })),
                                )
                                .child(
                                    Button::new(format!("btn-proj-dup-{}", rec.id))
                                        .outline()
                                        .xsmall()
                                        .label(pick(lang, "Dup", "Sao"))
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            cx.stop_propagation();
                                            this.duplicate_workspace_project(
                                                id_dup.clone(),
                                                window,
                                                cx,
                                            );
                                        })),
                                )
                                .child(
                                    Button::new(format!("btn-proj-rm-{}", rec.id))
                                        .outline()
                                        .xsmall()
                                        .label("×")
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            cx.stop_propagation();
                                            this.remove_workspace_project(id_rm.clone(), cx);
                                        })),
                                ),
                        ),
                )
        })
        .collect::<Vec<_>>();

    let active_ver = view.project.app_version.clone();
    let active_build = view.project.build_number.clone();
    let active_status = view
        .project
        .active_version_entry()
        .map(|v| v.status)
        .unwrap_or(ReleaseStatus::Draft);
    let (act_st_bg, act_st_fg) = status_badge_colors(active_status);

    let clone_chips = {
        let mut items = Vec::new();
        items.push(
            pill_chip(
                "ver-clone-current",
                format!("{} (v{active_ver})", pick(lang, "Clone Current", "Từ bản hiện tại")),
                view.ver_clone_source.is_none(),
                dark,
                cx,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.ver_clone_source = None;
                cx.notify();
            })),
        );
        items.push(
            pill_chip(
                "ver-clone-blank",
                pick(lang, "Blank Starter", "Bản mẫu trống"),
                view.ver_clone_source.as_deref() == Some("__blank__"),
                dark,
                cx,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.ver_clone_source = Some("__blank__".to_string());
                cx.notify();
            })),
        );
        for v in &view.project.versions {
            if v.version.eq_ignore_ascii_case(&active_ver) {
                continue;
            }
            let ver_s = v.version.clone();
            let selected = view.ver_clone_source.as_deref() == Some(ver_s.as_str());
            items.push(
                pill_chip(
                    format!("ver-clone-{ver_s}"),
                    format!("v{ver_s}"),
                    selected,
                    dark,
                    cx,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.ver_clone_source = Some(ver_s.clone());
                    cx.notify();
                })),
            );
        }
        items
    };

    let versions_snapshot = view.project.versions.clone();
    let can_delete_version = versions_snapshot.len() > 1;
    let version_cards = versions_snapshot
        .into_iter()
        .rev()
        .map(|entry| {
            let is_cur = entry.version.eq_ignore_ascii_case(&active_ver);
            let (st_bg, st_fg) = status_badge_colors(entry.status);
            let ver_switch = entry.version.clone();
            let ver_clone = entry.version.clone();
            let ver_del = entry.version.clone();
            let slides_n = entry.snapshot.slides.len();
            let locales_n = entry.snapshot.locales.len();
            let listings_n = entry.snapshot.store_listings.len();

            let status_chips = ReleaseStatus::ALL
                .iter()
                .map(|&st| {
                    let st_active = entry.status == st;
                    let ver_st = entry.version.clone();
                    pill_chip(
                        format!("ver-st-{}-{}", entry.version, st.code()),
                        st.label(lang),
                        st_active,
                        dark,
                        cx,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.set_version_status_action(ver_st.clone(), st, cx);
                    }))
                })
                .collect::<Vec<_>>();

            section_card(cx)
                .when(is_cur, |c| c.border_color(accent_violet()))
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
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(fg_col)
                                        .child(format!("v{}", entry.version)),
                                )
                                .child(badge_tag(
                                    format!("Build {}", entry.build_number),
                                    rgba(0x3b82f622).into(),
                                    rgb(0x60a5fa).into(),
                                ))
                                .child(badge_tag(entry.status.label(lang), st_bg, st_fg))
                                .when(is_cur, |r| {
                                    r.child(badge_tag(
                                        pick(lang, "ACTIVE", "ĐANG MỞ"),
                                        accent_violet_soft(dark),
                                        accent_violet_text(dark),
                                    ))
                                }),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_1p5()
                                .when(!is_cur, |r| {
                                    r.child(
                                        Button::new(format!("btn-ver-sw-{}", entry.version))
                                            .primary()
                                            .xsmall()
                                            .label(pick(lang, "Switch", "Mở bản này"))
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                this.switch_app_version_action(
                                                    ver_switch.clone(),
                                                    window,
                                                    cx,
                                                );
                                            })),
                                    )
                                })
                                .child(
                                    Button::new(format!("btn-ver-clone-{}", entry.version))
                                        .outline()
                                        .xsmall()
                                        .label(pick(lang, "Clone Next", "Nhân bản tiếp"))
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            this.quick_clone_version_action(
                                                ver_clone.clone(),
                                                window,
                                                cx,
                                            );
                                        })),
                                )
                                .when(can_delete_version, |r| {
                                    r.child(
                                        Button::new(format!("btn-ver-del-{}", entry.version))
                                            .outline()
                                            .xsmall()
                                            .label(pick(lang, "Delete", "Xóa"))
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                this.delete_app_version_action(
                                                    ver_del.clone(),
                                                    window,
                                                    cx,
                                                );
                                            })),
                                    )
                                }),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .text_size(px(11.0))
                        .text_color(muted_fg)
                        .child(format!("{slides_n} slides • {locales_n} locales • {listings_n} SEO listings"))
                        .when_some(entry.play_track.clone(), |r, trk| {
                            r.child(format!("• Play: {trk}"))
                        })
                        .when_some(entry.apple_version_id.clone(), |r, aid| {
                            r.child(format!("• Apple ID: {aid}"))
                        }),
                )
                .when(!entry.notes.trim().is_empty(), |c| {
                    c.child(
                        div()
                            .text_xs()
                            .text_color(fg_col.opacity(0.9))
                            .child(entry.notes.clone()),
                    )
                })
                .child(div().flex().flex_wrap().gap_1().children(status_chips))
        })
        .collect::<Vec<_>>();

    // ------------------------------------------------------------------
    // Left Column: Workspace Projects List & Create Form
    // ------------------------------------------------------------------
    let left_col = div()
        .id("projects-left-panel")
        .w(px(360.0))
        .flex_shrink_0()
        .h_full()
        .overflow_y_scroll()
        .border_r_1()
        .border_color(border_col)
        .bg(t.sidebar)
        .p_3p5()
        .flex()
        .flex_col()
        .gap_3()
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
                        .child(ui_icon("icons/folders.svg", 16.0, accent_violet()))
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::BOLD)
                                .text_color(fg_col)
                                .child(format!(
                                    "{} ({total_projects})",
                                    pick(lang, "Projects", "Dự án")
                                )),
                        ),
                )
                .child(
                    Button::new("btn-proj-import")
                        .outline()
                        .xsmall()
                        .label(pick(lang, "Import…", "Mở tệp…"))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.action_open_project(window, cx);
                        })),
                ),
        )
        .child(Input::new(&view.proj_search_input).small())
        // Create New Project Card
        .child(
            section_card(cx)
                .child(section_header(
                    "icons/folder-plus.svg",
                    pick(lang, "Create New Project", "Tạo dự án mới"),
                    cx,
                ))
                .child(field_label(pick(lang, "App Name", "Tên ứng dụng"), cx))
                .child(Input::new(&view.proj_new_name_input).small())
                .child(field_label("Bundle / Package ID", cx))
                .child(Input::new(&view.proj_new_bundle_input).small())
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .child(
                            div()
                                .flex_1()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(field_label(pick(lang, "Version", "Phiên bản"), cx))
                                .child(Input::new(&view.proj_new_ver_input).small()),
                        )
                        .child(
                            div()
                                .w(px(90.0))
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(field_label("Build", cx))
                                .child(Input::new(&view.proj_new_build_input).small()),
                        ),
                )
                .child(field_label(
                    pick(lang, "Primary Store Locale", "Ngôn ngữ chính"),
                    cx,
                ))
                .child(div().flex().flex_wrap().gap_1().children(locale_chips))
                .child(
                    Button::new("btn-proj-create")
                        .primary()
                        .small()
                        .w_full()
                        .label(pick(lang, "Create Project", "Tạo dự án"))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.create_managed_project_action(window, cx);
                        })),
                ),
        )
        // Project list
        .child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .when(project_cards.is_empty(), |d| {
                    d.child(
                        div()
                            .p_3()
                            .rounded_lg()
                            .border_1()
                            .border_color(border_col)
                            .text_xs()
                            .text_color(muted_fg)
                            .child(pick(
                                lang,
                                "No saved projects yet. Create a project above or import an existing .shipapp.json file.",
                                "Chưa có dự án nào được lưu. Hãy tạo dự án mới ở trên hoặc mở tệp .shipapp.json sẵn có.",
                            )),
                    )
                })
                .children(project_cards),
        );

    // ------------------------------------------------------------------
    // Right Column: Active Project & Per-App Version Manager
    // ------------------------------------------------------------------
    let proj_path_txt = view
        .project_path
        .as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| {
            pick(
                lang,
                "Unsaved scratch project — save or create a managed project on the left.",
                "Dự án tạm chưa lưu — nhấn Lưu hoặc tạo dự án mới ở cột trái.",
            )
            .to_string()
        });

    let right_col = div()
        .id("projects-right-panel")
        .flex_1()
        .min_w_0()
        .h_full()
        .overflow_y_scroll()
        .bg(bg_col)
        .p_5()
        .flex()
        .flex_col()
        .gap_4()
        // Error / Status banners
        .when_some(view.project_mgr_error.clone(), |d, err| {
            let dismiss = div()
                .id("proj-mgr-dismiss-err")
                .cursor_pointer()
                .child(ui_icon("icons/x.svg", 13.0, muted_fg))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.project_mgr_error = None;
                    cx.notify();
                }))
                .into_any_element();
            d.child(error_banner("proj-mgr-err", err, lang, Some(dismiss)))
        })
        .when_some(view.project_mgr_status.clone(), |d, msg| {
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
                            .child(ui_icon("icons/circle-check.svg", 14.0, rgb(0x34d399).into()))
                            .child(div().text_xs().text_color(rgb(0x6ee7b7)).child(msg)),
                    )
                    .child(
                        div()
                            .id("proj-mgr-dismiss-ok")
                            .cursor_pointer()
                            .child(ui_icon("icons/x.svg", 13.0, muted_fg))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.project_mgr_status = None;
                                cx.notify();
                            })),
                    ),
            )
        })
        // Active project summary header
        .child(
            section_card(cx).child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .flex_wrap()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .min_w_0()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .flex_wrap()
                                    .child(ui_icon("icons/tag.svg", 16.0, accent_violet()))
                                    .child(
                                        div()
                                            .text_lg()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(fg_col)
                                            .child(view.project.app_name.clone()),
                                    )
                                    .child(badge_tag(
                                        format!("v{active_ver} (b{active_build})"),
                                        accent_violet_soft(dark),
                                        accent_violet_text(dark),
                                    ))
                                    .child(badge_tag(
                                        active_status.label(lang),
                                        act_st_bg,
                                        act_st_fg,
                                    )),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(muted_fg)
                                    .child(format!(
                                        "{}  •  {proj_path_txt}",
                                        view.project.bundle_id
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_1p5()
                            .child(
                                Button::new("btn-pm-save")
                                    .primary()
                                    .small()
                                    .label(pick(lang, "Save", "Lưu"))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.action_save_project(window, cx);
                                    })),
                            )
                            .child(
                                Button::new("btn-pm-shots")
                                    .outline()
                                    .small()
                                    .label(pick(lang, "Screenshots", "Ảnh chụp"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.active_tab = ActiveTab::Screenshots;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("btn-pm-mcp")
                                    .outline()
                                    .small()
                                    .label(pick(lang, "MCP Sync", "Đồng bộ MCP"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.active_tab = ActiveTab::McpConfig;
                                        this.refresh_mcp_auth_status(cx);
                                        cx.notify();
                                    })),
                            ),
                    ),
            ),
        )
        // Row: Create New Version + Active Version Metadata Editor
        .child(
            div()
                .flex()
                .gap_3()
                // Create New App Version
                .child(
                    div().flex_1().min_w_0().child(
                        section_card(cx)
                            .h_full()
                            .child(section_header(
                                "icons/git-branch.svg",
                                pick(
                                    lang,
                                    "Create New App Version",
                                    "Tạo phiên bản ứng dụng mới",
                                ),
                                cx,
                            ))
                            .child(
                                div()
                                    .flex()
                                    .gap_2()
                                    .child(
                                        div()
                                            .flex_1()
                                            .flex()
                                            .flex_col()
                                            .gap_1()
                                            .child(field_label(
                                                pick(lang, "New Version", "Phiên bản mới"),
                                                cx,
                                            ))
                                            .child(Input::new(&view.ver_new_name_input).small()),
                                    )
                                    .child(
                                        div()
                                            .w(px(100.0))
                                            .flex()
                                            .flex_col()
                                            .gap_1()
                                            .child(field_label("Build", cx))
                                            .child(Input::new(&view.ver_new_build_input).small()),
                                    ),
                            )
                            .child(field_label(
                                pick(lang, "Clone Content From", "Sao chép nội dung từ"),
                                cx,
                            ))
                            .child(div().flex().flex_wrap().gap_1().children(clone_chips))
                            .child(field_label(
                                pick(lang, "Release Notes / Summary", "Ghi chú phát hành"),
                                cx,
                            ))
                            .child(Textarea::new(&view.ver_new_notes_input).small().h(px(64.0)))
                            .child(
                                Button::new("btn-ver-create")
                                    .primary()
                                    .small()
                                    .w_full()
                                    .label(pick(
                                        lang,
                                        "Create & Switch Version",
                                        "Tạo & Chuyển sang bản này",
                                    ))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.create_app_version_action(window, cx);
                                    })),
                            ),
                    ),
                )
                // Active Version Metadata Editor
                .child(
                    div().flex_1().min_w_0().child(
                        section_card(cx)
                            .h_full()
                            .child(section_header(
                                "icons/tag.svg",
                                format!(
                                    "{} (v{active_ver})",
                                    pick(
                                        lang,
                                        "Active Version Metadata",
                                        "Thông tin phiên bản hiện tại",
                                    )
                                ),
                                cx,
                            ))
                            .child(
                                div()
                                    .flex()
                                    .gap_2()
                                    .child(
                                        div()
                                            .w(px(95.0))
                                            .flex()
                                            .flex_col()
                                            .gap_1()
                                            .child(field_label("Build", cx))
                                            .child(Input::new(&view.ver_edit_build_input).small()),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .flex()
                                            .flex_col()
                                            .gap_1()
                                            .child(field_label(
                                                pick(lang, "Play Track", "Kênh Google Play"),
                                                cx,
                                            ))
                                            .child(
                                                Input::new(&view.ver_edit_play_track_input).small(),
                                            ),
                                    ),
                            )
                            .child(field_label(
                                pick(
                                    lang,
                                    "Linked Apple App Store Version ID (syncs with MCP)",
                                    "Apple Version ID liên kết (tự đồng bộ MCP)",
                                ),
                                cx,
                            ))
                            .child(Input::new(&view.ver_edit_apple_id_input).small())
                            .child(field_label(
                                pick(lang, "Version Notes", "Ghi chú phiên bản"),
                                cx,
                            ))
                            .child(Textarea::new(&view.ver_edit_notes_input).small().h(px(64.0)))
                            .child(
                                Button::new("btn-ver-save-meta")
                                    .outline()
                                    .small()
                                    .w_full()
                                    .label(pick(
                                        lang,
                                        "Save Version Metadata",
                                        "Lưu thông tin phiên bản",
                                    ))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.save_active_version_meta_action(window, cx);
                                    })),
                            ),
                    ),
                ),
        )
        // All versions timeline list
        .child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(section_header(
                    "icons/layers.svg",
                    format!(
                        "{} ({})",
                        pick(lang, "All App Versions", "Tất cả phiên bản của ứng dụng"),
                        view.project.versions.len()
                    ),
                    cx,
                ))
                .children(version_cards),
        );

    div()
        .size_full()
        .flex()
        .overflow_hidden()
        .child(left_col)
        .child(right_col)
}

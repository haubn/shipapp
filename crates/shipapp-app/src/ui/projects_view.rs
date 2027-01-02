use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Input, Textarea};
use gpui_kit::component::notification::Notification;
use gpui_kit::component::{ActiveTheme, Sizable, WindowExt};
use gpui_kit::{
    App, ClipboardItem, Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    PathPromptOptions, StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
    rgb, rgba,
};
use shipapp_core::{
    CreateProjectOptions, HexColor, POPULAR_STORE_LOCALES, ProjectInitTemplate,
    ProjectPlatformPreset, ProjectSortOrder, ReleaseStatus, ShipProject, UiLang, is_managed_path,
    is_valid_bundle_id, load_project, managed_projects_dir, save_project, save_workspace,
    suggest_bundle_id,
};

use crate::ui::helpers::{
    accent_violet, accent_violet_soft, accent_violet_text, badge_tag, error_banner,
    error_notification, field_label, pill_chip, section_card, section_header, seg_item, ui_icon,
};
use crate::ui::{ActiveTab, ExportSubTab, ProjectDetailTab, ProjectModalMode, ShipAppView};

const QUICK_NEW_PROJECT_LOCALES: &[(&str, &str)] = &[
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

fn platform_badge_colors(
    preset: ProjectPlatformPreset,
) -> (gpui_kit::Hsla, gpui_kit::Hsla) {
    match preset {
        ProjectPlatformPreset::Both => (rgba(0x3b82f624).into(), rgb(0x60a5fa).into()),
        ProjectPlatformPreset::AppStoreOnly => (rgba(0x8b5cf626).into(), rgb(0xc4b5fd).into()),
        ProjectPlatformPreset::GooglePlayOnly => (rgba(0x10b98124).into(), rgb(0x34d399).into()),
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

fn checkbox_row(
    id: impl Into<gpui_kit::ElementId>,
    checked: bool,
    label: impl Into<gpui_kit::SharedString>,
    sublabel: Option<String>,
    dark: bool,
    cx: &App,
) -> gpui_kit::Stateful<gpui_kit::Div> {
    let t = cx.theme();
    let fg = t.foreground;
    let muted = t.muted_foreground;
    let border = t.border;
    div()
        .id(id.into())
        .cursor_pointer()
        .flex()
        .items_start()
        .gap_2()
        .p_2()
        .rounded_lg()
        .border_1()
        .border_color(if checked { accent_violet() } else { border })
        .bg(if checked {
            accent_violet_soft(dark)
        } else {
            t.secondary.opacity(0.22)
        })
        .hover(|s| s.border_color(accent_violet().opacity(0.75)))
        .child(
            div()
                .mt(px(1.0))
                .size(px(15.0))
                .flex_shrink_0()
                .rounded_sm()
                .border_1()
                .border_color(if checked {
                    accent_violet()
                } else {
                    muted.opacity(0.6)
                })
                .bg(if checked {
                    accent_violet()
                } else {
                    rgba(0x00000000).into()
                })
                .flex()
                .items_center()
                .justify_center()
                .when(checked, |b| {
                    b.child(ui_icon("icons/check.svg", 10.0, rgb(0xffffff).into()))
                }),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap_0p5()
                .min_w_0()
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(fg)
                        .child(label.into()),
                )
                .when_some(sublabel, |c, txt| {
                    c.child(div().text_size(px(10.5)).text_color(muted).child(txt))
                }),
        )
}

fn danger_action_btn(
    id: impl Into<gpui_kit::ElementId>,
    label: impl Into<gpui_kit::SharedString>,
    outline_only: bool,
) -> gpui_kit::Stateful<gpui_kit::Div> {
    if outline_only {
        div()
            .id(id.into())
            .cursor_pointer()
            .px_2p5()
            .py_1()
            .rounded_md()
            .border_1()
            .border_color(rgba(0xef444466))
            .bg(rgba(0xef444418))
            .text_color(rgb(0xf87171))
            .text_xs()
            .font_weight(FontWeight::SEMIBOLD)
            .hover(|s| s.bg(rgba(0xef44442e)))
            .flex()
            .items_center()
            .justify_center()
            .gap_1()
            .child(label.into())
    } else {
        div()
            .id(id.into())
            .cursor_pointer()
            .px_3()
            .py_1p5()
            .rounded_md()
            .bg(rgb(0xdc2626))
            .text_color(rgb(0xffffff))
            .text_xs()
            .font_weight(FontWeight::SEMIBOLD)
            .hover(|s| s.bg(rgb(0xb91c1c)))
            .flex()
            .items_center()
            .justify_center()
            .gap_1p5()
            .child(label.into())
    }
}

// ---------------------------------------------------------------------------
// Workspace & Version Actions on ShipAppView
// ---------------------------------------------------------------------------
impl ShipAppView {
    pub fn sync_version_inputs(&mut self, window: &mut Window, cx: &mut App) {
        let prev = self.syncing_inputs;
        self.syncing_inputs = true;

        let active_ver = self.project.app_version.clone();
        let active_apple_id = self
            .project
            .active_version_entry()
            .and_then(|v| v.apple_version_id.clone())
            .unwrap_or_default();

        // Always sync active Apple Version ID (including empty) so stale IDs never leak across versions.
        self.mcp_sync_version_id_input
            .update(cx, |s, cx| s.set_value(active_apple_id, window, cx));

        let target_ver = self
            .ver_editing_version
            .clone()
            .filter(|tv| {
                self.project
                    .versions
                    .iter()
                    .any(|v| v.version.eq_ignore_ascii_case(tv))
            })
            .unwrap_or(active_ver);

        let (edit_name, edit_build, edit_apple_id, edit_play_track, edit_notes) = self
            .project
            .versions
            .iter()
            .find(|v| v.version.eq_ignore_ascii_case(&target_ver))
            .map(|v| {
                (
                    v.version.clone(),
                    v.build_number.clone(),
                    v.apple_version_id.clone().unwrap_or_default(),
                    v.play_track.clone().unwrap_or_default(),
                    v.notes.clone(),
                )
            })
            .unwrap_or_else(|| {
                (
                    self.project.app_version.clone(),
                    self.project.build_number.clone(),
                    String::new(),
                    String::new(),
                    String::new(),
                )
            });

        let (next_ver, next_build) = self.project.suggest_next_version();

        self.ver_edit_name_input
            .update(cx, |s, cx| s.set_value(edit_name, window, cx));
        self.ver_edit_build_input
            .update(cx, |s, cx| s.set_value(edit_build, window, cx));
        self.ver_edit_apple_id_input
            .update(cx, |s, cx| s.set_value(edit_apple_id, window, cx));
        self.ver_edit_play_track_input
            .update(cx, |s, cx| s.set_value(edit_play_track, window, cx));
        self.ver_edit_notes_input
            .update(cx, |s, cx| s.set_value(edit_notes, window, cx));
        self.ver_new_name_input
            .update(cx, |s, cx| s.set_value(next_ver, window, cx));
        self.ver_new_build_input
            .update(cx, |s, cx| s.set_value(next_build, window, cx));

        self.syncing_inputs = prev;
    }

    pub fn sync_version_editor_for(&mut self, version: &str, window: &mut Window, cx: &mut App) {
        let Some(entry) = self
            .project
            .versions
            .iter()
            .find(|v| v.version.eq_ignore_ascii_case(version))
            .cloned()
        else {
            return;
        };
        let prev = self.syncing_inputs;
        self.syncing_inputs = true;
        self.ver_edit_name_input
            .update(cx, |s, cx| s.set_value(entry.version, window, cx));
        self.ver_edit_build_input
            .update(cx, |s, cx| s.set_value(entry.build_number, window, cx));
        self.ver_edit_apple_id_input.update(cx, |s, cx| {
            s.set_value(entry.apple_version_id.unwrap_or_default(), window, cx)
        });
        self.ver_edit_play_track_input.update(cx, |s, cx| {
            s.set_value(entry.play_track.unwrap_or_default(), window, cx)
        });
        self.ver_edit_notes_input
            .update(cx, |s, cx| s.set_value(entry.notes, window, cx));
        self.syncing_inputs = prev;
    }

    pub fn sync_workspace_for_current_project(&mut self) {
        if let Some(ref path) = self.project_path {
            self.workspace.register_or_update_project(path, &self.project);
            let _ = save_workspace(&self.workspace);
        }
    }

    pub fn autosave_current_if_dirty(&mut self) {
        if self.dirty
            && let Some(ref path) = self.project_path
            && save_project(path, &self.project).is_ok()
        {
            self.dirty = false;
            self.workspace.register_or_update_project(path, &self.project);
            let _ = save_workspace(&self.workspace);
        }
    }

    pub fn open_create_project_modal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.syncing_inputs = true;
        self.proj_new_name_input
            .update(cx, |s, cx| s.set_value("", window, cx));
        self.proj_new_bundle_input
            .update(cx, |s, cx| s.set_value("", window, cx));
        self.proj_new_ver_input
            .update(cx, |s, cx| s.set_value("1.0.0", window, cx));
        self.proj_new_build_input
            .update(cx, |s, cx| s.set_value("1", window, cx));
        self.syncing_inputs = false;

        self.proj_new_platforms = ProjectPlatformPreset::Both;
        self.proj_new_template = ProjectInitTemplate::StarterCopy;
        self.proj_new_custom_dir = None;
        self.proj_new_show_all_locales = false;
        self.project_mgr_error = None;
        self.active_tab = ActiveTab::Projects;
        self.project_modal = Some(ProjectModalMode::CreateProject);
        cx.notify();
    }

    pub fn pick_new_project_custom_dir(&mut self, cx: &mut Context<Self>) {
        let prompt = pick(
            self.ui_lang,
            "Choose folder to store the new project",
            "Chọn thư mục lưu dự án mới",
        );
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some(prompt.into()),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await
                && let Some(dir) = paths.into_iter().next()
            {
                let _ = this.update(cx, |view, cx| {
                    view.proj_new_custom_dir = Some(dir);
                    cx.notify();
                });
            }
        })
        .detach();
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
        let bundle_raw = self
            .proj_new_bundle_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        let bundle = if bundle_raw.is_empty() {
            suggest_bundle_id(&name)
        } else {
            bundle_raw
        };
        let ver = self.proj_new_ver_input.read(cx).value().trim().to_string();
        let build = self
            .proj_new_build_input
            .read(cx)
            .value()
            .trim()
            .to_string();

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

        let opts = CreateProjectOptions {
            app_name: name,
            bundle_id: bundle,
            version: ver,
            build_number: build,
            primary_locale: self.proj_new_locale.clone(),
            platforms: self.proj_new_platforms,
            init_template: self.proj_new_template,
            custom_dir: self.proj_new_custom_dir.clone(),
        };

        self.autosave_current_if_dirty();
        match self.workspace.create_project_with_options(&root_dir, &opts) {
            Ok((rec, proj)) => {
                let _ = save_workspace(&self.workspace);
                self.reset_transient_project_state();
                self.project = proj;
                self.project_path = Some(rec.path.clone());
                self.proj_new_custom_dir = None;
                self.sync_controls_from_model(window, cx);
                self.reload_mcp_vault_for_active_project(window, cx);
                self.refresh_validation(cx);
                self.schedule_render_all(cx);
                let msg = format!(
                    "{} {} (v{} • {})",
                    pick(self.ui_lang, "Created project", "Đã tạo dự án"),
                    rec.app_name,
                    rec.active_version,
                    rec.platforms.short_badge()
                );
                self.project_mgr_error = None;
                self.project_mgr_status = Some(msg.clone());
                if self.proj_new_open_after_create {
                    self.active_tab = ActiveTab::Screenshots;
                }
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

    pub fn save_scratch_to_workspace_action(&mut self, window: &mut Window, cx: &mut Context<Self>) {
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
        match self
            .workspace
            .save_scratch_project_to_workspace(&root_dir, &self.project)
        {
            Ok(rec) => {
                let _ = save_workspace(&self.workspace);
                self.project_path = Some(rec.path.clone());
                self.dirty = false;
                self.reload_mcp_vault_for_active_project(window, cx);
                let msg = format!(
                    "{} {} → {}",
                    pick(self.ui_lang, "Saved to workspace:", "Đã lưu vào Workspace:"),
                    rec.app_name,
                    rec.path.display()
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
                self.reset_transient_project_state();
                self.project = proj;
                self.project_path = Some(rec.path.clone());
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

    pub fn open_duplicate_project_modal(
        &mut self,
        id: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(src) = self.workspace.find_by_id(&id).cloned() else {
            return;
        };
        let copy_name = format!("{} Copy", src.app_name);
        let suggested_bundle = suggest_bundle_id(&copy_name);
        self.syncing_inputs = true;
        self.proj_dup_name_input
            .update(cx, |s, cx| s.set_value(copy_name, window, cx));
        self.proj_dup_bundle_input
            .update(cx, |s, cx| s.set_value(suggested_bundle, window, cx));
        self.syncing_inputs = false;
        self.project_mgr_error = None;
        self.project_modal = Some(ProjectModalMode::DuplicateProject {
            source_id: src.id,
            source_name: src.app_name,
        });
        cx.notify();
    }

    pub fn confirm_duplicate_project_action(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(ProjectModalMode::DuplicateProject { source_id, .. }) = self.project_modal.clone()
        else {
            return;
        };
        let Some(root_dir) = managed_projects_dir() else {
            return;
        };
        let new_name = self.proj_dup_name_input.read(cx).value().trim().to_string();
        let new_bundle = self
            .proj_dup_bundle_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        if new_name.is_empty() {
            self.project_mgr_error = Some(
                pick(
                    self.ui_lang,
                    "Enter a name for the duplicated project.",
                    "Vui lòng nhập tên cho dự án nhân bản.",
                )
                .to_string(),
            );
            cx.notify();
            return;
        }
        self.autosave_current_if_dirty();
        match self
            .workspace
            .duplicate_managed_project(&source_id, &root_dir, &new_name, &new_bundle)
        {
            Ok((rec, proj)) => {
                let _ = save_workspace(&self.workspace);
                self.reset_transient_project_state();
                self.project = proj;
                self.project_path = Some(rec.path.clone());
                self.sync_controls_from_model(window, cx);
                self.reload_mcp_vault_for_active_project(window, cx);
                self.refresh_validation(cx);
                self.schedule_render_all(cx);
                let msg = format!(
                    "{} {}",
                    pick(self.ui_lang, "Duplicated & opened", "Đã nhân bản & mở"),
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

    pub fn open_delete_project_modal(&mut self, id: String, cx: &mut Context<Self>) {
        let Some(rec) = self.workspace.find_by_id(&id).cloned() else {
            return;
        };
        let is_managed = is_managed_path(&rec.path, managed_projects_dir().as_deref());
        let has_mcp_vault = shipapp_mcp::has_project_mcp_vault(&rec.path);
        self.proj_delete_files_on_disk = false;
        self.proj_delete_mcp_vault = has_mcp_vault;
        self.project_modal = Some(ProjectModalMode::ConfirmDeleteProject {
            id: rec.id,
            app_name: rec.app_name,
            is_managed,
            has_mcp_vault,
        });
        cx.notify();
    }

    pub fn confirm_delete_project_action(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(ProjectModalMode::ConfirmDeleteProject { id, .. }) = self.project_modal.clone()
        else {
            return;
        };
        let delete_files = self.proj_delete_files_on_disk;
        let delete_vault = self.proj_delete_mcp_vault;

        let active_norm = self
            .project_path
            .as_ref()
            .map(|p| std::fs::canonicalize(p).unwrap_or_else(|_| p.clone()));

        match self
            .workspace
            .remove_project_in_root(&id, delete_files, managed_projects_dir().as_deref())
        {
            Ok(removed) => {
                let removed_norm =
                    std::fs::canonicalize(&removed.path).unwrap_or_else(|_| removed.path.clone());
                let was_active = active_norm.as_ref().is_some_and(|p| *p == removed_norm);

                if delete_vault {
                    let key = shipapp_mcp::project_vault_key_for_path(&removed.path);
                    self.mcp_project_passphrases.remove(&key);
                    let _ = shipapp_mcp::delete_project_mcp_configs(&removed.path);
                }

                let _ = save_workspace(&self.workspace);
                self.project_modal = None;

                if was_active {
                    let fallback = self
                        .workspace
                        .sorted_projects()
                        .into_iter()
                        .find(|p| p.path.is_file())
                        .cloned();
                    self.reset_transient_project_state();
                    if let Some(next_rec) = fallback
                        && let Ok(next_proj) = load_project(&next_rec.path)
                    {
                        self.project = next_proj;
                        self.project_path = Some(next_rec.path.clone());
                        self.sync_workspace_for_current_project();
                    } else {
                        self.project = ShipProject::demo_project();
                        self.project_path = None;
                    }
                    self.sync_controls_from_model(window, cx);
                    self.reload_mcp_vault_for_active_project(window, cx);
                    self.refresh_validation(cx);
                    self.schedule_render_all(cx);
                }

                let msg = if delete_files {
                    format!(
                        "{} {}",
                        pick(self.ui_lang, "Deleted project", "Đã xóa dự án"),
                        removed.app_name
                    )
                } else {
                    format!(
                        "{} {} ({})",
                        pick(self.ui_lang, "Removed", "Đã gỡ"),
                        removed.app_name,
                        pick(self.ui_lang, "files kept on disk", "giữ nguyên tệp trên đĩa")
                    )
                };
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

    pub fn relink_project_action(
        &mut self,
        id: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let prompt = pick(
            self.ui_lang,
            "Locate moved .shipapp.json project file",
            "Chọn vị trí mới của tệp dự án .shipapp.json",
        );
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(prompt.into()),
        });
        let win_handle = window.window_handle();
        let lang = self.ui_lang;
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await
                && let Some(new_path) = paths.into_iter().next()
            {
                let _ = this.update(cx, |view, cx| {
                    match view.workspace.relink_project_path(&id, &new_path) {
                        Ok((rec, proj)) => {
                            let _ = save_workspace(&view.workspace);
                            view.autosave_current_if_dirty();
                            view.reset_transient_project_state();
                            view.project = proj;
                            view.project_path = Some(rec.path.clone());
                            let _ = win_handle.update(cx, |_, window, cx| {
                                view.sync_controls_from_model(window, cx);
                                view.reload_mcp_vault_for_active_project(window, cx);
                                let msg = format!(
                                    "{} {}",
                                    pick(lang, "Relinked project", "Đã trỏ lại dự án"),
                                    rec.app_name
                                );
                                view.project_mgr_error = None;
                                view.project_mgr_status = Some(msg.clone());
                                window.push_notification(Notification::success(msg), cx);
                            });
                            view.refresh_validation(cx);
                            view.schedule_render_all(cx);
                        }
                        Err(err) => {
                            let msg = format!("{err}");
                            view.project_mgr_error = Some(msg.clone());
                            let _ = win_handle.update(cx, |_, window, cx| {
                                window.push_notification(error_notification(msg, lang), cx);
                            });
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub fn prune_missing_projects_action(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let removed = self.workspace.prune_missing_projects();
        let _ = save_workspace(&self.workspace);
        let msg = if removed > 0 {
            format!(
                "{} {removed} {}",
                pick(self.ui_lang, "Cleaned up", "Đã dọn"),
                pick(
                    self.ui_lang,
                    "missing project entries.",
                    "mục dự án bị mất tệp."
                )
            )
        } else {
            pick(
                self.ui_lang,
                "All workspace project files are intact.",
                "Tất cả tệp dự án đều tồn tại.",
            )
            .to_string()
        };
        self.project_mgr_status = Some(msg.clone());
        window.push_notification(Notification::success(msg), cx);
        cx.notify();
    }

    pub fn apply_project_platform_preset_action(
        &mut self,
        preset: ProjectPlatformPreset,
        cx: &mut Context<Self>,
    ) {
        if self.project.target_platforms == preset {
            return;
        }
        self.record_undo();
        self.project.apply_platform_preset(preset);
        self.mark_dirty(cx);
        if self.project_path.is_some() {
            self.sync_workspace_for_current_project();
        }
        self.schedule_render_all(cx);
    }

    pub fn toggle_pin_workspace_project(&mut self, id: String, cx: &mut Context<Self>) {
        self.workspace.toggle_pin(&id);
        let _ = save_workspace(&self.workspace);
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

        let before = self.project.clone();
        match self
            .project
            .create_version(&ver, &build, &notes, clone_from.as_deref())
        {
            Ok(()) => {
                self.history.record_discrete(before);
                self.selected_slide = 0;
                self.selected_overlay = None;
                self.ver_show_create_panel = false;
                self.ver_editing_version = None;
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
        let before = self.project.clone();
        match self.project.switch_version(&version) {
            Ok(()) => {
                self.history.record_discrete(before);
                self.selected_slide = 0;
                self.selected_overlay = None;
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

    pub fn save_version_meta_action(
        &mut self,
        target_version: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let new_name = self
            .ver_edit_name_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        let build = self
            .ver_edit_build_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        let apple_id = opt_trimmed(self.ver_edit_apple_id_input.read(cx).value().to_string());
        let play_track = opt_trimmed(self.ver_edit_play_track_input.read(cx).value().to_string());
        let notes = self.ver_edit_notes_input.read(cx).value().to_string();

        let before = self.project.clone();
        let effective_ver = if !new_name.is_empty() && !new_name.eq_ignore_ascii_case(&target_version)
        {
            if let Err(err) = self.project.rename_version(&target_version, &new_name) {
                let msg = format!("{err}");
                self.project_mgr_error = Some(msg.clone());
                window.push_notification(error_notification(msg, self.ui_lang), cx);
                cx.notify();
                return;
            }
            new_name
        } else {
            target_version
        };

        match self.project.update_version_meta(
            &effective_ver,
            Some(&build),
            None,
            Some(&notes),
            Some(apple_id),
            Some(play_track),
        ) {
            Ok(()) => {
                self.history.record_discrete(before);
                self.ver_editing_version = Some(effective_ver.clone());
                self.persist_version_change(cx);
                self.sync_version_inputs(window, cx);
                let msg = format!(
                    "{} v{effective_ver}",
                    pick(self.ui_lang, "Saved metadata for", "Đã lưu thông tin cho")
                );
                self.project_mgr_error = None;
                self.project_mgr_status = Some(msg.clone());
                window.push_notification(Notification::success(msg), cx);
                cx.notify();
            }
            Err(err) => {
                self.project = before;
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
        let before = self.project.clone();
        match self
            .project
            .update_version_meta(&version, None, Some(status), None, None, None)
        {
            Ok(()) => {
                self.history.record_discrete(before);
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
        let before = self.project.clone();
        match self
            .project
            .duplicate_version(&source_version, &next_ver, &next_build)
        {
            Ok(()) => {
                self.history.record_discrete(before);
                self.selected_slide = 0;
                self.selected_overlay = None;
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

    pub fn open_delete_version_modal(&mut self, version: String, cx: &mut Context<Self>) {
        self.project_modal = Some(ProjectModalMode::ConfirmDeleteVersion { version });
        cx.notify();
    }

    pub fn confirm_delete_version_action(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(ProjectModalMode::ConfirmDeleteVersion { version }) = self.project_modal.clone()
        else {
            return;
        };
        let before = self.project.clone();
        match self.project.delete_version(&version) {
            Ok(()) => {
                self.history.record_discrete(before);
                self.selected_slide = 0;
                self.selected_overlay = None;
                if self
                    .ver_editing_version
                    .as_deref()
                    .is_some_and(|v| v.eq_ignore_ascii_case(&version))
                {
                    self.ver_editing_version = None;
                }
                self.project_modal = None;
                self.persist_version_change(cx);
                self.sync_controls_from_model(window, cx);
                self.refresh_validation(cx);
                self.schedule_render_all(cx);
                let msg = format!(
                    "{} v{version}",
                    pick(self.ui_lang, "Deleted version", "Đã xóa phiên bản")
                );
                self.project_mgr_error = None;
                self.project_mgr_status = Some(msg.clone());
                window.push_notification(Notification::success(msg), cx);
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
// Modal Renderer
// ---------------------------------------------------------------------------
fn render_project_modal(
    view: &ShipAppView,
    mode: ProjectModalMode,
    cx: &mut Context<ShipAppView>,
) -> impl IntoElement {
    let t = cx.theme();
    let dark = view.dark_mode;
    let lang = view.ui_lang;
    let border_col = t.border;
    let fg_col = t.foreground;
    let muted_fg = t.muted_foreground;
    let card_bg = t.background;
    let sec_bg = t.secondary;

    let card = match mode {
        ProjectModalMode::CreateProject => {
            let typed_name = view.proj_new_name_input.read(cx).value().trim().to_string();
            let typed_bundle = view.proj_new_bundle_input.read(cx).value().trim().to_string();
            let suggested_bundle = if typed_name.is_empty() {
                "com.example.myapp".to_string()
            } else {
                suggest_bundle_id(&typed_name)
            };
            let bundle_warning = !typed_bundle.is_empty() && !is_valid_bundle_id(&typed_bundle);
            let custom_dir_display = view.proj_new_custom_dir.as_ref().map(|p| p.display().to_string());
            let open_after = view.proj_new_open_after_create;
            let show_all_locales = view.proj_new_show_all_locales;

            let platform_chips = ProjectPlatformPreset::ALL
                .iter()
                .map(|&preset| {
                    let active = view.proj_new_platforms == preset;
                    pill_chip(
                        format!("modal-proj-plat-{:?}", preset),
                        preset.label(lang),
                        active,
                        dark,
                        cx,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.proj_new_platforms = preset;
                        cx.notify();
                    }))
                })
                .collect::<Vec<_>>();

            let init_chips = ProjectInitTemplate::ALL
                .iter()
                .map(|&tpl| {
                    let active = view.proj_new_template == tpl;
                    pill_chip(
                        format!("modal-proj-tpl-{:?}", tpl),
                        tpl.label(lang),
                        active,
                        dark,
                        cx,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.proj_new_template = tpl;
                        cx.notify();
                    }))
                })
                .collect::<Vec<_>>();

            let locale_chips = if show_all_locales {
                POPULAR_STORE_LOCALES
                    .iter()
                    .map(|spec| {
                        let active = view.proj_new_locale == spec.code;
                        let code_s = spec.code.to_string();
                        pill_chip(
                            format!("modal-proj-loc-{}", spec.code),
                            format!("{} ({})", spec.native_name, spec.code),
                            active,
                            dark,
                            cx,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.proj_new_locale = code_s.clone();
                            cx.notify();
                        }))
                    })
                    .collect::<Vec<_>>()
            } else {
                QUICK_NEW_PROJECT_LOCALES
                    .iter()
                    .map(|&(code, short)| {
                        let active = view.proj_new_locale == code;
                        let code_s = code.to_string();
                        pill_chip(
                            format!("modal-proj-loc-{code}"),
                            short,
                            active,
                            dark,
                            cx,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.proj_new_locale = code_s.clone();
                            cx.notify();
                        }))
                    })
                    .collect::<Vec<_>>()
            };

            let toggle_locales_label = if show_all_locales {
                pick(lang, "Compact (6)", "Thu gọn (6)")
            } else {
                pick(lang, "All 32+ Locales", "Xem cả 32+ ngôn ngữ")
            };
            let is_managed_dest = custom_dir_display.is_none();

            div()
                .id("modal-card-create-project")
                .w(px(580.0))
                .max_h(px(720.0))
                .overflow_y_scroll()
                .rounded_xl()
                .border_1()
                .border_color(border_col)
                .bg(card_bg)
                .shadow_lg()
                .p_5()
                .flex()
                .flex_col()
                .gap_3()
                .on_click(cx.listener(|_, _, _, cx| {
                    cx.stop_propagation();
                }))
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
                                .child(ui_icon("icons/folder-plus.svg", 18.0, accent_violet()))
                                .child(
                                    div()
                                        .text_base()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(fg_col)
                                        .child(pick(lang, "Create New Project", "Tạo dự án mới")),
                                ),
                        )
                        .child(
                            div()
                                .id("modal-close-create")
                                .cursor_pointer()
                                .p_1()
                                .rounded_md()
                                .hover(|s| s.bg(sec_bg))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.project_modal = None;
                                    cx.notify();
                                }))
                                .child(ui_icon("icons/x.svg", 16.0, muted_fg)),
                        ),
                )
                .when_some(view.project_mgr_error.clone(), |d, err| {
                    d.child(error_banner("modal-create-err", err, lang, None))
                })
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(field_label(pick(lang, "App Name *", "Tên ứng dụng *"), cx))
                        .child(Input::new(&view.proj_new_name_input).small()),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(field_label("Bundle / Package ID", cx))
                                .child(
                                    div()
                                        .text_size(px(10.0))
                                        .text_color(muted_fg)
                                        .child(format!(
                                            "{} {suggested_bundle}",
                                            pick(lang, "Auto if empty:", "Tự gợi ý nếu trống:")
                                        )),
                                ),
                        )
                        .child(Input::new(&view.proj_new_bundle_input).small())
                        .when(bundle_warning, |d| {
                            d.child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_1()
                                    .text_size(px(10.5))
                                    .text_color(rgb(0xfbbf24))
                                    .child(ui_icon(
                                        "icons/triangle-alert.svg",
                                        11.0,
                                        rgb(0xfbbf24).into(),
                                    ))
                                    .child(pick(
                                        lang,
                                        "Recommended reverse-DNS format, e.g. com.company.app",
                                        "Nên dùng dạng reverse-DNS, ví dụ: com.company.app",
                                    )),
                            )
                        }),
                )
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
                                .child(field_label(pick(lang, "Initial Version", "Phiên bản đầu"), cx))
                                .child(Input::new(&view.proj_new_ver_input).small()),
                        )
                        .child(
                            div()
                                .w(px(110.0))
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(field_label("Build", cx))
                                .child(Input::new(&view.proj_new_build_input).small()),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(field_label(pick(lang, "Target Platforms", "Nền tảng phát hành"), cx))
                        .child(div().flex().flex_wrap().gap_1p5().children(platform_chips)),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(field_label(pick(lang, "Starting Content", "Nội dung khởi tạo"), cx))
                        .child(div().flex().flex_wrap().gap_1p5().children(init_chips)),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(field_label(
                                    pick(lang, "Primary Store Locale", "Ngôn ngữ chính"),
                                    cx,
                                ))
                                .child(
                                    div()
                                        .id("modal-toggle-locales")
                                        .cursor_pointer()
                                        .text_size(px(10.5))
                                        .text_color(accent_violet_text(dark))
                                        .font_weight(FontWeight::MEDIUM)
                                        .hover(|s| s.opacity(0.8))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.proj_new_show_all_locales =
                                                !this.proj_new_show_all_locales;
                                            cx.notify();
                                        }))
                                        .child(toggle_locales_label),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .gap_1()
                                .max_h(if show_all_locales { px(110.0) } else { px(60.0) })
                                .id("modal-locales-wrap")
                                .when(show_all_locales, |d| d.overflow_y_scroll())
                                .children(locale_chips),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1p5()
                        .child(field_label(pick(lang, "Storage Location", "Vị trí lưu dự án"), cx))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_1p5()
                                .flex_wrap()
                                .child(
                                    pill_chip(
                                        "modal-loc-managed",
                                        pick(lang, "Managed Workspace", "Workspace mặc định"),
                                        is_managed_dest,
                                        dark,
                                        cx,
                                    )
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.proj_new_custom_dir = None;
                                        cx.notify();
                                    })),
                                )
                                .child(
                                    Button::new("modal-loc-custom")
                                        .outline()
                                        .xsmall()
                                        .label(pick(lang, "Choose Folder…", "Chọn thư mục riêng…"))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.pick_new_project_custom_dir(cx);
                                        })),
                                ),
                        )
                        .when_some(custom_dir_display, |d, path_s| {
                            d.child(
                                div()
                                    .px_2()
                                    .py_1()
                                    .rounded_md()
                                    .border_1()
                                    .border_color(border_col)
                                    .bg(sec_bg.opacity(0.35))
                                    .text_size(px(10.5))
                                    .text_color(muted_fg)
                                    .truncate()
                                    .child(path_s),
                            )
                        }),
                )
                .child(
                    checkbox_row(
                        "modal-chk-open-after",
                        open_after,
                        pick(
                            lang,
                            "Open Screenshots editor immediately after creating",
                            "Mở ngay trình thiết kế Ảnh chụp sau khi tạo",
                        ),
                        None,
                        dark,
                        cx,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.proj_new_open_after_create = !this.proj_new_open_after_create;
                        cx.notify();
                    })),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_end()
                        .gap_2()
                        .pt_1()
                        .child(
                            Button::new("modal-btn-cancel-create")
                                .outline()
                                .small()
                                .label(pick(lang, "Cancel", "Hủy"))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.project_modal = None;
                                    cx.notify();
                                })),
                        )
                        .child(
                            Button::new("modal-btn-submit-create")
                                .primary()
                                .small()
                                .label(pick(lang, "Create Project", "Tạo dự án"))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.create_managed_project_action(window, cx);
                                })),
                        ),
                )
        }
        ProjectModalMode::DuplicateProject { source_name, .. } => div()
            .id("modal-card-dup-project")
            .w(px(460.0))
            .rounded_xl()
            .border_1()
            .border_color(border_col)
            .bg(card_bg)
            .shadow_lg()
            .p_5()
            .flex()
            .flex_col()
            .gap_3()
            .on_click(cx.listener(|_, _, _, cx| {
                cx.stop_propagation();
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(ui_icon("icons/copy.svg", 16.0, accent_violet()))
                            .child(
                                div()
                                    .text_base()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(fg_col)
                                    .child(pick(lang, "Duplicate Project", "Nhân bản dự án")),
                            ),
                    )
                    .child(
                        div()
                            .id("modal-close-dup")
                            .cursor_pointer()
                            .p_1()
                            .rounded_md()
                            .hover(|s| s.bg(sec_bg))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.project_modal = None;
                                cx.notify();
                            }))
                            .child(ui_icon("icons/x.svg", 16.0, muted_fg)),
                    ),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(muted_fg)
                    .child(format!(
                        "{} \"{source_name}\". {}",
                        pick(lang, "Cloning from", "Sao chép từ"),
                        pick(
                            lang,
                            "Assets in managed folders are copied automatically.",
                            "Ảnh và tài nguyên trong thư mục quản lý sẽ được sao chép kèm."
                        )
                    )),
            )
            .when_some(view.project_mgr_error.clone(), |d, err| {
                d.child(error_banner("modal-dup-err", err, lang, None))
            })
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(field_label(pick(lang, "New App Name", "Tên ứng dụng mới"), cx))
                    .child(Input::new(&view.proj_dup_name_input).small()),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(field_label(
                        pick(lang, "New Bundle / Package ID", "Bundle / Package ID mới"),
                        cx,
                    ))
                    .child(Input::new(&view.proj_dup_bundle_input).small()),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap_2()
                    .pt_1()
                    .child(
                        Button::new("modal-btn-cancel-dup")
                            .outline()
                            .small()
                            .label(pick(lang, "Cancel", "Hủy"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.project_modal = None;
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("modal-btn-submit-dup")
                            .primary()
                            .small()
                            .label(pick(lang, "Duplicate & Open", "Nhân bản & Mở"))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.confirm_duplicate_project_action(window, cx);
                            })),
                    ),
            ),
        ProjectModalMode::ConfirmDeleteProject {
            app_name,
            is_managed,
            has_mcp_vault,
            ..
        } => {
            let del_files = view.proj_delete_files_on_disk;
            let del_vault = view.proj_delete_mcp_vault;
            let files_sub = if is_managed {
                pick(
                    lang,
                    "Deletes the managed project folder and its files permanently.",
                    "Xóa vĩnh viễn thư mục dự án trong Workspace và các tệp bên trong.",
                )
            } else {
                pick(
                    lang,
                    "Deletes only the .shipapp.json file (keeps other files in your external folder intact).",
                    "Chỉ xóa tệp .shipapp.json (giữ nguyên các tệp khác trong thư mục ngoài).",
                )
            };

            div()
                .id("modal-card-del-project")
                .w(px(470.0))
                .rounded_xl()
                .border_1()
                .border_color(rgba(0xef444466))
                .bg(card_bg)
                .shadow_lg()
                .p_5()
                .flex()
                .flex_col()
                .gap_3()
                .on_click(cx.listener(|_, _, _, cx| {
                    cx.stop_propagation();
                }))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(ui_icon("icons/trash.svg", 16.0, rgb(0xf87171).into()))
                                .child(
                                    div()
                                        .text_base()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(fg_col)
                                        .child(pick(
                                            lang,
                                            "Remove / Delete Project",
                                            "Gỡ / Xóa dự án",
                                        )),
                                ),
                        )
                        .child(
                            div()
                                .id("modal-close-del")
                                .cursor_pointer()
                                .p_1()
                                .rounded_md()
                                .hover(|s| s.bg(sec_bg))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.project_modal = None;
                                    cx.notify();
                                }))
                                .child(ui_icon("icons/x.svg", 16.0, muted_fg)),
                        ),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(fg_col.opacity(0.9))
                        .child(format!(
                            "{} \"{app_name}\" {}",
                            pick(lang, "Remove", "Gỡ dự án"),
                            pick(
                                lang,
                                "from your workspace list?",
                                "khỏi danh sách Workspace?"
                            )
                        )),
                )
                .child(
                    checkbox_row(
                        "modal-chk-del-files",
                        del_files,
                        pick(
                            lang,
                            "Also delete project files on disk",
                            "Đồng thời xóa tệp dự án trên ổ đĩa",
                        ),
                        Some(files_sub.to_string()),
                        dark,
                        cx,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.proj_delete_files_on_disk = !this.proj_delete_files_on_disk;
                        cx.notify();
                    })),
                )
                .when(has_mcp_vault, |d| {
                    d.child(
                        checkbox_row(
                            "modal-chk-del-vault",
                            del_vault,
                            pick(
                                lang,
                                "Delete encrypted MCP Vault keys for this project",
                                "Xóa luôn Vault Key MCP mã hóa của dự án này",
                            ),
                            Some(
                                pick(
                                    lang,
                                    "Removes the isolated per-project key file from ~/.config/shipapp/project_vaults/.",
                                    "Xóa tệp key riêng đã mã hóa trong thư mục cấu hình project_vaults.",
                                )
                                .to_string(),
                            ),
                            dark,
                            cx,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.proj_delete_mcp_vault = !this.proj_delete_mcp_vault;
                            cx.notify();
                        })),
                    )
                })
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_end()
                        .gap_2()
                        .pt_1()
                        .child(
                            Button::new("modal-btn-cancel-del")
                                .outline()
                                .small()
                                .label(pick(lang, "Cancel", "Hủy"))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.project_modal = None;
                                    cx.notify();
                                })),
                        )
                        .child(
                            danger_action_btn(
                                "modal-btn-confirm-del",
                                if del_files {
                                    pick(lang, "Delete Permanently", "Xóa vĩnh viễn")
                                } else {
                                    pick(lang, "Remove from List", "Gỡ khỏi danh sách")
                                },
                                false,
                            )
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.confirm_delete_project_action(window, cx);
                            })),
                        ),
                )
        }
        ProjectModalMode::ConfirmDeleteVersion { version } => div()
            .id("modal-card-del-ver")
            .w(px(420.0))
            .rounded_xl()
            .border_1()
            .border_color(rgba(0xef444466))
            .bg(card_bg)
            .shadow_lg()
            .p_5()
            .flex()
            .flex_col()
            .gap_3()
            .on_click(cx.listener(|_, _, _, cx| {
                cx.stop_propagation();
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(ui_icon("icons/trash.svg", 16.0, rgb(0xf87171).into()))
                            .child(
                                div()
                                    .text_base()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(fg_col)
                                    .child(format!(
                                        "{} v{version}?",
                                        pick(lang, "Delete version", "Xóa phiên bản")
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .id("modal-close-del-ver")
                            .cursor_pointer()
                            .p_1()
                            .rounded_md()
                            .hover(|s| s.bg(sec_bg))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.project_modal = None;
                                cx.notify();
                            }))
                            .child(ui_icon("icons/x.svg", 16.0, muted_fg)),
                    ),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(muted_fg)
                    .child(pick(
                        lang,
                        "This removes the version snapshot (slides, localized copy, and SEO metadata) from this project.",
                        "Hành động này sẽ xóa snapshot của phiên bản (slides, bản dịch và metadata SEO) khỏi dự án.",
                    )),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap_2()
                    .pt_1()
                    .child(
                        Button::new("modal-btn-cancel-del-ver")
                            .outline()
                            .small()
                            .label(pick(lang, "Cancel", "Hủy"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.project_modal = None;
                                cx.notify();
                            })),
                    )
                    .child(
                        danger_action_btn(
                            "modal-btn-confirm-del-ver",
                            pick(lang, "Delete Version", "Xóa phiên bản"),
                            false,
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.confirm_delete_version_action(window, cx);
                        })),
                    ),
            ),
    };

    div()
        .id("projects-modal-backdrop")
        .absolute()
        .inset_0()
        .bg(rgba(0x020617aa))
        .flex()
        .items_center()
        .justify_center()
        .p_4()
        .on_click(cx.listener(|this, _, _, cx| {
            this.project_modal = None;
            cx.notify();
        }))
        .child(card)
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

    let total_projects = view.workspace.projects.len();
    let missing_count = view
        .workspace
        .projects
        .iter()
        .filter(|p| !p.is_file_present())
        .count();

    let filtered_projects = view
        .workspace
        .sorted_projects_by(view.project_sort_order)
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

    // Pre-collect sort pills
    let sort_specs: &[(ProjectSortOrder, &str, &str)] = &[
        (ProjectSortOrder::PinnedFirst, "Pinned", "Ghim"),
        (ProjectSortOrder::Recent, "Recent", "Gần đây"),
        (ProjectSortOrder::NameAsc, "A–Z", "A–Z"),
    ];
    let sort_pills = sort_specs
        .iter()
        .map(|&(order, en, vi)| {
            let active = view.project_sort_order == order;
            pill_chip(
                format!("proj-sort-{order:?}"),
                pick(lang, en, vi),
                active,
                dark,
                cx,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.project_sort_order = order;
                cx.notify();
            }))
        })
        .collect::<Vec<_>>();

    // Pre-collect left sidebar project cards
    let project_cards = filtered_projects
        .into_iter()
        .map(|rec| {
            let is_missing = !rec.is_file_present();
            let rec_norm = std::fs::canonicalize(&rec.path).unwrap_or_else(|_| rec.path.clone());
            let is_active = active_path_norm
                .as_ref()
                .is_some_and(|cur| *cur == rec_norm);
            let dot_hex = HexColor::from_hex(&rec.accent_hex)
                .map(|c| c.to_u32())
                .unwrap_or(0x7c3aed);
            let has_proj_key = !is_missing && shipapp_mcp::has_project_encrypted_vault(&rec.path);
            let (plat_bg, plat_fg) = platform_badge_colors(rec.platforms);

            let id_open = rec.id.clone();
            let id_pin = rec.id.clone();
            let id_dup = rec.id.clone();
            let id_rm = rec.id.clone();
            let id_relink = rec.id.clone();

            div()
                .id(format!("proj-card-{}", rec.id))
                .cursor_pointer()
                .p_2p5()
                .rounded_lg()
                .border_1()
                .border_color(if is_active {
                    accent_violet()
                } else if is_missing {
                    rgba(0xef444466).into()
                } else {
                    border_col
                })
                .bg(if is_active {
                    accent_violet_soft(dark)
                } else if is_missing {
                    rgba(0xef44440d).into()
                } else {
                    sec_bg.opacity(0.24)
                })
                .hover(|s| {
                    s.border_color(if is_missing {
                        rgb(0xf87171).into()
                    } else {
                        accent_violet().opacity(0.7)
                    })
                })
                .on_click(cx.listener(move |this, _, window, cx| {
                    if !is_missing {
                        this.switch_to_project_by_id(id_open.clone(), window, cx);
                    }
                }))
                .flex()
                .flex_col()
                .gap_1p5()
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
                                        .size(px(9.0))
                                        .rounded_full()
                                        .flex_shrink_0()
                                        .bg(if is_missing {
                                            rgb(0xef4444)
                                        } else {
                                            rgb(dot_hex)
                                        }),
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
                                .when(is_missing, |r| {
                                    r.child(badge_tag(
                                        "MISSING",
                                        rgba(0xef44442e).into(),
                                        rgb(0xf87171).into(),
                                    ))
                                })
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
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_1p5()
                        .child(
                            div()
                                .text_size(px(10.5))
                                .text_color(if is_missing {
                                    rgb(0xfca5a5).into()
                                } else {
                                    muted_fg
                                })
                                .truncate()
                                .child(if rec.bundle_id.is_empty() {
                                    rec.path.display().to_string()
                                } else {
                                    rec.bundle_id.clone()
                                }),
                        )
                        .child(badge_tag(rec.platforms.short_badge(), plat_bg, plat_fg)),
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
                                .when(is_missing, |r| {
                                    r.child(
                                        Button::new(format!("btn-proj-relink-{}", rec.id))
                                            .outline()
                                            .xsmall()
                                            .label(pick(lang, "Relink…", "Trỏ lại…"))
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                cx.stop_propagation();
                                                this.relink_project_action(
                                                    id_relink.clone(),
                                                    window,
                                                    cx,
                                                );
                                            })),
                                    )
                                })
                                .when(!is_missing, |r| {
                                    r.child(
                                        Button::new(format!("btn-proj-pin-{}", rec.id))
                                            .outline()
                                            .xsmall()
                                            .label(if rec.pinned {
                                                pick(lang, "Unpin", "Bỏ ghim")
                                            } else {
                                                pick(lang, "Pin", "Ghim")
                                            })
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                cx.stop_propagation();
                                                this.toggle_pin_workspace_project(
                                                    id_pin.clone(),
                                                    cx,
                                                );
                                            })),
                                    )
                                    .child(
                                        Button::new(format!("btn-proj-dup-{}", rec.id))
                                            .outline()
                                            .xsmall()
                                            .label(pick(lang, "Dup", "Sao"))
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                cx.stop_propagation();
                                                this.open_duplicate_project_modal(
                                                    id_dup.clone(),
                                                    window,
                                                    cx,
                                                );
                                            })),
                                    )
                                })
                                .child(
                                    Button::new(format!("btn-proj-rm-{}", rec.id))
                                        .outline()
                                        .xsmall()
                                        .label("×")
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            cx.stop_propagation();
                                            this.open_delete_project_modal(id_rm.clone(), cx);
                                        })),
                                ),
                        ),
                )
        })
        .collect::<Vec<_>>();

    // Left Sidebar
    let left_col = div()
        .id("projects-left-panel")
        .w(px(330.0))
        .flex_shrink_0()
        .h_full()
        .border_r_1()
        .border_color(border_col)
        .bg(t.sidebar)
        .p_3()
        .flex()
        .flex_col()
        .gap_2p5()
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
                        .child(ui_icon("icons/folders.svg", 16.0, accent_violet()))
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::BOLD)
                                .text_color(fg_col)
                                .truncate()
                                .child(format!(
                                    "{} ({total_projects})",
                                    pick(lang, "Projects", "Dự án")
                                )),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .flex_shrink_0()
                        .child(
                            Button::new("btn-proj-new-modal")
                                .primary()
                                .xsmall()
                                .label(pick(lang, "+ New", "+ Mới"))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.open_create_project_modal(window, cx);
                                })),
                        )
                        .child(
                            Button::new("btn-proj-import")
                                .outline()
                                .xsmall()
                                .label(pick(lang, "Open…", "Mở…"))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.action_open_project(window, cx);
                                })),
                        ),
                ),
        )
        .child(Input::new(&view.proj_search_input).small())
        .child(
            div()
                .flex()
                .items_center()
                .gap_1()
                .flex_wrap()
                .children(sort_pills),
        )
        .when(missing_count > 0, |d| {
            d.child(
                div()
                    .px_2p5()
                    .py_1p5()
                    .rounded_lg()
                    .border_1()
                    .border_color(rgba(0xf59e0b55))
                    .bg(rgba(0xf59e0b16))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .min_w_0()
                            .child(ui_icon(
                                "icons/triangle-alert.svg",
                                12.0,
                                rgb(0xfbbf24).into(),
                            ))
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(rgb(0xfcd34d))
                                    .truncate()
                                    .child(format!(
                                        "{missing_count} {}",
                                        pick(lang, "file(s) missing", "dự án mất tệp")
                                    )),
                            ),
                    )
                    .child(
                        Button::new("btn-proj-prune")
                            .outline()
                            .xsmall()
                            .label(pick(lang, "Clean up", "Dọn dẹp"))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.prune_missing_projects_action(window, cx);
                            })),
                    ),
            )
        })
        .child(
            div()
                .id("projects-list-scroll")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .gap_2()
                .when(project_cards.is_empty(), |d| {
                    d.child(
                        div()
                            .p_4()
                            .rounded_lg()
                            .border_1()
                            .border_color(border_col)
                            .bg(sec_bg.opacity(0.18))
                            .flex()
                            .flex_col()
                            .gap_2p5()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(muted_fg)
                                    .child(if total_projects == 0 {
                                        pick(
                                            lang,
                                            "No saved projects yet. Create your first project or open an existing .shipapp.json file.",
                                            "Chưa có dự án nào được lưu. Tạo dự án đầu tiên hoặc mở tệp .shipapp.json sẵn có.",
                                        )
                                    } else {
                                        pick(
                                            lang,
                                            "No projects match your search query.",
                                            "Không có dự án nào khớp từ khóa tìm kiếm.",
                                        )
                                    }),
                            )
                            .when(total_projects == 0, |e| {
                                e.child(
                                    div()
                                        .flex()
                                        .gap_1p5()
                                        .flex_wrap()
                                        .child(
                                            Button::new("btn-empty-create")
                                                .primary()
                                                .xsmall()
                                                .label(pick(
                                                    lang,
                                                    "+ Create First Project",
                                                    "+ Tạo dự án đầu tiên",
                                                ))
                                                .on_click(cx.listener(|this, _, window, cx| {
                                                    this.open_create_project_modal(window, cx);
                                                })),
                                        )
                                        .child(
                                            Button::new("btn-empty-open")
                                                .outline()
                                                .xsmall()
                                                .label(pick(lang, "Open File…", "Mở tệp…"))
                                                .on_click(cx.listener(|this, _, window, cx| {
                                                    this.action_open_project(window, cx);
                                                })),
                                        ),
                                )
                            }),
                    )
                })
                .children(project_cards),
        );

    // ------------------------------------------------------------------
    // Active Project Common Metadata
    // ------------------------------------------------------------------
    let active_ver = view.project.app_version.clone();
    let active_build = view.project.build_number.clone();
    let active_status = view
        .project
        .active_version_entry()
        .map(|v| v.status)
        .unwrap_or(ReleaseStatus::Draft);
    let (act_st_bg, act_st_fg) = status_badge_colors(active_status);
    let (act_pl_bg, act_pl_fg) = platform_badge_colors(view.project.target_platforms);
    let is_scratch = view.project_path.is_none();
    let active_ws_record = active_path_norm
        .as_ref()
        .and_then(|cp| view.workspace.find_by_path(cp))
        .cloned();
    let proj_path_txt = view
        .project_path
        .as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| {
            pick(
                lang,
                "Unsaved scratch project — save to Workspace or pick a file.",
                "Dự án tạm chưa lưu — hãy lưu vào Workspace hoặc chọn nơi lưu tệp.",
            )
            .to_string()
        });
    let active_bundle_txt = if view.project.bundle_id.trim().is_empty() {
        pick(lang, "No bundle ID set", "Chưa đặt Bundle ID").to_string()
    } else {
        view.project.bundle_id.clone()
    };

    // Sub-tab body content
    let detail_body = match view.project_detail_tab {
        ProjectDetailTab::Overview => {
            let ver_count = view.project.versions.len();
            let slide_count = view.project.slides.len();
            let loc_count = view.project.locales.len();
            let seo_count = view.project.store_listings.len();
            let val_err = view.validation.error_count();
            let val_warn = view.validation.warning_count();
            let has_proj_vault = view.mcp_has_project_vault;
            let mcp_key_label = if has_proj_vault {
                pick(lang, "Dedicated Vault", "Vault Key riêng")
            } else if view.mcp_vault_status != shipapp_mcp::VaultStatusKind::None {
                pick(lang, "Inherits Global", "Dùng Global Vault")
            } else {
                pick(lang, "Not Configured", "Chưa cấu hình")
            };
            let mcp_key_color = if has_proj_vault {
                rgb(0x34d399)
            } else if view.mcp_vault_status != shipapp_mcp::VaultStatusKind::None {
                rgb(0x60a5fa)
            } else {
                rgb(0xfbbf24)
            };

            let active_bundle_invalid = !view.project.bundle_id.trim().is_empty()
                && !is_valid_bundle_id(&view.project.bundle_id);

            let plat_chips = ProjectPlatformPreset::ALL
                .iter()
                .map(|&preset| {
                    let active = view.project.target_platforms == preset;
                    pill_chip(
                        format!("ov-plat-{preset:?}"),
                        preset.label(lang),
                        active,
                        dark,
                        cx,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.apply_project_platform_preset_action(preset, cx);
                    }))
                })
                .collect::<Vec<_>>();

            let cur_path_for_reveal = view.project_path.clone();
            let cur_path_for_copy = view.project_path.clone();
            let ws_rec_id_pin = active_ws_record.as_ref().map(|r| r.id.clone());
            let ws_rec_pinned = active_ws_record.as_ref().is_some_and(|r| r.pinned);
            let ws_rec_id_dup = active_ws_record.as_ref().map(|r| r.id.clone());
            let ws_rec_id_del = active_ws_record.as_ref().map(|r| r.id.clone());

            div()
                .flex()
                .flex_col()
                .gap_3p5()
                // 4 KPI Summary Tiles
                .child(
                    div()
                        .flex()
                        .gap_2p5()
                        .flex_wrap()
                        .child(
                            div()
                                .id("kpi-versions")
                                .flex_1()
                                .min_w(px(150.0))
                                .cursor_pointer()
                                .p_3()
                                .rounded_xl()
                                .border_1()
                                .border_color(border_col)
                                .bg(sec_bg.opacity(0.24))
                                .hover(|s| s.border_color(accent_violet().opacity(0.7)))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.project_detail_tab = ProjectDetailTab::Versions;
                                    cx.notify();
                                }))
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_1p5()
                                        .text_size(px(10.5))
                                        .text_color(muted_fg)
                                        .child(ui_icon("icons/git-branch.svg", 12.0, muted_fg))
                                        .child(pick(lang, "Versions", "Phiên bản")),
                                )
                                .child(
                                    div()
                                        .text_lg()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(fg_col)
                                        .child(format!("{ver_count}")),
                                )
                                .child(
                                    div()
                                        .text_size(px(10.5))
                                        .text_color(muted_fg)
                                        .child(format!("v{active_ver} • b{active_build}")),
                                ),
                        )
                        .child(
                            div()
                                .id("kpi-content")
                                .flex_1()
                                .min_w(px(150.0))
                                .cursor_pointer()
                                .p_3()
                                .rounded_xl()
                                .border_1()
                                .border_color(border_col)
                                .bg(sec_bg.opacity(0.24))
                                .hover(|s| s.border_color(accent_violet().opacity(0.7)))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.active_tab = ActiveTab::Screenshots;
                                    cx.notify();
                                }))
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_1p5()
                                        .text_size(px(10.5))
                                        .text_color(muted_fg)
                                        .child(ui_icon("icons/layers.svg", 12.0, muted_fg))
                                        .child(pick(lang, "Content", "Nội dung")),
                                )
                                .child(
                                    div()
                                        .text_lg()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(fg_col)
                                        .child(format!("{slide_count} slides")),
                                )
                                .child(
                                    div()
                                        .text_size(px(10.5))
                                        .text_color(muted_fg)
                                        .child(format!("{loc_count} loc • {seo_count} SEO")),
                                ),
                        )
                        .child(
                            div()
                                .id("kpi-compliance")
                                .flex_1()
                                .min_w(px(150.0))
                                .cursor_pointer()
                                .p_3()
                                .rounded_xl()
                                .border_1()
                                .border_color(border_col)
                                .bg(sec_bg.opacity(0.24))
                                .hover(|s| s.border_color(accent_violet().opacity(0.7)))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.active_tab = ActiveTab::Export;
                                    this.export_sub_tab = ExportSubTab::ExportAndValidate;
                                    this.refresh_validation(cx);
                                    cx.notify();
                                }))
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_1p5()
                                        .text_size(px(10.5))
                                        .text_color(muted_fg)
                                        .child(ui_icon("icons/shield-check.svg", 12.0, muted_fg))
                                        .child(pick(lang, "Store Check", "Kiểm tra Store")),
                                )
                                .child(
                                    div()
                                        .text_lg()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(if val_err > 0 {
                                            rgb(0xf87171)
                                        } else if val_warn > 0 {
                                            rgb(0xfbbf24)
                                        } else {
                                            rgb(0x34d399)
                                        })
                                        .child(if val_err > 0 {
                                            format!(
                                                "{val_err} {}",
                                                pick(lang, "errors", "lỗi")
                                            )
                                        } else if val_warn > 0 {
                                            format!(
                                                "{val_warn} {}",
                                                pick(lang, "warnings", "cảnh báo")
                                            )
                                        } else {
                                            pick(lang, "Ready", "Sẵn sàng").to_string()
                                        }),
                                )
                                .child(
                                    div()
                                        .text_size(px(10.5))
                                        .text_color(muted_fg)
                                        .child(view.project.target_platforms.short_badge()),
                                ),
                        )
                        .child(
                            div()
                                .id("kpi-mcp-key")
                                .flex_1()
                                .min_w(px(150.0))
                                .cursor_pointer()
                                .p_3()
                                .rounded_xl()
                                .border_1()
                                .border_color(border_col)
                                .bg(sec_bg.opacity(0.24))
                                .hover(|s| s.border_color(accent_violet().opacity(0.7)))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.active_tab = ActiveTab::McpConfig;
                                    this.refresh_mcp_auth_status(cx);
                                    cx.notify();
                                }))
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_1p5()
                                        .text_size(px(10.5))
                                        .text_color(muted_fg)
                                        .child(ui_icon("icons/key-round.svg", 12.0, muted_fg))
                                        .child(pick(lang, "MCP Keys", "Bảo mật Key MCP")),
                                )
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(mcp_key_color)
                                        .child(mcp_key_label),
                                )
                                .child(
                                    div()
                                        .text_size(px(10.5))
                                        .text_color(muted_fg)
                                        .child(pick(
                                            lang,
                                            "Click to manage keys",
                                            "Nhấn để cấu hình key",
                                        )),
                                ),
                        ),
                )
                // App Identity & Platforms Card
                .child(
                    section_card(cx)
                        .child(section_header(
                            "icons/settings.svg",
                            pick(
                                lang,
                                "App Identity & Target Platforms",
                                "Thông tin ứng dụng & Nền tảng",
                            ),
                            cx,
                        ))
                        .child(
                            div()
                                .flex()
                                .gap_3()
                                .flex_wrap()
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w(px(220.0))
                                        .flex()
                                        .flex_col()
                                        .gap_1()
                                        .child(field_label(pick(lang, "App Name", "Tên ứng dụng"), cx))
                                        .child(Input::new(&view.app_name_input).small()),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w(px(220.0))
                                        .flex()
                                        .flex_col()
                                        .gap_1()
                                        .child(field_label("Bundle / Package ID", cx))
                                        .child(Input::new(&view.bundle_id_input).small())
                                        .when(active_bundle_invalid, |d| {
                                            d.child(
                                                div()
                                                    .text_size(px(10.5))
                                                    .text_color(rgb(0xfbbf24))
                                                    .child(pick(
                                                        lang,
                                                        "Format hint: com.company.app",
                                                        "Gợi ý định dạng: com.company.app",
                                                    )),
                                            )
                                        }),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(field_label(
                                    pick(
                                        lang,
                                        "Target Platforms (adjusts validation rules & export defaults)",
                                        "Nền tảng mục tiêu (tự điều chỉnh kiểm tra & mặc định xuất)",
                                    ),
                                    cx,
                                ))
                                .child(div().flex().flex_wrap().gap_1p5().children(plat_chips)),
                        )
                        .child(div().h(px(1.0)).w_full().bg(border_col).my_1())
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_1p5()
                                .child(field_label(
                                    pick(lang, "Storage Location", "Đường dẫn lưu trữ"),
                                    cx,
                                ))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .gap_2()
                                        .flex_wrap()
                                        .p_2()
                                        .rounded_lg()
                                        .border_1()
                                        .border_color(border_col)
                                        .bg(sec_bg.opacity(0.28))
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w(px(180.0))
                                                .text_xs()
                                                .text_color(muted_fg)
                                                .truncate()
                                                .child(proj_path_txt.clone()),
                                        )
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .gap_1p5()
                                                .flex_shrink_0()
                                                .when_some(cur_path_for_reveal, |r, p| {
                                                    r.child(
                                                        Button::new("btn-ov-reveal")
                                                            .outline()
                                                            .xsmall()
                                                            .label(pick(
                                                                lang,
                                                                "Reveal Folder",
                                                                "Mở thư mục",
                                                            ))
                                                            .on_click(cx.listener(
                                                                move |_, _, _, cx| {
                                                                    if let Some(dir) = p.parent() {
                                                                        cx.reveal_path(dir);
                                                                    } else {
                                                                        cx.reveal_path(&p);
                                                                    }
                                                                },
                                                            )),
                                                    )
                                                })
                                                .when_some(cur_path_for_copy, |r, p| {
                                                    let p_str = p.display().to_string();
                                                    r.child(
                                                        Button::new("btn-ov-copy-path")
                                                            .outline()
                                                            .xsmall()
                                                            .label(pick(
                                                                lang,
                                                                "Copy Path",
                                                                "Sao chép đường dẫn",
                                                            ))
                                                            .on_click(cx.listener(
                                                                move |this, _, window, cx| {
                                                                    cx.write_to_clipboard(
                                                                        ClipboardItem::new_string(
                                                                            p_str.clone(),
                                                                        ),
                                                                    );
                                                                    window.push_notification(
                                                                        Notification::success(
                                                                            pick(
                                                                                this.ui_lang,
                                                                                "Path copied",
                                                                                "Đã sao chép đường dẫn",
                                                                            ),
                                                                        ),
                                                                        cx,
                                                                    );
                                                                },
                                                            )),
                                                    )
                                                })
                                                .child(
                                                    Button::new("btn-ov-save-as")
                                                        .outline()
                                                        .xsmall()
                                                        .label(pick(
                                                            lang,
                                                            "Save As…",
                                                            "Lưu thành tệp mới…",
                                                        ))
                                                        .on_click(cx.listener(
                                                            |this, _, window, cx| {
                                                                this.action_save_project_as(
                                                                    window, cx,
                                                                );
                                                            },
                                                        )),
                                                ),
                                        ),
                                ),
                        ),
                )
                // Project Administration Card
                .child(
                    section_card(cx)
                        .child(section_header(
                            "icons/sliders-horizontal.svg",
                            pick(lang, "Project Actions", "Quản trị dự án"),
                            cx,
                        ))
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
                                        .when_some(ws_rec_id_pin, |r, id_pin| {
                                            r.child(
                                                Button::new("btn-ov-pin")
                                                    .outline()
                                                    .small()
                                                    .label(if ws_rec_pinned {
                                                        pick(lang, "Unpin Project", "Bỏ ghim dự án")
                                                    } else {
                                                        pick(lang, "Pin Project", "Ghim dự án")
                                                    })
                                                    .on_click(cx.listener(move |this, _, _, cx| {
                                                        this.toggle_pin_workspace_project(
                                                            id_pin.clone(),
                                                            cx,
                                                        );
                                                    })),
                                            )
                                        })
                                        .when_some(ws_rec_id_dup, |r, id_dup| {
                                            r.child(
                                                Button::new("btn-ov-dup")
                                                    .outline()
                                                    .small()
                                                    .label(pick(
                                                        lang,
                                                        "Duplicate Project…",
                                                        "Nhân bản dự án…",
                                                    ))
                                                    .on_click(cx.listener(
                                                        move |this, _, window, cx| {
                                                            this.open_duplicate_project_modal(
                                                                id_dup.clone(),
                                                                window,
                                                                cx,
                                                            );
                                                        },
                                                    )),
                                            )
                                        }),
                                )
                                .when_some(ws_rec_id_del, |r, id_del| {
                                    r.child(
                                        danger_action_btn(
                                            "btn-ov-delete-proj",
                                            pick(
                                                lang,
                                                "Remove / Delete Project…",
                                                "Gỡ / Xóa dự án…",
                                            ),
                                            true,
                                        )
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.open_delete_project_modal(id_del.clone(), cx);
                                        })),
                                    )
                                }),
                        ),
                )
        }
        ProjectDetailTab::Versions => {
            let clone_chips = {
                let mut items = Vec::new();
                items.push(
                    pill_chip(
                        "ver-clone-current",
                        format!(
                            "{} (v{active_ver})",
                            pick(lang, "Clone Current", "Từ bản hiện tại")
                        ),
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
                    let is_editing = view
                        .ver_editing_version
                        .as_deref()
                        .is_some_and(|v| v.eq_ignore_ascii_case(&entry.version));
                    let (st_bg, st_fg) = status_badge_colors(entry.status);
                    let ver_switch = entry.version.clone();
                    let ver_clone = entry.version.clone();
                    let ver_del = entry.version.clone();
                    let ver_edit_toggle = entry.version.clone();
                    let ver_save = entry.version.clone();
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

                    let mut status_chips_opt = Some(status_chips);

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
                                        .flex_wrap()
                                        .when(!is_cur, |r| {
                                            r.child(
                                                Button::new(format!(
                                                    "btn-ver-sw-{}",
                                                    entry.version
                                                ))
                                                .primary()
                                                .xsmall()
                                                .label(pick(lang, "Switch", "Mở bản này"))
                                                .on_click(cx.listener(
                                                    move |this, _, window, cx| {
                                                        this.switch_app_version_action(
                                                            ver_switch.clone(),
                                                            window,
                                                            cx,
                                                        );
                                                    },
                                                )),
                                            )
                                        })
                                        .child(
                                            Button::new(format!("btn-ver-edit-{}", entry.version))
                                                .outline()
                                                .xsmall()
                                                .label(if is_editing {
                                                    pick(lang, "Close Edit", "Đóng sửa")
                                                } else {
                                                    pick(lang, "Edit", "Sửa")
                                                })
                                                .on_click(cx.listener(
                                                    move |this, _, window, cx| {
                                                        if is_editing {
                                                            this.ver_editing_version = None;
                                                        } else {
                                                            this.ver_editing_version =
                                                                Some(ver_edit_toggle.clone());
                                                            this.sync_version_editor_for(
                                                                &ver_edit_toggle,
                                                                window,
                                                                cx,
                                                            );
                                                        }
                                                        cx.notify();
                                                    },
                                                )),
                                        )
                                        .child(
                                            Button::new(format!(
                                                "btn-ver-clone-{}",
                                                entry.version
                                            ))
                                            .outline()
                                            .xsmall()
                                            .label(pick(lang, "Clone Next", "Nhân bản"))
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
                                                danger_action_btn(
                                                    format!("btn-ver-del-{}", entry.version),
                                                    pick(lang, "Delete", "Xóa"),
                                                    true,
                                                )
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.open_delete_version_modal(
                                                        ver_del.clone(),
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
                                .child(format!(
                                    "{slides_n} slides • {locales_n} locales • {listings_n} SEO listings"
                                ))
                                .when_some(entry.play_track.clone(), |r, trk| {
                                    r.child(format!("• Play: {trk}"))
                                })
                                .when_some(entry.apple_version_id.clone(), |r, aid| {
                                    r.child(format!("• Apple ID: {aid}"))
                                }),
                        )
                        .when(!is_editing && !entry.notes.trim().is_empty(), |c| {
                            c.child(
                                div()
                                    .text_xs()
                                    .text_color(fg_col.opacity(0.9))
                                    .child(entry.notes.clone()),
                            )
                        })
                        .when(!is_editing, |c| {
                            c.child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .gap_1()
                                    .children(status_chips_opt.take().unwrap_or_default()),
                            )
                        })
                        .when(is_editing, |c| {
                            c.child(
                                div()
                                    .mt_1()
                                    .pt_2p5()
                                    .border_t_1()
                                    .border_color(border_col)
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .child(
                                        div()
                                            .flex()
                                            .gap_2()
                                            .flex_wrap()
                                            .child(
                                                div()
                                                    .w(px(140.0))
                                                    .flex()
                                                    .flex_col()
                                                    .gap_1()
                                                    .child(field_label(
                                                        pick(lang, "Version Name", "Tên phiên bản"),
                                                        cx,
                                                    ))
                                                    .child(Input::new(&view.ver_edit_name_input).small()),
                                            )
                                            .child(
                                                div()
                                                    .w(px(95.0))
                                                    .flex()
                                                    .flex_col()
                                                    .gap_1()
                                                    .child(field_label("Build", cx))
                                                    .child(
                                                        Input::new(&view.ver_edit_build_input)
                                                            .small(),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .flex_1()
                                                    .min_w(px(160.0))
                                                    .flex()
                                                    .flex_col()
                                                    .gap_1()
                                                    .child(field_label(
                                                        pick(
                                                            lang,
                                                            "Google Play Track",
                                                            "Kênh Google Play",
                                                        ),
                                                        cx,
                                                    ))
                                                    .child(
                                                        Input::new(&view.ver_edit_play_track_input)
                                                            .small(),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap_1()
                                            .child(field_label(
                                                pick(
                                                    lang,
                                                    "Release Status",
                                                    "Trạng thái phát hành",
                                                ),
                                                cx,
                                            ))
                                            .child(
                                                div()
                                                    .flex()
                                                    .flex_wrap()
                                                    .gap_1()
                                                    .children(
                                                        status_chips_opt.take().unwrap_or_default(),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap_1()
                                            .child(field_label(
                                                pick(
                                                    lang,
                                                    "Linked Apple App Store Version ID",
                                                    "Apple Version ID liên kết (tự đồng bộ MCP)",
                                                ),
                                                cx,
                                            ))
                                            .child(Input::new(&view.ver_edit_apple_id_input).small()),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap_1()
                                            .child(field_label(
                                                pick(lang, "Version Notes", "Ghi chú phiên bản"),
                                                cx,
                                            ))
                                            .child(
                                                Textarea::new(&view.ver_edit_notes_input)
                                                    .small()
                                                    .h(px(64.0)),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .justify_end()
                                            .gap_2()
                                            .child(
                                                Button::new(format!(
                                                    "btn-ver-cancel-edit-{}",
                                                    entry.version
                                                ))
                                                .outline()
                                                .small()
                                                .label(pick(lang, "Close", "Đóng"))
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.ver_editing_version = None;
                                                    cx.notify();
                                                })),
                                            )
                                            .child(
                                                Button::new(format!(
                                                    "btn-ver-save-edit-{}",
                                                    entry.version
                                                ))
                                                .primary()
                                                .small()
                                                .label(pick(
                                                    lang,
                                                    "Save Changes",
                                                    "Lưu thay đổi",
                                                ))
                                                .on_click(cx.listener(
                                                    move |this, _, window, cx| {
                                                        this.save_version_meta_action(
                                                            ver_save.clone(),
                                                            window,
                                                            cx,
                                                        );
                                                    },
                                                )),
                                            ),
                                    ),
                            )
                        })
                })
                .collect::<Vec<_>>();

            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .child(section_header(
                            "icons/layers.svg",
                            format!(
                                "{} ({})",
                                pick(lang, "App Versions", "Tất cả phiên bản"),
                                view.project.versions.len()
                            ),
                            cx,
                        ))
                        .child(
                            Button::new("btn-toggle-ver-create")
                                .primary()
                                .small()
                                .label(if view.ver_show_create_panel {
                                    pick(lang, "Hide Form", "Ẩn form tạo")
                                } else {
                                    pick(lang, "+ New Version", "+ Tạo phiên bản mới")
                                })
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.ver_show_create_panel = !this.ver_show_create_panel;
                                    if this.ver_show_create_panel {
                                        this.sync_version_inputs(window, cx);
                                    }
                                    cx.notify();
                                })),
                        ),
                )
                .when(view.ver_show_create_panel, |d| {
                    d.child(
                        section_card(cx)
                            .border_color(accent_violet().opacity(0.65))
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
                                div()
                                    .flex()
                                    .justify_end()
                                    .gap_2()
                                    .child(
                                        Button::new("btn-ver-cancel-create")
                                            .outline()
                                            .small()
                                            .label(pick(lang, "Cancel", "Hủy"))
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.ver_show_create_panel = false;
                                                cx.notify();
                                            })),
                                    )
                                    .child(
                                        Button::new("btn-ver-create")
                                            .primary()
                                            .small()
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
                })
                .children(version_cards)
        }
    };

    // Right Column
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
        .gap_3p5()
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
        // Active Project Hero Card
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
                                    .child(badge_tag(active_status.label(lang), act_st_bg, act_st_fg))
                                    .child(badge_tag(
                                        view.project.target_platforms.short_badge(),
                                        act_pl_bg,
                                        act_pl_fg,
                                    ))
                                    .when(is_scratch, |r| {
                                        r.child(badge_tag(
                                            pick(lang, "SCRATCH", "CHƯA LƯU"),
                                            rgba(0xf59e0b26).into(),
                                            rgb(0xfbbf24).into(),
                                        ))
                                    })
                                    .when(!is_scratch && view.dirty, |r| {
                                        r.child(badge_tag(
                                            pick(lang, "UNSAVED", "CHƯA LƯU"),
                                            rgba(0xf59e0b26).into(),
                                            rgb(0xfbbf24).into(),
                                        ))
                                    }),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(muted_fg)
                                    .truncate()
                                    .child(format!("{active_bundle_txt}  •  {proj_path_txt}")),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_1p5()
                            .when(is_scratch, |r| {
                                r.child(
                                    Button::new("btn-pm-save-ws")
                                        .primary()
                                        .small()
                                        .label(pick(
                                            lang,
                                            "Save to Workspace",
                                            "Lưu vào Workspace",
                                        ))
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.save_scratch_to_workspace_action(window, cx);
                                        })),
                                )
                                .child(
                                    Button::new("btn-pm-save-as")
                                        .outline()
                                        .small()
                                        .label(pick(lang, "Save File…", "Lưu tệp…"))
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.action_save_project_as(window, cx);
                                        })),
                                )
                            })
                            .when(!is_scratch, |r| {
                                r.child(
                                    Button::new("btn-pm-save")
                                        .primary()
                                        .small()
                                        .label(pick(lang, "Save", "Lưu"))
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.action_save_project(window, cx);
                                        })),
                                )
                            })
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
                                Button::new("btn-pm-publish")
                                    .outline()
                                    .small()
                                    .label(pick(lang, "Export & Publish MCP", "Xuất & Publish MCP"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.active_tab = ActiveTab::Export;
                                        this.export_sub_tab = ExportSubTab::PublishMcp;
                                        this.refresh_validation(cx);
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("btn-pm-mcp-keys")
                                    .outline()
                                    .small()
                                    .label(pick(lang, "MCP Keys", "Key MCP"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.active_tab = ActiveTab::McpConfig;
                                        this.refresh_mcp_auth_status(cx);
                                        cx.notify();
                                    })),
                            ),
                    ),
            ),
        )
        // Segmented Detail Sub-Tab Bar
        .child(
            div()
                .flex()
                .items_center()
                .gap_1()
                .p(px(3.0))
                .rounded_lg()
                .border_1()
                .border_color(border_col)
                .bg(sec_bg.opacity(0.35))
                .child(
                    seg_item(
                        "proj-sub-overview",
                        Some("icons/settings.svg"),
                        pick(lang, "Overview & Settings", "Tổng quan & Cài đặt"),
                        view.project_detail_tab == ProjectDetailTab::Overview,
                        dark,
                        cx,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.project_detail_tab = ProjectDetailTab::Overview;
                        cx.notify();
                    })),
                )
                .child(
                    seg_item(
                        "proj-sub-versions",
                        Some("icons/git-branch.svg"),
                        format!(
                            "{} ({})",
                            pick(lang, "Versions", "Phiên bản"),
                            view.project.versions.len()
                        ),
                        view.project_detail_tab == ProjectDetailTab::Versions,
                        dark,
                        cx,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.project_detail_tab = ProjectDetailTab::Versions;
                        cx.notify();
                    })),
                ),
        )
        .child(detail_body);

    div()
        .relative()
        .size_full()
        .flex()
        .overflow_hidden()
        .child(left_col)
        .child(right_col)
        .when_some(view.project_modal.clone(), |d, mode| {
            d.child(render_project_modal(view, mode, cx))
        })
}

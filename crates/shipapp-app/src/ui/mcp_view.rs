use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::Input;
use gpui_kit::component::notification::Notification;
use gpui_kit::component::{ActiveTheme, Disableable, Sizable, WindowExt};
use gpui_kit::{
    App, ClipboardItem, Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    PathPromptOptions, StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
    rgb, rgba,
};
use shipapp_core::UiLang;
use shipapp_mcp::config::{AppStoreConnectConfig, GooglePlayConfig, StoreConfig};
use shipapp_mcp::{
    ENCRYPTED_FILE_EXT, LoadedMcpProfile, McpClientKind, McpProfileConfig, PassphraseStrength,
    VaultStatusKind, decrypt_file, delete_project_mcp_configs, delete_saved_mcp_configs,
    detect_mcp_binary_command, encrypt_file, evaluate_passphrase_strength,
    generate_client_config_snippet, has_project_encrypted_vault, is_encrypted_envelope_bytes,
    load_mcp_profile, load_project_mcp_profile, mcp_plain_config_path,
    mcp_project_plain_config_path, mcp_project_vault_path, mcp_vault_path,
    merge_project_over_global_store_config, project_vault_key_for_path,
    save_mcp_profile_encrypted, save_mcp_profile_plain_paths, save_project_mcp_profile_encrypted,
    save_project_mcp_profile_plain_paths,
};
use std::path::PathBuf;

use crate::ui::helpers::{
    accent_violet, accent_violet_soft, accent_violet_text, badge_tag, compact_copy_error_btn,
    error_banner, field_label, pill_chip, section_card, section_header, ui_icon,
};
use crate::ui::{ActiveTab, ExportSubTab, McpCredScope, ShipAppView};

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

fn vault_badge_style(status: VaultStatusKind) -> (gpui_kit::Hsla, gpui_kit::Hsla) {
    match status {
        VaultStatusKind::EncryptedUnlocked => (rgba(0x10b98126).into(), rgb(0x34d399).into()),
        VaultStatusKind::EncryptedLocked => (rgba(0xf59e0b26).into(), rgb(0xfbbf24).into()),
        VaultStatusKind::InvalidPassphrase => (rgba(0xef444428).into(), rgb(0xf87171).into()),
        VaultStatusKind::PlainPathsOnly => (rgba(0x3b82f624).into(), rgb(0x60a5fa).into()),
        VaultStatusKind::None => (rgba(0x64748b28).into(), rgb(0x94a3b8).into()),
    }
}

fn strength_colors(strength: PassphraseStrength) -> (gpui_kit::Hsla, gpui_kit::Hsla) {
    match strength {
        PassphraseStrength::Empty => (rgba(0x64748b28).into(), rgb(0x94a3b8).into()),
        PassphraseStrength::Weak => (rgba(0xef444428).into(), rgb(0xf87171).into()),
        PassphraseStrength::Medium => (rgba(0xf59e0b26).into(), rgb(0xfbbf24).into()),
        PassphraseStrength::Strong => (rgba(0x10b98126).into(), rgb(0x34d399).into()),
    }
}

// ---------------------------------------------------------------------------
// Per-Project & Global Encrypted Vault Actions on ShipAppView
// ---------------------------------------------------------------------------
impl ShipAppView {
    pub fn active_project_vault_key(&self) -> Option<String> {
        self.project_path
            .as_deref()
            .map(project_vault_key_for_path)
    }

    pub fn is_mcp_any_store_ready(&self) -> bool {
        self.mcp_auth_snapshot["google_play"]["key_valid"] == true
            || self.mcp_auth_snapshot["app_store_connect"]["key_valid"] == true
    }

    pub fn is_active_vault_locked(&self) -> bool {
        let proj_locked = self.mcp_has_project_vault
            && matches!(
                self.mcp_project_vault_status,
                VaultStatusKind::EncryptedLocked | VaultStatusKind::InvalidPassphrase
            );
        let global_locked = !self.mcp_has_project_vault
            && matches!(
                self.mcp_vault_status,
                VaultStatusKind::EncryptedLocked | VaultStatusKind::InvalidPassphrase
            );
        proj_locked || global_locked
    }

    fn active_profile(&self) -> &McpProfileConfig {
        match self.mcp_cred_scope {
            McpCredScope::Project => &self.mcp_project_profile,
            McpCredScope::Global => &self.mcp_profile,
        }
    }

    fn active_profile_mut(&mut self) -> &mut McpProfileConfig {
        match self.mcp_cred_scope {
            McpCredScope::Project => &mut self.mcp_project_profile,
            McpCredScope::Global => &mut self.mcp_profile,
        }
    }

    fn active_vault_status(&self) -> VaultStatusKind {
        match self.mcp_cred_scope {
            McpCredScope::Project => self.mcp_project_vault_status,
            McpCredScope::Global => self.mcp_vault_status,
        }
    }

    fn active_project_passphrase(&self) -> Option<String> {
        self.active_project_vault_key()
            .and_then(|k| self.mcp_project_passphrases.get(&k).cloned())
    }

    fn active_scope_passphrase(&self, cx: &Context<Self>) -> Option<String> {
        let stored = match self.mcp_cred_scope {
            McpCredScope::Project => self.active_project_passphrase(),
            McpCredScope::Global => self.mcp_vault_passphrase.clone(),
        };
        stored
            .or_else(|| {
                let typed = self.mcp_vault_pass_input.read(cx).value().to_string();
                (!typed.is_empty()).then_some(typed)
            })
            .or_else(|| {
                let fpass = self.mcp_file_pass_input.read(cx).value().to_string();
                (!fpass.is_empty()).then_some(fpass)
            })
    }

    pub fn reload_mcp_vault_for_active_project(
        &mut self,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.mcp_project_profile.scrub_secrets();
        self.mcp_apple_versions.clear();
        self.mcp_sync_last_report = None;

        if let Some(path) = self.project_path.clone() {
            let key = project_vault_key_for_path(&path);
            let env_pass = shipapp_mcp::config::resolve_vault_passphrase_from_env();
            let remembered = self.mcp_project_passphrases.get(&key).cloned();
            let candidate = remembered
                .as_deref()
                .or(self.mcp_vault_passphrase.as_deref())
                .or(env_pass.as_deref());

            let loaded = load_project_mcp_profile(&path, candidate);
            let has_vault = loaded.status != VaultStatusKind::None;
            if loaded.status == VaultStatusKind::EncryptedUnlocked
                && let Some(used) = candidate
            {
                self.mcp_project_passphrases
                    .insert(key, used.to_string());
            }
            self.mcp_project_profile = loaded.profile;
            self.mcp_project_vault_status = loaded.status;
            self.mcp_project_vault_path = loaded.vault_path;
            self.mcp_has_project_vault = has_vault;
            if has_vault {
                self.mcp_cred_scope = McpCredScope::Project;
            }
            if let Some(err) = loaded.error {
                self.mcp_error = Some(err);
            }
        } else {
            self.mcp_project_profile = McpProfileConfig::default();
            self.mcp_project_vault_status = VaultStatusKind::None;
            self.mcp_project_vault_path = None;
            self.mcp_has_project_vault = false;
            self.mcp_cred_scope = McpCredScope::Global;
        }

        self.sync_mcp_inputs_from_active_scope(window, cx);
        self.refresh_mcp_auth_status(cx);
    }

    pub fn switch_mcp_cred_scope(
        &mut self,
        scope: McpCredScope,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.mcp_cred_scope == scope {
            return;
        }
        self.read_mcp_inputs_into_active_profile(cx);
        self.mcp_cred_scope = scope;
        self.sync_mcp_inputs_from_active_scope(window, cx);
        self.refresh_mcp_auth_status(cx);
        self.mcp_error = None;
        cx.notify();
    }

    pub fn sync_mcp_inputs_from_active_scope(
        &mut self,
        window: &mut Window,
        cx: &mut App,
    ) {
        let prev = self.syncing_inputs;
        self.syncing_inputs = true;

        let profile = self.active_profile().clone();
        let gp_pkg = profile
            .google_play_default_package_name
            .unwrap_or_default();
        let gp_path = profile
            .google_play_service_account_path
            .unwrap_or_default();
        let gp_base = profile
            .google_play_api_base_url
            .unwrap_or_else(|| shipapp_mcp::config::DEFAULT_GOOGLE_PLAY_API_BASE_URL.to_string());

        let apple_issuer = profile.apple_issuer_id.unwrap_or_default();
        let apple_key_id = profile.apple_key_id.unwrap_or_default();
        let apple_p8_path = profile.apple_private_key_path.unwrap_or_default();
        let apple_app_id = profile.apple_default_app_id.unwrap_or_default();
        let apple_base = profile
            .apple_api_base_url
            .unwrap_or_else(|| shipapp_mcp::config::DEFAULT_APPLE_ASC_API_BASE_URL.to_string());
        let bin_cmd = self.mcp_binary_cmd.clone();

        self.mcp_gp_pkg_input
            .update(cx, |s, cx| s.set_value(gp_pkg, window, cx));
        self.mcp_gp_sa_path_input
            .update(cx, |s, cx| s.set_value(gp_path, window, cx));
        self.mcp_gp_base_url_input
            .update(cx, |s, cx| s.set_value(gp_base, window, cx));
        self.mcp_apple_issuer_input
            .update(cx, |s, cx| s.set_value(apple_issuer, window, cx));
        self.mcp_apple_key_id_input
            .update(cx, |s, cx| s.set_value(apple_key_id, window, cx));
        self.mcp_apple_key_path_input
            .update(cx, |s, cx| s.set_value(apple_p8_path, window, cx));
        self.mcp_apple_app_id_input
            .update(cx, |s, cx| s.set_value(apple_app_id, window, cx));
        self.mcp_apple_base_url_input
            .update(cx, |s, cx| s.set_value(apple_base, window, cx));
        self.mcp_binary_path_input
            .update(cx, |s, cx| s.set_value(bin_cmd, window, cx));

        self.syncing_inputs = prev;
    }

    pub fn read_mcp_inputs_into_active_profile(&mut self, cx: &App) {
        let gp_pkg = opt_non_empty(self.mcp_gp_pkg_input.read(cx).value().to_string());
        let gp_path = opt_non_empty(self.mcp_gp_sa_path_input.read(cx).value().to_string());
        let gp_base = opt_non_empty(self.mcp_gp_base_url_input.read(cx).value().to_string());
        let apple_issuer = opt_non_empty(self.mcp_apple_issuer_input.read(cx).value().to_string());
        let apple_key_id = opt_non_empty(self.mcp_apple_key_id_input.read(cx).value().to_string());
        let apple_p8_path = opt_non_empty(self.mcp_apple_key_path_input.read(cx).value().to_string());
        let apple_app_id = opt_non_empty(self.mcp_apple_app_id_input.read(cx).value().to_string());
        let apple_base = opt_non_empty(self.mcp_apple_base_url_input.read(cx).value().to_string());

        let profile = self.active_profile_mut();
        profile.google_play_default_package_name = gp_pkg;
        profile.google_play_service_account_path = gp_path;
        profile.google_play_api_base_url = gp_base;
        profile.apple_issuer_id = apple_issuer;
        profile.apple_key_id = apple_key_id;
        profile.apple_private_key_path = apple_p8_path;
        profile.apple_default_app_id = apple_app_id;
        profile.apple_api_base_url = apple_base;

        let typed_bin = self
            .mcp_binary_path_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        if !typed_bin.is_empty() && typed_bin != self.mcp_binary_cmd {
            self.mcp_binary_cmd = typed_bin;
            if self.mcp_binary_cmd.ends_with("shipapp-mcp")
                || self.mcp_binary_cmd.ends_with("shipapp-mcp.exe")
            {
                self.mcp_binary_args.clear();
            }
        }
    }

    pub fn effective_store_config_for_sync(&mut self, cx: &App) -> StoreConfig {
        self.read_mcp_inputs_into_active_profile(cx);
        let global_pass = self.mcp_vault_passphrase.clone().or_else(|| {
            let typed = self.mcp_vault_pass_input.read(cx).value().to_string();
            (!typed.is_empty()).then_some(typed)
        });
        let mut global_cfg =
            StoreConfig::from_profile(&self.mcp_profile, global_pass.clone(), self.mcp_vault_status);
        global_cfg.vault_path = self.mcp_vault_path.clone().or_else(mcp_vault_path);

        let proj_pass = self.active_project_passphrase().or(global_pass);
        let mut cfg = if self.mcp_has_project_vault
            || self.mcp_project_profile.has_google_play_auth()
            || self.mcp_project_profile.has_apple_auth()
            || self
                .mcp_project_profile
                .google_play_default_package_name
                .as_deref()
                .is_some_and(|s| !s.trim().is_empty())
            || self
                .mcp_project_profile
                .apple_default_app_id
                .as_deref()
                .is_some_and(|s| !s.trim().is_empty())
        {
            let loaded_proj = LoadedMcpProfile {
                profile: self.mcp_project_profile.clone(),
                status: if self.mcp_project_vault_status == VaultStatusKind::None {
                    VaultStatusKind::PlainPathsOnly
                } else {
                    self.mcp_project_vault_status
                },
                vault_path: self.mcp_project_vault_path.clone().or_else(|| {
                    self.project_path
                        .as_deref()
                        .and_then(mcp_project_vault_path)
                }),
                plain_path: self
                    .project_path
                    .as_deref()
                    .and_then(mcp_project_plain_config_path),
                error: None,
            };
            merge_project_over_global_store_config(global_cfg, &loaded_proj, proj_pass)
        } else {
            global_cfg
        };

        // Respect lock isolation: don't silently backfill keys from env only when a project vault is locked?
        // Only backfill from env when the active vault is NOT locked.
        let is_locked = matches!(
            cfg.vault_status,
            VaultStatusKind::EncryptedLocked | VaultStatusKind::InvalidPassphrase
        );
        if !is_locked {
            let env_cfg = StoreConfig::from_env();
            if cfg.google_play.service_account_path.is_none()
                && cfg.google_play.service_account_json.is_none()
                && cfg.google_play.access_token.is_none()
            {
                cfg.google_play.service_account_path = env_cfg.google_play.service_account_path;
                cfg.google_play.service_account_json = env_cfg.google_play.service_account_json;
                cfg.google_play.access_token = env_cfg.google_play.access_token;
                if cfg.google_play.vault_passphrase.is_none() {
                    cfg.google_play.vault_passphrase = env_cfg.google_play.vault_passphrase;
                }
            }
            if cfg.google_play.default_package_name.is_none() {
                cfg.google_play.default_package_name = env_cfg.google_play.default_package_name;
            }
            if cfg.app_store.issuer_id.is_none() {
                cfg.app_store.issuer_id = env_cfg.app_store.issuer_id;
            }
            if cfg.app_store.key_id.is_none() {
                cfg.app_store.key_id = env_cfg.app_store.key_id;
            }
            if cfg.app_store.private_key_path.is_none() && cfg.app_store.private_key_pem.is_none() {
                cfg.app_store.private_key_path = env_cfg.app_store.private_key_path;
                cfg.app_store.private_key_pem = env_cfg.app_store.private_key_pem;
                if cfg.app_store.vault_passphrase.is_none() {
                    cfg.app_store.vault_passphrase = env_cfg.app_store.vault_passphrase;
                }
            }
            if cfg.app_store.default_app_id.is_none() {
                cfg.app_store.default_app_id = env_cfg.app_store.default_app_id;
            }
            if cfg.credential_scope == "none" && env_cfg.credential_scope != "none" {
                cfg.credential_scope = env_cfg.credential_scope;
            }
        }
        cfg
    }

    pub fn refresh_mcp_auth_status(&mut self, cx: &App) {
        let cfg = self.effective_store_config_for_sync(cx);
        self.mcp_auth_snapshot = cfg.auth_status_json();
    }

    fn effective_file_passphrase(&self, cx: &Context<Self>) -> Option<String> {
        let file_pass = self.mcp_file_pass_input.read(cx).value().to_string();
        if !file_pass.is_empty() {
            return Some(file_pass);
        }
        self.active_scope_passphrase(cx)
    }

    pub fn unlock_active_vault_with_passphrase(
        &mut self,
        pass: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if pass.is_empty() {
            self.mcp_error = Some(
                pick(
                    self.ui_lang,
                    "Enter your Master Passphrase to unlock the encrypted vault.",
                    "Hãy nhập Master Passphrase để mở khóa Vault mã hóa.",
                )
                .to_string(),
            );
            cx.notify();
            return;
        }

        let target_scope = if self.active_tab == ActiveTab::Export {
            if self.mcp_has_project_vault
                && matches!(
                    self.mcp_project_vault_status,
                    VaultStatusKind::EncryptedLocked | VaultStatusKind::InvalidPassphrase
                )
            {
                McpCredScope::Project
            } else {
                McpCredScope::Global
            }
        } else {
            self.mcp_cred_scope
        };

        match target_scope {
            McpCredScope::Project => {
                let Some(path) = self.project_path.clone() else {
                    self.mcp_error = Some(
                        pick(
                            self.ui_lang,
                            "Save this project first before unlocking its per-project vault.",
                            "Hãy lưu dự án trước khi mở khóa Vault riêng của dự án.",
                        )
                        .to_string(),
                    );
                    cx.notify();
                    return;
                };
                let loaded = load_project_mcp_profile(&path, Some(&pass));
                match loaded.status {
                    VaultStatusKind::EncryptedUnlocked => {
                        let key = project_vault_key_for_path(&path);
                        self.mcp_project_passphrases.insert(key, pass.clone());
                        self.mcp_project_profile = loaded.profile;
                        self.mcp_project_vault_status = VaultStatusKind::EncryptedUnlocked;
                        self.mcp_project_vault_path = loaded.vault_path;
                        self.mcp_has_project_vault = true;
                        self.mcp_snippet_use_vault = true;
                        // Also unlock global vault silently if it uses the same passphrase
                        if matches!(
                            self.mcp_vault_status,
                            VaultStatusKind::EncryptedLocked | VaultStatusKind::InvalidPassphrase
                        ) {
                            let g = load_mcp_profile(Some(&pass));
                            if g.status == VaultStatusKind::EncryptedUnlocked {
                                self.mcp_profile = g.profile;
                                self.mcp_vault_status = VaultStatusKind::EncryptedUnlocked;
                                self.mcp_vault_path = g.vault_path;
                                self.mcp_vault_passphrase = Some(pass);
                            }
                        }
                        self.mcp_quick_unlock_input
                            .update(cx, |s, cx| s.set_value("", window, cx));
                        self.mcp_error = None;
                        self.mcp_status_message = Some(
                            pick(
                                self.ui_lang,
                                "Per-project vault unlocked in memory (AES-256-GCM verified).",
                                "Đã mở khóa Vault riêng của dự án trong RAM (AES-256-GCM).",
                            )
                            .to_string(),
                        );
                        self.sync_mcp_inputs_from_active_scope(window, cx);
                        self.refresh_mcp_auth_status(cx);
                    }
                    _ => {
                        self.mcp_project_vault_status = loaded.status;
                        self.mcp_error = Some(loaded.error.unwrap_or_else(|| {
                            "Failed to unlock project vault: incorrect passphrase.".to_string()
                        }));
                        self.mcp_status_message = None;
                    }
                }
            }
            McpCredScope::Global => {
                let loaded = load_mcp_profile(Some(&pass));
                match loaded.status {
                    VaultStatusKind::EncryptedUnlocked => {
                        self.mcp_profile = loaded.profile;
                        self.mcp_vault_status = VaultStatusKind::EncryptedUnlocked;
                        self.mcp_vault_path = loaded.vault_path;
                        self.mcp_vault_passphrase = Some(pass);
                        self.mcp_snippet_use_vault = true;
                        self.mcp_quick_unlock_input
                            .update(cx, |s, cx| s.set_value("", window, cx));
                        self.mcp_error = None;
                        self.mcp_status_message = Some(
                            pick(
                                self.ui_lang,
                                "Global vault unlocked in memory (AES-256-GCM verified).",
                                "Đã mở khóa Vault toàn cục trong RAM (AES-256-GCM).",
                            )
                            .to_string(),
                        );
                        self.sync_mcp_inputs_from_active_scope(window, cx);
                        self.refresh_mcp_auth_status(cx);
                    }
                    _ => {
                        self.mcp_vault_status = loaded.status;
                        self.mcp_error = Some(loaded.error.unwrap_or_else(|| {
                            "Failed to unlock global vault: incorrect passphrase.".to_string()
                        }));
                        self.mcp_status_message = None;
                    }
                }
            }
        }
        cx.notify();
    }

    pub fn unlock_mcp_vault(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let pass = self.mcp_vault_pass_input.read(cx).value().to_string();
        self.unlock_active_vault_with_passphrase(pass, window, cx);
    }

    pub fn save_mcp_encrypted_vault(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.read_mcp_inputs_into_active_profile(cx);
        let pass = self.mcp_vault_pass_input.read(cx).value().to_string();
        let confirm = self
            .mcp_vault_pass_confirm_input
            .read(cx)
            .value()
            .to_string();
        if pass.is_empty() {
            self.mcp_error = Some(
                pick(
                    self.ui_lang,
                    "Enter a Master Passphrase before saving the encrypted vault.",
                    "Vui lòng nhập Master Passphrase trước khi lưu Vault mã hóa.",
                )
                .to_string(),
            );
            cx.notify();
            return;
        }
        let creating_new = self.active_vault_status() != VaultStatusKind::EncryptedUnlocked;
        if (!confirm.is_empty() || creating_new) && pass != confirm {
            self.mcp_error = Some(
                pick(
                    self.ui_lang,
                    "Master Passphrase and confirmation do not match.",
                    "Master Passphrase và ô xác nhận không khớp.",
                )
                .to_string(),
            );
            cx.notify();
            return;
        }

        match self.mcp_cred_scope {
            McpCredScope::Project => {
                let Some(path) = self.project_path.clone() else {
                    self.mcp_error = Some(
                        pick(
                            self.ui_lang,
                            "Save this project (.shipapp.json) first before storing a per-project encrypted key, or switch to Global Vault.",
                            "Vui lòng lưu dự án (.shipapp.json) trước khi lưu khóa mã hóa riêng, hoặc chuyển sang Vault Toàn cục.",
                        )
                        .to_string(),
                    );
                    cx.notify();
                    return;
                };
                let label = if self.project.bundle_id.trim().is_empty() {
                    self.project.app_name.clone()
                } else {
                    format!("{} ({})", self.project.app_name, self.project.bundle_id)
                };
                self.mcp_project_profile.project_label = Some(label);
                self.mcp_project_profile.project_path = Some(path.display().to_string());
                match save_project_mcp_profile_encrypted(&path, &self.mcp_project_profile, &pass) {
                    Ok(vp) => {
                        let key = project_vault_key_for_path(&path);
                        self.mcp_project_passphrases.insert(key, pass);
                        self.mcp_project_vault_status = VaultStatusKind::EncryptedUnlocked;
                        self.mcp_project_vault_path = Some(vp.clone());
                        self.mcp_has_project_vault = true;
                        self.mcp_snippet_use_vault = true;
                        self.mcp_vault_pass_confirm_input
                            .update(cx, |s, cx| s.set_value("", window, cx));
                        self.mcp_error = None;
                        let msg = format!(
                            "{} → {}",
                            pick(
                                self.ui_lang,
                                "Saved per-project AES-256-GCM vault (0600)",
                                "Đã lưu Vault mã hóa riêng cho dự án (AES-256-GCM, 0600)"
                            ),
                            vp.display()
                        );
                        self.mcp_status_message = Some(msg.clone());
                        window.push_notification(Notification::success(msg), cx);
                        self.refresh_mcp_auth_status(cx);
                    }
                    Err(err) => {
                        self.mcp_error = Some(err.to_string());
                        self.mcp_status_message = None;
                    }
                }
            }
            McpCredScope::Global => {
                match save_mcp_profile_encrypted(&self.mcp_profile, &pass) {
                    Ok(vp) => {
                        self.mcp_vault_status = VaultStatusKind::EncryptedUnlocked;
                        self.mcp_vault_path = Some(vp.clone());
                        self.mcp_vault_passphrase = Some(pass);
                        self.mcp_snippet_use_vault = true;
                        self.mcp_vault_pass_confirm_input
                            .update(cx, |s, cx| s.set_value("", window, cx));
                        self.mcp_error = None;
                        let msg = format!(
                            "{} → {}",
                            pick(
                                self.ui_lang,
                                "Saved global AES-256-GCM vault (0600, plain config removed)",
                                "Đã lưu Vault toàn cục AES-256-GCM (0600, đã xóa file thường)"
                            ),
                            vp.display()
                        );
                        self.mcp_status_message = Some(msg.clone());
                        window.push_notification(Notification::success(msg), cx);
                        self.refresh_mcp_auth_status(cx);
                    }
                    Err(err) => {
                        self.mcp_error = Some(err.to_string());
                        self.mcp_status_message = None;
                    }
                }
            }
        }
        cx.notify();
    }

    pub fn save_mcp_plain_paths(&mut self, cx: &mut Context<Self>) {
        self.read_mcp_inputs_into_active_profile(cx);
        match self.mcp_cred_scope {
            McpCredScope::Project => {
                let Some(path) = self.project_path.clone() else {
                    self.mcp_error = Some(
                        pick(
                            self.ui_lang,
                            "Save this project first before saving per-project paths.",
                            "Vui lòng lưu dự án trước khi lưu đường dẫn riêng cho dự án.",
                        )
                        .to_string(),
                    );
                    cx.notify();
                    return;
                };
                match save_project_mcp_profile_plain_paths(&path, &self.mcp_project_profile) {
                    Ok(pp) => {
                        if self
                            .mcp_project_vault_path
                            .as_ref()
                            .is_none_or(|v| !v.is_file())
                        {
                            self.mcp_project_vault_status = VaultStatusKind::PlainPathsOnly;
                        }
                        self.mcp_has_project_vault = true;
                        self.mcp_error = None;
                        self.mcp_status_message = Some(format!(
                            "{} → {}",
                            pick(
                                self.ui_lang,
                                "Saved per-project non-secret paths (0600)",
                                "Đã lưu đường dẫn riêng dự án (0600, không chứa private key)"
                            ),
                            pp.display()
                        ));
                        self.refresh_mcp_auth_status(cx);
                    }
                    Err(err) => {
                        self.mcp_error = Some(err.to_string());
                        self.mcp_status_message = None;
                    }
                }
            }
            McpCredScope::Global => match save_mcp_profile_plain_paths(&self.mcp_profile) {
                Ok(pp) => {
                    if self.mcp_vault_path.as_ref().is_none_or(|v| !v.is_file()) {
                        self.mcp_vault_status = VaultStatusKind::PlainPathsOnly;
                    }
                    self.mcp_error = None;
                    self.mcp_status_message = Some(format!(
                        "{} → {}",
                        pick(
                            self.ui_lang,
                            "Saved global non-secret paths config (0600)",
                            "Đã lưu file cấu hình đường dẫn toàn cục (0600)"
                        ),
                        pp.display()
                    ));
                    self.refresh_mcp_auth_status(cx);
                }
                Err(err) => {
                    self.mcp_error = Some(err.to_string());
                    self.mcp_status_message = None;
                }
            },
        }
        cx.notify();
    }

    pub fn lock_and_wipe_mcp_vault(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.mcp_profile.scrub_secrets();
        self.mcp_project_profile.scrub_secrets();
        if let Some(ref mut pass) = self.mcp_vault_passphrase {
            shipapp_mcp::vault::zeroize_string(pass);
        }
        self.mcp_vault_passphrase = None;
        for pass in self.mcp_project_passphrases.values_mut() {
            shipapp_mcp::vault::zeroize_string(pass);
        }
        self.mcp_project_passphrases.clear();

        self.mcp_vault_pass_input
            .update(cx, |s, cx| s.set_value("", window, cx));
        self.mcp_vault_pass_confirm_input
            .update(cx, |s, cx| s.set_value("", window, cx));
        self.mcp_file_pass_input
            .update(cx, |s, cx| s.set_value("", window, cx));
        self.mcp_quick_unlock_input
            .update(cx, |s, cx| s.set_value("", window, cx));

        let loaded_g = load_mcp_profile(None);
        self.mcp_profile = loaded_g.profile;
        self.mcp_vault_status = loaded_g.status;
        self.mcp_vault_path = loaded_g.vault_path;

        if let Some(ref path) = self.project_path {
            let loaded_p = load_project_mcp_profile(path, None);
            self.mcp_project_profile = loaded_p.profile;
            self.mcp_project_vault_status = loaded_p.status;
            self.mcp_project_vault_path = loaded_p.vault_path;
            self.mcp_has_project_vault = loaded_p.status != VaultStatusKind::None;
        } else {
            self.mcp_project_profile = McpProfileConfig::default();
            self.mcp_project_vault_status = VaultStatusKind::None;
            self.mcp_project_vault_path = None;
            self.mcp_has_project_vault = false;
        }

        self.sync_mcp_inputs_from_active_scope(window, cx);
        self.refresh_mcp_auth_status(cx);
        self.mcp_error = None;
        self.mcp_status_message = Some(
            pick(
                self.ui_lang,
                "All vaults locked and every in-memory key/passphrase zeroized.",
                "Đã khóa tất cả Vault và xóa sạch mật khẩu/private key khỏi RAM.",
            )
            .to_string(),
        );
        cx.notify();
    }

    pub fn delete_mcp_vault_files(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.mcp_cred_scope {
            McpCredScope::Project => {
                let Some(path) = self.project_path.clone() else {
                    self.mcp_error = Some(
                        pick(
                            self.ui_lang,
                            "No saved project selected.",
                            "Chưa có dự án đã lưu nào đang mở.",
                        )
                        .to_string(),
                    );
                    cx.notify();
                    return;
                };
                match delete_project_mcp_configs(&path) {
                    Ok(()) => {
                        self.mcp_project_profile.scrub_secrets();
                        self.mcp_project_profile = McpProfileConfig::default();
                        let key = project_vault_key_for_path(&path);
                        if let Some(mut old) = self.mcp_project_passphrases.remove(&key) {
                            shipapp_mcp::vault::zeroize_string(&mut old);
                        }
                        self.mcp_project_vault_status = VaultStatusKind::None;
                        self.mcp_project_vault_path = None;
                        self.mcp_has_project_vault = false;
                        self.sync_mcp_inputs_from_active_scope(window, cx);
                        self.refresh_mcp_auth_status(cx);
                        self.mcp_error = None;
                        self.mcp_status_message = Some(
                            pick(
                                self.ui_lang,
                                "Deleted this project's dedicated vault (now inherits global defaults).",
                                "Đã xóa Vault riêng của dự án (sẽ kế thừa khóa Global nếu có).",
                            )
                            .to_string(),
                        );
                    }
                    Err(err) => self.mcp_error = Some(err.to_string()),
                }
            }
            McpCredScope::Global => match delete_saved_mcp_configs() {
                Ok(()) => {
                    self.mcp_profile.scrub_secrets();
                    self.mcp_profile = McpProfileConfig::default();
                    if let Some(ref mut pass) = self.mcp_vault_passphrase {
                        shipapp_mcp::vault::zeroize_string(pass);
                    }
                    self.mcp_vault_passphrase = None;
                    self.mcp_vault_status = VaultStatusKind::None;
                    self.mcp_vault_pass_input
                        .update(cx, |s, cx| s.set_value("", window, cx));
                    self.mcp_vault_pass_confirm_input
                        .update(cx, |s, cx| s.set_value("", window, cx));
                    self.sync_mcp_inputs_from_active_scope(window, cx);
                    self.refresh_mcp_auth_status(cx);
                    self.mcp_error = None;
                    self.mcp_status_message = Some(
                        pick(
                            self.ui_lang,
                            "Deleted global MCP vault and local config files.",
                            "Đã xóa Vault toàn cục và cấu hình MCP cục bộ.",
                        )
                        .to_string(),
                    );
                }
                Err(err) => self.mcp_error = Some(err.to_string()),
            },
        }
        cx.notify();
    }

    pub fn browse_mcp_google_play_file(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let prompt = pick(
            self.ui_lang,
            "Select Google Play Service Account (.json or .shipapp.enc)",
            "Chọn file Google Play Service Account (.json hoặc .shipapp.enc)",
        );
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(prompt.into()),
        });
        let win_handle = window.window_handle();
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await
                && let Some(path) = paths.into_iter().next()
            {
                let p_str = path.display().to_string();
                let _ = this.update(cx, |view, cx| {
                    let _ = win_handle.update(cx, |_, window, cx| {
                        view.mcp_gp_sa_path_input
                            .update(cx, |s, cx| s.set_value(p_str.clone(), window, cx));
                    });
                    view.refresh_mcp_auth_status(cx);
                    view.mcp_error = None;
                    view.mcp_status_message = Some(format!("Google Play file: {p_str}"));
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub fn import_google_play_key_into_vault(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let prompt = pick(
            self.ui_lang,
            "Import & Validate Google Play Key into Encrypted Vault",
            "Nhập & Kiểm tra khóa Google Play vào Vault mã hóa",
        );
        let pass = self.effective_file_passphrase(cx);
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(prompt.into()),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await
                && let Some(path) = paths.into_iter().next()
            {
                let raw_res = shipapp_mcp::vault::read_maybe_encrypted_utf8(
                    &path,
                    pass.as_deref(),
                    "Google Play service account",
                );
                let _ = this.update(cx, |view, cx| {
                    match raw_res {
                        Ok(mut raw) => {
                            let gp_check = GooglePlayConfig {
                                service_account_json: Some(raw.clone()),
                                ..Default::default()
                            };
                            match gp_check.load_service_account().and_then(|opt| {
                                let sa = opt.ok_or_else(|| {
                                    anyhow::anyhow!("Empty Google Play service account JSON")
                                })?;
                                shipapp_mcp::auth::validate_google_rsa_key(&sa.private_key)?;
                                Ok(sa.client_email)
                            }) {
                                Ok(email) => {
                                    let target = view.active_profile_mut();
                                    if let Some(ref mut old) = target.google_play_service_account_json
                                    {
                                        shipapp_mcp::vault::zeroize_string(old);
                                    }
                                    target.google_play_service_account_json = Some(raw);
                                    let scope_lbl = match view.mcp_cred_scope {
                                        McpCredScope::Project => {
                                            pick(view.ui_lang, "project vault", "Vault dự án")
                                        }
                                        McpCredScope::Global => {
                                            pick(view.ui_lang, "global vault", "Vault toàn cục")
                                        }
                                    };
                                    view.mcp_error = None;
                                    view.mcp_status_message = Some(format!(
                                        "{} ({email} → {scope_lbl}). {}",
                                        pick(
                                            view.ui_lang,
                                            "Verified & staged Google Play RSA key",
                                            "Đã xác thực & nạp khóa RSA Google Play"
                                        ),
                                        pick(
                                            view.ui_lang,
                                            "Click 'Save Encrypted' to encrypt AES-256-GCM on disk.",
                                            "Nhấn 'Lưu Vault mã hóa' để mã hóa xuống ổ cứng."
                                        )
                                    ));
                                    view.refresh_mcp_auth_status(cx);
                                }
                                Err(err) => {
                                    shipapp_mcp::vault::zeroize_string(&mut raw);
                                    view.mcp_error = Some(err.to_string());
                                }
                            }
                        }
                        Err(err) => {
                            view.mcp_error = Some(err.to_string());
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
        let _ = window;
    }

    pub fn clear_embedded_google_play_key(&mut self, cx: &mut Context<Self>) {
        let target = self.active_profile_mut();
        if let Some(ref mut s) = target.google_play_service_account_json {
            shipapp_mcp::vault::zeroize_string(s);
        }
        target.google_play_service_account_json = None;
        self.refresh_mcp_auth_status(cx);
        self.mcp_status_message = Some(
            pick(
                self.ui_lang,
                "Cleared embedded Google Play key from memory.",
                "Đã gỡ khóa Google Play nhúng khỏi bộ nhớ.",
            )
            .to_string(),
        );
        cx.notify();
    }

    pub fn browse_mcp_apple_p8_file(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let prompt = pick(
            self.ui_lang,
            "Select Apple AuthKey (.p8 or .shipapp.enc)",
            "Chọn file Apple AuthKey (.p8 hoặc .shipapp.enc)",
        );
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(prompt.into()),
        });
        let win_handle = window.window_handle();
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await
                && let Some(path) = paths.into_iter().next()
            {
                let p_str = path.display().to_string();
                let _ = this.update(cx, |view, cx| {
                    let _ = win_handle.update(cx, |_, window, cx| {
                        view.mcp_apple_key_path_input
                            .update(cx, |s, cx| s.set_value(p_str.clone(), window, cx));
                    });
                    view.refresh_mcp_auth_status(cx);
                    view.mcp_error = None;
                    view.mcp_status_message = Some(format!("Apple .p8 file: {p_str}"));
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub fn import_apple_p8_into_vault(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let prompt = pick(
            self.ui_lang,
            "Import & Validate Apple .p8 Key into Encrypted Vault",
            "Nhập & Kiểm tra khóa Apple .p8 vào Vault mã hóa",
        );
        let pass = self.effective_file_passphrase(cx);
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(prompt.into()),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await
                && let Some(path) = paths.into_iter().next()
            {
                let raw_res = shipapp_mcp::vault::read_maybe_encrypted_utf8(
                    &path,
                    pass.as_deref(),
                    "App Store Connect private key",
                );
                let _ = this.update(cx, |view, cx| {
                    match raw_res {
                        Ok(mut raw) => {
                            let asc_check = AppStoreConnectConfig {
                                private_key_pem: Some(raw.clone()),
                                ..Default::default()
                            };
                            match asc_check.load_private_key_pem().and_then(|opt| {
                                let pem = opt
                                    .ok_or_else(|| anyhow::anyhow!("Empty Apple .p8 key file"))?;
                                shipapp_mcp::auth::validate_apple_p256_key(&pem)?;
                                Ok(pem)
                            }) {
                                Ok(pem) => {
                                    shipapp_mcp::vault::zeroize_string(&mut raw);
                                    let target = view.active_profile_mut();
                                    if let Some(ref mut old) = target.apple_private_key_pem {
                                        shipapp_mcp::vault::zeroize_string(old);
                                    }
                                    target.apple_private_key_pem = Some(pem);
                                    view.mcp_error = None;
                                    view.mcp_status_message = Some(
                                        pick(
                                            view.ui_lang,
                                            "Verified & staged Apple P-256 key in memory. Click 'Save Encrypted' to encrypt AES-256-GCM on disk.",
                                            "Đã xác thực & nạp khóa Apple P-256 vào bộ nhớ. Nhấn 'Lưu Vault mã hóa' để mã hóa xuống ổ cứng.",
                                        )
                                        .to_string(),
                                    );
                                    view.refresh_mcp_auth_status(cx);
                                }
                                Err(err) => {
                                    shipapp_mcp::vault::zeroize_string(&mut raw);
                                    view.mcp_error = Some(err.to_string());
                                }
                            }
                        }
                        Err(err) => {
                            view.mcp_error = Some(err.to_string());
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
        let _ = window;
    }

    pub fn clear_embedded_apple_key(&mut self, cx: &mut Context<Self>) {
        let target = self.active_profile_mut();
        if let Some(ref mut s) = target.apple_private_key_pem {
            shipapp_mcp::vault::zeroize_string(s);
        }
        target.apple_private_key_pem = None;
        self.refresh_mcp_auth_status(cx);
        self.mcp_status_message = Some(
            pick(
                self.ui_lang,
                "Cleared embedded Apple .p8 key from memory.",
                "Đã gỡ khóa Apple .p8 nhúng khỏi bộ nhớ.",
            )
            .to_string(),
        );
        cx.notify();
    }

    pub fn browse_file_for_encryption(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let prompt = pick(
            self.ui_lang,
            "Choose credential file to encrypt or decrypt",
            "Chọn file credential để mã hóa hoặc giải mã",
        );
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(prompt.into()),
        });
        let _ = window;
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await
                && let Some(path) = paths.into_iter().next()
            {
                let _ = this.update(cx, |view, cx| {
                    view.mcp_encrypt_source_path = Some(path.clone());
                    view.mcp_error = None;
                    view.mcp_status_message =
                        Some(format!("Selected file: {}", path.display()));
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub fn encrypt_selected_file_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(src) = self.mcp_encrypt_source_path.clone() else {
            self.mcp_error = Some(
                pick(
                    self.ui_lang,
                    "Select a source file first.",
                    "Vui lòng chọn file nguồn trước.",
                )
                .to_string(),
            );
            cx.notify();
            return;
        };
        let Some(pass) = self.effective_file_passphrase(cx) else {
            self.mcp_error = Some(
                pick(
                    self.ui_lang,
                    "Enter a File Passphrase or Master Vault Passphrase first.",
                    "Vui lòng nhập mật khẩu file hoặc Master Passphrase trước.",
                )
                .to_string(),
            );
            cx.notify();
            return;
        };
        let dir = src
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        let base_name = src
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("credential");
        let suggested = format!("{base_name}{ENCRYPTED_FILE_EXT}");
        let rx = cx.prompt_for_new_path(&dir, Some(&suggested));
        let win_handle = window.window_handle();
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(dst))) = rx.await {
                let res = encrypt_file(&src, &dst, &pass);
                let _ = this.update(cx, |view, cx| {
                    match res {
                        Ok(()) => {
                            view.mcp_error = None;
                            let msg = format!(
                                "{} → {}",
                                pick(
                                    view.ui_lang,
                                    "Encrypted file (AES-256-GCM, 0600)",
                                    "Đã mã hóa file (AES-256-GCM, quyền 0600)"
                                ),
                                dst.display()
                            );
                            view.mcp_status_message = Some(msg.clone());
                            let _ = win_handle.update(cx, |_, window, cx| {
                                window.push_notification(Notification::success(msg), cx);
                            });
                        }
                        Err(err) => {
                            view.mcp_error = Some(err.to_string());
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub fn decrypt_selected_file_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(src) = self.mcp_encrypt_source_path.clone() else {
            self.mcp_error = Some(
                pick(
                    self.ui_lang,
                    "Select an encrypted .shipapp.enc file first.",
                    "Vui lòng chọn file mã hóa .shipapp.enc trước.",
                )
                .to_string(),
            );
            cx.notify();
            return;
        };
        let Some(pass) = self.effective_file_passphrase(cx) else {
            self.mcp_error = Some(
                pick(
                    self.ui_lang,
                    "Enter the passphrase used to encrypt this file.",
                    "Vui lòng nhập mật khẩu đã dùng để mã hóa file này.",
                )
                .to_string(),
            );
            cx.notify();
            return;
        };
        let dir = src
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        let base_name = src
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("credential.shipapp.enc");
        let suggested = base_name
            .strip_suffix(ENCRYPTED_FILE_EXT)
            .map(str::to_string)
            .unwrap_or_else(|| format!("{base_name}.decrypted"));
        let rx = cx.prompt_for_new_path(&dir, Some(&suggested));
        let win_handle = window.window_handle();
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(dst))) = rx.await {
                let res = decrypt_file(&src, &dst, &pass);
                let _ = this.update(cx, |view, cx| {
                    match res {
                        Ok(()) => {
                            view.mcp_error = None;
                            let msg = format!(
                                "{} → {}",
                                pick(
                                    view.ui_lang,
                                    "Decrypted file (mode 0600)",
                                    "Đã giải mã file (quyền 0600)"
                                ),
                                dst.display()
                            );
                            view.mcp_status_message = Some(msg.clone());
                            let _ = win_handle.update(cx, |_, window, cx| {
                                window.push_notification(Notification::success(msg), cx);
                            });
                        }
                        Err(err) => {
                            view.mcp_error = Some(err.to_string());
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub fn detect_and_fill_mcp_binary(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (cmd, args) = detect_mcp_binary_command();
        self.mcp_binary_cmd = cmd.clone();
        self.mcp_binary_args = args;
        self.mcp_binary_path_input
            .update(cx, |s, cx| s.set_value(cmd.clone(), window, cx));
        self.mcp_status_message = Some(format!("Detected MCP command: {cmd}"));
        cx.notify();
    }

    pub fn copy_mcp_text(&mut self, label: &str, text: String, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        self.mcp_status_message = Some(format!(
            "{} {label}.",
            pick(self.ui_lang, "Copied", "Đã sao chép")
        ));
        cx.notify();
    }
}

// ---------------------------------------------------------------------------
// Main Render Entry (MCP Configuration & Security ONLY)
// ---------------------------------------------------------------------------
pub fn render_mcp_view(view: &ShipAppView, cx: &mut Context<ShipAppView>) -> impl IntoElement {
    let t = cx.theme();
    let dark = view.dark_mode;
    let lang = view.ui_lang;
    let border_col = t.border;
    let muted_fg = t.muted_foreground;
    let fg_col = t.foreground;
    let bg_col = t.background;
    let sec_bg = t.secondary;

    let is_proj_scope = view.mcp_cred_scope == McpCredScope::Project;
    let active_prof = view.active_profile();
    let vault_status = view.active_vault_status();
    let (v_bg, v_fg) = vault_badge_style(vault_status);
    let vault_status_label = match vault_status {
        VaultStatusKind::EncryptedUnlocked => pick(lang, "UNLOCKED (AES-256)", "ĐÃ MỞ KHÓA"),
        VaultStatusKind::EncryptedLocked => pick(lang, "LOCKED", "ĐANG KHÓA"),
        VaultStatusKind::InvalidPassphrase => pick(lang, "WRONG PASS", "SAI MẬT KHẨU"),
        VaultStatusKind::PlainPathsOnly => pick(lang, "PATHS ONLY", "CHỈ ĐƯỜNG DẪN"),
        VaultStatusKind::None => pick(lang, "NOT SAVED", "CHƯA LƯU"),
    };
    let typed_pass = view.mcp_vault_pass_input.read(cx).value().to_string();
    let strength = evaluate_passphrase_strength(&typed_pass);
    let (st_bg, st_fg) = strength_colors(strength);
    let strength_label = pick(lang, strength.label_en(), strength.label_vi());

    let gp_ok = view.mcp_auth_snapshot["google_play"]["key_valid"] == true;
    let gp_enc = view.mcp_auth_snapshot["google_play"]["key_file_encrypted"] == true;
    let gp_embedded = active_prof
        .google_play_service_account_json
        .as_deref()
        .is_some_and(|s| !s.trim().is_empty());
    let gp_email = view.mcp_auth_snapshot["google_play"]["client_email"]
        .as_str()
        .map(str::to_string);
    let gp_err = view.mcp_auth_snapshot["google_play"]["error"]
        .as_str()
        .map(str::to_string);

    let apple_ok = view.mcp_auth_snapshot["app_store_connect"]["key_valid"] == true;
    let apple_enc = view.mcp_auth_snapshot["app_store_connect"]["key_file_encrypted"] == true;
    let apple_embedded = active_prof
        .apple_private_key_pem
        .as_deref()
        .is_some_and(|s| !s.trim().is_empty());
    let apple_issuer_masked = view.mcp_auth_snapshot["app_store_connect"]["issuer_id_masked"]
        .as_str()
        .map(str::to_string);
    let apple_err = view.mcp_auth_snapshot["app_store_connect"]["error"]
        .as_str()
        .map(str::to_string);

    let ai_ready = view.ai_config.is_ready();

    let proj_saved = view.project_path.is_some();
    let proj_vault_count = view
        .workspace
        .projects
        .iter()
        .filter(|r| has_project_encrypted_vault(&r.path))
        .count();

    let effective_scope_code = view.mcp_auth_snapshot["vault"]["scope"]
        .as_str()
        .unwrap_or("none");
    let effective_scope_badge = match effective_scope_code {
        "project_vault" => pick(lang, "PROJECT KEY", "KHÓA DỰ ÁN"),
        "project_plain" => pick(lang, "PROJECT PATHS", "PATH DỰ ÁN"),
        "global_vault" => pick(lang, "GLOBAL KEY", "KHÓA GLOBAL"),
        "global_plain" => pick(lang, "GLOBAL PATHS", "PATH GLOBAL"),
        "env" => "ENV",
        _ => pick(lang, "NO KEY", "CHƯA CÓ KHÓA"),
    };

    let active_vault_path_txt = if is_proj_scope {
        view.mcp_project_vault_path
            .clone()
            .or_else(|| view.project_path.as_deref().and_then(mcp_project_vault_path))
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| {
                pick(
                    lang,
                    "(save project first to assign a vault path)",
                    "(lưu dự án trước để cấp đường dẫn Vault riêng)",
                )
                .to_string()
            })
    } else {
        view.mcp_vault_path
            .clone()
            .or_else(mcp_vault_path)
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "~/.config/shipapp/mcp_vault.enc".to_string())
    };
    let active_plain_path_txt = if is_proj_scope {
        view.project_path
            .as_deref()
            .and_then(mcp_project_plain_config_path)
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "—".to_string())
    } else {
        mcp_plain_config_path()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "~/.config/shipapp/mcp_config.json".to_string())
    };

    let selected_file_info = view.mcp_encrypt_source_path.as_ref().map(|p| {
        let is_enc = std::fs::read(p).is_ok_and(|b| is_encrypted_envelope_bytes(&b));
        (p.display().to_string(), is_enc)
    });

    let diagnostics_json = serde_json::to_string_pretty(&view.mcp_auth_snapshot)
        .unwrap_or_else(|_| "{}".to_string());
    let diagnostics_copy = diagnostics_json.clone();

    let snippet = generate_client_config_snippet(
        view.mcp_selected_client,
        &view.mcp_binary_cmd,
        &view.mcp_binary_args,
        active_prof,
        view.mcp_snippet_use_vault,
    );
    let snippet_copy = snippet.clone();
    let project_flag = if view.mcp_has_project_vault
        && let Some(ref pp) = view.project_path
    {
        format!(" --project \"{}\"", pp.display())
    } else {
        String::new()
    };
    let check_auth_cmd = if view.mcp_binary_args.is_empty() {
        format!("\"{}\" --check-auth{project_flag}", view.mcp_binary_cmd)
    } else {
        format!("\"{}\" mcp check-auth{project_flag}", view.mcp_binary_cmd)
    };
    let check_auth_cmd_copy = check_auth_cmd.clone();

    let client_chips = McpClientKind::ALL
        .iter()
        .map(|&kind| {
            let active = view.mcp_selected_client == kind;
            pill_chip(
                format!("mcp-cli-{}", kind.code()),
                kind.label(),
                active,
                dark,
                cx,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.mcp_selected_client = kind;
                cx.notify();
            }))
        })
        .collect::<Vec<_>>();

    // ------------------------------------------------------------------
    // Left Column: Credential Scope, Encrypted Vault & File Encryptor
    // ------------------------------------------------------------------
    let left_col = div()
        .id("mcp-left-panel")
        .w(px(380.0))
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
        // Credential Scope Card (Per-Project vs Global)
        .child(
            section_card(cx)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .child(section_header(
                            "icons/folders.svg",
                            pick(
                                lang,
                                "Credential Scope (Per-App Keys)",
                                "Phạm vi lưu khóa mã hóa",
                            ),
                            cx,
                        ))
                        .child(badge_tag(
                            format!(
                                "{proj_vault_count} {}",
                                pick(lang, "app keys", "app có key riêng")
                            ),
                            rgba(0x10b98120).into(),
                            rgb(0x34d399).into(),
                        )),
                )
                .child(
                    div()
                        .flex()
                        .gap_1p5()
                        .child(
                            div().flex_1().child(
                                pill_chip(
                                    "mcp-scope-proj",
                                    pick(lang, "This Project", "Khóa riêng dự án"),
                                    is_proj_scope,
                                    dark,
                                    cx,
                                )
                                .w_full()
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.switch_mcp_cred_scope(McpCredScope::Project, window, cx);
                                })),
                            ),
                        )
                        .child(
                            div().flex_1().child(
                                pill_chip(
                                    "mcp-scope-global",
                                    pick(lang, "Global Default", "Khóa Toàn cục"),
                                    !is_proj_scope,
                                    dark,
                                    cx,
                                )
                                .w_full()
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.switch_mcp_cred_scope(McpCredScope::Global, window, cx);
                                })),
                            ),
                        ),
                )
                .child(
                    div()
                        .text_size(px(10.5))
                        .text_color(muted_fg)
                        .child(if is_proj_scope {
                            if proj_saved {
                                format!(
                                    "{}: {} ({})",
                                    pick(lang, "Active app", "Ứng dụng"),
                                    view.project.app_name,
                                    if view.mcp_has_project_vault {
                                        pick(lang, "dedicated encrypted vault", "đang dùng Vault riêng")
                                    } else {
                                        pick(lang, "inherits Global until saved", "đang kế thừa Global cho tới khi lưu")
                                    }
                                )
                            } else {
                                pick(
                                    lang,
                                    "Unsaved project. Save the .shipapp.json file first to isolate keys for this app.",
                                    "Dự án chưa được lưu. Hãy lưu file .shipapp.json trước để tách khóa riêng cho ứng dụng này.",
                                )
                                .to_string()
                            }
                        } else {
                            pick(
                                lang,
                                "Default encrypted vault shared by projects that do not define their own key.",
                                "Vault mã hóa mặc định dùng chung cho các dự án chưa tạo khóa riêng.",
                            )
                            .to_string()
                        }),
                )
                .when(is_proj_scope && !proj_saved, |c| {
                    c.child(
                        Button::new("btn-mcp-save-project-first")
                            .outline()
                            .small()
                            .w_full()
                            .label(pick(lang, "Save Project First (⌘/Ctrl+S)", "Lưu dự án ngay"))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.action_save_project(window, cx);
                            })),
                    )
                }),
        )
        // Vault Card
        .child(
            section_card(cx)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .child(section_header(
                            if vault_status == VaultStatusKind::EncryptedUnlocked {
                                "icons/lock-open.svg"
                            } else {
                                "icons/lock.svg"
                            },
                            if is_proj_scope {
                                pick(lang, "Project Encrypted Vault", "Vault mã hóa của dự án")
                            } else {
                                pick(lang, "Global Encrypted Vault", "Vault mã hóa toàn cục")
                            },
                            cx,
                        ))
                        .child(badge_tag(vault_status_label, v_bg, v_fg)),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_1()
                        .child(badge_tag(
                            "AES-256-GCM",
                            accent_violet_soft(dark),
                            accent_violet_text(dark),
                        ))
                        .child(badge_tag(
                            "PBKDF2 210k",
                            rgba(0x3b82f624).into(),
                            rgb(0x60a5fa).into(),
                        ))
                        .child(badge_tag(
                            "0600 Atomic",
                            rgba(0x10b98120).into(),
                            rgb(0x34d399).into(),
                        )),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(field_label(
                            pick(lang, "Master Passphrase", "Mật khẩu chính (Vault)"),
                            cx,
                        ))
                        .child(badge_tag(strength_label, st_bg, st_fg)),
                )
                .child(Input::new(&view.mcp_vault_pass_input).small().mask_toggle())
                .child(field_label(
                    pick(
                        lang,
                        "Confirm Passphrase (required when creating/changing)",
                        "Xác nhận mật khẩu (bắt buộc khi tạo/đổi)",
                    ),
                    cx,
                ))
                .child(
                    Input::new(&view.mcp_vault_pass_confirm_input)
                        .small()
                        .mask_toggle(),
                )
                .child(
                    div()
                        .flex()
                        .gap_1p5()
                        .pt_0p5()
                        .child(
                            div().flex_1().child(
                                Button::new("btn-mcp-vault-save")
                                    .primary()
                                    .small()
                                    .w_full()
                                    .label(if is_proj_scope {
                                        pick(lang, "Save Project Key", "Lưu khóa dự án")
                                    } else {
                                        pick(lang, "Save Global Vault", "Lưu Vault Global")
                                    })
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.save_mcp_encrypted_vault(window, cx);
                                    })),
                            ),
                        )
                        .child(
                            div().flex_1().child(
                                Button::new("btn-mcp-vault-unlock")
                                    .outline()
                                    .small()
                                    .w_full()
                                    .label(pick(lang, "Unlock", "Mở khóa"))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.unlock_mcp_vault(window, cx);
                                    })),
                            ),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .gap_1p5()
                        .child(
                            div().flex_1().child(
                                Button::new("btn-mcp-vault-lock")
                                    .outline()
                                    .small()
                                    .w_full()
                                    .label(pick(lang, "Lock & Wipe RAM", "Khóa & xóa RAM"))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.lock_and_wipe_mcp_vault(window, cx);
                                    })),
                            ),
                        )
                        .child(
                            div().flex_1().child(
                                Button::new("btn-mcp-save-paths")
                                    .outline()
                                    .small()
                                    .w_full()
                                    .label(pick(lang, "Save Paths Only", "Chỉ lưu đường dẫn"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.save_mcp_plain_paths(cx);
                                    })),
                            ),
                        ),
                )
                .child(
                    Button::new("btn-mcp-vault-delete")
                        .outline()
                        .small()
                        .w_full()
                        .label(if is_proj_scope {
                            pick(lang, "Delete Project Vault", "Xóa Vault riêng dự án")
                        } else {
                            pick(lang, "Delete Global Vault", "Xóa Vault toàn cục")
                        })
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.delete_mcp_vault_files(window, cx);
                        })),
                )
                .child(
                    div()
                        .text_size(px(10.0))
                        .text_color(muted_fg)
                        .child(format!(
                            "Vault: {active_vault_path_txt}\nPaths: {active_plain_path_txt}\n{}",
                            pick(
                                lang,
                                "Keys are NEVER saved inside .shipapp.json. Embedded keys are zeroized when locked.",
                                "Khóa KHÔNG BAO GIỜ lưu trong .shipapp.json. Private key tự động xóa khỏi RAM khi khóa.",
                            )
                        )),
                ),
        )
        // Standalone File Encryptor Card
        .child(
            section_card(cx)
                .child(section_header(
                    "icons/file-lock.svg",
                    pick(
                        lang,
                        "Credential File Encryptor (.shipapp.enc)",
                        "Mã hóa file khóa (.shipapp.enc)",
                    ),
                    cx,
                ))
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(muted_fg)
                        .child(pick(
                            lang,
                            "Encrypt Google Play JSON or Apple .p8 files with AES-256-GCM. shipapp-mcp decrypts .shipapp.enc directly in memory via SHIPAPP_VAULT_PASSPHRASE.",
                            "Mã hóa file JSON Google Play hoặc .p8 Apple bằng AES-256-GCM. shipapp-mcp tự giải mã trực tiếp trong RAM qua SHIPAPP_VAULT_PASSPHRASE.",
                        )),
                )
                .child(
                    Button::new("btn-mcp-file-browse")
                        .outline()
                        .small()
                        .w_full()
                        .label(pick(lang, "Browse Source File…", "Chọn file nguồn…"))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.browse_file_for_encryption(window, cx);
                        })),
                )
                .when_some(selected_file_info, |card, (path_str, is_enc)| {
                    card.child(
                        div()
                            .p_2()
                            .rounded_md()
                            .border_1()
                            .border_color(border_col)
                            .bg(sec_bg.opacity(0.35))
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(badge_tag(
                                        if is_enc {
                                            "ENCRYPTED (.shipapp.enc)"
                                        } else {
                                            "PLAINTEXT FILE"
                                        },
                                        if is_enc {
                                            rgba(0x10b98126).into()
                                        } else {
                                            rgba(0xf59e0b26).into()
                                        },
                                        if is_enc {
                                            rgb(0x34d399).into()
                                        } else {
                                            rgb(0xfbbf24).into()
                                        },
                                    )),
                            )
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(fg_col)
                                    .child(path_str),
                            ),
                    )
                })
                .child(field_label(
                    pick(
                        lang,
                        "File Passphrase (optional; defaults to Vault)",
                        "Mật khẩu file (để trống = dùng Vault)",
                    ),
                    cx,
                ))
                .child(Input::new(&view.mcp_file_pass_input).small().mask_toggle())
                .child(
                    div()
                        .flex()
                        .gap_1p5()
                        .child(
                            div().flex_1().child(
                                Button::new("btn-mcp-file-encrypt")
                                    .primary()
                                    .small()
                                    .w_full()
                                    .disabled(view.mcp_encrypt_source_path.is_none())
                                    .label(pick(lang, "Encrypt File", "Mã hóa file"))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.encrypt_selected_file_dialog(window, cx);
                                    })),
                            ),
                        )
                        .child(
                            div().flex_1().child(
                                Button::new("btn-mcp-file-decrypt")
                                    .outline()
                                    .small()
                                    .w_full()
                                    .disabled(view.mcp_encrypt_source_path.is_none())
                                    .label(pick(lang, "Decrypt File", "Giải mã file"))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.decrypt_selected_file_dialog(window, cx);
                                    })),
                            ),
                        ),
                ),
        );

    // ------------------------------------------------------------------
    // Right Column: Header, Store Credentials, Diagnostics, Client Snippets
    // (Publish & Store Sync moved to Export & Validate → Publish via MCP)
    // ------------------------------------------------------------------
    let right_col = div()
        .id("mcp-right-panel")
        .flex_1()
        .min_w_0()
        .h_full()
        .overflow_y_scroll()
        .bg(bg_col)
        .p_5()
        .flex()
        .flex_col()
        .gap_4()
        // Header Banner
        .child(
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
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .flex_wrap()
                                .child(ui_icon("icons/plug.svg", 18.0, accent_violet()))
                                .child(
                                    div()
                                        .text_lg()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(fg_col)
                                        .child(pick(
                                            lang,
                                            "MCP Configuration & Key Security",
                                            "Cấu hình MCP & Bảo mật khóa",
                                        )),
                                )
                                .child(badge_tag(
                                    "51 Tools",
                                    accent_violet_soft(dark),
                                    accent_violet_text(dark),
                                ))
                                .child(badge_tag(
                                    effective_scope_badge,
                                    rgba(0x3b82f624).into(),
                                    rgb(0x60a5fa).into(),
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
                                ))
                                .child(badge_tag(
                                    if ai_ready { "AI OK" } else { "AI --" },
                                    if ai_ready {
                                        rgba(0x10b98126).into()
                                    } else {
                                        rgba(0x64748b28).into()
                                    },
                                    if ai_ready {
                                        rgb(0x34d399).into()
                                    } else {
                                        muted_fg
                                    },
                                )),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(muted_fg)
                                .child(pick(
                                    lang,
                                    "Configure encrypted Google Play & Apple keys per app or globally. Publishing & live MCP process logs live under Export → Publish via MCP.",
                                    "Cấu hình khóa Google Play & Apple mã hóa riêng cho từng dự án hoặc toàn cục. Chức năng publish và theo dõi log/hành trình MCP nằm ở tab Xuất & Kiểm tra → Publish bằng MCP.",
                                )),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            Button::new("btn-mcp-goto-publish")
                                .outline()
                                .small()
                                .label(pick(lang, "Publish via MCP →", "Publish bằng MCP →"))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.active_tab = ActiveTab::Export;
                                    this.export_sub_tab = ExportSubTab::PublishMcp;
                                    this.refresh_mcp_auth_status(cx);
                                    cx.notify();
                                })),
                        )
                        .child(
                            Button::new("btn-mcp-verify-auth")
                                .primary()
                                .small()
                                .label(pick(lang, "Verify Auth", "Kiểm tra Auth"))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.refresh_mcp_auth_status(cx);
                                    this.mcp_error = None;
                                    this.mcp_status_message = Some(
                                        pick(
                                            this.ui_lang,
                                            "Refreshed credential & vault diagnostics (zero secrets exposed).",
                                            "Đã kiểm tra lại khóa xác thực và trạng thái Vault (không lộ secret).",
                                        )
                                        .to_string(),
                                    );
                                    cx.notify();
                                })),
                        ),
                ),
        )
        // Error / Status banners
        .when_some(view.mcp_error.clone(), |d, err| {
            let dismiss = div()
                .id("mcp-dismiss-err")
                .cursor_pointer()
                .child(ui_icon("icons/x.svg", 13.0, muted_fg))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.mcp_error = None;
                    cx.notify();
                }))
                .into_any_element();
            d.child(error_banner("mcp-err", err, lang, Some(dismiss)))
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
                            .child(ui_icon("icons/circle-check.svg", 14.0, rgb(0x34d399).into()))
                            .child(div().text_xs().text_color(rgb(0x6ee7b7)).child(msg)),
                    )
                    .child(
                        div()
                            .id("mcp-dismiss-ok")
                            .cursor_pointer()
                            .child(ui_icon("icons/x.svg", 13.0, muted_fg))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.mcp_status_message = None;
                                cx.notify();
                            })),
                    ),
            )
        })
        // Scope inheritance notice
        .when(is_proj_scope && !view.mcp_has_project_vault, |d| {
            d.child(
                div()
                    .px_3()
                    .py_2()
                    .rounded_lg()
                    .border_1()
                    .border_color(rgba(0x3b82f644))
                    .bg(rgba(0x3b82f614))
                    .text_xs()
                    .text_color(rgb(0x93c5fd))
                    .child(pick(
                        lang,
                        "This project does not have a dedicated encrypted vault yet. It currently inherits Global Default keys. Enter this app's keys below and click 'Save Project Key' to isolate & encrypt them.",
                        "Dự án này chưa có Vault mã hóa riêng nên hiện đang kế thừa khóa Global Default. Nhập khóa riêng của ứng dụng bên dưới và nhấn 'Lưu khóa dự án' để tách biệt & mã hóa AES-256-GCM.",
                    )),
            )
        })
        // Row 1: Google Play & Apple App Store Connect cards
        .child(
            div()
                .flex()
                .gap_3()
                // Google Play Card
                .child(
                    div().flex_1().min_w_0().child(
                        section_card(cx)
                            .h_full()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap_2()
                                    .child(section_header(
                                        "icons/shield-check.svg",
                                        "Google Play Console",
                                        cx,
                                    ))
                                    .child(
                                        div()
                                            .flex()
                                            .gap_1()
                                            .when(gp_embedded, |r| {
                                                r.child(badge_tag(
                                                    "IN VAULT",
                                                    accent_violet_soft(dark),
                                                    accent_violet_text(dark),
                                                ))
                                            })
                                            .when(gp_enc, |r| {
                                                r.child(badge_tag(
                                                    "ENC FILE",
                                                    rgba(0x10b98120).into(),
                                                    rgb(0x34d399).into(),
                                                ))
                                            })
                                            .child(badge_tag(
                                                if gp_ok { "VALID" } else { "UNSET" },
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
                                    ),
                            )
                            .child(field_label(
                                pick(lang, "Default Package Name", "Package Name mặc định"),
                                cx,
                            ))
                            .child(Input::new(&view.mcp_gp_pkg_input).small())
                            .child(field_label(
                                pick(
                                    lang,
                                    "Service Account File (.json or .shipapp.enc)",
                                    "File Service Account (.json hoặc .shipapp.enc)",
                                ),
                                cx,
                            ))
                            .child(Input::new(&view.mcp_gp_sa_path_input).small())
                            .child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .gap_1p5()
                                    .child(
                                        Button::new("btn-mcp-gp-browse")
                                            .outline()
                                            .xsmall()
                                            .label(pick(lang, "Browse…", "Chọn file…"))
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.browse_mcp_google_play_file(window, cx);
                                            })),
                                    )
                                    .child(
                                        Button::new("btn-mcp-gp-import")
                                            .outline()
                                            .xsmall()
                                            .label(pick(
                                                lang,
                                                "Import into Vault",
                                                "Nạp vào Vault",
                                            ))
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.import_google_play_key_into_vault(window, cx);
                                            })),
                                    )
                                    .when(gp_embedded, |r| {
                                        r.child(
                                            Button::new("btn-mcp-gp-clear-emb")
                                                .outline()
                                                .xsmall()
                                                .label(pick(
                                                    lang,
                                                    "Remove Vault Copy",
                                                    "Gỡ khỏi Vault",
                                                ))
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.clear_embedded_google_play_key(cx);
                                                })),
                                        )
                                    }),
                            )
                            .child(field_label("API Base URL", cx))
                            .child(Input::new(&view.mcp_gp_base_url_input).small())
                            .when_some(gp_email, |c, email| {
                                c.child(
                                    div()
                                        .text_size(px(10.5))
                                        .text_color(rgb(0x34d399))
                                        .child(format!("Service account: {email}")),
                                )
                            })
                            .when_some(gp_err, |c, err| {
                                let copy_err = err.clone();
                                c.child(
                                    div()
                                        .flex()
                                        .items_start()
                                        .justify_between()
                                        .gap_2()
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .text_size(px(10.5))
                                                .text_color(rgb(0xfca5a5))
                                                .child(err),
                                        )
                                        .child(compact_copy_error_btn(
                                            "mcp-gp-err-copy",
                                            copy_err,
                                            lang,
                                        )),
                                )
                            }),
                    ),
                )
                // Apple App Store Connect Card
                .child(
                    div().flex_1().min_w_0().child(
                        section_card(cx)
                            .h_full()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap_2()
                                    .child(section_header(
                                        "icons/key-round.svg",
                                        "Apple App Store Connect",
                                        cx,
                                    ))
                                    .child(
                                        div()
                                            .flex()
                                            .gap_1()
                                            .when(apple_embedded, |r| {
                                                r.child(badge_tag(
                                                    "IN VAULT",
                                                    accent_violet_soft(dark),
                                                    accent_violet_text(dark),
                                                ))
                                            })
                                            .when(apple_enc, |r| {
                                                r.child(badge_tag(
                                                    "ENC FILE",
                                                    rgba(0x10b98120).into(),
                                                    rgb(0x34d399).into(),
                                                ))
                                            })
                                            .child(badge_tag(
                                                if apple_ok { "VALID" } else { "UNSET" },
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
                                    ),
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
                                            .child(field_label("Issuer ID (UUID)", cx))
                                            .child(
                                                Input::new(&view.mcp_apple_issuer_input)
                                                    .small()
                                                    .mask_toggle(),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .w(px(120.0))
                                            .flex()
                                            .flex_col()
                                            .gap_1()
                                            .child(field_label("Key ID", cx))
                                            .child(Input::new(&view.mcp_apple_key_id_input).small()),
                                    ),
                            )
                            .child(field_label(
                                pick(lang, "Default App ID (numeric)", "App ID mặc định"),
                                cx,
                            ))
                            .child(Input::new(&view.mcp_apple_app_id_input).small())
                            .child(field_label(
                                pick(
                                    lang,
                                    "AuthKey Private Key (.p8 or .shipapp.enc)",
                                    "File khóa AuthKey (.p8 hoặc .shipapp.enc)",
                                ),
                                cx,
                            ))
                            .child(Input::new(&view.mcp_apple_key_path_input).small())
                            .child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .gap_1p5()
                                    .child(
                                        Button::new("btn-mcp-apple-browse")
                                            .outline()
                                            .xsmall()
                                            .label(pick(lang, "Browse…", "Chọn file…"))
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.browse_mcp_apple_p8_file(window, cx);
                                            })),
                                    )
                                    .child(
                                        Button::new("btn-mcp-apple-import")
                                            .outline()
                                            .xsmall()
                                            .label(pick(
                                                lang,
                                                "Import into Vault",
                                                "Nạp vào Vault",
                                            ))
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.import_apple_p8_into_vault(window, cx);
                                            })),
                                    )
                                    .when(apple_embedded, |r| {
                                        r.child(
                                            Button::new("btn-mcp-apple-clear-emb")
                                                .outline()
                                                .xsmall()
                                                .label(pick(
                                                    lang,
                                                    "Remove Vault Copy",
                                                    "Gỡ khỏi Vault",
                                                ))
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.clear_embedded_apple_key(cx);
                                                })),
                                        )
                                    }),
                            )
                            .child(field_label("API Base URL", cx))
                            .child(Input::new(&view.mcp_apple_base_url_input).small())
                            .when_some(apple_issuer_masked, |c, masked| {
                                c.child(
                                    div()
                                        .text_size(px(10.5))
                                        .text_color(rgb(0x34d399))
                                        .child(format!("Issuer: {masked}")),
                                )
                            })
                            .when_some(apple_err, |c, err| {
                                let copy_err = err.clone();
                                c.child(
                                    div()
                                        .flex()
                                        .items_start()
                                        .justify_between()
                                        .gap_2()
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .text_size(px(10.5))
                                                .text_color(rgb(0xfca5a5))
                                                .child(err),
                                        )
                                        .child(compact_copy_error_btn(
                                            "mcp-apple-err-copy",
                                            copy_err,
                                            lang,
                                        )),
                                )
                            }),
                    ),
                ),
        )
        // Security Guardrails & Live Auth Diagnostics
        .child(
            section_card(cx)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(section_header(
                            "icons/terminal.svg",
                            pick(
                                lang,
                                "Security Guardrails & Live Auth Diagnostics (Redacted)",
                                "Chốt bảo mật & Chẩn đoán Auth (đã ẩn secret)",
                            ),
                            cx,
                        ))
                        .child(
                            Button::new("btn-mcp-copy-diag")
                                .outline()
                                .xsmall()
                                .label(pick(lang, "Copy JSON", "Copy JSON"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.copy_mcp_text(
                                        "diagnostics JSON",
                                        diagnostics_copy.clone(),
                                        cx,
                                    );
                                })),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_1p5()
                        .child(badge_tag(
                            "AES-256-GCM + AAD",
                            rgba(0x10b98120).into(),
                            rgb(0x34d399).into(),
                        ))
                        .child(badge_tag(
                            "Per-App Vault Isolation",
                            rgba(0x10b98120).into(),
                            rgb(0x34d399).into(),
                        ))
                        .child(badge_tag(
                            "0600 Atomic Writes",
                            rgba(0x10b98120).into(),
                            rgb(0x34d399).into(),
                        ))
                        .child(badge_tag(
                            "No Secrets in .shipapp.json",
                            rgba(0x3b82f624).into(),
                            rgb(0x60a5fa).into(),
                        )),
                )
                .child(
                    div()
                        .id("mcp-diag-scroll")
                        .max_h(px(200.0))
                        .overflow_y_scroll()
                        .p_2p5()
                        .rounded_lg()
                        .border_1()
                        .border_color(border_col)
                        .bg(sec_bg.opacity(0.35))
                        .text_size(px(10.5))
                        .text_color(fg_col)
                        .child(diagnostics_json),
                ),
        )
        // 1-Click MCP Client Config Generator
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
                            "icons/copy.svg",
                            pick(
                                lang,
                                "1-Click Client Config (Zero Secrets)",
                                "Tạo cấu hình 1 chạm cho AI Client (không chứa secret)",
                            ),
                            cx,
                        ))
                        .child(
                            div()
                                .flex()
                                .gap_1()
                                .child(
                                    pill_chip(
                                        "mcp-mode-vault",
                                        pick(lang, "Vault Mode", "Dùng Vault"),
                                        view.mcp_snippet_use_vault,
                                        dark,
                                        cx,
                                    )
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.mcp_snippet_use_vault = true;
                                        cx.notify();
                                    })),
                                )
                                .child(
                                    pill_chip(
                                        "mcp-mode-paths",
                                        pick(lang, "File Paths", "Đường dẫn file"),
                                        !view.mcp_snippet_use_vault,
                                        dark,
                                        cx,
                                    )
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.mcp_snippet_use_vault = false;
                                        cx.notify();
                                    })),
                                ),
                        ),
                )
                .child(div().flex().flex_wrap().gap_1p5().children(client_chips))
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
                                    pick(lang, "MCP Binary Path", "Đường dẫn binary shipapp-mcp"),
                                    cx,
                                ))
                                .child(Input::new(&view.mcp_binary_path_input).small()),
                        )
                        .child(
                            Button::new("btn-mcp-detect-bin")
                                .outline()
                                .small()
                                .label(pick(lang, "Auto-Detect", "Tự nhận diện"))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.detect_and_fill_mcp_binary(window, cx);
                                })),
                        ),
                )
                .child(
                    div()
                        .p_2p5()
                        .rounded_lg()
                        .border_1()
                        .border_color(border_col)
                        .bg(sec_bg.opacity(0.35))
                        .text_size(px(11.0))
                        .text_color(fg_col)
                        .child(snippet),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_2()
                        .child(
                            Button::new("btn-mcp-copy-snippet")
                                .primary()
                                .small()
                                .label(pick(lang, "Copy Client Config", "Copy cấu hình Client"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.copy_mcp_text(
                                        "MCP client config",
                                        snippet_copy.clone(),
                                        cx,
                                    );
                                })),
                        )
                        .child(
                            Button::new("btn-mcp-copy-check")
                                .outline()
                                .small()
                                .label(pick(lang, "Copy --check-auth", "Copy lệnh --check-auth"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.copy_mcp_text(
                                        "--check-auth command",
                                        check_auth_cmd_copy.clone(),
                                        cx,
                                    );
                                })),
                        ),
                )
                .child(
                    div()
                        .text_size(px(10.0))
                        .text_color(muted_fg)
                        .child(format!("Check command: {check_auth_cmd}")),
                ),
        );

    div()
        .size_full()
        .flex()
        .overflow_hidden()
        .child(left_col)
        .child(right_col)
}

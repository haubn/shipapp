use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Input, Textarea};
use gpui_kit::component::notification::Notification;
use gpui_kit::component::{ActiveTheme, Disableable, Sizable, WindowExt};
use gpui_kit::{
    App, ClipboardItem, Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    PathPromptOptions, StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
    rgb, rgba,
};
use shipapp_core::{LocaleEntry, UiLang, find_store_locale};
use shipapp_mcp::config::{AppStoreConnectConfig, GooglePlayConfig, StoreConfig};
use shipapp_mcp::{
    ENCRYPTED_FILE_EXT, McpClientKind, McpProfileConfig, PassphraseStrength, SyncBothStoresOptions,
    VaultStatusKind, decrypt_file, delete_saved_mcp_configs, detect_mcp_binary_command,
    encrypt_file, evaluate_passphrase_strength, generate_client_config_snippet,
    is_encrypted_envelope_bytes, load_mcp_profile, mcp_plain_config_path, mcp_vault_path,
    save_mcp_profile_encrypted, save_mcp_profile_plain_paths,
};
use std::path::PathBuf;

use crate::ui::helpers::{
    accent_violet, accent_violet_soft, accent_violet_text, badge_tag, compact_copy_error_btn,
    error_banner, field_label, pill_chip, section_card, section_header, ui_icon,
};
use crate::ui::{McpSubTab, McpSyncPlatform, ShipAppView};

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

fn sync_platform_code(p: McpSyncPlatform) -> &'static str {
    match p {
        McpSyncPlatform::Both => "both",
        McpSyncPlatform::GooglePlay => "google_play",
        McpSyncPlatform::AppStore => "app_store",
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
// MCP & Encrypted Vault Actions on ShipAppView
// ---------------------------------------------------------------------------
impl ShipAppView {
    pub fn is_mcp_any_store_ready(&self) -> bool {
        self.mcp_auth_snapshot["google_play"]["key_valid"] == true
            || self.mcp_auth_snapshot["app_store_connect"]["key_valid"] == true
    }

    pub fn sync_mcp_inputs_from_profile(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let prev = self.syncing_inputs;
        self.syncing_inputs = true;

        let gp_pkg = self
            .mcp_profile
            .google_play_default_package_name
            .clone()
            .unwrap_or_default();
        let gp_path = self
            .mcp_profile
            .google_play_service_account_path
            .clone()
            .unwrap_or_default();
        let gp_base = self
            .mcp_profile
            .google_play_api_base_url
            .clone()
            .unwrap_or_else(|| shipapp_mcp::config::DEFAULT_GOOGLE_PLAY_API_BASE_URL.to_string());

        let apple_issuer = self
            .mcp_profile
            .apple_issuer_id
            .clone()
            .unwrap_or_default();
        let apple_key_id = self.mcp_profile.apple_key_id.clone().unwrap_or_default();
        let apple_p8_path = self
            .mcp_profile
            .apple_private_key_path
            .clone()
            .unwrap_or_default();
        let apple_app_id = self
            .mcp_profile
            .apple_default_app_id
            .clone()
            .unwrap_or_default();
        let apple_base = self
            .mcp_profile
            .apple_api_base_url
            .clone()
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

    pub fn read_mcp_inputs_into_profile(&mut self, cx: &Context<Self>) {
        self.mcp_profile.google_play_default_package_name =
            opt_non_empty(self.mcp_gp_pkg_input.read(cx).value().to_string());
        self.mcp_profile.google_play_service_account_path =
            opt_non_empty(self.mcp_gp_sa_path_input.read(cx).value().to_string());
        self.mcp_profile.google_play_api_base_url =
            opt_non_empty(self.mcp_gp_base_url_input.read(cx).value().to_string());

        self.mcp_profile.apple_issuer_id =
            opt_non_empty(self.mcp_apple_issuer_input.read(cx).value().to_string());
        self.mcp_profile.apple_key_id =
            opt_non_empty(self.mcp_apple_key_input_or_id(cx).to_string());
        self.mcp_profile.apple_private_key_path =
            opt_non_empty(self.mcp_apple_key_path_input.read(cx).value().to_string());
        self.mcp_profile.apple_default_app_id =
            opt_non_empty(self.mcp_apple_app_id_input.read(cx).value().to_string());
        self.mcp_profile.apple_api_base_url =
            opt_non_empty(self.mcp_apple_base_url_input.read(cx).value().to_string());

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

    fn mcp_apple_key_input_or_id(&self, cx: &Context<Self>) -> String {
        self.mcp_apple_key_id_input.read(cx).value().to_string()
    }

    pub fn refresh_mcp_auth_status(&mut self, cx: &mut Context<Self>) {
        self.read_mcp_inputs_into_profile(cx);
        let pass = self
            .mcp_vault_passphrase
            .clone()
            .or_else(|| {
                let typed = self.mcp_vault_pass_input.read(cx).value().to_string();
                (!typed.is_empty()).then_some(typed)
            })
            .or_else(|| {
                let fpass = self.mcp_file_pass_input.read(cx).value().to_string();
                (!fpass.is_empty()).then_some(fpass)
            });
        let cfg = StoreConfig::from_profile(&self.mcp_profile, pass, self.mcp_vault_status);
        self.mcp_auth_snapshot = cfg.auth_status_json();
    }

    fn effective_file_passphrase(&self, cx: &Context<Self>) -> Option<String> {
        let file_pass = self.mcp_file_pass_input.read(cx).value().to_string();
        if !file_pass.is_empty() {
            return Some(file_pass);
        }
        let vault_typed = self.mcp_vault_pass_input.read(cx).value().to_string();
        if !vault_typed.is_empty() {
            return Some(vault_typed);
        }
        self.mcp_vault_passphrase.clone()
    }

    pub fn unlock_mcp_vault(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let pass = self.mcp_vault_pass_input.read(cx).value().to_string();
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
        let loaded = load_mcp_profile(Some(&pass));
        match loaded.status {
            VaultStatusKind::EncryptedUnlocked => {
                self.mcp_profile = loaded.profile;
                self.mcp_vault_status = VaultStatusKind::EncryptedUnlocked;
                self.mcp_vault_path = loaded.vault_path;
                self.mcp_vault_passphrase = Some(pass);
                self.mcp_snippet_use_vault = true;
                self.mcp_error = None;
                self.mcp_status_message = Some(
                    pick(
                        self.ui_lang,
                        "Vault unlocked in memory (AES-256-GCM verified).",
                        "Đã mở khóa Vault trong RAM (đã xác thực AES-256-GCM).",
                    )
                    .to_string(),
                );
                self.sync_mcp_inputs_from_profile(window, cx);
                self.refresh_mcp_auth_status(cx);
            }
            _ => {
                self.mcp_vault_status = loaded.status;
                self.mcp_error = Some(
                    loaded.error.unwrap_or_else(|| {
                        "Failed to unlock vault: incorrect passphrase.".to_string()
                    }),
                );
                self.mcp_status_message = None;
            }
        }
        cx.notify();
    }

    pub fn save_mcp_encrypted_vault(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.read_mcp_inputs_into_profile(cx);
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
        let creating_new = self.mcp_vault_status != VaultStatusKind::EncryptedUnlocked;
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
        match save_mcp_profile_encrypted(&self.mcp_profile, &pass) {
            Ok(vp) => {
                self.mcp_vault_status = VaultStatusKind::EncryptedUnlocked;
                self.mcp_vault_path = Some(vp.clone());
                self.mcp_vault_passphrase = Some(pass);
                self.mcp_snippet_use_vault = true;
                self.mcp_vault_pass_confirm_input
                    .update(cx, |s, cx| s.set_value("", window, cx));
                self.mcp_error = None;
                self.mcp_status_message = Some(format!(
                    "{} → {}",
                    pick(
                        self.ui_lang,
                        "Saved AES-256-GCM encrypted vault (0600, plain config removed)",
                        "Đã lưu Vault mã hóa AES-256-GCM (quyền 0600, đã xóa file thường)"
                    ),
                    vp.display()
                ));
                self.refresh_mcp_auth_status(cx);
            }
            Err(err) => {
                self.mcp_error = Some(err.to_string());
                self.mcp_status_message = None;
            }
        }
        cx.notify();
    }

    pub fn save_mcp_plain_paths(&mut self, cx: &mut Context<Self>) {
        self.read_mcp_inputs_into_profile(cx);
        match save_mcp_profile_plain_paths(&self.mcp_profile) {
            Ok(pp) => {
                if self.mcp_vault_path.as_ref().is_none_or(|v| !v.is_file()) {
                    self.mcp_vault_status = VaultStatusKind::PlainPathsOnly;
                }
                self.mcp_error = None;
                self.mcp_status_message = Some(format!(
                    "{} → {}",
                    pick(
                        self.ui_lang,
                        "Saved non-secret paths config (0600)",
                        "Đã lưu file cấu hình đường dẫn (0600, không chứa private key)"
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
        cx.notify();
    }

    pub fn lock_and_wipe_mcp_vault(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.mcp_profile.scrub_secrets();
        if let Some(ref mut pass) = self.mcp_vault_passphrase {
            shipapp_mcp::vault::zeroize_string(pass);
        }
        self.mcp_vault_passphrase = None;
        self.mcp_vault_pass_input
            .update(cx, |s, cx| s.set_value("", window, cx));
        self.mcp_vault_pass_confirm_input
            .update(cx, |s, cx| s.set_value("", window, cx));
        self.mcp_file_pass_input
            .update(cx, |s, cx| s.set_value("", window, cx));

        let loaded = load_mcp_profile(None);
        self.mcp_profile = loaded.profile;
        self.mcp_vault_status = loaded.status;
        self.mcp_vault_path = loaded.vault_path;
        self.sync_mcp_inputs_from_profile(window, cx);
        self.refresh_mcp_auth_status(cx);
        self.mcp_error = None;
        self.mcp_status_message = Some(
            pick(
                self.ui_lang,
                "Vault locked and all in-memory secrets/passphrases wiped.",
                "Đã khóa Vault và xóa sạch mật khẩu/private key khỏi RAM.",
            )
            .to_string(),
        );
        cx.notify();
    }

    pub fn delete_mcp_vault_files(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match delete_saved_mcp_configs() {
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
                self.sync_mcp_inputs_from_profile(window, cx);
                self.refresh_mcp_auth_status(cx);
                self.mcp_error = None;
                self.mcp_status_message = Some(
                    pick(
                        self.ui_lang,
                        "Deleted saved MCP vault and local config files.",
                        "Đã xóa file Vault mã hóa và cấu hình MCP cục bộ.",
                    )
                    .to_string(),
                );
            }
            Err(err) => {
                self.mcp_error = Some(err.to_string());
            }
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
                                    if let Some(ref mut old) =
                                        view.mcp_profile.google_play_service_account_json
                                    {
                                        shipapp_mcp::vault::zeroize_string(old);
                                    }
                                    view.mcp_profile.google_play_service_account_json = Some(raw);
                                    view.mcp_error = None;
                                    view.mcp_status_message = Some(format!(
                                        "{} ({email}). {}",
                                        pick(
                                            view.ui_lang,
                                            "Verified & staged Google Play RSA key in memory",
                                            "Đã xác thực & nạp khóa RSA Google Play vào bộ nhớ"
                                        ),
                                        pick(
                                            view.ui_lang,
                                            "Click 'Save Encrypted Vault' to encrypt it on disk.",
                                            "Nhấn 'Lưu Vault mã hóa' để mã hóa AES-256-GCM xuống ổ cứng."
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
        if let Some(ref mut s) = self.mcp_profile.google_play_service_account_json {
            shipapp_mcp::vault::zeroize_string(s);
        }
        self.mcp_profile.google_play_service_account_json = None;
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
                                    if let Some(ref mut old) =
                                        view.mcp_profile.apple_private_key_pem
                                    {
                                        shipapp_mcp::vault::zeroize_string(old);
                                    }
                                    view.mcp_profile.apple_private_key_pem = Some(pem);
                                    view.mcp_error = None;
                                    view.mcp_status_message = Some(
                                        pick(
                                            view.ui_lang,
                                            "Verified & staged Apple P-256 key in memory. Click 'Save Encrypted Vault' to encrypt it on disk.",
                                            "Đã xác thực & nạp khóa Apple P-256 vào bộ nhớ. Nhấn 'Lưu Vault mã hóa' để mã hóa AES-256-GCM xuống ổ cứng.",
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
        if let Some(ref mut s) = self.mcp_profile.apple_private_key_pem {
            shipapp_mcp::vault::zeroize_string(s);
        }
        self.mcp_profile.apple_private_key_pem = None;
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

    fn effective_store_config_for_sync(&mut self, cx: &mut Context<Self>) -> StoreConfig {
        self.read_mcp_inputs_into_profile(cx);
        let pass = self.effective_file_passphrase(cx);
        let mut cfg = StoreConfig::from_profile(&self.mcp_profile, pass, self.mcp_vault_status);
        let env_cfg = StoreConfig::from_env();
        if cfg.google_play.service_account_path.is_none()
            && cfg.google_play.service_account_json.is_none()
            && cfg.google_play.access_token.is_none()
        {
            cfg.google_play.service_account_path = env_cfg.google_play.service_account_path;
            cfg.google_play.service_account_json = env_cfg.google_play.service_account_json;
            cfg.google_play.access_token = env_cfg.google_play.access_token;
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
        }
        if cfg.app_store.default_app_id.is_none() {
            cfg.app_store.default_app_id = env_cfg.app_store.default_app_id;
        }
        cfg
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
                        view.mcp_status_message = Some(format!(
                            "{} {count}{editable_hint}",
                            pick(
                                view.ui_lang,
                                "Loaded App Store versions:",
                                "Đã tải số phiên bản App Store:",
                            )
                        ));
                    }
                    Err(err) => {
                        view.mcp_error = Some(err.to_string());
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
                            view.mcp_status_message = Some(format!(
                                "{} {merged_count} {}",
                                pick(view.ui_lang, "Pulled & merged", "Đã kéo & gộp"),
                                pick(view.ui_lang, "locale(s) from store(s).", "ngôn ngữ từ Store.")
                            ));
                        }
                        if let Some(errs) = pulled.summary.get("errors").and_then(|v| v.as_array())
                            && !errs.is_empty()
                        {
                            let msg = errs
                                .iter()
                                .filter_map(|v| v.as_str())
                                .collect::<Vec<_>>()
                                .join(" | ");
                            view.mcp_error = Some(msg);
                        } else {
                            view.mcp_error = None;
                        }
                    }
                    Err(err) => {
                        view.mcp_error = Some(err.to_string());
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn run_mcp_store_sync(&mut self, dry_run: bool, cx: &mut Context<Self>) {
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

        self.mcp_sync_busy = true;
        self.mcp_sync_busy_label = if dry_run {
            pick(
                self.ui_lang,
                "Building dry-run sync plan (exporting Fastlane assets)…",
                "Đang tạo kế hoạch dry-run (xuất asset Fastlane)…",
            )
            .to_string()
        } else {
            pick(
                self.ui_lang,
                "Syncing metadata & images to selected store(s)…",
                "Đang đồng bộ nội dung & hình ảnh lên Store…",
            )
            .to_string()
        };
        self.mcp_error = None;
        cx.notify();

        let task = cx.background_executor().spawn(async move {
            shipapp_mcp::sync_project_to_stores_blocking(
                cfg,
                project,
                assets_base_dir,
                project_label,
                &opts,
            )
        });
        cx.spawn(async move |this, cx| {
            let res = task.await;
            let _ = this.update(cx, |view, cx| {
                view.mcp_sync_busy = false;
                view.mcp_sync_busy_label.clear();
                match res {
                    Ok(val) => {
                        let ok = val.get("all_succeeded").and_then(|v| v.as_bool()) == Some(true);
                        let report =
                            serde_json::to_string_pretty(&val).unwrap_or_else(|_| "{}".to_string());
                        view.mcp_sync_last_report = Some(report);
                        if ok {
                            view.mcp_error = None;
                            view.mcp_status_message = Some(if dry_run {
                                pick(
                                    view.ui_lang,
                                    "Dry-run preview ready! Review metadata & upload plan below before live sync.",
                                    "Đã tạo bản xem trước dry-run! Hãy kiểm tra kế hoạch bên dưới trước khi đồng bộ live.",
                                )
                                .to_string()
                            } else {
                                pick(
                                    view.ui_lang,
                                    "Live store sync completed! Review the store report below.",
                                    "Đồng bộ live lên Store hoàn tất! Xem báo cáo chi tiết bên dưới.",
                                )
                                .to_string()
                            });
                        } else {
                            view.mcp_error = Some(
                                pick(
                                    view.ui_lang,
                                    "One or more store targets reported an error. Check the report JSON below.",
                                    "Có lỗi trên ít nhất một Store. Hãy xem chi tiết trong báo cáo JSON bên dưới.",
                                )
                                .to_string(),
                            );
                        }
                    }
                    Err(err) => {
                        view.mcp_error = Some(err.to_string());
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }
}

// ---------------------------------------------------------------------------
// Main Render Entry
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

    let vault_status = view.mcp_vault_status;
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
    let gp_embedded = view
        .mcp_profile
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
    let apple_embedded = view
        .mcp_profile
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

    let vault_path_txt = view
        .mcp_vault_path
        .clone()
        .or_else(mcp_vault_path)
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "~/.config/shipapp/mcp_vault.enc".to_string());
    let plain_path_txt = mcp_plain_config_path()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "~/.config/shipapp/mcp_config.json".to_string());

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
        &view.mcp_profile,
        view.mcp_snippet_use_vault,
    );
    let snippet_copy = snippet.clone();
    let check_auth_cmd = if view.mcp_binary_args.is_empty() {
        format!("\"{}\" --check-auth", view.mcp_binary_cmd)
    } else {
        format!("\"{}\" mcp check-auth", view.mcp_binary_cmd)
    };
    let check_auth_cmd_copy = check_auth_cmd.clone();

    // Pre-collect client chips so `cx` is not borrowed across subsequent `cx.listener(...)` calls.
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
    // Left Column: Encrypted Vault & File Encryptor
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
                            pick(lang, "Encrypted Credential Vault", "Vault mã hóa bảo mật"),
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
                                    .label(pick(lang, "Save Encrypted", "Lưu Vault mã hóa"))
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
                        .label(pick(lang, "Delete Saved Vault / Config", "Xóa Vault đã lưu"))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.delete_mcp_vault_files(window, cx);
                        })),
                )
                .child(
                    div()
                        .text_size(px(10.0))
                        .text_color(muted_fg)
                        .child(format!(
                            "Vault: {vault_path_txt}\nPaths: {plain_path_txt}\n{}",
                            pick(
                                lang,
                                "Embedded private keys are strictly refused in plain config and wiped when locked.",
                                "Private key nhúng bị từ chối lưu dạng thường và tự động xóa khỏi RAM khi khóa.",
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
                                            "MCP Server & Store Security",
                                            "Cấu hình MCP & Bảo mật khóa Store",
                                        )),
                                )
                                .child(badge_tag(
                                    "51 Tools",
                                    accent_violet_soft(dark),
                                    accent_violet_text(dark),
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
                                    "Configure Google Play Console & Apple App Store Connect with AES-256-GCM encrypted storage and 1-click IDE configs.",
                                    "Cấu hình Google Play Console & Apple App Store Connect với mã hóa AES-256-GCM và tạo config MCP 1 chạm cho các AI client.",
                                )),
                        ),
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
        // Sub-tab switcher: Store Listing & Dual-Store Sync vs Credentials & Clients
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .pb_1()
                .border_b_1()
                .border_color(border_col)
                .child(
                    pill_chip(
                        "mcp-subtab-sync",
                        pick(
                            lang,
                            "Sync & Update Stores",
                            "Đồng bộ & Cập nhật Store",
                        ),
                        view.mcp_sub_tab == McpSubTab::StoreSync,
                        dark,
                        cx,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.mcp_sub_tab = McpSubTab::StoreSync;
                        cx.notify();
                    })),
                )
                .child(
                    pill_chip(
                        "mcp-subtab-creds",
                        pick(
                            lang,
                            "Credentials & Clients",
                            "Khóa xác thực & Clients",
                        ),
                        view.mcp_sub_tab == McpSubTab::Credentials,
                        dark,
                        cx,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.mcp_sub_tab = McpSubTab::Credentials;
                        cx.notify();
                    })),
                ),
        )
        .when(view.mcp_sub_tab == McpSubTab::StoreSync, |d| {
            d.child(render_store_sync_panel(view, cx))
        })
        .when(view.mcp_sub_tab == McpSubTab::Credentials, |d| {
            d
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
                                                .label(pick(lang, "Remove Vault Copy", "Gỡ khỏi Vault"))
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
                                                .label(pick(lang, "Remove Vault Copy", "Gỡ khỏi Vault"))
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
                                    this.copy_mcp_text("diagnostics JSON", diagnostics_copy.clone(), cx);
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
                            "0600 Atomic Writes",
                            rgba(0x10b98120).into(),
                            rgb(0x34d399).into(),
                        ))
                        .child(badge_tag(
                            "No Secrets in .shipapp.json",
                            rgba(0x3b82f624).into(),
                            rgb(0x60a5fa).into(),
                        ))
                        .child(badge_tag(
                            "Dry-Run & Uncommitted Defaults",
                            rgba(0xf59e0b22).into(),
                            rgb(0xfbbf24).into(),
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
                                    this.copy_mcp_text("MCP client config", snippet_copy.clone(), cx);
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
        )
        });

    div()
        .size_full()
        .flex()
        .overflow_hidden()
        .child(left_col)
        .child(right_col)
}

fn render_store_sync_panel(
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
    let busy_label = view.mcp_sync_busy_label.clone();

    // Live character counts for official store limits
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

    let gp_ok = view.mcp_auth_snapshot["google_play"]["key_valid"] == true;
    let apple_ok = view.mcp_auth_snapshot["app_store_connect"]["key_valid"] == true;
    let want_play = matches!(
        view.mcp_sync_platform,
        McpSyncPlatform::Both | McpSyncPlatform::GooglePlay
    );
    let want_asc = matches!(
        view.mcp_sync_platform,
        McpSyncPlatform::Both | McpSyncPlatform::AppStore
    );

    let pkg_display = view
        .mcp_profile
        .google_play_default_package_name
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| {
            (!view.project.bundle_id.trim().is_empty()).then_some(view.project.bundle_id.as_str())
        })
        .unwrap_or("(unset)")
        .to_string();
    let app_id_display = view
        .mcp_profile
        .apple_default_app_id
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("(unset)")
        .to_string();

    let locales_snapshot: Vec<(String, String)> = view
        .project
        .locales
        .iter()
        .map(|l| (l.code.clone(), l.name.clone()))
        .collect();
    let locale_count = locales_snapshot.len();

    // Pre-collect iterators capturing `cx` before subsequent `cx.listener(...)` calls.
    let locale_chips = locales_snapshot
        .into_iter()
        .map(|(code, name)| {
            let active = code == active_loc;
            let label = format!("{code} · {name}");
            let code_click = code.clone();
            pill_chip(format!("mcp-loc-{code}"), label, active, dark, cx).on_click(cx.listener(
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
            let chip_id = format!("mcp-asc-ver-{}", v.id);
            pill_chip(chip_id, tag, active, dark, cx).on_click(cx.listener(
                move |this, _, window, cx| {
                    let v_clone = vid.clone();
                    this.mcp_sync_version_id_input
                        .update(cx, |s, cx| s.set_value(v_clone, window, cx));
                    cx.notify();
                },
            ))
        })
        .collect::<Vec<_>>();

    let slide_count = view.project.slides.len();
    let report_text = view.mcp_sync_last_report.clone();
    let report_copy = report_text.clone();

    div()
        .flex()
        .flex_col()
        .gap_4()
        // Card 1: Localized Store Listing Editor (Title, Descriptions, Keywords, What's New)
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
                                    Button::new("btn-mcp-mirror-p2a")
                                        .outline()
                                        .xsmall()
                                        .label("Play → Apple")
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.mirror_play_to_apple_listing(window, cx);
                                        })),
                                )
                                .child(
                                    Button::new("btn-mcp-mirror-a2p")
                                        .outline()
                                        .xsmall()
                                        .label("Apple → Play")
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.mirror_apple_to_play_listing(window, cx);
                                        })),
                                )
                                .child(
                                    Button::new("btn-mcp-pull-listings")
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
                                ),
                        ),
                )
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(muted_fg)
                        .child(format!(
                            "{} {active_loc}",
                            pick(
                                lang,
                                "Editing titles, subtitles, keywords, release notes, and descriptions for locale:",
                                "Đang chỉnh sửa tiêu đề, mô tả, từ khóa, ghi chú tính năng mới cho ngôn ngữ:",
                            )
                        )),
                )
                .child(div().flex().flex_wrap().gap_1p5().children(locale_chips))
                // 2-column form: Google Play | Apple App Store
                .child(
                    div()
                        .flex()
                        .gap_3()
                        .pt_1()
                        // Left: Google Play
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
                                .child(Input::new(&view.mcp_play_title_input).small())
                                .child(counter_field_label(
                                    pick(lang, "Short Description", "Mô tả ngắn"),
                                    play_short_len,
                                    80,
                                    cx,
                                ))
                                .child(Input::new(&view.mcp_play_short_desc_input).small())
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
                                .child(Textarea::new(&view.mcp_play_full_desc_input).small().h(px(120.0))),
                        )
                        // Right: Apple App Store Connect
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
                                            if apple_ok { "READY" } else { "NO KEY" },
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
                                .child(Input::new(&view.mcp_apple_name_input).small())
                                .child(counter_field_label(
                                    pick(lang, "Subtitle", "Phụ đề"),
                                    asc_sub_len,
                                    30,
                                    cx,
                                ))
                                .child(Input::new(&view.mcp_apple_subtitle_input).small())
                                .child(counter_field_label(
                                    pick(lang, "Keywords (comma-separated)", "Từ khóa ASO"),
                                    asc_kw_len,
                                    100,
                                    cx,
                                ))
                                .child(Input::new(&view.mcp_apple_keywords_input).small())
                                .child(counter_field_label(
                                    pick(lang, "Promotional Text", "Văn bản quảng bá"),
                                    asc_promo_len,
                                    170,
                                    cx,
                                ))
                                .child(Input::new(&view.mcp_apple_promo_input).small())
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
                                .child(Textarea::new(&view.mcp_apple_desc_input).small().h(px(96.0)))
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
                                .child(Textarea::new(&view.mcp_apple_whats_new_input).small().h(px(72.0))),
                        ),
                ),
        )
        // Card 2: Dual-Store MCP Sync & Publish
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
                            "icons/shield-check.svg",
                            pick(
                                lang,
                                "Dual-Store MCP Sync & Publish",
                                "Đồng bộ & Cập nhật 2 Store qua MCP",
                            ),
                            cx,
                        ))
                        .child(badge_tag(
                            "shipapp_sync_both_stores",
                            accent_violet_soft(dark),
                            accent_violet_text(dark),
                        )),
                )
                // Target summary row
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
                // Platform selector + Locale scope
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
                                        "mcp-plat-both",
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
                                        "mcp-plat-play",
                                        "Google Play",
                                        view.mcp_sync_platform == McpSyncPlatform::GooglePlay,
                                        dark,
                                        cx,
                                    )
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.mcp_sync_platform = McpSyncPlatform::GooglePlay;
                                        cx.notify();
                                    })),
                                )
                                .child(
                                    pill_chip(
                                        "mcp-plat-apple",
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
                                        "mcp-scope-all",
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
                                        "mcp-scope-active",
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
                                "mcp-tog-meta",
                                pick(lang, "Metadata & Copy", "Tiêu đề & Mô tả"),
                                view.mcp_sync_include_metadata,
                                dark,
                                cx,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.mcp_sync_include_metadata = !this.mcp_sync_include_metadata;
                                cx.notify();
                            })),
                        )
                        .child(
                            pill_chip(
                                "mcp-tog-shots",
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
                                    "mcp-tog-fg",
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
                                    "mcp-tog-icon",
                                    "App Icon (Play)",
                                    view.mcp_sync_include_icon,
                                    dark,
                                    cx,
                                )
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.mcp_sync_include_icon = !this.mcp_sync_include_icon;
                                    cx.notify();
                                })),
                            )
                        })
                        .child(
                            pill_chip(
                                "mcp-tog-replace",
                                pick(lang, "Replace Existing Images", "Thay thế ảnh cũ"),
                                view.mcp_sync_replace_existing,
                                dark,
                                cx,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.mcp_sync_replace_existing = !this.mcp_sync_replace_existing;
                                cx.notify();
                            })),
                        )
                        .when(want_play, |r| {
                            r.child(
                                pill_chip(
                                    "mcp-tog-commit",
                                    pick(
                                        lang,
                                        "Commit Google Play Edit",
                                        "Commit Google Play Edit",
                                    ),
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
                // Apple Version ID override + Fetch Versions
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
                                                    "Apple App Store Version ID (optional — auto-resolves editable version)",
                                                    "Apple Version ID (tùy chọn — tự tìm bản editable nếu bỏ trống)",
                                                ),
                                                cx,
                                            ))
                                            .child(Input::new(&view.mcp_sync_version_id_input).small()),
                                    )
                                    .child(
                                        Button::new("btn-mcp-fetch-versions")
                                            .outline()
                                            .small()
                                            .disabled(busy)
                                            .label(pick(lang, "Fetch Versions", "Lấy phiên bản"))
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.fetch_mcp_apple_versions(cx);
                                            })),
                                    ),
                            )
                            .when(!version_chips.is_empty(), |r| {
                                r.child(div().flex().flex_wrap().gap_1p5().children(version_chips))
                            }),
                    )
                })
                // Action buttons
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .pt_1()
                        .child(
                            Button::new("btn-mcp-dry-run")
                                .outline()
                                .small()
                                .disabled(busy)
                                .label(pick(
                                    lang,
                                    "Dry-Run Preview",
                                    "Xem trước Dry-Run",
                                ))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.run_mcp_store_sync(true, cx);
                                })),
                        )
                        .child(
                            Button::new("btn-mcp-sync-live")
                                .primary()
                                .small()
                                .disabled(busy)
                                .label(pick(
                                    lang,
                                    "Sync Live to Store(s)",
                                    "Đồng bộ Live lên Store",
                                ))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.run_mcp_store_sync(false, cx);
                                })),
                        )
                        .when(busy, |r| {
                            r.child(
                                div()
                                    .text_xs()
                                    .text_color(accent_violet_text(dark))
                                    .child(busy_label),
                            )
                        }),
                )
                .child(
                    div()
                        .text_size(px(10.5))
                        .text_color(muted_fg)
                        .child(pick(
                            lang,
                            "Safe defaults: Google Play edits stay uncommitted unless 'Commit Google Play Edit' is toggled on. Apple updates target the editable App Store version (never auto-submits for review). Exports Fastlane assets once and cleans temp files automatically.",
                            "Mặc định an toàn: chỉnh sửa Google Play giữ ở trạng thái chưa commit trừ khi bật 'Commit Google Play Edit'. Apple chỉ cập nhật bản đang mở chỉnh sửa (không tự gửi review). Tự xuất asset Fastlane 1 lần và dọn file tạm.",
                        )),
                ),
        )
        // Card 3: Sync Plan & Live Report
        .when_some(report_text, |c, report| {
            c.child(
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
                                    "Sync Plan & Live Store Report",
                                    "Kế hoạch & Báo cáo đồng bộ Store",
                                ),
                                cx,
                            ))
                            .when_some(report_copy, |r, txt| {
                                r.child(
                                    Button::new("btn-mcp-copy-report")
                                        .outline()
                                        .xsmall()
                                        .label(pick(lang, "Copy Report", "Copy báo cáo"))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.copy_mcp_text(
                                                "store sync report",
                                                txt.clone(),
                                                cx,
                                            );
                                        })),
                                )
                            }),
                    )
                    .child(
                        div()
                            .id("mcp-sync-report-scroll")
                            .max_h(px(280.0))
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
        })
}

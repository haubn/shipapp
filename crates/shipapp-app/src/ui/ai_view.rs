use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Input, Textarea};
use gpui_kit::component::{ActiveTheme, Disableable, Sizable};
use gpui_kit::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px, rgb, rgba,
};
use shipapp_ai::{
    AccountQuota, AccountTier, AiAccount, AiClient, AiProviderKind, ComboModel, ComboTarget,
    FREE_PRESETS, FreeProviderPreset, QuotaAlertLevel, QuotaResetScope, RoutingStrategy,
    format_duration_compact,
};
use shipapp_core::UiLang;

use crate::ui::helpers::{
    accent_violet, accent_violet_soft, accent_violet_text, badge_tag, compact_copy_error_btn,
    error_banner, field_label, pill_chip, section_card, section_header, ui_icon,
};
use crate::ui::{AiSubTab, ShipAppView};

const TONES: &[(&str, &str)] = &[
    ("Professional", "Chuyên nghiệp"),
    ("Playful", "Vui nhộn"),
    ("Minimal", "Tối giản"),
    ("Bold", "Mạnh mẽ"),
];

const TRANSLATE_PACKS: &[(&str, &str)] = &[
    ("Project", "Dự án"),
    ("Global Top 5", "Top 5"),
    ("Americas", "Châu Mỹ"),
    ("Europe", "Châu Âu"),
    ("East Asia", "Đông Á"),
    ("SEA", "Đông Nam Á"),
    ("All 32", "Tất cả 32"),
];

fn pick<'a>(lang: UiLang, en: &'a str, vi: &'a str) -> &'a str {
    lang.pick(vi, en)
}

fn tier_colors(tier: AccountTier) -> (gpui_kit::Hsla, gpui_kit::Hsla) {
    match tier {
        AccountTier::Free => (rgba(0x10b98126).into(), rgb(0x34d399).into()),
        AccountTier::Local => (rgba(0x0ea5e926).into(), rgb(0x38bdf8).into()),
        AccountTier::Freemium => (rgba(0xf59e0b26).into(), rgb(0xfbbf24).into()),
        AccountTier::Paid => (rgba(0x8b5cf626).into(), rgb(0xc4b5fd).into()),
    }
}

fn health_colors(status: &str) -> (gpui_kit::Hsla, gpui_kit::Hsla) {
    match status {
        "healthy" => (rgba(0x10b98124).into(), rgb(0x34d399).into()),
        "cooldown"
        | "rpm_limited"
        | "rpd_limited"
        | "tpm_limited"
        | "tpd_limited"
        | "monthly_req_limited"
        | "monthly_tok_limited"
        | "quota_exceeded" => (rgba(0xf59e0b26).into(), rgb(0xfbbf24).into()),
        "missing_key" | "budget_exceeded" => (rgba(0xef444424).into(), rgb(0xf87171).into()),
        _ => (rgba(0x64748b28).into(), rgb(0x94a3b8).into()),
    }
}

fn quota_alert_colors(level: QuotaAlertLevel) -> (gpui_kit::Hsla, gpui_kit::Hsla) {
    match level {
        QuotaAlertLevel::Ok => (rgba(0x10b98124).into(), rgb(0x34d399).into()),
        QuotaAlertLevel::Warning => (rgba(0xf59e0b26).into(), rgb(0xfbbf24).into()),
        QuotaAlertLevel::Exceeded => (rgba(0xef444426).into(), rgb(0xf87171).into()),
    }
}

fn format_compact_tokens(tokens: u64) -> String {
    if tokens >= 1_000_000_000 {
        format!("{:.2}B", tokens as f64 / 1_000_000_000.0)
    } else if tokens >= 1_000_000 {
        format!("{:.2}M", tokens as f64 / 1_000_000.0)
    } else if tokens >= 1_000 {
        format!("{:.1}K", tokens as f64 / 1_000.0)
    } else {
        tokens.to_string()
    }
}

fn render_quota_bar(
    label: &str,
    used_txt: String,
    limit_txt: String,
    used: f64,
    limit: f64,
    warn_pct: u8,
    cx: &mut Context<ShipAppView>,
) -> impl IntoElement {
    let t = cx.theme();
    let ratio = if limit > 0.0 {
        (used / limit).clamp(0.0, 1.0) as f32
    } else {
        0.0
    };
    let pct = if limit > 0.0 {
        ((used / limit) * 100.0) as f32
    } else {
        0.0
    };
    let fill_color: gpui_kit::Hsla = if limit <= 0.0 {
        rgba(0x64748b44).into()
    } else if pct >= 100.0 {
        rgb(0xef4444).into()
    } else if pct >= warn_pct.clamp(1, 99) as f32 {
        rgb(0xf59e0b).into()
    } else {
        rgb(0x10b981).into()
    };
    let right_txt = if limit > 0.0 {
        format!("{used_txt} / {limit_txt} ({pct:.0}%)")
    } else {
        format!("{used_txt} / ∞")
    };
    div()
        .flex()
        .flex_col()
        .gap_0p5()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .text_size(px(10.5))
                .child(div().text_color(t.muted_foreground).child(label.to_string()))
                .child(div().text_color(t.foreground).child(right_txt)),
        )
        .child(
            div()
                .w_full()
                .h(px(6.0))
                .rounded_full()
                .bg(t.secondary.opacity(0.65))
                .overflow_hidden()
                .child(
                    div()
                        .h_full()
                        .w(gpui_kit::relative(ratio))
                        .rounded_full()
                        .bg(fill_color),
                ),
        )
}

fn validate_proxy_url(raw: &str) -> Result<(), String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(());
    }
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("socks5://")
        || lower.starts_with("socks5h://")
        || lower.starts_with("socks4://")
        || lower.starts_with("socks4a://")
    {
        return Err(
            "SOCKS proxies are not supported without extra deps. Use http://[user:pass@]host:port or https://host:port."
                .to_string(),
        );
    }
    if !(lower.starts_with("http://") || lower.starts_with("https://")) {
        return Err("Proxy URL must start with http:// or https://".to_string());
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// ShipAppView Router & Gateway handlers
// ---------------------------------------------------------------------------
impl ShipAppView {
    pub fn sync_ai_router_inputs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let proxy_text = self.ai_config.proxy_pool.join("\n");
        self.ai_proxy_pool_input
            .update(cx, |s, cx| s.set_value(proxy_text, window, cx));
        self.ai_gw_port_input.update(cx, |s, cx| {
            s.set_value(self.ai_config.gateway.port.to_string(), window, cx)
        });
        self.ai_gw_key_input.update(cx, |s, cx| {
            s.set_value(self.ai_config.gateway.api_key.clone(), window, cx)
        });
        if let Some(idx) = self.ai_selected_account_idx
            && idx < self.ai_config.accounts.len()
        {
            self.load_account_into_editor(idx, window, cx);
        }
        if let Some(idx) = self.ai_selected_combo_idx
            && idx < self.ai_config.combo_models.len()
        {
            self.load_combo_into_editor(idx, window, cx);
        }
    }

    fn read_quota_inputs_from_editor(&self, cx: &Context<Self>) -> (u32, u32, AccountQuota) {
        let rpm_limit = self
            .ai_acct_rpm_input
            .read(cx)
            .value()
            .trim()
            .parse::<u32>()
            .unwrap_or(0);
        let rpd_limit = self
            .ai_acct_rpd_input
            .read(cx)
            .value()
            .trim()
            .parse::<u32>()
            .unwrap_or(0);
        let monthly_request_limit = self
            .ai_acct_monthly_req_input
            .read(cx)
            .value()
            .trim()
            .parse::<u32>()
            .unwrap_or(0);
        let tpm_limit = self
            .ai_acct_tpm_input
            .read(cx)
            .value()
            .trim()
            .parse::<u64>()
            .unwrap_or(0);
        let tpd_limit = self
            .ai_acct_tpd_input
            .read(cx)
            .value()
            .trim()
            .parse::<u64>()
            .unwrap_or(0);
        let monthly_token_limit = self
            .ai_acct_monthly_tok_input
            .read(cx)
            .value()
            .trim()
            .parse::<u64>()
            .unwrap_or(0);
        let daily_budget_usd = self
            .ai_acct_daily_budget_input
            .read(cx)
            .value()
            .trim()
            .parse::<f64>()
            .unwrap_or(0.0);
        let monthly_budget_usd = self
            .ai_acct_monthly_budget_input
            .read(cx)
            .value()
            .trim()
            .parse::<f64>()
            .unwrap_or(0.0);
        let cost_per_1m_input_usd = self
            .ai_acct_price_in_input
            .read(cx)
            .value()
            .trim()
            .parse::<f64>()
            .unwrap_or(0.0);
        let cost_per_1m_output_usd = self
            .ai_acct_price_out_input
            .read(cx)
            .value()
            .trim()
            .parse::<f64>()
            .unwrap_or(0.0);
        let cost_per_image_usd = self
            .ai_acct_price_img_input
            .read(cx)
            .value()
            .trim()
            .parse::<f64>()
            .unwrap_or(0.0);
        let warn_threshold_pct = self
            .ai_acct_warn_pct_input
            .read(cx)
            .value()
            .trim()
            .parse::<u8>()
            .unwrap_or(80);
        let mut quota = AccountQuota {
            monthly_request_limit,
            tpm_limit,
            tpd_limit,
            monthly_token_limit,
            daily_budget_usd,
            monthly_budget_usd,
            cost_per_1m_input_usd,
            cost_per_1m_output_usd,
            cost_per_image_usd,
            warn_threshold_pct,
            enforce_limits: self.ai_acct_enforce_quota,
        };
        quota.normalize();
        (rpm_limit, rpd_limit, quota)
    }

    pub fn load_account_into_editor(
        &mut self,
        idx: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(acc) = self.ai_config.accounts.get(idx).cloned() else {
            return;
        };
        self.ai_selected_account_idx = Some(idx);
        self.ai_acct_provider = acc.provider;
        self.ai_acct_tier = acc.tier;
        self.ai_acct_enforce_quota = acc.quota.enforce_limits;
        self.ai_acct_label_input
            .update(cx, |s, cx| s.set_value(acc.label, window, cx));
        self.ai_acct_key_input
            .update(cx, |s, cx| s.set_value(acc.api_key, window, cx));
        self.ai_acct_base_url_input
            .update(cx, |s, cx| s.set_value(acc.base_url, window, cx));
        self.ai_acct_model_input
            .update(cx, |s, cx| s.set_value(acc.model, window, cx));
        self.ai_acct_image_model_input
            .update(cx, |s, cx| s.set_value(acc.image_model, window, cx));
        self.ai_acct_proxy_input.update(cx, |s, cx| {
            s.set_value(acc.proxy_url.unwrap_or_default(), window, cx)
        });
        self.ai_acct_rpm_input
            .update(cx, |s, cx| s.set_value(acc.rpm_limit.to_string(), window, cx));
        self.ai_acct_rpd_input
            .update(cx, |s, cx| s.set_value(acc.rpd_limit.to_string(), window, cx));
        self.ai_acct_monthly_req_input.update(cx, |s, cx| {
            s.set_value(acc.quota.monthly_request_limit.to_string(), window, cx)
        });
        self.ai_acct_tpm_input.update(cx, |s, cx| {
            s.set_value(acc.quota.tpm_limit.to_string(), window, cx)
        });
        self.ai_acct_tpd_input.update(cx, |s, cx| {
            s.set_value(acc.quota.tpd_limit.to_string(), window, cx)
        });
        self.ai_acct_monthly_tok_input.update(cx, |s, cx| {
            s.set_value(acc.quota.monthly_token_limit.to_string(), window, cx)
        });
        self.ai_acct_daily_budget_input.update(cx, |s, cx| {
            s.set_value(format!("{:.4}", acc.quota.daily_budget_usd), window, cx)
        });
        self.ai_acct_monthly_budget_input.update(cx, |s, cx| {
            s.set_value(format!("{:.4}", acc.quota.monthly_budget_usd), window, cx)
        });
        self.ai_acct_price_in_input.update(cx, |s, cx| {
            s.set_value(format!("{:.4}", acc.quota.cost_per_1m_input_usd), window, cx)
        });
        self.ai_acct_price_out_input.update(cx, |s, cx| {
            s.set_value(format!("{:.4}", acc.quota.cost_per_1m_output_usd), window, cx)
        });
        self.ai_acct_price_img_input.update(cx, |s, cx| {
            s.set_value(format!("{:.4}", acc.quota.cost_per_image_usd), window, cx)
        });
        self.ai_acct_warn_pct_input.update(cx, |s, cx| {
            s.set_value(acc.quota.warn_threshold_pct.to_string(), window, cx)
        });
        self.ai_acct_cooldown_input
            .update(cx, |s, cx| s.set_value(acc.cooldown_secs.to_string(), window, cx));
        self.ai_acct_priority_input
            .update(cx, |s, cx| s.set_value(acc.priority.to_string(), window, cx));
        self.ai_acct_weight_input
            .update(cx, |s, cx| s.set_value(acc.weight.to_string(), window, cx));
        cx.notify();
    }

    pub fn clear_account_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.ai_selected_account_idx = None;
        self.ai_acct_provider = AiProviderKind::Gemini;
        self.ai_acct_tier = AccountTier::Free;
        self.ai_acct_enforce_quota = true;
        self.ai_acct_label_input
            .update(cx, |s, cx| s.set_value("", window, cx));
        self.ai_acct_key_input
            .update(cx, |s, cx| s.set_value("", window, cx));
        self.ai_acct_base_url_input.update(cx, |s, cx| {
            s.set_value(AiProviderKind::Gemini.default_base_url(), window, cx)
        });
        self.ai_acct_model_input.update(cx, |s, cx| {
            s.set_value(AiProviderKind::Gemini.default_model(), window, cx)
        });
        self.ai_acct_image_model_input.update(cx, |s, cx| {
            s.set_value(AiProviderKind::Gemini.default_image_model(), window, cx)
        });
        self.ai_acct_proxy_input
            .update(cx, |s, cx| s.set_value("", window, cx));
        self.ai_acct_rpm_input
            .update(cx, |s, cx| s.set_value("10", window, cx));
        self.ai_acct_rpd_input
            .update(cx, |s, cx| s.set_value("250", window, cx));
        self.ai_acct_monthly_req_input
            .update(cx, |s, cx| s.set_value("0", window, cx));
        self.ai_acct_tpm_input
            .update(cx, |s, cx| s.set_value("0", window, cx));
        self.ai_acct_tpd_input
            .update(cx, |s, cx| s.set_value("0", window, cx));
        self.ai_acct_monthly_tok_input
            .update(cx, |s, cx| s.set_value("0", window, cx));
        self.ai_acct_daily_budget_input
            .update(cx, |s, cx| s.set_value("0.0", window, cx));
        self.ai_acct_monthly_budget_input
            .update(cx, |s, cx| s.set_value("0.0", window, cx));
        self.ai_acct_price_in_input
            .update(cx, |s, cx| s.set_value("0.0", window, cx));
        self.ai_acct_price_out_input
            .update(cx, |s, cx| s.set_value("0.0", window, cx));
        self.ai_acct_price_img_input
            .update(cx, |s, cx| s.set_value("0.0", window, cx));
        self.ai_acct_warn_pct_input
            .update(cx, |s, cx| s.set_value("80", window, cx));
        self.ai_acct_cooldown_input
            .update(cx, |s, cx| s.set_value("60", window, cx));
        self.ai_acct_priority_input
            .update(cx, |s, cx| s.set_value("10", window, cx));
        self.ai_acct_weight_input
            .update(cx, |s, cx| s.set_value("1", window, cx));
        cx.notify();
    }

    pub fn quick_add_free_preset(
        &mut self,
        preset_id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(preset) = FreeProviderPreset::find(preset_id) else {
            self.ai_error = Some(format!("Unknown preset: {preset_id}"));
            cx.notify();
            return;
        };
        let base_slug = preset.id.replace('_', "-");
        let mut num = 1usize;
        let id = loop {
            let candidate = format!("{base_slug}-{num}");
            if !self.ai_config.accounts.iter().any(|a| a.id == candidate) {
                break candidate;
            }
            num += 1;
        };
        let label = format!("{} #{num}", preset.label);
        let acc = preset.to_account(id, Some(label.clone()), String::new(), None);
        self.ai_config.accounts.push(acc);
        self.ai_config.use_router = true;
        self.ai_config.ensure_default_combo();
        let new_idx = self.ai_config.accounts.len() - 1;
        self.save_ai_settings(cx);
        self.load_account_into_editor(new_idx, window, cx);
        self.ai_status_message = Some(format!(
            "Added preset '{label}' — enter your API key (or none for Ollama) and click Save Account."
        ));
        cx.notify();
    }

    pub fn save_account_from_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let label_raw = self.ai_acct_label_input.read(cx).value().to_string();
        let api_key = self.ai_acct_key_input.read(cx).value().trim().to_string();
        let base_url = self
            .ai_acct_base_url_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        let model = self.ai_acct_model_input.read(cx).value().trim().to_string();
        let image_model = self
            .ai_acct_image_model_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        let proxy_raw = self.ai_acct_proxy_input.read(cx).value().trim().to_string();
        if let Err(err) = validate_proxy_url(&proxy_raw) {
            self.ai_error = Some(err);
            cx.notify();
            return;
        }
        let (rpm_limit, rpd_limit, quota) = self.read_quota_inputs_from_editor(cx);
        let cooldown_secs = self
            .ai_acct_cooldown_input
            .read(cx)
            .value()
            .trim()
            .parse::<u64>()
            .unwrap_or(60);
        let priority = self
            .ai_acct_priority_input
            .read(cx)
            .value()
            .trim()
            .parse::<u32>()
            .unwrap_or_else(|_| self.ai_acct_tier.default_priority());
        let weight = self
            .ai_acct_weight_input
            .read(cx)
            .value()
            .trim()
            .parse::<u32>()
            .unwrap_or(1);

        let proxy_url = if proxy_raw.is_empty() {
            None
        } else {
            Some(proxy_raw)
        };
        let label = if label_raw.trim().is_empty() {
            format!("{} #{}", self.ai_acct_provider.label(), self.ai_config.accounts.len() + 1)
        } else {
            label_raw.trim().to_string()
        };

        if let Some(idx) = self.ai_selected_account_idx
            && let Some(acc) = self.ai_config.accounts.get_mut(idx)
        {
            acc.label = label.clone();
            acc.provider = self.ai_acct_provider;
            acc.tier = self.ai_acct_tier;
            acc.api_key = api_key;
            acc.base_url = base_url;
            acc.model = model;
            acc.image_model = image_model;
            acc.proxy_url = proxy_url;
            acc.rpm_limit = rpm_limit;
            acc.rpd_limit = rpd_limit;
            acc.quota = quota;
            acc.cooldown_secs = cooldown_secs;
            acc.priority = priority;
            acc.weight = weight;
            acc.normalize();
        } else {
            let slug: String = label
                .chars()
                .map(|c| {
                    if c.is_ascii_alphanumeric() {
                        c.to_ascii_lowercase()
                    } else {
                        '-'
                    }
                })
                .collect();
            let slug = slug.trim_matches('-').to_string();
            let base = if slug.is_empty() {
                self.ai_acct_provider.code().to_string()
            } else {
                slug
            };
            let mut id = base.clone();
            let mut n = 2usize;
            while self.ai_config.accounts.iter().any(|a| a.id == id) {
                id = format!("{base}-{n}");
                n += 1;
            }
            let mut acc = AiAccount {
                id,
                label: label.clone(),
                provider: self.ai_acct_provider,
                tier: self.ai_acct_tier,
                api_key,
                base_url,
                model,
                image_model,
                proxy_url,
                enabled: true,
                priority,
                weight,
                cooldown_secs,
                rpm_limit,
                rpd_limit,
                quota,
                notes: String::new(),
            };
            acc.normalize();
            self.ai_config.accounts.push(acc);
            self.ai_selected_account_idx = Some(self.ai_config.accounts.len() - 1);
        }

        self.ai_config.use_router = true;
        self.ai_config.ensure_default_combo();
        self.save_ai_settings(cx);
        if let Some(idx) = self.ai_selected_account_idx {
            self.load_account_into_editor(idx, window, cx);
        }
        self.ai_status_message = Some(format!("Saved account '{label}' (Router enabled)."));
        cx.notify();
    }

    pub fn save_quota_only_from_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(idx) = self.ai_selected_account_idx else {
            self.ai_error = Some("Select an account first to update its quota limits.".to_string());
            cx.notify();
            return;
        };
        if idx >= self.ai_config.accounts.len() {
            return;
        }
        let (rpm_limit, rpd_limit, quota) = self.read_quota_inputs_from_editor(cx);
        let name = {
            let acc = &mut self.ai_config.accounts[idx];
            acc.rpm_limit = rpm_limit;
            acc.rpd_limit = rpd_limit;
            acc.quota = quota;
            acc.normalize();
            acc.label.clone()
        };
        self.save_ai_settings(cx);
        self.load_account_into_editor(idx, window, cx);
        self.ai_status_message = Some(format!("Updated quota limits for '{name}'."));
        cx.notify();
    }

    pub fn toggle_account_quota_enforce(&mut self, idx: usize, cx: &mut Context<Self>) {
        if let Some(acc) = self.ai_config.accounts.get_mut(idx) {
            acc.quota.enforce_limits = !acc.quota.enforce_limits;
            let enforced = acc.quota.enforce_limits;
            let name = acc.label.clone();
            if self.ai_selected_account_idx == Some(idx) {
                self.ai_acct_enforce_quota = enforced;
            }
            self.save_ai_settings(cx);
            self.ai_status_message = Some(if enforced {
                format!("Quota enforcement ON for '{name}' (auto-failover when limit reached).")
            } else {
                format!("Quota enforcement OFF for '{name}' (monitor-only warnings).")
            });
            cx.notify();
        }
    }

    pub fn reset_quota_scope(
        &mut self,
        account_id: Option<String>,
        scope: QuotaResetScope,
        cx: &mut Context<Self>,
    ) {
        shipapp_ai::global_router().reset_quota(account_id.as_deref(), scope);
        if let Some(ref gw) = self.ai_gateway_handle {
            gw.router().reset_quota(account_id.as_deref(), scope);
        }
        let target = account_id.as_deref().unwrap_or("all accounts");
        self.ai_status_message = Some(format!("Reset {} quota counters for {target}.", scope.code()));
        cx.notify();
    }

    pub fn toggle_account_enabled(&mut self, idx: usize, cx: &mut Context<Self>) {
        if let Some(acc) = self.ai_config.accounts.get_mut(idx) {
            acc.enabled = !acc.enabled;
            let state = if acc.enabled { "enabled" } else { "disabled" };
            let name = acc.label.clone();
            self.save_ai_settings(cx);
            self.ai_status_message = Some(format!("Account '{name}' {state}."));
            cx.notify();
        }
    }

    pub fn delete_account(&mut self, idx: usize, window: &mut Window, cx: &mut Context<Self>) {
        if idx >= self.ai_config.accounts.len() {
            return;
        }
        let removed = self.ai_config.accounts.remove(idx);
        for combo in &mut self.ai_config.combo_models {
            combo.targets.retain(|t| t.account_id != removed.id);
        }
        self.ai_combo_selected_accounts
            .retain(|id| id != &removed.id);
        self.ai_selected_account_idx = None;
        self.clear_account_editor(window, cx);
        self.save_ai_settings(cx);
        self.ai_status_message = Some(format!("Removed account '{}'.", removed.label));
        cx.notify();
    }

    pub fn test_single_account(&mut self, idx: usize, cx: &mut Context<Self>) {
        if self.ai_busy {
            return;
        }
        let Some(acc) = self.ai_config.accounts.get(idx).cloned() else {
            return;
        };
        let temp = self.ai_config.temperature;
        self.ai_busy = true;
        self.ai_busy_label = format!("Testing {}…", acc.label);
        self.ai_error = None;
        self.ai_status_message = None;
        cx.notify();

        let task = cx.background_executor().spawn(async move {
            let client = AiClient::from_account(&acc, None, None, temp)?;
            shipapp_ai::block_on(client.test_connection())
        });
        cx.spawn(async move |this, cx| {
            let res = task.await;
            let _ = this.update(cx, |view, cx| {
                view.ai_busy = false;
                match res {
                    Ok(msg) => {
                        view.ai_status_message = Some(msg.clone());
                        view.ai_last_output = Some(msg);
                    }
                    Err(err) => {
                        view.ai_error = Some(err.to_string());
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn save_proxy_pool(&mut self, cx: &mut Context<Self>) {
        let raw = self.ai_proxy_pool_input.read(cx).value().to_string();
        let mut pool = Vec::new();
        for (line_no, line) in raw.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            if let Err(err) = validate_proxy_url(trimmed) {
                self.ai_error = Some(format!("Proxy line {}: {err}", line_no + 1));
                cx.notify();
                return;
            }
            pool.push(trimmed.to_string());
        }
        let count = pool.len();
        self.ai_config.proxy_pool = pool;
        self.save_ai_settings(cx);
        self.ai_status_message = Some(format!("Saved {count} proxy endpoint(s) to pool."));
        cx.notify();
    }

    pub fn load_combo_into_editor(
        &mut self,
        idx: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(combo) = self.ai_config.combo_models.get(idx).cloned() else {
            return;
        };
        self.ai_selected_combo_idx = Some(idx);
        self.ai_combo_strategy = combo.strategy;
        self.ai_combo_free_first = combo.free_first;
        self.ai_combo_max_failover = combo.max_failover_attempts;
        self.ai_combo_selected_accounts = combo
            .targets
            .iter()
            .map(|t| t.account_id.clone())
            .collect();
        self.ai_combo_id_input
            .update(cx, |s, cx| s.set_value(combo.id, window, cx));
        self.ai_combo_name_input
            .update(cx, |s, cx| s.set_value(combo.name, window, cx));
        cx.notify();
    }

    pub fn clear_combo_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.ai_selected_combo_idx = None;
        self.ai_combo_strategy = RoutingStrategy::FreeFirstRoundRobin;
        self.ai_combo_free_first = true;
        self.ai_combo_max_failover = 8;
        self.ai_combo_selected_accounts.clear();
        self.ai_combo_id_input
            .update(cx, |s, cx| s.set_value("", window, cx));
        self.ai_combo_name_input
            .update(cx, |s, cx| s.set_value("", window, cx));
        cx.notify();
    }

    pub fn save_combo_from_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let id_raw = self.ai_combo_id_input.read(cx).value().trim().to_string();
        if id_raw.is_empty() {
            self.ai_error = Some("Combo Model ID cannot be empty.".to_string());
            cx.notify();
            return;
        }
        let name_raw = self.ai_combo_name_input.read(cx).value().trim().to_string();
        let targets: Vec<ComboTarget> = self
            .ai_combo_selected_accounts
            .iter()
            .map(|acc_id| ComboTarget {
                account_id: acc_id.clone(),
                model_override: None,
                weight: 1,
            })
            .collect();
        let mut combo = ComboModel {
            id: id_raw,
            name: if name_raw.is_empty() {
                "Custom Combo".to_string()
            } else {
                name_raw
            },
            strategy: self.ai_combo_strategy,
            free_first: self.ai_combo_free_first,
            targets,
            max_failover_attempts: self.ai_combo_max_failover,
            enabled: true,
        };
        combo.normalize();
        let combo_id = combo.id.clone();

        if let Some(idx) = self.ai_selected_combo_idx
            && idx < self.ai_config.combo_models.len()
        {
            self.ai_config.combo_models[idx] = combo;
        } else if let Some(pos) = self
            .ai_config
            .combo_models
            .iter()
            .position(|c| c.id == combo.id)
        {
            self.ai_config.combo_models[pos] = combo;
            self.ai_selected_combo_idx = Some(pos);
        } else {
            self.ai_config.combo_models.push(combo);
            self.ai_selected_combo_idx = Some(self.ai_config.combo_models.len() - 1);
        }
        self.ai_config.active_combo_model = Some(combo_id.clone());
        self.ai_config.use_router = true;
        self.save_ai_settings(cx);
        if let Some(idx) = self.ai_selected_combo_idx {
            self.load_combo_into_editor(idx, window, cx);
        }
        self.ai_status_message = Some(format!("Saved & activated Combo Model '{combo_id}'."));
        cx.notify();
    }

    pub fn set_active_combo(&mut self, combo_id: String, cx: &mut Context<Self>) {
        self.ai_config.active_combo_model = Some(combo_id.clone());
        self.ai_config.use_router = true;
        self.save_ai_settings(cx);
        self.ai_status_message = Some(format!("Active Combo Model set to '{combo_id}'."));
        cx.notify();
    }

    pub fn delete_combo(&mut self, idx: usize, window: &mut Window, cx: &mut Context<Self>) {
        if idx >= self.ai_config.combo_models.len() {
            return;
        }
        let removed = self.ai_config.combo_models.remove(idx);
        if self.ai_config.active_combo_model.as_deref() == Some(removed.id.as_str()) {
            self.ai_config.active_combo_model = self
                .ai_config
                .combo_models
                .iter()
                .find(|c| c.enabled)
                .map(|c| c.id.clone());
        }
        self.clear_combo_editor(window, cx);
        self.save_ai_settings(cx);
        self.ai_status_message = Some(format!("Deleted combo model '{}'.", removed.id));
        cx.notify();
    }

    pub fn toggle_router_enabled(&mut self, cx: &mut Context<Self>) {
        self.ai_config.use_router = !self.ai_config.use_router;
        if self.ai_config.use_router {
            self.ai_config.ensure_default_combo();
        }
        self.save_ai_settings(cx);
        let state = if self.ai_config.use_router {
            "enabled"
        } else {
            "disabled (using single provider)"
        };
        self.ai_status_message = Some(format!("Smart Multi-Account Router {state}."));
        cx.notify();
    }

    pub fn reset_router_cooldowns(&mut self, cx: &mut Context<Self>) {
        shipapp_ai::global_router().reset_cooldowns();
        if let Some(ref gw) = self.ai_gateway_handle {
            gw.router().reset_cooldowns();
        }
        self.ai_status_message = Some("Cleared all cooldowns and rolling RPM windows.".to_string());
        cx.notify();
    }

    pub fn test_router_now(&mut self, cx: &mut Context<Self>) {
        if self.ai_busy {
            return;
        }
        self.ai_config.normalize();
        let cfg = self.ai_config.clone();
        self.ai_busy = true;
        self.ai_busy_label = "Testing Router…".to_string();
        self.ai_error = None;
        self.ai_status_message = None;
        cx.notify();

        let task = cx.background_executor().spawn(async move {
            let msgs = [
                shipapp_ai::ChatMessage::system("Reply briefly with OK."),
                shipapp_ai::ChatMessage::user("Ping"),
            ];
            let opts = shipapp_ai::ChatOptions {
                temperature: Some(0.2),
                max_tokens: Some(32),
                expect_json: false,
            };
            shipapp_ai::block_on(shipapp_ai::global_router().chat_with_config(
                &cfg,
                cfg.active_combo_model.as_deref(),
                &msgs,
                &opts,
            ))
        });
        cx.spawn(async move |this, cx| {
            let res = task.await;
            let _ = this.update(cx, |view, cx| {
                view.ai_busy = false;
                match res {
                    Ok(r) => {
                        let proxy_txt = r.proxy_hint.as_deref().unwrap_or("direct");
                        let summary = format!(
                            "Served by {} ({} / {}) via {proxy_txt} in {} ms (attempts: {})",
                            r.account_label,
                            r.provider.label(),
                            r.model_used,
                            r.latency_ms,
                            r.failover_attempts
                        );
                        view.ai_last_route_info = Some(summary.clone());
                        view.ai_status_message = Some(summary);
                        view.ai_last_output = Some(format!(
                            "Response: {}\n\nFailover notes:\n{}",
                            r.content.trim(),
                            if r.failover_notes.is_empty() {
                                "(none — primary healthy)".to_string()
                            } else {
                                r.failover_notes.join("\n")
                            }
                        ));
                    }
                    Err(err) => {
                        view.ai_error = Some(err.to_string());
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn save_gateway_settings(&mut self, cx: &mut Context<Self>) {
        let port = self
            .ai_gw_port_input
            .read(cx)
            .value()
            .trim()
            .parse::<u16>()
            .unwrap_or(8787);
        let key = self.ai_gw_key_input.read(cx).value().trim().to_string();
        self.ai_config.gateway.port = if port == 0 { 8787 } else { port };
        self.ai_config.gateway.api_key = key;
        self.save_ai_settings(cx);
        self.ai_gateway_error = None;
        self.ai_status_message = Some("Saved Local API Gateway settings.".to_string());
        cx.notify();
    }

    pub fn start_local_gateway(&mut self, cx: &mut Context<Self>) {
        self.save_gateway_settings(cx);
        self.ai_gateway_handle = None;
        self.ai_gateway_error = None;
        self.ai_config.gateway.enabled = true;
        match shipapp_ai::start_gateway_background(self.ai_config.clone()) {
            Ok(handle) => {
                let local_url = handle.local_base_url();
                let lan_msg = handle
                    .lan_base_url()
                    .map(|u| format!(" | LAN: {u}"))
                    .unwrap_or_default();
                self.ai_gateway_handle = Some(handle);
                self.save_ai_settings(cx);
                self.ai_status_message = Some(format!(
                    "Local AI Gateway running (OpenAI + Anthropic) → {local_url}{lan_msg}"
                ));
            }
            Err(err) => {
                self.ai_config.gateway.enabled = false;
                self.save_ai_settings(cx);
                self.ai_gateway_error = Some(err.to_string());
                self.ai_error = Some(err.to_string());
            }
        }
        cx.notify();
    }

    pub fn stop_local_gateway(&mut self, cx: &mut Context<Self>) {
        if let Some(handle) = self.ai_gateway_handle.take() {
            handle.stop();
        }
        self.ai_config.gateway.enabled = false;
        self.save_ai_settings(cx);
        self.ai_gateway_error = None;
        self.ai_status_message = Some("Stopped Local AI Gateway.".to_string());
        cx.notify();
    }

    pub fn test_proxy_pool_now(&mut self, cx: &mut Context<Self>) {
        if self.ai_busy {
            return;
        }
        let mut proxies: Vec<String> = Vec::new();
        for p in &self.ai_config.proxy_pool {
            let trimmed = p.trim();
            if !trimmed.is_empty() && !proxies.iter().any(|x| x == trimmed) {
                proxies.push(trimmed.to_string());
            }
        }
        for acc in &self.ai_config.accounts {
            if let Some(ref p) = acc.proxy_url {
                let trimmed = p.trim();
                if !trimmed.is_empty() && !proxies.iter().any(|x| x == trimmed) {
                    proxies.push(trimmed.to_string());
                }
            }
        }
        if proxies.is_empty() {
            self.ai_error = Some(
                "No proxies configured. Add HTTP/HTTPS proxies to the pool or an account first."
                    .to_string(),
            );
            cx.notify();
            return;
        }

        self.ai_busy = true;
        self.ai_busy_label = format!("Testing {} proxy(s)…", proxies.len());
        self.ai_error = None;
        self.ai_status_message = None;
        cx.notify();

        let task = cx.background_executor().spawn(async move {
            shipapp_ai::block_on(async {
                let mut results = Vec::with_capacity(proxies.len());
                for p in &proxies {
                    results.push(shipapp_ai::test_proxy_connectivity(p, None).await);
                }
                results
            })
        });
        cx.spawn(async move |this, cx| {
            let results = task.await;
            let _ = this.update(cx, |view, cx| {
                view.ai_busy = false;
                let ok_cnt = results.iter().filter(|r| r.ok).count();
                let mut lines = Vec::with_capacity(results.len());
                for r in &results {
                    if r.ok {
                        let code = r.status_code.unwrap_or(200);
                        lines.push(format!(
                            "OK   {} — HTTP {code} in {} ms",
                            r.masked_proxy, r.latency_ms
                        ));
                    } else {
                        let err = r.error.as_deref().unwrap_or("failed");
                        lines.push(format!("FAIL {} — {err}", r.masked_proxy));
                    }
                }
                view.ai_status_message = Some(format!(
                    "Proxy check complete: {ok_cnt}/{} healthy.",
                    results.len()
                ));
                view.ai_last_output = Some(lines.join("\n"));
                cx.notify();
            });
        })
        .detach();
    }

    pub fn export_quota_csv(&mut self, cx: &mut Context<Self>) {
        let snap = shipapp_ai::global_router().quota_snapshot();
        let filename = format!("shipapp_quota_report_{}.csv", snap.day_key);
        let target_path = shipapp_ai::ai_quota_path()
            .and_then(|p| p.parent().map(|d| d.join(&filename)))
            .unwrap_or_else(|| std::path::PathBuf::from(&filename));
        if let Some(parent) = target_path.parent()
            && !parent.as_os_str().is_empty()
        {
            let _ = std::fs::create_dir_all(parent);
        }
        match std::fs::write(&target_path, snap.to_csv()) {
            Ok(()) => {
                self.ai_error = None;
                self.ai_status_message = Some(format!(
                    "Exported quota CSV ({} accounts) → {}",
                    snap.total_accounts,
                    target_path.display()
                ));
            }
            Err(err) => {
                self.ai_error = Some(format!("Failed to export quota CSV: {err}"));
            }
        }
        cx.notify();
    }

    pub fn copy_text_to_clipboard(
        &mut self,
        label: &str,
        text: String,
        cx: &mut Context<Self>,
    ) {
        cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(text));
        self.ai_status_message = Some(format!("Copied {label} to clipboard."));
        cx.notify();
    }

    pub fn generate_new_gateway_key(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let token = shipapp_ai::generate_gateway_token();
        self.ai_config.gateway.api_key = token.clone();
        self.ai_config.gateway.require_auth = true;
        self.ai_gw_key_input
            .update(cx, |s, cx| s.set_value(token, window, cx));
        self.save_ai_settings(cx);
        self.ai_status_message =
            Some("Generated new Gateway Bearer token and enabled Auth.".to_string());
        cx.notify();
    }
}

// ---------------------------------------------------------------------------
// Main Render Entry
// ---------------------------------------------------------------------------
pub fn render_ai_view(view: &ShipAppView, cx: &mut Context<ShipAppView>) -> impl IntoElement {
    let t = cx.theme();
    let dark = view.dark_mode;
    let lang = view.ui_lang;
    let busy = view.ai_busy;
    let cur_provider = view.ai_config.provider;
    let cur_img_provider = view.ai_config.image_provider;
    let key_hint = shipapp_ai::mask_secret(&view.ai_config.api_key);
    let ai_ready = view.ai_config.is_ready();
    let img_ready = view.ai_config.is_image_ready();
    let router_on = view.ai_config.should_use_router();
    let active_combo_label = view
        .ai_config
        .active_combo()
        .map(|c| c.id.clone())
        .unwrap_or_else(|| "shipapp-free-auto".to_string());
    let gw_running = view.ai_gateway_handle.is_some();

    let border_col = t.border;
    let muted_fg = t.muted_foreground;
    let fg_col = t.foreground;
    let bg_col = t.background;

    // ------------------------------------------------------------------
    // Left Column: Primary Settings + App Brief
    // ------------------------------------------------------------------
    let provider_chips = AiProviderKind::ALL.iter().map(|&kind| {
        let active = cur_provider == kind;
        pill_chip(
            format!("ai-prov-{}", kind.code()),
            kind.label(),
            active,
            dark,
            cx,
        )
        .on_click(cx.listener(move |this, _, window, cx| {
            this.set_ai_provider(kind, window, cx);
        }))
    });

    let img_override_chips = [
        (None, pick(lang, "Same", "Theo chính")),
        (Some(AiProviderKind::OpenAi), "OpenAI"),
        (Some(AiProviderKind::Gemini), "Gemini"),
    ]
    .into_iter()
    .map(|(opt, label)| {
        let active = cur_img_provider == opt;
        let id = match opt {
            None => "ai-img-prov-same".to_string(),
            Some(p) => format!("ai-img-prov-{}", p.code()),
        };
        pill_chip(id, label, active, dark, cx).on_click(cx.listener(move |this, _, window, cx| {
            this.set_ai_image_provider(opt, window, cx);
        }))
    });

    let tone_chips = TONES.iter().map(|&(en, vi)| {
        let active = view.ai_tone == en;
        let tone_val = en.to_string();
        pill_chip(
            format!("ai-tone-{en}"),
            pick(lang, en, vi),
            active,
            dark,
            cx,
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            this.ai_tone = tone_val.clone();
            cx.notify();
        }))
    });

    let left_col = div()
        .id("ai-left-panel")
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
        // Router Mode Quick Banner
        .child(
            section_card(cx)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(section_header(
                            "icons/layers.svg",
                            pick(lang, "Smart Router Mode", "Chế độ Router đa tài khoản"),
                            cx,
                        ))
                        .child(badge_tag(
                            if view.ai_config.use_router {
                                pick(lang, "ON", "BẬT")
                            } else {
                                pick(lang, "OFF", "TẮT")
                            },
                            if view.ai_config.use_router {
                                rgba(0x10b98126).into()
                            } else {
                                rgba(0x64748b28).into()
                            },
                            if view.ai_config.use_router {
                                rgb(0x34d399).into()
                            } else {
                                muted_fg
                            },
                        )),
                )
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(muted_fg)
                        .child(format!(
                            "{}: {} | {}: {}",
                            pick(lang, "Accounts", "Tài khoản"),
                            view.ai_config.accounts.len(),
                            pick(lang, "Proxies", "Proxy"),
                            view.ai_config.proxy_pool.len()
                        )),
                )
                .child(
                    div()
                        .flex()
                        .gap_1p5()
                        .child(
                            div().flex_1().child(
                                Button::new("btn-ai-toggle-router")
                                    .outline()
                                    .small()
                                    .w_full()
                                    .label(if view.ai_config.use_router {
                                        pick(lang, "Switch Single", "Về 1 provider")
                                    } else {
                                        pick(lang, "Enable Router", "Bật Router")
                                    })
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.toggle_router_enabled(cx);
                                    })),
                            ),
                        )
                        .child(
                            div().flex_1().child(
                                Button::new("btn-ai-open-router")
                                    .primary()
                                    .small()
                                    .w_full()
                                    .label(pick(lang, "Manage Pool", "Quản lý Pool"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.ai_sub_tab = AiSubTab::Router;
                                        cx.notify();
                                    })),
                            ),
                        ),
                ),
        )
        // Single-Provider Fallback Settings card
        .child(
            section_card(cx)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(section_header(
                            "icons/settings.svg",
                            pick(lang, "Fallback / Single Provider", "Provider đơn / Dự phòng"),
                            cx,
                        ))
                        .child(badge_tag(
                            if ai_ready {
                                pick(lang, "READY", "SẴN SÀNG")
                            } else {
                                pick(lang, "NO KEY", "THIẾU KEY")
                            },
                            if ai_ready {
                                rgba(0x10b98126).into()
                            } else {
                                rgba(0xf59e0b26).into()
                            },
                            if ai_ready {
                                rgb(0x34d399).into()
                            } else {
                                rgb(0xfbbf24).into()
                            },
                        )),
                )
                .child(field_label(pick(lang, "Provider", "Nhà cung cấp"), cx))
                .child(div().flex().flex_wrap().gap_1p5().children(provider_chips))
                .when(cur_provider.requires_api_key(), |d| {
                    d.child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(field_label("API Key", cx))
                            .when_some(key_hint.clone(), |row, hint| {
                                row.child(
                                    div()
                                        .text_size(px(10.0))
                                        .text_color(muted_fg)
                                        .child(hint),
                                )
                            }),
                    )
                    .child(Input::new(&view.ai_api_key_input).small().mask_toggle())
                })
                .child(field_label("Base URL", cx))
                .child(Input::new(&view.ai_base_url_input).small())
                .child(field_label(pick(lang, "Model", "Mô hình"), cx))
                .child(Input::new(&view.ai_model_input).small())
                .child(
                    div()
                        .h(px(1.0))
                        .w_full()
                        .bg(border_col.opacity(0.6))
                        .my_0p5(),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(field_label(
                            pick(lang, "Image Provider Override", "Provider tạo ảnh"),
                            cx,
                        ))
                        .child(badge_tag(
                            if img_ready {
                                pick(lang, "IMG OK", "ẢNH OK")
                            } else {
                                pick(lang, "TEXT ONLY", "CHỈ TEXT")
                            },
                            if img_ready {
                                rgba(0x10b98120).into()
                            } else {
                                rgba(0x64748b28).into()
                            },
                            if img_ready {
                                rgb(0x34d399).into()
                            } else {
                                muted_fg
                            },
                        )),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_1p5()
                        .children(img_override_chips),
                )
                .child(field_label(pick(lang, "Image Model", "Mô hình ảnh"), cx))
                .child(Input::new(&view.ai_image_model_input).small())
                .when(cur_img_provider.is_some(), |d| {
                    d.child(field_label(
                        pick(lang, "Image API Key (optional)", "Image API Key (tùy chọn)"),
                        cx,
                    ))
                    .child(Input::new(&view.ai_image_api_key_input).small().mask_toggle())
                })
                .child(
                    div()
                        .text_size(px(10.0))
                        .text_color(muted_fg)
                        .child(pick(
                            lang,
                            "Stored locally in ai_config.json (0600). Never saved in .shipapp.json.",
                            "Lưu cục bộ tại ai_config.json (0600). Không bao giờ lưu vào .shipapp.json.",
                        )),
                )
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .pt_1()
                        .child(
                            div().flex_1().child(
                                Button::new("btn-ai-save-cfg")
                                    .primary()
                                    .small()
                                    .w_full()
                                    .label(pick(lang, "Save", "Lưu"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.save_ai_settings(cx);
                                    })),
                            ),
                        )
                        .child(
                            div().flex_1().child(
                                Button::new("btn-ai-test-cfg")
                                    .outline()
                                    .small()
                                    .w_full()
                                    .disabled(busy)
                                    .label(pick(lang, "Test", "Kiểm tra"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.test_ai_connection(cx);
                                    })),
                            ),
                        ),
                ),
        )
        // App Brief card
        .child(
            section_card(cx)
                .child(section_header(
                    "icons/sparkles.svg",
                    pick(lang, "App Brief", "Mô tả ứng dụng"),
                    cx,
                ))
                .child(field_label(
                    pick(lang, "What does your app do?", "Ứng dụng của bạn làm gì?"),
                    cx,
                ))
                .child(Textarea::new(&view.ai_app_desc_input).small())
                .child(field_label(pick(lang, "Brand Tone", "Giọng điệu"), cx))
                .child(div().flex().flex_wrap().gap_1p5().children(tone_chips)),
        );

    // ------------------------------------------------------------------
    // Right Column: Header + Sub-Tab Switcher + Active Tab Content
    // ------------------------------------------------------------------
    let sub_tabs = [
        (AiSubTab::Workflows, pick(lang, "Workflows", "Tác vụ AI")),
        (
            AiSubTab::Router,
            pick(lang, "Router & Accounts", "Router & Tài khoản"),
        ),
        (AiSubTab::Quotas, pick(lang, "Quotas", "Hạn mức (Quota)")),
        (AiSubTab::Gateway, pick(lang, "Local API", "Local API")),
    ]
    .into_iter()
    .map(|(tab, label)| {
        let active = view.ai_sub_tab == tab;
        let id = match tab {
            AiSubTab::Workflows => "ai-subtab-workflows",
            AiSubTab::Router => "ai-subtab-router",
            AiSubTab::Quotas => "ai-subtab-quotas",
            AiSubTab::Gateway => "ai-subtab-gateway",
        };
        pill_chip(id, label, active, dark, cx).on_click(cx.listener(move |this, _, _, cx| {
            this.ai_sub_tab = tab;
            cx.notify();
        }))
    })
    .collect::<Vec<_>>();

    let active_badge_text = if router_on {
        let free_cnt = view
            .ai_config
            .accounts
            .iter()
            .filter(|a| {
                a.enabled
                    && a.is_ready()
                    && matches!(a.tier, AccountTier::Free | AccountTier::Local)
            })
            .count();
        format!("Router: {active_combo_label} ({free_cnt} Free/Local)")
    } else {
        format!("{} • {}", cur_provider.label(), view.ai_config.model)
    };

    let tab_body = match view.ai_sub_tab {
        AiSubTab::Workflows => render_workflows_tab(view, cx).into_any_element(),
        AiSubTab::Router => render_router_tab(view, cx).into_any_element(),
        AiSubTab::Quotas => render_quotas_tab(view, cx).into_any_element(),
        AiSubTab::Gateway => render_gateway_tab(view, cx).into_any_element(),
    };

    let right_col = div()
        .id("ai-right-panel")
        .flex_1()
        .min_w_0()
        .h_full()
        .overflow_y_scroll()
        .bg(bg_col)
        .p_5()
        .flex()
        .flex_col()
        .gap_4()
        // Header banner
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap_3()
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
                                .child(ui_icon("icons/sparkles.svg", 18.0, accent_violet()))
                                .child(
                                    div()
                                        .text_lg()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(fg_col)
                                        .child("AI Studio"),
                                )
                                .child(badge_tag(
                                    active_badge_text,
                                    accent_violet_soft(dark),
                                    accent_violet_text(dark),
                                ))
                                .when(gw_running, |row| {
                                    row.child(badge_tag(
                                        pick(lang, "API LIVE", "API ĐANG CHẠY"),
                                        rgba(0x10b98126).into(),
                                        rgb(0x34d399).into(),
                                    ))
                                }),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(muted_fg)
                                .child(pick(
                                    lang,
                                    "Multi-account free-first rotation, automatic 429/quota failover, HTTP proxy isolation, and Local/LAN OpenAI API Gateway.",
                                    "Luân phiên nhiều tài khoản ưu tiên gói miễn phí, tự động chuyển model khi limit/429, hỗ trợ proxy chống ban và phát API chuẩn OpenAI cục bộ/LAN.",
                                )),
                        ),
                )
                .when(busy, |d| {
                    d.child(badge_tag(
                        view.ai_busy_label.clone(),
                        rgba(0x3b82f628).into(),
                        rgb(0x60a5fa).into(),
                    ))
                }),
        )
        // Sub-tab switcher
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .pb_1()
                .border_b_1()
                .border_color(border_col)
                .children(sub_tabs),
        )
        // Status / Error banners
        .when_some(view.ai_error.clone(), |d, err| {
            let dismiss = div()
                .id("ai-dismiss-err")
                .cursor_pointer()
                .child(ui_icon("icons/x.svg", 13.0, muted_fg))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.ai_error = None;
                    cx.notify();
                }))
                .into_any_element();
            d.child(error_banner("ai-err", err, lang, Some(dismiss)))
        })
        .when_some(view.ai_status_message.clone(), |d, msg| {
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
                    ),
            )
        })
        .child(tab_body);

    div()
        .size_full()
        .flex()
        .overflow_hidden()
        .child(left_col)
        .child(right_col)
}

// ---------------------------------------------------------------------------
// Sub-Tab 1: AI Workflows (existing 4 cards + output preview)
// ---------------------------------------------------------------------------
fn render_workflows_tab(view: &ShipAppView, cx: &mut Context<ShipAppView>) -> impl IntoElement {
    let t = cx.theme();
    let dark = view.dark_mode;
    let lang = view.ui_lang;
    let busy = view.ai_busy;
    let img_ready = view.ai_config.is_image_ready();
    let active_loc = view.project.active_locale.clone();
    let border_col = t.border;
    let muted_fg = t.muted_foreground;
    let fg_col = t.foreground;
    let sec_bg = t.secondary;

    let has_slide_bg = view
        .project
        .slides
        .get(view.selected_slide)
        .is_some_and(|s| {
            s.localized_background_images
                .get(&active_loc)
                .is_some_and(|p| !p.trim().is_empty())
                || s.background_image_path.is_some()
        });
    let has_fg_bg = view
        .project
        .feature_graphic
        .localized_background_images
        .get(&active_loc)
        .is_some_and(|p| !p.trim().is_empty())
        || view.project.feature_graphic.background_image_path.is_some();
    let seo_summary_badge = view
        .project
        .store_listing_for_locale(&active_loc)
        .filter(|l| !l.is_empty())
        .map(|l| {
            format!(
                "Play {}/30 • Short {}/80 • iOS KW {}/100",
                l.play_title.chars().count(),
                l.play_short_description.chars().count(),
                l.app_store_keywords.chars().count()
            )
        });

    let translate_chips = TRANSLATE_PACKS.iter().enumerate().map(|(idx, &(en, vi))| {
        let active = view.ai_translate_pack == idx;
        pill_chip(format!("ai-tr-pack-{idx}"), pick(lang, en, vi), active, dark, cx).on_click(
            cx.listener(move |this, _, _, cx| {
                this.ai_translate_pack = idx;
                cx.notify();
            }),
        )
    });

    let design_tone_chips = [
        (None, pick(lang, "Auto", "Tự động")),
        (Some(true), pick(lang, "Dark", "Tối")),
        (Some(false), pick(lang, "Light", "Sáng")),
    ]
    .into_iter()
    .map(|(pref, label)| {
        let active = view.ai_design_tone_pref == pref;
        let id = match pref {
            None => "ai-des-auto",
            Some(true) => "ai-des-dark",
            Some(false) => "ai-des-light",
        };
        pill_chip(id, label, active, dark, cx).on_click(cx.listener(move |this, _, _, cx| {
            this.ai_design_tone_pref = pref;
            cx.notify();
        }))
    });

    let img_target_chips = [
        (0usize, pick(lang, "Slide BG", "Nền slide")),
        (1usize, pick(lang, "Feature BG", "Nền Feature")),
        (2usize, pick(lang, "App Icon", "App Icon")),
    ]
    .into_iter()
    .map(|(idx, label)| {
        let active = view.ai_image_target == idx;
        pill_chip(format!("ai-img-tgt-{idx}"), label, active, dark, cx).on_click(cx.listener(
            move |this, _, _, cx| {
                this.ai_image_target = idx;
                cx.notify();
            },
        ))
    });

    div()
        .flex()
        .flex_col()
        .gap_4()
        .when_some(view.ai_last_route_info.clone(), |d, info| {
            d.child(
                div()
                    .text_size(px(11.0))
                    .text_color(accent_violet_text(dark))
                    .child(format!("↪ {info}")),
            )
        })
        // Row 1
        .child(
            div()
                .flex()
                .gap_3()
                .child(
                    div().flex_1().min_w_0().child(
                        section_card(cx)
                            .h_full()
                            .child(section_header(
                                "icons/type.svg",
                                pick(lang, "ASO Copywriter", "Viết nội dung ASO"),
                                cx,
                            ))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(muted_fg)
                                    .child(pick(
                                        lang,
                                        "Rewrites badges, headlines & subtitles for all slides + Feature Graphic in active locale, and saves SEO store listing metadata.",
                                        "Tạo nhãn, tiêu đề & phụ đề cho tất cả slide + Feature Graphic theo ngôn ngữ đang chọn, và lưu metadata SEO Store.",
                                    )),
                            )
                            .when_some(seo_summary_badge, |d, summary| {
                                d.child(badge_tag(
                                    summary,
                                    rgba(0x10b98120).into(),
                                    rgb(0x34d399).into(),
                                ))
                            })
                            .child(
                                div().pt_1().child(
                                    Button::new("btn-ai-gen-aso")
                                        .primary()
                                        .small()
                                        .w_full()
                                        .disabled(busy)
                                        .label(format!(
                                            "{} ({})",
                                            pick(lang, "Generate ASO Copy", "Tạo nội dung ASO"),
                                            view.project.active_locale
                                        ))
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.run_ai_aso_copy(window, cx);
                                        })),
                                ),
                            ),
                    ),
                )
                .child(
                    div().flex_1().min_w_0().child(
                        section_card(cx)
                            .h_full()
                            .child(section_header(
                                "icons/languages.svg",
                                pick(lang, "1-Click Translate & SEO Pack", "Dịch & Gói SEO (32 ngôn ngữ)"),
                                cx,
                            ))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(muted_fg)
                                    .child(pick(
                                        lang,
                                        "Translate slides & SEO metadata, or generate a native SEO pack with optional per-locale AI backgrounds.",
                                        "Dịch slide & metadata SEO, hoặc tạo trọn bộ SEO bản địa kèm nền AI riêng cho từng ngôn ngữ.",
                                    )),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .gap_1()
                                    .children(translate_chips)
                                    .when(img_ready, |row| {
                                        row.child(
                                            pill_chip(
                                                "ai-pack-with-img",
                                                pick(lang, "With AI BG", "Kèm nền AI"),
                                                view.ai_pack_with_images,
                                                dark,
                                                cx,
                                            )
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.ai_pack_with_images =
                                                    !this.ai_pack_with_images;
                                                cx.notify();
                                            })),
                                        )
                                    }),
                            )
                            .child(
                                div()
                                    .flex()
                                    .gap_2()
                                    .child(
                                        div().flex_1().child(
                                            Button::new("btn-ai-translate")
                                                .outline()
                                                .small()
                                                .w_full()
                                                .disabled(busy)
                                                .label(pick(lang, "Translate", "Dịch"))
                                                .on_click(cx.listener(|this, _, window, cx| {
                                                    this.run_ai_translate(window, cx);
                                                })),
                                        ),
                                    )
                                    .child(
                                        div().flex_1().child(
                                            Button::new("btn-ai-seo-pack")
                                                .primary()
                                                .small()
                                                .w_full()
                                                .disabled(busy)
                                                .label(pick(lang, "Full SEO Pack", "Gói SEO đầy đủ"))
                                                .on_click(cx.listener(|this, _, window, cx| {
                                                    this.run_ai_seo_pack(window, cx);
                                                })),
                                        ),
                                    ),
                            ),
                    ),
                ),
        )
        // Row 2
        .child(
            div()
                .flex()
                .gap_3()
                .child(
                    div().flex_1().min_w_0().child(
                        section_card(cx)
                            .h_full()
                            .child(section_header(
                                "icons/palette.svg",
                                pick(lang, "AI Design Director", "Đề xuất thiết kế AI"),
                                cx,
                            ))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(muted_fg)
                                    .child(pick(
                                        lang,
                                        "Picks the best match from 100 built-in templates, crafts a cohesive palette & per-slide layouts, and applies in 1 undoable step.",
                                        "Chọn mẫu phù hợp nhất từ 100 template, phối màu đồng bộ & bố cục từng slide (có thể Undo).",
                                    )),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .gap_1()
                                    .children(design_tone_chips),
                            )
                            .child(
                                Button::new("btn-ai-design")
                                    .outline()
                                    .small()
                                    .w_full()
                                    .disabled(busy)
                                    .label(pick(
                                        lang,
                                        "Suggest & Apply Design",
                                        "Đề xuất & Áp dụng thiết kế",
                                    ))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.run_ai_suggest_design(window, cx);
                                    })),
                            ),
                    ),
                )
                .child(
                    div().flex_1().min_w_0().child(
                        section_card(cx)
                            .h_full()
                            .child(section_header(
                                "icons/image.svg",
                                pick(lang, "AI Image Generator", "Tạo ảnh nền & Icon AI"),
                                cx,
                            ))
                            .child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .gap_1()
                                    .children(img_target_chips),
                            )
                            .when(view.ai_image_target != 2, |card| {
                                card.child(
                                    div()
                                        .flex()
                                        .flex_wrap()
                                        .gap_1()
                                        .child(
                                            pill_chip(
                                                "ai-img-scope-all",
                                                pick(lang, "All Locales", "Mọi ngôn ngữ"),
                                                !view.ai_image_locale_only,
                                                dark,
                                                cx,
                                            )
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.ai_image_locale_only = false;
                                                cx.notify();
                                            })),
                                        )
                                        .child(
                                            pill_chip(
                                                "ai-img-scope-loc",
                                                format!(
                                                    "{} {}",
                                                    pick(lang, "Only", "Riêng"),
                                                    active_loc
                                                ),
                                                view.ai_image_locale_only,
                                                dark,
                                                cx,
                                            )
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.ai_image_locale_only = true;
                                                cx.notify();
                                            })),
                                        ),
                                )
                            })
                            .child(Textarea::new(&view.ai_image_prompt_input).small())
                            .child(
                                div()
                                    .flex()
                                    .gap_2()
                                    .child(
                                        div().flex_1().child(
                                            Button::new("btn-ai-gen-img")
                                                .primary()
                                                .small()
                                                .w_full()
                                                .disabled(busy || !img_ready)
                                                .label(pick(lang, "Generate & Apply", "Tạo & Áp dụng"))
                                                .on_click(cx.listener(|this, _, window, cx| {
                                                    this.run_ai_generate_image(window, cx);
                                                })),
                                        ),
                                    )
                                    .when(has_slide_bg || has_fg_bg, |d| {
                                        d.child(
                                            Button::new("btn-ai-clear-bg")
                                                .outline()
                                                .small()
                                                .label(pick(lang, "Clear BG", "Xóa nền"))
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.clear_ai_background_for_target(cx);
                                                })),
                                        )
                                    }),
                            ),
                    ),
                ),
        )
        // Output Preview
        .child(
            section_card(cx)
                .child(section_header(
                    "icons/bot.svg",
                    pick(lang, "AI Output Preview", "Kết quả AI"),
                    cx,
                ))
                .child(
                    div()
                        .id("ai-output-scroll")
                        .min_h(px(120.0))
                        .max_h(px(260.0))
                        .overflow_y_scroll()
                        .p_3()
                        .rounded_lg()
                        .border_1()
                        .border_color(border_col)
                        .bg(sec_bg.opacity(0.35))
                        .text_xs()
                        .text_color(if view.ai_last_output.is_some() {
                            fg_col
                        } else {
                            muted_fg
                        })
                        .child(
                            view.ai_last_output
                                .clone()
                                .unwrap_or_else(|| {
                                    pick(
                                        lang,
                                        "Add free-tier accounts under 'Router & Accounts' or configure a single provider on the left, then run any action above.",
                                        "Thêm các tài khoản gói miễn phí ở tab 'Router & Tài khoản' hoặc cấu hình 1 provider bên trái, sau đó chạy tác vụ ở trên.",
                                    )
                                    .to_string()
                                }),
                        ),
                ),
        )
}

// ---------------------------------------------------------------------------
// Sub-Tab 2: Multi-Account Router, Free-Tier Presets, Proxy Pool & Combos
// ---------------------------------------------------------------------------
fn render_router_tab(view: &ShipAppView, cx: &mut Context<ShipAppView>) -> impl IntoElement {
    let t = cx.theme();
    let dark = view.dark_mode;
    let lang = view.ui_lang;
    let busy = view.ai_busy;
    let border_col = t.border;
    let muted_fg = t.muted_foreground;
    let fg_col = t.foreground;
    let sec_bg = t.secondary;

    let snap = shipapp_ai::global_router().status_snapshot();
    let snap_map: std::collections::HashMap<&str, &shipapp_ai::AccountHealthSnapshot> =
        snap.accounts.iter().map(|s| (s.id.as_str(), s)).collect();

    // Free-Tier quick-add preset chips
    let preset_chips = FREE_PRESETS.iter().map(|preset| {
        let pid = preset.id;
        let tier_tag = if preset.tier == AccountTier::Local {
            "LOCAL"
        } else {
            "FREE"
        };
        pill_chip(
            format!("ai-preset-{pid}"),
            format!("+ {} ({tier_tag})", preset.label),
            false,
            dark,
            cx,
        )
        .on_click(cx.listener(move |this, _, window, cx| {
            this.quick_add_free_preset(pid, window, cx);
        }))
    });

    // Account rows
    let account_rows = view.ai_config.accounts.iter().enumerate().map(|(idx, acc)| {
        let selected = view.ai_selected_account_idx == Some(idx);
        let (tier_bg, tier_fg) = tier_colors(acc.tier);
        let health = snap_map.get(acc.id.as_str()).copied();
        let status_label = match health {
            Some(h) if h.status == "cooldown" => format!("CD {}s", h.cooldown_remaining_secs),
            Some(h) if h.status == "rpm_limited" => format!("RPM {}/{}", h.rpm_used, h.rpm_limit),
            Some(h) if h.status == "rpd_limited" => format!("RPD {}/{}", h.rpd_used, h.rpd_limit),
            Some(h) if h.status == "tpm_limited" => format!("TPM {}/{}", format_compact_tokens(h.tpm_used), format_compact_tokens(h.tpm_limit)),
            Some(h) if h.status == "tpd_limited" => format!("TPD {}/{}", format_compact_tokens(h.tpd_used), format_compact_tokens(h.tpd_limit)),
            Some(h) if h.status == "monthly_req_limited" => format!("M-REQ {}/{}", h.monthly_requests_used, h.monthly_request_limit),
            Some(h) if h.status == "monthly_tok_limited" => format!("M-TOK {}/{}", format_compact_tokens(h.monthly_tokens_used), format_compact_tokens(h.monthly_token_limit)),
            Some(h) if h.status == "budget_exceeded" => format!("${:.3}/${:.2}", h.daily_cost_usd.max(h.monthly_cost_usd), h.daily_budget_usd.max(h.monthly_budget_usd)),
            Some(h) => h.status.to_ascii_uppercase(),
            None if !acc.enabled => "OFF".to_string(),
            None if !acc.is_ready() => "NO KEY".to_string(),
            None => "HEALTHY".to_string(),
        };
        let (st_bg, st_fg) = health_colors(health.map(|h| h.status.as_str()).unwrap_or(
            if !acc.enabled {
                "disabled"
            } else if !acc.is_ready() {
                "missing_key"
            } else {
                "healthy"
            },
        ));
        let key_txt = shipapp_ai::mask_secret(&acc.api_key).unwrap_or_else(|| {
            if acc.provider == AiProviderKind::Ollama {
                "local (no key)".to_string()
            } else {
                "missing key".to_string()
            }
        });
        let proxy_txt = acc
            .proxy_url
            .as_deref()
            .and_then(shipapp_ai::mask_proxy_url)
            .unwrap_or_else(|| {
                if view.ai_config.rotate_proxy_pool && !view.ai_config.proxy_pool.is_empty() {
                    "pool rotate".to_string()
                } else {
                    "direct".to_string()
                }
            });
        let stats_txt = health
            .map(|h| {
                let tok = if h.tpd_limit > 0 {
                    format!(
                        "tok {}/{}",
                        format_compact_tokens(h.tpd_used),
                        format_compact_tokens(h.tpd_limit)
                    )
                } else {
                    format!("tok {}", format_compact_tokens(h.tpd_used))
                };
                let cost = if h.daily_cost_usd > 0.0 || h.daily_budget_usd > 0.0 {
                    format!(" • ${:.3}", h.daily_cost_usd)
                } else {
                    String::new()
                };
                let pct = if h.quota_usage_pct > 0.0 {
                    format!(" • {:.0}%", h.quota_usage_pct)
                } else {
                    String::new()
                };
                format!(
                    "req {} • {tok}{cost}{pct} • 429 {}",
                    h.total_requests, h.rate_limit_hits
                )
            })
            .unwrap_or_else(|| "req 0 • tok 0 • 429 0".to_string());

        div()
            .id(format!("ai-acct-row-{idx}"))
            .p_2p5()
            .rounded_lg()
            .border_1()
            .border_color(if selected { accent_violet() } else { border_col })
            .bg(if selected {
                accent_violet_soft(dark)
            } else {
                sec_bg.opacity(0.28)
            })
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
                            .gap_1p5()
                            .flex_wrap()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(fg_col)
                                    .child(acc.label.clone()),
                            )
                            .child(badge_tag(acc.tier.label(), tier_bg, tier_fg))
                            .child(badge_tag(status_label, st_bg, st_fg)),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .child(
                                Button::new(format!("btn-acct-edit-{idx}"))
                                    .outline()
                                    .xsmall()
                                    .label(pick(lang, "Edit", "Sửa"))
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.load_account_into_editor(idx, window, cx);
                                    })),
                            )
                            .child(
                                Button::new(format!("btn-acct-test-{idx}"))
                                    .outline()
                                    .xsmall()
                                    .disabled(busy)
                                    .label(pick(lang, "Test", "Test"))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.test_single_account(idx, cx);
                                    })),
                            )
                            .child(
                                Button::new(format!("btn-acct-tog-{idx}"))
                                    .outline()
                                    .xsmall()
                                    .label(if acc.enabled {
                                        pick(lang, "Off", "Tắt")
                                    } else {
                                        pick(lang, "On", "Bật")
                                    })
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.toggle_account_enabled(idx, cx);
                                    })),
                            )
                            .child(
                                Button::new(format!("btn-acct-del-{idx}"))
                                    .outline()
                                    .xsmall()
                                    .label("×")
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.delete_account(idx, window, cx);
                                    })),
                            ),
                    ),
            )
            .child(
                div()
                    .text_size(px(10.5))
                    .text_color(muted_fg)
                    .child(format!(
                        "{} • {} | key: {key_txt} | proxy: {proxy_txt} | {stats_txt}",
                        acc.provider.label(),
                        acc.model
                    )),
            )
    });

    // Account editor provider & tier chips
    let acct_prov_chips = AiProviderKind::ALL.iter().map(|&kind| {
        let active = view.ai_acct_provider == kind;
        pill_chip(
            format!("ai-acct-prov-{}", kind.code()),
            kind.label(),
            active,
            dark,
            cx,
        )
        .on_click(cx.listener(move |this, _, window, cx| {
            this.ai_acct_provider = kind;
            this.ai_acct_base_url_input
                .update(cx, |s, cx| s.set_value(kind.default_base_url(), window, cx));
            this.ai_acct_model_input
                .update(cx, |s, cx| s.set_value(kind.default_model(), window, cx));
            cx.notify();
        }))
    });

    let acct_tier_chips = AccountTier::ALL.iter().map(|&tier| {
        let active = view.ai_acct_tier == tier;
        pill_chip(
            format!("ai-acct-tier-{}", tier.code()),
            tier.label(),
            active,
            dark,
            cx,
        )
        .on_click(cx.listener(move |this, _, window, cx| {
            this.ai_acct_tier = tier;
            this.ai_acct_priority_input.update(cx, |s, cx| {
                s.set_value(tier.default_priority().to_string(), window, cx)
            });
            cx.notify();
        }))
    });

    // Combo rows
    let active_combo_id = view.ai_config.active_combo_model.as_deref().unwrap_or("");
    let combo_rows = view
        .ai_config
        .combo_models
        .iter()
        .enumerate()
        .map(|(idx, combo)| {
            let is_active = combo.id == active_combo_id;
            let cid = combo.id.clone();
            let member_desc = if combo.targets.is_empty() {
                pick(lang, "All enabled accounts", "Tất cả tài khoản bật").to_string()
            } else {
                format!("{} account(s)", combo.targets.len())
            };
            div()
                .id(format!("ai-combo-row-{idx}"))
                .p_2p5()
                .rounded_lg()
                .border_1()
                .border_color(if is_active { accent_violet() } else { border_col })
                .bg(if is_active {
                    accent_violet_soft(dark)
                } else {
                    sec_bg.opacity(0.28)
                })
                .flex()
                .items_center()
                .justify_between()
                .gap_2()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_0p5()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_1p5()
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(fg_col)
                                        .child(format!("{} ({})", combo.name, combo.id)),
                                )
                                .child(badge_tag(
                                    combo.strategy.label(),
                                    rgba(0x3b82f624).into(),
                                    rgb(0x60a5fa).into(),
                                ))
                                .when(is_active, |row| {
                                    row.child(badge_tag(
                                        pick(lang, "ACTIVE", "ĐANG DÙNG"),
                                        rgba(0x10b98126).into(),
                                        rgb(0x34d399).into(),
                                    ))
                                }),
                        )
                        .child(
                            div()
                                .text_size(px(10.5))
                                .text_color(muted_fg)
                                .child(format!(
                                    "{member_desc} • max failover {}",
                                    combo.max_failover_attempts
                                )),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .gap_1()
                        .when(!is_active, |row| {
                            row.child(
                                Button::new(format!("btn-combo-act-{idx}"))
                                    .primary()
                                    .xsmall()
                                    .label(pick(lang, "Use", "Dùng"))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.set_active_combo(cid.clone(), cx);
                                    })),
                            )
                        })
                        .child(
                            Button::new(format!("btn-combo-edit-{idx}"))
                                .outline()
                                .xsmall()
                                .label(pick(lang, "Edit", "Sửa"))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.load_combo_into_editor(idx, window, cx);
                                })),
                        )
                        .child(
                            Button::new(format!("btn-combo-del-{idx}"))
                                .outline()
                                .xsmall()
                                .label("×")
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.delete_combo(idx, window, cx);
                                })),
                        ),
                )
        })
        .collect::<Vec<_>>();

    let strategy_chips = RoutingStrategy::ALL
        .iter()
        .map(|&st| {
            let active = view.ai_combo_strategy == st;
            pill_chip(
                format!("ai-strat-{}", st.code()),
                st.label(),
                active,
                dark,
                cx,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.ai_combo_strategy = st;
                cx.notify();
            }))
        })
        .collect::<Vec<_>>();

    let retry_chips = [3usize, 5, 8, 12]
        .into_iter()
        .map(|n| {
            let active = view.ai_combo_max_failover == n;
            pill_chip(format!("ai-retry-{n}"), format!("{n}"), active, dark, cx).on_click(
                cx.listener(move |this, _, _, cx| {
                    this.ai_combo_max_failover = n;
                    cx.notify();
                }),
            )
        })
        .collect::<Vec<_>>();

    let combo_member_chips = view
        .ai_config
        .accounts
        .iter()
        .map(|acc| {
            let aid = acc.id.clone();
            let active = view.ai_combo_selected_accounts.iter().any(|x| x == &aid);
            pill_chip(
                format!("ai-cmem-{}", acc.id),
                format!("{} ({})", acc.label, acc.tier.label()),
                active,
                dark,
                cx,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                if let Some(pos) = this
                    .ai_combo_selected_accounts
                    .iter()
                    .position(|x| x == &aid)
                {
                    this.ai_combo_selected_accounts.remove(pos);
                } else {
                    this.ai_combo_selected_accounts.push(aid.clone());
                }
                cx.notify();
            }))
        })
        .collect::<Vec<_>>();

    div()
        .flex()
        .flex_col()
        .gap_4()
        // Quick Free-Tier Presets Card
        .child(
            section_card(cx)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(section_header(
                            "icons/wand-sparkles.svg",
                            pick(lang, "1-Click Free-Tier Presets", "Thêm nhanh gói miễn phí (Ưu tiên)"),
                            cx,
                        ))
                        .child(
                            div()
                                .flex()
                                .gap_1p5()
                                .child(
                                    Button::new("btn-router-test")
                                        .primary()
                                        .small()
                                        .disabled(busy)
                                        .label(pick(lang, "Test Router", "Test Router"))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.test_router_now(cx);
                                        })),
                                )
                                .child(
                                    Button::new("btn-router-reset-cd")
                                        .outline()
                                        .small()
                                        .label(pick(lang, "Reset Cooldowns", "Xóa cooldown"))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.reset_router_cooldowns(cx);
                                        })),
                                ),
                        ),
                )
                .child(div().flex().flex_wrap().gap_1p5().children(preset_chips)),
        )
        // Accounts List + Account Editor
        .child(
            section_card(cx)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(section_header(
                            "icons/shield-check.svg",
                            pick(lang, "Account & Key Pool", "Danh sách tài khoản & Proxy"),
                            cx,
                        ))
                        .child(
                            Button::new("btn-acct-new")
                                .outline()
                                .small()
                                .label(pick(lang, "+ New Account", "+ Tài khoản mới"))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.clear_account_editor(window, cx);
                                })),
                        ),
                )
                .when(view.ai_config.accounts.is_empty(), |c| {
                    c.child(
                        div()
                            .text_xs()
                            .text_color(muted_fg)
                            .child(pick(
                                lang,
                                "No accounts yet. Click any Free-Tier preset above to add multiple Gemini, Groq, OpenRouter, Cerebras, GitHub Models, Mistral, or Ollama accounts.",
                                "Chưa có tài khoản nào. Nhấn các nút gói miễn phí phía trên để thêm nhiều tài khoản Gemini, Groq, OpenRouter, Cerebras, GitHub Models, Mistral hoặc Ollama.",
                            )),
                    )
                })
                .children(account_rows)
                .child(div().h(px(1.0)).w_full().bg(border_col.opacity(0.6)).my_1())
                .child(field_label(
                    if view.ai_selected_account_idx.is_some() {
                        pick(lang, "Edit Selected Account", "Sửa tài khoản đang chọn")
                    } else {
                        pick(lang, "Add Account Details", "Thông tin tài khoản mới")
                    },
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
                                .child(field_label(pick(lang, "Label", "Tên gợi nhớ"), cx))
                                .child(Input::new(&view.ai_acct_label_input).small()),
                        )
                        .child(
                            div()
                                .flex_1()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(field_label("API Key", cx))
                                .child(Input::new(&view.ai_acct_key_input).small().mask_toggle()),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_3()
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(field_label(pick(lang, "Provider", "Nhà cung cấp"), cx))
                                .child(div().flex().flex_wrap().gap_1().children(acct_prov_chips)),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(field_label(pick(lang, "Tier Priority", "Phân loại gói"), cx))
                                .child(div().flex().flex_wrap().gap_1().children(acct_tier_chips)),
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
                                .child(field_label("Base URL", cx))
                                .child(Input::new(&view.ai_acct_base_url_input).small()),
                        )
                        .child(
                            div()
                                .flex_1()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(field_label(pick(lang, "Model", "Model"), cx))
                                .child(Input::new(&view.ai_acct_model_input).small()),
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
                                .child(field_label(
                                    pick(lang, "Image Model (optional)", "Model ảnh (tùy chọn)"),
                                    cx,
                                ))
                                .child(Input::new(&view.ai_acct_image_model_input).small()),
                        )
                        .child(
                            div()
                                .flex_1()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(field_label(
                                    pick(
                                        lang,
                                        "Account Proxy URL (http/https)",
                                        "Proxy riêng (http/https)",
                                    ),
                                    cx,
                                ))
                                .child(Input::new(&view.ai_acct_proxy_input).small().mask_toggle()),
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
                                .child(field_label("Cooldown(s)", cx))
                                .child(Input::new(&view.ai_acct_cooldown_input).small()),
                        )
                        .child(
                            div()
                                .flex_1()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(field_label("Priority", cx))
                                .child(Input::new(&view.ai_acct_priority_input).small()),
                        )
                        .child(
                            div()
                                .flex_1()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(field_label("Weight", cx))
                                .child(Input::new(&view.ai_acct_weight_input).small()),
                        ),
                )
                .child(render_quota_limit_fields(view, cx, "router"))
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .pt_1()
                        .child(
                            Button::new("btn-acct-save")
                                .primary()
                                .small()
                                .label(pick(lang, "Save Account", "Lưu tài khoản"))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.save_account_from_editor(window, cx);
                                })),
                        )
                        .child(
                            Button::new("btn-acct-clear")
                                .outline()
                                .small()
                                .label(pick(lang, "Clear", "Làm mới"))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.clear_account_editor(window, cx);
                                })),
                        ),
                ),
        )
        // Global Proxy Pool Card
        .child(
            section_card(cx)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(section_header(
                            "icons/globe.svg",
                            pick(lang, "Global Proxy Pool (Anti-Ban)", "Proxy Pool dùng chung (chống ban)"),
                            cx,
                        ))
                        .child(
                            pill_chip(
                                "ai-proxy-rotate-toggle",
                                if view.ai_config.rotate_proxy_pool {
                                    pick(lang, "Rotate: ON", "Xoay vòng: BẬT")
                                } else {
                                    pick(lang, "Rotate: OFF", "Xoay vòng: TẮT")
                                },
                                view.ai_config.rotate_proxy_pool,
                                dark,
                                cx,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.ai_config.rotate_proxy_pool =
                                    !this.ai_config.rotate_proxy_pool;
                                this.save_ai_settings(cx);
                                cx.notify();
                            })),
                        ),
                )
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(muted_fg)
                        .child(pick(
                            lang,
                            "One HTTP/HTTPS proxy per line (e.g. http://user:pass@host:port). Accounts without a dedicated proxy rotate through this pool when enabled.",
                            "Mỗi dòng 1 proxy HTTP/HTTPS (ví dụ: http://user:pass@host:port). Tài khoản không có proxy riêng sẽ xoay vòng qua pool này.",
                        )),
                )
                .child(Textarea::new(&view.ai_proxy_pool_input).small())
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .child(
                            Button::new("btn-proxy-pool-save")
                                .outline()
                                .small()
                                .label(pick(lang, "Save Proxy Pool", "Lưu Proxy Pool"))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.save_proxy_pool(cx);
                                })),
                        )
                        .child(
                            Button::new("btn-proxy-pool-test")
                                .outline()
                                .small()
                                .disabled(busy)
                                .label(pick(lang, "Test Proxies", "Kiểm tra Proxy"))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.test_proxy_pool_now(cx);
                                })),
                        ),
                ),
        )
        // Combo / Router Models Card
        .child(
            section_card(cx)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(section_header(
                            "icons/sliders-horizontal.svg",
                            pick(lang, "Combo / Virtual Models", "Combo Model (gộp & luân phiên)"),
                            cx,
                        ))
                        .child(
                            Button::new("btn-combo-new")
                                .outline()
                                .small()
                                .label(pick(lang, "+ New Combo", "+ Combo mới"))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.clear_combo_editor(window, cx);
                                })),
                        ),
                )
                .children(combo_rows)
                .child(div().h(px(1.0)).w_full().bg(border_col.opacity(0.6)).my_1())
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
                                .child(field_label(pick(lang, "Combo Model ID", "ID Combo Model"), cx))
                                .child(Input::new(&view.ai_combo_id_input).small()),
                        )
                        .child(
                            div()
                                .flex_1()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(field_label(pick(lang, "Display Name", "Tên hiển thị"), cx))
                                .child(Input::new(&view.ai_combo_name_input).small()),
                        ),
                )
                .child(field_label(pick(lang, "Strategy", "Chiến lược xoay vòng"), cx))
                .child(div().flex().flex_wrap().gap_1p5().children(strategy_chips))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_3()
                        .flex_wrap()
                        .child(
                            pill_chip(
                                "ai-combo-free-first",
                                if view.ai_combo_free_first {
                                    pick(lang, "Free First: ON", "Ưu tiên Free: BẬT")
                                } else {
                                    pick(lang, "Free First: OFF", "Ưu tiên Free: TẮT")
                                },
                                view.ai_combo_free_first,
                                dark,
                                cx,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.ai_combo_free_first = !this.ai_combo_free_first;
                                cx.notify();
                            })),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_1()
                                .child(field_label(pick(lang, "Max Failover:", "Thử tối đa:"), cx))
                                .children(retry_chips),
                        ),
                )
                .when(!view.ai_config.accounts.is_empty(), |card| {
                    card.child(field_label(
                        pick(
                            lang,
                            "Member Accounts (leave none selected = all enabled accounts)",
                            "Chọn tài khoản tham gia (không chọn = dùng tất cả tài khoản đang bật)",
                        ),
                        cx,
                    ))
                    .child(div().flex().flex_wrap().gap_1().children(combo_member_chips))
                })
                .child(
                    Button::new("btn-combo-save")
                        .primary()
                        .small()
                        .label(pick(lang, "Save & Activate Combo", "Lưu & Kích hoạt Combo"))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.save_combo_from_editor(window, cx);
                        })),
                ),
        )
}

// ---------------------------------------------------------------------------
// Reusable Quota Limit & Budget Editor Fields
// ---------------------------------------------------------------------------
fn render_quota_limit_fields(
    view: &ShipAppView,
    cx: &mut Context<ShipAppView>,
    id_prefix: &str,
) -> impl IntoElement {
    let dark = view.dark_mode;
    let lang = view.ui_lang;
    let enforce_id = format!("{id_prefix}-quota-enforce-toggle");
    div()
        .flex()
        .flex_col()
        .gap_2()
        // Row 1: Request limits & Warning %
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
                        .child(field_label("RPM (0=∞)", cx))
                        .child(Input::new(&view.ai_acct_rpm_input).small()),
                )
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(field_label("RPD (0=∞)", cx))
                        .child(Input::new(&view.ai_acct_rpd_input).small()),
                )
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(field_label(pick(lang, "Req/Month", "Req/Tháng"), cx))
                        .child(Input::new(&view.ai_acct_monthly_req_input).small()),
                )
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(field_label(pick(lang, "Warn %", "Cảnh báo %"), cx))
                        .child(Input::new(&view.ai_acct_warn_pct_input).small()),
                ),
        )
        // Row 2: Token limits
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
                        .child(field_label("TPM (0=∞)", cx))
                        .child(Input::new(&view.ai_acct_tpm_input).small()),
                )
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(field_label("TPD (0=∞)", cx))
                        .child(Input::new(&view.ai_acct_tpd_input).small()),
                )
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(field_label(pick(lang, "Tok/Month", "Token/Tháng"), cx))
                        .child(Input::new(&view.ai_acct_monthly_tok_input).small()),
                ),
        )
        // Row 3: USD budgets & pricing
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
                        .child(field_label(pick(lang, "Daily $", "Ngân sách ngày $"), cx))
                        .child(Input::new(&view.ai_acct_daily_budget_input).small()),
                )
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(field_label(pick(lang, "Monthly $", "Ngân sách tháng $"), cx))
                        .child(Input::new(&view.ai_acct_monthly_budget_input).small()),
                )
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(field_label("$/1M In", cx))
                        .child(Input::new(&view.ai_acct_price_in_input).small()),
                )
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(field_label("$/1M Out", cx))
                        .child(Input::new(&view.ai_acct_price_out_input).small()),
                )
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(field_label("$/Img", cx))
                        .child(Input::new(&view.ai_acct_price_img_input).small()),
                ),
        )
        // Row 4: Enforce / Auto-failover toggle
        .child(
            div().flex().items_center().gap_2().child(
                pill_chip(
                    enforce_id,
                    if view.ai_acct_enforce_quota {
                        pick(
                            lang,
                            "Enforce & Auto-Failover: ON",
                            "Chặn & tự chuyển khi hết quota: BẬT",
                        )
                    } else {
                        pick(
                            lang,
                            "Enforce & Auto-Failover: OFF (Monitor)",
                            "Chặn & tự chuyển khi hết quota: TẮT (Chỉ theo dõi)",
                        )
                    },
                    view.ai_acct_enforce_quota,
                    dark,
                    cx,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.ai_acct_enforce_quota = !this.ai_acct_enforce_quota;
                    cx.notify();
                })),
            ),
        )
}

// ---------------------------------------------------------------------------
// Sub-Tab 3: Per-API Quota Management, Token/Budget Bars & Reset Controls
// ---------------------------------------------------------------------------
fn render_quotas_tab(view: &ShipAppView, cx: &mut Context<ShipAppView>) -> impl IntoElement {
    let t = cx.theme();
    let dark = view.dark_mode;
    let lang = view.ui_lang;
    let border_col = t.border;
    let muted_fg = t.muted_foreground;
    let fg_col = t.foreground;
    let sec_bg = t.secondary;

    let qsnap = shipapp_ai::global_router().quota_snapshot();
    let day_reset = format_duration_compact(qsnap.daily_reset_in_secs);
    let month_reset = format_duration_compact(qsnap.monthly_reset_in_secs);

    let kpi_tile = |title: &str, value: String, sub: String, accent: gpui_kit::Hsla| {
        div()
            .flex_1()
            .min_w_0()
            .p_2p5()
            .rounded_lg()
            .border_1()
            .border_color(border_col)
            .bg(sec_bg.opacity(0.28))
            .flex()
            .flex_col()
            .gap_0p5()
            .child(
                div()
                    .text_size(px(10.5))
                    .text_color(muted_fg)
                    .child(title.to_string()),
            )
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::BOLD)
                    .text_color(accent)
                    .child(value),
            )
            .child(div().text_size(px(10.0)).text_color(muted_fg).child(sub))
    };

    let account_cards = qsnap
        .accounts
        .iter()
        .enumerate()
        .map(|(idx, acc)| {
            let selected = view.ai_selected_account_idx == Some(idx);
            let acc_id = acc.id.clone();
            let acc_id_all = acc.id.clone();
            let tier_enum = AccountTier::from_code(&acc.tier).unwrap_or(AccountTier::Free);
            let (tier_bg, tier_fg) = tier_colors(tier_enum);
            let (alert_bg, alert_fg) = quota_alert_colors(acc.alert_level);
            let alert_txt = if acc.cooldown_remaining_secs > 0 {
                format!("COOLDOWN {}s", acc.cooldown_remaining_secs)
            } else {
                match acc.alert_level {
                    QuotaAlertLevel::Ok => "OK".to_string(),
                    QuotaAlertLevel::Warning => format!("WARN {:.0}%", acc.max_usage_pct),
                    QuotaAlertLevel::Exceeded => {
                        if acc.enforce_limits {
                            "EXCEEDED".to_string()
                        } else {
                            "OVER (MON)".to_string()
                        }
                    }
                }
            };

            let upstream_line = acc.provider_rate_limits.as_ref().and_then(|rl| {
                let mut parts = Vec::new();
                if let (Some(rem), Some(lim)) = (rl.remaining_requests, rl.limit_requests) {
                    parts.push(format!("req {rem}/{lim}"));
                } else if let Some(rem) = rl.remaining_requests {
                    parts.push(format!("req rem {rem}"));
                }
                if let (Some(rem), Some(lim)) = (rl.remaining_tokens, rl.limit_tokens) {
                    parts.push(format!(
                        "tok {}/{}",
                        format_compact_tokens(rem),
                        format_compact_tokens(lim)
                    ));
                } else if let Some(rem) = rl.remaining_tokens {
                    parts.push(format!("tok rem {}", format_compact_tokens(rem)));
                }
                if let Some(ref rst) = rl.reset_requests {
                    parts.push(format!("rst {rst}"));
                }
                if parts.is_empty() {
                    None
                } else {
                    Some(format!("Upstream headers: {}", parts.join(" • ")))
                }
            });

            let mut bars = Vec::new();
            bars.push(
                render_quota_bar(
                    "RPM",
                    acc.rpm_used.to_string(),
                    acc.rpm_limit.to_string(),
                    acc.rpm_used as f64,
                    acc.rpm_limit as f64,
                    acc.warn_threshold_pct,
                    cx,
                )
                .into_any_element(),
            );
            bars.push(
                render_quota_bar(
                    "RPD",
                    acc.day_requests.to_string(),
                    acc.rpd_limit.to_string(),
                    acc.day_requests as f64,
                    acc.rpd_limit as f64,
                    acc.warn_threshold_pct,
                    cx,
                )
                .into_any_element(),
            );
            if acc.monthly_request_limit > 0 || acc.month_requests > 0 {
                bars.push(
                    render_quota_bar(
                        pick(lang, "Monthly Req", "Req tháng"),
                        acc.month_requests.to_string(),
                        acc.monthly_request_limit.to_string(),
                        acc.month_requests as f64,
                        acc.monthly_request_limit as f64,
                        acc.warn_threshold_pct,
                        cx,
                    )
                    .into_any_element(),
                );
            }
            bars.push(
                render_quota_bar(
                    "TPM",
                    format_compact_tokens(acc.tpm_used),
                    format_compact_tokens(acc.tpm_limit),
                    acc.tpm_used as f64,
                    acc.tpm_limit as f64,
                    acc.warn_threshold_pct,
                    cx,
                )
                .into_any_element(),
            );
            bars.push(
                render_quota_bar(
                    "TPD",
                    format_compact_tokens(acc.day_tokens),
                    format_compact_tokens(acc.tpd_limit),
                    acc.day_tokens as f64,
                    acc.tpd_limit as f64,
                    acc.warn_threshold_pct,
                    cx,
                )
                .into_any_element(),
            );
            if acc.monthly_token_limit > 0 || acc.month_tokens > 0 {
                bars.push(
                    render_quota_bar(
                        pick(lang, "Monthly Tokens", "Token tháng"),
                        format_compact_tokens(acc.month_tokens),
                        format_compact_tokens(acc.monthly_token_limit),
                        acc.month_tokens as f64,
                        acc.monthly_token_limit as f64,
                        acc.warn_threshold_pct,
                        cx,
                    )
                    .into_any_element(),
                );
            }
            if acc.daily_budget_usd > 0.0 || acc.day_cost_usd > 0.0 {
                bars.push(
                    render_quota_bar(
                        pick(lang, "Daily Budget", "Ngân sách ngày"),
                        format!("${:.4}", acc.day_cost_usd),
                        format!("${:.2}", acc.daily_budget_usd),
                        acc.day_cost_usd,
                        acc.daily_budget_usd,
                        acc.warn_threshold_pct,
                        cx,
                    )
                    .into_any_element(),
                );
            }
            if acc.monthly_budget_usd > 0.0 || acc.month_cost_usd > 0.0 {
                bars.push(
                    render_quota_bar(
                        pick(lang, "Monthly Budget", "Ngân sách tháng"),
                        format!("${:.4}", acc.month_cost_usd),
                        format!("${:.2}", acc.monthly_budget_usd),
                        acc.month_cost_usd,
                        acc.monthly_budget_usd,
                        acc.warn_threshold_pct,
                        cx,
                    )
                    .into_any_element(),
                );
            }

            div()
                .id(format!("ai-quota-card-{idx}"))
                .p_3()
                .rounded_lg()
                .border_1()
                .border_color(if selected { accent_violet() } else { border_col })
                .bg(if selected {
                    accent_violet_soft(dark)
                } else {
                    sec_bg.opacity(0.24)
                })
                .flex()
                .flex_col()
                .gap_2()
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
                                .gap_1p5()
                                .flex_wrap()
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(fg_col)
                                        .child(acc.label.clone()),
                                )
                                .child(
                                    div()
                                        .text_size(px(10.5))
                                        .text_color(muted_fg)
                                        .child(format!("({} / {})", acc.provider, acc.model)),
                                )
                                .child(badge_tag(tier_enum.label(), tier_bg, tier_fg))
                                .child(badge_tag(alert_txt, alert_bg, alert_fg)),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_1()
                                .child(
                                    Button::new(format!("btn-q-edit-{idx}"))
                                        .outline()
                                        .xsmall()
                                        .label(pick(lang, "Edit Quota", "Sửa Quota"))
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            this.load_account_into_editor(idx, window, cx);
                                        })),
                                )
                                .child(
                                    Button::new(format!("btn-q-enf-{idx}"))
                                        .outline()
                                        .xsmall()
                                        .label(if acc.enforce_limits {
                                            pick(lang, "Enforce ON", "Chặn BẬT")
                                        } else {
                                            pick(lang, "Enforce OFF", "Chặn TẮT")
                                        })
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.toggle_account_quota_enforce(idx, cx);
                                        })),
                                )
                                .child(
                                    Button::new(format!("btn-q-rst-day-{idx}"))
                                        .outline()
                                        .xsmall()
                                        .label(pick(lang, "Reset Day", "Reset Ngày"))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.reset_quota_scope(
                                                Some(acc_id.clone()),
                                                QuotaResetScope::Daily,
                                                cx,
                                            );
                                        })),
                                )
                                .child(
                                    Button::new(format!("btn-q-rst-all-{idx}"))
                                        .outline()
                                        .xsmall()
                                        .label(pick(lang, "Reset All", "Reset Hết"))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.reset_quota_scope(
                                                Some(acc_id_all.clone()),
                                                QuotaResetScope::All,
                                                cx,
                                            );
                                        })),
                                ),
                        ),
                )
                .when_some(acc.exceeded_reason.clone(), |c, reason| {
                    c.child(
                        div()
                            .text_size(px(10.5))
                            .text_color(rgb(0xfca5a5))
                            .child(format!("Limit alert: {reason}")),
                    )
                })
                .child(div().flex().flex_col().gap_1p5().children(bars))
                .when_some(upstream_line, |c, line| {
                    c.child(div().text_size(px(10.0)).text_color(rgb(0x38bdf8)).child(line))
                })
                .child(
                    div()
                        .text_size(px(10.0))
                        .text_color(muted_fg)
                        .child(format!(
                            "Lifetime: {} req • {} tok • {} img • ${:.4} • 429s: {} • Errors: {}",
                            acc.lifetime_requests,
                            format_compact_tokens(acc.lifetime_tokens),
                            acc.lifetime_images,
                            acc.lifetime_cost_usd,
                            acc.lifetime_rate_limit_hits,
                            acc.lifetime_errors
                        )),
                )
        })
        .collect::<Vec<_>>();

    let acct_selector_chips = view
        .ai_config
        .accounts
        .iter()
        .enumerate()
        .map(|(idx, acc)| {
            let active = view.ai_selected_account_idx == Some(idx);
            pill_chip(format!("q-sel-{}", acc.id), acc.label.clone(), active, dark, cx)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.load_account_into_editor(idx, window, cx);
                }))
        })
        .collect::<Vec<_>>();

    let selected_label = view
        .ai_selected_account_idx
        .and_then(|i| view.ai_config.accounts.get(i))
        .map(|a| a.label.clone())
        .unwrap_or_else(|| pick(lang, "Select an account above", "Chọn 1 tài khoản phía trên").to_string());

    div()
        .flex()
        .flex_col()
        .gap_4()
        // Summary KPI Card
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
                            "icons/activity.svg",
                            pick(
                                lang,
                                "Quota Overview & UTC Reset Timers",
                                "Tổng quan Quota & Đếm ngược Reset (UTC)",
                            ),
                            cx,
                        ))
                        .child(
                            div()
                                .flex()
                                .gap_1()
                                .flex_wrap()
                                .child(
                                    Button::new("btn-q-refresh")
                                        .outline()
                                        .xsmall()
                                        .label(pick(lang, "Refresh", "Làm mới"))
                                        .on_click(cx.listener(|_, _, _, cx| {
                                            cx.notify();
                                        })),
                                )
                                .child(
                                    Button::new("btn-q-reset-day-all")
                                        .outline()
                                        .xsmall()
                                        .label(pick(lang, "Reset Daily", "Reset Ngày"))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.reset_quota_scope(None, QuotaResetScope::Daily, cx);
                                        })),
                                )
                                .child(
                                    Button::new("btn-q-reset-month-all")
                                        .outline()
                                        .xsmall()
                                        .label(pick(lang, "Reset Monthly", "Reset Tháng"))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.reset_quota_scope(None, QuotaResetScope::Monthly, cx);
                                        })),
                                )
                                .child(
                                    Button::new("btn-q-reset-cd-all")
                                        .outline()
                                        .xsmall()
                                        .label(pick(lang, "Reset Cooldowns", "Xóa Cooldown"))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.reset_router_cooldowns(cx);
                                        })),
                                )
                                .child(
                                    Button::new("btn-q-export-csv")
                                        .outline()
                                        .xsmall()
                                        .label(pick(lang, "Export CSV", "Xuất CSV"))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.export_quota_csv(cx);
                                        })),
                                ),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .child(kpi_tile(
                            pick(lang, "Account Health", "Tình trạng tài khoản"),
                            format!(
                                "{} OK / {} WARN / {} FULL",
                                qsnap.healthy_accounts,
                                qsnap.warning_accounts,
                                qsnap.exceeded_accounts
                            ),
                            format!("{} total account(s)", qsnap.total_accounts),
                            if qsnap.exceeded_accounts > 0 {
                                rgb(0xf87171).into()
                            } else if qsnap.warning_accounts > 0 {
                                rgb(0xfbbf24).into()
                            } else {
                                rgb(0x34d399).into()
                            },
                        ))
                        .child(kpi_tile(
                            pick(lang, "Today (UTC)", "Hôm nay (UTC)"),
                            format!(
                                "{} req • {}",
                                qsnap.total_day_requests,
                                format_compact_tokens(qsnap.total_day_tokens)
                            ),
                            format!("{} • reset in {day_reset}", qsnap.day_key),
                            fg_col,
                        ))
                        .child(kpi_tile(
                            pick(lang, "This Month (UTC)", "Tháng này (UTC)"),
                            format!(
                                "{} req • {}",
                                qsnap.total_month_requests,
                                format_compact_tokens(qsnap.total_month_tokens)
                            ),
                            format!("{} • reset in {month_reset}", qsnap.month_key),
                            fg_col,
                        ))
                        .child(kpi_tile(
                            pick(lang, "Estimated Spend", "Chi phí ước tính"),
                            format!("${:.4} / day", qsnap.total_day_cost_usd),
                            format!("${:.4} this month", qsnap.total_month_cost_usd),
                            rgb(0x38bdf8).into(),
                        )),
                )
                .when_some(qsnap.ledger_path.clone(), |c, path| {
                    c.child(
                        div()
                            .text_size(px(10.0))
                            .text_color(muted_fg)
                            .child(format!("Ledger: {path}")),
                    )
                }),
        )
        // Per-API Quota Cards
        .child(
            section_card(cx)
                .child(section_header(
                    "icons/shield-check.svg",
                    pick(lang, "Per-API Quota Usage", "Chi tiết hạn mức từng API"),
                    cx,
                ))
                .when(account_cards.is_empty(), |c| {
                    c.child(
                        div()
                            .text_xs()
                            .text_color(muted_fg)
                            .child(pick(
                                lang,
                                "No accounts configured yet. Add free or paid APIs under 'Router & Accounts' first.",
                                "Chưa có tài khoản API nào. Hãy thêm tài khoản ở tab 'Router & Tài khoản'.",
                            )),
                    )
                })
                .children(account_cards),
        )
        // Inline Quota Editor Card
        .child(
            section_card(cx)
                .child(section_header(
                    "icons/sliders-horizontal.svg",
                    pick(lang, "Edit Quota Limits", "Chỉnh sửa hạn mức Quota"),
                    cx,
                ))
                .when(!acct_selector_chips.is_empty(), |c| {
                    c.child(div().flex().flex_wrap().gap_1().children(acct_selector_chips))
                })
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(muted_fg)
                        .child(format!(
                            "{}: {selected_label}",
                            pick(lang, "Editing", "Đang chỉnh sửa")
                        )),
                )
                .child(render_quota_limit_fields(view, cx, "quota-tab"))
                .child(
                    div().pt_1().child(
                        Button::new("btn-quota-tab-save")
                            .primary()
                            .small()
                            .disabled(view.ai_selected_account_idx.is_none())
                            .label(pick(lang, "Save Quota", "Lưu hạn mức Quota"))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.save_quota_only_from_editor(window, cx);
                            })),
                    ),
                ),
        )
}

// ---------------------------------------------------------------------------
// Sub-Tab 4: Local & Public-LAN OpenAI-Compatible API Gateway
// ---------------------------------------------------------------------------
fn render_gateway_tab(view: &ShipAppView, cx: &mut Context<ShipAppView>) -> impl IntoElement {
    let t = cx.theme();
    let dark = view.dark_mode;
    let lang = view.ui_lang;
    let border_col = t.border;
    let muted_fg = t.muted_foreground;
    let fg_col = t.foreground;
    let sec_bg = t.secondary;

    let running = view.ai_gateway_handle.is_some();
    let local_url = view
        .ai_gateway_handle
        .as_ref()
        .map(|h| h.local_base_url())
        .unwrap_or_else(|| format!("http://127.0.0.1:{}/v1", view.ai_config.gateway.port));
    let lan_url = view
        .ai_gateway_handle
        .as_ref()
        .and_then(|h| h.lan_base_url())
        .or_else(|| {
            if view.ai_config.gateway.public_lan {
                shipapp_ai::detect_lan_ipv4()
                    .map(|ip| format!("http://{ip}:{}/v1", view.ai_config.gateway.port))
            } else {
                None
            }
        });
    let served = view
        .ai_gateway_handle
        .as_ref()
        .map(|h| h.requests_served())
        .unwrap_or(0);
    let default_model = view.ai_config.gateway.default_model.clone();
    let snap = shipapp_ai::global_router().status_snapshot();

    let model_chips = view
        .ai_config
        .combo_models
        .iter()
        .filter(|c| c.enabled)
        .map(|c| {
            let id = c.id.clone();
            let active = default_model == id;
            pill_chip(format!("gw-mdl-{id}"), id.clone(), active, dark, cx).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.ai_config.gateway.default_model = id.clone();
                    this.save_ai_settings(cx);
                    cx.notify();
                },
            ))
        })
        .collect::<Vec<_>>();

    let auth_header = if view.ai_config.gateway.require_auth {
        format!(
            "  -H \"Authorization: Bearer {}\" \\\n",
            if view.ai_config.gateway.api_key.is_empty() {
                "<YOUR_TOKEN>"
            } else {
                "shipapp-gw-***"
            }
        )
    } else {
        String::new()
    };
    let curl_snippet = format!(
        "curl {local_url}/chat/completions \\\n  -H \"Content-Type: application/json\" \\\n{auth_header}  -d '{{\"model\":\"{default_model}\",\"messages\":[{{\"role\":\"user\",\"content\":\"Hello!\"}}]}}'"
    );
    let anthropic_auth_header = if view.ai_config.gateway.require_auth {
        format!(
            "  -H \"x-api-key: {}\" \\\n",
            if view.ai_config.gateway.api_key.is_empty() {
                "<YOUR_TOKEN>"
            } else {
                "shipapp-gw-***"
            }
        )
    } else {
        String::new()
    };
    let anthropic_curl = format!(
        "curl {local_url}/messages \\\n  -H \"Content-Type: application/json\" \\\n  -H \"anthropic-version: 2023-06-01\" \\\n{anthropic_auth_header}  -d '{{\"model\":\"{default_model}\",\"max_tokens\":256,\"messages\":[{{\"role\":\"user\",\"content\":\"Hello!\"}}]}}'"
    );
    let local_url_copy = local_url.clone();
    let lan_url_copy = lan_url.clone();
    let curl_copy = curl_snippet.clone();
    let anthropic_curl_copy = anthropic_curl.clone();

    let health_rows = snap
        .accounts
        .iter()
        .map(|acc| {
            let (st_bg, st_fg) = health_colors(&acc.status);
            div()
                .flex()
                .items_center()
                .justify_between()
                .px_2p5()
                .py_1p5()
                .rounded_md()
                .border_1()
                .border_color(border_col.opacity(0.6))
                .bg(sec_bg.opacity(0.25))
                .child(
                    div()
                        .text_xs()
                        .text_color(fg_col)
                        .child(format!("{} ({} / {})", acc.label, acc.tier, acc.model)),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .text_size(px(10.5))
                                .text_color(muted_fg)
                                .child({
                                    let tok = if acc.tpd_limit > 0 {
                                        format!(
                                            "{}/{}",
                                            format_compact_tokens(acc.tpd_used),
                                            format_compact_tokens(acc.tpd_limit)
                                        )
                                    } else {
                                        format_compact_tokens(acc.tpd_used)
                                    };
                                    let cost =
                                        if acc.daily_cost_usd > 0.0 || acc.daily_budget_usd > 0.0 {
                                            format!(" • ${:.3}", acc.daily_cost_usd)
                                        } else {
                                            String::new()
                                        };
                                    let pct = if acc.quota_usage_pct > 0.0 {
                                        format!(" • {:.0}%", acc.quota_usage_pct)
                                    } else {
                                        String::new()
                                    };
                                    format!(
                                        "RPM {}/{} • RPD {}/{} • TPD {tok}{cost}{pct} • req {} • 429 {}",
                                        acc.rpm_used,
                                        acc.rpm_limit,
                                        acc.rpd_used,
                                        acc.rpd_limit,
                                        acc.total_requests,
                                        acc.rate_limit_hits
                                    )
                                }),
                        )
                        .child(badge_tag(acc.status.to_ascii_uppercase(), st_bg, st_fg)),
                )
        })
        .collect::<Vec<_>>();

    let recent_logs = shipapp_ai::global_router().recent_logs(15);
    let log_rows = recent_logs
        .iter()
        .enumerate()
        .map(|(idx, entry)| {
            let (badge_txt, badge_bg, badge_fg) = if entry.ok {
                ("OK", rgba(0x10b98126).into(), rgb(0x34d399).into())
            } else {
                ("ERR", rgba(0xef444428).into(), rgb(0xf87171).into())
            };
            let acct_label = entry
                .account_label
                .as_deref()
                .unwrap_or(&entry.combo_model);
            let model_label = entry.model_used.as_deref().unwrap_or("-");
            let proxy_label = entry.proxy_hint.as_deref().unwrap_or("direct");
            let tries_txt = if entry.failover_attempts > 1 {
                format!(" • {} tries", entry.failover_attempts)
            } else {
                String::new()
            };
            let err_opt = (!entry.ok).then(|| {
                let full = entry
                    .error
                    .as_deref()
                    .unwrap_or("failed")
                    .to_string();
                let preview = full.chars().take(140).collect::<String>();
                (preview, full)
            });
            div()
                .id(format!("gw-log-row-{idx}"))
                .px_2p5()
                .py_1p5()
                .rounded_md()
                .border_1()
                .border_color(border_col.opacity(0.6))
                .bg(sec_bg.opacity(0.22))
                .flex()
                .flex_col()
                .gap_0p5()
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
                                .gap_1p5()
                                .child(badge_tag(badge_txt, badge_bg, badge_fg))
                                .child(badge_tag(
                                    entry.kind.to_ascii_uppercase(),
                                    rgba(0x3b82f620).into(),
                                    rgb(0x60a5fa).into(),
                                ))
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(fg_col)
                                        .child(format!("{acct_label} ({model_label})")),
                                ),
                        )
                        .child(
                            div()
                                .text_size(px(10.5))
                                .text_color(muted_fg)
                                .child(format!(
                                    "proxy: {proxy_label} • tok {} • ${:.4} • {}ms{tries_txt}",
                                    format_compact_tokens(entry.total_tokens),
                                    entry.estimated_cost_usd,
                                    entry.latency_ms
                                )),
                        ),
                )
                .when_some(err_opt, |row, (msg, full_err)| {
                    row.child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .text_size(px(10.0))
                                    .text_color(rgb(0xfca5a5))
                                    .child(msg),
                            )
                            .child(compact_copy_error_btn(
                                format!("gw-log-err-copy-{idx}"),
                                full_err,
                                lang,
                            )),
                    )
                })
        })
        .collect::<Vec<_>>();

    div()
        .flex()
        .flex_col()
        .gap_4()
        // Server Control Card
        .child(
            section_card(cx)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(section_header(
                            "icons/globe.svg",
                            pick(lang, "OpenAI-Compatible Local / LAN Server", "Server API Local / Public LAN (chuẩn OpenAI)"),
                            cx,
                        ))
                        .child(badge_tag(
                            if running {
                                pick(lang, "RUNNING", "ĐANG CHẠY")
                            } else {
                                pick(lang, "STOPPED", "ĐÃ DỪNG")
                            },
                            if running {
                                rgba(0x10b98126).into()
                            } else {
                                rgba(0x64748b28).into()
                            },
                            if running {
                                rgb(0x34d399).into()
                            } else {
                                muted_fg
                            },
                        )),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_1p5()
                        .child(
                            pill_chip(
                                "gw-bind-local",
                                pick(lang, "Localhost (127.0.0.1)", "Chỉ máy này (127.0.0.1)"),
                                !view.ai_config.gateway.public_lan,
                                dark,
                                cx,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.ai_config.gateway.public_lan = false;
                                this.save_ai_settings(cx);
                                cx.notify();
                            })),
                        )
                        .child(
                            pill_chip(
                                "gw-bind-lan",
                                pick(lang, "Public Local / LAN (0.0.0.0)", "Mở mạng LAN (0.0.0.0)"),
                                view.ai_config.gateway.public_lan,
                                dark,
                                cx,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.ai_config.gateway.public_lan = true;
                                this.save_ai_settings(cx);
                                cx.notify();
                            })),
                        )
                        .child(
                            pill_chip(
                                "gw-cors-toggle",
                                if view.ai_config.gateway.allow_cors {
                                    "CORS: ON"
                                } else {
                                    "CORS: OFF"
                                },
                                view.ai_config.gateway.allow_cors,
                                dark,
                                cx,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.ai_config.gateway.allow_cors =
                                    !this.ai_config.gateway.allow_cors;
                                this.save_ai_settings(cx);
                                cx.notify();
                            })),
                        )
                        .child(
                            pill_chip(
                                "gw-auth-toggle",
                                if view.ai_config.gateway.require_auth {
                                    pick(lang, "Bearer Auth: ON", "Yêu cầu Token: BẬT")
                                } else {
                                    pick(lang, "Bearer Auth: OFF", "Yêu cầu Token: TẮT")
                                },
                                view.ai_config.gateway.require_auth,
                                dark,
                                cx,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.ai_config.gateway.require_auth =
                                    !this.ai_config.gateway.require_auth;
                                this.save_ai_settings(cx);
                                cx.notify();
                            })),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .child(
                            div()
                                .w(px(120.0))
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(field_label(pick(lang, "Port", "Cổng (Port)"), cx))
                                .child(Input::new(&view.ai_gw_port_input).small()),
                        )
                        .child(
                            div()
                                .flex_1()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(field_label(
                                    pick(lang, "Gateway Bearer Token (optional)", "Token bảo vệ API (tùy chọn)"),
                                    cx,
                                ))
                                .child(Input::new(&view.ai_gw_key_input).small().mask_toggle()),
                        )
                        .child(
                            div()
                                .flex()
                                .items_end()
                                .child(
                                    Button::new("btn-gw-gen-key")
                                        .outline()
                                        .small()
                                        .label(pick(lang, "Generate", "Tạo Token"))
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.generate_new_gateway_key(window, cx);
                                        })),
                                ),
                        ),
                )
                .child(field_label(
                    pick(lang, "Default Combo Model", "Combo Model mặc định"),
                    cx,
                ))
                .child(div().flex().flex_wrap().gap_1().children(model_chips))
                .when_some(view.ai_gateway_error.clone(), |c, err| {
                    let dismiss = div()
                        .id("ai-gw-dismiss-err")
                        .cursor_pointer()
                        .child(ui_icon("icons/x.svg", 13.0, muted_fg))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.ai_gateway_error = None;
                            cx.notify();
                        }))
                        .into_any_element();
                    c.child(error_banner("ai-gw-err", err, lang, Some(dismiss)))
                })
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .pt_1()
                        .child(
                            Button::new("btn-gw-start-stop")
                                .primary()
                                .small()
                                .label(if running {
                                    pick(lang, "Restart Server", "Khởi động lại")
                                } else {
                                    pick(lang, "Start Server", "Bật Server API")
                                })
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.start_local_gateway(cx);
                                })),
                        )
                        .when(running, |row| {
                            row.child(
                                Button::new("btn-gw-stop")
                                    .outline()
                                    .small()
                                    .label(pick(lang, "Stop", "Dừng"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.stop_local_gateway(cx);
                                    })),
                            )
                        })
                        .child(
                            Button::new("btn-gw-save")
                                .outline()
                                .small()
                                .label(pick(lang, "Save Config", "Lưu cấu hình"))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.save_gateway_settings(cx);
                                })),
                        ),
                ),
        )
        // Endpoints & Quick Snippet
        .child(
            section_card(cx)
                .child(section_header(
                    "icons/activity.svg",
                    pick(lang, "Endpoints for Cursor, Open WebUI, Continue & Scripts", "Địa chỉ kết nối cho ứng dụng khác"),
                    cx,
                ))
                .child(
                    div()
                        .text_xs()
                        .text_color(fg_col)
                        .child(format!("Local Base URL:  {local_url}   (served: {served})")),
                )
                .when_some(lan_url, |c, url| {
                    c.child(
                        div()
                            .text_xs()
                            .text_color(rgb(0x38bdf8))
                            .child(format!("LAN Base URL:    {url}")),
                    )
                })
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_1p5()
                        .child(
                            Button::new("btn-gw-copy-local")
                                .outline()
                                .xsmall()
                                .label(pick(lang, "Copy Local URL", "Copy URL nội bộ"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.copy_text_to_clipboard(
                                        "Local Base URL",
                                        local_url_copy.clone(),
                                        cx,
                                    );
                                })),
                        )
                        .when_some(lan_url_copy, |row, url| {
                            row.child(
                                Button::new("btn-gw-copy-lan")
                                    .outline()
                                    .xsmall()
                                    .label(pick(lang, "Copy LAN URL", "Copy URL LAN"))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.copy_text_to_clipboard(
                                            "LAN Base URL",
                                            url.clone(),
                                            cx,
                                        );
                                    })),
                            )
                        })
                        .child(
                            Button::new("btn-gw-copy-openai")
                                .outline()
                                .xsmall()
                                .label(pick(lang, "Copy OpenAI curl", "Copy curl OpenAI"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.copy_text_to_clipboard(
                                        "OpenAI curl snippet",
                                        curl_copy.clone(),
                                        cx,
                                    );
                                })),
                        )
                        .child(
                            Button::new("btn-gw-copy-anthropic")
                                .outline()
                                .xsmall()
                                .label(pick(lang, "Copy Anthropic curl", "Copy curl Anthropic"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.copy_text_to_clipboard(
                                        "Anthropic curl snippet",
                                        anthropic_curl_copy.clone(),
                                        cx,
                                    );
                                })),
                        ),
                )
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(muted_fg)
                        .child("Endpoints: GET /health • GET /v1/models • GET /v1/models/<id> • POST /v1/chat/completions (SSE) • POST /v1/messages (Anthropic JSON/SSE) • POST /v1/images/generations • GET /v1/router/status • POST /v1/router/reset-cooldowns • GET /v1/router/quotas • POST /v1/router/quotas/reset • GET /v1/router/logs • POST /v1/router/logs/clear"),
                )
                .child(field_label("OpenAI (/v1/chat/completions)", cx))
                .child(
                    div()
                        .p_2p5()
                        .rounded_lg()
                        .border_1()
                        .border_color(border_col)
                        .bg(sec_bg.opacity(0.35))
                        .text_size(px(11.0))
                        .text_color(fg_col)
                        .child(curl_snippet),
                )
                .child(field_label("Anthropic Messages (/v1/messages)", cx))
                .child(
                    div()
                        .p_2p5()
                        .rounded_lg()
                        .border_1()
                        .border_color(border_col)
                        .bg(sec_bg.opacity(0.35))
                        .text_size(px(11.0))
                        .text_color(fg_col)
                        .child(anthropic_curl),
                ),
        )
        // Live Health Telemetry
        .child(
            section_card(cx)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(section_header(
                            "icons/refresh-cw.svg",
                            pick(lang, "Live Account Health", "Trạng thái các tài khoản"),
                            cx,
                        ))
                        .child(
                            div()
                                .flex()
                                .gap_1p5()
                                .child(
                                    Button::new("btn-gw-refresh")
                                        .outline()
                                        .small()
                                        .label(pick(lang, "Refresh", "Làm mới"))
                                        .on_click(cx.listener(|_, _, _, cx| {
                                            cx.notify();
                                        })),
                                )
                                .child(
                                    Button::new("btn-gw-reset-cd")
                                        .outline()
                                        .small()
                                        .label(pick(lang, "Reset Cooldowns", "Xóa cooldown"))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.reset_router_cooldowns(cx);
                                        })),
                                ),
                        ),
                )
                .when(snap.accounts.is_empty(), |c| {
                    c.child(
                        div()
                            .text_xs()
                            .text_color(muted_fg)
                            .child(pick(
                                lang,
                                "No accounts configured in Router yet.",
                                "Chưa có tài khoản nào trong Router.",
                            )),
                    )
                })
                .children(health_rows),
        )
        // Live Request & Failover Activity Log
        .child(
            section_card(cx)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(section_header(
                            "icons/activity.svg",
                            pick(lang, "Live Request & Failover Log", "Nhật ký Request & Failover"),
                            cx,
                        ))
                        .child(
                            Button::new("btn-gw-clear-logs")
                                .outline()
                                .small()
                                .label(pick(lang, "Clear Logs", "Xóa log"))
                                .on_click(cx.listener(|_, _, _, cx| {
                                    shipapp_ai::global_router().clear_logs();
                                    cx.notify();
                                })),
                        ),
                )
                .when(log_rows.is_empty(), |c| {
                    c.child(
                        div()
                            .text_xs()
                            .text_color(muted_fg)
                            .child(pick(
                                lang,
                                "No router requests recorded yet.",
                                "Chưa có yêu cầu nào được ghi nhận.",
                            )),
                    )
                })
                .children(log_rows),
        )
}

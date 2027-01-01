use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::client::ProviderRateLimitHeaders;
use crate::config::AiAccount;

const SECS_PER_DAY: u64 = 86_400;
const QUOTA_LEDGER_VERSION: u32 = 1;

pub fn unix_now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Howard Hinnant's `civil_from_days` algorithm: converts days since 1970-01-01 to `(year, month, day)`.
pub fn civil_from_days(z: i64) -> (i32, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64; // [0, 146096]
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; // [0, 399]
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365]
    let mp = (5 * doy + 2) / 153; // [0, 11]
    let d = doy - (153 * mp + 2) / 5 + 1; // [1, 31]
    let m = if mp < 10 { mp + 3 } else { mp - 9 }; // [1, 12]
    let year = (y + if m <= 2 { 1 } else { 0 }) as i32;
    (year, m as u32, d as u32)
}

/// Howard Hinnant's `days_from_civil` algorithm: converts `(year, month, day)` to days since 1970-01-01.
pub fn days_from_civil(y: i32, m: u32, d: u32) -> i64 {
    let y = y as i64 - if m <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64; // [0, 399]
    let m = m as u64;
    let d = d as u64;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1; // [0, 365]
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy; // [0, 146096]
    era * 146_097 + doe as i64 - 719_468
}

/// Returns `("YYYY-MM-DD", "YYYY-MM")` UTC period keys for the given UNIX timestamp.
pub fn utc_period_keys_at(unix_secs: u64) -> (String, String) {
    let days = (unix_secs / SECS_PER_DAY) as i64;
    let (y, m, d) = civil_from_days(days);
    (format!("{y:04}-{m:02}-{d:02}"), format!("{y:04}-{m:02}"))
}

/// Returns the current UTC `("YYYY-MM-DD", "YYYY-MM")` period keys.
pub fn current_utc_period_keys() -> (String, String) {
    utc_period_keys_at(unix_now_secs())
}

/// Returns the number of seconds remaining until the next UTC midnight (`00:00:00Z`).
pub fn seconds_until_next_utc_day(unix_secs: u64) -> u64 {
    let elapsed = unix_secs % SECS_PER_DAY;
    SECS_PER_DAY - elapsed
}

/// Returns the number of seconds remaining until the 1st day of the next UTC month (`00:00:00Z`).
pub fn seconds_until_next_utc_month(unix_secs: u64) -> u64 {
    let days = (unix_secs / SECS_PER_DAY) as i64;
    let (y, m, _d) = civil_from_days(days);
    let (ny, nm) = if m == 12 { (y + 1, 1) } else { (y, m + 1) };
    let next_month_start_secs = (days_from_civil(ny, nm, 1) as u64).saturating_mul(SECS_PER_DAY);
    next_month_start_secs.saturating_sub(unix_secs)
}

/// Formats a duration in seconds compactly (e.g. `12d 4h`, `14h 22m`, `45m`).
pub fn format_duration_compact(secs: u64) -> String {
    let days = secs / SECS_PER_DAY;
    let hours = (secs % SECS_PER_DAY) / 3_600;
    let mins = (secs % 3_600) / 60;
    if days > 0 {
        format!("{days}d {hours}h")
    } else if hours > 0 {
        format!("{hours}h {mins}m")
    } else {
        format!("{}m", mins.max(1))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuotaAlertLevel {
    #[default]
    Ok,
    Warning,
    Exceeded,
}

impl QuotaAlertLevel {
    pub fn code(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Warning => "warning",
            Self::Exceeded => "exceeded",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuotaResetScope {
    Daily,
    Monthly,
    All,
    Cooldowns,
}

impl QuotaResetScope {
    pub fn code(self) -> &'static str {
        match self {
            Self::Daily => "daily",
            Self::Monthly => "monthly",
            Self::All => "all",
            Self::Cooldowns => "cooldowns",
        }
    }

    pub fn from_code(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "daily" | "day" | "today" => Some(Self::Daily),
            "monthly" | "month" => Some(Self::Monthly),
            "all" | "full" | "lifetime" => Some(Self::All),
            "cooldown" | "cooldowns" | "cd" | "rpm" => Some(Self::Cooldowns),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AccountQuotaUsage {
    #[serde(default)]
    pub day_key: String,
    #[serde(default)]
    pub month_key: String,
    #[serde(default)]
    pub day_requests: u32,
    #[serde(default)]
    pub day_prompt_tokens: u64,
    #[serde(default)]
    pub day_completion_tokens: u64,
    #[serde(default)]
    pub day_total_tokens: u64,
    #[serde(default)]
    pub day_images: u32,
    #[serde(default)]
    pub day_cost_usd: f64,
    #[serde(default)]
    pub month_requests: u32,
    #[serde(default)]
    pub month_prompt_tokens: u64,
    #[serde(default)]
    pub month_completion_tokens: u64,
    #[serde(default)]
    pub month_total_tokens: u64,
    #[serde(default)]
    pub month_images: u32,
    #[serde(default)]
    pub month_cost_usd: f64,
    #[serde(default)]
    pub lifetime_requests: u64,
    #[serde(default)]
    pub lifetime_tokens: u64,
    #[serde(default)]
    pub lifetime_images: u64,
    #[serde(default)]
    pub lifetime_cost_usd: f64,
    #[serde(default)]
    pub lifetime_errors: u64,
    #[serde(default)]
    pub lifetime_rate_limit_hits: u64,
    #[serde(default)]
    pub last_used_unix: Option<u64>,
    #[serde(default)]
    pub last_provider_limits: Option<ProviderRateLimitHeaders>,
}

impl AccountQuotaUsage {
    pub fn sync_periods(&mut self, day_key: &str, month_key: &str) {
        if self.day_key != day_key {
            self.day_key = day_key.to_string();
            self.day_requests = 0;
            self.day_prompt_tokens = 0;
            self.day_completion_tokens = 0;
            self.day_total_tokens = 0;
            self.day_images = 0;
            self.day_cost_usd = 0.0;
        }
        if self.month_key != month_key {
            self.month_key = month_key.to_string();
            self.month_requests = 0;
            self.month_prompt_tokens = 0;
            self.month_completion_tokens = 0;
            self.month_total_tokens = 0;
            self.month_images = 0;
            self.month_cost_usd = 0.0;
        }
    }

    pub fn reset(&mut self, scope: QuotaResetScope, day_key: &str, month_key: &str) {
        match scope {
            QuotaResetScope::Cooldowns => {}
            QuotaResetScope::Daily => {
                self.day_key = day_key.to_string();
                self.day_requests = 0;
                self.day_prompt_tokens = 0;
                self.day_completion_tokens = 0;
                self.day_total_tokens = 0;
                self.day_images = 0;
                self.day_cost_usd = 0.0;
            }
            QuotaResetScope::Monthly => {
                self.day_key = day_key.to_string();
                self.month_key = month_key.to_string();
                self.day_requests = 0;
                self.day_prompt_tokens = 0;
                self.day_completion_tokens = 0;
                self.day_total_tokens = 0;
                self.day_images = 0;
                self.day_cost_usd = 0.0;
                self.month_requests = 0;
                self.month_prompt_tokens = 0;
                self.month_completion_tokens = 0;
                self.month_total_tokens = 0;
                self.month_images = 0;
                self.month_cost_usd = 0.0;
            }
            QuotaResetScope::All => {
                *self = Self {
                    day_key: day_key.to_string(),
                    month_key: month_key.to_string(),
                    ..Self::default()
                };
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuotaLedgerFile {
    #[serde(default)]
    pub version: u32,
    #[serde(default)]
    pub updated_unix: u64,
    #[serde(default)]
    pub accounts: HashMap<String, AccountQuotaUsage>,
}

impl Default for QuotaLedgerFile {
    fn default() -> Self {
        Self {
            version: QUOTA_LEDGER_VERSION,
            updated_unix: 0,
            accounts: HashMap::new(),
        }
    }
}

pub fn load_quota_ledger(path: &Path) -> Result<Option<QuotaLedgerFile>> {
    if !path.is_file() {
        return Ok(None);
    }
    let raw = fs::read_to_string(path)
        .with_context(|| format!("Failed to read AI quota ledger at {}", path.display()))?;
    let ledger: QuotaLedgerFile = serde_json::from_str(&raw)
        .with_context(|| format!("Failed to parse AI quota ledger JSON at {}", path.display()))?;
    Ok(Some(ledger))
}

pub fn save_quota_ledger(path: &Path, ledger: &QuotaLedgerFile) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("Failed to create quota ledger dir {}", parent.display()))?;
    }
    let data = serde_json::to_string_pretty(ledger)?;
    fs::write(path, data)
        .with_context(|| format!("Failed to write AI quota ledger to {}", path.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let perms = fs::Permissions::from_mode(0o600);
        let _ = fs::set_permissions(path, perms);
    }
    Ok(())
}

#[derive(Debug, Clone, Serialize)]
pub struct AccountQuotaSnapshot {
    pub id: String,
    pub label: String,
    pub provider: String,
    pub tier: String,
    pub model: String,
    pub enabled: bool,
    pub status: String,
    pub cooldown_remaining_secs: u64,
    pub warn_threshold_pct: u8,
    pub enforce_limits: bool,
    pub rpm_used: u32,
    pub rpm_limit: u32,
    pub tpm_used: u64,
    pub tpm_limit: u64,
    pub day_requests: u32,
    pub rpd_limit: u32,
    pub day_tokens: u64,
    pub tpd_limit: u64,
    pub day_images: u32,
    pub day_cost_usd: f64,
    pub daily_budget_usd: f64,
    pub month_requests: u32,
    pub monthly_request_limit: u32,
    pub month_tokens: u64,
    pub monthly_token_limit: u64,
    pub month_images: u32,
    pub month_cost_usd: f64,
    pub monthly_budget_usd: f64,
    pub cost_per_1m_input_usd: f64,
    pub cost_per_1m_output_usd: f64,
    pub cost_per_image_usd: f64,
    pub lifetime_requests: u64,
    pub lifetime_tokens: u64,
    pub lifetime_images: u64,
    pub lifetime_cost_usd: f64,
    pub lifetime_errors: u64,
    pub lifetime_rate_limit_hits: u64,
    pub last_used_unix: Option<u64>,
    pub max_usage_pct: f32,
    pub alert_level: QuotaAlertLevel,
    pub exceeded_reason: Option<String>,
    pub provider_rate_limits: Option<ProviderRateLimitHeaders>,
}

#[derive(Debug, Clone, Serialize)]
pub struct QuotaSummarySnapshot {
    pub day_key: String,
    pub month_key: String,
    pub daily_reset_in_secs: u64,
    pub monthly_reset_in_secs: u64,
    pub total_accounts: usize,
    pub healthy_accounts: usize,
    pub warning_accounts: usize,
    pub exceeded_accounts: usize,
    pub total_day_requests: u64,
    pub total_day_tokens: u64,
    pub total_day_cost_usd: f64,
    pub total_month_requests: u64,
    pub total_month_tokens: u64,
    pub total_month_cost_usd: f64,
    pub accounts: Vec<AccountQuotaSnapshot>,
    pub ledger_path: Option<String>,
}

fn csv_escape(field: &str) -> String {
    if field.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_string()
    }
}

impl QuotaSummarySnapshot {
    /// Exports the current quota snapshot as an RFC-4180 CSV report (never includes secrets).
    pub fn to_csv(&self) -> String {
        let mut out = String::from(
            "day_key,month_key,account_id,label,provider,tier,model,status,alert_level,enforce_limits,rpm_used,rpm_limit,day_requests,rpd_limit,month_requests,monthly_request_limit,tpm_used,tpm_limit,day_tokens,tpd_limit,month_tokens,monthly_token_limit,day_cost_usd,daily_budget_usd,month_cost_usd,monthly_budget_usd,lifetime_requests,lifetime_tokens,lifetime_images,lifetime_cost_usd,max_usage_pct\n",
        );
        for acc in &self.accounts {
            out.push_str(&format!(
                "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{:.6},{:.4},{:.6},{:.4},{},{},{},{:.6},{:.2}\n",
                csv_escape(&self.day_key),
                csv_escape(&self.month_key),
                csv_escape(&acc.id),
                csv_escape(&acc.label),
                csv_escape(&acc.provider),
                csv_escape(&acc.tier),
                csv_escape(&acc.model),
                csv_escape(&acc.status),
                acc.alert_level.code(),
                acc.enforce_limits,
                acc.rpm_used,
                acc.rpm_limit,
                acc.day_requests,
                acc.rpd_limit,
                acc.month_requests,
                acc.monthly_request_limit,
                acc.tpm_used,
                acc.tpm_limit,
                acc.day_tokens,
                acc.tpd_limit,
                acc.month_tokens,
                acc.monthly_token_limit,
                acc.day_cost_usd,
                acc.daily_budget_usd,
                acc.month_cost_usd,
                acc.monthly_budget_usd,
                acc.lifetime_requests,
                acc.lifetime_tokens,
                acc.lifetime_images,
                acc.lifetime_cost_usd,
                acc.max_usage_pct,
            ));
        }
        out
    }
}

/// Evaluates all 8 configured quota dimensions for an account.
/// Returns `(max_usage_pct, alert_level, exceeded_reason)`.
pub fn evaluate_quota_status(
    account: &AiAccount,
    usage: &AccountQuotaUsage,
    rpm_used: u32,
    tpm_used: u64,
) -> (f32, QuotaAlertLevel, Option<String>) {
    let mut max_pct = 0.0_f32;
    let mut exceeded_reason: Option<String> = None;

    let mut check = |used: f64, limit: f64, reason: String| {
        if limit <= 0.0 {
            return;
        }
        let pct = ((used / limit) * 100.0) as f32;
        if pct.is_finite() && pct > max_pct {
            max_pct = pct;
        }
        if used >= limit && exceeded_reason.is_none() {
            exceeded_reason = Some(reason);
        }
    };

    check(
        rpm_used as f64,
        account.rpm_limit as f64,
        format!("rpm_limited ({rpm_used}/{})", account.rpm_limit),
    );
    check(
        usage.day_requests as f64,
        account.rpd_limit as f64,
        format!("rpd_limited ({}/{})", usage.day_requests, account.rpd_limit),
    );
    check(
        usage.month_requests as f64,
        account.quota.monthly_request_limit as f64,
        format!(
            "monthly_req_limited ({}/{})",
            usage.month_requests, account.quota.monthly_request_limit
        ),
    );
    check(
        tpm_used as f64,
        account.quota.tpm_limit as f64,
        format!("tpm_limited ({tpm_used}/{})", account.quota.tpm_limit),
    );
    check(
        usage.day_total_tokens as f64,
        account.quota.tpd_limit as f64,
        format!(
            "tpd_limited ({}/{})",
            usage.day_total_tokens, account.quota.tpd_limit
        ),
    );
    check(
        usage.month_total_tokens as f64,
        account.quota.monthly_token_limit as f64,
        format!(
            "monthly_tok_limited ({}/{})",
            usage.month_total_tokens, account.quota.monthly_token_limit
        ),
    );
    check(
        usage.day_cost_usd,
        account.quota.daily_budget_usd,
        format!(
            "budget_exceeded (day ${:.4}/${:.4})",
            usage.day_cost_usd, account.quota.daily_budget_usd
        ),
    );
    check(
        usage.month_cost_usd,
        account.quota.monthly_budget_usd,
        format!(
            "budget_exceeded (month ${:.4}/${:.4})",
            usage.month_cost_usd, account.quota.monthly_budget_usd
        ),
    );

    let warn_at = account.quota.warn_threshold_pct.clamp(1, 99) as f32;
    let level = if exceeded_reason.is_some() {
        QuotaAlertLevel::Exceeded
    } else if max_pct >= warn_at {
        QuotaAlertLevel::Warning
    } else {
        QuotaAlertLevel::Ok
    };

    (max_pct, level, exceeded_reason)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utc_calendar_helpers_handle_leap_years_and_rollovers() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(days_from_civil(1970, 1, 1), 0);

        let leap_day = days_from_civil(2024, 2, 29);
        assert_eq!(civil_from_days(leap_day), (2024, 2, 29));
        assert_eq!(civil_from_days(leap_day + 1), (2024, 3, 1));

        let dec_31 = days_from_civil(2026, 12, 31);
        assert_eq!(civil_from_days(dec_31), (2026, 12, 31));
        assert_eq!(civil_from_days(dec_31 + 1), (2027, 1, 1));

        let ts_dec31_23h = (dec_31 as u64) * SECS_PER_DAY + 23 * 3_600;
        assert_eq!(
            utc_period_keys_at(ts_dec31_23h),
            ("2026-12-31".to_string(), "2026-12".to_string())
        );
        assert_eq!(seconds_until_next_utc_day(ts_dec31_23h), 3_600);
        assert_eq!(seconds_until_next_utc_month(ts_dec31_23h), 3_600);

        let ts_jan01_00h = ((dec_31 + 1) as u64) * SECS_PER_DAY;
        assert_eq!(
            utc_period_keys_at(ts_jan01_00h),
            ("2027-01-01".to_string(), "2027-01".to_string())
        );
        assert_eq!(seconds_until_next_utc_month(ts_jan01_00h), 31 * SECS_PER_DAY);
    }

    #[test]
    fn sync_periods_rolls_daily_and_monthly_independently() {
        let mut usage = AccountQuotaUsage {
            day_key: "2026-12-30".into(),
            month_key: "2026-12".into(),
            day_requests: 5,
            day_total_tokens: 1200,
            day_cost_usd: 0.25,
            month_requests: 15,
            month_total_tokens: 4500,
            month_cost_usd: 1.50,
            lifetime_requests: 20,
            lifetime_tokens: 9000,
            lifetime_cost_usd: 3.0,
            ..Default::default()
        };

        // Next day in same month: daily resets, monthly & lifetime kept
        usage.sync_periods("2026-12-31", "2026-12");
        assert_eq!(usage.day_requests, 0);
        assert_eq!(usage.day_total_tokens, 0);
        assert_eq!(usage.day_cost_usd, 0.0);
        assert_eq!(usage.month_requests, 15);
        assert_eq!(usage.month_total_tokens, 4500);
        assert_eq!(usage.lifetime_requests, 20);

        // Next month: both daily & monthly reset, lifetime kept
        usage.sync_periods("2027-01-01", "2027-01");
        assert_eq!(usage.month_requests, 0);
        assert_eq!(usage.month_total_tokens, 0);
        assert_eq!(usage.month_cost_usd, 0.0);
        assert_eq!(usage.lifetime_requests, 20);
        assert_eq!(usage.lifetime_tokens, 9000);
    }
}

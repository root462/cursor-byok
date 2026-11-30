//! Persists application settings.
use serde::{Deserialize, Deserializer, Serialize};

use crate::Result;

use super::{now_ms, Store};

const PORT_SETTINGS_KEY: &str = "network_ports";
const PROXY_SETTINGS_KEY: &str = "outbound_proxy";
const TAB_SETTINGS_KEY: &str = "cursor_tab";
const DESKTOP_SETTINGS_KEY: &str = "desktop_lifecycle";
const COMMIT_SETTINGS_KEY: &str = "commit_settings";
const CURSOR_TAKEOVER_ENABLED_KEY: &str = "cursor_takeover_enabled";
const PRICING_SETTINGS_KEY: &str = "token_pricing";
const EXTERNAL_API_SETTINGS_KEY: &str = "external_api";

/// Embedded default system prompts for commit message generation.
pub const DEFAULT_COMMIT_PROMPT_ZH_CN: &str = include_str!("../../prompt/cursor/commit/zh-CN.md");
pub const DEFAULT_COMMIT_PROMPT_EN_US: &str = include_str!("../../prompt/cursor/commit/en-US.md");

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
pub struct PortSettings {
    pub proxy_port: u16,
    pub service_port: u16,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
pub struct ExternalApiSettings {
    pub enabled: bool,
    pub api_key: String,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct ModelPricing {
    pub input_per_million: f64,
    pub output_per_million: f64,
    pub cache_read_per_million: f64,
    pub cache_write_per_million: f64,
}

impl ModelPricing {
    /// 按百万 Token 单价折算的调用花费（美元）。
    pub fn cost(
        &self,
        input_tokens: i64,
        cache_read_tokens: i64,
        cache_write_tokens: i64,
        output_tokens: i64,
    ) -> f64 {
        let per_million = |tokens: i64, price: f64| (tokens.max(0) as f64 / 1_000_000.0) * price;
        per_million(input_tokens, self.input_per_million)
            + per_million(output_tokens, self.output_per_million)
            + per_million(cache_read_tokens, self.cache_read_per_million)
            + per_million(cache_write_tokens, self.cache_write_per_million)
    }
}

/// 计费口径的新增输入 Token：Anthropic 的 `input_tokens` 已排除缓存部分。
pub fn billable_input_tokens(
    request_type: &str,
    input_tokens: i64,
    cache_read_tokens: i64,
    cache_write_tokens: i64,
) -> i64 {
    let input = input_tokens.max(0);
    if request_type == "anthropic" {
        input
    } else {
        (input - cache_read_tokens.max(0) - cache_write_tokens.max(0)).max(0)
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct TokenPricingSettings {
    pub input_per_million: f64,
    pub output_per_million: f64,
    pub cache_read_per_million: f64,
    pub cache_write_per_million: f64,
    /// 键为 `{定价作用域}:{model_hash}`；同一套连接参数被多个客户端复用时
    /// hash 相同，作用域让它们各自拥有独立价格。
    #[serde(default)]
    pub models: std::collections::BTreeMap<String, ModelPricing>,
}

impl Default for TokenPricingSettings {
    fn default() -> Self {
        Self {
            input_per_million: 0.0,
            output_per_million: 0.0,
            cache_read_per_million: 0.0,
            cache_write_per_million: 0.0,
            models: std::collections::BTreeMap::new(),
        }
    }
}

pub fn default_model_pricing(model_id: &str) -> Option<ModelPricing> {
    let lower = model_id.to_ascii_lowercase();
    if lower.contains("claude-3-7-sonnet")
        || lower.contains("claude-3.7-sonnet")
        || lower.contains("claude-3-5-sonnet")
        || lower.contains("claude-3.5-sonnet")
        || lower.contains("claude-sonnet-4")
    {
        return Some(ModelPricing {
            input_per_million: 3.0,
            output_per_million: 15.0,
            cache_read_per_million: 0.3,
            cache_write_per_million: 3.75,
        });
    }
    if lower.contains("claude-3-5-haiku")
        || lower.contains("claude-3.5-haiku")
        || lower.contains("claude-haiku")
    {
        return Some(ModelPricing {
            input_per_million: 0.8,
            output_per_million: 4.0,
            cache_read_per_million: 0.08,
            cache_write_per_million: 1.0,
        });
    }
    if lower.contains("opus") {
        return Some(ModelPricing {
            input_per_million: 15.0,
            output_per_million: 75.0,
            cache_read_per_million: 1.5,
            cache_write_per_million: 18.75,
        });
    }
    if lower.contains("gpt-4o-mini") {
        return Some(ModelPricing {
            input_per_million: 0.15,
            output_per_million: 0.60,
            cache_read_per_million: 0.075,
            cache_write_per_million: 0.15,
        });
    }
    if lower.contains("gpt-4o") {
        return Some(ModelPricing {
            input_per_million: 2.50,
            output_per_million: 10.0,
            cache_read_per_million: 1.25,
            cache_write_per_million: 2.50,
        });
    }
    if lower.contains("o1-mini") || lower.contains("o3-mini") {
        return Some(ModelPricing {
            input_per_million: 1.10,
            output_per_million: 4.40,
            cache_read_per_million: 0.55,
            cache_write_per_million: 1.10,
        });
    }
    if lower.contains("o1") {
        return Some(ModelPricing {
            input_per_million: 15.0,
            output_per_million: 60.0,
            cache_read_per_million: 7.50,
            cache_write_per_million: 15.0,
        });
    }
    if lower.contains("deepseek-reasoner") || lower.contains("deepseek-r1") || lower.contains("r1")
    {
        return Some(ModelPricing {
            input_per_million: 0.55,
            output_per_million: 2.19,
            cache_read_per_million: 0.14,
            cache_write_per_million: 0.55,
        });
    }
    if lower.contains("deepseek") {
        return Some(ModelPricing {
            input_per_million: 0.27,
            output_per_million: 1.10,
            cache_read_per_million: 0.07,
            cache_write_per_million: 0.27,
        });
    }
    if lower.contains("flash-lite") {
        return Some(ModelPricing {
            input_per_million: 0.0375,
            output_per_million: 0.15,
            cache_read_per_million: 0.01,
            cache_write_per_million: 0.0375,
        });
    }
    if lower.contains("gemini") && lower.contains("flash") {
        return Some(ModelPricing {
            input_per_million: 0.075,
            output_per_million: 0.30,
            cache_read_per_million: 0.01875,
            cache_write_per_million: 0.075,
        });
    }
    if lower.contains("gemini") && lower.contains("pro") {
        return Some(ModelPricing {
            input_per_million: 1.25,
            output_per_million: 5.0,
            cache_read_per_million: 0.3125,
            cache_write_per_million: 1.25,
        });
    }
    if lower.contains("gpt-4-turbo") || lower.contains("gpt-4-0125") || lower.contains("gpt-4-1106")
    {
        return Some(ModelPricing {
            input_per_million: 10.0,
            output_per_million: 30.0,
            cache_read_per_million: 5.0,
            cache_write_per_million: 10.0,
        });
    }
    None
}

impl TokenPricingSettings {
    pub fn default_pricing(&self) -> ModelPricing {
        ModelPricing {
            input_per_million: self.input_per_million,
            output_per_million: self.output_per_million,
            cache_read_per_million: self.cache_read_per_million,
            cache_write_per_million: self.cache_write_per_million,
        }
    }

    /// 按 `{scope}:{model_hash}` 查找单独定价。
    ///
    /// `scope` 让同一套连接参数（因而同一个 model_hash）在不同客户端下各自定价。
    pub fn effective_pricing(
        &self,
        scope: &str,
        model_hash: Option<&str>,
        model_id: &str,
    ) -> ModelPricing {
        if let Some(hash) = model_hash {
            if let Some(pricing) = self.models.get(&pricing_key(scope, hash)) {
                return *pricing;
            }
        }
        if let Some(pricing) = default_model_pricing(model_id) {
            return pricing;
        }
        self.default_pricing()
    }
}

/// 单独定价的存储键。
pub fn pricing_key(scope: &str, model_hash: &str) -> String {
    format!("{scope}:{model_hash}")
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProxyMode {
    #[default]
    Default,
    Custom,
}

impl ProxyMode {
    pub fn is_custom(self) -> bool {
        self == Self::Custom
    }
}

/// How Cursor TAB RPCs are routed.
///
/// `Direct` talks to the official Cursor endpoint, `Custom` forwards the
/// original RPCs to a user-provided compatible TAB service, `Local` answers
/// `StreamCpp` on this machine with a configured model.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TabMode {
    #[default]
    Direct,
    Custom,
    Local,
}

/// User-provided TAB service or locally served completion.
///
/// `api_key` and `address` only apply to `Custom`: the key authenticates the
/// forwarded RPCs, the address is the service base URL. `model` selects which
/// model that service runs, and in `Local` mode names the configured model that
/// answers the completion on this machine.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
pub struct TabSettings {
    pub mode: TabMode,
    pub address: String,
    #[serde(default)]
    pub api_key: String,
    #[serde(default)]
    pub model: String,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct DesktopSettings {
    #[serde(default)]
    pub silent_start: bool,
    #[serde(default = "default_true")]
    pub show_dock_icon: bool,
}

impl Default for DesktopSettings {
    fn default() -> Self {
        Self {
            silent_start: false,
            show_dock_icon: true,
        }
    }
}

fn default_true() -> bool {
    true
}

impl TabSettings {
    pub fn service_url(&self) -> Option<&str> {
        match self.mode {
            TabMode::Direct | TabMode::Local => None,
            TabMode::Custom => Some(&self.address),
        }
    }

    pub fn is_local(&self) -> bool {
        self.mode == TabMode::Local
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub enum CommitPromptLocale {
    #[default]
    #[serde(rename = "zh-CN")]
    ZhCn,
    #[serde(rename = "en-US")]
    EnUs,
}

impl CommitPromptLocale {
    pub fn from_interface_language(value: &str) -> Self {
        if value.eq_ignore_ascii_case("zh-CN") {
            Self::ZhCn
        } else {
            Self::EnUs
        }
    }

    pub fn default_prompt(self) -> &'static str {
        match self {
            Self::ZhCn => DEFAULT_COMMIT_PROMPT_ZH_CN.trim(),
            Self::EnUs => DEFAULT_COMMIT_PROMPT_EN_US.trim(),
        }
    }
}

impl<'de> Deserialize<'de> for CommitPromptLocale {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(Self::from_interface_language(&value))
    }
}

/// User preferences for Git commit message generation.
///
/// Empty `model_id` means 直连: forward the original Cursor RPC unchanged.
/// A non-empty value is the stable identifier of a configured built-in or
/// plugin model, and the request is generated locally through that model.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
pub struct CommitSettings {
    #[serde(default)]
    pub model_id: String,
    #[serde(default)]
    pub prompt: String,
    #[serde(default)]
    pub prompt_locale: CommitPromptLocale,
}

impl CommitSettings {
    pub fn is_direct(&self) -> bool {
        self.model_id.trim().is_empty()
    }

    pub fn effective_prompt(&self) -> &str {
        let trimmed = self.prompt.trim();
        if trimmed.is_empty() {
            self.prompt_locale.default_prompt()
        } else {
            trimmed
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
pub struct ProxySettingsInput {
    pub mode: ProxyMode,
    pub address: String,
    pub auth_enabled: bool,
    pub username: String,
    pub password: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct ProxySettings {
    pub mode: ProxyMode,
    pub address: String,
    pub auth_enabled: bool,
    pub username: String,
    pub has_password: bool,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub(crate) struct ProxySettingsSecret {
    pub mode: ProxyMode,
    pub address: String,
    pub auth_enabled: bool,
    pub username: String,
    pub password: String,
}

/// Reads the persisted outbound proxy row, falling back to "no proxy" when it
/// no longer parses.
///
/// `mode` is a closed enum whose stored wire value has already changed once, so
/// a row written by an older build can be unreadable by this one. Propagating
/// that error would be unrecoverable rather than merely noisy: every outbound
/// client is built from this value, and `set_proxy_settings` reads the row
/// before it writes, so the settings page could neither load nor replace the
/// row that broke it.
fn read_proxy_settings(value: &str) -> ProxySettingsSecret {
    serde_json::from_str(value).unwrap_or_else(|error| {
        tracing::warn!(%error, "ignoring unreadable outbound proxy settings");
        ProxySettingsSecret::default()
    })
}

/// Reads the persisted TAB row, falling back to 直连 when it no longer parses.
///
/// A row written by a build that still offered the bundled public service
/// stores `mode: "public"`, which this build no longer knows. Failing the read
/// would take down every TAB request and the settings page at once, so the row
/// degrades to 直连 and stays replaceable from the settings page.
fn read_tab_settings(value: &str) -> TabSettings {
    serde_json::from_str(value).unwrap_or_else(|error| {
        tracing::warn!(%error, "ignoring unreadable TAB settings");
        TabSettings::default()
    })
}

pub const PUBLIC_RELAY_URL: &str = "https://relay-hk1.baocode.dev";

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct RelaySettings {
    pub address: String,
    pub token: String,
}

impl Default for RelaySettings {
    fn default() -> Self {
        Self { address: PUBLIC_RELAY_URL.into(), token: String::new() }
    }
}

impl RelaySettings {
    pub(crate) fn trimmed(self) -> Self {
        Self { address: self.address.trim().into(), token: self.token.trim().into() }
    }
}

#[derive(Deserialize, Serialize)]
pub(crate) struct RemoteIdentity {
    pub key: [u8; 32],
    pub port: u16,
}

#[derive(Clone, Deserialize, Serialize)]
pub(crate) struct RemoteDevice {
    pub id: String,
    pub name: String,
    pub paired_at_ms: i64,
    pub token_hash: [u8; 32],
    pub device_id: Option<String>,
}

impl Store {
    pub(crate) async fn relay_settings(&self) -> Result<RelaySettings> {
        Ok(self.remote_setting("remote_relay").await?.unwrap_or_default())
    }

    pub(crate) async fn set_relay_settings(&self, settings: &RelaySettings) -> Result<()> {
        self.set_remote_setting("remote_relay", settings).await
    }

    pub(crate) async fn remote_enabled(&self) -> Result<bool> {
        Ok(self.remote_setting("remote_enabled").await?.unwrap_or_default())
    }

    pub(crate) async fn set_remote_enabled(&self, enabled: bool) -> Result<()> {
        self.set_remote_setting("remote_enabled", &enabled).await
    }

    pub(crate) async fn remote_identity(&self) -> Result<Option<RemoteIdentity>> {
        self.remote_setting("remote_identity").await
    }

    pub(crate) async fn set_remote_identity(&self, identity: &RemoteIdentity) -> Result<()> {
        self.set_remote_setting("remote_identity", identity).await
    }

    pub(crate) async fn remote_devices(&self) -> Result<Vec<RemoteDevice>> {
        Ok(self.remote_setting("remote_devices").await?.unwrap_or_default())
    }

    pub(crate) async fn set_remote_devices(&self, devices: &[RemoteDevice]) -> Result<()> {
        self.set_remote_setting("remote_devices", devices).await
    }

    async fn remote_setting<T: serde::de::DeserializeOwned>(&self, key: &str) -> Result<Option<T>> {
        let value = sqlx::query_scalar::<_, String>(
            "SELECT value_json FROM service_settings WHERE setting_key = ?",
        )
        .bind(key)
        .fetch_optional(&self.pool)
        .await?;
        Ok(value.as_deref().map(serde_json::from_str).transpose()?)
    }

    async fn set_remote_setting(&self, key: &str, value: &(impl Serialize + ?Sized)) -> Result<()> {
        let value = serde_json::to_string(value)?;
        let _write = self.writes.lock().await;
        sqlx::query("INSERT INTO service_settings(setting_key, value_json, updated_at_ms) VALUES (?, ?, ?) ON CONFLICT(setting_key) DO UPDATE SET value_json = excluded.value_json, updated_at_ms = excluded.updated_at_ms")
            .bind(key)
            .bind(value)
            .bind(now_ms())
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn external_api_settings(&self) -> Result<ExternalApiSettings> {
        let value = sqlx::query_scalar::<_, String>(
            "SELECT value_json FROM service_settings WHERE setting_key = ?",
        )
        .bind(EXTERNAL_API_SETTINGS_KEY)
        .fetch_optional(&self.pool)
        .await?;
        value
            .map(|value| serde_json::from_str(&value).map_err(Into::into))
            .unwrap_or_else(|| Ok(ExternalApiSettings::default()))
    }

    pub async fn set_external_api_settings(
        &self,
        mut settings: ExternalApiSettings,
    ) -> Result<ExternalApiSettings> {
        settings.api_key = settings.api_key.trim().to_owned();
        if settings.enabled && settings.api_key.is_empty() {
            return Err(crate::Error::Config(
                "external API key is required when enabled".into(),
            ));
        }
        let value_json = serde_json::to_string(&settings)?;
        let _write = self.writes.lock().await;
        sqlx::query("INSERT INTO service_settings(setting_key, value_json, updated_at_ms) VALUES (?, ?, ?) ON CONFLICT(setting_key) DO UPDATE SET value_json = excluded.value_json, updated_at_ms = excluded.updated_at_ms")
            .bind(EXTERNAL_API_SETTINGS_KEY)
            .bind(value_json)
            .bind(now_ms())
            .execute(&self.pool)
            .await?;
        Ok(settings)
    }

    pub(crate) async fn cursor_takeover_enabled(&self) -> Result<bool> {
        let value = sqlx::query_scalar::<_, String>(
            "SELECT value_json FROM service_settings WHERE setting_key = ?",
        )
        .bind(CURSOR_TAKEOVER_ENABLED_KEY)
        .fetch_optional(&self.pool)
        .await?;
        value
            .map(|value| serde_json::from_str(&value).map_err(Into::into))
            .unwrap_or(Ok(true))
    }

    pub(crate) async fn set_cursor_takeover_enabled(&self, enabled: bool) -> Result<()> {
        let value_json = serde_json::to_string(&enabled)?;
        let _write = self.writes.lock().await;
        sqlx::query(
            "INSERT INTO service_settings(setting_key, value_json, updated_at_ms) VALUES (?, ?, ?) ON CONFLICT(setting_key) DO UPDATE SET value_json = excluded.value_json, updated_at_ms = excluded.updated_at_ms",
        )
        .bind(CURSOR_TAKEOVER_ENABLED_KEY)
        .bind(value_json)
        .bind(now_ms())
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub(crate) async fn proxy_settings_secret(&self) -> Result<ProxySettingsSecret> {
        let value = sqlx::query_scalar::<_, String>(
            "SELECT value_json FROM service_settings WHERE setting_key = ?",
        )
        .bind(PROXY_SETTINGS_KEY)
        .fetch_optional(&self.pool)
        .await?;
        Ok(value
            .as_deref()
            .map_or_else(ProxySettingsSecret::default, read_proxy_settings))
    }

    pub async fn proxy_settings(&self) -> Result<ProxySettings> {
        let settings = self.proxy_settings_secret().await?;
        Ok(ProxySettings {
            mode: settings.mode,
            address: settings.address,
            auth_enabled: settings.auth_enabled,
            username: settings.username,
            has_password: !settings.password.is_empty(),
        })
    }

    pub async fn set_proxy_settings(&self, input: ProxySettingsInput) -> Result<ProxySettings> {
        let existing = self.proxy_settings_secret().await?;
        let address = input.address.trim().to_owned();
        if input.mode.is_custom() {
            let parsed = url::Url::parse(&address)
                .map_err(|error| crate::Error::Config(format!("invalid proxy address: {error}")))?;
            if !matches!(parsed.scheme(), "http" | "https" | "socks5" | "socks5h") {
                return Err(crate::Error::Config(
                    "proxy address must use http, https, socks5, or socks5h".into(),
                ));
            }
            reqwest::Proxy::all(&address)?;
        }
        let password = if input.auth_enabled {
            input
                .password
                .filter(|password| !password.is_empty())
                .unwrap_or(existing.password)
        } else {
            String::new()
        };
        let settings = ProxySettingsSecret {
            mode: input.mode,
            address,
            auth_enabled: input.auth_enabled,
            username: input.username.trim().to_owned(),
            password,
        };
        let value_json = serde_json::to_string(&settings)?;
        let _write = self.writes.lock().await;
        sqlx::query("INSERT INTO service_settings(setting_key, value_json, updated_at_ms) VALUES (?, ?, ?) ON CONFLICT(setting_key) DO UPDATE SET value_json = excluded.value_json, updated_at_ms = excluded.updated_at_ms")
            .bind(PROXY_SETTINGS_KEY)
            .bind(value_json)
            .bind(now_ms())
            .execute(&self.pool)
            .await?;
        self.proxy_settings().await
    }

    pub async fn tab_settings(&self) -> Result<TabSettings> {
        let value = sqlx::query_scalar::<_, String>(
            "SELECT value_json FROM service_settings WHERE setting_key = ?",
        )
        .bind(TAB_SETTINGS_KEY)
        .fetch_optional(&self.pool)
        .await?;
        Ok(value
            .as_deref()
            .map_or_else(TabSettings::default, read_tab_settings))
    }

    pub async fn set_tab_settings(&self, mut settings: TabSettings) -> Result<TabSettings> {
        settings.address = settings.address.trim().trim_end_matches('/').to_owned();
        settings.api_key = settings.api_key.trim().to_owned();
        settings.model = settings.model.trim().to_owned();
        if settings.mode == TabMode::Local {
            if settings.model.is_empty() {
                return Err(crate::Error::Config(
                    "TAB local mode requires a configured model".into(),
                ));
            }
            settings.address.clear();
            settings.api_key.clear();
        }
        if settings.mode == TabMode::Custom {
            if settings.address.is_empty() {
                return Err(crate::Error::Config(
                    "TAB service address is required when custom routing is enabled".into(),
                ));
            }
            let parsed = url::Url::parse(&settings.address).map_err(|error| {
                crate::Error::Config(format!("invalid TAB service address: {error}"))
            })?;
            if !matches!(parsed.scheme(), "http" | "https") {
                return Err(crate::Error::Config(
                    "TAB service address must use http or https".into(),
                ));
            }
            if parsed.host_str().is_none()
                || parsed.query().is_some()
                || parsed.fragment().is_some()
            {
                return Err(crate::Error::Config(
                    "TAB service address must be a base URL without a query or fragment".into(),
                ));
            }
        }
        let value_json = serde_json::to_string(&settings)?;
        let _write = self.writes.lock().await;
        sqlx::query("INSERT INTO service_settings(setting_key, value_json, updated_at_ms) VALUES (?, ?, ?) ON CONFLICT(setting_key) DO UPDATE SET value_json = excluded.value_json, updated_at_ms = excluded.updated_at_ms")
            .bind(TAB_SETTINGS_KEY)
            .bind(value_json)
            .bind(now_ms())
            .execute(&self.pool)
            .await?;
        Ok(settings)
    }

    pub async fn port_settings(&self) -> Result<PortSettings> {
        let value = sqlx::query_scalar::<_, String>(
            "SELECT value_json FROM service_settings WHERE setting_key = ?",
        )
        .bind(PORT_SETTINGS_KEY)
        .fetch_optional(&self.pool)
        .await?;
        value
            .map(|value| serde_json::from_str(&value).map_err(Into::into))
            .unwrap_or_else(|| Ok(PortSettings::default()))
    }

    pub async fn set_port_settings(&self, settings: PortSettings) -> Result<()> {
        let value_json = serde_json::to_string(&settings)?;
        let _write = self.writes.lock().await;
        sqlx::query(
            "INSERT INTO service_settings(setting_key, value_json, updated_at_ms) VALUES (?, ?, ?) ON CONFLICT(setting_key) DO UPDATE SET value_json = excluded.value_json, updated_at_ms = excluded.updated_at_ms",
        )
        .bind(PORT_SETTINGS_KEY)
        .bind(value_json)
        .bind(now_ms())
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn set_service_port(&self, port: u16) -> Result<()> {
        let mut settings = self.port_settings().await?;
        settings.service_port = port;
        self.set_port_settings(settings).await
    }

    pub async fn set_proxy_port(&self, port: u16) -> Result<()> {
        let mut settings = self.port_settings().await?;
        settings.proxy_port = port;
        self.set_port_settings(settings).await
    }

    pub async fn desktop_settings(&self) -> Result<DesktopSettings> {
        let value = sqlx::query_scalar::<_, String>(
            "SELECT value_json FROM service_settings WHERE setting_key = ?",
        )
        .bind(DESKTOP_SETTINGS_KEY)
        .fetch_optional(&self.pool)
        .await?;
        value
            .map(|value| serde_json::from_str(&value).map_err(Into::into))
            .unwrap_or_else(|| Ok(DesktopSettings::default()))
    }

    pub async fn set_desktop_settings(&self, settings: DesktopSettings) -> Result<()> {
        let value_json = serde_json::to_string(&settings)?;
        let _write = self.writes.lock().await;
        sqlx::query(
            "INSERT INTO service_settings(setting_key, value_json, updated_at_ms) VALUES (?, ?, ?) ON CONFLICT(setting_key) DO UPDATE SET value_json = excluded.value_json, updated_at_ms = excluded.updated_at_ms",
        )
        .bind(DESKTOP_SETTINGS_KEY)
        .bind(value_json)
        .bind(now_ms())
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn commit_settings(&self) -> Result<CommitSettings> {
        let value = sqlx::query_scalar::<_, String>(
            "SELECT value_json FROM service_settings WHERE setting_key = ?",
        )
        .bind(COMMIT_SETTINGS_KEY)
        .fetch_optional(&self.pool)
        .await?;
        value
            .map(|value| serde_json::from_str(&value).map_err(Into::into))
            .unwrap_or_else(|| Ok(CommitSettings::default()))
    }

    pub async fn set_commit_settings(&self, settings: CommitSettings) -> Result<CommitSettings> {
        let settings = CommitSettings {
            model_id: settings.model_id.trim().to_owned(),
            prompt: settings.prompt.trim().to_owned(),
            prompt_locale: settings.prompt_locale,
        };
        let value_json = serde_json::to_string(&settings)?;
        let _write = self.writes.lock().await;
        sqlx::query(
            "INSERT INTO service_settings(setting_key, value_json, updated_at_ms) VALUES (?, ?, ?) ON CONFLICT(setting_key) DO UPDATE SET value_json = excluded.value_json, updated_at_ms = excluded.updated_at_ms",
        )
        .bind(COMMIT_SETTINGS_KEY)
        .bind(value_json)
        .bind(now_ms())
        .execute(&self.pool)
        .await?;
        Ok(settings)
    }

    pub async fn pricing_settings(&self) -> Result<TokenPricingSettings> {
        let value = sqlx::query_scalar::<_, String>(
            "SELECT value_json FROM service_settings WHERE setting_key = ?",
        )
        .bind(PRICING_SETTINGS_KEY)
        .fetch_optional(&self.pool)
        .await?;
        value
            .map(|value| serde_json::from_str(&value).map_err(Into::into))
            .unwrap_or_else(|| Ok(TokenPricingSettings::default()))
    }

    pub async fn set_pricing_settings(
        &self,
        settings: TokenPricingSettings,
    ) -> Result<TokenPricingSettings> {
        let value_json = serde_json::to_string(&settings)?;
        let _write = self.writes.lock().await;
        sqlx::query(
            "INSERT INTO service_settings(setting_key, value_json, updated_at_ms) VALUES (?, ?, ?) ON CONFLICT(setting_key) DO UPDATE SET value_json = excluded.value_json, updated_at_ms = excluded.updated_at_ms",
        )
        .bind(PRICING_SETTINGS_KEY)
        .bind(value_json)
        .bind(now_ms())
        .execute(&self.pool)
        .await?;
        Ok(settings)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        read_proxy_settings, read_tab_settings, CommitPromptLocale, CommitSettings,
        ExternalApiSettings, ProxyMode, ProxySettingsInput, ProxySettingsSecret, Store, TabMode,
        TabSettings, TokenPricingSettings, DEFAULT_COMMIT_PROMPT_EN_US,
        DEFAULT_COMMIT_PROMPT_ZH_CN, PROXY_SETTINGS_KEY, TAB_SETTINGS_KEY,
    };

    /// The `outbound_proxy` row exactly as builds before the `system` -> `default`
    /// rename wrote it.
    const LEGACY_PROXY_ROW: &str =
        r#"{"mode":"system","address":"","auth_enabled":false,"username":"","password":""}"#;

    #[test]
    fn commit_prompt_locale_maps_unknown_interface_languages_to_english() {
        assert_eq!(
            serde_json::from_str::<CommitPromptLocale>(r#""zh-CN""#).unwrap(),
            CommitPromptLocale::ZhCn
        );
        assert_eq!(
            serde_json::from_str::<CommitPromptLocale>(r#""en-US""#).unwrap(),
            CommitPromptLocale::EnUs
        );
        assert_eq!(
            serde_json::from_str::<CommitPromptLocale>(r#""pt-BR""#).unwrap(),
            CommitPromptLocale::EnUs
        );
        assert_eq!(
            serde_json::to_string(&CommitPromptLocale::EnUs).unwrap(),
            r#""en-US""#
        );
    }

    #[test]
    fn default_commit_prompt_follows_its_saved_locale() {
        for (prompt_locale, expected) in [
            (CommitPromptLocale::ZhCn, DEFAULT_COMMIT_PROMPT_ZH_CN),
            (CommitPromptLocale::EnUs, DEFAULT_COMMIT_PROMPT_EN_US),
        ] {
            let settings = CommitSettings {
                prompt_locale,
                ..CommitSettings::default()
            };
            assert_eq!(settings.effective_prompt(), expected.trim());
        }
    }

    #[test]
    fn custom_commit_prompt_does_not_change_with_locale() {
        for prompt_locale in [CommitPromptLocale::ZhCn, CommitPromptLocale::EnUs] {
            let settings = CommitSettings {
                prompt: "custom prompt".into(),
                prompt_locale,
                ..CommitSettings::default()
            };
            assert_eq!(settings.effective_prompt(), "custom prompt");
        }
    }

    #[test]
    fn default_proxy_mode_uses_the_default_wire_value() {
        assert_eq!(ProxyMode::default(), ProxyMode::Default);
        assert_eq!(
            serde_json::to_string(&ProxyMode::default()).unwrap(),
            "\"default\""
        );
        assert_eq!(
            serde_json::from_str::<ProxyMode>("\"default\"").unwrap(),
            ProxyMode::Default
        );
        assert!(serde_json::from_str::<ProxyMode>("\"system\"").is_err());
    }

    #[test]
    fn an_unreadable_proxy_row_reads_as_no_proxy() {
        assert!(serde_json::from_str::<ProxySettingsSecret>(LEGACY_PROXY_ROW).is_err());

        let settings = read_proxy_settings(LEGACY_PROXY_ROW);
        assert_eq!(settings.mode, ProxyMode::Default);
        assert!(settings.address.is_empty());
        assert!(!settings.auth_enabled);
    }

    #[tokio::test]
    async fn a_proxy_row_from_an_older_build_stays_replaceable() {
        let directory = tempfile::tempdir().unwrap();
        let url = format!("sqlite://{}", directory.path().join("test.db").display());
        let store = Store::connect(&url).await.unwrap();
        sqlx::query(
            "INSERT INTO service_settings(setting_key, value_json, updated_at_ms) VALUES (?, ?, 0)",
        )
        .bind(PROXY_SETTINGS_KEY)
        .bind(LEGACY_PROXY_ROW)
        .execute(store.pool())
        .await
        .unwrap();

        // Reading must not fail: every outbound client is built from this value.
        assert_eq!(
            store.proxy_settings().await.unwrap().mode,
            ProxyMode::Default
        );

        // And the settings page must be able to overwrite the row that broke it.
        let saved = store
            .set_proxy_settings(ProxySettingsInput {
                mode: ProxyMode::Custom,
                address: "http://127.0.0.1:7890".into(),
                auth_enabled: false,
                username: String::new(),
                password: None,
            })
            .await
            .unwrap();
        assert_eq!(saved.mode, ProxyMode::Custom);
        assert_eq!(saved.address, "http://127.0.0.1:7890");
    }

    /// The `cursor_tab` row exactly as builds that still shipped the bundled
    /// public service wrote it.
    const PUBLIC_TAB_ROW: &str = r#"{"mode":"public","address":""}"#;

    #[test]
    fn a_tab_row_from_the_public_service_build_reads_as_direct() {
        assert!(serde_json::from_str::<TabSettings>(PUBLIC_TAB_ROW).is_err());

        let settings = read_tab_settings(PUBLIC_TAB_ROW);
        assert_eq!(settings.mode, TabMode::Direct);
        assert_eq!(settings.service_url(), None);
    }

    #[tokio::test]
    async fn tab_settings_persist_the_service_key_and_model() {
        let directory = tempfile::tempdir().unwrap();
        let url = format!("sqlite://{}", directory.path().join("test.db").display());
        let store = Store::connect(&url).await.unwrap();
        sqlx::query(
            "INSERT INTO service_settings(setting_key, value_json, updated_at_ms) VALUES (?, ?, 0)",
        )
        .bind(TAB_SETTINGS_KEY)
        .bind(PUBLIC_TAB_ROW)
        .execute(store.pool())
        .await
        .unwrap();

        // The legacy row must not block the settings page from replacing it.
        assert_eq!(store.tab_settings().await.unwrap().mode, TabMode::Direct);

        let saved = store
            .set_tab_settings(TabSettings {
                mode: TabMode::Custom,
                address: " https://tab.example.com/ ".into(),
                api_key: " tab-key ".into(),
                model: " qwen3-coder ".into(),
            })
            .await
            .unwrap();
        assert_eq!(saved.address, "https://tab.example.com");
        assert_eq!(saved.api_key, "tab-key");
        assert_eq!(saved.model, "qwen3-coder");
        assert_eq!(
            store.tab_settings().await.unwrap().service_url(),
            Some("https://tab.example.com")
        );

        assert!(store
            .set_tab_settings(TabSettings {
                mode: TabMode::Custom,
                address: "  ".into(),
                ..TabSettings::default()
            })
            .await
            .is_err());
    }

    #[tokio::test]
    async fn local_tab_requires_a_model_and_clears_service_credentials() {
        let directory = tempfile::tempdir().unwrap();
        let url = format!("sqlite://{}", directory.path().join("test.db").display());
        let store = Store::connect(&url).await.unwrap();

        assert!(store
            .set_tab_settings(TabSettings {
                mode: TabMode::Local,
                ..TabSettings::default()
            })
            .await
            .is_err());

        let saved = store
            .set_tab_settings(TabSettings {
                mode: TabMode::Local,
                address: " https://tab.example.com ".into(),
                api_key: " tab-key ".into(),
                model: " step-5-preview ".into(),
            })
            .await
            .unwrap();
        assert_eq!(saved.model, "step-5-preview");
        assert!(saved.address.is_empty());
        assert!(saved.api_key.is_empty());
        assert!(saved.is_local());
        assert_eq!(saved.service_url(), None);
        assert!(store.tab_settings().await.unwrap().is_local());
    }

    #[tokio::test]
    async fn token_pricing_settings_persists_and_reads_back() {
        let directory = tempfile::tempdir().unwrap();
        let url = format!("sqlite://{}", directory.path().join("test.db").display());
        let store = Store::connect(&url).await.unwrap();

        let defaults = TokenPricingSettings::default();
        assert_eq!(
            defaults.default_pricing(),
            super::ModelPricing {
                input_per_million: 0.0,
                output_per_million: 0.0,
                cache_read_per_million: 0.0,
                cache_write_per_million: 0.0,
            }
        );
        assert_eq!(
            defaults.effective_pricing("cursor", None, "unknown-custom-model"),
            defaults.default_pricing()
        );

        assert_eq!(
            store.pricing_settings().await.unwrap(),
            TokenPricingSettings::default()
        );

        let mut models = std::collections::BTreeMap::new();
        models.insert(
            "cursor:custom-hash".into(),
            super::ModelPricing {
                input_per_million: 1.0,
                output_per_million: 2.0,
                cache_read_per_million: 0.1,
                cache_write_per_million: 0.5,
            },
        );
        let custom = TokenPricingSettings {
            input_per_million: 3.0,
            output_per_million: 15.0,
            cache_read_per_million: 0.3,
            cache_write_per_million: 3.75,
            models,
        };
        let saved = store.set_pricing_settings(custom.clone()).await.unwrap();
        assert_eq!(saved, custom);

        let loaded = store.pricing_settings().await.unwrap();
        assert_eq!(loaded, custom);

        // Effective pricing tests
        // 1. 按作用域 + model hash：同一 hash 在别的客户端下不生效
        let hash_pricing = loaded.effective_pricing("cursor", Some("custom-hash"), "any-model");
        assert_eq!(hash_pricing.input_per_million, 1.0);
        let other_scope = loaded.effective_pricing("codex", Some("custom-hash"), "any-model");
        assert_eq!(other_scope.input_per_million, 3.0);

        // 2. By default model id (e.g. claude-3-5-sonnet)
        let claude_pricing = loaded.effective_pricing("claude", None, "claude-3-5-sonnet-20241022");
        assert_eq!(claude_pricing.input_per_million, 3.0);
        assert_eq!(claude_pricing.output_per_million, 15.0);

        // 3. Fallback to global default
        let unknown_pricing = loaded.effective_pricing("codex", None, "unknown-custom-model");
        assert_eq!(unknown_pricing.input_per_million, 3.0);
        assert_eq!(unknown_pricing.output_per_million, 15.0);
    }

    #[tokio::test]
    async fn external_api_requires_a_key_and_persists_its_switch() {
        let directory = tempfile::tempdir().unwrap();
        let url = format!("sqlite://{}", directory.path().join("test.db").display());
        let store = Store::connect(&url).await.unwrap();

        assert_eq!(
            store.external_api_settings().await.unwrap(),
            ExternalApiSettings::default()
        );
        assert!(store
            .set_external_api_settings(ExternalApiSettings {
                enabled: true,
                api_key: String::new(),
            })
            .await
            .is_err());
        let settings = ExternalApiSettings {
            enabled: true,
            api_key: "local-test-key".into(),
        };
        assert_eq!(
            store
                .set_external_api_settings(settings.clone())
                .await
                .unwrap(),
            settings
        );
        assert_eq!(
            Store::connect(&url)
                .await
                .unwrap()
                .external_api_settings()
                .await
                .unwrap(),
            settings
        );
    }
}

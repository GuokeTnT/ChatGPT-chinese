pub mod config;
pub mod store;

use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

pub use config::{activate_profile, restore_baseline, ActiveConfig};

pub const PROVIDER_SCHEMA_VERSION: u32 = 3;
pub const DEFAULT_CONTEXT_WINDOW: u64 = 128_000;
pub const REASONING_LEVELS: [&str; 7] =
    ["none", "minimal", "low", "medium", "high", "xhigh", "max"];

#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct ModelSpec {
    pub id: String,
}

impl ModelSpec {
    pub fn validate(&self) -> Result<(), String> {
        let id = self.id.trim();
        if id.is_empty() {
            return Err("模型 ID 不能为空".to_owned());
        }
        if id.chars().count() > 128 {
            let preview: String = id.chars().take(32).collect();
            return Err(format!("模型 ID 过长：{preview}…"));
        }
        if id.chars().any(|c| c.is_control() || c.is_whitespace()) {
            return Err(format!("模型 ID 不能包含空白或控制字符：{id}"));
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ApiFormat {
    #[default]
    Responses,
    ChatCompletions,
}

impl ApiFormat {
    pub fn label(self) -> &'static str {
        match self {
            Self::Responses => "OpenAI Responses",
            Self::ChatCompletions => "OpenAI Chat Completions",
        }
    }

    pub fn wire_api(self) -> &'static str {
        match self {
            Self::Responses => "responses",
            Self::ChatCompletions => "chat_completions",
        }
    }
}

/// Provider profile. `api_key` is intentionally never emitted by `Debug`.
#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct ProviderProfile {
    pub id: String,
    pub name: String,
    pub base_url: String,
    pub api_key: String,
    pub models: Vec<ModelSpec>,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub api_format: ApiFormat,
    /// When false no context_window fields are written to the model catalog.
    #[serde(default = "default_enabled")]
    pub supports_long_context: bool,
    #[serde(default = "default_enabled")]
    pub supports_reasoning: bool,
    #[serde(default)]
    pub supports_image_input: bool,
    #[serde(default)]
    pub selected_model: String,
    #[serde(default = "default_context")]
    pub context_window: u64,
    /// Optional output-token limit. Kept in providers.json and written to each
    /// model catalog entry as `max_output_tokens` when set; empty means unset.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_output_tokens: Option<u64>,
    /// Optional per-model display names shown in the model menu. Keys are
    /// model IDs; entries for models no longer selected are dropped on save.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub display_names: BTreeMap<String, String>,
    #[serde(default = "default_effort")]
    pub reasoning_effort: String,
    #[serde(default)]
    pub created_at: u64,
    #[serde(default)]
    pub updated_at: u64,
}

fn default_context() -> u64 {
    DEFAULT_CONTEXT_WINDOW
}

fn default_effort() -> String {
    "high".to_owned()
}

fn default_enabled() -> bool {
    true
}

impl fmt::Debug for ProviderProfile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ProviderProfile")
            .field("id", &self.id)
            .field("name", &self.name)
            .field("base_url", &self.base_url)
            .field("api_key", &"<redacted>")
            .field("models", &self.models.len())
            .field("notes", &self.notes)
            .field("api_format", &self.api_format)
            .field("supports_long_context", &self.supports_long_context)
            .field("supports_reasoning", &self.supports_reasoning)
            .field("supports_image_input", &self.supports_image_input)
            .field("selected_model", &self.selected_model)
            .field("context_window", &self.context_window)
            .field("max_output_tokens", &self.max_output_tokens)
            .field("display_names", &self.display_names.len())
            .field("reasoning_effort", &self.reasoning_effort)
            .finish()
    }
}

impl ProviderProfile {
    pub fn selected(&self) -> Option<&ModelSpec> {
        self.models
            .iter()
            .find(|model| model.id == self.selected_model)
            .or_else(|| self.models.first())
    }

    pub fn normalize_and_validate(&mut self) -> Result<(), String> {
        self.name = self.name.trim().to_owned();
        if self.name.is_empty() {
            return Err("供应商名称不能为空".to_owned());
        }
        if self.name.chars().count() > 40 || self.name.chars().any(char::is_control) {
            return Err("供应商名称最多 40 个字符，且不能包含控制字符".to_owned());
        }
        self.notes = self.notes.trim().to_owned();
        if self.notes.chars().count() > 160 || self.notes.chars().any(char::is_control) {
            return Err("备注最多 160 个字符，且不能包含控制字符".to_owned());
        }
        self.base_url = normalize_base_url(&self.base_url)?;
        self.api_key = self.api_key.trim().to_owned();
        if self.api_key.is_empty() {
            return Err("API Key 不能为空".to_owned());
        }
        if self.api_key.len() > 8192
            || self
                .api_key
                .chars()
                .any(|c| c.is_control() || c.is_whitespace())
        {
            return Err("API Key 格式无效：不能包含空白或控制字符，且长度不能超过 8192".to_owned());
        }
        if self.models.is_empty() {
            return Err("至少需要填写一个模型 ID".to_owned());
        }
        if self.models.len() > 64 {
            return Err("单个供应商最多配置 64 个模型".to_owned());
        }
        let mut seen = std::collections::HashSet::new();
        for model in &self.models {
            model.validate()?;
            if !seen.insert(model.id.clone()) {
                return Err(format!("模型 ID 重复：{}", model.id));
            }
        }
        if self.selected_model.trim().is_empty() {
            self.selected_model = self.models[0].id.clone();
        }
        self.selected_model = self.selected_model.trim().to_owned();
        if !self
            .models
            .iter()
            .any(|model| model.id == self.selected_model)
        {
            return Err(format!("默认模型不在模型列表中：{}", self.selected_model));
        }
        if self.supports_long_context && !(4_096..=4_000_000).contains(&self.context_window) {
            return Err("开启长上下文窗口时，窗口大小必须在 4096 到 4000000 之间".to_owned());
        }
        if let Some(max_output) = self.max_output_tokens {
            if !(1..=4_000_000).contains(&max_output) {
                return Err("最大输出 Token 必须在 1 到 4000000 之间".to_owned());
            }
        }
        let valid_ids: std::collections::HashSet<&str> =
            self.models.iter().map(|model| model.id.as_str()).collect();
        let mut cleaned_names = BTreeMap::new();
        for (id, name) in std::mem::take(&mut self.display_names) {
            if !valid_ids.contains(id.as_str()) {
                continue;
            }
            let name = name.trim().to_owned();
            if name.is_empty() {
                continue;
            }
            if name.chars().count() > 60 || name.chars().any(char::is_control) {
                return Err(format!(
                    "模型 {id} 的显示名称最多 60 个字符，且不能包含控制字符"
                ));
            }
            cleaned_names.insert(id, name);
        }
        self.display_names = cleaned_names;
        if !REASONING_LEVELS.contains(&self.reasoning_effort.as_str()) {
            return Err("不支持的推理强度".to_owned());
        }
        Ok(())
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct ProviderStore {
    #[serde(default)]
    pub schema_version: u32,
    #[serde(default)]
    pub providers: Vec<ProviderProfile>,
    #[serde(default)]
    pub active_id: Option<String>,
    /// Raw config.toml before this tool first took over provider routing.
    /// Kept only on disk in providers.json; never logged or shown in diagnostics.
    #[serde(default)]
    pub baseline_config: Option<String>,
    /// Raw model catalog before this tool first overwrote the shared
    /// `cc-switch-model-catalog.json`. Restored together with the config.
    #[serde(default)]
    pub baseline_catalog: Option<String>,
    /// Whether `baseline_catalog` has been captured. Kept separate from the
    /// Option because `None` can also mean "no catalog existed at takeover".
    /// Older stores can contain `baseline_config` without this flag.
    #[serde(default)]
    pub baseline_catalog_captured: bool,
}

impl Default for ProviderStore {
    fn default() -> Self {
        Self {
            schema_version: PROVIDER_SCHEMA_VERSION,
            providers: Vec::new(),
            active_id: None,
            baseline_config: None,
            baseline_catalog: None,
            baseline_catalog_captured: false,
        }
    }
}

impl fmt::Debug for ProviderStore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ProviderStore")
            .field("providers", &self.providers.len())
            .field("active_id", &self.active_id)
            .field("has_baseline", &self.baseline_config.is_some())
            .field("has_baseline_catalog", &self.baseline_catalog.is_some())
            .field("baseline_catalog_captured", &self.baseline_catalog_captured)
            .finish()
    }
}

impl ProviderStore {
    pub fn profile(&self, id: &str) -> Option<&ProviderProfile> {
        self.providers.iter().find(|profile| profile.id == id)
    }

    pub fn profile_mut(&mut self, id: &str) -> Option<&mut ProviderProfile> {
        self.providers.iter_mut().find(|profile| profile.id == id)
    }
}

/// Parses an optional token limit entered in a text box. Empty input means
/// "unset". Plain positive integers, thousands separators, and `k` / `m`
/// shorthand (for example `128k` or `1.5M`) are accepted, mirroring CC
/// Switch's TokenLimitInput.
pub fn parse_token_limit(raw: &str) -> Result<Option<u64>, String> {
    let compact: String = raw
        .chars()
        .filter(|ch| !matches!(ch, ',' | '_' | ' ' | '\t'))
        .collect();
    if compact.is_empty() {
        return Ok(None);
    }
    let invalid = || "请输入正整数，或使用 128k / 1.5M 这样的写法".to_owned();
    let lower = compact.to_ascii_lowercase();
    let (number, multiplier) = if let Some(stem) = lower.strip_suffix('k') {
        (stem, 1_000_u64)
    } else if let Some(stem) = lower.strip_suffix('m') {
        (stem, 1_000_000_u64)
    } else {
        (lower.as_str(), 1_u64)
    };
    if number.is_empty() {
        return Err(invalid());
    }
    if multiplier == 1 {
        if !number.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(invalid());
        }
        let value: u64 = number.parse().map_err(|_| invalid())?;
        if value == 0 {
            return Err(invalid());
        }
        return Ok(Some(value));
    }
    let mut parts = number.split('.');
    let whole = parts.next().unwrap_or("");
    let fraction = parts.next();
    if parts.next().is_some() {
        return Err(invalid());
    }
    if !whole.bytes().all(|byte| byte.is_ascii_digit()) || whole.len() > 9 {
        return Err(invalid());
    }
    if let Some(fraction) = fraction {
        if fraction.is_empty() || !fraction.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(invalid());
        }
    }
    if whole.is_empty() && fraction.is_none() {
        return Err(invalid());
    }
    let normalized = if whole.is_empty() {
        format!("0.{}", fraction.unwrap_or(""))
    } else {
        number.to_owned()
    };
    let value: f64 = normalized.parse().map_err(|_| invalid())?;
    let scaled = (value * multiplier as f64).round();
    if !scaled.is_finite() || !(1.0..=1_000_000_000_000.0).contains(&scaled) {
        return Err(invalid());
    }
    Ok(Some(scaled as u64))
}

/// A model may stay selected after a refresh only when the API returned it or
/// the user manually added it during this edit session.
pub fn model_is_available(id: &str, discovered: &[String], manual_models: &[String]) -> bool {
    discovered.iter().any(|item| item == id) || manual_models.iter().any(|item| item == id)
}

/// Drops stale selections (for example an old preset default such as
/// `deepseek-chat`) after a fresh `GET /models` result replaces the list.
pub fn retain_available_models(
    selected: &mut Vec<String>,
    discovered: &[String],
    manual_models: &[String],
) {
    selected.retain(|id| model_is_available(id, discovered, manual_models));
}

pub fn normalize_base_url(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("API 地址不能为空".to_owned());
    }
    if trimmed.len() > 2048 || trimmed.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err("API 地址格式无效".to_owned());
    }
    let url = Url::parse(trimmed).map_err(|error| format!("API 地址无法解析：{error}"))?;
    if !url.username().is_empty() || url.password().is_some() {
        return Err("API 地址不能包含用户名或密码".to_owned());
    }
    if url.query().is_some() || url.fragment().is_some() {
        return Err("API 地址不能包含查询参数或片段".to_owned());
    }
    let scheme = url.scheme();
    if scheme != "https" {
        let host = url.host_str().unwrap_or("");
        let loopback =
            host == "localhost" || host == "127.0.0.1" || host == "::1" || host == "[::1]";
        if scheme != "http" || !loopback {
            return Err("API 地址必须使用 HTTPS（仅 localhost / 127.0.0.1 允许 HTTP）".to_owned());
        }
    }
    if url.host_str().unwrap_or("").is_empty() {
        return Err("API 地址缺少主机名".to_owned());
    }
    Ok(url.as_str().trim_end_matches('/').to_owned())
}

pub fn models_endpoint(base_url: &str) -> Result<String, String> {
    let base = normalize_base_url(base_url)?;
    let mut url = Url::parse(&base).map_err(|error| error.to_string())?;
    let path = url.path().trim_end_matches('/');
    if !path.ends_with("/models") {
        url.set_path(&format!("{path}/models"));
    }
    Ok(url.to_string())
}

pub fn parse_models_text(text: &str) -> Vec<String> {
    let mut models = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for line in text.lines() {
        for raw in line.split(',') {
            let id = raw.trim();
            if !id.is_empty() && seen.insert(id.to_owned()) {
                models.push(id.to_owned());
            }
        }
    }
    models
}

#[derive(Clone, Serialize)]
pub struct ConnectionReport {
    pub ok: bool,
    pub status: u16,
    pub latency_ms: u128,
    pub discovered_models: usize,
    pub selected_model_found: Option<bool>,
    pub message: String,
}

fn response_model_ids_owned(value: Value) -> Vec<String> {
    let mut ids = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let items = value
        .get("data")
        .or_else(|| value.get("models"))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    for item in items {
        if let Some(id) = item
            .get("id")
            .or_else(|| item.get("slug"))
            .or_else(|| item.get("name"))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|id| !id.is_empty() && id.len() <= 256)
        {
            if seen.insert(id.to_owned()) {
                ids.push(id.to_owned());
            }
        }
    }
    ids
}

/// User-triggered model discovery for a provider form that has not been saved
/// yet. Only GET /models is called; credentials never leave the local process
/// except in the HTTPS request to the URL the user entered.
pub fn discover_models(
    base_url: &str,
    api_key: &str,
    max_models: usize,
) -> Result<Vec<String>, String> {
    let endpoint = models_endpoint(base_url)?;
    let key = api_key.trim();
    if key.is_empty() {
        return Err("请先填写 API Key，再获取模型列表".to_owned());
    }
    let response = crate::net::winhttp::request("GET", &endpoint, Some(key), None, 15_000)
        .map_err(|error| format!("无法连接供应商：{error}"))?;
    match response.status {
        401 | 403 => Err(format!(
            "认证失败（HTTP {}）。请检查 API Key 是否有效以及是否有权限。",
            response.status
        )),
        404 | 405 => Err(format!(
            "接口可达，但 GET /models 返回 HTTP {}；该网关不提供模型列表，请使用“手动添加模型”。",
            response.status
        )),
        status if !(200..300).contains(&status) => Err(format!(
            "接口返回 HTTP {status}，请检查地址、余额或网关状态。"
        )),
        _ => {
            let value = serde_json::from_slice::<Value>(&response.body)
                .map_err(|_| "接口返回成功，但响应不是有效的模型 JSON".to_owned())?;
            let mut ids = response_model_ids_owned(value);
            if ids.len() > max_models {
                ids.truncate(max_models);
            }
            Ok(ids)
        }
    }
}

/// Pure interpretation of a `/models` response so it can be unit tested
/// without sending any real credentials over the network.
pub fn interpret_models_response(
    profile: &ProviderProfile,
    status: u16,
    body: &[u8],
    latency_ms: u128,
) -> ConnectionReport {
    let mut report = ConnectionReport {
        ok: false,
        status,
        latency_ms,
        discovered_models: 0,
        selected_model_found: None,
        message: String::new(),
    };
    if status == 401 || status == 403 {
        report.message =
            format!("认证失败（HTTP {status}）。请检查 API Key 是否有效以及是否有权限。");
        return report;
    }
    if status == 404 || status == 405 {
        report.message = format!("服务可达，但 GET /models 返回 HTTP {status}；该网关可能不提供模型列表，无法据此确认密钥。");
        return report;
    }
    if !(200..300).contains(&status) {
        report.message = format!("接口返回 HTTP {status}，请检查地址、余额或网关状态。");
        return report;
    }
    let ids = serde_json::from_slice::<Value>(body)
        .ok()
        .map(response_model_ids_owned)
        .unwrap_or_default();
    report.discovered_models = ids.len();
    let selected = profile
        .selected()
        .map(|model| model.id.as_str())
        .unwrap_or("");
    if !ids.is_empty() {
        report.selected_model_found = Some(ids.iter().any(|id| id == selected));
    }
    report.ok = true;
    report.message = if ids.is_empty() {
        "接口响应成功（HTTP 2xx），可继续使用；未在响应中发现模型列表。".to_owned()
    } else if report.selected_model_found == Some(false) {
        format!(
            "连接成功，发现 {} 个模型，但列表中没有当前模型 {}。供应商可能使用了别名，仍可尝试使用。",
            ids.len(),
            selected
        )
    } else {
        format!(
            "连接成功，发现 {} 个模型，当前模型 {} 可用。",
            ids.len(),
            selected
        )
    };
    report
}

/// User-triggered connectivity check. Only GET /models is called; no chat
/// completion is generated and therefore this does not consume output tokens.
pub fn test_connection(profile: &ProviderProfile) -> ConnectionReport {
    let endpoint = match models_endpoint(&profile.base_url) {
        Ok(endpoint) => endpoint,
        Err(error) => {
            return ConnectionReport {
                ok: false,
                status: 0,
                latency_ms: 0,
                discovered_models: 0,
                selected_model_found: None,
                message: error,
            };
        }
    };
    match crate::net::winhttp::request("GET", &endpoint, Some(&profile.api_key), None, 15_000) {
        Ok(response) => interpret_models_response(
            profile,
            response.status,
            &response.body,
            response.elapsed_ms,
        ),
        Err(error) => ConnectionReport {
            ok: false,
            status: 0,
            latency_ms: 0,
            discovered_models: 0,
            selected_model_found: None,
            message: format!("无法连接供应商：{error}"),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    pub fn sample_profile(id: &str) -> ProviderProfile {
        ProviderProfile {
            id: id.to_owned(),
            name: "示例供应商".to_owned(),
            base_url: "https://api.example.com/v1".to_owned(),
            api_key: "sk-unit-test-secret-never-log".to_owned(),
            models: vec![ModelSpec {
                id: "demo-model".to_owned(),
            }],
            notes: "测试备注".to_owned(),
            api_format: ApiFormat::Responses,
            supports_long_context: true,
            supports_reasoning: true,
            supports_image_input: false,
            selected_model: "demo-model".to_owned(),
            context_window: 128_000,
            max_output_tokens: None,
            display_names: BTreeMap::new(),
            reasoning_effort: "high".to_owned(),
            created_at: 1,
            updated_at: 1,
        }
    }

    #[test]
    fn profile_validation_normalizes_and_redacts_debug() {
        let mut profile = sample_profile("cz_demo");
        profile.base_url = "https://api.example.com/v1/".to_owned();
        profile.normalize_and_validate().unwrap();
        assert_eq!(profile.base_url, "https://api.example.com/v1");
        let debug = format!("{profile:?}");
        assert!(!debug.contains("sk-unit-test-secret"));
        assert!(debug.contains("<redacted>"));
        let json = serde_json::to_string(&profile).unwrap();
        assert!(json.contains("models"));
        assert!(!format!("{:?}", ProviderStore::default()).contains("sk-"));
    }

    #[test]
    fn rejects_unsafe_urls_bad_keys_and_duplicate_models() {
        assert!(normalize_base_url("http://api.example.com/v1").is_err());
        assert!(normalize_base_url("https://user:pass@api.example.com/v1").is_err());
        assert!(normalize_base_url("https://api.example.com/v1?x=1").is_err());
        assert!(normalize_base_url("http://127.0.0.1:11434/v1").is_ok());
        let mut profile = sample_profile("cz_demo");
        profile.api_key = "sk-bad\r\nX-Injected: 1".to_owned();
        assert!(profile.normalize_and_validate().is_err());
        let mut profile = sample_profile("cz_demo");
        profile.models.push(profile.models[0].clone());
        assert!(profile.normalize_and_validate().is_err());
        let mut legacy = serde_json::to_value(sample_profile("cz_demo")).unwrap();
        legacy["models"][0]["input_price"] = serde_json::json!(99.0);
        let migrated: ProviderProfile = serde_json::from_value(legacy).unwrap();
        assert_eq!(migrated.models[0].id, "demo-model");
        let encoded = serde_json::to_string(&migrated).unwrap();
        assert!(!encoded.contains("price"), "legacy prices must be dropped");
    }

    #[test]
    fn parses_models_and_connection_responses_without_leaking_secrets() {
        assert_eq!(
            parse_models_text("model-a\nmodel-b, model-a\n\nmodel-c"),
            vec!["model-a", "model-b", "model-c"]
        );
        assert_eq!(
            models_endpoint("https://api.example.com/v1").unwrap(),
            "https://api.example.com/v1/models"
        );
        assert_eq!(
            models_endpoint("https://api.example.com/v1/models").unwrap(),
            "https://api.example.com/v1/models"
        );
        let profile = sample_profile("cz_demo");
        let ok = interpret_models_response(
            &profile,
            200,
            br#"{"object":"list","data":[{"id":"demo-model"},{"id":"other"}]}"#,
            42,
        );
        assert!(ok.ok);
        assert_eq!(ok.discovered_models, 2);
        assert_eq!(ok.selected_model_found, Some(true));
        let parsed = response_model_ids_owned(serde_json::json!({
            "data": [
                {"id": " demo-model "},
                {"slug": "vendor/model-b"},
                {"name": "model-a"},
                {"id": "demo-model"},
                {"id": ""},
                {"id": 7}
            ]
        }));
        assert_eq!(parsed, vec!["demo-model", "vendor/model-b", "model-a"]);
        let auth = interpret_models_response(&profile, 401, b"{}", 10);
        assert!(!auth.ok);
        assert!(auth.message.contains("认证失败"));
        assert!(!auth.message.contains("sk-unit-test"));
        assert!(!interpret_models_response(&profile, 404, b"", 8).ok);
    }

    #[test]
    fn parses_optional_token_limits_and_shorthand() {
        assert_eq!(parse_token_limit(""), Ok(None));
        assert_eq!(parse_token_limit("   "), Ok(None));
        assert_eq!(parse_token_limit("128000"), Ok(Some(128_000)));
        assert_eq!(parse_token_limit("128k"), Ok(Some(128_000)));
        assert_eq!(parse_token_limit("1.5M"), Ok(Some(1_500_000)));
        assert_eq!(parse_token_limit("32,000"), Ok(Some(32_000)));
        assert_eq!(parse_token_limit("32000"), Ok(Some(32_000)));
        for invalid in ["0", "abc", "12x", "k", "1.2.3", "-5", "1k5"] {
            assert!(
                parse_token_limit(invalid).is_err(),
                "{invalid} should be rejected"
            );
        }
    }

    #[test]
    fn fresh_fetch_drops_stale_default_but_keeps_api_and_manual_models() {
        let discovered: Vec<String> = ["m1", "m2", "m3", "m4"]
            .into_iter()
            .map(str::to_owned)
            .collect();
        let manual: Vec<String> = vec!["my-manual-model".to_owned()];
        let mut selected: Vec<String> = ["deepseek-chat", "m1", "m3", "my-manual-model"]
            .into_iter()
            .map(str::to_owned)
            .collect();
        retain_available_models(&mut selected, &discovered, &manual);
        assert_eq!(selected, vec!["m1", "m3", "my-manual-model"]);
        assert!(!selected.iter().any(|id| id == "deepseek-chat"));
        assert!(!model_is_available("deepseek-chat", &discovered, &manual));
        assert!(model_is_available("m4", &discovered, &manual));
        assert!(model_is_available("my-manual-model", &discovered, &manual));
    }
}

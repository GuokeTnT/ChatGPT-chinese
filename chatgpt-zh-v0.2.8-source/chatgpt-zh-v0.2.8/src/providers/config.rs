use anyhow::{anyhow, Context, Result};
use serde_json::{json, Value};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use toml_edit::{value, DocumentMut, Item, Table};

use super::{store, ProviderProfile, ProviderStore};

/// CC Switch routes every direct third-party Codex provider through this
/// table id. Keeping the same id lets the ChatGPT desktop client reuse its
/// existing "custom" session bucket instead of splitting history per vendor.
pub const ROUTE_ID: &str = "custom";
/// CC Switch's generated catalog filename inside the Codex home directory.
pub const CATALOG_FILENAME: &str = "cc-switch-model-catalog.json";

const MANAGED_TOP_LEVEL: [&str; 6] = [
    "model_provider",
    "model",
    "model_reasoning_effort",
    "model_catalog_json",
    "openai_base_url",
    "experimental_bearer_token",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ActiveConfig {
    Missing,
    Configured {
        provider_id: Option<String>,
        model: Option<String>,
    },
}

pub fn inspect_config(config_path: &Path) -> ActiveConfig {
    let Ok(text) = fs::read_to_string(config_path) else {
        return ActiveConfig::Missing;
    };
    let Ok(doc) = text.parse::<DocumentMut>() else {
        return ActiveConfig::Configured {
            provider_id: None,
            model: None,
        };
    };
    ActiveConfig::Configured {
        provider_id: doc
            .get("model_provider")
            .and_then(Item::as_str)
            .map(str::to_owned),
        model: doc.get("model").and_then(Item::as_str).map(str::to_owned),
    }
}

pub fn catalog_path(config_path: &Path) -> std::path::PathBuf {
    config_path.with_file_name(CATALOG_FILENAME)
}

/// Generates the local model catalog consumed by the ChatGPT/Codex desktop
/// model picker. The desktop client can hide custom models when this pointer is
/// missing; it does not infer custom model lists from config.toml alone.
pub fn catalog_for(profile: &ProviderProfile) -> Value {
    let reasoning_enabled = profile.supports_reasoning;
    let default_reasoning = if reasoning_enabled {
        profile.reasoning_effort.as_str()
    } else {
        "none"
    };
    let modalities: &[&str] = if profile.supports_image_input {
        &["text", "image"]
    } else {
        &["text"]
    };
    let mut supported = Vec::new();
    supported.push(json!({"effort": "none", "description": "Disable reasoning"}));
    if reasoning_enabled && profile.reasoning_effort != "none" {
        supported.push(json!({
            "effort": profile.reasoning_effort,
            "description": format!("Reasoning effort: {}", profile.reasoning_effort)
        }));
    }
    let models: Vec<Value> = profile
        .models
        .iter()
        .enumerate()
        .map(|(index, model)| {
            let display_name = profile
                .display_names
                .get(&model.id)
                .map(|name| name.trim())
                .filter(|name| !name.is_empty())
                .unwrap_or(model.id.as_str());
            let mut entry = json!({
                "slug": model.id,
                "display_name": display_name,
                "description": format!("{} · via {}", display_name, profile.name),
                "default_reasoning_level": default_reasoning,
                "default_reasoning_summary": "none",
                "supported_reasoning_levels": supported,
                "shell_type": "shell_command",
                "visibility": "list",
                "supported_in_api": true,
                "priority": 1000 + index as i64,
                "base_instructions": "You are Codex, a coding agent. You and the user share the same workspace and collaborate to achieve the user's goals.",
                "supports_reasoning_summaries": reasoning_enabled,
                "support_verbosity": false,
                "truncation_policy": {"mode": "bytes", "limit": 10000},
                "supports_parallel_tool_calls": false,
                "input_modalities": modalities,
                "experimental_supported_tools": [],
                "service_tiers": [],
                "additional_speed_tiers": [],
                "availability_nux": null,
                "upgrade": null,
                "supports_image_detail_original": profile.supports_image_input,
                "supports_search_tool": false
            });
            // Context-window metadata is opt-in. When disabled, omit these
            // keys entirely so Codex uses its own defaults rather than a
            // manually forced long-context value.
            if profile.supports_long_context {
                if let Some(object) = entry.as_object_mut() {
                    object.insert("context_window".to_owned(), json!(profile.context_window));
                    object.insert(
                        "max_context_window".to_owned(),
                        json!(profile.context_window),
                    );
                    object.insert("effective_context_window_percent".to_owned(), json!(95));
                }
            }
            if let Some(max_output_tokens) = profile.max_output_tokens {
                if let Some(object) = entry.as_object_mut() {
                    object.insert("max_output_tokens".to_owned(), json!(max_output_tokens));
                }
            }
            entry
        })
        .collect();
    json!({ "models": models })
}

/// Mirrors CC Switch's official-account-material check closely enough for
/// choosing `requires_openai_auth`: bearer credentials still come from
/// `experimental_bearer_token`, while an existing official login remains
/// visible/refreshable to the desktop client. The file is read only; we never
/// modify or log auth.json.
fn official_login_material(config_path: &Path) -> bool {
    let Some(parent) = config_path.parent() else {
        return false;
    };
    let Ok(bytes) = fs::read(parent.join("auth.json")) else {
        return false;
    };
    let Ok(auth) = serde_json::from_slice::<Value>(&bytes) else {
        return false;
    };
    let Some(object) = auth.as_object() else {
        return false;
    };
    let present = |value: &Value| match value {
        Value::Null => false,
        Value::String(text) => !text.trim().is_empty(),
        Value::Array(items) => !items.is_empty(),
        Value::Object(map) => !map.is_empty(),
        _ => true,
    };
    if object
        .get("tokens")
        .and_then(Value::as_object)
        .is_some_and(|tokens| {
            ["id_token", "access_token", "refresh_token"]
                .iter()
                .any(|key| tokens.get(*key).is_some_and(present))
        })
    {
        return true;
    }
    ["personal_access_token", "agent_identity", "OPENAI_API_KEY"]
        .iter()
        .any(|key| object.get(*key).is_some_and(present))
}

fn provider_table(profile: &ProviderProfile, requires_openai_auth: bool) -> Table {
    let mut table = Table::new();
    table["name"] = value(profile.name.clone());
    table["base_url"] = value(profile.base_url.clone());
    table["wire_api"] = value(profile.api_format.wire_api());
    table["requires_openai_auth"] = value(requires_openai_auth);
    table["experimental_bearer_token"] = value(profile.api_key.clone());
    table
}

fn retryable_lock(error: &std::io::Error) -> bool {
    // ERROR_ACCESS_DENIED, ERROR_SHARING_VIOLATION, ERROR_LOCK_VIOLATION.
    matches!(error.raw_os_error(), Some(5 | 32 | 33))
}

fn restore_readonly(path: &Path, readonly: bool) {
    if let Ok(metadata) = fs::metadata(path) {
        let mut permissions = metadata.permissions();
        if permissions.readonly() != readonly {
            permissions.set_readonly(readonly);
            let _ = fs::set_permissions(path, permissions);
        }
    }
}

fn temporary_sibling(path: &Path, label: &str) -> PathBuf {
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "config.toml".to_owned());
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or(0);
    path.with_file_name(format!(
        ".{name}.chatgpt-zh-{label}-{}-{nanos}.tmp",
        std::process::id()
    ))
}

fn write_in_place(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

/// Replaces a user-owned configuration file without ever intentionally
/// truncating it before the replacement exists.
///
/// 1. Prefer a synced temporary sibling followed by an atomic same-directory
///    rename. This keeps the old file intact if writing the new bytes fails.
/// 2. A clear read-only attribute is temporarily lifted and restored after the
///    operation. Other ACL denials are reported instead of circumvented.
/// 3. Access/sharing/lock errors are retried briefly because CC Switch or a
///    security scanner can hold the config open during a watcher update.
/// 4. If the destination refuses replacement (some Windows filter drivers do
///    not share DELETE), fall back to an in-place write retry; callers still
///    keep an in-memory snapshot for rollback if the final verification fails.
#[allow(clippy::permissions_set_readonly_false)]
fn write_configuration(path: &Path, bytes: &[u8], label: &str) -> Result<()> {
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent)
        .with_context(|| format!("无法创建配置目录：{}", parent.display()))?;
    let readonly = fs::metadata(path)
        .map(|metadata| metadata.permissions().readonly())
        .unwrap_or(false);
    if readonly {
        let metadata = fs::metadata(path)?;
        let mut permissions = metadata.permissions();
        permissions.set_readonly(false);
        fs::set_permissions(path, permissions)
            .with_context(|| format!("无法取消只读属性：{}", path.display()))?;
    }
    let result = (|| -> Result<()> {
        let temporary = temporary_sibling(path, "write");
        let mut temporary_error: Option<std::io::Error> = None;
        let prepared = match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)
        {
            Ok(mut file) => match file.write_all(bytes).and_then(|()| file.sync_all()) {
                Ok(()) => true,
                Err(error) => {
                    temporary_error = Some(error);
                    false
                }
            },
            Err(error) => {
                temporary_error = Some(error);
                false
            }
        };
        let mut atomic_error: Option<std::io::Error> = None;
        if prepared {
            for attempt in 1..=6_u64 {
                match fs::rename(&temporary, path) {
                    Ok(()) => {
                        let _ = fs::remove_file(&temporary);
                        return Ok(());
                    }
                    Err(error) => {
                        let retry = retryable_lock(&error);
                        atomic_error = Some(error);
                        if !retry || attempt == 6 {
                            break;
                        }
                        std::thread::sleep(Duration::from_millis(55 * attempt));
                    }
                }
            }
        }
        let _ = fs::remove_file(&temporary);

        let mut direct_error: Option<std::io::Error> = None;
        for attempt in 1..=6_u64 {
            match write_in_place(path, bytes) {
                Ok(()) => {
                    // Verify what reached disk before declaring success.
                    match fs::read(path) {
                        Ok(written) if written == bytes => return Ok(()),
                        Ok(_) => {
                            direct_error = Some(std::io::Error::other("写入后校验内容不一致"));
                            break;
                        }
                        Err(error) => {
                            direct_error = Some(error);
                            break;
                        }
                    }
                }
                Err(error) => {
                    let retry = retryable_lock(&error);
                    direct_error = Some(error);
                    if !retry || attempt == 6 {
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(55 * attempt));
                }
            }
        }
        let mut reasons = Vec::new();
        if let Some(error) = temporary_error {
            reasons.push(format!("创建临时替换文件：{error}"));
        }
        if let Some(error) = atomic_error {
            reasons.push(format!("原子替换：{error}"));
        }
        if let Some(error) = direct_error {
            reasons.push(format!("回退写入：{error}"));
        }
        let low_integrity_hint = if crate::platform::windows::running_at_low_integrity() {
            "\n检测到当前进程运行在低完整性沙箱中（例如直接从受限目录启动），请关闭本工具，把 EXE 复制到普通目录（如 %LOCALAPPDATA%\\Programs\\ChatGPT汉化助手\\）后双击运行。"
        } else {
            ""
        };
        Err(anyhow!(
            "写入 {label} 失败（{}）：{}。\n已重试并保留原配置。请确认文件或其所在目录没有被安全软件、同步盘或 CC Switch 独占，且当前 Windows 账户有修改权限；只读属性会自动处理。{}",
            path.display(),
            if reasons.is_empty() {
                "未知写入错误".to_owned()
            } else {
                reasons.join("；")
            },
            low_integrity_hint
        ))
    })();
    restore_readonly(path, readonly);
    result
}

fn backup_original(path: &Path, original: &[u8], existed: bool) -> Result<()> {
    if !existed {
        if path.exists() {
            fs::remove_file(path)
                .with_context(|| format!("无法清理失败后新建的配置：{}", path.display()))?;
        }
        return Ok(());
    }
    write_configuration(path, original, "回滚 config.toml")
}

/// Writes the selected provider into Codex's config and activates it through
/// `model_provider`, `model`, and `model_catalog_json`. Other settings and
/// comments are preserved. A snapshot of the original file is saved on first
/// use so `restore_baseline` can undo only the managed keys.
pub fn activate_profile(
    data_root: &Path,
    store: &mut ProviderStore,
    provider_id: &str,
    config_path: &Path,
) -> Result<()> {
    let profile = store
        .profile(provider_id)
        .cloned()
        .ok_or_else(|| anyhow!("找不到要启用的供应商"))?;
    let mut validated = profile.clone();
    validated
        .normalize_and_validate()
        .map_err(|error| anyhow!(error))?;
    if validated.api_format != super::ApiFormat::Responses {
        anyhow::bail!(
            "接口格式 {} 目前仅支持保存与获取模型，不能直接启用。Codex 原生只接受 Responses；请编辑供应商选择 OpenAI Responses，或为该格式配置兼容转换层。",
            validated.api_format.label()
        );
    }

    let existed = config_path.exists();
    let original = if existed {
        fs::read(config_path).with_context(|| format!("无法读取 {}", config_path.display()))?
    } else {
        Vec::new()
    };
    let original_text =
        String::from_utf8(original.clone()).context("config.toml 不是 UTF-8 文本")?;
    let mut doc = if original_text.trim().is_empty() {
        DocumentMut::new()
    } else {
        original_text
            .parse::<DocumentMut>()
            .context("config.toml 不是有效的 TOML，已拒绝修改")?
    };
    if let Some(parent) = config_path.parent() {
        fs::create_dir_all(parent)?;
    }

    let catalog_file = catalog_path(config_path);
    // Persist the baseline before touching config.toml or the shared catalog so
    // a crash cannot lose the only copy of the pre-management settings.
    let mut baseline_changed = false;
    if store.baseline_config.is_none() {
        store.baseline_config = Some(original_text.clone());
        baseline_changed = true;
    }
    if !store.baseline_catalog_captured {
        // The catalog filename is shared with CC Switch. Preserve whatever was
        // there before the first takeover so restoring the config also brings
        // back a matching catalog instead of leaving a dangling pointer. Older
        // stores can already have baseline_config but no catalog flag yet.
        store.baseline_catalog = fs::read_to_string(&catalog_file).ok();
        store.baseline_catalog_captured = true;
        baseline_changed = true;
    }
    if baseline_changed {
        store::save(data_root, store).context("无法保存接入前配置快照")?;
    }

    let catalog_bytes = serde_json::to_vec_pretty(&catalog_for(&profile))?;
    write_configuration(&catalog_file, &catalog_bytes, "自定义模型目录")?;

    doc.remove("openai_base_url");
    doc.remove("experimental_bearer_token");
    doc["model_provider"] = value(ROUTE_ID);
    doc["model"] = value(validated.selected_model.clone());
    doc["model_reasoning_effort"] = value(if validated.supports_reasoning {
        validated.reasoning_effort.clone()
    } else {
        "none".to_owned()
    });
    doc["model_catalog_json"] = value(catalog_file.to_string_lossy().to_string());

    if !doc.contains_key("model_providers") {
        doc.insert("model_providers", Item::Table(Table::new()));
    }
    let providers = doc
        .get_mut("model_providers")
        .and_then(Item::as_table_mut)
        .ok_or_else(|| anyhow!("config.toml 中 model_providers 不是标准表，无法安全写入"))?;
    // Older versions of this tool wrote one table per profile id. Clean those
    // up; the single live route table is always `custom`, like CC Switch.
    for item in &store.providers {
        if item.id != ROUTE_ID {
            providers.remove(&item.id);
        }
    }
    let requires_openai_auth = official_login_material(config_path);
    providers.insert(
        ROUTE_ID,
        Item::Table(provider_table(&validated, requires_openai_auth)),
    );

    let new_text = doc.to_string();
    if let Err(error) = write_configuration(config_path, new_text.as_bytes(), "config.toml") {
        let rollback = backup_original(config_path, &original, existed);
        return match rollback {
            Ok(()) => Err(error),
            Err(rollback_error) => {
                Err(error.context(format!("此外，写入失败后的回滚也失败：{rollback_error:#}")))
            }
        };
    }
    let previous_active = store.active_id.replace(provider_id.to_owned());
    if let Err(error) = store::save(data_root, store) {
        let _ = backup_original(config_path, &original, existed);
        store.active_id = previous_active;
        return Err(error).context("保存当前供应商状态失败");
    }
    Ok(())
}

/// Restores only keys managed by this module from the pre-management snapshot.
/// Comments or settings added by other tools while our provider was active are
/// otherwise left in place.
pub fn restore_baseline(
    data_root: &Path,
    store: &mut ProviderStore,
    config_path: &Path,
) -> Result<()> {
    let baseline_text = store
        .baseline_config
        .clone()
        .ok_or_else(|| anyhow!("没有可恢复的接入前配置快照"))?;
    let baseline = if baseline_text.trim().is_empty() {
        DocumentMut::new()
    } else {
        baseline_text
            .parse::<DocumentMut>()
            .context("接入前配置快照无法解析，已拒绝覆盖")?
    };
    let current_existed = config_path.exists();
    let current_bytes = fs::read(config_path).unwrap_or_default();
    let current_text = String::from_utf8(current_bytes.clone()).unwrap_or_default();
    let mut current = if current_text.trim().is_empty() {
        DocumentMut::new()
    } else {
        current_text
            .parse::<DocumentMut>()
            .context("当前 config.toml 无法解析，已拒绝覆盖")?
    };
    for key in MANAGED_TOP_LEVEL {
        if let Some(item) = baseline.get(key) {
            current[key] = item.clone();
        } else {
            current.remove(key);
        }
    }
    let baseline_had_providers = baseline.get("model_providers").is_some();
    let baseline_custom = baseline
        .get("model_providers")
        .and_then(Item::as_table_like)
        .and_then(|table| table.get(ROUTE_ID))
        .cloned();
    if baseline_custom.is_some() && current.get("model_providers").is_none() {
        current["model_providers"] = Item::Table(Table::new());
    }
    if let Some(table) = current
        .get_mut("model_providers")
        .and_then(Item::as_table_mut)
    {
        for profile in &store.providers {
            if profile.id != ROUTE_ID {
                table.remove(&profile.id);
            }
        }
        match baseline_custom {
            Some(item) => {
                table.insert(ROUTE_ID, item);
            }
            None => {
                table.remove(ROUTE_ID);
            }
        }
        if table.is_empty() && !baseline_had_providers {
            current.remove("model_providers");
        }
    }
    let new_text = current.to_string();
    if let Err(error) = write_configuration(config_path, new_text.as_bytes(), "config.toml") {
        let _ = backup_original(config_path, &current_bytes, current_existed);
        return Err(error).context("恢复 config.toml 失败");
    }
    if store.baseline_catalog_captured {
        let catalog_file = catalog_path(config_path);
        match &store.baseline_catalog {
            Some(catalog) => {
                if let Err(error) =
                    write_configuration(&catalog_file, catalog.as_bytes(), "自定义模型目录")
                {
                    let _ = backup_original(config_path, &current_bytes, current_existed);
                    return Err(error).context("恢复模型目录失败");
                }
            }
            None => {
                if catalog_file.exists() {
                    let _ = fs::remove_file(&catalog_file);
                }
            }
        }
    }
    store.active_id = None;
    store.baseline_config = None;
    store.baseline_catalog = None;
    store.baseline_catalog_captured = false;
    if let Err(error) = store::save(data_root, store) {
        let _ = backup_original(config_path, &current_bytes, current_existed);
        return Err(error).context("保存恢复状态失败");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::providers::tests::sample_profile;

    fn directory(label: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "chatgpt-zh-provider-{label}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn activates_switches_catalog_and_restores_original_config() {
        let root = directory("activate");
        let config = root.join("config.toml");
        let baseline = "# user comment\nmodel = \"gpt-official\"\nmodel_provider = \"openai\"\n\n[desktop]\nlocaleOverride = \"zh-CN\"\n\n[model_providers.custom]\nname = \"CC Switch external\"\nbase_url = \"https://external.example/v1\"\n";
        fs::write(&config, baseline).unwrap();
        let mut first = sample_profile("cz_first");
        first.api_key = "sk-first-hidden".to_owned();
        let mut second = sample_profile("cz_second");
        second.name = "第二家".to_owned();
        second.models[0].id = "model-two".to_owned();
        second.selected_model = "model-two".to_owned();
        second.api_key = "sk-second-hidden".to_owned();
        let mut store = ProviderStore::default();
        store.providers.push(first);
        store.providers.push(second);

        activate_profile(&root, &mut store, "cz_first", &config).unwrap();
        let text = fs::read_to_string(&config).unwrap();
        assert!(text.contains("# user comment"));
        assert!(text.contains("localeOverride = \"zh-CN\""));
        assert!(text.contains("model_provider = \"custom\""));
        assert!(text.contains("experimental_bearer_token = \"sk-first-hidden\""));
        assert!(text.contains("model_catalog_json"));
        assert!(text.contains("cc-switch-model-catalog.json"));
        assert!(!text.contains("cz_first"));
        let catalog: Value =
            serde_json::from_slice(&fs::read(catalog_path(&config)).unwrap()).unwrap();
        assert_eq!(catalog["models"][0]["slug"], "demo-model");
        assert_eq!(catalog["models"][0]["visibility"], "list");
        assert_eq!(store.baseline_config.as_deref(), Some(baseline));

        activate_profile(&root, &mut store, "cz_second", &config).unwrap();
        let second_text = fs::read_to_string(&config).unwrap();
        assert!(second_text.contains("model_provider = \"custom\""));
        assert!(second_text.contains("model = \"model-two\""));
        assert!(second_text.contains("name = \"第二家\""));
        assert!(!second_text.contains("cz_first"));
        assert!(!second_text.contains("cz_second"));
        assert!(!second_text.contains("sk-first-hidden"));
        assert!(!second_text.contains("external.example"));
        assert!(second_text.contains("sk-second-hidden"));
        assert_eq!(store.baseline_config.as_deref(), Some(baseline));

        // Preserve an unrelated setting written while our provider was active.
        let edited = format!(
            "model_verbosity = \"high\"\n{second_text}\n[mcp_servers.keep]\ncommand = \"echo\"\n"
        );
        fs::write(&config, edited).unwrap();
        restore_baseline(&root, &mut store, &config).unwrap();
        let restored = fs::read_to_string(&config).unwrap();
        assert!(restored.contains("model = \"gpt-official\""));
        assert!(restored.contains("model_provider = \"openai\""));
        assert!(restored.contains("# user comment"));
        assert!(restored.contains("localeOverride = \"zh-CN\""));
        assert!(restored.contains("external.example"));
        assert!(restored.contains("[mcp_servers.keep]"));
        assert!(restored.contains("model_verbosity = \"high\""));
        assert!(!restored.contains("cz_first"));
        assert!(!restored.contains("cz_second"));
        assert!(!restored.contains("sk-first-hidden"));
        assert!(!restored.contains("experimental_bearer_token"));
        assert!(!restored.contains("model_catalog_json"));
        assert!(restored.contains("CC Switch external"));
        assert!(!restored.contains("sk-second-hidden"));
        assert_eq!(store.active_id, None);
        assert_eq!(store.baseline_config, None);
        assert_eq!(store.baseline_catalog, None);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn rejects_invalid_original_toml_without_destroying_it() {
        let root = directory("bad-toml");
        let config = root.join("config.toml");
        fs::write(&config, "this is not = [valid toml").unwrap();
        let mut store = ProviderStore::default();
        store.providers.push(sample_profile("cz_demo"));
        assert!(activate_profile(&root, &mut store, "cz_demo", &config).is_err());
        assert_eq!(
            fs::read_to_string(&config).unwrap(),
            "this is not = [valid toml"
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn requires_openai_auth_tracks_official_login_without_touching_auth_json() {
        let root = directory("auth-flag");
        let config = root.join("config.toml");
        let auth = root.join("auth.json");
        let auth_bytes = br#"{"tokens":{"access_token":"fixture-access","refresh_token":"fixture-refresh","id_token":"fixture-id"}}"#;
        fs::write(&auth, auth_bytes).unwrap();
        let mut store = ProviderStore::default();
        store.providers.push(sample_profile("cz_demo"));
        activate_profile(&root, &mut store, "cz_demo", &config).unwrap();
        let text = fs::read_to_string(&config).unwrap();
        assert!(text.contains("requires_openai_auth = true"));
        assert!(text.contains("experimental_bearer_token = \"sk-unit-test-secret-never-log\""));
        assert!(text.contains("[model_providers.custom]"));
        assert_eq!(
            fs::read(&auth).unwrap(),
            auth_bytes,
            "auth.json must never be modified"
        );

        let root2 = directory("auth-flag-absent");
        let config2 = root2.join("config.toml");
        let mut store2 = ProviderStore::default();
        store2.providers.push(sample_profile("cz_demo"));
        activate_profile(&root2, &mut store2, "cz_demo", &config2).unwrap();
        assert!(fs::read_to_string(&config2)
            .unwrap()
            .contains("requires_openai_auth = false"));
        let _ = fs::remove_dir_all(root);
        let _ = fs::remove_dir_all(root2);
    }

    #[test]
    fn writes_cc_switch_route_shape_and_restores_previous_catalog() {
        let root = directory("cc-switch-shape");
        let config = root.join("config.toml");
        let catalog = catalog_path(&config);
        let legacy_catalog = r#"{"models":[{"slug":"previous-vendor-model"}]}"#;
        fs::write(&catalog, legacy_catalog).unwrap();
        fs::write(
            &config,
            "model = \"old\"\nmodel_provider = \"custom\"\n\n[model_providers.custom]\nname = \"Old\"\nbase_url = \"https://old.example/v1\"\nwire_api = \"responses\"\n\n[model_providers.cz_legacy]\nname = \"Legacy\"\nbase_url = \"https://legacy.example/v1\"\n",
        )
        .unwrap();
        let mut store = ProviderStore::default();
        store.providers.push(sample_profile("cz_legacy"));
        let mut profile = sample_profile("cz_route");
        profile.name = "Route".to_owned();
        profile.base_url = "https://route.example/v1".to_owned();
        profile.api_key = "sk-route-secret".to_owned();
        store.providers.push(profile);

        activate_profile(&root, &mut store, "cz_route", &config).unwrap();
        let doc: DocumentMut = fs::read_to_string(&config).unwrap().parse().unwrap();
        assert_eq!(doc["model_provider"].as_str(), Some("custom"));
        assert_eq!(doc["model"].as_str(), Some("demo-model"));
        assert_eq!(doc["model_reasoning_effort"].as_str(), Some("high"));
        assert_eq!(
            doc["model_catalog_json"].as_str(),
            Some(catalog.to_string_lossy().as_ref())
        );
        assert!(doc.get("openai_base_url").is_none());
        assert!(doc.get("experimental_bearer_token").is_none());
        let tables = doc["model_providers"].as_table().unwrap();
        assert!(tables.get("cz_legacy").is_none());
        assert!(tables.get("cz_route").is_none());
        let route = tables.get("custom").unwrap().as_table().unwrap();
        assert_eq!(route["name"].as_str(), Some("Route"));
        assert_eq!(route["base_url"].as_str(), Some("https://route.example/v1"));
        assert_eq!(route["wire_api"].as_str(), Some("responses"));
        assert_eq!(route["requires_openai_auth"].as_bool(), Some(false));
        assert_eq!(
            route["experimental_bearer_token"].as_str(),
            Some("sk-route-secret")
        );
        let generated: Value = serde_json::from_slice(&fs::read(&catalog).unwrap()).unwrap();
        assert_eq!(generated["models"][0]["slug"], "demo-model");
        assert_eq!(
            store.baseline_catalog.as_deref(),
            Some(legacy_catalog),
            "the previous shared catalog must be snapshotted before overwrite"
        );
        assert!(store.baseline_catalog_captured);

        restore_baseline(&root, &mut store, &config).unwrap();
        assert_eq!(fs::read_to_string(&catalog).unwrap(), legacy_catalog);
        assert!(!store.baseline_catalog_captured);
        let restored: DocumentMut = fs::read_to_string(&config).unwrap().parse().unwrap();
        assert_eq!(restored["model_provider"].as_str(), Some("custom"));
        assert_eq!(
            restored["model_providers"]["custom"]["base_url"].as_str(),
            Some("https://old.example/v1")
        );
        assert!(!fs::read_to_string(&config)
            .unwrap()
            .contains("sk-route-secret"));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn legacy_store_with_baseline_config_still_captures_shared_catalog() {
        let root = directory("legacy-store-catalog");
        let config = root.join("config.toml");
        let catalog = catalog_path(&config);
        let legacy_catalog = r#"{"models":[{"slug":"cc-switch-model"}]}"#;
        fs::write(&catalog, legacy_catalog).unwrap();
        let baseline = "model = \"gpt-official\"\nmodel_provider = \"openai\"\n";
        fs::write(&config, baseline).unwrap();

        // Shape of a v0.2.3 providers.json: baseline_config is set, the new
        // catalog snapshot was never captured.
        let mut store = ProviderStore {
            baseline_config: Some(baseline.to_owned()),
            providers: vec![sample_profile("cz_legacy_store")],
            ..ProviderStore::default()
        };

        activate_profile(&root, &mut store, "cz_legacy_store", &config).unwrap();
        assert_eq!(store.baseline_catalog.as_deref(), Some(legacy_catalog));
        assert!(store.baseline_catalog_captured);
        let generated: Value = serde_json::from_slice(&fs::read(&catalog).unwrap()).unwrap();
        assert_eq!(generated["models"][0]["slug"], "demo-model");

        restore_baseline(&root, &mut store, &config).unwrap();
        assert_eq!(fs::read_to_string(&catalog).unwrap(), legacy_catalog);
        let restored = fs::read_to_string(&config).unwrap();
        assert!(restored.contains("model_provider = \"openai\""));
        assert!(restored.contains("model = \"gpt-official\""));
        assert!(!restored.contains("sk-unit-test"));
        assert!(!store.baseline_catalog_captured);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    #[ignore = "requires a copied official codex.exe at ../.research/codex-cli.exe or CHATGPT_ZH_CODEX_CLI"]
    fn official_codex_cli_reads_generated_config_and_model_catalog() {
        let cli = std::env::var_os("CHATGPT_ZH_CODEX_CLI")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::path::PathBuf::from("../.research/codex-cli.exe"));
        if !cli.is_file() {
            eprintln!("official codex CLI fixture is not available; skipping");
            return;
        }
        let root = directory("official-cli-catalog");
        let home = root.join("codex-home");
        fs::create_dir_all(&home).unwrap();
        let config = home.join("config.toml");
        let mut profile = sample_profile("cz_cli_probe");
        profile.models[0].id = "helper-probe-model".to_owned();
        profile.selected_model = "helper-probe-model".to_owned();
        let mut store = ProviderStore::default();
        store.providers.push(profile);
        activate_profile(&root, &mut store, "cz_cli_probe", &config).unwrap();
        let output = std::process::Command::new(&cli)
            .env("CODEX_HOME", &home)
            .current_dir(&home)
            .args(["debug", "models"])
            .output()
            .expect("official codex CLI should launch");
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            output.status.success(),
            "official CLI rejected generated config: status={} stderr={}",
            output.status,
            stderr.chars().take(500).collect::<String>()
        );
        assert!(
            stdout.contains("helper-probe-model"),
            "generated model was absent from official CLI catalog; stdout prefix={}",
            stdout.chars().take(400).collect::<String>()
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    #[ignore = "runs a copied official codex.exe against a local mock Responses server"]
    fn official_codex_cli_sends_bearer_to_generated_provider() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::process::Stdio;
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::{mpsc, Arc};
        use std::time::{Duration, Instant};

        let cli = std::env::var_os("CHATGPT_ZH_CODEX_CLI")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::path::PathBuf::from("../.research/codex-cli.exe"));
        if !cli.is_file() {
            eprintln!("official codex CLI fixture is not available; skipping");
            return;
        }
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        listener.set_nonblocking(true).unwrap();
        let stop = Arc::new(AtomicBool::new(false));
        let thread_stop = stop.clone();
        let (request_tx, request_rx) = mpsc::channel::<(String, String)>();
        let server = std::thread::spawn(move || {
            while !thread_stop.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
                        let mut request = Vec::new();
                        let mut buffer = [0_u8; 4096];
                        loop {
                            match stream.read(&mut buffer) {
                                Ok(0) | Err(_) => break,
                                Ok(read) => {
                                    request.extend_from_slice(&buffer[..read]);
                                    if let Some(header_end) =
                                        request.windows(4).position(|w| w == b"\r\n\r\n")
                                    {
                                        let headers =
                                            String::from_utf8_lossy(&request[..header_end])
                                                .to_string();
                                        let length = headers
                                            .lines()
                                            .find_map(|line| {
                                                let (name, value) = line.split_once(':')?;
                                                name.eq_ignore_ascii_case("content-length")
                                                    .then(|| value.trim().parse::<usize>().ok())
                                                    .flatten()
                                            })
                                            .unwrap_or(0);
                                        while request.len() < header_end + 4 + length {
                                            match stream.read(&mut buffer) {
                                                Ok(0) | Err(_) => break,
                                                Ok(read) => {
                                                    request.extend_from_slice(&buffer[..read])
                                                }
                                            }
                                        }
                                        let body =
                                            String::from_utf8_lossy(&request[header_end + 4..])
                                                .to_string();
                                        let _ = request_tx.send((headers.clone(), body));
                                        let events = [
                                            r#"event: response.created
data: {"type":"response.created","response":{"id":"resp_local","object":"response","status":"in_progress","model":"helper-probe-model","output":[]}}

"#,
                                            r#"event: response.output_item.done
data: {"type":"response.output_item.done","output_index":0,"item":{"id":"msg_local","type":"message","status":"completed","role":"assistant","content":[{"type":"output_text","text":"OK","annotations":[]}]}}

"#,
                                            r#"event: response.completed
data: {"type":"response.completed","response":{"id":"resp_local","object":"response","status":"completed","model":"helper-probe-model","output":[{"id":"msg_local","type":"message","status":"completed","role":"assistant","content":[{"type":"output_text","text":"OK","annotations":[]}]}],"usage":{"input_tokens":12,"input_tokens_details":{"cached_tokens":0},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":0},"total_tokens":13}}}

"#,
                                        ];
                                        let payload = events.concat();
                                        let response = format!(
                                            "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                                            payload.len(),
                                            payload
                                        );
                                        let _ = stream.write_all(response.as_bytes());
                                        let _ = stream.flush();
                                        break;
                                    }
                                }
                            }
                        }
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(15));
                    }
                    Err(_) => break,
                }
            }
        });

        let root = directory("official-cli-live");
        let home = root.join("codex-home");
        let work = root.join("work");
        fs::create_dir_all(&home).unwrap();
        fs::create_dir_all(&work).unwrap();
        let config = home.join("config.toml");
        let mut profile = sample_profile("cz_cli_live");
        profile.name = "Local mock provider".to_owned();
        profile.base_url = format!("http://127.0.0.1:{port}/v1");
        profile.api_key = "sk-local-cli-probe".to_owned();
        profile.models[0].id = "helper-probe-model".to_owned();
        profile.selected_model = "helper-probe-model".to_owned();
        let mut store = ProviderStore::default();
        store.providers.push(profile);
        activate_profile(&root, &mut store, "cz_cli_live", &config).unwrap();

        let mut child = std::process::Command::new(&cli)
            .env("CODEX_HOME", &home)
            .env("NO_PROXY", "127.0.0.1,localhost")
            .env_remove("HTTP_PROXY")
            .env_remove("HTTPS_PROXY")
            .current_dir(&work)
            .args([
                "exec",
                "--skip-git-repo-check",
                "--sandbox",
                "read-only",
                "--color",
                "never",
                "-m",
                "helper-probe-model",
                "Reply with exactly OK.",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("official codex CLI should launch");
        let deadline = Instant::now() + Duration::from_secs(20);
        let status = loop {
            match child.try_wait().unwrap() {
                Some(status) => break Some(status),
                None if Instant::now() >= deadline => {
                    let _ = child.kill();
                    break None;
                }
                None => std::thread::sleep(Duration::from_millis(80)),
            }
        };
        let output = child.wait_with_output().unwrap();
        stop.store(true, Ordering::Relaxed);
        let _ = server.join();
        let (headers, body) = request_rx
            .recv_timeout(Duration::from_secs(2))
            .expect("official Codex CLI should send a request to the generated provider");
        let lower_headers = headers.to_ascii_lowercase();
        assert!(
            lower_headers.starts_with("post /v1/responses "),
            "unexpected request line: {}",
            headers.lines().next().unwrap_or("")
        );
        assert!(
            lower_headers.contains("authorization: bearer sk-local-cli-probe"),
            "generated provider credential was not used by official CLI"
        );
        assert!(
            body.contains("helper-probe-model"),
            "configured model missing from request body"
        );
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            status.is_some_and(|status| status.success()),
            "official CLI did not complete mock response; status={status:?}\nstdout={}\nstderr={}",
            stdout.chars().take(900).collect::<String>(),
            stderr.chars().take(1600).collect::<String>()
        );
        // The same real CLI run also produces a real rollout file. Verify that
        // our local usage reader consumes the current official event format.
        let usage = crate::usage::collect_usage(&home.join("sessions"));
        let totals = usage.totals(None);
        assert!(
            usage.files_scanned >= 1
                && totals.requests >= 1
                && totals.input_tokens > 0
                && totals.output_tokens > 0,
            "official rollout usage was not parsed: files={} rows={} totals={totals:?}",
            usage.files_scanned,
            usage.rows.len()
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    #[ignore = "reads a temporary copy of the machine's real Codex config without modifying it"]
    fn real_cc_switch_config_survives_managed_roundtrip() {
        let Some(real_home) = std::env::var_os("USERPROFILE").map(std::path::PathBuf::from) else {
            return;
        };
        let real_config = real_home.join(".codex").join("config.toml");
        let Ok(original_text) = fs::read_to_string(&real_config) else {
            eprintln!("no real Codex config; skipping");
            return;
        };
        let original: DocumentMut = original_text.parse().unwrap();
        let Some(original_provider) = original.get("model_provider").and_then(Item::as_str) else {
            eprintln!("real config has no external provider; skipping");
            return;
        };
        if original_provider.starts_with("cz_") {
            eprintln!("real config is already managed by this tool; skipping");
            return;
        }
        let root = directory("real-config-roundtrip");
        let home = root.join("codex-home");
        fs::create_dir_all(&home).unwrap();
        let config = home.join("config.toml");
        fs::write(&config, &original_text).unwrap();
        let mut profile = sample_profile("cz_roundtrip_probe");
        profile.api_key = "sk-roundtrip-probe-never-real".to_owned();
        let mut store = ProviderStore::default();
        store.providers.push(profile);
        activate_profile(&root, &mut store, "cz_roundtrip_probe", &config).unwrap();
        let activated: DocumentMut = fs::read_to_string(&config).unwrap().parse().unwrap();
        assert_eq!(activated["model_provider"].as_str(), Some("custom"));
        assert_eq!(activated["model"].as_str(), Some("demo-model"));
        assert!(activated
            .get("model_catalog_json")
            .and_then(Item::as_str)
            .is_some());
        // The `custom` table is the single route slot, exactly like CC Switch:
        // activating overwrites it, and every other provider table survives.
        let activated_custom = activated["model_providers"]["custom"].as_table().unwrap();
        assert_eq!(
            activated_custom["base_url"].as_str(),
            Some("https://api.example.com/v1")
        );
        assert_eq!(
            activated_custom
                .get("experimental_bearer_token")
                .and_then(Item::as_str),
            Some("sk-roundtrip-probe-never-real")
        );
        assert!(!activated
            .get("model_providers")
            .unwrap()
            .as_table()
            .unwrap()
            .iter()
            .any(|(id, _)| id.starts_with("cz_")));
        for (id, original_table) in original["model_providers"].as_table().unwrap().iter() {
            if id == "custom" {
                continue;
            }
            assert_eq!(
                original_table.as_table().unwrap()["base_url"].as_str(),
                activated["model_providers"][id]["base_url"].as_str(),
                "unrelated provider table {id} must be preserved"
            );
        }
        if let Some(locale) = original
            .get("desktop")
            .and_then(|item| item.get("localeOverride"))
            .and_then(Item::as_str)
        {
            assert_eq!(
                activated
                    .get("desktop")
                    .and_then(|item| item.get("localeOverride"))
                    .and_then(Item::as_str),
                Some(locale)
            );
        }
        restore_baseline(&root, &mut store, &config).unwrap();
        let restored_text = fs::read_to_string(&config).unwrap();
        let restored: DocumentMut = restored_text.parse().unwrap();
        assert_eq!(restored["model_provider"].as_str(), Some(original_provider));
        assert_eq!(
            restored["model"].as_str(),
            original.get("model").and_then(Item::as_str)
        );
        assert_eq!(
            restored.get("model_catalog_json").and_then(Item::as_str),
            original.get("model_catalog_json").and_then(Item::as_str)
        );
        assert!(!restored_text.contains("sk-roundtrip-probe-never-real"));
        let original_custom = original["model_providers"]["custom"].as_table().unwrap();
        let restored_custom = restored["model_providers"]["custom"].as_table().unwrap();
        assert_eq!(
            original_custom["base_url"].as_str(),
            restored_custom["base_url"].as_str(),
            "the previous CC Switch route table (including its bearer) must be restored"
        );
        assert_eq!(
            original_custom
                .get("experimental_bearer_token")
                .and_then(Item::as_str),
            restored_custom
                .get("experimental_bearer_token")
                .and_then(Item::as_str)
        );
        let original_tables: Vec<String> = original["model_providers"]
            .as_table()
            .unwrap()
            .iter()
            .map(|(name, _)| name.to_owned())
            .collect();
        let restored_tables: Vec<String> = restored["model_providers"]
            .as_table()
            .unwrap()
            .iter()
            .map(|(name, _)| name.to_owned())
            .collect();
        assert_eq!(
            original_tables, restored_tables,
            "all non-managed provider tables must be restored byte-semantically"
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn catalog_honors_capability_switches_and_never_emits_prices() {
        let mut profile = sample_profile("cz_capabilities");
        profile.context_window = 196_608;
        profile.supports_long_context = false;
        profile.supports_reasoning = false;
        profile.supports_image_input = false;
        profile.reasoning_effort = "high".to_owned();
        let catalog = catalog_for(&profile);
        let model = &catalog["models"][0];
        assert!(model.get("context_window").is_none());
        assert!(model.get("max_context_window").is_none());
        assert!(model.get("effective_context_window_percent").is_none());
        assert_eq!(model["default_reasoning_level"], "none");
        assert_eq!(
            model["supported_reasoning_levels"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert_eq!(model["supported_reasoning_levels"][0]["effort"], "none");
        assert_eq!(model["supports_reasoning_summaries"], false);
        assert_eq!(model["input_modalities"], json!(["text"]));
        assert_eq!(model["supports_image_detail_original"], false);
        assert!(!catalog.to_string().contains("price"));

        profile.supports_long_context = true;
        profile.supports_reasoning = true;
        profile.supports_image_input = true;
        let catalog = catalog_for(&profile);
        let model = &catalog["models"][0];
        assert_eq!(model["context_window"], 196_608);
        assert_eq!(model["max_context_window"], 196_608);
        assert_eq!(model["effective_context_window_percent"], 95);
        assert_eq!(model["default_reasoning_level"], "high");
        assert!(model["supported_reasoning_levels"]
            .to_string()
            .contains("high"));
        assert_eq!(model["supports_reasoning_summaries"], true);
        assert_eq!(model["input_modalities"], json!(["text", "image"]));
        assert_eq!(model["supports_image_detail_original"], true);
        assert!(!catalog.to_string().contains("price"));
    }

    #[test]
    fn catalog_uses_custom_display_names_and_optional_max_output_tokens() {
        let mut profile = sample_profile("cz_names");
        profile.max_output_tokens = Some(32_000);
        profile
            .display_names
            .insert("demo-model".to_owned(), "  DeepSeek Chat  ".to_owned());
        let catalog = catalog_for(&profile);
        let model = &catalog["models"][0];
        assert_eq!(model["slug"], "demo-model");
        assert_eq!(model["display_name"], "DeepSeek Chat");
        assert!(model["description"]
            .as_str()
            .unwrap()
            .contains("DeepSeek Chat"));
        assert_eq!(model["max_output_tokens"], 32_000);

        profile.max_output_tokens = None;
        profile.display_names.clear();
        let catalog = catalog_for(&profile);
        let model = &catalog["models"][0];
        assert!(model.get("max_output_tokens").is_none());
        assert_eq!(model["display_name"], "demo-model");

        // Validation trims names, drops names for unselected models, and
        // rejects over-long or control-character names.
        profile
            .display_names
            .insert("stale-model".to_owned(), "Old".to_owned());
        profile
            .display_names
            .insert("demo-model".to_owned(), "  New Name  ".to_owned());
        profile.normalize_and_validate().unwrap();
        assert_eq!(profile.display_names.len(), 1);
        assert_eq!(profile.display_names["demo-model"], "New Name");
        profile
            .display_names
            .insert("demo-model".to_owned(), "bad\nname".to_owned());
        assert!(profile.normalize_and_validate().is_err());
    }

    #[test]
    fn readonly_config_is_replaced_and_original_attribute_is_restored() {
        let root = directory("readonly-config");
        let config = root.join("config.toml");
        fs::write(&config, "model = \"original\"\n# keep me\n").unwrap();
        let mut permissions = fs::metadata(&config).unwrap().permissions();
        permissions.set_readonly(true);
        fs::set_permissions(&config, permissions).unwrap();
        let mut store = ProviderStore::default();
        store.providers.push(sample_profile("cz_ro"));
        activate_profile(&root, &mut store, "cz_ro", &config).unwrap();
        let written = fs::read_to_string(&config).unwrap();
        assert!(written.contains("model_provider = \"custom\""));
        assert!(written.contains("# keep me"));
        assert!(!written.contains("cz_ro"));
        assert!(fs::metadata(&config).unwrap().permissions().readonly());
        let leftovers: Vec<_> = fs::read_dir(&root)
            .unwrap()
            .flatten()
            .filter(|entry| entry.file_name().to_string_lossy().contains("chatgpt-zh"))
            .collect();
        assert!(
            leftovers.is_empty(),
            "temporary secret-bearing files must be removed"
        );
        restore_baseline(&root, &mut store, &config).unwrap();
        let restored = fs::read_to_string(&config).unwrap();
        assert!(restored.contains("model = \"original\""));
        assert!(!restored.contains("cz_ro"));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn chat_completions_can_be_saved_but_is_not_written_as_a_working_native_provider() {
        let root = directory("chat-format");
        let config = root.join("config.toml");
        fs::write(&config, "model = \"untouched\"\n").unwrap();
        let mut profile = sample_profile("cz_chat");
        profile.api_format = crate::providers::ApiFormat::ChatCompletions;
        let mut store = ProviderStore::default();
        store.providers.push(profile);
        let error = activate_profile(&root, &mut store, "cz_chat", &config).unwrap_err();
        assert!(
            error.to_string().contains("需要兼容转换层")
                || error.to_string().contains("仅支持保存与获取模型")
        );
        assert_eq!(
            fs::read_to_string(&config).unwrap(),
            "model = \"untouched\"\n"
        );
        assert!(store.active_id.is_none());
        let _ = fs::remove_dir_all(root);
    }

    #[cfg(windows)]
    #[test]
    fn transient_exclusive_reader_is_retried_until_atomic_replacement_succeeds() {
        use std::io::{BufRead, BufReader};
        use std::process::{Command, Stdio};
        use std::time::Instant;

        let root = directory("locked-config");
        let config = root.join("config.toml");
        fs::write(&config, "model = \"before-lock\"\n").unwrap();
        let escaped = config.to_string_lossy().replace('\'', "''");
        let script = format!(
            "$ErrorActionPreference='Stop'; $fs=[IO.File]::Open('{}','Open','ReadWrite','Read'); [Console]::Out.WriteLine('locked'); [Console]::Out.Flush(); Start-Sleep -Milliseconds 360; $fs.Close()",
            escaped
        );
        let mut locker = Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-Command", &script])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("PowerShell should start for exclusive-reader test");
        let stdout = locker.stdout.take().unwrap();
        let mut reader = BufReader::new(stdout);
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        assert_eq!(line.trim(), "locked");
        let mut store = ProviderStore::default();
        store.providers.push(sample_profile("cz_locked"));
        let started = Instant::now();
        activate_profile(&root, &mut store, "cz_locked", &config)
            .expect("transient exclusive reader should be retried");
        assert!(started.elapsed() >= Duration::from_millis(150));
        let _ = locker.wait();
        let text = fs::read_to_string(&config).unwrap();
        assert!(text.contains("model_provider = \"custom\""));
        assert!(!text.contains("cz_locked"));
        assert!(!text.contains("before-lock"));
        let _ = fs::remove_dir_all(root);
    }
}

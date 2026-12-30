use anyhow::{Context, Result};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use super::{ProviderProfile, ProviderStore, PROVIDER_SCHEMA_VERSION};

pub fn providers_path(data_root: &Path) -> PathBuf {
    data_root.join("providers.json")
}

/// Loads user-managed provider profiles. The file contains API keys in plain
/// text under the user's profile; it is never included in logs or diagnostics.
pub fn load(data_root: &Path) -> ProviderStore {
    let path = providers_path(data_root);
    let Ok(bytes) = fs::read(path) else {
        return ProviderStore::default();
    };
    let mut store: ProviderStore = serde_json::from_slice(&bytes).unwrap_or_default();
    if store.schema_version < PROVIDER_SCHEMA_VERSION {
        store.schema_version = PROVIDER_SCHEMA_VERSION;
    }
    store
}

pub fn save(data_root: &Path, store: &ProviderStore) -> Result<()> {
    fs::create_dir_all(data_root).context("无法创建供应商数据目录")?;
    let path = providers_path(data_root);
    let tmp = data_root.join("providers.json.tmp");
    fs::write(&tmp, serde_json::to_vec_pretty(store)?).context("无法写入供应商配置")?;
    fs::rename(&tmp, &path).context("无法提交供应商配置")?;
    Ok(())
}

pub fn generate_id(store: &ProviderStore, name: &str) -> String {
    let mut slug = String::new();
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
        } else if !slug.ends_with('_') {
            slug.push('_');
        }
        if slug.len() >= 18 {
            break;
        }
    }
    let slug = slug.trim_matches('_');
    let stem = if slug.is_empty() { "provider" } else { slug };
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_nanos() as u64)
        .unwrap_or(0);
    let mut attempt = 0_u64;
    loop {
        let token = nanos.wrapping_add(attempt).rotate_left(13) & 0xffff_ffff;
        let candidate = format!("cz_{stem}_{token:08x}");
        if !store
            .providers
            .iter()
            .any(|profile| profile.id == candidate)
        {
            return candidate;
        }
        attempt = attempt.wrapping_add(1);
    }
}

pub fn upsert(store: &mut ProviderStore, profile: ProviderProfile) {
    if let Some(existing) = store.profile_mut(&profile.id) {
        *existing = profile;
    } else {
        store.providers.push(profile);
    }
}

pub fn remove(store: &mut ProviderStore, id: &str) -> Result<()> {
    if store.active_id.as_deref() == Some(id) {
        anyhow::bail!("使用中的供应商不能直接删除，请先恢复接入前配置");
    }
    store.providers.retain(|profile| profile.id != id);
    Ok(())
}

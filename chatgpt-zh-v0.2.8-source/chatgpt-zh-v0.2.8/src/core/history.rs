use anyhow::{Context, Result};
use std::path::Path;

use crate::model::{InstallRecord, PersistedState};

pub fn load(data_root: &Path) -> PersistedState {
    let path = data_root.join("state.json");
    match std::fs::read(&path) {
        Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_default(),
        Err(_) => PersistedState::default(),
    }
}

pub fn save(data_root: &Path, state: &PersistedState) -> Result<()> {
    std::fs::create_dir_all(data_root).context("无法创建应用数据目录")?;
    let path = data_root.join("state.json");
    let tmp = data_root.join("state.json.tmp");
    let bytes = serde_json::to_vec_pretty(state)?;
    std::fs::write(&tmp, bytes).context("无法写入状态文件")?;
    std::fs::rename(&tmp, &path).context("无法提交状态文件")?;
    Ok(())
}

pub fn record_for(
    state: &PersistedState,
    client: crate::model::ClientKind,
) -> Option<&InstallRecord> {
    state.installations.iter().find(|r| r.client == client)
}

pub fn put_record(state: &mut PersistedState, record: InstallRecord) {
    state.installations.retain(|r| r.client != record.client);
    state.installations.push(record);
}

pub fn remove_record(
    state: &mut PersistedState,
    client: crate::model::ClientKind,
) -> Option<InstallRecord> {
    let found = state
        .installations
        .iter()
        .position(|r| r.client == client)?;
    Some(state.installations.remove(found))
}

use anyhow::{bail, Result};
use std::path::Path;

use crate::model::{
    ApplyOptions, ApplyReport, ClientInfo, ClientKind, InstallRecord, PersistedState,
    ProgressUpdate, RawInstall, SupportLevel,
};
use crate::platform::process::ProcessInfo;
use crate::util::path_starts_with_ignore_case;

use super::ClientAdapter;

pub struct ChatGptAdapter;

impl ClientAdapter for ChatGptAdapter {
    fn kind(&self) -> ClientKind {
        ClientKind::ChatGpt
    }

    fn assess(
        &self,
        raw: Option<&RawInstall>,
        processes: &[ProcessInfo],
        _state: &PersistedState,
    ) -> ClientInfo {
        let Some(raw) = raw else {
            return ClientInfo::empty(ClientKind::ChatGpt);
        };
        let app_text = raw.app_dir.to_string_lossy().to_string();
        let running_pids = processes
            .iter()
            .filter_map(|process| {
                let is_client = process.image_path.as_ref().is_some_and(|path| {
                    path_starts_with_ignore_case(&path.to_string_lossy(), &app_text)
                });
                is_client.then_some(process.pid)
            })
            .collect();
        ClientInfo {
            kind: ClientKind::ChatGpt,
            installed: true,
            version: raw.version.clone(),
            build: None,
            architecture: raw.architecture.clone(),
            install_kind: Some(raw.install_kind),
            package_id: Some(raw.package_id.clone()),
            app_dir: Some(raw.app_dir.clone()),
            executable: crate::platform::windows::find_executable(&raw.app_dir),
            resources_dir: Some(raw.app_dir.join("resources")),
            running_pids,
            support: SupportLevel::DetectOnly,
            recipe_id: None,
            detail: "已检测到客户端。目前仅分析安装渠道与版本，尚未提供经过验证的汉化配方；不会尝试修改。".to_owned(),
            patched: false,
            runtime_app_dir: None,
        }
    }

    fn apply(
        &self,
        _client: &ClientInfo,
        _options: &ApplyOptions,
        _data_root: &Path,
        _progress: &dyn Fn(ProgressUpdate),
    ) -> Result<ApplyReport> {
        bail!("ChatGPT 官方桌面版目前仅支持检测分析，尚未开放汉化。此限制用于避免套用不兼容的 Codex 补丁。")
    }

    fn rollback(
        &self,
        _record: &InstallRecord,
        _data_root: &Path,
        _progress: &dyn Fn(ProgressUpdate),
    ) -> Result<()> {
        bail!("没有可恢复的 ChatGPT 汉化记录")
    }
}

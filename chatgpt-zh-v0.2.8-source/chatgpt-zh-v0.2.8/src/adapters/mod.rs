pub mod chatgpt;
pub mod codex;

use crate::model::PersistedState;
use crate::model::{
    ApplyOptions, ApplyReport, ClientInfo, ClientKind, InstallRecord, ProgressUpdate, RawInstall,
};
use crate::platform::process::ProcessInfo;
use anyhow::Result;
use std::path::Path;

pub trait ClientAdapter {
    fn kind(&self) -> ClientKind;
    fn assess(
        &self,
        raw: Option<&RawInstall>,
        processes: &[ProcessInfo],
        state: &PersistedState,
    ) -> ClientInfo;
    fn apply(
        &self,
        client: &ClientInfo,
        options: &ApplyOptions,
        data_root: &Path,
        progress: &dyn Fn(ProgressUpdate),
    ) -> Result<ApplyReport>;
    fn rollback(
        &self,
        record: &InstallRecord,
        data_root: &Path,
        progress: &dyn Fn(ProgressUpdate),
    ) -> Result<()>;
}

pub fn adapter(kind: ClientKind) -> Box<dyn ClientAdapter> {
    match kind {
        ClientKind::Codex => Box::new(codex::CodexAdapter),
        ClientKind::ChatGpt => Box::new(chatgpt::ChatGptAdapter),
    }
}

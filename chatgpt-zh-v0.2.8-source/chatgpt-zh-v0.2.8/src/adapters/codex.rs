use anyhow::{anyhow, bail, Context, Result};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use toml_edit::{value, DocumentMut, Item, Table};

use super::ClientAdapter;
use crate::core::{asar, history, recipe};
use crate::model::{
    ApplyOptions, ApplyReport, ClientInfo, ClientKind, InstallRecord, MarkerChange, PersistedState,
    ProgressUpdate, RawInstall, SupportLevel,
};
use crate::platform::process::ProcessInfo;
use crate::platform::sqlite::Database;
use crate::util::{append_log, codex_home, now_unix, path_starts_with_ignore_case};

pub struct CodexAdapter;

const SKIP_KEYS: [(&str, &str); 2] = [
    ("electron:onboarding-projectless-completed", "true"),
    ("last_completed_onboarding", ""),
];

fn emit(progress: &dyn Fn(ProgressUpdate), percent: f32, title: &str, detail: &str) {
    progress(ProgressUpdate {
        percent: percent.clamp(0.0, 100.0),
        title: title.to_owned(),
        detail: detail.to_owned(),
    });
}

impl ClientAdapter for CodexAdapter {
    fn kind(&self) -> ClientKind {
        ClientKind::Codex
    }

    fn assess(
        &self,
        raw: Option<&RawInstall>,
        processes: &[ProcessInfo],
        state: &PersistedState,
    ) -> ClientInfo {
        let Some(raw) = raw else {
            return ClientInfo::empty(ClientKind::Codex);
        };
        let resources = raw.app_dir.join("resources");
        let archive = resources.join("webview.asar");
        let executable = crate::platform::windows::find_executable(&raw.app_dir);
        let app_text = raw.app_dir.to_string_lossy().to_string();

        let mut watched_paths = vec![app_text.clone()];
        let record = history::record_for(state, ClientKind::Codex).filter(|record| {
            record.version == raw.version
                && record.source_app_dir == raw.app_dir
                && record.runtime_app_dir.join("ChatGPT.exe").is_file()
                && record
                    .runtime_app_dir
                    .join("resources")
                    .join("webview.asar")
                    .is_file()
        });
        if let Some(record) = record {
            watched_paths.push(record.runtime_app_dir.to_string_lossy().to_string());
        }
        let mut running_pids: Vec<u32> = processes
            .iter()
            .filter_map(|process| {
                let image = process.image_path.as_ref()?.to_string_lossy().to_string();
                watched_paths
                    .iter()
                    .any(|root| path_starts_with_ignore_case(&image, root))
                    .then_some(process.pid)
            })
            .collect();
        // Some protected processes do not expose their image path. Treat a
        // name-only match conservatively, so we never patch underneath a
        // running client.
        if running_pids.is_empty() {
            for process in processes {
                if process.image_path.is_none()
                    && process.exe_name.eq_ignore_ascii_case("ChatGPT.exe")
                {
                    running_pids.push(process.pid);
                }
            }
        }
        running_pids.sort_unstable();
        running_pids.dedup();

        let mut info = ClientInfo {
            kind: ClientKind::Codex,
            installed: true,
            version: raw.version.clone(),
            build: None,
            architecture: raw.architecture.clone(),
            install_kind: Some(raw.install_kind),
            package_id: Some(raw.package_id.clone()),
            app_dir: Some(raw.app_dir.clone()),
            executable,
            resources_dir: Some(resources.clone()),
            running_pids,
            support: SupportLevel::Unsupported,
            recipe_id: None,
            detail: String::new(),
            patched: false,
            runtime_app_dir: None,
        };

        match recipe::recipe_for_version(ClientKind::Codex, &raw.version) {
            Ok(Some(found)) => {
                info.recipe_id = Some(found.id.clone());
                info.build = Some(found.build.clone());
                match recipe::verify_recipe_archive(&found, &archive) {
                    Ok(true) => {
                        info.support = SupportLevel::Ready;
                        info.detail = "已通过本机文件指纹校验。补丁启用安装包自带的官方简体中文资源；原版安装目录不会被修改。".to_owned();
                    }
                    Ok(false) => {
                        info.support = SupportLevel::Unsupported;
                        info.detail =
                            "版本号与配方相同，但归档指纹不一致，已拒绝套用。请等待适配更新。"
                                .to_owned();
                    }
                    Err(error) => {
                        info.support = SupportLevel::Unsupported;
                        info.detail = format!("无法读取客户端归档：{error}");
                    }
                }
            }
            Ok(None) => {
                info.support = SupportLevel::Unsupported;
                info.detail = "已检测到此版本，但暂无与之逐字节匹配的汉化配方。工具不会猜测或复用旧版本补丁。".to_owned();
            }
            Err(error) => {
                info.support = SupportLevel::Unsupported;
                info.detail = format!("补丁清单读取失败：{error}");
            }
        }

        if let Some(record) = record {
            info.patched = true;
            info.runtime_app_dir = Some(record.runtime_app_dir.clone());
            if info.support == SupportLevel::Unsupported {
                // The source changed but our managed copy is still intact.
                info.patched = true;
                info.detail = format!(
                    "当前安装版本与已安装的汉化副本不一致（副本 {}）。可恢复原版后重新检测。",
                    record.version
                );
            }
        }
        info
    }

    fn apply(
        &self,
        client: &ClientInfo,
        options: &ApplyOptions,
        data_root: &Path,
        progress: &dyn Fn(ProgressUpdate),
    ) -> Result<ApplyReport> {
        if !client.installed {
            bail!("未检测到 ChatGPT 桌面版");
        }
        if client.is_running() {
            bail!("Codex 仍在运行。请先从托盘完全退出，再重新检测后重试。");
        }
        if client.support != SupportLevel::Ready {
            bail!("当前安装版本未通过配方指纹校验，不能应用修改");
        }
        let source_app = client
            .app_dir
            .as_deref()
            .ok_or_else(|| anyhow!("检测结果缺少客户端目录"))?;
        let recipe_id = client
            .recipe_id
            .as_deref()
            .ok_or_else(|| anyhow!("检测结果缺少配方标识"))?;
        let found = recipe::recipe_for_version(ClientKind::Codex, &client.version)?
            .ok_or_else(|| anyhow!("找不到当前版本的配方"))?;
        if found.id != recipe_id {
            bail!("配方标识不一致，请重新检测");
        }
        if !recipe::verify_recipe_archive(&found, &source_app.join(&found.archive))? {
            bail!("源归档指纹在检测后发生变化，请重新检测");
        }

        let started = Instant::now();
        let mut state = history::load(data_root);
        if history::record_for(&state, ClientKind::Codex).is_some() {
            bail!("已经存在一个汉化副本。请直接启动，或先恢复原版。");
        }
        let base = data_root.join("runtime").join(ClientKind::Codex.id());
        fs::create_dir_all(&base).context("无法创建运行时目录")?;
        let final_root = base.join(recipe_id);
        let staging = base.join(format!(".staging-{recipe_id}-{}", std::process::id()));
        if staging.exists() {
            fs::remove_dir_all(&staging).context("无法清理上次残留的临时目录")?;
        }
        if final_root.exists() {
            fs::remove_dir_all(&final_root).context("无法清理没有安装记录的旧工作副本")?;
        }

        let mut restore_config: Option<(PathBuf, Option<Vec<u8>>)> = None;
        let mut marker_changes: Vec<MarkerChange> = Vec::new();
        let mut state_db: Option<PathBuf> = None;
        let mut final_created = false;
        let mut files_copied = 0_usize;
        let mut bytes_copied = 0_u64;

        let outcome = (|| -> Result<InstallRecord> {
            emit(
                progress,
                2.0,
                "正在准备独立工作副本",
                "扫描客户端文件，不会改动原版安装目录",
            );
            let files = collect_files(source_app)?;
            let total_bytes: u64 = files.iter().map(|(_, size)| *size).sum();
            let staged_app = staging.join("app");
            fs::create_dir_all(&staged_app)?;
            for (index, (relative, size)) in files.iter().enumerate() {
                let from = source_app.join(relative);
                let to = staged_app.join(relative);
                if let Some(parent) = to.parent() {
                    fs::create_dir_all(parent)?;
                }
                fs::copy(&from, &to).with_context(|| format!("复制失败：{}", from.display()))?;
                files_copied += 1;
                bytes_copied += *size;
                if index < 12
                    || index % 24 == 0
                    || *size > 8 * 1024 * 1024
                    || index + 1 == files.len()
                {
                    let fraction = if total_bytes == 0 {
                        index as f32 / files.len().max(1) as f32
                    } else {
                        bytes_copied as f32 / total_bytes as f32
                    };
                    emit(
                        progress,
                        4.0 + fraction * 60.0,
                        "正在复制工作副本",
                        &format!(
                            "{} / {} 个文件 · {:.0} MB",
                            index + 1,
                            files.len(),
                            bytes_copied as f64 / 1_048_576.0
                        ),
                    );
                }
            }

            emit(
                progress,
                68.0,
                "正在校验并修补语言加载器",
                "ASAR 内文件必须与配方哈希完全一致",
            );
            let archive_path = staged_app.join(&found.archive);
            let original_index = asar::read_index(&archive_path)?;
            if !original_index
                .header_hash()
                .eq_ignore_ascii_case(&found.archive_header_sha256)
            {
                bail!("工作副本的 ASAR 头部与配方不一致");
            }
            let mut final_header_hash = original_index.header_hash();
            for (position, file_patch) in found.files.iter().enumerate() {
                let result = asar::patch_asar_file(&archive_path, file_patch, None)
                    .with_context(|| format!("修补归档失败：{}", file_patch.path))?;
                final_header_hash = result.new_header_hash;
                emit(
                    progress,
                    70.0 + (position + 1) as f32 * 7.0,
                    "正在修补界面语言加载器",
                    &format!(
                        "命中 {} 处 · 已重算 ASAR 分块校验",
                        result.replacements_applied
                    ),
                );
            }
            let exe_path = staged_app.join(&found.executable);
            let updated = asar::replace_exe_asar_hash(
                &exe_path,
                &found.archive_header_sha256,
                &final_header_hash,
                &found.executable_marker,
            )
            .context("无法同步可执行文件内的 ASAR 完整性摘要")?;
            if !updated {
                bail!("可执行文件缺少预期的 ASAR 完整性标记，配方不适用于此构建");
            }
            // Re-open after patching; this validates both JSON header and bounds.
            let patched_index = asar::read_index(&archive_path)?;
            if !patched_index
                .header_hash()
                .eq_ignore_ascii_case(&final_header_hash)
            {
                bail!("补丁落盘后的头部摘要校验失败");
            }

            emit(
                progress,
                84.0,
                "正在切换简体中文设置",
                "只更新 desktop.localeOverride",
            );
            let config_path = codex_home().join("config.toml");
            let original = if config_path.is_file() {
                Some(fs::read(&config_path).context("读取 Codex 设置失败")?)
            } else {
                None
            };
            let (previous_locale, locale_changed) =
                set_locale_config(&config_path, "zh-CN").context("更新 Codex 语言设置失败")?;
            if locale_changed {
                restore_config = Some((config_path.clone(), original));
            }

            let skip_requested = options.skip_onboarding;
            if skip_requested {
                emit(
                    progress,
                    89.0,
                    "正在预置欢迎向导完成标记",
                    "不会修改登录状态或账号校验",
                );
                let db = codex_home().join(".codex-global-state.sqlite");
                marker_changes =
                    apply_skip_markers(&db, now_unix()).context("写入欢迎向导标记失败")?;
                state_db = Some(db);
            }

            emit(
                progress,
                94.0,
                "正在提交工作副本",
                "将经过校验的临时目录原子切换为正式副本",
            );
            fs::rename(&staging, &final_root).context("无法提交工作副本目录")?;
            final_created = true;

            let record = InstallRecord {
                client: ClientKind::Codex,
                version: client.version.clone(),
                recipe_id: found.id.clone(),
                source_app_dir: source_app.to_path_buf(),
                runtime_app_dir: final_root.join("app"),
                installed_at: now_unix(),
                locale_previous: previous_locale,
                locale_changed,
                skip_requested,
                marker_changes: marker_changes.clone(),
            };
            history::put_record(&mut state, record.clone());
            history::save(data_root, &state).context("保存安装记录失败")?;
            Ok(record)
        })();

        let record = match outcome {
            Ok(record) => record,
            Err(error) => {
                // Best-effort transaction compensation for every mutation that
                // may already have reached disk.
                if let Some(db) = &state_db {
                    let _ = revert_skip_markers(db, &marker_changes);
                }
                if let Some((path, original)) = &restore_config {
                    let _ = restore_config_bytes(path, original.as_deref());
                }
                if final_created && final_root.exists() {
                    let _ = fs::remove_dir_all(&final_root);
                }
                if staging.exists() {
                    let _ = fs::remove_dir_all(&staging);
                }
                append_log(data_root, "ERROR", &format!("应用汉化失败：{error:#}"));
                return Err(error);
            }
        };

        emit(
            progress,
            100.0,
            "汉化完成",
            "独立副本已生成，可启动或随时恢复原版",
        );
        append_log(
            data_root,
            "INFO",
            &format!(
                "已为 Codex {} 创建工作副本：{}",
                client.version,
                final_root.display()
            ),
        );
        Ok(ApplyReport {
            record,
            files_copied,
            bytes_copied,
            elapsed_ms: started.elapsed().as_millis(),
        })
    }

    fn rollback(
        &self,
        record: &InstallRecord,
        data_root: &Path,
        progress: &dyn Fn(ProgressUpdate),
    ) -> Result<()> {
        let processes = crate::platform::process::list();
        for process in &processes {
            if let Some(image) = &process.image_path {
                let text = image.to_string_lossy().to_string();
                if path_starts_with_ignore_case(&text, &record.source_app_dir.to_string_lossy())
                    || path_starts_with_ignore_case(
                        &text,
                        &record.runtime_app_dir.to_string_lossy(),
                    )
                {
                    bail!("Codex 仍在运行。请完全退出后重新检测，再恢复原版。");
                }
            }
        }

        emit(
            progress,
            15.0,
            "正在还原语言设置",
            "只撤销由本工具写入的 zh-CN 覆盖",
        );
        if record.locale_changed {
            let config_path = codex_home().join("config.toml");
            restore_locale_config(&config_path, record.locale_previous.as_deref())?;
        }

        emit(
            progress,
            38.0,
            "正在还原欢迎向导状态",
            "不会覆盖用户之后自行修改的值",
        );
        if record.skip_requested && !record.marker_changes.is_empty() {
            revert_skip_markers(
                &codex_home().join(".codex-global-state.sqlite"),
                &record.marker_changes,
            )?;
        }

        emit(
            progress,
            62.0,
            "正在移除受管工作副本",
            "原版安装目录自始至终未被修改",
        );
        let allowed_base = data_root.join("runtime").join(ClientKind::Codex.id());
        let runtime_root = record
            .runtime_app_dir
            .parent()
            .ok_or_else(|| anyhow!("安装记录中的副本路径无效"))?;
        if runtime_root.starts_with(&allowed_base)
            && runtime_root != allowed_base
            && runtime_root.exists()
        {
            let mut last_error = None;
            for _ in 0..8 {
                match fs::remove_dir_all(runtime_root) {
                    Ok(()) => {
                        last_error = None;
                        break;
                    }
                    Err(error) => {
                        last_error = Some(error);
                        std::thread::sleep(Duration::from_millis(180));
                    }
                }
            }
            if let Some(error) = last_error {
                return Err(error).context("无法删除工作副本，可能仍有文件被占用");
            }
        }

        emit(progress, 90.0, "正在更新安装记录", "清理恢复记录");
        let mut state = history::load(data_root);
        history::remove_record(&mut state, ClientKind::Codex);
        history::save(data_root, &state)?;
        append_log(data_root, "INFO", "已恢复 Codex 原版启动状态并移除工作副本");
        emit(
            progress,
            100.0,
            "已恢复原版",
            "语言覆盖、欢迎向导标记与工作副本均已还原",
        );
        Ok(())
    }
}

fn collect_files_recursive(
    root: &Path,
    current: &Path,
    out: &mut Vec<(PathBuf, u64)>,
) -> Result<()> {
    for entry in
        fs::read_dir(current).with_context(|| format!("无法枚举目录：{}", current.display()))?
    {
        let entry = entry?;
        let path = entry.path();
        let file_type = entry.file_type()?;
        if file_type.is_dir() {
            collect_files_recursive(root, &path, out)?;
        } else if file_type.is_file() || file_type.is_symlink() {
            let metadata =
                fs::metadata(&path).with_context(|| format!("无法读取文件：{}", path.display()))?;
            if metadata.is_file() {
                let relative = path.strip_prefix(root)?.to_path_buf();
                out.push((relative, metadata.len()));
            }
        }
    }
    Ok(())
}

fn collect_files(root: &Path) -> Result<Vec<(PathBuf, u64)>> {
    let mut files = Vec::new();
    collect_files_recursive(root, root, &mut files)?;
    Ok(files)
}

fn set_locale_config(path: &Path, locale: &str) -> Result<(Option<String>, bool)> {
    let existed = path.is_file();
    let original = if existed {
        fs::read_to_string(path).context("读取 config.toml 失败")?
    } else {
        String::new()
    };
    let mut doc: DocumentMut = if original.trim().is_empty() {
        DocumentMut::new()
    } else {
        original
            .parse::<DocumentMut>()
            .context("config.toml 不是有效的 TOML")?
    };
    if !doc.contains_key("desktop") {
        doc.insert("desktop", Item::Table(Table::new()));
    }
    let table = doc
        .get_mut("desktop")
        .and_then(Item::as_table_mut)
        .ok_or_else(|| anyhow!("config.toml 中 desktop 不是表，无法安全写入"))?;
    let previous = table
        .get("localeOverride")
        .and_then(Item::as_str)
        .map(str::to_owned);
    if previous.as_deref() == Some(locale) {
        return Ok((previous, false));
    }
    table["localeOverride"] = value(locale);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, doc.to_string()).context("写入 config.toml 失败")?;
    Ok((previous, true))
}

fn restore_locale_config(path: &Path, previous: Option<&str>) -> Result<()> {
    if !path.is_file() {
        return Ok(());
    }
    let original = fs::read_to_string(path)?;
    if original.trim().is_empty() {
        return Ok(());
    }
    let mut doc = original
        .parse::<DocumentMut>()
        .context("config.toml 无法解析")?;
    let Some(table) = doc.get_mut("desktop").and_then(Item::as_table_mut) else {
        return Ok(());
    };
    let current = table.get("localeOverride").and_then(Item::as_str);
    if current != Some("zh-CN") {
        // The user changed the language after applying. Never overwrite it.
        return Ok(());
    }
    match previous {
        Some(previous) => table["localeOverride"] = value(previous),
        None => {
            table.remove("localeOverride");
        }
    }
    fs::write(path, doc.to_string()).context("还原 config.toml 失败")?;
    Ok(())
}

fn restore_config_bytes(path: &Path, original: Option<&[u8]>) -> Result<()> {
    match original {
        Some(bytes) => fs::write(path, bytes)?,
        None => {
            if path.exists() {
                fs::remove_file(path)?;
            }
        }
    }
    Ok(())
}

fn open_state_db(path: &Path) -> Result<Database> {
    let connection = Database::open(path)?;
    connection.execute_batch(
        "CREATE TABLE IF NOT EXISTS settings (
            scope TEXT NOT NULL, key TEXT NOT NULL, value TEXT NOT NULL,
            PRIMARY KEY (scope, key)
        ) WITHOUT ROWID;",
    )?;
    Ok(connection)
}

fn apply_skip_markers(path: &Path, now: u64) -> Result<Vec<MarkerChange>> {
    let connection = open_state_db(path)?;
    let timestamp = now.to_string();
    connection.execute_batch("BEGIN IMMEDIATE;")?;
    let operation = (|| -> Result<Vec<MarkerChange>> {
        let mut changes = Vec::new();
        for (key, fixed_value) in SKIP_KEYS {
            let applied = if fixed_value.is_empty() {
                timestamp.clone()
            } else {
                fixed_value.to_owned()
            };
            let previous = connection.query_optional(
                "SELECT value FROM settings WHERE scope = 'atom' AND key = ?1",
                &[key],
            )?;
            if previous.as_deref() == Some(applied.as_str()) {
                continue;
            }
            connection.execute(
                "INSERT INTO settings (scope, key, value) VALUES ('atom', ?1, ?2)
                 ON CONFLICT(scope, key) DO UPDATE SET value = excluded.value",
                &[key, applied.as_str()],
            )?;
            changes.push(MarkerChange {
                scope: "atom".to_owned(),
                key: key.to_owned(),
                previous,
                applied,
            });
        }
        Ok(changes)
    })();
    match operation {
        Ok(changes) => match connection.execute_batch("COMMIT;") {
            Ok(()) => Ok(changes),
            Err(error) => {
                let _ = connection.execute_batch("ROLLBACK;");
                Err(error)
            }
        },
        Err(error) => {
            let _ = connection.execute_batch("ROLLBACK;");
            Err(error)
        }
    }
}

fn revert_skip_markers(path: &Path, changes: &[MarkerChange]) -> Result<()> {
    if !path.is_file() {
        return Ok(());
    }
    let connection = open_state_db(path)?;
    connection.execute_batch("BEGIN IMMEDIATE;")?;
    let operation = (|| -> Result<()> {
        for change in changes {
            let current = connection.query_optional(
                "SELECT value FROM settings WHERE scope = ?1 AND key = ?2",
                &[change.scope.as_str(), change.key.as_str()],
            )?;
            if current.as_deref() != Some(change.applied.as_str()) {
                // The application or the user changed this value after applying.
                continue;
            }
            match &change.previous {
                Some(previous) => {
                    connection.execute(
                        "UPDATE settings SET value = ?1 WHERE scope = ?2 AND key = ?3",
                        &[
                            previous.as_str(),
                            change.scope.as_str(),
                            change.key.as_str(),
                        ],
                    )?;
                }
                None => {
                    connection.execute(
                        "DELETE FROM settings WHERE scope = ?1 AND key = ?2",
                        &[change.scope.as_str(), change.key.as_str()],
                    )?;
                }
            }
        }
        Ok(())
    })();
    match operation {
        Ok(()) => match connection.execute_batch("COMMIT;") {
            Ok(()) => Ok(()),
            Err(error) => {
                let _ = connection.execute_batch("ROLLBACK;");
                Err(error)
            }
        },
        Err(error) => {
            let _ = connection.execute_batch("ROLLBACK;");
            Err(error)
        }
    }
}

pub fn launch_patched_app(client: &ClientInfo) -> Result<()> {
    if !client.patched {
        bail!("尚未安装汉化副本");
    }
    let app_dir = client
        .runtime_app_dir
        .as_deref()
        .ok_or_else(|| anyhow!("安装记录缺少工作副本路径"))?;
    let executable = app_dir.join("ChatGPT.exe");
    if !executable.is_file() {
        bail!("工作副本不完整，请恢复原版后重新汉化");
    }
    if client.is_running() {
        bail!("Codex 已在运行。请先退出后再启动汉化版。");
    }
    std::process::Command::new(&executable)
        .current_dir(app_dir)
        .arg("--lang=zh-CN")
        .spawn()
        .with_context(|| format!("无法启动汉化版：{}", executable.display()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Replacement;

    fn temp_dir(label: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "ai-zh-{label}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn locale_edit_round_trips_without_destroying_other_settings() {
        let dir = temp_dir("config");
        let path = dir.join("config.toml");
        let original = "# keep me\nmodel = \"gpt-5\"\n\n[desktop]\nother = 1\n";
        fs::write(&path, original).unwrap();
        let (previous, changed) = set_locale_config(&path, "zh-CN").unwrap();
        assert_eq!(previous, None);
        assert!(changed);
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains("localeOverride = \"zh-CN\""));
        assert!(text.contains("other = 1"));
        assert!(text.contains("# keep me"));
        restore_locale_config(&path, previous.as_deref()).unwrap();
        let restored = fs::read_to_string(&path).unwrap();
        assert!(!restored.contains("localeOverride"));
        assert!(restored.contains("other = 1"));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn restore_does_not_override_a_later_user_language_choice() {
        let dir = temp_dir("config-user-change");
        let path = dir.join("config.toml");
        fs::write(&path, "[desktop]\n").unwrap();
        let _ = set_locale_config(&path, "zh-CN").unwrap();
        let _ = set_locale_config(&path, "en-US").unwrap();
        restore_locale_config(&path, None).unwrap();
        assert!(fs::read_to_string(&path).unwrap().contains("en-US"));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn onboarding_markers_are_seeded_and_restored() {
        let dir = temp_dir("sqlite");
        let db = dir.join(".codex-global-state.sqlite");
        {
            let conn = open_state_db(&db).unwrap();
            conn.execute(
                "INSERT INTO settings(scope,key,value) VALUES('atom','last_completed_onboarding','123')",
                &[],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO settings(scope,key,value) VALUES('other','untouched','yes')",
                &[],
            )
            .unwrap();
        }
        let changes = apply_skip_markers(&db, 456).unwrap();
        // The completion flag is inserted and the existing timestamp advances.
        assert_eq!(changes.len(), 2);
        {
            let conn = Database::open(&db).unwrap();
            let completed = conn
                .query_optional(
                    "SELECT value FROM settings WHERE scope='atom' AND key='electron:onboarding-projectless-completed'",
                    &[],
                )
                .unwrap();
            assert_eq!(completed.as_deref(), Some("true"));
            let untouched = conn
                .query_optional(
                    "SELECT value FROM settings WHERE scope='other' AND key='untouched'",
                    &[],
                )
                .unwrap();
            assert_eq!(untouched.as_deref(), Some("yes"));
        }
        revert_skip_markers(&db, &changes).unwrap();
        let conn = Database::open(&db).unwrap();
        let count = conn
            .query_optional(
                "SELECT count(*) FROM settings WHERE key='electron:onboarding-projectless-completed'",
                &[],
            )
            .unwrap();
        assert_eq!(count.as_deref(), Some("0"));
        let timestamp = conn
            .query_optional(
                "SELECT value FROM settings WHERE scope='atom' AND key='last_completed_onboarding'",
                &[],
            )
            .unwrap();
        assert_eq!(timestamp.as_deref(), Some("123"));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn recipe_contains_only_length_preserving_replacements() {
        for recipe in recipe::recipes(ClientKind::Codex).unwrap() {
            for file in recipe.files {
                for Replacement {
                    find, replace_with, ..
                } in file.replacements
                {
                    assert_eq!(find.len(), replace_with.len());
                }
            }
        }
    }

    /// Opt-in integration test against the research machine's installed Codex.
    /// It copies the archive and executable into a temporary directory, applies
    /// the embedded recipe to the copy, and never opens the installed files for
    /// writing. Run with:
    /// `cargo test real_codex_archive_copy -- --ignored --nocapture`
    #[test]
    #[ignore = "requires the locally installed Codex 26.1218.14179.0 research fixture"]
    fn real_codex_archive_copy_applies_recipe_and_reexports_integrity() {
        let package = Path::new(
            r"C:\Program Files\WindowsApps\OpenAI.Codex_26.1218.14179.0_x64__2p2nqsd0c76g0\app",
        );
        if !package.join("resources/webview.asar").is_file() {
            eprintln!("research fixture is not installed; skipping");
            return;
        }
        let found = recipe::recipes(ClientKind::Codex).unwrap().remove(0);
        let dir = temp_dir("real-archive");
        let archive = dir.join("webview.asar");
        let exe = dir.join("ChatGPT.exe");
        fs::copy(package.join("resources/webview.asar"), &archive).unwrap();
        fs::copy(package.join("ChatGPT.exe"), &exe).unwrap();
        let original = asar::read_index(&archive).unwrap();
        assert_eq!(original.header_hash(), found.archive_header_sha256);
        let mut last_header = original.header_hash();
        for file_patch in &found.files {
            let result = asar::patch_asar_file(&archive, file_patch, None).unwrap();
            last_header = result.new_header_hash;
        }
        assert_ne!(last_header, original.header_hash());
        assert!(asar::replace_exe_asar_hash(
            &exe,
            &found.archive_header_sha256,
            &last_header,
            &found.executable_marker,
        )
        .unwrap());
        let patched = asar::read_index(&archive).unwrap();
        assert_eq!(patched.header_hash(), last_header);
        assert_eq!(patched.file_size, original.file_size);
        let executable_bytes = fs::read(&exe).unwrap();
        let marker = found.executable_marker.as_bytes();
        let marker_pos = executable_bytes
            .windows(marker.len())
            .position(|window| window == marker)
            .unwrap();
        assert_eq!(
            &executable_bytes[marker_pos + marker.len()..marker_pos + marker.len() + 64],
            last_header.as_bytes()
        );
        // The header is written at byte 16. Verify that the Pickle length fields
        // and JSON are still readable through a fresh file handle above.
        let _ = fs::remove_dir_all(dir);
    }

    /// End-to-end transaction test: copies the installed MSIX payload into a
    /// temporary workspace, applies config + onboarding markers + ASAR patch,
    /// then rolls everything back. It never writes to the real install or the
    /// real Codex home. Run with `--ignored` on the research machine.
    #[test]
    #[ignore = "copies and patches the locally installed 1.8 GB Codex research fixture"]
    fn real_full_apply_then_rollback_is_transactional() {
        use crate::model::ProgressUpdate;
        let Some(raw) = crate::platform::windows::all_installs()
            .into_iter()
            .find(|raw| raw.kind == ClientKind::Codex && raw.version == "26.1218.14179.0")
        else {
            eprintln!("research fixture is not installed; skipping");
            return;
        };
        let fake_processes: Vec<ProcessInfo> = Vec::new();
        let state = PersistedState::default();
        let mut client = CodexAdapter.assess(Some(&raw), &fake_processes, &state);
        client.running_pids.clear();
        assert_eq!(client.support, SupportLevel::Ready);
        let data_root = temp_dir("full-apply-data");
        let codex_home = temp_dir("full-apply-home");
        let old_home = std::env::var_os("CODEX_HOME");
        std::env::set_var("CODEX_HOME", &codex_home);
        let seen = std::cell::RefCell::new(Vec::<f32>::new());
        let progress = |update: ProgressUpdate| seen.borrow_mut().push(update.percent);
        let report = CodexAdapter
            .apply(
                &client,
                &ApplyOptions {
                    skip_onboarding: true,
                },
                &data_root,
                &progress,
            )
            .expect("full apply should succeed");
        assert!(report.files_copied > 3_000);
        assert!(report.bytes_copied > 1_000_000_000);
        assert!(seen.borrow().last().copied().unwrap_or(0.0) >= 100.0);
        let runtime_app = &report.record.runtime_app_dir;
        assert!(runtime_app.join("ChatGPT.exe").is_file());
        let patched_archive =
            asar::read_index(&runtime_app.join("resources/webview.asar")).unwrap();
        assert_ne!(
            patched_archive.header_hash(),
            "31d08fe32ce05ca0e00185f0c7319c5428ae8d937f1d627f2e49cb7fc73cb5ff"
        );
        let config = fs::read_to_string(codex_home.join("config.toml")).unwrap();
        assert!(config.contains("localeOverride = \"zh-CN\""));
        let database = Database::open(&codex_home.join(".codex-global-state.sqlite")).unwrap();
        assert_eq!(
            database
                .query_optional(
                    "SELECT value FROM settings WHERE scope='atom' AND key='electron:onboarding-projectless-completed'",
                    &[],
                )
                .unwrap()
                .as_deref(),
            Some("true")
        );
        drop(database);
        let record = history::record_for(&history::load(&data_root), ClientKind::Codex)
            .expect("record persisted")
            .clone();
        // The real client is running on this research machine, while the test
        // must not stop it. Point only the rollback's "watched source" at an
        // unused path so its running-process guard can be exercised.
        let mut rollback_record = record;
        rollback_record.source_app_dir = data_root.join("no-process-runs-here");
        CodexAdapter
            .rollback(&rollback_record, &data_root, &|_update| {})
            .expect("rollback should succeed");
        assert!(!runtime_app.exists());
        let restored = fs::read_to_string(codex_home.join("config.toml")).unwrap_or_default();
        assert!(!restored.contains("localeOverride"));
        match old_home {
            Some(value) => std::env::set_var("CODEX_HOME", value),
            None => std::env::remove_var("CODEX_HOME"),
        }
        let _ = fs::remove_dir_all(data_root);
        let _ = fs::remove_dir_all(codex_home);
    }
}

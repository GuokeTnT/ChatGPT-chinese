use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align, Align2, Color32, Frame, Layout, Margin, ProgressBar, RichText, Stroke,
    TextureHandle, TextureOptions,
};
use eframe::App as EframeApp;

use crate::adapters::adapter;
use crate::core::{detector, history};
use crate::model::{
    ApplyOptions, ClientInfo, ClientKind, InstallRecord, PersistedState, ProgressUpdate, APP_NAME,
    APP_VERSION,
};
use crate::platform::restart::RestartReport;
use crate::providers::{self, store as provider_store, ConnectionReport, ProviderStore};
use crate::theme;
use crate::ui::providers::{ProviderForm, ProviderHealth};
use crate::ui::ClientAction;
use crate::usage::UsageSnapshot;
use crate::util::{append_log, data_root};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Dashboard,
    Providers,
    Usage,
    Tutorial,
    Community,
    Settings,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConfirmAction {
    Apply(ClientKind),
    Rollback(ClientKind),
    Restart,
    RestoreProviders,
    DeleteProvider(String),
}

pub enum Event {
    ScanComplete(PersistedState, Vec<ClientInfo>),
    Progress(ProgressUpdate),
    ApplyDone(ClientKind, Result<InstallRecord, String>),
    RollbackDone(ClientKind, Result<(), String>),
    RestartDone(Result<RestartReport, String>),
    ProviderTestDone(String, ConnectionReport),
    ModelsFetched(Result<Vec<String>, String>),
    UsageLoaded(UsageSnapshot),
}

#[derive(Clone)]
pub struct BusyState {
    pub title: String,
    pub detail: String,
    pub percent: f32,
}

#[derive(Clone, Copy)]
pub enum ToastKind {
    Success,
    Info,
    Error,
}

#[derive(Clone)]
pub struct ToastMessage {
    pub kind: ToastKind,
    pub text: String,
    pub created: Instant,
}

#[derive(Clone)]
pub struct LogItem {
    pub level: &'static str,
    pub text: String,
}

pub struct ConfirmDialog {
    pub action: ConfirmAction,
    pub title: String,
    pub body: String,
    pub confirm_label: String,
}

pub struct App {
    pub ctx: egui::Context,
    pub tx: Sender<Event>,
    pub rx: Receiver<Event>,
    pub data_root: PathBuf,
    pub state: PersistedState,
    pub clients: Vec<ClientInfo>,
    pub provider_store: ProviderStore,
    pub provider_form: Option<ProviderForm>,
    pub provider_health: HashMap<String, ProviderHealth>,
    pub usage_snapshot: UsageSnapshot,
    pub usage_loading: bool,
    pub usage_range: Option<u32>,
    pub page: Page,
    pub scanning: bool,
    pub scan_count: u32,
    pub busy: Option<BusyState>,
    pub confirm: Option<ConfirmDialog>,
    pub toast: Option<ToastMessage>,
    pub logs: Vec<LogItem>,
    pub logo: TextureHandle,
    pub screenshots_requested: bool,
    pub screenshot_path: Option<PathBuf>,
    pub screenshot_frame: u32,
    pub qa_restart_report: Option<PathBuf>,
    pub qa_restart_armed: bool,
    pub launch_is_start: bool,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::apply(&cc.egui_ctx);
        let logo = cc.egui_ctx.load_texture(
            "app-logo",
            egui::ColorImage::from_rgba_unmultiplied(
                [128, 128],
                include_bytes!("../resources/icons/logo-128.rgba"),
            ),
            TextureOptions::LINEAR,
        );
        let (tx, rx) = channel();
        let data_root = data_root();
        let state = history::load(&data_root);
        let screenshot_path = std::env::var_os("AI_CLIENT_ZH_SCREENSHOT").map(PathBuf::from);
        let qa_restart_report = std::env::var_os("AI_CLIENT_ZH_QA_RESTART")
            .map(PathBuf::from)
            .or_else(|| {
                // Optional maintainer-only marker beside the executable. It is
                // not created by the application or included in releases.
                let marker = std::env::current_exe()
                    .ok()?
                    .parent()?
                    .join("qa-restart.txt");
                let text = std::fs::read_to_string(marker).ok()?;
                let path = text.trim();
                (!path.is_empty()).then(|| PathBuf::from(path))
            });
        let qa_restart_armed = qa_restart_report.is_some();
        let preview_page = match std::env::var("AI_CLIENT_ZH_PREVIEW_PAGE")
            .unwrap_or_default()
            .as_str()
        {
            "tutorial" => Page::Tutorial,
            "community" => Page::Community,
            "settings" => Page::Settings,
            "providers" => Page::Providers,
            "usage" => Page::Usage,
            _ => Page::Dashboard,
        };
        let provider_store = provider_store::load(&data_root);
        let mut app = Self {
            ctx: cc.egui_ctx.clone(),
            tx,
            rx,
            data_root,
            state,
            clients: Vec::new(),
            provider_store,
            provider_form: None,
            provider_health: HashMap::new(),
            usage_snapshot: UsageSnapshot::default(),
            usage_loading: false,
            usage_range: None,
            page: preview_page,
            scanning: false,
            scan_count: 0,
            busy: None,
            confirm: None,
            toast: None,
            logs: Vec::new(),
            logo,
            screenshots_requested: false,
            screenshot_path,
            screenshot_frame: 0,
            qa_restart_report,
            qa_restart_armed,
            launch_is_start: false,
        };
        app.log(
            "APP",
            &format!("ChatGPT 汉化助手 v{APP_VERSION} 启动，开始只读检测"),
        );
        app.run_config_qa_if_requested();
        // Maintainer-only visual QA; normal runs never set this variable.
        match std::env::var("AI_CLIENT_ZH_PREVIEW_PROVIDER_FORM")
            .unwrap_or_default()
            .as_str()
        {
            "1" => app.provider_form = Some(ProviderForm::new()),
            "fetched" => {
                let mut form = ProviderForm::new();
                form.name = "DeepSeek".to_owned();
                form.notes = "团队共享 · 月结".to_owned();
                form.base_url = "https://api.deepseek.com/v1".to_owned();
                form.api_key = "sk-preview-only".to_owned();
                form.discovered_models = [
                    "deepseek-v4-pro",
                    "deepseek-v4.1-flash",
                    "deepseek-v4.1-flash-1214",
                    "gpt-6.3-astra",
                ]
                .into_iter()
                .map(str::to_owned)
                .collect();
                form.models = vec![
                    "deepseek-v4-pro".to_owned(),
                    "deepseek-v4.1-flash".to_owned(),
                ];
                form.selected_model = "deepseek-v4-pro".to_owned();
                form.display_names
                    .insert("deepseek-v4-pro".to_owned(), "DeepSeek V4 Pro".to_owned());
                form.context_window_input = "128000".to_owned();
                form.max_output_tokens_input = "32000".to_owned();
                form.fetch_message =
                    Some("获取成功：4 个模型。请在下方勾选需要的模型。".to_owned());
                app.provider_form = Some(form);
            }
            "many" => {
                let mut form = ProviderForm::new();
                form.name = "DeepSeek".to_owned();
                form.notes = "团队共享 · 月结".to_owned();
                form.base_url = "https://api.deepseek.com/v1".to_owned();
                form.api_key = "sk-preview-only".to_owned();
                form.discovered_models = [
                    "deepseek-v4-pro",
                    "deepseek-v4.1-flash",
                    "deepseek-v4.1-flash-1214",
                    "gpt-6.1-sol",
                    "gpt-6.2-sol",
                    "gpt-6.2-astra",
                    "gpt-6.3-astra",
                    "qwen4-max",
                    "qwen4-max-uncensored",
                    "deepseek-reasoner",
                    "deepseek-chat",
                    "deepseek-coder",
                ]
                .into_iter()
                .map(str::to_owned)
                .collect();
                form.models = vec!["deepseek-v4-pro".to_owned()];
                form.selected_model = "deepseek-v4-pro".to_owned();
                form.fetch_message =
                    Some("获取成功：12 个模型。请在下方勾选需要的模型。".to_owned());
                app.provider_form = Some(form);
            }
            "edit" => {
                if let Some(profile) = app.provider_store.providers.first() {
                    app.provider_form = Some(ProviderForm::edit(profile));
                }
            }
            "manual" => {
                let mut form = ProviderForm::new();
                form.manual_model_open = true;
                form.manual_model_focus = true;
                app.provider_form = Some(form);
            }
            "rename" => {
                let mut form = ProviderForm::new();
                form.name = "DeepSeek".to_owned();
                form.notes = "团队共享 · 月结".to_owned();
                form.base_url = "https://api.deepseek.com/v1".to_owned();
                form.api_key = "sk-preview-only".to_owned();
                form.discovered_models = [
                    "deepseek-v4-pro",
                    "deepseek-v4.1-flash",
                    "deepseek-v4.1-flash-1214",
                    "gpt-6.3-astra",
                ]
                .into_iter()
                .map(str::to_owned)
                .collect();
                form.models = vec!["deepseek-v4-pro".to_owned()];
                form.selected_model = "deepseek-v4-pro".to_owned();
                form.display_names
                    .insert("deepseek-v4-pro".to_owned(), "DeepSeek V4 Pro".to_owned());
                form.rename_target = Some("deepseek-v4-pro".to_owned());
                form.rename_input = "DeepSeek V4 Pro".to_owned();
                form.rename_focus = true;
                form.context_window_input = "128000".to_owned();
                form.max_output_tokens_input = "32000".to_owned();
                form.fetch_message =
                    Some("获取成功：4 个模型。请在下方勾选需要的模型。".to_owned());
                app.provider_form = Some(form);
            }
            _ => {}
        }
        app.start_scan();
        if app.page == Page::Usage {
            app.refresh_usage();
        }
        app
    }

    /// Maintainer-only config roundtrip probe. It is inert unless a
    /// `qa-config.txt` file beside the executable (never shipped) or the
    /// `AI_CLIENT_ZH_QA_CONFIG` environment variable names a report path.
    /// The marker contains: report path, `activate` or `restore`, optional id.
    fn run_config_qa_if_requested(&mut self) {
        let marker = std::env::var_os("AI_CLIENT_ZH_QA_CONFIG")
            .map(PathBuf::from)
            .or_else(|| {
                let marker = std::env::current_exe()
                    .ok()?
                    .parent()?
                    .join("qa-config.txt");
                std::fs::read_to_string(&marker).ok().map(|_| marker)
            });
        let Some(marker) = marker else {
            return;
        };
        let Ok(contents) = std::fs::read_to_string(&marker) else {
            return;
        };
        let mut lines = contents.lines();
        let report = lines.next().unwrap_or("").trim();
        let action = lines.next().unwrap_or("").trim();
        let id = lines.next().unwrap_or("").trim();
        if report.is_empty() || action.is_empty() {
            return;
        }
        let config_path = crate::util::codex_home().join("config.toml");
        let result = match action {
            "activate" => providers::activate_profile(
                &self.data_root,
                &mut self.provider_store,
                id,
                &config_path,
            ),
            "restore" => {
                providers::restore_baseline(&self.data_root, &mut self.provider_store, &config_path)
            }
            _ => return,
        };
        let text = match result {
            Ok(()) => format!("ok\npid={}\naction={action}\n", std::process::id()),
            Err(error) => format!(
                "error\npid={}\naction={action}\n{error:#}\n",
                std::process::id()
            ),
        };
        let _ = std::fs::write(report, text);
        self.log("QA", &format!("config roundtrip probe: {action}"));
    }

    pub fn push_log(&mut self, level: &'static str, text: &str) {
        self.logs.push(LogItem {
            level,
            text: text.to_owned(),
        });
        if self.logs.len() > 80 {
            self.logs.remove(0);
        }
    }

    pub(crate) fn log(&mut self, level: &'static str, text: &str) {
        self.push_log(level, text);
        append_log(&self.data_root, level, text);
    }

    pub fn notify(&mut self, kind: ToastKind, text: impl Into<String>) {
        self.toast = Some(ToastMessage {
            kind,
            text: text.into(),
            created: Instant::now(),
        });
    }

    pub fn start_scan(&mut self) {
        if self.scanning || self.busy.is_some() {
            return;
        }
        self.scanning = true;
        let tx = self.tx.clone();
        let ctx = self.ctx.clone();
        let root = self.data_root.clone();
        std::thread::spawn(move || {
            let (state, clients) = detector::detect_all(&root);
            let _ = tx.send(Event::ScanComplete(state, clients));
            ctx.request_repaint();
        });
    }

    pub fn refresh_usage(&mut self) {
        if self.usage_loading {
            return;
        }
        self.usage_loading = true;
        let tx = self.tx.clone();
        let ctx = self.ctx.clone();
        std::thread::spawn(move || {
            let snapshot = crate::usage::collect_usage(&crate::usage::default_sessions_root());
            let _ = tx.send(Event::UsageLoaded(snapshot));
            ctx.request_repaint();
        });
    }

    fn save_state(&mut self) {
        if let Err(error) = history::save(&self.data_root, &self.state) {
            self.notify(ToastKind::Error, format!("保存设置失败：{error}"));
        }
    }

    pub fn set_page(&mut self, page: Page) {
        self.page = page;
    }

    pub fn handle_client_action(&mut self, action: ClientAction) {
        if self.busy.is_some() || self.confirm.is_some() || self.provider_form.is_some() {
            return;
        }
        match action {
            ClientAction::Apply(kind) => {
                let Some(client) = self.clients.iter().find(|c| c.kind == kind).cloned() else {
                    return;
                };
                if client.is_running() {
                    self.notify(
                        ToastKind::Info,
                        "请先完全退出客户端，再点击右上角“重新检测”。",
                    );
                    return;
                }
                if client.support != crate::model::SupportLevel::Ready {
                    self.notify(ToastKind::Info, "当前版本暂无经过校验的可用配方。");
                    return;
                }
                if kind == ClientKind::Codex && self.state.settings.skip_onboarding {
                    self.confirm = Some(ConfirmDialog {
                        action: ConfirmAction::Apply(kind),
                        title: "应用汉化并预置欢迎向导标记？".to_owned(),
                        body: "工具会创建独立工作副本，写入 Codex 的简体中文设置，并在本地状态数据库中预置欢迎向导完成标记。\n\n此增强能力为实验性：不会绕过登录、账号或服务端校验；如遇异常可一键恢复原版。".to_owned(),
                        confirm_label: "开始汉化".to_owned(),
                    });
                } else {
                    self.start_apply(kind);
                }
            }
            ClientAction::Launch(kind) => {
                let Some(client) = self.clients.iter().find(|c| c.kind == kind).cloned() else {
                    return;
                };
                match crate::adapters::codex::launch_patched_app(&client) {
                    Ok(()) => {
                        self.log("INFO", "已启动 ChatGPT 汉化版");
                        self.notify(ToastKind::Success, "已启动汉化版，界面加载可能需要几秒。");
                    }
                    Err(error) => self.notify(ToastKind::Error, format!("{error:#}")),
                }
            }
            ClientAction::Restart(kind) => {
                let Some(client) = self.clients.iter().find(|c| c.kind == kind).cloned() else {
                    return;
                };
                if !client.installed {
                    self.notify(ToastKind::Info, "未检测到 ChatGPT 桌面版。");
                    return;
                }
                if client.is_running() {
                    self.confirm = Some(ConfirmDialog {
                        action: ConfirmAction::Restart,
                        title: "重启 ChatGPT？".to_owned(),
                        body: "将先尝试正常关闭 ChatGPT 窗口；若托盘或后台进程未退出，工具会在短暂等待后结束相关进程，再重新启动当前选择的版本。\n\n正在运行的对话、命令或未保存内容可能中断。供应商配置变更后，重启才会生效。".to_owned(),
                        confirm_label: "重启 ChatGPT".to_owned(),
                    });
                } else {
                    self.start_restart();
                }
            }
            ClientAction::Rollback(kind) => {
                let Some(client) = self.clients.iter().find(|c| c.kind == kind).cloned() else {
                    return;
                };
                if client.is_running() {
                    self.notify(ToastKind::Info, "请先从托盘完全退出客户端，再恢复原版。");
                    return;
                }
                self.confirm = Some(ConfirmDialog {
                    action: ConfirmAction::Rollback(kind),
                    title: "恢复原版？".to_owned(),
                    body: "将移除工具创建的汉化工作副本，并且只撤销由本工具写入的语言设置与欢迎向导标记。\n\n原版安装目录从未被修改。用户在应用内新建的聊天和项目不会被删除。".to_owned(),
                    confirm_label: "恢复原版".to_owned(),
                });
            }
            ClientAction::OpenFolder(kind) => {
                let Some(client) = self.clients.iter().find(|c| c.kind == kind) else {
                    return;
                };
                let target = client
                    .runtime_app_dir
                    .clone()
                    .or_else(|| client.app_dir.clone());
                if let Some(path) = target {
                    if let Err(error) = crate::util::open_folder(&path) {
                        self.notify(ToastKind::Error, format!("{error:#}"));
                    }
                } else {
                    self.notify(ToastKind::Info, "没有可打开的工作目录。");
                }
            }
            ClientAction::OpenTutorial => self.page = Page::Tutorial,
            ClientAction::OpenCommunity => self.page = Page::Community,
        }
    }

    fn start_apply(&mut self, kind: ClientKind) {
        if self.busy.is_some() {
            return;
        }
        let Some(client) = self.clients.iter().find(|c| c.kind == kind).cloned() else {
            return;
        };
        let options = ApplyOptions {
            skip_onboarding: kind == ClientKind::Codex && self.state.settings.skip_onboarding,
        };
        self.busy = Some(BusyState {
            title: "正在准备".to_owned(),
            detail: "创建独立工作副本，不会改动原版安装目录".to_owned(),
            percent: 0.0,
        });
        let tx = self.tx.clone();
        let ctx = self.ctx.clone();
        let root = self.data_root.clone();
        self.log("INFO", &format!("开始为 {} 准备汉化副本", kind.name()));
        std::thread::spawn(move || {
            let progress_tx = tx.clone();
            let progress_ctx = ctx.clone();
            let result = adapter(kind).apply(&client, &options, &root, &|update| {
                let _ = progress_tx.send(Event::Progress(update));
                progress_ctx.request_repaint();
            });
            let _ = tx.send(Event::ApplyDone(
                kind,
                result
                    .map(|report| report.record)
                    .map_err(|error| format!("{error:#}")),
            ));
            ctx.request_repaint();
        });
    }

    fn start_rollback(&mut self, kind: ClientKind) {
        if self.busy.is_some() {
            return;
        }
        let Some(record) = history::record_for(&self.state, kind).cloned() else {
            self.notify(ToastKind::Info, "没有可恢复的汉化安装记录。");
            return;
        };
        self.busy = Some(BusyState {
            title: "正在恢复原版".to_owned(),
            detail: "撤销受管修改并清理工作副本".to_owned(),
            percent: 0.0,
        });
        let tx = self.tx.clone();
        let ctx = self.ctx.clone();
        let root = self.data_root.clone();
        self.log("INFO", &format!("开始恢复 {} 原版", kind.name()));
        std::thread::spawn(move || {
            let progress_tx = tx.clone();
            let progress_ctx = ctx.clone();
            let result = adapter(kind).rollback(&record, &root, &|update| {
                let _ = progress_tx.send(Event::Progress(update));
                progress_ctx.request_repaint();
            });
            let _ = tx.send(Event::RollbackDone(
                kind,
                result.map_err(|error| format!("{error:#}")),
            ));
            ctx.request_repaint();
        });
    }

    fn start_restart(&mut self) {
        if self.busy.is_some() {
            return;
        }
        let Some(client) = self
            .clients
            .iter()
            .find(|client| client.kind == ClientKind::Codex)
            .cloned()
        else {
            self.notify(ToastKind::Info, "未检测到 ChatGPT 桌面版。");
            return;
        };
        self.launch_is_start = !client.is_running();
        self.busy = Some(BusyState {
            title: if self.launch_is_start {
                "正在启动 ChatGPT".to_owned()
            } else {
                "正在重启 ChatGPT".to_owned()
            },
            detail: if self.launch_is_start {
                "正在激活所选版本，请稍候".to_owned()
            } else {
                "关闭旧进程并启动所选版本，请稍候".to_owned()
            },
            percent: 42.0,
        });
        let tx = self.tx.clone();
        let ctx = self.ctx.clone();
        self.log(
            "INFO",
            if client.is_running() {
                "用户确认重启 ChatGPT"
            } else {
                "用户启动 ChatGPT"
            },
        );
        std::thread::spawn(move || {
            let result = crate::platform::restart::restart_chatgpt(&client)
                .map_err(|error| format!("{error:#}"));
            let _ = tx.send(Event::RestartDone(result));
            ctx.request_repaint();
        });
    }

    fn process_events(&mut self) {
        while let Ok(event) = self.rx.try_recv() {
            match event {
                Event::ScanComplete(state, clients) => {
                    self.state = state;
                    self.clients = clients;
                    self.scanning = false;
                    self.scan_count += 1;
                    let scan_lines: Vec<String> = self
                        .clients
                        .iter()
                        .filter(|client| client.installed)
                        .map(|client| {
                            format!(
                                "{} {} · {} · {}",
                                client.kind.name(),
                                client.version,
                                client
                                    .install_kind
                                    .map(|kind| kind.label())
                                    .unwrap_or("未知渠道"),
                                client.support.label()
                            )
                        })
                        .collect();
                    for line in scan_lines {
                        self.push_log("SCAN", &line);
                    }
                    if self.qa_restart_armed && self.qa_restart_report.is_some() {
                        self.qa_restart_armed = false;
                        self.push_log("QA", "自动触发 GUI 重启冒烟");
                        self.start_restart();
                    }
                }
                Event::Progress(update) => {
                    if let Some(busy) = &mut self.busy {
                        busy.title = update.title;
                        busy.detail = update.detail;
                        busy.percent = update.percent;
                    }
                }
                Event::ApplyDone(kind, result) => {
                    self.busy = None;
                    self.state = history::load(&self.data_root);
                    match result {
                        Ok(record) => {
                            self.log("OK", &format!("{} 汉化副本已生成", kind.name()));
                            self.notify(
                                ToastKind::Success,
                                "汉化完成。可在工作台启动汉化版或恢复原版。",
                            );
                            if self.state.settings.launch_after_apply && kind == ClientKind::Codex {
                                let runtime = record.runtime_app_dir.join("ChatGPT.exe");
                                match std::process::Command::new(&runtime)
                                    .current_dir(&record.runtime_app_dir)
                                    .arg("--lang=zh-CN")
                                    .spawn()
                                {
                                    Ok(_) => {
                                        self.log("INFO", "已自动启动 ChatGPT 汉化版");
                                        self.notify(ToastKind::Success, "汉化完成，已启动汉化版。");
                                    }
                                    Err(error) => {
                                        self.log("WARN", &format!("自动启动失败：{error}"));
                                        self.notify(
                                            ToastKind::Info,
                                            "汉化完成，但自动启动失败；请点击“启动汉化版”。",
                                        );
                                    }
                                }
                            }
                        }
                        Err(error) => {
                            self.log("ERROR", &format!("汉化失败：{error}"));
                            self.notify(ToastKind::Error, format!("汉化失败：{error}"));
                        }
                    }
                    self.start_scan();
                }
                Event::RollbackDone(kind, result) => {
                    self.busy = None;
                    self.state = history::load(&self.data_root);
                    match result {
                        Ok(()) => {
                            self.log("OK", &format!("{} 已恢复原版", kind.name()));
                            self.notify(
                                ToastKind::Success,
                                "已恢复原版。欢迎向导标记与语言覆盖已还原。",
                            );
                        }
                        Err(error) => {
                            self.log("ERROR", &format!("恢复失败：{error}"));
                            self.notify(ToastKind::Error, format!("恢复失败：{error}"));
                        }
                    }
                    self.start_scan();
                }
                Event::RestartDone(result) => {
                    self.busy = None;
                    let launch_word = if self.launch_is_start {
                        "启动"
                    } else {
                        "重启"
                    };
                    if let Some(path) = &self.qa_restart_report {
                        let text = match &result {
                            Ok(report) => format!(
                                "ok\nhelper_pid={}\nwas_running={}\nclosed_pids={}\nlaunched={}\npackage_activation={}\n",
                                std::process::id(),
                                report.was_running,
                                report.closed_pids,
                                report.launched.display(),
                                report.used_package_activation
                            ),
                            Err(error) => format!("error\nhelper_pid={}\n{error}\n", std::process::id()),
                        };
                        let _ = std::fs::write(path, text);
                    }
                    match result {
                        Ok(report) => {
                            let action = if report.was_running {
                                "已重启"
                            } else {
                                "已启动"
                            };
                            self.log(
                                "OK",
                                &format!("{action} ChatGPT：{}", report.launched.display()),
                            );
                            let detail = if report.was_running {
                                format!("{action} ChatGPT，界面加载可能需要几秒。")
                            } else {
                                "已启动 ChatGPT，界面加载可能需要几秒。".to_owned()
                            };
                            self.notify(ToastKind::Success, detail);
                        }
                        Err(error) => {
                            self.log("ERROR", &format!("{launch_word} ChatGPT 失败：{error}"));
                            self.notify(ToastKind::Error, format!("{launch_word}失败：{error}"));
                        }
                    }
                    self.start_scan();
                }
                Event::ProviderTestDone(id, report) => {
                    let ok = report.ok;
                    let message = report.message.clone();
                    self.provider_health.insert(
                        id.clone(),
                        ProviderHealth {
                            testing: false,
                            ok,
                            message: message.clone(),
                            latency_ms: report.latency_ms,
                            discovered_models: report.discovered_models,
                        },
                    );
                    let name = self
                        .provider_store
                        .profile(&id)
                        .map(|profile| profile.name.clone())
                        .unwrap_or_else(|| "供应商".to_owned());
                    self.log(
                        if ok { "OK" } else { "WARN" },
                        &format!("连接测试 {name}：{message}"),
                    );
                    self.notify(
                        if ok {
                            ToastKind::Success
                        } else {
                            ToastKind::Info
                        },
                        format!("{name}：{message}"),
                    );
                }
                Event::ModelsFetched(result) => {
                    if let Some(form) = self.provider_form.as_mut() {
                        form.fetching_models = false;
                        match result {
                            Ok(models) => {
                                let count = models.len();
                                form.discovered_models = models;
                                // The fetched list must reflect the API response. Drop old
                                // selections that are neither returned by this API nor
                                // manually added in this session, so a stale default
                                // (for example deepseek-chat) cannot linger as an extra row.
                                let discovered = form.discovered_models.clone();
                                let manual_models = form.manual_models.clone();
                                providers::retain_available_models(
                                    &mut form.models,
                                    &discovered,
                                    &manual_models,
                                );
                                form.display_names.retain(|id, _| {
                                    providers::model_is_available(id, &discovered, &manual_models)
                                });
                                form.selected_model =
                                    form.models.first().cloned().unwrap_or_default();
                                form.fetch_message = Some(if count == 0 {
                                    "接口返回成功，但没有模型 ID；请使用“手动添加模型”".to_owned()
                                } else {
                                    format!("获取成功：{count} 个模型。请在下方勾选需要的模型。")
                                });
                            }
                            Err(error) => {
                                form.fetch_message = Some(error);
                            }
                        }
                    }
                }
                Event::UsageLoaded(snapshot) => {
                    self.usage_loading = false;
                    let rows = snapshot.rows.len();
                    let files = snapshot.files_scanned;
                    self.usage_snapshot = snapshot;
                    self.push_log(
                        "USAGE",
                        &format!("本地用量统计已刷新：{files} 个会话文件，{rows} 条分组"),
                    );
                }
            }
        }
    }

    fn render_toast(&mut self, ctx: &egui::Context) {
        let Some(toast) = self.toast.clone() else {
            return;
        };
        if toast.created.elapsed() > Duration::from_secs(5) {
            self.toast = None;
            return;
        }
        ctx.request_repaint_after(Duration::from_millis(200));
        let color = match toast.kind {
            ToastKind::Success => theme::TEXT,
            ToastKind::Info => theme::TEXT,
            ToastKind::Error => Color32::from_rgb(58, 58, 60),
        };
        egui::Area::new(egui::Id::new("toast-overlay"))
            .order(egui::Order::Foreground)
            .anchor(Align2::RIGHT_BOTTOM, [-28.0, -26.0])
            .interactable(false)
            .show(ctx, |ui| {
                Frame::new()
                    .fill(color)
                    .corner_radius(12)
                    .inner_margin(Margin::symmetric(18, 13))
                    .shadow(egui::Shadow {
                        offset: [0, 6],
                        blur: 24,
                        spread: 0,
                        color: Color32::from_rgba_unmultiplied(0, 0, 0, 55),
                    })
                    .show(ui, |ui| {
                        ui.set_max_width(470.0);
                        ui.label(
                            RichText::new(&toast.text)
                                .font(theme::regular(14.0))
                                .color(Color32::WHITE),
                        );
                    });
            });
    }

    fn render_confirm(&mut self, ctx: &egui::Context) {
        let Some(dialog) = self.confirm.as_ref() else {
            return;
        };
        let action = dialog.action.clone();
        let title = dialog.title.clone();
        let body = dialog.body.clone();
        let confirm_label = dialog.confirm_label.clone();
        let mut decision: Option<bool> = None;
        egui::Window::new(title)
            .id(egui::Id::new("confirm-dialog"))
            .collapsible(false)
            .resizable(false)
            .title_bar(false)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .frame(
                Frame::new()
                    .fill(theme::CARD)
                    .corner_radius(16)
                    .inner_margin(Margin::same(26))
                    .stroke(Stroke::new(1.0_f32, theme::BORDER)),
            )
            .show(ctx, |ui| {
                ui.set_width(388.0);
                ui.label(theme::bold_text("请确认操作", 20.0).color(theme::TEXT));
                ui.add_space(8.0);
                for paragraph in body.split("\n\n") {
                    ui.label(
                        RichText::new(paragraph)
                            .font(theme::regular(13.5))
                            .color(theme::MUTED),
                    );
                    ui.add_space(7.0);
                }
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if ui
                        .add_sized([182.0, 40.0], theme::secondary_button("取消"))
                        .clicked()
                    {
                        decision = Some(false);
                    }
                    if ui
                        .add_sized([182.0, 40.0], theme::primary_button(&confirm_label))
                        .clicked()
                    {
                        decision = Some(true);
                    }
                });
            });
        match decision {
            Some(false) => self.confirm = None,
            Some(true) => {
                self.confirm = None;
                match action {
                    ConfirmAction::Apply(kind) => self.start_apply(kind),
                    ConfirmAction::Rollback(kind) => self.start_rollback(kind),
                    ConfirmAction::Restart => self.start_restart(),
                    ConfirmAction::RestoreProviders => self.restore_providers_now(),
                    ConfirmAction::DeleteProvider(id) => self.delete_provider_now(&id),
                }
            }
            None => {}
        }
    }

    fn render_busy(&self, ctx: &egui::Context) {
        let Some(busy) = &self.busy else {
            return;
        };
        egui::Window::new("正在处理")
            .id(egui::Id::new("busy-dialog"))
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .frame(
                Frame::new()
                    .fill(theme::CARD)
                    .corner_radius(18)
                    .inner_margin(Margin::same(26))
                    .stroke(Stroke::new(1.0_f32, theme::BORDER)),
            )
            .show(ctx, |ui| {
                ui.set_width(418.0);
                ui.horizontal(|ui| {
                    ui.label(theme::bold_text(&busy.title, 18.0).color(theme::TEXT));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("{:.0}%", busy.percent))
                                .font(theme::bold(14.0))
                                .color(theme::ACCENT),
                        );
                    });
                });
                ui.add_space(10.0);
                ui.add(
                    ProgressBar::new(busy.percent / 100.0)
                        .desired_width(418.0)
                        .animate(true)
                        .fill(theme::ACCENT),
                );
                ui.add_space(12.0);
                ui.label(
                    RichText::new(&busy.detail)
                        .font(theme::regular(13.0))
                        .color(theme::MUTED),
                );
                ui.add_space(14.0);
                ui.label(
                    RichText::new(
                        "处理期间请勿关闭工具或启动客户端。首次创建副本约需复制 1.8 GB 文件。",
                    )
                    .font(theme::regular(12.0))
                    .color(theme::FAINT),
                );
            });
    }

    /// Headless-friendly visual regression hook for maintainers. Setting
    /// AI_CLIENT_ZH_SCREENSHOT asks this very process to render one frame to
    /// PNG and exit. It is useful on build machines without desktop capture.
    fn process_screenshot_hook(&mut self, ctx: &egui::Context) {
        let Some(path) = self.screenshot_path.clone() else {
            return;
        };
        self.screenshot_frame += 1;
        ctx.request_repaint();
        if !self.screenshots_requested
            && self.screenshot_frame >= 12
            && !self.scanning
            && !self.usage_loading
            && self.busy.is_none()
        {
            self.screenshots_requested = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
        }
        let captured = ctx.input(|input| {
            input.events.iter().find_map(|event| match event {
                egui::Event::Screenshot { image, .. } => Some(image.clone()),
                _ => None,
            })
        });
        if let Some(image) = captured {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let mut rgba = Vec::with_capacity(image.pixels.len() * 4);
            for pixel in &image.pixels {
                rgba.extend_from_slice(&pixel.to_array());
            }
            let result = (|| -> Result<(), String> {
                let file = std::fs::File::create(&path).map_err(|e| e.to_string())?;
                let mut encoder =
                    png::Encoder::new(file, image.size[0] as u32, image.size[1] as u32);
                encoder.set_color(png::ColorType::Rgba);
                encoder.set_depth(png::BitDepth::Eight);
                let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
                writer.write_image_data(&rgba).map_err(|e| e.to_string())?;
                Ok(())
            })();
            match result {
                Ok(()) => append_log(
                    &self.data_root,
                    "QA",
                    &format!("screenshot saved: {}", path.display()),
                ),
                Err(error) => append_log(
                    &self.data_root,
                    "ERROR",
                    &format!("screenshot failed: {error}"),
                ),
            }
            self.screenshot_path = None;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

impl EframeApp for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.process_events();
        if self.scanning || self.busy.is_some() || self.toast.is_some() {
            ctx.request_repaint_after(Duration::from_millis(90));
        }

        egui::SidePanel::left("navigation")
            .exact_width(224.0)
            .resizable(false)
            .frame(
                Frame::new()
                    .fill(theme::NAVY)
                    .inner_margin(Margin::symmetric(16, 24)),
            )
            .show(ctx, |ui| self.render_sidebar(ui));

        egui::CentralPanel::default()
            .frame(Frame::new().fill(theme::BG).inner_margin(Margin {
                left: 30,
                right: 30,
                top: 26,
                bottom: 22,
            }))
            .show(ctx, |ui| {
                // Keep the page fully coloured while a dialog is open. Action
                // handlers enforce modality; a disabled-ui opacity fade or a
                // full-screen dim painter made the entire application gray.
                if crate::platform::windows::running_at_low_integrity() {
                    Frame::new()
                        .fill(theme::WARN_SOFT)
                        .corner_radius(egui::CornerRadius::same(10))
                        .stroke(Stroke::new(1.0_f32, theme::WARN))
                        .inner_margin(Margin::symmetric(12, 8))
                        .show(ui, |ui| {
                            ui.add(
                                egui::Label::new(
                                    theme::regular_text(
                                        "当前进程被 Windows 以低完整性运行（常见于从受限目录/沙箱启动），无法写入 config.toml 或拉起 ChatGPT。请关闭本工具，把 EXE 复制到普通目录（例如 %LOCALAPPDATA%\\Programs\\ChatGPT汉化助手\\）后双击运行。",
                                        12.0,
                                    )
                                    .color(theme::WARN),
                                )
                                .wrap(),
                            );
                        });
                    ui.add_space(8.0);
                }
                match self.page {
                    Page::Dashboard => self.render_dashboard(ui),
                    Page::Providers => self.render_providers(ui),
                    Page::Usage => self.render_usage(ui),
                    Page::Tutorial => self.render_tutorial(ui),
                    Page::Community => self.render_community(ui),
                    Page::Settings => self.render_settings(ui),
                }
            });

        self.render_toast(ctx);
        self.render_confirm(ctx);
        self.render_provider_form(ctx);
        self.render_busy(ctx);
        self.process_screenshot_hook(ctx);
    }
}

pub fn run() -> eframe::Result<()> {
    let icon = egui::IconData {
        rgba: include_bytes!("../resources/icons/logo-128.rgba").to_vec(),
        width: 128,
        height: 128,
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(APP_NAME)
            .with_inner_size([1180.0, 780.0])
            .with_min_inner_size([1040.0, 700.0])
            .with_icon(icon),
        centered: true,
        ..Default::default()
    };
    eframe::run_native(APP_NAME, options, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, Layout, Margin, RichText, ScrollArea, Sense,
    Stroke, Ui, Vec2,
};
use std::collections::BTreeMap;
use std::sync::mpsc::Sender;

use super::{panel_heading, ClientAction};
use crate::app::{App, ConfirmAction, ConfirmDialog, Event, ToastKind};
use crate::model::ClientKind;
use crate::providers::{
    self, config as provider_config, store as provider_store, ActiveConfig, ModelSpec,
    ProviderProfile,
};
use crate::theme;
use crate::util::{codex_home, now_unix, short_middle};

#[derive(Clone)]
pub struct ProviderHealth {
    pub testing: bool,
    pub ok: bool,
    pub message: String,
    pub latency_ms: u128,
    pub discovered_models: usize,
}

#[derive(Clone)]
pub struct ProviderForm {
    pub editing_id: Option<String>,
    pub name: String,
    pub notes: String,
    pub base_url: String,
    pub api_key: String,
    pub api_format: providers::ApiFormat,
    pub models: Vec<String>,
    /// Model IDs explicitly added through the manual-add dialog this session.
    /// Fetched API results replace old selections that are neither returned by
    /// the API nor listed here.
    pub manual_models: Vec<String>,
    pub manual_model_open: bool,
    pub manual_model_input: String,
    pub manual_model_error: Option<String>,
    pub manual_model_focus: bool,
    pub discovered_models: Vec<String>,
    pub fetching_models: bool,
    pub fetch_message: Option<String>,
    pub display_names: BTreeMap<String, String>,
    pub rename_target: Option<String>,
    pub rename_input: String,
    pub rename_error: Option<String>,
    pub rename_focus: bool,
    /// First model in the list; kept for config.toml compatibility. The form
    /// no longer exposes a default-model chooser.
    pub selected_model: String,
    /// Empty means "omit context_window fields / use client default".
    pub context_window_input: String,
    /// Empty means "omit max_output_tokens".
    pub max_output_tokens_input: String,
    pub reasoning_effort: String,
    pub supports_reasoning: bool,
    pub supports_image_input: bool,
    pub show_key: bool,
    pub preset: usize,
    pub error: Option<String>,
}

/// Presets only fill the display name and Base URL. No model ID is invented:
/// models come from the provider's own `GET /models` response (or a manual add).
const PRESETS: [(&str, &str); 4] = [
    ("自定义", ""),
    ("DeepSeek", "https://api.deepseek.com/v1"),
    ("OpenRouter", "https://openrouter.ai/api/v1"),
    ("硅基流动", "https://api.siliconflow.cn/v1"),
];

impl ProviderForm {
    pub fn new() -> Self {
        Self {
            editing_id: None,
            name: String::new(),
            notes: String::new(),
            base_url: String::new(),
            api_key: String::new(),
            api_format: providers::ApiFormat::Responses,
            models: Vec::new(),
            manual_models: Vec::new(),
            manual_model_open: false,
            manual_model_input: String::new(),
            manual_model_error: None,
            manual_model_focus: false,
            discovered_models: Vec::new(),
            fetching_models: false,
            fetch_message: None,
            display_names: BTreeMap::new(),
            rename_target: None,
            rename_input: String::new(),
            rename_error: None,
            rename_focus: false,
            selected_model: String::new(),
            context_window_input: String::new(),
            max_output_tokens_input: String::new(),
            reasoning_effort: "high".to_owned(),
            supports_reasoning: true,
            supports_image_input: false,
            show_key: false,
            preset: 0,
            error: None,
        }
    }

    pub fn edit(profile: &ProviderProfile) -> Self {
        Self {
            editing_id: Some(profile.id.clone()),
            name: profile.name.clone(),
            notes: profile.notes.clone(),
            base_url: profile.base_url.clone(),
            api_key: String::new(),
            api_format: profile.api_format,
            models: profile
                .models
                .iter()
                .map(|model| model.id.clone())
                .collect(),
            manual_models: Vec::new(),
            manual_model_open: false,
            manual_model_input: String::new(),
            manual_model_error: None,
            manual_model_focus: false,
            discovered_models: Vec::new(),
            fetching_models: false,
            fetch_message: None,
            display_names: profile.display_names.clone(),
            rename_target: None,
            rename_input: String::new(),
            rename_error: None,
            rename_focus: false,
            selected_model: profile.selected_model.clone(),
            context_window_input: if profile.supports_long_context {
                profile.context_window.to_string()
            } else {
                String::new()
            },
            max_output_tokens_input: profile
                .max_output_tokens
                .map(|value| value.to_string())
                .unwrap_or_default(),
            reasoning_effort: profile.reasoning_effort.clone(),
            supports_reasoning: profile.supports_reasoning,
            supports_image_input: profile.supports_image_input,
            show_key: false,
            preset: 0,
            error: None,
        }
    }

    pub(super) fn apply_preset(&mut self) {
        let (name, url) = PRESETS[self.preset.min(PRESETS.len() - 1)];
        if self.preset == 0 {
            return;
        }
        if self.name.trim().is_empty() {
            self.name = name.to_owned();
        }
        self.base_url = url.to_owned();
    }

    pub fn into_profile(
        mut self,
        store: &providers::ProviderStore,
    ) -> Result<ProviderProfile, String> {
        let existing = self
            .editing_id
            .as_deref()
            .and_then(|id| store.profile(id))
            .cloned();
        let ids = providers::parse_models_text(&self.models.join("\n"));
        if ids.is_empty() {
            return Err("至少填写一个模型 ID，请获取模型列表或手动添加".to_owned());
        }
        // No default-model chooser: the first model in the list is always the
        // one written to `model = "..."` in config.toml.
        self.selected_model = ids[0].clone();
        let api_key = if self.api_key.trim().is_empty() {
            existing
                .as_ref()
                .map(|profile| profile.api_key.clone())
                .unwrap_or_default()
        } else {
            self.api_key.trim().to_owned()
        };
        if api_key.is_empty() {
            return Err("请填写 API Key".to_owned());
        }
        let context_window = providers::parse_token_limit(&self.context_window_input)?;
        if let Some(value) = context_window {
            if !(4_096..=4_000_000).contains(&value) {
                return Err("上下文窗口必须在 4096 到 4000000 之间".to_owned());
            }
        }
        let max_output_tokens = providers::parse_token_limit(&self.max_output_tokens_input)?;
        if let Some(value) = max_output_tokens {
            if !(1..=4_000_000).contains(&value) {
                return Err("最大输出 Token 必须在 1 到 4000000 之间".to_owned());
            }
        }
        let mut profile = ProviderProfile {
            id: existing
                .as_ref()
                .map(|profile| profile.id.clone())
                .unwrap_or_else(|| provider_store::generate_id(store, &self.name)),
            name: self.name,
            notes: self.notes,
            base_url: self.base_url,
            api_key,
            api_format: self.api_format,
            models: ids.into_iter().map(|id| ModelSpec { id }).collect(),
            supports_long_context: context_window.is_some(),
            supports_reasoning: self.supports_reasoning,
            supports_image_input: self.supports_image_input,
            selected_model: self.selected_model,
            context_window: context_window.unwrap_or(providers::DEFAULT_CONTEXT_WINDOW),
            max_output_tokens,
            display_names: self.display_names,
            reasoning_effort: self.reasoning_effort,
            created_at: existing
                .as_ref()
                .map(|profile| profile.created_at)
                .unwrap_or_else(now_unix),
            updated_at: now_unix(),
        };
        profile.normalize_and_validate()?;
        Ok(profile)
    }
}

#[derive(Clone)]
enum ProviderAction {
    Add,
    Activate(String),
    Edit(String),
    Delete(String),
    Test(String),
    Restart,
    Restore,
}

fn avatar_color(id: &str) -> Color32 {
    // Monochrome avatar tiles: ink, graphite, and three neutral grays.
    const COLORS: [Color32; 5] = [
        Color32::from_rgb(29, 29, 31),
        Color32::from_rgb(58, 58, 60),
        Color32::from_rgb(72, 72, 74),
        Color32::from_rgb(99, 99, 102),
        Color32::from_rgb(44, 44, 46),
    ];
    let hash = id.bytes().fold(0_u32, |acc, byte| {
        acc.wrapping_mul(33).wrapping_add(byte as u32)
    });
    COLORS[hash as usize % COLORS.len()]
}

fn form_label(ui: &mut Ui, title: &str, hint: &str) {
    ui.label(theme::bold_text(title, 12.5).color(theme::TEXT));
    if !hint.is_empty() {
        ui.label(theme::regular_text(hint, 11.2).color(theme::FAINT));
    }
}

impl App {
    fn provider_config_path(&self) -> std::path::PathBuf {
        codex_home().join("config.toml")
    }

    fn config_summary(&self) -> (Option<String>, Option<String>) {
        match provider_config::inspect_config(&self.provider_config_path()) {
            ActiveConfig::Configured { provider_id, model } => (provider_id, model),
            ActiveConfig::Missing => (None, None),
        }
    }

    pub(crate) fn activate_provider(&mut self, id: &str) {
        let name = self
            .provider_store
            .profile(id)
            .map(|profile| profile.name.clone())
            .unwrap_or_else(|| "供应商".to_owned());
        let config_path = self.provider_config_path();
        match providers::activate_profile(
            &self.data_root,
            &mut self.provider_store,
            id,
            &config_path,
        ) {
            Ok(()) => {
                self.log("PROVIDER", &format!("已切换到供应商：{name}"));
                self.notify(
                    ToastKind::Success,
                    format!("已启用「{name}」。请点击“重启 ChatGPT”让新配置和模型目录生效。"),
                );
            }
            Err(error) => {
                let message = format!("{error:#}");
                self.log("ERROR", &format!("启用供应商失败：{message}"));
                self.notify(ToastKind::Error, format!("启用失败：{message}"));
            }
        }
    }

    pub(crate) fn restore_providers_now(&mut self) {
        let config_path = self.provider_config_path();
        let result =
            providers::restore_baseline(&self.data_root, &mut self.provider_store, &config_path);
        match result {
            Ok(()) => {
                self.log("PROVIDER", "已恢复接入前的模型配置");
                self.notify(
                    ToastKind::Success,
                    "已恢复接入前的模型供应商配置，重启 ChatGPT 后生效。",
                );
            }
            Err(error) => {
                self.log("ERROR", &format!("恢复供应商配置失败：{error:#}"));
                self.notify(ToastKind::Error, format!("恢复失败：{error:#}"));
            }
        }
    }

    pub(crate) fn delete_provider_now(&mut self, id: &str) {
        let name = self
            .provider_store
            .profile(id)
            .map(|profile| profile.name.clone())
            .unwrap_or_else(|| "供应商".to_owned());
        if let Err(error) = provider_store::remove(&mut self.provider_store, id) {
            self.notify(ToastKind::Info, format!("{error:#}"));
            return;
        }
        match provider_store::save(&self.data_root, &self.provider_store) {
            Ok(()) => {
                self.provider_health.remove(id);
                self.log("PROVIDER", &format!("已删除供应商：{name}"));
                self.notify(ToastKind::Success, format!("已删除供应商「{name}」。"));
            }
            Err(error) => {
                self.log("ERROR", &format!("保存供应商删除结果失败：{error:#}"));
                self.notify(ToastKind::Error, format!("保存失败：{error:#}"));
            }
        }
    }

    fn start_provider_test(&mut self, id: &str) {
        let Some(profile) = self.provider_store.profile(id).cloned() else {
            return;
        };
        self.provider_health.insert(
            id.to_owned(),
            ProviderHealth {
                testing: true,
                ok: false,
                message: "正在请求 /models…".to_owned(),
                latency_ms: 0,
                discovered_models: 0,
            },
        );
        self.log("PROVIDER", &format!("测试供应商连接：{}", profile.name));
        let tx = self.tx.clone();
        let ctx = self.ctx.clone();
        let id_owned = id.to_owned();
        std::thread::spawn(move || {
            let report = providers::test_connection(&profile);
            emit_provider_test(&tx, &id_owned, report);
            ctx.request_repaint();
        });
    }

    pub(super) fn save_provider_form(
        &mut self,
        form: ProviderForm,
    ) -> Result<ProviderProfile, String> {
        let profile = form.into_profile(&self.provider_store)?;
        let id = profile.id.clone();
        let was_active = self.provider_store.active_id.as_deref() == Some(id.as_str());
        provider_store::upsert(&mut self.provider_store, profile.clone());
        provider_store::save(&self.data_root, &self.provider_store)
            .map_err(|error| format!("保存供应商失败：{error:#}"))?;
        self.provider_health.remove(&id);
        if was_active {
            let config_path = self.provider_config_path();
            providers::activate_profile(
                &self.data_root,
                &mut self.provider_store,
                &id,
                &config_path,
            )
            .map_err(|error| format!("供应商已保存，但更新当前配置失败：{error:#}"))?;
        }
        Ok(profile)
    }

    pub(crate) fn render_providers(&mut self, ui: &mut Ui) {
        let mut actions: Vec<ProviderAction> = Vec::new();
        let (configured_provider, configured_model) = self.config_summary();
        let managed = configured_provider
            .as_deref()
            .and_then(|id| self.provider_store.profile(id))
            .cloned();
        let baseline_available = self.provider_store.baseline_config.is_some();
        let profiles = self.provider_store.providers.clone();

        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.add_space(24.0);
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        panel_heading(
                            ui,
                            "模型供应商",
                            "为 ChatGPT 桌面版接入第三方 Responses 兼容 API；切换后写入本机 Codex 配置，重启后生效。",
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add(theme::primary_button("＋  添加供应商").min_size(Vec2::new(148.0, 40.0)))
                            .clicked()
                        {
                            actions.push(ProviderAction::Add);
                        }
                    });
                });
                ui.add_space(18.0);

                // Current routing status.
                let (fill, border, title, detail, title_color) = if let Some(profile) = &managed {
                    (
                        theme::ACCENT_SOFT,
                        theme::BORDER,
                        format!("正在使用 · {}", profile.name),
                        format!(
                            "model_provider = custom  ·  model = {}  ·  已写入 config.toml 与 cc-switch-model-catalog.json",
                            configured_model.as_deref().unwrap_or(&profile.selected_model)
                        ),
                        theme::TEXT,
                    )
                } else if configured_provider.is_some() {
                    (
                        theme::WARN_SOFT,
                        theme::BORDER,
                        "当前配置由外部工具管理".to_owned(),
                        format!(
                            "provider = {}  ·  model = {}。启用本工具的供应商前会自动保存接入前快照，之后可恢复。",
                            configured_provider.as_deref().unwrap_or("未设置"),
                            configured_model.as_deref().unwrap_or("未设置")
                        ),
                        theme::WARN,
                    )
                } else {
                    (
                        theme::SOFT,
                        theme::BORDER,
                        "尚未切换到自定义供应商".to_owned(),
                        "添加供应商后点击“启用并切换”。工具不会修改 auth.json，也不会删除你的官方登录态。"
                            .to_owned(),
                        theme::TEXT,
                    )
                };
                egui::Frame::new()
                    .fill(fill)
                    .corner_radius(CornerRadius::same(14))
                    .stroke(Stroke::new(1.0_f32, border))
                    .inner_margin(Margin::symmetric(18, 14))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(theme::bold_text(title, 14.5).color(title_color));
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(detail).font(theme::regular(11.8)).color(theme::MUTED),
                                    )
                                    .wrap(),
                                );
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui
                                    .add(theme::toolbar_button("重启 ChatGPT").min_size(Vec2::new(124.0, 34.0)))
                                    .clicked()
                                {
                                    actions.push(ProviderAction::Restart);
                                }
                                if baseline_available
                                    && ui
                                        .add(theme::secondary_button("恢复接入前配置").min_size(Vec2::new(140.0, 34.0)))
                                        .clicked()
                                {
                                    actions.push(ProviderAction::Restore);
                                }
                            });
                        });
                    });
                ui.add_space(14.0);

                if profiles.is_empty() {
                    egui::Frame::new()
                        .fill(theme::CARD)
                        .corner_radius(CornerRadius::same(16))
                        .stroke(Stroke::new(1.0_f32, theme::BORDER))
                        .inner_margin(Margin::same(34))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.vertical_centered(|ui| {
                                let (rect, _) = ui.allocate_exact_size(Vec2::new(58.0, 58.0), Sense::hover());
                                ui.painter().circle_filled(rect.center(), 29.0, theme::ACCENT_SOFT);
                                ui.painter().text(
                                    rect.center(),
                                    Align2::CENTER_CENTER,
                                    "+",
                                    theme::bold(28.0),
                                    theme::ACCENT,
                                );
                                ui.add_space(10.0);
                                ui.label(theme::bold_text("还没有自定义模型供应商", 18.0).color(theme::TEXT));
                                ui.add_space(4.0);
                                ui.add(
                                    egui::Label::new(
                                        RichText::new("支持 DeepSeek、OpenRouter、硅基流动或其他兼容 OpenAI Responses API 的网关。模型请求直接由 ChatGPT 客户端发往你填写的地址，本工具不中转对话。")
                                            .font(theme::regular(13.0))
                                            .color(theme::MUTED),
                                    )
                                    .wrap(),
                                );
                                ui.add_space(14.0);
                                if ui
                                    .add(theme::primary_button("添加第一个供应商").min_size(Vec2::new(190.0, 40.0)))
                                    .clicked()
                                {
                                    actions.push(ProviderAction::Add);
                                }
                            });
                        });
                } else {
                    for profile in &profiles {
                        let active = managed.as_ref().is_some_and(|item| item.id == profile.id);
                        let health = self.provider_health.get(&profile.id).cloned();
                        theme::flat_frame().show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                let (rect, _) = ui.allocate_exact_size(Vec2::new(42.0, 42.0), Sense::hover());
                                ui.painter().rect_filled(rect, CornerRadius::same(12), avatar_color(&profile.id));
                                let initial = profile
                                    .name
                                    .chars()
                                    .find(|ch| ch.is_alphanumeric())
                                    .map(|ch| ch.to_uppercase().collect::<String>())
                                    .unwrap_or_else(|| "AI".to_owned());
                                ui.painter().text(rect.center(), Align2::CENTER_CENTER, initial, theme::bold(16.0), Color32::WHITE);
                                ui.vertical(|ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(theme::bold_text(&profile.name, 16.0).color(theme::TEXT));
                                        if active {
                                            theme::pill(ui, "使用中", theme::SUCCESS_SOFT, theme::SUCCESS);
                                        }
                        theme::pill(ui, profile.api_format.label(), theme::SOFT, theme::MUTED);
                                    });
                                    ui.label(
                                        RichText::new(short_middle(&profile.base_url, 76))
                                            .font(egui::FontId::new(11.0, egui::FontFamily::Monospace))
                                            .color(theme::MUTED),
                                    );
                                });
                            });
                            ui.add_space(10.0);
                            ui.horizontal_wrapped(|ui| {
                                for model in profile.models.iter().take(4) {
                                    theme::pill(ui, &model.id, theme::SOFT, theme::MUTED);
                                }
                                if profile.models.len() > 4 {
                                    ui.label(theme::regular_text(format!("+{} 个模型", profile.models.len() - 4), 11.5).color(theme::MUTED));
                                }
                                let context = if profile.supports_long_context {
                                    format!("{}K 长上下文", profile.context_window / 1000)
                                } else {
                                    "客户端默认上下文".to_owned()
                                };
                                let capabilities = format!(
                                    "{} 个模型  ·  {}  ·  {}  ·  {}",
                                    profile.models.len(),
                                    context,
                                    if profile.supports_reasoning { "拓展思考" } else { "不启用思考" },
                                    if profile.supports_image_input { "图片输入" } else { "纯文本" }
                                );
                                ui.label(
                                    RichText::new(capabilities)
                                        .font(theme::regular(11.5))
                                        .color(theme::MUTED),
                                );
                            });
                            ui.add_space(5.0);
                            if !profile.notes.is_empty() {
                                ui.label(
                                    RichText::new(format!("备注：{}", profile.notes))
                                        .font(theme::regular(11.5))
                                        .color(theme::MUTED),
                                );
                            }
                            if let Some(health) = health {
                                ui.add_space(6.0);
                                if health.testing {
                                    ui.horizontal(|ui| {
                                        ui.spinner();
                                        ui.label(theme::regular_text(&health.message, 12.0).color(theme::MUTED));
                                    });
                                } else {
                                    let color = if health.ok { theme::SUCCESS } else { theme::WARN };
                                    let latency = if health.latency_ms > 0 {
                                        format!("  ·  {} ms", health.latency_ms)
                                    } else {
                                        String::new()
                                    };
                                    ui.label(
                                        RichText::new(format!("●  {}{}", health.message, latency))
                                            .font(theme::regular(12.0))
                                            .color(color),
                                    );
                                }
                            }
                            ui.add_space(11.0);
                            ui.horizontal_wrapped(|ui| {
                                if active {
                                    let _ = ui.add_enabled(false, theme::primary_button("✓  使用中"));
                                } else if ui.add(theme::primary_button("启用并切换")).clicked() {
                                    actions.push(ProviderAction::Activate(profile.id.clone()));
                                }
                                if ui.add(theme::secondary_button("测试连接")).clicked() {
                                    actions.push(ProviderAction::Test(profile.id.clone()));
                                }
                                if ui.add(theme::secondary_button("编辑")).clicked() {
                                    actions.push(ProviderAction::Edit(profile.id.clone()));
                                }
                                if !active && ui.add(theme::text_button("删除", theme::DANGER)).clicked() {
                                    actions.push(ProviderAction::Delete(profile.id.clone()));
                                }
                            });
                        });
                        ui.add_space(11.0);
                    }
                }
                ui.add_space(8.0);
                ui.label(
                    RichText::new("说明：API Key 只保存在本机 providers.json 与 config.toml 的 [model_providers.custom]，不会上传到本工具服务器。原生启用仅支持 OpenAI Responses；Chat Completions 可保存资料并获取模型，但需要兼容转换层才能使用。")
                        .font(theme::regular(11.5))
                        .color(theme::FAINT),
                );
                ui.add_space(22.0);
            });

        for action in actions {
            if self.busy.is_some() || self.confirm.is_some() || self.provider_form.is_some() {
                continue;
            }
            match action {
                ProviderAction::Add => self.provider_form = Some(ProviderForm::new()),
                ProviderAction::Edit(id) => {
                    if let Some(profile) = self.provider_store.profile(&id) {
                        self.provider_form = Some(ProviderForm::edit(profile));
                    }
                }
                ProviderAction::Activate(id) => self.activate_provider(&id),
                ProviderAction::Test(id) => self.start_provider_test(&id),
                ProviderAction::Delete(id) => {
                    if self.provider_store.active_id.as_deref() == Some(id.as_str()) {
                        self.notify(
                            ToastKind::Info,
                            "使用中的供应商请先恢复接入前配置，再删除。",
                        );
                    } else if let Some(profile) = self.provider_store.profile(&id) {
                        self.confirm = Some(ConfirmDialog {
                            action: ConfirmAction::DeleteProvider(id.clone()),
                            title: "删除供应商？".to_owned(),
                            body: format!("将从本工具删除供应商「{}」及其保存的 API Key。\n\n不会影响当前已经写入 config.toml 的外部配置；若它正在使用中，请先恢复接入前配置。", profile.name),
                            confirm_label: "删除".to_owned(),
                        });
                    }
                }
                ProviderAction::Restore => {
                    if baseline_available {
                        self.confirm = Some(ConfirmDialog {
                            action: ConfirmAction::RestoreProviders,
                            title: "恢复接入前的模型配置？".to_owned(),
                            body: "将还原首次接管前的 model_provider、model、model_catalog_json、[model_providers.custom] 与 cc-switch-model-catalog.json。\n\n你在接管期间新增的其他配置会保留；供应商资料和 API Key 仍保存在供应商列表中。需要重启 ChatGPT 生效。".to_owned(),
                            confirm_label: "恢复配置".to_owned(),
                        });
                    }
                }
                ProviderAction::Restart => {
                    self.handle_client_action(ClientAction::Restart(ClientKind::Codex))
                }
            }
        }
    }

    pub(crate) fn render_provider_form(&mut self, ctx: &egui::Context) {
        super::provider_form::render(self, ctx);
    }
}

pub fn emit_provider_test(tx: &Sender<Event>, id: &str, report: providers::ConnectionReport) {
    let _ = tx.send(Event::ProviderTestDone(id.to_owned(), report));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_fill_url_but_never_inject_a_default_model() {
        for (preset, (name, url)) in PRESETS.iter().enumerate().skip(1) {
            let mut form = ProviderForm::new();
            form.preset = preset;
            form.apply_preset();
            assert_eq!(form.base_url, *url);
            assert!(!form.base_url.is_empty());
            assert!(
                form.models.is_empty(),
                "preset {} must not add a hard-coded model",
                name
            );
            assert!(form.selected_model.is_empty());
        }
        let mut custom = ProviderForm::new();
        custom.preset = 0;
        custom.apply_preset();
        assert!(custom.base_url.is_empty());
        assert!(custom.models.is_empty());
    }

    #[test]
    fn form_token_limits_are_optional_and_custom_names_are_saved() {
        let store = providers::ProviderStore::default();
        let mut form = ProviderForm::new();
        form.name = "测试供应商".to_owned();
        form.base_url = "https://api.example.com/v1".to_owned();
        form.api_key = "sk-unit-test".to_owned();
        form.models = vec!["m1".to_owned(), "m2".to_owned()];

        // Empty token boxes mean "omit": no long-context flag, no max output.
        let profile = form.clone().into_profile(&store).unwrap();
        assert!(!profile.supports_long_context);
        assert_eq!(profile.max_output_tokens, None);
        assert!(profile.display_names.is_empty());

        let mut filled = form.clone();
        filled.context_window_input = "128k".to_owned();
        filled.max_output_tokens_input = "32000".to_owned();
        filled
            .display_names
            .insert("m1".to_owned(), "主模型".to_owned());
        filled
            .display_names
            .insert("unknown".to_owned(), "忽略".to_owned());
        let profile = filled.into_profile(&store).unwrap();
        assert!(profile.supports_long_context);
        assert_eq!(profile.context_window, 128_000);
        assert_eq!(profile.max_output_tokens, Some(32_000));
        assert_eq!(
            profile.display_names.get("m1").map(String::as_str),
            Some("主模型")
        );
        assert!(!profile.display_names.contains_key("unknown"));

        let mut bad = form.clone();
        bad.context_window_input = "12x".to_owned();
        assert!(bad.into_profile(&store).is_err());
    }
}

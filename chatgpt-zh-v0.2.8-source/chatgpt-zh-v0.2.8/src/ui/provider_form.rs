use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, CursorIcon, Frame, Layout, Margin, Painter, Rect,
    RichText, ScrollArea, Sense, Stroke, StrokeKind, Ui, Vec2,
};

use super::providers::ProviderForm;
use crate::app::{App, Event, ToastKind};
use crate::providers::{self, ApiFormat, ModelSpec};
use crate::theme;

fn label_compact(ui: &mut Ui, title: &str, hint: &str) {
    let response = ui.label(theme::bold_text(title, 12.5).color(theme::TEXT));
    if !hint.is_empty() {
        response.on_hover_text(hint);
    }
}

fn remove_model(form: &mut ProviderForm, index: usize) {
    if index >= form.models.len() {
        return;
    }
    let removed = form.models.remove(index);
    if form.selected_model == removed {
        form.selected_model = form.models.first().cloned().unwrap_or_default();
    }
}

fn add_manual_model(form: &mut ProviderForm) {
    let id = form.manual_model_input.trim().to_owned();
    let spec = ModelSpec { id: id.clone() };
    if let Err(error) = spec.validate() {
        form.manual_model_error = Some(error);
    } else if form.models.iter().any(|item| item == &id) {
        form.manual_model_error = Some(format!("模型已在列表中：{id}"));
    } else if form.models.len() >= 64 {
        form.manual_model_error = Some("单个供应商最多配置 64 个模型".to_owned());
    } else {
        form.manual_models.push(id.clone());
        form.models.push(id);
        form.selected_model = form.models.first().cloned().unwrap_or_default();
        form.manual_model_input.clear();
        form.manual_model_error = None;
        form.manual_model_open = false;
    }
}

fn style_scrollbars(ui: &mut Ui) {
    let spacing = &mut ui.style_mut().spacing;
    spacing.scroll.floating = false;
    spacing.scroll.bar_width = 8.0;
    spacing.scroll.bar_inner_margin = 4.0;
    spacing.scroll.bar_outer_margin = 2.0;
    // Solid bars otherwise paint the handle with the inactive widget fill,
    // which is the same near-white as the list background. Foreground color
    // uses the inactive fg stroke (MUTED), so the rounded thumb is visible.
    spacing.scroll.foreground_color = true;
}

/// Paints a rounded 16px checkbox. Checked: teal fill + white tick;
/// unchecked: white fill with a soft rounded border.
fn paint_rounded_check(painter: &Painter, rect: Rect, checked: bool, hovered: bool) {
    let radius = CornerRadius::same(5);
    if checked {
        painter.rect_filled(rect, radius, theme::TEXT);
        let tick = Stroke::new(2.0_f32, Color32::WHITE);
        let left = rect.left_center();
        painter.line_segment(
            [left + Vec2::new(3.6, 0.2), left + Vec2::new(6.7, 3.3)],
            tick,
        );
        painter.line_segment(
            [left + Vec2::new(6.7, 3.3), left + Vec2::new(12.1, -3.0)],
            tick,
        );
    } else {
        painter.rect_filled(rect, radius, Color32::WHITE);
        let border = if hovered {
            theme::TEXT
        } else {
            Color32::from_rgb(174, 174, 178)
        };
        painter.rect_stroke(
            rect,
            radius,
            Stroke::new(1.2_f32, border),
            StrokeKind::Inside,
        );
    }
}

/// Compact rounded checkbox with a clickable label, used for the capability
/// switches.
fn rounded_check(ui: &mut Ui, checked: &mut bool, label: &str) -> egui::Response {
    let font = theme::bold(12.5);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font, theme::TEXT);
    let desired = Vec2::new(16.0 + 8.0 + galley.size().x, 24.0);
    let (rect, response) = ui.allocate_exact_size(desired, Sense::click());
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    if response.clicked() {
        *checked = !*checked;
    }
    let box_rect = Rect::from_min_size(
        egui::pos2(rect.left(), rect.center().y - 8.0),
        Vec2::splat(16.0),
    );
    paint_rounded_check(ui.painter(), box_rect, *checked, response.hovered());
    ui.painter().galley(
        egui::pos2(
            box_rect.right() + 8.0,
            rect.center().y - galley.size().y / 2.0,
        ),
        galley,
        theme::TEXT,
    );
    response
}

/// One API model row: rounded checkbox, monospace model ID, and a right-side
/// custom-display-name button. Clicking the row toggles selection; clicking
/// the right button opens the rename dialog.
fn model_row(ui: &mut Ui, form: &mut ProviderForm, id: &str) {
    let row_height = 24.0;
    let full_width = ui.available_width();
    let (rect, row_hover) =
        ui.allocate_exact_size(Vec2::new(full_width, row_height), Sense::hover());
    let hovered = row_hover.hovered();
    if hovered {
        ui.painter().rect_filled(
            rect,
            CornerRadius::same(7),
            Color32::from_rgb(242, 242, 247),
        );
    }
    let checked = form.models.iter().any(|item| item == id);
    let box_rect = Rect::from_min_size(
        egui::pos2(rect.left() + 2.0, rect.center().y - 8.0),
        Vec2::splat(16.0),
    );
    paint_rounded_check(ui.painter(), box_rect, checked, hovered);

    let (button_label, button_color, button_width, hover_hint, has_custom) =
        match form.display_names.get(id).map(|name| name.trim()) {
            Some(name) if !name.is_empty() => (
                crate::util::short_middle(name, 10),
                theme::ACCENT_DARK,
                156.0,
                format!("显示名称：{name}（点击修改）"),
                true,
            ),
            _ => (
                "自定义名称".to_owned(),
                theme::MUTED,
                96.0,
                "点击为这个模型设置显示名称".to_owned(),
                false,
            ),
        };
    let button_rect = Rect::from_min_size(
        egui::pos2(rect.right() - button_width - 2.0, rect.center().y - 12.0),
        Vec2::new(button_width, 24.0),
    );
    // The toggle target stops before the rename button so the two click
    // regions never overlap: clicking the right-side name button must never
    // also toggle the model's checkbox.
    let toggle_rect = Rect::from_min_max(
        rect.min,
        egui::pos2(
            (button_rect.left() - 2.0).max(rect.left() + 20.0),
            rect.max.y,
        ),
    );
    let toggle_response = ui
        .interact(
            toggle_rect,
            ui.id().with(("model-toggle", id)),
            Sense::click(),
        )
        .on_hover_cursor(CursorIcon::PointingHand);
    let text_left = box_rect.right() + 8.0;
    let max_text_width = (button_rect.left() - text_left - 4.0).max(32.0);
    let font = egui::FontId::new(13.5, egui::FontFamily::Monospace);
    let full_width_text = ui
        .painter()
        .layout_no_wrap(id.to_owned(), font.clone(), theme::TEXT)
        .size()
        .x;
    let label = if full_width_text > max_text_width {
        let max_chars = ((max_text_width / 8.4).floor() as usize).max(8);
        crate::util::short_middle(id, max_chars)
    } else {
        id.to_owned()
    };
    ui.painter().text(
        egui::pos2(text_left, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        font,
        theme::TEXT,
    );
    // Register the right-side name button directly instead of `ui.put`:
    // `put` advances the parent layout cursor and would add a second row of
    // height to every model entry. Painting it here keeps the row at 24px.
    let button_response = ui
        .interact(
            button_rect,
            ui.id().with(("model-rename", id)),
            Sense::click(),
        )
        .on_hover_cursor(CursorIcon::PointingHand);
    if button_response.hovered() {
        ui.painter().rect_filled(
            button_rect,
            CornerRadius::same(12),
            if has_custom {
                Color32::from_rgb(224, 224, 229)
            } else {
                Color32::from_rgb(242, 242, 247)
            },
        );
    } else if has_custom {
        ui.painter().rect_filled(
            button_rect,
            CornerRadius::same(12),
            Color32::from_rgb(232, 232, 237),
        );
    }
    ui.painter().text(
        button_rect.center(),
        Align2::CENTER_CENTER,
        &button_label,
        theme::bold(12.5),
        button_color,
    );
    let button_response = button_response.on_hover_text(hover_hint);
    if button_response.clicked() {
        form.rename_target = Some(id.to_owned());
        form.rename_input = form.display_names.get(id).cloned().unwrap_or_default();
        form.rename_error = None;
        form.rename_focus = true;
        return;
    }
    if toggle_response.clicked() {
        if checked {
            if let Some(index) = form.models.iter().position(|item| item == id) {
                remove_model(form, index);
            }
        } else if form.models.len() >= 64 {
            form.error = Some("单个供应商最多配置 64 个模型".to_owned());
        } else if !form.models.iter().any(|item| item == id) {
            form.models.push(id.to_owned());
            form.selected_model = form.models.first().cloned().unwrap_or_default();
        }
    }
}

/// Renders the provider editor. The surrounding application deliberately stays
/// fully coloured and is blocked logically by App action guards, never by a
/// full-screen dim painter or egui's disabled-opacity fade.
pub(super) fn render(app: &mut App, ctx: &egui::Context) {
    let Some(mut form) = app.provider_form.take() else {
        return;
    };
    let title = if form.editing_id.is_some() {
        "编辑模型供应商"
    } else {
        "添加模型供应商"
    };
    let mut save = false;
    let mut cancel = false;
    let mut start_fetch = false;
    let discovered = form.discovered_models.clone();
    egui::Window::new(title)
        .id(egui::Id::new("provider-form"))
        .title_bar(false)
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .frame(
            Frame::new()
                .fill(theme::CARD)
                .corner_radius(18)
                .inner_margin(Margin::same(24))
                .stroke(Stroke::new(1.0_f32, theme::BORDER)),
        )
        .show(ctx, |ui| {
            ui.set_width(660.0);
            ui.label(theme::bold_text(title, 20.0).color(theme::TEXT));
            ui.add_space(6.0);
            style_scrollbars(ui);
            ScrollArea::vertical()
                .id_salt("provider-form-scroll")
                .max_height(650.0)
                .show(ui, |ui| {
                    if form.editing_id.is_none() {
                        ui.horizontal(|ui| {
                            ui.label(theme::bold_text("快速模板", 12.5).color(theme::TEXT));
                            let before = form.preset;
                            egui::ComboBox::from_id_salt("provider-preset")
                                .selected_text(PRESET_NAMES[form.preset])
                                .show_ui(ui, |ui| {
                                    for (index, name) in PRESET_NAMES.iter().enumerate() {
                                        ui.selectable_value(&mut form.preset, index, *name);
                                    }
                                });
                            if before != form.preset {
                                form.apply_preset();
                            }
                        });
                        ui.add_space(4.0);
                    }

                    // Name and notes share one row.
                    ui.horizontal_top(|ui| {
                        let gap = 10.0;
                        let total = ui.available_width();
                        let name_width = (total * 0.42).round().max(150.0);
                        let notes_width = (total - name_width - gap).max(160.0);
                        ui.allocate_ui_with_layout(
                            Vec2::new(name_width, 0.0),
                            Layout::top_down(Align::LEFT),
                            |ui| {
                                ui.set_width(name_width);
                                label_compact(
                                    ui,
                                    "名称 *",
                                    "用于在应用内识别，例如 DeepSeek、公司中转站；最多 40 个字符",
                                );
                                ui.add_sized(
                                    [name_width, 36.0],
                                    egui::TextEdit::singleline(&mut form.name)
                                        .hint_text("例如 DeepSeek"),
                                );
                            },
                        );
                        ui.add_space(gap);
                        ui.allocate_ui_with_layout(
                            Vec2::new(notes_width, 0.0),
                            Layout::top_down(Align::LEFT),
                            |ui| {
                                ui.set_width(notes_width);
                                label_compact(ui, "备注", "可选，最多 160 个字符；例如套餐、用途或余额提醒");
                                ui.add_sized(
                                    [notes_width, 36.0],
                                    egui::TextEdit::singleline(&mut form.notes)
                                        .hint_text("可选，例如：团队共享 · 月结"),
                                );
                            },
                        );
                    });
                    ui.add_space(6.0);

                    label_compact(
                        ui,
                        "Base URL / 接口地址 *",
                        "必须为 HTTPS（本机回环地址除外）；例如 https://api.example.com/v1，不要包含查询参数或内嵌账号密码",
                    );
                    ui.add_sized(
                        [ui.available_width(), 36.0],
                        egui::TextEdit::singleline(&mut form.base_url)
                            .hint_text("https://api.example.com/v1")
                            .font(egui::TextStyle::Monospace),
                    );
                    ui.add_space(6.0);

                    // API format and API key share one row.
                    ui.horizontal_top(|ui| {
                        let gap = 12.0;
                        let total = ui.available_width();
                        let format_width = 250.0_f32.min(total * 0.42);
                        let key_width = (total - format_width - gap).max(220.0);
                        ui.allocate_ui_with_layout(
                            Vec2::new(format_width, 0.0),
                            Layout::top_down(Align::LEFT),
                            |ui| {
                                ui.set_width(format_width);
                                label_compact(
                                    ui,
                                    "接口格式 *",
                                    "接口格式随供应商保存；模型获取始终使用 GET /models",
                                );
                                egui::ComboBox::from_id_salt("provider-api-format")
                                    .width(format_width - 4.0)
                                    .selected_text(form.api_format.label())
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(
                                            &mut form.api_format,
                                            ApiFormat::Responses,
                                            "OpenAI Responses（原生可直接启用）",
                                        );
                                        ui.selectable_value(
                                            &mut form.api_format,
                                            ApiFormat::ChatCompletions,
                                            "OpenAI Chat Completions（保存资料，需转换层）",
                                        );
                                    });
                            },
                        );
                        ui.add_space(gap);
                        ui.allocate_ui_with_layout(
                            Vec2::new(key_width, 0.0),
                            Layout::top_down(Align::LEFT),
                            |ui| {
                                ui.set_width(key_width);
                                label_compact(
                                    ui,
                                    if form.editing_id.is_some() {
                                        "API Key（留空则保留已保存的密钥）"
                                    } else {
                                        "API Key *"
                                    },
                                    "只保存在本机用户目录；不会写入日志或发送给本工具。获取模型列表会直接请求你填写的地址。",
                                );
                                ui.horizontal(|ui| {
                                    let toggle_width = 62.0;
                                    let field_width = (key_width - toggle_width - 6.0).max(120.0);
                                    ui.add_sized(
                                        [field_width, 36.0],
                                        egui::TextEdit::singleline(&mut form.api_key)
                                            .hint_text(if form.editing_id.is_some() {
                                                "••••••••  留空保持不变"
                                            } else {
                                                "sk-…"
                                            })
                                            .password(!form.show_key),
                                    );
                                    if ui
                                        .add(
                                            theme::secondary_button(if form.show_key {
                                                "隐藏"
                                            } else {
                                                "显示"
                                            })
                                            .min_size(Vec2::new(toggle_width, 36.0)),
                                        )
                                        .clicked()
                                    {
                                        form.show_key = !form.show_key;
                                    }
                                });
                            },
                        );
                    });
                    if form.api_format == ApiFormat::ChatCompletions {
                        ui.add(
                            egui::Label::new(
                                RichText::new(
                                    "Chat Completions：可保存资料、获取模型并测试连接；启用时本工具会提示需要兼容转换层，不会写入无法工作的配置。",
                                )
                                .font(theme::regular(11.3))
                                .color(theme::ACCENT_DARK),
                            )
                            .wrap(),
                        );
                    }
                    ui.add_space(6.0);

                    // Fetch models and manual add sit on the same row.
                    ui.horizontal(|ui| {
                        let clicked = ui
                            .add_enabled(
                                !form.fetching_models,
                                theme::secondary_button(if form.fetching_models {
                                    "正在获取模型…"
                                } else {
                                    "获取模型列表"
                                }),
                            )
                            .on_hover_text("使用上方填写的 Base URL 与 API Key 请求 GET /models")
                            .clicked();
                        if clicked {
                            start_fetch = true;
                        }
                        if ui
                            .add(theme::secondary_button("＋ 手动添加模型"))
                            .on_hover_text("点击后在弹窗中输入模型 ID")
                            .clicked()
                        {
                            form.manual_model_open = true;
                            form.manual_model_input.clear();
                            form.manual_model_error = None;
                            form.manual_model_focus = true;
                        }
                        if form.fetching_models {
                            ui.spinner();
                        }
                    });
                    if let Some(message) = &form.fetch_message {
                        ui.add(
                            egui::Label::new(
                                theme::regular_text(message, 11.5).color(
                                    if message.starts_with("获取成功") {
                                        theme::SUCCESS
                                    } else {
                                        theme::ACCENT_DARK
                                    },
                                ),
                            )
                            .wrap(),
                        );
                    }
                    ui.add_space(6.0);

                    // Before a fetch (editing a saved provider) every saved
                    // selection is shown. A successful fetch has already
                    // dropped stale selections, so anything not returned by
                    // the API at this point was manually added (or kept from
                    // this edit session) and belongs after the API models.
                    let manual_only: Vec<String> = form
                        .models
                        .iter()
                        .filter(|id| !discovered.contains(id))
                        .cloned()
                        .collect();
                    let mut shown: Vec<String> = discovered.clone();
                    shown.extend(manual_only.iter().cloned());

                    if shown.is_empty() {
                        ui.label(
                            theme::regular_text(
                                "点击“获取模型列表”从 API 载入模型，或使用“手动添加模型”。",
                                12.0,
                            )
                            .color(theme::MUTED),
                        );
                    } else {
                        let all_selected = shown.iter().all(|id| form.models.contains(id));
                        ui.horizontal(|ui| {
                            let header = if discovered.is_empty() {
                                format!("手动添加的模型 · {} 个", shown.len())
                            } else if manual_only.is_empty() {
                                format!("接口返回 {} 个模型", discovered.len())
                            } else {
                                format!(
                                    "接口返回 {} 个模型 · 手动 {}",
                                    discovered.len(),
                                    manual_only.len()
                                )
                            };
                            ui.label(theme::regular_text(header, 12.5).color(theme::TEXT));
                            ui.add_space(4.0);
                            if ui
                                .add(
                                    theme::text_button(
                                        if all_selected { "取消全选" } else { "全选模型" },
                                        theme::ACCENT_DARK,
                                    )
                                    .min_size(Vec2::new(0.0, 26.0)),
                                )
                                .clicked()
                            {
                                if all_selected {
                                    form.models.clear();
                                    form.selected_model = String::new();
                                    form.error = None;
                                } else {
                                    let mut overflow = false;
                                    for id in &shown {
                                        if !form.models.contains(id) {
                                            if form.models.len() >= 64 {
                                                overflow = true;
                                                break;
                                            }
                                            form.models.push(id.clone());
                                        }
                                    }
                                    form.selected_model =
                                        form.models.first().cloned().unwrap_or_default();
                                    form.error = overflow.then(|| {
                                        "单个供应商最多配置 64 个模型，已添加前面的模型"
                                            .to_owned()
                                    });
                                }
                            }
                            ui.add_space(6.0);
                            ui.label(
                                theme::regular_text(format!("已选 {} / 64", form.models.len()), 11.5)
                                    .color(theme::MUTED),
                            )
                            .on_hover_text("第一个模型会写入 config.toml 的 model 字段");
                        });
                        Frame::new()
                            .fill(theme::SOFT)
                            .corner_radius(CornerRadius::same(12))
                            .inner_margin(Margin::symmetric(10, 8))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                style_scrollbars(ui);
                                ScrollArea::vertical()
                                    .id_salt("provider-model-options")
                                    // Six 24px rows with 3px gaps = 159px.
                                    .max_height(162.0)
                                    .scroll_bar_visibility(
                                        egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded,
                                    )
                                    .show(ui, |ui| {
                                        ui.spacing_mut().item_spacing.y = 3.0;
                                        for id in &shown {
                                            model_row(ui, &mut form, id);
                                        }
                                    });
                            });
                    }
                    ui.add_space(8.0);

                    // Context window and max output token share one row; the
                    // checkboxes are gone: an empty box means "use default".
                    ui.horizontal_top(|ui| {
                        let gap = 12.0;
                        let total = ui.available_width();
                        let column_width = ((total - gap) / 2.0).max(180.0);
                        ui.allocate_ui_with_layout(
                            Vec2::new(column_width, 0.0),
                            Layout::top_down(Align::LEFT),
                            |ui| {
                                ui.set_width(column_width);
                                label_compact(
                                    ui,
                                    "上下文窗口（Token）",
                                    "留空则由客户端使用默认值；填写后写入 context_window，支持 128k / 1.5M 写法",
                                );
                                ui.add_sized(
                                    [column_width, 36.0],
                                    egui::TextEdit::singleline(&mut form.context_window_input)
                                        .hint_text("例如128000")
                                        .font(egui::TextStyle::Monospace),
                                );
                            },
                        );
                        ui.add_space(gap);
                        ui.allocate_ui_with_layout(
                            Vec2::new(column_width, 0.0),
                            Layout::top_down(Align::LEFT),
                            |ui| {
                                ui.set_width(column_width);
                                label_compact(
                                    ui,
                                    "最大输出 Token",
                                    "留空则不设置；写入模型目录的 max_output_tokens，支持 32k 写法",
                                );
                                ui.add_sized(
                                    [column_width, 36.0],
                                    egui::TextEdit::singleline(&mut form.max_output_tokens_input)
                                        .hint_text("例如32000")
                                        .font(egui::TextStyle::Monospace),
                                );
                            },
                        );
                    });
                    ui.add_space(8.0);

                    // Reasoning and image input sit side by side.
                    ui.horizontal(|ui| {
                        rounded_check(ui, &mut form.supports_reasoning, "拓展思考").on_hover_text(
                            "开启后声明思考能力与推理摘要；关闭时只声明 none",
                        );
                        if form.supports_reasoning {
                            if form.reasoning_effort == "none" {
                                form.reasoning_effort = "high".to_owned();
                            }
                            egui::ComboBox::from_id_salt("provider-reasoning")
                                .width(74.0)
                                .selected_text(&form.reasoning_effort)
                                .show_ui(ui, |ui| {
                                    for level in
                                        ["minimal", "low", "medium", "high", "xhigh", "max"]
                                    {
                                        ui.selectable_value(
                                            &mut form.reasoning_effort,
                                            level.to_owned(),
                                            level,
                                        );
                                    }
                                });
                        }
                        ui.add_space(26.0);
                        rounded_check(ui, &mut form.supports_image_input, "图片输入")
                            .on_hover_text("开启后 input_modalities 写入 [\"text\",\"image\"]；关闭时只写 [\"text\"]");
                    });
                    ui.add_space(6.0);

                    if let Some(error) = &form.error {
                        Frame::new()
                            .fill(theme::DANGER_SOFT)
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(Margin::symmetric(10, 7))
                            .show(ui, |ui| {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(error)
                                            .font(theme::regular(12.0))
                                            .color(theme::DANGER),
                                    )
                                    .wrap(),
                                );
                            });
                    }
                });
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if ui
                    .add_sized([150.0, 40.0], theme::primary_button("保存供应商"))
                    .clicked()
                {
                    save = true;
                }
                if ui
                    .add_sized([100.0, 40.0], theme::secondary_button("取消"))
                    .clicked()
                {
                    cancel = true;
                }
                ui.label(
                    theme::regular_text("不写入单价或费用；用量页仅统计 Token", 11.2)
                        .color(theme::FAINT),
                );
            });
        });

    // Per-model display-name dialog. Opens from the right-side button of a row.
    if let Some(target) = form.rename_target.clone() {
        let mut pending: Option<Option<String>> = None;
        egui::Window::new("模型显示名称")
            .id(egui::Id::new("provider-model-rename"))
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, [0.0, 40.0])
            .order(egui::Order::Foreground)
            .frame(
                Frame::new()
                    .fill(theme::CARD)
                    .corner_radius(16)
                    .inner_margin(Margin::same(20))
                    .stroke(Stroke::new(1.0_f32, theme::BORDER)),
            )
            .show(ctx, |ui| {
                ui.set_width(420.0);
                ui.label(theme::bold_text("自定义模型显示名称", 17.0).color(theme::TEXT));
                ui.add_space(3.0);
                ui.label(
                    theme::regular_text(format!("模型 ID：{target}"), 11.5).color(theme::MUTED),
                );
                ui.add_space(8.0);
                let input = ui.add_sized(
                    [ui.available_width(), 36.0],
                    egui::TextEdit::singleline(&mut form.rename_input)
                        .hint_text("例如 DeepSeek Chat（留空恢复为模型 ID）")
                        .font(egui::TextStyle::Monospace),
                );
                if form.rename_focus {
                    input.request_focus();
                    form.rename_focus = false;
                }
                let enter =
                    input.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
                if let Some(error) = &form.rename_error {
                    ui.add_space(5.0);
                    ui.add(
                        egui::Label::new(
                            RichText::new(error)
                                .font(theme::regular(11.8))
                                .color(theme::DANGER),
                        )
                        .wrap(),
                    );
                }
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if ui
                        .add_sized([84.0, 34.0], theme::primary_button("保存"))
                        .clicked()
                    {
                        pending = Some(Some(form.rename_input.clone()));
                    }
                    if ui
                        .add_sized([96.0, 34.0], theme::secondary_button("清除名称"))
                        .clicked()
                    {
                        pending = Some(Some(String::new()));
                    }
                    if ui
                        .add_sized([70.0, 34.0], theme::secondary_button("取消"))
                        .clicked()
                    {
                        pending = Some(None);
                    }
                });
                if enter {
                    pending = Some(Some(form.rename_input.clone()));
                }
            });
        if let Some(action) = pending {
            match action {
                Some(text) => {
                    let name = text.trim().to_owned();
                    if name.chars().count() > 60 || name.chars().any(char::is_control) {
                        form.rename_error =
                            Some("显示名称最多 60 个字符，且不能包含控制字符".to_owned());
                    } else {
                        if name.is_empty() {
                            form.display_names.remove(&target);
                        } else {
                            form.display_names.insert(target.clone(), name);
                        }
                        form.rename_target = None;
                        form.rename_error = None;
                    }
                }
                None => {
                    form.rename_target = None;
                    form.rename_error = None;
                }
            }
        }
    }

    // Manual model ID dialog: only exists after clicking the add button.
    if form.manual_model_open {
        let mut add = false;
        let mut close = false;
        egui::Window::new("手动添加模型")
            .id(egui::Id::new("provider-manual-model"))
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, [0.0, 40.0])
            .order(egui::Order::Foreground)
            .frame(
                Frame::new()
                    .fill(theme::CARD)
                    .corner_radius(16)
                    .inner_margin(Margin::same(20))
                    .stroke(Stroke::new(1.0_f32, theme::BORDER)),
            )
            .show(ctx, |ui| {
                ui.set_width(390.0);
                ui.label(theme::bold_text("手动添加模型", 17.0).color(theme::TEXT));
                ui.add_space(3.0);
                ui.label(
                    theme::regular_text("输入模型 ID（取自接口返回的模型列表）", 11.5)
                        .color(theme::MUTED),
                );
                ui.add_space(8.0);
                let input = ui.add_sized(
                    [ui.available_width(), 36.0],
                    egui::TextEdit::singleline(&mut form.manual_model_input)
                        .hint_text("模型 ID")
                        .font(egui::TextStyle::Monospace),
                );
                if form.manual_model_focus {
                    input.request_focus();
                    form.manual_model_focus = false;
                }
                let enter =
                    input.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
                if let Some(error) = &form.manual_model_error {
                    ui.add_space(5.0);
                    ui.add(
                        egui::Label::new(
                            RichText::new(error)
                                .font(theme::regular(11.8))
                                .color(theme::DANGER),
                        )
                        .wrap(),
                    );
                }
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if ui
                        .add_sized([92.0, 34.0], theme::primary_button("添加"))
                        .clicked()
                    {
                        add = true;
                    }
                    if ui
                        .add_sized([72.0, 34.0], theme::secondary_button("取消"))
                        .clicked()
                    {
                        close = true;
                    }
                });
                if enter {
                    add = true;
                }
            });
        if add {
            add_manual_model(&mut form);
        } else if close {
            form.manual_model_open = false;
            form.manual_model_error = None;
        }
    }

    if save {
        match app.save_provider_form(form.clone()) {
            Ok(profile) => {
                let was_active =
                    app.provider_store.active_id.as_deref() == Some(profile.id.as_str());
                app.log("PROVIDER", &format!("已保存供应商：{}", profile.name));
                app.notify(
                    ToastKind::Success,
                    if was_active {
                        "已保存并更新当前配置，重启 ChatGPT 后生效。"
                    } else {
                        "供应商已保存，可点击“启用并切换”。"
                    },
                );
            }
            Err(error) => {
                form.error = Some(error);
                app.provider_form = Some(form);
            }
        }
    } else if !cancel {
        if start_fetch {
            let base_url = form.base_url.trim().to_owned();
            let api_key = if form.api_key.trim().is_empty() {
                form.editing_id
                    .as_ref()
                    .and_then(|id| app.provider_store.profile(id))
                    .map(|profile| profile.api_key.clone())
                    .unwrap_or_default()
            } else {
                form.api_key.trim().to_owned()
            };
            match providers::normalize_base_url(&base_url) {
                Err(error) => {
                    form.fetch_message = Some(error);
                    form.error = None;
                }
                Ok(_) if api_key.is_empty() => {
                    form.fetch_message = Some("请先填写 API Key，再获取模型列表".to_owned());
                }
                Ok(_) => {
                    form.fetching_models = true;
                    form.fetch_message = Some("正在请求 /models…".to_owned());
                    let tx = app.tx.clone();
                    let ctx = ctx.clone();
                    std::thread::spawn(move || {
                        let result = providers::discover_models(&base_url, &api_key, 512);
                        let _ = tx.send(Event::ModelsFetched(result));
                        ctx.request_repaint();
                    });
                }
            }
        }
        app.provider_form = Some(form);
    }
}

const PRESETS: [(&str, &str); 4] = [
    ("自定义", ""),
    ("DeepSeek", "https://api.deepseek.com/v1"),
    ("OpenRouter", "https://openrouter.ai/api/v1"),
    ("硅基流动", "https://api.siliconflow.cn/v1"),
];
const PRESET_NAMES: [&str; 4] = ["自定义", "DeepSeek", "OpenRouter", "硅基流动"];

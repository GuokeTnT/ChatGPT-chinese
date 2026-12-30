use std::collections::HashMap;

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, Layout, Margin, RichText, ScrollArea, Sense,
    Stroke, Ui, Vec2,
};

use super::panel_heading;
use crate::app::App;
use crate::theme;
use crate::usage::UsageTotals;

fn resolve_provider_name(store: &crate::providers::ProviderStore, raw: &str) -> String {
    if let Some(profile) = store.profile(raw) {
        return profile.name.clone();
    }
    // The live config uses the CC Switch route id "custom" for every
    // third-party provider, so rollout rows record "custom" rather than our
    // own provider id. Attribute those rows to the enabled provider.
    if raw == "custom" {
        if let Some(profile) = store.active_id.as_deref().and_then(|id| store.profile(id)) {
            return profile.name.clone();
        }
        if store.providers.len() == 1 {
            return store.providers[0].name.clone();
        }
        return "当前接入的供应商".to_owned();
    }
    match raw {
        "openai" => "OpenAI 官方".to_owned(),
        "unknown" | "" => "未记录供应商".to_owned(),
        other => format!("外部 / {other}"),
    }
}

fn format_count(value: u64) -> String {
    let text = value.to_string();
    let mut out = String::new();
    for (index, ch) in text.chars().enumerate() {
        if index > 0 && (text.len() - index) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

fn compact_count(value: u64) -> String {
    if value >= 1_000_000 {
        format!("{:.1}M", value as f64 / 1_000_000.0)
    } else if value >= 1_000 {
        format!("{:.1}K", value as f64 / 1_000.0)
    } else {
        value.to_string()
    }
}

fn metric_card(ui: &mut Ui, title: &str, value: &str, hint: &str, accent: bool) {
    egui::Frame::new()
        .fill(if accent { theme::TEXT } else { theme::CARD })
        .corner_radius(CornerRadius::same(14))
        .stroke(Stroke::new(
            1.0_f32,
            if accent { theme::TEXT } else { theme::BORDER },
        ))
        .inner_margin(Margin::symmetric(16, 14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(theme::regular_text(title, 11.5).color(if accent {
                Color32::from_rgb(209, 209, 214)
            } else {
                theme::MUTED
            }));
            ui.add_space(4.0);
            ui.label(theme::bold_text(value, 22.0).color(if accent {
                Color32::WHITE
            } else {
                theme::TEXT
            }));
            ui.add_space(2.0);
            ui.label(theme::regular_text(hint, 10.5).color(if accent {
                Color32::from_rgb(174, 174, 178)
            } else {
                theme::FAINT
            }));
        });
}

impl App {
    fn provider_display_name(&self, raw: &str) -> String {
        resolve_provider_name(&self.provider_store, raw)
    }

    pub(crate) fn render_usage(&mut self, ui: &mut Ui) {
        let mut refresh = self.usage_snapshot.generated_at == 0 && !self.usage_loading;
        let totals = self.usage_snapshot.totals(self.usage_range);
        let rows: Vec<crate::usage::UsageRow> = self
            .usage_snapshot
            .selected(self.usage_range)
            .into_iter()
            .cloned()
            .collect();
        let cache_ratio = if totals.input_tokens > 0 {
            totals.cached_input_tokens as f64 / totals.input_tokens as f64 * 100.0
        } else {
            0.0
        };
        let average_tokens = totals
            .total_tokens()
            .checked_div(totals.requests)
            .map(compact_count)
            .unwrap_or_else(|| "0".to_owned());

        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.add_space(24.0);
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        panel_heading(
                            ui,
                            "用量统计",
                            "从本机 Codex 会话记录汇总请求数与 Token 用量。数据只在本机读取，不上传。",
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if self.usage_loading {
                            ui.spinner();
                            ui.label(theme::regular_text("正在读取本地会话…", 12.0).color(theme::MUTED));
                        } else if ui
                            .add(theme::toolbar_button("刷新统计"))
                            .on_hover_text("重新扫描本机 Codex 会话记录")
                            .clicked()
                        {
                            refresh = true;
                        }
                    });
                });
                ui.add_space(18.0);

                ui.horizontal(|ui| {
                    let ranges: [(Option<u32>, &str); 4] = [
                        (None, "全部"),
                        (Some(1), "今天"),
                        (Some(7), "近 7 天"),
                        (Some(30), "近 30 天"),
                    ];
                    for (value, label) in ranges {
                        let selected = self.usage_range == value;
                        let button = if selected {
                            theme::primary_button(label).min_size(Vec2::new(80.0, 32.0))
                        } else {
                            theme::secondary_button(label).min_size(Vec2::new(80.0, 32.0))
                        };
                        if ui.add(button).clicked() {
                            self.usage_range = value;
                        }
                    }
                    ui.add_space(8.0);
                    ui.label(
                        theme::regular_text(
                            format!(
                                "已扫描 {} 个会话文件 · 共 {} 条按日记录",
                                self.usage_snapshot.files_scanned,
                                self.usage_snapshot.rows.len()
                            ),
                            11.5,
                        )
                        .color(theme::FAINT),
                    );
                });
                ui.add_space(14.0);

                ui.columns(4, |columns| {
                    metric_card(
                        &mut columns[0],
                        "总 Token",
                        &compact_count(totals.total_tokens()),
                        &format!("输入 {} · 输出 {}", format_count(totals.input_tokens), format_count(totals.output_tokens)),
                        true,
                    );
                    metric_card(
                        &mut columns[1],
                        "请求数",
                        &format_count(totals.requests),
                        "按累计用量增量估算",
                        false,
                    );
                    metric_card(
                        &mut columns[2],
                        "缓存读取",
                        &compact_count(totals.cached_input_tokens),
                        &format!("占输入 {:.1}%", cache_ratio),
                        false,
                    );
                    metric_card(
                        &mut columns[3],
                        "平均每次请求",
                        &average_tokens,
                        "输入 + 输出 Token / 请求",
                        false,
                    );
                });
                ui.add_space(14.0);

                if self.usage_snapshot.has_data() {
                    let daily = self.usage_snapshot.daily(self.usage_range);
                    let recent: Vec<_> = daily.iter().rev().take(14).rev().collect();
                    egui::Frame::new()
                        .fill(theme::CARD)
                        .corner_radius(CornerRadius::same(16))
                        .stroke(Stroke::new(1.0_f32, theme::BORDER))
                        .inner_margin(Margin::same(20))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(theme::bold_text("每日 Token 用量", 15.0).color(theme::TEXT));
                            ui.label(theme::regular_text("最多显示当前筛选范围内的最近 14 个有记录的日期", 11.3).color(theme::FAINT));
                            ui.add_space(8.0);
                            let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 168.0), Sense::hover());
                            let painter = ui.painter_at(rect);
                            painter.rect_filled(rect, CornerRadius::same(10), theme::SOFT);
                            let max_value = recent.iter().map(|(_, value)| value.total_tokens()).max().unwrap_or(1).max(1);
                            let count = recent.len().max(1);
                            let gap = 10.0_f32;
                            let side = 16.0_f32;
                            let bar_width = ((rect.width() - side * 2.0 - gap * (count.saturating_sub(1)) as f32) / count as f32).clamp(8.0, 56.0);
                            let total_width = bar_width * count as f32 + gap * (count.saturating_sub(1)) as f32;
                            let start_x = rect.left() + (rect.width() - total_width) / 2.0;
                            let base_y = rect.bottom() - 30.0;
                            let max_height = 104.0_f32;
                            for (index, (date, value)) in recent.iter().enumerate() {
                                let tokens = value.total_tokens();
                                let height = if tokens == 0 { 2.0 } else { (tokens as f32 / max_value as f32 * max_height).max(5.0) };
                                let x = start_x + index as f32 * (bar_width + gap);
                                let bar = egui::Rect::from_min_max(
                                    egui::pos2(x, base_y - height),
                                    egui::pos2(x + bar_width, base_y),
                                );
                                painter.rect_filled(bar, CornerRadius::same(4), theme::TEXT);
                                painter.text(
                                    egui::pos2(x + bar_width / 2.0, base_y - height - 9.0),
                                    Align2::CENTER_CENTER,
                                    compact_count(tokens),
                                    theme::bold(9.5),
                                    theme::TEXT,
                                );
                                painter.text(
                                    egui::pos2(x + bar_width / 2.0, base_y + 14.0),
                                    Align2::CENTER_CENTER,
                                    date.get(5..).unwrap_or(date),
                                    theme::regular(9.5),
                                    theme::MUTED,
                                );
                            }
                        });
                    ui.add_space(14.0);

                    let mut grouped: HashMap<(String, String), UsageTotals> = HashMap::new();
                    for row in &rows {
                        grouped
                            .entry((row.provider_id.clone(), row.model.clone()))
                            .or_default()
                            .add(&row.totals);
                    }
                    let mut grouped: Vec<_> = grouped.into_iter().collect();
                    grouped.sort_by(|a, b| b.1.total_tokens().cmp(&a.1.total_tokens()).then_with(|| a.0.cmp(&b.0)));
                    egui::Frame::new()
                        .fill(theme::CARD)
                        .corner_radius(CornerRadius::same(16))
                        .stroke(Stroke::new(1.0_f32, theme::BORDER))
                        .inner_margin(Margin::same(20))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(theme::bold_text("按供应商与模型", 15.0).color(theme::TEXT));
                            ui.add_space(8.0);
                            egui::Grid::new("usage-breakdown")
                                .num_columns(6)
                                .striped(true)
                                .spacing([14.0, 9.0])
                                .show(ui, |ui| {
                                    for header in ["供应商", "模型", "请求", "输入 Token", "缓存读", "输出 Token"] {
                                        ui.label(theme::bold_text(header, 11.3).color(theme::MUTED));
                                    }
                                    ui.end_row();
                                    for ((provider_id, model), totals) in &grouped {
                                        ui.label(theme::regular_text(self.provider_display_name(provider_id), 12.2).color(theme::TEXT));
                                        ui.label(
                                            RichText::new(crate::util::short_middle(model, 30))
                                                .font(egui::FontId::new(11.2, egui::FontFamily::Monospace))
                                                .color(theme::TEXT),
                                        );
                                        ui.label(theme::regular_text(format_count(totals.requests), 12.0).color(theme::MUTED));
                                        ui.label(theme::regular_text(format_count(totals.input_tokens), 12.0).color(theme::MUTED));
                                        ui.label(theme::regular_text(format_count(totals.cached_input_tokens), 12.0).color(theme::MUTED));
                                        ui.label(theme::regular_text(format_count(totals.output_tokens), 12.0).color(theme::MUTED));
                                        ui.end_row();
                                    }
                                });
                        });
                } else {
                    egui::Frame::new()
                        .fill(theme::CARD)
                        .corner_radius(CornerRadius::same(16))
                        .stroke(Stroke::new(1.0_f32, theme::BORDER))
                        .inner_margin(Margin::same(30))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.vertical_centered(|ui| {
                                if self.usage_loading {
                                    ui.spinner();
                                    ui.add_space(8.0);
                                    ui.label(theme::regular_text("正在读取 Codex 本地会话记录…", 13.0).color(theme::MUTED));
                                } else {
                                    ui.label(theme::bold_text("还没有可统计的 Codex 会话用量", 17.0).color(theme::TEXT));
                                    ui.add_space(5.0);
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new("在本工具的供应商页启用模型并重启 ChatGPT 后，正常发起对话，再回到这里点击“刷新统计”。数据来自本机 ~/.codex/sessions 下的 rollout JSONL 文件。")
                                                .font(theme::regular(12.8))
                                                .color(theme::MUTED),
                                        )
                                        .wrap(),
                                    );
                                    ui.add_space(10.0);
                                    ui.label(
                                        RichText::new(crate::usage::default_sessions_root().display().to_string())
                                            .font(egui::FontId::new(11.0, egui::FontFamily::Monospace))
                                            .color(theme::FAINT),
                                    );
                                    ui.add_space(10.0);
                                    if ui.add(theme::primary_button("重新扫描会话文件").min_size(Vec2::new(178.0, 38.0))).clicked() {
                                        refresh = true;
                                    }
                                }
                            });
                        });
                }
                ui.add_space(12.0);
                ui.label(
                    RichText::new("口径说明：请求数为累计 Token 计数发生增量的次数；输入 Token 包含缓存读取。只展示本地记录的请求数与 Token，不记录、不估算费用，也不代表供应商账单。仅解析未压缩的本地会话；其他工具或账号的用量不计入。")
                        .font(theme::regular(11.3))
                        .color(theme::FAINT),
                );
                ui.add_space(20.0);
            });
        if self.usage_snapshot.unreadable_files > 0 {
            // This is an informational badge only; scanning will retry on refresh.
        }
        if refresh {
            self.refresh_usage();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::providers::ProviderStore;

    fn store(active: Option<&str>, providers: &[(&str, &str)]) -> ProviderStore {
        let items: Vec<serde_json::Value> = providers
            .iter()
            .map(|(id, name)| {
                serde_json::json!({
                    "id": id,
                    "name": name,
                    "base_url": "https://api.example.com/v1",
                    "api_key": "sk-unit-test-never-real",
                    "models": [{"id": "demo-model"}],
                })
            })
            .collect();
        serde_json::from_value(serde_json::json!({
            "schema_version": 3,
            "providers": items,
            "active_id": active,
        }))
        .unwrap()
    }

    #[test]
    fn custom_usage_rows_resolve_to_provider_name() {
        let active = store(Some("cz_demo"), &[("cz_demo", "公司中转站")]);
        assert_eq!(resolve_provider_name(&active, "custom"), "公司中转站");
        assert_eq!(resolve_provider_name(&active, "cz_demo"), "公司中转站");

        // A store that has not recorded an active id but contains exactly one
        // provider still resolves legacy "custom" rows to that provider's name.
        let single = store(None, &[("cz_only", "唯一供应商")]);
        assert_eq!(resolve_provider_name(&single, "custom"), "唯一供应商");

        let multiple = store(None, &[("cz_a", "甲"), ("cz_b", "乙")]);
        assert_eq!(
            resolve_provider_name(&multiple, "custom"),
            "当前接入的供应商"
        );
        assert_eq!(resolve_provider_name(&multiple, "openai"), "OpenAI 官方");
        assert_eq!(resolve_provider_name(&multiple, "unknown"), "未记录供应商");
        assert_eq!(resolve_provider_name(&multiple, "cz_b"), "乙");
    }
}

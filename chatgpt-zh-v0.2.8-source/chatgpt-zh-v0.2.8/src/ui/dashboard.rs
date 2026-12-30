use eframe::egui::{
    self, Align, Color32, CornerRadius, CursorIcon, Layout, Margin, RichText, ScrollArea, Sense,
    Stroke, Ui, Vec2,
};

use super::ClientAction;
use crate::app::{App, Page, ToastKind};
use crate::model::{ClientInfo, ClientKind};
use crate::theme;
use crate::ui::client_card::render_client_card;

pub(super) fn toggle_switch(ui: &mut Ui, value: &mut bool) -> bool {
    let desired = Vec2::new(44.0, 24.0);
    let (rect, response) = ui.allocate_exact_size(desired, Sense::click());
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    let changed = response.clicked();
    if changed {
        *value = !*value;
    }
    let on = *value;
    let track = if on {
        theme::TEXT
    } else {
        Color32::from_rgb(209, 209, 214)
    };
    ui.painter()
        .rect_filled(rect, CornerRadius::same(12), track);
    let knob_x = if on {
        rect.right() - 12.0
    } else {
        rect.left() + 12.0
    };
    ui.painter()
        .circle_filled(egui::pos2(knob_x, rect.center().y), 8.2, Color32::WHITE);
    changed
}

impl App {
    pub(crate) fn render_dashboard(&mut self, ui: &mut Ui) {
        let mut actions: Vec<ClientAction> = Vec::new();
        let mut start_scan = false;
        let mut goto: Option<Page> = None;
        let mut save_settings = false;

        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.add_space(24.0);
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(theme::bold_text("工作台", 29.0).color(theme::TEXT));
                        ui.add_space(3.0);
                        ui.label(
                            RichText::new("让官方客户端说中文，同时保留随时回到原版的权利。")
                                .font(theme::regular(13.5))
                                .color(theme::MUTED),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if self.scanning {
                            ui.spinner();
                            ui.label(
                                RichText::new("正在检测…")
                                    .font(theme::regular(12.5))
                                    .color(theme::MUTED),
                            );
                        } else if ui
                            .add(theme::toolbar_button("重新检测"))
                            .on_hover_text("重新扫描已安装的 ChatGPT 与运行状态")
                            .clicked()
                        {
                            start_scan = true;
                        }
                    });
                });
                ui.add_space(22.0);

                let client = self
                    .clients
                    .iter()
                    .find(|client| client.kind == ClientKind::Codex)
                    .cloned()
                    .unwrap_or_else(|| ClientInfo::empty(ClientKind::Codex));
                if let Some(action) = render_client_card(ui, &client) {
                    actions.push(action);
                }
                ui.add_space(18.0);

                // Enhancement options.
                egui::Frame::new()
                    .fill(theme::CARD)
                    .corner_radius(CornerRadius::same(14))
                    .stroke(Stroke::new(1.0_f32, theme::BORDER))
                    .inner_margin(Margin::same(22))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        theme::bold_text("直达对话窗口", 16.0).color(theme::TEXT),
                                    );
                                    ui.add_space(4.0);
                                    theme::pill(
                                        ui,
                                        "实验性",
                                        theme::SOFT,
                                        theme::MUTED,
                                    );
                                });
                                ui.add_space(3.0);
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(
                                            "首次应用 Codex 汉化时，预置本地欢迎向导的完成标记，跳过重复的初始引导，直接进入对话界面。不会绕过登录、账号或服务端校验。",
                                        )
                                        .font(theme::regular(12.5))
                                        .color(theme::MUTED),
                                    )
                                    .wrap(),
                                );
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if toggle_switch(ui, &mut self.state.settings.skip_onboarding) {
                                    save_settings = true;
                                }
                            });
                        });
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new("仅对已适配的 Codex 版本生效 · 可在“恢复原版”时自动撤销")
                                .font(theme::regular(11.5))
                                .color(theme::FAINT),
                        );
                    });

                ui.add_space(14.0);
                egui::Frame::new()
                    .fill(theme::CARD)
                    .corner_radius(CornerRadius::same(14))
                    .stroke(Stroke::new(1.0_f32, theme::BORDER))
                    .inner_margin(Margin::symmetric(22, 18))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(
                                    theme::bold_text("第一次使用？", 14.5).color(theme::TEXT),
                                );
                                ui.add_space(1.0);
                                ui.label(
                                    RichText::new("三分钟了解检测、汉化、启动与恢复，以及版本更新后该怎么办。")
                                        .font(theme::regular(12.0))
                                        .color(theme::MUTED),
                                );
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui
                                    .add(theme::text_button("加入交流群  →", theme::ACCENT_DARK))
                                    .clicked()
                                {
                                    goto = Some(Page::Community);
                                }
                                if ui
                                    .add(theme::text_button("查看教程  →", theme::ACCENT_DARK))
                                    .clicked()
                                {
                                    goto = Some(Page::Tutorial);
                                }
                            });
                        });
                    });

                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(16.0, 18.0), Sense::hover());
                    ui.painter().circle_filled(
                        rect.center(),
                        4.0,
                        theme::TEXT,
                    );
                    ui.label(
                        RichText::new("安全边界：原版客户端目录保持只读；补丁只作用于用户目录中的独立副本。")
                            .font(theme::regular(11.8))
                            .color(theme::MUTED),
                    );
                });
                ui.add_space(18.0);
            });

        if save_settings {
            self.save_settings();
        }
        if let Some(page) = goto {
            self.page = page;
        }
        if start_scan {
            self.start_scan();
        }
        for action in actions {
            self.handle_client_action(action);
        }
    }

    pub fn save_settings(&mut self) {
        if let Err(error) = crate::core::history::save(&self.data_root, &self.state) {
            self.notify(ToastKind::Error, format!("保存设置失败：{error}"));
        } else {
            self.push_log("SETTINGS", "偏好设置已保存");
        }
    }
}

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, Layout, Margin, RichText, ScrollArea, Sense, Ui,
    Vec2,
};

use super::dashboard::toggle_switch;
use super::panel_heading;
use crate::app::{App, Page, ToastKind};
use crate::model::{APP_NAME, APP_VERSION, REPOSITORY_URL};
use crate::theme;
use crate::util::{open_folder, short_middle};

impl App {
    pub(crate) fn render_settings(&mut self, ui: &mut Ui) {
        let mut save = false;
        let mut scan = false;
        let mut open_data = false;
        let mut goto_tutorial = false;
        let mut goto_community = false;
        let mut copy_logs = false;
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.add_space(24.0);
                panel_heading(
                    ui,
                    "设置与诊断",
                    "启动偏好、本地数据位置和最近活动。工具默认只在本机运行。",
                );
                ui.add_space(20.0);

                theme::flat_frame().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(theme::bold_text("启动与增强", 15.5).color(theme::TEXT));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(theme::bold_text("汉化完成后自动启动汉化版", 13.5).color(theme::TEXT));
                            ui.label(
                                RichText::new("省去再点一次“启动”的步骤；默认关闭，避免在你不注意时弹出客户端。")
                                    .font(theme::regular(12.0))
                                    .color(theme::MUTED),
                            );
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if toggle_switch(ui, &mut self.state.settings.launch_after_apply) {
                                save = true;
                            }
                        });
                    });
                    ui.add_space(12.0);
                    ui.separator();
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                ui.label(theme::bold_text("预置欢迎向导完成标记", 13.5).color(theme::TEXT));
                                theme::pill(ui, "实验性", theme::WARN_SOFT, theme::WARN);
                            });
                            ui.label(
                                RichText::new("在首次应用 Codex 汉化时一并写入。不会改变登录状态，也不能跳过账号或服务端校验。")
                                    .font(theme::regular(12.0))
                                    .color(theme::MUTED),
                            );
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if toggle_switch(ui, &mut self.state.settings.skip_onboarding) {
                                save = true;
                            }
                        });
                    });
                });

                ui.add_space(14.0);
                theme::flat_frame().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(theme::bold_text("本地数据与诊断", 15.5).color(theme::TEXT));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            theme::pill(
                                ui,
                                "仅保存在本机",
                                theme::SOFT,
                                theme::MUTED,
                            );
                        });
                    });
                    ui.add_space(7.0);
                    ui.label(
                        RichText::new(short_middle(&self.data_root.display().to_string(), 82))
                            .font(egui::FontId::new(11.5, egui::FontFamily::Monospace))
                            .color(theme::MUTED),
                    );
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if ui
                            .add_sized([166.0, 38.0], theme::secondary_button("打开应用数据目录"))
                            .clicked()
                        {
                            open_data = true;
                        }
                        if ui
                            .add_sized([124.0, 38.0], theme::secondary_button("重新检测"))
                            .clicked()
                        {
                            scan = true;
                        }
                        if ui
                            .add_sized([124.0, 38.0], theme::secondary_button("复制运行日志"))
                            .clicked()
                        {
                            copy_logs = true;
                        }
                    });
                    ui.add_space(12.0);
                    egui::Frame::new()
                        .fill(theme::SOFT)
                        .corner_radius(CornerRadius::same(12))
                        .stroke(egui::Stroke::new(1.0_f32, theme::BORDER))
                        .inner_margin(Margin::same(14))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            if self.logs.is_empty() {
                                ui.label(
                                    RichText::new("暂无运行日志")
                                        .font(egui::FontId::new(11.5, egui::FontFamily::Monospace))
                                        .color(theme::MUTED),
                                );
                            } else {
                                for item in self.logs.iter().rev().take(8) {
                                    let color = match item.level {
                                        "ERROR" => theme::TEXT,
                                        "OK" => theme::TEXT,
                                        "SCAN" | "SETTINGS" => theme::MUTED,
                                        _ => theme::MUTED,
                                    };
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new(format!("{:<8}", item.level))
                                                .font(egui::FontId::new(10.5, egui::FontFamily::Monospace))
                                                .color(color),
                                        );
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(&item.text)
                                                    .font(egui::FontId::new(11.2, egui::FontFamily::Monospace))
                                                    .color(theme::TEXT),
                                            )
                                            .truncate(),
                                        );
                                    });
                                }
                            }
                        });
                });

                ui.add_space(14.0);
                theme::flat_frame().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let (rect, _) = ui.allocate_exact_size(Vec2::new(38.0, 38.0), Sense::hover());
                        ui.painter().rect_filled(rect, CornerRadius::same(10), theme::TEXT);
                        ui.painter().text(
                            rect.center(),
                            Align2::CENTER_CENTER,
                            "中",
                            theme::bold(17.0),
                            Color32::WHITE,
                        );
                        ui.add_space(4.0);
                        ui.vertical(|ui| {
                            ui.label(theme::bold_text(format!("{APP_NAME}  v{APP_VERSION}"), 15.0).color(theme::TEXT));
                            ui.label(
                                RichText::new("ChatGPT Desktop Localization & Model Provider Toolkit · MIT License · 非官方开源项目")
                                    .font(theme::regular(11.5))
                                    .color(theme::MUTED),
                            );
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.add(theme::text_button("交流群  →", theme::ACCENT_DARK)).clicked() {
                                goto_community = true;
                            }
                            if ui.add(theme::text_button("使用教程  →", theme::ACCENT_DARK)).clicked() {
                                goto_tutorial = true;
                            }
                        });
                    });
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(format!("项目主页：{REPOSITORY_URL}"))
                            .font(egui::FontId::new(10.5, egui::FontFamily::Monospace))
                            .color(theme::FAINT),
                    );
                });
                ui.add_space(20.0);
            });

        if save {
            self.save_settings();
            self.notify(ToastKind::Success, "设置已保存。");
        }
        if scan {
            self.start_scan();
        }
        if open_data {
            if let Err(error) = open_folder(&self.data_root) {
                self.notify(ToastKind::Error, format!("{error:#}"));
            }
        }
        if copy_logs {
            let text = self
                .logs
                .iter()
                .map(|item| format!("[{}] {}", item.level, item.text))
                .collect::<Vec<_>>()
                .join("\n");
            ui.ctx().copy_text(text);
            self.notify(ToastKind::Success, "运行日志已复制到剪贴板。");
        }
        if goto_tutorial {
            self.page = Page::Tutorial;
        }
        if goto_community {
            self.page = Page::Community;
        }
    }
}

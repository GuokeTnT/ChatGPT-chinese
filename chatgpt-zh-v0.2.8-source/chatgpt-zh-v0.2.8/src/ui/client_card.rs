use eframe::egui::{self, Align, Align2, Color32, CornerRadius, Layout, RichText, Sense, Ui, Vec2};

use super::ClientAction;
use crate::model::{ClientInfo, ClientKind, SupportLevel};
use crate::theme;
use crate::util::short_middle;

fn status_colors(client: &ClientInfo) -> (Color32, Color32) {
    if client.patched {
        return (theme::SUCCESS_SOFT, theme::SUCCESS);
    }
    match client.support {
        SupportLevel::Ready => (theme::ACCENT_SOFT, theme::ACCENT_DARK),
        SupportLevel::Experimental => (theme::WARN_SOFT, theme::WARN),
        SupportLevel::DetectOnly => (theme::SOFT, theme::MUTED),
        SupportLevel::Unsupported => (theme::WARN_SOFT, theme::WARN),
        SupportLevel::NotInstalled => (theme::SOFT, theme::MUTED),
    }
}

fn badge(ui: &mut Ui, client: &ClientInfo) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(48.0, 48.0), Sense::hover());
    let (glyph, glyph_size) = match client.kind {
        ClientKind::Codex => ("Cx", 17.0),
        ClientKind::ChatGpt => ("GPT", 12.5),
    };
    // Monochrome mark: ink tile with white initials.
    ui.painter()
        .rect_filled(rect, CornerRadius::same(13), theme::TEXT);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        glyph,
        theme::bold(glyph_size),
        Color32::WHITE,
    );
}

pub fn render_client_card(ui: &mut Ui, client: &ClientInfo) -> Option<ClientAction> {
    let mut action = None;
    let (pill_fill, pill_text) = status_colors(client);
    theme::card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.set_min_height(294.0);
        ui.horizontal(|ui| {
            badge(ui, client);
            ui.add_space(4.0);
            ui.vertical(|ui| {
                ui.add_space(3.0);
                ui.label(theme::bold_text("ChatGPT 桌面版", 21.0).color(theme::TEXT));
                ui.label(
                    RichText::new("OpenAI · Codex 智能体与对话统一客户端")
                        .font(theme::regular(11.5))
                        .color(theme::MUTED),
                );
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if client.installed {
                    if client.is_running() {
                        theme::pill(ui, "● 运行中", theme::SUCCESS_SOFT, theme::SUCCESS);
                    } else {
                        theme::pill(ui, "○ 未运行", theme::SOFT, theme::MUTED);
                    }
                }
                let label = if client.patched {
                    "已汉化"
                } else {
                    client.support.label()
                };
                theme::pill(ui, label, pill_fill, pill_text);
            });
        });

        ui.add_space(18.0);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                theme::section_label(ui, "客户端版本");
                ui.add_space(2.0);
                ui.label(theme::bold_text(&client.version, 16.0).color(theme::TEXT));
            });
            ui.add_space(34.0);
            ui.vertical(|ui| {
                theme::section_label(ui, "安装渠道");
                ui.add_space(3.0);
                ui.label(
                    RichText::new(
                        client
                            .install_kind
                            .map(|kind| kind.label())
                            .unwrap_or("尚未安装"),
                    )
                    .font(theme::regular(13.0))
                    .color(theme::TEXT),
                );
            });
        });
        ui.add_space(12.0);
        theme::section_label(ui, "安装位置");
        ui.add_space(2.0);
        let location = client
            .app_dir
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "—".to_owned());
        let response = ui.add(
            egui::Label::new(
                RichText::new(short_middle(&location, 48))
                    .font(egui::FontId::new(11.0, egui::FontFamily::Monospace))
                    .color(theme::MUTED),
            )
            .truncate(),
        );
        response.on_hover_text(&location);
        ui.add_space(10.0);
        ui.allocate_ui_with_layout(
            Vec2::new(ui.available_width(), 52.0),
            Layout::top_down(Align::LEFT),
            |ui| {
                ui.add(
                    egui::Label::new(
                        RichText::new(&client.detail)
                            .font(theme::regular(12.3))
                            .color(if client.patched {
                                theme::SUCCESS
                            } else if client.support == SupportLevel::Ready {
                                theme::ACCENT_DARK
                            } else {
                                theme::MUTED
                            }),
                    )
                    .wrap(),
                );
            },
        );

        if client.installed {
            ui.add_space(4.0);
            let running = client.is_running();
            egui::Frame::new()
                .fill(if running {
                    theme::SUCCESS_SOFT
                } else {
                    theme::SOFT
                })
                .corner_radius(CornerRadius::same(9))
                .inner_margin(egui::Margin::symmetric(10, 7))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new(if running {
                            "●  ChatGPT 正在运行"
                        } else {
                            "○  ChatGPT 未运行 · 可点击下方按钮启动"
                        })
                        .font(theme::bold(11.8))
                        .color(if running {
                            theme::SUCCESS
                        } else {
                            theme::MUTED
                        }),
                    );
                });
        } else {
            ui.add_space(4.0);
        }
        ui.add_space(10.0);

        let width = ui.available_width();
        if client.patched {
            let enabled = !client.is_running();
            let launched = ui
                .add_enabled_ui(enabled, |ui| {
                    ui.add_sized(
                        [width, 42.0],
                        theme::primary_button(if enabled {
                            "启动汉化版  →"
                        } else {
                            "汉化版正在运行"
                        }),
                    )
                })
                .inner
                .clicked();
            if launched {
                action = Some(ClientAction::Launch(client.kind));
            }
            ui.add_space(7.0);
            let restarted = ui
                .add_sized([width, 38.0], theme::secondary_button("重启 ChatGPT"))
                .clicked();
            if restarted {
                action = Some(ClientAction::Restart(client.kind));
            }
            ui.add_space(7.0);
            ui.horizontal(|ui| {
                let half = (width - 8.0) / 2.0;
                if ui
                    .add_enabled(
                        !client.is_running(),
                        theme::secondary_button("恢复原版").min_size(Vec2::new(half, 36.0)),
                    )
                    .clicked()
                {
                    action = Some(ClientAction::Rollback(client.kind));
                }
                if ui
                    .add(theme::secondary_button("打开副本目录").min_size(Vec2::new(half, 36.0)))
                    .clicked()
                {
                    action = Some(ClientAction::OpenFolder(client.kind));
                }
            });
        } else if client.installed && client.support == SupportLevel::Ready {
            let enabled = !client.is_running();
            let clicked = ui
                .add_enabled_ui(enabled, |ui| {
                    ui.add_sized(
                        [width, 42.0],
                        theme::primary_button(if enabled {
                            "一键汉化  →"
                        } else {
                            "请先退出客户端"
                        }),
                    )
                })
                .inner
                .clicked();
            if clicked {
                action = Some(ClientAction::Apply(client.kind));
            }
            ui.add_space(7.0);
            let launch_enabled = !client.is_running();
            let launched = ui
                .add_enabled_ui(launch_enabled, |ui| {
                    ui.add_sized(
                        [width, 38.0],
                        theme::secondary_button(if launch_enabled {
                            "▶  启动 ChatGPT"
                        } else {
                            "●  ChatGPT 正在运行"
                        }),
                    )
                })
                .inner
                .clicked();
            if launched {
                action = Some(ClientAction::Restart(client.kind));
            }
            ui.add_space(7.0);
            let restarted = ui
                .add_sized([width, 38.0], theme::secondary_button("重启 ChatGPT"))
                .clicked();
            if restarted {
                action = Some(ClientAction::Restart(client.kind));
            }
            ui.add_space(5.0);
            ui.horizontal(|ui| {
                if ui
                    .add(theme::text_button("查看汉化范围  →", theme::ACCENT_DARK))
                    .clicked()
                {
                    action = Some(ClientAction::OpenTutorial);
                }
            });
        } else {
            let label = match client.support {
                SupportLevel::DetectOnly => "仅检测 · 补丁尚未验证",
                SupportLevel::Unsupported => "暂无匹配补丁",
                SupportLevel::NotInstalled => "未检测到客户端",
                _ => "等待检测",
            };
            let _ = ui.add_enabled_ui(false, |ui| {
                ui.add_sized([width, 42.0], theme::primary_button(label));
            });
            ui.add_space(7.0);
            if client.installed {
                let launch_enabled = !client.is_running();
                let launched = ui
                    .add_enabled_ui(launch_enabled, |ui| {
                        ui.add_sized(
                            [width, 38.0],
                            theme::secondary_button(if launch_enabled {
                                "▶  启动 ChatGPT"
                            } else {
                                "●  ChatGPT 正在运行"
                            }),
                        )
                    })
                    .inner
                    .clicked();
                if launched {
                    action = Some(ClientAction::Restart(client.kind));
                }
                ui.add_space(7.0);
                if ui
                    .add_sized([width, 38.0], theme::secondary_button("重启 ChatGPT"))
                    .clicked()
                {
                    action = Some(ClientAction::Restart(client.kind));
                }
            }
            ui.add_space(7.0);
            ui.horizontal(|ui| {
                if ui
                    .add(theme::text_button("查看支持策略  →", theme::ACCENT_DARK))
                    .clicked()
                {
                    action = Some(ClientAction::OpenTutorial);
                }
            });
        }
    });
    action
}

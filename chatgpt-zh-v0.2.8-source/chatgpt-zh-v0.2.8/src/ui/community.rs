use eframe::egui::{
    self, Align, Color32, CornerRadius, Layout, RichText, ScrollArea, Sense, Ui, Vec2,
};

use super::panel_heading;
use crate::app::{App, Page, ToastKind};
use crate::model::{APP_NAME, APP_VERSION, COMMUNITY_URL, GUIDE_URL, REPOSITORY_PAGE_URL};
use crate::theme;
use crate::util::open_external;

impl App {
    fn diagnostics_text(&self) -> String {
        let mut lines = vec![
            format!("{APP_NAME} v{APP_VERSION}"),
            format!("data_root={}", self.data_root.display()),
        ];
        for client in &self.clients {
            lines.push(format!(
                "{} installed={} version={} kind={:?} support={:?} recipe={} running={} patched={}",
                client.kind.id(),
                client.installed,
                client.version,
                client.install_kind,
                client.support,
                client.recipe_id.as_deref().unwrap_or("-"),
                client.running_pids.len(),
                client.patched
            ));
        }
        lines.push(format!(
            "providers count={} managed_active={} baseline_saved={}",
            self.provider_store.providers.len(),
            self.provider_store.active_id.is_some(),
            self.provider_store.baseline_config.is_some()
        ));
        lines.push(format!(
            "usage files={} rows={}",
            self.usage_snapshot.files_scanned,
            self.usage_snapshot.rows.len()
        ));
        lines.push("API keys and config.toml contents are intentionally excluded.".to_owned());
        lines.join("\n")
    }

    pub(crate) fn render_community(&mut self, ui: &mut Ui) {
        let mut open_community = false;
        let mut open_repository = false;
        let mut open_guide = false;
        let mut goto_tutorial = false;
        let mut goto_dashboard = false;
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.add_space(24.0);
                panel_heading(
                    ui,
                    "交流群",
                    "遇到汉化遗漏、客户端更新，或者想参与配方适配？欢迎把问题带过来。",
                );
                ui.add_space(22.0);

                theme::card_frame().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.vertical_centered(|ui| {
                        ui.add_space(8.0);
                        let (rect, _) = ui.allocate_exact_size(Vec2::new(86.0, 86.0), Sense::hover());
                        ui.painter()
                            .rect_filled(rect, CornerRadius::same(26), theme::ACCENT_SOFT);
                        // Two overlapping speech bubbles.
                        let back_bubble = egui::Rect::from_min_size(
                            rect.min + Vec2::new(19.0, 20.0),
                            Vec2::new(40.0, 30.0),
                        );
                        ui.painter().rect_filled(
                            back_bubble,
                            CornerRadius::same(10),
                            Color32::from_rgb(174, 174, 178),
                        );
                        let front_bubble = egui::Rect::from_min_size(
                            rect.min + Vec2::new(29.0, 34.0),
                            Vec2::new(38.0, 28.0),
                        );
                        ui.painter().rect_filled(
                            front_bubble,
                            CornerRadius::same(10),
                            theme::TEXT,
                        );
                        for offset in [0.0, 8.0, 16.0] {
                            ui.painter().circle_filled(
                                egui::pos2(front_bubble.left() + 10.0 + offset, front_bubble.center().y),
                                2.0,
                                Color32::WHITE,
                            );
                        }
                        ui.add_space(12.0);
                        ui.label(
                            theme::bold_text("加入 ChatGPT 汉化助手开源社区", 23.0).color(theme::TEXT),
                        );
                        ui.add_space(6.0);
                        ui.add(
                            egui::Label::new(
                                RichText::new(
                                    "项目已迁移到新的 GitHub 仓库。发布新版本、新增客户端适配或需要提交诊断信息时，都可以在这里找到我们；新手请先阅读“新手必看”。",
                                )
                                .font(theme::regular(13.5))
                                .color(theme::MUTED),
                            )
                            .wrap(),
                        );
                        ui.add_space(16.0);
                        if ui
                            .add_sized([248.0, 44.0], theme::primary_button("打开汉化交流群  →"))
                            .clicked()
                        {
                            open_community = true;
                        }
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(COMMUNITY_URL)
                                .font(egui::FontId::new(10.5, egui::FontFamily::Monospace))
                                .color(theme::FAINT),
                        );
                        ui.add_space(8.0);
                    });
                });

                ui.add_space(16.0);
                theme::flat_frame().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(theme::bold_text("社区与教程链接", 15.5).color(theme::TEXT));
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new("点击右侧按钮会在默认浏览器中打开对应页面。")
                            .font(theme::regular(12.0))
                            .color(theme::MUTED),
                    );
                    ui.add_space(8.0);

                    let links: [(&str, &str, &str, &str, &str); 3] = [
                        (
                            "GitHub 仓库",
                            "查看源码、发布版本与更新日志",
                            REPOSITORY_PAGE_URL,
                            "打开仓库  →",
                            "repository",
                        ),
                        (
                            "新手必看",
                            "从安装、汉化到模型接入的完整上手指南",
                            GUIDE_URL,
                            "打开教程  →",
                            "guide",
                        ),
                        (
                            "汉化交流群",
                            "汉化遗漏、客户端更新与配方适配交流",
                            COMMUNITY_URL,
                            "打开交流群  →",
                            "community",
                        ),
                    ];
                    for (index, (title, description, url, button, key)) in links.iter().enumerate() {
                        if index > 0 {
                            ui.add_space(8.0);
                            ui.separator();
                            ui.add_space(8.0);
                        }
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(
                                    theme::bold_text(*title, 13.8).color(theme::TEXT),
                                );
                                ui.add_space(2.0);
                                ui.label(
                                    RichText::new(*description)
                                        .font(theme::regular(12.0))
                                        .color(theme::MUTED),
                                );
                                ui.add_space(2.0);
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(*url)
                                            .font(egui::FontId::new(
                                                11.0,
                                                egui::FontFamily::Monospace,
                                            ))
                                            .color(theme::FAINT),
                                    )
                                    .wrap(),
                                )
                                .on_hover_text(*url);
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui
                                    .add_sized(
                                        [132.0, 36.0],
                                        theme::secondary_button(button),
                                    )
                                    .on_hover_text(*url)
                                    .clicked()
                                {
                                    match *key {
                                        "repository" => open_repository = true,
                                        "guide" => open_guide = true,
                                        _ => open_community = true,
                                    }
                                }
                            });
                        });
                    }
                });

                ui.add_space(16.0);
                theme::flat_frame().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(theme::bold_text("提问前，附上这些信息会更快定位", 15.5).color(theme::TEXT));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            for line in [
                                "01  客户端版本号与安装渠道（MSIX 或普通安装）",
                                "02  是汉化后启动、首次检测，还是恢复时遇到的问题",
                                "03  完整错误提示，以及是否仍能启动未修改的官方版",
                            ] {
                                ui.label(
                                    RichText::new(line)
                                        .font(theme::regular(12.8))
                                        .color(theme::MUTED),
                                );
                                ui.add_space(6.0);
                            }
                        });
                        ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
                            if ui
                                .add_sized([180.0, 42.0], theme::secondary_button("复制诊断摘要"))
                                .clicked()
                            {
                                let summary = self.diagnostics_text();
                                ui.ctx().copy_text(summary);
                                self.push_log("COPY", "已复制不含账号信息的诊断摘要");
                                self.notify(ToastKind::Success, "诊断摘要已复制到剪贴板。");
                            }
                        });
                    });
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new("诊断摘要只包含版本、路径与适配状态，不会读取或上传登录凭据、聊天内容。")
                            .font(theme::regular(11.5))
                            .color(theme::FAINT),
                    );
                });

                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    if ui
                        .add_sized([140.0, 40.0], theme::secondary_button("应用内使用教程"))
                        .clicked()
                    {
                        goto_tutorial = true;
                    }
                    if ui
                        .add_sized([140.0, 40.0], theme::secondary_button("返回工作台"))
                        .clicked()
                    {
                        goto_dashboard = true;
                    }
                });
                ui.add_space(22.0);
            });
        if open_community {
            if let Err(error) = open_external(COMMUNITY_URL) {
                self.notify(ToastKind::Error, format!("无法打开浏览器：{error:#}"));
            }
        }
        if open_repository {
            if let Err(error) = open_external(REPOSITORY_PAGE_URL) {
                self.notify(ToastKind::Error, format!("无法打开浏览器：{error:#}"));
            }
        }
        if open_guide {
            if let Err(error) = open_external(GUIDE_URL) {
                self.notify(ToastKind::Error, format!("无法打开浏览器：{error:#}"));
            }
        }
        if goto_tutorial {
            self.page = Page::Tutorial;
        }
        if goto_dashboard {
            self.page = Page::Dashboard;
        }
    }
}

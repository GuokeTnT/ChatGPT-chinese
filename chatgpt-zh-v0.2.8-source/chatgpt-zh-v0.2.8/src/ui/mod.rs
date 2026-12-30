pub mod client_card;
pub mod community;
pub mod dashboard;
pub mod provider_form;
pub mod providers;
pub mod settings;
pub mod tutorial;
pub mod usage;

use eframe::egui::{self, Align, Align2, Color32, CornerRadius, FontId, Layout, Sense, Ui, Vec2};

use crate::app::{App, Page};
use crate::model::{ClientKind, APP_VERSION};
use crate::theme;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClientAction {
    Apply(ClientKind),
    Launch(ClientKind),
    Rollback(ClientKind),
    Restart(ClientKind),
    OpenFolder(ClientKind),
    OpenTutorial,
    OpenCommunity,
}

impl App {
    pub(crate) fn render_sidebar(&mut self, ui: &mut Ui) {
        // Light sidebar: the whole app is white/neutral gray with black ink.
        ui.horizontal(|ui| {
            ui.add(
                egui::Image::new((self.logo.id(), Vec2::new(40.0, 40.0)))
                    .fit_to_exact_size(Vec2::new(40.0, 40.0)),
            );
            ui.add_space(1.0);
            ui.vertical(|ui| {
                ui.add_space(3.0);
                ui.label(theme::bold_text("ChatGPT 汉化助手", 15.5).color(theme::TEXT));
                ui.add_space(1.0);
                ui.label(
                    egui::RichText::new("LOCALIZATION TOOLKIT")
                        .font(FontId::proportional(8.5))
                        .color(theme::FAINT),
                );
            });
        });
        ui.add_space(34.0);
        ui.label(
            egui::RichText::new("导航")
                .font(theme::bold(10.5))
                .color(theme::FAINT)
                .extra_letter_spacing(1.0),
        );
        ui.add_space(8.0);

        let items = [
            (Page::Dashboard, "工作台", "01"),
            (Page::Providers, "模型供应商", "02"),
            (Page::Usage, "用量统计", "03"),
            (Page::Tutorial, "使用教程", "04"),
            (Page::Community, "交流群", "05"),
            (Page::Settings, "设置与诊断", "06"),
        ];
        for (page, label, index) in items {
            let selected = self.page == page;
            let (rect, response) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 44.0), Sense::click());
            let hovered = response.hovered()
                && self.busy.is_none()
                && self.confirm.is_none()
                && self.provider_form.is_none();
            let painter = ui.painter();
            let background = if selected {
                theme::SOFT
            } else if hovered {
                Color32::from_rgb(247, 247, 249)
            } else {
                Color32::TRANSPARENT
            };
            painter.rect_filled(rect, CornerRadius::same(10), background);
            if selected {
                let bar = egui::Rect::from_min_size(
                    rect.left_top() + Vec2::new(0.0, 11.0),
                    Vec2::new(3.0, 22.0),
                );
                painter.rect_filled(bar, CornerRadius::same(2), theme::TEXT);
            }
            let foreground = if selected {
                theme::TEXT
            } else {
                theme::SIDEBAR_TEXT
            };
            painter.text(
                rect.left_center() + Vec2::new(18.0, 0.0),
                Align2::LEFT_CENTER,
                label,
                if selected {
                    theme::bold(14.0)
                } else {
                    theme::regular(14.0)
                },
                foreground,
            );
            painter.text(
                rect.right_center() - Vec2::new(14.0, 0.0),
                Align2::RIGHT_CENTER,
                index,
                FontId::new(9.5, egui::FontFamily::Monospace),
                if selected { theme::TEXT } else { theme::FAINT },
            );
            if response.clicked()
                && self.busy.is_none()
                && self.confirm.is_none()
                && self.provider_form.is_none()
            {
                self.page = page;
            }
            if hovered {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            ui.add_space(4.0);
        }

        ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
            ui.label(
                egui::RichText::new(format!("v{APP_VERSION}  ·  MIT  ·  非官方工具"))
                    .font(theme::regular(10.5))
                    .color(theme::FAINT),
            );
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                let (dot, _) = ui.allocate_exact_size(Vec2::new(9.0, 12.0), Sense::hover());
                ui.painter().circle_filled(dot.center(), 3.2, theme::TEXT);
                ui.label(
                    egui::RichText::new("本地运行 · 数据不出本机")
                        .font(theme::regular(11.5))
                        .color(theme::SIDEBAR_TEXT),
                );
            });
            ui.add_space(16.0);
            let separator = egui::Rect::from_min_size(
                ui.cursor().min + Vec2::new(0.0, 5.0),
                Vec2::new(ui.available_width(), 1.0),
            );
            ui.painter().rect_filled(separator, 0.0, theme::NAVY_LINE);
            ui.add_space(14.0);
        });
    }
}

pub fn panel_heading(ui: &mut Ui, title: &str, subtitle: &str) {
    ui.label(theme::bold_text(title, 28.0).color(theme::TEXT));
    ui.add_space(3.0);
    ui.label(theme::regular_text(subtitle, 13.5).color(theme::MUTED));
}

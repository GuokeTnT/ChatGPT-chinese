use eframe::egui::{self, Align2, Color32, RichText, ScrollArea, Sense, Ui, Vec2};

use super::panel_heading;
use crate::app::{App, Page, ToastKind};
use crate::model::{GUIDE_URL, REPOSITORY_URL};
use crate::theme;
use crate::util::open_external;

fn step_card(ui: &mut Ui, index: &str, title: &str, paragraphs: &[&str], tint: Color32) {
    theme::flat_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_top(|ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(34.0, 34.0), Sense::hover());
            ui.painter().circle_filled(rect.center(), 17.0, tint);
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                index,
                theme::bold(12.0),
                theme::ACCENT_DARK,
            );
            ui.add_space(6.0);
            ui.vertical(|ui| {
                ui.label(theme::bold_text(title, 16.0).color(theme::TEXT));
                ui.add_space(5.0);
                for paragraph in paragraphs {
                    ui.add(
                        egui::Label::new(
                            RichText::new(*paragraph)
                                .font(theme::regular(13.0))
                                .color(theme::MUTED),
                        )
                        .wrap(),
                    );
                    ui.add_space(5.0);
                }
            });
        });
    });
}

impl App {
    pub(crate) fn render_tutorial(&mut self, ui: &mut Ui) {
        let mut back = false;
        let mut open_web = false;
        let mut goto_community = false;
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.add_space(24.0);
                panel_heading(
                    ui,
                    "使用教程",
                    "汉化、重启、第三方模型供应商与用量统计，一份完整上手指南。",
                );
                ui.add_space(20.0);

                step_card(
                    ui,
                    "01",
                    "先完全退出 ChatGPT",
                    &[
                        "现在 Codex 与 ChatGPT 共用同一个 ChatGPT 桌面客户端。在 Windows 系统托盘（任务栏右下角）找到图标，右键选择“退出”。只关闭窗口通常仍会留下后台进程。",
                        "写入汉化或恢复时需要完全退出；看到黄色运行提示时，请先从托盘退出再点“重新检测”。工具提供“重启 ChatGPT”按钮用于配置变更后重新加载。",
                    ],
                    theme::ACCENT_SOFT,
                );
                ui.add_space(12.0);
                step_card(
                    ui,
                    "02",
                    "点击“一键汉化”",
                    &[
                        "工具会读取安装包身份、版本与归档指纹，只对与内置配方完全匹配的构建开放按钮。整个准备过程在后台线程进行，可在进度窗口看到当前阶段。",
                        "ChatGPT 桌面版内置的 Codex 界面已带官方中文资源。工具在用户目录创建独立工作副本，解锁语言加载器并同步 ASAR 完整性摘要；不会向官方安装目录写入任何字节。",
                    ],
                    theme::ACCENT_SOFT,
                );
                ui.add_space(12.0);
                step_card(
                    ui,
                    "03",
                    "启动与重启 ChatGPT",
                    &[
    "汉化完成后点击“启动汉化版”，或直接使用卡片上的“重启 ChatGPT”。重启会先向可见窗口发送关闭请求，等待后结束后台与托盘进程，再启动当前首选版本：已汉化则启动汉化副本，否则启动官方客户端。",
                        "正在运行的对话、命令或未保存内容可能因重启而中断，所以工具会先弹出确认。以后修改了模型供应商、模型目录或语言设置，也请通过该按钮重启使其生效。",
                    ],
                    theme::ACCENT_SOFT,
                );
                ui.add_space(12.0);
                step_card(
                    ui,
                    "04",
                    "接入第三方模型供应商",
                    &[
                        "在左侧进入“模型供应商” → “添加供应商”，填写名称、HTTPS Base URL、API Key 和模型 ID，并可选择 DeepSeek、OpenRouter、硅基流动模板或自定义中转站。默认模型与估算单价也在此设置。",
                        "点击“启用并切换”后，工具把 model_provider、model、model_catalog_json 和 OpenAI Responses 兼容的供应商表写入 ~/.codex/config.toml，并生成本地模型目录，方便桌面客户端选择器显示自定义模型。随后重启 ChatGPT。",
                        "工具只支持原生 Responses API；仅提供 Chat Completions 的网关需要额外协议转换。自定义模型在桌面选择器中可能受官方登录门控影响：本工具不会删除或覆盖 auth.json，建议保留一次有效的官方登录。",
                        "API Key 保存在本机用户目录的 providers.json，并写入当前 config.toml，未做系统凭据加密；不会上传到本工具服务器。切换后可按“恢复接入前配置”撤销受管键，重启生效。",
                    ],
                    theme::ACCENT_SOFT,
                );
                ui.add_space(12.0);
                step_card(
                    ui,
                    "05",
                    "查看用量统计",
                    &[
                        "“用量统计”读取本机 ~/.codex/sessions 下的 Codex 会话 JSONL，按日期、供应商和模型汇总请求数、输入/输出 Token 与缓存命中；你填写的单价只用于本地估算费用，不是供应商账单。",
                        "切换时间范围可看今天、近 7 天、近 30 天或全部；点“刷新统计”重新扫描。工具不会上传用量，也不会读取或展示聊天正文。",
                    ],
                    theme::ACCENT_SOFT,
                );
                ui.add_space(12.0);
                step_card(
                    ui,
                    "06",
                    "跳过欢迎向导，直达对话界面",
                    &[
                        "打开工作台的“直达对话窗口”开关后，下一次应用汉化会预置本地欢迎向导完成标记。它只跳过重复的初始欢迎流程，不会绕过账号登录、验证码、订阅或服务端校验。",
                        "此能力仍属实验性。首次使用、新账号或开启后仍出现欢迎页时，建议关闭该选项并恢复原版后重新应用。",
                    ],
                    theme::SOFT,
                );
                ui.add_space(12.0);
                step_card(
                    ui,
                    "07",
                    "随时恢复原版",
                    &[
                        "点击“恢复原版”并确认。工具只撤销由它写入的语言键、欢迎向导标记并删除工作副本；不会覆盖你后来修改的值，也不会碰聊天记录和项目。",
                        "模型供应商有单独的“恢复接入前配置”按钮：它只恢复本工具接管的模型配置键，API Key 资料仍保留在供应商列表中供再次启用。",
                    ],
                    theme::ACCENT_SOFT,
                );
                ui.add_space(12.0);
                step_card(
                    ui,
                    "08",
                    "客户端更新后怎么办",
                    &[
                        "官方客户端更新可能替换归档、脚本分块或完整性标记，旧补丁不能盲目复用。重新打开本工具即可看到新的版本与适配状态。",
                        "若显示“暂不适配”，请先恢复原版并继续使用官方新版本，等待项目发布匹配新指纹的配方。配方是逐版本锁定的：版本号相同但指纹不同也会被拒绝。",
                    ],
                    theme::ACCENT_SOFT,
                );

                ui.add_space(16.0);
                theme::flat_frame().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(theme::bold_text("支持策略与边界", 15.5).color(theme::TEXT));
                    ui.add_space(6.0);
                    for line in [
                        "• ChatGPT 桌面版（含 Codex）：原生 Windows 界面与统一客户端；汉化配方仅对经过哈希校验的安装版本开放。",
                        "• 第三方模型：只支持 OpenAI Responses 兼容协议的原生直连，不内置本地代理或 Chat Completions 转换。",
                        "• 重启操作：会关闭 ChatGPT 相关进程，请先保存正在进行的对话、命令和文件。",
                        "• 未识别的版本：只显示检测结果，不尝试“猜”偏移量，也不从网络静默下载可执行补丁。",
                        "• 非官方项目：与 OpenAI 无关联。请仅从项目仓库下载构建产物，并核对发布页的 SHA-256。",
                    ] {
                        ui.add(
                            egui::Label::new(
                                RichText::new(line)
                                    .font(theme::regular(12.8))
                                    .color(theme::MUTED),
                            )
                            .wrap(),
                        );
                        ui.add_space(4.0);
                    }
                });
                ui.add_space(14.0);
                ui.label(
                    RichText::new(format!("完整文档：{GUIDE_URL}"))
                        .font(egui::FontId::new(11.0, egui::FontFamily::Monospace))
                        .color(theme::FAINT),
                );
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if ui
                        .add_sized([170.0, 40.0], theme::primary_button("在浏览器打开完整教程"))
                        .clicked()
                    {
                        open_web = true;
                    }
                    if ui
                        .add_sized([120.0, 40.0], theme::secondary_button("返回工作台"))
                        .clicked()
                    {
                        back = true;
                    }
                    if ui
                        .add(theme::text_button("去交流群提问  →", theme::ACCENT_DARK))
                        .clicked()
                    {
                        goto_community = true;
                    }
                });
                ui.add_space(10.0);
                ui.label(
                    RichText::new(format!("项目主页：{REPOSITORY_URL}"))
                        .font(egui::FontId::new(10.5, egui::FontFamily::Monospace))
                        .color(theme::FAINT),
                );
                ui.add_space(22.0);
            });
        if open_web {
            if let Err(error) = open_external(GUIDE_URL) {
                self.notify(ToastKind::Error, format!("无法打开浏览器：{error:#}"));
            }
        }
        if back {
            self.page = Page::Dashboard;
        }
        if goto_community {
            self.page = Page::Community;
        }
    }
}

# 第三方组件与声明

本项目在构建时使用以下开源生态，发布二进制时应保留相应许可证文本。

## 字体

**Noto Sans CJK SC Regular / Bold**

- 来源：<https://github.com/notofonts/noto-cjk>
- 许可证：SIL Open Font License, Version 1.1
- 全文：`resources/fonts/LICENSE.txt`
- 用途：嵌入应用界面，保证中文离线可读。

## Rust crates

直接依赖包括 eframe/egui（MIT OR Apache-2.0）、serde/serde_json（MIT OR Apache-2.0）、sha2（MIT OR Apache-2.0）、toml_edit（MIT OR Apache-2.0）、png（MIT OR Apache-2.0）、url（MIT OR Apache-2.0）、windows-sys（MIT OR Apache-2.0）、winreg（MIT）、winresource（MIT）、anyhow（MIT OR Apache-2.0）。完整传递依赖与版本见 `Cargo.lock`；发布前可用 `cargo install cargo-license && cargo license` 生成完整清单。

## 系统组件

- Windows `winsqlite3.dll`、`winhttp.dll`、`kernel32.dll`、`user32.dll`、`explorer.exe`、默认浏览器：随受支持 Windows 提供，不被本项目再分发。
- 不使用 OpenAI 的源代码、官方翻译正文副本、安装包或运行时二进制作为本仓库内容。

## 参考与致谢

公开资料：

- OpenAI Codex Issue 中关于 MSIX 清单只声明 en-US、自带 zh-CN 资源及服务端 `enable_i18n` 开关的报告；
- `xqnode/codex-zh-CN` 等社区项目的安装/回滚/ASAR 完整性思路。
- `farion1231/cc-switch` 公开文档与源码中关于 Codex Desktop 自定义供应商、`model_catalog_json`、`experimental_bearer_token` 和会话 Token 统计口径的研究；本项目独立实现供应商存储、配置切换、WinHTTP 检查与用量解析，不复制其源码或内置凭据。

本仓库核心代码、界面、文档、配方为目标构建独立编写；未复制参考项目的补丁脚本、微信二维码或维护者个人信息。

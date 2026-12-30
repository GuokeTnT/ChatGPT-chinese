# 隐私说明

ChatGPT 汉化助手本身不收集、上传或出售个人数据，也没有遥测、分析 SDK、崩溃上传或广告标识符。

## 工具读取什么

- 官方客户端的包身份、安装路径、版本、架构和运行状态；
- 客户端归档头部以及锁定目标脚本的 SHA-256；
- 本工具在 `%LOCALAPPDATA%\AIClientZH` 下的状态、日志与工作副本；
- 只有用户开启并确认后才读取/写入 `%USERPROFILE%\.codex\config.toml` 中的 `desktop.localeOverride`，以及 `.codex-global-state.sqlite` 中与欢迎向导相关的少量键，用于恢复。
- v0.2 的用量统计只解析 `%USERPROFILE%\.codex\sessions\**\*.jsonl` 内的 `session_meta` / `turn_context` / `token_count` 事件，提取日期、模型名、provider ID 与 Token 数字，不展示或上传聊天正文和工具输出。
- 供应商管理会在 `%LOCALAPPDATA%\AIClientZH\providers.json` 保存你主动填写的供应商名称、Base URL、模型、价格与 API Key；当前启用的 Key 还会写入 `~/.codex/config.toml`。这些内容仅保存在本机且为明文，诊断摘要会排除它们。

## 工具不读取什么

- 不读取聊天内容、提示词、项目源码、登录令牌、Cookie，或你未在本工具中填写的其它 API Key；
- 除上述本地 Token 计数元数据外，不解析会话正文；不会读取你的其它供应商凭据文件或 CC Switch 数据库。
- 不读取剪贴板，除非你点击“复制诊断摘要”或“复制运行日志”（此时只复制当前展示的无敏感摘要）；
- 不枚举你的其他文件。

## 网络

应用自身没有遥测或后台自动 HTTP 请求。只有你点击“测试连接”时，才向该供应商的 Base URL 请求 `GET /models` 并发送该供应商的 Bearer Key；点击“完整教程”“交流群”等按钮时调用系统默认浏览器打开 HTTPS 地址。配置第三方供应商后，ChatGPT/Codex 的模型请求直接发往该第三方，工具不中转也不记录其请求正文。官方客户端仍按其自身隐私政策联网，与本工具无关。

## 删除本地数据

“恢复原版”只撤销汉化相关改动与副本；“恢复接入前配置”只撤销模型供应商代理键。彻底清理需先恢复这些设置、关闭工具，再删除 `%LOCALAPPDATA%\AIClientZH`；这会连同保存的供应商 API Key 一并永久删除。卸载工具本身只需删除 EXE。

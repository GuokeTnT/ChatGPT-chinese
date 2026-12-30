<div align="center">

<img src="docs/screenshots/dashboard.png" alt="ChatGPT 汉化助手工作台" width="860">

# ChatGPT 汉化助手

**Windows 下 ChatGPT 桌面版（内置 Codex）的汉化、启动重启、模型供应商接入与用量统计工具**

[![Version](https://img.shields.io/badge/version-v0.2.7-1D1D1F)](CHANGELOG.md)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011%20x64-1D1D1F)](#系统要求)
[![Rust](https://img.shields.io/badge/Rust-1.80%2B-1D1D1F)](https://www.rust-lang.org)
[![License](https://img.shields.io/badge/license-MIT-1D1D1F)](LICENSE)

[功能](#功能总览) · [截图](#界面预览) · [快速开始](#快速开始) · [工作原理](#工作原理) · [常见问题](#常见问题) · [下载](#下载)

</div>

> **非官方开源项目**：本项目与 OpenAI 无关联，也未获其背书。请仅从本仓库 Releases 下载成品并核对 SHA-256。模型供应商由你自行选择，API 费用由相应服务商收取。

---
**汉化交流群：https://eztalk.cc/docs/doc-dny1rvyxrcu1


## 简介

**ChatGPT 汉化助手**是一个单文件 Windows 桌面工具。它不修改官方安装目录，而是在用户目录创建一份独立工作副本，启用安装包自带的官方简体中文资源；同时提供安全的客户端启动/重启、第三方模型供应商接入、本地 Token 用量统计和运行诊断。

界面采用 Apple 风格的简约黑白设计：白色侧边栏、浅灰背景、白色卡片、单一墨色强调，没有多余装饰。

## 功能总览

### 1. 客户端汉化与恢复

- 自动检测已安装的 ChatGPT 桌面版（MSIX 或普通安装）。
- 校验版本号、ASAR 归档指纹与目标脚本哈希，只对经过验证的版本开放汉化。
- 在用户目录生成独立工作副本，启用官方内置简体中文资源，不改动 `WindowsApps` 原版目录。
- 一键“恢复原版”：只撤销本工具写入的语言键、欢迎向导标记并清理工作副本，不覆盖你后来手动修改的值。
- 可选实验性增强“直达对话窗口”：预置本地欢迎向导完成标记，不绕过登录、账号或服务端校验。

### 2. 启动与重启 ChatGPT

- 工作台卡片始终显示 `● 运行中` / `○ 未运行`。
- 独立“启动 ChatGPT”按钮只在未运行时可用；重启保留中断确认。
- 停止流程参考 CC Switch 4.0.65：向顶层窗口发送 `WM_CLOSE` → 等待约 5 秒 → 对同一进程句柄复核映像后 `TerminateProcess` → 再等待约 5 秒。
- 官方 MSIX 客户端通过 `%SystemRoot%\explorer.exe shell:AppsFolder\<PackageFamilyName>!App` 激活，与 CC Switch 的桌面应用控制方式一致。
- 便携版与汉化副本直接启动对应 EXE。
- 启动失败与重启失败分别提示，不再混称。

### 3. 第三方模型供应商

- 支持名称、备注、Base URL、接口格式、API Key。
- 接口格式支持 **OpenAI Responses** 与 **OpenAI Chat Completions**。
  - Responses：原生可直接启用。
  - Chat Completions：可保存资料、获取模型并测试连接；原生启用时会明确提示需要兼容转换层，不写入无法工作的配置。
- “获取模型列表”请求 `GET <base_url>/models`，结果以可勾选列表展示。
- 模型列表一次完整显示 6 行，超出部分通过右侧圆角滚动条浏览；支持“全选模型 / 取消全选”。
- 支持手动添加模型（弹窗输入模型 ID），手动添加的模型追加在接口模型之后。
- 每个模型右侧可设置“自定义名称”，写入模型目录的 `display_name`；未设置时回退为模型 ID。
- 上下文窗口与最大输出 Token 在同一行输入：
  - 上下文窗口占位提示 `例如128000`，留空表示不写入上下文字段。
  - 最大输出 Token 占位提示 `例如32000`，留空表示不设置。
  - 均支持 `128k`、`32k`、`1.5M` 等简写。
- “拓展思考”与“图片输入”为并排圆角开关；关闭拓展思考只声明 `none`，关闭图片输入只写 `["text"]`。
- 启用供应商时自动写入本机 Codex 配置与模型目录，并在首次接管前保存快照；可一键恢复接入前配置与原模型目录。

### 4. 用量统计

- 读取本机 `~/.codex/sessions` 下的 Codex 会话 rollout JSONL 文件。
- 按日期、供应商与模型汇总请求数、输入 Token、缓存读取 Token、输出 Token。
- 支持“全部 / 今天 / 近 7 天 / 近 30 天”筛选。
- “供应商”列会把 `custom` 行解析为当前启用供应商的名称。
- **不记录、不估算费用**，也不展示聊天正文；数据只在本机读取，不上传。

### 5. 诊断与设置

- 查看客户端版本、安装渠道、适配状态、供应商数量、用量扫描结果。
- 最近运行日志（不记录 API Key 或 config 内容）。
- 一键复制不含账号信息的诊断摘要，方便反馈问题。
- 打开应用数据目录、重新检测、复制运行日志。

### 6. Apple 简约黑白界面

- 全局色板：`#1D1D1F` 墨色文字、`#F5F5F7` 背景、白色卡片、`#D2D2D7` 描边、`#F2F2F7` 浅灰填充。
- 白色侧边栏 + 右侧细分隔线；选中项浅灰圆角底 + 左侧黑色指示条。
- 主按钮黑底白字；次按钮与顶部工具按钮白底灰描边胶囊。
- 输入框、复选框、下拉框、按钮与滚动条统一圆角。
- 弹窗打开时页面保持原色，由操作守卫阻止后台按钮生效，不再全屏变灰。

---

## 界面预览

### 工作台

![工作台](<img width="1772" height="1317" alt="image" src="https://github.com/user-attachments/assets/df4f8522-123e-4922-a595-379ef29f8dc4" />)

### 模型供应商

![模型供应商](<img width="1772" height="1317" alt="image" src="https://github.com/user-attachments/assets/e4c132cb-d16c-4d3d-8cef-3d554f405307" />
)

### 供应商表单

![获取模型后的供应商表单](<img width="1076" height="1079" alt="image" src="https://github.com/user-attachments/assets/6511fb11-ffce-48e4-854a-ea20a3ca9c89" />
)

<details>
<summary>更多截图：自定义名称、模型滚动列表、手动添加、用量、设置</summary>
---

## 系统要求

| 项目 | 要求 |
| --- | --- |
| 操作系统 | Windows 10 / 11 x64 |
| 目标客户端 | ChatGPT 桌面版（MSIX 或普通安装） |
| 运行权限 | 普通用户桌面会话；不需要管理员权限 |
| 构建环境 | Rust 1.80+（仅从源码构建时需要） |

> **重要**：请把 EXE 复制或解压到普通目录（例如 `%LOCALAPPDATA%\Programs\ChatGPT汉化助手\`）后再双击运行。直接从被 Windows 标记为低完整性的沙箱/受限目录运行时，系统会阻止它写入 `config.toml` 或拉起 ChatGPT；此时界面顶部会出现提示条，按提示复制后重新打开即可。

---

## 快速开始

1. 打开 [Releases](../../releases) 下载 `chatgpt-zh-v0.2.7-windows-x64.zip`，核对 SHA-256。
2. 把 ZIP 解压或把 EXE 复制到普通目录。
3. 从系统托盘完全退出 ChatGPT（右键托盘图标 → 退出）。
4. 双击运行 `chatgpt-zh-v0.2.7-windows-x64.exe`，在工作台查看客户端版本与适配状态。
5. 点击“一键汉化”，完成后点击“启动汉化版”或“重启 ChatGPT”。
6. 进入“模型供应商” → “添加供应商”，填写配置并保存；点击“测试连接”确认可用后，点击“启用并切换”，再按提示重启 ChatGPT。
7. 正常发起对话后，进入“用量统计”点击“刷新统计”查看 Token 用量。

> 重启会中断正在运行的对话、命令或未保存内容，因此工具会先弹出确认。

---

## 工作原理

### 汉化

- 官方 ChatGPT 桌面客户端内置了简体中文资源，但默认没有启用。
- 工具读取安装包身份、版本与 ASAR 归档指纹，在用户目录复制一份独立工作副本。
- 在工作副本中启用中文语言加载路径，并同步 ASAR 完整性摘要与可执行文件标记。
- **原版 `WindowsApps` 安装目录始终只读**，不会被修改。

### 启动与重启

```
安全停止（仅当目标正在运行）
  ├─ 枚举目标进程，始终排除本工具自身 PID
  ├─ 向目标顶层窗口发送 WM_CLOSE
  ├─ 等待最多约 5 秒
  ├─ 对仍未退出的目标：在同一进程句柄上复核映像后 TerminateProcess
  └─ 再等待最多约 5 秒

启动
  ├─ 官方 MSIX：%SystemRoot%\explorer.exe shell:AppsFolder\<PackageFamilyName>!App
  ├─ 便携版：直接启动对应 EXE
  └─ 汉化副本：直接启动副本 EXE 并传入 --lang=zh-CN
```

### 模型供应商接入

点击“启用并切换”后，工具会把以下内容写入 `%USERPROFILE%\.codex\config.toml`：

```toml
model = "列表中的第一个模型"
model_provider = "custom"
model_reasoning_effort = "high"
model_catalog_json = 'C:\Users\<用户名>\.codex\cc-switch-model-catalog.json'

[model_providers.custom]
name = "供应商名称"
base_url = "https://api.example.com/v1"
wire_api = "responses"
requires_openai_auth = false
experimental_bearer_token = "sk-..."
```

同时生成 `%USERPROFILE%\.codex\cc-switch-model-catalog.json`，其中每个模型条目包含：

- `slug`：实际请求的模型 ID
- `display_name`：自定义显示名称（未设置时为模型 ID）
- `description`：显示名称与供应商标识
- 上下文窗口字段（仅填写了上下文窗口时写入）
- `max_output_tokens`（仅填写了最大输出 Token 时写入；是否被客户端采用取决于客户端版本）
- 思考能力、推理摘要、图片输入等能力声明（由表单开关决定）

**安全设计**

- `model_provider` 固定为 `custom`，与 CC Switch 使用同一会话分桶。
- 只保留一个受管路由表 `[model_providers.custom]`；其他 MCP、插件、语言设置与其他 provider 表不受影响。
- 首次接管前同时快照原 `config.toml` 与共享的 `cc-switch-model-catalog.json`；恢复时一起还原。
- 只读判断 `auth.json` 中的官方登录材料，用于决定 `requires_openai_auth`；**从不修改或删除 `auth.json`**。
- 写入采用同目录临时文件 + 原子替换 + 短暂占用重试 + 只读属性恢复 + 失败回滚；写入失败会保留原配置并报告失败阶段。

---

## 安全边界与已知限制

1. **原版安装只读**：不写 `WindowsApps`，不篡改已签名安装包；所有汉化只存在于用户目录的工作副本。
2. **严格配方校验**：版本、ASAR 头部、目标脚本、替换次数与输出哈希全部匹配才应用；不下载远端可执行补丁。
3. **不绕过认证**：不提供共享 Key、破解、订阅或区域绕过；欢迎向导标记仅为本地完成状态。
4. **副本签名限制**：为同步 ASAR 摘要会修改工作副本 EXE 的少量字节，副本不再带原版 Authenticode 签名，原版不变。SmartScreen 或杀毒软件可能提示。
5. **脱离 MSIX 身份**：汉化副本不在包身份下运行，部分系统集成可能与原版不同。
6. **API Key 明文**：`providers.json` 与当前 `config.toml` 中保存的 API Key 未做系统凭据加密，请保护你的 Windows 账户目录，不要分享这些文件。
7. **Chat Completions 限制**：本工具不内置本地代理或协议转换；Chat Completions 供应商只能保存资料、获取模型与测试连接，原生启用需要兼容转换层。
8. **桌面模型选择器门控**：桌面客户端可能只在检测到官方登录时展示自定义模型；建议保留一次有效的官方登录。工具不会覆盖 `auth.json`。
9. **低完整性环境**：如果 EXE 所在目录被 Windows 标记为低完整性，系统会拒绝写配置和拉起 ChatGPT。界面顶部会给出提示，请把 EXE 复制到普通目录后运行。
10. **重启风险**：重启会关闭 ChatGPT 相关进程，正在运行的对话、命令或未保存内容可能中断。

---

## 从源码构建

要求：Windows 10/11 x64、Rust stable 1.80+。

```powershell
git clone https://github.com/ai-client-zh/ai-client-zh.git
cd ai-client-zh
cargo test --locked
cargo build --release --locked
```

产物位于 `target\release\ai-client-zh.exe`。

使用 GNU 工具链时，请确保 MinGW 的 `dlltool.exe` 在 `PATH` 中；也可以使用项目自带的 `tools\build-local.ps1`。

---

## 验证记录

当前版本 **v0.2.7** 已完成：

- `cargo fmt --check`：通过
- 严格 `cargo clippy --all-targets -- -D warnings`：通过
- `cargo test --locked`：**34 passed，0 failed，6 ignored**
- 发布构建在普通目录副本上渲染 12 张界面截图并正常退出
- 截图饱和度统计确认界面为黑白灰单色
- 隔离环境实测启用/恢复供应商配置与模型目录
- 最终发布构建 GUI 重启冒烟：`was_running=true / package_activation=true`，ChatGPT 主窗口恢复

完整记录见 [docs/VERIFICATION.md](docs/VERIFICATION.md)，版本变更见 [CHANGELOG.md](CHANGELOG.md)。

---

## 常见问题

**启动失败，提示“拒绝访问”或“0xC0000142”？**
先看界面顶部是否出现低完整性提示条。把 EXE 复制到普通目录（例如 `%LOCALAPPDATA%\Programs\ChatGPT汉化助手\`）后再运行，不要从受限沙箱或受限下载目录直接启动。

**获取模型列表时多出模型？**
v0.2.6 起，每次成功获取后只保留本次 API 返回的模型和本次手动添加的模型；旧预设或旧选中项会自动清理。编辑已保存供应商时，在首次获取前仍会显示已保存的模型。

**模型列表里看不到自定义模型？**
先重启 ChatGPT；确认模型 ID 正确且网关支持 Responses；保留一次有效的官方登录；必要时参考官方客户端模型选择器门控说明。

**`/models` 返回 404？**
部分网关不实现模型列表接口，但工具仍可保存资料并测试连接；无法据此确认 Key 是否有效。

**启用时提示写入 `config.toml` 失败？**
查看错误列出的阶段（创建临时文件 / 原子替换 / 回退写入）。若全部被拒绝，通常是应用所在目录/令牌权限不足；把 EXE 复制到普通目录后以正常桌面账户运行。工具不会绕过系统权限，原配置会保留。

**用量统计为空？**
确认 `%USERPROFILE%\.codex\sessions` 中存在会话 JSONL，并在完成新对话后点击“刷新统计”。

**数据会上传吗？**
不会。工具无遥测；只有点击“测试连接/获取模型列表”时才向你填写的 Base URL 发起 `GET /models`，以及点击外部链接时打开默认浏览器。

---

## 下载

从 [Releases](../../releases) 获取最新版本：

| 文件 | 说明 |
| --- | --- |
| `chatgpt-zh-v0.2.7-windows-x64.zip` | 发布包（内含单文件 EXE） |
| `chatgpt-zh-v0.2.7-windows-x64.exe` | 单文件可执行程序 |
| `chatgpt-zh-v0.2.7-source.zip` | 完整源码包 |
| `SHA256SUMS.txt` | 校验值 |

**v0.2.7 校验值**

```text
629fb8308fc9aaec1f5f211c1c0c65a7ed2e6f4a90c84dad16beee7c7812e2d7  chatgpt-zh-v0.2.7-windows-x64.exe
c44a60a449efc95be05e17ae4c7a8f9bc1556a6c4c0c4b84b017722673a5a9bf  chatgpt-zh-v0.2.7-windows-x64.zip
6dd20e21788ecaefb1401dcc219962d98c51842748aa81e5f23bfcd1d0b61a9a  chatgpt-zh-v0.2.7-source.zip
```

---

## 项目文档

- [更新日志](CHANGELOG.md)
- [完整使用教程](docs/GUIDE.md)
- [技术架构](docs/ARCHITECTURE.md)
- [完整验证记录](docs/VERIFICATION.md)
- [发布清单](docs/RELEASE_CHECKLIST.md)
- [隐私说明](PRIVACY.md)
- [安全说明](SECURITY.md)

## 许可证

本项目基于 [MIT License](LICENSE) 开源。

---

<div align="center">

**如果这个工具帮到了你，欢迎 Star、提交 Issue 或参与客户端版本适配。**

</div>

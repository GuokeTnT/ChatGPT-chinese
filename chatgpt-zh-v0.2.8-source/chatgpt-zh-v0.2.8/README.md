<div align="center">
  <img src="resources/icons/app-logo.png" width="104" alt="ChatGPT 汉化助手图标">
  <h1>ChatGPT 汉化助手</h1>
  <p><strong>ChatGPT Desktop Localization &amp; Model Provider Toolkit for Windows</strong><br>
  一个 EXE，完成 ChatGPT（内置 Codex）汉化、安全重启、第三方模型供应商接入与本地用量统计</p>
  <p>
    <a href="#快速开始">快速开始</a> ·
    <a href="docs/GUIDE.md">完整教程</a> ·
    <a href="docs/ARCHITECTURE.md">技术架构</a> ·
    <a href="docs/VERIFICATION.md">验证记录</a> ·
    <a href="CONTRIBUTING.md">参与贡献</a>
  </p>
  <p>
    <img alt="Rust" src="https://img.shields.io/badge/Rust-1.80%2B-orange">
    <img alt="Windows" src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4">
    <img alt="Version" src="https://img.shields.io/badge/version-v0.2.8-0C8591">
    <img alt="License" src="https://img.shields.io/badge/License-MIT-138056">
  </p>
</div>

> **非官方开源项目。** 与 OpenAI 无关联，也未获其背书。请仅从本仓库 Releases 下载成品并核对 SHA-256。模型供应商由用户自行选择，API 费用由相应服务商收取。

## 从 v0.1 到 v0.2

OpenAI 现在把 Codex 能力整合在同一个 **ChatGPT 桌面客户端**中。v0.2 据此调整产品：

- 软件名称改为 **ChatGPT 汉化助手**。
- 工作台只显示一个 **ChatGPT 桌面版**，不再把 Codex 和 ChatGPT 当作两个待汉化客户端。
- 工作台提供 **▶ 启动 ChatGPT** 与 **↻ 重启 ChatGPT** 两个独立操作，并始终显示“运行中 / 未运行”。
- 新增 **模型供应商** 页面：支持备注、接口格式、获取或手动添加模型、长上下文、拓展思考与图片输入开关。
- 新增 **用量统计** 页面：从本机 Codex 会话 rollout 统计请求数、输入/输出 Token 与缓存读取，不记录或估算价格。
- 教程与交流群入口继续保留，应用内教程已覆盖新功能。

### v0.2.8：交流群写入真实链接

- “交流群”页新增“社区与教程链接”卡片，三行并排显示说明、完整 URL 与打开按钮：GitHub 仓库 `https://github.com/GuokeTnT/ChatGPT-chinese/tree/main`、新手必看 `https://eztalk.cc/docs/doc-dny1t6sh1702`、汉化交流群 `https://eztalk.cc/docs/doc-dny1rvyxrcu1`。
- 顶部主按钮“打开汉化交流群 →”与链接行按钮均通过系统默认浏览器打开对应 HTTPS 页面；链接文字支持悬停查看完整地址。
- 教程页“完整文档”、设置页“项目主页”、`Cargo.toml` 的 `repository`、README clone 地址与 Issue 模板教程链接同步更新为新地址。

### v0.2.7：Apple 简约黑白界面

- 全局改为单一黑白灰配色：`#1D1D1F` 墨色文字、`#F5F5F7` 背景、白色卡片、`#D2D2D7` 描边、`#F2F2F7` 浅灰填充；不再使用青绿、蓝紫、橙、绿等任何彩色强调。
- 侧边栏改为白色底 + 右侧分隔线，选中项浅灰圆角底 + 左侧黑色指示条；主按钮黑底白字，次按钮与顶部工具按钮白底灰描边胶囊。
- 客户端卡片、供应商卡片、用量统计、设置日志面板、教程步骤、交流群插画、Toast 全部重映射为黑/白/中性灰；日志面板由深蓝改为浅灰底深色等宽文字。
- 保留 v0.2.6 全部功能：6 行模型列表、圆角复选框与滚动条、每模型自定义名称、上下文窗口与最大输出 Token 并排、拓展思考与图片输入并排。

### v0.2.6：模型列表修正、圆角控件与自定义模型名称

- 修复“接口只返回 4 个模型却多出一个 `deepseek-chat`”：重新获取模型后，列表只保留本次 API 返回的模型和本次手动添加的模型；旧预设/旧默认模型不再残留。编辑已保存供应商时，首次获取前仍显示已保存的模型。
- 模型列表改为自绘圆角复选框行：选中为青绿色圆角方框 + 白色对勾，未选中为白底圆角描边；模型 ID 使用 13.5px 等宽字体，一次显示 6 行，超出部分通过右侧常显的圆角滚动条查看。
- 每个模型右侧增加“自定义名称”按钮；点击后弹窗输入显示名称（留空恢复为模型 ID），名称写入模型目录的 `display_name`。
- 去掉“长上下文”复选框：只保留“上下文窗口（Token）”输入框，占位提示“例如128000”，留空表示不写入上下文字段；同一行右侧为“最大输出 Token”输入框，占位提示“例如32000”，写入模型目录的 `max_output_tokens`。两个输入框都支持 `128k` / `32k` 写法。
- “拓展思考”与“图片输入”两个圆角开关并排一行。
- 全局控件圆角：输入框、复选框、下拉框、按钮状态与滚动条滑块统一使用 8px 圆角；滚动条滑块改为可见的蓝灰色。

### v0.2.5：供应商表单精简、供应商名称显示与 OpenAI 图标

- 去掉已配置模型框和默认 `deepseek-chat` 模板模型；只保留一份模型列表，接口模型在前、手动模型在后。
- 模型列表一次显示 6 个，13.5px 等宽字体，8px 常显竖向滚动条；“全选模型”紧邻“接口返回 N 个模型”。
- 占位提示统一降到 30% 不透明度；长上下文、拓展思考、图片输入及其数值控件合并为一行。
- 用量统计“按供应商与模型”把 `custom` 行显示为当前启用的供应商名称。
- 应用图标换成 OpenAI logo；去掉按钮中缺字形的 `↻`，“重新检测 / 刷新统计 / 重启 ChatGPT”统一为青绿色胶囊按钮。

### v0.2.4：CC Switch 同款启动/重启、API 接入与精简表单

- 逆向本地 CC Switch 4.0.65：MSIX 启动改为 `explorer.exe shell:AppsFolder\OpenAI.Codex_2p2nqsd0c76g0!App`，重启仍是安全停止后再做同一激活；不再走执行别名、`cmd start` 或进程内 `Shell.Application`。
- API 接入沿用 CC Switch 形状：`model_provider = "custom"`、唯一 `[model_providers.custom]` 路由表、Key 写在 `experimental_bearer_token`、目录写到 `cc-switch-model-catalog.json`；启用/恢复同时快照与还原原路由表和原目录。
- 供应商表单：名称/备注并排、接口格式/API Key 并排、“获取模型列表”与“手动添加模型”并排；手动添加改为弹窗；去掉默认模型选择；获取的模型列表增大字体、独立滚动条、全选/取消全选；长上下文/拓展思考/图片输入三项并排。
- 低完整性沙箱检测与提示：若 EXE 所在目录被 Windows 标为低完整性，界面顶部会提示把 EXE 复制到普通目录后运行。

### v0.2.3：状态与启动、弹窗、供应商能力和配置写入

- 工作台始终显示 ChatGPT 运行状态；新增独立“▶ 启动 ChatGPT”，运行中时禁用启动但保留“↻ 重启 ChatGPT”确认流程。
- 弹窗不再绘制全屏半透明变暗层，也不再把整个界面放进 egui 禁用透明度；页面保持原色，只由操作守卫阻止背后按钮生效。
- 供应商表单扩展：名称、备注、Base URL、接口格式、API Key、“获取模型列表”、“手动添加模型”、默认模型、长上下文窗口开关、拓展思考、图片输入。
- 关闭长上下文时目录完全不写 `context_window`、`max_context_window`、`effective_context_window_percent`；关闭思考只声明 `none`；图片开关决定 `input_modalities` 是否含 `image`。
- 移除所有单价输入、持久化输出、费用估算与费用列；旧版 providers.json 中的价格字段被忽略并在下次保存时丢弃。
- `config.toml` 改为同目录临时文件原子替换、短暂占用重试、只读属性处理和失败回滚。若安全软件/令牌在创建临时文件前就拒绝访问，应用无法绕过操作系统，会保留原配置并显示具体失败阶段。

### v0.2.2 修复：重启后遗留主进程与 explorer.exe 错误弹窗

- v0.2.1 仍可能只看到 ChatGPT 的部分 worker，遗漏 Electron 主进程；结束 worker 后旧主进程重建界面，造成应用程序异常画面。
- 新增全量 PID 枚举 + ChatGPT 顶层窗口归属兜底，无法读取映像路径的存活进程不再当作已退出；停止不完整时绝不继续叠加第二实例。
- 启动成功以观察到真实 ChatGPT 窗口为准。**完全移除 explorer.exe 启动路径**，解决用户截图中 `explorer.exe - 应用程序错误 (0xc0000142)`；官方 MSIX 改用每用户 `chatgpt-desktop.exe` 执行别名与已有 Explorer `Shell.Application`。
- 增加单实例互斥，防止同时打开多个汉化助手并发执行重启。

### v0.2.1 修复与加强

- 修复 v0.2.0 点击重启时汉化助手可能自身退出的问题。重启逻辑按 CC Switch 的 Windows 安全模型重写：按真实映像路径匹配、始终排除自身 PID、宽限期约 5 秒、终止前在同一个句柄上复核映像以防 PID 复用。
- 第三方供应商写入对齐当前 CC Switch：若本机 `auth.json` 存在官方 OpenAI 登录材料，`requires_openai_auth` 自动写 `true`，否则写 `false`；官方凭据文件只读不改。模型目录补齐 `default_reasoning_summary`。
- 已用真实发布 GUI 进程、官方 `codex.exe` 与本地 mock Responses 服务完成重启、Bearer 请求、真实 rollout 用量解析及真实 CC Switch 配置快照往返验证，详见 [验证记录](docs/VERIFICATION.md)。

## 功能总览

| 模块 | 能力 |
| --- | --- |
| 自动检测 | 识别 Microsoft Store / MSIX 或普通安装；按包身份、版本、真实进程路径与运行状态分析 |
| 一键汉化 | 仅对通过加密哈希校验的 Codex 内置桌面构建开放；解锁客户端自带的官方简体中文资源 |
| 独立副本 | 在 `%LOCALAPPDATA%\AIClientZH\runtime` 创建工作副本，原版安装目录始终只读 |
| 安全恢复 | 精确撤销语言覆盖、欢迎向导标记，删除工作副本；不覆盖用户后续改动 |
| 启动与重启 | 独立的启动按钮；重启先温和关闭窗口，超时后结束相关进程，再启动当前首选版本；始终显示运行状态 |
| 跳过欢迎向导 | 实验性本地完成标记，直达对话；不绕过登录、验证码、订阅或服务端校验 |
| 模型供应商 | 名称、备注、Base URL、接口格式、API Key、请求/手动添加模型、默认模型、长上下文、拓展思考、图片输入 |
| 配置切换 | 原子替换并重试写入 `~/.codex/config.toml`，生成 `model_catalog_json` 本地目录；保留注释、语言设置和其他工具配置 |
| 连接测试 | 使用 Windows 原生 WinHTTP 请求 `/models`；无需额外网络运行库 |
| 用量统计 | 解析本机未压缩 Codex rollout JSONL；按日、供应商、模型汇总请求与 Token，不收集价格 |
| 教程与交流群 | 应用内离线教程、交流群页、诊断摘要/日志复制、外部链接按钮 |
| 零遥测 | 工具自身不后台上传数据；只在你点击测试或外部链接时联网 |

## 界面预览

以下画面由发布程序自身渲染导出（1770 × 1170，150% DPI）。模型供应商与用量画面使用合成演示数据，不包含真实 API Key。

![工作台](docs/screenshots/dashboard.png)

![模型供应商](docs/screenshots/providers.png)

![模型供应商表单](docs/screenshots/provider-form.png)

![用量统计](docs/screenshots/usage.png)

| 使用教程 | 交流群 |
| --- | --- |
| ![使用教程](docs/screenshots/tutorial.png) | ![交流群](docs/screenshots/community.png) |

## 当前适配范围

**汉化配方只覆盖以下客户端构建：**

- 包身份：`OpenAI.Codex_26.1218.14179.0_x64__2p2nqsd0c76g0`
- 应用构建：`26.1218.102019`
- 实际界面：ChatGPT 桌面客户端（主程序名 `ChatGPT.exe`，内含 Codex）

其他版本会被标为“暂不适配”，不会猜测偏移量或复用旧补丁。官方更新后需要发布匹配新指纹的配方。

## 模型供应商功能说明

进入左侧 **模型供应商**：

1. 点击“添加供应商”，可手填或套用 DeepSeek / OpenRouter / 硅基流动模板。
2. 填写名称、可选备注、HTTPS Base URL，选择接口格式并填写 API Key。
3. 点击“获取模型列表”并勾选需要的模型，或用“手动添加模型”逐项添加，再选默认模型。获取与测试都只请求 `GET <base_url>/models`，不生成回复、不消耗输出 Token。
4. 按需开启长上下文窗口、拓展思考、图片输入。关闭长上下文不会写入任何上下文窗口字段；关闭拓展思考不声明 reasoning；关闭图片只写 `text`。
5. 点击“启用并切换”。工具会：
   - 首次接管前保存 `config.toml` 基线快照；
   - 写入顶层 `model_provider`、`model`、`model_reasoning_effort`、`model_catalog_json`；
   - 在 `[model_providers.<id>]` 写入 `name`、`base_url`、`wire_api = "responses"`、`requires_openai_auth = false`、`experimental_bearer_token`；
   - 在应用数据目录生成客户端模型选择器使用的 JSON 目录。
6. 点击“↻ 重启 ChatGPT”使配置和模型目录生效；仅需启动时使用独立“▶ 启动 ChatGPT”。
7. 想撤销时点击“恢复接入前配置”。恢复只涉及由本工具管理的键，保留接管期间新增的无关设置；供应商资料仍保存在列表中。

### 必须了解的边界

- **原生启用仅支持 OpenAI Responses。** 接口格式可选 OpenAI Chat Completions 并保存资料/获取模型/测试连接，但 Codex 原生不直接接受它；点击启用会明确要求兼容转换层，不会写入无法工作的配置。本工具不内置代理转发。
- **API Key 是明文凭据。** 它保存在 `%LOCALAPPDATA%\AIClientZH\providers.json`，当前启用的 Key 还会写入 `config.toml`。请保护 Windows 账户目录；不要把这两个文件提交到 Git 或发给他人。
- **不操作 `auth.json`。** 工具不会删除或覆盖官方登录缓存。但自定义模型是否出现在桌面选择器可能受官方登录门控影响；如遇模型列表被隐藏，请查阅 [教程](docs/GUIDE.md) 并保留有效的官方登录。
- **不代理模型请求。** 实际请求由 ChatGPT/Codex 直接发往你填写的 Base URL。因此本工具的用量统计来自本机会话日志，而不是代理日志。
- **仅与 CC Switch 兼容共存，不读写其数据库。** 如果当前配置由 CC Switch 管理，工具会显示“外部工具管理”；首次启用本工具供应商时保存快照，之后可恢复。
- 字体/模型能力取决于第三方网关：上下文窗口、推理与图片开关只是按你选择的声明写入目录；模型实际不支持时仍可能报错。请在开启前确认供应商和所选模型确实具备该能力。

## 用量统计口径

**用量统计**读取 `~/.codex/sessions/**/*.jsonl` 中未压缩的 Codex rollout 事件：

- 从 `session_meta` 读取 `model_provider` / 初始模型；
- 从 `turn_context` 跟踪当前模型；
- 从 `event_msg` / `payload.type = "token_count"` 的累计 `total_token_usage` 计算每次增量。

统计指标：

- 请求数：累计 Token 计数发生正增量的次数（估算值，不是网关请求日志）；
- 输入 Token：包含缓存读取；同时单列缓存命中；
- 输出 Token：包含推理输出；
- 缓存读取：输入中标记为 cached 的部分，同时显示占输入比例；不记录单价、不计算费用。

页面只展示本地日志能够证明的请求与 Token 指标，不代表供应商账单。其他工具、压缩会话、未保存到本机日志的请求不会计入。若目录尚无数据，页面会给出空状态提示。

## 重启 ChatGPT

这是一个显式的用户操作：

1. 条件满足时才重启；仅启动不会结束任何进程。重启枚举全部进程，只匹配官方安装/受管副本的精确 `ChatGPT.exe`、允许的根目录内同名进程或 ChatGPT 顶层窗口；当前汉化助手 PID 始终排除。
2. 对目标的顶层窗口请求发送 `WM_CLOSE`；发送前后复核目标映像，等待约 5 秒。
3. 若托盘或后台进程仍存在，在持有 `PROCESS_TERMINATE` 的同一个句柄上重新核对映像后结束进程，再等待约 5 秒。
4. 启动当前首选目标：已安装汉化副本则启动它并传 `--lang=zh-CN`；官方 MSIX 通过 `%SystemRoot%\explorer.exe shell:AppsFolder\<PackageFamilyName>!App` 激活（与 CC Switch 4.0.65 相同）；普通安装直接启动 EXE。

**重启会中断正在运行的任务、对话或命令**，所以工具会先确认。它不会自动重启，也不会在后台悄悄结束客户端。

## 快速开始

1. 从 Releases 下载 `chatgpt-zh-v0.2.8-windows-x64.zip` 并核对 SHA-256。
2. 把 EXE 复制或解压到普通目录（例如 `%LOCALAPPDATA%\Programs\ChatGPT汉化助手\`），不要在低完整性沙箱/受限下载目录中直接运行。
3. 完全退出 ChatGPT（系统托盘右键退出），再运行 EXE，查看 ChatGPT 卡片版本与适配状态。
4. 点击“一键汉化”；需要直达对话可在工作台开启实验选项。
5. 汉化完成后点击“启动汉化版”；需要重新加载时使用“↻ 重启 ChatGPT”。
6. 要配置第三方模型，进入“模型供应商”添加、测试、启用并重启。
7. 在 ChatGPT 中正常发起对话后，打开“用量统计”点“刷新统计”。

详细步骤与排错见 [使用教程](docs/GUIDE.md)。

## 安全边界与已知限制

1. **原版安装只读**：不写 `WindowsApps`，不篡改已签名安装包；所有补丁只存在于用户目录工作副本。
2. **严格配方校验**：版本、ASAR 头部、目标 JS、替换次数、输出哈希全部匹配才应用；不下载远端可执行补丁。
3. **受限本地修改**：编辑器只改动受管键，首次接管留快照，恢复时保留无关新设置。
4. **不绕过认证**：跳过欢迎页仅写本地完成标记；供应商接入仍使用你自备的合法 API Key，不提供共享 Key、破解、订阅或区域绕过。
5. **副本签名限制**：为同步 ASAR 摘要会更改工作副本 EXE 的 64 字节，副本不再带原版 Authenticode 签名，原版不变。SmartScreen/杀软可能有提示。
6. **脱离 MSIX 身份**：汉化副本不在包身份下运行，部分系统集成可能不同。
7. **API Key 明文**：当前版本未接入 DPAPI 加密；这是本地开发者工具的取舍，已明确披露。不要共享 `providers.json` 或 `config.toml`。
8. **验证边界**：v0.2.4 在普通目录（High 完整性）副本上实测完整“停止旧进程 → Explorer 激活 → ChatGPT 重新运行”，并实测启用/恢复 config.toml 与 cc-switch-model-catalog.json；直接用工作区内被标为 Low 完整性的 EXE 启动 explorer.exe 会得到 `0xC0000142`，这是 Windows 强制完整性限制，工具按设计改为显示提示而不伪称成功。请把发布 EXE 复制到普通目录后运行。

完整说明：[SECURITY.md](SECURITY.md) · [PRIVACY.md](PRIVACY.md) · [docs/VERIFICATION.md](docs/VERIFICATION.md)。

## 从源码构建

要求 Windows 10/11 x64 与 Rust stable 1.80+。

```powershell
git clone https://github.com/GuokeTnT/ChatGPT-chinese.git
cd ai-client-zh
cargo test
cargo build --release
```

产物位于 `target\release\ai-client-zh.exe`（内部 crate 与二进制名保持稳定，产品显示名、窗口标题和发布文件名是 ChatGPT 汉化助手）。推荐 MSVC 工具链；GNU 工具链需要完整 MinGW-w64（`gcc.exe`、`dlltool.exe`、`windres.exe`），`tools/build-local.ps1` 可简化本地构建。

测试：

```powershell
cargo test
# 仅限安装了目标 Codex 26.1218.14179.0 的机器，写临时副本，不动真实安装
cargo test real_codex_archive_copy -- --ignored --nocapture
cargo test real_full_apply_then_rollback_is_transactional -- --ignored --nocapture
```

## 项目结构

```text
ai-client-zh/
├─ src/
│  ├─ main.rs / app.rs / theme.rs       原生入口、页面状态机、视觉系统
│  ├─ ui/                              工作台、供应商、用量、教程、交流群、设置
│  ├─ providers/                       供应商模型、校验、模型目录、config.toml 切换与恢复
│  ├─ net/winhttp.rs                   Windows 原生 HTTPS 客户端（连接测试）
│  ├─ usage.rs                         Codex 本地 rollout 请求与 Token 聚合（无价格）
│  ├─ platform/restart.rs              ChatGPT 温和关闭、结束进程、重新启动
│  ├─ core/                            配方、ASAR、完整性、检测、历史
│  ├─ adapters/                        Codex/ChatGPT 独立适配器
│  ├─ platform/                        MSIX、进程、Windows、winsqlite3
│  └─ localization/ + updater/
├─ patches/<client>/manifest.json      逐字节锁定配方
├─ resources/fonts + icons             开源 Noto CJK 字体与原创图标
├─ docs/                               教程、架构、验证、截图、社区说明
├─ tests/ + tools/                     测试说明、构建/独立配方校验脚本
└─ .github/workflows/                  CI 与 Release
```

## 发布前待办

- 仓库、教程与交流群链接已更新为真实地址：`https://github.com/GuokeTnT/ChatGPT-chinese/tree/main`、`https://eztalk.cc/docs/doc-dny1t6sh1702`（新手必看）、`https://eztalk.cc/docs/doc-dny1rvyxrcu1`（汉化交流群），定义在 `src/model.rs`。
- 交流群入口使用真实文档链接；未提供二维码，不伪造二维码。
- 建议对工具自身 EXE 进行 Authenticode 签名；工作副本的签名限制无法由工具自身解决。
- 在干净 Windows VM 人工点击验证汉化、重启、供应商切换、ChatGPT 实际请求/显示效果与恢复。当前自动化与验证边界见 [docs/VERIFICATION.md](docs/VERIFICATION.md)。

## 参与贡献

欢迎提交新版本配方、供应商兼容性改进、用量解析修正和文档。请先读 [CONTRIBUTING.md](CONTRIBUTING.md) 与 [行为准则](CODE_OF_CONDUCT.md)。安全问题按 [SECURITY.md](SECURITY.md) 私下报告。

## 许可与致谢

- 项目代码：[MIT License](LICENSE)
- 字体：[Noto Sans CJK SC](https://github.com/notofonts/noto-cjk)，SIL Open Font License 1.1，见 [许可证](resources/fonts/LICENSE.txt)
- GUI：[eframe / egui](https://github.com/emilk/egui)；Windows 绑定：[windows-sys](https://github.com/microsoft/windows-rs)；HTTP：Windows 自带 WinHTTP
- 产品与兼容性研究参考了 [CC Switch](https://github.com/farion1231/cc-switch) 的公开文档与代码思路，以及 Codex 社区汉化实践；本项目为独立实现，不分发其他项目源码、凭据或二维码

OpenAI、ChatGPT、Codex 是其各自权利人的商标。本项目仅描述兼容对象，不主张任何商标权。

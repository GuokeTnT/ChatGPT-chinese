# ChatGPT 汉化助手 · 完整使用教程

## 1. 产品定位

OpenAI 现在的 Codex 桌面能力使用 ChatGPT 客户端。ChatGPT 汉化助手面向这一个统一客户端提供：

1. 安全的官方中文资源解锁与原版恢复；
2. 一键启动/重启 ChatGPT；
3. 类似 CC Switch 的自定义模型供应商管理与切换；
4. 基于本机会话的 Token 与费用估算统计；
5. 应用内教程、交流群说明与诊断信息复制。

它不是翻译器、不是模型代理、不提供共享 API Key，也不绕过登录、订阅、付费或服务端校验。

## 2. 汉化快速上手

### 2.1 确认版本

当前配方只针对：

```text
OpenAI.Codex_26.1218.14179.0_x64__2p2nqsd0c76g0
主程序 ChatGPT.exe · 应用构建 26.1218.102019
```

界面只显示一个“ChatGPT 桌面版”卡片。其他版本可以检测，但显示“暂不适配”。不要手动复制旧版文件。

### 2.2 退出 ChatGPT 后写入

1. 在任务栏右下角托盘找到 ChatGPT 图标，右键选择退出。
2. 回到工作台点“重新检测”。
3. 卡片显示“已适配”，主按钮“一键汉化”可用。

卡片右上与信息区始终显示“● 运行中”或“○ 未运行”。正在运行时，汉化、恢复写入与“▶ 启动 ChatGPT”禁用；需要重启时用独立的“↻ 重启 ChatGPT”，它会先弹出中断提醒。

### 2.3 一键汉化

点击“一键汉化”，工具会：

1. 将客户端复制到 `%LOCALAPPDATA%\AIClientZH\runtime\codex\<recipe-id>\app`；
2. 按内置配方逐字节校验并修补一个前端 chunk，重新计算 ASAR 文件/分块完整性；
3. 同步 `ChatGPT.exe` 中对应的归档头摘要；
4. 将 `~/.codex/config.toml` 的 `desktop.localeOverride` 写为 `zh-CN`；
5. 若开启实验性直达选项，再写入本地欢迎向导标记。

首次约复制 1.8 GB、3,400+ 文件，请留 2.2 GB 空闲。原版目录不会被修改。

### 2.4 启动或重启

汉化后可使用：

- **启动汉化版**：只在未运行时启动副本；
- **▶ 启动 ChatGPT（官方原版）**：未汉化时独立显示。它不会关闭任何进程，只在未运行时启动；已运行时禁用，避免重复实例；
- **↻ 重启 ChatGPT**：不论当前运行的是官网原版还是汉化副本，确认后先请求关闭再结束剩余相关进程，最后启动当前首选版本。

如果已经安装汉化副本，首选版本是副本；否则是官方客户端。MSIX 原版通过官方每用户执行别名 `chatgpt-desktop.exe`、cmd start、原生/兼容 Shell.Application 依次激活，不再创建 `explorer.exe` 进程，避免 `explorer.exe - 应用程序错误 (0xc0000142)`。普通安装直接启动 EXE。启动是否成功以实际出现 ChatGPT 顶层窗口为准；失败会列出每种尝试。若应用被自动化沙箱限制启动 MSIX，系统不会授予包激活，此时可从开始菜单手动打开，或让应用在正常交互桌面运行。

重启会中断正在运行的对话、命令或未保存进度。工具不会静默重启；只有你确认后才执行。

### 2.5 直达对话（实验性）

工作台“直达对话窗口”会在下一次应用汉化时写入：

- `electron:onboarding-projectless-completed = true`
- `last_completed_onboarding = 当前时间`

客户端可能仍根据登录态、首次运行或服务端开关显示引导。此功能不绕过登录、验证码或订阅。遇到问题请关闭开关、恢复原版后重新应用。

## 3. 模型供应商

### 3.1 支持范围

本工具管理 Codex Desktop 的原生直连 Responses API：

- Base URL + Bearer API Key；
- `wire_api = "responses"`；
- 自定义模型列表（第一个模型自动作为默认写入）、可选长上下文、拓展思考与图片输入声明；
- 本地模型目录，使桌面端选择器能够显示自定义模型。

接口格式可保存为 OpenAI Responses 或 OpenAI Chat Completions；两者都可测试连接、获取模型。**原生启用只支持 Responses**。CC Switch 等工具可用本地代理把 Chat Completions 转成 Responses；本工具不内置代理和协议转换。对 Chat Completions 点击启用会明确拒绝，不写错误配置。

### 3.2 添加供应商

1. 点左侧“模型供应商” → “添加供应商”。
2. 可选“快速模板”自动填入名称和示例地址：DeepSeek、OpenRouter、硅基流动。模板不包含真实 Key，也不预填任何模型；模型只来自接口返回或手动添加。
3. 填写：
   - 名称：仅用于本工具识别；备注可选，用于记录套餐、用途或余额提醒；
   - API Base URL：必须是 HTTPS；例如 `https://api.deepseek.com/v1`。仅 `localhost` / `127.0.0.1` 可用 HTTP；
   - 选择接口格式：OpenAI Responses（原生可启用）或 OpenAI Chat Completions（保存资料，需转换层）；
   - API Key：只保存在本机，输入框默认遮挡；
   - 获取模型列表：请求 `GET <base_url>/models`，成功后只在同一列表里显示接口返回的模型，勾选即添加；不生成回复。重新获取时会丢弃不在新返回结果里、也不是本次手动添加的旧模型（例如残留的 `deepseek-chat`）；编辑已保存供应商时，首次获取前仍显示已保存的模型；
   - 手动添加模型：点击“＋ 手动添加模型”后在弹窗输入模型 ID，按 Enter 或点“添加”；手动模型追加到同一列表，可随时取消勾选；
   - 模型列表：一次完整显示 6 个模型，13.5px 等宽字体，选中为青绿色圆角方框加白色对勾；列表右侧有可见的圆角竖向滚动条；“全选模型 / 取消全选”紧邻“接口返回 N 个模型”标题；
   - 自定义名称：每个模型右侧有“自定义名称”按钮，点击后弹窗输入显示名称（留空恢复为模型 ID），写入模型目录的 `display_name`；
   - 上下文窗口与最大输出 Token 在同一行：上下文窗口输入框占位提示“例如128000”，留空表示不写入 `context_window` / `max_context_window` / `effective_context_window_percent`；填写后写入窗口值。右侧“最大输出 Token”占位提示“例如32000”，填写后写入模型目录的 `max_output_tokens`。两个输入框都支持 `128k` / `32k` 写法；
   - “拓展思考”与“图片输入”两个圆角开关并排：开启思考才写入所选强度与推理摘要声明，关闭只声明 `none`；开启图片输入写 `["text","image"]`，关闭只写 `["text"]`。
4. 保存。卡片出现后可先点“测试连接”。

### 3.3 测试连接

“测试连接”使用 WinHTTP 请求 `GET <base_url>/models`，附 `Authorization: Bearer <key>`：

- 2xx：服务可达且鉴权被接受；若响应包含模型 ID，会提示当前模型是否在列表中；
- 401/403：认证失败，检查 Key 或权限；
- 404/405：服务可达但可能没有 `/models`，不能据此确认 Key；
- 其它：显示 HTTP 状态；不自动重试、不发送聊天内容。

该测试不会生成模型回复，因此不会消耗输出 Token，但供应商可能记录一次普通 API 请求。

### 3.4 启用并切换

点击“启用并切换”后，工具会：

1. 首次接管时保存原本的 `config.toml` 与 `cc-switch-model-catalog.json` 快照到本工具私有 `providers.json`；
2. 生成 Codex 主目录（通常是 `%USERPROFILE%\.codex`）下的 `cc-switch-model-catalog.json`；
3. 更新顶层：

```toml
model_provider = "custom"
model = "列表里的第一个模型"
model_reasoning_effort = "high"
model_catalog_json = "C:\\Users\\...\\.codex\\cc-switch-model-catalog.json"
```

4. 删除旧式顶层 `openai_base_url` / `experimental_bearer_token`，把凭据限定在 provider 表；
5. 写入：

```toml
[model_providers.custom]
name = "DeepSeek"
base_url = "https://api.deepseek.com/v1"
wire_api = "responses"
requires_openai_auth = false   # auth.json 存在官方登录材料时为 true
experimental_bearer_token = "sk-..."
```

`model_provider` 始终是 `custom`，与 CC Switch 使用同一个会话分桶；旧版写入的 `cz_*` provider 表会被清理。其它 provider 表及无关 MCP/插件/语言设置会保留。写完后需要重启 ChatGPT。

### 3.5 官方登录门控

第三方 Responses API 并不改变 ChatGPT 客户端的账号逻辑。工具不读写、不删除 `auth.json`，因此不会主动破坏官方登录。

但桌面客户端的模型选择器可能只在识别到官方登录时显示自定义模型。如果看不到新模型：

1. 确认 Base URL 与模型名正确且网关支持 Responses；
2. 完全退出并重启；
3. 在官方 ChatGPT 客户端登录一次有效账号，然后保留登录缓存；
4. 重新启动汉化版；
5. 若仍无效，检查所选模型是否真的存在于网关 `/models`，以及是否支持 Responses 工具调用。

官方界面/选择器行为可能随版本改变，本工具不能保证所有账号都显示自定义模型。命令行 `codex` 与桌面 GUI 的选择器也可能不同。

### 3.6 修改与删除

- 编辑已有供应商时，API Key 输入框留空表示保留原 Key。
- 编辑使用中的供应商后保存，工具会同步更新当前配置与模型目录；需要重启。
- 使用中的供应商不能直接删除；先“恢复接入前配置”，再删除。
- 当前配置文件显示“外部工具管理”时，说明 `model_provider` 不属于本工具（例如 CC Switch 正在使用）。启用本工具供应商会接管相关顶层键；日后可恢复接管前快照。

### 3.7 恢复接入前配置

点击供应商页的“恢复接入前配置”，确认后：

- 对顶层受管键，恢复第一次接管前快照中的值；快照中不存在则删除；
- 删除当前启用时写入的本工具 provider；
- 保留其它 provider、MCP、插件、语言设置，以及在接管期间新增的无关键；
- `active_id` 清空；供应商列表与 Key 资料保留，便于再次切换。

需要重启 ChatGPT。注意：恢复只针对受管键；若期间由其它工具修改了 `model`、`model_provider` 等同一组键，这些键会以旧快照为准。

## 4. 用量统计

### 4.1 数据从哪里来

工具递归读取 `%USERPROFILE%\.codex\sessions\**\*.jsonl`（或 `CODEX_HOME` 对应目录）。这是 Codex 客户端的本地会话记录。不使用 CC Switch 数据库，也不查询供应商余额 API。

解析的事件：

- `session_meta`：`model_provider`、初始 `model`；
- `turn_context`：当前 `model` / `model_provider`；
- `event_msg` 且 `payload.type == "token_count"`：`info.total_token_usage` 累计值。

工具用累计快照的增量计算一次请求用量。重复的相同累计值不会重复计数；模型切换按 `turn_context` 归到新模型；供应商归到 `session_meta.model_provider`。

### 4.2 展示指标

- 总 Token = 输入 Token + 输出 Token；
- 输入 Token 包含缓存读取（与 Codex 记录口径一致）；
- 缓存命中显示 Token 数及占输入比例；
- 请求数 = 累计用量正增量次数；
- 不采集、不保存、不输出单价，也不估算费用；页面显示总 Token、请求数、缓存读取和平均每次请求 Token。

请把它视作本地用量仪表盘，而非计费凭证。供应商实际价格、折扣、缓存规则和账单请以供应商控制台为准。

### 4.3 空数据与刷新

- 第一次进入页面若尚无缓存统计，会自动扫描；之后点“刷新统计”。
- 空状态显示会话目录。使用客户端完成至少一次带 Token 记录的对话后重试。
- 只支持未压缩 `.jsonl`；压缩、加密、远端会话或其它客户端日志不计入。
- 工具不读取/展示聊天正文，只解析上述元数据与计数事件。

## 5. 恢复汉化原版

“恢复原版”只针对汉化副本：

1. 退出或确保已停止使用该副本；
2. 工作台点“恢复原版”并确认；
3. 若当前 localeOverride 仍为工具写入的 `zh-CN`，恢复原值或删除；若用户后改过，不覆盖；
4. 若欢迎向导键仍等于工具写入值，恢复原值或删除；
5. 删除受管工作副本与安装记录。

它不会删除 CC Switch/本工具供应商资料，也不会修改 `auth.json`、聊天记录和项目。模型供应商有独立的恢复配置按钮。

## 6. 客户端更新

官方更新可能改变 ASAR 分块、前端代码、EXE 摘要标记、模型目录格式或服务端门控。每次重新打开工具都会重新检测。

看到“暂不适配”：

1. 继续使用官方 ChatGPT；
2. 恢复旧汉化副本并等待新配方；
3. 不要手动关闭校验或复用旧补丁。

供应商配置是否继续可用取决于官方版本对 `config.toml` 的兼容；若官方改字段，先恢复接入前配置再等待适配。

## 7. 故障排查

| 现象 | 建议 |
| --- | --- |
| 主按钮灰色 | 应用正在运行或当前版本未适配。用“重新检测”确认；写入汉化前先从托盘退出。 |
| “重启 ChatGPT”后旧进程仍在 | 查看是否被杀软/权限阻止，手动从托盘退出；工具会报告未能结束的 PID。 |
| 重启后对话丢失或命令中断 | 这是重启的预期风险；本工具不能恢复会话状态，只在确认后执行。 |
| 测试连接 401/403 | API Key 无效、被吊销或网关不认可 Bearer；重新编辑 Key。 |
| `/models` 404 | 网关可能不实现模型列表；确认其支持 Responses 后仍可尝试，工具无法据此验证 Key。 |
| 模型选择器看不到自定义模型 | 重启；确认模型名/接口；保留有效官方登录；参考 3.5。 |
| 请求返回协议错误 | 供应商可能仅支持 Chat Completions 或缺少工具/推理兼容性；恢复接入前配置，选支持 Responses 的供应商。 |
| 用量为空 | 确认会话 JSONL 存在于显示的目录；完成新对话后刷新；压缩日志当前不计。 |
| 启用时提示写入 config.toml 失败 | 先看错误列出的阶段。若创建临时文件与直接写入都被拒绝，通常是应用所在沙箱/令牌没有目标目录写权限；从正常桌面账户启动应用或修正该进程权限。应用不会绕过系统权限；原配置会保留。 |
| 顶部出现“低完整性”提示 / 启动时报 `0xC0000142` | EXE 所在目录被 Windows 标为 Low 完整性，进程无法拉起 Explorer。关闭工具，把 EXE 复制到普通目录（如 `%LOCALAPPDATA%\Programs\ChatGPT汉化助手\`）后双击运行。 |
| 弹窗出现时界面不再变灰 | v0.2.3 已移除全屏变暗和全局禁用淡出；弹窗期间后台按钮暂不响应，关闭弹窗即恢复。 |
| 配置/Key 是否会泄露 | 工具不上传，但 providers.json 与 config.toml 是本机明文凭据；不要截图分享完整配置或共享目录。 |
| 指纹不匹配 | 保护机制。重新检测；仍不符则等待新配方。 |

日志位于 `%LOCALAPPDATA%\AIClientZH\logs\app.log`，“设置与诊断”可复制最近日志，“交流群”页可复制诊断摘要。日志不记录 API Key 或 config 内容。

## 8. 隐私与清理

详见 [PRIVACY.md](../PRIVACY.md)。

- 工具无遥测；只有点击“测试连接”时才向你填写的 Base URL 发起 GET `/models`，以及点击外部链接时打开默认浏览器。
- 实际模型请求由 ChatGPT/Codex 按你的供应商配置直接发出，不经过本工具服务器。
- 卸载：先恢复原版与接入前配置，退出工具，删除 `%LOCALAPPDATA%\AIClientZH`（这会永久删除保存的供应商 API Key，请确认不再需要）。
- 工具不创建系统服务或计划任务。

## 9. 交流与反馈

- 通过应用侧栏“交流群”打开 GitHub Discussions；具体 URL 在 `src/model.rs`，目前为发布前占位设置。
- 反馈请附工具版本、ChatGPT 版本/渠道、问题阶段、完整错误文本与脱敏日志。
- **不要发送 API Key、`providers.json`、完整 `config.toml`、auth.json、Cookie 或聊天内容。**
- 安全问题走私密报告，见 [SECURITY.md](../SECURITY.md)。

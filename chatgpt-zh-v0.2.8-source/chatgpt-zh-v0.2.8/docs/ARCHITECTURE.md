# 技术架构

## 目标与约束

ChatGPT 汉化助手不是翻译器，而是**客户端语言适配器**。它需要同时满足四个约束：

1. 用户不需要安装任何运行时，交付物是原生单文件 EXE。
2. 不破坏官方安装，不要求取得 `WindowsApps` 写权限。
3. 只应用可以逐字节验证的补丁；官方更新不会触发猜测式修复。
4. 任何设置或本地标记改动都可以撤销，且不覆盖用户后来做出的选择。

技术栈为 Rust + `eframe/egui` + Windows API。GDI 窗口由 egui 的 glow 后端渲染；没有 Chromium、Node、Python 或 WebView 运行时。

## 模块图

```text
main.rs
  └─ app.rs                 窗口、页面、后台任务、事件通道、确认/进度/提示
       ├─ ui/               dashboard · client_card · tutorial · community · settings
       ├─ theme.rs         颜色、字体、按钮与卡片视觉
       └─ core/
            ├─ detector.rs        只读扫描编排，按渠道/运行状态/版本选候选
            ├─ recipe.rs          编译时嵌入的配方索引与归档指纹校验
            ├─ asar.rs            纯 Rust ASAR 读取、等长修补、头部重算
            ├─ integrity.rs       SHA-256 与 4 MiB 分块哈希
            └─ history.rs         JSON 状态与安装记录
       ├─ adapters/
            ├─ codex.rs          检测评估、事务应用、组件回滚、启动
            └─ chatgpt.rs        检测分析；拒绝所有写入
       ├─ platform/
            ├─ msix.rs           HKCU AppModel Repository 包身份读取
            ├─ windows.rs        卸载注册表、环境覆盖、路径归一化
            ├─ process.rs        Toolhelp32 + QueryFullProcessImageNameW
            └─ sqlite.rs         winsqlite3.dll 的最小事务封装
       ├─ localization/         内嵌 Noto CJK SC 与可选语言包元数据
       └─ updater/              本地内置兼容性摘要与发布页入口
```

`ClientAdapter` trait 统一 `assess / apply / rollback`。Codex 与 ChatGPT 的实现完全独立；新增客户端不需要改核心归档引擎。

## 客户端检测

### MSIX

读取：

```text
HKCU\Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\Repository\Packages
```

只有包标识以官方 OpenAI 发布者 ID 结尾，并且以 `OpenAI.Codex_` 或 `OpenAI.ChatGPT` 开头的包才进入候选。版本、架构、包全名直接取自包标识；目录取自 `PackageRootFolder`。这比 `Get-AppxPackage` 更适合无 PowerShell 的原生进程，也能绕开某些环境下 cmdlet 的访问限制。

### 普通安装版

扫描当前用户与机器的卸载注册表项，要求发布者包含 OpenAI，且安装目录中存在 `resources\app.asar` 或 `resources\webview.asar`。同时支持：

- `%LOCALAPPDATA%\Programs\Codex` 等常见目录；
- 环境变量 `AI_CLIENT_ZH_PATH` 指向应用目录、包根目录或 EXE。

### 进程与“正在运行”

用 `CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS)` 枚举进程，再对候选 PID 调用 `QueryFullProcessImageNameW` 取真实路径。只有路径位于原版应用目录或受管副本目录，才计入该客户端。对于无法取得路径的受保护进程，名称恰为 `ChatGPT.exe` 时采取保守策略，视为可能正在运行。

这也解释了为什么不能用进程名判断客户端：Codex 的主进程名实际是 `ChatGPT.exe`，但它的包身份是 `OpenAI.Codex`。只按名称会把 Codex 误报为 ChatGPT。

## 配方模型

配方位于 `patches/codex/manifest.json`，在编译时通过 `include_str!` 嵌入：

```json
{
  "id": "codex-26.1218.14179.0-official-zh-i18n",
  "version": "26.1218.14179.0",
  "archive": "resources/webview.asar",
  "archive_header_sha256": "31d08f…",
  "executable": "ChatGPT.exe",
  "executable_marker": "{\"file\":\"resources\\\\webview.asar\",…}",
  "files": [{
    "path": "webview/assets/async/509236.1786ba97b3.js",
    "original_sha256": "161402…",
    "patched_sha256": "ab3cb6…",
    "replacements": [{
      "find": "D?.get(\"enable_i18n\",!1)",
      "replace_with": "D?.get(\"enable_i18n\",!0)",
      "expected_count": 1
    }]
  }]
}
```

匹配条件是：

1. 客户端包版本与配方版本相同；
2. 源归档 SHA-256（对头部 JSON 字节计算）与配方相同；
3. 目标文件修补前 SHA-256 与配方相同；
4. 每条替换串在目标文件内出现次数恰为 `expected_count`；
5. 修补后文件 SHA-256 与配方相同。

任意条件不满足即停止，不会搜索相似位置。

### 为什么锁定 26.1218.14179.0

该版本把官方界面本地化数据放在 `webview.asar` 的 `.json.codex-gzip` 文件中，并由一份 16.3 MB 的异步脚本加载。语言 Provider 的关键逻辑是：

```js
D?.get("enable_i18n", !1)        // 动态配置缺省时关闭 i18n
```

即使系统语言和 `desktop.localeOverride` 都是中文，默认 `false` 也不会加载内置语言包。配方把该默认值改为 `true`，同时用户配置写入 `zh-CN`。最终渲染文本来自 OpenAI 自带的中文资源，不来自本仓库。

这不是公共 API。下一版脚本的 chunk 名、变量名和开关语义都可能改变，所以必须重新分析并建立新配方。

## ASAR 等长修补

ASAR 结构：

```text
bytes 0..4   uint32 = 4
bytes 4..8   header pickle size (H)
bytes 8..12  header payload size
bytes 12..16 header string length (N)
bytes 16..   UTF-8 JSON header（后续对齐填充）
bytes 8+H..  文件数据区（按 header.files[*].offset 定位）
```

当前引擎不重写整个归档，而是原地写入：

1. 读取并验证 Pickle 长度、文件边界与目标节点。
2. 验证目标缓冲区的原始 SHA-256。
3. 检查每条替换，并确认 `find.len() == replace_with.len()`。
4. 写入文件内容。
5. 从磁盘重新读取目标区域，计算整文件 SHA-256 与 4 MiB 分块 SHA-256。
6. 在头部 JSON 中原位替换目标节点的 `integrity.hash` 与 `integrity.blocks`。要求每个旧摘要在头部恰好出现一次，避免歧义替换。
7. 重新解析头部并验证目标节点的摘要。JSON 字面量长度不变，因此 Pickle 长度、JSON 长度、数据偏移全都不变。
8. 用新的头部 JSON SHA-256 更新 EXE 中 `resources\\webview.asar` 的 `value` 字段。

为什么 EXE 标记是“头部哈希”而不是“整个归档哈希”？Electron 的 `resources/app.asar` 完整性列表存的是 ASAR header 哈希；`ChatGPT.exe` 的标记与实测头部摘要吻合。只改目标脚本与头部摘要，然后重新计算头部摘要即可保持一致。通用文件哈希、分块哈希仍用于 ASAR 节点自身校验。

所有修补都只发生在用户目录的副本上。若任何一步失败，调用方清理临时目录并恢复已经改动的外部设置。

## 工作副本与事务

```
%LOCALAPPDATA%\AIClientZH\
  state.json                       设置与安装记录
  logs\app.log
  runtime\codex\
    <recipe-id>\
      app\
        resources\app.asar         原始、未改动的官方内容副本
        resources\webview.asar     等长修补 + 头部完整性重算
        ChatGPT.exe                64 字节摘要标记更新
        ...
    .staging-…                     中断时残留的临时目录，会被清理
```

应用流程：

1. 重新检测，要求客户端未运行且配方仍匹配。
2. 递归复制整个 `app` 目录到 `.staging-…\app`。当前真实负载约 3400 个文件、1.8 GB。
3. 修补 `webview.asar` 头部/正文，再同步 EXE 标记。
4. 读取并安全改写 `~/.codex/config.toml` 的 `[desktop].localeOverride`，保留注释与其他键顺序。
5. 如启用实验性选项，用 `BEGIN IMMEDIATE` 事务写本地状态 SQLite。
6. 原子重命名 staging 为最终副本目录，写入安装记录。
7. 任一步失败：回滚 SQLite 中本次实际改过的键，恢复设置原值，删除新副本与 staging。

储存在记录里的“原值”使正常恢复可以精确撤销。例如语言原来不存在，则移除本工具添加的键；原来为 `en-US`，恢复为 `en-US`；如果用户之后改成别的语言，则不动。

### 为什么复制 1.8 GB 而不做硬链接

实测从 `WindowsApps` 到用户目录创建硬链接会被拒绝访问；目录联接又无法逐文件替换两个归档。把目录整体复制是最可靠、最容易解释和清理的方案。空间成本换来的是原版目录完全不受影响，且删除整个受管副本即可撤销所有二进制修改。

## SQLite 与欢迎向导

Codex 的 `.codex-global-state.sqlite` 含表：

```sql
CREATE TABLE settings (
  scope TEXT NOT NULL, key TEXT NOT NULL, value TEXT NOT NULL,
  PRIMARY KEY (scope, key)
) WITHOUT ROWID
```

实验性跳过只涉及 `atom` scope：

| key | 写入值 | 作用 |
| --- | --- | --- |
| `electron:onboarding-projectless-completed` | `true` | 标记“无项目欢迎向导已完成” |
| `last_completed_onboarding` | 当前 Unix 秒 | 客户端记录的最后完成时间 |

不修改 `electron-owner-atoms:*` 中的角色、工作流或登录相关状态，不改 cookie/token，不操作服务器数据。

工具不链接或编译 SQLite C 引擎，而是调用 Windows 10/11 自带的 `winsqlite3.dll`，因此保持纯 Rust 构建和较小攻击面。每次写入处于 `BEGIN IMMEDIATE` 事务；恢复时先查询当前值，只在仍等于工具写入值时还原。

**局限：**这是对应用内部持久化格式的协作式利用，不是官方 API。欢迎向导可能受登录状态、首次运行、官方功能开关或未来版本影响；所以它只列为实验性增强，并且仅对受支持版本开放。

## 界面状态机

`app.rs` 用一个 mpsc 通道接收：

- `ScanComplete(state, clients)`：后台只读检测结束；
- `Progress(update)`：复制/校验/提交各阶段；
- `ApplyDone` / `RollbackDone`：结果与错误。

UI 线程只做布局与轻量状态更新。检测在独立线程；文件复制和哈希在另一个独立线程。工作期间中央区域全部禁用，进度窗使用不可交互的遮罩提示；确认弹窗前背景按钮同样禁用。窗口关闭时后台可能仍在工作，因此界面会明确提示“处理期间请勿关闭工具”。

字体使用嵌入的 Noto Sans CJK SC Regular/Bold（SIL OFL 1.1）。图标为项目自绘 PNG/ICO，运行时显示在窗口标题栏。

## UI 自检钩子

为了在无法使用桌面截图的环境检查布局，程序支持：

```powershell
$env:AI_CLIENT_ZH_SCREENSHOT = "C:\temp\frame.png"
$env:AI_CLIENT_ZH_PREVIEW_PAGE = "dashboard" # dashboard / tutorial / community / settings
.\ai-client-zh.exe
```

它让本进程发送一次 egui `ViewportCommand::Screenshot` 并写 PNG，然后正常退出。`AI_CLIENT_ZH_PREVIEW_PAGE` 仅用于切换初始页面。这两个变量都不影响正常使用，也不会读取额外用户数据。它们不是像素级自动化 UI 测试的替代品。

## 更新模型

检测每次启动都会重新执行；不需要订阅或在线清单。配方随应用发布，离线可用。官方客户端更新后，如果版本未覆盖或指纹不同，状态会变成“暂不适配”。项目维护者按新版本重新分析、锁定并发布新构建，而不是让旧工具下载并执行未经验证的代码。

`src/updater/` 保留发布页与兼容性摘要的类型边界，便于后续添加签名清单；当前版本**不会**静默联网检查或下载补丁。

## v0.2.0：统一客户端、供应商与用量

### 单一 ChatGPT 客户端

OpenAI 已将 Codex 桌面体验放入 ChatGPT 客户端。用户界面只渲染一个 `ClientKind::Codex` 适配器，并显示为“ChatGPT 桌面版”。内部 `Codex` 标识与配方路径保留，避免破坏 v0.1 的安装记录和脚本哈希。

### ChatGPT 重启

`platform/restart.rs` 先通过真实镜像路径枚举所有属于官方安装和受管副本的进程：

1. 用 `EnumWindows` 找到可见顶层窗口，按 PID 匹配后 `PostMessageW(WM_CLOSE)`；
2. 等待约 2.3 秒；
3. 对仍存活的受管 PID 调用 `OpenProcess(PROCESS_TERMINATE)` 与 `TerminateProcess`；
4. 等待进程树消失，再启动首选目标；
5. 汉化副本传 `--lang=zh-CN`；MSIX 原版用 `explorer.exe shell:AppsFolder\<Name>_<PublisherId>!App`，普通安装直接启动。

这是显式操作，UI 在运行中会先确认，并警告进行中的任务可能中断。

### 供应商存储

`%LOCALAPPDATA%\AIClientZH\providers.json` 保存：

```json
{
  "schema_version": 1,
  "providers": [{
    "id": "cz_deepseek_ab12cd34",
    "name": "DeepSeek",
    "base_url": "https://api.deepseek.com/v1",
    "api_key": "<secret>",
    "models": [{"id": "deepseek-chat", "input_price": 0.27, "output_price": 1.1, "cache_read_price": 0.07}],
    "selected_model": "deepseek-chat",
    "context_window": 128000,
    "reasoning_effort": "high"
  }],
  "active_id": "cz_deepseek_ab12cd34",
  "baseline_config": "<raw config.toml before first takeover>"
}
```

- 只保存用户自己填写的 API Key，没有内置共享 Key。
- `ProviderProfile` 的 Debug 实现固定把 `api_key` 输出为 `<redacted>`，界面只显示掩码输入框。
- 当前版本没有接入 DPAPI；文件权限依赖 Windows 用户目录 ACL，这是已披露限制。
- `active_id` 只是本工具上次写入的状态；界面每次还读取真实 `config.toml`，如果 provider 不匹配则显示“外部工具管理”，不会误报使用中。

### Config 事务与模型目录

`activate_profile` 流程：

1. 校验 URL、Key、模型、价格与范围；拒绝 HTTP 非回环地址、嵌入凭据、查询参数等。
2. 首次接管时先把原 config 保存到 `baseline_config` 并原子写 `providers.json`，再触碰 config。
3. 生成 `<data_root>\catalog\<provider-id>.json`。每个模型含 `slug`、`display_name`、推理档位、`visibility: "list"`、`supported_in_api: true`、上下文窗口、工具能力等 Codex Desktop 目录字段。
4. 用 `toml_edit` 保留注释、顺序与无关表，移除旧式顶层 `openai_base_url` / `experimental_bearer_token`，写入当前 provider 指针和模型目录路径。
5. 仅保留一个本工具管理的 `[model_providers.<cz_id>]`，其中 `wire_api = "responses"`、`requires_openai_auth = false`、Key 位于 `experimental_bearer_token`。
6. 写入失败时恢复原 config；成功后原子更新 store。

`restore_baseline` 只操作受管顶层键和本工具 provider 表。与“整文件覆盖”相比，它在撤销接管的同时保留其它工具和用户在接管期间添加的 MCP 等无关配置。受管键如果被其它工具并发修改，会按首次接管前快照恢复，这是刻意的优先级选择。

### WinHTTP 连接检查

`net/winhttp.rs` 用 raw-dylib 直接调用系统 `winhttp.dll`，不引入额外 TLS crate：

- 自动代理、TLS 校验与证书链由 Windows 负责；
- 仅支持用户显式触发的 GET `/models`；
- `Authorization` 只存在临时的 UTF-16 请求头中，不写日志；
- 设置连接/发送/接收超时，响应上限 4 MiB；
- 解析 401/403、404/405、2xx 与模型 ID 列表，给出可操作提示。

本地回环测试验证了实际 FFI 调用、Bearer Header 与响应读取；真实第三方 Key 未被用于自动测试。

### 本地用量解析

`usage.rs` 后台线程递归枚举 `~/.codex/sessions/**/*.jsonl`：

1. `session_meta` 提取 `model_provider` 与初始模型；
2. `turn_context` 更新当前模型/供应商；
3. `event_msg` 的 `token_count.info.total_token_usage` 读取累计 `(input, cached_input, output)`；
4. 与上一条累计值作饱和差分，非零增量记作一次请求，按 `(UTC date, provider, model)` 聚合；
5. 快照包含文件数、不可读文件数、按日记录，UI 在内存中按时间范围筛选、按供应商/模型再汇总；
6. 费用仅在本工具 store 中存在匹配 provider+model 单价时计算；`input − cached` 按输入价，缓存部分按缓存读价，输出按输出价。

回合中多次 `token_count` 的累计增长都被计入；完全重复的快照不计。该解析不读取/展示消息正文，不解析压缩格式；结果不是供应商账单。UI 通过独立事件加载，不阻塞渲染线程。

## v0.2.1：重启与供应商写入安全修订

### 重启控制与 CC Switch 对齐

v0.2.0 按客户端名预筛进程并直接终止 PID，缺少自身 PID 保证和终止前映像复核。v0.2.1 参考 CC Switch `services/desktop_app/{windows,process}.rs` 的安全模型改为：

1. `process::list_all()` 枚举所有可读取映像路径的进程；
2. `ProcessMatcher` 由官方/受管 EXE 的规范化绝对路径，以及安装根目录 + 允许文件名 `ChatGPT.exe` 组成；比较大小写不敏感并带目录分隔边界；
3. `matching_processes` 永远跳过 `std::process::id()`；
4. 关闭窗口的 `EnumWindows` 回调再次检查 PID、当前 PID 与实时映像；
5. 首次请求关闭后等待 5 秒；到期重新扫描处理 Electron 自动重启的 helper；仍存活的进程用 `OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_TERMINATE)` 打开，在**该句柄**上 `QueryFullProcessImageNameW` 复核路径后才 `TerminateProcess`，杜绝枚举后 PID 复用误杀；
6. 终止后再等最多 5 秒；报告无法退出的 PID，不盲目继续；
7. `explorer.exe` 从 `%SystemRoot%` 取绝对路径；所有子进程 `stdin/stdout/stderr=null` 且 `CREATE_NO_WINDOW`，避免控制台或句柄继承干扰 GUI。

自测分两层：隔离副本把 `PING.EXE` 复制成临时根目录的 `ChatGPT.exe` 及子目录同名 helper，断言两者关闭而真实 ChatGPT/运行中的汉化助手 PID 不变；真实 GUI QA 用环境变量 `AI_CLIENT_ZH_QA_RESTART=<报告路径>` 在发布进程内触发相同后台任务，报告写入后截图钩子正常出图，证明 UI 线程没有被 WM_CLOSE/Terminate 命中。

### 供应商写入与当前 CC Switch 的差异修正

当前 CC Switch `live/project/codex.rs` 的规则是：Bearer/EnvKey 第三方凭据的 `requires_openai_auth` 等于写完后盘上是否存在官方登录材料。它不决定 Bearer 使用（第三方 Key 仍写 provider 表），但会影响桌面客户端的登录界面/令牌刷新行为。

因此本工具：

- 只读同目录 `auth.json`，检查 `tokens.{id_token,access_token,refresh_token}`、`personal_access_token`、`agent_identity` 或 `OPENAI_API_KEY` 是否有非空材料；
- 有则写 `requires_openai_auth = true`，无则 `false`；绝不改写 `auth.json`；
- 保持 `experimental_bearer_token` 位于 `[model_providers.<id>]`，不写顶层 Key；
- 模型目录增加 `default_reasoning_summary = "none"`，与当前 CC Switch 生成的 Codex Desktop 自定义条目对齐。

官方 Codex CLI（从安装包复制的 0.180.0-alpha.5.1）作为独立黑盒验证器：

- `codex debug models` 接受工具生成的 `config.toml` + `model_catalog_json` 并列出探针模型；
- `codex exec` 使用工具生成的 provider 配置向本地 mock HTTP Responses 服务发出 `POST /v1/responses`，请求头携带生成的 Bearer 测试 Key，正文为指定探针模型；真实 CLI 接着把本次 mock 的 usage 写入 rollout，工具 `usage::collect_usage` 成功读取请求数与 Token；
- 真实 CC Switch 配置复制到临时 home 后做接管/恢复：原 provider 表及原凭据、模型、目录指针、语言与其它键保持，工具自己的探针 Key 不残留。

这些验证证明 Codex 配置路径与请求注入格式有效，但不等于每个第三方网关的模型/工具兼容性；仅 Chat Completions 网关仍需协议转换代理。

## v0.2.2：修复旧主进程逃脱与 explorer.exe 错误弹窗

真实复现表明 v0.2.1 仍不充分：

- 在受限自动化令牌中，Rust 进程的 `OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION)` 对较早启动的 ChatGPT 主进程/部分 worker 返回拒绝访问；v0.2.1 把路径读取失败直接过滤掉，只看到最新几个可读 worker。
- 它结束了可读 worker，却留下 Electron 主进程。主进程随后重建 renderer，界面出现应用错误/双实例异常。
- 作为兜底的 `Command::new("explorer.exe")` 在同样的令牌/桌面条件下初始化失败，用户看到 Windows 对话框 **`explorer.exe - 应用程序错误，0xc0000142`**。因此“助手没崩”并不代表重启正确。

v0.2.2 的设计修正：

1. **全量 PID**：`K32EnumProcesses` 获取系统全部 PID，即使无法打开其映像句柄也不会漏掉它们。
2. **未知不等于退出**：对已跟踪但暂时不能查询路径的 PID，用全量 PID 表判断；只有 PID 真正消失或路径已明确不匹配才移出跟踪集合。
3. **窗口归属兜底**：枚举顶层窗口，仅把 class 为 `Chrome_WidgetWin_*` 且标题精确为 `ChatGPT` / `ChatGPT - …` 的进程加入目标；这能识别无法读取映像路径的 Electron 主进程，同时不会命中标题为“ChatGPT 汉化助手”的自身窗口。当前 PID 永远排除。
4. **终止前复核**：窗口关闭消息发送前再次按实时映像或 ChatGPT 窗口身份验证 PID；强制终止在 `PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_TERMINATE` 的句柄上再次验证。
5. **停止不完整绝不叠加实例**：宽限期后若仍发现任何目标或无法确认旧进程已退出，直接报错；不调用启动器，避免第二个 Electron 实例或旧主进程重建 renderer。
6. **启动成功有证据**：只有观察到真实 ChatGPT 进程且存在其顶层窗口，才算启动成功。启动器的退出码、短暂进程或已有死亡残余都不算成功。
7. **移除 explorer.exe**：不再从助手创建 explorer.exe。官方 MSIX 按顺序尝试：
   - 每用户官方执行别名 `%LOCALAPPDATA%\Microsoft\WindowsApps\chatgpt-desktop.exe` 直接启动；
   - `cmd.exe /C start "" <alias>` 通过 Shell 解析同一别名；
   - 嵌套 PowerShell 的 `New-Object -ComObject Shell.Application; .ShellExecute(alias,...)`，委托已经运行的交互式 Explorer；
   - 普通安装/汉化副本仍直接启动对应 EXE。
8. **单实例**：`Local\ChatGPTHanHuaZhuShou.SingleInstance` 命名互斥体阻止同时运行多个助手。

## v0.2.3：模态、供应商能力、无价格目录与受管写入（覆盖前述定价描述）

本节覆盖前文 v0.2.0 的 `input_price / output_price / cache_read_price` 示例与费用计算：这些字段已从 `ModelSpec` 删除，旧 JSON 的未知价格字段由 serde 忽略，`providers.json` 下次保存不再输出；模型目录与 config 从不写价格，用量层只聚合请求与 Token。

- **模态**：`render_confirm / render_busy / provider_form::render` 不绘制覆盖层；CentralPanel 不再用 `add_enabled_ui(false)`。背景按钮操作由 `handle_client_action` 与供应商动作循环的模态守卫拦截。卡片内部对“已运行时的启动按钮”等单独设置的禁用状态是局部控件语义，不影响整页颜色。
- **运行状态**：`ClientInfo::is_running` 继续来自真实进程检测；卡片每次重绘都显示运行/未运行 pill 与信息带。启动和重启共用 `platform::restart::restart_chatgpt` 的停止（仅当存在目标）+启动流程，但启动按钮运行时禁用；日志、Toast 由 `App.launch_is_start` 区分。
- **供应商模型**：`ProviderProfile` 新增 `notes: String`、`api_format: ApiFormat::{Responses,ChatCompletions}`、`supports_long_context / supports_reasoning / supports_image_input`。旧 profiles 缺字段时分别默认 `"" / Responses / true / true / false`；schema_version 从 1 升到 2，仅用于文件演进。
- **模型发现**：`providers::discover_models(base_url,api_key,max)` 只在用户点击表单按钮的工作线程中调用 `GET /models`，15 秒超时，最多保留 512 个去重 ID；密码不写日志。测试连接与获取列表共享 WinHTTP 层，但前者检查已保存 profile，后者服务未保存草稿。
- **模型目录**：`catalog_for` 按能力分支构造。长上下文关：省略三个 context 字段；思考关：仅 `none`、`supports_reasoning_summaries=false`、默认/顶层 effort 为 `none`；图片关：`["text"]` 且原图 false。开启时才写 `context_window / max_context_window / effective_context_window_percent=95`、配置的 reasoning levels、`["text","image"]`。
- **接口格式**：Chat Completions 可保存、连接测试与发现模型，但 `activate_profile` 在读取/写入 config 前拒绝；不写虚假的 `wire_api`。原生写 `wire_api = "responses"`。
- **写入协议**：`providers::config::write_configuration` 负责 config 与 catalog。唯一 sibling temp（create_new）→ `write_all` + `sync_all` → rename；失败 55ms×1…6 退避重试。rename 失败后原文件回退写入并读回逐字节比对。只读位清除后恢复；成功/失败都清理临时文件。激活失败与状态保存失败用原始字节回滚；错误列出阶段，不伪装 ACL/令牌拒绝。
- **权限事实证明**：真实 config 的 DACL 对当前 Administrator 用户给 FullControl，主机直接写成功；但从自动化 job、Shell 或 WMI 派生的应用进程创建 sibling 与直接覆盖同文件都得到 `ERROR_ACCESS_DENIED`。这是进程可用令牌/沙箱边界，不是文件只读或 CC Switch 锁；v0.2.3 在触碰原件前失败并保留哈希。应用不能在自身权限内绕过；需要以具有写权限的普通交互式进程运行。
- **启动补充**：尝试别名直启时可带 `CREATE_BREAKAWAY_FROM_JOB`；Shell COM 除 PowerShell 回退外，还以手写 `IDispatch` vtable 调 `Shell.Application.ShellExecute(alias,"",parent,"open",1)`。自动化 job 中 CoCreateInstance 返回 `REGDB_E_CLASSNOTREG`，记录具体 HRESULT，不宣称成功。

验证边界：真实停止测试确认修复后的跟踪集合包含主进程（例如含 owning main window 的进程），停止完成后系统无任何 `ChatGPT.exe`。交互式 Windows Shell 通过官方别名成功启动一个全新主进程及 9 个子进程。自动化 DSH job 派生的助手进程不被允许执行 MSIX 包激活（三种别名启动方式均无法产生窗口），因此该 job 内不能同时验证“助手拉起”；助手会明确报告启动失败而不再产生 explorer.exe 弹窗。正常交互桌面运行的助手不属于该受限 job。

## v0.2.4：CC Switch 4.0.65 同款激活/路由与低完整性边界

本节覆盖 v0.2.2/v0.2.3 中“不创建 explorer.exe”“`cz_*` provider id 与 `AIClientZH\catalog`”等描述。

- **逆向证据**：本机 `E:\alltheexe\cc switch\cc-switch.exe` 产品版本 `4.0.65`，二进制内嵌 `src\services\desktop_app\windows.rs` 路径、`shell:AppsFolder\`、`explorer.exe`、`failed to spawn explorer.exe` 等字符串；与 CC Switch `v4.0.65` 源码一致。
- **启动**：`platform::restart::activation_command` 以 `%SystemRoot%\explorer.exe` 为程序、`shell:AppsFolder\<PackageFamilyName>!App` 为唯一参数，stdio 为空、`CREATE_NO_WINDOW`。`wait_for_process` 在 14 秒内轮询到目标映像即成功，随后 App 的 `start_scan` 刷新运行状态。`official_activation_id` 取 `PackageFullName` 的第一段包名与最后一段 PublisherId 拼成 AUMID（`OpenAI.Codex_26.1218.14179.0_x64__2p2nqsd0c76g0` → `OpenAI.Codex_2p2nqsd0c76g0!App`）。便携版与汉化副本直接启动 EXE。
- **停止**：沿用 v0.2.2 的 `WM_CLOSE` → 5 秒 → 同一句柄复核后 `TerminateProcess` → 5 秒；停止阶段与启动阶段解耦。
- **API 路由**：`providers::config` 固定 `ROUTE_ID = "custom"`、`CATALOG_FILENAME = "cc-switch-model-catalog.json"`。`activate_profile` 写顶层 `model_provider/model/model_reasoning_effort/model_catalog_json`，覆盖 `[model_providers.custom]` 为 `name/base_url/wire_api/requires_openai_auth/experimental_bearer_token`；`requires_openai_auth` 读取同目录 `auth.json`（只读）。旧 `cz_*` 表被删除。
- **目录快照**：`ProviderStore` schema 3 增加 `baseline_catalog: Option<String>`。首次接管同时快照 `config.toml` 与共享的 `cc-switch-model-catalog.json`；`restore_baseline` 先恢复 config 的受管键与 `[model_providers.custom]`（无则删除），再写回原目录内容（原不存在则删除新目录），最后清空两个快照字段。
- **低完整性根因**：DSH 工作区内文件以 Low 完整性标签运行（进程令牌 `S-1-16-4096`，即使父 Shell 为 High）；复制到 `C:\ProgramData\...` 后为 High（`S-1-16-12288`）。Low 进程直接/间接拉起 `explorer.exe` 得到 `0xC0000142`，WMI `0x80041003`、AAM `0x80070005`、ShellExecuteEx 挂起。`platform::windows::running_at_low_integrity()` 用 `GetTokenInformation(TokenIntegrityLevel)` 判断 ≤ Low；界面顶部提示复制到普通目录，`launch_target` 与 config 写入错误也给出同样提示，避免 14 秒空等与误导性报错。

## v0.2.5：精简供应商表单、供应商名称解析与图标/按钮

- **供应商表单**：`ui/provider_form.rs` 删除名为“模型列表 *”的已配置模型框；页面只保留一份 `shown = discovered + manual_only` 列表。`全选模型 / 取消全选` 位于标题右侧同一 `horizontal` 行，`已选 N / 64` 紧随其后。`ScrollArea` 使用 `AlwaysVisible` 滚动条、8px 非浮动宽度、22px 行高与 4px 行距，视口 156px，恰好显示 6 个模型。`PRESETS` 仅保留名称与 Base URL，`apply_preset` 不再构造 `models`。
- **占位符透明度**：`theme::apply` 中的 `visuals.weak_text_color = Some(TEXT.gamma_multiply(0.30))` 统一覆盖 `TextEdit::hint_text` 使用的 `weak_text_color()`（原 `weak_text_alpha = 0.6`，减半为 0.30）。
- **用量供应商名称**：`ui/usage.rs` 提取纯函数 `resolve_provider_name(store, raw)`。查找顺序：直接 profile id → `raw == "custom"` 时 `active_id` 对应 profile 的 `name` → 仅一个 profile 时用该名称 → “当前接入的供应商”；`openai`、`unknown` 与其它外部 id 保持原有映射。`provider_display_name` 仅委托该函数，单元测试无需构造 App。
- **图标**：`resources/icons/*` 由本机 `OpenAI.Codex_26.1218.14179.0_x64__2p2nqsd0c76g0\app\resources\default_app\icon.png`（1024×1024 RGBA）经 Pillow LANCZOS 生成：`app.ico` 含 16/24/32/48/64/128/256 七个尺寸；`logo-128.rgba` 为 65,536 字节原始 RGBA。`build.rs` 继续通过 `winresource` 嵌入 `app.ico`。
- **按钮**：新增 `theme::toolbar_button`（CARD 填充、青色描边、18px 圆角、bold 13px、最小 104×36）；工作台“重新检测”、用量“刷新统计”、供应商页“重启 ChatGPT”改用该样式。`↻`（U+21BB，内置字体缺少字形）从全部源码与教程文案中删除。

## v0.2.6：模型列表去残留、圆角控件与每模型自定义名称

- **获取后清理**：`ModelsFetched` 成功后调用 `providers::retain_available_models(&mut form.models, &discovered, &manual_models)`，仅保留 API 返回或本次编辑手动添加的模型；`display_names` 同步清理。`ProviderForm.manual_models` 只记录本次手动添加的 ID；模板（`PRESETS`）只含名称与 Base URL。
- **列表显示**：`shown = discovered + form.models 中不在 discovered 的项`。新建表单未获取时为空；编辑已保存供应商时先显示已保存选中项；获取后过期项已被清理，剩余的非 API 项即手动添加项。
- **自绘模型行**：`model_row` 用 `allocate_exact_size(24px, Sense::hover)` + `interact` 拆分两个点击区域：左侧 `model-toggle`（勾选/取消）与右侧 `model-rename`（打开重命名弹窗），互不重叠。`paint_rounded_check` 绘制 16px、5px 圆角方框与白色对勾。`rounded_check` 用于“拓展思考 / 图片输入”。
- **每模型显示名称**：`ProviderProfile` 新增 `max_output_tokens: Option<u64>` 与 `display_names: BTreeMap<String, String>`（schema 仍为 3，均带 serde 默认值，旧 `providers.json` 兼容）。`normalize_and_validate` 清理未选中模型的名称并拒绝超过 60 字符或含控制字符的名称。`catalog_for` 使用 `display_names[model.id]` 作为 `display_name`/`description`，并在 `max_output_tokens` 为 `Some` 时写入该键。
- **Token 输入**：`ProviderForm` 用 `context_window_input` / `max_output_tokens_input` 字符串保存输入；`providers::parse_token_limit` 接受空串（未设置）、纯数字、千分位、`128k`、`1.5M`；`into_profile` 将上下文窗口非空映射为 `supports_long_context = true` 并校验 4096–4,000,000，最大输出校验 1–4,000,000。
- **圆角主题**：`theme::apply` 为 `widgets.{noninteractive,inactive,hovered,active,open}.corner_radius = 8`；`widgets.inactive.fg_stroke = MUTED` 使 solid 滚动条滑块（`ScrollStyle.foreground_color = true`）在浅色背景上可见；`provider_form::style_scrollbars` 设 `floating = false`、`bar_width = 8`、`bar_inner_margin = 4`、`bar_outer_margin = 2`。

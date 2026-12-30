# 更新日志

## v0.2.8 — 2026-12-30

### 交流群页面写入真实链接

- “交流群”页面新增“社区与教程链接”卡片，三行并排展示链接说明、完整 URL 与打开按钮：
  - **GitHub 仓库**：`https://github.com/GuokeTnT/ChatGPT-chinese/tree/main`（按钮“打开仓库 →”）
  - **新手必看**：`https://eztalk.cc/docs/doc-dny1t6sh1702`（按钮“打开教程 →”）
  - **汉化交流群**：`https://eztalk.cc/docs/doc-dny1rvyxrcu1`（顶部主按钮“打开汉化交流群 →”及链接行按钮“打开交流群 →”）
- 点击按钮通过默认浏览器打开对应 HTTPS 地址；链接文字支持悬停查看完整 URL。
- 页面文案由“GitHub Discussions”更新为新仓库与“新手必看”说明。
- `src/model.rs` 常量更新：`REPOSITORY_URL = https://github.com/GuokeTnT/ChatGPT-chinese`、`REPOSITORY_PAGE_URL = .../tree/main`、`GUIDE_URL = https://eztalk.cc/docs/doc-dny1t6sh1702`、`COMMUNITY_URL = https://eztalk.cc/docs/doc-dny1rvyxrcu1`。
- 同步更新：教程页“完整文档”改为“新手必看”，设置页“项目主页”改为新仓库；`Cargo.toml` 的 `repository`、README 的 clone 地址与待办说明、`.github/ISSUE_TEMPLATE/config.yml` 的教程链接、发布清单说明。

### 验证

- `cargo fmt --check`、严格 `cargo clippy --all-targets -- -D warnings` 通过；`cargo test --locked` 为 **35 passed，0 failed，6 ignored**（新增 `community_links_match_the_published_destinations` 校验 3 个真实地址与 HTTPS）。
- 发布 EXE 二进制中可检索到三条完整 UTF-8 URL；v0.2.8 发布构建实际渲染交流群页面截图并正常退出。
- 最终发布构建 GUI 重启冒烟：`ok / was_running=true / closed_pids=10 / package_activation=true`，ChatGPT 主窗口恢复。

## v0.2.7 — 2026-12-30

### Apple 简约黑白界面（参考 ui-ux-pro-max Minimalism & Swiss Style）

- **单一黑白灰配色**：`theme.rs` 全部语义色重映射为中性灰阶——`TEXT #1D1D1F`、`BG #F5F5F7`、`CARD #FFFFFF`、`SOFT #F2F2F7`、`BORDER #D2D2D7`、`MUTED #515154`、`FAINT #6E6E73`、`ACCENT/SUCCESS #1D1D1F`；不再使用青绿、蓝紫、橙色或绿色强调色。
- **白色侧边栏**：侧边栏由深蓝改为白底 + 右侧 1px 分隔线；导航选中项为浅灰圆角底 + 左侧黑色指示条，编号与底部版本信息改为中性灰。
- **按钮**：主按钮黑底白字；次按钮与顶部工具按钮（重新检测 / 刷新统计 / 重启 ChatGPT）白底、灰色 1px 描边、圆角胶囊；文字链接为纯黑。
- **卡片**：白底、1px `#D2D2D7` 描边、14–16px 圆角、仅保留 1px 偏移 10px 模糊的极淡阴影（由 5px/24px 降低）。
- **客户端卡片**：状态标签统一为黑/灰；头像徽标为黑底白字；运行状态条为浅灰或白底。
- **供应商页**：头像改为 5 档中性灰/墨色；接口格式与模型标签统一浅灰底深灰字；当前路由状态条为浅灰底 + 灰色描边；警告/成功/危险色全部退化为黑或深灰，仅靠文字与形状区分。
- **供应商表单**：选中复选框为黑底白色对勾，未选中为白底灰描边；模型行悬停浅灰；名称按钮浅灰底；手动添加/重命名弹窗白底灰描边。
- **用量统计**：首个指标卡改为黑底白字；图表背景 `SOFT`，柱体纯黑；其余卡片白底灰边。
- **设置页**：日志面板由深蓝底改为浅灰底 + 灰描边 + 深色等宽文字；头像方块黑底白字；所有状态标签中性化。
- **教程与交流群**：步骤序号圆与聊天气泡插画改为黑/灰；实验性提示不再使用橙色。
- **Toast**：成功/信息为近黑底白字，错误为深灰底白字。
- **输入框聚焦态**：`selection.stroke` 改为 `TEXT`（原为白色，在白底上不可见），选中文字底色改为浅灰 `#D1D1D6`，保证黑色输入文字可读。
- 保留 v0.2.6 全部功能与布局：6 行模型列表、圆角滚动条、自定义名称弹窗、上下文窗口与最大输出 Token 并排输入、拓展思考/图片输入并排。

### 验证

- `cargo fmt --check`、严格 `cargo clippy --all-targets -- -D warnings` 通过；`cargo test --locked` 为 **34 passed，0 failed，6 ignored**。
- 发布构建在普通目录副本上渲染 12 张截图（工作台、模型供应商、空表单、4 模型表单、12 模型表单、重命名弹窗、手动添加弹窗、编辑已保存供应商、用量、教程、交流群、设置）并全部正常退出。
- 对 12 张截图做饱和度像素统计：高饱和像素（通道差 > 28）占比均为 **0.00%–0.01%**（仅抗锯齿边缘个别像素），确认界面为黑白灰单色。
- 最终发布构建 GUI 重启冒烟：`ok / was_running=true / closed_pids=10 / package_activation=true`，ChatGPT 主窗口恢复。

## v0.2.6 — 2026-12-30

### 获取模型列表修复

- 修复“接口只返回 4 个模型，列表却多出一个 `deepseek-chat`”：`ModelsFetched` 成功后调用 `providers::retain_available_models`，只保留本次 API 返回的模型与本次编辑中手动添加的模型（`ProviderForm.manual_models`）；旧预设、旧默认模型和过期选中项不再残留。
- 编辑已保存供应商时，首次获取前仍显示已保存的模型；获取后同样按新结果清理。快速模板只填名称与 Base URL，不注入任何模型。

### 模型列表 UI（参考 CC Switch 行式模型编辑）

- 自绘 24px 行：16px 圆角复选框（选中为青绿色 `ACCENT` 圆角方框 + 白色对勾，未选中为白底 1.2px 圆角描边），模型 ID 13.5px 等宽字体，悬停整行显示浅青圆角高亮。
- 每行右侧增加“自定义名称”按钮（已有名称时显示青绿色名称标签）；点击后弹出“自定义模型显示名称”窗口，可保存、清除名称或取消，Enter 保存。名称存入 `ProviderProfile.display_names`（`BTreeMap<model_id, name>`），生成模型目录时写入 `display_name` 与 `description`；未设置时回退为模型 ID。名称最多 60 字符，拒绝控制字符，保存时自动清理未选中模型的名称。
- 模型列表一次完整显示 6 行（24px 行高、3px 行距、162px 视口）；模型多于 6 个时显示右侧 8px 圆角竖向滚动条，不足 6 个时不显示。
- 修复滚动条滑块与背景同色而不可见的问题：`ScrollStyle.foreground_color = true`，并将 `widgets.inactive.fg_stroke` 调整为 `MUTED`，滑块为可见的蓝灰色圆角胶囊。
- 复选框点击区域与右侧“自定义名称”按钮不重叠：点击名称按钮不会同时切换勾选。

### 长上下文、最大输出 Token 与并排开关

- 去掉“长上下文”复选框，只保留“上下文窗口（Token）”输入框，占位提示“例如128000”；留空即不写入 `context_window` / `max_context_window` / `effective_context_window_percent`，填写后写入（4096–4,000,000）。
- 同一行右侧新增“最大输出 Token”输入框，占位提示“例如32000”；留空不设置，填写后写入 `ProviderProfile.max_output_tokens` 与模型目录条目的 `max_output_tokens`。
- 两个输入框都支持纯数字、千分位以及 `128k` / `32k` / `1.5M` 简写（`providers::parse_token_limit`），非法输入在保存时给出中文错误。
- “拓展思考”与“图片输入”改为自绘圆角开关并排一行；开启思考时在同一行显示思考强度下拉。

### 全局圆角

- `theme::apply` 为 `widgets.{noninteractive,inactive,hovered,active,open}.corner_radius` 统一设置 8px 圆角，覆盖 TextEdit 输入框、复选框、下拉框、按钮和滚动条。
- 模型列表容器、弹窗、提示框使用 10–16px 圆角。

### 验证

- `cargo fmt --check`、严格 `cargo clippy --all-targets -- -D warnings` 通过；`cargo test --locked` 为 **34 passed，0 failed，6 ignored**（新增 token 简写解析、`retain_available_models` 丢弃 `deepseek-chat`、`display_name` / `max_output_tokens` 目录输出、表单可选 token 限制与名称保存 4 项测试）。
- 发布构建在普通目录副本上渲染 11 张截图并全部正常退出：工作台、模型供应商、空表单、4 个接口模型、12 个模型（滚动条）、重命名弹窗、手动添加弹窗、编辑已保存供应商、用量、教程、交流群。
- 像素检查：4 模型表单只出现 4 行（2 行选中青绿色 + 2 行未选中圆角描边，行距 40 设备像素 ≈ 27 逻辑像素）；12 模型表单恰好显示 6 行并出现右侧蓝灰色滚动条滑块。
- 隔离环境端到端启用：`display_names` 写入目录 `display_name`，`max_output_tokens = 32000` 与 `context_window = 128000` 正确写入；`restore` 后旧 `config.toml` 与原目录恢复。
- 最终发布构建 GUI 重启冒烟：`ok / was_running=true / closed_pids=9 / package_activation=true`，ChatGPT 主窗口恢复。

## v0.2.5 — 2026-12-30

### 供应商表单

- 删除“模型列表（已选 N / 64）”和已配置模型框，表单只保留一份可勾选模型列表：来自 `GET /models` 的接口模型在前，手动添加的模型追加在后。
- 接口返回模型标题与“全选模型 / 取消全选”按钮紧邻并排；列表同时显示“已选 N / 64”。
- 模型列表使用 13.5px 等宽字体、8px 常显竖向滚动条、22px 行高与 4px 行距；视口一次完整显示 6 个模型，其余通过滚轮或拖动滚动条查看。
- 快速模板（DeepSeek / OpenRouter / 硅基流动）只填入名称与 Base URL，不再写入 `deepseek-chat`、`openai/gpt-4o-mini` 等默认模型；模型只能由 API 返回或手动添加。
- 长上下文、拓展思考、图片输入三个复选框与其数值控件合并为同一行；“启用长上下文”等说明收进悬停提示。
- 所有输入框占位提示（hint text）透明度从默认 60% 降到 30%（降低 50%），在 `theme::apply` 中通过 `Visuals::weak_text_color` 统一设置。

### 用量统计

- “按供应商与模型”中的 `custom` 行现在解析为当前启用的供应商名称（`active_id` 对应 profile 的 `name`）；旧 `cz_*` 行仍按 id 解析。未记录 `active_id` 且只有一个供应商时也映射到该供应商；多供应商且无 active 时显示“当前接入的供应商”。
- 新增单元测试覆盖 `custom → 供应商名称`、单供应商回退与旧 id 映射。

### 图标与按钮

- 应用图标改为从本机 ChatGPT 桌面客户端提取的官方图标（1024×1024 `resources/default_app/icon.png`）：重新生成 `app.ico`（16/24/32/48/64/128/256 多尺寸）、`app-logo.png`、`app-256.png`、`app-64.png` 与 128×128 原始 RGBA 窗口图标。
- 去掉“↻”符号（内置字体没有该字形，界面显示为 `?`）：`重新检测`、`重启 ChatGPT`、`刷新统计` 均为纯文字按钮。
- 工作台右上“重新检测”、用量页右上“刷新统计”、供应商页右上“重启 ChatGPT”统一改为青绿色描边胶囊按钮（`theme::toolbar_button`），高度 34–36px。

### 验证

- `cargo fmt --check`、严格 `cargo clippy --all-targets -- -D warnings` 通过；`cargo test --locked` 为 **30 passed，0 failed，6 ignored**（新增预设不注入模型、`custom` 用量行显示供应商名称两项测试）。
- 发布构建实际渲染普通目录副本的 8 张界面截图（工作台、模型供应商、空表单、获取 12 个模型后的表单、手动添加弹窗、用量、教程、交流群）；截图确认 6 行模型完整可见、滚动条存在、右上按钮与全部占位符正常。
- 用量截图使用 `model_provider="custom"` 的会话与 `active_id` 供应商配置生成，表格“供应商”列显示为 `E2E Final 供应商`。
- 发布 EXE 的 `ExtractAssociatedIcon` 返回 32×32 OpenAI 图标；`ProductVersion` / `FileVersion` 均为 `0.2.5`。

## v0.2.4 — 2026-12-30

### 逆向本地 CC Switch 4.0.65：启动与重启

- 逆向对象：`E:\alltheexe\cc switch\cc-switch.exe`，产品版本 `4.0.65`。可执行文件内含 `src\services\desktop_app\windows.rs` 等路径字符串；逐项对照其 `v4.0.65` 标签源码后在本地实测。
- CC Switch 对 MSIX 应用不直接 `CreateProcess` 包内 EXE，也不走执行别名或 `Shell.Application` COM；它启动 `%SystemRoot%\explorer.exe`，唯一参数为 `shell:AppsFolder\<PackageFamilyName>!<AppId>`（本机为 `shell:AppsFolder\OpenAI.Codex_2p2nqsd0c76g0!App`），标准输入输出全部重定向到空设备并加 `CREATE_NO_WINDOW`。
- CC Switch 的重启 = 先安全停止旧进程（顶层窗口 `WM_CLOSE` → 等待 5 秒 → 对同一句柄复核映像后终止 → 再等 5 秒），再执行上述 Explorer 激活；`explorer.exe` 成功创建即视为交接成功。
- 本工具 `launch_target()` 现按同一机制实现：未汉化官方 MSIX 一律 `explorer.exe shell:AppsFolder\...`，启动后轮询到目标进程出现即返回，避免客户端还在初始化就被误判失败；便携版与汉化副本仍直接启动对应 EXE。
- 移除不再使用的进程内 `IDispatch Shell.Application`、执行别名直启、`cmd start` 别名等失败路径，报错信息相应简化。
- 低完整性（受限目录/沙箱）检测：进程令牌完整性 ≤ Low 时，Windows 会以 `0xC0000142` 拒绝新建的 `explorer.exe`；此时直接给出可操作提示，不再空等 14 秒或误报“已发送激活请求”。

### API 接入对齐 CC Switch

- `config.toml` 路由改为与 CC Switch 一致：顶层 `model_provider = "custom"`、`model = "<首个模型>"`、`model_reasoning_effort`、`model_catalog_json = "<codex home>\cc-switch-model-catalog.json"`；不再按供应商 ID 生成 `model_provider = "cz_..."`。
- 唯一路由表固定为 `[model_providers.custom]`，字段 `name`、`base_url`、`wire_api = "responses"`、`requires_openai_auth`、`experimental_bearer_token`（API Key 写在此处，与 CC Switch 4.0.65 一致）。
- `requires_openai_auth` 仅在 `auth.json` 中检测到官方登录材料时为 `true`；本工具从不修改或删除 `auth.json`。
- 模型目录写到 Codex 主目录的 `cc-switch-model-catalog.json`（不再写到 `%LOCALAPPDATA%\AIClientZH\catalog\`）；首次接管前快照原目录内容到 `providers.json.baseline_catalog`，恢复时连同原 `[model_providers.custom]` 表与目录一起还原，避免覆盖 CC Switch 自己的目录。
- 旧版按 `cz_*` 供应商 ID 写入的受管表在启用/恢复时清理。

### 供应商表单精简

- 名称与备注并排一行；接口格式与 API Key 并排一行；获取模型列表与“手动添加模型”按钮并排一行。
- 去掉常驻的手动添加输入框和“默认模型”选择；点击“手动添加模型”才弹出输入模型 ID 的对话框（Enter 或“添加”提交）。
- 已配置模型列表只保留模型名与“移除”；第一个模型自动作为 `model` 写入配置。
- 获取到的模型列表：13.5px 等宽字体、独立滚动区域、始终显示的竖向滚动条、右上角“全选模型 / 取消全选”切换，最多 64 个。
- 启用长上下文、支持拓展思考、支持图片输入三个复选框并排一行；仅在启用时于下一行显示上下文窗口数值与思考强度下拉，其余说明收进悬停提示。

### 验证

- `cargo fmt --check`、严格 `cargo clippy --all-targets -- -D warnings` 通过；`cargo test --locked` 为 **28 passed，0 failed，6 ignored**。
- 指定真实 `codex.exe` 后额外运行两项 ignored 测试并通过：`codex debug models` 读出生成的 `custom` 路由与模型目录；`codex exec` 向本地 mock 发出带 `Authorization: Bearer` 的 `POST /v1/responses`。
- 真实发布构建副本（普通目录、High 完整性）GUI QA：ChatGPT 运行中触发重启 → `ok / was_running=true / closed_pids=9 / package_activation=true`，结束后 ChatGPT 进程与窗口均存在。
- 真实发布构建副本（普通目录）启用/恢复供应商：写入后的 `config.toml` 与 `cc-switch-model-catalog.json` 字段与 CC Switch 形状一致；恢复后原 `[model_providers.custom]` 与原目录逐字节回来。
- **环境边界**：本工作区的可执行文件被 Windows 以 Low 完整性运行（令牌 `S-1-16-4096`），从其中启动 `explorer.exe` 会得到 `0xC0000142`，ShellExecute/COM/WMI/AAM 同样被拒绝；复制到 `C:\ProgramData\...` 后为 High（`S-1-16-12288`），以上两条链路立即通过。因此请把发布 EXE 复制到普通目录后运行；界面在低完整性下会直接显示提示条。

## v0.2.3 — 2026-12-30

### 运行状态与独立启动

- 工作台卡片右上与信息区始终显示“● 运行中”或“○ 未运行”；不再只在运行时出现黄色提示。
- 未汉化客户端新增独立“▶ 启动 ChatGPT”。它会先确认没有目标进程存活，再调用与重启相同的安全启动路径；运行中按钮禁用，不会重复拉起。重启仍是独立按钮并保留中断确认。
- 启动/重启日志与失败提示区分“启动失败”和“重启失败”，不再在只需启动时误称重启。
- MSIX 启动尝试增加 `CREATE_BREAKAWAY_FROM_JOB`，并新增直接的原生 `IDispatch Shell.Application.ShellExecute` 调用；仍不创建 `explorer.exe`。

### 去掉弹窗灰度

- 删除确认、表单、处理中三类弹窗的全屏黑色半透明遮罩。
- 删除 `ui.add_enabled_ui(interactive, …)` 对整个页面的全局禁用淡出；背景保持原色。
- 模态期间由 App 操作守卫阻止后台业务动作；表单内的独立禁用按钮不属于全屏变灰。

### 供应商表单对齐 CC Switch 使用习惯

- 字段：名称、备注、Base URL、接口格式、API Key、获取模型列表、手动添加模型、已配置模型与默认模型、长上下文窗口开关及窗口大小、支持拓展思考及默认强度、支持图片输入。
- 获取模型列表在后台线程直接请求填写的 `GET /models`，返回 ID 去重后以可勾选列表展示；可手输模型 ID 后点击按钮或按 Enter 添加，最多 64 个。
- 长上下文关闭：目录完全不写 `context_window`、`max_context_window`、`effective_context_window_percent`，由客户端使用默认值。
- 拓展思考关闭：只用 `none`，不写所选强度，不声明 reasoning summaries；关闭图片输入：`input_modalities` 只写 `["text"]`，不声明原图支持。
- 接口格式支持 OpenAI Responses 与 OpenAI Chat Completions。两者都可保存、测试连接和获取模型；原生启用只写 Responses，Chat Completions 会明确提示需要兼容转换层，不伪装成可用配置。
- 旧版 providers.json 自动兼容：缺少的新字段使用默认值，旧单价字段被忽略并不再写回。

### 移除单价与费用

- 删除供应商表单的价格输入、存储字段、模型目录/配置输出中的任何价格字段、旧 `pricing_map` 与估算费用函数。
- 用量页改为总 Token、请求数、缓存读取、平均每次请求 Token；明细表移除费用列，口径说明明确不记录也不估算费用。

### config.toml 写入

- 写入改为同目录唯一临时文件（create_new）→ 写入并 `sync_all` → 原子 rename；替换前不截断原文件。
- 对 `ACCESS_DENIED` / `SHARING_VIOLATION` / `LOCK_VIOLATION` 短暂退避重试；不共享 DELETE 时再回退到直接写入并读回校验。
- 临时取消只读属性后再恢复；失败的临时文件会清理；写入失败或后续状态保存失败时用原字节回滚。
- 错误信息区分创建临时文件、原子替换、回退写入三个失败阶段，并说明保留原配置；若进程令牌连目录创建/原文件写入都被拒绝，不会错误声称已修复权限。
- 新增真实独占读锁（PowerShell `FileShare.Read`）重试、只读属性往返、原子目录清理、Chat Completions 拒绝写入、能力开关/无价格目录测试。

### 验证

- `cargo fmt --check`、严格 `cargo clippy --all-targets -- -D warnings` 通过。
- 常规回归 **25 passed, 0 failed, 6 ignored**。
- 新增 4 项测试覆盖目录开关与无价格输出、只读 config、真实短暂独占锁重试、Chat Completions 拒绝。
- 真实机器 `%LOCALAPPDATA%\\AIClientZH\\providers.json` 中你已保存的供应商可被 v0.2.3 读取；未修改其 ID、模型或 Key。
- **权限边界实测**：由本自动化 job/Shell/WMI 派生的应用进程可以读取真实 config，但创建同目录临时文件和直接写入均被系统拒绝；应用按设计保留原始文件并报告具体阶段。主机高权限工具可写。应用不会绕过 Windows 令牌/沙箱限制；正常拥有该文件写权限的交互式账户才能完成启用。同一自动化 job 内原生 COM 返回 `REGDB_E_CLASSNOTREG`，仍未在该 job 内完成助手自动拉起，普通交互 Shell 已验证可直接启动。

## v0.2.2 — 2026-12-30

### 修复：“重启 ChatGPT”留下旧主进程并弹出 explorer.exe 0xc0000142 应用程序错误

截图与进程检查确认弹窗为 `explorer.exe - 应用程序错误 / 0xc0000142`，不是 v0.2.2 自身崩溃。根因有三层：

- v0.2.1 的进程枚举在受限自动化令牌下只能读取部分较新的 worker 子进程，漏掉 ChatGPT Electron 主进程及更早的 worker；结束可见子进程后旧主进程仍在并重建 renderer，表现为客户端异常/双实例错误。
- “路径查询失败”被当作“进程已退出”，导致仍在运行的受保护主进程逃过等待。
- 旧启动链会从助手直接创建 `explorer.exe` 作为兜底，在这种令牌/环境下 explorer 初始化失败，弹出用户截图中的 `explorer.exe - 应用程序错误 (0xc0000142)`。

### 修复内容

- 进程枚举改用 `K32EnumProcesses` 全量 PID；无法读取映像路径不再视为退出，而是按 PID 仍存在保守处理。
- 增加 ChatGPT 顶层窗口身份兜底（`Chrome_WidgetWin_*` 且标题为 ChatGPT），即使主进程映像不可读也能将其纳入受管集合并发送关闭请求；不包含汉化助手自身或其它窗口。
- 在发出关闭消息前与终止前继续复核窗口/PID/映像；终止失败时若仍有任何存活目标即中止，**绝不叠加第二个 Electron 实例**。
- 启动成功必须观察到一个真实 ChatGPT 顶层窗口，而不是只看 launcher 的退出码或瞬时子进程。
- 完全移除 `explorer.exe` 启动路径。官方 MSIX 优先直接启动每用户 `chatgpt-desktop.exe` 执行别名，再依次尝试 `cmd start` 别名、已有 Explorer 的 `Shell.Application.ShellExecute` 别名与普通 EXE 直启；失败给出具体尝试记录。
- 增加每用户命名互斥体，只允许一个 ChatGPT 汉化助手实例运行，避免多个窗口并发重启同一客户端。
- QA 钩子支持可执行文件旁临时的 `qa-restart.txt`（不随发布包分发、程序自身不创建），使真实 GUI 可由交互式 Explorer Shell 启动后自动测试。

### 验证与边界

- 常规测试 21 passed；隔离测试证实只结束临时目标根目录中的进程，不结束当前助手、真实 ChatGPT 或其它进程。
- 真实停止阶段测试：修复后的进程集合包含 ChatGPT 主进程 PID 与可见 worker（`matched before restart` 含 5 个，实际客户端树共 10 个进程）；停止完成后系统中无残留 ChatGPT 进程，未再发生旧主进程重建 renderer。
- 交互式 Windows Shell 已验证可以通过官方 `chatgpt-desktop.exe` 别名重新启动全新的 ChatGPT 主进程及完整进程树。
- **限制**：当前自动化 DSH job 的子进程（包括 WMI/Shell 启动的助手）不允许执行包激活；因此在本自动测试环境中无法把“助手内部重新拉起官方 MSIX”与停止阶段合并成一次通过的端到端测试。助手会明确报告启动失败并且不再弹出 explorer.exe 错误；普通交互桌面双击运行不受该 job 限制。此边界已写入验证记录，不宣称已在受管 job 中观察完整自动重启。

## v0.2.1 — 2026-12-30

### 修复：重启 ChatGPT 时汉化助手自身退出

- 重写 `platform/restart.rs`，按 CC Switch Windows 桌面控制器模型实现进程安全。
- 枚举全部进程的真实映像路径，不再按进程名粗筛；严格匹配官方安装/受管副本的精确 EXE 与根目录内允许的 `ChatGPT.exe`。
- 在所有匹配、窗口消息、终止和等待阶段显式排除当前进程 PID；终止前在同一个 `OpenProcess` 句柄上重新查询映像，防 PID 复用误杀。
- 先请求全部目标顶层窗口关闭，Windows 宽限期提高到约 5 秒；之后才终止仍然匹配的进程并再等 5 秒。
- `explorer.exe` 使用系统目录绝对路径，子进程重定向标准句柄并隐藏控制台；启动后保留观察时间。
- 新增 QA 钩子实际驱动发布 GUI 进程完成重启并继续存活到截图；旧版窗口和其它进程不受影响。

### 优化：第三方 Responses 供应商写入

- 对照当前 CC Switch：`requires_openai_auth` 不再恒为 false，而是检测 `auth.json` 是否含官方 OpenAI 账号材料；存在官方登录时写 `true`，第三方 Bearer 仍来自 `experimental_bearer_token`。工具只读 `auth.json`，不修改也不记录。
- 模型目录补充 `default_reasoning_summary: "none"`，其余字段继续对齐当前 Codex Desktop/CC Switch 客户端目录模型。
- 保持首次接管前快照、只保留一个受管 provider 表、保留其它工具 provider/MCP/插件/语言设置的既有策略。

### 新增验证

- 实际 GUI 发布进程重启测试：成功关闭 4 个真实 ChatGPT 进程，通过 `shell:AppsFolder` 启动新进程，汉化助手存活并输出报告。
- 官方 `codex.exe debug models` 实际读取工具生成的配置与模型目录，找到自定义模型。
- 官方 `codex.exe exec` 通过工具生成的配置向本地 mock Responses 服务发出 `POST /v1/responses`，携带正确 Bearer 与模型；生成的官方 rollout 又被本工具用量解析器正确统计。
- 用当前机器真实 CC Switch `config.toml` 的临时副本验证“接管→切换→恢复”，外部 provider 表/凭据、语言与其它设置不变，工具 Key 不残留。
- 常规测试增至 21 passed；6 个显式 ignored 集成测试全部实际通过。

## v0.2.0 — 2026-12-29

### 更名为 ChatGPT 汉化助手

- 产品名、窗口标题、EXE 资源、关于页、文档与截图统一为“ChatGPT 汉化助手”。
- 工作台合并为单一 **ChatGPT 桌面版**（Codex 智能体与对话统一客户端），移除“两个客户端”的旧展示；内部适配器/数据目录保持兼容。

### 新增：安全重启 ChatGPT

- 工作台与模型供应商页新增“↻ 重启 ChatGPT”。
- 先向可见窗口发送关闭请求，宽限等待后结束仍存活的受管进程，再启动当前首选版本（汉化副本或官方客户端）。
- 运行中必须确认，明确提示任务中断风险；仅匹配官方安装/受管副本路径。
- 启动官方 MSIX 时使用 `shell:AppsFolder` 激活以保留包身份。

### 新增：模型供应商（类似 CC Switch）

- 供应商增删改、启用/切换、恢复接入前配置；API Key 默认掩码，Debug/日志/诊断脱敏。
- DeepSeek / OpenRouter / 硅基流动快速模板；支持自定义 HTTPS Base URL、多个模型、默认模型、上下文窗口、推理强度。
- 首次接管先保存 config 快照；写入 `model_provider`、`model`、`model_catalog_json`、`[model_providers.<id>]`，移除旧式顶层覆盖键。
- 生成本地模型目录供桌面选择器读取；只启用一个受管 provider 表，保留其它工具设置与注释。
- WinHTTP 原生连接测试 GET `/models`，区分认证失败、模型列表不可用、2xx 与模型缺失。
- 声明限制：只支持原生 Responses API；不内置本地代理/Chat Completions 转换；不修改 `auth.json`。

### 新增：用量统计

- 解析本机 Codex rollout JSONL 的累计 Token 计数，按请求增量、日期、provider、模型聚合。
- 今日/近 7 天/近 30 天/全部筛选；汇总 Token、请求、缓存命中、估算费用；每日柱状图与明细表。
- 费用按供应商卡片填写的 USD/百万 Token 单价估算；无单价/外部提供商标记 $0；不代表供应商账单。
- 仅支持未压缩 JSONL；不读取/上传聊天正文。

### 界面与文档

- 侧栏新增“模型供应商”“用量统计”，教程覆盖汉化、重启、供应商、计费口径、更新与恢复。
- 新增 9 个自动化测试（合计 18 passed, 2 ignored），包含实际 WinHTTP 回环请求、临时 config 切换/恢复、合成用量解析。
- 许可证、安全、隐私、贡献指南与验证记录披露 API Key 明文存储、重启风险与未完成的真实交互验证。

## v0.1.0 — 2026-12-29

首个可构建、可验证的原型版本。

### 新增

- Rust + egui 原生 Windows 单文件界面：工作台、客户端卡片、进度浮层、确认弹窗、Toast 与日志。
- Windows 客户端检测：HKCU MSIX Repository、卸载注册表、常见目录、环境变量覆盖；按真实进程路径判断运行状态。
- Codex `26.1218.14179.0` 适配：解锁自带官方中文资源，等长脚本补丁，ASAR 整文件/分块完整性更新，EXE 头部摘要同步。
- 用户目录独立工作副本；原版 `WindowsApps` 不修改。
- `desktop.localeOverride` 安全改写、原值记录与精确恢复。
- 实验性欢迎向导完成标记写入（winsqlite3 事务），恢复时比较当前值而不覆盖新状态。
- 应用内离线使用教程、交流群说明页、外部链接按钮与诊断摘要/日志复制。
- 自动启动选项、数据目录入口与最近运行日志。
- 9 个常规测试；真实 430 MB 归档副本测试与 1.8 GB 完整应用/回滚事务测试（`--ignored`）。
- GitHub Actions CI/Release、问题模板、MIT 与安全/隐私/贡献文档、Noto CJK 字体许可证。

### 已知限制

- ChatGPT 桌面版只支持检测，不提供补丁；没有在真实 ChatGPT 客户端上验证检测。
- 仅一个 Codex 构建被配方覆盖；客户端更新后需新配方。
- 实验性跳过欢迎向导弹窗的实际效果尚未在可交互桌面完成人工验收。
- 发布用 GitHub 地址/交流群入口为占位，需要维护者替换。
- 修改后的工作副本 EXE 不再具有原版数字签名。

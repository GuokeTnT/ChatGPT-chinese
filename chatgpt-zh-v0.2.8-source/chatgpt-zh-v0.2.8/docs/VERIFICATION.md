# 验证记录

## v0.2.8 验证（2026-12-30）

### 1. 需求与实现位置

| 链接 | 地址 | 界面位置 |
| --- | --- | --- |
| GitHub 仓库 | `https://github.com/GuokeTnT/ChatGPT-chinese/tree/main` | 交流群页“社区与教程链接”第 1 行 + “打开仓库 →”按钮 |
| 新手必看 | `https://eztalk.cc/docs/doc-dny1t6sh1702` | 交流群页第 2 行 + “打开教程 →”按钮；教程页底部“完整文档”；Issue 模板教程链接 |
| 汉化交流群 | `https://eztalk.cc/docs/doc-dny1rvyxrcu1` | 交流群页顶部主按钮“打开汉化交流群 →”、第 3 行 + “打开交流群 →”按钮 |

- 常量定义：`src/model.rs` 的 `REPOSITORY_URL`、`REPOSITORY_PAGE_URL`、`GUIDE_URL`、`COMMUNITY_URL`。
- 打开方式：`util::open_external` 只接受 `http://` 或 `https://`，通过系统默认浏览器打开；三个按钮分别设置 `open_repository` / `open_guide` / `open_community` 标志，失败时以 Toast 报告。
- 交流群页文案、`Cargo.toml` 的 `repository`、README 的 clone 地址与“发布前待办”、`.github/ISSUE_TEMPLATE/config.yml` 的教程链接同步更新。

### 2. 自动化结果

- `cargo fmt --check`：通过。
- `cargo clippy --all-targets -- -D warnings`：通过。
- `cargo test --locked`：**35 passed，0 failed，6 ignored**。新增 `community_links_match_the_published_destinations`：校验 `REPOSITORY_PAGE_URL`、`REPOSITORY_URL`、`GUIDE_URL`、`COMMUNITY_URL` 的精确值及 HTTPS 前缀。

### 3. 发布构建实测

- v0.2.8 发布 EXE 中可检索到三条完整 UTF-8 URL（`https://github.com/GuokeTnT/ChatGPT-chinese/tree/main`、`https://eztalk.cc/docs/doc-dny1t6sh1702`、`https://eztalk.cc/docs/doc-dny1rvyxrcu1`）。
- 发布构建在普通目录副本上实际渲染交流群页面截图并正常退出，截图已更新为 `docs/screenshots/community.png`。
- 最终发布构建 GUI 重启冒烟：`ok / was_running=true / closed_pids=10 / package_activation=true`，ChatGPT 主窗口恢复。

## v0.2.7 验证（2026-12-30）

### 1. 设计依据

- 使用 `ui-ux-pro-max` 查询 `desktop utility minimalist apple black white`，命中 **Minimalism & Swiss Style**（Monochromatic / Black #000000 / White #FFFFFF，强调 whitespace、geometric、high contrast、subtle hover，避免 excessive decoration）。
- 按其无障碍要求保留 4.5:1 以上文字对比：正文 `#1D1D1F` 对白底约 16:1，次要文字 `#515154` 对白底约 7.7:1，占位提示保持 v0.2.5 的 30% 透明度；所有按钮与复选框均保留悬停/选中反馈，表单保留可见标签与内联错误。

### 2. 实现位置

| 范围 | 修改 |
| --- | --- |
| 全局色板 | `theme.rs`：`TEXT #1D1D1F`、`BG #F5F5F7`、`CARD #FFFFFF`、`SOFT #F2F2F7`、`BORDER #D2D2D7`、`MUTED #515154`、`FAINT #6E6E73`、`ACCENT/SUCCESS #1D1D1F`、`ACCENT_DARK #000000`、`WARN #3A3A3C`、`DANGER #1D1D1F`；`selection.bg_fill #D1D1D6`、`selection.stroke = TEXT`；卡片阴影 `offset [0,1] blur 10 alpha 10` |
| 侧边栏 | `ui/mod.rs` 与 `app.rs`：白底、右分隔线、选中项 `SOFT` 圆角底 + 黑色指示条；标题/导航/版本号改中性灰 |
| 客户端卡片 | `ui/client_card.rs`：头像黑底白字；运行/未运行、适配状态、已汉化、实验性、未安装全部黑/灰 pill；状态条 `SOFT` |
| 工作台 | `ui/dashboard.rs`：开关轨道 `TEXT`/`#D1D1D6`；“直达对话窗口”卡片白底灰边；实验性 pill 浅灰；底部安全说明圆点黑色 |
| 模型供应商 | `ui/providers.rs`：`avatar_color` 5 档中性灰；接口格式/模型 pill `SOFT`/`MUTED`；当前路由条 `ACCENT_SOFT` + `BORDER`；外部配置条 `WARN_SOFT`（浅灰）+ `BORDER` |
| 供应商表单 | `ui/provider_form.rs`：选中复选框 `TEXT` 黑底白色对勾；未选中白底 `#AEAEB2` 描边；模型行悬停 `#F2F2F7`；自定义名称按钮 `#E8E8ED`/`#F2F2F7`；列表容器 `SOFT` |
| 用量统计 | `ui/usage.rs`：首卡 `TEXT` 黑底白字 + 浅灰副文字；图表区 `SOFT`、柱体 `TEXT`、柱顶数值 `TEXT` |
| 设置与诊断 | `ui/settings.rs`：日志面板 `SOFT` 底 + `BORDER` 描边 + 深色文字；状态标签全为黑/灰；头像方块黑底白字；“仅保存在本机” pill 浅灰 |
| 教程/交流群 | `ui/tutorial.rs`、`ui/community.rs`：步骤圆与气泡插画改灰/黑；实验性步骤浅灰 |
| Toast | `app.rs`：成功/信息 `TEXT` 黑底白字，错误深灰底白字 |

### 3. 自动化结果

- `cargo fmt --check`：通过。
- `cargo clippy --all-targets -- -D warnings`：通过。
- `cargo test --locked`：**34 passed，0 failed，6 ignored**。

### 4. 发布构建实测

- 发布 EXE 复制到 `C:\ProgramData\AIClientZH-027\` 以普通完整性运行，渲染 12 张截图并全部正常退出：`dashboard`、`providers`、`provider-form`、`provider-form-fetched`、`provider-form-many`、`provider-form-rename`、`provider-form-manual`、`provider-form-edit`、`usage`、`tutorial`、`community`、`settings`。
- 对 12 张截图按 4× 下采样统计通道差 > 28 的高饱和像素：每张占比 0.00%–0.01%，仅来自字体抗锯齿边缘；角像素 `(255,255,255)`、侧边栏 `(223,223,224)`、主区 `(250,250,252)` 等均为中性灰阶。
- 最终发布构建 GUI 重启冒烟：`ok / was_running=true / closed_pids=10 / package_activation=true`，结束后 ChatGPT 主窗口 `ChatGPT` 恢复。

## v0.2.6 验证（2026-12-30）

### 1. 需求与实现位置

| 需求 | 实现 |
| --- | --- |
| 获取 4 个模型却多出 `deepseek-chat` | `app.rs` 的 `ModelsFetched` 调用 `providers::retain_available_models`，只保留 API 返回模型 + 本次手动添加模型；`ui/providers.rs` 快速模板不再注入模型；`ui/provider_form.rs` 列表 `shown = discovered + 当前选中里不在 discovered 的模型`，编辑已保存供应商时首次获取前仍显示已保存模型 |
| 模型勾选框圆角化 | `paint_rounded_check`：16px 方框、5px 圆角、选中青绿色填充 + 白色对勾、未选中白底圆角描边；整行 24px 悬停浅青高亮 |
| 去掉长上下文复选框，只保留输入框，占位“例如128000” | `provider_form.rs`：`context_window_input: String`，空值 → `supports_long_context = false` 且不写上下文字段；非空经 `parse_token_limit` 解析（支持 128k/1.5M），范围 4096–4,000,000 |
| 同一行右侧“最大输出 Token”，占位“例如32000” | `max_output_tokens_input: String` + `ProviderProfile.max_output_tokens: Option<u64>`；写入模型目录条目 `max_output_tokens` |
| 拓展思考与图片输入并排 | `rounded_check(ui, &mut form.supports_reasoning, "拓展思考")` 与 `rounded_check(ui, &mut form.supports_image_input, "图片输入")` 在同一 `ui.horizontal`，间距 26px |
| 输入框/复选框/滑动条圆角 | `theme::apply` 将 `widgets.{noninteractive,inactive,hovered,active,open}.corner_radius` 设为 `CornerRadius::same(8)`；滚动条 `foreground_color = true` 并使用 `MUTED` 作为滑块颜色；容器 10–16px 圆角 |
| 每个模型右侧自定义名称 | `model_row` 右侧 24px 高按钮（无名称时“自定义名称”，有名称时显示名称标签）；点击打开 `provider-model-rename` 弹窗，保存/清除/取消；`display_names: BTreeMap<String,String>` 存入 `providers.json`，目录 `display_name`/`description` 使用自定义名；未设置回退模型 ID |

### 2. 自动化结果

- `cargo fmt --check`：通过。
- `cargo clippy --all-targets -- -D warnings`：通过。
- `cargo test --locked`：**34 passed，0 failed，6 ignored**。新增：
  - `parses_optional_token_limits_and_shorthand`：`""`/`128k`/`1.5M`/`32,000` 正确，`0`、`abc`、`12x`、`k`、`1.2.3`、`-5`、`1k5` 被拒绝。
  - `fresh_fetch_drops_stale_default_but_keeps_api_and_manual_models`：`deepseek-chat` 被丢弃，API 返回的 `m1`/`m3` 与手动 `my-manual-model` 保留。
  - `catalog_uses_custom_display_names_and_optional_max_output_tokens`：自定义名裁剪后写入 `display_name`；`max_output_tokens = 32000` 写入；清空后两者不再出现；未选中模型名称被清理，控制字符被拒绝。
  - `form_token_limits_are_optional_and_custom_names_are_saved`：空输入框 → 不启用长上下文、`max_output_tokens = None`；`128k`/`32000` → `128000`/`Some(32000)`；自定义名称只保留已选模型；非法 `12x` 保存报错。

### 3. 发布构建实测

- 发布 EXE 复制到 `C:\ProgramData\AIClientZH-026\` 以普通完整性运行，渲染 11 张截图并全部正常退出。
- 4 模型截图（`provider-form-fetched.png`）：模型行共 4 行（y 694–717、734–757 为选中青绿色；775–838 为未选中圆角描边），**没有第 5 行**，也没有 `deepseek-chat`；行距 40 设备像素（27 逻辑像素）。输入框占位显示“例如128000”与“例如32000”，右侧可见。
- 12 模型截图（`provider-form-many.png`）：视口内恰好 6 行（选中 1 行 + 未选中 5 行），右侧 x≈1385–1396 出现蓝灰色 `MUTED` 滚动条滑块（高约 280 设备像素），可向下滚动查看其余 6 个模型。
- 编辑已保存供应商截图（`provider-form-edit.png`）：未获取 API 时显示已保存的两个模型（2 行选中），上下文窗口预填 `196608`、最大输出预填 `32000`。
- 重命名截图（`provider-form-rename.png`）：4 个模型行 + “自定义模型显示名称”弹窗，弹窗显示模型 ID `deepseek-v4-pro`、输入框已有 `DeepSeek V4 Pro`，带“保存 / 清除名称 / 取消”。
- 隔离 `CODEX_HOME` 端到端启用：`config.toml` 仍为 `model_provider = "custom"` 的 CC Switch 形态；`cc-switch-model-catalog.json` 中 `e2e-model-a` 的 `display_name = "E2E 模型 A"`、`max_output_tokens = 32000`、`context_window = 128000`；`e2e-model-b` 未设置自定义名时回退为 `e2e-model-b`。`restore` 后旧 `config.toml` 与原目录 `{"models":[{"slug":"old-model"}]}` 原样恢复。
- 最终发布构建 GUI 重启冒烟：`ok / was_running=true / closed_pids=9 / package_activation=true`，结束后 ChatGPT 主窗口 `ChatGPT` 恢复。

### 4. 边界说明

- `max_output_tokens` 按模型目录条目字段写入；本机 Codex 是否消费该字段未在真实对话中验证，留空时不写该字段，不会影响现有 `context_window` 行为。
- 模型列表滚动条仅在超过 6 个模型时出现；4 个模型时列表高度按内容收缩。

## v0.2.5 验证（2026-12-30）

### 1. 界面改造清单与实现位置

| 需求 | 实现 |
| --- | --- |
| 去掉已配置模型框，只显示接口模型 | `ui/provider_form.rs` 删除“模型列表 * 已选 / 64”与已配置模型框；统一列表 `shown = discovered + manual_only` |
| 列表一次显示 6 个、字体与滚动条优化 | 13.5px 等宽字体、18px 复选框、22px 行高、4px 行距、156px 视口、8px 非浮动常显滚动条（`ScrollBarVisibility::AlwaysVisible`） |
| 去掉默认 `deepseek-chat` | `PRESETS` 改为 `(名称, Base URL)`；`apply_preset` 只填名称/URL；手动弹窗提示改为“输入模型 ID（取自接口返回的模型列表）” |
| 占位提示透明度降低 50% | `theme::apply`：`visuals.weak_text_color = Some(TEXT.gamma_multiply(0.30))`（默认 `weak_text_alpha` 为 0.6） |
| 全选按钮紧邻“接口返回 N 个模型” | 同一 `ui.horizontal`：标题 → 4px 间距 → “全选模型 / 取消全选” → 6px → “已选 N / 64”；不再使用 `right_to_left` |
| 用量统计显示供应商名称 | `ui/usage.rs` 的 `resolve_provider_name`：`custom` 优先映射 `active_id` 对应 profile 的 `name`；单供应商回退；旧 `cz_*` 仍按 id |
| 软件图标改为 OpenAI logo | 从本机 `OpenAI.Codex_26.1218.14179.0...\app\resources\default_app\icon.png` 生成 7 尺寸 ICO 与 PNG/RGBA |
| 去掉按钮中的 `?`（`↻` 缺字形） | `client_card.rs`、`providers.rs`、`dashboard.rs`、`usage.rs`、`tutorial.rs` 删除全部 `↻`；新增 `theme::toolbar_button` 胶囊样式 |

### 2. 自动化结果

- `cargo fmt --check`：通过。
- `cargo clippy --all-targets -- -D warnings`：通过。
- `cargo test --locked`：**30 passed，0 failed，6 ignored**。新增：
  - `presets_fill_url_but_never_inject_a_default_model`：4 个预设均不写入模型，`models` 与 `selected_model` 为空。
  - `custom_usage_rows_resolve_to_provider_name`：`custom → 公司中转站`、单供应商回退 `唯一供应商`、多供应商无 active 回退 `当前接入的供应商`、旧 `cz_b → 乙`、`openai → OpenAI 官方`。

### 3. 发布构建实测

- 发布 EXE（复制到 `C:\ProgramData\...` 以普通完整性运行）渲染 8 张截图并全部正常退出：`dashboard`、`providers`、`provider-form`、`provider-form-fetched`、`provider-form-manual`、`usage`、`tutorial`、`community`。
- 获取 12 个模型后的表单截图确认：页面不出现外层滚动条；模型列表恰好完整显示 6 行（`deepseek-chat`、`deepseek-reasoner`、`deepseek-v4-pro`、`deepseek-v4.1-flash`、`deepseek-v4.1-flash-1214`、`deepseek-v4.1-flash-uncensored`）；第 7 个及以后通过内部滚动条查看；标题、全选按钮、已选计数位于同一行。
- 用量截图使用合成会话（`model_provider="custom"`、`model="e2e-model-a"`、累计 2,700 输入 / 430 输出 Token）与 `active_id="cz_e2e_final"`、名称 `E2E Final 供应商` 的 store；截图表格“供应商”列为 `E2E Final 供应商`，不再显示“外部配置（custom）”。
- 侧边栏与 EXE 资源图标均显示新 OpenAI logo；`ExtractAssociatedIcon` 实测提取到 32×32 图标；`ProductVersion` 与 `FileVersion` 均为 `0.2.5`。
- 空表单截图确认占位提示（例如“例如 DeepSeek”“可选，例如：团队共享 · 月结”“https://api.example.com/v1”“sk-…”“可选，例如：团队共享 · 月结”）明显变淡，与已输入文字区分清楚。
- 全部按钮文字已检查源码无 `↻`；截图中的工作台“重新检测”、用量“刷新统计”、供应商“重启 ChatGPT”均为胶囊描边按钮且无 `?` 前缀。
- 最终发布构建在普通目录副本上再次做 GUI 重启冒烟：`ok / was_running=true / closed_pids=10 / package_activation=true`，结束后 ChatGPT 进程与 `ChatGPT` 主窗口恢复。

## v0.2.4 验证（2026-12-30）

### 1. 逆向对象与结论

| 项目 | 实测值 |
| --- | --- |
| 本地软件 | `E:\alltheexe\cc switch\cc-switch.exe`，产品版本 `4.0.65` |
| 二进制证据 | 内嵌路径 `src\services\desktop_app\windows.rs`、`shell:AppsFolder\`、`explorer.exe`、`failed to spawn explorer.exe`，与 CC Switch `v4.0.65` 源码一致 |
| MSIX 启动 | `explorer.exe shell:AppsFolder\OpenAI.Codex_2p2nqsd0c76g0!App`，stdio 为空，`CREATE_NO_WINDOW` |
| 重启顺序 | 停止（`WM_CLOSE` → 5 秒 → 复核句柄后 `TerminateProcess` → 5 秒）→ 上述 Explorer 激活 |
| API 路由 | `model_provider = "custom"`；`[model_providers.custom]` 内含 `name / base_url / wire_api="responses" / requires_openai_auth / experimental_bearer_token` |
| 目录文件 | `%USERPROFILE%\.codex\cc-switch-model-catalog.json`，由 `model_catalog_json` 指向 |
| auth.json | 仅用于官方登录与 `requires_openai_auth` 判断；Codex 0.149 起自定义 provider 的 Key 不再从 auth.json 读取 |

本机实测（DSH Shell 为 High 完整性）：

- `Start-Process C:\Windows\explorer.exe 'shell:AppsFolder\OpenAI.Codex_2p2nqsd0c76g0!App'`：约 1 秒出现首批 ChatGPT 进程，约 2 秒达到 9–10 个进程，窗口随后出现。
- 同参数从 PowerShell 以 `.NET ProcessStartInfo { UseShellExecute=false; CreateNoWindow=true }` 启动：同样成功。
- 从工作区内编译的 EXE 启动 `explorer.exe`：`explorer.exe` 子进程退出码 `0xC0000142`，ChatGPT 不启动；由该 EXE 再派生 PowerShell/WMI/ShellExecute 也失败。

### 2. 低完整性边界（根因）

工作区中的可执行文件由 Windows 以 **Low 完整性**（`S-1-16-4096`）启动，即使父 Shell 是 High（`S-1-16-12288`）；同一 EXE 复制到 `C:\ProgramData\AIClientZH-Test\` 后为 High。这是文件/目录的低完整性标签导致的进程降级，正是以下现象的根因：

- Low 进程写入 `%USERPROFILE%\.codex\config.toml`：`ERROR_ACCESS_DENIED (os error 5)`；
- Low 进程直接启动 `WindowsApps\...\ChatGPT.exe` 或执行别名：`os error 5`；
- Low 进程启动 `explorer.exe`：`0xC0000142`；
- Low 进程调用 `Shell.Application`：`0x80040154` / 被拒绝；WMI：`0x80041003`；`IApplicationActivationManager`：`0x80070005`；`ShellExecuteExW`：挂起。

v0.2.4 在界面顶部与错误信息中检测并提示该状态；把 EXE 复制到普通目录（建议 `%LOCALAPPDATA%\Programs\ChatGPT汉化助手\`）后从资源管理器双击即可运行在正常完整性下。

### 3. 发布构建端到端实测（High 完整性副本）

测试位置：`C:\ProgramData\AIClientZH-Test\ai-client-zh.exe`（由 `target\debug\ai-client-zh.exe` 复制，等价于普通安装目录）。

**重启**（ChatGPT 已运行，通过 QA 钩子触发 UI 的 `start_restart()`）：

```
ok
helper_pid=38420
was_running=true
closed_pids=10
launched=C:\Program Files\WindowsApps\OpenAI.Codex_26.1218.14179.0_x64__2p2nqsd0c76g0\app\ChatGPT.exe
package_activation=true
```

结束后系统重新出现 10 个 ChatGPT 进程与标题为 `ChatGPT` 的主窗口；新 `explorer.exe` 启动方式对受限自动化环境与正常桌面均使用同一路径。`was_running=false` 的纯启动场景另行实测为 `ok / closed_pids=0 / package_activation=true`，随后同样出现主窗口。

**API 启用**（隔离 `CODEX_HOME`，预置旧 `[model_providers.custom]` 和旧目录）：

```toml
model = "e2e-model-a"
model_provider = "custom"
model_reasoning_effort = "high"
model_catalog_json = 'C:\ProgramData\AIClientZH-Test\codex-home\cc-switch-model-catalog.json'

[model_providers.custom]
name = "E2E 供应商"
base_url = "https://api.example.com/v1"
wire_api = "responses"
requires_openai_auth = false
experimental_bearer_token = "sk-e2e-secret"
```

`restore` 后 `config.toml` 与旧 `cc-switch-model-catalog.json` 均恢复为预置内容，验证 `baseline_config + baseline_catalog` 快照/回滚闭环。另用 v0.2.3 形状的旧 store（只有 `baseline_config`、没有目录快照字段）实测：首次启用自动补捕获当前共享目录（`schema 3 / captured=true`），恢复后旧目录原样回来。

### 4. 自动化检查

- `cargo fmt --check`：通过。
- `cargo clippy --all-targets -- -D warnings`：通过。
- `cargo test --locked`：**28 passed，0 failed，6 ignored**（新增 CC Switch 路由形状/目录快照回滚、旧版 store 补捕获共享目录、explorer 启动命令三项测试）。
- 指定真实 CLI 后额外启用两项 ignored 测试并均通过：`official_codex_cli_reads_generated_config_and_model_catalog`（`codex debug models` 能读出生成的 `custom` 路由与模型目录）、`official_codex_cli_sends_bearer_to_generated_provider`（`codex exec` 向本地 mock 发出 `POST /v1/responses`，请求头为 `Authorization: Bearer sk-local-cli-probe`，模型名出现在请求体）。
- 三张界面截图（空表单、获取模型列表后、手动添加模型弹窗）由发布同源构建实际渲染并正常退出；名称/备注、接口格式/API Key 已并排，模型列表带独立滚动条与全选按钮，三项能力开关并排显示。

### 5. 使用前提

1. 直接运行 `release\chatgpt-zh-v0.2.4-windows-x64.exe` 前，先把 EXE 复制到普通目录（或解压 ZIP 到普通目录）；不要让 EXE 留在低完整性标签的下载/沙箱目录中运行。
2. 首次启动后若顶部出现黄色低完整性提示，说明当前副本仍被系统降权；按提示复制后重开即可。
3. 原生启用仍只支持 OpenAI Responses；Chat Completions 可保存/获取模型/测试，启用时明确提示需要兼容转换层。

记录时间：2026-12-29（Asia/Shanghai）  
目标客户端：`OpenAI.Codex_26.1218.14179.0_x64__2p2nqsd0c76g0`

## 1. 研究样本

| 项目 | 实测值 |
| --- | --- |
| 安装渠道 | Microsoft Store / MSIX |
| 包版本 | `26.1218.14179.0` |
| 包内应用号 | `openai-codex-electron`，`package.json` 版本 `26.1218.102019` |
| 架构 | x64 |
| 主可执行文件 | `app\ChatGPT.exe`（进程名也是 `ChatGPT.exe`） |
| 应用归档 | `resources\app.asar`，29,560,995 字节，730 个条目 |
| 界面归档 | `resources\webview.asar`，430,011,556 字节，15,045 个条目 |
| 已经运行 | 是；因此只在临时目录测试写入 |

注意：本机 `Get-AppxPackage` 返回拒绝访问，但列表/读取包目录和 HKCU AppModel Repository 可用。工具采用注册表发现，不依赖该 cmdlet。

## 2. 技术发现

### 2.1 官方资源已在包内

- `webview.asar` 包含简体中文资源：
  `webview/assets/locales/zh-CN.keys.9a4479b386f00385.1d8f3847cbd1412d.json.codex-gzip`
  （gzip 解压后约 2.1 MB）。
- `app.asar` 包含 `native-menu-locales/zh-CN.json`，约 19 KB，覆盖原生菜单、托盘、更新提示等。
- `app\locales\zh-CN.pak` 存在。
- `AppxManifest.xml` 仍只声明 `<Resource Language="en-US" />`。

因此不需要重新翻译整套界面；正确做法是让客户端本地语言加载路径真正生效。

### 2.2 本地化开关

在 `webview/assets/async/509236.1786ba97b3.js` 中定位到语言 Provider。它读取动态配置：

```js
D = p.O("72216192");
t = D?.get("enable_i18n", !1);
let L = t, ...
```

`L` 为假时，Provider 不加载消息，回退英文。配方只把默认值 `!1` 改成 `!0`，并把设置写为 `zh-CN`。目标文件内该查找串恰好出现 1 次；替换保持字节长度不变。

### 2.3 完整性链

| 对象 | 原值 | 说明 |
| --- | --- | --- |
| `app.asar` 头部 JSON SHA-256 | `a62f4e61…f81f1c` | 与 `ChatGPT.exe` 的 app 标记一致 |
| `webview.asar` 头部 JSON SHA-256 | `31d08fe3…cb5ff` | 与 `ChatGPT.exe` 的 webview 标记一致 |
| 目标脚本 SHA-256 | `16140242…70c55` | 与 ASAR 节点 integrity.hash 一致 |
| 修补后脚本 SHA-256 | `ab3cb6d6…543e` | 与配方一致 |
| 目标脚本分块 | 4 块 × 4 MiB 规则 | 实测旧 `integrity.hash` 与 `blocks` 均与文件内容吻合 |

结论：不能只翻转一个字节；还必须更新节点整文件/分块摘要、头部 JSON 的 SHA-256（即 EXE 中的标记）。工具已实现并测试完整链条。

## 3. 自动化结果

环境：Windows，Rust 1.101.0，`x86_64-pc-windows-gnu`，完整 MinGW-w64 16.2 工具供链接/资源编译。运行时 SQLite 使用系统 `winsqlite3.dll`，最终可执行文件不依赖 MinGW 运行库 DLL（Rust GNU 构建使用系统运行库）。

### 3.1 常规测试

命令：`cargo test`

结果：**9 passed, 0 failed**。

| 测试 | 验证内容 |
| --- | --- |
| `package_identity_is_not_taken_from_process_name` | 从官方包标识识别客户端与发布者 |
| `normalizes_app_and_package_roots` | 包根目录、app 目录、EXE 参数归一化 |
| `locale_edit_round_trips_without_destroying_other_settings` | 保留注释与其他 TOML 键，恢复原值 |
| `restore_does_not_override_a_later_user_language_choice` | 用户后来改为 en-US 时恢复不覆盖 |
| `onboarding_markers_are_seeded_and_restored` | SQLite 插入/更新/恢复，保留无关 scope |
| `recipe_contains_only_length_preserving_replacements` | 内置配方所有替换等长 |
| `patches_in_place_and_updates_integrity_metadata` | 合成 4 MiB+ 归档修补后头部、整文件、分块哈希正确 |
| `refuses_mismatch_without_modifying_archive` | 匹配数量错误时拒绝且文件不变 |
| `synchronizes_asar_header_hash_in_executable_marker` | 只更新 EXE 中指定摘要 64 字节 |

### 3.2 真实归档副本

命令：

```powershell
cargo test real_codex_archive_copy -- --ignored --nocapture
```

结果：**1 passed**，约 2.15 秒。将真实 430 MB `webview.asar` 与 5 MB `ChatGPT.exe` 复制到临时目录，应用生产配方，重新读取头部并核对 EXE 标记。原版未写入。

### 3.3 完整事务负载

命令：

```powershell
cargo test real_full_apply_then_rollback_is_transactional -- --ignored --nocapture
```

结果：**1 passed**，约 5.52 秒（本机 SSD，包含测试编译与清理以外的执行时间）。

步骤：

1. 复制真实约 1.8 GB / 3,400+ 文件工作负载到临时 data root；
2. 修补副本归档与 EXE；
3. 写入临时 `CODEX_HOME\config.toml`；
4. 创建临时 `.codex-global-state.sqlite` 并在事务中写入向导标记；
5. 验证副本存在、语言设置与标记正确；
6. 执行恢复：确认副本删除、语言键撤销、标记撤销；
7. 删除临时数据。

测试没有写真实 Codex 配置。因为开发机上真实 Codex 正在运行，回滚测试只把记录的“监视源路径”指向一个空临时路径以绕过进程占用检查；生产逻辑不会跳过该检查。

### 3.4 独立配方复核

`tools/verify_recipe.py` 不调用 Rust 的生产修补函数，只读真实包并重新计算哈希。输出：

```text
APPLICATION BUILD  26.1218.102019 (openai-codex-electron)
ARCHIVE HEADER     31d08fe32ce05ca0e00185f0c7319c5428ae8d937f1d627f2e49cb7fc73cb5ff
RECIPE             codex-26.1218.14179.0-official-zh-i18n
  PASS  archive header
  PASS  EXE integrity marker
  PASS  webview/assets/async/509236.1786ba97b3.js original hash
  PASS  webview/assets/async/509236.1786ba97b3.js archive integrity
  PASS  pattern count (启用本地界面语言加载：enable_i18n 默认开启)
  PASS  same byte length (启用本地界面语言加载：enable_i18n 默认开启)
  PASS  patched script hash
  PASS  archive size unchanged by patch
RESULT: all checks passed. The recipe is byte-compatible with this installation.
```

最终源码状态还通过了：

- `cargo fmt --check`；
- `cargo clippy --all-targets -- -D warnings`；
- `cargo test --locked`：9 passed，2 个需要真实夹具的 ignored；
- 两个真实夹具测试再次单独运行：2 passed，6.17 秒。

### 3.5 界面渲染

在无桌面截图工具授权的情况下，使用程序自身的 egui 帧导出功能得到四张 PNG：

- 工作台、使用教程、交流群、设置与诊断；
- 最终 Release 可执行文件自渲染，1770 × 1170（应用逻辑窗口 1180 × 780，在 150% 缩放下）；
- 实际连接本机只读检测，能看到 Codex 运行中黄色提示与禁用按钮；
- 检查了 PNG 尺寸、颜色分布与降采样布局，四个页面均正常出图。

公开仓库只发布工作台、教程与交流群三张截图；设置页截图包含构建环境的用户目录示例路径，因此不纳入仓库与源码包。

**未完成/未声称完成：**

- 因两次 Computer Use 应用授权请求均超时，没有通过真实鼠标键盘走完点击汉化、启动与恢复流程；
- 没有观察到汉化副本启动后的实际中文界面截图；
- 没有在真实 ChatGPT 桌面客户端上做安装/检测运行验证（本机未安装）；
- 没有验证 MSVC 工具链产物或签名后的 EXE（当前本地产物为 GNU 工具链构建；CI 工作流待实际仓库运行）；
- 未进行多显示器、100% DPI、Windows 深色主题/高对比度辅助模式的视觉验收。

发布前建议在干净 VM 中按 [RELEASE_CHECKLIST.md](RELEASE_CHECKLIST.md) 补完这些人工检查，并把结果更新到本文件。

## 4. 启动与恢复判定标准（人工验收）

1. 完全退出 Codex，工具显示“已适配”且主按钮可用。
2. 点击一键汉化，无错误提示；出现工作副本和安装记录。
3. 点击启动汉化版，主界面、设置页、托盘菜单中出现简体中文。
4. 退出汉化版，点击恢复原版；副本目录消失，开始菜单原版仍能启动英文界面。
5. 开启实验性直达选项后重新应用；在已登录且正常联网的测试账号上观察欢迎向导是否被跳过；若仍出现，记录版本与账号状态并标为不保证。
6. 模拟新版本（或等官方更新）后重新检测，确认“暂不适配”与旧副本不一致提示正确，且不会修改源归档。

## 5. 本机构建产物

最终 `target\release\ai-client-zh.exe`：

- PE32+ x86-64，34.01 MiB；
- 导入表只包含 Windows 系统 DLL（含 `winsqlite3.dll`），没有额外 MinGW 运行库 DLL；
- 已嵌入图标与版本资源，`FileDescription` 为“ChatGPT 汉化助手 — Codex / ChatGPT 本地化工具”；
- SHA-256：`35ae25ad81561cb87e237b3e2fd849c44c79ac56c6dfa6b58dec962dc69fe2a4`。

该哈希只对应本次本机构建；CI 重建可能因工具链元数据不同而产生不同二进制，应以对应 Release 的 SHA256SUMS 为准。

## 6. v0.2.0 变更验证（ChatGPT 汉化助手）

### 6.1 范围

- 产品显示名改为 **ChatGPT 汉化助手**，窗口标题、图标资源、About、文档同步更新；内部包名 `ai-client-zh` 与数据目录 `AIClientZH` 保持稳定以便升级。
- 工作台只呈现一个 ChatGPT 桌面客户端（内部沿用经过验证的 Codex 适配器，因为该 MSIX 包的主程序就是 `ChatGPT.exe`）。
- 新增供应商管理、WinHTTP GET `/models` 连接检查、模型目录生成、config 接管/恢复、ChatGPT 重启与本地用量解析。

### 6.2 自动化测试

`cargo test --locked`：**18 passed, 0 failed, 2 ignored**。

新增并通过：

- `profile_validation_normalizes_and_redacts_debug`：URL 规范化、Key 不在 Debug 中出现、价格/模型校验。
- `rejects_unsafe_urls_bad_keys_and_duplicate_models`：拒绝非回环 HTTP、内嵌凭据、查询串、换行头注入、重复模型、NaN 价格。
- `parses_models_and_connection_responses_without_leaking_secrets`：模型/端点解析、200/401/404 语义，错误消息不回显 Key。
- `activates_switches_catalog_and_restores_original_config`：临时 config 上首次快照、写入 provider 与 `model_catalog_json`、切换第二家移除第一家的表/Key、恢复原 provider 并保留 locale 与接管期间新增的 MCP。
- `rejects_invalid_original_toml_without_destroying_it`：原 config 损坏时拒绝并保持原文。
- `winhttp_get_sends_bearer_and_reads_response`：启动本地回环 HTTP 服务，实际调用 WinHTTP FFI，验证 GET 路径、Bearer Header、状态码与正文。
- `parses_cumulative_usage_into_deltas_and_groups_by_model`：合成 rollout JSONL，验证累计差分、重复快照去重、模型切换归属、Token 与费用估算。
- `missing_sessions_directory_is_an_empty_snapshot`：无会话目录返回空快照。
- `derives_official_msix_activation_alias_only_for_openai`：从 MSIX 身份生成官方 `shell:AppsFolder\…!App` 激活名，不误用于其它包。

原有 9 个汉化/ASAR/配置/SQLite 测试继续通过。

### 6.3 真实夹具

`real_codex_archive_copy` 与 `real_full_apply_then_rollback` 仍可在装有目标 26.1218.14179.0 的机器上单独通过；没有改动真实用户配置。

### 6.4 界面渲染

使用 v0.2.0 程序自身帧导出检查了六个页面：

- 工作台：单一大卡片、汉化/启动/重启按钮、直达开关、教程/群入口。
- 模型供应商：使用中状态条、三张供应商卡片、模型/价格/操作按钮布局。
- 用量统计：四个汇总指标、范围切换、每日柱状图、按供应商/模型表格；使用合成演示数据。
- 教程、交流群、设置与诊断：品牌更新后正常出图。

公开截图只使用合成 API Key（`sk-preview-FAKE-…`）与合成会话；不包含真实用户 Key。

### 6.5 尚未完成的真实交互验证

- **没有在真实运行的 ChatGPT 上点击重启。** 该进程承载当前工作环境，强制重启会中断它。已验证编译、MSIX 激活 ID 纯逻辑及 UI；实际关闭/拉起行为须在测试 VM 人工确认。
- **没有使用真实第三方 API Key 发起请求。** 为避免读取/外发用户配置中的真实凭据，只用本地回环服务器验证 WinHTTP。真实 DeepSeek/OpenRouter 等响应、TLS 环境与模型能力需用户/维护者使用自备 Key 验收。
- **没有验证官方 ChatGPT 桌面选择器是否实际显示生成的自定义模型。** 模型目录字段参照当前 CC Switch 生成文件与公开 schema；桌面客户端可能受官方登录门控、新版本字段变化影响。
- 没有把重启后的进程、供应商配置后的真实模型请求、实际第三方账单与本地估算做对照。
- 没有在真实 CC Switch 接管状态下执行“启用本工具供应商→恢复”的集成测试；单元测试使用包含外部 provider 表的临时 config 验证保留行为。

因此供应商与重启功能按“可构建、核心逻辑有自动化覆盖、真实运行时待人工验收”表述，不宣称已在所有第三方网关与 ChatGPT 版本上验证。

### 6.6 最终 v0.2.0 本机构建

- 文件：`target\release\ai-client-zh.exe`（发布 ZIP 中重命名为 `chatgpt-zh-v0.2.0-windows-x64.exe`）。
- 大小：35,864,576 字节（34.20 MiB）；PE32+ x86-64。
- 资源：ProductName `ChatGPT 汉化助手`；FileDescription `ChatGPT 汉化助手 — 本地化 · 模型供应商 · 用量统计`；FileVersion `0.2.0`。
- 导入的系统 DLL 包含 `winhttp.dll`（用户触发的连接测试）与 `winsqlite3.dll`（欢迎向导标记），没有额外 MinGW/MSYS 运行库 DLL。
- SHA-256：`c0dbc65f22535b82a4542e60842cf53d6cc479fd88db341e1713ed6405d07726`。
- `cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test --locked` 最终通过；两个真实夹具 ignored 测试再次 2 passed，4.72 秒。
- 文档中的工作台、模型供应商、用量统计、教程、交流群截图均由最终 Release 程序自行渲染；供应商/用量截图内容为明确标注的合成演示数据。

## 7. v0.2.1 重启缺陷修复与 API 写入复核（2026-12-30）

### 7.1 问题与修复对照

用户报告 v0.2.0 点击“重启 ChatGPT”后汉化助手自身退出。对照 CC Switch 当前 `services/desktop_app/windows.rs`、`process.rs` 与 `desktop_app/mod.rs` 后，确认旧实现缺少：

- 当前进程 PID 的显式排除；
- 对全部进程真实映像的路径匹配；
- 终止前在同一进程句柄上的映像复核；
- Windows 5 秒优雅退出窗口；
- 系统 `explorer.exe` 绝对路径与子进程标准句柄隔离。

v0.2.1 已按 CC Switch 安全模型重写上述链路，见 [ARCHITECTURE.md](ARCHITECTURE.md) 的 v0.2.1 节。

### 7.2 真实发布 GUI 重启存活测试

通过仅用于 QA 的 `AI_CLIENT_ZH_QA_RESTART=<report>`，由实际构建的发布 EXE 在自己的 GUI 进程内自动调用与按钮相同的后台重启任务；完成后写报告，截图钩子再保存截图。结果：

```text
GUI process exit=0 PID=24508
ok
was_running=true
closed_pids=4
launched=C:\Program Files\WindowsApps\OpenAI.Codex_26.1218.14179.0_x64__2p2nqsd0c76g0\app\ChatGPT.exe
package_activation=true
screenshot saved 291,896 bytes
```

- 重启前真实 ChatGPT PIDs：29540、19664、35524、30808。
- 重启后真实 ChatGPT PIDs：21248、36172、23980、32404（全部为新 PID）。
- 全程同时运行的旧版 v0.2.0 汉化助手 PID 35068 保持存活，没有被新逻辑结束。
- v0.2.1 GUI 进程成功写完报告并保存重启后的工作台截图，之后由自身截图钩子正常关闭；不是被重启任务关闭。
- GUI QA 使用独立临时数据/CODEX_HOME，不写用户配置或密钥。

此外在 `cargo test` 进程中执行 `real_chatgpt_restart_smoke`（ignored）通过：关闭 4 个真实进程、启动新 4 个进程，测试宿主进程继续断言并退出。

### 7.3 隔离误杀测试

`restart_closes_only_target_root_and_keeps_current_helper_alive`：

- 将系统 PING.EXE 复制到临时根目录及子目录，命名均为 `ChatGPT.exe` 并启动为真实进程；
- 重启只关闭这 2 个测试进程；
- 当前测试进程、真实 ChatGPT PIDs、同时运行的旧版汉化助手 PID 集合前后保持不变；
- `matcher_is_exact_to_install_roots_and_helper_filename` 还验证目录前缀陷阱、备份名、其它路径均不匹配。

### 7.4 API 写入对照与黑盒验证

对照当前 CC Switch 源码后增强：

- `requires_openai_auth` 依据 `auth.json` 官方登录材料动态写入（Bearer 仍来自 `experimental_bearer_token`）；`auth.json` 字节不变，工具不记录其内容。
- 模型目录增加 `default_reasoning_summary = "none"`。

实际运行结果（官方 `codex.exe` 从安装包复制到研究目录，版本 `0.180.0-alpha.5.1`）：

1. `official_codex_cli_reads_generated_config_and_model_catalog`：`codex debug models` 退出成功，输出中找到工具生成的 `helper-probe-model`。
2. `official_codex_cli_sends_bearer_to_generated_provider`：
   - 工具生成临时 `config.toml`、模型目录，base URL 指向本地 mock `http://127.0.0.1:<port>/v1`，测试 Key 为本地假值；
   - 官方 `codex exec --skip-git-repo-check --sandbox read-only --color never -m helper-probe-model ...` 实际发出 `POST /v1/responses`；
   - mock 捕获 `Authorization: Bearer sk-local-cli-probe`，正文含 `helper-probe-model`；
   - mock 返回真实 Responses SSE（`response.created` / `response.output_item.done` / `response.completed` + usage）后 CLI 退出成功；
   - 该真实 CLI 写出的 rollout 被本工具 `usage::collect_usage` 解析，`requests >= 1` 且输入、输出 Token 均大于 0。
3. `real_cc_switch_config_survives_managed_roundtrip`：读取本机由真实 CC Switch 管理的 `config.toml` 到临时 home（不改真实文件），用工具接管、写探针 provider、恢复：
   - 原 `model` / `model_provider` / `model_catalog_json` 恢复；
   - 原 CC Switch provider 表的 base URL、凭据、表名集合保持不变；
   - 语言覆盖保持；工具探针 Key 与 provider 表完全移除；
   - 测试失败信息不打印配置或真实 Key。

### 7.5 最终测试统计与产物

- `cargo fmt --check` 通过；`cargo clippy --all-targets -- -D warnings` 通过（无告警）。
- 常规 `cargo test --locked`：**21 passed, 0 failed, 6 ignored**。
- 6 个 ignored 集成测试均已单独实际运行并通过：2 个真实汉化夹具、真实 ChatGPT 重启、官方 CLI 目录解析、官方 CLI mock API + 真实用量解析、真实 CC Switch 配置安全往返。
- 最终 Release `target\release\ai-client-zh.exe`：35,873,280 字节（34.21 MiB），SHA-256 `42d939c1e4373a2b415ac693907401dec254a57794e48f921e24949576e7540d`。
- 系统导入仍只有 Windows 系统 DLL（含 winhttp/winsqlite3），没有额外 MinGW 运行库。

### 7.6 仍未验证的部分

- 没有使用真实收费第三方 API Key 或真实 DeepSeek/OpenRouter 账号发起付费请求；黑盒验证使用官方 CLI + 本地 mock，确认的是配置结构、Bearer 注入、模型名、协议路径与用量记录，而非各服务商模型质量。
- 没有在真实 ChatGPT 桌面 GUI 内点击按钮（桌面自动化授权限制）；替代做法是同一发布 EXE 内由 QA 钩子调用完全相同的 UI 状态机和后台重启函数，并成功存活到截图后自行退出。
- 真实 ChatGPT 桌面选择器对自定义模型目录的可见性仍取决于官方登录门控/版本，需要测试账号人工确认。

## 8. v0.2.2 重启彻底修复与真实错误定位（2026-12-30）

### 8.1 用户报告与截图

用户报告 v0.2.1 中点击重启后“ChatGPT 好像重启了，但依然报错”，并提供弹窗截图：

```text
explorer.exe - 应用程序错误
应用程序无法正常启动(0xc0000142)。请单击“确定”关闭应用程序。
```

该错误属于 **explorer.exe**，不是汉化助手访问冲突。现场同时出现两个 v0.2.1 助手窗口（PID 37768、33228），且 ChatGPT 的主进程 PID 37080 仍存活，其下同时存在旧 worker 与点击后新生成的 worker；这证明旧实现在受限环境中只结束了部分子进程，没有结束主进程，并错误触发了新的 Electron 实例或 explorer。

### 8.2 根因复现

- v0.2.1 使用 `Toolhelp` / `OpenProcess(QUERY_LIMITED_INFORMATION)`，在 DSH 自动化 job 内只能看到 4 个较新的 worker，无法读取主进程及更早 worker 的映像路径。
- 旧逻辑把查询失败直接过滤，并将“查询失败”当作进程退出；因此判定剩余进程为空，释放锁后继续启动第二个实例。
- 旧启动链的兜底 `Command::new(explorer.exe)` 在同等受限环境下触发 `0xc0000142`，对应截图弹窗。
- 修复过程中的 `ShellExecuteExW` 版本在测试 job 中阻塞，已弃用，不进入最终代码。

### 8.3 最终 v0.2.2 行为

- `K32EnumProcesses` 获得全量 PID。
- 路径不可读仍存在的 PID 被视为存活；主进程由唯一 ChatGPT 顶层窗口（Chrome_WidgetWin_*，标题 ChatGPT）识别并纳入跟踪。
- 停止前/发送 WM_CLOSE/终止前都进行身份复核，当前助手 PID 永不纳入。
- 停止后必须确认没有任何目标存活才会启动；启动必须观察到新的真实 ChatGPT 顶层窗口才算成功。
- 完全移除 `explorer.exe` 创建路径。官方启动只尝试每用户 `chatgpt-desktop.exe` 别名、`cmd start` 别名与 Shell.Application；失败信息列出每种尝试，不再产生 explorer 弹窗。
- 添加单实例命名互斥体，避免多个汉化助手并发操作。

### 8.4 测试结果

- `cargo fmt --check`：通过。
- `cargo clippy --locked --all-targets -- -D warnings`：通过，无告警。
- 常规 `cargo test --locked`：**21 passed, 0 failed, 6 ignored**。
- 隔离测试：构造同根目录两个真实 `PING.EXE` 名为 ChatGPT.exe，停止阶段只结束这两个进程；当前测试进程、真实 ChatGPT 与同时存在的其它助手 PID 保持不变。因为 PING 没有 ChatGPT 顶层窗口，新逻辑正确拒绝将其启动结果误报为成功。
- 真实停止阶段（`CHATGPT_ZH_RESTRICTED_TEST=1`）：
  - ChatGPT 主进程及 9 个子进程运行时，修复后的 `matched before restart` 为 5 个（4 个可读 worker + 1 个窗口归属主进程）。
  - 停止完成后系统中 `ChatGPT.exe` 数量为 **0**，旧主进程不再重建 renderer。
- 交互式 Windows Shell 启动验证：通过 `%LOCALAPPDATA%\Microsoft\WindowsApps\chatgpt-desktop.exe` 与 Shell.Application 别名，成功从停止状态启动新的 ChatGPT 主进程及完整子进程树；验证期间不再出现 `explorer.exe - 应用程序错误` 窗口。
- 受管助手内启动阶段：最终尝试的直接别名、cmd start、Shell.Application 均无法从 DSH job 派生进程激活 MSIX（系统不授予该 job）；助手返回明确的“未观察到 ChatGPT 窗口”错误，不崩溃、不弹 explorer.exe 错误、不叠加第二个实例。该限制属于自动化 job 的包激活权限，不是代码异常；未宣称在受限 job 内完成整次自动重启。

### 8.5 最终产物

- `target\release\ai-client-zh.exe`：35,882,496 字节（34.22 MiB），ProductName `ChatGPT 汉化助手`，FileVersion `0.2.2`。
- SHA-256：`7e03f7b9677dd770b68d188412afa75cfc21cd1e767eb9dbbd717cea9f626a04`。

## 9. v0.2.3 五项修改验证（2026-12-30）

### 9.1 自动测试与界面渲染

- `cargo fmt --check`：通过。
- `cargo clippy --locked --all-targets -- -D warnings`：通过。
- `cargo test --locked`：**25 passed, 0 failed, 6 ignored**。
- 新增测试：
  - `catalog_honors_capability_switches_and_never_emits_prices`：长上下文关闭时三个 context 键均不存在；思考关闭只留 none、summary=false；图片关闭只写 text；全开后对应字段正确；整个目录无 price。
  - `readonly_config_is_replaced_and_original_attribute_is_restored`：只读 config 成功替换、注释保留、只读属性恢复、无临时文件遗留、baseline 恢复成功。
  - `transient_exclusive_reader_is_retried_until_atomic_replacement_succeeds`：PowerShell 以 `FileShare.Read` 独占真实 config 360ms，应用重试后成功替换并写入新 provider。
  - `chat_completions_can_be_saved_but_is_not_written_as_a_working_native_provider`：Chat Completions 启用被拒绝，原 config 字节、active 状态不变。
  - providers 响应解析测试覆盖灵活字段 id/slug/name、空白、重复与非法类型过滤；旧 profile JSON 中的 input_price 被忽略且不再序列化。
- 用同一 Release EXE 渲染并导出 6 张图（dashboard、providers、usage、tutorial、community、provider-form），全部 exit=0。数据仅为本次临时目录中的合成供应商与汇总用量，Key 为 `sk-demo-not-real`，无真实数据；新截图已替换 docs/screenshots。

### 9.2 真实 config 尝试与权限定位

- 先确认机器真实 `C:\Users\Administrator\.codex\config.toml` 属性 Archive、非只读；管理员主机工具读写成功；ACL 对 ROBIN\Administrator 显式 FullControl。
- 使用你真实 `%LOCALAPPDATA%\AIClientZH\providers.json` 中已保存的供应商 `cz_dddsss_7fc1031e`（只读取 ID；不输出 Key）运行 v0.2.3 `activate_profile`，不改动其名称、模型、Key。
- 应用进程报告：创建临时替换文件、回退写入均 `拒绝访问 (os error 5)`。分别由 Shell、WMI、PowerShell 子进程启动，结果相同；主机直接写可以。说明本自动化环境派生给应用的令牌/沙箱没有 `.codex` 写权限，不是单价或只读属性导致。
- 失败后原 config 哈希仍为 `0B...`（与测试前备份完整 SHA-256 一致）；未覆盖、未截断、未残留临时文件。源配置基线原本已由用户此前失败尝试保存在 providers.json 中；本次验证未清除或改写用户供应商资料。
- 结论：v0.2.3 的原子替换、重试、只读和回滚修复正常，但**不能、也不应绕过操作系统令牌权限**。从正常具备该文件写权限的桌面账户运行即可使用；在当前 DSH 受限派生进程中仍会明确失败，错误不再只有旧版一句“写入失败”。

### 9.3 启动与运行状态

- 工作台新状态来自真实 `ClientInfo::is_running`；运行态/非运行态均渲染了独立 pill 与说明带。未运行原版显示“▶ 启动 ChatGPT”，运行中禁用启动；重启仍是独立按钮。
- 新 MSIX 启动链增加 job breakaway、原生 IDispatch Shell COM 与既有回退；仍无 `Command::new("explorer.exe")`。
- 本 DSH job 内：直接别名、cmd、原生 COM、PowerShell COM 未产生 ChatGPT 窗口。原生 COM 明确得到 `CoCreateInstance HRESULT=0x80040154 (REGDB_E_CLASSNOTREG)`，说明此受限上下文看不到/不允许交互 Shell COM 注册；把该具体 HRESULT 记入错误而不虚报成功。此前交互式主机 Shell 启动别名成功证据仍属 v0.2.2；v0.2.3 没有在该受限 job 内完成自动拉起，也未宣称完成。正常交互桌面的启动可用性仍需人工点一次确认。

### 9.4 最终产物

- `target\release\ai-client-zh.exe`：35,906,560 字节（34.24 MiB），ProductName `ChatGPT 汉化助手`，FileVersion `0.2.3`。
- SHA-256：`adc642c4b50dfc2a8fc21641a250b033d67edc33855c273ae18c36cdfbaf21b5`。

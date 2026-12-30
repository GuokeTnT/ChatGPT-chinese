# Codex 简体中文资源说明

此适配器优先使用 Codex 安装包自带的官方 `zh-CN` 语言包与 `native-menu-locales/zh-CN.json`，不在仓库中重复分发 OpenAI 的翻译文本。

配方只负责两件事：

1. 将设置中的 `desktop.localeOverride` 切换为 `zh-CN`。
2. 通过字节级锁定的补丁启用客户端自身的本地界面语言加载逻辑。

如果未来版本删除了中文资源，应为该版本新增经过独立审阅的翻译覆盖包，而不是把旧版本补丁套到新版本。

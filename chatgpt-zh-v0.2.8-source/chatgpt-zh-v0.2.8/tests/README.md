# 测试说明

行为测试与实现放在同一个 Rust 二进制 crate 中，位于各模块的 `#[cfg(test)] mod tests`，以避免为测试额外暴露动态库 ABI 或复制生产代码。

```powershell
cargo test
```

默认运行 9 个纯本地、无副作用的测试：配方等长性、MSIX 身份识别、路径归一化、TOML 配置往返、SQLite 事务标记及恢复、合成 ASAR 修补/拒绝/EXE 摘要同步。

## 需要真实安装的可选测试

仅在开发机上存在目标 Codex `26.1218.14179.0` 时运行：

```powershell
cargo test real_codex_archive_copy -- --ignored --nocapture
cargo test real_full_apply_then_rollback_is_transactional -- --ignored --nocapture
```

它们把官方文件复制到系统临时目录并只修改副本，使用临时 `CODEX_HOME` 和数据目录，不写真实安装与配置。测试结束删除副本；如果中途终止，需要清理 `%TEMP%\ai-zh-*` 下本次测试创建的大目录。

## 独立验证工具

`tools/verify_recipe.py` 不调用 Rust 修补代码，也不写任何文件。它独立读取 ASAR 头、验证 EXE 标记、原文件/分块哈希、查找串次数和补丁后哈希，适合在提交新配方前复核：

```powershell
python tools\verify_recipe.py --package "C:\Program Files\WindowsApps\OpenAI.Codex_26.1218.14179.0_x64__2p2nqsd0c76g0\app"
```

若 python 命令不可用，可用 `py -3`。项目本身不依赖 Python；它只是维护与校验工具。

仓库不包含官方客户端二进制、用户状态数据库或测试用的真实登录信息。

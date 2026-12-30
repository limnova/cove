---
name: cove-dev
description: Cove 项目开发规范：分层边界、产品与 CLI/App 版本模型、配置与凭据、错误处理、测试与提交清单。修改 Cove 代码或新增产品适配器前必须先读。
---

# Cove 开发规范

Cove 是按目录管理多个 AI 编程产品配置的工具，支持 Claude Code、Codex、OpenCode、Qoder、Antigravity 五个产品，每个产品区分 CLI 与 App 两个版本。CLI 和 GUI 共用 `cove-core`。

## 1. 分层与依赖方向

- `crates/core`：领域模型、配置读写、目录绑定、产品适配器。**禁止**依赖 clap、TUI、Tauri 等任何 UI/CLI 框架。
- `crates/cli`：参数解析与输出，只调用 core。业务规则禁止写在 CLI 层。
- `crates/gui`：Tauri v2 壳 + Svelte 5 前端，只通过 core 读写配置（Tauri command 在 `src-tauri/src/main.rs`），与 CLI 共用同一份配置文件。
- 依赖方向只能是 `cli/gui -> core`，禁止反向。
- GUI 视觉改动必须遵循 `crates/gui/DESIGN.md`：只用 `src/app.css` 里的 token，不引入第二套颜色、字体或随意时长；新交互需有动效且尊重 `prefers-reduced-motion`。
- GUI 在切换工具和 CLI/App 版本时保留 Profile 草稿。保存更新共享配置，另存为新建副本并绑定当前目录。右栏按适配器元数据展示写入位置，真实结果以 core 返回为准。验证时覆盖草稿保留、另存副本、切换目录绑定、保存与应用、跨工具快照回滚。

## 2. core 模块职责

- `model.rs`：纯数据类型（`Product`、`Edition`、`Profile`、`Provider`、`Binding`、`Config`）和纯方法。不放 IO。
- `config.rs`：配置文件定位、加载、保存。**所有配置文件的磁盘读写集中在这里**，其它模块不得自行 `fs::write` 配置。
- `binding.rs`：目录到 Profile 的解析，最深匹配优先。
- `ops.rs`：配置变更业务规则（profile 增删改、重命名同步绑定、目录绑定/解绑、字段校验）。CLI 与 GUI 的写操作必须调用这里，禁止在 CLI/Tauri command 里重复实现规则。
- `adapter/`：每个产品 × CLI/App 版本的适配器元数据与原生配置写入；产品路径、文件格式、启动参数**只能**出现在对应适配器里。CLI `apply`/`run` 与 GUI `apply_profile`/`launch_product` 都必须走 `project::apply_to_project`（内部调用 `adapter::apply_observed`），禁止绕过快照直接写项目配置。
- `doctor.rs`：只读健康检查（配置版本、重复/非法 profile、悬空绑定、缺失 skills、缺失环境变量、原生配置解析、缺失 CLI 命令）；`diagnose` 保持纯函数便于测试，环境/PATH/磁盘检查分别放在 `missing_env_vars` / `missing_commands` / `native_config_issues`，`run` 组合全部检查供 CLI 与 GUI 共用。
- `project.rs`：把 profile 应用到项目目录（带快照）与回滚；快照存于 `<config dir>/backups/<project key>/<id>/`，每个项目保留最近 10 份。CLI/GUI 的 apply 必须走 `project::apply_to_project`。
- `launch.rs`：为 GUI 生成在新终端窗口启动产品的命令描述。

## 3. 产品与版本（重点）

- 产品固定为 5 个：`claude-code`、`codex`、`opencode`、`qoder`、`antigravity`。
- 每个产品必须区分 `Edition::Cli` 和 `Edition::App`，两者配置目录通常不同，**禁止混用同一路径**。
- 新增或修改适配器前，先在本机或官方文档核实配置路径与字段，并在适配器注释里注明来源；禁止凭记忆猜路径。
- 支持哪些版本由适配器声明，不要在 `model.rs` 里写死某产品只支持某一版本。

## 4. 配置与凭据

- 配置文件：`<系统配置目录>/cove/config.toml`（Windows 为 `%APPDATA%\cove\config.toml`），TOML 格式。
- 写配置必须走 `config::save`（临时文件 + 备份 `.bak` + 替换），不要另写一套写盘逻辑。
- API key 等密钥**绝不**写入 `config.toml`，只存环境变量名（`api_key_env`）或系统凭据引用。
- 修改 schema 时保证向后兼容（`#[serde(default)]`），同步更新 README 示例和测试。

## 5. Rust 风格与错误处理

- edition 2024；类型大驼峰，函数/变量小驼峰，文件名小写下划线。
- 一个函数只做一件事，超过约 50 行考虑拆分；不写复述代码的注释，注释解释"为什么"。
- 公共类型和函数写 `///` 文档注释，说明约束和错误模式。
- 库代码禁止 `unwrap`/`expect`/`panic`；错误用 `thiserror` 定义在所属模块；CLI 层用 `anyhow` 加 `context`。
- 不添加未被要求的功能和抽象；只有一个调用方时不提前抽 trait，除非是跨产品适配器这类真实变化点。

## 6. 测试与提交前检查

- 纯逻辑（binding、序列化、config 读写）必须有单元测试，放在同文件 `#[cfg(test)] mod tests`。
- 测试不得读写真实用户目录，路径一律通过参数传入。
- 提交前依次通过：

```sh
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cd crates/gui && npm run check && npm run build && npm run test:e2e
```

## 7. 变更清单

- 新增产品/版本：只改 `adapters/` 和登记处，不改 `model.rs`（除非确有必要）。
- 新增命令：入口写在 `cli`，逻辑下沉到 `core` 并补测试。
- 一次提交只做一件事；提交信息格式 `type(scope): summary`，如 `feat(cli): add products command`。
- 改动影响行为时同步更新 README 和本 skill。

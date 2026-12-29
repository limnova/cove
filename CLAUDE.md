# Cove

按目录管理 Claude Code、Codex、OpenCode、Qoder、Antigravity 配置（供应商、skills、MCP）的工具，提供 CLI 与 GUI（Tauri v2 + Svelte 5），核心在 `crates/core`。

## 必读文档（动手前先看）

1. [`docs/design.md`](docs/design.md) — 产品定位与设计原则、领域模型、适配器能力矩阵与核实来源、模块划分、CLI/GUI 命令、当前边界与路线图。
2. [`.claude/skills/cove-dev/SKILL.md`](.claude/skills/cove-dev/SKILL.md) — 开发规范：分层依赖、模块职责、产品与 CLI/App 版本、凭据规则、Rust 风格、测试与提交清单。
3. [`crates/gui/DESIGN.md`](crates/gui/DESIGN.md) — GUI 视觉与动效规范（改界面必须遵守）。

## 关键约束速记

- 依赖方向只能是 `cli / gui → core`；业务规则放在 core（`ops.rs` 管配置变更，`adapter/` 管产品原生配置，`doctor.rs` 管健康检查），调用方不重复实现。
- 配置读写只走 `config.rs`；密钥只存环境变量名，不写入 `config.toml`。
- 产品路径、格式、启动参数只允许出现在 `crates/core/src/adapter/`，且需注明核实来源；新增前先查官方文档或本机实际文件。
- 每个产品区分 `cli` / `app` 两个 Edition，不混用。

## 常用命令

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --check

cd crates/gui
npm run check      # svelte-check
npm run build
npm run tauri dev  # 桌面应用
npm run dev        # 浏览器预览（演示数据）
```

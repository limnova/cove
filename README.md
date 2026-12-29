# Cove

按目录管理 AI 编程产品配置的轻量工具。给每个项目目录绑定一套配置（供应商、skills、MCP），在 Claude Code、Codex、OpenCode、Qoder、Antigravity 的 CLI 与 App 版本之间切换，不再全局来回改配置。

> 状态：早期开发中。已完成领域模型、配置读写、目录绑定、5 个产品 × CLI/App 的原生配置适配器、CLI 全部命令（含 apply 快照与回滚），以及 Tauri + Svelte 的桌面界面（查看工作区与健康检查、新建/编辑/删除 Profile、绑定/解绑目录、将 Profile 应用到当前项目并支持在新终端启动与撤销上次 Apply）。

**设计文档**：
- 产品定位、领域模型、适配器能力边界、模块划分与路线图：[`docs/design.md`](docs/design.md)
- GUI 设计系统（配色 / 字体 / 间距 / 动效原则）：[`crates/gui/DESIGN.md`](crates/gui/DESIGN.md)
- 开发规范（分层、命名、错误处理、测试、提交前检查）：[`.claude/skills/cove-dev/SKILL.md`](.claude/skills/cove-dev/SKILL.md)

## 支持的产品

每个产品区分 CLI 和 App 两个版本，配置写入产品自己的原生文件（不引入私有运行时格式）：

| 产品 | id | CLI 启动 | App 启动 | 项目级原生配置 |
|---|---|---|---|---|
| Claude Code | `claude-code` | `claude` | 手动打开 | `.mcp.json`、`.claude/settings.local.json`、`.claude/skills/` |
| Codex | `codex` | `codex` | `codex app` | `.codex/config.toml` |
| OpenCode | `opencode` | `opencode` | 手动打开 | `opencode.json`、`.opencode/skills/` |
| Qoder | `qoder` | `qoder` | 手动打开 | `.qoder/settings.local.json` |
| Antigravity | `antigravity` | `agy` | 手动打开 | `.agents/mcp_config.json` |

当前能力边界（未支持项会给出 warning，不会静默失败）：

- **Provider 写入**：Claude Code（`env` 中 `ANTHROPIC_BASE_URL` / `ANTHROPIC_MODEL`）、Codex（`model_providers`）；其余产品以各自原生方式配置。
- **MCP 写入**：5 个产品均支持，合并到各自项目级原生配置，不覆盖已有条目。
- **Skills 物化**：5 个产品均支持（从 `<config dir>/skills/<name>` 链接/复制到项目原生 skills 目录）。

## 结构

```
crates/
├── core/       领域模型、配置读写、目录绑定、产品适配器（无 UI 依赖）
├── cli/        `cove` 命令行
└── gui/        Tauri v2 + Svelte 5 桌面应用
    ├── src/            Svelte 界面与设计 token（app.css）
    ├── DESIGN.md       设计系统：配色、字体、间距、动效规范
    └── src-tauri/      Tauri 壳，通过 cove-core 读取配置
```

## 桌面界面

```sh
cd crates/gui
npm install
npm run tauri dev     # 桌面窗口
npm run dev           # 浏览器里预览（使用内置演示数据）
npm run check         # svelte-check
npm run build         # 前端产物到 dist/
```

界面支持：新建/编辑/删除 Profile（Provider、MCP 服务器、Skills）、绑定/解绑目录、把当前 Profile 写入产品原生项目配置（Products 页，写前自动快照）、在新终端窗口启动产品（Launch）、撤销上次 Apply（Undo last apply）、健康检查（Overview 页）、CLI/App 适配信息查看、设置弹窗（主题、语言、配置文件与当前目录）。所有写操作复用 `cove-core::ops`、`cove-core::project` 与 `cove-core::adapter`，与 CLI 落到同一份配置。

界面支持中英文（跟随系统语言，可在设置中切换）。交互遵循常见桌面范式：Overview 的产品卡片直达对应产品（`#products/<id>`，支持前进/后退），删除、解绑等破坏性操作先确认，编辑未保存关闭时提示放弃，操作成功以 Toast 反馈，弹窗支持焦点循环、Esc 关闭并恢复焦点。详情见 [`crates/gui/DESIGN.md`](crates/gui/DESIGN.md)。

设计规范与动效原则见 [`crates/gui/DESIGN.md`](crates/gui/DESIGN.md)。

## 使用

```sh
# 查看产品与原生配置路径
cove products

# 管理 profile（详细信息直接编辑 config.toml）
cove profile add work --base-url https://api.example.com --api-key-env ANTHROPIC_API_KEY --model my-model
cove profile list
cove profile show work
cove profile remove work

# 把目录绑定到 profile
cove bind . work
cove unbind .

# 查看当前目录命中的 profile
cove status

# 只把当前目录的 profile 写入产品的原生项目配置，不启动（自动保存快照）
cove apply claude-code --edition cli

# 查看 / 撤销当前目录最近一次 apply（恢复被改写的原生文件，删除新建文件）
cove rollback --list
cove rollback

# 健康检查：配置版本、绑定、skills、环境变量、原生配置解析、缺失的 CLI 命令
cove doctor

# 应用当前目录的 profile 并启动产品；`--` 之后的参数透传给产品
cove run claude-code
cove run codex --edition app
cove run opencode -- --continue
```

## 配置示例

`~/.config/cove/config.toml`（Windows：`%APPDATA%\cove\config.toml`）

```toml
[[profiles]]
name = "work"
skills = ["code-review"]

[profiles.provider]
base_url = "https://api.example.com"
api_key_env = "ANTHROPIC_API_KEY"
model = "my-model"

[[profiles.mcp]]
name = "tapd"
command = "uvx"
args = ["mcp-server-tapd"]

[profiles.mcp.env]
TAPD_ACCESS_TOKEN = "${TAPD_ACCESS_TOKEN}"

[[bindings]]
path = "D:/work"
profile = "work"
```

密钥只存环境变量名，不写入配置文件。Skills 放在 `<config dir>/skills/<name>/SKILL.md`，在 profile 的 `skills` 中按名称引用。

## 开发

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --check
```

GUI 检查与测试：

```sh
cd crates/gui
npm run check
npm run build
npm run test:e2e      # Playwright，浏览器演示模式
```

版本号在 `Cargo.toml`（workspace）、`crates/gui/package.json`、`crates/gui/src-tauri/Cargo.toml`、`crates/gui/src-tauri/tauri.conf.json` 保持一致，可用 `node scripts/check-versions.mjs` 校验。

Windows 安装包（NSIS / MSI，产物在 `crates/gui/src-tauri/target/release/bundle/`）：

```sh
cd crates/gui
npm run tauri:build
```

项目规范见 [`.claude/skills/cove-dev/SKILL.md`](.claude/skills/cove-dev/SKILL.md)，设计背景见 [`docs/design.md`](docs/design.md)。

## License

MIT

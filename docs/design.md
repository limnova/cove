# Cove 设计文档

本文记录 Cove 的产品定位、领域模型、架构决策与当前边界。改动设计时同步更新本文件，避免后续对话反复解释背景。

## 1. 定位

**一句话**：按目录管理 AI 编程产品配置（供应商、skills、MCP）的轻量工具，CLI 与桌面 GUI 共用同一套核心和同一份配置。

**要解决的问题**：
- 全局配置切 provider、切 skills/MCP 很麻烦（cc-switch 等工具偏大、以全局切换为主）。
- 不同项目需要不同的 skills / MCP / 供应商；每个目录单独手工维护又太繁琐。

**设计原则**：
1. **原生优先**：只读写各产品官方支持的原生配置文件和启动参数，不代理请求、不包一层 CLI、不发明私有运行时格式。产品原样运行，Cove 只负责写它的配置。
2. **按目录生效**：`Profile` 定义“一套配置”，`Binding` 把目录映射到 Profile，最深匹配目录优先。
3. **轻**：Rust 核心 + CLI；GUI 用 Tauri v2 系统 WebView（不打包 Chromium）；配置是单个 TOML。
4. **分层清晰**：`cli` / `gui` 只调用 `core`，禁止反向；业务规则全部在 `core`。
5. **能力以产品原生为准**：产品不支持的项明确给 warning，不静默失败、不伪造能力。

## 2. 领域模型

| 类型 | 位置 | 说明 |
|---|---|---|
| `Product` | `crates/core/src/model.rs` | 固定 5 个：`claude-code`、`codex`、`opencode`、`qoder`、`antigravity` |
| `Edition` | 同上 | `cli` / `app`。产品按 (product, edition) 寻址；两者配置目录可能不同，禁止混用路径 |
| `Profile` | 同上 | `name` + 可选 `Provider` + `skills: Vec<String>` + `mcp: Vec<McpServer>` |
| `Provider` | 同上 | `base_url`、`api_key_env`（**环境变量名**，不是密钥）、可选 `model` |
| `McpServer` | 同上 | 产品无关定义：`command`+`args`+`env`（stdio）或 `url`（remote），二选一 |
| `Binding` | 同上 | 目录绝对路径 → profile 名；`binding::resolve` 从当前目录向上找最近绑定 |
| `Config` | 同上 | `version` + `profiles` + `bindings`，持久化为 TOML |

**配置文件**：`<系统配置目录>/cove/config.toml`（Windows 为 `%APPDATA%\cove\config.toml`）。`config::save` 原子写入（临时文件 + 替换）、保留 `config.toml.bak`，并把 `version` 写为 `config::CURRENT_VERSION`（当前为 `1`）；缺失 `version` 的旧文件视为 `0`，由 `doctor` 提示并在下次保存时升级；文件缺失视为空配置。所有配置读写只能经过 `config.rs`。

**凭据规则**：API key 绝不写入 `config.toml`，只保存环境变量名；密钥由用户 shell / 系统环境提供。

**Skills 库**：`<config dir>/skills/<name>/SKILL.md`，Profile 里按名称引用；应用到项目时由适配器链接（失败则复制）到该产品的项目 skills 目录。

**Apply 快照**：`project::apply_to_project` 在每次写入前把被触及的原生文件快照到 `<config dir>/backups/<项目路径 FNV-1a 键>/<id>/`（`manifest.json` + `files/`），记录每个路径原本是文件还是不存在；每个项目保留最近 10 份。`project::rollback_last` 恢复最近一份（原文件还原内容、新建文件/链接删除）并消费该快照。回滚只覆盖快照记录过的路径，不触碰项目其他文件。

## 3. 产品适配器

每个产品 × 版本一条静态 `Adapter` 记录（`crates/core/src/adapter/mod.rs`），路径与 `source` 字段记录核实来源；写入逻辑在 `adapter/apply.rs`。

| 产品 | CLI 启动 | App 启动 | 用户级配置 | 项目级配置 |
|---|---|---|---|---|
| Claude Code | `claude` | 手动打开 | `~/.claude/settings.json` | `.mcp.json`、`.claude/settings.local.json`、`.claude/skills/` |
| Codex | `codex` | `codex app` | `~/.codex/config.toml` | `.codex/config.toml`、`.agents/skills/` |
| OpenCode | `opencode` | 手动打开 | `~/.config/opencode/opencode.json` | `opencode.json`、`.opencode/skills/` |
| Qoder | `qoder` | 手动打开 | `~/.qoder/settings.json` | `.qoder/settings.local.json`、`.qoder/skills/` |
| Antigravity | `agy` | 手动打开 | `~/.gemini/config/mcp_config.json` | `.agents/mcp_config.json`、`.agents/skills/` |

### 3.1 能力边界（`adapter::apply`）

写入均为**合并**：只更新 Profile 拥有的条目，保留文件里其它手写配置。

| 能力 | Claude Code | Codex | OpenCode | Qoder | Antigravity |
|---|---|---|---|---|---|
| MCP | `.mcp.json` `mcpServers`（stdio/http） | `.codex/config.toml` `mcp_servers`（stdio / streamable HTTP `url`） | `opencode.json` `mcp.servers`（local/remote） | `.qoder/settings.local.json` `mcpServers` | `.agents/mcp_config.json` `mcpServers`（remote 用 `serverUrl`） |
| Provider | `.claude/settings.local.json` `env`：`ANTHROPIC_BASE_URL`、`ANTHROPIC_MODEL` | `model_provider` + `model_providers.<id>`（`base_url`、`env_key`）+ `model` | 不支持（warning），原生 `providers` 配置 | 不支持（warning），官方要求用 `/model` BYOK 向导 | 不支持（warning） |
| Skills | `.claude/skills/` | `.agents/skills/` | `.opencode/skills/` | `.qoder/skills/` | `.agents/skills/` |

补充：
- Claude Code 若 `api_key_env` 不是 `ANTHROPIC_API_KEY` 会提示：Anthropic 客户端只认该变量。
- 已存在同名 MCP / skill 时保留现有或跳过，不覆盖。
- 能力判断以 `adapter/mod.rs` 的 `project_mcp` / `project_settings` / `project_skills` / `launch` 字段为准；未支持项返回 warning。

### 3.2 适配器核实来源

- Claude Code：`code.claude.com/docs/en/settings`、`/mcp`（CLI 与桌面端读同一套文件）。
- OpenCode：`opencode.ai/docs/config` + 本机 `~/.config/opencode/opencode.json`。
- Qoder：`docs.qoder.com/cli/settings`、`/cli/mcp-reference`、`/cli/custom-models` + 本机 `~/.qoder/settings.json`。
- Antigravity：`antigravity.google/docs/mcp`、`/docs/skills` + 本机 `agy --help`、`~/.gemini/config/`、`~/.agents/skills/`、项目内 `.agents/skills/`。
- Codex：本机 `~/.codex/config.toml`（含 `url` 远程 MCP 条目）与 `codex --help`、`codex mcp add --help`；skills：`learn.chatgpt.com/docs/build-skills`（项目 `.agents/skills/`）。
- Qoder skills：`docs.qoder.com/cli/Skills` + 本机 `~/.qoder/skills/`（项目 `.qoder/skills/`）。
- 新增/修改适配器前必须重新核实并更新 `source` 字段。

## 4. 架构与模块

```
crates/
├── core/                 无 UI 依赖
│   ├── model.rs          数据类型与纯方法
│   ├── config.rs         配置定位、加载、原子保存 + 备份
│   ├── binding.rs        目录 → Profile 解析（最深优先）
│   ├── ops.rs            配置变更规则（唯一业务写入口）
│   ├── project.rs        项目级 apply 编排（写前快照）与回滚
│   ├── launch.rs         GUI 在新终端窗口启动产品的命令描述
│   ├── doctor.rs         只读健康检查（diagnose 纯函数 + 环境/PATH/原生配置检查）
│   └── adapter/          适配器元数据 + 原生配置写入
├── cli/                  `cove` 命令（clap），只调用 core
└── gui/                  Tauri v2 + Svelte 5
    ├── src/              界面（token 在 app.css，设计规范在 DESIGN.md）
    └── src-tauri/        Tauri 壳；DTO 用 camelCase，命令只调用 core
```

**依赖方向**：`cli / gui → core`，禁止反向。GUI 的 `src-tauri` 是独立 Cargo 项目（不在根 workspace 内），依赖 path 指向 `crates/core`。

**`ops.rs` 规则**（CLI 与 GUI 共用，禁止在调用方重复实现）：
- 名称 trim 且唯一；`add_profile` 拒绝重复。
- `update_profile` 支持重命名，并同步更新指向旧名的 `bindings`。
- `remove_profile` 拒绝被任何 binding 引用的 profile。
- 校验：provider 需要 `base_url` 和 `api_key_env`；每个 MCP 必须且只能设置 `command` 或 `url` 之一。
- `bind` 需要 profile 存在，同一目录重复绑定会替换；`unbind` 目录未绑定时报错。
- 路径用 `absolute_dir` 归一化（绝对化 + 去掉 `.`），作为比较键。

**`doctor.rs` 检查项**（`doctor::run` 组合全部检查，CLI 与 GUI 共用）：
- 重复 profile 名、profile 校验失败（error）
- 配置版本缺失或高于当前支持版本（warning，`diagnose`）
- 绑定指向不存在的 profile（error）
- 绑定目录不存在、重复绑定同一目录（warning）
- profile 引用的 skill 不在 skills 目录（warning）
- provider `api_key_env` 与 MCP `env` 中 `${VAR}` 引用的环境变量未设置（warning，只报变量名；空值视为未设置；`missing_env_vars`）
- 已绑定目录下产品原生 JSON/TOML 文件存在但解析失败（error，`native_config_issues`）
- PATH 上缺少产品 CLI 命令（warning，`missing_commands`）

## 5. 命令与交互

### CLI（`crates/cli/src/main.rs`）

| 命令 | 行为 |
|---|---|
| `cove products` | 列出 10 个 product/edition 的启动命令与配置路径 |
| `cove status` | 显示配置路径与当前目录命中的 profile |
| `cove profile list/show/add/remove` | profile 管理（`add` 可带 `--base-url --api-key-env --model`；细节字段直接编辑 config.toml 或 GUI） |
| `cove bind <path> <profile>` / `unbind <path>` | 目录绑定管理 |
| `cove apply <product> [--edition]` | 写入原生项目配置，写前自动保存快照；输出写入文件与快照 id |
| `cove run <product> [--edition] [-- args...]` | 先 apply（含快照），再启动产品；`--` 后参数透传；无启动命令的版本提示手动打开 |
| `cove rollback [--list]` | 恢复当前目录最近一次 apply 触及的文件并消费该快照；`--list` 只列出快照 |
| `cove doctor` | 健康检查；有 error 时退出码非 0 |

### GUI（`crates/gui/`）

- 在工作区左侧切换工具和 CLI/App 版本，右侧编辑共享 Profile 并查看绑定范围。各配置分组根据适配器元数据和草稿显示写入位置。底部固定操作栏提供保存、另存为、应用与启动。直接保存更新共享配置，另存为创建副本并绑定当前目录。跨工具保留同一草稿。回滚始终针对当前目录的最近一份快照。
- 启动产品：GUI 复用 `project::apply_to_project` 先写入配置，再用 `launch::terminal_command` 打开新终端窗口运行产品（Windows 优先 `wt`，否则 `cmd /C start ... cmd /K`；Unix 依次尝试 `x-terminal-emulator` / `gnome-terminal` / `konsole`）。产品 CLI 不在 PATH 或该版本没有启动命令时明确报错/禁用按钮。
- Tauri 命令（`src-tauri/src/main.rs`）：`get_state`、`save_profile`、`delete_profile`、`bind_directory`、`unbind_directory`、`apply_profile`、`launch_product`、`rollback_project`、`list_snapshots`、`run_doctor`；每次写操作后返回最新完整状态。
- 浏览器预览（`npm run dev`）没有 Tauri 时走 `src/lib/actions.ts` 的内存演示数据（`demo.ts`），行为与 core 规则保持一致（含内存快照与回滚）。
- 窗口：无系统标题栏（`decorations: false`），自定义可拖动顶栏（`TitleBar.svelte`），权限在 `src-tauri/capabilities/default.json`。
- 视觉与动效：见 [`crates/gui/DESIGN.md`](../crates/gui/DESIGN.md)（配色、字体阶梯、间距、迪士尼原则转译的时长与缓动、减少动效支持）。

## 6. 当前状态与已知边界

已完成：
- core 模型 / 配置（带 schema 版本）/ 绑定 / ops / doctor / 5 产品 × 2 版本适配器
- 项目级 apply 快照与回滚（每项目保留最近 10 份）；GUI 与 CLI 共用 `project.rs`
- CLI 全部命令（含 `rollback`）
- GUI 支持新建、编辑、切换目录配置、应用、启动、回滚、明暗主题与自定义标题栏。删除配置、解绑和健康检查通过 CLI 操作。
- 适配器补齐：Codex 远程 MCP（`url`）、Codex / Qoder / Antigravity 的 skills 物化
- doctor：配置版本、密钥环境变量存在性、绑定目录下原生配置可解析性
- 测试：core 单元 + `crates/core/tests/project_flow.rs` 集成流程；GUI Playwright 端到端（浏览器演示模式）
- 分发：`scripts/check-versions.mjs` 校验版本一致；Windows 打包目标 NSIS/MSI（`tauri.windows.conf.json`）

边界 / 待验证：
- Qoder CLI 的启动命令名 `qoder` 来自文档，本机未安装 Qoder CLI，未真机验证；本机 `cove doctor` 也会提示其不在 PATH。
- Codex 项目级 `.codex/config.toml` 写入按官方文档与本地全局配置推断，首次真机使用值得验证。
- Codex 远程 MCP 仅写 `url`，`bearer_token_env_var` 等认证字段需用户手写或后续扩展到 MCP 模型。
- Provider 写入仅 Claude Code / Codex。
- App 版本除 Codex 外没有命令行启动方式，GUI 的 Launch 按钮对这些版本禁用，提示手动打开。
- 回滚是单步消费语义（恢复最近一份快照并删除它）；快照不随项目目录删除而自动清理。
- macOS / Linux 打包与签名尚未配置；Unix 终端启动未在 macOS 默认 Terminal 上适配。

## 7. 路线图（待办）

1. macOS / Linux 打包与签名流程；macOS 终端启动适配。
2. Skills 库的管理界面（导入、编辑、删除 `<config dir>/skills`）。
3. MCP 认证字段扩展（如 Codex `bearer_token_env_var`、remote headers）。
4. 用户级配置写入（当前只写项目级原生文件）。
5. 更多 doctor 检查（如绑定目录不是 git 仓库的提示）。

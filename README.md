# Cove

按目录管理 AI 编程产品配置的轻量工具。给每个项目目录绑定一套配置（供应商、skills、MCP），在 Claude Code、Codex、OpenCode、Qoder、Antigravity 的 CLI 与 App 版本之间切换，不再全局来回改配置。

> 状态：初始化阶段。已完成领域模型、配置读写、目录绑定与最小 CLI；产品适配器与 GUI 待实现。

## 支持的产品

每个产品区分 CLI 和 App 两个版本：

| 产品 | id | CLI | App |
|---|---|---|---|
| Claude Code | `claude-code` | ✓ | ✓ |
| Codex | `codex` | ✓ | ✓ |
| OpenCode | `opencode` | ✓ | ✓ |
| Qoder | `qoder` | ✓ | ✓ |
| Antigravity | `antigravity` | ✓ | ✓ |

## 结构

```
crates/
├── core/   领域模型、配置读写、目录绑定、产品适配器（无 UI 依赖）
├── cli/    `cove` 命令行
└── gui/    Tauri v2 桌面应用（待实现）
```

## 配置示例

`~/.config/cove/config.toml`（Windows：`%APPDATA%\cove\config.toml`）

```toml
[[profiles]]
name = "work"
skills = ["code-review"]
mcp = ["gitlab"]

[profiles.provider]
base_url = "https://api.example.com"
api_key_env = "ANTHROPIC_API_KEY"

[[bindings]]
path = "D:/work"
profile = "work"
```

密钥只存环境变量名，不写入配置文件。

## 开发

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --check
```

项目规范见 [`.claude/skills/cove-dev/SKILL.md`](.claude/skills/cove-dev/SKILL.md)。

## License

MIT

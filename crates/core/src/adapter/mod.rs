//! Per-product adapters: where each product keeps its native config, how to
//! launch it, and how to translate a Cove profile into its native files.
//!
//! All writes go through `apply`, which edits the product's own native files
//! (JSON/TOML) and never introduces a Cove-specific runtime format.

mod apply;

pub(crate) use apply::apply_observed;
pub use apply::{ApplyError, ApplyReport, apply};

use crate::model::{Edition, Product};

/// How a product edition is launched from the command line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Launch {
    pub program: &'static str,
    pub args: &'static [&'static str],
}

/// Static facts about one (product, edition) pair.
///
/// Paths are relative: `user_config` to the user's home directory,
/// `project_*` to the project root. `source` records where they were verified.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Adapter {
    pub product: Product,
    pub edition: Edition,
    pub launch: Option<Launch>,
    pub user_config: &'static str,
    pub project_mcp: Option<&'static str>,
    pub project_settings: Option<&'static str>,
    pub project_skills: Option<&'static str>,
    pub source: &'static str,
}

const CLAUDE_USER: &str = ".claude/settings.json";
const CODEX_USER: &str = ".codex/config.toml";
const OPENCODE_USER: &str = ".config/opencode/opencode.json";
const QODER_USER: &str = ".qoder/settings.json";
const ANTIGRAVITY_USER: &str = ".gemini/config/mcp_config.json";

/// All supported product editions.
pub const ADAPTERS: &[Adapter] = &[
    Adapter {
        product: Product::ClaudeCode,
        edition: Edition::Cli,
        launch: Some(Launch {
            program: "claude",
            args: &[],
        }),
        user_config: CLAUDE_USER,
        project_mcp: Some(".mcp.json"),
        project_settings: Some(".claude/settings.local.json"),
        project_skills: Some(".claude/skills"),
        source: "code.claude.com/docs/en/settings, /mcp; CLI and desktop app read the same files",
    },
    Adapter {
        product: Product::ClaudeCode,
        edition: Edition::App,
        launch: None,
        user_config: CLAUDE_USER,
        project_mcp: Some(".mcp.json"),
        project_settings: Some(".claude/settings.local.json"),
        project_skills: Some(".claude/skills"),
        source: "code.claude.com/docs/en/settings; desktop app reads the same files as the CLI",
    },
    Adapter {
        product: Product::Codex,
        edition: Edition::Cli,
        launch: Some(Launch {
            program: "codex",
            args: &[],
        }),
        user_config: CODEX_USER,
        project_mcp: Some(".codex/config.toml"),
        project_settings: Some(".codex/config.toml"),
        project_skills: Some(".agents/skills"),
        source: "local ~/.codex/config.toml; project-level .codex/config.toml; skills: learn.chatgpt.com/docs/build-skills (.agents/skills)",
    },
    Adapter {
        product: Product::Codex,
        edition: Edition::App,
        launch: Some(Launch {
            program: "codex",
            args: &["app"],
        }),
        user_config: CODEX_USER,
        project_mcp: Some(".codex/config.toml"),
        project_settings: Some(".codex/config.toml"),
        project_skills: Some(".agents/skills"),
        source: "`codex app` launches the desktop app (codex --help); shares config.toml; skills: learn.chatgpt.com/docs/build-skills",
    },
    Adapter {
        product: Product::OpenCode,
        edition: Edition::Cli,
        launch: Some(Launch {
            program: "opencode",
            args: &[],
        }),
        user_config: OPENCODE_USER,
        project_mcp: Some("opencode.json"),
        project_settings: None,
        project_skills: Some(".opencode/skills"),
        source: "opencode.ai/docs/config; local ~/.config/opencode/opencode.json",
    },
    Adapter {
        product: Product::OpenCode,
        edition: Edition::App,
        launch: None,
        user_config: OPENCODE_USER,
        project_mcp: Some("opencode.json"),
        project_settings: None,
        project_skills: Some(".opencode/skills"),
        source: "opencode.ai/docs/config; shares opencode.json project config",
    },
    Adapter {
        product: Product::Qoder,
        edition: Edition::Cli,
        launch: Some(Launch {
            program: "qoder",
            args: &[],
        }),
        user_config: QODER_USER,
        project_mcp: Some(".qoder/settings.local.json"),
        project_settings: None,
        project_skills: Some(".qoder/skills"),
        source: "docs.qoder.com/cli/settings, /cli/mcp-reference, /cli/Skills; local ~/.qoder/settings.json, ~/.qoder/skills",
    },
    Adapter {
        product: Product::Qoder,
        edition: Edition::App,
        launch: None,
        user_config: QODER_USER,
        project_mcp: Some(".qoder/settings.local.json"),
        project_settings: None,
        project_skills: Some(".qoder/skills"),
        source: "local ~/.qoder/settings.json (IDE app uses the same .qoder directory); skills: docs.qoder.com/cli/Skills (.qoder/skills)",
    },
    Adapter {
        product: Product::Antigravity,
        edition: Edition::Cli,
        launch: Some(Launch {
            program: "agy",
            args: &[],
        }),
        user_config: ANTIGRAVITY_USER,
        project_mcp: Some(".agents/mcp_config.json"),
        project_settings: None,
        project_skills: Some(".agents/skills"),
        source: "antigravity.google/docs/mcp, /docs/skills; local agy --help, ~/.agents/skills",
    },
    Adapter {
        product: Product::Antigravity,
        edition: Edition::App,
        launch: None,
        user_config: ANTIGRAVITY_USER,
        project_mcp: Some(".agents/mcp_config.json"),
        project_settings: None,
        project_skills: Some(".agents/skills"),
        source: "antigravity.google/docs/mcp, /docs/skills; IDE and agy share global and workspace MCP config and .agents/skills",
    },
];

/// Look up the adapter for a product edition.
pub fn find(product: Product, edition: Edition) -> Option<&'static Adapter> {
    ADAPTERS
        .iter()
        .find(|adapter| adapter.product == product && adapter.edition == edition)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_product_edition_has_an_adapter() {
        for product in Product::ALL {
            for edition in Edition::ALL {
                assert!(
                    find(product, edition).is_some(),
                    "missing {product:?}/{edition:?}"
                );
            }
        }
    }

    #[test]
    fn cli_editions_have_launch_commands() {
        let cli = ADAPTERS
            .iter()
            .filter(|adapter| adapter.edition == Edition::Cli)
            .all(|adapter| adapter.launch.is_some());
        assert!(cli);
    }
}

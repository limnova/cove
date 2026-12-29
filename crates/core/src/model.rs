//! Domain types shared by the CLI and (later) the GUI.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// An agent product that Cove manages configuration for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Product {
    ClaudeCode,
    Codex,
    OpenCode,
    Qoder,
    Antigravity,
}

impl Product {
    pub const ALL: [Product; 5] = [
        Product::ClaudeCode,
        Product::Codex,
        Product::OpenCode,
        Product::Qoder,
        Product::Antigravity,
    ];

    /// Stable identifier used in config files and on the command line.
    pub fn id(self) -> &'static str {
        match self {
            Product::ClaudeCode => "claude-code",
            Product::Codex => "codex",
            Product::OpenCode => "opencode",
            Product::Qoder => "qoder",
            Product::Antigravity => "antigravity",
        }
    }

    pub fn from_id(id: &str) -> Option<Product> {
        Product::ALL.into_iter().find(|p| p.id() == id)
    }
}

/// How a product is installed. The CLI and app editions are addressed as a
/// (product, edition) pair because their configuration can diverge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Edition {
    Cli,
    App,
}

impl Edition {
    pub const ALL: [Edition; 2] = [Edition::Cli, Edition::App];

    /// Stable identifier used in config files and on the command line.
    pub fn id(self) -> &'static str {
        match self {
            Edition::Cli => "cli",
            Edition::App => "app",
        }
    }

    pub fn from_id(id: &str) -> Option<Edition> {
        Edition::ALL.into_iter().find(|e| e.id() == id)
    }
}

/// The whole persisted state in `config.toml`.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Config {
    /// Schema version. `0` means a file written before versions were recorded;
    /// `config::save` stamps `config::CURRENT_VERSION`.
    #[serde(default)]
    pub version: u32,
    #[serde(default)]
    pub profiles: Vec<Profile>,
    #[serde(default)]
    pub bindings: Vec<Binding>,
}

/// A named bundle of AI settings applied to every product edition.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider: Option<Provider>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub skills: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mcp: Vec<McpServer>,
}

/// Model endpoint settings. The API key itself never lives in config.toml;
/// only the name of the environment variable that holds it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Provider {
    pub base_url: String,
    pub api_key_env: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
}

/// A product-neutral MCP server definition, translated into each product's
/// native format by its adapter. Either `command` (stdio) or `url` (remote) is set.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpServer {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub args: Vec<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub env: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// Binds a directory to a profile. The deepest matching directory wins.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Binding {
    pub path: PathBuf,
    pub profile: String,
}

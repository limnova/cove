//! Writes a Cove profile into each product's native project-level files.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

use super::Adapter;
use crate::model::{McpServer, Product, Profile};

#[derive(Debug, thiserror::Error)]
pub enum ApplyError {
    #[error("failed to read {path}: {source}")]
    Read { path: PathBuf, source: io::Error },
    #[error("failed to parse {path}: {message}")]
    Parse { path: PathBuf, message: String },
    #[error("failed to write {path}: {source}")]
    Write { path: PathBuf, source: io::Error },
    #[error("MCP server `{0}` must set exactly one of `command` or `url`")]
    InvalidMcp(String),
    #[error("failed to back up {path}: {source}")]
    Backup { path: PathBuf, source: io::Error },
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ApplyReport {
    /// Native files created or updated.
    pub files: Vec<PathBuf>,
    /// Things the adapter could not apply, shown to the user.
    pub warnings: Vec<String>,
}

/// Apply `profile` to `project_dir` using the product edition's native files.
///
/// Existing entries in those files are preserved; only the keys owned by the
/// profile (`mcpServers` entries, provider settings, skill links) are updated.
pub fn apply(
    adapter: &Adapter,
    profile: &Profile,
    project_dir: &Path,
    skills_dir: &Path,
) -> Result<ApplyReport, ApplyError> {
    apply_observed(adapter, profile, project_dir, skills_dir, &mut |_| Ok(()))
}

/// Like [`apply`], but calls `before_write` with each path just before Cove
/// creates or overwrites it, so callers can snapshot the previous state.
pub(crate) fn apply_observed(
    adapter: &Adapter,
    profile: &Profile,
    project_dir: &Path,
    skills_dir: &Path,
    before_write: &mut dyn FnMut(&Path) -> Result<(), ApplyError>,
) -> Result<ApplyReport, ApplyError> {
    let mut report = ApplyReport::default();

    if profile.provider.is_some()
        && !matches!(adapter.product, Product::ClaudeCode | Product::Codex)
    {
        report.warnings.push(format!(
            "{}: provider settings are not written by Cove; configure them natively.",
            adapter.product.id()
        ));
    }
    if !profile.skills.is_empty() && adapter.project_skills.is_none() {
        report.warnings.push(format!(
            "{}: project skills are not supported yet.",
            adapter.product.id()
        ));
    }

    match adapter.product {
        Product::ClaudeCode => {
            apply_claude(adapter, profile, project_dir, &mut report, before_write)?
        }
        Product::Codex => apply_codex(adapter, profile, project_dir, &mut report, before_write)?,
        Product::OpenCode => {
            apply_opencode(adapter, profile, project_dir, &mut report, before_write)?
        }
        Product::Qoder => apply_qoder(adapter, profile, project_dir, &mut report, before_write)?,
        Product::Antigravity => {
            apply_antigravity(adapter, profile, project_dir, &mut report, before_write)?
        }
    }
    apply_skills(
        adapter,
        profile,
        project_dir,
        skills_dir,
        &mut report,
        before_write,
    )?;
    Ok(report)
}

fn apply_claude(
    adapter: &Adapter,
    profile: &Profile,
    project_dir: &Path,
    report: &mut ApplyReport,
    before_write: &mut dyn FnMut(&Path) -> Result<(), ApplyError>,
) -> Result<(), ApplyError> {
    if let Some(provider) = &profile.provider {
        let path = project_dir.join(
            adapter
                .project_settings
                .unwrap_or(".claude/settings.local.json"),
        );
        let mut doc = read_json(&path)?;
        let root = object_mut(&mut doc, &path)?;
        let env = child_object_mut(root, "env", &path)?;
        env.insert(
            "ANTHROPIC_BASE_URL".into(),
            Value::String(provider.base_url.clone()),
        );
        if let Some(model) = &provider.model {
            env.insert("ANTHROPIC_MODEL".into(), Value::String(model.clone()));
        }
        before_write(&path)?;
        write_json(&path, &doc)?;
        report.files.push(path);
        if provider.api_key_env != "ANTHROPIC_API_KEY" {
            report.warnings.push(format!(
                "claude-code: Anthropic clients read ANTHROPIC_API_KEY, but the provider expects `{}`. Export the key as ANTHROPIC_API_KEY or change api_key_env.",
                provider.api_key_env
            ));
        }
    }

    if !profile.mcp.is_empty() {
        let path = project_dir.join(adapter.project_mcp.unwrap_or(".mcp.json"));
        let mut doc = read_json(&path)?;
        let root = object_mut(&mut doc, &path)?;
        let servers = child_object_mut(root, "mcpServers", &path)?;
        for server in &profile.mcp {
            servers.insert(server.name.clone(), claude_mcp_entry(server)?);
        }
        before_write(&path)?;
        write_json(&path, &doc)?;
        report.files.push(path);
    }
    Ok(())
}

fn apply_codex(
    adapter: &Adapter,
    profile: &Profile,
    project_dir: &Path,
    report: &mut ApplyReport,
    before_write: &mut dyn FnMut(&Path) -> Result<(), ApplyError>,
) -> Result<(), ApplyError> {
    if profile.provider.is_none() && profile.mcp.is_empty() {
        return Ok(());
    }
    let path = project_dir.join(adapter.project_mcp.unwrap_or(".codex/config.toml"));
    let mut doc = read_toml(&path)?;

    if let Some(provider) = &profile.provider {
        let id = provider_id(&profile.name);
        doc.insert("model_provider".into(), toml::Value::String(id.clone()));
        if let Some(model) = &provider.model {
            doc.insert("model".into(), toml::Value::String(model.clone()));
        }
        let mut entry = toml::Table::new();
        entry.insert("name".into(), toml::Value::String(id.clone()));
        entry.insert(
            "base_url".into(),
            toml::Value::String(provider.base_url.clone()),
        );
        entry.insert(
            "env_key".into(),
            toml::Value::String(provider.api_key_env.clone()),
        );
        let providers = child_toml_table(&mut doc, "model_providers", &path)?;
        providers.insert(id, toml::Value::Table(entry));
    }

    if !profile.mcp.is_empty() {
        let servers = child_toml_table(&mut doc, "mcp_servers", &path)?;
        for server in &profile.mcp {
            let mut entry = toml::Table::new();
            match (&server.command, &server.url) {
                (Some(command), None) => {
                    entry.insert("command".into(), toml::Value::String(command.clone()));
                    entry.insert(
                        "args".into(),
                        toml::Value::Array(
                            server
                                .args
                                .iter()
                                .cloned()
                                .map(toml::Value::String)
                                .collect(),
                        ),
                    );
                    if !server.env.is_empty() {
                        let env = server
                            .env
                            .iter()
                            .map(|(k, v)| (k.clone(), toml::Value::String(v.clone())))
                            .collect();
                        entry.insert("env".into(), toml::Value::Table(env));
                    }
                }
                // streamable HTTP server: `codex mcp add <name> --url <url>`.
                (None, Some(url)) => {
                    entry.insert("url".into(), toml::Value::String(url.clone()));
                }
                _ => return Err(ApplyError::InvalidMcp(server.name.clone())),
            }
            servers.insert(server.name.clone(), toml::Value::Table(entry));
        }
    }

    let text = toml::to_string_pretty(&doc).map_err(|err| ApplyError::Parse {
        path: path.clone(),
        message: err.to_string(),
    })?;
    before_write(&path)?;
    write_text(&path, &text)?;
    report.files.push(path);
    Ok(())
}

fn apply_opencode(
    adapter: &Adapter,
    profile: &Profile,
    project_dir: &Path,
    report: &mut ApplyReport,
    before_write: &mut dyn FnMut(&Path) -> Result<(), ApplyError>,
) -> Result<(), ApplyError> {
    if profile.mcp.is_empty() {
        return Ok(());
    }
    let path = project_dir.join(adapter.project_mcp.unwrap_or("opencode.json"));
    let mut doc = read_json(&path)?;
    let root = object_mut(&mut doc, &path)?;
    let mcp = child_object_mut(root, "mcp", &path)?;
    let servers = child_object_mut(mcp, "servers", &path)?;
    for server in &profile.mcp {
        let entry = match (&server.command, &server.url) {
            (Some(command), None) => {
                let mut command_line = vec![command.clone()];
                command_line.extend(server.args.iter().cloned());
                json!({
                    "type": "local",
                    "command": command_line,
                    "environment": server.env,
                })
            }
            (None, Some(url)) => json!({ "type": "remote", "url": url }),
            _ => return Err(ApplyError::InvalidMcp(server.name.clone())),
        };
        servers.insert(server.name.clone(), entry);
    }
    before_write(&path)?;
    write_json(&path, &doc)?;
    report.files.push(path);
    Ok(())
}

fn apply_qoder(
    adapter: &Adapter,
    profile: &Profile,
    project_dir: &Path,
    report: &mut ApplyReport,
    before_write: &mut dyn FnMut(&Path) -> Result<(), ApplyError>,
) -> Result<(), ApplyError> {
    if profile.mcp.is_empty() {
        return Ok(());
    }
    let path = project_dir.join(adapter.project_mcp.unwrap_or(".qoder/settings.local.json"));
    let mut doc = read_json(&path)?;
    let root = object_mut(&mut doc, &path)?;
    let servers = child_object_mut(root, "mcpServers", &path)?;
    for server in &profile.mcp {
        let entry = match (&server.command, &server.url) {
            (Some(command), None) => json!({
                "command": command,
                "args": server.args,
                "env": server.env,
            }),
            (None, Some(url)) => json!({ "url": url }),
            _ => return Err(ApplyError::InvalidMcp(server.name.clone())),
        };
        servers.insert(server.name.clone(), entry);
    }
    before_write(&path)?;
    write_json(&path, &doc)?;
    report.files.push(path);
    Ok(())
}

fn apply_antigravity(
    adapter: &Adapter,
    profile: &Profile,
    project_dir: &Path,
    report: &mut ApplyReport,
    before_write: &mut dyn FnMut(&Path) -> Result<(), ApplyError>,
) -> Result<(), ApplyError> {
    if profile.mcp.is_empty() {
        return Ok(());
    }
    let path = project_dir.join(adapter.project_mcp.unwrap_or(".agents/mcp_config.json"));
    let mut doc = read_json(&path)?;
    let root = object_mut(&mut doc, &path)?;
    let servers = child_object_mut(root, "mcpServers", &path)?;
    for server in &profile.mcp {
        let entry = match (&server.command, &server.url) {
            (Some(command), None) => json!({
                "command": command,
                "args": server.args,
                "env": server.env,
            }),
            (None, Some(url)) => json!({ "serverUrl": url }),
            _ => return Err(ApplyError::InvalidMcp(server.name.clone())),
        };
        servers.insert(server.name.clone(), entry);
    }
    before_write(&path)?;
    write_json(&path, &doc)?;
    report.files.push(path);
    Ok(())
}

fn apply_skills(
    adapter: &Adapter,
    profile: &Profile,
    project_dir: &Path,
    skills_dir: &Path,
    report: &mut ApplyReport,
    before_write: &mut dyn FnMut(&Path) -> Result<(), ApplyError>,
) -> Result<(), ApplyError> {
    let Some(rel) = adapter.project_skills else {
        return Ok(());
    };
    if profile.skills.is_empty() {
        return Ok(());
    }
    let target_root = project_dir.join(rel);
    for skill in &profile.skills {
        let source = skills_dir.join(skill);
        if !source.is_dir() {
            report.warnings.push(format!(
                "skill `{skill}` not found in {}",
                skills_dir.display()
            ));
            continue;
        }
        fs::create_dir_all(&target_root).map_err(|err| ApplyError::Write {
            path: target_root.clone(),
            source: err,
        })?;
        let target = target_root.join(skill);
        if target.symlink_metadata().is_ok() {
            continue;
        }
        before_write(&target)?;
        if link_dir(&source, &target).is_err() {
            copy_dir(&source, &target)?;
        }
        report.files.push(target);
    }
    Ok(())
}

fn claude_mcp_entry(server: &McpServer) -> Result<Value, ApplyError> {
    match (&server.command, &server.url) {
        (Some(command), None) => Ok(json!({
            "type": "stdio",
            "command": command,
            "args": server.args,
            "env": server.env,
        })),
        (None, Some(url)) => Ok(json!({ "type": "http", "url": url })),
        _ => Err(ApplyError::InvalidMcp(server.name.clone())),
    }
}

fn provider_id(name: &str) -> String {
    let id: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect();
    if id.is_empty() { "cove".into() } else { id }
}

fn object_mut<'a>(
    value: &'a mut Value,
    path: &Path,
) -> Result<&'a mut Map<String, Value>, ApplyError> {
    value.as_object_mut().ok_or_else(|| ApplyError::Parse {
        path: path.to_path_buf(),
        message: "expected a JSON object".into(),
    })
}

fn child_object_mut<'a>(
    parent: &'a mut Map<String, Value>,
    key: &str,
    path: &Path,
) -> Result<&'a mut Map<String, Value>, ApplyError> {
    let child = parent
        .entry(key.to_string())
        .or_insert_with(|| Value::Object(Map::new()));
    child.as_object_mut().ok_or_else(|| ApplyError::Parse {
        path: path.to_path_buf(),
        message: format!("`{key}` is not an object"),
    })
}

fn child_toml_table<'a>(
    doc: &'a mut toml::Table,
    key: &str,
    path: &Path,
) -> Result<&'a mut toml::Table, ApplyError> {
    let value = doc
        .entry(key.to_string())
        .or_insert_with(|| toml::Value::Table(toml::Table::new()));
    value.as_table_mut().ok_or_else(|| ApplyError::Parse {
        path: path.to_path_buf(),
        message: format!("`{key}` is not a table"),
    })
}

fn read_json(path: &Path) -> Result<Value, ApplyError> {
    match fs::read_to_string(path) {
        Ok(text) if !text.trim().is_empty() => {
            serde_json::from_str(&text).map_err(|err| ApplyError::Parse {
                path: path.to_path_buf(),
                message: err.to_string(),
            })
        }
        Ok(_) => Ok(Value::Object(Map::new())),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(Value::Object(Map::new())),
        Err(source) => Err(ApplyError::Read {
            path: path.to_path_buf(),
            source,
        }),
    }
}

fn read_toml(path: &Path) -> Result<toml::Table, ApplyError> {
    match fs::read_to_string(path) {
        Ok(text) if !text.trim().is_empty() => {
            toml::from_str(&text).map_err(|err| ApplyError::Parse {
                path: path.to_path_buf(),
                message: err.to_string(),
            })
        }
        Ok(_) => Ok(toml::Table::new()),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(toml::Table::new()),
        Err(source) => Err(ApplyError::Read {
            path: path.to_path_buf(),
            source,
        }),
    }
}

fn write_json(path: &Path, value: &Value) -> Result<(), ApplyError> {
    let mut text = serde_json::to_string_pretty(value).map_err(|err| ApplyError::Parse {
        path: path.to_path_buf(),
        message: err.to_string(),
    })?;
    text.push('\n');
    write_text(path, &text)
}

fn write_text(path: &Path, text: &str) -> Result<(), ApplyError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|err| ApplyError::Write {
            path: parent.to_path_buf(),
            source: err,
        })?;
    }
    fs::write(path, text).map_err(|err| ApplyError::Write {
        path: path.to_path_buf(),
        source: err,
    })
}

#[cfg(windows)]
fn link_dir(source: &Path, target: &Path) -> io::Result<()> {
    std::os::windows::fs::symlink_dir(source, target)
}

#[cfg(unix)]
fn link_dir(source: &Path, target: &Path) -> io::Result<()> {
    std::os::unix::fs::symlink(source, target)
}

fn copy_dir(source: &Path, target: &Path) -> Result<(), ApplyError> {
    fs::create_dir_all(target).map_err(|err| ApplyError::Write {
        path: target.to_path_buf(),
        source: err,
    })?;
    let entries = fs::read_dir(source).map_err(|err| ApplyError::Read {
        path: source.to_path_buf(),
        source: err,
    })?;
    for entry in entries {
        let entry = entry.map_err(|err| ApplyError::Read {
            path: source.to_path_buf(),
            source: err,
        })?;
        let from = entry.path();
        let to = target.join(entry.file_name());
        if from.is_dir() {
            copy_dir(&from, &to)?;
        } else {
            fs::copy(&from, &to).map_err(|err| ApplyError::Write {
                path: to.clone(),
                source: err,
            })?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;
    use crate::adapter::find;
    use crate::model::Edition;

    fn temp_project(name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "cove-apply-{}-{}-{}",
            std::process::id(),
            nanos,
            name
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn sample_profile() -> Profile {
        let mut env = std::collections::BTreeMap::new();
        env.insert("TAPD_TOKEN".into(), "secret-value".into());
        Profile {
            name: "work".into(),
            provider: Some(crate::model::Provider {
                base_url: "https://api.example.com".into(),
                api_key_env: "ANTHROPIC_API_KEY".into(),
                model: Some("claude-sonnet-5-5".into()),
            }),
            skills: vec![],
            mcp: vec![McpServer {
                name: "tapd".into(),
                command: Some("uvx".into()),
                args: vec!["mcp-server-tapd".into()],
                env,
                url: None,
            }],
        }
    }

    #[test]
    fn claude_writes_project_mcp_and_settings() {
        let dir = temp_project("claude");
        let adapter = find(Product::ClaudeCode, Edition::Cli).unwrap();

        let report = apply(adapter, &sample_profile(), &dir, Path::new("unused")).unwrap();

        assert_eq!(report.warnings, Vec::<String>::new());
        let mcp: Value =
            serde_json::from_str(&fs::read_to_string(dir.join(".mcp.json")).unwrap()).unwrap();
        assert_eq!(mcp["mcpServers"]["tapd"]["command"], "uvx");
        assert_eq!(mcp["mcpServers"]["tapd"]["type"], "stdio");

        let settings: Value = serde_json::from_str(
            &fs::read_to_string(dir.join(".claude/settings.local.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(
            settings["env"]["ANTHROPIC_BASE_URL"],
            "https://api.example.com"
        );
        assert_eq!(settings["env"]["ANTHROPIC_MODEL"], "claude-sonnet-5-5");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn codex_writes_native_toml() {
        let dir = temp_project("codex");
        let adapter = find(Product::Codex, Edition::Cli).unwrap();

        apply(adapter, &sample_profile(), &dir, Path::new("unused")).unwrap();

        let doc: toml::Table =
            toml::from_str(&fs::read_to_string(dir.join(".codex/config.toml")).unwrap()).unwrap();
        assert_eq!(doc["model_provider"].as_str(), Some("work"));
        assert_eq!(doc["model"].as_str(), Some("claude-sonnet-5-5"));
        assert_eq!(
            doc["model_providers"]["work"]["base_url"].as_str(),
            Some("https://api.example.com")
        );
        assert_eq!(doc["mcp_servers"]["tapd"]["command"].as_str(), Some("uvx"));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn codex_writes_remote_mcp_url() {
        let dir = temp_project("codex-remote");
        let adapter = find(Product::Codex, Edition::Cli).unwrap();
        let mut profile = sample_profile();
        profile.provider = None;
        profile.mcp = vec![McpServer {
            name: "context7".into(),
            command: None,
            args: vec![],
            env: Default::default(),
            url: Some("https://mcp.context7.com/mcp".into()),
        }];

        let report = apply(adapter, &profile, &dir, Path::new("unused")).unwrap();

        assert_eq!(report.warnings, Vec::<String>::new());
        let doc: toml::Table =
            toml::from_str(&fs::read_to_string(dir.join(".codex/config.toml")).unwrap()).unwrap();
        assert_eq!(
            doc["mcp_servers"]["context7"]["url"].as_str(),
            Some("https://mcp.context7.com/mcp")
        );
        assert!(doc["mcp_servers"]["context7"].get("command").is_none());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn skills_materialize_for_codex_qoder_and_antigravity() {
        let skills_dir = temp_project("skills-new-source");
        fs::create_dir_all(skills_dir.join("code-review")).unwrap();
        fs::write(skills_dir.join("code-review/SKILL.md"), "# review").unwrap();
        for (product, expected) in [
            (Product::Codex, ".agents/skills/code-review/SKILL.md"),
            (Product::Qoder, ".qoder/skills/code-review/SKILL.md"),
            (Product::Antigravity, ".agents/skills/code-review/SKILL.md"),
        ] {
            let dir = temp_project(&format!("skills-{}", product.id()));
            let adapter = find(product, Edition::Cli).unwrap();
            let profile = Profile {
                name: "skills-only".into(),
                provider: None,
                skills: vec!["code-review".into()],
                mcp: vec![],
            };

            let report = apply(adapter, &profile, &dir, &skills_dir).unwrap();

            assert_eq!(report.warnings, Vec::<String>::new());
            assert!(
                dir.join(expected).exists(),
                "{product:?} missing {expected}"
            );
            fs::remove_dir_all(dir).unwrap();
        }
        fs::remove_dir_all(skills_dir).unwrap();
    }

    #[test]
    fn opencode_nests_mcp_under_servers() {
        let dir = temp_project("opencode");
        let adapter = find(Product::OpenCode, Edition::Cli).unwrap();

        let report = apply(adapter, &sample_profile(), &dir, Path::new("unused")).unwrap();

        assert_eq!(report.warnings.len(), 1);
        let doc: Value =
            serde_json::from_str(&fs::read_to_string(dir.join("opencode.json")).unwrap()).unwrap();
        assert_eq!(doc["mcp"]["servers"]["tapd"]["type"], "local");
        assert_eq!(doc["mcp"]["servers"]["tapd"]["command"][0], "uvx");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn qoder_and_antigravity_write_mcp_servers() {
        let dir = temp_project("qoder-antigravity");
        let qoder = find(Product::Qoder, Edition::Cli).unwrap();
        let antigravity = find(Product::Antigravity, Edition::Cli).unwrap();

        apply(qoder, &sample_profile(), &dir, Path::new("unused")).unwrap();
        apply(antigravity, &sample_profile(), &dir, Path::new("unused")).unwrap();

        let q: Value = serde_json::from_str(
            &fs::read_to_string(dir.join(".qoder/settings.local.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(q["mcpServers"]["tapd"]["command"], "uvx");

        let a: Value =
            serde_json::from_str(&fs::read_to_string(dir.join(".agents/mcp_config.json")).unwrap())
                .unwrap();
        assert_eq!(a["mcpServers"]["tapd"]["command"], "uvx");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn skills_are_materialized_into_project() {
        let dir = temp_project("skills");
        let skills_dir = temp_project("skills-source");
        fs::create_dir_all(skills_dir.join("code-review")).unwrap();
        fs::write(skills_dir.join("code-review/SKILL.md"), "# review").unwrap();
        let adapter = find(Product::ClaudeCode, Edition::Cli).unwrap();
        let mut profile = sample_profile();
        profile.provider = None;
        profile.mcp.clear();
        profile.skills = vec!["code-review".into()];

        let report = apply(adapter, &profile, &dir, &skills_dir).unwrap();

        assert_eq!(report.warnings, Vec::<String>::new());
        assert!(dir.join(".claude/skills/code-review/SKILL.md").exists());
        fs::remove_dir_all(dir).unwrap();
        fs::remove_dir_all(skills_dir).unwrap();
    }
}

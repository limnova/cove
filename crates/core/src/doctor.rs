//! Read-only health checks for a config and the local environment.
//!
//! `diagnose` is pure (config + skills directory in, issues out) so it can be
//! unit tested. `missing_commands` and `command_available` are the only parts
//! that look at the machine, and they take or read PATH without running shells.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::env;
use std::fs;
use std::path::Path;

use crate::adapter::ADAPTERS;
use crate::config;
use crate::model::{Config, Edition};
use crate::ops;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

impl Severity {
    pub fn id(self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Issue {
    pub severity: Severity,
    pub message: String,
}

impl Issue {
    fn error(message: impl Into<String>) -> Issue {
        Issue {
            severity: Severity::Error,
            message: message.into(),
        }
    }

    fn warning(message: impl Into<String>) -> Issue {
        Issue {
            severity: Severity::Warning,
            message: message.into(),
        }
    }
}

/// Check a loaded config against the skills library on disk.
pub fn diagnose(config: &Config, skills_dir: &Path) -> Vec<Issue> {
    let mut issues = Vec::new();

    if config.version == 0 {
        issues.push(Issue::warning(format!(
            "config has no version; it will be upgraded to version {} on next save",
            config::CURRENT_VERSION
        )));
    } else if config.version > config::CURRENT_VERSION {
        issues.push(Issue::warning(format!(
            "config version {} is newer than supported version {}; upgrade Cove",
            config.version,
            config::CURRENT_VERSION
        )));
    }

    let mut seen: HashMap<&str, usize> = HashMap::new();
    for profile in &config.profiles {
        *seen.entry(profile.name.as_str()).or_default() += 1;
    }
    let mut duplicates: Vec<&str> = seen
        .iter()
        .filter(|(_, count)| **count > 1)
        .map(|(name, _)| *name)
        .collect();
    duplicates.sort_unstable();
    for name in duplicates {
        issues.push(Issue::error(format!("duplicate profile name `{name}`")));
    }

    for profile in &config.profiles {
        if let Err(err) = ops::validate_profile(profile) {
            issues.push(Issue::error(format!(
                "profile `{}` is invalid: {err}",
                profile.name
            )));
        }
        for skill in &profile.skills {
            if !skills_dir.join(skill).is_dir() {
                issues.push(Issue::warning(format!(
                    "profile `{}` references skill `{skill}`, which is not in {}",
                    profile.name,
                    skills_dir.display()
                )));
            }
        }
    }

    let profile_names: HashSet<&str> = config.profiles.iter().map(|p| p.name.as_str()).collect();
    let binding_paths: HashSet<String> = config
        .bindings
        .iter()
        .map(|b| b.path.to_string_lossy().to_lowercase())
        .collect();

    for binding in &config.bindings {
        let dir = binding.path.display();
        if !profile_names.contains(binding.profile.as_str()) {
            issues.push(Issue::error(format!(
                "binding `{dir}` points to missing profile `{}`",
                binding.profile
            )));
        }
        if !binding.path.is_dir() {
            issues.push(Issue::warning(format!(
                "bound directory `{dir}` does not exist"
            )));
        }
    }
    if binding_paths.len() != config.bindings.len() {
        issues.push(Issue::warning(
            "duplicate bindings detected for the same directory",
        ));
    }

    issues
}

/// Environment variables referenced by profiles (provider keys and MCP `env`
/// values written as `${VAR}`) that are not set. Only variable names are
/// reported, never values.
pub fn missing_env_vars(config: &Config, available: impl Fn(&str) -> bool) -> Vec<Issue> {
    let mut references: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for profile in &config.profiles {
        if let Some(provider) = &profile.provider {
            let var = provider.api_key_env.trim();
            if !var.is_empty() {
                references
                    .entry(var.to_string())
                    .or_default()
                    .insert(format!("profile `{}` provider", profile.name));
            }
        }
        for server in &profile.mcp {
            for value in server.env.values() {
                if let Some(var) = env_reference(value) {
                    references
                        .entry(var.to_string())
                        .or_default()
                        .insert(format!("profile `{}` MCP `{}`", profile.name, server.name));
                }
            }
        }
    }
    references
        .into_iter()
        .filter(|(var, _)| !available(var))
        .map(|(var, owners)| {
            let owners: Vec<String> = owners.into_iter().collect();
            Issue::warning(format!(
                "environment variable `{var}` is not set (referenced by {})",
                owners.join(", ")
            ))
        })
        .collect()
}

/// Extract `VAR` from a whole-value `${VAR}` placeholder.
fn env_reference(value: &str) -> Option<&str> {
    let inner = value.trim().strip_prefix("${")?.strip_suffix('}')?;
    let valid = !inner.is_empty() && inner.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    valid.then_some(inner)
}

/// Whether `name` is set to a non-empty value in the current process environment.
pub fn env_var_available(name: &str) -> bool {
    env::var_os(name).is_some_and(|value| !value.is_empty())
}

/// Project-level native config files of bound directories that exist but
/// cannot be parsed. Applying to a broken file would fail, so surface it early.
pub fn native_config_issues(config: &Config) -> Vec<Issue> {
    let mut issues = Vec::new();
    let mut seen: HashSet<(&Path, &str)> = HashSet::new();
    for binding in &config.bindings {
        if !binding.path.is_dir() {
            continue;
        }
        for adapter in ADAPTERS {
            let files = [adapter.project_mcp, adapter.project_settings]
                .into_iter()
                .flatten();
            for rel in files {
                if !seen.insert((binding.path.as_path(), rel)) {
                    continue;
                }
                let path = binding.path.join(rel);
                if let Err(message) = parse_native_file(&path) {
                    issues.push(Issue::error(format!(
                        "native config {} is invalid: {message}",
                        path.display()
                    )));
                }
            }
        }
    }
    issues
}

fn parse_native_file(path: &Path) -> Result<(), String> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(err) => return Err(err.to_string()),
    };
    if text.trim().is_empty() {
        return Ok(());
    }
    match path.extension().and_then(|ext| ext.to_str()) {
        Some("json") => serde_json::from_str::<serde_json::Value>(&text)
            .map(|_| ())
            .map_err(|err| err.to_string()),
        Some("toml") => toml::from_str::<toml::Table>(&text)
            .map(|_| ())
            .map_err(|err| err.to_string()),
        _ => Ok(()),
    }
}

/// Run every health check: config, native files, environment, and PATH.
pub fn run(config: &Config, skills_dir: &Path) -> Vec<Issue> {
    let mut issues = diagnose(config, skills_dir);
    issues.extend(native_config_issues(config));
    issues.extend(missing_env_vars(config, env_var_available));
    issues.extend(missing_commands(command_available));
    issues
}

/// CLI commands referenced by Cove adapters that are not on PATH.
pub fn missing_commands(available: impl Fn(&str) -> bool) -> Vec<Issue> {
    let mut seen = HashSet::new();
    let mut issues = Vec::new();
    for adapter in ADAPTERS.iter().filter(|a| a.edition == Edition::Cli) {
        let Some(launch) = adapter.launch else {
            continue;
        };
        if seen.insert(launch.program) && !available(launch.program) {
            issues.push(Issue::warning(format!(
                "command `{}` was not found on PATH; `cove run {}` cannot launch it",
                launch.program,
                adapter.product.id()
            )));
        }
    }
    issues
}

/// Whether `program` exists as an executable in one of the PATH directories.
pub fn command_available(program: &str) -> bool {
    let Some(paths) = env::var_os("PATH") else {
        return false;
    };
    let extensions: Vec<String> = env::var("PATHEXT")
        .unwrap_or_else(|_| ".EXE;.CMD;.BAT;.COM".into())
        .split(';')
        .map(|ext| ext.to_ascii_lowercase())
        .filter(|ext| !ext.is_empty())
        .collect();

    for dir in env::split_paths(&paths) {
        if dir.join(program).is_file() {
            return true;
        }
        for ext in &extensions {
            let candidate = dir.join(format!("{program}{ext}"));
            if candidate.is_file() {
                return true;
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::model::{Binding, Profile};

    fn profile(name: &str, skills: &[&str]) -> Profile {
        Profile {
            name: name.into(),
            provider: None,
            skills: skills.iter().map(|s| s.to_string()).collect(),
            mcp: vec![],
        }
    }

    #[test]
    fn flags_orphan_binding_and_missing_skill() {
        let config = Config {
            version: config::CURRENT_VERSION,
            profiles: vec![profile("work", &["ghost-skill"])],
            bindings: vec![Binding {
                path: PathBuf::from("z:/cove-does-not-exist"),
                profile: "missing".into(),
            }],
        };

        let issues = diagnose(&config, Path::new("z:/cove-no-skills"));

        let messages: Vec<&str> = issues.iter().map(|i| i.message.as_str()).collect();
        assert!(messages.iter().any(|m| m.contains("ghost-skill")));
        assert!(
            messages
                .iter()
                .any(|m| m.contains("missing profile `missing`"))
        );
        assert!(messages.iter().any(|m| m.contains("does not exist")));
    }

    #[test]
    fn clean_config_has_no_issues() {
        let config = Config {
            version: config::CURRENT_VERSION,
            profiles: vec![profile("work", &[])],
            bindings: vec![],
        };
        assert!(diagnose(&config, Path::new("z:/cove-no-skills")).is_empty());
    }

    #[test]
    fn version_checks_flag_legacy_and_newer_configs() {
        let mut legacy = Config {
            version: 0,
            profiles: vec![profile("work", &[])],
            bindings: vec![],
        };
        let issues = diagnose(&legacy, Path::new("z:/cove-no-skills"));
        assert!(issues.iter().any(|i| i.message.contains("no version")));

        legacy.version = config::CURRENT_VERSION + 1;
        let issues = diagnose(&legacy, Path::new("z:/cove-no-skills"));
        assert!(
            issues
                .iter()
                .any(|i| i.message.contains("newer than supported"))
        );
    }

    #[test]
    fn missing_env_vars_reports_names_not_values() {
        let mut work = profile("work", &[]);
        work.provider = Some(crate::model::Provider {
            base_url: "https://api.example.com".into(),
            api_key_env: "COVE_TEST_MISSING_KEY".into(),
            model: None,
        });
        work.mcp = vec![crate::model::McpServer {
            name: "tapd".into(),
            command: Some("uvx".into()),
            args: vec![],
            env: BTreeMap::from([
                ("TAPD_TOKEN".into(), "${COVE_TEST_SET_KEY}".into()),
                ("OTHER".into(), "${COVE_TEST_MISSING_TOKEN}".into()),
            ]),
            url: None,
        }];
        let config = Config {
            version: config::CURRENT_VERSION,
            profiles: vec![work],
            bindings: vec![],
        };

        let issues = missing_env_vars(&config, |name| name == "COVE_TEST_SET_KEY");

        let messages: Vec<&str> = issues.iter().map(|i| i.message.as_str()).collect();
        assert!(messages.iter().any(|m| m.contains("COVE_TEST_MISSING_KEY")));
        assert!(
            messages
                .iter()
                .any(|m| m.contains("COVE_TEST_MISSING_TOKEN"))
        );
        assert!(!messages.iter().any(|m| m.contains("COVE_TEST_SET_KEY")));
        assert!(messages.iter().all(|m| !m.contains("secret")));
    }

    #[test]
    fn native_config_issues_flag_unparseable_project_files() {
        let dir = std::env::temp_dir().join(format!(
            "cove-doctor-native-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("opencode.json"), "{ not json").unwrap();
        std::fs::create_dir_all(dir.join(".codex")).unwrap();
        std::fs::write(dir.join(".codex/config.toml"), "model_provider = ").unwrap();
        let config = Config {
            version: config::CURRENT_VERSION,
            profiles: vec![],
            bindings: vec![Binding {
                path: dir.clone(),
                profile: "work".into(),
            }],
        };

        let issues = native_config_issues(&config);

        let messages: Vec<&str> = issues.iter().map(|i| i.message.as_str()).collect();
        assert!(messages.iter().any(|m| m.contains("opencode.json")));
        assert!(messages.iter().any(|m| m.contains("config.toml")));
        assert!(issues.iter().all(|i| i.severity == Severity::Error));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn missing_commands_skips_available_programs() {
        let issues = missing_commands(|program| {
            program == "claude" || program == "codex" || program == "opencode" || program == "qoder"
        });
        assert!(issues.iter().any(|i| i.message.contains("agy")));
        assert!(!issues.iter().any(|i| i.message.contains("`claude`")));
    }
}

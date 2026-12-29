//! Read-only health checks for a config and the local environment.
//!
//! `diagnose` is pure (config + skills directory in, issues out) so it can be
//! unit tested. `missing_commands` and `command_available` are the only parts
//! that look at the machine, and they take or read PATH without running shells.

use std::collections::{HashMap, HashSet};
use std::env;
use std::path::Path;

use crate::adapter::ADAPTERS;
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
            profiles: vec![profile("work", &[])],
            bindings: vec![],
        };
        assert!(diagnose(&config, Path::new("z:/cove-no-skills")).is_empty());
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

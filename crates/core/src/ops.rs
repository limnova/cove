//! Config mutations shared by the CLI and the GUI.
//!
//! Every function edits the in-memory [`Config`]; callers persist it with
//! [`crate::config::save`]. That keeps the business rules in one place and
//! leaves IO policy (atomic writes, backups) to `config`.

use std::env;
use std::io;
use std::path::{Component, Path, PathBuf};

use crate::model::{Binding, Config, Profile};

#[derive(Debug, thiserror::Error)]
pub enum OpsError {
    #[error("profile name cannot be empty")]
    EmptyName,
    #[error("profile `{0}` already exists")]
    DuplicateProfile(String),
    #[error("profile `{0}` not found")]
    ProfileNotFound(String),
    #[error("profile `{0}` is still bound to a directory")]
    ProfileInUse(String),
    #[error("invalid profile: {0}")]
    InvalidProfile(String),
    #[error("directory {0} is not bound")]
    NotBound(String),
    #[error("cannot resolve directory {path}: {source}")]
    Path {
        path: String,
        #[source]
        source: io::Error,
    },
}

/// Turn `path` into an absolute, lexically cleaned directory path. `..`
/// components are kept as-is; this is a comparison key, not a filesystem call.
pub fn absolute_dir(path: &Path) -> Result<PathBuf, OpsError> {
    let joined = if path.is_absolute() {
        path.to_path_buf()
    } else {
        env::current_dir()
            .map_err(|source| OpsError::Path {
                path: path.display().to_string(),
                source,
            })?
            .join(path)
    };

    let mut out = PathBuf::new();
    for component in joined.components() {
        if !matches!(component, Component::CurDir) {
            out.push(component.as_os_str());
        }
    }
    Ok(out)
}

/// Add a new profile. Names are trimmed and must be unique.
pub fn add_profile(config: &mut Config, profile: Profile) -> Result<(), OpsError> {
    let profile = normalized(profile);
    validate_profile(&profile)?;
    if config.profiles.iter().any(|p| p.name == profile.name) {
        return Err(OpsError::DuplicateProfile(profile.name));
    }
    config.profiles.push(profile);
    Ok(())
}

/// Replace the profile named `original_name`. Renaming a profile keeps its
/// directory bindings pointing at it.
pub fn update_profile(
    config: &mut Config,
    original_name: &str,
    profile: Profile,
) -> Result<(), OpsError> {
    let profile = normalized(profile);
    validate_profile(&profile)?;
    let Some(index) = config.profiles.iter().position(|p| p.name == original_name) else {
        return Err(OpsError::ProfileNotFound(original_name.to_string()));
    };
    if profile.name != original_name && config.profiles.iter().any(|p| p.name == profile.name) {
        return Err(OpsError::DuplicateProfile(profile.name));
    }
    if profile.name != original_name {
        for binding in &mut config.bindings {
            if binding.profile == original_name {
                binding.profile = profile.name.clone();
            }
        }
    }
    config.profiles[index] = profile;
    Ok(())
}

/// Remove a profile. Profiles still bound to directories must be unbound first.
pub fn remove_profile(config: &mut Config, name: &str) -> Result<(), OpsError> {
    if config.bindings.iter().any(|b| b.profile == name) {
        return Err(OpsError::ProfileInUse(name.to_string()));
    }
    let before = config.profiles.len();
    config.profiles.retain(|p| p.name != name);
    if config.profiles.len() == before {
        return Err(OpsError::ProfileNotFound(name.to_string()));
    }
    Ok(())
}

/// Bind `dir` to `profile`, replacing any previous binding for that directory.
pub fn bind(config: &mut Config, dir: &Path, profile: &str) -> Result<(), OpsError> {
    if !config.profiles.iter().any(|p| p.name == profile) {
        return Err(OpsError::ProfileNotFound(profile.to_string()));
    }
    let dir = absolute_dir(dir)?;
    config.bindings.retain(|b| b.path != dir);
    config.bindings.push(Binding {
        path: dir,
        profile: profile.to_string(),
    });
    Ok(())
}

/// Remove the binding for `dir`.
pub fn unbind(config: &mut Config, dir: &Path) -> Result<(), OpsError> {
    let dir = absolute_dir(dir)?;
    let before = config.bindings.len();
    config.bindings.retain(|b| b.path != dir);
    if config.bindings.len() == before {
        return Err(OpsError::NotBound(dir.display().to_string()));
    }
    Ok(())
}

fn normalized(mut profile: Profile) -> Profile {
    profile.name = profile.name.trim().to_string();
    profile.skills = profile
        .skills
        .into_iter()
        .map(|skill| skill.trim().to_string())
        .filter(|skill| !skill.is_empty())
        .collect();
    if let Some(provider) = &mut profile.provider {
        provider.base_url = provider.base_url.trim().to_string();
        provider.api_key_env = provider.api_key_env.trim().to_string();
        provider.model = provider
            .model
            .take()
            .map(|model| model.trim().to_string())
            .filter(|model| !model.is_empty());
    }
    for server in &mut profile.mcp {
        server.name = server.name.trim().to_string();
        server.command = server
            .command
            .take()
            .map(|command| command.trim().to_string())
            .filter(|command| !command.is_empty());
        server.url = server
            .url
            .take()
            .map(|url| url.trim().to_string())
            .filter(|url| !url.is_empty());
    }
    profile
}

/// Validate a profile without mutating it. Used before saving and by `doctor`
/// when config.toml was edited by hand.
pub fn validate_profile(profile: &Profile) -> Result<(), OpsError> {
    if profile.name.trim().is_empty() {
        return Err(OpsError::EmptyName);
    }
    if let Some(provider) = &profile.provider {
        if provider.base_url.trim().is_empty() {
            return Err(OpsError::InvalidProfile(
                "provider base_url cannot be empty".into(),
            ));
        }
        if provider.api_key_env.trim().is_empty() {
            return Err(OpsError::InvalidProfile(
                "provider api_key_env cannot be empty".into(),
            ));
        }
    }
    for server in &profile.mcp {
        let name = server.name.trim();
        if name.is_empty() {
            return Err(OpsError::InvalidProfile(
                "MCP server name cannot be empty".into(),
            ));
        }
        let valid_command = matches!(&server.command, Some(command) if !command.trim().is_empty());
        let valid_url = matches!(&server.url, Some(url) if !url.trim().is_empty());
        if valid_command == valid_url {
            return Err(OpsError::InvalidProfile(format!(
                "MCP server `{name}` must set exactly one of command or url"
            )));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;
    use crate::model::{McpServer, Provider};

    fn temp_dir(name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!(
            "cove-ops-{}-{}-{}",
            std::process::id(),
            nanos,
            name
        ))
    }

    fn profile(name: &str) -> Profile {
        Profile {
            name: name.into(),
            provider: None,
            skills: vec![],
            mcp: vec![],
        }
    }

    #[test]
    fn add_rejects_duplicates_and_trims_names() {
        let mut config = Config::default();
        add_profile(&mut config, profile("  work  ")).unwrap();
        assert_eq!(config.profiles[0].name, "work");

        assert!(matches!(
            add_profile(&mut config, profile("work")),
            Err(OpsError::DuplicateProfile(_))
        ));
        assert!(matches!(
            add_profile(&mut config, profile("   ")),
            Err(OpsError::EmptyName)
        ));
    }

    #[test]
    fn validation_requires_one_mcp_transport() {
        let mut config = Config::default();
        let mut bad = profile("work");
        bad.mcp.push(McpServer {
            name: "broken".into(),
            command: Some("uvx".into()),
            args: vec![],
            env: Default::default(),
            url: Some("https://example.com".into()),
        });
        assert!(matches!(
            add_profile(&mut config, bad),
            Err(OpsError::InvalidProfile(_))
        ));
    }

    #[test]
    fn rename_keeps_bindings_pointing_at_profile() {
        let mut config = Config::default();
        add_profile(&mut config, profile("work")).unwrap();
        bind(&mut config, &temp_dir("proj"), "work").unwrap();

        update_profile(&mut config, "work", profile("client")).unwrap();

        assert_eq!(config.profiles[0].name, "client");
        assert_eq!(config.bindings[0].profile, "client");
    }

    #[test]
    fn remove_refuses_bound_profile() {
        let mut config = Config::default();
        let dir = temp_dir("proj");
        add_profile(&mut config, profile("work")).unwrap();
        bind(&mut config, &dir, "work").unwrap();

        assert!(matches!(
            remove_profile(&mut config, "work"),
            Err(OpsError::ProfileInUse(_))
        ));

        unbind(&mut config, &dir).unwrap();
        remove_profile(&mut config, "work").unwrap();
        assert!(config.profiles.is_empty());
    }

    #[test]
    fn binding_requires_existing_profile_and_rebinds() {
        let mut config = Config::default();
        add_profile(&mut config, profile("work")).unwrap();
        add_profile(&mut config, profile("personal")).unwrap();

        let dir = temp_dir("proj");
        assert!(matches!(
            bind(&mut config, &dir, "ghost"),
            Err(OpsError::ProfileNotFound(_))
        ));

        bind(&mut config, &dir, "work").unwrap();
        bind(&mut config, &dir, "personal").unwrap();
        assert_eq!(config.bindings.len(), 1);
        assert_eq!(config.bindings[0].profile, "personal");
    }

    #[test]
    fn provider_requires_endpoint_and_key_reference() {
        let mut config = Config::default();
        let mut bad = profile("work");
        bad.provider = Some(Provider {
            base_url: "https://api.example.com".into(),
            api_key_env: "  ".into(),
            model: None,
        });
        assert!(matches!(
            add_profile(&mut config, bad),
            Err(OpsError::InvalidProfile(_))
        ));
    }
}

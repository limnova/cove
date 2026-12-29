//! Locating, loading and saving `config.toml`.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::model::Config;

/// Schema version written by this build of Cove.
pub const CURRENT_VERSION: u32 = 1;

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("cannot determine the platform config directory")]
    NoConfigDir,
    #[error("failed to read {path}: {source}")]
    Read { path: PathBuf, source: io::Error },
    #[error("failed to parse {path}: {source}")]
    Parse {
        path: PathBuf,
        source: Box<toml::de::Error>,
    },
    #[error("failed to serialize config: {source}")]
    Serialize { source: toml::ser::Error },
    #[error("failed to write {path}: {source}")]
    Write { path: PathBuf, source: io::Error },
}

/// Default config location: `<platform config dir>/cove/config.toml`
/// (on Windows: `%APPDATA%\cove\config.toml`).
pub fn default_path() -> Result<PathBuf, ConfigError> {
    let dir = dirs::config_dir().ok_or(ConfigError::NoConfigDir)?;
    Ok(dir.join("cove").join("config.toml"))
}

/// Load the config at `path`. A missing file means an empty config.
pub fn load(path: &Path) -> Result<Config, ConfigError> {
    match fs::read_to_string(path) {
        Ok(text) => toml::from_str(&text).map_err(|source| ConfigError::Parse {
            path: path.to_path_buf(),
            source: Box::new(source),
        }),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(Config::default()),
        Err(source) => Err(ConfigError::Read {
            path: path.to_path_buf(),
            source,
        }),
    }
}

/// Save the config atomically. An existing file is copied to
/// `config.toml.bak` before being replaced.
pub fn save(path: &Path, config: &Config) -> Result<(), ConfigError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| ConfigError::Write {
            path: parent.to_path_buf(),
            source,
        })?;
    }

    let mut stamped = config.clone();
    stamped.version = CURRENT_VERSION;
    let text =
        toml::to_string_pretty(&stamped).map_err(|source| ConfigError::Serialize { source })?;

    let tmp = path.with_extension("toml.tmp");
    fs::write(&tmp, text).map_err(|source| ConfigError::Write {
        path: tmp.clone(),
        source,
    })?;

    if path.exists() {
        let backup = path.with_extension("toml.bak");
        fs::copy(path, &backup).map_err(|source| ConfigError::Write {
            path: backup,
            source,
        })?;
    }

    fs::rename(&tmp, path).map_err(|source| ConfigError::Write {
        path: path.to_path_buf(),
        source,
    })
}

#[cfg(test)]
mod tests {
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;
    use crate::model::{Binding, Profile, Provider};

    fn temp_config_path(name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir()
            .join(format!(
                "cove-test-{}-{}-{}",
                std::process::id(),
                nanos,
                name
            ))
            .join("config.toml")
    }

    fn sample_config() -> Config {
        Config {
            version: CURRENT_VERSION,
            profiles: vec![Profile {
                name: "work".into(),
                provider: Some(Provider {
                    base_url: "https://api.example.com".into(),
                    api_key_env: "ANTHROPIC_API_KEY".into(),
                    model: None,
                }),
                skills: vec!["code-review".into()],
                mcp: vec![],
            }],
            bindings: vec![Binding {
                path: PathBuf::from("d:/work"),
                profile: "work".into(),
            }],
        }
    }

    #[test]
    fn missing_file_loads_default() {
        let path = temp_config_path("missing");
        assert_eq!(load(&path).unwrap(), Config::default());
    }

    #[test]
    fn save_then_load_roundtrips() {
        let path = temp_config_path("roundtrip");
        let config = sample_config();

        save(&path, &config).unwrap();

        assert_eq!(load(&path).unwrap(), config);
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn save_stamps_current_version() {
        let path = temp_config_path("version");

        save(&path, &Config::default()).unwrap();

        assert_eq!(load(&path).unwrap().version, CURRENT_VERSION);
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn second_save_keeps_backup() {
        let path = temp_config_path("backup");

        save(&path, &Config::default()).unwrap();
        save(&path, &sample_config()).unwrap();

        let backup = path.with_extension("toml.bak");
        assert!(backup.exists());
        let stamped_default = Config {
            version: CURRENT_VERSION,
            ..Config::default()
        };
        assert_eq!(load(&backup).unwrap(), stamped_default);
        assert_eq!(load(&path).unwrap(), sample_config());
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }
}

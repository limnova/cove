//! Resolves which profile applies to a directory.

use std::path::Path;

use crate::model::{Config, Profile};

/// Return the profile bound to `dir`: the deepest binding whose path is `dir`
/// or one of its ancestors. Bindings that point to a missing profile are skipped.
pub fn resolve<'a>(config: &'a Config, dir: &Path) -> Option<&'a Profile> {
    let mut cursor = Some(dir);
    while let Some(current) = cursor {
        if let Some(binding) = config.bindings.iter().find(|b| b.path == current)
            && let Some(profile) = config.profiles.iter().find(|p| p.name == binding.profile)
        {
            return Some(profile);
        }
        cursor = current.parent();
    }
    None
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::model::Binding;

    fn config() -> Config {
        let profile = |name: &str| Profile {
            name: name.into(),
            provider: None,
            skills: vec![],
            mcp: vec![],
        };
        Config {
            version: 1,
            profiles: vec![profile("root"), profile("work"), profile("nested")],
            bindings: vec![
                Binding {
                    path: PathBuf::from("d:/work"),
                    profile: "root".into(),
                },
                Binding {
                    path: PathBuf::from("d:/work/proj"),
                    profile: "work".into(),
                },
                Binding {
                    path: PathBuf::from("d:/work/proj/sub"),
                    profile: "nested".into(),
                },
            ],
        }
    }

    #[test]
    fn deepest_binding_wins() {
        let cfg = config();
        let profile = resolve(&cfg, Path::new("d:/work/proj/sub/deep")).unwrap();
        assert_eq!(profile.name, "nested");
    }

    #[test]
    fn falls_back_to_ancestor() {
        let cfg = config();
        let profile = resolve(&cfg, Path::new("d:/work/other")).unwrap();
        assert_eq!(profile.name, "root");
    }

    #[test]
    fn no_binding_returns_none() {
        let cfg = config();
        assert!(resolve(&cfg, Path::new("d:/personal")).is_none());
    }

    #[test]
    fn binding_to_missing_profile_is_skipped() {
        let mut cfg = config();
        cfg.bindings.push(Binding {
            path: PathBuf::from("d:/work/proj/gap"),
            profile: "ghost".into(),
        });
        let profile = resolve(&cfg, Path::new("d:/work/proj/gap/src")).unwrap();
        assert_eq!(profile.name, "work");
    }
}

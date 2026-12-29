//! Applies a profile to a project directory with per-apply snapshots, and
//! rolls the last apply back.
//!
//! Snapshots live under `<backups_dir>/<project key>/<id>/` with a
//! `manifest.json` and copies of any pre-existing files under `files/`.
//! A snapshot is consumed by a successful rollback.

use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::adapter::{self, Adapter, ApplyError, ApplyReport};
use crate::model::Profile;

/// Number of snapshots kept per project directory.
pub const MAX_SNAPSHOTS: usize = 10;

#[derive(Debug, thiserror::Error)]
pub enum ProjectError {
    #[error(transparent)]
    Apply(#[from] ApplyError),
    #[error("failed to {action} {path}: {source}")]
    Io {
        action: &'static str,
        path: PathBuf,
        source: io::Error,
    },
    #[error("failed to parse {path}: {message}")]
    Parse { path: PathBuf, message: String },
    #[error("invalid snapshot entry `{0}`")]
    InvalidSnapshot(String),
    #[error("no apply snapshot found for {0}")]
    NoSnapshot(PathBuf),
}

impl ProjectError {
    fn io(action: &'static str, path: impl Into<PathBuf>, source: io::Error) -> ProjectError {
        ProjectError::Io {
            action,
            path: path.into(),
            source,
        }
    }
}

/// Result of applying a profile: the adapter report plus the snapshot that
/// restores the files to their pre-apply state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApplyOutcome {
    pub report: ApplyReport,
    pub snapshot: Option<SnapshotInfo>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SnapshotInfo {
    pub id: String,
    pub created_at_ms: u64,
    pub product: String,
    pub edition: String,
    pub profile: String,
    /// Project-relative paths (forward slashes) touched by the apply.
    pub files: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RollbackOutcome {
    pub snapshot: SnapshotInfo,
    pub restored: Vec<PathBuf>,
    pub removed: Vec<PathBuf>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Manifest {
    version: u32,
    id: String,
    created_at_ms: u64,
    project_dir: String,
    product: String,
    edition: String,
    profile: String,
    entries: Vec<ManifestEntry>,
}

#[derive(Debug, Serialize, Deserialize)]
struct ManifestEntry {
    path: String,
    state: EntryState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum EntryState {
    File,
    Missing,
    Untouched,
}

impl Manifest {
    fn info(&self) -> SnapshotInfo {
        SnapshotInfo {
            id: self.id.clone(),
            created_at_ms: self.created_at_ms,
            product: self.product.clone(),
            edition: self.edition.clone(),
            profile: self.profile.clone(),
            files: self
                .entries
                .iter()
                .filter(|entry| entry.state != EntryState::Untouched)
                .map(|entry| entry.path.clone())
                .collect(),
        }
    }
}

/// Apply `profile` to `project_dir`, saving a snapshot first so the apply can
/// be rolled back. If no file is touched, no snapshot is created.
pub fn apply_to_project(
    adapter: &Adapter,
    profile: &Profile,
    project_dir: &Path,
    skills_dir: &Path,
    backups_dir: &Path,
) -> Result<ApplyOutcome, ProjectError> {
    let mut recorder = Recorder::new(backups_dir, project_dir, adapter, profile);
    let applied = adapter::apply_observed(adapter, profile, project_dir, skills_dir, &mut |path| {
        recorder.record(path)
    });
    let snapshot = recorder.manifest().map(Manifest::info);
    let report = applied?;
    if snapshot.is_some() {
        prune(&project_root(backups_dir, project_dir), MAX_SNAPSHOTS)?;
    }
    Ok(ApplyOutcome { report, snapshot })
}

/// List snapshots for `project_dir`, oldest first.
pub fn list_snapshots(
    backups_dir: &Path,
    project_dir: &Path,
) -> Result<Vec<SnapshotInfo>, ProjectError> {
    let root = project_root(backups_dir, project_dir);
    let mut manifests = load_manifests(&root)?;
    manifests.sort_by_key(|manifest| snapshot_order(&manifest.id));
    Ok(manifests.iter().map(Manifest::info).collect())
}

/// Restore the files touched by the most recent snapshot and consume it.
pub fn rollback_last(
    backups_dir: &Path,
    project_dir: &Path,
) -> Result<RollbackOutcome, ProjectError> {
    let root = project_root(backups_dir, project_dir);
    let mut manifests = load_manifests(&root)?;
    manifests.sort_by_key(|manifest| snapshot_order(&manifest.id));
    let manifest = manifests
        .pop()
        .ok_or_else(|| ProjectError::NoSnapshot(project_dir.to_path_buf()))?;

    let snapshot_dir = root.join(&manifest.id);
    let mut restored = Vec::new();
    let mut removed = Vec::new();
    for entry in &manifest.entries {
        let rel = safe_relative(&entry.path)?;
        let target = project_dir.join(&rel);
        match entry.state {
            EntryState::Untouched => {}
            EntryState::File => {
                let stored = snapshot_dir.join("files").join(&rel);
                let bytes = fs::read(&stored)
                    .map_err(|err| ProjectError::io("read snapshot file", &stored, err))?;
                if let Some(parent) = target.parent() {
                    fs::create_dir_all(parent)
                        .map_err(|err| ProjectError::io("create directory", parent, err))?;
                }
                fs::write(&target, bytes)
                    .map_err(|err| ProjectError::io("restore", &target, err))?;
                restored.push(target);
            }
            EntryState::Missing => match fs::symlink_metadata(&target) {
                Ok(meta) => {
                    remove_existing(&target, &meta)
                        .map_err(|err| ProjectError::io("remove", &target, err))?;
                    removed.push(target);
                }
                Err(err) if err.kind() == io::ErrorKind::NotFound => {}
                Err(err) => return Err(ProjectError::io("inspect", &target, err)),
            },
        }
    }

    fs::remove_dir_all(&snapshot_dir)
        .map_err(|err| ProjectError::io("remove snapshot", &snapshot_dir, err))?;
    Ok(RollbackOutcome {
        snapshot: manifest.info(),
        restored,
        removed,
    })
}

fn load_manifests(root: &Path) -> Result<Vec<Manifest>, ProjectError> {
    let entries = match fs::read_dir(root) {
        Ok(entries) => entries,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => return Err(ProjectError::io("read backups", root, err)),
    };
    let mut manifests = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|err| ProjectError::io("read backups", root, err))?;
        let dir = entry.path();
        if !dir.is_dir() {
            continue;
        }
        let manifest_path = dir.join("manifest.json");
        let text = match fs::read_to_string(&manifest_path) {
            Ok(text) => text,
            Err(err) if err.kind() == io::ErrorKind::NotFound => continue,
            Err(err) => return Err(ProjectError::io("read manifest", &manifest_path, err)),
        };
        let manifest: Manifest =
            serde_json::from_str(&text).map_err(|err| ProjectError::Parse {
                path: manifest_path,
                message: err.to_string(),
            })?;
        manifests.push(manifest);
    }
    Ok(manifests)
}

fn prune(root: &Path, keep: usize) -> Result<(), ProjectError> {
    let entries = fs::read_dir(root).map_err(|err| ProjectError::io("read backups", root, err))?;
    let mut ids: Vec<String> = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|err| ProjectError::io("read backups", root, err))?;
        if entry.path().is_dir()
            && let Some(id) = entry.file_name().to_str()
        {
            ids.push(id.to_string());
        }
    }
    if ids.len() <= keep {
        return Ok(());
    }
    ids.sort_by_key(|id| snapshot_order(id));
    let excess = ids.len() - keep;
    for id in ids.into_iter().take(excess) {
        let dir = root.join(&id);
        fs::remove_dir_all(&dir).map_err(|err| ProjectError::io("prune snapshot", &dir, err))?;
    }
    Ok(())
}

/// Snapshots are named `<unix millis>` or `<unix millis>-<sequence>` when two
/// applies land in the same millisecond.
fn snapshot_order(id: &str) -> (u64, u64) {
    match id.split_once('-') {
        Some((millis, sequence)) => (millis.parse().unwrap_or(0), sequence.parse().unwrap_or(0)),
        None => (id.parse().unwrap_or(0), 0),
    }
}

fn safe_relative(path: &str) -> Result<PathBuf, ProjectError> {
    let candidate = Path::new(path);
    let valid = !path.is_empty()
        && candidate
            .components()
            .all(|component| matches!(component, Component::Normal(_)));
    if !valid {
        return Err(ProjectError::InvalidSnapshot(path.to_string()));
    }
    Ok(candidate.to_path_buf())
}

fn remove_existing(path: &Path, meta: &fs::Metadata) -> io::Result<()> {
    let file_type = meta.file_type();
    if file_type.is_symlink() {
        #[cfg(windows)]
        if path.is_dir() {
            return fs::remove_dir(path);
        }
        return fs::remove_file(path);
    }
    if file_type.is_dir() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    }
}

fn project_root(backups_dir: &Path, project_dir: &Path) -> PathBuf {
    backups_dir.join(project_key(project_dir))
}

/// Stable directory key for a project path. Windows paths are
/// case-insensitive, so fold case before hashing.
fn project_key(project_dir: &Path) -> String {
    let text = project_dir.to_string_lossy().to_lowercase();
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in text.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

struct Recorder<'a> {
    backups_dir: &'a Path,
    project_dir: &'a Path,
    adapter: &'a Adapter,
    profile: &'a Profile,
    snapshot_dir: Option<PathBuf>,
    manifest: Option<Manifest>,
}

impl<'a> Recorder<'a> {
    fn new(
        backups_dir: &'a Path,
        project_dir: &'a Path,
        adapter: &'a Adapter,
        profile: &'a Profile,
    ) -> Recorder<'a> {
        Recorder {
            backups_dir,
            project_dir,
            adapter,
            profile,
            snapshot_dir: None,
            manifest: None,
        }
    }

    fn manifest(&self) -> Option<&Manifest> {
        self.manifest.as_ref()
    }

    fn record(&mut self, path: &Path) -> Result<(), ApplyError> {
        let rel = path
            .strip_prefix(self.project_dir)
            .map_err(|_| ApplyError::Backup {
                path: path.to_path_buf(),
                source: io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "path is outside the project directory",
                ),
            })?;
        let key = rel.to_string_lossy().replace('\\', "/");
        if self
            .manifest
            .as_ref()
            .is_some_and(|manifest| manifest.entries.iter().any(|entry| entry.path == key))
        {
            return Ok(());
        }
        self.start()?;
        let snapshot_dir = self
            .snapshot_dir
            .clone()
            .ok_or_else(|| ApplyError::Backup {
                path: path.to_path_buf(),
                source: io::Error::other("snapshot directory was not created"),
            })?;

        let state = match fs::metadata(path) {
            Ok(meta) if meta.is_file() => {
                let stored = snapshot_dir.join("files").join(rel);
                if let Some(parent) = stored.parent() {
                    fs::create_dir_all(parent).map_err(|source| ApplyError::Backup {
                        path: parent.to_path_buf(),
                        source,
                    })?;
                }
                fs::copy(path, &stored).map_err(|source| ApplyError::Backup {
                    path: stored,
                    source,
                })?;
                EntryState::File
            }
            Ok(_) => EntryState::Untouched,
            Err(err) if err.kind() == io::ErrorKind::NotFound => EntryState::Missing,
            Err(source) => {
                return Err(ApplyError::Backup {
                    path: path.to_path_buf(),
                    source,
                });
            }
        };

        let manifest = self.manifest.as_mut().ok_or_else(|| ApplyError::Backup {
            path: path.to_path_buf(),
            source: io::Error::other("snapshot manifest was not created"),
        })?;
        manifest.entries.push(ManifestEntry { path: key, state });
        write_manifest(&snapshot_dir, manifest)
    }

    fn start(&mut self) -> Result<(), ApplyError> {
        if self.snapshot_dir.is_some() {
            return Ok(());
        }
        let root = project_root(self.backups_dir, self.project_dir);
        fs::create_dir_all(&root).map_err(|source| ApplyError::Backup {
            path: root.clone(),
            source,
        })?;
        let now_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_millis() as u64)
            .unwrap_or(0);
        let base = now_ms.to_string();
        let mut id = base.clone();
        let mut sequence = 1u64;
        while root.join(&id).exists() {
            id = format!("{base}-{sequence}");
            sequence += 1;
        }
        let snapshot_dir = root.join(&id);
        fs::create_dir_all(snapshot_dir.join("files")).map_err(|source| ApplyError::Backup {
            path: snapshot_dir.clone(),
            source,
        })?;
        self.manifest = Some(Manifest {
            version: 1,
            id,
            created_at_ms: now_ms,
            project_dir: self.project_dir.display().to_string(),
            product: self.adapter.product.id().to_string(),
            edition: self.adapter.edition.id().to_string(),
            profile: self.profile.name.clone(),
            entries: Vec::new(),
        });
        self.snapshot_dir = Some(snapshot_dir);
        Ok(())
    }
}

fn write_manifest(snapshot_dir: &Path, manifest: &Manifest) -> Result<(), ApplyError> {
    let path = snapshot_dir.join("manifest.json");
    let text = serde_json::to_string_pretty(manifest).map_err(|err| ApplyError::Backup {
        path: path.clone(),
        source: io::Error::other(err.to_string()),
    })?;
    fs::write(&path, text).map_err(|source| ApplyError::Backup { path, source })
}

#[cfg(test)]
mod tests {
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;
    use crate::adapter::find;
    use crate::model::{Edition, McpServer, Product, Provider};

    fn temp_dir(name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "cove-project-{}-{}-{}",
            std::process::id(),
            nanos,
            name
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn claude_profile(name: &str) -> Profile {
        Profile {
            name: name.into(),
            provider: Some(Provider {
                base_url: "https://api.example.com".into(),
                api_key_env: "ANTHROPIC_API_KEY".into(),
                model: None,
            }),
            skills: vec![],
            mcp: vec![McpServer {
                name: "tapd".into(),
                command: Some("uvx".into()),
                args: vec!["mcp-server-tapd".into()],
                env: Default::default(),
                url: None,
            }],
        }
    }

    fn claude() -> &'static Adapter {
        find(Product::ClaudeCode, Edition::Cli).unwrap()
    }

    #[test]
    fn snapshot_restores_pre_existing_file() {
        let project = temp_dir("restore");
        let backups = temp_dir("restore-backups");
        let original = r#"{"mcpServers":{"mine":{"command":"keep"}}}"#;
        fs::write(project.join(".mcp.json"), original).unwrap();

        let outcome = apply_to_project(
            claude(),
            &claude_profile("work"),
            &project,
            &temp_dir("skills"),
            &backups,
        )
        .unwrap();

        let snapshot = outcome.snapshot.expect("snapshot recorded");
        assert_eq!(snapshot.profile, "work");
        assert_eq!(snapshot.product, "claude-code");
        assert!(snapshot.files.contains(&".mcp.json".to_string()));
        let applied = fs::read_to_string(project.join(".mcp.json")).unwrap();
        assert!(applied.contains("tapd"));

        let rollback = rollback_last(&backups, &project).unwrap();
        assert!(rollback.restored.contains(&project.join(".mcp.json")));
        assert!(!rollback.removed.contains(&project.join(".mcp.json")));
        assert_eq!(
            fs::read_to_string(project.join(".mcp.json")).unwrap(),
            original
        );
        assert!(list_snapshots(&backups, &project).unwrap().is_empty());

        fs::remove_dir_all(project).unwrap();
        fs::remove_dir_all(backups).unwrap();
    }

    #[test]
    fn snapshot_removes_files_created_by_apply() {
        let project = temp_dir("created");
        let backups = temp_dir("created-backups");

        let outcome = apply_to_project(
            claude(),
            &claude_profile("work"),
            &project,
            &temp_dir("skills"),
            &backups,
        )
        .unwrap();
        let snapshot = outcome.snapshot.expect("snapshot recorded");
        assert!(
            snapshot
                .files
                .contains(&".claude/settings.local.json".to_string())
        );
        assert!(project.join(".claude/settings.local.json").exists());
        assert!(project.join(".mcp.json").exists());

        let rollback = rollback_last(&backups, &project).unwrap();
        assert!(rollback.removed.contains(&project.join(".mcp.json")));
        assert!(
            rollback
                .removed
                .contains(&project.join(".claude/settings.local.json"))
        );
        assert!(rollback.restored.is_empty());
        assert!(!project.join(".mcp.json").exists());
        assert!(!project.join(".claude/settings.local.json").exists());

        fs::remove_dir_all(project).unwrap();
        fs::remove_dir_all(backups).unwrap();
    }

    #[test]
    fn second_apply_rolls_back_to_first_apply() {
        let project = temp_dir("twice");
        let backups = temp_dir("twice-backups");

        apply_to_project(
            claude(),
            &claude_profile("work"),
            &project,
            &temp_dir("skills"),
            &backups,
        )
        .unwrap();
        let after_first = fs::read_to_string(project.join(".mcp.json")).unwrap();
        apply_to_project(
            claude(),
            &claude_profile("work"),
            &project,
            &temp_dir("skills"),
            &backups,
        )
        .unwrap();
        assert_eq!(list_snapshots(&backups, &project).unwrap().len(), 2);

        rollback_last(&backups, &project).unwrap();
        assert_eq!(
            fs::read_to_string(project.join(".mcp.json")).unwrap(),
            after_first
        );

        fs::remove_dir_all(project).unwrap();
        fs::remove_dir_all(backups).unwrap();
    }

    #[test]
    fn rollback_removes_created_skill_link_or_copy() {
        let project = temp_dir("skill-project");
        let backups = temp_dir("skill-backups");
        let skills = temp_dir("skill-source");
        fs::create_dir_all(skills.join("code-review")).unwrap();
        fs::write(skills.join("code-review/SKILL.md"), "# review").unwrap();
        let mut profile = claude_profile("work");
        profile.provider = None;
        profile.mcp.clear();
        profile.skills = vec!["code-review".into()];

        let outcome = apply_to_project(claude(), &profile, &project, &skills, &backups).unwrap();
        let snapshot = outcome.snapshot.expect("snapshot recorded");
        assert!(
            snapshot
                .files
                .contains(&".claude/skills/code-review".to_string())
        );
        assert!(project.join(".claude/skills/code-review").exists());

        rollback_last(&backups, &project).unwrap();
        assert!(!project.join(".claude/skills/code-review").exists());

        fs::remove_dir_all(project).unwrap();
        fs::remove_dir_all(backups).unwrap();
        fs::remove_dir_all(skills).unwrap();
    }

    #[test]
    fn nothing_to_write_creates_no_snapshot() {
        let project = temp_dir("empty");
        let backups = temp_dir("empty-backups");
        let profile = Profile {
            name: "empty".into(),
            provider: None,
            skills: vec![],
            mcp: vec![],
        };

        let outcome =
            apply_to_project(claude(), &profile, &project, &temp_dir("skills"), &backups).unwrap();

        assert!(outcome.snapshot.is_none());
        assert!(matches!(
            rollback_last(&backups, &project),
            Err(ProjectError::NoSnapshot(_))
        ));

        fs::remove_dir_all(project).unwrap();
        fs::remove_dir_all(backups).unwrap();
    }

    #[test]
    fn failed_apply_still_leaves_restorable_snapshot() {
        let project = temp_dir("failed");
        let backups = temp_dir("failed-backups");
        let original = r#"{"mcpServers":{}}"#;
        fs::write(project.join(".mcp.json"), original).unwrap();
        let mut profile = claude_profile("work");
        profile.mcp.push(McpServer {
            name: "broken".into(),
            command: Some("uvx".into()),
            args: vec![],
            env: Default::default(),
            url: Some("https://example.com".into()),
        });

        let result = apply_to_project(claude(), &profile, &project, &temp_dir("skills"), &backups);
        assert!(result.is_err());

        let snapshots = list_snapshots(&backups, &project).unwrap();
        assert_eq!(snapshots.len(), 1);
        assert!(
            snapshots[0]
                .files
                .contains(&".claude/settings.local.json".to_string())
        );

        rollback_last(&backups, &project).unwrap();
        assert_eq!(
            fs::read_to_string(project.join(".mcp.json")).unwrap(),
            original
        );
        assert!(!project.join(".claude/settings.local.json").exists());

        fs::remove_dir_all(project).unwrap();
        fs::remove_dir_all(backups).unwrap();
    }

    #[test]
    fn prunes_old_snapshots_per_project() {
        let project = temp_dir("prune");
        let backups = temp_dir("prune-backups");
        let skills = temp_dir("skills");
        let profile = claude_profile("work");

        for _ in 0..(MAX_SNAPSHOTS + 2) {
            apply_to_project(claude(), &profile, &project, &skills, &backups).unwrap();
        }

        let snapshots = list_snapshots(&backups, &project).unwrap();
        assert_eq!(snapshots.len(), MAX_SNAPSHOTS);
        assert!(
            snapshots
                .windows(2)
                .all(|pair| snapshot_order(&pair[0].id) < snapshot_order(&pair[1].id))
        );

        fs::remove_dir_all(project).unwrap();
        fs::remove_dir_all(backups).unwrap();
    }

    #[test]
    fn paths_with_spaces_and_unicode_roundtrip() {
        let base = temp_dir("space");
        let project = base.join("项目 目录");
        fs::create_dir_all(&project).unwrap();
        let backups = base.join("备份");
        let original = "{\"mcpServers\":{}}";
        fs::write(project.join(".mcp.json"), original).unwrap();

        apply_to_project(
            claude(),
            &claude_profile("work"),
            &project,
            &base.join("skills"),
            &backups,
        )
        .unwrap();
        rollback_last(&backups, &project).unwrap();

        assert_eq!(
            fs::read_to_string(project.join(".mcp.json")).unwrap(),
            original
        );
        fs::remove_dir_all(base).unwrap();
    }
}

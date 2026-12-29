//! End-to-end flow through the public core API: bind -> apply -> hand edits
//! survive a second apply -> rollback restores each step.

use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use cove_core::adapter;
use cove_core::binding;
use cove_core::config;
use cove_core::doctor::{self, Severity};
use cove_core::model::{Edition, McpServer, Product, Profile, Provider};
use cove_core::{ops, project};

fn temp_root(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "cove-flow-{}-{}-{}",
        std::process::id(),
        nanos,
        name
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn bind_apply_rollback_roundtrip() {
    let root = temp_root("roundtrip");
    let project_dir = root.join("project");
    let config_path = root.join("config").join("config.toml");
    let skills_dir = root.join("config").join("skills");
    let backups_dir = root.join("config").join("backups");
    fs::create_dir_all(&project_dir).unwrap();
    fs::create_dir_all(skills_dir.join("code-review")).unwrap();
    fs::write(skills_dir.join("code-review/SKILL.md"), "# review").unwrap();

    let mut cfg = config::load(&config_path).unwrap();
    ops::add_profile(
        &mut cfg,
        Profile {
            name: "work".into(),
            provider: Some(Provider {
                base_url: "https://api.example.com".into(),
                api_key_env: "PATH".into(),
                model: Some("claude-sonnet-5-5".into()),
            }),
            skills: vec!["code-review".into()],
            mcp: vec![McpServer {
                name: "tapd".into(),
                command: Some("uvx".into()),
                args: vec!["mcp-server-tapd".into()],
                env: Default::default(),
                url: None,
            }],
        },
    )
    .unwrap();
    ops::bind(&mut cfg, &project_dir, "work").unwrap();
    config::save(&config_path, &cfg).unwrap();
    assert_eq!(
        binding::resolve(&cfg, &project_dir).map(|p| p.name.as_str()),
        Some("work")
    );

    let original = r#"{"mcpServers":{"handwritten":{"command":"keep"}}}"#;
    fs::write(project_dir.join(".mcp.json"), original).unwrap();

    let cfg = config::load(&config_path).unwrap();
    let profile = binding::resolve(&cfg, &project_dir).unwrap();
    let adapter = adapter::find(Product::ClaudeCode, Edition::Cli).unwrap();

    let first =
        project::apply_to_project(adapter, profile, &project_dir, &skills_dir, &backups_dir)
            .unwrap();
    assert!(first.snapshot.is_some());
    let merged: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(project_dir.join(".mcp.json")).unwrap()).unwrap();
    assert!(merged["mcpServers"]["handwritten"].is_object());
    assert!(merged["mcpServers"]["tapd"].is_object());
    assert!(
        project_dir
            .join(".claude/skills/code-review/SKILL.md")
            .exists()
    );

    fs::write(project_dir.join("handwritten-note.txt"), "keep me").unwrap();

    let second =
        project::apply_to_project(adapter, profile, &project_dir, &skills_dir, &backups_dir)
            .unwrap();
    assert!(second.snapshot.is_some());
    assert_eq!(
        project::list_snapshots(&backups_dir, &project_dir)
            .unwrap()
            .len(),
        2
    );

    let issues = doctor::run(&cfg, &skills_dir);
    assert!(
        issues.iter().all(|issue| issue.severity != Severity::Error),
        "unexpected doctor errors: {issues:?}"
    );

    let rollback = project::rollback_last(&backups_dir, &project_dir).unwrap();
    assert_eq!(rollback.snapshot.profile, "work");
    assert_eq!(
        fs::read_to_string(project_dir.join("handwritten-note.txt")).unwrap(),
        "keep me"
    );
    assert!(project_dir.join(".mcp.json").exists());
    assert!(
        project_dir
            .join(".claude/skills/code-review/SKILL.md")
            .exists()
    );

    project::rollback_last(&backups_dir, &project_dir).unwrap();
    assert_eq!(
        fs::read_to_string(project_dir.join(".mcp.json")).unwrap(),
        original
    );
    assert!(!project_dir.join(".claude/settings.local.json").exists());
    assert!(!project_dir.join(".claude/skills/code-review").exists());
    assert_eq!(
        fs::read_to_string(project_dir.join("handwritten-note.txt")).unwrap(),
        "keep me"
    );
    assert!(
        project::list_snapshots(&backups_dir, &project_dir)
            .unwrap()
            .is_empty()
    );

    let reloaded = config::load(&config_path).unwrap();
    assert_eq!(reloaded, cfg);
    fs::remove_dir_all(root).unwrap();
}

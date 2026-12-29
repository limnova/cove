#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::collections::BTreeMap;
use std::env;
use std::path::{Path, PathBuf};

use cove_core::adapter::{self, ADAPTERS};
use cove_core::binding;
use cove_core::config;
use cove_core::doctor;
use cove_core::launch;
use cove_core::model::{Binding, Config, Edition, McpServer, Product, Profile, Provider};
use cove_core::ops;
use cove_core::project;
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LaunchDto {
    program: &'static str,
    args: Vec<&'static str>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AdapterDto {
    product: &'static str,
    edition: &'static str,
    launch: Option<LaunchDto>,
    user_config: &'static str,
    project_mcp: Option<&'static str>,
    project_settings: Option<&'static str>,
    project_skills: Option<&'static str>,
    source: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProviderDto {
    base_url: String,
    api_key_env: String,
    model: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct McpServerDto {
    name: String,
    command: Option<String>,
    args: Vec<String>,
    env: BTreeMap<String, String>,
    url: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProfileDto {
    name: String,
    provider: Option<ProviderDto>,
    skills: Vec<String>,
    mcp: Vec<McpServerDto>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct BindingDto {
    path: String,
    profile: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AppStateDto {
    config_path: String,
    cwd: String,
    profiles: Vec<ProfileDto>,
    bindings: Vec<BindingDto>,
    adapters: Vec<AdapterDto>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProviderInput {
    base_url: String,
    api_key_env: String,
    #[serde(default)]
    model: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct McpServerInput {
    name: String,
    #[serde(default)]
    command: Option<String>,
    #[serde(default)]
    args: Vec<String>,
    #[serde(default)]
    env: BTreeMap<String, String>,
    #[serde(default)]
    url: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProfileInput {
    #[serde(default)]
    original_name: Option<String>,
    name: String,
    #[serde(default)]
    provider: Option<ProviderInput>,
    #[serde(default)]
    skills: Vec<String>,
    #[serde(default)]
    mcp: Vec<McpServerInput>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ApplyResultDto {
    files: Vec<String>,
    warnings: Vec<String>,
    snapshot_id: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SnapshotDto {
    id: String,
    created_at_ms: u64,
    product: String,
    edition: String,
    profile: String,
    files: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RollbackResultDto {
    snapshot_id: String,
    profile: String,
    product: String,
    restored: Vec<String>,
    removed: Vec<String>,
}

#[derive(Serialize)]
struct DoctorIssueDto {
    severity: &'static str,
    message: String,
}

fn trimmed(value: String) -> Option<String> {
    let value = value.trim();
    (!value.is_empty()).then(|| value.to_string())
}

impl ProviderInput {
    fn into_provider(self) -> Provider {
        Provider {
            base_url: self.base_url.trim().to_string(),
            api_key_env: self.api_key_env.trim().to_string(),
            model: self.model.and_then(trimmed),
        }
    }
}

impl McpServerInput {
    fn into_server(self) -> McpServer {
        McpServer {
            name: self.name.trim().to_string(),
            command: self.command.and_then(trimmed),
            args: self.args,
            env: self.env,
            url: self.url.and_then(trimmed),
        }
    }
}

impl ProfileInput {
    fn into_profile(self) -> Profile {
        Profile {
            name: self.name,
            provider: self.provider.map(ProviderInput::into_provider),
            skills: self.skills,
            mcp: self.mcp.into_iter().map(McpServerInput::into_server).collect(),
        }
    }
}

/// Everything the UI needs to render, read through `cove-core` so the GUI and
/// CLI always agree on config.
#[tauri::command]
fn get_state() -> Result<AppStateDto, String> {
    let (path, cfg) = load_config()?;
    build_state(&path, &cfg)
}

#[tauri::command]
fn save_profile(input: ProfileInput) -> Result<AppStateDto, String> {
    let original = input.original_name.clone();
    let profile = input.into_profile();
    mutate(|cfg| match original {
        Some(name) => ops::update_profile(cfg, &name, profile),
        None => ops::add_profile(cfg, profile),
    })
}

#[tauri::command]
fn delete_profile(name: String) -> Result<AppStateDto, String> {
    mutate(|cfg| ops::remove_profile(cfg, &name))
}

#[tauri::command]
fn bind_directory(path: String, profile: String) -> Result<AppStateDto, String> {
    mutate(|cfg| ops::bind(cfg, Path::new(&path), &profile))
}

#[tauri::command]
fn unbind_directory(path: String) -> Result<AppStateDto, String> {
    mutate(|cfg| ops::unbind(cfg, Path::new(&path)))
}

/// Write the profile bound to the current directory into `product`'s native
/// project files. Mirrors `cove apply`.
#[tauri::command]
fn apply_profile(product: String, edition: String) -> Result<ApplyResultDto, String> {
    let (adapter, path, cwd, profile) = resolve_target(&product, &edition)?;
    let outcome = project::apply_to_project(
        adapter,
        &profile,
        &cwd,
        &skills_dir(&path),
        &backups_dir(&path),
    )
    .map_err(|err| err.to_string())?;
    Ok(apply_dto(outcome))
}

/// Apply the bound profile and open the product in a new terminal window.
#[tauri::command]
fn launch_product(product: String, edition: String) -> Result<ApplyResultDto, String> {
    let (adapter, path, cwd, profile) = resolve_target(&product, &edition)?;
    let launcher = adapter.launch.ok_or_else(|| {
        format!(
            "{} {} has no command-line launcher; open the app manually",
            adapter.product.id(),
            adapter.edition.id()
        )
    })?;
    if !doctor::command_available(launcher.program) {
        return Err(format!(
            "command `{}` was not found on PATH; install it first",
            launcher.program
        ));
    }
    let outcome = project::apply_to_project(
        adapter,
        &profile,
        &cwd,
        &skills_dir(&path),
        &backups_dir(&path),
    )
    .map_err(|err| err.to_string())?;
    let command = launch::terminal_command(&cwd, launcher, doctor::command_available)
        .map_err(|err| err.to_string())?;
    std::process::Command::new(&command.program)
        .args(&command.args)
        .current_dir(&command.cwd)
        .spawn()
        .map_err(|err| format!("failed to launch `{}`: {err}", command.program))?;
    Ok(apply_dto(outcome))
}

/// Restore the files touched by the last apply in the current directory.
#[tauri::command]
fn rollback_project() -> Result<RollbackResultDto, String> {
    let (path, _) = load_config()?;
    let cwd = env::current_dir().map_err(|err| err.to_string())?;
    let outcome =
        project::rollback_last(&backups_dir(&path), &cwd).map_err(|err| err.to_string())?;
    Ok(RollbackResultDto {
        snapshot_id: outcome.snapshot.id,
        profile: outcome.snapshot.profile,
        product: outcome.snapshot.product,
        restored: outcome
            .restored
            .iter()
            .map(|file| file.display().to_string())
            .collect(),
        removed: outcome
            .removed
            .iter()
            .map(|file| file.display().to_string())
            .collect(),
    })
}

/// Apply snapshots available for the current directory, oldest first.
#[tauri::command]
fn list_snapshots() -> Result<Vec<SnapshotDto>, String> {
    let (path, _) = load_config()?;
    let cwd = env::current_dir().map_err(|err| err.to_string())?;
    let snapshots =
        project::list_snapshots(&backups_dir(&path), &cwd).map_err(|err| err.to_string())?;
    Ok(snapshots
        .into_iter()
        .map(|snapshot| SnapshotDto {
            id: snapshot.id,
            created_at_ms: snapshot.created_at_ms,
            product: snapshot.product,
            edition: snapshot.edition,
            profile: snapshot.profile,
            files: snapshot.files,
        })
        .collect())
}

fn resolve_target(
    product: &str,
    edition: &str,
) -> Result<(&'static adapter::Adapter, PathBuf, PathBuf, Profile), String> {
    let product = Product::from_id(product)
        .ok_or_else(|| format!("unknown product `{product}`"))?;
    let edition = Edition::from_id(edition)
        .ok_or_else(|| format!("unknown edition `{edition}`"))?;
    let adapter = adapter::find(product, edition).ok_or("product edition has no adapter")?;
    let (path, cfg) = load_config()?;
    let cwd = env::current_dir().map_err(|err| err.to_string())?;
    let profile = binding::resolve(&cfg, &cwd)
        .ok_or_else(|| format!("no profile bound to {}", cwd.display()))?
        .clone();
    Ok((adapter, path, cwd, profile))
}

fn apply_dto(outcome: project::ApplyOutcome) -> ApplyResultDto {
    ApplyResultDto {
        files: outcome
            .report
            .files
            .iter()
            .map(|file| file.display().to_string())
            .collect(),
        warnings: outcome.report.warnings,
        snapshot_id: outcome.snapshot.map(|snapshot| snapshot.id),
    }
}

fn backups_dir(config_path: &Path) -> PathBuf {
    config_path
        .parent()
        .map(|dir| dir.join("backups"))
        .unwrap_or_default()
}

fn skills_dir(config_path: &Path) -> PathBuf {
    config_path
        .parent()
        .map(|dir| dir.join("skills"))
        .unwrap_or_default()
}

/// Config health plus missing CLI commands. Mirrors `cove doctor`.
#[tauri::command]
fn run_doctor() -> Result<Vec<DoctorIssueDto>, String> {
    let (path, cfg) = load_config()?;
    let issues = doctor::run(&cfg, &skills_dir(&path));
    Ok(issues
        .into_iter()
        .map(|issue| DoctorIssueDto {
            severity: issue.severity.id(),
            message: issue.message,
        })
        .collect())
}

fn load_config() -> Result<(PathBuf, Config), String> {
    let path = config::default_path().map_err(|err| err.to_string())?;
    let cfg = config::load(&path).map_err(|err| err.to_string())?;
    Ok((path, cfg))
}

fn mutate(action: impl FnOnce(&mut Config) -> Result<(), ops::OpsError>) -> Result<AppStateDto, String> {
    let (path, mut cfg) = load_config()?;
    action(&mut cfg).map_err(|err| err.to_string())?;
    config::save(&path, &cfg).map_err(|err| err.to_string())?;
    build_state(&path, &cfg)
}

fn build_state(path: &Path, cfg: &Config) -> Result<AppStateDto, String> {
    let cwd = env::current_dir().map_err(|err| err.to_string())?;
    Ok(AppStateDto {
        config_path: path.display().to_string(),
        cwd: cwd.display().to_string(),
        profiles: cfg.profiles.iter().map(profile_dto).collect(),
        bindings: cfg.bindings.iter().map(binding_dto).collect(),
        adapters: ADAPTERS.iter().map(adapter_dto).collect(),
    })
}

fn adapter_dto(adapter: &cove_core::adapter::Adapter) -> AdapterDto {
    AdapterDto {
        product: adapter.product.id(),
        edition: adapter.edition.id(),
        launch: adapter.launch.map(|launch| LaunchDto {
            program: launch.program,
            args: launch.args.to_vec(),
        }),
        user_config: adapter.user_config,
        project_mcp: adapter.project_mcp,
        project_settings: adapter.project_settings,
        project_skills: adapter.project_skills,
        source: adapter.source,
    }
}

fn profile_dto(profile: &Profile) -> ProfileDto {
    ProfileDto {
        name: profile.name.clone(),
        provider: profile.provider.as_ref().map(provider_dto),
        skills: profile.skills.clone(),
        mcp: profile.mcp.iter().map(mcp_dto).collect(),
    }
}

fn provider_dto(provider: &Provider) -> ProviderDto {
    ProviderDto {
        base_url: provider.base_url.clone(),
        api_key_env: provider.api_key_env.clone(),
        model: provider.model.clone(),
    }
}

fn mcp_dto(server: &McpServer) -> McpServerDto {
    McpServerDto {
        name: server.name.clone(),
        command: server.command.clone(),
        args: server.args.clone(),
        env: server.env.clone(),
        url: server.url.clone(),
    }
}

fn binding_dto(binding: &Binding) -> BindingDto {
    BindingDto {
        path: binding.path.display().to_string(),
        profile: binding.profile.clone(),
    }
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_state,
            save_profile,
            delete_profile,
            bind_directory,
            unbind_directory,
            apply_profile,
            launch_product,
            rollback_project,
            list_snapshots,
            run_doctor
        ])
        .run(tauri::generate_context!())
        .expect("error while running Cove");
}

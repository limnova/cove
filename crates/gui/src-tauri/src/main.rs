#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::collections::BTreeMap;
use std::env;

use cove_core::adapter::ADAPTERS;
use cove_core::config;
use cove_core::model::{Binding, McpServer, Profile, Provider};
use serde::Serialize;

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

/// Everything the UI needs to render, read through `cove-core` so the GUI and
/// CLI always agree on config.
#[tauri::command]
fn get_state() -> Result<AppStateDto, String> {
    let config_path = config::default_path().map_err(|err| err.to_string())?;
    let cfg = config::load(&config_path).map_err(|err| err.to_string())?;
    let cwd = env::current_dir().map_err(|err| err.to_string())?;

    Ok(AppStateDto {
        config_path: config_path.display().to_string(),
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
        .invoke_handler(tauri::generate_handler![get_state])
        .run(tauri::generate_context!())
        .expect("error while running Cove");
}

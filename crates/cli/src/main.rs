use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};
use cove_core::adapter::{self, ADAPTERS, Adapter};
use cove_core::binding;
use cove_core::config;
use cove_core::doctor;
use cove_core::model::{Config, Edition, Product, Profile, Provider};
use cove_core::ops;
use cove_core::project;

#[derive(Parser)]
#[command(
    name = "cove",
    version,
    about = "Per-directory AI workspace config for coding agents"
)]
struct Cli {
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// List supported products, editions, and their native config files
    Products,
    /// Show the config file and the profile bound to the current directory
    Status,
    /// Manage profiles
    Profile {
        #[command(subcommand)]
        command: ProfileCommand,
    },
    /// Bind a directory to a profile
    Bind { path: PathBuf, profile: String },
    /// Remove the binding for a directory
    Unbind { path: PathBuf },
    /// Write the bound profile into a product's native project config
    Apply {
        /// Product id: claude-code, codex, opencode, qoder, antigravity
        product: String,
        /// Edition: cli or app
        #[arg(long, default_value = "cli")]
        edition: String,
    },
    /// Restore the files touched by the last `apply` in this directory
    Rollback {
        /// List saved apply snapshots instead of rolling back
        #[arg(long)]
        list: bool,
    },
    /// Check config health and local tool availability
    Doctor,
    /// Apply the profile bound to the current directory and launch a product
    Run {
        /// Product id: claude-code, codex, opencode, qoder, antigravity
        product: String,
        /// Edition: cli or app
        #[arg(long, default_value = "cli")]
        edition: String,
        /// Arguments passed through to the product
        #[arg(last = true)]
        args: Vec<String>,
    },
}

#[derive(Subcommand)]
enum ProfileCommand {
    /// List profiles
    List,
    /// Create an empty profile (or one with a provider)
    Add {
        name: String,
        #[arg(long)]
        base_url: Option<String>,
        #[arg(long)]
        api_key_env: Option<String>,
        #[arg(long)]
        model: Option<String>,
    },
    /// Show one profile
    Show { name: String },
    /// Remove a profile that is not bound to any directory
    Remove { name: String },
}

fn main() -> Result<()> {
    match Cli::parse().command {
        Cmd::Products => {
            print_products();
            Ok(())
        }
        Cmd::Status => print_status(),
        Cmd::Profile { command } => run_profile(command),
        Cmd::Bind { path, profile } => bind(&path, &profile),
        Cmd::Unbind { path } => unbind(&path),
        Cmd::Apply { product, edition } => apply(&product, &edition),
        Cmd::Rollback { list } => rollback(list),
        Cmd::Doctor => print_doctor(),
        Cmd::Run {
            product,
            edition,
            args,
        } => run(&product, &edition, &args),
    }
}

fn print_products() {
    for adapter in ADAPTERS {
        let launch = match adapter.launch {
            Some(launch) if launch.args.is_empty() => format!("`{}`", launch.program),
            Some(launch) => format!("`{} {}`", launch.program, launch.args.join(" ")),
            None => "(launch manually)".into(),
        };
        let project = adapter
            .project_mcp
            .map(|p| format!(", project: {p}"))
            .unwrap_or_default();
        println!(
            "{} [{}]  launch: {launch}  user: {}{project}",
            adapter.product.id(),
            adapter.edition.id(),
            adapter.user_config,
        );
    }
}

fn print_status() -> Result<()> {
    let path = config::default_path().context("locating config file")?;
    let cfg = load_config(&path)?;
    let cwd = env::current_dir().context("reading current directory")?;

    println!("config:  {}", path.display());
    match binding::resolve(&cfg, &cwd) {
        Some(profile) => println!("profile: {}", profile.name),
        None => println!("profile: none"),
    }
    Ok(())
}

fn run_profile(command: ProfileCommand) -> Result<()> {
    let path = config::default_path().context("locating config file")?;
    let mut cfg = load_config(&path)?;

    match command {
        ProfileCommand::List => {
            for profile in &cfg.profiles {
                println!("{}", profile.name);
            }
        }
        ProfileCommand::Show { name } => {
            let profile = find_profile(&cfg, &name)?;
            println!("{}", toml::to_string_pretty(profile)?);
        }
        ProfileCommand::Add {
            name,
            base_url,
            api_key_env,
            model,
        } => {
            let provider = match (base_url, api_key_env) {
                (Some(base_url), Some(api_key_env)) => Some(Provider {
                    base_url,
                    api_key_env,
                    model,
                }),
                (None, None) if model.is_none() => None,
                _ => bail!(
                    "--base-url and --api-key-env must be given together (and --model needs them)"
                ),
            };
            let profile = Profile {
                name: name.clone(),
                provider,
                skills: vec![],
                mcp: vec![],
            };
            ops::add_profile(&mut cfg, profile)?;
            config::save(&path, &cfg)?;
            println!("added profile `{name}`");
        }
        ProfileCommand::Remove { name } => {
            ops::remove_profile(&mut cfg, &name)?;
            config::save(&path, &cfg)?;
            println!("removed profile `{name}`");
        }
    }
    Ok(())
}

fn bind(path: &Path, profile: &str) -> Result<()> {
    let path_cfg = config::default_path().context("locating config file")?;
    let mut cfg = load_config(&path_cfg)?;
    ops::bind(&mut cfg, path, profile)?;
    config::save(&path_cfg, &cfg)?;
    println!("bound {} -> {profile}", ops::absolute_dir(path)?.display());
    Ok(())
}

fn unbind(path: &Path) -> Result<()> {
    let path_cfg = config::default_path().context("locating config file")?;
    let mut cfg = load_config(&path_cfg)?;
    ops::unbind(&mut cfg, path)?;
    config::save(&path_cfg, &cfg)?;
    println!("unbound {}", ops::absolute_dir(path)?.display());
    Ok(())
}

fn apply(product: &str, edition: &str) -> Result<()> {
    let (_, outcome) = apply_current(product, edition)?;
    if outcome.report.files.is_empty() {
        println!("nothing to write for this profile");
    } else {
        for file in &outcome.report.files {
            println!("wrote {}", file.display());
        }
        if let Some(snapshot) = &outcome.snapshot {
            println!("snapshot {} (undo with `cove rollback`)", snapshot.id);
        }
    }
    Ok(())
}

fn rollback(list: bool) -> Result<()> {
    let cfg_path = config::default_path().context("locating config file")?;
    let backups_dir = backups_dir(&cfg_path);
    let cwd = env::current_dir().context("reading current directory")?;

    if list {
        let snapshots = project::list_snapshots(&backups_dir, &cwd)?;
        if snapshots.is_empty() {
            println!("no snapshots for {}", cwd.display());
        }
        for snapshot in snapshots {
            println!(
                "{}  {}/{}  profile={}  files: {}",
                snapshot.id,
                snapshot.product,
                snapshot.edition,
                snapshot.profile,
                snapshot.files.join(", ")
            );
        }
        return Ok(());
    }

    let outcome = project::rollback_last(&backups_dir, &cwd)
        .with_context(|| format!("rolling back {}", cwd.display()))?;
    for path in &outcome.restored {
        println!("restored {}", path.display());
    }
    for path in &outcome.removed {
        println!("removed {}", path.display());
    }
    println!(
        "rolled back snapshot {} ({}/{}, profile {})",
        outcome.snapshot.id,
        outcome.snapshot.product,
        outcome.snapshot.edition,
        outcome.snapshot.profile
    );
    Ok(())
}

fn backups_dir(config_path: &Path) -> PathBuf {
    config_path
        .parent()
        .map(|dir| dir.join("backups"))
        .unwrap_or_else(|| PathBuf::from("backups"))
}

fn run(product: &str, edition: &str, args: &[String]) -> Result<()> {
    let (adapter, _) = apply_current(product, edition)?;

    let Some(launch) = adapter.launch else {
        bail!(
            "{} {} has no command-line launcher; config was applied, open the app manually",
            adapter.product.id(),
            adapter.edition.id()
        );
    };

    let status = Command::new(launch.program)
        .args(launch.args)
        .args(args)
        .status()
        .with_context(|| format!("failed to launch `{}`", launch.program))?;
    if !status.success() {
        bail!("`{}` exited with {status}", launch.program);
    }
    Ok(())
}

fn apply_current(
    product: &str,
    edition: &str,
) -> Result<(&'static Adapter, project::ApplyOutcome)> {
    let product =
        Product::from_id(product).with_context(|| format!("unknown product `{product}`"))?;
    let edition =
        Edition::from_id(edition).with_context(|| format!("unknown edition `{edition}`"))?;
    let adapter = adapter::find(product, edition).context("product edition has no adapter")?;

    let cfg_path = config::default_path().context("locating config file")?;
    let cfg = load_config(&cfg_path)?;
    let cwd = env::current_dir().context("reading current directory")?;
    let profile = binding::resolve(&cfg, &cwd)
        .with_context(|| format!("no profile bound to {}", cwd.display()))?;
    let skills_dir = cfg_path
        .parent()
        .map(|dir| dir.join("skills"))
        .context("resolving skills directory")?;

    let outcome =
        project::apply_to_project(adapter, profile, &cwd, &skills_dir, &backups_dir(&cfg_path))?;
    for warning in &outcome.report.warnings {
        eprintln!("warning: {warning}");
    }
    Ok((adapter, outcome))
}

fn print_doctor() -> Result<()> {
    let cfg_path = config::default_path().context("locating config file")?;
    let cfg = load_config(&cfg_path)?;
    let skills_dir = cfg_path
        .parent()
        .map(|dir| dir.join("skills"))
        .context("resolving skills directory")?;

    let mut issues = doctor::diagnose(&cfg, &skills_dir);
    issues.extend(doctor::missing_commands(doctor::command_available));

    if issues.is_empty() {
        println!("no issues found");
        return Ok(());
    }
    for issue in &issues {
        println!("{}: {}", issue.severity.id(), issue.message);
    }
    let errors = issues
        .iter()
        .filter(|issue| issue.severity == doctor::Severity::Error)
        .count();
    if errors > 0 {
        bail!("{errors} error(s) found");
    }
    Ok(())
}

fn load_config(path: &Path) -> Result<Config> {
    config::load(path).with_context(|| format!("loading {}", path.display()))
}

fn find_profile<'a>(cfg: &'a Config, name: &str) -> Result<&'a Profile> {
    cfg.profiles
        .iter()
        .find(|p| p.name == name)
        .with_context(|| format!("profile `{name}` not found"))
}

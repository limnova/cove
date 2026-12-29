use std::env;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};
use cove_core::adapter::{self, ADAPTERS};
use cove_core::binding;
use cove_core::config;
use cove_core::model::{Binding, Config, Edition, Product, Profile, Provider};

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
            if cfg.profiles.iter().any(|p| p.name == name) {
                bail!("profile `{name}` already exists");
            }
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
            cfg.profiles.push(Profile {
                name: name.clone(),
                provider,
                skills: vec![],
                mcp: vec![],
            });
            config::save(&path, &cfg)?;
            println!("added profile `{name}`");
        }
        ProfileCommand::Remove { name } => {
            let bound = cfg.bindings.iter().any(|b| b.profile == name);
            if bound {
                bail!("profile `{name}` is still bound to a directory; unbind it first");
            }
            let before = cfg.profiles.len();
            cfg.profiles.retain(|p| p.name != name);
            if cfg.profiles.len() == before {
                bail!("profile `{name}` not found");
            }
            config::save(&path, &cfg)?;
            println!("removed profile `{name}`");
        }
    }
    Ok(())
}

fn bind(path: &Path, profile: &str) -> Result<()> {
    let path_cfg = config::default_path().context("locating config file")?;
    let mut cfg = load_config(&path_cfg)?;
    if !cfg.profiles.iter().any(|p| p.name == profile) {
        bail!("profile `{profile}` not found; create it first with `cove profile add`");
    }
    let dir = absolute_dir(path)?;
    cfg.bindings.retain(|b| b.path != dir);
    cfg.bindings.push(Binding {
        path: dir.clone(),
        profile: profile.to_string(),
    });
    config::save(&path_cfg, &cfg)?;
    println!("bound {} -> {profile}", dir.display());
    Ok(())
}

fn unbind(path: &Path) -> Result<()> {
    let path_cfg = config::default_path().context("locating config file")?;
    let mut cfg = load_config(&path_cfg)?;
    let dir = absolute_dir(path)?;
    let before = cfg.bindings.len();
    cfg.bindings.retain(|b| b.path != dir);
    if cfg.bindings.len() == before {
        bail!("no binding for {}", dir.display());
    }
    config::save(&path_cfg, &cfg)?;
    println!("unbound {}", dir.display());
    Ok(())
}

fn run(product: &str, edition: &str, args: &[String]) -> Result<()> {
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

    let report = adapter::apply(adapter, profile, &cwd, &skills_dir)?;
    for warning in &report.warnings {
        eprintln!("warning: {warning}");
    }

    let Some(launch) = adapter.launch else {
        bail!(
            "{} {} has no command-line launcher; config was applied, open the app manually",
            product.id(),
            edition.id()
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

fn load_config(path: &Path) -> Result<Config> {
    config::load(path).with_context(|| format!("loading {}", path.display()))
}

fn find_profile<'a>(cfg: &'a Config, name: &str) -> Result<&'a Profile> {
    cfg.profiles
        .iter()
        .find(|p| p.name == name)
        .with_context(|| format!("profile `{name}` not found"))
}

fn absolute_dir(path: &Path) -> Result<PathBuf> {
    let joined = if path.is_absolute() {
        path.to_path_buf()
    } else {
        env::current_dir()
            .context("reading current directory")?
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

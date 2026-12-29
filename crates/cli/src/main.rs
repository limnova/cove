use std::env;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use cove_core::binding;
use cove_core::config;
use cove_core::model::{Edition, Product};

#[derive(Parser)]
#[command(
    name = "cove",
    version,
    about = "Per-directory AI workspace config for coding agents"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// List supported products and their editions
    Products,
    /// Show the config file and the profile bound to the current directory
    Status,
}

fn main() -> Result<()> {
    match Cli::parse().command {
        Command::Products => {
            print_products();
            Ok(())
        }
        Command::Status => print_status(),
    }
}

fn print_products() {
    for product in Product::ALL {
        println!("{}", product.id());
        for edition in Edition::ALL {
            println!("  - {}", edition.id());
        }
    }
}

fn print_status() -> Result<()> {
    let path = config::default_path().context("locating config file")?;
    let config = config::load(&path).with_context(|| format!("loading {}", path.display()))?;
    let cwd = env::current_dir().context("reading current directory")?;

    println!("config:  {}", path.display());
    match binding::resolve(&config, &cwd) {
        Some(profile) => println!("profile: {}", profile.name),
        None => println!("profile: none"),
    }
    Ok(())
}

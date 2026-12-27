//! Subcommand dispatch. Each subcommand loads its places, runs the pure analysis layer and prints the result.

pub mod common;
pub mod format;
mod plan;
mod rank;
mod vs;

use anyhow::{bail, Result};

use crate::modules::{args::Commands, config::Config};

pub async fn run(command: &Commands, config: &Config) -> Result<()> {
	match command {
		Commands::Plan(args) => plan::run(args, config).await,
		Commands::Vs(args) => vs::run(args, config).await,
		Commands::Where(args) => rank::run(args, config).await,
		#[cfg(feature = "tui")]
		Commands::Tui(args) => crate::modules::tui::run(args, config).await,
		#[cfg(not(feature = "tui"))]
		Commands::Tui(_) => bail!("This build has no terminal UI. Rebuild with `cargo build --features tui`."),
	}
}

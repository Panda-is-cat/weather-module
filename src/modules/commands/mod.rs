//! Subcommand dispatch. Each subcommand loads its places, runs the pure analysis layer and prints the result.
//!
//! The config is read inside the arm that needs it. `tutorial` and `preset` never touch the config file unless the
//! action needs it.

pub mod common;
mod climate;
mod enso;
pub mod format;
mod plan;
mod rank;
mod serve;
pub mod text;
mod vs;

use anyhow::Result;

use crate::modules::{
	args::{Commands, OutputArgs},
	config::Config,
	i18n, presets, tutorial,
	units::Units,
};

pub async fn run(command: &Commands) -> Result<()> {
	let result = match command {
		Commands::Tutorial(args) => tutorial::run(args),
		Commands::Preset { action } => presets::run(action),
		_ => run_with_config(command, &Config::get()).await,
	};
	// A Fluent fallback is reported on the last line, and only in debug builds.
	if cfg!(debug_assertions) {
		if let Some(warning) = i18n::dev_warning() {
			eprintln!("{warning}");
		}
	}
	result
}

async fn run_with_config(command: &Commands, config: &Config) -> Result<()> {
	match command {
		Commands::Plan(args) => plan::run(args, &with_output(config, &args.source.output)).await,
		Commands::Vs(args) => vs::run(args, &with_output(config, &args.source.output)).await,
		Commands::Where(args) => rank::run(args, &with_output(config, &args.source.output)).await,
		Commands::Climate(args) => climate::run(args, &with_output(config, &args.output)).await,
		Commands::Enso(args) => enso::run(args, &with_output(config, &args.output)).await,
		Commands::Serve(args) => serve::run(args, config).await,
		#[cfg(feature = "tui")]
		Commands::Tui(args) => crate::modules::tui::run(args, &with_output(config, &args.source.output)).await,
		#[cfg(not(feature = "tui"))]
		Commands::Tui(_) => anyhow::bail!("This build has no terminal UI. Rebuild with `cargo build --features tui`."),
		Commands::Tutorial(_) | Commands::Preset { .. } => unreachable!("handled in `run`"),
	}
}

/// The config with a subcommand's `-u` and `-l` applied for this run only. The saved config is not changed.
fn with_output(config: &Config, output: &OutputArgs) -> Config {
	let mut applied = config.clone();
	if !output.units.is_empty() {
		applied.units = Units::merge(&output.units, config.units);
	}
	if let Some(language) = &output.language {
		applied.language.clone_from(language);
	}
	applied
}

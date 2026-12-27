#![deny(clippy::all)]
#![warn(clippy::pedantic)]
#![allow(
	clippy::module_name_repetitions,
	clippy::cast_possible_truncation,
	clippy::cast_sign_loss
)]

mod modules;

use std::ffi::OsString;

use anyhow::Result;
use clap::Parser;

use modules::{
	args::{Cli, COMMANDS},
	commands,
	config::{self, Config},
	display::product::Product,
	location::Location,
	params::Params,
	weather::Weather,
};

#[tokio::main]
async fn main() -> Result<()> {
	let (argv, loaded) = expand_aliases(std::env::args_os().collect());
	let args = Cli::parse_from(argv);

	if let Some(command) = &args.command {
		return commands::run(command).await;
	}

	let config = loaded.unwrap_or_else(Config::get);
	let params = Params::merge(&config, &args).await?;

	run(&params).await?.render(&params)?;
	params.handle_next(args, &config)?;

	Ok(())
}

/// Expand `[aliases]` in the command line. The config is read only when the first word is neither a built-in command
/// nor a flag, so the common paths do not pay for it. The config read here is returned, so it is not read twice.
fn expand_aliases(argv: Vec<OsString>) -> (Vec<OsString>, Option<Config>) {
	let first = argv.get(1).map(|arg| arg.to_string_lossy().into_owned());
	let needs_config = first
		.as_deref()
		.is_some_and(|word| !word.starts_with('-') && !COMMANDS.contains(&word));
	if !needs_config {
		return (argv, None);
	}

	let config = Config::get();
	let words: Vec<String> = argv.iter().map(|arg| arg.to_string_lossy().into_owned()).collect();
	let expanded = config::expand_command_aliases(words, &config.aliases)
		.into_iter()
		.map(OsString::from)
		.collect();
	(expanded, Some(config))
}

async fn run(params: &Params) -> Result<Product> {
	let loc = Location::get(&params.config.address, &params.config.language).await?;
	let weather = Weather::get(loc.lat, loc.lon, &params.config.units).await?;
	let historical_weather =
		Weather::get_dates(&params.historical_weather, loc.lat, loc.lon, &params.config.units).await?;

	Ok(Product {
		address: loc.name,
		weather,
		historical_weather,
	})
}

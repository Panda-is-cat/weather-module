use anyhow::{bail, Result};
use chrono::NaiveDate;
use clap::{Args, Parser, Subcommand, ValueEnum};
use serde::{Deserialize, Serialize};
use strum_macros::AsRefStr;

/// Built-in command names. A first word that is one of these is never treated as an alias.
pub const COMMANDS: [&str; 10] = ["help", "plan", "vs", "where", "climate", "enso", "serve", "tui", "tutorial", "preset"];

#[derive(Parser)]
#[command(
	author,
	version,
	about,
	long_about = None,
	next_line_help = true,
	args_conflicts_with_subcommands = true
)]
pub struct Cli {
	#[command(subcommand)]
	pub command: Option<Commands>,

	/// Address to check the weather
	pub address: Option<String>,

	/// [e.g.: -f w,d]
	#[arg(long, short, use_value_delimiter = true, value_name = "FORECAST,...")]
	pub forecast: Vec<Forecast>,

	/// [e.g.: -F 2021-12-31]
	#[arg(long, short = 'F', use_value_delimiter = true, value_name = "%Y-%m-%d,...")]
	pub historical_weather: Vec<NaiveDate>,

	/// [e.g.: -u f,12h,in]
	#[arg(long, short, use_value_delimiter = true, value_name = "UNIT,...")]
	pub units: Vec<UnitArg>,

	/// Output language [e.g.: en_US]
	#[allow(clippy::doc_markdown)]
	#[arg(short, long, value_parser = parse_language_code)]
	pub language: Option<String>,

	/// Save the supplied values as default
	#[arg(short, long, group = "config_file_action")]
	pub save: bool,

	/// Wipe wthrr's configuration data
	#[arg(short, long, group = "config_file_action")]
	pub reset: bool,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
	/// Plan activities against the hourly forecast
	Plan(PlanArgs),
	/// Compare the daily forecast of two places
	Vs(VsArgs),
	/// Rank places by how good the weather is for an activity
	Where(WhereArgs),
	/// Daily climate normals, recent anomalies and heat or cold spells
	Climate(ClimateArgs),
	/// ENSO state from NOAA's Oceanic Niño Index
	Enso(EnsoArgs),
	/// JSON API on localhost for plan and where
	Serve(ServeArgs),
	/// Interactive terminal UI (needs a build with `--features tui`)
	Tui(TuiArgs),
	/// Short lessons, one per module. Choose from a list or name a module, e.g. `wthrr tutorial plan`
	Tutorial(TutorialArgs),
	/// List, show, apply or save presets: named sets of settings
	Preset {
		#[command(subcommand)]
		action: PresetAction,
	},
}

/// Options shared by every analysis subcommand.
#[derive(Args, Debug)]
pub struct SourceArgs {
	/// Days to forecast, 1 to 16
	#[arg(
		long,
		short,
		default_value_t = 2,
		value_parser = clap::value_parser!(u8).range(1..=16),
		value_name = "DAYS"
	)]
	pub days: u8,

	/// Forecast models, comma separated [e.g.: best_match,icon_seamless]. Defaults to `analysis.models` in the config.
	#[arg(long, short, use_value_delimiter = true, value_name = "MODEL,...")]
	pub models: Vec<String>,

	#[command(flatten)]
	pub output: OutputArgs,
}

#[derive(Args, Debug)]
pub struct PlanArgs {
	/// Address to plan for. Defaults to the saved address.
	pub address: Option<String>,

	/// Activities to score, comma separated [e.g.: run,walk]. Defaults to all.
	#[arg(long, short, use_value_delimiter = true, value_name = "ACTIVITY,...")]
	pub activity: Vec<String>,

	/// Show how well the models agree (needs at least two models)
	#[arg(long)]
	pub confidence: bool,

	#[command(flatten)]
	pub source: SourceArgs,
}

#[derive(Args, Debug)]
pub struct VsArgs {
	/// The two places to compare
	#[arg(required = true, num_args = 2, value_name = "PLACE")]
	pub places: Vec<String>,

	#[command(flatten)]
	pub source: SourceArgs,
}

#[derive(Args, Debug)]
pub struct WhereArgs {
	/// Places to rank
	#[arg(required = true, value_name = "PLACE")]
	pub places: Vec<String>,

	/// Activities to consider, comma separated [e.g.: run,cycle]. Defaults to all.
	#[arg(long, short, use_value_delimiter = true, value_name = "ACTIVITY,...")]
	pub activity: Vec<String>,

	#[command(flatten)]
	pub source: SourceArgs,
}

#[derive(Args, Debug)]
pub struct TuiArgs {
	/// Places to show as tabs. Defaults to the saved address.
	#[arg(value_name = "PLACE")]
	pub places: Vec<String>,

	#[command(flatten)]
	pub source: SourceArgs,
}

#[derive(Args, Debug)]
pub struct TutorialArgs {
	/// Module to read, e.g. plan. Leave out to choose from a list.
	#[arg(value_name = "MODULE")]
	pub topic: Option<String>,

	/// Output language [e.g.: en_US]
	#[allow(clippy::doc_markdown)]
	#[arg(short, long, value_parser = parse_language_code)]
	pub language: Option<String>,
}

#[derive(Subcommand, Debug)]
pub enum PresetAction {
	/// List built-in and saved presets
	List,
	/// Print a preset's settings
	Show { name: String },
	/// Apply a preset to the saved config. Only the keys it sets change.
	Apply { name: String },
	/// Save the current [analysis] and [tui] settings as a preset
	Save { name: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum, AsRefStr, Serialize, Deserialize, Hash)]
#[allow(non_camel_case_types)]
pub enum Forecast {
	disable,
	#[value(name = "(w)eek", aliases = ["w", "week"])]
	week,
	#[value(name = "to(d)ay", aliases = ["d", "day", "today"])]
	day,
	#[value(name = "(t)omorrow", aliases = ["t", "to", "tom", "tomorrow"])]
	tomorrow,
	#[value(aliases = ["mon", "monday"])]
	mo,
	#[value(aliases = ["tue", "tuesday"])]
	tu,
	#[value(aliases = ["wed", "wednesday"])]
	we,
	#[value(aliases = ["thu", "thursday"])]
	th,
	#[value(aliases = ["fri", "friday"])]
	fr,
	#[value(aliases = ["sat", "saturday"])]
	sa,
	#[value(aliases = ["sun", "sunday"])]
	su,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum, AsRefStr, Serialize, Deserialize)]
#[strum(serialize_all = "snake_case")]
pub enum UnitArg {
	// Temperature
	#[value(name = "(c)elsius", aliases = ["c", "celsius"])]
	Celsius,
	#[value(name = "(f)ahrenheit", aliases = ["f", "fahrenheit"])]
	Fahrenheit,
	// Windspeed
	Kmh,
	Mph,
	#[value(name = "(kn)ots", aliases = ["kn", "knots"])]
	// Serialize as kn for open-meteo api call
	#[strum(serialize = "kn")]
	Knots,
	Ms,
	#[value(name = "12h", alias = "am_pm")]
	AmPm,
	#[value(name = "24h", alias = "military")]
	Military,
	#[value(name = "%", alias = "probability")]
	Probability,
	Mm,
	#[value(name = "(in)ch", alias = "in")]
	Inch,
}

/// Output options shared by the analysis subcommands. They override the saved config for one run.
#[derive(Args, Debug)]
pub struct OutputArgs {
	/// Units, comma separated [e.g.: f,mph,in]. Overrides the saved units for this run.
	#[arg(long, short, use_value_delimiter = true, value_name = "UNIT,...")]
	pub units: Vec<UnitArg>,

	/// Output language [e.g.: zh_CN]. Overrides the saved language for this run.
	#[arg(short, long, value_parser = parse_language_code)]
	pub language: Option<String>,
}

#[derive(Args, Debug)]
pub struct ClimateArgs {
	/// Place to summarise. Defaults to the saved address.
	pub place: Option<String>,

	/// First year of the baseline period for the normals
	#[arg(long, value_name = "YEAR", default_value_t = 1991)]
	pub from: i32,

	/// Last year of the baseline period for the normals
	#[arg(long, value_name = "YEAR", default_value_t = 2020)]
	pub to: i32,

	#[command(flatten)]
	pub output: OutputArgs,
}

#[derive(Args, Debug)]
pub struct EnsoArgs {
	/// Number of recent seasons to list
	#[arg(long, default_value_t = 12, value_name = "N", value_parser = clap::value_parser!(u16).range(1..=200))]
	pub last: u16,

	#[command(flatten)]
	pub output: OutputArgs,
}

#[derive(Args, Debug)]
pub struct ServeArgs {
	/// Port to listen on
	#[arg(long, short, default_value_t = 8787)]
	pub port: u16,

	/// Address to bind. The API has no authentication, so keep the local default unless you need more.
	#[arg(long, default_value = "127.0.0.1", value_name = "ADDR")]
	pub bind: String,
}

fn parse_language_code(s: &str) -> Result<String> {
	if s.len() < 2 {
		bail!("\n  The language code must be at least two characters long.")
	}
	Ok(s.to_string())
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn plain_address_still_parses() {
		let cli = Cli::try_parse_from(["wthrr", "Berlin", "-f", "d"]).unwrap();
		assert!(cli.command.is_none());
		assert_eq!(cli.address.as_deref(), Some("Berlin"));
		assert_eq!(cli.forecast, vec![Forecast::day]);
	}

	#[test]
	fn plan_subcommand_parses() {
		let cli = Cli::try_parse_from(["wthrr", "plan", "Berlin", "-a", "run,walk", "--days", "3"]).unwrap();
		match cli.command {
			Some(Commands::Plan(plan)) => {
				assert_eq!(plan.address.as_deref(), Some("Berlin"));
				assert_eq!(plan.activity, vec!["run".to_string(), "walk".to_string()]);
				assert_eq!(plan.source.days, 3);
			}
			other => panic!("expected plan, got {other:?}"),
		}
	}

	#[test]
	fn where_takes_several_places() {
		let cli = Cli::try_parse_from(["wthrr", "where", "Berlin", "Paris", "Rome"]).unwrap();
		match cli.command {
			Some(Commands::Where(w)) => assert_eq!(w.places.len(), 3),
			other => panic!("expected where, got {other:?}"),
		}
	}

	#[test]
	fn vs_needs_exactly_two_places() {
		assert!(Cli::try_parse_from(["wthrr", "vs", "Berlin"]).is_err());
		assert!(Cli::try_parse_from(["wthrr", "vs", "Berlin", "Paris", "Rome"]).is_err());
		assert!(Cli::try_parse_from(["wthrr", "vs", "Berlin", "Paris"]).is_ok());
	}

	#[test]
	fn days_are_range_checked() {
		assert!(Cli::try_parse_from(["wthrr", "plan", "Berlin", "--days", "0"]).is_err());
		assert!(Cli::try_parse_from(["wthrr", "plan", "Berlin", "--days", "17"]).is_err());
	}
}

#[cfg(test)]
mod output_flag_tests {
	use super::*;

	#[test]
	fn subcommands_accept_units_and_language() {
		let cli = Cli::try_parse_from(["wthrr", "plan", "Berlin", "-u", "f,mph", "-l", "zh_CN"]).unwrap();
		match cli.command {
			Some(Commands::Plan(plan)) => {
				assert_eq!(plan.source.output.units, vec![UnitArg::Fahrenheit, UnitArg::Mph]);
				assert_eq!(plan.source.output.language.as_deref(), Some("zh_CN"));
			}
			other => panic!("unexpected command: {other:?}"),
		}
	}

	#[test]
	fn climate_enso_and_serve_parse() {
		assert!(Cli::try_parse_from(["wthrr", "climate", "Berlin", "--from", "1981", "--to", "2010"]).is_ok());
		assert!(Cli::try_parse_from(["wthrr", "enso", "--last", "6", "-l", "zh_CN"]).is_ok());
		assert!(Cli::try_parse_from(["wthrr", "serve", "--port", "9000"]).is_ok());
		assert!(Cli::try_parse_from(["wthrr", "enso", "--last", "0"]).is_err());
	}
}

use anyhow::{Context, Result};
use dialoguer::console::style;
use optional_struct::{optional_struct, Applicable};
use ron::{extensions::Extensions, Options};
use serde::{Deserialize, Serialize};
use std::{
	collections::{BTreeMap, HashSet},
	fmt::Display,
	fs::{self, File},
	io::Write,
	path::{Path, PathBuf},
};

use super::{
	args::{Forecast, COMMANDS},
	analysis::{activity::ActivityConfig, types::SegmentThresholds},
	display::gui_config::{ConfigFileGui, Gui},
	units::{ConfigFileUnits, Units},
};

#[optional_struct(ConfigFile)]
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Config {
	pub address: String,
	pub language: String,
	pub forecast: HashSet<Forecast>,
	#[optional_rename(ConfigFileUnits)]
	pub units: Units,
	#[optional_rename(ConfigFileGui)]
	pub gui: Gui,
	pub analysis: AnalysisConfig,
	pub tui: TuiConfig,
	/// `[places]`: short names that stand for an address, e.g. `home = "1 Raffles Place"`.
	pub places: BTreeMap<String, String>,
	/// `[aliases]`: command lines under a short name, e.g. `morning = "plan Home -d 1"`. Expanded before parsing.
	pub aliases: BTreeMap<String, String>,
}

impl Default for Config {
	fn default() -> Self {
		Self {
			address: String::new(),
			forecast: HashSet::new(),
			language: "en_US".to_string(),
			units: Units::default(),
			gui: Gui::default(),
			analysis: AnalysisConfig::default(),
			tui: TuiConfig::default(),
			places: BTreeMap::new(),
			aliases: BTreeMap::new(),
		}
	}
}

/// `[analysis]`: forecast models and segmentation thresholds for `plan`, `vs`, `where` and `tui`.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(default)]
pub struct AnalysisConfig {
	/// Open-Meteo forecast models. The first one drives segmentation; all of them feed model agreement.
	pub models: Vec<String>,
	pub thresholds: SegmentThresholds,
	/// `[[analysis.activities]]`: custom activities, or overrides of built-in ones by id.
	pub activities: Vec<ActivityConfig>,
}

impl Default for AnalysisConfig {
	fn default() -> Self {
		Self {
			models: vec!["best_match".to_string()],
			thresholds: SegmentThresholds::default(),
			activities: Vec::new(),
		}
	}
}

/// `[tui]`: terminal UI settings. Only used when built with `--features tui`.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(default)]
pub struct TuiConfig {
	/// Colour theme: `default` | `dark` | `light` | `plain`.
	pub theme: String,
	/// `[tui.buttons]`: clickable controls that choose the parameters of the next refresh.
	pub buttons: TuiButtons,
}

impl Default for TuiConfig {
	fn default() -> Self {
		Self {
			theme: "default".to_string(),
			buttons: TuiButtons::default(),
		}
	}
}

/// `[tui.buttons]`: each button can be turned off. Days and models cycle through their options on each click.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, Default)]
#[serde(default)]
pub struct TuiButtons {
	/// `[tui.buttons.days]`: forecast length.
	pub days: DaysButton,
	/// `[tui.buttons.models]`: forecast model sets.
	pub models: ModelsButton,
	/// `[tui.buttons.refresh]`: reloads the forecasts with the chosen parameters. `r` always does this.
	pub refresh: ToggleButton,
}

/// `[tui.buttons.days]`.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(default)]
pub struct DaysButton {
	pub enabled: bool,
	/// Days to cycle through, each from 1 to 16.
	pub options: Vec<u8>,
}

impl Default for DaysButton {
	fn default() -> Self {
		Self {
			enabled: true,
			options: vec![1, 2, 3, 7, 16],
		}
	}
}

/// `[tui.buttons.models]`.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(default)]
pub struct ModelsButton {
	pub enabled: bool,
	/// Model sets to cycle through. Each set is a list of model names, like `analysis.models`.
	pub options: Vec<Vec<String>>,
}

impl Default for ModelsButton {
	fn default() -> Self {
		Self {
			enabled: true,
			options: vec![
				vec!["best_match".to_string()],
				vec!["best_match".to_string(), "icon_seamless".to_string()],
				vec!["best_match".to_string(), "ecmwf_ifs025".to_string()],
			],
		}
	}
}

/// A button with nothing to choose, such as Refresh.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(default)]
pub struct ToggleButton {
	pub enabled: bool,
}

impl Default for ToggleButton {
	fn default() -> Self {
		Self { enabled: true }
	}
}

/// Expand a saved place name from `[places]`. Matching ignores case. Anything else is returned unchanged.
pub fn expand_alias<'a>(query: &'a str, places: &'a BTreeMap<String, String>) -> &'a str {
	places
		.iter()
		.find(|(name, _)| name.eq_ignore_ascii_case(query))
		.map_or(query, |(_, address)| address.as_str())
}

/// Most alias expansions in one command line. Stops an alias that names itself from looping forever.
const MAX_ALIAS_EXPANSIONS: usize = 8;

/// Expand `[aliases]` in a command line. Only the first word after the program name can be an alias. Built-in commands
/// are never replaced. An expansion may start with another alias, up to `MAX_ALIAS_EXPANSIONS` times.
pub fn expand_command_aliases(mut argv: Vec<String>, aliases: &BTreeMap<String, String>) -> Vec<String> {
	for _ in 0..MAX_ALIAS_EXPANSIONS {
		let Some(first) = argv.get(1).cloned() else {
			break;
		};
		if COMMANDS.contains(&first.as_str()) {
			break;
		}
		let Some(expansion) = aliases.get(&first) else {
			break;
		};
		let mut next = vec![argv[0].clone()];
		next.extend(expansion.split_whitespace().map(str::to_string));
		next.extend(argv.drain(2..));
		argv = next;
	}
	argv
}

pub const CONFIG_DIR_NAME: &str = "weathercrab";
/// Current config file format.
const CONFIG_FILE_NAME: &str = "wthrr.toml";
/// Legacy config file format. Still read when no TOML file exists, and kept on disk after migration so
/// older wthrr versions keep working.
const LEGACY_CONFIG_FILE_NAME: &str = "wthrr.ron";

fn warn_fallback(path: &Path, error: &impl Display) {
	let warning = style(" Warning:").yellow();
	eprintln!(
		"{warning} {0}\n{1: >4}At: {error}.\n{1: >4}Falling back to default values.\n",
		path.display(),
		"",
	);
}

impl Config {
	/// Load the config. Precedence: `wthrr.toml`, then the legacy `wthrr.ron`.
	///
	/// A legacy RON file that loads successfully is migrated to TOML. The RON file itself is left in place.
	pub fn get() -> Self {
		let mut config = Self::default();

		let toml_path = Self::get_path();
		if let Ok(file) = fs::read_to_string(&toml_path) {
			match toml::from_str::<ConfigFile>(&file) {
				Ok(contents) => contents.apply_to(&mut config),
				Err(error) => warn_fallback(&toml_path, &error),
			}
			return config;
		}

		let legacy_path = Self::get_legacy_path();
		let Ok(file) = fs::read_to_string(&legacy_path) else {
			return config;
		};

		match Options::default()
			.with_default_extension(Extensions::IMPLICIT_SOME)
			.from_str::<ConfigFile>(&file)
		{
			Ok(contents) => {
				contents.apply_to(&mut config);
				// Best effort: if the TOML file cannot be written, the RON config still applies on the next run.
				let _ = config.store();
			}
			Err(error) => warn_fallback(&legacy_path, &error),
		}

		config
	}

	pub fn store(&self) -> Result<()> {
		let path = Self::get_path();

		let cfg_dir = path.parent().context("Config path has no parent directory.")?;
		if !cfg_dir.is_dir() {
			fs::create_dir_all(cfg_dir)?;
		}

		let output = toml::to_string_pretty(self).context("Error serializing config.")?;
		let mut file = File::create(path)?;
		file.write_all(output.as_bytes())?;

		Ok(())
	}

	/// Path of the TOML config file.
	pub fn get_path() -> PathBuf {
		Self::config_dir().join(CONFIG_FILE_NAME)
	}

	/// Path of the legacy RON config file.
	pub fn get_legacy_path() -> PathBuf {
		Self::config_dir().join(LEGACY_CONFIG_FILE_NAME)
	}

	fn config_dir() -> PathBuf {
		dirs::config_dir().unwrap().join(CONFIG_DIR_NAME)
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn load_toml(src: &str) -> Config {
		let mut config = Config::default();
		toml::from_str::<ConfigFile>(src).unwrap().apply_to(&mut config);
		config
	}

	fn load_ron(src: &str) -> Config {
		let mut config = Config::default();
		Options::default()
			.with_default_extension(Extensions::IMPLICIT_SOME)
			.from_str::<ConfigFile>(src)
			.unwrap()
			.apply_to(&mut config);
		config
	}

	#[test]
	fn aliases_expand_the_first_word_only() {
		let mut aliases = BTreeMap::new();
		aliases.insert("morning".to_string(), "plan Home -d 1".to_string());
		aliases.insert("plan".to_string(), "vs A B".to_string());
		let argv: Vec<String> = ["wthrr", "morning", "-a", "run"].iter().map(|s| s.to_string()).collect();
		assert_eq!(
			expand_command_aliases(argv, &aliases),
			vec!["wthrr", "plan", "Home", "-d", "1", "-a", "run"]
		);
		// A built-in command name is never replaced, even when an alias has the same name.
		let argv: Vec<String> = ["wthrr", "plan", "Berlin"].iter().map(|s| s.to_string()).collect();
		assert_eq!(expand_command_aliases(argv, &aliases), vec!["wthrr", "plan", "Berlin"]);
	}

	#[test]
	fn default_config_round_trips_through_toml() {
		let original = Config::default();
		let text = toml::to_string_pretty(&original).unwrap();
		let back = load_toml(&text);
		assert_eq!(back.language, original.language);
		assert_eq!(back.units, original.units);
		assert_eq!(back.gui, original.gui);
	}

	#[test]
	fn shipped_sample_parses() {
		let config = load_toml(include_str!("../../wthrr.toml"));
		assert_eq!(config.language, "en_US");
	}

	#[test]
	fn legacy_ron_sample_still_parses() {
		let config = load_ron(include_str!("../../wthrr.ron"));
		assert_eq!(config.language, "en_US");
	}

	#[test]
	fn ron_and_toml_agree_on_units() {
		let from_ron = load_ron(include_str!("../../wthrr.ron"));
		let from_toml = load_toml(include_str!("../../wthrr.toml"));
		assert_eq!(from_ron.units, from_toml.units);
		assert_eq!(from_ron.gui, from_toml.gui);
	}
}

#[cfg(test)]
mod analysis_config_tests {
	use super::*;

	#[test]
	fn analysis_and_tui_sections_parse() {
		let src = "[analysis]\nmodels = [\"icon_seamless\"]\n[analysis.thresholds]\nhot_apparent = 30.0\n[tui]\ntheme = \"dark\"\n";
		let mut config = Config::default();
		toml::from_str::<ConfigFile>(src).unwrap().apply_to(&mut config);
		assert_eq!(config.analysis.models, vec!["icon_seamless".to_string()]);
		assert!((config.analysis.thresholds.hot_apparent - 30.0).abs() < 1e-6);
		// Unset thresholds keep their defaults.
		assert!((config.analysis.thresholds.cold_apparent - 5.0).abs() < 1e-6);
		assert_eq!(config.tui.theme, "dark");
	}

	#[test]
	fn missing_sections_use_defaults() {
		let mut config = Config::default();
		toml::from_str::<ConfigFile>("language = \"de_DE\"\n").unwrap().apply_to(&mut config);
		assert_eq!(config.analysis, AnalysisConfig::default());
		assert_eq!(config.tui, TuiConfig::default());
	}
}

#[cfg(test)]
mod places_and_activity_tests {
	use super::*;
	use crate::modules::analysis::activity::Daylight;

	#[test]
	fn places_and_activity_overrides_parse() {
		let src = r#"
address = "Berlin"
language = "en_US"

[places]
home = "Singapore"

[[analysis.activities]]
id = "run"
min_duration_h = 0.5

[[analysis.activities]]
id = "kayak"
name = "Kayak"
daylight = "day"
temp = { ideal = [15.0, 28.0], limit = [5.0, 35.0], weight = 1.0 }
"#;
		let mut config = Config::default();
		toml::from_str::<ConfigFile>(src).unwrap().apply_to(&mut config);
		assert_eq!(config.places.get("home").map(String::as_str), Some("Singapore"));
		assert_eq!(config.analysis.activities.len(), 2);
		assert_eq!(config.analysis.activities[1].daylight, Some(Daylight::Day));
	}

	#[test]
	fn aliases_match_ignoring_case() {
		let mut places = BTreeMap::new();
		places.insert("home".to_string(), "Singapore".to_string());
		assert_eq!(expand_alias("HOME", &places), "Singapore");
		assert_eq!(expand_alias("Berlin", &places), "Berlin");
	}
}

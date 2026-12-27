//! `wthrr preset`: named sets of settings for `[analysis]` and `[tui]`.
//!
//! Built-in presets ship with the binary. Your own presets are TOML files in `presets/` next to `wthrr.toml`, and a
//! file with the same name as a built-in preset wins. Built-in presets are only parsed when one is applied or shown.
//!
//! Applying a preset deep-merges it into the saved config. Tables merge key by key. Lists and plain values are
//! replaced, so a preset that sets `options` replaces the whole list.

use std::{collections::BTreeMap, fs, path::PathBuf};

use anyhow::{bail, Context, Result};
use serde::Serialize;
use toml::{Table, Value};

use crate::modules::{
	args::PresetAction,
	commands::text::{self, fill},
	config::{AnalysisConfig, Config, TuiConfig},
};

const BUILTIN: [(&str, &str); 2] = [
	("minimal", include_str!("presets/minimal.toml")),
	("full", include_str!("presets/full.toml")),
];

pub fn run(action: &PresetAction) -> Result<()> {
	match action {
		PresetAction::List => list(),
		PresetAction::Show { name } => {
			println!("{}", read(name)?);
			Ok(())
		}
		PresetAction::Apply { name } => apply(name),
		PresetAction::Save { name } => save(name),
	}
}

/// Folder for user presets: `presets/` next to `wthrr.toml`.
fn dir() -> PathBuf {
	Config::get_path()
		.parent()
		.map_or_else(|| PathBuf::from("presets"), |parent| parent.join("presets"))
}

fn file_for(name: &str) -> PathBuf {
	dir().join(format!("{name}.toml"))
}

fn validate(name: &str) -> Result<()> {
	let valid = !name.is_empty()
		&& name.len() <= 32
		&& name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
	if !valid {
		bail!("Preset names use letters, digits, '-' and '_' only, up to 32 characters.");
	}
	Ok(())
}

/// The preset text. A user file wins over a built-in one with the same name.
fn read(name: &str) -> Result<String> {
	validate(name)?;
	if let Ok(text) = fs::read_to_string(file_for(name)) {
		return Ok(text);
	}
	BUILTIN
		.iter()
		.find(|(id, _)| *id == name)
		.map(|(_, text)| (*text).to_string())
		.with_context(|| format!("Unknown preset \"{name}\". Run `wthrr preset list` to see the presets."))
}

fn list() -> Result<()> {
	let config = Config::get();
	let t = text::for_language(&config.language);

	let mut names: BTreeMap<String, &str> = BTreeMap::new();
	for (name, _) in BUILTIN {
		names.insert(name.to_string(), t.preset_tag_builtin);
	}
	if let Ok(entries) = fs::read_dir(dir()) {
		for entry in entries.flatten() {
			let path = entry.path();
			if path.extension().is_some_and(|ext| ext == "toml") {
				if let Some(stem) = path.file_stem().and_then(|stem| stem.to_str()) {
					names.insert(stem.to_string(), t.preset_tag_saved);
				}
			}
		}
	}

	println!("{}", t.preset_list);
	for (name, tag) in names {
		println!("  {name:<12}{tag}");
	}
	Ok(())
}

fn apply(name: &str) -> Result<()> {
	let text = read(name)?;
	let preset: Table = toml::from_str(&text).with_context(|| format!("Preset \"{name}\" is not valid TOML."))?;

	let config = Config::get();
	let mut merged = Value::try_from(&config).context("Could not read the current config.")?;
	merge(&mut merged, Value::Table(preset));
	let applied: Config = merged
		.try_into()
		.with_context(|| format!("Preset \"{name}\" has a setting that wthrr does not accept."))?;
	applied.store()?;

	let path = Config::get_path().display().to_string();
	let t = text::for_language(&applied.language);
	println!("{}", fill(t.preset_applied, &[name, path.as_str()]));
	Ok(())
}

/// The `[analysis]` and `[tui]` sections, as a preset file.
#[derive(Serialize)]
struct PresetFile<'a> {
	analysis: &'a AnalysisConfig,
	tui: &'a TuiConfig,
}

fn save(name: &str) -> Result<()> {
	validate(name)?;
	let config = Config::get();
	let body = toml::to_string_pretty(&PresetFile {
		analysis: &config.analysis,
		tui: &config.tui,
	})
	.context("Could not serialize the settings.")?;

	fs::create_dir_all(dir()).context("Could not create the presets folder.")?;
	let file = file_for(name);
	fs::write(
		&file,
		format!("# wthrr preset \"{name}\". Apply it with `wthrr preset apply {name}`.\n{body}"),
	)
	.with_context(|| format!("Could not write {}.", file.display()))?;

	let path = file.display().to_string();
	let t = text::for_language(&config.language);
	println!("{}", fill(t.preset_saved, &[name, path.as_str()]));
	Ok(())
}

/// Deep merge: tables merge key by key, anything else in `overlay` replaces what is in `base`.
fn merge(base: &mut Value, overlay: Value) {
	match (base, overlay) {
		(Value::Table(base), Value::Table(overlay)) => {
			for (key, value) in overlay {
				if let Some(existing) = base.get_mut(&key) {
					merge(existing, value);
				} else {
					base.insert(key, value);
				}
			}
		}
		(base, overlay) => *base = overlay,
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn builtin_presets_parse_and_apply_over_defaults() {
		for (name, text) in BUILTIN {
			let preset: Table = toml::from_str(text).unwrap_or_else(|e| panic!("{name}: {e}"));
			let mut merged = Value::try_from(Config::default()).unwrap();
			merge(&mut merged, Value::Table(preset));
			let _: Config = merged.try_into().unwrap_or_else(|e| panic!("{name}: {e}"));
		}
	}

	#[test]
	fn tables_merge_and_lists_are_replaced() {
		let mut base: Value = toml::from_str("[tui]\ntheme = \"default\"\n[tui.buttons.days]\nenabled = true\noptions = [1, 2, 3]\n").unwrap();
		let overlay: Table = toml::from_str("[tui.buttons.days]\noptions = [7]\n").unwrap();
		merge(&mut base, Value::Table(overlay));
		assert_eq!(base["tui"]["theme"].as_str(), Some("default"));
		assert_eq!(base["tui"]["buttons"]["days"]["enabled"].as_bool(), Some(true));
		assert_eq!(base["tui"]["buttons"]["days"]["options"].as_array().map(Vec::len), Some(1));
	}
}

//! Shared plumbing for the analysis commands: place lookup, concurrent loading with per-place failure isolation,
//! and activity and model selection.

use anyhow::{anyhow, bail, Context, Result};
use futures::future::join_all;

use crate::modules::{
	analysis::activity::{builtin_activities, Activity},
	api::ApiQuery,
	config::Config,
	location::{GeoIpLocation, Location},
	series::{self, Fetched},
};

/// Shortest block kept on its own, in hours. Shorter non-risk blocks merge into their neighbour.
pub const MIN_BLOCK_HOURS: f64 = 1.0;

/// A place whose forecast was loaded.
pub struct CityData {
	/// The text the user typed.
	pub query: String,
	/// Resolved display name.
	pub name: String,
	pub fetched: Fetched,
}

/// One requested place: either loaded, or failed with a message. A failed place never stops the others.
pub enum CityEntry {
	Loaded(CityData),
	Failed { query: String, error: String },
}

impl CityEntry {
	/// Short tab label.
	#[cfg_attr(not(feature = "tui"), allow(dead_code))]
	pub fn label(&self) -> String {
		match self {
			Self::Loaded(city) => short_name(&city.name, 16),
			Self::Failed { query, .. } => format!("✗ {query}"),
		}
	}
}

/// First comma-separated part of a place name, cut to `max` characters.
pub fn short_name(name: &str, max: usize) -> String {
	let first = name.split(',').next().unwrap_or(name).trim();
	first.chars().take(max).collect()
}

/// Look up one place and fetch its forecast.
pub async fn load_city(query: &str, language: &str, models: &[String], days: u8) -> Result<CityData> {
	let loc = Location::get(query, language)
		.await
		.with_context(|| format!("Could not find \"{query}\"."))?;
	let fetched = series::fetch(loc.lat, loc.lon, models, days).await?;
	Ok(CityData {
		query: query.to_string(),
		name: loc.name,
		fetched,
	})
}

/// Load every place concurrently. Results keep the input order.
pub async fn load_all(queries: &[String], language: &str, models: &[String], days: u8) -> Vec<CityEntry> {
	let futures = queries.iter().map(|query| async move {
		match load_city(query, language, models, days).await {
			Ok(city) => CityEntry::Loaded(city),
			Err(err) => CityEntry::Failed {
				query: query.clone(),
				error: format!("{err:#}"),
			},
		}
	});
	join_all(futures).await
}

/// The address to use: the argument if given, otherwise the saved one. `auto` asks for the current location.
pub async fn resolve_address(arg: Option<&str>, config: &Config) -> Result<String> {
	let raw = arg.filter(|s| !s.is_empty()).unwrap_or(config.address.as_str());
	match raw {
		"" | "arg_input" => bail!("No address given. Pass one, e.g. `wthrr plan Berlin`, or save a default address."),
		"auto" => {
			let loc = ApiQuery::geo_ip().query::<GeoIpLocation>().await?;
			Ok(format!("{},{}", loc.city_name, loc.country_code))
		}
		other => Ok(other.to_string()),
	}
}

/// Forecast models: the command line if given, otherwise the configured list. Duplicates are removed.
pub fn resolve_models(cli: &[String], configured: &[String]) -> Result<Vec<String>> {
	let source: &[String] = if cli.is_empty() { configured } else { cli };
	let mut models: Vec<String> = Vec::new();
	for raw in source {
		let name = raw.trim();
		if name.is_empty() {
			continue;
		}
		if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
			bail!("Invalid model name \"{name}\".");
		}
		if !models.iter().any(|m| m == name) {
			models.push(name.to_string());
		}
	}
	if models.is_empty() {
		bail!("No forecast model given. Use --models or set analysis.models in the config.");
	}
	Ok(models)
}

/// Built-in activities by id. Empty selection means all of them.
pub fn select_activities(ids: &[String]) -> Result<Vec<Activity>> {
	let all = builtin_activities();
	if ids.is_empty() {
		return Ok(all);
	}
	let mut chosen: Vec<Activity> = Vec::new();
	for id in ids {
		let found = all.iter().find(|a| a.id.eq_ignore_ascii_case(id)).ok_or_else(|| {
			anyhow!(
				"Unknown activity \"{id}\". Available: {}.",
				all.iter().map(|a| a.id.as_str()).collect::<Vec<_>>().join(", ")
			)
		})?;
		if !chosen.iter().any(|a| a.id == found.id) {
			chosen.push(found.clone());
		}
	}
	Ok(chosen)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn models_are_trimmed_deduplicated_and_validated() {
		let cli = vec!["a_b".to_string(), " c ".to_string(), "a_b".to_string()];
		assert_eq!(resolve_models(&cli, &[]).unwrap(), vec!["a_b".to_string(), "c".to_string()]);
		assert!(resolve_models(&["bad name".to_string()], &[]).is_err());
		assert!(resolve_models(&[], &[]).is_err());
	}

	#[test]
	fn configured_models_used_when_no_flag() {
		let configured = vec!["best_match".to_string()];
		assert_eq!(resolve_models(&[], &configured).unwrap(), configured);
	}

	#[test]
	fn activities_match_ignoring_case() {
		let got = select_activities(&["RUN".to_string(), "run".to_string()]).unwrap();
		assert_eq!(got.len(), 1);
		assert_eq!(got[0].id, "run");
		assert_eq!(select_activities(&[]).unwrap().len(), builtin_activities().len());
	}

	#[test]
	fn unknown_activity_lists_choices() {
		let err = select_activities(&["surfing".to_string()]).unwrap_err().to_string();
		assert!(err.contains("surfing") && err.contains("run"));
	}

	#[test]
	fn short_name_keeps_first_part() {
		assert_eq!(short_name("Berlin, Deutschland", 16), "Berlin");
		assert_eq!(short_name("A very long place name indeed", 6), "A very");
	}
}

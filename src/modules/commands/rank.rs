//! `wthrr where`: rank places by their best activity window. A place that fails to load is listed separately
//! and does not affect the ranking of the others.

use std::cmp::Ordering;

use anyhow::{bail, Result};
use chrono::NaiveDateTime;

use crate::modules::{
	analysis::{
		activity::{self, Activity},
		types::{SegmentThresholds, WeatherKind},
	},
	args::WhereArgs,
	config::Config,
	units::Time,
};

use super::{
	common::{load_all, resolve_models, select_activities, short_name, CityData, CityEntry, MIN_BLOCK_HOURS},
	format,
};

/// The best activity window found for one place.
struct Ranked {
	name: String,
	score: f32,
	stars: u8,
	activity: String,
	start: NaiveDateTime,
	end: NaiveDateTime,
	kind: WeatherKind,
}

pub async fn run(args: &WhereArgs, config: &Config) -> Result<()> {
	let models = resolve_models(&args.source.models, &config.analysis.models)?;
	let activities = select_activities(&args.activity)?;
	let thresholds = config.analysis.thresholds;
	let time = config.units.time;

	let mut ranked: Vec<Ranked> = Vec::new();
	let mut failed: Vec<(String, String)> = Vec::new();
	for entry in load_all(&args.places, &config.language, &models, args.source.days).await {
		match entry {
			CityEntry::Loaded(city) => match best_window(&city, &activities, &thresholds) {
				Some(best) => ranked.push(best),
				None => failed.push((city.query.clone(), "no forecast hours left".to_string())),
			},
			CityEntry::Failed { query, error } => failed.push((query, error)),
		}
	}
	ranked.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(Ordering::Equal));

	println!(
		"Where · {} day(s) · models: {}",
		args.source.days,
		models.join(", ")
	);
	println!();
	for (i, r) in ranked.iter().enumerate() {
		print_row(i + 1, r, time);
	}

	if !failed.is_empty() {
		println!();
		println!("Could not load:");
		for (query, error) in &failed {
			println!("  ✗ {query}: {error}");
		}
	}

	println!();
	println!("Weather data by Open-Meteo.com");

	if ranked.is_empty() {
		bail!("No place could be ranked.");
	}
	Ok(())
}

fn print_row(position: usize, r: &Ranked, time: Time) {
	println!(
		"{:>2}. {:<16} {:>3}/100  {}  {:<14} {} · {}",
		position,
		r.name,
		r.score.round() as u8,
		format::stars(r.stars),
		r.activity,
		format::span(r.start, r.end, time),
		format::kind(r.kind),
	);
}

/// The single best non-blocked (activity, window) pair for one place.
fn best_window(city: &CityData, activities: &[Activity], t: &SegmentThresholds) -> Option<Ranked> {
	let points = city.fetched.primary_from(city.fetched.now_local());
	if points.is_empty() {
		return None;
	}

	let mut best: Option<Ranked> = None;
	for (seg, scores) in activity::plan(&points, activities, t, MIN_BLOCK_HOURS) {
		for (act, score) in activities.iter().zip(&scores) {
			if score.blocked {
				continue;
			}
			let better = best.as_ref().map_or(true, |b| score.score > b.score);
			if better {
				best = Some(Ranked {
					name: short_name(&city.name, 16),
					score: score.score,
					stars: score.stars(),
					activity: act.name.clone(),
					start: seg.start,
					end: seg.end,
					kind: seg.kind,
				});
			}
		}
	}
	best
}

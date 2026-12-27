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
	common::{configured_activities, expand_places, load_all, resolve_models, select_activities, short_name, CityData, CityEntry, MIN_BLOCK_HOURS},
	format,
	text::{self, fill, Text},
};

/// The best activity window found for one place.
pub(super) struct Ranked {
	pub(super) name: String,
	pub(super) score: f32,
	pub(super) stars: u8,
	pub(super) activity: String,
	pub(super) start: NaiveDateTime,
	pub(super) end: NaiveDateTime,
	pub(super) kind: WeatherKind,
}

pub async fn run(args: &WhereArgs, config: &Config) -> Result<()> {
	let t = text::for_language(&config.language);
	let models = resolve_models(&args.source.models, &config.analysis.models)?;
	let activities = select_activities(&args.activity, &configured_activities(config)?)?;
	let thresholds = config.analysis.thresholds;
	let time = config.units.time;
	let places = expand_places(&args.places, &config.places);

	let mut ranked: Vec<Ranked> = Vec::new();
	let mut failed: Vec<(String, String)> = Vec::new();
	for entry in load_all(&places, &config.language, &models, args.source.days).await {
		match entry {
			CityEntry::Loaded(city) => match best_window(&city, &activities, &thresholds) {
				Some(best) => ranked.push(best),
				None => failed.push((city.query.clone(), t.where_no_hours.to_string())),
			},
			CityEntry::Failed { query, error } => failed.push((query, error)),
		}
	}
	ranked.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(Ordering::Equal));

	let days = args.source.days.to_string();
	let models_text = models.join(", ");
	println!("{}", fill(t.where_header, &[days.as_str(), models_text.as_str()]));
	println!();
	for (i, r) in ranked.iter().enumerate() {
		print_row(t, i + 1, r, time);
	}

	if !failed.is_empty() {
		println!();
		println!("{}", t.where_not_loaded);
		for (query, error) in &failed {
			println!("  ✗ {query}: {error}");
		}
	}

	println!();
	println!("{}", t.attribution);

	if ranked.is_empty() {
		bail!("{}", t.where_none);
	}
	Ok(())
}

fn print_row(t: &Text, position: usize, r: &Ranked, time: Time) {
	println!(
		"{:>2}. {:<16} {:>3}/100  {}  {:<14} {} · {}",
		position,
		r.name,
		r.score.round() as u8,
		format::stars(r.stars),
		r.activity,
		format::span(t, r.start, r.end, time),
		format::kind(t, r.kind),
	);
}

/// The single best non-blocked (activity, window) pair for one place.
pub(super) fn best_window(city: &CityData, activities: &[Activity], t: &SegmentThresholds) -> Option<Ranked> {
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
			let better = match &best {
				Some(b) => score.score > b.score,
				None => true,
			};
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

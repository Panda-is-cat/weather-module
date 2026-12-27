use anyhow::{bail, Result};

use crate::modules::{
	analysis::{
		activity,
		consensus::{consensus, ConsensusLevel, ConsensusTolerance, ModelSeries},
		segment::Segment,
		types::HourlyPoint,
	},
	args::PlanArgs,
	config::Config,
	units::Units,
};

use super::{
	common::{load_city, resolve_address, resolve_models, select_activities, MIN_BLOCK_HOURS},
	format,
};

pub async fn run(args: &PlanArgs, config: &Config) -> Result<()> {
	let address = resolve_address(args.address.as_deref(), config).await?;
	let models = resolve_models(&args.source.models, &config.analysis.models)?;
	let activities = select_activities(&args.activity)?;
	let thresholds = config.analysis.thresholds;
	let units = config.units;

	let city = load_city(&address, &config.language, &models, args.source.days).await?;
	let now = city.fetched.now_local();
	let points = city.fetched.primary_from(now);
	if points.is_empty() {
		bail!("No forecast hours left for {}.", city.name);
	}

	let plan = activity::plan(&points, &activities, &thresholds, MIN_BLOCK_HOURS);

	println!(
		"Plan · {} · {} day(s) · models: {}",
		city.name,
		args.source.days,
		models.join(", ")
	);
	println!();
	for (seg, scores) in &plan {
		println!(
			"  {:<25}{:<13}{}",
			format::span(seg.start, seg.end, units.time),
			format::kind(seg.kind),
			format::tags(&seg.tags)
		);
		println!("      {}", weather_line(seg, &points, units));
		for (act, score) in activities.iter().zip(scores) {
			println!("      {:<16}{}", act.name, format::score(score));
		}
	}

	if args.confidence {
		println!();
		print_agreement(&city.fetched.models_from(now), thresholds.precip_min);
	}

	println!();
	println!("Weather data by Open-Meteo.com");
	Ok(())
}

/// "feels 9°C-14°C · wind up to 22 km/h" for one segment.
fn weather_line(seg: &Segment, points: &[HourlyPoint], units: Units) -> String {
	let feels = seg.hours.iter().map(|&i| points[i].apparent_temperature);
	let lo = feels.clone().fold(f32::MAX, f32::min);
	let hi = feels.fold(f32::MIN, f32::max);
	let wind = seg
		.hours
		.iter()
		.map(|&i| points[i].wind_speed)
		.fold(0.0_f32, f32::max);
	format!(
		"feels {}-{} · wind up to {}",
		format::temp(lo, units.temperature),
		format::temp(hi, units.temperature),
		format::speed(wind, units.speed)
	)
}

fn print_agreement(series: &[ModelSeries], precip_threshold: f32) {
	if series.len() < 2 {
		println!("Model agreement needs at least two models, e.g. --models best_match,icon_seamless");
		return;
	}
	let c = consensus(series, &ConsensusTolerance::default(), precip_threshold, 2);
	println!(
		"Model agreement ({} models): {} ({:.0}%)",
		series.len(),
		level_label(c.level),
		c.overall * 100.0
	);
	if let Some(t) = &c.temperature {
		println!("  temperature     {:.0}%", t.agreement * 100.0);
	}
	if let Some(w) = &c.wind_speed {
		println!("  wind speed      {:.0}%", w.agreement * 100.0);
	}
	if let Some(p) = &c.precip {
		println!("  precipitation   {:.0}%", p.agreement * 100.0);
	}
	if let Some(d) = &c.wind {
		println!("  wind direction  {:.0}%", d.agreement * 100.0);
	}
	if let Some(w) = &c.weather {
		println!("  weather code    {:.0}%", w.agreement * 100.0);
	}
}

fn level_label(level: ConsensusLevel) -> &'static str {
	match level {
		ConsensusLevel::High => "high",
		ConsensusLevel::Mid => "medium",
		ConsensusLevel::Low => "low",
		ConsensusLevel::Na => "not enough data",
	}
}

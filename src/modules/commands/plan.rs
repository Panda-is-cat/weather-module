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
	common::{configured_activities, load_city, resolve_address, resolve_models, select_activities, MIN_BLOCK_HOURS},
	format,
	text::{self, fill, Text},
};

pub async fn run(args: &PlanArgs, config: &Config) -> Result<()> {
	let t = text::for_language(&config.language);
	let address = resolve_address(args.address.as_deref(), config).await?;
	let models = resolve_models(&args.source.models, &config.analysis.models)?;
	let activities = select_activities(&args.activity, &configured_activities(config)?)?;
	let thresholds = config.analysis.thresholds;
	let units = config.units;

	let city = load_city(&address, &config.language, &models, args.source.days).await?;
	let now = city.fetched.now_local();
	let points = city.fetched.primary_from(now);
	if points.is_empty() {
		bail!("{}", fill(t.no_hours_for, &[city.name.as_str()]));
	}

	let plan = activity::plan(&points, &activities, &thresholds, MIN_BLOCK_HOURS);

	let days = args.source.days.to_string();
	let models_text = models.join(", ");
	println!(
		"{}",
		fill(t.plan_header, &[city.name.as_str(), days.as_str(), models_text.as_str()])
	);
	println!();
	for (seg, scores) in &plan {
		println!(
			"  {:<25}{:<13}{}",
			format::span(t, seg.start, seg.end, units.time),
			format::kind(t, seg.kind),
			format::tags(t, &seg.tags)
		);
		println!("      {}", weather_line(t, seg, &points, units));
		for (act, score) in activities.iter().zip(scores) {
			println!("      {:<16}{}", act.name, format::score(t, score));
		}
	}

	if args.confidence {
		println!();
		print_agreement(t, &city.fetched.models_from(now), thresholds.precip_min);
	}

	println!();
	println!("{}", t.attribution);
	Ok(())
}

/// "feels 9°C-14°C · wind up to 22 km/h" for one segment.
fn weather_line(t: &Text, seg: &Segment, points: &[HourlyPoint], units: Units) -> String {
	let feels = seg.hours.iter().map(|&i| points[i].apparent_temperature);
	let lo = feels.clone().fold(f32::MAX, f32::min);
	let hi = feels.fold(f32::MIN, f32::max);
	let wind = seg.hours.iter().map(|&i| points[i].wind_speed).fold(0.0_f32, f32::max);
	let lo_text = format::temp(lo, units.temperature);
	let hi_text = format::temp(hi, units.temperature);
	let wind_text = format::speed(wind, units.speed);
	fill(t.feels, &[lo_text.as_str(), hi_text.as_str(), wind_text.as_str()])
}

fn print_agreement(t: &Text, series: &[ModelSeries], precip_threshold: f32) {
	if series.len() < 2 {
		println!("{}", t.agreement_needs_two);
		return;
	}
	let c = consensus(series, &ConsensusTolerance::default(), precip_threshold, 2);
	let count = series.len().to_string();
	let pct = format!("{:.0}", c.overall * 100.0);
	println!(
		"{}",
		fill(t.agreement_header, &[count.as_str(), level_label(t, c.level), pct.as_str()])
	);

	let rows = [
		(c.temperature.as_ref().map(|x| x.agreement), t.agreement_temperature),
		(c.wind_speed.as_ref().map(|x| x.agreement), t.agreement_wind_speed),
		(c.precip.as_ref().map(|x| x.agreement), t.agreement_precip),
		(c.wind.as_ref().map(|x| x.agreement), t.agreement_wind_dir),
		(c.weather.as_ref().map(|x| x.agreement), t.agreement_weather),
	];
	for (value, label) in rows {
		if let Some(v) = value {
			println!("  {:<16}{:.0}%", label, v * 100.0);
		}
	}
}

fn level_label(t: &Text, level: ConsensusLevel) -> &'static str {
	match level {
		ConsensusLevel::High => t.level_high,
		ConsensusLevel::Mid => t.level_mid,
		ConsensusLevel::Low => t.level_low,
		ConsensusLevel::Na => t.level_na,
	}
}

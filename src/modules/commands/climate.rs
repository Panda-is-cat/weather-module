//! `wthrr climate`: monthly normals over a baseline period, the last 30 days against that normal, and heat and cold
//! spells over the last year. Built on observed daily data from the Open-Meteo archive.

use anyhow::{bail, Context, Result};
use chrono::{Datelike, Duration, Local, NaiveDate};

use crate::modules::{
	analysis::{climate, events, types::DailyPoint},
	args::ClimateArgs,
	config::Config,
	location::Location,
	series,
};

use super::{
	common::{resolve_address, short_name},
	format,
	text::{self, fill, Text},
};

/// Daily high at or above which a day counts as hot.
const HEAT_MAX_C: f32 = 32.0;
/// Daily low at or below which a day counts as cold.
const COLD_MIN_C: f32 = 0.0;
/// Shortest spell reported, in days.
const SPELL_DAYS: usize = 3;
/// Window for the recent anomaly, in days.
const RECENT_DAYS: i64 = 30;
/// Window for spell detection, in days.
const SPELL_WINDOW_DAYS: i64 = 365;

pub async fn run(args: &ClimateArgs, config: &Config) -> Result<()> {
	let t = text::for_language(&config.language);
	if args.from > args.to {
		bail!("--from must not be after --to.");
	}
	let today = Local::now().date_naive();
	if args.to > today.year() {
		bail!("--to can be at most {}.", today.year());
	}

	let address = resolve_address(args.place.as_deref(), config).await?;
	let loc = Location::get(&address, &config.language)
		.await
		.with_context(|| format!("Could not find \"{address}\"."))?;

	// The archive lags by a few days, so stop at yesterday.
	let end = today - Duration::days(1);
	let start = NaiveDate::from_ymd_opt(args.from, 1, 1).context("--from is not a valid year.")?;
	let days = series::fetch_archive(loc.lat, loc.lon, start, end).await?;
	if days.is_empty() {
		bail!("The archive has no data for {}.", loc.name);
	}

	let baseline: Vec<DailyPoint> = days
		.iter()
		.filter(|d| d.date.year() >= args.from && d.date.year() <= args.to)
		.cloned()
		.collect();
	if baseline.is_empty() {
		bail!("No observations between {} and {}.", args.from, args.to);
	}
	let normals = climate::monthly_normals(&baseline);

	let recent_start = end - Duration::days(RECENT_DAYS - 1);
	let recent: Vec<DailyPoint> = days.iter().filter(|d| d.date >= recent_start).cloned().collect();
	let anomaly = climate::mean_anomaly(&climate::daily_anomalies(&recent, &normals));

	let spell_start = end - Duration::days(SPELL_WINDOW_DAYS - 1);
	let last_year: Vec<DailyPoint> = days.iter().filter(|d| d.date >= spell_start).cloned().collect();
	let heat = events::heat_spells(&last_year, HEAT_MAX_C, SPELL_DAYS);
	let cold = events::cold_spells(&last_year, COLD_MIN_C, SPELL_DAYS);

	let units = config.units;
	let name = short_name(&loc.name, 40);
	let from = args.from.to_string();
	let to = args.to.to_string();

	println!("{}", fill(t.climate_header, &[name.as_str()]));
	println!("{}", fill(t.climate_baseline, &[from.as_str(), to.as_str()]));
	println!();
	println!(
		"{:<8}{:<14}{:<14}{:<14}{}",
		t.climate_col_month, t.climate_col_high, t.climate_col_low, t.climate_col_precip, t.climate_col_years
	);
	for n in &normals {
		println!(
			"{:<8}{:<14}{:<14}{:<14}{}",
			t.months[(n.month - 1) as usize],
			format::temp(n.mean_max, units.temperature),
			format::temp(n.mean_min, units.temperature),
			format::precip(n.precip_mean_total, units.precipitation),
			n.years,
		);
	}

	println!();
	match anomaly {
		Some(v) => {
			let delta = format::delta(v, units.temperature);
			let direction = if v >= 0.0 { t.warmer } else { t.cooler };
			println!("{}", fill(t.climate_recent, &[delta.as_str(), direction]));
		}
		None => println!("{}", t.climate_recent_none),
	}

	let spells_days = SPELL_DAYS.to_string();
	let heat_limit = format::temp(HEAT_MAX_C, units.temperature);
	println!();
	println!(
		"{}",
		fill(t.climate_heat, &[heat_limit.as_str(), spells_days.as_str()])
	);
	print_spells(t, &heat);

	let cold_limit = format::temp(COLD_MIN_C, units.temperature);
	println!();
	println!(
		"{}",
		fill(t.climate_cold, &[cold_limit.as_str(), spells_days.as_str()])
	);
	print_spells(t, &cold);

	println!();
	println!("{}", t.attribution);
	Ok(())
}

fn print_spells(t: &Text, spells: &[(NaiveDate, NaiveDate)]) {
	if spells.is_empty() {
		println!("  {}", t.climate_none);
		return;
	}
	for (start, end) in spells {
		let days = (*end - *start).num_days() + 1;
		println!(
			"  {} – {} ({} {})",
			format::date(t, *start),
			format::date(t, *end),
			days,
			t.days_unit
		);
	}
}

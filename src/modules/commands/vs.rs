use anyhow::{bail, Result};

use crate::modules::{
	args::VsArgs,
	config::Config,
	units::Units,
};

use super::{
	common::{load_all, resolve_models, short_name, CityData, CityEntry},
	format,
};

pub async fn run(args: &VsArgs, config: &Config) -> Result<()> {
	let models = resolve_models(&args.source.models, &config.analysis.models)?;
	let units = config.units;

	let mut cities: Vec<CityData> = Vec::new();
	for entry in load_all(&args.places, &config.language, &models, args.source.days).await {
		match entry {
			CityEntry::Loaded(city) => cities.push(city),
			CityEntry::Failed { query, error } => bail!("{query}: {error}"),
		}
	}
	let [left, right] = cities.as_slice() else {
		bail!("vs needs exactly two places.");
	};

	print_table(left, right, units);

	println!();
	println!("Weather data by Open-Meteo.com");
	Ok(())
}

fn print_table(left: &CityData, right: &CityData, units: Units) {
	let left_name = short_name(&left.name, 34);
	let right_name = short_name(&right.name, 34);
	println!("Forecast · {left_name} vs {right_name}");
	println!();
	println!("{:<16}{:<38}{}", "Date", left_name, right_name);
	for day in &left.fetched.daily {
		let other = right
			.fetched
			.daily
			.iter()
			.find(|d| d.date == day.date)
			.map_or_else(|| "-".to_string(), |d| format::day_line(d, units));
		println!(
			"{:<16}{:<38}{}",
			format::date(day.date),
			format::day_line(day, units),
			other
		);
	}
}

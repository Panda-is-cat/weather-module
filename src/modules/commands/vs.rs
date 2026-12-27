use anyhow::{bail, Result};

use crate::modules::{
	args::VsArgs,
	config::Config,
	units::Units,
};

use super::{
	common::{expand_places, load_all, resolve_models, short_name, CityData, CityEntry},
	format,
	text::{self, fill, Text},
};

pub async fn run(args: &VsArgs, config: &Config) -> Result<()> {
	let t = text::for_language(&config.language);
	let models = resolve_models(&args.source.models, &config.analysis.models)?;
	let places = expand_places(&args.places, &config.places);

	let mut cities: Vec<CityData> = Vec::new();
	for entry in load_all(&places, &config.language, &models, args.source.days).await {
		match entry {
			CityEntry::Loaded(city) => cities.push(city),
			CityEntry::Failed { query, error } => bail!("{query}: {error}"),
		}
	}
	let [left, right] = cities.as_slice() else {
		bail!("{}", t.vs_needs_two);
	};

	print_table(t, left, right, config.units);

	println!();
	println!("{}", t.attribution);
	Ok(())
}

fn print_table(t: &Text, left: &CityData, right: &CityData, units: Units) {
	let left_name = short_name(&left.name, 34);
	let right_name = short_name(&right.name, 34);
	println!("{}", fill(t.vs_header, &[left_name.as_str(), right_name.as_str()]));
	println!();
	println!("{:<16}{:<38}{}", t.vs_date, left_name, right_name);
	for day in &left.fetched.daily {
		let other = right
			.fetched
			.daily
			.iter()
			.find(|d| d.date == day.date)
			.map_or_else(|| "-".to_string(), |d| format::day_line(t, d, units));
		println!(
			"{:<16}{:<38}{}",
			format::date(t, day.date),
			format::day_line(t, day, units),
			other
		);
	}
}

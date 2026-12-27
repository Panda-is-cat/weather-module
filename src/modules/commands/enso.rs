//! `wthrr enso`: the latest ENSO state from NOAA CPC's Oceanic Niño Index, the recent seasons, and the most recent
//! El Niño and La Niña episodes.

use anyhow::{bail, Context, Result};
use reqwest::Client;

use crate::modules::{
	analysis::{
		events::{self, EnsoPhase},
		oni::{self, OniSeason},
	},
	args::EnsoArgs,
	config::Config,
};

use super::text::{self, fill, Text};

const ONI_URL: &str = "https://www.cpc.ncep.noaa.gov/data/indices/oni.ascii.txt";
/// Shortest run of seasons that counts as an episode. NOAA's rule uses five overlapping seasons.
const EPISODE_SEASONS: usize = 5;
/// Episodes listed, most recent last.
const EPISODES_SHOWN: usize = 10;

pub async fn run(args: &EnsoArgs, config: &Config) -> Result<()> {
	let t = text::for_language(&config.language);
	let client = Client::builder().user_agent("wthrr-the-weathercrab").build()?;
	let res = client.get(ONI_URL).send().await.context("ONI request failed.")?;
	if !res.status().is_success() {
		bail!("ONI request failed with status {}.", res.status());
	}
	let body = res.text().await.context("Could not read the ONI file.")?;
	let rows = oni::parse(&body)?;
	for line in render(t, &rows, usize::from(args.last)) {
		println!("{line}");
	}
	Ok(())
}

/// Report lines for a parsed ONI series, oldest first in the input. Pure, so it can be tested without the network.
pub fn render(t: &Text, rows: &[OniSeason], last: usize) -> Vec<String> {
	let mut out = vec![t.enso_header.to_string(), String::new()];

	if let Some(latest) = rows.last() {
		let year = latest.year.to_string();
		let oni_text = format!("{:+.2}", latest.oni);
		let phase = phase_label(t, events::enso_phase(latest.oni));
		out.push(fill(
			t.enso_latest,
			&[latest.season.as_str(), year.as_str(), oni_text.as_str(), phase],
		));
	}

	out.push(String::new());
	out.push(format!(
		"{:<16}{:>8}  {}",
		t.enso_col_season, t.enso_col_oni, t.enso_col_phase
	));
	let first = rows.len().saturating_sub(last);
	for row in &rows[first..] {
		out.push(format!(
			"{:<16}{:>8}  {}",
			row.label(),
			format!("{:+.2}", row.oni),
			phase_label(t, events::enso_phase(row.oni))
		));
	}

	out.push(String::new());
	out.push(t.enso_episodes.to_string());
	let values: Vec<f32> = rows.iter().map(|r| r.oni).collect();
	let episodes = events::enso_episodes(&values, EPISODE_SEASONS);
	if episodes.is_empty() {
		out.push(format!("  {}", t.enso_none));
	}
	for run in episodes.iter().rev().take(EPISODES_SHOWN).rev() {
		let start_row = &rows[run.start];
		let end_row = &rows[run.end];
		let seasons = run.end - run.start + 1;
		out.push(format!(
			"  {:<16}{:<16}{} ({} {})",
			start_row.label(),
			end_row.label(),
			phase_label(t, run.value),
			seasons,
			t.enso_seasons
		));
	}

	out.push(String::new());
	out.push(t.enso_source.to_string());
	out
}

fn phase_label(t: &Text, phase: EnsoPhase) -> &'static str {
	match phase {
		EnsoPhase::ElNino => t.phase_el_nino,
		EnsoPhase::LaNina => t.phase_la_nina,
		EnsoPhase::Neutral => t.phase_neutral,
	}
}

#[cfg(test)]
mod tests {
	use super::super::text::EN;
	use super::*;

	fn row(season: &str, year: i32, oni: f32) -> OniSeason {
		OniSeason {
			season: season.into(),
			year,
			oni,
		}
	}

	#[test]
	fn latest_phase_and_episode_are_reported() {
		let rows: Vec<OniSeason> = (0..6).map(|i| row("MJJ", 2020 + i, 0.8)).collect();
		let lines = render(&EN, &rows, 3);
		assert!(lines.iter().any(|l| l.contains("El Niño")));
		assert!(lines.iter().any(|l| l.contains("6 seasons")));
	}

	#[test]
	fn short_runs_are_not_episodes() {
		let rows: Vec<OniSeason> = (0..3).map(|i| row("MJJ", 2020 + i, -0.9)).collect();
		let lines = render(&EN, &rows, 3);
		assert!(lines.iter().any(|l| l.contains("none")));
		assert!(lines.iter().all(|l| !l.contains("La Niña")));
	}
}

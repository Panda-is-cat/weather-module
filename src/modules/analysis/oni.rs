//! Parser for NOAA CPC's Oceanic Niño Index file (`oni.ascii.txt`).
//!
//! Each row is one overlapping three-month season, for example `DJF 2026  26.15  -0.39`. The columns are the
//! season, the year it is centred on, the absolute Niño-3.4 sea-surface temperature and the anomaly. The anomaly
//! is the ONI value.

use anyhow::{bail, Context, Result};

const SEASONS: [&str; 12] = ["DJF", "JFM", "FMA", "MAM", "AMJ", "MJJ", "JJA", "JAS", "ASO", "SON", "OND", "NDJ"];

/// One season's ONI value.
#[derive(Debug, Clone, PartialEq)]
pub struct OniSeason {
	/// Three-letter season, e.g. `DJF`.
	pub season: String,
	pub year: i32,
	/// Anomaly in °C.
	pub oni: f32,
}

impl OniSeason {
	/// `"DJF 2026"`.
	pub fn label(&self) -> String {
		format!("{} {}", self.season, self.year)
	}
}

/// Parse the whole file. Rows are returned in file order, which is chronological.
pub fn parse(text: &str) -> Result<Vec<OniSeason>> {
	let mut out = Vec::new();
	for (index, raw) in text.lines().enumerate() {
		let line = raw.trim();
		if line.is_empty() || line.starts_with("SEAS") {
			continue;
		}
		let row = parse_row(line).with_context(|| format!("Could not read ONI line {}: \"{line}\".", index + 1))?;
		out.push(row);
	}
	if out.is_empty() {
		bail!("The ONI file had no data rows.");
	}
	Ok(out)
}

fn parse_row(line: &str) -> Result<OniSeason> {
	let fields: Vec<&str> = line.split_whitespace().collect();
	let [season, year, _total, anomaly] = fields.as_slice() else {
		bail!("expected four columns, found {}", fields.len());
	};
	if !SEASONS.contains(season) {
		bail!("unknown season \"{season}\"");
	}
	let year: i32 = year.parse()?;
	let oni: f32 = anomaly.parse()?;
	Ok(OniSeason {
		season: (*season).to_string(),
		year,
		oni,
	})
}

#[cfg(test)]
mod tests {
	use super::*;

	const SAMPLE: &str = "SEAS  YR   TOTAL   ANOM\n DJF 2025  26.09  -0.46\n JFM 2025  26.56  -0.22\n SON 2026  29.44   2.73\n";

	#[test]
	fn parses_rows_in_file_order() {
		let rows = parse(SAMPLE).unwrap();
		assert_eq!(rows.len(), 3);
		assert_eq!(rows[0].label(), "DJF 2025");
		assert!((rows[0].oni + 0.46).abs() < 1e-6);
		assert_eq!(rows[2].label(), "SON 2026");
		assert!((rows[2].oni - 2.73).abs() < 1e-6);
	}

	#[test]
	fn rejects_unknown_season() {
		assert!(parse("XYZ 2000  1.0  0.5\n").is_err());
	}

	#[test]
	fn rejects_short_row() {
		assert!(parse("DJF 2000  1.0\n").is_err());
	}

	#[test]
	fn header_only_is_an_error() {
		assert!(parse("SEAS  YR   TOTAL   ANOM\n").is_err());
	}
}

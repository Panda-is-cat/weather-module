//! Event detection: ENSO phases from an ONI-style index, and runs of threshold-exceeding days.

use chrono::NaiveDate;

use super::types::DailyPoint;

/// ENSO phase for one season.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnsoPhase {
	ElNino,
	LaNina,
	Neutral,
}

/// Phase from a single ONI value, using the conventional ±0.5 °C threshold.
pub fn enso_phase(oni: f32) -> EnsoPhase {
	if oni >= 0.5 {
		EnsoPhase::ElNino
	} else if oni <= -0.5 {
		EnsoPhase::LaNina
	} else {
		EnsoPhase::Neutral
	}
}

/// A maximal run of equal values. `start` and `end` are inclusive indices into the source slice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Run<T> {
	pub start: usize,
	pub end: usize,
	pub value: T,
}

/// Maximal runs of equal values whose length is at least `min_len`.
pub fn runs<T: PartialEq + Copy>(values: &[T], min_len: usize) -> Vec<Run<T>> {
	let mut out = Vec::new();
	let mut i = 0;
	while i < values.len() {
		let mut j = i;
		while j + 1 < values.len() && values[j + 1] == values[i] {
			j += 1;
		}
		if j - i + 1 >= min_len {
			out.push(Run {
				start: i,
				end: j,
				value: values[i],
			});
		}
		i = j + 1;
	}
	out
}

/// ENSO episodes from a sequence of seasonal ONI values, ordered oldest to newest.
///
/// An episode is at least `min_len` consecutive seasons of one non-neutral phase. NOAA's rule uses five
/// overlapping seasons; this is a plain run-length approximation of it.
pub fn enso_episodes(oni: &[f32], min_len: usize) -> Vec<Run<EnsoPhase>> {
	let phases: Vec<EnsoPhase> = oni.iter().map(|&v| enso_phase(v)).collect();
	runs(&phases, min_len)
		.into_iter()
		.filter(|r| r.value != EnsoPhase::Neutral)
		.collect()
}

/// Spells of consecutive days where `pred` holds, lasting at least `min_days`. Returns inclusive date ranges.
pub fn day_spells(days: &[DailyPoint], min_days: usize, pred: impl Fn(&DailyPoint) -> bool) -> Vec<(NaiveDate, NaiveDate)> {
	let flags: Vec<bool> = days.iter().map(|d| pred(d)).collect();
	runs(&flags, min_days)
		.into_iter()
		.filter(|r| r.value)
		.map(|r| (days[r.start].date, days[r.end].date))
		.collect()
}

/// Heat spells: consecutive days with a daily maximum at or above `max_temp`.
pub fn heat_spells(days: &[DailyPoint], max_temp: f32, min_days: usize) -> Vec<(NaiveDate, NaiveDate)> {
	day_spells(days, min_days, |d| d.temperature_max >= max_temp)
}

/// Cold spells: consecutive days with a daily minimum at or below `min_temp`.
pub fn cold_spells(days: &[DailyPoint], min_temp: f32, min_days: usize) -> Vec<(NaiveDate, NaiveDate)> {
	day_spells(days, min_days, |d| d.temperature_min <= min_temp)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn phases_use_half_degree_threshold() {
		assert_eq!(enso_phase(0.5), EnsoPhase::ElNino);
		assert_eq!(enso_phase(-0.5), EnsoPhase::LaNina);
		assert_eq!(enso_phase(0.4), EnsoPhase::Neutral);
	}

	#[test]
	fn episodes_need_minimum_length() {
		let oni = [0.6, 0.7, 0.8, 0.9, 0.6, 0.0, 0.6, 0.6];
		let eps = enso_episodes(&oni, 5);
		assert_eq!(eps.len(), 1);
		assert_eq!((eps[0].start, eps[0].end), (0, 4));
		assert_eq!(eps[0].value, EnsoPhase::ElNino);
	}

	#[test]
	fn runs_are_maximal() {
		let r = runs(&[1, 1, 2, 2, 2], 2);
		assert_eq!(r.len(), 2);
		assert_eq!((r[1].start, r[1].end), (2, 4));
	}
}

//! Climate normals and anomalies for `wthrr climate`.
//!
//! A normal is the mean over all observed days in a calendar month across the years supplied. Anomalies are
//! computed per day against the normal for that day's month.

use chrono::{Datelike, NaiveDate};
use std::collections::{BTreeMap, BTreeSet};

use super::types::DailyPoint;

/// Long-run mean for one calendar month.
#[derive(Debug, Clone, PartialEq)]
pub struct MonthNormal {
	/// 1–12.
	pub month: u32,
	pub mean_max: f32,
	pub mean_min: f32,
	/// Mean monthly precipitation total, averaged over the years that have data for this month.
	pub precip_mean_total: f32,
	/// Number of distinct years contributing to this normal.
	pub years: usize,
}

/// Build one normal per calendar month present in `days`, ordered January to December.
pub fn monthly_normals(days: &[DailyPoint]) -> Vec<MonthNormal> {
	// month -> (sum of daily max, sum of daily min, day count)
	let mut by_month: BTreeMap<u32, (f32, f32, usize)> = BTreeMap::new();
	// (year, month) -> precipitation total
	let mut precip: BTreeMap<(i32, u32), f32> = BTreeMap::new();

	for d in days {
		let m = d.date.month();
		let entry = by_month.entry(m).or_insert((0.0, 0.0, 0));
		entry.0 += d.temperature_max;
		entry.1 += d.temperature_min;
		entry.2 += 1;
		*precip.entry((d.date.year(), m)).or_insert(0.0) += d.precipitation_sum;
	}

	by_month
		.into_iter()
		.map(|(month, (sum_max, sum_min, n))| {
			let mut total = 0.0_f32;
			let mut years = BTreeSet::new();
			for (&(year, m), &sum) in &precip {
				if m == month {
					total += sum;
					years.insert(year);
				}
			}
			let year_count = years.len();
			MonthNormal {
				month,
				mean_max: sum_max / n as f32,
				mean_min: sum_min / n as f32,
				precip_mean_total: if year_count > 0 {
					total / year_count as f32
				} else {
					0.0
				},
				years: year_count,
			}
		})
		.collect()
}

/// One day's departure from its month's normal. Positive means warmer or wetter than usual.
#[derive(Debug, Clone, PartialEq)]
pub struct DayAnomaly {
	pub date: NaiveDate,
	pub max_delta: f32,
	pub min_delta: f32,
}

/// Anomaly for each day whose month has a normal. Days without a matching normal are skipped.
pub fn daily_anomalies(days: &[DailyPoint], normals: &[MonthNormal]) -> Vec<DayAnomaly> {
	days.iter()
		.filter_map(|d| {
			normals
				.iter()
				.find(|n| n.month == d.date.month())
				.map(|n| DayAnomaly {
					date: d.date,
					max_delta: d.temperature_max - n.mean_max,
					min_delta: d.temperature_min - n.mean_min,
				})
		})
		.collect()
}

/// Mean of the daily mid-range anomaly `((max_delta + min_delta) / 2)`. `None` when there are no days.
pub fn mean_anomaly(anomalies: &[DayAnomaly]) -> Option<f32> {
	if anomalies.is_empty() {
		return None;
	}
	let sum: f32 = anomalies.iter().map(|a| (a.max_delta + a.min_delta) / 2.0).sum();
	Some(sum / anomalies.len() as f32)
}

#[cfg(test)]
mod tests {
	use super::*;

	fn day(y: i32, m: u32, d: u32, max: f32, min: f32, precip: f32) -> DailyPoint {
		DailyPoint {
			date: NaiveDate::from_ymd_opt(y, m, d).unwrap(),
			temperature_max: max,
			temperature_min: min,
			apparent_max: max,
			apparent_min: min,
			precipitation_sum: precip,
			precipitation_probability_max: 0,
			weather_code: 0,
		}
	}

	#[test]
	fn normal_averages_days_and_years() {
		let days = vec![
			day(2020, 1, 1, 10.0, 0.0, 2.0),
			day(2020, 1, 2, 20.0, 10.0, 3.0),
			day(2021, 1, 1, 30.0, 20.0, 1.0),
		];
		let n = monthly_normals(&days);
		assert_eq!(n.len(), 1);
		assert!((n[0].mean_max - 20.0).abs() < 1e-5);
		assert!((n[0].mean_min - 10.0).abs() < 1e-5);
		// 2020 total 5.0, 2021 total 1.0 -> mean 3.0 over 2 years.
		assert!((n[0].precip_mean_total - 3.0).abs() < 1e-5);
		assert_eq!(n[0].years, 2);
	}

	#[test]
	fn anomaly_is_against_matching_month() {
		let normals = vec![MonthNormal {
			month: 7,
			mean_max: 30.0,
			mean_min: 20.0,
			precip_mean_total: 0.0,
			years: 3,
		}];
		let days = vec![day(2024, 7, 1, 33.0, 22.0, 0.0), day(2024, 8, 1, 40.0, 30.0, 0.0)];
		let a = daily_anomalies(&days, &normals);
		assert_eq!(a.len(), 1);
		assert!((mean_anomaly(&a).unwrap() - 2.5).abs() < 1e-5);
	}
}

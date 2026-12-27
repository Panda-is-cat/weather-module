//! Multi-model agreement for `wthrr … --models … --confidence`.
//!
//! This is NOT the probability that a forecast is right. It measures how
//! closely independent models agree with each other. Models are aligned by
//! hour index. For every hour, the models that report a value are compared;
//! hourly agreement is then averaged over the series.

use super::types::HourlyPoint;
use std::collections::BTreeMap;

/// One model's hourly output. `None` marks an hour the model did not return.
#[derive(Debug, Clone)]
pub struct ModelSeries {
	pub name: String,
	pub points: Vec<Option<HourlyPoint>>,
}

/// Value range at which agreement reaches zero.
#[derive(Debug, Clone, Copy)]
pub struct ConsensusTolerance {
	pub temperature: f32,
	pub wind_speed: f32,
}

impl Default for ConsensusTolerance {
	fn default() -> Self {
		Self {
			temperature: 5.0,
			wind_speed: 20.0,
		}
	}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConsensusLevel {
	High,
	Mid,
	Low,
	/// Too few models to say anything.
	Na,
}

impl ConsensusLevel {
	pub fn from_agreement(a: f32) -> Self {
		if a >= 0.75 {
			ConsensusLevel::High
		} else if a >= 0.45 {
			ConsensusLevel::Mid
		} else {
			ConsensusLevel::Low
		}
	}
}

/// Agreement for a scalar variable.
#[derive(Debug, Clone)]
pub struct VariableConsensus {
	/// Per-hour median across models (`None` where no model reported).
	pub median: Vec<Option<f32>>,
	/// Mean of per-hour `clamp(1 - range / tolerance, 0, 1)`.
	pub agreement: f32,
}

/// Agreement on whether it rains in each hour.
#[derive(Debug, Clone)]
pub struct PrecipConsensus {
	/// Mean share of models predicting rain, across hours.
	pub rain_fraction: f32,
	/// Mean of `max(share, 1 - share)` per hour: 1.0 = unanimous every hour.
	pub agreement: f32,
}

/// Agreement on wind direction (circular mean resultant length).
#[derive(Debug, Clone)]
pub struct WindConsensus {
	pub agreement: f32,
}

/// Agreement on the WMO weather code.
#[derive(Debug, Clone)]
pub struct WeatherConsensus {
	/// Per-hour most common WMO code.
	pub modes: Vec<Option<u8>>,
	/// Mean share of models that agree with the mode, across hours.
	pub agreement: f32,
}

#[derive(Debug, Clone)]
pub struct Consensus {
	pub temperature: Option<VariableConsensus>,
	pub wind_speed: Option<VariableConsensus>,
	pub precip: Option<PrecipConsensus>,
	pub wind: Option<WindConsensus>,
	pub weather: Option<WeatherConsensus>,
	/// Mean of the available agreements.
	pub overall: f32,
	pub level: ConsensusLevel,
}

fn median(vals: &mut [f32]) -> f32 {
	vals.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
	let n = vals.len();
	if n % 2 == 1 {
		vals[n / 2]
	} else {
		(vals[n / 2 - 1] + vals[n / 2]) / 2.0
	}
}

/// Values reported by every model for hour `i`.
fn hour_values<'a>(models: &'a [ModelSeries], i: usize) -> impl Iterator<Item = &'a HourlyPoint> + 'a {
	models
		.iter()
		.filter_map(move |m| m.points.get(i).and_then(|p| p.as_ref()))
}

fn series_len(models: &[ModelSeries]) -> usize {
	models.iter().map(|m| m.points.len()).max().unwrap_or(0)
}

fn scalar_consensus(
	models: &[ModelSeries],
	get: impl Fn(&HourlyPoint) -> f32,
	tolerance: f32,
) -> Option<VariableConsensus> {
	let mut medians = Vec::new();
	let mut agreements = Vec::new();
	for i in 0..series_len(models) {
		let mut vals: Vec<f32> = hour_values(models, i).map(|p| get(p)).collect();
		if vals.is_empty() {
			medians.push(None);
			continue;
		}
		let min = vals.iter().cloned().fold(f32::MAX, f32::min);
		let max = vals.iter().cloned().fold(f32::MIN, f32::max);
		let range = max - min;
		agreements.push((1.0 - range / tolerance).clamp(0.0, 1.0));
		medians.push(Some(median(&mut vals)));
	}
	if agreements.is_empty() {
		return None;
	}
	Some(VariableConsensus {
		median: medians,
		agreement: mean(&agreements),
	})
}

fn mean(v: &[f32]) -> f32 {
	v.iter().sum::<f32>() / v.len() as f32
}

/// Compute consensus across models. Returns [`ConsensusLevel::Na`] when fewer
/// than `min_models` are supplied.
pub fn consensus(
	models: &[ModelSeries],
	tol: &ConsensusTolerance,
	precip_threshold: f32,
	min_models: usize,
) -> Consensus {
	if models.len() < min_models || models.len() < 2 {
		return Consensus {
			temperature: None,
			wind_speed: None,
			precip: None,
			wind: None,
			weather: None,
			overall: 0.0,
			level: ConsensusLevel::Na,
		};
	}

	let len = series_len(models);
	let mut rain_shares = Vec::new();
	let mut precip_agree = Vec::new();
	let mut wind_agree = Vec::new();
	let mut modes = Vec::new();
	let mut weather_agree = Vec::new();

	for i in 0..len {
		let vals: Vec<&HourlyPoint> = hour_values(models, i).collect();
		if vals.is_empty() {
			modes.push(None);
			continue;
		}
		let n = vals.len() as f32;

		// Precipitation: share of models predicting rain this hour.
		let rain = vals.iter().filter(|p| p.precipitation >= precip_threshold).count() as f32;
		let share = rain / n;
		rain_shares.push(share);
		precip_agree.push(share.max(1.0 - share));

		// Wind direction: resultant length of unit vectors.
		let (mut sx, mut sy) = (0.0_f32, 0.0_f32);
		for p in &vals {
			let rad = p.wind_direction.to_radians();
			sx += rad.cos();
			sy += rad.sin();
		}
		wind_agree.push(((sx / n).powi(2) + (sy / n).powi(2)).sqrt().clamp(0.0, 1.0));

		// Weather code: most common code this hour (ties -> lowest code).
		let mut counts: BTreeMap<u8, usize> = BTreeMap::new();
		for p in &vals {
			*counts.entry(p.weather_code).or_default() += 1;
		}
		let (mode_code, mode_count) = counts
			.iter()
			.fold((0u8, 0usize), |best, (&code, &c)| if c > best.1 { (code, c) } else { best });
		modes.push(Some(mode_code));
		weather_agree.push(mode_count as f32 / n);
	}

	let temperature = scalar_consensus(models, |p| p.temperature, tol.temperature);
	let wind_speed = scalar_consensus(models, |p| p.wind_speed, tol.wind_speed);

	let precip = if rain_shares.is_empty() {
		None
	} else {
		Some(PrecipConsensus {
			rain_fraction: mean(&rain_shares),
			agreement: mean(&precip_agree),
		})
	};
	let wind = if wind_agree.is_empty() {
		None
	} else {
		Some(WindConsensus {
			agreement: mean(&wind_agree),
		})
	};
	let weather = if weather_agree.is_empty() {
		None
	} else {
		Some(WeatherConsensus {
			modes,
			agreement: mean(&weather_agree),
		})
	};

	let agreements: Vec<f32> = [
		temperature.as_ref().map(|v| v.agreement),
		wind_speed.as_ref().map(|v| v.agreement),
		precip.as_ref().map(|v| v.agreement),
		wind.as_ref().map(|v| v.agreement),
		weather.as_ref().map(|v| v.agreement),
	]
	.into_iter()
	.flatten()
	.collect();

	let (overall, level) = if agreements.is_empty() {
		(0.0, ConsensusLevel::Na)
	} else {
		let o = mean(&agreements);
		(o, ConsensusLevel::from_agreement(o))
	};

	Consensus {
		temperature,
		wind_speed,
		precip,
		wind,
		weather,
		overall,
		level,
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use chrono::NaiveDate;

	fn pt(temp: f32, wind: f32, precip: f32, code: u8, dir: f32) -> HourlyPoint {
		let time = NaiveDate::from_ymd_opt(2025, 1, 1)
			.unwrap()
			.and_hms_opt(0, 0, 0)
			.unwrap();
		HourlyPoint {
			time,
			temperature: temp,
			apparent_temperature: temp,
			precipitation: precip,
			precipitation_probability: 0,
			weather_code: code,
			cloud_cover: None,
			wind_speed: wind,
			wind_direction: dir,
			uv_index: None,
			is_day: true,
		}
	}

	fn series(name: &str, pts: Vec<HourlyPoint>) -> ModelSeries {
		ModelSeries {
			name: name.into(),
			points: pts.into_iter().map(Some).collect(),
		}
	}

	#[test]
	fn median_odd_and_even() {
		assert_eq!(median(&mut [3.0, 1.0, 2.0]), 2.0);
		assert_eq!(median(&mut [4.0, 1.0, 2.0, 3.0]), 2.5);
	}

	#[test]
	fn temperature_agreement_from_range() {
		let tol = ConsensusTolerance::default();
		let models = [
			series("a", vec![pt(20.0, 5.0, 0.0, 0, 0.0)]),
			series("b", vec![pt(21.0, 5.0, 0.0, 0, 0.0)]),
		];
		let c = consensus(&models, &tol, 0.2, 2);
		let t = c.temperature.unwrap();
		assert!((t.agreement - 0.8).abs() < 1e-5); // range 1 / tol 5 -> 0.8
		assert_eq!(t.median, vec![Some(20.5)]);
	}

	#[test]
	fn too_few_models_is_na() {
		let tol = ConsensusTolerance::default();
		let c = consensus(&[series("a", vec![pt(20.0, 5.0, 0.0, 0, 0.0)])], &tol, 0.2, 2);
		assert_eq!(c.level, ConsensusLevel::Na);
	}

	#[test]
	fn precip_split_gives_half_agreement() {
		let tol = ConsensusTolerance::default();
		let models = [
			series("a", vec![pt(20.0, 5.0, 2.0, 61, 0.0)]),
			series("b", vec![pt(20.0, 5.0, 1.0, 61, 0.0)]),
			series("c", vec![pt(20.0, 5.0, 0.0, 0, 0.0)]),
			series("d", vec![pt(20.0, 5.0, 0.0, 0, 0.0)]),
		];
		let p = consensus(&models, &tol, 0.2, 2).precip.unwrap();
		assert!((p.agreement - 0.5).abs() < 1e-6);
		assert!((p.rain_fraction - 0.5).abs() < 1e-6);
	}

	#[test]
	fn unanimous_wind_direction_is_one() {
		let tol = ConsensusTolerance::default();
		let models = [
			series("a", vec![pt(20.0, 5.0, 0.0, 0, 90.0)]),
			series("b", vec![pt(20.0, 5.0, 0.0, 0, 90.0)]),
		];
		let w = consensus(&models, &tol, 0.2, 2).wind.unwrap();
		assert!((w.agreement - 1.0).abs() < 1e-5);
	}
}

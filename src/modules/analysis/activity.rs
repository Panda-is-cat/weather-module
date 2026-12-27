//! Activity window scoring for `wthrr plan`.
//!
//! For each merged [`Segment`] we first apply hard constraints (forbidden
//! weather kinds, daylight requirement), then a soft weighted score over the
//! configured metrics. The score is averaged over the segment's hours and
//! mapped to 0–100; the lowest single-hour score is kept for warnings.

use super::segment::{coalesce, segmentize, Segment};
use super::types::{HourlyPoint, SegmentThresholds, WeatherKind};
use serde::{Deserialize, Serialize};

/// Trapezoidal preference for one metric.
///
/// Score is 1.0 inside `ideal`, falls linearly to 0.0 at the `limit` edges, and
/// is 0.0 outside `limit`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MetricRange {
	pub ideal: [f32; 2],
	pub limit: [f32; 2],
	/// Relative weight; normalized across the activity's metrics.
	pub weight: f32,
}

impl MetricRange {
	pub fn score(&self, value: f32) -> f32 {
		let [lo_i, hi_i] = self.ideal;
		let [lo_l, hi_l] = self.limit;
		if value >= lo_i && value <= hi_i {
			1.0
		} else if value < lo_i {
			if value <= lo_l {
				0.0
			} else {
				(value - lo_l) / (lo_i - lo_l)
			}
		} else if value >= hi_l {
			0.0
		} else {
			(hi_l - value) / (hi_l - hi_i)
		}
	}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Daylight {
	Any,
	/// Needs at least one daytime hour in the segment.
	Day,
	/// Needs at least one night hour in the segment.
	Night,
}

/// An activity definition (built-in or from config).
#[derive(Debug, Clone)]
pub struct Activity {
	pub id: String,
	pub name: String,
	pub icon: Option<String>,
	pub min_duration_h: f32,
	pub forbid: Vec<WeatherKind>,
	pub daylight: Daylight,
	pub temp: Option<MetricRange>,
	pub wind: Option<MetricRange>,
}

/// Per-segment, per-activity result.
#[derive(Debug, Clone)]
pub struct ActivityScore {
	pub activity_id: String,
	/// 0–100 average across the segment's hours. Zero when blocked.
	pub score: f32,
	/// Lowest single-hour score in the segment.
	pub low_score: f32,
	/// Machine-readable reasons (e.g. `forbid:rain`, `needs-day`, `too-short`).
	pub reasons: Vec<&'static str>,
	/// A hard constraint failed; the activity is not recommended here.
	pub blocked: bool,
}

impl ActivityScore {
	/// 0–5 star rating for display.
	pub fn stars(&self) -> u8 {
		if self.blocked {
			return 0;
		}
		match self.score as u8 {
			0..=19 => 1,
			20..=39 => 2,
			40..=59 => 3,
			60..=79 => 4,
			_ => 5,
		}
	}
}

fn blocked(activity: &Activity, reason: &'static str) -> ActivityScore {
	ActivityScore {
		activity_id: activity.id.clone(),
		score: 0.0,
		low_score: 0.0,
		reasons: vec![reason],
		blocked: true,
	}
}

/// Which per-hour variable a metric reads.
#[derive(Debug, Clone, Copy)]
enum Metric {
	ApparentTemp,
	WindSpeed,
}

impl Metric {
	fn read(self, p: &HourlyPoint) -> f32 {
		match self {
			Metric::ApparentTemp => p.apparent_temperature,
			Metric::WindSpeed => p.wind_speed,
		}
	}
}

/// Score one segment for one activity.
pub fn score_segment(activity: &Activity, segment: &Segment, points: &[HourlyPoint]) -> ActivityScore {
	// Hard constraint 1: forbidden weather kind.
	if activity.forbid.contains(&segment.kind) {
		return blocked(activity, "forbidden-weather");
	}

	// Hard constraint 2: daylight requirement.
	let any_day = segment.hours.iter().any(|&i| points[i].is_day);
	let any_night = segment.hours.iter().any(|&i| !points[i].is_day);
	match activity.daylight {
		Daylight::Day if !any_day => return blocked(activity, "needs-day"),
		Daylight::Night if !any_night => return blocked(activity, "needs-night"),
		_ => {}
	}

	let mut reasons: Vec<&'static str> = Vec::new();
	// Soft constraint: duration. Penalized below rather than blocked.
	let too_short = segment.duration_hours() < f64::from(activity.min_duration_h);
	if too_short {
		reasons.push("too-short");
	}

	// Soft scoring: weighted mean of configured metrics, hour by hour.
	let mut metrics: Vec<(Metric, MetricRange)> = Vec::new();
	if let Some(m) = activity.temp {
		metrics.push((Metric::ApparentTemp, m));
	}
	if let Some(m) = activity.wind {
		metrics.push((Metric::WindSpeed, m));
	}
	let total_weight: f32 = metrics.iter().map(|(_, m)| m.weight).sum();

	let hour_score = |p: &HourlyPoint| -> f32 {
		if metrics.is_empty() || total_weight <= 0.0 {
			return 1.0;
		}
		let weighted: f32 = metrics
			.iter()
			.map(|(metric, m)| m.score(metric.read(p)) * m.weight)
			.sum();
		weighted / total_weight
	};

	let hourly: Vec<f32> = segment.hours.iter().map(|&i| hour_score(&points[i])).collect();
	let n = hourly.len().max(1) as f32;
	let mut avg = hourly.iter().sum::<f32>() / n;
	let low = hourly.iter().cloned().fold(1.0_f32, f32::min);

	if too_short {
		avg *= 0.5;
	}

	ActivityScore {
		activity_id: activity.id.clone(),
		score: (avg * 100.0).clamp(0.0, 100.0),
		low_score: (low * 100.0).clamp(0.0, 100.0),
		reasons,
		blocked: false,
	}
}

/// Segmentize, coalesce, then score every segment against every activity.
pub fn plan(
	points: &[HourlyPoint],
	activities: &[Activity],
	t: &SegmentThresholds,
	min_block_h: f64,
) -> Vec<(Segment, Vec<ActivityScore>)> {
	coalesce(segmentize(points, t), min_block_h)
		.into_iter()
		.map(|seg| {
			let scores = activities
				.iter()
				.map(|a| score_segment(a, &seg, points))
				.collect();
			(seg, scores)
		})
		.collect()
}

/// `[[analysis.activities]]`: adds an activity, or patches or removes a built-in one with the same `id`.
///
/// Only `id` is required. A new activity takes these defaults for anything left out: the id as its name, a minimum
/// duration of one hour, nothing forbidden, daylight at any time, and no metrics.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ActivityConfig {
	pub id: String,
	pub name: Option<String>,
	pub icon: Option<String>,
	pub min_duration_h: Option<f32>,
	pub forbid: Option<Vec<WeatherKind>>,
	pub daylight: Option<Daylight>,
	pub temp: Option<MetricRange>,
	pub wind: Option<MetricRange>,
	/// Remove the built-in activity with this id.
	pub disabled: bool,
}

/// The built-in activities with the configured overrides applied, in order. Invalid settings are errors that
/// name the activity.
pub fn merge_activities(overrides: &[ActivityConfig]) -> anyhow::Result<Vec<Activity>> {
	let mut all = builtin_activities();
	for o in overrides {
		if o.id.is_empty() || !o.id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
			anyhow::bail!("Activity id \"{}\" may only contain letters, digits and underscores.", o.id);
		}
		let existing = all.iter().position(|a| a.id.eq_ignore_ascii_case(&o.id));
		match (existing, o.disabled) {
			(Some(i), true) => {
				all.remove(i);
			}
			(None, true) => {}
			(Some(i), false) => apply_override(&mut all[i], o),
			(None, false) => all.push(new_activity(o)),
		}
	}
	for a in &all {
		validate(a)?;
	}
	Ok(all)
}

fn apply_override(a: &mut Activity, o: &ActivityConfig) {
	if let Some(name) = &o.name {
		a.name.clone_from(name);
	}
	if let Some(icon) = &o.icon {
		a.icon = Some(icon.clone());
	}
	if let Some(min) = o.min_duration_h {
		a.min_duration_h = min;
	}
	if let Some(forbid) = &o.forbid {
		a.forbid.clone_from(forbid);
	}
	if let Some(daylight) = o.daylight {
		a.daylight = daylight;
	}
	if let Some(temp) = o.temp {
		a.temp = Some(temp);
	}
	if let Some(wind) = o.wind {
		a.wind = Some(wind);
	}
}

fn new_activity(o: &ActivityConfig) -> Activity {
	Activity {
		id: o.id.to_ascii_lowercase(),
		name: o.name.clone().unwrap_or_else(|| o.id.clone()),
		icon: o.icon.clone(),
		min_duration_h: o.min_duration_h.unwrap_or(1.0),
		forbid: o.forbid.clone().unwrap_or_default(),
		daylight: o.daylight.unwrap_or(Daylight::Any),
		temp: o.temp,
		wind: o.wind,
	}
}

fn validate(a: &Activity) -> anyhow::Result<()> {
	if !a.min_duration_h.is_finite() || a.min_duration_h < 0.0 {
		anyhow::bail!("Activity \"{}\": min_duration_h must be zero or more.", a.id);
	}
	for (label, range) in [("temp", a.temp), ("wind", a.wind)] {
		if let Some(r) = range {
			let ordered = r.limit[0] <= r.ideal[0] && r.ideal[0] <= r.ideal[1] && r.ideal[1] <= r.limit[1];
			if !ordered || !r.weight.is_finite() || r.weight < 0.0 {
				anyhow::bail!(
					"Activity \"{}\": {label} needs limit[0] <= ideal[0] <= ideal[1] <= limit[1] and a weight of zero or more.",
					a.id
				);
			}
		}
	}
	Ok(())
}

/// The built-in activity library. Users can override or extend it in config.
pub fn builtin_activities() -> Vec<Activity> {
	use WeatherKind::*;
	vec![
		Activity {
			id: "run".into(),
			name: "Run".into(),
			icon: Some("🏃".into()),
			min_duration_h: 1.0,
			forbid: vec![Thunderstorm, Rain, Snow],
			daylight: Daylight::Any,
			temp: Some(MetricRange { ideal: [8.0, 18.0], limit: [-5.0, 30.0], weight: 0.6 }),
			wind: Some(MetricRange { ideal: [0.0, 15.0], limit: [0.0, 35.0], weight: 0.4 }),
		},
		Activity {
			id: "walk".into(),
			name: "Walk".into(),
			icon: Some("🚶".into()),
			min_duration_h: 0.5,
			forbid: vec![Thunderstorm, Snow],
			daylight: Daylight::Any,
			temp: Some(MetricRange { ideal: [10.0, 24.0], limit: [-5.0, 35.0], weight: 0.6 }),
			wind: Some(MetricRange { ideal: [0.0, 20.0], limit: [0.0, 40.0], weight: 0.4 }),
		},
		Activity {
			id: "cycle".into(),
			name: "Cycle".into(),
			icon: Some("🚴".into()),
			min_duration_h: 1.0,
			forbid: vec![Thunderstorm, Snow],
			daylight: Daylight::Any,
			temp: Some(MetricRange { ideal: [10.0, 22.0], limit: [-5.0, 33.0], weight: 0.5 }),
			wind: Some(MetricRange { ideal: [0.0, 18.0], limit: [0.0, 38.0], weight: 0.5 }),
		},
		Activity {
			id: "laundry".into(),
			name: "Laundry drying".into(),
			icon: Some("👕".into()),
			min_duration_h: 3.0,
			forbid: vec![Thunderstorm, Rain, Snow],
			daylight: Daylight::Day,
			temp: Some(MetricRange { ideal: [12.0, 28.0], limit: [0.0, 35.0], weight: 1.0 }),
			wind: None,
		},
		Activity {
			id: "stargaze".into(),
			name: "Stargazing".into(),
			icon: Some("🔭".into()),
			min_duration_h: 1.0,
			forbid: vec![Thunderstorm, Rain, Snow, Fog],
			daylight: Daylight::Night,
			temp: Some(MetricRange { ideal: [5.0, 20.0], limit: [-10.0, 30.0], weight: 1.0 }),
			wind: None,
		},
		Activity {
			id: "indoor".into(),
			name: "Indoor".into(),
			icon: Some("🏠".into()),
			min_duration_h: 0.0,
			forbid: vec![],
			daylight: Daylight::Any,
			temp: None,
			wind: None,
		},
	]
}

#[cfg(test)]
mod tests {
	use super::*;
	use chrono::NaiveDate;

	fn pt(hour: u32, code: u8, apparent: f32, wind: f32, day: bool) -> HourlyPoint {
		let time = NaiveDate::from_ymd_opt(2025, 1, 1)
			.unwrap()
			.and_hms_opt(hour, 0, 0)
			.unwrap();
		HourlyPoint {
			time,
			temperature: apparent - 1.0,
			apparent_temperature: apparent,
			precipitation: 0.0,
			precipitation_probability: 0,
			weather_code: code,
			cloud_cover: None,
			wind_speed: wind,
			wind_direction: 0.0,
			uv_index: None,
			is_day: day,
		}
	}

	fn find<'a>(acts: &'a [Activity], id: &str) -> &'a Activity {
		acts.iter().find(|a| a.id == id).unwrap()
	}

	#[test]
	fn metric_range_inside_ideal_is_one() {
		let m = MetricRange { ideal: [8.0, 18.0], limit: [-5.0, 30.0], weight: 1.0 };
		assert!((m.score(13.0) - 1.0).abs() < 1e-6);
		assert!((m.score(18.0) - 1.0).abs() < 1e-6);
	}

	#[test]
	fn metric_range_falls_to_zero_at_limit() {
		let m = MetricRange { ideal: [8.0, 18.0], limit: [-5.0, 30.0], weight: 1.0 };
		assert!(m.score(30.0).abs() < 1e-6);
		assert!(m.score(-5.0).abs() < 1e-6);
		assert!((m.score(24.0) - 0.5).abs() < 1e-6);
	}

	#[test]
	fn run_blocked_by_rain() {
		let acts = builtin_activities();
		let t = SegmentThresholds::default();
		// Rain code with precipitation 0 would downgrade to overcast, so set precip too.
		let mut pts = vec![pt(8, 61, 20.0, 5.0, true), pt(9, 61, 20.0, 5.0, true)];
		for p in &mut pts {
			p.precipitation = 1.0;
		}
		let segs = segmentize(&pts, &t);
		let s = score_segment(find(&acts, "run"), &segs[0], &pts);
		assert!(s.blocked);
		assert_eq!(s.score, 0.0);
		assert_eq!(s.reasons, vec!["forbidden-weather"]);
	}

	#[test]
	fn run_scores_high_in_mild_weather() {
		let acts = builtin_activities();
		let t = SegmentThresholds::default();
		let pts = vec![pt(8, 0, 15.0, 8.0, true), pt(9, 0, 16.0, 9.0, true)];
		let segs = segmentize(&pts, &t);
		let s = score_segment(find(&acts, "run"), &segs[0], &pts);
		assert!(!s.blocked);
		assert!(s.score > 80.0, "expected high score, got {}", s.score);
	}

	#[test]
	fn stargazing_needs_night() {
		let acts = builtin_activities();
		let t = SegmentThresholds::default();
		let pts = vec![pt(12, 0, 15.0, 3.0, true), pt(13, 0, 15.0, 3.0, true)];
		let segs = segmentize(&pts, &t);
		let s = score_segment(find(&acts, "stargaze"), &segs[0], &pts);
		assert!(s.blocked);
		assert_eq!(s.reasons, vec!["needs-night"]);
	}
}

#[cfg(test)]
mod override_tests {
	use super::*;

	fn cfg(id: &str) -> ActivityConfig {
		ActivityConfig {
			id: id.into(),
			..Default::default()
		}
	}

	#[test]
	fn builtin_can_be_patched() {
		let mut o = cfg("run");
		o.name = Some("Jog".into());
		o.min_duration_h = Some(0.5);
		let all = merge_activities(&[o]).unwrap();
		let run = all.iter().find(|a| a.id == "run").unwrap();
		assert_eq!(run.name, "Jog");
		assert!((run.min_duration_h - 0.5).abs() < 1e-6);
		let original = builtin_activities().into_iter().find(|a| a.id == "run").unwrap();
		assert_eq!(run.forbid, original.forbid);
	}

	#[test]
	fn new_activity_gets_defaults() {
		let mut o = cfg("Kayak");
		o.temp = Some(MetricRange {
			ideal: [15.0, 28.0],
			limit: [5.0, 35.0],
			weight: 1.0,
		});
		let all = merge_activities(&[o]).unwrap();
		let kayak = all.iter().find(|a| a.id == "kayak").unwrap();
		assert_eq!(kayak.name, "Kayak");
		assert_eq!(kayak.daylight, Daylight::Any);
		assert!(kayak.wind.is_none());
	}

	#[test]
	fn disabled_removes_builtin() {
		let mut o = cfg("indoor");
		o.disabled = true;
		let all = merge_activities(&[o]).unwrap();
		assert!(all.iter().all(|a| a.id != "indoor"));
	}

	#[test]
	fn bad_range_is_rejected() {
		let mut o = cfg("bad");
		o.temp = Some(MetricRange {
			ideal: [30.0, 10.0],
			limit: [0.0, 40.0],
			weight: 1.0,
		});
		assert!(merge_activities(&[o]).is_err());
	}

	#[test]
	fn bad_id_is_rejected() {
		assert!(merge_activities(&[cfg("hi there")]).is_err());
	}
}

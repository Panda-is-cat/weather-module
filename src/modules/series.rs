//! Network access for the analysis commands (`plan`, `vs`, `where`, `tui`).
//!
//! Requests are always made in metric units. The analysis thresholds are defined in metric, and the display
//! layer converts to the user's units (see `commands::format`).

use anyhow::{bail, Context, Result};
use chrono::{Duration, NaiveDate, NaiveDateTime, Timelike, Utc};
use reqwest::{Client, Url};
use serde_json::Value;

use crate::modules::analysis::{
	consensus::ModelSeries,
	types::{DailyPoint, HourlyPoint},
};

const FORECAST_URL: &str = "https://api.open-meteo.com/v1/forecast";
const HOURLY_VARS: &str = "temperature_2m,apparent_temperature,precipitation,precipitation_probability,weathercode,\
	windspeed_10m,winddirection_10m,cloudcover,is_day,uv_index";
const DAILY_VARS: &str = "weathercode,temperature_2m_max,temperature_2m_min,apparent_temperature_max,\
	apparent_temperature_min,precipitation_sum,precipitation_probability_max";
const HOUR_FORMAT: &str = "%Y-%m-%dT%H:%M";
const DAY_FORMAT: &str = "%Y-%m-%d";

/// Longest forecast the endpoint serves.
pub const MAX_DAYS: u8 = 16;

/// One place's forecast with every model on the same time axis.
#[derive(Debug, Clone)]
pub struct Fetched {
	pub utc_offset_seconds: i32,
	pub times: Vec<NaiveDateTime>,
	/// One series per requested model. `points` is index-aligned with `times`.
	pub models: Vec<ModelSeries>,
	/// Daily values for the first (primary) model.
	pub daily: Vec<DailyPoint>,
}

/// Fetch hourly and daily data for `models` at the given coordinates.
pub async fn fetch(lat: f64, lon: f64, models: &[String], days: u8) -> Result<Fetched> {
	let params: Vec<(&str, String)> = vec![
		("latitude", lat.to_string()),
		("longitude", lon.to_string()),
		("hourly", HOURLY_VARS.to_string()),
		("daily", DAILY_VARS.to_string()),
		("models", models.join(",")),
		("forecast_days", days.clamp(1, MAX_DAYS).to_string()),
		("timezone", "auto".to_string()),
		("temperature_unit", "celsius".to_string()),
		("windspeed_unit", "kmh".to_string()),
		("precipitation_unit", "mm".to_string()),
	];
	let url = Url::parse_with_params(FORECAST_URL, &params).context("Could not build the forecast URL.")?;

	let client = Client::builder().user_agent("wthrr-the-weathercrab").build()?;
	let res = client.get(url).send().await.context("Forecast request failed.")?;
	let status = res.status();
	let body: Value = res.json().await.context("Forecast response was not valid JSON.")?;

	if !status.is_success() {
		let reason = body.get("reason").and_then(Value::as_str).unwrap_or("unknown error");
		bail!("Forecast request failed: {reason}");
	}

	parse(&body, models)
}

/// Turn an Open-Meteo response into [`Fetched`]. Pure, so it can be tested without the network.
pub fn parse(body: &Value, models: &[String]) -> Result<Fetched> {
	let utc_offset_seconds = body.get("utc_offset_seconds").and_then(Value::as_i64).unwrap_or(0) as i32;
	let hourly = body.get("hourly").context("Forecast has no hourly data.")?;
	let times = parse_times(hourly.get("time"))?;

	let model_series = models
		.iter()
		.map(|name| ModelSeries {
			name: name.clone(),
			points: hourly_points(hourly, &times, name),
		})
		.collect();

	let daily = match body.get("daily") {
		Some(daily) => parse_daily(daily, models.first().map(String::as_str))?,
		None => Vec::new(),
	};

	Ok(Fetched {
		utc_offset_seconds,
		times,
		models: model_series,
		daily,
	})
}

impl Fetched {
	/// Current local time at the place, from the UTC offset Open-Meteo reports for it.
	pub fn now_local(&self) -> NaiveDateTime {
		Utc::now().naive_utc() + Duration::seconds(i64::from(self.utc_offset_seconds))
	}

	/// Index of the first hour at or after the start of the hour containing `now`.
	fn window_start(&self, now: NaiveDateTime) -> usize {
		let hour = now.date().and_hms_opt(now.hour(), 0, 0).unwrap_or(now);
		self.times.iter().position(|&t| t >= hour).unwrap_or(self.times.len())
	}

	/// Hourly points from `now` on, for the primary model. Hours the model did not report are skipped.
	pub fn primary_from(&self, now: NaiveDateTime) -> Vec<HourlyPoint> {
		let start = self.window_start(now);
		self.models.first().map_or_else(Vec::new, |m| {
			m.points[start..].iter().flatten().cloned().collect()
		})
	}

	/// Every model cut to the same window, for model agreement.
	pub fn models_from(&self, now: NaiveDateTime) -> Vec<ModelSeries> {
		let start = self.window_start(now);
		self.models
			.iter()
			.map(|m| ModelSeries {
				name: m.name.clone(),
				points: m.points[start..].to_vec(),
			})
			.collect()
	}
}

/// Values of `var` as reported for `model`. Open-Meteo suffixes names when several models are requested
/// (`temperature_2m_icon_seamless`) and uses the bare name otherwise.
const ARCHIVE_URL: &str = "https://archive-api.open-meteo.com/v1/archive";
const ARCHIVE_DAILY_VARS: &str = "temperature_2m_max,temperature_2m_min,apparent_temperature_max,apparent_temperature_min,precipitation_sum";

/// Observed daily values from the Open-Meteo archive for `start..=end`, in metric units.
pub async fn fetch_archive(lat: f64, lon: f64, start: NaiveDate, end: NaiveDate) -> Result<Vec<DailyPoint>> {
	let params: Vec<(&str, String)> = vec![
		("latitude", lat.to_string()),
		("longitude", lon.to_string()),
		("start_date", start.format(DAY_FORMAT).to_string()),
		("end_date", end.format(DAY_FORMAT).to_string()),
		("daily", ARCHIVE_DAILY_VARS.to_string()),
		("timezone", "auto".to_string()),
	];
	let url = Url::parse_with_params(ARCHIVE_URL, &params).context("Could not build the archive URL.")?;

	let client = Client::builder().user_agent("wthrr-the-weathercrab").build()?;
	let res = client.get(url).send().await.context("Archive request failed.")?;
	let status = res.status();
	let body: Value = res.json().await.context("Archive response was not valid JSON.")?;

	if !status.is_success() {
		let reason = body.get("reason").and_then(Value::as_str).unwrap_or("unknown error");
		bail!("Archive request failed: {reason}");
	}

	let daily = body.get("daily").context("Archive has no daily data.")?;
	parse_daily(daily, None)
}

fn column<'a>(obj: &'a Value, var: &str, model: &str) -> &'a [Value] {
	obj.get(format!("{var}_{model}").as_str())
		.or_else(|| obj.get(var))
		.and_then(Value::as_array)
		.map(Vec::as_slice)
		.unwrap_or(&[])
}

fn numbers(values: &[Value]) -> Vec<Option<f64>> {
	values.iter().map(Value::as_f64).collect()
}

fn at(values: &[Option<f64>], i: usize) -> Option<f64> {
	values.get(i).copied().flatten()
}

fn parse_times(value: Option<&Value>) -> Result<Vec<NaiveDateTime>> {
	let raw = value.and_then(Value::as_array).context("Forecast has no time axis.")?;
	raw.iter()
		.map(|v| -> Result<NaiveDateTime> {
			let text = v.as_str().context("Forecast time is not a string.")?;
			NaiveDateTime::parse_from_str(text, HOUR_FORMAT).with_context(|| format!("Unexpected time \"{text}\"."))
		})
		.collect()
}

fn parse_dates(value: Option<&Value>) -> Result<Vec<NaiveDate>> {
	let raw = value.and_then(Value::as_array).context("Forecast has no daily time axis.")?;
	raw.iter()
		.map(|v| -> Result<NaiveDate> {
			let text = v.as_str().context("Daily time is not a string.")?;
			NaiveDate::parse_from_str(text, DAY_FORMAT).with_context(|| format!("Unexpected date \"{text}\"."))
		})
		.collect()
}

fn hourly_points(hourly: &Value, times: &[NaiveDateTime], model: &str) -> Vec<Option<HourlyPoint>> {
	let temp = numbers(column(hourly, "temperature_2m", model));
	let apparent = numbers(column(hourly, "apparent_temperature", model));
	let precip = numbers(column(hourly, "precipitation", model));
	let prob = numbers(column(hourly, "precipitation_probability", model));
	let code = numbers(column(hourly, "weathercode", model));
	let wind = numbers(column(hourly, "windspeed_10m", model));
	let wind_dir = numbers(column(hourly, "winddirection_10m", model));
	let cloud = numbers(column(hourly, "cloudcover", model));
	let is_day = numbers(column(hourly, "is_day", model));
	let uv = numbers(column(hourly, "uv_index", model));

	times
		.iter()
		.enumerate()
		.map(|(i, &time)| -> Option<HourlyPoint> {
			Some(HourlyPoint {
				time,
				temperature: at(&temp, i)? as f32,
				apparent_temperature: at(&apparent, i)? as f32,
				precipitation: at(&precip, i)? as f32,
				precipitation_probability: at(&prob, i).unwrap_or(0.0) as u8,
				weather_code: at(&code, i)? as u8,
				cloud_cover: at(&cloud, i).map(|v| v as f32),
				wind_speed: at(&wind, i)? as f32,
				wind_direction: at(&wind_dir, i)? as f32,
				uv_index: at(&uv, i).map(|v| v as f32),
				is_day: at(&is_day, i).map_or(true, |v| v > 0.5),
			})
		})
		.collect()
}

pub fn parse_daily(daily: &Value, model: Option<&str>) -> Result<Vec<DailyPoint>> {
	let model = model.unwrap_or("");
	let dates = parse_dates(daily.get("time"))?;
	let tmax = numbers(column(daily, "temperature_2m_max", model));
	let tmin = numbers(column(daily, "temperature_2m_min", model));
	let amax = numbers(column(daily, "apparent_temperature_max", model));
	let amin = numbers(column(daily, "apparent_temperature_min", model));
	let rain = numbers(column(daily, "precipitation_sum", model));
	let prob = numbers(column(daily, "precipitation_probability_max", model));
	let code = numbers(column(daily, "weathercode", model));

	let mut out = Vec::with_capacity(dates.len());
	for (i, &date) in dates.iter().enumerate() {
		let temperature_max = at(&tmax, i).context("Daily maximum temperature is missing.")? as f32;
		let temperature_min = at(&tmin, i).context("Daily minimum temperature is missing.")? as f32;
		out.push(DailyPoint {
			date,
			temperature_max,
			temperature_min,
			apparent_max: at(&amax, i).map_or(temperature_max, |v| v as f32),
			apparent_min: at(&amin, i).map_or(temperature_min, |v| v as f32),
			precipitation_sum: at(&rain, i).unwrap_or(0.0) as f32,
			precipitation_probability_max: at(&prob, i).unwrap_or(0.0) as u8,
			weather_code: at(&code, i).unwrap_or(0.0) as u8,
		});
	}
	Ok(out)
}

#[cfg(test)]
mod tests {
	use super::*;
	use serde_json::json;

	fn body() -> Value {
		json!({
			"utc_offset_seconds": 3600,
			"hourly": {
				"time": ["2026-12-27T00:00", "2026-12-27T01:00", "2026-12-27T02:00"],
				"temperature_2m_best_match": [10.0, 11.0, null],
				"temperature_2m_icon_seamless": [12.0, 13.0, 14.0],
				"apparent_temperature_best_match": [9.0, 10.0, 11.0],
				"apparent_temperature_icon_seamless": [9.0, 10.0, 11.0],
				"precipitation_best_match": [0.0, 0.0, 0.0],
				"precipitation_icon_seamless": [0.0, 0.0, 0.0],
				"weathercode_best_match": [0, 1, 2],
				"weathercode_icon_seamless": [0, 1, 2],
				"windspeed_10m_best_match": [5.0, 6.0, 7.0],
				"windspeed_10m_icon_seamless": [5.0, 6.0, 7.0],
				"winddirection_10m_best_match": [90.0, 90.0, 90.0],
				"winddirection_10m_icon_seamless": [90.0, 90.0, 90.0],
				"is_day": [0, 0, 1]
			},
			"daily": {
				"time": ["2026-12-27"],
				"temperature_2m_max": [12.0],
				"temperature_2m_min": [3.0]
			}
		})
	}

	fn models() -> Vec<String> {
		vec!["best_match".to_string(), "icon_seamless".to_string()]
	}

	#[test]
	fn missing_model_value_leaves_a_gap_for_that_model_only() {
		let fetched = parse(&body(), &models()).unwrap();
		assert_eq!(fetched.models.len(), 2);
		assert!(fetched.models[0].points[2].is_none());
		assert!(fetched.models[1].points[2].is_some());
		assert_eq!(fetched.models[1].points[0].as_ref().unwrap().temperature, 12.0);
	}

	#[test]
	fn primary_window_starts_at_current_hour_and_skips_gaps() {
		let fetched = parse(&body(), &models()).unwrap();
		let now = NaiveDate::from_ymd_opt(2026, 12, 27).unwrap().and_hms_opt(1, 30, 0).unwrap();
		let points = fetched.primary_from(now);
		// Hour 02:00 is missing for the primary model, so only 01:00 remains.
		assert_eq!(points.len(), 1);
		assert_eq!(points[0].time.hour(), 1);
		assert!(!points[0].is_day);
	}

	#[test]
	fn models_are_cut_to_the_same_window() {
		let fetched = parse(&body(), &models()).unwrap();
		let now = NaiveDate::from_ymd_opt(2026, 12, 27).unwrap().and_hms_opt(1, 30, 0).unwrap();
		let series = fetched.models_from(now);
		assert!(series.iter().all(|s| s.points.len() == 2));
	}

	#[test]
	fn daily_uses_plain_names_as_fallback() {
		let fetched = parse(&body(), &models()).unwrap();
		assert_eq!(fetched.daily.len(), 1);
		assert_eq!(fetched.daily[0].temperature_max, 12.0);
		// Apparent temperature was not returned, so it falls back to the air temperature.
		assert_eq!(fetched.daily[0].apparent_max, 12.0);
	}

	#[test]
	fn api_error_reason_is_reported() {
		let err = parse(&json!({ "error": true }), &models()).unwrap_err();
		assert!(err.to_string().contains("hourly"));
	}
}

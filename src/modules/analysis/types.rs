//! Domain types shared across the analysis layer.
//!
//! The analysis layer is intentionally UI- and network-free: it consumes plain
//! data ([`HourlyPoint`], [`DailyPoint`]) and produces plain data
//! ([`Segment`], [`ActivityScore`], [`Consensus`]). Renderers (CLI / TUI / JSON /
//! HTTP) translate that into output.

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

/// Primary weather classification for a single hour.
///
/// Ordering is significant: it mirrors the precedence used during segmentation
/// (thunderstorm outranks snow, which outranks rain, …). See [`segment`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WeatherKind {
	Thunderstorm,
	Snow,
	Rain,
	Fog,
	Clear,
	Cloudy,
	Overcast,
}

impl WeatherKind {
	/// Classify a WMO weather code (Open-Meteo `weathercode`).
	///
	/// Codes follow the WMO interpretation used by Open-Meteo:
	/// 0 clear, 1 mainly clear, 2 partly cloudy, 3 overcast, 45/48 fog,
	/// 51–67 drizzle/rain, 71–77 snow, 80–82 rain showers, 85–86 snow showers,
	/// 95–99 thunderstorm (95/96/99 carry hail).
	pub fn from_code(code: u8) -> Self {
		match code {
			95..=99 => WeatherKind::Thunderstorm,
			71..=77 | 85..=86 => WeatherKind::Snow,
			51..=67 | 80..=82 => WeatherKind::Rain,
			45 | 48 => WeatherKind::Fog,
			3 => WeatherKind::Overcast,
			2 => WeatherKind::Cloudy,
			_ => WeatherKind::Clear, // 0, 1 and anything unexpected
		}
	}

	/// Human label for the kind (language-independent key; localized at render).
	pub fn label(&self) -> &'static str {
		match self {
			WeatherKind::Thunderstorm => "thunderstorm",
			WeatherKind::Snow => "snow",
			WeatherKind::Rain => "rain",
			WeatherKind::Fog => "fog",
			WeatherKind::Clear => "clear",
			WeatherKind::Cloudy => "cloudy",
			WeatherKind::Overcast => "overcast",
		}
	}
}

/// Extra attributes attached to an hour (independent of the primary kind).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HourTag {
	Hot,
	Cold,
	Windy,
	StrongUv,
	Night,
}

/// One hour of observations. All fields optional except `time` so partial data
/// (e.g. a model that omits a variable) degrades gracefully.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HourlyPoint {
	pub time: NaiveDateTime,
	pub temperature: f32,
	pub apparent_temperature: f32,
	pub precipitation: f32,
	pub precipitation_probability: u8,
	pub weather_code: u8,
	pub cloud_cover: Option<f32>,
	pub wind_speed: f32,
	pub wind_direction: f32,
	pub uv_index: Option<f32>,
	pub is_day: bool,
}

impl HourlyPoint {
	pub fn kind(&self) -> WeatherKind {
		WeatherKind::from_code(self.weather_code)
	}

	/// Threshold-based tags for this hour. Thresholds come from config so the
	/// user can retune "hot"/"cold"/"windy"/"uv" to their own climate.
	pub fn tags(&self, t: &SegmentThresholds) -> Vec<HourTag> {
		let mut tags = Vec::new();
		if self.apparent_temperature >= t.hot_apparent {
			tags.push(HourTag::Hot);
		}
		if self.apparent_temperature <= t.cold_apparent {
			tags.push(HourTag::Cold);
		}
		if self.wind_speed >= t.windy_speed {
			tags.push(HourTag::Windy);
		}
		if self.uv_index.map_or(false, |uv| uv >= t.strong_uv) {
			tags.push(HourTag::StrongUv);
		}
		if !self.is_day {
			tags.push(HourTag::Night);
		}
		tags
	}
}

/// One day of observations (used by `vs`, `where`, `climate`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DailyPoint {
	pub date: chrono::NaiveDate,
	pub temperature_max: f32,
	pub temperature_min: f32,
	pub apparent_max: f32,
	pub apparent_min: f32,
	pub precipitation_sum: f32,
	pub precipitation_probability_max: u8,
	pub weather_code: u8,
}

/// Tunable thresholds for segmentation and tagging. Every value is configurable
/// (see `[analysis.thresholds]` in the TOML config).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SegmentThresholds {
	pub hot_apparent: f32,
	pub cold_apparent: f32,
	pub windy_speed: f32,
	pub strong_uv: f32,
	/// Cloud cover (%) below which a non-precip hour is "clear".
	pub clear_cloud: f32,
	/// Cloud cover (%) at/above which a non-precip hour is "overcast".
	pub overcast_cloud: f32,
	/// Precipitation (mm/h) at/above which a precip hour is "rain"/"snow".
	pub precip_min: f32,
}

impl Default for SegmentThresholds {
	fn default() -> Self {
		Self {
			hot_apparent: 32.0,
			cold_apparent: 5.0,
			windy_speed: 30.0,
			strong_uv: 6.0,
			clear_cloud: 30.0,
			overcast_cloud: 80.0,
			precip_min: 0.2,
		}
	}
}

/// Where a daily series came from. Renderers must label output with this so an
/// observed value is never presented as a forecast, or a normal as a day's data.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SeriesKind {
	Observed,
	Forecast,
	/// Climatological normal built from `years` years of observations.
	Normal { years: usize },
}

/// A labelled daily series for one place and period. Input to `vs`, `where` and `climate`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DailySeries {
	pub location: String,
	pub start: chrono::NaiveDate,
	pub end: chrono::NaiveDate,
	pub kind: SeriesKind,
	pub days: Vec<DailyPoint>,
}

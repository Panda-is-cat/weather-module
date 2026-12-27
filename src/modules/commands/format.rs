//! Text formatting for the analysis commands. Analysis works in metric; these helpers convert to the user's units
//! and take their words from `text::Text`.

use chrono::{Datelike, NaiveDate, NaiveDateTime, Timelike};

use crate::modules::{
	analysis::{
		activity::ActivityScore,
		types::{DailyPoint, HourTag, WeatherKind},
	},
	units::{Precipitation, Speed, Temperature, Time, Units},
};

use super::text::{fill, Text};

/// Temperature given in °C.
pub fn temp(celsius: f32, unit: Temperature) -> String {
	match unit {
		Temperature::celsius => format!("{celsius:.0}°C"),
		Temperature::fahrenheit => format!("{:.0}°F", celsius * 9.0 / 5.0 + 32.0),
	}
}

/// A temperature difference given in °C. Signed, so a warm anomaly reads `+1.2°C`.
pub fn delta(celsius: f32, unit: Temperature) -> String {
	match unit {
		Temperature::celsius => format!("{celsius:+.1}°C"),
		Temperature::fahrenheit => format!("{:+.1}°F", celsius * 9.0 / 5.0),
	}
}

/// Wind speed given in km/h.
pub fn speed(kmh: f32, unit: Speed) -> String {
	match unit {
		Speed::kmh => format!("{kmh:.0} km/h"),
		Speed::mph => format!("{:.0} mph", kmh * 0.621_371),
		Speed::knots => format!("{:.0} kn", kmh * 0.539_957),
		Speed::ms => format!("{:.1} m/s", kmh / 3.6),
	}
}

/// Precipitation given in mm.
pub fn precip(mm: f32, unit: Precipitation) -> String {
	match unit {
		Precipitation::inch => format!("{:.2} in", mm / 25.4),
		Precipitation::mm | Precipitation::probability => format!("{mm:.1} mm"),
	}
}

pub fn clock(t: NaiveDateTime, unit: Time) -> String {
	let hour = t.hour();
	match unit {
		Time::military => format!("{hour:02}:{:02}", t.minute()),
		Time::am_pm => {
			let h12 = match hour % 12 {
				0 => 12,
				h => h,
			};
			format!("{h12}:{:02}{}", t.minute(), if hour < 12 { "am" } else { "pm" })
		}
	}
}

/// "Sun 27 Dec", or the localised equivalent.
pub fn date(t: &Text, d: NaiveDate) -> String {
	let weekday = t.weekdays[d.weekday().num_days_from_monday() as usize];
	let month = t.months[d.month0() as usize];
	format!("{weekday} {} {month}", d.day())
}

/// "Sun 27 Dec 14:00-17:00".
pub fn span(t: &Text, start: NaiveDateTime, end: NaiveDateTime, unit: Time) -> String {
	format!("{} {}-{}", date(t, start.date()), clock(start, unit), clock(end, unit))
}

pub fn kind(t: &Text, k: WeatherKind) -> &'static str {
	match k {
		WeatherKind::Thunderstorm => t.kind_thunderstorm,
		WeatherKind::Snow => t.kind_snow,
		WeatherKind::Rain => t.kind_rain,
		WeatherKind::Fog => t.kind_fog,
		WeatherKind::Clear => t.kind_clear,
		WeatherKind::Cloudy => t.kind_cloudy,
		WeatherKind::Overcast => t.kind_overcast,
	}
}

pub fn tag(t: &Text, hour_tag: HourTag) -> &'static str {
	match hour_tag {
		HourTag::Hot => t.tag_hot,
		HourTag::Cold => t.tag_cold,
		HourTag::Windy => t.tag_windy,
		HourTag::StrongUv => t.tag_strong_uv,
		HourTag::Night => t.tag_night,
	}
}

/// "[hot, windy]", or an empty string when there are no tags.
pub fn tags(t: &Text, hour_tags: &[HourTag]) -> String {
	if hour_tags.is_empty() {
		String::new()
	} else {
		format!("[{}]", hour_tags.iter().map(|x| tag(t, *x)).collect::<Vec<_>>().join(", "))
	}
}

/// Five-star bar.
pub fn stars(n: u8) -> String {
	let n = usize::from(n.min(5));
	format!("{}{}", "★".repeat(n), "☆".repeat(5 - n))
}

/// Human text for the machine-readable block reasons from the analysis layer.
pub fn reason(t: &Text, r: &str) -> String {
	match r {
		"forbidden-weather" => t.reason_forbidden.to_string(),
		"needs-day" => t.reason_needs_day.to_string(),
		"needs-night" => t.reason_needs_night.to_string(),
		"too-short" => t.reason_too_short.to_string(),
		other => other.to_string(),
	}
}

/// "82/100  ★★★★☆", or "blocked: weather not suitable".
pub fn score(t: &Text, s: &ActivityScore) -> String {
	if s.blocked {
		let reasons: Vec<String> = s.reasons.iter().map(|r| reason(t, r)).collect();
		fill(t.reason_blocked, &[reasons.join(", ").as_str()])
	} else {
		format!("{:>3}/100  {}", s.score.round() as u8, stars(s.stars()))
	}
}

/// "12°C / 3°C  1.2 mm  Rain".
pub fn day_line(t: &Text, day: &DailyPoint, units: Units) -> String {
	format!(
		"{} / {}  {}  {}",
		temp(day.temperature_max, units.temperature),
		temp(day.temperature_min, units.temperature),
		precip(day.precipitation_sum, units.precipitation),
		kind(t, WeatherKind::from_code(day.weather_code)),
	)
}

#[cfg(test)]
mod tests {
	use super::super::text::{EN, ZH};
	use super::*;

	fn at(hour: u32, minute: u32) -> NaiveDateTime {
		NaiveDate::from_ymd_opt(2026, 12, 27).unwrap().and_hms_opt(hour, minute, 0).unwrap()
	}

	#[test]
	fn temperature_converts() {
		assert_eq!(temp(20.0, Temperature::celsius), "20°C");
		assert_eq!(temp(20.0, Temperature::fahrenheit), "68°F");
	}

	#[test]
	fn deltas_are_signed() {
		assert_eq!(delta(1.5, Temperature::celsius), "+1.5°C");
		assert_eq!(delta(-1.0, Temperature::celsius), "-1.0°C");
		assert_eq!(delta(1.0, Temperature::fahrenheit), "+1.8°F");
	}

	#[test]
	fn clock_respects_time_format() {
		assert_eq!(clock(at(14, 5), Time::military), "14:05");
		assert_eq!(clock(at(14, 5), Time::am_pm), "2:05pm");
	}

	#[test]
	fn dates_follow_the_language() {
		let day = NaiveDate::from_ymd_opt(2026, 12, 27).unwrap();
		assert_eq!(date(&EN, day), "Sun 27 Dec");
		assert_eq!(date(&ZH, day), "周日 27 12月");
	}

	#[test]
	fn kinds_and_tags_follow_the_language() {
		assert_eq!(kind(&ZH, WeatherKind::Rain), "雨");
		assert_eq!(tags(&EN, &[HourTag::Hot, HourTag::Windy]), "[hot, windy]");
		assert_eq!(tags(&EN, &[]), "");
	}

	#[test]
	fn stars_clamp_to_five() {
		assert_eq!(stars(9), "★★★★★");
		assert_eq!(stars(0), "☆☆☆☆☆");
	}
}

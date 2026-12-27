//! Text formatting for the analysis commands. Analysis works in metric; these helpers convert to the user's units.
//! Labels are English for now. Localising them belongs to the i18n phase.

use chrono::{Datelike, NaiveDate, NaiveDateTime, Timelike};

use crate::modules::{
	analysis::{
		activity::ActivityScore,
		types::{DailyPoint, HourTag, WeatherKind},
	},
	units::{Precipitation, Speed, Temperature, Time, Units},
};

const WEEKDAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
const MONTHS: [&str; 12] = [
	"Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// Temperature given in °C.
pub fn temp(celsius: f32, unit: Temperature) -> String {
	match unit {
		Temperature::celsius => format!("{celsius:.0}°C"),
		Temperature::fahrenheit => format!("{:.0}°F", celsius * 9.0 / 5.0 + 32.0),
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

/// "Sun 27 Dec".
pub fn date(d: NaiveDate) -> String {
	format!(
		"{} {} {}",
		WEEKDAYS[d.weekday().num_days_from_monday() as usize],
		d.day(),
		MONTHS[d.month0() as usize]
	)
}

/// "Sun 27 Dec 14:00-17:00".
pub fn span(start: NaiveDateTime, end: NaiveDateTime, unit: Time) -> String {
	format!("{} {}-{}", date(start.date()), clock(start, unit), clock(end, unit))
}

pub fn kind(k: WeatherKind) -> &'static str {
	match k {
		WeatherKind::Thunderstorm => "Thunderstorm",
		WeatherKind::Snow => "Snow",
		WeatherKind::Rain => "Rain",
		WeatherKind::Fog => "Fog",
		WeatherKind::Clear => "Clear",
		WeatherKind::Cloudy => "Cloudy",
		WeatherKind::Overcast => "Overcast",
	}
}

pub fn tag(t: HourTag) -> &'static str {
	match t {
		HourTag::Hot => "hot",
		HourTag::Cold => "cold",
		HourTag::Windy => "windy",
		HourTag::StrongUv => "strong UV",
		HourTag::Night => "night",
	}
}

/// "[hot, windy]", or an empty string when there are no tags.
pub fn tags(tags: &[HourTag]) -> String {
	if tags.is_empty() {
		String::new()
	} else {
		format!("[{}]", tags.iter().map(|t| tag(*t)).collect::<Vec<_>>().join(", "))
	}
}

/// Five-star bar.
pub fn stars(n: u8) -> String {
	let n = usize::from(n.min(5));
	format!("{}{}", "★".repeat(n), "☆".repeat(5 - n))
}

/// Human text for the machine-readable block reasons from the analysis layer.
pub fn reason(r: &str) -> String {
	match r {
		"forbidden-weather" => "weather not suitable".to_string(),
		"needs-day" => "daylight only".to_string(),
		"needs-night" => "night only".to_string(),
		"too-short" => "window too short".to_string(),
		other => other.to_string(),
	}
}

/// "82/100  ★★★★☆", or "blocked: weather not suitable".
pub fn score(s: &ActivityScore) -> String {
	if s.blocked {
		let reasons: Vec<String> = s.reasons.iter().map(|r| reason(r)).collect();
		format!("blocked: {}", reasons.join(", "))
	} else {
		format!("{:>3}/100  {}", s.score.round() as u8, stars(s.stars()))
	}
}

/// "12°C / 3°C  1.2 mm  Rain".
pub fn day_line(day: &DailyPoint, units: Units) -> String {
	format!(
		"{} / {}  {}  {}",
		temp(day.temperature_max, units.temperature),
		temp(day.temperature_min, units.temperature),
		precip(day.precipitation_sum, units.precipitation),
		kind(WeatherKind::from_code(day.weather_code)),
	)
}

#[cfg(test)]
mod tests {
	use super::*;
	use chrono::NaiveDate;

	fn at(hour: u32) -> NaiveDateTime {
		NaiveDate::from_ymd_opt(2026, 12, 27).unwrap().and_hms_opt(hour, 0, 0).unwrap()
	}

	#[test]
	fn temperature_converts() {
		assert_eq!(temp(0.0, Temperature::celsius), "0°C");
		assert_eq!(temp(100.0, Temperature::fahrenheit), "212°F");
	}

	#[test]
	fn clock_respects_time_format() {
		assert_eq!(clock(at(14), Time::military), "14:00");
		assert_eq!(clock(at(14), Time::am_pm), "2:00pm");
		assert_eq!(clock(at(0), Time::am_pm), "12:00am");
	}

	#[test]
	fn span_has_weekday_and_date() {
		assert_eq!(span(at(14), at(17), Time::military), "Sun 27 Dec 14:00-17:00");
	}

	#[test]
	fn stars_clamp_to_five() {
		assert_eq!(stars(3), "★★★☆☆");
		assert_eq!(stars(9), "★★★★★");
	}

	#[test]
	fn tags_render_empty_and_list() {
		assert_eq!(tags(&[]), "");
		assert_eq!(tags(&[HourTag::Hot, HourTag::Windy]), "[hot, windy]");
	}
}

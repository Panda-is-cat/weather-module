//! Display strings for the analysis subcommands.
//!
//! English is the reference. Simplified Chinese is included too, and any `zh*` language uses it. Other languages
//! fall back to English. To add one, add another `Text` value and select it in [`for_language`].
//!
//! `{}` marks a placeholder. [`fill`] replaces them in order.

#[allow(dead_code)]
pub struct Text {
	pub weekdays: [&'static str; 7],
	pub months: [&'static str; 12],

	pub kind_thunderstorm: &'static str,
	pub kind_snow: &'static str,
	pub kind_rain: &'static str,
	pub kind_fog: &'static str,
	pub kind_clear: &'static str,
	pub kind_cloudy: &'static str,
	pub kind_overcast: &'static str,

	pub tag_hot: &'static str,
	pub tag_cold: &'static str,
	pub tag_windy: &'static str,
	pub tag_strong_uv: &'static str,
	pub tag_night: &'static str,

	pub reason_forbidden: &'static str,
	pub reason_needs_day: &'static str,
	pub reason_needs_night: &'static str,
	pub reason_too_short: &'static str,
	/// `{}` is the list of reasons.
	pub reason_blocked: &'static str,

	/// Two temperatures and a wind speed.
	pub feels: &'static str,
	pub attribution: &'static str,

	/// Place, days, models.
	pub plan_header: &'static str,
	/// Days, models.
	pub where_header: &'static str,
	pub where_not_loaded: &'static str,
	pub where_no_hours: &'static str,
	pub where_none: &'static str,

	/// Left place, right place.
	pub vs_header: &'static str,
	pub vs_needs_two: &'static str,
	pub vs_date: &'static str,
	/// Place name.
	pub no_hours_for: &'static str,

	pub agreement_needs_two: &'static str,
	/// Model count, level, percentage.
	pub agreement_header: &'static str,
	pub agreement_temperature: &'static str,
	pub agreement_wind_speed: &'static str,
	pub agreement_precip: &'static str,
	pub agreement_wind_dir: &'static str,
	pub agreement_weather: &'static str,

	pub level_high: &'static str,
	pub level_mid: &'static str,
	pub level_low: &'static str,
	pub level_na: &'static str,

	/// Activity name.
	pub tui_help: &'static str,
	pub tui_error: &'static str,
	/// Place name.
	pub tui_could_not_load: &'static str,
	pub tui_when: &'static str,
	pub tui_weather: &'static str,
	pub tui_tags: &'static str,
	pub tui_forecast: &'static str,
	/// Activity name.
	pub tui_plan_title: &'static str,
	/// Place name.
	pub tui_daily_title: &'static str,

	/// Place name.
	pub climate_header: &'static str,
	/// First and last baseline year.
	pub climate_baseline: &'static str,
	pub climate_col_month: &'static str,
	pub climate_col_high: &'static str,
	pub climate_col_low: &'static str,
	pub climate_col_precip: &'static str,
	pub climate_col_years: &'static str,
	/// Signed difference, then "warmer" or "cooler".
	pub climate_recent: &'static str,
	pub climate_recent_none: &'static str,
	pub warmer: &'static str,
	pub cooler: &'static str,
	/// Threshold temperature, then minimum days.
	pub climate_heat: &'static str,
	/// Threshold temperature, then minimum days.
	pub climate_cold: &'static str,
	pub climate_none: &'static str,
	pub days_unit: &'static str,

	pub enso_header: &'static str,
	/// Season, year, ONI, phase.
	pub enso_latest: &'static str,
	pub enso_col_season: &'static str,
	pub enso_col_oni: &'static str,
	pub enso_col_phase: &'static str,
	pub enso_episodes: &'static str,
	pub enso_none: &'static str,
	pub phase_el_nino: &'static str,
	pub phase_la_nina: &'static str,
	pub phase_neutral: &'static str,
	/// Unit word after a seasons count.
	pub enso_seasons: &'static str,
	pub enso_source: &'static str,
}

#[allow(dead_code)]
pub static EN: Text = Text {
	weekdays: ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"],
	months: ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"],

	kind_thunderstorm: "Thunderstorm",
	kind_snow: "Snow",
	kind_rain: "Rain",
	kind_fog: "Fog",
	kind_clear: "Clear",
	kind_cloudy: "Cloudy",
	kind_overcast: "Overcast",

	tag_hot: "hot",
	tag_cold: "cold",
	tag_windy: "windy",
	tag_strong_uv: "strong UV",
	tag_night: "night",

	reason_forbidden: "weather not suitable",
	reason_needs_day: "daylight only",
	reason_needs_night: "night only",
	reason_too_short: "window too short",
	reason_blocked: "blocked: {}",

	feels: "feels {}-{} · wind up to {}",
	attribution: "Weather data by Open-Meteo.com",

	plan_header: "Plan · {} · {} day(s) · models: {}",
	where_header: "Where · {} day(s) · models: {}",
	where_not_loaded: "Could not load:",
	where_no_hours: "no forecast hours left",
	where_none: "No place could be ranked.",

	vs_header: "Forecast · {} vs {}",
	vs_needs_two: "vs needs exactly two places.",
	vs_date: "Date",
	no_hours_for: "No forecast hours left for {}.",

	agreement_needs_two: "Model agreement needs at least two models, e.g. --models best_match,icon_seamless",
	agreement_header: "Model agreement ({} models): {} ({}%)",
	agreement_temperature: "temperature",
	agreement_wind_speed: "wind speed",
	agreement_precip: "precipitation",
	agreement_wind_dir: "wind direction",
	agreement_weather: "weather code",

	level_high: "high",
	level_mid: "medium",
	level_low: "low",
	level_na: "not enough data",

	tui_help: "←/→ place · a activity ({}) · r refresh · q quit",
	tui_error: " Error ",
	tui_could_not_load: "Could not load {}.",
	tui_when: "When",
	tui_weather: "Weather",
	tui_tags: "Tags",
	tui_forecast: "Forecast",
	tui_plan_title: " Plan · {} ",
	tui_daily_title: " Daily · {} ",

	climate_header: "Climate · {}",
	climate_baseline: "Baseline years {}-{} (observed daily data)",
	climate_col_month: "Month",
	climate_col_high: "Mean high",
	climate_col_low: "Mean low",
	climate_col_precip: "Mean rain",
	climate_col_years: "Years",
	climate_recent: "Last 30 days: {} ({})",
	climate_recent_none: "Last 30 days: no observations yet",
	warmer: "warmer than normal",
	cooler: "cooler than normal",
	climate_heat: "Heat spells, last 365 days (daily high at least {}, {} days or more)",
	climate_cold: "Cold spells, last 365 days (daily low at most {}, {} days or more)",
	climate_none: "none",
	days_unit: "days",

	enso_header: "ENSO · Oceanic Niño Index (NOAA CPC)",
	enso_latest: "Latest season: {} {} · ONI {} · {}",
	enso_col_season: "Season",
	enso_col_oni: "ONI",
	enso_col_phase: "Phase",
	enso_episodes: "Episodes of 5 or more seasons, most recent 10",
	enso_none: "none",
	phase_el_nino: "El Niño",
	phase_la_nina: "La Niña",
	phase_neutral: "Neutral",
	enso_seasons: "seasons",
	enso_source: "Source: NOAA CPC oni.ascii.txt",
};

#[allow(dead_code)]
pub static ZH: Text = Text {
	weekdays: ["周一", "周二", "周三", "周四", "周五", "周六", "周日"],
	months: ["1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月", "12月"],

	kind_thunderstorm: "雷暴",
	kind_snow: "雪",
	kind_rain: "雨",
	kind_fog: "雾",
	kind_clear: "晴",
	kind_cloudy: "多云",
	kind_overcast: "阴",

	tag_hot: "炎热",
	tag_cold: "寒冷",
	tag_windy: "大风",
	tag_strong_uv: "紫外线强",
	tag_night: "夜间",

	reason_forbidden: "天气不适合",
	reason_needs_day: "仅限白天",
	reason_needs_night: "仅限夜间",
	reason_too_short: "时段太短",
	reason_blocked: "不可行：{}",

	feels: "体感 {}–{} · 最大风速 {}",
	attribution: "天气数据来自 Open-Meteo.com",

	plan_header: "计划 · {} · {} 天 · 模型：{}",
	where_header: "排名 · {} 天 · 模型：{}",
	where_not_loaded: "无法加载：",
	where_no_hours: "没有剩余的预报时段",
	where_none: "没有可排名的地点。",

	vs_header: "预报 · {} 对比 {}",
	vs_needs_two: "vs 需要恰好两个地点。",
	vs_date: "日期",
	no_hours_for: "{} 没有剩余的预报时段。",

	agreement_needs_two: "模型一致性至少需要两个模型，例如 --models best_match,icon_seamless",
	agreement_header: "模型一致性（{} 个模型）：{}（{}%）",
	agreement_temperature: "气温",
	agreement_wind_speed: "风速",
	agreement_precip: "降水",
	agreement_wind_dir: "风向",
	agreement_weather: "天气代码",

	level_high: "高",
	level_mid: "中",
	level_low: "低",
	level_na: "数据不足",

	tui_help: "←/→ 切换地点 · a 切换活动（{}） · r 刷新 · q 退出",
	tui_error: " 错误 ",
	tui_could_not_load: "无法加载 {}。",
	tui_when: "时段",
	tui_weather: "天气",
	tui_tags: "标签",
	tui_forecast: "预报",
	tui_plan_title: " 计划 · {} ",
	tui_daily_title: " 每日 · {} ",

	climate_header: "气候 · {}",
	climate_baseline: "基准年份 {}–{}（实测日数据）",
	climate_col_month: "月份",
	climate_col_high: "平均高温",
	climate_col_low: "平均低温",
	climate_col_precip: "平均降水",
	climate_col_years: "年数",
	climate_recent: "最近 30 天：{}（{}）",
	climate_recent_none: "最近 30 天：暂无观测数据",
	warmer: "高于常年",
	cooler: "低于常年",
	climate_heat: "高温时段，最近 365 天（日最高至少 {}，连续 {} 天以上）",
	climate_cold: "低温时段，最近 365 天（日最低至多 {}，连续 {} 天以上）",
	climate_none: "无",
	days_unit: "天",

	enso_header: "厄尔尼诺 · 海洋尼诺指数（NOAA CPC）",
	enso_latest: "最新季节：{} {} · ONI {} · {}",
	enso_col_season: "季节",
	enso_col_oni: "ONI",
	enso_col_phase: "阶段",
	enso_episodes: "连续 5 季及以上的事件，最近 10 个",
	enso_none: "无",
	phase_el_nino: "厄尔尼诺",
	phase_la_nina: "拉尼娜",
	phase_neutral: "中性",
	enso_seasons: "季",
	enso_source: "数据来源：NOAA CPC oni.ascii.txt",
};

/// The strings for a language tag such as `en_US` or `zh_CN`. Any `zh` tag gets Simplified Chinese.
pub fn for_language(language: &str) -> &'static Text {
	if language.to_ascii_lowercase().starts_with("zh") {
		&ZH
	} else {
		&EN
	}
}

/// Replace each `{}` in `template` with the next argument. Missing arguments leave nothing in their place.
pub fn fill(template: &str, args: &[&str]) -> String {
	let mut out = String::with_capacity(template.len());
	for (index, part) in template.split("{}").enumerate() {
		if index > 0 {
			if let Some(arg) = args.get(index - 1) {
				out.push_str(arg);
			}
		}
		out.push_str(part);
	}
	out
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn fill_replaces_placeholders_in_order() {
		assert_eq!(fill("a {} b {} c", &["1", "2"]), "a 1 b 2 c");
		assert_eq!(fill("x {} {}", &["1"]), "x 1 ");
		assert_eq!(fill("no placeholders", &["unused"]), "no placeholders");
	}

	#[test]
	fn language_tags_select_the_right_table() {
		assert_eq!(for_language("zh_CN").kind_rain, "雨");
		assert_eq!(for_language("zh").kind_rain, "雨");
		assert_eq!(for_language("en_US").kind_rain, "Rain");
		assert_eq!(for_language("de_DE").kind_rain, "Rain");
	}
}

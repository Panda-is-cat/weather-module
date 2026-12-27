//! Display strings for the analysis subcommands.
//!
//! English is the reference. Simplified Chinese is included too, and any `zh*` language uses it. Other languages
//! fall back to English. To add one, add another `Text` value and select it in [`for_language`].
//!
//! `{}` marks a placeholder. [`fill`] replaces them in order.

/// Number of tutorial lessons. `tutorial::LESSON_IDS` has the same length.
pub const LESSON_COUNT: usize = 12;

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
	/// Tutorial lesson texts, in the order of `tutorial::LESSON_IDS`. The first line is the title.
	pub lessons: [&'static str; LESSON_COUNT],
	/// Tutorial prompt, quit item, unknown-module message (name, then module list), list header and hint.
	pub lesson_pick: &'static str,
	pub lesson_quit: &'static str,
	pub lesson_unknown: &'static str,
	pub lesson_list: &'static str,
	pub lesson_hint: &'static str,
	/// `wthrr tui` button labels.
	pub tui_button_days: &'static str,
	pub tui_button_models: &'static str,
	pub tui_button_refresh: &'static str,
	/// `wthrr preset` headers and messages. Applied and saved take the preset name, then the file path.
	pub preset_list: &'static str,
	pub preset_tag_builtin: &'static str,
	pub preset_tag_saved: &'static str,
	pub preset_none: &'static str,
	pub preset_applied: &'static str,
	pub preset_saved: &'static str,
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
	lessons: [
		"Overview\nFunction: wthrr shows the weather in the terminal and turns the forecast into planning help: activities, places, climate and ENSO.\nPrinciple: every command reads the same hourly forecast from Open-Meteo, so the results agree across commands.\nActions: wthrr tutorial plan, wthrr tutorial config",
		"plan: activities against the hourly forecast\nFunction: splits the next hours into blocks of similar weather and scores each block for each activity.\nPrinciple: every hour is scored from apparent temperature and wind. Forbidden weather blocks an activity. A block shorter than the minimum duration halves its score instead of being dropped.\nSettings: [analysis] models and thresholds. [[analysis.activities]] adds or changes activities.\nActions: wthrr plan Berlin -a run,cycle --confidence",
		"vs: two places side by side\nFunction: compares the daily forecasts of two places.\nPrinciple: both places use the same models and days, so the difference comes from the places, not from the settings.\nActions: wthrr vs Berlin Paris -d 5",
		"where: rank places for an activity\nFunction: ranks several places by how good their best window is for one activity.\nPrinciple: each place gets the score of its best block. Places are sorted by that score. Places that fail to load are listed separately.\nSettings: [places] short names can be used wherever a place is accepted.\nActions: wthrr where home work -a cycle",
		"climate: normals and recent anomaly\nFunction: shows monthly normals for a baseline period, how the last 30 days compare with it, and heat and cold spells over the last 365 days.\nPrinciple: a normal is the average of the baseline years. An anomaly is the recent value minus the normal. A spell is a run of days past a threshold.\nSettings: --from and --to choose the baseline years (default 1991 to 2020). -u and -l change units and language for one run.\nActions: wthrr climate Berlin --from 1991 --to 2020",
		"enso: the El Niño and La Niña state\nFunction: shows the latest Oceanic Niño Index values from NOAA, the phase of each season, and recent episodes.\nPrinciple: the index is a three-month average of sea surface temperature anomaly in the Niño 3.4 region. 0.5 or more is El Niño, -0.5 or less is La Niña, and anything between is neutral.\nSettings: --last sets how many seasons to show (1 to 200).\nActions: wthrr enso --last 12",
		"serve: local JSON API\nFunction: runs an HTTP server with JSON endpoints for plan and where.\nPrinciple: it accepts GET requests only and listens on 127.0.0.1 by default. It has no login, so keep it on localhost or behind your own protection.\nSettings: -p or --port sets the port (default 8787). --bind sets the address.\nActions: wthrr serve, then open http://127.0.0.1:8787/api/plan?place=Berlin&days=2",
		"tui: interactive terminal view (build with --features tui)\nFunction: shows places as tabs, the plan for one activity, and the daily forecast.\nPrinciple: forecasts load at start. A button only sets the parameters of the next refresh. r or the Refresh button loads them.\nSettings: [tui] theme, and [tui.buttons] to show or hide each button and set its options.\nActions: keys: left and right or Tab switch place, a changes activity, r refreshes, q quits. Click Days or Models to change the next refresh.",
		"presets: saved sets of settings\nFunction: a preset is a group of config values, such as models, activities and buttons, that you apply in one step.\nPrinciple: applying a preset changes only the keys it sets. Lists are replaced, not merged. The built-in presets are minimal and full. Your own presets are TOML files in the presets folder next to wthrr.toml.\nActions: wthrr preset list, wthrr preset apply minimal, wthrr preset save mine",
		"activities: scoring rules\nFunction: each activity has rules for forbidden weather, daylight, minimum duration, and ideal ranges for temperature and wind.\nPrinciple: scores run from 0 to 100 and show as 0 to 5 stars. An hour with forbidden weather is blocked and scores 0.\nSettings: [[analysis.activities]] adds an activity, changes a built-in one by id, or removes it with disabled = true.\nActions: after you add kayak, run wthrr plan -a kayak",
		"consensus: how well the models agree\nFunction: compares the forecast models for the same hours and reports how closely they match.\nPrinciple: agreement shows how much the models match each other, not whether the forecast is right. Many models agreeing usually means a steady forecast. It needs at least two models.\nSettings: analysis.models lists the models to compare.\nActions: wthrr plan --confidence -m best_match,icon_seamless",
		"config: files and precedence\nFunction: settings live in wthrr.toml in the weathercrab config folder.\nPrinciple: wthrr reads wthrr.toml first, then the legacy wthrr.ron, then built-in defaults. A RON file that loads is migrated to TOML and kept. Flags such as -u and -l change one run only.\nSettings: [places] gives short names for addresses. [aliases] names a command line, for example morning = \"plan Home -d 1\".",
	],
	lesson_pick: "Choose a module",
	lesson_quit: "Quit",
	lesson_unknown: "Unknown module \"{}\". Modules: {}.",
	lesson_list: "Tutorial modules:",
	lesson_hint: "Run `wthrr tutorial <module>` to read one.",
	tui_button_days: "Days",
	tui_button_models: "Models",
	tui_button_refresh: "Refresh (r)",
	preset_list: "Presets:",
	preset_tag_builtin: "built-in",
	preset_tag_saved: "saved",
	preset_none: "No presets.",
	preset_applied: "Applied \"{}\" to {}.",
	preset_saved: "Saved \"{}\" to {}.",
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
	lessons: [
		"概览\n功能：wthrr 在终端中显示天气，并把预报用于出行规划：活动、地点、气候和 ENSO。\n原理：各命令都读取 Open-Meteo 的同一份逐时预报，因此结果在各命令之间保持一致。\n操作：wthrr tutorial plan，wthrr tutorial config",
		"plan：按小时预报规划活动\n功能：把接下来的若干小时按相似天气分段，并为每个活动给每段打分。\n原理：每小时根据体感温度和风速打分。禁止的天气会让活动不可用。短于最短时长的段落会减半分数，而不是被删除。\n设置：[analysis] 中的模型和阈值。[[analysis.activities]] 用于添加或修改活动。\n操作：wthrr plan Berlin -a run,cycle --confidence",
		"vs：两个地点并排比较\n功能：比较两个地点的每日预报。\n原理：两个地点使用相同的模型和天数，因此差异来自地点本身，而不是设置。\n操作：wthrr vs Berlin Paris -d 5",
		"where：按活动为地点排名\n功能：根据各地点在某个活动上的最佳时段，对多个地点排序。\n原理：每个地点取其最佳段落的分数，再按分数排序。加载失败的地点会单独列出。\n设置：[places] 中的简称可在任何接受地点的地方使用。\n操作：wthrr where home work -a cycle",
		"climate：气候平均与近期距平\n功能：显示基准期的月平均值，比较最近 30 天与基准期的差异，并列出最近 365 天的高温和低温持续期。\n原理：气候平均值是基准年的平均。距平是近期值减去平均值。持续期是超过阈值的连续天数。\n设置：--from 和 --to 选择基准年（默认 1991 到 2020）。-u 和 -l 只影响本次运行。\n操作：wthrr climate Berlin --from 1991 --to 2020",
		"enso：厄尔尼诺与拉尼娜状态\n功能：显示 NOAA 海洋尼诺指数的最新数值、每个季节的阶段，以及近期事件。\n原理：该指数是尼诺 3.4 区海表温度距平的三个月平均。0.5 或以上为厄尔尼诺，-0.5 或以下为拉尼娜，其间为中性。\n设置：--last 设置显示的季节数（1 到 200）。\n操作：wthrr enso --last 12",
		"serve：本地 JSON 接口\n功能：运行一个 HTTP 服务，提供 plan 和 where 的 JSON 接口。\n原理：只接受 GET 请求，默认监听 127.0.0.1。没有登录验证，因此请只在本机使用，或放在你自己的保护之后。\n设置：-p 或 --port 设置端口（默认 8787）。--bind 设置地址。\n操作：运行 wthrr serve，然后打开 http://127.0.0.1:8787/api/plan?place=Berlin&days=2",
		"tui：交互式终端界面（需使用 --features tui 编译）\n功能：以标签页显示地点，显示所选活动的规划和每日预报。\n原理：启动时加载预报。按钮只设置下一次刷新的参数，按 r 或刷新按钮才会加载。\n设置：[tui] 中的主题，以及 [tui.buttons] 用于显示或隐藏每个按钮并设置其选项。\n操作：按键：← → 或 Tab 切换地点，a 切换活动，r 刷新，q 退出。点击“天数”或“模型”可修改下一次刷新的参数。",
		"presets：保存的设置组合\n功能：预设是一组配置值（如模型、活动和按钮），可以一步应用。\n原理：应用预设只改变它所设置的键。列表会被替换而不是合并。内置预设有 minimal 和 full。你自己的预设是 wthrr.toml 旁 presets 文件夹中的 TOML 文件。\n操作：wthrr preset list，wthrr preset apply minimal，wthrr preset save mine",
		"activities：评分规则\n功能：每个活动都有禁止天气、日照时段、最短时长，以及温度和风速理想范围等规则。\n原理：分数范围为 0 到 100，显示为 0 到 5 星。出现禁止天气的小时会被阻止，分数为 0。\n设置：[[analysis.activities]] 用于添加活动、按 id 修改内置活动，或用 disabled = true 移除。\n操作：添加 kayak 之后，运行 wthrr plan -a kayak",
		"consensus：模型之间的一致程度\n功能：比较同一时段的各个预报模型，并报告它们的吻合程度。\n原理：一致性反映模型彼此吻合的程度，而不是预报是否正确。多个模型一致通常意味着预报比较稳定。至少需要两个模型。\n设置：analysis.models 列出要比较的模型。\n操作：wthrr plan --confidence -m best_match,icon_seamless",
		"config：文件与优先级\n功能：设置保存在 weathercrab 配置文件夹中的 wthrr.toml。\n原理：wthrr 先读取 wthrr.toml，其次是旧版 wthrr.ron，最后是内置默认值。能读取的 RON 文件会迁移为 TOML 并保留。-u 和 -l 等参数只影响本次运行。\n设置：[places] 为地址设置简称。[aliases] 为命令行设置别名，例如 morning = \"plan Home -d 1\"。",
	],
	lesson_pick: "选择一个模块",
	lesson_quit: "退出",
	lesson_unknown: "未知模块“{}”。可用模块：{}。",
	lesson_list: "教程模块：",
	lesson_hint: "运行 `wthrr tutorial <模块>` 阅读单个模块。",
	tui_button_days: "天数",
	tui_button_models: "模型",
	tui_button_refresh: "刷新 (r)",
	preset_list: "预设：",
	preset_tag_builtin: "内置",
	preset_tag_saved: "已保存",
	preset_none: "没有预设。",
	preset_applied: "已将“{}”应用到 {}。",
	preset_saved: "已将“{}”保存到 {}。",
};

/// The strings for a language tag such as `en_US` or `zh_CN`. Any `zh` tag gets Simplified Chinese.
pub fn for_language(language: &str) -> &'static Text {
	crate::modules::i18n::text(language)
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

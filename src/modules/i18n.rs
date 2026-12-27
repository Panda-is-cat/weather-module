//! Output strings for the analysis subcommands, loaded from Fluent files in `locales/fluent/`.
//!
//! The `.ftl` files are the source of the text. If a file fails to parse, or a message is missing, the built-in
//! tables in `commands::text` are used for that language instead. In debug builds the last line printed is then a
//! warning. Release builds stay quiet.
//!
//! Generated from the field list in `commands/text.rs`. A new `Text` field needs a line here and in both `.ftl` files.

use std::sync::OnceLock;

use fluent_bundle::{FluentBundle, FluentResource};
use unic_langid::LanguageIdentifier;

use crate::modules::commands::text::{self, Text, LESSON_COUNT};

const EN_FTL: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/locales/fluent/en-US.ftl"));
const ZH_FTL: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/locales/fluent/zh-CN.ftl"));

static EN_TEXT: OnceLock<&'static Text> = OnceLock::new();
static ZH_TEXT: OnceLock<&'static Text> = OnceLock::new();
static FALLBACK_WARNING: OnceLock<String> = OnceLock::new();

/// The strings for a language tag. Any `zh*` tag gets Simplified Chinese, anything else English. Each language is
/// loaded on first use and then kept for the rest of the run.
pub fn text(language: &str) -> &'static Text {
	if language.to_ascii_lowercase().starts_with("zh") {
		ZH_TEXT.get_or_init(|| load("zh-CN", ZH_FTL, &text::ZH))
	} else {
		EN_TEXT.get_or_init(|| load("en-US", EN_FTL, &text::EN))
	}
}

/// Set when a Fluent file could not be used and the built-in tables took over.
pub fn dev_warning() -> Option<&'static str> {
	FALLBACK_WARNING.get().map(String::as_str)
}

fn load(locale: &str, source: &str, fallback: &'static Text) -> &'static Text {
	match build(locale, source) {
		Ok(text) => {
			let leaked: &'static Text = Box::leak(Box::new(text));
			leaked
		}
		Err(error) => {
			let _ = FALLBACK_WARNING.set(format!(
				"warning: Fluent strings for {locale} could not be used ({error}). Built-in strings are shown instead."
			));
			fallback
		}
	}
}

fn build(locale: &str, source: &str) -> Result<Text, String> {
	let langid: LanguageIdentifier = locale.parse().map_err(|error| format!("{error:?}"))?;
	let resource = FluentResource::try_new(source.to_string()).map_err(|(_, errors)| {
		format!("{} syntax error(s), first: {:?}", errors.len(), errors.first())
	})?;
	let mut bundle = FluentBundle::new(vec![langid]);
	// Without this, Fluent wraps interpolated values in invisible isolation marks. The strings have none to isolate.
	bundle.set_use_isolating(false);
	bundle.add_resource(resource).map_err(|errors| format!("{} resource error(s)", errors.len()))?;
	let b = &bundle;
	Ok(Text {
		weekdays: array::<7>(b, "weekdays")?,
		months: array::<12>(b, "months")?,
		lessons: array::<LESSON_COUNT>(b, "lessons")?,
		kind_thunderstorm: message(b, "kind_thunderstorm")?,
		kind_snow: message(b, "kind_snow")?,
		kind_rain: message(b, "kind_rain")?,
		kind_fog: message(b, "kind_fog")?,
		kind_clear: message(b, "kind_clear")?,
		kind_cloudy: message(b, "kind_cloudy")?,
		kind_overcast: message(b, "kind_overcast")?,
		tag_hot: message(b, "tag_hot")?,
		tag_cold: message(b, "tag_cold")?,
		tag_windy: message(b, "tag_windy")?,
		tag_strong_uv: message(b, "tag_strong_uv")?,
		tag_night: message(b, "tag_night")?,
		reason_forbidden: message(b, "reason_forbidden")?,
		reason_needs_day: message(b, "reason_needs_day")?,
		reason_needs_night: message(b, "reason_needs_night")?,
		reason_too_short: message(b, "reason_too_short")?,
		reason_blocked: message(b, "reason_blocked")?,
		feels: message(b, "feels")?,
		attribution: message(b, "attribution")?,
		plan_header: message(b, "plan_header")?,
		where_header: message(b, "where_header")?,
		where_not_loaded: message(b, "where_not_loaded")?,
		where_no_hours: message(b, "where_no_hours")?,
		where_none: message(b, "where_none")?,
		vs_header: message(b, "vs_header")?,
		vs_needs_two: message(b, "vs_needs_two")?,
		vs_date: message(b, "vs_date")?,
		no_hours_for: message(b, "no_hours_for")?,
		agreement_needs_two: message(b, "agreement_needs_two")?,
		agreement_header: message(b, "agreement_header")?,
		agreement_temperature: message(b, "agreement_temperature")?,
		agreement_wind_speed: message(b, "agreement_wind_speed")?,
		agreement_precip: message(b, "agreement_precip")?,
		agreement_wind_dir: message(b, "agreement_wind_dir")?,
		agreement_weather: message(b, "agreement_weather")?,
		level_high: message(b, "level_high")?,
		level_mid: message(b, "level_mid")?,
		level_low: message(b, "level_low")?,
		level_na: message(b, "level_na")?,
		tui_help: message(b, "tui_help")?,
		tui_error: message(b, "tui_error")?,
		tui_could_not_load: message(b, "tui_could_not_load")?,
		tui_when: message(b, "tui_when")?,
		tui_weather: message(b, "tui_weather")?,
		tui_tags: message(b, "tui_tags")?,
		tui_forecast: message(b, "tui_forecast")?,
		tui_plan_title: message(b, "tui_plan_title")?,
		tui_daily_title: message(b, "tui_daily_title")?,
		climate_header: message(b, "climate_header")?,
		climate_baseline: message(b, "climate_baseline")?,
		climate_col_month: message(b, "climate_col_month")?,
		climate_col_high: message(b, "climate_col_high")?,
		climate_col_low: message(b, "climate_col_low")?,
		climate_col_precip: message(b, "climate_col_precip")?,
		climate_col_years: message(b, "climate_col_years")?,
		climate_recent: message(b, "climate_recent")?,
		climate_recent_none: message(b, "climate_recent_none")?,
		warmer: message(b, "warmer")?,
		cooler: message(b, "cooler")?,
		climate_heat: message(b, "climate_heat")?,
		climate_cold: message(b, "climate_cold")?,
		climate_none: message(b, "climate_none")?,
		days_unit: message(b, "days_unit")?,
		enso_header: message(b, "enso_header")?,
		enso_latest: message(b, "enso_latest")?,
		enso_col_season: message(b, "enso_col_season")?,
		enso_col_oni: message(b, "enso_col_oni")?,
		enso_col_phase: message(b, "enso_col_phase")?,
		enso_episodes: message(b, "enso_episodes")?,
		enso_none: message(b, "enso_none")?,
		phase_el_nino: message(b, "phase_el_nino")?,
		phase_la_nina: message(b, "phase_la_nina")?,
		phase_neutral: message(b, "phase_neutral")?,
		enso_seasons: message(b, "enso_seasons")?,
		enso_source: message(b, "enso_source")?,
		lesson_pick: message(b, "lesson_pick")?,
		lesson_quit: message(b, "lesson_quit")?,
		lesson_unknown: message(b, "lesson_unknown")?,
		lesson_list: message(b, "lesson_list")?,
		lesson_hint: message(b, "lesson_hint")?,
		tui_button_days: message(b, "tui_button_days")?,
		tui_button_models: message(b, "tui_button_models")?,
		tui_button_refresh: message(b, "tui_button_refresh")?,
		preset_list: message(b, "preset_list")?,
		preset_tag_builtin: message(b, "preset_tag_builtin")?,
		preset_tag_saved: message(b, "preset_tag_saved")?,
		preset_none: message(b, "preset_none")?,
		preset_applied: message(b, "preset_applied")?,
		preset_saved: message(b, "preset_saved")?,
	})
}

/// Message `id` as an owned string. Missing messages, missing values and placeable errors are errors.
fn message(bundle: &FluentBundle<FluentResource>, id: &str) -> Result<&'static str, String> {
	let message = bundle.get_message(id).ok_or_else(|| format!("missing message `{id}`"))?;
	let pattern = message.value().ok_or_else(|| format!("message `{id}` has no value"))?;
	let mut errors = Vec::new();
	let value = bundle.format_pattern(pattern, None, &mut errors);
	if !errors.is_empty() {
		return Err(format!("message `{id}` has {} error(s)", errors.len()));
	}
	let leaked: &'static str = Box::leak(value.into_owned().into_boxed_str());
	Ok(leaked)
}

/// `prefix-0`, `prefix-1`, ... as an array.
fn array<const N: usize>(bundle: &FluentBundle<FluentResource>, prefix: &str) -> Result<[&'static str; N], String> {
	let mut out = [""; N];
	for (index, slot) in out.iter_mut().enumerate() {
		*slot = message(bundle, &format!("{prefix}-{index}"))?;
	}
	Ok(out)
}

#[cfg(test)]
mod tests {
	use super::*;

	/// Both bundled Fluent files must parse and must cover every field, or the built-in tables would be used.
	#[test]
	fn bundled_fluent_files_load_without_fallback() {
		assert!(build("en-US", EN_FTL).is_ok());
		assert!(build("zh-CN", ZH_FTL).is_ok());
	}
}

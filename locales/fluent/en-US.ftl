# English strings for the analysis subcommands.
# Generated from src/modules/commands/text.rs. Keep the two in sync.

kind_thunderstorm = Thunderstorm
kind_snow = Snow
kind_rain = Rain
kind_fog = Fog
kind_clear = Clear
kind_cloudy = Cloudy
kind_overcast = Overcast
tag_hot = hot
tag_cold = cold
tag_windy = windy
tag_strong_uv = strong UV
tag_night = night
reason_forbidden = weather not suitable
reason_needs_day = daylight only
reason_needs_night = night only
reason_too_short = window too short
reason_blocked = blocked: { "{" }{ "}" }
feels = feels { "{" }{ "}" }-{ "{" }{ "}" } · wind up to { "{" }{ "}" }
attribution = Weather data by Open-Meteo.com
plan_header = Plan · { "{" }{ "}" } · { "{" }{ "}" } day(s) · models: { "{" }{ "}" }
where_header = Where · { "{" }{ "}" } day(s) · models: { "{" }{ "}" }
where_not_loaded = Could not load:
where_no_hours = no forecast hours left
where_none = No place could be ranked.
vs_header = Forecast · { "{" }{ "}" } vs { "{" }{ "}" }
vs_needs_two = vs needs exactly two places.
vs_date = Date
no_hours_for = No forecast hours left for { "{" }{ "}" }.
agreement_needs_two = Model agreement needs at least two models, e.g. --models best_match,icon_seamless
agreement_header = Model agreement ({ "{" }{ "}" } models): { "{" }{ "}" } ({ "{" }{ "}" }%)
agreement_temperature = temperature
agreement_wind_speed = wind speed
agreement_precip = precipitation
agreement_wind_dir = wind direction
agreement_weather = weather code
level_high = high
level_mid = medium
level_low = low
level_na = not enough data
tui_help = ←/→ place · a activity ({ "{" }{ "}" }) · r refresh · q quit
tui_error =  Error 
tui_could_not_load = Could not load { "{" }{ "}" }.
tui_when = When
tui_weather = Weather
tui_tags = Tags
tui_forecast = Forecast
tui_plan_title =  Plan · { "{" }{ "}" } 
tui_daily_title =  Daily · { "{" }{ "}" } 
climate_header = Climate · { "{" }{ "}" }
climate_baseline = Baseline years { "{" }{ "}" }-{ "{" }{ "}" } (observed daily data)
climate_col_month = Month
climate_col_high = Mean high
climate_col_low = Mean low
climate_col_precip = Mean rain
climate_col_years = Years
climate_recent = Last 30 days: { "{" }{ "}" } ({ "{" }{ "}" })
climate_recent_none = Last 30 days: no observations yet
warmer = warmer than normal
cooler = cooler than normal
climate_heat = Heat spells, last 365 days (daily high at least { "{" }{ "}" }, { "{" }{ "}" } days or more)
climate_cold = Cold spells, last 365 days (daily low at most { "{" }{ "}" }, { "{" }{ "}" } days or more)
climate_none = none
days_unit = days
enso_header = ENSO · Oceanic Niño Index (NOAA CPC)
enso_latest = Latest season: { "{" }{ "}" } { "{" }{ "}" } · ONI { "{" }{ "}" } · { "{" }{ "}" }
enso_col_season = Season
enso_col_oni = ONI
enso_col_phase = Phase
enso_episodes = Episodes of 5 or more seasons, most recent 10
enso_none = none
phase_el_nino = El Niño
phase_la_nina = La Niña
phase_neutral = Neutral
enso_seasons = seasons
enso_source = Source: NOAA CPC oni.ascii.txt
lesson_pick = Choose a module
lesson_quit = Quit
lesson_unknown = Unknown module "{ "{" }{ "}" }". Modules: { "{" }{ "}" }.
lesson_list = Tutorial modules:
lesson_hint = Run `wthrr tutorial <module>` to read one.
tui_button_days = Days
tui_button_models = Models
tui_button_refresh = Refresh (r)
preset_list = Presets:
preset_tag_builtin = built-in
preset_tag_saved = saved
preset_none = No presets.
preset_applied = Applied "{ "{" }{ "}" }" to { "{" }{ "}" }.
preset_saved = Saved "{ "{" }{ "}" }" to { "{" }{ "}" }.
weekdays-0 = Mon
weekdays-1 = Tue
weekdays-2 = Wed
weekdays-3 = Thu
weekdays-4 = Fri
weekdays-5 = Sat
weekdays-6 = Sun
months-0 = Jan
months-1 = Feb
months-2 = Mar
months-3 = Apr
months-4 = May
months-5 = Jun
months-6 = Jul
months-7 = Aug
months-8 = Sep
months-9 = Oct
months-10 = Nov
months-11 = Dec
lessons-0 =
    Overview
    Function: wthrr shows the weather in the terminal and turns the forecast into planning help: activities, places, climate and ENSO.
    Principle: every command reads the same hourly forecast from Open-Meteo, so the results agree across commands.
    Actions: wthrr tutorial plan, wthrr tutorial config
lessons-1 =
    plan: activities against the hourly forecast
    Function: splits the next hours into blocks of similar weather and scores each block for each activity.
    Principle: every hour is scored from apparent temperature and wind. Forbidden weather blocks an activity. A block shorter than the minimum duration halves its score instead of being dropped.
    Settings: [analysis] models and thresholds. [[analysis.activities]] adds or changes activities.
    Actions: wthrr plan Berlin -a run,cycle --confidence
lessons-2 =
    vs: two places side by side
    Function: compares the daily forecasts of two places.
    Principle: both places use the same models and days, so the difference comes from the places, not from the settings.
    Actions: wthrr vs Berlin Paris -d 5
lessons-3 =
    where: rank places for an activity
    Function: ranks several places by how good their best window is for one activity.
    Principle: each place gets the score of its best block. Places are sorted by that score. Places that fail to load are listed separately.
    Settings: [places] short names can be used wherever a place is accepted.
    Actions: wthrr where home work -a cycle
lessons-4 =
    climate: normals and recent anomaly
    Function: shows monthly normals for a baseline period, how the last 30 days compare with it, and heat and cold spells over the last 365 days.
    Principle: a normal is the average of the baseline years. An anomaly is the recent value minus the normal. A spell is a run of days past a threshold.
    Settings: --from and --to choose the baseline years (default 1991 to 2020). -u and -l change units and language for one run.
    Actions: wthrr climate Berlin --from 1991 --to 2020
lessons-5 =
    enso: the El Niño and La Niña state
    Function: shows the latest Oceanic Niño Index values from NOAA, the phase of each season, and recent episodes.
    Principle: the index is a three-month average of sea surface temperature anomaly in the Niño 3.4 region. 0.5 or more is El Niño, -0.5 or less is La Niña, and anything between is neutral.
    Settings: --last sets how many seasons to show (1 to 200).
    Actions: wthrr enso --last 12
lessons-6 =
    serve: local JSON API
    Function: runs an HTTP server with JSON endpoints for plan and where.
    Principle: it accepts GET requests only and listens on 127.0.0.1 by default. It has no login, so keep it on localhost or behind your own protection.
    Settings: -p or --port sets the port (default 8787). --bind sets the address.
    Actions: wthrr serve, then open http://127.0.0.1:8787/api/plan?place=Berlin&days=2
lessons-7 =
    tui: interactive terminal view (build with --features tui)
    Function: shows places as tabs, the plan for one activity, and the daily forecast.
    Principle: forecasts load at start. A button only sets the parameters of the next refresh. r or the Refresh button loads them.
    Settings: [tui] theme, and [tui.buttons] to show or hide each button and set its options.
    Actions: keys: left and right or Tab switch place, a changes activity, r refreshes, q quits. Click Days or Models to change the next refresh.
lessons-8 =
    presets: saved sets of settings
    Function: a preset is a group of config values, such as models, activities and buttons, that you apply in one step.
    Principle: applying a preset changes only the keys it sets. Lists are replaced, not merged. The built-in presets are minimal and full. Your own presets are TOML files in the presets folder next to wthrr.toml.
    Actions: wthrr preset list, wthrr preset apply minimal, wthrr preset save mine
lessons-9 =
    activities: scoring rules
    Function: each activity has rules for forbidden weather, daylight, minimum duration, and ideal ranges for temperature and wind.
    Principle: scores run from 0 to 100 and show as 0 to 5 stars. An hour with forbidden weather is blocked and scores 0.
    Settings: [[analysis.activities]] adds an activity, changes a built-in one by id, or removes it with disabled = true.
    Actions: after you add kayak, run wthrr plan -a kayak
lessons-10 =
    consensus: how well the models agree
    Function: compares the forecast models for the same hours and reports how closely they match.
    Principle: agreement shows how much the models match each other, not whether the forecast is right. Many models agreeing usually means a steady forecast. It needs at least two models.
    Settings: analysis.models lists the models to compare.
    Actions: wthrr plan --confidence -m best_match,icon_seamless
lessons-11 =
    config: files and precedence
    Function: settings live in wthrr.toml in the weathercrab config folder.
    Principle: wthrr reads wthrr.toml first, then the legacy wthrr.ron, then built-in defaults. A RON file that loads is migrated to TOML and kept. Flags such as -u and -l change one run only.
    Settings: [places] gives short names for addresses. [aliases] names a command line, for example morning = "plan Home -d 1".

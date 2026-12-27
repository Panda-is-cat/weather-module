#[allow(dead_code)] // Some analysis functions (climate, events) are not wired to a command yet.
pub mod analysis;
pub mod api;
pub mod args;
pub mod commands;
pub mod config;
pub mod display;
pub mod forecast;
pub mod i18n;
pub mod localization;
pub mod location;
pub mod params;
pub mod presets;
pub mod series;
pub mod tutorial;
#[cfg_attr(not(feature = "tui"), allow(dead_code))] // Only the terminal UI uses themes.
pub mod theme;
#[cfg(feature = "tui")]
pub mod tui;
pub mod units;
pub mod weather;

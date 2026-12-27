//! Analysis layer: pure functions over plain weather data.
//!
//! Nothing in here touches the network, the terminal, or the config file. Inputs are the
//! plain types in [`types`]; outputs are plain data that the renderers turn into text, JSON or TUI.

pub mod activity;
pub mod climate;
pub mod consensus;
pub mod events;
pub mod oni;
pub mod segment;
pub mod types;

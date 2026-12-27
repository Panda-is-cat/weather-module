//! Colour themes for the terminal UI. Plain data, so it builds without the `tui` feature. `None` means "use the
//! terminal's own colour".

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb(pub u8, pub u8, pub u8);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Theme {
	pub name: &'static str,
	/// Selected tab and table headers.
	pub accent: Option<Rgb>,
	pub border: Option<Rgb>,
	/// Hints and secondary text.
	pub text_dim: Option<Rgb>,
	pub good: Option<Rgb>,
	pub warn: Option<Rgb>,
	pub bad: Option<Rgb>,
}

const THEMES: [Theme; 4] = [
	Theme {
		name: "default",
		accent: Some(Rgb(95, 175, 255)),
		border: Some(Rgb(108, 108, 108)),
		text_dim: Some(Rgb(128, 128, 128)),
		good: Some(Rgb(95, 215, 95)),
		warn: Some(Rgb(255, 215, 95)),
		bad: Some(Rgb(255, 95, 95)),
	},
	Theme {
		name: "dark",
		accent: Some(Rgb(255, 135, 0)),
		border: Some(Rgb(68, 68, 68)),
		text_dim: Some(Rgb(118, 118, 118)),
		good: Some(Rgb(0, 215, 135)),
		warn: Some(Rgb(255, 215, 0)),
		bad: Some(Rgb(255, 0, 95)),
	},
	Theme {
		name: "light",
		accent: Some(Rgb(0, 95, 175)),
		border: Some(Rgb(168, 168, 168)),
		text_dim: Some(Rgb(108, 108, 108)),
		good: Some(Rgb(0, 135, 0)),
		warn: Some(Rgb(175, 95, 0)),
		bad: Some(Rgb(175, 0, 0)),
	},
	Theme {
		name: "plain",
		accent: None,
		border: None,
		text_dim: None,
		good: None,
		warn: None,
		bad: None,
	},
];

impl Theme {
	pub fn by_name(name: &str) -> Option<Theme> {
		THEMES.iter().copied().find(|t| t.name == name)
	}

	pub fn names() -> Vec<&'static str> {
		THEMES.iter().map(|t| t.name).collect()
	}

	/// Colour for an activity score: good from 60, warn from 40, bad below.
	pub fn for_score(&self, score: f32) -> Option<Rgb> {
		if score >= 60.0 {
			self.good
		} else if score >= 40.0 {
			self.warn
		} else {
			self.bad
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn known_themes_resolve() {
		assert_eq!(Theme::by_name("dark").map(|t| t.name), Some("dark"));
		assert!(Theme::by_name("nope").is_none());
	}

	#[test]
	fn plain_theme_uses_terminal_colours() {
		let plain = Theme::by_name("plain").unwrap();
		assert!(plain.accent.is_none() && plain.good.is_none() && plain.bad.is_none());
	}

	#[test]
	fn score_colours_follow_bands() {
		let t = Theme::by_name("default").unwrap();
		assert_eq!(t.for_score(80.0), t.good);
		assert_eq!(t.for_score(50.0), t.warn);
		assert_eq!(t.for_score(10.0), t.bad);
	}
}

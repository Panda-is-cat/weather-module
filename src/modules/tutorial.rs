//! `wthrr tutorial`: one short lesson per module. Pick one from the list, or name a module on the command line.
//!
//! Nothing opens by itself. The tutorial only runs when this command is called, not on first launch.

use std::io::{self, IsTerminal};

use anyhow::{anyhow, Result};
use dialoguer::{console::style, theme::ColorfulTheme, Select};

use crate::modules::{
	args::TutorialArgs,
	commands::text::{fill, Text, LESSON_COUNT},
	config::Config,
	i18n,
};

/// Lesson ids. The lesson texts in `commands::text` follow the same order.
pub const LESSON_IDS: [&str; LESSON_COUNT] = [
	"overview",
	"plan",
	"vs",
	"where",
	"climate",
	"enso",
	"serve",
	"tui",
	"presets",
	"activities",
	"consensus",
	"config",
];

pub fn run(args: &TutorialArgs) -> Result<()> {
	let language = match &args.language {
		Some(language) => language.clone(),
		None => Config::get().language,
	};
	let t: &Text = i18n::text(&language);

	if let Some(topic) = &args.topic {
		let Some(index) = LESSON_IDS.iter().position(|id| id.eq_ignore_ascii_case(topic)) else {
			let ids = LESSON_IDS.join(", ");
			return Err(anyhow!(fill(t.lesson_unknown, &[topic.as_str(), ids.as_str()])));
		};
		show(t.lessons[index]);
		return Ok(());
	}

	// Without a terminal to choose from, print the list and stop.
	if !io::stdin().is_terminal() {
		println!("{}", t.lesson_list);
		for (id, lesson) in LESSON_IDS.iter().zip(t.lessons.iter()) {
			println!("  {id:<12}{}", title(lesson));
		}
		println!("{}", t.lesson_hint);
		return Ok(());
	}

	let mut items: Vec<&str> = t.lessons.iter().map(|lesson| title(lesson)).collect();
	items.push(t.lesson_quit);
	loop {
		let choice = Select::with_theme(&ColorfulTheme::default())
			.with_prompt(t.lesson_pick)
			.items(items.as_slice())
			.default(0)
			.interact_opt()?;
		match choice {
			Some(index) if index < LESSON_COUNT => show(t.lessons[index]),
			_ => return Ok(()),
		}
	}
}

fn title(lesson: &str) -> &str {
	lesson.lines().next().unwrap_or_default()
}

fn show(lesson: &str) {
	let mut lines = lesson.lines();
	println!();
	println!("{}", style(lines.next().unwrap_or_default()).bold());
	for line in lines {
		println!("{line}");
	}
	println!();
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn every_lesson_has_an_id_and_a_title() {
		for lesson in crate::modules::commands::text::EN.lessons.iter().chain(crate::modules::commands::text::ZH.lessons.iter()) {
			assert!(!title(lesson).is_empty());
		}
		assert_eq!(LESSON_IDS.len(), LESSON_COUNT);
	}
}

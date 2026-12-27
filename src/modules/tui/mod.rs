//! Interactive terminal UI for `wthrr tui`. Only built with `--features tui`.
//!
//! Keys: `←`/`→` (or `Tab`) switch places, `a` cycles activities, `r` reloads the forecasts, `q` quits.
//! Mouse: the buttons under the tables set the parameters of the next refresh. Days and models cycle through the
//! options in `[tui.buttons]`. The Refresh button, or `r`, loads the forecasts with the chosen parameters.

use std::{io, time::Duration};

use anyhow::{bail, Context, Result};
use ratatui::{
	crossterm::{
		event::{
			self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind, MouseButton, MouseEventKind,
		},
		execute,
	},
	layout::{Constraint, Direction, Layout, Rect},
	style::{Color, Modifier, Style},
	text::{Line, Span},
	widgets::{Block, Cell, Paragraph, Row, Table, Tabs},
	DefaultTerminal, Frame,
};
use unicode_width::UnicodeWidthStr;

use crate::modules::{
	analysis::{
		activity::{self, Activity, ActivityScore},
		segment::Segment,
		types::SegmentThresholds,
	},
	args::TuiArgs,
	commands::{
		common::{configured_activities, expand_places, load_all, resolve_address, resolve_models, CityEntry, MIN_BLOCK_HOURS},
		format,
		text::{self, fill, Text},
	},
	config::{Config, TuiButtons},
	theme::{Rgb, Theme},
	units::Units,
};

type Plan = Vec<(Segment, Vec<ActivityScore>)>;

/// The parameters of a refresh. The buttons change the pending request. The loaded forecasts are not affected until
/// the next refresh.
#[derive(Clone, Debug, PartialEq)]
struct Request {
	days: u8,
	models: Vec<String>,
}

/// What the event loop asks for when it returns.
enum Exit {
	Quit,
	Refresh(Request),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Button {
	Days,
	Models,
	Refresh,
}

pub async fn run(args: &TuiArgs, config: &Config) -> Result<()> {
	let theme = Theme::by_name(&config.tui.theme).with_context(|| {
		format!(
			"Unknown theme \"{}\". Available: {}.",
			config.tui.theme,
			Theme::names().join(", ")
		)
	})?;
	validate_buttons(&config.tui.buttons)?;

	let places = if args.places.is_empty() {
		vec![resolve_address(None, config).await?]
	} else {
		expand_places(&args.places, &config.places)
	};
	let request = Request {
		days: args.source.days,
		models: resolve_models(&args.source.models, &config.analysis.models)?,
	};

	let entries = load_all(&places, &config.language, &request.models, request.days).await;
	let mut app = App::new(entries, configured_activities(config)?, config, theme, request);

	loop {
		match app.run()? {
			Exit::Quit => return Ok(()),
			Exit::Refresh(next) => {
				let entries = load_all(&places, &config.language, &next.models, next.days).await;
				app.replace_entries(entries);
			}
		}
	}
}

/// Checked when the UI starts, so a bad option is reported before the terminal is taken over.
fn validate_buttons(buttons: &TuiButtons) -> Result<()> {
	if buttons.days.enabled
		&& (buttons.days.options.is_empty() || buttons.days.options.iter().any(|days| !(1..=16).contains(days)))
	{
		bail!("[tui.buttons.days] needs at least one option, and every option must be from 1 to 16.");
	}
	if buttons.models.enabled {
		if buttons.models.options.is_empty() {
			bail!("[tui.buttons.models] needs at least one set of models in `options`.");
		}
		for option in &buttons.models.options {
			resolve_models(option, &[])?;
		}
	}
	Ok(())
}

struct App {
	entries: Vec<CityEntry>,
	/// Plan per place, computed on load. `None` for places that failed to load.
	plans: Vec<Option<Plan>>,
	activities: Vec<Activity>,
	thresholds: SegmentThresholds,
	units: Units,
	theme: Theme,
	t: &'static Text,
	city: usize,
	activity: usize,
	/// Parameters the next refresh uses. The buttons change these.
	request: Request,
	days_options: Vec<u8>,
	model_options: Vec<Vec<String>>,
	/// Enabled buttons, in the order they are drawn.
	buttons: Vec<Button>,
	/// Where each button was drawn in the last frame, for mouse clicks.
	button_areas: Vec<(Button, Rect)>,
}

impl App {
	fn new(entries: Vec<CityEntry>, activities: Vec<Activity>, config: &Config, theme: Theme, request: Request) -> Self {
		let thresholds = config.analysis.thresholds;
		let plans = build_plans(&entries, &activities, &thresholds);
		let buttons_config = &config.tui.buttons;
		let mut buttons = Vec::new();
		if buttons_config.days.enabled {
			buttons.push(Button::Days);
		}
		if buttons_config.models.enabled {
			buttons.push(Button::Models);
		}
		if buttons_config.refresh.enabled {
			buttons.push(Button::Refresh);
		}
		Self {
			entries,
			plans,
			activities,
			thresholds,
			units: config.units,
			theme,
			t: text::for_language(&config.language),
			city: 0,
			activity: 0,
			request,
			days_options: buttons_config.days.options.clone(),
			model_options: buttons_config.models.options.clone(),
			buttons,
			button_areas: Vec::new(),
		}
	}

	/// Replace the loaded places, keeping the selected tab in range.
	fn replace_entries(&mut self, entries: Vec<CityEntry>) {
		self.plans = build_plans(&entries, &self.activities, &self.thresholds);
		self.entries = entries;
		if self.city >= self.entries.len() {
			self.city = 0;
		}
	}

	fn run(&mut self) -> Result<Exit> {
		let mut terminal = ratatui::init();
		// Mouse capture lets the buttons be clicked. If the terminal refuses it, the keys still work.
		let _ = execute!(io::stdout(), EnableMouseCapture);
		let result = self.event_loop(&mut terminal);
		let _ = execute!(io::stdout(), DisableMouseCapture);
		// Restore the terminal even when drawing failed.
		ratatui::restore();
		result
	}

	fn event_loop(&mut self, terminal: &mut DefaultTerminal) -> Result<Exit> {
		loop {
			terminal.draw(|frame| self.draw(frame))?;

			if !event::poll(Duration::from_millis(250))? {
				continue;
			}
			match event::read()? {
				Event::Key(key) if key.kind == KeyEventKind::Press => match key.code {
					KeyCode::Char('q') | KeyCode::Esc => return Ok(Exit::Quit),
					KeyCode::Char('r') => return Ok(Exit::Refresh(self.request.clone())),
					KeyCode::Right | KeyCode::Tab => self.step_city(1),
					KeyCode::Left | KeyCode::BackTab => self.step_city(-1),
					KeyCode::Char('a') => self.cycle_activity(),
					_ => {}
				},
				Event::Mouse(mouse) if mouse.kind == MouseEventKind::Down(MouseButton::Left) => {
					if let Some(button) = self.button_at(mouse.column, mouse.row) {
						if let Some(exit) = self.press(button) {
							return Ok(exit);
						}
					}
				}
				_ => {}
			}
		}
	}

	/// A button click. Days and models change the pending request. Refresh returns the request to load.
	fn press(&mut self, button: Button) -> Option<Exit> {
		match button {
			Button::Days => {
				let index = next_index(self.days_options.as_slice(), &self.request.days);
				self.request.days = self.days_options[index];
				None
			}
			Button::Models => {
				let index = next_index(self.model_options.as_slice(), &self.request.models);
				self.request.models = self.model_options[index].clone();
				None
			}
			Button::Refresh => Some(Exit::Refresh(self.request.clone())),
		}
	}

	fn button_at(&self, column: u16, row: u16) -> Option<Button> {
		self.button_areas
			.iter()
			.find(|(_, area)| row == area.y && column >= area.x && column < area.x + area.width)
			.map(|(button, _)| *button)
	}

	fn step_city(&mut self, delta: isize) {
		let len = self.entries.len() as isize;
		if len > 0 {
			self.city = (self.city as isize + delta).rem_euclid(len) as usize;
		}
	}

	fn cycle_activity(&mut self) {
		if !self.activities.is_empty() {
			self.activity = (self.activity + 1) % self.activities.len();
		}
	}

	fn activity_name(&self) -> &str {
		self.activities.get(self.activity).map_or("-", |a| a.name.as_str())
	}

	fn block(&self, title: String) -> Block<'static> {
		Block::bordered()
			.title(title)
			.border_style(paint(self.theme.border))
	}

	fn score_color(&self, s: &ActivityScore) -> Option<Rgb> {
		if s.blocked {
			self.theme.bad
		} else {
			self.theme.for_score(s.score)
		}
	}

	/// The button label. Days and models show the value the next refresh will use.
	fn button_label(&self, button: Button) -> String {
		match button {
			Button::Days => format!("[ {}: {} ]", self.t.tui_button_days, self.request.days),
			Button::Models => format!("[ {}: {} ]", self.t.tui_button_models, self.request.models.join(",")),
			Button::Refresh => format!("[ {} ]", self.t.tui_button_refresh),
		}
	}

	fn draw(&mut self, frame: &mut Frame) {
		let chunks = Layout::default()
			.direction(Direction::Vertical)
			.constraints([
				Constraint::Length(3),
				Constraint::Min(6),
				Constraint::Length(10),
				Constraint::Length(1),
				Constraint::Length(1),
			])
			.split(frame.area());

		let titles: Vec<String> = self.entries.iter().map(CityEntry::label).collect();
		let tabs = Tabs::new(titles)
			.select(self.city)
			.block(self.block(" wthrr ".to_string()))
			.highlight_style(paint(self.theme.accent).add_modifier(Modifier::BOLD));
		frame.render_widget(tabs, chunks[0]);

		self.draw_plan(frame, chunks[1]);
		self.draw_daily(frame, chunks[2]);
		self.draw_buttons(frame, chunks[3]);

		let help = fill(self.t.tui_help, &[self.activity_name()]);
		frame.render_widget(Paragraph::new(help).style(paint(self.theme.text_dim)), chunks[4]);
	}

	/// One line of buttons. Their areas are stored, so a click can be matched to a button.
	fn draw_buttons(&mut self, frame: &mut Frame, area: Rect) {
		self.button_areas.clear();
		let style = paint(self.theme.accent).add_modifier(Modifier::BOLD);
		let right = area.x.saturating_add(area.width);
		let mut x = area.x;
		let mut spans = Vec::new();
		for button in self.buttons.clone() {
			let label = self.button_label(button);
			let width = UnicodeWidthStr::width(label.as_str()) as u16;
			if x.saturating_add(width) > right {
				break;
			}
			self.button_areas.push((button, Rect::new(x, area.y, width, 1)));
			spans.push(Span::styled(label, style));
			spans.push(Span::raw("  "));
			x = x.saturating_add(width + 2);
		}
		frame.render_widget(Paragraph::new(Line::from(spans)), area);
	}

	fn draw_plan(&self, frame: &mut Frame, area: Rect) {
		let t = self.t;
		let activity = self.activity_name();
		match (&self.entries[self.city], &self.plans[self.city]) {
			(CityEntry::Failed { query, error }, _) => {
				let lines = vec![
					Line::from(fill(t.tui_could_not_load, &[query.as_str()])),
					Line::from(error.clone()),
				];
				let widget = Paragraph::new(lines)
					.style(paint(self.theme.bad))
					.block(self.block(t.tui_error.to_string()));
				frame.render_widget(widget, area);
			}
			(CityEntry::Loaded(_), Some(plan)) => {
				let rows: Vec<Row> = plan
					.iter()
					.map(|(seg, scores)| {
						let (text, color) = match scores.get(self.activity) {
							Some(s) => (format::score(t, s), self.score_color(s)),
							None => ("-".to_string(), None),
						};
						Row::new(vec![
							Cell::from(format::span(t, seg.start, seg.end, self.units.time)),
							Cell::from(format::kind(t, seg.kind)),
							Cell::from(format::tags(t, &seg.tags)),
							Cell::from(text).style(paint(color)),
						])
					})
					.collect();

				let header = Row::new(vec![t.tui_when, t.tui_weather, t.tui_tags, activity])
					.style(paint(self.theme.accent).add_modifier(Modifier::BOLD));
				let table = Table::new(
					rows,
					[
						Constraint::Length(24),
						Constraint::Length(12),
						Constraint::Min(14),
						Constraint::Length(28),
					],
				)
				.header(header)
				.block(self.block(fill(t.tui_plan_title, &[activity])));
				frame.render_widget(table, area);
			}
			(CityEntry::Loaded(_), None) => {}
		}
	}

	fn draw_daily(&self, frame: &mut Frame, area: Rect) {
		let t = self.t;
		let CityEntry::Loaded(city) = &self.entries[self.city] else {
			return;
		};
		let rows: Vec<Row> = city
			.fetched
			.daily
			.iter()
			.map(|day| Row::new(vec![format::date(t, day.date), format::day_line(t, day, self.units)]))
			.collect();
		let header = Row::new(vec![t.vs_date, t.tui_forecast]).style(paint(self.theme.accent).add_modifier(Modifier::BOLD));
		let short = city.name.split(',').next().unwrap_or("");
		let table = Table::new(rows, [Constraint::Length(16), Constraint::Min(20)])
			.header(header)
			.block(self.block(fill(t.tui_daily_title, &[short])));
		frame.render_widget(table, area);
	}
}

/// The option after `current`, wrapping around. Starts at the first option if `current` is not one of them.
fn next_index<T: PartialEq>(options: &[T], current: &T) -> usize {
	options
		.iter()
		.position(|option| option == current)
		.map_or(0, |index| (index + 1) % options.len())
}

/// Plans for every loaded place. Failed places get `None`.
fn build_plans(entries: &[CityEntry], activities: &[Activity], thresholds: &SegmentThresholds) -> Vec<Option<Plan>> {
	entries
		.iter()
		.map(|entry| match entry {
			CityEntry::Loaded(city) => {
				let points = city.fetched.primary_from(city.fetched.now_local());
				Some(activity::plan(&points, activities, thresholds, MIN_BLOCK_HOURS))
			}
			CityEntry::Failed { .. } => None,
		})
		.collect()
}

fn paint(colour: Option<Rgb>) -> Style {
	match colour {
		Some(Rgb(r, g, b)) => Style::default().fg(Color::Rgb(r, g, b)),
		None => Style::default(),
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn buttons_cycle_and_wrap() {
		let options = [1u8, 2, 7];
		assert_eq!(next_index(&options, &2), 2);
		assert_eq!(next_index(&options, &7), 0);
		// A value that is not an option starts the cycle at the first one.
		assert_eq!(next_index(&options, &5), 0);
	}
}

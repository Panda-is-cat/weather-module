//! Interactive terminal UI for `wthrr tui`. Only built with `--features tui`.
//!
//! Keys: `←`/`→` (or `Tab`) switch places, `a` cycles activities, `q` quits. Data is loaded once at start-up.

use std::time::Duration;

use anyhow::{Context, Result};
use ratatui::{
	crossterm::event::{self, Event, KeyCode, KeyEventKind},
	layout::{Constraint, Direction, Layout, Rect},
	style::{Color, Modifier, Style},
	text::Line,
	widgets::{Block, Cell, Paragraph, Row, Table, Tabs},
	DefaultTerminal, Frame,
};

use crate::modules::{
	analysis::{
		activity::{self, builtin_activities, Activity, ActivityScore},
		segment::Segment,
		types::SegmentThresholds,
	},
	args::TuiArgs,
	commands::{
		common::{load_all, resolve_address, resolve_models, CityEntry, MIN_BLOCK_HOURS},
		format,
	},
	config::Config,
	theme::{Rgb, Theme},
	units::Units,
};

type Plan = Vec<(Segment, Vec<ActivityScore>)>;

pub async fn run(args: &TuiArgs, config: &Config) -> Result<()> {
	let theme = Theme::by_name(&config.tui.theme).with_context(|| {
		format!(
			"Unknown theme \"{}\". Available: {}.",
			config.tui.theme,
			Theme::names().join(", ")
		)
	})?;
	let models = resolve_models(&args.source.models, &config.analysis.models)?;
	let places = if args.places.is_empty() {
		vec![resolve_address(None, config).await?]
	} else {
		args.places.clone()
	};
	let entries = load_all(&places, &config.language, &models, args.source.days).await;

	let mut app = App::new(
		entries,
		builtin_activities(),
		config.analysis.thresholds,
		config.units,
		theme,
	);
	app.run()
}

struct App {
	entries: Vec<CityEntry>,
	/// Plan per place, computed once. `None` for places that failed to load.
	plans: Vec<Option<Plan>>,
	activities: Vec<Activity>,
	units: Units,
	theme: Theme,
	city: usize,
	activity: usize,
}

impl App {
	fn new(
		entries: Vec<CityEntry>,
		activities: Vec<Activity>,
		thresholds: SegmentThresholds,
		units: Units,
		theme: Theme,
	) -> Self {
		let plans = entries
			.iter()
			.map(|entry| match entry {
				CityEntry::Loaded(city) => {
					let points = city.fetched.primary_from(city.fetched.now_local());
					Some(activity::plan(&points, &activities, &thresholds, MIN_BLOCK_HOURS))
				}
				CityEntry::Failed { .. } => None,
			})
			.collect();

		Self {
			entries,
			plans,
			activities,
			units,
			theme,
			city: 0,
			activity: 0,
		}
	}

	fn run(&mut self) -> Result<()> {
		let mut terminal = ratatui::init();
		let result = self.event_loop(&mut terminal);
		// Restore the terminal even when drawing failed.
		ratatui::restore();
		result
	}

	fn event_loop(&mut self, terminal: &mut DefaultTerminal) -> Result<()> {
		loop {
			terminal.draw(|frame| self.draw(frame))?;

			if !event::poll(Duration::from_millis(250))? {
				continue;
			}
			let Event::Key(key) = event::read()? else {
				continue;
			};
			if key.kind != KeyEventKind::Press {
				continue;
			}
			match key.code {
				KeyCode::Char('q') | KeyCode::Esc => return Ok(()),
				KeyCode::Right | KeyCode::Tab => self.step_city(1),
				KeyCode::Left | KeyCode::BackTab => self.step_city(-1),
				KeyCode::Char('a') => self.cycle_activity(),
				_ => {}
			}
		}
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

	fn draw(&self, frame: &mut Frame) {
		let chunks = Layout::default()
			.direction(Direction::Vertical)
			.constraints([
				Constraint::Length(3),
				Constraint::Min(6),
				Constraint::Length(10),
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

		let help = format!(" ←/→ place · a activity ({}) · q quit", self.activity_name());
		frame.render_widget(Paragraph::new(help).style(paint(self.theme.text_dim)), chunks[3]);
	}

	fn draw_plan(&self, frame: &mut Frame, area: Rect) {
		let activity = self.activity_name();
		match (&self.entries[self.city], &self.plans[self.city]) {
			(CityEntry::Failed { query, error }, _) => {
				let lines = vec![
					Line::from(format!("Could not load {query}.")),
					Line::from(error.clone()),
				];
				let widget = Paragraph::new(lines)
					.style(paint(self.theme.bad))
					.block(self.block(" Error ".to_string()));
				frame.render_widget(widget, area);
			}
			(CityEntry::Loaded(_), Some(plan)) => {
				let rows: Vec<Row> = plan
					.iter()
					.map(|(seg, scores)| {
						let (text, color) = match scores.get(self.activity) {
							Some(s) => (format::score(s), self.score_color(s)),
							None => ("-".to_string(), None),
						};
						Row::new(vec![
							Cell::from(format::span(seg.start, seg.end, self.units.time)),
							Cell::from(format::kind(seg.kind)),
							Cell::from(format::tags(&seg.tags)),
							Cell::from(text).style(paint(color)),
						])
					})
					.collect();

				let header = Row::new(vec!["When", "Weather", "Tags", activity])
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
				.block(self.block(format!(" Plan · {activity} ")));
				frame.render_widget(table, area);
			}
			(CityEntry::Loaded(_), None) => {}
		}
	}

	fn draw_daily(&self, frame: &mut Frame, area: Rect) {
		let CityEntry::Loaded(city) = &self.entries[self.city] else {
			return;
		};
		let rows: Vec<Row> = city
			.fetched
			.daily
			.iter()
			.map(|day| Row::new(vec![format::date(day.date), format::day_line(day, self.units)]))
			.collect();
		let header = Row::new(vec!["Date", "Forecast"]).style(paint(self.theme.accent).add_modifier(Modifier::BOLD));
		let table = Table::new(rows, [Constraint::Length(16), Constraint::Min(20)])
			.header(header)
			.block(self.block(format!(" Daily · {} ", city.name.split(',').next().unwrap_or(""))));
		frame.render_widget(table, area);
	}
}

fn paint(colour: Option<Rgb>) -> Style {
	match colour {
		Some(Rgb(r, g, b)) => Style::default().fg(Color::Rgb(r, g, b)),
		None => Style::default(),
	}
}

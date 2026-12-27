//! `wthrr serve`: a small JSON API on localhost for `plan` and `where`.
//!
//! Routes (GET only):
//!
//! - `/healthz`: `{"ok": true}`
//! - `/api/plan?place=PLACE&days=2&activity=run,walk&models=best_match`: the plan for one place
//! - `/api/where?places=A,B&days=2&activity=run,cycle`: places ranked by their best window
//!
//! Errors come back as `{"error": "..."}` with status 400 (bad input or a failed lookup), 404 or 405. The API has
//! no authentication, so it binds to `127.0.0.1` unless `--bind` says otherwise. Responses are not cached: every
//! request calls Open-Meteo.

use std::{cmp::Ordering, collections::HashMap, time::Duration};

use anyhow::{bail, Context, Result};
use reqwest::Url;
use serde_json::{json, Value};
use tokio::{
	io::{AsyncReadExt, AsyncWriteExt},
	net::{TcpListener, TcpStream},
};

use crate::modules::{
	analysis::activity,
	args::ServeArgs,
	config::{expand_alias, Config},
};

use super::{
	common::{
		configured_activities, expand_places, load_all, load_city, resolve_models, select_activities, CityEntry,
		MIN_BLOCK_HOURS,
	},
	rank,
};

/// Largest request head the server reads.
const MAX_HEAD_BYTES: usize = 8 * 1024;
/// How long a client may take to send its request.
const READ_TIMEOUT: Duration = Duration::from_secs(5);

pub async fn run(args: &ServeArgs, config: &Config) -> Result<()> {
	let listener = TcpListener::bind((args.bind.as_str(), args.port))
		.await
		.with_context(|| format!("Could not listen on {}:{}.", args.bind, args.port))?;
	println!("wthrr API listening on http://{}:{} (Ctrl+C to stop)", args.bind, args.port);

	loop {
		let (stream, _) = listener.accept().await?;
		let config = config.clone();
		tokio::spawn(async move {
			// A failed connection affects only that client.
			let _ = handle(stream, &config).await;
		});
	}
}

async fn handle(mut stream: TcpStream, config: &Config) -> Result<()> {
	let head = match tokio::time::timeout(READ_TIMEOUT, read_head(&mut stream)).await {
		Ok(head) => head?,
		Err(_) => return Ok(()),
	};
	let (status, body) = match parse_request_line(&head) {
		None => (400, error("Bad request.")),
		Some(("GET", target)) => route(target, config).await,
		Some(_) => (405, error("Only GET is supported.")),
	};
	write_response(&mut stream, status, &body).await
}

/// Read until the blank line that ends the request head, or until the size limit.
async fn read_head(stream: &mut TcpStream) -> Result<String> {
	let mut buf: Vec<u8> = Vec::with_capacity(1024);
	let mut chunk = [0_u8; 1024];
	while buf.len() < MAX_HEAD_BYTES && !buf.windows(4).any(|w| w == b"\r\n\r\n") {
		let n = stream.read(&mut chunk).await?;
		if n == 0 {
			break;
		}
		buf.extend_from_slice(&chunk[..n]);
	}
	Ok(String::from_utf8_lossy(&buf).into_owned())
}

fn parse_request_line(head: &str) -> Option<(&str, &str)> {
	let mut parts = head.lines().next()?.split_whitespace();
	let method = parts.next()?;
	let target = parts.next()?;
	Some((method, target))
}

async fn route(target: &str, config: &Config) -> (u16, Value) {
	let Ok(url) = Url::parse(&format!("http://localhost{target}")) else {
		return (400, error("Bad request target."));
	};
	let query: HashMap<String, String> = url
		.query_pairs()
		.map(|(k, v)| (k.into_owned(), v.into_owned()))
		.collect();

	let result = match url.path() {
		"/healthz" => return (200, json!({ "ok": true })),
		"/api/plan" => plan_api(&query, config).await,
		"/api/where" => where_api(&query, config).await,
		_ => return (404, error("Not found.")),
	};
	match result {
		Ok(body) => (200, body),
		Err(err) => (400, error(&format!("{err:#}"))),
	}
}

fn error(message: &str) -> Value {
	json!({ "error": message })
}

async fn write_response(stream: &mut TcpStream, status: u16, body: &Value) -> Result<()> {
	let payload = body.to_string();
	let reason = match status {
		200 => "OK",
		400 => "Bad Request",
		404 => "Not Found",
		405 => "Method Not Allowed",
		_ => "Error",
	};
	let head = format!(
		"HTTP/1.1 {status} {reason}\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
		payload.len()
	);
	stream.write_all(head.as_bytes()).await?;
	stream.write_all(payload.as_bytes()).await?;
	stream.shutdown().await?;
	Ok(())
}

/// A comma-separated query value as a list. Missing or empty means no items.
fn list(query: &HashMap<String, String>, key: &str) -> Vec<String> {
	query
		.get(key)
		.map(|raw| {
			raw.split(',')
				.map(str::trim)
				.filter(|s| !s.is_empty())
				.map(str::to_string)
				.collect()
		})
		.unwrap_or_default()
}

/// `days`, from 1 to 16. Defaults to 2.
fn days(query: &HashMap<String, String>) -> Result<u8> {
	let Some(raw) = query.get("days") else {
		return Ok(2);
	};
	let days: u8 = raw.parse().context("days must be a whole number.")?;
	if !(1..=16).contains(&days) {
		bail!("days must be between 1 and 16.");
	}
	Ok(days)
}

async fn plan_api(query: &HashMap<String, String>, config: &Config) -> Result<Value> {
	let place = query.get("place").filter(|p| !p.is_empty()).context("Missing place=.")?;
	let days = days(query)?;
	let models = resolve_models(&list(query, "models"), &config.analysis.models)?;
	let activities = select_activities(&list(query, "activity"), &configured_activities(config)?)?;
	let address = expand_alias(place, &config.places);

	let city = load_city(address, &config.language, &models, days).await?;
	let now = city.fetched.now_local();
	let points = city.fetched.primary_from(now);
	if points.is_empty() {
		bail!("No forecast hours left for {}.", city.name);
	}

	let plan = activity::plan(&points, &activities, &config.analysis.thresholds, MIN_BLOCK_HOURS);
	let segments: Vec<Value> = plan
		.iter()
		.map(|(seg, scores)| {
			let activity_scores: Vec<Value> = activities
				.iter()
				.zip(scores)
				.map(|(act, score)| {
					json!({
						"id": act.id,
						"name": act.name,
						"score": score.score.round(),
						"stars": score.stars(),
						"blocked": score.blocked,
						"reasons": score.reasons,
					})
				})
				.collect();
			json!({
				"start": seg.start,
				"end": seg.end,
				"kind": seg.kind,
				"tags": seg.tags,
				"activities": activity_scores,
			})
		})
		.collect();

	Ok(json!({
		"place": city.name,
		"days": days,
		"models": models,
		"segments": segments,
	}))
}

async fn where_api(query: &HashMap<String, String>, config: &Config) -> Result<Value> {
	let requested = list(query, "places");
	if requested.is_empty() {
		bail!("Missing places=, e.g. places=Berlin,Paris.");
	}
	let days = days(query)?;
	let models = resolve_models(&list(query, "models"), &config.analysis.models)?;
	let activities = select_activities(&list(query, "activity"), &configured_activities(config)?)?;
	let places = expand_places(&requested, &config.places);

	let mut ranked: Vec<(f32, Value)> = Vec::new();
	let mut failed: Vec<Value> = Vec::new();
	for entry in load_all(&places, &config.language, &models, days).await {
		match entry {
			CityEntry::Loaded(city) => match rank::best_window(&city, &activities, &config.analysis.thresholds) {
				Some(best) => ranked.push((
					best.score,
					json!({
						"place": best.name,
						"score": best.score.round(),
						"stars": best.stars,
						"activity": best.activity,
						"start": best.start,
						"end": best.end,
						"kind": best.kind,
					}),
				)),
				None => failed.push(json!({ "query": city.query, "error": "no forecast hours left" })),
			},
			CityEntry::Failed { query: failed_query, error } => {
				failed.push(json!({ "query": failed_query, "error": error }));
			}
		}
	}

	ranked.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(Ordering::Equal));
	let ranked: Vec<Value> = ranked.into_iter().map(|(_, value)| value).collect();

	Ok(json!({
		"days": days,
		"models": models,
		"ranked": ranked,
		"failed": failed,
	}))
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn request_line_is_split() {
		assert_eq!(
			parse_request_line("GET /healthz HTTP/1.1\r\nHost: x\r\n\r\n"),
			Some(("GET", "/healthz"))
		);
		assert_eq!(parse_request_line(""), None);
	}

	#[test]
	fn query_lists_and_days_are_read() {
		let url = Url::parse("http://localhost/api/where?places=Berlin,%20Paris&days=3").unwrap();
		let query: HashMap<String, String> = url
			.query_pairs()
			.map(|(k, v)| (k.into_owned(), v.into_owned()))
			.collect();
		assert_eq!(list(&query, "places"), vec!["Berlin".to_string(), "Paris".to_string()]);
		assert_eq!(days(&query).unwrap(), 3);

		let bad: HashMap<String, String> = HashMap::from([("days".to_string(), "20".to_string())]);
		assert!(days(&bad).is_err());
		let none: HashMap<String, String> = HashMap::new();
		assert_eq!(days(&none).unwrap(), 2);
	}
}

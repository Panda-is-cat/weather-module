//! Hourly segmentation: turn a sequence of [`HourlyPoint`]s into merged time
//! blocks of uniform weather kind + tags.
//!
//! Step 1 (classify) and Step 2 (coalesce) of the `wthrr plan` design. Activity
//! scoring lives in [`super::activity`].

use super::types::{HourTag, HourlyPoint, SegmentThresholds, WeatherKind};
use chrono::{Duration, NaiveDateTime};

/// A contiguous block of hours sharing the same primary kind and tag set.
#[derive(Debug, Clone, PartialEq)]
pub struct Segment {
	pub start: NaiveDateTime,
	pub end: NaiveDateTime,
	pub kind: WeatherKind,
	pub tags: Vec<HourTag>,
	/// Indices into the source hourly series.
	pub hours: Vec<usize>,
}

impl Segment {
	pub fn duration_hours(&self) -> f64 {
		(self.end - self.start).num_minutes() as f64 / 60.0
	}

	pub fn has_tag(&self, tag: HourTag) -> bool {
		self.tags.contains(&tag)
	}

	pub fn is_kind(&self, kind: WeatherKind) -> bool {
		self.kind == kind
	}

	/// Thunderstorm / rain / snow / fog blocks are never silently absorbed.
	pub fn is_risk(&self) -> bool {
		is_risk_kind(self.kind)
	}
}

fn is_risk_kind(kind: WeatherKind) -> bool {
	matches!(
		kind,
		WeatherKind::Thunderstorm | WeatherKind::Rain | WeatherKind::Snow | WeatherKind::Fog
	)
}

/// Classify one hour into its primary kind.
///
/// Precedence follows the plan: Thunderstorm > Snow > Rain > Fog > Clear >
/// Cloudy > Overcast. Rain/snow codes that carry no measurable precipitation
/// are downgraded to a cloud class, since the code is often stale.
pub fn classify(point: &HourlyPoint, t: &SegmentThresholds) -> WeatherKind {
	let base = point.kind();
	match base {
		WeatherKind::Rain | WeatherKind::Snow => {
			if point.precipitation < t.precip_min {
				cloud_class(point, t, WeatherKind::Overcast)
			} else {
				base
			}
		}
		WeatherKind::Clear | WeatherKind::Cloudy | WeatherKind::Overcast => {
			cloud_class(point, t, base)
		}
		other => other, // Thunderstorm, Fog
	}
}

/// Pick Clear / Cloudy / Overcast from cloud cover when available; otherwise
/// fall back to `fallback` (the class implied by the WMO code).
fn cloud_class(point: &HourlyPoint, t: &SegmentThresholds, fallback: WeatherKind) -> WeatherKind {
	match point.cloud_cover {
		Some(cc) if cc >= t.overcast_cloud => WeatherKind::Overcast,
		Some(cc) if cc >= t.clear_cloud => WeatherKind::Cloudy,
		Some(_) => WeatherKind::Clear,
		None => fallback,
	}
}

/// Sorted, de-duplicated tag set for one hour.
fn hour_tags(p: &HourlyPoint, t: &SegmentThresholds) -> Vec<HourTag> {
	let mut tags = p.tags(t);
	tags.sort_by_key(|k| *k as u8);
	tags.dedup();
	tags
}

/// Segment a full hourly series. Adjacent hours with identical kind and tag set
/// are merged into one block.
pub fn segmentize(points: &[HourlyPoint], t: &SegmentThresholds) -> Vec<Segment> {
	let mut segments: Vec<Segment> = Vec::new();

	for (i, p) in points.iter().enumerate() {
		let kind = classify(p, t);
		let tags = hour_tags(p, t);
		let end = p.time + Duration::hours(1);

		if let Some(last) = segments.last_mut() {
			if last.kind == kind && last.tags == tags {
				last.end = end;
				last.hours.push(i);
				continue;
			}
		}
		segments.push(Segment {
			start: p.time,
			end,
			kind,
			tags,
			hours: vec![i],
		});
	}

	segments
}

/// Absorb short non-risk blocks into the preceding non-risk block. Risk blocks
/// are always kept, whatever their length. `min_block_h` is the shortest block
/// we keep on its own.
pub fn coalesce(segments: Vec<Segment>, min_block_h: f64) -> Vec<Segment> {
	let mut out: Vec<Segment> = Vec::with_capacity(segments.len());

	for seg in segments {
		let seg_is_risk = seg.is_risk();
		let short = seg.duration_hours() < min_block_h;

		match out.last_mut() {
			Some(prev) if short && !seg_is_risk && !prev.is_risk() => {
				// Keep prev.kind; union tags; extend span.
				prev.end = seg.end;
				prev.hours.extend(seg.hours);
				for tag in seg.tags {
					if !prev.tags.contains(&tag) {
						prev.tags.push(tag);
					}
				}
				prev.tags.sort_by_key(|k| *k as u8);
			}
			_ => out.push(seg),
		}
	}

	out
}

#[cfg(test)]
mod tests {
	use super::*;
	use chrono::NaiveDate;

	fn pt(hour: u32, code: u8, apparent: f32, precip: f32, day: bool) -> HourlyPoint {
		let time = NaiveDate::from_ymd_opt(2025, 1, 1)
			.unwrap()
			.and_hms_opt(hour, 0, 0)
			.unwrap();
		HourlyPoint {
			time,
			temperature: apparent - 1.0,
			apparent_temperature: apparent,
			precipitation: precip,
			precipitation_probability: if precip > 0.0 { 60 } else { 0 },
			weather_code: code,
			cloud_cover: None,
			wind_speed: 5.0,
			wind_direction: 0.0,
			uv_index: None,
			is_day: day,
		}
	}

	#[test]
	fn classifies_from_code() {
		let t = SegmentThresholds::default();
		assert_eq!(classify(&pt(0, 95, 20.0, 2.0, true), &t), WeatherKind::Thunderstorm);
		assert_eq!(classify(&pt(0, 71, 0.0, 1.0, true), &t), WeatherKind::Snow);
		assert_eq!(classify(&pt(0, 61, 20.0, 1.0, true), &t), WeatherKind::Rain);
		assert_eq!(classify(&pt(0, 0, 20.0, 0.0, true), &t), WeatherKind::Clear);
		assert_eq!(classify(&pt(0, 3, 20.0, 0.0, true), &t), WeatherKind::Overcast);
	}

	#[test]
	fn rain_without_precip_downgrades_to_cloud() {
		let t = SegmentThresholds::default();
		assert_eq!(classify(&pt(0, 61, 20.0, 0.0, true), &t), WeatherKind::Overcast);
	}

	#[test]
	fn cloud_cover_refines_clear_and_cloudy() {
		let t = SegmentThresholds::default();
		let mut p = pt(0, 2, 20.0, 0.0, true);
		p.cloud_cover = Some(10.0);
		assert_eq!(classify(&p, &t), WeatherKind::Clear);
		p.cloud_cover = Some(50.0);
		assert_eq!(classify(&p, &t), WeatherKind::Cloudy);
		p.cloud_cover = Some(90.0);
		assert_eq!(classify(&p, &t), WeatherKind::Overcast);
	}

	#[test]
	fn merges_adjacent_same() {
		let t = SegmentThresholds::default();
		let pts = vec![
			pt(0, 0, 20.0, 0.0, true),
			pt(1, 0, 21.0, 0.0, true),
			pt(2, 3, 20.0, 0.0, true),
		];
		let segs = segmentize(&pts, &t);
		assert_eq!(segs.len(), 2);
		assert_eq!(segs[0].duration_hours(), 2.0);
		assert_eq!(segs[0].kind, WeatherKind::Clear);
		assert_eq!(segs[1].kind, WeatherKind::Overcast);
	}

	#[test]
	fn night_tag_and_risk_preserved() {
		let t = SegmentThresholds::default();
		let pts = vec![pt(23, 95, 18.0, 3.0, false)];
		let segs = segmentize(&pts, &t);
		assert_eq!(segs.len(), 1);
		assert!(segs[0].is_kind(WeatherKind::Thunderstorm));
		assert!(segs[0].has_tag(HourTag::Night));
	}

	#[test]
	fn coalesce_absorbs_short_nonrisk_but_keeps_risk() {
		let t = SegmentThresholds::default();
		let pts = vec![
			pt(0, 0, 20.0, 0.0, true),
			pt(1, 3, 20.0, 0.0, true),  // 1h overcast, absorbed into clear
			pt(2, 0, 20.0, 0.0, true),
			pt(3, 95, 18.0, 3.0, true), // 1h thunderstorm, risk: kept
		];
		let segs = coalesce(segmentize(&pts, &t), 2.0);
		assert_eq!(segs.len(), 2);
		assert_eq!(segs[0].kind, WeatherKind::Clear);
		assert_eq!(segs[0].duration_hours(), 3.0);
		assert_eq!(segs[1].kind, WeatherKind::Thunderstorm);
	}
}

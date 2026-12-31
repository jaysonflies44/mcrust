//! G7 day-timeline evaluation (platform glue): parses the
//! runtime-extracted OG `data/minecraft/timeline/day.json`
//! and evaluates the visual tracks G7 consumes (sky/fog
//! colour multipliers, sky-light level/factor/colour,
//! sun/moon/star angles, star brightness, sunrise/sunset
//! colour). Keyframe interpolation is linear with wrap
//! over the period; the angle tracks carry the OG
//! cubic-bezier ease `[0.362, 0.241, 0.638, 0.759]`, solved
//! numerically. Modifier semantics for the consumed
//! tracks: multiply tracks scale the dimension/biome base
//! value (applied by callers), star brightness is a
//! maximum against its default 0, sunrise colour replaces
//! (no modifier in the JSON). Timeline classes themselves
//! are not ported; this is the stated subset.

use std::collections::BTreeMap;

use super::json::{self, Value};

#[derive(Clone, Debug)]
struct Keyframe {
    ticks: i64,
    value: TrackValue,
}

#[derive(Clone, Copy, Debug)]
enum TrackValue {
    Number(f32),
    Color([f32; 4]),
}

#[derive(Clone, Debug)]
struct Track {
    keyframes: Vec<Keyframe>,
    cubic_bezier: Option<[f32; 4]>,
}

#[derive(Clone, Debug)]
pub struct DayCycle {
    pub period_ticks: i64,
    tracks: BTreeMap<String, Track>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DayState {
    pub tick: i64,
    /// minecraft:gameplay/sky_light_level multiplier.
    pub sky_light_level_multiplier: f32,
    /// (int)(15 - 15*multiplier), OG Level.updateSkyBrightness.
    pub sky_darken: i32,
    pub fog_color_multiplier: [f32; 3],
    pub sky_color_multiplier: [f32; 3],
    pub sky_light_color_multiplier: [f32; 3],
    pub sky_light_factor: f32,
    pub sun_angle_deg: f32,
    pub moon_angle_deg: f32,
    pub star_angle_deg: f32,
    pub star_brightness: f32,
    /// ARGB sunrise/sunset colour, alpha included.
    pub sunrise_color: [f32; 4],
}

impl DayCycle {
    pub fn from_json(text: &str) -> Result<Self, String> {
        let root = json::parse(text).map_err(|e| format!("day timeline: {e}"))?;
        let period_ticks = root
            .get("period_ticks")
            .and_then(as_f64)
            .map(|v| v as i64)
            .unwrap_or(24000);
        let tracks_obj = root
            .get("tracks")
            .and_then(Value::as_object)
            .ok_or("day timeline: missing tracks")?;
        let mut tracks = BTreeMap::new();
        for (name, track_value) in tracks_obj {
            let Some(frames) = track_value.get("keyframes").and_then(Value::as_array) else {
                continue;
            };
            let mut keyframes = Vec::new();
            for frame in frames {
                let Some(ticks) = frame.get("ticks").and_then(as_f64) else {
                    continue;
                };
                let value = match frame.get("value") {
                    Some(Value::Number(n)) => TrackValue::Number(*n as f32),
                    Some(Value::String(s)) => match parse_color(s) {
                        Some(c) => TrackValue::Color(c),
                        None => continue,
                    },
                    _ => continue,
                };
                keyframes.push(Keyframe {
                    ticks: ticks as i64,
                    value,
                });
            }
            if keyframes.is_empty() {
                continue;
            }
            let cubic_bezier = track_value
                .get("ease")
                .and_then(|e| e.get("cubic_bezier"))
                .and_then(Value::as_array)
                .and_then(|a| {
                    if a.len() == 4 {
                        Some([
                            as_f64(&a[0])? as f32,
                            as_f64(&a[1])? as f32,
                            as_f64(&a[2])? as f32,
                            as_f64(&a[3])? as f32,
                        ])
                    } else {
                        None
                    }
                });
            tracks.insert(
                name.clone(),
                Track {
                    keyframes,
                    cubic_bezier,
                },
            );
        }
        Ok(Self {
            period_ticks,
            tracks,
        })
    }

    fn evaluate(&self, name: &str, tick: i64) -> Option<TrackValue> {
        let track = self.tracks.get(name)?;
        let period = self.period_ticks.max(1);
        let t = tick.rem_euclid(period);
        let frames = &track.keyframes;
        // Find the segment [a, b) containing t, wrapping.
        // Duplicate-tick keyframes (angle tracks: two frames
        // at 6000) form the wrap segment 6000 -> 6000+period.
        let n = frames.len();
        for i in 0..n {
            let a = &frames[i];
            let b = &frames[(i + 1) % n];
            let start = a.ticks;
            let mut end = b.ticks;
            if end <= start {
                end += period;
            }
            let mut tt = t;
            if tt < start {
                tt += period;
            }
            if tt >= start && tt < end {
                let span = (end - start) as f32;
                let mut frac = if span > 0.0 {
                    (tt - start) as f32 / span
                } else {
                    0.0
                };
                if let Some(bezier) = track.cubic_bezier {
                    frac = cubic_bezier_ease(bezier, frac);
                }
                return Some(lerp_value(a.value, b.value, frac));
            }
        }
        Some(frames[0].value)
    }

    fn number(&self, name: &str, tick: i64, default: f32) -> f32 {
        match self.evaluate(name, tick) {
            Some(TrackValue::Number(v)) => v,
            _ => default,
        }
    }

    fn color(&self, name: &str, tick: i64, default: [f32; 4]) -> [f32; 4] {
        match self.evaluate(name, tick) {
            Some(TrackValue::Color(c)) => c,
            _ => default,
        }
    }

    pub fn state_at(&self, game_time: i64) -> DayState {
        let tick = game_time.rem_euclid(self.period_ticks.max(1));
        let sky_mult = self.number("minecraft:gameplay/sky_light_level", tick, 1.0);
        let fog = self.color("minecraft:visual/fog_color", tick, [1.0; 4]);
        let sky = self.color("minecraft:visual/sky_color", tick, [1.0; 4]);
        let sky_light_color = self.color("minecraft:visual/sky_light_color", tick, [1.0; 4]);
        DayState {
            tick,
            sky_light_level_multiplier: sky_mult,
            sky_darken: (15.0f32 - 15.0f32 * sky_mult) as i32,
            fog_color_multiplier: [fog[1], fog[2], fog[3]],
            sky_color_multiplier: [sky[1], sky[2], sky[3]],
            sky_light_color_multiplier: [
                sky_light_color[1],
                sky_light_color[2],
                sky_light_color[3],
            ],
            sky_light_factor: self.number("minecraft:visual/sky_light_factor", tick, 1.0),
            sun_angle_deg: self.number("minecraft:visual/sun_angle", tick, 0.0),
            moon_angle_deg: self.number("minecraft:visual/moon_angle", tick, 180.0),
            star_angle_deg: self.number("minecraft:visual/star_angle", tick, 0.0),
            star_brightness: self
                .number("minecraft:visual/star_brightness", tick, 0.0)
                .max(0.0),
            sunrise_color: self.color(
                "minecraft:visual/sunrise_sunset_color",
                tick,
                [0.0, 1.0, 0.9, 0.2],
            ),
        }
    }
}

fn lerp_value(a: TrackValue, b: TrackValue, frac: f32) -> TrackValue {
    match (a, b) {
        (TrackValue::Number(x), TrackValue::Number(y)) => TrackValue::Number(x + (y - x) * frac),
        (TrackValue::Color(x), TrackValue::Color(y)) => {
            let mut out = [0.0; 4];
            for i in 0..4 {
                out[i] = x[i] + (y[i] - x[i]) * frac;
            }
            TrackValue::Color(out)
        }
        (other, _) => other,
    }
}

/// `#rrggbb` or `#aarrggbb` to [a, r, g, b] floats.
fn parse_color(text: &str) -> Option<[f32; 4]> {
    let hex = text.strip_prefix('#')?;
    let value = u32::from_str_radix(hex, 16).ok()?;
    match hex.len() {
        6 => Some([
            1.0,
            ((value >> 16) & 0xFF) as f32 / 255.0,
            ((value >> 8) & 0xFF) as f32 / 255.0,
            (value & 0xFF) as f32 / 255.0,
        ]),
        8 => Some([
            ((value >> 24) & 0xFF) as f32 / 255.0,
            ((value >> 16) & 0xFF) as f32 / 255.0,
            ((value >> 8) & 0xFF) as f32 / 255.0,
            (value & 0xFF) as f32 / 255.0,
        ]),
        _ => None,
    }
}

/// Cubic-bezier easing y(x) with control points
/// (x1,y1),(x2,y2), endpoints (0,0),(1,1); Newton solve.
pub fn cubic_bezier_ease(control: [f32; 4], x: f32) -> f32 {
    let [x1, y1, x2, y2] = control;
    let x = x.clamp(0.0, 1.0);
    let mut t = x;
    for _ in 0..8 {
        let err = bezier_component(x1, x2, t) - x;
        if err.abs() < 1e-6 {
            break;
        }
        let deriv = bezier_derivative(x1, x2, t);
        if deriv.abs() < 1e-6 {
            break;
        }
        t = (t - err / deriv).clamp(0.0, 1.0);
    }
    bezier_component(y1, y2, t)
}

fn bezier_component(p1: f32, p2: f32, t: f32) -> f32 {
    let u = 1.0 - t;
    3.0 * u * u * t * p1 + 3.0 * u * t * t * p2 + t * t * t
}

fn bezier_derivative(p1: f32, p2: f32, t: f32) -> f32 {
    let u = 1.0 - t;
    3.0 * u * u * p1 + 6.0 * u * t * (p2 - p1) + 3.0 * t * t * (1.0 - p2)
}

fn as_f64(value: &Value) -> Option<f64> {
    match value {
        Value::Number(n) => Some(*n),
        _ => None,
    }
}

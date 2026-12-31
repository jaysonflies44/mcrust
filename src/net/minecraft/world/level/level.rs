//! Port of `net/minecraft/world/level/Level` — C4 subset,
//! TESTED_PARTIAL (sky-brightness members only; the class itself
//! lands with Phase 7/10 world work).
//!
//! Decompiled individually + bytecode-checked 2026-12-30.
//! updateSkyBrightness: skyDarken = (int)(15.0F -
//! environmentAttributes SKY_LIGHT_LEVEL dimension value).
//! SKY_LIGHT_LEVEL (EnvironmentAttributes): float, default 15.0,
//! range 0..15, not positional, syncable. Overworld day timeline
//! (data/minecraft/timeline/day.json, period 24000) multiplies it:
//! keyframes 133->1.0, 11867->1.0, 13670->0.26666668,
//! 22330->0.26666668 (modifier multiply), so daytime value 15.0
//! (skyDarken 0) and night 15*0.26666668 ~= 4.0 in f32
//! (skyDarken 11 after the (int) cast). Timeline interpolation itself is
//! Phase 9.9, deferred; C5 rendering takes sky_darken as input.
//! isBrightOutside: !hasFixedTime && skyDarken < 4;
//! isDarkOutside: !hasFixedTime && !isBrightOutside.

pub const SKY_LIGHT_LEVEL_DEFAULT: f32 = 15.0;
pub const SKY_LIGHT_LEVEL_MIN: f32 = 0.0;
pub const SKY_LIGHT_LEVEL_MAX: f32 = 15.0;
/// data/minecraft/timeline/day.json sky_light_level track.
pub const DAY_TIMELINE_PERIOD_TICKS: i64 = 24000;
pub const SKY_LIGHT_LEVEL_DAY_KEYFRAMES: [(i64, f32); 4] = [
    (133, 1.0),
    (11867, 1.0),
    (13670, 0.26666668),
    (22330, 0.26666668),
];

#[derive(Clone, Copy, Debug, Default)]
pub struct SkyBrightness {
    sky_darken: i32,
}

impl SkyBrightness {
    pub fn new() -> Self {
        Self { sky_darken: 0 }
    }

    /// Level.updateSkyBrightness with the resolved
    /// SKY_LIGHT_LEVEL dimension value.
    pub fn update_sky_brightness(&mut self, sky_light_level: f32) {
        self.sky_darken = (15.0f32 - sky_light_level) as i32;
    }

    pub fn get_sky_darken(&self) -> i32 {
        self.sky_darken
    }

    pub fn is_bright_outside(&self, has_fixed_time: bool) -> bool {
        !has_fixed_time && self.sky_darken < 4
    }

    pub fn is_dark_outside(&self, has_fixed_time: bool) -> bool {
        !has_fixed_time && !self.is_bright_outside(has_fixed_time)
    }
}

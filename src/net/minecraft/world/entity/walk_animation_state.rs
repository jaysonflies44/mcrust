//! Port of `net/minecraft/world/entity/WalkAnimationState`
//! — G7, TESTED_PARTIAL. Decompiled 2026-12-31, exact.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WalkAnimationState {
    speed_old: f32,
    speed: f32,
    position: f32,
    position_scale: f32,
}

impl Default for WalkAnimationState {
    fn default() -> Self {
        Self {
            speed_old: 0.0,
            speed: 0.0,
            position: 0.0,
            position_scale: 1.0,
        }
    }
}

impl WalkAnimationState {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn set_speed(&mut self, speed: f32) {
        self.speed = speed;
    }
    pub fn update(&mut self, target_speed: f32, factor: f32, position_scale: f32) {
        self.speed_old = self.speed;
        self.speed += (target_speed - self.speed) * factor;
        self.position += self.speed;
        self.position_scale = position_scale;
    }
    pub fn stop(&mut self) {
        self.speed_old = 0.0;
        self.speed = 0.0;
        self.position = 0.0;
    }
    pub fn speed(&self) -> f32 {
        self.speed
    }
    pub fn speed_partial(&self, partial_ticks: f32) -> f32 {
        (self.speed_old + (self.speed - self.speed_old) * partial_ticks).min(1.0)
    }
    pub fn position(&self) -> f32 {
        self.position * self.position_scale
    }
    pub fn position_partial(&self, partial_ticks: f32) -> f32 {
        (self.position - self.speed * (1.0 - partial_ticks)) * self.position_scale
    }
    pub fn is_moving(&self) -> bool {
        self.speed > 1.0e-5
    }
}

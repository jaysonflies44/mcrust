//! Port of `net/minecraft/world/level/levelgen/synth/GradientNoise$Gradient`
//! — C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gradient {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl Gradient {
    pub const fn new(x: i32, y: i32, z: i32) -> Gradient {
        Gradient { x, y, z }
    }

    /// `dot(double, double, double)`
    pub fn dot_f64(&self, x: f64, y: f64, z: f64) -> f64 {
        self.x as f64 * x + self.y as f64 * y + self.z as f64 * z
    }

    /// `dot(float, float, float)`
    pub fn dot(&self, x: f32, y: f32, z: f32) -> f32 {
        self.x as f32 * x + self.y as f32 * y + self.z as f32 * z
    }

    pub fn dot_xz(&self, x: f32, z: f32) -> f32 {
        self.x as f32 * x + self.z as f32 * z
    }
}

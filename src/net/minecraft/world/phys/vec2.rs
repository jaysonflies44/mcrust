//! Partial port of `net/minecraft/world/phys/Vec2` — C6,
//! TESTED_PARTIAL. Decompiled individually 2026-12-30.
//! Subset used by ClientInput/LocalPlayer.modifyInput: fields,
//! ZERO, scale, length/lengthSquared, normalized, dot.
//! Codecs/rotations deferred.

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub const ZERO: Vec2 = Vec2::new(0.0, 0.0);
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
    pub fn scale(self, s: f32) -> Vec2 {
        Vec2::new(self.x * s, self.y * s)
    }
    pub fn length_squared(self) -> f32 {
        self.x * self.x + self.y * self.y
    }
    pub fn length(self) -> f32 {
        self.length_squared().sqrt()
    }
    pub fn normalized(self) -> Vec2 {
        let len = self.length();
        if len < 1.0e-5 {
            Vec2::ZERO
        } else {
            Vec2::new(self.x / len, self.y / len)
        }
    }
    pub fn dot(self, v: Vec2) -> f32 {
        self.x * v.x + self.y * v.y
    }
}

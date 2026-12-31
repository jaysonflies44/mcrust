//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/op/upscale/Upscaler$Coefficients$Linear`
//! — C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Linear {
    pub c1: f32,
    pub c2: f32,
}

impl Linear {
    pub fn new(c1: f32, c2: f32) -> Linear {
        Linear { c1, c2 }
    }

    pub fn multiply(&self, samples: &[f32], start_index: usize, stride: usize) -> f32 {
        self.c1 * samples[start_index] + self.c2 * samples[start_index + stride]
    }

    pub fn as_array(&self) -> [f32; 2] {
        [self.c1, self.c2]
    }
}

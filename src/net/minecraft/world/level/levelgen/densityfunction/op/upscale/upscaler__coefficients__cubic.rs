//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/op/upscale/Upscaler$Coefficients$Cubic`
//! — C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cubic {
    pub c1: f32,
    pub c2: f32,
    pub c3: f32,
    pub c4: f32,
}

impl Cubic {
    pub fn new(c1: f32, c2: f32, c3: f32, c4: f32) -> Cubic {
        Cubic { c1, c2, c3, c4 }
    }

    pub fn multiply(&self, samples: &[f32], start_index: usize, stride: usize) -> f32 {
        self.c1 * samples[start_index]
            + self.c2 * samples[start_index + stride]
            + self.c3 * samples[start_index + 2 * stride]
            + self.c4 * samples[start_index + 3 * stride]
    }

    pub fn as_array(&self) -> [f32; 4] {
        [self.c1, self.c2, self.c3, self.c4]
    }
}

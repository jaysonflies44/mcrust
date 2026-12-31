//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/op/upscale/Upscaler$Coefficients$Nearest`
//! — C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Nearest;

impl Nearest {
    pub fn multiply(&self, samples: &[f32], start_index: usize, _stride: usize) -> f32 {
        samples[start_index]
    }

    pub fn as_array(&self) -> [f32; 1] {
        [1.0]
    }
}

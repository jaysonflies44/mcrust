//! Port of
//! `net/minecraft/world/level/levelgen/synth/NormalNoise$OctaveInfo` —
//! C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OctaveInfo {
    pub octave_index: i32,
    pub frequency: f64,
    pub amplitude: f64,
}

impl OctaveInfo {
    pub fn new(octave_index: i32, frequency: f64, amplitude: f64) -> OctaveInfo {
        OctaveInfo {
            octave_index,
            frequency,
            amplitude,
        }
    }

    pub fn seed(&self) -> String {
        format!("octave_{}", self.octave_index)
    }

    pub fn abs_amplitude(&self) -> f64 {
        self.amplitude.abs()
    }
}

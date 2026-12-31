//! Port of
//! `net/minecraft/world/level/levelgen/synth/NormalNoise$Builder` —
//! C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30.

use crate::net::minecraft::world::level::levelgen::synth::normal_noise::NormalNoise;
use crate::net::minecraft::world::level::levelgen::synth::normal_noise__normalization::Normalization;
use crate::net::minecraft::world::level::levelgen::synth::normal_noise__parameters::Parameters;

pub struct Builder {
    pub base_amplitude: f64,
    pub base_octave: i32,
    pub octave_count: i32,
    pub normalize: Normalization,
    pub amplitude_modifiers: Vec<f64>,
}

impl Default for Builder {
    fn default() -> Self {
        Builder::new()
    }
}

impl Builder {
    pub fn new() -> Builder {
        Builder {
            base_amplitude: 1.0,
            base_octave: 0,
            octave_count: 1,
            normalize: Normalization::Enabled,
            amplitude_modifiers: Vec::new(),
        }
    }

    pub fn set_base_amplitude(&mut self, base_amplitude: f64) -> &mut Self {
        self.base_amplitude = base_amplitude;
        self
    }

    pub fn set_base_octave(&mut self, base_octave: i32) -> &mut Self {
        self.base_octave = base_octave;
        self
    }

    pub fn set_octave_count(&mut self, octave_count: i32) -> &mut Self {
        if !self.amplitude_modifiers.is_empty() {
            panic!(
                "IllegalArgumentException: Cannot set octave count after \
                 setting amplitude modifier"
            );
        }
        self.octave_count = octave_count;
        self
    }

    pub fn set_normalize(&mut self, normalize: bool) -> &mut Self {
        self.normalize = if normalize {
            Normalization::Enabled
        } else {
            Normalization::Disabled
        };
        self
    }

    pub fn set_legacy_normalization(&mut self) -> &mut Self {
        self.normalize = Normalization::Legacy;
        self
    }

    pub fn set_amplitude_modifier(&mut self, index: i32, value: f64) -> &mut Self {
        if index >= 0 && index < self.octave_count {
            if self.amplitude_modifiers.is_empty() {
                self.amplitude_modifiers = vec![1.0; self.octave_count as usize];
            }
            self.amplitude_modifiers[index as usize] = value;
            self
        } else {
            panic!(
                "IllegalArgumentException: {index} outside of octave range \
                 [0; {})",
                self.octave_count
            );
        }
    }

    pub fn build(&self) -> NormalNoise {
        NormalNoise::new(Parameters::new(
            self.base_amplitude,
            self.base_octave,
            self.octave_count,
            self.normalize,
            self.amplitude_modifiers.clone(),
        ))
    }
}

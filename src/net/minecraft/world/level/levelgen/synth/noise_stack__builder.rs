//! Port of `net/minecraft/world/level/levelgen/synth/NoiseStack$Builder`
//! — C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30.

use crate::net::minecraft::world::level::levelgen::synth::noise::Noise;
use crate::net::minecraft::world::level::levelgen::synth::noise_stack::{
    NoiseStack, NoiseStackKind,
};
use crate::net::minecraft::world::level::levelgen::synth::noise_stack__layer::Layer;

#[derive(Default)]
pub struct Builder {
    layers: Vec<Layer>,
}

impl Builder {
    pub fn new() -> Builder {
        Builder { layers: Vec::new() }
    }

    pub fn add(&mut self, noise: Box<dyn Noise>, frequency: f64, amplitude: f32) -> &mut Self {
        self.layers.push(Layer::new(noise, frequency, amplitude));
        self
    }

    /// `addStack` consumes the source stack (Java shares the layer
    /// noise objects; ownership moves here, values identical).
    pub fn add_stack(&mut self, stack: NoiseStack, frequency: f64, amplitude: f32) -> &mut Self {
        for layer in stack.layers {
            self.layers.push(Layer::new(
                layer.noise,
                layer.frequency * frequency,
                layer.amplitude * amplitude,
            ));
        }
        self
    }

    pub fn build(self) -> NoiseStack {
        let kind = if self
            .layers
            .iter()
            .all(|layer| layer.noise.is_perlin_noise())
        {
            NoiseStackKind::Perlin
        } else if self
            .layers
            .iter()
            .all(|layer| layer.noise.is_smeared_perlin_noise())
        {
            NoiseStackKind::SmearedPerlin
        } else {
            NoiseStackKind::Plain
        };
        NoiseStack::new(self.layers, kind)
    }
}

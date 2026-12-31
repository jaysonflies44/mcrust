//! Port of `net/minecraft/world/level/levelgen/synth/NoiseStack` —
//! C3a, TESTED_PARTIAL. Decompiled individually (Vineflower 1.12.0) +
//! bytecode-checked 2026-12-30. `addToVolume` deferred with the
//! density volume classes.
//!
//! The `NoiseStack$Perlin` / `$SmearedPerlin` subclasses only override
//! `get`/`addToVolume` with code identical to the base class (their
//! purpose is volume-path specialisation); they are realised as the
//! [`NoiseStackKind`] tag set by `NoiseStack$Builder.build()`.

use crate::net::minecraft::util::interval::Interval;
use crate::net::minecraft::world::level::levelgen::synth::noise::Noise;
use crate::net::minecraft::world::level::levelgen::synth::noise_stack__builder::Builder;
use crate::net::minecraft::world::level::levelgen::synth::noise_stack__layer::Layer;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoiseStackKind {
    /// plain `NoiseStack`
    Plain,
    /// `NoiseStack$Perlin` (all layers PerlinNoise)
    Perlin,
    /// `NoiseStack$SmearedPerlin` (all layers SmearedPerlinNoise)
    SmearedPerlin,
}

pub struct NoiseStack {
    pub layers: Vec<Layer>,
    range: Interval,
    pub kind: NoiseStackKind,
}

impl NoiseStack {
    pub fn new(layers: Vec<Layer>, kind: NoiseStackKind) -> NoiseStack {
        let mut range = Interval::of_exact(0.0);
        for layer in &layers {
            let layer_range =
                Interval::mul(layer.noise.range(), Interval::of_exact(layer.amplitude));
            range = Interval::add(range, layer_range);
        }
        NoiseStack {
            layers,
            range,
            kind,
        }
    }

    pub fn builder() -> Builder {
        Builder::new()
    }

    /// `@VisibleForTesting getLayer(int)` — returns the layer noise.
    pub fn get_layer(&self, index: usize) -> &dyn Noise {
        self.layers[index].noise.as_ref()
    }
}

impl Noise for NoiseStack {
    fn range(&self) -> Interval {
        self.range
    }

    fn get_xyz(&self, x: f64, y: f64, z: f64) -> f32 {
        let mut value = 0.0f32;
        for layer in &self.layers {
            let frequency = layer.frequency;
            value += layer.amplitude
                * layer
                    .noise
                    .get_xyz(x * frequency, y * frequency, z * frequency);
        }
        value
    }

    fn get_xy(&self, x: f64, y: f64) -> f32 {
        let mut value = 0.0f32;
        for layer in &self.layers {
            let frequency = layer.frequency;
            value += layer.amplitude * layer.noise.get_xy(x * frequency, y * frequency);
        }
        value
    }
}

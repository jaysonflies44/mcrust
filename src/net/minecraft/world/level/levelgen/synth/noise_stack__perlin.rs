//! Port of `net/minecraft/world/level/levelgen/synth/NoiseStack$Perlin`
//! — C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30. The subclass overrides `get(x,y,z)` with code identical
//! to `NoiseStack.get` and `addToVolume` (deferred); it is realised
//! as `NoiseStackKind::Perlin` on the stack (see noise_stack.rs).

use crate::net::minecraft::world::level::levelgen::synth::noise_stack::{
    NoiseStack, NoiseStackKind,
};
use crate::net::minecraft::world::level::levelgen::synth::noise_stack__layer::Layer;

pub struct Perlin;

impl Perlin {
    pub fn wrap(layers: Vec<Layer>) -> NoiseStack {
        NoiseStack::new(layers, NoiseStackKind::Perlin)
    }
}

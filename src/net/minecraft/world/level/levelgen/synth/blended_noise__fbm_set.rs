//! Port of
//! `net/minecraft/world/level/levelgen/synth/BlendedNoise$FbmSet` —
//! C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30. parityConfigString deferred (float formatting).

use std::rc::Rc;

use crate::net::minecraft::world::level::levelgen::synth::noise_stack::NoiseStack;

pub struct FbmSet {
    pub min_limit_noise: Rc<NoiseStack>,
    pub max_limit_noise: Rc<NoiseStack>,
    pub main_noise: Rc<NoiseStack>,
}

impl FbmSet {
    pub fn new(
        min_limit_noise: NoiseStack,
        max_limit_noise: NoiseStack,
        main_noise: NoiseStack,
    ) -> FbmSet {
        FbmSet {
            min_limit_noise: Rc::new(min_limit_noise),
            max_limit_noise: Rc::new(max_limit_noise),
            main_noise: Rc::new(main_noise),
        }
    }
}

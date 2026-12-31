//! Port of `.../material/MaterialRuleContext$1` (2D noise sampler
//! DoubleSupplier) — C3b, TESTED_PARTIAL. Decompiled individually
//! (Vineflower 1.12.0) + bytecode-checked 2026-12-30.

use std::cell::Cell;
use std::rc::Rc;

use crate::net::minecraft::world::level::levelgen::material::material_rule_context::MaterialRuleContext;
use crate::net::minecraft::world::level::levelgen::synth::noise::Noise;

pub struct NoiseSampler2d {
    noise: Rc<dyn Noise>,
    last_update_xz: Cell<i64>,
    last_noise: Cell<f64>,
}

impl NoiseSampler2d {
    pub fn new(noise: Rc<dyn Noise>, context: &MaterialRuleContext) -> NoiseSampler2d {
        NoiseSampler2d {
            noise,
            last_update_xz: Cell::new(context.last_update_xz() - 1),
            last_noise: Cell::new(0.0),
        }
    }

    pub fn get_as_double(&self, context: &MaterialRuleContext) -> f64 {
        if self.last_update_xz.get() != context.last_update_xz() {
            self.last_noise.set(self.noise.get_xyz(
                context.block_x() as f64,
                0.0,
                context.block_z() as f64,
            ) as f64);
            self.last_update_xz.set(context.last_update_xz());
        }
        self.last_noise.get()
    }
}

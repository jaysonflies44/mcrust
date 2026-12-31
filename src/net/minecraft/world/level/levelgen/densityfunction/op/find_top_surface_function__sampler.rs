//! Port of `net/minecraft/world/level/levelgen/densityfunction/op/FindTopSurfaceFunction\$Sampler` — C3a, TESTED_PARTIAL. Decompiled individually
//! (Vineflower 1.12.0) + bytecode-checked 2026-12-30. `sampleVolume`
//! deferred with the density volume classes (point `sampleValue`
//! semantics are exact).

use std::rc::Rc;

use crate::net::minecraft::util::mth;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::DensitySampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::sampler_context::SamplerContext;

pub struct Sampler {
    pub density: Rc<dyn DensitySampler>,
    pub upper_bound: Rc<dyn DensitySampler>,
    pub lower_bound: i32,
    pub cell_height: i32,
}

impl Sampler {
    pub fn new(
        density: Rc<dyn DensitySampler>,
        upper_bound: Rc<dyn DensitySampler>,
        lower_bound: i32,
        cell_height: i32,
    ) -> Sampler {
        Sampler {
            density,
            upper_bound,
            lower_bound,
            cell_height,
        }
    }

    fn find_surface_from(&self, context: &SamplerContext, x: i32, z: i32, upper_bound: f32) -> i32 {
        let top_y = mth::floor_f32(upper_bound / self.cell_height as f32) * self.cell_height;
        if top_y <= self.lower_bound {
            return self.lower_bound;
        }
        let mut probe_y = top_y;
        while probe_y >= self.lower_bound {
            if self.density.sample_value(context, x, probe_y, z) > 0.0 {
                return probe_y;
            }
            probe_y -= self.cell_height;
        }
        self.lower_bound
    }
}

impl DensitySampler for Sampler {
    fn sample_value(
        &self,
        context: &SamplerContext,
        block_x: i32,
        block_y: i32,
        block_z: i32,
    ) -> f32 {
        let upper_bound = self
            .upper_bound
            .sample_value(context, block_x, block_y, block_z);
        self.find_surface_from(context, block_x, block_z, upper_bound) as f32
    }
}

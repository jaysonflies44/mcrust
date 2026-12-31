//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/op/SplineFunction$Sampler`
//! — C3a, TESTED_PARTIAL. Decompiled individually (Vineflower 1.12.0)
//! and bytecode-checked 2026-12-30.
//!
//! Coordinate deduplication: OG keys a HashMap by DensityFunction
//! record equality; this port keys by function identity (shared `Rc`
//! from the resolver — the same coordinate file referenced twice is
//! one object). Value-identical either way. `sampleVolume`
//! (BufferSplineInput) deferred.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use crate::net::minecraft::util::cubic_spline__multipoint::Multipoint;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function__compile_context::CompileContext;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::DensitySampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::spline_function__coordinate::Coordinate;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::spline_function__point_spline_input::PointSplineInput;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::spline_function__sampler_coordinate::SamplerCoordinate;
use crate::net::minecraft::world::level::levelgen::densityfunction::sampler_context::SamplerContext;

pub struct Sampler {
    spline: Multipoint<SamplerCoordinate>,
    coordinate_count: usize,
}

impl Sampler {
    pub fn new(context: &dyn CompileContext, spline: &Multipoint<Coordinate>) -> Sampler {
        let coordinates: RefCell<HashMap<usize, SamplerCoordinate>> = RefCell::new(HashMap::new());
        let mapped = spline.map_coordinates(&|coordinate: &Coordinate| {
            let key = Rc::as_ptr(&coordinate.function) as *const () as usize;
            let mut map = coordinates.borrow_mut();
            if let Some(existing) = map.get(&key) {
                return existing.clone();
            }
            let index = map.len();
            let sampler = context.compile(&coordinate.function);
            let sampler_coordinate =
                SamplerCoordinate::new(sampler, index, coordinate.function.range());
            map.insert(key, sampler_coordinate.clone());
            sampler_coordinate
        });
        let coordinate_count = coordinates.borrow().len();
        Sampler {
            spline: mapped,
            coordinate_count,
        }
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
        let mut input =
            PointSplineInput::new(*context, block_x, block_y, block_z, self.coordinate_count);
        self.spline
            .sample(&mut |coordinate: &SamplerCoordinate| coordinate.apply(&mut input))
    }
}

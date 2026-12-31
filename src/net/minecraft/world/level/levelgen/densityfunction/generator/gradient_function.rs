//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/generator/GradientFunction`
//! — C3a, TESTED_PARTIAL. Decompiled individually (Vineflower 1.12.0)
//! and bytecode-checked 2026-12-30. CODEC validation is realised in
//! `new` (panics with the traced messages); rewriteChildren returns
//! self in OG and is deferred.

use std::rc::Rc;

use crate::net::minecraft::core::direction::Axis;
use crate::net::minecraft::util::interval::Interval;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function::{axes_from, Axes, DensityFunction};
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function__compile_context::CompileContext;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::DensitySampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::generator::gradient_function__clamped_sampler::ClampedSampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::generator::gradient_function__coordinate::Coordinate;
use crate::net::minecraft::world::level::levelgen::densityfunction::generator::gradient_function__mirrored_repeat_sampler::MirroredRepeatSampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::generator::gradient_function__repeat_sampler::RepeatSampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::tiling_mode::TilingMode;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GradientFunction {
    pub axis: Axis,
    pub tiling: TilingMode,
    pub from_coordinate: Coordinate,
    pub to_coordinate: Coordinate,
    pub from_value: f32,
    pub to_value: f32,
}

impl GradientFunction {
    pub fn new(
        axis: Axis,
        tiling: TilingMode,
        from_coordinate: Coordinate,
        to_coordinate: Coordinate,
        from_value: f32,
        to_value: f32,
    ) -> GradientFunction {
        if from_coordinate == to_coordinate {
            panic!("from_coordinate cannot be equal to to_coordinate");
        }
        if axis != Axis::Y && !(from_coordinate.is_absolute() && to_coordinate.is_absolute()) {
            panic!("Cannot use vertical anchor for {} axis", axis.get_name());
        }
        GradientFunction {
            axis,
            tiling,
            from_coordinate,
            to_coordinate,
            from_value,
            to_value,
        }
    }
}

impl DensityFunction for GradientFunction {
    fn compile_sampler(&self, context: &dyn CompileContext) -> Rc<dyn DensitySampler> {
        let from_coordinate = self.from_coordinate.resolve(context);
        let mut to_coordinate = self.to_coordinate.resolve(context);
        if from_coordinate == to_coordinate {
            to_coordinate = from_coordinate + 1;
        }
        let coordinate_range = to_coordinate - from_coordinate;
        let coordinate_factor = (self.to_value - self.from_value) / coordinate_range as f32;
        match self.tiling {
            TilingMode::ClampToEdge => Rc::new(ClampedSampler::new(
                self.axis,
                from_coordinate,
                from_coordinate.min(to_coordinate),
                from_coordinate.max(to_coordinate),
                self.from_value,
                coordinate_factor,
            )),
            TilingMode::Repeat => Rc::new(RepeatSampler::new(
                self.axis,
                from_coordinate,
                coordinate_range,
                self.from_value,
                coordinate_factor,
            )),
            TilingMode::MirroredRepeat => Rc::new(MirroredRepeatSampler::new(
                self.axis,
                from_coordinate,
                coordinate_range,
                self.from_value,
                coordinate_factor,
            )),
        }
    }

    fn range(&self) -> Interval {
        Interval::encapsulating_floats(self.from_value, self.to_value)
    }

    fn domain_axes(&self) -> Axes {
        axes_from(self.axis)
    }

    fn debug_name(&self) -> String {
        "gradient".to_string()
    }
}

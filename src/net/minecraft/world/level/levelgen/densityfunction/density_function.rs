//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/DensityFunction`
//! — C3a, TESTED_PARTIAL. Decompiled individually (Vineflower 1.12.0)
//! and bytecode-checked 2026-12-30.
//!
//! CODEC / REFERENCE_CODEC deferred: JSON parsing is realised in
//! `DensityFunctions::from_json` (a bare number is a constant, a
//! string is a registry reference resolved to a HolderHolder, an
//! object dispatches on its `type` — the traced codec shape).
//! `rewriteChildren(DfRewriteRule)` and `codec()` are deferred with
//! the rewrite-rule/codec systems; `getDebugName` returns the type id
//! each implementation reports via `debug_name` (default: the
//! registry id is unavailable without BuiltInRegistries, so
//! implementations override where OG does).

use std::rc::Rc;

use crate::net::minecraft::core::direction::Axis;
use crate::net::minecraft::util::interval::Interval;
pub use crate::net::minecraft::world::level::levelgen::densityfunction::density_function__axes::Axes;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function__compile_context::CompileContext;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_functions;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::DensitySampler;

pub const AXIS_X: i32 = 1;
pub const AXIS_Y: i32 = 2;
pub const AXIS_Z: i32 = 4;
pub const NO_AXES: Axes = 0;
pub const ALL_AXES: Axes = 7;

pub fn axes_from(axis: Axis) -> Axes {
    match axis {
        Axis::X => AXIS_X,
        Axis::Y => AXIS_Y,
        Axis::Z => AXIS_Z,
    }
}

pub trait DensityFunction {
    fn compile_sampler(&self, context: &dyn CompileContext) -> Rc<dyn DensitySampler>;
    fn range(&self) -> Interval;
    fn domain_axes(&self) -> Axes;

    /// `getDebugName()` — type id short string (see module docs).
    fn debug_name(&self) -> String {
        "density_function".to_string()
    }

    /// Constant value if this is a ConstantFunction (the
    /// `instanceof ConstantFunction` checks in compile paths).
    fn as_constant(&self) -> Option<f32> {
        None
    }
}

/// Default-method factories from the interface, as free functions
/// over `Rc<dyn DensityFunction>` (Java: `function.add(right)` etc).
pub mod defaults {
    use super::*;

    pub fn clamp(function: Rc<dyn DensityFunction>, min: f32, max: f32) -> Rc<dyn DensityFunction> {
        density_functions::clamp(function, min, max)
    }
    pub fn abs(function: Rc<dyn DensityFunction>) -> Rc<dyn DensityFunction> {
        density_functions::abs(function)
    }
    pub fn square(function: Rc<dyn DensityFunction>) -> Rc<dyn DensityFunction> {
        density_functions::square(function)
    }
    pub fn cube(function: Rc<dyn DensityFunction>) -> Rc<dyn DensityFunction> {
        density_functions::cube(function)
    }
    pub fn sqrt(function: Rc<dyn DensityFunction>) -> Rc<dyn DensityFunction> {
        density_functions::sqrt(function)
    }
    pub fn half_negative(function: Rc<dyn DensityFunction>) -> Rc<dyn DensityFunction> {
        density_functions::half_negative(function)
    }
    pub fn quarter_negative(function: Rc<dyn DensityFunction>) -> Rc<dyn DensityFunction> {
        density_functions::quarter_negative(function)
    }
    pub fn reciprocal(function: Rc<dyn DensityFunction>) -> Rc<dyn DensityFunction> {
        density_functions::reciprocal(function)
    }
    pub fn negate(function: Rc<dyn DensityFunction>) -> Rc<dyn DensityFunction> {
        density_functions::negate(function)
    }
    pub fn squeeze(function: Rc<dyn DensityFunction>) -> Rc<dyn DensityFunction> {
        density_functions::squeeze(function)
    }
    pub fn log(function: Rc<dyn DensityFunction>) -> Rc<dyn DensityFunction> {
        density_functions::log(function)
    }
    pub fn sign(function: Rc<dyn DensityFunction>) -> Rc<dyn DensityFunction> {
        density_functions::sign(function)
    }
    pub fn add(
        function: Rc<dyn DensityFunction>,
        right: Rc<dyn DensityFunction>,
    ) -> Rc<dyn DensityFunction> {
        density_functions::add(function, right)
    }
    pub fn add_const(function: Rc<dyn DensityFunction>, right: f32) -> Rc<dyn DensityFunction> {
        density_functions::add(function, density_functions::constant(right))
    }
    pub fn sub(
        function: Rc<dyn DensityFunction>,
        right: Rc<dyn DensityFunction>,
    ) -> Rc<dyn DensityFunction> {
        density_functions::sub(function, right)
    }
    pub fn sub_const(function: Rc<dyn DensityFunction>, right: f32) -> Rc<dyn DensityFunction> {
        density_functions::sub(function, density_functions::constant(right))
    }
    pub fn mul(
        function: Rc<dyn DensityFunction>,
        right: Rc<dyn DensityFunction>,
    ) -> Rc<dyn DensityFunction> {
        density_functions::mul(function, right)
    }
    pub fn mul_const(function: Rc<dyn DensityFunction>, right: f32) -> Rc<dyn DensityFunction> {
        density_functions::mul(function, density_functions::constant(right))
    }
    pub fn div(
        function: Rc<dyn DensityFunction>,
        right: Rc<dyn DensityFunction>,
    ) -> Rc<dyn DensityFunction> {
        density_functions::div(function, right)
    }
    pub fn div_const(function: Rc<dyn DensityFunction>, right: f32) -> Rc<dyn DensityFunction> {
        density_functions::div(function, density_functions::constant(right))
    }
    pub fn pow(
        function: Rc<dyn DensityFunction>,
        exponent: Rc<dyn DensityFunction>,
    ) -> Rc<dyn DensityFunction> {
        density_functions::pow(function, exponent)
    }
    pub fn pow_const(function: Rc<dyn DensityFunction>, exponent: f32) -> Rc<dyn DensityFunction> {
        if exponent == 0.5 {
            density_functions::sqrt(function)
        } else if exponent == 2.0 {
            density_functions::square(function)
        } else if exponent == 3.0 {
            density_functions::cube(function)
        } else {
            density_functions::pow(function, density_functions::constant(exponent))
        }
    }
}

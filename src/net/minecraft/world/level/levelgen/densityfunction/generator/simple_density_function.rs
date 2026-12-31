//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/generator/SimpleDensityFunction`
//! — C3a, TESTED_PARTIAL. Decompiled individually (Vineflower 1.12.0)
//! and bytecode-checked 2026-12-30.
//!
//! In a non-blended local world the context fields are absent, so
//! the fallbacks apply: blend_alpha 1.0, blend_offset 0.0,
//! beardifier 0.0 (ContextBoundSampler). Beardifier.RANGE is
//! Interval.INFINITE (traced). CODEC / rewriteChildren deferred.

use std::rc::Rc;

use crate::net::minecraft::util::interval::Interval;
use crate::net::minecraft::world::level::levelgen::densityfunction::context_bound_sampler::ContextBoundSampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function::{Axes, DensityFunction};
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function__compile_context::CompileContext;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::DensitySampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::generator::constant_function__sampler::Sampler;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SimpleDensityFunction {
    BlendAlpha,
    BlendOffset,
    Beardifier,
}

impl SimpleDensityFunction {
    pub fn values() -> [SimpleDensityFunction; 3] {
        [
            SimpleDensityFunction::BlendAlpha,
            SimpleDensityFunction::BlendOffset,
            SimpleDensityFunction::Beardifier,
        ]
    }

    pub fn id(&self) -> &'static str {
        match self {
            SimpleDensityFunction::BlendAlpha => "blend_alpha",
            SimpleDensityFunction::BlendOffset => "blend_offset",
            SimpleDensityFunction::Beardifier => "beardifier",
        }
    }

    pub fn by_id(id: &str) -> Option<SimpleDensityFunction> {
        SimpleDensityFunction::values()
            .into_iter()
            .find(|f| f.id() == id)
    }
}

impl DensityFunction for SimpleDensityFunction {
    fn compile_sampler(&self, _context: &dyn CompileContext) -> Rc<dyn DensitySampler> {
        match self {
            SimpleDensityFunction::BlendAlpha => Rc::new(ContextBoundSampler::new(
                "blender_alpha",
                Rc::new(Sampler::new(1.0)),
            )),
            SimpleDensityFunction::BlendOffset => Rc::new(ContextBoundSampler::new(
                "blender_offset",
                Rc::new(Sampler::new(0.0)),
            )),
            SimpleDensityFunction::Beardifier => Rc::new(ContextBoundSampler::new(
                "beardifier",
                Rc::new(Sampler::new(0.0)),
            )),
        }
    }

    fn range(&self) -> Interval {
        match self {
            SimpleDensityFunction::BlendAlpha => Interval::of(0.0, 1.0),
            SimpleDensityFunction::BlendOffset => Interval::INFINITE,
            SimpleDensityFunction::Beardifier => Interval::INFINITE,
        }
    }

    fn domain_axes(&self) -> Axes {
        match self {
            SimpleDensityFunction::BlendAlpha | SimpleDensityFunction::BlendOffset => 5,
            SimpleDensityFunction::Beardifier => 7,
        }
    }

    fn debug_name(&self) -> String {
        self.id().to_string()
    }
}

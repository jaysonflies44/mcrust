//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/generator/GradientFunction$Coordinate`
//! — C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30. Sealed interface realised as an enum; CODEC deferred
//! (either an int or a VerticalAnchor object).

use crate::net::minecraft::world::level::levelgen::densityfunction::density_function__compile_context::CompileContext;
use crate::net::minecraft::world::level::levelgen::vertical_anchor::VerticalAnchor;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Coordinate {
    Absolute(i32),
    YAnchor(VerticalAnchor),
}

impl Coordinate {
    pub fn resolve(&self, context: &dyn CompileContext) -> i32 {
        match self {
            Coordinate::Absolute(coordinate) => *coordinate,
            Coordinate::YAnchor(anchor) => anchor.resolve_y(context.vertical_anchors()),
        }
    }

    pub fn is_absolute(&self) -> bool {
        matches!(self, Coordinate::Absolute(_))
    }
}

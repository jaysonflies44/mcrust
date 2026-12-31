//! Partial port of
//! `net/minecraft/client/model/geom/builders/CubeDefinition`
//! — G7, TESTED_PARTIAL.

use super::cube_deformation::CubeDeformation;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CubeDefinition {
    pub tex_offs: (i32, i32),
    pub origin: [f32; 3],
    pub dimensions: [f32; 3],
    pub grow: CubeDeformation,
    pub mirror: bool,
}

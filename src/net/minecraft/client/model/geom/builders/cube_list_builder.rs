//! Partial port of
//! `net/minecraft/client/model/geom/builders/CubeListBuilder`
//! — G7, TESTED_PARTIAL. Builder subset the player mesh
//! uses: texOffs / mirror / addBox.

use super::cube_definition::CubeDefinition;
use super::cube_deformation::CubeDeformation;

#[derive(Clone, Debug, Default)]
pub struct CubeListBuilder {
    tex_offs: (i32, i32),
    mirror: bool,
    pub cubes: Vec<CubeDefinition>,
}

impl CubeListBuilder {
    pub fn create() -> Self {
        Self::default()
    }
    pub fn tex_offs(mut self, u: i32, v: i32) -> Self {
        self.tex_offs = (u, v);
        self
    }
    pub fn mirror(mut self) -> Self {
        self.mirror = true;
        self
    }
    #[allow(clippy::too_many_arguments)]
    pub fn add_box(
        mut self,
        x: f32,
        y: f32,
        z: f32,
        width: f32,
        height: f32,
        depth: f32,
        grow: CubeDeformation,
    ) -> Self {
        self.cubes.push(CubeDefinition {
            tex_offs: self.tex_offs,
            origin: [x, y, z],
            dimensions: [width, height, depth],
            grow,
            mirror: self.mirror,
        });
        self
    }
}

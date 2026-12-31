//! Partial port of
//! `net/minecraft/client/model/geom/builders/CubeDeformation`
//! — G7, TESTED_PARTIAL.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CubeDeformation {
    pub grow_x: f32,
    pub grow_y: f32,
    pub grow_z: f32,
}

impl CubeDeformation {
    pub const NONE: Self = Self {
        grow_x: 0.0,
        grow_y: 0.0,
        grow_z: 0.0,
    };

    pub fn extend(&self, grow: f32) -> Self {
        Self {
            grow_x: self.grow_x + grow,
            grow_y: self.grow_y + grow,
            grow_z: self.grow_z + grow,
        }
    }
}

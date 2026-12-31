//! Partial port of `net/minecraft/client/model/geom/PartPose`
//! — G7, TESTED_PARTIAL. Record mirror (decompiled 2026-12-31).

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PartPose {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub x_rot: f32,
    pub y_rot: f32,
    pub z_rot: f32,
    pub x_scale: f32,
    pub y_scale: f32,
    pub z_scale: f32,
}

impl PartPose {
    pub const ZERO: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 0.0,
        x_rot: 0.0,
        y_rot: 0.0,
        z_rot: 0.0,
        x_scale: 1.0,
        y_scale: 1.0,
        z_scale: 1.0,
    };

    pub fn offset(x: f32, y: f32, z: f32) -> Self {
        Self {
            x,
            y,
            z,
            ..Self::ZERO
        }
    }

    pub fn offset_and_rotation(x: f32, y: f32, z: f32, x_rot: f32, y_rot: f32, z_rot: f32) -> Self {
        Self {
            x,
            y,
            z,
            x_rot,
            y_rot,
            z_rot,
            ..Self::ZERO
        }
    }
}

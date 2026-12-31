//! Partial port of
//! `net/minecraft/client/resources/model/cuboid/ItemTransform`
//! — G7, TESTED_PARTIAL (tests/g7_model_hand.rs).
//!
//! Decompiled individually 2026-12-31. Record fields are
//! rotation (degrees), translation (already scaled by
//! 1/16 by the deserializer, clamped to +-5) and scale
//! (clamped to +-4). `apply` order is exact:
//! translate, rotateXYZ, scale, translate(-0.5,-0.5,-0.5);
//! NO_TRANSFORM only centres. Left-hand fix negates
//! translation.x, rotation.y and rotation.z.
//! JOML `rotationXYZ(x,y,z)` composes as Rx*Ry*Rz
//! (verified against Direction.getRotation: NORTH
//! rotationXYZ(90,0,180) maps +Y to -Z only under that
//! composition).

use crate::platform::render_math::{Mat4, PoseStack};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ItemTransform {
    pub rotation: [f32; 3],
    pub translation: [f32; 3],
    pub scale: [f32; 3],
}

impl ItemTransform {
    pub const NO_TRANSFORM: Self = Self {
        rotation: [0.0, 0.0, 0.0],
        translation: [0.0, 0.0, 0.0],
        scale: [1.0, 1.0, 1.0],
    };

    /// Deserializer subset: translation JSON values are
    /// in 16-space, scaled by 0.0625 and clamped to
    /// +-5; scale clamped to +-4.
    pub fn from_json_values(rotation: [f32; 3], translation_16: [f32; 3], scale: [f32; 3]) -> Self {
        Self {
            rotation,
            translation: [
                (translation_16[0] * 0.0625).clamp(-5.0, 5.0),
                (translation_16[1] * 0.0625).clamp(-5.0, 5.0),
                (translation_16[2] * 0.0625).clamp(-5.0, 5.0),
            ],
            scale: [
                scale[0].clamp(-4.0, 4.0),
                scale[1].clamp(-4.0, 4.0),
                scale[2].clamp(-4.0, 4.0),
            ],
        }
    }

    pub fn is_no_transform(&self) -> bool {
        *self == Self::NO_TRANSFORM
    }

    pub fn apply(&self, apply_left_hand_fix: bool, pose_stack: &mut PoseStack) {
        if self.is_no_transform() {
            pose_stack.translate(-0.5, -0.5, -0.5);
            return;
        }
        let (translation_x, rot_y, rot_z) = if apply_left_hand_fix {
            (-self.translation[0], -self.rotation[1], -self.rotation[2])
        } else {
            (self.translation[0], self.rotation[1], self.rotation[2])
        };
        pose_stack.translate(translation_x, self.translation[1], self.translation[2]);
        let rotation = Mat4::rotate_x_deg(self.rotation[0])
            .mul(Mat4::rotate_y_deg(rot_y))
            .mul(Mat4::rotate_z_deg(rot_z));
        pose_stack.mul_pose(rotation);
        pose_stack.scale(self.scale[0], self.scale[1], self.scale[2]);
        pose_stack.translate(-0.5, -0.5, -0.5);
    }
}

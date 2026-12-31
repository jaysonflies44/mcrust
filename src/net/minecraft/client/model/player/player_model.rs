//! Partial port of `net/minecraft/client/model/player/PlayerModel`
//! — G7, TESTED_PARTIAL (tests/g7_model_hand.rs).
//!
//! Decompiled individually 2026-12-31. Wide (Steve) and
//! slim arm geometry, overlay layer (jacket/sleeves/
//! pants/hat, grow 0.25 / hat 0.5), setupAnim visibility
//! (spectator hides body parts, model-part toggles) and
//! translateToHand slim offset transcribed. McRust
//! renders the wide Steve skin by default (runtime
//! texture); slim geometry is implemented and tested,
//! selected only if a slim skin is supplied.

use crate::net::minecraft::client::model::geom::builders::cube_deformation::CubeDeformation;
use crate::net::minecraft::client::model::geom::builders::cube_list_builder::CubeListBuilder;
use crate::net::minecraft::client::model::geom::model_part::ModelPart;
use crate::net::minecraft::client::model::geom::part_pose::PartPose;
use crate::net::minecraft::client::model::humanoid_model::{
    create_mesh, part_from_builder, HumanoidAnimState, HumanoidModel, OVERLAY_SCALE,
};
use crate::platform::render_math::{DynamicQuad, PoseStack};

#[derive(Clone, Debug)]
pub struct PlayerModel {
    pub humanoid: HumanoidModel,
    pub slim: bool,
}

impl PlayerModel {
    pub fn new(slim: bool) -> Self {
        Self {
            humanoid: HumanoidModel::new(create_player_mesh(slim)),
            slim,
        }
    }

    /// OG setupAnim: visibility, then HumanoidModel.
    /// `model_parts` is Options order: cape, jacket,
    /// left_sleeve, right_sleeve, left_pants_leg,
    /// right_pants_leg, hat.
    pub fn setup_anim(
        &mut self,
        state: &HumanoidAnimState,
        spectator: bool,
        model_parts: [bool; 7],
    ) {
        self.humanoid.setup_anim(state);
        let show_body = !spectator;
        let root = &mut self.humanoid.root;
        for name in ["body", "right_arm", "left_arm", "right_leg", "left_leg"] {
            root.get_child_mut(name).visible = show_body;
        }
        root.get_child_mut("head").get_child_mut("hat").visible = model_parts[6];
        root.get_child_mut("body").get_child_mut("jacket").visible = model_parts[1];
        root.get_child_mut("left_leg")
            .get_child_mut("left_pants")
            .visible = model_parts[4];
        root.get_child_mut("right_leg")
            .get_child_mut("right_pants")
            .visible = model_parts[5];
        root.get_child_mut("left_arm")
            .get_child_mut("left_sleeve")
            .visible = model_parts[2];
        root.get_child_mut("right_arm")
            .get_child_mut("right_sleeve")
            .visible = model_parts[3];
    }

    pub fn render_quads(
        &self,
        pose_stack: &mut PoseStack,
        texture: &str,
        light: [f32; 2],
        out: &mut Vec<DynamicQuad>,
    ) {
        self.humanoid
            .root
            .render_quads(pose_stack, texture, light, [1.0; 4], out);
    }

    /// AvatarRenderer.submitHand subset: reset arm pose,
    /// arm visible, sleeve per toggle, zRot -0.1 left /
    /// +0.1 right, render only that arm.
    pub fn render_hand_quads(
        &mut self,
        left_arm: bool,
        show_sleeve: bool,
        pose_stack: &mut PoseStack,
        texture: &str,
        light: [f32; 2],
        out: &mut Vec<DynamicQuad>,
    ) {
        let name = if left_arm { "left_arm" } else { "right_arm" };
        let sleeve = if left_arm {
            "left_sleeve"
        } else {
            "right_sleeve"
        };
        {
            let arm = self.humanoid.root.get_child_mut(name);
            arm.reset_pose();
            arm.visible = true;
            arm.z_rot = if left_arm { -0.1 } else { 0.1 };
            arm.get_child_mut(sleeve).visible = show_sleeve;
        }
        let arm = self.humanoid.root.get_child(name);
        arm.render_quads(pose_stack, texture, light, [1.0; 4], out);
    }

    pub fn translate_to_hand(&mut self, left_arm: bool, pose_stack: &mut PoseStack) {
        self.humanoid.root.translate_and_rotate(pose_stack);
        let name = if left_arm { "left_arm" } else { "right_arm" };
        if self.slim {
            let offset = 0.5 * if left_arm { -1.0 } else { 1.0 };
            let arm = self.humanoid.root.get_child_mut(name);
            arm.x += offset;
            arm.translate_and_rotate(pose_stack);
            let arm = self.humanoid.root.get_child_mut(name);
            arm.x -= offset;
        } else {
            self.humanoid
                .root
                .get_child(name)
                .translate_and_rotate(pose_stack);
        }
    }
}

/// OG PlayerModel.createMesh(NONE, slim).
pub fn create_player_mesh(slim: bool) -> ModelPart {
    let g = CubeDeformation::NONE;
    let mut root = create_mesh(g, 0.0);
    let replace = |root: &mut ModelPart, name: &str, part: ModelPart| {
        if let Some(slot) = root.children.iter_mut().find(|(n, _)| n == name) {
            slot.1 = part;
        } else {
            root.children.push((name.to_string(), part));
        }
    };
    if slim {
        let left_sleeve = part_from_builder(
            CubeListBuilder::create().tex_offs(48, 48).add_box(
                -1.0,
                -2.0,
                -2.0,
                3.0,
                12.0,
                4.0,
                g.extend(OVERLAY_SCALE),
            ),
            PartPose::ZERO,
            Vec::new(),
        );
        let left_arm = part_from_builder(
            CubeListBuilder::create()
                .tex_offs(32, 48)
                .add_box(-1.0, -2.0, -2.0, 3.0, 12.0, 4.0, g),
            PartPose::offset(5.0, 2.0, 0.0),
            vec![("left_sleeve".to_string(), left_sleeve)],
        );
        replace(&mut root, "left_arm", left_arm);
        let right_sleeve = part_from_builder(
            CubeListBuilder::create().tex_offs(40, 32).add_box(
                -2.0,
                -2.0,
                -2.0,
                3.0,
                12.0,
                4.0,
                g.extend(OVERLAY_SCALE),
            ),
            PartPose::ZERO,
            Vec::new(),
        );
        let right_arm = part_from_builder(
            CubeListBuilder::create()
                .tex_offs(40, 16)
                .add_box(-2.0, -2.0, -2.0, 3.0, 12.0, 4.0, g),
            PartPose::offset(-5.0, 2.0, 0.0),
            vec![("right_sleeve".to_string(), right_sleeve)],
        );
        replace(&mut root, "right_arm", right_arm);
    } else {
        let left_sleeve = part_from_builder(
            CubeListBuilder::create().tex_offs(48, 48).add_box(
                -1.0,
                -2.0,
                -2.0,
                4.0,
                12.0,
                4.0,
                g.extend(OVERLAY_SCALE),
            ),
            PartPose::ZERO,
            Vec::new(),
        );
        let left_arm = part_from_builder(
            CubeListBuilder::create()
                .tex_offs(32, 48)
                .add_box(-1.0, -2.0, -2.0, 4.0, 12.0, 4.0, g),
            PartPose::offset(5.0, 2.0, 0.0),
            vec![("left_sleeve".to_string(), left_sleeve)],
        );
        replace(&mut root, "left_arm", left_arm);
        let right_sleeve = part_from_builder(
            CubeListBuilder::create().tex_offs(40, 32).add_box(
                -3.0,
                -2.0,
                -2.0,
                4.0,
                12.0,
                4.0,
                g.extend(OVERLAY_SCALE),
            ),
            PartPose::ZERO,
            Vec::new(),
        );
        root.get_child_mut("right_arm")
            .children
            .push(("right_sleeve".to_string(), right_sleeve));
    }
    let left_pants = part_from_builder(
        CubeListBuilder::create().tex_offs(0, 48).add_box(
            -2.0,
            0.0,
            -2.0,
            4.0,
            12.0,
            4.0,
            g.extend(OVERLAY_SCALE),
        ),
        PartPose::ZERO,
        Vec::new(),
    );
    let left_leg = part_from_builder(
        CubeListBuilder::create()
            .tex_offs(16, 48)
            .add_box(-2.0, 0.0, -2.0, 4.0, 12.0, 4.0, g),
        PartPose::offset(1.9, 12.0, 0.0),
        vec![("left_pants".to_string(), left_pants)],
    );
    replace(&mut root, "left_leg", left_leg);
    let right_pants = part_from_builder(
        CubeListBuilder::create().tex_offs(0, 32).add_box(
            -2.0,
            0.0,
            -2.0,
            4.0,
            12.0,
            4.0,
            g.extend(OVERLAY_SCALE),
        ),
        PartPose::ZERO,
        Vec::new(),
    );
    root.get_child_mut("right_leg")
        .children
        .push(("right_pants".to_string(), right_pants));
    let jacket = part_from_builder(
        CubeListBuilder::create().tex_offs(16, 32).add_box(
            -4.0,
            0.0,
            -2.0,
            8.0,
            12.0,
            4.0,
            g.extend(OVERLAY_SCALE),
        ),
        PartPose::ZERO,
        Vec::new(),
    );
    root.get_child_mut("body")
        .children
        .push(("jacket".to_string(), jacket));
    root
}

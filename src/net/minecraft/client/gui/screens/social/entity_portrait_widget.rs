//! Port of `net.minecraft.client.gui.screens.social.EntityPortraitWidget`
//! (26.4.1, decompiled individually, H GUI fix).
//!
//! OG InventoryScreen.extractBackground calls
//! extractEntityInInventoryFollowsMouse(graphics, left+26,
//! top+8, left+75, top+78, size 30, offsetY 0.0625, player).
//! The render state is extracted from the actual entity each
//! frame (live walk/swing/sneak/swim/hurt/pose animation,
//! not an idle statue), shadow pieces cleared, scale
//! normalized to 1. Follow-mouse (rotationScale 0.025):
//!   translateY = boundingBoxHeight/2 + offsetY
//!   centerX = (x0+x1)/2
//!   centerY = (y0+y1)/2 + (translateY - eyeHeight) * size
//!   xAngle = atan((centerX - mouseX) * 0.025)
//!   yAngle = atan((centerY - mouseY) * 0.025)
//!   bodyRot = 180 + xAngle*20; yRot = xAngle*20;
//!   xRot = -yAngle*20 (0 when fall-flying)
//!   plus a rotateX(yAngle*20deg) model tilt.
//! McRust renders the same AvatarRenderer model quads the
//! third-person world path uses, projected into the portrait
//! rect (painter depth sort, rect clip in the GUI batch).
//! OG createRenderState also carries the held stacks and
//! AvatarRenderer's ItemInHandLayer draws them in the
//! portrait, so the arm holding pose must never render
//! empty-handed: `held_item_quads` appends the starter
//! item model (thirdperson_*hand display transform inside
//! the item_in_hand_layer pose) to the portrait quads.

use crate::net::minecraft::client::gui::screens::inventory::inventory_screen::{
    item_icon_kind, ItemIcon,
};
use crate::net::minecraft::client::model::player::player_model::PlayerModel;
use crate::net::minecraft::client::renderer::block::block_model_lighter::directional_brightness;
use crate::net::minecraft::client::renderer::entity::layers::item_in_hand_layer::item_in_hand_pose;
use crate::net::minecraft::client::renderer::entity::player::avatar_renderer::AvatarRenderState;
use crate::net::minecraft::client::resources::model::cuboid::item_transform::ItemTransform;
use crate::net::minecraft::core::direction::Direction;
use crate::platform::render_math::{DynamicQuad, DynamicVertex, PoseStack};

/// OG inventory portrait call arguments.
pub const PORTRAIT_SIZE: f32 = 30.0;
pub const PORTRAIT_OFFSET_Y: f32 = 0.0625;
pub const ROTATION_SCALE: f32 = 0.025;
/// Player standing dimensions (boundingBoxHeight/eyeHeight).
pub const PLAYER_BB_HEIGHT: f32 = 1.8;
pub const PLAYER_EYE_HEIGHT: f32 = 1.62;

/// Follow-cursor angles/rotations for one frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FollowMouse {
    pub x_angle: f32,
    pub y_angle: f32,
    pub body_rot_deg: f32,
    pub y_rot_deg: f32,
    pub x_rot_deg: f32,
    pub translate_y: f32,
    pub center_x: f32,
    pub center_y: f32,
}

pub fn follow_mouse(
    rect: (i32, i32, i32, i32),
    mouse_x: f32,
    mouse_y: f32,
    size: f32,
    offset_y: f32,
) -> FollowMouse {
    let (x0, y0, x1, y1) = rect;
    let translate_y = PLAYER_BB_HEIGHT / 2.0 + offset_y;
    let center_x = (x0 + x1) as f32 / 2.0;
    let center_y = (y0 + y1) as f32 / 2.0 + (translate_y - PLAYER_EYE_HEIGHT) * size;
    let x_angle = ((center_x - mouse_x) * ROTATION_SCALE).atan();
    let y_angle = ((center_y - mouse_y) * ROTATION_SCALE).atan();
    FollowMouse {
        x_angle,
        y_angle,
        body_rot_deg: 180.0 + x_angle * 20.0,
        y_rot_deg: x_angle * 20.0,
        x_rot_deg: -y_angle * 20.0,
        translate_y,
        center_x,
        center_y,
    }
}

/// Live entity animation inputs (extracted from the player
/// each frame, OG createRenderState(entity, 1.0) subset).
#[derive(Clone, Copy, Debug)]
pub struct LiveState {
    pub walk_pos: f32,
    pub walk_speed: f32,
    pub crouching: bool,
    pub age_in_ticks: f32,
    pub swing_animation: f32,
    pub swing_left_arm: bool,
    pub main_hand_empty: bool,
    pub off_hand_empty: bool,
    pub spectator: bool,
    pub model_parts: [bool; 7],
    pub swim_amount: f32,
    pub in_water: bool,
    pub visually_swimming: bool,
    pub death_time: f32,
    pub has_red_overlay: bool,
}

/// AvatarRenderState for the portrait: live animation from
/// the entity, rotations from follow-mouse, position origin.
pub fn portrait_state(follow: &FollowMouse, live: &LiveState) -> AvatarRenderState {
    AvatarRenderState {
        position: [0.0; 3],
        // +180: McRust entity pose rotate_y(180-bodyRot)
        // faces the model away at OG bodyRot 180; the
        // portrait camera looks at the front.
        body_rot_deg: follow.body_rot_deg + 180.0,
        head_yaw_deg: follow.y_rot_deg,
        head_pitch_deg: follow.x_rot_deg,
        walk_pos: live.walk_pos,
        walk_speed: live.walk_speed,
        crouching: live.crouching,
        age_in_ticks: live.age_in_ticks,
        swing_animation: live.swing_animation,
        swing_left_arm: live.swing_left_arm,
        main_hand_empty: live.main_hand_empty,
        off_hand_empty: live.off_hand_empty,
        spectator: live.spectator,
        model_parts: live.model_parts,
        swim_amount: live.swim_amount,
        in_water: live.in_water,
        visually_swimming: live.visually_swimming,
        death_time: live.death_time,
        has_red_overlay: live.has_red_overlay,
    }
}

/// One projected model quad in gui units.
#[derive(Clone, Debug, PartialEq)]
pub struct PortraitFace {
    pub texture: String,
    pub corners: [(f32, f32, f32, f32); 4],
    pub color: [f32; 4],
}

/// Project AvatarRenderer model quads (entity space, feet
/// origin, y up) into the portrait rect: OG rotateX tilt,
/// orthographic size scale, feet at rect centre +
/// translateY*size, painter-sorted far-to-near by depth.
/// Vertex colour (diffuse shade) and hurt overlay are
/// folded in; GUI light is full-bright as OG entity GUI.
pub fn project_quads(
    quads: &[DynamicQuad],
    rect: (i32, i32, i32, i32),
    size: f32,
    follow: &FollowMouse,
) -> Vec<PortraitFace> {
    let (x0, _y0, x1, y1) = rect;
    let cx = (x0 + x1) as f32 / 2.0;
    let feet_y = (rect.1 + y1) as f32 / 2.0 + follow.translate_y * size;
    let tilt = (follow.y_angle * 20.0).to_radians();
    let (sin, cos) = tilt.sin_cos();
    let mut faces: Vec<(f32, PortraitFace)> = quads
        .iter()
        .map(|quad| {
            let mut corners = [(0.0, 0.0, 0.0, 0.0); 4];
            let mut depth = 0.0f32;
            for (i, v) in quad.vertices.iter().enumerate() {
                // rotateX tilt about (0, translateY, 0).
                let dy = v.pos[1] - follow.translate_y;
                let y = follow.translate_y + dy * cos - v.pos[2] * sin;
                let z = dy * sin + v.pos[2] * cos;
                depth += z;
                corners[i] = (cx + v.pos[0] * size, feet_y - y * size, v.uv[0], v.uv[1]);
            }
            let base = quad.vertices[0].color;
            let overlay = quad.overlay;
            let color = if overlay[3] > 0.0 {
                [
                    base[0] * (1.0 - overlay[3]) + overlay[0] * overlay[3],
                    base[1] * (1.0 - overlay[3]) + overlay[1] * overlay[3],
                    base[2] * (1.0 - overlay[3]) + overlay[2] * overlay[3],
                    base[3],
                ]
            } else {
                base
            };
            (
                depth / 4.0,
                PortraitFace {
                    texture: quad.texture.clone(),
                    corners,
                    color,
                },
            )
        })
        .collect();
    // Camera looks along -z at the model front (+z toward
    // viewer after bodyRot 180): draw far (small z) first.
    faces.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    faces.into_iter().map(|(_, f)| f).collect()
}

/// Unit-cube face corner in item-model space (0..1),
/// same FaceInfo order as the section compiler's
/// face_corner for a full 0..16 element.
fn cube_corner(direction: Direction, s: f32, t: f32) -> [f32; 3] {
    match direction {
        Direction::Down => [s, 0.0, 1.0 - t],
        Direction::Up => [s, 1.0, t],
        Direction::North => [1.0 - s, 1.0 - t, 0.0],
        Direction::South => [s, 1.0 - t, 1.0],
        Direction::West => [0.0, 1.0 - t, s],
        Direction::East => [1.0, 1.0 - t, 1.0 - s],
    }
}

/// Held-item quads for the portrait (OG ItemInHandLayer
/// inside AvatarRenderer): item_in_hand_pose from the
/// posed arm, then the model's thirdperson_*hand display
/// transform, then the starter item model quads in
/// entity space (feet origin), ready for project_quads
/// together with the body quads so depth order is one
/// painter sort. Block items: full cube from the icon
/// classification (top/side/overlay+tint; bottom uses
/// the side texture — the classification carries no
/// bottom face and it faces away in the portrait),
/// display from models/block/block.json
/// thirdperson_righthand rotation [75,45,0],
/// translation [0,2.5,0], scale 0.375 (left hand falls
/// back to the right transform with the left-hand fix,
/// OG deserializer rule). Flat items: generated sprite
/// quad, models/item/generated.json thirdperson
/// rotation [0,0,0], translation [0,3,1], scale 0.55.
/// Face shade is directional_brightness, as
/// item_model_quads. Empty for unclassified items.
pub fn held_item_quads(
    model: &mut PlayerModel,
    entity_pose: &PoseStack,
    item_id: i32,
    left_arm: bool,
) -> Vec<DynamicQuad> {
    let Some(kind) = item_icon_kind(item_id) else {
        return Vec::new();
    };
    let mut pose = item_in_hand_pose(model, entity_pose, left_arm);
    let transform = match kind {
        ItemIcon::Block { .. } => {
            ItemTransform::from_json_values([75.0, 45.0, 0.0], [0.0, 2.5, 0.0], [0.375; 3])
        }
        ItemIcon::Flat(_) | ItemIcon::FlatTinted(..) => {
            ItemTransform::from_json_values([0.0, 0.0, 0.0], [0.0, 3.0, 1.0], [0.55; 3])
        }
        // template_chest thirdperson_righthand.
        ItemIcon::Chest => {
            ItemTransform::from_json_values([75.0, 315.0, 0.0], [0.0, 2.5, 0.0], [0.375; 3])
        }
    };
    transform.apply(left_arm, &mut pose);
    let matrix = pose.last();
    let corners = [(0.0f32, 0.0f32), (0.0, 1.0), (1.0, 1.0), (1.0, 0.0)];
    let quad = |texture: &str, direction: Direction, tint: [f32; 3]| {
        let shade = directional_brightness(direction);
        let color = [shade * tint[0], shade * tint[1], shade * tint[2], 1.0];
        let mut vertices = [DynamicVertex::new([0.0; 3], [0.0; 2], color, [0.0, 1.0]); 4];
        for (i, &(s, t)) in corners.iter().enumerate() {
            vertices[i].pos = matrix.transform_point(cube_corner(direction, s, t));
            vertices[i].uv = [s, t];
        }
        let mut out = DynamicQuad::new(texture.to_string(), vertices);
        // OG RenderPipelines.item ALPHA_CUTOUT 0.1.
        out.alpha_cutoff = 0.1;
        out
    };
    match kind {
        ItemIcon::Flat(texture) => vec![
            quad(texture, Direction::South, [1.0; 3]),
            quad(texture, Direction::North, [1.0; 3]),
        ],
        ItemIcon::FlatTinted(texture, tint) => vec![
            quad(texture, Direction::South, tint),
            quad(texture, Direction::North, tint),
        ],
        ItemIcon::Block {
            top,
            side,
            overlay,
            tint,
            tint_side,
            see_through: _,
            right: _,
        } => {
            let side_tint = if tint_side { tint } else { [1.0; 3] };
            let mut out = Vec::new();
            for direction in [
                Direction::Down,
                Direction::North,
                Direction::South,
                Direction::West,
                Direction::East,
            ] {
                out.push(quad(side, direction, side_tint));
                if let Some(overlay) = overlay {
                    if direction != Direction::Down {
                        out.push(quad(overlay, direction, tint));
                    }
                }
            }
            out.push(quad(top, Direction::Up, tint));
            out
        }
        // Chest item is not a defined starter item, so
        // it cannot be held yet; tab icon uses the GUI
        // special-model faces. No fake held chest.
        ItemIcon::Chest => Vec::new(),
    }
}

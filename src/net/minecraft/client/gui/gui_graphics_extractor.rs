//! Port subset of `net.minecraft.client.gui.GuiGraphicsExtractor`
//! (26.4.1, decompiled individually, H GUI fix): item icon
//! render state shared by the device GLES GUI (hotbar,
//! inventory, creative) and host screenshot dumps, so the
//! two cannot diverge.
//!
//! OG item rendering uses the model display.gui transform
//! (block models: rotation [30,225,0], scale 0.625,
//! gui_light side). The projected cube silhouette in a 16px
//! slot is 14.14 wide x 15.73 tall: top diamond (shade 1.0),
//! left face (0.8), right face (0.6), tinted faces
//! multiplied. Flat (item/generated) items draw their sprite
//! full-slot. Count text is itemDecorations, drawn after the
//! icon in painter order (see hud::count_text_pos).
//! Nearest sampling on device (GUI textures GL_NEAREST).

use super::screens::inventory::inventory_screen::{item_icon_kind, ItemIcon};

/// One textured quad of an item icon: texture name, four
/// corners (x, y, u, v) in gui units, RGBA tint/shade.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IconFace {
    pub texture: &'static str,
    pub corners: [(f32, f32, f32, f32); 4],
    pub color: [f32; 4],
}

/// display.gui face shades (gui_light side).
pub const SHADE_TOP: f32 = 1.0;
pub const SHADE_LEFT: f32 = 0.8;
pub const SHADE_RIGHT: f32 = 0.6;

/// Icon faces for `item_id` in the slot at (x, y) of `size`
/// gui units, in painter order (sides, overlays, top).
/// Empty when the item has no icon classification.
pub fn item_icon_faces(item_id: i32, x: f32, y: f32, size: f32) -> Vec<IconFace> {
    icon_faces_for_kind(item_icon_kind(item_id), x, y, size)
}

/// Icon faces for an explicit classification (creative
/// tab icon items, ItemTabButton item model draw).
pub fn icon_faces_for_kind(
    kind: Option<super::screens::inventory::inventory_screen::ItemIcon>,
    x: f32,
    y: f32,
    size: f32,
) -> Vec<IconFace> {
    match kind {
        Some(ItemIcon::Flat(tex)) => vec![IconFace {
            texture: tex,
            corners: [
                (x, y, 0.0, 0.0),
                (x + size, y, 1.0, 0.0),
                (x + size, y + size, 1.0, 1.0),
                (x, y + size, 0.0, 1.0),
            ],
            color: [1.0; 4],
        }],
        Some(ItemIcon::FlatTinted(tex, tint)) => vec![IconFace {
            texture: tex,
            corners: [
                (x, y, 0.0, 0.0),
                (x + size, y, 1.0, 0.0),
                (x + size, y + size, 1.0, 1.0),
                (x, y + size, 0.0, 1.0),
            ],
            color: [tint[0], tint[1], tint[2], 1.0],
        }],
        Some(ItemIcon::Block {
            top,
            side,
            right,
            overlay,
            tint,
            tint_side,
            see_through,
        }) => {
            // OG display.gui projection, exact: cube
            // half-extent 0.5 * scale 0.625 * 16 = 5 gui
            // units at size 16, rotation [30,225,0]
            // (Rx30 * Ry225). Projected vertices (size 16,
            // centre 8,8): top (8, 8-5*(cos30+sin30*
            // sqrt2/2)) = (8,0.134), side corners
            // (8+-5*sqrt2, 8-5*(cos30-sin30*sqrt2/2)) =
            // (0.929/15.071, 3.670), centre vertex
            // (8, 8-5*sin30*sqrt2/2) = (8,7.205), bottom
            // (8,15.866). Silhouette 14.142 x 15.732.
            let cx = x + size / 2.0;
            let u = size / 16.0;
            let top_y = y + 0.133_974_6 * u;
            let corner_y = y + 3.669_873 * u;
            let mid_y = y + 7.205_331 * u;
            let bot_y = y + 15.866_025 * u;
            let hw = 7.071_068 * u;
            let shade = |base: [f32; 3], f: f32| [base[0] * f, base[1] * f, base[2] * f, 1.0];
            let side_tint = if tint_side { tint } else { [1.0; 3] };
            let left = [
                (cx - hw, corner_y, 0.0, 0.0),
                (cx, mid_y, 1.0, 0.0),
                (cx, bot_y, 1.0, 1.0),
                (cx - hw, bot_y - (mid_y - corner_y), 0.0, 1.0),
            ];
            let right_quad = [
                (cx, mid_y, 0.0, 0.0),
                (cx + hw, corner_y, 1.0, 0.0),
                (cx + hw, bot_y - (mid_y - corner_y), 1.0, 1.0),
                (cx, bot_y, 0.0, 1.0),
            ];
            let mut faces = Vec::new();
            if see_through {
                // Far inner faces (OG draws all element
                // faces; visible through leaf cutout holes
                // and the glass frame centre), darker.
                faces.push(IconFace {
                    texture: right.unwrap_or(side),
                    corners: right_quad,
                    color: shade(side_tint, SHADE_RIGHT * 0.7),
                });
                faces.push(IconFace {
                    texture: side,
                    corners: left,
                    color: shade(side_tint, SHADE_LEFT * 0.7),
                });
            }
            faces.push(IconFace {
                texture: side,
                corners: left,
                color: shade(side_tint, SHADE_LEFT),
            });
            faces.push(IconFace {
                texture: right.unwrap_or(side),
                corners: right_quad,
                color: shade(side_tint, SHADE_RIGHT),
            });
            if let Some(overlay) = overlay {
                faces.push(IconFace {
                    texture: overlay,
                    corners: left,
                    color: shade(tint, SHADE_LEFT),
                });
                faces.push(IconFace {
                    texture: overlay,
                    corners: right_quad,
                    color: shade(tint, SHADE_RIGHT),
                });
            }
            faces.push(IconFace {
                texture: top,
                corners: [
                    (cx, top_y, 0.0, 0.0),
                    (cx + hw, corner_y, 1.0, 0.0),
                    (cx, mid_y, 1.0, 1.0),
                    (cx - hw, corner_y, 0.0, 1.0),
                ],
                color: shade(tint, SHADE_TOP),
            });
            // Animated block textures (command_block
            // front/side/back are 16x64 strips, .mcmeta
            // frametime 10 interpolate): the model UV
            // addresses one 16x16 frame of the sprite,
            // never the whole strip squished into the
            // face. Frame 0 here; GUI animation of the
            // strip is deferred (stated).
            for face in &mut faces {
                if face.texture.starts_with("block/command_block_") {
                    for corner in &mut face.corners {
                        corner.3 *= 0.25;
                    }
                }
            }
            faces
        }
        Some(ItemIcon::Chest) => chest_icon_faces(x, y, size),
        None => Vec::new(),
    }
}

/// Chest special-model icon (OG items/chest.json
/// minecraft:special + item/template_chest display.gui
/// rotation [30,45,0], scale 0.625). ChestModel
/// createSingleBodyLayer (bytecode-traced): bottom
/// texOffs(0,19) box(1,0,1) 14x10x14, lid texOffs(0,0)
/// box(1,0,0) 14x5x14 at pose offset (0,9,1), lock
/// texOffs(0,0) box(7,-2,14) 2x4x1 at pose (0,9,1);
/// 64x64 entity/chest/normal. ModelPart cube UV layout:
/// up (u+d,v), down (u+d+w,v), then west/north/east/
/// south at (u,v+d) stepping by face width. Gui
/// rotation Ry45 shows west (left) + south/front with
/// lock (right) + lid top. Christmas texture select
/// (Dec 24-26) deferred; normal texture only.
fn chest_icon_faces(x: f32, y: f32, size: f32) -> Vec<IconFace> {
    let u = size / 16.0;
    let (cx, cy) = (x + size / 2.0, y + size / 2.0);
    // Project model-pixel point (centre 8,7,8) through
    // Ry45 then Rx30, scale 0.625 gui units per model
    // pixel at size 16.
    let project = |px: f32, py: f32, pz: f32| -> (f32, f32) {
        let (dx, dy, dz) = (px - 8.0, py - 7.0, pz - 8.0);
        let rx = (dx + dz) * std::f32::consts::FRAC_1_SQRT_2;
        let rz = (-dx + dz) * std::f32::consts::FRAC_1_SQRT_2;
        let ry = dy * 0.866_025_4 - rz * 0.5;
        (cx + rx * 0.625 * u, cy - ry * 0.625 * u)
    };
    // Face from 4 model corners + UV rect in 64px skin.
    let face = |corners: [(f32, f32, f32); 4], uv: (f32, f32, f32, f32), shade: f32| -> IconFace {
        let (u0, v0, w, h) = uv;
        let uvs = [
            (u0 / 64.0, v0 / 64.0),
            ((u0 + w) / 64.0, v0 / 64.0),
            ((u0 + w) / 64.0, (v0 + h) / 64.0),
            (u0 / 64.0, (v0 + h) / 64.0),
        ];
        let mut out = [(0.0, 0.0, 0.0, 0.0); 4];
        for i in 0..4 {
            let (sx, sy) = project(corners[i].0, corners[i].1, corners[i].2);
            out[i] = (sx, sy, uvs[i].0, uvs[i].1);
        }
        IconFace {
            texture: "entity/chest/normal",
            corners: out,
            color: [shade, shade, shade, 1.0],
        }
    };
    // West faces (x=1): u increases toward south (+z).
    // South faces (z=15): u increases toward east (+x).
    // Top face (y=14): u along +x, v along +z.
    // (corners, uv rect, shade): bottom west/south,
    // lid west/south/top, lock west/south/top
    // (lock x7..9, y7..11, z15..16).
    type ChestFace = ([(f32, f32, f32); 4], (f32, f32, f32, f32), f32);
    let faces: [ChestFace; 8] = [
        (
            [
                (1.0, 10.0, 1.0),
                (1.0, 10.0, 15.0),
                (1.0, 0.0, 15.0),
                (1.0, 0.0, 1.0),
            ],
            (0.0, 33.0, 14.0, 10.0),
            SHADE_LEFT,
        ),
        (
            [
                (1.0, 10.0, 15.0),
                (15.0, 10.0, 15.0),
                (15.0, 0.0, 15.0),
                (1.0, 0.0, 15.0),
            ],
            (42.0, 33.0, 14.0, 10.0),
            SHADE_RIGHT,
        ),
        (
            [
                (1.0, 14.0, 1.0),
                (1.0, 14.0, 15.0),
                (1.0, 9.0, 15.0),
                (1.0, 9.0, 1.0),
            ],
            (0.0, 14.0, 14.0, 5.0),
            SHADE_LEFT,
        ),
        (
            [
                (1.0, 14.0, 15.0),
                (15.0, 14.0, 15.0),
                (15.0, 9.0, 15.0),
                (1.0, 9.0, 15.0),
            ],
            (42.0, 14.0, 14.0, 5.0),
            SHADE_RIGHT,
        ),
        (
            [
                (1.0, 14.0, 1.0),
                (15.0, 14.0, 1.0),
                (15.0, 14.0, 15.0),
                (1.0, 14.0, 15.0),
            ],
            (14.0, 0.0, 14.0, 14.0),
            SHADE_TOP,
        ),
        (
            [
                (7.0, 11.0, 15.0),
                (7.0, 11.0, 16.0),
                (7.0, 7.0, 16.0),
                (7.0, 7.0, 15.0),
            ],
            (0.0, 1.0, 1.0, 4.0),
            SHADE_LEFT,
        ),
        (
            [
                (7.0, 11.0, 16.0),
                (9.0, 11.0, 16.0),
                (9.0, 7.0, 16.0),
                (7.0, 7.0, 16.0),
            ],
            (5.0, 1.0, 2.0, 4.0),
            SHADE_RIGHT,
        ),
        (
            [
                (7.0, 11.0, 15.0),
                (9.0, 11.0, 15.0),
                (9.0, 11.0, 16.0),
                (7.0, 11.0, 16.0),
            ],
            (1.0, 0.0, 2.0, 1.0),
            SHADE_TOP,
        ),
    ];
    faces
        .into_iter()
        .map(|(corners, uv, shade)| face(corners, uv, shade))
        .collect()
}

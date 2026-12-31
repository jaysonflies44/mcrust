//! Partial port of
//! `net/minecraft/client/renderer/feature/ShadowFeatureRenderer`
//! plus the EntityRenderer shadow-piece extraction — G7,
//! TESTED_PARTIAL (tests/g7_model_hand.rs).
//!
//! Decompiled individually 2026-12-31: radius 0.5 for the
//! avatar, strength 1, pow = (1 - distSq/256) * strength
//! (only when > 0), search x/z floor(entity +- radius),
//! y floor(entityY - min(pow/0.5 - 1, radius))..=
//! floor(entityY); a piece needs the below block to be a
//! full collision cube with max local raw brightness > 3;
//! alpha = clamp(powerAtDepth * 0.5 *
//! lightmapBrightness(brightness), 0, 1), powerAtDepth
//! decreasing 0.5 per block below the entity; quad UVs
//! from relative x/z and radius; light coords full bright.
//! H re-trace (2026-12-31, EntityRenderer.extractShadow +
//! ShadowFeatureRenderer.prepare): radius is
//! min(shadowRadius, 32), the piece quad sits exactly on
//! the below-block shape top (relativeY + shape.minY,
//! no +0.001 lift — depth LEQUAL passes coplanar, OG
//! GREATER_EQUAL in reversed-Z), and the local player's
//! shadow is only extracted when detached/sleeping
//! (LevelExtractor gate in level_renderer.rs), so it is
//! not a floating dark disc in first person. The
//! shadow.png texture is black with a radial alpha
//! gradient, TRANSLUCENT blend, no depth write.

use crate::platform::render_math::{light_coords, DynamicQuad, DynamicVertex};

pub const SHADOW_TEXTURE: &str = "misc/shadow";

/// World queries the shadow extraction needs.
pub trait ShadowWorld {
    /// Full-cube collision + renders (starter: hasCollision).
    fn is_full_cube(&self, x: i32, y: i32, z: i32) -> bool;
    /// Max local raw brightness (sky/block, sky dampened
    /// by skyDarken in the caller).
    fn raw_brightness(&self, x: i32, y: i32, z: i32) -> i32;
}

/// lightmap brightness curve value for a raw level:
/// get_brightness(level/15) host form.
pub fn lightmap_brightness(level: i32) -> f32 {
    let l = level.clamp(0, 15) as f32 / 15.0;
    l / (4.0 - 3.0 * l)
}

pub fn shadow_quads(
    world: &dyn ShadowWorld,
    entity_pos: [f32; 3],
    camera_pos: [f32; 3],
    radius: f32,
    strength: f32,
) -> Vec<DynamicQuad> {
    let mut out = Vec::new();
    let dx = entity_pos[0] - camera_pos[0];
    let dy = entity_pos[1] - camera_pos[1];
    let dz = entity_pos[2] - camera_pos[2];
    let dist_sq = dx * dx + dy * dy + dz * dz;
    let radius = radius.min(32.0);
    let pow = (1.0 - dist_sq / 256.0) * strength;
    if pow <= 0.0 {
        return out;
    }
    let x_min = (entity_pos[0] - radius).floor() as i32;
    let x_max = (entity_pos[0] + radius).floor() as i32;
    let z_min = (entity_pos[2] - radius).floor() as i32;
    let z_max = (entity_pos[2] + radius).floor() as i32;
    let y_top = entity_pos[1].floor() as i32;
    let y_bottom = (entity_pos[1] - (pow / 0.5 - 1.0).min(radius)).floor() as i32;
    for x in x_min..=x_max {
        for z in z_min..=z_max {
            for y in y_bottom..=y_top {
                // Below block is (x, y-1, z) in OG piece
                // terms: shape below the search position.
                if !world.is_full_cube(x, y - 1, z) {
                    continue;
                }
                let brightness = world.raw_brightness(x, y, z);
                if brightness <= 3 {
                    continue;
                }
                let depth = entity_pos[1] - y as f32;
                let power_at_depth = pow - depth * 0.5;
                if power_at_depth <= 0.0 {
                    continue;
                }
                let alpha =
                    (power_at_depth * 0.5 * lightmap_brightness(brightness)).clamp(0.0, 1.0);
                if alpha <= 0.0 {
                    continue;
                }
                // Relative quad over the full cube top.
                let x01 = x as f32 - entity_pos[0];
                let x11 = x01 + 1.0;
                let z01 = z as f32 - entity_pos[2];
                let z11 = z01 + 1.0;
                let u0 = -x01 / (2.0 * radius) + 0.5;
                let u1 = -x11 / (2.0 * radius) + 0.5;
                let v0 = -z01 / (2.0 * radius) + 0.5;
                let v1 = -z11 / (2.0 * radius) + 0.5;
                // OG: relativeY + shapeBelow.minY = the
                // below block's top, exactly coplanar.
                let y01 = y as f32;
                let color = [1.0, 1.0, 1.0, alpha];
                let light = light_coords(15, 15);
                let vertices = [
                    DynamicVertex::new([x as f32, y01, z as f32], [u0, v0], color, light),
                    DynamicVertex::new([x as f32, y01, z as f32 + 1.0], [u0, v1], color, light),
                    DynamicVertex::new(
                        [x as f32 + 1.0, y01, z as f32 + 1.0],
                        [u1, v1],
                        color,
                        light,
                    ),
                    DynamicVertex::new([x as f32 + 1.0, y01, z as f32], [u1, v0], color, light),
                ];
                let mut quad = DynamicQuad::new(SHADOW_TEXTURE, vertices);
                quad.blend = true;
                quad.depth_write = false;
                quad.cull = false;
                quad.apply_lightmap = false;
                out.push(quad);
            }
        }
    }
    out
}

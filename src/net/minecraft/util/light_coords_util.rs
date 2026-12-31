//! Partial port of `net/minecraft/util/LightCoordsUtil` —
//! G7, TESTED_PARTIAL (tests/g7_lighting.rs).
//!
//! Decompiled individually 2026-12-31. OG packing:
//! `pack(block, sky) = block << 4 | sky << 20`, which is
//! also the smooth byte form (block byte = level*16 in
//! the low byte, sky byte = level*16 shifted by 16).
//! `smoothBlend` preserves the exact integer arithmetic,
//! centre-dominance fix-ups and the `16711935` mask.

pub const FULL_BRIGHT: i32 = 15_728_880;
pub const FULL_SKY: i32 = 15_728_640;
pub const MAX_SMOOTH_LIGHT_LEVEL: i32 = 240;

pub const fn pack(block: i32, sky: i32) -> i32 {
    (block << 4) | (sky << 20)
}

pub const fn block(packed: i32) -> i32 {
    (packed >> 4) & 15
}

pub const fn sky(packed: i32) -> i32 {
    (packed >> 20) & 15
}

pub const fn with_block(coords: i32, block: i32) -> i32 {
    (coords & 0x00FF_0000) | (block << 4)
}

pub const fn smooth_pack(block: i32, sky: i32) -> i32 {
    (block & 0xFF) | ((sky & 0xFF) << 16)
}

pub const fn smooth_block(packed: i32) -> i32 {
    packed & 0xFF
}

pub const fn smooth_sky(packed: i32) -> i32 {
    (packed >> 16) & 0xFF
}

pub fn add_smooth_block_emission(light_coords: i32, block_light_emission: f32) -> i32 {
    let emission = block_light_emission.clamp(0.0, 1.0);
    let emitted = (emission * 240.0) as i32;
    let block = (smooth_block(light_coords) + emitted).min(240);
    smooth_pack(block, smooth_sky(light_coords))
}

pub fn max(coords1: i32, coords2: i32) -> i32 {
    pack(
        block(coords1).max(block(coords2)),
        sky(coords1).max(sky(coords2)),
    )
}

pub fn light_coords_with_emission(light_coords: i32, emission: i32) -> i32 {
    if emission == 0 {
        return light_coords;
    }
    pack(
        block(light_coords).max(emission),
        sky(light_coords).max(emission),
    )
}

/// OG `smoothBlend`: when the centre sky or block level
/// exceeds 2, a fully dark neighbour becomes the centre
/// and a neighbour with zero sky level inherits the
/// centre sky bits; then the integer average is masked
/// to the two smooth bytes.
pub fn smooth_blend(neighbor1: i32, neighbor2: i32, neighbor3: i32, center: i32) -> i32 {
    let mut n1 = neighbor1;
    let mut n2 = neighbor2;
    let mut n3 = neighbor3;
    if sky(center) > 2 || block(center) > 2 {
        if n1 == 0 {
            n1 = center;
        } else if sky(n1) == 0 {
            n1 |= center & 0x00FF_0000;
        }
        if n2 == 0 {
            n2 = center;
        } else if sky(n2) == 0 {
            n2 |= center & 0x00FF_0000;
        }
        if n3 == 0 {
            n3 = center;
        } else if sky(n3) == 0 {
            n3 |= center & 0x00FF_0000;
        }
    }
    (n1.wrapping_add(n2).wrapping_add(n3).wrapping_add(center) >> 2) & 16_711_935
}

#[allow(clippy::too_many_arguments)]
pub fn smooth_weighted_blend(
    coords1: i32,
    coords2: i32,
    coords3: i32,
    coords4: i32,
    weight1: f32,
    weight2: f32,
    weight3: f32,
    weight4: f32,
) -> i32 {
    let sky = (smooth_sky(coords1) as f32 * weight1
        + smooth_sky(coords2) as f32 * weight2
        + smooth_sky(coords3) as f32 * weight3
        + smooth_sky(coords4) as f32 * weight4) as i32;
    let block = (smooth_block(coords1) as f32 * weight1
        + smooth_block(coords2) as f32 * weight2
        + smooth_block(coords3) as f32 * weight3
        + smooth_block(coords4) as f32 * weight4) as i32;
    smooth_pack(block, sky)
}

/// Starter-scope `getLightCoords`: emissive rendering is
/// full bright; otherwise block light is at least the
/// state's own emission. The caller supplies the packed
/// brightness (BrightnessGetter.DEFAULT equivalent).
pub fn get_light_coords(packed_brightness: i32, emissive_rendering: bool, emission: i32) -> i32 {
    if emissive_rendering {
        return FULL_BRIGHT;
    }
    if block(packed_brightness) < emission {
        with_block(packed_brightness, emission)
    } else {
        packed_brightness
    }
}

/// Smooth byte (0..=240) to shader UV2 coordinate.
pub fn byte_to_coord(byte: i32) -> f32 {
    byte.clamp(0, 255) as f32 / 255.0
}

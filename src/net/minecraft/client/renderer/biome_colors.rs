//! Partial port of `net/minecraft/client/renderer/BiomeColors`
//! plus `ClientLevel.calculateBlockTint` / `BlockTintCache`
//! — H stream (2026-12-31), TESTED_PARTIAL
//! (tests/h_render.rs).
//!
//! Decompiled individually 2026-12-31 (BiomeColors,
//! ClientLevel, Options): grass/foliage/dry-foliage/water
//! colour resolvers delegate to
//! `level.getBlockTint(pos, resolver)`, which is
//! `ClientLevel.calculateBlockTint`: with
//! `options.biomeBlendRadius` (IntRange 0..7, default 2)
//! `dist == 0` returns the single biome colour, else it
//! averages the resolver colour over the
//! (2*dist+1)^2 columns at the same Y with integer
//! per-channel division (`totalRed / count` etc. on
//! ARGB bytes). Results are cached per resolver in a
//! BlockTintCache; here the section compiler holds the
//! cache (see section_compiler tint cache), this module
//! owns the exact averaging math.

/// Which OG colour resolver a tint comes from
/// (BiomeColors GRASS/FOLIAGE/DRY_FOLIAGE/WATER; J adds
/// dry foliage for leaf_litter).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TintKind {
    Grass,
    Foliage,
    Water,
    DryFoliage,
}

/// OG BlockColors.createDefault tint source for a defined
/// block id (stream J): grass_block/short_grass grass,
/// oak_leaves foliage, spruce_leaves constant -10380959,
/// leaf_litter dry foliage; poplar leaves/red_shrub/
/// brown_mushroom/sapling have no tint source (their models
/// carry no tintindex either). Returns None for untinted.
pub fn block_tint_kind(block_id: i32) -> Option<TintKind> {
    use crate::net::minecraft::world::level::block::blocks;
    match block_id {
        blocks::GRASS_BLOCK | blocks::SHORT_GRASS => Some(TintKind::Grass),
        blocks::OAK_LEAVES => Some(TintKind::Foliage),
        blocks::LEAF_LITTER => Some(TintKind::DryFoliage),
        _ => None,
    }
}

/// OG constant tint for spruce_leaves (BlockColors
/// constant(-10380959) = #619961), if applicable.
pub fn block_constant_tint(block_id: i32) -> Option<[f32; 3]> {
    use crate::net::minecraft::world::level::block::blocks;
    if block_id == blocks::SPRUCE_LEAVES {
        Some([
            0x61 as f32 / 255.0,
            0x99 as f32 / 255.0,
            0x61 as f32 / 255.0,
        ])
    } else {
        None
    }
}

/// OG Options.biomeBlendRadius: IntRange(0, 7), default 2.
pub const BIOME_BLEND_RADIUS_DEFAULT: i32 = 2;
pub const BIOME_BLEND_RADIUS_MAX: i32 = 7;

pub fn clamp_biome_blend_radius(radius: i32) -> i32 {
    radius.clamp(0, BIOME_BLEND_RADIUS_MAX)
}

/// ClientLevel.calculateBlockTint averaging: `color_at`
/// returns the resolver colour (RGB floats in 0..=1,
/// derived from ARGB bytes) at a column; the average is
/// computed in byte space with integer division exactly
/// like OG `ARGB.color(totalRed / count, ...)`.
pub fn calculate_block_tint(
    radius: i32,
    pos: [i32; 3],
    color_at: &dyn Fn(i32, i32, i32) -> [f32; 3],
) -> [f32; 3] {
    let dist = clamp_biome_blend_radius(radius);
    if dist == 0 {
        return color_at(pos[0], pos[1], pos[2]);
    }
    let count = (dist * 2 + 1) * (dist * 2 + 1);
    let mut totals = [0i32; 3];
    for dz in -dist..=dist {
        for dx in -dist..=dist {
            let color = color_at(pos[0] + dx, pos[1], pos[2] + dz);
            for channel in 0..3 {
                totals[channel] += (color[channel] * 255.0).round() as i32;
            }
        }
    }
    [
        (totals[0] / count) as f32 / 255.0,
        (totals[1] / count) as f32 / 255.0,
        (totals[2] / count) as f32 / 255.0,
    ]
}

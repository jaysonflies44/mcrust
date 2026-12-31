//! Port of `net/minecraft/world/level/levelgen/placement/FeaturePlacer`
//! — G8, TESTED_PARTIAL. Decompiled individually 2026-12-31.
//!
//! Stack processing transcribed exactly: positions/modifier
//! indices popped from the end, modified positions pushed in
//! reverse for the next modifier, final positions placed in
//! modified order. RNG order therefore matches OG.

use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::util::random_source::RandomSource;
use crate::net::minecraft::world::level::levelgen::feature::feature;

use super::placed_feature::PlacedFeature;
use super::placement_context::PlacementContext;

pub fn place_with_biome_check(
    context: &mut PlacementContext,
    placed_feature_id: &str,
    placed_feature: &PlacedFeature,
    random: &mut dyn RandomSource,
    origin: BlockPos,
) -> bool {
    place(
        context,
        placed_feature_id,
        placed_feature,
        random,
        origin,
        true,
    )
}

pub fn place(
    context: &mut PlacementContext,
    placed_feature_id: &str,
    placed_feature: &PlacedFeature,
    random: &mut dyn RandomSource,
    origin: BlockPos,
    biome_check: bool,
) -> bool {
    if biome_check {
        context.top_feature = Some(placed_feature_id.to_string());
    }
    let placement = &placed_feature.placement;
    if placement.is_empty() {
        return feature::place(context, random, origin, &placed_feature.feature);
    }
    let mut placed_any = false;
    let mut positions: Vec<BlockPos> = vec![origin];
    let mut modifier_indices: Vec<usize> = vec![0];
    let mut modified_positions: Vec<BlockPos> = Vec::new();
    while let Some(pos) = positions.pop() {
        let modifier_index = modifier_indices.pop().expect("paired stack");
        let modifier = &placement[modifier_index];
        modifier.modify(context, random, pos, &mut modified_positions);
        let next_modifier_index = modifier_index + 1;
        if next_modifier_index < placement.len() {
            for i in (0..modified_positions.len()).rev() {
                positions.push(modified_positions[i]);
                modifier_indices.push(next_modifier_index);
            }
        } else {
            for next_pos in &modified_positions {
                placed_any |= feature::place(context, random, *next_pos, &placed_feature.feature);
            }
        }
        modified_positions.clear();
    }
    placed_any
}

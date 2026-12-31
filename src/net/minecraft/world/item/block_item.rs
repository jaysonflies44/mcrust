//! Port of `net/minecraft/world/item/BlockItem` — C1 + C7,
//! TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30 (tools/evidence_c7.py). C7 adds the placement
//! state rules for the starter set, traced per subclass:
//! RotatedPillarBlock axis = clickedFace axis; GrassBlock
//! snowy = above block in snow tag; LeavesBlock persistent =
//! true, waterlogged = source water at pos (none in starter
//! scope), distance from neighbours capped at 7 (log /
//! prevents-decay neighbour contributes 0, leaves contribute
//! their distance; placed distance = min+1 capped 7).
//! BlockItem.place order (canPlace -> state -> collision ->
//! setBlock flags 11 -> consume 1) lives in
//! MultiPlayerGameMode::place; place sound deferred (stated).

use super::item::Item;
use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::core::direction::{Axis, Direction};
use crate::net::minecraft::core::registries::built_in_registries::BuiltInRegistries;
use crate::net::minecraft::world::level::block::block::BlockKind;
use crate::net::minecraft::world::level::block::state::block_state::BlockState;
use crate::net::minecraft::world::level::block::state::properties::property::PropertyValue;

/// `BlockItem.getBlock()` as a block registry id.
pub fn get_block(item: &Item) -> Option<i32> {
    item.block_id()
}

/// OG BlockItem.getPlacementState for the starter kinds.
/// `state_at` reads the world (neighbour rules).
pub fn get_placement_state(
    registries: &BuiltInRegistries,
    block_id: i32,
    clicked_face: Direction,
    placement_pos: BlockPos,
    state_at: &dyn Fn(BlockPos) -> BlockState,
) -> Option<BlockState> {
    let block = registries.block.by_id_value(block_id)?;
    let mut state = block.default_block_state();
    match block.kind() {
        BlockKind::RotatedPillar => {
            state = block.set_value(&state, "axis", PropertyValue::Axis(clicked_face.get_axis()));
        }
        BlockKind::Grass => {
            let above = state_at(placement_pos.above());
            let above_name = registries
                .block
                .by_id_value(above.get_block_id())
                .map(|b| b.key().identifier().get_path().to_string())
                .unwrap_or_default();
            // BlockTags.SNOW contents (JAR tag JSON, evidence_c7).
            let snowy = matches!(above_name.as_str(), "snow" | "snow_block" | "powder_snow");
            state = block.set_value(&state, "snowy", PropertyValue::Boolean(snowy));
        }
        BlockKind::Leaves => {
            state = block.set_value(&state, "persistent", PropertyValue::Boolean(true));
            // LeavesBlock.getStateForPlacement: waterlogged =
            // replaced fluid is water source (G9).
            let replaced = state_at(placement_pos).get_fluid_state();
            state = block.set_value(
                &state,
                "waterlogged",
                PropertyValue::Boolean(replaced.is_source_of_type(
                    crate::net::minecraft::world::level::material::fluid::Fluid::Water,
                )),
            );
            let mut best = 7i32;
            for dir in Direction::VALUES {
                let neighbour = state_at(placement_pos.relative(dir));
                if let Some(nb) = registries.block.by_id_value(neighbour.get_block_id()) {
                    let name = nb.key().identifier().get_path();
                    // BlockTags.PREVENTS_NEARBY_LEAF_DECAY: logs.
                    let contribution = if name.ends_with("_log") || name.ends_with("_wood") {
                        Some(0)
                    } else if nb.kind() == BlockKind::Leaves {
                        match nb.get_value(&neighbour, "distance") {
                            PropertyValue::Integer(d) => Some(d),
                            _ => None,
                        }
                    } else {
                        None
                    };
                    if let Some(d) = contribution {
                        best = best.min(d + 1);
                    }
                }
            }
            state = block.set_value(&state, "distance", PropertyValue::Integer(best.min(7)));
        }
        _ => {}
    }
    let _ = Axis::Y;
    Some(state)
}

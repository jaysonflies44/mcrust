//! Partial port of
//! `net/minecraft/world/level/chunk/PalettedContainerFactory` — C2,
//! TESTED_PARTIAL.
//!
//! Decompiled individually 2026-12-30. OG record: blockStatesStrategy
//! (Strategy.createForBlockStates(Block.BLOCK_STATE_REGISTRY)),
//! defaultBlockState (Blocks.AIR.defaultBlockState()), biome
//! strategies over Holder<Biome> with defaultBiome = plains, plus
//! codecs. C2 adaptation (DECISIONS.md): BLOCK_STATE_REGISTRY does
//! not exist until every block's states do (C1), so the block-state
//! global map is the starter states enumerated from the registry;
//! biome holders are i32 holder ids with caller-supplied registry
//! size/default (Biome registry not ported). Codecs deferred.

use super::paletted_container::PalettedContainer;
use super::strategy::Strategy;
use crate::net::minecraft::core::id_map::VecIdMap;
use crate::net::minecraft::core::registries::built_in_registries::BuiltInRegistries;
use crate::net::minecraft::world::level::block::state::block_state::BlockState;
use std::sync::Arc;

#[derive(Clone)]
pub struct PalettedContainerFactory {
    block_states_strategy: Strategy<BlockState>,
    default_block_state: BlockState,
    noise_biome_strategy: Strategy<i32>,
    biome_strategy: Strategy<i32>,
    default_biome: i32,
}

impl PalettedContainerFactory {
    /// `create(RegistryAccess)` subset: block-state strategy from the
    /// starter states in BuiltInRegistries.BLOCK (registration order,
    /// then state-definition order per block); biome strategies over
    /// holder ids 0..biome_count with caller-supplied default.
    pub fn create(registries: &BuiltInRegistries, biome_count: i32, default_biome: i32) -> Self {
        let mut states: Vec<BlockState> = Vec::new();
        for id in 0..registries.block.size() as i32 {
            if let Some(block) = registries.block.by_id_value(id) {
                for index in 0..block.get_state_definition().get_possible_states().len() {
                    states.push(block.state_at(index));
                }
            }
        }
        let block_states_strategy =
            Strategy::create_for_block_states(Arc::new(VecIdMap::new(states)));
        let default_block_state = registries.default_block().default_block_state();
        let biome_map = Arc::new(VecIdMap::new((0..biome_count).collect::<Vec<i32>>()));
        Self {
            block_states_strategy,
            default_block_state,
            noise_biome_strategy: Strategy::create_for_noise_biomes(biome_map.clone()),
            biome_strategy: Strategy::create_for_biomes(biome_map),
            default_biome,
        }
    }

    pub fn create_for_block_states(&self) -> PalettedContainer<BlockState> {
        PalettedContainer::new(
            self.default_block_state.clone(),
            self.block_states_strategy.clone(),
        )
    }

    pub fn create_for_noise_biomes(&self) -> PalettedContainer<i32> {
        PalettedContainer::new(self.default_biome, self.noise_biome_strategy.clone())
    }

    pub fn create_for_noise_biomes_initializer(
        &self,
        initializer: &dyn Fn(i32, i32, i32) -> i32,
    ) -> PalettedContainer<i32> {
        PalettedContainer::from_initializer(self.noise_biome_strategy.clone(), initializer)
    }

    pub fn create_for_biomes(&self) -> PalettedContainer<i32> {
        PalettedContainer::new(self.default_biome, self.biome_strategy.clone())
    }

    pub fn block_states_strategy(&self) -> &Strategy<BlockState> {
        &self.block_states_strategy
    }

    pub fn biome_strategy(&self) -> &Strategy<i32> {
        &self.biome_strategy
    }

    pub fn default_block_state(&self) -> &BlockState {
        &self.default_block_state
    }
}

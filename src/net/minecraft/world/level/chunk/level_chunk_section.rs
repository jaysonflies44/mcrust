//! Port of `net/minecraft/world/level/chunk/LevelChunkSection`
//! (+ `1BlockCounter`) — C2, TESTED_PARTIAL.
//!
//! Decompiled individually 2026-12-30. BIOME_CONTAINER_BITS=2.
//! Short counts: nonEmptyBlockCount, fluidCount,
//! tickingBlockCount, tickingFluidCount. setBlockState returns the
//! previous state and adjusts counts: non-air old/new move
//! nonEmpty; isRandomlyTicking moves tickingBlock; fluid non-empty
//! moves fluid; fluid randomly ticking moves tickingFluid (all
//! inside the non-air branch, OG order). recalcBlockCounts via the
//! BlockCounter over states.count. Deferred: read/write buffer
//! surface (Phase 12; getSerializedSize logic is 4 + states +
//! biomes), skyLightSources.

use super::paletted_container::PalettedContainer;
use super::paletted_container_factory::PalettedContainerFactory;
use super::paletted_container_ro::PalettedContainerRO;
use crate::net::minecraft::world::level::block::state::block_state::BlockState;

pub const BIOME_CONTAINER_BITS: i32 = 2;

#[derive(Clone)]
pub struct LevelChunkSection {
    states: PalettedContainer<BlockState>,
    biomes: PalettedContainer<i32>,
    non_empty_block_count: i16,
    fluid_count: i16,
    ticking_block_count: i16,
    ticking_fluid_count: i16,
}

impl LevelChunkSection {
    pub fn new(states: PalettedContainer<BlockState>, biomes: PalettedContainer<i32>) -> Self {
        let mut section = Self {
            states,
            biomes,
            non_empty_block_count: 0,
            fluid_count: 0,
            ticking_block_count: 0,
            ticking_fluid_count: 0,
        };
        section.recalc_block_counts();
        section
    }

    pub fn from_factory(factory: &PalettedContainerFactory) -> Self {
        Self {
            states: factory.create_for_block_states(),
            biomes: factory.create_for_biomes(),
            non_empty_block_count: 0,
            fluid_count: 0,
            ticking_block_count: 0,
            ticking_fluid_count: 0,
        }
    }

    pub fn copy(&self) -> Self {
        Self {
            states: self.states.copy(),
            biomes: self.biomes.copy(),
            non_empty_block_count: self.non_empty_block_count,
            fluid_count: self.fluid_count,
            ticking_block_count: self.ticking_block_count,
            ticking_fluid_count: self.ticking_fluid_count,
        }
    }

    pub fn get_block_state(&self, x: i32, y: i32, z: i32) -> BlockState {
        self.states.get(x, y, z)
    }

    /// FluidState emptiness/ticking for the state at local coords
    /// (FluidState type itself deferred, Phase 9).
    pub fn fluid_is_empty(&self, x: i32, y: i32, z: i32) -> bool {
        self.states.get(x, y, z).fluid_is_empty()
    }

    pub fn set_block_state(
        &mut self,
        x: i32,
        y: i32,
        z: i32,
        state: BlockState,
        check_threading: bool,
    ) -> BlockState {
        let previous = if check_threading {
            self.states.get_and_set(x, y, z, state.clone())
        } else {
            self.states.get_and_set_unchecked(x, y, z, state.clone())
        };
        if !previous.is_air() {
            self.non_empty_block_count -= 1;
            if previous.is_randomly_ticking() {
                self.ticking_block_count -= 1;
            }
            if !previous.fluid_is_empty() {
                self.fluid_count -= 1;
            }
            if previous.fluid_is_randomly_ticking() {
                self.ticking_fluid_count -= 1;
            }
        }
        if !state.is_air() {
            self.non_empty_block_count += 1;
            if state.is_randomly_ticking() {
                self.ticking_block_count += 1;
            }
            if !state.fluid_is_empty() {
                self.fluid_count += 1;
            }
            if state.fluid_is_randomly_ticking() {
                self.ticking_fluid_count += 1;
            }
        }
        previous
    }

    pub fn set_block_state_default(
        &mut self,
        x: i32,
        y: i32,
        z: i32,
        state: BlockState,
    ) -> BlockState {
        self.set_block_state(x, y, z, state, true)
    }

    pub fn has_only_air(&self) -> bool {
        self.non_empty_block_count == 0
    }

    pub fn has_fluid(&self) -> bool {
        self.fluid_count > 0
    }

    pub fn is_randomly_ticking_blocks(&self) -> bool {
        self.ticking_block_count > 0
    }

    pub fn is_randomly_ticking_fluids(&self) -> bool {
        self.ticking_fluid_count > 0
    }

    pub fn recalc_block_counts(&mut self) {
        let mut non_empty: i16 = 0;
        let mut fluid: i16 = 0;
        let mut ticking_block: i16 = 0;
        let mut ticking_fluid: i16 = 0;
        self.states.count(&mut |state, count| {
            if !state.is_air() {
                non_empty += count as i16;
                if state.is_randomly_ticking() {
                    ticking_block += count as i16;
                }
                if !state.fluid_is_empty() {
                    fluid += count as i16;
                }
                if state.fluid_is_randomly_ticking() {
                    ticking_fluid += count as i16;
                }
            }
        });
        self.non_empty_block_count = non_empty;
        self.fluid_count = fluid;
        self.ticking_block_count = ticking_block;
        self.ticking_fluid_count = ticking_fluid;
    }

    pub fn get_biomes(&self) -> &PalettedContainer<i32> {
        &self.biomes
    }

    /// LevelChunkSection.biomes assignment from
    /// ChunkAccess.fillBiomes (G8).
    pub fn set_biomes(&mut self, biomes: PalettedContainer<i32>) {
        self.biomes = biomes;
    }

    pub fn get_biome(&self, x: i32, y: i32, z: i32) -> i32 {
        self.biomes.get(x, y, z)
    }

    pub fn get_states(&self) -> &PalettedContainer<BlockState> {
        &self.states
    }

    pub fn maybe_has(&self, predicate: &dyn Fn(&BlockState) -> bool) -> bool {
        self.states.maybe_has(predicate)
    }

    pub fn non_empty_block_count(&self) -> i16 {
        self.non_empty_block_count
    }

    pub fn fluid_count(&self) -> i16 {
        self.fluid_count
    }

    pub fn ticking_block_count(&self) -> i16 {
        self.ticking_block_count
    }

    pub fn ticking_fluid_count(&self) -> i16 {
        self.ticking_fluid_count
    }
}

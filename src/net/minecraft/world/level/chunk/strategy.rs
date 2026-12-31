//! Port of `net/minecraft/world/level/chunk/Strategy`
//! (+ anonymous subclasses $1/$2/$3) — C2, TESTED_PARTIAL.
//!
//! Decompiled individually and bytecode-checked 2026-12-30
//! (tools/evidence_c2.py). Configurations: ZERO_BITS=Simple(single,0),
//! ONE/TWO/THREE/FOUR_BITS_LINEAR=Simple(linear,1..4),
//! FIVE..EIGHT_BITS_HASHMAP=Simple(hashmap,5..8).
//! createForBlockStates: bitsPerAxis=4; switch entryBits
//!   0->ZERO, 1|2|3|4->FOUR_BITS_LINEAR, 5..8 hashmap, else Global.
//! createForNoiseBiomes: bitsPerAxis=2; 0->ZERO, 1,2,3 linear, else
//!   Global.
//! createForBiomes: bitsPerAxis=4; 0->ZERO, 1..4 linear, 5..8
//!   hashmap, else Global.
//! Global = Global(globalPaletteBitsInMemory, entryBits) where
//! globalPaletteBitsInMemory = ceillog2(globalMap.size()).
//! entryCount = 1 << (bitsPerAxis*3); getIndex(x,y,z) =
//! ((y<<bitsPerAxis)|z)<<bitsPerAxis | x.

use super::configuration::{Configuration, PaletteFactoryKind};
use super::global_palette::GlobalPalette;
use crate::net::minecraft::core::id_map::IdMap;
use crate::net::minecraft::util::mth;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StrategyKind {
    BlockStates,
    NoiseBiomes,
    Biomes,
}

const ZERO_BITS: Configuration = Configuration::Simple {
    factory: PaletteFactoryKind::SingleValue,
    bits: 0,
};
const ONE_BIT_LINEAR: Configuration = Configuration::Simple {
    factory: PaletteFactoryKind::Linear,
    bits: 1,
};
const TWO_BITS_LINEAR: Configuration = Configuration::Simple {
    factory: PaletteFactoryKind::Linear,
    bits: 2,
};
const THREE_BITS_LINEAR: Configuration = Configuration::Simple {
    factory: PaletteFactoryKind::Linear,
    bits: 3,
};
const FOUR_BITS_LINEAR: Configuration = Configuration::Simple {
    factory: PaletteFactoryKind::Linear,
    bits: 4,
};
const FIVE_BITS_HASHMAP: Configuration = Configuration::Simple {
    factory: PaletteFactoryKind::HashMap,
    bits: 5,
};
const SIX_BITS_HASHMAP: Configuration = Configuration::Simple {
    factory: PaletteFactoryKind::HashMap,
    bits: 6,
};
const SEVEN_BITS_HASHMAP: Configuration = Configuration::Simple {
    factory: PaletteFactoryKind::HashMap,
    bits: 7,
};
const EIGHT_BITS_HASHMAP: Configuration = Configuration::Simple {
    factory: PaletteFactoryKind::HashMap,
    bits: 8,
};

#[derive(Clone)]
pub struct Strategy<T> {
    kind: StrategyKind,
    global_map: Arc<dyn IdMap<T> + Send + Sync>,
    global_palette: GlobalPalette<T>,
    global_palette_bits_in_memory: i32,
    bits_per_axis: i32,
    entry_count: i32,
}

impl<T> Strategy<T> {
    fn new(
        kind: StrategyKind,
        global_map: Arc<dyn IdMap<T> + Send + Sync>,
        bits_per_axis: i32,
    ) -> Self {
        let global_palette = GlobalPalette::new(global_map.clone());
        let global_palette_bits_in_memory =
            Self::minimum_bits_required_for_distinct_values(global_map.size() as i32);
        Self {
            kind,
            global_map,
            global_palette,
            global_palette_bits_in_memory,
            bits_per_axis,
            entry_count: 1 << (bits_per_axis * 3),
        }
    }

    pub fn create_for_block_states(global_map: Arc<dyn IdMap<T> + Send + Sync>) -> Self {
        Self::new(StrategyKind::BlockStates, global_map, 4)
    }

    pub fn create_for_noise_biomes(global_map: Arc<dyn IdMap<T> + Send + Sync>) -> Self {
        Self::new(StrategyKind::NoiseBiomes, global_map, 2)
    }

    pub fn create_for_biomes(global_map: Arc<dyn IdMap<T> + Send + Sync>) -> Self {
        Self::new(StrategyKind::Biomes, global_map, 4)
    }

    pub fn entry_count(&self) -> i32 {
        self.entry_count
    }

    pub fn count_per_axis(&self) -> i32 {
        1 << self.bits_per_axis
    }

    pub fn get_index(&self, x: i32, y: i32, z: i32) -> i32 {
        ((y << self.bits_per_axis) | z) << self.bits_per_axis | x
    }

    pub fn global_map(&self) -> &Arc<dyn IdMap<T> + Send + Sync> {
        &self.global_map
    }

    pub fn global_palette(&self) -> &GlobalPalette<T> {
        &self.global_palette
    }

    pub fn global_palette_bits_in_memory(&self) -> i32 {
        self.global_palette_bits_in_memory
    }

    pub fn get_configuration_for_bit_count(&self, entry_bits: i32) -> Configuration {
        match self.kind {
            StrategyKind::BlockStates => match entry_bits {
                0 => ZERO_BITS,
                1..=4 => FOUR_BITS_LINEAR,
                5 => FIVE_BITS_HASHMAP,
                6 => SIX_BITS_HASHMAP,
                7 => SEVEN_BITS_HASHMAP,
                8 => EIGHT_BITS_HASHMAP,
                _ => Configuration::Global {
                    bits_in_memory: self.global_palette_bits_in_memory,
                    bits_in_storage: entry_bits,
                },
            },
            StrategyKind::NoiseBiomes => match entry_bits {
                0 => ZERO_BITS,
                1 => ONE_BIT_LINEAR,
                2 => TWO_BITS_LINEAR,
                3 => THREE_BITS_LINEAR,
                _ => Configuration::Global {
                    bits_in_memory: self.global_palette_bits_in_memory,
                    bits_in_storage: entry_bits,
                },
            },
            StrategyKind::Biomes => match entry_bits {
                0 => ZERO_BITS,
                1 => ONE_BIT_LINEAR,
                2 => TWO_BITS_LINEAR,
                3 => THREE_BITS_LINEAR,
                4 => FOUR_BITS_LINEAR,
                5 => FIVE_BITS_HASHMAP,
                6 => SIX_BITS_HASHMAP,
                7 => SEVEN_BITS_HASHMAP,
                8 => EIGHT_BITS_HASHMAP,
                _ => Configuration::Global {
                    bits_in_memory: self.global_palette_bits_in_memory,
                    bits_in_storage: entry_bits,
                },
            },
        }
    }

    pub fn get_configuration_for_palette_size(&self, palette_size: i32) -> Configuration {
        let bits = Self::minimum_bits_required_for_distinct_values(palette_size);
        self.get_configuration_for_bit_count(bits)
    }

    fn minimum_bits_required_for_distinct_values(count: i32) -> i32 {
        mth::ceillog2(count)
    }
}

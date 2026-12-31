//! Port of `net/minecraft/world/level/chunk/Configuration`
//! (+ nested records `Simple`, `Global`) — C2, TESTED_PARTIAL.
//!
//! Decompiled individually 2026-12-30. Simple(factory, bits):
//! alwaysRepack=false, bitsInMemory=bitsInStorage=bits, createPalette
//! delegates to factory.create(bits, entries). Global(bitsInMemory,
//! bitsInStorage): alwaysRepack=true, createPalette returns
//! strategy.globalPalette(). Record equality is value equality here
//! (factory identity -> factory kind).

use super::hash_map_palette::HashMapPalette;
use super::linear_palette::LinearPalette;
use super::palette::PaletteImpl;
use super::single_value_palette::SingleValuePalette;
use super::strategy::Strategy;
use std::fmt::Debug;
use std::hash::Hash;

/// `Palette.Factory` implementations used by Strategy.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PaletteFactoryKind {
    SingleValue,
    Linear,
    HashMap,
}

impl PaletteFactoryKind {
    pub fn create<T: Clone + Eq + Hash + Debug>(
        self,
        bits: i32,
        palette_entries: &[T],
    ) -> PaletteImpl<T> {
        match self {
            PaletteFactoryKind::SingleValue => SingleValuePalette::create(bits, palette_entries),
            PaletteFactoryKind::Linear => LinearPalette::create(bits, palette_entries),
            PaletteFactoryKind::HashMap => HashMapPalette::create(bits, palette_entries),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Configuration {
    Simple {
        factory: PaletteFactoryKind,
        bits: i32,
    },
    Global {
        bits_in_memory: i32,
        bits_in_storage: i32,
    },
}

impl Configuration {
    pub fn always_repack(&self) -> bool {
        matches!(self, Configuration::Global { .. })
    }

    pub fn bits_in_memory(&self) -> i32 {
        match self {
            Configuration::Simple { bits, .. } => *bits,
            Configuration::Global { bits_in_memory, .. } => *bits_in_memory,
        }
    }

    pub fn bits_in_storage(&self) -> i32 {
        match self {
            Configuration::Simple { bits, .. } => *bits,
            Configuration::Global {
                bits_in_storage, ..
            } => *bits_in_storage,
        }
    }

    pub fn create_palette<T: Clone + Eq + Hash + Debug>(
        &self,
        strategy: &Strategy<T>,
        palette_entries: &[T],
    ) -> PaletteImpl<T> {
        match self {
            Configuration::Simple { factory, bits } => factory.create(*bits, palette_entries),
            Configuration::Global { .. } => PaletteImpl::Global(strategy.global_palette().clone()),
        }
    }
}

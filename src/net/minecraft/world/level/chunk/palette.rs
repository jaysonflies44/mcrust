//! Port of `net/minecraft/world/level/chunk/Palette` (+ nested
//! `Factory`) — C2, TESTED_PARTIAL.
//!
//! Decompiled individually 2026-12-30. OG interface: idFor, maybeHas,
//! valueFor, read, write, getSerializedSize, getSize, copy.
//! read/write/getSerializedSize (FriendlyByteBuf/VarInt, Phase 12)
//! are deferred; the rest is ported. Factory::create(bits, entries)
//! is the PaletteFactoryKind dispatch in configuration.rs.

use super::global_palette::GlobalPalette;
use super::hash_map_palette::HashMapPalette;
use super::linear_palette::LinearPalette;
use super::single_value_palette::SingleValuePalette;
use std::fmt::Debug;
use std::hash::Hash;

/// Result of Palette.idFor: an id, or a resize request for `bits`
/// (OG PaletteResize.onResize callback; see palette_resize.rs).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaletteIdResult {
    Id(i32),
    Resize(i32),
}

pub trait Palette<T> {
    fn id_for(&mut self, value: &T) -> PaletteIdResult;
    fn maybe_has(&self, predicate: &dyn Fn(&T) -> bool) -> bool;
    fn value_for(&self, index: i32) -> &T;
    fn get_size(&self) -> i32;
    fn copy(&self) -> PaletteImpl<T>;
}

/// Dispatch enum over the four OG palette implementations.
#[derive(Clone)]
pub enum PaletteImpl<T> {
    SingleValue(SingleValuePalette<T>),
    Linear(LinearPalette<T>),
    HashMap(HashMapPalette<T>),
    Global(GlobalPalette<T>),
}

impl<T: Clone + Eq + Hash + Debug> Palette<T> for PaletteImpl<T> {
    fn id_for(&mut self, value: &T) -> PaletteIdResult {
        match self {
            PaletteImpl::SingleValue(p) => p.id_for(value),
            PaletteImpl::Linear(p) => p.id_for(value),
            PaletteImpl::HashMap(p) => p.id_for(value),
            PaletteImpl::Global(p) => p.id_for(value),
        }
    }

    fn maybe_has(&self, predicate: &dyn Fn(&T) -> bool) -> bool {
        match self {
            PaletteImpl::SingleValue(p) => p.maybe_has(predicate),
            PaletteImpl::Linear(p) => p.maybe_has(predicate),
            PaletteImpl::HashMap(p) => p.maybe_has(predicate),
            PaletteImpl::Global(p) => p.maybe_has(predicate),
        }
    }

    fn value_for(&self, index: i32) -> &T {
        match self {
            PaletteImpl::SingleValue(p) => p.value_for(index),
            PaletteImpl::Linear(p) => p.value_for(index),
            PaletteImpl::HashMap(p) => p.value_for(index),
            PaletteImpl::Global(p) => p.value_for(index),
        }
    }

    fn get_size(&self) -> i32 {
        match self {
            PaletteImpl::SingleValue(p) => p.get_size(),
            PaletteImpl::Linear(p) => p.get_size(),
            PaletteImpl::HashMap(p) => p.get_size(),
            PaletteImpl::Global(p) => p.get_size(),
        }
    }

    fn copy(&self) -> PaletteImpl<T> {
        match self {
            PaletteImpl::SingleValue(p) => p.copy(),
            PaletteImpl::Linear(p) => p.copy(),
            PaletteImpl::HashMap(p) => p.copy(),
            PaletteImpl::Global(p) => p.copy(),
        }
    }
}

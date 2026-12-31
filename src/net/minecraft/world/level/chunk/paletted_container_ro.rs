//! Port of `net/minecraft/world/level/chunk/PalettedContainerRO`
//! (+ nested `PackedData`, `Unpacker`) — C2, TESTED_PARTIAL.
//!
//! Decompiled individually 2026-12-30. Interface: get, getAll,
//! write, getSerializedSize, bitsPerEntry, maybeHas, forEachInPalette,
//! count, copy, recreate x2, pack. write/getSerializedSize buffer
//! surface deferred (Phase 12); pack/unpack data logic is ported in
//! paletted_container.rs (PackedData here).

use std::fmt::Debug;
use std::hash::Hash;

/// `PalettedContainerRO.PackedData`: palette entries + optional
/// packed longs + bits per entry (-1 when undeclared in OG codec
/// path; pack() always sets it).
#[derive(Clone, Debug, PartialEq)]
pub struct PackedData<T> {
    pub palette_entries: Vec<T>,
    pub storage: Option<Vec<i64>>,
    pub bits_per_entry: i32,
}

impl<T> PackedData<T> {
    pub fn new(palette_entries: Vec<T>, storage: Option<Vec<i64>>, bits_per_entry: i32) -> Self {
        Self {
            palette_entries,
            storage,
            bits_per_entry,
        }
    }
}

pub trait PalettedContainerRO<T: Clone + Eq + Hash + Debug> {
    fn get(&self, x: i32, y: i32, z: i32) -> T;
    fn get_all(&self, consumer: &mut dyn FnMut(&T));
    fn bits_per_entry(&self) -> i32;
    fn maybe_has(&self, predicate: &dyn Fn(&T) -> bool) -> bool;
    fn for_each_in_palette(&self, consumer: &mut dyn FnMut(&T));
    fn count(&self, output: &mut dyn FnMut(&T, i32));
}

//! Port of `net/minecraft/world/level/chunk/HashMapPalette` — C2,
//! TESTED_PARTIAL. Decompiled individually 2026-12-30.
//! Backed in OG by CrudeIncrementalIntIdentityHashBiMap (identity);
//! here Vec + HashMap value-equality index (C1 decision), same
//! insertion-order ids. idFor: existing id, else add FIRST and only
//! then resize(bits+1) if the new id >= 1<<bits (side effect
//! preserved — the value is in the old palette during copyFrom).
//! valueFor absent throws MissingPaletteEntryException.
//! read/write/getSerializedSize deferred (Phase 12).

use super::missing_palette_entry_exception::MissingPaletteEntryException;
use super::palette::{Palette, PaletteIdResult, PaletteImpl};
use std::collections::HashMap;
use std::fmt::Debug;
use std::hash::Hash;

#[derive(Clone, Debug)]
pub struct HashMapPalette<T> {
    values: Vec<T>,
    index: HashMap<T, i32>,
    bits: i32,
}

impl<T: Clone + Eq + Hash> HashMapPalette<T> {
    pub fn new(bits: i32, palette_entries: &[T]) -> Self {
        let mut palette = Self {
            values: Vec::new(),
            index: HashMap::new(),
            bits,
        };
        for entry in palette_entries {
            palette.add(entry.clone());
        }
        palette
    }

    pub fn new_empty(bits: i32) -> Self {
        Self::new(bits, &[])
    }

    fn add(&mut self, value: T) -> i32 {
        let id = self.values.len() as i32;
        self.index.insert(value.clone(), id);
        self.values.push(value);
        id
    }

    pub fn create(bits: i32, palette_entries: &[T]) -> PaletteImpl<T>
    where
        T: Debug,
    {
        PaletteImpl::HashMap(Self::new(bits, palette_entries))
    }

    pub fn get_entries(&self) -> Vec<T> {
        self.values.clone()
    }
}

impl<T: Clone + Eq + Hash + Debug> Palette<T> for HashMapPalette<T> {
    fn id_for(&mut self, value: &T) -> PaletteIdResult {
        if let Some(&id) = self.index.get(value) {
            return PaletteIdResult::Id(id);
        }
        let id = self.add(value.clone());
        if id >= (1 << self.bits) {
            PaletteIdResult::Resize(self.bits + 1)
        } else {
            PaletteIdResult::Id(id)
        }
    }

    fn maybe_has(&self, predicate: &dyn Fn(&T) -> bool) -> bool {
        self.values.iter().any(predicate)
    }

    fn value_for(&self, index: i32) -> &T {
        if index < 0 || index as usize >= self.values.len() {
            panic!("{}", MissingPaletteEntryException(index));
        }
        &self.values[index as usize]
    }

    fn get_size(&self) -> i32 {
        self.values.len() as i32
    }

    fn copy(&self) -> PaletteImpl<T> {
        PaletteImpl::HashMap(self.clone())
    }
}

//! Port of `net/minecraft/world/level/chunk/LinearPalette` — C2,
//! TESTED_PARTIAL. Decompiled individually 2026-12-30.
//! Capacity 1<<bits; idFor linear-scans by identity (value equality
//! here), appends if room, else resize(bits+1) WITHOUT adding.
//! valueFor out of [0,size) throws MissingPaletteEntryException.
//! read/write/getSerializedSize deferred (Phase 12).

use super::missing_palette_entry_exception::MissingPaletteEntryException;
use super::palette::{Palette, PaletteIdResult, PaletteImpl};
use std::fmt::Debug;
use std::hash::Hash;

#[derive(Clone, Debug, PartialEq)]
pub struct LinearPalette<T> {
    values: Vec<Option<T>>,
    bits: i32,
    size: i32,
}

impl<T: Clone + PartialEq> LinearPalette<T> {
    pub fn new(bits: i32, palette_entries: &[T]) -> Self {
        let capacity = 1usize << bits;
        assert!(
            palette_entries.len() <= capacity,
            "Can't initialize LinearPalette of size {} with {} entries",
            capacity,
            palette_entries.len()
        );
        let mut values: Vec<Option<T>> = vec![None; capacity];
        for (i, entry) in palette_entries.iter().enumerate() {
            values[i] = Some(entry.clone());
        }
        Self {
            values,
            bits,
            size: palette_entries.len() as i32,
        }
    }

    pub fn create(bits: i32, palette_entries: &[T]) -> PaletteImpl<T>
    where
        T: Eq + Hash + Debug,
    {
        PaletteImpl::Linear(Self::new(bits, palette_entries))
    }
}

impl<T: Clone + Eq + Hash + Debug> Palette<T> for LinearPalette<T> {
    fn id_for(&mut self, value: &T) -> PaletteIdResult {
        for (i, entry) in self.values[..self.size as usize].iter().enumerate() {
            if entry.as_ref() == Some(value) {
                return PaletteIdResult::Id(i as i32);
            }
        }
        let index = self.size;
        if (index as usize) < self.values.len() {
            self.values[index as usize] = Some(value.clone());
            self.size += 1;
            PaletteIdResult::Id(index)
        } else {
            PaletteIdResult::Resize(self.bits + 1)
        }
    }

    fn maybe_has(&self, predicate: &dyn Fn(&T) -> bool) -> bool {
        self.values[..self.size as usize]
            .iter()
            .flatten()
            .any(predicate)
    }

    fn value_for(&self, index: i32) -> &T {
        if index >= 0 && index < self.size {
            self.values[index as usize]
                .as_ref()
                .expect("palette entry within size")
        } else {
            panic!("{}", MissingPaletteEntryException(index));
        }
    }

    fn get_size(&self) -> i32 {
        self.size
    }

    fn copy(&self) -> PaletteImpl<T> {
        PaletteImpl::Linear(self.clone())
    }
}

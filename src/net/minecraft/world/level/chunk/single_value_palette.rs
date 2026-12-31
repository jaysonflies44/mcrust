//! Port of `net/minecraft/world/level/chunk/SingleValuePalette` — C2,
//! TESTED_PARTIAL. Decompiled individually 2026-12-30.
//! idFor: different value -> resize(1); same/null -> set, return 0.
//! maybeHas/write/copy on uninitialized throw IllegalStateException
//! "Use of an uninitialized palette"; valueFor non-zero/missing
//! throws IllegalStateException "Missing Palette entry for id N."
//! (note: not MissingPaletteEntryException — OG quirk preserved).
//! Identity comparison adapted to value equality (C1 decision).
//! read/write/getSerializedSize deferred (Phase 12).

use super::palette::{Palette, PaletteIdResult, PaletteImpl};
use std::fmt::Debug;
use std::hash::Hash;

#[derive(Clone, Debug, PartialEq)]
pub struct SingleValuePalette<T> {
    value: Option<T>,
}

impl<T: Clone + PartialEq> SingleValuePalette<T> {
    pub fn new(palette_entries: &[T]) -> Self {
        let mut palette = Self { value: None };
        if !palette_entries.is_empty() {
            assert!(
                palette_entries.len() <= 1,
                "Can't initialize SingleValuePalette with {} values.",
                palette_entries.len()
            );
            palette.value = Some(palette_entries[0].clone());
        }
        palette
    }

    pub fn create(_bits: i32, palette_entries: &[T]) -> PaletteImpl<T>
    where
        T: Eq + Hash + Debug,
    {
        PaletteImpl::SingleValue(Self::new(palette_entries))
    }
}

impl<T: Clone + Eq + Hash + Debug> Palette<T> for SingleValuePalette<T> {
    fn id_for(&mut self, value: &T) -> PaletteIdResult {
        if let Some(existing) = &self.value {
            if existing != value {
                return PaletteIdResult::Resize(1);
            }
        }
        self.value = Some(value.clone());
        PaletteIdResult::Id(0)
    }

    fn maybe_has(&self, predicate: &dyn Fn(&T) -> bool) -> bool {
        match &self.value {
            None => panic!("Use of an uninitialized palette"),
            Some(value) => predicate(value),
        }
    }

    fn value_for(&self, index: i32) -> &T {
        match &self.value {
            Some(value) if index == 0 => value,
            _ => panic!("Missing Palette entry for id {index}."),
        }
    }

    fn get_size(&self) -> i32 {
        1
    }

    fn copy(&self) -> PaletteImpl<T> {
        if self.value.is_none() {
            panic!("Use of an uninitialized palette");
        }
        PaletteImpl::SingleValue(self.clone())
    }
}

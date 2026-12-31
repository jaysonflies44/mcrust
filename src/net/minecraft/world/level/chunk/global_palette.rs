//! Port of `net/minecraft/world/level/chunk/GlobalPalette` — C2,
//! TESTED_PARTIAL. Decompiled individually 2026-12-30.
//! idFor = registry.getId(value), -1 mapped to 0 (OG quirk);
//! maybeHas always true; valueFor absent throws
//! MissingPaletteEntryException; getSize = registry size;
//! read/write are no-ops, getSerializedSize 0 (deferred with the
//! rest of the buffer surface, Phase 12).

use super::missing_palette_entry_exception::MissingPaletteEntryException;
use super::palette::{Palette, PaletteIdResult, PaletteImpl};
use crate::net::minecraft::core::id_map::IdMap;
use std::fmt::Debug;
use std::hash::Hash;
use std::sync::Arc;

#[derive(Clone)]
pub struct GlobalPalette<T> {
    registry: Arc<dyn IdMap<T> + Send + Sync>,
}

impl<T> GlobalPalette<T> {
    pub fn new(registry: Arc<dyn IdMap<T> + Send + Sync>) -> Self {
        Self { registry }
    }
}

impl<T: Clone + Eq + Hash + Debug> Palette<T> for GlobalPalette<T> {
    fn id_for(&mut self, value: &T) -> PaletteIdResult {
        let id = self.registry.get_id(value);
        PaletteIdResult::Id(if id == -1 { 0 } else { id })
    }

    fn maybe_has(&self, _predicate: &dyn Fn(&T) -> bool) -> bool {
        true
    }

    fn value_for(&self, index: i32) -> &T {
        match self.registry.by_id(index) {
            Some(value) => value,
            None => panic!("{}", MissingPaletteEntryException(index)),
        }
    }

    fn get_size(&self) -> i32 {
        self.registry.size() as i32
    }

    fn copy(&self) -> PaletteImpl<T> {
        PaletteImpl::Global(self.clone())
    }
}

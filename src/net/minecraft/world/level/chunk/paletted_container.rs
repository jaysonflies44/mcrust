//! Port of `net/minecraft/world/level/chunk/PalettedContainer`
//! (+ nested `Data`, `CountConsumer`, `Initializer`) — C2,
//! TESTED_PARTIAL.
//!
//! Decompiled individually and bytecode-checked 2026-12-30
//! (tools/evidence_c2.py). MIN_PALETTE_BITS=0. Construction:
//! createOrReuseData(null, dataBits) then palette.idFor(initial).
//! onResize: newData=createOrReuseData(old, bits); copyFrom(old);
//! data=newData; return newPalette.idFor(lastAdded, noResize).
//! getAndSet/set resolve id FIRST (resize may swap data), then
//! storage op on the current data. count: palette size 1 shortcut.
//! pack/unpack/reencodeContents ported with OG error strings
//! (DataResult -> Result<_, String>).
//! Deferred: codecs, read/write/getSerializedSize (FriendlyByteBuf,
//! Phase 12), ThreadingDetector acquire/release (single-threaded
//! Rust ownership; acquire/release are no-op markers documented in
//! KNOWN_DIFFERENCES).

use super::configuration::Configuration;
use super::hash_map_palette::HashMapPalette;
use super::palette::{Palette, PaletteIdResult, PaletteImpl};
use super::palette_resize::no_resize_expected;
use super::paletted_container_ro::{PackedData, PalettedContainerRO};
use super::strategy::Strategy;
use crate::net::minecraft::util::bit_storage::{BitStorage, BitStorageImpl};
use crate::net::minecraft::util::simple_bit_storage::SimpleBitStorage;
use crate::net::minecraft::util::zero_bit_storage::ZeroBitStorage;
use std::collections::HashMap;
use std::fmt::Debug;
use std::hash::Hash;

/// `PalettedContainer.Data` record.
#[derive(Clone)]
pub struct Data<T> {
    pub configuration: Configuration,
    pub storage: BitStorageImpl,
    pub palette: PaletteImpl<T>,
}

impl<T: Clone + Eq + Hash + Debug> Data<T> {
    pub fn copy_from(&mut self, old_palette: &PaletteImpl<T>, old_storage: &BitStorageImpl) {
        if old_palette.get_size() == 1 {
            let value = old_palette.value_for(0).clone();
            let id = self.id_for_no_resize(&value);
            self.storage.fill(id);
        } else {
            let mut last_old_id = -1;
            let mut new_id = -1;
            for i in 0..old_storage.get_size() {
                let old_id = old_storage.get(i);
                if old_id != last_old_id {
                    let value = old_palette.value_for(old_id).clone();
                    new_id = self.id_for_no_resize(&value);
                    last_old_id = old_id;
                }
                self.storage.set(i, new_id);
            }
        }
    }

    fn id_for_no_resize(&mut self, value: &T) -> i32 {
        match self.palette.id_for(value) {
            PaletteIdResult::Id(id) => id,
            PaletteIdResult::Resize(bits) => no_resize_expected(bits, value),
        }
    }

    pub fn copy(&self) -> Data<T> {
        Data {
            configuration: self.configuration,
            storage: self.storage.copy(),
            palette: self.palette.copy(),
        }
    }
}

#[derive(Clone)]
pub struct PalettedContainer<T> {
    data: Data<T>,
    strategy: Strategy<T>,
}

impl<T: Clone + Eq + Hash + Debug> PalettedContainer<T> {
    pub const MIN_PALETTE_BITS: i32 = 0;

    /// ThreadingDetector checkAndLock — no-op in single-threaded
    /// Rust ownership (documented adaptation).
    pub fn acquire(&self) {}

    pub fn release(&self) {}

    fn from_parts(strategy: Strategy<T>, data: Data<T>) -> Self {
        Self { data, strategy }
    }

    pub fn new(initial_value: T, strategy: Strategy<T>) -> Self {
        Self::new_with_bits(initial_value, strategy, 0)
    }

    pub fn new_with_bits(initial_value: T, strategy: Strategy<T>, data_bits: i32) -> Self {
        let mut container = Self {
            data: Self::create_or_reuse_data(&strategy, None, data_bits),
            strategy,
        };
        container.id_for(&initial_value);
        container
    }

    fn new_empty(strategy: Strategy<T>, data_bits: i32) -> Self {
        Self {
            data: Self::create_or_reuse_data(&strategy, None, data_bits),
            strategy,
        }
    }

    pub fn from_initializer(
        strategy: Strategy<T>,
        initializer: &dyn Fn(i32, i32, i32) -> T,
    ) -> Self {
        let mut result = Self::new_empty(strategy, 0);
        let size = result.strategy.count_per_axis();
        for x in 0..size {
            for y in 0..size {
                for z in 0..size {
                    let value = initializer(x, y, z);
                    result.set_unchecked(x, y, z, value);
                }
            }
        }
        result
    }

    fn create_or_reuse_data(
        strategy: &Strategy<T>,
        old_data: Option<Data<T>>,
        target_bits: i32,
    ) -> Data<T> {
        let data_configuration = strategy.get_configuration_for_bit_count(target_bits);
        if let Some(old) = old_data {
            if data_configuration == old.configuration {
                return old;
            }
        }
        let storage = if data_configuration.bits_in_memory() == 0 {
            BitStorageImpl::Zero(ZeroBitStorage::new(strategy.entry_count()))
        } else {
            BitStorageImpl::Simple(SimpleBitStorage::new(
                data_configuration.bits_in_memory(),
                strategy.entry_count(),
            ))
        };
        let palette = data_configuration.create_palette(strategy, &[]);
        Data {
            configuration: data_configuration,
            storage,
            palette,
        }
    }

    /// PaletteResize.onResize.
    pub fn on_resize(&mut self, bits: i32, last_added_value: &T) -> i32 {
        let old_data = std::mem::replace(
            &mut self.data,
            Self::create_or_reuse_data(&self.strategy, None, 0),
        );
        let mut new_data = Self::create_or_reuse_data(&self.strategy, Some(old_data.clone()), bits);
        if new_data.configuration != old_data.configuration {
            new_data.copy_from(&old_data.palette, &old_data.storage);
        }
        self.data = new_data;
        match self.data.palette.id_for(last_added_value) {
            PaletteIdResult::Id(id) => id,
            PaletteIdResult::Resize(b) => no_resize_expected(b, last_added_value),
        }
    }

    fn id_for(&mut self, value: &T) -> i32 {
        match self.data.palette.id_for(value) {
            PaletteIdResult::Id(id) => id,
            PaletteIdResult::Resize(bits) => self.on_resize(bits, value),
        }
    }

    pub fn get_and_set(&mut self, x: i32, y: i32, z: i32, value: T) -> T {
        self.acquire();
        let result = self.get_and_set_index(self.strategy.get_index(x, y, z), value);
        self.release();
        result
    }

    pub fn get_and_set_unchecked(&mut self, x: i32, y: i32, z: i32, value: T) -> T {
        self.get_and_set_index(self.strategy.get_index(x, y, z), value)
    }

    fn get_and_set_index(&mut self, index: i32, value: T) -> T {
        let id = self.id_for(&value);
        let old_id = self.data.storage.get_and_set(index, id);
        self.data.palette.value_for(old_id).clone()
    }

    pub fn set(&mut self, x: i32, y: i32, z: i32, value: T) {
        self.acquire();
        self.set_index(self.strategy.get_index(x, y, z), value);
        self.release();
    }

    pub fn set_unchecked(&mut self, x: i32, y: i32, z: i32, value: T) {
        self.set_index(self.strategy.get_index(x, y, z), value);
    }

    fn set_index(&mut self, index: i32, value: T) {
        let id = self.id_for(&value);
        self.data.storage.set(index, id);
    }

    #[allow(clippy::too_many_arguments)] // OG signature
    pub fn fill_unchecked(
        &mut self,
        from_x: i32,
        from_y: i32,
        from_z: i32,
        to_x: i32,
        to_y: i32,
        to_z: i32,
        value: T,
    ) {
        let id = self.id_for(&value);
        for z in from_z..=to_z {
            for y in from_y..=to_y {
                for x in from_x..=to_x {
                    let index = self.strategy.get_index(x, y, z);
                    self.data.storage.set(index, id);
                }
            }
        }
    }

    pub fn get_index(&self, index: i32) -> T {
        self.data
            .palette
            .value_for(self.data.storage.get(index))
            .clone()
    }

    pub fn unpack(strategy: Strategy<T>, disc_data: &PackedData<T>) -> Result<Self, String> {
        let palette_entries = &disc_data.palette_entries;
        let entry_count = strategy.entry_count();
        let stored_configuration =
            strategy.get_configuration_for_palette_size(palette_entries.len() as i32);
        let bits_on_disc = stored_configuration.bits_in_storage();
        if disc_data.bits_per_entry != -1 && bits_on_disc != disc_data.bits_per_entry {
            return Err(format!(
                "Invalid bit count, calculated {bits_on_disc}, but container declared {}",
                disc_data.bits_per_entry
            ));
        }
        let (storage, palette);
        if stored_configuration.bits_in_memory() == 0 {
            palette = stored_configuration.create_palette(&strategy, palette_entries);
            storage = BitStorageImpl::Zero(ZeroBitStorage::new(entry_count));
        } else {
            let data = match &disc_data.storage {
                None => return Err("Missing values for non-zero storage".to_string()),
                Some(data) => data.clone(),
            };
            let built = (|| -> Result<(BitStorageImpl, PaletteImpl<T>), String> {
                if !stored_configuration.always_repack()
                    && stored_configuration.bits_in_memory() == bits_on_disc
                {
                    let palette = stored_configuration.create_palette(&strategy, palette_entries);
                    let storage = SimpleBitStorage::new_with_data(
                        stored_configuration.bits_in_memory(),
                        entry_count,
                        Some(data),
                    )
                    .map_err(|e| format!("Failed to read PalettedContainer: {e}"))?;
                    Ok((BitStorageImpl::Simple(storage), palette))
                } else {
                    let mut old_palette =
                        PaletteImpl::HashMap(HashMapPalette::new(bits_on_disc, palette_entries));
                    let old_storage = BitStorageImpl::Simple(
                        SimpleBitStorage::new_with_data(bits_on_disc, entry_count, Some(data))
                            .map_err(|e| format!("Failed to read PalettedContainer: {e}"))?,
                    );
                    let mut new_palette =
                        stored_configuration.create_palette(&strategy, palette_entries);
                    let new_contents =
                        Self::reencode_contents(&old_storage, &mut old_palette, &mut new_palette);
                    let storage = SimpleBitStorage::new_with_values(
                        stored_configuration.bits_in_memory(),
                        entry_count,
                        &new_contents,
                    );
                    Ok((BitStorageImpl::Simple(storage), new_palette))
                }
            })();
            let (s, p) = built?;
            storage = s;
            palette = p;
        }
        Ok(Self::from_parts(
            strategy,
            Data {
                configuration: stored_configuration,
                storage,
                palette,
            },
        ))
    }

    pub fn pack(&self, strategy: &Strategy<T>) -> PackedData<T> {
        self.acquire();
        let current_storage = &self.data.storage;
        let current_palette = &self.data.palette;
        let mut new_palette =
            PaletteImpl::HashMap(HashMapPalette::new_empty(current_storage.get_bits()));
        let entry_count = strategy.entry_count();
        let mut current_palette_mut = current_palette.clone();
        let new_contents =
            Self::reencode_contents(current_storage, &mut current_palette_mut, &mut new_palette);
        let entries = match &new_palette {
            PaletteImpl::HashMap(p) => p.get_entries(),
            _ => unreachable!("pack palette is HashMapPalette"),
        };
        let stored_configuration =
            strategy.get_configuration_for_palette_size(new_palette.get_size());
        let bits_on_disc = stored_configuration.bits_in_storage();
        let values = if bits_on_disc != 0 {
            let storage =
                SimpleBitStorage::new_with_values(bits_on_disc, entry_count, &new_contents);
            Some(storage.get_raw().to_vec())
        } else {
            None
        };
        self.release();
        PackedData::new(entries, values, bits_on_disc)
    }

    fn reencode_contents(
        storage: &BitStorageImpl,
        old_palette: &mut PaletteImpl<T>,
        new_palette: &mut PaletteImpl<T>,
    ) -> Vec<i32> {
        let mut buffer = vec![0i32; storage.get_size() as usize];
        storage.unpack(&mut buffer);
        let mut last_read_id = -1;
        let mut last_written_id = -1;
        for slot in buffer.iter_mut() {
            let id = *slot;
            if id != last_read_id {
                last_read_id = id;
                let value = old_palette.value_for(id).clone();
                last_written_id = match new_palette.id_for(&value) {
                    PaletteIdResult::Id(new_id) => new_id,
                    PaletteIdResult::Resize(bits) => no_resize_expected(bits, &value),
                };
            }
            *slot = last_written_id;
        }
        buffer
    }

    pub fn copy(&self) -> Self {
        Self {
            data: self.data.copy(),
            strategy: self.strategy.clone(),
        }
    }

    pub fn recreate(&self) -> Self {
        Self::new(
            self.data.palette.value_for(0).clone(),
            self.strategy.clone(),
        )
    }

    pub fn recreate_with(&self, initial_value: T, data_bits: i32) -> Self {
        Self::new_with_bits(initial_value, self.strategy.clone(), data_bits)
    }

    pub fn strategy(&self) -> &Strategy<T> {
        &self.strategy
    }

    pub fn data(&self) -> &Data<T> {
        &self.data
    }
}

impl<T: Clone + Eq + Hash + Debug> PalettedContainerRO<T> for PalettedContainer<T> {
    fn get(&self, x: i32, y: i32, z: i32) -> T {
        self.get_index(self.strategy.get_index(x, y, z))
    }

    fn get_all(&self, consumer: &mut dyn FnMut(&T)) {
        let palette = &self.data.palette;
        let mut seen: Vec<i32> = Vec::new();
        self.data.storage.get_all(&mut |id| {
            if !seen.contains(&id) {
                seen.push(id);
            }
        });
        for id in seen {
            consumer(palette.value_for(id));
        }
    }

    fn bits_per_entry(&self) -> i32 {
        self.data.storage.get_bits()
    }

    fn maybe_has(&self, predicate: &dyn Fn(&T) -> bool) -> bool {
        self.data.palette.maybe_has(predicate)
    }

    fn for_each_in_palette(&self, consumer: &mut dyn FnMut(&T)) {
        if matches!(self.data.palette, PaletteImpl::Global(_)) {
            self.count(&mut |entry, _count| consumer(entry));
        } else {
            for i in 0..self.data.palette.get_size() {
                consumer(self.data.palette.value_for(i));
            }
        }
    }

    fn count(&self, output: &mut dyn FnMut(&T, i32)) {
        if self.data.palette.get_size() == 1 {
            output(self.data.palette.value_for(0), self.data.storage.get_size());
        } else {
            let mut counts: HashMap<i32, i32> = HashMap::new();
            let mut order: Vec<i32> = Vec::new();
            self.data.storage.get_all(&mut |state| {
                if !counts.contains_key(&state) {
                    order.push(state);
                }
                *counts.entry(state).or_insert(0) += 1;
            });
            for id in order {
                output(self.data.palette.value_for(id), counts[&id]);
            }
        }
    }
}

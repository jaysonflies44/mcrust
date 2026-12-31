//! Port of `net/minecraft/world/level/lighting/SpatialLongSet` —
//! C4, TESTED_PARTIAL. Decompiled + bytecode-checked 2026-12-30.
//! Insertion-ordered long set grouped by 4x4x4 outer cell:
//! add/rem report previous presence, removeFirstLong returns the
//! lowest inner bit of the first outer entry (removing the entry
//! when its mask empties), size() throws
//! UnsupportedOperationException, isEmpty from entry count.
//! No in-JAR caller found in the audit ledger (only InternalMap);
//! ported for package completeness.

use super::spatial_long_set__internal_map::{get_full_key, get_inner_key, get_outer_key};

#[derive(Clone, Debug, Default)]
pub struct SpatialLongSet {
    entries: Vec<(i64, i64)>,
}

impl SpatialLongSet {
    pub fn new(_expected: i32, _f: f32) -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    pub fn add(&mut self, k: i64) -> bool {
        let outer_key = get_outer_key(k);
        let bit_mask = 1i64 << get_inner_key(k);
        for (key, mask) in self.entries.iter_mut() {
            if *key == outer_key {
                let old = *mask & bit_mask != 0;
                *mask |= bit_mask;
                return old;
            }
        }
        self.entries.push((outer_key, bit_mask));
        false
    }

    pub fn rem(&mut self, k: i64) -> bool {
        let outer_key = get_outer_key(k);
        let bit_mask = 1i64 << get_inner_key(k);
        for i in 0..self.entries.len() {
            if self.entries[i].0 == outer_key {
                if self.entries[i].1 & bit_mask == 0 {
                    return false;
                }
                self.entries[i].1 &= !bit_mask;
                if self.entries[i].1 == 0 {
                    self.entries.remove(i);
                }
                return true;
            }
        }
        false
    }

    pub fn remove_first_long(&mut self) -> i64 {
        if self.entries.is_empty() {
            panic!("NoSuchElementException");
        }
        let (outer_key, mask) = self.entries[0];
        let inner_key = mask.trailing_zeros() as i32;
        let new_mask = mask & !(1i64 << inner_key);
        if new_mask == 0 {
            self.entries.remove(0);
        } else {
            self.entries[0].1 = new_mask;
        }
        get_full_key(outer_key, inner_key)
    }

    pub fn size(&self) -> i32 {
        panic!("UnsupportedOperationException")
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

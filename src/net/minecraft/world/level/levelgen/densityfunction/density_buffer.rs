//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/DensityBuffer`
//! — C3b, TESTED_PARTIAL. Decompiled individually (Vineflower 1.12.0)
//! + bytecode-checked 2026-12-30.
//!
//! OG is a float[] plus a logical size (slice shares the array).
//! The port owns a Vec<f32> sized to the logical size; `slice`
//! returns a shorter buffer sharing the prefix values (copy —
//! aliasing is not observable through the sampler API because OG
//! only slices pooled buffers it owns exclusively).
//!
//! Perf (stream D): OG `DensityBufferPool` realised as a
//! thread-local pool — `create_unpooled` acquires a resident
//! buffer of the exact size (zero-filled, same observable
//! contents as a fresh allocation) and `Drop` returns it.
//! Volume evaluation previously mmap/page-faulted a fresh
//! ~393KB buffer per combinator node per chunk; values are
//! identical, only allocation is reused. Pool is capped so a
//! long session does not retain unbounded memory.

use std::cell::RefCell;

thread_local! {
    static BUFFER_POOL: RefCell<Vec<Vec<f32>>> = const { RefCell::new(Vec::new()) };
}

/// Max retained buffers per thread (each up to chunk-volume
/// size); excess drops free normally.
const POOL_CAP: usize = 48;
/// Only pool buffers large enough for allocation to matter.
const POOL_MIN_SIZE: usize = 1024;

#[derive(Debug, Clone, PartialEq)]
pub struct DensityBuffer {
    values: Vec<f32>,
}

impl Drop for DensityBuffer {
    fn drop(&mut self) {
        if self.values.len() < POOL_MIN_SIZE {
            return;
        }
        let values = std::mem::take(&mut self.values);
        // try_with: TLS may already be destroyed at thread exit.
        let _ = BUFFER_POOL.try_with(|pool| {
            let mut pool = pool.borrow_mut();
            if pool.len() < POOL_CAP {
                pool.push(values);
            }
        });
    }
}

impl DensityBuffer {
    pub fn create_unpooled(size: usize) -> DensityBuffer {
        if size >= POOL_MIN_SIZE {
            let pooled = BUFFER_POOL.try_with(|pool| {
                let mut pool = pool.borrow_mut();
                pool.iter()
                    .rposition(|values| values.len() == size)
                    .map(|index| pool.swap_remove(index))
            });
            if let Ok(Some(mut values)) = pooled {
                values.fill(0.0);
                return DensityBuffer { values };
            }
        }
        DensityBuffer {
            values: vec![0.0; size],
        }
    }

    pub fn slice(&self, size: usize) -> DensityBuffer {
        if size > self.values.len() {
            panic!("{size} larger than maximum {}", self.values.len());
        }
        DensityBuffer {
            values: self.values[..size].to_vec(),
        }
    }

    pub fn set(&mut self, index: usize, value: f32) {
        self.values[index] = value;
    }

    pub fn set_range(&mut self, index: usize, size: usize, value: f32) {
        self.values[index..index + size].fill(value);
    }

    pub fn add_to(&mut self, index: usize, value: f32) {
        self.values[index] += value;
    }

    pub fn get(&self, index: usize) -> f32 {
        self.values[index]
    }

    pub fn fill(&mut self, value: f32) {
        self.values.fill(value);
    }

    pub fn copy_from(&mut self, other: &DensityBuffer) {
        if self.size() != other.size() {
            panic!(
                "Cannot copy from buffer with size={}, expected{}",
                other.size(),
                self.size()
            );
        }
        self.values.copy_from_slice(&other.values);
    }

    pub fn copy_from_range(
        &mut self,
        other: &DensityBuffer,
        from_index: usize,
        to_index: usize,
        length: usize,
    ) {
        if from_index + length > other.size() {
            panic!(
                "Cannot copy {length} values from {from_index} in buffer with size={}",
                other.size()
            );
        }
        if to_index + length > self.size() {
            panic!(
                "Cannot copy {length} values to {to_index} in buffer with size={}",
                self.size()
            );
        }
        self.values[to_index..to_index + length]
            .copy_from_slice(&other.values[from_index..from_index + length]);
    }

    pub fn capacity(&self) -> usize {
        self.values.len()
    }

    pub fn size(&self) -> usize {
        self.values.len()
    }

    pub fn as_array_unsafe(&self) -> &[f32] {
        &self.values
    }

    pub fn as_array_unsafe_mut(&mut self) -> &mut [f32] {
        &mut self.values
    }
}

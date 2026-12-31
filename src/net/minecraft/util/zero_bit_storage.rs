//! Port of `net/minecraft/util/ZeroBitStorage` — C2, TESTED_PARTIAL.
//! Decompiled individually 2026-12-30. RAW = empty long[0]; every
//! read is 0; writes validate index in [0, size-1] and value == 0;
//! copy() returns this (value copy here, same observable state).

use super::bit_storage::{validate_inclusive_between, BitStorage, BitStorageImpl};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ZeroBitStorage {
    size: i32,
}

impl ZeroBitStorage {
    pub const RAW: [i64; 0] = [];

    pub fn new(size: i32) -> Self {
        Self { size }
    }
}

impl BitStorage for ZeroBitStorage {
    fn get_and_set(&mut self, index: i32, value: i32) -> i32 {
        validate_inclusive_between(0, (self.size - 1) as i64, index as i64);
        validate_inclusive_between(0, 0, value as i64);
        0
    }

    fn set(&mut self, index: i32, value: i32) {
        validate_inclusive_between(0, (self.size - 1) as i64, index as i64);
        validate_inclusive_between(0, 0, value as i64);
    }

    fn fill(&mut self, value: i32) {
        validate_inclusive_between(0, 0, value as i64);
    }

    fn get(&self, index: i32) -> i32 {
        validate_inclusive_between(0, (self.size - 1) as i64, index as i64);
        0
    }

    fn get_raw(&self) -> &[i64] {
        &Self::RAW
    }

    fn get_raw_mut(&mut self) -> &mut [i64] {
        &mut []
    }

    fn get_size(&self) -> i32 {
        self.size
    }

    fn get_bits(&self) -> i32 {
        0
    }

    fn get_all(&self, output: &mut dyn FnMut(i32)) {
        for _ in 0..self.size {
            output(0);
        }
    }

    fn unpack(&self, output: &mut [i32]) {
        output[..self.size as usize].fill(0);
    }

    fn copy(&self) -> BitStorageImpl {
        BitStorageImpl::Zero(*self)
    }
}

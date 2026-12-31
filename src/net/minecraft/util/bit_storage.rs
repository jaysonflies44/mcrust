//! Port of `net/minecraft/util/BitStorage` — C2, TESTED_PARTIAL.
//!
//! Decompiled individually 2026-12-30. Interface with 10 methods;
//! Rust uses a trait plus a dispatch enum (Zero/Simple), the two
//! implementations present in 26.4.1.

use super::simple_bit_storage::SimpleBitStorage;
use super::zero_bit_storage::ZeroBitStorage;

pub trait BitStorage {
    fn get_and_set(&mut self, index: i32, value: i32) -> i32;
    fn set(&mut self, index: i32, value: i32);
    fn fill(&mut self, value: i32);
    fn get(&self, index: i32) -> i32;
    fn get_raw(&self) -> &[i64];
    fn get_raw_mut(&mut self) -> &mut [i64];
    fn get_size(&self) -> i32;
    fn get_bits(&self) -> i32;
    fn get_all(&self, output: &mut dyn FnMut(i32));
    fn unpack(&self, output: &mut [i32]);
    fn copy(&self) -> BitStorageImpl;
}

/// Dispatch enum over the two OG implementations.
#[derive(Clone, Debug, PartialEq)]
pub enum BitStorageImpl {
    Zero(ZeroBitStorage),
    Simple(SimpleBitStorage),
}

macro_rules! dispatch {
    ($self:ident, $method:ident $(, $arg:expr)*) => {
        match $self {
            BitStorageImpl::Zero(s) => s.$method($($arg),*),
            BitStorageImpl::Simple(s) => s.$method($($arg),*),
        }
    };
}

impl BitStorage for BitStorageImpl {
    fn get_and_set(&mut self, index: i32, value: i32) -> i32 {
        dispatch!(self, get_and_set, index, value)
    }
    fn set(&mut self, index: i32, value: i32) {
        dispatch!(self, set, index, value)
    }
    fn fill(&mut self, value: i32) {
        dispatch!(self, fill, value)
    }
    fn get(&self, index: i32) -> i32 {
        dispatch!(self, get, index)
    }
    fn get_raw(&self) -> &[i64] {
        dispatch!(self, get_raw)
    }
    fn get_raw_mut(&mut self) -> &mut [i64] {
        dispatch!(self, get_raw_mut)
    }
    fn get_size(&self) -> i32 {
        dispatch!(self, get_size)
    }
    fn get_bits(&self) -> i32 {
        dispatch!(self, get_bits)
    }
    fn get_all(&self, output: &mut dyn FnMut(i32)) {
        dispatch!(self, get_all, output)
    }
    fn unpack(&self, output: &mut [i32]) {
        dispatch!(self, unpack, output)
    }
    fn copy(&self) -> BitStorageImpl {
        dispatch!(self, copy)
    }
}

/// commons-lang `Validate.inclusiveBetween(start, end, value)`:
/// throws IllegalArgumentException when outside. Message format is
/// commons-lang's; the check itself is the OG-traced behaviour.
pub(crate) fn validate_inclusive_between(start: i64, end: i64, value: i64) {
    if value < start || value > end {
        panic!("The value {value} is not in the specified inclusive range of {start} to {end}");
    }
}

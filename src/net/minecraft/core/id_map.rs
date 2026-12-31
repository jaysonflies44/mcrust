//! Port of `net/minecraft/core/IdMap` — C1, extended C2,
//! TESTED_PARTIAL.
//!
//! Decompiled individually and bytecode-checked 2026-12-30. The Java
//! interface is `IdMap<T> extends Iterable<T>` with getId/byId/size and
//! default byIdOrThrow/getIdOrThrow. In Rust the value type is the
//! registry entry value; identity-based getId(thing) is adapted to
//! value-equality lookup (C1 decision), so this trait exposes the
//! id<->value directions C1/C2 can honour exactly. `get_id` returns
//! DEFAULT (-1) when absent, as in OG implementations.

pub const DEFAULT: i32 = -1;

pub trait IdMap<T> {
    fn by_id(&self, id: i32) -> Option<&T>;
    fn size(&self) -> usize;

    /// `getId(thing)`; DEFAULT when absent.
    fn get_id(&self, _value: &T) -> i32 {
        DEFAULT
    }

    fn by_id_or_throw(&self, id: i32) -> &T {
        match self.by_id(id) {
            Some(v) => v,
            None => panic!("No value with id {id}"),
        }
    }

    fn get_id_or_throw(&self, value: &T) -> i32 {
        let id = self.get_id(value);
        if id == DEFAULT {
            panic!("Can't find id for value");
        }
        id
    }
}

/// Vec-backed IdMap (C2): the global-map shape PalettedContainer's
/// Strategy needs. For block states this holds the starter states
/// until BLOCK_STATE_REGISTRY exists (DECISIONS.md C2).
#[derive(Clone, Debug, PartialEq)]
pub struct VecIdMap<T> {
    values: Vec<T>,
}

impl<T> VecIdMap<T> {
    pub fn new(values: Vec<T>) -> Self {
        Self { values }
    }

    pub fn values(&self) -> &[T] {
        &self.values
    }
}

impl<T: PartialEq> IdMap<T> for VecIdMap<T> {
    fn by_id(&self, id: i32) -> Option<&T> {
        if id < 0 {
            None
        } else {
            self.values.get(id as usize)
        }
    }

    fn size(&self) -> usize {
        self.values.len()
    }

    fn get_id(&self, value: &T) -> i32 {
        self.values
            .iter()
            .position(|v| v == value)
            .map(|i| i as i32)
            .unwrap_or(DEFAULT)
    }
}

//! Port of `net/minecraft/core/MappedRegistry` — C1, TESTED_PARTIAL.
//!
//! Decompiled individually and bytecode-checked 2026-12-30. Ported
//! semantics, traced from the original:
//!   * numeric ids are assigned in registration order (`newId =
//!     byId.size()`), starting at 0;
//!   * registering a duplicate identifier panics with the original
//!     message "Adding duplicate key '<key>' to registry";
//!   * registering after freeze panics "Registry is already frozen
//!     (trying to add key <key>)";
//!   * freeze() is idempotent, and panics on unbound values
//!     ("Unbound values in registry <key>: [...]");
//!   * byId out of range returns None; getId of an unknown value is -1
//!     (IdMap.DEFAULT); size() counts registered keys.
//!
//! C1 adaptation (DECISIONS.md): entries may be *reserved* — a name/id
//! slot with no value yet — so starter entries keep their exact OG
//! numeric ids while non-starter definitions are deferred. The original
//! has no such state (stand-alone holders are unbound and freeze()
//! rejects them), so a registry containing reserved entries cannot be
//! frozen here either; freeze() panics listing them, mirroring the
//! original unbound-values failure. Deferred: tags (frozenTags/allTags,
//! bindTags, prepareTagReload), componentLookup, registrationInfos /
//! Lifecycle, intrusive holders, getRandom, HolderGetter/registration
//! lookup, entrySet/keySet views (iterators provided instead).

use super::holder::Reference;
use super::id_map::{IdMap, DEFAULT};
use crate::net::minecraft::resources::identifier::Identifier;
use crate::net::minecraft::resources::resource_key::ResourceKey;
use std::collections::HashMap;
use std::fmt;

struct Entry<T> {
    key: ResourceKey,
    value: Option<T>,
}

pub struct MappedRegistry<T> {
    key: ResourceKey,
    by_id: Vec<Entry<T>>,
    by_location: HashMap<Identifier, usize>,
    frozen: bool,
}

impl<T> MappedRegistry<T> {
    pub fn new(key: ResourceKey) -> Self {
        Self {
            key,
            by_id: Vec::new(),
            by_location: HashMap::new(),
            frozen: false,
        }
    }

    pub fn key(&self) -> &ResourceKey {
        &self.key
    }

    pub fn is_frozen(&self) -> bool {
        self.frozen
    }

    fn validate_write(&self, key: &ResourceKey) {
        if self.frozen {
            panic!("Registry is already frozen (trying to add key {key})");
        }
    }

    /// `register(key, value, registrationInfo)` — returns the holder
    /// reference; the numeric id is the next registration-order index.
    pub fn register(&mut self, key: ResourceKey, value: T) -> Reference {
        self.register_entry(key, Some(value))
    }

    /// C1 reserved entry: occupies the next numeric id with no value
    /// (definition deferred). See module docs for the deviation note.
    pub fn register_reserved(&mut self, key: ResourceKey) -> Reference {
        self.register_entry(key, None)
    }

    fn register_entry(&mut self, key: ResourceKey, value: Option<T>) -> Reference {
        self.validate_write(&key);
        if self.by_location.contains_key(key.identifier()) {
            panic!("Adding duplicate key '{key}' to registry");
        }
        let new_id = self.by_id.len();
        self.by_location.insert(key.identifier().clone(), new_id);
        self.by_id.push(Entry {
            key: key.clone(),
            value,
        });
        Reference::new(key, new_id as i32)
    }

    /// `getId(thing)` adapted to key lookup (identity map in Java):
    /// -1 (IdMap.DEFAULT) when absent.
    pub fn get_id(&self, key: &ResourceKey) -> i32 {
        match self.by_location.get(key.identifier()) {
            Some(&id) if self.by_id[id].key == *key => id as i32,
            _ => DEFAULT,
        }
    }

    pub fn get_id_by_identifier(&self, id: &Identifier) -> i32 {
        self.by_location
            .get(id)
            .map(|&i| i as i32)
            .unwrap_or(DEFAULT)
    }

    /// `byId(id)`: None out of range or for a reserved entry.
    pub fn by_id_value(&self, id: i32) -> Option<&T> {
        if id < 0 {
            return None;
        }
        self.by_id.get(id as usize).and_then(|e| e.value.as_ref())
    }

    pub fn by_id_value_mut(&mut self, id: i32) -> Option<&mut T> {
        if id < 0 {
            return None;
        }
        self.by_id
            .get_mut(id as usize)
            .and_then(|e| e.value.as_mut())
    }

    /// `getValue(Identifier)` / `getValue(ResourceKey)`.
    pub fn get_value(&self, id: &Identifier) -> Option<&T> {
        self.by_location
            .get(id)
            .and_then(|&i| self.by_id[i].value.as_ref())
    }

    pub fn get_value_by_key(&self, key: &ResourceKey) -> Option<&T> {
        let id = self.get_id(key);
        if id == DEFAULT {
            None
        } else {
            self.by_id_value(id)
        }
    }

    /// `get(Identifier)` / `get(ResourceKey)` / `get(int)`: holder
    /// reference if the name/id is registered (reserved included).
    pub fn get_holder(&self, id: &Identifier) -> Option<Reference> {
        self.by_location
            .get(id)
            .map(|&i| Reference::new(self.by_id[i].key.clone(), i as i32))
    }

    pub fn get_holder_by_id(&self, id: i32) -> Option<Reference> {
        if id < 0 {
            return None;
        }
        self.by_id
            .get(id as usize)
            .map(|e| Reference::new(e.key.clone(), id))
    }

    pub fn get_any(&self) -> Option<Reference> {
        self.get_holder_by_id(0)
    }

    /// `getKey(thing)` adapted: identifier for a numeric id.
    pub fn get_key_by_id(&self, id: i32) -> Option<&Identifier> {
        if id < 0 {
            return None;
        }
        self.by_id.get(id as usize).map(|e| e.key.identifier())
    }

    pub fn get_resource_key_by_id(&self, id: i32) -> Option<&ResourceKey> {
        if id < 0 {
            return None;
        }
        self.by_id.get(id as usize).map(|e| &e.key)
    }

    pub fn contains_key(&self, id: &Identifier) -> bool {
        self.by_location.contains_key(id)
    }

    pub fn is_reserved(&self, id: i32) -> bool {
        id >= 0
            && self
                .by_id
                .get(id as usize)
                .map(|e| e.value.is_none())
                .unwrap_or(false)
    }

    /// `size()`: number of registered keys (reserved included, as they
    /// occupy ids; in Java size() is byKey.size()).
    pub fn size(&self) -> usize {
        self.by_id.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_id.is_empty()
    }

    /// Registered identifiers in numeric-id order.
    pub fn key_set_in_id_order(&self) -> Vec<&Identifier> {
        self.by_id.iter().map(|e| e.key.identifier()).collect()
    }

    /// Values that have definitions, in numeric-id order.
    pub fn values_in_id_order(&self) -> impl Iterator<Item = (i32, &T)> {
        self.by_id
            .iter()
            .enumerate()
            .filter_map(|(i, e)| e.value.as_ref().map(|v| (i as i32, v)))
    }

    /// `freeze()`: idempotent; panics listing unbound (reserved)
    /// entries, mirroring the original unbound-values failure.
    pub fn freeze(&mut self) {
        if self.frozen {
            return;
        }
        self.frozen = true;
        let mut unbound: Vec<String> = self
            .by_id
            .iter()
            .filter(|e| e.value.is_none())
            .map(|e| e.key.identifier().to_string())
            .collect();
        if !unbound.is_empty() {
            unbound.sort();
            panic!(
                "Unbound values in registry {}: [{}]",
                self.key,
                unbound.join(", ")
            );
        }
    }
}

impl<T> IdMap<T> for MappedRegistry<T> {
    fn by_id(&self, id: i32) -> Option<&T> {
        self.by_id_value(id)
    }

    fn size(&self) -> usize {
        MappedRegistry::size(self)
    }
}

impl<T> fmt::Display for MappedRegistry<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Registry[{}]", self.key)
    }
}

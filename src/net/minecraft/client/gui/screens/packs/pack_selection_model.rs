//! Port of `...packs.PackSelectionModel` (G2 subset) —
//! TESTED_PARTIAL. Available/selected pack lists with
//! search filtering; only the built-in vanilla pack
//! exists (resourcePack.vanilla.name "Default", source
//! pack.source.builtin), selected. No invented packs;
//! external pack discovery deferred.

pub struct PackEntry {
    pub id: &'static str,
    pub title_key: &'static str,
    pub description_key: &'static str,
    pub source_key: &'static str,
}

pub const BUILTIN_PACK: PackEntry = PackEntry {
    id: "vanilla",
    title_key: "resourcePack.vanilla.name",
    description_key: "resourcePack.vanilla.description",
    source_key: "pack.source.builtin",
};

pub fn available() -> Vec<&'static PackEntry> {
    Vec::new()
}

pub fn selected() -> Vec<&'static PackEntry> {
    vec![&BUILTIN_PACK]
}

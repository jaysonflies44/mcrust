//! Port of `net/minecraft/world/level/chunk/MissingPaletteEntryException`
//! — C2, TESTED_PARTIAL. Decompiled via call sites 2026-12-30:
//! thrown by palette valueFor(index) for absent entries.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MissingPaletteEntryException(pub i32);

impl std::fmt::Display for MissingPaletteEntryException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Missing Palette entry for id {}.", self.0)
    }
}

impl std::error::Error for MissingPaletteEntryException {}

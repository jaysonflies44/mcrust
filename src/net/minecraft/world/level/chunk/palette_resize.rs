//! Port of `net/minecraft/world/level/chunk/PaletteResize` — C2,
//! TESTED_PARTIAL. Decompiled individually 2026-12-30.
//!
//! OG: `int onResize(int bits, T lastAddedValue)` plus static
//! noResizeExpected() throwing IllegalArgumentException
//! `Unexpected palette resize, bits = <bits>, added value = <v>`.
//!
//! Rust adaptation (DECISIONS.md C2): palette
//! idFor returns PaletteIdResult::Resize(bits) instead of calling
//! back into the container (borrow rules); the container performs
//! the same onResize sequence. Entry-order side effects of each
//! palette are preserved (HashMapPalette adds before signalling).

use std::fmt::Debug;

pub fn no_resize_expected<T: Debug>(bits: i32, last_added_value: &T) -> ! {
    panic!("Unexpected palette resize, bits = {bits}, added value = {last_added_value:?}")
}

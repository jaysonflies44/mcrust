//! Port of `...options.FontOptionsScreen` (G2) —
//! TESTED_PARTIAL. Both options present-but-disabled:
//! only the ascii font provider exists.

use crate::net::minecraft::client::gui::components::options_list::{small_rows, Entry};

pub const TITLE_KEY: &str = "options.font.title";

pub fn entries() -> Vec<Entry> {
    small_rows(&["forceUnicodeFont", "japaneseGlyphVariants"])
}

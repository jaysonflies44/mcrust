//! Port of `...options.LanguageSelectScreen` (G2) —
//! TESTED_PARTIAL. Header 36 (title + search EditBox
//! 200x15 hint gui.language.search), list entry height
//! 18; footer height 53 (warning
//! options.languageAccuracyWarning, Font/Done 150 spacing 8). Only en_us is extracted
//! (JAR contains no other lang files; other languages
//! come from pack metadata not yet extracted), so the
//! list contains exactly English (US), selected. No
//! invented languages. Search filters by name/region
//! lowercase contains (OG). Font opens FontOptionsScreen.

pub const TITLE_KEY: &str = "options.language.title";
pub const HEADER_HEIGHT: i32 = 36;
pub const FOOTER_HEIGHT: i32 = 53;
pub const ENTRY_HEIGHT: i32 = 18;
pub const SEARCH_WIDTH: i32 = 200;
pub const SEARCH_HEIGHT: i32 = 15;

/// (code, name, region) — LanguageManager default.
pub const LANGUAGES: &[(&str, &str, &str)] = &[("en_us", "English", "United States")];

pub fn filtered(search: &str) -> Vec<usize> {
    let needle = search.to_lowercase();
    LANGUAGES
        .iter()
        .enumerate()
        .filter(|(_, (_, name, region))| {
            needle.is_empty()
                || name.to_lowercase().contains(&needle)
                || region.to_lowercase().contains(&needle)
        })
        .map(|(i, _)| i)
        .collect()
}

pub fn row_width(width: i32) -> i32 {
    // OG: super.getRowWidth() + 50, super = min(310, w-20)
    // approximated by the selection-list row width rule.
    (width - 20).min(310) + 50
}

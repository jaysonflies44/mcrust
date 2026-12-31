//! Port of `...options.ChatOptionsScreen` (G2) —
//! TESTED_PARTIAL. OG option order, addSmall. Stored;
//! chat system absent. Narrator present-but-disabled
//! (OptionsSubScreen active=isActive, false here).

use crate::net::minecraft::client::gui::components::options_list::{small_rows, Entry};

pub const TITLE_KEY: &str = "options.chat.title";

pub fn entries() -> Vec<Entry> {
    small_rows(&[
        "chatVisibility",
        "chatColors",
        "chatLinks",
        "chatLinksPrompt",
        "chatOpacity",
        "textBackgroundOpacity",
        "chatScale",
        "chatLineSpacing",
        "chatDelay",
        "chatWidth",
        "chatHeightFocused",
        "chatHeightUnfocused",
        "narrator",
        "autoSuggestions",
        "hideMatchedNames",
        "reducedDebugInfo",
        "onlyShowSecureChat",
        "saveChatDrafts",
    ])
}

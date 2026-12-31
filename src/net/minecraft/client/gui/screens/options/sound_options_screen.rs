//! Port of `...options.SoundOptionsScreen` (G2) —
//! TESTED_PARTIAL. Master volume big, other SoundSource
//! volumes small, sound device big (present-but-disabled:
//! platform player has no device selection),
//! subtitles/directionalAudio, musicFrequency/musicToast
//! small. Volumes wired live to the G12 sound engine
//! (category * master, refreshCategoryVolume).

use crate::net::minecraft::client::gui::components::options_list::{Entry, WidgetSpec};

pub const TITLE_KEY: &str = "options.sounds.title";

pub fn entries() -> Vec<Entry> {
    let mut out = vec![Entry::Big(WidgetSpec::Sound(0))];
    let mut i = 1;
    while i < 11 {
        let second = if i + 1 < 11 {
            Some(WidgetSpec::Sound(i + 1))
        } else {
            None
        };
        out.push(Entry::Small(WidgetSpec::Sound(i), second));
        i += 2;
    }
    out.push(Entry::Big(WidgetSpec::Option("soundDevice")));
    out.push(Entry::Small(
        WidgetSpec::Option("showSubtitles"),
        Some(WidgetSpec::Option("directionalAudio")),
    ));
    out.push(Entry::Small(
        WidgetSpec::Option("musicFrequency"),
        Some(WidgetSpec::Option("musicToast")),
    ));
    out
}

//! Port of `net/minecraft/sounds/Musics` — G12 subset,
//! TESTED_PARTIAL. MENU/CREATIVE/GAME exact; CREDITS/END/
//! END_BOSS/UNDER_WATER have no starter source (no end,
//! no credits screen music, overworld dimension type has
//! no underwater entry) and are deferred, stated.

use super::music::Music;
use super::sound_events;

const ONE_SECOND: i32 = 20;
const THIRTY_SECONDS: i32 = 600;
const TEN_MINUTES: i32 = 12000;
const TWENTY_MINUTES: i32 = 24000;

/// Musics.MENU = Music(MUSIC_MENU, 20, 600, true).
pub const MENU: Music = Music::new(sound_events::MUSIC_MENU, ONE_SECOND, THIRTY_SECONDS, true);
/// Musics.CREATIVE = Music(MUSIC_CREATIVE, 12000, 24000, false).
pub const CREATIVE: Music = Music::new(
    sound_events::MUSIC_CREATIVE,
    TEN_MINUTES,
    TWENTY_MINUTES,
    false,
);
/// Musics.createGameMusic(sound) = Music(sound, 12000, 24000, false).
pub const fn create_game_music(sound: &'static str) -> Music {
    Music::new(sound, TEN_MINUTES, TWENTY_MINUTES, false)
}
/// Musics.GAME = createGameMusic(MUSIC_GAME).
pub const GAME: Music = create_game_music(sound_events::MUSIC_GAME);

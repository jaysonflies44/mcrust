//! Port of `net/minecraft/client/sounds/MusicManager`
//! — G12 subset, TESTED_PARTIAL. Tick state machine with
//! exact OG delays: STARTING_DELAY 100, situational music
//! replace (nextSongDelay = nextInt(0, minDelay/2)),
//! finished-track delay from MusicFrequency
//! (DEFAULT 20 min cap, FREQUENT 10, CONSTANT 100 ticks),
//! nextSongDelay clamped to maxDelay, start when the
//! countdown reaches 0 (never on the loading screen —
//! the caller passes that gate), fadePlaying gain curve
//! for volume changes (music volume attribute is 1.0 in
//! the overworld/menu, so the fade is inert in starter
//! scope but transcribed). Toast is deferred (no toast
//! system); play/stop side effects are returned as
//! actions for the platform engine.

use crate::net::minecraft::sounds::music::Music;

pub const STARTING_DELAY: i32 = 100;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MusicFrequency {
    Default,
    Frequent,
    Constant,
}

impl MusicFrequency {
    /// maxFrequency = minutes * 1200 ticks.
    pub fn max_frequency(self) -> i32 {
        match self {
            MusicFrequency::Default => 20 * 1200,
            MusicFrequency::Frequent => 10 * 1200,
            MusicFrequency::Constant => 0,
        }
    }

    pub fn from_option_name(name: &str) -> Self {
        match name {
            "FREQUENT" => MusicFrequency::Frequent,
            "CONSTANT" => MusicFrequency::Constant,
            _ => MusicFrequency::Default,
        }
    }

    /// MusicFrequency.getNextSongDelay(music, random):
    /// null music -> maxFrequency; CONSTANT -> 100; else
    /// Mth.nextInt(random, min(minDelay, cap),
    /// min(maxDelay, cap)) inclusive.
    pub fn get_next_song_delay(
        self,
        music: Option<Music>,
        next_int_inclusive: &mut dyn FnMut(i32, i32) -> i32,
    ) -> i32 {
        let Some(music) = music else {
            return self.max_frequency();
        };
        if self == MusicFrequency::Constant {
            return 100;
        }
        let min_frequency = music.min_delay.min(self.max_frequency());
        let max_frequency = music.max_delay.min(self.max_frequency());
        next_int_inclusive(min_frequency, max_frequency)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MusicAction {
    None,
    /// startPlaying(music): engine plays forMusic instance.
    Start(Music),
    /// stop(currentMusic) (replace or fade-out finished).
    Stop,
    /// Replace stopped the old track and the rolled delay
    /// was 0, so OG starts the new track in the same tick;
    /// both side effects must reach the platform player.
    StopAndStart(Music),
}

#[derive(Clone, Debug)]
pub struct MusicManager {
    pub current_music: Option<Music>,
    pub game_music_frequency: MusicFrequency,
    pub current_gain: f32,
    pub next_song_delay: i32,
}

impl MusicManager {
    pub fn new(frequency: MusicFrequency) -> Self {
        Self {
            current_music: None,
            game_music_frequency: frequency,
            current_gain: 1.0,
            next_song_delay: STARTING_DELAY,
        }
    }

    fn can_replace(music: Music, current: Music) -> bool {
        music.replace_current_music && music.sound != current.sound
    }

    /// MusicManager.tick. `music` = getSituationalMusic,
    /// `music_volume` = getMusicVolume (1.0 starter),
    /// `current_active` = soundManager.isActive(current),
    /// `loading_screen` = gui screen is LevelLoadingScreen.
    /// Returns the engine action; a Stop from replace is
    /// followed by the normal countdown in the same tick
    /// exactly as OG (the caller stops, then a later Start
    /// may fire when the delay elapses).
    pub fn tick(
        &mut self,
        music: Option<Music>,
        music_volume: f32,
        current_active: bool,
        loading_screen: bool,
        next_int_inclusive: &mut dyn FnMut(i32, i32) -> i32,
    ) -> MusicAction {
        if self.current_music.is_some()
            && self.current_gain != music_volume
            && !self.fade_playing(music_volume, music, next_int_inclusive)
        {
            return MusicAction::Stop;
        }
        let Some(music) = music else {
            self.next_song_delay = self.next_song_delay.max(100);
            return MusicAction::None;
        };
        let mut action = MusicAction::None;
        if let Some(current) = self.current_music {
            if Self::can_replace(music, current) {
                action = MusicAction::Stop;
                self.next_song_delay = next_int_inclusive(0, music.min_delay / 2);
                // OG keeps currentMusic set until isActive
                // reports false next tick; the engine stop
                // makes it inactive, modelled here by
                // clearing so the countdown can proceed.
                self.current_music = None;
            } else if !current_active {
                self.current_music = None;
                let delay = self
                    .game_music_frequency
                    .get_next_song_delay(Some(music), next_int_inclusive);
                self.next_song_delay = self.next_song_delay.min(delay);
            }
        }
        self.next_song_delay = self.next_song_delay.min(music.max_delay);
        if self.current_music.is_none() && !loading_screen {
            self.next_song_delay -= 1;
            if self.next_song_delay <= 0 {
                self.current_music = Some(music);
                self.next_song_delay = i32::MAX;
                return if action == MusicAction::Stop {
                    MusicAction::StopAndStart(music)
                } else {
                    MusicAction::Start(music)
                };
            }
        }
        action
    }

    /// fadePlaying(volume): returns false when the fade
    /// reached silence and stopPlaying ran (OG
    /// stopPlaying sets nextSongDelay to the frequency
    /// delay for the situational music + 100, not the
    /// starting delay).
    fn fade_playing(
        &mut self,
        volume: f32,
        situational: Option<Music>,
        next_int_inclusive: &mut dyn FnMut(i32, i32) -> i32,
    ) -> bool {
        if self.current_music.is_none() {
            return false;
        }
        if self.current_gain == volume {
            return true;
        }
        if self.current_gain < volume {
            self.current_gain += self.current_gain.clamp(5.0e-4, 0.005);
            if self.current_gain > volume {
                self.current_gain = volume;
            }
        } else {
            self.current_gain = 0.03 * volume + 0.97 * self.current_gain;
            if (self.current_gain - volume).abs() < 1.0e-4 || self.current_gain < volume {
                self.current_gain = volume;
            }
        }
        self.current_gain = self.current_gain.clamp(0.0, 1.0);
        if self.current_gain <= 1.0e-4 {
            self.current_music = None;
            self.next_song_delay = self
                .game_music_frequency
                .get_next_song_delay(situational, next_int_inclusive)
                + 100;
            return false;
        }
        true
    }

    /// stopPlaying(): stop current, delay =
    /// frequency delay for situational music + 100.
    pub fn stop_playing(
        &mut self,
        situational: Option<Music>,
        next_int_inclusive: &mut dyn FnMut(i32, i32) -> i32,
    ) -> MusicAction {
        let had = self.current_music.take().is_some();
        self.next_song_delay = self
            .game_music_frequency
            .get_next_song_delay(situational, next_int_inclusive)
            + 100;
        if had {
            MusicAction::Stop
        } else {
            MusicAction::None
        }
    }

    pub fn set_minutes_between_songs(
        &mut self,
        frequency: MusicFrequency,
        situational: Option<Music>,
        next_int_inclusive: &mut dyn FnMut(i32, i32) -> i32,
    ) {
        self.game_music_frequency = frequency;
        self.next_song_delay = frequency.get_next_song_delay(situational, next_int_inclusive);
    }
}

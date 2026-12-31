//! Port of `net/minecraft/sounds/Music` — G12,
//! TESTED_PARTIAL. Record (sound, minDelay, maxDelay,
//! replaceCurrentMusic); delays are in ticks.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Music {
    pub sound: &'static str,
    pub min_delay: i32,
    pub max_delay: i32,
    pub replace_current_music: bool,
}

impl Music {
    pub const fn new(
        sound: &'static str,
        min_delay: i32,
        max_delay: i32,
        replace_current_music: bool,
    ) -> Self {
        Self {
            sound,
            min_delay,
            max_delay,
            replace_current_music,
        }
    }
}

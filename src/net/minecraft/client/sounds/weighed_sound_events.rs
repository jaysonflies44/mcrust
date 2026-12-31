//! Port of `net/minecraft/client/sounds/WeighedSoundEvents`
//! — G12, TESTED_PARTIAL. Weighted selection exactly as
//! OG: index = random.nextInt(totalWeight); walk the list
//! subtracting weights until index < 0. type=event entries
//! resolve through the registry with volume/pitch
//! multiplied and stream OR-ed (SoundManager weighted
//! wrapper), handled by the platform registry. The
//! wrapper's getWeight() is the *inner event's total
//! weight* (SoundManager.Preparations.handleRegistration),
//! not the entry's own weight field: music.creative's
//! type=event entry therefore weighs as much as all of
//! music.game (37 in index 36), for a 43 total with its
//! six creative tracks. `event_weight` supplies that
//! registry lookup; a missing inner event weighs 0,
//! exactly like OG.

use crate::net::minecraft::client::resources::sounds::sound::{Sound, SoundType};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WeighedSoundEvents {
    pub list: Vec<Sound>,
    pub subtitle: Option<String>,
}

impl WeighedSoundEvents {
    /// Weight of one entry: file entries weigh their own
    /// weight field; type=event entries weigh the inner
    /// event's total (OG wrapper getWeight).
    fn entry_weight(sound: &Sound, event_weight: &dyn Fn(&str) -> i32) -> i32 {
        match sound.kind {
            SoundType::File => sound.weight,
            SoundType::SoundEvent => event_weight(&sound.location),
        }
    }

    pub fn get_weight_with(&self, event_weight: &dyn Fn(&str) -> i32) -> i32 {
        self.list
            .iter()
            .map(|s| Self::entry_weight(s, event_weight))
            .sum()
    }

    /// File-only total (no registry available): type=event
    /// entries weigh 0, as OG weighs a missing inner event.
    pub fn get_weight(&self) -> i32 {
        self.get_weight_with(&|_| 0)
    }

    /// getSound(random): None when empty or weight 0.
    /// `next_int` is RandomSource.nextInt(bound);
    /// `event_weight` resolves type=event inner totals.
    pub fn get_sound_with(
        &self,
        next_int: &mut dyn FnMut(i32) -> i32,
        event_weight: &dyn Fn(&str) -> i32,
    ) -> Option<Sound> {
        let weight = self.get_weight_with(event_weight);
        if self.list.is_empty() || weight == 0 {
            return None;
        }
        let mut index = next_int(weight);
        for sound in &self.list {
            index -= Self::entry_weight(sound, event_weight);
            if index < 0 {
                return Some(sound.clone());
            }
        }
        None
    }

    /// getSound for file-only lists (no registry).
    pub fn get_sound(&self, next_int: &mut dyn FnMut(i32) -> i32) -> Option<Sound> {
        self.get_sound_with(next_int, &|_| 0)
    }
}

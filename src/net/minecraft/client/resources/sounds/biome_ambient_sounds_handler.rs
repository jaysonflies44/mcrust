//! Port of
//! `net/minecraft/client/resources/sounds/BiomeAmbientSoundsHandler`
//! — G12 mood subset, TESTED_PARTIAL. The overworld
//! ambient attribute has only the cave mood (loop and
//! additions exist solely on nether biomes, unreachable
//! in starter scope, deferred stated). Moodiness math
//! exact: sample a random block in the
//! (2*extent+1)^3 box around the eye; sky brightness > 0
//! decays moodiness by sky/15 * 0.001, else moodiness -=
//! (blockBrightness - 1) / tickDelay; at >= 1.0 play the
//! mood sound positioned along the sample direction at
//! distance + offset, reset to 0; else clamp at 0.

use crate::net::minecraft::world::attribute::ambient_mood_settings::AmbientMoodSettings;

#[derive(Clone, Debug, Default)]
pub struct BiomeAmbientSoundsHandler {
    pub moodiness: f32,
}

pub struct MoodPlay {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl BiomeAmbientSoundsHandler {
    pub fn new() -> Self {
        Self { moodiness: 0.0 }
    }

    pub fn get_moodiness(&self) -> f32 {
        self.moodiness
    }

    /// One mood tick. `sample` is the random block pos
    /// (containing(player + nextInt(span) - extent) per
    /// axis, eye Y), brightnesses are level.getBrightness
    /// at that pos. Returns the mood sound position when
    /// moodiness reaches 1.0.
    pub fn tick_mood(
        &mut self,
        mood: AmbientMoodSettings,
        player_pos: (f64, f64, f64),
        eye_y: f64,
        sample: (i32, i32, i32),
        sky_brightness: i32,
        block_brightness: i32,
    ) -> Option<MoodPlay> {
        if sky_brightness > 0 {
            self.moodiness -= sky_brightness as f32 / 15.0 * 0.001;
        } else {
            self.moodiness -= (block_brightness - 1) as f32 / mood.tick_delay as f32;
        }
        if self.moodiness >= 1.0 {
            let (px, _py, pz) = player_pos;
            let sx = sample.0 as f64 + 0.5;
            let sy = sample.1 as f64 + 0.5;
            let sz = sample.2 as f64 + 0.5;
            let dx = sx - px;
            let dy = sy - eye_y;
            let dz = sz - pz;
            let distance = (dx * dx + dy * dy + dz * dz).sqrt();
            let source_distance = distance + mood.sound_position_offset;
            let play = if distance > 0.0 {
                MoodPlay {
                    x: px + dx / distance * source_distance,
                    y: eye_y + dy / distance * source_distance,
                    z: pz + dz / distance * source_distance,
                }
            } else {
                // OG divides by blockDistance (0 -> NaN pos,
                // inaudible); keep the player pos instead of
                // propagating NaN into the platform player.
                MoodPlay {
                    x: px,
                    y: eye_y,
                    z: pz,
                }
            };
            self.moodiness = 0.0;
            Some(play)
        } else {
            self.moodiness = self.moodiness.max(0.0);
            None
        }
    }
}

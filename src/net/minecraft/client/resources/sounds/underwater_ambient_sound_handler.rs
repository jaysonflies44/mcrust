//! Port of
//! `net/minecraft/client/resources/sounds/UnderwaterAmbientSoundHandler`
//! — G12, TESTED_PARTIAL. Per tick while underwater:
//! rand < 0.0001 ultra-rare additions, < 0.001 rare,
//! < 0.01 additions (MINIMUM_TICK_DELAY 0). The looping
//! underwater instance itself is created by LocalPlayer
//! (ambientSoundHandlers) and fades via
//! UnderLiquidAmbientSoundInstance.

use crate::net::minecraft::sounds::sound_events;

pub const CHANCE_PER_TICK: f32 = 0.01;
pub const RARE_CHANCE_PER_TICK: f32 = 0.001;
pub const ULTRA_RARE_CHANCE_PER_TICK: f32 = 1.0e-4;

#[derive(Clone, Debug, Default)]
pub struct UnderwaterAmbientSoundHandler {
    pub tick_delay: i32,
}

impl UnderwaterAmbientSoundHandler {
    pub fn new() -> Self {
        Self { tick_delay: 0 }
    }

    /// tick(): returns the additions event to play, if any.
    /// `rand` is level random nextFloat, consumed only
    /// when the delay elapsed and the player is underwater
    /// (caller supplies it lazily via the closure).
    pub fn tick(
        &mut self,
        is_under_water: bool,
        rand: &mut dyn FnMut() -> f32,
    ) -> Option<&'static str> {
        self.tick_delay -= 1;
        if self.tick_delay <= 0 && is_under_water {
            let r = rand();
            if r < ULTRA_RARE_CHANCE_PER_TICK {
                self.tick_delay = 0;
                return Some(sound_events::AMBIENT_UNDERWATER_LOOP_ADDITIONS_ULTRA_RARE);
            } else if r < RARE_CHANCE_PER_TICK {
                self.tick_delay = 0;
                return Some(sound_events::AMBIENT_UNDERWATER_LOOP_ADDITIONS_RARE);
            } else if r < CHANCE_PER_TICK {
                self.tick_delay = 0;
                return Some(sound_events::AMBIENT_UNDERWATER_LOOP_ADDITIONS);
            }
        }
        None
    }
}

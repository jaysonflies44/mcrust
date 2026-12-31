//! Port of
//! `net/minecraft/client/resources/sounds/UnderLiquidAmbientSoundInstance`
//! — G12, TESTED_PARTIAL. Looping relative AMBIENT
//! instance, FADE_DURATION 40: fade +1/tick submerged,
//! -2/tick out, capped 40, volume = clamp(fade/40);
//! stops when fade < 0.

#[derive(Clone, Debug)]
pub struct UnderLiquidAmbientSoundInstance {
    pub fade: i32,
    pub volume: f32,
    pub stopped: bool,
}

pub const FADE_DURATION: i32 = 40;

impl Default for UnderLiquidAmbientSoundInstance {
    fn default() -> Self {
        Self::new()
    }
}

impl UnderLiquidAmbientSoundInstance {
    pub fn new() -> Self {
        Self {
            fade: 0,
            volume: 1.0,
            stopped: false,
        }
    }

    pub fn tick(&mut self, is_under_liquid: bool) {
        if self.fade >= 0 {
            if is_under_liquid {
                self.fade += 1;
            } else {
                self.fade -= 2;
            }
            self.fade = self.fade.min(FADE_DURATION);
            self.volume = (self.fade as f32 / FADE_DURATION as f32).clamp(0.0, 1.0);
        } else {
            self.stopped = true;
        }
    }
}

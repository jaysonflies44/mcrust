//! Port of `net/minecraft/world/entity/player/Abilities` — C7,
//! TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30 (tools/evidence_c7.py). Packed codec deferred
//! (save format, C9); pack/apply field copy ported.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Abilities {
    pub invulnerable: bool,
    pub flying: bool,
    pub mayfly: bool,
    pub instabuild: bool,
    pub may_build: bool,
    flying_speed: f32,
    walking_speed: f32,
}

impl Default for Abilities {
    fn default() -> Self {
        Self::new()
    }
}

impl Abilities {
    pub fn new() -> Self {
        Self {
            invulnerable: false,
            flying: false,
            mayfly: false,
            instabuild: false,
            may_build: true,
            flying_speed: 0.05,
            walking_speed: 0.1,
        }
    }
    pub fn get_flying_speed(&self) -> f32 {
        self.flying_speed
    }
    pub fn set_flying_speed(&mut self, value: f32) {
        self.flying_speed = value;
    }
    pub fn get_walking_speed(&self) -> f32 {
        self.walking_speed
    }
    pub fn set_walking_speed(&mut self, value: f32) {
        self.walking_speed = value;
    }
}

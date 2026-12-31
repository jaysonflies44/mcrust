//! Port of `net/minecraft/world/entity/player/Abilities$Packed`
//! — C7, TESTED_PARTIAL (evidence_c7.py). Record fields only;
//! CODEC deferred to C9 save/load.

use super::abilities::Abilities;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Packed {
    pub invulnerable: bool,
    pub flying: bool,
    pub may_fly: bool,
    pub instabuild: bool,
    pub may_build: bool,
    pub flying_speed: f32,
    pub walking_speed: f32,
}

impl Abilities {
    pub fn pack(&self) -> Packed {
        Packed {
            invulnerable: self.invulnerable,
            flying: self.flying,
            may_fly: self.mayfly,
            instabuild: self.instabuild,
            may_build: self.may_build,
            flying_speed: self.get_flying_speed(),
            walking_speed: self.get_walking_speed(),
        }
    }
    pub fn apply(&mut self, packed: Packed) {
        self.invulnerable = packed.invulnerable;
        self.flying = packed.flying;
        self.mayfly = packed.may_fly;
        self.instabuild = packed.instabuild;
        self.may_build = packed.may_build;
        self.set_flying_speed(packed.flying_speed);
        self.set_walking_speed(packed.walking_speed);
    }
}

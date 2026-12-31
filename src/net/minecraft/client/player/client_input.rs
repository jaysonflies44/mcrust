//! Partial port of `net/minecraft/client/player/ClientInput`
//! — C6, TESTED_PARTIAL. Decompiled individually 2026-12-30
//! (37-line class read whole): keyPresses, moveVector,
//! getMoveVector, hasForwardImpulse (>1e-5F), makeJump.

use crate::net::minecraft::world::entity::player::input::Input;
use crate::net::minecraft::world::phys::vec2::Vec2;

#[derive(Clone, Copy, Debug, Default)]
pub struct ClientInput {
    pub key_presses: Input,
    pub move_vector: Vec2,
}

impl ClientInput {
    pub fn new() -> Self {
        Self {
            key_presses: Input::EMPTY,
            move_vector: Vec2::ZERO,
        }
    }
    pub fn get_move_vector(&self) -> Vec2 {
        self.move_vector
    }
    pub fn has_forward_impulse(&self) -> bool {
        self.move_vector.y > 1.0e-5
    }
    pub fn make_jump(&mut self) {
        self.key_presses.jump = true;
    }
}

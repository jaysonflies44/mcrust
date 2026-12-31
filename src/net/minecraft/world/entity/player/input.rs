//! Partial port of `net/minecraft/world/entity/player/Input`
//! — C6, TESTED_PARTIAL. Decompiled individually 2026-12-30:
//! record(forward, backward, left, right, jump, shift, sprint),
//! EMPTY, flag bits 1/2/4/8/16/32/64. Stream codec deferred;
//! scale() is the LocalPlayer.modifyInput helper shape (Vec2
//! scaling lives in local_player.rs).

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Input {
    pub forward: bool,
    pub backward: bool,
    pub left: bool,
    pub right: bool,
    pub jump: bool,
    pub shift: bool,
    pub sprint: bool,
}

impl Input {
    pub const EMPTY: Input = Input {
        forward: false,
        backward: false,
        left: false,
        right: false,
        jump: false,
        shift: false,
        sprint: false,
    };
    pub const FLAG_FORWARD: u8 = 1;
    pub const FLAG_BACKWARD: u8 = 2;
    pub const FLAG_LEFT: u8 = 4;
    pub const FLAG_RIGHT: u8 = 8;
    pub const FLAG_JUMP: u8 = 16;
    pub const FLAG_SHIFT: u8 = 32;
    pub const FLAG_SPRINT: u8 = 64;

    pub fn to_flags(self) -> u8 {
        (self.forward as u8 * Self::FLAG_FORWARD)
            | (self.backward as u8 * Self::FLAG_BACKWARD)
            | (self.left as u8 * Self::FLAG_LEFT)
            | (self.right as u8 * Self::FLAG_RIGHT)
            | (self.jump as u8 * Self::FLAG_JUMP)
            | (self.shift as u8 * Self::FLAG_SHIFT)
            | (self.sprint as u8 * Self::FLAG_SPRINT)
    }
}

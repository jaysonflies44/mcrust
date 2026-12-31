//! Partial port of `net/minecraft/client/player/KeyboardInput`
//! — C6, TESTED_PARTIAL. Decompiled individually 2026-12-30
//! (read whole): calculateImpulse + tick() building Input from
//! key states and moveVector = Vec2(left, forward).normalized().
//! OG default bindings (Options, GLFW codes): keyUp 26 (W),
//! keyLeft 4 (A), keyDown 22 (S), keyRight 7 (D), keyJump 44
//! (Space), keyShift 225 (Left Shift), keySprint 224 (Left
//! Control). Host has no window yet; Android touch produces
//! the same Input/moveVector semantics (platform::touch).

use super::client_input::ClientInput;
use crate::net::minecraft::world::entity::player::input::Input;
use crate::net::minecraft::world::phys::vec2::Vec2;

/// Raw key states for the seven movement bindings.
#[derive(Clone, Copy, Debug, Default)]
pub struct MovementKeys {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    pub jump: bool,
    pub shift: bool,
    pub sprint: bool,
}

fn calculate_impulse(positive: bool, negative: bool) -> f32 {
    if positive == negative {
        0.0
    } else if positive {
        1.0
    } else {
        -1.0
    }
}

/// OG KeyboardInput.tick, with Options key states passed in.
pub fn tick(input: &mut ClientInput, keys: MovementKeys) {
    input.key_presses = Input {
        forward: keys.up,
        backward: keys.down,
        left: keys.left,
        right: keys.right,
        jump: keys.jump,
        shift: keys.shift,
        sprint: keys.sprint,
    };
    let forward_impulse = calculate_impulse(keys.up, keys.down);
    let left_impulse = calculate_impulse(keys.left, keys.right);
    input.move_vector = Vec2::new(left_impulse, forward_impulse).normalized();
}

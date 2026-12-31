//! Port of
//! `net/minecraft/world/item/component/SwingAnimation`
//! — G11, TESTED_PARTIAL (tests/g11_bobbing.rs).
//! Decompiled individually 2026-12-31. Record
//! (type, duration); DEFAULT = WHACK, 6 ticks. Codec
//! deferred (no data components in starter scope).

use super::super::swing_animation_type::SwingAnimationType;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SwingAnimation {
    pub animation_type: SwingAnimationType,
    pub duration: i32,
}

impl SwingAnimation {
    pub const DEFAULT: SwingAnimation = SwingAnimation {
        animation_type: SwingAnimationType::Whack,
        duration: 6,
    };

    pub fn new(animation_type: SwingAnimationType, duration: i32) -> Self {
        Self {
            animation_type,
            duration,
        }
    }
}

impl Default for SwingAnimation {
    fn default() -> Self {
        Self::DEFAULT
    }
}

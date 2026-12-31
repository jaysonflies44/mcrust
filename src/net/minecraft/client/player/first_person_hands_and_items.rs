//! Partial port of
//! `net/minecraft/client/player/FirstPersonHandsAndItems`
//! — G7, TESTED_PARTIAL (tests/g7_model_hand.rs).
//!
//! Decompiled individually 2026-12-31. Equip-height state
//! machine transcribed: old heights snapshot, instant
//! replace when the visible stack matches the expected
//! stack ignoring components (starter stacks have no
//! components, so item+count equality; the swap-animation
//! opt-out has no starter item, stated), hands-busy lowers
//! both heights 0.4/tick, otherwise main target is 0 while
//! the visible stack differs from the next stack else
//! itemSwapScale^3, offhand target 0/1, heights move at
//! most 0.4/tick, visible stack swaps below height 0.1.
//! Map/crossbow hand-selection is deferred (starter items
//! render both hands, the OG result for them).

use crate::net::minecraft::world::item::item_stack::ItemStack;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FirstPersonHandsAndItems {
    pub main_hand_item: ItemStack,
    pub off_hand_item: ItemStack,
    pub main_hand_height: f32,
    pub old_main_hand_height: f32,
    pub off_hand_height: f32,
    pub old_off_hand_height: f32,
}

impl Default for FirstPersonHandsAndItems {
    fn default() -> Self {
        Self::new()
    }
}

impl FirstPersonHandsAndItems {
    pub fn new() -> Self {
        Self {
            main_hand_item: ItemStack::EMPTY,
            off_hand_item: ItemStack::EMPTY,
            main_hand_height: 0.0,
            old_main_hand_height: 0.0,
            off_hand_height: 0.0,
            old_off_hand_height: 0.0,
        }
    }

    /// OG tick. `item_swap_scale` is
    /// player.getItemSwapScale(1.0) (delay 5 at attack
    /// speed 4). Stack identity is by value here; OG
    /// compares references for the target-height test, so
    /// a count change from placing a block reads as a
    /// different stack in OG only when the stack object
    /// is replaced — starter adaptation, stated.
    pub fn tick(
        &mut self,
        next_main_hand: ItemStack,
        next_off_hand: ItemStack,
        hands_busy: bool,
        item_swap_scale: f32,
    ) {
        self.old_main_hand_height = self.main_hand_height;
        self.old_off_hand_height = self.off_hand_height;
        if ItemStack::matches(&self.main_hand_item, &next_main_hand) {
            self.main_hand_item = next_main_hand;
        }
        if ItemStack::matches(&self.off_hand_item, &next_off_hand) {
            self.off_hand_item = next_off_hand;
        }
        if hands_busy {
            self.main_hand_height = (self.main_hand_height - 0.4).clamp(0.0, 1.0);
            self.off_hand_height = (self.off_hand_height - 0.4).clamp(0.0, 1.0);
        } else {
            let main_target = if self.main_hand_item != next_main_hand {
                0.0
            } else {
                item_swap_scale * item_swap_scale * item_swap_scale
            };
            let off_target = if self.off_hand_item != next_off_hand {
                0.0
            } else {
                1.0
            };
            self.main_hand_height += (main_target - self.main_hand_height).clamp(-0.4, 0.4);
            self.off_hand_height += (off_target - self.off_hand_height).clamp(-0.4, 0.4);
        }
        if self.main_hand_height < 0.1 {
            self.main_hand_item = next_main_hand;
        }
        if self.off_hand_height < 0.1 {
            self.off_hand_item = next_off_hand;
        }
    }

    /// OG itemUsed(hand): that hand's height resets to 0
    /// (equip dip after a successful use that consumed /
    /// creative infinite materials).
    pub fn item_used(&mut self, off_hand: bool) {
        if off_hand {
            self.off_hand_height = 0.0;
        } else {
            self.main_hand_height = 0.0;
        }
    }

    /// swapScale * (1 - lerp(partial, old, current)).
    /// Starter swap scale is 1 (no item model properties
    /// override in the starter set; stated).
    pub fn main_inverse_arm_height(&self, partial: f32) -> f32 {
        1.0 - lerp(partial, self.old_main_hand_height, self.main_hand_height)
    }
    pub fn off_inverse_arm_height(&self, partial: f32) -> f32 {
        1.0 - lerp(partial, self.old_off_hand_height, self.off_hand_height)
    }
}

fn lerp(partial: f32, old: f32, current: f32) -> f32 {
    old + (current - old) * partial
}

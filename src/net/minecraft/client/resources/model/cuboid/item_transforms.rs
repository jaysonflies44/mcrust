//! Partial port of
//! `net/minecraft/client/resources/model/cuboid/ItemTransforms`
//! — G7, TESTED_PARTIAL (tests/g7_model_hand.rs).
//!
//! Decompiled individually 2026-12-31: nine display
//! contexts; a missing left-hand transform falls back to
//! the right-hand one in the deserializer (the model-set
//! parser applies that rule when building this struct).

use super::item_transform::ItemTransform;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ItemTransforms {
    pub third_person_left_hand: ItemTransform,
    pub third_person_right_hand: ItemTransform,
    pub first_person_left_hand: ItemTransform,
    pub first_person_right_hand: ItemTransform,
    pub head: ItemTransform,
    pub gui: ItemTransform,
    pub ground: ItemTransform,
    pub fixed: ItemTransform,
    pub fixed_from_bottom: ItemTransform,
}

impl Default for ItemTransforms {
    fn default() -> Self {
        Self::NO_TRANSFORMS
    }
}

impl ItemTransforms {
    pub const NO_TRANSFORMS: Self = Self {
        third_person_left_hand: ItemTransform::NO_TRANSFORM,
        third_person_right_hand: ItemTransform::NO_TRANSFORM,
        first_person_left_hand: ItemTransform::NO_TRANSFORM,
        first_person_right_hand: ItemTransform::NO_TRANSFORM,
        head: ItemTransform::NO_TRANSFORM,
        gui: ItemTransform::NO_TRANSFORM,
        ground: ItemTransform::NO_TRANSFORM,
        fixed: ItemTransform::NO_TRANSFORM,
        fixed_from_bottom: ItemTransform::NO_TRANSFORM,
    };

    /// OG getTransform by serialized display-context name
    /// (`thirdperson_righthand`, `firstperson_lefthand`,
    /// `gui`, `ground`, `fixed`, `on_shelf`, `head`).
    pub fn get_transform(&self, context: &str) -> ItemTransform {
        match context {
            "thirdperson_lefthand" => self.third_person_left_hand,
            "thirdperson_righthand" => self.third_person_right_hand,
            "firstperson_lefthand" => self.first_person_left_hand,
            "firstperson_righthand" => self.first_person_right_hand,
            "head" => self.head,
            "gui" => self.gui,
            "ground" => self.ground,
            "fixed" => self.fixed,
            "on_shelf" => self.fixed_from_bottom,
            _ => ItemTransform::NO_TRANSFORM,
        }
    }
}

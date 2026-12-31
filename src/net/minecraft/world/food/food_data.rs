//! Port of `net/minecraft/world/food/FoodData` — G3,
//! TESTED_PARTIAL. Decompiled individually + bytecode/JAR
//! checked 2026-12-31 (tools/evidence_g3.py).
//!
//! OG defaults: foodLevel 20, saturationLevel 5.0F,
//! exhaustionLevel 0, tickTimer 0. `tick` is the exact OG
//! server rule (in-process adaptation, DECISIONS.md C8):
//! exhaustion > 4.0 drains saturation first, then food
//! (never on Peaceful); natural regen has the fast
//! saturation path (food >= 20, every 10 ticks, heal
//! min(saturation,6)/6, exhaustion += spent) and the slow
//! path (food >= 18, every 80 ticks, heal 1, exhaustion
//! += 6); starvation at food <= 0 every 80 ticks hurts 1
//! only above the difficulty floor (health > 10 always,
//! Hard always, Normal health > 1, Easy/Peaceful never
//! below those floors). GameRules.NATURAL_HEALTH_REGENERATION
//! defaults true and is not yet configurable (no game-rule
//! system; stated). Eating (`eat`) is ported as state math;
//! no food items exist in the starter set yet, so no caller
//! feeds the player in G3 (deferred, not faked).

use crate::net::minecraft::world::difficulty::Difficulty;

pub const DEFAULT_FOOD_LEVEL: i32 = 20;
pub const DEFAULT_SATURATION_LEVEL: f32 = 5.0;
pub const DEFAULT_EXHAUSTION_LEVEL: f32 = 0.0;
pub const DEFAULT_TICK_TIMER: i32 = 0;
/// OG exhaustion drain threshold / step in `tick`.
pub const EXHAUSTION_DRAIN: f32 = 4.0;
/// OG `addExhaustion` cap.
pub const MAX_EXHAUSTION: f32 = 40.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FoodData {
    food_level: i32,
    saturation_level: f32,
    exhaustion_level: f32,
    tick_timer: i32,
}

impl Default for FoodData {
    fn default() -> Self {
        Self::new()
    }
}

/// What one `FoodData::tick` asks the player to do, in OG
/// order. The caller applies heal/hurt through the player
/// hurt path (damage cooldown, death) exactly as OG
/// `player.healNaturally` / `player.hurtServer(starve, 1)`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FoodTickOutcome {
    pub heal: f32,
    pub starve_damage: f32,
}

impl FoodData {
    pub fn new() -> Self {
        Self {
            food_level: DEFAULT_FOOD_LEVEL,
            saturation_level: DEFAULT_SATURATION_LEVEL,
            exhaustion_level: DEFAULT_EXHAUSTION_LEVEL,
            tick_timer: DEFAULT_TICK_TIMER,
        }
    }

    /// OG private `add(food, saturation)`: both clamped,
    /// saturation capped by the (new) food level.
    fn add(&mut self, food: i32, saturation: f32) {
        self.food_level = (food + self.food_level).clamp(0, 20);
        self.saturation_level =
            (saturation + self.saturation_level).clamp(0.0, self.food_level as f32);
    }

    /// OG `eat(int, float)`: saturation gained is
    /// FoodConstants.saturationByModifier =
    /// food * saturationModifier * 2.0F (traced G3).
    pub fn eat(&mut self, food: i32, saturation_modifier: f32) {
        self.add(
            food,
            super::food_constants::saturation_by_modifier(food, saturation_modifier),
        );
    }

    /// OG `tick(ServerPlayer)` subset: `can_heal_naturally`
    /// and `health` are the player's, `natural_regen` is
    /// GameRules.NATURAL_HEALTH_REGENERATION (default true).
    pub fn tick(
        &mut self,
        difficulty: Difficulty,
        natural_regen: bool,
        can_heal_naturally: bool,
        health: f32,
    ) -> FoodTickOutcome {
        let mut outcome = FoodTickOutcome::default();
        if self.exhaustion_level > EXHAUSTION_DRAIN {
            self.exhaustion_level -= EXHAUSTION_DRAIN;
            if self.saturation_level > 0.0 {
                self.saturation_level = (self.saturation_level - 1.0).max(0.0);
            } else if difficulty != Difficulty::Peaceful {
                self.food_level = (self.food_level - 1).max(0);
            }
        }
        if natural_regen
            && self.saturation_level > 0.0
            && can_heal_naturally
            && self.food_level >= 20
        {
            self.tick_timer += 1;
            if self.tick_timer >= 10 {
                let saturation_spent = self.saturation_level.min(6.0);
                outcome.heal = saturation_spent / 6.0;
                self.add_exhaustion(saturation_spent);
                self.tick_timer = 0;
            }
        } else if natural_regen && self.food_level >= 18 && can_heal_naturally {
            self.tick_timer += 1;
            if self.tick_timer >= 80 {
                outcome.heal = 1.0;
                self.add_exhaustion(6.0);
                self.tick_timer = 0;
            }
        } else if self.food_level <= 0 {
            self.tick_timer += 1;
            if self.tick_timer >= 80 {
                if health > 10.0
                    || difficulty == Difficulty::Hard
                    || (health > 1.0 && difficulty == Difficulty::Normal)
                {
                    outcome.starve_damage = 1.0;
                }
                self.tick_timer = 0;
            }
        } else {
            self.tick_timer = 0;
        }
        outcome
    }

    pub fn get_food_level(&self) -> i32 {
        self.food_level
    }
    /// OG `hasEnoughFood`: foodLevel > 6 (sprint gate).
    pub fn has_enough_food(&self) -> bool {
        self.food_level as f32 > 6.0
    }
    pub fn needs_food(&self) -> bool {
        self.food_level < 20
    }
    pub fn add_exhaustion(&mut self, amount: f32) {
        self.exhaustion_level = (self.exhaustion_level + amount).min(MAX_EXHAUSTION);
    }
    pub fn get_saturation_level(&self) -> f32 {
        self.saturation_level
    }
    pub fn get_exhaustion_level(&self) -> f32 {
        self.exhaustion_level
    }
    pub fn get_tick_timer(&self) -> i32 {
        self.tick_timer
    }
    pub fn set_food_level(&mut self, food: i32) {
        self.food_level = food;
    }
    pub fn set_saturation(&mut self, saturation: f32) {
        self.saturation_level = saturation;
    }
    /// Save-load restore (OG readAdditionalSaveData field
    /// defaults are applied by the caller / save layer).
    pub fn restore(
        &mut self,
        food_level: i32,
        tick_timer: i32,
        saturation_level: f32,
        exhaustion_level: f32,
    ) {
        self.food_level = food_level;
        self.tick_timer = tick_timer;
        self.saturation_level = saturation_level;
        self.exhaustion_level = exhaustion_level;
    }
}

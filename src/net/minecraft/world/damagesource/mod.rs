//! Mirror of `net.minecraft.world.damagesource` — H
//! damage. Only CombatRules is ported; DamageSource /
//! DamageType / CombatTracker remain deferred (the
//! in-process subset carries their tag outcomes on
//! LivingEntity::HurtSource, traced from the JAR
//! damage-type tag data).

pub mod combat_rules;

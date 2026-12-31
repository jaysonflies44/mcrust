//! Port of `net.minecraft.world.damagesource.CombatRules`
//! — H damage, TESTED_PARTIAL (tests/h_damage.rs).
//! Decompiled individually + bytecode-checked 2026-12-31
//! (research/decompiled/h_damage, local only).
//!
//! Subset: getDamageAfterAbsorb armor formula and
//! getDamageAfterMagicAbsorb (enchantment protection
//! points). Deferred: the weapon-item
//! EnchantmentHelper.modifyArmorEffectiveness branch of
//! getDamageAfterAbsorb (breach-style enchantments; no
//! enchantment system yet, so the armor fraction is
//! unmodified exactly as OG with no weapon item).

/// OG CombatRules.MAX_ARMOR.
pub const MAX_ARMOR: f32 = 20.0;
/// OG CombatRules.ARMOR_PROTECTION_DIVIDER.
pub const ARMOR_PROTECTION_DIVIDER: f32 = 25.0;
/// OG CombatRules.BASE_ARMOR_TOUGHNESS.
pub const BASE_ARMOR_TOUGHNESS: f32 = 2.0;
/// OG CombatRules.MIN_ARMOR_RATIO.
pub const MIN_ARMOR_RATIO: f32 = 0.2;

/// OG getDamageAfterAbsorb(victim, damage, source,
/// totalArmor, armorToughness) without the enchantment
/// weapon branch: toughness = 2 + armorToughness/4;
/// realArmor = clamp(totalArmor - damage/toughness,
/// totalArmor*0.2, 20); damage *= 1 - realArmor/25.
/// Note OG passes getArmorValue() (floored int) as
/// totalArmor and the raw ARMOR_TOUGHNESS attribute
/// value as armorToughness.
pub fn get_damage_after_absorb(damage: f32, total_armor: f32, armor_toughness: f32) -> f32 {
    let toughness = BASE_ARMOR_TOUGHNESS + armor_toughness / 4.0;
    let real_armor =
        (total_armor - damage / toughness).clamp(total_armor * MIN_ARMOR_RATIO, MAX_ARMOR);
    let armor_fraction = real_armor / ARMOR_PROTECTION_DIVIDER;
    let damage_multiplier = 1.0 - armor_fraction;
    damage * damage_multiplier
}

/// OG getDamageAfterMagicAbsorb(damage, totalMagicArmor):
/// realArmor = clamp(totalMagicArmor, 0, 20);
/// damage *= 1 - realArmor/25. Caller only applies it
/// when enchantmentArmor > 0 (LivingEntity
/// .getDamageAfterMagicAbsorb).
pub fn get_damage_after_magic_absorb(damage: f32, total_magic_armor: f32) -> f32 {
    let real_armor = total_magic_armor.clamp(0.0, MAX_ARMOR);
    damage * (1.0 - real_armor / ARMOR_PROTECTION_DIVIDER)
}

//! Partial port of
//! `net/minecraft/world/entity/ai/attributes/Attributes` — C6,
//! TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30 (tools/evidence_c6.py). Only the default values
//! C6 physics consumes are ported, as constants traced to the
//! OG RangedAttribute registrations; the attribute registry,
//! modifiers and sync are deferred (Phase 10 remainder).
//! Player overrides: Player.createAttributes sets
//! MOVEMENT_SPEED 0.1F (see player.rs).

/// Attributes.GRAVITY default 0.08 (range -1..1).
pub const GRAVITY_DEFAULT: f64 = 0.08;
/// Attributes.JUMP_STRENGTH default 0.42F (range 0..32).
pub const JUMP_STRENGTH_DEFAULT: f32 = 0.42;
/// Attributes.MOVEMENT_SPEED default 0.7 (player overrides 0.1F).
pub const MOVEMENT_SPEED_DEFAULT: f64 = 0.7;
/// Attributes.STEP_HEIGHT default 0.6 (range 0..10).
pub const STEP_HEIGHT_DEFAULT: f64 = 0.6;
/// Attributes.SNEAKING_SPEED default 0.3 (range 0..1).
pub const SNEAKING_SPEED_DEFAULT: f64 = 0.3;
/// Attributes.FRICTION_MODIFIER default 1.0.
pub const FRICTION_MODIFIER_DEFAULT: f64 = 1.0;
/// Attributes.SAFE_FALL_DISTANCE default 3.0.
pub const SAFE_FALL_DISTANCE_DEFAULT: f64 = 3.0;

/// C7 Attributes.BLOCK_INTERACTION_RANGE default 4.5 (0..64).
pub const BLOCK_INTERACTION_RANGE_DEFAULT: f64 = 4.5;
/// C7 Attributes.ENTITY_INTERACTION_RANGE default 3.0 (0..64).
pub const ENTITY_INTERACTION_RANGE_DEFAULT: f64 = 3.0;
/// C7 Attributes.BLOCK_BREAK_SPEED default 1.0.
pub const BLOCK_BREAK_SPEED_DEFAULT: f64 = 1.0;
/// C7 Attributes.MINING_EFFICIENCY default 0.0.
pub const MINING_EFFICIENCY_DEFAULT: f64 = 0.0;
/// C7 Attributes.SUBMERGED_MINING_SPEED default 0.2.
pub const SUBMERGED_MINING_SPEED_DEFAULT: f64 = 0.2;

/// G3 Attributes.MAX_HEALTH default 20.0 (range 1..1024).
pub const MAX_HEALTH_DEFAULT: f64 = 20.0;
/// G3 Attributes.ARMOR default 0.0 (range 0..30).
pub const ARMOR_DEFAULT: f64 = 0.0;
/// G3 Attributes.ARMOR_TOUGHNESS default 0.0 (range 0..20).
pub const ARMOR_TOUGHNESS_DEFAULT: f64 = 0.0;
/// G3 Attributes.MAX_ABSORPTION default 0.0 (range 0..2048).
pub const MAX_ABSORPTION_DEFAULT: f64 = 0.0;
/// G3 Attributes.FALL_DAMAGE_MULTIPLIER default 1.0 (0..100).
pub const FALL_DAMAGE_MULTIPLIER_DEFAULT: f64 = 1.0;
/// H Attributes.KNOCKBACK_RESISTANCE default 0.0
/// (range -2..1, bytecode-checked 2026-12-31).
pub const KNOCKBACK_RESISTANCE_DEFAULT: f64 = 0.0;

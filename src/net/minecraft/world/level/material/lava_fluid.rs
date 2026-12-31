//! Port of `net/minecraft/world/level/material/LavaFluid`
//! — G10, TESTED_PARTIAL. Decompiled individually
//! (Vineflower, research/decompiled/g10/ local only) +
//! JAR-checked 2026-12-31 (tools/evidence_g10.py).
//!
//! Overworld values are the SLOW lava branch: the
//! overworld dimension_type JSON has no
//! `minecraft:gameplay/fast_lava` attribute and
//! EnvironmentAttributes.FAST_LAVA defaults false (only
//! the_nether sets it true), so getTickDelay 30,
//! getDropOff 2, getSlopeFindDistance 2, getFlowScale
//! 0.0023333333333333335 (fast branch 10/1/4/0.007 is
//! recorded, not reachable in the overworld-only game).
//! LIGHT_EMISSION 15 (Blocks.LAVA lightLevel state -> 15),
//! MIN_LEVEL_CUTOFF 0.44444445 for canBeReplacedWith
//! (height >= cutoff and other is water), getSpreadDelay
//! multiplies the tick delay by 4 when a non-falling
//! lava state's height increases and random.nextInt(4)
//! != 0, canConvertToSource =
//! GameRules.LAVA_SOURCE_CONVERSION (default false; no
//! gamerule editing surface yet, so the default is the
//! value — lava never forms infinite sources),
//! entityInside CLEAR_FREEZE + LAVA_IGNITE (15 s) then
//! Entity.lavaHurt 4.0 (entity.rs / local_player.rs),
//! spreadTo DOWN into water -> stone + fizz
//! (flowing_fluid.rs). Deferred, stated: animateTick
//! lava pop/ambient sound + LAVA particles and the fizz
//! level event 1501 (no audio/particle system; sounds
//! are G12), randomTick fire spread (BaseFireBlock /
//! fire block not in the starter palette — ignitedByLava
//! flags on oak planks/log/leaves are real, no fire is
//! faked), dripstone transfer (no dripstone in palette).

/// LavaFluid.LIGHT_EMISSION.
pub const LIGHT_EMISSION: i32 = 15;
/// LavaFluid.MIN_LEVEL_CUTOFF.
pub const MIN_LEVEL_CUTOFF: f32 = 0.44444445;
/// Overworld (fast_lava=false) getTickDelay.
pub const TICK_DELAY: i32 = 30;
/// Fast-lava (nether) getTickDelay, recorded only.
pub const TICK_DELAY_FAST: i32 = 10;
/// Overworld getDropOff.
pub const DROP_OFF: i32 = 2;
/// Fast-lava getDropOff, recorded only.
pub const DROP_OFF_FAST: i32 = 1;
/// Overworld getSlopeFindDistance.
pub const SLOPE_FIND_DISTANCE: i32 = 2;
/// Fast-lava getSlopeFindDistance, recorded only.
pub const SLOPE_FIND_DISTANCE_FAST: i32 = 4;
/// Overworld SLOW_FLOW_SCALE.
pub const FLOW_SCALE: f64 = 0.0023333333333333335;
/// Fast-lava FAST_FLOW_SCALE, recorded only.
pub const FLOW_SCALE_FAST: f64 = 0.007;
/// GameRules.LAVA_SOURCE_CONVERSION default.
pub const LAVA_SOURCE_CONVERSION_DEFAULT: bool = false;
/// Entity.lavaIgnite: igniteForSeconds(15.0).
pub const IGNITE_SECONDS: f32 = 15.0;
/// Entity.lavaHurt damage (damageSources().lava()).
pub const LAVA_HURT_DAMAGE: f32 = 4.0;

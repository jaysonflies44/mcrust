//! Port of `net/minecraft/world/level/block/state/BlockBehaviour`
//! (Properties builder + BlockStateBase resolved fields) — C1,
//! TESTED_PARTIAL.
//!
//! Decompiled individually and bytecode-checked 2026-12-30. Properties
//! defaults are the exact OG field initializers: mapColor NONE,
//! hasCollision true, blockSoundSet STONE, lightEmission 0,
//! explosionResistance 0, destroyTime 0, requiresCorrectToolForDrops
//! false, isRandomlyTicking false, friction 0.6F, speedFactor 1.0F,
//! jumpFactor 1.0F, bounceRestitution 0, canOcclude true, isAir false,
//! ignitedByLava false, liquid false, forceSolidOff/On false,
//! pushReaction PUSH_PULL, spawnTerrainParticles true,
//! instrument HARP (NoteBlock.DEFAULT_INSTRUMENT), replaceable false,
//! dynamicShape false, fallDistanceReduction 0.
//! Predicate fields (isValidSpawn/isRedstoneConductor/isSuffocating/
//! isViewBlocking/postProcess/emissiveRendering/offsetFunction) are
//! represented as named markers for the predicates the starter set
//! uses (Blocks::never, Blocks::ocelotOrParrot, defaults); evaluating
//! them needs Level/BlockGetter (later tasks). Deferred: all
//! BlockBehaviour behaviour methods (updateShape, onPlace, loot,
//! explosion, interaction…), ofFullCopy/ofLegacyCopy, requiredFeatures
//! (FeatureFlagSet), drops/descriptionId dependant names are resolved
//! in Block (loot table `blocks/<path>`, description `block.<ns>.<path>`
//! unless noLootTable/override).

use super::properties::note_block_instrument::NoteBlockInstrument;
use super::properties::property::PropertyValue;
use crate::net::minecraft::core::direction::Axis;
use crate::net::minecraft::resources::identifier::Identifier;
use crate::net::minecraft::world::level::material::map_color::{self, MapColor};
use crate::net::minecraft::world::level::material::push_reaction::PushReaction;

/// `Function<BlockState, MapColor>` forms the starter set uses:
/// constant, and Blocks.logProperties' axis-dependent function
/// (`axis == Y ? topColor : sideColor`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MapColorFn {
    Const(MapColor),
    LogAxis { top: MapColor, side: MapColor },
}

impl MapColorFn {
    pub fn apply(&self, axis: Option<Axis>) -> MapColor {
        match self {
            MapColorFn::Const(c) => *c,
            MapColorFn::LogAxis { top, side } => {
                if axis == Some(Axis::Y) {
                    *top
                } else {
                    *side
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValidSpawnPredicate {
    /// Default: face sturdy up && light emission < 14.
    Default,
    /// `Blocks::never`
    Never,
    /// `Blocks::ocelotOrParrot`
    OcelotOrParrot,
    /// IceBlock spawn predicate: `entityType == POLAR_BEAR`
    /// (Blocks.ICE isValidSpawn lambda).
    PolarBear,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatePredicateKind {
    Default,
    /// `Blocks::never`
    Never,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Properties {
    pub map_color: MapColorFn,
    pub has_collision: bool,
    pub block_sound_set: Option<Identifier>,
    pub light_emission: i32,
    pub explosion_resistance: f32,
    pub destroy_time: f32,
    pub requires_correct_tool_for_drops: bool,
    pub is_randomly_ticking: bool,
    pub friction: f32,
    pub speed_factor: f32,
    pub jump_factor: f32,
    pub bounce_restitution: f32,
    pub can_occlude: bool,
    pub is_air: bool,
    pub ignited_by_lava: bool,
    pub liquid: bool,
    pub force_solid_off: bool,
    pub force_solid_on: bool,
    pub push_reaction: PushReaction,
    pub spawn_terrain_particles: bool,
    pub instrument: NoteBlockInstrument,
    pub replaceable: bool,
    pub dynamic_shape: bool,
    pub fall_distance_reduction: f32,
    pub no_loot_table: bool,
    pub is_valid_spawn: ValidSpawnPredicate,
    pub is_redstone_conductor: StatePredicateKind,
    pub is_suffocating: StatePredicateKind,
}

impl Default for Properties {
    fn default() -> Self {
        Self::of()
    }
}

impl Properties {
    pub fn of() -> Self {
        Self {
            map_color: MapColorFn::Const(map_color::NONE),
            has_collision: true,
            // BlockSoundSets.STONE = key("stone")
            block_sound_set: Some(Identifier::with_default_namespace("stone")),
            light_emission: 0,
            explosion_resistance: 0.0,
            destroy_time: 0.0,
            requires_correct_tool_for_drops: false,
            is_randomly_ticking: false,
            friction: 0.6,
            speed_factor: 1.0,
            jump_factor: 1.0,
            bounce_restitution: 0.0,
            can_occlude: true,
            is_air: false,
            ignited_by_lava: false,
            liquid: false,
            force_solid_off: false,
            force_solid_on: false,
            push_reaction: PushReaction::PushPull,
            spawn_terrain_particles: true,
            instrument: NoteBlockInstrument::Harp,
            replaceable: false,
            dynamic_shape: false,
            fall_distance_reduction: 0.0,
            no_loot_table: false,
            is_valid_spawn: ValidSpawnPredicate::Default,
            is_redstone_conductor: StatePredicateKind::Default,
            is_suffocating: StatePredicateKind::Default,
        }
    }

    pub fn map_color(mut self, color: MapColor) -> Self {
        self.map_color = MapColorFn::Const(color);
        self
    }

    pub fn map_color_fn(mut self, f: MapColorFn) -> Self {
        self.map_color = f;
        self
    }

    pub fn no_collision(mut self) -> Self {
        self.has_collision = false;
        self.can_occlude = false;
        self
    }

    pub fn no_occlusion(mut self) -> Self {
        self.can_occlude = false;
        self
    }

    pub fn friction(mut self, friction: f32) -> Self {
        self.friction = friction;
        self
    }

    pub fn speed_factor(mut self, speed_factor: f32) -> Self {
        self.speed_factor = speed_factor;
        self
    }

    pub fn jump_factor(mut self, jump_factor: f32) -> Self {
        self.jump_factor = jump_factor;
        self
    }

    /// `sound(BlockSoundSets.X)` — X is key("<name>").
    pub fn sound(mut self, sound_set_name: &str) -> Self {
        self.block_sound_set = Some(Identifier::with_default_namespace(sound_set_name));
        self
    }

    pub fn no_sound(mut self) -> Self {
        self.block_sound_set = None;
        self
    }

    pub fn light_level(mut self, light_emission: i32) -> Self {
        self.light_emission = light_emission;
        self
    }

    pub fn strength(self, destroy_time: f32, explosion_resistance: f32) -> Self {
        self.destroy_time(destroy_time)
            .explosion_resistance(explosion_resistance)
    }

    pub fn strength_single(self, destroy_time: f32) -> Self {
        self.strength(destroy_time, destroy_time)
    }

    pub fn instabreak(self) -> Self {
        self.strength_single(0.0)
    }

    pub fn random_ticks(mut self) -> Self {
        self.is_randomly_ticking = true;
        self
    }

    pub fn dynamic_shape(mut self) -> Self {
        self.dynamic_shape = true;
        self
    }

    pub fn no_loot_table(mut self) -> Self {
        self.no_loot_table = true;
        self
    }

    pub fn ignited_by_lava(mut self) -> Self {
        self.ignited_by_lava = true;
        self
    }

    pub fn liquid(mut self) -> Self {
        self.liquid = true;
        self
    }

    pub fn force_solid_on(mut self) -> Self {
        self.force_solid_on = true;
        self
    }

    pub fn push_reaction(mut self, push_reaction: PushReaction) -> Self {
        self.push_reaction = push_reaction;
        self
    }

    pub fn air(mut self) -> Self {
        self.is_air = true;
        self
    }

    pub fn is_valid_spawn_never(mut self) -> Self {
        self.is_valid_spawn = ValidSpawnPredicate::Never;
        self
    }

    pub fn is_valid_spawn_ocelot_or_parrot(mut self) -> Self {
        self.is_valid_spawn = ValidSpawnPredicate::OcelotOrParrot;
        self
    }

    pub fn is_valid_spawn_polar_bear(mut self) -> Self {
        self.is_valid_spawn = ValidSpawnPredicate::PolarBear;
        self
    }

    pub fn is_redstone_conductor_never(mut self) -> Self {
        self.is_redstone_conductor = StatePredicateKind::Never;
        self
    }

    pub fn is_suffocating_never(mut self) -> Self {
        self.is_suffocating = StatePredicateKind::Never;
        self
    }

    pub fn requires_correct_tool_for_drops(mut self) -> Self {
        self.requires_correct_tool_for_drops = true;
        self
    }

    pub fn destroy_time(mut self, destroy_time: f32) -> Self {
        self.destroy_time = destroy_time;
        self
    }

    pub fn explosion_resistance(mut self, explosion_resistance: f32) -> Self {
        // OG: Math.max(0.0F, explosionResistance)
        self.explosion_resistance = explosion_resistance.max(0.0);
        self
    }

    pub fn instrument(mut self, instrument: NoteBlockInstrument) -> Self {
        self.instrument = instrument;
        self
    }

    pub fn replaceable(mut self) -> Self {
        self.replaceable = true;
        self
    }

    /// Map color for a state, given its property values (axis lookup
    /// for the logProperties function form).
    pub fn map_color_for_values(&self, values: &[PropertyValue]) -> MapColor {
        let axis = values.iter().find_map(|v| match v {
            PropertyValue::Axis(a) => Some(*a),
            _ => None,
        });
        self.map_color.apply(axis)
    }
}

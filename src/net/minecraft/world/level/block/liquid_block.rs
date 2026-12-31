//! Port of `net/minecraft/world/level/block/LiquidBlock`
//! — G9 water, G10 lava, TESTED_PARTIAL. Decompiled
//! individually 2026-12-31 (research/decompiled/g10/
//! local only).
//!
//! LEVEL IntegerProperty 0..15 default 0; render shape
//! INVISIBLE (FluidRenderer draws); empty shape/collision;
//! propagatesSkylightDown false (dampening 1); skipRendering
//! against same fluid (fluid mesher); pickupBlock only at
//! LEVEL 0 -> air + the fluid's bucket item (water_bucket
//! G9, lava_bucket G10); onPlace/neighborChanged/
//! updateShape schedule the fluid tick (water 5, lava 30
//! overworld) — wired in platform/world.rs neighbour
//! updates. isRandomlyTicking = fluid random-ticking
//! (lava true; its randomTick fire spread is deferred:
//! no fire block in the starter palette, stated).
//!
//! shouldSpreadLiquid (G10, exact): for lava, neighbours
//! are checked in POSSIBLE_FLOW_DIRECTIONS order
//! (DOWN, SOUTH, NORTH, EAST, WEST) at
//! pos.relative(direction.getOpposite()) — i.e. UP,
//! NORTH, SOUTH, WEST, EAST, every side except below.
//! A water neighbour converts the lava block itself:
//! source -> obsidian, flowing -> cobblestone, fizz
//! level event 1501 deferred (no audio/particle
//! system), and spreading is cancelled. The soul-soil +
//! blue-ice -> basalt branch and water + blue-ice ->
//! brittle_ice are deferred (soul_soil/blue_ice not in
//! the starter palette, stated, never faked). Mob
//! stand-on-fluid collision deferred (no mobs in scope).

use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::core::direction::Direction;
use crate::net::minecraft::world::level::material::flowing_fluid::FluidWorld;
use crate::net::minecraft::world::level::material::fluid::Fluid;
use crate::net::minecraft::world::level::material::fluid_state::FluidState;

/// LiquidBlock.STABLE_LEVEL = 8.
pub const STABLE_LEVEL: i32 = 8;
/// LiquidBlock.POSSIBLE_FLOW_DIRECTIONS.
pub const POSSIBLE_FLOW_DIRECTIONS: [Direction; 5] = [
    Direction::Down,
    Direction::South,
    Direction::North,
    Direction::East,
    Direction::West,
];

/// BucketPickup.pickupBlock gate: only a source (LEVEL 0)
/// can be picked up.
pub fn can_pickup(fluid_state: FluidState) -> bool {
    fluid_state.is_source()
}

/// OG shouldSpreadLiquid for the block at `pos`: returns
/// true when the fluid may spread (and should be
/// scheduled), false when it converted (lava + water
/// neighbour -> obsidian/cobblestone) and must not.
pub fn should_spread_liquid<W: FluidWorld>(world: &mut W, pos: BlockPos) -> bool {
    let state = world.get_block_state(pos);
    let fluid_state = state.get_fluid_state();
    if fluid_state.is(Fluid::Lava) {
        for direction in POSSIBLE_FLOW_DIRECTIONS {
            let neighbour_pos = pos.relative(direction.get_opposite());
            if world
                .get_block_state(neighbour_pos)
                .get_fluid_state()
                .is(Fluid::Water)
            {
                let convert_to = if fluid_state.is_source() {
                    "obsidian"
                } else {
                    "cobblestone"
                };
                if let Some(converted) = world.named_block_state(convert_to) {
                    world.set_block_state(pos, converted);
                    // G12 fizz level event 1501.
                    world.fizz(pos);
                }
                return false;
            }
        }
    }
    true
}

/// Neighbour-change conversion sweep (OG onPlace +
/// neighborChanged on the edited block and its
/// neighbours): every lava block at/around `pos` runs
/// shouldSpreadLiquid. Conversions cascade through the
/// world's own set_block_state neighbour updates.
pub fn check_fluid_interactions<W: FluidWorld>(world: &mut W, pos: BlockPos) {
    should_spread_liquid(world, pos);
    for direction in Direction::VALUES {
        should_spread_liquid(world, pos.relative(direction));
    }
}

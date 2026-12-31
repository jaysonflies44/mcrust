//! Port of `net/minecraft/world/level/material/FlowingFluid`
//! — G9, TESTED_PARTIAL. Decompiled individually 2026-12-31
//! and transcribed: spread / spreadToSides / getNewLiquid
//! (infinite source: >= 2 source neighbours + solid or
//! source below + water_source_conversion gamerule, default
//! true), getSpread slope search (hole distance 0, slope
//! find distance 4 for water, lowest-distance directions
//! only), getSlopeDistance recursion, isWaterHole,
//! canMaybePassThrough / canHoldAnyFluid /
//! canHoldSpecificFluid, tick (recompute non-source, then
//! spread), getFlow (height-difference vectors, falling
//! -6 Y against a solid face), getLegacyLevel.
//!
//! Starter-shape reduction (exact for the starter set, see
//! block.rs ResolvedFlags): collision shapes are full cube
//! (hasCollision blocks incl. leaves/glass) or empty
//! (air/water), so canPassThroughWall = neither side is a
//! full cube; the OCCLUSION_CACHE / mergedFaceOccludes path
//! is unreachable. canHoldAnyFluid: LiquidBlockContainer
//! (oak_leaves) or washed_away_by_fluids tag (air, water
//! among starters). SpreadContext caches are pure
//! memoisation and are not kept. G10: lava runs the same
//! engine with LavaFluid parameters (overworld slow lava:
//! tick delay 30, drop-off 2, slope-find 2, no source
//! conversion, spread-delay x4 quirk) and the LavaFluid
//! spreadTo override (DOWN into water -> stone; fizz
//! level event deferred, no audio/particle system).
//! beforeDestroyingBlock is empty for water; for lava it
//! is the same deferred fizz. spreadTo destroying a
//! washed-away block drops nothing in the starter set
//! (only air/water/lava can be spread into).

use super::fluid::Fluid;
use super::fluid_state::FluidState;
use super::{lava_fluid, water_fluid};
use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::core::direction::Direction;
use crate::net::minecraft::world::level::block::state::block_state::BlockState;
use crate::net::minecraft::world::phys::vec3::Vec3;

/// OG `Direction.Plane.HORIZONTAL` face order.
pub const PLANE_HORIZONTAL: [Direction; 4] = [
    Direction::North,
    Direction::East,
    Direction::South,
    Direction::West,
];

/// EnumMap<Direction, _> iteration order (ordinal) used by
/// getSpread's result map in spreadToSides.
const ENUM_MAP_HORIZONTAL: [Direction; 4] = [
    Direction::North,
    Direction::South,
    Direction::West,
    Direction::East,
];

/// World surface the fluid engine needs (OG ServerLevel
/// subset). PlayableWorld implements it with relight +
/// dirty sections + scheduled ticks; tests use a fixture.
pub trait FluidWorld {
    fn get_block_state(&self, pos: BlockPos) -> BlockState;
    /// OG setBlockAndUpdate; returns true when applied.
    fn set_block_state(&mut self, pos: BlockPos, state: BlockState) -> bool;
    /// OG scheduleTick(pos, fluid, delay).
    fn schedule_fluid_tick(&mut self, pos: BlockPos, delay: i32);
    /// FluidState.createLegacyBlock resolved via registries
    /// (water LEVEL state; air for empty).
    fn legacy_block_state(&self, fluid_state: FluidState) -> Option<BlockState>;
    fn air_state(&self) -> BlockState;
    /// SimpleWaterloggedBlock.placeLiquid state change:
    /// same block with waterlogged=true.
    fn waterlogged_state(&self, state: &BlockState) -> Option<BlockState>;
    /// Default state of a named starter block (G10:
    /// obsidian/cobblestone/stone formation results).
    fn named_block_state(&self, _name: &str) -> Option<BlockState> {
        None
    }
    /// OG Level.getRandom().nextInt(bound) for the
    /// LavaFluid getSpreadDelay quirk. Default 0 = no x4;
    /// PlayableWorld supplies a real RNG stream.
    fn fluid_random_next_int(&mut self, _bound: i32) -> i32 {
        0
    }
    /// G12 Level.levelEvent(1501) fizz at pos.
    fn fizz(&mut self, _pos: BlockPos) {}
}

fn fluid_at<W: FluidWorld>(world: &W, pos: BlockPos) -> FluidState {
    world.get_block_state(pos).get_fluid_state()
}

/// Per-fluid parameters (WaterFluid / LavaFluid
/// overrides; overworld slow-lava values, lava_fluid.rs).
fn drop_off(fluid: Fluid) -> i32 {
    match fluid {
        Fluid::Water => water_fluid::DROP_OFF,
        Fluid::Lava => lava_fluid::DROP_OFF,
        Fluid::Empty => 1,
    }
}

fn slope_find_distance(fluid: Fluid) -> i32 {
    match fluid {
        Fluid::Water => water_fluid::SLOPE_FIND_DISTANCE,
        Fluid::Lava => lava_fluid::SLOPE_FIND_DISTANCE,
        Fluid::Empty => 4,
    }
}

fn can_convert_to_source(fluid: Fluid) -> bool {
    match fluid {
        // GameRules.WATER_SOURCE_CONVERSION default true,
        // LAVA_SOURCE_CONVERSION default false; no gamerule
        // editing surface exists yet (stated).
        Fluid::Water => water_fluid::WATER_SOURCE_CONVERSION_DEFAULT,
        Fluid::Lava => lava_fluid::LAVA_SOURCE_CONVERSION_DEFAULT,
        Fluid::Empty => false,
    }
}

/// OG getSpreadDelay: base tick delay; LavaFluid
/// multiplies by 4 when a non-empty, non-falling lava
/// state's height increases and random.nextInt(4) != 0.
/// Height here is own height (the OG getHeight(level,pos)
/// same-fluid-above case cannot increase: already 1.0).
fn spread_delay<W: FluidWorld>(
    world: &mut W,
    fluid: Fluid,
    old: FluidState,
    new: FluidState,
) -> i32 {
    let mut result = fluid.get_tick_delay();
    if fluid == Fluid::Lava
        && !old.is_empty()
        && !new.is_empty()
        && !old.is_falling()
        && !new.is_falling()
        && new.get_own_height() > old.get_own_height()
        && world.fluid_random_next_int(4) != 0
    {
        result *= 4;
    }
    result
}

/// canPassThroughWall, starter-shape form (see module docs).
fn can_pass_through_wall(source: &BlockState, target: &BlockState) -> bool {
    !source.collision_full() && !target.collision_full()
}

fn is_source_block_of_this_type(state: FluidState, fluid: Fluid) -> bool {
    state.is(fluid) && state.is_source()
}

fn can_hold_any_fluid(state: &BlockState) -> bool {
    state.is_liquid_container() || state.washed_away_by_fluids()
}

fn can_hold_specific_fluid(state: &BlockState, new_fluid: FluidState) -> bool {
    if state.is_liquid_container() {
        // SimpleWaterloggedBlock.canPlaceLiquid: source
        // water only (oak_leaves is the starter container).
        new_fluid.is_source_of_type(Fluid::Water)
    } else {
        true
    }
}

fn can_hold_fluid(state: &BlockState, new_fluid: FluidState) -> bool {
    can_hold_any_fluid(state) && can_hold_specific_fluid(state, new_fluid)
}

fn can_maybe_pass_through(
    fluid: Fluid,
    source_state: &BlockState,
    test_state: &BlockState,
    test_fluid: FluidState,
) -> bool {
    !is_source_block_of_this_type(test_fluid, fluid)
        && can_hold_any_fluid(test_state)
        && can_pass_through_wall(source_state, test_state)
}

fn can_pass_through(
    fluid: Fluid,
    source_state: &BlockState,
    test_state: &BlockState,
    test_fluid: FluidState,
) -> bool {
    can_maybe_pass_through(fluid, source_state, test_state, test_fluid)
        && can_hold_specific_fluid(test_state, FluidState::flowing(fluid, 8))
}

fn is_water_hole<W: FluidWorld>(
    world: &W,
    fluid: Fluid,
    top_state: &BlockState,
    bottom_pos: BlockPos,
    bottom_state: &BlockState,
) -> bool {
    if !can_pass_through_wall(top_state, bottom_state) {
        return false;
    }
    if bottom_state.get_fluid_state().is(fluid) {
        true
    } else {
        let _ = world;
        let _ = bottom_pos;
        can_hold_fluid(bottom_state, FluidState::flowing(fluid, 8))
    }
}

/// OG getNewLiquid.
pub fn get_new_liquid<W: FluidWorld>(
    world: &W,
    fluid: Fluid,
    pos: BlockPos,
    state: &BlockState,
) -> FluidState {
    let mut highest_neighbor = 0;
    let mut neighbour_sources = 0;
    for direction in PLANE_HORIZONTAL {
        let relative_pos = pos.relative(direction);
        let block_state = world.get_block_state(relative_pos);
        let fluid_state = block_state.get_fluid_state();
        if fluid_state.is(fluid) && can_pass_through_wall(state, &block_state) {
            if fluid_state.is_source() {
                neighbour_sources += 1;
            }
            highest_neighbor = highest_neighbor.max(fluid_state.get_amount());
        }
    }
    if neighbour_sources >= 2 && can_convert_to_source(fluid) {
        let below_state = world.get_block_state(pos.below());
        let below_fluid = below_state.get_fluid_state();
        if below_state.is_solid() || is_source_block_of_this_type(below_fluid, fluid) {
            return FluidState::source(fluid);
        }
    }
    let above_pos = pos.above();
    let above_state = world.get_block_state(above_pos);
    let above_fluid = above_state.get_fluid_state();
    if !above_fluid.is_empty()
        && above_fluid.is(fluid)
        && can_pass_through_wall(state, &above_state)
    {
        return FluidState::flowing(fluid, 8);
    }
    let amount = highest_neighbor - drop_off(fluid);
    if amount <= 0 {
        FluidState::empty()
    } else {
        FluidState::flowing(fluid, amount)
    }
}

fn get_slope_distance<W: FluidWorld>(
    world: &W,
    fluid: Fluid,
    pos: BlockPos,
    pass: i32,
    from: Direction,
    state: &BlockState,
) -> i32 {
    let mut lowest = 1000;
    for direction in PLANE_HORIZONTAL {
        if direction == from {
            continue;
        }
        let test_pos = pos.relative(direction);
        let test_state = world.get_block_state(test_pos);
        let test_fluid = test_state.get_fluid_state();
        if can_pass_through(fluid, state, &test_state, test_fluid) {
            let below_state = world.get_block_state(test_pos.below());
            if is_water_hole(world, fluid, &test_state, test_pos.below(), &below_state) {
                return pass;
            }
            if pass < slope_find_distance(fluid) {
                let v = get_slope_distance(
                    world,
                    fluid,
                    test_pos,
                    pass + 1,
                    direction.get_opposite(),
                    &test_state,
                );
                if v < lowest {
                    lowest = v;
                }
            }
        }
    }
    lowest
}

/// OG getSpread: lowest slope distance wins; ties all spread.
pub fn get_spread<W: FluidWorld>(
    world: &W,
    fluid: Fluid,
    pos: BlockPos,
    state: &BlockState,
) -> Vec<(Direction, FluidState)> {
    let mut lowest = 1000;
    let mut result: Vec<(Direction, FluidState)> = Vec::new();
    for direction in PLANE_HORIZONTAL {
        let test_pos = pos.relative(direction);
        let test_state = world.get_block_state(test_pos);
        let test_fluid = test_state.get_fluid_state();
        if can_maybe_pass_through(fluid, state, &test_state, test_fluid) {
            let new_fluid = get_new_liquid(world, fluid, test_pos, &test_state);
            if can_hold_specific_fluid(&test_state, new_fluid) {
                let below_state = world.get_block_state(test_pos.below());
                let distance =
                    if is_water_hole(world, fluid, &test_state, test_pos.below(), &below_state) {
                        0
                    } else {
                        get_slope_distance(
                            world,
                            fluid,
                            test_pos,
                            1,
                            direction.get_opposite(),
                            &test_state,
                        )
                    };
                if distance < lowest {
                    result.clear();
                }
                if distance <= lowest {
                    let above_fluid = fluid_at(world, test_pos.above());
                    if test_fluid.can_be_replaced_with(new_fluid, direction, above_fluid) {
                        result.push((direction, new_fluid));
                    }
                    lowest = distance;
                }
            }
        }
    }
    // EnumMap iteration order for spreadToSides.
    result.sort_by_key(|(direction, _)| {
        ENUM_MAP_HORIZONTAL
            .iter()
            .position(|d| d == direction)
            .unwrap_or(usize::MAX)
    });
    result
}

/// OG spreadTo (+ LavaFluid override, G10): lava
/// spreading DOWN into a water LiquidBlock converts it
/// to stone and does not place lava (fizz level event
/// 1501, G12). Water in a
/// container (waterlogged leaves) is not a LiquidBlock,
/// so lava over waterlogged leaves falls through to the
/// container path, which refuses non-water (OG exact).
pub fn spread_to<W: FluidWorld>(
    world: &mut W,
    pos: BlockPos,
    state: &BlockState,
    direction: Direction,
    target: FluidState,
) {
    if direction == Direction::Down
        && target.is(Fluid::Lava)
        && state.get_fluid_state().is(Fluid::Water)
        && state.is_liquid()
    {
        if let Some(stone) = world.named_block_state("stone") {
            world.set_block_state(pos, stone);
            world.fizz(pos);
        }
        return;
    }
    if state.is_liquid_container() {
        // SimpleWaterloggedBlock.placeLiquid.
        if !state.get_fluid_state().is_source_of_type(Fluid::Water)
            && target.is_source_of_type(Fluid::Water)
        {
            if let Some(new_state) = world.waterlogged_state(state) {
                world.set_block_state(pos, new_state);
                world.schedule_fluid_tick(pos, target.get_type().get_tick_delay());
            }
        }
        return;
    }
    // Non-container: destroy washed-away block (starter:
    // air/water/lava only reach here), then set legacy block.
    if let Some(legacy) = world.legacy_block_state(target) {
        world.set_block_state(pos, legacy);
    }
}

fn spread_to_sides<W: FluidWorld>(
    world: &mut W,
    fluid: Fluid,
    pos: BlockPos,
    fluid_state: FluidState,
    state: &BlockState,
) {
    let mut neighbor = fluid_state.get_amount() - drop_off(fluid);
    if fluid_state.is_falling() {
        neighbor = 7;
    }
    if neighbor > 0 {
        for (direction, new_neighbor_fluid) in get_spread(world, fluid, pos, state) {
            let neighbor_pos = pos.relative(direction);
            let neighbor_state = world.get_block_state(neighbor_pos);
            spread_to(
                world,
                neighbor_pos,
                &neighbor_state,
                direction,
                new_neighbor_fluid,
            );
        }
    }
}

fn source_neighbor_count<W: FluidWorld>(world: &W, fluid: Fluid, pos: BlockPos) -> i32 {
    let mut count = 0;
    for direction in PLANE_HORIZONTAL {
        let test_fluid = fluid_at(world, pos.relative(direction));
        if is_source_block_of_this_type(test_fluid, fluid) {
            count += 1;
        }
    }
    count
}

/// OG spread.
pub fn spread<W: FluidWorld>(
    world: &mut W,
    fluid: Fluid,
    pos: BlockPos,
    state: &BlockState,
    fluid_state: FluidState,
) {
    if fluid_state.is_empty() {
        return;
    }
    let below_pos = pos.below();
    let below_state = world.get_block_state(below_pos);
    let below_fluid = below_state.get_fluid_state();
    if can_maybe_pass_through(fluid, state, &below_state, below_fluid) {
        let new_below_fluid = get_new_liquid(world, fluid, below_pos, &below_state);
        if below_fluid.can_be_replaced_with(new_below_fluid, Direction::Down, fluid_state)
            && can_hold_specific_fluid(&below_state, new_below_fluid)
        {
            spread_to(
                world,
                below_pos,
                &below_state,
                Direction::Down,
                new_below_fluid,
            );
            if source_neighbor_count(world, fluid, pos) >= 3 {
                spread_to_sides(world, fluid, pos, fluid_state, state);
            }
            return;
        }
    }
    if fluid_state.is_source() || !is_water_hole(world, fluid, state, below_pos, &below_state) {
        spread_to_sides(world, fluid, pos, fluid_state, state);
    }
}

/// OG FlowingFluid.tick (scheduled fluid tick).
pub fn tick<W: FluidWorld>(world: &mut W, pos: BlockPos) {
    let mut block_state = world.get_block_state(pos);
    let mut fluid_state = block_state.get_fluid_state();
    let fluid = fluid_state.get_type();
    if fluid.is_empty() {
        return;
    }
    if !fluid_state.is_source() {
        let new_fluid_state = get_new_liquid(world, fluid, pos, &block_state);
        let tick_delay = spread_delay(world, fluid, fluid_state, new_fluid_state);
        if new_fluid_state.is_empty() {
            fluid_state = new_fluid_state;
            block_state = world.air_state();
            world.set_block_state(pos, block_state.clone());
        } else if new_fluid_state != fluid_state {
            fluid_state = new_fluid_state;
            if let Some(legacy) = world.legacy_block_state(fluid_state) {
                block_state = legacy;
                world.set_block_state(pos, block_state.clone());
            }
            world.schedule_fluid_tick(pos, tick_delay);
        }
    }
    spread(world, fluid, pos, &block_state, fluid_state);
}

/// OG getFlow (see FluidState::get_flow).
pub fn get_flow(
    fluid_state: &FluidState,
    pos: BlockPos,
    fluid_at: &dyn Fn(BlockPos) -> FluidState,
    blocks_fluid_flow: &dyn Fn(BlockPos) -> bool,
    face_sturdy: &dyn Fn(BlockPos, Direction) -> bool,
) -> Vec3 {
    let fluid = fluid_state.get_type();
    let affects_flow = |neighbour: FluidState| neighbour.is_empty() || neighbour.is(fluid);
    let mut flow_x = 0.0f64;
    let mut flow_z = 0.0f64;
    for direction in PLANE_HORIZONTAL {
        let neighbour_pos = pos.relative(direction);
        let neighbour_fluid = fluid_at(neighbour_pos);
        if affects_flow(neighbour_fluid) {
            let mut neighbor_height = neighbour_fluid.get_own_height();
            let mut distance = 0.0f32;
            if neighbor_height == 0.0 {
                if !blocks_fluid_flow(neighbour_pos) {
                    let below_neighbour = fluid_at(neighbour_pos.below());
                    if affects_flow(below_neighbour) {
                        neighbor_height = below_neighbour.get_own_height();
                        if neighbor_height > 0.0 {
                            distance = fluid_state.get_own_height() - (neighbor_height - 0.8888889);
                        }
                    }
                }
            } else if neighbor_height > 0.0 {
                distance = fluid_state.get_own_height() - neighbor_height;
            }
            if distance != 0.0 {
                flow_x += direction.get_step_x() as f64 * distance as f64;
                flow_z += direction.get_step_z() as f64 * distance as f64;
            }
        }
    }
    let mut flow = Vec3::new(flow_x, 0.0, flow_z);
    if fluid_state.is_falling() {
        for direction in PLANE_HORIZONTAL {
            let neighbour_pos = pos.relative(direction);
            // isSolidFace: same fluid false; UP true (not
            // used here); ice false (not in palette); else
            // isFaceSturdy(direction).
            let solid_face = |p: BlockPos| !fluid_at(p).is(fluid) && face_sturdy(p, direction);
            if solid_face(neighbour_pos) || solid_face(neighbour_pos.above()) {
                flow = flow.normalize().add_xyz(0.0, -6.0, 0.0);
                break;
            }
        }
    }
    flow.normalize()
}

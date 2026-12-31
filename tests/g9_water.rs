//! G9 water tests: fluid registry/state, FlowingFluid
//! spread (flat 7, waterfall, infinite source, hole
//! priority, tick delay), current push, swim physics
//! fixtures, drowning, bucket pick/place, waterlogged
//! leaves vs glass, sand falling into water, save/load
//! fluid states, ocean chunk water count, underwater
//! light dampening. Fixtures hand-derived from decompiled
//! OG (tools/evidence_g9.py), not a Java oracle.
mod c3b_common;

use std::collections::HashMap;
use std::rc::Rc;

use c3b_common::overworld;
use mcrust::net::minecraft::client::multiplayer::multi_player_game_mode::{
    InteractionWorld, MultiPlayerGameMode,
};
use mcrust::net::minecraft::client::player::local_player::LocalPlayer;
use mcrust::net::minecraft::core::block_pos::BlockPos;
use mcrust::net::minecraft::core::direction::Direction;
use mcrust::net::minecraft::core::registries::built_in_registries::BuiltInRegistries;
use mcrust::net::minecraft::world::entity::entity::CollisionWorld;
use mcrust::net::minecraft::world::item::item_stack::ItemStack;
use mcrust::net::minecraft::world::item::items;
use mcrust::net::minecraft::world::level::block::blocks;
use mcrust::net::minecraft::world::level::block::state::block_state::BlockState;
use mcrust::net::minecraft::world::level::block::state::properties::property::PropertyValue;
use mcrust::net::minecraft::world::level::block_getter::BlockGetter;
use mcrust::net::minecraft::world::level::chunk_pos::ChunkPos;
use mcrust::net::minecraft::world::level::material::flowing_fluid::{self, FluidWorld};
use mcrust::net::minecraft::world::level::material::fluid::{Fluid, FogType};
use mcrust::net::minecraft::world::level::material::fluid_state::FluidState;
use mcrust::net::minecraft::world::phys::vec3::Vec3;

struct FixtureWorld {
    registries: Rc<BuiltInRegistries>,
    blocks: HashMap<BlockPos, BlockState>,
    air: BlockState,
    scheduled: Vec<(BlockPos, i32)>,
    time: i64,
}

impl FixtureWorld {
    fn new() -> Self {
        let registries = Rc::new(BuiltInRegistries::bootstrap());
        let air = registries
            .block
            .by_id_value(blocks::AIR)
            .unwrap()
            .default_block_state();
        Self {
            registries,
            blocks: HashMap::new(),
            air,
            scheduled: Vec::new(),
            time: 0,
        }
    }
    fn set(&mut self, pos: BlockPos, block_id: i32) {
        let state = self
            .registries
            .block
            .by_id_value(block_id)
            .unwrap()
            .default_block_state();
        self.blocks.insert(pos, state);
    }
    fn set_water(&mut self, pos: BlockPos, fluid: FluidState) {
        let state = self.legacy_block_state(fluid).unwrap();
        self.blocks.insert(pos, state);
    }
    fn floor(&mut self, y: i32, range: i32) {
        for x in -range..=range {
            for z in -range..=range {
                self.set(BlockPos::new(x, y, z), blocks::STONE);
            }
        }
    }
    fn fluid_at(&self, pos: BlockPos) -> FluidState {
        BlockGetter::get_block_state(self, pos).get_fluid_state()
    }
    /// Run scheduled fluid ticks like PlayableWorld:
    /// advance time, run due ticks (delay 5 for water).
    fn tick_fluids(&mut self, ticks: i32) {
        for _ in 0..ticks {
            self.time += 1;
            let mut due = Vec::new();
            self.scheduled.retain(|(pos, due_time)| {
                if *due_time as i64 <= self.time {
                    due.push(*pos);
                    false
                } else {
                    true
                }
            });
            due.sort_by_key(|p| (p.get_x(), p.get_y(), p.get_z()));
            due.dedup();
            for pos in due {
                flowing_fluid::tick(self, pos);
            }
        }
    }
    fn schedule(&mut self, pos: BlockPos) {
        let fluid = self.fluid_at(pos).get_type();
        if !fluid.is_empty() {
            FluidWorld::schedule_fluid_tick(self, pos, fluid.get_tick_delay());
        }
    }
}

impl BlockGetter for FixtureWorld {
    fn get_block_state(&self, pos: BlockPos) -> BlockState {
        self.blocks
            .get(&pos)
            .cloned()
            .unwrap_or_else(|| self.air.clone())
    }
}

impl InteractionWorld for FixtureWorld {
    fn registries(&self) -> &BuiltInRegistries {
        &self.registries
    }
    fn set_block_state(&mut self, pos: BlockPos, state: BlockState) -> bool {
        if BlockGetter::get_block_state(self, pos) == state {
            return false;
        }
        self.blocks.insert(pos, state);
        // Neighbour updates (PlayableWorld behaviour).
        self.schedule(pos);
        for dir in Direction::VALUES {
            self.schedule(pos.relative(dir));
        }
        // G10 shouldSpreadLiquid conversion sweep.
        mcrust::net::minecraft::world::level::block::liquid_block::check_fluid_interactions(
            self, pos,
        );
        true
    }
    fn is_in_bounds(&self, pos: BlockPos) -> bool {
        (-64..=319).contains(&pos.get_y()) && pos.get_x().abs() <= 80 && pos.get_z().abs() <= 80
    }
}

impl FluidWorld for FixtureWorld {
    fn get_block_state(&self, pos: BlockPos) -> BlockState {
        BlockGetter::get_block_state(self, pos)
    }
    fn set_block_state(&mut self, pos: BlockPos, state: BlockState) -> bool {
        InteractionWorld::set_block_state(self, pos, state)
    }
    fn schedule_fluid_tick(&mut self, pos: BlockPos, delay: i32) {
        if !self.fluid_at(pos).is_empty() {
            let due = (self.time + delay as i64) as i32;
            if !self.scheduled.contains(&(pos, due)) {
                self.scheduled.push((pos, due));
            }
        }
    }
    fn legacy_block_state(&self, fluid_state: FluidState) -> Option<BlockState> {
        match fluid_state.get_type() {
            Fluid::Empty => Some(self.air.clone()),
            Fluid::Water | Fluid::Lava => {
                let block = self
                    .registries
                    .block_by_name(fluid_state.get_type().name())?;
                Some(block.set_value(
                    &block.default_block_state(),
                    "level",
                    PropertyValue::Integer(fluid_state.get_legacy_level()),
                ))
            }
        }
    }
    fn named_block_state(&self, name: &str) -> Option<BlockState> {
        self.registries
            .block_by_name(name)
            .map(|b| b.default_block_state())
    }
    fn air_state(&self) -> BlockState {
        self.air.clone()
    }
    fn waterlogged_state(&self, state: &BlockState) -> Option<BlockState> {
        let block = self.registries.block.by_id_value(state.get_block_id())?;
        Some(block.set_value(state, "waterlogged", PropertyValue::Boolean(true)))
    }
}

impl CollisionWorld for FixtureWorld {
    fn is_solid(&self, x: i32, y: i32, z: i32) -> bool {
        BlockGetter::get_block_state(self, BlockPos::new(x, y, z)).collision_full()
    }
    fn block_friction(&self, _x: i32, _y: i32, _z: i32) -> f32 {
        0.6
    }
    fn fluid_state(&self, x: i32, y: i32, z: i32) -> FluidState {
        self.fluid_at(BlockPos::new(x, y, z))
    }
}

#[test]
fn fluid_registry_and_state_exact() {
    assert_eq!(Fluid::Empty.registry_id(), 0);
    assert_eq!(Fluid::Water.registry_id(), 1);
    assert_eq!(Fluid::Lava.registry_id(), 2);
    let water = Fluid::Water.properties();
    assert_eq!(water.bucket_item_id, items::WATER_BUCKET);
    assert_eq!(water.drag, 0.8);
    assert_eq!(water.explosion_resistance, 100.0);
    assert_eq!(water.fog_type, FogType::Water);
    assert!(water.use_camera_position_for_fog_detection);
    assert_eq!(water.fall_distance_multiplier, 0.0);
    assert_eq!(water.dripstone_transfer_probability, Some(0.17578125));
    assert!(water.pathfindable);
    assert!(!water.random_ticking);
    assert_eq!(Fluid::Water.get_tick_delay(), 5);
    assert_eq!(Fluid::Water.get_flow_scale(), 0.014);
    // Lava registered (physics G10, tests/g10_lava.rs).
    assert_eq!(Fluid::Lava.properties().drag, 0.5);
    assert!(Fluid::Lava.is_randomly_ticking());

    let source = FluidState::source(Fluid::Water);
    assert!(source.is_source());
    assert_eq!(source.get_amount(), 8);
    assert_eq!(source.get_legacy_level(), 0);
    assert!((source.get_own_height() - 8.0 / 9.0).abs() < 1e-6);
    for amount in 1..=7 {
        let flowing = FluidState::flowing(Fluid::Water, amount);
        assert!(!flowing.is_source());
        assert!(!flowing.is_falling());
        assert_eq!(flowing.get_legacy_level(), 8 - amount);
        assert_eq!(
            FluidState::from_legacy_level(Fluid::Water, 8 - amount),
            flowing
        );
    }
    let falling = FluidState::flowing(Fluid::Water, 8);
    assert!(falling.is_falling());
    assert_eq!(falling.get_legacy_level(), 8);
    assert_eq!(FluidState::from_legacy_level(Fluid::Water, 15), falling);
    // Height: same fluid above -> 1.0.
    assert_eq!(source.get_height(source), 1.0);
    assert_eq!(source.get_height(FluidState::empty()), 8.0 / 9.0);
    // canBeReplacedWith: water only from above by non-water.
    assert!(source.can_be_replaced_with(FluidState::empty(), Direction::Down, FluidState::empty()));
    assert!(!source.can_be_replaced_with(source, Direction::Down, FluidState::empty()));
    assert!(!source.can_be_replaced_with(
        FluidState::empty(),
        Direction::North,
        FluidState::empty()
    ));
    // Water block definition.
    let registries = BuiltInRegistries::bootstrap();
    let water_block = registries.block.by_id_value(blocks::WATER).unwrap();
    assert_eq!(blocks::WATER, 37);
    assert!(water_block.properties().replaceable);
    assert!(!water_block.properties().has_collision);
    assert!(water_block.properties().liquid);
    assert_eq!(water_block.properties().destroy_time, 100.0);
    let default = water_block.default_block_state();
    assert_eq!(default.get_fluid_state(), source);
    assert_eq!(default.get_light_dampening(), 1);
    assert!(!default.propagates_skylight_down());
    assert!(!default.is_solid());
    assert!(!default.blocks_motion_in_heightmap());
    assert!(default.washed_away_by_fluids());
    // Bucket items.
    let bucket = registries.item.by_id_value(items::BUCKET).unwrap();
    assert_eq!(items::BUCKET, 1151);
    assert_eq!(bucket.get_max_stack_size(), 16);
    let water_bucket = registries.item.by_id_value(items::WATER_BUCKET).unwrap();
    assert_eq!(items::WATER_BUCKET, 1152);
    assert_eq!(water_bucket.get_max_stack_size(), 1);
}

#[test]
fn flat_spread_seven_levels_with_tick_delay() {
    let mut world = FixtureWorld::new();
    world.floor(63, 12);
    let origin = BlockPos::new(0, 64, 0);
    world.set_water(origin, FluidState::source(Fluid::Water));
    world.schedule(origin);
    // Tick delay 5: nothing before tick 5.
    world.tick_fluids(4);
    assert!(world.fluid_at(BlockPos::new(1, 64, 0)).is_empty());
    world.tick_fluids(1);
    assert_eq!(
        world.fluid_at(BlockPos::new(1, 64, 0)),
        FluidState::flowing(Fluid::Water, 7)
    );
    // Settle: amounts 7..1 at distance 1..7, dry at 8.
    world.tick_fluids(200);
    for distance in 1..=7 {
        assert_eq!(
            world.fluid_at(BlockPos::new(distance, 64, 0)),
            FluidState::flowing(Fluid::Water, 8 - distance),
            "distance {distance}"
        );
        assert_eq!(
            world.fluid_at(BlockPos::new(0, 64, distance)),
            FluidState::flowing(Fluid::Water, 8 - distance)
        );
    }
    assert!(world.fluid_at(BlockPos::new(8, 64, 0)).is_empty());
    assert!(world.fluid_at(BlockPos::new(0, 64, 8)).is_empty());
    // Diagonal is Manhattan-limited: (4,4) amount from
    // highest neighbour chain = 8-8 -> dry or 1 via path;
    // OG spread reaches (3,4)/(4,3) amount 1, (4,4) dry.
    assert!(world.fluid_at(BlockPos::new(4, 64, 4)).is_empty());
    assert_eq!(
        world.fluid_at(BlockPos::new(3, 64, 4)),
        FluidState::flowing(Fluid::Water, 1)
    );
}

#[test]
fn waterfall_falling_and_base_spread() {
    let mut world = FixtureWorld::new();
    world.floor(60, 12);
    // Source on a pillar edge at y=65, falls to floor.
    for y in 61..=64 {
        world.set(BlockPos::new(0, y, 0), blocks::STONE);
    }
    let origin = BlockPos::new(1, 65, 0);
    world.set(BlockPos::new(1, 64, 0), blocks::STONE);
    world.set_water(origin, FluidState::source(Fluid::Water));
    world.schedule(origin);
    world.tick_fluids(300);
    // Falling column beside the pillar.
    for y in 62..=64 {
        let fluid = world.fluid_at(BlockPos::new(2, y, 0));
        assert!(
            fluid.is_falling() || fluid.is_source(),
            "y={y} fluid {fluid:?}"
        );
    }
    // Base spread on the floor (y=61) around the fall.
    assert!(!world.fluid_at(BlockPos::new(3, 61, 0)).is_empty());
    assert!(!world.fluid_at(BlockPos::new(2, 61, 1)).is_empty());
    assert!(!world.fluid_at(BlockPos::new(2, 61, -1)).is_empty());
}

#[test]
fn infinite_source_two_neighbours() {
    let mut world = FixtureWorld::new();
    world.floor(63, 6);
    // Two sources with a gap: gap becomes source
    // (below solid + 2 source neighbours + conversion).
    world.set_water(BlockPos::new(-1, 64, 0), FluidState::source(Fluid::Water));
    world.set_water(BlockPos::new(1, 64, 0), FluidState::source(Fluid::Water));
    world.set_water(
        BlockPos::new(0, 64, 0),
        FluidState::flowing(Fluid::Water, 7),
    );
    world.schedule(BlockPos::new(0, 64, 0));
    world.tick_fluids(10);
    assert!(world.fluid_at(BlockPos::new(0, 64, 0)).is_source());
    // One source only: no conversion.
    let mut world2 = FixtureWorld::new();
    world2.floor(63, 6);
    world2.set_water(BlockPos::new(-1, 64, 0), FluidState::source(Fluid::Water));
    world2.set_water(
        BlockPos::new(0, 64, 0),
        FluidState::flowing(Fluid::Water, 7),
    );
    world2.schedule(BlockPos::new(0, 64, 0));
    world2.tick_fluids(10);
    assert!(!world2.fluid_at(BlockPos::new(0, 64, 0)).is_source());
    // Two sources but air below: no conversion (falls).
    let mut world3 = FixtureWorld::new();
    world3.floor(60, 6);
    world3.set_water(BlockPos::new(-1, 64, 0), FluidState::source(Fluid::Water));
    world3.set_water(BlockPos::new(1, 64, 0), FluidState::source(Fluid::Water));
    world3.set_water(
        BlockPos::new(0, 64, 0),
        FluidState::flowing(Fluid::Water, 7),
    );
    world3.schedule(BlockPos::new(0, 64, 0));
    world3.tick_fluids(6);
    assert!(!world3.fluid_at(BlockPos::new(0, 64, 0)).is_source());
}

#[test]
fn hole_priority_slope_seeking() {
    // Source on a platform; a hole 2 blocks east. Water
    // must prefer the hole direction (slope distance)
    // over flat directions at the first spread.
    let mut world = FixtureWorld::new();
    world.floor(63, 8);
    // Raise a platform y=64 except hole column x=2,z=0
    // (hole = air at y=64 over floor... make platform
    // top y=65, hole drops to 64).
    for x in -8..=8 {
        for z in -8..=8 {
            world.set(BlockPos::new(x, 64, z), blocks::STONE);
        }
    }
    // Hole: remove platform at (2,64,0) -> below is floor
    // top 63, so (2,64,0) is a hole relative to y=65 water.
    world.blocks.remove(&BlockPos::new(2, 64, 0));
    let origin = BlockPos::new(0, 65, 0);
    world.set_water(origin, FluidState::source(Fluid::Water));
    world.schedule(origin);
    world.tick_fluids(5);
    // East (toward hole) spreads; west/north/south do not
    // on the first tick (lowest slope distance only).
    assert_eq!(
        world.fluid_at(BlockPos::new(1, 65, 0)),
        FluidState::flowing(Fluid::Water, 7)
    );
    assert!(world.fluid_at(BlockPos::new(-1, 65, 0)).is_empty());
    assert!(world.fluid_at(BlockPos::new(0, 65, 1)).is_empty());
    assert!(world.fluid_at(BlockPos::new(0, 65, -1)).is_empty());
    // Eventually falls into the hole.
    world.tick_fluids(100);
    assert!(!world.fluid_at(BlockPos::new(2, 64, 0)).is_empty());
}

#[test]
fn current_flow_vector_and_player_push() {
    let mut world = FixtureWorld::new();
    world.floor(63, 8);
    // Channel: source west, flowing east decreasing.
    world.set_water(BlockPos::new(0, 64, 0), FluidState::source(Fluid::Water));
    world.set_water(
        BlockPos::new(1, 64, 0),
        FluidState::flowing(Fluid::Water, 7),
    );
    world.set_water(
        BlockPos::new(2, 64, 0),
        FluidState::flowing(Fluid::Water, 6),
    );
    let flow = world.fluid_at(BlockPos::new(1, 64, 0)).get_flow(
        BlockPos::new(1, 64, 0),
        &|p| world.fluid_at(p),
        &|p| BlockGetter::get_block_state(&world, p).blocks_fluid_flow(),
        &|p, _| BlockGetter::get_block_state(&world, p).collision_full(),
    );
    assert!(flow.x > 0.9, "flow east: {flow:?}");
    assert!(flow.z.abs() < 0.1);
    // Player standing in the current gets pushed east.
    let mut player = LocalPlayer::new(Vec3::new(1.5, 64.0, 0.5));
    player.tick(&world);
    assert!(player.living.entity.in_water);
    assert!(
        player.living.entity.delta_movement.x > 0.0,
        "current push {:?}",
        player.living.entity.delta_movement
    );
}

#[test]
fn swim_fixtures_drag_buoyancy_jump_out() {
    // Deep pool.
    let mut world = FixtureWorld::new();
    world.floor(60, 8);
    for y in 61..=66 {
        for x in -4..=4 {
            for z in -4..=4 {
                world.set_water(BlockPos::new(x, y, z), FluidState::source(Fluid::Water));
            }
        }
    }
    // Sinking equilibrium: idle player sinks slowly,
    // vertical velocity approaches -0.003-ish band, does
    // not plummet like air gravity.
    let mut player = LocalPlayer::new(Vec3::new(0.5, 64.0, 0.5));
    for _ in 0..60 {
        player.tick(&world);
    }
    assert!(player.living.entity.in_water);
    assert!(player.living.entity.eye_in_water);
    assert!(
        player.living.entity.delta_movement.y > -0.05,
        "buoyancy sink rate {:?}",
        player.living.entity.delta_movement
    );
    // Jump in liquid: holding jump rises.
    let start_y = player.living.entity.position.y;
    player.input.key_presses.jump = true;
    for _ in 0..40 {
        player.tick(&world);
    }
    assert!(
        player.living.entity.position.y > start_y + 0.5,
        "jumpInLiquid rise {} -> {}",
        start_y,
        player.living.entity.position.y
    );
    // Shift sinks (goDownInWater).
    player.input.key_presses.jump = false;
    player.input.key_presses.shift = true;
    let start_y = player.living.entity.position.y;
    for _ in 0..40 {
        player.tick(&world);
    }
    assert!(player.living.entity.position.y < start_y - 0.5);
    // Swim sprint: sprint + forward + eye in water ->
    // swimming pose 0.6 height, faster than wading.
    let mut swimmer = LocalPlayer::new(Vec3::new(-3.5, 64.5, 0.5));
    swimmer.living.entity.set_rotation(-90.0, 0.0); // east
    swimmer.input.key_presses.forward = true;
    swimmer.input.key_presses.sprint = true;
    swimmer.input.move_vector = mcrust::net::minecraft::world::phys::vec2::Vec2::new(0.0, 1.0);
    for _ in 0..30 {
        swimmer.tick(&world);
    }
    assert!(swimmer.living.entity.swimming, "swim sprint engaged");
    assert_eq!(swimmer.living.entity.height, 0.6);
    assert_eq!(swimmer.living.entity.eye_height, 0.4);
    assert!(
        swimmer.living.entity.position.x > -3.5 + 1.0,
        "swim speed {}",
        swimmer.living.entity.position.x
    );
    // Fall distance wiped in water.
    let mut faller = LocalPlayer::new(Vec3::new(0.5, 70.0, 0.5));
    faller.living.entity.fall_distance = 10.0;
    for _ in 0..30 {
        faller.tick(&world);
    }
    assert_eq!(faller.living.entity.fall_distance, 0.0);
    assert_eq!(faller.living.get_health(), 20.0);
}

#[test]
fn drowning_air_300_damage_and_refill() {
    let mut world = FixtureWorld::new();
    world.floor(60, 8);
    for y in 61..=66 {
        for x in -4..=4 {
            for z in -4..=4 {
                world.set_water(BlockPos::new(x, y, z), FluidState::source(Fluid::Water));
            }
        }
    }
    let mut player = LocalPlayer::new(Vec3::new(0.5, 62.0, 0.5));
    assert_eq!(player.living.entity.air_supply, 300);
    for _ in 0..100 {
        player.tick(&world);
    }
    assert_eq!(player.living.entity.air_supply, 200);
    // Refill +4/tick out of water.
    player.living.entity.set_pos(Vec3::new(0.5, 70.0, 0.5));
    player.living.entity.set_delta_movement(Vec3::ZERO);
    // Land on a platform above the pool.
    world.floor(69, 2);
    player.living.entity.set_pos(Vec3::new(0.5, 70.0, 0.5));
    for _ in 0..10 {
        player.tick(&world);
    }
    assert_eq!(player.living.entity.air_supply, 240);
    // Drown: air to -20 -> 2 damage, air reset 0.
    player.living.entity.set_pos(Vec3::new(0.5, 62.0, 0.5));
    player.living.entity.air_supply = 0;
    let health_before = player.living.get_health();
    for _ in 0..25 {
        player.tick(&world);
    }
    assert!(
        player.living.get_health() <= health_before - 2.0,
        "drowning damage {} -> {}",
        health_before,
        player.living.get_health()
    );
    // Water vision ramps while submerged.
    assert!(player.water_vision_time > 0);
}

#[test]
fn bucket_pick_place_and_waterlogged() {
    let mut world = FixtureWorld::new();
    world.floor(63, 8);
    world.set_water(BlockPos::new(0, 64, 2), FluidState::source(Fluid::Water));
    let mut player = LocalPlayer::new(Vec3::new(0.5, 64.0, 0.5));
    player
        .inventory
        .set_item(0, ItemStack::new(items::BUCKET, 1));
    player.inventory.set_selected_slot(0);
    let mut mode = MultiPlayerGameMode::new();
    let eye = player.entity().get_eye_position();
    mode.set_pick_context(eye, 0.0, 20.0); // look south/down
    let hit = mode.pick(&world, eye, 0.0, 20.0);
    assert!(mode.use_bucket(&mut world, &mut player, &hit), "pickup");
    assert!(world.fluid_at(BlockPos::new(0, 64, 2)).is_empty());
    assert_eq!(
        player.inventory.get_selected_item().get_item_id(),
        items::WATER_BUCKET
    );
    // Place it back against the floor south.
    let hit2 = mode.pick(&world, eye, 0.0, 45.0);
    assert!(!hit2.is_miss());
    assert!(mode.use_bucket(&mut world, &mut player, &hit2), "place");
    assert_eq!(
        player.inventory.get_selected_item().get_item_id(),
        items::BUCKET
    );
    // Some source exists near the placement.
    let sources = world
        .blocks
        .values()
        .filter(|s| s.get_fluid_state().is_source())
        .count();
    assert_eq!(sources, 1);
    // Waterlogged leaves: bucket into leaves, pickup out.
    world.set(BlockPos::new(2, 64, 0), blocks::OAK_LEAVES);
    player
        .inventory
        .set_item(0, ItemStack::new(items::WATER_BUCKET, 1));
    let leaves_hit = mode.pick(&world, eye, -90.0, 25.0);
    assert!(!leaves_hit.is_miss());
    assert_eq!(leaves_hit.get_block_pos(), BlockPos::new(2, 64, 0));
    assert!(mode.use_bucket(&mut world, &mut player, &leaves_hit));
    assert!(
        world
            .fluid_at(BlockPos::new(2, 64, 0))
            .is_source_of_type(Fluid::Water),
        "leaves waterlogged"
    );
    // Glass is NOT waterloggable.
    let glass = world
        .registries
        .block
        .by_id_value(blocks::GLASS)
        .unwrap()
        .default_block_state();
    assert!(!glass.is_liquid_container());
    assert!(glass.get_fluid_state().is_empty());
    // Leaves placement into source water starts waterlogged
    // (get_placement_state covered via block_item).
    let state = mcrust::net::minecraft::world::item::block_item::get_placement_state(
        &world.registries,
        blocks::OAK_LEAVES,
        Direction::Up,
        BlockPos::new(2, 64, 0),
        &|p| BlockGetter::get_block_state(&world, p),
    )
    .unwrap();
    assert!(state.get_fluid_state().is_source_of_type(Fluid::Water));
}

#[test]
fn sand_falls_into_water() {
    // Undermine column: sand x2 on dirt over water pool;
    // break support, column sinks through water, lands
    // replacing water on pool floor (OG FallingBlock).
    let mut world = FixtureWorld::new();
    world.floor(60, 8);
    world.set_water(BlockPos::new(0, 61, 0), FluidState::source(Fluid::Water));
    world.set_water(BlockPos::new(0, 62, 0), FluidState::source(Fluid::Water));
    world.set(BlockPos::new(0, 63, 0), blocks::DIRT);
    world.set(BlockPos::new(0, 64, 0), blocks::SAND);
    world.set(BlockPos::new(0, 65, 0), blocks::SAND);
    let mut player = LocalPlayer::new(Vec3::new(-3.5, 63.0, 0.5));
    player.grant_starter_loadout();
    let mut mode = MultiPlayerGameMode::new();
    let eye = Vec3::new(-3.5, 64.62, 0.5);
    for _ in 0..200 {
        let hit = mode.pick(&world, eye, -90.0, 18.0);
        mode.tick_interaction(&mut world, &mut player, &hit, true, false);
    }
    let id = |y: i32| BlockGetter::get_block_state(&world, BlockPos::new(0, y, 0)).get_block_id();
    assert_eq!(id(61), blocks::SAND, "sand landed pool floor");
    assert_eq!(id(62), blocks::SAND, "column stacked");
    assert_eq!(id(64), blocks::AIR);
    assert_eq!(id(65), blocks::AIR);
}

#[test]
fn save_load_fluid_states_round_trip() {
    use mcrust::platform::save::{block_state_from_tag, block_state_tag};
    let registries = Rc::new(BuiltInRegistries::bootstrap());
    let water = registries.block_by_name("water").unwrap();
    for level in [0, 1, 3, 7, 8, 15] {
        let state = water.set_value(
            &water.default_block_state(),
            "level",
            PropertyValue::Integer(level),
        );
        let tag = block_state_tag(&state, &registries);
        let back = block_state_from_tag(&tag, &registries).unwrap();
        assert_eq!(back, state, "level {level}");
        assert_eq!(back.get_fluid_state(), state.get_fluid_state());
    }
    let leaves = registries.block_by_name("oak_leaves").unwrap();
    let state = leaves.set_value(
        &leaves.default_block_state(),
        "waterlogged",
        PropertyValue::Boolean(true),
    );
    let tag = block_state_tag(&state, &registries);
    let back = block_state_from_tag(&tag, &registries).unwrap();
    assert_eq!(back, state);
    assert!(back.get_fluid_state().is_source_of_type(Fluid::Water));
}

#[test]
fn underwater_light_dampening_decay() {
    // Water dampening 1: sky light decays 1 per block
    // underwater (light engine opacity max(1, dampening)).
    let registries = BuiltInRegistries::bootstrap();
    let water = registries.block_by_name("water").unwrap();
    assert_eq!(water.default_block_state().get_light_dampening(), 1);
    assert_eq!(water.get_light_dampening(), 1);
}

#[test]
fn ocean_chunk_places_real_water() {
    // Seed 42 chunk (-2,0) contains the river/ocean west
    // of spawn (spawn -32,71,0; water surface y=63).
    let world = overworld(42);
    let (chunk, report) = world.generate_full(ChunkPos::new(-2, 0));
    assert!(
        report.fill.water_placed > 0,
        "water placed {}",
        report.fill.water_placed
    );
    // G10: lava places for real deep below (aquifer/
    // global level -54); this surface chunk may or may
    // not contain deep lava, counted either way.
    let mut water_count = 0usize;
    let mut lava_count = 0usize;
    for x in 0..16 {
        for z in 0..16 {
            for y in -64..320 {
                let id = chunk.get_block_state_xyz(-32 + x, y, z).get_block_id();
                if id == blocks::WATER {
                    water_count += 1;
                }
                if id == 38 {
                    lava_count += 1;
                }
            }
        }
    }
    assert!(water_count > 0, "ocean/river water blocks {water_count}");
    let _ = lava_count; // deep-lava count asserted in g10 tests
                        // Sea level: highest water in chunk at y=63.
    let mut top_water = i32::MIN;
    for x in 0..16 {
        for z in 0..16 {
            for y in -64..320 {
                if chunk.get_block_state_xyz(-32 + x, y, z).get_block_id() == blocks::WATER {
                    top_water = top_water.max(y);
                }
            }
        }
    }
    // Sea level 63: top water block y=62, surface at 63.
    assert_eq!(top_water, 62, "sea level 63 surface");
}

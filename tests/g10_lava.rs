//! G10 lava tests: overworld slow-lava parameters
//! (tick delay 30, drop-off 2, slope-find 2), flat spread
//! levels 6/4/2, no infinite source, hole priority,
//! spread-delay x4 quirk, formation fixtures (source +
//! water -> obsidian, flowing + water -> cobblestone,
//! lava above water -> stone, water above lava ->
//! obsidian, below-only water does not convert),
//! canBeReplacedWith cutoff, lava bucket pick/place,
//! player lava damage/fire ticks/extinguish, drag/
//! buoyancy travel, current push, in-lava fog values,
//! emission-15 cave light, obsidian properties/loot/
//! creative placement/icon, save/load lava states + Fire,
//! worldgen deep lava (aquifer/global below -54, springs/
//! lakes no longer omitted). Fixtures hand-derived from
//! decompiled OG (tools/evidence_g10.py), not a Java
//! oracle. Concrete powder is not in the starter palette
//! (no concrete_powder definition), so its water
//! solidification interaction is absent, stated.
mod c3b_common;

use std::collections::HashMap;
use std::rc::Rc;

use c3b_common::overworld;
use mcrust::net::minecraft::client::gui::screens::inventory::inventory_screen::{
    item_icon, item_icon_kind, ItemIcon,
};
use mcrust::net::minecraft::client::multiplayer::multi_player_game_mode::{
    starter_drop, InteractionWorld, MultiPlayerGameMode,
};
use mcrust::net::minecraft::client::player::local_player::LocalPlayer;
use mcrust::net::minecraft::client::renderer::fog::environment::lava_fog_environment::{
    LavaFogEnvironment, LAVA_FOG_COLOR, LAVA_FOG_END, LAVA_FOG_START,
};
use mcrust::net::minecraft::client::renderer::fog::fog_data::FogData;
use mcrust::net::minecraft::core::block_pos::BlockPos;
use mcrust::net::minecraft::core::direction::Direction;
use mcrust::net::minecraft::core::registries::built_in_registries::BuiltInRegistries;
use mcrust::net::minecraft::world::entity::entity::CollisionWorld;
use mcrust::net::minecraft::world::item::creative_mode_tabs;
use mcrust::net::minecraft::world::item::item_stack::ItemStack;
use mcrust::net::minecraft::world::item::items;
use mcrust::net::minecraft::world::level::block::blocks;
use mcrust::net::minecraft::world::level::block::liquid_block;
use mcrust::net::minecraft::world::level::block::state::block_state::BlockState;
use mcrust::net::minecraft::world::level::block::state::properties::property::PropertyValue;
use mcrust::net::minecraft::world::level::block_getter::BlockGetter;
use mcrust::net::minecraft::world::level::chunk_pos::ChunkPos;
use mcrust::net::minecraft::world::level::material::flowing_fluid::{self, FluidWorld};
use mcrust::net::minecraft::world::level::material::fluid::{Fluid, FogType};
use mcrust::net::minecraft::world::level::material::fluid_state::FluidState;
use mcrust::net::minecraft::world::level::material::lava_fluid;
use mcrust::net::minecraft::world::phys::vec3::Vec3;

struct FixtureWorld {
    registries: Rc<BuiltInRegistries>,
    blocks: HashMap<BlockPos, BlockState>,
    air: BlockState,
    scheduled: Vec<(BlockPos, i32)>,
    time: i64,
    /// getSpreadDelay RNG stub: nextInt(4) return value.
    spread_random: i32,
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
            spread_random: 0,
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
    /// Raw fluid placement without neighbour conversion
    /// (worldgen-style adjacency setup).
    fn set_fluid_raw(&mut self, pos: BlockPos, fluid: FluidState) {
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
    fn block_id_at(&self, pos: BlockPos) -> i32 {
        BlockGetter::get_block_state(self, pos).get_block_id()
    }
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
        self.schedule(pos);
        for dir in Direction::VALUES {
            self.schedule(pos.relative(dir));
        }
        liquid_block::check_fluid_interactions(self, pos);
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
    fn air_state(&self) -> BlockState {
        self.air.clone()
    }
    fn waterlogged_state(&self, state: &BlockState) -> Option<BlockState> {
        let block = self.registries.block.by_id_value(state.get_block_id())?;
        Some(block.set_value(state, "waterlogged", PropertyValue::Boolean(true)))
    }
    fn named_block_state(&self, name: &str) -> Option<BlockState> {
        self.registries
            .block_by_name(name)
            .map(|b| b.default_block_state())
    }
    fn fluid_random_next_int(&mut self, _bound: i32) -> i32 {
        self.spread_random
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
fn lava_parameters_and_block_definition_exact() {
    // Overworld slow lava (fast_lava absent/false).
    assert_eq!(Fluid::Lava.get_tick_delay(), 30);
    assert_eq!(lava_fluid::DROP_OFF, 2);
    assert_eq!(lava_fluid::SLOPE_FIND_DISTANCE, 2);
    assert_eq!(Fluid::Lava.get_flow_scale(), 0.0023333333333333335);
    assert_eq!(lava_fluid::LIGHT_EMISSION, 15);
    assert_eq!(lava_fluid::MIN_LEVEL_CUTOFF, 0.44444445);
    let props = Fluid::Lava.properties();
    assert_eq!(props.bucket_item_id, items::LAVA_BUCKET);
    assert_eq!(props.drag, 0.5);
    assert_eq!(props.fog_type, FogType::Lava);
    assert!(!props.use_camera_position_for_fog_detection);
    assert_eq!(props.fall_distance_multiplier, 0.5);
    assert_eq!(props.dripstone_transfer_probability, Some(0.05859375));
    assert!(!props.pathfindable);
    assert!(props.random_ticking);

    let registries = BuiltInRegistries::bootstrap();
    assert_eq!(blocks::LAVA, 38);
    let lava = registries.block.by_id_value(blocks::LAVA).unwrap();
    assert!(lava.properties().replaceable);
    assert!(!lava.properties().has_collision);
    assert!(lava.properties().liquid);
    assert!(lava.properties().is_randomly_ticking);
    assert_eq!(lava.properties().destroy_time, 100.0);
    assert_eq!(lava.properties().light_emission, 15);
    let default = lava.default_block_state();
    assert_eq!(default.get_fluid_state(), FluidState::source(Fluid::Lava));
    assert_eq!(default.get_light_emission(), 15);
    assert_eq!(default.get_light_dampening(), 1);
    assert!(!default.propagates_skylight_down());
    assert!(!default.is_solid());
    assert!(!default.blocks_motion_in_heightmap());
    assert!(default.washed_away_by_fluids());
    assert!(default.is_randomly_ticking());
    assert!(default.fluid_is_randomly_ticking());
    // Flowing/falling legacy levels round-trip.
    for level in [0, 2, 4, 6, 8, 15] {
        let state = lava.set_value(
            &lava.default_block_state(),
            "level",
            PropertyValue::Integer(level),
        );
        assert_eq!(state.get_fluid_state().get_legacy_level(), level.min(8));
        assert!(state.get_fluid_state().is(Fluid::Lava));
    }
    // Bucket item.
    assert_eq!(items::LAVA_BUCKET, 1153);
    let lava_bucket = registries.item.by_id_value(items::LAVA_BUCKET).unwrap();
    assert_eq!(lava_bucket.get_max_stack_size(), 1);
}

#[test]
fn obsidian_definition_loot_creative_icon() {
    let registries = BuiltInRegistries::bootstrap();
    assert_eq!(blocks::OBSIDIAN, 237);
    assert_eq!(items::OBSIDIAN, 406);
    let obsidian = registries.block.by_id_value(blocks::OBSIDIAN).unwrap();
    assert_eq!(obsidian.properties().destroy_time, 50.0);
    assert_eq!(obsidian.properties().explosion_resistance, 1200.0);
    assert!(obsidian.properties().requires_correct_tool_for_drops);
    assert_eq!(
        obsidian.properties().push_reaction,
        mcrust::net::minecraft::world::level::material::push_reaction::PushReaction::Immoveable
    );
    assert!(obsidian.get_loot_table().is_some());
    assert!(obsidian.default_block_state().is_solid());
    assert_eq!(obsidian.default_block_state().get_light_dampening(), 15);
    // Loot: itself with correct tool (diamond pickaxe,
    // not a starter item), nothing by hand.
    assert_eq!(starter_drop(blocks::OBSIDIAN, true), Some(items::OBSIDIAN));
    assert_eq!(starter_drop(blocks::OBSIDIAN, false), None);
    // Destroy progress by hand: 1 / 50 / 100 per tick.
    assert_eq!(
        obsidian.get_destroy_progress(1.0, false),
        1.0 / 50.0 / 100.0
    );
    // Creative: natural tab obsidian after stone; tools
    // tab bucket, water_bucket, lava_bucket OG order.
    let natural = creative_mode_tabs::all_tabs()[creative_mode_tabs::NATURAL_BLOCKS].display_items;
    let stone_at = natural.iter().position(|id| *id == items::STONE).unwrap();
    assert_eq!(natural[stone_at + 1], items::OBSIDIAN);
    let tools =
        creative_mode_tabs::all_tabs()[creative_mode_tabs::TOOLS_AND_UTILITIES].display_items;
    assert_eq!(
        tools,
        &[items::BUCKET, items::WATER_BUCKET, items::LAVA_BUCKET]
    );
    // Icons: obsidian isometric cube_all no tint; lava
    // bucket flat generated sprite.
    match item_icon_kind(items::OBSIDIAN) {
        Some(ItemIcon::Block {
            top,
            side,
            overlay,
            tint,
            tint_side,
            see_through,
            right: _,
        }) => {
            assert!(!see_through);
            assert_eq!(top, "block/obsidian");
            assert_eq!(side, "block/obsidian");
            assert_eq!(overlay, None);
            assert_eq!(tint, [1.0, 1.0, 1.0]);
            assert!(!tint_side);
        }
        other => panic!("obsidian icon {other:?}"),
    }
    assert_eq!(
        item_icon_kind(items::LAVA_BUCKET),
        Some(ItemIcon::Flat("item/lava_bucket"))
    );
    assert_eq!(item_icon(items::OBSIDIAN), Some("block/obsidian"));
    assert_eq!(item_icon(items::LAVA_BUCKET), Some("item/lava_bucket"));
}

#[test]
fn flat_spread_levels_6_4_2_with_tick_delay_30() {
    let mut world = FixtureWorld::new();
    world.floor(63, 12);
    let origin = BlockPos::new(0, 64, 0);
    world.set_fluid_raw(origin, FluidState::source(Fluid::Lava));
    world.schedule(origin);
    // Tick delay 30: nothing before tick 30.
    world.tick_fluids(29);
    assert!(world.fluid_at(BlockPos::new(1, 64, 0)).is_empty());
    world.tick_fluids(1);
    assert_eq!(
        world.fluid_at(BlockPos::new(1, 64, 0)),
        FluidState::flowing(Fluid::Lava, 6)
    );
    // Settle: drop-off 2 -> amounts 6, 4, 2; dry at 4.
    world.tick_fluids(600);
    for (distance, amount) in [(1, 6), (2, 4), (3, 2)] {
        assert_eq!(
            world.fluid_at(BlockPos::new(distance, 64, 0)),
            FluidState::flowing(Fluid::Lava, amount),
            "distance {distance}"
        );
        assert_eq!(
            world.fluid_at(BlockPos::new(0, 64, distance)),
            FluidState::flowing(Fluid::Lava, amount)
        );
    }
    assert!(world.fluid_at(BlockPos::new(4, 64, 0)).is_empty());
    assert!(world.fluid_at(BlockPos::new(0, 64, 4)).is_empty());
}

#[test]
fn no_infinite_lava_source() {
    // lava_source_conversion default false: two source
    // neighbours never convert the gap (water would).
    let mut world = FixtureWorld::new();
    world.floor(63, 6);
    world.set_fluid_raw(BlockPos::new(-1, 64, 0), FluidState::source(Fluid::Lava));
    world.set_fluid_raw(BlockPos::new(1, 64, 0), FluidState::source(Fluid::Lava));
    world.set_fluid_raw(BlockPos::new(0, 64, 0), FluidState::flowing(Fluid::Lava, 6));
    world.schedule(BlockPos::new(0, 64, 0));
    world.tick_fluids(120);
    assert!(!world.fluid_at(BlockPos::new(0, 64, 0)).is_source());
    assert_eq!(
        world.fluid_at(BlockPos::new(0, 64, 0)),
        FluidState::flowing(Fluid::Lava, 6)
    );
}

#[test]
fn hole_priority_slope_distance_2() {
    // Hole 2 blocks east: slope-find 2 still prefers the
    // hole direction on the first spread.
    let mut world = FixtureWorld::new();
    world.floor(63, 8);
    for x in -8..=8 {
        for z in -8..=8 {
            world.set(BlockPos::new(x, 64, z), blocks::STONE);
        }
    }
    world.blocks.remove(&BlockPos::new(2, 64, 0));
    let origin = BlockPos::new(0, 65, 0);
    world.set_fluid_raw(origin, FluidState::source(Fluid::Lava));
    world.schedule(origin);
    world.tick_fluids(30);
    assert_eq!(
        world.fluid_at(BlockPos::new(1, 65, 0)),
        FluidState::flowing(Fluid::Lava, 6)
    );
    assert!(world.fluid_at(BlockPos::new(-1, 65, 0)).is_empty());
    assert!(world.fluid_at(BlockPos::new(0, 65, 1)).is_empty());
    assert!(world.fluid_at(BlockPos::new(0, 65, -1)).is_empty());
    world.tick_fluids(300);
    assert!(!world.fluid_at(BlockPos::new(2, 64, 0)).is_empty());
}

#[test]
fn spread_delay_times_four_quirk() {
    // Non-falling lava whose height increases reschedules
    // at 4*30=120 when random.nextInt(4) != 0, else 30.
    for (random, expected_due) in [(1, 120), (0, 30)] {
        let mut world = FixtureWorld::new();
        world.spread_random = random;
        world.floor(63, 6);
        // Source west; flowing 2 at origin recomputes to 6
        // (height increase) on its tick.
        world.set_fluid_raw(BlockPos::new(-1, 64, 0), FluidState::source(Fluid::Lava));
        world.set_fluid_raw(BlockPos::new(0, 64, 0), FluidState::flowing(Fluid::Lava, 2));
        world.schedule(BlockPos::new(0, 64, 0));
        world.tick_fluids(30);
        assert_eq!(
            world.fluid_at(BlockPos::new(0, 64, 0)),
            FluidState::flowing(Fluid::Lava, 6)
        );
        let dues: Vec<i32> = world
            .scheduled
            .iter()
            .filter(|(pos, _)| *pos == BlockPos::new(0, 64, 0))
            .map(|(_, due)| *due)
            .collect();
        assert!(
            dues.contains(&(30 + expected_due)),
            "random {random} dues {dues:?}"
        );
    }
}

#[test]
fn formation_source_water_obsidian_flowing_cobblestone() {
    // Source lava beside water -> obsidian (conversion on
    // the edit that creates the adjacency).
    let mut world = FixtureWorld::new();
    world.floor(63, 6);
    world.set_fluid_raw(BlockPos::new(0, 64, 0), FluidState::source(Fluid::Lava));
    let water = world
        .legacy_block_state(FluidState::source(Fluid::Water))
        .unwrap();
    InteractionWorld::set_block_state(&mut world, BlockPos::new(1, 64, 0), water);
    assert_eq!(world.block_id_at(BlockPos::new(0, 64, 0)), blocks::OBSIDIAN);
    // Water itself is untouched.
    assert!(world
        .fluid_at(BlockPos::new(1, 64, 0))
        .is_source_of_type(Fluid::Water));

    // Flowing lava beside water -> cobblestone.
    let mut world = FixtureWorld::new();
    world.floor(63, 6);
    world.set_fluid_raw(BlockPos::new(0, 64, 0), FluidState::flowing(Fluid::Lava, 6));
    let water = world
        .legacy_block_state(FluidState::source(Fluid::Water))
        .unwrap();
    InteractionWorld::set_block_state(&mut world, BlockPos::new(0, 64, 1), water);
    assert_eq!(
        world.block_id_at(BlockPos::new(0, 64, 0)),
        blocks::COBBLESTONE
    );

    // Water above lava source -> obsidian (UP is checked).
    let mut world = FixtureWorld::new();
    world.floor(63, 6);
    world.set_fluid_raw(BlockPos::new(0, 64, 0), FluidState::source(Fluid::Lava));
    let water = world
        .legacy_block_state(FluidState::source(Fluid::Water))
        .unwrap();
    InteractionWorld::set_block_state(&mut world, BlockPos::new(0, 65, 0), water);
    assert_eq!(world.block_id_at(BlockPos::new(0, 64, 0)), blocks::OBSIDIAN);

    // Water only BELOW lava: below is never checked, so
    // no conversion from shouldSpreadLiquid.
    let mut world = FixtureWorld::new();
    world.set_fluid_raw(BlockPos::new(0, 63, 0), FluidState::source(Fluid::Water));
    let lava = world
        .legacy_block_state(FluidState::source(Fluid::Lava))
        .unwrap();
    InteractionWorld::set_block_state(&mut world, BlockPos::new(0, 64, 0), lava);
    assert_eq!(world.block_id_at(BlockPos::new(0, 64, 0)), blocks::LAVA);
}

#[test]
fn lava_above_water_flows_down_to_stone() {
    // Lava source over a water pool: spread DOWN into
    // water converts the water block to stone; the lava
    // source itself does not convert (water is below).
    let mut world = FixtureWorld::new();
    world.floor(60, 8);
    for x in -2..=2 {
        for z in -2..=2 {
            world.set_fluid_raw(BlockPos::new(x, 61, z), FluidState::source(Fluid::Water));
        }
    }
    let origin = BlockPos::new(0, 62, 0);
    world.set_fluid_raw(origin, FluidState::source(Fluid::Lava));
    world.schedule(origin);
    world.tick_fluids(30);
    assert_eq!(world.block_id_at(BlockPos::new(0, 61, 0)), blocks::STONE);
    assert!(world.fluid_at(origin).is_source_of_type(Fluid::Lava));
    // Neighbouring pool water remains water.
    assert!(world
        .fluid_at(BlockPos::new(2, 61, 2))
        .is_source_of_type(Fluid::Water));
}

#[test]
fn can_be_replaced_with_cutoff() {
    let water = FluidState::source(Fluid::Water);
    let empty = FluidState::empty();
    // Amount 4: height 4/9 = 0.44444 >= cutoff.
    assert!(FluidState::flowing(Fluid::Lava, 4).can_be_replaced_with(
        water,
        Direction::East,
        empty
    ));
    // Amount 2: 2/9 below cutoff.
    assert!(!FluidState::flowing(Fluid::Lava, 2).can_be_replaced_with(
        water,
        Direction::East,
        empty
    ));
    // Same fluid above: height 1.0, replaceable.
    assert!(FluidState::flowing(Fluid::Lava, 2).can_be_replaced_with(
        water,
        Direction::East,
        FluidState::source(Fluid::Lava)
    ));
    // Only by water.
    assert!(!FluidState::source(Fluid::Lava).can_be_replaced_with(empty, Direction::Down, empty));
    assert!(!FluidState::source(Fluid::Lava).can_be_replaced_with(
        FluidState::source(Fluid::Lava),
        Direction::Down,
        empty
    ));
}

#[test]
fn lava_bucket_pick_place_and_obsidian_formation() {
    let mut world = FixtureWorld::new();
    world.floor(63, 8);
    world.set_fluid_raw(BlockPos::new(0, 64, 2), FluidState::source(Fluid::Lava));
    let mut player = LocalPlayer::new(Vec3::new(0.5, 64.0, 0.5));
    player
        .inventory
        .set_item(0, ItemStack::new(items::BUCKET, 1));
    player.inventory.set_selected_slot(0);
    let mut mode = MultiPlayerGameMode::new();
    let eye = player.entity().get_eye_position();
    mode.set_pick_context(eye, 0.0, 20.0);
    let hit = mode.pick(&world, eye, 0.0, 20.0);
    assert!(
        mode.use_bucket(&mut world, &mut player, &hit),
        "pickup lava"
    );
    assert!(world.fluid_at(BlockPos::new(0, 64, 2)).is_empty());
    assert_eq!(
        player.inventory.get_selected_item().get_item_id(),
        items::LAVA_BUCKET
    );
    // Place it back against the floor south.
    let hit2 = mode.pick(&world, eye, 0.0, 45.0);
    assert!(!hit2.is_miss());
    assert!(
        mode.use_bucket(&mut world, &mut player, &hit2),
        "place lava"
    );
    assert_eq!(
        player.inventory.get_selected_item().get_item_id(),
        items::BUCKET
    );
    let sources = world
        .blocks
        .values()
        .filter(|s| s.get_fluid_state().is_source_of_type(Fluid::Lava))
        .count();
    assert_eq!(sources, 1);
    // Placing lava beside water: source converts to
    // obsidian immediately (shouldSpreadLiquid).
    let mut world2 = FixtureWorld::new();
    world2.floor(63, 8);
    world2.set_fluid_raw(BlockPos::new(1, 64, 2), FluidState::source(Fluid::Water));
    let mut player2 = LocalPlayer::new(Vec3::new(0.5, 64.0, 0.5));
    player2
        .inventory
        .set_item(0, ItemStack::new(items::LAVA_BUCKET, 1));
    player2.inventory.set_selected_slot(0);
    let mut mode2 = MultiPlayerGameMode::new();
    let eye2 = player2.entity().get_eye_position();
    mode2.set_pick_context(eye2, 0.0, 20.0);
    let hit3 = mode2.pick(&world2, eye2, 0.0, 35.0);
    assert!(
        mode2.use_bucket(&mut world2, &mut player2, &hit3),
        "place by water"
    );
    let obsidian = world2
        .blocks
        .values()
        .filter(|s| s.get_block_id() == blocks::OBSIDIAN)
        .count();
    assert_eq!(obsidian, 1, "lava source beside water -> obsidian");
}

fn lava_pool_world() -> FixtureWorld {
    let mut world = FixtureWorld::new();
    world.floor(60, 8);
    for y in 61..=66 {
        for x in -4..=4 {
            for z in -4..=4 {
                world.set_fluid_raw(BlockPos::new(x, y, z), FluidState::source(Fluid::Lava));
            }
        }
    }
    world
}

#[test]
fn player_lava_damage_fire_ticks_and_extinguish() {
    let world = lava_pool_world();
    let mut player = LocalPlayer::new(Vec3::new(0.5, 62.0, 0.5));
    // Disable natural regen so health asserts are exact.
    player.food_data.set_food_level(10);
    // First tick in lava: ignite 300 -> 299 after the
    // fire decrement, lavaHurt 4.0 lands.
    player.tick(&world);
    assert!(player.living.entity.in_lava);
    assert!(player.living.entity.eye_in_lava);
    assert_eq!(player.living.entity.remaining_fire_ticks, 299);
    assert_eq!(player.living.get_health(), 16.0);
    // Damage cooldown: no further lava damage for the
    // next 9 ticks, then the next 4.0 lands.
    for _ in 0..9 {
        player.tick(&world);
    }
    assert_eq!(player.living.get_health(), 16.0);
    player.tick(&world);
    assert_eq!(player.living.get_health(), 12.0);
    // Leave the lava: fire keeps burning (300 set every
    // tick in lava, 299 on exit), onFire 1.0 lands when
    // remaining % 20 == 0 (at 280, the 20th tick after
    // exit: 299 checked first, decremented each tick),
    // never while still in lava.
    let mut dry = FixtureWorld::new();
    dry.floor(69, 4);
    player.living.entity.set_pos(Vec3::new(0.5, 70.0, 0.5));
    player.living.entity.set_delta_movement(Vec3::ZERO);
    for _ in 0..19 {
        player.tick(&dry);
    }
    assert_eq!(player.living.get_health(), 12.0);
    player.tick(&dry);
    assert_eq!(player.living.get_health(), 11.0);
    // Entering water extinguishes immediately.
    let mut pool = FixtureWorld::new();
    pool.floor(60, 8);
    for y in 61..=66 {
        for x in -4..=4 {
            for z in -4..=4 {
                pool.set_fluid_raw(BlockPos::new(x, y, z), FluidState::source(Fluid::Water));
            }
        }
    }
    player.living.entity.set_pos(Vec3::new(0.5, 62.0, 0.5));
    player.tick(&pool);
    assert_eq!(player.living.entity.remaining_fire_ticks, 0);
    assert!(!player.living.entity.is_on_fire());
    let health = player.living.get_health();
    for _ in 0..40 {
        player.tick(&pool);
    }
    assert_eq!(player.living.get_health(), health);
}

#[test]
fn player_lava_drag_buoyancy_and_current() {
    let world = lava_pool_world();
    // Idle player sinks slowly (drag 0.5 + gravity/4),
    // far slower than air gravity, no swim pose.
    let mut player = LocalPlayer::new(Vec3::new(0.5, 64.0, 0.5));
    for _ in 0..60 {
        player.tick(&world);
    }
    assert!(player.living.entity.in_lava);
    assert!(!player.living.entity.swimming);
    assert!(
        player.living.entity.delta_movement.y > -0.1,
        "lava sink rate {:?}",
        player.living.entity.delta_movement
    );
    assert!(player.living.entity.position.y > 61.0);
    // Jump in liquid rises in lava too (+0.04).
    let start_y = player.living.entity.position.y;
    player.input.key_presses.jump = true;
    for _ in 0..40 {
        player.tick(&world);
    }
    assert!(
        player.living.entity.position.y > start_y,
        "jumpInLiquid in lava {} -> {}",
        start_y,
        player.living.entity.position.y
    );
    // Current: flowing lava pushes with the slow scale
    // (weaker than water's 0.014 but non-zero east).
    let mut channel = FixtureWorld::new();
    channel.floor(63, 8);
    channel.set_fluid_raw(BlockPos::new(0, 64, 0), FluidState::source(Fluid::Lava));
    channel.set_fluid_raw(BlockPos::new(1, 64, 0), FluidState::flowing(Fluid::Lava, 6));
    channel.set_fluid_raw(BlockPos::new(2, 64, 0), FluidState::flowing(Fluid::Lava, 4));
    let mut pushed = LocalPlayer::new(Vec3::new(1.5, 64.0, 0.5));
    pushed.tick(&channel);
    assert!(pushed.living.entity.in_lava);
    assert!(
        pushed.living.entity.delta_movement.x > 0.0,
        "lava current push {:?}",
        pushed.living.entity.delta_movement
    );
    // Fall distance multiplier 0.5 in lava.
    let mut faller = LocalPlayer::new(Vec3::new(0.5, 64.0, 0.5));
    faller.living.entity.fall_distance = 10.0;
    faller.tick(&world);
    assert_eq!(faller.living.entity.fall_distance, 10.0);
}

#[test]
fn in_lava_fog_values() {
    let mut fog = FogData::default();
    LavaFogEnvironment.setup_fog(&mut fog, false, 48.0);
    assert_eq!(fog.environmental_start, LAVA_FOG_START);
    assert_eq!(fog.environmental_start, 0.25);
    assert_eq!(fog.environmental_end, LAVA_FOG_END);
    assert_eq!(fog.environmental_end, 1.0);
    assert_eq!(fog.sky_end, 1.0);
    assert_eq!(fog.cloud_end, 1.0);
    assert_eq!(
        fog.color,
        [LAVA_FOG_COLOR[0], LAVA_FOG_COLOR[1], LAVA_FOG_COLOR[2], 1.0]
    );
    assert_eq!(LAVA_FOG_COLOR[0], 0x99 as f32 / 255.0);
    assert_eq!(LAVA_FOG_COLOR[1], 0x19 as f32 / 255.0);
    assert_eq!(LAVA_FOG_COLOR[2], 0.0);
    // Spectator: -8 .. renderDistance*0.5.
    LavaFogEnvironment.setup_fog(&mut fog, true, 48.0);
    assert_eq!(fog.environmental_start, -8.0);
    assert_eq!(fog.environmental_end, 24.0);
}

#[test]
fn lava_emission_15_lights_cave() {
    use mcrust::net::minecraft::world::level::chunk::level_chunk::LevelChunk;
    use mcrust::net::minecraft::world::level::chunk::light_chunk_getter::LightChunks;
    use mcrust::net::minecraft::world::level::chunk::paletted_container_factory::PalettedContainerFactory;
    use mcrust::net::minecraft::world::level::level_height_accessor::LevelHeightAccessorImpl;
    use mcrust::net::minecraft::world::level::light_layer::LightLayer;
    use mcrust::net::minecraft::world::level::lighting::level_light_engine::LevelLightEngine;

    let registries = BuiltInRegistries::bootstrap();
    let accessor = LevelHeightAccessorImpl::create(-64, 384);
    let factory = PalettedContainerFactory::create(&registries, 68, 1);
    let mut chunks = LightChunks::new(accessor);
    let mut chunk = LevelChunk::new(ChunkPos::new(0, 0), accessor, &factory);
    let stone = registries
        .block_by_name("stone")
        .unwrap()
        .default_block_state();
    let lava = registries
        .block_by_name("lava")
        .unwrap()
        .default_block_state();
    // Sealed stone box around a lava source at (8,10,8).
    for x in 4..=12 {
        for y in 6..=14 {
            for z in 4..=12 {
                if x == 4 || x == 12 || y == 6 || y == 14 || z == 4 || z == 12 {
                    chunk.set_block_state(BlockPos::new(x, y, z), stone.clone(), 0);
                }
            }
        }
    }
    chunk.set_block_state(BlockPos::new(8, 10, 8), lava, 0);
    chunks.chunks.insert(ChunkPos::new(0, 0), chunk);
    let air = registries
        .block_by_name("air")
        .unwrap()
        .default_block_state();
    let bedrock = registries
        .block_by_name("bedrock")
        .unwrap()
        .default_block_state();
    let mut engine = LevelLightEngine::new(accessor, true, true, bedrock, air.clone());
    engine.light_area(&mut chunks, ChunkPos::new(0, 0), 0, &air);
    let block_light = |x: i32, y: i32, z: i32| {
        engine
            .get_layer_listener(LightLayer::Block)
            .get_light_value(BlockPos::new(x, y, z))
    };
    assert_eq!(block_light(8, 10, 8), 15, "lava emission");
    assert_eq!(block_light(9, 10, 8), 14);
    assert_eq!(block_light(11, 10, 8), 12);
    assert_eq!(block_light(8, 13, 8), 12);
    // Sky light is 0 inside the sealed cave.
    assert_eq!(
        engine
            .get_layer_listener(LightLayer::Sky)
            .get_light_value(BlockPos::new(8, 11, 8)),
        0
    );
}

#[test]
fn save_load_lava_states_and_fire() {
    use mcrust::platform::save::{block_state_from_tag, block_state_tag, PlayerSave};
    let registries = Rc::new(BuiltInRegistries::bootstrap());
    let lava = registries.block_by_name("lava").unwrap();
    for level in [0, 2, 4, 6, 8, 15] {
        let state = lava.set_value(
            &lava.default_block_state(),
            "level",
            PropertyValue::Integer(level),
        );
        let tag = block_state_tag(&state, &registries);
        let back = block_state_from_tag(&tag, &registries).unwrap();
        assert_eq!(back, state, "lava level {level}");
        assert!(back.get_fluid_state().is(Fluid::Lava));
    }
    let obsidian = registries.block_by_name("obsidian").unwrap();
    let state = obsidian.default_block_state();
    let back = block_state_from_tag(&block_state_tag(&state, &registries), &registries).unwrap();
    assert_eq!(back, state);
    // Player Fire short round-trips.
    let mut player = LocalPlayer::new(Vec3::new(0.5, 64.0, 0.5));
    player.living.entity.remaining_fire_ticks = 213;
    let save = PlayerSave::from_player(&player, &registries);
    let tag = save.to_tag();
    let loaded = PlayerSave::from_tag(&tag);
    assert_eq!(loaded.fire, 213);
    let mut restored = LocalPlayer::new(Vec3::new(0.5, 64.0, 0.5));
    loaded.apply(&mut restored, &registries);
    assert_eq!(restored.living.entity.remaining_fire_ticks, 213);
}

#[test]
fn worldgen_deep_lava_places_real() {
    // Seed 42 chunk (-1,-3): carved aquifer lava below
    // y=-54 places real lava (259 carved at audit);
    // nothing fluid-omitted.
    let world = overworld(42);
    let (chunk, report) = world.generate_full(ChunkPos::new(-1, -3));
    assert!(
        report.fill.fluid_omitted.is_empty(),
        "fluid omitted {:?}",
        report.fill.fluid_omitted
    );
    assert!(
        report.fill.carved_fluid_omitted.is_empty(),
        "carved fluid omitted {:?}",
        report.fill.carved_fluid_omitted
    );
    let mut lava_count = 0usize;
    let mut lava_above_minus54 = 0usize;
    for x in 0..16 {
        for z in 0..16 {
            for y in -64..320 {
                if chunk
                    .get_block_state_xyz(-16 + x, y, -48 + z)
                    .get_block_id()
                    == blocks::LAVA
                {
                    lava_count += 1;
                    if y >= -54 {
                        lava_above_minus54 += 1;
                    }
                }
            }
        }
    }
    assert!(
        lava_count > 100,
        "deep lava blocks {lava_count} (placed {} carved {})",
        report.fill.lava_placed,
        report.fill.carved_lava_placed
    );
    assert!(
        lava_count - lava_above_minus54 > 100,
        "lava below -54: {}",
        lava_count - lava_above_minus54
    );
    assert!(report.fill.carved_lava_placed > 100);
    // Springs/lakes are no longer omitted-counted.
    for id in [
        "minecraft:spring_lava_overworld",
        "minecraft:spring_lava_frozen",
        "minecraft:lake_lava",
    ] {
        assert!(
            !report.decoration.omitted.contains_key(id),
            "{id} still omitted"
        );
    }
    eprintln!(
        "g10 worldgen chunk(-1,-3): lava {lava_count} above-54 {lava_above_minus54} \
         fill lava_placed {} carved {} spring attempts {:?} lake attempts {:?}",
        report.fill.lava_placed,
        report.fill.carved_lava_placed,
        report
            .decoration
            .attempts
            .get("minecraft:spring_lava_overworld"),
        report.decoration.attempts.get("minecraft:lake_lava"),
    );
}

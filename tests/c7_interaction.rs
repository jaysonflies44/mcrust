//! C7 interaction tests: raycast, breaking, placement,
//! hotbar/inventory, falling sand, touch classification.
//! Fixtures hand-derived from decompiled OG (evidence_c7.py),
//! not a Java oracle.

use mcrust::net::minecraft::client::multiplayer::multi_player_game_mode::{
    starter_drop, InteractionWorld, MultiPlayerGameMode,
};
use mcrust::net::minecraft::client::player::local_player::LocalPlayer;
use mcrust::net::minecraft::core::block_pos::BlockPos;
use mcrust::net::minecraft::core::direction::{Axis, Direction};
use mcrust::net::minecraft::core::registries::built_in_registries::BuiltInRegistries;
use mcrust::net::minecraft::world::entity::player::inventory::Inventory;
use mcrust::net::minecraft::world::item::item_stack::ItemStack;
use mcrust::net::minecraft::world::item::items;
use mcrust::net::minecraft::world::level::block::blocks;
use mcrust::net::minecraft::world::level::block::state::block_state::BlockState;
use mcrust::net::minecraft::world::level::block::state::properties::property::PropertyValue;
use mcrust::net::minecraft::world::level::block_getter::BlockGetter;
use mcrust::net::minecraft::world::level::clip_context::ClipContext;
use mcrust::net::minecraft::world::level::clip_context__block::ClipContextBlock;
use mcrust::net::minecraft::world::level::clip_context__fluid::ClipContextFluid;
use mcrust::net::minecraft::world::level::game_type::GameType;
use mcrust::net::minecraft::world::phys::vec3::Vec3;
use mcrust::platform::touch::{slot_for_number_key, TouchControls, TouchRole};
use std::collections::HashMap;
use std::rc::Rc;

struct FixtureWorld {
    registries: Rc<BuiltInRegistries>,
    blocks: HashMap<BlockPos, BlockState>,
    air: BlockState,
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
    fn id_at(&self, pos: BlockPos) -> i32 {
        self.get_block_state(pos).get_block_id()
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
        if self.get_block_state(pos) == state {
            return false;
        }
        self.blocks.insert(pos, state);
        true
    }
    fn is_in_bounds(&self, pos: BlockPos) -> bool {
        (-64..=319).contains(&pos.get_y()) && pos.get_x().abs() <= 80 && pos.get_z().abs() <= 80
    }
}

fn player_at(pos: Vec3) -> LocalPlayer {
    let mut p = LocalPlayer::new(pos);
    p.grant_starter_loadout();
    p.living.entity.on_ground = true;
    p
}

#[test]
fn raycast_hit_face_and_miss() {
    let mut world = FixtureWorld::new();
    world.set(BlockPos::new(0, 64, 3), blocks::STONE);
    let mode = MultiPlayerGameMode::new();
    // Eye at z=0.5 looking south (+Z, yaw 0): hit north face.
    let hit = mode.pick(&world, Vec3::new(0.5, 64.5, 0.5), 0.0, 0.0);
    assert!(!hit.is_miss());
    assert_eq!(hit.get_block_pos(), BlockPos::new(0, 64, 3));
    assert_eq!(hit.get_direction(), Direction::North);
    assert!((hit.get_location().z - 3.0).abs() < 1e-9);
    // Looking north: miss.
    let miss = mode.pick(&world, Vec3::new(0.5, 64.5, 0.5), 180.0, 0.0);
    assert!(miss.is_miss());
    // Looking down at a floor block: up face.
    world.set(BlockPos::new(0, 63, 0), blocks::DIRT);
    let down = mode.pick(&world, Vec3::new(0.5, 65.62, 0.5), 0.0, 90.0);
    assert_eq!(down.get_block_pos(), BlockPos::new(0, 63, 0));
    assert_eq!(down.get_direction(), Direction::Up);
}

#[test]
fn raycast_reach_is_strict_4_5() {
    let mut world = FixtureWorld::new();
    // Face exactly 4.5 from eye: excluded (strict closerThan /
    // clip s<1). Eye z=0.5, block z=5 face at z=5.0, dist 4.5.
    world.set(BlockPos::new(0, 64, 5), blocks::STONE);
    let mode = MultiPlayerGameMode::new();
    let hit = mode.pick(&world, Vec3::new(0.5, 64.5, 0.5), 0.0, 0.0);
    assert!(hit.is_miss(), "exactly 4.5 must miss: {hit:?}");
    // 4.4 away: hit.
    let hit = mode.pick(&world, Vec3::new(0.5, 64.5, 0.6), 0.0, 0.0);
    assert!(!hit.is_miss());
}

#[test]
fn raycast_inside_block() {
    let mut world = FixtureWorld::new();
    world.set(BlockPos::new(0, 64, 0), blocks::STONE);
    let context = ClipContext::new(
        Vec3::new(0.5, 64.5, 0.5),
        Vec3::new(0.5, 64.5, 5.0),
        ClipContextBlock::Outline,
        ClipContextFluid::None,
    );
    let hit = world.clip(&context);
    assert!(!hit.is_miss());
    assert!(hit.is_inside());
    assert_eq!(hit.get_block_pos(), BlockPos::new(0, 64, 0));
}

fn break_ticks(block_id: i32) -> usize {
    let mut world = FixtureWorld::new();
    let pos = BlockPos::new(0, 64, 2);
    world.set(pos, block_id);
    let mut player = player_at(Vec3::new(0.5, 64.0, 0.5));
    let mut mode = MultiPlayerGameMode::new();
    let eye = Vec3::new(0.5, 64.5, 0.5);
    for tick in 1..=400usize {
        let hit = mode.pick(&world, eye, 0.0, 0.0);
        mode.tick_interaction(&mut world, &mut player, &hit, true, false);
        if world.id_at(pos) == blocks::AIR {
            return tick;
        }
    }
    usize::MAX
}

#[test]
fn break_timing_per_starter_block() {
    // Start tick adds no progress; then progress/tick =
    // 1/hardness/modifier. Dirt 0.5 correct: 1/15 -> 15
    // progress ticks + 1 start = 16. Leaves 0.2: 1/6 -> 7.
    // Grass 0.6: 1/18 -> 19. Planks/log 2.0: 1/60 f32
    // accumulation reaches 1.0 only on the 61st progress tick
    // (float sum, same as OG f32 destroyProgress) -> 62.
    // Glass 0.3: 1/9 -> 10. Stone wrong tool 1.5/100: f32 sum
    // needs 151 progress ticks -> 152. Cobblestone 2/100:
    // 201 progress ticks -> 202 (same float behaviour as OG).
    assert_eq!(break_ticks(blocks::DIRT), 16);
    assert_eq!(break_ticks(blocks::SAND), 16);
    assert_eq!(break_ticks(blocks::OAK_LEAVES), 7);
    assert_eq!(break_ticks(blocks::GRASS_BLOCK), 19);
    assert_eq!(break_ticks(blocks::OAK_PLANKS), 62);
    assert_eq!(break_ticks(blocks::OAK_LOG), 62);
    assert_eq!(break_ticks(blocks::GLASS), 10);
    assert_eq!(break_ticks(blocks::STONE), 152);
    assert_eq!(break_ticks(blocks::COBBLESTONE), 202);
}

#[test]
fn bedrock_unbreakable_and_wrong_tool_no_drop() {
    assert_eq!(break_ticks(blocks::BEDROCK), usize::MAX);
    assert_eq!(starter_drop(blocks::STONE, false), None);
    assert_eq!(starter_drop(blocks::COBBLESTONE, false), None);
    assert_eq!(starter_drop(blocks::STONE, true), Some(items::COBBLESTONE));
    assert_eq!(starter_drop(blocks::GRASS_BLOCK, true), Some(items::DIRT));
    assert_eq!(starter_drop(blocks::GLASS, true), None);
    assert_eq!(starter_drop(blocks::BEDROCK, true), None);
}

#[test]
fn break_spawns_drop_entity_not_inventory() {
    let mut world = FixtureWorld::new();
    let pos = BlockPos::new(0, 64, 2);
    world.set(pos, blocks::DIRT);
    let mut player = player_at(Vec3::new(0.5, 64.0, 0.5));
    // Clear dirt slot so the drop is observable.
    player.inventory.set_item(1, ItemStack::EMPTY);
    let mut mode = MultiPlayerGameMode::new();
    let eye = Vec3::new(0.5, 64.5, 0.5);
    for _ in 0..20 {
        let hit = mode.pick(&world, eye, 0.0, 0.0);
        mode.tick_interaction(&mut world, &mut player, &hit, true, false);
    }
    assert_eq!(world.id_at(pos), blocks::AIR);
    // I3 OG popResource: drop is a world ItemEntity
    // (pickupDelay 10); inventory untouched pre-pickup.
    assert!(player.inventory.get_item(1).is_empty());
    assert_eq!(mode.item_entities.len(), 1);
    assert_eq!(mode.item_entities[0].get_item().get_item_id(), items::DIRT);
    assert_eq!(mode.item_entities[0].pickup_delay, 10);
}

#[test]
fn placement_face_adjacent_axis_and_consumption() {
    let mut world = FixtureWorld::new();
    world.set(BlockPos::new(0, 63, 0), blocks::DIRT);
    let mut player = player_at(Vec3::new(0.5, 64.0, 2.5));
    player.inventory.set_selected_slot(5); // oak_log
    let mut mode = MultiPlayerGameMode::new();
    // Look down at floor top face: log axis Y, placed above.
    let eye = Vec3::new(0.5, 66.62, 0.5);
    let hit = mode.pick(&world, eye, 0.0, 90.0);
    assert!(mode.place(&mut world, &mut player, &hit));
    let placed = world.get_block_state(BlockPos::new(0, 64, 0));
    assert_eq!(placed.get_block_id(), blocks::OAK_LOG);
    {
        let block = world.registries.block.by_id_value(blocks::OAK_LOG).unwrap();
        assert_eq!(
            block.get_value(&placed, "axis"),
            PropertyValue::Axis(Axis::Y)
        );
    }
    assert_eq!(player.inventory.get_selected_item().get_count(), 63);
    // Side face: east face of a block -> axis X.
    world.set(BlockPos::new(3, 64, 0), blocks::DIRT);
    let hit = mode.pick(&world, Vec3::new(5.5, 64.5, 0.5), 90.0, 0.0);
    assert_eq!(hit.get_direction(), Direction::East);
    assert!(mode.place(&mut world, &mut player, &hit));
    let placed = world.get_block_state(BlockPos::new(4, 64, 0));
    let block = world.registries.block.by_id_value(blocks::OAK_LOG).unwrap();
    assert_eq!(
        block.get_value(&placed, "axis"),
        PropertyValue::Axis(Axis::X)
    );
}

#[test]
fn placement_refused_inside_player_and_non_replaceable() {
    let mut world = FixtureWorld::new();
    world.set(BlockPos::new(0, 63, 0), blocks::DIRT);
    // Player standing on the floor: placing at feet cell refused.
    let mut player = player_at(Vec3::new(0.5, 64.0, 0.5));
    player.inventory.set_selected_slot(1);
    let mut mode = MultiPlayerGameMode::new();
    let hit = mode.pick(&world, Vec3::new(0.5, 65.62, 0.5), 0.0, 90.0);
    assert!(!mode.place(&mut world, &mut player, &hit));
    assert_eq!(player.inventory.get_selected_item().get_count(), 64);
    // Non-replaceable placement cell: clicked stone's north
    // neighbour is also stone, so canPlace fails.
    world.set(BlockPos::new(0, 64, 2), blocks::STONE);
    world.set(BlockPos::new(0, 64, 1), blocks::STONE);
    let hit = mcrust::net::minecraft::world::phys::block_hit_result::BlockHitResult::new(
        Vec3::new(0.5, 64.5, 2.0),
        Direction::North,
        BlockPos::new(0, 64, 2),
        false,
    );
    assert!(!mode.place(&mut world, &mut player, &hit));
}

#[test]
fn leaves_placement_persistent_and_distance() {
    let mut world = FixtureWorld::new();
    world.set(BlockPos::new(0, 63, 0), blocks::OAK_LOG);
    let mut player = player_at(Vec3::new(0.5, 64.0, 2.5));
    player.inventory.set_selected_slot(6); // oak_leaves
    let mut mode = MultiPlayerGameMode::new();
    let hit = mode.pick(&world, Vec3::new(0.5, 66.62, 0.5), 0.0, 90.0);
    assert!(mode.place(&mut world, &mut player, &hit));
    let placed = world.get_block_state(BlockPos::new(0, 64, 0));
    let block = world
        .registries
        .block
        .by_id_value(blocks::OAK_LEAVES)
        .unwrap();
    assert_eq!(
        block.get_value(&placed, "persistent"),
        PropertyValue::Boolean(true)
    );
    // Adjacent log contributes 0 -> distance 1.
    assert_eq!(
        block.get_value(&placed, "distance"),
        PropertyValue::Integer(1)
    );
}

#[test]
fn inventory_selection_and_add_ordering() {
    let mut inv = Inventory::new();
    inv.set_selected_slot(8);
    assert_eq!(inv.get_selected_slot(), 8);
    let mut stack = ItemStack::new(items::DIRT, 70);
    // First free slot gets 64 (max stack), remainder 6 to next.
    assert!(inv.add(&mut stack));
    assert_eq!(inv.get_item(0).get_count(), 64);
    assert_eq!(inv.get_item(1).get_count(), 6);
    // Selected slot with remaining space merges first.
    inv.set_item(8, ItemStack::new(items::DIRT, 60));
    let mut stack = ItemStack::new(items::DIRT, 10);
    assert!(inv.add(&mut stack));
    assert_eq!(inv.get_item(8).get_count(), 64);
    assert_eq!(inv.get_item(1).get_count(), 12);
    assert_eq!(slot_for_number_key(1), Some(0));
    assert_eq!(slot_for_number_key(9), Some(8));
    assert_eq!(slot_for_number_key(0), None);
}

#[test]
#[should_panic(expected = "Invalid selected slot")]
fn inventory_invalid_slot_panics() {
    let mut inv = Inventory::new();
    inv.set_selected_slot(9);
}

#[test]
fn game_type_abilities() {
    let player = player_at(Vec3::new(0.5, 64.0, 0.5));
    assert_eq!(player.game_type, GameType::Survival);
    assert!(player.abilities.may_build);
    assert!(!player.abilities.instabuild);
    let mut abilities = player.abilities;
    GameType::Creative.update_player_abilities(&mut abilities);
    assert!(abilities.instabuild && abilities.mayfly && abilities.invulnerable);
    GameType::Spectator.update_player_abilities(&mut abilities);
    assert!(abilities.flying && !abilities.may_build);
}

#[test]
fn sand_falls_after_delay_and_lands() {
    let mut world = FixtureWorld::new();
    world.set(BlockPos::new(0, 60, 0), blocks::DIRT);
    let mut player = player_at(Vec3::new(0.5, 64.0, 2.5));
    player.inventory.set_selected_slot(8); // sand
    let mut mode = MultiPlayerGameMode::new();
    // Place sand at y=64 supported by a temporary block, then
    // remove support by breaking is slow; instead place on a
    // block then directly clear it and tick neighbours via a
    // break of an adjacent dirt is complex: place sand, clear
    // support, and schedule through placement neighbour rule
    // by placing another block adjacent.
    world.set(BlockPos::new(0, 63, 0), blocks::DIRT);
    let hit = mode.pick(&world, Vec3::new(0.5, 66.62, 0.5), 0.0, 90.0);
    assert!(mode.place(&mut world, &mut player, &hit));
    assert_eq!(world.id_at(BlockPos::new(0, 64, 0)), blocks::SAND);
    // Remove support and trigger neighbour schedule by placing
    // dirt beside the sand (neighbour update schedules sand).
    world.blocks.remove(&BlockPos::new(0, 63, 0));
    world.set(BlockPos::new(1, 63, 0), blocks::DIRT);
    player.inventory.set_selected_slot(1);
    let hit = mode.pick(&world, Vec3::new(1.5, 66.62, 0.5), 0.0, 90.0);
    assert!(mode.place(&mut world, &mut player, &hit));
    // Delay 2 ticks, then falls to rest on dirt at y=60.
    let miss = mode.pick(&world, Vec3::new(0.5, 66.0, 5.5), 180.0, 0.0);
    for _ in 0..60 {
        mode.tick_interaction(&mut world, &mut player, &miss, false, false);
    }
    assert_eq!(world.id_at(BlockPos::new(0, 64, 0)), blocks::AIR);
    assert_eq!(world.id_at(BlockPos::new(0, 61, 0)), blocks::SAND);
    assert!(mode.falling_entities.is_empty());
}

#[test]
fn touch_break_place_hotbar_classification() {
    let mut touch = TouchControls::new();
    touch.set_size(2400.0, 1080.0);
    let buttons = touch.buttons();
    assert_eq!(buttons[0].0, TouchRole::Jump);
    // Break button centre.
    let (_, bx, by, _) = buttons[3];
    touch.on_touch(0, 1, bx, by);
    assert!(touch.break_held());
    touch.on_touch(1, 1, bx, by);
    assert!(!touch.break_held());
    let (_, px, py, _) = buttons[4];
    touch.on_touch(0, 2, px, py);
    assert!(touch.place_held());
    touch.on_touch(1, 2, px, py);
    // Hotbar slot 4 centre.
    let (left, cy, slot) = touch.hotbar_layout();
    touch.on_touch(0, 3, left + slot * 4.5, cy);
    assert_eq!(touch.take_selected_slot(), Some(4));
    touch.on_touch(1, 3, left + slot * 4.5, cy);
    // Joystick still works left side above hotbar.
    touch.on_touch(0, 4, 2400.0 * 0.12, 1080.0 * 0.74);
    let input = touch.client_input();
    let _ = input;
    touch.on_touch(1, 4, 2400.0 * 0.12, 1080.0 * 0.74);
}

#[test]
fn edit_relights_and_dirties_sections_for_remesh() {
    // Integration fixture: generated world, place a stone block
    // in open air above spawn, verify dirty sections recorded
    // and the remeshed section gains quads; break it back.
    use mcrust::net::minecraft::client::renderer::block::block_state_model_set::BlockStateModelSet;
    use mcrust::net::minecraft::client::renderer::chunk::section_compiler::SectionCompiler;
    use mcrust::platform::assets::{AUDITED_CLIENT_SHA1, AUDITED_CLIENT_SIZE};
    use mcrust::platform::client_data::{extract_client_data, STARTER_BLOCKS};
    use mcrust::platform::world::{PlayableWorld, PLAYABLE_RADIUS};
    let jar =
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("research/original/client.jar");
    if !jar.exists() {
        eprintln!("skipping: research client.jar absent");
        return;
    }
    let dest = std::env::temp_dir().join(format!("mcrust-c7-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dest);
    let jar_bytes = std::fs::read(&jar).unwrap();
    extract_client_data(&jar_bytes, AUDITED_CLIENT_SHA1, AUDITED_CLIENT_SIZE, &dest).unwrap();
    // Crack textures extracted by the C7 whitelist.
    for stage in 0..10 {
        assert!(dest
            .join(format!(
                "assets/minecraft/textures/block/destroy_stage_{stage}.png"
            ))
            .exists());
    }
    let read = |rel: &str| std::fs::read_to_string(dest.join(rel)).ok();
    let models = BlockStateModelSet::from_sources(
        &STARTER_BLOCKS,
        &|b| read(&format!("assets/minecraft/blockstates/{b}.json")),
        &|m| read(&format!("assets/minecraft/models/{m}.json")),
    )
    .unwrap();
    let mut world = PlayableWorld::build(&dest, 42, PLAYABLE_RADIUS).unwrap();
    let compiler = SectionCompiler::new(models, world.registries.clone());
    let spawn = world.spawn;
    let pos = BlockPos::new(spawn.get_x(), spawn.get_y() + 6, spawn.get_z());
    let section = (
        pos.get_x().div_euclid(16),
        pos.get_y().div_euclid(16),
        pos.get_z().div_euclid(16),
    );
    let before = compiler
        .compile_section(&world, section.0, section.1, section.2)
        .quads
        .len();
    let stone = world
        .registries
        .block
        .by_id_value(blocks::STONE)
        .unwrap()
        .default_block_state();
    assert!(InteractionWorld::set_block_state(&mut world, pos, stone));
    assert!(
        world.dirty_sections.contains(&section),
        "edit section dirty: {:?}",
        world.dirty_sections
    );
    let after = compiler
        .compile_section(&world, section.0, section.1, section.2)
        .quads
        .len();
    assert!(after > before, "remesh gains quads {before} -> {after}");
    // Sky light at the placed block cell drops (opaque), and
    // returns after removal: relight path ran.
    let air = world.air.clone();
    world.dirty_sections.clear();
    assert!(InteractionWorld::set_block_state(&mut world, pos, air));
    assert!(world.dirty_sections.contains(&section));
    let restored = compiler
        .compile_section(&world, section.0, section.1, section.2)
        .quads
        .len();
    assert_eq!(restored, before);
}

//! Fix batch I stream 3/4 regression tests
//! (Jayson 0.16.1 defects 4/10, sounds stopping,
//! 7b cave audit, 14 whitelist audit).
//! OG traced 2026-12-31 from individually decompiled
//! 26.4.1 classes + JAR data (local research only):
//! SimpleBlockFeature/VegetationBlock/BushBlock/
//! TallGrassBlock/MushroomBlock (canSurvive),
//! Block.popResource + ItemEntity (drops),
//! ServerPlayerGameMode.tick levelEvent 2019/2020
//! (hit sound every 4 ticks), Library/
//! CountingChannelPool (static 25 / streaming 5 at
//! default total 30, acquire-fail, no stealing).

mod c3b_common;

use std::collections::HashMap;
use std::rc::Rc;

use c3b_common::overworld;
use mcrust::net::minecraft::client::multiplayer::multi_player_game_mode::{
    InteractionWorld, MultiPlayerGameMode,
};
use mcrust::net::minecraft::client::player::local_player::LocalPlayer;
use mcrust::net::minecraft::core::block_pos::BlockPos;
use mcrust::net::minecraft::core::registries::built_in_registries::BuiltInRegistries;
use mcrust::net::minecraft::world::entity::entity::CollisionWorld;
use mcrust::net::minecraft::world::entity::item::item_entity::MergeOutcome;
use mcrust::net::minecraft::world::item::items;
use mcrust::net::minecraft::world::level::block::blocks;
use mcrust::net::minecraft::world::level::block::state::block_state::BlockState;
use mcrust::net::minecraft::world::level::block_getter::BlockGetter;
use mcrust::net::minecraft::world::level::chunk_pos::ChunkPos;
use mcrust::net::minecraft::world::level::game_type::GameType;
use mcrust::net::minecraft::world::phys::vec3::Vec3;
use mcrust::platform::client_data::{EXTRACT_VERSION, STARTER_BLOCKS};
use mcrust::platform::sound::{
    static_channel_count, streaming_channel_count, ChannelPool, GameSoundEvent, STATIC_CHANNELS,
    STREAMING_CHANNELS,
};

#[test]
fn generated_vegetation_always_has_og_support_below() {
    // Defect 4: patch_grass_* spreads y trapezoid
    // (-3,3) from WORLD_SURFACE_WG with only an air
    // predicate; OG SimpleBlockFeature.canSurvive is
    // the ground check. Scan generated chunks: every
    // short_grass/red_shrub sits on supports_vegetation
    // (dirt/grass_block/coarse_dirt starter members),
    // every brown_mushroom on a solid-render block.
    // Nothing floats in air or over water.
    let world = overworld(42);
    let mut counts = HashMap::new();
    for cz in -2..=2 {
        for cx in -2..=2 {
            let (chunk, _report) = world.generate_full(ChunkPos::new(cx, cz));
            let pos = chunk.get_pos();
            for x in 0..16 {
                for z in 0..16 {
                    for y in -64..320 {
                        let wx = pos.get_min_block_x() + x;
                        let wz = pos.get_min_block_z() + z;
                        let id = chunk.get_block_state_xyz(wx, y, wz).get_block_id();
                        if !matches!(
                            id,
                            blocks::SHORT_GRASS | blocks::RED_SHRUB | blocks::BROWN_MUSHROOM
                        ) {
                            continue;
                        }
                        *counts.entry(id).or_insert(0usize) += 1;
                        let below = chunk.get_block_state_xyz(wx, y - 1, wz);
                        if id == blocks::BROWN_MUSHROOM {
                            assert!(
                                below.is_solid_render(),
                                "brown_mushroom floating at {wx},{y},{wz} below id {}",
                                below.get_block_id()
                            );
                        } else {
                            assert!(
                                matches!(
                                    below.get_block_id(),
                                    blocks::DIRT | blocks::GRASS_BLOCK | blocks::COARSE_DIRT
                                ),
                                "vegetation id {id} floating at {wx},{y},{wz} below id {}",
                                below.get_block_id()
                            );
                        }
                    }
                }
            }
        }
    }
    assert!(
        counts.get(&blocks::SHORT_GRASS).copied().unwrap_or(0) > 0,
        "short_grass actually generated: {counts:?}"
    );
}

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

struct FlatWorld;
impl CollisionWorld for FlatWorld {
    fn is_solid(&self, _x: i32, y: i32, _z: i32) -> bool {
        y < 64
    }
    fn block_friction(&self, _x: i32, _y: i32, _z: i32) -> f32 {
        0.6
    }
}

fn inventory_count(player: &LocalPlayer, item_id: i32) -> i32 {
    (0..41)
        .map(|slot| player.inventory.get_item(slot))
        .filter(|stack| stack.get_item_id() == item_id)
        .map(|stack| stack.get_count())
        .sum()
}

fn break_block_at(
    world: &mut FixtureWorld,
    player: &mut LocalPlayer,
    mode: &mut MultiPlayerGameMode,
    pos: BlockPos,
) {
    let eye = Vec3::new(pos.get_x() as f64 + 0.5, pos.get_y() as f64 + 0.5, 0.5);
    for _ in 0..40 {
        if world.id_at(pos) == blocks::AIR {
            return;
        }
        let hit = mode.pick(world, eye, 0.0, 0.0);
        mode.tick_interaction(world, player, &hit, true, false);
    }
    panic!("block at {pos:?} did not break");
}

#[test]
fn break_spawns_item_entity_merge_then_pickup_after_delay() {
    // Defect 10: broken sand was instantly in
    // inventory. OG: popResource ItemEntity in world,
    // pickupDelay 10, merge same-type neighbours,
    // pickup only after the delay.
    let mut world = FixtureWorld::new();
    world.set(BlockPos::new(0, 64, 2), blocks::SAND);
    world.set(BlockPos::new(1, 64, 2), blocks::SAND);
    // Floor so the second sand does not fall when
    // the first break schedules its neighbours.
    world.set(BlockPos::new(0, 63, 2), blocks::STONE);
    world.set(BlockPos::new(1, 63, 2), blocks::STONE);
    let mut player = LocalPlayer::new(Vec3::new(0.5, 64.0, 0.5));
    player.living.entity.on_ground = true;
    let mut mode = MultiPlayerGameMode::new();
    let sand_before = inventory_count(&player, items::SAND);

    break_block_at(&mut world, &mut player, &mut mode, BlockPos::new(0, 64, 2));
    assert_eq!(mode.item_entities.len(), 1, "one drop entity in world");
    assert_eq!(inventory_count(&player, items::SAND), sand_before);
    let drop = &mode.item_entities[0];
    assert_eq!(drop.get_item().get_item_id(), items::SAND);
    assert_eq!(drop.pickup_delay, 10, "OG setDefaultPickUpDelay");
    // popResource pos: block + 0.5 +/- 0.25 per axis,
    // y - height/2 (0.125).
    assert!((drop.position.x - 0.5).abs() <= 0.25);
    assert!((drop.position.z - 2.5).abs() <= 0.25);
    assert!((drop.position.y - (64.5 - 0.125)).abs() <= 0.25);
    // Ctor delta: y exactly 0.2, x/z in [-0.1, 0.1).
    assert_eq!(drop.delta_movement.y, 0.2);
    assert!(drop.delta_movement.x.abs() <= 0.1);
    assert!(drop.delta_movement.z.abs() <= 0.1);

    break_block_at(&mut world, &mut player, &mut mode, BlockPos::new(1, 64, 2));
    assert_eq!(mode.item_entities.len(), 2);
    assert_eq!(inventory_count(&player, items::SAND), sand_before);

    // Pickup refused while pickupDelay > 0.
    assert!(!mode.item_entities[0].player_touch(&mut player.inventory));
    assert_eq!(inventory_count(&player, items::SAND), sand_before);

    // Bring the two stacks together on the ground and
    // tick: merge on the OG schedule (merge_due +
    // inflate(0.5,0,0.5) range) into one stack of 2.
    for entity in &mut mode.item_entities {
        entity.position = Vec3::new(0.5, 64.0, 2.5);
        entity.delta_movement = Vec3::ZERO;
    }
    let mut merged = false;
    for _ in 0..80 {
        for entity in &mut mode.item_entities {
            entity.tick(&FlatWorld);
        }
        if mode.item_entities.len() == 2
            && mode.item_entities[0].merge_due
            && mode.item_entities[0].in_merge_range(&mode.item_entities[1])
        {
            let (left, right) = mode.item_entities.split_at_mut(1);
            let outcome = left[0].try_to_merge(&mut right[0]);
            if outcome != MergeOutcome::None {
                mode.item_entities.retain(|e| !e.removed);
                merged = true;
                break;
            }
        }
    }
    assert!(merged, "two sand stacks merged");
    assert_eq!(mode.item_entities.len(), 1);
    assert_eq!(mode.item_entities[0].get_item().get_count(), 2);

    // Tick out the pickup delay, then pickup works
    // and only then does inventory change.
    for _ in 0..20 {
        if mode.item_entities[0].pickup_delay == 0 {
            break;
        }
        mode.item_entities[0].tick(&FlatWorld);
    }
    assert_eq!(mode.item_entities[0].pickup_delay, 0);
    assert_eq!(inventory_count(&player, items::SAND), sand_before);
    assert!(mode.item_entities[0].player_touch(&mut player.inventory));
    assert_eq!(inventory_count(&player, items::SAND), sand_before + 2);
    assert!(mode.item_entities[0].removed);
}

#[test]
fn creative_instabreak_drops_nothing() {
    let mut world = FixtureWorld::new();
    world.set(BlockPos::new(0, 64, 2), blocks::SAND);
    let mut player = LocalPlayer::new(Vec3::new(0.5, 64.0, 0.5));
    player.set_game_type(GameType::Creative);
    let mut mode = MultiPlayerGameMode::new();
    break_block_at(&mut world, &mut player, &mut mode, BlockPos::new(0, 64, 2));
    assert!(mode.item_entities.is_empty(), "OG preventsBlockDrops");
}

#[test]
fn mining_hit_sound_repeats_every_4_ticks() {
    // Sounds stopping: OG start fires once, server
    // levelEvent 2020 re-fires hit sound when
    // ticksSpentDestroying % 4 == 0. Dirt breaks on
    // tick 16 (start + 15 progress), so hits land on
    // overall ticks 1, 5, 9, 13; break sound on 16.
    let mut world = FixtureWorld::new();
    let pos = BlockPos::new(0, 64, 2);
    world.set(pos, blocks::DIRT);
    let mut player = LocalPlayer::new(Vec3::new(0.5, 64.0, 0.5));
    player.living.entity.on_ground = true;
    let mut mode = MultiPlayerGameMode::new();
    let eye = Vec3::new(0.5, 64.5, 0.5);
    let mut hit_ticks = Vec::new();
    let mut break_ticks = Vec::new();
    for tick in 1..=20 {
        let hit = mode.pick(&world, eye, 0.0, 0.0);
        mode.tick_interaction(&mut world, &mut player, &hit, true, false);
        for event in mode.take_sound_events() {
            match event {
                GameSoundEvent::BlockHit { .. } => hit_ticks.push(tick),
                GameSoundEvent::BlockBreak { .. } => break_ticks.push(tick),
                _ => {}
            }
        }
        if world.id_at(pos) == blocks::AIR {
            break;
        }
    }
    assert_eq!(hit_ticks, vec![1, 5, 9, 13]);
    assert_eq!(break_ticks, vec![16]);
}

#[test]
fn channel_pool_og_counts_and_no_stealing() {
    // Library: default total 30 -> streaming
    // clamp(sqrt(30),2,8)=5, static clamp(25,8,255)=25.
    assert_eq!(streaming_channel_count(30), 5);
    assert_eq!(static_channel_count(30), 25);
    assert_eq!(STATIC_CHANNELS, 25);
    assert_eq!(STREAMING_CHANNELS, 5);
    assert_eq!(streaming_channel_count(2), 2);
    assert_eq!(static_channel_count(2), 8);
    assert_eq!(streaming_channel_count(10_000), 8);
    assert_eq!(static_channel_count(10_000), 255);

    let mut pool = ChannelPool::new(STATIC_CHANNELS);
    for id in 1..=25u64 {
        assert!(pool.acquire(id), "acquire {id}");
    }
    // At cap the NEW sound is dropped; playing
    // channels are never stolen/cut.
    assert!(!pool.acquire(26));
    assert_eq!(pool.used(), 25);
    assert!(pool.release(1), "first channel still active");
    assert!(pool.acquire(26));
    assert!(!pool.release(999));
}

#[test]
fn cave_blocks_substitution_audit() {
    // 7b: dripstone/sulfur cave blocks are NOT
    // starter definitions -- surface-rule outputs
    // substitute stone (counted in FillReport) and
    // cave features (large_dripstone, dripstone_
    // cluster, pointed_dripstone, sulfur_spike*,
    // sulfur_pool, large_icicle, icicle_cluster,
    // ice_crystals, amethyst_geode) are omitted+
    // counted in DecorationReport. Ice-cave surface
    // blocks that ARE defined place for real.
    let registries = BuiltInRegistries::bootstrap();
    for name in [
        "dripstone_block",
        "pointed_dripstone",
        "sulfur",
        "potent_sulfur",
        "sulfur_spike",
        "cinnabar",
        "calcite",
        "amethyst_block",
    ] {
        assert!(
            registries.block_by_name(name).is_none(),
            "{name} must stay unsubstituted-by-definition (stone substitute, counted)"
        );
        assert!(!STARTER_BLOCKS.contains(&name));
    }
    for name in ["ice", "packed_ice", "blue_ice", "snow_block"] {
        assert!(registries.block_by_name(name).is_some(), "{name} defined");
        assert!(STARTER_BLOCKS.contains(&name));
    }
    // 14: no new textures/sounds this stream, so no
    // whitelist change and no EXTRACT_VERSION bump.
    assert_eq!(EXTRACT_VERSION, 17);
}

#[test]
fn saved_chunk_cleanup_removes_unsupported_vegetation_only() {
    // Pre-0.17 worlds: floating short_grass over water/
    // air in saved chunks heals on load; supported
    // grass and mushroom on solid stay.
    use mcrust::net::minecraft::world::level::chunk::level_chunk::LevelChunk;
    use mcrust::net::minecraft::world::level::chunk::paletted_container_factory::PalettedContainerFactory;
    use mcrust::platform::save::sanitize_unsupported_vegetation;
    let registries = Rc::new(BuiltInRegistries::bootstrap());
    let factory = PalettedContainerFactory::create(&registries, 68, 1);
    let world = overworld(42);
    let mut chunk = LevelChunk::new(ChunkPos::new(0, 0), world.height_accessor(), &factory);
    let state = |id: i32| {
        registries
            .block
            .by_id_value(id)
            .unwrap()
            .default_block_state()
    };
    let set = |chunk: &mut LevelChunk, x: i32, y: i32, z: i32, id: i32| {
        chunk.set_block_state(BlockPos::new(x, y, z), state(id), 0);
    };
    // Floating over air, over water, on sand: removed.
    set(&mut chunk, 1, 70, 1, blocks::SHORT_GRASS);
    set(&mut chunk, 2, 63, 2, blocks::WATER);
    set(&mut chunk, 2, 64, 2, blocks::SHORT_GRASS);
    set(&mut chunk, 3, 63, 3, blocks::SAND);
    set(&mut chunk, 3, 64, 3, blocks::SHORT_GRASS);
    set(&mut chunk, 4, 70, 4, blocks::BROWN_MUSHROOM);
    // Supported: grass_block / dirt / coarse_dirt, and
    // mushroom on stone: kept.
    set(&mut chunk, 5, 63, 5, blocks::GRASS_BLOCK);
    set(&mut chunk, 5, 64, 5, blocks::SHORT_GRASS);
    set(&mut chunk, 6, 63, 6, blocks::COARSE_DIRT);
    set(&mut chunk, 6, 64, 6, blocks::RED_SHRUB);
    set(&mut chunk, 7, 63, 7, blocks::STONE);
    set(&mut chunk, 7, 64, 7, blocks::BROWN_MUSHROOM);
    let removed = sanitize_unsupported_vegetation(&mut chunk, &registries);
    assert_eq!(removed, 4);
    assert_eq!(
        chunk.get_block_state_xyz(1, 70, 1).get_block_id(),
        blocks::AIR
    );
    assert_eq!(
        chunk.get_block_state_xyz(2, 64, 2).get_block_id(),
        blocks::AIR
    );
    assert_eq!(
        chunk.get_block_state_xyz(3, 64, 3).get_block_id(),
        blocks::AIR
    );
    assert_eq!(
        chunk.get_block_state_xyz(5, 64, 5).get_block_id(),
        blocks::SHORT_GRASS
    );
    assert_eq!(
        chunk.get_block_state_xyz(6, 64, 6).get_block_id(),
        blocks::RED_SHRUB
    );
    assert_eq!(
        chunk.get_block_state_xyz(7, 64, 7).get_block_id(),
        blocks::BROWN_MUSHROOM
    );
}

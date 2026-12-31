//! H particles tests: TerrainParticle break burst (64
//! grid), mining-hit particle (one, destroy start only),
//! landing burst (fall-power count), sprint particle,
//! Particles option gating (landing/sprint gated,
//! break/hit not), creative instabreak particles, and
//! obsidian creative tab/icon/mining rules. Fixtures
//! hand-derived from decompiled OG 26.4.1
//! (tools/evidence_h_particles.py), not a Java oracle.

use std::collections::HashMap;
use std::rc::Rc;

use mcrust::net::minecraft::client::gui::gui_graphics_extractor::item_icon_faces;
use mcrust::net::minecraft::client::multiplayer::multi_player_game_mode::{
    starter_drop, InteractionWorld, MultiPlayerGameMode,
};
use mcrust::net::minecraft::client::particle::particle_engine::{
    landing_particle_count, ParticleEngine, ParticleEvent,
};
use mcrust::net::minecraft::client::particle::terrain_particle::particle_texture;
use mcrust::net::minecraft::client::player::local_player::LocalPlayer;
use mcrust::net::minecraft::core::block_pos::BlockPos;
use mcrust::net::minecraft::core::direction::Direction;
use mcrust::net::minecraft::core::registries::built_in_registries::BuiltInRegistries;
use mcrust::net::minecraft::server::level::particle_status::ParticleStatus;
use mcrust::net::minecraft::world::item::creative_mode_tabs;
use mcrust::net::minecraft::world::item::items;
use mcrust::net::minecraft::world::level::block::blocks;
use mcrust::net::minecraft::world::level::block::state::block_state::BlockState;
use mcrust::net::minecraft::world::level::block_getter::BlockGetter;
use mcrust::net::minecraft::world::level::game_type::GameType;
use mcrust::net::minecraft::world::phys::vec3::Vec3;

const NO_SOLID: &dyn Fn(i32, i32, i32) -> bool = &|_, _, _| false;

#[test]
fn break_burst_is_64_grid_particles() {
    let mut engine = ParticleEngine::with_seed(42);
    engine.add_destroy_block_effect(BlockPos::new(10, 64, -3), blocks::OBSIDIAN);
    assert_eq!(engine.count(), 64);
    engine.tick(NO_SOLID);
    assert_eq!(engine.live_count(), 64);
    // Positions are the (i+0.5)/4 grid inside the block.
    let mut xs: Vec<f64> = engine
        .particles()
        .iter()
        .map(|p| p.quad.particle.x - 10.0)
        .collect();
    xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    xs.dedup();
    assert_eq!(xs, vec![0.125, 0.375, 0.625, 0.875]);
    for p in engine.particles() {
        let q = &p.quad;
        // TerrainParticle: 0.6 grey, quadSize/2 in
        // [0.05, 0.1), gravity 1, lifetime 4..=40.
        assert_eq!([q.r_col, q.g_col, q.b_col], [0.6, 0.6, 0.6]);
        assert!((0.05..0.1).contains(&q.quad_size), "{}", q.quad_size);
        assert_eq!(q.particle.gravity, 1.0);
        assert!((4..=40).contains(&q.particle.lifetime));
        assert_eq!(p.texture(), Some("block/obsidian"));
        // Random quarter UV: width/height exactly 1/4,
        // u0 > u1 (OG getU0/getU1 order).
        let uv = p.uv();
        assert!((uv[0] - uv[2] - 0.25).abs() < 1e-6);
        assert!((uv[3] - uv[1] - 0.25).abs() < 1e-6);
        assert!(uv[0] > uv[2]);
        // Ctor velocity: renormalised speed*0.4 + 0.1 yd.
        let v = &q.particle;
        assert!(v.xd.abs() < 0.2 && v.zd.abs() < 0.2);
        assert!(v.yd > -0.1 && v.yd < 0.3);
    }
    // Air / fluids spawn nothing.
    let mut engine = ParticleEngine::with_seed(1);
    engine.add_destroy_block_effect(BlockPos::new(0, 64, 0), blocks::AIR);
    engine.add_destroy_block_effect(BlockPos::new(0, 64, 0), blocks::WATER);
    assert_eq!(engine.count(), 0);
}

#[test]
fn particle_physics_gravity_friction_death() {
    let mut engine = ParticleEngine::with_seed(7);
    engine.add_destroy_block_effect(BlockPos::new(0, 64, 0), blocks::DIRT);
    engine.tick(NO_SOLID);
    let y0: Vec<f64> = engine
        .particles()
        .iter()
        .map(|p| p.quad.particle.y)
        .collect();
    for _ in 0..10 {
        engine.tick(NO_SOLID);
    }
    // Gravity 0.04/tick pulls every survivor down.
    for (p, start) in engine.particles().iter().zip(y0.iter()) {
        assert!(p.quad.particle.y < *start + 1.0);
    }
    // All dead by lifetime 40 (+1 age check tick).
    for _ in 0..40 {
        engine.tick(NO_SOLID);
    }
    assert_eq!(engine.live_count(), 0);
    // Collision: floor at y=63 (top 64) stops the fall,
    // onGround set, then stoppedByCollision freezes it.
    let mut engine = ParticleEngine::with_seed(7);
    engine.add_destroy_block_effect(BlockPos::new(0, 64, 0), blocks::DIRT);
    let floor = |_: i32, y: i32, _: i32| y <= 63;
    for _ in 0..15 {
        engine.tick(&floor);
    }
    assert!(!engine.particles().is_empty());
    for p in engine.particles() {
        assert!(p.quad.particle.y >= 64.0 - 1e-9, "{}", p.quad.particle.y);
    }
}

#[test]
fn mining_hit_particle_one_outside_face_scaled() {
    let mut engine = ParticleEngine::with_seed(3);
    engine.add_breaking_particles(BlockPos::new(0, 64, 3), Direction::North, blocks::STONE);
    assert_eq!(engine.count(), 1);
    engine.tick(NO_SOLID);
    let p = &engine.particles()[0];
    // North face: z = 3 - 0.1; x/y inset by 0.1.
    assert!((p.quad.particle.z - 2.9).abs() < 1e-9);
    assert!((0.1..0.9).contains(&p.quad.particle.x));
    assert!((64.1..64.9).contains(&p.quad.particle.y));
    // scale(0.6): quadSize in [0.03, 0.06).
    assert!((0.03..0.06).contains(&p.quad.quad_size));
    assert_eq!(p.texture(), Some("block/stone"));
}

#[test]
fn landing_count_formula() {
    // power = floor(fall + 1e-6 - 3); none at power 0.
    assert_eq!(landing_particle_count(0.0), 0);
    assert_eq!(landing_particle_count(3.0), 0);
    assert_eq!(landing_particle_count(3.99), 0);
    // power 1: (int)(150 * (0.2 + 1/15)) = 40.
    assert_eq!(landing_particle_count(4.0), 40);
    assert_eq!(landing_particle_count(4.99), 40);
    // power 15: (int)(150 * 1.2) = 180.
    assert_eq!(landing_particle_count(18.0), 180);
    // Cap scale 2.5: 375.
    assert_eq!(landing_particle_count(38.0), 375);
    assert_eq!(landing_particle_count(200.0), 375);
}

#[test]
fn landing_burst_and_particles_option_gating() {
    let camera = Vec3::new(0.5, 65.62, 0.5);
    let pos = Vec3::new(0.5, 64.0, 0.5);
    let support = BlockPos::new(0, 63, 0);
    // ALL: full 40 for a 4-block fall, at the feet.
    let mut engine = ParticleEngine::with_seed(9);
    let spawned = engine.add_landing_particles(
        ParticleStatus::All,
        camera,
        pos,
        4.0,
        support,
        blocks::GRASS_BLOCK,
    );
    assert_eq!(spawned, 40);
    engine.tick(NO_SOLID);
    for p in engine.particles() {
        assert_eq!(p.quad.particle.x, 0.5);
        assert_eq!(p.quad.particle.y, 64.0);
        // Grass particle texture is dirt, untinted.
        assert_eq!(p.texture(), Some("block/dirt"));
        assert_eq!(p.quad.r_col, 0.6);
    }
    // MINIMAL: landing gated out entirely...
    let mut engine = ParticleEngine::with_seed(9);
    assert_eq!(
        engine.add_landing_particles(
            ParticleStatus::Minimal,
            camera,
            pos,
            10.0,
            support,
            blocks::DIRT
        ),
        0
    );
    // ...but break particles are not gated (direct add).
    engine.add_destroy_block_effect(BlockPos::new(0, 64, 0), blocks::DIRT);
    assert_eq!(engine.count(), 64);
    // DECREASED: ~2/3 survive (seeded, loose bounds).
    let mut engine = ParticleEngine::with_seed(9);
    let spawned = engine.add_landing_particles(
        ParticleStatus::Decreased,
        camera,
        pos,
        18.0,
        support,
        blocks::DIRT,
    );
    assert!((80..=160).contains(&spawned), "{spawned}");
    // >32 blocks from camera: gated out even on ALL.
    let mut engine = ParticleEngine::with_seed(9);
    assert_eq!(
        engine.add_landing_particles(
            ParticleStatus::All,
            Vec3::new(100.5, 65.62, 0.5),
            pos,
            10.0,
            support,
            blocks::DIRT
        ),
        0
    );
    // Small fall / air support: nothing.
    let mut engine = ParticleEngine::with_seed(9);
    assert_eq!(
        engine.add_landing_particles(ParticleStatus::All, camera, pos, 2.0, support, blocks::DIRT),
        0
    );
    assert_eq!(
        engine.add_landing_particles(ParticleStatus::All, camera, pos, 10.0, support, blocks::AIR),
        0
    );
}

#[test]
fn sprint_particle_formula_and_gating() {
    let camera = Vec3::new(0.5, 65.62, 0.5);
    let pos = Vec3::new(0.5, 64.0, 0.5);
    let on = BlockPos::new(0, 63, 0);
    let delta = Vec3::new(0.2, 0.0, 0.1);
    let mut engine = ParticleEngine::with_seed(5);
    assert!(engine.add_sprint_particle(
        ParticleStatus::All,
        camera,
        pos,
        delta,
        0.6,
        on,
        blocks::SAND
    ));
    engine.tick(NO_SOLID);
    let p = &engine.particles()[0];
    // y = feet + 0.1; x/z within width/2 of centre.
    assert!((p.quad.particle.y - 64.1).abs() < 1e-9);
    assert!((0.2..0.8).contains(&p.quad.particle.x));
    assert_eq!(p.texture(), Some("block/sand"));
    // MINIMAL gates sprint; air below spawns nothing.
    let mut engine = ParticleEngine::with_seed(5);
    assert!(!engine.add_sprint_particle(
        ParticleStatus::Minimal,
        camera,
        pos,
        delta,
        0.6,
        on,
        blocks::SAND
    ));
    assert!(!engine.add_sprint_particle(
        ParticleStatus::All,
        camera,
        pos,
        delta,
        0.6,
        on,
        blocks::AIR
    ));
    assert_eq!(engine.count(), 0);
}

#[test]
fn particle_texture_table_og_values() {
    assert_eq!(particle_texture(blocks::GRASS_BLOCK), Some("block/dirt"));
    assert_eq!(particle_texture(blocks::SNOW_BLOCK), Some("block/snow"));
    assert_eq!(particle_texture(blocks::OAK_LOG), Some("block/oak_log"));
    assert_eq!(
        particle_texture(blocks::RED_SANDSTONE),
        Some("block/red_sandstone")
    );
    assert_eq!(particle_texture(blocks::OBSIDIAN), Some("block/obsidian"));
    assert_eq!(particle_texture(blocks::AIR), None);
}

// --- interaction events (creative/survival) ---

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

#[test]
fn creative_instabreak_spawns_break_particles() {
    let mut world = FixtureWorld::new();
    world.set(BlockPos::new(0, 64, 3), blocks::OBSIDIAN);
    let mut player = LocalPlayer::new(Vec3::new(0.5, 64.0, 0.5));
    player.set_game_type(GameType::Creative);
    let mut mode = MultiPlayerGameMode::new();
    let hit = mode.pick(&world, Vec3::new(0.5, 64.5, 0.5), 0.0, 0.0);
    mode.tick_interaction(&mut world, &mut player, &hit, true, false);
    assert_eq!(
        mode.take_particle_events(),
        vec![ParticleEvent::BlockBreak {
            pos: BlockPos::new(0, 64, 3),
            block_id: blocks::OBSIDIAN,
        }]
    );
}

#[test]
fn survival_hit_every_tick_then_break_burst() {
    let mut world = FixtureWorld::new();
    world.set(BlockPos::new(0, 64, 3), blocks::DIRT);
    let mut player = LocalPlayer::new(Vec3::new(0.5, 64.0, 0.5));
    player.living.entity.on_ground = true;
    let mut mode = MultiPlayerGameMode::new();
    let hit = mode.pick(&world, Vec3::new(0.5, 64.5, 0.5), 0.0, 0.0);
    // Destroy start: exactly one BreakingHit.
    mode.tick_interaction(&mut world, &mut player, &hit, true, false);
    assert_eq!(
        mode.take_particle_events(),
        vec![ParticleEvent::BreakingHit {
            pos: BlockPos::new(0, 64, 3),
            direction: Direction::North,
            block_id: blocks::DIRT,
        }]
    );
    // Held ticks (I3 OG ServerPlayerGameMode.tick):
    // levelEvent 2019/2020 every tick spent destroying
    // = one BreakingHit particle event per held tick
    // (hit sound only on the 2020 every-4th tick),
    // until the block breaks and the burst fires.
    let mut breaks = 0;
    let mut hits = 0;
    for _ in 0..40 {
        mode.tick_interaction(&mut world, &mut player, &hit, true, false);
        for event in mode.take_particle_events() {
            match event {
                ParticleEvent::BlockBreak { block_id, .. } => {
                    assert_eq!(block_id, blocks::DIRT);
                    breaks += 1;
                }
                ParticleEvent::BreakingHit { block_id, .. } => {
                    assert_eq!(block_id, blocks::DIRT);
                    hits += 1;
                }
                other => panic!("unexpected event {other:?}"),
            }
        }
        if breaks > 0 {
            break;
        }
    }
    assert_eq!(breaks, 1);
    // Dirt: 15 progress ticks; the breaking tick emits
    // the burst instead, so 14 held-tick hit events.
    assert_eq!(hits, 14);
}

#[test]
fn obsidian_tab_icon_and_mining_rules() {
    // OG CreativeModeTabs: obsidian is in Natural Blocks
    // only (after stone), NOT Building Blocks.
    let tabs = creative_mode_tabs::all_tabs();
    let natural = tabs[creative_mode_tabs::NATURAL_BLOCKS].display_items;
    let stone_at = natural.iter().position(|id| *id == items::STONE).unwrap();
    assert_eq!(natural[stone_at + 1], items::OBSIDIAN);
    assert!(!tabs[creative_mode_tabs::BUILDING_BLOCKS]
        .display_items
        .contains(&items::OBSIDIAN));
    // Search tab union contains it exactly once.
    let search = creative_mode_tabs::search_display_items();
    assert_eq!(
        search
            .iter()
            .filter(|s| s.get_item_id() == items::OBSIDIAN)
            .count(),
        1
    );
    // Isometric icon: 3 faces, all block/obsidian, gui
    // shades left 0.8 / right 0.6 / top 1.0.
    let faces = item_icon_faces(items::OBSIDIAN, 0.0, 0.0, 16.0);
    assert_eq!(faces.len(), 3);
    assert!(faces.iter().all(|f| f.texture == "block/obsidian"));
    let shades: Vec<f32> = faces.iter().map(|f| f.color[0]).collect();
    assert_eq!(shades, vec![0.8, 0.6, 1.0]);
    // Survival: hardness 50, requires correct tool
    // (needs_diamond_tool + mineable/pickaxe in JAR tags;
    // no diamond pickaxe item defined yet, so by hand it
    // drops nothing and takes 1/(1/50/100) = 5000 ticks =
    // 250 s; OG diamond pick speed 8 correct-tool would
    // be 8/50/30 per tick = 188 ticks = 9.4 s).
    let registries = BuiltInRegistries::bootstrap();
    let obsidian = registries.block.by_id_value(blocks::OBSIDIAN).unwrap();
    assert_eq!(obsidian.properties().destroy_time, 50.0);
    assert!(obsidian.properties().requires_correct_tool_for_drops);
    assert_eq!(obsidian.get_destroy_progress(1.0, false), 1.0 / 5000.0);
    assert_eq!(starter_drop(blocks::OBSIDIAN, false), None);
    assert_eq!(starter_drop(blocks::OBSIDIAN, true), Some(items::OBSIDIAN));
}

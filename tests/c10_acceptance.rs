//! C10 FIRST_PLAYABLE_BASE acceptance harness (master prompt
//! §9.5): one end-to-end run through the real systems, no
//! mocks of game systems — menu state machine -> create world
//! (fixed seed/name) -> verified client-data extraction ->
//! OG-traced terrain generation + lighting -> spawn ->
//! simulated input ticks (look/move/jump/land) -> raycast
//! target -> timed break -> hotbar select -> axis placement
//! -> light + dirty-section remesh -> pause tick-freeze ->
//! save-and-quit -> title -> select saved world -> load ->
//! edits/player/inventory/selected persist -> resume move.
//!
//! The tick sequence mirrors the Android loop in
//! src/android/mod.rs (menu.tick_game, player.tick, pick,
//! tick_interaction, dirty-section remesh; paused branch
//! advances neither game nor player). Host evidence only:
//! device acceptance on Jayson's Helio G96 is explicitly
//! pending (ACCEPTANCE_FIRST_PLAYABLE_BASE.md). Skips when
//! the local research JAR is absent (source zip excludes
//! research/), exactly like the C5/C9 integration tests.

use std::path::PathBuf;

use mcrust::net::minecraft::client::multiplayer::multi_player_game_mode::{
    starter_drop, MultiPlayerGameMode,
};
use mcrust::net::minecraft::client::player::local_player::LocalPlayer;
use mcrust::net::minecraft::client::renderer::block::block_state_model_set::BlockStateModelSet;
use mcrust::net::minecraft::client::renderer::chunk::section_compiler::{
    MeshWorld, SectionCompiler,
};
use mcrust::net::minecraft::core::block_pos::BlockPos;
use mcrust::net::minecraft::core::direction::{Axis, Direction};
use mcrust::net::minecraft::world::entity::player::input::Input;
use mcrust::net::minecraft::world::level::block::blocks;
use mcrust::net::minecraft::world::level::block::state::properties::property::PropertyValue;
use mcrust::net::minecraft::world::level::storage::level_storage_source::LevelStorageSource;
use mcrust::net::minecraft::world::level::storage::primary_level_data::PrimaryLevelData;
use mcrust::net::minecraft::world::phys::vec2::Vec2;
use mcrust::net::minecraft::world::phys::vec3::Vec3;
use mcrust::platform::assets::{AUDITED_CLIENT_SHA1, AUDITED_CLIENT_SIZE};
use mcrust::platform::client_data::{extract_client_data, STARTER_BLOCKS};
use mcrust::platform::menu::{AppScreen, MenuState, PendingAction};
use mcrust::platform::save;
use mcrust::platform::world::{PlayableWorld, PLAYABLE_RADIUS};

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "mcrust-c10-{name}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// One Android-loop tick: menu tick, player physics, pick,
/// interaction. Returns the pick for assertions.
fn game_tick(
    menu: &mut MenuState,
    world: &mut PlayableWorld,
    player: &mut LocalPlayer,
    mode: &mut MultiPlayerGameMode,
    break_held: bool,
    place_held: bool,
) -> mcrust::net::minecraft::world::phys::block_hit_result::BlockHitResult {
    assert!(menu.tick_game(), "tick must run while InGame");
    player.tick(world);
    let eye = player.entity().get_eye_position();
    let (yaw, pitch) = (player.living.entity.y_rot, player.living.entity.x_rot);
    let hit = mode.pick(world, eye, yaw, pitch);
    mode.tick_interaction(world, player, &hit, break_held, place_held);
    hit
}

fn settle(
    menu: &mut MenuState,
    world: &mut PlayableWorld,
    player: &mut LocalPlayer,
    mode: &mut MultiPlayerGameMode,
    ticks: usize,
) {
    player.input.key_presses = Input::EMPTY;
    player.input.move_vector = Vec2::ZERO;
    for _ in 0..ticks {
        game_tick(menu, world, player, mode, false, false);
    }
}

/// Pick the cardinal direction with the longest clear run
/// (feet + head cells air) from the player's current cell,
/// from real world state. Step height is 0.6 (C6 evidence),
/// so a one-block rise correctly blocks walking; the resume
/// step must therefore choose its direction at the restored
/// position, not reuse the spawn direction — reusing it
/// walked into rising terrain and only covered 0.39 blocks
/// in 30 ticks (diagnosed 2026-12-31, harness terrain
/// choice, not a movement bug: pre-save walk covered
/// 5.55 blocks with the same physics).
fn clear_direction(world: &PlayableWorld, player: &LocalPlayer) -> (f32, i32, i32, usize) {
    let feet = BlockPos::containing(
        player.entity().position.x,
        player.entity().position.y,
        player.entity().position.z,
    );
    let mut best: Option<(f32, i32, i32, usize)> = None;
    for (yaw, dx, dz) in [(0.0f32, 0, 1), (180.0, 0, -1), (-90.0, 1, 0), (90.0, -1, 0)] {
        let mut run = 0usize;
        for step in 1..=8 {
            // G9: also avoid descending into real water
            // (river at sea level west of spawn): no water
            // in the path column feet-2..=feet+1, so the
            // walk/jump steps stay on land as intended.
            let clear = world
                .block_state(
                    feet.get_x() + dx * step,
                    feet.get_y(),
                    feet.get_z() + dz * step,
                )
                .is_air()
                && world
                    .block_state(
                        feet.get_x() + dx * step,
                        feet.get_y() + 1,
                        feet.get_z() + dz * step,
                    )
                    .is_air()
                && {
                    // Surface under the path cell: not water
                    // and not a cliff/river drop (G9: the
                    // river east of spawn is 9 below feet).
                    let mut surface = None;
                    for dy in (-12..=1).rev() {
                        let id = world
                            .block_state(
                                feet.get_x() + dx * step,
                                feet.get_y() + dy,
                                feet.get_z() + dz * step,
                            )
                            .get_block_id();
                        if id != blocks::AIR {
                            surface = Some((dy, id));
                            break;
                        }
                    }
                    matches!(surface, Some((dy, id)) if dy >= -6 && id != blocks::WATER)
                };
            if !clear {
                break;
            }
            run = step as usize;
        }
        if best.map(|(_, _, _, r)| run > r).unwrap_or(true) {
            best = Some((yaw, dx, dz, run));
        }
    }
    let best = best.expect("four cardinal directions evaluated");
    assert!(
        best.3 >= 2,
        "a cardinal direction is clear for >=2 cells (best run {})",
        best.3
    );
    best
}

fn inventory_total(player: &LocalPlayer) -> i32 {
    (0..player.inventory.get_container_size())
        .map(|slot| player.inventory.get_item(slot).get_count())
        .sum()
}

#[test]
fn first_playable_base_acceptance_loop() {
    let jar = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("research/original/client.jar");
    if !jar.exists() {
        eprintln!("C10 SKIPPED: research client.jar absent (host acceptance not run)");
        return;
    }
    let mut steps: Vec<String> = Vec::new();
    let mut step = |text: String| {
        eprintln!("C10 PASS: {text}");
        steps.push(text);
    };

    // -- Launch state: Loading -> Title -------------------
    let mut menu = MenuState::new();
    assert_eq!(menu.screen, AppScreen::Loading);
    assert!(!menu.tick_game(), "no game tick before a world");
    menu.on_data_ready(1);
    assert_eq!(menu.screen, AppScreen::Title);
    let title_buttons = menu.buttons(480, 270);
    assert!(
        title_buttons.iter().any(|b| b.id == "singleplayer"),
        "title offers Singleplayer"
    );
    step("launch state Loading -> Title with Singleplayer".into());

    // -- Title -> SelectWorld -> CreateWorld --------------
    menu.on_button("singleplayer", 0);
    assert_eq!(menu.screen, AppScreen::SelectWorld);
    assert!(menu.saved_worlds.is_empty(), "no fake saved worlds");
    menu.on_button("create_world", 0);
    assert_eq!(menu.screen, AppScreen::CreateWorld);
    menu.on_text_input("name", "Acceptance World".to_string());
    menu.on_text_input("seed", "42".to_string());
    menu.on_button("create", 999);
    assert_eq!(menu.screen, AppScreen::Generating);
    assert_eq!(
        menu.take_pending(),
        Some(PendingAction::CreateWorld {
            name: "Acceptance World".to_string(),
            seed: 42,
            game_type: 0,
            difficulty: "normal".to_string(),
            allow_commands: false,
            generate_structures: true,
            bonus_chest: false,
        }),
        "fixed name/seed reach the platform action"
    );
    step("title -> select -> create (name 'Acceptance World', seed 42)".into());

    // -- Verified data extraction + world generation ------
    let dest = temp_dir("extract");
    let jar_bytes = std::fs::read(&jar).unwrap();
    let report =
        extract_client_data(&jar_bytes, AUDITED_CLIENT_SHA1, AUDITED_CLIENT_SIZE, &dest).unwrap();
    assert!(
        report.files > 200,
        "extracted {} OG data files",
        report.files
    );

    let mut progress_seen = false;
    let mut world = PlayableWorld::build_with_progress(&dest, 42, PLAYABLE_RADIUS, &mut |f, _| {
        if f > 0.0 && f < 1.0 {
            progress_seen = true;
        }
    })
    .unwrap();
    assert!(progress_seen, "generating progress reported");
    assert_eq!(world.chunks.chunks.len(), 25, "5x5 chunks generated");
    let spawn = world.spawn;
    assert!(spawn.get_y() > 63, "spawn above sea level: {spawn:?}");
    assert!(
        world
            .block_state(spawn.get_x(), spawn.get_y(), spawn.get_z())
            .is_air(),
        "spawn cell is air"
    );
    let ground_id = world
        .block_state(spawn.get_x(), spawn.get_y() - 1, spawn.get_z())
        .get_block_id();
    assert_ne!(ground_id, blocks::AIR, "solid ground below spawn");
    assert_ne!(ground_id, blocks::BEDROCK, "spawn ground is breakable");
    step(format!(
        "generated 5x5 chunks seed 42, spawn {spawn:?} over block id {ground_id}, lit"
    ));

    // -- Models/mesher from OG data -----------------------
    let read = |rel: &str| std::fs::read_to_string(dest.join(rel)).ok();
    let models = BlockStateModelSet::from_sources(
        &STARTER_BLOCKS,
        &|b| read(&format!("assets/minecraft/blockstates/{b}.json")),
        &|m| read(&format!("assets/minecraft/models/{m}.json")),
    )
    .unwrap();
    let mut compiler = SectionCompiler::new(models, world.registries.clone());
    compiler.set_tints([0.5, 0.7, 0.3], [0.4, 0.6, 0.2]);
    let spawn_section = (
        world.center_chunk.x(),
        spawn.get_y().div_euclid(16),
        world.center_chunk.z(),
    );
    let mesh_before =
        compiler.compile_section(&world, spawn_section.0, spawn_section.1, spawn_section.2);
    assert!(!mesh_before.quads.is_empty(), "spawn section meshes");
    step(format!(
        "OG blockstate/model meshing: spawn section {} quads",
        mesh_before.quads.len()
    ));

    // -- Enter world, spawn player ------------------------
    let mut player = LocalPlayer::new(Vec3::new(
        spawn.get_x() as f64 + 0.5,
        spawn.get_y() as f64,
        spawn.get_z() as f64 + 0.5,
    ));
    player.grant_starter_loadout();
    assert_eq!(player.inventory.get_selected_slot(), 0);
    assert_eq!(player.inventory.get_selected_item().get_count(), 64);
    let mut mode = MultiPlayerGameMode::new();
    menu.on_world_ready();
    assert_eq!(menu.screen, AppScreen::InGame);
    settle(&mut menu, &mut world, &mut player, &mut mode, 30);
    assert!(player.entity().on_ground(), "player lands at spawn");
    let ground_y = player.entity().position.y;
    assert!(
        (ground_y - spawn.get_y() as f64).abs() < 1.0,
        "settled near spawn height: {ground_y}"
    );
    step(format!(
        "entered world, landed on ground at y={ground_y:.2}"
    ));

    // -- Look + move --------------------------------------
    let (yaw, dx, dz, _run) = clear_direction(&world, &player);
    // Android look: accumulated delta applied to rotation.
    let e = &mut player.living.entity;
    let (new_yaw, new_pitch) = (e.y_rot + yaw, e.x_rot + 0.0);
    e.set_rotation(new_yaw, new_pitch);
    assert_eq!(player.living.entity.y_rot, yaw);
    let start = player.entity().position;
    player.input.move_vector = Vec2::new(0.0, 1.0);
    player.input.key_presses.forward = true;
    // G9: 15 ticks (~2.6 blocks) — 30 ticks now descends
    // into the real river west of spawn (sea level 63),
    // where the jump step would be a swim jump.
    for _ in 0..15 {
        game_tick(&mut menu, &mut world, &mut player, &mut mode, false, false);
    }
    let moved = player.entity().position;
    let along = (moved.x - start.x) * dx as f64 + (moved.z - start.z) * dz as f64;
    assert!(along > 1.0, "walked forward {along:.2} blocks (yaw {yaw})");
    step(format!(
        "look yaw {yaw} + walk forward {along:.2} blocks in 15 ticks"
    ));

    // -- Jump + land --------------------------------------
    settle(&mut menu, &mut world, &mut player, &mut mode, 20);
    assert!(player.entity().on_ground());
    let jump_base = player.entity().position.y;
    player.input.key_presses.jump = true;
    let mut apex = jump_base;
    for tick in 0..40 {
        game_tick(&mut menu, &mut world, &mut player, &mut mode, false, false);
        apex = apex.max(player.entity().position.y);
        if tick == 0 {
            player.input.key_presses.jump = false;
        }
    }
    assert!(
        apex > jump_base + 1.1 && apex < jump_base + 1.45,
        "jump apex {apex:.2} from {jump_base:.2} (OG ~1.25)"
    );
    settle(&mut menu, &mut world, &mut player, &mut mode, 20);
    assert!(player.entity().on_ground(), "landed after jump");
    assert!((player.entity().position.y - jump_base).abs() < 0.01);
    step(format!(
        "jump apex +{:.2} blocks, landed back",
        apex - jump_base
    ));

    // -- Raycast target + timed break (look down) ---------
    settle(&mut menu, &mut world, &mut player, &mut mode, 10);
    let feet = BlockPos::containing(
        player.entity().position.x,
        player.entity().position.y,
        player.entity().position.z,
    );
    // Target the solid block under the bounding box (the
    // player may stand exactly on a block boundary, where
    // the containing column is air below).
    let target = {
        let mut found = BlockPos::new(feet.get_x(), feet.get_y() - 1, feet.get_z());
        for dx in 0..=1 {
            for dz in 0..=1 {
                let candidate =
                    BlockPos::new(feet.get_x() + dx, feet.get_y() - 1, feet.get_z() + dz);
                if !world
                    .block_state(candidate.get_x(), candidate.get_y(), candidate.get_z())
                    .is_air()
                {
                    found = candidate;
                }
            }
        }
        found
    };
    let target_id = world
        .block_state(target.get_x(), target.get_y(), target.get_z())
        .get_block_id();
    assert_ne!(
        target_id,
        blocks::AIR,
        "ground below feet {feet:?} player {:?} on_ground {}",
        player.entity().position,
        player.entity().on_ground()
    );
    assert_ne!(target_id, blocks::BEDROCK);
    player.living.entity.set_rotation(0.0, 90.0);
    let eye = player.entity().get_eye_position();
    let hit = mode.pick(&world, eye, 0.0, 90.0);
    assert!(!hit.is_miss(), "crosshair targets ground block");
    assert_eq!(hit.get_direction(), Direction::Up);
    // Break the block the crosshair actually targets (the
    // player may stand on a slope boundary where the
    // containing column's ground is lower).
    let target = hit.get_block_pos();
    let target_id = world
        .block_state(target.get_x(), target.get_y(), target.get_z())
        .get_block_id();
    assert_ne!(target_id, blocks::AIR);
    assert_ne!(target_id, blocks::BEDROCK);
    assert_ne!(target_id, blocks::WATER);
    let section = (
        target.get_x().div_euclid(16),
        target.get_y().div_euclid(16),
        target.get_z().div_euclid(16),
    );
    let quads_before = compiler
        .compile_section(&world, section.0, section.1, section.2)
        .quads
        .len();
    let sky_before = world.sky_light(target.get_x(), target.get_y(), target.get_z());
    let items_before = inventory_total(&player);
    world.dirty_sections.clear();

    let mut break_ticks = 0usize;
    let mut saw_progress = false;
    while world
        .block_state(target.get_x(), target.get_y(), target.get_z())
        .get_block_id()
        != blocks::AIR
    {
        game_tick(&mut menu, &mut world, &mut player, &mut mode, true, false);
        break_ticks += 1;
        if mode.destroy_progress() > 0.0 {
            saw_progress = true;
        }
        assert!(break_ticks <= 400, "block breaks in bounded ticks (target id {target_id} at {target:?}, progress {}, player {:?})", mode.destroy_progress(), player.entity().position);
    }
    assert!(saw_progress, "destroy progress advanced before break");
    assert!(
        break_ticks > 1,
        "break is timed, not instant ({break_ticks})"
    );
    let expected_drop =
        starter_drop(target_id, true).is_some() || starter_drop(target_id, false).is_some();
    let items_after = inventory_total(&player);
    // I3 OG popResource: the drop is a world
    // ItemEntity, inventory unchanged before pickup.
    assert_eq!(items_after, items_before, "no direct-to-inventory drop");
    if expected_drop {
        assert_eq!(mode.item_entities.len(), 1, "drop entity spawned");
        assert_eq!(mode.item_entities[0].pickup_delay, 10);
    }
    step(format!(
        "targeted block id {target_id} at {target:?}, broke in {break_ticks} ticks, drop entity in world"
    ));

    // -- Light + dirty remesh after edit ------------------
    let sky_after = world.sky_light(target.get_x(), target.get_y(), target.get_z());
    assert!(
        sky_after > sky_before,
        "sky light enters broken cell: {sky_before} -> {sky_after}"
    );
    assert!(
        world.dirty_sections.contains(&section),
        "edit section marked dirty: {:?}",
        world.dirty_sections
    );
    let dirty = std::mem::take(&mut world.dirty_sections);
    let mut quads_after = quads_before;
    for key in &dirty {
        let mesh = compiler.compile_section(&world, key.0, key.1, key.2);
        if *key == section {
            quads_after = mesh.quads.len();
        }
    }
    assert_ne!(quads_after, quads_before, "remesh reflects the edit");
    step(format!(
        "relight sky {sky_before}->{sky_after}, dirty sections {dirty:?} remeshed ({quads_before}->{quads_after} quads)"
    ));

    // -- Hotbar select + axis placement -------------------
    // Player fell into the 1-deep hole; jump and place the
    // log under themselves (axis from clicked Up face = Y),
    // exactly the Android hold-to-place path.
    settle(&mut menu, &mut world, &mut player, &mut mode, 20);
    assert!(player.entity().on_ground());
    player.inventory.set_selected_slot(5); // oak_log
    assert_eq!(player.inventory.get_selected_item().get_count(), 64);
    player.living.entity.set_rotation(0.0, 90.0);
    player.input.key_presses.jump = true;
    let mut placed = false;
    for tick in 0..40 {
        game_tick(&mut menu, &mut world, &mut player, &mut mode, false, true);
        if tick == 0 {
            player.input.key_presses.jump = false;
        }
        if world
            .block_state(target.get_x(), target.get_y(), target.get_z())
            .get_block_id()
            == blocks::OAK_LOG
        {
            placed = true;
            break;
        }
    }
    assert!(placed, "oak_log placed into the hole while jumping");
    let placed_state = world.block_state(target.get_x(), target.get_y(), target.get_z());
    let log_block = world.registries.block.by_id_value(blocks::OAK_LOG).unwrap();
    assert_eq!(
        log_block.get_value(&placed_state, "axis"),
        PropertyValue::Axis(Axis::Y),
        "axis from clicked face"
    );
    assert_eq!(player.inventory.get_selected_item().get_count(), 63);
    assert!(
        world.dirty_sections.contains(&section),
        "placement marks section dirty"
    );
    let dirty = std::mem::take(&mut world.dirty_sections);
    for key in &dirty {
        let _ = compiler.compile_section(&world, key.0, key.1, key.2);
    }
    settle(&mut menu, &mut world, &mut player, &mut mode, 30);
    assert!(player.entity().on_ground(), "landed on placed log");
    step("hotbar slot 5 oak_log placed axis=Y, count 64->63, remeshed, landed on it".into());

    // Final look direction + position to persist.
    player.living.entity.set_rotation(30.0, -15.0);
    let saved_pos = player.entity().position;
    let saved_ticks = menu.game_ticks;

    // -- Pause freezes ticks ------------------------------
    assert!(menu.on_back(), "Back opens pause");
    assert_eq!(menu.screen, AppScreen::Pause);
    assert!(menu.is_paused());
    assert!(!menu.tick_game(), "paused tick does not run");
    assert_eq!(menu.game_ticks, saved_ticks, "game time frozen in pause");
    assert_eq!(
        player.entity().position,
        saved_pos,
        "player frozen in pause"
    );
    step("pause via Back: game ticks + player frozen".into());

    // -- Save-and-quit to title ---------------------------
    menu.on_button("quit_to_title", 0);
    assert_eq!(menu.take_pending(), Some(PendingAction::SaveAndQuit));
    assert_eq!(menu.screen, AppScreen::Pause, "stays until save confirms");
    let saves_root = temp_dir("saves");
    let source = LevelStorageSource::create_default(saves_root.clone());
    let world_id = source.unique_level_id("Acceptance World");
    let world_dir = saves_root.join(&world_id);
    let mut level = PrimaryLevelData::new("Acceptance World".into(), spawn, 1_700_000_000_000);
    level.game_time = menu.game_ticks as i64;
    level.initialized = true;
    let region_bytes = save::save_world(
        &world_dir,
        &level,
        42,
        &world,
        &player,
        menu.game_ticks as i64,
    )
    .unwrap();
    assert!(region_bytes > 0);
    save::write_session_lock(&world_dir).unwrap();
    menu.on_save_and_quit();
    assert_eq!(menu.screen, AppScreen::Title);
    assert!(world_dir.join("level.dat").is_file());
    assert!(world_dir
        .join("data/minecraft/world_gen_settings.dat")
        .is_file());
    step(format!(
        "save-and-quit: world '{world_id}' saved ({region_bytes} region bytes), back at title"
    ));
    drop(world);
    let _ = player; // end of pre-save player; restored below

    // -- Select saved world + load ------------------------
    menu.saved_worlds = source.load_level_summaries().unwrap();
    menu.on_button("singleplayer", 0);
    assert_eq!(menu.screen, AppScreen::SelectWorld);
    let index = menu
        .saved_worlds
        .iter()
        .position(|w| w.level_id == world_id)
        .expect("saved world listed");
    assert!(!menu.saved_worlds[index].corrupted);
    assert_eq!(menu.saved_worlds[index].level_name, "Acceptance World");
    menu.on_button(&format!("load_world_{index}"), 0);
    assert_eq!(menu.screen, AppScreen::Generating);
    assert_eq!(
        menu.take_pending(),
        Some(PendingAction::LoadWorld {
            id: world_id.clone()
        })
    );
    let meta = save::read_world_meta(&world_dir).unwrap();
    assert_eq!(meta.seed, 42);
    assert_eq!(meta.level.level_name, "Acceptance World");
    assert_eq!(meta.level.game_time, saved_ticks as i64);
    let mut reloaded = PlayableWorld::build(&dest, meta.seed, PLAYABLE_RADIUS).unwrap();
    let applied = save::apply_saved_chunks(&mut reloaded, &world_dir).unwrap();
    assert_eq!(applied, 25, "saved 5x5 chunks overlaid");
    let mut restored = LocalPlayer::new(Vec3::new(
        spawn.get_x() as f64 + 0.5,
        spawn.get_y() as f64,
        spawn.get_z() as f64 + 0.5,
    ));
    let player_save = save::read_player_save(&world_dir)
        .unwrap()
        .expect("player save present");
    player_save.apply(&mut restored, &reloaded.registries);
    menu.game_ticks = meta.level.game_time.max(0) as u64;
    menu.on_world_ready();
    assert_eq!(menu.screen, AppScreen::InGame);
    step("selected saved world from list, loaded (seed/name/time verified)".into());

    // -- Persistence assertions ---------------------------
    let persisted = reloaded.block_state(target.get_x(), target.get_y(), target.get_z());
    assert_eq!(
        persisted.get_block_id(),
        blocks::OAK_LOG,
        "placed log persists"
    );
    let log_block = reloaded
        .registries
        .block
        .by_id_value(blocks::OAK_LOG)
        .unwrap();
    assert_eq!(
        log_block.get_value(&persisted, "axis"),
        PropertyValue::Axis(Axis::Y),
        "log axis state persists"
    );
    assert!(
        (restored.entity().position.x - saved_pos.x).abs() < 1e-9
            && (restored.entity().position.y - saved_pos.y).abs() < 1e-9
            && (restored.entity().position.z - saved_pos.z).abs() < 1e-9,
        "player position persists: {:?} vs {saved_pos:?}",
        restored.entity().position
    );
    assert_eq!(restored.living.entity.y_rot, 30.0);
    assert_eq!(restored.living.entity.x_rot, -15.0);
    assert_eq!(restored.inventory.get_selected_slot(), 5);
    assert_eq!(restored.inventory.get_selected_item().get_count(), 63);
    assert_eq!(
        inventory_total(&restored),
        items_after - 1,
        "inventory total persists (log consumed; drop stayed an entity)"
    );
    step("edits + player pos/rotation + inventory/selected persist after reload".into());

    // -- Resume movement ----------------------------------
    let mut mode = MultiPlayerGameMode::new();
    settle(&mut menu, &mut reloaded, &mut restored, &mut mode, 20);
    assert!(restored.entity().on_ground());
    // Choose direction at the restored position (see
    // clear_direction docs): the spawn direction is blocked
    // by rising terrain here.
    let (yaw, dx, dz, _run) = clear_direction(&reloaded, &restored);
    restored.living.entity.set_rotation(yaw, 0.0);
    let resume_start = restored.entity().position;
    restored.input.move_vector = Vec2::new(0.0, 1.0);
    restored.input.key_presses.forward = true;
    for _ in 0..30 {
        game_tick(
            &mut menu,
            &mut reloaded,
            &mut restored,
            &mut mode,
            false,
            false,
        );
    }
    let resume_moved = restored.entity().position;
    let resume_along = (resume_moved.x - resume_start.x) * dx as f64
        + (resume_moved.z - resume_start.z) * dz as f64;
    assert!(
        resume_along > 0.5,
        "movement resumes after reload ({resume_along:.2} blocks)"
    );
    step(format!(
        "resumed play after reload, walked {resume_along:.2} blocks"
    ));

    eprintln!("C10 acceptance: {} steps passed", steps.len());
    let _ = std::fs::remove_dir_all(&dest);
    let _ = std::fs::remove_dir_all(&saves_root);
}

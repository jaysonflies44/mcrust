//! C9 save/load tests (transcription/round-trip derived from
//! OG decompiled classes + JAR data, tools/evidence_c9.py;
//! not a Java oracle, device unverified).

use std::path::PathBuf;

use mcrust::net::minecraft::client::options::Options;
use mcrust::net::minecraft::core::block_pos::BlockPos;
use mcrust::net::minecraft::nbt::byte_tag::ByteTag;
use mcrust::net::minecraft::nbt::compound_tag::CompoundTag;
use mcrust::net::minecraft::nbt::double_tag::DoubleTag;
use mcrust::net::minecraft::nbt::float_tag::FloatTag;
use mcrust::net::minecraft::nbt::int_tag::IntTag;
use mcrust::net::minecraft::nbt::list_tag::ListTag;
use mcrust::net::minecraft::nbt::long_tag::LongTag;
use mcrust::net::minecraft::nbt::nbt_accounter::NbtAccounter;
use mcrust::net::minecraft::nbt::nbt_io;
use mcrust::net::minecraft::nbt::short_tag::ShortTag;
use mcrust::net::minecraft::nbt::string_tag::{
    decode_modified_utf8, encode_modified_utf8, StringTag,
};
use mcrust::net::minecraft::nbt::tag::Tag;
use mcrust::net::minecraft::world::level::chunk::storage::region_file::{RegionFile, VERSION_NONE};
use mcrust::net::minecraft::world::level::chunk_pos::ChunkPos;
use mcrust::net::minecraft::world::level::storage::level_storage_source::{
    read_level_data, save_level_data, LevelStorageSource,
};
use mcrust::net::minecraft::world::level::storage::primary_level_data::PrimaryLevelData;
use mcrust::platform::deflate::{gzip_compress, gzip_decompress, zlib_compress};
use mcrust::platform::inflate::zlib_decompress;
use mcrust::platform::menu::{AppScreen, MenuState, PendingAction};
use mcrust::platform::save;

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "mcrust-c9-{name}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn nbt_round_trip_all_tag_types_and_nesting() {
    let mut inner = CompoundTag::new();
    inner.put_string("nested", "value");
    let mut root = CompoundTag::new();
    root.put_byte("byte", -5);
    root.put_short("short", -300);
    root.put_int("int", 123456);
    root.put_long("long", -9_000_000_000);
    root.put_float("float", 1.5);
    root.put_double("double", -2.25);
    root.put_byte_array("bytes", vec![1, -2, 3]);
    root.put_string("string", "hello");
    root.put_int_array("ints", vec![4, 5, 6]);
    root.put_long_array("longs", vec![7, 8, 9]);
    root.put_compound("compound", inner);
    let mut list = ListTag::new();
    list.add(Tag::Int(IntTag::value_of(1)));
    list.add(Tag::Int(IntTag::value_of(2)));
    root.put_list("list", list);

    let bytes = nbt_io::write(&root).unwrap();
    assert_eq!(bytes[0], 10, "root compound id");
    assert_eq!(&bytes[1..3], &[0, 0], "empty root name");
    let back = nbt_io::read(&bytes, &mut NbtAccounter::unlimited_heap()).unwrap();
    assert_eq!(back.get_byte_or("byte", 0), -5);
    assert_eq!(back.get_short_or("short", 0), -300);
    assert_eq!(back.get_int_or("int", 0), 123456);
    assert_eq!(back.get_long_or("long", 0), -9_000_000_000);
    assert_eq!(back.get_float_or("float", 0.0), 1.5);
    assert_eq!(back.get_double_or("double", 0.0), -2.25);
    assert_eq!(back.get_byte_array("bytes").unwrap(), &[1, -2, 3]);
    assert_eq!(back.get_string_or("string", ""), "hello");
    assert_eq!(back.get_int_array("ints").unwrap(), &[4, 5, 6]);
    assert_eq!(back.get_long_array("longs").unwrap(), &[7, 8, 9]);
    assert_eq!(
        back.get_compound("compound")
            .unwrap()
            .get_string_or("nested", ""),
        "value"
    );
    assert_eq!(back.get_list("list").unwrap().size(), 2);

    // Compressed form is gzip.
    let compressed = nbt_io::write_compressed(&root).unwrap();
    assert_eq!(&compressed[..3], &[0x1f, 0x8b, 8]);
    let back = nbt_io::read_compressed(&compressed, &mut NbtAccounter::unlimited_heap()).unwrap();
    assert_eq!(back.get_int_or("int", 0), 123456);
}

#[test]
fn nbt_heterogeneous_list_wraps_and_unwraps() {
    let mut root = CompoundTag::new();
    let mut list = ListTag::new();
    list.add(Tag::Int(IntTag::value_of(7)));
    list.add(Tag::String(StringTag::value_of("x".into())));
    list.add(Tag::Long(LongTag::value_of(9)));
    root.put_list("mixed", list);
    let bytes = nbt_io::write(&root).unwrap();
    let back = nbt_io::read(&bytes, &mut NbtAccounter::unlimited_heap()).unwrap();
    let mixed = back.get_list("mixed").unwrap();
    assert_eq!(mixed.size(), 3);
    assert_eq!(mixed.get(0).unwrap().as_int(), Some(7));
    assert_eq!(mixed.get(1).unwrap().as_string(), Some("x"));
    assert_eq!(mixed.get(2).unwrap().as_long(), Some(9));
}

#[test]
fn nbt_accounter_quota_and_depth_limits() {
    let mut root = CompoundTag::new();
    root.put_string("big", &"x".repeat(10_000));
    let bytes = nbt_io::write(&root).unwrap();
    assert!(nbt_io::read(&bytes, &mut NbtAccounter::create(100)).is_err());

    // Depth: nested compounds beyond 512 must error.
    let mut deep = CompoundTag::new();
    deep.put_int("leaf", 1);
    for _ in 0..600 {
        let mut parent = CompoundTag::new();
        parent.put_compound("child", deep);
        deep = parent;
    }
    let bytes = nbt_io::write(&deep).unwrap();
    assert!(nbt_io::read(&bytes, &mut NbtAccounter::unlimited_heap()).is_err());
}

#[test]
fn modified_utf8_edge_cases() {
    assert_eq!(encode_modified_utf8("\0"), vec![0xc0, 0x80]);
    assert_eq!(decode_modified_utf8(&[0xc0, 0x80]).unwrap(), "\0");
    // Two-byte character.
    let encoded = encode_modified_utf8("é");
    assert_eq!(decode_modified_utf8(&encoded).unwrap(), "é");
    // Astral character: two 3-byte surrogate halves, never
    // 4-byte UTF-8.
    let encoded = encode_modified_utf8("😀");
    assert_eq!(encoded.len(), 6);
    assert!(encoded.iter().all(|b| b & 0xf8 != 0xf0));
    assert_eq!(decode_modified_utf8(&encoded).unwrap(), "😀");
    // 4-byte UTF-8 form rejected.
    assert!(decode_modified_utf8(&[0xf0, 0x9f, 0x98, 0x80]).is_err());
}

#[test]
fn gzip_zlib_round_trip() {
    let data: Vec<u8> = (0..50_000u32).map(|i| (i % 251) as u8).collect();
    assert_eq!(gzip_decompress(&gzip_compress(&data)).unwrap(), data);
    assert_eq!(zlib_decompress(&zlib_compress(&data)).unwrap(), data);
    assert_eq!(
        gzip_decompress(&gzip_compress(&[])).unwrap(),
        Vec::<u8>::new()
    );
}

#[test]
fn region_write_read_rewrite_clear_reopen() {
    let dir = temp_dir("region");
    let path = dir.join("r.0.0.mca");
    let pos = ChunkPos::new(1, 2);
    let mut region = RegionFile::open(&path, &dir, false).unwrap();
    assert!(!region.has_chunk(pos));
    assert_eq!(region.read_chunk(pos).unwrap(), None);
    region.write_chunk(pos, b"chunk-nbt-one").unwrap();
    assert!(region.has_chunk(pos));
    assert_eq!(region.read_chunk(pos).unwrap().unwrap(), b"chunk-nbt-one");
    // Header: offset entry nonzero, timestamp nonzero.
    let raw = std::fs::read(&path).unwrap();
    let index = RegionFile::offset_index(pos);
    let offset = i32::from_be_bytes(raw[index * 4..index * 4 + 4].try_into().unwrap());
    assert_ne!(offset, 0);
    let ts_index = 4096 + index * 4;
    let timestamp = i32::from_be_bytes(raw[ts_index..ts_index + 4].try_into().unwrap());
    assert!(timestamp > 0);
    // Rewrite allocates fresh sectors, then frees old.
    region.write_chunk(pos, b"chunk-nbt-two-longer").unwrap();
    assert_eq!(
        region.read_chunk(pos).unwrap().unwrap(),
        b"chunk-nbt-two-longer"
    );
    region.close().unwrap();

    let mut region = RegionFile::open(&path, &dir, false).unwrap();
    assert_eq!(
        region.read_chunk(pos).unwrap().unwrap(),
        b"chunk-nbt-two-longer"
    );
    region.clear(pos).unwrap();
    assert!(!region.has_chunk(pos));
    assert_eq!(region.read_chunk(pos).unwrap(), None);
    region.close().unwrap();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn region_external_mcc_oversized_and_stale_cleanup() {
    let dir = temp_dir("external");
    let path = dir.join("r.0.0.mca");
    let pos = ChunkPos::new(3, 4);
    let payload = vec![7u8; 1_100_000];
    let mut region = RegionFile::open(&path, &dir, false).unwrap();
    region
        .write_chunk_payload(pos, VERSION_NONE, &payload)
        .unwrap();
    let external = dir.join("c.3.4.mcc");
    assert!(external.is_file(), "external .mcc written");
    assert_eq!(region.read_chunk(pos).unwrap().unwrap(), payload);
    // Rewrite small internal chunk: stale .mcc removed.
    region.write_chunk(pos, b"small").unwrap();
    assert!(!external.exists(), "stale .mcc removed");
    assert_eq!(region.read_chunk(pos).unwrap().unwrap(), b"small");
    region.close().unwrap();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn level_dat_round_trip_and_old_fallback() {
    let dir = temp_dir("level");
    let mut level = PrimaryLevelData::new("My World".into(), BlockPos::new(10, 70, -5), 123456789);
    level.game_time = 4242;
    level.initialized = true;
    save_level_data(&dir, &level).unwrap();
    assert!(dir.join("level.dat").is_file());
    let back = read_level_data(&dir).unwrap();
    assert_eq!(back.level_name, "My World");
    assert_eq!(back.spawn, BlockPos::new(10, 70, -5));
    assert_eq!(back.game_time, 4242);
    assert_eq!(back.last_played, 123456789);
    assert_eq!(back.game_type, 0);
    assert_eq!(back.difficulty, "normal");
    assert!(back.initialized);

    // Root shape: {Data:{... version:19133, DataVersion:5141}}.
    let root =
        nbt_io::read_compressed_path(&dir.join("level.dat"), &mut NbtAccounter::unlimited_heap())
            .unwrap();
    let data = root.get_compound("Data").unwrap();
    assert_eq!(data.get_int_or("version", 0), 19133);
    assert_eq!(data.get_int_or("DataVersion", 0), 5141);
    assert_eq!(data.get_string_or("LevelName", ""), "My World");

    // Second save rotates level.dat_old; corrupting level.dat
    // falls back to it. Corrupting both errors clearly.
    level.level_name = "Renamed".into();
    save_level_data(&dir, &level).unwrap();
    assert!(dir.join("level.dat_old").is_file());
    std::fs::write(dir.join("level.dat"), b"not gzip").unwrap();
    let back = read_level_data(&dir).unwrap();
    assert_eq!(back.level_name, "My World", "fallback to level.dat_old");
    std::fs::write(dir.join("level.dat_old"), b"also bad").unwrap();
    assert!(read_level_data(&dir).is_err());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn world_list_parsing_sorting_and_corrupt_entry() {
    let saves = temp_dir("saves");
    for (id, name, played) in [
        ("alpha", "Alpha", 1000i64),
        ("beta", "Beta", 3000),
        ("gamma", "Gamma", 3000),
    ] {
        let world_dir = saves.join(id);
        std::fs::create_dir_all(&world_dir).unwrap();
        let level = PrimaryLevelData::new(name.into(), BlockPos::ZERO, played);
        save_level_data(&world_dir, &level).unwrap();
    }
    // Corrupt world: listed, flagged, never hidden.
    let corrupt = saves.join("broken");
    std::fs::create_dir_all(&corrupt).unwrap();
    std::fs::write(corrupt.join("level.dat"), b"garbage").unwrap();
    // Non-world directory ignored.
    std::fs::create_dir_all(saves.join("notaworld")).unwrap();

    let source = LevelStorageSource::create_default(saves.clone());
    let summaries = source.load_level_summaries().unwrap();
    let ids: Vec<&str> = summaries.iter().map(|s| s.level_id.as_str()).collect();
    assert_eq!(ids.len(), 4, "{ids:?}");
    // Corrupt summary lastPlayed falls back to level.dat
    // mtime (OG), so it sorts first here; valid worlds sort
    // lastPlayed desc, then levelId asc.
    assert_eq!(
        &ids[1..],
        &["beta", "gamma", "alpha"],
        "lastPlayed desc, id asc"
    );
    let broken = summaries.iter().find(|s| s.level_id == "broken").unwrap();
    assert!(broken.corrupted);
    assert!(!ids.contains(&"notaworld"));
    let _ = std::fs::remove_dir_all(&saves);
}

#[test]
fn options_round_trip_unknown_preserved_and_clamped() {
    let dir = temp_dir("options");
    let path = dir.join("options.txt");
    std::fs::write(
        &path,
        "version:5141\nfov:9.0\nguiScale:3\nmouseSensitivity:0.25\nunknownKey:keepme\nbadline\n",
    )
    .unwrap();
    let (options, unknown) = save::load_options(&path);
    assert_eq!(options.fov, 110, "clamped to OG range");
    assert_eq!(options.gui_scale, 3);
    assert_eq!(options.sensitivity, 0.25);
    assert_eq!(unknown, vec![("unknownKey".into(), "keepme".into())]);

    let mut changed = Options::new();
    changed.fov = 90;
    changed.sensitivity = 0.75;
    changed.gui_scale = 2;
    save::save_options(&path, &changed, &unknown).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.starts_with("version:5141\n"), "{text}");
    assert!(text.contains("fov:0.5\n"), "OG fov double encoding: {text}");
    assert!(text.contains("unknownKey:keepme\n"), "unknown preserved");
    let (back, _) = save::load_options(&path);
    assert_eq!(back.fov, 90);
    assert_eq!(back.sensitivity, 0.75);
    assert_eq!(back.gui_scale, 2);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn menu_save_load_actions() {
    let mut m = MenuState::new();
    m.on_data_ready(1);
    // Valid saved world queues LoadWorld; corrupt does not.
    let summary = |id: &str, corrupted: bool| {
        mcrust::net::minecraft::world::level::storage::level_summary::LevelSummary {
            level_id: id.into(),
            level_name: id.into(),
            last_played: 1,
            game_type: 0,
            hardcore: false,
            corrupted,
            allow_commands: false,
            version_name: "26.4.1".into(),
            has_icon: false,
            path: PathBuf::from(id),
        }
    };
    m.saved_worlds = vec![summary("good", false), summary("bad", true)];
    m.on_button("singleplayer", 0);
    m.on_button("load_world_1", 0);
    assert_eq!(m.screen, AppScreen::SelectWorld);
    assert_eq!(m.take_pending(), None);
    m.on_button("load_world_0", 0);
    assert_eq!(m.screen, AppScreen::Generating);
    assert_eq!(
        m.take_pending(),
        Some(PendingAction::LoadWorld { id: "good".into() })
    );
    // Options change queues SaveOptions.
    m.on_load_failed("nope".into());
    m.on_button("back", 0);
    m.on_button("options", 0);
    m.on_button("fov", 0);
    assert_eq!(m.take_pending(), Some(PendingAction::SaveOptions));
    // Autosave only when due, InGame, nothing pending.
    m.on_button("done", 0);
    assert!(!m.maybe_queue_autosave());
}

#[test]
fn full_loop_generate_edit_save_reload_persists() {
    use mcrust::net::minecraft::client::multiplayer::multi_player_game_mode::InteractionWorld;
    use mcrust::net::minecraft::client::player::local_player::LocalPlayer;
    use mcrust::net::minecraft::world::item::item_stack::ItemStack;
    use mcrust::net::minecraft::world::level::block_getter::BlockGetter;
    use mcrust::net::minecraft::world::phys::vec3::Vec3;
    use mcrust::platform::assets::{AUDITED_CLIENT_SHA1, AUDITED_CLIENT_SIZE};
    use mcrust::platform::client_data::extract_client_data;
    use mcrust::platform::world::{PlayableWorld, PLAYABLE_RADIUS};

    let jar = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("research/original/client.jar");
    if !jar.exists() {
        eprintln!("skipping: research client.jar absent");
        return;
    }
    let dest = temp_dir("c9-extract");
    let jar_bytes = std::fs::read(&jar).unwrap();
    extract_client_data(&jar_bytes, AUDITED_CLIENT_SHA1, AUDITED_CLIENT_SIZE, &dest).unwrap();

    let mut world = PlayableWorld::build(&dest, 42, PLAYABLE_RADIUS).unwrap();
    let spawn = world.spawn;
    let stone_pos = BlockPos::new(spawn.get_x(), spawn.get_y() + 6, spawn.get_z());
    let log_pos = BlockPos::new(spawn.get_x() + 1, spawn.get_y() + 6, spawn.get_z());
    let stone = world
        .registries
        .block_by_name("stone")
        .unwrap()
        .default_block_state();
    assert!(InteractionWorld::set_block_state(
        &mut world,
        stone_pos,
        stone.clone()
    ));
    // Non-default state: oak_log axis=x (state index differs
    // from default); palette must carry {id, properties}.
    let log_block = world.registries.block_by_name("oak_log").unwrap();
    let default_log = log_block.default_block_state();
    let mut axis_log = default_log.clone();
    for i in 0..64 {
        let candidate = log_block.state_at(i);
        if candidate.state_index() != default_log.state_index() {
            axis_log = candidate;
            break;
        }
    }
    assert_ne!(axis_log.state_index(), default_log.state_index());
    assert!(InteractionWorld::set_block_state(
        &mut world,
        log_pos,
        axis_log.clone()
    ));

    let mut player = LocalPlayer::new(Vec3::new(
        spawn.get_x() as f64 + 0.5,
        spawn.get_y() as f64 + 2.0,
        spawn.get_z() as f64 + 0.5,
    ));
    player.grant_starter_loadout();
    let glass_item = world
        .registries
        .item_by_name("glass")
        .unwrap()
        .registry_id();
    player
        .inventory
        .set_item(20, ItemStack::new(glass_item, 17));
    player.inventory.set_selected_slot(3);
    player.living.entity.set_rotation(45.0, -10.0);

    let world_dir = temp_dir("c9-world");
    let mut level = PrimaryLevelData::new("Loop World".into(), spawn, 999);
    level.game_time = 777;
    level.initialized = true;
    let region_bytes = save::save_world(&world_dir, &level, 42, &world, &player, 777).unwrap();
    assert!(region_bytes > 0);
    assert!(world_dir.join("level.dat").is_file());
    assert!(world_dir
        .join("data/minecraft/world_gen_settings.dat")
        .is_file());
    assert!(world_dir
        .join("dimensions/minecraft/overworld/region")
        .is_dir());
    assert!(world_dir
        .join("players/data")
        .join(format!("{}.dat", save::player_uuid_string()))
        .is_file());

    // Reload: fresh generation + saved overlay.
    let meta = save::read_world_meta(&world_dir).unwrap();
    assert_eq!(meta.seed, 42);
    assert_eq!(meta.level.level_name, "Loop World");
    assert_eq!(meta.level.game_time, 777);
    let mut reloaded = PlayableWorld::build(&dest, meta.seed, PLAYABLE_RADIUS).unwrap();
    let applied = save::apply_saved_chunks(&mut reloaded, &world_dir).unwrap();
    assert_eq!(applied, 25, "5x5 chunks applied");
    assert_eq!(
        BlockGetter::get_block_state(&reloaded, stone_pos).get_block_id(),
        stone.get_block_id()
    );
    let reloaded_log = BlockGetter::get_block_state(&reloaded, log_pos);
    assert_eq!(reloaded_log.get_block_id(), axis_log.get_block_id());
    assert_eq!(
        reloaded_log.state_index(),
        axis_log.state_index(),
        "non-default oak_log state persists via palette properties"
    );

    let player_save = save::read_player_save(&world_dir).unwrap().unwrap();
    assert_eq!(player_save.selected_slot, 3);
    assert_eq!(player_save.yaw, 45.0);
    assert_eq!(player_save.pitch, -10.0);
    let mut restored = LocalPlayer::new(Vec3::new(0.0, 0.0, 0.0));
    player_save.apply(&mut restored, &reloaded.registries);
    assert_eq!(restored.inventory.get_selected_slot(), 3);
    assert_eq!(restored.inventory.get_item(20).get_count(), 17);
    assert_eq!(restored.inventory.get_item(20).get_item_id(), glass_item);
    assert!((restored.living.entity.position.y - (spawn.get_y() as f64 + 2.0)).abs() < 1e-9);

    // Corrupt region chunk errors, never silent regeneration.
    let region_file = std::fs::read_dir(world_dir.join("dimensions/minecraft/overworld/region"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let mut raw = std::fs::read(&region_file).unwrap();
    // Corrupt first chunk record length to an impossible value.
    raw[8192..8196].copy_from_slice(&i32::MAX.to_be_bytes());
    std::fs::write(&region_file, raw).unwrap();
    let mut again = PlayableWorld::build(&dest, 42, PLAYABLE_RADIUS).unwrap();
    assert!(save::apply_saved_chunks(&mut again, &world_dir).is_err());

    let _ = std::fs::remove_dir_all(&dest);
    let _ = std::fs::remove_dir_all(&world_dir);
}

// Keep primitive tag constructors referenced for id checks.
#[test]
fn primitive_tag_ids() {
    assert_eq!(Tag::Byte(ByteTag::value_of(1)).get_id(), 1);
    assert_eq!(Tag::Short(ShortTag::value_of(1)).get_id(), 2);
    assert_eq!(Tag::Int(IntTag::value_of(1)).get_id(), 3);
    assert_eq!(Tag::Long(LongTag::value_of(1)).get_id(), 4);
    assert_eq!(Tag::Float(FloatTag::value_of(1.0)).get_id(), 5);
    assert_eq!(Tag::Double(DoubleTag::value_of(1.0)).get_id(), 6);
}

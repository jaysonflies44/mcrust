//! C2 tests: coordinates, bit storage, palettes, sections, chunk,
//! heightmaps. Expected values hand-derived from decompiled OG
//! 26.4.1 classes + JAR data (tools/evidence_c2.py) —
//! transcription-derived, not a Java oracle (host Java 17 cannot run
//! the Java 25 client).

use mcrust::net::minecraft::core::block_pos::BlockPos;
use mcrust::net::minecraft::core::direction::Direction;
use mcrust::net::minecraft::core::id_map::VecIdMap;
use mcrust::net::minecraft::core::registries::built_in_registries::BuiltInRegistries;
use mcrust::net::minecraft::core::section_pos::SectionPos;
use mcrust::net::minecraft::util::bit_storage::BitStorage;
use mcrust::net::minecraft::util::simple_bit_storage::SimpleBitStorage;
use mcrust::net::minecraft::util::zero_bit_storage::ZeroBitStorage;
use mcrust::net::minecraft::world::level::block::state::properties::property::PropertyValue;
use mcrust::net::minecraft::world::level::chunk::level_chunk::LevelChunk;
use mcrust::net::minecraft::world::level::chunk::level_chunk_section::LevelChunkSection;
use mcrust::net::minecraft::world::level::chunk::paletted_container::PalettedContainer;
use mcrust::net::minecraft::world::level::chunk::paletted_container_factory::PalettedContainerFactory;
use mcrust::net::minecraft::world::level::chunk::paletted_container_ro::PalettedContainerRO;
use mcrust::net::minecraft::world::level::chunk::strategy::Strategy;
use mcrust::net::minecraft::world::level::chunk_pos::ChunkPos;
use mcrust::net::minecraft::world::level::dimension::dimension_type::DimensionType;
use mcrust::net::minecraft::world::level::level_height_accessor::{
    LevelHeightAccessor, LevelHeightAccessorImpl,
};
use mcrust::net::minecraft::world::level::levelgen::heightmap::Types;

fn factory() -> (BuiltInRegistries, PalettedContainerFactory) {
    let reg = BuiltInRegistries::bootstrap();
    let factory = PalettedContainerFactory::create(&reg, 68, 1);
    (reg, factory)
}

fn overworld_accessor() -> LevelHeightAccessorImpl {
    // JAR data/minecraft/dimension_type/overworld.json: min_y -64,
    // height 384 (tools/evidence_c2.py).
    LevelHeightAccessorImpl::create(-64, 384)
}

#[test]
fn block_pos_packing_roundtrip_and_layout() {
    // OG layout: x<<38 | z<<12 | y (26/12/26 bits).
    assert_eq!(
        BlockPos::new(1, 2, 3).as_long(),
        (1i64 << 38) | (3 << 12) | 2
    );
    for (x, y, z) in [
        (0, 0, 0),
        (-1, -1, -1),
        (33554431, 2047, -33554432),
        (-33554432, -2048, 33554431),
        (-12345, -64, 6789),
    ] {
        let pos = BlockPos::new(x, y, z);
        let back = BlockPos::of(pos.as_long());
        assert_eq!((back.get_x(), back.get_y(), back.get_z()), (x, y, z));
    }
}

#[test]
fn section_and_chunk_coords_negative() {
    assert_eq!(SectionPos::block_to_section_coord(-1), -1);
    assert_eq!(SectionPos::block_to_section_coord(-16), -1);
    assert_eq!(SectionPos::block_to_section_coord(-17), -2);
    assert_eq!(SectionPos::block_to_section_coord(15), 0);
    assert_eq!(SectionPos::section_relative(-1), 15);
    assert_eq!(SectionPos::section_relative(-16), 0);
    assert_eq!(SectionPos::section_to_block_coord(-4), -64);
    let section = SectionPos::of_xyz(-3, -4, 7);
    let back = SectionPos::of_long(section.as_long());
    assert_eq!(back, section);
    let chunk = ChunkPos::containing(BlockPos::new(-1, 0, -17));
    assert_eq!((chunk.x(), chunk.z()), (-1, -2));
    let packed = ChunkPos::new(-5, 9);
    assert_eq!(ChunkPos::unpack(packed.pack()), packed);
}

#[test]
fn dimension_height_overworld() {
    let dim = DimensionType::new(1.0, -64, 384, 384);
    assert_eq!(dim.get_max_y(), 319);
    assert_eq!(dim.get_sections_count(), 24);
    assert_eq!(dim.get_min_section_y(), -4);
    assert_eq!(dim.get_max_section_y(), 19);
    assert_eq!(dim.get_section_index(-64), 0);
    assert_eq!(dim.get_section_index(319), 23);
    assert_eq!(dim.get_section_index(-1), 3);
    assert!(dim.is_inside_build_height(-64));
    assert!(dim.is_outside_build_height(320));
}

#[test]
#[should_panic(expected = "height has to be multiple of 16")]
fn dimension_validation_message() {
    DimensionType::new(1.0, 0, 100, 100);
}

#[test]
fn bit_storage_roundtrip_all_widths() {
    for bits in 1..=32 {
        let size = 4096;
        let mut storage = SimpleBitStorage::new(bits, size);
        assert_eq!(storage.values_per_long(), 64 / bits);
        let mask = if bits == 32 {
            u32::MAX
        } else {
            (1u32 << bits) - 1
        };
        for i in 0..size {
            let value = ((i as u32).wrapping_mul(2654435761) >> 8) & mask;
            storage.set(i, value as i32);
        }
        for i in 0..size {
            let value = ((i as u32).wrapping_mul(2654435761) >> 8) & mask;
            assert_eq!(storage.get(i), value as i32, "bits {bits} index {i}");
        }
    }
    let mut zero = ZeroBitStorage::new(4096);
    zero.set(10, 0);
    assert_eq!(zero.get(10), 0);
    assert_eq!(zero.get_bits(), 0);
}

#[test]
fn palette_growth_thresholds_block_states() {
    // Global map of 1024 ids -> global bits ceillog2(1024)=10.
    let strategy = Strategy::create_for_block_states(std::sync::Arc::new(VecIdMap::new(
        (0..1024).collect::<Vec<i32>>(),
    )));
    let mut container = PalettedContainer::new(0, strategy);
    assert_eq!(container.bits_per_entry(), 0);
    let set_distinct = |container: &mut PalettedContainer<i32>, count: i32| {
        for v in 1..count {
            let x = v & 15;
            let z = (v >> 4) & 15;
            let y = (v >> 8) & 15;
            container.set(x, y, z, v);
        }
    };
    set_distinct(&mut container, 2);
    // 1..=4 entry bits -> FOUR_BITS_LINEAR (bits in memory 4).
    assert_eq!(container.bits_per_entry(), 4);
    set_distinct(&mut container, 16);
    assert_eq!(container.bits_per_entry(), 4);
    set_distinct(&mut container, 17);
    assert_eq!(container.bits_per_entry(), 5);
    set_distinct(&mut container, 32);
    assert_eq!(container.bits_per_entry(), 5);
    set_distinct(&mut container, 33);
    assert_eq!(container.bits_per_entry(), 6);
    set_distinct(&mut container, 256);
    assert_eq!(container.bits_per_entry(), 8);
    set_distinct(&mut container, 257);
    assert_eq!(container.bits_per_entry(), 10);
    for v in 0..257 {
        let x = v & 15;
        let z = (v >> 4) & 15;
        let y = (v >> 8) & 15;
        assert_eq!(container.get(x, y, z), v);
    }
}

#[test]
fn palette_pack_unpack_roundtrip_and_errors() {
    let strategy = Strategy::create_for_block_states(std::sync::Arc::new(VecIdMap::new(
        (0..64).collect::<Vec<i32>>(),
    )));
    let mut container = PalettedContainer::new(3, strategy.clone());
    container.set(1, 2, 3, 7);
    container.set(15, 15, 15, 9);
    let packed = container.pack(&strategy);
    let restored = PalettedContainer::unpack(strategy.clone(), &packed).unwrap();
    assert_eq!(restored.get(0, 0, 0), 3);
    assert_eq!(restored.get(1, 2, 3), 7);
    assert_eq!(restored.get(15, 15, 15), 9);

    let mut bad = packed.clone();
    bad.bits_per_entry = 7;
    let err = PalettedContainer::unpack(strategy.clone(), &bad)
        .err()
        .unwrap();
    assert!(err.contains("Invalid bit count"), "{err}");

    let mut missing = packed;
    missing.storage = None;
    let err = PalettedContainer::unpack(strategy, &missing).err().unwrap();
    assert_eq!(err, "Missing values for non-zero storage");
}

#[test]
fn section_counts_track_og_semantics() {
    let (reg, factory) = factory();
    let mut section = LevelChunkSection::from_factory(&factory);
    assert!(section.has_only_air());
    let stone = reg.block_by_name("stone").unwrap().default_block_state();
    section.set_block_state_default(0, 0, 0, stone);
    assert_eq!(section.non_empty_block_count(), 1);
    assert_eq!(section.ticking_block_count(), 0);
    // Default oak_leaves: distance=7, persistent=false -> randomly
    // ticking (LeavesBlock.isRandomlyTicking); not waterlogged.
    let leaves_block = reg.block_by_name("oak_leaves").unwrap();
    let leaves = leaves_block.default_block_state();
    section.set_block_state_default(1, 0, 0, leaves);
    assert_eq!(section.non_empty_block_count(), 2);
    assert_eq!(section.ticking_block_count(), 1);
    assert_eq!(section.fluid_count(), 0);
    // Waterlogged leaves carry water (fluid count, not ticking).
    let wet = leaves_block.set_value(
        &leaves_block.default_block_state(),
        "waterlogged",
        PropertyValue::Boolean(true),
    );
    section.set_block_state_default(2, 0, 0, wet);
    assert_eq!(section.fluid_count(), 1);
    assert_eq!(section.ticking_fluid_count(), 0);
    let air = reg.block_by_name("air").unwrap().default_block_state();
    section.set_block_state_default(1, 0, 0, air);
    assert_eq!(section.non_empty_block_count(), 2);
    assert_eq!(section.ticking_block_count(), 1);
    section.recalc_block_counts();
    assert_eq!(section.non_empty_block_count(), 2);
    assert_eq!(section.fluid_count(), 1);
}

#[test]
fn chunk_get_set_across_sections_and_heightmaps() {
    let (reg, factory) = factory();
    let mut chunk = LevelChunk::new(ChunkPos::new(-2, 3), overworld_accessor(), &factory);
    assert_eq!(chunk.access().get_sections().len(), 24);
    let stone = reg.block_by_name("stone").unwrap().default_block_state();
    let air = reg.block_by_name("air").unwrap().default_block_state();
    // wasEmpty && air -> None.
    assert!(chunk
        .set_block_state(BlockPos::new(-32, 64, 48), air.clone(), 3)
        .is_none());
    let old = chunk.set_block_state(BlockPos::new(-32, 64, 48), stone.clone(), 3);
    assert_eq!(old, Some(air.clone()));
    // Same state -> None.
    assert!(chunk
        .set_block_state(BlockPos::new(-32, 64, 48), stone.clone(), 3)
        .is_none());
    assert_eq!(chunk.get_block_state(BlockPos::new(-32, 64, 48)), stone);
    assert_eq!(chunk.get_height(Types::MotionBlocking, 0, 0), 64);
    assert_eq!(chunk.get_height(Types::WorldSurface, 0, 0), 64);
    // Leaves above: WORLD_SURFACE + MOTION_BLOCKING rise,
    // MOTION_BLOCKING_NO_LEAVES stays (tag evidence).
    let leaves = reg
        .block_by_name("oak_leaves")
        .unwrap()
        .default_block_state();
    chunk.set_block_state(BlockPos::new(-32, 65, 48), leaves, 3);
    assert_eq!(chunk.get_height(Types::WorldSurface, 0, 0), 65);
    assert_eq!(chunk.get_height(Types::MotionBlocking, 0, 0), 65);
    assert_eq!(chunk.get_height(Types::MotionBlockingNoLeaves, 0, 0), 64);
    assert_eq!(chunk.get_height(Types::OceanFloor, 0, 0), 65);
    // Removing leaves scans down to stone.
    chunk.set_block_state(BlockPos::new(-32, 65, 48), air.clone(), 3);
    assert_eq!(chunk.get_height(Types::WorldSurface, 0, 0), 64);
    // Section boundaries: min and max Y.
    chunk.set_block_state(BlockPos::new(-17, -64, 63), stone.clone(), 3);
    chunk.set_block_state(BlockPos::new(-17, 319, 63), stone.clone(), 3);
    assert_eq!(chunk.get_block_state(BlockPos::new(-17, -64, 63)), stone);
    assert_eq!(chunk.get_block_state(BlockPos::new(-17, 319, 63)), stone);
    // Out of height reads air.
    assert_eq!(chunk.get_block_state(BlockPos::new(-17, 320, 63)), air);
    assert_eq!(chunk.get_block_state(BlockPos::new(-17, -65, 63)), air);
    assert!(chunk.access().is_unsaved());
    assert_eq!(chunk.access().get_highest_filled_section_index(), 23);
}

#[test]
fn heightmap_prime_and_raw_format() {
    let (reg, factory) = factory();
    let mut chunk = LevelChunk::new(ChunkPos::ZERO, overworld_accessor(), &factory);
    let stone = reg.block_by_name("stone").unwrap().default_block_state();
    for y in -64..=10 {
        chunk.set_block_state(BlockPos::new(3, y, 4), stone.clone(), 3);
    }
    // Prime a worldgen heightmap from scratch.
    chunk.prime_heightmaps(&[Types::WorldSurfaceWg, Types::OceanFloorWg]);
    assert_eq!(chunk.get_height(Types::WorldSurfaceWg, 3, 4), 10);
    assert_eq!(chunk.get_height(Types::OceanFloorWg, 3, 4), 10);
    assert_eq!(chunk.get_height(Types::WorldSurfaceWg, 0, 0), -65);
    // Overworld heightmap storage: ceillog2(384+1)=9 bits,
    // ceil(256/7)=37 longs.
    let raw = chunk
        .access()
        .heightmap_ref(Types::WorldSurfaceWg)
        .unwrap()
        .get_raw_data();
    assert_eq!(raw.len(), 37);
}

#[test]
fn direction_core_semantics() {
    assert_eq!(Direction::North.get_opposite(), Direction::South);
    assert_eq!(Direction::Down.get_3d_data_value(), 0);
    assert_eq!(Direction::East.get_3d_data_value(), 5);
    assert_eq!(Direction::South.get_2d_data_value(), 0);
    assert_eq!(Direction::by_name("west"), Some(Direction::West));
    assert_eq!(Direction::from_2d_data_value(1), Direction::West);
    assert_eq!(Direction::North.get_clock_wise(), Direction::East);
    assert_eq!(Direction::North.get_counter_clock_wise(), Direction::West);
}

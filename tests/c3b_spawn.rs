//! C3b spawn tests: NoiseSpawnFinder origin + initial spawn on
//! solid ground above sea level. Transcription tests; no Java
//! oracle claim.

mod c3b_common;

use c3b_common::overworld;
use mcrust::net::minecraft::world::level::chunk_pos::ChunkPos;

#[test]
fn spawn_solid_above_sea_level_for_seeds() {
    for seed in [1i64, 42, 12345, -7] {
        let world = overworld(seed);
        let spawn = world.generator.find_spawn(
            &world.random_state,
            &|id| world.resolve_function(id),
            |pos| world.generate(pos),
        );
        assert!(
            spawn.get_y() > world.settings.sea_level,
            "seed {seed} spawn {spawn:?} not above sea level"
        );
        // Block below spawn is solid placed terrain.
        let chunk_pos = ChunkPos::containing(spawn);
        let (chunk, report) = world.generate(chunk_pos);
        let below = chunk.get_block_state_xyz(spawn.get_x(), spawn.get_y() - 1, spawn.get_z());
        assert!(!below.is_air(), "seed {seed} spawn {spawn:?} floats");
        assert!(
            chunk
                .get_block_state_xyz(spawn.get_x(), spawn.get_y(), spawn.get_z())
                .is_air(),
            "seed {seed} spawn {spawn:?} inside block"
        );
        // No fluid above the solid top in the spawn column.
        let column = ((spawn.get_x() & 15) + (spawn.get_z() & 15) * 16) as usize;
        if let Some(fluid_y) = report.fluid_top[column] {
            assert!(fluid_y < spawn.get_y() - 1, "seed {seed} spawn underwater");
        }
    }
}

#[test]
fn origin_reproducible() {
    let world_a = overworld(42);
    let origin_a = world_a
        .generator
        .get_origin(&world_a.random_state, &|id| world_a.resolve_function(id));
    let world_b = overworld(42);
    let origin_b = world_b
        .generator
        .get_origin(&world_b.random_state, &|id| world_b.resolve_function(id));
    assert_eq!(origin_a, origin_b);
    assert_eq!(origin_a, ChunkPos::new(-2, 0));
}

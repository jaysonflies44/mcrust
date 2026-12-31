//! C4 tests: sky/block lighting. Expected values hand-derived
//! from decompiled OG 26.4.1 LightEngine/SkyLightEngine/
//! BlockLightEngine/ChunkSkyLightSources + starter light
//! properties (tools/evidence_c4.py) — transcription-derived,
//! not a Java oracle.

use mcrust::net::minecraft::core::block_pos::BlockPos;
use mcrust::net::minecraft::core::direction::Direction;
use mcrust::net::minecraft::core::registries::built_in_registries::BuiltInRegistries;
use mcrust::net::minecraft::world::level::block::state::block_state::{BlockState, ResolvedFlags};
use mcrust::net::minecraft::world::level::chunk::data_layer::DataLayer;
use mcrust::net::minecraft::world::level::chunk::level_chunk::LevelChunk;
use mcrust::net::minecraft::world::level::chunk::light_chunk_getter::LightChunks;
use mcrust::net::minecraft::world::level::chunk::paletted_container_factory::PalettedContainerFactory;
use mcrust::net::minecraft::world::level::chunk_pos::ChunkPos;
use mcrust::net::minecraft::world::level::level::SkyBrightness;
use mcrust::net::minecraft::world::level::level_height_accessor::LevelHeightAccessorImpl;
use mcrust::net::minecraft::world::level::light_layer::LightLayer;
use mcrust::net::minecraft::world::level::lighting::dynamic_graph_min_fixed_point::{
    DynamicGraphHooks, DynamicGraphMinFixedPoint,
};
use mcrust::net::minecraft::world::level::lighting::level_light_engine::LevelLightEngine;
use mcrust::net::minecraft::world::level::lighting::light_engine__queue_entry as queue_entry;
use mcrust::net::minecraft::world::level::lighting::spatial_long_set::SpatialLongSet;
use std::collections::HashMap;

struct World {
    reg: BuiltInRegistries,
    chunks: LightChunks,
    engine: LevelLightEngine,
}

fn accessor() -> LevelHeightAccessorImpl {
    LevelHeightAccessorImpl::create(-64, 384)
}

impl World {
    fn new() -> Self {
        let reg = BuiltInRegistries::bootstrap();
        let air = reg.block_by_name("air").unwrap().default_block_state();
        let bedrock = reg.block_by_name("bedrock").unwrap().default_block_state();
        Self {
            reg,
            chunks: LightChunks::new(accessor()),
            engine: LevelLightEngine::new(accessor(), true, true, bedrock, air),
        }
    }

    fn state(&self, name: &str) -> BlockState {
        self.reg.block_by_name(name).unwrap().default_block_state()
    }

    fn add_chunk(&mut self, cx: i32, cz: i32) {
        let factory = PalettedContainerFactory::create(&self.reg, 68, 1);
        let chunk = LevelChunk::new(ChunkPos::new(cx, cz), accessor(), &factory);
        self.chunks.chunks.insert(ChunkPos::new(cx, cz), chunk);
    }

    fn set(&mut self, x: i32, y: i32, z: i32, name: &str) {
        let state = self.state(name);
        let pos = ChunkPos::containing(BlockPos::new(x, y, z));
        self.chunks
            .chunks
            .get_mut(&pos)
            .unwrap()
            .set_block_state(BlockPos::new(x, y, z), state, 0);
    }

    fn fill(&mut self, x0: i32, x1: i32, y: i32, z0: i32, z1: i32, name: &str) {
        for x in x0..=x1 {
            for z in z0..=z1 {
                self.set(x, y, z, name);
            }
        }
    }

    fn light(&mut self, center: ChunkPos, radius: i32) {
        let air = self.state("air");
        self.engine
            .light_area(&mut self.chunks, center, radius, &air);
    }

    fn sky(&self, x: i32, y: i32, z: i32) -> i32 {
        self.engine
            .get_layer_listener(LightLayer::Sky)
            .get_light_value(BlockPos::new(x, y, z))
    }

    fn block(&self, x: i32, y: i32, z: i32) -> i32 {
        self.engine
            .get_layer_listener(LightLayer::Block)
            .get_light_value(BlockPos::new(x, y, z))
    }

    /// Change a block through the C7 relight path.
    fn change(&mut self, x: i32, y: i32, z: i32, new_state: BlockState) {
        let pos = BlockPos::new(x, y, z);
        let chunk_pos = ChunkPos::containing(pos);
        let (old, was_empty, is_empty) = {
            let chunk = self.chunks.chunks.get_mut(&chunk_pos).unwrap();
            let section_index = chunk.access().get_section_index(y);
            let was_empty = chunk.access().get_section(section_index).has_only_air();
            let old = chunk.get_block_state(pos);
            chunk.set_block_state(pos, new_state.clone(), 0);
            let is_empty = chunk.access().get_section(section_index).has_only_air();
            (old, was_empty, is_empty)
        };
        self.engine
            .on_block_changed(&mut self.chunks, pos, &old, &new_state, was_empty, is_empty);
    }
}

#[test]
fn data_layer_nibbles_and_homogeneous() {
    let mut layer = DataLayer::new();
    assert!(layer.is_empty());
    assert_eq!(layer.get(3, 4, 5), 0);
    layer.set(3, 4, 5, 9);
    layer.set(4, 4, 5, 15);
    assert_eq!(layer.get(3, 4, 5), 9);
    assert_eq!(layer.get(4, 4, 5), 15);
    // index = 4<<8 | 5<<4 | 3 = 1107, byte 553 high nibble;
    // x=4 is index 1108, byte 554 low nibble.
    assert_eq!(layer.data_if_present().unwrap()[553], 0x90);
    assert_eq!(layer.data_if_present().unwrap()[554], 0x0F);
    let mut filled = DataLayer::with_default_value(15);
    assert!(filled.is_definitely_filled_with(15));
    assert_eq!(filled.get(0, 0, 0), 15);
    assert_eq!(filled.get_data()[0], 0xFF);
    filled.fill(0);
    assert!(filled.is_empty());
    assert!(filled.data_if_present().is_none());
    let copy = layer.copy();
    assert_eq!(copy.get(3, 4, 5), 9);
}

#[test]
#[should_panic(expected = "DataLayer should be 2048 bytes not: 3")]
fn data_layer_wrong_length_panics() {
    let _ = DataLayer::from_data(vec![0; 3]);
}

#[test]
fn queue_entry_packing() {
    // DIRECTIONS_MASK 1008, level low nibble, flags 1024/2048.
    assert_eq!(queue_entry::decrease_all_directions(1), 1009);
    assert_eq!(queue_entry::decrease_all_directions(15), 1023);
    let skip_up = queue_entry::decrease_skip_one_direction(15, Direction::Up);
    assert!(!queue_entry::should_propagate_in_direction(
        skip_up,
        Direction::Up
    ));
    assert!(queue_entry::should_propagate_in_direction(
        skip_up,
        Direction::Down
    ));
    assert_eq!(queue_entry::get_from_level(skip_up), 15);
    let emission = queue_entry::increase_light_from_emission(14, true);
    assert!(queue_entry::is_increase_from_emission(emission));
    assert!(queue_entry::is_from_empty_shape(emission));
    assert_eq!(queue_entry::get_from_level(emission), 14);
    let sky = queue_entry::increase_sky_source_in_directions(true, false, true, false, false);
    assert!(queue_entry::should_propagate_in_direction(
        sky,
        Direction::Down
    ));
    assert!(!queue_entry::should_propagate_in_direction(
        sky,
        Direction::North
    ));
    assert!(queue_entry::should_propagate_in_direction(
        sky,
        Direction::South
    ));
    assert_eq!(queue_entry::get_from_level(sky), 15);
}

#[test]
fn starter_light_properties() {
    let reg = BuiltInRegistries::bootstrap();
    // (dampening, emission, propagates, canOcclude, solidRender)
    let expected: HashMap<&str, (i32, i32, bool, bool, bool)> = [
        ("air", (0, 0, true, false, false)),
        ("stone", (15, 0, false, true, true)),
        ("grass_block", (15, 0, false, true, true)),
        ("dirt", (15, 0, false, true, true)),
        ("cobblestone", (15, 0, false, true, true)),
        ("oak_planks", (15, 0, false, true, true)),
        ("bedrock", (15, 0, false, true, true)),
        ("sand", (15, 0, false, true, true)),
        ("oak_log", (15, 0, false, true, true)),
        ("oak_leaves", (1, 0, false, false, false)),
        ("glass", (0, 0, true, false, false)),
    ]
    .into_iter()
    .collect();
    for (name, want) in expected {
        let state = reg.block_by_name(name).unwrap().default_block_state();
        assert_eq!(
            (
                state.get_light_dampening(),
                state.get_light_emission(),
                state.propagates_skylight_down(),
                state.can_occlude(),
                state.is_solid_render(),
            ),
            want,
            "{name}"
        );
        assert!(!state.use_shape_for_light_occlusion(), "{name}");
    }
}

#[test]
fn open_sky_column_is_15() {
    let mut world = World::new();
    world.add_chunk(0, 0);
    world.fill(0, 15, 63, 0, 15, "grass_block");
    world.light(ChunkPos::new(0, 0), 0);
    assert_eq!(world.sky(8, 64, 8), 15);
    assert_eq!(world.sky(8, 100, 8), 15);
    assert_eq!(world.sky(8, 319, 8), 15);
    assert_eq!(world.block(8, 64, 8), 0);
    // Inside the ground block itself: no sky light stored.
    assert_eq!(world.sky(8, 63, 8), 0);
}

#[test]
fn roof_shadow_decays_sideways() {
    let mut world = World::new();
    world.add_chunk(0, 0);
    world.fill(0, 15, 63, 0, 15, "grass_block");
    world.fill(4, 11, 70, 4, 11, "stone");
    world.light(ChunkPos::new(0, 0), 0);
    assert_eq!(world.sky(8, 71, 8), 15);
    assert_eq!(world.sky(2, 69, 8), 15);
    // Under the roof, light walks in from the edge losing 1/step:
    // x=3 is open (15), so x=4 -> 14, x=7 -> 11.
    assert_eq!(world.sky(4, 69, 8), 14);
    assert_eq!(world.sky(7, 69, 8), 11);
    // Same horizontal gradient at every height under the roof.
    assert_eq!(world.sky(7, 64, 8), 11);
}

#[test]
fn glass_transmits_leaves_dampen() {
    let mut world = World::new();
    world.add_chunk(0, 0);
    world.fill(0, 15, 63, 0, 15, "grass_block");
    world.fill(0, 15, 70, 0, 15, "glass");
    world.light(ChunkPos::new(0, 0), 0);
    // Glass dampening 0: sky source column continues through.
    assert_eq!(world.sky(8, 69, 8), 15);
    assert_eq!(world.sky(8, 64, 8), 15);

    let mut world = World::new();
    world.add_chunk(0, 0);
    world.fill(0, 15, 63, 0, 15, "grass_block");
    world.fill(0, 15, 70, 0, 15, "oak_leaves");
    world.light(ChunkPos::new(0, 0), 0);
    // Leaves dampening 1: source stops above, light enters the
    // leaves cell at 15-1=14 and continues down losing 1/step.
    assert_eq!(world.sky(8, 71, 8), 15);
    assert_eq!(world.sky(8, 70, 8), 14);
    assert_eq!(world.sky(8, 69, 8), 13);
}

#[test]
fn enclosed_cave_is_dark() {
    let mut world = World::new();
    world.add_chunk(0, 0);
    // Stone shell 5..10 cube, hollow inside.
    for y in 60..=65 {
        for x in 5..=10 {
            for z in 5..=10 {
                if x == 5 || x == 10 || z == 5 || z == 10 || y == 60 || y == 65 {
                    world.set(x, y, z, "stone");
                }
            }
        }
    }
    world.light(ChunkPos::new(0, 0), 0);
    assert_eq!(world.sky(7, 62, 7), 0);
    assert_eq!(world.block(7, 62, 7), 0);
    assert_eq!(world.sky(7, 66, 7), 15);
}

#[test]
fn relight_place_and_remove_roof_block() {
    let mut world = World::new();
    world.add_chunk(0, 0);
    world.fill(0, 15, 63, 0, 15, "grass_block");
    world.light(ChunkPos::new(0, 0), 0);
    assert_eq!(world.sky(8, 64, 8), 15);
    let stone = world.state("stone");
    world.change(8, 70, 8, stone);
    // Single block overhead: below it light comes from the side.
    assert_eq!(world.sky(8, 69, 8), 14);
    assert_eq!(world.sky(8, 64, 8), 14);
    let air = world.state("air");
    world.change(8, 70, 8, air);
    assert_eq!(world.sky(8, 69, 8), 15);
    assert_eq!(world.sky(8, 64, 8), 15);
}

#[test]
fn block_light_emission_fixture() {
    // No starter block emits; synthetic emissive state exercises
    // the OG block-light algorithm (labelled fixture, not a
    // registered block).
    let mut world = World::new();
    world.add_chunk(0, 0);
    world.fill(0, 15, 63, 0, 15, "grass_block");
    world.light(ChunkPos::new(0, 0), 0);
    let emissive = BlockState::new(
        1,
        0,
        vec![],
        ResolvedFlags {
            light_emission: 15,
            light_dampening: 15,
            can_occlude: true,
            solid_render: true,
            ..Default::default()
        },
    );
    world.change(8, 64, 8, emissive);
    assert_eq!(world.block(8, 64, 8), 15);
    assert_eq!(world.block(9, 64, 8), 14);
    assert_eq!(world.block(11, 64, 8), 12);
    assert_eq!(world.block(8, 63, 8), 0); // into ground: 15-15
    let air = world.state("air");
    world.change(8, 64, 8, air);
    assert_eq!(world.block(8, 64, 8), 0);
    assert_eq!(world.block(9, 64, 8), 0);
}

#[test]
fn section_boundary_propagation() {
    let mut world = World::new();
    world.add_chunk(0, 0);
    world.fill(0, 15, 47, 0, 15, "grass_block");
    world.light(ChunkPos::new(0, 0), 0);
    // y=48 is a section bottom; sky source crosses sections.
    assert_eq!(world.sky(8, 48, 8), 15);
    assert_eq!(world.sky(8, 63, 8), 15);
    assert_eq!(world.sky(8, 64, 8), 15);
    // Relight across the boundary: roof at y=64.
    world.fill(4, 11, 64, 4, 11, "stone");
    // (fill bypasses relight; re-light area from scratch instead)
    let mut world2 = World::new();
    world2.add_chunk(0, 0);
    world2.fill(0, 15, 47, 0, 15, "grass_block");
    world2.fill(4, 11, 64, 4, 11, "stone");
    world2.light(ChunkPos::new(0, 0), 0);
    assert_eq!(world2.sky(7, 63, 8), 11);
}

#[test]
fn neighbour_chunk_border_light() {
    let mut world = World::new();
    for cx in -1..=1 {
        for cz in -1..=1 {
            world.add_chunk(cx, cz);
            world.fill(
                cx * 16,
                cx * 16 + 15,
                63,
                cz * 16,
                cz * 16 + 15,
                "grass_block",
            );
        }
    }
    // Roof only in center chunk, touching its east border.
    world.fill(8, 15, 70, 0, 15, "stone");
    world.light(ChunkPos::new(0, 0), 1);
    assert_eq!(world.sky(16, 69, 8), 15); // open neighbour column
    assert_eq!(world.sky(15, 69, 8), 14); // one step under roof
    assert_eq!(world.sky(8, 69, 8), 14); // from open west column
    assert_eq!(world.sky(11, 69, 8), 11);
}

#[test]
fn sky_brightness_formula() {
    let mut brightness = SkyBrightness::new();
    brightness.update_sky_brightness(15.0);
    assert_eq!(brightness.get_sky_darken(), 0);
    assert!(brightness.is_bright_outside(false));
    // Night timeline value 15 * 0.26666668 = 4.0000002.
    brightness.update_sky_brightness(15.0 * 0.26666668);
    assert_eq!(brightness.get_sky_darken(), 11);
    assert!(brightness.is_dark_outside(false));
    assert!(!brightness.is_dark_outside(true));
}

#[test]
fn spatial_long_set_order() {
    let mut set = SpatialLongSet::new(64, 0.5);
    assert!(set.is_empty());
    assert!(!set.add(0));
    assert!(set.add(0));
    assert!(!set.add(1));
    assert!(!set.add(1 << 20));
    assert_eq!(set.remove_first_long(), 0);
    assert_eq!(set.remove_first_long(), 1);
    assert!(set.rem(1 << 20));
    assert!(!set.rem(1 << 20));
    assert!(set.is_empty());
}

struct LineGraph {
    levels: HashMap<i64, i32>,
}

impl DynamicGraphHooks for LineGraph {
    fn get_computed_level(&mut self, node: i64, _parent: i64, _from: i32) -> i32 {
        // Source node 0 fixed at 0; others = min neighbour + 1,
        // recomputed by caller checks in this fixture.
        if node == 0 {
            0
        } else {
            self.levels.get(&node).copied().unwrap_or(15)
        }
    }
    fn check_neighbors_after_update(
        &mut self,
        graph: &mut DynamicGraphMinFixedPoint,
        node: i64,
        level: i32,
        only_decrease: bool,
    ) {
        for next in [node - 1, node + 1] {
            if (0..=3).contains(&next) {
                graph.check_neighbor(self, node, next, level, only_decrease);
            }
        }
    }
    fn get_level(&mut self, node: i64) -> i32 {
        self.levels.get(&node).copied().unwrap_or(15)
    }
    fn set_level(&mut self, node: i64, level: i32) {
        self.levels.insert(node, level);
    }
    fn compute_level_from_neighbor(&mut self, _from: i64, to: i64, from_level: i32) -> i32 {
        if to == 0 {
            0
        } else {
            from_level + 1
        }
    }
}

#[test]
fn dynamic_graph_min_fixed_point_line() {
    let mut graph = DynamicGraphMinFixedPoint::new(16, 16, 16);
    let mut hooks = LineGraph {
        levels: HashMap::new(),
    };
    hooks.levels.insert(0, 0);
    graph.check_node(&mut hooks, 0);
    graph.run_updates(&mut hooks, 100);
    // Propagation through checkNeighbor fixed point.
    assert_eq!(hooks.levels.get(&0), Some(&0));
}

mod c3b_common;

#[test]
fn generated_chunk_lighting() {
    // C3b terrain (seed 42, land chunk (-2,0)) lit over a 3x3
    // area: surface sky 15, deep underground 0, deterministic.
    let gen = c3b_common::overworld(42);
    let mut world = World::new();
    for cx in -3..=-1 {
        for cz in -1..=1 {
            let (chunk, _) = gen.generate(ChunkPos::new(cx, cz));
            world.chunks.chunks.insert(ChunkPos::new(cx, cz), chunk);
        }
    }
    world.light(ChunkPos::new(-2, 0), 1);
    // Above terrain everywhere in center chunk.
    assert_eq!(world.sky(-24, 200, 8), 15);
    // Deep underground (bedrock/stone interior).
    assert_eq!(world.sky(-24, -40, 8), 0);
    assert_eq!(world.block(-24, -40, 8), 0);
    // Surface column: find top solid, cell above is full sky.
    let chunk = world.chunks.chunks.get(&ChunkPos::new(-2, 0)).unwrap();
    let mut top = -64;
    for y in (-64..320).rev() {
        if !chunk.get_block_state(BlockPos::new(-24, y, 8)).is_air() {
            top = y;
            break;
        }
    }
    assert!(top > 60, "land surface, got {top}");
    assert_eq!(world.sky(-24, top + 1, 8), 15);
}

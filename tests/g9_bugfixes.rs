//! G9 bugfix regressions (Jayson reports 2026-12-31):
//! grass overlay cutout, water mesh gaps/black, tree
//! border spill, OG weighted variant selection, panorama
//! fallback, splash scale, logo fit, item icon kinds/tints.

use std::collections::HashMap;
use std::rc::Rc;

use mcrust::net::minecraft::client::gui::screens::inventory::inventory_screen::{
    item_icon_kind, ItemIcon,
};
use mcrust::net::minecraft::client::renderer::block::block_state_model_set::BlockStateModelSet;
use mcrust::net::minecraft::client::renderer::chunk::chunk_section_layer::ChunkSectionLayer;
use mcrust::net::minecraft::client::renderer::chunk::section_compiler::{
    pick_weighted_index, MeshWorld, SectionCompiler,
};
use mcrust::net::minecraft::core::block_pos::BlockPos;
use mcrust::net::minecraft::core::registries::built_in_registries::BuiltInRegistries;
use mcrust::net::minecraft::world::item::items;
use mcrust::net::minecraft::world::level::block::state::block_state::BlockState;
use mcrust::net::minecraft::world::level::block::state::properties::property::PropertyValue;
use mcrust::net::minecraft::world::level::chunk::level_chunk::LevelChunk;
use mcrust::net::minecraft::world::level::chunk::paletted_container_factory::PalettedContainerFactory;
use mcrust::net::minecraft::world::level::chunk_pos::ChunkPos;
use mcrust::net::minecraft::world::level::level_height_accessor::LevelHeightAccessorImpl;
use mcrust::net::minecraft::world::level::levelgen::placement::placement_context::{
    DecorationReport, PlacementContext,
};
use mcrust::platform::gui_assets::{load_panorama_faces, logo_fit, splash_scale};

fn blockstate_json(name: &str) -> Option<String> {
    Some(match name {
        "grass_block" => r##"{"variants":{"snowy=false":[{"model":"minecraft:block/grass_block"}],
            "snowy=true":{"model":"minecraft:block/grass_block_snow"}}}"##
            .to_owned(),
        "water" => r##"{"variants":{"":{"model":"minecraft:block/water"}}}"##.to_owned(),
        _ => return None,
    })
}

fn model_json(name: &str) -> Option<String> {
    Some(match name {
        "block/block" => r##"{"textures":{"particle":"#missing"}}"##.to_owned(),
        "block/cube_bottom_top" => {
            r##"{"parent":"block/block","elements":[{"from":[0,0,0],"to":[16,16,16],"faces":{
            "down":{"texture":"#bottom","cullface":"down"},"up":{"texture":"#top","cullface":"up"},
            "north":{"texture":"#side","cullface":"north"},"south":{"texture":"#side","cullface":"south"},
            "west":{"texture":"#side","cullface":"west"},"east":{"texture":"#side","cullface":"east"}}}] }"##
                .to_owned()
        }
        "block/grass_block" => {
            r##"{"parent":"block/block","textures":{"particle":"block/dirt","bottom":"block/dirt",
            "top":"block/grass_block_top","side":"block/grass_block_side",
            "overlay":"block/grass_block_side_overlay"},"elements":[
            {"from":[0,0,0],"to":[16,16,16],"faces":{
            "down":{"uv":[0,0,16,16],"texture":"#bottom","cullface":"down"},
            "up":{"uv":[0,0,16,16],"texture":"#top","cullface":"up","tintindex":0},
            "north":{"uv":[0,0,16,16],"texture":"#side","cullface":"north"},
            "south":{"uv":[0,0,16,16],"texture":"#side","cullface":"south"},
            "west":{"uv":[0,0,16,16],"texture":"#side","cullface":"west"},
            "east":{"uv":[0,0,16,16],"texture":"#side","cullface":"east"}}},
            {"from":[0,0,0],"to":[16,16,16],"faces":{
            "north":{"uv":[0,0,16,16],"texture":"#overlay","tintindex":0,"cullface":"north"},
            "south":{"uv":[0,0,16,16],"texture":"#overlay","tintindex":0,"cullface":"south"},
            "west":{"uv":[0,0,16,16],"texture":"#overlay","tintindex":0,"cullface":"west"},
            "east":{"uv":[0,0,16,16],"texture":"#overlay","tintindex":0,"cullface":"east"}}}]}"##
                .to_owned()
        }
        "block/grass_block_snow" => {
            r##"{"parent":"block/cube_bottom_top","textures":{"bottom":"block/dirt",
            "top":"block/grass_block_snow","side":"block/grass_block_snow"}}"##
                .to_owned()
        }
        "block/water" => {
            r##"{"parent":"block/block","textures":{"particle":"block/water_still"}}"##.to_owned()
        }
        _ => return None,
    })
}

struct World {
    air: BlockState,
    blocks: HashMap<(i32, i32, i32), BlockState>,
}

impl MeshWorld for World {
    fn block_state(&self, x: i32, y: i32, z: i32) -> BlockState {
        self.blocks
            .get(&(x, y, z))
            .cloned()
            .unwrap_or_else(|| self.air.clone())
    }
    fn sky_light(&self, _x: i32, _y: i32, _z: i32) -> i32 {
        15
    }
    fn block_light(&self, _x: i32, _y: i32, _z: i32) -> i32 {
        0
    }
}

fn compiler() -> (Rc<BuiltInRegistries>, SectionCompiler) {
    let registries = Rc::new(BuiltInRegistries::bootstrap());
    let models =
        BlockStateModelSet::from_sources(&["grass_block", "water"], &blockstate_json, &model_json)
            .unwrap();
    let mut compiler = SectionCompiler::new(models, registries.clone());
    compiler.set_tints([0.2, 0.8, 0.2], [0.1, 0.6, 0.1]);
    (registries, compiler)
}

#[test]
fn grass_overlay_cutout_uv_tint() {
    let (registries, compiler) = compiler();
    let air = registries
        .block_by_name("air")
        .unwrap()
        .default_block_state();
    let grass = registries
        .block_by_name("grass_block")
        .unwrap()
        .default_block_state();
    let world = World {
        air,
        blocks: [((0, 64, 0), grass)].into_iter().collect(),
    };
    let mesh = compiler.compile_section(&world, 0, 4, 0);
    let overlay: Vec<_> = mesh
        .quads
        .iter()
        .filter(|q| q.texture == "block/grass_block_side_overlay")
        .collect();
    assert_eq!(overlay.len(), 4, "4 overlay side faces");
    for quad in overlay {
        assert_eq!(quad.layer, ChunkSectionLayer::Cutout);
        // Full-face UVs, tint applied (green channel dominant).
        let us: Vec<f32> = quad.vertices.iter().map(|v| v.uv[0]).collect();
        let vs: Vec<f32> = quad.vertices.iter().map(|v| v.uv[1]).collect();
        assert!(us.contains(&0.0) && us.contains(&1.0));
        assert!(vs.contains(&0.0) && vs.contains(&1.0));
        assert!(quad.vertices[0].color[1] > quad.vertices[0].color[0]);
    }
    let sides: Vec<_> = mesh
        .quads
        .iter()
        .filter(|q| q.texture == "block/grass_block_side")
        .collect();
    assert_eq!(sides.len(), 4);
    assert!(sides.iter().all(|q| q.layer == ChunkSectionLayer::Solid));
}

#[test]
fn water_mesh_no_gaps_not_black() {
    let (registries, compiler) = compiler();
    let air = registries
        .block_by_name("air")
        .unwrap()
        .default_block_state();
    let water_block = registries.block_by_name("water").unwrap();
    let source = water_block.default_block_state();
    let falling = water_block.set_value(&source, "level", PropertyValue::Integer(8));
    // Falling column y=64..66 (source on top), pool source.
    let mut blocks = HashMap::new();
    blocks.insert((0, 66, 0), source.clone());
    blocks.insert((0, 65, 0), falling.clone());
    blocks.insert((0, 64, 0), falling);
    for dx in 2..=4 {
        for dz in -1..=1 {
            blocks.insert((dx, 64, dz), source.clone());
        }
    }
    let world = World { air, blocks };
    let mesh = compiler.compile_section(&world, 0, 4, 0);
    let water: Vec<_> = mesh
        .quads
        .iter()
        .filter(|q| q.texture.contains("water"))
        .collect();
    assert!(!water.is_empty());
    // Not black: biome tint #3f76e4 * brightness.
    for quad in &water {
        let c = quad.vertices[0].color;
        assert!(c[2] > 0.3, "water blue channel {c:?}");
        assert!(c[0] > 0.05 && c[1] > 0.15, "water not black {c:?}");
    }
    // Falling column side faces reach full block height
    // (no 0.8889 clamp gap stripes).
    let column_sides: Vec<_> = water
        .iter()
        .filter(|q| {
            q.vertices
                .iter()
                .all(|v| v.pos[0] >= -0.01 && v.pos[0] <= 1.01)
                && q.vertices.iter().any(|v| (v.pos[1] - 65.0).abs() < 0.01)
        })
        .collect();
    assert!(
        column_sides
            .iter()
            .any(|q| q.vertices.iter().any(|v| (v.pos[1] - 66.0).abs() < 0.01)),
        "falling side reaches y=66 (full height)"
    );
    // Source top at 8/9 height.
    assert!(water.iter().any(|q| q
        .vertices
        .iter()
        .any(|v| (v.pos[1] - (64.0 + 8.0 / 9.0)).abs() < 0.01)));
}

#[test]
fn variant_selection_og_exact() {
    // Fixtures from traced algorithm (Mth.getSeed +
    // SingleThreadedRandomSource.nextInt(4)), computed
    // independently in Python from decompiled constants.
    assert_eq!(pick_weighted_index(&[1, 1, 1, 1], [0, 64, 0]), 3);
    assert_eq!(pick_weighted_index(&[1, 1, 1, 1], [-32, 70, 0]), 1);
    assert_eq!(pick_weighted_index(&[1, 1, 1, 1], [100, 64, 100]), 2);
    // Deterministic same-pos.
    assert_eq!(
        pick_weighted_index(&[1, 1, 1, 1], [5, 63, -7]),
        pick_weighted_index(&[1, 1, 1, 1], [5, 63, -7])
    );
    // Distribution approx weights over 64x64.
    let mut counts = [0usize; 4];
    for x in 0..64 {
        for z in 0..64 {
            counts[pick_weighted_index(&[1, 1, 1, 1], [x, 64, z])] += 1;
        }
    }
    for count in counts {
        assert!((850..1200).contains(&count), "distribution {counts:?}");
    }
}

#[test]
fn tree_border_spill_writes_neighbour() {
    let registries = Rc::new(BuiltInRegistries::bootstrap());
    let factory = PalettedContainerFactory::create(&registries, 68, 1);
    let accessor = LevelHeightAccessorImpl::create(-64, 384);
    let mut chunks: HashMap<ChunkPos, LevelChunk> = HashMap::new();
    for pos in [ChunkPos::new(0, 0), ChunkPos::new(1, 0)] {
        chunks.insert(pos, LevelChunk::new(pos, accessor, &factory));
    }
    let mut report = DecorationReport::default();
    let biomes = Rc::new(Vec::new());
    let mut context = PlacementContext {
        chunks: &mut chunks,
        center: ChunkPos::new(0, 0),
        registries: registries.clone(),
        biomes,
        sea_level: 63,
        top_feature: None,
        placed_features: Rc::new(HashMap::new()),
        report: &mut report,
    };
    // Canopy leaf across the border (x=16 in chunk 1).
    assert!(context.set_block_by_name(BlockPos::new(16, 70, 8), "oak_leaves"));
    assert!(context.set_block_by_name(BlockPos::new(15, 70, 8), "oak_log"));
    drop(context);
    let neighbour = &chunks[&ChunkPos::new(1, 0)];
    assert_ne!(
        neighbour.get_block_state_xyz(16, 70, 8).get_block_id(),
        0,
        "spill leaf landed in neighbour chunk"
    );
    assert_eq!(report.border_writes_omitted, 0);
}

#[test]
fn panorama_fallback_and_splash_logo() {
    let dir = std::env::temp_dir().join("mcrust-g9-pano-test");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    assert!(
        load_panorama_faces(&dir).is_none(),
        "missing faces -> dirt fallback"
    );
    // Splash scale fixtures: ms=0 phase 1.8; ms=250 sin=1 phase 1.7.
    let s0 = splash_scale(68, 0);
    assert!((s0 - 1.8).abs() < 1e-4, "{s0}");
    let s250 = splash_scale(68, 250);
    assert!((s250 - 1.7).abs() < 1e-3, "{s250}");
    // Logo fit: 802x168 into 256x44 box, aspect preserved.
    let (x, y, w, h) = logo_fit(480.0, 802.0, 168.0);
    assert!((w / h - 802.0 / 168.0).abs() < 0.01);
    assert!(w <= 256.01 && h <= 44.01);
    assert!((x + w / 2.0 - 240.0).abs() < 0.01);
    assert!(y >= 29.99 && y + h <= 74.01);
}

#[test]
fn item_icon_kinds_and_tints() {
    // Block items isometric, buckets flat (OG items JSON).
    assert!(matches!(
        item_icon_kind(items::GRASS_BLOCK),
        Some(ItemIcon::Block {
            overlay: Some(_),
            ..
        })
    ));
    assert!(matches!(
        item_icon_kind(items::OAK_LOG),
        Some(ItemIcon::Block {
            top: "block/oak_log_top",
            ..
        })
    ));
    assert_eq!(
        item_icon_kind(items::BUCKET),
        Some(ItemIcon::Flat("item/bucket"))
    );
    assert_eq!(
        item_icon_kind(items::WATER_BUCKET),
        Some(ItemIcon::Flat("item/water_bucket"))
    );
    // Leaves tint green, not white.
    match item_icon_kind(items::OAK_LEAVES) {
        Some(ItemIcon::Block {
            tint, tint_side, ..
        }) => {
            assert!(tint_side);
            assert!(
                tint[1] > 0.6 && tint[1] > tint[0] && tint[1] > tint[2],
                "{tint:?}"
            );
        }
        other => panic!("leaves icon {other:?}"),
    }
    // Grass tint green.
    match item_icon_kind(items::GRASS_BLOCK) {
        Some(ItemIcon::Block { tint, .. }) => {
            assert!(tint[1] > tint[0] && tint[1] > tint[2], "{tint:?}");
        }
        other => panic!("grass icon {other:?}"),
    }
}

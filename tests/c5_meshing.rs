//! C5 workstream B tests: model resolution, section meshing,
//! flat lighting, camera. Fixtures mimic the OG 26.4.1 starter
//! blockstate/model JSON (verified against the supplied JAR
//! 2026-12-30: grass_block snowy variants with 4 weighted y
//! rotations, oak_log axis variants, glass force_translucent
//! texture object, leaves tintindex, cube/cube_all/cube_column/
//! cube_column_horizontal parent chains). Transcription-derived
//! expectations, not a Java oracle.

use mcrust::net::minecraft::client::camera::Camera;
use mcrust::net::minecraft::client::renderer::block::block_model_lighter;
use mcrust::net::minecraft::client::renderer::block::block_state_model_set::BlockStateModelSet;
use mcrust::net::minecraft::client::renderer::chunk::chunk_section_layer::ChunkSectionLayer;
use mcrust::net::minecraft::client::renderer::chunk::section_compiler::{
    MeshQuad, MeshWorld, SectionCompiler,
};
use mcrust::net::minecraft::core::direction::{Axis, Direction};
use mcrust::net::minecraft::core::registries::built_in_registries::BuiltInRegistries;
use mcrust::net::minecraft::world::level::block::state::block_state::BlockState;
use mcrust::net::minecraft::world::level::block::state::properties::property::PropertyValue;
use mcrust::net::minecraft::world::level::cardinal_lighting::CardinalLighting;
use std::collections::HashMap;
use std::rc::Rc;

fn blockstate_json(name: &str) -> Option<String> {
    let json = match name {
        "grass_block" => {
            r##"{"variants":{
                "snowy=false":[
                    {"model":"minecraft:block/grass_block"},
                    {"model":"minecraft:block/grass_block","y":90},
                    {"model":"minecraft:block/grass_block","y":180},
                    {"model":"minecraft:block/grass_block","y":270}],
                "snowy=true":{"model":"minecraft:block/grass_block_snow"}}}"##
        }
        "oak_log" => {
            r##"{"variants":{
                "axis=x":{"model":"minecraft:block/oak_log_horizontal","x":90,"y":90},
                "axis=y":{"model":"minecraft:block/oak_log"},
                "axis=z":{"model":"minecraft:block/oak_log_horizontal","x":90}}}"##
        }
        "stone" => {
            r##"{"variants":{"":[
                {"model":"minecraft:block/stone"},
                {"model":"minecraft:block/stone","y":180}]}}"##
        }
        "glass" => r##"{"variants":{"":{"model":"minecraft:block/glass"}}}"##,
        "oak_leaves" => r##"{"variants":{"":{"model":"minecraft:block/oak_leaves"}}}"##,
        _ => return None,
    };
    Some(json.to_owned())
}

fn model_json(name: &str) -> Option<String> {
    let json = match name {
        "block/block" => r##"{"textures":{"particle":"#missing"}}"##,
        "block/cube" => {
            r##"{"parent":"block/block","elements":[{"from":[0,0,0],"to":[16,16,16],"faces":{
                "down":{"texture":"#down","cullface":"down"},
                "up":{"texture":"#up","cullface":"up"},
                "north":{"texture":"#north","cullface":"north"},
                "south":{"texture":"#south","cullface":"south"},
                "west":{"texture":"#west","cullface":"west"},
                "east":{"texture":"#east","cullface":"east"}}}]}"##
        }
        "block/cube_all" => {
            r##"{"parent":"block/cube","textures":{"particle":"#all","down":"#all","up":"#all",
                "north":"#all","east":"#all","south":"#all","west":"#all"}}"##
        }
        "block/cube_bottom_top" => {
            r##"{"parent":"block/cube","textures":{"particle":"#side","down":"#bottom","up":"#top",
                "north":"#side","east":"#side","south":"#side","west":"#side"}}"##
        }
        "block/cube_column" => {
            r##"{"parent":"block/cube","textures":{"particle":"#side","down":"#end","up":"#end",
                "north":"#side","east":"#side","south":"#side","west":"#side"}}"##
        }
        "block/cube_column_horizontal" => {
            r##"{"parent":"block/block","elements":[{"from":[0,0,0],"to":[16,16,16],"faces":{
                "down":{"texture":"#down","cullface":"down"},
                "up":{"texture":"#up","rotation":180,"cullface":"up"},
                "north":{"texture":"#north","cullface":"north"},
                "south":{"texture":"#south","cullface":"south"},
                "west":{"texture":"#west","cullface":"west"},
                "east":{"texture":"#east","cullface":"east"}}}],
                "textures":{"particle":"#side","down":"#end","up":"#end","north":"#side",
                "east":"#side","south":"#side","west":"#side"}}"##
        }
        "block/leaves" => {
            r##"{"parent":"block/block","textures":{"particle":"#all"},
                "elements":[{"from":[0,0,0],"to":[16,16,16],"faces":{
                "down":{"uv":[0,0,16,16],"texture":"#all","tintindex":0,"cullface":"down"},
                "up":{"uv":[0,0,16,16],"texture":"#all","tintindex":0,"cullface":"up"},
                "north":{"uv":[0,0,16,16],"texture":"#all","tintindex":0,"cullface":"north"},
                "south":{"uv":[0,0,16,16],"texture":"#all","tintindex":0,"cullface":"south"},
                "west":{"uv":[0,0,16,16],"texture":"#all","tintindex":0,"cullface":"west"},
                "east":{"uv":[0,0,16,16],"texture":"#all","tintindex":0,"cullface":"east"}}}]}"##
        }
        "block/grass_block" => {
            r##"{"parent":"block/block","textures":{"particle":"block/dirt","bottom":"block/dirt",
                "top":"block/grass_block_top","side":"block/grass_block_side",
                "overlay":"block/grass_block_side_overlay"},
                "elements":[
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
        }
        "block/grass_block_snow" => {
            r##"{"parent":"block/cube_bottom_top","textures":{"bottom":"block/dirt",
                "top":"block/grass_block_snow","side":"block/grass_block_snow"}}"##
        }
        "block/oak_log" => {
            r##"{"parent":"block/cube_column","textures":{"end":"block/oak_log_top","side":"block/oak_log"}}"##
        }
        "block/oak_log_horizontal" => {
            r##"{"parent":"block/cube_column_horizontal","textures":{"end":"block/oak_log_top","side":"block/oak_log"}}"##
        }
        "block/stone" => r##"{"parent":"block/cube_all","textures":{"all":"block/stone"}}"##,
        "block/glass" => {
            r##"{"parent":"minecraft:block/cube_all","textures":{
                "all":{"force_translucent":true,"sprite":"minecraft:block/glass"}}}"##
        }
        "block/oak_leaves" => {
            r##"{"parent":"minecraft:block/leaves","textures":{"all":"minecraft:block/oak_leaves"}}"##
        }
        _ => return None,
    };
    Some(json.to_owned())
}

const BLOCKS: [&str; 5] = ["grass_block", "oak_log", "stone", "glass", "oak_leaves"];

fn model_set() -> BlockStateModelSet {
    BlockStateModelSet::from_sources(&BLOCKS, &blockstate_json, &model_json).unwrap()
}

struct TestWorld {
    air: BlockState,
    blocks: HashMap<(i32, i32, i32), BlockState>,
    sky: i32,
    block_light: i32,
}

impl MeshWorld for TestWorld {
    fn block_state(&self, x: i32, y: i32, z: i32) -> BlockState {
        self.blocks
            .get(&(x, y, z))
            .cloned()
            .unwrap_or_else(|| self.air.clone())
    }
    fn sky_light(&self, _x: i32, _y: i32, _z: i32) -> i32 {
        self.sky
    }
    fn block_light(&self, _x: i32, _y: i32, _z: i32) -> i32 {
        self.block_light
    }
}

struct Fixture {
    registries: Rc<BuiltInRegistries>,
    compiler: SectionCompiler,
    air: BlockState,
}

impl Fixture {
    fn new() -> Self {
        let registries = Rc::new(BuiltInRegistries::bootstrap());
        let air = registries
            .block_by_name("air")
            .unwrap()
            .default_block_state();
        let compiler = SectionCompiler::new(model_set(), registries.clone());
        Self {
            registries,
            compiler,
            air,
        }
    }

    fn state(&self, name: &str) -> BlockState {
        self.registries
            .block_by_name(name)
            .unwrap()
            .default_block_state()
    }

    fn state_with(&self, name: &str, property: &str, value: PropertyValue) -> BlockState {
        let block = self.registries.block_by_name(name).unwrap();
        block.set_value(&block.default_block_state(), property, value)
    }

    fn world(&self, blocks: Vec<((i32, i32, i32), BlockState)>) -> TestWorld {
        TestWorld {
            air: self.air.clone(),
            blocks: blocks.into_iter().collect(),
            sky: 15,
            block_light: 0,
        }
    }
}

fn quad_normal(quad: &MeshQuad) -> [f32; 3] {
    let a = quad.vertices[0].pos;
    let b = quad.vertices[1].pos;
    let c = quad.vertices[2].pos;
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ]
}

fn approx(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-5
}

#[test]
fn model_resolution_variants_and_textures() {
    let set = model_set();
    // Grass: 4 weighted rotations for snowy=false, snow model otherwise.
    let grass = set.get("grass_block", "snowy=false").unwrap();
    assert_eq!(grass.len(), 4);
    assert_eq!(
        grass.iter().map(|c| c.y_rotation).collect::<Vec<_>>(),
        vec![0, 90, 180, 270]
    );
    assert!(grass.iter().all(|c| c.weight == 1 && c.x_rotation == 0));
    assert_eq!(set.get("grass_block", "snowy=true").unwrap().len(), 1);
    assert_eq!(
        set.variant_keys("grass_block"),
        vec!["snowy=false", "snowy=true"]
    );
    // Log axis variants carry x/y rotation.
    let axis_x = &set.get("oak_log", "axis=x").unwrap()[0];
    assert_eq!((axis_x.x_rotation, axis_x.y_rotation), (90, 90));
    let axis_z = &set.get("oak_log", "axis=z").unwrap()[0];
    assert_eq!((axis_z.x_rotation, axis_z.y_rotation), (90, 0));
    // Glass: force_translucent propagates through cube_all #all refs.
    let glass = &set.get("glass", "").unwrap()[0].model;
    assert_eq!(glass.elements.len(), 1);
    assert!(glass.elements[0]
        .faces
        .iter()
        .all(|f| f.force_translucent && f.texture == "block/glass"));
    // Grass model: two elements, top + overlay tinted.
    let grass_model = &grass[0].model;
    assert_eq!(grass_model.elements.len(), 2);
    let top = grass_model.elements[0]
        .faces
        .iter()
        .find(|f| f.direction == Direction::Up)
        .unwrap();
    assert_eq!(top.texture, "block/grass_block_top");
    assert_eq!(top.tint_index, 0);
    assert_eq!(grass_model.elements[1].faces.len(), 4);
    assert!(grass_model.elements[1]
        .faces
        .iter()
        .all(|f| f.texture == "block/grass_block_side_overlay" && f.tint_index == 0));
    // Log: end texture up/down, side elsewhere (cube_column chain).
    let log = &set.get("oak_log", "axis=y").unwrap()[0].model;
    for face in &log.elements[0].faces {
        let expected = match face.direction {
            Direction::Up | Direction::Down => "block/oak_log_top",
            _ => "block/oak_log",
        };
        assert_eq!(face.texture, expected, "face {:?}", face.direction);
    }
    // Default UVs (FaceBakery.defaultFaceUV): north/east mirrored.
    let stone = &set.get("stone", "").unwrap()[0].model;
    let uv_of = |dir: Direction| {
        stone.elements[0]
            .faces
            .iter()
            .find(|f| f.direction == dir)
            .unwrap()
            .uv
    };
    // Full cube: every face's default uv is the whole texture;
    // the mirroring lives in which corner gets minU (mesher).
    for dir in Direction::VALUES {
        assert_eq!(uv_of(dir), [0.0, 0.0, 16.0, 16.0], "face {dir:?}");
    }
    // Partial element: defaultFaceUV formulas per direction.
    let partial = BlockStateModelSet::from_sources(
        &["x"],
        &|_| Some(r##"{"variants":{"":{"model":"block/partial"}}}"##.to_owned()),
        &|name| match name {
            "block/partial" => Some(
                r##"{"textures":{"all":"block/stone"},"elements":[{"from":[2,0,4],"to":[14,16,12],"faces":{
                    "down":{"texture":"#all"},"up":{"texture":"#all"},"north":{"texture":"#all"},
                    "south":{"texture":"#all"},"west":{"texture":"#all"},"east":{"texture":"#all"}}}]}"##
                    .to_owned(),
            ),
            other => model_json(other),
        },
    )
    .unwrap();
    let partial = &partial.get("x", "").unwrap()[0].model;
    let puv = |dir: Direction| {
        partial.elements[0]
            .faces
            .iter()
            .find(|f| f.direction == dir)
            .unwrap()
            .uv
    };
    assert_eq!(puv(Direction::Down), [2.0, 4.0, 14.0, 12.0]);
    assert_eq!(puv(Direction::Up), [2.0, 4.0, 14.0, 12.0]);
    assert_eq!(puv(Direction::North), [2.0, 0.0, 14.0, 16.0]);
    assert_eq!(puv(Direction::South), [2.0, 0.0, 14.0, 16.0]);
    assert_eq!(puv(Direction::West), [4.0, 0.0, 12.0, 16.0]);
    assert_eq!(puv(Direction::East), [4.0, 0.0, 12.0, 16.0]);
    // cube_column_horizontal up face keeps its 180 texture rotation.
    let horizontal = &axis_z.model;
    let up = horizontal.elements[0]
        .faces
        .iter()
        .find(|f| f.direction == Direction::Up)
        .unwrap();
    assert_eq!(up.rotation, 180);
    // Sorted unique texture ids.
    assert_eq!(
        set.texture_names(),
        vec![
            "block/dirt",
            "block/glass",
            "block/grass_block_side",
            "block/grass_block_side_overlay",
            "block/grass_block_snow",
            "block/grass_block_top",
            "block/oak_leaves",
            "block/oak_log",
            "block/oak_log_top",
            "block/stone",
        ]
    );
}

#[test]
fn model_resolution_errors_are_reported() {
    // Missing blockstate.
    let err =
        BlockStateModelSet::from_sources(&["dirt"], &blockstate_json, &model_json).unwrap_err();
    assert!(err.contains("dirt"), "{err}");
    // Multipart unsupported, not silently ignored.
    let err = BlockStateModelSet::from_sources(
        &["x"],
        &|_| Some(r##"{"multipart":[]}"##.to_owned()),
        &model_json,
    )
    .unwrap_err();
    assert!(err.contains("multipart"), "{err}");
    // Unresolved texture ref.
    let err = BlockStateModelSet::from_sources(
        &["x"],
        &|_| Some(r##"{"variants":{"":{"model":"block/broken"}}}"##.to_owned()),
        &|name| match name {
            "block/broken" => {
                Some(r##"{"parent":"block/cube_all","textures":{"all":"#nope"}}"##.to_owned())
            }
            other => model_json(other),
        },
    )
    .unwrap_err();
    assert!(err.contains("#nope"), "{err}");
}

#[test]
fn single_stone_six_solid_quads_ccw() {
    let fx = Fixture::new();
    let world = fx.world(vec![((0, 0, 0), fx.state("stone"))]);
    let mesh = fx.compiler.compile_section(&world, 0, 0, 0);
    assert_eq!(mesh.quads.len(), 6);
    assert_eq!(mesh.counts(), [6, 0, 0]);
    assert_eq!(mesh.count(ChunkSectionLayer::Solid), 6);
    for quad in &mesh.quads {
        assert_eq!(quad.texture, "block/stone");
        let n = quad_normal(quad);
        let centroid = [
            quad.vertices.iter().map(|v| v.pos[0]).sum::<f32>() / 4.0 - 0.5,
            quad.vertices.iter().map(|v| v.pos[1]).sum::<f32>() / 4.0 - 0.5,
            quad.vertices.iter().map(|v| v.pos[2]).sum::<f32>() / 4.0 - 0.5,
        ];
        let dot = n[0] * centroid[0] + n[1] * centroid[1] + n[2] * centroid[2];
        assert!(dot > 0.0, "winding must face outward: {quad:?}");
        for vertex in &quad.vertices {
            assert!(vertex.pos.iter().all(|c| *c == 0.0 || *c == 1.0));
            assert!(vertex.uv.iter().all(|c| *c == 0.0 || *c == 1.0));
        }
    }
    // Section offset: same block in section (1, -1, 2) is world-shifted.
    let world = fx.world(vec![((16, -16, 32), fx.state("stone"))]);
    let mesh = fx.compiler.compile_section(&world, 1, -1, 2);
    assert_eq!(mesh.quads.len(), 6);
    assert!(mesh.quads.iter().all(|q| q
        .vertices
        .iter()
        .all(|v| v.pos[0] >= 16.0 && v.pos[1] <= -15.0 && v.pos[2] >= 32.0)));
}

#[test]
fn adjacent_stone_culls_shared_faces() {
    let fx = Fixture::new();
    let world = fx.world(vec![
        ((0, 0, 0), fx.state("stone")),
        ((1, 0, 0), fx.state("stone")),
    ]);
    let mesh = fx.compiler.compile_section(&world, 0, 0, 0);
    assert_eq!(mesh.quads.len(), 10);
    assert_eq!(mesh.counts(), [10, 0, 0]);
}

#[test]
fn glass_culling_and_translucent_layer() {
    let fx = Fixture::new();
    // Glass next to stone: glass face toward stone culled (stone
    // occludes), stone face toward glass kept (glass does not).
    let world = fx.world(vec![
        ((0, 0, 0), fx.state("glass")),
        ((1, 0, 0), fx.state("stone")),
    ]);
    let mesh = fx.compiler.compile_section(&world, 0, 0, 0);
    assert_eq!(mesh.counts(), [6, 0, 5]);
    // Glass against glass: HalfTransparentBlock
    // skipRendering (inherited by TransparentBlock)
    // skips both internal faces (I2 fix; was 12).
    let world = fx.world(vec![
        ((0, 0, 0), fx.state("glass")),
        ((1, 0, 0), fx.state("glass")),
    ]);
    let mesh = fx.compiler.compile_section(&world, 0, 0, 0);
    assert_eq!(mesh.counts(), [0, 0, 10]);
}

#[test]
fn leaves_cutout_layer_and_no_occlusion() {
    let fx = Fixture::new();
    let world = fx.world(vec![((0, 0, 0), fx.state("oak_leaves"))]);
    let mesh = fx.compiler.compile_section(&world, 0, 0, 0);
    assert_eq!(mesh.counts(), [0, 6, 0]);
    // Cutout (fancy) leaves: faces render against leaves.
    let world = fx.world(vec![
        ((0, 0, 0), fx.state("oak_leaves")),
        ((1, 0, 0), fx.state("oak_leaves")),
    ]);
    let mesh = fx.compiler.compile_section(&world, 0, 0, 0);
    assert_eq!(mesh.counts(), [0, 12, 0]);
    // Stone face against leaves is kept (leaves do not occlude);
    // leaves face against stone is culled.
    let world = fx.world(vec![
        ((0, 0, 0), fx.state("oak_leaves")),
        ((1, 0, 0), fx.state("stone")),
    ]);
    let mesh = fx.compiler.compile_section(&world, 0, 0, 0);
    assert_eq!(mesh.counts(), [6, 5, 0]);
}

#[test]
fn log_axis_end_faces() {
    let fx = Fixture::new();
    // (axis, axis index the end faces are perpendicular to)
    for (axis, component) in [(Axis::X, 0), (Axis::Y, 1), (Axis::Z, 2)] {
        let state = fx.state_with("oak_log", "axis", PropertyValue::Axis(axis));
        let world = fx.world(vec![((0, 0, 0), state)]);
        let mesh = fx.compiler.compile_section(&world, 0, 0, 0);
        assert_eq!(mesh.quads.len(), 6, "axis {axis:?}");
        let ends: Vec<&MeshQuad> = mesh
            .quads
            .iter()
            .filter(|q| q.texture == "block/oak_log_top")
            .collect();
        assert_eq!(ends.len(), 2, "axis {axis:?}");
        for quad in ends {
            // End quad is planar in the axis component at 0 or 1.
            let plane = quad.vertices[0].pos[component];
            assert!(plane == 0.0 || plane == 1.0, "axis {axis:?}: {quad:?}");
            assert!(quad.vertices.iter().all(|v| v.pos[component] == plane));
        }
        assert_eq!(
            mesh.quads
                .iter()
                .filter(|q| q.texture == "block/oak_log")
                .count(),
            4,
            "axis {axis:?}"
        );
    }
}

#[test]
fn grass_mesh_overlay_and_tint() {
    let mut fx = Fixture::new();
    let world = fx.world(vec![((0, 0, 0), fx.state("grass_block"))]);
    // Default tints are white: top face (light 1.0) is white.
    let mesh = fx.compiler.compile_section(&world, 0, 0, 0);
    assert_eq!(mesh.quads.len(), 10); // 6 main + 4 overlay
    let top = mesh
        .quads
        .iter()
        .find(|q| q.texture == "block/grass_block_top")
        .unwrap();
    assert_eq!(top.vertices[0].color, [1.0, 1.0, 1.0, 1.0]);
    // Caller-supplied tints apply to top + overlay, not sides.
    fx.compiler.set_tints([0.5, 1.0, 0.25], [0.0, 0.5, 0.0]);
    let mesh = fx.compiler.compile_section(&world, 0, 0, 0);
    let top = mesh
        .quads
        .iter()
        .find(|q| q.texture == "block/grass_block_top")
        .unwrap();
    assert_eq!(top.vertices[0].color, [0.5, 1.0, 0.25, 1.0]);
    for overlay in mesh
        .quads
        .iter()
        .filter(|q| q.texture == "block/grass_block_side_overlay")
    {
        // Side faces: directional 0.8 (N/S) or 0.6 (W/E) times tint.
        let c = overlay.vertices[0].color;
        assert!(approx(c[1], 0.8) || approx(c[1], 0.6), "{c:?}");
        assert!(
            approx(c[0], c[1] * 0.5) && approx(c[2], c[1] * 0.25),
            "{c:?}"
        );
    }
    for side in mesh
        .quads
        .iter()
        .filter(|q| q.texture == "block/grass_block_side")
    {
        let c = side.vertices[0].color;
        assert!(approx(c[0], c[1]) && approx(c[1], c[2]), "untinted {c:?}");
    }
    // Leaves use the foliage tint.
    let world = fx.world(vec![((0, 0, 0), fx.state("oak_leaves"))]);
    let mesh = fx.compiler.compile_section(&world, 0, 0, 0);
    let top = mesh.quads.iter().find(|q| quad_normal(q)[1] > 0.0).unwrap();
    assert_eq!(top.vertices[0].color, [0.0, 0.5, 0.0, 1.0]);
    // Snowy grass resolves the snow variant (no overlay, no tint).
    let snowy = fx.state_with("grass_block", "snowy", PropertyValue::Boolean(true));
    let world = fx.world(vec![((0, 0, 0), snowy)]);
    let mesh = fx.compiler.compile_section(&world, 0, 0, 0);
    assert_eq!(mesh.quads.len(), 6);
    assert!(mesh
        .quads
        .iter()
        .any(|q| q.texture == "block/grass_block_snow"));
}

#[test]
fn weighted_choice_deterministic_and_varies() {
    let fx = Fixture::new();
    let blocks: Vec<((i32, i32, i32), BlockState)> = (0..16)
        .map(|x| ((x, 0, 0), fx.state("grass_block")))
        .collect();
    let world = fx.world(blocks);
    let first = fx.compiler.compile_section(&world, 0, 0, 0);
    let second = fx.compiler.compile_section(&world, 0, 0, 0);
    assert_eq!(first, second, "same world must mesh identically");
    // The 4 y-rotations show up as different top-face uv
    // assignments at a fixed world corner across positions.
    let mut orientations = std::collections::BTreeSet::new();
    for x in 0..16 {
        let top = first
            .quads
            .iter()
            .find(|q| {
                q.texture == "block/grass_block_top"
                    && q.vertices
                        .iter()
                        .all(|v| v.pos[0] >= x as f32 && v.pos[0] <= x as f32 + 1.0)
            })
            .unwrap();
        let corner = top
            .vertices
            .iter()
            .find(|v| v.pos[0] == x as f32 && v.pos[2] == 0.0)
            .unwrap();
        orientations.insert((corner.uv[0] as i32, corner.uv[1] as i32));
    }
    assert!(
        orientations.len() > 1,
        "weighted rotations should vary by position: {orientations:?}"
    );
}

#[test]
fn shading_values() {
    assert_eq!(CardinalLighting::DEFAULT.by_face(Direction::Down), 0.5);
    assert_eq!(CardinalLighting::DEFAULT.by_face(Direction::Up), 1.0);
    assert_eq!(CardinalLighting::DEFAULT.by_face(Direction::North), 0.8);
    assert_eq!(CardinalLighting::DEFAULT.by_face(Direction::South), 0.8);
    assert_eq!(CardinalLighting::DEFAULT.by_face(Direction::West), 0.6);
    assert_eq!(CardinalLighting::DEFAULT.by_face(Direction::East), 0.6);
    assert_eq!(
        block_model_lighter::directional_brightness(Direction::East),
        0.6
    );
    // Lightmap curve l/(4-3l), l = level/15.
    assert_eq!(block_model_lighter::light_brightness(0), 0.0);
    assert_eq!(block_model_lighter::light_brightness(15), 1.0);
    assert!(approx(
        block_model_lighter::light_brightness(7),
        (7.0 / 15.0) / (4.0 - 3.0 * (7.0 / 15.0))
    ));
    assert_eq!(block_model_lighter::light_brightness(-3), 0.0);
    assert_eq!(block_model_lighter::light_brightness(99), 1.0);
    // face_light: directional * max(curved sky, curved block).
    assert_eq!(block_model_lighter::face_light(15, 0, Direction::Up), 1.0);
    assert_eq!(block_model_lighter::face_light(15, 0, Direction::Down), 0.5);
    assert_eq!(block_model_lighter::face_light(0, 15, Direction::East), 0.6);
    assert_eq!(block_model_lighter::face_light(0, 0, Direction::Up), 0.0);
    // In-mesh: single stone at full sky, up 1.0 / down 0.5 / north 0.8.
    let fx = Fixture::new();
    let world = fx.world(vec![((0, 0, 0), fx.state("stone"))]);
    let mesh = fx.compiler.compile_section(&world, 0, 0, 0);
    let brightness = |normal: [f32; 3]| {
        mesh.quads
            .iter()
            .find(|q| {
                let n = quad_normal(q);
                approx(n[0], normal[0]) && approx(n[1], normal[1]) && approx(n[2], normal[2])
            })
            .unwrap()
            .vertices[0]
            .color[0]
    };
    assert_eq!(brightness([0.0, 1.0, 0.0]), 1.0);
    assert_eq!(brightness([0.0, -1.0, 0.0]), 0.5);
    assert_eq!(brightness([0.0, 0.0, -1.0]), 0.8);
    assert_eq!(brightness([1.0, 0.0, 0.0]), 0.6);
}

fn transform(m: &[f32; 16], p: [f32; 3]) -> [f32; 4] {
    let mut out = [0.0; 4];
    for row in 0..4 {
        out[row] = m[row] * p[0] + m[4 + row] * p[1] + m[8 + row] * p[2] + m[12 + row];
    }
    out
}

#[test]
fn camera_forward_and_matrix() {
    let camera = Camera::default();
    assert_eq!(camera.fov_deg, 70.0);
    assert_eq!(camera.forward(), [0.0, 0.0, 1.0]); // yaw 0 = south
    let west = Camera::new([0.0; 3], 90.0, 0.0).forward();
    assert!(approx(west[0], -1.0) && approx(west[2], 0.0), "{west:?}");
    let east = Camera::new([0.0; 3], -90.0, 0.0).forward();
    assert!(approx(east[0], 1.0) && approx(east[2], 0.0), "{east:?}");
    let north = Camera::new([0.0; 3], 180.0, 0.0).forward();
    assert!(approx(north[2], -1.0), "{north:?}");
    let down = Camera::new([0.0; 3], 0.0, 90.0).forward();
    assert!(approx(down[1], -1.0), "{down:?}");
    let up = Camera::new([0.0; 3], 0.0, -90.0).forward();
    assert!(approx(up[1], 1.0), "{up:?}");

    // View-projection: point 5 ahead (south) is centred, w > 0.
    let m = camera.view_projection(16.0 / 9.0, 0.1, 100.0);
    let ahead = transform(&m, [0.0, 0.0, 5.0]);
    assert!(ahead[3] > 0.0);
    assert!(approx(ahead[0] / ahead[3], 0.0));
    assert!(approx(ahead[1] / ahead[3], 0.0));
    let ndc_z = ahead[2] / ahead[3];
    assert!(ndc_z > -1.0 && ndc_z < 1.0, "{ndc_z}");
    // Behind the camera: w < 0.
    assert!(transform(&m, [0.0, 0.0, -5.0])[3] < 0.0);
    // Facing south, screen-right is west (-X).
    let right = transform(&m, [-5.0, 0.0, 5.0]);
    assert!(right[0] / right[3] > 0.0);
    let left = transform(&m, [5.0, 0.0, 5.0]);
    assert!(left[0] / left[3] < 0.0);
    // Near/far planes map to NDC z -1 / +1 along the forward axis.
    let near = transform(&m, [0.0, 0.0, 0.1]);
    assert!(approx(near[2] / near[3], -1.0));
    let far = transform(&m, [0.0, 0.0, 100.0]);
    assert!(approx(far[2] / far[3], 1.0));
    // Camera translation: eye at (10, 64, 10) looking south sees
    // the point straight ahead centred.
    let moved = Camera::new([10.0, 64.0, 10.0], 0.0, 0.0);
    let m = moved.view_projection(1.0, 0.1, 100.0);
    let ahead = transform(&m, [10.0, 64.0, 15.0]);
    assert!(approx(ahead[0] / ahead[3], 0.0) && approx(ahead[1] / ahead[3], 0.0));
    // Yaw 90 (west): point at -X is ahead.
    let turned = Camera::new([0.0; 3], 90.0, 0.0);
    let m = turned.view_projection(1.0, 0.1, 100.0);
    let ahead = transform(&m, [-5.0, 0.0, 0.0]);
    assert!(ahead[3] > 0.0 && approx(ahead[0] / ahead[3], 0.0));
}

//! C5 integration: verified client-JAR extraction -> OG model
//! resolution -> generated+lit world -> section meshes + starter
//! texture decode. Uses the local research JAR; skips gracefully
//! when absent (source zip excludes research/).

use std::path::PathBuf;
use std::rc::Rc;

use mcrust::net::minecraft::client::renderer::block::block_state_model_set::BlockStateModelSet;
use mcrust::net::minecraft::client::renderer::chunk::chunk_section_layer::ChunkSectionLayer;
use mcrust::net::minecraft::client::renderer::chunk::section_compiler::SectionCompiler;
use mcrust::platform::assets::{AUDITED_CLIENT_SHA1, AUDITED_CLIENT_SIZE};
use mcrust::platform::client_data::{extract_client_data, is_extracted, STARTER_BLOCKS};
use mcrust::platform::png::decode_png;
use mcrust::platform::world::{PlayableWorld, PLAYABLE_RADIUS};

#[test]
fn extract_generate_mesh_starter_world() {
    let jar = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("research/original/client.jar");
    if !jar.exists() {
        eprintln!("skipping: research client.jar absent");
        return;
    }
    let jar_bytes = std::fs::read(&jar).unwrap();
    let dest = std::env::temp_dir().join(format!("mcrust-c5-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dest);
    let report =
        extract_client_data(&jar_bytes, AUDITED_CLIENT_SHA1, AUDITED_CLIENT_SIZE, &dest).unwrap();
    assert!(report.files > 200, "extracted {} files", report.files);
    assert!(is_extracted(&dest, AUDITED_CLIENT_SHA1));

    // Hash mismatch is rejected, never faked.
    let bad = extract_client_data(&jar_bytes, &"0".repeat(40), AUDITED_CLIENT_SIZE, &dest);
    assert!(bad.is_err());

    let read = |rel: &str| std::fs::read_to_string(dest.join(rel)).ok();
    let models = BlockStateModelSet::from_sources(
        &STARTER_BLOCKS,
        &|b| read(&format!("assets/minecraft/blockstates/{b}.json")),
        &|m| read(&format!("assets/minecraft/models/{m}.json")),
    )
    .unwrap();
    // G10: +obsidian (lava is fluid-rendered, no model texture).
    // H: +terracotta family/red sand/red sandstone/snow/ice
    // family textures (54 total with dappled blocks).
    assert_eq!(models.texture_names().len(), 54);
    for name in models.texture_names() {
        let bytes =
            std::fs::read(dest.join(format!("assets/minecraft/textures/{name}.png"))).unwrap();
        let img = decode_png(&bytes).unwrap();
        assert_eq!((img.width, img.height), (16, 16), "{name}");
    }

    let world = PlayableWorld::build(&dest, 42, PLAYABLE_RADIUS).unwrap();
    assert!(
        world.spawn.get_y() > 63,
        "spawn above sea level: {:?}",
        world.spawn
    );
    let registries: Rc<_> = world.registries.clone();
    let mut compiler = SectionCompiler::new(models, registries);
    compiler.set_tints([0.5, 0.7, 0.3], [0.4, 0.6, 0.2]);
    let (mut solid, mut cutout, mut translucent, mut sections) = (0, 0, 0, 0);
    for dz in -PLAYABLE_RADIUS..=PLAYABLE_RADIUS {
        for dx in -PLAYABLE_RADIUS..=PLAYABLE_RADIUS {
            for section_y in -4..20 {
                let mesh = compiler.compile_section(
                    &world,
                    world.center_chunk.x() + dx,
                    section_y,
                    world.center_chunk.z() + dz,
                );
                if !mesh.quads.is_empty() {
                    sections += 1;
                }
                for quad in &mesh.quads {
                    match quad.layer {
                        ChunkSectionLayer::Solid => solid += 1,
                        ChunkSectionLayer::Cutout => cutout += 1,
                        ChunkSectionLayer::Translucent => translucent += 1,
                    }
                    for v in &quad.vertices {
                        assert!(v.color.iter().all(|c| (0.0..=1.0).contains(c)));
                        assert!((0.0..=1.0).contains(&v.uv[0]));
                        assert!((0.0..=1.0).contains(&v.uv[1]));
                    }
                }
            }
        }
    }
    eprintln!(
        "C5 world: spawn {:?}, {sections} sections, solid {solid} cutout {cutout} translucent {translucent}",
        world.spawn
    );
    assert!(sections > 25);
    assert!(solid > 1000, "terrain surface quads: {solid}");
    let _ = std::fs::remove_dir_all(&dest);
}

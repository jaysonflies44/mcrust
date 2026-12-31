//! G7 host chunk-budget measurement (not a phone/FPS claim).
//!
//! Builds the real seed-42 PlayableWorld at radii 2/3/4 from
//! OG data extracted locally from the verified research JAR,
//! then meshes every section with the real SectionCompiler.
//! Prints wall-clock generation+lighting, meshing, quad counts,
//! and derived per-chunk / per-nonempty-section costs so the
//! Android streaming budget and render-distance cap are chosen
//! from measured host numbers. Device performance remains
//! unverified until Jayson runs the APK on the Helio G96.

use std::path::{Path, PathBuf};
use std::time::Instant;

use mcrust::net::minecraft::client::renderer::block::block_state_model_set::BlockStateModelSet;
use mcrust::net::minecraft::client::renderer::chunk::section_compiler::SectionCompiler;
use mcrust::platform::assets::{AUDITED_CLIENT_SHA1, AUDITED_CLIENT_SIZE};
use mcrust::platform::client_data::{extract_client_data, STARTER_BLOCKS};
use mcrust::platform::png::decode_png;
use mcrust::platform::world::PlayableWorld;

fn colormap_tint(data_root: &Path, name: &str) -> [f32; 3] {
    let path = data_root.join(format!("assets/minecraft/textures/colormap/{name}.png"));
    let img = decode_png(&std::fs::read(path).unwrap()).unwrap();
    assert_eq!((img.width, img.height), (256, 256));
    let (temp, rain) = (0.8f64, 0.4f64 * 0.8);
    let x = ((1.0 - temp) * 255.0) as usize;
    let y = ((1.0 - rain) * 255.0) as usize;
    let i = (y * 256 + x) * 4;
    [
        img.rgba[i] as f32 / 255.0,
        img.rgba[i + 1] as f32 / 255.0,
        img.rgba[i + 2] as f32 / 255.0,
    ]
}

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let jar = root.join("research/original/client.jar");
    let dest = PathBuf::from("/tmp/mcrust-g7-perf-data");
    let jar_bytes = std::fs::read(&jar).expect("research JAR present");
    extract_client_data(&jar_bytes, AUDITED_CLIENT_SHA1, AUDITED_CLIENT_SIZE, &dest).unwrap();

    let seed: i64 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(42);
    let read = |rel: &str| std::fs::read_to_string(dest.join(rel)).ok();
    let models = BlockStateModelSet::from_sources(
        &STARTER_BLOCKS,
        &|b| read(&format!("assets/minecraft/blockstates/{b}.json")),
        &|m| read(&format!("assets/minecraft/models/{m}.json")),
    )
    .unwrap();

    println!("G7 host perf seed={seed} (release build recommended; not phone FPS)");
    for radius in [2, 3, 4] {
        let chunks = (2 * radius + 1) * (2 * radius + 1);
        let started = Instant::now();
        let world = PlayableWorld::build(&dest, seed, radius).unwrap();
        let build_ms = started.elapsed().as_secs_f64() * 1000.0;

        let mut compiler = SectionCompiler::new(models.clone(), world.registries.clone());
        compiler.set_tints(
            colormap_tint(&dest, "grass"),
            colormap_tint(&dest, "foliage"),
        );
        let mesh_started = Instant::now();
        let mut quads = 0usize;
        let mut nonempty_sections = 0usize;
        let mut max_section_ms = 0.0f64;
        let mut max_chunk_quads = 0usize;
        for dz in -radius..=radius {
            for dx in -radius..=radius {
                let cx = world.center_chunk.x() + dx;
                let cz = world.center_chunk.z() + dz;
                let mut chunk_quads = 0usize;
                for section_y in -4..20 {
                    let section_started = Instant::now();
                    let mesh = compiler.compile_section(&world, cx, section_y, cz);
                    max_section_ms =
                        max_section_ms.max(section_started.elapsed().as_secs_f64() * 1000.0);
                    if !mesh.quads.is_empty() {
                        nonempty_sections += 1;
                        quads += mesh.quads.len();
                        chunk_quads += mesh.quads.len();
                    }
                }
                max_chunk_quads = max_chunk_quads.max(chunk_quads);
            }
        }
        let mesh_ms = mesh_started.elapsed().as_secs_f64() * 1000.0;
        println!(
            "radius={radius} chunks={chunks} build+light={build_ms:.2}ms ({:.2}ms/chunk) mesh={mesh_ms:.2}ms nonempty_sections={nonempty_sections} ({:.3}ms/section max={max_section_ms:.3}ms) quads={quads} max_chunk_quads={max_chunk_quads}",
            build_ms / chunks as f64,
            mesh_ms / nonempty_sections.max(1) as f64,
        );
    }
}

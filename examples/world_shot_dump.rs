//! Host screenshot mesh dump: builds the real seed-42
//! PlayableWorld (C3 generation + C4 lighting), meshes every
//! section with the real SectionCompiler over OG blockstate/
//! model data extracted from the verified research JAR, and
//! writes a binary quad dump for tools/world_shot.py (host
//! software rasterizer). Textures stay in the extracted
//! cache under /tmp; nothing proprietary enters the repo.

use std::io::Write;
use std::path::{Path, PathBuf};

use mcrust::net::minecraft::client::renderer::block::block_state_model_set::BlockStateModelSet;
use mcrust::net::minecraft::client::renderer::chunk::chunk_section_layer::ChunkSectionLayer;
use mcrust::net::minecraft::client::renderer::chunk::section_compiler::SectionCompiler;
use mcrust::platform::assets::{AUDITED_CLIENT_SHA1, AUDITED_CLIENT_SIZE};
use mcrust::platform::client_data::{extract_client_data, STARTER_BLOCKS};
use mcrust::platform::png::decode_png;
use mcrust::platform::world::{PlayableWorld, PLAYABLE_RADIUS};

fn colormap_tint(data_root: &Path, name: &str) -> [f32; 3] {
    // Same OG plains computation as src/android/renderer.rs:
    // temp 0.8, rain 0.4*0.8, index y<<8|x.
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
    let dest = PathBuf::from("/tmp/mcrust-shot-data");
    let jar_bytes = std::fs::read(&jar).expect("research JAR present");
    extract_client_data(&jar_bytes, AUDITED_CLIENT_SHA1, AUDITED_CLIENT_SIZE, &dest).unwrap();

    let seed: i64 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(42);
    let world = PlayableWorld::build(&dest, seed, PLAYABLE_RADIUS).unwrap();
    let read = |rel: &str| std::fs::read_to_string(dest.join(rel)).ok();
    let models = BlockStateModelSet::from_sources(
        &STARTER_BLOCKS,
        &|b| read(&format!("assets/minecraft/blockstates/{b}.json")),
        &|m| read(&format!("assets/minecraft/models/{m}.json")),
    )
    .unwrap();
    let mut compiler = SectionCompiler::new(models, world.registries.clone());
    compiler.set_tints(
        colormap_tint(&dest, "grass"),
        colormap_tint(&dest, "foliage"),
    );

    let out_path = std::env::args()
        .nth(2)
        .unwrap_or_else(|| "/tmp/mcrust-mesh.bin".to_string());
    let mut out = std::io::BufWriter::new(std::fs::File::create(&out_path).unwrap());
    // Header: spawn xyz (i32), center chunk xz (i32).
    for v in [
        world.spawn.get_x(),
        world.spawn.get_y(),
        world.spawn.get_z(),
        world.center_chunk.x(),
        world.center_chunk.z(),
    ] {
        out.write_all(&v.to_le_bytes()).unwrap();
    }
    let mut quads = 0u64;
    let mut counts = [0u64; 3];
    // Placeholder quad count, patched by the reader via EOF.
    for dz in -PLAYABLE_RADIUS..=PLAYABLE_RADIUS {
        for dx in -PLAYABLE_RADIUS..=PLAYABLE_RADIUS {
            for sy in -4..20 {
                let mesh = compiler.compile_section(
                    &world,
                    world.center_chunk.x() + dx,
                    sy,
                    world.center_chunk.z() + dz,
                );
                for quad in &mesh.quads {
                    let layer = match quad.layer {
                        ChunkSectionLayer::Solid => 0u8,
                        ChunkSectionLayer::Cutout => 1,
                        ChunkSectionLayer::Translucent => 2,
                    };
                    counts[layer as usize] += 1;
                    out.write_all(&[layer]).unwrap();
                    out.write_all(&[quad.texture.len() as u8]).unwrap();
                    out.write_all(quad.texture.as_bytes()).unwrap();
                    for v in &quad.vertices {
                        for f in v.pos.iter().chain(v.uv.iter()).chain(v.color.iter()) {
                            out.write_all(&f.to_le_bytes()).unwrap();
                        }
                    }
                    quads += 1;
                }
            }
        }
    }
    out.flush().unwrap();
    eprintln!(
        "seed {seed} spawn {:?} center {:?} quads {quads} solid/cutout/translucent {counts:?} -> {out_path}; textures under {}",
        world.spawn,
        world.center_chunk,
        dest.display()
    );
}

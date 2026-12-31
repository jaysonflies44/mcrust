//! Host perf bench (not phone/FPS): world creation 5x5,
//! meshing, streaming load, determinism hash of blocks+light+quads.
use std::path::{Path, PathBuf};
use std::time::Instant;

use mcrust::net::minecraft::client::renderer::block::block_state_model_set::BlockStateModelSet;
use mcrust::net::minecraft::client::renderer::chunk::section_compiler::{
    MeshWorld, SectionCompiler,
};
use mcrust::net::minecraft::world::level::chunk_pos::ChunkPos;
use mcrust::platform::assets::{AUDITED_CLIENT_SHA1, AUDITED_CLIENT_SIZE};
use mcrust::platform::client_data::{extract_client_data, STARTER_BLOCKS};
use mcrust::platform::png::decode_png;
use mcrust::platform::world::PlayableWorld;

fn tint(root: &Path, name: &str) -> [f32; 3] {
    let img = decode_png(
        &std::fs::read(root.join(format!("assets/minecraft/textures/colormap/{name}.png")))
            .unwrap(),
    )
    .unwrap();
    let (x, y) = (
        ((1.0f64 - 0.8) * 255.0) as usize,
        ((1.0f64 - 0.32) * 255.0) as usize,
    );
    let i = (y * 256 + x) * 4;
    [
        img.rgba[i] as f32 / 255.0,
        img.rgba[i + 1] as f32 / 255.0,
        img.rgba[i + 2] as f32 / 255.0,
    ]
}

fn mix(h: &mut u64, v: u64) {
    *h ^= v.wrapping_add(0x9E3779B97F4A7C15);
    *h = h.wrapping_mul(0xBF58476D1CE4E5B9);
    *h ^= *h >> 27;
}

fn assert_send<T: Send>() {}

fn main() {
    assert_send::<mcrust::net::minecraft::world::level::chunk::level_chunk::LevelChunk>();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let dest = PathBuf::from("/tmp/mcrust-g7-perf-data");
    let jar = std::fs::read(root.join("research/original/client.jar")).unwrap();
    extract_client_data(&jar, AUDITED_CLIENT_SHA1, AUDITED_CLIENT_SIZE, &dest).unwrap();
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

    let only: Option<i32> = std::env::args().nth(2).and_then(|s| s.parse().ok());
    for radius in [2, 3].into_iter().filter(|r| only.is_none_or(|o| o == *r)) {
        let chunks = (2 * radius + 1) * (2 * radius + 1);
        let t = Instant::now();
        let mut phases: Vec<(f32, f64)> = Vec::new();
        let mut world = PlayableWorld::build_with_progress(&dest, seed, radius, &mut |frac, _| {
            phases.push((frac, t.elapsed().as_secs_f64() * 1e3));
        })
        .unwrap();
        let build_ms = t.elapsed().as_secs_f64() * 1e3;
        let at = |target: f32| {
            phases
                .iter()
                .find(|(f, _)| *f >= target)
                .map(|(_, ms)| *ms)
                .unwrap_or(build_ms)
        };
        println!(
            "  phases radius={radius}: setup+spawn={:.1}ms terrain={:.1}ms decorate={:.1}ms light={:.1}ms",
            at(0.001),
            at(0.7) - at(0.001),
            at(0.85) - at(0.7),
            build_ms - at(0.85),
        );
        // Determinism hash: blocks (id+state idx), biomes sampled, light sampled.
        let mut hash = 0xcbf29ce484222325u64;
        let mut positions: Vec<ChunkPos> = world.chunks.chunks.keys().copied().collect();
        positions.sort_by_key(|p| (p.x(), p.z()));
        let mut non_air = 0u64;
        for pos in &positions {
            let chunk = &world.chunks.chunks[pos];
            for section in chunk.access().get_sections() {
                for ly in 0..16 {
                    for lz in 0..16 {
                        for lx in 0..16 {
                            let s = section.get_block_state(lx, ly, lz);
                            if !s.is_air() {
                                non_air += 1;
                            }
                            mix(
                                &mut hash,
                                (s.get_block_id() as u64) << 32 | s.state_index() as u64,
                            );
                        }
                    }
                }
            }
            for y in (-64..320).step_by(7) {
                for l in 0..16 {
                    let (x, z) = (pos.x() * 16 + l, pos.z() * 16 + (15 - l));
                    mix(&mut hash, world.sky_light(x, y, z) as u64);
                    mix(&mut hash, world.block_light(x, y, z) as u64);
                    mix(&mut hash, world.biome_at(x, y, z) as u64);
                }
            }
        }
        let mut compiler = SectionCompiler::new(models.clone(), world.registries.clone());
        compiler.set_tints(tint(&dest, "grass"), tint(&dest, "foliage"));
        let t = Instant::now();
        let (mut quads, mut nonempty) = (0usize, 0usize);
        let mut quad_hash = 0xcbf29ce484222325u64;
        for dz in -radius..=radius {
            for dx in -radius..=radius {
                let (cx, cz) = (world.center_chunk.x() + dx, world.center_chunk.z() + dz);
                for sy in -4..20 {
                    let mesh = compiler.compile_section(&world, cx, sy, cz);
                    if !mesh.quads.is_empty() {
                        nonempty += 1;
                    }
                    quads += mesh.quads.len();
                    for q in &mesh.quads {
                        for b in q.texture.bytes() {
                            mix(&mut quad_hash, b as u64);
                        }
                        mix(&mut quad_hash, q.layer as u64);
                        for v in &q.vertices {
                            for f in v.pos.iter().chain(&v.uv).chain(&v.color).chain(&v.light) {
                                mix(&mut quad_hash, f.to_bits() as u64);
                            }
                        }
                    }
                }
            }
        }
        let mesh_ms = t.elapsed().as_secs_f64() * 1e3;
        // Streaming: walk +x, 1 load/tick (gen+decorate+light), timed per load.
        world.set_stream_radius(radius);
        let mut center = world.center_chunk;
        let (mut stream_ms, mut loads) = (0.0f64, 0usize);
        for _ in 0..(2 * radius + 1) {
            center = ChunkPos::new(center.x() + 1, center.z());
            loop {
                let t = Instant::now();
                let report = world.stream_tick(center, 1, 4).unwrap();
                stream_ms += t.elapsed().as_secs_f64() * 1e3;
                loads += report.loaded.len();
                if report.loaded.is_empty() {
                    break;
                }
            }
        }
        let perf = mcrust::net::minecraft::world::level::levelgen::noise_based_chunk_generator::take_terrain_perf();
        println!(
            "  terrain/chunk over {} chunks: biome_resolver={:.1}ms biome_fill={:.1}ms carving={:.1}ms noise_chunk={:.1}ms biome_grid={:.1}ms rule_compile={:.1}ms fill={:.1}ms heightmap={:.1}ms",
            perf.chunks,
            perf.biome_resolver_ms / perf.chunks.max(1) as f64,
            perf.biome_fill_ms / perf.chunks.max(1) as f64,
            perf.carving_ms / perf.chunks.max(1) as f64,
            perf.noise_chunk_ms / perf.chunks.max(1) as f64,
            perf.biome_grid_ms / perf.chunks.max(1) as f64,
            perf.rule_compile_ms / perf.chunks.max(1) as f64,
            perf.fill_ms / perf.chunks.max(1) as f64,
            perf.heightmap_ms / perf.chunks.max(1) as f64,
        );
        println!(
            "radius={radius} chunks={chunks} build+light={build_ms:.1}ms ({:.1}ms/chunk) mesh={mesh_ms:.1}ms nonempty={nonempty} ({:.2}ms/section {:.1}ms/chunk) quads={quads} stream_loads={loads} stream={stream_ms:.1}ms ({:.1}ms/load) non_air={non_air} hash={hash:016x} quad_hash={quad_hash:016x} spawn={:?}",
            build_ms / chunks as f64,
            mesh_ms / nonempty.max(1) as f64,
            mesh_ms / chunks as f64,
            stream_ms / loads.max(1) as f64,
            (world.spawn.get_x(), world.spawn.get_y(), world.spawn.get_z()),
        );
    }
    // I4: streaming fill to a render-distance radius from
    // the initial 5x5 prepare, 1 load per stream_tick as
    // the Android loop calls it (time-budgeted there, cap
    // 4/frame). Usage: perf_bench [seed] [only_radius]
    // [fill_radius] — e.g. `perf_bench 42 2 12` for the
    // RD12 fill table (600 streamed chunks; host only, no
    // phone FPS claim). Reports per-load gen+decorate+
    // light cost, mesh-queue growth, and the per-frame
    // prioritize_dirty_sections(16) cost at full queue.
    if let Some(fill_radius) = std::env::args().nth(3).and_then(|s| s.parse::<i32>().ok()) {
        let t = Instant::now();
        let mut world = PlayableWorld::build(&dest, seed, 2).unwrap();
        let build_ms = t.elapsed().as_secs_f64() * 1e3;
        let center = world.center_chunk;
        world.set_stream_radius(fill_radius);
        let target = (2 * fill_radius + 1) * (2 * fill_radius + 1);
        let (mut loads, mut load_ms, mut max_load_ms) = (0usize, 0.0f64, 0.0f64);
        let mut queue_peak = 0usize;
        while (world.loaded_chunk_count() as i32) < target {
            let t = Instant::now();
            let report = world.stream_tick(center, 1, 4).unwrap();
            let ms = t.elapsed().as_secs_f64() * 1e3;
            if report.loaded.is_empty() {
                break;
            }
            loads += report.loaded.len();
            load_ms += ms;
            max_load_ms = max_load_ms.max(ms);
            queue_peak = queue_peak.max(world.dirty_sections.len());
        }
        let player_section_y = world.spawn.get_y().div_euclid(16);
        let t = Instant::now();
        for _ in 0..100 {
            world.prioritize_dirty_sections(center, player_section_y, 16);
        }
        let prioritize_ms = t.elapsed().as_secs_f64() * 1e3 / 100.0;
        println!(
            "fill radius={fill_radius} target_chunks={target} build5x5={build_ms:.1}ms streamed={loads} stream_total={load_ms:.1}ms ({:.1}ms/load max={max_load_ms:.1}ms) mesh_queue_peak={queue_peak} queue_now={} prioritize16={prioritize_ms:.3}ms/call",
            load_ms / loads.max(1) as f64,
            world.dirty_sections.len(),
        );
    }
}

//! J dappled_forest host screenshot dump (seed 42, chunk
//! 89,3): real generated world, biome tint resolver, for
//! tools/h_shots.py scene "dappled". Host render, not a
//! phone capture.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use mcrust::net::minecraft::client::camera::Camera;
use mcrust::net::minecraft::client::renderer::block::block_state_model_set::BlockStateModelSet;
use mcrust::net::minecraft::client::renderer::chunk::chunk_section_layer::ChunkSectionLayer;
use mcrust::net::minecraft::client::renderer::chunk::section_compiler::SectionCompiler;
use mcrust::net::minecraft::client::renderer::fog::fog_renderer::FogRenderer;
use mcrust::net::minecraft::client::renderer::lightmap_render_state_extractor::LightmapRenderStateExtractor;
use mcrust::net::minecraft::client::renderer::sky_renderer::{
    sky_disc_quads, sky_occluder_quads, sky_quads,
};
use mcrust::net::minecraft::client::renderer::state::lightmap_render_state::LightmapRenderState;
use mcrust::net::minecraft::world::level::biome::biome::Biome;
use mcrust::net::minecraft::world::level::chunk_pos::ChunkPos;
use mcrust::platform::assets::{AUDITED_CLIENT_SHA1, AUDITED_CLIENT_SIZE};
use mcrust::platform::client_data::{extract_client_data, STARTER_BLOCKS};
use mcrust::platform::day_cycle::DayCycle;
use mcrust::platform::png::decode_png;
use mcrust::platform::render_math::{BlendMode, DynamicQuad, DynamicVertex};
use mcrust::platform::world::PlayableWorld;

fn biome_tint_resolver(
    data_root: &Path,
    biomes: Rc<Vec<Biome>>,
) -> mcrust::net::minecraft::client::renderer::chunk::section_compiler::BiomeTintResolver {
    let load = |name: &str| -> Vec<u8> {
        let path = data_root.join(format!("assets/minecraft/textures/colormap/{name}.png"));
        decode_png(&std::fs::read(path).unwrap()).unwrap().rgba
    };
    let grass_map = load("grass");
    let foliage_map = load("foliage");
    let dry_foliage_map = load("dry_foliage");
    let sample = |map: &[u8], temperature: f64, downfall: f64| -> i32 {
        let rain = downfall * temperature;
        let x = ((1.0 - temperature) * 255.0) as usize;
        let y = ((1.0 - rain) * 255.0) as usize;
        let i = (y * 256 + x) * 4;
        ((map[i] as i32) << 16) | ((map[i + 1] as i32) << 8) | map[i + 2] as i32 | -16777216
    };
    let samples: Vec<(i32, i32, i32)> = biomes
        .iter()
        .map(|biome| {
            let (temp, rain) = biome.colormap_temp_rain();
            (
                sample(&grass_map, temp, rain),
                sample(&foliage_map, temp, rain),
                sample(&dry_foliage_map, temp, rain),
            )
        })
        .collect();
    Rc::new(move |biome_id: i32, x: i32, z: i32| {
        let index = (biome_id as usize).min(biomes.len() - 1);
        let biome = &biomes[index];
        let (grass_sample, foliage_sample, dry_sample) = samples[index];
        let to_rgb = |argb: i32| {
            [
                ((argb >> 16) & 0xFF) as f32 / 255.0,
                ((argb >> 8) & 0xFF) as f32 / 255.0,
                (argb & 0xFF) as f32 / 255.0,
            ]
        };
        (
            to_rgb(biome.get_grass_color(x as f64, z as f64, grass_sample)),
            to_rgb(biome.get_foliage_color(foliage_sample)),
            to_rgb(biome.get_water_color()),
            to_rgb(biome.get_dry_foliage_color(dry_sample)),
        )
    })
}

struct Scene {
    name: &'static str,
    camera: Camera,
    sky: [f32; 3],
    fog_color: [f32; 4],
    fog: [f32; 4],
    lightmap: LightmapRenderState,
    gamma: f32,
    passes: Vec<(u8, bool, Vec<DynamicQuad>)>,
}

fn write_scene(scene: &Scene) {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/h-shots");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(format!("mcrust-h-{}.bin", scene.name));
    let mut out = std::io::BufWriter::new(std::fs::File::create(&path).unwrap());
    let mut header = Vec::new();
    header.extend_from_slice(&scene.camera.pos);
    header.extend_from_slice(&[
        scene.camera.yaw_deg,
        scene.camera.pitch_deg,
        scene.camera.fov_deg,
    ]);
    header.extend_from_slice(&scene.sky);
    header.extend_from_slice(&scene.fog_color);
    header.extend_from_slice(&scene.fog);
    let lm = &scene.lightmap;
    header.extend_from_slice(&[lm.block_factor, lm.sky_factor, scene.gamma]);
    header.extend_from_slice(&lm.sky_light_color);
    header.extend_from_slice(&lm.ambient_color);
    header.extend_from_slice(&lm.block_light_tint);
    for f in &header {
        out.write_all(&f.to_le_bytes()).unwrap();
    }
    let mut total = 0usize;
    for (pass, clear_depth, quads) in &scene.passes {
        for quad in quads {
            let flags = (*pass)
                | if *clear_depth { 2 } else { 0 }
                | if quad.blend { 4 } else { 0 }
                | if quad.depth_write { 8 } else { 0 }
                | if quad.depth_test { 16 } else { 0 }
                | if quad.cull { 32 } else { 0 }
                | if quad.apply_fog { 64 } else { 0 }
                | if quad.apply_lightmap { 128 } else { 0 };
            let mode = match quad.blend_mode {
                BlendMode::Translucent => 0u8,
                BlendMode::Overlay => 1,
                BlendMode::Crumbling => 2,
            };
            out.write_all(&[flags, mode]).unwrap();
            out.write_all(&quad.alpha_cutoff.to_le_bytes()).unwrap();
            out.write_all(&[quad.texture.len() as u8]).unwrap();
            out.write_all(quad.texture.as_bytes()).unwrap();
            for v in &quad.vertices {
                for f in v
                    .pos
                    .iter()
                    .chain(v.uv.iter())
                    .chain(v.color.iter())
                    .chain(v.light.iter())
                {
                    out.write_all(&f.to_le_bytes()).unwrap();
                }
            }
            total += 1;
        }
    }
    out.flush().unwrap();
    eprintln!("scene {} quads {total} -> {}", scene.name, path.display());
}

fn terrain_quads(
    world: &PlayableWorld,
    compiler: &SectionCompiler,
    radius: i32,
    camera_pos: [f32; 3],
) -> Vec<DynamicQuad> {
    let mut opaque = Vec::new();
    let mut translucent = Vec::new();
    for dz in -radius..=radius {
        for dx in -radius..=radius {
            for sy in 2..8 {
                let section_center = [
                    ((world.center_chunk.x() + dx) * 16 + 8) as f32,
                    (sy * 16 + 8) as f32,
                    ((world.center_chunk.z() + dz) * 16 + 8) as f32,
                ];
                let dist_sq = (section_center[0] - camera_pos[0]).powi(2)
                    + (section_center[2] - camera_pos[2]).powi(2);
                if dist_sq > 72.0 * 72.0 {
                    continue;
                }
                let mesh = compiler.compile_section(
                    world,
                    world.center_chunk.x() + dx,
                    sy,
                    world.center_chunk.z() + dz,
                );
                for quad in mesh.quads {
                    let vertices = quad.vertices.map(|v| DynamicVertex {
                        pos: v.pos,
                        uv: v.uv,
                        color: v.color,
                        light: v.light,
                    });
                    let mut dq = DynamicQuad::new(quad.texture, vertices);
                    match quad.layer {
                        ChunkSectionLayer::Solid | ChunkSectionLayer::Cutout => {
                            dq.alpha_cutoff = 0.5;
                            opaque.push(dq);
                        }
                        ChunkSectionLayer::Translucent => {
                            dq.blend = true;
                            dq.depth_write = false;
                            translucent.push(dq);
                        }
                    }
                }
            }
        }
    }
    // Back-to-front translucent (renderer sorts sections).
    translucent.sort_by(|a, b| {
        let dist = |q: &DynamicQuad| {
            let c = q.vertices[0].pos;
            (c[0] - camera_pos[0]).powi(2)
                + (c[1] - camera_pos[1]).powi(2)
                + (c[2] - camera_pos[2]).powi(2)
        };
        dist(b).partial_cmp(&dist(a)).unwrap()
    });
    opaque.extend(translucent);
    opaque
}

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let jar = root.join("research/original/client.jar");
    let dest = root.join("target/h-shot-data");
    let jar_bytes = std::fs::read(&jar).expect("research JAR present");
    extract_client_data(&jar_bytes, AUDITED_CLIENT_SHA1, AUDITED_CLIENT_SIZE, &dest).unwrap();
    let world = PlayableWorld::build_with_progress_center(
        &dest,
        42,
        2,
        Some(ChunkPos::new(89, 3)),
        &mut |_, _| {},
    )
    .unwrap();
    let read = |rel: &str| std::fs::read_to_string(dest.join(rel)).ok();
    let models = BlockStateModelSet::from_sources(
        &STARTER_BLOCKS,
        &|b| read(&format!("assets/minecraft/blockstates/{b}.json")),
        &|m| read(&format!("assets/minecraft/models/{m}.json")),
    )
    .unwrap();
    let mut compiler = SectionCompiler::new(models, world.registries.clone());
    compiler.set_ambient_occlusion(true);
    compiler.set_biome_blend_radius(2);
    compiler.set_biome_tints(biome_tint_resolver(&dest, world.biomes().clone()));

    let day_text = std::fs::read_to_string(dest.join("data/minecraft/timeline/day.json")).unwrap();
    let day_cycle = DayCycle::from_json(&day_text).unwrap();
    let day = day_cycle.state_at(6000);
    // South-west of chunk (89,3), looking north-east down at
    // the orange grass / poplar canopy.
    let camera = Camera {
        pos: [89.0 * 16.0 - 18.0, 90.0, 3.0 * 16.0 + 8.0],
        yaw_deg: -90.0,
        pitch_deg: 26.0,
        fov_deg: 70.0,
        ..Default::default()
    };
    let fog_renderer = FogRenderer::new();
    let fog = fog_renderer.compute_fog(2, 32, &day, camera.forward());
    let fog_rgb = [fog.color[0], fog.color[1], fog.color[2]];
    let mut pass = sky_disc_quads(
        camera.pos,
        fog_renderer.atmospheric.sky_color(&day),
        fog_rgb,
        fog.sky_end,
    );
    pass.extend(terrain_quads(&world, &compiler, 2, camera.pos));
    pass.extend(sky_occluder_quads(camera.pos, fog_rgb));
    pass.extend(sky_quads(camera.pos, &day, 6000));
    let mut extractor = LightmapRenderStateExtractor::new();
    let mut lightmap = LightmapRenderState::default();
    extractor.extract(&mut lightmap, &day, 0.5);
    write_scene(&Scene {
        name: "dappled",
        camera,
        sky: fog_renderer.atmospheric.sky_color(&day),
        fog_color: fog.color,
        fog: [
            fog.environmental_start,
            fog.environmental_end,
            fog.render_distance_start,
            fog.render_distance_end,
        ],
        lightmap,
        gamma: 0.5,
        passes: vec![(0, false, pass)],
    });
}

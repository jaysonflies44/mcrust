//! G10 host screenshot dump: seed-42 lava scenes
//! (constructed lava-pool and obsidian-formation fixtures
//! labelled as such, in-lava fog, and real worldgen deep
//! aquifer lava in chunk (-1,-3) below y=-54) from the
//! real generator + SectionCompiler. Binary quad dump per
//! scene for tools/g10_shots.py (host software
//! rasterizer). These are host renders, not phone
//! captures.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use mcrust::net::minecraft::client::camera::Camera;
use mcrust::net::minecraft::client::renderer::block::block_state_model_set::BlockStateModelSet;
use mcrust::net::minecraft::client::renderer::chunk::chunk_section_layer::ChunkSectionLayer;
use mcrust::net::minecraft::client::renderer::chunk::section_compiler::SectionCompiler;
use mcrust::net::minecraft::client::renderer::fog::fog_renderer::FogRenderer;
use mcrust::net::minecraft::client::renderer::lightmap_render_state_extractor::LightmapRenderStateExtractor;
use mcrust::net::minecraft::client::renderer::sky_renderer::sky_quads;
use mcrust::net::minecraft::client::renderer::state::lightmap_render_state::LightmapRenderState;
use mcrust::net::minecraft::world::level::biome::biome::Biome;
use mcrust::net::minecraft::world::level::chunk_pos::ChunkPos;
use mcrust::platform::assets::{AUDITED_CLIENT_SHA1, AUDITED_CLIENT_SIZE};
use mcrust::platform::client_data::{extract_client_data, STARTER_BLOCKS};
use mcrust::platform::day_cycle::DayCycle;
use mcrust::platform::png::decode_png;
use mcrust::platform::render_math::{DynamicQuad, DynamicVertex};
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

fn write_scene(
    name: &str,
    camera: &Camera,
    sky: [f32; 3],
    fog_color: [f32; 4],
    fog: [f32; 4],
    lightmap: &LightmapRenderState,
    quads: &[DynamicQuad],
) {
    let path = format!("/tmp/mcrust-g10-{name}.bin");
    let mut out = std::io::BufWriter::new(std::fs::File::create(&path).unwrap());
    let mut header = Vec::new();
    header.extend_from_slice(&camera.pos);
    header.extend_from_slice(&[camera.yaw_deg, camera.pitch_deg, camera.fov_deg]);
    header.extend_from_slice(&sky);
    header.extend_from_slice(&fog_color);
    header.extend_from_slice(&fog);
    header.extend_from_slice(&[lightmap.block_factor, lightmap.sky_factor, 0.5]);
    header.extend_from_slice(&lightmap.sky_light_color);
    header.extend_from_slice(&lightmap.ambient_color);
    header.extend_from_slice(&lightmap.block_light_tint);
    for f in &header {
        out.write_all(&f.to_le_bytes()).unwrap();
    }
    for quad in quads {
        let flags = (if quad.blend { 4 } else { 0 })
            | (if quad.depth_write { 8 } else { 0 })
            | (if quad.depth_test { 16 } else { 0 })
            | (if quad.cull { 32 } else { 0 })
            | (if quad.apply_fog { 64 } else { 0 })
            | (if quad.apply_lightmap { 128 } else { 0 });
        out.write_all(&[flags]).unwrap();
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
    }
    out.flush().unwrap();
    eprintln!("scene {name} quads {} -> {path}", quads.len());
}

fn scene(
    dest: &Path,
    name: &'static str,
    center: Option<ChunkPos>,
    camera_offset: [f32; 3],
    yaw_deg: f32,
    pitch_deg: f32,
) {
    let mut world =
        PlayableWorld::build_with_progress_center(dest, 42, 2, center, &mut |_, _| {}).unwrap();
    if name == "lavapool" || name == "inlava" {
        // Constructed fixture (labelled): stone basin with
        // lava sources, spread by real fluid ticks. Not a
        // found worldgen lake.
        use mcrust::net::minecraft::client::multiplayer::multi_player_game_mode::InteractionWorld;
        use mcrust::net::minecraft::core::block_pos::BlockPos;
        let spawn = world.spawn;
        let (bx, by, bz) = (spawn.get_x() + 10, spawn.get_y() - 1, spawn.get_z());
        let stone = world
            .registries
            .block_by_name("stone")
            .unwrap()
            .default_block_state();
        let lava = world
            .registries
            .block_by_name("lava")
            .unwrap()
            .default_block_state();
        for dx in -7..=7 {
            for dz in -7..=7 {
                world.set_block_state(BlockPos::new(bx + dx, by, bz + dz), stone.clone());
                if dx.abs() == 7 || dz.abs() == 7 {
                    world.set_block_state(BlockPos::new(bx + dx, by + 1, bz + dz), stone.clone());
                }
            }
        }
        for dx in -4..=4 {
            for dz in -4..=4 {
                world.set_block_state(BlockPos::new(bx + dx, by + 1, bz + dz), lava.clone());
            }
        }
        for _ in 0..240 {
            world.tick_fluids();
        }
    }
    if name == "obsidian" {
        // Constructed fixture (labelled): lava source row
        // beside a water row converts to obsidian; flowing
        // lava beside water converts to cobblestone; a lava
        // pool remains at the back. Real conversion sweep.
        use mcrust::net::minecraft::client::multiplayer::multi_player_game_mode::InteractionWorld;
        use mcrust::net::minecraft::core::block_pos::BlockPos;
        use mcrust::net::minecraft::world::level::block::state::properties::property::PropertyValue;
        let spawn = world.spawn;
        let (bx, by, bz) = (spawn.get_x() + 10, spawn.get_y() - 1, spawn.get_z());
        let stone = world
            .registries
            .block_by_name("stone")
            .unwrap()
            .default_block_state();
        let lava_block = world.registries.block_by_name("lava").unwrap();
        let lava = lava_block.default_block_state();
        let flowing = lava_block.set_value(&lava, "level", PropertyValue::Integer(2));
        let water = world
            .registries
            .block_by_name("water")
            .unwrap()
            .default_block_state();
        for dx in -7..=7 {
            for dz in -7..=7 {
                world.set_block_state(BlockPos::new(bx + dx, by, bz + dz), stone.clone());
            }
        }
        for dx in -5..=5 {
            // Back lava pool (sources).
            for dz in 3..=5 {
                world.set_block_state(BlockPos::new(bx + dx, by + 1, bz + dz), lava.clone());
            }
            // Source row -> obsidian when water placed south.
            world.set_block_state(BlockPos::new(bx + dx, by + 1, bz + 1), lava.clone());
            // Flowing row -> cobblestone.
            world.set_block_state(BlockPos::new(bx + dx, by + 1, bz - 2), flowing.clone());
        }
        for dx in -5..=5 {
            world.set_block_state(BlockPos::new(bx + dx, by + 1, bz), water.clone());
            world.set_block_state(BlockPos::new(bx + dx, by + 1, bz - 3), water.clone());
        }
        // No fluid ticks: conversion already fired on
        // placement; water would flood the slab.
    }
    let read = |rel: &str| std::fs::read_to_string(dest.join(rel)).ok();
    let models = BlockStateModelSet::from_sources(
        &STARTER_BLOCKS,
        &|b| read(&format!("assets/minecraft/blockstates/{b}.json")),
        &|m| read(&format!("assets/minecraft/models/{m}.json")),
    )
    .unwrap();
    let mut compiler = SectionCompiler::new(models, world.registries.clone());
    compiler.set_biome_tints(biome_tint_resolver(dest, world.biomes().clone()));
    compiler.set_ambient_occlusion(true);
    let mut quads = Vec::new();
    for dz in -2..=2 {
        for dx in -2..=2 {
            for sy in -4..20 {
                let mesh = compiler.compile_section(
                    &world,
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
                        }
                        ChunkSectionLayer::Translucent => {
                            dq.blend = true;
                            dq.depth_write = false;
                        }
                    }
                    quads.push(dq);
                }
            }
        }
    }
    let focus = match center {
        Some(chunk) => [
            chunk.get_min_block_x() as f32 + 8.0,
            80.0,
            chunk.get_min_block_z() as f32 + 8.0,
        ],
        None => [
            world.spawn.get_x() as f32 + 0.5,
            world.spawn.get_y() as f32 + 1.62,
            world.spawn.get_z() as f32 + 0.5,
        ],
    };
    // Find surface height at focus column for camera height.
    let mut surface_y = 64;
    for y in (-64..320).rev() {
        if !world
            .block_state(focus[0] as i32, y, focus[2] as i32)
            .is_air()
        {
            surface_y = y;
            break;
        }
    }
    let spawn = world.spawn;
    let (bx, by, bz) = (spawn.get_x() + 10, spawn.get_y() - 1, spawn.get_z());
    let camera = Camera {
        pos: if name == "lavapool" {
            [bx as f32 - 13.0, by as f32 + 9.0, bz as f32]
        } else if name == "obsidian" {
            [bx as f32 - 12.0, by as f32 + 8.0, bz as f32]
        } else if name == "inlava" {
            [bx as f32 - 2.0, by as f32 + 1.4, bz as f32 + 0.5]
        } else if name == "cave" {
            // Real worldgen deep lava: lava below y=-54
            // with air above and a clear camera column
            // west of it, anywhere in the loaded radius.
            let mut found = [focus[0], -58.0, focus[2]];
            'search: for y in (-64..-54).rev() {
                for x in -40..8 {
                    for z in -72..-8 {
                        let lava_here = world
                            .block_state(x, y, z)
                            .get_fluid_state()
                            .is(mcrust::net::minecraft::world::level::material::fluid::Fluid::Lava);
                        if lava_here
                            && world.block_state(x, y + 1, z).is_air()
                            && world.block_state(x + 1, y, z).get_fluid_state().is(
                                mcrust::net::minecraft::world::level::material::fluid::Fluid::Lava,
                            )
                            && world.block_state(x - 4, y + 2, z).is_air()
                            && world.block_state(x - 4, y + 3, z).is_air()
                            && world.block_state(x - 2, y + 2, z).is_air()
                        {
                            found = [x as f32 - 4.0, y as f32 + 2.5, z as f32 + 0.5];
                            eprintln!("cave lava at {x},{y},{z} camera {found:?}");
                            break 'search;
                        }
                    }
                }
            }
            found
        } else {
            [
                focus[0] + camera_offset[0],
                surface_y as f32 + camera_offset[1],
                focus[2] + camera_offset[2],
            ]
        },
        yaw_deg: if name == "cave" { -90.0 } else { yaw_deg },
        pitch_deg: if name == "cave" { 25.0 } else { pitch_deg },
        fov_deg: 70.0,
        ..Default::default()
    };
    let biome_id = world.biome_at(focus[0] as i32, surface_y + 1, focus[2] as i32);
    let biome = &world.biomes()[biome_id as usize];
    eprintln!(
        "scene {name}: center {:?} spawn {:?} surface_y {surface_y} biome {} camera {:?}",
        world.center_chunk, world.spawn, biome.name, camera.pos
    );
    let day_text = std::fs::read_to_string(dest.join("data/minecraft/timeline/day.json")).unwrap();
    let day_cycle = DayCycle::from_json(&day_text).unwrap();
    let day = day_cycle.state_at(6000);
    let mut fog_renderer = FogRenderer::new();
    let to_rgb = |argb: i32| {
        [
            ((argb >> 16) & 0xFF) as f32 / 255.0,
            ((argb >> 8) & 0xFF) as f32 / 255.0,
            (argb & 0xFF) as f32 / 255.0,
        ]
    };
    if let Some(sky) = biome.sky_color {
        fog_renderer.atmospheric.sky_base = to_rgb(sky);
    }
    if let Some(fog) = biome.fog_color {
        fog_renderer.atmospheric.fog_base = to_rgb(fog);
    }
    let mut fog = fog_renderer.compute_fog(3, 32, &day, camera.forward());
    let mut sky_clear = fog_renderer.atmospheric.sky_color(&day);
    if name == "inlava" {
        use mcrust::net::minecraft::client::renderer::fog::environment::lava_fog_environment::LavaFogEnvironment;
        LavaFogEnvironment.setup_fog(&mut fog, false, 48.0);
        sky_clear = [fog.color[0], fog.color[1], fog.color[2]];
    }
    let mut extractor = LightmapRenderStateExtractor::new();
    let mut lightmap = LightmapRenderState::default();
    extractor.extract(&mut lightmap, &day, 0.5);
    let mut all = sky_quads(camera.pos, &day, 6000);
    all.extend(quads);
    write_scene(
        name,
        &camera,
        sky_clear,
        fog.color,
        [
            fog.environmental_start,
            fog.environmental_end,
            fog.render_distance_start,
            fog.render_distance_end,
        ],
        &lightmap,
        &all,
    );
}

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let jar = root.join("research/original/client.jar");
    let dest = PathBuf::from("/tmp/mcrust-g10-shot-data");
    let jar_bytes = std::fs::read(&jar).expect("research JAR present");
    extract_client_data(&jar_bytes, AUDITED_CLIENT_SHA1, AUDITED_CLIENT_SIZE, &dest).unwrap();
    let only: Vec<String> = std::env::args().skip(1).collect();
    let want = |name: &str| only.is_empty() || only.iter().any(|a| a == name);
    if want("lavapool") {
        scene(&dest, "lavapool", None, [0.0, 0.0, 0.0], -90.0, 32.0);
    }
    if want("obsidian") {
        scene(&dest, "obsidian", None, [0.0, 0.0, 0.0], -90.0, 34.0);
    }
    if want("inlava") {
        scene(&dest, "inlava", None, [0.0, 0.0, 0.0], -90.0, 10.0);
    }
    if want("cave") {
        scene(
            &dest,
            "cave",
            Some(ChunkPos::new(-1, -3)),
            [0.0, 0.0, 0.0],
            -90.0,
            25.0,
        );
    }
}

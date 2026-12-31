//! Playable world assembly + G7 chunk streaming (platform
//! glue, no new game rules): load OG worldgen JSON from the
//! extracted client-data cache, generate chunks with the C3
//! generator, light them with the C4 engine, expose the
//! result to the mesher. G7: the generator/random state are
//! retained so chunks stream in around the player (generate
//! or saved-overlay or retained-edited, then light) and
//! G9/G10: scheduled fluid ticks (water delay 5, lava
//! delay 30 overworld) with neighbour updates on every
//! edit, plus LiquidBlock shouldSpreadLiquid conversion
//! (lava + water neighbour -> obsidian/cobblestone);
//! generated/loaded chunks schedule non-source fluid
//! plus sources exposed to air (springs/waterfalls),
//! never settled ocean/lake surface. Generated
//! lava/water adjacency does not convert on load (OG
//! worldgen placement fires no neighbour update).
//! unload beyond the effective render radius (cap 3 chunks,
//! stated Helio G96 perf guard in Options). Edited chunks
//! are retained in memory on unload so edits persist to the
//! next save; unedited chunks regenerate / reload from the
//! region file. The C6 invisible wall is removed: unloaded
//! space is air for collision/interaction, and the game
//! loop pauses player physics while the player chunk is
//! unloaded. G8: real biome source, carvers and features in generation.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use crate::net::minecraft::client::renderer::chunk::section_compiler::MeshWorld;
use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::core::registries::built_in_registries::BuiltInRegistries;
use crate::net::minecraft::resources::identifier::Identifier;
use crate::net::minecraft::world::level::block::state::block_state::BlockState;
use crate::net::minecraft::world::level::block::state::properties::property::PropertyValue;
use crate::net::minecraft::world::level::chunk::level_chunk::LevelChunk;
use crate::net::minecraft::world::level::chunk::light_chunk_getter::LightChunks;
use crate::net::minecraft::world::level::chunk::paletted_container_factory::PalettedContainerFactory;
use crate::net::minecraft::world::level::chunk_pos::ChunkPos;
use crate::net::minecraft::world::level::level_height_accessor::LevelHeightAccessorImpl;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function::DensityFunction;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_functions::{
    self, DensityFunctionResolver,
};
use crate::net::minecraft::world::level::levelgen::material::condition::material_condition::MaterialCondition;
use crate::net::minecraft::world::level::levelgen::material::material_rules::{
    self, MaterialResolver,
};
use crate::net::minecraft::world::level::levelgen::material::rule::material_rule::MaterialRule;
use crate::net::minecraft::world::level::levelgen::noise_based_chunk_generator::{
    NoiseBasedChunkGenerator, WorldgenData,
};
use crate::net::minecraft::world::level::levelgen::noise_generator_settings::NoiseGeneratorSettings;
use crate::net::minecraft::world::level::levelgen::random_state::RandomState;
use crate::net::minecraft::world::level::levelgen::synth::normal_noise::NormalNoise;
use crate::net::minecraft::world::level::levelgen::synth::normal_noise__parameters::Parameters;
use crate::net::minecraft::world::level::light_layer::LightLayer;
use crate::net::minecraft::world::level::lighting::level_light_engine::LevelLightEngine;
use crate::net::minecraft::world::level::material::flowing_fluid::{self, FluidWorld};
use crate::net::minecraft::world::level::material::fluid::Fluid;
use crate::net::minecraft::world::level::material::fluid_state::FluidState;

use super::json::{self, Value};

/// Initial prepare radius (5x5 around spawn / saved
/// player); streaming then expands to the effective
/// render radius (OG 2..=32, I2) over budgeted frames.
pub const PLAYABLE_RADIUS: i32 = 2;
/// Per-frame streaming budget (no phone FPS claim;
/// device acceptance is Jayson's Helio G96 test):
/// chunk loads are time-budgeted in the Android loop
/// (at least 1 load, then more while under
/// STREAM_LOAD_BUDGET_MS, cap STREAM_MAX_LOADS_PER_FRAME),
/// nearest missing chunk first; unloads farthest first.
/// Chunk generation is atomic in the C3 generator, so a
/// single load can exceed the budget — the budget bounds
/// how many start per frame, it does not claim zero
/// spike on the G96. I2: with render distance up to the
/// OG 32, a fixed 1 load/frame would take ~10s+ to fill
/// radius 12 even when generation is fast.
pub const STREAM_MAX_LOADS_PER_FRAME: usize = 4;
pub const STREAM_MAX_MESHES_PER_FRAME: usize = 4;
pub const STREAM_MAX_UNLOADS_PER_FRAME: usize = 4;
pub const STREAM_LOAD_BUDGET_MS: u64 = 5;
/// Perf (stream D): mesh drain is time-budgeted in the
/// Android loop (at least one section, cap 16/frame) rather
/// than fixed-count; STREAM_MAX_MESHES_PER_FRAME remains the
/// documented minimum-throughput reference.
pub const STREAM_MESH_BUDGET_MS: u64 = 4;

pub type SavedChunkLoader = Box<
    dyn FnMut(
        ChunkPos,
        &Rc<BuiltInRegistries>,
        LevelHeightAccessorImpl,
    ) -> Result<Option<LevelChunk>, String>,
>;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StreamReport {
    pub loaded: Vec<ChunkPos>,
    pub unloaded: Vec<ChunkPos>,
}

struct DataResolver {
    root: PathBuf,
    functions: RefCell<HashMap<Identifier, Rc<dyn DensityFunction>>>,
    noises: RefCell<HashMap<Identifier, NormalNoise>>,
    rules: RefCell<HashMap<Identifier, Rc<dyn MaterialRule>>>,
    conditions: RefCell<HashMap<Identifier, Rc<dyn MaterialCondition>>>,
}

impl DataResolver {
    fn load_json(&self, relative: &str) -> Result<Value, String> {
        let path = self.root.join("data/minecraft/worldgen").join(relative);
        let text = fs::read_to_string(&path)
            .map_err(|e| format!("missing OG data {}: {e}", path.display()))?;
        json::parse(&text).map_err(|e| format!("parse {}: {e}", path.display()))
    }

    fn preload_all_noises(&self) -> Result<(), String> {
        let dir = self.root.join("data/minecraft/worldgen/noise");
        for entry in fs::read_dir(&dir).map_err(|e| e.to_string())? {
            let path = entry.map_err(|e| e.to_string())?.path();
            if path.extension().is_none_or(|ext| ext != "json") {
                continue;
            }
            let name = path
                .file_stem()
                .ok_or("noise file stem")?
                .to_string_lossy()
                .to_string();
            self.resolve_noise(&Identifier::with_default_namespace(&name))?;
        }
        Ok(())
    }

    fn noise_parameters(&self) -> HashMap<Identifier, NormalNoise> {
        self.noises.borrow().clone()
    }
}

impl DensityFunctionResolver for DataResolver {
    fn resolve_function(&self, id: &Identifier) -> Result<Rc<dyn DensityFunction>, String> {
        if let Some(f) = self.functions.borrow().get(id) {
            return Ok(f.clone());
        }
        let value = self.load_json(&format!("density_function/{}.json", id.get_path()))?;
        let function = density_functions::from_json(&value, self)?;
        self.functions
            .borrow_mut()
            .insert(id.clone(), function.clone());
        Ok(function)
    }

    fn resolve_noise(&self, id: &Identifier) -> Result<NormalNoise, String> {
        if let Some(n) = self.noises.borrow().get(id) {
            return Ok(n.clone());
        }
        let value = self.load_json(&format!("noise/{}.json", id.get_path()))?;
        let noise = NormalNoise::new(Parameters::from_json(&value)?);
        self.noises.borrow_mut().insert(id.clone(), noise.clone());
        Ok(noise)
    }
}

impl MaterialResolver for DataResolver {
    fn resolve_rule(&self, id: &Identifier) -> Result<Rc<dyn MaterialRule>, String> {
        if let Some(r) = self.rules.borrow().get(id) {
            return Ok(r.clone());
        }
        let value = self.load_json(&format!("material_rule/{}.json", id.get_path()))?;
        let rule = material_rules::rule_from_json(&value, self)?;
        self.rules.borrow_mut().insert(id.clone(), rule.clone());
        Ok(rule)
    }

    fn resolve_condition(&self, id: &Identifier) -> Result<Rc<dyn MaterialCondition>, String> {
        if let Some(c) = self.conditions.borrow().get(id) {
            return Ok(c.clone());
        }
        let value = self.load_json(&format!("material_condition/{}.json", id.get_path()))?;
        let condition = material_rules::condition_from_json(&value, self)?;
        self.conditions
            .borrow_mut()
            .insert(id.clone(), condition.clone());
        Ok(condition)
    }
}

pub struct PlayableWorld {
    pub registries: Rc<BuiltInRegistries>,
    pub chunks: LightChunks,
    pub engine: LevelLightEngine,
    pub spawn: BlockPos,
    /// Current streaming centre (player chunk).
    pub center_chunk: ChunkPos,
    /// Effective streaming radius in chunks (OG 2..=32).
    pub radius: i32,
    pub air: BlockState,
    /// Sections needing remesh (edits, light updates,
    /// streamed chunk + border neighbours), drained by the
    /// renderer under the per-frame mesh budget.
    pub dirty_sections: Vec<(i32, i32, i32)>,
    /// I2: dedup mirror of dirty_sections (queue can hold
    /// thousands of sections at render distance 12+;
    /// Vec::contains per push was O(n) each).
    dirty_set: HashSet<(i32, i32, i32)>,
    generator: NoiseBasedChunkGenerator,
    random_state: RandomState,
    factory: PalettedContainerFactory,
    accessor: LevelHeightAccessorImpl,
    edited_chunks: HashSet<ChunkPos>,
    retained_edited: HashMap<ChunkPos, LevelChunk>,
    /// G9 scheduled fluid ticks: pos -> due game time
    /// (earliest wins; OG LevelTicks ordering simplified
    /// to due-time then position, stated).
    fluid_ticks: BTreeMap<(i64, i32, i32, i32), BlockPos>,
    fluid_tick_due: HashMap<BlockPos, i64>,
    /// G10 RNG stream for LavaFluid getSpreadDelay
    /// (OG Level.getRandom; xorshift64 seeded from the
    /// world seed, deterministic per world).
    fluid_rng_state: u64,
    pub game_time: i64,
    saved_chunk_loader: Option<SavedChunkLoader>,
    /// G12 queued fizz positions (level event 1501).
    pub fizz_events: Vec<BlockPos>,
}

/// One generator stack (OG ChunkMap worker equivalent):
/// parsed worldgen data + generator + random state. The
/// density/material graphs are Rc-based and not Send, so
/// parallel terrain workers each build their own stack from
/// the same data root + seed — deterministic because chunk
/// terrain depends only on (seed, chunk pos), verified by
/// the chunk-alone == chunk-in-grid test.
struct GeneratorStack {
    generator: NoiseBasedChunkGenerator,
    random_state: RandomState,
    registries: Rc<BuiltInRegistries>,
    factory: PalettedContainerFactory,
    accessor: LevelHeightAccessorImpl,
    resolver: DataResolver,
}

fn build_generator_stack(data_root: &Path, seed: i64) -> Result<GeneratorStack, String> {
    let resolver = DataResolver {
        root: data_root.to_path_buf(),
        functions: RefCell::new(HashMap::new()),
        noises: RefCell::new(HashMap::new()),
        rules: RefCell::new(HashMap::new()),
        conditions: RefCell::new(HashMap::new()),
    };
    resolver.preload_all_noises()?;
    let settings_value = resolver.load_json("noise_settings/overworld.json")?;
    let settings = NoiseGeneratorSettings::from_json(&settings_value, &resolver)?;
    let material_rule = resolver.resolve_rule(&settings.material_rule)?;
    let random_state =
        RandomState::create_for_testing(resolver.noise_parameters(), seed, &settings);
    let worldgen_data = WorldgenData::load(data_root)?;
    let generator = NoiseBasedChunkGenerator::new(settings.clone(), material_rule, worldgen_data)?;
    let registries = Rc::new(BuiltInRegistries::bootstrap());
    let factory = PalettedContainerFactory::create(&registries, 68, 1);
    let accessor = LevelHeightAccessorImpl::create(
        settings.noise_settings.min_y,
        settings.noise_settings.height,
    );
    Ok(GeneratorStack {
        generator,
        random_state,
        registries,
        factory,
        accessor,
        resolver,
    })
}

impl PlayableWorld {
    /// Generate + light the playable area from extracted OG data.
    /// `seed` is the world seed (C8 menu will own seed choice; C5
    /// proof uses a fixed documented seed from the caller).
    pub fn build(data_root: &Path, seed: i64, radius: i32) -> Result<Self, String> {
        Self::build_with_progress(data_root, seed, radius, &mut |_, _| {})
    }

    /// C8: build with honest progress (fraction of chunks
    /// generated, then lighting) for the generating screen.
    pub fn build_with_progress(
        data_root: &Path,
        seed: i64,
        radius: i32,
        progress: &mut dyn FnMut(f32, &str),
    ) -> Result<Self, String> {
        Self::build_with_progress_center(data_root, seed, radius, None, progress)
    }

    /// G7: initial prepare centred on the saved player
    /// chunk when loading (spawn is still found for
    /// respawn), so a far-from-spawn save does not start
    /// in unloaded space.
    pub fn build_with_progress_center(
        data_root: &Path,
        seed: i64,
        radius: i32,
        center_override: Option<ChunkPos>,
        progress: &mut dyn FnMut(f32, &str),
    ) -> Result<Self, String> {
        progress(0.0, "loading worldgen data");
        let GeneratorStack {
            generator,
            random_state,
            registries,
            factory,
            accessor,
            resolver,
        } = build_generator_stack(data_root, seed)?;

        let generate = |pos: ChunkPos| {
            let mut chunk = LevelChunk::new(pos, accessor, &factory);
            let report =
                generator.generate_chunk(&mut chunk, &random_state, registries.clone(), &factory);
            (chunk, report.fill)
        };
        let spawn = generator.find_spawn(
            &random_state,
            &|id| {
                resolver
                    .resolve_function(id)
                    .expect("resolve density function")
            },
            generate,
        );
        let center_chunk = center_override.unwrap_or_else(|| ChunkPos::containing(spawn));
        let mut chunks = LightChunks::new(accessor);
        let total = ((2 * radius + 1) * (2 * radius + 1)) as f32;
        let mut done = 0.0f32;
        // G9 tree bugfix: terrain for the whole grid first,
        // then decoration per chunk with spill into loaded
        // neighbours (OG WorldGenRegion), so border trees
        // are complete, not halved.
        // Perf (stream D): terrain generation parallelised
        // across worker threads (each with its own generator
        // stack, same seed/data); decoration stays sequential
        // in grid order on this thread so spill writes are
        // deterministic and identical to the sequential build.
        // Progress reports completed chunks as they arrive —
        // the generating-screen percent is real.
        let positions: Vec<ChunkPos> = (-radius..=radius)
            .flat_map(|dz| {
                (-radius..=radius)
                    .map(move |dx| ChunkPos::new(center_chunk.x() + dx, center_chunk.z() + dz))
            })
            .collect();
        let workers = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1)
            .min(4)
            .min(positions.len());
        let mut possible_map: HashMap<ChunkPos, Vec<i32>> = HashMap::new();
        if workers <= 1 {
            for pos in &positions {
                let mut chunk = LevelChunk::new(*pos, accessor, &factory);
                let (_fill, possible_biomes) = generator.generate_chunk_terrain(
                    &mut chunk,
                    &random_state,
                    registries.clone(),
                    &factory,
                );
                chunks.chunks.insert(*pos, chunk);
                possible_map.insert(*pos, possible_biomes);
                done += 1.0;
                progress(
                    done / total * 0.7,
                    &format!("generating terrain chunk {}/{}", done as i32, total as i32),
                );
            }
        } else {
            let (sender, receiver) =
                std::sync::mpsc::channel::<Result<(ChunkPos, LevelChunk, Vec<i32>), String>>();
            let mut handles = Vec::new();
            for worker in 0..workers {
                let assigned: Vec<ChunkPos> = positions
                    .iter()
                    .enumerate()
                    .filter(|(index, _)| index % workers == worker)
                    .map(|(_, pos)| *pos)
                    .collect();
                let sender = sender.clone();
                let data_root = data_root.to_path_buf();
                handles.push(std::thread::spawn(move || {
                    let stack = match build_generator_stack(&data_root, seed) {
                        Ok(stack) => stack,
                        Err(e) => {
                            let _ = sender.send(Err(e));
                            return;
                        }
                    };
                    for pos in assigned {
                        let mut chunk = LevelChunk::new(pos, stack.accessor, &stack.factory);
                        let (_fill, possible_biomes) = stack.generator.generate_chunk_terrain(
                            &mut chunk,
                            &stack.random_state,
                            stack.registries.clone(),
                            &stack.factory,
                        );
                        if sender.send(Ok((pos, chunk, possible_biomes))).is_err() {
                            return;
                        }
                    }
                }));
            }
            drop(sender);
            let mut first_error: Option<String> = None;
            for result in receiver {
                match result {
                    Ok((pos, chunk, possible_biomes)) => {
                        chunks.chunks.insert(pos, chunk);
                        possible_map.insert(pos, possible_biomes);
                        done += 1.0;
                        progress(
                            done / total * 0.7,
                            &format!("generating terrain chunk {}/{}", done as i32, total as i32),
                        );
                    }
                    Err(e) => {
                        if first_error.is_none() {
                            first_error = Some(e);
                        }
                    }
                }
            }
            for handle in handles {
                let _ = handle.join();
            }
            if let Some(e) = first_error {
                return Err(e);
            }
            if chunks.chunks.len() != positions.len() {
                return Err(format!(
                    "terrain generation incomplete: {}/{} chunks",
                    chunks.chunks.len(),
                    positions.len()
                ));
            }
        }
        let possible: Vec<(ChunkPos, Vec<i32>)> = positions
            .iter()
            .map(|pos| (*pos, possible_map.remove(pos).expect("terrain result")))
            .collect();
        for (i, (pos, possible_biomes)) in possible.iter().enumerate() {
            generator.decorate_chunk(
                &mut chunks.chunks,
                *pos,
                &random_state,
                registries.clone(),
                possible_biomes,
            );
            progress(
                0.7 + (i as f32 + 1.0) / total * 0.15,
                &format!("decorating chunk {}/{}", i + 1, total as i32),
            );
        }
        let air = registries
            .block_by_name("air")
            .ok_or("air block")?
            .default_block_state();
        let bedrock = registries
            .block_by_name("bedrock")
            .ok_or("bedrock block")?
            .default_block_state();
        let mut engine = LevelLightEngine::new(accessor, true, true, bedrock, air.clone());
        progress(0.9, &format!("lighting {} chunks", chunks.chunks.len()));
        engine.light_area(&mut chunks, center_chunk, radius, &air);
        progress(1.0, "done");
        let mut world = Self {
            registries,
            chunks,
            engine,
            spawn,
            center_chunk,
            radius,
            air,
            dirty_sections: Vec::new(),
            dirty_set: HashSet::new(),
            generator,
            random_state,
            factory,
            accessor,
            edited_chunks: HashSet::new(),
            retained_edited: HashMap::new(),
            saved_chunk_loader: None,
            fizz_events: Vec::new(),
            fluid_ticks: BTreeMap::new(),
            fluid_tick_due: HashMap::new(),
            fluid_rng_state: (seed as u64) ^ 0x9E3779B97F4A7C15,
            game_time: 0,
        };
        let initial: Vec<ChunkPos> = world.chunks.chunks.keys().copied().collect();
        for pos in initial {
            world.schedule_chunk_fluids(pos);
        }
        Ok(world)
    }

    pub fn set_stream_radius(&mut self, radius: i32) {
        // I2: OG renderDistance range 2..=32 (0/1 kept
        // for host fixtures); the old cap of 3 ignored
        // Jayson's 12-chunk setting.
        self.radius = radius.clamp(0, 32);
    }

    /// Queue one section for remesh (deduped).
    pub fn queue_dirty_section(&mut self, key: (i32, i32, i32)) {
        if (-4..20).contains(&key.1) && self.has_chunk(ChunkPos::new(key.0, key.2)) {
            // I4 perf: the dedup set mirrors the queue, so a
            // failed insert already proves the key is queued.
            // The old `|| !dirty_sections.contains(&key)`
            // fallback ran an O(queue) scan on EVERY duplicate
            // — and border sections are re-queued on every
            // neighbouring chunk load, so at render distance
            // 12 (queue in the thousands) each load paid
            // ~40 full scans. Only when the lengths disagree
            // (dirty_sections is pub; host tests clear /
            // mem::take it directly) rebuild the mirror once,
            // then take the same fast path.
            if self.dirty_set.len() != self.dirty_sections.len() {
                self.dirty_set = self.dirty_sections.iter().copied().collect();
            }
            if self.dirty_set.insert(key) {
                self.dirty_sections.push(key);
            }
        }
    }

    pub fn clear_dirty_sections(&mut self) {
        self.dirty_sections.clear();
        self.dirty_set.clear();
    }

    /// I2 mesh-queue priority: nearest chunk first, then
    /// sections nearest the player's section height —
    /// the old chunk-distance-only sort meshed deep
    /// underground sections before the surface/water
    /// section of the same chunk, starving visible
    /// terrain (and water) behind ~8 underground
    /// sections per chunk at large render distance.
    pub fn sort_dirty_sections(&mut self, player_chunk: ChunkPos, player_section_y: i32) {
        let key_of = |key: &(i32, i32, i32)| {
            let dx = key.0 - player_chunk.x();
            let dz = key.2 - player_chunk.z();
            (dx * dx + dz * dz, (key.1 - player_section_y).abs(), key.1)
        };
        // I4 perf: already-sorted queues (player standing
        // still, no new sections) skip the O(n log n) sort
        // for an O(n) check.
        if self
            .dirty_sections
            .windows(2)
            .all(|pair| key_of(&pair[0]) <= key_of(&pair[1]))
        {
            return;
        }
        self.dirty_sections.sort_by_key(key_of);
    }

    /// I4 perf: bring only the first `count` sections into
    /// mesh-priority order (the Android loop drains at most
    /// 16/frame under its time budget), leaving the tail
    /// unsorted for the next frame's selection. Full-sorting
    /// a multi-thousand-section queue every frame at render
    /// distance 12 cost more than the meshing it scheduled.
    /// Selection key adds (x, z) as final tie-breakers so
    /// the chosen prefix is a total order — deterministic
    /// regardless of queue history; priority semantics
    /// (nearest chunk, then section height nearest player)
    /// are unchanged, so surface/water still mesh before
    /// deep underground and far translucent sections are
    /// reached strictly near->far.
    pub fn prioritize_dirty_sections(
        &mut self,
        player_chunk: ChunkPos,
        player_section_y: i32,
        count: usize,
    ) {
        let key_of = |key: &(i32, i32, i32)| {
            let dx = key.0 - player_chunk.x();
            let dz = key.2 - player_chunk.z();
            (
                dx * dx + dz * dz,
                (key.1 - player_section_y).abs(),
                key.1,
                key.0,
                key.2,
            )
        };
        let count = count.min(self.dirty_sections.len());
        if count == 0 {
            return;
        }
        if count < self.dirty_sections.len() {
            self.dirty_sections
                .select_nth_unstable_by_key(count - 1, key_of);
        }
        self.dirty_sections[..count].sort_by_key(key_of);
    }

    /// Remove and return the first `count` queued
    /// sections (after sort_dirty_sections), keeping the
    /// dedup set in sync. Replaces Vec::remove(0) in a
    /// loop (O(n) per section).
    pub fn drain_dirty_front(&mut self, count: usize) -> Vec<(i32, i32, i32)> {
        let count = count.min(self.dirty_sections.len());
        let drained: Vec<_> = self.dirty_sections.drain(..count).collect();
        for key in &drained {
            self.dirty_set.remove(key);
        }
        drained
    }

    pub fn set_saved_chunk_loader(&mut self, loader: SavedChunkLoader) {
        self.saved_chunk_loader = Some(loader);
    }

    /// G8: zoomed biome id at a block position (plains when
    /// the chunk is unloaded).
    pub fn biome_at(&self, x: i32, y: i32, z: i32) -> i32 {
        let pos = ChunkPos::containing(BlockPos::new(x, y, z));
        match self.chunks.chunks.get(&pos) {
            Some(chunk) => chunk.access().get_biome(x, y, z),
            None => 1,
        }
    }

    pub fn biomes(&self) -> &Rc<Vec<crate::net::minecraft::world::level::biome::biome::Biome>> {
        self.generator.biomes()
    }

    pub fn has_chunk(&self, pos: ChunkPos) -> bool {
        self.chunks.chunks.contains_key(&pos)
    }

    pub fn loaded_chunk_count(&self) -> usize {
        self.chunks.chunks.len()
    }

    pub fn is_edited(&self, pos: ChunkPos) -> bool {
        self.edited_chunks.contains(&pos)
    }

    pub fn retained_edited_chunks(&self) -> &HashMap<ChunkPos, LevelChunk> {
        &self.retained_edited
    }

    fn generate_chunk_terrain(&self, pos: ChunkPos) -> (LevelChunk, Vec<i32>) {
        let mut chunk = LevelChunk::new(pos, self.accessor, &self.factory);
        let (_fill, possible) = self.generator.generate_chunk_terrain(
            &mut chunk,
            &self.random_state,
            self.registries.clone(),
            &self.factory,
        );
        (chunk, possible)
    }

    fn queue_chunk_sections(&mut self, pos: ChunkPos, include_borders: bool) {
        // I2: only queue sections that contain blocks.
        // The old code queued all 24 section heights for
        // the chunk plus 4 border neighbours (120 keys
        // per chunk load, most of them empty sky/deep
        // sections); at render distance 12 the mesh queue
        // grew faster than the 4ms/frame drain and far
        // sections — water included — never meshed. An
        // all-air section has no quads and border face
        // changes land in the non-air neighbour section,
        // so skipping it cannot hide geometry. (Edits
        // queue their section directly, including a
        // section emptied by the edit.)
        let mut chunks = vec![pos];
        if include_borders {
            chunks.push(ChunkPos::new(pos.x() - 1, pos.z()));
            chunks.push(ChunkPos::new(pos.x() + 1, pos.z()));
            chunks.push(ChunkPos::new(pos.x(), pos.z() - 1));
            chunks.push(ChunkPos::new(pos.x(), pos.z() + 1));
        }
        for chunk_pos in chunks {
            let Some(chunk) = self.chunks.chunks.get(&chunk_pos) else {
                continue;
            };
            let nonempty: Vec<i32> = chunk
                .access()
                .get_sections()
                .iter()
                .enumerate()
                .filter(|(_, section)| !section.has_only_air())
                .map(|(index, _)| index as i32 - 4)
                .collect();
            for section_y in nonempty {
                self.queue_dirty_section((chunk_pos.x(), section_y, chunk_pos.z()));
            }
        }
    }

    fn drain_light_dirty(&mut self) {
        let sections: Vec<_> = self.chunks.light_dirty.borrow_mut().drain(..).collect();
        for section in sections {
            self.queue_dirty_section((section.x(), section.y(), section.z()));
        }
    }

    /// Stream one chunk in: retained-edited first, then
    /// saved region chunk, then generated terrain; light
    /// it against its neighbours and queue its sections
    /// (plus border neighbours) for budgeted meshing.
    pub fn load_chunk(&mut self, pos: ChunkPos) -> Result<bool, String> {
        if self.has_chunk(pos) {
            return Ok(false);
        }
        let mut decorate_possible: Option<Vec<i32>> = None;
        let chunk = if let Some(chunk) = self.retained_edited.remove(&pos) {
            chunk
        } else if let Some(loader) = self.saved_chunk_loader.as_mut() {
            match loader(pos, &self.registries.clone(), self.accessor)? {
                Some(chunk) => chunk,
                None => {
                    let (chunk, possible) = self.generate_chunk_terrain(pos);
                    decorate_possible = Some(possible);
                    chunk
                }
            }
        } else {
            let (chunk, possible) = self.generate_chunk_terrain(pos);
            decorate_possible = Some(possible);
            chunk
        };
        self.chunks.chunks.insert(pos, chunk);
        if let Some(possible) = decorate_possible {
            // Decoration spills into loaded neighbours;
            // neighbour-origin spill into this chunk already
            // ran earlier (stated streaming difference).
            self.generator.decorate_chunk(
                &mut self.chunks.chunks,
                pos,
                &self.random_state,
                self.registries.clone(),
                &possible,
            );
        }
        self.chunks.light_dirty.borrow_mut().clear();
        let air = self.air.clone();
        self.engine.light_chunk(&mut self.chunks, pos, &air);
        self.drain_light_dirty();
        self.queue_chunk_sections(pos, true);
        self.schedule_chunk_fluids(pos);
        Ok(true)
    }

    /// Stream one chunk out: edited chunks are retained
    /// for the next save / re-entry; light data is purged
    /// and border sections queue for remesh.
    pub fn unload_chunk(&mut self, pos: ChunkPos) -> bool {
        let Some(chunk) = self.chunks.chunks.remove(&pos) else {
            return false;
        };
        if self.edited_chunks.contains(&pos) {
            self.retained_edited.insert(pos, chunk);
        }
        self.dirty_sections
            .retain(|key| !(key.0 == pos.x() && key.2 == pos.z()));
        self.dirty_set
            .retain(|key| !(key.0 == pos.x() && key.2 == pos.z()));
        self.chunks.light_dirty.borrow_mut().clear();
        self.engine.unload_chunk(&mut self.chunks, pos);
        self.drain_light_dirty();
        self.queue_chunk_sections(pos, true);
        true
    }

    /// One budgeted streaming step around the player chunk:
    /// unload farthest beyond-radius chunks first, then
    /// load nearest missing chunks inside the radius.
    pub fn stream_tick(
        &mut self,
        player_chunk: ChunkPos,
        max_loads: usize,
        max_unloads: usize,
    ) -> Result<StreamReport, String> {
        self.center_chunk = player_chunk;
        let radius = self.radius;
        let mut report = StreamReport::default();
        let mut unload_candidates: Vec<ChunkPos> = self
            .chunks
            .chunks
            .keys()
            .copied()
            .filter(|pos| {
                (pos.x() - player_chunk.x()).abs() > radius
                    || (pos.z() - player_chunk.z()).abs() > radius
            })
            .collect();
        // I4 perf: select only the farthest max_unloads
        // instead of sorting every out-of-radius chunk;
        // (x, z) tie-breakers make the order total and
        // deterministic (HashMap key order was not).
        let unload_key = |pos: &ChunkPos| {
            let dx = pos.x() - player_chunk.x();
            let dz = pos.z() - player_chunk.z();
            (std::cmp::Reverse(dx * dx + dz * dz), pos.x(), pos.z())
        };
        let unload_count = max_unloads.min(unload_candidates.len());
        if unload_count > 0 && unload_count < unload_candidates.len() {
            unload_candidates.select_nth_unstable_by_key(unload_count - 1, unload_key);
        }
        unload_candidates[..unload_count].sort_by_key(unload_key);
        for pos in unload_candidates.into_iter().take(max_unloads) {
            if self.unload_chunk(pos) {
                report.unloaded.push(pos);
            }
        }
        let mut load_candidates = Vec::new();
        for dz in -radius..=radius {
            for dx in -radius..=radius {
                let pos = ChunkPos::new(player_chunk.x() + dx, player_chunk.z() + dz);
                if !self.has_chunk(pos) {
                    load_candidates.push(pos);
                }
            }
        }
        // I4 perf: the Android loop loads 1 chunk per
        // stream_tick call (time-budgeted, cap 4/frame), so
        // fully sorting ~600 missing candidates at render
        // distance 12 on every call was pure overhead.
        // Select the nearest max_loads, sort only those.
        // (dz, dx) tie-breakers reproduce the old stable
        // sort's generation order exactly — near->far fill
        // order is unchanged.
        let load_key = |pos: &ChunkPos| {
            let dx = pos.x() - player_chunk.x();
            let dz = pos.z() - player_chunk.z();
            (dx.abs().max(dz.abs()), dx * dx + dz * dz, dz, dx)
        };
        let load_count = max_loads.min(load_candidates.len());
        if load_count > 0 && load_count < load_candidates.len() {
            load_candidates.select_nth_unstable_by_key(load_count - 1, load_key);
        }
        load_candidates[..load_count].sort_by_key(load_key);
        for pos in load_candidates.into_iter().take(max_loads) {
            if self.load_chunk(pos)? {
                report.loaded.push(pos);
            }
        }
        Ok(report)
    }

    /// G9/G10: schedule a fluid tick (OG scheduleTick).
    pub fn schedule_fluid_tick(&mut self, pos: BlockPos, delay: i32) {
        if self
            .block_state(pos.get_x(), pos.get_y(), pos.get_z())
            .get_fluid_state()
            .is_empty()
        {
            return;
        }
        let due = self.game_time + delay.max(0) as i64;
        if let Some(existing) = self.fluid_tick_due.get(&pos) {
            if *existing <= due {
                return;
            }
            self.fluid_ticks
                .remove(&(*existing, pos.get_x(), pos.get_y(), pos.get_z()));
        }
        self.fluid_tick_due.insert(pos, due);
        self.fluid_ticks
            .insert((due, pos.get_x(), pos.get_y(), pos.get_z()), pos);
    }

    /// Neighbour update scheduling: the edited pos and its
    /// 6 neighbours, when they hold fluid (LiquidBlock
    /// onPlace/neighborChanged/updateShape; each fluid's
    /// own tick delay: water 5, lava 30).
    pub fn schedule_fluid_neighbors(&mut self, pos: BlockPos) {
        let schedule = |world: &mut Self, p: BlockPos| {
            let fluid = world
                .block_state(p.get_x(), p.get_y(), p.get_z())
                .get_fluid_state()
                .get_type();
            if !fluid.is_empty() {
                world.schedule_fluid_tick(p, fluid.get_tick_delay());
            }
        };
        schedule(self, pos);
        for dir in crate::net::minecraft::core::direction::Direction::VALUES {
            schedule(self, pos.relative(dir));
        }
    }

    pub fn pending_fluid_ticks(&self) -> usize {
        self.fluid_ticks.len()
    }

    /// Schedule generated/loaded chunk fluid that can move:
    /// every non-source, plus sources exposed to air below
    /// or horizontally (springs, waterfall lips, aquifer
    /// pockets). Settled ocean/river surface sources have
    /// water/solid neighbours and stay unscheduled, so
    /// oceans do not churn. Border sources also schedule
    /// when the neighbouring chunk is loaded later via
    /// that chunk's own scan of its border columns.
    pub fn schedule_chunk_fluids(&mut self, chunk_pos: ChunkPos) {
        let mut to_schedule: Vec<BlockPos> = Vec::new();
        {
            let Some(chunk) = self.chunks.chunks.get(&chunk_pos) else {
                return;
            };
            let base_x = chunk_pos.x() * 16;
            let base_z = chunk_pos.z() * 16;
            for (section_index, section) in chunk.access().get_sections().iter().enumerate() {
                if section.has_only_air() {
                    continue;
                }
                let base_y = -64 + section_index as i32 * 16;
                for ly in 0..16 {
                    for lz in 0..16 {
                        for lx in 0..16 {
                            let state = section.get_block_state(lx, ly, lz);
                            let fluid = state.get_fluid_state();
                            if fluid.is_empty() {
                                continue;
                            }
                            let pos = BlockPos::new(base_x + lx, base_y + ly, base_z + lz);
                            if !fluid.is_source() {
                                to_schedule.push(pos);
                                continue;
                            }
                            // Source: only when exposed to air
                            // below/horizontally, or on the
                            // chunk border (neighbour may be
                            // air in the next chunk).
                            let border = lx == 0 || lx == 15 || lz == 0 || lz == 15;
                            if border {
                                to_schedule.push(pos);
                                continue;
                            }
                            let exposed = [
                                pos.below(),
                                pos.north(),
                                pos.south(),
                                pos.west(),
                                pos.east(),
                            ]
                            .iter()
                            .any(|n| self.block_state(n.get_x(), n.get_y(), n.get_z()).is_air());
                            if exposed {
                                to_schedule.push(pos);
                            }
                        }
                    }
                }
            }
        }
        // Border sources facing water/solid in loaded
        // neighbours would churn once and settle (spread
        // finds no replaceable target); cap the initial
        // burst by only keeping border sources whose
        // outward neighbour is air or unloaded.
        for pos in to_schedule {
            let state = self.block_state(pos.get_x(), pos.get_y(), pos.get_z());
            if state.get_fluid_state().is_source() {
                let lx = pos.get_x() & 15;
                let lz = pos.get_z() & 15;
                if lx == 0 || lx == 15 || lz == 0 || lz == 15 {
                    let outward_air = [
                        (lx == 0, pos.west()),
                        (lx == 15, pos.east()),
                        (lz == 0, pos.north()),
                        (lz == 15, pos.south()),
                    ]
                    .iter()
                    .filter(|(edge, _)| *edge)
                    .any(|(_, n)| {
                        !self.has_chunk(ChunkPos::containing(*n))
                            || self.block_state(n.get_x(), n.get_y(), n.get_z()).is_air()
                    });
                    let exposed = [
                        pos.below(),
                        pos.north(),
                        pos.south(),
                        pos.west(),
                        pos.east(),
                    ]
                    .iter()
                    .any(|n| self.block_state(n.get_x(), n.get_y(), n.get_z()).is_air());
                    if !outward_air && !exposed {
                        continue;
                    }
                }
            }
            let delay = state.get_fluid_state().get_type().get_tick_delay();
            self.schedule_fluid_tick(pos, delay);
        }
    }

    /// One game tick of fluid updates (OG LevelTicks for
    /// fluids). Returns how many fluid ticks ran.
    pub fn tick_fluids(&mut self) -> usize {
        self.game_time += 1;
        let mut due: Vec<BlockPos> = Vec::new();
        while let Some((key, pos)) = self.fluid_ticks.first_key_value() {
            if key.0 > self.game_time {
                break;
            }
            let pos = *pos;
            self.fluid_ticks.pop_first();
            self.fluid_tick_due.remove(&pos);
            due.push(pos);
        }
        let mut ran = 0;
        for pos in due {
            if self.has_chunk(ChunkPos::containing(pos)) {
                flowing_fluid::tick(self, pos);
                ran += 1;
            }
        }
        ran
    }

    pub fn block_state(&self, x: i32, y: i32, z: i32) -> BlockState {
        let pos = ChunkPos::containing(BlockPos::new(x, y, z));
        match self.chunks.chunks.get(&pos) {
            Some(chunk) => chunk.get_block_state_xyz(x, y, z),
            None => self.air.clone(),
        }
    }
}

impl MeshWorld for PlayableWorld {
    fn block_state(&self, x: i32, y: i32, z: i32) -> BlockState {
        PlayableWorld::block_state(self, x, y, z)
    }

    fn biome_id(&self, x: i32, y: i32, z: i32) -> i32 {
        self.biome_at(x, y, z)
    }

    fn sky_light(&self, x: i32, y: i32, z: i32) -> i32 {
        self.engine
            .get_layer_listener(LightLayer::Sky)
            .get_light_value(BlockPos::new(x, y, z))
    }

    fn block_light(&self, x: i32, y: i32, z: i32) -> i32 {
        self.engine
            .get_layer_listener(LightLayer::Block)
            .get_light_value(BlockPos::new(x, y, z))
    }
}

impl crate::net::minecraft::world::entity::entity::CollisionWorld for PlayableWorld {
    /// Starter blocks: full-cube collision iff hasCollision
    /// (air noCollision; glass/leaves full cube, traced C6).
    /// G7: no invisible wall — unloaded space reads as air;
    /// the game loop pauses player physics until the player
    /// chunk streams in.
    fn is_solid(&self, x: i32, y: i32, z: i32) -> bool {
        let state = self.block_state(x, y, z);
        match self.registries.block.by_id_value(state.get_block_id()) {
            Some(block) => block.properties().has_collision,
            None => false,
        }
    }
    fn block_friction(&self, x: i32, y: i32, z: i32) -> f32 {
        let state = self.block_state(x, y, z);
        match self.registries.block.by_id_value(state.get_block_id()) {
            Some(block) => block.properties().friction,
            None => 0.6,
        }
    }
    fn has_chunk_at(&self, x: i32, z: i32) -> bool {
        self.has_chunk(ChunkPos::containing(BlockPos::new(x, 0, z)))
    }
    fn fluid_state(&self, x: i32, y: i32, z: i32) -> FluidState {
        self.block_state(x, y, z).get_fluid_state()
    }
    fn blocks_fluid_flow(&self, x: i32, y: i32, z: i32) -> bool {
        self.block_state(x, y, z).blocks_fluid_flow()
    }
    fn face_sturdy(
        &self,
        x: i32,
        y: i32,
        z: i32,
        direction: crate::net::minecraft::core::direction::Direction,
    ) -> bool {
        let _ = direction;
        self.block_state(x, y, z).collision_full()
    }
}

impl crate::net::minecraft::world::level::block_getter::BlockGetter for PlayableWorld {
    fn get_block_state(&self, pos: BlockPos) -> BlockState {
        self.block_state(pos.get_x(), pos.get_y(), pos.get_z())
    }
}

impl crate::net::minecraft::client::multiplayer::multi_player_game_mode::InteractionWorld
    for PlayableWorld
{
    fn registries(&self) -> &BuiltInRegistries {
        &self.registries
    }
    fn is_in_bounds(&self, pos: BlockPos) -> bool {
        if !(-64..=319).contains(&pos.get_y()) {
            return false;
        }
        self.has_chunk(ChunkPos::containing(pos))
    }
    /// C7 edit: chunk set + C4 relight + dirty-section record
    /// (edit section, face-adjacent sections when on a border,
    /// and every section the light engine reported).
    fn set_block_state(&mut self, pos: BlockPos, state: BlockState) -> bool {
        if !self.is_in_bounds(pos) {
            return false;
        }
        let chunk_pos = ChunkPos::containing(pos);
        let section_y = pos.get_y().div_euclid(16);
        let (old, was_empty, is_empty) = {
            let Some(chunk) = self.chunks.chunks.get_mut(&chunk_pos) else {
                return false;
            };
            let index = chunk.access().get_section_index(pos.get_y());
            let was_empty = chunk.access().get_section(index).has_only_air();
            let Some(old) = chunk.set_block_state(pos, state.clone(), 11) else {
                return false;
            };
            let is_empty = chunk.access().get_section(index).has_only_air();
            (old, was_empty, is_empty)
        };
        self.chunks.light_dirty.borrow_mut().clear();
        self.engine
            .on_block_changed(&mut self.chunks, pos, &old, &state, was_empty, is_empty);
        let mut dirty: Vec<(i32, i32, i32)> = vec![(chunk_pos.x(), section_y, chunk_pos.z())];
        // Border neighbours: mesher samples adjacent state/light.
        let (lx, ly, lz) = (pos.get_x() & 15, pos.get_y() & 15, pos.get_z() & 15);
        if lx == 0 {
            dirty.push((chunk_pos.x() - 1, section_y, chunk_pos.z()));
        }
        if lx == 15 {
            dirty.push((chunk_pos.x() + 1, section_y, chunk_pos.z()));
        }
        if lz == 0 {
            dirty.push((chunk_pos.x(), section_y, chunk_pos.z() - 1));
        }
        if lz == 15 {
            dirty.push((chunk_pos.x(), section_y, chunk_pos.z() + 1));
        }
        if ly == 0 {
            dirty.push((chunk_pos.x(), section_y - 1, chunk_pos.z()));
        }
        if ly == 15 {
            dirty.push((chunk_pos.x(), section_y + 1, chunk_pos.z()));
        }
        for section in self.chunks.light_dirty.borrow_mut().drain(..) {
            dirty.push((section.x(), section.y(), section.z()));
        }
        self.edited_chunks.insert(chunk_pos);
        for key in dirty {
            self.queue_dirty_section(key);
        }
        // G9/G10 neighbour updates: fluid at/around the
        // edit re-evaluates after its tick delay.
        self.schedule_fluid_neighbors(pos);
        // G10 LiquidBlock shouldSpreadLiquid: lava with a
        // water neighbour converts (obsidian/cobblestone).
        crate::net::minecraft::world::level::block::liquid_block::check_fluid_interactions(
            self, pos,
        );
        true
    }
}

impl FluidWorld for PlayableWorld {
    fn get_block_state(&self, pos: BlockPos) -> BlockState {
        self.block_state(pos.get_x(), pos.get_y(), pos.get_z())
    }

    fn set_block_state(&mut self, pos: BlockPos, state: BlockState) -> bool {
        <Self as crate::net::minecraft::client::multiplayer::multi_player_game_mode::InteractionWorld>::set_block_state(self, pos, state)
    }

    fn schedule_fluid_tick(&mut self, pos: BlockPos, delay: i32) {
        PlayableWorld::schedule_fluid_tick(self, pos, delay);
    }

    fn legacy_block_state(&self, fluid_state: FluidState) -> Option<BlockState> {
        match fluid_state.get_type() {
            Fluid::Empty => Some(self.air.clone()),
            Fluid::Water | Fluid::Lava => {
                let block = self
                    .registries
                    .block_by_name(fluid_state.get_type().name())?;
                Some(block.set_value(
                    &block.default_block_state(),
                    "level",
                    PropertyValue::Integer(fluid_state.get_legacy_level()),
                ))
            }
        }
    }

    fn named_block_state(&self, name: &str) -> Option<BlockState> {
        self.registries
            .block_by_name(name)
            .map(|b| b.default_block_state())
    }

    fn fluid_random_next_int(&mut self, bound: i32) -> i32 {
        // xorshift64* stream (OG Level.getRandom subset).
        let mut x = self.fluid_rng_state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.fluid_rng_state = x;
        let value = x.wrapping_mul(0x2545F4914F6CDD1D);
        ((value >> 32) % bound.max(1) as u64) as i32
    }

    fn fizz(&mut self, pos: BlockPos) {
        self.fizz_events.push(pos);
    }

    fn air_state(&self) -> BlockState {
        self.air.clone()
    }

    fn waterlogged_state(&self, state: &BlockState) -> Option<BlockState> {
        let block = self.registries.block.by_id_value(state.get_block_id())?;
        Some(block.set_value(state, "waterlogged", PropertyValue::Boolean(true)))
    }
}

//! Port of
//! `net/minecraft/world/level/levelgen/NoiseBasedChunkGenerator`
//! — C3b/G8, TESTED_PARTIAL. Decompiled individually (Vineflower
//! 1.12.0) 2026-12-30 + 2026-12-31 (G8 biomes/carvers/features).
//!
//! Chunk status order (OG ChunkStatus): empty ->
//! structure_starts -> structure_references -> noise_biomes ->
//! biomes -> terrain (carving mask generated inside terrain
//! building) -> features -> initialize_light -> light -> spawn
//! -> full. G8 implements noise_biomes, biomes, terrain and
//! features synchronously in `generate_chunk`; structures are
//! deferred (stated, never faked); lighting/spawn run in the
//! platform layer as before.
//!
//! Decoration spill (G9 tree bugfix): grid generation runs
//! terrain for all chunks, then decoration per chunk with
//! writes spilling into loaded neighbours (OG
//! WorldGenRegion), so border trees are complete.
//! Chunk-alone generate_chunk decorates a one-chunk map
//! (spill truncated, counted, stated). Possible-biome collection samples noise
//! biomes over the 3x3 chunk area (OG collects zoomed palettes
//! of the 3x3 loaded chunks; the resulting set only gates which
//! sorted feature indices run, and the biome check itself uses
//! the exact zoomed section biome).

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::rc::Rc;

use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::core::quart_pos::QuartPos;
use crate::net::minecraft::core::registries::built_in_registries::BuiltInRegistries;
use crate::net::minecraft::resources::identifier::Identifier;
use crate::net::minecraft::server::level::player_spawn_finder;
use crate::net::minecraft::world::level::biome::biome::{load_biomes, Biome};
use crate::net::minecraft::world::level::biome::biome_manager::{BiomeManager, NoiseBiomeResolver};
use crate::net::minecraft::world::level::biome::cached_chunk_biome_resolver::CachedChunkBiomeResolver;
use crate::net::minecraft::world::level::biome::climate::Sampler as ClimateSampler;
use crate::net::minecraft::world::level::biome::feature_sorter::{
    build_features_per_step, StepFeatureData,
};
use crate::net::minecraft::world::level::biome::multi_noise_biome_source::MultiNoiseBiomeSource;
use crate::net::minecraft::world::level::chunk::level_chunk::LevelChunk;
use crate::net::minecraft::world::level::chunk::paletted_container_factory::PalettedContainerFactory;
use crate::net::minecraft::world::level::chunk_pos::ChunkPos;
use crate::net::minecraft::world::level::dimension::dimension_type::DimensionType;
use crate::net::minecraft::world::level::level_height_accessor::{
    LevelHeightAccessor, LevelHeightAccessorImpl,
};
use crate::net::minecraft::world::level::levelgen::aquifer__fluid_picker::FluidPicker;
use crate::net::minecraft::world::level::levelgen::aquifer__fluid_status::FluidStatus;
use crate::net::minecraft::world::level::levelgen::carver::world_carver::{
    CarvingMask, WorldCarver,
};
use crate::net::minecraft::world::level::levelgen::chunk_terrain_builder::{
    ChunkTerrainBuilder, FillReport,
};
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function::DensityFunction;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler__bound::Bound;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_volume::DensityVolume;
use crate::net::minecraft::world::level::levelgen::densityfunction::sampler_context::SamplerContext;
use crate::net::minecraft::world::level::levelgen::heightmap::Types;
use crate::net::minecraft::world::level::levelgen::legacy_random_source::LegacyRandomSource;
use crate::net::minecraft::world::level::levelgen::material::rule::material_rule::MaterialRule;
use crate::net::minecraft::world::level::levelgen::noise_chunk::NoiseChunk;
use crate::net::minecraft::world::level::levelgen::noise_column::NoiseColumn;
use crate::net::minecraft::world::level::levelgen::noise_generator_settings::NoiseGeneratorSettings;
use crate::net::minecraft::world::level::levelgen::noise_settings::NoiseSettings;
use crate::net::minecraft::world::level::levelgen::noise_spawn_finder::NoiseSpawnFinder;
use crate::net::minecraft::world::level::levelgen::placement::feature_placer;
use crate::net::minecraft::world::level::levelgen::placement::placed_feature::PlacedFeature;
use crate::net::minecraft::world::level::levelgen::placement::placement_context::{
    DecorationReport, PlacementContext,
};
use crate::net::minecraft::world::level::levelgen::random_state::RandomState;
use crate::net::minecraft::world::level::levelgen::worldgen_random::WorldgenRandom;
use crate::net::minecraft::world::level::levelgen::xoroshiro_random_source::XoroshiroRandomSource;
use crate::platform::json;

/// Biome/feature/carver data loaded from extracted JAR JSON.
pub struct WorldgenData {
    pub biomes: Rc<Vec<Biome>>,
    pub placed_features: Rc<HashMap<String, PlacedFeature>>,
    pub carvers: HashMap<String, WorldCarver>,
}

impl WorldgenData {
    pub fn load(data_root: &Path) -> Result<WorldgenData, String> {
        let worldgen = data_root.join("data/minecraft/worldgen");
        let biomes = load_biomes(&|name| {
            std::fs::read_to_string(worldgen.join("biome").join(format!("{name}.json"))).ok()
        })?;
        let mut placed_features = HashMap::new();
        let placed_dir = worldgen.join("placed_feature");
        for entry in
            std::fs::read_dir(&placed_dir).map_err(|e| format!("placed_feature dir: {e}"))?
        {
            let path = entry.map_err(|e| e.to_string())?.path();
            if path.extension().is_none_or(|ext| ext != "json") {
                continue;
            }
            let name = path
                .file_stem()
                .ok_or("placed feature file stem")?
                .to_string_lossy()
                .to_string();
            let text = std::fs::read_to_string(&path)
                .map_err(|e| format!("read {}: {e}", path.display()))?;
            let value = json::parse(&text).map_err(|e| format!("parse {name}: {e}"))?;
            placed_features.insert(
                format!("minecraft:{name}"),
                PlacedFeature::from_json(&value)
                    .map_err(|e| format!("placed feature {name}: {e}"))?,
            );
        }
        let mut carvers = HashMap::new();
        let carver_dir = worldgen.join("carver");
        for entry in std::fs::read_dir(&carver_dir).map_err(|e| format!("carver dir: {e}"))? {
            let path = entry.map_err(|e| e.to_string())?.path();
            if path.extension().is_none_or(|ext| ext != "json") {
                continue;
            }
            let name = path
                .file_stem()
                .ok_or("carver file stem")?
                .to_string_lossy()
                .to_string();
            let text = std::fs::read_to_string(&path)
                .map_err(|e| format!("read {}: {e}", path.display()))?;
            let value = json::parse(&text).map_err(|e| format!("parse {name}: {e}"))?;
            carvers.insert(
                format!("minecraft:{name}"),
                WorldCarver::from_json(&value).map_err(|e| format!("carver {name}: {e}"))?,
            );
        }
        Ok(WorldgenData {
            biomes: Rc::new(biomes),
            placed_features: Rc::new(placed_features),
            carvers,
        })
    }
}

/// Perf (stream D): accumulated terrain-phase timings
/// (host profiling; Instant reads are per-chunk, negligible).
/// Printed by examples/perf_bench.rs.
#[derive(Debug, Default, Clone, Copy)]
pub struct TerrainPerf {
    pub chunks: u64,
    pub biome_resolver_ms: f64,
    pub biome_fill_ms: f64,
    pub carving_ms: f64,
    pub noise_chunk_ms: f64,
    pub biome_grid_ms: f64,
    pub rule_compile_ms: f64,
    pub fill_ms: f64,
    pub heightmap_ms: f64,
}

thread_local! {
    static TERRAIN_PERF: std::cell::Cell<TerrainPerf> =
        const { std::cell::Cell::new(TerrainPerf {
            chunks: 0, biome_resolver_ms: 0.0, biome_fill_ms: 0.0,
            carving_ms: 0.0, noise_chunk_ms: 0.0, biome_grid_ms: 0.0,
            rule_compile_ms: 0.0, fill_ms: 0.0, heightmap_ms: 0.0,
        }) };
}

pub fn take_terrain_perf() -> TerrainPerf {
    TERRAIN_PERF.with(|cell| cell.replace(TerrainPerf::default()))
}

fn perf_add(update: impl FnOnce(&mut TerrainPerf)) {
    TERRAIN_PERF.with(|cell| {
        let mut perf = cell.get();
        update(&mut perf);
        cell.set(perf);
    });
}

/// Per-chunk generation accounting (fill + decoration).
#[derive(Debug, Default, Clone)]
pub struct GenerationReport {
    pub fill: FillReport,
    pub decoration: DecorationReport,
}

struct GlobalFluidPicker {
    lava_status: FluidStatus,
    sea_status: FluidStatus,
    sea_level: i32,
}

impl FluidPicker for GlobalFluidPicker {
    fn compute_fluid(&self, _block_x: i32, block_y: i32, _block_z: i32) -> FluidStatus {
        if block_y < (-54).min(self.sea_level) {
            self.lava_status.clone()
        } else {
            self.sea_status.clone()
        }
    }
}

pub struct NoiseBasedChunkGenerator {
    /// Perf (stream D): source-biome cache for carving-mask
    /// generation, keyed (seed, quart_x, quart_z). Neighbour
    /// chunks query overlapping 17x17 source areas; the
    /// climate point sample behind each query is the carving
    /// phase's main cost. Bounded: cleared when full.
    carving_biome_cache: std::cell::RefCell<HashMap<(i64, i32, i32), i32>>,
    settings: NoiseGeneratorSettings,
    material_rule: Rc<dyn MaterialRule>,
    global_fluid_picker: Rc<dyn FluidPicker>,
    biome_source: Rc<MultiNoiseBiomeSource>,
    data: WorldgenData,
    features_per_step: Vec<StepFeatureData>,
}

impl NoiseBasedChunkGenerator {
    pub fn new(
        settings: NoiseGeneratorSettings,
        material_rule: Rc<dyn MaterialRule>,
        data: WorldgenData,
    ) -> Result<NoiseBasedChunkGenerator, String> {
        let global_fluid_picker = create_fluid_picker(&settings);
        let biome_source = Rc::new(MultiNoiseBiomeSource::overworld());
        let features_per_step =
            build_features_per_step(biome_source.possible_biomes(), &data.biomes)?;
        Ok(NoiseBasedChunkGenerator {
            carving_biome_cache: std::cell::RefCell::new(HashMap::new()),
            settings,
            material_rule,
            global_fluid_picker,
            biome_source,
            data,
            features_per_step,
        })
    }

    pub fn settings(&self) -> &NoiseGeneratorSettings {
        &self.settings
    }

    pub fn biomes(&self) -> &Rc<Vec<Biome>> {
        &self.data.biomes
    }

    pub fn biome_source(&self) -> &Rc<MultiNoiseBiomeSource> {
        &self.biome_source
    }

    pub fn features_per_step(&self) -> &[StepFeatureData] {
        &self.features_per_step
    }

    fn create_noise_chunk(
        &self,
        random_state: &RandomState,
        chunk_volume: DensityVolume,
    ) -> NoiseChunk {
        NoiseChunk::new(
            random_state,
            chunk_volume,
            &self.settings.noise_router.final_density,
            self.settings.aquifers.as_ref(),
            self.global_fluid_picker.clone(),
        )
    }

    fn chunk_volume(chunk_pos: ChunkPos, noise_settings: &NoiseSettings) -> DensityVolume {
        DensityVolume::new(
            16,
            noise_settings.height,
            16,
            chunk_pos.get_min_block_x(),
            noise_settings.min_y,
            chunk_pos.get_min_block_z(),
        )
    }

    pub fn climate_sampler(&self, random_state: &RandomState) -> ClimateSampler {
        let router = random_state.router();
        let context = SamplerContext::with_caches();
        let bound = |function: &Rc<dyn DensityFunction>| {
            Bound::new(random_state.get_sampler(function), context)
        };
        ClimateSampler {
            temperature: bound(&router.temperature),
            humidity: bound(&router.vegetation),
            continentalness: bound(&router.continents),
            erosion: bound(&router.erosion),
            depth: bound(&router.depth),
            weirdness: bound(&router.ridges),
        }
    }

    /// Noise biome id at quart coordinates (biome source over
    /// the climate sampler; used by tests and seed search).
    pub fn noise_biome_at(
        &self,
        random_state: &RandomState,
        quart_x: i32,
        quart_y: i32,
        quart_z: i32,
    ) -> i32 {
        let sampler = self.climate_sampler(random_state);
        self.biome_source
            .get_noise_biome(&sampler.sample(quart_x, quart_y, quart_z))
    }

    pub fn get_origin(
        &self,
        random_state: &RandomState,
        resolve: &dyn Fn(&Identifier) -> Rc<dyn DensityFunction>,
    ) -> ChunkPos {
        if self.settings.spawn_target.is_empty() {
            return ChunkPos::ZERO;
        }
        let samplers = random_state.samplers_with_context(SamplerContext::with_caches());
        ChunkPos::containing(NoiseSpawnFinder::find_spawn_position(
            &self.settings.spawn_target,
            &samplers,
            resolve,
        ))
    }

    pub fn get_base_column(
        &self,
        block_x: i32,
        block_z: i32,
        height_accessor: LevelHeightAccessorImpl,
        random_state: &RandomState,
    ) -> NoiseColumn {
        let noise_settings = self
            .settings
            .noise_settings
            .clamp_to_height_accessor(height_accessor.get_min_y(), height_accessor.get_max_y());
        if noise_settings.height <= 0 {
            return NoiseColumn::new(noise_settings.min_y, 0);
        }
        let volume = DensityVolume::new(
            1,
            noise_settings.height,
            1,
            block_x,
            noise_settings.min_y,
            block_z,
        );
        let mut noise_chunk = self.create_noise_chunk(random_state, volume);
        noise_chunk.prepare_column(0, 0).clone()
    }

    /// Full G8 chunk generation: noise biomes -> zoomed section
    /// biomes -> carving mask -> terrain fill -> heightmap prime
    /// -> decoration. Structures deferred (stated).
    pub fn generate_chunk(
        &self,
        chunk: &mut LevelChunk,
        random_state: &RandomState,
        registries: Rc<BuiltInRegistries>,
        factory: &PalettedContainerFactory,
    ) -> GenerationReport {
        let (fill, possible_biomes) =
            self.generate_chunk_terrain(chunk, random_state, registries.clone(), factory);
        let pos = chunk.get_pos();
        let mut map: HashMap<ChunkPos, LevelChunk> = HashMap::new();
        // One-chunk map: spill truncated/counted (stated).
        let owned = std::mem::replace(
            chunk,
            LevelChunk::new(pos, chunk.access().height_accessor(), factory),
        );
        map.insert(pos, owned);
        let decoration =
            self.decorate_chunk(&mut map, pos, random_state, registries, &possible_biomes);
        *chunk = map.remove(&pos).expect("center chunk");
        GenerationReport { fill, decoration }
    }

    /// Terrain phase only (biomes + fill + heightmap prime);
    /// returns fill report + possible biomes for decoration.
    pub fn generate_chunk_terrain(
        &self,
        chunk: &mut LevelChunk,
        random_state: &RandomState,
        registries: Rc<BuiltInRegistries>,
        factory: &PalettedContainerFactory,
    ) -> (FillReport, Vec<i32>) {
        let perf_t0 = std::time::Instant::now();
        let chunk_pos = chunk.get_pos();
        let sampler = self.climate_sampler(random_state);
        // Extended quart volume covering the 3x3 chunk area
        // (possible-biome collection) with the cached resolver's
        // 1-quart margin inside it.
        let min_quart_x = QuartPos::from_block(chunk_pos.get_min_block_x()) - 4;
        let min_quart_z = QuartPos::from_block(chunk_pos.get_min_block_z()) - 4;
        let min_section_y = chunk.access().get_min_section_y();
        let sections_count = chunk.access().get_max_section_y() - min_section_y + 1;
        let min_quart_y = QuartPos::from_section(min_section_y) - 1;
        let quart_size_y = sections_count * 4 + 2;
        let resolver = self.biome_source.create_resolver_for_chunk(
            &sampler,
            min_quart_x,
            min_quart_y,
            min_quart_z,
            12,
            quart_size_y,
            12,
        );
        let perf_resolver = perf_t0.elapsed().as_secs_f64() * 1e3;
        // NOISE_BIOMES status.
        chunk
            .access_mut()
            .fill_noise_biomes_from_noise(factory, &resolver);
        // BIOMES status: zoomed fill, seed obfuscateSeed(seed).
        let cached = CachedChunkBiomeResolver::new(
            chunk_pos,
            min_section_y,
            sections_count,
            &resolver,
            BiomeManager::<fn(i32, i32, i32) -> i32>::obfuscate_seed(random_state.seed()),
        );
        chunk.access_mut().fill_biomes(&cached);
        // Possible biomes over the 3x3 area (see module docs).
        let mut possible_biomes: Vec<i32> = Vec::new();
        for quart_x in min_quart_x..min_quart_x + 12 {
            for quart_z in min_quart_z..min_quart_z + 12 {
                for quart_y in min_quart_y + 1..min_quart_y + quart_size_y - 1 {
                    let biome = resolver.get_noise_biome(quart_x, quart_y, quart_z);
                    if self.biome_source.possible_biomes().contains(&biome)
                        && !possible_biomes.contains(&biome)
                    {
                        possible_biomes.push(biome);
                    }
                }
            }
        }
        let perf_biome_fill = perf_t0.elapsed().as_secs_f64() * 1e3 - perf_resolver;
        perf_add(|perf| {
            perf.chunks += 1;
            perf.biome_resolver_ms += perf_resolver;
            perf.biome_fill_ms += perf_biome_fill;
        });
        // TERRAIN status (carving mask inside).
        let fill = self.build_terrain(chunk, random_state, registries, &sampler);
        (fill, possible_biomes)
    }

    /// FEATURES status for one origin chunk, writing into
    /// the loaded chunk map (spill across borders, OG
    /// WorldGenRegion subset).
    pub fn decorate_chunk(
        &self,
        chunks: &mut HashMap<ChunkPos, LevelChunk>,
        center: ChunkPos,
        random_state: &RandomState,
        registries: Rc<BuiltInRegistries>,
        possible_biomes: &[i32],
    ) -> DecorationReport {
        self.apply_biome_decoration(chunks, center, random_state, registries, possible_biomes)
    }

    /// OG buildTerrain: carving mask + fill + heightmap prime.
    /// Biome resolver for material rules reads the chunk's
    /// zoomed section biomes (filled in generate_chunk; a
    /// terrain-only caller gets the factory default biome).
    pub fn build_terrain(
        &self,
        chunk: &mut LevelChunk,
        random_state: &RandomState,
        registries: Rc<BuiltInRegistries>,
        sampler: &ClimateSampler,
    ) -> FillReport {
        let height_accessor = chunk.access().height_accessor();
        let noise_settings = self
            .settings
            .noise_settings
            .clamp_to_height_accessor(height_accessor.get_min_y(), height_accessor.get_max_y());
        if noise_settings.height <= 0 {
            return FillReport::default();
        }
        let perf_t0 = std::time::Instant::now();
        let carving_mask = self.generate_carving_mask(chunk, random_state, sampler);
        let perf_carving = perf_t0.elapsed().as_secs_f64() * 1e3;
        let volume = Self::chunk_volume(chunk.get_pos(), &noise_settings);
        let mut noise_chunk = self.create_noise_chunk(random_state, volume);
        let perf_noise = perf_t0.elapsed().as_secs_f64() * 1e3 - perf_carving;
        // Snapshot section biomes for the material-rule resolver
        // (the builder borrows the chunk mutably during fill).
        let chunk_pos = chunk.get_pos();
        let min_y = chunk.access().get_min_y();
        let height = chunk.access().get_height();
        let mut biome_grid = vec![0i32; 16 * height as usize * 16];
        for x in 0..16 {
            for z in 0..16 {
                for y in 0..height {
                    biome_grid[(x * 16 + z) as usize * height as usize + y as usize] =
                        chunk.access().get_biome(
                            chunk_pos.get_min_block_x() + x,
                            min_y + y,
                            chunk_pos.get_min_block_z() + z,
                        );
                }
            }
        }
        let biomes = self.data.biomes.clone();
        let biome_resolver: Rc<dyn Fn(BlockPos) -> Identifier> = Rc::new(move |pos: BlockPos| {
            let x = (pos.get_x() - chunk_pos.get_min_block_x()).clamp(0, 15);
            let z = (pos.get_z() - chunk_pos.get_min_block_z()).clamp(0, 15);
            let y = (pos.get_y() - min_y).clamp(0, height - 1);
            let biome_id = biome_grid[(x * 16 + z) as usize * height as usize + y as usize];
            Identifier::with_default_namespace(&biomes[biome_id as usize].name)
        });
        let perf_grid = perf_t0.elapsed().as_secs_f64() * 1e3 - perf_carving - perf_noise;
        let possible_biomes: HashSet<Identifier> = self
            .biome_source
            .possible_biomes()
            .iter()
            .map(|id| Identifier::with_default_namespace(&self.data.biomes[*id as usize].name))
            .collect();
        let terrain_builder = ChunkTerrainBuilder::new(
            random_state,
            noise_chunk.caching_samplers().clone(),
            noise_chunk.volume_with_blocks(),
            &self.material_rule,
            biome_resolver,
            self.data.biomes.clone(),
            possible_biomes,
            self.settings.sea_level,
            registries,
        );
        let perf_compile =
            perf_t0.elapsed().as_secs_f64() * 1e3 - perf_carving - perf_noise - perf_grid;
        let report = terrain_builder.fill_chunk(chunk, &mut noise_chunk, carving_mask.as_ref());
        let perf_fill = perf_t0.elapsed().as_secs_f64() * 1e3
            - perf_carving
            - perf_noise
            - perf_grid
            - perf_compile;
        chunk.prime_heightmaps(&Types::VALUES);
        let perf_heightmap = perf_t0.elapsed().as_secs_f64() * 1e3
            - perf_carving
            - perf_noise
            - perf_grid
            - perf_compile
            - perf_fill;
        perf_add(|perf| {
            perf.carving_ms += perf_carving;
            perf.noise_chunk_ms += perf_noise;
            perf.biome_grid_ms += perf_grid;
            perf.rule_compile_ms += perf_compile;
            perf.fill_ms += perf_fill;
            perf.heightmap_ms += perf_heightmap;
        });
        report
    }

    /// NoiseBasedChunkGenerator.generateCarvingMask. Blender
    /// filter deferred (stated); source biome from noise biome
    /// at the source chunk's min-block quart, quartY 0.
    fn generate_carving_mask(
        &self,
        chunk: &LevelChunk,
        random_state: &RandomState,
        sampler: &ClimateSampler,
    ) -> Option<CarvingMask> {
        let mut random = WorldgenRandom::new(Box::new(LegacyRandomSource::new(0)));
        let pos = chunk.get_pos();
        let context = random_state.vertical_anchors();
        let height_accessor = chunk.access().height_accessor();
        let min_y = context.min_y.max(height_accessor.get_min_y()) + 1;
        let max_y = (context.min_y + context.height - 1).min(height_accessor.get_max_y()) - 7;
        let mut mask = CarvingMask::new(min_y, max_y);
        let point_resolver = self.biome_source.create_resolver(sampler_clone(sampler));
        for dx in -8..=8 {
            for dz in -8..=8 {
                let source_pos = ChunkPos::new(pos.x() + dx, pos.z() + dz);
                let quart_x = QuartPos::from_block(source_pos.get_min_block_x());
                let quart_z = QuartPos::from_block(source_pos.get_min_block_z());
                let cache_key = (random_state.seed(), quart_x, quart_z);
                let cached = self.carving_biome_cache.borrow().get(&cache_key).copied();
                let source_biome = match cached {
                    Some(biome) => biome,
                    None => {
                        let biome = point_resolver.get_noise_biome(quart_x, 0, quart_z);
                        let mut cache = self.carving_biome_cache.borrow_mut();
                        if cache.len() >= 8192 {
                            cache.clear();
                        }
                        cache.insert(cache_key, biome);
                        biome
                    }
                };
                let carvers = &self.data.biomes[source_biome as usize].generation.carvers;
                for (index, carver_id) in carvers.iter().enumerate() {
                    let Some(carver) = self.data.carvers.get(carver_id) else {
                        continue;
                    };
                    random.set_large_feature_seed(
                        random_state.seed() + index as i64,
                        source_pos.x(),
                        source_pos.z(),
                    );
                    if carver.is_start_chunk(&mut random) {
                        carver.carve(context, &mut random, pos, source_pos, &mut mask);
                    }
                }
            }
        }
        if mask.is_empty() {
            None
        } else {
            Some(mask)
        }
    }

    /// ChunkGenerator.applyBiomeDecoration (structures deferred).
    fn apply_biome_decoration(
        &self,
        chunks: &mut HashMap<ChunkPos, LevelChunk>,
        chunk_pos: ChunkPos,
        random_state: &RandomState,
        registries: Rc<BuiltInRegistries>,
        possible_biomes: &[i32],
    ) -> DecorationReport {
        let origin = BlockPos::new(
            chunk_pos.get_min_block_x(),
            chunks[&chunk_pos].access().get_min_y(),
            chunk_pos.get_min_block_z(),
        );
        let mut random = WorldgenRandom::new(Box::new(XoroshiroRandomSource::new(0)));
        let decoration_seed =
            random.set_decoration_seed(random_state.seed(), origin.get_x(), origin.get_z());
        let mut report = DecorationReport::default();
        let mut context = PlacementContext {
            chunks,
            center: chunk_pos,
            registries,
            biomes: self.data.biomes.clone(),
            sea_level: self.settings.sea_level,
            top_feature: None,
            placed_features: self.data.placed_features.clone(),
            report: &mut report,
        };
        for (step_index, step_data) in self.features_per_step.iter().enumerate() {
            let mut possible_indices: Vec<usize> = Vec::new();
            for biome_id in possible_biomes {
                let biome = &self.data.biomes[*biome_id as usize];
                if let Some(features) = biome.generation.features.get(step_index) {
                    for feature in features {
                        if let Some(index) = step_data.index_mapping.get(feature) {
                            if !possible_indices.contains(index) {
                                possible_indices.push(*index);
                            }
                        }
                    }
                }
            }
            possible_indices.sort_unstable();
            for index in possible_indices {
                let feature_id = &step_data.features[index];
                let Some(placed) = self.data.placed_features.get(feature_id) else {
                    DecorationReport::count(
                        &mut context.report.omitted,
                        &format!("missing_placed_feature:{feature_id}"),
                    );
                    continue;
                };
                random.set_feature_seed(decoration_seed, index as i32, step_index as i32);
                feature_placer::place_with_biome_check(
                    &mut context,
                    feature_id,
                    placed,
                    &mut random,
                    origin,
                );
            }
        }
        report
    }

    pub fn get_gen_depth(&self) -> i32 {
        self.settings.noise_settings.height
    }

    pub fn get_sea_level(&self) -> i32 {
        self.settings.sea_level
    }

    pub fn get_min_y(&self) -> i32 {
        self.settings.noise_settings.min_y
    }

    /// Initial spawn composition from MinecraftServer.setInitialSpawn
    /// (server class deferred): origin chunk from getOrigin
    /// (climate spawn-target fitness over the noise router),
    /// spiral search over 11x11 chunks, first
    /// PlayerSpawnFinder-valid position wins; fallback is the
    /// origin chunk offset (8, 64, 8). OG has no biome filter in
    /// this path; none is invented here.
    pub fn find_spawn<F>(
        &self,
        random_state: &RandomState,
        resolve: &dyn Fn(&Identifier) -> Rc<dyn DensityFunction>,
        mut generate: F,
    ) -> BlockPos
    where
        F: FnMut(ChunkPos) -> (LevelChunk, FillReport),
    {
        let origin = self.get_origin(random_state, resolve);
        let mut x_chunk_offset = 0;
        let mut z_chunk_offset = 0;
        let mut dx_chunk = 0;
        let mut dz_chunk = -1;
        for _ in 0..121 {
            if (-5..=5).contains(&x_chunk_offset) && (-5..=5).contains(&z_chunk_offset) {
                let chunk_pos =
                    ChunkPos::new(origin.x() + x_chunk_offset, origin.z() + z_chunk_offset);
                let (mut chunk, report) = generate(chunk_pos);
                if let Some(pos) =
                    player_spawn_finder::get_spawn_pos_in_chunk(&mut chunk, &report.fluid_top)
                {
                    return pos;
                }
            }
            if x_chunk_offset == z_chunk_offset
                || (x_chunk_offset < 0 && x_chunk_offset == -z_chunk_offset)
                || (x_chunk_offset > 0 && x_chunk_offset == 1 - z_chunk_offset)
            {
                let old_dx = dx_chunk;
                dx_chunk = -dz_chunk;
                dz_chunk = old_dx;
            }
            x_chunk_offset += dx_chunk;
            z_chunk_offset += dz_chunk;
        }
        BlockPos::new(
            origin.get_min_block_x() + 8,
            64,
            origin.get_min_block_z() + 8,
        )
    }
}

fn sampler_clone(sampler: &ClimateSampler) -> ClimateSampler {
    ClimateSampler {
        temperature: sampler.temperature.clone(),
        humidity: sampler.humidity.clone(),
        continentalness: sampler.continentalness.clone(),
        erosion: sampler.erosion.clone(),
        depth: sampler.depth.clone(),
        weirdness: sampler.weirdness.clone(),
    }
}

fn create_fluid_picker(settings: &NoiseGeneratorSettings) -> Rc<dyn FluidPicker> {
    Rc::new(GlobalFluidPicker {
        lava_status: FluidStatus::new(-54, Identifier::with_default_namespace("lava")),
        sea_status: FluidStatus::new(settings.sea_level, settings.default_fluid.clone()),
        sea_level: settings.sea_level,
    })
}

/// ChunkGenerator.getSpawnHeight default (class subset; see
/// chunk/chunk_generator.rs).
pub const SPAWN_HEIGHT: i32 = 64;

pub fn empty_fluid_status() -> FluidStatus {
    FluidStatus::new(
        DimensionType::MIN_Y * 2,
        Identifier::with_default_namespace("air"),
    )
}

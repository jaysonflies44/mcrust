//! Port of `net/minecraft/world/level/levelgen/ChunkTerrainBuilder`
//! — C3b/G8, TESTED_PARTIAL. Decompiled individually (Vineflower
//! 1.12.0) 2026-12-30 + 2026-12-31 (G8 carving/extensions).
//!
//! Fill loop transcribed from OG including the carving-mask
//! branch (aquifer query at density 0, carved-top re-evaluation),
//! eroded-badlands extension before column fill and frozen-ocean
//! extension after (H: packed_ice/snow_block placed for real).
//! Direct section writes bypass heightmap updates exactly as OG;
//! the generator primes heightmaps after.
//!
//! Placement mapping (BASE_GAME_SCOPE starter set, recorded in
//! DECISIONS/KNOWN_DIFFERENCES, never silent): starter identifiers
//! place their default state; OG air places nothing; water fluid
//! entries / rule outputs / aquifer water place real water source
//! blocks (G9; oceans/rivers/aquifers, sea level 63); lava fluid
//! entries / aquifer lava (global lava level -54, i.e. below
//! y=-54) place real lava source blocks (G10); other non-starter
//! solid rule outputs substitute stone
//! (the overworld sequence fallback) and are counted by original
//! identifier in the FillReport.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::rc::Rc;

use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::core::registries::built_in_registries::BuiltInRegistries;
use crate::net::minecraft::core::section_pos::SectionPos;
use crate::net::minecraft::resources::identifier::Identifier;
use crate::net::minecraft::world::level::biome::biome::Biome;
use crate::net::minecraft::world::level::biome::biomes;
use crate::net::minecraft::world::level::block::blocks::BLOCK_REGISTRATION_ORDER;
use crate::net::minecraft::world::level::block::state::block_state::BlockState;
use crate::net::minecraft::world::level::chunk::level_chunk::LevelChunk;
use crate::net::minecraft::world::level::level_height_accessor::LevelHeightAccessor;
use crate::net::minecraft::world::level::levelgen::aquifer::Aquifer;
use crate::net::minecraft::world::level::levelgen::carver::world_carver::CarvingMask;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_volume::DensityVolume;
use crate::net::minecraft::world::level::levelgen::material::material_rule_context::MaterialRuleContext;
use crate::net::minecraft::world::level::levelgen::material::rule::material_rule::MaterialRule;
use crate::net::minecraft::world::level::levelgen::material::rule::rule_evaluator::RuleEvaluator;
use crate::net::minecraft::world::level::levelgen::noise_chunk::NoiseChunk;
use crate::net::minecraft::world::level::levelgen::noise_column::{ColumnBlock, NoiseColumn};
use crate::net::minecraft::world::level::levelgen::random_state::RandomState;
use crate::net::minecraft::world::level::levelgen::random_state___2::SamplerSetImpl;
use crate::net::minecraft::world::level::levelgen::surface_extensions::SurfaceExtensions;

#[derive(Debug, Default, Clone)]
pub struct FillReport {
    /// Material-rule outputs by OG block identifier (solid entries).
    pub og_histogram: BTreeMap<String, usize>,
    /// Blocks actually placed by identifier (starter set only).
    pub placed_histogram: BTreeMap<String, usize>,
    /// Fluid entries/outputs omitted (air placed), by identifier.
    /// G10: empty (water and lava both place for real).
    pub fluid_omitted: BTreeMap<String, usize>,
    /// Water source blocks placed from fluid entries/outputs (G9).
    pub water_placed: usize,
    /// Lava source blocks placed from fluid entries/outputs (G10).
    pub lava_placed: usize,
    /// Non-starter solid outputs substituted with stone, by OG id.
    pub substituted: BTreeMap<String, usize>,
    /// Rule returned null (air left) count.
    pub rule_null: usize,
    /// Highest fluid block Y per column (x + z*16), if any.
    pub fluid_top: Vec<Option<i32>>,
    /// Highest solid (rule-applied) block Y per column, if any.
    pub solid_top: Vec<Option<i32>>,
    /// Fluid updates OG would schedule (post-processing deferred).
    pub fluid_updates_scheduled: usize,
    /// Carved solid blocks left air (aquifer air), G8.
    pub carved_air: usize,
    /// Carved blocks where aquifer returned fluid (omitted), G8.
    /// G10: empty (aquifer water and lava place for real).
    pub carved_fluid_omitted: BTreeMap<String, usize>,
    /// Carved blocks where aquifer water was placed (G9).
    pub carved_water_placed: usize,
    /// Carved blocks where aquifer lava was placed (G10).
    pub carved_lava_placed: usize,
    /// Surface-extension placements omitted (palette), by OG id.
    /// H: empty — packed_ice/snow_block place for real.
    pub surface_extension_omitted: BTreeMap<String, usize>,
    /// H: frozen-ocean extension blocks placed, by OG id.
    pub surface_extension_placed: BTreeMap<String, usize>,
    /// Carving mask carved-cell count for the chunk.
    pub carved_cells: usize,
}

impl FillReport {
    fn new() -> FillReport {
        FillReport {
            fluid_top: vec![None; 256],
            solid_top: vec![None; 256],
            ..FillReport::default()
        }
    }

    fn count(map: &mut BTreeMap<String, usize>, id: &Identifier) {
        // Perf (stream D): this runs 2-3x per placed block
        // (~150k/chunk); format the key into a stack buffer
        // and only allocate on first insert of a distinct id.
        // Same keys/counts as `entry(id.to_string())`.
        let (ns, path) = (id.get_namespace(), id.get_path());
        let mut buf = [0u8; 96];
        let len = ns.len() + 1 + path.len();
        if len <= buf.len() {
            buf[..ns.len()].copy_from_slice(ns.as_bytes());
            buf[ns.len()] = b':';
            buf[ns.len() + 1..len].copy_from_slice(path.as_bytes());
            if let Ok(key) = std::str::from_utf8(&buf[..len]) {
                if let Some(count) = map.get_mut(key) {
                    *count += 1;
                    return;
                }
            }
        }
        *map.entry(id.to_string()).or_insert(0) += 1;
    }
}

pub struct ChunkTerrainBuilder {
    rule_context: Rc<RefCell<MaterialRuleContext>>,
    rule_evaluator: Rc<dyn RuleEvaluator>,
    registries: Rc<BuiltInRegistries>,
    surface_extensions: SurfaceExtensions,
    biomes: Rc<Vec<Biome>>,
    /// Perf (stream D): material-rule result Identifier
    /// (stable inside its Rc<MaterialBlockState>) -> resolved
    /// placed state + substituted flag. Avoids a registry
    /// HashMap lookup with freshly allocated Identifier plus
    /// `default_block_state()` flag resolution per block.
    resolved_states: RefCell<HashMap<usize, (Identifier, BlockState, bool)>>,
    /// Cached water/lava default states (fluid placement).
    fluid_states: RefCell<[Option<BlockState>; 2]>,
    stone_id: Identifier,
}

impl ChunkTerrainBuilder {
    #[allow(clippy::too_many_arguments)] // OG constructor + palette data
    pub fn new(
        random_state: &RandomState,
        density_samplers: SamplerSetImpl,
        expected_volume: DensityVolume,
        material_rule: &Rc<dyn MaterialRule>,
        biome_resolver: Rc<dyn Fn(BlockPos) -> Identifier>,
        biomes: Rc<Vec<Biome>>,
        possible_biomes: HashSet<Identifier>,
        sea_level: i32,
        registries: Rc<BuiltInRegistries>,
    ) -> ChunkTerrainBuilder {
        let rule_context = Rc::new(RefCell::new(MaterialRuleContext::new(
            random_state.material_system().clone(),
            random_state.shared().clone(),
            expected_volume,
            density_samplers,
            biome_resolver,
            biomes.clone(),
            Some(possible_biomes),
        )));
        let rule_evaluator = material_rule.compile(&rule_context);
        ChunkTerrainBuilder {
            rule_context,
            rule_evaluator,
            registries,
            surface_extensions: SurfaceExtensions::new(random_state, sea_level),
            biomes,
            resolved_states: RefCell::new(HashMap::new()),
            fluid_states: RefCell::new([None, None]),
            stone_id: Identifier::with_default_namespace("stone"),
        }
    }

    pub fn fill_chunk(
        &self,
        chunk: &mut LevelChunk,
        noise_chunk: &mut NoiseChunk,
        carving_mask: Option<&CarvingMask>,
    ) -> FillReport {
        let volume = noise_chunk.volume();
        let mut report = FillReport::new();
        report.carved_cells = carving_mask.map(|mask| mask.carved_count()).unwrap_or(0);
        for x in 0..volume.size_x {
            let block_x = volume.block_x(x);
            for z in 0..volume.size_z {
                let block_z = volume.block_z(z);
                let (column, aquifer) = noise_chunk.prepare_column_and_aquifer(x, z);
                let initial_height = column.top_block_y() + 1;
                let surface_biome_id = chunk.access().get_biome(block_x, initial_height, block_z);
                if biomes::name_of(surface_biome_id) == Some("eroded_badlands") {
                    self.surface_extensions
                        .extend_eroded_badlands(column, block_x, block_z);
                }
                self.fill_column(
                    chunk,
                    column,
                    block_x,
                    block_z,
                    x,
                    z,
                    carving_mask,
                    aquifer,
                    &mut report,
                );
                if matches!(
                    biomes::name_of(surface_biome_id),
                    Some("frozen_ocean") | Some("deep_frozen_ocean")
                ) {
                    let min_surface_level = self.rule_context.borrow_mut().get_min_surface_level();
                    let surface_biome = &self.biomes[surface_biome_id as usize];
                    let placements = self.surface_extensions.extend_frozen_ocean(
                        min_surface_level,
                        surface_biome,
                        &|y| {
                            let state = chunk.get_block_state_xyz(block_x, y, block_z);
                            BLOCK_REGISTRATION_ORDER
                                .get(state.get_block_id() as usize)
                                .copied()
                                .unwrap_or("air")
                                .to_string()
                        },
                        &|y| {
                            carving_mask
                                .map(|mask| mask.is_carved(x, y, z))
                                .unwrap_or(false)
                        },
                        block_x,
                        block_z,
                        initial_height,
                    );
                    for (y, name) in placements {
                        // H: packed_ice/snow_block are defined
                        // blocks now; write them for real.
                        let block = self
                            .registries
                            .block_by_name(name)
                            .expect("H surface blocks are defined");
                        set_block(
                            chunk,
                            SectionPos::section_relative(block_x),
                            y,
                            SectionPos::section_relative(block_z),
                            block.default_block_state(),
                        );
                        *report
                            .surface_extension_placed
                            .entry(format!("minecraft:{name}"))
                            .or_insert(0) += 1;
                    }
                }
            }
        }
        report
    }

    #[allow(clippy::too_many_arguments)] // OG fillColumn shape
    fn fill_column(
        &self,
        chunk: &mut LevelChunk,
        column: &NoiseColumn,
        block_x: i32,
        block_z: i32,
        column_x: i32,
        column_z: i32,
        carving_mask: Option<&CarvingMask>,
        aquifer: &mut dyn Aquifer,
        report: &mut FillReport,
    ) {
        let local_x = SectionPos::section_relative(block_x);
        let local_z = SectionPos::section_relative(block_z);
        let height_accessor = chunk.access().height_accessor();
        let min_generation_y = height_accessor.get_min_y();
        let max_generation_y = height_accessor.get_max_y();
        self.rule_context.borrow_mut().update_xz(
            block_x,
            block_z,
            column.surface_gradient_x(),
            column.surface_gradient_z(),
        );
        let mut solid_above_depth = 0;
        let mut fluid_height = i32::MIN;
        let mut next_ceiling_y = i32::MAX;
        let mut carved_top_block = false;
        let column_index = (column_x + column_z * 16) as usize;
        for y in (0..=column.top_index_y()).rev() {
            let block_y = column.block_y(y);
            let in_replaceable_range = block_y >= min_generation_y && block_y <= max_generation_y;
            let carved = carving_mask
                .map(|mask| mask.is_carved(column_x, block_y, column_z))
                .unwrap_or(false);
            let noise_block = column.get_block_for_index(y);
            if noise_block.is_air() {
                solid_above_depth = 0;
                fluid_height = i32::MIN;
                carved_top_block &= carved;
            } else if !noise_block.is_solid() {
                if fluid_height == i32::MIN {
                    fluid_height = block_y + 1;
                }
                if in_replaceable_range {
                    if let ColumnBlock::Fluid(id) = noise_block {
                        // G9 water / G10 lava: real source
                        // placement (global picker: sea level
                        // 63 water, lava below y=-54).
                        set_block(
                            chunk,
                            local_x,
                            block_y,
                            local_z,
                            self.fluid_state(id.get_path()),
                        );
                        if id.get_path() == "lava" {
                            report.lava_placed += 1;
                        } else {
                            report.water_placed += 1;
                        }
                        FillReport::count(&mut report.placed_histogram, id);
                        if report.fluid_top[column_index].is_none() {
                            report.fluid_top[column_index] = Some(block_y);
                        }
                        if column.schedule_fluid_update_for_index(y) {
                            report.fluid_updates_scheduled += 1;
                        }
                    }
                }
                carved_top_block &= carved;
            } else {
                if y <= next_ceiling_y {
                    next_ceiling_y = column.get_ceiling_below_index(y);
                }
                solid_above_depth += 1;
                if in_replaceable_range {
                    let solid_below_depth = y - next_ceiling_y + 1;
                    self.rule_context.borrow_mut().update_y(
                        solid_above_depth,
                        solid_below_depth,
                        fluid_height,
                        block_y,
                    );
                    let mut block = self.rule_evaluator.try_apply(block_x, block_y, block_z);
                    if carved
                        && block
                            .as_ref()
                            .map(|state| state.block.get_path() != "bedrock")
                            .unwrap_or(true)
                    {
                        // OG: uncarvable tag (starter: bedrock).
                        let aquifer_block =
                            aquifer.compute_substance(block_x, block_y, block_z, 0.0);
                        if aquifer_block.is_air() {
                            carved_top_block |= solid_above_depth == 1;
                            report.carved_air += 1;
                            continue;
                        }
                        if !aquifer_block.is_solid() {
                            carved_top_block |= solid_above_depth == 1;
                            if let ColumnBlock::Fluid(id) = &aquifer_block {
                                // G9/G10: aquifer water and
                                // lava place for real.
                                set_block(
                                    chunk,
                                    local_x,
                                    block_y,
                                    local_z,
                                    self.fluid_state(id.get_path()),
                                );
                                if id.get_path() == "lava" {
                                    report.carved_lava_placed += 1;
                                } else {
                                    report.carved_water_placed += 1;
                                }
                                FillReport::count(&mut report.placed_histogram, id);
                                if aquifer.should_schedule_fluid_update() {
                                    report.fluid_updates_scheduled += 1;
                                }
                            }
                            continue;
                        }
                    }
                    if carved_top_block {
                        if let Some(state) = &block {
                            if state.block.get_path() == "dirt" {
                                self.rule_context.borrow_mut().update_y(
                                    1,
                                    solid_below_depth,
                                    fluid_height,
                                    block_y,
                                );
                                block = self.rule_evaluator.try_apply(block_x, block_y, block_z);
                            }
                        }
                        carved_top_block = false;
                    }
                    match block {
                        Some(state) => {
                            FillReport::count(&mut report.og_histogram, &state.block);
                            if report.solid_top[column_index].is_none() {
                                report.solid_top[column_index] = Some(block_y);
                            }
                            self.place(chunk, local_x, block_y, local_z, &state.block, report);
                        }
                        None => {
                            report.rule_null += 1;
                        }
                    }
                }
            }
        }
    }

    fn fluid_state(&self, path: &str) -> BlockState {
        let index = if path == "lava" { 1 } else { 0 };
        if let Some(state) = &self.fluid_states.borrow()[index] {
            return state.clone();
        }
        let state = self
            .registries
            .block_by_name(path)
            .expect("water/lava are starter blocks (G9/G10)")
            .default_block_state();
        self.fluid_states.borrow_mut()[index] = Some(state.clone());
        state
    }

    fn place(
        &self,
        chunk: &mut LevelChunk,
        local_x: i32,
        block_y: i32,
        local_z: i32,
        block_id: &Identifier,
        report: &mut FillReport,
    ) {
        let path = block_id.get_path();
        if path == "air" {
            return;
        }
        if path == "water" {
            report.water_placed += 1;
        }
        if path == "lava" {
            report.lava_placed += 1;
        }
        // Perf (stream D): resolve once per distinct rule
        // result Identifier (pointer-stable in its Rc).
        let key = block_id as *const Identifier as usize;
        // Verify identity by value too: a future evaluator
        // returning a temporary Identifier could reuse an
        // address, and must never alias another block.
        let cached = self
            .resolved_states
            .borrow()
            .get(&key)
            .filter(|(id, _, _)| id == block_id)
            .map(|(_, state, substituted)| (state.clone(), *substituted));
        let (state, substituted) = match cached {
            Some(hit) => hit,
            None => {
                let resolved = match self.registries.block_by_name(path) {
                    Some(block) => (block.default_block_state(), false),
                    None => (
                        self.registries
                            .block_by_name("stone")
                            .expect("stone is a starter block")
                            .default_block_state(),
                        true,
                    ),
                };
                self.resolved_states
                    .borrow_mut()
                    .insert(key, (block_id.clone(), resolved.0.clone(), resolved.1));
                resolved
            }
        };
        if substituted {
            FillReport::count(&mut report.substituted, block_id);
            FillReport::count(&mut report.placed_histogram, &self.stone_id);
        } else {
            FillReport::count(&mut report.placed_histogram, block_id);
        }
        set_block(chunk, local_x, block_y, local_z, state);
    }
}

fn set_block(chunk: &mut LevelChunk, x: i32, block_y: i32, z: i32, state: BlockState) {
    let section_index = chunk.access().get_section_index(block_y);
    chunk
        .access_mut()
        .get_section_mut(section_index)
        .set_block_state(x, SectionPos::section_relative(block_y), z, state, false);
}

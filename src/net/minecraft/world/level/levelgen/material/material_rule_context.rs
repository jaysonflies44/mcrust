//! Port of
//! `net/minecraft/world/level/levelgen/material/MaterialRuleContext`
//! — C3b, TESTED_PARTIAL. Decompiled individually (Vineflower
//! 1.12.0) + bytecode-checked 2026-12-30.
//!
//! G8: the BiomeResolver reads the chunk's zoomed section biome
//! at the current block position (OG ChunkAccess.getBiome via
//! the terrain builder's resolver); possibleBiomes is the biome
//! source's possible set, so BiomeCondition's OG
//! never/always-match optimisation applies honestly. RandomState
//! access goes through its Shared state plus the owned sampler
//! set.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::world::level::biome::biome::Biome;
use crate::net::minecraft::resources::identifier::Identifier;
use crate::net::minecraft::util::mth;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_buffer::DensityBuffer;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function::DensityFunction;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler_set::DensitySamplerSet;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_volume::DensityVolume;
use crate::net::minecraft::world::level::levelgen::material::material_rule_context___1::NoiseSampler2d;
use crate::net::minecraft::world::level::levelgen::material::material_rule_context___2::NoiseSampler3d;
use crate::net::minecraft::world::level::levelgen::material::material_rule_context__prefillable_density_getter::PrefillableDensityGetter;
use crate::net::minecraft::world::level::levelgen::material::material_rules__density_getter::DensityGetter;
use crate::net::minecraft::world::level::levelgen::material::material_system::MaterialSystem;
use crate::net::minecraft::world::level::levelgen::material::rule::block_rule::MaterialBlockState;
use crate::net::minecraft::world::level::levelgen::positional_random_factory::PositionalRandomFactory;
use crate::net::minecraft::world::level::levelgen::random_state::Shared;
use crate::net::minecraft::world::level::levelgen::random_state___2::SamplerSetImpl;
use crate::net::minecraft::world::level::levelgen::vertical_anchor::VerticalAnchor;

const HOW_FAR_BELOW_PRELIMINARY_SURFACE_LEVEL_TO_BUILD_SURFACE: i32 = 8;

pub struct MaterialRuleContext {
    system: Rc<MaterialSystem>,
    shared: Rc<Shared>,
    expected_volume: DensityVolume,
    density_samplers: SamplerSetImpl,
    density_getter_cache: HashMap<usize, Rc<PrefillableDensityGetter>>,
    biome_resolver: Rc<dyn Fn(BlockPos) -> Identifier>,
    biome_cache: RefCell<Option<(BlockPos, Identifier)>>,
    biomes: Rc<Vec<Biome>>,
    possible_biomes: Option<HashSet<Identifier>>,
    expected_volume_2d: DensityVolume,
    preliminary_surface_buffer: Option<DensityBuffer>,
    noise_samplers_2d: HashMap<Identifier, Rc<NoiseSampler2d>>,
    noise_samplers_3d: HashMap<Identifier, Rc<NoiseSampler3d>>,
    last_update_xz: i64,
    block_x: i32,
    block_z: i32,
    surface_gradient_x: i32,
    surface_gradient_z: i32,
    surface_depth: i32,
    last_surface_depth_2_update: i64,
    surface_secondary: f64,
    last_min_surface_level_update: i64,
    min_surface_level: i32,
    last_update_y: i64,
    block_y: i32,
    water_height: i32,
    stone_depth_below: i32,
    stone_depth_above: i32,
}

impl MaterialRuleContext {
    pub fn new(
        system: Rc<MaterialSystem>,
        shared: Rc<Shared>,
        expected_volume: DensityVolume,
        density_samplers: SamplerSetImpl,
        biome_resolver: Rc<dyn Fn(BlockPos) -> Identifier>,
        biomes: Rc<Vec<Biome>>,
        possible_biomes: Option<HashSet<Identifier>>,
    ) -> MaterialRuleContext {
        let expected_volume_2d = DensityVolume::new_with_steps(
            expected_volume.size_x,
            1,
            expected_volume.size_z,
            expected_volume.min_block_x,
            0,
            expected_volume.min_block_z,
            expected_volume.step_block_x,
            1,
            expected_volume.step_block_z,
        );
        let last_update_xz = -9223372036854775807i64;
        MaterialRuleContext {
            system,
            shared,
            expected_volume,
            density_samplers,
            density_getter_cache: HashMap::new(),
            biome_resolver,
            biome_cache: RefCell::new(None),
            biomes,
            possible_biomes,
            expected_volume_2d,
            preliminary_surface_buffer: None,
            noise_samplers_2d: HashMap::new(),
            noise_samplers_3d: HashMap::new(),
            last_update_xz,
            block_x: 0,
            block_z: 0,
            surface_gradient_x: 0,
            surface_gradient_z: 0,
            surface_depth: 0,
            last_surface_depth_2_update: last_update_xz - 1,
            surface_secondary: 0.0,
            last_min_surface_level_update: last_update_xz - 1,
            min_surface_level: 0,
            last_update_y: last_update_xz,
            block_y: 0,
            water_height: 0,
            stone_depth_below: 0,
            stone_depth_above: 0,
        }
    }

    pub fn update_xz(
        &mut self,
        block_x: i32,
        block_z: i32,
        surface_gradient_x: i32,
        surface_gradient_z: i32,
    ) {
        self.last_update_xz += 1;
        self.last_update_y += 1;
        self.block_x = block_x;
        self.block_z = block_z;
        self.surface_gradient_x = surface_gradient_x;
        self.surface_gradient_z = surface_gradient_z;
        self.surface_depth = self.system.get_surface_depth(block_x, block_z);
    }

    pub fn update_y(
        &mut self,
        stone_depth_above: i32,
        stone_depth_below: i32,
        water_height: i32,
        block_y: i32,
    ) {
        self.last_update_y += 1;
        self.block_y = block_y;
        self.water_height = water_height;
        self.stone_depth_below = stone_depth_below;
        self.stone_depth_above = stone_depth_above;
    }

    pub fn get_surface_secondary(&mut self) -> f64 {
        if self.last_surface_depth_2_update != self.last_update_xz {
            self.last_surface_depth_2_update = self.last_update_xz;
            self.surface_secondary = self
                .system
                .get_surface_secondary(self.block_x, self.block_z);
        }
        self.surface_secondary
    }

    pub fn get_biome(&self) -> Identifier {
        // Perf (stream D): memoise per block position — biome
        // conditions test repeatedly at one position, and the
        // resolver allocates an Identifier per call. Same value.
        let pos = self.block_pos();
        if let Some((cached_pos, id)) = self.biome_cache.borrow().as_ref() {
            if *cached_pos == pos {
                return id.clone();
            }
        }
        let id = (self.biome_resolver)(pos);
        *self.biome_cache.borrow_mut() = Some((pos, id.clone()));
        id
    }

    /// Biome data at the current block position (temperature
    /// condition). Perf: borrowed, no Biome clone / string
    /// formatting / `identifier()` allocation per test;
    /// `Biome::identifier()` is always `minecraft:<name>`, so
    /// the match below is the same predicate.
    pub fn get_biome_data(&self) -> Option<&Biome> {
        let id = self.get_biome();
        if id.get_namespace() != "minecraft" {
            return None;
        }
        self.biomes.iter().find(|biome| biome.name == id.get_path())
    }

    pub fn get_sea_level(&self) -> i32 {
        self.system.sea_level
    }

    pub fn get_min_surface_level(&mut self) -> i32 {
        if self.last_min_surface_level_update != self.last_update_xz {
            self.last_min_surface_level_update = self.last_update_xz;
            let index = self
                .expected_volume_2d
                .index_of_block(self.block_x, 0, self.block_z);
            let preliminary_surface_level = if index != -1 {
                if self.preliminary_surface_buffer.is_none() {
                    let mut buffer = DensityBuffer::create_unpooled(self.expected_volume_2d.size());
                    self.density_samplers
                        .get(&self.system.preliminary_surface_level)
                        .sample_volume(&mut buffer, &self.expected_volume_2d);
                    self.preliminary_surface_buffer = Some(buffer);
                }
                self.preliminary_surface_buffer
                    .as_ref()
                    .expect("buffer just created")
                    .get(index as usize)
            } else {
                self.density_samplers.sample_value(
                    &self.system.preliminary_surface_level,
                    self.block_x,
                    0,
                    self.block_z,
                )
            };
            self.min_surface_level = mth::floor_f32(preliminary_surface_level) + self.surface_depth
                - HOW_FAR_BELOW_PRELIMINARY_SURFACE_LEVEL_TO_BUILD_SURFACE;
        }
        self.min_surface_level
    }

    pub fn get_noise_sampler_2d(&mut self, noise_id: &Identifier) -> Rc<NoiseSampler2d> {
        if let Some(sampler) = self.noise_samplers_2d.get(noise_id) {
            return sampler.clone();
        }
        let noise = self.shared.get_or_create_noise(noise_id);
        let sampler = Rc::new(NoiseSampler2d::new(noise, self));
        self.noise_samplers_2d
            .insert(noise_id.clone(), sampler.clone());
        sampler
    }

    pub fn get_noise_sampler_3d(&mut self, noise_id: &Identifier) -> Rc<NoiseSampler3d> {
        if let Some(sampler) = self.noise_samplers_3d.get(noise_id) {
            return sampler.clone();
        }
        let noise = self.shared.get_or_create_noise(noise_id);
        let sampler = Rc::new(NoiseSampler3d::new(noise, self));
        self.noise_samplers_3d
            .insert(noise_id.clone(), sampler.clone());
        sampler
    }

    pub fn get_or_create_random_factory(
        &self,
        name: &Identifier,
    ) -> Rc<dyn PositionalRandomFactory> {
        self.shared.get_or_create_random_factory(name)
    }

    pub fn get_densities_in_chunk(
        &mut self,
        function: &Rc<dyn DensityFunction>,
        prefill: bool,
    ) -> Rc<dyn DensityGetter> {
        let key = Rc::as_ptr(function) as *const () as usize;
        let densities = if let Some(existing) = self.density_getter_cache.get(&key) {
            existing.clone()
        } else {
            let is_2d = (function.domain_axes() & 2) == 0;
            let sampler = self.density_samplers.get(function);
            let volume = if is_2d {
                self.expected_volume_2d
            } else {
                self.expected_volume
            };
            let created = Rc::new(PrefillableDensityGetter::new(sampler, is_2d, volume, self));
            self.density_getter_cache.insert(key, created.clone());
            created
        };
        if prefill {
            densities.prefill_if_needed();
        }
        densities
    }

    pub fn possible_biomes(&self) -> &Option<HashSet<Identifier>> {
        &self.possible_biomes
    }

    pub fn stone_depth_above(&self) -> i32 {
        self.stone_depth_above
    }

    pub fn stone_depth_below(&self) -> i32 {
        self.stone_depth_below
    }

    pub fn surface_depth(&self) -> i32 {
        self.surface_depth
    }

    pub fn water_height(&self) -> i32 {
        self.water_height
    }

    pub fn block_x(&self) -> i32 {
        self.block_x
    }

    pub fn block_y(&self) -> i32 {
        self.block_y
    }

    pub fn block_z(&self) -> i32 {
        self.block_z
    }

    pub fn block_pos(&self) -> BlockPos {
        BlockPos::new(self.block_x, self.block_y, self.block_z)
    }

    pub fn surface_gradient_x(&self) -> i32 {
        self.surface_gradient_x
    }

    pub fn surface_gradient_z(&self) -> i32 {
        self.surface_gradient_z
    }

    pub fn last_update_xz(&self) -> i64 {
        self.last_update_xz
    }

    pub fn last_update_y(&self) -> i64 {
        self.last_update_y
    }

    pub fn resolve_anchor_y(&self, anchor: &VerticalAnchor) -> i32 {
        anchor.resolve_y(self.shared.vertical_anchors)
    }

    pub fn get_band(&self, x: i32, y: i32, z: i32) -> Rc<MaterialBlockState> {
        self.system.get_band(x, y, z)
    }
}

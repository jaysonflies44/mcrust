//! Port of `net/minecraft/world/level/biome/MultiNoiseBiomeSource`
//! — G8, TESTED_PARTIAL. Decompiled individually 2026-12-31.
//!
//! Ported: parameter-list biome selection (R-tree findValue),
//! collectPossibleBiomes (parameter-list order, duplicates
//! removed by BiomeSource's immutable-set semantics — first
//! occurrence wins), createResolver (point sampling),
//! createResolverForChunk (six density volumes at quart step 4,
//! indexed lookup). Deferred: codecs, debug info.

use std::rc::Rc;

use super::biome_manager::NoiseBiomeResolver;
use super::climate::{Climate, ParameterList, Sampler, TargetPoint};
use super::multi_noise_biome_source_parameter_list::MultiNoiseBiomeSourceParameterList;
use crate::net::minecraft::core::quart_pos::QuartPos;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_buffer::DensityBuffer;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_volume::DensityVolume;

pub struct MultiNoiseBiomeSource {
    parameters: ParameterList,
    possible_biomes: Vec<i32>,
}

impl MultiNoiseBiomeSource {
    pub fn create_from_list(parameters: ParameterList) -> MultiNoiseBiomeSource {
        let mut possible_biomes: Vec<i32> = Vec::new();
        for (_, biome) in parameters.values() {
            if !possible_biomes.contains(biome) {
                possible_biomes.push(*biome);
            }
        }
        MultiNoiseBiomeSource {
            parameters,
            possible_biomes,
        }
    }

    pub fn create_from_preset(preset: MultiNoiseBiomeSourceParameterList) -> MultiNoiseBiomeSource {
        MultiNoiseBiomeSource::create_from_list(preset.into_parameters())
    }

    pub fn overworld() -> MultiNoiseBiomeSource {
        MultiNoiseBiomeSource::create_from_preset(MultiNoiseBiomeSourceParameterList::overworld())
    }

    pub fn parameters(&self) -> &ParameterList {
        &self.parameters
    }

    /// BiomeSource.possibleBiomes: distinct, first-seen order.
    pub fn possible_biomes(&self) -> &[i32] {
        &self.possible_biomes
    }

    pub fn get_noise_biome(&self, target: &TargetPoint) -> i32 {
        self.parameters.find_value(target)
    }

    pub fn create_resolver(self: &Rc<Self>, sampler: Sampler) -> impl NoiseBiomeResolver {
        let source = self.clone();
        move |quart_x: i32, quart_y: i32, quart_z: i32| {
            source.get_noise_biome(&sampler.sample(quart_x, quart_y, quart_z))
        }
    }

    /// OG createResolverForChunk: sample the six climate
    /// density functions over the quart volume (step 4 blocks),
    /// then answer by index.
    #[allow(clippy::too_many_arguments)] // OG signature
    pub fn create_resolver_for_chunk(
        self: &Rc<Self>,
        sampler: &Sampler,
        min_quart_x: i32,
        min_quart_y: i32,
        min_quart_z: i32,
        quart_size_x: i32,
        quart_size_y: i32,
        quart_size_z: i32,
    ) -> impl NoiseBiomeResolver {
        let volume = DensityVolume::new_with_steps(
            quart_size_x,
            quart_size_y,
            quart_size_z,
            QuartPos::to_block(min_quart_x),
            QuartPos::to_block(min_quart_y),
            QuartPos::to_block(min_quart_z),
            4,
            4,
            4,
        );
        let mut temperature = DensityBuffer::create_unpooled(volume.size());
        let mut vegetation = DensityBuffer::create_unpooled(volume.size());
        let mut continents = DensityBuffer::create_unpooled(volume.size());
        let mut erosion = DensityBuffer::create_unpooled(volume.size());
        let mut depth = DensityBuffer::create_unpooled(volume.size());
        let mut ridges = DensityBuffer::create_unpooled(volume.size());
        sampler.temperature.sample_volume(&mut temperature, &volume);
        sampler.humidity.sample_volume(&mut vegetation, &volume);
        sampler
            .continentalness
            .sample_volume(&mut continents, &volume);
        sampler.erosion.sample_volume(&mut erosion, &volume);
        sampler.depth.sample_volume(&mut depth, &volume);
        sampler.weirdness.sample_volume(&mut ridges, &volume);
        let source = self.clone();
        // Perf (stream D): memoise the R-tree result per
        // quart cell — fillNoiseBiomes, the cached zoom
        // resolver and possible-biome collection query the
        // same cells repeatedly. Same biome ids.
        let memo = std::cell::RefCell::new(vec![i32::MIN; volume.size()]);
        move |quart_x: i32, quart_y: i32, quart_z: i32| {
            let index = volume.index_unchecked(
                quart_x - min_quart_x,
                quart_y - min_quart_y,
                quart_z - min_quart_z,
            );
            let cached = memo.borrow()[index];
            if cached != i32::MIN {
                return cached;
            }
            let biome = source.get_noise_biome(&Climate::target(
                temperature.get(index),
                vegetation.get(index),
                continents.get(index),
                erosion.get(index),
                depth.get(index),
                ridges.get(index),
            ));
            memo.borrow_mut()[index] = biome;
            biome
        }
    }
}

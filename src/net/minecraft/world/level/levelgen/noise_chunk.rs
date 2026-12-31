//! Port of `net/minecraft/world/level/levelgen/NoiseChunk` — C3b,
//! TESTED_PARTIAL. Decompiled individually (Vineflower 1.12.0) +
//! bytecode-checked 2026-12-30.
//!
//! Sampler context has caches enabled (buffer arena/pooling
//! deferred — allocation instead, values identical). Aquifer:
//! NoiseBasedAquifer when the settings carry a config (overworld
//! does), else the disabled aquifer; DEBUG_DISABLE_AQUIFERS is
//! false in the shipped client. Sampler fields (blending) are the
//! non-blended defaults in FIRST_PLAYABLE_BASE scope.

use std::rc::Rc;

use crate::net::minecraft::resources::identifier::Identifier;
use crate::net::minecraft::world::level::levelgen::aquifer::{self, Aquifer};
use crate::net::minecraft::world::level::levelgen::aquifer__config::Config;
use crate::net::minecraft::world::level::levelgen::aquifer__fluid_picker::FluidPicker;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_buffer::DensityBuffer;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function::DensityFunction;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler_set::DensitySamplerSet;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_volume::DensityVolume;
use crate::net::minecraft::world::level::levelgen::densityfunction::sampler_context::SamplerContext;
use crate::net::minecraft::world::level::levelgen::noise_column::{ColumnBlock, NoiseColumn};
use crate::net::minecraft::world::level::levelgen::random_state::RandomState;
use crate::net::minecraft::world::level::levelgen::random_state___2::SamplerSetImpl;

pub struct NoiseChunk {
    volume: DensityVolume,
    aquifer: Box<dyn Aquifer>,
    caching_samplers: SamplerSetImpl,
    density_buffer: DensityBuffer,
    column_max_ys: Vec<i32>,
    mutable_column: NoiseColumn,
}

impl NoiseChunk {
    pub fn new(
        random_state: &RandomState,
        volume: DensityVolume,
        final_density: &Rc<dyn DensityFunction>,
        aquifer_config: Option<&Config>,
        global_fluid_picker: Rc<dyn FluidPicker>,
    ) -> NoiseChunk {
        let caching_samplers = random_state.samplers_with_context(SamplerContext::with_caches());
        let mut aquifer: Box<dyn Aquifer> = match aquifer_config {
            Some(config) => config.create(
                &caching_samplers,
                random_state
                    .get_or_create_random_factory(&Identifier::with_default_namespace("aquifer")),
                &volume,
                global_fluid_picker,
            ),
            None => aquifer::create_disabled(global_fluid_picker),
        };
        let density_buffer = caching_samplers
            .get(final_density)
            .sample_volume_alloc(&volume);
        let mut column_max_ys = vec![0; (volume.size_x * volume.size_z) as usize];
        for z in 0..volume.size_z {
            for x in 0..volume.size_x {
                column_max_ys[(x + z * volume.size_x) as usize] =
                    find_column_max_y(&volume, x, z, &density_buffer, &mut *aquifer);
            }
        }
        NoiseChunk {
            volume,
            aquifer,
            caching_samplers,
            density_buffer,
            column_max_ys,
            mutable_column: NoiseColumn::new(volume.min_block_y, volume.size_y),
        }
    }

    pub fn volume(&self) -> DensityVolume {
        self.volume
    }

    pub fn aquifer_mut(&mut self) -> &mut dyn Aquifer {
        &mut *self.aquifer
    }

    /// Perf (stream D): prepare a column and lend the aquifer
    /// at the same time (disjoint fields), so the terrain
    /// builder does not clone the whole column (384 entries,
    /// fluid Identifier allocations) per column just to satisfy
    /// the borrow checker. OG holds both as plain fields.
    pub fn prepare_column_and_aquifer(
        &mut self,
        x: i32,
        z: i32,
    ) -> (&mut NoiseColumn, &mut dyn Aquifer) {
        self.prepare_column(x, z);
        (&mut self.mutable_column, &mut *self.aquifer)
    }

    pub fn caching_samplers(&self) -> &SamplerSetImpl {
        &self.caching_samplers
    }

    fn get_column_max_y(&self, x: i32, z: i32) -> i32 {
        self.column_max_ys[(x + z * self.volume.size_x) as usize]
    }

    /// Fills the mutable column; the returned reference is valid
    /// until the next prepare (OG returns the same mutable column).
    pub fn prepare_column(&mut self, x: i32, z: i32) -> &NoiseColumn {
        let max_y = self.get_column_max_y(x, z);
        for block in self.mutable_column.blocks.iter_mut() {
            *block = ColumnBlock::Air;
        }
        for update in self.mutable_column.fluid_updates.iter_mut() {
            *update = false;
        }
        self.mutable_column.top_index_y = max_y;
        self.mutable_column.surface_gradient_x = self
            .get_column_max_y((x + 1).min(self.volume.size_x - 1), z)
            - self.get_column_max_y((x - 1).max(0), z);
        self.mutable_column.surface_gradient_z = self
            .get_column_max_y(x, (z + 1).min(self.volume.size_z - 1))
            - self.get_column_max_y(x, (z - 1).max(0));
        let block_x = self.volume.block_x(x);
        let block_z = self.volume.block_z(z);
        let mut density_index = self.volume.index_unchecked(x, 0, z);
        #[allow(clippy::explicit_counter_loop)] // OG prepareColumn transcription
        for y in 0..=max_y {
            let block_y = self.volume.block_y(y);
            let density = self.density_buffer.get(density_index);
            density_index += 1;
            let noise_block =
                self.aquifer
                    .compute_substance(block_x, block_y, block_z, density as f64);
            if !noise_block.is_air() {
                let schedule =
                    !noise_block.is_solid() && self.aquifer.should_schedule_fluid_update();
                self.mutable_column.blocks[y as usize] = noise_block;
                if schedule {
                    self.mutable_column.fluid_updates[y as usize] = true;
                }
            }
        }
        &self.mutable_column
    }

    pub fn volume_with_blocks(&self) -> DensityVolume {
        DensityVolume::new(
            self.volume.size_x,
            (self.max_block_y() - self.volume.min_block_y + 1).max(1),
            self.volume.size_z,
            self.volume.min_block_x,
            self.volume.min_block_y,
            self.volume.min_block_z,
        )
    }

    fn max_block_y(&self) -> i32 {
        let mut max_y = i32::MIN;
        for column_max_y in &self.column_max_ys {
            if *column_max_y > max_y {
                max_y = *column_max_y;
            }
        }
        self.volume.block_y(max_y)
    }
}

fn find_column_max_y(
    volume: &DensityVolume,
    x: i32,
    z: i32,
    density_buffer: &DensityBuffer,
    aquifer: &mut dyn Aquifer,
) -> i32 {
    let block_x = volume.block_x(x);
    let block_z = volume.block_z(z);
    let mut index = volume.index_unchecked(x, volume.size_y - 1, z) as i64;
    for y in (0..volume.size_y).rev() {
        let block_y = volume.block_y(y);
        let density = density_buffer.get(index as usize);
        index -= 1;
        let noise_block = aquifer.compute_substance(block_x, block_y, block_z, density as f64);
        if !noise_block.is_air() {
            return y;
        }
    }
    -1
}

//! Port of
//! `net/minecraft/world/level/levelgen/Aquifer$NoiseBasedAquifer` —
//! C3b, TESTED_PARTIAL. Decompiled individually (Vineflower 1.12.0)
//! + bytecode-checked 2026-12-30; transcribed method by method.
//!
//! Substance decision is OG-exact, including barrier pressure
//! turning non-positive density SOLID between aquifer cells with
//! different fluid levels. Fluid results carry block identifiers
//! (water/lava); placement omits them (no starter fluid blocks —
//! recorded known difference, fluids Phase 9), and
//! `shouldScheduleFluidUpdate` is tracked exactly but no fluid
//! update is scheduled yet. DEBUG_DISABLE_FLUID_GENERATION is
//! false in the shipped client and not modelled.

use std::collections::HashMap;
use std::rc::Rc;

use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::core::quart_pos::QuartPos;
use crate::net::minecraft::core::section_pos::SectionPos;
use crate::net::minecraft::resources::identifier::Identifier;
use crate::net::minecraft::util::mth;
use crate::net::minecraft::world::level::chunk_pos::ChunkPos;
use crate::net::minecraft::world::level::dimension::dimension_type::DimensionType;
use crate::net::minecraft::world::level::levelgen::aquifer::Aquifer;
use crate::net::minecraft::world::level::levelgen::aquifer__config::Config;
use crate::net::minecraft::world::level::levelgen::aquifer__fluid_picker::FluidPicker;
use crate::net::minecraft::world::level::levelgen::aquifer__fluid_status::FluidStatus;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler__bound::Bound;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler_set::DensitySamplerSet;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_volume::DensityVolume;
use crate::net::minecraft::world::level::levelgen::noise_column::ColumnBlock;
use crate::net::minecraft::world::level::levelgen::positional_random_factory::PositionalRandomFactory;

const X_RANGE: i32 = 10;
const Y_RANGE: i32 = 9;
const Z_RANGE: i32 = 10;
const X_SEPARATION: i32 = 6;
const Y_SEPARATION: i32 = 3;
const Z_SEPARATION: i32 = 6;
const X_SPACING: i32 = 16;
const Y_SPACING: i32 = 12;
const Z_SPACING: i32 = 16;
const MAX_REASONABLE_DISTANCE_TO_AQUIFER_CENTER: i32 = 11;
const SAMPLE_OFFSET_X: i32 = -5;
const SAMPLE_OFFSET_Y: i32 = 1;
const SAMPLE_OFFSET_Z: i32 = -5;

fn flowing_update_similarity() -> f64 {
    similarity(mth::square_i32(10), mth::square_i32(12))
}

const SURFACE_SAMPLING_OFFSETS_IN_CHUNKS: [[i32; 2]; 13] = [
    [0, 0],
    [-2, -1],
    [-1, -1],
    [0, -1],
    [1, -1],
    [-3, 0],
    [-2, 0],
    [-1, 0],
    [1, 0],
    [-2, 1],
    [-1, 1],
    [0, 1],
    [1, 1],
];

pub struct NoiseBasedAquifer {
    barrier_noise: Bound,
    fluid_level_floodedness_noise: Bound,
    fluid_level_spread_noise: Bound,
    lava_noise: Bound,
    positional_random_factory: Rc<dyn PositionalRandomFactory>,
    aquifer_cache: Vec<Option<FluidStatus>>,
    aquifer_location_cache: Vec<i64>,
    global_fluid_picker: Rc<dyn FluidPicker>,
    exclusion: Bound,
    should_schedule_fluid_update: bool,
    skip_sampling_above_y: i32,
    min_grid_x: i32,
    min_grid_y: i32,
    min_grid_z: i32,
    grid_size_x: i32,
    grid_size_z: i32,
    surface_level: Bound,
    surface_level_cache: HashMap<i64, i32>,
}

impl NoiseBasedAquifer {
    pub fn new(
        caching_samplers: &dyn DensitySamplerSet,
        config: &Config,
        positional_random_factory: Rc<dyn PositionalRandomFactory>,
        volume: &DensityVolume,
        global_fluid_picker: Rc<dyn FluidPicker>,
    ) -> NoiseBasedAquifer {
        let barrier_noise = caching_samplers.get(&config.barrier_noise);
        let fluid_level_floodedness_noise =
            caching_samplers.get(&config.fluid_level_floodedness_noise);
        let fluid_level_spread_noise = caching_samplers.get(&config.fluid_level_spread_noise);
        let lava_noise = caching_samplers.get(&config.lava_noise);
        let exclusion = caching_samplers.get(&config.exclusion);
        let surface_level = caching_samplers.get(&config.surface_level);
        let min_grid_x = grid_x(volume.min_block_x + SAMPLE_OFFSET_X);
        let max_grid_x = grid_x(volume.max_block_x() + SAMPLE_OFFSET_X) + 1;
        let grid_size_x = max_grid_x - min_grid_x + 1;
        let min_grid_y = grid_y(volume.min_block_y + SAMPLE_OFFSET_Y) - 1;
        let max_grid_y = grid_y(volume.max_block_y() + SAMPLE_OFFSET_Y) + 1;
        let grid_size_y = max_grid_y - min_grid_y + 1;
        let min_grid_z = grid_z(volume.min_block_z + SAMPLE_OFFSET_Z);
        let max_grid_z = grid_z(volume.max_block_z() + SAMPLE_OFFSET_Z) + 1;
        let grid_size_z = max_grid_z - min_grid_z + 1;
        let total_grid_size = (grid_size_x * grid_size_y * grid_size_z) as usize;
        let mut aquifer = NoiseBasedAquifer {
            barrier_noise,
            fluid_level_floodedness_noise,
            fluid_level_spread_noise,
            lava_noise,
            positional_random_factory,
            aquifer_cache: vec![None; total_grid_size],
            aquifer_location_cache: vec![i64::MAX; total_grid_size],
            global_fluid_picker,
            exclusion,
            should_schedule_fluid_update: false,
            skip_sampling_above_y: 0,
            min_grid_x,
            min_grid_y,
            min_grid_z,
            grid_size_x,
            grid_size_z,
            surface_level,
            surface_level_cache: HashMap::new(),
        };
        let max_surface_level = aquifer.max_surface_level(
            from_grid_x(min_grid_x, 0),
            from_grid_z(min_grid_z, 0),
            from_grid_x(max_grid_x, X_RANGE - 1),
            from_grid_z(max_grid_z, Z_RANGE - 1),
        );
        let max_adjusted_surface_level = aquifer.adjust_surface_level(max_surface_level);
        let skip_sampling_above_grid_y = grid_y(max_adjusted_surface_level + Y_SPACING) + 1;
        aquifer.skip_sampling_above_y = from_grid_y(skip_sampling_above_grid_y, Y_SPACING - 1) - 1;
        // OG constants X_SEPARATION/Y_SEPARATION/Z_SEPARATION/
        // X_SPACING/Z_SPACING/MAX_REASONABLE_DISTANCE... are folded
        // into the grid helpers; referenced here for traceability.
        let _ = (
            X_SEPARATION,
            Y_SEPARATION,
            Z_SEPARATION,
            X_SPACING,
            Z_SPACING,
            MAX_REASONABLE_DISTANCE_TO_AQUIFER_CENTER,
        );
        aquifer
    }

    fn surface_level(&mut self, block_x: i32, block_z: i32) -> i32 {
        let quantized_x = QuartPos::to_block(QuartPos::from_block(block_x));
        let quantized_z = QuartPos::to_block(QuartPos::from_block(block_z));
        let key = ChunkPos::pack_xyz(quantized_x, quantized_z);
        if let Some(value) = self.surface_level_cache.get(&key) {
            return *value;
        }
        let value = mth::floor_f32(self.surface_level.sample_value(quantized_x, 0, quantized_z));
        self.surface_level_cache.insert(key, value);
        value
    }

    fn max_surface_level(
        &mut self,
        min_block_x: i32,
        min_block_z: i32,
        max_block_x: i32,
        max_block_z: i32,
    ) -> i32 {
        let min_quart_x = QuartPos::from_block(min_block_x);
        let max_quart_x = QuartPos::from_block(max_block_x);
        let min_quart_z = QuartPos::from_block(min_block_z);
        let max_quart_z = QuartPos::from_block(max_block_z);
        let volume = DensityVolume::new_with_steps(
            max_quart_x - min_quart_x + 1,
            1,
            max_quart_z - min_quart_z + 1,
            QuartPos::to_block(min_quart_x),
            0,
            QuartPos::to_block(min_quart_z),
            4,
            1,
            4,
        );
        let buffer = self.surface_level.sample_volume_alloc(&volume);
        let mut max_y = i32::MIN;
        for x in 0..volume.size_x {
            for z in 0..volume.size_z {
                let surface_level = mth::floor_f32(buffer.get(volume.index_unchecked(x, 0, z)));
                self.surface_level_cache.insert(
                    ChunkPos::pack_xyz(volume.block_x(x), volume.block_z(z)),
                    surface_level,
                );
                if surface_level > max_y {
                    max_y = surface_level;
                }
            }
        }
        max_y
    }

    fn get_index(&self, grid_x: i32, grid_y: i32, grid_z: i32) -> usize {
        let x = grid_x - self.min_grid_x;
        let y = grid_y - self.min_grid_y;
        let z = grid_z - self.min_grid_z;
        ((y * self.grid_size_z + z) * self.grid_size_x + x) as usize
    }

    fn calculate_pressure(
        &self,
        block_x: i32,
        block_y: i32,
        block_z: i32,
        barrier_noise_value: &mut f64,
        status_closest1: &FluidStatus,
        status_closest2: &FluidStatus,
    ) -> f64 {
        let type1 = status_closest1.at(block_y);
        let type2 = status_closest2.at(block_y);
        let is_lava = |block: &ColumnBlock| matches!(block, ColumnBlock::Fluid(id) if id.get_path() == "lava");
        let is_water = |block: &ColumnBlock| matches!(block, ColumnBlock::Fluid(id) if id.get_path() == "water");
        if (!is_lava(&type1) || !is_water(&type2)) && (!is_water(&type1) || !is_lava(&type2)) {
            let fluid_y_diff = (status_closest1.fluid_level - status_closest2.fluid_level).abs();
            if fluid_y_diff == 0 {
                return 0.0;
            }
            let average_fluid_y =
                0.5 * (status_closest1.fluid_level + status_closest2.fluid_level) as f64;
            let how_far_above_average_fluid_point = block_y as f64 + 0.5 - average_fluid_y;
            let base_value = fluid_y_diff as f64 / 2.0;
            let distance_from_barrier_edge_towards_middle =
                base_value - how_far_above_average_fluid_point.abs();
            let gradient = if how_far_above_average_fluid_point > 0.0 {
                let center_point = distance_from_barrier_edge_towards_middle;
                if center_point > 0.0 {
                    center_point / 1.5
                } else {
                    center_point / 2.5
                }
            } else {
                let center_point = 3.0 + distance_from_barrier_edge_towards_middle;
                if center_point > 0.0 {
                    center_point / 3.0
                } else {
                    center_point / 10.0
                }
            };
            let noise_value = if !(-2.0..=2.0).contains(&gradient) {
                0.0
            } else if barrier_noise_value.is_nan() {
                let barrier_noise =
                    self.barrier_noise.sample_value(block_x, block_y, block_z) as f64;
                *barrier_noise_value = barrier_noise;
                barrier_noise
            } else {
                *barrier_noise_value
            };
            2.0 * (noise_value + gradient)
        } else {
            2.0
        }
    }

    fn get_aquifer_status(&mut self, index: usize) -> FluidStatus {
        if let Some(status) = &self.aquifer_cache[index] {
            return status.clone();
        }
        let location = self.aquifer_location_cache[index];
        let status = self.compute_fluid(
            BlockPos::get_x_long(location),
            BlockPos::get_y_long(location),
            BlockPos::get_z_long(location),
        );
        self.aquifer_cache[index] = Some(status.clone());
        status
    }

    fn compute_fluid(&mut self, x: i32, y: i32, z: i32) -> FluidStatus {
        let global_fluid = self.global_fluid_picker.compute_fluid(x, y, z);
        let mut lowest_preliminary_surface = i32::MAX;
        let top_of_aquifer_cell = y + 12;
        let bottom_of_aquifer_cell = y - 12;
        let mut surface_at_center_is_under_global_fluid_level = false;
        for offset in SURFACE_SAMPLING_OFFSETS_IN_CHUNKS {
            let sample_x = x + SectionPos::section_to_block_coord(offset[0]);
            let sample_z = z + SectionPos::section_to_block_coord(offset[1]);
            let surface_level = self.surface_level(sample_x, sample_z);
            let adjusted_surface_level = self.adjust_surface_level(surface_level);
            let start = offset[0] == 0 && offset[1] == 0;
            if start && bottom_of_aquifer_cell > adjusted_surface_level {
                return global_fluid;
            }
            let top_of_aquifer_cell_pokes_above_surface =
                top_of_aquifer_cell > adjusted_surface_level;
            if top_of_aquifer_cell_pokes_above_surface || start {
                let global_fluid_at_surface = self.global_fluid_picker.compute_fluid(
                    sample_x,
                    adjusted_surface_level,
                    sample_z,
                );
                if !global_fluid_at_surface.at(adjusted_surface_level).is_air() {
                    if start {
                        surface_at_center_is_under_global_fluid_level = true;
                    }
                    if top_of_aquifer_cell_pokes_above_surface {
                        return global_fluid_at_surface;
                    }
                }
            }
            lowest_preliminary_surface = lowest_preliminary_surface.min(surface_level);
        }
        let fluid_surface_level = self.compute_surface_level(
            x,
            y,
            z,
            &global_fluid,
            lowest_preliminary_surface,
            surface_at_center_is_under_global_fluid_level,
        );
        FluidStatus::new(
            fluid_surface_level,
            self.compute_fluid_type(x, y, z, &global_fluid, fluid_surface_level),
        )
    }

    fn adjust_surface_level(&self, preliminary_surface_level: i32) -> i32 {
        preliminary_surface_level + 8
    }

    fn compute_surface_level(
        &self,
        x: i32,
        y: i32,
        z: i32,
        global_fluid: &FluidStatus,
        lowest_surface_level: i32,
        surface_at_center_is_under_global_fluid_level: bool,
    ) -> i32 {
        let (partially_floodedness, fully_floodedness) = if self.exclusion.sample_value(x, y, z)
            > 0.0
        {
            (-1.0, -1.0)
        } else {
            let distance_below_surface = self.adjust_surface_level(lowest_surface_level) - y;
            let floodedness_factor = if surface_at_center_is_under_global_fluid_level {
                mth::clamped_map_f64(distance_below_surface as f64, 0.0, 64.0, 1.0, 0.0)
            } else {
                0.0
            };
            let floodedness_noise_value =
                (self.fluid_level_floodedness_noise.sample_value(x, y, z) as f64).clamp(-1.0, 1.0);
            let fully_flooded_threshold = mth::map_f64(floodedness_factor, 1.0, 0.0, -0.3, 0.8);
            let partially_flooded_threshold = mth::map_f64(floodedness_factor, 1.0, 0.0, -0.8, 0.4);
            (
                floodedness_noise_value - partially_flooded_threshold,
                floodedness_noise_value - fully_flooded_threshold,
            )
        };
        if fully_floodedness > 0.0 {
            global_fluid.fluid_level
        } else if partially_floodedness > 0.0 {
            self.compute_randomized_fluid_surface_level(x, y, z, lowest_surface_level)
        } else {
            DimensionType::WAY_BELOW_MIN_Y
        }
    }

    fn compute_randomized_fluid_surface_level(
        &self,
        x: i32,
        y: i32,
        z: i32,
        lowest_surface_level: i32,
    ) -> i32 {
        let fluid_level_cell_x = x.div_euclid(16);
        let fluid_level_cell_y = y.div_euclid(40);
        let fluid_level_cell_z = z.div_euclid(16);
        let fluid_cell_middle_y = fluid_level_cell_y * 40 + 20;
        let fluid_level_spread = self.fluid_level_spread_noise.sample_value(
            fluid_level_cell_x,
            fluid_level_cell_y,
            fluid_level_cell_z,
        ) as f64
            * 10.0;
        let fluid_level_spread_quantized = mth::quantize(fluid_level_spread, 3);
        let target_fluid_surface_level = fluid_cell_middle_y + fluid_level_spread_quantized;
        lowest_surface_level.min(target_fluid_surface_level)
    }

    fn compute_fluid_type(
        &self,
        x: i32,
        y: i32,
        z: i32,
        global_fluid: &FluidStatus,
        fluid_surface_level: i32,
    ) -> Identifier {
        let mut fluid_type = global_fluid.fluid_type.clone();
        if fluid_surface_level <= -10
            && fluid_surface_level != DimensionType::WAY_BELOW_MIN_Y
            && global_fluid.fluid_type.get_path() != "lava"
        {
            let fluid_type_cell_x = x.div_euclid(64);
            let fluid_type_cell_y = y.div_euclid(40);
            let fluid_type_cell_z = z.div_euclid(64);
            let lava_noise_value = self.lava_noise.sample_value(
                fluid_type_cell_x,
                fluid_type_cell_y,
                fluid_type_cell_z,
            );
            if lava_noise_value.abs() > 0.3 {
                fluid_type = Identifier::with_default_namespace("lava");
            }
        }
        fluid_type
    }
}

impl Aquifer for NoiseBasedAquifer {
    fn compute_substance(
        &mut self,
        block_x: i32,
        block_y: i32,
        block_z: i32,
        density: f64,
    ) -> ColumnBlock {
        if density > 0.0 {
            self.should_schedule_fluid_update = false;
            return ColumnBlock::Solid;
        }
        let global_fluid = self
            .global_fluid_picker
            .compute_fluid(block_x, block_y, block_z);
        if block_y > self.skip_sampling_above_y {
            self.should_schedule_fluid_update = false;
            return global_fluid.at(block_y);
        }
        if global_fluid.is_lava_at(block_y) {
            self.should_schedule_fluid_update = false;
            return ColumnBlock::Fluid(Identifier::with_default_namespace("lava"));
        }
        let x_anchor = grid_x(block_x + SAMPLE_OFFSET_X);
        let y_anchor = grid_y(block_y + SAMPLE_OFFSET_Y);
        let z_anchor = grid_z(block_z + SAMPLE_OFFSET_Z);
        let mut distance_sqr = [i32::MAX; 4];
        let mut closest_index = [0usize; 4];
        for x1 in 0..=1 {
            for y1 in -1..=1 {
                for z1 in 0..=1 {
                    let spaced_grid_x = x_anchor + x1;
                    let spaced_grid_y = y_anchor + y1;
                    let spaced_grid_z = z_anchor + z1;
                    let index = self.get_index(spaced_grid_x, spaced_grid_y, spaced_grid_z);
                    let existing_location = self.aquifer_location_cache[index];
                    let location = if existing_location != i64::MAX {
                        existing_location
                    } else {
                        let mut random = self.positional_random_factory.at_xyz(
                            spaced_grid_x,
                            spaced_grid_y,
                            spaced_grid_z,
                        );
                        let location = BlockPos::as_long_xyz(
                            from_grid_x(spaced_grid_x, random.next_int_bound(X_RANGE)),
                            from_grid_y(spaced_grid_y, random.next_int_bound(Y_RANGE)),
                            from_grid_z(spaced_grid_z, random.next_int_bound(Z_RANGE)),
                        );
                        self.aquifer_location_cache[index] = location;
                        location
                    };
                    let dx = BlockPos::get_x_long(location) - block_x;
                    let dy = BlockPos::get_y_long(location) - block_y;
                    let dz = BlockPos::get_z_long(location) - block_z;
                    let new_distance = dx * dx + dy * dy + dz * dz;
                    if distance_sqr[0] >= new_distance {
                        closest_index[3] = closest_index[2];
                        closest_index[2] = closest_index[1];
                        closest_index[1] = closest_index[0];
                        closest_index[0] = index;
                        distance_sqr[3] = distance_sqr[2];
                        distance_sqr[2] = distance_sqr[1];
                        distance_sqr[1] = distance_sqr[0];
                        distance_sqr[0] = new_distance;
                    } else if distance_sqr[1] >= new_distance {
                        closest_index[3] = closest_index[2];
                        closest_index[2] = closest_index[1];
                        closest_index[1] = index;
                        distance_sqr[3] = distance_sqr[2];
                        distance_sqr[2] = distance_sqr[1];
                        distance_sqr[1] = new_distance;
                    } else if distance_sqr[2] >= new_distance {
                        closest_index[3] = closest_index[2];
                        closest_index[2] = index;
                        distance_sqr[3] = distance_sqr[2];
                        distance_sqr[2] = new_distance;
                    } else if distance_sqr[3] >= new_distance {
                        closest_index[3] = index;
                        distance_sqr[3] = new_distance;
                    }
                }
            }
        }
        let closest_status1 = self.get_aquifer_status(closest_index[0]);
        let similarity12 = similarity(distance_sqr[0], distance_sqr[1]);
        let fluid_state = closest_status1.at(block_y);
        if similarity12 <= 0.0 {
            if similarity12 >= flowing_update_similarity() {
                let closest_status2 = self.get_aquifer_status(closest_index[1]);
                self.should_schedule_fluid_update = closest_status1 != closest_status2;
            } else {
                self.should_schedule_fluid_update = false;
            }
            return fluid_state;
        }
        if closest_status1.is_water_at(block_y)
            && self
                .global_fluid_picker
                .compute_fluid(block_x, block_y - 1, block_z)
                .is_lava_at(block_y - 1)
        {
            self.should_schedule_fluid_update = true;
            return fluid_state;
        }
        let mut barrier_noise_value = f64::NAN;
        let closest_status2 = self.get_aquifer_status(closest_index[1]);
        let barrier12 = similarity12
            * self.calculate_pressure(
                block_x,
                block_y,
                block_z,
                &mut barrier_noise_value,
                &closest_status1,
                &closest_status2,
            );
        if density + barrier12 > 0.0 {
            self.should_schedule_fluid_update = false;
            return ColumnBlock::Solid;
        }
        let closest_status3 = self.get_aquifer_status(closest_index[2]);
        let similarity13 = similarity(distance_sqr[0], distance_sqr[2]);
        if similarity13 > 0.0 {
            let barrier13 = similarity12
                * similarity13
                * self.calculate_pressure(
                    block_x,
                    block_y,
                    block_z,
                    &mut barrier_noise_value,
                    &closest_status1,
                    &closest_status3,
                );
            if density + barrier13 > 0.0 {
                self.should_schedule_fluid_update = false;
                return ColumnBlock::Solid;
            }
        }
        let similarity23 = similarity(distance_sqr[1], distance_sqr[2]);
        if similarity23 > 0.0 {
            let barrier23 = similarity12
                * similarity23
                * self.calculate_pressure(
                    block_x,
                    block_y,
                    block_z,
                    &mut barrier_noise_value,
                    &closest_status2,
                    &closest_status3,
                );
            if density + barrier23 > 0.0 {
                self.should_schedule_fluid_update = false;
                return ColumnBlock::Solid;
            }
        }
        let may_flow12 = closest_status1 != closest_status2;
        let may_flow23 =
            similarity23 >= flowing_update_similarity() && closest_status2 != closest_status3;
        let may_flow13 =
            similarity13 >= flowing_update_similarity() && closest_status1 != closest_status3;
        if !may_flow12 && !may_flow23 && !may_flow13 {
            self.should_schedule_fluid_update = similarity13 >= flowing_update_similarity()
                && similarity(distance_sqr[0], distance_sqr[3]) >= flowing_update_similarity()
                && closest_status1 != self.get_aquifer_status(closest_index[3]);
        } else {
            self.should_schedule_fluid_update = true;
        }
        fluid_state
    }

    fn should_schedule_fluid_update(&self) -> bool {
        self.should_schedule_fluid_update
    }
}

fn similarity(distance_sqr1: i32, distance_sqr2: i32) -> f64 {
    1.0 - (distance_sqr2 - distance_sqr1) as f64 / 25.0
}

fn grid_x(block_coord: i32) -> i32 {
    block_coord >> 4
}

fn from_grid_x(grid_coord: i32, block_offset: i32) -> i32 {
    (grid_coord << 4) + block_offset
}

fn grid_y(block_coord: i32) -> i32 {
    block_coord.div_euclid(Y_SPACING)
}

fn from_grid_y(grid_coord: i32, block_offset: i32) -> i32 {
    grid_coord * Y_SPACING + block_offset
}

fn grid_z(block_coord: i32) -> i32 {
    block_coord >> 4
}

fn from_grid_z(grid_coord: i32, block_offset: i32) -> i32 {
    (grid_coord << 4) + block_offset
}

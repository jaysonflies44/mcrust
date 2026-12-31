//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/DensityVolume`
//! — C3b, TESTED_PARTIAL. Decompiled individually (Vineflower 1.12.0)
//! + bytecode-checked 2026-12-30.
//!
//! Record of (sizeX, sizeY, sizeZ, minBlockX/Y/Z, stepBlockX/Y/Z);
//! the 6-arg constructor uses step 1 on every axis. Index layout is
//! OG-exact: `indexUnchecked(x, y, z) = y + (z + x*sizeZ)*sizeY`
//! (Y fastest, then Z, then X). `intersects(BoundingBox)` is
//! deferred with structure BoundingBox; the coordinate form is
//! provided as `intersects_box`.

use crate::net::minecraft::util::mth;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DensityVolume {
    pub size_x: i32,
    pub size_y: i32,
    pub size_z: i32,
    pub min_block_x: i32,
    pub min_block_y: i32,
    pub min_block_z: i32,
    pub step_block_x: i32,
    pub step_block_y: i32,
    pub step_block_z: i32,
}

impl DensityVolume {
    pub const NO_BLOCK: i32 = -1;

    #[allow(clippy::too_many_arguments)] // record components
    pub fn new_with_steps(
        size_x: i32,
        size_y: i32,
        size_z: i32,
        min_block_x: i32,
        min_block_y: i32,
        min_block_z: i32,
        step_block_x: i32,
        step_block_y: i32,
        step_block_z: i32,
    ) -> DensityVolume {
        if size_x <= 0 || size_y <= 0 || size_z <= 0 {
            panic!("Size must be positive, was: {size_x}x{size_y}x{size_z}");
        }
        if step_block_x > 0 && step_block_y > 0 && step_block_z > 0 {
            if size_x as i64 * size_y as i64 * size_z as i64 > i32::MAX as i64 {
                panic!("Volume too large, was: {size_x}x{size_y}x{size_z}");
            }
        } else {
            panic!("Step must be positive, was: {step_block_x}; {step_block_y}; {step_block_z}");
        }
        DensityVolume {
            size_x,
            size_y,
            size_z,
            min_block_x,
            min_block_y,
            min_block_z,
            step_block_x,
            step_block_y,
            step_block_z,
        }
    }

    pub fn new(
        size_x: i32,
        size_y: i32,
        size_z: i32,
        min_block_x: i32,
        min_block_y: i32,
        min_block_z: i32,
    ) -> DensityVolume {
        DensityVolume::new_with_steps(
            size_x,
            size_y,
            size_z,
            min_block_x,
            min_block_y,
            min_block_z,
            1,
            1,
            1,
        )
    }

    pub fn fits_on_grid(&self, step_block_x: i32, step_block_y: i32, step_block_z: i32) -> bool {
        (self.size_x == 1 || mth::is_multiple_of(self.step_block_x, step_block_x))
            && (self.size_y == 1 || mth::is_multiple_of(self.step_block_y, step_block_y))
            && (self.size_z == 1 || mth::is_multiple_of(self.step_block_z, step_block_z))
            && self.min_block_x.rem_euclid(step_block_x) == 0
            && self.min_block_y.rem_euclid(step_block_y) == 0
            && self.min_block_z.rem_euclid(step_block_z) == 0
    }

    pub fn index_unchecked(&self, index_x: i32, index_y: i32, index_z: i32) -> usize {
        (index_y + (index_z + index_x * self.size_z) * self.size_y) as usize
    }

    pub fn block_x(&self, x: i32) -> i32 {
        self.min_block_x + x * self.step_block_x
    }

    pub fn block_y(&self, y: i32) -> i32 {
        self.min_block_y + y * self.step_block_y
    }

    pub fn block_z(&self, z: i32) -> i32 {
        self.min_block_z + z * self.step_block_z
    }

    pub fn max_block_x(&self) -> i32 {
        self.block_x(self.size_x - 1)
    }

    pub fn max_block_y(&self) -> i32 {
        self.block_y(self.size_y - 1)
    }

    pub fn max_block_z(&self) -> i32 {
        self.block_z(self.size_z - 1)
    }

    pub fn size(&self) -> usize {
        (self.size_x * self.size_y * self.size_z) as usize
    }

    pub fn stride_x(&self) -> i32 {
        self.size_z * self.size_y
    }

    pub fn stride_y(&self) -> i32 {
        1
    }

    pub fn stride_z(&self) -> i32 {
        self.size_y
    }

    /// `intersects(BoundingBox)` coordinate form (BoundingBox class
    /// deferred with structures): box.intersects(min..., max...).
    #[allow(clippy::too_many_arguments)]
    pub fn intersects_box(
        &self,
        min_x: i32,
        min_y: i32,
        min_z: i32,
        max_x: i32,
        max_y: i32,
        max_z: i32,
    ) -> bool {
        min_x <= self.max_block_x()
            && max_x >= self.min_block_x
            && min_y <= self.max_block_y()
            && max_y >= self.min_block_y
            && min_z <= self.max_block_z()
            && max_z >= self.min_block_z
    }

    fn contains_block_relative(&self, relative_x: i32, relative_y: i32, relative_z: i32) -> bool {
        relative_x >= 0
            && relative_y >= 0
            && relative_z >= 0
            && relative_x < self.size_x * self.step_block_x
            && relative_y < self.size_y * self.step_block_y
            && relative_z < self.size_z * self.step_block_z
            && relative_x.rem_euclid(self.step_block_x) == 0
            && relative_y.rem_euclid(self.step_block_y) == 0
            && relative_z.rem_euclid(self.step_block_z) == 0
    }

    /// Returns NO_BLOCK (-1) when the block is not in the volume.
    pub fn index_of_block(&self, block_x: i32, block_y: i32, block_z: i32) -> i32 {
        let relative_x = block_x - self.min_block_x;
        let relative_y = block_y - self.min_block_y;
        let relative_z = block_z - self.min_block_z;
        if self.step_block_x == 1 && self.step_block_y == 1 && self.step_block_z == 1 {
            if relative_x >= 0
                && relative_y >= 0
                && relative_z >= 0
                && relative_x < self.size_x
                && relative_y < self.size_y
                && relative_z < self.size_z
            {
                return self.index_unchecked(relative_x, relative_y, relative_z) as i32;
            }
        } else if self.contains_block_relative(relative_x, relative_y, relative_z) {
            return self.index_unchecked(
                mth::floor_div(relative_x, self.step_block_x),
                mth::floor_div(relative_y, self.step_block_y),
                mth::floor_div(relative_z, self.step_block_z),
            ) as i32;
        }
        DensityVolume::NO_BLOCK
    }
}

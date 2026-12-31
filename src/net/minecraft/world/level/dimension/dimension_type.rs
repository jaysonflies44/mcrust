//! Partial port of `net/minecraft/world/level/dimension/DimensionType`
//! — C2 height subset, TESTED_PARTIAL.
//!
//! Decompiled individually and bytecode-checked 2026-12-30
//! (tools/evidence_c2.py). Only the height-relevant record components
//! (minY, height, logicalHeight, coordinateScale) and validation are
//! ported; the remaining components (hasFixedTime, hasSkyLight,
//! hasCeiling, hasEnderDragonFight, infiniburn, ambientLight,
//! monsterSettings, skybox, cardinalLightType, attributes, timelines,
//! defaultClock), codecs and MOON_BRIGHTNESS_PER_PHASE are deferred.
//! BITS_FOR_Y = BlockPos.PACKED_Y_LENGTH = 12; MIN_HEIGHT = 16;
//! Y_SIZE = (1<<12)-32 = 4064; MAX_Y = 2031; MIN_Y = -2032;
//! WAY_ABOVE_MAX_Y = MAX_Y<<4; WAY_BELOW_MIN_Y = MIN_Y<<4.
//! Builtin values come from JAR datapack JSON, not code
//! (data/minecraft/dimension_type/*.json, evidence_c2.py):
//! overworld min_y=-64 height=384 logical=384;
//! the_nether 0/256/128; the_end 0/256/256.

use super::super::level_height_accessor::LevelHeightAccessor;
use crate::net::minecraft::core::block_pos::BlockPos;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DimensionType {
    coordinate_scale: f64,
    min_y: i32,
    height: i32,
    logical_height: i32,
}

impl DimensionType {
    pub const BITS_FOR_Y: i32 = BlockPos::PACKED_Y_LENGTH;
    pub const MIN_HEIGHT: i32 = 16;
    pub const Y_SIZE: i32 = (1 << Self::BITS_FOR_Y) - 32;
    pub const MAX_Y: i32 = (Self::Y_SIZE >> 1) - 1;
    pub const MIN_Y: i32 = Self::MAX_Y - Self::Y_SIZE + 1;
    pub const WAY_ABOVE_MAX_Y: i32 = Self::MAX_Y << 4;
    pub const WAY_BELOW_MIN_Y: i32 = Self::MIN_Y << 4;

    /// Compact-constructor validation, OG order and messages.
    pub fn new(coordinate_scale: f64, min_y: i32, height: i32, logical_height: i32) -> Self {
        if height < 16 {
            panic!("height has to be at least 16");
        }
        if min_y + height > Self::MAX_Y + 1 {
            panic!("min_y + height cannot be higher than: {}", Self::MAX_Y + 1);
        }
        if logical_height > height {
            panic!("logical_height cannot be higher than height");
        }
        if height % 16 != 0 {
            panic!("height has to be multiple of 16");
        }
        if min_y % 16 != 0 {
            panic!("min_y has to be a multiple of 16");
        }
        Self {
            coordinate_scale,
            min_y,
            height,
            logical_height,
        }
    }

    pub fn coordinate_scale(&self) -> f64 {
        self.coordinate_scale
    }

    pub fn min_y(&self) -> i32 {
        self.min_y
    }

    pub fn height(&self) -> i32 {
        self.height
    }

    pub fn logical_height(&self) -> i32 {
        self.logical_height
    }

    pub fn get_teleportation_scale(
        last_dimension_type: &DimensionType,
        new_dimension_type: &DimensionType,
    ) -> f64 {
        last_dimension_type.coordinate_scale() / new_dimension_type.coordinate_scale()
    }
}

impl LevelHeightAccessor for DimensionType {
    fn get_height(&self) -> i32 {
        self.height
    }

    fn get_min_y(&self) -> i32 {
        self.min_y
    }
}

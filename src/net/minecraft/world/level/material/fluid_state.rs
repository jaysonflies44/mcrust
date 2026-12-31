//! Port of `net/minecraft/world/level/material/FluidState`
//! — G9, TESTED_PARTIAL. Decompiled individually 2026-12-31.
//!
//! A flowing-fluid state is (type, SOURCE, LEVEL 1..8) —
//! the FlowingFluid state definition (SOURCE BooleanProperty,
//! LEVEL_FLOWING IntegerProperty("level", 1, 8)); the
//! default state is source=true, level=8. EmptyFluid has a
//! single state. Value equality replaces OG interning.
//! AMOUNT_MAX 9 / AMOUNT_FULL 8 are the OG constants (the
//! 9 appears in getOwnHeight = amount/9 and the shape rule).

use super::fluid::Fluid;
use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::core::direction::Direction;
use crate::net::minecraft::world::phys::vec3::Vec3;

pub const AMOUNT_MAX: i32 = 9;
pub const AMOUNT_FULL: i32 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FluidState {
    fluid: Fluid,
    source: bool,
    /// LEVEL_FLOWING value 1..=8 (8 for source/falling).
    level: i32,
}

impl Default for FluidState {
    fn default() -> Self {
        Self::empty()
    }
}

impl FluidState {
    pub fn empty() -> Self {
        FluidState {
            fluid: Fluid::Empty,
            source: false,
            level: 0,
        }
    }

    /// FlowingFluid.getSource() = default state
    /// (source=true, level=8).
    pub fn source(fluid: Fluid) -> Self {
        FluidState {
            fluid,
            source: true,
            level: 8,
        }
    }

    /// FlowingFluid.getFlowing(amount): level=amount,
    /// source=false. Amount 8 is the falling state.
    pub fn flowing(fluid: Fluid, amount: i32) -> Self {
        debug_assert!((1..=8).contains(&amount));
        FluidState {
            fluid,
            source: false,
            level: amount.clamp(1, 8),
        }
    }

    pub fn get_type(&self) -> Fluid {
        self.fluid
    }

    /// OG `is(Fluid)` identity check.
    pub fn is(&self, fluid: Fluid) -> bool {
        self.fluid == fluid
    }

    pub fn is_empty(&self) -> bool {
        self.fluid.is_empty()
    }

    /// FlowingFluid.isSource reads SOURCE; EmptyFluid false.
    pub fn is_source(&self) -> bool {
        !self.is_empty() && self.source
    }

    pub fn is_source_of_type(&self, fluid: Fluid) -> bool {
        self.fluid == fluid && self.is_source()
    }

    /// FlowingFluid.isFalling: !source && amount == 8.
    pub fn is_falling(&self) -> bool {
        !self.is_empty() && !self.source && self.level == 8
    }

    /// FlowingFluid.getAmount reads LEVEL; EmptyFluid 0.
    pub fn get_amount(&self) -> i32 {
        if self.is_empty() {
            0
        } else {
            self.level
        }
    }

    pub fn is_full(&self) -> bool {
        self.get_amount() == AMOUNT_FULL
    }

    pub fn is_randomly_ticking(&self) -> bool {
        self.fluid.is_randomly_ticking()
    }

    /// FlowingFluid.getOwnHeight: amount / 9.0F.
    pub fn get_own_height(&self) -> f32 {
        self.get_amount() as f32 / 9.0
    }

    /// FlowingFluid.getHeight: 1.0 when the same fluid is
    /// above, else own height. `above` is the fluid state
    /// of the block above (caller resolves the world).
    pub fn get_height(&self, above: FluidState) -> f32 {
        if self.is_empty() {
            return 0.0;
        }
        if above.is(self.fluid) {
            1.0
        } else {
            self.get_own_height()
        }
    }

    /// FluidState.getHeightForCamera: source with a sturdy
    /// down face above reports 1.0 (caller supplies the
    /// isFaceSturdy(DOWN) fact for the block above).
    pub fn get_height_for_camera(&self, above: FluidState, above_face_sturdy_down: bool) -> f32 {
        if self.is_source() && above_face_sturdy_down {
            return 1.0;
        }
        self.get_height(above)
    }

    /// FlowingFluid.getLegacyLevel: source 0, else
    /// 8 - min(amount, 8) + (falling ? 8 : 0). This is the
    /// LiquidBlock LEVEL property value (0..15).
    pub fn get_legacy_level(&self) -> i32 {
        if self.is_source() {
            0
        } else {
            8 - self.get_amount().min(8) + if self.is_falling() { 8 } else { 0 }
        }
    }

    /// Inverse of the LiquidBlock state cache: LEVEL 0 ->
    /// source, 1..7 -> flowing(8-level), 8..15 -> flowing(8)
    /// (cache index min(level, 8)).
    pub fn from_legacy_level(fluid: Fluid, level: i32) -> Self {
        match level.min(8) {
            0 => Self::source(fluid),
            8 => Self::flowing(fluid, 8),
            n => Self::flowing(fluid, 8 - n),
        }
    }

    /// OG `canBeReplacedWith`: EmptyFluid always true;
    /// WaterFluid only from above (direction DOWN) by a
    /// non-water fluid; LavaFluid (G10) when its height
    /// (same fluid above -> 1.0, else own height) is at
    /// least MIN_LEVEL_CUTOFF 0.44444445 and the other
    /// fluid is water — any direction. `above` is the
    /// fluid state of the block above (caller resolves
    /// the world, as in get_height).
    pub fn can_be_replaced_with(
        &self,
        other: FluidState,
        direction: Direction,
        above: FluidState,
    ) -> bool {
        match self.fluid {
            Fluid::Empty => true,
            Fluid::Water => direction == Direction::Down && !other.is(Fluid::Water),
            Fluid::Lava => {
                self.get_height(above) >= super::lava_fluid::MIN_LEVEL_CUTOFF
                    && other.is(Fluid::Water)
            }
        }
    }

    /// FlowingFluid.getFlow over a fluid-state lookup.
    /// `fluid_at` / `blocks_fluid_flow` / `face_sturdy`
    /// resolve the world (BlockGetter in OG).
    pub fn get_flow(
        &self,
        pos: BlockPos,
        fluid_at: &dyn Fn(BlockPos) -> FluidState,
        blocks_fluid_flow: &dyn Fn(BlockPos) -> bool,
        face_sturdy: &dyn Fn(BlockPos, Direction) -> bool,
    ) -> Vec3 {
        if self.is_empty() {
            return Vec3::ZERO;
        }
        super::flowing_fluid::get_flow(self, pos, fluid_at, blocks_fluid_flow, face_sturdy)
    }
}

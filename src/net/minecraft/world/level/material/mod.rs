//! Module mirror of original package `net.minecraft.world.level.material`.
//! C1 ports map_color + push_reaction; G9 ports the fluid
//! classes (fluid/fluid_state/flowing_fluid/water_fluid/
//! empty_fluid/fluids); G10 ports lava_fluid.

pub mod empty_fluid;
pub mod flowing_fluid;
pub mod fluid;
pub mod fluid_state;
pub mod fluids;
pub mod lava_fluid;
pub mod map_color;
pub mod push_reaction;
pub mod water_fluid;

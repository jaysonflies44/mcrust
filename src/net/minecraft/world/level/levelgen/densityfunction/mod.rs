//! Module mirror of `net.minecraft.world.level.levelgen.densityfunction` (C3a, hand-maintained).

#[allow(non_snake_case)] // ledger naming: Java $ -> __
pub mod caching_density_sampler;
#[allow(non_snake_case)] // ledger naming: Java $ -> __
pub mod context_bound_sampler;
pub mod density_buffer;
#[allow(non_snake_case)] // ledger naming: Java $ -> __
pub mod density_function;
#[allow(non_snake_case)] // ledger naming: Java $ -> __
pub mod density_function__axes;
#[allow(non_snake_case)] // ledger naming: Java $ -> __
pub mod density_function__compile_context;
#[allow(non_snake_case)] // ledger naming: Java $ -> __
pub mod density_function_compiler;
#[allow(non_snake_case)] // ledger naming: Java $ -> __
pub mod density_functions;
#[allow(non_snake_case)] // ledger naming: Java $ -> __
pub mod density_functions__holder_holder;
#[allow(non_snake_case)] // ledger naming: Java $ -> __
pub mod density_sampler;
#[allow(non_snake_case)] // ledger naming: Java $ -> __
pub mod density_sampler__bound;
#[allow(non_snake_case)] // ledger naming: Java $ -> __
pub mod density_sampler_set;
pub mod density_volume;
#[allow(non_snake_case)] // ledger naming: Java $ -> __
pub mod generator;
#[allow(non_snake_case)] // ledger naming: Java $ -> __
pub mod op;
#[allow(non_snake_case)] // ledger naming: Java $ -> __
pub mod sampler_context;
#[allow(non_snake_case)] // ledger naming: Java $ -> __
pub mod tiling_mode;

//! C3b volume evaluation tests: DensityVolume layout and
//! sampleVolume agreement with point sampling for the overworld
//! final_density graph (upscale interpolation may differ in last
//! bits from the point path — OG volume path is authoritative).

mod c3b_common;

use c3b_common::overworld;
use mcrust::net::minecraft::world::level::levelgen::densityfunction::density_sampler_set::DensitySamplerSet;
use mcrust::net::minecraft::world::level::levelgen::densityfunction::density_volume::DensityVolume;
use mcrust::net::minecraft::world::level::levelgen::densityfunction::sampler_context::SamplerContext;

#[test]
fn density_volume_layout() {
    let volume = DensityVolume::new(16, 384, 16, -32, -64, 48);
    assert_eq!(volume.size(), 16 * 384 * 16);
    assert_eq!(volume.block_x(0), -32);
    assert_eq!(volume.block_y(0), -64);
    assert_eq!(volume.max_block_y(), 319);
    // index layout y + (z + x*sizeZ)*sizeY
    assert_eq!(volume.index_unchecked(1, 2, 3), 2 + (3 + 16) * 384);
    assert_eq!(volume.index_of_block(-32, -64, 48), 0);
    assert_eq!(volume.index_of_block(-31, -63, 49), 1 + (1 + 16) * 384);
    assert_eq!(volume.index_of_block(0, 0, 0), -1);
    assert!(!volume.fits_on_grid(4, 8, 4));
    let cell_volume = DensityVolume::new_with_steps(5, 49, 5, -32, -64, 48, 4, 8, 4);
    assert!(cell_volume.fits_on_grid(4, 8, 4));
    assert!(!cell_volume.fits_on_grid(8, 8, 4));
}

#[test]
fn volume_matches_point_sampling_closely() {
    let world = overworld(42);
    let volume = DensityVolume::new(16, 384, 16, 0, -64, 0);
    let samplers = world
        .random_state
        .samplers_with_context(SamplerContext::with_caches());
    let buffer = samplers
        .get(&world.settings.noise_router.final_density)
        .sample_volume_alloc(&volume);
    let mut max_diff = 0.0f32;
    let mut sign_mismatch = 0;
    for x in (0..16).step_by(3) {
        for z in (0..16).step_by(3) {
            for y in (0..384).step_by(7) {
                let volume_value = buffer.get(volume.index_unchecked(x, y, z));
                let point_value = world.random_state.sample_block_value_uncached(
                    &world.settings.noise_router.final_density,
                    x,
                    y - 64,
                    z,
                );
                max_diff = max_diff.max((volume_value - point_value).abs());
                if (volume_value > 0.0) != (point_value > 0.0) {
                    sign_mismatch += 1;
                }
            }
        }
    }
    assert!(max_diff < 0.01, "max volume/point diff {max_diff}");
    // Only last-bit interpolation differences may flip the sign.
    assert!(sign_mismatch < 16, "sign mismatches {sign_mismatch}");
}

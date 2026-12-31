//! Port of `net/minecraft/world/level/levelgen/material/MaterialSystem`
//! — C3b, TESTED_PARTIAL. Decompiled individually (Vineflower
//! 1.12.0) + bytecode-checked 2026-12-30.
//!
//! Constructed by RandomState with the sea level, the
//! `chunk_surface_level` density function as preliminary surface
//! level, and the noise random. Clay bands: 192 terracotta states
//! drawn from `fromHashOf("minecraft:clay_bands")` exactly as OG
//! (bandlands rule unreachable for the fixed plains biome, but the
//! data is built faithfully; SurfaceExtensions deferred, not
//! triggered for fixed plains). Block states are identifiers
//! (MaterialBlockState) — terracotta is outside the starter set.

use std::rc::Rc;

use crate::net::minecraft::resources::identifier::Identifier;
use crate::net::minecraft::util::mth;
use crate::net::minecraft::util::random_source::RandomSource;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function::DensityFunction;
use crate::net::minecraft::world::level::levelgen::material::rule::block_rule::MaterialBlockState;
use crate::net::minecraft::world::level::levelgen::noises;
use crate::net::minecraft::world::level::levelgen::positional_random_factory::PositionalRandomFactory;
use crate::net::minecraft::world::level::levelgen::random_state::Shared;
use crate::net::minecraft::world::level::levelgen::synth::noise::Noise;

pub struct MaterialSystem {
    shared: Rc<Shared>,
    pub sea_level: i32,
    pub preliminary_surface_level: Rc<dyn DensityFunction>,
    pub clay_bands: Vec<Rc<MaterialBlockState>>,
    surface_noise: Rc<dyn Noise>,
    surface_secondary_noise: Rc<dyn Noise>,
    clay_bands_offset_noise: Rc<dyn Noise>,
    noise_random: Rc<dyn PositionalRandomFactory>,
}

impl MaterialSystem {
    pub fn new(
        shared: Rc<Shared>,
        sea_level: i32,
        preliminary_surface_level: Rc<dyn DensityFunction>,
        noise_random: Rc<dyn PositionalRandomFactory>,
    ) -> MaterialSystem {
        let surface_noise = shared.get_or_create_noise(&noises::surface());
        let surface_secondary_noise = shared.get_or_create_noise(&noises::surface_secondary());
        let clay_bands_offset_noise = shared.get_or_create_noise(&noises::clay_bands_offset());
        let clay_bands = generate_clay_bands(&noise_random);
        MaterialSystem {
            shared,
            sea_level,
            preliminary_surface_level,
            clay_bands,
            surface_noise,
            surface_secondary_noise,
            clay_bands_offset_noise,
            noise_random,
        }
    }

    pub fn shared(&self) -> &Rc<Shared> {
        &self.shared
    }

    pub fn get_surface_depth(&self, block_x: i32, block_z: i32) -> i32 {
        let surface_noise_value = self
            .surface_noise
            .get_xyz(block_x as f64, 0.0, block_z as f64) as f64;
        let random_value = self.noise_random.at_xyz(block_x, 0, block_z).next_double();
        (surface_noise_value * 2.75 + 3.0 + random_value * 0.25) as i32
    }

    pub fn get_surface_secondary(&self, block_x: i32, block_z: i32) -> f64 {
        self.surface_secondary_noise
            .get_xyz(block_x as f64, 0.0, block_z as f64) as f64
    }

    pub fn get_band(&self, block_x: i32, block_y: i32, block_z: i32) -> Rc<MaterialBlockState> {
        let offset = mth::round_f32(
            self.clay_bands_offset_noise
                .get_xyz(block_x as f64, 0.0, block_z as f64)
                * 4.0,
        );
        let index = (block_y + offset + 192).rem_euclid(192);
        self.clay_bands[index as usize].clone()
    }
}

fn generate_clay_bands(
    noise_random: &Rc<dyn PositionalRandomFactory>,
) -> Vec<Rc<MaterialBlockState>> {
    let band = |name: &str| {
        Rc::new(MaterialBlockState::new(Identifier::with_default_namespace(
            name,
        )))
    };
    let terracotta = band("terracotta");
    let mut clay_bands: Vec<Rc<MaterialBlockState>> = vec![terracotta; 192];
    let mut random = noise_random.from_hash_of_str("minecraft:clay_bands");
    let mut i = 0;
    while i < 192 {
        i += random.next_int_bound(5) + 1;
        if i < 192 {
            clay_bands[i as usize] = band("orange_terracotta");
        }
    }
    make_bands(&mut *random, &mut clay_bands, 1, "yellow_terracotta");
    make_bands(&mut *random, &mut clay_bands, 2, "brown_terracotta");
    make_bands(&mut *random, &mut clay_bands, 1, "red_terracotta");
    let white_band_count = random.next_int_between_inclusive(9, 15);
    let mut i = 0;
    let mut start = 0;
    while i < white_band_count && start < 192 {
        clay_bands[start as usize] = band("white_terracotta");
        if start - 1 > 0 && random.next_boolean() {
            clay_bands[(start - 1) as usize] = band("light_gray_terracotta");
        }
        if start + 1 < 192 && random.next_boolean() {
            clay_bands[(start + 1) as usize] = band("light_gray_terracotta");
        }
        i += 1;
        start += random.next_int_bound(16) + 4;
    }
    clay_bands
}

fn make_bands(
    random: &mut dyn RandomSource,
    clay_bands: &mut [Rc<MaterialBlockState>],
    base_width: i32,
    block: &str,
) {
    let state = Rc::new(MaterialBlockState::new(Identifier::with_default_namespace(
        block,
    )));
    let band_count = random.next_int_between_inclusive(6, 15);
    for _ in 0..band_count {
        let width = base_width + random.next_int_bound(3);
        let start = random.next_int_bound(192);
        let mut p = 0;
        while start + p < 192 && p < width {
            clay_bands[(start + p) as usize] = state.clone();
            p += 1;
        }
    }
}

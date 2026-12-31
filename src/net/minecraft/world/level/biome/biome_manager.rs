//! Port of `net/minecraft/world/level/biome/BiomeManager` — G8,
//! TESTED_PARTIAL. Decompiled individually 2026-12-31.
//!
//! Ported: biome zoom/fiddle interpolation getBiome over a
//! noise-biome resolver, prepareFiddleSeed/nextFiddleSeed/
//! getFiddle (LinearCongruentialGenerator.next transcribed:
//! rval *= rval * 6364136223846793005 + 1442695040888963407;
//! return rval + c), obfuscateSeed = Guava
//! Hashing.sha256().hashLong(seed).asLong() (little-endian long
//! in, little-endian first 8 digest bytes out; SHA-256 below is
//! the standard FIPS 180-4 algorithm, test-vector checked).

pub trait NoiseBiomeResolver {
    fn get_noise_biome(&self, quart_x: i32, quart_y: i32, quart_z: i32) -> i32;
}

impl<F> NoiseBiomeResolver for F
where
    F: Fn(i32, i32, i32) -> i32,
{
    fn get_noise_biome(&self, quart_x: i32, quart_y: i32, quart_z: i32) -> i32 {
        self(quart_x, quart_y, quart_z)
    }
}

pub struct BiomeManager<R: NoiseBiomeResolver> {
    noise_biome_source: R,
    biome_zoom_seed: i64,
}

impl<R: NoiseBiomeResolver> BiomeManager<R> {
    pub fn new(noise_biome_source: R, seed: i64) -> BiomeManager<R> {
        BiomeManager {
            noise_biome_source,
            biome_zoom_seed: seed,
        }
    }

    pub fn obfuscate_seed(seed: i64) -> i64 {
        let digest = sha256(&seed.to_le_bytes());
        i64::from_le_bytes(digest[..8].try_into().expect("8 bytes"))
    }

    pub fn get_biome(&self, x: i32, y: i32, z: i32) -> i32 {
        let abs_x = x - 2;
        let abs_y = y - 2;
        let abs_z = z - 2;
        let parent_x = abs_x >> 2;
        let parent_y = abs_y >> 2;
        let parent_z = abs_z >> 2;
        let fract_x = (abs_x & 3) as f64 / 4.0;
        let fract_y = (abs_y & 3) as f64 / 4.0;
        let fract_z = (abs_z & 3) as f64 / 4.0;
        let mut min_i = 0;
        let mut min_fiddled_distance = f64::INFINITY;
        for i in 0..8 {
            let x_even = (i & 4) == 0;
            let y_even = (i & 2) == 0;
            let z_even = (i & 1) == 0;
            let corner_x = if x_even { parent_x } else { parent_x + 1 };
            let corner_y = if y_even { parent_y } else { parent_y + 1 };
            let corner_z = if z_even { parent_z } else { parent_z + 1 };
            let distance_x = if x_even { fract_x } else { fract_x - 1.0 };
            let distance_y = if y_even { fract_y } else { fract_y - 1.0 };
            let distance_z = if z_even { fract_z } else { fract_z - 1.0 };
            let next = get_fiddled_distance(
                self.biome_zoom_seed,
                corner_x,
                corner_y,
                corner_z,
                distance_x,
                distance_y,
                distance_z,
            );
            if min_fiddled_distance > next {
                min_i = i;
                min_fiddled_distance = next;
            }
        }
        let biome_x = if (min_i & 4) == 0 {
            parent_x
        } else {
            parent_x + 1
        };
        let biome_y = if (min_i & 2) == 0 {
            parent_y
        } else {
            parent_y + 1
        };
        let biome_z = if (min_i & 1) == 0 {
            parent_z
        } else {
            parent_z + 1
        };
        self.noise_biome_source
            .get_noise_biome(biome_x, biome_y, biome_z)
    }
}

fn get_fiddled_distance(
    seed: i64,
    x_random: i32,
    y_random: i32,
    z_random: i32,
    distance_x: f64,
    distance_y: f64,
    distance_z: f64,
) -> f64 {
    let mut fiddle_seed = prepare_fiddle_seed(seed, x_random, y_random, z_random);
    let fiddle_x = get_fiddle(fiddle_seed);
    fiddle_seed = next_fiddle_seed(seed, fiddle_seed);
    let fiddle_y = get_fiddle(fiddle_seed);
    fiddle_seed = next_fiddle_seed(seed, fiddle_seed);
    let fiddle_z = get_fiddle(fiddle_seed);
    square(distance_z + fiddle_z) + square(distance_y + fiddle_y) + square(distance_x + fiddle_x)
}

pub fn prepare_fiddle_seed(seed: i64, x_random: i32, y_random: i32, z_random: i32) -> i64 {
    let mut fiddle_seed = seed;
    fiddle_seed = lcg_next(fiddle_seed, x_random as i64);
    fiddle_seed = lcg_next(fiddle_seed, y_random as i64);
    fiddle_seed = lcg_next(fiddle_seed, z_random as i64);
    fiddle_seed = lcg_next(fiddle_seed, x_random as i64);
    fiddle_seed = lcg_next(fiddle_seed, y_random as i64);
    lcg_next(fiddle_seed, z_random as i64)
}

pub fn next_fiddle_seed(seed: i64, fiddle_seed: i64) -> i64 {
    lcg_next(fiddle_seed, seed)
}

pub fn get_fiddle(rval: i64) -> f64 {
    let uniform = (rval >> 24).rem_euclid(1024) as f64 / 1024.0;
    (uniform - 0.5) * 0.9
}

/// LinearCongruentialGenerator.next(rval, c).
pub fn lcg_next(mut rval: i64, c: i64) -> i64 {
    rval = rval.wrapping_mul(
        rval.wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407),
    );
    rval.wrapping_add(c)
}

fn square(value: f64) -> f64 {
    value * value
}

/// FIPS 180-4 SHA-256 (single message, any length).
pub fn sha256(message: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let bit_len = (message.len() as u64) * 8;
    let mut padded = message.to_vec();
    padded.push(0x80);
    while padded.len() % 64 != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in padded.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes(chunk[i * 4..i * 4 + 4].try_into().expect("4 bytes"));
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }
    let mut digest = [0u8; 32];
    for (i, value) in h.iter().enumerate() {
        digest[i * 4..i * 4 + 4].copy_from_slice(&value.to_be_bytes());
    }
    digest
}

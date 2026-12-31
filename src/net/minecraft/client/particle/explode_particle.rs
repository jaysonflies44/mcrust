//! Port of `net.minecraft.client.particle.
//! ExplodeParticle` — H damage/death, TESTED_PARTIAL
//! (tests/h_damage.rs). Decompiled individually +
//! bytecode-checked 2026-12-31
//! (research/decompiled/h_damage, local only).
//!
//! This is the ParticleTypes.POOF particle (registered
//! to ExplodeParticle.Provider in ParticleResources,
//! verified in bytecode) — the death poof spawned by
//! LivingEntity.makePoofParticles (entity event 60 at
//! deathTime 20). Sprite set from the JAR
//! assets/minecraft/particles/poof.json: generic_7
//! down to generic_0 (8 frames); setSpriteFromAge picks
//! index age*(size-1)/lifetime (MutableSpriteSet.get
//! bytecode). Layer OPAQUE in OG; the platform quad
//! pass blends with alpha cutoff, which is equivalent
//! for these opaque-grey sprites (stated).

use super::single_quad_particle::SingleQuadParticle;
use crate::net::minecraft::util::random_source::RandomSource;

/// OG poof.json sprite list, in order.
pub const POOF_SPRITES: [&str; 8] = [
    "particle/generic_7",
    "particle/generic_6",
    "particle/generic_5",
    "particle/generic_4",
    "particle/generic_3",
    "particle/generic_2",
    "particle/generic_1",
    "particle/generic_0",
];

#[derive(Clone, Debug)]
pub struct ExplodeParticle {
    pub quad: SingleQuadParticle,
}

impl ExplodeParticle {
    /// OG ExplodeParticle(level, x, y, z, xa, ya, za,
    /// sprites): gravity -0.1 (rises), friction 0.9,
    /// velocity = aux + (rand*2-1)*0.05 per axis, grey
    /// colour rand*0.3+0.7 on all channels, quadSize =
    /// 0.1 * (rand*rand*6 + 1), lifetime =
    /// (int)(16 / (rand*0.8 + 0.2)) + 2 (18..=82 ticks).
    /// Random draw order matches OG: base lifetime,
    /// SingleQuadParticle quadSize, then xd/yd/zd
    /// jitter, colour, quadSize, lifetime.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        random: &mut dyn RandomSource,
        x: f64,
        y: f64,
        z: f64,
        xa: f64,
        ya: f64,
        za: f64,
    ) -> Self {
        let mut quad = SingleQuadParticle::new_at(random, x, y, z);
        quad.particle.gravity = -0.1;
        quad.particle.friction = 0.9;
        quad.particle.xd = xa + (random.next_float() * 2.0 - 1.0) as f64 * 0.05;
        quad.particle.yd = ya + (random.next_float() * 2.0 - 1.0) as f64 * 0.05;
        quad.particle.zd = za + (random.next_float() * 2.0 - 1.0) as f64 * 0.05;
        let col = random.next_float() * 0.3 + 0.7;
        quad.r_col = col;
        quad.g_col = col;
        quad.b_col = col;
        quad.quad_size = 0.1 * (random.next_float() * random.next_float() * 6.0 + 1.0);
        quad.particle.lifetime = (16.0 / (random.next_float() * 0.8 + 0.2)) as i32 + 2;
        Self { quad }
    }

    /// OG setSpriteFromAge: sprites.get(age, lifetime)
    /// = index age*(size-1)/lifetime (integer division).
    pub fn sprite(&self) -> &'static str {
        let p = &self.quad.particle;
        let index = (p.age * (POOF_SPRITES.len() as i32 - 1) / p.lifetime.max(1))
            .clamp(0, POOF_SPRITES.len() as i32 - 1);
        POOF_SPRITES[index as usize]
    }

    /// Full-sprite UVs (SingleQuadParticle getU0..getV1
    /// over the whole sprite; v down in platform space).
    pub fn uv(&self) -> [f32; 4] {
        [0.0, 0.0, 1.0, 1.0]
    }
}

//! Port of `net.minecraft.server.level.ParticleStatus` —
//! H particles, TESTED_PARTIAL. Decompiled individually +
//! bytecode-checked 2026-12-31 (research/decompiled/
//! h_particles). OG enum: ALL(0, "options.particles.all"),
//! DECREASED(1, "options.particles.decreased"),
//! MINIMAL(2, "options.particles.minimal"); the options
//! "particles" enum codec stores the id (int_codec in
//! options.rs, values all/decreased/minimal in this order).
//!
//! Where OG applies it (ClientLevel.doAddParticle /
//! calculateParticleLevel, traced): only particles added
//! through Level.addParticle (sprint, landing packet,
//! ambient, ...) are gated — MINIMAL drops them, DECREASED
//! randomly downgrades to MINIMAL with probability 1/3 per
//! particle, and anything farther than 32 blocks from the
//! camera (distanceToSqr > 1024) is dropped unless the type
//! overrides the limiter. Block break / mining-hit terrain
//! particles bypass this entirely: ClientLevel.
//! addDestroyBlockEffect / addBreakingParticles call
//! ParticleEngine.add directly, so they spawn at every
//! Particles setting (OG quirk, preserved).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParticleStatus {
    All,
    Decreased,
    Minimal,
}

impl ParticleStatus {
    pub fn id(self) -> i32 {
        match self {
            ParticleStatus::All => 0,
            ParticleStatus::Decreased => 1,
            ParticleStatus::Minimal => 2,
        }
    }

    pub fn caption_key(self) -> &'static str {
        match self {
            ParticleStatus::All => "options.particles.all",
            ParticleStatus::Decreased => "options.particles.decreased",
            ParticleStatus::Minimal => "options.particles.minimal",
        }
    }

    /// Options value ("all"/"decreased"/"minimal", the
    /// options.rs enum values in OG registration order).
    /// Unknown values fall back to ALL (the OG default).
    pub fn from_option_value(value: &str) -> Self {
        match value {
            "decreased" => ParticleStatus::Decreased,
            "minimal" => ParticleStatus::Minimal,
            _ => ParticleStatus::All,
        }
    }
}

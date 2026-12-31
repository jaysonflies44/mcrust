//! Port of `net.minecraft.client.particle.ParticleEngine`
//! (+ the ClientLevel / LivingEntity / Entity spawn sites
//! that feed it) — H particles, TESTED_PARTIAL. Decompiled
//! individually + bytecode-checked 2026-12-31
//! (research/decompiled/h_particles).
//!
//! Engine subset: add() queues into particlesToAdd, tick()
//! ticks live particles then drains the queue (so a burst
//! spawned during the game tick renders that frame and
//! first moves next tick), ParticleGroup cap 16384 with
//! the >= 12288 probabilistic thinning. Only terrain
//! particles exist yet; every other ParticleTypes entry is
//! deferred (see UNIMPLEMENTED.md note in the H report):
//! splash/water-drop, lava ambient/pop, flame, smoke,
//! crit, heart, portal, explosion, drip, falling dust,
//! block marker, item break, etc.
//!
//! Spawn sites ported with exact OG formulas:
//! - Block break (ClientLevel.addDestroyBlockEffect via
//!   LevelEvent 2001 / Block.playerWillDestroy): density
//!   0.25 grid over the block shape — a full cube gives
//!   4x4x4 = 64 particles at rel (i+0.5)/4 per axis,
//!   velocity rel-0.5 per axis (before Particle ctor
//!   randomisation). Creative instabreak included: OG
//!   destroyBlock -> playerWillDestroy fires for creative
//!   too, so break particles always spawn.
//! - Mining hit (ClientLevel.addBreakingBlockEffects /
//!   addBreakingParticles): ONE particle per destroy start
//!   (26.4.1 continueDestroyBlock does not re-fire it —
//!   single call site in MultiPlayerGameMode bytecode),
//!   position random in the shape inset by 0.1, pushed
//!   0.1 outside the hit face, velocity 0, setPower(0.2),
//!   scale(0.6). No DiggingParticle class exists in
//!   26.4.1.
//! - Landing (LivingEntity.checkFallDamage, server
//!   sendParticles -> client packet): power =
//!   max(0, floor(fallDistance + 1e-6 - SAFE_FALL_DISTANCE
//!   3.0)); only when power > 0 (fall of 4+ blocks);
//!   count = (int)(150 * min(0.2 + power/15, 2.5))
//!   (40 at power 1, cap 375); all at the feet position
//!   (clamped toward the supporting block centre when the
//!   entity block differs), velocity gaussian * 0.15 per
//!   axis. Block = supporting block state.
//! - Sprint (Entity.spawnSprintParticle, gated by
//!   canSpawnSprintParticle in baseTick): one per tick
//!   while sprinting, not in liquid, not spectator, not
//!   crouching, alive; block = getOnPosLegacy (feet -
//!   0.2), x/z = entity pos + (rand-0.5)*width (clamped
//!   into the supporting block when it differs), y =
//!   feet + 0.1, velocity (-4*dx, 1.5, -4*dz) of delta
//!   movement (before ctor randomisation). Walking (non-
//!   sprint) spawns nothing in OG.
//!
//! Particles option (ClientLevel.doAddParticle /
//! calculateParticleLevel): landing + sprint go through
//! addParticle and are gated (MINIMAL drops, DECREASED
//! drops 1/3, >32 blocks from camera drops; BLOCK type
//! does not override the limiter). Break + hit call
//! ParticleEngine.add directly and are NOT gated.

use super::explode_particle::ExplodeParticle;
use super::terrain_particle::{should_spawn_terrain_particles, TerrainParticle};
use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::core::direction::Direction;
use crate::net::minecraft::server::level::particle_status::ParticleStatus;
use crate::net::minecraft::util::random_source::RandomSource;
use crate::net::minecraft::world::entity::ai::attributes::attributes as attr;
use crate::net::minecraft::world::level::levelgen::legacy_random_source::LegacyRandomSource;
use crate::net::minecraft::world::level::levelgen::random_support;
use crate::net::minecraft::world::phys::vec3::Vec3;
use crate::platform::render_math::DynamicQuad;

/// ParticleGroup.MAX_PARTICLES.
pub const MAX_PARTICLES: usize = 16384;

/// Platform adaptation (sound_events precedent): queued
/// by MultiPlayerGameMode / LocalPlayer, drained by the
/// platform into the engine with world lookups the OG
/// classes do through Level. Landing/Sprint carry no
/// block id because LocalPlayer's CollisionWorld surface
/// cannot read block states; the platform resolves the
/// supporting block exactly like the G12 fall-sound path.
#[derive(Clone, Copy, Debug, PartialEq)]
#[allow(clippy::large_enum_variant)] // Poof carries 20 spawns; one event per death
pub enum ParticleEvent {
    /// LevelEvent 2001 destroy effect for a broken block.
    BlockBreak { pos: BlockPos, block_id: i32 },
    /// addBreakingBlockEffects on destroy start.
    BreakingHit {
        pos: BlockPos,
        direction: Direction,
        block_id: i32,
    },
    /// LivingEntity.checkFallDamage landing burst.
    Landing { position: Vec3, fall_distance: f64 },
    /// Entity.spawnSprintParticle (one per tick).
    Sprint {
        position: Vec3,
        delta_movement: Vec3,
        width: f32,
    },
    /// H LivingEntity.makePoofParticles (entity event
    /// 60 at deathTime 20): 20 POOF particles with
    /// precomputed OG spawn position/velocity pairs.
    Poof { spawns: [(Vec3, Vec3); 20] },
}

pub struct ParticleEngine {
    particles: Vec<TerrainParticle>,
    particles_to_add: Vec<TerrainParticle>,
    /// H ExplodeParticle (POOF) group; OG groups cap
    /// per render type, so this has its own queue/cap.
    explode_particles: Vec<ExplodeParticle>,
    explode_to_add: Vec<ExplodeParticle>,
    random: Box<dyn RandomSource + Send>,
}

impl Default for ParticleEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl ParticleEngine {
    pub fn new() -> Self {
        Self {
            particles: Vec::new(),
            particles_to_add: Vec::new(),
            explode_particles: Vec::new(),
            explode_to_add: Vec::new(),
            random: Box::new(LegacyRandomSource::new(
                random_support::generate_unique_seed(),
            )),
        }
    }

    pub fn with_seed(seed: i64) -> Self {
        Self {
            particles: Vec::new(),
            particles_to_add: Vec::new(),
            explode_particles: Vec::new(),
            explode_to_add: Vec::new(),
            random: Box::new(LegacyRandomSource::new(seed)),
        }
    }

    pub fn count(&self) -> usize {
        self.particles.len()
            + self.particles_to_add.len()
            + self.explode_particles.len()
            + self.explode_to_add.len()
    }

    pub fn live_count(&self) -> usize {
        self.particles.len() + self.explode_particles.len()
    }

    pub fn clear_particles(&mut self) {
        self.particles.clear();
        self.particles_to_add.clear();
        self.explode_particles.clear();
        self.explode_to_add.clear();
    }

    /// OG ParticleEngine.add (queue; group cap applied
    /// when the queue drains in tick).
    pub fn add(&mut self, particle: TerrainParticle) {
        self.particles_to_add.push(particle);
    }

    /// OG tick: tick live particles (removing dead), then
    /// drain particlesToAdd through the group cap.
    pub fn tick(&mut self, is_solid: &dyn Fn(i32, i32, i32) -> bool) {
        for particle in &mut self.particles {
            particle.quad.particle.tick(is_solid);
        }
        self.particles.retain(|p| p.quad.particle.is_alive());
        for particle in &mut self.explode_particles {
            particle.quad.particle.tick(is_solid);
        }
        self.explode_particles
            .retain(|p| p.quad.particle.is_alive());
        for particle in std::mem::take(&mut self.particles_to_add) {
            let current = self.particles.len();
            if current >= MAX_PARTICLES {
                continue;
            }
            if current >= 12288 {
                let free_space = (MAX_PARTICLES - current) as f32 / 4096.0;
                if self.random.next_float() >= free_space * free_space {
                    continue;
                }
            }
            self.particles.push(particle);
        }
        for particle in std::mem::take(&mut self.explode_to_add) {
            let current = self.explode_particles.len();
            if current >= MAX_PARTICLES {
                continue;
            }
            if current >= 12288 {
                let free_space = (MAX_PARTICLES - current) as f32 / 4096.0;
                if self.random.next_float() >= free_space * free_space {
                    continue;
                }
            }
            self.explode_particles.push(particle);
        }
    }

    /// H LivingEntity.makePoofParticles spawn: each
    /// (position, velocity) pair goes through the
    /// addParticle gate (POOF is a SimpleParticleType
    /// with overrideLimiter=false; ClientLevel
    /// .addParticle distance/Particles-option rules,
    /// same gate as landing/sprint).
    pub fn add_poof_particles(
        &mut self,
        status: ParticleStatus,
        camera_pos: Vec3,
        spawns: &[(Vec3, Vec3)],
    ) -> usize {
        let mut spawned = 0;
        for (pos, vel) in spawns {
            if !self.add_particle_gate(status, camera_pos, pos.x, pos.y, pos.z) {
                continue;
            }
            let particle =
                ExplodeParticle::new(&mut *self.random, pos.x, pos.y, pos.z, vel.x, vel.y, vel.z);
            self.explode_to_add.push(particle);
            spawned += 1;
        }
        spawned
    }

    /// ClientLevel.addDestroyBlockEffect (full-cube shape
    /// subset; starter blocks are full cubes). Not gated
    /// by the Particles option (direct engine.add).
    pub fn add_destroy_block_effect(&mut self, pos: BlockPos, block_id: i32) {
        if !should_spawn_terrain_particles(block_id) {
            return;
        }
        // density 0.25: count = max(2, ceil(1.0/0.25)) = 4.
        let count = 4;
        for xx in 0..count {
            for yy in 0..count {
                for zz in 0..count {
                    let rel_x = (xx as f64 + 0.5) / count as f64;
                    let rel_y = (yy as f64 + 0.5) / count as f64;
                    let rel_z = (zz as f64 + 0.5) / count as f64;
                    let particle = TerrainParticle::new(
                        &mut *self.random,
                        pos.get_x() as f64 + rel_x,
                        pos.get_y() as f64 + rel_y,
                        pos.get_z() as f64 + rel_z,
                        rel_x - 0.5,
                        rel_y - 0.5,
                        rel_z - 0.5,
                        block_id,
                        pos,
                    );
                    self.add(particle);
                }
            }
        }
    }

    /// ClientLevel.addBreakingParticles (full-cube shape
    /// subset): one particle, inset 0.1, 0.1 outside the
    /// hit face, setPower(0.2), scale(0.6). Not gated by
    /// the Particles option (direct engine.add).
    pub fn add_breaking_particles(&mut self, pos: BlockPos, direction: Direction, block_id: i32) {
        if !should_spawn_terrain_particles(block_id) {
            return;
        }
        let (x, y, z) = (pos.get_x() as f64, pos.get_y() as f64, pos.get_z() as f64);
        // shape bounds 0..1: rand * (1 - 0.2) + 0.1.
        let mut xp = x + self.random.next_double() * 0.8 + 0.1;
        let mut yp = y + self.random.next_double() * 0.8 + 0.1;
        let mut zp = z + self.random.next_double() * 0.8 + 0.1;
        match direction {
            Direction::Down => yp = y - 0.1,
            Direction::Up => yp = y + 1.1,
            Direction::North => zp = z - 0.1,
            Direction::South => zp = z + 1.1,
            Direction::West => xp = x - 0.1,
            Direction::East => xp = x + 1.1,
        }
        let mut particle =
            TerrainParticle::new(&mut *self.random, xp, yp, zp, 0.0, 0.0, 0.0, block_id, pos);
        particle.quad.particle.set_power(0.2);
        particle.quad.scale(0.6);
        self.add(particle);
    }

    /// ClientLevel.calculateParticleLevel + doAddParticle
    /// gate for addParticle-path particles (BLOCK type,
    /// overrideLimiter false, alwaysShow false).
    fn add_particle_gate(
        &mut self,
        status: ParticleStatus,
        camera_pos: Vec3,
        x: f64,
        y: f64,
        z: f64,
    ) -> bool {
        let dx = camera_pos.x - x;
        let dy = camera_pos.y - y;
        let dz = camera_pos.z - z;
        if dx * dx + dy * dy + dz * dz > 1024.0 {
            return false;
        }
        let mut level = status;
        if level == ParticleStatus::Decreased && self.random.next_int_bound(3) == 0 {
            level = ParticleStatus::Minimal;
        }
        level != ParticleStatus::Minimal
    }

    /// LivingEntity.checkFallDamage landing burst.
    /// `support_pos`/`support_block_id` are the supporting
    /// block (OG onState/pos); returns particles spawned.
    #[allow(clippy::too_many_arguments)]
    pub fn add_landing_particles(
        &mut self,
        status: ParticleStatus,
        camera_pos: Vec3,
        position: Vec3,
        fall_distance: f64,
        support_pos: BlockPos,
        support_block_id: i32,
    ) -> usize {
        let count = landing_particle_count(fall_distance);
        if count == 0 || !should_spawn_terrain_particles(support_block_id) {
            return 0;
        }
        let (mut x, y, mut z) = (position.x, position.y, position.z);
        let entity_pos = BlockPos::containing(x, y, z);
        if support_pos.get_x() != entity_pos.get_x() || support_pos.get_z() != entity_pos.get_z() {
            let x_diff = x - support_pos.get_x() as f64 - 0.5;
            let z_diff = z - support_pos.get_z() as f64 - 0.5;
            let max_diff = x_diff.abs().max(z_diff.abs());
            x = support_pos.get_x() as f64 + 0.5 + x_diff / max_diff * 0.5;
            z = support_pos.get_z() as f64 + 0.5 + z_diff / max_diff * 0.5;
        }
        let mut spawned = 0;
        for _ in 0..count {
            // Packet handler: gaussian * speed (0.15) per
            // axis, zero position spread; then the
            // addParticle gate per particle.
            let xa = self.random.next_gaussian() * 0.15;
            let ya = self.random.next_gaussian() * 0.15;
            let za = self.random.next_gaussian() * 0.15;
            if !self.add_particle_gate(status, camera_pos, x, y, z) {
                continue;
            }
            let particle = TerrainParticle::new(
                &mut *self.random,
                x,
                y,
                z,
                xa,
                ya,
                za,
                support_block_id,
                support_pos,
            );
            self.add(particle);
            spawned += 1;
        }
        spawned
    }

    /// Entity.spawnSprintParticle. `on_pos`/`on_block_id`
    /// are getOnPosLegacy and its state; render-shape
    /// INVISIBLE (air/fluid) spawns nothing. Returns
    /// whether a particle spawned.
    #[allow(clippy::too_many_arguments)]
    pub fn add_sprint_particle(
        &mut self,
        status: ParticleStatus,
        camera_pos: Vec3,
        position: Vec3,
        delta_movement: Vec3,
        width: f32,
        on_pos: BlockPos,
        on_block_id: i32,
    ) -> bool {
        if !should_spawn_terrain_particles(on_block_id) {
            return false;
        }
        let entity_pos = BlockPos::containing(position.x, position.y, position.z);
        let mut x = position.x + (self.random.next_double() - 0.5) * width as f64;
        let mut z = position.z + (self.random.next_double() - 0.5) * width as f64;
        if entity_pos.get_x() != on_pos.get_x() {
            x = x.clamp(on_pos.get_x() as f64, on_pos.get_x() as f64 + 1.0);
        }
        if entity_pos.get_z() != on_pos.get_z() {
            z = z.clamp(on_pos.get_z() as f64, on_pos.get_z() as f64 + 1.0);
        }
        let y = position.y + 0.1;
        if !self.add_particle_gate(status, camera_pos, x, y, z) {
            return false;
        }
        let particle = TerrainParticle::new(
            &mut *self.random,
            x,
            y,
            z,
            delta_movement.x * -4.0,
            1.5,
            delta_movement.z * -4.0,
            on_block_id,
            on_pos,
        );
        self.add(particle);
        true
    }

    /// Billboard quads for every live particle (OG
    /// QuadParticleGroup extract subset; frustum culling
    /// deferred — counts are small). `light_at` returns
    /// lightmap coords [block, sky] at a block position
    /// (Particle.getLightCoords subset).
    pub fn extract_quads(
        &self,
        partial_tick: f32,
        camera_right: [f32; 3],
        camera_up: [f32; 3],
        light_at: &dyn Fn(BlockPos) -> [f32; 2],
    ) -> Vec<DynamicQuad> {
        let mut quads = Vec::with_capacity(self.particles.len() + self.explode_particles.len());
        for particle in &self.particles {
            let Some(texture) = particle.texture() else {
                continue;
            };
            let p = &particle.quad.particle;
            let light = light_at(BlockPos::containing(p.x, p.y, p.z));
            quads.push(particle.quad.extract_quad(
                texture,
                particle.uv(),
                partial_tick,
                camera_right,
                camera_up,
                light,
            ));
        }
        for particle in &self.explode_particles {
            let p = &particle.quad.particle;
            let light = light_at(BlockPos::containing(p.x, p.y, p.z));
            let mut quad = particle.quad.extract_quad(
                particle.sprite(),
                particle.uv(),
                partial_tick,
                camera_right,
                camera_up,
                light,
            );
            // OG ExplodeParticle Layer.OPAQUE.
            quad.blend = false;
            quad.depth_write = true;
            quads.push(quad);
        }
        quads
    }

    /// Live particles (tests / host dumps).
    pub fn particles(&self) -> &[TerrainParticle] {
        &self.particles
    }

    /// Live POOF particles (tests / host dumps).
    pub fn explode_particles(&self) -> &[ExplodeParticle] {
        &self.explode_particles
    }
}

/// LivingEntity landing count: power = max(0, floor(
/// fallDistance + 1e-6 - SAFE_FALL_DISTANCE)); 0 when
/// power == 0, else (int)(150 * min(0.2 + power/15, 2.5)).
pub fn landing_particle_count(fall_distance: f64) -> i32 {
    let power = (fall_distance + 1.0e-6 - attr::SAFE_FALL_DISTANCE_DEFAULT)
        .floor()
        .max(0.0);
    if power <= 0.0 {
        return 0;
    }
    let scale = (0.2 + power / 15.0).min(2.5);
    (150.0 * scale) as i32
}

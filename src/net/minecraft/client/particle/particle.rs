//! Port of `net.minecraft.client.particle.Particle` —
//! H particles, TESTED_PARTIAL. Decompiled individually +
//! bytecode-checked 2026-12-31 (research/decompiled/
//! h_particles).
//!
//! Ported subset (terrain particles are the only live
//! subclass): constructor lifetime/velocity randomisation,
//! setPower, scale (bb size), tick (gravity 0.04*gravity,
//! move, friction 0.98, onGround horizontal *0.7), move
//! collision subset. OG move uses Entity.collideBoundingBox
//! against voxel shapes; the starter world is full cubes,
//! so collision here is axis-separated AABB clamping
//! against solid full cubes (stated subset), preserving
//! the OG outcomes that matter for terrain particles:
//! onGround when downward motion is blocked, xd/zd zeroed
//! on horizontal block, and stoppedByCollision (once a
//! vertical move is fully blocked, the particle never
//! moves again — OG quirk).
//!
//! Random draw order matches the OG constructors so a
//! seeded RandomSource reproduces the same stream:
//! lifetime, then xd/yd/zd jitter, then the two speed
//! draws (SingleQuadParticle quadSize and TerrainParticle
//! uo/vo follow in their constructors).

use crate::net::minecraft::util::random_source::RandomSource;

#[derive(Clone, Debug)]
pub struct Particle {
    pub xo: f64,
    pub yo: f64,
    pub zo: f64,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub xd: f64,
    pub yd: f64,
    pub zd: f64,
    pub on_ground: bool,
    pub has_physics: bool,
    stopped_by_collision: bool,
    pub removed: bool,
    pub bb_width: f32,
    pub bb_height: f32,
    pub age: i32,
    pub lifetime: i32,
    pub gravity: f32,
    pub friction: f32,
}

impl Particle {
    /// OG Particle(level, x, y, z, xa, ya, za): lifetime
    /// (int)(4 / (rand*0.9 + 0.1)) (4..=40 ticks), velocity
    /// jitter (rand*2-1)*0.4 per axis, then renormalised to
    /// speed (rand+rand+1)*0.15, scaled by 0.4, yd += 0.1.
    pub fn new(
        random: &mut dyn RandomSource,
        x: f64,
        y: f64,
        z: f64,
        xa: f64,
        ya: f64,
        za: f64,
    ) -> Self {
        let lifetime = (4.0f32 / (random.next_float() * 0.9 + 0.1)) as i32;
        let mut xd = xa + (random.next_float() * 2.0 - 1.0) as f64 * 0.4;
        let mut yd = ya + (random.next_float() * 2.0 - 1.0) as f64 * 0.4;
        let mut zd = za + (random.next_float() * 2.0 - 1.0) as f64 * 0.4;
        let speed = (random.next_float() + random.next_float() + 1.0) as f64 * 0.15;
        let dd = (xd * xd + yd * yd + zd * zd).sqrt();
        xd = xd / dd * speed * 0.4;
        yd = yd / dd * speed * 0.4 + 0.1;
        zd = zd / dd * speed * 0.4;
        Self {
            xo: x,
            yo: y,
            zo: z,
            x,
            y,
            z,
            xd,
            yd,
            zd,
            on_ground: false,
            has_physics: true,
            stopped_by_collision: false,
            removed: false,
            // OG setSize(0.2, 0.2) in the base constructor.
            bb_width: 0.2,
            bb_height: 0.2,
            age: 0,
            lifetime,
            gravity: 0.0,
            friction: 0.98,
        }
    }

    /// OG setPower: xd/zd *= power; yd = (yd-0.1)*power+0.1.
    /// OG base Particle(level, x, y, z) constructor
    /// (ExplodeParticle path): setSize(0.2, 0.2), zero
    /// velocity, lifetime (int)(4 / (rand*0.9 + 0.1))
    /// as the only random draw. Subclasses overwrite
    /// velocity/lifetime after.
    pub fn new_at(random: &mut dyn RandomSource, x: f64, y: f64, z: f64) -> Self {
        let lifetime = (4.0f32 / (random.next_float() * 0.9 + 0.1)) as i32;
        Self {
            xo: x,
            yo: y,
            zo: z,
            x,
            y,
            z,
            xd: 0.0,
            yd: 0.0,
            zd: 0.0,
            on_ground: false,
            has_physics: true,
            stopped_by_collision: false,
            removed: false,
            bb_width: 0.2,
            bb_height: 0.2,
            age: 0,
            lifetime,
            gravity: 0.0,
            friction: 0.98,
        }
    }

    pub fn set_power(&mut self, power: f32) {
        self.xd *= power as f64;
        self.yd = (self.yd - 0.1) * power as f64 + 0.1;
        self.zd *= power as f64;
    }

    pub fn set_particle_speed(&mut self, xd: f64, yd: f64, zd: f64) {
        self.xd = xd;
        self.yd = yd;
        self.zd = zd;
    }

    /// OG scale: setSize(0.2*scale, 0.2*scale) (the
    /// SingleQuadParticle override also scales quadSize).
    pub fn scale(&mut self, scale: f32) {
        self.bb_width = 0.2 * scale;
        self.bb_height = 0.2 * scale;
    }

    pub fn set_lifetime(&mut self, lifetime: i32) {
        self.lifetime = lifetime;
    }

    pub fn is_alive(&self) -> bool {
        !self.removed
    }

    /// OG tick: age++ >= lifetime removes; else gravity,
    /// move, friction, onGround horizontal damping.
    /// `is_solid(x, y, z)` reports full-cube collision
    /// blocks (the starter-world CollisionWorld surface).
    pub fn tick(&mut self, is_solid: &dyn Fn(i32, i32, i32) -> bool) {
        self.xo = self.x;
        self.yo = self.y;
        self.zo = self.z;
        if self.age >= self.lifetime {
            self.age += 1;
            self.removed = true;
            return;
        }
        self.age += 1;
        self.yd -= 0.04 * self.gravity as f64;
        self.move_by(self.xd, self.yd, self.zd, is_solid);
        self.xd *= self.friction as f64;
        self.yd *= self.friction as f64;
        self.zd *= self.friction as f64;
        if self.on_ground {
            self.xd *= 0.7;
            self.zd *= 0.7;
        }
    }

    /// OG move subset: axis-separated clamp of the
    /// particle AABB (centred on x/z, base at y) against
    /// solid full cubes. Preserves stoppedByCollision,
    /// onGround and xd/zd zeroing semantics.
    pub fn move_by(&mut self, xa: f64, ya: f64, za: f64, is_solid: &dyn Fn(i32, i32, i32) -> bool) {
        if self.stopped_by_collision {
            return;
        }
        let (mut mx, mut my, mut mz) = (xa, ya, za);
        if self.has_physics && (xa != 0.0 || ya != 0.0 || za != 0.0) {
            // Y first so landing settles before horizontal
            // slide (OG collideBoundingBox resolves the
            // dominant axis order; full-cube subset).
            my = self.clamp_axis(1, my, is_solid);
            self.y += my;
            mx = self.clamp_axis(0, mx, is_solid);
            self.x += mx;
            mz = self.clamp_axis(2, mz, is_solid);
            self.z += mz;
        } else {
            self.x += mx;
            self.y += my;
            self.z += mz;
        }
        if ya.abs() >= 1.0e-5 && my.abs() < 1.0e-5 {
            self.stopped_by_collision = true;
        }
        self.on_ground = ya != my && ya < 0.0;
        if xa != mx {
            self.xd = 0.0;
        }
        if za != mz {
            self.zd = 0.0;
        }
    }

    /// Largest movement along `axis` (0=x, 1=y, 2=z) not
    /// penetrating a solid full cube, clamped to `delta`.
    fn clamp_axis(&self, axis: usize, delta: f64, is_solid: &dyn Fn(i32, i32, i32) -> bool) -> f64 {
        if delta == 0.0 {
            return 0.0;
        }
        let half = self.bb_width as f64 / 2.0;
        let min = [self.x - half, self.y, self.z - half];
        let max = [self.x + half, self.y + self.bb_height as f64, self.z + half];
        let mut allowed = delta;
        // Block range the swept AABB can touch.
        let lo = [
            (min[0] + delta.min(0.0)).floor() as i32,
            (min[1] + delta.min(0.0)).floor() as i32,
            (min[2] + delta.min(0.0)).floor() as i32,
        ];
        let hi = [
            (max[0] + delta.max(0.0)).floor() as i32,
            (max[1] + delta.max(0.0)).floor() as i32,
            (max[2] + delta.max(0.0)).floor() as i32,
        ];
        for bx in lo[0]..=hi[0] {
            for by in lo[1]..=hi[1] {
                for bz in lo[2]..=hi[2] {
                    if !is_solid(bx, by, bz) {
                        continue;
                    }
                    let bmin = [bx as f64, by as f64, bz as f64];
                    let bmax = [bx as f64 + 1.0, by as f64 + 1.0, bz as f64 + 1.0];
                    // Must overlap on the other two axes
                    // (strict, so resting contact slides).
                    let mut overlaps = true;
                    for a in 0..3 {
                        if a != axis && (min[a] >= bmax[a] || max[a] <= bmin[a]) {
                            overlaps = false;
                        }
                    }
                    if !overlaps {
                        continue;
                    }
                    if delta > 0.0 {
                        let gap = bmin[axis] - max[axis];
                        if gap >= -1.0e-7 && gap < allowed {
                            allowed = gap.max(0.0);
                        }
                    } else {
                        let gap = bmax[axis] - min[axis];
                        if gap <= 1.0e-7 && gap > allowed {
                            allowed = gap.min(0.0);
                        }
                    }
                }
            }
        }
        allowed
    }
}

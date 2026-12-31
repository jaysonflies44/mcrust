//! Port of `net.minecraft.client.particle.
//! SingleQuadParticle` — H particles, TESTED_PARTIAL.
//! Decompiled individually + bytecode-checked 2026-12-31
//! (research/decompiled/h_particles).
//!
//! Ported subset: quadSize randomisation
//! (0.1 * (rand*0.5 + 0.5) * 2, drawn after the Particle
//! constructor draws), rCol/gCol/bCol/alpha, scale()
//! (quadSize *= scale, then Particle.scale), and the
//! LOOKAT_XYZ billboard extract: the quad is centred on
//! the interpolated position, corners at +/- quadSize
//! along the camera right/up axes (OG extractRotatedQuad
//! with the FacingCameraMode.LOOKAT_XYZ quaternion; roll
//! is 0 for terrain particles). UVs come from the
//! subclass (TerrainParticle random quarter).

use super::particle::Particle;
use crate::net::minecraft::util::random_source::RandomSource;
use crate::platform::render_math::{DynamicQuad, DynamicVertex};

#[derive(Clone, Debug)]
pub struct SingleQuadParticle {
    pub particle: Particle,
    pub quad_size: f32,
    pub r_col: f32,
    pub g_col: f32,
    pub b_col: f32,
    pub alpha: f32,
}

impl SingleQuadParticle {
    pub fn new(
        random: &mut dyn RandomSource,
        x: f64,
        y: f64,
        z: f64,
        xa: f64,
        ya: f64,
        za: f64,
    ) -> Self {
        let particle = Particle::new(random, x, y, z, xa, ya, za);
        Self {
            particle,
            quad_size: 0.1 * (random.next_float() * 0.5 + 0.5) * 2.0,
            r_col: 1.0,
            g_col: 1.0,
            b_col: 1.0,
            alpha: 1.0,
        }
    }

    /// OG SingleQuadParticle(level, x, y, z, sprite)
    /// constructor (ExplodeParticle path): base
    /// Particle ctor, then quadSize =
    /// 0.1 * (rand*0.5 + 0.5) * 2.
    pub fn new_at(random: &mut dyn RandomSource, x: f64, y: f64, z: f64) -> Self {
        let particle = Particle::new_at(random, x, y, z);
        Self {
            particle,
            quad_size: 0.1 * (random.next_float() * 0.5 + 0.5) * 2.0,
            r_col: 1.0,
            g_col: 1.0,
            b_col: 1.0,
            alpha: 1.0,
        }
    }

    /// OG scale override: quadSize *= scale, super.scale.
    pub fn scale(&mut self, scale: f32) {
        self.quad_size *= scale;
        self.particle.scale(scale);
    }

    /// Billboard quad for the platform dynamic-atlas pass.
    /// `uv` is [u0, v0, u1, v1] in sprite space (v down);
    /// corners follow the OG extract order so u0 is the
    /// right edge for TerrainParticle (its getU0 > getU1).
    pub fn extract_quad(
        &self,
        texture: &str,
        uv: [f32; 4],
        partial_tick: f32,
        camera_right: [f32; 3],
        camera_up: [f32; 3],
        light: [f32; 2],
    ) -> DynamicQuad {
        let p = &self.particle;
        let t = partial_tick as f64;
        let cx = (p.xo + (p.x - p.xo) * t) as f32;
        let cy = (p.yo + (p.y - p.yo) * t) as f32;
        let cz = (p.zo + (p.z - p.zo) * t) as f32;
        let s = self.quad_size;
        let color = [self.r_col, self.g_col, self.b_col, self.alpha];
        // OG corner order (QuadParticleRenderState):
        // (+s,+s) uv(u1,v0) style rotation; winding is
        // irrelevant here (cull off, stated in engine).
        let corner = |right: f32, up: f32, u: f32, v: f32| {
            DynamicVertex::new(
                [
                    cx + (camera_right[0] * right + camera_up[0] * up) * s,
                    cy + (camera_right[1] * right + camera_up[1] * up) * s,
                    cz + (camera_right[2] * right + camera_up[2] * up) * s,
                ],
                [u, v],
                color,
                light,
            )
        };
        let mut quad = DynamicQuad::new(
            texture,
            [
                corner(-1.0, -1.0, uv[0], uv[3]),
                corner(1.0, -1.0, uv[2], uv[3]),
                corner(1.0, 1.0, uv[2], uv[1]),
                corner(-1.0, 1.0, uv[0], uv[1]),
            ],
        );
        // OG particle pipeline subset: translucent blend,
        // depth test on, no depth write, no cull (billboard
        // winding flips with view), fog + lightmap applied.
        quad.blend = true;
        quad.depth_write = false;
        quad.cull = false;
        quad.alpha_cutoff = 0.01;
        quad
    }
}

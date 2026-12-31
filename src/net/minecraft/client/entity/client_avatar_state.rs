//! Port of `net/minecraft/client/entity/ClientAvatarState`
//! — G11, TESTED_PARTIAL (tests/g11_bobbing.rs).
//!
//! Decompiled individually 2026-12-31
//! (research/decompiled/g11/, local only), transcribed
//! exact: walkDist/walkDistO, bob/bobO (updateBob lerp
//! factor 0.4F), cloak position smoothing (0.25 factor,
//! 10.0 teleport threshold per axis),
//! deltaMovementOnPreviousTick, and the interpolation
//! getters Camera/GameRenderer consume
//! (getInterpolatedBob, getBackwardsInterpolatedWalkDistance
//! = -(walkDist + (walkDist-walkDistO)*partial)).

use crate::net::minecraft::world::phys::vec3::Vec3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClientAvatarState {
    delta_movement_on_previous_tick: Vec3,
    walk_dist: f32,
    walk_dist_o: f32,
    x_cloak: f64,
    y_cloak: f64,
    z_cloak: f64,
    x_cloak_o: f64,
    y_cloak_o: f64,
    z_cloak_o: f64,
    bob: f32,
    bob_o: f32,
}

impl Default for ClientAvatarState {
    fn default() -> Self {
        Self::new()
    }
}

impl ClientAvatarState {
    pub fn new() -> Self {
        Self {
            delta_movement_on_previous_tick: Vec3::ZERO,
            walk_dist: 0.0,
            walk_dist_o: 0.0,
            x_cloak: 0.0,
            y_cloak: 0.0,
            z_cloak: 0.0,
            x_cloak_o: 0.0,
            y_cloak_o: 0.0,
            z_cloak_o: 0.0,
            bob: 0.0,
            bob_o: 0.0,
        }
    }

    /// OG tick(position, deltaMovement): snapshot
    /// walkDistO, remember delta movement, move cloak.
    /// Called at AbstractClientPlayer.tick start.
    pub fn tick(&mut self, position: Vec3, delta_movement: Vec3) {
        self.walk_dist_o = self.walk_dist;
        self.delta_movement_on_previous_tick = delta_movement;
        self.move_cloak(position);
    }

    /// OG addWalkDistance (LocalPlayer.move adds
    /// horizontal moved distance * 0.6F).
    pub fn add_walk_distance(&mut self, added: f32) {
        self.walk_dist += added;
    }

    pub fn delta_movement_on_previous_tick(&self) -> Vec3 {
        self.delta_movement_on_previous_tick
    }

    // OG !(x > 10) && !(x < -10) form preserved exact.
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    fn move_cloak(&mut self, pos: Vec3) {
        self.x_cloak_o = self.x_cloak;
        self.y_cloak_o = self.y_cloak;
        self.z_cloak_o = self.z_cloak;
        let x = pos.x - self.x_cloak;
        let y = pos.y - self.y_cloak;
        let z = pos.z - self.z_cloak;
        if !(x > 10.0) && !(x < -10.0) {
            self.x_cloak += x * 0.25;
        } else {
            self.x_cloak = pos.x;
            self.x_cloak_o = self.x_cloak;
        }
        if !(y > 10.0) && !(y < -10.0) {
            self.y_cloak += y * 0.25;
        } else {
            self.y_cloak = pos.y;
            self.y_cloak_o = self.y_cloak;
        }
        if !(z > 10.0) && !(z < -10.0) {
            self.z_cloak += z * 0.25;
        } else {
            self.z_cloak = pos.z;
            self.z_cloak_o = self.z_cloak;
        }
    }

    pub fn get_interpolated_cloak_x(&self, partial_ticks: f32) -> f64 {
        lerp_f64(partial_ticks, self.x_cloak_o, self.x_cloak)
    }
    pub fn get_interpolated_cloak_y(&self, partial_ticks: f32) -> f64 {
        lerp_f64(partial_ticks, self.y_cloak_o, self.y_cloak)
    }
    pub fn get_interpolated_cloak_z(&self, partial_ticks: f32) -> f64 {
        lerp_f64(partial_ticks, self.z_cloak_o, self.z_cloak)
    }

    /// OG updateBob: bobO = bob; bob += (tBob-bob)*0.4F.
    pub fn update_bob(&mut self, t_bob: f32) {
        self.bob_o = self.bob;
        self.bob += (t_bob - self.bob) * 0.4;
    }

    /// OG resetBob (rideTick).
    pub fn reset_bob(&mut self) {
        self.bob_o = self.bob;
        self.bob = 0.0;
    }

    pub fn get_interpolated_bob(&self, partial_ticks: f32) -> f32 {
        lerp_f32(partial_ticks, self.bob_o, self.bob)
    }

    /// OG getBackwardsInterpolatedWalkDistance:
    /// -(walkDist + (walkDist-walkDistO)*partialTicks).
    /// Note this extrapolates past walkDist (not a plain
    /// lerp) — preserved exactly.
    pub fn get_backwards_interpolated_walk_distance(&self, partial_ticks: f32) -> f32 {
        let wda = self.walk_dist - self.walk_dist_o;
        -(self.walk_dist + wda * partial_ticks)
    }

    pub fn get_interpolated_walk_distance(&self, partial_ticks: f32) -> f32 {
        lerp_f32(partial_ticks, self.walk_dist_o, self.walk_dist)
    }

    // Accessors for tests/diagnostics (OG fields private).
    pub fn walk_dist(&self) -> f32 {
        self.walk_dist
    }
    pub fn bob(&self) -> f32 {
        self.bob
    }
}

fn lerp_f32(partial: f32, old: f32, current: f32) -> f32 {
    old + (current - old) * partial
}
fn lerp_f64(partial: f32, old: f64, current: f64) -> f64 {
    old + (current - old) * partial as f64
}

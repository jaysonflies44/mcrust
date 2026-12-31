//! Partial port of `net/minecraft/world/phys/Vec3` — C6,
//! TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30 (tools/evidence_c6.py). Subset: fields, ZERO/axes,
//! add/subtract/scale/multiply, normalize (1e-5F threshold),
//! length/lengthSqr, horizontalDistanceSqr, dot/cross, distance.
//! Codecs, LpVec3, rotations, random helpers deferred.

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    pub const ZERO: Vec3 = Vec3::new(0.0, 0.0, 0.0);
    pub const X_AXIS: Vec3 = Vec3::new(1.0, 0.0, 0.0);
    pub const Y_AXIS: Vec3 = Vec3::new(0.0, 1.0, 0.0);
    pub const Z_AXIS: Vec3 = Vec3::new(0.0, 0.0, 1.0);

    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }
    #[allow(clippy::should_implement_trait)] // OG Vec3.add name
    pub fn add(self, v: Vec3) -> Vec3 {
        Vec3::new(self.x + v.x, self.y + v.y, self.z + v.z)
    }
    pub fn add_xyz(self, x: f64, y: f64, z: f64) -> Vec3 {
        Vec3::new(self.x + x, self.y + y, self.z + z)
    }
    pub fn subtract(self, v: Vec3) -> Vec3 {
        self.add_xyz(-v.x, -v.y, -v.z)
    }
    pub fn scale(self, s: f64) -> Vec3 {
        Vec3::new(self.x * s, self.y * s, self.z * s)
    }
    pub fn multiply(self, x: f64, y: f64, z: f64) -> Vec3 {
        Vec3::new(self.x * x, self.y * y, self.z * z)
    }
    pub fn normalize(self) -> Vec3 {
        let dist = (self.x * self.x + self.y * self.y + self.z * self.z).sqrt();
        if dist < 1.0e-5 {
            Vec3::ZERO
        } else {
            Vec3::new(self.x / dist, self.y / dist, self.z / dist)
        }
    }
    pub fn dot(self, v: Vec3) -> f64 {
        self.x * v.x + self.y * v.y + self.z * v.z
    }
    pub fn cross(self, v: Vec3) -> Vec3 {
        Vec3::new(
            self.y * v.z - self.z * v.y,
            self.z * v.x - self.x * v.z,
            self.x * v.y - self.y * v.x,
        )
    }
    pub fn length_sqr(self) -> f64 {
        self.x * self.x + self.y * self.y + self.z * self.z
    }
    pub fn length(self) -> f64 {
        self.length_sqr().sqrt()
    }
    pub fn horizontal_distance_sqr(self) -> f64 {
        self.x * self.x + self.z * self.z
    }
    pub fn horizontal_distance(self) -> f64 {
        self.horizontal_distance_sqr().sqrt()
    }
    pub fn distance_to_sqr(self, v: Vec3) -> f64 {
        self.subtract(v).length_sqr()
    }
    /// OG Vec3.closerThan: strict distanceToSqr < d*d.
    pub fn closer_than(self, pos: Vec3, distance: f64) -> bool {
        self.distance_to_sqr(pos) < distance * distance
    }
    pub fn at_center_of(pos: crate::net::minecraft::core::block_pos::BlockPos) -> Vec3 {
        Vec3::new(
            pos.get_x() as f64 + 0.5,
            pos.get_y() as f64 + 0.5,
            pos.get_z() as f64 + 0.5,
        )
    }
    pub fn with_axis(self, axis: usize, value: f64) -> Vec3 {
        match axis {
            0 => Vec3::new(value, self.y, self.z),
            1 => Vec3::new(self.x, value, self.z),
            _ => Vec3::new(self.x, self.y, value),
        }
    }
    pub fn get_axis(self, axis: usize) -> f64 {
        match axis {
            0 => self.x,
            1 => self.y,
            _ => self.z,
        }
    }
}

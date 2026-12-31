//! Port of `net/minecraft/world/phys/HitResult` — C7,
//! TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30 (tools/evidence_c7.py). Abstract class represented
//! as the shared location field + type query on the concrete
//! BlockHitResult (entity hits deferred, Phase 10.12). OG quirk
//! preserved: `distanceTo(Entity)` returns SQUARED distance.

use super::hit_result__type_::HitResultType;
use super::vec3::Vec3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HitResult {
    pub location: Vec3,
}

impl HitResult {
    pub fn new(location: Vec3) -> Self {
        Self { location }
    }
    /// OG distanceTo: squared distance to the entity position
    /// (no sqrt, despite the name).
    pub fn distance_to_sqr(&self, entity_pos: Vec3) -> f64 {
        let xd = self.location.x - entity_pos.x;
        let yd = self.location.y - entity_pos.y;
        let zd = self.location.z - entity_pos.z;
        xd * xd + yd * yd + zd * zd
    }
    pub fn get_location(&self) -> Vec3 {
        self.location
    }
    /// Abstract in OG; concrete results override. The bare
    /// HitResult reports MISS.
    pub fn get_type(&self) -> HitResultType {
        HitResultType::Miss
    }
}

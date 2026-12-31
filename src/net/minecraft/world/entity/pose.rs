//! Port of `net/minecraft/world/entity/Pose` — G11,
//! TESTED_PARTIAL (tests/g11_bobbing.rs).
//!
//! Decompiled individually 2026-12-31
//! (research/decompiled/g11/, local only). Enum constants
//! with OG ids and serialized names transcribed exact;
//! codec/stream-codec deferred (no network/datafix in
//! starter scope).

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Pose {
    #[default]
    Standing,
    FallFlying,
    Sleeping,
    Swimming,
    SpinAttack,
    Crouching,
    LongJumping,
    Dying,
    Croaking,
    UsingTongue,
    Sitting,
    Roaring,
    Sniffing,
    Emerging,
    Digging,
    Sliding,
    Shooting,
    Inhaling,
}

impl Pose {
    /// OG Pose(id, name) constructor values, in OG order.
    pub const VALUES: [(Pose, i32, &'static str); 18] = [
        (Pose::Standing, 0, "standing"),
        (Pose::FallFlying, 1, "fall_flying"),
        (Pose::Sleeping, 2, "sleeping"),
        (Pose::Swimming, 3, "swimming"),
        (Pose::SpinAttack, 4, "spin_attack"),
        (Pose::Crouching, 5, "crouching"),
        (Pose::LongJumping, 6, "long_jumping"),
        (Pose::Dying, 7, "dying"),
        (Pose::Croaking, 8, "croaking"),
        (Pose::UsingTongue, 9, "using_tongue"),
        (Pose::Sitting, 10, "sitting"),
        (Pose::Roaring, 11, "roaring"),
        (Pose::Sniffing, 12, "sniffing"),
        (Pose::Emerging, 13, "emerging"),
        (Pose::Digging, 14, "digging"),
        (Pose::Sliding, 15, "sliding"),
        (Pose::Shooting, 16, "shooting"),
        (Pose::Inhaling, 17, "inhaling"),
    ];

    pub fn id(self) -> i32 {
        Self::VALUES
            .iter()
            .find(|(pose, _, _)| *pose == self)
            .map(|(_, id, _)| *id)
            .unwrap_or(0)
    }

    pub fn get_serialized_name(self) -> &'static str {
        Self::VALUES
            .iter()
            .find(|(pose, _, _)| *pose == self)
            .map(|(_, _, name)| *name)
            .unwrap_or("standing")
    }
}

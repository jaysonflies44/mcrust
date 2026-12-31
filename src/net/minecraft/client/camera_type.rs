//! Partial port of `net/minecraft/client/CameraType` —
//! G7, TESTED_PARTIAL (tests/g7_model_hand.rs).
//! Decompiled individually 2026-12-31: FIRST_PERSON
//! (firstPerson=true, mirrored=false), THIRD_PERSON_BACK
//! (false,false), THIRD_PERSON_FRONT (false,true); cycle
//! order is declaration order. Options holds it as
//! session state (no options.txt entry in OG).

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CameraType {
    #[default]
    FirstPerson,
    ThirdPersonBack,
    ThirdPersonFront,
}

impl CameraType {
    pub const VALUES: [CameraType; 3] = [
        CameraType::FirstPerson,
        CameraType::ThirdPersonBack,
        CameraType::ThirdPersonFront,
    ];

    pub fn is_first_person(self) -> bool {
        matches!(self, CameraType::FirstPerson)
    }

    pub fn is_mirrored(self) -> bool {
        matches!(self, CameraType::ThirdPersonFront)
    }

    /// OG `CameraType.cycle()`.
    pub fn cycle(self) -> Self {
        match self {
            CameraType::FirstPerson => CameraType::ThirdPersonBack,
            CameraType::ThirdPersonBack => CameraType::ThirdPersonFront,
            CameraType::ThirdPersonFront => CameraType::FirstPerson,
        }
    }
}

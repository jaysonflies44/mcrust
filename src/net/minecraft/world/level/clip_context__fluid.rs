//! Port of `net/minecraft/world/level/ClipContext$Fluid` — C7,
//! TESTED_PARTIAL (evidence_c7.py). Predicates: NONE never,
//! SOURCE_ONLY isSource, ANY !isEmpty, WATER is water tag.
//! Starter scope has no fluids: can_pick takes the fluid
//! facts as booleans (is_empty, is_source, is_water).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClipContextFluid {
    None,
    SourceOnly,
    Any,
    Water,
}

impl ClipContextFluid {
    pub fn can_pick(&self, is_empty: bool, is_source: bool, is_water: bool) -> bool {
        match self {
            ClipContextFluid::None => false,
            ClipContextFluid::SourceOnly => is_source,
            ClipContextFluid::Any => !is_empty,
            ClipContextFluid::Water => is_water,
        }
    }
}

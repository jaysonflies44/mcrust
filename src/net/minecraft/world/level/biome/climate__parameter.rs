//! Port of `net/minecraft/world/level/biome/Climate$Parameter` —
//! C3b, TESTED_PARTIAL. Decompiled individually (Vineflower 1.12.0)
//! + bytecode-checked 2026-12-30. Quantised [min, max] interval;
//!   codec deferred (JSON pair parsed in SpawnTargetPoint).

use super::climate::Climate;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Parameter {
    pub min: i64,
    pub max: i64,
}

impl Parameter {
    pub fn new(min: i64, max: i64) -> Parameter {
        Parameter { min, max }
    }

    pub fn point(min: f32) -> Parameter {
        Parameter::span_f32(min, min)
    }

    /// `span(float, float)`.
    pub fn span_f32(min: f32, max: f32) -> Parameter {
        if min > max {
            panic!("min > max: {min} {max}");
        }
        Parameter::new(Climate::quantize_coord(min), Climate::quantize_coord(max))
    }

    /// `span(Parameter, Parameter)`.
    pub fn span_parameters(min: Parameter, max: Parameter) -> Parameter {
        if min.min > max.max {
            panic!("min > max: {min:?} {max:?}");
        }
        Parameter::new(min.min, max.max)
    }

    pub fn distance(&self, target: i64) -> i64 {
        let above = target - self.max + 1;
        let below = self.min - target;
        if above > 0 {
            above
        } else {
            below.max(0)
        }
    }

    /// `span(@Nullable Parameter)`.
    pub fn span(&self, other: Option<Parameter>) -> Parameter {
        match other {
            None => *self,
            Some(other) => Parameter::new(self.min.min(other.min), self.max.max(other.max)),
        }
    }
}

impl std::fmt::Display for Parameter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.min == self.max {
            write!(f, "{}", self.min)
        } else {
            write!(f, "[{}-{}]", self.min, self.max)
        }
    }
}

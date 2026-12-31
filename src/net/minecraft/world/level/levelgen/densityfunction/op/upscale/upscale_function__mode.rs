//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/op/upscale/UpscaleFunction$Mode`
//! — C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mode {
    NearestNeighbor,
    InterpolateLinear,
    InterpolateCosine,
    InterpolateCubic,
    BSplineCubic,
}

impl Mode {
    pub fn values() -> [Mode; 5] {
        [
            Mode::NearestNeighbor,
            Mode::InterpolateLinear,
            Mode::InterpolateCosine,
            Mode::InterpolateCubic,
            Mode::BSplineCubic,
        ]
    }

    pub fn get_serialized_name(&self) -> &'static str {
        match self {
            Mode::NearestNeighbor => "nearest_neighbor",
            Mode::InterpolateLinear => "interpolate_linear",
            Mode::InterpolateCosine => "interpolate_cosine",
            Mode::InterpolateCubic => "interpolate_cubic",
            Mode::BSplineCubic => "b_spline_cubic",
        }
    }

    pub fn by_serialized_name(name: &str) -> Option<Mode> {
        Mode::values()
            .into_iter()
            .find(|m| m.get_serialized_name() == name)
    }

    pub fn samples_before(&self) -> i32 {
        match self {
            Mode::NearestNeighbor | Mode::InterpolateLinear | Mode::InterpolateCosine => 0,
            Mode::InterpolateCubic | Mode::BSplineCubic => 1,
        }
    }

    pub fn samples_after(&self) -> i32 {
        match self {
            Mode::NearestNeighbor => 0,
            Mode::InterpolateLinear | Mode::InterpolateCosine => 1,
            Mode::InterpolateCubic | Mode::BSplineCubic => 2,
        }
    }

    pub fn exact_value_on_vertex(&self) -> bool {
        !matches!(self, Mode::BSplineCubic)
    }

    pub fn sample_count(&self) -> i32 {
        self.samples_before() + 1 + self.samples_after()
    }
}

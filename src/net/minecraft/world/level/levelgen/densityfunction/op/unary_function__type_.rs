//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/op/UnaryFunction$Type`
//! — C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30. The enum's `compileSampler`/`range` dispatch is
//! realised in `UnaryFunction`.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Type {
    Abs,
    Square,
    Cube,
    Sqrt,
    HalfNegative,
    QuarterNegative,
    Reciprocal,
    Negate,
    Squeeze,
    Log,
    Sign,
}

impl Type {
    pub fn values() -> [Type; 11] {
        [
            Type::Abs,
            Type::Square,
            Type::Cube,
            Type::Sqrt,
            Type::HalfNegative,
            Type::QuarterNegative,
            Type::Reciprocal,
            Type::Negate,
            Type::Squeeze,
            Type::Log,
            Type::Sign,
        ]
    }

    pub fn id(&self) -> &'static str {
        match self {
            Type::Abs => "abs",
            Type::Square => "square",
            Type::Cube => "cube",
            Type::Sqrt => "sqrt",
            Type::HalfNegative => "half_negative",
            Type::QuarterNegative => "quarter_negative",
            Type::Reciprocal => "reciprocal",
            Type::Negate => "negate",
            Type::Squeeze => "squeeze",
            Type::Log => "log",
            Type::Sign => "sign",
        }
    }

    pub fn by_id(name: &str) -> Option<Type> {
        Type::values().into_iter().find(|t| t.id() == name)
    }
}

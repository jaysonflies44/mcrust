//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/op/BinaryFunction$Type`
//! — C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30. The enum's `compileSampler` dispatch is realised in
//! `BinaryFunction::compile_sampler`.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Type {
    Add,
    Sub,
    Mul,
    Div,
    Min,
    Max,
}

impl Type {
    pub fn values() -> [Type; 6] {
        [
            Type::Add,
            Type::Sub,
            Type::Mul,
            Type::Div,
            Type::Min,
            Type::Max,
        ]
    }

    pub fn id(&self) -> &'static str {
        match self {
            Type::Add => "add",
            Type::Sub => "sub",
            Type::Mul => "mul",
            Type::Div => "div",
            Type::Min => "min",
            Type::Max => "max",
        }
    }

    pub fn by_id(name: &str) -> Option<Type> {
        Type::values().into_iter().find(|t| t.id() == name)
    }
}

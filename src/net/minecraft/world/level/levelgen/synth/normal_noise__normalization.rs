//! Port of
//! `net/minecraft/world/level/levelgen/synth/NormalNoise$Normalization`
//! — C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30. Codec: either a boolean (true=ENABLED, false=DISABLED)
//! or the string "legacy"; realised in `Parameters::from_json`.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Normalization {
    Disabled,
    Enabled,
    Legacy,
}

impl Normalization {
    pub fn values() -> [Normalization; 3] {
        [
            Normalization::Disabled,
            Normalization::Enabled,
            Normalization::Legacy,
        ]
    }

    pub fn name(&self) -> &'static str {
        match self {
            Normalization::Disabled => "DISABLED",
            Normalization::Enabled => "ENABLED",
            Normalization::Legacy => "LEGACY",
        }
    }
}

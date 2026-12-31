//! Port of `net/minecraft/world/Difficulty` (G1 subset) —
//! TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-31 (tools/evidence_g1.py): PEACEFUL 0, EASY 1,
//! NORMAL 2, HARD 3; display/info lang keys
//! options.difficulty.<key>[.info]. Codecs/stream codec
//! deferred (Phase 12).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Difficulty {
    Peaceful,
    Easy,
    Normal,
    Hard,
}

impl Difficulty {
    pub const VALUES: [Difficulty; 4] = [
        Difficulty::Peaceful,
        Difficulty::Easy,
        Difficulty::Normal,
        Difficulty::Hard,
    ];
    pub fn get_id(&self) -> i32 {
        match self {
            Difficulty::Peaceful => 0,
            Difficulty::Easy => 1,
            Difficulty::Normal => 2,
            Difficulty::Hard => 3,
        }
    }
    pub fn get_serialized_name(&self) -> &'static str {
        match self {
            Difficulty::Peaceful => "peaceful",
            Difficulty::Easy => "easy",
            Difficulty::Normal => "normal",
            Difficulty::Hard => "hard",
        }
    }
    /// OG getDisplayName lang key.
    pub fn display_name_key(&self) -> &'static str {
        match self {
            Difficulty::Peaceful => "options.difficulty.peaceful",
            Difficulty::Easy => "options.difficulty.easy",
            Difficulty::Normal => "options.difficulty.normal",
            Difficulty::Hard => "options.difficulty.hard",
        }
    }
    /// OG getInfo lang key (tooltip; tooltips deferred).
    pub fn info_key(&self) -> &'static str {
        match self {
            Difficulty::Peaceful => "options.difficulty.peaceful.info",
            Difficulty::Easy => "options.difficulty.easy.info",
            Difficulty::Normal => "options.difficulty.normal.info",
            Difficulty::Hard => "options.difficulty.hard.info",
        }
    }
    /// OG byName: null for unknown (CODEC.byName).
    pub fn by_name(name: &str) -> Option<Difficulty> {
        Self::VALUES
            .iter()
            .copied()
            .find(|d| d.get_serialized_name() == name)
    }
    /// Next in Difficulty.values() order, wrapping (cycle
    /// button order in CreateWorldScreen.GameTab).
    pub fn next(&self) -> Difficulty {
        Self::VALUES[(self.get_id() as usize + 1) % Self::VALUES.len()]
    }
}

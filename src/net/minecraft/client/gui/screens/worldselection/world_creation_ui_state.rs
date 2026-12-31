//! Port of `...worldselection.WorldCreationUiState` (G1
//! subset) — TESTED_PARTIAL. Defaults traced: name
//! selectWorld.newWorld ("New World"), gameMode SURVIVAL,
//! difficulty NORMAL, seed "", generateStructures true /
//! bonusChest false (WorldOptions.defaultWithRandomSeed),
//! allowCommands null -> defaults to (gameMode == CREATIVE).
//! SelectedGameMode cycle order in GameTab: SURVIVAL,
//! HARDCORE, CREATIVE (display selectWorld.gameMode.<name>).
//! G1/Jayson: Survival and Creative are selectable and
//! stored (creative abilities/inventory are G5; entering a
//! creative world meanwhile uses survival rules, stated);
//! Hardcore is present in the cycle order but skipped as
//! present-but-disabled until its death/lock rules exist —
//! the cycle button therefore steps Survival <-> Creative
//! and never lands on Hardcore. Preset lists, datapack
//! config, game rules and listeners deferred.

use crate::net::minecraft::world::difficulty::Difficulty;
use crate::net::minecraft::world::level::game_type::GameType;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectedGameMode {
    Survival,
    Hardcore,
    Creative,
    Debug,
}

impl SelectedGameMode {
    /// GameTab cycle values in OG order.
    pub const CYCLE_VALUES: [SelectedGameMode; 3] = [
        SelectedGameMode::Survival,
        SelectedGameMode::Hardcore,
        SelectedGameMode::Creative,
    ];
    pub fn game_type(&self) -> GameType {
        match self {
            SelectedGameMode::Survival | SelectedGameMode::Hardcore => GameType::Survival,
            SelectedGameMode::Creative => GameType::Creative,
            SelectedGameMode::Debug => GameType::Spectator,
        }
    }
    pub fn display_name_key(&self) -> &'static str {
        match self {
            SelectedGameMode::Survival => "selectWorld.gameMode.survival",
            SelectedGameMode::Hardcore => "selectWorld.gameMode.hardcore",
            SelectedGameMode::Creative => "selectWorld.gameMode.creative",
            SelectedGameMode::Debug => "selectWorld.gameMode.spectator",
        }
    }
    pub fn info_key(&self) -> &'static str {
        match self {
            SelectedGameMode::Survival => "selectWorld.gameMode.survival.info",
            SelectedGameMode::Hardcore => "selectWorld.gameMode.hardcore.info",
            SelectedGameMode::Creative => "selectWorld.gameMode.creative.info",
            SelectedGameMode::Debug => "selectWorld.gameMode.spectator.info",
        }
    }
    /// Whether G1 allows landing on this mode. Hardcore is
    /// present-but-disabled (no hardcore death/lock rules).
    pub fn is_selectable(&self) -> bool {
        matches!(
            self,
            SelectedGameMode::Survival | SelectedGameMode::Creative
        )
    }
    /// Next selectable mode in OG cycle order, skipping
    /// Hardcore (present-but-disabled).
    pub fn next_selectable(&self) -> SelectedGameMode {
        let index = Self::CYCLE_VALUES
            .iter()
            .position(|m| m == self)
            .unwrap_or(0);
        for step in 1..=Self::CYCLE_VALUES.len() {
            let candidate = Self::CYCLE_VALUES[(index + step) % Self::CYCLE_VALUES.len()];
            if candidate.is_selectable() {
                return candidate;
            }
        }
        SelectedGameMode::Survival
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct WorldCreationUiState {
    pub name: String,
    pub game_mode: SelectedGameMode,
    pub difficulty: Difficulty,
    /// OG nullable: None = default by game mode.
    pub allow_commands: Option<bool>,
    pub seed: String,
    pub generate_structures: bool,
    pub bonus_chest: bool,
}

impl Default for WorldCreationUiState {
    fn default() -> Self {
        Self::new()
    }
}

impl WorldCreationUiState {
    pub fn new() -> Self {
        Self {
            // DEFAULT_WORLD_NAME resolved from en_us at
            // runtime in OG; the literal default is the
            // en_us value (selectWorld.newWorld).
            name: "New World".to_string(),
            game_mode: SelectedGameMode::Survival,
            difficulty: Difficulty::Normal,
            allow_commands: None,
            seed: String::new(),
            generate_structures: true,
            bonus_chest: false,
        }
    }
    pub fn is_hardcore(&self) -> bool {
        self.game_mode == SelectedGameMode::Hardcore
    }
    /// OG getDifficulty: hardcore forces HARD (unreachable
    /// in G1 since Hardcore is not selectable; kept exact).
    pub fn effective_difficulty(&self) -> Difficulty {
        if self.is_hardcore() {
            Difficulty::Hard
        } else {
            self.difficulty
        }
    }
    /// OG isAllowCommands: hardcore false, else explicit
    /// value, else creative-default-true.
    pub fn effective_allow_commands(&self) -> bool {
        if self.is_hardcore() {
            false
        } else {
            self.allow_commands
                .unwrap_or(self.game_mode == SelectedGameMode::Creative)
        }
    }
    pub fn effective_generate_structures(&self) -> bool {
        self.generate_structures
    }
    pub fn effective_bonus_chest(&self) -> bool {
        !self.is_hardcore() && self.bonus_chest
    }
    pub fn cycle_game_mode(&mut self) {
        self.game_mode = self.game_mode.next_selectable();
    }
    pub fn cycle_difficulty(&mut self) {
        self.difficulty = self.difficulty.next();
    }
}

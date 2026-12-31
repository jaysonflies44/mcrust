//! Port of `net/minecraft/world/level/GameType` — C7,
//! TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30 (tools/evidence_c7.py). Codecs/display components
//! deferred.

use crate::net::minecraft::world::entity::player::abilities::Abilities;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameType {
    Survival,
    Creative,
    Adventure,
    Spectator,
}

impl GameType {
    pub const VALUES: [GameType; 4] = [
        GameType::Survival,
        GameType::Creative,
        GameType::Adventure,
        GameType::Spectator,
    ];
    pub const DEFAULT_MODE: GameType = GameType::Survival;
    pub fn get_id(&self) -> i32 {
        match self {
            GameType::Survival => 0,
            GameType::Creative => 1,
            GameType::Adventure => 2,
            GameType::Spectator => 3,
        }
    }
    pub fn get_name(&self) -> &'static str {
        match self {
            GameType::Survival => "survival",
            GameType::Creative => "creative",
            GameType::Adventure => "adventure",
            GameType::Spectator => "spectator",
        }
    }
    pub fn get_serialized_name(&self) -> &'static str {
        self.get_name()
    }
    /// OG updatePlayerAbilities (flying untouched in creative).
    pub fn update_player_abilities(&self, abilities: &mut Abilities) {
        if *self == GameType::Creative {
            abilities.mayfly = true;
            abilities.instabuild = true;
            abilities.invulnerable = true;
        } else if *self == GameType::Spectator {
            abilities.mayfly = true;
            abilities.instabuild = false;
            abilities.invulnerable = true;
            abilities.flying = true;
        } else {
            abilities.mayfly = false;
            abilities.instabuild = false;
            abilities.invulnerable = false;
            abilities.flying = false;
        }
        abilities.may_build = !self.is_block_placing_restricted();
    }
    pub fn is_block_placing_restricted(&self) -> bool {
        matches!(self, GameType::Adventure | GameType::Spectator)
    }
    pub fn is_creative(&self) -> bool {
        *self == GameType::Creative
    }
    pub fn is_survival(&self) -> bool {
        matches!(self, GameType::Survival | GameType::Adventure)
    }
    pub fn by_id(id: i32) -> GameType {
        Self::VALUES
            .iter()
            .copied()
            .find(|g| g.get_id() == id)
            .unwrap_or(GameType::Survival)
    }
    pub fn by_name(name: &str) -> GameType {
        Self::by_name_or(name, GameType::Survival)
    }
    pub fn by_name_or(name: &str, default: GameType) -> GameType {
        Self::VALUES
            .iter()
            .copied()
            .find(|g| g.get_name() == name)
            .unwrap_or(default)
    }
    pub fn is_valid_id(id: i32) -> bool {
        Self::VALUES.iter().any(|g| g.get_id() == id)
    }
}

//! Port of `net/minecraft/world/level/storage/LevelSummary`
//! (C9+G1 subset) — TESTED_PARTIAL. Ordering traced:
//! lastPlayed descending, then levelId ascending
//! (compareTo). G1 adds the info-line composition
//! (createInfo), primary-action / can* rules and the extra
//! summary fields the select list needs (allowCommands,
//! version name, icon presence). Corrupted summary mirrors
//! CorruptedLevelSummary (listed, not loadable, deletable).
//! Locked / manual-conversion / incompatible / experimental
//! / file-fixing states have no producer in the base slice
//! (single version, no lock enforcement) and are not faked:
//! they stay false/absent, stated in KNOWN_DIFFERENCES.

use std::cmp::Ordering;
use std::path::PathBuf;

use crate::net::minecraft::world::level::game_type::GameType;

pub const PLAY_WORLD_KEY: &str = "selectWorld.select";
pub const UPGRADE_AND_PLAY_WORLD_KEY: &str = "selectWorld.upgrade_and_play";

#[derive(Clone, Debug)]
pub struct LevelSummary {
    pub level_id: String,
    pub level_name: String,
    pub last_played: i64,
    pub game_type: i32,
    pub hardcore: bool,
    pub corrupted: bool,
    pub path: PathBuf,
    /// LevelSettings.allowCommands (info line ", Commands").
    pub allow_commands: bool,
    /// LevelVersion.minecraftVersionName; empty = unknown
    /// (selectWorld.versionUnknown).
    pub version_name: String,
    /// icon.png present in the world folder (world icon
    /// scope: presence recorded; rendering the icon image
    /// is deferred, the unknown-pack placeholder shows).
    pub has_icon: bool,
}

impl LevelSummary {
    pub fn compare(&self, other: &Self) -> Ordering {
        other
            .last_played
            .cmp(&self.last_played)
            .then_with(|| self.level_id.cmp(&other.level_id))
    }
    pub fn game_mode(&self) -> GameType {
        GameType::by_id(self.game_type)
    }
    /// OG primaryActionActive: !isDisabled. In the base a
    /// corrupted summary is the disabled case.
    pub fn primary_action_active(&self) -> bool {
        !self.corrupted
    }
    pub fn primary_action_key(&self) -> &'static str {
        PLAY_WORLD_KEY
    }
    pub fn can_edit(&self) -> bool {
        !self.corrupted
    }
    pub fn can_recreate(&self) -> bool {
        !self.corrupted
    }
    /// OG canDelete is always true, corrupted included.
    pub fn can_delete(&self) -> bool {
        true
    }
    /// OG createInfo as lang-key/literal segments the
    /// renderer resolves: hardcore (gameMode.hardcore) or
    /// gameMode.<name>, then ", Commands" when cheats, then
    /// ", Version: <name|unknown>". Experimental segment
    /// omitted (no producer, stated).
    pub fn info_segments(&self) -> Vec<InfoSegment> {
        let mut segments = Vec::new();
        if self.hardcore {
            segments.push(InfoSegment::Key("gameMode.hardcore"));
        } else {
            segments.push(InfoSegment::Key(match self.game_mode() {
                GameType::Survival => "gameMode.survival",
                GameType::Creative => "gameMode.creative",
                GameType::Adventure => "gameMode.adventure",
                GameType::Spectator => "gameMode.spectator",
            }));
        }
        if self.allow_commands {
            segments.push(InfoSegment::Literal(", ".to_string()));
            segments.push(InfoSegment::Key("selectWorld.commands"));
        }
        segments.push(InfoSegment::Literal(", ".to_string()));
        segments.push(InfoSegment::Key("selectWorld.version"));
        segments.push(InfoSegment::Literal(" ".to_string()));
        if self.version_name.is_empty() {
            segments.push(InfoSegment::Key("selectWorld.versionUnknown"));
        } else {
            segments.push(InfoSegment::Literal(self.version_name.clone()));
        }
        segments
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InfoSegment {
    Key(&'static str),
    Literal(String),
}

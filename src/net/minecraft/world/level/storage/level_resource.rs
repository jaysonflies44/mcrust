//! Port of `net/minecraft/world/level/storage/LevelResource`
//! — C9, TESTED_PARTIAL. Decompiled + bytecode-checked
//! 2026-12-30: exact id strings (note 26.4.1 layout:
//! players/data, players/stats, players/advancements — no
//! top-level playerdata/).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LevelResource(pub &'static str);

pub const PLAYER_ADVANCEMENTS_DIR: LevelResource = LevelResource("players/advancements");
pub const PLAYER_STATS_DIR: LevelResource = LevelResource("players/stats");
pub const PLAYER_DATA_DIR: LevelResource = LevelResource("players/data");
pub const PLAYER_OLD_DATA_DIR: LevelResource = LevelResource("players");
pub const LEVEL_DATA_FILE: LevelResource = LevelResource("level.dat");
pub const OLD_LEVEL_DATA_FILE: LevelResource = LevelResource("level.dat_old");
pub const ICON_FILE: LevelResource = LevelResource("icon.png");
pub const LOCK_FILE: LevelResource = LevelResource("session.lock");
pub const GENERATED_DIR: LevelResource = LevelResource("generated");
pub const DATAPACK_DIR: LevelResource = LevelResource("datapacks");
pub const MAP_RESOURCE_FILE: LevelResource = LevelResource("resourcepacks/resources.zip");
pub const DATA: LevelResource = LevelResource("data");
pub const ROOT: LevelResource = LevelResource(".");

impl LevelResource {
    pub fn id(&self) -> &'static str {
        self.0
    }
}

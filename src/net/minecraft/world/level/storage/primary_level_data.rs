//! Port of `net/minecraft/world/level/storage/PrimaryLevelData` (subset) — C9, TESTED_PARTIAL.
//! Decompiled individually + bytecode-checked 2026-12-30.
//! setTagData field order/names/types traced: ServerBrands,
//! WasModded, Version{Name,Id,Snapshot,Series},
//! version_history, DataVersion (NbtUtils.
//! addCurrentDataVersion), GameType, spawn{dimension,pos
//! int[3],yaw,pitch}, Time (no DayTime), LastPlayed,
//! LevelName, version=19133, allowCommands, initialized,
//! difficulty_settings{difficulty,hardcore,locked}.
//! Seed is NOT here: data/world_gen_settings.dat (SavedData).
//! WorldDataConfiguration fields (enabled_features etc.)
//! deferred; parse defaults traced (Time 0, initialized
//! true, spawn overworld 0,0,0).

use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::nbt::compound_tag::CompoundTag;
use crate::net::minecraft::nbt::list_tag::ListTag;
use crate::net::minecraft::nbt::string_tag::StringTag;
use crate::net::minecraft::nbt::tag::Tag;
use crate::version::{TARGET_VERSION_ID, WORLD_VERSION};

pub const STORAGE_VERSION: i32 = 19133;

#[derive(Clone, Debug)]
pub struct PrimaryLevelData {
    pub level_name: String,
    pub game_type: i32,
    pub difficulty: String,
    pub hardcore: bool,
    pub difficulty_locked: bool,
    pub allow_commands: bool,
    pub initialized: bool,
    pub spawn: BlockPos,
    pub spawn_yaw: f32,
    pub spawn_pitch: f32,
    pub game_time: i64,
    pub last_played: i64,
    pub was_modded: bool,
    pub server_brands: Vec<String>,
    pub version_history: Vec<i32>,
    /// Version.Name (LevelVersion.minecraftVersionName);
    /// empty when absent (summary shows versionUnknown).
    pub version_name: String,
}

impl PrimaryLevelData {
    pub fn new(level_name: String, spawn: BlockPos, last_played: i64) -> Self {
        Self {
            level_name,
            game_type: 0,                     // GameType.SURVIVAL
            difficulty: "normal".to_string(), // Difficulty.NORMAL
            hardcore: false,
            difficulty_locked: false,
            allow_commands: false,
            initialized: false,
            spawn,
            spawn_yaw: 0.0,
            spawn_pitch: 0.0,
            game_time: 0,
            last_played,
            was_modded: false,
            server_brands: vec!["vanilla".to_string()],
            version_history: Vec::new(),
            version_name: TARGET_VERSION_ID.to_string(),
        }
    }

    /// PrimaryLevelData.setTagData subset -> Data compound.
    pub fn set_tag_data(&self) -> CompoundTag {
        let mut tag = CompoundTag::new();
        let mut brands = ListTag::new();
        for brand in &self.server_brands {
            brands.add(Tag::String(StringTag::value_of(brand.clone())));
        }
        tag.put_list("ServerBrands", brands);
        tag.put_boolean("WasModded", self.was_modded);
        let mut version = CompoundTag::new();
        version.put_string(
            "Name",
            if self.version_name.is_empty() {
                TARGET_VERSION_ID
            } else {
                &self.version_name
            },
        );
        version.put_int("Id", WORLD_VERSION as i32);
        version.put_boolean("Snapshot", false);
        version.put_string("Series", "main");
        tag.put_compound("Version", version);
        let mut history = self.version_history.clone();
        if history.last() != Some(&(WORLD_VERSION as i32)) {
            history.push(WORLD_VERSION as i32);
        }
        let mut history_tag = ListTag::new();
        for v in history {
            history_tag.add(Tag::Int(
                crate::net::minecraft::nbt::int_tag::IntTag::value_of(v),
            ));
        }
        tag.put_list("version_history", history_tag);
        // NbtUtils.addCurrentDataVersion
        tag.put_int("DataVersion", WORLD_VERSION as i32);
        tag.put_int("GameType", self.game_type);
        let mut spawn = CompoundTag::new();
        spawn.put_string("dimension", "minecraft:overworld");
        spawn.put_int_array(
            "pos",
            vec![self.spawn.get_x(), self.spawn.get_y(), self.spawn.get_z()],
        );
        spawn.put_float("yaw", self.spawn_yaw);
        spawn.put_float("pitch", self.spawn_pitch);
        tag.put_compound("spawn", spawn);
        tag.put_long("Time", self.game_time);
        tag.put_long("LastPlayed", self.last_played);
        tag.put_string("LevelName", &self.level_name);
        tag.put_int("version", STORAGE_VERSION);
        tag.put_boolean("allowCommands", self.allow_commands);
        tag.put_boolean("initialized", self.initialized);
        let mut difficulty = CompoundTag::new();
        difficulty.put_string("difficulty", &self.difficulty);
        difficulty.put_boolean("hardcore", self.hardcore);
        difficulty.put_boolean("locked", self.difficulty_locked);
        tag.put_compound("difficulty_settings", difficulty);
        tag
    }

    /// Root tag {Data: ...} as LevelStorageAccess.saveDataTag.
    pub fn root_tag(&self) -> CompoundTag {
        let mut root = CompoundTag::new();
        root.put_compound("Data", self.set_tag_data());
        root
    }

    /// PrimaryLevelData.parse subset from the Data compound.
    pub fn parse(data: &CompoundTag) -> Self {
        let spawn_tag = data.get_compound_or_empty("spawn");
        let pos = spawn_tag
            .get_int_array("pos")
            .map(|a| a.to_vec())
            .unwrap_or_default();
        let spawn = if pos.len() == 3 {
            BlockPos::new(pos[0], pos[1], pos[2])
        } else {
            BlockPos::new(0, 0, 0)
        };
        let difficulty = data.get_compound_or_empty("difficulty_settings");
        let brands = data
            .get_list_or_empty("ServerBrands")
            .iter()
            .filter_map(|t| t.as_string().map(|s| s.to_string()))
            .collect();
        let history = data
            .get_list_or_empty("version_history")
            .iter()
            .map(|t| t.as_int().unwrap_or(-1))
            .collect();
        Self {
            level_name: data.get_string_or("LevelName", ""),
            game_type: data.get_int_or("GameType", 0),
            difficulty: difficulty.get_string_or("difficulty", "normal"),
            hardcore: difficulty.get_boolean_or("hardcore", false),
            difficulty_locked: difficulty.get_boolean_or("locked", false),
            allow_commands: data.get_boolean_or("allowCommands", false),
            initialized: data.get_boolean_or("initialized", true),
            spawn,
            spawn_yaw: spawn_tag.get_float_or("yaw", 0.0),
            spawn_pitch: spawn_tag.get_float_or("pitch", 0.0),
            game_time: data.get_long_or("Time", 0),
            last_played: data.get_long_or("LastPlayed", 0),
            was_modded: data.get_boolean_or("WasModded", false),
            server_brands: brands,
            version_history: history,
            version_name: data
                .get_compound_or_empty("Version")
                .get_string_or("Name", ""),
        }
    }
}

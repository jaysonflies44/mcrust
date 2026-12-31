//! Port of `net/minecraft/world/level/storage/LevelStorageSource` (subset) — C9, TESTED_PARTIAL.
//! Decompiled individually + bytecode-checked 2026-12-30:
//! findLevelCandidates keeps directories holding level.dat
//! or level.dat_old; summaries sorted lastPlayed desc /
//! levelId asc; saveLevelData = temp file in world dir +
//! NbtIo.writeCompressed + safeReplaceFile(level.dat, temp,
//! level.dat_old) rotation; getName "Anvil". DirectoryLock
//! is a stated subset: session.lock file written on open,
//! removed on close; no cross-process enforcement claim.
//! G1 adds renameLevel/deleteLevel subsets (below);
//! backup/symlink validation deferred.

use std::path::{Path, PathBuf};

use super::level_resource;
use super::level_summary::LevelSummary;
use super::primary_level_data::PrimaryLevelData;
use crate::net::minecraft::nbt::compound_tag::CompoundTag;
use crate::net::minecraft::nbt::nbt_accounter::NbtAccounter;
use crate::net::minecraft::nbt::nbt_io;

pub struct LevelStorageSource {
    base_dir: PathBuf,
}

impl LevelStorageSource {
    pub fn create_default(base_dir: PathBuf) -> Self {
        Self { base_dir }
    }
    pub fn get_name(&self) -> &'static str {
        "Anvil"
    }
    pub fn base_dir(&self) -> &Path {
        &self.base_dir
    }

    /// findLevelCandidates + loadLevelSummaries subset
    /// (synchronous; OG loads async on background executor).
    pub fn load_level_summaries(&self) -> Result<Vec<LevelSummary>, String> {
        if !self.base_dir.exists() {
            std::fs::create_dir_all(&self.base_dir)
                .map_err(|e| format!("create saves dir {}: {e}", self.base_dir.display()))?;
            return Ok(Vec::new());
        }
        if !self.base_dir.is_dir() {
            return Err(format!(
                "saves path {} is not a directory",
                self.base_dir.display()
            ));
        }
        let mut summaries = Vec::new();
        let entries = std::fs::read_dir(&self.base_dir)
            .map_err(|e| format!("list saves {}: {e}", self.base_dir.display()))?;
        for entry in entries {
            let entry = entry.map_err(|e| format!("list saves: {e}"))?;
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let level_dat = path.join(level_resource::LEVEL_DATA_FILE.id());
            let level_dat_old = path.join(level_resource::OLD_LEVEL_DATA_FILE.id());
            if !level_dat.is_file() && !level_dat_old.is_file() {
                continue;
            }
            let level_id = entry.file_name().to_string_lossy().to_string();
            summaries.push(read_level_summary(level_id, path));
        }
        summaries.sort_by(|a, b| a.compare(b));
        Ok(summaries)
    }

    pub fn level_exists(&self, level_id: &str) -> bool {
        self.base_dir.join(level_id).is_dir()
    }

    /// LevelStorageAccess.renameLevel subset: rewrite
    /// level.dat LevelName (folder id unchanged, OG).
    /// Blank names are refused by EditWorldScreen
    /// (renameButton.active = !isBlank); enforced here too.
    pub fn rename_level(&self, level_id: &str, new_name: &str) -> Result<(), String> {
        validate_level_id(level_id)?;
        if new_name.trim().is_empty() {
            return Err("world name is blank".to_string());
        }
        let world_dir = self.base_dir.join(level_id);
        let mut data = read_level_data(&world_dir)?;
        data.level_name = new_name.to_string();
        save_level_data(&world_dir, &data)
    }

    /// LevelStorageAccess.deleteLevel subset: remove the
    /// whole world folder. Only ever called after the OG
    /// delete ConfirmScreen (menu layer); id validated so
    /// a crafted id cannot escape the saves dir.
    pub fn delete_level(&self, level_id: &str) -> Result<(), String> {
        validate_level_id(level_id)?;
        let world_dir = self.base_dir.join(level_id);
        if !world_dir.is_dir() {
            return Err(format!("world {level_id:?} does not exist"));
        }
        std::fs::remove_dir_all(&world_dir).map_err(|e| format!("delete world {level_id:?}: {e}"))
    }

    /// Unique folder id for a new world name (CreateWorld
    /// flow subset): sanitized, " (n)" suffix on collision.
    pub fn unique_level_id(&self, name: &str) -> String {
        let mut base: String = name
            .trim()
            .chars()
            .map(|c| {
                if c.is_control() || "/\\:*?\"<>|".contains(c) {
                    '_'
                } else {
                    c
                }
            })
            .collect();
        if base.trim().is_empty() {
            base = "New World".to_string();
        }
        if !self.level_exists(&base) {
            return base;
        }
        for n in 1.. {
            let candidate = format!("{base} ({n})");
            if !self.level_exists(&candidate) {
                return candidate;
            }
        }
        unreachable!()
    }
}

fn read_level_summary(level_id: String, path: PathBuf) -> LevelSummary {
    let level_dat = path.join(level_resource::LEVEL_DATA_FILE.id());
    let fallback_mtime = |p: &Path| -> i64 {
        std::fs::metadata(p)
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_millis() as i64)
            .unwrap_or(-1)
    };
    match read_level_data(&path) {
        Ok(data) => LevelSummary {
            level_name: if data.level_name.is_empty() {
                level_id.clone()
            } else {
                data.level_name.clone()
            },
            level_id,
            last_played: data.last_played,
            game_type: data.game_type,
            hardcore: data.hardcore,
            corrupted: false,
            allow_commands: data.allow_commands,
            version_name: data.version_name.clone(),
            has_icon: path.join(level_resource::ICON_FILE.id()).is_file(),
            path,
        },
        Err(_) => {
            let mtime = if level_dat.is_file() {
                fallback_mtime(&level_dat)
            } else {
                fallback_mtime(&path.join(level_resource::OLD_LEVEL_DATA_FILE.id()))
            };
            LevelSummary {
                level_name: level_id.clone(),
                level_id,
                last_played: mtime,
                game_type: 0,
                hardcore: false,
                corrupted: true,
                allow_commands: false,
                version_name: String::new(),
                has_icon: path.join(level_resource::ICON_FILE.id()).is_file(),
                path,
            }
        }
    }
}

/// Read Data compound from level.dat (gzip NBT), falling
/// back to level.dat_old on failure (OG fallback path).
pub fn read_level_data(world_dir: &Path) -> Result<PrimaryLevelData, String> {
    let level_dat = world_dir.join(level_resource::LEVEL_DATA_FILE.id());
    let read_one = |path: &Path| -> Result<PrimaryLevelData, String> {
        let root = nbt_io::read_compressed_path(path, &mut NbtAccounter::unlimited_heap())?;
        let data = root.get_compound_or_empty("Data");
        if data.is_empty() && !root.contains("Data") {
            return Err(format!("{} has no Data compound", path.display()));
        }
        Ok(PrimaryLevelData::parse(&data))
    };
    match read_one(&level_dat) {
        Ok(data) => Ok(data),
        Err(primary) => {
            let old = world_dir.join(level_resource::OLD_LEVEL_DATA_FILE.id());
            if old.is_file() {
                read_one(&old).map_err(|e| {
                    format!("level.dat unreadable ({primary}); level.dat_old also unreadable ({e})")
                })
            } else {
                Err(primary)
            }
        }
    }
}

/// LevelStorageAccess.saveLevelData subset: temp file +
/// writeCompressed + rotate level.dat -> level.dat_old.
pub fn save_level_data(world_dir: &Path, data: &PrimaryLevelData) -> Result<(), String> {
    std::fs::create_dir_all(world_dir)
        .map_err(|e| format!("create world dir {}: {e}", world_dir.display()))?;
    let bytes = nbt_io::write_compressed(&data.root_tag())?;
    let level_dat = world_dir.join(level_resource::LEVEL_DATA_FILE.id());
    let level_dat_old = world_dir.join(level_resource::OLD_LEVEL_DATA_FILE.id());
    safe_replace_file(&level_dat, &bytes, Some(&level_dat_old))
}

/// Util.safeReplaceFile subset: write temp in same dir,
/// rotate current to backup (if given), rename temp into
/// place. Never leaves a half-written target.
pub fn safe_replace_file(target: &Path, bytes: &[u8], backup: Option<&Path>) -> Result<(), String> {
    let dir = target
        .parent()
        .ok_or_else(|| format!("no parent dir for {}", target.display()))?;
    std::fs::create_dir_all(dir).map_err(|e| format!("create {}: {e}", dir.display()))?;
    let tmp = dir.join(format!(
        ".tmp-{}-{}",
        target.file_name().unwrap_or_default().to_string_lossy(),
        std::process::id()
    ));
    std::fs::write(&tmp, bytes).map_err(|e| format!("write temp {}: {e}", tmp.display()))?;
    if let Ok(file) = std::fs::File::open(&tmp) {
        let _ = file.sync_all();
    }
    if let Some(backup) = backup {
        if target.exists() {
            let _ = std::fs::remove_file(backup);
            std::fs::rename(target, backup)
                .map_err(|e| format!("rotate {} to backup: {e}", target.display()))?;
        }
    }
    std::fs::rename(&tmp, target)
        .map_err(|e| format!("move temp into {}: {e}", target.display()))?;
    Ok(())
}

/// Root compound helper for SavedData files.
pub fn saved_data_root(data: CompoundTag) -> CompoundTag {
    let mut root = CompoundTag::new();
    root.put_compound("data", data);
    root.put_int("DataVersion", crate::version::WORLD_VERSION as i32);
    root
}

/// A level id is a single folder name under saves/:
/// non-empty, no separators, not . or ..
pub fn validate_level_id(level_id: &str) -> Result<(), String> {
    if level_id.is_empty()
        || level_id.contains('/')
        || level_id.contains('\\')
        || level_id == "."
        || level_id == ".."
    {
        return Err(format!("invalid world id {level_id:?}"));
    }
    Ok(())
}

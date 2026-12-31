//! C9 save/load orchestration (platform glue over the
//! mirrored storage/NBT/region classes; no new game rules).
//!
//! Layout (OG 26.4.1, evidence tools/evidence_c9.py):
//!   <saves>/<world id>/level.dat (+ level.dat_old)
//!   <saves>/<world id>/data/minecraft/world_gen_settings.dat
//!   <saves>/<world id>/dimensions/minecraft/overworld/region/r.<rx>.<rz>.mca
//!   <saves>/<world id>/players/data/<uuid>.dat (+ _old)
//!   <saves>/<world id>/session.lock
//!   <game dir>/options.txt
//! Chunk payload = SerializableChunkData.write subset with
//! OG palette codec ({palette:[...], data:[longs]}) and
//! 26.4.1 BlockState codec (default state = "minecraft:x"
//! string, otherwise {id, properties:{...}}). Vanilla
//! compatibility claim: container + NBT shapes are OG;
//! content is starter-scope (real G8 biomes, no entities /
//! block entities / structures / ticks beyond empty lists,
//! substituted terrain from C3) — see KNOWN_DIFFERENCES.
//! Load = generate from seed (C3 deterministic) then overlay
//! saved chunks in the initial radius and relight. G7:
//! streaming loads saved chunks per chunk on entry
//! (load_saved_chunk + the world's saved-chunk loader),
//! edited chunks retained on unload are written on save
//! with isLightOn=false and no light arrays (their light
//! data was purged on unload; OG relights such chunks),
//! and untouched saved chunks stay on disk.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use crate::java_compat::md5;
use crate::net::minecraft::client::options::Options;
use crate::net::minecraft::client::player::local_player::LocalPlayer;
use crate::net::minecraft::core::registries::built_in_registries::BuiltInRegistries;
use crate::net::minecraft::nbt::compound_tag::CompoundTag;
use crate::net::minecraft::nbt::list_tag::ListTag;
use crate::net::minecraft::nbt::nbt_accounter::NbtAccounter;
use crate::net::minecraft::nbt::nbt_io;
use crate::net::minecraft::nbt::string_tag::StringTag;
use crate::net::minecraft::nbt::tag::Tag;
use crate::net::minecraft::world::item::item_stack::ItemStack;
use crate::net::minecraft::world::level::biome::biomes;
use crate::net::minecraft::world::level::block::state::block_state::BlockState;
use crate::net::minecraft::world::level::chunk::level_chunk::LevelChunk;
use crate::net::minecraft::world::level::chunk::level_chunk_section::LevelChunkSection;
use crate::net::minecraft::world::level::chunk::paletted_container::PalettedContainer;
use crate::net::minecraft::world::level::chunk::paletted_container_factory::PalettedContainerFactory;
use crate::net::minecraft::world::level::chunk::paletted_container_ro::PackedData;
use crate::net::minecraft::world::level::chunk::storage::region_file::RegionFile;
use crate::net::minecraft::world::level::chunk_pos::ChunkPos;
use crate::net::minecraft::world::level::level_height_accessor::LevelHeightAccessorImpl;
use crate::net::minecraft::world::level::levelgen::heightmap::Types;
use crate::net::minecraft::world::level::storage::level_resource;
use crate::net::minecraft::world::level::storage::level_storage_source::{
    read_level_data, safe_replace_file, save_level_data, saved_data_root,
};
use crate::net::minecraft::world::level::storage::primary_level_data::PrimaryLevelData;
use crate::net::minecraft::world::phys::vec3::Vec3;
use crate::version::WORLD_VERSION;

use super::world::PlayableWorld;

pub const FINAL_HEIGHTMAP_TYPES: [Types; 4] = [
    Types::OceanFloor,
    Types::WorldSurface,
    Types::MotionBlocking,
    Types::MotionBlockingNoLeaves,
];

/// Offline-mode player UUID (Java UUID.nameUUIDFromBytes of
/// "OfflinePlayer:McRust"): singleplayer has no profile
/// service in the base; stated platform choice.
pub fn player_uuid_string() -> String {
    let mut bytes = md5(b"OfflinePlayer:McRust");
    bytes[6] = (bytes[6] & 0x0F) | 0x30; // version 3
    bytes[8] = (bytes[8] & 0x3F) | 0x80; // IETF variant
    format!(
        "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
        bytes[8], bytes[9], bytes[10], bytes[11], bytes[12], bytes[13], bytes[14], bytes[15]
    )
}

fn uuid_int_array() -> Vec<i32> {
    let hex: String = player_uuid_string().chars().filter(|c| *c != '-').collect();
    (0..4)
        .map(|i| u32::from_str_radix(&hex[i * 8..i * 8 + 8], 16).unwrap_or(0) as i32)
        .collect()
}

#[derive(Clone, Debug)]
pub struct PlayerSave {
    pub pos: [f64; 3],
    pub motion: [f64; 3],
    pub yaw: f32,
    pub pitch: f32,
    /// (slot, item identifier, count)
    pub inventory: Vec<(i32, String, i32)>,
    pub selected_slot: i32,
    /// G3 survival fields (OG NBT names in to_tag).
    pub health: f32,
    pub hurt_time: i16,
    pub absorption_amount: f32,
    pub air: i16,
    pub fall_distance: f64,
    pub invulnerable_time: i32,
    /// G10 OG Entity remainingFireTicks ("Fire" short).
    pub fire: i16,
    pub food_level: i32,
    pub food_tick_timer: i32,
    pub food_saturation_level: f32,
    pub food_exhaustion_level: f32,
    pub xp_progress: f32,
    pub xp_level: i32,
    pub xp_total: i32,
    pub xp_seed: i32,
    pub score: i32,
    /// G5 OG Player abilities compound (Abilities$Packed
    /// codec fields) + ServerPlayer playerGameType.
    pub abilities: crate::net::minecraft::world::entity::player::abilities__packed::Packed,
    pub player_game_type: Option<i32>,
}

impl PlayerSave {
    pub fn from_player(player: &LocalPlayer, registries: &BuiltInRegistries) -> Self {
        let e = &player.living.entity;
        let mut inventory = Vec::new();
        for slot in 0..player.inventory.get_container_size() {
            let stack = player.inventory.get_item(slot);
            if stack.is_empty() {
                continue;
            }
            if let Some(id) = registries.item.get_key_by_id(stack.get_item_id()) {
                inventory.push((slot as i32, id.to_string(), stack.get_count()));
            }
        }
        Self {
            pos: [e.position.x, e.position.y, e.position.z],
            motion: [e.delta_movement.x, e.delta_movement.y, e.delta_movement.z],
            yaw: e.y_rot,
            pitch: e.x_rot,
            inventory,
            selected_slot: player.inventory.get_selected_slot() as i32,
            health: player.living.get_health(),
            hurt_time: player.living.hurt_time as i16,
            absorption_amount: player.living.get_absorption_amount(),
            air: e.air_supply as i16,
            fall_distance: e.fall_distance,
            invulnerable_time: e.invulnerable_time,
            fire: e.remaining_fire_ticks as i16,
            food_level: player.food_data.get_food_level(),
            food_tick_timer: player.food_data.get_tick_timer(),
            food_saturation_level: player.food_data.get_saturation_level(),
            food_exhaustion_level: player.food_data.get_exhaustion_level(),
            xp_progress: player.experience_progress,
            xp_level: player.experience_level,
            xp_total: player.total_experience,
            xp_seed: player.enchantment_seed,
            score: player.score,
            abilities: player.abilities.pack(),
            player_game_type: Some(player.game_type.get_id()),
        }
    }

    /// Player.saveWithoutId subset: Pos/Motion double lists,
    /// Rotation float list, Inventory ItemStackWithSlot list
    /// ({Slot byte, id string, count int}), SelectedItemSlot.
    pub fn to_tag(&self) -> CompoundTag {
        let mut tag = CompoundTag::new();
        let doubles = |v: [f64; 3]| {
            let mut list = ListTag::new();
            for d in v {
                list.add(Tag::Double(
                    crate::net::minecraft::nbt::double_tag::DoubleTag::value_of(d),
                ));
            }
            list
        };
        tag.put_list("Pos", doubles(self.pos));
        tag.put_list("Motion", doubles(self.motion));
        let mut rotation = ListTag::new();
        rotation.add(Tag::Float(
            crate::net::minecraft::nbt::float_tag::FloatTag::value_of(self.yaw),
        ));
        rotation.add(Tag::Float(
            crate::net::minecraft::nbt::float_tag::FloatTag::value_of(self.pitch),
        ));
        tag.put_list("Rotation", rotation);
        let mut inventory = ListTag::new();
        for (slot, id, count) in &self.inventory {
            let mut entry = CompoundTag::new();
            entry.put_byte("Slot", *slot as i8);
            entry.put_string("id", id);
            entry.put_int("count", *count);
            inventory.add(Tag::Compound(entry));
        }
        tag.put_list("Inventory", inventory);
        tag.put_int("SelectedItemSlot", self.selected_slot);
        // G3 OG field names/types: Entity (fall_distance
        // double, Air short, invulnerable_time int only when
        // > 0), LivingEntity (Health float, HurtTime short,
        // AbsorptionAmount float), Player (XpP float,
        // XpLevel/XpTotal/XpSeed/Score ints), FoodData
        // (foodLevel/foodTickTimer ints, foodSaturationLevel/
        // foodExhaustionLevel floats).
        tag.put_double("fall_distance", self.fall_distance);
        tag.put_short("Air", self.air);
        // G10 Entity.save: Fire short (remainingFireTicks).
        tag.put_short("Fire", self.fire);
        if self.invulnerable_time > 0 {
            tag.put_int("invulnerable_time", self.invulnerable_time);
        }
        tag.put_float("Health", self.health);
        tag.put_short("HurtTime", self.hurt_time);
        tag.put_float("AbsorptionAmount", self.absorption_amount);
        tag.put_float("XpP", self.xp_progress);
        tag.put_int("XpLevel", self.xp_level);
        tag.put_int("XpTotal", self.xp_total);
        tag.put_int("XpSeed", self.xp_seed);
        tag.put_int("Score", self.score);
        tag.put_int("foodLevel", self.food_level);
        tag.put_int("foodTickTimer", self.food_tick_timer);
        tag.put_float("foodSaturationLevel", self.food_saturation_level);
        tag.put_float("foodExhaustionLevel", self.food_exhaustion_level);
        // G5 abilities compound (Packed.CODEC field
        // names/defaults) + playerGameType int.
        let mut abilities = CompoundTag::new();
        abilities.put_boolean("invulnerable", self.abilities.invulnerable);
        abilities.put_boolean("flying", self.abilities.flying);
        abilities.put_boolean("mayfly", self.abilities.may_fly);
        abilities.put_boolean("instabuild", self.abilities.instabuild);
        abilities.put_boolean("mayBuild", self.abilities.may_build);
        abilities.put_float("flySpeed", self.abilities.flying_speed);
        abilities.put_float("walkSpeed", self.abilities.walking_speed);
        tag.put_compound("abilities", abilities);
        if let Some(game_type) = self.player_game_type {
            tag.put_int("playerGameType", game_type);
        }
        tag.put_int("DataVersion", WORLD_VERSION as i32);
        tag.put_int_array("UUID", uuid_int_array());
        tag
    }

    pub fn from_tag(tag: &CompoundTag) -> Self {
        let read_doubles = |name: &str| -> [f64; 3] {
            let list = tag.get_list_or_empty(name);
            let mut out = [0.0; 3];
            for (i, slot) in out.iter_mut().enumerate() {
                *slot = list.get(i).and_then(|t| t.as_double()).unwrap_or(0.0);
            }
            out
        };
        let rotation = tag.get_list_or_empty("Rotation");
        let mut inventory = Vec::new();
        for entry in tag.get_list_or_empty("Inventory").iter() {
            if let Some(compound) = entry.as_compound() {
                inventory.push((
                    compound.get_byte_or("Slot", 0) as i32,
                    compound.get_string_or("id", ""),
                    compound.get_int_or("count", 1),
                ));
            }
        }
        Self {
            pos: read_doubles("Pos"),
            motion: read_doubles("Motion"),
            yaw: rotation.get(0).and_then(|t| t.as_float()).unwrap_or(0.0),
            pitch: rotation.get(1).and_then(|t| t.as_float()).unwrap_or(0.0),
            inventory,
            selected_slot: tag.get_int_or("SelectedItemSlot", 0),
            // OG read defaults: Health maxHealth (20),
            // Air maxAirSupply (300), food 20/0/5.0/0.0.
            health: tag.get_float_or("Health", 20.0),
            hurt_time: tag.get_short_or("HurtTime", 0),
            absorption_amount: tag.get_float_or("AbsorptionAmount", 0.0),
            air: tag.get_short_or("Air", 300),
            fall_distance: tag.get_double_or("fall_distance", 0.0),
            invulnerable_time: tag.get_int_or("invulnerable_time", 0),
            fire: tag.get_short_or("Fire", 0),
            food_level: tag.get_int_or("foodLevel", 20),
            food_tick_timer: tag.get_int_or("foodTickTimer", 0),
            food_saturation_level: tag.get_float_or("foodSaturationLevel", 5.0),
            food_exhaustion_level: tag.get_float_or("foodExhaustionLevel", 0.0),
            xp_progress: tag.get_float_or("XpP", 0.0),
            xp_level: tag.get_int_or("XpLevel", 0),
            xp_total: tag.get_int_or("XpTotal", 0),
            xp_seed: tag.get_int_or("XpSeed", 0),
            score: tag.get_int_or("Score", 0),
            // OG Packed defaults when fields absent.
            abilities: {
                let a = tag.get_compound_or_empty("abilities");
                crate::net::minecraft::world::entity::player::abilities__packed::Packed {
                    invulnerable: a.get_boolean_or("invulnerable", false),
                    flying: a.get_boolean_or("flying", false),
                    may_fly: a.get_boolean_or("mayfly", false),
                    instabuild: a.get_boolean_or("instabuild", false),
                    may_build: a.get_boolean_or("mayBuild", true),
                    flying_speed: a.get_float_or("flySpeed", 0.05),
                    walking_speed: a.get_float_or("walkSpeed", 0.1),
                }
            },
            player_game_type: {
                let id = tag.get_int_or("playerGameType", -1);
                if id >= 0 {
                    Some(id)
                } else {
                    None
                }
            },
        }
    }

    pub fn apply(&self, player: &mut LocalPlayer, registries: &BuiltInRegistries) {
        let e = &mut player.living.entity;
        e.set_pos(Vec3::new(self.pos[0], self.pos[1], self.pos[2]));
        e.position_o = e.position;
        e.set_delta_movement(Vec3::new(self.motion[0], self.motion[1], self.motion[2]));
        e.set_rotation(self.yaw, self.pitch);
        e.y_rot_o = self.yaw;
        e.x_rot_o = self.pitch;
        for slot in 0..player.inventory.get_container_size() {
            player.inventory.set_item(slot, ItemStack::EMPTY);
        }
        for (slot, id, count) in &self.inventory {
            if *slot < 0 || *slot as usize >= player.inventory.get_container_size() {
                continue;
            }
            let name = id.strip_prefix("minecraft:").unwrap_or(id);
            if let Some(item) = registries.item_by_name(name) {
                player
                    .inventory
                    .set_item(*slot as usize, ItemStack::new(item.registry_id(), *count));
            }
        }
        if (0..9).contains(&self.selected_slot) {
            player
                .inventory
                .set_selected_slot(self.selected_slot as usize);
        }
        // G3 survival restore.
        player.living.set_health(self.health);
        player.living.hurt_time = self.hurt_time as i32;
        player.living.hurt_duration = self.hurt_time as i32;
        player.living.absorption_amount = self.absorption_amount;
        player.living.dead = self.health <= 0.0;
        player.death_message_key = if self.health <= 0.0 {
            Some(crate::net::minecraft::world::entity::player::player::DEATH_MESSAGE_GENERIC)
        } else {
            None
        };
        player.living.entity.air_supply = self.air as i32;
        player.living.entity.fall_distance = self.fall_distance;
        player.living.entity.invulnerable_time = self.invulnerable_time;
        player.living.entity.remaining_fire_ticks = self.fire as i32;
        player.food_data.restore(
            self.food_level,
            self.food_tick_timer,
            self.food_saturation_level,
            self.food_exhaustion_level,
        );
        player.experience_progress = self.xp_progress;
        player.experience_level = self.xp_level;
        player.total_experience = self.xp_total;
        player.enchantment_seed = self.xp_seed;
        player.score = self.score;
        // G5: gamemode first (updatePlayerAbilities),
        // then saved abilities exact (flying persists).
        if let Some(game_type) = self.player_game_type {
            player.set_game_type(
                crate::net::minecraft::world::level::game_type::GameType::by_id(game_type),
            );
            player.has_saved_game_type = true;
        }
        player.abilities.apply(self.abilities);
        player.living.flying = player.abilities.flying;
    }
}

#[derive(Clone, Debug)]
pub struct WorldMeta {
    pub level: PrimaryLevelData,
    pub seed: i64,
    pub gen: WorldGenSettings,
}

/// WorldOptions subset persisted in world_gen_settings.dat
/// (G1): seed + generate_structures (default true) +
/// bonus_chest (default false), OG codec field names and
/// defaults (WorldOptions.CODEC). Structures/bonus chest
/// generation itself is absent; values round-trip honestly.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorldGenSettings {
    pub seed: i64,
    pub generate_structures: bool,
    pub bonus_chest: bool,
}

impl WorldGenSettings {
    pub fn new(seed: i64) -> Self {
        Self {
            seed,
            generate_structures: true,
            bonus_chest: false,
        }
    }
}

fn world_gen_settings_tag(gen: WorldGenSettings) -> CompoundTag {
    // SavedData root {data:{seed,generate_structures,
    // bonus_chest,dimensions:{}}, DataVersion}. Dimensions
    // map empty: biome/dimension registries not ported;
    // stated deviation (OG writes level stems).
    let mut data = CompoundTag::new();
    data.put_long("seed", gen.seed);
    data.put_boolean("generate_structures", gen.generate_structures);
    data.put_boolean("bonus_chest", gen.bonus_chest);
    data.put_compound("dimensions", CompoundTag::new());
    saved_data_root(data)
}

pub fn read_world_gen_settings(world_dir: &Path) -> Result<WorldGenSettings, String> {
    let file = world_dir
        .join(level_resource::DATA.id())
        .join("minecraft")
        .join("world_gen_settings.dat");
    let root = nbt_io::read_compressed_path(&file, &mut NbtAccounter::unlimited_heap())
        .map_err(|e| format!("world seed unreadable: {e}"))?;
    let data = root.get_compound_or_empty("data");
    if !data.contains("seed") {
        return Err("world_gen_settings.dat has no seed".to_string());
    }
    Ok(WorldGenSettings {
        seed: data.get_long_or("seed", 0),
        generate_structures: data.get_boolean_or("generate_structures", true),
        bonus_chest: data.get_boolean_or("bonus_chest", false),
    })
}

/// Write only world_gen_settings.dat (settings round-trip
/// tests and create flow share this path).
pub fn write_world_gen_settings(world_dir: &Path, gen: WorldGenSettings) -> Result<(), String> {
    let dir = world_dir.join(level_resource::DATA.id()).join("minecraft");
    std::fs::create_dir_all(&dir).map_err(|e| format!("create data dir: {e}"))?;
    let bytes = nbt_io::write_compressed(&world_gen_settings_tag(gen))?;
    safe_replace_file(&dir.join("world_gen_settings.dat"), &bytes, None)
}

pub fn read_world_meta(world_dir: &Path) -> Result<WorldMeta, String> {
    let gen = read_world_gen_settings(world_dir)?;
    Ok(WorldMeta {
        level: read_level_data(world_dir)?,
        seed: gen.seed,
        gen,
    })
}

fn region_dir(world_dir: &Path) -> PathBuf {
    // DimensionType.getStorageFolder: dimensions/<ns>/<path>,
    // no overworld special case in 26.4.1.
    world_dir
        .join("dimensions")
        .join("minecraft")
        .join("overworld")
        .join("region")
}

fn region_path(world_dir: &Path, pos: ChunkPos) -> PathBuf {
    region_dir(world_dir).join(format!(
        "r.{}.{}.mca",
        pos.get_region_x(),
        pos.get_region_z()
    ))
}

/// BlockState codec (26.4.1): default state -> identifier
/// string; otherwise {id, properties:{name:value}}.
pub fn block_state_tag(state: &BlockState, registries: &BuiltInRegistries) -> Tag {
    let block = registries
        .block
        .by_id_value(state.get_block_id())
        .expect("starter block id");
    let id = registries
        .block
        .get_key_by_id(state.get_block_id())
        .map(|k| k.to_string())
        .unwrap_or_else(|| "minecraft:air".to_string());
    if state.state_index() == block.default_block_state().state_index() {
        return Tag::String(StringTag::value_of(id));
    }
    let mut properties = CompoundTag::new();
    for (property, value) in block
        .get_state_definition()
        .get_properties()
        .iter()
        .zip(state.values().iter())
    {
        properties.put_string(property.get_name(), &value.serialized_name());
    }
    let mut compound = CompoundTag::new();
    compound.put_string("id", &id);
    compound.put_compound("properties", properties);
    Tag::Compound(compound)
}

pub fn block_state_from_tag(
    tag: &Tag,
    registries: &BuiltInRegistries,
) -> Result<BlockState, String> {
    let (id, properties) = match tag {
        Tag::String(s) => (s.value.clone(), None),
        Tag::Compound(c) => (
            c.get_string_or("id", ""),
            Some(c.get_compound_or_empty("properties")),
        ),
        other => {
            return Err(format!(
                "palette entry is not a block state (id {})",
                other.get_id()
            ))
        }
    };
    let name = id.strip_prefix("minecraft:").unwrap_or(&id);
    let block = registries
        .block_by_name(name)
        .ok_or_else(|| format!("unknown or non-starter block in save: {id}"))?;
    let mut state = block.default_block_state();
    if let Some(properties) = properties {
        for (key, value) in properties.entries() {
            let Some(value_name) = value.as_string() else {
                continue;
            };
            let definition = block.get_state_definition();
            let Some(property) = definition.get_property(key) else {
                continue;
            };
            if let Some(parsed) = property.get_value(value_name) {
                let mut values = state.values().to_vec();
                if let Some(index) = definition.property_index(key) {
                    values[index] = parsed;
                    if let Some(state_index) = definition.index_of_values(&values) {
                        state = block.state_at(state_index);
                    }
                }
            }
        }
    }
    Ok(state)
}

/// SerializableChunkData.write subset for one loaded chunk.
pub fn chunk_to_tag(
    world: &PlayableWorld,
    pos: ChunkPos,
    game_time: i64,
) -> Result<CompoundTag, String> {
    let chunk = world
        .chunks
        .chunks
        .get(&pos)
        .ok_or_else(|| format!("chunk {},{} not loaded", pos.x(), pos.z()))?;
    chunk_to_tag_inner(world, pos, chunk, game_time, true)
}

/// G7: retained edited chunk (unloaded): no light arrays,
/// isLightOn=false.
pub fn retained_chunk_to_tag(
    world: &PlayableWorld,
    pos: ChunkPos,
    game_time: i64,
) -> Result<CompoundTag, String> {
    let chunk = world
        .retained_edited_chunks()
        .get(&pos)
        .ok_or_else(|| format!("chunk {},{} not retained", pos.x(), pos.z()))?;
    chunk_to_tag_inner(world, pos, chunk, game_time, false)
}

fn chunk_to_tag_inner(
    world: &PlayableWorld,
    pos: ChunkPos,
    chunk: &LevelChunk,
    game_time: i64,
    include_light: bool,
) -> Result<CompoundTag, String> {
    let factory = PalettedContainerFactory::create(&world.registries, 68, 1);
    let mut tag = CompoundTag::new();
    tag.put_int("DataVersion", WORLD_VERSION as i32);
    tag.put_int("xPos", pos.x());
    tag.put_int("yPos", chunk.access().get_min_section_y());
    tag.put_int("zPos", pos.z());
    tag.put_long("LastUpdate", game_time);
    tag.put_long("InhabitedTime", chunk.access().get_inhabited_time());
    tag.put_string("status", "minecraft:full");
    let mut sections = ListTag::new();
    for (index, section) in chunk.access().get_sections().iter().enumerate() {
        let section_y = chunk
            .access()
            .get_section_y_from_section_index(index as i32);
        let mut section_tag = CompoundTag::new();
        let packed = section.get_states().pack(factory.block_states_strategy());
        let mut block_states = CompoundTag::new();
        let mut palette = ListTag::new();
        for state in &packed.palette_entries {
            palette.add(block_state_tag(state, &world.registries));
        }
        block_states.put_list("palette", palette);
        if let Some(data) = &packed.storage {
            block_states.put_long_array("data", data.clone());
        }
        section_tag.put_compound("block_states", block_states);
        // G8: real section biome palette + packed data.
        let packed_biomes = section.get_biomes().pack(factory.biome_strategy());
        let mut biomes_tag = CompoundTag::new();
        let mut biome_palette = ListTag::new();
        for biome_id in &packed_biomes.palette_entries {
            let name = biomes::identifier_of(*biome_id)
                .ok_or_else(|| format!("unknown biome id {biome_id}"))?;
            biome_palette.add(Tag::String(StringTag::value_of(name)));
        }
        biomes_tag.put_list("palette", biome_palette);
        if let Some(data) = &packed_biomes.storage {
            biomes_tag.put_long_array("data", data.clone());
        }
        section_tag.put_compound("biomes", biomes_tag);
        // Light: written from the C4 engine when present
        // (loaded chunks only; retained chunks omit it).
        let section_pos = crate::net::minecraft::core::section_pos::SectionPos::of_xyz(
            pos.x(),
            section_y,
            pos.z(),
        );
        use crate::net::minecraft::world::level::light_layer::LightLayer;
        if include_light {
            if let Some(mut layer) = world
                .engine
                .get_layer_listener(LightLayer::Block)
                .get_data_layer_data(section_pos)
            {
                section_tag.put_byte_array(
                    "BlockLight",
                    layer.get_data().iter().map(|b| *b as i8).collect(),
                );
            }
            if let Some(mut layer) = world
                .engine
                .get_layer_listener(LightLayer::Sky)
                .get_data_layer_data(section_pos)
            {
                section_tag.put_byte_array(
                    "SkyLight",
                    layer.get_data().iter().map(|b| *b as i8).collect(),
                );
            }
        }
        section_tag.put_byte("Y", section_y as i8);
        sections.add(Tag::Compound(section_tag));
    }
    tag.put_list("sections", sections);
    tag.put_boolean("isLightOn", include_light);
    tag.put_list("block_entities", ListTag::new());
    tag.put_list("block_ticks", ListTag::new());
    tag.put_list("fluid_ticks", ListTag::new());
    tag.put_list("PostProcessing", ListTag::new());
    let mut heightmaps = CompoundTag::new();
    for heightmap_type in FINAL_HEIGHTMAP_TYPES {
        if let Some(heightmap) = chunk.access().heightmap_ref(heightmap_type) {
            heightmaps.put_long_array(
                heightmap_type.get_serialization_key(),
                heightmap.get_raw_data().to_vec(),
            );
        }
    }
    tag.put_compound("Heightmaps", heightmaps);
    let mut structures = CompoundTag::new();
    structures.put_compound("starts", CompoundTag::new());
    structures.put_compound("References", CompoundTag::new());
    tag.put_compound("structures", structures);
    Ok(tag)
}

/// Rebuild a LevelChunk from a saved chunk tag. Unknown /
/// non-starter palette blocks are a clear error, never a
/// silent substitution.
pub fn chunk_from_tag(
    tag: &CompoundTag,
    registries: &Rc<BuiltInRegistries>,
    accessor: LevelHeightAccessorImpl,
) -> Result<LevelChunk, String> {
    let pos = ChunkPos::new(tag.get_int_or("xPos", 0), tag.get_int_or("zPos", 0));
    let factory = PalettedContainerFactory::create(registries, 68, 1);
    let mut chunk = LevelChunk::new(pos, accessor, &factory);
    for section_entry in tag.get_list_or_empty("sections").iter() {
        let Some(section_tag) = section_entry.as_compound() else {
            continue;
        };
        let section_y = section_tag.get_byte_or("Y", 0) as i32;
        let section_index = chunk.access().get_section_index_from_section_y(section_y);
        if section_index < 0 || section_index as usize >= chunk.access().get_sections().len() {
            continue;
        }
        let block_states = section_tag.get_compound_or_empty("block_states");
        let mut palette_entries = Vec::new();
        for entry in block_states.get_list_or_empty("palette").iter() {
            palette_entries.push(block_state_from_tag(entry, registries)?);
        }
        if palette_entries.is_empty() {
            continue;
        }
        let storage = block_states.get_long_array("data").map(|d| d.to_vec());
        let packed = PackedData::new(palette_entries, storage, -1);
        let states = PalettedContainer::unpack(factory.block_states_strategy().clone(), &packed)?;
        // G8: real biome palette; pre-G8 saves carry a single
        // minecraft:plains palette with no data (unpacks as
        // uniform plains, exactly what they stored).
        let biomes_tag = section_tag.get_compound_or_empty("biomes");
        let mut biome_palette_entries = Vec::new();
        for entry in biomes_tag.get_list_or_empty("palette").iter() {
            let name = entry
                .as_string()
                .ok_or("biome palette entry not a string")?;
            let biome_id =
                biomes::id_of(name).ok_or_else(|| format!("unknown biome in save: {name}"))?;
            biome_palette_entries.push(biome_id);
        }
        let biomes = if biome_palette_entries.is_empty() {
            factory.create_for_biomes()
        } else {
            let biome_storage = biomes_tag.get_long_array("data").map(|d| d.to_vec());
            let packed_biomes = PackedData::new(biome_palette_entries, biome_storage, -1);
            PalettedContainer::unpack(factory.biome_strategy().clone(), &packed_biomes)?
        };
        let mut section = LevelChunkSection::new(states, biomes);
        section.recalc_block_counts();
        *chunk.access_mut().get_section_mut(section_index) = section;
    }
    let heightmaps = tag.get_compound_or_empty("Heightmaps");
    for heightmap_type in FINAL_HEIGHTMAP_TYPES {
        if let Some(data) = heightmaps.get_long_array(heightmap_type.get_serialization_key()) {
            chunk.set_heightmap(heightmap_type, data);
        }
    }
    chunk
        .access_mut()
        .set_inhabited_time(tag.get_long_or("InhabitedTime", 0));
    // Pre-0.17 migration: worlds generated before the
    // SimpleBlockFeature.canSurvive fix carry short_grass
    // floating in air / over water in saved chunks.
    // OG would only pop unsupported vegetation on a
    // neighbour update; McRust removes it on load so
    // existing worlds heal (stated migration, count
    // returned by the helper for tests/logging).
    sanitize_unsupported_vegetation(&mut chunk, registries);
    Ok(chunk)
}

/// Remove vegetation that cannot survive where it sits
/// (OG VegetationBlock.mayPlaceOn = below in
/// #supports_vegetation, starter members dirt/
/// grass_block/coarse_dirt; MushroomBlock.canSurvive =
/// solid-render block below). Returns blocks removed.
/// Only the saved-chunk load path calls this; freshly
/// generated chunks already place with canSurvive.
pub fn sanitize_unsupported_vegetation(
    chunk: &mut LevelChunk,
    registries: &Rc<BuiltInRegistries>,
) -> usize {
    use crate::net::minecraft::core::block_pos::BlockPos;
    use crate::net::minecraft::world::level::block::blocks;
    let air = registries
        .block
        .by_id_value(blocks::AIR)
        .expect("air registered")
        .default_block_state();
    let pos = chunk.get_pos();
    let (min_x, min_z) = (pos.get_min_block_x(), pos.get_min_block_z());
    let mut removed = 0usize;
    for x in min_x..min_x + 16 {
        for z in min_z..min_z + 16 {
            for y in -63..320 {
                let id = chunk.get_block_state_xyz(x, y, z).get_block_id();
                let unsupported = match id {
                    blocks::SHORT_GRASS | blocks::RED_SHRUB => !matches!(
                        chunk.get_block_state_xyz(x, y - 1, z).get_block_id(),
                        blocks::DIRT | blocks::GRASS_BLOCK | blocks::COARSE_DIRT
                    ),
                    blocks::BROWN_MUSHROOM => {
                        !chunk.get_block_state_xyz(x, y - 1, z).is_solid_render()
                    }
                    _ => false,
                };
                if unsupported {
                    chunk.set_block_state(BlockPos::new(x, y, z), air.clone(), 0);
                    removed += 1;
                }
            }
        }
    }
    removed
}

/// Save the whole playable world + player + level data.
/// Every file write is atomic (temp+rename; level/player
/// rotate _old). Returns bytes written to region files.
pub fn save_world(
    world_dir: &Path,
    level: &PrimaryLevelData,
    seed: i64,
    world: &PlayableWorld,
    player: &LocalPlayer,
    game_time: i64,
) -> Result<u64, String> {
    save_world_with_settings(
        world_dir,
        level,
        WorldGenSettings::new(seed),
        world,
        player,
        game_time,
    )
}

/// save_world with explicit WorldOptions subset (G1 create
/// settings). Level game type / difficulty / allowCommands
/// ride in `level` (PrimaryLevelData) as OG level.dat.
#[allow(clippy::too_many_arguments)]
pub fn save_world_with_settings(
    world_dir: &Path,
    level: &PrimaryLevelData,
    gen: WorldGenSettings,
    world: &PlayableWorld,
    player: &LocalPlayer,
    game_time: i64,
) -> Result<u64, String> {
    std::fs::create_dir_all(region_dir(world_dir))
        .map_err(|e| format!("create region dir: {e}"))?;
    std::fs::create_dir_all(world_dir.join(level_resource::DATA.id()).join("minecraft"))
        .map_err(|e| format!("create data dir: {e}"))?;
    std::fs::create_dir_all(world_dir.join(level_resource::PLAYER_DATA_DIR.id()))
        .map_err(|e| format!("create player data dir: {e}"))?;

    // Chunks grouped by region file: loaded plus G7
    // retained edited (unloaded) chunks.
    let mut by_region: HashMap<PathBuf, Vec<ChunkPos>> = HashMap::new();
    for pos in world
        .chunks
        .chunks
        .keys()
        .chain(world.retained_edited_chunks().keys())
    {
        by_region
            .entry(region_path(world_dir, *pos))
            .or_default()
            .push(*pos);
    }
    let mut region_bytes = 0u64;
    for (path, positions) in by_region {
        let mut region = RegionFile::open(&path, &region_dir(world_dir), true)?;
        for pos in positions {
            let tag = if world.has_chunk(pos) {
                chunk_to_tag(world, pos, game_time)?
            } else {
                retained_chunk_to_tag(world, pos, game_time)?
            };
            let bytes = nbt_io::write(&tag)?;
            region.write_chunk(pos, &bytes)?;
        }
        region.close()?;
        region_bytes += std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
    }

    // Seed (SavedData) + level.dat + player data.
    let settings_bytes = nbt_io::write_compressed(&world_gen_settings_tag(gen))?;
    safe_replace_file(
        &world_dir
            .join(level_resource::DATA.id())
            .join("minecraft")
            .join("world_gen_settings.dat"),
        &settings_bytes,
        None,
    )?;
    save_level_data(world_dir, level)?;
    let player_save = PlayerSave::from_player(player, &world.registries);
    let player_bytes = nbt_io::write_compressed(&player_save.to_tag())?;
    let player_file = world_dir
        .join(level_resource::PLAYER_DATA_DIR.id())
        .join(format!("{}.dat", player_uuid_string()));
    let player_old = world_dir
        .join(level_resource::PLAYER_DATA_DIR.id())
        .join(format!("{}.dat_old", player_uuid_string()));
    safe_replace_file(&player_file, &player_bytes, Some(&player_old))?;
    Ok(region_bytes)
}

/// G7 streaming: load one saved chunk from its region
/// file, if present. Corrupt records error clearly.
pub fn load_saved_chunk(
    world_dir: &Path,
    pos: ChunkPos,
    registries: &Rc<BuiltInRegistries>,
    accessor: LevelHeightAccessorImpl,
) -> Result<Option<LevelChunk>, String> {
    let path = region_path(world_dir, pos);
    if !path.is_file() {
        return Ok(None);
    }
    let mut region = RegionFile::open(&path, &region_dir(world_dir), false)?;
    let Some(bytes) = region.read_chunk(pos)? else {
        return Ok(None);
    };
    let tag = nbt_io::read(&bytes, &mut NbtAccounter::uncompressed_quota())
        .map_err(|e| format!("saved chunk {},{} unreadable: {e}", pos.x(), pos.z()))?;
    Ok(Some(chunk_from_tag(&tag, registries, accessor)?))
}

/// Install the per-chunk saved loader used by streaming.
pub fn install_saved_chunk_loader(world: &mut PlayableWorld, world_dir: &Path) {
    let dir = world_dir.to_path_buf();
    world.set_saved_chunk_loader(Box::new(move |pos, registries, accessor| {
        load_saved_chunk(&dir, pos, registries, accessor)
    }));
}

/// Overlay saved chunks onto a freshly generated world
/// (same seed), then relight. Returns chunks applied.
/// Corrupt chunk records error clearly; missing region
/// files/chunks keep generated terrain (stated).
pub fn apply_saved_chunks(world: &mut PlayableWorld, world_dir: &Path) -> Result<usize, String> {
    install_saved_chunk_loader(world, world_dir);
    let accessor = world.chunks.height_accessor;
    let positions: Vec<ChunkPos> = world.chunks.chunks.keys().copied().collect();
    let mut by_region: HashMap<PathBuf, Vec<ChunkPos>> = HashMap::new();
    for pos in positions {
        by_region
            .entry(region_path(world_dir, pos))
            .or_default()
            .push(pos);
    }
    let mut applied = 0usize;
    for (path, positions) in by_region {
        if !path.is_file() {
            continue;
        }
        let mut region = RegionFile::open(&path, &region_dir(world_dir), false)?;
        for pos in positions {
            let Some(bytes) = region.read_chunk(pos)? else {
                continue;
            };
            let tag = nbt_io::read(&bytes, &mut NbtAccounter::uncompressed_quota())
                .map_err(|e| format!("saved chunk {},{} unreadable: {e}", pos.x(), pos.z()))?;
            let chunk = chunk_from_tag(&tag, &world.registries.clone(), accessor)?;
            world.chunks.chunks.insert(pos, chunk);
            applied += 1;
        }
    }
    if applied > 0 {
        let air = world.air.clone();
        let center = world.center_chunk;
        let radius = world.radius;
        world
            .engine
            .light_area(&mut world.chunks, center, radius, &air);
        world.clear_dirty_sections();
    }
    Ok(applied)
}

pub fn read_player_save(world_dir: &Path) -> Result<Option<PlayerSave>, String> {
    let dir = world_dir.join(level_resource::PLAYER_DATA_DIR.id());
    let file = dir.join(format!("{}.dat", player_uuid_string()));
    let old = dir.join(format!("{}.dat_old", player_uuid_string()));
    for candidate in [&file, &old] {
        if candidate.is_file() {
            match nbt_io::read_compressed_path(candidate, &mut NbtAccounter::unlimited_heap()) {
                Ok(tag) => return Ok(Some(PlayerSave::from_tag(&tag))),
                Err(e) if candidate == &file && old.is_file() => {
                    crate::log_warn!(
                        "c9.save",
                        "player data unreadable ({e}); falling back to .dat_old"
                    );
                }
                Err(e) => return Err(format!("player data unreadable: {e}")),
            }
        }
    }
    Ok(None)
}

/// session.lock subset: OG DirectoryLock writes the UTF-8
/// snowman dummy and tryLocks the file; close releases the
/// lock but does not delete the file. No cross-process
/// enforcement is claimed in the base.
pub fn write_session_lock(world_dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(world_dir).map_err(|e| format!("create world dir: {e}"))?;
    let lock = world_dir.join(level_resource::LOCK_FILE.id());
    std::fs::write(&lock, "☃".as_bytes()).map_err(|e| format!("write session.lock: {e}"))
}

pub fn clear_session_lock(_world_dir: &Path) {
    // OG DirectoryLock.close does not delete session.lock.
}

// ---- options.txt (Options.load/save subset) ----

/// Load options.txt (key:value lines, UTF-8, OG
/// OPTION_SPLITTER limit 2). G2: full OG key set via
/// Options::apply_storage; unknown keys preserved for
/// the next save (stated difference: OG rewrite drops
/// them); bad lines skipped (OG behaviour).
pub fn load_options(path: &Path) -> (Options, Vec<(String, String)>) {
    let mut options = Options::new();
    let mut unknown = Vec::new();
    let Ok(text) = std::fs::read_to_string(path) else {
        return (options, unknown);
    };
    for line in text.lines() {
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        if key == "version" {
            continue;
        }
        if !options.apply_storage(key, value) {
            unknown.push((key.to_string(), value.to_string()));
        }
    }
    (options, unknown)
}

/// Save options.txt: version line first (OG), then OG
/// processOptions order entries, then preserved unknown
/// keys. Atomic write.
pub fn save_options(
    path: &Path,
    options: &Options,
    unknown: &[(String, String)],
) -> Result<(), String> {
    let mut text = format!("version:{}\n", WORLD_VERSION);
    for (key, value) in options.storage_entries() {
        text.push_str(&format!("{key}:{value}\n"));
    }
    for (key, value) in unknown {
        text.push_str(&format!("{key}:{value}\n"));
    }
    safe_replace_file(path, text.as_bytes(), None)
}

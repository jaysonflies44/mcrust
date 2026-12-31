#!/usr/bin/env python3
"""C9 evidence: save/load formats traced to OG decompiled
classes + JAR data. Asserts values the Rust port uses."""
import json
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
jar = zipfile.ZipFile(ROOT / "research/original/client.jar")
dec = ROOT / "research/decompiled/primary"
checks = 0


def ok(cond, label):
    global checks
    assert cond, label
    checks += 1
    print("ok", label)


def read(rel):
    return (dec / rel).read_text(errors="replace")


# NBT ids + accounting
tag = read("net/minecraft/nbt/Tag.java")
for name, value in [
    ("TAG_END", 0), ("TAG_BYTE", 1), ("TAG_SHORT", 2),
    ("TAG_INT", 3), ("TAG_LONG", 4), ("TAG_FLOAT", 5),
    ("TAG_DOUBLE", 6), ("TAG_BYTE_ARRAY", 7),
    ("TAG_STRING", 8), ("TAG_LIST", 9),
    ("TAG_COMPOUND", 10), ("TAG_INT_ARRAY", 11),
    ("TAG_LONG_ARRAY", 12),
]:
    ok(f"byte {name} = {value};" in tag, f"NBT {name}={value}")
ok("int MAX_DEPTH = 512;" in tag, "Tag.MAX_DEPTH 512")
ok("int OBJECT_HEADER = 8;" in tag, "OBJECT_HEADER 8")
for cls, size in [
    ("EndTag", 8), ("ByteTag", 9), ("ShortTag", 10),
    ("IntTag", 12), ("LongTag", 16), ("FloatTag", 12),
    ("DoubleTag", 16), ("ByteArrayTag", 24),
    ("StringTag", 36), ("ListTag", 36),
    ("CompoundTag", 48), ("IntArrayTag", 24),
    ("LongArrayTag", 24),
]:
    ok(f"SELF_SIZE_IN_BYTES = {size};" in read(f"net/minecraft/nbt/{cls}.java"),
       f"{cls} self size {size}")
acc = read("net/minecraft/nbt/NbtAccounter.java")
ok("DEFAULT_NBT_QUOTA = 2097152" in acc, "default quota 2097152")
ok("UNCOMPRESSED_NBT_QUOTA = 104857600" in acc, "uncompressed quota 104857600")
ok("MAX_STACK_DEPTH = 512" in acc, "accounter depth 512")
nbtio = read("net/minecraft/nbt/NbtIo.java")
ok("GZIPInputStream" in nbtio and "GZIPOutputStream" in nbtio, "NbtIo gzip")
ok('output.writeUTF("")' in nbtio, "root name empty UTF")
ok('"Root tag must be a named compound tag"' in nbtio, "root compound error")
listtag = read("net/minecraft/nbt/ListTag.java")
ok('"Missing type on ListTag"' in listtag, "list missing type error")

# Region format
region = read("RegionFile.java")
ok("SECTOR_BYTES = 4096" in region, "sector 4096")
ok("SECTOR_INTS = 1024" in region, "sector ints 1024")
ok("CHUNK_HEADER_SIZE = 5" in region, "chunk header 5")
ok('EXTERNAL_FILE_EXTENSION = ".mcc"' in region, "external .mcc")
ok("EXTERNAL_STREAM_FLAG = 128" in region, "external flag 128")
ok("EXTERNAL_CHUNK_THRESHOLD = 256" in region, "external threshold 256")
bitmap = read("RegionBitmap.java")
ok("nextClearBit" in bitmap and "nextSetBit" in bitmap,
   "RegionBitmap first-fit scan")
version = read("RegionFileVersion.java")
ok("new RegionFileVersion(1," in version and "GZIPInputStream" in version,
   "compression 1 gzip")
ok('new RegionFileVersion(\n         2, "deflate"' in version
   or '2, "deflate"' in version, "compression 2 deflate")
ok('new RegionFileVersion(3, "none"' in version, "compression 3 none")
ok('new RegionFileVersion(\n      4, "lz4"' in version
   or '4, "lz4"' in version, "compression 4 lz4")
ok("new RegionFileVersion(127," in version, "compression 127 custom")
ok("DEFAULT = VERSION_DEFLATE" in version, "default deflate")
storage = read("RegionFileStorage.java")
ok('ANVIL_EXTENSION = ".mca"' in storage, "anvil .mca")
ok('"r." + pos.getRegionX() + "." + pos.getRegionZ() + ".mca"' in storage,
   "region filename r.x.z.mca")

# Layout
resource = read("LevelResource.java")
for const, value in [
    ("PLAYER_DATA_DIR", "players/data"),
    ("LEVEL_DATA_FILE", "level.dat"),
    ("OLD_LEVEL_DATA_FILE", "level.dat_old"),
    ("LOCK_FILE", "session.lock"),
    ("DATA", "data"),
]:
    ok(f'{const} = new LevelResource("{value}")' in resource,
       f"LevelResource {const}={value}")

# level.dat fields
primary = read("PrimaryLevelData.java")
for key in ["ServerBrands", "WasModded", "removed_features",
            "version_history", "GameType", "spawn", "Time",
            "LastPlayed", "LevelName", "allowCommands",
            "initialized", "difficulty_settings",
            "singleplayer_uuid"]:
    ok(f'"{key}"' in primary, f"level.dat key {key}")
ok('tag.putInt("version", 19133)' in primary, "storage version 19133")
ok("NbtUtils.addCurrentDataVersion(tag)" in primary, "DataVersion added")
for key in ["Name", "Id", "Snapshot", "Series"]:
    ok(f'"{key}"' in primary, f"Version compound {key}")
level_source = read("LevelStorageSource.java")
ok("19132" in level_source and "19133" in level_source,
   "accepted storage versions 19132/19133")
ok('return "Anvil"' in level_source, "storage name Anvil")
nbtutils = read("net/minecraft/nbt/NbtUtils.java")
ok("SharedConstants.getCurrentVersion().dataVersion().version()" in nbtutils,
   "DataVersion from current version")
version_json = json.loads(jar.read("version.json"))
ok(version_json["world_version"] == 5141, "world_version 5141")
ok(version_json["id"] == "26.4.1", "version id 26.4.1")
ok(version_json["series_id"] == "main", "series main")
ok(version_json["stable"] is True, "stable true")

# Chunk serialization
chunk = read("net/minecraft/world/level/chunk/storage/SerializableChunkData.java")
for key in ["DataVersion", "xPos", "yPos", "zPos", "LastUpdate",
            "InhabitedTime", "status", "blending_data", "retrogen",
            "UpgradeData", "sections", "isLightOn",
            "block_entities", "entities", "block_ticks",
            "fluid_ticks", "PostProcessing", "Heightmaps",
            "structures", "starts", "References", "Y",
            "block_states", "biomes", "noise_biomes",
            "BlockLight", "SkyLight"]:
    ok(f'"{key}"' in chunk, f"chunk key {key}")
palette = read("net/minecraft/world/level/chunk/PalettedContainer.java")
ok('fieldOf("palette")' in palette, "palette field")
blockstate = read("net/minecraft/world/level/block/state/BlockState.java")
ok("CONSTANT_OR_DISPATCH_CODEC" in blockstate
   and "BuiltInRegistries.BLOCK.byNameCodec()" in blockstate,
   "blockstate string-or-dispatch codec")

# World gen settings / seed
wgs = read("WorldGenSettings.java")
ok('Identifier.withDefaultNamespace("world_gen_settings")' in wgs,
   "world_gen_settings id")
options_codec = read("net/minecraft/world/level/levelgen/WorldOptions.java")
for key in ["seed", "generate_structures", "bonus_chest"]:
    ok(f'"{key}"' in options_codec, f"WorldOptions key {key}")

# Player / inventory
player = read("net/minecraft/world/entity/player/Player.java")
ok('"Inventory"' in player and '"SelectedItemSlot"' in player,
   "player Inventory/SelectedItemSlot")
entity = read("net/minecraft/world/entity/Entity.java")
for key in ["Pos", "Motion", "Rotation"]:
    ok(f'TAG_{key.upper()} = "{key}"' in entity, f"entity tag {key}")
itemstack = read("net/minecraft/world/item/ItemStack.java")
ok('"count"' in itemstack and "intRange(1, 99)" in itemstack,
   "item count 1..99")

# Options
options = read("net/minecraft/client/Options.java")
ok('new File(workingDirectory, "options.txt")' in options, "options.txt")
for key in ["fov", "guiScale", "mouseSensitivity"]:
    ok(f'access.process("{key}"' in options, f"option key {key}")

# Reconciled late evidence: dimension folder, namespaced
# saved-data file, fov double encoding, session.lock dummy.
dimension = read("DimensionType.java")
ok('baseFolder.resolve("dimensions")' in dimension
   and "getStorageFolder" in dimension,
   "dimension folder dimensions/<ns>/<path>")
saved = read("SavedDataStorage.java")
ok('id.withSuffix(".dat").resolveAgainst(this.dataFolder)' in saved,
   "saved data namespaced <ns>/<path>.dat")
ok("Codec.DOUBLE.xmap(value -> (int)(value * 40.0 + 70.0)" in options,
   "fov double encoding (fov-70)/40")
lock = read("DirectoryLock.java")
ok('"☃".getBytes(StandardCharsets.UTF_8)' in lock,
   "session.lock snowman dummy")

print(f"ALL {checks} CHECKS PASSED")

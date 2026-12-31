#!/usr/bin/env python3
"""C9 ledger update: save/load subset TESTED_PARTIAL, merging
member accounting with prior tasks. Phase 15 subset partial;
15.2/15.6 stay NOT_STARTED. Idempotent. Parity NOT_STARTED."""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EVIDENCE = ("C9 2026-12-30: decompiled individually (Vineflower "
            "1.12.0, research/decompiled/primary/ local only), "
            "bytecode/JAR data checked via tools/evidence_c9.py "
            "(127 checks pass); tests tests/c9_save.rs (13 tests: "
            "NBT all types/nesting/heterogeneous/limits/modified "
            "UTF-8, gzip/zlib, region sector/external .mcc, "
            "level.dat + _old fallback, world list, options, "
            "menu actions, full generate-edit-save-reload loop; "
            "transcription/round-trip derived, not a Java oracle; "
            "device unverified). TESTED_PARTIAL, not parity.")

PRIM_FIELDS = {"value", "data", "SELF_SIZE_IN_BYTES"}
PRIM_METHODS = {"<init>", "valueOf", "write", "sizeInBytes",
                "getId", "byteValue", "shortValue", "intValue",
                "longValue", "floatValue", "doubleValue", "size",
                "skipString", "asString"}

PORTED = {
    "net/minecraft/nbt/Tag": (
        {"OBJECT_HEADER", "ARRAY_HEADER", "OBJECT_REFERENCE",
         "STRING_SIZE", "TAG_END", "TAG_BYTE", "TAG_SHORT",
         "TAG_INT", "TAG_LONG", "TAG_FLOAT", "TAG_DOUBLE",
         "TAG_BYTE_ARRAY", "TAG_STRING", "TAG_LIST",
         "TAG_COMPOUND", "TAG_INT_ARRAY", "TAG_LONG_ARRAY",
         "MAX_DEPTH"},
        {"write", "getId", "sizeInBytes", "asString", "asByte",
         "asShort", "asInt", "asLong", "asFloat", "asDouble",
         "asBoolean", "asByteArray", "asIntArray",
         "asLongArray", "asCompound", "asList"},
        "visitor/copy/type-object surface deferred"),
    "net/minecraft/nbt/CompoundTag": (
        {"SELF_SIZE_IN_BYTES", "MAP_ENTRY_SIZE_IN_BYTES", "tags"},
        {"<init>", "write", "sizeInBytes", "keySet", "getId",
         "size", "put", "putByte", "putShort", "putInt",
         "putLong", "putFloat", "putDouble", "putString",
         "putByteArray", "putIntArray", "putLongArray",
         "putBoolean", "get", "contains", "getByteOr",
         "getShortOr", "getIntOr", "getLongOr", "getFloatOr",
         "getDoubleOr", "getStringOr", "getBooleanOr",
         "getCompound", "getCompoundOrEmpty", "getList",
         "getListOrEmpty", "remove", "isEmpty"},
        "codec/visitor/dynamic surface deferred; insertion "
        "order vs OG HashMap recorded"),
    "net/minecraft/nbt/ListTag": (
        {"SELF_SIZE_IN_BYTES", "list"},
        {"<init>", "write", "identifyRawElementType",
         "addAndUnwrap", "sizeInBytes", "getId", "isEmpty",
         "getCompound", "getStringOr", "size", "get", "add"},
        "codec/visitor/typed-getter surface deferred"),
    "net/minecraft/nbt/NbtIo": (
        set(),
        {"readCompressed", "writeCompressed", "write", "read",
         "readAnyTag", "writeAnyTag", "writeUnnamedTag",
         "readUnnamedTag"},
        "StreamTagVisitor parse + path SYNC options deferred"),
    "net/minecraft/nbt/NbtAccounter": (
        {"DEFAULT_NBT_QUOTA", "UNCOMPRESSED_NBT_QUOTA",
         "MAX_STACK_DEPTH", "quota", "usage", "maxDepth",
         "depth"},
        {"<init>", "create", "defaultQuota",
         "uncompressedQuota", "unlimitedHeap", "accountBytes",
         "pushDepth", "popDepth", "getUsage", "getDepth"},
        "accountBytesCount overload folded into accountBytes"),
    "net/minecraft/world/level/chunk/storage/RegionFile": (
        {"SECTOR_BYTES", "SECTOR_INTS", "CHUNK_HEADER_SIZE",
         "EXTERNAL_FILE_EXTENSION", "EXTERNAL_STREAM_FLAG",
         "EXTERNAL_CHUNK_THRESHOLD", "path", "file",
         "externalFileDir", "offsets", "timestamps",
         "usedSectors"},
        {"<init>", "getPath", "getExternalChunkPath",
         "packSectorOffset", "getNumSectors", "getSectorNumber",
         "sizeToSectors", "flush", "clear", "write",
         "writeHeader", "hasChunk", "getOffsetIndex", "close",
         "padToFullSector"},
        "stream API folded to byte payloads; LZ4/custom read "
        "unsupported; corrupt record errors vs OG log+null"),
    "net/minecraft/world/level/chunk/storage/RegionFileVersion": (
        {"VERSION_GZIP", "VERSION_DEFLATE", "VERSION_NONE",
         "VERSION_LZ4", "VERSION_CUSTOM", "DEFAULT", "id"},
        {"fromId", "getId"},
        "configure/selected + LZ4/custom streams deferred"),
    "net/minecraft/world/level/chunk/storage/RegionFileStorage": (
        {"ANVIL_EXTENSION", "folder", "sync"},
        {"regionPath"},
        "cache/scan/flush surface deferred; per-region open "
        "in platform save glue"),
    "net/minecraft/world/level/chunk/storage/SerializableChunkData": (
        {"chunkPos", "minSectionY", "lastUpdateTime",
         "inhabitedTime", "chunkStatus", "heightmaps",
         "lightCorrect", "sectionData", "structureData"},
        {"write", "parse", "packStructureData"},
        "entities/block entities/ticks/structures empty; "
        "blending/retrogen/upgrade omitted; all 24 sections "
        "written; plains biome only"),
    "net/minecraft/world/level/storage/LevelStorageSource": (
        {"TAG_DATA", "baseDir"},
        {"createDefault", "getName", "findLevelCandidates",
         "loadLevelSummaries", "levelExists", "getBaseDir"},
        "symlink validation/backup/rename/delete/lock "
        "enforcement/datafix deferred; synchronous listing"),
    "net/minecraft/world/level/storage/PrimaryLevelData": (
        {"respawnData", "gameTime", "initialized",
         "knownServerBrands", "wasModded", "versionHistory"},
        {"<init>", "parse", "createTag", "setTagData",
         "writeLastPlayed", "writeVersionTag",
         "writeVersionHistory", "getGameTime", "setGameTime",
         "getLevelName", "getGameType", "isHardcore",
         "isAllowCommands", "isInitialized", "setInitialized",
         "getDifficulty", "isDifficultyLocked", "wasModded",
         "getKnownServerBrands"},
        "singleplayer_uuid + WorldDataConfiguration fields "
        "omitted; removed_features empty-only"),
    "net/minecraft/world/level/storage/LevelSummary": (
        {"levelId", "locked"},
        {"<init>", "getLevelId", "getLevelName",
         "getLastPlayed", "compareTo", "getGameMode",
         "isHardcore"},
        "icon/backup/compat/edit/delete surface deferred"),
    "net/minecraft/world/level/storage/LevelResource": (
        {"id", "PLAYER_DATA_DIR", "LEVEL_DATA_FILE",
         "OLD_LEVEL_DATA_FILE", "LOCK_FILE", "DATA"},
        {"<init>", "id"},
        "advancements/stats/generated/datapacks/icon paths "
        "not created in base"),
    "net/minecraft/world/level/storage/LevelData": (
        set(),
        {"getRespawnData", "getGameTime", "isHardcore",
         "getDifficulty", "isDifficultyLocked"},
        "interface subset via PrimaryLevelData fields"),
    "net/minecraft/client/Options": (
        {"sensitivity", "fov", "guiScale"},
        {"sensitivity", "fov", "guiScale", "load", "save"},
        "options.txt subset fov/guiScale/mouseSensitivity; "
        "unknown keys preserved vs OG drop; rest deferred"),
    "net/minecraft/world/entity/player/Player": (
        {"inventory"},
        {"saveWithoutId", "load", "getInventory"},
        "player file subset Pos/Motion/Rotation/Inventory/"
        "SelectedItemSlot; ender chest/abilities/xp deferred"),
    "net/minecraft/world/entity/player/Inventory": (
        {"items", "selected"},
        {"save", "load", "getSelectedSlot", "setSelectedSlot",
         "getItem", "setItem", "getContainerSize"},
        "equipment/offhand persistence deferred"),
    "net/minecraft/world/item/ItemStack": (
        {"count", "item"},
        {"<init>", "isEmpty", "getCount"},
        "components patch omitted (starter items none)"),
    "net/minecraft/client/gui/screens/worldselection/SelectWorldScreen": (
        {"list"},
        {"init"},
        "real saved-world list first 8 rows; search/edit/"
        "delete/recreate/scrolling deferred"),
    "net/minecraft/client/gui/screens/PauseScreen": (
        set(),
        {"init", "createPauseMenu"},
        "save-and-quit wired; advancements/stats/dialogs "
        "deferred"),
}
for prim in ["ByteTag", "ShortTag", "IntTag", "LongTag",
             "FloatTag", "DoubleTag", "ByteArrayTag",
             "StringTag", "IntArrayTag", "LongArrayTag",
             "EndTag"]:
    PORTED[f"net/minecraft/nbt/{prim}"] = (
        PRIM_FIELDS, PRIM_METHODS,
        "visitor/codec/box surface deferred; modified UTF-8 "
        "unpaired surrogates become U+FFFD on decode")


def prior_ported(cls):
    fields, methods = set(), set()
    for key, acc in cls.items():
        if key.endswith("_member_accounting") and key != "c9_member_accounting":
            fields.update(acc.get("fields_ported", []))
            methods.update(acc.get("methods_ported", []))
    return fields, methods


def main():
    path = ROOT / "port-ledger.json"
    led = json.loads(path.read_text())
    by_name = {c["internal_name"]: c for c in led["classes"]}
    newly = 0
    for internal, (new_f, new_m, reason) in PORTED.items():
        cls = by_name[internal]
        prior_f, prior_m = prior_ported(cls)
        fields_ported, fields_deferred = [], []
        for f in cls["fields"]:
            tag = f[0] + f[1]
            if f[0] in new_f or tag in prior_f:
                fields_ported.append(tag)
            else:
                fields_deferred.append({"name": f[0], "descriptor": f[1],
                                        "reason": reason})
        methods_ported, methods_deferred = [], []
        for m in cls["methods"]:
            tag = m[0] + m[1]
            if m[0] in new_m or tag in prior_m:
                methods_ported.append(tag)
            else:
                methods_deferred.append({"name": m[0], "descriptor": m[1],
                                         "reason": reason})
        assert len(fields_ported) + len(fields_deferred) == len(cls["fields"])
        assert len(methods_ported) + len(methods_deferred) == len(cls["methods"])
        was = cls["status"]
        if was != "TESTED_PARTIAL":
            newly += 1
        cls["status"] = "TESTED_PARTIAL"
        cls["implementation_status"] = "TESTED_PARTIAL"
        cls["test_status"] = "TESTED_PARTIAL"
        cls["parity_status"] = "NOT_STARTED"
        if "C9 2026-12-30" not in cls.get("evidence", ""):
            cls["evidence"] = (cls.get("evidence", "") + " | " + EVIDENCE
                               + f" Deferred: {reason}.").strip(" |")
        cls["destination_created"] = True
        cls["c9_member_accounting"] = {
            "fields_ported": fields_ported,
            "fields_deferred": fields_deferred,
            "methods_ported": methods_ported,
            "methods_deferred": methods_deferred,
        }
        print(internal, was, "-> TESTED_PARTIAL",
              f"fields {len(fields_ported)}/{len(cls['fields'])}",
              f"methods {len(methods_ported)}/{len(cls['methods'])}")
    counts = {}
    for c in led["classes"]:
        counts[c["status"]] = counts.get(c["status"], 0) + 1
    led["counts_by_status"] = counts
    led["milestone"] = ("B PARTIALLY_COMPLETE; C IN_PROGRESS — "
                        "C1-C9 done 2026-12-30 (registries; chunks; "
                        "terrain/spawn; lighting; rendering APK "
                        "0.2.0; player/touch APK 0.3.0; raycast/"
                        "break/place/hotbar APK 0.4.0; title/menu/"
                        "pause/HUD APK 0.5.0; save/load APK 0.6.0, "
                        "device test pending), C10 next; "
                        "D NOT_STARTED")
    path.write_text(json.dumps(led, indent=1))
    print("newly TESTED_PARTIAL", newly)
    print("counts", counts)

    ppath = ROOT / "phase-ledger.json"
    ph = json.loads(ppath.read_text())
    touched = {
        "14.9": ("Options subset + options.txt persistence "
                 "(fov/guiScale/mouseSensitivity)",
                 ["all other options", "sliders"]),
        "14.10": ("Pause screen + save-and-quit to title, "
                  "tick freeze",
                  ["chat/commands", "death screen (no damage yet)"]),
        "15.1": ("options.txt load/save subset, unknown keys "
                 "preserved",
                 ["all other options", "key bindings (15.2)"]),
        "15.3": ("level.dat/world_gen_settings/player data "
                 "read/write subset",
                 ["advancements/stats", "singleplayer_uuid",
                  "WorldDataConfiguration"]),
        "15.4": ("NBT binary format, region container, chunk "
                 "NBT subset",
                 ["LZ4/custom region compression", "components",
                  "full chunk content"]),
        "15.5": ("palette registry-name/property serialization "
                 "for starter content",
                 ["non-starter blocks/items", "datapacks"]),
        "15.7": ("atomic temp+rename, _old rotation, autosave "
                 "6000 ticks, save on pause-quit/Android pause",
                 ["session-lock enforcement", "backup/restore UI"]),
        "15.8": ("corrupt level/player fallback to _old, corrupt "
                 "chunk/world errors surfaced, corrupt worlds "
                 "listed",
                 ["datafix/migration (15.6)", "symlink validation"]),
        "15.9": ("tests/c9_save.rs round-trip + full loop fixture",
                 ["Java oracle differential", "vanilla load test",
                  "device tests"]),
    }
    for phase in ph["phases"]:
        for sub in phase["subphases"]:
            if sub["id"] in touched:
                ev, remaining = touched[sub["id"]]
                sub["status"] = "PARTIALLY_COMPLETE"
                sub["parity_evidence"] = "C9 2026-12-30: " + ev
                sub["remaining_work"] = remaining
                sub["tests"] = ["tests/c9_save.rs",
                                "tools/evidence_c9.py"]
                sub["last_updated"] = "2026-12-30"
        statuses = [s["status"] for s in phase["subphases"]]
        if all(s == "NOT_STARTED" for s in statuses):
            phase["status"] = "NOT_STARTED"
        elif all(s in ("COMPLETE", "NOT_APPLICABLE") for s in statuses):
            phase["status"] = "COMPLETE"
        else:
            phase["status"] = "PARTIALLY_COMPLETE"
    ph["milestones"]["C_first_playable_base"] = (
        "IN_PROGRESS — C1+C2+C3a+C3b+C4+C5+C6+C7+C8+C9 done "
        "2026-12-30, C10 next; stop before D")
    ppath.write_text(json.dumps(ph, indent=1))
    print("phase ledger updated")


if __name__ == "__main__":
    main()

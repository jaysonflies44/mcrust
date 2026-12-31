#!/usr/bin/env python3
"""C2 ledger update: mark C2 classes TESTED_PARTIAL with reconciling
member accounting (ported names listed explicitly; every other member
deferred with the class reason), and Phase 5/7 subphases touched.
Idempotent. Parity stays NOT_STARTED everywhere. For Direction,
Registries and IdMap (C1-accounted) the C2 accounting is the merged
full accounting and replaces the C1 record."""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EVIDENCE = ("C2 2026-12-30: decompiled individually (Vineflower 1.12.0, "
            "research/decompiled/primary/ local only), bytecode-checked "
            "via tools/classfile.py + tools/evidence_c2.py (constant pool, "
            "MAGIC table, Strategy switches, dimension_type + heightmap "
            "tag JSON from JAR); tests tests/c2_chunks.rs "
            "(transcription-derived, not a Java oracle). TESTED_PARTIAL, "
            "not parity.")

# internal -> (ported fields, ported methods, deferred reason)
C2 = {
 "net/minecraft/core/Vec3i": (
   ["ZERO", "x", "y", "z"],
   ["<init>", "equals", "hashCode", "compareTo", "getX", "getY", "getZ",
    "offset", "subtract", "multiply", "above", "below", "north", "south",
    "west", "east", "relative", "cross", "closerThan", "distSqr",
    "distToCenterSqr", "distToLowCornerSqr", "distManhattan",
    "distChessboard", "differsHorizontally", "get", "toString",
    "toShortString", "<clinit>"],
   "codecs/setX-setZ mutators (immutable value)/closerToCenterThan "
   "(Vec3)/toMutable (JOML) deferred"),
 "net/minecraft/core/BlockPos": (
   ["ZERO", "PACKED_HORIZONTAL_LENGTH", "PACKED_Y_LENGTH",
    "PACKED_X_MASK", "PACKED_Y_MASK", "PACKED_Z_MASK", "Y_OFFSET",
    "Z_OFFSET", "X_OFFSET", "MAX_HORIZONTAL_COORDINATE"],
   ["<init>", "offset", "getX", "getY", "getZ", "of", "containing",
    "min", "max", "asLong", "getFlatIndex", "subtract", "multiply",
    "above", "below", "north", "south", "west", "east", "relative",
    "cross", "atY", "immutable", "mutable", "betweenClosed", "<clinit>"],
   "codecs/rotate/clampLocationWithin/random/manhattan/neighborColumn/"
   "horizontalRays/spiral/BFS/betweenCorners iterators deferred; "
   "betweenClosed yields copies vs OG reused cursor (documented)"),
 "net/minecraft/core/BlockPos$MutableBlockPos": (
   [],
   ["<init>", "offset", "multiply", "relative", "set", "setWithOffset",
    "move", "clamp", "setX", "setY", "setZ", "immutable"],
   "rotate/set(AxisCycle)/inherited Vec3i bridge overloads deferred"),
 "net/minecraft/core/Direction": (
   ["DOWN", "UP", "NORTH", "SOUTH", "WEST", "EAST", "data3d",
    "oppositeIndex", "data2d", "name", "axis", "axisDirection",
    "normal", "VALUES", "BY_3D_DATA", "BY_2D_DATA", "$VALUES"],
   ["values", "valueOf", "<init>", "stream", "getYRot", "get3DDataValue",
    "get2DDataValue", "getAxisDirection", "getOpposite", "getClockWise",
    "getCounterClockWise", "getClockWiseX", "getCounterClockWiseX",
    "getClockWiseZ", "getCounterClockWiseZ", "getStepX", "getStepY",
    "getStepZ", "getStep", "getName", "getAxis", "byName",
    "from3DDataValue", "from2DDataValue", "fromYRot",
    "fromAxisAndDirection", "toYRot", "getApproximateNearest",
    "getNearest", "toString", "getSerializedName", "get", "getUnitVec3i",
    "isFacingAngle", "$values", "<clinit>"],
   "codecs/orderedByNearest+getFacingAxis (Entity)/rotate+getRotation+"
   "step+getUnitVec3(f) (JOML Vec3)/allShuffled/getRandom/axisStepOrder "
   "deferred; merged C1 Axis + C2 outer accounting"),
 "net/minecraft/core/Direction$Axis": (
   ["X", "Y", "Z", "VALUES", "name", "$VALUES"],
   ["values", "valueOf", "<init>", "byName", "getName", "isVertical",
    "isHorizontal", "getPositive", "getNegative", "toString", "test",
    "getSerializedName", "choose", "$values", "<clinit>"],
   "CODEC/getDirections/getRandom/getPlane deferred"),
 "net/minecraft/core/Direction$AxisDirection": (
   ["POSITIVE", "NEGATIVE", "step", "name", "$VALUES"],
   ["values", "valueOf", "<init>", "getStep", "getName", "toString",
    "opposite", "$values", "<clinit>"],
   "none"),
 "net/minecraft/core/SectionPos": (
   ["SECTION_BITS", "SECTION_SIZE", "SECTION_BLOCK_COUNT",
    "SECTION_MASK", "SECTION_HALF_SIZE", "SECTION_MAX_INDEX",
    "PACKED_X_LENGTH", "PACKED_Y_LENGTH", "PACKED_Z_LENGTH",
    "PACKED_X_MASK", "PACKED_Y_MASK", "PACKED_Z_MASK", "Y_OFFSET",
    "Z_OFFSET", "X_OFFSET", "RELATIVE_X_SHIFT", "RELATIVE_Y_SHIFT",
    "RELATIVE_Z_SHIFT"],
   ["<init>", "of", "offset", "posToSectionCoord", "blockToSectionCoord",
    "sectionRelative", "sectionRelativePos", "sectionRelativeX",
    "sectionRelativeY", "sectionRelativeZ", "relativeToBlockX",
    "relativeToBlockY", "relativeToBlockZ", "relativeToBlockPos",
    "sectionToBlockCoord", "x", "y", "z", "minBlockX", "minBlockY",
    "minBlockZ", "maxBlockX", "maxBlockY", "maxBlockZ", "blockToSection",
    "getZeroNode", "sectionToChunk", "origin", "center", "chunk",
    "asLong", "blocksInside", "aroundAndAtBlockPos", "<clinit>"],
   "STREAM_CODEC/of(EntityAccess)/bottomOf/cube/aroundChunk/"
   "betweenClosedStream deferred"),
 "net/minecraft/world/level/ChunkPos": (
   ["x", "z", "SAFETY_MARGIN", "INVALID_CHUNK_POS", "ZERO",
    "COORD_BITS", "COORD_MASK", "REGION_BITS", "REGION_SIZE",
    "REGION_MASK", "REGION_MAX_INDEX", "HASH_A", "HASH_C", "HASH_Z_XOR"],
   ["<init>", "containing", "unpack", "minFromRegion", "maxFromRegion",
    "pack", "fromSectionNode", "getX", "getZ", "hashCode", "hash",
    "getMiddleBlockX", "getMiddleBlockZ", "getMinBlockX", "getMinBlockZ",
    "getMaxBlockX", "getMaxBlockZ", "getRegionX", "getRegionZ",
    "getRegionLocalX", "getRegionLocalZ", "getBlockAt", "getBlockX",
    "getBlockZ", "getMiddleBlockPosition", "contains", "toString",
    "getWorldPosition", "getChessboardDistance", "distanceSquared",
    "equals", "x", "z", "<clinit>"],
   "codecs/isValid (ChunkPyramid bound not ported)/rangeClosed deferred"),
 "net/minecraft/world/level/LevelHeightAccessor": (
   [],
   ["getHeight", "getMinY", "getMaxY", "getSectionsCount",
    "getMinSectionY", "getMaxSectionY", "isInsideBuildHeight",
    "isOutsideBuildHeight", "getSectionIndex",
    "getSectionIndexFromSectionY", "getSectionYFromSectionIndex",
    "create"],
   "none"),
 "net/minecraft/world/level/LevelHeightAccessor$1": (
   ["val$height", "val$minY"], ["<init>", "getHeight", "getMinY"],
   "none (LevelHeightAccessorImpl)"),
 "net/minecraft/world/level/dimension/DimensionType": (
   ["coordinateScale", "minY", "height", "logicalHeight", "BITS_FOR_Y",
    "MIN_HEIGHT", "Y_SIZE", "MAX_Y", "MIN_Y", "WAY_ABOVE_MAX_Y",
    "WAY_BELOW_MIN_Y"],
   ["<init>", "getTeleportationScale", "coordinateScale", "minY",
    "height", "logicalHeight", "<clinit>"],
   "height subset only; other record components/codecs/storage folder/"
   "monster settings deferred"),
 "net/minecraft/world/level/dimension/BuiltinDimensionTypes": (
   ["OVERWORLD", "NETHER", "END", "OVERWORLD_CAVES"],
   ["<init>", "register", "<clinit>"], "none"),
 "net/minecraft/core/registries/Registries": (
   ["ROOT_REGISTRY_NAME", "BLOCK", "ITEM", "DIMENSION_TYPE"],
   ["createRegistryKey", "<clinit>"],
   "other registry keys + path helpers deferred to their phases; "
   "merged C1 + C2 (DIMENSION_TYPE) accounting"),
 "net/minecraft/core/IdMap": (
   ["DEFAULT"],
   ["getId", "byId", "byIdOrThrow", "getIdOrThrow", "size"],
   "none; merged C1 + C2 (getIdOrThrow, VecIdMap) accounting"),
 "net/minecraft/util/BitStorage": (
   [],
   ["getAndSet", "set", "fill", "get", "getRaw", "getSize", "getBits",
    "getAll", "unpack", "copy"],
   "none"),
 "net/minecraft/util/SimpleBitStorage": (
   ["MAGIC", "data", "bits", "mask", "size", "valuesPerLong",
    "divideMul", "divideAdd", "divideShift"],
   ["<init>", "cellIndex", "getAndSet", "set", "fill", "get", "getRaw",
    "getSize", "getBits", "getAll", "unpack", "copy", "<clinit>"],
   "none"),
 "net/minecraft/util/SimpleBitStorage$InitializationException": (
   [], ["<init>"], "none"),
 "net/minecraft/util/ZeroBitStorage": (
   ["RAW", "size"],
   ["<init>", "getAndSet", "set", "fill", "get", "getRaw", "getSize",
    "getBits", "getAll", "unpack", "copy", "<clinit>"],
   "none"),
 "net/minecraft/world/level/chunk/Palette": (
   [],
   ["idFor", "maybeHas", "valueFor", "getSize", "copy"],
   "read/write/getSerializedSize (FriendlyByteBuf) deferred Phase 12; "
   "idFor resize via PaletteIdResult (documented)"),
 "net/minecraft/world/level/chunk/Palette$Factory": (
   [], ["create"], "none (PaletteFactoryKind dispatch)"),
 "net/minecraft/world/level/chunk/PaletteResize": (
   [], ["onResize", "noResizeExpected"],
   "onResize realised in PalettedContainer (documented)"),
 "net/minecraft/world/level/chunk/SingleValuePalette": (
   ["value"],
   ["<init>", "create", "idFor", "maybeHas", "valueFor", "getSize",
    "copy"],
   "read/write/getSerializedSize deferred Phase 12"),
 "net/minecraft/world/level/chunk/LinearPalette": (
   ["values", "bits", "size"],
   ["<init>", "create", "idFor", "maybeHas", "valueFor", "getSize",
    "copy"],
   "read/write/getSerializedSize deferred Phase 12"),
 "net/minecraft/world/level/chunk/HashMapPalette": (
   ["values", "bits"],
   ["<init>", "create", "idFor", "maybeHas", "valueFor", "getEntries",
    "getSize", "copy"],
   "read/write/getSerializedSize deferred Phase 12; identity map "
   "adapted to value equality"),
 "net/minecraft/world/level/chunk/GlobalPalette": (
   ["registry"],
   ["<init>", "idFor", "maybeHas", "valueFor", "getSize", "copy"],
   "read/write/getSerializedSize deferred Phase 12 (OG no-ops/0)"),
 "net/minecraft/world/level/chunk/MissingPaletteEntryException": (
   [], ["<init>"], "none"),
 "net/minecraft/world/level/chunk/Configuration": (
   [],
   ["alwaysRepack", "bitsInMemory", "bitsInStorage", "createPalette"],
   "none"),
 "net/minecraft/world/level/chunk/Configuration$Simple": (
   ["factory", "bits"],
   ["<init>", "alwaysRepack", "createPalette", "bitsInMemory",
    "bitsInStorage", "toString", "hashCode", "equals", "factory",
    "bits"],
   "none"),
 "net/minecraft/world/level/chunk/Configuration$Global": (
   ["bitsInMemory", "bitsInStorage"],
   ["<init>", "alwaysRepack", "createPalette", "toString", "hashCode",
    "equals", "bitsInMemory", "bitsInStorage"],
   "none"),
 "net/minecraft/world/level/chunk/Strategy": (
   ["SINGLE_VALUE_PALETTE_FACTORY", "LINEAR_PALETTE_FACTORY",
    "HASHMAP_PALETTE_FACTORY", "ZERO_BITS", "ONE_BIT_LINEAR",
    "TWO_BITS_LINEAR", "THREE_BITS_LINEAR", "FOUR_BITS_LINEAR",
    "FIVE_BITS_HASHMAP", "SIX_BITS_HASHMAP", "SEVEN_BITS_HASHMAP",
    "EIGHT_BITS_HASHMAP", "globalMap", "globalPalette",
    "globalPaletteBitsInMemory", "bitsPerAxis", "entryCount"],
   ["<init>", "createForBlockStates", "createForNoiseBiomes",
    "createForBiomes", "entryCount", "countPerAxis", "getIndex",
    "globalMap", "globalPalette", "getConfigurationForBitCount",
    "getConfigurationForPaletteSize",
    "minimumBitsRequiredForDistinctValues", "<clinit>"],
   "none"),
 "net/minecraft/world/level/chunk/Strategy$1": (
   [], ["<init>", "getConfigurationForBitCount"],
   "none (StrategyKind::BlockStates)"),
 "net/minecraft/world/level/chunk/Strategy$2": (
   [], ["<init>", "getConfigurationForBitCount"],
   "none (StrategyKind::NoiseBiomes)"),
 "net/minecraft/world/level/chunk/Strategy$3": (
   [], ["<init>", "getConfigurationForBitCount"],
   "none (StrategyKind::Biomes)"),
 "net/minecraft/world/level/chunk/PalettedContainer": (
   ["MIN_PALETTE_BITS", "data", "strategy"],
   ["acquire", "release", "<init>", "fromInitializer",
    "createOrReuseData", "onResize", "getAndSet", "getAndSetUnchecked",
    "set", "setUnchecked", "fillUnchecked", "get", "getAll", "unpack",
    "pack", "reencodeContents", "bitsPerEntry", "maybeHas",
    "forEachInPalette", "copy", "recreate", "count"],
   "codecs/read/write/getSerializedSize deferred Phase 12; "
   "threadingDetector field adapted to no-op acquire/release"),
 "net/minecraft/world/level/chunk/PalettedContainer$Data": (
   ["configuration", "storage", "palette"],
   ["<init>", "copyFrom", "copy", "toString", "hashCode", "equals",
    "configuration", "storage", "palette"],
   "getSerializedSize/write deferred Phase 12"),
 "net/minecraft/world/level/chunk/PalettedContainer$CountConsumer": (
   [], ["accept"], "none (closure)"),
 "net/minecraft/world/level/chunk/PalettedContainer$Initializer": (
   [], ["get"], "none (closure)"),
 "net/minecraft/world/level/chunk/PalettedContainerRO": (
   [],
   ["get", "getAll", "bitsPerEntry", "maybeHas", "forEachInPalette",
    "count", "copy", "recreate", "pack"],
   "write/getSerializedSize deferred Phase 12"),
 "net/minecraft/world/level/chunk/PalettedContainerRO$PackedData": (
   ["paletteEntries", "storage", "bitsPerEntry"],
   ["<init>", "toString", "hashCode", "equals", "paletteEntries",
    "storage", "bitsPerEntry"],
   "UNKNOWN_BITS_PER_ENTRY constant folded as -1 checks"),
 "net/minecraft/world/level/chunk/PalettedContainerRO$Unpacker": (
   [], ["read"], "realised as PalettedContainer::unpack"),
 "net/minecraft/world/level/chunk/PalettedContainerFactory": (
   ["blockStatesStrategy", "defaultBlockState", "defaultBiome",
    "noiseBiomeStrategy", "biomeStrategy"],
   ["<init>", "create", "createForBlockStates", "createForNoiseBiomes",
    "createForBiomes", "blockStatesStrategy", "defaultBlockState"],
   "codecs deferred; starter-state global map + i32 biome holder ids "
   "(documented DECISIONS C2)"),
 "net/minecraft/world/level/chunk/LevelChunkSection": (
   ["BIOME_CONTAINER_BITS", "nonEmptyBlockCount", "fluidCount",
    "tickingBlockCount", "tickingFluidCount", "states", "biomes"],
   ["<init>", "getBlockState", "getFluidState", "setBlockState",
    "hasOnlyAir", "hasFluid", "isRandomlyTickingBlocks",
    "isRandomlyTickingFluids", "recalcBlockCounts", "getStates",
    "getBiomes", "maybeHas", "getBiome", "copy"],
   "read/readBiomes/write/getSerializedSize deferred Phase 12; "
   "acquire/release/isRandomlyTicking(Blocks/Fluids)/fillBiome deferred"),
 "net/minecraft/world/level/chunk/LevelChunkSection$1BlockCounter": (
   ["nonEmptyBlockCount", "fluidCount", "tickingBlockCount",
    "tickingFluidCount"],
   ["<init>", "accept"],
   "none (recalcBlockCounts closure)"),
 "net/minecraft/world/level/chunk/ChunkAccess": (
   ["NO_FILLED_SECTION", "unsaved", "isLightCorrect", "chunkPos",
    "inhabitedTime", "heightmaps", "levelHeightAccessor", "sections"],
   ["<init>", "replaceMissingSections", "getHighestFilledSectionIndex",
    "getHighestSectionPosition", "getSections", "getSection",
    "setHeightmap", "getOrCreateHeightmapUnprimed",
    "hasPrimedHeightmap", "getHeightmap", "getHeight", "getPos",
    "isYSpaceEmpty", "markUnsaved", "tryMarkSaved", "isUnsaved",
    "getInhabitedTime", "incrementInhabitedTime", "setInhabitedTime",
    "isLightCorrect", "setLightCorrect", "getMinY", "getHeight",
    "getBiome", "<clinit>"],
   "structures/block entities/postProcessing/skyLightSources/"
   "blending/ticks/serialization/fillBiomes deferred; heightmap "
   "methods realised on LevelChunk (borrow rules)"),
 "net/minecraft/world/level/chunk/LevelChunk": (
   [],
   ["<init>", "markUnsaved", "getBlockState", "getFluidState",
    "setBlockState", "<clinit>"],
   "light/block-entity/neighbor/onPlace/ticks/entities/postLoad/"
   "packet data deferred; Level wiring adapted (documented)"),
 "net/minecraft/world/level/levelgen/Heightmap": (
   ["NOT_AIR", "MATERIAL_MOTION_BLOCKING", "data", "isOpaque"],
   ["<init>", "copyHeightmap", "primeHeightmaps", "update",
    "getFirstAvailable", "getHighestTaken", "setHeight", "setRawData",
    "getRawData", "getIndex", "<clinit>"],
   "chunk back-reference adapted to min_y/height + lookup closure "
   "(documented)"),
 "net/minecraft/world/level/levelgen/Heightmap$Types": (
   ["WORLD_SURFACE_WG", "WORLD_SURFACE", "OCEAN_FLOOR_WG",
    "OCEAN_FLOOR", "MOTION_BLOCKING", "MOTION_BLOCKING_NO_LEAVES",
    "id", "serializationKey", "usage", "isOpaque", "$VALUES"],
   ["values", "valueOf", "<init>", "getSerializationKey",
    "sendToClient", "keepAfterWorldgen", "isOpaque",
    "getSerializedName", "$values", "<clinit>"],
   "CODEC/STREAM_CODEC deferred"),
 "net/minecraft/world/level/levelgen/Heightmap$Usage": (
   ["WORLDGEN", "LIVE_WORLD", "CLIENT", "$VALUES"],
   ["values", "valueOf", "<init>", "$values", "<clinit>"], "none"),
}


def main():
    path = ROOT / "port-ledger.json"
    led = json.loads(path.read_text())
    by = {c["internal_name"]: c for c in led["classes"]}
    for internal, (pfields, pmethods, reason) in C2.items():
        cls = by[internal]
        pf, pm = set(pfields), set(pmethods)
        fields_ported = [f[0] + f[1] for f in cls["fields"] if f[0] in pf]
        fields_deferred = [{"name": f[0], "descriptor": f[1],
                            "reason": reason}
                           for f in cls["fields"] if f[0] not in pf]
        methods_ported = [m[0] + m[1] for m in cls["methods"]
                          if m[0] in pm]
        methods_deferred = [{"name": m[0], "descriptor": m[1],
                             "reason": reason}
                            for m in cls["methods"] if m[0] not in pm]
        assert len(fields_ported) == len(pf), (
            internal, pf - {f[0] for f in cls["fields"]})
        assert pm <= {m[0] for m in cls["methods"]}, (
            internal, pm - {m[0] for m in cls["methods"]})
        cls["status"] = "TESTED_PARTIAL"
        cls["implementation_status"] = "TESTED_PARTIAL"
        cls["test_status"] = "TESTED_PARTIAL"
        cls["parity_status"] = "NOT_STARTED"
        cls["evidence"] = EVIDENCE + f" Deferred: {reason}."
        cls["destination_created"] = True
        cls.pop("c1_member_accounting", None)
        cls["c2_member_accounting"] = {
            "fields_ported": fields_ported,
            "fields_deferred": fields_deferred,
            "methods_ported": methods_ported,
            "methods_deferred": methods_deferred,
        }
        print(internal, f"fields {len(fields_ported)}/{len(cls['fields'])}",
              f"methods {len(methods_ported)}/{len(cls['methods'])}")
    counts = {}
    for c in led["classes"]:
        counts[c["status"]] = counts.get(c["status"], 0) + 1
    led["counts_by_status"] = counts
    led["milestone"] = ("B PARTIALLY_COMPLETE; C IN_PROGRESS — C1+C2 done "
                        "2026-12-30 (registries/starter content; chunks/"
                        "sections/palettes/heightmaps), C3 next; "
                        "D NOT_STARTED")
    path.write_text(json.dumps(led, indent=1))
    print("counts", counts)

    ppath = ROOT / "phase-ledger.json"
    ph = json.loads(ppath.read_text())
    touched = {
        "5.1": ("Vec3i core ported + tested (wrapping arithmetic, "
                "hash/compare order)",
                ["Vec3/JOML vectors", "codecs"]),
        "5.3": ("BlockPos/SectionPos/ChunkPos packing + conversions "
                "incl. negatives, tested",
                ["iterators beyond betweenClosed", "codecs",
                 "ChunkPos.isValid bound"]),
        "5.5": ("Direction/Axis/AxisDirection core ported + tested",
                ["Plane", "Entity/JOML-coupled helpers", "codecs"]),
        "5.6": ("BitStorage/Simple/Zero + palette family + "
                "PalettedContainer pack/unpack exact thresholds",
                ["buffer read/write Phase 12", "global state registry"]),
        "5.8": ("negative-coordinate + packing boundary tests "
                "tests/c2_chunks.rs",
                ["serialization round-trips with codecs"]),
        "7.2": ("ChunkPos + LevelChunk/ChunkAccess storage core; "
                "lifecycle/status deferred",
                ["chunk lifecycle/status transitions", "load/unload"]),
        "7.3": ("LevelChunkSection palette storage + OG count "
                "semantics tested",
                ["section buffer IO", "sky light sources"]),
        "7.4": ("palettes/packed storage/heightmaps (6 Types, prime/"
                "update/raw) ported + tested",
                ["biome holder registry", "global BLOCK_STATE_REGISTRY"]),
        "7.5": ("chunk get/set block state + boundary behaviour "
                "(out-of-height air, wasEmpty/same-state null)",
                ["world queries beyond chunk", "neighbor updates"]),
        "7.9": ("DimensionType height subset + LevelHeightAccessor; "
                "overworld -64/384/24 sections from JAR JSON",
                ["world border", "full dimension components"]),
        "7.12": ("chunk/heightmap/palette correctness tests incl. "
                 "negatives tests/c2_chunks.rs",
                 ["world-level tests with Level"]),
    }
    for phase in ph["phases"]:
        for sub in phase["subphases"]:
            if sub["id"] in touched:
                ev, remaining = touched[sub["id"]]
                sub["status"] = "PARTIALLY_COMPLETE"
                sub["parity_evidence"] = "C2 2026-12-30: " + ev
                sub["remaining_work"] = remaining
                sub["tests"] = ["tests/c2_chunks.rs",
                                "tools/evidence_c2.py"]
        statuses = [s["status"] for s in phase["subphases"]]
        if all(s in ("COMPLETE", "NOT_APPLICABLE") for s in statuses):
            phase["status"] = "COMPLETE"
        elif all(s == "NOT_STARTED" for s in statuses):
            phase["status"] = "NOT_STARTED"
        else:
            phase["status"] = "PARTIALLY_COMPLETE"
    ph["milestones"]["C_first_playable_base"] = (
        "IN_PROGRESS — C1+C2 done 2026-12-30, C3 (traced terrain "
        "generation + spawn) next; stop before D")
    ppath.write_text(json.dumps(ph, indent=1))
    print("phases 5/7:", [(p["id"], p["status"]) for p in ph["phases"]
                          if p["id"] in (5, 7)])


if __name__ == "__main__":
    main()

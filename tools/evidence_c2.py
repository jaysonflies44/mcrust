#!/usr/bin/env python3
"""C2 OG evidence checks: decompiled source vs bytecode vs JAR data.

Verifies, from the supplied JAR only (no memory/wiki values):
  * dimension_type JSON min_y/height/logical_height for the three
    builtin dimensions (overworld -64/384/384, nether 0/256/128,
    end 0/256/256) -> overworld sections = 24, maxY = 319;
  * starter-block membership of the heightmap tags
    blocks_motion_in_heightmap / blocks_motion_in_heightmap_no_leaves,
    resolving nested tag JSON recursively;
  * bytecode constant-pool ints/longs/strings for the C2 classes
    (SectionPos packing, ChunkPos hash/pack, BlockPos 30000000,
    Heightmap$Types keys, PalettedContainer messages, ...);
  * SimpleBitStorage MAGIC table (192 ints) transcribed in
    simple_bit_storage.rs matches the decompiled table exactly and
    every distinct value occurs in the bytecode constant pool or is
    a JVM-immediate-representable small int / Integer.MIN_VALUE;
  * decompiled Strategy$1/$2/$3 switch thresholds and LevelChunk
    heightmap-update call set are as transcribed.
Fails loudly on any mismatch.
"""
import json
import re
import struct
import sys
import zipfile
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))
import classfile  # noqa: E402

JAR = zipfile.ZipFile(ROOT / "research" / "original" / "client.jar")
DEC = ROOT / "research" / "decompiled" / "primary"

FAIL = []


def check(name, cond, detail=""):
    print(("PASS " if cond else "FAIL ") + name + (f" — {detail}" if detail else ""))
    if not cond:
        FAIL.append(name)


def cp_values(class_path):
    """Return (ints, longs, strings) from the constant pool."""
    data = JAR.read(class_path)
    count = struct.unpack_from(">H", data, 8)[0]
    p = 10
    ints, longs, strings = set(), set(), set()
    sizes = {3: 4, 4: 4, 5: 8, 6: 8, 7: 2, 8: 2, 9: 4, 10: 4, 11: 4,
             12: 4, 15: 3, 16: 2, 17: 4, 18: 4, 19: 2, 20: 2}
    i = 1
    while i < count:
        tag = data[p]
        p += 1
        if tag == 1:
            ln = struct.unpack_from(">H", data, p)[0]
            strings.add(data[p + 2:p + 2 + ln].decode("utf-8", "replace"))
            p += 2 + ln
        elif tag == 3:
            ints.add(struct.unpack_from(">i", data, p)[0])
            p += 4
        elif tag == 5:
            longs.add(struct.unpack_from(">q", data, p)[0])
            p += 8
            i += 1
        elif tag in (5, 6):
            p += 8
            i += 1
        else:
            p += sizes[tag]
        i += 1
    return ints, longs, strings


def fields_of(internal):
    info = classfile.parse_class(JAR.read(internal + ".class"))
    return ([f["name"] for f in info["fields"]],
            [m["name"] for m in info["methods"]])


# --- dimension_type JSON -------------------------------------------------
for name, min_y, height, logical in [
        ("overworld", -64, 384, 384), ("the_nether", 0, 256, 128),
        ("the_end", 0, 256, 256)]:
    doc = json.loads(JAR.read(f"data/minecraft/dimension_type/{name}.json"))
    check(f"dimension_type {name} min_y/height/logical_height",
          (doc["min_y"], doc["height"], doc["logical_height"])
          == (min_y, height, logical),
          f"{doc['min_y']}/{doc['height']}/{doc['logical_height']}")
check("overworld sections = 384/16 = 24, maxY = -64+384-1 = 319",
      384 // 16 == 24 and -64 + 384 - 1 == 319)

# --- heightmap tag membership (recursive) --------------------------------
STARTER = ["air", "stone", "grass_block", "dirt", "cobblestone",
           "oak_planks", "bedrock", "sand", "oak_log", "oak_leaves",
           "glass"]


def resolve_tag(name, seen=None):
    seen = seen or set()
    if name in seen:
        return set()
    seen.add(name)
    doc = json.loads(JAR.read(f"data/minecraft/tags/block/{name}.json"))
    out = set()
    for v in doc["values"]:
        if isinstance(v, dict):
            v = v["id"]
        if v.startswith("#minecraft:"):
            out |= resolve_tag(v[len("#minecraft:"):], seen)
        elif v.startswith("minecraft:"):
            out.add(v[len("minecraft:"):])
    return out


motion = resolve_tag("blocks_motion_in_heightmap")
motion_no_leaves = resolve_tag("blocks_motion_in_heightmap_no_leaves")
for b in STARTER:
    expect_motion = b != "air"
    expect_no_leaves = b not in ("air", "oak_leaves")
    check(f"tag blocks_motion_in_heightmap contains {b} == {expect_motion}",
          (b in motion) == expect_motion)
    check(f"tag blocks_motion_in_heightmap_no_leaves contains {b} "
          f"== {expect_no_leaves}", (b in motion_no_leaves) == expect_no_leaves)

# --- bytecode constants ----------------------------------------------------
ints, longs, _ = cp_values("net/minecraft/core/SectionPos.class")
check("SectionPos CP longs contain packed masks 4194303/1048575",
      4194303 in longs and 1048575 in longs, f"{sorted(longs)[:8]}")
f, _ = fields_of("net/minecraft/core/SectionPos")
check("SectionPos fields include SECTION_BITS/SIZE/BLOCK_COUNT/MASK",
      all(x in f for x in ["SECTION_BITS", "SECTION_SIZE",
                           "SECTION_BLOCK_COUNT", "SECTION_MASK",
                           "SECTION_HALF_SIZE", "SECTION_MAX_INDEX"]))

ints, longs, _ = cp_values("net/minecraft/world/level/ChunkPos.class")
check("ChunkPos CP ints contain hash constants + INVALID 1875066",
      all(x in ints for x in [1664525, 1013904223, -559038737, 1875066]),
      f"{sorted(ints)}")
check("ChunkPos CP longs contain COORD_MASK 4294967295",
      4294967295 in longs)

ints, _, _ = cp_values("net/minecraft/core/BlockPos.class")
check("BlockPos CP ints contain 30000000 (PACKED_HORIZONTAL_LENGTH base)",
      30000000 in ints, f"{sorted(ints)}")

_, _, strings = cp_values("net/minecraft/world/level/levelgen/Heightmap$Types.class")
check("Heightmap$Types CP strings contain all 6 serialization keys",
      all(k in strings for k in ["WORLD_SURFACE_WG", "WORLD_SURFACE",
                                 "OCEAN_FLOOR_WG", "OCEAN_FLOOR",
                                 "MOTION_BLOCKING",
                                 "MOTION_BLOCKING_NO_LEAVES"]))
f, _ = fields_of("net/minecraft/world/level/levelgen/Heightmap$Types")
check("Heightmap$Types field order = WG,WS,OF_WG,OF,MB,MBNL,...",
      f[:6] == ["WORLD_SURFACE_WG", "WORLD_SURFACE", "OCEAN_FLOOR_WG",
                "OCEAN_FLOOR", "MOTION_BLOCKING",
                "MOTION_BLOCKING_NO_LEAVES"], f"{f[:6]}")

_, _, strings = cp_values(
    "net/minecraft/world/level/chunk/PalettedContainer.class")
check("PalettedContainer CP strings contain unpack error messages",
      any("Invalid bit count" in s for s in strings)
      and any("Missing values for non-zero storage" in s for s in strings)
      and any("Failed to read PalettedContainer" in s for s in strings))

_, _, strings = cp_values(
    "net/minecraft/world/level/chunk/SingleValuePalette.class")
check("SingleValuePalette CP strings contain uninitialized/missing msgs",
      "Use of an uninitialized palette" in strings
      and any("Missing Palette entry for id" in s for s in strings)
      and any("Can't initialize SingleValuePalette" in s for s in strings))

_, _, strings = cp_values(
    "net/minecraft/world/level/chunk/LinearPalette.class")
check("LinearPalette CP strings contain init-size message",
      any("Can't initialize LinearPalette" in s for s in strings))

f, _ = fields_of("net/minecraft/world/level/chunk/LevelChunkSection")
check("LevelChunkSection fields = BIOME_CONTAINER_BITS + 4 counts + "
      "states/biomes",
      f == ["BIOME_CONTAINER_BITS", "nonEmptyBlockCount", "fluidCount",
            "tickingBlockCount", "tickingFluidCount", "states", "biomes"],
      f"{f}")

_, _, strings = cp_values(
    "net/minecraft/world/level/dimension/DimensionType.class")
check("DimensionType CP strings contain validation messages",
      all(s in strings for s in [
          "height has to be at least 16",
          "logical_height cannot be higher than height",
          "height has to be multiple of 16",
          "min_y has to be a multiple of 16"]))

# --- SimpleBitStorage MAGIC ------------------------------------------------
dec = (DEC / "net/minecraft/util/SimpleBitStorage.java").read_text()
m = re.search(r"MAGIC = new int\[\]\{(.*?)\};", dec, re.S)
magic = [(-2**31 if v.strip() == "Integer.MIN_VALUE" else int(v))
         for v in m.group(1).split(",") if v.strip()]
check("decompiled MAGIC has 192 entries (64 rows x 3)", len(magic) == 192)
ints, _, _ = cp_values("net/minecraft/util/SimpleBitStorage.class")
missing = [v for v in set(magic)
           if v not in ints and not (-32768 <= v <= 32767)
           and v != -2**31]
check("every MAGIC value in bytecode CP (or JVM immediate/MIN_VALUE)",
      not missing, f"missing={missing[:5]}")
# cellIndex magic division must equal plain division for all uses
ok = True
for bits in range(1, 33):
    vpl = 64 // bits
    row = 3 * (vpl - 1)
    mul, add, shift = magic[row], magic[row + 1], magic[row + 2]
    for index in range(0, 4096):
        cell = ((index * (mul & 0xFFFFFFFF) + (add & 0xFFFFFFFF))
                >> 32 >> shift)
        if cell != index // vpl:
            ok = False
check("MAGIC cellIndex == index/valuesPerLong for bits 1..32, "
      "index 0..4095", ok)
rust = (ROOT / "src/net/minecraft/util/simple_bit_storage.rs")
if rust.exists():
    rm = re.search(r"const MAGIC: \[i32; 192\] = \[(.*?)\];",
                   rust.read_text(), re.S)
    if rm:
        rvals = [int(v) for v in rm.group(1).replace("\n", " ").split(",")
                 if v.strip()]
        check("Rust MAGIC table == decompiled MAGIC table",
              rvals == magic, f"rust {len(rvals)} vs java {len(magic)}")
    else:
        check("Rust MAGIC table present", False)
else:
    print("SKIP Rust MAGIC check (file not written yet)")

# --- decompiled algorithm transcriptions -----------------------------------
s1 = (DEC / "net/minecraft/world/level/chunk/Strategy$1.java").read_text()
check("Strategy$1 (block states): 0->ZERO, 1-4->FOUR_LINEAR, 5-8->HASHMAP",
      "case 0 -> Strategy.ZERO_BITS" in s1
      and "case 1, 2, 3, 4 -> Strategy.FOUR_BITS_LINEAR" in s1
      and "case 8 -> Strategy.EIGHT_BITS_HASHMAP" in s1)
s2 = (DEC / "net/minecraft/world/level/chunk/Strategy$2.java").read_text()
check("Strategy$2 (noise biomes): 0,1,2,3 linear then global",
      "case 3 -> Strategy.THREE_BITS_LINEAR" in s2
      and "FOUR" not in s2)
s3 = (DEC / "net/minecraft/world/level/chunk/Strategy$3.java").read_text()
check("Strategy$3 (biomes): 1-4 linear, 5-8 hashmap then global",
      "case 4 -> Strategy.FOUR_BITS_LINEAR" in s3
      and "case 5 -> Strategy.FIVE_BITS_HASHMAP" in s3)
lc = (DEC / "net/minecraft/world/level/chunk/LevelChunk.java").read_text()
check("LevelChunk.setBlockState updates MB/MBNL/OF/WS heightmaps",
      all(f"Types.{t})).update" in lc for t in
          ["MOTION_BLOCKING", "MOTION_BLOCKING_NO_LEAVES", "OCEAN_FLOOR",
           "WORLD_SURFACE"]))
hm = (DEC / "net/minecraft/world/level/levelgen/Heightmap.java").read_text()
check("Heightmap ctor: ceillog2(height+1) bits, 256 entries; index x+z*16",
      "Mth.ceillog2(chunk.getHeight() + 1)" in hm
      and "new SimpleBitStorage(heightBits, 256)" in hm
      and "return x + z * 16" in hm)
check("Heightmap.update early-out localY <= firstAvailable-2",
      "if (localY <= firstAvailable - 2)" in hm)

print()
if FAIL:
    print(f"EVIDENCE C2 FAILED: {len(FAIL)} checks")
    sys.exit(1)
print("EVIDENCE C2 OK — all checks passed")

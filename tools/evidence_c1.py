#!/usr/bin/env python3
"""C1 OG evidence checks: decompiled source vs bytecode vs JAR data.

Verifies, from the supplied JAR only (no memory/wiki values):
  * starter block/item field positions in bytecode field order
    (tools/classfile.py) match the decompiled registration order;
  * starter property float/int constants exist in the Blocks /
    MapColor constant pools;
  * starter blockstate JSON variant keys match the ported state
    properties (grass snowy, oak_log axis; leaves properties are not
    model variants in OG data, recorded as such);
  * decompiled starter definition chains contain the exact property
    calls transcribed into blocks.rs.
Fails loudly on any mismatch.
"""
import json
import struct
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))
import classfile  # noqa: E402

JAR = zipfile.ZipFile(ROOT / "research" / "original" / "client.jar")
DEC = ROOT / "research" / "decompiled" / "primary"

STARTER = ["AIR", "STONE", "GRASS_BLOCK", "DIRT", "COBBLESTONE",
           "OAK_PLANKS", "BEDROCK", "SAND", "OAK_LOG", "OAK_LEAVES", "GLASS"]


def cp_numbers(class_path):
    data = JAR.read(class_path)
    p = 8
    count = struct.unpack_from(">H", data, p)[0]
    p += 2
    floats, ints = set(), set()
    sizes = {3: 4, 4: 4, 5: 8, 6: 8, 7: 2, 8: 2, 9: 4, 10: 4, 11: 4,
             12: 4, 15: 3, 16: 2, 17: 4, 18: 4, 19: 2, 20: 2}
    i = 1
    while i < count:
        tag = data[p]
        p += 1
        if tag == 1:
            ln = struct.unpack_from(">H", data, p)[0]
            p += 2 + ln
        elif tag == 4:
            floats.add(struct.unpack_from(">f", data, p)[0])
            p += 4
        elif tag == 3:
            ints.add(struct.unpack_from(">i", data, p)[0])
            p += 4
        elif tag in (5, 6):
            p += 8
            i += 1
        else:
            p += sizes[tag]
        i += 1
    return floats, ints


def main():
    # Bytecode field order: Blocks has 4 private predicate fields first.
    blocks_info = classfile.parse_class(
        JAR.read("net/minecraft/world/level/block/Blocks.class"))
    block_fields = [f["name"] for f in blocks_info["fields"]]
    assert block_fields[:4] == ["NOT_CLOSED_SHULKER", "NOT_EXTENDED_PISTON",
                                "NEAR_PLANE_INTERSECTS_OUTLINE",
                                "NEAR_PLANE_INTERSECTS_BOUNDS"]
    public = block_fields[4:]
    # Starter blocks all precede the first collection field (BED), so
    # field index == numeric registry id.
    assert public.index("BED") == 119
    expected_block_ids = {"AIR": 0, "STONE": 1, "GRASS_BLOCK": 8, "DIRT": 9,
                          "COBBLESTONE": 12, "OAK_PLANKS": 13, "BEDROCK": 36,
                          "SAND": 39, "OAK_LOG": 51, "OAK_LEAVES": 94,
                          "GLASS": 110}
    for name, idx in expected_block_ids.items():
        assert public.index(name) == idx, (name, public.index(name), idx)
    print("bytecode Blocks field order: starter ids", expected_block_ids)

    items_info = classfile.parse_class(
        JAR.read("net/minecraft/world/item/Items.class"))
    item_fields = [f["name"] for f in items_info["fields"]]
    # Five WeatheringCopperCollection fields (8 registrations each)
    # precede OAK_LOG; starter items before them index directly.
    assert item_fields.index("COPPER_BLOCK") == 132
    for name, idx in {"AIR": 0, "STONE": 1, "GRASS_BLOCK": 66, "DIRT": 67,
                      "COBBLESTONE": 74, "OAK_PLANKS": 75, "BEDROCK": 99,
                      "SAND": 100}.items():
        assert item_fields.index(name) == idx, name
    for name, field_idx, reg_id in [("OAK_LOG", 140, 175),
                                    ("OAK_LEAVES", 192, 227),
                                    ("GLASS", 208, 243)]:
        assert item_fields.index(name) == field_idx, name
        assert field_idx + 5 * 7 == reg_id
    print("bytecode Items field order: starter item ids verified "
          "(copper collections expand 1 field -> 8 registrations)")

    # Constant-pool evidence for starter property values.
    floats, ints = cp_numbers("net/minecraft/world/level/block/Blocks.class")
    for value in [1.5, 6.0, 0.6, 0.5, 3.0, -1.0, 3600000.0, 0.2, 0.3, 0.01]:
        assert any(abs(f - value) < 1e-6 for f in floats), f"float {value}"
    assert 14406560 in ints  # sand dust color
    print("Blocks constant pool: starter strength/dust constants present "
          "(2.0F is fconst_2 bytecode, not a CP entry)")
    _, map_ints = cp_numbers("net/minecraft/world/level/material/MapColor.class")
    for col in [8368696, 9923917, 7368816, 9402184, 16247203, 8476209]:
        assert col in map_ints, col
    # PLANT col 31744 fits sipush, so it is a bytecode immediate, not a
    # constant-pool entry; decompiled source is the evidence there.
    assert 31744 not in map_ints
    print("MapColor constant pool: starter colors present "
          "(PLANT 31744 is sipush bytecode)")
    prop_floats, _ = cp_numbers(
        "net/minecraft/world/level/block/state/BlockBehaviour$Properties.class")
    assert any(abs(f - 0.6) < 1e-6 for f in prop_floats)
    print("BlockBehaviour$Properties constant pool: friction 0.6F present")

    # JAR blockstate JSON variants vs ported state properties.
    def variants(name):
        data = json.loads(JAR.read(f"assets/minecraft/blockstates/{name}.json"))
        return sorted(data.get("variants", {}).keys())

    assert variants("grass_block") == ["snowy=false", "snowy=true"]
    assert variants("oak_log") == ["axis=x", "axis=y", "axis=z"]
    for name in ["air", "stone", "dirt", "cobblestone", "oak_planks",
                 "bedrock", "sand", "glass"]:
        assert variants(name) == [""], name
    # Oak leaves properties exist in code (LeavesBlock) but OG model
    # variants do not split on them.
    assert variants("oak_leaves") == [""]
    print("blockstate JSON variants match ported properties "
          "(leaves: code properties, single model variant)")

    # Decompiled starter chains contain the transcribed calls.
    blocks_src = (DEC / "net/minecraft/world/level/block/Blocks.java").read_text()
    for needle in [
        "Properties.of().replaceable().noCollision().noLootTable().air()",
        "strength(1.5F, 6.0F)",
        "mapColor(MapColor.GRASS).randomTicks().strength(0.6F).sound(BlockSoundSets.GRASS)",
        "mapColor(MapColor.DIRT).strength(0.5F).sound(BlockSoundSets.GRAVEL)",
        "strength(2.0F, 6.0F)",
        "strength(2.0F, 3.0F)",
        "strength(-1.0F, 3600000.0F)",
        "new SandBlock(new ColorRGBA(14406560), p)",
        "logProperties(MapColor.WOOD, MapColor.PODZOL, BlockSoundSets.WOOD)",
        "new TintedParticleLeavesBlock(0.01F, p), leavesProperties(BlockSoundSets.GRASS)",
        ".strength(0.3F)",
    ]:
        assert needle in blocks_src, needle
    print("decompiled Blocks starter chains match transcription")
    print("evidence_c1: ALL CHECKS PASSED")


if __name__ == "__main__":
    main()

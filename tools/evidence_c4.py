#!/usr/bin/env python3
"""C4 OG evidence checks from the supplied JAR only.

Verifies: lighting class family presence/member counts vs ledger;
constant-pool integers for DataLayer/LightEngine/QueueEntry/
SectionState/ChunkSkyLightSources/LevelLightEngine constants;
overworld dimension skylight flags; day timeline sky_light_level
keyframes; starter block definitions present. Algorithm semantics
traced from individually decompiled classes (research/decompiled/
c4, local only) — this script checks the machine-verifiable part.
Fails loudly on mismatch.
"""
import json
import struct
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))
from classfile import parse_class  # noqa: E402

JAR = zipfile.ZipFile(ROOT / "research" / "original" / "client.jar")
FAIL = []


def check(name, cond, detail=""):
    print(("PASS " if cond else "FAIL ") + name + (f" — {detail}" if detail else ""))
    if not cond:
        FAIL.append(name)


def cp_ints(internal):
    """Integer constants in a class constant pool."""
    data = JAR.read(internal + ".class")
    assert data[:4] == b"\xca\xfe\xba\xbe"
    count = struct.unpack(">H", data[8:10])[0]
    pos, ints, i = 10, set(), 1
    sizes = {7: 2, 8: 2, 16: 2, 19: 2, 20: 2, 9: 4, 10: 4, 11: 4,
             12: 4, 17: 4, 18: 4, 15: 3}
    while i < count:
        tag = data[pos]
        pos += 1
        if tag == 1:
            ln = struct.unpack(">H", data[pos:pos + 2])[0]
            pos += 2 + ln
        elif tag == 3:
            ints.add(struct.unpack(">i", data[pos:pos + 4])[0])
            pos += 4
        elif tag == 4:
            pos += 4
        elif tag in (5, 6):
            pos += 8
            i += 1
        else:
            pos += sizes[tag]
        i += 1
    return ints


def main():
    ledger = json.loads((ROOT / "port-ledger.json").read_text())
    by_name = {c["internal_name"]: c for c in ledger["classes"]}
    lighting = [n for n in by_name if "/lighting/" in n
                and not n.endswith("package-info")]
    check("24 lighting classes in ledger", len(lighting) == 24,
          str(len(lighting)))
    for name in sorted(lighting):
        info = parse_class(JAR.read(name + ".class"))
        check(f"{name.split('/')[-1]} members match ledger",
              len(info["fields"]) == len(by_name[name]["fields"])
              and len(info["methods"]) == len(by_name[name]["methods"]),
              f"f{len(info['fields'])} m{len(info['methods'])}")

    dl = cp_ints("net/minecraft/world/level/chunk/DataLayer")
    check("DataLayer SIZE 2048 / LAYER_SIZE 128 in CP",
          2048 in dl and 128 in dl)
    le = cp_ints("net/minecraft/world/level/lighting/LightEngine")
    check("LightEngine MAX_LEVEL 15 / MIN_QUEUE_SIZE 512 in CP",
          15 in le and 512 in le)
    qe = cp_ints("net/minecraft/world/level/lighting/LightEngine$QueueEntry")
    # Masks 1008/1024/2048 are compile-time inlined; CP holds only
    # the non-inlined shifts. Mask values from decompiled class.
    check("QueueEntry shifts 4/6 in CP (masks inlined)",
          qe == {4, 6}, str(sorted(qe)))
    ss = cp_ints(
        "net/minecraft/world/level/lighting/LayerLightSectionStorage$SectionState")
    check("SectionState HAS_DATA 32 / mask 31 in CP", 32 in ss and 31 in ss)
    dm = cp_ints("net/minecraft/world/level/lighting/DataLayerStorageMap")
    check("DataLayerStorageMap CACHE_SIZE 2 present", 2 in dm)
    lle = cp_ints("net/minecraft/world/level/lighting/LevelLightEngine")
    check("LevelLightEngine LIGHT_SECTION_PADDING 1 present", 1 in lle)

    dim = json.loads(JAR.read(
        "data/minecraft/dimension_type/overworld.json"))
    check("overworld has_skylight true", dim.get("has_skylight") is True)
    check("overworld ambient_light 0.0", dim.get("ambient_light") == 0.0)
    check("overworld no sky_light_level override",
          "sky_light_level" not in json.dumps(dim))

    day = json.loads(JAR.read("data/minecraft/timeline/day.json"))
    check("day timeline period 24000", day.get("period_ticks") == 24000
          or day.get("period") == 24000, str(day.keys()))
    text = json.dumps(day)
    check("day sky_light_level keyframes present",
          "sky_light_level" in text and "0.26666668" in text
          and "133" in text and "13670" in text)

    for name in ["air", "stone", "grass_block", "dirt", "cobblestone",
                 "oak_planks", "bedrock", "sand", "oak_log",
                 "oak_leaves", "glass"]:
        check(f"starter blockstate {name}",
              f"assets/minecraft/blockstates/{name}.json" in JAR.namelist()
              or name == "air")

    if FAIL:
        print(f"{len(FAIL)} FAILURES")
        sys.exit(1)
    print("all C4 evidence checks pass")


if __name__ == "__main__":
    main()

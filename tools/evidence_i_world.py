#!/usr/bin/env python3
"""Fix batch I stream 3 OG evidence checks (JAR data).

Asserts the data facts the I3 fixes rest on, against
the supplied 26.4.1 client JAR (local research only;
nothing proprietary is copied out):
- patch_grass_* placed predicates filter air only,
  with offset y trapezoid(-3,3) from WORLD_SURFACE_WG
  (so SimpleBlockFeature.canSurvive is the only
  ground check -- floating grass root cause);
- supports_vegetation = substrate_overworld +
  farmland; substrate = #dirt + #mud + #moss_blocks
  + #grass_blocks; supports_cactus = #sand;
- cave biome feature lists name the dripstone/
  sulfur/ice features audited as omitted+counted;
- simple_block/block_column/vegetation_patch
  configured-feature counts (omitted except the 3
  defined simple-block outputs).
Decompiled-class facts (canSurvive, popResource,
levelEvent 2019/2020 every 4 ticks, Library pools
25/5) were read from research/decompiled/i_world/
(local only) and are transcribed in code/tests.
"""
import collections
import json
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
JAR = ROOT / "research" / "original" / "client.jar"


def check(name, condition):
    print(f"{'PASS' if condition else 'FAIL'} {name}")
    if not condition:
        raise SystemExit(1)


def main():
    z = zipfile.ZipFile(JAR)

    def load(path):
        return json.loads(z.read(path))

    for patch in ("patch_grass_meadow", "patch_grass_plain",
                  "patch_grass_normal", "patch_red_shrub"):
        placed = load(f"data/minecraft/worldgen/placed_feature/{patch}.json")
        kinds = [m["type"] for m in placed["placement"]]
        check(f"{patch} heightmap WORLD_SURFACE_WG",
              any(m.get("heightmap") == "WORLD_SURFACE_WG"
                  for m in placed["placement"]))
        offset = next(m for m in placed["placement"]
                      if m["type"] == "minecraft:offset")
        check(f"{patch} offset y trapezoid -3..3",
              offset["y"]["min"] == -3 and offset["y"]["max"] == 3)
        predicate = placed["placement"][-1]["predicate"]
        check(f"{patch} final predicate air only",
              predicate == {"type": "minecraft:matching_block_tag",
                            "tag": "minecraft:air"})
        check(f"{patch} no would_survive modifier",
              "would_survive" not in json.dumps(placed))

    check("grass feature is simple_block short_grass",
          load("data/minecraft/worldgen/feature/grass.json") ==
          {"type": "minecraft:simple_block",
           "to_place": {"id": "minecraft:short_grass"}})
    check("supports_vegetation tag",
          load("data/minecraft/tags/block/supports_vegetation.json")["values"] ==
          ["#minecraft:substrate_overworld", "minecraft:farmland"])
    check("substrate_overworld tag",
          load("data/minecraft/tags/block/substrate_overworld.json")["values"] ==
          ["#minecraft:dirt", "#minecraft:mud",
           "#minecraft:moss_blocks", "#minecraft:grass_blocks"])
    check("supports_cactus = #sand",
          load("data/minecraft/tags/block/supports_cactus.json")["values"] ==
          ["#minecraft:sand"])
    check("sand tag has red_sand",
          "minecraft:red_sand" in
          load("data/minecraft/tags/block/sand.json")["values"])

    cave_expect = {
        "dripstone_caves": {"large_dripstone", "dripstone_cluster",
                            "pointed_dripstone", "amethyst_geode"},
        "sulfur_caves": {"sulfur_spike_cluster", "sulfur_spike",
                         "sulfur_pool", "rooted_sulfur_spring"},
        "ice_caves": {"large_icicle", "icicle_cluster",
                      "ice_crystals", "snow_layers", "ice_crevasse"},
    }
    for biome, expected in cave_expect.items():
        features = {f.split(":")[-1]
                    for step in load(
                        f"data/minecraft/worldgen/biome/{biome}.json"
                    )["features"]
                    for f in step}
        check(f"{biome} cave features present in JAR data",
              expected <= features)

    types = collections.Counter()
    for name in z.namelist():
        if name.startswith("data/minecraft/worldgen/feature/") \
                and name.endswith(".json"):
            types[load(name).get("type")] += 1
    check("39 simple_block configured features",
          types["minecraft:simple_block"] == 39)
    check("6 block_column configured features",
          types["minecraft:block_column"] == 6)
    check("6 vegetation_patch configured features",
          types["minecraft:vegetation_patch"] == 6)
    print("evidence_i_world: ALL PASS")


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""G8 evidence: world generation (biomes/carvers/features).

Verifies against the supplied 26.4.1 client JAR + project:
- worldgen data counts (biomes, placed features, carvers,
  noise settings, material rules/conditions, density
  functions, noises, structures)
- biome JSON shape (keys, 11 feature steps, carvers)
- placed-feature placement modifier types present
- carver configs (cave/cave_extra_underground/canyon)
- reachable placed features from overworld biomes
- material-rule graph reachable files from minecraft:overworld
- extraction prefixes + version bump needles in source
Prints ALL CHECKS PASSED with a count. No proprietary data is
copied into the repo; this reads the local research JAR.
"""
import json
import zipfile
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
jar = zipfile.ZipFile(ROOT / "research/original/client.jar")
names = jar.namelist()
checks = 0


def ok(cond, label):
    global checks
    assert cond, label
    checks += 1
    print("ok", label)


def load(name):
    return json.loads(jar.read(name).decode())


def under(prefix):
    return sorted(
        n for n in names if n.startswith(prefix) and n.endswith(".json")
    )


# --- data counts ---
biomes = under("data/minecraft/worldgen/biome/")
placed = under("data/minecraft/worldgen/placed_feature/")
carvers = under("data/minecraft/worldgen/carver/")
ok(len(biomes) == 68, f"68 biome JSON ({len(biomes)})")
ok(len(placed) == 299, f"299 placed-feature JSON ({len(placed)})")
ok(len(carvers) == 4, f"4 carver JSON ({len(carvers)})")
ok(len(under("data/minecraft/worldgen/noise_settings/")) == 7, "7 noise settings")
ok(len(under("data/minecraft/worldgen/material_rule/")) == 44, "44 material rules")
ok(len(under("data/minecraft/worldgen/material_condition/")) == 8,
   "8 material conditions")
ok(len(under("data/minecraft/worldgen/density_function/")) == 55,
   "55 density functions")
ok(len(under("data/minecraft/worldgen/noise/")) == 65, "65 noises")
ok(len(under("data/minecraft/worldgen/structure/")) +
   len(under("data/minecraft/worldgen/structure_set/")) == 73,
   "73 structure + set files (deferred, stated)")

# --- biome shape ---
plains = load("data/minecraft/worldgen/biome/plains.json")
ok(plains["temperature"] == 0.8 and plains["downfall"] == 0.4,
   "plains temp/downfall 0.8/0.4")
ok(len(plains["features"]) == 11, "plains 11 feature steps")
ok([len(s) for s in plains["features"]] == [0, 2, 1, 2, 0, 0, 29, 0, 2, 11, 1],
   "plains feature counts per step")
ok(plains["carvers"] == ["minecraft:cave",
                         "minecraft:cave_extra_underground",
                         "minecraft:canyon"], "plains carvers")
non_overworld = {"basalt_deltas", "crimson_forest", "end_barrens",
                 "end_highlands", "end_midlands", "nether_wastes",
                 "small_end_islands", "soul_sand_valley", "warped_forest",
                 "the_end", "the_void"}
for name in biomes:
    data = load(name)
    assert "temperature" in data and "downfall" in data, name
    if Path(name).stem not in non_overworld:
        assert len(data["features"]) == 11, name
ok(True, "overworld biomes: 11 steps; all 68 temperature/downfall")
desert = load("data/minecraft/worldgen/biome/desert.json")
ok(desert["temperature"] == 2.0 and desert["downfall"] == 0.0,
   "desert temp/downfall 2.0/0.0")
snowy = load("data/minecraft/worldgen/biome/snowy_plains.json")
ok(snowy["temperature"] == 0.0, "snowy plains temperature 0.0")

# --- placed feature modifiers ---
modifier_types = Counter()
configured_refs = set()
for name in placed:
    data = load(name)
    configured_refs.add(data["feature"])
    for modifier in data.get("placement", []):
        modifier_types[modifier["type"]] += 1
for expected in ["minecraft:biome", "minecraft:count", "minecraft:in_square",
                 "minecraft:heightmap", "minecraft:height_range",
                 "minecraft:rarity_filter", "minecraft:offset",
                 "minecraft:block_predicate_filter",
                 "minecraft:surface_water_depth_filter",
                 "minecraft:environment_scan",
                 "minecraft:count_on_every_layer",
                 "minecraft:noise_threshold_count",
                 "minecraft:noise_based_count",
                 "minecraft:surface_relative_threshold_filter",
                 "minecraft:fixed_placement"]:
    ok(modifier_types[expected] > 0, f"modifier present: {expected}")
ok(len(modifier_types) == 15, f"15 modifier types ({len(modifier_types)})")

# --- reachable from overworld biomes (exclude void/nether/end) ---
excluded = {"the_void", "nether_wastes", "crimson_forest", "warped_forest",
            "soul_sand_valley", "basalt_deltas", "the_end", "end_highlands",
            "end_midlands", "small_end_islands", "end_barrens"}
reachable_placed = set()
for name in biomes:
    biome_name = Path(name).stem
    if biome_name in excluded:
        continue
    data = load(name)
    for step in data["features"]:
        reachable_placed.update(step)
ok(len(reachable_placed) == 197,
   f"197 placed features reachable from overworld biomes ({len(reachable_placed)})")
placed_by_id = {}
for name in placed:
    placed_by_id["minecraft:" + Path(name).stem] = load(name)
reachable_configured = {
    placed_by_id[p]["feature"] for p in reachable_placed if p in placed_by_id
}
ok(len(reachable_configured) == 148,
   f"148 configured features reachable ({len(reachable_configured)})")

# --- carver configs ---
cave = load("data/minecraft/worldgen/carver/cave.json")
ok(cave["type"] == "minecraft:cave" and cave["probability"] == 0.15,
   "cave probability 0.15")
extra = load("data/minecraft/worldgen/carver/cave_extra_underground.json")
ok(extra["probability"] == 0.07, "cave_extra_underground probability 0.07")
canyon = load("data/minecraft/worldgen/carver/canyon.json")
ok(canyon["type"] == "minecraft:canyon" and canyon["probability"] == 0.01,
   "canyon probability 0.01")
ok(canyon["shape"]["width_smoothness"] == 3, "canyon width smoothness 3")

# --- material rule graph reachable from minecraft:overworld ---
def rule_refs(node, out):
    if isinstance(node, str):
        if node.startswith("minecraft:"):
            path = ("data/minecraft/worldgen/material_rule/"
                    + node.split(":", 1)[1] + ".json")
            if path in names:
                out.add(node)
    elif isinstance(node, dict):
        for value in node.values():
            rule_refs(value, out)
    elif isinstance(node, list):
        for item in node:
            rule_refs(item, out)


seen = set()
stack = ["minecraft:overworld"]
while stack:
    current = stack.pop()
    if current in seen:
        continue
    seen.add(current)
    path = "data/minecraft/worldgen/material_rule/" + current.split(":", 1)[1] + ".json"
    if path in names:
        refs = set()
        rule_refs(load(path), refs)
        stack.extend(refs)
print("material rules reachable from overworld:", len(seen), sorted(seen))
ok(len(seen) >= 10, "material rule graph reachable set non-trivial")

# --- source needles ---
client_data = (ROOT / "src/platform/client_data.rs").read_text()
for prefix in ["worldgen/biome/", "worldgen/placed_feature/",
               "worldgen/carver/"]:
    ok(prefix in client_data, f"extraction prefix {prefix}")
generator = (ROOT / "src/net/minecraft/world/level/levelgen/"
             "noise_based_chunk_generator.rs").read_text()
for needle in ["generate_chunk", "generate_carving_mask",
               "apply_biome_decoration", "Center-chunk-only"]:
    ok(needle in generator, f"generator: {needle}")
feature = (ROOT / "src/net/minecraft/world/level/levelgen/feature/"
           "feature.rs").read_text()
for needle in ["trees_plains", "ore_coal", "freeze_top_layer",
               "disk_sand", "spring"]:
    ok(needle in feature, f"feature dispatch: {needle}")

print(f"ALL CHECKS PASSED ({checks} checks)")

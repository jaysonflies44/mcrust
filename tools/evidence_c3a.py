#!/usr/bin/env python3
"""C3a OG evidence checks: bytecode constants + JAR data graph stats.

Verifies, from the supplied JAR only (no memory/wiki values):
  * bytecode constant-pool doubles/floats/strings for the C3a noise
    and density classes (BlendedNoise 684.412 / 0.99998474F / 12.75,
    NormalNoise 1.0181268882175227, PerlinNoise 0.2702247831245211,
    GradientNoise wrap constant, shift factors, node type ids);
  * overworld noise_settings JSON values (sea_level 63, min_y -64,
    height 384, legacy_random_source false, 8 router keys);
  * density graph enumeration for final_density / preliminary /
    chunk surface level with correct node semantics (constants only
    where a density function is expected; thresholds, spline
    locations/derivatives and scales are not nodes);
  * research/data_c3a extraction manifest matches the JAR bytes.
Fails loudly on any mismatch.
"""
import hashlib
import json
import struct
import sys
import zipfile
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
JAR = zipfile.ZipFile(ROOT / "research" / "original" / "client.jar")

FAIL = []


def check(name, cond, detail=""):
    print(("PASS " if cond else "FAIL ") + name + (f" — {detail}" if detail else ""))
    if not cond:
        FAIL.append(name)


def cp_values(class_path):
    """Return (ints, floats, doubles, strings) from the constant pool."""
    data = JAR.read(class_path)
    count = struct.unpack_from(">H", data, 8)[0]
    p = 10
    sizes = {3: 4, 4: 4, 7: 2, 8: 2, 9: 4, 10: 4, 11: 4,
             12: 4, 15: 3, 16: 2, 17: 4, 18: 4, 19: 2, 20: 2}
    ints, floats, doubles, strings = set(), set(), set(), set()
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
        elif tag == 4:
            floats.add(struct.unpack_from(">f", data, p)[0])
            p += 4
        elif tag == 5:
            p += 8
            i += 1
        elif tag == 6:
            doubles.add(struct.unpack_from(">d", data, p)[0])
            p += 8
            i += 1
        else:
            p += sizes[tag]
        i += 1
    return ints, floats, doubles, strings


LG = "net/minecraft/world/level/levelgen"
DF = LG + "/densityfunction"
SY = LG + "/synth"

# --- bytecode constants -------------------------------------------------
_, floats, doubles, strings = cp_values(f"{SY}/BlendedNoise.class")
check("BlendedNoise BASE_SCALE 684.412", 684.412 in doubles)
check("BlendedNoise LIMIT_FACTOR (double)0.99998474F",
      struct.unpack(">f", struct.pack(">f", 0.99998474))[0] in doubles)
check("BlendedNoise MAIN_FACTOR 12.75", 12.75 in doubles)
check("BlendedNoise NOISE_SEED terrain", "terrain" in strings)

_, _, doubles, _ = cp_values(f"{SY}/NormalNoise.class")
check("NormalNoise INPUT_FACTOR 1.0181268882175227",
      1.0181268882175227 in doubles)
check("NormalNoise TARGET_DEVIATION 1/3", 0.3333333333333333 in doubles)

_, _, doubles, _ = cp_values(f"{SY}/PerlinNoise.class")
check("PerlinNoise STANDARD_DEVIATION 0.2702247831245211",
      0.2702247831245211 in doubles)

_, _, doubles, _ = cp_values(f"{SY}/GradientNoise.class")
check("GradientNoise wrap 3.3554432E7", 3.3554432e7 in doubles)
check("GradientNoise offset scale 256.0", 256.0 in doubles)

_, floats, doubles, _ = cp_values(f"{SY}/SimplexNoise.class")
check("SimplexNoise STANDARD_DEVIATION 0.42544", 0.42544 in doubles)

_, _, _, strings = cp_values(f"{DF}/DensityFunctions.class")
for type_id in ["constant", "noise", "gradient", "shift_a", "shift_b",
                "shift", "pow", "spline", "lerp", "clamp",
                "range_choice", "interval_select", "cache",
                "blend_density", "upscale", "find_top_surface",
                "old_blended_noise", "end_outer_islands",
                "distance_to_point", "slice", "domain_warp"]:
    check(f"DensityFunctions registers {type_id}", type_id in strings)

_, _, _, strings = cp_values(f"{LG}/Noises.class")
for key in ["offset", "surface_swamp", "nether/temperature",
            "nether/vegetation", "continentalness", "cave_cheese"]:
    check(f"Noises key {key}", key in strings)

# --- overworld noise settings -------------------------------------------
settings = json.loads(JAR.read(
    "data/minecraft/worldgen/noise_settings/overworld.json"))
check("overworld sea_level 63", settings["sea_level"] == 63)
check("overworld noise min_y -64 height 384",
      settings["noise"] == {"min_y": -64, "height": 384},
      str(settings["noise"]))
check("overworld legacy_random_source false",
      settings["legacy_random_source"] is False)
check("overworld default_fluid water",
      settings["default_fluid"] == "minecraft:water")
check("overworld material_rule", settings["material_rule"] == "minecraft:overworld")
check("overworld router 8 keys",
      sorted(settings["noise_router"]) == [
          "chunk_surface_level", "continents", "depth", "erosion",
          "final_density", "ridges", "temperature", "vegetation"],
      str(sorted(settings["noise_router"])))
check("overworld aquifers keys",
      sorted(settings["aquifers"]) == [
          "barrier", "exclusion", "fluid_level_floodedness",
          "fluid_level_spread", "lava", "surface_level"])
check("overworld spawn_target 2 points", len(settings["spawn_target"]) == 2)

# --- density graph enumeration ------------------------------------------
# Child fields that hold density functions, per node type. Spline
# values are splines (constant or multipoint), not density nodes;
# spline coordinate is a density function. Thresholds / locations /
# derivatives / scales / bounds are numbers, never nodes.
CHILDREN = {
    "add": ["left", "right"], "sub": ["left", "right"],
    "mul": ["left", "right"], "div": ["left", "right"],
    "min": ["left", "right"], "max": ["left", "right"],
    "pow": ["base", "exponent"],
    "lerp": ["alpha", "first", "second"],
    "range_choice": ["input", "when_in_range", "when_out_of_range"],
    "interval_select": ["input"],  # + functions[]
    "find_top_surface": ["density", "upper_bound"],
    "noise": ["shift_x", "shift_y", "shift_z"],
}
UNARY = {"abs", "square", "cube", "sqrt", "half_negative",
         "quarter_negative", "reciprocal", "negate", "squeeze", "log",
         "sign", "clamp", "cache", "blend_density", "upscale"}


def load_df(ref):
    path = ref.split(":", 1)[1]
    return json.loads(JAR.read(
        f"data/minecraft/worldgen/density_function/{path}.json"))


class Graph:
    def __init__(self, expand_once=False):
        self.types = Counter()
        self.files = Counter()
        self.noises = Counter()
        self.nodes = 0
        self.expand_once = expand_once
        self.seen = set()

    def walk(self, node):
        if isinstance(node, (int, float)):
            self.types["constant"] += 1
            self.nodes += 1
            return
        if isinstance(node, str):
            self.files[node] += 1
            self.types["reference"] += 1
            self.nodes += 1
            if self.expand_once:
                if node in self.seen:
                    return
                self.seen.add(node)
            self.walk(load_df(node))
            return
        type_id = node["type"].split(":", 1)[1]
        self.types[type_id] += 1
        self.nodes += 1
        if type_id in ("noise", "shift_a", "shift_b", "shift"):
            self.noises[node["noise"]] += 1
        if type_id == "spline":
            self.walk_spline(node["spline"])
            return
        fields = list(CHILDREN.get(type_id, []))
        if type_id in UNARY:
            fields = ["input"]
        for field in fields:
            if field in node:
                self.walk(node[field])
        if type_id == "interval_select":
            for fn in node["functions"]:
                self.walk(fn)

    def walk_spline(self, spline):
        if isinstance(spline, (int, float)):
            return  # spline constant, not a density node
        self.walk(spline["coordinate"])
        for point in spline["points"]:
            self.walk_spline(point["value"])


for name, ref in [
        ("final_density", "minecraft:overworld/final_density"),
        ("preliminary_surface_level",
         "minecraft:overworld/preliminary_surface_level"),
        ("chunk_surface_level", "minecraft:overworld/chunk_surface_level")]:
    graph = Graph(expand_once=True)
    graph.walk(ref)
    print(f"GRAPH {name} (each file expanded once): nodes={graph.nodes} "
          f"types={dict(sorted(graph.types.items()))}")
    print(f"GRAPH {name}: files={len(graph.files)} "
          f"noises={len(graph.noises)} {sorted(graph.noises)}")
    check(f"{name} graph non-empty", graph.nodes > 10)

# Upscale configs + gradient axes across all density-function data.
upscale_configs = Counter()
gradient_axes = Counter()
noise_shapes = Counter()
for name in JAR.namelist():
    if not (name.startswith("data/minecraft/worldgen/density_function/")
            and name.endswith(".json")):
        continue
    doc = json.loads(JAR.read(name))

    def scan(node):
        if isinstance(node, dict):
            t = node.get("type", "")
            if t == "minecraft:upscale":
                upscale_configs[(
                    node["x"]["cell_size"], node["y"]["cell_size"],
                    node["z"]["cell_size"], node["x"]["mode"],
                    node["y"]["mode"], node["z"]["mode"])] += 1
            if t == "minecraft:gradient":
                gradient_axes[node["axis"]] += 1
            if t == "minecraft:noise":
                noise_shapes[tuple(sorted(node.keys()))] += 1
            for v in node.values():
                scan(v)
        elif isinstance(node, list):
            for v in node:
                scan(v)

    scan(doc)
print("upscale configs:", dict(upscale_configs))
print("gradient axes:", dict(gradient_axes))
print("noise node shapes:", {str(k): v for k, v in noise_shapes.items()})
check("upscale configs only 4/8/4 and 16/1/16 linear",
      set(upscale_configs) == {
          (4, 8, 4, "interpolate_linear", "interpolate_linear",
           "interpolate_linear"),
          (16, 1, 16, "interpolate_linear", "interpolate_linear",
           "interpolate_linear")})
check("gradient axis always y in data", set(gradient_axes) == {"y"})

# Noise parameter format sample.
cheese = json.loads(JAR.read("data/minecraft/worldgen/noise/cave_cheese.json"))
check("cave_cheese parameter shape",
      set(cheese) == {"base_octave", "octave_count", "base_amplitude",
                      "amplitude_modifiers"},
      str(sorted(cheese)))
noise_files = [n for n in JAR.namelist()
               if n.startswith("data/minecraft/worldgen/noise/")
               and n.endswith(".json")]
print(f"noise parameter files: {len(noise_files)}")

# --- extraction manifest --------------------------------------------------
manifest = ROOT / "research" / "data_c3a" / "MANIFEST.sha256"
if manifest.exists():
    bad = 0
    total = 0
    for line in manifest.read_text().splitlines():
        digest, name = line.split("  ", 1)
        total += 1
        if hashlib.sha256(JAR.read(name)).hexdigest() != digest:
            bad += 1
    check(f"data_c3a manifest matches JAR ({total} files)", bad == 0)
else:
    check("data_c3a manifest exists (run tools/extract_c3a_data.py)", False)

print(f"\n{'ALL PASS' if not FAIL else 'FAILURES: ' + str(FAIL)}")
sys.exit(1 if FAIL else 0)

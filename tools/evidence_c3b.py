#!/usr/bin/env python3
"""C3b OG evidence checks from the supplied JAR only.

Verifies: overworld noise_settings values (sea level, default fluid,
material rule, aquifers present, spawn targets); reachable material
rule graph from minecraft:overworld (files, node types, result
blocks, noises, temperature unreachable, bedrock/deepslate gradient
anchors); plains biome exists with temperature/downfall; extracted
research/data_c3a manifest matches JAR bytes; C3b class files exist
in the JAR. Fails loudly on mismatch.
"""
import hashlib
import json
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


def jar_json(path):
    return json.loads(JAR.read(path))


def main():
    settings = jar_json("data/minecraft/worldgen/noise_settings/overworld.json")
    check("sea_level 63", settings["sea_level"] == 63)
    check("default_fluid water", settings["default_fluid"] == "minecraft:water")
    check("material_rule overworld",
          settings["material_rule"] == "minecraft:overworld")
    check("noise min_y -64 height 384",
          settings["noise"]["min_y"] == -64 and settings["noise"]["height"] == 384)
    check("aquifers config present", "aquifers" in settings)
    check("legacy_random_source false",
          settings.get("legacy_random_source") is False)
    targets = settings["spawn_target"]
    check("spawn_target 2 points", len(targets) == 2)
    check("spawn continents [-0.11,1]",
          all(t["minecraft:overworld/continents"] == [-0.11, 1.0] for t in targets))
    check("spawn ridges split at 0.16",
          targets[0]["minecraft:overworld/ridges"] == [-1.0, -0.16]
          and targets[1]["minecraft:overworld/ridges"] == [0.16, 1.0])

    # Reachable material graph from minecraft:overworld.
    rule_files, condition_files = set(), set()
    node_types, result_blocks, noises = Counter(), Counter(), Counter()

    def walk(value):
        if isinstance(value, str):
            return
        if isinstance(value, list):
            for item in value:
                walk(item)
            return
        if not isinstance(value, dict):
            return
        node_type = value.get("type", "")
        if node_type:
            node_types[node_type] += 1
        if node_type == "minecraft:block":
            state = value["result_state"]
            result_blocks[state if isinstance(state, str) else state["Name"]] += 1
        if node_type == "minecraft:noise_threshold":
            noises[value["noise"]] += 1
        for key, item in value.items():
            if key == "then_run" or key == "sequence":
                walk_rule(item)
            elif key in ("if_true", "invert"):
                walk_condition(item)
            else:
                walk(item)

    def walk_rule(value):
        if isinstance(value, str):
            path = value.removeprefix("minecraft:")
            if path not in rule_files:
                rule_files.add(path)
                walk(jar_json(
                    f"data/minecraft/worldgen/material_rule/{path}.json"))
        elif isinstance(value, list):
            for item in value:
                walk_rule(item)
        else:
            walk(value)

    def walk_condition(value):
        if isinstance(value, str):
            path = value.removeprefix("minecraft:")
            if path not in condition_files:
                condition_files.add(path)
                walk(jar_json(
                    f"data/minecraft/worldgen/material_condition/{path}.json"))
        else:
            walk(value)

    walk_rule("minecraft:overworld")
    print(f"reachable rule files {len(rule_files)}: {sorted(rule_files)}")
    print(f"reachable condition files {len(condition_files)}: "
          f"{sorted(condition_files)}")
    print(f"node types {dict(sorted(node_types.items()))}")
    print(f"result blocks {dict(sorted(result_blocks.items()))}")
    print(f"noises {dict(sorted(noises.items()))}")
    check("temperature unreachable",
          node_types.get("minecraft:temperature", 0) == 0)
    check("bedrock result present", result_blocks["minecraft:bedrock"] >= 1)
    check("deepslate result present", result_blocks["minecraft:deepslate"] >= 1)
    check("grass_block result present",
          result_blocks["minecraft:grass_block"] >= 1)

    bedrock = jar_json("data/minecraft/worldgen/material_rule/bedrock_floor.json")
    gradient = bedrock["if_true"]
    check("bedrock gradient anchors",
          gradient["type"] == "minecraft:vertical_gradient"
          and gradient["random_name"] == "minecraft:bedrock_floor"
          and gradient["true_at_and_below"] == {"above_bottom": 0}
          and gradient["false_at_and_above"] == {"above_bottom": 5}
          and bedrock["then_run"]["result_state"] == "minecraft:bedrock")

    plains = jar_json("data/minecraft/worldgen/biome/plains.json")
    check("plains temperature 0.8 downfall 0.4",
          plains["temperature"] == 0.8 and plains["downfall"] == 0.4)

    # Extraction manifest matches JAR bytes.
    manifest = (ROOT / "research" / "data_c3a" / "MANIFEST.sha256").read_text()
    bad = []
    for line in manifest.splitlines():
        digest, name = line.split("  ", 1)
        if hashlib.sha256(JAR.read(name)).hexdigest() != digest:
            bad.append(name)
    check("data_c3a manifest matches JAR", not bad, f"{len(manifest.splitlines())} files")

    classes = [
        "net/minecraft/world/level/levelgen/NoiseChunk.class",
        "net/minecraft/world/level/levelgen/ChunkTerrainBuilder.class",
        "net/minecraft/world/level/levelgen/NoiseBasedChunkGenerator.class",
        "net/minecraft/world/level/levelgen/NoiseSpawnFinder.class",
        "net/minecraft/world/level/levelgen/Aquifer$NoiseBasedAquifer.class",
        "net/minecraft/world/level/levelgen/material/MaterialSystem.class",
        "net/minecraft/world/level/levelgen/material/MaterialRuleContext.class",
        "net/minecraft/server/level/PlayerSpawnFinder.class",
        "net/minecraft/core/QuartPos.class",
    ]
    names = set(JAR.namelist())
    for cls in classes:
        check(f"class {cls}", cls in names)

    if FAIL:
        print(f"FAILED: {FAIL}")
        sys.exit(1)
    print("evidence_c3b ALL PASS")


if __name__ == "__main__":
    main()

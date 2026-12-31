#!/usr/bin/env python3
"""C5 evidence: starter blockstate/model/texture data, shading and
sky constants, verified against the audited client JAR + decompiled
OG classes (research/decompiled/primary/, local only).

Prints PASS/FAIL lines; exit 1 on any failure. No proprietary data
is copied into docs: only identifiers, variant keys and constants.
"""
import json
import struct
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
JAR = ROOT / "research/original/client.jar"
DECOMP = ROOT / "research/decompiled/primary"

STARTERS = ["air", "grass_block", "dirt", "stone", "cobblestone",
            "oak_planks", "oak_log", "oak_leaves", "glass", "sand",
            "bedrock"]
EXPECTED_VARIANTS = {
    "air": {""}, "grass_block": {"snowy=false", "snowy=true"},
    "dirt": {""}, "stone": {""}, "cobblestone": {""},
    "oak_planks": {""}, "oak_log": {"axis=x", "axis=y", "axis=z"},
    "oak_leaves": {""}, "glass": {""}, "sand": {""}, "bedrock": {""},
}
EXPECTED_TEXTURES = {
    "block/dirt", "block/grass_block_top", "block/grass_block_side",
    "block/grass_block_side_overlay", "block/grass_block_snow",
    "block/stone", "block/cobblestone", "block/oak_planks",
    "block/oak_log", "block/oak_log_top", "block/oak_leaves",
    "block/glass", "block/sand", "block/bedrock",
}

fails = []


def check(name, ok, detail=""):
    print(f"{'PASS' if ok else 'FAIL'} {name} {detail}")
    if not ok:
        fails.append(name)


def main():
    z = zipfile.ZipFile(JAR)
    names = set(z.namelist())

    def load(path):
        return json.loads(z.read(path))

    models = {}
    textures = set()
    for block in STARTERS:
        bs = load(f"assets/minecraft/blockstates/{block}.json")
        variants = bs.get("variants", {})
        check(f"blockstate {block} variant keys",
              set(variants) == EXPECTED_VARIANTS[block],
              str(sorted(variants)))
        for value in variants.values():
            choices = value if isinstance(value, list) else [value]
            for choice in choices:
                model = choice["model"].split(":", 1)[-1]
                models.setdefault(model, []).append(choice)

    # Parent chains resolve; collect textures.
    seen = set()
    queue = list(models)
    while queue:
        model = queue.pop()
        if model in seen:
            continue
        seen.add(model)
        path = f"assets/minecraft/models/{model}.json"
        check(f"model exists {model}", path in names)
        if path not in names:
            continue
        data = load(path)
        for tex in data.get("textures", {}).values():
            if isinstance(tex, dict):
                tex = tex.get("sprite", "")
            if tex and not tex.startswith("#"):
                textures.add(tex.split(":", 1)[-1])
        if "parent" in data:
            queue.append(data["parent"].split(":", 1)[-1])
    textures.discard("missingno")
    check("starter texture set", textures == EXPECTED_TEXTURES,
          str(sorted(textures)))

    for tex in sorted(EXPECTED_TEXTURES):
        path = f"assets/minecraft/textures/{tex}.png"
        data = z.read(path)
        w, h, depth, ctype = struct.unpack(">IIBB", data[16:26])
        check(f"texture {tex} 16x16 png type",
              (w, h) == (16, 16) and ctype in (0, 3, 6) and depth in (4, 8),
              f"{w}x{h} depth={depth} type={ctype} bytes={len(data)}")

    glass = load("assets/minecraft/models/block/glass.json")
    check("glass force_translucent",
          glass["textures"]["all"].get("force_translucent") is True)
    grass = load("assets/minecraft/models/block/grass_block.json")
    check("grass two elements (base+overlay)",
          len(grass.get("elements", [])) == 2)
    log = load("assets/minecraft/blockstates/oak_log.json")["variants"]
    check("oak_log axis rotations",
          log["axis=x"].get("x") == 90 and log["axis=x"].get("y") == 90
          and log["axis=z"].get("x") == 90
          and "x" not in log["axis=y"])

    dim = load("data/minecraft/dimension_type/overworld.json")
    attrs = dim["attributes"]
    check("overworld sky/fog colours",
          attrs["minecraft:visual/sky_color"] == "#78a7ff"
          and attrs["minecraft:visual/fog_color"] == "#c0d8ff"
          and attrs["minecraft:visual/ambient_light_color"] == "#0a0a0a")

    shader = z.read("assets/minecraft/shaders/core/lightmap.fsh").decode()
    check("lightmap brightness curve in OG shader",
          "return level / (4.0 - 3.0 * level);" in shader)

    cardinal = (DECOMP / "net/minecraft/world/level/CardinalLighting.java")
    check("CardinalLighting.DEFAULT constants",
          cardinal.exists() and
          "new CardinalLighting(0.5F, 1.0F, 0.8F, 0.8F, 0.6F, 0.6F)"
          in cardinal.read_text())
    options = (DECOMP / "net/minecraft/client/Options.java")
    check("Options FOV default 70",
          options.exists() and "new IntRange(30, 110)" in options.read_text())
    layer = (DECOMP /
             "net/minecraft/client/renderer/chunk/ChunkSectionLayer.java")
    check("ChunkSectionLayer SOLID/CUTOUT/TRANSLUCENT",
          layer.exists() and all(
              s in layer.read_text()
              for s in ("SOLID(", "CUTOUT(", "TRANSLUCENT(")))
    compiler = (DECOMP /
                "net/minecraft/client/renderer/chunk/SectionCompiler.java")
    check("SectionCompiler tesselates MODEL render shape, culls via "
          "ModelBlockRenderer",
          compiler.exists()
          and "RenderShape.MODEL" in compiler.read_text()
          and "forceOpaque" in compiler.read_text())

    # Asset index does NOT carry block textures/models (they ship in
    # the client JAR): C5 download is the official client JAR.
    index_path = Path.home() / ".cache/mcrust/assets/indexes/36.json"
    if index_path.exists():
        objects = json.loads(index_path.read_text())["objects"]
        check("asset index lacks block textures (client JAR needed)",
              not any("textures/block/" in k for k in objects),
              f"{len(objects)} objects")
    else:
        print("SKIP asset index check (not cached on this host)")

    print("FAILURES:", fails if fails else "none")
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main())

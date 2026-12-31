#!/usr/bin/env python3
"""Stream J full biome audit: derived facts from the supplied
26.4.1 client JAR (identifiers/values only) + current code
dispatch/defined-block sets. Writes BIOME_AUDIT.md.
Local research tool; JAR contents are never redistributed."""
import json
import re
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
JAR = ROOT / "research/original/client.jar"

NETHER = {"nether_wastes", "soul_sand_valley", "crimson_forest",
          "warped_forest", "basalt_deltas"}
END = {"the_end", "small_end_islands", "end_midlands",
       "end_highlands", "end_barrens"}
MAPPED_TREES = {"birch", "birch_tall", "jungle_tree_no_vine", "swamp_oak",
                "birch_bees_0002_leaf_litter", "birch_bees_005",
                "super_birch_bees_0002"}


def defined_blocks():
    text = (ROOT / "src/net/minecraft/world/level/block/blocks.rs").read_text()
    seg = text[text.index("let block = match name {"):]
    return set(re.findall(r'^\s+"([a-z0-9_]+)" =>', seg, re.M))


def dispatched_features():
    text = (ROOT / "src/net/minecraft/world/level/levelgen/feature/feature.rs").read_text()
    names = set(re.findall(r'"([a-z0-9_]+)" =>', text))
    names |= set(re.findall(r'name == "([a-z0-9_]+)"', text))
    names |= set(re.findall(r'Sub::(?:Placed|Configured)\("([a-z0-9_]+)"\)', text))
    return names


def main():
    z = zipfile.ZipFile(JAR)
    names = z.namelist()
    biome_files = sorted(
        n for n in names
        if n.startswith("data/minecraft/worldgen/biome/") and n.endswith(".json"))
    biomes = {}
    for path in biome_files:
        name = Path(path).stem
        biomes[name] = json.loads(z.read(path))

    placed = {}
    for n in names:
        if n.startswith("data/minecraft/worldgen/placed_feature/") and n.endswith(".json"):
            data = json.loads(z.read(n))
            placed[Path(n).stem] = data.get("feature", "").removeprefix("minecraft:")

    rules = {}
    for n in names:
        if n.startswith("data/minecraft/worldgen/material_rule/") and n.endswith(".json"):
            key = n[len("data/minecraft/worldgen/material_rule/"):-len(".json")]
            rules[key] = json.loads(z.read(n))

    def rule_outputs(node, seen=None):
        """Block outputs reachable from a material rule node."""
        seen = seen or set()
        out = set()
        if isinstance(node, str):
            key = node.removeprefix("minecraft:")
            if key in rules and key not in seen:
                seen.add(key)
                out |= rule_outputs(rules[key], seen)
            return out
        if isinstance(node, dict):
            if node.get("type") == "minecraft:block":
                state = node.get("result_state", {})
                if isinstance(state, str):
                    out.add(state.removeprefix("minecraft:"))
                else:
                    out.add(state.get("Name", "").removeprefix("minecraft:"))
            if node.get("type") == "minecraft:bandlands":
                out.add("(clay bands)")
            for value in node.values():
                out |= rule_outputs(value, seen)
        elif isinstance(node, list):
            for value in node:
                out |= rule_outputs(value, seen)
        return out

    # Biome-specific surface rule from biome_surface sequence.
    specific = {}

    def walk_surface(node):
        if isinstance(node, dict):
            cond = node.get("if_true", {})
            if isinstance(cond, dict) and cond.get("type") == "minecraft:biome":
                targets = cond.get("biome_is", [])
                if isinstance(targets, str):
                    targets = [targets]
                for target in targets:
                    specific.setdefault(
                        target.removeprefix("minecraft:"),
                        node.get("then_run"))
            for value in node.values():
                walk_surface(value)
        elif isinstance(node, list):
            for value in node:
                walk_surface(value)

    walk_surface(rules["overworld/biome_surface"])
    default_outputs = rule_outputs(rules["overworld/biome_surface/default"])
    defined = defined_blocks()
    dispatched = dispatched_features()

    def colour(value):
        if value is None:
            return "—"
        if isinstance(value, int):
            return f"#{value & 0xFFFFFF:06x}"
        return str(value)

    lines = []
    lines.append("# Biome audit — stream J (26.4.1 JAR, derived facts)")
    lines.append("")
    lines.append(f"Biome JSONs in JAR: **{len(biomes)}** "
                 f"(overworld {len(biomes) - len(NETHER) - len(END) - 1}, "
                 f"nether {len(NETHER)}, end {len(END)}, the_void 1).")
    lines.append("")
    lines.append("Tint resolution is data-driven: `Biome::from_json` parses "
                 "effects overrides + sky/fog/water-fog attributes for every "
                 "biome; `get_grass/foliage/dry_foliage/water_color` fall back "
                 "to the grass/foliage/dry_foliage colormaps. Block tint "
                 "sources follow OG BlockColors (grass_block/short_grass "
                 "grass, oak_leaves foliage, spruce_leaves constant "
                 "#619961, leaf_litter dry foliage; poplar leaves untinted).")
    lines.append("")
    lines.append("Surface substitutions = biome-surface rule outputs with no "
                 "block definition (ChunkTerrainBuilder substitutes stone, "
                 "counted). Common overworld surface/underground outputs "
                 "(deepslate, gravel, sandstone family, …) apply to all "
                 "overworld biomes and are not repeated per row. Feature "
                 "scope counts distinct configured features named directly by "
                 "the biome's placed features (selector subfeatures not "
                 "expanded): implemented / mapped (counted) / omitted "
                 "(counted).")
    lines.append("")
    lines.append("| biome | dim | temp | down | precip | grass | foliage | dry | water | sky | fog | water_fog | carvers | features impl/map/omit | surface rule | surface substituted |")
    lines.append("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    totals = {"impl": 0, "map": 0, "omit": 0}
    for name in sorted(biomes):
        data = biomes[name]
        effects = data.get("effects", {})
        attrs = data.get("attributes", {})

        def attr(key):
            value = attrs.get(f"minecraft:visual/{key}")
            if isinstance(value, dict):
                value = value.get("argument", value)
            return colour(value)

        dim = ("nether" if name in NETHER else
               "end" if name in END else
               "void" if name == "the_void" else "overworld")
        raw_carvers = data.get("carvers", [])
        if isinstance(raw_carvers, str):
            raw_carvers = [raw_carvers]
        carvers = ",".join(
            c.removeprefix("minecraft:") for c in raw_carvers) or "—"
        configured = set()
        for step in data.get("features", []):
            for placed_id in step:
                configured.add(placed.get(placed_id.removeprefix("minecraft:"),
                                          placed_id.removeprefix("minecraft:")))
        impl = sorted(c for c in configured
                      if c in dispatched and c not in MAPPED_TREES)
        mapped = sorted(c for c in configured if c in MAPPED_TREES)
        omitted = sorted(c for c in configured if c not in dispatched)
        totals["impl"] += len(impl)
        totals["map"] += len(mapped)
        totals["omit"] += len(omitted)
        rule_ref = specific.get(name)
        if dim == "overworld":
            outputs = rule_outputs(rule_ref) if rule_ref else set()
            outputs |= default_outputs
            rule_label = (rule_ref.removeprefix("minecraft:")
                          if isinstance(rule_ref, str) else "default")
        elif dim == "nether":
            outputs = rule_outputs(rules["nether"])
            rule_label = "nether"
        elif dim == "end":
            outputs = rule_outputs(rules["end"])
            rule_label = "end"
        else:
            outputs = set()
            rule_label = "—"
        substituted = sorted(o for o in outputs
                             if o and o not in defined and o != "(clay bands)")
        lines.append(
            f"| {name} | {dim} | {data.get('temperature')} | "
            f"{data.get('downfall')} | {data.get('has_precipitation')} | "
            f"{colour(effects.get('grass_color'))} | "
            f"{colour(effects.get('foliage_color'))} | "
            f"{colour(effects.get('dry_foliage_color'))} | "
            f"{colour(effects.get('water_color'))} | {attr('sky_color')} | "
            f"{attr('fog_color')} | {attr('water_fog_color')} | {carvers} | "
            f"{len(impl)}/{len(mapped)}/{len(omitted)} | {rule_label} | "
            f"{', '.join(substituted) or '—'} |")
    lines.append("")
    lines.append(f"Feature-scope totals across biomes (distinct per biome, "
                 f"summed): implemented {totals['impl']}, mapped "
                 f"{totals['map']}, omitted {totals['omit']}.")
    lines.append("")
    lines.append("## dappled_forest (Jayson's orange biome)")
    lines.append("")
    lines.append("Orange terrain is the OG grass tint #df6827 on grass_block, "
                 "not substituted orange blocks. Surface: coarse_dirt "
                 "patches (small_patch noise >= 1.2), else grass_block / "
                 "dirt underwater. Step-9 features: glow_lichen (omitted, "
                 "counted), trees_dappled_forest (poplar selector "
                 "red 200 / orange 240 / yellow 90 / spruce 27 / fallen "
                 "poplar 120), brown_mushroom_dappled_forest, "
                 "patch_red_shrub, patch_grass_forest — all implemented "
                 "except glow_lichen and the shelf_mushroom decorator "
                 "(block undefined, omitted+counted).")
    lines.append("")
    out = ROOT / "BIOME_AUDIT.md"
    out.write_text("\n".join(lines) + "\n")
    print(f"wrote {out} biomes={len(biomes)} totals={totals}")


if __name__ == "__main__":
    main()

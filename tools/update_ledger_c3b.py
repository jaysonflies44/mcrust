#!/usr/bin/env python3
"""C3b ledger update: terrain fill + material rules + aquifer +
spawn classes TESTED_PARTIAL with reconciling member accounting;
C3a classes extended with the volume path get refreshed
c3b_member_accounting. Phase 8 subphases 8.4-8.6/8.12 partial.

Accounting rules (auditable, conservative): a member counts as
ported unless in the global deferred set (codecs, record/enum
boilerplate, synthetic lambdas) or the per-class override deferred
set. Subset classes (ChunkGenerator, PlayerSpawnFinder,
NoiseBasedChunkGenerator, MaterialRules, Climate) use explicit
ported sets. Idempotent. Parity stays NOT_STARTED everywhere.
"""
import json
import os
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EVIDENCE = ("C3b 2026-12-30: decompiled individually (Vineflower 1.12.0, "
            "research/decompiled/c3b/ local only), bytecode/data-checked "
            "via tools/evidence_c3b.py (settings values, reachable "
            "material graph 39 rule + 7 condition files, bedrock "
            "gradient, plains biome, manifest); tests "
            "tests/c3b_terrain.rs, tests/c3b_spawn.rs, "
            "tests/c3b_volume.rs (determinism, bedrock layers, "
            "histograms, heightmaps, spawn above sea level; "
            "transcription-derived, not a Java oracle). "
            "TESTED_PARTIAL, not parity.")

DEFER_METHODS = {"codec", "equals", "hashCode", "toString", "valueOf",
                 "$values", "<clinit>"}
DEFER_FIELDS = {"CODEC", "DIRECT_CODEC", "$VALUES"}

# internal -> (deferred fields, deferred methods, reason)
OVERRIDES = {
    "net/minecraft/world/level/biome/Climate":
        ({"DEBUG_SLOW_BIOME_SEARCH", "PARAMETER_COUNT"},
         {"target", "parameters"},
         "quantize/unquantize only; ParameterList/RTree/Sampler/"
         "TargetPoint deferred with biome system (8.4)"),
    "net/minecraft/world/level/levelgen/densityfunction/DensityVolume":
        (set(), {"intersects", "containsBlockRelative"},
         "BoundingBox overloads deferred (coordinate intersects_box "
         "provided); record accessors are fields"),
    "net/minecraft/world/level/levelgen/NoiseChunk":
        ({"randomState", "bufferPool", "samplerContext"}, {"close"},
         "buffer pool/arena + close deferred (allocation, values "
         "identical); sampler fields non-blended defaults"),
    "net/minecraft/world/level/levelgen/ChunkTerrainBuilder":
        ({"DISABLED_MATERIAL_RULE", "surfaceExtensions", "mutablePos"},
         {"createBlockColumn"},
         "carving mask absent (carvers deferred); surface extensions "
         "not triggered for fixed plains; fluid/non-starter placement "
         "mapping counted in FillReport"),
    "net/minecraft/world/level/levelgen/material/MaterialSystem":
        (set(), {"surfaceExtensions"},
         "SurfaceExtensions deferred (not triggered for plains); "
         "block states as identifiers"),
    "net/minecraft/world/level/levelgen/material/MaterialRuleContext":
        ({"randomState", "biomeGetter", "pos", "biome"},
         {"getNoiseSampler"},
         "fixed plains biome resolver; getNoiseSampler split 2d/3d; "
         "RandomState via Shared + sampler set"),
    "net/minecraft/world/level/levelgen/material/condition/TemperatureCondition":
        (set(), {"compile"},
         "compile deferred: Biome.coldEnoughToSnow (8.4); unreachable "
         "in overworld material graph (evidence_c3b)"),
    "net/minecraft/world/level/levelgen/Aquifer$NoiseBasedAquifer":
        ({"X_SPACING_SHIFT", "Z_SPACING_SHIFT", "MIN_CELL_SAMPLE_X",
          "MIN_CELL_SAMPLE_Y", "MIN_CELL_SAMPLE_Z", "MAX_CELL_SAMPLE_X",
          "MAX_CELL_SAMPLE_Y", "MAX_CELL_SAMPLE_Z",
          "FLOWING_UPDATE_SIMULARITY"}, set(),
         "shift/min/max sample constants folded into grid helpers; "
         "fluid results as identifiers, placement omits fluids"),
}

# Explicit ported sets for subset classes: internal -> (fields, methods)
PORTED_ONLY = {
    "net/minecraft/world/level/chunk/ChunkGenerator":
        (set(), {"getOrigin", "getSpawnHeight", "getFirstFreeHeight",
                 "getFirstOccupiedHeight"}),
    "net/minecraft/server/level/PlayerSpawnFinder":
        (set(), {"getLevelRespawnPos", "getSpawnPosInChunk"}),
    "net/minecraft/world/level/levelgen/NoiseBasedChunkGenerator":
        ({"settings", "globalFluidPicker"},
         {"<init>", "createFluidPicker", "createNoiseChunk",
          "chunkVolume", "getOrigin", "generatorSettings",
          "getBaseColumn", "buildTerrain", "getGenDepth",
          "getSeaLevel", "getMinY"}),
    "net/minecraft/world/level/levelgen/material/MaterialRules":
        (set(), set()),
}
SUBSET_REASONS = {
    "net/minecraft/world/level/chunk/ChunkGenerator":
        "subset only: origin/spawn-height/first-free-height; biome "
        "source, structures, features, carvers, decoration, mobs, "
        "codec deferred",
    "net/minecraft/server/level/PlayerSpawnFinder":
        "subset only: getSpawnPosInChunk/getLevelRespawnPos adapted "
        "to generated chunk + fluid tops; async finder, respawn "
        "radius, collision, border, game rules deferred",
    "net/minecraft/world/level/levelgen/NoiseBasedChunkGenerator":
        "subset: fluid picker, noise chunk, origin, base column, "
        "buildTerrain fill, gen depth/sea/minY; codec, biome "
        "source/resolver, carvers, debug info, mobs deferred; "
        "material rule + fixed plains biome supplied by caller",
    "net/minecraft/world/level/levelgen/material/MaterialRules":
        "codec dispatch realised as JSON loader (rule_from_json/"
        "condition_from_json); bootstrap/register + datagen builder "
        "helpers deferred (data-driven from JAR JSON)",
}

DEFAULT_REASON = ("codecs/record-enum boilerplate deferred; semantics "
                  "exact for C3b scope (see class docs)")


def c3b_files():
    files = [
        "src/net/minecraft/core/quart_pos.rs",
        "src/net/minecraft/world/level/biome/climate.rs",
        "src/net/minecraft/world/level/biome/climate__parameter.rs",
        "src/net/minecraft/world/level/levelgen/densityfunction/density_volume.rs",
        "src/net/minecraft/world/level/levelgen/densityfunction/density_buffer.rs",
        "src/net/minecraft/world/level/levelgen/placement/cave_surface.rs",
        "src/net/minecraft/server/level/player_spawn_finder.rs",
        "src/net/minecraft/world/level/chunk/chunk_generator.rs",
    ]
    for name in ["aquifer", "aquifer___1", "aquifer__fluid_picker",
                 "aquifer__fluid_status", "aquifer__noise_based_aquifer",
                 "noise_column", "noise_chunk", "chunk_terrain_builder",
                 "noise_based_chunk_generator", "noise_spawn_finder",
                 "noise_spawn_finder__result"]:
        files.append(f"src/net/minecraft/world/level/levelgen/{name}.rs")
    for root, _dirs, names in os.walk(
            ROOT / "src/net/minecraft/world/level/levelgen/material"):
        for name in sorted(names):
            if name.endswith(".rs") and name != "mod.rs":
                files.append(str(Path(root, name).relative_to(ROOT)))
    return files


# C3a-deferred members implemented in C3b (volume path etc.).
NOW_PORTED = {"sampleVolume", "sampleVolumeNaive", "doUpscale",
              "fillCell", "fillCellZy", "fillCellY",
              "getCellSampleVolume", "upscale", "sampleAndUpscale",
              "sampleAndUpscaleFallback", "selectSampler",
              "sampleFitness", "materialSystem"}


def main():
    path = ROOT / "port-ledger.json"
    led = json.loads(path.read_text())
    by_dest = {c.get("rust_destination"): c for c in led["classes"]}
    total_fields = total_methods = 0
    for dest in c3b_files():
        cls = by_dest[dest]
        internal = cls["internal_name"]
        if internal in PORTED_ONLY:
            ported_f, ported_m = PORTED_ONLY[internal]
            reason = SUBSET_REASONS[internal]
            fields_ported = [f[0] + f[1] for f in cls["fields"]
                             if f[0] in ported_f]
            fields_deferred = [{"name": f[0], "descriptor": f[1],
                                "reason": reason}
                               for f in cls["fields"]
                               if f[0] not in ported_f]
            methods_ported = [m[0] + m[1] for m in cls["methods"]
                              if m[0] in ported_m]
            methods_deferred = [{"name": m[0], "descriptor": m[1],
                                 "reason": reason}
                                for m in cls["methods"]
                                if m[0] not in ported_m]
        else:
            extra_f, extra_m, reason = OVERRIDES.get(
                internal, (set(), set(), DEFAULT_REASON))
            defer_f = DEFER_FIELDS | extra_f
            defer_m = DEFER_METHODS | extra_m

            def is_deferred(name):
                return name in defer_m or name.startswith("lambda$")

            fields_ported = [f[0] + f[1] for f in cls["fields"]
                             if f[0] not in defer_f]
            fields_deferred = [{"name": f[0], "descriptor": f[1],
                                "reason": reason}
                               for f in cls["fields"] if f[0] in defer_f]
            methods_ported = [m[0] + m[1] for m in cls["methods"]
                              if not is_deferred(m[0])]
            methods_deferred = [{"name": m[0], "descriptor": m[1],
                                 "reason": reason}
                                for m in cls["methods"]
                                if is_deferred(m[0])]
        assert len(fields_ported) + len(fields_deferred) == len(cls["fields"])
        assert len(methods_ported) + len(methods_deferred) == len(cls["methods"])
        cls["status"] = "TESTED_PARTIAL"
        cls["implementation_status"] = "TESTED_PARTIAL"
        cls["test_status"] = "TESTED_PARTIAL"
        cls["parity_status"] = "NOT_STARTED"
        cls["evidence"] = EVIDENCE + f" Deferred: {reason}."
        cls["destination_created"] = True
        cls["c3b_member_accounting"] = {
            "fields_ported": fields_ported,
            "fields_deferred": fields_deferred,
            "methods_ported": methods_ported,
            "methods_deferred": methods_deferred,
        }
        total_fields += len(fields_ported)
        total_methods += len(methods_ported)
        print(internal, f"fields {len(fields_ported)}/{len(cls['fields'])}",
              f"methods {len(methods_ported)}/{len(cls['methods'])}")

    # Refresh accounting for C3a classes extended in C3b.
    extended = 0
    for cls in led["classes"]:
        acc = cls.get("c3a_member_accounting")
        if not acc or "c3b_member_accounting" in cls:
            continue
        moved = [m for m in acc["methods_deferred"]
                 if m["name"] in NOW_PORTED]
        moved_fields = [f for f in acc["fields_deferred"]
                        if f["name"] in NOW_PORTED]
        # Aquifer$Config.create is the one 'create' now ported.
        if cls["internal_name"].endswith("Aquifer$Config"):
            moved += [m for m in acc["methods_deferred"]
                      if m["name"] == "create"]
        if not moved and not moved_fields:
            continue
        new_acc = {
            "fields_ported": acc["fields_ported"] + [
                f["name"] + f["descriptor"] for f in moved_fields],
            "fields_deferred": [f for f in acc["fields_deferred"]
                                if f not in moved_fields],
            "methods_ported": acc["methods_ported"] + [
                m["name"] + m["descriptor"] for m in moved],
            "methods_deferred": [m for m in acc["methods_deferred"]
                                 if m not in moved],
        }
        assert len(new_acc["fields_ported"]) + len(
            new_acc["fields_deferred"]) == len(cls["fields"])
        assert len(new_acc["methods_ported"]) + len(
            new_acc["methods_deferred"]) == len(cls["methods"])
        cls["c3b_member_accounting"] = new_acc
        cls["evidence"] = cls.get("evidence", "") + (
            " C3b: volume/aquifer/spawn members ported "
            "(c3b_member_accounting).")
        extended += 1
    print(f"extended C3a classes refreshed: {extended}")

    counts = {}
    for c in led["classes"]:
        counts[c["status"]] = counts.get(c["status"], 0) + 1
    led["counts_by_status"] = counts
    led["milestone"] = ("B PARTIALLY_COMPLETE; C IN_PROGRESS — "
                        "C1+C2+C3a+C3b done 2026-12-30 (registries/"
                        "starter content; chunks/sections/palettes/"
                        "heightmaps; noise+density+RandomState; "
                        "terrain fill/material rules/aquifer/spawn), "
                        "C4 next; D NOT_STARTED")
    path.write_text(json.dumps(led, indent=1))
    print("counts", counts)
    print(f"C3b new ported members: fields {total_fields}, "
          f"methods {total_methods}")

    ppath = ROOT / "phase-ledger.json"
    ph = json.loads(ppath.read_text())
    touched = {
        "8.3": ("Density graph + volume evaluation (sampleVolume/"
                "upscale cell interpolation, OG Y-step rounding); "
                "chunk fill ~75ms release host vs 3.72s point sampling",
                ["optimizer rewrite rules", "buffer arena/pooling",
                 "rewriteChildren"]),
        "8.4": ("Fixed biome minecraft:plains (verified in JAR data); "
                "Climate quantize/Parameter + spawn-target fitness; "
                "biome conditions evaluated for plains via possible-"
                "biomes optimisation",
                ["biome source/selection", "climate sampler/RTree",
                 "full biome set", "temperature condition"]),
        "8.5": ("NoiseChunk volume fill into C2 chunks, NoiseBased-"
                "Aquifer substance, ChunkTerrainBuilder column fill, "
                "heightmap priming all six types; deterministic, "
                "chunk-alone == grid tested",
                ["carvers", "fluid block placement/flow/scheduling",
                 "surface extensions", "non-starter block substitution "
                 "until definitions land"]),
        "8.6": ("Data-driven material rules: reachable overworld graph "
                "(39 rule + 7 condition files) parsed from JAR JSON; "
                "bedrock gradient, stone depth, water, noise "
                "threshold, biome, ore-vein rules evaluated",
                ["temperature condition", "non-starter surface blocks "
                 "substituted+counted", "bandlands unreachable for plains"]),
        "8.12": ("NoiseSpawnFinder radial search + spawn_target fitness, "
                 "getOrigin, 11x11 spiral + PlayerSpawnFinder subset; "
                 "spawn solid above sea level for tested seeds",
                 ["biome validation", "structure checks", "bonus chest",
                  "respawn radius/collision", "world border/game rules"]),
    }
    for phase in ph["phases"]:
        for sub in phase["subphases"]:
            if sub["id"] in touched:
                ev, remaining = touched[sub["id"]]
                sub["status"] = "PARTIALLY_COMPLETE"
                sub["parity_evidence"] = "C3b 2026-12-30: " + ev
                sub["remaining_work"] = remaining
                sub["tests"] = ["tests/c3b_terrain.rs",
                                "tests/c3b_spawn.rs",
                                "tests/c3b_volume.rs",
                                "tools/evidence_c3b.py"]
        statuses = [s["status"] for s in phase["subphases"]]
        if all(s in ("COMPLETE", "NOT_APPLICABLE") for s in statuses):
            phase["status"] = "COMPLETE"
        elif all(s == "NOT_STARTED" for s in statuses):
            phase["status"] = "NOT_STARTED"
        else:
            phase["status"] = "PARTIALLY_COMPLETE"
    ph["milestones"]["C_first_playable_base"] = (
        "IN_PROGRESS — C1+C2+C3a+C3b done 2026-12-30, C4 (sky/block "
        "lighting) next; stop before D")
    ppath.write_text(json.dumps(ph, indent=1))
    print("phase 8:", [(p["id"], p["status"]) for p in ph["phases"]
                       if p["id"] == 8])


if __name__ == "__main__":
    main()

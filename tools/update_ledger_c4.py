#!/usr/bin/env python3
"""C4 ledger update: sky/block lighting classes TESTED_PARTIAL
with reconciling member accounting. Phase 9.1-9.5 partial.

Accounting rules (auditable, conservative): a member counts as
ported unless in the global deferred set (codecs, record/enum
boilerplate, synthetic lambdas) or the per-class override deferred
set. Subset classes (Level, LevelReader, BlockAndLightGetter) use
explicit ported sets. Idempotent. Parity stays NOT_STARTED.
"""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EVIDENCE = ("C4 2026-12-30: decompiled individually (Vineflower "
            "1.12.0, research/decompiled/c4/ local only), "
            "bytecode/data-checked via tools/evidence_c4.py "
            "(member counts, CP constants, dimension skylight, "
            "day timeline keyframes); tests tests/c4_lighting.rs "
            "(open sky 15, roof decay, glass/leaves transmission, "
            "cave darkness, relight place/remove, section "
            "boundary, neighbour border, generated chunk; "
            "transcription-derived, not a Java oracle). "
            "TESTED_PARTIAL, not parity.")

DEFER_METHODS = {"codec", "equals", "hashCode", "toString", "valueOf",
                 "$values", "<clinit>"}
DEFER_FIELDS = {"CODEC", "DIRECT_CODEC", "$VALUES"}

# internal -> (deferred fields, deferred methods, reason)
OVERRIDES = {
    "net/minecraft/world/level/lighting/LightEngine":
        ({"chunkSource"}, set(),
         "chunkSource passed per call (ownership); queue-based "
         "engine exact; shape occlusion empty for starter blocks "
         "(useShapeForLightOcclusion false), merged-face 16 path "
         "deferred with VoxelShape"),
    "net/minecraft/world/level/lighting/LayerLightSectionStorage":
        ({"chunkSource"}, set(),
         "single struct serves sky+block layers (hooks matched on "
         "layer); chunkSource passed to swapSectionMap"),
    "net/minecraft/world/level/lighting/DataLayerStorageMap":
        ({"lastSections"}, set(),
         "2-entry cache keys only; values read from map "
         "(behaviour identical, no aliasing)"),
    "net/minecraft/world/level/lighting/ChunkSkyLightSources":
        ({"mutablePos1", "mutablePos2"}, set(),
         "mutable pos scratch realised as locals; fillFrom/update "
         "take chunk/state closure"),
    "net/minecraft/world/level/lighting/SkyLightEngine":
        ({"mutablePos"}, set(),
         "mutable pos scratch realised as locals; "
         "setLightEnabled takes chunk source (trait adaptation)"),
    "net/minecraft/world/level/lighting/SpatialLongSet$InternalMap":
        (set(), set(),
         "insertion-ordered entries adaptation; no in-JAR caller "
         "found in 26.4.1"),
    "net/minecraft/world/level/chunk/LightChunkGetter":
        (set(), {"getLevel"},
         "getLevel deferred (no Level type yet); LightChunks "
         "map implementation provided"),
}

PORTED_ONLY = {
    "net/minecraft/world/level/Level":
        ({"skyDarken", "MAX_BRIGHTNESS"},
         {"updateSkyBrightness", "getSkyDarken", "isBrightOutside",
          "isDarkOutside"}),
    "net/minecraft/world/level/LevelReader":
        (set(),
         {"getMaxLocalRawBrightness", "getEffectiveSkyBrightness",
          "canSeeSkyFromBelowWater"}),
    "net/minecraft/world/level/BlockAndLightGetter":
        (set(), {"getBrightness", "getRawBrightness", "canSeeSky"}),
}
SUBSET_REASONS = {
    "net/minecraft/world/level/Level":
        "subset only: SkyBrightness (skyDarken formula, bright/"
        "dark outside, day timeline constants); full Level "
        "deferred to later phases",
    "net/minecraft/world/level/LevelReader":
        "subset only: brightness defaults; chunk/biome/registry "
        "surface deferred",
    "net/minecraft/world/level/BlockAndLightGetter":
        "subset only: brightness defaults; getLightEngine "
        "deferred (engine passed explicitly)",
}
DEFAULT_REASON = ("codecs/record-enum boilerplate deferred; semantics "
                  "exact for C4 scope (see class docs)")


def c4_classes(by_name):
    names = [n for n in by_name if "/lighting/" in n
             and not n.endswith("package-info")]
    names += ["net/minecraft/world/level/LightLayer",
              "net/minecraft/world/level/chunk/DataLayer",
              "net/minecraft/world/level/chunk/LightChunk",
              "net/minecraft/world/level/chunk/LightChunkGetter",
              "net/minecraft/world/level/Level",
              "net/minecraft/world/level/LevelReader",
              "net/minecraft/world/level/BlockAndLightGetter"]
    return sorted(names)


def main():
    path = ROOT / "port-ledger.json"
    led = json.loads(path.read_text())
    by_name = {c["internal_name"]: c for c in led["classes"]}
    total_fields = total_methods = 0
    for internal in c4_classes(by_name):
        cls = by_name[internal]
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
        cls["c4_member_accounting"] = {
            "fields_ported": fields_ported,
            "fields_deferred": fields_deferred,
            "methods_ported": methods_ported,
            "methods_deferred": methods_deferred,
        }
        total_fields += len(fields_ported)
        total_methods += len(methods_ported)
        print(internal, f"fields {len(fields_ported)}/{len(cls['fields'])}",
              f"methods {len(methods_ported)}/{len(cls['methods'])}")

    counts = {}
    for c in led["classes"]:
        counts[c["status"]] = counts.get(c["status"], 0) + 1
    led["counts_by_status"] = counts
    led["milestone"] = ("B PARTIALLY_COMPLETE; C IN_PROGRESS — "
                        "C1+C2+C3a+C3b+C4 done 2026-12-30 "
                        "(registries/starter content; chunks/"
                        "sections/palettes/heightmaps; noise+"
                        "density+RandomState; terrain fill/material "
                        "rules/aquifer/spawn; sky/block lighting), "
                        "C5 next; D NOT_STARTED")
    path.write_text(json.dumps(led, indent=1))
    print("counts", counts)
    print(f"C4 new ported members: fields {total_fields}, "
          f"methods {total_methods}")

    ppath = ROOT / "phase-ledger.json"
    ph = json.loads(ppath.read_text())
    touched = {
        "9.1": ("Queue-based LightEngine (26.4.1), DataLayer nibble "
                "storage, LayerLightSectionStorage sky/block layers, "
                "section states/neighbour counts, visible/updating "
                "maps",
                ["VoxelShape merged-face occlusion (starter shapes "
                 "empty)", "debug rendering"]),
        "9.2": ("ChunkSkyLightSources columns, SkyLightEngine "
                "increase/decrease, empty-section propagation, "
                "setLightEnabled source fill; open sky 15, roof/"
                "glass/leaves fixtures pass",
                ["fluid light interaction (9.6/9.7)",
                 "ChunkMap load-order integration"]),
        "9.3": ("BlockLightEngine emission/increase/decrease exact; "
                "all starter blocks emission 0 (traced), algorithm "
                "verified via synthetic emissive fixture",
                ["emissive block definitions beyond starter set"]),
        "9.4": ("checkBlock relight path (place/remove), section "
                "boundaries, neighbour chunk borders, runLightUpdates "
                "to quiescence; light_area integration radius stated",
                ["async/threaded light scheduling",
                 "neighbor update notifications beyond relight"]),
        "9.5": ("queueSectionData/getDataLayerData/retainData "
                "subset; skyDarken formula + day timeline constants",
                ["light data persistence format (Phase 12/15)",
                 "timeline interpolation (9.9)"]),
    }
    for phase in ph["phases"]:
        for sub in phase["subphases"]:
            if sub["id"] in touched:
                ev, remaining = touched[sub["id"]]
                sub["status"] = "PARTIALLY_COMPLETE"
                sub["parity_evidence"] = "C4 2026-12-30: " + ev
                sub["remaining_work"] = remaining
                sub["tests"] = ["tests/c4_lighting.rs",
                                "tools/evidence_c4.py"]
        statuses = [s["status"] for s in phase["subphases"]]
        if all(s in ("COMPLETE", "NOT_APPLICABLE") for s in statuses):
            phase["status"] = "COMPLETE"
        elif all(s == "NOT_STARTED" for s in statuses):
            phase["status"] = "NOT_STARTED"
        else:
            phase["status"] = "PARTIALLY_COMPLETE"
    ph["milestones"]["C_first_playable_base"] = (
        "IN_PROGRESS — C1+C2+C3a+C3b+C4 done 2026-12-30, C5 "
        "(meshing/rendering) next; stop before D")
    ppath.write_text(json.dumps(ph, indent=1))
    print("phase 9:", [(p["id"], p["status"]) for p in ph["phases"]
                       if p["id"] == 9])


if __name__ == "__main__":
    main()

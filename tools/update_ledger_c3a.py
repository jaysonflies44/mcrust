#!/usr/bin/env python3
"""C3a ledger update: mark C3a classes TESTED_PARTIAL with reconciling
member accounting, and Phase 8 subphases 8.1/8.2/8.3 partial.

Accounting rules (auditable, conservative): a member counts as
ported unless it is in the global deferred set (codecs, rewrite
rules, volume/buffer sampling, record/enum boilerplate equals/
hashCode/toString, synthetic lambdas) or in the per-class override
deferred set below. Ported = implemented in the Rust file at the
ledger destination with the traced semantics (point sampling for
samplers; JSON-loader adaptations for codecs where noted in the
class docs). Idempotent. Parity stays NOT_STARTED everywhere.
"""
import json
import os
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EVIDENCE = ("C3a 2026-12-30: decompiled individually (Vineflower 1.12.0, "
            "research/decompiled/primary/ local only), bytecode-checked "
            "via tools/evidence_c3a.py (constant pool + JAR data graph "
            "enumeration); tests tests/c3a_noise.rs, tests/c3a_density.rs, "
            "tests/c3a_worldgen.rs (transcription-derived regression "
            "vectors + sign/finiteness sanity from actual evaluation, "
            "not a Java oracle). TESTED_PARTIAL, not parity.")

DEFER_METHODS = {
    "codec", "rewriteChildren", "sampleVolume", "sampleVolumeNaive",
    "addToVolume", "equals", "hashCode", "toString",
}
DEFER_FIELDS = {
    "CODEC", "DIRECT_CODEC", "REFERENCE_CODEC", "FULL_DIRECT_CODEC",
    "NOISE_VALUE_CODEC", "SCALE_RANGE", "AMPLITUDE_MODIFIERS_CODEC",
    "THRESHOLDS_CODEC", "SPLINE_CODEC", "OFFSET_CODEC", "LOGGER",
    "codec",
}

# internal -> (extra deferred fields, extra deferred methods, reason)
OVERRIDES = {
    "net/minecraft/world/level/levelgen/synth/BlendedNoise$FbmSet":
        (set(), {"parityConfigString"}, "parity string formatting deferred"),
    "net/minecraft/world/level/levelgen/synth/NormalNoise":
        (set(), {"parityConfigString", "perlinParityConfigString"},
         "parity string formatting deferred"),
    "net/minecraft/world/level/levelgen/densityfunction/DensityFunction":
        (set(), {"idShortString"},
         "codecs/rewriteChildren/idShortString deferred; default "
         "factories in density_function::defaults"),
    "net/minecraft/world/level/levelgen/densityfunction/DensityFunction$CompileContext":
        (set(), {"upscalerCache"}, "upscaler cache deferred (tables built at compile)"),
    "net/minecraft/world/level/levelgen/densityfunction/DensityFunctionCompiler":
        ({"optimizeAndCompile", "optimizerRule", "compileLock",
          "preparedCaches", "nextCacheId"},
         {"preprocessFunction", "optimizeAndCompile",
          "reuseOrPrepareCache", "prepareCache"},
         "optimizer rewrite (cache dedup + slice) and Tracy deferred; "
         "memoised getSampler by identity"),
    "net/minecraft/world/level/levelgen/densityfunction/DensityFunctions":
        (set(), {"bootstrap", "register", "endOuterIslands",
                 "distanceToPoint", "sliceY", "slice", "domainWarp",
                 "round", "floor", "ceil", "truncate"},
         "bootstrap realised as from_json type dispatch; end-island/"
         "distance/slice/domain-warp/round node classes not in "
         "final_density, deferred"),
    "net/minecraft/world/level/levelgen/densityfunction/DensityFunctions$HolderHolder":
        ({"range", "domainAxes"}, set(),
         "range/domainAxes memo cells not stored (value-identical); "
         "codec throws in OG, deferred"),
    "net/minecraft/world/level/levelgen/densityfunction/SamplerContext":
        ({"CACHE_SIZE_STEP", "userFields", "bufferArena", "cacheCells"},
         {"builder", "getField", "getFieldOrDefault", "acquireBuffer",
          "getCacheCell", "sampleVolumeCached", "sampleValueCached"},
         "user fields/buffer arena/cache cells deferred; point cache "
         "cell lives in CachingDensitySampler; non-blended defaults"),
    "net/minecraft/world/level/levelgen/densityfunction/generator/ShiftNoiseFunction":
        (set(), {"offsetNoise"},
         "interface realised as constants + range fn; offsetNoise "
         "accessor on the record types"),
    "net/minecraft/world/level/levelgen/densityfunction/op/BinaryFunction":
        (set(), {"warnNonIntersecting"},
         "non-overlapping min/max warning log deferred (values exact)"),
    "net/minecraft/world/level/levelgen/densityfunction/op/IntervalSelectFunction$SingleThresholdSampler":
        (set(), {"selectSampler"}, "volume select helper deferred"),
    "net/minecraft/world/level/levelgen/densityfunction/op/RangeChoiceFunction$Sampler":
        (set(), {"selectSampler"}, "volume select helper deferred"),
    "net/minecraft/world/level/levelgen/densityfunction/op/upscale/PolymorphicUpscaler":
        (set(), {"makeMonomorphicDelegate", "doUpscale", "fillCell",
                 "fillCellZy", "fillCellY"},
         "volume doUpscale + monomorphic delegate deferred; "
         "upscaleValue exact"),
    "net/minecraft/world/level/levelgen/densityfunction/op/upscale/UpscaleFunction$NearestNeighborSampler":
        (set(), {"getCellSampleVolume", "upscale"},
         "volume path deferred"),
    "net/minecraft/world/level/levelgen/densityfunction/op/upscale/UpscaleFunction$Sampler":
        ({"upscalerCache"},
         {"sampleAndUpscaleFallback", "sampleAndUpscale"},
         "volume path + upscaler cache deferred; point sampleValue exact"),
    "net/minecraft/world/level/levelgen/densityfunction/op/upscale/Upscaler":
        (set(), {"upscale", "doUpscale"}, "volume upscale deferred"),
    "net/minecraft/util/CubicSpline":
        (set(), {"asSampler"}, "asSampler/codec deferred"),
    "net/minecraft/util/CubicSpline$Multipoint":
        (set(), {"parityString"},
         "parityString coordinate text deferred; codec deferred"),
    "net/minecraft/world/level/levelgen/Aquifer$Config":
        (set(), {"create", "rewrite"},
         "NoiseBasedAquifer creation + rewrite deferred (C3b)"),
    "net/minecraft/world/level/levelgen/NoiseRouter":
        (set(), {"rewrite", "createClimateSampler"},
         "rewrite + Climate sampler deferred"),
    "net/minecraft/world/level/levelgen/RandomState":
        ({"MAX_BUFFER_POOLS", "MAX_BUFFER_AGE_TICKS", "materialSystem",
          "densityBufferPoolLock", "densityBufferPools"},
         {"createForGenerator", "createClimateSampler", "materialSystem",
          "acquireDensityBufferPool", "releaseDensityBufferPool",
          "garbageCollect"},
         "MaterialSystem (C3b), buffer pools, ChunkGenerator factory, "
         "Climate sampler deferred"),
    "net/minecraft/world/level/levelgen/RandomState$1":
        ({"upscalerCache", "val$seed", "val$useLegacyRandom",
          "val$verticalAnchors", "this$0"},
         {"upscalerCache"},
         "captured state in Shared; upscaler cache deferred"),
    "net/minecraft/world/level/levelgen/RandomState$2":
        ({"val$context", "this$0"}, set(),
         "captured state as struct fields"),
    "net/minecraft/world/level/levelgen/SpawnTargetPoint":
        (set(), {"sampleFitness"},
         "sampleFitness deferred to C3b spawn search"),
    "net/minecraft/world/level/levelgen/VerticalAnchor":
        ({"BOTTOM", "TOP"}, set(),
         "BOTTOM/TOP constants via bottom()/top(); codec shape in "
         "DensityFunctions::parse_vertical_anchor"),
    "net/minecraft/world/level/levelgen/VerticalAnchor$Context":
        (set(), {"from"}, "from(LevelAccessor/ChunkGenerator) deferred"),
    "net/minecraft/world/level/levelgen/NoiseGeneratorSettings":
        ({"OVERWORLD", "LARGE_BIOMES", "AMPLIFIED", "NETHER", "END",
          "CAVES", "FLOATING_ISLANDS"},
         {"bootstrap", "end", "nether", "overworld", "caves",
          "floatingIslands"},
         "bootstrap datagen + registry keys deferred; settings parsed "
         "from JAR JSON; defaultFluid/materialRule as identifiers"),
}

DEFAULT_REASON = ("codecs/rewriteChildren/sampleVolume/record boilerplate "
                  "deferred; point semantics exact")


def c3a_files():
    dirs = [
        "src/net/minecraft/world/level/levelgen/synth",
        "src/net/minecraft/world/level/levelgen/densityfunction",
        "src/net/minecraft/world/level/levelgen/densityfunction/generator",
        "src/net/minecraft/world/level/levelgen/densityfunction/op",
        "src/net/minecraft/world/level/levelgen/densityfunction/op/upscale",
    ]
    files = []
    for d in dirs:
        for f in sorted(os.listdir(ROOT / d)):
            if f.endswith(".rs") and f != "mod.rs":
                files.append(f"{d}/{f}")
    files += [f"src/net/minecraft/util/{m}.rs" for m in [
        "interval", "cubic_spline", "cubic_spline__builder",
        "cubic_spline__constant", "cubic_spline__multipoint",
        "cubic_spline__multipoint__point"]]
    files += [f"src/net/minecraft/world/level/levelgen/{m}.rs" for m in [
        "aquifer__config", "noise_router", "noise_settings", "noises",
        "random_state", "random_state___1", "random_state___2",
        "spawn_target_point", "vertical_anchor",
        "vertical_anchor__context", "vertical_anchor__type_",
        "noise_generator_settings"]]
    return files


def main():
    path = ROOT / "port-ledger.json"
    led = json.loads(path.read_text())
    by_dest = {c.get("rust_destination"): c for c in led["classes"]}
    total_fields = total_methods = 0
    for dest in c3a_files():
        cls = by_dest[dest]
        internal = cls["internal_name"]
        extra_f, extra_m, reason = OVERRIDES.get(
            internal, (set(), set(), DEFAULT_REASON))
        defer_f = DEFER_FIELDS | extra_f
        defer_m = DEFER_METHODS | extra_m

        def is_deferred_method(name):
            return name in defer_m or name.startswith("lambda$")

        fields_ported = [f[0] + f[1] for f in cls["fields"]
                         if f[0] not in defer_f]
        fields_deferred = [{"name": f[0], "descriptor": f[1],
                            "reason": reason}
                           for f in cls["fields"] if f[0] in defer_f]
        methods_ported = [m[0] + m[1] for m in cls["methods"]
                          if not is_deferred_method(m[0])]
        methods_deferred = [{"name": m[0], "descriptor": m[1],
                             "reason": reason}
                            for m in cls["methods"]
                            if is_deferred_method(m[0])]
        assert len(fields_ported) + len(fields_deferred) == len(cls["fields"])
        assert len(methods_ported) + len(methods_deferred) == len(cls["methods"])
        cls["status"] = "TESTED_PARTIAL"
        cls["implementation_status"] = "TESTED_PARTIAL"
        cls["test_status"] = "TESTED_PARTIAL"
        cls["parity_status"] = "NOT_STARTED"
        cls["evidence"] = EVIDENCE + f" Deferred: {reason}."
        cls["destination_created"] = True
        cls["c3a_member_accounting"] = {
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
    led["milestone"] = ("B PARTIALLY_COMPLETE; C IN_PROGRESS — C1+C2+C3a "
                        "done 2026-12-30 (registries/starter content; "
                        "chunks/sections/palettes/heightmaps; noise "
                        "primitives + density graph + RandomState), "
                        "C3b next; D NOT_STARTED")
    path.write_text(json.dumps(led, indent=1))
    print("counts", counts)
    print(f"C3a ported members: fields {total_fields}, methods {total_methods}")

    ppath = ROOT / "phase-ledger.json"
    ph = json.loads(ppath.read_text())
    touched = {
        "8.1": ("RandomState seed -> algorithm (xoroshiro/legacy) -> "
                "positional factory; per-noise fromHashOf seeding, "
                "lazy instantiation order-independence traced + tested",
                ["seed parsing/UI", "MaterialSystem stream ownership (C3b)"]),
        "8.2": ("Gradient/Perlin/Simplex/Smeared/NoiseStack/NormalNoise/"
                "BlendedNoise primitives; noise parameters parsed from "
                "JAR worldgen/noise JSON (65 files)",
                ["addToVolume volume path", "parity string formatting"]),
        "8.3": ("Density graph evaluator: every final_density node type "
                "(231 concrete nodes / 20 files / 25 noises enumerated "
                "from data) + preliminary/chunk surface; upscale/"
                "gradient/lerp/interval_select/spline traced",
                ["sampleVolume volume path + buffer arena (C3b decision)",
                 "optimizer rewrite rules", "terrain fill (C3b)"]),
    }
    for phase in ph["phases"]:
        for sub in phase["subphases"]:
            if sub["id"] in touched:
                ev, remaining = touched[sub["id"]]
                sub["status"] = "PARTIALLY_COMPLETE"
                sub["parity_evidence"] = "C3a 2026-12-30: " + ev
                sub["remaining_work"] = remaining
                sub["tests"] = ["tests/c3a_noise.rs",
                                "tests/c3a_density.rs",
                                "tests/c3a_worldgen.rs",
                                "tools/evidence_c3a.py"]
        statuses = [s["status"] for s in phase["subphases"]]
        if all(s in ("COMPLETE", "NOT_APPLICABLE") for s in statuses):
            phase["status"] = "COMPLETE"
        elif all(s == "NOT_STARTED" for s in statuses):
            phase["status"] = "NOT_STARTED"
        else:
            phase["status"] = "PARTIALLY_COMPLETE"
    ph["milestones"]["C_first_playable_base"] = (
        "IN_PROGRESS — C1+C2+C3a done 2026-12-30, C3b (terrain fill/"
        "surface/spawn) next; stop before D")
    ppath.write_text(json.dumps(ph, indent=1))
    print("phase 8:", [(p["id"], p["status"]) for p in ph["phases"]
                       if p["id"] == 8])


if __name__ == "__main__":
    main()

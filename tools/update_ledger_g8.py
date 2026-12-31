#!/usr/bin/env python3
"""G8 ledger update: world generation (biomes/carvers/features).

New TESTED_PARTIAL classes for the G8 ports, merging member
accounting with prior tasks (never erasing). Phase 8 evidence.
Idempotent. Parity NOT_STARTED. G9 not started."""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EVIDENCE = ("G8 2026-12-31: decompiled individually "
            "(Vineflower, research/decompiled/g8/ local "
            "only), JAR worldgen data checked via "
            "tools/evidence_g8.py (51 checks pass); tests "
            "tests/g8_biomes.rs (6), tests/g8_worldgen.rs "
            "(7) + c3b terrain updates; seed42 biome "
            "distribution, cave+tree presence, chunk-alone "
            "== grid blocks+biomes; host screenshots "
            "McRust_g8_*.png eyeballed, host software "
            "render not phone. Device unverified (G96). "
            "TESTED_PARTIAL, not parity.")

# internal -> (fields, methods, deferred reason)
PORTED = {
    "net/minecraft/world/level/biome/Biome": (
        set(), {"getHeightAdjustedTemperature", "warmEnoughToRain",
                "coldEnoughToSnow", "getGrassColor", "getFoliageColor"},
        "mob spawns/ambient deferred; shouldFreeze/shouldSnow logic in SnowAndFreezeFeature subset; temperature cache omitted (pure memoisation)"),
    "net/minecraft/world/level/biome/BiomeManager": (
        set(), {"getBiome", "obfuscateSeed"},
        "zoom/fiddle exact; SHA-256 obfuscateSeed vector-tested"),
    "net/minecraft/world/level/biome/Biomes": (
        set(), set(), "68 registry-order ids; plains=1, the_void=0"),
    "net/minecraft/world/level/biome/CachedChunkBiomeResolver": (
        set(), {"fillSection"},
        "quart cache 6xySizex6 + fiddles transcribed; filled from biome source volume (identical values, stated)"),
    "net/minecraft/world/level/biome/FeatureSorter": (
        set(), {"buildFeaturesPerStep"},
        "DFS topological sort exact; 197 placed features over 11 steps"),
    "net/minecraft/world/level/biome/MultiNoiseBiomeSource": (
        set(), {"getNoiseBiome", "possibleBiomes", "createResolverForChunk"},
        "overworld preset only; nether deferred"),
    "net/minecraft/world/level/biome/MultiNoiseBiomeSourceParameterList": (
        set(), set(), "overworld preset from OverworldBiomeBuilder"),
    "net/minecraft/world/level/biome/NoiseBiomeChunk": (
        set(), {"fillSections"}, "quart 4x4x4-per-section storage"),
    "net/minecraft/world/level/biome/OverworldBiomeBuilder": (
        set(), set(),
        "full transcription; 7595 parameter points, 57 possible biomes"),
    "net/minecraft/world/level/biome/BiomeGenerationSettings": (
        set(), {"getCarvers", "features"},
        "carver order + per-step placed features from JAR JSON"),
    "net/minecraft/world/level/biome/BiomeSpecialEffects": (
        set(), set(),
        "water/grass/foliage overrides + grass colour modifiers exact"),
    "net/minecraft/world/level/chunk/CarvingMask": (
        set(), set(), "bitset mask; blender filter deferred"),
    "net/minecraft/world/level/levelgen/GenerationStep": (
        set(), set(), "11 decoration steps in OG order"),
    "net/minecraft/world/level/levelgen/SurfaceExtensions": (
        set(), {"extendErodedBadlands", "extendFrozenOcean"},
        "eroded badlands exact; frozen-ocean packed_ice/snow_block omitted+counted (palette)"),
    "net/minecraft/world/level/levelgen/carver/WorldCarver": (
        set(), {"carveEllipsoid", "canReach", "isStartChunk", "carve"},
        "ellipsoid/canReach exact"),
    "net/minecraft/world/level/levelgen/carver/CaveWorldCarver": (
        set(), {"carve", "isStartChunk"},
        "cave + cave_extra_underground exact geometry/RNG; aquifer fluid omitted+counted (G9/G10)"),
    "net/minecraft/world/level/levelgen/carver/CanyonWorldCarver": (
        set(), {"carve", "isStartChunk"}, "canyon exact geometry/RNG"),
    "net/minecraft/world/level/levelgen/feature/TreeFeature": (
        set(), {"place"},
        "oak/fancy-oak exact; birch/super-birch/jungle/swamp-oak mapped oak counted; decorators omitted+counted; other species omitted+counted"),
    "net/minecraft/world/level/levelgen/feature/OreFeature": (
        set(), {"place"},
        "geometry/RNG exact; outputs substituted stone counted by OG id (ore_dirt exact)"),
    "net/minecraft/world/level/levelgen/feature/DiskFeature": (
        set(), {"place"},
        "geometry exact; clay/gravel/sandstone/packed_ice substituted/omitted counted"),
    "net/minecraft/world/level/levelgen/feature/SnowAndFreezeFeature": (
        set(), {"place"},
        "decisions exact; ice/snow layer omitted+counted, grass snowy applied; gen-time light assumed <10 stated"),
    "net/minecraft/world/level/levelgen/feature/RandomSelectorFeature": (
        set(), {"place"}, "selector chances/RNG exact (vegetation table)"),
    "net/minecraft/world/level/levelgen/placement/PlacedFeature": (
        set(), {"place", "placeWithBiomeCheck"},
        "299 JAR placed features parsed; 197 reachable run generically"),
    "net/minecraft/world/level/levelgen/placement/FeaturePlacer": (
        set(), {"place", "placeWithBiomeCheck"},
        "stack processing/RNG order exact; center-chunk-only border truncation counted"),
    "net/minecraft/world/level/levelgen/placement/PlacementModifier": (
        set(), {"modify"},
        "all 15 JAR modifier types with OG RNG/order"),
    "net/minecraft/world/level/levelgen/blockpredicates/BlockPredicate": (
        set(), {"test"},
        "starter-relevant tags; fluids empty-only while omitted"),
    "net/minecraft/util/valueproviders/IntProvider": (
        set(), {"sample"}, "all JAR int provider types exact"),
    "net/minecraft/util/valueproviders/FloatProvider": (
        set(), {"sample"}, "constant/uniform/trapezoid/clamped_normal"),
    "net/minecraft/world/level/levelgen/heightproviders/HeightProvider": (
        set(), {"sample"}, "all height provider types + anchors"),
    "net/minecraft/world/level/levelgen/ChunkTerrainBuilder": (
        set(), {"fillChunk", "fillColumn"},
        "G8 carving branch + surface extensions + real biome resolver"),
    "net/minecraft/world/level/levelgen/NoiseBasedChunkGenerator": (
        set(), {"buildTerrain", "generateCarvingMask"},
        "G8 generate_chunk status order; structures deferred stated"),
    "net/minecraft/world/level/chunk/ChunkGenerator": (
        set(), {"applyBiomeDecoration", "createBiomes"},
        "decoration orchestration subset; possible-biome collection from noise biomes stated"),
    "net/minecraft/data/worldgen/features/TreeFeatures": (
        set(), set(), "starter-palette execution table transcribed"),
    "net/minecraft/data/worldgen/features/OreFeatures": (
        set(), set(), "sizes/discard/target lists transcribed"),
    "net/minecraft/data/worldgen/features/VegetationFeatures": (
        set(), set(), "selector chances transcribed; vegetation omitted+counted"),
    "net/minecraft/data/worldgen/features/MiscOverworldFeatures": (
        set(), set(), "disks/freeze transcribed; springs/lake omitted+counted"),
}


def prior_ported(cls):
    fields, methods = set(), set()
    for key, acc in cls.items():
        if key.endswith("_member_accounting") and key != "g8_member_accounting":
            fields.update(acc.get("fields_ported", []))
            methods.update(acc.get("methods_ported", []))
    return fields, methods


def main():
    path = ROOT / "port-ledger.json"
    led = json.loads(path.read_text())
    by_name = {c["internal_name"]: c for c in led["classes"]}
    newly = 0
    for internal, (new_f, new_m, reason) in PORTED.items():
        cls = by_name[internal]
        prior_f, prior_m = prior_ported(cls)
        fields_ported, fields_deferred = [], []
        for f in cls["fields"]:
            tag = f[0] + f[1]
            if f[0] in new_f or tag in prior_f:
                fields_ported.append(tag)
            else:
                fields_deferred.append(
                    {"name": f[0], "descriptor": f[1], "reason": reason})
        methods_ported, methods_deferred = [], []
        for m in cls["methods"]:
            tag = m[0] + m[1]
            if m[0] in new_m or tag in prior_m:
                methods_ported.append(tag)
            else:
                methods_deferred.append(
                    {"name": m[0], "descriptor": m[1], "reason": reason})
        assert len(fields_ported) + len(fields_deferred) == len(cls["fields"])
        assert len(methods_ported) + len(methods_deferred) == len(cls["methods"])
        if cls["status"] != "TESTED_PARTIAL":
            newly += 1
        cls["status"] = "TESTED_PARTIAL"
        cls["implementation_status"] = "TESTED_PARTIAL"
        cls["test_status"] = "TESTED_PARTIAL"
        cls["parity_status"] = "NOT_STARTED"
        if "G8 2026-12-31" not in cls.get("evidence", ""):
            cls["evidence"] = (cls.get("evidence", "") + " | " + EVIDENCE
                               + f" Deferred: {reason}.").strip(" |")
        cls["destination_created"] = True
        cls["g8_member_accounting"] = {
            "fields_ported": fields_ported,
            "fields_deferred": fields_deferred,
            "methods_ported": methods_ported,
            "methods_deferred": methods_deferred,
        }
        print(internal, "-> TESTED_PARTIAL",
              f"fields {len(fields_ported)}/{len(cls['fields'])}",
              f"methods {len(methods_ported)}/{len(cls['methods'])}")
    counts = {}
    for c in led["classes"]:
        counts[c["status"]] = counts.get(c["status"], 0) + 1
    led["counts_by_status"] = counts
    led["milestone"] = (
        "B PARTIALLY_COMPLETE; C PARTIALLY_COMPLETE — "
        "C1-C9 done 2026-12-30, C10 host acceptance "
        "PASS 2026-12-31, device acceptance pending; "
        "GUI expansion G1-G8 done 2026-12-31 (exact-OG "
        "GUI/Options/survival/inventory/creative/"
        "download + fog/streaming cap3 + player model/"
        "hand/smooth lighting + world generation "
        "biomes/carvers/features starter palette, "
        "APK 0.11.0; G9+ not started); D NOT_STARTED")
    path.write_text(json.dumps(led, indent=1))
    print("newly TESTED_PARTIAL", newly)
    print("counts", counts)

    ppath = ROOT / "phase-ledger.json"
    ph = json.loads(ppath.read_text())
    touched = {
        "8.4": ("real biome registry/source/climate: OverworldBiomeBuilder 7595 points, 57 possible biomes, quart noise biomes + zoomed section biomes, per-biome tints/fog/sky, fixed plains removed",
                ["nether/end biome sources", "positional attribute interpolation (camera biome used)", "Java oracle differential"]),
        "8.5": ("chunk status order noise_biomes->biomes->terrain(carving mask)->features, heightmap prime points, center-chunk-only decoration determinism",
                ["structures statuses deferred", "async chunk generation"]),
        "8.6": ("full overworld material graph across biomes (39/44 rule files reachable), deepslate gradient, eroded-badlands + frozen-ocean extensions, TemperatureCondition",
                ["non-starter surface blocks substituted stone counted", "packed_ice/snow_block omitted counted"]),
        "8.7": ("cave/cave_extra_underground/canyon carvers exact geometry/RNG, aquifer interaction in fill, carved counts",
                ["aquifer fluid placement G9/G10 omitted counted", "blender carving filter"]),
        "8.10": ("FeatureSorter + decoration/feature seeds, 197 placed features generically from JAR JSON, all 15 placement modifiers",
                 ["structures deferred stated", "border writes truncated counted"]),
        "8.11": ("oak/fancy-oak exact, mapped birch/jungle, ore/disk geometry substituted counted, freeze/snow decisions, springs omitted",
                 ["vegetation/other species omitted counted", "fluids G9/G10", "decorators omitted counted"]),
        "8.12": ("spawn climate target + spiral + PlayerSpawnFinder over fully generated chunks (biomes/carvers/features)",
                 ["spawnOriginalMobs deferred"]),
        "16.1": ("APK 0.11.0 versionCode 11 + source zip keystore inside",
                 ["device run pending Jayson (G96)"]),
    }
    for phase in ph["phases"]:
        for sub in phase["subphases"]:
            if sub["id"] in touched:
                ev, remaining = touched[sub["id"]]
                sub["status"] = "PARTIALLY_COMPLETE"
                prior = sub.get("parity_evidence", "")
                if "G8 2026-12-31" not in prior:
                    sub["parity_evidence"] = (
                        ((prior + " | ") if prior else "") + "G8 2026-12-31: " + ev)
                sub["remaining_work"] = remaining
                sub["tests"] = ["tests/g8_biomes.rs", "tests/g8_worldgen.rs",
                                "tools/evidence_g8.py"]
                sub["last_updated"] = "2026-12-31"
        statuses = [s["status"] for s in phase["subphases"]]
        if all(s == "NOT_STARTED" for s in statuses):
            phase["status"] = "NOT_STARTED"
        elif all(s in ("COMPLETE", "NOT_APPLICABLE") for s in statuses):
            phase["status"] = "COMPLETE"
        else:
            phase["status"] = "PARTIALLY_COMPLETE"
    ppath.write_text(json.dumps(ph, indent=1))
    print("phase ledger updated")


if __name__ == "__main__":
    main()

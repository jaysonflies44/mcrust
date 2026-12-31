#!/usr/bin/env python3
"""G9 ledger update: water + exact water physics.

New TESTED_PARTIAL classes for the G9 ports, merging member
accounting with prior tasks (never erasing). Phase evidence.
Idempotent. Parity NOT_STARTED. G10 (lava) not started."""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EVIDENCE = ("G9 2026-12-31: decompiled individually "
            "(Vineflower, research/decompiled/g9/ local "
            "only), JAR data checked via "
            "tools/evidence_g9.py (52 checks pass); tests "
            "tests/g9_water.rs (13): flat spread 7 levels "
            "+ tick delay 5, waterfall falling, infinite "
            "source 2+, hole priority, current push, swim "
            "drag/buoyancy/jump-out, drowning air 300, "
            "bucket pick/place + waterlogged leaves, sand "
            "falling into water, save/load fluid states, "
            "underwater light dampening, ocean chunk real "
            "water sea level 63; host screenshots "
            "McRust_g9_*.png eyeballed, host software "
            "render not phone. Device unverified (G96). "
            "TESTED_PARTIAL, not parity. Lava G10 not "
            "started, omitted-counted.")

# internal -> (fields, methods, deferred reason)
PORTED = {
    "net/minecraft/world/level/material/Fluid": (
        set(), {"getTickDelay", "getDrag", "getFogType",
                "getFallDistanceMultiplier",
                "getExplosionResistance", "isPathfindable"},
        "empty/water/lava registry exact; lava physics G10 not started"),
    "net/minecraft/world/level/material/Fluids": (
        set(), set(), "EMPTY/WATER/LAVA registry ids 0/1/2 exact"),
    "net/minecraft/world/level/material/FluidState": (
        set(), {"isSource", "isFalling", "getAmount",
                "getOwnHeight", "getHeight",
                "getHeightForCamera", "getLegacyLevel",
                "canBeReplacedWith", "getFlow"},
        "source/flowing 1-7/falling exact; random tick deferred"),
    "net/minecraft/world/level/material/FlowingFluid": (
        set(), {"tick", "spread", "getNewLiquid",
                "getSlopeDistance", "getSpread",
                "spreadTo", "spreadToSides", "getFlow"},
        "spread exact tick delay/drop-off/slope/hole-seeking/infinite source; starter-shape reduction documented; lava spread G10"),
    "net/minecraft/world/level/material/WaterFluid": (
        set(), {"getTickDelay", "getDropOff",
                "getSlopeFindDistance", "canConvertToSource",
                "canBeReplacedWith"},
        "FLOW_SCALE 0.014 slope 4 dropOff 1 delay 5 exact; animateTick sound/particles deferred stated; brittle-ice deferred"),
    "net/minecraft/world/level/material/EmptyFluid": (
        set(), set(), "empty fluid doc/registry only"),
    "net/minecraft/world/level/block/LiquidBlock": (
        set(), {"getFluidState", "pickupBlock"},
        "water block id 37 LEVEL 0-15 invisible render, dampening 1, pickup source only; lava block G10"),
    "net/minecraft/world/level/block/SimpleWaterloggedBlock": (
        set(), {"canPlaceLiquid", "placeLiquid", "pickupBlock"},
        "oak leaves waterlogged source exact; glass not waterloggable as OG"),
    "net/minecraft/world/item/BucketItem": (
        set(), {"use", "emptyContents"},
        "bucket 1151 stacks16 / water_bucket 1152 stacks1 pick+place exact incl. container/sneak rules; sounds deferred; lava bucket G10"),
    "net/minecraft/world/entity/EntityFluidInteraction": (
        set(), {"update", "applyCurrentsTo"},
        "exact scan/currents/min-impulse quirk; splash effect deferred stated"),
    "net/minecraft/client/renderer/fog/environment/WaterFogEnvironment": (
        set(), {"setupFog"},
        "start -8 end 96*max(0.25,waterVision) biome colour/multiplier exact"),
    "net/minecraft/client/renderer/block/FluidRenderer": (
        set(), set(),
        "corner heights weighted, still/flow top rotation, overlay vs glass/leaves, back faces, biome tint, translucent; flow texture 32->16 downscale stated"),
    "net/minecraft/world/level/levelgen/feature/SpringFeature": (
        set(), {"place"},
        "spring_water exact; valid blocks mapped to placed stone/dirt stated; lava springs omitted-counted G10"),
    "net/minecraft/world/entity/LivingEntity": (
        set(), {"travelInWater", "jumpInLiquid",
                "goDownInWater", "aiStep"},
        "G9 swim drag 0.8/0.9, falling adjustment, jumpOutOfFluid 0.3, drowning air 300 damage 2.0"),
    "net/minecraft/world/entity/Entity": (
        set(), {"updateFluidInteraction", "updateSwimming",
                "isInWater", "isUnderWater"},
        "G9 fluid tracker, swim pose dimensions, fall-distance multiplier 0"),
    "net/minecraft/client/player/LocalPlayer": (
        set(), {"aiStep"},
        "G9 waterVision 0..600, swim sprint, shift goDownInWater, fly toggle blocked swimming"),
    "net/minecraft/world/level/block/Blocks": (
        set(), set(), "G9 WATER id 37 starter definition exact properties"),
    "net/minecraft/world/item/Items": (
        set(), set(), "G9 BUCKET/WATER_BUCKET ids + stack sizes"),
    "net/minecraft/world/item/CreativeModeTabs": (
        set(), set(), "G9 tools tab bucket then water_bucket OG order"),
}


def prior_ported(cls):
    fields, methods = set(), set()
    for key, acc in cls.items():
        if key.endswith("_member_accounting") and key != "g9_member_accounting":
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
        if "G9 2026-12-31" not in cls.get("evidence", ""):
            cls["evidence"] = (cls.get("evidence", "") + " | " + EVIDENCE
                               + f" Deferred: {reason}.").strip(" |")
        cls["destination_created"] = True
        cls["g9_member_accounting"] = {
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
        "GUI expansion G1-G9 done 2026-12-31 (exact-OG "
        "GUI/Options/survival/inventory/creative/"
        "download + fog/streaming cap3 + player model/"
        "hand/smooth lighting + world generation "
        "biomes/carvers/features starter palette + "
        "water exact physics/rendering/bucket, "
        "APK 0.12.0; G10 lava not started); "
        "D NOT_STARTED")
    path.write_text(json.dumps(led, indent=1))
    print("newly TESTED_PARTIAL", newly)
    print("counts", counts)

    ppath = ROOT / "phase-ledger.json"
    ph = json.loads(ppath.read_text())
    # Touch worldgen/fluid-adjacent subphases if present;
    # parent statuses computed from children, never promoted.
    touched_ids = {"8.7", "8.11", "16.1"}
    for phase in ph["phases"]:
        for sub in phase["subphases"]:
            if sub["id"] in touched_ids:
                prior = sub.get("parity_evidence", "")
                if "G9 2026-12-31" not in prior:
                    sub["parity_evidence"] = (
                        ((prior + " | ") if prior else "")
                        + "G9 2026-12-31: real water placed "
                        "(oceans/rivers/aquifers/springs, sea "
                        "level 63), exact spread/swim/drowning/"
                        "bucket; lava omitted-counted G10 not "
                        "started; APK 0.12.0 vc12")
                if sub["status"] == "NOT_STARTED":
                    sub["status"] = "PARTIALLY_COMPLETE"
                sub["tests"] = ["tests/g9_water.rs",
                                "tools/evidence_g9.py"]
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

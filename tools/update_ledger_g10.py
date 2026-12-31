#!/usr/bin/env python3
"""G10 ledger update: lava exact OG (slow overworld lava).

New TESTED_PARTIAL classes LavaFluid, LavaFogEnvironment,
LakeFeature, ScreenEffectRenderer; merging member
accounting with prior tasks (never erasing). Phase
evidence. Idempotent. Parity NOT_STARTED. G11 (bobbing)
and G12 (sounds) not started."""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EVIDENCE = ("G10 2026-12-31: decompiled individually "
            "(Vineflower, research/decompiled/g10/ local "
            "only), JAR data checked via "
            "tools/evidence_g10.py (70 checks pass); tests "
            "tests/g10_lava.rs (16): slow-lava delay 30/"
            "drop-off 2/slope 2 flat levels 6/4/2, no "
            "infinite source, hole priority, spread-delay "
            "x4 quirk, formation obsidian/cobblestone/"
            "stone fixtures, canBeReplacedWith cutoff, "
            "lava bucket pick/place, player lava damage "
            "4.0 + ignite 300 + onFire timing + "
            "extinguish, drag/buoyancy/current, in-lava "
            "fog #991900 0.25..1.0, emission-15 cave "
            "light, obsidian properties/loot/icon, "
            "save/load lava states + Fire, worldgen deep "
            "lava chunk (-1,-3) 260 blocks 259 carved "
            "below -54, springs/lakes not omitted; host "
            "screenshots McRust_g10_*.png eyeballed, host "
            "software render not phone. Device unverified "
            "(G96). TESTED_PARTIAL, not parity. Fire "
            "spread/particles/sounds deferred (G12 "
            "sounds); G11 bobbing not started.")

PORTED = {
    "net/minecraft/world/level/material/LavaFluid": (
        {"LIGHT_EMISSION", "MIN_LEVEL_CUTOFF",
         "SLOW_FLOW_SCALE"},
        {"entityInside", "getFlowScale",
         "getSlopeFindDistance", "createLegacyBlock",
         "getDropOff", "canBeReplacedWith",
         "getTickDelay", "getSpreadDelay",
         "canConvertToSource", "spreadTo", "isFastLava"},
        "overworld slow lava exact (fast_lava absent); animateTick particles/sounds + randomTick fire spread + fizz deferred stated"),
    "net/minecraft/client/renderer/fog/environment/LavaFogEnvironment": (
        {"COLOR"}, {"getBaseColor", "setupFog", "isApplicable"},
        "#991900 start 0.25 end 1.0, spectator -8..rd*0.5 exact; fire-resistance branch recorded, no effects in starter scope"),
    "net/minecraft/world/level/levelgen/feature/LakeFeature": (
        set(), {"place"},
        "lake_lava ellipsoid/boundary/barrier exact; cave_air mapped to air, starter tag mappings stated"),
    "net/minecraft/client/renderer/ScreenEffectRenderer": (
        set(), {"submitFire"},
        "fire_1 overlay alpha 0xE5 offsets +-0.24/-0.3; rotateY simplified to flat quads stated"),
    "net/minecraft/world/level/material/Fluid": (
        set(), {"getTickDelay", "getDrag", "getFogType",
                "getFallDistanceMultiplier",
                "getExplosionResistance", "isPathfindable"},
        "empty/water/lava registry exact; lava physics G10"),
    "net/minecraft/world/level/material/FluidState": (
        set(), {"canBeReplacedWith"},
        "lava cutoff 0.44444445 water-replacement exact"),
    "net/minecraft/world/level/material/FlowingFluid": (
        set(), {"tick", "spread", "getNewLiquid",
                "getSlopeDistance", "getSpread",
                "spreadTo", "spreadToSides", "getFlow"},
        "per-fluid drop-off/slope/source-conversion; lava down into water -> stone; spread-delay x4 quirk"),
    "net/minecraft/world/level/block/LiquidBlock": (
        {"POSSIBLE_FLOW_DIRECTIONS"},
        {"getFluidState", "pickupBlock", "shouldSpreadLiquid"},
        "lava block id 38 LEVEL 0-15 emission 15; source+water obsidian, flowing+water cobblestone; basalt/brittle-ice/fizz deferred stated"),
    "net/minecraft/world/item/BucketItem": (
        set(), {"use", "emptyContents"},
        "lava_bucket 1153 pick/place exact; cooking fuel deferred (no furnace)"),
    "net/minecraft/world/level/levelgen/feature/SpringFeature": (
        set(), {"place"},
        "spring_water + spring_lava_overworld exact; valid blocks mapped to placed stone/dirt stated; spring_lava_frozen cannot place (palette-omitted valid blocks) stated"),
    "net/minecraft/world/entity/LivingEntity": (
        {"LAVA_SHALLOW_VERTICAL_DRAG"},
        {"travelInLava", "jumpInLiquid", "jumpOutOfFluid"},
        "G10 lava drag 0.5 shallow 0.8 gravity/4, no swim pose"),
    "net/minecraft/world/entity/Entity": (
        {"remainingFireTicks", "TAG_FIRE"},
        {"updateFluidInteraction", "isInLava",
         "isInLiquid", "lavaIgnite", "lavaHurt",
         "igniteForSeconds", "igniteForTicks",
         "setRemainingFireTicks", "getRemainingFireTicks",
         "clearFire", "isOnFire", "baseTick"},
        "G10 lava tracker/eye, ignite 15s, lavaHurt 4.0, onFire 1.0 every 20, fall multiplier 0.5"),
    "net/minecraft/client/player/LocalPlayer": (
        set(), {"aiStep"},
        "G10 lava ignite/damage/fire ticks in tick order; respawn clears fire"),
    "net/minecraft/world/level/block/Blocks": (
        set(), set(),
        "G10 LAVA id 38 + OBSIDIAN id 237 starter definitions exact properties"),
    "net/minecraft/world/item/Items": (
        set(), set(), "G10 LAVA_BUCKET 1153 + OBSIDIAN item 406"),
    "net/minecraft/world/item/CreativeModeTabs": (
        set(), set(),
        "G10 natural obsidian after stone; tools bucket/water_bucket/lava_bucket OG order"),
    "net/minecraft/client/renderer/block/FluidRenderer": (
        set(), set(),
        "G10 lava still/flow solid layer untinted emissive via light 15, no overlay; flow texture 32->16 downscale stated"),
}


def prior_ported(cls):
    fields, methods = set(), set()
    for key, acc in cls.items():
        if key.endswith("_member_accounting") and key != "g10_member_accounting":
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
        if "G10 2026-12-31" not in cls.get("evidence", ""):
            cls["evidence"] = (cls.get("evidence", "") + " | " + EVIDENCE
                               + f" Deferred: {reason}.").strip(" |")
        cls["destination_created"] = True
        cls["g10_member_accounting"] = {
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
        "GUI expansion G1-G10 done 2026-12-31 (exact-OG "
        "GUI/Options/survival/inventory/creative/"
        "download + fog/streaming cap3 + player model/"
        "hand/smooth lighting + world generation "
        "biomes/carvers/features starter palette + "
        "water + lava exact physics/rendering/bucket/"
        "formation, APK 0.13.0; G11 bobbing + G12 "
        "sounds not started); D NOT_STARTED")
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
                if "G10 2026-12-31" not in prior:
                    sub["parity_evidence"] = (
                        ((prior + " | ") if prior else "")
                        + "G10 2026-12-31: real lava placed "
                        "(deep aquifers below -54, springs, "
                        "lakes), exact slow-lava spread/"
                        "formation/damage/bucket; fire "
                        "spread/particles/sounds deferred; "
                        "APK 0.13.0 vc13")
                if sub["status"] == "NOT_STARTED":
                    sub["status"] = "PARTIALLY_COMPLETE"
                sub["tests"] = ["tests/g10_lava.rs",
                                "tools/evidence_g10.py"]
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

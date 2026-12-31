#!/usr/bin/env python3
"""G11 ledger update: bobbing + movement feel + animations.

New TESTED_PARTIAL classes ClientAvatarState,
AbstractClientPlayer, Avatar, Pose, SwingAnimation,
SwingAnimationType, GameRenderer, OverlayTexture;
merging member accounting with prior tasks (never
erasing). Phase evidence. Idempotent. Parity
NOT_STARTED. G12 (sounds) not started."""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EVIDENCE = ("G11 2026-12-31: decompiled individually "
            "(Vineflower, research/decompiled/g11/ local "
            "only), JAR constants checked via "
            "tools/evidence_g11.py (114 checks pass); "
            "tests tests/g11_bobbing.rs (17): bob cap "
            "0.1 walk=sprint + lerp 0.4 + walkDist phase, "
            "bobView/bobHurt coefficients, sprint FOV "
            "1.15/fly 1.1/effectScale, Camera smoothing "
            "0.5 clamp 0.1..1.5 death/fluid FOV, sneak "
            "eye 1.27 glide + forced crouch/crawl + "
            "edge back-off, swing duration 6 restart "
            "gate, equip heights 0.4, limb formulas, "
            "idle sway, swimAmount 0.09 + swim cycle, "
            "hurt flash/tilt + walk setSpeed 1.5, death "
            "fall sqrt curve; host screenshots "
            "McRust_g11_*.png eyeballed, host software "
            "render not phone. Device unverified (G96). "
            "TESTED_PARTIAL, not parity. No landing dip "
            "in OG (verified, none invented). Item-use "
            "transforms unreachable in starter scope; "
            "G12 sounds not started.")

PORTED = {
    "net/minecraft/client/entity/ClientAvatarState": (
        {"deltaMovementOnPreviousTick", "walkDist",
         "walkDistO", "xCloak", "yCloak", "zCloak",
         "xCloakO", "yCloakO", "zCloakO", "bob", "bobO"},
        {"<init>", "tick", "addWalkDistance",
         "deltaMovementOnPreviousTick", "moveCloak",
         "getInterpolatedCloakX", "getInterpolatedCloakY",
         "getInterpolatedCloakZ", "updateBob", "resetBob",
         "getInterpolatedBob",
         "getBackwardsInterpolatedWalkDistance",
         "getInterpolatedWalkDistance"},
        "cloak state exact; cape rendering deferred (no cape texture in starter scope)"),
    "net/minecraft/client/player/AbstractClientPlayer": (
        {"clientAvatarState"},
        {"tick", "addWalkedDistance", "avatarState",
         "updateBob", "getFieldOfViewModifier"},
        "bob target + FOV modifier exact; bow/spyglass branches transcribed unreachable (no starter use item); skin/parrot/ears deferred"),
    "net/minecraft/world/entity/Avatar": (
        {"DEFAULT_EYE_HEIGHT", "CROUCH_BB_HEIGHT",
         "SWIMMING_BB_WIDTH", "SWIMMING_BB_HEIGHT",
         "STANDING_DIMENSIONS", "POSES"},
        {"getDefaultDimensions"},
        "pose dimensions exact incl sleeping/dying; synched data/profile deferred"),
    "net/minecraft/world/entity/Pose": (
        {"STANDING", "FALL_FLYING", "SLEEPING",
         "SWIMMING", "SPIN_ATTACK", "CROUCHING",
         "LONG_JUMPING", "DYING", "CROAKING",
         "USING_TONGUE", "SITTING", "ROARING",
         "SNIFFING", "EMERGING", "DIGGING", "SLIDING",
         "SHOOTING", "INHALING", "id", "name"},
        {"values", "valueOf", "<init>", "id",
         "getSerializedName", "$values", "<clinit>"},
        "all 18 ids/names exact; codecs deferred"),
    "net/minecraft/world/item/component/SwingAnimation": (
        {"type", "duration", "DEFAULT"},
        {"<init>", "type", "duration", "<clinit>"},
        "DEFAULT WHACK duration 6; codecs deferred"),
    "net/minecraft/world/item/SwingAnimationType": (
        {"NONE", "WHACK", "STAB", "id", "name"},
        {"values", "valueOf", "<init>", "getId",
         "getSerializedName", "byName", "$values",
         "<clinit>"},
        "STAB recorded, no starter spear; codecs deferred"),
    "net/minecraft/client/renderer/GameRenderer": (
        set(),
        {"bobHurt", "bobView", "renderItemInHand",
         "renderLevel"},
        "bobHurt+bobView composition exact (proj*bob, hand bobs too); post effects/portal/nausea deferred no starter source"),
    "net/minecraft/client/renderer/texture/OverlayTexture": (
        {"SIZE", "RED_OVERLAY_V", "WHITE_OVERLAY_V",
         "NO_OVERLAY"},
        {"u", "v", "pack"},
        "red row 0xB2FF0000 mix exact; texture upload/UV packing deferred (direct mix)"),
    "net/minecraft/client/Camera": (
        set(), {"tick", "tickFov", "calculateFov",
                "calculateHudFov",
                "modifyFovBasedOnDeathOrFluid"},
        "G11 eyeHeight/fovModifier smoothing 0.5, clamp 0.1..1.5, death/fluid FOV; anim state starts converged stated"),
    "net/minecraft/client/model/HumanoidModel": (
        set(), {"setupAnim", "setupSwimAnimation",
                "setupAttackAnimation"},
        "G11 swim cycle 26 phases + leg flutter + head rotLerp; blocking/bow/spear arm poses deferred no starter source"),
    "net/minecraft/client/renderer/entity/LivingEntityRenderer": (
        set(), {"setupRotations", "extractRenderState"},
        "G11 death fall sqrt curve, hasRedOverlay; fall-flying/sleeping rotations deferred"),
    "net/minecraft/client/renderer/entity/player/AvatarRenderer": (
        set(), {"setupRotations", "extractRenderState"},
        "G11 swim body rotation lerp + translate (0,-1,0.3); cape/parrot layers deferred"),
    "net/minecraft/world/entity/player/Player": (
        set(), {"updatePlayerPose", "maybeBackOffFromEdge",
                "canFallAtLeast", "isAboveGround",
                "getHurtDir"},
        "G11 pose fit/desired, sneak edge back-off 0.05 steps; sleeping/passenger deferred"),
    "net/minecraft/world/entity/LivingEntity": (
        {"deathTime", "hurtDir", "swimAmount",
         "swimAmountO"},
        {"animateHurt", "getSwimAmount", "tickDeath",
         "updateSwimAmount", "swing"},
        "G11 deathTime/hurtDir/swimAmount pose-driven; hurt sound G12"),
    "net/minecraft/world/entity/Entity": (
        {"pose"},
        {"hasPose", "isCrouching", "isVisuallySwimming",
         "move"},
        "G11 pose state + edge back-off in move; passenger deferred"),
    "net/minecraft/client/player/LocalPlayer": (
        set(), {"aiStep", "move", "updatePlayerPose",
                "updateBob"},
        "G11 walkDist*0.6, pose/crouch fit checks, bob target per tick"),
    "net/minecraft/client/model/AnimationUtils": (
        set(), {"bobModelPart", "bobArms"},
        "G11 idle sway verified exact"),
    "net/minecraft/client/Options": (
        {"bobView", "fovEffectScale",
         "damageTiltStrength"},
        set(),
        "G11 bobView/fovEffectScale/damageTiltStrength consumed live (stored G2)"),
}


def prior_ported(cls):
    fields, methods = set(), set()
    for key, acc in cls.items():
        if key.endswith("_member_accounting") and key != "g11_member_accounting":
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
        if "G11 2026-12-31" not in cls.get("evidence", ""):
            cls["evidence"] = (cls.get("evidence", "") + " | " + EVIDENCE
                               + f" Deferred: {reason}.").strip(" |")
        cls["destination_created"] = True
        cls["g11_member_accounting"] = {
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
        "GUI expansion G1-G11 done 2026-12-31 (exact-OG "
        "GUI/Options/survival/inventory/creative/"
        "download + fog/streaming cap3 + player model/"
        "hand/smooth lighting + world generation "
        "biomes/carvers/features starter palette + "
        "water + lava exact physics/rendering/bucket/"
        "formation + bobbing/movement feel/animations "
        "exact OG, APK 0.14.0; G12 sounds not "
        "started); D NOT_STARTED")
    path.write_text(json.dumps(led, indent=1))
    print("newly TESTED_PARTIAL", newly)
    print("counts", counts)

    ppath = ROOT / "phase-ledger.json"
    ph = json.loads(ppath.read_text())
    # Touch worldgen/fluid-adjacent subphases if present;
    # parent statuses computed from children, never promoted.
    touched_ids = {"10.2", "10.4", "10.7", "13.7", "13.14"}
    for phase in ph["phases"]:
        for sub in phase["subphases"]:
            if sub["id"] in touched_ids:
                prior = sub.get("parity_evidence", "")
                if "G11 2026-12-31" not in prior:
                    sub["parity_evidence"] = (
                        ((prior + " | ") if prior else "")
                        + "G11 2026-12-31: bobView/bobHurt, "
                        "sprint FOV 1.15, sneak eye glide + "
                        "edge back-off, swim/crawl poses + "
                        "swim cycle, swing/equip/idle/hurt/"
                        "death animation exact OG; item-use "
                        "transforms unreachable stated; "
                        "APK 0.14.0 vc14")
                if sub["status"] == "NOT_STARTED":
                    sub["status"] = "PARTIALLY_COMPLETE"
                sub["tests"] = ["tests/g11_bobbing.rs",
                                "tools/evidence_g11.py"]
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

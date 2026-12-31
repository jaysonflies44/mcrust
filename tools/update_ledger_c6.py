#!/usr/bin/env python3
"""C6 ledger update: player physics/collision/camera/input
subset TESTED_PARTIAL, reconciling member accounting.
Phase 10/14 (+13.7 camera, 16.5 touch) partial. Idempotent.
Parity stays NOT_STARTED."""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EVIDENCE = ("C6 2026-12-30: decompiled individually (Vineflower "
            "1.12.0, research/decompiled/primary/ local only), "
            "bytecode constants checked via tools/evidence_c6.py "
            "(all pass); tests tests/c6_player.rs (fall curve, "
            "jump apex, wall slide, step, friction, sprint/sneak, "
            "pitch clamp, timer, multitouch; transcription-"
            "derived, not a Java oracle; device unverified). "
            "TESTED_PARTIAL, not parity.")

# internal -> (ported fields, ported methods, reason)
PORTED = {
    "net/minecraft/world/phys/Vec3": (
        {"ZERO", "X_AXIS", "Y_AXIS", "Z_AXIS", "x", "y", "z"},
        {"add", "subtract", "scale", "multiply", "normalize",
         "dot", "cross", "length", "lengthSqr",
         "horizontalDistance", "horizontalDistanceSqr",
         "distanceToSqr", "with"},
        "codecs/rotations/random deferred"),
    "net/minecraft/world/phys/Vec2": (
        {"ZERO", "x", "y"},
        {"scale", "length", "lengthSquared", "normalized", "dot"},
        "codecs/rotations deferred"),
    "net/minecraft/world/phys/AABB": (
        {"minX", "minY", "minZ", "maxX", "maxY", "maxZ"},
        {"move", "expandTowards", "inflate", "deflate",
         "intersects", "min", "max", "getXsize", "getYsize",
         "getZsize", "ofSize"},
        "builder/clip raycast deferred to C7"),
    "net/minecraft/world/phys/shapes/VoxelShape": (
        set(), {"isEmpty", "move", "collide"},
        "box-list subset for full-cube starter shapes; discrete "
        "shape internals/join/raycast deferred"),
    "net/minecraft/world/phys/shapes/Shapes": (
        set(), {"block", "empty", "create", "collide"},
        "join/occlusion/mergers deferred"),
    "net/minecraft/world/entity/MoverType": (
        {"SELF", "PLAYER", "PISTON", "SHULKER_BOX", "SHULKER"},
        {"isServerAndClientSimulated"}, "complete enum subset"),
    "net/minecraft/world/entity/Entity": (
        {"position", "xo", "yo", "zo", "deltaMovement", "yRot",
         "xRot", "yRotO", "xRotO", "onGround",
         "horizontalCollision", "verticalCollision",
         "verticalCollisionBelow", "minorHorizontalCollision",
         "fallDistance", "tickCount", "dimensions"},
        {"getX", "getY", "getZ", "getEyeY", "getEyePosition",
         "getBoundingBox", "setPos", "setDeltaMovement",
         "addDeltaMovement", "onGround", "resetFallDistance",
         "getBlockPosBelowThatAffectsMyMovement", "move",
         "moveRelative", "getInputVector", "collide",
         "collideBoundingBox", "collideWithShapes",
         "collectCandidateStepUpHeights", "absSnapRotationTo",
         "updateFallDistanceAndCheckFallDamage"},
        "synched data/passengers/portals/fire/sounds/bounce/"
        "edge back-off/interpolation deferred"),
    "net/minecraft/world/entity/LivingEntity": (
        {"noJumpDelay", "jumping", "xxa", "yya", "zza", "speed"},
        {"getSpeed", "setSpeed", "setSprinting", "isSprinting",
         "maxUpStep", "getJumpPower", "jumpFromGround", "travel",
         "travelInAir", "handleRelativeFrictionAndCalculateMovement",
         "getFrictionInfluencedSpeed", "getFlyingSpeed",
         "aiStep", "computeModifiedFriction", "getEffectiveGravity"},
        "fluids/elytra/climbable/effects/equipment/animation "
        "deferred"),
    "net/minecraft/world/entity/player/Player": (
        set(), {"createAttributes"},
        "dims/eye/speed constants only; inventory/abilities/"
        "pose/food/xp deferred"),
    "net/minecraft/world/entity/player/Input": (
        {"forward", "backward", "left", "right", "jump", "shift",
         "sprint", "EMPTY"},
        set(), "record + flags; stream codec deferred"),
    "net/minecraft/client/player/ClientInput": (
        {"keyPresses", "moveVector"},
        {"getMoveVector", "hasForwardImpulse", "makeJump", "tick"},
        "complete class subset"),
    "net/minecraft/client/player/KeyboardInput": (
        {"options"}, {"tick", "calculateImpulse"},
        "key states passed in; Options binding defaults traced"),
    "net/minecraft/client/player/LocalPlayer": (
        {"input", "crouching", "sprintTriggerTime", "xBob",
         "yBob", "xBobO", "yBobO"},
        {"applyInput", "modifyInput",
         "modifyInputSpeedForSquareMovement",
         "distanceToUnitSquare", "aiStep", "isShiftKeyDown",
         "isMovingSlowly"},
        "network/abilities/flight/portals/vehicles/tutorial "
        "deferred; sprint double-tap subset"),
    "net/minecraft/world/entity/ai/attributes/Attributes": (
        {"GRAVITY", "JUMP_STRENGTH", "MOVEMENT_SPEED",
         "STEP_HEIGHT", "SNEAKING_SPEED", "FRICTION_MODIFIER",
         "SAFE_FALL_DISTANCE"},
        set(), "default values as constants; registry/modifiers/"
        "sync deferred"),
    "net/minecraft/client/DeltaTracker$Timer": (
        {"deltaTicks", "deltaTickResidual", "realtimeDeltaTicks",
         "pausedDeltaTickResidual", "lastMs", "lastUiMs",
         "msPerTick", "paused", "frozen"},
        {"advanceGameTime", "advanceRealTime", "updatePauseState",
         "updateFrozenState", "getGameTimeDeltaTicks",
         "getGameTimeDeltaPartialTick", "getRealtimeDeltaTicks"},
        "targetMspt provider = identity subset"),
    "net/minecraft/client/Camera": (
        set(), set(),
        "C5 subset + C6 entity-attached eye/interpolated "
        "position, yaw/pitch from player; third person/fog "
        "deferred"),
}


def main():
    path = ROOT / "port-ledger.json"
    led = json.loads(path.read_text())
    by_name = {c["internal_name"]: c for c in led["classes"]}
    for internal, (ported_f, ported_m, reason) in PORTED.items():
        cls = by_name[internal]
        fields_ported = [f[0] + f[1]
                         for f in cls["fields"] if f[0] in ported_f]
        fields_deferred = [{"name": f[0],
                            "descriptor": f[1],
                            "reason": reason}
                           for f in cls["fields"]
                           if f[0] not in ported_f]
        methods_ported = [m[0] + m[1]
                          for m in cls["methods"]
                          if m[0] in ported_m]
        methods_deferred = [{"name": m[0],
                             "descriptor": m[1],
                             "reason": reason}
                            for m in cls["methods"]
                            if m[0] not in ported_m]
        assert len(fields_ported) + len(fields_deferred) == len(cls["fields"])
        assert len(methods_ported) + len(methods_deferred) == len(cls["methods"])
        cls["status"] = "TESTED_PARTIAL"
        cls["implementation_status"] = "TESTED_PARTIAL"
        cls["test_status"] = "TESTED_PARTIAL"
        cls["parity_status"] = "NOT_STARTED"
        cls["evidence"] = EVIDENCE + f" Deferred: {reason}."
        cls["destination_created"] = True
        cls["c6_member_accounting"] = {
            "fields_ported": fields_ported,
            "fields_deferred": fields_deferred,
            "methods_ported": methods_ported,
            "methods_deferred": methods_deferred,
        }
        print(internal, f"fields {len(fields_ported)}/{len(cls['fields'])}",
              f"methods {len(methods_ported)}/{len(cls['methods'])}")
    counts = {}
    for c in led["classes"]:
        counts[c["status"]] = counts.get(c["status"], 0) + 1
    led["counts_by_status"] = counts
    led["milestone"] = ("B PARTIALLY_COMPLETE; C IN_PROGRESS — "
                        "C1-C6 done 2026-12-30 (registries; chunks; "
                        "terrain/spawn; lighting; rendering APK "
                        "0.2.0; player physics/touch APK 0.3.0, "
                        "device test pending), C7 next; "
                        "D NOT_STARTED")
    path.write_text(json.dumps(led, indent=1))
    print("counts", counts)

    ppath = ROOT / "phase-ledger.json"
    ph = json.loads(ppath.read_text())
    touched = {
        "10.1": ("Entity state/position/velocity/rotation subset",
                 ["synched data", "lifecycle/removal"]),
        "10.2": ("20 TPS tick + partial-tick interpolation",
                 ["network interpolation", "entity sync"]),
        "10.3": ("Player/LocalPlayer subset, dims 0.6x1.8 eye 1.62",
                 ["abilities", "pose/crouch dims", "food/xp"]),
        "10.4": ("KeyboardInput + touch mapping to Input/moveVector",
                 ["rebinding UI", "controller"]),
        "10.5": ("travelInAir gravity/drag/friction/jump traced",
                 ["fluids", "elytra", "climbable", "effects"]),
        "10.6": ("AABB vs full-cube shapes, axis order, step 0.6",
                 ["non-cube shapes", "entity-entity collision"]),
        "10.13": ("Local prediction = direct simulation subset",
                  ["server correction/reconciliation"]),
        "10.15": ("tests/c6_player.rs transcription fixtures",
                  ["Java oracle differential"]),
        "14.13": ("OG default bindings traced (WASD/Space/Shift/Ctrl)",
                  ["host window input", "rebinding"]),
        "14.15": ("Android joystick/look/buttons multitouch in APK",
                  ["device verification", "sensitivity options"]),
        "16.5": ("Touch implementation + overlay in APK 0.3.0",
                 ["device verification", "back navigation (C8)"]),
        "13.7": ("Entity-attached first-person camera + partial tick",
                 ["third person", "fog"]),
    }
    for phase in ph["phases"]:
        for sub in phase["subphases"]:
            if sub["id"] in touched:
                ev, remaining = touched[sub["id"]]
                sub["status"] = "PARTIALLY_COMPLETE"
                sub["parity_evidence"] = "C6 2026-12-30: " + ev
                sub["remaining_work"] = remaining
                sub["tests"] = ["tests/c6_player.rs",
                                "tools/evidence_c6.py"]
                sub["last_updated"] = "2026-12-30"
        statuses = [s["status"] for s in phase["subphases"]]
        if all(s == "NOT_STARTED" for s in statuses):
            phase["status"] = "NOT_STARTED"
        elif all(s in ("COMPLETE", "NOT_APPLICABLE") for s in statuses):
            phase["status"] = "COMPLETE"
        else:
            phase["status"] = "PARTIALLY_COMPLETE"
    ph["milestones"]["C_first_playable_base"] = (
        "IN_PROGRESS — C1+C2+C3a+C3b+C4+C5+C6 done 2026-12-30, "
        "C7 next; stop before D")
    ppath.write_text(json.dumps(ph, indent=1))
    print("phase ledger updated")


if __name__ == "__main__":
    main()

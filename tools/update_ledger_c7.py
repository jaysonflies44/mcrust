#!/usr/bin/env python3
"""C7 ledger update: raycast/breaking/placement/hotbar subset
TESTED_PARTIAL, merging member accounting with prior tasks
(never erasing earlier ported members/evidence). Phases
10.11/11.1/11.2/11.5/11.6 (+10.4/10.15/14.15/16.5 touched)
partial. Idempotent. Parity stays NOT_STARTED."""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EVIDENCE = ("C7 2026-12-30: decompiled individually (Vineflower "
            "1.12.0, research/decompiled/primary/ local only), "
            "bytecode/JAR data checked via tools/evidence_c7.py "
            "(all pass); tests tests/c7_interaction.rs (raycast "
            "hit/miss/face/reach-strict/inside, break timing per "
            "starter block incl. f32 accumulation, bedrock, "
            "wrong-tool drops, placement axis/replaceable/"
            "inside-player, leaves persistent/distance, "
            "consumption, inventory add/selection, sand falling, "
            "touch classification, edit-relight-remesh "
            "integration; transcription-derived, not a Java "
            "oracle; device unverified). TESTED_PARTIAL, not "
            "parity.")

# internal -> (newly ported fields, newly ported methods, reason)
PORTED = {
    "net/minecraft/world/phys/HitResult": (
        {"location"}, {"<init>", "distanceTo", "getType", "getLocation"},
        "entity hits deferred (10.12)"),
    "net/minecraft/world/phys/HitResult$Type": (
        {"MISS", "BLOCK", "ENTITY"}, {"values"},
        "complete enum subset"),
    "net/minecraft/world/phys/BlockHitResult": (
        {"direction", "blockPos", "miss", "inside", "worldBorderHit"},
        {"miss", "<init>", "withDirection", "withPosition",
         "hitBorder", "getBlockPos", "getDirection", "getType",
         "isInside", "isWorldBorderHit"},
        "STREAM_CODEC deferred (Phase 12)"),
    "net/minecraft/world/level/ClipContext": (
        {"from", "to", "block", "fluid"},
        {"<init>", "getTo", "getFrom", "getBlockShape", "getFluidShape"},
        "CollisionContext deferred; starter shapes context-free"),
    "net/minecraft/world/level/ClipContext$Block": (
        {"COLLIDER", "OUTLINE", "VISUAL"}, {"values", "get"},
        "starter full-cube/empty shapes; general shapes deferred"),
    "net/minecraft/world/level/ClipContext$Fluid": (
        {"NONE", "SOURCE_ONLY", "ANY", "WATER"}, {"values", "canPick"},
        "no starter fluids; predicate ported"),
    "net/minecraft/world/level/ClipContext$ShapeGetter": (
        set(), {"get"}, "trait subset"),
    "net/minecraft/world/level/BlockGetter": (
        set(), {"getBlockState", "clip", "clipWithInteractionOverride",
                "traverseBlocks"},
        "isBlockInLine/forEachBlockIntersected/floor height/"
        "block entities deferred"),
    "net/minecraft/world/phys/AABB": (
        set(), {"clip", "getDirection", "clipPoint", "distanceToSqr"},
        "builder deferred"),
    "net/minecraft/world/phys/shapes/VoxelShape": (
        set(), {"clip"},
        "box-list subset; discrete-shape internals deferred"),
    "net/minecraft/client/multiplayer/MultiPlayerGameMode": (
        {"DEFAULT_DESTROY_COOLDOWN_TICKS", "destroyBlockPos",
         "destroyingItem", "destroyProgress", "destroyDelay",
         "destroyDirection", "isDestroying"},
        {"<init>", "destroyBlock", "startDestroyBlock",
         "stopDestroyBlock", "continueDestroyBlock", "tick",
         "sameDestroyTarget", "useItemOn", "isDestroying",
         "getDestroyStage"},
        "packets/prediction/attack/use-item/spectator deferred; "
        "local-world adaptation, drops direct-to-inventory"),
    "net/minecraft/world/entity/player/Inventory": (
        {"INVENTORY_SIZE", "SELECTION_SIZE", "SLOT_OFFHAND",
         "items", "selected", "equipment"},
        {"<init>", "getSelectedSlot", "setSelectedSlot",
         "getSelectedItem", "getFreeSlot", "getSlotWithRemainingSpace",
         "add", "setItem", "getContainerSize", "isEmpty", "getItem"},
        "codecs/NBT (C9), menu sync, dropAll/replaceWith deferred"),
    "net/minecraft/world/entity/player/Abilities": (
        {"invulnerable", "flying", "mayfly", "instabuild", "mayBuild",
         "flyingSpeed", "walkingSpeed"},
        {"<init>", "getFlyingSpeed", "setFlyingSpeed",
         "getWalkingSpeed", "setWalkingSpeed", "pack", "apply"},
        "complete field subset; codec in Packed deferred"),
    "net/minecraft/world/entity/player/Abilities$Packed": (
        {"invulnerable", "flying", "mayFly", "instabuild", "mayBuild",
         "flyingSpeed", "walkingSpeed"},
        {"<init>"},
        "CODEC deferred to C9"),
    "net/minecraft/world/level/GameType": (
        {"SURVIVAL", "CREATIVE", "ADVENTURE", "SPECTATOR", "DEFAULT_MODE",
         "id", "name"},
        {"values", "getId", "getName", "getSerializedName",
         "updatePlayerAbilities", "isBlockPlacingRestricted",
         "isCreative", "isSurvival", "byId", "byName", "isValidId"},
        "codecs/display components deferred"),
    "net/minecraft/world/item/context/UseOnContext": (
        {"hitResult"}, {"<init>", "getHitResult", "getClickedPos",
                        "getClickedFace", "getClickLocation"},
        "player/hand/level caller-side"),
    "net/minecraft/world/item/context/BlockPlaceContext": (
        {"relativePos", "replaceClicked"},
        {"<init>", "getClickedPos", "canPlace", "replacingClickedOnBlock"},
        "nearest-looking directions deferred"),
    "net/minecraft/world/item/BlockItem": (
        set(), {"useOn", "place", "getPlacementState", "canPlace"},
        "place sound/block-entity components deferred"),
    "net/minecraft/world/item/ItemStack": (
        set(), {"consume", "isSameItemSameComponents"},
        "components/codecs/tooltip/damage deferred"),
    "net/minecraft/world/entity/player/Player": (
        {"DEFAULT_BLOCK_INTERACTION_RANGE",
         "DEFAULT_ENTITY_INTERACTION_RANGE", "inventory", "abilities"},
        {"getDestroySpeed", "hasCorrectToolForDrops",
         "isWithinBlockInteractionRange", "blockInteractionRange",
         "mayBuild", "hasInfiniteMaterials"},
        "pose/food/xp/sleep deferred; inventory/abilities "
        "composition on LocalPlayer"),
    "net/minecraft/world/entity/ai/attributes/Attributes": (
        {"BLOCK_INTERACTION_RANGE", "ENTITY_INTERACTION_RANGE",
         "BLOCK_BREAK_SPEED", "MINING_EFFICIENCY",
         "SUBMERGED_MINING_SPEED"},
        set(), "default values as constants; registry deferred"),
    "net/minecraft/client/player/LocalPlayer": (
        set(), {"pick", "raycastHitResult"},
        "network/flight/portals/vehicles deferred; inventory/"
        "abilities/game-type composition added C7"),
    "net/minecraft/world/level/block/state/BlockBehaviour": (
        set(), {"canBeReplaced", "getDestroyProgress"},
        "general shapes/drops/menu deferred"),
    "net/minecraft/world/level/block/FallingBlock": (
        set(), {"onPlace", "updateShape", "tick", "getDelayAfterPlace",
                "isFree"},
        "scheduling/entity list in game mode adaptation"),
    "net/minecraft/world/level/block/SandBlock": (
        set(), set(), "kind marker + dust colour; animateTick deferred"),
    "net/minecraft/world/level/block/RotatedPillarBlock": (
        {"AXIS"}, {"getStateForPlacement"},
        "rotate deferred"),
    "net/minecraft/world/level/block/SnowyBlock": (
        {"SNOWY"}, {"getStateForPlacement"},
        "updateShape snow-melt deferred"),
    "net/minecraft/world/level/block/GrassBlock": (
        set(), set(),
        "snowy placement rule via BlockItem; bonemeal/spread deferred"),
    "net/minecraft/world/entity/item/FallingBlockEntity": (
        {"blockState", "time"}, {"<init>", "tick", "getBlockState",
                                  "getDefaultGravity"},
        "fall damage/synched data/save deferred; landing subset"),
}


def prior_ported(cls):
    fields, methods = set(), set()
    for key, acc in cls.items():
        if key.endswith("_member_accounting") and key != "c7_member_accounting":
            fields.update(acc.get("fields_ported", []))
            methods.update(acc.get("methods_ported", []))
    return fields, methods


def main():
    path = ROOT / "port-ledger.json"
    led = json.loads(path.read_text())
    by_name = {c["internal_name"]: c for c in led["classes"]}
    for internal, (new_f, new_m, reason) in PORTED.items():
        cls = by_name[internal]
        prior_f, prior_m = prior_ported(cls)
        fields_ported, fields_deferred = [], []
        for f in cls["fields"]:
            tag = f[0] + f[1]
            if f[0] in new_f or tag in prior_f:
                fields_ported.append(tag)
            else:
                fields_deferred.append({"name": f[0], "descriptor": f[1],
                                        "reason": reason})
        methods_ported, methods_deferred = [], []
        for m in cls["methods"]:
            tag = m[0] + m[1]
            if m[0] in new_m or tag in prior_m:
                methods_ported.append(tag)
            else:
                methods_deferred.append({"name": m[0], "descriptor": m[1],
                                         "reason": reason})
        assert len(fields_ported) + len(fields_deferred) == len(cls["fields"])
        assert len(methods_ported) + len(methods_deferred) == len(cls["methods"])
        was = cls["status"]
        cls["status"] = "TESTED_PARTIAL"
        cls["implementation_status"] = "TESTED_PARTIAL"
        cls["test_status"] = "TESTED_PARTIAL"
        cls["parity_status"] = "NOT_STARTED"
        if "C7 2026-12-30" not in cls.get("evidence", ""):
            cls["evidence"] = (cls.get("evidence", "") + " | " + EVIDENCE
                               + f" Deferred: {reason}.").strip(" |")
        cls["destination_created"] = True
        cls["c7_member_accounting"] = {
            "fields_ported": fields_ported,
            "fields_deferred": fields_deferred,
            "methods_ported": methods_ported,
            "methods_deferred": methods_deferred,
        }
        print(internal, was, "-> TESTED_PARTIAL",
              f"fields {len(fields_ported)}/{len(cls['fields'])}",
              f"methods {len(methods_ported)}/{len(cls['methods'])}")
    counts = {}
    for c in led["classes"]:
        counts[c["status"]] = counts.get(c["status"], 0) + 1
    led["counts_by_status"] = counts
    led["milestone"] = ("B PARTIALLY_COMPLETE; C IN_PROGRESS — "
                        "C1-C7 done 2026-12-30 (registries; chunks; "
                        "terrain/spawn; lighting; rendering APK "
                        "0.2.0; player/touch APK 0.3.0; raycast/"
                        "break/place/hotbar APK 0.4.0, device test "
                        "pending), C8 next; D NOT_STARTED")
    path.write_text(json.dumps(led, indent=1))
    print("counts", counts)

    ppath = ROOT / "phase-ledger.json"
    ph = json.loads(ppath.read_text())
    touched = {
        "10.11": ("Block raycast OUTLINE/NONE reach 4.5 strict, "
                  "break progress/cooldown/crack, placement, "
                  "outline, falling sand subset",
                  ["entity targeting (10.12)", "fluid picking",
                   "general shapes", "place/break sounds/particles"]),
        "11.1": ("ItemStack count/consume/same-item subset, max 64",
                 ["data components", "codecs", "tooltip/damage"]),
        "11.2": ("Inventory 36 + hotbar 9, selection, add ordering, "
                  "equipment slots stored",
                 ["menu interaction", "armor behaviour", "sync"]),
        "11.5": ("Destroy progress formula, correct-tool gate, "
                  "starter loot deterministic subset",
                 ["tools/enchants", "leaves chance loot", "item entities"]),
        "11.6": ("BlockPlaceContext, replaceable, entity refusal, "
                  "log axis/grass snowy/leaves persistent+distance",
                 ["place sound", "block entities", "survival checks "
                  "for non-starters"]),
        "10.4": ("Touch break/place/hotbar + number-key mapping",
                 ["hardware keyboard forwarding on Android",
                  "rebinding UI"]),
        "10.15": ("tests/c7_interaction.rs transcription fixtures",
                  ["Java oracle differential"]),
        "14.15": ("Android break/place buttons + hotbar tap row",
                  ["device verification"]),
        "16.5": ("Touch break/place/hotbar + overlay in APK 0.4.0",
                 ["device verification", "back navigation (C8)"]),
    }
    for phase in ph["phases"]:
        for sub in phase["subphases"]:
            if sub["id"] in touched:
                ev, remaining = touched[sub["id"]]
                sub["status"] = "PARTIALLY_COMPLETE"
                sub["parity_evidence"] = "C7 2026-12-30: " + ev
                sub["remaining_work"] = remaining
                sub["tests"] = ["tests/c7_interaction.rs",
                                "tools/evidence_c7.py"]
                sub["last_updated"] = "2026-12-30"
        statuses = [s["status"] for s in phase["subphases"]]
        if all(s == "NOT_STARTED" for s in statuses):
            phase["status"] = "NOT_STARTED"
        elif all(s in ("COMPLETE", "NOT_APPLICABLE") for s in statuses):
            phase["status"] = "COMPLETE"
        else:
            phase["status"] = "PARTIALLY_COMPLETE"
    ph["milestones"]["C_first_playable_base"] = (
        "IN_PROGRESS — C1+C2+C3a+C3b+C4+C5+C6+C7 done 2026-12-30, "
        "C8 next; stop before D")
    ppath.write_text(json.dumps(ph, indent=1))
    print("phase ledger updated")


if __name__ == "__main__":
    main()

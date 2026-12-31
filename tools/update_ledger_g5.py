#!/usr/bin/env python3
"""G5 ledger update: creative mode abilities/fly +
CreativeModeInventoryScreen + CreativeModeTab(s) +
ItemTabButton TESTED_PARTIAL, merging member accounting
with prior tasks (never erasing). Phase 10.3/10.4/10.11,
11.3, 14.8/14.16, 15.3 partials updated honestly.
Idempotent. Parity NOT_STARTED."""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EVIDENCE = ("G5 2026-12-31: decompiled individually "
            "(Vineflower 1.12.0, research/decompiled/g5/ "
            "local only), bytecode/JAR sprite+lang data "
            "checked via tools/evidence_g5.py (189 checks "
            "pass); tests tests/g5_creative.rs (11 tests: "
            "gamemode abilities, invulnerable/no-fall/"
            "no-hunger, double-jump fly toggle/up/down/"
            "land, sprint-fly, instabreak held repeat + "
            "no-consume/no-drops, 14-tab layout/contents, "
            "search/scroll math, pick semantics, survival "
            "tab + destroy slot, menu touch/keys, "
            "abilities NBT round-trip; transcription-"
            "derived, not a Java oracle; device "
            "unverified). GUI screenshots host software "
            "render of real draw data + OG textures "
            "(McRust_gui_creative_building/search.png), "
            "not phone. TESTED_PARTIAL, not parity.")

# internal -> (fields, methods, deferred reason)
PORTED = {
    "net/minecraft/client/gui/screens/inventory/CreativeModeInventoryScreen": (
        {"SCROLLER_SPRITE", "SCROLLER_DISABLED_SPRITE",
         "NUM_ROWS", "NUM_COLS", "SCROLL_MARGIN_ROWS",
         "TAB_WIDTH", "TAB_SPACING", "TAB_HEIGHT",
         "SCROLLER_WIDTH", "SCROLLER_HEIGHT", "TITLE",
         "DESTROY_ITEM_SLOT_NAME", "selectedTab",
         "scrollOffs", "scrolling", "searchBox",
         "destroyItemSlot", "hasClickedOutside"},
        {"<init>", "init", "slotClicked",
         "isCreativeSlot", "removed", "keyPressed",
         "refreshSearchResults", "extractLabels",
         "mouseClicked", "mouseReleased", "canScroll",
         "selectTab", "mouseScrolled",
         "hasClickedOutside", "insideScrollbar",
         "mouseDragged", "extractRenderState",
         "extractBackground",
         "extractUnselectedTabButtons",
         "isInventoryOpen"},
        "all 14 tabs render (OG shouldDisplay hides "
        "empty category tabs; Jayson present-but-empty "
        "rule, predicate itself OG-exact); non-starter "
        "items reserved so Functional/Redstone/Tools/"
        "Combat/Food/Ingredients/Spawn Eggs/Operator "
        "tabs honestly empty, operator permissions/"
        "contents deferred; saved-hotbar tab locked "
        "placeholders only (HotbarManager save/load "
        "deferred); search starter-name subset, #tag/"
        "search-tree/tooltip lines deferred; effects "
        "sidebar, narration/tab-order, quick-craft, "
        "touch clone gesture, CreativeInventoryListener "
        "sync deferred; flat item/tab icons + flat "
        "steve portrait substitutes (3D models G7); "
        "touch gestures platform adaptation"),
    "net/minecraft/client/gui/screens/inventory/CreativeModeInventoryScreen$ItemPickerMenu": (
        {"items"},
        {"<init>", "stillValid", "calculateRowCount",
         "getRowIndexForScroll", "getScrollForRowIndex",
         "subtractInputFromScroll", "scrollTo",
         "canScroll", "quickMoveStack",
         "canTakeItemForPickAll", "canDragTo",
         "getCarried", "setCarried"},
        "carried delegates to InventoryMenu (folded); "
        "54 slots = 45 grid + 9 hotbar exact"),
    "net/minecraft/world/item/CreativeModeTab": (
        {"DEFAULT_BACKGROUND", "displayName",
         "backgroundTexture", "canScroll", "showTitle",
         "alignedRight", "row", "column", "type",
         "iconItemStack", "displayItems"},
        {"<init>", "createTextureLocation",
         "getDisplayName", "getIconItem",
         "getBackgroundTexture", "showTitle",
         "canScroll", "column", "row", "hasAnyItems",
         "shouldDisplay", "isAlignedRight", "getType",
         "getDisplayItems", "contains"},
        "builder/generator/search-tab display set "
        "folded into static starter tables; "
        "displayItemsSearchTab derived as dedup union"),
    "net/minecraft/world/item/CreativeModeTab$Row": (
        {"TOP", "BOTTOM"}, {"values", "valueOf", "<init>"},
        "exact OG bytecode order"),
    "net/minecraft/world/item/CreativeModeTab$Type": (
        {"CATEGORY", "INVENTORY", "HOTBAR", "SEARCH"},
        {"values", "valueOf", "<init>"},
        "exact OG bytecode order"),
    "net/minecraft/world/item/CreativeModeTab$TabVisibility": (
        {"PARENT_AND_SEARCH_TABS", "PARENT_TAB_ONLY",
         "SEARCH_TAB_ONLY"},
        {"values", "valueOf", "<init>"},
        "exact OG bytecode order; visibility routing "
        "folded into starter tables"),
    "net/minecraft/world/item/CreativeModeTabs": (
        {"INVENTORY_BACKGROUND", "SEARCH_BACKGROUND",
         "BUILDING_BLOCKS", "COLORED_BLOCKS",
         "NATURAL_BLOCKS", "FUNCTIONAL_BLOCKS",
         "REDSTONE_BLOCKS", "HOTBAR", "SEARCH",
         "TOOLS_AND_UTILITIES", "COMBAT",
         "FOOD_AND_DRINKS", "INGREDIENTS",
         "SPAWN_EGGS", "OP_BLOCKS", "INVENTORY"},
        {"createKey", "getDefaultTab", "tabs",
         "allTabs", "searchTab"},
        "14 tabs exact order/row/column/title/icon/"
        "aligned/type/background; starter contents in "
        "OG accept order (Building log/planks/stone/"
        "cobble, Colored glass, Natural grass/dirt/"
        "sand/stone/log/leaves/bedrock); non-starter "
        "contents reserved, generators/validate/"
        "rebuild deferred"),
    "net/minecraft/client/gui/components/ItemTabButton": (
        {"ITEM_SIZE", "ANIMATION_TIME",
         "ANIMATION_SCALE", "sprites", "icon",
         "iconXOffset", "iconYOffset"},
        {"<init>", "extractWidgetRenderState"},
        "26x32 tab sprite + centred 16x16 icon, "
        "icon y +1 top/-1 bottom; selection "
        "animation/secondary icon deferred; flat "
        "icon textures (compass_16 frame, chest front "
        "crop substitutes)"),
    "net/minecraft/world/entity/player/Abilities": (
        set(), set(),
        "G5: applied live from GameType (creative "
        "mayfly/instabuild/invulnerable, spectator "
        "flying, survival/adventure clear); Packed "
        "NBT persisted in player save"),
    "net/minecraft/world/level/GameType": (
        set(), {"updatePlayerAbilities"},
        "G5: updatePlayerAbilities wired live via "
        "World Options personal gamemode + create/"
        "load; Hardcore present-but-disabled"),
    "net/minecraft/client/player/LocalPlayer": (
        set(), set(),
        "G5: double-jump fly toggle (trigger 7), "
        "flying vertical input x3, landing ends "
        "flight, spectator forced flying, crouch "
        "suppressed flying, setGameType live"),
    "net/minecraft/world/entity/player/Player": (
        set(),
        {"hasInfiniteMaterials", "preventsBlockDrops",
         "canDropItems", "getFlyingSpeed"},
        "G5: flying speed/sprint-fly, travel y*0.6, "
        "mayfly fall gate, invulnerable exhaustion "
        "gate, abilities+playerGameType NBT"),
    "net/minecraft/world/entity/LivingEntity": (
        set(), set(),
        "G5: flying travel branch (airborne friction "
        "speed, deltaY y*0.6, no jumpFromGround "
        "flying)"),
    "net/minecraft/client/multiplayer/MultiPlayerGameMode": (
        set(), set(),
        "G5: instabreak held repeat destroyDelay 5, "
        "no drops/no consume via instabuild"),
}


def prior_ported(cls):
    fields, methods = set(), set()
    for key, acc in cls.items():
        if key.endswith("_member_accounting") and \
                key != "g5_member_accounting":
            fields.update(acc.get("fields_ported", []))
            methods.update(acc.get("methods_ported", []))
    return fields, methods


def main():
    path = ROOT / "port-ledger.json"
    led = json.loads(path.read_text())
    by_name = {c["internal_name"]: c
               for c in led["classes"]}
    newly = 0
    total_f = total_m = 0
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
                    {"name": f[0], "descriptor": f[1],
                     "reason": reason})
        methods_ported, methods_deferred = [], []
        for m in cls["methods"]:
            tag = m[0] + m[1]
            if m[0] in new_m or tag in prior_m:
                methods_ported.append(tag)
            else:
                methods_deferred.append(
                    {"name": m[0], "descriptor": m[1],
                     "reason": reason})
        assert len(fields_ported) + len(fields_deferred) \
            == len(cls["fields"])
        assert len(methods_ported) \
            + len(methods_deferred) == len(cls["methods"])
        was = cls["status"]
        if was != "TESTED_PARTIAL":
            newly += 1
        cls["status"] = "TESTED_PARTIAL"
        cls["implementation_status"] = "TESTED_PARTIAL"
        cls["test_status"] = "TESTED_PARTIAL"
        cls["parity_status"] = "NOT_STARTED"
        if "G5 2026-12-31" not in cls.get("evidence", ""):
            cls["evidence"] = (
                cls.get("evidence", "") + " | " + EVIDENCE
                + f" Deferred: {reason}.").strip(" |")
        cls["destination_created"] = True
        cls["g5_member_accounting"] = {
            "fields_ported": fields_ported,
            "fields_deferred": fields_deferred,
            "methods_ported": methods_ported,
            "methods_deferred": methods_deferred,
        }
        total_f += len(fields_ported)
        total_m += len(methods_ported)
        print(internal, was, "-> TESTED_PARTIAL",
              f"fields {len(fields_ported)}/"
              f"{len(cls['fields'])}",
              f"methods {len(methods_ported)}/"
              f"{len(cls['methods'])}")
    counts = {}
    for c in led["classes"]:
        counts[c["status"]] = counts.get(c["status"], 0) + 1
    led["counts_by_status"] = counts
    led["milestone"] = (
        "B PARTIALLY_COMPLETE; C PARTIALLY_COMPLETE — "
        "C1-C9 done 2026-12-30, C10 host acceptance "
        "PASS 2026-12-31, device acceptance pending; "
        "GUI expansion G1+G2+G3+G4+G5 done 2026-12-31 "
        "(exact-OG title/select/create/edit/confirm + "
        "Options tree + survival/HUD/death + survival "
        "inventory/exact pause/item drops + creative "
        "abilities/fly + CreativeModeInventoryScreen, "
        "APK 0.8.0; G6+ not started); D NOT_STARTED")
    path.write_text(json.dumps(led, indent=1))
    print("newly TESTED_PARTIAL", newly)
    print("ported members (cumulative in G5 classes)",
          total_f, total_m)
    print("counts", counts)

    ppath = ROOT / "phase-ledger.json"
    ph = json.loads(ppath.read_text())
    touched = {
        "10.3": ("creative abilities live from gamemode "
                 "(mayfly/instabuild/invulnerable), "
                 "double-jump fly toggle, fly up/down, "
                 "sprint-fly, landing ends flight, "
                 "invulnerable/no-fall/no-hunger",
                 ["spectator gameplay beyond forced "
                  "flying, elytra, swimming flight "
                  "interactions (G9), effects"]),
        "10.4": ("touch FLY UP/FLY DN labels while "
                 "flying (jump/shift inputs), INV opens "
                 "creative vs survival inventory by "
                 "gamemode, T search jump, Q/F/number "
                 "keys in creative screen",
                 ["full keybind remapping function, "
                  "controller, narration"]),
        "10.11": ("instabreak immediate + held repeat "
                  "(destroyDelay 5), creative no-drops/"
                  "no-consume placement",
                  ["tool speed/harvest rules beyond "
                   "starter, block entities, use-item "
                   "interactions"]),
        "11.3": ("creative picker menu 45+9 slots, "
                 "scroll math, OG pick semantics "
                 "(grow/shrink/max/swap/clone/throw/"
                 "locked placeholder), survival-tab "
                 "wrapper delegation, destroy slot",
                 ["recipes/crafting result, quick-craft, "
                  "bundle, container sync packets "
                  "(Phase 12), saved-hotbar manager, "
                  "other containers"]),
        "14.8": ("CreativeModeInventoryScreen exact "
                 "195x136, 14 tabs/sprites/icons, "
                 "9x5 grid + scrollbar, search box, "
                 "hotbar row, destroy slot, survival "
                 "tab wrapper geometry, tab/slot "
                 "tooltips; empty tabs honest",
                 ["recipe book UI/recipes, effects "
                  "sidebar, 3D portrait/item models "
                  "(G7), #tag search, operator contents, "
                  "saved hotbars, narration/tab order"]),
        "14.16": ("tests/g5_creative.rs 11 tests + "
                  "tools/evidence_g5.py 189 checks + "
                  "host GUI screenshots (creative "
                  "building/search) eyeballed",
                  ["Java oracle differential",
                   "device tests",
                   "phone screenshot comparison"]),
        "15.3": ("abilities compound + playerGameType "
                 "persisted in player NBT (mayfly/"
                 "flying/instabuild/invulnerable/"
                 "mayBuild/flySpeed/walkSpeed), personal "
                 "vs default gamemode split",
                 ["full player NBT parity, datafixers, "
                  "other entity persistence"]),
    }
    for phase in ph["phases"]:
        for sub in phase["subphases"]:
            if sub["id"] in touched:
                ev, remaining = touched[sub["id"]]
                sub["status"] = "PARTIALLY_COMPLETE"
                prior = sub.get("parity_evidence", "")
                if "G5 2026-12-31" not in prior:
                    sub["parity_evidence"] = (
                        (prior + " | ") if prior else "") \
                        + "G5 2026-12-31: " + ev
                sub["remaining_work"] = remaining
                sub["tests"] = ["tests/g5_creative.rs",
                                "tools/evidence_g5.py"]
                sub["last_updated"] = "2026-12-31"
        statuses = [s["status"] for s in phase["subphases"]]
        if all(s == "NOT_STARTED" for s in statuses):
            phase["status"] = "NOT_STARTED"
        elif all(s in ("COMPLETE", "NOT_APPLICABLE")
                 for s in statuses):
            phase["status"] = "COMPLETE"
        else:
            phase["status"] = "PARTIALLY_COMPLETE"
    ppath.write_text(json.dumps(ph, indent=1))
    print("phase ledger updated")


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""G4 ledger update: survival InventoryScreen + exact
PauseScreen + bounded ItemEntity TESTED_PARTIAL, merging
member accounting with prior tasks (never erasing).
Phase 11.3 + 14.8/14.10/14.16 partials updated honestly.
Idempotent. Parity NOT_STARTED."""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EVIDENCE = ("G4 2026-12-31: decompiled individually "
            "(Vineflower 1.12.0, research/decompiled/g4/ "
            "local only), bytecode/JAR sprite+lang data "
            "checked via tools/evidence_g4.py (75 checks "
            "pass); tests tests/g4_inventory.rs (8 tests: "
            "176x166 layout/slot geometry, pickup/place/"
            "swap/merge/split, armor+result refusal, "
            "quick-move ranges, swap/throw/outside/"
            "pickup-all, exact singleplayer pause layout, "
            "item-entity fall/land/pickup/age/merge, menu "
            "touch gestures + E/Q/F keys; transcription-"
            "derived, not a Java oracle; device "
            "unverified). GUI screenshots host software "
            "render of real draw data + OG textures "
            "(examples/gui_shot_dump.rs + "
            "tools/gui_shots.py), not phone. "
            "TESTED_PARTIAL, not parity.")

# internal -> (fields, methods, deferred reason)
PORTED = {
    "net/minecraft/client/gui/screens/inventory/InventoryScreen": (
        set(),
        {"<init>", "getRecipeBookButtonPosition",
         "extractLabels", "extractBackground",
         "showsActiveEffects", "isBiggerResultSlot"},
        "recipe book present-but-disabled (recipes "
        "deferred, result empty); effects sidebar and "
        "3D EntityPortraitWidget deferred (flat OG "
        "steve front projection stated substitute, "
        "full player model G7); containerTick/mouse"
        "Released folded into menu touch subset"),
    "net/minecraft/client/gui/screens/inventory/AbstractContainerScreen": (
        {"BACKGROUND_TEXTURE_WIDTH",
         "BACKGROUND_TEXTURE_HEIGHT",
         "DEFAULT_IMAGE_WIDTH", "DEFAULT_IMAGE_HEIGHT",
         "DOUBLE_KEY_PRESS_THRESHOLD_MS",
         "imageWidth", "imageHeight", "titleLabelX",
         "titleLabelY", "inventoryLabelX",
         "inventoryLabelY", "menu", "leftPos", "topPos",
         "doubleclick", "lastClickSlotWidget"},
        {"<init>", "init", "updateScreenPositions",
         "extractContents", "extractCarriedItem",
         "extractSlots", "extractFloatingItem",
         "extractLabels", "getHoveredSlot",
         "hasClickedOutside", "isHovering",
         "slotClicked", "keyPressed",
         "checkHotbarKeyPressed", "removed",
         "isPauseScreen", "getMenu", "onClose"},
        "quick-craft drag-distribute, tab-order slot "
        "groups/narration, keyboard carried-item "
        "animation, bundle/tooltip components beyond "
        "item name deferred; touch gestures are "
        "platform adaptation (tap/long-press/drag/"
        "double-tap/MOVE/DROP)"),
    "net/minecraft/client/gui/components/inventory/SlotWidget": (
        {"WIDTH", "HEIGHT", "slot"},
        {"<init>", "slot", "extractWidgetRenderState",
         "extractSlotHighlight",
         "extractTooltipForNextRenderPass",
         "showTooltipWithItemInHand", "updateTooltip",
         "clickSlot", "isActive"},
        "highlight sprites rendered as OG 0x80FFFFFF "
        "fill subset; narration/scroll deferred; "
        "flat starter item icons (3D item models "
        "deferred)"),
    "net/minecraft/client/gui/screens/PauseScreen": (
        {"OTHER_PLAYERS_SPRITE", "SEND_FEEDBACK_SPRITE",
         "REPORT_BUGS_SPRITE", "COLUMNS",
         "BUTTON_PADDING", "BUTTON_WIDTH_FULL",
         "BUTTON_WIDTH_HALF", "RETURN_TO_GAME",
         "ADVANCEMENTS", "STATS", "SEND_FEEDBACK",
         "REPORT_BUGS", "OPTIONS", "WORLD_OPTIONS",
         "OTHER_PLAYERS", "GAME", "showPauseMenu"},
        {"<init>", "showsPauseMenu", "init",
         "createPauseMenu", "extractRenderState"},
        "exact 26.4.1 singleplayer composition: Back/"
        "Options/World Options/Save&Quit functional; "
        "Advancements/Statistics/Friends/Other "
        "Players (OG-disabled singleplayer)/Report "
        "Bugs/Give Feedback present-but-disabled; "
        "NO Open to LAN row exists in 26.4.1 "
        "PauseScreen (LAN disabled in WorldOptions); "
        "custom-dialog additions/friends service/"
        "now-playing toast deferred"),
    "net/minecraft/world/inventory/InventoryMenu": (
        {"CONTAINER_ID", "RESULT_SLOT",
         "CRAFTING_GRID_WIDTH", "CRAFTING_GRID_HEIGHT",
         "CRAFT_SLOT_START", "CRAFT_SLOT_COUNT",
         "CRAFT_SLOT_END", "ARMOR_SLOT_START",
         "ARMOR_SLOT_COUNT", "ARMOR_SLOT_END",
         "INV_SLOT_START", "INV_SLOT_END",
         "USE_ROW_SLOT_START", "USE_ROW_SLOT_END",
         "SHIELD_SLOT", "EMPTY_ARMOR_SLOT_HELMET",
         "EMPTY_ARMOR_SLOT_CHESTPLATE",
         "EMPTY_ARMOR_SLOT_LEGGINGS",
         "EMPTY_ARMOR_SLOT_BOOTS",
         "EMPTY_ARMOR_SLOT_SHIELD",
         "TEXTURE_EMPTY_SLOTS", "SLOT_IDS", "active"},
        {"<init>", "isHotbarSlot", "removed",
         "stillValid", "quickMoveStack",
         "canTakeItemForPickAll", "getResultSlot",
         "getInputGridSlots", "getCraftSlots"},
        "46 slots exact order/geometry; recipes "
        "deferred so result always empty and "
        "slotsChanged/recipe-book type not ported; "
        "armor placement refuses non-equippable "
        "starter items (no armor items yet)"),
    "net/minecraft/world/inventory/AbstractContainerMenu": (
        {"SLOT_CLICKED_OUTSIDE",
         "CONTAINER_CLICK_PRIMARY",
         "CONTAINER_CLICK_SECONDARY",
         "CARRIED_SLOT_SIZE", "SLOTS_PER_ROW",
         "SLOT_SIZE", "slots", "carried"},
        {"<init>", "addInventoryHotbarSlots",
         "addInventoryExtendedSlots",
         "addStandardInventorySlots", "stillValid",
         "isValidSlotIndex", "addSlot", "getSlot",
         "quickMoveStack", "clicked", "doClick",
         "canTakeItemForPickAll", "removed",
         "dropOrPlaceInInventory", "clearContainer",
         "setItem", "moveItemStackTo", "setCarried",
         "getCarried", "findSlot"},
        "in-process subset: no synchronizer/remote "
        "slots/stateId packets (Phase 12); QUICK_CRAFT "
        "and CLONE named, handlers deferred; bundle "
        "selected-item and item-click overrides "
        "deferred"),
    "net/minecraft/world/inventory/Slot": (
        {"slot", "index", "x", "y", "section"},
        {"<init>", "onQuickCraft", "onSwapCraft",
         "onTake", "mayPlace", "getItem", "hasItem",
         "setByPlayer", "set", "setChanged",
         "getMaxStackSize", "getNoItemIcon",
         "remove", "mayPickup", "isActive",
         "getSection", "tryRemove", "safeTake",
         "safeInsert", "allowModification",
         "getContainerSlot", "isHighlightable",
         "isFake"},
        "container reference folded into menu slot "
        "mapping; narration name/safeClone deferred"),
    "net/minecraft/world/inventory/Slot$Section": (
        {"EQUIPMENT", "CONTAINER", "INPUT",
         "SECOND_INPUT", "FUEL", "RESULT", "INVENTORY",
         "HOTBAR", "DESTROY_ITEM"},
        {"values", "valueOf", "<init>"},
        "exact OG order; tab-order groups deferred"),
    "net/minecraft/world/inventory/ArmorSlot": (
        {"slot", "emptyIcon"},
        {"<init>", "setByPlayer", "getMaxStackSize",
         "mayPlace", "isActive", "mayPickup",
         "getNoItemIcon"},
        "mayPlace refuses all starter items (none "
        "equippable); equip sound/attributes/armor "
        "items deferred; narration deferred"),
    "net/minecraft/world/inventory/ResultSlot": (
        set(),
        {"<init>", "mayPlace", "isFake"},
        "recipes deferred: result always empty; "
        "onTake remaining-items/achievements deferred"),
    "net/minecraft/world/inventory/ContainerInput": (
        {"PICKUP", "QUICK_MOVE", "SWAP", "CLONE",
         "THROW", "QUICK_CRAFT", "PICKUP_ALL", "id"},
        {"values", "valueOf", "<init>", "id"},
        "exact OG order; QUICK_CRAFT/CLONE handlers "
        "deferred; stream codec Phase 12"),
    "net/minecraft/world/inventory/CraftingContainer": (
        set(),
        {"getWidth", "getHeight", "getItems"},
        "craft-input positioning deferred with recipes"),
    "net/minecraft/world/inventory/TransientCraftingContainer": (
        {"items", "width", "height"},
        {"<init>", "getContainerSize", "isEmpty",
         "getItem", "removeItemNoUpdate", "removeItem",
         "setItem", "setChanged", "stillValid",
         "clearContent", "getHeight", "getWidth",
         "getItems"},
        "menu back-reference/slotsChanged recipe "
        "recompute deferred (result empty)"),
    "net/minecraft/world/inventory/ResultContainer": (
        {"itemStacks"},
        {"<init>", "getContainerSize", "isEmpty",
         "getItem", "removeItem", "removeItemNoUpdate",
         "setItem", "setChanged", "stillValid",
         "clearContent"},
        "recipeUsed deferred with recipes"),
    "net/minecraft/world/entity/item/ItemEntity": (
        {"FLOAT_HEIGHT", "EYE_HEIGHT", "LIFETIME",
         "INFINITE_PICKUP_DELAY", "INFINITE_LIFETIME",
         "DEFAULT_AGE", "DEFAULT_PICKUP_DELAY", "age",
         "pickupDelay", "bobOffs"},
        {"<init>", "getDefaultGravity", "tick",
         "mergeWithNeighbours", "isMergable",
         "tryToMerge", "areMergable", "merge",
         "playerTouch", "getItem", "setItem",
         "getAge", "setDefaultPickUpDelay",
         "setNoPickUpDelay", "setNeverPickUp",
         "setPickUpDelay", "hasPickUpDelay",
         "setUnlimitedLifetime", "getSpin"},
        "bounded drop entity: gravity 0.04, drag, "
        "full-cube collision, ground bounce/friction, "
        "pickup delay 40 thrown, partial pickup, "
        "merge cap 64, discard age 6000; water/lava "
        "movement (G9/G10), fire/hurt, thrower/target, "
        "NBT persistence, sounds deferred; flat cube "
        "render (3D item model deferred); death/block "
        "drops still direct/cleared, not entities"),
}


def prior_ported(cls):
    fields, methods = set(), set()
    for key, acc in cls.items():
        if key.endswith("_member_accounting") and \
                key != "g4_member_accounting":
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
        if "G4 2026-12-31" not in cls.get("evidence", ""):
            cls["evidence"] = (
                cls.get("evidence", "") + " | " + EVIDENCE
                + f" Deferred: {reason}.").strip(" |")
        cls["destination_created"] = True
        cls["g4_member_accounting"] = {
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
        "GUI expansion G1+G2+G3+G4 done 2026-12-31 "
        "(exact-OG title/select/create/edit/confirm + "
        "Options tree + survival/HUD/death + survival "
        "inventory/exact pause/item drops, APK 0.7.0; "
        "G5+ not started); D NOT_STARTED")
    path.write_text(json.dumps(led, indent=1))
    print("newly TESTED_PARTIAL", newly)
    print("ported members (cumulative in G4 classes)",
          total_f, total_m)
    print("counts", counts)

    ppath = ROOT / "phase-ledger.json"
    ph = json.loads(ppath.read_text())
    touched = {
        "11.3": ("InventoryMenu 46-slot container model + "
                 "AbstractContainerMenu clicked subset "
                 "(pickup/place/swap/merge/split, "
                 "quick-move ranges, swap/throw/outside/"
                 "pickup-all), bounded ItemEntity drops",
                 ["recipes/crafting result, quick-craft, "
                  "clone, bundle, container sync packets "
                  "(Phase 12), other containers"]),
        "14.8": ("survival InventoryScreen exact 176x166 "
                 "OG panel/slots/icons/counts/tooltip, "
                 "armor+crafting+result+offhand present, "
                 "touch tap/long-press/drag/double-tap/"
                 "MOVE/DROP, INV button + E open, Back/E "
                 "close; recipe book present-but-disabled",
                 ["recipe book UI/recipes, effects "
                  "sidebar, 3D player portrait (G7), "
                  "creative inventory (G5), narration/"
                  "tab order"]),
        "14.10": ("PauseScreen exact 26.4.1 singleplayer "
                  "composition (Back, Advancements/"
                  "Statistics disabled, friends/other/"
                  "bugs/feedback icon row disabled, "
                  "Options/World Options, Save & Quit; "
                  "no LAN row in OG PauseScreen)",
                  ["advancements/statistics/friends/"
                   "report/feedback function, chat, "
                   "command UI, debug screen, disconnect "
                   "screens"]),
        "14.16": ("tests/g4_inventory.rs 8 tests + "
                  "tools/evidence_g4.py 75 checks + host "
                  "GUI screenshots (title/select/create/"
                  "options/inventory/pause/HUD) eyeballed",
                  ["Java oracle differential",
                   "device tests",
                   "phone screenshot comparison"]),
    }
    for phase in ph["phases"]:
        for sub in phase["subphases"]:
            if sub["id"] in touched:
                ev, remaining = touched[sub["id"]]
                sub["status"] = "PARTIALLY_COMPLETE"
                prior = sub.get("parity_evidence", "")
                if "G4 2026-12-31" not in prior:
                    sub["parity_evidence"] = (
                        (prior + " | ") if prior else "") \
                        + "G4 2026-12-31: " + ev
                sub["remaining_work"] = remaining
                sub["tests"] = ["tests/g4_inventory.rs",
                                "tools/evidence_g4.py"]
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

#!/usr/bin/env python3
"""G1 ledger update: exact-OG title/select/create/edit/
confirm GUI subset TESTED_PARTIAL, merging member accounting
with prior tasks (never erasing). Present-but-disabled
controls are accounted as present layout, not function.
Phase 14 partials updated honestly; audio/inventory remain
NOT_STARTED. Idempotent. Parity NOT_STARTED."""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EVIDENCE = ("G1 2026-12-31: decompiled individually (Vineflower "
            "1.12.0, research/decompiled/primary/ local only), "
            "bytecode/JAR sprite+lang data checked via "
            "tools/evidence_g1.py (159 checks pass); tests "
            "tests/g1_gui.rs (9 tests: title set/order/layout/"
            "disabled, select layout/enablement/empty-auto-create, "
            "search filter/selection, scroll/drag/tap/double-tap/"
            "icon join, delete-confirm + real deletion, edit "
            "rename + disabled buttons, create tabs/fields/"
            "disabled/cycles, creative settings persistence "
            "round-trip, difficulty/gamemode orders; "
            "transcription-derived, not a Java oracle; device "
            "unverified). TESTED_PARTIAL, not parity.")

# internal -> (fields, methods, deferred reason)
PORTED = {
    "net/minecraft/client/gui/screens/TitleScreen": (
        set(),
        {"init", "createNormalMenuOptions"},
        "demo menu, fade-in, Realms notifications, friends/"
        "language/accessibility screens present-but-disabled; "
        "panorama/logo/splash substitutes as C8; copyright "
        "button not a widget (text drawn)"),
    "net/minecraft/client/gui/screens/worldselection/SelectWorldScreen": (
        {"list", "searchBox"},
        {"init", "updateButtonStatus", "repositionElements"},
        "upload flow, backup prompt, world-open flows beyond "
        "load; Re-Create present-but-disabled"),
    "net/minecraft/client/gui/screens/worldselection/CreateWorldScreen": (
        {"uiState", "nameEdit", "seedEdit", "tabManager"},
        {"init", "onCreate", "getUiState"},
        "datapack/experiment/game-rule screens, preset "
        "customize editors, flat/superflat; world type and "
        "switches present-but-disabled (values stored)"),
    "net/minecraft/client/gui/screens/worldselection/CreateWorldScreen$GameTab": (
        {"nameEdit"},
        {"<init>", "refreshSettings"},
        "experiments button (stable version: absent in OG), "
        "gamemode/difficulty info text; Hardcore in cycle "
        "order but present-but-disabled (skipped)"),
    "net/minecraft/client/gui/screens/worldselection/CreateWorldScreen$WorldTab": (
        {"seedEdit"},
        {"<init>"},
        "preset list/customize editor; type + structures/"
        "bonus switches present-but-disabled (stored)"),
    "net/minecraft/client/gui/screens/worldselection/CreateWorldScreen$MoreTab": (
        set(),
        {"<init>"},
        "game rules/experiments/datapacks present-but-disabled"),
    "net/minecraft/client/gui/screens/worldselection/WorldSelectionList": (
        {"filter"},
        {"updateFilter", "getSelectedOpt", "setSelected",
         "handleNewLevels", "joinWorld"},
        "backup/optimize/marked-join flows, icon.png image "
        "rendering (unknown_pack placeholder), upload list"),
    "net/minecraft/client/gui/screens/worldselection/WorldSelectionList$WorldListEntry": (
        {"summary"},
        {"<init>", "getLevelSummary", "joinWorld", "deleteWorld",
         "editWorld", "canJoin"},
        "recreate, backup, icon file rendering, narration"),
    "net/minecraft/client/gui/screens/worldselection/EditWorldScreen": (
        {"nameEdit"},
        {"init", "updateRenameButton"},
        "reset icon/open folder/backup/open backups/optimize "
        "present-but-disabled; rename functional"),
    "net/minecraft/client/gui/screens/ConfirmScreen": (
        {"callback", "title", "message"},
        {"init", "shouldCloseOnEsc"},
        "generic confirm variants beyond delete; layout subset"),
    "net/minecraft/client/gui/screens/worldselection/WorldCreationUiState": (
        {"name", "seed", "difficulty", "allowCommands",
         "gameMode", "generateStructures", "bonusChest"},
        {"getName", "setName", "getSeed", "setSeed",
         "getDifficulty", "setDifficulty", "isAllowCommands",
         "setAllowCommands", "getGameMode", "setGameMode",
         "isGenerateStructures", "setGenerateStructures",
         "isBonusChest", "setBonusChest", "isHardcore"},
        "preset/datapack/experiment/gamerule state; hardcore "
        "side effects (mode unselectable in G1)"),
    "net/minecraft/client/gui/screens/worldselection/WorldCreationUiState$SelectedGameMode": (
        {"SURVIVAL", "HARDCORE", "CREATIVE", "name", "gameType"},
        {"getName", "getGameType"},
        "display info text; Hardcore present-but-disabled"),
    "net/minecraft/client/gui/screens/worldselection/SwitchGrid": (
        set(),
        {"builder"},
        "switches present-but-disabled (values stored, not "
        "generated); builder subset"),
    "net/minecraft/client/gui/components/CommonButtons": (
        set(),
        {"language", "accessibility", "friends"},
        "press actions present-but-disabled on title"),
    "net/minecraft/client/gui/components/FriendsButton": (
        set(),
        {"<init>"},
        "friends service absent: present-but-disabled"),
    "net/minecraft/client/gui/components/SpriteIconButton": (
        set(),
        {"<init>"},
        "tooltip/narration deferred; icon+label subset"),
    "net/minecraft/client/gui/components/CycleButton": (
        set(),
        {"onOffBuilder", "builder"},
        "alt-list selector, tooltips, narration deferred"),
    "net/minecraft/client/gui/components/AbstractCycleButton": (
        {"values"},
        {"onPress", "getValue", "setValue"},
        "shift alt-list, narration deferred"),
    "net/minecraft/client/gui/components/EditBox": (
        {"hint"},
        {"setHint", "getValue", "setValue", "setResponder"},
        "in-field editing via Android keyboard dialog; "
        "cursor/selection/suggestions deferred"),
    "net/minecraft/client/gui/components/AbstractSelectionList": (
        {"selected"},
        {"getRowWidth", "getRowLeft", "getRowRight",
         "getFirstEntryY", "contentHeight", "maxScrollAmount",
         "setScrollAmount", "getSelected", "setSelected",
         "scrollBarX"},
        "keyboard navigation, narration, focus deferred; "
        "touch drag scroll adaptation"),
    "net/minecraft/client/gui/layouts/HeaderAndFooterLayout": (
        {"headerHeight", "footerHeight"},
        {"<init>", "getHeaderHeight", "getFooterHeight",
         "getContentHeight"},
        "layout-element tree subset (heights/rects only)"),
    "net/minecraft/client/gui/components/tabs/MenuTabBar": (
        {"HEIGHT", "MAX_WIDTH", "MARGIN"},
        {"<init>"},
        "keyboard tab navigation deferred"),
    "net/minecraft/client/gui/components/tabs/MenuTabBar$MenuTabButton": (
        set(),
        {"<init>"},
        "narration/focus deferred; sprite+underline subset"),
    "net/minecraft/client/gui/components/tabs/GridLayoutTab": (
        set(),
        {"<init>"},
        "grid alignment constants subset"),
    "net/minecraft/world/Difficulty": (
        {"PEACEFUL", "EASY", "NORMAL", "HARD", "id", "key"},
        {"getId", "getKey", "byId", "byName"},
        "display name component via lang key; mob/hunger "
        "consumers absent (stored state)"),
    "net/minecraft/world/level/storage/LevelSummary": (
        {"levelId", "locked"},
        {"<init>", "getLevelId", "getLevelName",
         "getLastPlayed", "compareTo", "getGameMode",
         "isHardcore", "primaryActionActive", "canEdit",
         "canRecreate", "canDelete", "createInfo"},
        "icon image, backup/compat/experimental segments; "
        "date UTC ISO substitute for locale SHORT"),
    "net/minecraft/world/level/storage/LevelStorageSource": (
        {"TAG_DATA", "baseDir"},
        {"createDefault", "getName", "findLevelCandidates",
         "loadLevelSummaries", "levelExists", "getBaseDir",
         "deleteLevel", "renameLevel"},
        "symlink validation/backup/lock enforcement/datafix "
        "deferred; id validation subset"),
    "net/minecraft/world/level/storage/PrimaryLevelData": (
        set(),
        {"getGameType", "isHardcore", "isAllowCommands",
         "getDifficulty"},
        "G1: game_type/difficulty/allowCommands/version_name "
        "persisted from create settings; creative abilities "
        "deferred to G5 (survival rules interim)"),
    "net/minecraft/client/gui/components/Button": (
        {"DEFAULT_WIDTH", "DEFAULT_HEIGHT"},
        set(),
        "G1: kinds icon/tab/text-field, disabled sprite/"
        "grey text, cycle value label; narration/tooltip "
        "deferred"),
    "net/minecraft/world/level/levelgen/WorldOptions": (
        {"seed", "generateStructures", "bonusChest"},
        {"defaultWithRandomSeed", "seed", "generateStructures",
         "bonusChest"},
        "G1: seed/structures/bonus persisted in "
        "world_gen_settings; structures/bonus not generated"),
}


def prior_ported(cls):
    fields, methods = set(), set()
    for key, acc in cls.items():
        if key.endswith("_member_accounting") and key != "g1_member_accounting":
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
        if was != "TESTED_PARTIAL":
            newly += 1
        cls["status"] = "TESTED_PARTIAL"
        cls["implementation_status"] = "TESTED_PARTIAL"
        cls["test_status"] = "TESTED_PARTIAL"
        cls["parity_status"] = "NOT_STARTED"
        if "G1 2026-12-31" not in cls.get("evidence", ""):
            cls["evidence"] = (cls.get("evidence", "") + " | " + EVIDENCE
                               + f" Deferred: {reason}.").strip(" |")
        cls["destination_created"] = True
        cls["g1_member_accounting"] = {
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
    led["milestone"] = ("B PARTIALLY_COMPLETE; C PARTIALLY_COMPLETE — "
                        "C1-C9 done 2026-12-30, C10 host acceptance "
                        "PASS 2026-12-31, device acceptance pending; "
                        "GUI expansion G1 done 2026-12-31 (exact-OG "
                        "title/select/create/edit/confirm, APK stays "
                        "0.6.0, no bump; G2-G5 not started); "
                        "D NOT_STARTED")
    path.write_text(json.dumps(led, indent=1))
    print("newly TESTED_PARTIAL", newly)
    print("counts", counts)

    ppath = ROOT / "phase-ledger.json"
    ph = json.loads(ppath.read_text())
    touched = {
        "14.5": ("exact-OG title menu set/order/layout "
                 "(Singleplayer/Multiplayer/Realms/icon row/"
                 "Options/Quit, splash/version/copyright); "
                 "Multiplayer/Realms/friends/language/"
                 "accessibility present-but-disabled",
                 ["multiplayer/Realms/friends/language/"
                  "accessibility function (G2+ decisions)",
                  "panorama/logo exact render"]),
        "14.6": ("SelectWorld search/scroll/selection, "
                 "EditWorld rename, delete ConfirmScreen, "
                 "CreateWorld Game/World/More tabs, empty-list "
                 "auto-create OG flow",
                 ["Re-Create, backup/optimize/folder actions",
                  "datapack/experiment/gamerule screens",
                  "world icon.png rendering"]),
        "14.11": ("Button kinds (icon/tab/text-field/cycle), "
                  "disabled sprite+grey text, CycleButton "
                  "NAME_AND_VALUE/onOff, EditBox hint, "
                  "AbstractSelectionList scroll geometry, "
                  "MenuTabBar/GridLayoutTab/HeaderAndFooterLayout "
                  "subsets",
                  ["tooltips, narration, focus/keyboard "
                   "navigation, alt-list selector"]),
        "14.15": ("touch tap-on-release, list drag scroll + "
                  "scrollbar drag, double-tap/icon-tap join, "
                  "keyboard-dialog text fields (name/seed/"
                  "search/edit-name, prefilled)",
                  ["device verification on Helio G96",
                   "in-field text editing"]),
        "14.16": ("tests/g1_gui.rs 9 tests + "
                  "tools/evidence_g1.py 159 checks",
                  ["Java oracle differential", "device tests",
                   "screenshot comparison"]),
    }
    for phase in ph["phases"]:
        for sub in phase["subphases"]:
            if sub["id"] in touched:
                ev, remaining = touched[sub["id"]]
                sub["status"] = "PARTIALLY_COMPLETE"
                sub["parity_evidence"] = "G1 2026-12-31: " + ev
                sub["remaining_work"] = remaining
                sub["tests"] = ["tests/g1_gui.rs",
                                "tools/evidence_g1.py"]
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

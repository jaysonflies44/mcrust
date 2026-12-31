#!/usr/bin/env python3
"""C8 ledger update: title/menu/pause/HUD subset
TESTED_PARTIAL, merging member accounting with prior tasks
(never erasing earlier ported members/evidence). Phases 14.5/14.6/14.7/14.9/14.10/14.11/14.12
(+14.15/14.16/16.5 touched); Phase 12 stays NOT_STARTED
(integrated-server decision, DECISIONS.md C8)
partial. Idempotent. Parity stays NOT_STARTED."""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EVIDENCE = ("C8 2026-12-30: decompiled individually (Vineflower "
            "1.12.0, research/decompiled/primary/ local only), "
            "bytecode/JAR data checked via tools/evidence_c8.py "
            "(71 checks pass); tests tests/c8_menu.rs (flow "
            "transitions, pause tick freeze, options cycles, "
            "seed parsing, HUD layout, font advance; "
            "transcription-derived, not a Java oracle; device "
            "unverified). TESTED_PARTIAL, not parity.")

# internal -> (newly ported fields, newly ported methods, reason)
PORTED = {
    "net/minecraft/client/gui/screens/TitleScreen": (
        {"TITLE", "COPYRIGHT_TEXT", "splash"},
        {"isPauseScreen", "shouldCloseOnEsc", "init",
         "extractRenderState"},
        "layout subset; multiplayer/realms/friends/language/"
        "accessibility/demo/fade/logo-renderer deferred or omitted"),
    "net/minecraft/client/gui/screens/PauseScreen": (
        {"COLUMNS", "MENU_PADDING_TOP", "BUTTON_PADDING",
         "BUTTON_WIDTH_FULL", "BUTTON_WIDTH_HALF", "RETURN_TO_GAME",
         "OPTIONS", "GAME"},
        {"init", "createPauseMenu"},
        "return/options/quit subset; advancements/stats/friends/"
        "report/feedback/dialogs deferred; quit label own until C9"),
    "net/minecraft/client/gui/screens/Screen": (
        {"MENU_BACKGROUND", "INWORLD_MENU_BACKGROUND", "title",
         "width", "height"},
        {"<init>", "shouldCloseOnEsc", "extractMenuBackground",
         "isPauseScreen"},
        "widget tree/focus/narration/tooltip deferred"),
    "net/minecraft/client/gui/components/Button": (
        {"DEFAULT_WIDTH", "DEFAULT_HEIGHT"},
        {"<init>"},
        "sprite/nine-slice subset; builder/narration deferred"),
    "net/minecraft/client/gui/components/AbstractWidget": (
        {"width", "height", "x", "y", "isHovered", "active",
         "visible"},
        {"<init>", "isMouseOver", "getWidth", "getHeight"},
        "narration/focus/tooltip/sound deferred"),
    "net/minecraft/client/gui/Hud": (
        {"CROSSHAIR_SPRITE", "HOTBAR_SPRITE",
         "HOTBAR_SELECTION_SPRITE", "toolHighlightTimer",
         "lastToolHighlight"},
        {"extractCrosshair", "extractItemHotbar",
         "extractSelectedItemName", "tick"},
        "crosshair/hotbar/name subset; hearts/food omitted by "
        "decision (no health/food system), chat/boss/title/"
        "effects/debug deferred"),
    "net/minecraft/client/gui/Gui": (
        {"screen"},
        {"screen", "setScreen", "isPausing"},
        "overlay/toast/chat/splash-manager deferred"),
    "net/minecraft/client/gui/Font": (
        {"lineHeight"},
        {"width"},
        "ascii sheet subset; providers/bidi/splitter deferred"),
    "net/minecraft/client/gui/font/providers/BitmapProvider$Definition": (
        {"file", "height", "ascent", "codepointGrid"},
        {"getActualGlyphWidth", "load"},
        "advance computation subset; codecs/stitcher deferred"),
    "net/minecraft/client/Options": (
        {"sensitivity", "fov", "guiScale"},
        {"sensitivity", "fov", "guiScale"},
        "fov/sensitivity/guiScale subset wired; all other "
        "options + options.txt persistence deferred"),
    "net/minecraft/world/level/levelgen/WorldOptions": (
        {"seed", "generateStructures", "generateBonusChest"},
        {"<init>", "seed", "generateStructures",
         "generateBonusChest", "parseSeed", "randomSeed"},
        "codecs/demo/legacy deferred"),
    "net/minecraft/client/gui/screens/worldselection/SelectWorldScreen": (
        set(), {"init"},
        "create/back + empty list area; saved-world list is C9"),
    "net/minecraft/client/gui/screens/worldselection/CreateWorldScreen": (
        {"NAME_LABEL"},
        {"init"},
        "name/seed/create/cancel subset; tabs/gamemode/"
        "datapacks deferred"),
    "net/minecraft/client/gui/screens/worldselection/WorldOpenFlows": (
        set(), set(),
        "TRACE ONLY: OG flow recorded, in-process subset "
        "implemented instead (DECISIONS.md C8); no server/packets"),
    "net/minecraft/client/gui/screens/options/OptionsScreen": (
        {"TITLE", "options"},
        {"init"},
        "wired-options subset; sub-screens deferred"),
    "net/minecraft/client/renderer/Panorama": (
        {"PANORAMA_OVERLAY", "spin"},
        {"startSpin", "extractRenderState"},
        "panorama_0 pan substitute; CubeMap renderer deferred"),
    "net/minecraft/client/gui/components/SplashRenderer": (
        {"WIDTH_OFFSET", "HEIGH_OFFSET", "TEXT_ANGLE", "splash"},
        {"extractRenderState"},
        "splash text/scale subset; rotation approximated"),
}


def prior_ported(cls):
    fields, methods = set(), set()
    for key, acc in cls.items():
        if key.endswith("_member_accounting") and key != "c8_member_accounting":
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
        if "C8 2026-12-30" not in cls.get("evidence", ""):
            cls["evidence"] = (cls.get("evidence", "") + " | " + EVIDENCE
                               + f" Deferred: {reason}.").strip(" |")
        cls["destination_created"] = True
        cls["c8_member_accounting"] = {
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
                        "C1-C8 done 2026-12-30 (registries; chunks; "
                        "terrain/spawn; lighting; rendering APK "
                        "0.2.0; player/touch APK 0.3.0; raycast/"
                        "break/place/hotbar APK 0.4.0; title/menu/"
                        "pause/HUD APK 0.5.0, device test "
                        "pending), C9 next; D NOT_STARTED")
    path.write_text(json.dumps(led, indent=1))
    print("counts", counts)

    ppath = ROOT / "phase-ledger.json"
    ph = json.loads(ppath.read_text())
    touched = {
        "14.5": ("Title screen: singleplayer/options/quit, "
                 "panorama substitute, splash, version/credits",
                 ["multiplayer/realms/friends/language/accessibility",
                  "CubeMap panorama", "device verification"]),
        "14.6": ("Screen/Gui subset + menu state machine "
                 "title/select/create/options/pause",
                 ["widget tree/focus/narration", "toasts/overlay"]),
        "14.7": ("HUD crosshair/hotbar/selection/counts/"
                 "selected-item name OG layout+timing",
                 ["hearts/food (health/food system absent)",
                  "chat/boss/title/effects/debug overlay"]),
        "14.9": ("Options subset fov/sensitivity/guiScale wired",
                 ["all other options", "options.txt persistence"]),
        "14.10": ("Pause screen + back=pause, tick freeze, "
                  "quit-to-title honest no-save label",
                  ["chat/commands", "death screen (no damage yet)",
                   "save-on-quit (C9)"]),
        "14.11": ("Button/AbstractWidget rect/sprite/nine-slice",
                  ["narration/tooltip/focus", "sliders/checkboxes"]),
        "14.12": ("Ascii font advance/width + en_us lang at runtime",
                  ["nonlatin/accented/unifont", "bidi/shaping",
                   "component styling"]),
        "14.15": ("Touch menu taps, pause button, keyboard dialog "
                  "for name/seed, OG hotbar tap row",
                  ["device verification"]),
        "14.16": ("tests/c8_menu.rs flow/layout/seed/font fixtures",
                  ["Java oracle differential", "device tests"]),
        "16.5": ("Back navigation + touch menus in APK 0.5.0",
                 ["device verification"]),
    }
    for phase in ph["phases"]:
        for sub in phase["subphases"]:
            if sub["id"] in touched:
                ev, remaining = touched[sub["id"]]
                sub["status"] = "PARTIALLY_COMPLETE"
                sub["parity_evidence"] = "C8 2026-12-30: " + ev
                sub["remaining_work"] = remaining
                sub["tests"] = ["tests/c8_menu.rs",
                                "tools/evidence_c8.py"]
                sub["last_updated"] = "2026-12-30"
        statuses = [s["status"] for s in phase["subphases"]]
        if all(s == "NOT_STARTED" for s in statuses):
            phase["status"] = "NOT_STARTED"
        elif all(s in ("COMPLETE", "NOT_APPLICABLE") for s in statuses):
            phase["status"] = "COMPLETE"
        else:
            phase["status"] = "PARTIALLY_COMPLETE"
    ph["milestones"]["C_first_playable_base"] = (
        "IN_PROGRESS — C1+C2+C3a+C3b+C4+C5+C6+C7+C8 done 2026-12-30, "
        "C9 next; stop before D")
    ppath.write_text(json.dumps(ph, indent=1))
    print("phase ledger updated")


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""G2 ledger update: Options tree exact-OG subset
TESTED_PARTIAL, merging member accounting with prior tasks
(never erasing). Present-but-disabled controls and
stored-no-consumer options are accounted as present
layout/storage, not function. Phase 14.9/14.11/14.13/
14.15/14.16 + 15.1/15.2 partials updated honestly; audio
remains NOT_STARTED. Idempotent. Parity NOT_STARTED."""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EVIDENCE = ("G2 2026-12-31: decompiled individually (Vineflower "
            "1.12.0, research/decompiled/primary/ local only), "
            "bytecode/JAR sprite+lang+lightmap-shader data "
            "checked via tools/evidence_g2.py (100 checks pass); "
            "tests tests/g2_options.rs (10 tests: grid order/"
            "layout, navigation each sub-screen Done/Back, "
            "nested controls/language/accessibility, pause "
            "return, slider drag OG mapping, cycles + disabled "
            "states, options.txt round-trip incl bobView/"
            "renderDistance/key_/soundCategory_/modelPart_, "
            "en_us-only language, built-in pack, WorldOptions "
            "difficulty apply, gamma curve; transcription-"
            "derived, not a Java oracle; device unverified). "
            "TESTED_PARTIAL, not parity.")

OPT = "net/minecraft/client/gui/screens/options/"
# internal -> (fields, methods, deferred reason)
PORTED = {
    OPT + "OptionsScreen": (
        {"TITLE", "SKIN_CUSTOMIZATION", "SOUNDS", "VIDEO", "CONTROLS",
         "LANGUAGE", "CHAT", "RESOURCEPACK", "ACCESSIBILITY",
         "TELEMETRY", "CREDITS_AND_ATTRIBUTION", "COLUMNS", "layout",
         "lastScreen", "options"},
        {"<init>", "init", "onClose", "removed", "openScreenButton",
         "createOnlineButton"},
        "telemetry button enabled to open its screen (OG "
        "disables when !allowsTelemetry; no telemetry "
        "collected); applyPacks/tooltips deferred"),
    OPT + "OptionsSubScreen": (
        {"lastScreen", "options", "list", "layout"},
        {"<init>", "init", "addOptions", "onClose", "removed"},
        "narrator button present-but-disabled (inactive); "
        "tooltips/narration deferred"),
    OPT + "SkinCustomizationScreen": (
        set(), {"<init>", "addOptions"},
        "model-part/mainHand stored; player model rendering absent"),
    OPT + "SoundOptionsScreen": (
        set(), {"<init>", "addOptions"},
        "volumes/subtitles/directional/music stored; audio "
        "absent, sound device present-but-disabled"),
    OPT + "VideoSettingsScreen": (
        set(), {"<init>", "addOptions"},
        "guiScale/gamma/renderDistance(capped 2, G7 consumes)/"
        "autosave/attackIndicator wired or stored; all other "
        "video controls present-but-disabled"),
    OPT + "ChatOptionsScreen": (
        set(), {"<init>", "addOptions"},
        "options stored; chat system absent, narrator disabled"),
    OPT + "AccessibilityOptionsScreen": (
        set(), {"<init>", "addOptions"},
        "bobView wired/stored (G11 consumes), others stored; "
        "narrator/highContrast/rotateWithMinecart disabled; "
        "accessibility link disabled"),
    OPT + "LanguageSelectScreen": (
        set(), {"<init>", "init", "onClose"},
        "only en_us extracted (JAR has no other lang files); "
        "search filter present, no invented languages"),
    OPT + "OnlineOptionsScreen": (
        set(), {"<init>", "addOptions"},
        "friends/allow-requests/Xbox present-but-disabled; "
        "notification/server-listing/realms stored"),
    OPT + "MouseSettingsScreen": (
        set(), {"<init>", "addOptions"},
        "sensitivity + invert wired to touch look; wheel/"
        "discrete/cursor stored"),
    OPT + "FontOptionsScreen": (
        set(), {"<init>", "addOptions"},
        "both options present-but-disabled (ascii font only)"),
    OPT + "controls/ControlsScreen": (
        set(), {"<init>", "addOptions"},
        "toggles stored; labelled Touch Controls (McRust) "
        "platform section added"),
    OPT + "controls/KeyBindsScreen": (
        set(), {"<init>", "init", "onClose"},
        "rebind/reset present-but-disabled (no hardware "
        "input forwarding)"),
    OPT + "controls/KeyBindsList": (
        set(), {"<init>"},
        "layout/rows/headers present; selection/collision/"
        "rebind capture disabled"),
    "net/minecraft/client/gui/screens/packs/PackSelectionScreen": (
        set(), {"<init>", "init", "onClose"},
        "built-in Default pack listed selected, available "
        "empty, search present; open-folder disabled, "
        "external pack discovery deferred"),
    "net/minecraft/client/gui/screens/packs/PackSelectionModel": (
        set(), set(),
        "available/selected subset with built-in pack only"),
    "net/minecraft/client/gui/screens/CreditsAndAttributionScreen": (
        set(), {"<init>", "init"},
        "Credits/Attribution/Licenses present-but-disabled "
        "(no credits roll/external links)"),
    "net/minecraft/client/gui/screens/telemetry/TelemetryInfoScreen": (
        set(), {"<init>", "init"},
        "privacy/feedback/view-data present-but-disabled; "
        "no telemetry collected, opt-in stored disabled"),
    "net/minecraft/client/gui/screens/WorldOptionsScreen": (
        {"TITLE", "GENERAL_TITLE", "MULTIPLAYER_TITLE"},
        {"<init>", "init", "generalOptions", "multiplayerOptions",
         "applyChanges", "updateApplyChangesActiveState", "onClose"},
        "difficulty/gamemode/allow-commands/lock apply to "
        "level.dat; game rules/restrictions/LAN/port/guest/"
        "force present-but-disabled; lock confirm popup deferred"),
    "net/minecraft/client/gui/screens/PauseScreen": (
        set(), {"init"},
        "G2: World Options half button beside Options; rest "
        "of pause exactness is G4"),
    "net/minecraft/client/gui/screens/TitleScreen": (
        set(), {"init", "createNormalMenuOptions"},
        "G2: language/accessibility icons enabled; "
        "Multiplayer/Realms/friends still disabled"),
    "net/minecraft/client/gui/components/OptionsList": (
        {"BIG_BUTTON_WIDTH", "DEFAULT_ITEM_HEIGHT"},
        {"<init>", "addBig", "addSmall", "addHeader", "getRowWidth"},
        "findOption/applyUnsavedChanges folded into menu "
        "slider handling (apply on drag, save on release)"),
    "net/minecraft/client/gui/components/AbstractSliderButton": (
        {"SLIDER_SPRITE", "HIGHLIGHTED_SPRITE", "SLIDER_HANDLE_SPRITE",
         "SLIDER_HANDLE_HIGHLIGHTED_SPRITE", "TEXT_MARGIN",
         "DEFAULT_HEIGHT", "HANDLE_WIDTH", "HANDLE_HALF_WIDTH",
         "value", "dragging"},
        {"<init>", "onClick", "onDrag", "onRelease",
         "setValueFromMouse", "setValue", "updateMessage",
         "applyValue", "getSprite", "getHandleSprite"},
        "keyboard canChangeValue/narration deferred"),
    "net/minecraft/client/gui/components/AbstractOptionSliderButton": (
        set(), {"<init>", "applyValue"},
        "600ms delayed apply folded into apply-on-drag (stated)"),
    "net/minecraft/client/gui/components/Checkbox": (
        set(), {"<init>"},
        "sprite/label subset; no G2 screen uses it yet"),
    "net/minecraft/client/gui/components/LockIconButton": (
        set(), {"<init>"},
        "locked/unlocked sprite subset in WorldOptions"),
    "net/minecraft/client/gui/components/Button": (
        {"DEFAULT_WIDTH", "DEFAULT_HEIGHT"}, set(),
        "G2: slider/checkbox kinds, option value labels "
        "(generic/percent/pixel), action arg; narration/"
        "tooltip deferred"),
    "net/minecraft/client/Options": (
        {"fov", "bobView", "renderDistance"},
        {"load", "save", "processOptions"},
        "G2: ~95 options table with OG defaults/ranges/labels/"
        "storage keys; wired subset live, stored subset "
        "persisted, disabled subset present-but-disabled; "
        "datafix/tooltips deferred"),
    "net/minecraft/client/OptionInstance": (
        {"BOOLEAN_VALUES", "caption", "value"},
        {"createBoolean", "createButton", "get", "set"},
        "value-set mapping formulas in options.rs; codec/"
        "tooltip objects deferred"),
    "net/minecraft/client/KeyMapping": (
        {"name", "defaultKey", "category", "key", "order"},
        {"<init>", "getName", "getDefaultKey", "getCategory",
         "compareTo", "isUnbound"},
        "63 mappings defaults/categories/order; input state/"
        "rebind capture deferred (present-but-disabled)"),
    "net/minecraft/sounds/SoundSource": (
        set(), set(),
        "11 sources order/names/captions; audio absent"),
    "net/minecraft/world/entity/player/PlayerModelPart": (
        set(), set(),
        "7 parts order/captions; model rendering absent"),
    "net/minecraft/client/CloudStatus": (
        set(), set(), "enum values/labels; clouds absent (disabled)"),
}


def prior_ported(cls):
    fields, methods = set(), set()
    for key, acc in cls.items():
        if key.endswith("_member_accounting") and key != "g2_member_accounting":
            fields.update(acc.get("fields_ported", []))
            methods.update(acc.get("methods_ported", []))
    return fields, methods


def main():
    path = ROOT / "port-ledger.json"
    led = json.loads(path.read_text())
    by_name = {c["internal_name"]: c for c in led["classes"]}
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
        if "G2 2026-12-31" not in cls.get("evidence", ""):
            cls["evidence"] = (cls.get("evidence", "") + " | " + EVIDENCE
                               + f" Deferred: {reason}.").strip(" |")
        cls["destination_created"] = True
        cls["g2_member_accounting"] = {
            "fields_ported": fields_ported,
            "fields_deferred": fields_deferred,
            "methods_ported": methods_ported,
            "methods_deferred": methods_deferred,
        }
        total_f += len(fields_ported)
        total_m += len(methods_ported)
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
                        "GUI expansion G1+G2 done 2026-12-31 "
                        "(exact-OG title/select/create/edit/confirm "
                        "+ Options tree, APK stays 0.6.0, no bump; "
                        "G3+ not started); D NOT_STARTED")
    path.write_text(json.dumps(led, indent=1))
    print("newly TESTED_PARTIAL", newly)
    print("ported members (cumulative in G2 classes)", total_f, total_m)
    print("counts", counts)

    ppath = ROOT / "phase-ledger.json"
    ph = json.loads(ppath.read_text())
    touched = {
        "14.9": ("exact-OG Options tree: OptionsScreen grid "
                 "(FOV+Online, skin/sounds/video/controls/"
                 "language/chat/packs/accessibility/telemetry/"
                 "credits) + all sub-screens + WorldOptions "
                 "difficulty; wired FOV/sensitivity/GUI scale/"
                 "gamma/render-distance(capped)/bobView/invert, "
                 "stored volumes/toggles, disabled rest",
                 ["audio/video/chat/friends systems behind "
                  "stored+disabled controls",
                  "language metadata extraction beyond en_us",
                  "external resource packs"]),
        "14.11": ("AbstractSliderButton drag + handle sprites, "
                  "OptionsList layout/scroll, option value "
                  "labels (generic/percent/pixel), checkbox/"
                  "lock sprites, disabled greyed non-activating",
                  ["tooltips, narration, focus/keyboard "
                   "navigation, alt-list selector"]),
        "14.13": ("KeyMapping 63 defaults/categories/order + "
                  "KeyBinds list layout; rebind present-but-"
                  "disabled (no hardware forwarding), stored "
                  "key_ values verbatim",
                  ["rebind capture, hardware keyboard/mouse "
                   "input, controller"]),
        "14.15": ("touch slider drag (OG onClick/onDrag/"
                  "onRelease), options list drag scroll, "
                  "labelled Touch Controls section, invert "
                  "touch axes wired",
                  ["device verification on Helio G96",
                   "in-field text editing"]),
        "14.16": ("tests/g2_options.rs 10 tests + "
                  "tools/evidence_g2.py 100 checks",
                  ["Java oracle differential", "device tests",
                   "screenshot comparison"]),
        "15.1": ("options.txt full OG key set/order/encoding "
                 "(~95 options + key_/soundCategory_/"
                 "modelPart_/lang/resourcePacks), unknown "
                 "keys preserved (stated difference)",
                 ["datafix of old options versions"]),
        "15.2": ("key bindings stored/load/save verbatim, "
                 "controls toggles stored, touch preferences "
                 "wired",
                 ["rebind capture (hardware input)"]),
    }
    for phase in ph["phases"]:
        for sub in phase["subphases"]:
            if sub["id"] in touched:
                ev, remaining = touched[sub["id"]]
                sub["status"] = "PARTIALLY_COMPLETE"
                sub["parity_evidence"] = "G2 2026-12-31: " + ev
                sub["remaining_work"] = remaining
                sub["tests"] = ["tests/g2_options.rs",
                                "tools/evidence_g2.py"]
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

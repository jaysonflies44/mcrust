#!/usr/bin/env python3
"""Fix batch I stream 1 (GUI exactness) ledger update.

Promotes the two newly ported tooltip classes
(DefaultTooltipPositioner, TooltipRenderUtil) from
INSPECTED to TESTED_PARTIAL with reconciling member
accounting. Other classes touched by stream 1 were
already TESTED_PARTIAL (Options, CycleButton,
OptionsList, VideoSettingsScreen, CreateWorldScreen,
MenuTabBar, InventoryScreen,
CreativeModeInventoryScreen, ItemTabButton, Checkbox,
AbstractSliderButton, AbstractSelectionList, Screen,
PauseScreen) or stay INSPECTED honestly
(GuiGraphicsExtractor, AbstractButton,
LevelLoadingScreen: only slices ported). Idempotent.
Parity NOT_STARTED; device unverified pending Jayson
Helio G96 test."""
import collections
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EVIDENCE = (
    "I1 2026-12-31: decompiled individually (Vineflower, "
    "research/decompiled/i_gui/ local only) + JAR "
    "sprite/.mcmeta data; tests tests/i_gui.rs (8: every "
    "creative tab item icon classification, exact "
    "display.gui isometric projection, tab block icons "
    "isometric, tooltip cursor position + screen clamp + "
    "background rect, option cycle-button captions, "
    "loading layout, extraction whitelist, button "
    "hover/press highlighted outline states). Host "
    "screenshots McRust_i_*.png (host render, NOT phone). "
    "TESTED_PARTIAL, not parity. Device UNVERIFIED "
    "pending Jayson Helio G96 test."
)

# internal_name -> (fields_ported, methods_ported, reason)
PROMOTE = {
    "net/minecraft/client/gui/screens/inventory/tooltip/DefaultTooltipPositioner": (
        set(),
        {
            "positionTooltip(IIIIII)Lorg/joml/Vector2ic;",
            "positionTooltip(IILorg/joml/Vector2i;II)V",
        },
        "stateless position_tooltip fn; INSTANCE singleton "
        "and <init>/<clinit> not modelled",
    ),
    "net/minecraft/client/gui/screens/inventory/tooltip/TooltipRenderUtil": (
        {
            "BACKGROUND_SPRITE", "FRAME_SPRITE", "MOUSE_OFFSET",
            "PADDING_LEFT", "PADDING_RIGHT", "PADDING_TOP",
            "PADDING_BOTTOM", "MARGIN",
        },
        {
            "extractTooltipBackground(Lnet/minecraft/client/gui/"
            "GuiGraphicsExtractor;IIIILnet/minecraft/resources/"
            "Identifier;)V",
        },
        "PADDING folded into per-side consts; style-id sprite "
        "getters/lambdas and <init>/<clinit> deferred "
        "(single-line tooltips only)",
    ),
}


def main():
    path = ROOT / "port-ledger.json"
    ledger = json.loads(path.read_text())
    for cls in ledger["classes"]:
        spec = PROMOTE.get(cls["internal_name"])
        if spec is None:
            continue
        fields_ported, methods_ported, reason = spec
        cls["status"] = "TESTED_PARTIAL"
        cls["implementation_status"] = "TESTED_PARTIAL"
        cls["test_status"] = "TESTED_PARTIAL"
        cls["parity_status"] = "NOT_STARTED"
        cls["destination_created"] = True
        cls["last_reviewed"] = "2026-12-31"
        if "I1 2026-12-31" not in cls.get("evidence", ""):
            cls["evidence"] = cls.get("evidence", "") + " | " + EVIDENCE
        cls["i1_member_accounting"] = {
            "fields_ported": sorted(fields_ported),
            "fields_deferred": [
                {"name": f[0], "descriptor": f[1], "reason": reason}
                for f in cls["fields"]
                if f[0] not in fields_ported
            ],
            "methods_ported": sorted(methods_ported),
            "methods_deferred": [
                {"name": m[0], "descriptor": m[1], "reason": reason}
                for m in cls["methods"]
                if m[0] + m[1] not in methods_ported
            ],
        }
    counts = collections.Counter(c["status"] for c in ledger["classes"])
    ledger["counts_by_status"] = dict(counts)
    path.write_text(json.dumps(ledger, indent=2) + "\n")
    print("counts:", dict(counts))


if __name__ == "__main__":
    main()

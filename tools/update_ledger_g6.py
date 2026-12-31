#!/usr/bin/env python3
"""G6 ledger update: better downloading screen.

Platform bootstrap UI (src/platform/download.rs +
BootstrapRenderer + Java JNI events), NOT an OG class
port: no new TESTED_PARTIAL classes, counts unchanged
(471). Phase evidence updated for the download/cache/
GUI/Android subphases G6 actually touches. Idempotent.
Parity NOT_STARTED. G7 not started."""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MILESTONE = (
    "B PARTIALLY_COMPLETE; C PARTIALLY_COMPLETE — "
    "C1-C9 done 2026-12-30, C10 host acceptance "
    "PASS 2026-12-31, device acceptance pending; "
    "GUI expansion G1+G2+G3+G4+G5+G6 done 2026-12-31 "
    "(exact-OG title/select/create/edit/confirm + "
    "Options tree + survival/HUD/death + survival "
    "inventory/exact pause/item drops + creative "
    "abilities/fly + CreativeModeInventoryScreen + "
    "downloading screen with real-event terminal log/"
    "progress bar, APK 0.9.0; G7+ not started); "
    "D NOT_STARTED")


def main():
    path = ROOT / "port-ledger.json"
    led = json.loads(path.read_text())
    led["milestone"] = MILESTONE
    counts = {}
    for c in led["classes"]:
        counts[c["status"]] = counts.get(c["status"], 0) + 1
    led["counts_by_status"] = counts
    path.write_text(json.dumps(led, indent=1))
    print("port ledger milestone updated; counts", counts)

    ppath = ROOT / "phase-ledger.json"
    ph = json.loads(ppath.read_text())
    touched = {
        "4.2": ("download screen logs real manifest/metadata "
                "events with sizes + SHA-1 verification lines",
                ["full version resolution semantics beyond "
                 "26.4.1 pin"]),
        "4.3": ("asset index fetch/verify logged on the "
                "download screen; verified menu_background/"
                "dirt/font are NOT in index 36 (no early "
                "fetch possible, tools/evidence_g6.py)",
                ["index-driven resource loading beyond "
                 "panorama"]),
        "4.4": ("client JAR download reports real byte "
                "counts to Rust (percent/MB/speed), Range "
                "resume on retry, SHA-1 guard, corrupt "
                "partial discarded",
                ["full asset-object set download, "
                 "cancellation UI"]),
        "4.8": ("exact download error on screen + offline "
                "hint + tap-to-retry with stated resume/"
                "cache-reuse semantics",
                ["storage quota UX, background download"]),
        "4.9": ("cached-assets probe at startup: extracted "
                "OG assets load before re-verification so "
                "relaunch download screen uses OG "
                "menu_background/font; first launch "
                "procedural dirt fallback labelled",
                ["data migration across extract versions "
                 "beyond marker re-extract"]),
        "14.7": ("generating screen reuses download-screen "
                 "component with real chunk/section-count "
                 "log lines + real fraction bar; fake "
                 "indeterminate bar animation removed",
                 ["OG LoadingOverlay/level-loading parity, "
                  "chat/debug screens"]),
        "14.16": ("tests/g6_download.rs 8 tests + "
                  "tools/evidence_g6.py 45 checks + host "
                  "screenshots McRust_gui_download.png / "
                  "download_fallback.png eyeballed "
                  "(glyph fix)",
                  ["Java oracle differential",
                   "device tests",
                   "phone screenshot comparison"]),
        "16.1": ("APK 0.9.0 (versionCode 9), download screen "
                 "is the first-launch UI, Java overlay "
                 "retired except lib-load failure",
                 ["device run pending Jayson (G96)"]),
        "16.2": ("JNI nativeDownloadEvent + "
                 "nativeBootstrapCache (Java real events "
                 "-> Rust ProgressLog shared state)",
                 ["device verification of JNI event flow"]),
        "16.7": ("cache paths unchanged; partial .tmp kept "
                 "for resume, verified cache reused",
                 ["scoped-storage migration, quota"]),
        "16.8": ("INTERNET only permission; foreground "
                 "download with progress/error/retry UI; "
                 "no background download claimed",
                 ["background/foreground service behaviour, "
                  "metered-connection policy"]),
    }
    for phase in ph["phases"]:
        for sub in phase["subphases"]:
            if sub["id"] in touched:
                ev, remaining = touched[sub["id"]]
                sub["status"] = "PARTIALLY_COMPLETE"
                prior = sub.get("parity_evidence", "")
                if "G6 2026-12-31" not in prior:
                    sub["parity_evidence"] = (
                        (prior + " | ") if prior else "") \
                        + "G6 2026-12-31: " + ev
                sub["remaining_work"] = remaining
                sub["tests"] = ["tests/g6_download.rs",
                                "tools/evidence_g6.py"]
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

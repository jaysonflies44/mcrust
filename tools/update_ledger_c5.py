#!/usr/bin/env python3
"""C5 ledger update: meshing/rendering subset classes
TESTED_PARTIAL with reconciling member accounting (explicit
ported sets; everything else deferred with reason). Phase 13
subset + Phase 4/16 download subphases partial. Idempotent.
Parity stays NOT_STARTED.
"""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EVIDENCE = ("C5 2026-12-30: decompiled individually (Vineflower "
            "1.12.0, research/decompiled/primary/ local only), "
            "JAR blockstate/model/texture data checked via "
            "tools/evidence_c5.py (all pass); tests "
            "tests/c5_meshing.rs + tests/c5_decoders.rs + "
            "tests/c5_world_render.rs (model resolution, culling, "
            "shading, extraction, generated-world mesh; "
            "transcription-derived, not a Java oracle; device "
            "render unverified). TESTED_PARTIAL, not parity.")

# internal -> (ported fields, ported methods, reason)
PORTED_ONLY = {
    "net/minecraft/world/level/CardinalLighting":
        ({"down", "up", "north", "south", "west", "east", "DEFAULT"},
         {"byFace"},
         "record accessors/codec/NETHER/Type deferred; DEFAULT "
         "constants + byFace exact"),
    "net/minecraft/client/Camera":
        (set(), set(),
         "subset only: eye position/yaw/pitch/FOV-70 + OG-convention "
         "forward + view-projection matrix in camera.rs; entity "
         "attachment, frustum capture, fog, projection objects "
         "deferred to C6/Phase 13"),
    "net/minecraft/client/renderer/block/BlockModelLighter":
        (set(), set(),
         "subset only: flat lighting (CardinalLighting directional "
         "brightness + OG lightmap.fsh brightness curve) in "
         "block_model_lighter.rs; ambient-occlusion quad lighting "
         "deferred"),
    "net/minecraft/client/renderer/block/BlockStateModelSet":
        (set(), set(),
         "subset only: starter blockstate variant + model parent-"
         "chain/texture resolution from OG JSON in "
         "block_state_model_set.rs; baked-model registry, reload, "
         "multipart/conditional models deferred"),
    "net/minecraft/client/renderer/chunk/ChunkSectionLayer":
        (set(), {"translucent"},
         "SOLID/CUTOUT/TRANSLUCENT layers + translucent flag; "
         "pipeline/buffer-size/label members deferred (own GLES "
         "passes)"),
    "net/minecraft/client/renderer/chunk/SectionCompiler":
        ({"cutoutLeaves", "blockModelSet"}, {"compile"},
         "section compile to solid/cutout/translucent quads with "
         "OG culling subset; fluid renderer, block entities, "
         "VisGraph occlusion, transparency sorting deferred"),
}


def main():
    path = ROOT / "port-ledger.json"
    led = json.loads(path.read_text())
    by_name = {c["internal_name"]: c for c in led["classes"]}
    for internal, (ported_f, ported_m, reason) in PORTED_ONLY.items():
        cls = by_name[internal]
        fields_ported = [f[0] + f[1] for f in cls["fields"]
                         if f[0] in ported_f]
        fields_deferred = [{"name": f[0], "descriptor": f[1],
                            "reason": reason}
                           for f in cls["fields"]
                           if f[0] not in ported_f]
        methods_ported = [m[0] + m[1] for m in cls["methods"]
                          if m[0] in ported_m]
        methods_deferred = [{"name": m[0], "descriptor": m[1],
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
        cls["c5_member_accounting"] = {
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
                        "C1+C2+C3a+C3b+C4+C5 done 2026-12-30 "
                        "(registries; chunks; noise/density; "
                        "terrain/spawn; lighting; meshing/GLES "
                        "render + official client-JAR download, "
                        "APK 0.2.0 device test pending), C6 next; "
                        "D NOT_STARTED")
    path.write_text(json.dumps(led, indent=1))
    print("counts", counts)

    ppath = ROOT / "phase-ledger.json"
    ph = json.loads(ppath.read_text())
    touched = {
        "13.5": ("Starter textures decoded (own PNG) into GLES "
                 "texture-array atlas, nearest/clamp; official "
                 "client-JAR download verified",
                 ["mipmaps/anisotropy", "full atlas stitching",
                  "animated textures"]),
        "13.7": ("Camera eye/yaw/pitch/FOV 70, OG-convention "
                 "forward, view-projection, section frustum culling",
                 ["entity-attached camera (C6)", "fog"]),
        "13.8": ("SectionCompiler subset: 16^3 section meshing, "
                 "rebuild API = recompile section",
                 ["async rebuild scheduling", "VisGraph occlusion"]),
        "13.9": ("5x5 chunk playable radius, per-section VBO upload, "
                 "frustum-culled draw",
                 ["render-distance options", "chunk streaming"]),
        "13.10": ("Solid pass from OG model quads, depth+cull",
                  ["AO lighting", "entity/block-entity passes"]),
        "13.11": ("Cutout pass (leaves, alpha discard)",
                  ["cutout mip bias"]),
        "13.12": ("Translucent pass (glass force_translucent, blend, "
                  "depth-write off)",
                  ["transparency sorting", "water/fluids"]),
        "13.13": ("Blockstate variants + model parent chains + "
                  "texture refs + rotations resolved from OG JSON "
                  "for starter set",
                  ["multipart/conditional models", "non-starter "
                   "content", "item models"]),
        "13.16": ("Directional CardinalLighting + lightmap curve + "
                  "sky clear #78a7ff",
                  ["sky/clouds/weather rendering", "fog", "AO"]),
        "13.22": ("Raw GLES 3.0 renderer on B3 shell, APK 0.2.0 "
                  "host-audited",
                  ["physical-device verification (Jayson)",
                   "Vulkan fallback evaluation"]),
        "4.6": ("Starter textures/models/blockstates + worldgen "
                "data loaded from verified extracted client JAR",
                ["sounds/fonts/shaders loading", "resource packs"]),
        "4.9": ("Android cache paths + on-device download with "
                "retry UI (device unverified)",
                ["device verification", "storage limits"]),
        "16.7": ("App files-dir cache for JAR + extracted data",
                 ["migration", "device verification"]),
        "16.8": ("INTERNET permission, official-host allowlist, "
                 "progress + tap-retry",
                 ["background download", "device verification"]),
    }
    for phase in ph["phases"]:
        for sub in phase["subphases"]:
            if sub["id"] in touched:
                ev, remaining = touched[sub["id"]]
                sub["status"] = "PARTIALLY_COMPLETE"
                sub["parity_evidence"] = "C5 2026-12-30: " + ev
                sub["remaining_work"] = remaining
                sub["tests"] = ["tests/c5_meshing.rs",
                                "tests/c5_decoders.rs",
                                "tests/c5_world_render.rs",
                                "tools/evidence_c5.py"]
                sub["last_updated"] = "2026-12-30"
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

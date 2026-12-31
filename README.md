# McRust

Faithful Rust port of the Minecraft Java Edition **26.4.1** client,
governed strictly by `MASTER_PROMPT.md`. Project name: McRust.

Current truth (2026-12-30): **Milestone A audit complete; Milestone B
PARTIALLY_COMPLETE (B1-B5 tasks done, foundation partials remain).** The supplied
client JAR was verified against official Mojang metadata; all
11,761 classes / 573 packages / 35,199
entries are inventoried with a Rust destination and honest status per
class; the 120 named FIRST_PLAYABLE_BASE classes have port-pending files
in a mirrored module tree with a green build/test harness.
**Nothing is playable yet.** B3 decided raw GLES 3.0 + Java
Activity/GLSurfaceView + JNI and built a signed shell-proof
McRust_0.1.0.apk (host-audited, device run pending). B4 built the
official asset pipeline skeleton (verified content-addressed cache,
host fetcher; live index-36 chain verified, audit-drift recorded in
ASSETS_AND_DATA.md; no on-device download or INTERNET permission yet).
B5 added diagnostics/logging + panic hook (src/platform/log.rs) and
the ledger workflow gate (`python3 tools/gate.py`); host tests 89
passed (65 B + 13 C1 + 11 C2). Remaining B partials: APK device run pending, on-device asset
download + INTERNET in C, Phase 1 subphases partial. C1 done
2026-12-30: registries + starter block/item definitions + block
states with exact OG ids/order (1,311 block / 1,686 item names,
starter definitions, rest reserved). C2 done 2026-12-30: chunk/
section/palette storage + heightmaps (overworld -64/384, 24
sections; exact palette thresholds). C3-C9 done 2026-12-30: terrain/spawn, lighting, GLES rendering
(APK 0.2.0), player physics + Android touch (APK 0.3.0),
raycast/break/place/hotbar (APK 0.4.0), title/menu/pause/HUD
(APK 0.5.0), save/load round-trip (APK 0.6.0, device test
pending). C10 host acceptance PASS 2026-12-31
(tests/c10_acceptance.rs, 15 steps); device
acceptance pending — see
ACCEPTANCE_FIRST_PLAYABLE_BASE.md. GUI expansion
G1-G12 done 2026-12-31 (exact-OG title/select/
create/edit, Options tree, survival/HUD/death,
survival inventory + exact pause + item drops,
creative abilities/fly + creative inventory,
downloading screen with real-event log/progress,
render-distance fog/chunk streaming cap 3, player
model/F5, first-person hand, smooth lighting/AO/
lightmap/sky/shadow, worldgen biomes/features,
water/lava, bobbing/animations, OG sounds starter
subset; APK 0.15.0, audio/device unverified).
Milestone C PARTIALLY_COMPLETE, stopping before D.

Start with AUDIT_REPORT.md, PORT_STATUS.md, FIRST_PLAYABLE_BASE_PLAN.md.
The original JAR and any decompiled output are local research material
only and are never redistributed with this project.

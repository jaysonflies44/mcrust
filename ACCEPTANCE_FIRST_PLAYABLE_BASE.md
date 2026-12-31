# Acceptance Record — FIRST_PLAYABLE_BASE (McRust, Milestone C10)

Date: 2026-12-31 (overnight run, Jayson asleep; strict master
prompt, stop before Milestone D).

## Verdict wording (exact)

**Milestone C: PARTIALLY_COMPLETE — host acceptance PASS,
device acceptance pending.**
On 2026-12-31 (writes restored) the C10 harness executed:
`cargo test --offline --test c10_acceptance -- --nocapture`
— **15 steps PASS** (title -> create seed 42 -> generate
5x5, spawn (-32,71,0) -> mesh 883 quads -> land -> walk
5.53 blocks -> jump +1.25 -> break dirt in 16 ticks ->
relight sky 0->15 + dirty remesh -> place oak_log axis=Y
-> pause freeze -> save -> load -> persistence -> resume
walk 6.22 blocks). First execution found one harness bug,
not a game bug: the resume step reused the spawn walk
direction into rising terrain (step height 0.6 correctly
blocks a one-block rise; covered only 0.39 blocks). Fixed
by choosing the clear direction at the restored position
(`clear_direction` in the harness); assertion unchanged
(>0.5 blocks, actual 6.22). Full gate: ALL CHECKS PASSED, 215 host tests. **Device acceptance is explicitly pending**
Jayson's Helio G96 run. No device acceptance,
full-version parity, or Milestone D claim is made.

World screenshot: `McRust_world_seed42.png` (1280x720) —
host software render (tools/world_shot.py) of the real
seed-42 mesh dump (examples/world_shot_dump.rs: C3
generation + C4 lighting + SectionCompiler meshing, 85,048
solid quads) with OG textures from the verified JAR cache,
camera at spawn eye (-31.5, 72.62, 0.5), yaw -90 (east),
pitch 8, FOV 70, sky #78a7ff. Clean world shot, no HUD.
Not a phone screenshot; no device evidence claimed. No
trees/leaves/glass appear because features are deferred
and the generated starter world contains none.

## Build under acceptance

- App: McRust 0.6.0 (APK unchanged in C10; only a test and
  docs were added, no shipped-lib change, so no 0.7.0
  relabel of an identical APK).
- APK: `McRust_0.6.0.apk`, 1,679,831 bytes,
  SHA-256 `605b5711336a92c9ae35d38e62df05aa657de45a499578b39c5b126dbd4ceadb`,
  arm64-v8a `libmcrust.so`, INTERNET only permission
  (host-audited in C9; device UNVERIFIED).
- Source zip: `McRust_0.6.0-source.zip`, 5,770,969 bytes,
  refreshed 2026-12-31 (hash in delivery report),
  keystore inside Jayson's copy, research/JAR/decompiled/
  target excluded (verified by listing in C10). Note: the
  zip refreshed 2026-12-31 to include the C10 harness,
  docs, screenshot tooling (examples/ + tools/world_shot.py);
  713 files.
- Platform: host Linux x86_64 for automated evidence;
  Android APK host-audited only. Target device (Jayson):
  Helio G96, arm64 — **DEVICE UNVERIFIED**.

## §9.5 checklist

| # | Item | Host | Device |
|---|---|---|---|
| 1 | Launch app; record device/build | PARTIAL — menu state machine + APK structure host-audited (C8/C9); C10 harness starts at Loading->Title | PENDING — Jayson install/run, report model/Android/GL strings |
| 2 | Title/menu -> create/enter generated local world | PASS — C10 executed 2026-12-31 (seed 42, name "Acceptance World", 5x5 chunks) | PENDING |
| 3 | Move/look; gravity/collision per traced rules | PASS — C10 walk 5.53 blocks, jump +1.25, land; resume walk 6.22 after reload | PENDING (touch) |
| 4 | Target block; break it; world/render update | PASS — C10 timed break 16 ticks, relight sky 0->15, dirty remesh 210->213 quads | PENDING |
| 5 | Select starter block in hotbar; place it; update renders | PASS — C10 oak_log axis=Y placed, count 64->63, landed on it | PENDING |
| 6 | Pause/exit to menu; leave world | PASS — C10 pause freeze + save-and-quit to title | PENDING |
| 7 | Reload saved world; edits/player persist | PASS — C10 reload: log+axis, player pos/rotation, inventory/selected persist | PENDING |
| 8 | Automated tests for the loop pass | C10 acceptance 15/15 steps PASS 2026-12-31; full gate result in PORT_STATUS.md | n/a |
| 9 | Known limitations + exact coverage written | PASS — this record + KNOWN_DIFFERENCES.md + UNIMPLEMENTED.md | n/a |

## Exact content / system coverage

- Starter blocks (11 incl. air): grass_block, dirt, stone,
  cobblestone, oak_planks, oak_log (axis), oak_leaves,
  glass, sand, bedrock, air; block items for the 10
  placeable; granted starter loadout 64 each of nine
  (stated deviation from OG empty spawn inventory).
- World: fixed biome minecraft:plains, 5x5 chunks around
  spawn (radius 2), OG density/material/aquifer-substance
  terrain for starter scope; non-starter blocks
  substituted/omitted and counted (deepslate->stone etc.);
  fluids omitted and counted (water/lava cells become
  air); no caves/carvers/structures/features/entities.
- Simulation: in-process subset (DECISIONS.md C8); no
  server thread, packets, or protocol — Phase 12
  NOT_STARTED. Survival break/place/hotbar/inventory
  subset; deterministic starter loot direct to inventory
  (item entities deferred); falling sand subset.
- Rendering: GLES 3.0, OG blockstate/model/texture path
  for starter set, solid/cutout/translucent passes,
  cardinal shading + lightmap curve, frustum-culled
  sections, dirty-section remesh; no AO/sky/clouds/fog/
  entity/hand rendering.
- Persistence: OG-shaped NBT/region/level/player/options
  subset for starter scope; not full vanilla-save
  compatibility; vanilla loading a McRust save untested.
- Audio: none. Chat/commands/multiplayer/Realms: none.

## Ledger reconciliation (C10, unchanged class statuses)

- Classes: 391 TESTED_PARTIAL, 11,370 INSPECTED,
  0 parity-verified, of 11,761.
- Subphases: 5 COMPLETE, 106 PARTIALLY_COMPLETE,
  113 NOT_STARTED, of 224. Parent phases: 16
  PARTIALLY_COMPLETE, 3 NOT_STARTED (12 networking,
  17 optimization, 18 parity audit).
- Milestones: A audit delivered; B PARTIALLY_COMPLETE;
  C PARTIALLY_COMPLETE (C1-C10 done at host level,
  device acceptance pending);
  D NOT_STARTED — do not begin without Jayson's go.

## LOC (C10 count, generated/docs/ledgers excluded)

- Rust src: 51,032 lines / 496 files
- Rust tests: 7,552 lines / 24 files (incl. C10 harness)
- Python tools: 8,015 lines / 30 files
- Android Java: 673 lines / 1 file

## Device test steps for Jayson (when awake)

1. Install `McRust_0.7.0.apk` (installs over earlier
   McRust; same key). Report phone model + Android
   version.
2. First launch: allow internet; watch official Mojang
   download progress (manifest -> metadata -> client JAR,
   hash-verified). Report any error text exactly, and
   whether tap-retry was needed. Second launch should
   reuse cache without re-downloading.
3. Title screen: report splash/logo/menu rendering,
   panorama/background, any garbled text or overlap.
4. Singleplayer -> Create New World: set a name and a
   seed (try 42), create. Report generating progress and
   time to enter world.
5. In world: report terrain/textures/lighting look,
   HUD hotbar/crosshair, FPS feel, any invisible walls
   at the 5x5 edge.
6. Move with left joystick, drag right side to look,
   JUMP/SNEAK/SPRINT buttons. Report control feel,
   collision, falling through ground, stuck spots.
7. Aim at a block: outline visible? Hold BREAK until it
   breaks (crack stages), check drop count in hotbar.
   Select oak_log in hotbar, tap/hold PLACE against a
   side face and a top face; report axis orientation and
   count decrement.
8. Pause (button or Back): world freezes; Resume works;
   Options FOV/sensitivity/GUI scale change visibly.
9. Pause -> Save & Quit to title; Singleplayer list
   shows the world with name/date; load it; verify your
   broken/placed blocks, position, hotbar selection and
   counts persisted.
10. Rotate/background/resume the app mid-world; report
    surface recreation, black screen, crash, or state
    loss. Screenshot anything wrong.

Next steps after device report: fix device findings
within C scope, refresh source zip, then Milestone D
only on Jayson's explicit go.

## G4 acceptance (2026-12-31, host only)

- Survival inventory exact OG 176x166/46 slots,
  interactions + touch gestures + E/Q/F keys tested
  (tests/g4_inventory.rs, 8 tests); exact
  singleplayer PauseScreen layout tested (no LAN
  row in 26.4.1 OG); bounded ItemEntity drop/
  pickup tested. Evidence tools/evidence_g4.py
  75 checks. 255 host tests total.
- GUI screenshots host software render (real draw
  data + OG textures, NOT phone), eyeballed:
  ~/workspace/your_files/McRust_gui_title.png,
  McRust_gui_select_world.png (real created world),
  McRust_gui_create_world.png,
  McRust_gui_options.png, McRust_gui_inventory.png,
  McRust_gui_pause.png, McRust_gui_hud.png.
- APK 0.7.0 + source zip (keystore inside);
  device acceptance still pending Jayson's Helio
  G96 run (inventory touch feel, pause, drops).
  G5 not started.

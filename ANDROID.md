# Android — McRust

Android is a real target from the start (master prompt §15/Phase 16), not
a desktop build on a phone. B3 (2026-12-30) decided the platform shell
with evidence and built the smallest honest shell proof. **Nothing is
playable; the APK has not yet run on Jayson's phone** — device results
must be distinguished from host/APK-structure results in every report.

## B3 decision (evidence in DECISIONS.md)

- **Rendering backend: raw OpenGL ES 3.0** through a thin own FFI layer
  (`src/android/mod.rs`, `#[link(name = "GLESv3")]`), zero external
  crates. wgpu/glow/macroquad/miniquad/ash rejected for now with reasons
  and revisit triggers in DECISIONS.md.
- **Shell: plain Java `Activity` + `GLSurfaceView`** (EGL context owned
  by Android, real surface lifecycle) calling the Rust cdylib
  (`libmcrust.so`) over raw JNI — no Gradle, no `jni` crate, manual
  aapt2/d8/zipalign/apksigner packaging (`android/build-apk.sh`).
- **JNI registration:** `System.loadLibrary("mcrust")` runs in the
  Activity's own static initializer so app-class native methods register
  under the app classloader. (NativeActivity loads the .so under the
  boot classloader; app-class `native` methods then throw
  `UnsatisfiedLinkError` even with symbols exported.) Load/call failures
  are caught and shown on screen naming the exact step, never silent.
- **Lifecycle:** `preserveEGLContextOnPause=false` — pause really
  destroys the EGL context; `onSurfaceCreated` re-initialises native
  state and bumps a surface generation counter (future GPU resources key
  off it). `onPause`/`onResume` forward to both `GLSurfaceView` and
  native state; paused frames are not drawn or counted. Resize/rotation
  arrives via `onSurfaceChanged` (`configChanges` set, landscape locked).
- **Capability evidence:** on surface creation the native code logs real
  `GL_VENDOR`/`GL_RENDERER`/`GL_VERSION` to logcat (tag `McRust`). The
  overlay shows surface size, frames drawn and touches seen, so a device
  run is verifiable by eye + logcat, not assumed.
- **Manifest:** label `McRust`, package `dev.mcrust`, version 0.1.0 (1),
  landscape, `uses-feature glEsVersion 0x00030000 required`,
  minSdk 24 (arm64 + GLES 3.0 baseline; NDK linker API 24 matches),
  targetSdk 34 (installed platform/build-tools 34.0.0).
  **No permissions.** `INTERNET` is deliberately absent in B3 and
  still absent after B4: B4 built the pipeline skeleton + host fetcher
  but no on-device download code exists in the APK yet, so declaring
  the permission now would be pre-claiming (DECISIONS.md B4, with the
  measured ureq cost). It is added in Milestone C together with the
  on-device fetcher and scoped-storage/cache paths (16.7/16.8).
- **ABI:** `arm64-v8a` only (Helio G96 target). Other ABIs are not
  claimed until a device needs one.
- **Signing:** `android/mcrust.keystore` generated locally by
  `build-apk.sh` on first run (password from
  `$MCRUST_KEYSTORE_PASSWORD`, documented local-dev default in the
  script). Keystore belongs in Jayson's own source zip only; scrub
  keystore + password before sharing the project with anyone else.

## Device evidence and open verification

- Target device (Jayson): Helio G96 phone, arm64. Browser-checked
  2026-12-30: MediaTek's Helio G96 page lists GPU **Arm Mali-G57 MC2**;
  secondary sources report OpenGL ES 3.2 and Vulkan 1.1 for Mali-G57
  (some databases claim Vulkan 1.3 hardware capability — the version a
  given phone's driver actually exposes is **unverified** until read
  from the device). GLES 3.0 is therefore the safe baseline; the shell
  logs the real GL strings on first device run.
- Jayson's exact phone model / Android version: **unverified** (not
  recorded). First device run must record: model, Android version,
  overlay values, logcat `GL_*` lines, pause/resume + rotation behaviour.
- Host evidence only so far: APK structure/signature audit and host
  lifecycle unit tests (BUILDING.md, TESTING.md). No emulator claim.

## Touch mapping design (Phase 14.15/16.5 — design in B3, implement in C)

Principle: touch produces the same semantic actions as the original
keyboard/mouse controls (master prompt §14.15 "without changing core
game semantics"); the mapping layer lives in platform/input code and
contains no game rules. Exact original bindings are traced from
`KeyMapping`/`MouseHandler`/`KeyboardHandler` when those classes port
in C; the layout below is the B3 design to implement against them.

| Touch control | Semantic action (original equivalent) | Notes |
|---|---|---|
| Drag on right half of screen | Mouse look (yaw/pitch) | Relative drag, sensitivity setting; no absolute-position aiming |
| Virtual joystick, left side | WASD movement vector | Analog magnitude → walk/sprint threshold per traced rules; release = stop |
| Jump button (right, above hotbar) | Jump (Space), hold to keep jumping/swim up | Same repeat semantics as held key |
| Sneak button (left, near joystick) | Sneak (Shift), toggle or hold | Toggle option; also descend in flight per original |
| Hold on block / crosshair target | Attack/break (hold left mouse) | Hold duration/progress exactly per traced break rules; releasing cancels like mouse release |
| Tap (short, on target) | Use/place (right mouse click) | Tap vs hold distinguished by time+movement thresholds, recorded as settings |
| Hotbar slot tap | Select hotbar slot (number keys / scroll) | Direct slot selection; swipe on hotbar = scroll selection |
| Pause button (top corner) / Android Back | Pause menu (Esc) | Back in menus = back/close screen; Back in world = pause, never instant exit |
| Inventory button | Inventory screen (E) | Screen input then follows GUI rules (14.8) |

Rules: multi-touch tracked per pointer id (joystick + look + buttons
simultaneously); controls never overlap the hotbar; UI scale/density
from display metrics; every control has a keyboard/mouse equivalent path
unchanged. B3 implements none of this — only raw touch counting in the
shell proof. Implementation and tests are Milestone C (Phase 14.15).

## Remaining Android work

B4 (done 2026-12-30): pipeline skeleton + host fetcher; APK rebuilt
(340,439 B, still zero permissions — aapt2 dump permissions shows none)
because the library gained `src/platform/`; device run still pending.
C: on-device asset download + cache paths + `INTERNET` (16.7/16.8),
touch implementation (16.5), frame pacing/refresh (16.6), audio
focus (16.9), GLES capability fallback behaviour beyond the 3.0 floor
(16.10 — currently: install-time `uses-feature` gate + on-screen error),
memory/thermal/process-death (16.12), physical-device matrix (16.13).

## C5 update (2026-12-30)

McRust_0.2.0.apk: INTERNET permission added (only permission) for
first-launch official client-JAR download (progress overlay,
tap-to-retry on failure, official-host allowlist). Cache under app
files dir (`mcrust-cache/`). GLES world renderer + drag-look proof;
device run pending Jayson (Helio G96): check download, overlay
status, world visibility, drag look, pause/rotation recreation.

## C6 update (2026-12-30)

McRust_0.3.0.apk: player spawns at world spawn, 20 TPS physics
with partial-tick camera interpolation, multitouch controls
(left joystick move, push far = sprint; drag right side look;
right buttons JUMP upper / SNEAK lower / SPRINT lower-left,
drawn as translucent squares + crosshair; text labels in Java
overlay until C8 HUD). INTERNET remains the only permission.
Device run pending Jayson: check movement/jump/look/buttons,
pause/rotation, overlay status.

## C7 update (2026-12-30)

McRust_0.4.0.apk: targeted-block outline + crack overlay,
hold BREAK (top right) to mine with OG timing, tap/hold PLACE
to place the selected hotbar block, bottom hotbar tap row to
select (icons + stack counts), falling sand, edit relight +
section remesh. Survival rules with granted starter loadout.
INTERNET remains the only permission. Device run pending
Jayson: check outline/crack, break/place, hotbar selection,
sand falling, pause/rotation.

## C8 (APK 0.5.0, 2026-12-30, device unverified)
- Activity polls nativePollAction (QUIT / INPUT:name|seed /
  CREATE:seed), keyboard AlertDialog for name/seed (failures
  shown on screen), onBackPressed -> nativeBack, panorama_0
  asset-index download (hash/size verified, fallback stated),
  overlay only during loading/generating/error.
- Native: menu state machine, GUI GLES renderer (OG sprites/
  font/lang from runtime assets), pause tick freeze.

## C9 (APK 0.6.0, 2026-12-30, device unverified)
- App-private storage: <filesDir>/saves/<world id>/ (level.dat,
  data/minecraft/world_gen_settings.dat, dimensions/minecraft/overworld/region/*.mca,
  players/data/<uuid>.dat, session.lock) and
  <filesDir>/options.txt. No broad storage permission;
  INTERNET remains the only permission.
- Create saves on entry; pause Save-and-Quit saves before
  title (failure stays in pause); autosave every 6,000 ticks;
  Android pause saves options + active world. SelectWorld
  lists real saved worlds (first 8, corrupt flagged); load
  restores edits/player/inventory/selected/time for supported
  data. Device run pending Jayson: create, edit, quit,
  relaunch, continue, verify persistence on phone.

## G4 (APK 0.7.0, 2026-12-31, device unverified)
- Survival inventory: INV touch button (top right,
  left of pause) or hardware E opens; Back/E closes.
  Tap slot = primary pickup/place/swap; long-press
  450 ms = secondary (split half / place one) +
  tooltip item name; drag slot->slot =
  pick/place/swap; double-tap = gather same item;
  MOVE toggle + tap = quick-move; DROP button =
  drop one (carried or tooltip slot); tap outside
  panel with carried stack drops all. Hardware
  keyboard forwarded via nativeKey: E inventory,
  Q drop selected (Ctrl+Q all), F offhand swap,
  1-9 inventory swap, Esc back.
- Dropped items are bounded ItemEntities in world
  (fall/land/merge/pickup after delay).
- Pause exact OG singleplayer set; Advancements/
  Statistics/friends/other-players/report/feedback
  present-but-disabled. INTERNET remains the only
  permission. Device run pending Jayson.

## G5 (APK 0.8.0, 2026-12-31, device unverified)
- Creative gamemode (create world or Pause > World
  Options personal gamemode, applies live): instabreak
  (hold to repeat), placement does not consume, no
  fall/hunger/health loss. Fly: double-tap JUMP
  toggles; while flying JUMP/SNEAK relabel FLY UP/
  FLY DN, sprint = faster flight, landing ends flight.
- INV/E opens CreativeModeInventoryScreen in creative:
  14 OG tabs, tap tab select, long-press tab/slot =
  tooltip, tap slot pick (copy/grow), long-press
  shrink, drag pick/place, MOVE+tap max-stack/
  quick-move, DROP throw one, tap outside drop carried
  all, search tab tap search box = keyboard dialog,
  scrollbar drag (hotbar tab), destroy slot clears
  carried (MOVE+tap clears inventory), survival tab =
  inventory contents. Empty tabs honest (starter items
  only). Hardcore present-but-disabled. INTERNET only
  permission. Device run pending Jayson.

## G6 (APK 0.9.0, device unverified)
- First-launch downloading screen in Rust (GLES):
  dirt background (OG menu_background tiling when
  cached/extracted assets exist; procedural
  dirt-brown fallback + own tiny monospace font on
  first launch, labelled), terminal log of real
  Java/Rust events via JNI nativeDownloadEvent,
  real byte progress bar (percent/MB/speed),
  indeterminate phases empty-track labelled, exact
  error + offline hint + tap-to-retry (Range resume
  when server allows). nativeBootstrapCache loads
  cached OG GUI assets before re-verification.
  Generating screen reuses the component with real
  chunk counts. Java overlay only for library-load
  or non-download native failures. INTERNET remains
  the only permission. Device run pending Jayson:
  first-launch download log/bar, retry after
  airplane-mode failure, relaunch cached-assets
  screen, generating log.

## G7 (APK 0.10.0, device unverified)
- Render-distance fog (environmental spherical +
  render-distance cylindrical), chunk streaming around
  player with effective radius cap 3 (49 chunks, stated
  G96 perf guard; OG option 2..32 preserved), budgeted
  1 load / 4 meshes / 4 unloads per frame, invisible
  wall removed, saved chunks overlay streamed area,
  edits retained on unload/save.
- Player model Steve wide (slim geometry implemented),
  walk/sneak/attack/head, F5 touch button + key cycles
  first/third-back/third-front, shadow blob.
- First-person hand arm/held block 3D main+off, equip/
  swing/bob subset, hand FOV 70 + depth clear.
- Smooth lighting + AO (ambientOcclusion live),
  lightmap day/night + gamma, sky/fog colour, sun/moon/
  stars/sunrise subset. INTERNET only permission.
  Device run pending Jayson: fog edge, streaming walk,
  F5 model, hand, AO toggle, perf/thermals on G96.

## G12 sounds (APK 0.15.0 vc15, device unverified)
- Java downloads sounds.json + SFX .ogg set from
  official asset index, hash/size verified, real
  download-screen counts; music tracks on demand.
- Rust queues playback commands over JNI
  (nativePollSoundCommands/nativeSoundFinished);
  Java SoundPool plays short sounds, MediaPlayer
  stream/looping/music, constant-power stereo pan,
  pitch clamp/rate, pause except music/UI, app
  pause/resume. No own Vorbis decoder.
- Audio/device UNVERIFIED pending Jayson Helio
  G96 test.

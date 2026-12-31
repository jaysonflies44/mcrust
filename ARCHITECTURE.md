# Architecture — McRust (B1 layout landed 2026-12-30)

Binding structure decisions from the master prompt; B1 implemented the
crate/module skeleton for the 120 named classes only:

- `src/` mirrors the JAR package hierarchy exactly (see PACKAGE_TREE.md);
  one file per class, `$` → `__` for nested/anonymous, snake_case stems,
  keyword stems get trailing `_`.
- Cross-cutting code lives outside the mirror: `java_compat/`,
  `graphics/`, `platform/`, `android/`, `runtime/`, `testing/` — added
  only when a bounded task needs it, never as empty scaffolding.
- Platform/Android code must not contain game rules; rendering backend is
  separate from rendering/game semantics.
- The local-world path (integrated server classes exist in this JAR) is
  an explicit B decision, documented in DECISIONS.md when made.

## B3 platform shell (2026-12-30)

- `src/android/mod.rs` is the first cross-cutting module: a
  platform-independent surface/lifecycle state machine (host-tested)
  plus, under `cfg(target_os = "android")`, raw JNI exports and GLES 3.0
  FFI. No game rules. Crate is `cdylib + rlib` (`libmcrust.so`).
- `android/` holds packaging outside the Rust mirror: manifest, plain
  Java `dev.mcrust.McRustActivity` (GLSurfaceView), `build-apk.sh`
  (manual aapt2/d8/zipalign/apksigner, no Gradle). Rendering backend
  (raw GLES 3.0) is isolated behind this platform boundary; renderer
  semantics (Phase 13) will sit above it, never inside Java/JNI glue.
- Decision + rejected alternatives: DECISIONS.md (B3). Touch design:
  ANDROID.md. Nothing playable; APK not yet device-verified.

## B4 asset pipeline (2026-12-30)

- `src/platform/` is the second cross-cutting module: `assets.rs`
  (manifest/metadata/index resolution, `Fetcher` trait, verified
  content-addressed cache), `json.rs`, `sha1.rs` — zero external
  crates, no game rules, no invented `net/minecraft` classes. The
  mirrored resource classes (Phase 4.1/4.5/4.6) port in C above this
  layer.
- Transport boundary: library code never opens sockets in B4; the
  host fetcher is `tools/fetch_assets.py` (official endpoints only).
  On-device transport + INTERNET + Android cache paths are C work
  (DECISIONS.md B4 for the measured ureq evaluation).

## B5 diagnostics + ledger workflow (2026-12-30)

- `src/platform/log.rs`: levels/targets/atomic filter, `Sink` trait
  (stderr host, Android logcat FFI, MemorySink capture), optional
  monotonic timestamp, panic hook + configurable last-panic record
  path. The B3 shell's private logcat FFI moved here; Android shell
  logs via `log_info!("android.shell", ...)` and installs the panic
  hook (no record path until cache dir wiring in C).
- `tools/gate.py` is the single local-check command;
  `tools/ledger_check.py` validates ledger/plan/status consistency.
  AGENTS.md gate rule binds every future task to both.

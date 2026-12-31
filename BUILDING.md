# Building — McRust

Nothing to build yet (Milestone A is audit tooling). Verified host facts
(2026-12-30): cargo 1.101.0 / rustc 1.101.0 at `~/.cargo/bin`, installed
targets include `aarch64-linux-android`, `x86_64-unknown-linux-gnu`,
`wasm32-unknown-unknown`; Android SDK build-tools 34.0.0, platforms
android-29 and android-34; NDK r28c (28.2.13676358) in
`~/workspace/android-toolchain/`; host Java/OpenJDK 17.0.21.1 (javap and
Vineflower 1.12.0 read the Java 25 class files in sample tests; the
original client itself requires Java 25 and cannot run on this host JVM);
Python 3.12.3 runs the audit tools:

    python3 tools/run_audit.py     # regenerate inventories/ledgers/docs
    python3 tools/verify_audit.py  # reconciliation gate

Real build instructions are added in Milestone B only after they are
verified by running them.

## B1 verified commands (run 2026-12-30, cargo/rustc 1.101.0)

    python3 tools/gen_b1_layout.py   # regenerate 120-class layout (idempotent)
    cargo build --offline            # green
    cargo test --offline             # 3 passed (tests/foundation.rs)
    cargo run --offline              # prints B1 foundation status line
    cargo clippy --offline --all-targets -- -D warnings   # clean
    cargo fmt --check                # clean
    cargo check --offline --target aarch64-linux-android --lib  # green
    python3 tools/verify_audit.py    # Milestone A gate still passes

Zero external dependencies, so `--offline` builds need no registry.
The Android check is a type-check only — no linker/packaging yet
(B3/Phase 16). Nothing playable exists at B1.

## B2 verified commands (run 2026-12-30)

    python3 tools/reference_b2.py    # transcription vectors for tests
    cargo build --offline
    cargo test --offline             # 33 passed
    cargo clippy --offline --all-targets -- -D warnings
    cargo fmt --check
    cargo check --offline --target aarch64-linux-android --lib
    python3 tools/verify_audit.py    # incl. exact B2 TESTED_PARTIAL set

(cargo/rustc are at ~/.cargo/bin; ensure it is on PATH.)

## B3 verified commands (run 2026-12-30)

    ./android/build-apk.sh   # cargo aarch64 release + javac/d8/aapt2/
                             # zipalign/apksigner -> McRust_0.1.0.apk
    cargo test --offline     # 39 passed (33 B1/B2 + 6 shell lifecycle)
    cargo clippy --offline --all-targets -- -D warnings
    cargo fmt --check
    cargo check --offline --target aarch64-linux-android --lib

APK audit (host evidence only, not a device run): 336,343 bytes,
SHA-256 62f73b94266fb1b2a4f4ce6b14b4ee6e92d28462c9e345617777baf118a2256b
(delivered copy; rebuilds differ in zip timestamps, size identical);
apksigner verify OK (v2+v3, 1 signer); aapt2 badging: dev.mcrust
0.1.0/1, sdkVersion 24, targetSdk 34, label McRust, uses-gl-es 0x30000,
native-code arm64-v8a; aapt2 dump permissions: none. unzip -l: 7 unique
entries (manifest, resources.arsc, classes.dex 8,440 B,
lib/arm64-v8a/libmcrust.so 316,840 B stored, 3 signing files); readelf:
ELF64 AArch64 DYN, NEEDED libGLESv3/liblog/libdl/libc; all 6
Java_dev_mcrust_McRustActivity_* symbols exported. Toolchain: SDK
build-tools 34.0.0, platform android-34, NDK r28c clang API-24 linker,
host javac/keytool (OpenJDK 17). Keystore: android/mcrust.keystore
generated locally by the script; Jayson's zip only, scrub before
sharing (ANDROID.md). Copy delivered to ~/workspace/your_files/.

## B4 verified commands (run 2026-12-30)

    cargo build --offline
    cargo test --offline     # 58 passed (39 B1-B3 + 8 platform unit
                             # + 11 tests/b4_assets.rs)
    cargo clippy --offline --all-targets -- -D warnings
    cargo fmt --check
    cargo check --offline --target aarch64-linux-android --lib
    cargo clippy --offline --target aarch64-linux-android --lib -- -D warnings
    python3 tools/fetch_assets.py --version 26.4.1
                             # live official manifest+metadata+index
                             # only; verified, cached in
                             # ~/.cache/mcrust/assets (outside source);
                             # audit-drift warning expected, see
                             # ASSETS_AND_DATA.md
    PATH=$HOME/jdk/bin:$PATH ./android/build-apk.sh
                             # javac/keytool live in ~/jdk/bin on this
                             # host; rebuilt APK 340,439 bytes (rebuild
                             # hashes differ in zip timestamps, size
                             # identical), apksigner v2+v3 OK, aapt2
                             # dump permissions: none,
                             # lib/arm64-v8a/libmcrust.so 319,384 B

Zero external dependencies still; `--offline` needs no registry.

## B5 verified commands (run 2026-12-30)

    python3 tools/gate.py        # single-command gate: fmt, build,
                                 # test, clippy -D warnings, Android
                                 # check+clippy, verify_audit,
                                 # ledger_check; nonzero on failure
    python3 tools/ledger_check.py
    cargo test --offline         # 65 passed (58 B1-B4 + 7 log unit)
    cargo run --offline          # startup line via log foundation
    PATH=$HOME/jdk/bin:$PATH ./android/build-apk.sh
                                 # lib changed (log module): rebuilt
                                 # APK 369,111 bytes, apksigner v2+v3
                                 # OK, aapt2 dump permissions: none,
                                 # lib/arm64-v8a/libmcrust.so 349,248 B;
                                 # copied to ~/workspace/your_files/

Zero external dependencies still. The APK build is not part of
gate.py; it is run and audited when the shipped lib changes.

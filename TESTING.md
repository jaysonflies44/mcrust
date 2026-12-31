# Testing — McRust

Milestone A verification (real, run 2026-12-30): `tools/verify_audit.py`
reconciles ledger/inventory counts against the JAR
(11,761 classes, 573 packages,
35,199 entries), JSON validity, unique Rust destinations, and
spot-checks parser output against raw constant-pool strings for named
classes. Regenerate everything with `python3 tools/run_audit.py`.

B1 (2026-12-30): `cargo test --offline` — 3 tests in
tests/foundation.rs (named-class destinations + NOT_STARTED labels,
destination uniqueness, version constants vs audit); clippy -D warnings
and fmt --check clean. Structure only, no parity claim.

From B2: unit + integration + differential tests per bounded
task, deterministic seeds/fixtures, edge/boundary/invalid inputs, and the
§9.5 acceptance checklist for FIRST_PLAYABLE_BASE. Record input, seed,
expected vs actual, and tolerance for every differential test.

B2 (2026-12-30): `cargo test --offline` — 33 tests total (7 java_compat
unit, 1 tests/b2_java_compat.rs, 11 tests/b2_mth.rs, 11
tests/b2_random.rs, 3 tests/foundation.rs). Differential vectors come
from `python3 tools/reference_b2.py`, a Python transcription of the
decompiled Java formulas with explicit Java primitive semantics —
**not** a Java oracle (client needs Java 25; host Java 17). Integer RNG
streams (Legacy/SingleThreaded/ThreadSafe/Xoroshiro, fixed seeds,
bounded nextInt incl. power-of-two branch, fork/positional/decoration/
slime derivations) match exactly; gaussian/float values use 1e-12
tolerance (libm). Edge cases: floor/ceil negative + NaN/inf saturation,
sin/cos NaN, wrapDegrees boundaries, bound<=0 panics, ThreadSafe
gaussian-reset omission. `tools/verify_audit.py` now strictly checks
the exact 16-class TESTED_PARTIAL set, full member accounting, and
Phase 2 partial subphases exactly {2.1, 2.2, 2.7}.

B3 (2026-12-30): `cargo test --offline` — 39 tests (previous 33 + 6
`src/android` shell-lifecycle unit tests: created/changed/frames, pause
blocks frames, context recreation resets size + bumps generation,
non-positive size rejected, clear-colour determinism/bounds, touch
counting). APK host audit in BUILDING.md. **No device/emulator test has
run**; on-device surface/lifecycle/GL-string evidence is pending
Jayson's Helio G96 run and must not be claimed before then.

B4 (2026-12-30): `cargo test --offline` — 58 tests (previous 39 + 8
`src/platform` unit + 11 `tests/b4_assets.rs`). SHA-1 pinned to
FIPS 180-1/RFC 3174 vectors (empty, abc, 56-byte, million-'a'
streaming, padding edges); JSON parser valid/invalid/escape/surrogate/
depth/exact-integer cases; metadata+manifest+index fixture parsing
with audited identifiers (example.invalid URLs, known-vector fake
objects — no proprietary content); hash mismatch and truncation
rejected with nothing at the final path and no temp leftovers
(atomicity); corrupt cache quarantined + refetched; verified cache
hit performs zero fetches; retries only transient (attempt counts +
backoff sequence asserted, sleeper injected); missing/unknown logical
path reported; storage quota blocks before fetching; index-id/path
escape rejected. Live evidence (not a unit test):
`tools/fetch_assets.py --version 26.4.1` verified the official
manifest→metadata→asset-index-36 chain and cached the index outside
the source tree; Rust `AssetIndex::parse` checked against that real
index (5,404 objects, unique total 485,408,223) via a temporary test
removed afterwards. Live index hash/totalSize differ from the audit
snapshot — ASSETS_AND_DATA.md. No asset objects downloaded.

B5 (2026-12-30): `cargo test --offline` — 65 tests (previous 58 + 7
`src/platform/log.rs` unit tests, serialized on a test lock because
filter/sink/hook state is process-global: level ordering, filter
gating incl. disabled-macro argument non-evaluation, formatting with/
without monotonic timestamp, MemorySink capture, monotonic clock,
panic-record render + file write to a temp path, and a real
`catch_unwind` panic captured by the installed hook with payload,
location, file and log line asserted). `python3 tools/gate.py` runs
fmt/build/test/clippy/Android check+clippy/verify_audit/ledger_check
as one command; `tools/ledger_check.py` additionally validates
port-ledger counts/vocabulary/destination uniqueness/TESTED_PARTIAL
member accounting, phase-ledger computed parent statuses, and
plan-vs-PORT_STATUS B-state consistency. Android logcat sink is
compile/clippy-checked only — no device logcat evidence yet.

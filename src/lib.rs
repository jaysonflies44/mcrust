//! McRust — Rust port of the Minecraft Java Edition 26.4.1 client.
//!
//! Governed strictly by `MASTER_PROMPT.md`; see `PORT_STATUS.md` for the
//! honest state. B1 foundation + B2 Java-compat primitives (Mth +
//! RandomSource family, TESTED_PARTIAL): the module tree mirrors the
//! original JAR package hierarchy for the 120 FIRST_PLAYABLE_BASE named
//! classes, most still port-pending (implementation NOT_STARTED).
//! Nothing here is playable yet. B4 adds the official asset pipeline
//! skeleton (`platform/` module: manifest/metadata/index resolution,
//! verified content-addressed cache; host fetcher in
//! `tools/fetch_assets.py`, no on-device download yet).
//! B5 adds diagnostics/logging + panic hook (`platform::log`) and the
//! gate/ledger workflow (`tools/gate.py`, `tools/ledger_check.py`).
//! B3 adds the Android platform shell
//! (`android/` module + `android/` packaging): a real Activity/
//! GLSurfaceView/JNI/GLES 3.0 clear-colour proof, no game rules.
//!
//! Layout rule (master prompt §3/§8): `net/` and `com/` mirror the JAR
//! packages one file per class; cross-cutting infrastructure lives
//! outside the mirror and is added only when a bounded task needs it.

// The JAR has classes whose snake_case name equals their package
// (e.g. `world/level/block/Block` -> `block::block`), so mirroring the
// package tree (master prompt §3) necessarily creates same-name nested
// modules. That is the documented deviation; behaviour is unaffected.
#![allow(clippy::module_inception)]

pub mod android;
pub mod com;
pub mod java_compat;
pub mod net;
pub mod platform;
pub mod version;

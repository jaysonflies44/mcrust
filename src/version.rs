//! Target-version constants, traced to evidence — not game rules.
//!
//! Every value below comes from `version.json` inside the supplied
//! 26.4.1 client JAR, as recorded in AUDIT_REPORT.md §0.1 and
//! port-ledger.json (`artifact.version`). This module exists so the B1
//! harness can prove it runs against the audited target; the real
//! version classes (`net/minecraft/SharedConstants`,
//! `net/minecraft/DetectedVersion`) are still NOT_STARTED in the ledger
//! and will supersede these constants when ported.

/// version.json `id` / `name`.
pub const TARGET_VERSION_ID: &str = "26.4.1";
/// version.json `world_version`.
pub const WORLD_VERSION: u32 = 5141;
/// version.json `protocol_version`.
pub const PROTOCOL_VERSION: u32 = 779;
/// version.json `pack_version.resource_major` / `resource_minor`.
pub const RESOURCE_PACK_VERSION: (u32, u32) = (104, 0);
/// version.json `pack_version.data_major` / `data_minor`.
pub const DATA_PACK_VERSION: (u32, u32) = (129, 0);
/// version.json `java_version` (the original client's requirement).
pub const JAVA_VERSION: u32 = 25;
/// version.json `series_id`.
pub const SERIES_ID: &str = "main";
/// version.json `stable`.
pub const STABLE: bool = true;

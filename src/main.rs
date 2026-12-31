//! B1-B5 harness entry point. Proves the foundation builds and runs; it is
//! NOT the game. The real entry class
//! (`net/minecraft/client/main/Main`) is still NOT_STARTED — see
//! port-ledger.json. No game rules live here.

fn main() {
    // B5 diagnostics: panic hook (record path from MCRUST_PANIC_LOG when
    // set) + startup line through the log foundation (stderr on host).
    let panic_path = std::env::var_os("MCRUST_PANIC_LOG").map(std::path::PathBuf::from);
    mcrust::platform::log::install_panic_hook(panic_path);
    mcrust::log_info!(
        "harness",
        "McRust foundation (B1-B5) — target Minecraft Java {} \
         (world {}, protocol {}). Nothing playable yet; see PORT_STATUS.md.",
        mcrust::version::TARGET_VERSION_ID,
        mcrust::version::WORLD_VERSION,
        mcrust::version::PROTOCOL_VERSION,
    );
}

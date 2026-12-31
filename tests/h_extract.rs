//! 0.16.1 regression: H registered GUI textures
//! (slot_highlight_back/front, title minecraft/edition,
//! unknown_server) in gui_assets.rs but not in the JAR
//! extraction whitelist, so device GUI load failed with
//! "gui texture assets/m..." after extraction. Audit:
//! every asset path registered in gui_assets.rs must be
//! wanted by extraction; a stale (previous-version)
//! extracted cache must not count as extracted, and
//! re-extraction must produce the missing textures.

use std::path::PathBuf;

use mcrust::platform::assets::{AUDITED_CLIENT_SHA1, AUDITED_CLIENT_SIZE};
use mcrust::platform::client_data::{
    extract_client_data, is_extracted, is_wanted_entry, marker_path, EXTRACT_VERSION,
};
use mcrust::platform::download::{wrap_line, LineKind, ProgressLog, WRAP_CHARS};

const H_GUI_TEXTURES: [&str; 5] = [
    "assets/minecraft/textures/gui/sprites/container/slot_highlight_back.png",
    "assets/minecraft/textures/gui/sprites/container/slot_highlight_front.png",
    "assets/minecraft/textures/gui/title/minecraft.png",
    "assets/minecraft/textures/gui/title/edition.png",
    "assets/minecraft/textures/misc/unknown_server.png",
];

#[test]
fn every_registered_gui_asset_is_extracted() {
    let src = std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/platform/gui_assets.rs"),
    )
    .unwrap();
    let mut checked = 0;
    for token in src.split('"') {
        if token.starts_with("assets/") && (token.ends_with(".png") || token.ends_with(".json")) {
            checked += 1;
            assert!(
                is_wanted_entry(token),
                "gui_assets registers {token} but extraction whitelist misses it"
            );
        }
    }
    assert!(checked > 100, "only {checked} gui asset paths found");
    for path in H_GUI_TEXTURES {
        assert!(is_wanted_entry(path), "{path} not whitelisted");
    }
}

#[test]
fn stale_cache_reextracts_and_produces_h_gui_textures() {
    let jar = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("research/original/client.jar");
    if !jar.exists() {
        eprintln!("skipping: research client.jar absent");
        return;
    }
    let dest = std::env::temp_dir().join(format!("mcrust-h-extract-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dest);
    std::fs::create_dir_all(&dest).unwrap();
    // Simulate a pre-fix install: old marker version and
    // the H GUI textures absent from the extracted tree.
    std::fs::write(
        marker_path(&dest),
        format!("v{}:{}", EXTRACT_VERSION - 1, AUDITED_CLIENT_SHA1),
    )
    .unwrap();
    assert!(
        !is_extracted(&dest, AUDITED_CLIENT_SHA1),
        "stale extracted cache must trigger re-extraction"
    );
    let jar_bytes = std::fs::read(&jar).unwrap();
    extract_client_data(&jar_bytes, AUDITED_CLIENT_SHA1, AUDITED_CLIENT_SIZE, &dest).unwrap();
    assert!(is_extracted(&dest, AUDITED_CLIENT_SHA1));
    for path in H_GUI_TEXTURES {
        assert!(dest.join(path).exists(), "re-extraction missing {path}");
    }
    let _ = std::fs::remove_dir_all(&dest);
}

#[test]
fn long_error_line_wraps_full_path_visible() {
    let msg = "ERROR: IllegalStateException: ERROR: gui texture \
               assets/minecraft/textures/gui/title/minecraft.png: No such file";
    let wrapped = wrap_line(msg, WRAP_CHARS);
    assert!(wrapped.len() > 1);
    for line in &wrapped {
        assert!(line.chars().count() <= WRAP_CHARS, "{line}");
    }
    let joined: String = wrapped.join("").replace("  ", "");
    assert!(
        joined.contains("assets/minecraft/textures/gui/title/minecraft.png"),
        "full path hidden: {wrapped:?}"
    );
    let mut log = ProgressLog::new("Downloading game data");
    log.log(0, LineKind::Error, msg);
    assert_eq!(log.lines.len(), wrapped.len());
}

//! Fix batch I stream 4 regression tests: chunk-loading
//! performance queue/stream order + select/create world
//! background OG values. Background expectations traced
//! from OG 26.4.1 Screen / SelectWorldScreen /
//! CreateWorldScreen / AbstractSelectionList / MenuTabBar /
//! HeaderAndFooterLayout / Options decompiled 2026-12-31:
//! level == null -> panorama (+overlay) + blurred
//! background (menuBackgroundBlurriness default 5, range
//! 0..=10) + menu_background tile 32; in-world ->
//! inworld_menu_background; select header 8+9+8+20+4=49,
//! footer 60, list menu_list_background tile 32 with
//! separators 2px at header-2 / footer top; create
//! tab_header_background tile 16 over MenuTabBar height
//! 24, menu_background below, footer separator at
//! height-33-2. Blur and the dirt fallback (only when
//! panorama faces are undownloaded) are stated deviations
//! in KNOWN_DIFFERENCES.md, not asserted here.

use mcrust::net::minecraft::client::gui::components::tabs::menu_tab_bar;
use mcrust::net::minecraft::client::gui::screens::screen::{
    Screen, INWORLD_MENU_BACKGROUND, MENU_BACKGROUND, MENU_BACKGROUND_TILE,
};
use mcrust::net::minecraft::client::gui::screens::worldselection::{
    select_world_screen, world_selection_list,
};
use mcrust::net::minecraft::world::level::chunk_pos::ChunkPos;
use mcrust::platform::assets::{AUDITED_CLIENT_SHA1, AUDITED_CLIENT_SIZE};
use mcrust::platform::client_data::extract_client_data;
use mcrust::platform::world::PlayableWorld;
use std::path::PathBuf;

#[test]
fn select_create_background_og_values() {
    // Screen.extractMenuBackground: level == null picks
    // MENU_BACKGROUND, in-world picks the inworld variant;
    // extractMenuBackgroundTexture tiles every 32.
    assert_eq!(MENU_BACKGROUND, "textures/gui/menu_background.png");
    assert_eq!(
        INWORLD_MENU_BACKGROUND,
        "textures/gui/inworld_menu_background.png"
    );
    assert_eq!(MENU_BACKGROUND_TILE, 32);
    assert_eq!(Screen::menu_background(false), MENU_BACKGROUND);
    assert_eq!(Screen::menu_background(true), INWORLD_MENU_BACKGROUND);
    // SelectWorldScreen HeaderAndFooterLayout(this, 49, 60).
    assert_eq!(select_world_screen::HEADER_HEIGHT, 8 + 9 + 8 + 20 + 4);
    assert_eq!(select_world_screen::FOOTER_HEIGHT, 60);
    assert_eq!(
        world_selection_list::list_rect(854, 480),
        (0, 49, 854, 480 - 49 - 60)
    );
    // CreateWorldScreen header height is set to the
    // MenuTabBar bottom; MenuTabBar.HEIGHT = 24. Footer
    // height defaults to 33 (separator at height-33-2).
    assert_eq!(menu_tab_bar::HEIGHT, 24);
}

fn extracted_data() -> PathBuf {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let jar = root.join("research/original/client.jar");
    // Unique dest per call: the three world tests run in
    // parallel and extraction renames a temp tree into place,
    // so a shared dest races (File exists / missing files).
    static COUNTER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dest = std::env::temp_dir().join(format!("mcrust-i4-test-data-{}-{n}", std::process::id()));
    let bytes = std::fs::read(&jar).expect("research JAR present");
    extract_client_data(&bytes, AUDITED_CLIENT_SHA1, AUDITED_CLIENT_SIZE, &dest).unwrap();
    dest
}

#[test]
fn dirty_queue_dedup_and_repair_after_external_clear() {
    let data = extracted_data();
    let mut world = PlayableWorld::build(&data, 42, 1).unwrap();
    let center = world.center_chunk;
    world.clear_dirty_sections();
    let key = (center.x(), 4, center.z());
    for _ in 0..100 {
        world.queue_dirty_section(key);
    }
    assert_eq!(world.dirty_sections, vec![key]);
    // Host code clearing the pub queue directly must not
    // wedge the dedup mirror: the same key queues again.
    world.dirty_sections.clear();
    world.queue_dirty_section(key);
    assert_eq!(world.dirty_sections, vec![key]);
    // mem::take likewise.
    let taken = std::mem::take(&mut world.dirty_sections);
    assert_eq!(taken, vec![key]);
    world.queue_dirty_section(key);
    assert_eq!(world.dirty_sections, vec![key]);
}

#[test]
fn prioritize_dirty_sections_prefix_is_nearest_first() {
    let data = extracted_data();
    let mut world = PlayableWorld::build(&data, 42, 2).unwrap();
    let center = world.center_chunk;
    world.clear_dirty_sections();
    // Queue far-to-near, underground before surface.
    let mut queued = Vec::new();
    for dz in (-2..=2).rev() {
        for dx in (-2..=2).rev() {
            for section_y in [-4, 0, 4, 8] {
                let key = (center.x() + dx, section_y, center.z() + dz);
                world.queue_dirty_section(key);
                queued.push(key);
            }
        }
    }
    assert_eq!(world.dirty_sections.len(), queued.len());
    world.prioritize_dirty_sections(center, 4, 16);
    let prefix = &world.dirty_sections[..16];
    // Nearest chunk's surface-height section first, and the
    // whole prefix is in nondecreasing priority order.
    assert_eq!(prefix[0], (center.x(), 4, center.z()));
    let key_of = |key: &(i32, i32, i32)| {
        let dx = key.0 - center.x();
        let dz = key.2 - center.z();
        (dx * dx + dz * dz, (key.1 - 4).abs(), key.1, key.0, key.2)
    };
    assert!(prefix
        .windows(2)
        .all(|pair| key_of(&pair[0]) <= key_of(&pair[1])));
    // No section lost or duplicated by partial selection.
    let mut all = world.dirty_sections.clone();
    all.sort();
    queued.sort();
    assert_eq!(all, queued);
}

#[test]
fn stream_fill_is_near_to_far_ring_order() {
    let data = extracted_data();
    let mut world = PlayableWorld::build(&data, 42, 1).unwrap();
    let center = world.center_chunk;
    world.set_stream_radius(3);
    let mut loaded: Vec<ChunkPos> = Vec::new();
    for _ in 0..64 {
        let report = world.stream_tick(center, 1, 4).unwrap();
        loaded.extend(report.loaded);
        if world.loaded_chunk_count() == 49 {
            break;
        }
    }
    assert_eq!(world.loaded_chunk_count(), 49);
    assert_eq!(loaded.len(), 40);
    // Chebyshev ring never decreases: radius 2 fills fully
    // before radius 3 starts (near->far, no starvation of
    // the ring the player can already see).
    let rings: Vec<i32> = loaded
        .iter()
        .map(|pos| {
            (pos.x() - center.x())
                .abs()
                .max((pos.z() - center.z()).abs())
        })
        .collect();
    assert!(rings.windows(2).all(|pair| pair[0] <= pair[1]), "{rings:?}");
    assert_eq!(rings.iter().filter(|ring| **ring == 2).count(), 16);
    assert_eq!(rings.iter().filter(|ring| **ring == 3).count(), 24);
}

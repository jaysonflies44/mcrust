//! G1 exact-OG GUI tests: title/select/create/edit/confirm
//! layout, disabled states, search/scroll/selection,
//! delete-confirm flow, rename, create tabs/fields and
//! settings persistence round-trip. Transcription-derived
//! from individually decompiled OG classes + JAR data
//! (tools/evidence_g1.py); not a Java oracle, device
//! unverified.

use std::path::PathBuf;

use mcrust::net::minecraft::client::gui::components::button::ButtonKind;
use mcrust::net::minecraft::client::gui::screens::worldselection::create_world_screen::CreateTab;
use mcrust::net::minecraft::client::gui::screens::worldselection::world_creation_ui_state::SelectedGameMode;
use mcrust::net::minecraft::core::block_pos::BlockPos;
use mcrust::net::minecraft::world::difficulty::Difficulty;
use mcrust::net::minecraft::world::level::storage::level_storage_source::LevelStorageSource;
use mcrust::net::minecraft::world::level::storage::level_summary::LevelSummary;
use mcrust::net::minecraft::world::level::storage::primary_level_data::PrimaryLevelData;
use mcrust::platform::menu::{AppScreen, MenuState, PendingAction};
use mcrust::platform::save;

fn title_menu() -> MenuState {
    let mut m = MenuState::new();
    m.on_data_ready(10);
    m
}

fn summary(id: &str, name: &str, corrupted: bool) -> LevelSummary {
    LevelSummary {
        level_id: id.into(),
        level_name: name.into(),
        last_played: 1_700_000_000_000,
        game_type: 0,
        hardcore: false,
        corrupted,
        allow_commands: false,
        version_name: "26.4.1".into(),
        has_icon: false,
        path: PathBuf::from(id),
    }
}

fn select_menu(worlds: Vec<LevelSummary>) -> MenuState {
    let mut m = title_menu();
    m.set_saved_worlds(worlds);
    m.on_button("singleplayer", 0);
    assert_eq!(m.screen, AppScreen::SelectWorld);
    m
}

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("mcrust-g1-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn title_full_og_button_set_order_layout_disabled() {
    let m = title_menu();
    // 854x480 gui space: topPos = 480/4+48 = 168.
    let buttons = m.buttons(854, 480);
    let ids: Vec<&str> = buttons.iter().map(|b| b.id).collect();
    assert_eq!(
        ids,
        [
            "singleplayer",
            "multiplayer",
            "realms",
            "friends",
            "language",
            "accessibility",
            "options",
            "quit"
        ]
    );
    let rect = |id: &str| {
        let b = buttons.iter().find(|b| b.id == id).unwrap();
        (b.widget.x, b.widget.y, b.widget.width, b.widget.height)
    };
    assert_eq!(rect("singleplayer"), (327, 168, 200, 20));
    assert_eq!(rect("multiplayer"), (327, 192, 200, 20));
    assert_eq!(rect("realms"), (327, 216, 200, 20));
    // Icon row y = 168+72 = 240, total 68 centred: x 393/417/441.
    assert_eq!(rect("friends"), (393, 240, 20, 20));
    assert_eq!(rect("language"), (417, 240, 20, 20));
    assert_eq!(rect("accessibility"), (441, 240, 20, 20));
    assert_eq!(rect("options"), (327, 264, 98, 20));
    assert_eq!(rect("quit"), (429, 264, 98, 20));
    // Labels are OG lang keys.
    let label = |id: &str| buttons.iter().find(|b| b.id == id).unwrap().label.clone();
    assert_eq!(label("multiplayer"), "menu.multiplayer");
    assert_eq!(label("realms"), "menu.online");
    assert_eq!(label("friends"), "gui.friends.open");
    assert_eq!(label("language"), "options.language");
    assert_eq!(label("accessibility"), "options.accessibility");
    // Present-but-disabled: greyed sprite, not hit-testable,
    // and direct activation does nothing. (G2 enabled the
    // language/accessibility icons; see g2_options.rs.)
    for id in ["multiplayer", "realms", "friends"] {
        let b = buttons.iter().find(|b| b.id == id).unwrap();
        assert!(!b.widget.active, "{id} disabled");
        assert_eq!(b.sprite(), "widget/button_disabled");
        assert!(!b.contains((b.widget.x + 5) as f64, (b.widget.y + 5) as f64));
        let mut m2 = title_menu();
        m2.on_button(id, 0);
        assert_eq!(m2.screen, AppScreen::Title, "{id} must not activate");
        assert_eq!(m2.take_pending(), None);
    }
    for id in [
        "singleplayer",
        "options",
        "quit",
        "language",
        "accessibility",
    ] {
        assert!(buttons.iter().find(|b| b.id == id).unwrap().widget.active);
    }
    // Icon kinds/sprites/sizes.
    let friends = buttons.iter().find(|b| b.id == "friends").unwrap();
    assert_eq!(friends.kind, ButtonKind::IconOnly);
    assert_eq!(friends.icon, Some("friends/friends"));
    assert_eq!(friends.icon_size, 16);
    let language = buttons.iter().find(|b| b.id == "language").unwrap();
    assert_eq!(language.icon, Some("icon/language"));
    assert_eq!(language.icon_size, 15);
}

#[test]
fn select_layout_enablement_and_empty_auto_create() {
    // OG empty list: Singleplayer opens CreateWorld fresh;
    // cancel returns to title.
    let mut m = title_menu();
    m.set_saved_worlds(Vec::new());
    m.on_button("singleplayer", 0);
    assert_eq!(m.screen, AppScreen::CreateWorld);
    assert_eq!(m.create_tab, CreateTab::Game);
    m.on_button("back", 0);
    assert_eq!(m.screen, AppScreen::Title);

    let mut m = select_menu(vec![
        summary("a", "Alpha", false),
        summary("b", "Beta", true),
    ]);
    let buttons = m.buttons(854, 480);
    let rect = |id: &str| {
        let b = buttons.iter().find(|b| b.id == id).unwrap();
        (
            b.widget.x,
            b.widget.y,
            b.widget.width,
            b.widget.height,
            b.widget.active,
        )
    };
    // Search 200x20 centred, header 49: y = 8+9+4 = 21.
    assert_eq!(rect("search"), (327, 21, 200, 20, true));
    // Footer width 308 at x 273, top = 480-60+8 = 428.
    assert_eq!(rect("play_world"), (273, 428, 150, 20, false));
    assert_eq!(rect("create_world"), (431, 428, 150, 20, true));
    assert_eq!(rect("edit_world"), (273, 452, 71, 20, false));
    assert_eq!(rect("delete_world"), (352, 452, 71, 20, false));
    assert_eq!(rect("recreate_world"), (431, 452, 71, 20, false));
    assert_eq!(rect("back"), (510, 452, 71, 20, true));

    // Select Alpha: play/edit/delete enable, recreate stays
    // present-but-disabled (G1).
    m.selected_world_id = Some("a".into());
    let buttons = m.buttons(854, 480);
    let active = |id: &str| buttons.iter().find(|b| b.id == id).unwrap().widget.active;
    assert!(active("play_world") && active("edit_world") && active("delete_world"));
    assert!(!active("recreate_world"));
    m.on_button("recreate_world", 0);
    assert_eq!(m.screen, AppScreen::SelectWorld);
    assert_eq!(m.take_pending(), None);

    // Corrupted Beta: play/edit disabled, delete enabled.
    m.selected_world_id = Some("b".into());
    let buttons = m.buttons(854, 480);
    let active = |id: &str| buttons.iter().find(|b| b.id == id).unwrap().widget.active;
    assert!(!active("play_world") && !active("edit_world") && active("delete_world"));
    m.on_button("play_world", 0);
    assert_eq!(m.screen, AppScreen::SelectWorld);
    assert!(m.status.contains("corrupted"));
}

#[test]
fn select_search_filter_and_selection_preservation() {
    let mut m = select_menu(vec![
        summary("alpha_folder", "Alpha Base", false),
        summary("beta", "Beta", false),
        summary("gamma", "alpha cave", false),
    ]);
    m.selected_world_id = Some("gamma".into());
    // Case-insensitive name-or-id contains (OG filterAccepts).
    m.on_text_input("search", "ALPHA".into());
    assert_eq!(m.filtered_world_indices(), vec![0, 2]);
    assert_eq!(m.selected_world_id.as_deref(), Some("gamma"));
    m.on_text_input("search", "beta".into());
    assert_eq!(m.filtered_world_indices(), vec![1]);
    assert_eq!(m.selected_world_id, None, "hidden selection clears");
    m.on_text_input("search", "zzz".into());
    assert!(m.filtered_world_indices().is_empty());
    // Filter-empty is not list-empty: no auto-create jump.
    assert_eq!(m.screen, AppScreen::SelectWorld);
    m.on_text_input("search", "".into());
    assert_eq!(m.filtered_world_indices(), vec![0, 1, 2]);
    // Search field opens the keyboard dialog.
    m.on_button("search", 0);
    assert_eq!(m.take_pending(), Some(PendingAction::TextInput("search")));
}

#[test]
fn select_scroll_drag_tap_double_tap_and_icon_join() {
    let worlds: Vec<LevelSummary> = (0..20)
        .map(|i| summary(&format!("w{i}"), &format!("World {i}"), false))
        .collect();
    let mut m = select_menu(worlds);
    // 480 high: list height 480-49-60=371, content 20*36+4,
    // max scroll 724-371=353.
    m.scroll_world_list(10_000.0, 480);
    assert_eq!(m.list_scroll, 353.0);
    m.scroll_world_list(-10_000.0, 480);
    assert_eq!(m.list_scroll, 0.0);

    // Drag in the list scrolls and does not select/play.
    // Row area x centre 427, list y 49..420.
    m.on_menu_touch(0, 854, 480, 427.0, 200.0, 0, 0);
    m.on_menu_touch(2, 854, 480, 427.0, 140.0, 16, 0);
    m.on_menu_touch(1, 854, 480, 427.0, 140.0, 32, 0);
    assert!(m.list_scroll > 50.0, "drag scrolled: {}", m.list_scroll);
    assert_eq!(m.selected_world_id, None);
    assert_eq!(m.screen, AppScreen::SelectWorld);
    m.list_scroll = 0.0;

    // Single tap on row 0 text selects only.
    // Entry 0: y 51..87, content x 294 (rowLeft 292 + 2),
    // text x 329.
    m.on_menu_touch(0, 854, 480, 400.0, 60.0, 1000, 0);
    m.on_menu_touch(1, 854, 480, 400.0, 60.0, 1010, 0);
    assert_eq!(m.selected_world_id.as_deref(), Some("w0"));
    assert_eq!(m.screen, AppScreen::SelectWorld);
    // Second tap within the double-tap window joins.
    m.on_menu_touch(0, 854, 480, 400.0, 60.0, 1200, 0);
    m.on_menu_touch(1, 854, 480, 400.0, 60.0, 1210, 0);
    assert_eq!(m.screen, AppScreen::Generating);
    assert_eq!(
        m.take_pending(),
        Some(PendingAction::LoadWorld { id: "w0".into() })
    );

    // Icon tap joins immediately (OG mouseOverIcon).
    let mut m = select_menu(vec![summary("a", "Alpha", false)]);
    m.on_menu_touch(0, 854, 480, 300.0, 60.0, 0, 0);
    m.on_menu_touch(1, 854, 480, 300.0, 60.0, 10, 0);
    assert_eq!(m.screen, AppScreen::Generating);
    assert_eq!(
        m.take_pending(),
        Some(PendingAction::LoadWorld { id: "a".into() })
    );
}

#[test]
fn delete_confirm_flow_and_real_deletion() {
    let base = temp_dir("delete");
    let saves = base.join("saves");
    let source = LevelStorageSource::create_default(saves.clone());
    for id in ["keep", "gone"] {
        let dir = saves.join(id);
        std::fs::create_dir_all(&dir).unwrap();
        let level = PrimaryLevelData::new(id.into(), BlockPos::new(0, 64, 0), 5);
        mcrust::net::minecraft::world::level::storage::level_storage_source::save_level_data(
            &dir, &level,
        )
        .unwrap();
    }
    let mut m = select_menu(source.load_level_summaries().unwrap());
    m.selected_world_id = Some("gone".into());
    m.on_button("delete_world", 0);
    assert_eq!(m.screen, AppScreen::ConfirmDelete);
    // Cancel returns without deleting.
    m.on_button("confirm_no", 0);
    assert_eq!(m.screen, AppScreen::SelectWorld);
    assert!(saves.join("gone").is_dir());
    // Back/Escape also cancels (ConfirmScreen callback false).
    m.on_button("delete_world", 0);
    assert!(m.on_back());
    assert_eq!(m.screen, AppScreen::SelectWorld);
    // Confirm queues deletion; platform executes it for real.
    m.on_button("delete_world", 0);
    m.on_button("confirm_yes", 0);
    assert_eq!(
        m.take_pending(),
        Some(PendingAction::DeleteWorld { id: "gone".into() })
    );
    source.delete_level("gone").unwrap();
    assert!(!saves.join("gone").exists());
    assert!(saves.join("keep").is_dir());
    m.set_saved_worlds(source.load_level_summaries().unwrap());
    m.on_world_deleted();
    assert_eq!(m.screen, AppScreen::SelectWorld);
    assert_eq!(m.saved_worlds.len(), 1);
    // Crafted ids cannot escape the saves dir.
    assert!(source.delete_level("../keep").is_err());
    assert!(source.delete_level("").is_err());
    assert!(saves.join("keep").is_dir());
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn edit_world_rename_persists_and_disabled_buttons() {
    let base = temp_dir("rename");
    let saves = base.join("saves");
    let source = LevelStorageSource::create_default(saves.clone());
    let dir = saves.join("old_folder");
    std::fs::create_dir_all(&dir).unwrap();
    let level = PrimaryLevelData::new("Old Name".into(), BlockPos::new(0, 64, 0), 5);
    mcrust::net::minecraft::world::level::storage::level_storage_source::save_level_data(
        &dir, &level,
    )
    .unwrap();

    let mut m = select_menu(source.load_level_summaries().unwrap());
    m.selected_world_id = Some("old_folder".into());
    m.on_button("edit_world", 0);
    assert_eq!(m.screen, AppScreen::EditWorld);
    assert_eq!(m.edit_world_name, "Old Name");
    let buttons = m.buttons(854, 480);
    let ids: Vec<&str> = buttons.iter().map(|b| b.id).collect();
    assert_eq!(
        ids,
        [
            "edit_world_name",
            "reset_icon",
            "open_folder",
            "make_backup",
            "open_backups_folder",
            "optimize_world",
            "save_world_name",
            "back"
        ]
    );
    for id in [
        "reset_icon",
        "open_folder",
        "make_backup",
        "open_backups_folder",
        "optimize_world",
    ] {
        assert!(
            !buttons.iter().find(|b| b.id == id).unwrap().widget.active,
            "{id}"
        );
        m.on_button(id, 0);
        assert_eq!(m.screen, AppScreen::EditWorld);
    }
    // Blank name disables Save (OG responder).
    m.on_text_input("edit_name", "   ".into());
    let buttons = m.buttons(854, 480);
    assert!(
        !buttons
            .iter()
            .find(|b| b.id == "save_world_name")
            .unwrap()
            .widget
            .active
    );
    m.on_button("save_world_name", 0);
    assert_eq!(m.take_pending(), None);
    // Real rename: folder id unchanged, LevelName rewritten.
    m.on_text_input("edit_name", "New Name".into());
    m.on_button("save_world_name", 0);
    assert_eq!(
        m.take_pending(),
        Some(PendingAction::RenameWorld {
            id: "old_folder".into(),
            name: "New Name".into()
        })
    );
    source.rename_level("old_folder", "New Name").unwrap();
    let summaries = source.load_level_summaries().unwrap();
    assert_eq!(summaries[0].level_id, "old_folder");
    assert_eq!(summaries[0].level_name, "New Name");
    m.set_saved_worlds(summaries);
    m.on_world_renamed();
    assert_eq!(m.screen, AppScreen::SelectWorld);
    assert!(source.rename_level("old_folder", " ").is_err());
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn create_tabs_fields_disabled_and_cycles() {
    let mut m = select_menu(vec![summary("a", "Alpha", false)]);
    m.on_button("create_world", 0);
    assert_eq!(m.screen, AppScreen::CreateWorld);
    // Game tab default: tabs + name/gamemode/difficulty/
    // cheats + footer.
    let buttons = m.buttons(854, 480);
    let ids: Vec<&str> = buttons.iter().map(|b| b.id).collect();
    assert_eq!(
        ids,
        [
            "tab_game",
            "tab_world",
            "tab_more",
            "edit_name",
            "game_mode",
            "difficulty",
            "allow_commands",
            "create",
            "back"
        ]
    );
    // Tab bar: tabsWidth min(400,854)-28=372, tabWidth 124,
    // x roundToward((854-372)/2,2)=240, height 24.
    let tab = buttons.iter().find(|b| b.id == "tab_game").unwrap();
    assert_eq!(
        (
            tab.widget.x,
            tab.widget.y,
            tab.widget.width,
            tab.widget.height
        ),
        (240, 0, 124, 24)
    );
    assert_eq!(tab.kind, ButtonKind::Tab { selected: true });
    assert_eq!(tab.label, "createWorld.tab.game.title");
    // Footer: 150+8+150 centred, y 480-33+6=453.
    let create = buttons.iter().find(|b| b.id == "create").unwrap();
    assert_eq!(
        (create.widget.x, create.widget.y, create.widget.width),
        (273, 453, 150)
    );
    let back = buttons.iter().find(|b| b.id == "back").unwrap();
    assert_eq!((back.widget.x, back.widget.width), (431, 150));
    // Defaults: Survival / Normal / cheats OFF.
    let value = |buttons: &[mcrust::net::minecraft::client::gui::components::button::Button],
                 id: &str| {
        buttons.iter().find(|b| b.id == id).unwrap().value_key
    };
    assert_eq!(
        value(&buttons, "game_mode"),
        Some("selectWorld.gameMode.survival")
    );
    assert_eq!(
        value(&buttons, "difficulty"),
        Some("options.difficulty.normal")
    );
    assert_eq!(value(&buttons, "allow_commands"), Some("options.off"));

    // Gamemode cycle: Survival -> Creative (Hardcore in OG
    // order but present-but-disabled, skipped) -> Survival.
    m.on_button("game_mode", 0);
    assert_eq!(m.create_state.game_mode, SelectedGameMode::Creative);
    let buttons = m.buttons(854, 480);
    assert_eq!(
        value(&buttons, "game_mode"),
        Some("selectWorld.gameMode.creative")
    );
    // Allow-cheats default flips ON for creative (OG null
    // default), explicit toggle overrides.
    assert_eq!(value(&buttons, "allow_commands"), Some("options.on"));
    m.on_button("allow_commands", 0);
    assert!(!m.effective_create_state().effective_allow_commands());
    m.on_button("game_mode", 0);
    assert_eq!(m.create_state.game_mode, SelectedGameMode::Survival);

    // Difficulty cycles Peaceful->Easy->Normal->Hard order.
    let mut seen = Vec::new();
    for _ in 0..4 {
        m.on_button("difficulty", 0);
        seen.push(m.create_state.difficulty);
    }
    assert_eq!(
        seen,
        [
            Difficulty::Hard,
            Difficulty::Peaceful,
            Difficulty::Easy,
            Difficulty::Normal
        ]
    );

    // World tab: type/customize/switches present-but-disabled.
    m.on_button("tab_world", 0);
    let buttons = m.buttons(854, 480);
    let ids: Vec<&str> = buttons.iter().map(|b| b.id).collect();
    assert_eq!(
        ids,
        [
            "tab_game",
            "tab_world",
            "tab_more",
            "world_type",
            "customize_type",
            "edit_seed",
            "generate_structures",
            "bonus_chest",
            "create",
            "back"
        ]
    );
    for id in [
        "world_type",
        "customize_type",
        "generate_structures",
        "bonus_chest",
    ] {
        let b = buttons.iter().find(|b| b.id == id).unwrap();
        assert!(!b.widget.active, "{id} disabled");
        m.on_button(id, 0);
        assert_eq!(m.screen, AppScreen::CreateWorld);
    }
    let world_type = buttons.iter().find(|b| b.id == "world_type").unwrap();
    assert_eq!(world_type.value_key, Some("generator.minecraft.normal"));
    assert_eq!(world_type.widget.width, 150);
    let seed = buttons.iter().find(|b| b.id == "edit_seed").unwrap();
    assert_eq!(seed.widget.width, 308);
    assert_eq!(seed.hint_key, Some("selectWorld.seedInfo"));
    let structures = buttons
        .iter()
        .find(|b| b.id == "generate_structures")
        .unwrap();
    assert_eq!(structures.label, "options.on");
    assert_eq!(structures.widget.width, 44);
    let bonus = buttons.iter().find(|b| b.id == "bonus_chest").unwrap();
    assert_eq!(bonus.label, "options.off");

    // More tab: all three present-but-disabled.
    m.on_button("tab_more", 0);
    let buttons = m.buttons(854, 480);
    for id in ["game_rules", "experiments", "data_packs"] {
        let b = buttons.iter().find(|b| b.id == id).unwrap();
        assert!(!b.widget.active, "{id} disabled");
        assert_eq!(b.widget.width, 210);
    }
    // Cancel returns to select (opened from select).
    m.on_button("back", 0);
    assert_eq!(m.screen, AppScreen::SelectWorld);
}

#[test]
fn create_settings_persist_round_trip_including_creative() {
    // Menu -> pending action carries every setting.
    let mut m = select_menu(vec![summary("a", "Alpha", false)]);
    m.on_button("create_world", 0);
    m.on_text_input("name", "  Creative Base  ".into());
    m.on_text_input("seed", "42".into());
    m.on_button("game_mode", 0); // Creative
    m.on_button("difficulty", 0); // Hard
    m.on_button("create", 999);
    assert_eq!(
        m.take_pending(),
        Some(PendingAction::CreateWorld {
            name: "Creative Base".into(),
            seed: 42,
            game_type: 1,
            difficulty: "hard".into(),
            allow_commands: true,
            generate_structures: true,
            bonus_chest: false,
        })
    );

    // Persist exactly as the Android create path does:
    // level.dat GameType/difficulty/allowCommands +
    // world_gen_settings seed/structures/bonus.
    let base = temp_dir("settings");
    let world_dir = base.join("Creative Base");
    std::fs::create_dir_all(&world_dir).unwrap();
    let mut level = PrimaryLevelData::new("Creative Base".into(), BlockPos::new(0, 64, 0), 123);
    level.game_type = 1;
    level.difficulty = "hard".into();
    level.allow_commands = true;
    mcrust::net::minecraft::world::level::storage::level_storage_source::save_level_data(
        &world_dir, &level,
    )
    .unwrap();
    save::write_world_gen_settings(
        &world_dir,
        save::WorldGenSettings {
            seed: 42,
            generate_structures: true,
            bonus_chest: false,
        },
    )
    .unwrap();
    let meta = save::read_world_meta(&world_dir).unwrap();
    assert_eq!(meta.level.game_type, 1, "creative stored");
    assert_eq!(meta.level.difficulty, "hard");
    assert!(meta.level.allow_commands);
    assert!(!meta.level.hardcore);
    assert_eq!(meta.seed, 42);
    assert!(meta.gen.generate_structures);
    assert!(!meta.gen.bonus_chest);
    // Summary info line: Creative Mode, Commands, Version.
    let source = LevelStorageSource::create_default(base.clone());
    let summaries = source.load_level_summaries().unwrap();
    assert_eq!(summaries.len(), 1);
    assert_eq!(summaries[0].game_type, 1);
    assert!(summaries[0].allow_commands);
    assert_eq!(summaries[0].version_name, "26.4.1");
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn difficulty_and_gamemode_value_orders() {
    assert_eq!(Difficulty::VALUES.map(|d| d.get_id()), [0, 1, 2, 3]);
    assert_eq!(Difficulty::by_name("peaceful"), Some(Difficulty::Peaceful));
    assert_eq!(Difficulty::by_name("bogus"), None);
    assert_eq!(
        SelectedGameMode::CYCLE_VALUES,
        [
            SelectedGameMode::Survival,
            SelectedGameMode::Hardcore,
            SelectedGameMode::Creative
        ]
    );
    assert!(!SelectedGameMode::Hardcore.is_selectable());
    assert_eq!(
        SelectedGameMode::Survival.next_selectable(),
        SelectedGameMode::Creative
    );
    assert_eq!(
        SelectedGameMode::Creative.next_selectable(),
        SelectedGameMode::Survival
    );
}

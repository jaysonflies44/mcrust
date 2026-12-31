//! C8 menu/pause/HUD tests (transcription-derived from OG
//! decompiled classes + JAR data, tools/evidence_c8.py;
//! not a Java oracle, device unverified).

use mcrust::net::minecraft::client::gui::components::button::Button;
use mcrust::net::minecraft::client::gui::font::AsciiFont;
use mcrust::net::minecraft::client::gui::hud;
use mcrust::net::minecraft::client::options::Options;
use mcrust::net::minecraft::world::level::levelgen::world_options::WorldOptions;
use mcrust::platform::menu::{gui_scale_factor, AppScreen, MenuState, PendingAction};

fn title_menu() -> MenuState {
    let mut m = MenuState::new();
    assert_eq!(m.screen, AppScreen::Loading);
    m.on_data_ready(10);
    assert_eq!(m.screen, AppScreen::Title);
    m
}

#[test]
fn title_to_world_to_pause_to_title_flow() {
    let mut m = title_menu();
    m.on_button("singleplayer", 7);
    assert_eq!(m.screen, AppScreen::SelectWorld);
    m.on_button("create_world", 7);
    assert_eq!(m.screen, AppScreen::CreateWorld);
    m.seed_text = "42".into();
    m.on_button("create", 7);
    assert_eq!(m.screen, AppScreen::Generating);
    assert_eq!(
        m.take_pending(),
        Some(PendingAction::CreateWorld {
            name: "New World".into(),
            seed: 42,
            game_type: 0,
            difficulty: "normal".into(),
            allow_commands: false,
            generate_structures: true,
            bonus_chest: false,
        })
    );
    m.on_world_ready();
    assert_eq!(m.screen, AppScreen::InGame);
    assert!(m.tick_game());
    assert_eq!(m.game_ticks, 1);
    // Back in world = pause, tick frozen.
    assert!(m.on_back());
    assert_eq!(m.screen, AppScreen::Pause);
    assert!(m.is_paused());
    assert!(!m.tick_game());
    assert_eq!(m.game_ticks, 1);
    m.on_button("return_to_game", 7);
    assert_eq!(m.screen, AppScreen::InGame);
    assert!(m.tick_game());
    // Pause -> quit queues save-and-quit; title only after
    // platform confirms the save (C9).
    assert!(m.on_back());
    m.on_button("quit_to_title", 7);
    assert_eq!(m.screen, AppScreen::Pause);
    assert_eq!(m.take_pending(), Some(PendingAction::SaveAndQuit));
    m.on_save_and_quit();
    assert_eq!(m.screen, AppScreen::Title);
    // Back at title not handled (Activity finishes).
    assert!(!m.on_back());
}

#[test]
fn options_from_title_and_pause_return() {
    let mut m = title_menu();
    m.on_button("options", 0);
    assert_eq!(m.screen, AppScreen::Options);
    assert!(!m.is_paused());
    m.on_button("done", 0);
    assert_eq!(m.screen, AppScreen::Title);

    m.on_button("singleplayer", 0);
    m.on_button("create_world", 0);
    m.on_button("create", 0);
    m.take_pending();
    m.on_world_ready();
    assert!(m.on_back()); // pause
    m.on_button("options", 0);
    assert_eq!(m.screen, AppScreen::Options);
    assert!(m.is_paused(), "options over pause still pauses");
    assert!(!m.tick_game());
    assert!(m.on_back()); // back to pause
    assert_eq!(m.screen, AppScreen::Pause);
}

#[test]
fn quit_and_text_input_pending_actions() {
    let mut m = title_menu();
    m.on_button("quit", 0);
    assert_eq!(m.take_pending(), Some(PendingAction::Quit));

    let mut m = title_menu();
    m.on_button("singleplayer", 0);
    m.on_button("create_world", 0);
    m.on_button("edit_seed", 0);
    assert_eq!(m.take_pending(), Some(PendingAction::TextInput("seed")));
    m.on_text_input("seed", "hello".into());
    assert_eq!(m.seed_text, "hello");
    // G1 OG EditBox: blank name is accepted in the field;
    // trim/fallback apply at create (WorldCreationUiState).
    m.on_text_input("name", "  ".into());
    assert_eq!(m.world_name, "  ");
    m.on_text_input("name", "Base".into());
    assert_eq!(m.world_name, "Base");
}

#[test]
fn seed_parsing_og_rules() {
    assert_eq!(WorldOptions::parse_seed(""), None);
    assert_eq!(WorldOptions::parse_seed("   "), None);
    assert_eq!(WorldOptions::parse_seed("42"), Some(42));
    assert_eq!(WorldOptions::parse_seed("  -7 "), Some(-7));
    assert_eq!(WorldOptions::parse_seed("+123"), Some(123));
    assert_eq!(
        WorldOptions::parse_seed("9223372036854775807"),
        Some(i64::MAX)
    );
    assert_eq!(
        WorldOptions::parse_seed("-9223372036854775808"),
        Some(i64::MIN)
    );
    // Overflow / non-numeric -> String.hashCode widened.
    assert_eq!(
        WorldOptions::parse_seed("9223372036854775808"),
        Some(mcrust::java_compat::string_hash_code("9223372036854775808") as i64)
    );
    assert_eq!(
        WorldOptions::parse_seed("hello"),
        Some(99162322) // Java "hello".hashCode()
    );
    assert_eq!(
        WorldOptions::parse_seed("4 2"),
        Some(mcrust::java_compat::string_hash_code("4 2") as i64)
    );
    // Blank resolves to the supplied random seed.
    let m = title_menu();
    assert_eq!(m.resolved_seed(999), 999);
}

#[test]
fn options_defaults_ranges_and_cycles() {
    let mut o = Options::new();
    assert_eq!(o.fov, 70);
    assert_eq!(o.sensitivity, 0.5);
    assert_eq!(o.gui_scale, 0);
    for _ in 0..4 {
        o.cycle_fov();
    }
    assert_eq!(o.fov, 110);
    o.cycle_fov();
    assert_eq!(o.fov, 30, "wraps within OG range");
    for _ in 0..5 {
        o.cycle_sensitivity();
    }
    assert!((o.sensitivity - 1.0).abs() < 1e-9);
    o.cycle_sensitivity();
    assert_eq!(o.sensitivity, 0.0);
    assert_eq!(o.sensitivity_label(), "Sensitivity: 0%");
    o.cycle_gui_scale();
    assert_eq!(o.gui_scale, 1);
}

#[test]
fn hud_layout_og_constants() {
    // 854x480 gui space (OG default window-ish).
    assert_eq!(hud::crosshair_rect(854, 480), (419, 232, 15, 15));
    assert_eq!(hud::hotbar_rect(854, 480), (336, 458, 182, 22));
    assert_eq!(hud::selection_rect(854, 480, 0), (335, 457, 24, 23));
    assert_eq!(hud::selection_rect(854, 480, 8), (495, 457, 24, 23));
    assert_eq!(hud::slot_item_pos(854, 480, 0), (339, 461));
    assert_eq!(hud::selected_name_y(480, true), 421);
    assert_eq!(hud::selected_name_y(480, false), 435);
    assert_eq!(hud::tool_highlight_alpha(40), 255);
    assert_eq!(hud::tool_highlight_alpha(5), 128);
    assert_eq!(hud::tool_highlight_alpha(0), 0);
}

#[test]
fn hud_tool_highlight_timer() {
    let mut h = hud::Hud::new();
    h.tick(-1, 20.0, 0, 0);
    assert_eq!(h.tool_highlight_timer, 0);
    h.tick(66, 20.0, 0, 0);
    assert_eq!(h.tool_highlight_timer, 40);
    h.tick(66, 20.0, 0, 0);
    assert_eq!(h.tool_highlight_timer, 39);
    h.tick(67, 20.0, 0, 0);
    assert_eq!(h.tool_highlight_timer, 40, "selection change resets");
    h.tick(-1, 20.0, 0, 0);
    assert_eq!(h.tool_highlight_timer, 0);
}

#[test]
fn button_contains_and_sprite() {
    let mut b = Button::new("x", 100, 50, 200, 20, "menu.options");
    assert!(b.contains(100.0, 50.0));
    assert!(b.contains(299.9, 69.9));
    assert!(!b.contains(300.0, 60.0));
    assert!(!b.contains(99.0, 60.0));
    assert_eq!(b.sprite(), "widget/button");
    b.widget.hovered = true;
    assert_eq!(b.sprite(), "widget/button_highlighted");
    b.widget.active = false;
    assert_eq!(b.sprite(), "widget/button_disabled");
    assert!(!b.contains(150.0, 60.0), "disabled not clickable");
}

#[test]
fn font_advance_from_sheet() {
    // Synthetic 128x128 sheet, 16x16 grid of 8px cells.
    // 'A' cell: paint columns 0..=4 -> actual width 5 ->
    // advance (int)(0.5+5*1.0)+1 = 6. 'i': column 0 -> 2.
    let mut rgba = vec![0u8; 128 * 128 * 4];
    let grid: Vec<Vec<u32>> = (0..16)
        .map(|r| (0..16).map(|c| (r * 16 + c) as u32).collect())
        .collect();
    let paint = |rgba: &mut Vec<u8>, cp: u32, cols: usize| {
        let (col, row) = ((cp % 16) as usize, (cp / 16) as usize);
        for gx in 0..cols {
            let x = col * 8 + gx;
            let y = row * 8;
            let i = (y * 128 + x) * 4;
            rgba[i + 3] = 255;
        }
    };
    paint(&mut rgba, 'A' as u32, 5);
    paint(&mut rgba, 'i' as u32, 1);
    let font = AsciiFont::from_sheet(&rgba, 128, 128, &grid).unwrap();
    assert_eq!(font.advance('A'), 6);
    assert_eq!(font.advance('i'), 2);
    assert_eq!(font.advance(' '), 4);
    assert_eq!(font.width("Ai"), 8);
    assert_eq!(font.cell('A'), Some((1, 4)));
}

#[test]
fn gui_scale_factor_bounds() {
    assert_eq!(gui_scale_factor(2400, 1080, 0), 4.0);
    assert_eq!(gui_scale_factor(854, 480, 0), 1.0);
    assert_eq!(gui_scale_factor(2400, 1080, 2), 2.0);
    assert_eq!(gui_scale_factor(100, 100, 0), 1.0);
}

#[test]
fn menu_buttons_layout_title() {
    let m = title_menu();
    let buttons = m.buttons(480, 270);
    // G1 exact-OG set: single/multi/realms + 3 icons +
    // options/quit (full assertions in tests/g1_gui.rs).
    assert_eq!(buttons.len(), 8);
    assert_eq!(buttons[0].id, "singleplayer");
    assert_eq!(
        (
            buttons[0].widget.x,
            buttons[0].widget.y,
            buttons[0].widget.width,
            buttons[0].widget.height
        ),
        (140, 115, 200, 20) // 270/4+48 = 115
    );
    assert_eq!(buttons[6].id, "options");
    assert_eq!(buttons[6].widget.width, 98);
    assert_eq!(buttons[7].id, "quit");
    assert_eq!(buttons[7].widget.x, 242);
}

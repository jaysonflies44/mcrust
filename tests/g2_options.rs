//! G2 Options-tree tests: exact-OG grid/order/layout,
//! navigation title/pause -> options -> each sub-screen ->
//! Done/Back, slider drag values (OG IntRange/UnitDouble
//! mapping), cycle values, disabled states non-activating,
//! options.txt persistence round-trip (bobView,
//! renderDistance, key_/soundCategory_/modelPart_/lang/
//! resourcePacks, unknown preserved), language en_us only,
//! built-in pack, WorldOptions difficulty apply state,
//! gamma lightmap curve. Transcription-derived from
//! decompiled OG + JAR (tools/evidence_g2.py); device
//! unverified.

use mcrust::net::minecraft::client::gui::components::abstract_slider_button;
use mcrust::net::minecraft::client::gui::screens::options::options_screen;
use mcrust::net::minecraft::client::options::{option_def, OptValue, Options};
use mcrust::net::minecraft::client::renderer::block::block_model_lighter::apply_brightness;
use mcrust::net::minecraft::world::difficulty::Difficulty;
use mcrust::platform::menu::{AppScreen, MenuState, PendingAction};
use mcrust::platform::save;

const GW: i32 = 480;
const GH: i32 = 270;

fn title_menu() -> MenuState {
    let mut m = MenuState::new();
    m.on_data_ready(10);
    m
}

fn open_options(m: &mut MenuState) {
    m.on_button("options", 1);
    assert_eq!(m.screen, AppScreen::Options);
}

#[test]
fn options_grid_exact_og_order_and_layout() {
    let mut m = title_menu();
    open_options(&mut m);
    let buttons = m.buttons(GW, GH);
    let ids: Vec<&str> = buttons.iter().map(|b| b.id).collect();
    assert_eq!(
        ids,
        vec![
            "option",
            "open_online",
            "open_skin",
            "open_sounds",
            "open_video",
            "open_controls",
            "open_language",
            "open_chat",
            "open_packs",
            "open_accessibility",
            "open_telemetry",
            "open_credits",
            "done",
        ]
    );
    // FOV slider + Online sub-header at w/2-154 / w/2+4.
    assert_eq!(buttons[0].action_arg, "fov");
    assert!(buttons[0].is_slider());
    assert_eq!((buttons[0].widget.x, buttons[0].widget.width), (86, 150));
    assert_eq!(buttons[1].widget.x, 244);
    assert_eq!(buttons[0].widget.y, options_screen::sub_header_y());
    // Grid rows step 24 (20 + paddingBottom 4).
    assert_eq!(buttons[2].widget.y, options_screen::grid_y(GH));
    assert_eq!(buttons[4].widget.y, buttons[2].widget.y + 24);
    assert_eq!(buttons[3].widget.x, 244);
    // Done 200 wide in footer.
    let done = buttons.last().unwrap();
    assert_eq!(done.widget.width, 200);
    assert_eq!(done.widget.y, GH - 27);
    // No difficulty button on OptionsScreen (26.4.1).
    assert!(!buttons.iter().any(|b| b.label.contains("difficulty")));
}

#[test]
fn navigation_each_subscreen_done_and_back() {
    let cases: &[(&str, AppScreen)] = &[
        ("open_skin", AppScreen::SkinCustomization),
        ("open_sounds", AppScreen::SoundOptions),
        ("open_video", AppScreen::VideoSettings),
        ("open_controls", AppScreen::Controls),
        ("open_language", AppScreen::LanguageSelect),
        ("open_chat", AppScreen::ChatOptions),
        ("open_packs", AppScreen::ResourcePacks),
        ("open_accessibility", AppScreen::AccessibilityOptions),
        ("open_telemetry", AppScreen::Telemetry),
        ("open_credits", AppScreen::Credits),
        ("open_online", AppScreen::OnlineOptions),
    ];
    for (id, screen) in cases {
        let mut m = title_menu();
        open_options(&mut m);
        m.on_button(id, 1);
        assert_eq!(m.screen, *screen, "{id}");
        assert!(m.options_title_key().is_some());
        assert!(!m.buttons(GW, GH).is_empty(), "{id} has controls");
        m.on_button("done", 1);
        assert_eq!(m.screen, AppScreen::Options, "{id} done returns");
        m.on_button(id, 1);
        assert!(m.on_back());
        assert_eq!(m.screen, AppScreen::Options, "{id} back returns");
        m.on_button("done", 1);
        assert_eq!(m.screen, AppScreen::Title);
        assert_eq!(m.take_pending(), Some(PendingAction::SaveOptions));
    }
}

#[test]
fn nested_navigation_controls_language_accessibility() {
    let mut m = title_menu();
    // Title language icon opens LanguageSelect directly.
    m.on_button("language", 1);
    assert_eq!(m.screen, AppScreen::LanguageSelect);
    m.on_button("open_font", 1);
    assert_eq!(m.screen, AppScreen::FontOptions);
    m.on_button("done", 1);
    assert_eq!(m.screen, AppScreen::LanguageSelect);
    m.on_button("done", 1);
    assert_eq!(m.screen, AppScreen::Title);
    // Title accessibility icon; Controls link nests.
    m.on_button("accessibility", 1);
    assert_eq!(m.screen, AppScreen::AccessibilityOptions);
    m.on_button("open_controls", 1);
    assert_eq!(m.screen, AppScreen::Controls);
    m.on_button("open_keybinds", 1);
    assert_eq!(m.screen, AppScreen::KeyBinds);
    m.on_button("done", 1);
    assert_eq!(m.screen, AppScreen::Controls);
    m.on_button("open_mouse", 1);
    assert_eq!(m.screen, AppScreen::MouseSettings);
    assert!(m.on_back());
    assert_eq!(m.screen, AppScreen::Controls);
    assert!(m.on_back());
    assert_eq!(m.screen, AppScreen::AccessibilityOptions);
    assert!(m.on_back());
    assert_eq!(m.screen, AppScreen::Title);
}

#[test]
fn pause_options_return_to_pause_and_paused() {
    let mut m = title_menu();
    m.screen = AppScreen::Pause;
    m.on_button("options", 1);
    assert_eq!(m.screen, AppScreen::Options);
    assert!(m.is_paused());
    m.on_button("open_video", 1);
    assert!(m.is_paused());
    m.on_button("done", 1);
    assert_eq!(m.screen, AppScreen::Options);
    m.on_button("done", 1);
    assert_eq!(m.screen, AppScreen::Pause);
    // World Options from pause.
    m.on_button("world_options", 1);
    assert_eq!(m.screen, AppScreen::WorldOptions);
    assert!(m.is_paused());
    m.on_button("done", 1);
    assert_eq!(m.screen, AppScreen::Pause);
}

#[test]
fn slider_drag_values_og_mapping() {
    // AbstractSliderButton geometry.
    assert_eq!(abstract_slider_button::handle_x(100, 150, 0.0), 100);
    assert_eq!(abstract_slider_button::handle_x(100, 150, 1.0), 242);
    assert!((abstract_slider_button::value_from_mouse(104.0, 100, 150)).abs() < 1e-9);
    assert!((abstract_slider_button::value_from_mouse(246.0, 100, 150) - 1.0).abs() < 1e-9);
    assert_eq!(abstract_slider_button::value_from_mouse(0.0, 100, 150), 0.0);

    let mut o = Options::new();
    // FOV IntRange 30..110 default 70.
    assert_eq!(o.fov, 70);
    o.set_slider_fraction("fov", 0.0);
    assert_eq!(o.fov, 30);
    o.set_slider_fraction("fov", 1.0);
    assert_eq!(o.fov, 110);
    o.set_slider_fraction("fov", 0.5);
    assert_eq!(o.fov, 70);
    // Sensitivity UnitDouble.
    o.set_slider_fraction("sensitivity", 0.25);
    assert!((o.sensitivity - 0.25).abs() < 1e-9);
    // Render distance IntRange 2..32 (I2: no cap).
    o.set_slider_fraction("renderDistance", 1.0);
    assert_eq!(o.render_distance(), 32);
    assert_eq!(o.effective_render_distance(), 32);
    o.set_slider_fraction("renderDistance", 0.0);
    assert_eq!(o.render_distance(), 2);
    // Gamma UnitDouble.
    o.set_slider_fraction("gamma", 0.75);
    assert!((o.gamma() - 0.75).abs() < 1e-9);
    // Sound volume.
    o.set_sound_volume(1, 0.3);
    assert!((o.sound_volume(1) - 0.3).abs() < 1e-9);

    // Touch drag on the FOV slider in the menu layer.
    let mut m = title_menu();
    open_options(&mut m);
    let fov = m.buttons(GW, GH)[0].clone();
    let (x, y) = (fov.widget.x as f64, fov.widget.y as f64 + 10.0);
    m.on_menu_touch(0, GW, GH, x + 4.0, y, 0, 1);
    assert_eq!(m.options.fov, 30);
    m.on_menu_touch(2, GW, GH, x + 146.0, y, 16, 1);
    assert_eq!(m.options.fov, 110);
    m.on_menu_touch(1, GW, GH, x + 146.0, y, 32, 1);
    assert_eq!(m.take_pending(), Some(PendingAction::SaveOptions));
}

#[test]
fn cycle_values_and_disabled_states() {
    let mut m = title_menu();
    open_options(&mut m);
    m.on_button("open_video", 1);
    let buttons = m.buttons(GW, GH);
    let by_arg = |arg: &str| {
        buttons
            .iter()
            .find(|b| b.action_arg == arg)
            .unwrap_or_else(|| panic!("{arg} present"))
            .clone()
    };
    // Enabled: guiScale cycle, gamma/renderDistance sliders.
    assert!(by_arg("guiScale").widget.active);
    assert!(by_arg("gamma").widget.active && by_arg("gamma").is_slider());
    assert!(by_arg("renderDistance").widget.active);
    // G7: entityShadows + ambientOcclusion enabled.
    assert!(by_arg("entityShadows").widget.active);
    assert!(by_arg("ambientOcclusion").widget.active);
    // Present-but-disabled video systems.
    for arg in [
        "graphicsPreset",
        "cloudStatus",
        "particles",
        "fullscreen",
        "enableVsync",
        "framerateLimit",
        "mipmapLevels",
        "simulationDistance",
    ] {
        let b = by_arg(arg);
        assert!(!b.widget.active, "{arg} disabled");
        assert!(!b.contains(b.widget.x as f64 + 5.0, b.widget.y as f64 + 5.0));
    }
    // Disabled option does not cycle even via on_button_arg.
    let before = m.options.get("cloudStatus");
    m.on_button_arg("option", "cloudStatus", 1);
    assert_eq!(m.options.get("cloudStatus"), before);
    // GUI scale cycles Auto -> 1 -> 2 ...
    m.on_button_arg("option", "guiScale", 1);
    assert_eq!(m.options.gui_scale, 1);

    // Narrator disabled; bobView enabled and toggles.
    let mut m = title_menu();
    m.on_button("accessibility", 1);
    assert!(m.options.bob_view());
    m.on_button_arg("option", "bobView", 1);
    assert!(!m.options.bob_view());
    let narrator = m
        .buttons(GW, GH)
        .into_iter()
        .find(|b| b.action_arg == "narrator")
        .unwrap();
    assert!(!narrator.widget.active);

    // Sound device disabled, volumes enabled sliders.
    let mut m = title_menu();
    open_options(&mut m);
    m.on_button("open_sounds", 1);
    let buttons = m.buttons(GW, GH);
    assert!(buttons.iter().filter(|b| b.id == "sound_volume").count() == 11);
    assert!(buttons
        .iter()
        .filter(|b| b.id == "sound_volume")
        .all(|b| b.widget.active && b.is_slider()));
    let device = buttons
        .iter()
        .find(|b| b.action_arg == "soundDevice")
        .unwrap();
    assert!(!device.widget.active);

    // Keybind change/reset present-but-disabled.
    let mut m = title_menu();
    open_options(&mut m);
    m.on_button("open_controls", 1);
    m.on_button("open_keybinds", 1);
    let buttons = m.buttons(GW, GH);
    assert!(buttons.iter().filter(|b| b.id == "key_change").count() >= 60);
    assert!(buttons
        .iter()
        .filter(|b| b.id == "key_change" || b.id == "key_reset")
        .all(|b| !b.widget.active));
    let reset_all = buttons.iter().find(|b| b.id == "key_reset_all").unwrap();
    assert!(!reset_all.widget.active);

    // Font options disabled; credits/telemetry links disabled.
    let mut m = title_menu();
    m.on_button("language", 1);
    m.on_button("open_font", 1);
    assert!(m
        .buttons(GW, GH)
        .iter()
        .filter(|b| b.id == "option")
        .all(|b| !b.widget.active));
}

#[test]
fn persistence_round_trip_full_options() {
    let dir = std::env::temp_dir().join(format!("mcrust-g2-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("options.txt");
    let mut o = Options::new();
    o.set_slider_fraction("fov", 1.0);
    o.set_slider_fraction("renderDistance", 0.5);
    o.set("bobView", OptValue::Bool(false));
    o.set_slider_fraction("gamma", 0.25);
    o.set_sound_volume(0, 0.4);
    o.set_sound_volume(1, 0.0);
    o.model_parts[0] = false;
    o.key_bindings
        .insert("key.jump".to_string(), "key.keyboard.r".to_string());
    let unknown = vec![("someFutureKey".to_string(), "keepme".to_string())];
    save::save_options(&path, &o, &unknown).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.starts_with("version:"));
    assert!(text.contains("fov:1.0\n"), "fov double encoding: {text}");
    assert!(text.contains("bobView:false\n"));
    assert!(text.contains("renderDistance:"));
    assert!(text.contains("key_key.jump:key.keyboard.r\n"));
    assert!(text.contains("soundCategory_master:0.4\n"));
    assert!(text.contains("modelPart_cape:false\n"));
    assert!(text.contains("lang:en_us\n"));
    assert!(text.contains("someFutureKey:keepme\n"));

    let (loaded, loaded_unknown) = save::load_options(&path);
    assert_eq!(loaded.fov, 110);
    assert!(!loaded.bob_view());
    assert_eq!(loaded.render_distance(), o.render_distance());
    assert!((loaded.gamma() - 0.25).abs() < 1e-9);
    assert!((loaded.sound_volume(0) - 0.4).abs() < 1e-9);
    assert!(!loaded.model_parts[0]);
    assert_eq!(loaded.key_binding("key.jump"), "key.keyboard.r");
    assert_eq!(loaded_unknown, unknown);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn language_en_us_only_and_builtin_pack() {
    use mcrust::net::minecraft::client::gui::screens::options::language_select_screen;
    use mcrust::net::minecraft::client::gui::screens::packs::pack_selection_model;
    assert_eq!(language_select_screen::LANGUAGES.len(), 1);
    assert_eq!(language_select_screen::LANGUAGES[0].0, "en_us");
    assert_eq!(language_select_screen::filtered("english"), vec![0]);
    assert!(language_select_screen::filtered("zzz").is_empty());
    assert_eq!(pack_selection_model::selected().len(), 1);
    assert_eq!(pack_selection_model::selected()[0].id, "vanilla");
    assert!(pack_selection_model::available().is_empty());
    // Pack screen: open folder disabled, Done enabled.
    let mut m = title_menu();
    open_options(&mut m);
    m.on_button("open_packs", 1);
    let buttons = m.buttons(GW, GH);
    assert!(
        !buttons
            .iter()
            .find(|b| b.id == "pack_open_folder")
            .unwrap()
            .widget
            .active
    );
    assert!(
        buttons
            .iter()
            .find(|b| b.id == "done")
            .unwrap()
            .widget
            .active
    );
}

#[test]
fn world_options_difficulty_apply_state() {
    let mut m = title_menu();
    m.screen = AppScreen::Pause;
    m.on_button("world_options", 1);
    let buttons = m.buttons(GW, GH);
    let apply = buttons.iter().find(|b| b.id == "world_apply").unwrap();
    assert!(!apply.widget.active, "apply inactive until change");
    m.on_button("world_difficulty", 1);
    assert_eq!(m.world_options_wanted.difficulty, Difficulty::Hard);
    let buttons = m.buttons(GW, GH);
    assert!(
        buttons
            .iter()
            .find(|b| b.id == "world_apply")
            .unwrap()
            .widget
            .active
    );
    m.on_button("world_apply", 1);
    assert_eq!(m.screen, AppScreen::Pause);
    match m.take_pending() {
        Some(PendingAction::ApplyWorldOptions { difficulty, .. }) => {
            assert_eq!(difficulty, "hard");
        }
        other => panic!("expected ApplyWorldOptions, got {other:?}"),
    }
    // Cancel discards.
    m.on_button("world_options", 1);
    m.on_button("world_difficulty", 1);
    m.on_button("done", 1);
    assert_eq!(
        m.world_options_wanted.difficulty,
        m.world_options_initial.difficulty
    );
}

#[test]
fn gamma_lightmap_curve_and_option_defs() {
    // notGamma mix: gamma 0 identity, gamma 1 brightens.
    let c = [0.25, 0.25, 0.25];
    assert_eq!(apply_brightness(c, 0.0), c);
    let bright = apply_brightness(c, 1.0);
    let expected = 1.0 - 0.75f32.powi(4);
    assert!((bright[0] - expected).abs() < 1e-6);
    assert_eq!(apply_brightness([0.0, 0.0, 0.0], 1.0), [0.0, 0.0, 0.0]);
    // Wired/stored/disabled honesty in the def table.
    for id in [
        "fov",
        "sensitivity",
        "guiScale",
        "renderDistance",
        "gamma",
        "bobView",
    ] {
        assert!(option_def(id).unwrap().enabled, "{id} enabled");
    }
    for id in [
        "graphicsPreset",
        "particles",
        "cloudStatus",
        "narrator",
        "soundDevice",
    ] {
        assert!(!option_def(id).unwrap().enabled, "{id} disabled");
    }
}

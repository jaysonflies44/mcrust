#![allow(clippy::doc_lazy_continuation)]
//! Host GUI screenshot draw-data dump (G4): builds real
//! MenuState screens (title/select-with-created-world/
//! create/options/inventory/pause/HUD) from the same
//! button/layout/HUD/inventory code the Android GLES
//! GUI renderer consumes, and writes JSON primitives
//! for tools/gui_shots.py (host software rasterizer +
//! OG textures from the local research JAR cache).
//! NOT a phone screenshot; no device evidence claimed.
//!
//! The select-world entry is a real saved world:
//! seed-42 PlayableWorld saved via platform::save to
//! /tmp, then listed via LevelStorageSource summaries.

use std::path::PathBuf;

use mcrust::net::minecraft::client::gui::components::button::{Button, ButtonKind};
use mcrust::net::minecraft::client::gui::hud::{self, Hud, PlayerHealthState};
use mcrust::net::minecraft::client::gui::screens::inventory::creative_mode_inventory_screen::{
    self as creative, CreativeSlot,
};
use mcrust::net::minecraft::client::gui::screens::inventory::inventory_screen;
use mcrust::net::minecraft::client::gui::screens::worldselection::{
    create_world_screen, select_world_screen, world_selection_list,
};
use mcrust::net::minecraft::client::player::local_player::LocalPlayer;
use mcrust::net::minecraft::world::entity::player::inventory::Inventory;
use mcrust::net::minecraft::world::item::creative_mode_tabs::{self, TABS};
use mcrust::net::minecraft::world::item::item_stack::ItemStack;
use mcrust::net::minecraft::world::item::items;
use mcrust::net::minecraft::world::level::game_type::GameType;
use mcrust::net::minecraft::world::level::storage::level_storage_source::LevelStorageSource;
use mcrust::net::minecraft::world::level::storage::level_summary::InfoSegment;
use mcrust::net::minecraft::world::level::storage::primary_level_data::PrimaryLevelData;
use mcrust::net::minecraft::world::phys::vec3::Vec3;
use mcrust::platform::assets::{AUDITED_CLIENT_SHA1, AUDITED_CLIENT_SIZE};
use mcrust::platform::client_data::extract_client_data;
use mcrust::platform::download::{
    self, format_elapsed, layout as download_layout, truncate_line, LineKind, Phase, ProgressLog,
};
use mcrust::platform::menu::{AppScreen, MenuState};
use mcrust::platform::save;
use mcrust::platform::world::{PlayableWorld, PLAYABLE_RADIUS};

const GW: i32 = 480;
const GH: i32 = 270;

fn esc(s: &str) -> String {
    let mut out = String::new();
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn button_json(b: &Button) -> String {
    let kind = match b.kind {
        ButtonKind::Normal => "normal",
        ButtonKind::IconOnly => "icon",
        ButtonKind::Tab { selected } => {
            if selected {
                "tab_selected"
            } else {
                "tab"
            }
        }
        ButtonKind::TextField => "text_field",
        ButtonKind::Slider { .. } => "slider",
        ButtonKind::Checkbox { .. } => "checkbox",
    };
    let slider = match b.kind {
        ButtonKind::Slider { fraction } => fraction,
        _ => 0.0,
    };
    let checked = matches!(b.kind, ButtonKind::Checkbox { checked: true });
    format!(
        "{{\"type\":\"button\",\"id\":\"{}\",\"x\":{},\"y\":{},\"w\":{},\"h\":{},\"label\":\"{}\",\"label_is_key\":{},\"value_key\":{},\"active\":{},\"kind\":\"{}\",\"icon\":{},\"icon_size\":{},\"hint_key\":{},\"slider\":{},\"checked\":{}}}",
        esc(b.id),
        b.widget.x,
        b.widget.y,
        b.widget.width,
        b.widget.height,
        esc(&b.label),
        b.label_is_key,
        b.value_key
            .map(|k| format!("\"{}\"", esc(k)))
            .unwrap_or_else(|| "null".into()),
        b.widget.active,
        kind,
        b.icon
            .map(|k| format!("\"{}\"", esc(k)))
            .unwrap_or_else(|| "null".into()),
        b.icon_size,
        b.hint_key
            .map(|k| format!("\"{}\"", esc(k)))
            .unwrap_or_else(|| "null".into()),
        slider,
        checked,
    )
}

fn buttons_json(buttons: &[Button]) -> Vec<String> {
    buttons.iter().map(button_json).collect()
}

fn text_json(
    text: &str,
    is_key: bool,
    x: f32,
    y: f32,
    scale: f32,
    color: &str,
    align: &str,
) -> String {
    format!(
        "{{\"type\":\"text\",\"text\":\"{}\",\"is_key\":{},\"x\":{},\"y\":{},\"scale\":{},\"color\":\"{}\",\"align\":\"{}\"}}",
        esc(text),
        is_key,
        x,
        y,
        scale,
        color,
        align
    )
}

fn tex_json(name: &str, x: f32, y: f32, w: f32, h: f32) -> String {
    format!(
        "{{\"type\":\"tex\",\"name\":\"{}\",\"x\":{},\"y\":{},\"w\":{},\"h\":{},\"u0\":0,\"v0\":0,\"u1\":1,\"v1\":1,\"tint\":[1,1,1,1]}}",
        esc(name),
        x,
        y,
        w,
        h
    )
}

fn rect_json(x: f32, y: f32, w: f32, h: f32, color: &str) -> String {
    format!(
        "{{\"type\":\"rect\",\"x\":{},\"y\":{},\"w\":{},\"h\":{},\"color\":\"{}\"}}",
        x, y, w, h, color
    )
}

fn screen_json(name: &str, prims: Vec<String>) -> String {
    format!(
        "\"{}\":{{\"width\":{},\"height\":{},\"prims\":[{}]}}",
        name,
        GW,
        GH,
        prims.join(",")
    )
}

/// Item icon faces from the shared device render state
/// (gui_graphics_extractor::item_icon_faces), absolute gui
/// coords, so host shots cannot diverge from device GLES.
fn faces_json(item: i32, x: f32, y: f32) -> String {
    faces_json_size(item, x, y, 16.0)
}

fn faces_json_size(item: i32, x: f32, y: f32, size: f32) -> String {
    use mcrust::net::minecraft::client::gui::gui_graphics_extractor::item_icon_faces;
    let faces = item_icon_faces(item, x, y, size)
        .iter()
        .map(|f| {
            format!(
                "{{\"tex\":\"{}\",\"corners\":[{}],\"color\":[{},{},{},{}]}}",
                f.texture,
                f.corners
                    .iter()
                    .map(|c| format!("[{},{},{},{}]", c.0, c.1, c.2, c.3))
                    .collect::<Vec<_>>()
                    .join(","),
                f.color[0],
                f.color[1],
                f.color[2],
                f.color[3]
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    format!("[{faces}]")
}

/// 3D portrait faces from the actual AvatarRenderer model
/// + OG live-state fixture: standing idle in the open
/// inventory (walk speed/swing decayed to 0, selected
/// grass block held AND rendered via ItemInHandLayer),
/// cursor near portrait centre (follow-mouse covered by
/// tests/h_gui.rs). The old walk/swing/holding-nothing
/// fixture was not a state the OG screen shows.
fn portrait_faces_json(rect: (i32, i32, i32, i32), size: f32) -> String {
    use mcrust::net::minecraft::client::gui::screens::social::entity_portrait_widget as epw;
    use mcrust::net::minecraft::client::renderer::entity::player::avatar_renderer::AvatarRenderer;
    let follow = epw::follow_mouse(
        rect,
        (rect.0 + rect.2) as f32 / 2.0,
        (rect.1 + rect.3) as f32 / 2.0 + 20.0,
        size,
        epw::PORTRAIT_OFFSET_Y,
    );
    let live = epw::LiveState {
        walk_pos: 0.0,
        walk_speed: 0.0,
        crouching: false,
        age_in_ticks: 100.0,
        swing_animation: 0.0,
        swing_left_arm: false,
        main_hand_empty: false,
        off_hand_empty: true,
        spectator: false,
        model_parts: [true; 7],
        swim_amount: 0.0,
        in_water: false,
        visually_swimming: false,
        death_time: 0.0,
        has_red_overlay: false,
    };
    let state = epw::portrait_state(&follow, &live);
    let mut avatar = AvatarRenderer::new(false);
    let mut quads = Vec::new();
    let entity_pose = avatar.render_quads(&state, [0.0, 1.0], &mut quads);
    quads.extend(epw::held_item_quads(
        &mut avatar.model,
        &entity_pose,
        items::GRASS_BLOCK,
        false,
    ));
    let faces = epw::project_quads(&quads, rect, size, &follow);
    let inner = faces
        .iter()
        .map(|f| {
            format!(
                "{{\"tex\":\"{}\",\"corners\":[{}],\"color\":[{},{},{},{}]}}",
                f.texture,
                f.corners
                    .iter()
                    .map(|c| format!("[{},{},{},{}]", c.0, c.1, c.2, c.3))
                    .collect::<Vec<_>>()
                    .join(","),
                f.color[0],
                f.color[1],
                f.color[2],
                f.color[3]
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    format!("[{inner}]")
}

fn menu_bg() -> String {
    format!(
        "{{\"type\":\"tex\",\"name\":\"block/dirt\",\"x\":0,\"y\":0,\"w\":{},\"h\":{},\"u0\":0,\"v0\":0,\"u1\":{},\"v1\":{},\"tint\":[0.55,0.55,0.55,1]}},{{\"type\":\"tex\",\"name\":\"menu_background\",\"x\":0,\"y\":0,\"w\":{},\"h\":{},\"u0\":0,\"v0\":0,\"u1\":{},\"v1\":{},\"tint\":[1,1,1,1]}}",
        GW,
        GH,
        GW as f32 / 32.0,
        GH as f32 / 32.0,
        GW,
        GH,
        GW as f32 / 32.0,
        GH as f32 / 32.0
    )
}

fn main() {
    // Real created world for the select screen.
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let jar_bytes =
        std::fs::read(root.join("research/original/client.jar")).expect("research JAR present");
    let dest = PathBuf::from("/tmp/mcrust-shot-data");
    extract_client_data(&jar_bytes, AUDITED_CLIENT_SHA1, AUDITED_CLIENT_SIZE, &dest).unwrap();
    let world = PlayableWorld::build(&dest, 42, PLAYABLE_RADIUS).unwrap();
    let spawn = world.spawn;
    let mut player = LocalPlayer::new(Vec3::new(
        spawn.get_x() as f64 + 0.5,
        spawn.get_y() as f64,
        spawn.get_z() as f64 + 0.5,
    ));
    player.grant_starter_loadout();
    let saves_root = PathBuf::from("/tmp/mcrust-gui-saves");
    let _ = std::fs::remove_dir_all(&saves_root);
    std::fs::create_dir_all(&saves_root).unwrap();
    let source = LevelStorageSource::create_default(saves_root.clone());
    let world_id = source.unique_level_id("New World");
    let world_dir = saves_root.join(&world_id);
    let mut level = PrimaryLevelData::new("New World".into(), spawn, 1_767_225_600_000);
    level.initialized = true;
    save::save_world(&world_dir, &level, 42, &world, &player, 0).unwrap();
    // World icon fixture through the capture pipeline
    // (centre-crop/downscale + own PNG encoder) from a
    // synthetic frame; loaded back and asserted 64x64.
    // Device capture itself is GLES readback (gui.rs).
    {
        use mcrust::net::minecraft::client::gui::screens::favicon_texture;
        let (fw, fh) = (960u32, 540u32);
        let mut frame = vec![0u8; (fw * fh * 4) as usize];
        for y in 0..fh {
            for x in 0..fw {
                let i = ((y * fw + x) * 4) as usize;
                let horizon = fh * 55 / 100;
                let (r, g, b) = if y < horizon {
                    (120, 167, 255)
                } else if y < horizon + 40 {
                    (95, 159, 53)
                } else {
                    (134, 96, 67)
                };
                frame[i] = r;
                frame[i + 1] = g;
                frame[i + 2] = b;
                frame[i + 3] = 255;
            }
        }
        let icon = favicon_texture::to_icon_rgba(&frame, fw, fh).unwrap();
        let png = mcrust::platform::png::encode_png_rgba(64, 64, &icon).unwrap();
        std::fs::write(world_dir.join("icon.png"), &png).unwrap();
        let back = mcrust::platform::png::decode_png(&png).unwrap();
        assert_eq!((back.width, back.height), (64, 64));
        assert_eq!(back.rgba, icon);
    }
    let summaries = source.load_level_summaries().unwrap();
    assert!(summaries[0].has_icon);
    assert_eq!(summaries.len(), 1);
    assert!(!summaries[0].corrupted);

    let mut screens: Vec<String> = Vec::new();

    // Title
    let mut menu = MenuState::new();
    menu.on_data_ready(1);
    let mut prims = vec![menu_bg()];
    {
        use mcrust::net::minecraft::client::gui::components::logo_renderer;
        let (lx, ly, lw, lh, lu, lv) = logo_renderer::logo_rect(GW);
        prims.push(format!(
            "{{\"type\":\"tex\",\"name\":\"{}\",\"x\":{},\"y\":{},\"w\":{},\"h\":{},\"u0\":0,\"v0\":0,\"u1\":{},\"v1\":{},\"tint\":[1,1,1,1]}}",
            logo_renderer::MINECRAFT_LOGO, lx, ly, lw, lh, lu, lv
        ));
        let (ex, ey, ew, eh, eu, ev) = logo_renderer::edition_rect(GW);
        prims.push(format!(
            "{{\"type\":\"tex\",\"name\":\"{}\",\"x\":{},\"y\":{},\"w\":{},\"h\":{},\"u0\":0,\"v0\":0,\"u1\":{},\"v1\":{},\"tint\":[1,1,1,1]}}",
            logo_renderer::MINECRAFT_EDITION, ex, ey, ew, eh, eu, ev
        ));
    }
    prims.push("{\"type\":\"splash\",\"text\":\"__SPLASH__\"}".to_string());
    prims.extend(buttons_json(&menu.buttons(GW, GH)));
    prims.push(text_json(
        concat!("McRust ", env!("CARGO_PKG_VERSION")),
        false,
        2.0,
        GH as f32 - 10.0,
        1.0,
        "#ffffff",
        "left",
    ));
    prims.push(text_json(
        "title.credits",
        true,
        GW as f32 - 2.0,
        GH as f32 - 10.0,
        1.0,
        "#ffffff",
        "right",
    ));
    screens.push(screen_json("title", prims));

    // Select world (created world, selected)
    menu.set_saved_worlds(summaries);
    menu.on_button("singleplayer", 0);
    assert_eq!(menu.screen, AppScreen::SelectWorld);
    menu.selected_world_id = Some(world_id.clone());
    let mut prims = vec![menu_bg()];
    prims.push(text_json(
        "selectWorld.title",
        true,
        GW as f32 / 2.0,
        select_world_screen::title_y() as f32,
        1.0,
        "#ffffff",
        "center",
    ));
    let (lx, ly, lw, lh) = world_selection_list::list_rect(GW, GH);
    prims.push(format!(
        "{{\"type\":\"tex\",\"name\":\"menu_list_background\",\"x\":{},\"y\":{},\"w\":{},\"h\":{},\"u0\":0,\"v0\":0,\"u1\":{},\"v1\":{},\"tint\":[1,1,1,1]}}",
        lx, ly, lw, lh, lw as f32 / 32.0, lh as f32 / 32.0
    ));
    for (position, &index) in menu.filtered_world_indices().iter().enumerate() {
        let w = &menu.saved_worlds[index];
        let (ex, ey, ew, eh) = world_selection_list::entry_rect(GW, GH, menu.list_scroll, position);
        prims.push(rect_json(
            ex as f32, ey as f32, ew as f32, eh as f32, "#ffffff",
        ));
        prims.push(rect_json(
            (ex + 1) as f32,
            (ey + 1) as f32,
            (ew - 2) as f32,
            (eh - 2) as f32,
            "#000000",
        ));
        if w.has_icon {
            prims.push(format!(
                "{{\"type\":\"file_tex\",\"path\":\"{}\",\"x\":{},\"y\":{},\"w\":32,\"h\":32}}",
                esc(&w.path.join("icon.png").to_string_lossy()),
                ex + 2,
                ey + 2
            ));
        } else {
            prims.push(tex_json(
                world_selection_list::UNKNOWN_ICON,
                (ex + 2) as f32,
                (ey + 2) as f32,
                32.0,
                32.0,
            ));
        }
        let text_x = (ex + 37) as f32;
        prims.push(text_json(
            &w.level_name,
            false,
            text_x,
            (ey + 3) as f32,
            1.0,
            "#ffffff",
            "left",
        ));
        prims.push(text_json(
            &format!("{} (2026-01-01)", w.level_id),
            false,
            text_x,
            (ey + 14) as f32,
            1.0,
            "#808080",
            "left",
        ));
        let mut info = String::new();
        for segment in w.info_segments() {
            match segment {
                InfoSegment::Key(k) => info.push_str(&format!("\u{1}{k}\u{2}")),
                InfoSegment::Literal(t) => info.push_str(&t),
            }
        }
        prims.push(text_json(
            &info,
            false,
            text_x,
            (ey + 23) as f32,
            1.0,
            "#808080",
            "left",
        ));
    }
    prims.extend(buttons_json(&menu.buttons(GW, GH)));
    screens.push(screen_json("select_world", prims));

    // Create world (Game tab)
    menu.on_button("create_world", 0);
    assert_eq!(menu.screen, AppScreen::CreateWorld);
    let mut prims = vec![menu_bg(), format!(
        "{{\"type\":\"tex\",\"name\":\"tab_header_background\",\"x\":0,\"y\":0,\"w\":{},\"h\":24,\"u0\":0,\"v0\":0,\"u1\":{},\"v1\":1.5,\"tint\":[1,1,1,1]}}",
        GW,
        GW as f32 / 16.0
    )];
    for (key, lx2, ly2) in create_world_screen::labels(GW, GH, menu.create_tab) {
        prims.push(text_json(
            key, true, lx2 as f32, ly2 as f32, 1.0, "#ffffff", "left",
        ));
    }
    prims.extend(buttons_json(&menu.buttons(GW, GH)));
    screens.push(screen_json("create_world", prims));

    // Options
    let mut menu = MenuState::new();
    menu.on_data_ready(1);
    menu.on_button("options", 0);
    let mut prims = vec![menu_bg()];
    prims.push(text_json(
        menu.options_title_key().unwrap_or("options.title"),
        true,
        GW as f32 / 2.0,
        15.0,
        1.0,
        "#ffffff",
        "center",
    ));
    prims.extend(buttons_json(&menu.buttons(GW, GH)));
    screens.push(screen_json("options", prims));

    // Inventory: starter hotbar + extended items +
    // crafting item + carried + tooltip slot.
    let mut menu = MenuState::new();
    menu.on_data_ready(1);
    menu.screen = AppScreen::InGame;
    menu.open_inventory();
    let mut inv = Inventory::new();
    let loadout = [
        items::GRASS_BLOCK,
        items::DIRT,
        items::STONE,
        items::COBBLESTONE,
        items::OAK_PLANKS,
        items::OAK_LOG,
        items::OAK_LEAVES,
        items::GLASS,
        items::SAND,
    ];
    for (slot, item) in loadout.iter().enumerate() {
        inv.set_item(slot, ItemStack::new(*item, 64));
    }
    inv.set_item(9, ItemStack::new(items::DIRT, 37));
    inv.set_item(10, ItemStack::new(items::OAK_LOG, 12));
    inv.set_item(18, ItemStack::new(items::STONE, 64));
    inv.set_item(40, ItemStack::new(items::GLASS, 4));
    menu.inventory_menu
        .craft_slots
        .set_item(0, ItemStack::new(items::OAK_PLANKS, 8));
    menu.inventory_menu
        .set_carried(ItemStack::new(items::DIRT, 16));
    menu.inventory_hover_slot = Some(36);
    menu.inventory_tooltip_slot = Some(36);
    let layout = inventory_screen::layout(GW, GH);
    // Carried stack faces at the touch-carried position
    // (hover slot +8,+8 absolute, same as device gui.rs;
    // OG mouse carried is mouse-8,-8). Emitting faces
    // keeps the host shot on the device icon path — a
    // flat dirt sprite here hid the grass icon.
    let hover_slot = &menu.inventory_menu.slots[36];
    let carried_faces = faces_json(
        items::DIRT,
        (layout.left_pos + hover_slot.x + 8) as f32,
        (layout.top_pos + hover_slot.y + 8) as f32,
    );
    let mut prims = vec![rect_json(0.0, 0.0, GW as f32, GH as f32, "#3a4a3a")];
    prims.push(format!(
        "{{\"type\":\"inventory\",\"left\":{},\"top\":{},\"portrait_faces\":{},\"slots\":[{}],\"carried\":{{\"item\":{},\"count\":{},\"faces\":{}}},\"hover\":36,\"tooltip_slot\":36,\"tooltip_item\":{}}}",
        layout.left_pos,
        layout.top_pos,
        portrait_faces_json(
            inventory_screen::portrait_rect(GW, GH),
            mcrust::net::minecraft::client::gui::screens::social::entity_portrait_widget::PORTRAIT_SIZE,
        ),
        menu.inventory_menu
            .slots
            .iter()
            .map(|s| {
                let stack = menu.inventory_menu.get_slot_item(&inv, s.index);
                format!(
                    "{{\"index\":{},\"x\":{},\"y\":{},\"item\":{},\"count\":{},\"faces\":{},\"icon\":{}}}",
                    s.index,
                    s.x,
                    s.y,
                    stack.get_item_id(),
                    stack.get_count(),
                    faces_json(
                        stack.get_item_id(),
                        (layout.left_pos + s.x) as f32,
                        (layout.top_pos + s.y) as f32
                    ),
                    s.no_item_icon
                        .map(|i| format!("\"{}\"", esc(i)))
                        .unwrap_or_else(|| "null".into())
                )
            })
            .collect::<Vec<_>>()
            .join(","),
        items::DIRT,
        16,
        carried_faces,
        items::GRASS_BLOCK
    ));
    prims.extend(buttons_json(&menu.buttons(GW, GH)));
    screens.push(screen_json("inventory", prims));

    // Pause
    let mut menu = MenuState::new();
    menu.on_data_ready(1);
    menu.screen = AppScreen::InGame;
    menu.on_back();
    assert_eq!(menu.screen, AppScreen::Pause);
    let mut prims = vec![rect_json(0.0, 0.0, GW as f32, GH as f32, "#2a3430")];
    prims.push(text_json(
        "menu.game",
        true,
        GW as f32 / 2.0,
        40.0,
        1.0,
        "#ffffff",
        "center",
    ));
    prims.extend(buttons_json(&menu.buttons(GW, GH)));
    screens.push(screen_json("pause", prims));

    // HUD: hearts/hunger/XP/hotbar via Hud code.
    let hud = Hud::new();
    let state = PlayerHealthState {
        health: 19.0,
        max_health: 20.0,
        absorption: 0.0,
        armor: 0,
        food_level: 17,
        saturation_level: 5.0,
        air_supply: 300,
        max_air_supply: 300,
        eye_in_water: false,
        hardcore: false,
        has_hunger_effect: false,
    };
    let icons = hud.player_health_icons(GW, GH, &state);
    let (hx, hy, hw, hh) = hud::hotbar_rect(GW, GH);
    let (sx, sy, sw, sh) = hud::selection_rect(GW, GH, 0);
    let (cx, cy, cw, ch) = hud::crosshair_rect(GW, GH);
    let mut prims = vec![format!(
        "{{\"type\":\"hud\",\"hotbar\":[{},{},{},{}],\"selection\":[{},{},{},{}],\"crosshair\":[{},{},{},{}],\"icons\":[{}],\"slots\":[{}],\"xp_progress\":0.6,\"xp_level\":5,\"selected_name_key\":\"block.minecraft.grass_block\"}}",
        hx,
        hy,
        hw,
        hh,
        sx,
        sy,
        sw,
        sh,
        cx,
        cy,
        cw,
        ch,
        icons
            .iter()
            .map(|i| format!("{{\"sprite\":\"{}\",\"x\":{},\"y\":{}}}", i.sprite, i.x, i.y))
            .collect::<Vec<_>>()
            .join(","),
        loadout
            .iter()
            .enumerate()
            .map(|(slot, item)| {
                let (ix, iy) = hud::slot_item_pos(GW, GH, slot);
                format!(
                    "{{\"x\":{},\"y\":{},\"item\":{},\"count\":64,\"faces\":{}}}",
                    ix,
                    iy,
                    item,
                    faces_json(*item, ix as f32, iy as f32)
                )
            })
            .collect::<Vec<_>>()
            .join(",")
    )];
    // Touch INV/pause: OG widget/button nine-slice + label
    // (device draw_hud), not blank grey squares.
    prims.push(button_json(&Button::literal(
        "inv",
        GW - 52,
        6,
        20,
        20,
        "INV".to_string(),
    )));
    prims.push(button_json(&Button::literal(
        "pause",
        GW - 26,
        6,
        20,
        20,
        "II".to_string(),
    )));
    // Touch buttons row (full-opacity widget/button).
    for (i, label) in ["JUMP", "SNEAK", "SPRINT", "BREAK", "PLACE"]
        .iter()
        .enumerate()
    {
        prims.push(button_json(&Button::literal(
            "touch",
            8 + i as i32 * 64,
            24,
            56,
            20,
            label.to_string(),
        )));
    }
    screens.push(screen_json("hud", prims));

    // Creative inventory: building tab + search tab
    // (real MenuState creative state, starter contents).
    for (name, tab, search) in [
        ("creative_building", creative_mode_tabs::BUILDING_BLOCKS, ""),
        ("creative_search", creative_mode_tabs::SEARCH, "oak"),
        ("creative_inventory", creative_mode_tabs::INVENTORY, ""),
    ] {
        let mut menu = MenuState::new();
        menu.on_data_ready(1);
        menu.screen = AppScreen::InGame;
        menu.player_game_type = GameType::Creative;
        menu.open_inventory();
        assert_eq!(menu.screen, AppScreen::CreativeInventory);
        menu.select_creative_tab(tab);
        if !search.is_empty() {
            menu.on_text_input("creative_search", search.to_string());
        }
        menu.creative_tooltip = Some(CreativeSlot::Picker(0));
        menu.creative_tab_tooltip = None;
        let layout = creative::layout(GW, GH);
        let picker = menu.creative_picker();
        let visible = picker.scroll_to(menu.creative_scroll);
        let tabs_json = (0..TABS.len())
            .map(|i| {
                let (tx, ty, tw, th) = creative::tab_rect(&layout, i);
                let (ix, iy) = creative::tab_icon_pos(&layout, i);
                format!(
                    "{{\"index\":{},\"x\":{},\"y\":{},\"w\":{},\"h\":{},\"icon_x\":{},\"icon_y\":{},\"icon\":\"{}\",\"sprite\":\"{}\",\"selected\":{}}}",
                    i,
                    tx,
                    ty,
                    tw,
                    th,
                    ix,
                    iy,
                    TABS[i].icon_texture,
                    TABS[i].tab_sprite(i == tab),
                    i == tab
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        let slots_json = creative::slots_for_tab(tab)
            .iter()
            .map(|slot| {
                let (sx, sy) = creative::slot_pos(*slot);
                let stack = match slot {
                    CreativeSlot::Picker(index) if *index < 45 => visible[*index].stack,
                    CreativeSlot::Picker(index) => inv.get_item(index - 45),
                    _ => ItemStack::EMPTY,
                };
                format!(
                    "{{\"x\":{},\"y\":{},\"item\":{},\"count\":{},\"faces\":{}}}",
                    sx,
                    sy,
                    stack.get_item_id(),
                    stack.get_count(),
                    faces_json(
                        stack.get_item_id(),
                        (layout.left_pos + sx) as f32,
                        (layout.top_pos + sy) as f32
                    )
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        let mut prims = vec![rect_json(0.0, 0.0, GW as f32, GH as f32, "#3a4a3a")];
        prims.push(format!(
            "{{\"type\":\"creative\",\"left\":{},\"top\":{},\"tab\":{},\"title_key\":\"{}\",\"show_title\":{},\"background\":\"{}\",\"search\":\"{}\",\"can_scroll\":{},\"portrait_faces\":{},\"tabs\":[{}],\"slots\":[{}],\"tooltip_item\":{}}}",
            layout.left_pos,
            layout.top_pos,
            tab,
            TABS[tab].display_name_key,
            TABS[tab].show_title(),
            TABS[tab].background_texture,
            esc(search),
            picker.can_scroll(),
            if tab == creative_mode_tabs::INVENTORY {
                portrait_faces_json(
                    (
                        layout.left_pos + creative::PORTRAIT_X0,
                        layout.top_pos + creative::PORTRAIT_Y0,
                        layout.left_pos + creative::PORTRAIT_X1,
                        layout.top_pos + creative::PORTRAIT_Y1,
                    ),
                    creative::PORTRAIT_SCALE,
                )
            } else {
                "[]".to_string()
            },
            tabs_json,
            slots_json,
            visible[0].stack.get_item_id()
        ));
        prims.extend(buttons_json(&menu.buttons(GW, GH)));
        screens.push(screen_json(name, prims));
    }

    // Icon sheet zoom: every starter item at 64px from the
    // device icon render state (elements/tints/cutout).
    {
        let sheet = [
            (items::GRASS_BLOCK, "grass"),
            (items::DIRT, "dirt"),
            (items::STONE, "stone"),
            (items::COBBLESTONE, "cobble"),
            (items::OAK_PLANKS, "planks"),
            (items::OAK_LOG, "log"),
            (items::OAK_LEAVES, "leaves"),
            (items::GLASS, "glass"),
            (items::SAND, "sand"),
            (items::BEDROCK, "bedrock"),
            (items::OBSIDIAN, "obsidian"),
            (items::BUCKET, "bucket"),
            (items::WATER_BUCKET, "water bkt"),
            (items::LAVA_BUCKET, "lava bkt"),
        ];
        let mut prims = vec![rect_json(0.0, 0.0, GW as f32, GH as f32, "#8a8a8a")];
        for (i, (item, label)) in sheet.iter().enumerate() {
            let x = 16.0 + (i % 5) as f32 * 92.0;
            let y = 10.0 + (i / 5) as f32 * 88.0;
            prims.push(format!(
                "{{\"type\":\"faces\",\"faces\":{}}}",
                faces_json_size(*item, x, y, 64.0)
            ));
            prims.push(text_json(
                label,
                false,
                x + 32.0,
                y + 66.0,
                1.0,
                "#ffffff",
                "center",
            ));
        }
        screens.push(screen_json("icons", prims));
    }

    // Generating: OG LevelLoadingScreen layout from real
    // stage counts (decorating 30/49), dirt menu background.
    {
        use mcrust::net::minecraft::client::gui::screens::level_loading_screen as lls;
        let stage = lls::parse_gen_stage("decorating chunk 30/49");
        let lay = lls::layout(GW, GH, stage, Some(0.79));
        let mut prims = vec![menu_bg()];
        for cell in &lay.cells {
            prims.push(rect_json(
                cell.x as f32,
                cell.y as f32,
                lls::CELL_SIZE as f32,
                lls::CELL_SIZE as f32,
                &format!("#{:06x}", cell.status.color_rgb()),
            ));
        }
        prims.push(text_json(
            lls::TITLE_KEY,
            true,
            GW as f32 / 2.0,
            lay.text_top as f32,
            1.0,
            "#ffffff",
            "center",
        ));
        if let Some((bx, by, bw, bh, fill)) = lay.bar {
            prims.push(rect_json(
                bx as f32, by as f32, bw as f32, bh as f32, "#000000",
            ));
            prims.push(rect_json(
                bx as f32,
                by as f32,
                fill as f32,
                bh as f32,
                "#00ff00",
            ));
        }
        prims.push(text_json(
            "79%",
            false,
            GW as f32 / 2.0,
            if lay.cells.is_empty() {
                lay.text_top as f32 + 18.0
            } else {
                GH as f32 / 2.0 + 12.0
            },
            1.0,
            "#ffffff",
            "center",
        ));
        screens.push(screen_json("generating", prims));
    }

    // G6 download screen (mid-download fixture): real
    // ProgressLog state machine fed fixed-clock events in
    // the exact format Java/Rust emit on device; layout
    // from platform::download (shared with Android).
    // This is the cached-OG-assets rendering (OG
    // menu_background + font); the first-launch
    // procedural fallback is rendered below as PPM.
    let mut dl = ProgressLog::new("Downloading game data");
    dl.log(
        0,
        LineKind::Ok,
        "cached OG assets found - menu background + font loaded",
    );
    dl.begin_attempt(0);
    dl.log(
        0,
        LineKind::Info,
        "official Mojang download check for Minecraft 26.4.1 (manifest -> metadata -> client JAR)",
    );
    dl.set_phase(
        10,
        Phase::Manifest,
        "fetching version manifest from piston-meta.mojang.com...",
    );
    dl.log(
        420,
        LineKind::Ok,
        "manifest received (210.4 KB, 312 versions listed)",
    );
    dl.set_phase(430, Phase::Metadata, "resolving 26.4.1 metadata...");
    dl.log(760, LineKind::Ok, "metadata SHA-1 verified (38.2 KB)");
    dl.log(
        760,
        LineKind::Info,
        "client JAR: 42.6 MB, SHA-1 c51ee711a01f...",
    );
    dl.set_phase(
        770,
        Phase::JarDownload,
        "downloading official client JAR (42.6 MB)...",
    );
    dl.progress_bytes(770, 0, AUDITED_CLIENT_SIZE);
    dl.progress_bytes(1_770, 3_100_000, AUDITED_CLIENT_SIZE);
    dl.progress_bytes(6_770, 18_300_000, AUDITED_CLIENT_SIZE);
    let lay = download_layout(GW as f32, GH as f32);
    let mut prims = vec![menu_bg()];
    prims.push(text_json(
        &dl.title,
        false,
        GW as f32 / 2.0,
        lay.title_y,
        2.0,
        "#ffffff",
        "center",
    ));
    prims.push(rect_json(
        lay.panel_x,
        lay.panel_y,
        lay.panel_w,
        lay.panel_h,
        "#0000008c",
    ));
    for (x, y, w, h) in [
        (lay.panel_x, lay.panel_y, lay.panel_w, 1.0),
        (
            lay.panel_x,
            lay.panel_y + lay.panel_h - 1.0,
            lay.panel_w,
            1.0,
        ),
        (lay.panel_x, lay.panel_y, 1.0, lay.panel_h),
        (
            lay.panel_x + lay.panel_w - 1.0,
            lay.panel_y,
            1.0,
            lay.panel_h,
        ),
    ] {
        prims.push(rect_json(x, y, w, h, "#a6a6a6"));
    }
    for (i, line) in dl.visible_lines(lay.visible_lines).iter().enumerate() {
        let y = lay.log_y + i as f32 * download::LINE_H;
        let stamp = format_elapsed(line.elapsed_ms);
        prims.push(text_json(
            &stamp, false, lay.log_x, y, 1.0, "#8ca68c", "left",
        ));
        let color = match line.kind {
            LineKind::Info => "#d9d9d9",
            LineKind::Ok => "#7ee787",
            LineKind::Warn => "#ffd75e",
            LineKind::Error => "#ff6b6b",
        };
        let max_chars = lay
            .max_chars
            .saturating_sub(stamp.chars().count() + 1)
            .max(8);
        prims.push(text_json(
            &truncate_line(&line.text, max_chars),
            false,
            lay.log_x + stamp.chars().count() as f32 * 6.0 + 4.0,
            y,
            1.0,
            color,
            "left",
        ));
    }
    prims.push(rect_json(
        lay.bar_x, lay.bar_y, lay.bar_w, lay.bar_h, "#e6e6e6",
    ));
    prims.push(rect_json(
        lay.bar_x + 1.0,
        lay.bar_y + 1.0,
        lay.bar_w - 2.0,
        lay.bar_h - 2.0,
        "#1f1f1f",
    ));
    if let Some(fraction) = dl.bar_fraction() {
        prims.push(rect_json(
            lay.bar_x + 1.0,
            lay.bar_y + 1.0,
            (lay.bar_w - 2.0) * fraction,
            lay.bar_h - 2.0,
            "#5eb83a",
        ));
    }
    if let Some(pct) = dl.percent() {
        prims.push(text_json(
            &format!("{pct}%"),
            false,
            GW as f32 / 2.0,
            lay.bar_y + 1.0,
            1.0,
            "#ffffff",
            "center",
        ));
    }
    prims.push(text_json(
        &dl.status_line(),
        false,
        GW as f32 / 2.0,
        lay.status_y,
        1.0,
        "#e6e6e6",
        "center",
    ));
    prims.push(text_json(
        concat!(
            "McRust ",
            env!("CARGO_PKG_VERSION"),
            " - first-launch setup"
        ),
        false,
        4.0,
        lay.footer_y,
        1.0,
        "#bfbfbf",
        "left",
    ));
    screens.push(screen_json("download", prims));

    // G6 first-launch fallback frame (procedural dirt +
    // tiny font), software-rendered here at 960x540 and
    // written as PPM; tools/gui_shots.py converts it to
    // McRust_gui_download_fallback.png. Same layout/state
    // code as the Android BootstrapRenderer.
    render_fallback_ppm("/tmp/mcrust-download-fallback.ppm");

    let out = format!("{{{}}}", screens.join(","));
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "/tmp/mcrust-gui.json".to_string());
    std::fs::write(&path, out).unwrap();
    println!("gui draw data -> {path} (world {world_id})");
}

/// G6 first-launch fallback software render (host only):
/// procedural dirt tile darkened 0.55 + black 0.25
/// overlay, log panel, bar, tiny-font text — mirroring
/// android BootstrapRenderer composition exactly.
fn render_fallback_ppm(path: &str) {
    const W: usize = 960;
    const H: usize = 540;
    const S: f32 = 2.0; // gui unit -> pixels
    let mut buf = vec![0u8; W * H * 3];
    let put = |buf: &mut Vec<u8>, x: i32, y: i32, rgb: [u8; 3]| {
        if x >= 0 && y >= 0 && (x as usize) < W && (y as usize) < H {
            let i = (y as usize * W + x as usize) * 3;
            buf[i..i + 3].copy_from_slice(&rgb);
        }
    };
    let rect = |buf: &mut Vec<u8>, x: f32, y: f32, w: f32, h: f32, rgb: [u8; 3], alpha: f32| {
        for py in (y * S) as i32..((y + h) * S) as i32 {
            for px in (x * S) as i32..((x + w) * S) as i32 {
                if px >= 0 && py >= 0 && (px as usize) < W && (py as usize) < H {
                    let i = (py as usize * W + px as usize) * 3;
                    for c in 0..3 {
                        buf[i + c] =
                            (buf[i + c] as f32 * (1.0 - alpha) + rgb[c] as f32 * alpha) as u8;
                    }
                }
            }
        }
    };
    // Procedural dirt tiling: 16x16 texels per 32 gui units.
    let (_, _, dirt) = download::procedural_dirt_rgba();
    for py in 0..H as i32 {
        for px in 0..W as i32 {
            let tx = ((px as f32 / S) % 32.0 / 2.0) as usize;
            let ty = ((py as f32 / S) % 32.0 / 2.0) as usize;
            let i = (ty * 16 + tx) * 4;
            let rgb = [
                (dirt[i] as f32 * 0.55 * 0.75) as u8,
                (dirt[i + 1] as f32 * 0.55 * 0.75) as u8,
                (dirt[i + 2] as f32 * 0.55 * 0.75) as u8,
            ];
            put(&mut buf, px, py, rgb);
        }
    }
    let mut dl = ProgressLog::new("Downloading game data");
    dl.log(
        0,
        LineKind::Info,
        "first launch: no OG assets on device yet (procedural dirt fallback)",
    );
    dl.begin_attempt(0);
    dl.log(
        0,
        LineKind::Info,
        "official Mojang download check for Minecraft 26.4.1 (manifest -> metadata -> client JAR)",
    );
    dl.set_phase(
        10,
        Phase::Manifest,
        "fetching version manifest from piston-meta.mojang.com...",
    );
    dl.log(
        420,
        LineKind::Ok,
        "manifest received (210.4 KB, 312 versions listed)",
    );
    dl.set_phase(430, Phase::Metadata, "resolving 26.4.1 metadata...");
    dl.log(760, LineKind::Ok, "metadata SHA-1 verified (38.2 KB)");
    dl.log(
        760,
        LineKind::Info,
        "client JAR: 42.6 MB, SHA-1 c51ee711a01f...",
    );
    dl.set_phase(
        770,
        Phase::JarDownload,
        "downloading official client JAR (42.6 MB)...",
    );
    dl.progress_bytes(770, 0, AUDITED_CLIENT_SIZE);
    dl.progress_bytes(1_770, 3_100_000, AUDITED_CLIENT_SIZE);
    dl.progress_bytes(6_770, 18_300_000, AUDITED_CLIENT_SIZE);

    let lay = download_layout(GW as f32, GH as f32);
    let text = |buf: &mut Vec<u8>, t: &str, x: f32, y: f32, scale: f32, rgb: [u8; 3]| {
        // shadow pass then main, like Batch::tiny_text
        for (dx, dy, col) in [(scale, scale, [0u8; 3]), (0.0, 0.0, rgb)] {
            let mut cx = x + dx;
            for ch in t.chars() {
                let glyph = download::tiny_glyph(ch);
                for (row, bits) in glyph.iter().enumerate() {
                    for col_i in 0..5 {
                        if bits & (1 << (4 - col_i)) != 0 {
                            rect(
                                buf,
                                cx + col_i as f32 * scale,
                                y + dy + row as f32 * scale,
                                scale,
                                scale,
                                col,
                                1.0,
                            );
                        }
                    }
                }
                cx += download::CHAR_W * scale;
            }
        }
    };
    let centered = |buf: &mut Vec<u8>, t: &str, cx: f32, y: f32, scale: f32, rgb: [u8; 3]| {
        let w = t.chars().count() as f32 * download::CHAR_W * scale;
        text(buf, t, cx - w / 2.0, y, scale, rgb);
    };
    centered(
        &mut buf,
        &dl.title,
        GW as f32 / 2.0,
        lay.title_y,
        2.0,
        [255; 3],
    );
    rect(
        &mut buf,
        lay.panel_x,
        lay.panel_y,
        lay.panel_w,
        lay.panel_h,
        [0; 3],
        0.55,
    );
    for (x, y, w, h) in [
        (lay.panel_x, lay.panel_y, lay.panel_w, 1.0),
        (
            lay.panel_x,
            lay.panel_y + lay.panel_h - 1.0,
            lay.panel_w,
            1.0,
        ),
        (lay.panel_x, lay.panel_y, 1.0, lay.panel_h),
        (
            lay.panel_x + lay.panel_w - 1.0,
            lay.panel_y,
            1.0,
            lay.panel_h,
        ),
    ] {
        rect(&mut buf, x, y, w, h, [166; 3], 0.9);
    }
    for (i, line) in dl.visible_lines(lay.visible_lines).iter().enumerate() {
        let y = lay.log_y + i as f32 * download::LINE_H;
        let stamp = format_elapsed(line.elapsed_ms);
        text(&mut buf, &stamp, lay.log_x, y, 1.0, [140, 166, 140]);
        let color = match line.kind {
            LineKind::Info => [217; 3],
            LineKind::Ok => [126, 231, 135],
            LineKind::Warn => [255, 215, 94],
            LineKind::Error => [255, 107, 107],
        };
        let max_chars = lay
            .max_chars
            .saturating_sub(stamp.chars().count() + 1)
            .max(8);
        text(
            &mut buf,
            &truncate_line(&line.text, max_chars),
            lay.log_x + stamp.chars().count() as f32 * download::CHAR_W + 4.0,
            y,
            1.0,
            color,
        );
    }
    rect(
        &mut buf, lay.bar_x, lay.bar_y, lay.bar_w, lay.bar_h, [230; 3], 1.0,
    );
    rect(
        &mut buf,
        lay.bar_x + 1.0,
        lay.bar_y + 1.0,
        lay.bar_w - 2.0,
        lay.bar_h - 2.0,
        [31; 3],
        1.0,
    );
    if let Some(fraction) = dl.bar_fraction() {
        rect(
            &mut buf,
            lay.bar_x + 1.0,
            lay.bar_y + 1.0,
            (lay.bar_w - 2.0) * fraction,
            lay.bar_h - 2.0,
            [94, 184, 58],
            1.0,
        );
    }
    if let Some(pct) = dl.percent() {
        centered(
            &mut buf,
            &format!("{pct}%"),
            GW as f32 / 2.0,
            lay.bar_y + 1.0,
            1.0,
            [255; 3],
        );
    }
    centered(
        &mut buf,
        &dl.status_line(),
        GW as f32 / 2.0,
        lay.status_y,
        1.0,
        [230; 3],
    );
    text(
        &mut buf,
        concat!(
            "McRust ",
            env!("CARGO_PKG_VERSION"),
            " - first-launch setup"
        ),
        4.0,
        lay.footer_y,
        1.0,
        [191; 3],
    );
    let mut ppm = format!("P6\n{W} {H}\n255\n").into_bytes();
    ppm.extend_from_slice(&buf);
    std::fs::write(path, ppm).unwrap();
    println!("fallback frame -> {path}");
}

//! Fix batch I host screenshot draw-data dump: real
//! MenuState/layout/icon-face/option-label code (same
//! state the Android GLES GUI consumes) as JSON prims
//! for tools/i_shots.py. Host render only, NOT a phone
//! screenshot; panorama faces are asset-index objects
//! absent host-side, so i_shots.py substitutes a sky
//! gradient under the exact menu_background tile
//! (stated there and in PORT_STATUS).

use mcrust::net::minecraft::client::gui::components::button::{Button, ButtonKind};
use mcrust::net::minecraft::client::gui::gui_graphics_extractor::{
    icon_faces_for_kind, item_icon_faces,
};
use mcrust::net::minecraft::client::gui::screens::inventory::creative_mode_inventory_screen as creative;
use mcrust::net::minecraft::client::gui::screens::inventory::inventory_screen::tab_icon_kind;
use mcrust::net::minecraft::client::gui::screens::inventory::tooltip::{
    default_tooltip_positioner, tooltip_render_util as tru,
};
use mcrust::net::minecraft::client::gui::screens::level_loading_screen as lls;
use mcrust::net::minecraft::client::gui::screens::worldselection::create_world_screen;
use mcrust::net::minecraft::client::options::OptLabel;
use mcrust::net::minecraft::world::item::creative_mode_tabs::{self, TABS};
use mcrust::net::minecraft::world::item::items;
use mcrust::net::minecraft::world::level::game_type::GameType;
use mcrust::platform::menu::{AppScreen, MenuState};

const GW: i32 = 480;
const GH: i32 = 270;

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .chars()
        .map(|c| {
            if (c as u32) < 0x20 {
                format!("\\u{:04x}", c as u32)
            } else {
                c.to_string()
            }
        })
        .collect()
}

fn faces_json(
    faces: &[mcrust::net::minecraft::client::gui::gui_graphics_extractor::IconFace],
) -> String {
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
    format!("{{\"type\":\"faces\",\"faces\":[{inner}]}}")
}

fn button_json(b: &Button) -> String {
    let (kind, slider, checked) = match b.kind {
        ButtonKind::Normal => ("normal", 0.0, false),
        ButtonKind::IconOnly => ("icon", 0.0, false),
        ButtonKind::Tab { selected } => (if selected { "tab_selected" } else { "tab" }, 0.0, false),
        ButtonKind::TextField => ("text_field", 0.0, false),
        ButtonKind::Slider { fraction } => ("slider", fraction, false),
        ButtonKind::Checkbox { checked } => ("checkbox", 0.0, checked),
    };
    let opt = match &b.opt_label {
        None => "null".to_string(),
        Some(OptLabel::GenericKey(k)) => {
            format!("{{\"kind\":\"generic_key\",\"value\":\"{}\"}}", esc(k))
        }
        Some(OptLabel::GenericLiteral(v)) => {
            format!("{{\"kind\":\"generic_literal\",\"value\":\"{}\"}}", esc(v))
        }
        Some(OptLabel::Percent(p)) => format!("{{\"kind\":\"percent\",\"value\":{p}}}"),
        Some(OptLabel::Pixel(p)) => format!("{{\"kind\":\"pixel\",\"value\":{p}}}"),
        Some(OptLabel::CaptionKey(k)) => {
            format!("{{\"kind\":\"caption_key\",\"value\":\"{}\"}}", esc(k))
        }
        Some(OptLabel::CaptionLiteral(v)) => {
            format!("{{\"kind\":\"caption_literal\",\"value\":\"{}\"}}", esc(v))
        }
    };
    format!(
        "{{\"type\":\"button\",\"x\":{},\"y\":{},\"w\":{},\"h\":{},\"label\":\"{}\",\"label_is_key\":{},\"value_key\":{},\"active\":{},\"kind\":\"{}\",\"icon\":{},\"icon_size\":{},\"hint_key\":{},\"slider\":{},\"checked\":{},\"opt_label\":{},\"sprite\":\"{}\",\"hovered\":{}}}",
        b.widget.x,
        b.widget.y,
        b.widget.width,
        b.widget.height,
        esc(&b.label),
        b.label_is_key,
        b.value_key.map(|k| format!("\"{}\"", esc(k))).unwrap_or_else(|| "null".into()),
        b.widget.active,
        kind,
        b.icon.map(|k| format!("\"{}\"", esc(k))).unwrap_or_else(|| "null".into()),
        b.icon_size,
        b.hint_key.map(|k| format!("\"{}\"", esc(k))).unwrap_or_else(|| "null".into()),
        slider,
        checked,
        opt,
        b.sprite(),
        b.widget.hovered,
    )
}

fn text_json(text: &str, is_key: bool, x: f32, y: f32, color: &str, align: &str) -> String {
    format!(
        "{{\"type\":\"text\",\"text\":\"{}\",\"is_key\":{},\"x\":{},\"y\":{},\"scale\":1,\"color\":\"{}\",\"align\":\"{}\"}}",
        esc(text),
        is_key,
        x,
        y,
        color,
        align
    )
}

fn tex_json(name: &str, x: f32, y: f32, w: f32, h: f32, u1: f32, v1: f32) -> String {
    format!(
        "{{\"type\":\"tex\",\"name\":\"{}\",\"x\":{},\"y\":{},\"w\":{},\"h\":{},\"u0\":0,\"v0\":0,\"u1\":{},\"v1\":{},\"tint\":[1,1,1,1]}}",
        esc(name),
        x,
        y,
        w,
        h,
        u1,
        v1
    )
}

#[allow(clippy::too_many_arguments)]
fn tex_uv_json(
    name: &str,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    u0: f32,
    v0: f32,
    u1: f32,
    v1: f32,
) -> String {
    format!(
        "{{\"type\":\"tex\",\"name\":\"{}\",\"x\":{},\"y\":{},\"w\":{},\"h\":{},\"u0\":{},\"v0\":{},\"u1\":{},\"v1\":{},\"tint\":[1,1,1,1]}}",
        esc(name),
        x,
        y,
        w,
        h,
        u0,
        v0,
        u1,
        v1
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

/// Panorama substitute marker + exact menu tile (host).
fn menu_bg() -> Vec<String> {
    vec![
        rect_json(0.0, 0.0, GW as f32, GH as f32, "#7aa5c4"),
        tex_json(
            "menu_background",
            0.0,
            0.0,
            GW as f32,
            GH as f32,
            GW as f32 / 32.0,
            GH as f32 / 32.0,
        ),
    ]
}

fn main() {
    let mut screens = Vec::new();

    // Creative building tab + Search Items tab tooltip at
    // a cursor over the search tab (OG positioner).
    {
        let mut menu = MenuState::new();
        menu.on_data_ready(1);
        menu.screen = AppScreen::InGame;
        menu.player_game_type = GameType::Creative;
        menu.open_inventory();
        menu.select_creative_tab(creative_mode_tabs::BUILDING_BLOCKS);
        let layout = creative::layout(GW, GH);
        let picker = menu.creative_picker();
        let visible = picker.scroll_to(menu.creative_scroll);
        let mut prims = vec![rect_json(0.0, 0.0, GW as f32, GH as f32, "#101010c0")];
        // Tabs (unselected, background, selected) with
        // isometric tab icon faces.
        let draw_tab = |prims: &mut Vec<String>, i: usize, selected: bool| {
            let (tx, ty, tw, th) = creative::tab_rect(&layout, i);
            prims.push(tex_json(
                &TABS[i].tab_sprite(selected),
                tx as f32,
                ty as f32,
                tw as f32,
                th as f32,
                1.0,
                1.0,
            ));
            let (ix, iy) = creative::tab_icon_pos(&layout, i);
            if let Some(kind) = tab_icon_kind(TABS[i].icon_texture) {
                prims.push(faces_json(&icon_faces_for_kind(
                    Some(kind),
                    ix as f32,
                    iy as f32,
                    16.0,
                )));
            } else {
                prims.push(tex_json(
                    TABS[i].icon_texture,
                    ix as f32,
                    iy as f32,
                    16.0,
                    16.0,
                    1.0,
                    1.0,
                ));
            }
        };
        for i in 0..TABS.len() {
            if i != creative_mode_tabs::BUILDING_BLOCKS {
                draw_tab(&mut prims, i, false);
            }
        }
        prims.push(tex_json(
            TABS[creative_mode_tabs::BUILDING_BLOCKS].background_texture,
            layout.left_pos as f32,
            layout.top_pos as f32,
            195.0,
            136.0,
            195.0 / 256.0,
            136.0 / 256.0,
        ));
        draw_tab(&mut prims, creative_mode_tabs::BUILDING_BLOCKS, true);
        prims.push(text_json(
            TABS[creative_mode_tabs::BUILDING_BLOCKS].display_name_key,
            true,
            (layout.left_pos + 8) as f32,
            (layout.top_pos + 6) as f32,
            "#404040",
            "left",
        ));
        for slot in creative::slots_for_tab(creative_mode_tabs::BUILDING_BLOCKS) {
            let (sx, sy) = creative::slot_pos(slot);
            let stack = match slot {
                creative::CreativeSlot::Picker(index) if index < 45 => visible[index].stack,
                _ => continue,
            };
            if !stack.is_empty() {
                prims.push(faces_json(&item_icon_faces(
                    stack.get_item_id(),
                    (layout.left_pos + sx) as f32,
                    (layout.top_pos + sy) as f32,
                    16.0,
                )));
            }
        }
        // Tooltip: cursor over the search tab (top right),
        // OG DefaultTooltipPositioner + background/frame.
        let (stx, sty, stw, _) = creative::tab_rect(&layout, creative_mode_tabs::SEARCH);
        let cursor = (stx + stw / 2, sty + 16);
        prims.push(format!(
            "{{\"type\":\"tooltip\",\"text_key\":\"{}\",\"cursor\":[{},{}]}}",
            TABS[creative_mode_tabs::SEARCH].display_name_key,
            cursor.0,
            cursor.1
        ));
        let _ = (
            default_tooltip_positioner::position_tooltip,
            tru::BACKGROUND_SPRITE,
        );
        screens.push(screen_json("creative", prims));
    }

    // Video settings (in-world: darkened world substitute
    // + inworld tiles + list background + separators).
    {
        let mut menu = MenuState::new();
        menu.on_data_ready(1);
        menu.screen = AppScreen::VideoSettings;
        menu.cursor = (-100.0, -100.0);
        menu.options_scroll = 150.0;
        let layout = menu.options_list_layout(GW, GH).unwrap();
        let mut prims = vec![
            rect_json(0.0, 0.0, GW as f32, GH as f32, "#4a6a3a"),
            rect_json(0.0, 0.0, GW as f32, GH as f32, "#00000066"),
            tex_json(
                "inworld_menu_background",
                0.0,
                0.0,
                GW as f32,
                GH as f32,
                GW as f32 / 32.0,
                GH as f32 / 32.0,
            ),
        ];
        prims.push(text_json(
            menu.options_title_key().unwrap(),
            true,
            GW as f32 / 2.0,
            12.0,
            "#ffffff",
            "center",
        ));
        prims.push(tex_json(
            "inworld_menu_list_background",
            0.0,
            layout.list_y as f32,
            GW as f32,
            layout.list_height as f32,
            GW as f32 / 32.0,
            layout.list_height as f32 / 32.0,
        ));
        for (key, y, literal) in &layout.headers {
            if *y >= layout.list_y && *y < layout.list_y + layout.list_height {
                prims.push(text_json(
                    key,
                    !literal,
                    GW as f32 / 2.0,
                    *y as f32,
                    "#ffffff",
                    "center",
                ));
            }
        }
        let all_buttons = menu.buttons(GW, GH);
        let list_button_count = all_buttons.len() - 1;
        for b in &all_buttons {
            prims.push(button_json(b));
        }
        prims.push(tex_json(
            "inworld_header_separator",
            0.0,
            (layout.list_y - 2) as f32,
            GW as f32,
            2.0,
            GW as f32 / 32.0,
            1.0,
        ));
        prims.push(tex_json(
            "inworld_footer_separator",
            0.0,
            (layout.list_y + layout.list_height) as f32,
            GW as f32,
            2.0,
            GW as f32 / 32.0,
            1.0,
        ));
        prims.push(format!(
            "{{\"type\":\"clip_note\",\"list_y\":{},\"list_h\":{},\"list_button_count\":{}}}",
            layout.list_y, layout.list_height, list_button_count
        ));
        screens.push(screen_json("video_settings", prims));
    }

    // Options pressed state (Jayson addendum): Video
    // Settings at scroll 0, touch held on the Clouds
    // cycle button (button_highlighted outline) — real
    // on_menu_touch down, so pressed_button wiring is
    // what highlights it.
    {
        let mut menu = MenuState::new();
        menu.on_data_ready(1);
        menu.screen = AppScreen::VideoSettings;
        let layout = menu.options_list_layout(GW, GH).unwrap();
        // Find a visible cycle button in the list and hold it.
        let target = menu
            .buttons(GW, GH)
            .into_iter()
            .find(|b| {
                b.widget.active
                    && matches!(b.kind, ButtonKind::Normal)
                    && b.widget.y >= layout.list_y
                    && b.widget.y + b.widget.height <= layout.list_y + layout.list_height
            })
            .expect("visible cycle button");
        let cx = target.widget.x as f64 + target.widget.width as f64 / 2.0;
        let cy = target.widget.y as f64 + target.widget.height as f64 / 2.0;
        menu.on_menu_touch(0, GW, GH, cx, cy, 0, 0);
        assert_eq!(menu.pressed_button, Some((target.id, target.action_arg)));
        let mut prims = vec![
            rect_json(0.0, 0.0, GW as f32, GH as f32, "#4a6a3a"),
            rect_json(0.0, 0.0, GW as f32, GH as f32, "#00000066"),
            tex_json(
                "inworld_menu_background",
                0.0,
                0.0,
                GW as f32,
                GH as f32,
                GW as f32 / 32.0,
                GH as f32 / 32.0,
            ),
        ];
        prims.push(text_json(
            menu.options_title_key().unwrap(),
            true,
            GW as f32 / 2.0,
            12.0,
            "#ffffff",
            "center",
        ));
        prims.push(tex_json(
            "inworld_menu_list_background",
            0.0,
            layout.list_y as f32,
            GW as f32,
            layout.list_height as f32,
            GW as f32 / 32.0,
            layout.list_height as f32 / 32.0,
        ));
        for (key, y, literal) in &layout.headers {
            if *y >= layout.list_y && *y < layout.list_y + layout.list_height {
                prims.push(text_json(
                    key,
                    !literal,
                    GW as f32 / 2.0,
                    *y as f32,
                    "#ffffff",
                    "center",
                ));
            }
        }
        let all_buttons = menu.buttons(GW, GH);
        let list_button_count = all_buttons.len() - 1;
        for b in &all_buttons {
            prims.push(button_json(b));
        }
        prims.push(tex_json(
            "inworld_header_separator",
            0.0,
            (layout.list_y - 2) as f32,
            GW as f32,
            2.0,
            GW as f32 / 32.0,
            1.0,
        ));
        prims.push(tex_json(
            "inworld_footer_separator",
            0.0,
            (layout.list_y + layout.list_height) as f32,
            GW as f32,
            2.0,
            GW as f32 / 32.0,
            1.0,
        ));
        prims.push(format!(
            "{{\"type\":\"clip_note\",\"list_y\":{},\"list_h\":{},\"list_button_count\":{}}}",
            layout.list_y, layout.list_height, list_button_count
        ));
        screens.push(screen_json("options_pressed", prims));
    }

    // Create world (Game tab).
    {
        let mut menu = MenuState::new();
        menu.on_data_ready(1);
        menu.screen = AppScreen::CreateWorld;
        menu.cursor = (-100.0, -100.0);
        let mut prims = menu_bg();
        prims.push(tex_json(
            "tab_header_background",
            0.0,
            0.0,
            GW as f32,
            24.0,
            GW as f32 / 16.0,
            1.5,
        ));
        // OG height param is the full screen height.
        prims.push(tex_json(
            "menu_background",
            0.0,
            24.0,
            GW as f32,
            GH as f32,
            GW as f32 / 32.0,
            GH as f32 / 32.0,
        ));
        // Header separator segments (MenuTabBar).
        use mcrust::net::minecraft::client::gui::components::tabs::menu_tab_bar;
        let (tab_x, tab_w) = menu_tab_bar::tab_geometry(GW, 3);
        prims.push(tex_json(
            "header_separator",
            0.0,
            22.0,
            tab_x as f32,
            2.0,
            tab_x as f32 / 32.0,
            1.0,
        ));
        let after = tab_x + tab_w * 3;
        // OG MenuTabBar blit width is this.width.
        prims.push(tex_json(
            "header_separator",
            after as f32,
            22.0,
            GW as f32,
            2.0,
            GW as f32 / 32.0,
            1.0,
        ));
        prims.push(tex_json(
            "footer_separator",
            0.0,
            (GH - 35) as f32,
            GW as f32,
            2.0,
            GW as f32 / 32.0,
            1.0,
        ));
        for (key, lx, ly) in create_world_screen::labels(GW, GH, menu.create_tab) {
            prims.push(text_json(
                key, true, lx as f32, ly as f32, "#ffffff", "left",
            ));
        }
        for b in menu.buttons(GW, GH) {
            prims.push(button_json(&b));
        }
        screens.push(screen_json("create_world", prims));
    }

    // Select world (I4 background audit): panorama
    // substitute + menu_background tile, title, list
    // menu_list_background with OG UV origin
    // (u=getRight(), v=getBottom()+scroll), header/footer
    // separators 2px, search + footer buttons. Empty saved
    // list on host, so row-dependent buttons are disabled
    // exactly as OG updateButtonStatus with no selection.
    {
        use mcrust::net::minecraft::client::gui::screens::worldselection::{
            select_world_screen, world_selection_list,
        };
        let mut menu = MenuState::new();
        menu.on_data_ready(1);
        menu.screen = AppScreen::SelectWorld;
        menu.cursor = (-100.0, -100.0);
        let mut prims = menu_bg();
        prims.push(text_json(
            "selectWorld.title",
            true,
            GW as f32 / 2.0,
            select_world_screen::title_y() as f32,
            "#ffffff",
            "center",
        ));
        let (lx, ly, lw, lh) = world_selection_list::list_rect(GW, GH);
        prims.push(tex_uv_json(
            "menu_list_background",
            lx as f32,
            ly as f32,
            lw as f32,
            lh as f32,
            (lx + lw) as f32 / 32.0,
            (ly + lh) as f32 / 32.0,
            (lx + lw + lw) as f32 / 32.0,
            (ly + lh + lh) as f32 / 32.0,
        ));
        prims.push(tex_json(
            "header_separator",
            0.0,
            (ly - 2) as f32,
            GW as f32,
            2.0,
            GW as f32 / 32.0,
            1.0,
        ));
        prims.push(tex_json(
            "footer_separator",
            0.0,
            (ly + lh) as f32,
            GW as f32,
            2.0,
            GW as f32 / 32.0,
            1.0,
        ));
        for b in menu.buttons(GW, GH) {
            prims.push(button_json(&b));
        }
        screens.push(screen_json("select_world", prims));
    }

    // Loading terrain (LevelLoadingScreen, decorating).
    {
        let stage = lls::parse_gen_stage("decorating chunk 30/49");
        let lay = lls::layout(GW, GH, stage, Some(0.79));
        let mut prims = menu_bg();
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
        screens.push(screen_json("loading", prims));
    }

    // Icon zoom sheet: dirt/grass + newly classified items.
    {
        let sheet = [
            (items::GRASS_BLOCK, "grass"),
            (items::DIRT, "dirt"),
            (items::STONE, "stone"),
            (items::COBBLESTONE, "cobble"),
            (items::TERRACOTTA, "terracotta"),
            (items::RED_SANDSTONE, "red sandstone"),
            (items::SPRUCE_LOG, "spruce log"),
            (items::SPRUCE_LEAVES, "spruce leaves"),
            (items::RED_POPLAR_LEAVES, "red poplar"),
            (items::ICE, "ice"),
            (items::SNOW_BLOCK, "snow"),
            (items::SHORT_GRASS, "short grass"),
            (items::POPLAR_SAPLING, "sapling"),
            (items::LEAF_LITTER, "leaf litter"),
            (items::BROWN_MUSHROOM, "mushroom"),
        ];
        let mut prims = vec![rect_json(0.0, 0.0, GW as f32, GH as f32, "#8a8a8a")];
        for (i, (item, label)) in sheet.iter().enumerate() {
            let x = 16.0 + (i % 5) as f32 * 92.0;
            let y = 8.0 + (i / 5) as f32 * 88.0;
            prims.push(faces_json(&item_icon_faces(*item, x, y, 64.0)));
            prims.push(text_json(
                label,
                false,
                x + 32.0,
                y + 66.0,
                "#ffffff",
                "center",
            ));
        }
        screens.push(screen_json("icons", prims));
    }

    println!("{{{}}}", screens.join(","));
}

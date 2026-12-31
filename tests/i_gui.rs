//! Fix batch I stream 1 (GUI exactness) regression tests:
//! creative/inventory/hotbar icon classification for every
//! tab item + tab icon (OG items/*.json models), exact
//! display.gui projection, tooltip positioner/background
//! (DefaultTooltipPositioner/TooltipRenderUtil), option
//! button captions (CycleButton NAME_AND_VALUE), loading
//! screen layout, extraction whitelist for the new GUI
//! textures. OG values traced from the 26.4.1 JAR classes
//! named in each module doc.

use mcrust::net::minecraft::client::gui::gui_graphics_extractor::{
    icon_faces_for_kind, item_icon_faces, SHADE_LEFT, SHADE_RIGHT, SHADE_TOP,
};
use mcrust::net::minecraft::client::gui::screens::inventory::inventory_screen::{
    item_icon, item_icon_kind, tab_icon_kind, ItemIcon,
};
use mcrust::net::minecraft::client::gui::screens::inventory::tooltip::{
    default_tooltip_positioner::position_tooltip, tooltip_render_util,
};
use mcrust::net::minecraft::client::gui::screens::level_loading_screen as lls;
use mcrust::net::minecraft::client::options::{OptLabel, Options};
use mcrust::net::minecraft::world::item::creative_mode_tabs::TABS;
use mcrust::net::minecraft::world::item::items;
use mcrust::platform::client_data::{is_wanted_entry, EXTRACT_VERSION};

#[test]
fn every_creative_tab_item_has_an_icon() {
    // Root cause I-1: 35/49 display items (terracotta,
    // ice, logs/leaves of spruce/poplar, cross plants…)
    // had no classification and drew nothing on device.
    let mut checked = 0;
    for tab in TABS.iter() {
        for &item_id in tab.display_items {
            checked += 1;
            assert!(
                item_icon_kind(item_id).is_some(),
                "tab {} item {item_id} has no icon classification",
                tab.id
            );
            assert!(
                !item_icon_faces(item_id, 0.0, 0.0, 16.0).is_empty(),
                "tab {} item {item_id} produces no icon faces",
                tab.id
            );
            assert!(item_icon(item_id).is_some());
        }
    }
    assert!(checked >= 49, "only {checked} tab items checked");
}

#[test]
fn block_icons_are_isometric_with_og_projection() {
    // Stone/cobble/dirt/grass: 3 faces (left, right, top;
    // grass +2 overlay), exact display.gui silhouette
    // 14.142 wide (x 0.929..15.071) x 15.732 tall
    // (y 0.134..15.866) in a 16 slot, shades 0.8/0.6/1.0.
    for item in [items::STONE, items::COBBLESTONE, items::DIRT] {
        let faces = item_icon_faces(item, 0.0, 0.0, 16.0);
        assert_eq!(faces.len(), 3, "item {item}");
        assert_eq!(faces[0].color, [SHADE_LEFT, SHADE_LEFT, SHADE_LEFT, 1.0]);
        assert_eq!(faces[1].color[0], SHADE_RIGHT);
        assert_eq!(faces[2].color[0], SHADE_TOP);
        let xs: Vec<f32> = faces.iter().flat_map(|f| f.corners.map(|c| c.0)).collect();
        let ys: Vec<f32> = faces.iter().flat_map(|f| f.corners.map(|c| c.1)).collect();
        let (min_x, max_x) = (
            xs.iter().cloned().fold(f32::MAX, f32::min),
            xs.iter().cloned().fold(f32::MIN, f32::max),
        );
        let (min_y, max_y) = (
            ys.iter().cloned().fold(f32::MAX, f32::min),
            ys.iter().cloned().fold(f32::MIN, f32::max),
        );
        assert!((min_x - 0.928_932_2).abs() < 0.001, "{min_x}");
        assert!((max_x - 15.071_068).abs() < 0.001, "{max_x}");
        assert!((min_y - 0.133_974_6).abs() < 0.001, "{min_y}");
        assert!((max_y - 15.866_025).abs() < 0.001, "{max_y}");
    }
    // Grass: side + tinted overlay + tinted top.
    let faces = item_icon_faces(items::GRASS_BLOCK, 0.0, 0.0, 16.0);
    assert_eq!(faces.len(), 5);
    assert_eq!(faces[4].texture, "block/grass_block_top");
    assert!(
        faces[4].color[1] > faces[4].color[0],
        "grass top tinted green"
    );
    // Flat generated items stay flat full-slot.
    let faces = item_icon_faces(items::BUCKET, 2.0, 3.0, 16.0);
    assert_eq!(faces.len(), 1);
    assert_eq!(faces[0].corners[0], (2.0, 3.0, 0.0, 0.0));
    assert_eq!(faces[0].corners[2], (18.0, 19.0, 1.0, 1.0));
    // Short grass flat but grass-tinted (items JSON tint).
    match item_icon_kind(items::SHORT_GRASS) {
        Some(ItemIcon::FlatTinted("block/short_grass", tint)) => {
            assert!(tint[1] > tint[0] && tint[1] > tint[2]);
        }
        other => panic!("short_grass {other:?}"),
    }
    // Spruce leaves constant tint #619961, poplar untinted.
    match item_icon_kind(items::SPRUCE_LEAVES) {
        Some(ItemIcon::Block {
            tint, tint_side, ..
        }) => {
            assert!(tint_side);
            assert!((tint[0] - 0x61 as f32 / 255.0).abs() < 0.001);
            assert!((tint[1] - 0x99 as f32 / 255.0).abs() < 0.001);
        }
        other => panic!("spruce_leaves {other:?}"),
    }
    // Red sandstone cube_bottom_top, snow_block block/snow.
    assert!(matches!(
        item_icon_kind(items::RED_SANDSTONE),
        Some(ItemIcon::Block {
            top: "block/red_sandstone_top",
            side: "block/red_sandstone",
            ..
        })
    ));
    assert!(matches!(
        item_icon_kind(items::SNOW_BLOCK),
        Some(ItemIcon::Block {
            top: "block/snow",
            side: "block/snow",
            ..
        })
    ));
}

#[test]
fn tab_block_icons_are_isometric_not_flat() {
    // ItemTabButton draws the icon item model: bricks,
    // cyan wool, grass, bookshelf, command block.
    for tex in [
        "block/bricks",
        "block/cyan_wool",
        "block/grass_block_side",
        "block/bookshelf",
        "block/command_block_front",
    ] {
        let faces = icon_faces_for_kind(tab_icon_kind(tex), 0.0, 0.0, 16.0);
        assert!(faces.len() >= 3, "{tex} faces {}", faces.len());
    }
    // Bookshelf top is oak_planks (cube_column end).
    let faces = icon_faces_for_kind(tab_icon_kind("block/bookshelf"), 0.0, 0.0, 16.0);
    assert_eq!(faces.last().unwrap().texture, "block/oak_planks");
    // Command block right face is the front texture.
    let faces = icon_faces_for_kind(tab_icon_kind("block/command_block_front"), 0.0, 0.0, 16.0);
    assert!(faces
        .iter()
        .any(|f| f.texture == "block/command_block_front"));
    assert!(faces
        .iter()
        .any(|f| f.texture == "block/command_block_side"));
}

#[test]
fn tooltip_follows_cursor_with_og_clamp() {
    // DefaultTooltipPositioner: cursor + (12,-12).
    assert_eq!(position_tooltip(480, 270, 100, 100, 60, 9), (112, 88));
    // Right edge: flip to max(x - 24 - w, 4) — the Search
    // Items tab at top-right no longer floats there.
    assert_eq!(position_tooltip(480, 270, 460, 20, 70, 9), (378, 8));
    assert_eq!(position_tooltip(200, 270, 195, 20, 190, 9), (4, 8));
    // Bottom: y = screenHeight - (h + 3).
    assert_eq!(position_tooltip(480, 270, 100, 280, 60, 9), (112, 258));
    // TooltipRenderUtil background rect.
    assert_eq!(
        tooltip_render_util::background_rect(112, 88, 60, 9),
        (100, 76, 84, 33)
    );
    assert_eq!(tooltip_render_util::BACKGROUND_SPRITE, "tooltip/background");
    assert_eq!(tooltip_render_util::FRAME_SPRITE, "tooltip/frame");
}

#[test]
fn option_cycle_buttons_carry_caption() {
    // Root cause I-5: enum options rendered value-only
    // ("Threaded", "Fancy", "All", "None"). OG CycleButton
    // NAME_AND_VALUE prepends the caption for every cycle
    // option; only the two self-named sliders
    // (chatDelay/chunkFade) are caption-only.
    let options = Options::new();
    for (id, caption_key, value_key) in [
        (
            "prioritizeChunkUpdates",
            "options.prioritizeChunkUpdates",
            "options.prioritizeChunkUpdates.none",
        ),
        (
            "cloudStatus",
            "options.renderClouds",
            "options.clouds.fancy",
        ),
        ("particles", "options.particles", "options.particles.all"),
        (
            "textureFiltering",
            "options.textureFiltering",
            "options.textureFiltering.none",
        ),
        ("guiScale", "options.guiScale", "options.guiScale.auto"),
        (
            "attackIndicator",
            "options.attackIndicator",
            "options.attack.crosshair",
        ),
        (
            "inactivityFpsLimit",
            "options.inactivityFpsLimit",
            "options.inactivityFpsLimit.afk",
        ),
        (
            "preferredGraphicsBackend",
            "options.graphicsApi",
            "options.graphicsApi.default",
        ),
    ] {
        let (caption, label) = options.label(id);
        assert_eq!(caption, caption_key, "{id}");
        assert_eq!(
            label,
            OptLabel::GenericKey(value_key),
            "{id} must render \"caption: value\""
        );
    }
    // Self-named sliders stay caption-only (lang embeds name).
    let (_, label) = options.label("chunkSectionFadeInTime");
    assert!(matches!(label, OptLabel::CaptionLiteral(_)), "{label:?}");
    let (_, label) = options.label("chatDelay");
    assert_eq!(label, OptLabel::CaptionKey("options.chat.delay_none"));
    // Bool cycle already generic.
    let (_, label) = options.label("ambientOcclusion");
    assert_eq!(label, OptLabel::GenericKey("options.on"));
}

#[test]
fn loading_screen_layout_og() {
    // LevelLoadingScreen: 2px cells, textTop =
    // yCenter - radius*2 - 27, bar 200x2 at textTop+12,
    // no percent text in OG (renderer-side, stated).
    let stage = lls::parse_gen_stage("decorating chunk 30/49");
    let lay = lls::layout(480, 270, stage, Some(0.5));
    assert_eq!(lay.cells.len(), 49);
    assert_eq!(lay.text_top, 135 - 6 - 27);
    let (bx, by, bw, bh, fill) = lay.bar.unwrap();
    assert_eq!(
        (bx, by, bw, bh, fill),
        (140, lay.text_top + 12, 200, 2, 100)
    );
}

#[test]
fn i_gui_textures_whitelisted_and_version_bumped() {
    const { assert!(EXTRACT_VERSION >= 17) };
    for path in [
        "assets/minecraft/textures/gui/sprites/tooltip/background.png",
        "assets/minecraft/textures/gui/sprites/tooltip/frame.png",
        "assets/minecraft/textures/gui/inworld_menu_list_background.png",
        "assets/minecraft/textures/gui/inworld_header_separator.png",
        "assets/minecraft/textures/gui/inworld_footer_separator.png",
        "assets/minecraft/textures/item/leaf_litter.png",
        "assets/minecraft/textures/block/command_block_side.png",
        "assets/minecraft/textures/block/terracotta.png",
        "assets/minecraft/textures/block/spruce_leaves.png",
        "assets/minecraft/textures/block/short_grass.png",
    ] {
        assert!(is_wanted_entry(path), "{path} not whitelisted");
    }
}

#[test]
fn button_hover_press_outline_states() {
    // Jayson addendum: OG outline while selecting/holding.
    // Root cause: widget.hovered was never set, so the
    // *_highlighted sprites (white outline) never drew.
    use mcrust::net::minecraft::client::gui::components::button::Button;
    use mcrust::platform::menu::MenuState;

    // Sprite selection per kind (AbstractButton /
    // AbstractSliderButton / Checkbox / MenuTabButton).
    let mut b = Button::new("x", 0, 0, 200, 20, "gui.done");
    assert_eq!(b.sprite(), "widget/button");
    b.widget.hovered = true;
    assert_eq!(b.sprite(), "widget/button_highlighted");
    b.widget.active = false;
    assert_eq!(b.sprite(), "widget/button_disabled");
    let mut s = Button::new("s", 0, 0, 150, 20, "options.fov").slider(0.5);
    s.widget.hovered = true;
    assert_eq!(s.sprite(), "widget/slider_highlighted");
    let mut c = Button::new("c", 0, 0, 150, 20, "options.autoJump").checkbox(true);
    c.widget.hovered = true;
    assert_eq!(c.sprite(), "widget/checkbox_selected_highlighted");
    let mut c2 = Button::new("c", 0, 0, 150, 20, "options.autoJump").checkbox(false);
    c2.widget.hovered = true;
    assert_eq!(c2.sprite(), "widget/checkbox_highlighted");
    let mut t = Button::tab("t", 0, 0, 100, 24, "createWorld.tab.game", true);
    t.widget.hovered = true;
    assert_eq!(t.sprite(), "widget/tab_selected_highlighted");

    // Layout wiring: cursor over a title button highlights
    // it; touch-down presses (highlight held even if the
    // cursor moves off), release clears the press.
    let mut menu = MenuState::new();
    menu.on_data_ready(10); // Loading -> Title
    menu.cursor = (-100.0, -100.0);
    let buttons = menu.buttons(480, 270);
    let target = buttons
        .iter()
        .find(|b| b.widget.active && b.widget.width >= 100)
        .expect("title has an active wide button")
        .clone();
    assert!(!target.widget.hovered);
    let cx = target.widget.x as f64 + target.widget.width as f64 / 2.0;
    let cy = target.widget.y as f64 + target.widget.height as f64 / 2.0;
    menu.cursor = (cx, cy);
    let hovered = menu
        .buttons(480, 270)
        .into_iter()
        .find(|b| b.id == target.id && b.action_arg == target.action_arg)
        .unwrap();
    assert!(hovered.widget.hovered);
    assert_eq!(hovered.sprite(), "widget/button_highlighted");

    menu.on_menu_touch(0, 480, 270, cx, cy, 0, 0);
    assert_eq!(menu.pressed_button, Some((target.id, target.action_arg)));
    menu.cursor = (-100.0, -100.0); // finger slid off, still held
    let held = menu
        .buttons(480, 270)
        .into_iter()
        .find(|b| b.id == target.id && b.action_arg == target.action_arg)
        .unwrap();
    assert!(held.widget.hovered, "held press keeps outline");
    menu.on_menu_touch(1, 480, 270, -100.0, -100.0, 0, 0);
    assert_eq!(menu.pressed_button, None);
}

#[test]
fn chest_tab_icon_is_isometric_special_model_not_flat_crop() {
    // Jayson 0.17 follow-up: inventory tab chest was a
    // flat front crop. OG items/chest.json is a special
    // entity model, template_chest gui [30,45,0] 0.625.
    assert_eq!(tab_icon_kind("entity/chest/normal"), Some(ItemIcon::Chest));
    let faces = icon_faces_for_kind(tab_icon_kind("entity/chest/normal"), 0.0, 0.0, 16.0);
    // bottom west/south, lid west/south/top, lock
    // west/south/top.
    assert_eq!(faces.len(), 8);
    assert!(faces.iter().all(|f| f.texture == "entity/chest/normal"));
    // Isometric silhouette inside the slot, wider than
    // tall-ish, lock south face UV (5,1,2,4)/64 present.
    let (mut min_x, mut max_x, mut min_y, mut max_y) = (99.0f32, -99.0f32, 99.0f32, -99.0f32);
    for f in &faces {
        for c in f.corners {
            min_x = min_x.min(c.0);
            max_x = max_x.max(c.0);
            min_y = min_y.min(c.1);
            max_y = max_y.max(c.1);
        }
    }
    assert!(
        min_x > 0.0 && max_x < 16.0 && min_y > 0.0 && max_y < 16.0,
        "chest silhouette {min_x}..{max_x} x {min_y}..{max_y}"
    );
    assert!(max_x - min_x > 10.0, "chest width {}", max_x - min_x);
    assert!(
        faces
            .iter()
            .any(|f| (f.corners[0].2 - 5.0 / 64.0).abs() < 1e-6
                && (f.corners[0].3 - 1.0 / 64.0).abs() < 1e-6),
        "lock face present"
    );
    // Lid top UV (14,0,14,14)/64.
    assert!(
        faces
            .iter()
            .any(|f| (f.corners[0].2 - 14.0 / 64.0).abs() < 1e-6 && f.corners[0].3 == 0.0),
        "lid top present"
    );
}

#[test]
fn command_block_icon_uses_one_animation_frame_not_squished_strip() {
    // command_block_front/side are 16x64 animated
    // strips (frametime 10); model UV addresses one
    // 16x16 frame. Faces: east(side)=left shade 0.8,
    // north(front)=right shade 0.6, up(side)=top.
    let faces = icon_faces_for_kind(tab_icon_kind("block/command_block_front"), 0.0, 0.0, 16.0);
    assert_eq!(faces.len(), 3);
    assert_eq!(faces[0].texture, "block/command_block_side");
    assert_eq!(faces[0].color[0], SHADE_LEFT);
    assert_eq!(faces[1].texture, "block/command_block_front");
    assert_eq!(faces[1].color[0], SHADE_RIGHT);
    assert_eq!(faces[2].texture, "block/command_block_side");
    assert_eq!(faces[2].color[0], SHADE_TOP);
    for f in &faces {
        for c in f.corners {
            assert!(c.3 <= 0.25 + 1e-6, "v {} squishes strip", c.3);
        }
    }
}

#[test]
fn all_fourteen_tab_icons_classified() {
    // Audit vs OG items/*.json: 5 block models + chest
    // special classified isometric; 8 generated flat
    // sprites (oak_sign/redstone/compass_16/pickaxe/
    // sword/apple/ingot/spawn_egg) draw via sprite path.
    let mut isometric = 0;
    for tab in TABS.iter() {
        if tab_icon_kind(tab.icon_texture).is_some() {
            isometric += 1;
            assert!(
                !icon_faces_for_kind(tab_icon_kind(tab.icon_texture), 0.0, 0.0, 16.0).is_empty(),
                "tab {} icon faces",
                tab.id
            );
        }
    }
    assert_eq!(isometric, 6, "bricks/wool/grass/bookshelf/command/chest");
    assert_eq!(TABS.len(), 14);
}

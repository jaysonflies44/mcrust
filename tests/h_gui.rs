//! H GUI fix regression tests: LevelLoadingScreen layout,
//! menu-background tiling, HUD count/XP/hearts geometry,
//! LogoRenderer rects, FaviconTexture icon pipeline, item
//! icon faces (device render state), painter-order contract
//! inputs. OG values traced from the 26.4.1 JAR classes
//! named in each module doc.

use mcrust::net::minecraft::client::gui::components::logo_renderer;
use mcrust::net::minecraft::client::gui::contextualbar::{contextual_bar, experience_bar};
use mcrust::net::minecraft::client::gui::gui_graphics_extractor::item_icon_faces;
use mcrust::net::minecraft::client::gui::hud::{self, Hud, PlayerHealthState};
use mcrust::net::minecraft::client::gui::screens::favicon_texture;
use mcrust::net::minecraft::client::gui::screens::level_loading_screen as lls;
use mcrust::net::minecraft::client::gui::screens::screen;
use mcrust::net::minecraft::world::item::items;
use mcrust::platform::png::{decode_png, encode_png_rgba};

#[test]
fn menu_background_tiles_every_32_gui_units() {
    // Screen.extractMenuBackgroundTexture blit 32x32.
    assert_eq!(screen::tile_uv(480.0, 270.0, 32.0), (15.0, 8.4375));
    assert_eq!(screen::MENU_BACKGROUND_TILE, 32);
    // Every UV>1 draw must upload REPEAT (stripes root cause:
    // block/dirt + separators were CLAMP_TO_EDGE).
    for name in [
        "block/dirt",
        "menu_background",
        "inworld_menu_background",
        "menu_list_background",
        "header_separator",
        "footer_separator",
        "tab_header_background",
    ] {
        assert!(screen::texture_tiles(name), "{name} must tile");
    }
    assert!(!screen::texture_tiles("widget/button"));
    assert!(!screen::texture_tiles("font"));
}

#[test]
fn level_loading_layout_matches_og() {
    // Decorating 30/49 -> radius 3, grid 7x7 of 2px cells
    // centred, textTop = 135 - 6 - 27, bar 200x2 green fill.
    let stage = lls::parse_gen_stage("decorating chunk 30/49");
    assert_eq!(
        stage,
        lls::GenStage::Decorating {
            done: 30,
            total: 49
        }
    );
    let lay = lls::layout(480, 270, stage, Some(0.79));
    assert_eq!(lay.text_top, 135 - 3 * 2 - 27);
    assert_eq!(lay.cells.len(), 49);
    assert_eq!((lay.cells[0].x, lay.cells[0].y), (240 - 7, 135 - 7));
    // First 30 FEATURES green, rest TERRAIN (real counts).
    let features = lay
        .cells
        .iter()
        .filter(|c| c.status == lls::ChunkStatus::Features)
        .count();
    assert_eq!(features, 30);
    assert_eq!(lls::ChunkStatus::Features.color_rgb(), 2213376);
    assert_eq!(lls::ChunkStatus::Empty.color_rgb(), 5526612);
    assert_eq!(lls::ChunkStatus::Full.color_rgb(), 16777215);
    let (bx, by, bw, bh, fill) = lay.bar.unwrap();
    assert_eq!((bx, by, bw, bh), (140, lay.text_top + 12, 200, 2));
    assert_eq!(fill, 158); // round(0.79*200)
                           // No status view: textTop = centre-50, no cells.
    let lay = lls::layout(480, 270, lls::GenStage::Preparing, None);
    assert_eq!(lay.text_top, 85);
    assert!(lay.cells.is_empty() && lay.bar.is_none());
    // Terrain stage: done cells TERRAIN, rest EMPTY.
    let lay = lls::layout(
        480,
        270,
        lls::parse_gen_stage("generating terrain chunk 10/49"),
        Some(0.14),
    );
    assert_eq!(
        lay.cells
            .iter()
            .filter(|c| c.status == lls::ChunkStatus::Terrain)
            .count(),
        10
    );
    assert_eq!(
        lls::parse_gen_stage("lighting 49 chunks"),
        lls::GenStage::Lighting { total: 49 }
    );
    assert_eq!(lls::radius_for_total(49), Some(3));
    assert_eq!(lls::radius_for_total(50), None);
}

#[test]
fn hud_geometry_matches_og() {
    // Hotbar 182x22 at height-22, selection 24x23.
    assert_eq!(hud::hotbar_rect(480, 270), (149, 248, 182, 22));
    assert_eq!(hud::selection_rect(480, 270, 0), (148, 247, 24, 23));
    assert_eq!(hud::slot_item_pos(480, 270, 0), (152, 251));
    // Count: x+19-2-width, y+9 (itemDecorations), glyph
    // bottom y+17 inside hotbar (270-2), not clipped.
    let (cx, cy) = hud::count_text_pos(152, 251, 11);
    assert_eq!((cx, cy), (158, 260));
    assert!(cy + 8 <= 270);
    // XP bar 182x5, top height-29 (above hotbar), OG crop
    // width (int)(progress*183).
    let (bg, prog) = experience_bar::layout(480, 270, 0.6, 100).unwrap();
    assert_eq!(bg, (149, 241, 182, 5));
    assert_eq!(prog.unwrap().2, 109);
    assert_eq!(contextual_bar::WIDTH, 182);
    assert_eq!(contextual_bar::HEIGHT, 5);
    // Hearts: 10 containers 9px every 8 from width/2-91 at
    // height-39; food right-aligned ending width/2+91.
    let hud = Hud::new();
    let state = PlayerHealthState {
        health: 20.0,
        max_health: 20.0,
        absorption: 0.0,
        armor: 0,
        food_level: 20,
        saturation_level: 5.0,
        air_supply: 300,
        max_air_supply: 300,
        eye_in_water: false,
        hardcore: false,
        has_hunger_effect: false,
    };
    let icons = hud.player_health_icons(480, 270, &state);
    let hearts: Vec<_> = icons
        .iter()
        .filter(|i| i.sprite.contains("heart"))
        .collect();
    assert_eq!(hearts.iter().map(|i| i.x).min(), Some(149));
    assert_eq!(hearts.iter().map(|i| i.x).max(), Some(149 + 9 * 8));
    assert!(hearts.iter().all(|i| i.y == 231));
    let food: Vec<_> = icons.iter().filter(|i| i.sprite.contains("food")).collect();
    assert_eq!(food.iter().map(|i| i.x + 9).max(), Some(331));
    assert!(food.iter().all(|i| i.y == 231));
}

#[test]
fn logo_renderer_rects_match_og() {
    assert_eq!(
        logo_renderer::logo_rect(480),
        (112, 30, 256, 44, 1.0, 44.0 / 64.0)
    );
    assert_eq!(
        logo_renderer::edition_rect(480),
        (176, 67, 128, 14, 1.0, 14.0 / 16.0)
    );
}

#[test]
fn world_icon_pipeline_round_trip() {
    assert!(favicon_texture::is_valid_icon_size(64, 64));
    assert!(!favicon_texture::is_valid_icon_size(32, 32));
    assert_eq!(favicon_texture::MISSING_TEXTURE, "misc/unknown_server");
    // Synthetic frame -> centre-crop/downscale -> PNG ->
    // decode: exact round-trip, 64x64.
    let (fw, fh) = (320u32, 180u32);
    let mut frame = vec![0u8; (fw * fh * 4) as usize];
    for y in 0..fh {
        for x in 0..fw {
            let i = ((y * fw + x) * 4) as usize;
            frame[i] = (x % 256) as u8;
            frame[i + 1] = (y % 256) as u8;
            frame[i + 2] = 128;
            frame[i + 3] = 255;
        }
    }
    let icon = favicon_texture::to_icon_rgba(&frame, fw, fh).unwrap();
    assert_eq!(icon.len(), 64 * 64 * 4);
    let png = encode_png_rgba(64, 64, &icon).unwrap();
    let back = decode_png(&png).unwrap();
    assert_eq!((back.width, back.height), (64, 64));
    assert_eq!(back.rgba, icon);
    // File write/load round-trip (select-world path).
    let dir = std::env::temp_dir().join("mcrust-h-gui-icon-test");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("icon.png"), &png).unwrap();
    let loaded = decode_png(&std::fs::read(dir.join("icon.png")).unwrap()).unwrap();
    assert_eq!(loaded.rgba, icon);
}

#[test]
fn item_icon_faces_isometric_block_flat_item() {
    // Grass: side, side, overlay, overlay, top; shades
    // 0.8 / 0.6 / 1.0; silhouette inside the 16px slot.
    let faces = item_icon_faces(items::GRASS_BLOCK, 100.0, 50.0, 16.0);
    assert_eq!(faces.len(), 5);
    assert_eq!(faces[4].texture, "block/grass_block_top");
    assert!((faces[0].color[0] - 0.8).abs() < 0.001);
    assert!((faces[1].color[0] - 0.6).abs() < 0.001);
    for face in &faces {
        for (x, y, _, _) in face.corners {
            assert!((100.0..=116.0).contains(&x), "x {x}");
            assert!((50.0..=66.0).contains(&y), "y {y}");
        }
    }
    // Top diamond apex centred, sides reach near slot bottom:
    // not a flat top-down square.
    let top = faces[4].corners;
    assert!((top[0].0 - 108.0).abs() < 0.01 && top[0].1 < 51.0);
    assert!(faces[0].corners[2].1 > 65.0);
    // Dirt: 3 faces same texture; bucket: 1 flat face.
    assert_eq!(item_icon_faces(items::DIRT, 0.0, 0.0, 16.0).len(), 3);
    let bucket = item_icon_faces(items::BUCKET, 0.0, 0.0, 16.0);
    assert_eq!(bucket.len(), 1);
    assert_eq!(bucket[0].texture, "item/bucket");
    // Obsidian classified (texture now loaded on device).
    assert_eq!(item_icon_faces(items::OBSIDIAN, 0.0, 0.0, 16.0).len(), 3);
}

#[test]
fn portrait_follow_mouse_and_live_state() {
    use mcrust::net::minecraft::client::gui::screens::social::entity_portrait_widget as epw;
    use mcrust::net::minecraft::client::renderer::entity::player::avatar_renderer::AvatarRenderer;
    // Inventory portrait rect (left+26, top+8)-(left+75, top+78)
    // at 480x270: left=152, top=52.
    let rect = (178, 60, 227, 130);
    let follow = epw::follow_mouse(rect, 202.5, 75.0, 30.0, 0.0625);
    // Cursor at centreX -> xAngle 0, bodyRot 180 (facing viewer).
    assert!(follow.x_angle.abs() < 0.001);
    assert!((follow.body_rot_deg - 180.0).abs() < 0.01);
    // Cursor right of centre -> head/body turn toward it
    // (xAngle negative, bodyRot < 180 per OG formula).
    let right = epw::follow_mouse(rect, 400.0, 75.0, 30.0, 0.0625);
    assert!(right.x_angle < 0.0 && right.body_rot_deg < 180.0);
    let left = epw::follow_mouse(rect, 0.0, 75.0, 30.0, 0.0625);
    assert!(left.x_angle > 0.0 && left.body_rot_deg > 180.0);
    // Cursor below centreY -> xRot positive (look down).
    let below = epw::follow_mouse(rect, 202.5, 250.0, 30.0, 0.0625);
    assert!(below.x_rot_deg > 0.0);
    // Live state passes through (walk/swing/sneak/swim/hurt).
    let live = epw::LiveState {
        walk_pos: 3.0,
        walk_speed: 0.8,
        crouching: true,
        age_in_ticks: 100.0,
        swing_animation: 0.5,
        swing_left_arm: false,
        main_hand_empty: false,
        off_hand_empty: true,
        spectator: false,
        model_parts: [true; 7],
        swim_amount: 0.0,
        in_water: false,
        visually_swimming: false,
        death_time: 0.0,
        has_red_overlay: true,
    };
    let state = epw::portrait_state(&follow, &live);
    assert_eq!(state.walk_pos, 3.0);
    assert!(state.crouching && state.has_red_overlay);
    // Actual 3D model quads project inside/near the rect,
    // many faces (not a flat sprite), hurt overlay folded.
    let mut avatar = AvatarRenderer::new(false);
    let mut quads = Vec::new();
    avatar.render_quads(&state, [0.0, 1.0], &mut quads);
    assert!(quads.len() > 30, "model quads {}", quads.len());
    let faces = epw::project_quads(&quads, rect, 30.0, &follow);
    assert_eq!(faces.len(), quads.len());
    let xs: Vec<f32> = faces.iter().flat_map(|f| f.corners.map(|c| c.0)).collect();
    let ys: Vec<f32> = faces.iter().flat_map(|f| f.corners.map(|c| c.1)).collect();
    let (xmin, xmax) = (
        xs.iter().cloned().fold(f32::MAX, f32::min),
        xs.iter().cloned().fold(f32::MIN, f32::max),
    );
    let (ymin, ymax) = (
        ys.iter().cloned().fold(f32::MAX, f32::min),
        ys.iter().cloned().fold(f32::MIN, f32::max),
    );
    assert!(
        xmax - xmin > 15.0 && ymax - ymin > 35.0,
        "model extent {xmin}..{xmax} {ymin}..{ymax}"
    );
    assert!(
        faces.iter().any(|f| f.color[0] > f.color[1] + 0.2),
        "hurt red overlay"
    );
}

#[test]
fn icon_see_through_faces() {
    // Leaves/glass: far inner faces + visible faces + top.
    assert_eq!(item_icon_faces(items::OAK_LEAVES, 0.0, 0.0, 16.0).len(), 5);
    assert_eq!(item_icon_faces(items::GLASS, 0.0, 0.0, 16.0).len(), 5);
    // Log end grain on top, bark on sides.
    let log = item_icon_faces(items::OAK_LOG, 0.0, 0.0, 16.0);
    assert_eq!(log.last().unwrap().texture, "block/oak_log_top");
    assert_eq!(log[0].texture, "block/oak_log");
}

#[test]
fn slot_highlight_is_back_front_sprites_not_white_fill() {
    use mcrust::net::minecraft::client::gui::components::inventory::slot_widget;
    // OG SlotWidget.extractSlotHighlight: 24x24 sprites
    // at widget-3 (item-4); 0x80FFFFFF is quick-craft.
    assert_eq!(
        slot_widget::SLOT_HIGHLIGHT_BACK_SPRITE,
        "container/slot_highlight_back"
    );
    assert_eq!(
        slot_widget::SLOT_HIGHLIGHT_FRONT_SPRITE,
        "container/slot_highlight_front"
    );
    assert_eq!(slot_widget::HIGHLIGHT_SIZE, 24);
    assert_eq!(slot_widget::QUICK_CRAFT_TINT_COLOR, -2130706433);
    assert_eq!(slot_widget::highlight_pos(152, 52, 8, 142), (156, 190));
    assert_eq!(slot_widget::item_pos(152, 52, 8, 142), (160, 194));
}

#[test]
fn portrait_held_item_renders_in_hand() {
    use mcrust::net::minecraft::client::gui::screens::social::entity_portrait_widget as epw;
    use mcrust::net::minecraft::client::renderer::entity::player::avatar_renderer::AvatarRenderer;
    // Idle portrait (standing, no swing) holding grass:
    // OG ItemInHandLayer draws the block in the hand.
    let rect = (178, 60, 227, 130);
    let follow = epw::follow_mouse(rect, 202.5, 115.0, 30.0, 0.0625);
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
    let held = epw::held_item_quads(&mut avatar.model, &entity_pose, items::GRASS_BLOCK, false);
    // Cube: 5 side/bottom faces + 4 overlay + top.
    assert_eq!(held.len(), 10);
    assert!(held.iter().any(|q| q.texture == "block/grass_block_top"));
    assert!(held
        .iter()
        .any(|q| q.texture == "block/grass_block_side_overlay"));
    // Held cube sits at hand height (entity space y
    // roughly 0.4..1.3), not at the feet or head.
    let ys: Vec<f32> = held
        .iter()
        .flat_map(|q| q.vertices.map(|v| v.pos[1]))
        .collect();
    let (ymin, ymax) = (
        ys.iter().cloned().fold(f32::MAX, f32::min),
        ys.iter().cloned().fold(f32::MIN, f32::max),
    );
    assert!(
        ymin > 0.2 && ymax < 1.5,
        "held cube y extent {ymin}..{ymax}"
    );
    // Flat bucket + unclassified item.
    assert_eq!(
        epw::held_item_quads(&mut avatar.model, &entity_pose, items::BUCKET, true).len(),
        2
    );
    assert!(epw::held_item_quads(&mut avatar.model, &entity_pose, -1, false).is_empty());
}

//! G4 survival inventory + pause exact-OG tests.
//! Transcription-derived from decompiled OG 26.4.1
//! (tools/evidence_g4.py), not a Java oracle.

use mcrust::net::minecraft::client::gui::screens::inventory::{
    abstract_container_screen, inventory_screen,
};
use mcrust::net::minecraft::client::gui::screens::pause_screen;
use mcrust::net::minecraft::world::entity::entity::CollisionWorld;
use mcrust::net::minecraft::world::entity::item::item_entity::ItemEntity;
use mcrust::net::minecraft::world::entity::player::inventory::Inventory;
use mcrust::net::minecraft::world::inventory::container_input::ContainerInput;
use mcrust::net::minecraft::world::inventory::inventory_menu::InventoryMenu;
use mcrust::net::minecraft::world::item::item_stack::ItemStack;
use mcrust::net::minecraft::world::item::items;
use mcrust::net::minecraft::world::phys::vec3::Vec3;
use mcrust::platform::menu::{AppScreen, MenuState};

fn stack(item: i32, count: i32) -> ItemStack {
    ItemStack::new(item, count)
}

#[test]
fn inventory_layout_exact_176x166_slots() {
    let layout = inventory_screen::layout(480, 270);
    assert_eq!(layout.image_width, 176);
    assert_eq!(layout.image_height, 166);
    assert_eq!((layout.left_pos, layout.top_pos), (152, 52));
    assert_eq!(layout.title_label_x, 97);
    assert_eq!(layout.title_label_y, 6);
    assert_eq!(
        abstract_container_screen::ContainerLayout::new(480, 270).inventory_label_y,
        72
    );
    let menu = InventoryMenu::new();
    assert_eq!(menu.slots.len(), 46);
    // result, crafting, armor, extended, hotbar, offhand
    assert_eq!((menu.slots[0].x, menu.slots[0].y), (154, 28));
    assert_eq!((menu.slots[1].x, menu.slots[1].y), (98, 18));
    assert_eq!((menu.slots[4].x, menu.slots[4].y), (116, 36));
    assert_eq!(
        (
            menu.slots[5].x,
            menu.slots[5].y,
            menu.slots[5].container_slot
        ),
        (8, 8, 39)
    );
    assert_eq!(
        (
            menu.slots[8].x,
            menu.slots[8].y,
            menu.slots[8].container_slot
        ),
        (8, 62, 36)
    );
    assert_eq!(
        (
            menu.slots[9].x,
            menu.slots[9].y,
            menu.slots[9].container_slot
        ),
        (8, 84, 9)
    );
    assert_eq!(
        (
            menu.slots[35].x,
            menu.slots[35].y,
            menu.slots[35].container_slot
        ),
        (152, 120, 35)
    );
    assert_eq!(
        (
            menu.slots[36].x,
            menu.slots[36].y,
            menu.slots[36].container_slot
        ),
        (8, 142, 0)
    );
    assert_eq!(
        (
            menu.slots[44].x,
            menu.slots[44].y,
            menu.slots[44].container_slot
        ),
        (152, 142, 8)
    );
    assert_eq!(
        (
            menu.slots[45].x,
            menu.slots[45].y,
            menu.slots[45].container_slot
        ),
        (77, 62, 40)
    );
    assert_eq!(
        inventory_screen::recipe_button_rect(480, 270),
        (256, 113, 20, 18)
    );
    assert_eq!(
        inventory_screen::portrait_rect(480, 270),
        (178, 60, 227, 130)
    );
}

#[test]
fn pickup_place_swap_merge_split() {
    let mut inv = Inventory::new();
    inv.set_item(0, stack(items::DIRT, 64));
    inv.set_item(1, stack(items::STONE, 10));
    let mut menu = InventoryMenu::new();
    // Pick up hotbar 0 (menu 36) all.
    menu.clicked(&mut inv, 36, 0, ContainerInput::Pickup);
    assert_eq!(menu.get_carried().get_count(), 64);
    assert!(inv.get_item(0).is_empty());
    // Place into extended slot menu 9 (inv 9).
    menu.clicked(&mut inv, 9, 0, ContainerInput::Pickup);
    assert_eq!(inv.get_item(9).get_count(), 64);
    assert!(menu.get_carried().is_empty());
    // Secondary pickup splits ceil half: 10 -> 5.
    menu.clicked(&mut inv, 37, 1, ContainerInput::Pickup);
    assert_eq!(menu.get_carried().get_count(), 5);
    assert_eq!(inv.get_item(1).get_count(), 5);
    // Place one back.
    menu.clicked(&mut inv, 37, 1, ContainerInput::Pickup);
    assert_eq!(menu.get_carried().get_count(), 4);
    assert_eq!(inv.get_item(1).get_count(), 6);
    // Swap carried stone with dirt stack.
    menu.clicked(&mut inv, 9, 0, ContainerInput::Pickup);
    assert_eq!(menu.get_carried().get_item_id(), items::DIRT);
    assert_eq!(inv.get_item(9).get_item_id(), items::STONE);
    assert_eq!(inv.get_item(9).get_count(), 4);
    // Merge dirt into dirt: pick second dirt, merge cap.
    inv.set_item(2, stack(items::DIRT, 60));
    menu.clicked(&mut inv, 38, 0, ContainerInput::Pickup);
    // Same-item merge fills slot to 64, carried 60.
    assert_eq!(inv.get_item(2).get_count(), 64);
    assert_eq!(menu.get_carried().get_count(), 60);
}

#[test]
fn armor_and_result_refuse_placement_crafting_movable() {
    let mut inv = Inventory::new();
    inv.set_item(0, stack(items::OAK_PLANKS, 64));
    let mut menu = InventoryMenu::new();
    menu.clicked(&mut inv, 36, 0, ContainerInput::Pickup);
    // Armor slot refuses blocks.
    menu.clicked(&mut inv, 5, 0, ContainerInput::Pickup);
    assert_eq!(menu.get_carried().get_count(), 64);
    assert!(inv.get_item(39).is_empty());
    // Result slot refuses; result stays empty.
    menu.clicked(&mut inv, 0, 0, ContainerInput::Pickup);
    assert_eq!(menu.get_carried().get_count(), 64);
    assert!(menu.result_slots.get_item().is_empty());
    // Crafting grid accepts and returns on removed().
    menu.clicked(&mut inv, 1, 0, ContainerInput::Pickup);
    assert!(menu.get_carried().is_empty());
    assert_eq!(menu.craft_slots.get_item(0).get_count(), 64);
    let returned = menu.removed();
    assert_eq!(returned.len(), 1);
    assert_eq!(returned[0].get_count(), 64);
    // Offhand accepts.
    inv.set_item(0, stack(items::GLASS, 3));
    menu.clicked(&mut inv, 36, 0, ContainerInput::Pickup);
    menu.clicked(&mut inv, 45, 0, ContainerInput::Pickup);
    assert_eq!(inv.get_item(40).get_count(), 3);
}

#[test]
fn quick_move_ranges() {
    let mut inv = Inventory::new();
    inv.set_item(0, stack(items::DIRT, 64)); // hotbar
    inv.set_item(9, stack(items::STONE, 64)); // extended
    inv.set_item(40, stack(items::SAND, 5)); // offhand
    let mut menu = InventoryMenu::new();
    // Hotbar -> extended (first free extended slot 10).
    menu.clicked(&mut inv, 36, 0, ContainerInput::QuickMove);
    assert!(inv.get_item(0).is_empty());
    assert_eq!(inv.get_item(10).get_item_id(), items::DIRT);
    // Extended -> hotbar.
    menu.clicked(&mut inv, 9, 0, ContainerInput::QuickMove);
    assert_eq!(inv.get_item(0).get_item_id(), items::STONE);
    // Offhand -> 9..45 (merge/fill: first free is inv 11? extended 9 free)
    menu.clicked(&mut inv, 45, 0, ContainerInput::QuickMove);
    assert!(inv.get_item(40).is_empty());
    assert_eq!(inv.get_item(9).get_item_id(), items::SAND);
    // Crafting -> inventory.
    menu.craft_slots.set_item(0, stack(items::GLASS, 7));
    menu.clicked(&mut inv, 1, 0, ContainerInput::QuickMove);
    assert!(menu.craft_slots.get_item(0).is_empty());
}

#[test]
fn swap_throw_outside_pickup_all() {
    let mut inv = Inventory::new();
    inv.set_item(0, stack(items::DIRT, 64));
    inv.set_item(9, stack(items::STONE, 10));
    inv.set_item(10, stack(items::STONE, 20));
    inv.set_item(11, stack(items::STONE, 64));
    let mut menu = InventoryMenu::new();
    // Number-key swap extended slot with hotbar 0.
    menu.clicked(&mut inv, 9, 0, ContainerInput::Swap);
    assert_eq!(inv.get_item(0).get_item_id(), items::STONE);
    assert_eq!(inv.get_item(9).get_item_id(), items::DIRT);
    // Throw one from hotbar menu 36.
    let out = menu.clicked(&mut inv, 36, 0, ContainerInput::Throw);
    assert_eq!(out.dropped.len(), 1);
    assert_eq!(out.dropped[0].get_count(), 1);
    assert_eq!(inv.get_item(0).get_count(), 9);
    // Throw all.
    let out = menu.clicked(&mut inv, 36, 1, ContainerInput::Throw);
    assert_eq!(out.dropped[0].get_count(), 9);
    assert!(inv.get_item(0).is_empty());
    // Pickup stone 20, gather all stone (partial first).
    menu.clicked(&mut inv, 10, 0, ContainerInput::Pickup);
    assert_eq!(menu.get_carried().get_count(), 20);
    menu.clicked(&mut inv, 10, 0, ContainerInput::PickupAll);
    assert_eq!(menu.get_carried().get_count(), 64);
    // Outside primary drops all carried; secondary one.
    let out = menu.clicked(&mut inv, -999, 1, ContainerInput::Pickup);
    assert_eq!(out.dropped[0].get_count(), 1);
    let out = menu.clicked(&mut inv, -999, 0, ContainerInput::Pickup);
    assert_eq!(out.dropped[0].get_count(), 63);
    assert!(menu.get_carried().is_empty());
}

#[test]
fn pause_layout_exact_singleplayer() {
    let buttons = pause_screen::buttons(480, 270);
    let ids: Vec<&str> = buttons.iter().map(|b| b.id).collect();
    assert_eq!(
        ids,
        [
            "return_to_game",
            "advancements",
            "statistics",
            "friends",
            "other_players",
            "report_bugs",
            "send_feedback",
            "options",
            "world_options",
            "quit_to_title"
        ]
    );
    // Grid origin ((480-212)/2, (270-166)/4) = (134, 26);
    // first button y = 26+50 = 76, rows +24.
    let pos = |id: &str| {
        let b = buttons.iter().find(|b| b.id == id).unwrap();
        (b.widget.x, b.widget.y, b.widget.width, b.widget.active)
    };
    assert_eq!(pos("return_to_game"), (138, 76, 204, true));
    assert_eq!(pos("advancements"), (138, 100, 98, false));
    assert_eq!(pos("statistics"), (244, 100, 98, false));
    assert_eq!(pos("friends"), (194, 124, 20, false));
    assert_eq!(pos("other_players"), (218, 124, 20, false));
    assert_eq!(pos("report_bugs"), (242, 124, 20, false));
    assert_eq!(pos("send_feedback"), (266, 124, 20, false));
    assert_eq!(pos("options"), (138, 148, 98, true));
    assert_eq!(pos("world_options"), (244, 148, 98, true));
    assert_eq!(pos("quit_to_title"), (138, 172, 204, true));
    // No Open to LAN in 26.4.1 PauseScreen.
    assert!(!ids.contains(&"open_to_lan"));
}

struct FlatWorld;
impl CollisionWorld for FlatWorld {
    fn is_solid(&self, _x: i32, y: i32, _z: i32) -> bool {
        y < 64
    }
    fn block_friction(&self, _x: i32, _y: i32, _z: i32) -> f32 {
        0.6
    }
}

#[test]
fn item_entity_fall_land_pickup_age() {
    let mut entity = ItemEntity::thrown_from_hand(
        Vec3::new(0.5, 66.62, 0.5),
        -90.0,
        0.0,
        stack(items::DIRT, 5),
        (0.0, 0.0, 0.0),
    );
    assert_eq!(entity.pickup_delay, 40);
    assert!((entity.position.y - 66.32).abs() < 1e-9);
    assert!(entity.delta_movement.x > 0.29);
    for _ in 0..80 {
        assert!(entity.tick(&FlatWorld));
    }
    assert!(entity.on_ground);
    assert!(
        (entity.position.y - 64.0).abs() < 0.01,
        "y={}",
        entity.position.y
    );
    assert_eq!(entity.pickup_delay, 0);
    let mut inv = Inventory::new();
    assert!(entity.player_touch(&mut inv));
    assert_eq!(inv.get_item(0).get_count(), 5);
    // Age discard at 6000.
    let mut old = ItemEntity::new(Vec3::new(0.5, 64.0, 0.5), stack(items::STONE, 1));
    old.age = 5999;
    assert!(!old.tick(&FlatWorld));
    assert!(old.removed);
    // OG areMergable: 60+10 > 64 refuses entirely
    // (no partial merge to 64/6).
    let mut a = ItemEntity::new(Vec3::new(0.5, 64.0, 0.5), stack(items::SAND, 60));
    let mut b = ItemEntity::new(Vec3::new(0.6, 64.0, 0.5), stack(items::SAND, 10));
    assert_eq!(
        a.try_to_merge(&mut b),
        mcrust::net::minecraft::world::entity::item::item_entity::MergeOutcome::None
    );
    assert_eq!(a.get_item().get_count(), 60);
    assert_eq!(b.get_item().get_count(), 10);
}

#[test]
fn menu_inventory_gestures_and_keys() {
    let mut menu = MenuState::new();
    menu.on_data_ready(1);
    // Simulate in-game via world ready path.
    menu.screen = AppScreen::InGame;
    assert!(menu.on_key(33, false)); // E opens
    assert_eq!(menu.screen, AppScreen::Inventory);
    assert!(menu.is_paused());
    // Tap hotbar slot 36 centre: layout left 152 top 52,
    // slot (8,142) -> (168, 202).
    assert!(menu.on_inventory_touch(0, 480, 270, 168.0, 202.0, 1000));
    assert!(menu.on_inventory_touch(1, 480, 270, 168.0, 202.0, 1100));
    assert_eq!(
        menu.take_inventory_clicks(),
        vec![(36, 0, ContainerInput::Pickup)]
    );
    // Long-press = secondary.
    menu.on_inventory_touch(0, 480, 270, 168.0, 202.0, 2000);
    menu.on_inventory_touch(1, 480, 270, 168.0, 202.0, 2600);
    assert_eq!(
        menu.take_inventory_clicks(),
        vec![(36, 1, ContainerInput::Pickup)]
    );
    // MOVE toggle then tap = quick move.
    let (mx, my) = (480 - 56 + 24, 270 - 24 + 10);
    menu.on_inventory_touch(0, 480, 270, mx as f64, my as f64, 3000);
    menu.on_inventory_touch(1, 480, 270, mx as f64, my as f64, 3100);
    assert!(menu.inventory_quick_move_armed);
    menu.on_inventory_touch(0, 480, 270, 168.0, 202.0, 3200);
    menu.on_inventory_touch(1, 480, 270, 168.0, 202.0, 3300);
    assert_eq!(
        menu.take_inventory_clicks(),
        vec![(36, 0, ContainerInput::QuickMove)]
    );
    // Q throws from tooltip slot; E closes with pending.
    assert!(menu.on_key(45, false));
    assert_eq!(
        menu.take_inventory_clicks(),
        vec![(36, 0, ContainerInput::Throw)]
    );
    assert!(menu.on_key(33, false));
    assert_eq!(menu.screen, AppScreen::InGame);
    assert!(menu.inventory_close_pending);
    // Back from inventory also closes.
    menu.open_inventory();
    assert!(menu.on_back());
    assert_eq!(menu.screen, AppScreen::InGame);
}

//! G5 creative mode + CreativeModeInventoryScreen tests.
//! Transcription-derived from decompiled OG 26.4.1
//! (tools/evidence_g5.py), not a Java oracle; device
//! unverified.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use mcrust::net::minecraft::client::gui::screens::inventory::creative_mode_inventory_screen::{
    self as creative, CreativeSlot,
};
use mcrust::net::minecraft::client::gui::screens::inventory::creative_mode_inventory_screen__item_picker_menu::ItemPickerMenu;
use mcrust::net::minecraft::client::multiplayer::multi_player_game_mode::{
    InteractionWorld, MultiPlayerGameMode,
};
use mcrust::net::minecraft::client::player::local_player::LocalPlayer;
use mcrust::net::minecraft::core::block_pos::BlockPos;
use mcrust::net::minecraft::core::registries::built_in_registries::BuiltInRegistries;
use mcrust::net::minecraft::world::entity::entity::CollisionWorld;
use mcrust::net::minecraft::world::entity::player::inventory::Inventory;
use mcrust::net::minecraft::world::entity::player::player;
use mcrust::net::minecraft::world::inventory::container_input::ContainerInput;
use mcrust::net::minecraft::world::inventory::inventory_menu::InventoryMenu;
use mcrust::net::minecraft::world::item::creative_mode_tab__row::Row;
use mcrust::net::minecraft::world::item::creative_mode_tab__type::Type;
use mcrust::net::minecraft::world::item::creative_mode_tabs::{self, TABS};
use mcrust::net::minecraft::world::item::item_stack::ItemStack;
use mcrust::net::minecraft::world::item::items;
use mcrust::net::minecraft::world::level::block::blocks;
use mcrust::net::minecraft::world::level::block::state::block_state::BlockState;
use mcrust::net::minecraft::world::level::block_getter::BlockGetter;
use mcrust::net::minecraft::world::level::game_type::GameType;
use mcrust::net::minecraft::world::phys::vec2::Vec2;
use mcrust::net::minecraft::world::phys::vec3::Vec3;
use mcrust::platform::menu::{AppScreen, MenuState, PendingAction};
use mcrust::platform::save::PlayerSave;

#[derive(Default)]
struct FakeWorld {
    solid: HashSet<(i32, i32, i32)>,
}
impl FakeWorld {
    fn floor(y: i32) -> Self {
        let mut solid = HashSet::new();
        for x in -20..=20 {
            for z in -20..=20 {
                solid.insert((x, y, z));
            }
        }
        Self { solid }
    }
}
impl CollisionWorld for FakeWorld {
    fn is_solid(&self, x: i32, y: i32, z: i32) -> bool {
        self.solid.contains(&(x, y, z))
    }
    fn block_friction(&self, _x: i32, _y: i32, _z: i32) -> f32 {
        0.6
    }
}

struct FixtureWorld {
    registries: Rc<BuiltInRegistries>,
    blocks: HashMap<BlockPos, BlockState>,
    air: BlockState,
}
impl FixtureWorld {
    fn new() -> Self {
        let registries = Rc::new(BuiltInRegistries::bootstrap());
        let air = registries
            .block
            .by_id_value(blocks::AIR)
            .unwrap()
            .default_block_state();
        Self {
            registries,
            blocks: HashMap::new(),
            air,
        }
    }
    fn set(&mut self, pos: BlockPos, block_id: i32) {
        let state = self
            .registries
            .block
            .by_id_value(block_id)
            .unwrap()
            .default_block_state();
        self.blocks.insert(pos, state);
    }
    fn id_at(&self, pos: BlockPos) -> i32 {
        self.get_block_state(pos).get_block_id()
    }
}
impl BlockGetter for FixtureWorld {
    fn get_block_state(&self, pos: BlockPos) -> BlockState {
        self.blocks
            .get(&pos)
            .cloned()
            .unwrap_or_else(|| self.air.clone())
    }
}
impl InteractionWorld for FixtureWorld {
    fn registries(&self) -> &BuiltInRegistries {
        &self.registries
    }
    fn set_block_state(&mut self, pos: BlockPos, state: BlockState) -> bool {
        if self.get_block_state(pos) == state {
            return false;
        }
        self.blocks.insert(pos, state);
        true
    }
    fn is_in_bounds(&self, pos: BlockPos) -> bool {
        (-64..=319).contains(&pos.get_y()) && pos.get_x().abs() <= 80 && pos.get_z().abs() <= 80
    }
}

fn creative_player(y: f64) -> LocalPlayer {
    let mut p = LocalPlayer::new(Vec3::new(0.5, y, 0.5));
    p.set_game_type(GameType::Creative);
    p
}

#[test]
fn abilities_from_gamemode_og() {
    let mut p = LocalPlayer::new(Vec3::new(0.5, 64.0, 0.5));
    assert!(!p.abilities.mayfly && !p.abilities.instabuild && !p.abilities.invulnerable);
    assert!(p.abilities.may_build);
    p.set_game_type(GameType::Creative);
    assert!(p.abilities.mayfly && p.abilities.instabuild && p.abilities.invulnerable);
    assert!(p.abilities.may_build && !p.abilities.flying);
    assert!(p.has_infinite_materials() && p.is_creative());
    // Creative keeps flying across re-apply; survival clears.
    p.abilities.flying = true;
    p.set_game_type(GameType::Creative);
    assert!(p.abilities.flying);
    p.set_game_type(GameType::Survival);
    assert!(!p.abilities.mayfly && !p.abilities.flying && !p.abilities.invulnerable);
    p.set_game_type(GameType::Adventure);
    assert!(!p.abilities.may_build);
    // Flying speed values (Player.getFlyingSpeed).
    p.set_game_type(GameType::Creative);
    p.abilities.flying = true;
    assert_eq!(player::get_flying_speed(&p.abilities, false), 0.05);
    assert_eq!(player::get_flying_speed(&p.abilities, true), 0.1);
    p.abilities.flying = false;
    assert_eq!(player::get_flying_speed(&p.abilities, false), 0.02);
    assert_eq!(player::get_flying_speed(&p.abilities, true), 0.025999999);
}

#[test]
fn creative_invulnerable_no_fall_no_hunger() {
    let world = FakeWorld::floor(63);
    let mut p = creative_player(90.0);
    for _ in 0..60 {
        p.tick(&world);
    }
    assert!((p.entity().position.y - 64.0).abs() < 1e-9);
    assert_eq!(p.living.get_health(), 20.0, "no fall damage (mayfly)");
    // Direct hurt + exhaustion are gated by invulnerable.
    let before_food = p.food_data.get_food_level();
    p.hurt(10.0, player::DEATH_MESSAGE_GENERIC);
    p.cause_food_exhaustion(100.0);
    for _ in 0..40 {
        p.tick(&world);
    }
    assert_eq!(p.living.get_health(), 20.0);
    assert_eq!(p.food_data.get_food_level(), before_food);
}

#[test]
fn fly_double_jump_toggle_up_down_land() {
    let world = FakeWorld::floor(63);
    let mut p = creative_player(64.0);
    p.living.entity.on_ground = true;
    p.tick(&world);
    // First jump press: normal jump, trigger armed.
    p.input.key_presses.jump = true;
    p.tick(&world);
    assert!(!p.abilities.flying);
    assert!(p.jump_trigger_time > 0);
    p.input.key_presses.jump = false;
    p.tick(&world);
    // Second press inside window: flight on.
    p.input.key_presses.jump = true;
    p.tick(&world);
    assert!(p.abilities.flying, "double-jump toggles flight");
    // Hold jump: rises (vertical delta flyingSpeed*3).
    let y0 = p.entity().position.y;
    for _ in 0..10 {
        p.tick(&world);
    }
    assert!(
        p.entity().position.y > y0 + 0.5,
        "fly up {}",
        p.entity().position.y
    );
    // Release: hover, no gravity fall.
    p.input.key_presses.jump = false;
    for _ in 0..5 {
        p.tick(&world);
    }
    let y_hover = p.entity().position.y;
    for _ in 0..20 {
        p.tick(&world);
    }
    assert!(
        (p.entity().position.y - y_hover).abs() < 0.2,
        "hover {} vs {y_hover}",
        p.entity().position.y
    );
    assert!(p.abilities.flying);
    // Shift: fly down to landing, flight turns off.
    p.input.key_presses.shift = true;
    for _ in 0..80 {
        p.tick(&world);
        if !p.abilities.flying {
            break;
        }
    }
    assert!(!p.abilities.flying, "landing ends flight");
    assert!((p.entity().position.y - 64.0).abs() < 0.01);
    assert_eq!(p.living.get_health(), 20.0);
    // Survival double-jump does nothing.
    let mut s = LocalPlayer::new(Vec3::new(0.5, 64.0, 0.5));
    s.living.entity.on_ground = true;
    s.tick(&world);
    s.input.key_presses.jump = true;
    s.tick(&world);
    s.input.key_presses.jump = false;
    s.tick(&world);
    s.input.key_presses.jump = true;
    s.tick(&world);
    assert!(!s.abilities.flying);
}

#[test]
fn fly_sprint_speed_faster() {
    let world = FakeWorld::floor(63);
    let fly_distance = |sprint: bool| {
        let mut p = creative_player(70.0);
        p.abilities.flying = true;
        p.input.key_presses.forward = true;
        p.input.key_presses.sprint = sprint;
        p.input.move_vector = Vec2::new(0.0, 1.0);
        let z0 = p.entity().position.z;
        for _ in 0..40 {
            p.tick(&world);
        }
        (p.entity().position.z - z0).abs()
    };
    let normal = fly_distance(false);
    let sprint = fly_distance(true);
    assert!(normal > 1.0, "fly forward {normal}");
    assert!(sprint > normal * 1.5, "sprint-fly {sprint} vs {normal}");
}

#[test]
fn instabreak_held_and_no_consume_no_drops() {
    let mut world = FixtureWorld::new();
    // Wall of stone at z=3, x -2..2.
    for x in -2..=2 {
        world.set(BlockPos::new(x, 65, 3), blocks::STONE);
    }
    let mut p = creative_player(64.0);
    p.grant_starter_loadout();
    p.living.entity.on_ground = true;
    let mut mode = MultiPlayerGameMode::new();
    let hit = mode.pick(&world, Vec3::new(0.5, 65.62, 0.5), 0.0, 0.0);
    assert!(!hit.is_miss());
    // One press: instant break, no drop added.
    let inv_before: Vec<i32> = (0..43)
        .map(|i| p.inventory.get_item(i).get_count())
        .collect();
    mode.tick_interaction(&mut world, &mut p, &hit, true, false);
    assert_eq!(world.id_at(BlockPos::new(0, 65, 3)), blocks::AIR);
    let inv_after: Vec<i32> = (0..43)
        .map(|i| p.inventory.get_item(i).get_count())
        .collect();
    assert_eq!(inv_before, inv_after, "creative break drops nothing");
    // Held: next block breaks after destroyDelay (5) ticks.
    world.set(BlockPos::new(0, 65, 3), blocks::STONE);
    let hit = mode.pick(&world, Vec3::new(0.5, 65.62, 0.5), 0.0, 0.0);
    for tick in 0..5 {
        mode.tick_interaction(&mut world, &mut p, &hit, true, false);
        assert_eq!(
            world.id_at(BlockPos::new(0, 65, 3)),
            blocks::STONE,
            "delay tick {tick}"
        );
    }
    mode.tick_interaction(&mut world, &mut p, &hit, true, false);
    assert_eq!(
        world.id_at(BlockPos::new(0, 65, 3)),
        blocks::AIR,
        "held repeat"
    );
    // Placement does not consume in creative.
    p.inventory.set_selected_slot(0);
    let count_before = p.inventory.get_selected_item().get_count();
    world.set(BlockPos::new(0, 65, 3), blocks::DIRT);
    let hit = mode.pick(&world, Vec3::new(0.5, 65.62, 0.5), 0.0, 0.0);
    assert!(mode.place(&mut world, &mut p, &hit));
    assert_eq!(p.inventory.get_selected_item().get_count(), count_before);
    // Survival placement consumes.
    p.set_game_type(GameType::Survival);
    world.set(BlockPos::new(1, 65, 3), blocks::DIRT);
    let hit = mode.pick(&world, Vec3::new(1.5, 65.62, 0.5), 0.0, 0.0);
    assert!(mode.place(&mut world, &mut p, &hit));
    assert_eq!(
        p.inventory.get_selected_item().get_count(),
        count_before - 1
    );
}

#[test]
fn tabs_exact_14_layout_contents() {
    assert_eq!(TABS.len(), 14);
    let ids: Vec<&str> = TABS.iter().map(|t| t.id).collect();
    assert_eq!(
        ids,
        [
            "building_blocks",
            "colored_blocks",
            "natural_blocks",
            "functional_blocks",
            "redstone_blocks",
            "hotbar",
            "search",
            "tools_and_utilities",
            "combat",
            "food_and_drinks",
            "ingredients",
            "spawn_eggs",
            "op_blocks",
            "inventory"
        ]
    );
    for (i, tab) in TABS.iter().enumerate() {
        let (row, col) = if i < 7 {
            (Row::Top, i as i32)
        } else {
            (Row::Bottom, (i - 7) as i32)
        };
        assert_eq!((tab.row, tab.column), (row, col), "{}", tab.id);
    }
    assert_eq!(TABS[creative_mode_tabs::HOTBAR].tab_type, Type::Hotbar);
    assert_eq!(TABS[creative_mode_tabs::SEARCH].tab_type, Type::Search);
    assert_eq!(
        TABS[creative_mode_tabs::INVENTORY].tab_type,
        Type::Inventory
    );
    assert!(!TABS[creative_mode_tabs::INVENTORY].can_scroll());
    assert!(!TABS[creative_mode_tabs::INVENTORY].show_title());
    assert!(TABS[creative_mode_tabs::OP_BLOCKS].aligned_right);
    // Starter contents in OG accept order.
    assert_eq!(
        TABS[creative_mode_tabs::BUILDING_BLOCKS].display_items,
        [
            items::OAK_LOG,
            items::OAK_PLANKS,
            // J dappled logs (OG accept order).
            items::SPRUCE_LOG,
            items::POPLAR_LOG,
            items::STONE,
            items::COBBLESTONE,
            // H badlands/snow surface set.
            items::RED_SANDSTONE,
            items::PACKED_ICE,
            items::SNOW_BLOCK
        ]
    );
    // H: terracotta + 16 dyed (gameplayColorOrder) + glass.
    assert_eq!(
        TABS[creative_mode_tabs::COLORED_BLOCKS].display_items.len(),
        18
    );
    assert_eq!(
        TABS[creative_mode_tabs::COLORED_BLOCKS].display_items[0],
        items::TERRACOTTA
    );
    assert_eq!(
        TABS[creative_mode_tabs::NATURAL_BLOCKS].display_items,
        [
            items::GRASS_BLOCK,
            items::DIRT,
            // J coarse_dirt after dirt.
            items::COARSE_DIRT,
            items::SAND,
            // H badlands/snow surface set (OG natural order).
            items::RED_SAND,
            items::RED_SANDSTONE,
            items::ICE,
            items::PACKED_ICE,
            items::BLUE_ICE,
            items::SNOW_BLOCK,
            items::STONE,
            items::OBSIDIAN,
            items::OAK_LOG,
            // J dappled natural set (OG accept order).
            items::SPRUCE_LOG,
            items::POPLAR_LOG,
            items::OAK_LEAVES,
            items::SPRUCE_LEAVES,
            items::RED_POPLAR_LEAVES,
            items::ORANGE_POPLAR_LEAVES,
            items::YELLOW_POPLAR_LEAVES,
            items::POPLAR_SAPLING,
            items::BROWN_MUSHROOM,
            items::SHORT_GRASS,
            items::RED_SHRUB,
            items::LEAF_LITTER,
            items::BEDROCK
        ]
    );
    for empty in [
        creative_mode_tabs::FUNCTIONAL_BLOCKS,
        creative_mode_tabs::REDSTONE_BLOCKS,
        creative_mode_tabs::COMBAT,
        creative_mode_tabs::FOOD_AND_DRINKS,
        creative_mode_tabs::INGREDIENTS,
        creative_mode_tabs::SPAWN_EGGS,
        creative_mode_tabs::OP_BLOCKS,
    ] {
        assert!(TABS[empty].display_items.is_empty(), "{}", TABS[empty].id);
        assert!(!TABS[empty].should_display());
    }
    // Layout: 195x136 centred, tab bars.
    let layout = creative::layout(480, 270);
    assert_eq!((layout.image_width, layout.image_height), (195, 136));
    assert_eq!((layout.left_pos, layout.top_pos), (142, 67));
    assert_eq!(creative::tab_rect(&layout, 0), (142, 39, 26, 32));
    assert_eq!(creative::tab_rect(&layout, 4), (142 + 4 * 27, 39, 26, 32));
    // Right group ends at left+195.
    let (sx, sy, sw, _) = creative::tab_rect(&layout, creative_mode_tabs::SEARCH);
    assert_eq!(sx + sw, 142 + 195);
    assert_eq!(sy, 39);
    let (ix, iy, iw, _) = creative::tab_rect(&layout, creative_mode_tabs::INVENTORY);
    assert_eq!(ix + iw, 142 + 195);
    assert_eq!(iy, 67 + 136 - 4);
    assert_eq!(
        creative::search_box_rect(&layout),
        (142 + 82, 67 + 6, 80, 9)
    );
    assert_eq!(creative::slot_pos(CreativeSlot::Picker(0)), (9, 18));
    assert_eq!(creative::slot_pos(CreativeSlot::Picker(44)), (153, 90));
    assert_eq!(creative::slot_pos(CreativeSlot::Picker(45)), (9, 112));
    assert_eq!(creative::slot_pos(CreativeSlot::Destroy), (173, 112));
    // Survival-tab wrapper geometry.
    assert_eq!(creative::survival_slot_pos(5), (54, 6));
    assert_eq!(creative::survival_slot_pos(6), (54, 33));
    assert_eq!(creative::survival_slot_pos(7), (108, 6));
    assert_eq!(creative::survival_slot_pos(8), (108, 33));
    assert_eq!(creative::survival_slot_pos(45), (35, 20));
    assert_eq!(creative::survival_slot_pos(9), (9, 54));
    assert_eq!(creative::survival_slot_pos(36), (9, 112));
    assert_eq!(
        TABS[0].tab_sprite(true),
        "container/creative_inventory/tab_top_selected_1"
    );
    assert_eq!(
        TABS[13].tab_sprite(false),
        "container/creative_inventory/tab_bottom_unselected_7"
    );
}

#[test]
fn search_filtering_and_scroll_math() {
    // G9: bucket + water bucket joined Tools tab;
    // G10: lava bucket after water bucket (OG order).
    assert_eq!(
        TABS[creative_mode_tabs::TOOLS_AND_UTILITIES].display_items,
        [items::BUCKET, items::WATER_BUCKET, items::LAVA_BUCKET]
    );
    let all = creative::search_results("");
    // H: +23 defined surface items; J: +12 dappled items.
    assert_eq!(all.len(), 49);
    let oak: Vec<i32> = creative::search_results("oak")
        .iter()
        .map(|s| s.get_item_id())
        .collect();
    assert_eq!(oak, [items::OAK_LOG, items::OAK_PLANKS, items::OAK_LEAVES]);
    let stone: Vec<i32> = creative::search_results("stone")
        .iter()
        .map(|s| s.get_item_id())
        .collect();
    assert_eq!(
        stone,
        [items::STONE, items::COBBLESTONE, items::RED_SANDSTONE]
    );
    assert!(creative::search_results("diamond").is_empty());
    assert!(creative::search_results("#logs").is_empty());
    // Hotbar tab: 81 locked placeholders, scrollable.
    let hotbar = creative::items_for_tab(creative_mode_tabs::HOTBAR, "");
    assert_eq!(hotbar.len(), 81);
    assert!(hotbar[0].locked && hotbar[0].stack.get_item_id() == creative::PAPER_ITEM_ID);
    assert!(hotbar[1].stack.is_empty());
    assert!(hotbar[10].locked);
    let picker = ItemPickerMenu { items: hotbar };
    assert!(picker.can_scroll());
    assert_eq!(picker.calculate_row_count(), 4);
    assert_eq!(picker.get_row_index_for_scroll(0.0), 0);
    assert_eq!(picker.get_row_index_for_scroll(1.0), 4);
    let visible = picker.scroll_to(1.0);
    assert!(visible[44].locked, "last placeholder row visible");
    assert!((picker.subtract_input_from_scroll(0.0, -1.0) - 0.25).abs() < 1e-6);
    // Category tabs cannot scroll with starter contents.
    let building = ItemPickerMenu {
        items: creative::items_for_tab(creative_mode_tabs::BUILDING_BLOCKS, ""),
    };
    assert!(!building.can_scroll());
}

fn click(
    tab: usize,
    inv: &mut Inventory,
    menu: &mut InventoryMenu,
    slot: Option<CreativeSlot>,
    button: i32,
    input: ContainerInput,
) -> Vec<ItemStack> {
    let picker = ItemPickerMenu {
        items: creative::items_for_tab(tab, ""),
    };
    let visible = picker.scroll_to(0.0);
    creative::slot_clicked(tab, &visible, inv, menu, slot, button, input, false)
}

#[test]
fn pick_semantics_creative_grid() {
    let tab = creative_mode_tabs::BUILDING_BLOCKS;
    let mut inv = Inventory::new();
    let mut menu = InventoryMenu::new();
    // Primary pick: copy of 1.
    click(
        tab,
        &mut inv,
        &mut menu,
        Some(CreativeSlot::Picker(0)),
        0,
        ContainerInput::Pickup,
    );
    assert_eq!(menu.get_carried().get_item_id(), items::OAK_LOG);
    assert_eq!(menu.get_carried().get_count(), 1);
    // Primary same item: grow by 1.
    click(
        tab,
        &mut inv,
        &mut menu,
        Some(CreativeSlot::Picker(0)),
        0,
        ContainerInput::Pickup,
    );
    assert_eq!(menu.get_carried().get_count(), 2);
    // Secondary same item: shrink.
    click(
        tab,
        &mut inv,
        &mut menu,
        Some(CreativeSlot::Picker(0)),
        1,
        ContainerInput::Pickup,
    );
    assert_eq!(menu.get_carried().get_count(), 1);
    // Quick-move same item: max stack.
    click(
        tab,
        &mut inv,
        &mut menu,
        Some(CreativeSlot::Picker(0)),
        0,
        ContainerInput::QuickMove,
    );
    assert_eq!(menu.get_carried().get_count(), 64);
    // Primary on different item: clear carried.
    click(
        tab,
        &mut inv,
        &mut menu,
        Some(CreativeSlot::Picker(1)),
        0,
        ContainerInput::Pickup,
    );
    assert!(menu.get_carried().is_empty());
    // Quick-move pick: max stack (stone, after J logs).
    click(
        tab,
        &mut inv,
        &mut menu,
        Some(CreativeSlot::Picker(4)),
        0,
        ContainerInput::QuickMove,
    );
    assert_eq!(menu.get_carried().get_item_id(), items::STONE);
    assert_eq!(menu.get_carried().get_count(), 64);
    // Place into hotbar slot, then quick-move clears it.
    click(
        tab,
        &mut inv,
        &mut menu,
        Some(CreativeSlot::Picker(45)),
        0,
        ContainerInput::Pickup,
    );
    assert_eq!(inv.get_item(0).get_count(), 64);
    assert!(menu.get_carried().is_empty());
    click(
        tab,
        &mut inv,
        &mut menu,
        Some(CreativeSlot::Picker(45)),
        0,
        ContainerInput::QuickMove,
    );
    assert!(inv.get_item(0).is_empty(), "quick-move hotbar deletes");
    // SWAP from grid into hotbar index.
    click(
        tab,
        &mut inv,
        &mut menu,
        Some(CreativeSlot::Picker(5)),
        4,
        ContainerInput::Swap,
    );
    assert_eq!(inv.get_item(4).get_item_id(), items::COBBLESTONE);
    assert_eq!(inv.get_item(4).get_count(), 64);
    // CLONE.
    click(
        tab,
        &mut inv,
        &mut menu,
        Some(CreativeSlot::Picker(1)),
        0,
        ContainerInput::Clone,
    );
    assert_eq!(menu.get_carried().get_item_id(), items::OAK_PLANKS);
    assert_eq!(menu.get_carried().get_count(), 64);
    // THROW from grid drops copies, carried untouched.
    let dropped = click(
        tab,
        &mut inv,
        &mut menu,
        Some(CreativeSlot::Picker(1)),
        0,
        ContainerInput::Throw,
    );
    assert_eq!(dropped.len(), 1);
    assert_eq!(dropped[0].get_count(), 1);
    let dropped = click(
        tab,
        &mut inv,
        &mut menu,
        Some(CreativeSlot::Picker(1)),
        1,
        ContainerInput::Throw,
    );
    assert_eq!(dropped[0].get_count(), 64);
    // Outside click drops carried all / one.
    let picker = ItemPickerMenu {
        items: creative::items_for_tab(tab, ""),
    };
    let visible = picker.scroll_to(0.0);
    let dropped = creative::slot_clicked(
        tab,
        &visible,
        &mut inv,
        &mut menu,
        None,
        1,
        ContainerInput::Pickup,
        true,
    );
    assert_eq!(dropped[0].get_count(), 1);
    assert_eq!(menu.get_carried().get_count(), 63);
    let dropped = creative::slot_clicked(
        tab,
        &visible,
        &mut inv,
        &mut menu,
        None,
        0,
        ContainerInput::Pickup,
        true,
    );
    assert_eq!(dropped[0].get_count(), 63);
    assert!(menu.get_carried().is_empty());
    // Locked placeholder refuses pickup.
    let hotbar_tab = creative_mode_tabs::HOTBAR;
    click(
        hotbar_tab,
        &mut inv,
        &mut menu,
        Some(CreativeSlot::Picker(0)),
        0,
        ContainerInput::Pickup,
    );
    assert!(menu.get_carried().is_empty());
}

#[test]
fn survival_tab_and_destroy_slot() {
    let tab = creative_mode_tabs::INVENTORY;
    let mut inv = Inventory::new();
    inv.set_item(0, ItemStack::new(items::DIRT, 10));
    inv.set_item(9, ItemStack::new(items::STONE, 5));
    let mut menu = InventoryMenu::new();
    // Pick from hotbar wrapper (menu 36), place in extended (menu 10).
    click(
        tab,
        &mut inv,
        &mut menu,
        Some(CreativeSlot::Survival(36)),
        0,
        ContainerInput::Pickup,
    );
    assert_eq!(menu.get_carried().get_count(), 10);
    click(
        tab,
        &mut inv,
        &mut menu,
        Some(CreativeSlot::Survival(10)),
        0,
        ContainerInput::Pickup,
    );
    assert_eq!(inv.get_item(10).get_item_id(), items::DIRT);
    // Destroy slot clears carried.
    menu.set_carried(ItemStack::new(items::GLASS, 3));
    click(
        tab,
        &mut inv,
        &mut menu,
        Some(CreativeSlot::Destroy),
        0,
        ContainerInput::Pickup,
    );
    assert!(menu.get_carried().is_empty());
    // Quick-move destroy clears all inventory slots.
    click(
        tab,
        &mut inv,
        &mut menu,
        Some(CreativeSlot::Destroy),
        0,
        ContainerInput::QuickMove,
    );
    assert!(inv.get_item(9).is_empty() && inv.get_item(10).is_empty());
}

#[test]
fn menu_open_creative_touch_and_keys() {
    let mut menu = MenuState::new();
    menu.on_data_ready(1);
    menu.screen = AppScreen::InGame;
    menu.player_game_type = GameType::Creative;
    menu.open_inventory();
    assert_eq!(menu.screen, AppScreen::CreativeInventory);
    assert!(menu.is_paused());
    // Tap Natural tab (top row index 2).
    let layout = creative::layout(480, 270);
    let (tx, ty, tw, th) = creative::tab_rect(&layout, creative_mode_tabs::NATURAL_BLOCKS);
    let (cx, cy) = (tx as f64 + tw as f64 / 2.0, ty as f64 + th as f64 / 2.0);
    menu.on_menu_touch(0, 480, 270, cx, cy, 1000, 0);
    menu.on_menu_touch(1, 480, 270, cx, cy, 1100, 0);
    assert_eq!(menu.creative_tab, creative_mode_tabs::NATURAL_BLOCKS);
    // Tap first grid slot (grass) queues a pickup click.
    let (sx, sy) = creative::slot_pos(CreativeSlot::Picker(0));
    let (gx, gy) = (
        (layout.left_pos + sx + 8) as f64,
        (layout.top_pos + sy + 8) as f64,
    );
    menu.on_menu_touch(0, 480, 270, gx, gy, 2000, 0);
    menu.on_menu_touch(1, 480, 270, gx, gy, 2100, 0);
    let clicks = menu.take_creative_clicks();
    assert_eq!(clicks.len(), 1);
    assert_eq!(clicks[0].slot, Some(CreativeSlot::Picker(0)));
    assert_eq!(clicks[0].input, ContainerInput::Pickup);
    // T key jumps to search + keyboard dialog.
    assert!(menu.on_key(48, false));
    assert_eq!(menu.creative_tab, creative_mode_tabs::SEARCH);
    assert_eq!(
        menu.pending,
        Some(PendingAction::TextInput("creative_search"))
    );
    menu.pending = None;
    menu.on_text_input("creative_search", "oak".to_string());
    assert_eq!(menu.creative_search, "oak");
    assert_eq!(menu.creative_picker().items.len(), 3);
    // E closes; tab selection persists on reopen.
    assert!(menu.on_key(33, false));
    assert_eq!(menu.screen, AppScreen::InGame);
    menu.open_inventory();
    assert_eq!(menu.creative_tab, creative_mode_tabs::SEARCH);
    // Survival opens survival inventory.
    menu.close_inventory();
    menu.player_game_type = GameType::Survival;
    menu.open_inventory();
    assert_eq!(menu.screen, AppScreen::Inventory);
}

#[test]
fn abilities_nbt_round_trip() {
    let registries = BuiltInRegistries::bootstrap();
    let mut p = creative_player(70.0);
    p.abilities.flying = true;
    p.grant_starter_loadout();
    let save = PlayerSave::from_player(&p, &registries);
    let tag = save.to_tag();
    let abilities = tag.get_compound("abilities").expect("abilities compound");
    assert!(abilities.get_boolean_or("mayfly", false));
    assert!(abilities.get_boolean_or("flying", false));
    assert!(abilities.get_boolean_or("instabuild", false));
    assert!(abilities.get_boolean_or("invulnerable", false));
    assert_eq!(abilities.get_float_or("flySpeed", 0.0), 0.05);
    assert_eq!(tag.get_int_or("playerGameType", -1), 1);
    let restored = PlayerSave::from_tag(&tag);
    let mut q = LocalPlayer::new(Vec3::new(0.5, 70.0, 0.5));
    restored.apply(&mut q, &registries);
    assert_eq!(q.game_type, GameType::Creative);
    assert!(q.has_saved_game_type);
    assert!(q.abilities.flying && q.abilities.mayfly && q.abilities.instabuild);
    // Old save without abilities: defaults, no game type.
    let mut old =
        PlayerSave::from_player(&LocalPlayer::new(Vec3::new(0.5, 64.0, 0.5)), &registries);
    old.player_game_type = None;
    let mut tag = old.to_tag();
    tag.remove("abilities");
    tag.remove("playerGameType");
    let restored = PlayerSave::from_tag(&tag);
    assert_eq!(restored.player_game_type, None);
    assert!(!restored.abilities.may_fly && restored.abilities.may_build);
}

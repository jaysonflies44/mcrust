//! Port of
//! `net.minecraft.client.gui.screens.inventory.CreativeModeInventoryScreen`
//! — G5, TESTED_PARTIAL. Decompiled individually (1,094
//! lines incl. inner classes) + bytecode-checked
//! 2026-12-31 (tools/evidence_g5.py).
//!
//! OG facts: image 195x136, title container.creative_
//! inventory, tab bars top (leftPos, topPos-32+4) and
//! bottom (leftPos, topPos+imageHeight-4), tab buttons
//! 26x32 spacing 1, icon offset y +1 top / -1 bottom,
//! search EditBox at (leftPos+82, topPos+6) 80x9
//! borderless maxLength 50, label at (8,6) colour
//! -12566464 when showTitle, scroller 12x15 at
//! (leftPos+175, topPos+18) over 112px, scrollbar hit
//! rect 14x112, picker grid 9x5 at (9,18) pitch 18,
//! hotbar row at (9,112), survival-tab SlotWrappers for
//! inventoryMenu slots 5..46 (armor 54/108 x 6/33,
//! offhand 35,20, extended 9,54, hotbar y112) plus
//! destroy slot (173,112) inventory.binSlot, portrait
//! rect (left+73,top+6)-(left+105,top+49) scale 20.
//! Selected tab persists across opens (static field);
//! init falls back to the default tab when the selected
//! tab should not display — McRust keeps the selection
//! because all 14 tabs render (DECISIONS G5).
//!
//! Pick semantics are OG slotClicked: creative-container
//! SWAP (copy max stack into hotbar), CLONE (carried =
//! max stack), THROW (drop 1/max copy), same-item
//! primary grow (quick = max) / secondary shrink,
//! pickup copy (quick = max), primary clear carried,
//! secondary shrink carried; hotbar slots go through
//! AbstractContainerMenu clicked (quick-move clears the
//! slot, ItemPickerMenu.quickMoveStack); survival tab
//! delegates to InventoryMenu.clicked on the wrapper
//! target, destroy slot clears carried and quick-move
//! on it clears every inventoryMenu slot; outside click
//! drops carried (all primary / one secondary).
//! Saved-hotbar placeholders are CREATIVE_SLOT_LOCK
//! paper stacks (mayPickup false); HotbarManager
//! persistence is deferred, so the hotbar tab shows the
//! 9 empty saved-hotbar rows honestly. Search filters
//! the search-tab contents by item name words (OG
//! SearchTree over tooltip lines; starter subset matches
//! registry-name words, `#tag` search deferred — no
//! item tags in starter scope). Effects sidebar absent
//! (no mob effects), narration deferred.

use super::abstract_container_screen::ContainerLayout;
use super::creative_mode_inventory_screen__item_picker_menu::{
    ItemPickerMenu, PickerEntry, GRID_SLOTS,
};
use crate::net::minecraft::world::entity::player::inventory::Inventory;
use crate::net::minecraft::world::inventory::container_input::ContainerInput;
use crate::net::minecraft::world::inventory::inventory_menu::InventoryMenu;
use crate::net::minecraft::world::item::creative_mode_tab__row::Row;
use crate::net::minecraft::world::item::creative_mode_tab__type::Type;
use crate::net::minecraft::world::item::creative_mode_tabs::{self, TABS};
use crate::net::minecraft::world::item::item_stack::ItemStack;
use crate::net::minecraft::world::item::items::ITEM_REGISTRATION_ORDER;

pub const IMAGE_WIDTH: i32 = 195;
pub const IMAGE_HEIGHT: i32 = 136;
pub const NUM_ROWS: usize = 5;
pub const NUM_COLS: usize = 9;
pub const SCROLL_MARGIN_ROWS: usize = 2;
pub const TAB_WIDTH: i32 = 26;
pub const TAB_SPACING: i32 = 1;
pub const TAB_HEIGHT: i32 = 32;
pub const SCROLLER_WIDTH: i32 = 12;
pub const SCROLLER_HEIGHT: i32 = 15;
pub const TITLE_KEY: &str = "container.creative_inventory";
pub const DESTROY_ITEM_SLOT_NAME_KEY: &str = "inventory.binSlot";
pub const SEARCH_BOX_DX: i32 = 82;
pub const SEARCH_BOX_DY: i32 = 6;
pub const SEARCH_BOX_WIDTH: i32 = 80;
pub const SEARCH_BOX_HEIGHT: i32 = 9;
pub const SEARCH_MAX_LENGTH: usize = 50;
pub const LABEL_X: i32 = 8;
pub const LABEL_Y: i32 = 6;
pub const SCROLLER_DX: i32 = 175;
pub const SCROLLER_DY: i32 = 18;
pub const SCROLLBAR_WIDTH: i32 = 14;
pub const SCROLLBAR_HEIGHT: i32 = 112;
pub const DESTROY_SLOT_X: i32 = 173;
pub const DESTROY_SLOT_Y: i32 = 112;
/// Survival-tab portrait rect offsets + scale.
pub const PORTRAIT_X0: i32 = 73;
pub const PORTRAIT_Y0: i32 = 6;
pub const PORTRAIT_X1: i32 = 105;
pub const PORTRAIT_Y1: i32 = 49;
pub const PORTRAIT_SCALE: f32 = 20.0;
/// Items.PAPER registry id (saved-hotbar placeholder).
pub const PAPER_ITEM_ID: i32 = 1169;

pub fn layout(gui_width: i32, gui_height: i32) -> ContainerLayout {
    ContainerLayout::with_image(gui_width, gui_height, IMAGE_WIDTH, IMAGE_HEIGHT)
}

/// Tab button rect in gui units. Left-aligned group in
/// registration order from leftPos; right-aligned group
/// ends at leftPos+imageWidth (TabNavigationBar groups,
/// spacing 1). Top bar y = topPos-28, bottom bar
/// y = topPos+imageHeight-4.
pub fn tab_rect(layout: &ContainerLayout, tab_index: usize) -> (i32, i32, i32, i32) {
    let tab = &TABS[tab_index];
    let group: Vec<usize> = TABS
        .iter()
        .enumerate()
        .filter(|(_, t)| t.row == tab.row && t.aligned_right == tab.aligned_right)
        .map(|(i, _)| i)
        .collect();
    let pos = group.iter().position(|i| *i == tab_index).unwrap_or(0) as i32;
    let pitch = TAB_WIDTH + TAB_SPACING;
    let x = if tab.aligned_right {
        layout.left_pos + IMAGE_WIDTH - (group.len() as i32 * pitch - TAB_SPACING) + pos * pitch
    } else {
        layout.left_pos + pos * pitch
    };
    let y = if tab.row == Row::Top {
        layout.top_pos - TAB_HEIGHT + 4
    } else {
        layout.top_pos + IMAGE_HEIGHT - 4
    };
    (x, y, TAB_WIDTH, TAB_HEIGHT)
}

/// ItemTabButton icon position: centred 16x16, y offset
/// +1 top row / -1 bottom row.
pub fn tab_icon_pos(layout: &ContainerLayout, tab_index: usize) -> (i32, i32) {
    let (x, y, w, h) = tab_rect(layout, tab_index);
    let y_off = if TABS[tab_index].row == Row::Top {
        1
    } else {
        -1
    };
    (x + (w - 16) / 2, y + (h - 16) / 2 + y_off)
}

pub fn search_box_rect(layout: &ContainerLayout) -> (i32, i32, i32, i32) {
    (
        layout.left_pos + SEARCH_BOX_DX,
        layout.top_pos + SEARCH_BOX_DY,
        SEARCH_BOX_WIDTH,
        SEARCH_BOX_HEIGHT,
    )
}

/// Scroller sprite position for scrollOffs (OG
/// extractBackground: yscr + (int)((112-17)*scrollOffs)).
pub fn scroller_pos(layout: &ContainerLayout, scroll_offs: f32) -> (i32, i32) {
    (
        layout.left_pos + SCROLLER_DX,
        layout.top_pos + SCROLLER_DY + ((SCROLLBAR_HEIGHT - 17) as f32 * scroll_offs) as i32,
    )
}

/// OG insideScrollbar (also requires tab.canScroll at
/// the caller).
pub fn inside_scrollbar(layout: &ContainerLayout, xm: f64, ym: f64) -> bool {
    let xscr = layout.left_pos + SCROLLER_DX;
    let yscr = layout.top_pos + SCROLLER_DY;
    xm >= xscr as f64
        && ym >= yscr as f64
        && xm < (xscr + SCROLLBAR_WIDTH) as f64
        && ym < (yscr + SCROLLBAR_HEIGHT) as f64
}

/// OG mouseDragged scrollbar mapping.
pub fn scroll_offs_from_drag(layout: &ContainerLayout, y: f64) -> f32 {
    let yscr = layout.top_pos + SCROLLER_DY;
    let yscr2 = yscr + SCROLLBAR_HEIGHT;
    ((y as f32 - yscr as f32 - 7.5) / (yscr2 - yscr - 15) as f32).clamp(0.0, 1.0)
}

/// A clickable slot on the creative screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CreativeSlot {
    /// ItemPickerMenu slot 0..54 (45 grid + 9 hotbar).
    Picker(usize),
    /// Survival-tab wrapper over InventoryMenu slot
    /// 5..46.
    Survival(usize),
    /// Destroy-item slot (survival tab only).
    Destroy,
}

/// Slot position relative to leftPos/topPos.
pub fn slot_pos(slot: CreativeSlot) -> (i32, i32) {
    match slot {
        CreativeSlot::Picker(index) => ItemPickerMenu::slot_pos(index),
        CreativeSlot::Survival(menu_index) => survival_slot_pos(menu_index),
        CreativeSlot::Destroy => (DESTROY_SLOT_X, DESTROY_SLOT_Y),
    }
}

/// OG showTab INVENTORY wrapper geometry for
/// inventoryMenu index i (5..46).
pub fn survival_slot_pos(i: usize) -> (i32, i32) {
    if i < 9 {
        let pos = i - 5;
        let col = (pos / 2) as i32;
        let row = (pos % 2) as i32;
        (54 + col * 54, 6 + row * 27)
    } else if i == 45 {
        (35, 20)
    } else {
        let pos = i - 9;
        let col = (pos % 9) as i32;
        let row = (pos / 9) as i32;
        let y = if i >= 36 { 112 } else { 54 + row * 18 };
        (9 + col * 18, y)
    }
}

/// Slots present for a tab type, in OG menu order.
pub fn slots_for_tab(tab_index: usize) -> Vec<CreativeSlot> {
    if TABS[tab_index].tab_type == Type::Inventory {
        let mut slots: Vec<CreativeSlot> = (5..46).map(CreativeSlot::Survival).collect();
        slots.push(CreativeSlot::Destroy);
        slots
    } else {
        (0..GRID_SLOTS + 9).map(CreativeSlot::Picker).collect()
    }
}

/// Picker items for a tab (OG showTab + search refresh).
/// Category: display items. Search: filtered search
/// contents. Hotbar: 9 saved-hotbar rows of locked
/// paper placeholders (HotbarManager deferred).
/// Inventory: none.
pub fn items_for_tab(tab_index: usize, search: &str) -> Vec<PickerEntry> {
    let tab = &TABS[tab_index];
    match tab.tab_type {
        Type::Category => tab
            .display_items
            .iter()
            .map(|id| PickerEntry::new(ItemStack::of(*id)))
            .collect(),
        Type::Search => search_results(search)
            .into_iter()
            .map(PickerEntry::new)
            .collect(),
        Type::Hotbar => {
            let mut out = Vec::with_capacity(81);
            for hotbar_index in 0..9 {
                for i in 0..9 {
                    if i == hotbar_index {
                        out.push(PickerEntry {
                            stack: ItemStack::of(PAPER_ITEM_ID),
                            locked: true,
                        });
                    } else {
                        out.push(PickerEntry::EMPTY);
                    }
                }
            }
            out
        }
        Type::Inventory => Vec::new(),
    }
}

/// OG refreshSearchResults subset: empty term = all
/// search contents; otherwise name-word match over the
/// search contents (lowercase, registry-name words).
/// `#tag` terms match nothing (no starter item tags).
pub fn search_results(term: &str) -> Vec<ItemStack> {
    let all = creative_mode_tabs::search_display_items();
    let term = term.to_lowercase();
    if term.is_empty() {
        return all;
    }
    if term.starts_with('#') {
        return Vec::new();
    }
    all.into_iter()
        .filter(|stack| item_matches_search(stack.get_item_id(), &term))
        .collect()
}

fn item_matches_search(item_id: i32, term: &str) -> bool {
    let Some(name) = ITEM_REGISTRATION_ORDER.get(item_id as usize) else {
        return false;
    };
    let spaced = name.replace('_', " ");
    spaced.contains(term) || name.contains(term)
}

/// One queued creative click (platform executes against
/// the player inventory; host tests call slot_clicked
/// directly).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CreativeClick {
    pub slot: Option<CreativeSlot>,
    pub button: i32,
    pub input: ContainerInput,
    /// Click landed outside panel + tab bars
    /// (hasClickedOutside).
    pub outside: bool,
}

/// OG slotClicked subset. `visible` is the current
/// 45-entry grid (scrollTo result) for picker clicks.
/// Returns stacks dropped into the world.
#[allow(clippy::too_many_arguments)]
pub fn slot_clicked(
    tab_index: usize,
    visible: &[PickerEntry; GRID_SLOTS],
    inventory: &mut Inventory,
    inventory_menu: &mut InventoryMenu,
    slot: Option<CreativeSlot>,
    button: i32,
    input: ContainerInput,
    outside: bool,
) -> Vec<ItemStack> {
    let tab_type = TABS[tab_index].tab_type;
    let quick = input == ContainerInput::QuickMove;
    // Outside click: OG converts PICKUP -999 to THROW;
    // non-inventory tabs drop carried all/one.
    if slot.is_none() {
        if outside && tab_type != Type::Inventory && input != ContainerInput::QuickCraft {
            let carried = inventory_menu.get_carried();
            if !carried.is_empty() {
                if button == 0 {
                    inventory_menu.set_carried(ItemStack::EMPTY);
                    return vec![carried];
                } else if button == 1 {
                    let mut carried = carried;
                    let removed = carried.split(1);
                    inventory_menu.set_carried(if carried.is_empty() {
                        ItemStack::EMPTY
                    } else {
                        carried
                    });
                    return vec![removed];
                }
            }
        }
        if tab_type == Type::Inventory && input == ContainerInput::Throw && outside {
            let carried = inventory_menu.get_carried();
            if !carried.is_empty() {
                inventory_menu.set_carried(ItemStack::EMPTY);
                return vec![carried];
            }
        }
        return Vec::new();
    }
    let slot = slot.unwrap();
    match slot {
        CreativeSlot::Destroy => {
            if quick {
                // Clear every inventoryMenu slot.
                for i in 0..inventory_menu.slots.len() {
                    inventory_menu.set_slot_item(inventory, i, ItemStack::EMPTY);
                }
            } else if input == ContainerInput::Pickup {
                inventory_menu.set_carried(ItemStack::EMPTY);
            }
            Vec::new()
        }
        CreativeSlot::Survival(menu_index) => {
            // OG delegates to inventoryMenu.clicked on the
            // wrapper target (throw included; observable
            // result identical for starter stacks).
            inventory_menu
                .clicked(inventory, menu_index as i32, button, input)
                .dropped
        }
        CreativeSlot::Picker(index) if index < GRID_SLOTS => {
            let entry = visible[index];
            // CustomCreativeSlot.mayPickup: locked or
            // empty-placeholder entries refuse pickup;
            // empty slots accept the clear/shrink path.
            if entry.locked {
                return Vec::new();
            }
            creative_container_click(inventory, inventory_menu, entry.stack, button, input, quick)
        }
        CreativeSlot::Picker(index) => {
            // Hotbar slot: AbstractContainerMenu clicked
            // over inventory slot index-45, with
            // ItemPickerMenu.quickMoveStack clearing.
            let inv_slot = index - GRID_SLOTS;
            hotbar_slot_click(inventory, inventory_menu, inv_slot, button, input)
        }
    }
}

/// OG creative-container (grid) click branch.
fn creative_container_click(
    inventory: &mut Inventory,
    inventory_menu: &mut InventoryMenu,
    clicked: ItemStack,
    button: i32,
    input: ContainerInput,
    quick: bool,
) -> Vec<ItemStack> {
    match input {
        ContainerInput::Swap => {
            if !clicked.is_empty() && (0..9).contains(&button) {
                inventory.set_item(
                    button as usize,
                    clicked.copy_with_count(clicked.get_max_stack_size()),
                );
            }
            Vec::new()
        }
        ContainerInput::Clone => {
            if inventory_menu.get_carried().is_empty() && !clicked.is_empty() {
                inventory_menu.set_carried(clicked.copy_with_count(clicked.get_max_stack_size()));
            }
            Vec::new()
        }
        ContainerInput::Throw => {
            if clicked.is_empty() {
                Vec::new()
            } else {
                let count = if button == 0 {
                    1
                } else {
                    clicked.get_max_stack_size()
                };
                vec![clicked.copy_with_count(count)]
            }
        }
        ContainerInput::QuickCraft => Vec::new(),
        _ => {
            let mut carried = inventory_menu.get_carried();
            if !carried.is_empty()
                && !clicked.is_empty()
                && ItemStack::is_same_item_same_components(&carried, &clicked)
            {
                if button == 0 {
                    if quick {
                        carried.set_count(carried.get_max_stack_size());
                    } else if carried.get_count() < carried.get_max_stack_size() {
                        carried.grow(1);
                    }
                } else {
                    carried.shrink(1);
                }
                inventory_menu.set_carried(if carried.is_empty() {
                    ItemStack::EMPTY
                } else {
                    carried
                });
            } else if !clicked.is_empty() && carried.is_empty() {
                let count = if quick {
                    clicked.get_max_stack_size()
                } else {
                    clicked.get_count()
                };
                inventory_menu.set_carried(clicked.copy_with_count(count));
            } else if button == 0 {
                inventory_menu.set_carried(ItemStack::EMPTY);
            } else if !carried.is_empty() {
                carried.shrink(1);
                inventory_menu.set_carried(if carried.is_empty() {
                    ItemStack::EMPTY
                } else {
                    carried
                });
            }
            Vec::new()
        }
    }
}

/// AbstractContainerMenu clicked subset for one hotbar
/// inventory slot (picker hotbar row).
fn hotbar_slot_click(
    inventory: &mut Inventory,
    inventory_menu: &mut InventoryMenu,
    inv_slot: usize,
    button: i32,
    input: ContainerInput,
) -> Vec<ItemStack> {
    let stack = inventory.get_item(inv_slot);
    match input {
        ContainerInput::QuickMove => {
            // ItemPickerMenu.quickMoveStack: clear slot.
            if !stack.is_empty() {
                inventory.set_item(inv_slot, ItemStack::EMPTY);
            }
            Vec::new()
        }
        ContainerInput::Pickup => {
            let carried = inventory_menu.get_carried();
            if carried.is_empty() {
                if !stack.is_empty() {
                    if button == 0 {
                        inventory_menu.set_carried(stack);
                        inventory.set_item(inv_slot, ItemStack::EMPTY);
                    } else {
                        let mut rest = stack;
                        let taken = rest.split((stack.get_count() + 1) / 2);
                        inventory_menu.set_carried(taken);
                        inventory.set_item(
                            inv_slot,
                            if rest.is_empty() {
                                ItemStack::EMPTY
                            } else {
                                rest
                            },
                        );
                    }
                }
            } else if stack.is_empty() {
                if button == 0 {
                    inventory.set_item(inv_slot, carried);
                    inventory_menu.set_carried(ItemStack::EMPTY);
                } else {
                    let mut rest = carried;
                    let placed = rest.split(1);
                    inventory.set_item(inv_slot, placed);
                    inventory_menu.set_carried(if rest.is_empty() {
                        ItemStack::EMPTY
                    } else {
                        rest
                    });
                }
            } else if ItemStack::is_same_item_same_components(&carried, &stack) {
                let room = stack.get_max_stack_size() - stack.get_count();
                let moved = if button == 0 {
                    carried.get_count().min(room)
                } else {
                    1.min(room)
                };
                if moved > 0 {
                    let mut new_stack = stack;
                    new_stack.grow(moved);
                    inventory.set_item(inv_slot, new_stack);
                    let mut rest = carried;
                    rest.shrink(moved);
                    inventory_menu.set_carried(if rest.is_empty() {
                        ItemStack::EMPTY
                    } else {
                        rest
                    });
                }
            } else if button == 0 {
                inventory.set_item(inv_slot, carried);
                inventory_menu.set_carried(stack);
            }
            Vec::new()
        }
        ContainerInput::Swap => {
            if (0..9).contains(&button) {
                let other = inventory.get_item(button as usize);
                inventory.set_item(button as usize, stack);
                inventory.set_item(inv_slot, other);
            } else if button == 40 {
                let other = inventory.get_item(40);
                inventory.set_item(40, stack);
                inventory.set_item(inv_slot, other);
            }
            Vec::new()
        }
        ContainerInput::Clone => {
            if inventory_menu.get_carried().is_empty() && !stack.is_empty() {
                inventory_menu.set_carried(stack.copy_with_count(stack.get_max_stack_size()));
            }
            Vec::new()
        }
        ContainerInput::Throw => {
            if stack.is_empty() {
                Vec::new()
            } else if button == 0 {
                let mut rest = stack;
                let dropped = rest.split(1);
                inventory.set_item(
                    inv_slot,
                    if rest.is_empty() {
                        ItemStack::EMPTY
                    } else {
                        rest
                    },
                );
                vec![dropped]
            } else {
                inventory.set_item(inv_slot, ItemStack::EMPTY);
                vec![stack]
            }
        }
        ContainerInput::PickupAll => {
            // Gather same-item stacks from hotbar +
            // extended inventory into carried (creative
            // container excluded, canTakeItemForPickAll).
            let mut carried = inventory_menu.get_carried();
            if carried.is_empty() {
                return Vec::new();
            }
            for slot in 0..36 {
                if carried.get_count() >= carried.get_max_stack_size() {
                    break;
                }
                let other = inventory.get_item(slot);
                if !other.is_empty() && ItemStack::is_same_item_same_components(&carried, &other) {
                    let moved = other
                        .get_count()
                        .min(carried.get_max_stack_size() - carried.get_count());
                    let mut rest = other;
                    rest.shrink(moved);
                    inventory.set_item(
                        slot,
                        if rest.is_empty() {
                            ItemStack::EMPTY
                        } else {
                            rest
                        },
                    );
                    carried.grow(moved);
                }
            }
            inventory_menu.set_carried(carried);
            Vec::new()
        }
        ContainerInput::QuickCraft => Vec::new(),
    }
}

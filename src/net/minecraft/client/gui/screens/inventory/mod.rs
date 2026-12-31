//! Mirror of `net.minecraft.client.gui.screens.inventory`
//! (G4 subset).

pub mod abstract_container_screen;
pub mod creative_mode_inventory_screen;
#[allow(non_snake_case)] // ledger naming: Java $ -> __
pub mod creative_mode_inventory_screen__item_picker_menu;
pub mod inventory_screen;
pub mod tooltip;

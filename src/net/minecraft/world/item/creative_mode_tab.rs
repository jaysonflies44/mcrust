//! Port of `net.minecraft.world.item.CreativeModeTab` —
//! G5, TESTED_PARTIAL. Decompiled individually +
//! bytecode-checked 2026-12-31 (tools/evidence_g5.py).
//!
//! OG shape: displayName component, backgroundTexture
//! (default tab_items; search tab_item_search; inventory
//! tab_inventory), canScroll (inventory tab false),
//! showTitle (inventory tab false), alignedRight (hotbar,
//! search, operator, inventory), row/column, type, icon
//! item supplier, displayItems + searchTab contents.
//! Builder/display-generator machinery is folded into the
//! static tab table in `creative_mode_tabs` (starter-scope
//! contents only; reserved items never appear, so empty
//! category tabs stay empty — see DECISIONS.md G5 for why
//! all 14 tabs render despite OG shouldDisplay hiding
//! empty category tabs).
//!
//! `icon_texture` is the flat runtime-extracted OG texture
//! for the OG icon item (3D item models deferred, same
//! stated substitute as G4 slot icons). `icon_item_name`
//! is the OG icon item's registry name, for evidence.

use super::creative_mode_tab__row::Row;
use super::creative_mode_tab__type::Type;
use super::item_stack::ItemStack;

#[derive(Clone, Copy, Debug)]
pub struct CreativeModeTab {
    /// Registry id path (CreativeModeTabs createKey).
    pub id: &'static str,
    /// itemGroup.* lang key (displayName).
    pub display_name_key: &'static str,
    pub row: Row,
    pub column: i32,
    pub tab_type: Type,
    pub aligned_right: bool,
    pub can_scroll: bool,
    pub show_title: bool,
    /// Background texture name under gui/container/
    /// creative_inventory/ (createTextureLocation).
    pub background_texture: &'static str,
    /// OG icon item registry name.
    pub icon_item_name: &'static str,
    /// Flat OG texture drawn for the icon item.
    pub icon_texture: &'static str,
    /// Starter display items (item ids, OG accept order
    /// filtered to the starter set). Search/hotbar/
    /// inventory contents are computed by the screen.
    pub display_items: &'static [i32],
}

impl CreativeModeTab {
    pub fn get_display_name_key(&self) -> &'static str {
        self.display_name_key
    }
    pub fn get_background_texture(&self) -> &'static str {
        self.background_texture
    }
    pub fn show_title(&self) -> bool {
        self.show_title
    }
    pub fn can_scroll(&self) -> bool {
        self.can_scroll
    }
    pub fn column(&self) -> i32 {
        self.column
    }
    pub fn row(&self) -> Row {
        self.row
    }
    pub fn has_any_items(&self) -> bool {
        !self.display_items.is_empty()
    }
    /// OG shouldDisplay: non-category always, category
    /// only with items. McRust renders every tab anyway
    /// (Jayson present-but-empty rule, DECISIONS G5);
    /// this predicate is kept exact for evidence/tests.
    pub fn should_display(&self) -> bool {
        self.tab_type != Type::Category || self.has_any_items()
    }
    pub fn is_aligned_right(&self) -> bool {
        self.aligned_right
    }
    pub fn get_type(&self) -> Type {
        self.tab_type
    }
    pub fn get_display_items(&self) -> Vec<ItemStack> {
        self.display_items
            .iter()
            .map(|id| ItemStack::of(*id))
            .collect()
    }
    /// OG contains: search-tab contents contain the stack
    /// (type+components; starter stacks have neither
    /// beyond the item id).
    pub fn contains(&self, stack: ItemStack) -> bool {
        self.display_items.contains(&stack.get_item_id())
    }
    /// Tab button sprite name: container/creative_inventory/
    /// tab_<row>_<selected|unselected>_<column clamp 0..6 + 1>
    /// (CreativeModeInventoryScreen.init).
    pub fn tab_sprite(&self, selected: bool) -> String {
        let row = if self.row == Row::Top {
            "top"
        } else {
            "bottom"
        };
        let state = if selected { "selected" } else { "unselected" };
        let index = self.column.clamp(0, 6) + 1;
        format!("container/creative_inventory/tab_{row}_{state}_{index}")
    }
}

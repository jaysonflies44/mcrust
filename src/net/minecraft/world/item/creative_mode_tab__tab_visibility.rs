//! Port of
//! `net.minecraft.world.item.CreativeModeTab$TabVisibility`
//! — G5, TESTED_PARTIAL. Decompiled individually +
//! bytecode-checked 2026-12-31 (tools/evidence_g5.py).
//! Starter tab contents are all PARENT_AND_SEARCH_TABS;
//! SEARCH_TAB_ONLY entries (enchanted books etc.) are
//! reserved with their items.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TabVisibility {
    ParentAndSearchTabs,
    ParentTabOnly,
    SearchTabOnly,
}

impl TabVisibility {
    pub const VALUES: [TabVisibility; 3] = [
        TabVisibility::ParentAndSearchTabs,
        TabVisibility::ParentTabOnly,
        TabVisibility::SearchTabOnly,
    ];
}

//! Port of `net.minecraft.world.item.CreativeModeTab$Type`
//! — G5, TESTED_PARTIAL. Decompiled individually +
//! bytecode-checked 2026-12-31 (tools/evidence_g5.py).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Type {
    Category,
    Inventory,
    Hotbar,
    Search,
}

impl Type {
    pub const VALUES: [Type; 4] = [Type::Category, Type::Inventory, Type::Hotbar, Type::Search];
}

//! Port of `net.minecraft.world.item.CreativeModeTab$Row`
//! — G5, TESTED_PARTIAL. Decompiled individually +
//! bytecode-checked 2026-12-31 (tools/evidence_g5.py).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    Top,
    Bottom,
}

impl Row {
    pub const VALUES: [Row; 2] = [Row::Top, Row::Bottom];
}

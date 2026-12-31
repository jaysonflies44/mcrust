//! Port of `net/minecraft/world/item/SwingAnimationType`
//! — G11, TESTED_PARTIAL (tests/g11_bobbing.rs).
//! Decompiled individually 2026-12-31; constants exact.
//! Starter items swing WHACK (SwingAnimation.DEFAULT);
//! STAB is spear-only (no spear in starter scope).

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SwingAnimationType {
    None,
    #[default]
    Whack,
    Stab,
}

impl SwingAnimationType {
    pub const VALUES: [(SwingAnimationType, i32, &'static str); 3] = [
        (SwingAnimationType::None, 0, "none"),
        (SwingAnimationType::Whack, 1, "whack"),
        (SwingAnimationType::Stab, 2, "stab"),
    ];

    pub fn get_id(self) -> i32 {
        Self::VALUES
            .iter()
            .find(|(t, _, _)| *t == self)
            .map(|(_, id, _)| *id)
            .unwrap_or(1)
    }

    pub fn get_serialized_name(self) -> &'static str {
        Self::VALUES
            .iter()
            .find(|(t, _, _)| *t == self)
            .map(|(_, _, name)| *name)
            .unwrap_or("whack")
    }
}

//! Port of `net/minecraft/world/level/material/PushReaction` — C1,
//! TESTED_PARTIAL. Decompiled individually 2026-12-30: constants in OG
//! order PUSH_PULL, PUSH, POPPED, IMMOVEABLE, IGNORE_ENTITY.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PushReaction {
    PushPull,
    Push,
    Popped,
    Immoveable,
    IgnoreEntity,
}

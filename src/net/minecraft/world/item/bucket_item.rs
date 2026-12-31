//! Port of `net/minecraft/world/item/BucketItem`
//! — G9, TESTED_PARTIAL. Decompiled individually 2026-12-31.
//!
//! Empty bucket picks with ClipContext.Fluid.SOURCE_ONLY,
//! filled bucket places with Fluid.NONE. placePos is the
//! clicked pos when it is a LiquidBlockContainer that can
//! hold the content (water into waterlogged leaves; lava
//! can never enter a container — SimpleWaterloggedBlock
//! canPlaceLiquid is source-water only), else clicked +
//! face. Placement: mayReplace (canBeReplaced) or
//! container canPlaceLiquid; canPlaceInside = air, or
//! placeLiquid when not sneaking; container receives
//! placeLiquid (waterlogged=true + tick), otherwise the
//! replaced block is destroyed and the fluid source
//! legacy block is set (water G9, lava G10 — placing lava
//! beside water converts via LiquidBlock
//! shouldSpreadLiquid, obsidian for the source).
//! Pickup: BucketPickup blocks only (fluid source LEVEL
//! 0, waterlogged leaves); creative keeps the stack,
//! survival transforms it to the fluid's bucket item.
//! Emptying returns a plain bucket in survival, keeps the
//! filled bucket in creative. Sounds (BUCKET_FILL/EMPTY,
//! BUCKET_FILL_LAVA/EMPTY_LAVA) deferred: no audio system
//! (G12). Wiring: multi_player_game_mode.rs.

use crate::net::minecraft::world::level::material::fluid::Fluid;

/// BucketItem.content for a starter item id.
pub fn content(item_id: i32) -> Option<Fluid> {
    match item_id {
        super::items::BUCKET => Some(Fluid::Empty),
        super::items::WATER_BUCKET => Some(Fluid::Water),
        super::items::LAVA_BUCKET => Some(Fluid::Lava),
        _ => None,
    }
}

pub fn is_bucket(item_id: i32) -> bool {
    content(item_id).is_some()
}

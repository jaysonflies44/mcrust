//! Port of `net/minecraft/sounds/SoundEvents` — G12 subset,
//! TESTED_PARTIAL. Decompiled individually 2026-12-31
//! (research/decompiled/g12/ local only). Only the starter-
//! scope events wired in G12 are named here; every id is the
//! exact OG registry path (`register("<id>")`). The full
//! registry (1,000+ events) is deferred: events with no
//! starter source are never faked.

/// block.<set>.<action> ids come from BlockSoundSets data;
/// these are the non-block starter events.
pub const UI_BUTTON_CLICK: &str = "ui.button.click";
pub const PLAYER_HURT: &str = "entity.player.hurt";
pub const PLAYER_HURT_DROWN: &str = "entity.player.hurt_drown";
pub const PLAYER_HURT_ON_FIRE: &str = "entity.player.hurt_on_fire";
pub const PLAYER_DEATH: &str = "entity.player.death";
pub const PLAYER_SMALL_FALL: &str = "entity.player.small_fall";
pub const PLAYER_BIG_FALL: &str = "entity.player.big_fall";
pub const PLAYER_SPLASH: &str = "entity.player.splash";
pub const PLAYER_SPLASH_HIGH_SPEED: &str = "entity.player.splash.high_speed";
pub const PLAYER_SWIM: &str = "entity.player.swim";
pub const PLAYER_LEVELUP: &str = "entity.player.levelup";
pub const EXPERIENCE_ORB_PICKUP: &str = "entity.experience_orb.pickup";
pub const ITEM_PICKUP: &str = "entity.item.pickup";
pub const GENERIC_BURN: &str = "entity.generic.burn";
pub const GENERIC_EXTINGUISH_FIRE: &str = "entity.generic.extinguish_fire";
pub const BUCKET_FILL: &str = "item.bucket.fill";
pub const BUCKET_FILL_LAVA: &str = "item.bucket.fill_lava";
pub const BUCKET_EMPTY: &str = "item.bucket.empty";
pub const BUCKET_EMPTY_LAVA: &str = "item.bucket.empty_lava";
pub const WATER_AMBIENT: &str = "block.water.ambient";
pub const LAVA_AMBIENT: &str = "block.lava.ambient";
pub const LAVA_POP: &str = "block.lava.pop";
pub const LAVA_EXTINGUISH: &str = "block.lava.extinguish";
pub const AMBIENT_CAVE: &str = "ambient.cave";
pub const AMBIENT_UNDERWATER_ENTER: &str = "ambient.underwater.enter";
pub const AMBIENT_UNDERWATER_EXIT: &str = "ambient.underwater.exit";
pub const AMBIENT_UNDERWATER_LOOP: &str = "ambient.underwater.loop";
pub const AMBIENT_UNDERWATER_LOOP_ADDITIONS: &str = "ambient.underwater.loop.additions";
pub const AMBIENT_UNDERWATER_LOOP_ADDITIONS_RARE: &str = "ambient.underwater.loop.additions.rare";
pub const AMBIENT_UNDERWATER_LOOP_ADDITIONS_ULTRA_RARE: &str =
    "ambient.underwater.loop.additions.ultra_rare";
pub const MUSIC_MENU: &str = "music.menu";
pub const MUSIC_GAME: &str = "music.game";
pub const MUSIC_CREATIVE: &str = "music.creative";

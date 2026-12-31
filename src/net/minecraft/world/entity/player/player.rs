//! Partial port of `net/minecraft/world/entity/player/Player`
//! — C6, TESTED_PARTIAL. Decompiled individually +
//! bytecode-checked 2026-12-30. Subset: dimensions/eye from
//! EntityTypes.PLAYER (sized 0.6F x 1.8F, eyeHeight 1.62F),
//! createAttributes movement speed 0.1F, standing eye height.
//! Inventory, abilities, pose/crouch system, sleep, food,
//! experience deferred. C7 adds reach/destroy-speed/
//! correct-tool subset (evidence_c7.py).

use crate::net::minecraft::world::entity::entity::Entity;
use crate::net::minecraft::world::phys::vec3::Vec3;

pub const WIDTH: f32 = 0.6;
pub const HEIGHT: f32 = 1.8;
pub const EYE_HEIGHT: f32 = 1.62;
/// Player.createAttributes MOVEMENT_SPEED override.
pub const MOVEMENT_SPEED: f32 = 0.1;

pub fn create_entity(position: Vec3) -> Entity {
    Entity::new(position, WIDTH, HEIGHT, EYE_HEIGHT)
}

/// G9 swim pose dimensions (Avatar): swimming 0.6 x 0.6,
/// eye 0.4; standing 0.6 x 1.8, eye 1.62.
pub const SWIM_HEIGHT: f32 = 0.6;
pub const SWIM_EYE_HEIGHT: f32 = 0.4;
/// Death message key for drowning (LivingEntity.baseTick).
pub const DEATH_MESSAGE_DROWN: &str = "death.attack.drown";
/// G10 death message keys: damage_type/lava.json
/// message_id "lava", on_fire.json message_id "onFire"
/// (exhaustion 0.1 / 0.0, scaling
/// when_caused_by_living_non_player: no difficulty
/// scaling for these sources).
pub const DEATH_MESSAGE_LAVA: &str = "death.attack.lava";
pub const DEATH_MESSAGE_ON_FIRE: &str = "death.attack.onFire";
pub const EXHAUSTION_LAVA: f32 = 0.1;

/// OG Entity.getLookAngle / calculateViewVector:
/// x = -sin(yaw)cos(pitch), y = -sin(pitch),
/// z = cos(yaw)cos(pitch) (degrees).
pub fn get_look_angle(y_rot: f32, x_rot: f32) -> Vec3 {
    let pitch = x_rot * (std::f32::consts::PI / 180.0);
    let yaw = -y_rot * (std::f32::consts::PI / 180.0);
    let cos_yaw = yaw.cos();
    let sin_yaw = yaw.sin();
    let cos_pitch = pitch.cos();
    let sin_pitch = pitch.sin();
    Vec3::new(
        (sin_yaw * cos_pitch) as f64,
        (-sin_pitch) as f64,
        (cos_yaw * cos_pitch) as f64,
    )
}

/// C7 Player.DEFAULT_BLOCK_INTERACTION_RANGE = 4.5F.
pub const DEFAULT_BLOCK_INTERACTION_RANGE: f32 = 4.5;
/// C7 Player.DEFAULT_ENTITY_INTERACTION_RANGE = 3.0F.
pub const DEFAULT_ENTITY_INTERACTION_RANGE: f32 = 3.0;

/// C7 Player.getDestroySpeed subset (evidence_c7.py): selected
/// item speed (starter hand/block items 1.0, no tool component),
/// mining efficiency only when speed > 1, dig-speed/fatigue
/// effects deferred (no effects in scope, multipliers 1),
/// block-break-speed attribute, submerged factor, /5 airborne.
pub fn get_destroy_speed(
    item_speed: f32,
    mining_efficiency: f64,
    block_break_speed: f64,
    eyes_in_water: bool,
    submerged_mining_speed: f64,
    on_ground: bool,
) -> f32 {
    let mut speed = item_speed;
    if speed > 1.0 {
        speed += mining_efficiency as f32;
    }
    speed *= block_break_speed as f32;
    if eyes_in_water {
        speed *= submerged_mining_speed as f32;
    }
    if !on_ground {
        speed /= 5.0;
    }
    speed
}

/// C7 Player.hasCorrectToolForDrops subset: true when the block
/// does not require a correct tool; starter items have no tool
/// component, so requires-correct-tool blocks are always false
/// by hand/block item.
pub fn has_correct_tool_for_drops(
    requires_correct_tool: bool,
    item_has_correct_tool: bool,
) -> bool {
    !requires_correct_tool || item_has_correct_tool
}

/// C7 block reach: eye to hit point strictly closer than the
/// block interaction range (OG closerThan, strict).
pub fn can_interact_with_block(
    eye: Vec3,
    hit_location: Vec3,
    block_interaction_range: f64,
) -> bool {
    eye.closer_than(hit_location, block_interaction_range)
}

/// G3 Player experience/score subset (evidence_g3.py):
/// fields experienceLevel/totalExperience/experienceProgress
/// and score (DATA_SCORE_ID) live on LocalPlayer by
/// composition, as inventory/abilities already do. XP gain
/// sources (orbs, smelting, breeding...) do not exist yet;
/// giveExperiencePoints is ported so state/bar/persistence
/// are real, and nothing grants fake XP in G3.
pub const DEFAULT_EXPERIENCE_LEVEL: i32 = 0;
pub const DEFAULT_TOTAL_EXPERIENCE: i32 = 0;
pub const DEFAULT_SCORE: i32 = 0;

/// OG getXpNeededForNextLevel: level >= 30 ->
/// 112 + (level-30)*9; >= 15 -> 37 + (level-15)*5;
/// else 7 + level*2.
pub fn get_xp_needed_for_next_level(experience_level: i32) -> i32 {
    if experience_level >= 30 {
        112 + (experience_level - 30) * 9
    } else if experience_level >= 15 {
        37 + (experience_level - 15) * 5
    } else {
        7 + experience_level * 2
    }
}

/// OG giveExperienceLevels amount application (level-up
/// sound deferred: no audio system). Returns the new
/// (level, progress, total) after the negative clamp.
pub fn give_experience_levels(
    level: i32,
    progress: f32,
    total: i32,
    amount: i32,
) -> (i32, f32, i32) {
    let mut level = level.saturating_add(amount);
    let (mut progress, mut total) = (progress, total);
    if level < 0 {
        level = 0;
        progress = 0.0;
        total = 0;
    }
    (level, progress, total)
}

/// OG giveExperiencePoints (score increase is the caller's,
/// OG increaseScore(i) first): progress += i / needed,
/// total clamped 0..i32::MAX, level down/up loops exact.
pub fn give_experience_points(
    level: i32,
    progress: f32,
    total: i32,
    points: i32,
) -> (i32, f32, i32) {
    let (mut level, mut progress, mut total) = (level, progress, total);
    progress += points as f32 / get_xp_needed_for_next_level(level) as f32;
    total = (total as i64 + points as i64).clamp(0, i32::MAX as i64) as i32;
    while progress < 0.0 {
        let remaining = progress * get_xp_needed_for_next_level(level) as f32;
        if level > 0 {
            (level, _, total) = give_experience_levels(level, progress, total, -1);
            progress = 1.0 + remaining / get_xp_needed_for_next_level(level) as f32;
        } else {
            (level, _, total) = give_experience_levels(level, progress, total, -1);
            progress = 0.0;
        }
    }
    while progress >= 1.0 {
        progress = (progress - 1.0) * get_xp_needed_for_next_level(level) as f32;
        (level, progress, total) = give_experience_levels(level, progress, total, 1);
        progress /= get_xp_needed_for_next_level(level) as f32;
    }
    (level, progress, total)
}

/// G3 exhaustion sources wired (FoodConstants values):
/// ServerPlayer.jumpFromGround sprint/normal, sprint
/// movement checkMovementStatistics, Block.playerDestroy.
pub const EXHAUSTION_JUMP: f32 = 0.05;
pub const EXHAUSTION_SPRINT_JUMP: f32 = 0.2;
pub const EXHAUSTION_MINE: f32 = 0.005;
pub const EXHAUSTION_SPRINT_PER_CM: f32 = 0.1;

/// Death-message lang keys for the G3 damage sources
/// (CombatTracker subset): unassisted fall uses
/// FellFromLocation.GENERIC, starvation the damage-type
/// message. `%1$s` is the player name.
pub const DEATH_MESSAGE_FALL: &str = "death.fell.accident.generic";
pub const DEATH_MESSAGE_STARVE: &str = "death.attack.starve";
pub const DEATH_MESSAGE_GENERIC: &str = "death.attack.generic";

/// G5 Player.hasInfiniteMaterials / preventsBlockDrops:
/// abilities.instabuild.
pub fn has_infinite_materials(abilities: &super::abilities::Abilities) -> bool {
    abilities.instabuild
}
pub fn prevents_block_drops(abilities: &super::abilities::Abilities) -> bool {
    abilities.instabuild
}
/// G5 Player.canDropItems: always true (spectator
/// override deferred; spectator not selectable).
pub fn can_drop_items() -> bool {
    true
}
/// G5 Player.getFlyingSpeed: flying -> flyingSpeed
/// (x2 sprinting); else sprint 0.025999999F / 0.02F.
pub fn get_flying_speed(abilities: &super::abilities::Abilities, sprinting: bool) -> f32 {
    if abilities.flying {
        if sprinting {
            abilities.get_flying_speed() * 2.0
        } else {
            abilities.get_flying_speed()
        }
    } else if sprinting {
        0.025999999
    } else {
        0.02
    }
}
/// G5 LocalPlayer creative-flight vertical input:
/// inputYa (jump +1, shift -1) * flyingSpeed * 3.0F
/// added to delta movement each tick while flying.
pub fn flying_vertical_delta(abilities: &super::abilities::Abilities, input_ya: i32) -> f64 {
    input_ya as f64 * abilities.get_flying_speed() as f64 * 3.0
}
/// G5 double-jump window: jumpTriggerTime = 7 ticks
/// (LocalPlayer.aiStep), decremented in Player.aiStep.
pub const JUMP_TRIGGER_TIME: i32 = 7;

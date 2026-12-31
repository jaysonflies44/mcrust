//! Port of `net.minecraft.world.entity.ExperienceOrb`
//! — H damage/death, TESTED_PARTIAL (tests/h_damage.rs).
//! Decompiled individually + bytecode-checked
//! 2026-12-31 (research/decompiled/h_damage, local
//! only); EntityTypes.EXPERIENCE_ORB sized(0.5, 0.5)
//! from bytecode.
//!
//! Subset: award value splitting (getExperienceValue
//! ladder), ctor random delta, gravity 0.03, air drag
//! 0.98 (ground: * block friction), ground bounce
//! vel.y = -fallSpeed*0.4, followNearbyPlayer magnet
//! (range 8, power (1-dist/8)^2 * 0.1 toward
//! eyeHeight/2), age discard at 6000, getIcon ladder,
//! playerTouch (takeXpDelay 2, count--), merge
//! predicates. Deferred: rendering
//! (ExperienceOrbRenderer), platform entity list /
//! tick wiring, water/lava movement, mending repair,
//! tryMergeToExisting area grouping (award spawns
//! fresh orbs; scanForMerges merge still ported).

use super::entity::CollisionWorld;
use crate::net::minecraft::util::random_source::RandomSource;
use crate::net::minecraft::world::phys::aabb::Aabb;
use crate::net::minecraft::world::phys::vec3::Vec3;

/// EntityTypes.EXPERIENCE_ORB sized(0.5, 0.5).
pub const WIDTH: f32 = 0.5;
pub const HEIGHT: f32 = 0.5;
/// OG getDefaultGravity.
pub const GRAVITY: f64 = 0.03;
/// OG getAirDrag.
pub const AIR_DRAG: f64 = 0.98;
/// OG LIFETIME.
pub const LIFETIME_TICKS: i32 = 6000;
/// OG MAX_FOLLOW_DIST.
pub const MAX_FOLLOW_DIST: f64 = 8.0;
/// OG ENTITY_SCAN_PERIOD (merge scan tick % 20 == 1).
pub const ENTITY_SCAN_PERIOD: i32 = 20;
/// OG DEFAULT_HEALTH.
pub const DEFAULT_HEALTH: i32 = 5;

#[derive(Clone, Debug)]
pub struct ExperienceOrb {
    pub position: Vec3,
    pub position_o: Vec3,
    pub delta_movement: Vec3,
    pub on_ground: bool,
    pub age: i32,
    pub health: i32,
    pub count: i32,
    value: i32,
    pub tick_count: i32,
    pub removed: bool,
    /// OG Entity id (merge grouping (id diff) % 40).
    pub id: i32,
    /// Set by tick: OG scanForMerges due this tick
    /// (tickCount % 20 == 1).
    pub merge_scan_due: bool,
}

impl ExperienceOrb {
    /// OG ctor (level, pos, roughly=ZERO, value) server
    /// branch: deltaMovement = ((rand*0.2-0.1)*2,
    /// rand*0.2*2, (rand*0.2-0.1)*2). The roughly
    /// direction flip / unstuck branches need a
    /// non-zero rough direction (awardWithDirection);
    /// death award passes ZERO.
    pub fn new(position: Vec3, value: i32, random: &mut dyn RandomSource) -> Self {
        Self {
            position,
            position_o: position,
            delta_movement: Vec3::new(
                (random.next_double() * 0.2 - 0.1) * 2.0,
                random.next_double() * 0.2 * 2.0,
                (random.next_double() * 0.2 - 0.1) * 2.0,
            ),
            on_ground: false,
            age: 0,
            health: DEFAULT_HEALTH,
            count: 1,
            value,
            tick_count: 0,
            removed: false,
            id: 0,
            merge_scan_due: false,
        }
    }

    pub fn get_value(&self) -> i32 {
        self.value
    }

    /// OG award(level, pos, amount) splitting: while
    /// amount > 0, peel getExperienceValue(amount) into
    /// a fresh orb (tryMergeToExisting deferred, see
    /// module docs).
    pub fn award(
        position: Vec3,
        mut amount: i32,
        random: &mut dyn RandomSource,
    ) -> Vec<ExperienceOrb> {
        let mut orbs = Vec::new();
        while amount > 0 {
            let new_count = get_experience_value(amount);
            amount -= new_count;
            orbs.push(ExperienceOrb::new(position, new_count, random));
        }
        orbs
    }

    pub fn get_bounding_box(&self) -> Aabb {
        let half = WIDTH as f64 / 2.0;
        Aabb::new(
            self.position.x - half,
            self.position.y,
            self.position.z - half,
            self.position.x + half,
            self.position.y + HEIGHT as f64,
            self.position.z + half,
        )
    }

    /// OG getIcon ladder (renderer sprite index).
    pub fn get_icon(&self) -> i32 {
        icon_for_value(self.value)
    }

    /// OG canMerge(orb, id, value): not removed,
    /// (orb.id - id) % 40 == 0, same value. Java %
    /// keeps the dividend sign; Rust % matches.
    pub fn can_merge(&self, other: &ExperienceOrb) -> bool {
        !other.removed
            && (other.id - self.id) % 40 == 0
            && other.value == self.value
            && !std::ptr::eq(self, other)
    }

    /// OG merge(orb): count += orb.count, age =
    /// min(age, orb.age), orb discarded.
    pub fn merge(&mut self, other: &mut ExperienceOrb) {
        self.count += other.count;
        self.age = self.age.min(other.age);
        other.removed = true;
    }

    /// OG playerTouch subset: only when the player's
    /// takeXpDelay == 0; sets it to 2, returns the XP
    /// value to grant (mending repair deferred, so the
    /// full value is granted), count-- and discard at
    /// 0. None when the delay blocks pickup.
    pub fn player_touch(&mut self, take_xp_delay: &mut i32) -> Option<i32> {
        if *take_xp_delay != 0 || self.removed {
            return None;
        }
        *take_xp_delay = 2;
        let value = self.value;
        self.count -= 1;
        if self.count == 0 {
            self.removed = true;
        }
        Some(value)
    }

    /// One tick (server subset): gravity, follow
    /// player magnet, axis-separated full-cube move,
    /// drag/friction, bounce, age. `player` is
    /// (position, eye_height, spectator, dead) of the
    /// nearest player candidate, or None. Returns false
    /// when discarded (age 6000).
    pub fn tick(
        &mut self,
        world: &dyn CollisionWorld,
        player: Option<(Vec3, f32, bool, bool)>,
    ) -> bool {
        self.tick_count += 1;
        self.position_o = self.position;
        // applyGravity (not eye-in-water / colliding
        // subsets; fluid movement deferred).
        self.delta_movement.y -= GRAVITY;
        self.merge_scan_due = self.tick_count % ENTITY_SCAN_PERIOD == 1;
        self.follow_nearby_player(player);
        let fall_speed = self.delta_movement.y;
        let vertical_collision_below = self.move_axis_separated(world);
        let friction = if self.on_ground {
            AIR_DRAG
                * world.block_friction(
                    self.position.x.floor() as i32,
                    (self.position.y - 0.01).floor() as i32,
                    self.position.z.floor() as i32,
                ) as f64
        } else {
            AIR_DRAG
        };
        self.delta_movement = self.delta_movement.scale(friction);
        if vertical_collision_below && fall_speed < -GRAVITY {
            self.delta_movement.y = -fall_speed * 0.4;
        }
        self.age += 1;
        if self.age >= LIFETIME_TICKS {
            self.removed = true;
            return false;
        }
        true
    }

    /// OG followNearbyPlayer: nearest non-spectator,
    /// non-dead player within 8 (distanceToSqr <= 64
    /// keeps following; getNearestPlayer range 8);
    /// delta toward (x, y + eyeHeight/2, z), power =
    /// 1 - dist/8, addDeltaMovement(normalize *
    /// power^2 * 0.1).
    fn follow_nearby_player(&mut self, player: Option<(Vec3, f32, bool, bool)>) {
        let Some((pos, eye_height, spectator, dead)) = player else {
            return;
        };
        if spectator || dead {
            return;
        }
        if self.position.distance_to_sqr(pos) > MAX_FOLLOW_DIST * MAX_FOLLOW_DIST {
            return;
        }
        let delta = Vec3::new(
            pos.x - self.position.x,
            pos.y + eye_height as f64 / 2.0 - self.position.y,
            pos.z - self.position.z,
        );
        let length = delta.length_sqr();
        let power = 1.0 - length.sqrt() / MAX_FOLLOW_DIST;
        self.delta_movement = self
            .delta_movement
            .add(delta.normalize().scale(power * power * 0.1));
    }

    /// Axis-separated full-cube move (starter collision
    /// subset, ItemEntity precedent). Returns
    /// verticalCollisionBelow.
    fn move_axis_separated(&mut self, world: &dyn CollisionWorld) -> bool {
        let half = WIDTH as f64 / 2.0;
        let mut pos = self.position;
        let mut vel = self.delta_movement;
        let mut on_ground = false;
        let mut vertical_collision_below = false;
        for axis in 0..3 {
            let delta = [vel.x, vel.y, vel.z][axis];
            if delta == 0.0 {
                continue;
            }
            let mut next = pos;
            match axis {
                0 => next.x += delta,
                1 => next.y += delta,
                _ => next.z += delta,
            }
            let min = Vec3::new(next.x - half, next.y, next.z - half);
            let max = Vec3::new(next.x + half, next.y + HEIGHT as f64, next.z + half);
            let mut blocked = false;
            let mut clamp_to: Option<f64> = None;
            for bx in min.x.floor() as i32..=(max.x - 1e-7).floor() as i32 {
                for by in min.y.floor() as i32..=(max.y - 1e-7).floor() as i32 {
                    for bz in min.z.floor() as i32..=(max.z - 1e-7).floor() as i32 {
                        if world.is_solid(bx, by, bz) {
                            blocked = true;
                            let face = match (axis, delta > 0.0) {
                                (0, true) => bx as f64 - half,
                                (0, false) => bx as f64 + 1.0 + half,
                                (1, true) => by as f64 - HEIGHT as f64,
                                (1, false) => by as f64 + 1.0,
                                (2, true) => bz as f64 - half,
                                _ => bz as f64 + 1.0 + half,
                            };
                            clamp_to = Some(match clamp_to {
                                None => face,
                                Some(prev) => {
                                    if delta > 0.0 {
                                        prev.min(face)
                                    } else {
                                        prev.max(face)
                                    }
                                }
                            });
                        }
                    }
                }
            }
            if blocked {
                if let Some(face) = clamp_to {
                    match axis {
                        0 => {
                            next.x = face;
                            vel.x = 0.0;
                        }
                        1 => {
                            next.y = face;
                            if delta < 0.0 {
                                on_ground = true;
                                vertical_collision_below = true;
                            }
                            vel.y = 0.0;
                        }
                        _ => {
                            next.z = face;
                            vel.z = 0.0;
                        }
                    }
                }
            }
            pos = next;
        }
        self.position = pos;
        self.on_ground = on_ground;
        self.delta_movement = vel;
        vertical_collision_below
    }
}

/// OG getExperienceValue ladder.
pub fn get_experience_value(max_value: i32) -> i32 {
    if max_value >= 2477 {
        2477
    } else if max_value >= 1237 {
        1237
    } else if max_value >= 617 {
        617
    } else if max_value >= 307 {
        307
    } else if max_value >= 149 {
        149
    } else if max_value >= 73 {
        73
    } else if max_value >= 37 {
        37
    } else if max_value >= 17 {
        17
    } else if max_value >= 7 {
        7
    } else if max_value >= 3 {
        3
    } else {
        1
    }
}

/// OG getIcon ladder (same thresholds, index form).
pub fn icon_for_value(value: i32) -> i32 {
    if value >= 2477 {
        10
    } else if value >= 1237 {
        9
    } else if value >= 617 {
        8
    } else if value >= 307 {
        7
    } else if value >= 149 {
        6
    } else if value >= 73 {
        5
    } else if value >= 37 {
        4
    } else if value >= 17 {
        3
    } else if value >= 7 {
        2
    } else if value >= 3 {
        1
    } else {
        0
    }
}

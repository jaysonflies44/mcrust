#![allow(clippy::doc_lazy_continuation)]
//! H ItemEntity merge/pickup exact-OG fixtures.
//! Traced 2026-12-31 from individually decompiled
//! ItemEntity/Player/LivingEntity/Block (26.4.1)
//! + javap bytecode (inflate 0.5/0/0.5 merge search,
//! inflate 1/0.5/1 pickup area, areMergable total
//! refusal, rate moved?2:40). Transcription-derived,
//! not a Java oracle.

use mcrust::net::minecraft::world::entity::entity::CollisionWorld;
use mcrust::net::minecraft::world::entity::item::item_entity::{ItemEntity, MergeOutcome};
use mcrust::net::minecraft::world::entity::player::inventory::Inventory;
use mcrust::net::minecraft::world::item::item_stack::ItemStack;
use mcrust::net::minecraft::world::item::items;
use mcrust::net::minecraft::world::phys::aabb::Aabb;
use mcrust::net::minecraft::world::phys::vec3::Vec3;

fn stack(item: i32, count: i32) -> ItemStack {
    ItemStack::new(item, count)
}
fn ent(x: f64, y: f64, z: f64, item: i32, count: i32) -> ItemEntity {
    ItemEntity::new(Vec3::new(x, y, z), stack(item, count))
}

struct FlatWorld;
impl CollisionWorld for FlatWorld {
    fn is_solid(&self, _x: i32, y: i32, _z: i32) -> bool {
        y < 64
    }
    fn block_friction(&self, _x: i32, _y: i32, _z: i32) -> f32 {
        0.6
    }
}

#[test]
fn merge_direction_and_inheritance() {
    // Smaller other merges into self.
    let mut a = ent(0.5, 64.0, 0.5, items::SAND, 50);
    let mut b = ent(0.6, 64.0, 0.5, items::SAND, 10);
    a.pickup_delay = 3;
    b.pickup_delay = 17;
    a.age = 900;
    b.age = 100;
    assert_eq!(a.try_to_merge(&mut b), MergeOutcome::OtherRemoved);
    assert_eq!(a.get_item().get_count(), 60);
    assert!(b.removed);
    // OG: pickupDelay = max, age = min.
    assert_eq!(a.pickup_delay, 17);
    assert_eq!(a.age, 100);

    // Equal counts: self merges into OTHER (other
    // position survives), 32+32 = 64 exactly.
    let mut a = ent(0.5, 64.0, 0.5, items::DIRT, 32);
    let mut b = ent(0.9, 64.0, 0.5, items::DIRT, 32);
    a.pickup_delay = 25;
    b.age = 5000;
    a.age = 7;
    assert_eq!(a.try_to_merge(&mut b), MergeOutcome::SelfRemoved);
    assert!(a.removed);
    assert_eq!(b.get_item().get_count(), 64);
    assert_eq!(b.position.x, 0.9);
    assert_eq!(b.pickup_delay, 25);
    assert_eq!(b.age, 7);
}

#[test]
fn merge_refusals() {
    // Total over maxStackSize: no partial merge.
    let mut a = ent(0.5, 64.0, 0.5, items::SAND, 60);
    let mut b = ent(0.6, 64.0, 0.5, items::SAND, 10);
    assert_eq!(a.try_to_merge(&mut b), MergeOutcome::None);
    assert_eq!(a.get_item().get_count(), 60);
    assert_eq!(b.get_item().get_count(), 10);
    // 63+1 merges, 64+1 does not (count < max).
    let mut a = ent(0.5, 64.0, 0.5, items::SAND, 63);
    let mut b = ent(0.6, 64.0, 0.5, items::SAND, 1);
    assert_eq!(a.try_to_merge(&mut b), MergeOutcome::OtherRemoved);
    assert_eq!(a.get_item().get_count(), 64);
    let mut a = ent(0.5, 64.0, 0.5, items::SAND, 64);
    let mut b = ent(0.6, 64.0, 0.5, items::SAND, 1);
    assert_eq!(a.try_to_merge(&mut b), MergeOutcome::None);
    // Different item.
    let mut a = ent(0.5, 64.0, 0.5, items::SAND, 1);
    let mut b = ent(0.6, 64.0, 0.5, items::DIRT, 1);
    assert_eq!(a.try_to_merge(&mut b), MergeOutcome::None);
    // Target mismatch.
    let mut a = ent(0.5, 64.0, 0.5, items::SAND, 1);
    let mut b = ent(0.6, 64.0, 0.5, items::SAND, 1);
    a.set_target(Some(42));
    assert_eq!(a.try_to_merge(&mut b), MergeOutcome::None);
    b.set_target(Some(42));
    assert_ne!(a.try_to_merge(&mut b), MergeOutcome::None);
    // isMergable gates: never-pickup, infinite
    // lifetime, age >= 6000.
    for setup in 0..3 {
        let mut a = ent(0.5, 64.0, 0.5, items::SAND, 1);
        let mut b = ent(0.6, 64.0, 0.5, items::SAND, 1);
        match setup {
            0 => a.set_never_pick_up(),
            1 => b.set_unlimited_lifetime(),
            _ => a.age = 6000,
        }
        assert_eq!(a.try_to_merge(&mut b), MergeOutcome::None, "setup {setup}");
    }
}

#[test]
fn merge_search_range_exact() {
    // bbox 0.25 wide, inflate(0.5,0,0.5): centre
    // distance < 0.75 horizontally, < 0.25 vertically
    // (strict AABB intersect; touching is out).
    let a = ent(0.0, 64.0, 0.0, items::SAND, 1);
    assert!(a.in_merge_range(&ent(0.74, 64.0, 0.0, items::SAND, 1)));
    assert!(!a.in_merge_range(&ent(0.75, 64.0, 0.0, items::SAND, 1)));
    assert!(!a.in_merge_range(&ent(0.76, 64.0, 0.0, items::SAND, 1)));
    assert!(a.in_merge_range(&ent(0.0, 64.24, 0.0, items::SAND, 1)));
    assert!(!a.in_merge_range(&ent(0.0, 64.25, 0.0, items::SAND, 1)));
    assert!(!a.in_merge_range(&ent(0.0, 64.3, 0.0, items::SAND, 1)));
    assert!(a.in_merge_range(&ent(0.0, 64.0, -0.74, items::SAND, 1)));
}

#[test]
fn merge_schedule_rates() {
    // Resting (no block move): due every 40 ticks.
    let mut e = ent(0.5, 64.0, 0.5, items::SAND, 1);
    e.on_ground = true;
    e.tick_count = 39;
    assert!(e.tick(&FlatWorld));
    assert!(e.merge_due, "tick 40 resting due");
    assert!(e.tick(&FlatWorld));
    assert!(!e.merge_due, "tick 41 resting not due");

    // Crossing a block boundary: rate 2.
    let mut e = ent(0.5, 65.01, 0.5, items::SAND, 1);
    e.delta_movement = Vec3::new(0.0, -0.1, 0.0);
    e.tick_count = 1;
    assert!(e.tick(&FlatWorld));
    assert!(e.position.y < 65.0);
    assert!(e.merge_due, "tick 2 moved due");
    // Full stack is not mergable even when due.
    let mut e = ent(0.5, 64.0, 0.5, items::SAND, 64);
    e.on_ground = true;
    e.tick_count = 39;
    assert!(e.tick(&FlatWorld));
    assert!(!e.merge_due);
}

#[test]
fn pickup_area_exact_no_magnet() {
    // Player box 0.6x1.8 at origin feet y=64,
    // inflate(1,0.5,1): x/z [-1.3,1.3], y [63.5,66.3].
    let player = Aabb::new(-0.3, 64.0, -0.3, 0.3, 65.8, 0.3);
    // Item half-width 0.125: centre 1.42 in, 1.43 out.
    assert!(ent(1.42, 64.0, 0.0, items::SAND, 1).in_player_pickup_area(player));
    assert!(!ent(1.43, 64.0, 0.0, items::SAND, 1).in_player_pickup_area(player));
    assert!(ent(0.0, 64.0, -1.42, items::SAND, 1).in_player_pickup_area(player));
    assert!(!ent(0.0, 64.0, -1.43, items::SAND, 1).in_player_pickup_area(player));
    // Vertical: item height 0.25, feet 66.29 in,
    // 66.3 touching out; feet 63.26 in, 63.25 out.
    assert!(ent(0.0, 66.29, 0.0, items::SAND, 1).in_player_pickup_area(player));
    assert!(!ent(0.0, 66.3, 0.0, items::SAND, 1).in_player_pickup_area(player));
    assert!(ent(0.0, 63.26, 0.0, items::SAND, 1).in_player_pickup_area(player));
    assert!(!ent(0.0, 63.25, 0.0, items::SAND, 1).in_player_pickup_area(player));

    // No magnet: ticking beside the player never
    // steers velocity toward them (gravity+drag only).
    let mut e = ent(1.2, 66.0, 0.0, items::SAND, 1);
    assert!(e.tick(&FlatWorld));
    assert_eq!(e.delta_movement.x, 0.0);
    assert_eq!(e.delta_movement.z, 0.0);
    assert!((e.delta_movement.y - (-0.04 * 0.98)).abs() < 1e-12);
}

#[test]
fn pickup_delay_by_source_and_touch() {
    // Block break / spawnAtLocation: delay 10.
    let e = ItemEntity::pop_resource(
        (10, 64, -3),
        stack(items::DIRT, 1),
        (0.25, -0.25, 0.0),
        (0.5, 0.5, 0.25),
    );
    assert_eq!(e.pickup_delay, 10);
    assert!((e.position.x - 10.75).abs() < 1e-9);
    assert!((e.position.y - (64.5 - 0.25 - 0.125)).abs() < 1e-9);
    assert!((e.position.z - (-2.5)).abs() < 1e-9);
    // Ctor delta: rand 0.5 -> 0, y 0.2; bob 0.25*2PI.
    assert!(e.delta_movement.x.abs() < 1e-12);
    assert_eq!(e.delta_movement.y, 0.2);
    assert!((e.bob_offs - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
    let e = ItemEntity::spawn_at_location(
        Vec3::new(0.5, 65.0, 0.5),
        stack(items::DIRT, 1),
        (1.0, 0.0, 0.0),
    );
    assert_eq!(e.pickup_delay, 10);
    assert!((e.delta_movement.x - 0.1).abs() < 1e-12);
    assert!((e.delta_movement.z - (-0.1)).abs() < 1e-12);

    // Death dropAll (randomly): delay 40, pow/dir vel.
    let e =
        ItemEntity::dropped_randomly(Vec3::new(0.5, 65.62, 0.5), stack(items::DIRT, 1), 1.0, 0.0);
    assert_eq!(e.pickup_delay, 40);
    assert!((e.position.y - 65.32).abs() < 1e-9);
    assert!(e.delta_movement.x.abs() < 1e-9);
    assert_eq!(e.delta_movement.y, 0.2);
    assert!((e.delta_movement.z - 0.5).abs() < 1e-9);

    // Hand drop: delay 40 (covered in g4 too).
    let mut e = ItemEntity::thrown_from_hand(
        Vec3::new(0.5, 65.62, 0.5),
        0.0,
        0.0,
        stack(items::DIRT, 3),
        (0.0, 0.0, 0.0),
    );
    assert_eq!(e.pickup_delay, 40);
    // Touch blocked while delay > 0, counts down.
    let mut inv = Inventory::new();
    assert!(!e.player_touch(&mut inv));
    e.set_no_pick_up_delay();
    assert!(e.player_touch(&mut inv));
    assert!(e.removed);
    assert_eq!(inv.get_item(0).get_count(), 3);

    // Targeted item: only that player.
    let mut e = ent(0.5, 64.0, 0.5, items::DIRT, 1);
    e.set_target(Some(7));
    let mut inv = Inventory::new();
    assert!(!e.player_touch(&mut inv));
    assert!(!e.player_touch_as(&mut inv, Some(8)));
    assert!(e.player_touch_as(&mut inv, Some(7)));

    // Partial pickup: inventory nearly full, leftover
    // stays in the entity.
    let mut inv = Inventory::new();
    for slot in 0..36 {
        inv.set_item(slot, stack(items::STONE, 64));
    }
    inv.set_item(0, stack(items::DIRT, 60));
    let mut e = ent(0.5, 64.0, 0.5, items::DIRT, 10);
    assert!(e.player_touch(&mut inv));
    assert_eq!(inv.get_item(0).get_count(), 64);
    assert_eq!(e.get_item().get_count(), 6);
    assert!(!e.removed);
}

#[test]
fn physics_and_render_values() {
    // Airborne: gravity 0.04 then drag 0.98 all axes.
    let mut e = ent(0.5, 70.0, 0.5, items::SAND, 1);
    e.delta_movement = Vec3::new(0.5, 0.0, -0.5);
    assert!(e.tick(&FlatWorld));
    assert!((e.delta_movement.x - 0.49).abs() < 1e-12);
    assert!((e.delta_movement.z - (-0.49)).abs() < 1e-12);
    // Lifespan 6000, infinite lifetime exempt.
    let mut e = ent(0.5, 64.0, 0.5, items::SAND, 1);
    e.age = 5999;
    assert!(!e.tick(&FlatWorld));
    let mut e = ent(0.5, 64.0, 0.5, items::SAND, 1);
    e.set_unlimited_lifetime();
    assert!(e.tick(&FlatWorld));
    assert_eq!(e.age, -32768);
    // Spin/bob use ageInTicks (tickCount+partial).
    assert!((ItemEntity::get_spin(20.0, 0.5) - 1.5).abs() < 1e-6);
    assert!((ItemEntity::bob_height(0.0, 0.0) - 0.1).abs() < 1e-6);
    let peak = ItemEntity::bob_height(0.0, std::f32::consts::FRAC_PI_2);
    assert!((peak - 0.2).abs() < 1e-6);
}

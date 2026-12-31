//! Port of `net/minecraft/world/level/levelgen/feature/TreeFeature`
//! with Straight/Fancy/Poplar trunk placers and
//! Blob/Fancy/Spruce/Poplar foliage placers +
//! TwoLayersFeatureSize — G8 + J, TESTED_PARTIAL.
//! Decompiled individually 2026-12-31 (PoplarTrunkPlacer,
//! PoplarFoliagePlacer, SpruceFoliagePlacer,
//! PlaceOnGroundDecorator, FallenTreeFeature in
//! research/decompiled/g8).
//!
//! Starter-palette mapping: oak/fancy-oak/swamp-oak/spruce/
//! poplar are exact species (J adds spruce + red/orange/
//! yellow poplar with leaf-litter place_on_ground
//! decorators); birch/super-birch/jungle straight-blob trees
//! place oak log/leaves with their exact placer parameters
//! and are counted as mapped. Other decorators (beehive,
//! vines, shelf_mushroom) are omitted and counted by the
//! dispatch layer, RNG unconsumed. Leaf distance is updated
//! by BFS from trunks through placed foliage (OG
//! updateLeaves shape algorithm; same distance result for
//! the placed set). Border writes truncate + count (see
//! PlacementContext). Direction.allShuffled swap order is
//! the standard Fisher-Yates transcription (Util class not
//! individually decompiled; RNG draw count exact).

use std::collections::{HashMap, HashSet, VecDeque};

use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::core::direction::{Axis, Direction};
use crate::net::minecraft::util::mth;
use crate::net::minecraft::util::random_source::RandomSource;
use crate::net::minecraft::util::valueproviders::int_provider::IntProvider;
use crate::net::minecraft::world::level::block::state::properties::property::PropertyValue;
use crate::net::minecraft::world::level::levelgen::blockpredicates::block_predicate::block_in_tag;
use crate::net::minecraft::world::level::levelgen::heightmap::Types;
use crate::net::minecraft::world::level::levelgen::placement::placement_context::{
    DecorationReport, PlacementContext,
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TrunkPlacerKind {
    Straight,
    Fancy,
    /// PoplarTrunkPlacer(trunk_height_above_branches,
    /// branch_amount uniform min/max).
    Poplar {
        height_above_branches: i32,
        branch_min: i32,
        branch_max: i32,
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FoliagePlacerKind {
    Blob,
    Fancy,
    Spruce,
    Poplar { side_hole_chance: f32 },
}

/// FoliagePlacer.foliageHeight forms.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FoliageHeight {
    /// Blob (3) / Fancy (4) fixed heights.
    Constant(i32),
    /// Poplar height provider uniform(5, 6).
    Uniform(i32, i32),
    /// Spruce: max(4, treeHeight - trunk_height.sample),
    /// trunk_height uniform(1, 2).
    SpruceTrunk(i32, i32),
}

#[derive(Debug, Clone)]
pub struct TreeConfig {
    pub trunk: TrunkPlacerKind,
    pub base_height: i32,
    pub height_rand_a: i32,
    pub height_rand_b: i32,
    pub foliage: FoliagePlacerKind,
    pub foliage_height: FoliageHeight,
    /// FoliagePlacer radius / offset providers (constant
    /// providers consume no RNG, as OG ConstantInt).
    pub radius_provider: IntProvider,
    pub offset_provider: IntProvider,
    pub trunk_block: &'static str,
    pub foliage_block: &'static str,
    /// J: poplar leaf-litter place_on_ground decorators
    /// (tries, radius, height, max segment) in OG order.
    pub leaf_litter_decorators: &'static [(i32, i32, i32, i32)],
    /// TwoLayersFeatureSize(limit, lower, upper, min_clipped).
    pub size_limit: i32,
    pub lower_size: i32,
    pub upper_size: i32,
    pub min_clipped_height: Option<i32>,
    pub ignore_vines: bool,
}

impl TreeConfig {
    fn straight_blob(base: i32, rand_a: i32, rand_b: i32, blob_radius: i32) -> TreeConfig {
        TreeConfig {
            trunk: TrunkPlacerKind::Straight,
            base_height: base,
            height_rand_a: rand_a,
            height_rand_b: rand_b,
            foliage: FoliagePlacerKind::Blob,
            foliage_height: FoliageHeight::Constant(3),
            radius_provider: IntProvider::constant(blob_radius),
            offset_provider: IntProvider::constant(0),
            trunk_block: "oak_log",
            foliage_block: "oak_leaves",
            leaf_litter_decorators: &[],
            size_limit: 1,
            lower_size: 0,
            upper_size: 1,
            min_clipped_height: None,
            ignore_vines: true,
        }
    }

    pub fn oak() -> TreeConfig {
        TreeConfig::straight_blob(4, 2, 0, 2)
    }

    pub fn birch() -> TreeConfig {
        TreeConfig::straight_blob(5, 2, 0, 2)
    }

    pub fn super_birch() -> TreeConfig {
        TreeConfig::straight_blob(5, 2, 6, 2)
    }

    pub fn jungle_tree() -> TreeConfig {
        let mut config = TreeConfig::straight_blob(4, 8, 0, 2);
        config.ignore_vines = false;
        config
    }

    pub fn swamp_oak() -> TreeConfig {
        let mut config = TreeConfig::straight_blob(5, 3, 0, 3);
        config.ignore_vines = false;
        config
    }

    pub fn fancy_oak() -> TreeConfig {
        TreeConfig {
            trunk: TrunkPlacerKind::Fancy,
            base_height: 3,
            height_rand_a: 11,
            height_rand_b: 0,
            foliage: FoliagePlacerKind::Fancy,
            foliage_height: FoliageHeight::Constant(4),
            radius_provider: IntProvider::constant(2),
            offset_provider: IntProvider::constant(4),
            trunk_block: "oak_log",
            foliage_block: "oak_leaves",
            leaf_litter_decorators: &[],
            size_limit: 0,
            lower_size: 0,
            upper_size: 0,
            min_clipped_height: Some(4),
            ignore_vines: true,
        }
    }

    /// JAR feature/spruce.json: straight trunk 5+rand2+rand1,
    /// spruce foliage radius uniform(2,3), offset
    /// uniform(0,2), trunk_height uniform(1,2),
    /// two_layers limit 2 upper 2 (lower defaults 0).
    pub fn spruce() -> TreeConfig {
        TreeConfig {
            trunk: TrunkPlacerKind::Straight,
            base_height: 5,
            height_rand_a: 2,
            height_rand_b: 1,
            foliage: FoliagePlacerKind::Spruce,
            foliage_height: FoliageHeight::SpruceTrunk(1, 2),
            radius_provider: IntProvider::uniform(2, 3),
            offset_provider: IntProvider::uniform(0, 2),
            trunk_block: "spruce_log",
            foliage_block: "spruce_leaves",
            leaf_litter_decorators: &[],
            size_limit: 2,
            lower_size: 0,
            upper_size: 2,
            min_clipped_height: None,
            ignore_vines: true,
        }
    }

    /// JAR feature/{red,orange,yellow}_poplar_leaf_litter:
    /// poplar trunk 7+rand4, height_above_branches 4,
    /// branch_amount uniform(1,4); poplar foliage height
    /// uniform(5,6), radius weighted 5:5,6:5,7:1,8:1,
    /// offset 0, side_hole_chance 0.15; two_layers upper 2
    /// (limit defaults 1, lower 0); decorators
    /// place_on_ground(96 tries, radius 4, height 2,
    /// segments 1..3), place_on_ground(150, radius 2
    /// default, height 2, segments 1..4), shelf_mushroom
    /// 0.4 (omitted+counted by dispatch).
    pub fn poplar(foliage_block: &'static str) -> TreeConfig {
        TreeConfig {
            trunk: TrunkPlacerKind::Poplar {
                height_above_branches: 4,
                branch_min: 1,
                branch_max: 4,
            },
            base_height: 7,
            height_rand_a: 4,
            height_rand_b: 0,
            foliage: FoliagePlacerKind::Poplar {
                side_hole_chance: 0.15,
            },
            foliage_height: FoliageHeight::Uniform(5, 6),
            radius_provider: IntProvider::WeightedList(vec![
                (IntProvider::constant(5), 5),
                (IntProvider::constant(6), 5),
                (IntProvider::constant(7), 1),
                (IntProvider::constant(8), 1),
            ]),
            offset_provider: IntProvider::constant(0),
            trunk_block: "poplar_log",
            foliage_block,
            leaf_litter_decorators: &[(96, 4, 2, 3), (150, 2, 2, 4)],
            size_limit: 1,
            lower_size: 0,
            upper_size: 2,
            min_clipped_height: None,
            ignore_vines: true,
        }
    }

    fn size_at_height(&self, yo: i32) -> i32 {
        if yo < self.size_limit {
            self.lower_size
        } else {
            self.upper_size
        }
    }

    fn sample_foliage_height(&self, random: &mut dyn RandomSource, tree_height: i32) -> i32 {
        match self.foliage_height {
            FoliageHeight::Constant(height) => height,
            FoliageHeight::Uniform(min, max) => IntProvider::uniform(min, max).sample(random),
            FoliageHeight::SpruceTrunk(min, max) => {
                (tree_height - IntProvider::uniform(min, max).sample(random)).max(4)
            }
        }
    }
}

struct FoliageAttachment {
    pos: BlockPos,
    radius_offset_xz: i32,
}

fn valid_tree_pos(context: &mut PlacementContext, pos: BlockPos) -> bool {
    let name = context.block_name(pos);
    name == "air" || block_in_tag(name, "minecraft:replaceable_by_trees")
}

fn is_free(context: &mut PlacementContext, pos: BlockPos) -> bool {
    valid_tree_pos(context, pos) || block_in_tag(context.block_name(pos), "minecraft:logs")
}

fn place_below_trunk(context: &mut PlacementContext, pos: BlockPos, trunks: &mut Vec<BlockPos>) {
    // SOIL_BENEATH_TREE: provide dirt unless the block below is
    // in cannot_replace_below_tree_trunk (starter: dirt).
    let below = context.block_name(pos);
    if !block_in_tag(below, "minecraft:cannot_replace_below_tree_trunk")
        && context.set_block_by_name(pos, "dirt")
    {
        trunks.push(pos);
    }
}

fn place_log(
    context: &mut PlacementContext,
    config: &TreeConfig,
    pos: BlockPos,
    axis: Axis,
    trunks: &mut Vec<BlockPos>,
) -> bool {
    if valid_tree_pos(context, pos) {
        let block = context
            .registries
            .block_by_name(config.trunk_block)
            .expect("tree trunk block defined");
        let state = block.set_value(
            &block.default_block_state(),
            "axis",
            PropertyValue::Axis(axis),
        );
        if context.set_block(pos, state) {
            DecorationReport::count(&mut context.report.blocks_placed, config.trunk_block);
            trunks.push(pos);
            return true;
        }
    }
    false
}

fn try_place_leaf(
    context: &mut PlacementContext,
    config: &TreeConfig,
    pos: BlockPos,
    foliage: &mut Vec<BlockPos>,
    foliage_set: &mut HashSet<BlockPos>,
) -> bool {
    // Persistent leaves are never overwritten; placed leaves
    // are never persistent in worldgen.
    if valid_tree_pos(context, pos) && context.set_block_by_name(pos, config.foliage_block) {
        foliage.push(pos);
        foliage_set.insert(pos);
        true
    } else {
        false
    }
}

#[allow(clippy::too_many_arguments)] // OG placeLeavesRow shape
fn place_leaves_row(
    context: &mut PlacementContext,
    random: &mut dyn RandomSource,
    config: &TreeConfig,
    origin: BlockPos,
    current_radius: i32,
    y: i32,
    foliage: &mut Vec<BlockPos>,
    foliage_set: &mut HashSet<BlockPos>,
) {
    for dx in -current_radius..=current_radius {
        for dz in -current_radius..=current_radius {
            let skip = match config.foliage {
                FoliagePlacerKind::Blob => {
                    dx.abs() == current_radius
                        && dz.abs() == current_radius
                        && (random.next_int_bound(2) == 0 || y == 0)
                }
                FoliagePlacerKind::Fancy => {
                    mth::square_f32(dx.abs() as f32 + 0.5) + mth::square_f32(dz.abs() as f32 + 0.5)
                        > (current_radius * current_radius) as f32
                }
                // SpruceFoliagePlacer.shouldSkipLocation on
                // abs(dx)/abs(dz) (shouldSkipLocationSigned).
                FoliagePlacerKind::Spruce => {
                    dx.abs() == current_radius && dz.abs() == current_radius && current_radius > 0
                }
                FoliagePlacerKind::Poplar { .. } => unreachable!("poplar has its own row placer"),
            };
            if !skip {
                try_place_leaf(
                    context,
                    config,
                    origin.offset(dx, y, dz),
                    foliage,
                    foliage_set,
                );
            }
        }
    }
}

#[allow(clippy::too_many_arguments)] // OG createFoliage shape
fn create_foliage(
    context: &mut PlacementContext,
    random: &mut dyn RandomSource,
    config: &TreeConfig,
    attachment: &FoliageAttachment,
    foliage_height: i32,
    leaf_radius: i32,
    offset: i32,
    foliage: &mut Vec<BlockPos>,
    foliage_set: &mut HashSet<BlockPos>,
    trunks: &mut Vec<BlockPos>,
) {
    match config.foliage {
        FoliagePlacerKind::Blob => {
            let mut yo = offset;
            while yo >= offset - foliage_height {
                let current_radius =
                    (leaf_radius + attachment.radius_offset_xz - 1 - yo / 2).max(0);
                place_leaves_row(
                    context,
                    random,
                    config,
                    attachment.pos,
                    current_radius,
                    yo,
                    foliage,
                    foliage_set,
                );
                yo -= 1;
            }
        }
        FoliagePlacerKind::Fancy => {
            let mut yo = offset;
            while yo >= offset - foliage_height {
                let current_radius = leaf_radius
                    + if yo != offset && yo != offset - foliage_height {
                        1
                    } else {
                        0
                    };
                place_leaves_row(
                    context,
                    random,
                    config,
                    attachment.pos,
                    current_radius,
                    yo,
                    foliage,
                    foliage_set,
                );
                yo -= 1;
            }
        }
        // SpruceFoliagePlacer.createFoliage: radius cycles
        // 0/1, then widens by one up to leaf_radius.
        FoliagePlacerKind::Spruce => {
            let mut current_radius = random.next_int_bound(2);
            let mut max_radius = 1;
            let mut min_radius = 0;
            let mut yo = offset;
            while yo >= -foliage_height {
                place_leaves_row(
                    context,
                    random,
                    config,
                    attachment.pos,
                    current_radius,
                    yo,
                    foliage,
                    foliage_set,
                );
                if current_radius >= max_radius {
                    current_radius = min_radius;
                    min_radius = 1;
                    max_radius = (max_radius + 1).min(leaf_radius + attachment.radius_offset_xz);
                } else {
                    current_radius += 1;
                }
                yo -= 1;
            }
        }
        FoliagePlacerKind::Poplar { side_hole_chance } => {
            create_poplar_foliage(
                context,
                random,
                config,
                attachment,
                foliage_height,
                leaf_radius,
                offset,
                side_hole_chance,
                foliage,
                foliage_set,
                trunks,
            );
        }
    }
}

/// PoplarFoliagePlacer.createFoliage (rhombus rows; see
/// module docs). doubleTrunk is always false for poplar
/// attachments, foliageHeightOffset 0.
#[allow(clippy::too_many_arguments)]
fn create_poplar_foliage(
    context: &mut PlacementContext,
    random: &mut dyn RandomSource,
    config: &TreeConfig,
    attachment: &FoliageAttachment,
    foliage_height: i32,
    leaf_radius: i32,
    offset: i32,
    side_hole_chance: f32,
    foliage: &mut Vec<BlockPos>,
    foliage_set: &mut HashSet<BlockPos>,
    trunks: &mut Vec<BlockPos>,
) {
    let foliage_pos = attachment.pos.above_steps(offset);
    let current_radius = leaf_radius + attachment.radius_offset_xz - 1;
    let flip = random.next_boolean();
    let row = |context: &mut PlacementContext,
               random: &mut dyn RandomSource,
               radius: i32,
               y: i32,
               foliage: &mut Vec<BlockPos>,
               foliage_set: &mut HashSet<BlockPos>| {
        for dx in -radius..=radius {
            for dz in -radius..=radius {
                if !poplar_should_skip(
                    random,
                    dx,
                    y,
                    dz,
                    radius,
                    foliage_height,
                    flip,
                    side_hole_chance,
                ) {
                    try_place_leaf(
                        context,
                        config,
                        foliage_pos.offset(dx, y, dz),
                        foliage,
                        foliage_set,
                    );
                }
            }
        }
    };
    row(
        context,
        random,
        current_radius - 2,
        foliage_height - 1,
        foliage,
        foliage_set,
    );
    row(
        context,
        random,
        current_radius - 1,
        foliage_height - 2,
        foliage,
        foliage_set,
    );
    row(
        context,
        random,
        current_radius - 1,
        foliage_height - 3,
        foliage,
        foliage_set,
    );
    let mut y = foliage_height - 4;
    while y >= 1 {
        row(context, random, current_radius, y, foliage, foliage_set);
        y -= 1;
    }
    // replaceLeavesWithLog at y = foliage_height - 4:
    // cross-axis leaf cells become sideways logs (they join
    // the trunk set for leaf-distance purposes).
    let log_y = foliage_height - 4;
    for dx in -current_radius..=current_radius {
        for dz in -current_radius..=current_radius {
            let abs_dx = dx.abs();
            let abs_dz = dz.abs();
            let corner_cut = poplar_corner_cut(
                dx,
                dz,
                current_radius,
                poplar_partial_row(foliage_height, log_y),
                flip,
            );
            if poplar_within_rhombus(current_radius, abs_dx, abs_dz, corner_cut, 2)
                && (abs_dz == 0 && current_radius - abs_dx >= 4
                    || abs_dx == 0 && current_radius - abs_dz >= 4)
            {
                let pos = foliage_pos.offset(dx, log_y, dz);
                // OG tryPlaceLog: only over a state equal to
                // the foliage provider state (default leaves).
                if context.block_name(pos) == config.foliage_block {
                    let axis = if abs_dz == 0 { Axis::X } else { Axis::Z };
                    let block = context
                        .registries
                        .block_by_name(config.trunk_block)
                        .expect("tree trunk block defined");
                    let state = block.set_value(
                        &block.default_block_state(),
                        "axis",
                        PropertyValue::Axis(axis),
                    );
                    if context.set_block(pos, state) {
                        DecorationReport::count(
                            &mut context.report.blocks_placed,
                            config.trunk_block,
                        );
                        foliage_set.remove(&pos);
                        foliage.retain(|p| *p != pos);
                        trunks.push(pos);
                    }
                }
            }
        }
    }
    row(context, random, current_radius - 1, 0, foliage, foliage_set);
    row(
        context,
        random,
        (current_radius - 2).clamp(1, 2),
        -1,
        foliage,
        foliage_set,
    );
}

fn poplar_partial_row(foliage_height: i32, y: i32) -> bool {
    foliage_height - 1 == y || foliage_height - 2 == y
}

fn poplar_corner_cut(dx: i32, dz: i32, current_radius: i32, partial: bool, flip: bool) -> i32 {
    let small_corner = if flip {
        dx > 0 && dz > 0 || dz < 0 && dx < 0
    } else {
        dx > 0 && dz < 0 || dz > 0 && dx < 0
    };
    if small_corner {
        current_radius - 1
    } else if partial {
        current_radius + 1
    } else {
        current_radius
    }
}

fn poplar_within_rhombus(
    current_radius: i32,
    abs_dx: i32,
    abs_dz: i32,
    corner_cut: i32,
    additional_side_removal: i32,
) -> bool {
    abs_dx + abs_dz <= current_radius * 2 - (corner_cut + additional_side_removal)
}

#[allow(clippy::too_many_arguments)]
fn poplar_should_skip(
    random: &mut dyn RandomSource,
    dx: i32,
    y: i32,
    dz: i32,
    current_radius: i32,
    foliage_height: i32,
    flip: bool,
    side_hole_chance: f32,
) -> bool {
    let partial = poplar_partial_row(foliage_height, y);
    let corner_cut = poplar_corner_cut(dx, dz, current_radius, partial, flip);
    let abs_dx = dx.abs();
    let abs_dz = dz.abs();
    if partial && (abs_dx == current_radius || abs_dz == current_radius) {
        return true;
    }
    let additional = if random.next_float() <= side_hole_chance {
        1
    } else {
        0
    };
    !poplar_within_rhombus(current_radius, abs_dx, abs_dz, corner_cut, additional)
}

fn place_straight_trunk(
    context: &mut PlacementContext,
    config: &TreeConfig,
    tree_height: i32,
    origin: BlockPos,
    trunks: &mut Vec<BlockPos>,
) -> Vec<FoliageAttachment> {
    place_below_trunk(context, origin.below(), trunks);
    for y in 0..tree_height {
        place_log(context, config, origin.above_steps(y), Axis::Y, trunks);
    }
    vec![FoliageAttachment {
        pos: origin.above_steps(tree_height),
        radius_offset_xz: 0,
    }]
}

/// PoplarTrunkPlacer.placeTrunk: below-trunk, branch level
/// at treeHeight - height_above_branches (constant provider,
/// no RNG), sideways branch logs in shuffled horizontal
/// directions. Direction.allShuffled is called every level
/// (RNG consumed even off the branch level).
fn place_poplar_trunk(
    context: &mut PlacementContext,
    random: &mut dyn RandomSource,
    config: &TreeConfig,
    tree_height: i32,
    origin: BlockPos,
    trunks: &mut Vec<BlockPos>,
) -> Vec<FoliageAttachment> {
    let (height_above, branch_min, branch_max) = match config.trunk {
        TrunkPlacerKind::Poplar {
            height_above_branches,
            branch_min,
            branch_max,
        } => (height_above_branches, branch_min, branch_max),
        _ => unreachable!("poplar trunk config"),
    };
    place_below_trunk(context, origin.below(), trunks);
    let branch_base = tree_height - height_above;
    for y in 0..tree_height {
        place_log(context, config, origin.above_steps(y), Axis::Y, trunks);
        let directions = shuffled_horizontal_directions(random);
        if branch_base - 1 == y {
            let branches = IntProvider::uniform(branch_min, branch_max).sample(random);
            for direction in directions.iter().take(branches as usize) {
                let pos =
                    origin
                        .above_steps(y)
                        .offset(direction.get_step_x(), 0, direction.get_step_z());
                place_log(context, config, pos, direction.get_axis(), trunks);
            }
        }
    }
    vec![FoliageAttachment {
        pos: origin.above_steps(branch_base),
        radius_offset_xz: 0,
    }]
}

/// Direction.allShuffled(random) filtered to horizontal:
/// Fisher-Yates over Direction.VALUES (see module docs).
fn shuffled_horizontal_directions(random: &mut dyn RandomSource) -> Vec<Direction> {
    let mut directions = Direction::VALUES.to_vec();
    for i in (1..directions.len()).rev() {
        let j = random.next_int_bound(i as i32 + 1) as usize;
        directions.swap(i, j);
    }
    directions
        .into_iter()
        .filter(|d| d.get_axis().is_horizontal())
        .collect()
}

fn get_steps(delta: BlockPos) -> i32 {
    delta
        .get_x()
        .abs()
        .max(delta.get_y().abs())
        .max(delta.get_z().abs())
}

fn get_log_axis(start: BlockPos, pos: BlockPos) -> Axis {
    let xdiff = (pos.get_x() - start.get_x()).abs();
    let zdiff = (pos.get_z() - start.get_z()).abs();
    let maxdiff = xdiff.max(zdiff);
    if maxdiff > 0 {
        if xdiff == maxdiff {
            Axis::X
        } else {
            Axis::Z
        }
    } else {
        Axis::Y
    }
}

fn make_limb(
    context: &mut PlacementContext,
    config: &TreeConfig,
    start: BlockPos,
    end: BlockPos,
    do_place: bool,
    trunks: &mut Vec<BlockPos>,
) -> bool {
    if !do_place && start == end {
        return true;
    }
    let delta = end.offset(-start.get_x(), -start.get_y(), -start.get_z());
    let steps = get_steps(delta);
    let dx = delta.get_x() as f32 / steps as f32;
    let dy = delta.get_y() as f32 / steps as f32;
    let dz = delta.get_z() as f32 / steps as f32;
    for i in 0..=steps {
        let pos = start.offset(
            mth::floor_f32(0.5 + i as f32 * dx),
            mth::floor_f32(0.5 + i as f32 * dy),
            mth::floor_f32(0.5 + i as f32 * dz),
        );
        if do_place {
            place_log(context, config, pos, get_log_axis(start, pos), trunks);
        } else if !is_free(context, pos) {
            return false;
        }
    }
    true
}

fn tree_shape(height: i32, y: i32) -> f32 {
    if (y as f32) < height as f32 * 0.3 {
        return -1.0;
    }
    let radius = height as f32 / 2.0;
    let adjacent = radius - y as f32;
    let mut distance = mth::sqrt(radius * radius - adjacent * adjacent);
    if adjacent == 0.0 {
        distance = radius;
    } else if adjacent.abs() >= radius {
        return 0.0;
    }
    distance * 0.5
}

fn trim_branches(height: i32, local_y: i32) -> bool {
    local_y as f64 >= height as f64 * 0.2
}

fn place_fancy_trunk(
    context: &mut PlacementContext,
    config: &TreeConfig,
    random: &mut dyn RandomSource,
    tree_height: i32,
    origin: BlockPos,
    trunks: &mut Vec<BlockPos>,
) -> Vec<FoliageAttachment> {
    let height = tree_height + 2;
    let trunk_height = mth::floor_f64(height as f64 * 0.618);
    place_below_trunk(context, origin.below(), trunks);
    let clusters_per_y = 1.min(mth::floor_f64(1.382 + (height as f64 / 13.0).powi(2)));
    let trunk_top = origin.get_y() + trunk_height;
    let mut relative_y = height - 5;
    // (attachment pos, branch base y)
    let mut foliage_coords: Vec<(BlockPos, i32)> =
        vec![(origin.above_steps(relative_y), trunk_top)];
    while relative_y >= 0 {
        let shape = tree_shape(height, relative_y);
        if shape >= 0.0 {
            for _ in 0..clusters_per_y {
                let radius = shape as f64 * (random.next_float() as f64 + 0.328);
                let angle = random.next_float() as f64 * 2.0 * std::f64::consts::PI;
                let x = radius * angle.sin() + 0.5;
                let z = radius * angle.cos() + 0.5;
                let check_start =
                    origin.offset(mth::floor_f64(x), relative_y - 1, mth::floor_f64(z));
                let check_end = check_start.above_steps(5);
                if make_limb(context, config, check_start, check_end, false, trunks) {
                    let dx = origin.get_x() - check_start.get_x();
                    let dz = origin.get_z() - check_start.get_z();
                    let branch_height =
                        check_start.get_y() as f64 - ((dx * dx + dz * dz) as f64).sqrt() * 0.381;
                    let branch_top = if branch_height > trunk_top as f64 {
                        trunk_top
                    } else {
                        branch_height as i32
                    };
                    let check_branch_base =
                        BlockPos::new(origin.get_x(), branch_top, origin.get_z());
                    if make_limb(
                        context,
                        config,
                        check_branch_base,
                        check_start,
                        false,
                        trunks,
                    ) {
                        foliage_coords.push((check_start, check_branch_base.get_y()));
                    }
                }
            }
        }
        relative_y -= 1;
    }
    make_limb(
        context,
        config,
        origin,
        origin.above_steps(trunk_height),
        true,
        trunks,
    );
    for (attachment_pos, branch_base) in &foliage_coords {
        let base_coord = BlockPos::new(origin.get_x(), *branch_base, origin.get_z());
        if base_coord != *attachment_pos && trim_branches(height, branch_base - origin.get_y()) {
            make_limb(context, config, base_coord, *attachment_pos, true, trunks);
        }
    }
    foliage_coords
        .into_iter()
        .filter(|(_, branch_base)| trim_branches(height, branch_base - origin.get_y()))
        .map(|(pos, _)| FoliageAttachment {
            pos,
            radius_offset_xz: 0,
        })
        .collect()
}

fn get_max_free_tree_height(
    context: &mut PlacementContext,
    config: &TreeConfig,
    max_tree_height: i32,
    tree_pos: BlockPos,
) -> i32 {
    for y in 0..=max_tree_height + 1 {
        let r = config.size_at_height(y);
        for x in -r..=r {
            for z in -r..=r {
                let pos = tree_pos.offset(x, y, z);
                // Vines are never placed (omitted), so the vine
                // check is vacuous in the placed world.
                if !is_free(context, pos) {
                    return y - 2;
                }
            }
        }
    }
    max_tree_height
}

/// TreeFeature.place (doPlace RNG order: tree height,
/// foliage height, leaf radius, trunk, per-attachment offset
/// + foliage, decorators, leaf distances).
pub fn place_tree(
    context: &mut PlacementContext,
    random: &mut dyn RandomSource,
    origin: BlockPos,
    config: &TreeConfig,
) -> bool {
    let tree_height = config.base_height
        + random.next_int_bound(config.height_rand_a + 1)
        + random.next_int_bound(config.height_rand_b + 1);
    let foliage_height = config.sample_foliage_height(random, tree_height);
    let leaf_radius = config.radius_provider.sample(random);
    let min_y = origin.get_y();
    let max_y = origin.get_y() + tree_height + 1;
    if min_y < context.get_min_y() + 1 || max_y > context.get_max_y() + 1 {
        return false;
    }
    let clipped_tree_height = get_max_free_tree_height(context, config, tree_height, origin);
    if clipped_tree_height < tree_height
        && !config
            .min_clipped_height
            .map(|min| clipped_tree_height >= min)
            .unwrap_or(false)
    {
        return false;
    }
    let mut trunks: Vec<BlockPos> = Vec::new();
    let attachments = match config.trunk {
        TrunkPlacerKind::Straight => {
            place_straight_trunk(context, config, clipped_tree_height, origin, &mut trunks)
        }
        TrunkPlacerKind::Fancy => place_fancy_trunk(
            context,
            config,
            random,
            clipped_tree_height,
            origin,
            &mut trunks,
        ),
        TrunkPlacerKind::Poplar { .. } => place_poplar_trunk(
            context,
            random,
            config,
            clipped_tree_height,
            origin,
            &mut trunks,
        ),
    };
    let mut foliage: Vec<BlockPos> = Vec::new();
    let mut foliage_set: HashSet<BlockPos> = HashSet::new();
    for attachment in &attachments {
        // FoliagePlacer.createFoliage samples offset first.
        let offset = config.offset_provider.sample(random);
        create_foliage(
            context,
            random,
            config,
            attachment,
            foliage_height,
            leaf_radius,
            offset,
            &mut foliage,
            &mut foliage_set,
            &mut trunks,
        );
    }
    if trunks.is_empty() && foliage.is_empty() {
        return false;
    }
    for &(tries, radius, height, max_segment) in config.leaf_litter_decorators {
        place_leaf_litter_on_ground(context, random, &trunks, tries, radius, height, max_segment);
    }
    update_leaf_distances(context, config, &trunks, &foliage_set);
    true
}

/// PlaceOnGroundDecorator with the poplar weighted
/// leaf_litter provider: entries are default (north/1) then
/// facing x segment 1..max in east/south/west/north order
/// per segment (JAR data; first decorator max 3 = 12
/// entries, second max 4 = 16), all weight 1.
fn place_leaf_litter_on_ground(
    context: &mut PlacementContext,
    random: &mut dyn RandomSource,
    trunks: &[BlockPos],
    tries: i32,
    radius: i32,
    height: i32,
    max_segment: i32,
) {
    if trunks.is_empty() {
        return;
    }
    // Logs sorted by Y in TreeDecorator.Context; first is
    // the lowest (below-trunk dirt when replaced).
    let min_y = trunks.iter().map(|p| p.get_y()).min().unwrap();
    let lowest: Vec<BlockPos> = trunks
        .iter()
        .copied()
        .filter(|p| p.get_y() == min_y)
        .collect();
    let min_x = lowest.iter().map(|p| p.get_x()).min().unwrap();
    let max_x = lowest.iter().map(|p| p.get_x()).max().unwrap();
    let min_z = lowest.iter().map(|p| p.get_z()).min().unwrap();
    let max_z = lowest.iter().map(|p| p.get_z()).max().unwrap();
    // BoundingBox inflatedBy(radius, height, radius).
    let (bb_min_x, bb_max_x) = (min_x - radius, max_x + radius);
    let (bb_min_y, bb_max_y) = (min_y - height, min_y + height);
    let (bb_min_z, bb_max_z) = (min_z - radius, max_z + radius);
    for _ in 0..tries {
        let pos = BlockPos::new(
            random.next_int_between_inclusive(bb_min_x, bb_max_x),
            random.next_int_between_inclusive(bb_min_y, bb_max_y),
            random.next_int_between_inclusive(bb_min_z, bb_max_z),
        );
        let above = pos.above();
        let above_name = context.block_name(above);
        if above_name != "air" {
            continue;
        }
        // checkBlock(pos, isSolidRender)
        if !context.get_block_state(pos).is_solid_render() {
            continue;
        }
        if context.get_height(Types::MotionBlockingNoLeaves, pos.get_x(), pos.get_z())
            > above.get_y()
        {
            continue;
        }
        // Weighted provider sample (only on placement, as OG
        // getState inside attemptToPlaceBlockAbove).
        let entries = max_segment * 4;
        let selection = random.next_int_bound(entries);
        let (facing, segment) = if selection == 0 {
            ("north", 1)
        } else {
            let index = selection - 1;
            let segment = index / 4 + 1;
            let facing = ["east", "south", "west", "north"][(index % 4) as usize];
            (facing, segment)
        };
        let ordinal = match facing {
            "north" => 2,
            "east" => 5,
            "south" => 3,
            _ => 4,
        };
        let block = context
            .registries
            .block_by_name("leaf_litter")
            .expect("leaf_litter defined (J)");
        let state = block.set_value(
            &block.default_block_state(),
            "facing",
            PropertyValue::Enum {
                serialized_name: facing,
                ordinal,
            },
        );
        let state = block.set_value(&state, "segment_amount", PropertyValue::Integer(segment));
        if context.set_block(above, state) {
            DecorationReport::count(&mut context.report.blocks_placed, "leaf_litter");
        }
    }
}

/// FallenTreeFeature.place for fallen_poplar_tree (JAR:
/// poplar_log trunk, log_length uniform(4,7), stump
/// decorators none, log decorators attached brown_mushroom
/// 0.1 + shelf_mushroom 0.8 omitted+counted by dispatch).
/// Always returns true, as OG.
pub fn place_fallen_poplar_tree(
    context: &mut PlacementContext,
    random: &mut dyn RandomSource,
    origin: BlockPos,
) -> bool {
    let config = TreeConfig::poplar("orange_poplar_leaves");
    let mut trunks: Vec<BlockPos> = Vec::new();
    // placeStump: unconditional log at origin.
    place_fallen_log_block(context, &config, origin, Axis::Y, &mut trunks);
    // Plane.HORIZONTAL.getRandomDirection: faces in
    // NORTH, EAST, SOUTH, WEST order.
    let direction = [
        Direction::North,
        Direction::East,
        Direction::South,
        Direction::West,
    ][random.next_int_bound(4) as usize];
    let log_length = IntProvider::uniform(4, 7).sample(random) - 2;
    let start_distance = 2 + random.next_int_bound(2);
    let mut log_start = origin.offset(
        direction.get_step_x() * start_distance,
        0,
        direction.get_step_z() * start_distance,
    );
    // setGroundHeightForFallenLogStartPos: up 1, then down
    // until validTreePos over solid ground (max 6 steps).
    log_start = log_start.above();
    for _ in 0..6 {
        if valid_tree_pos(context, log_start) && is_over_solid_ground(context, log_start) {
            break;
        }
        log_start = log_start.below();
    }
    // canPlaceEntireFallenLog: every cell validTreePos, at
    // most 2 consecutive cells without solid ground below.
    let mut gap = 0;
    let mut can_place = true;
    let mut check = log_start;
    for _ in 0..log_length {
        if !valid_tree_pos(context, check) {
            can_place = false;
            break;
        }
        if !is_over_solid_ground(context, check) {
            gap += 1;
            if gap > 2 {
                can_place = false;
                break;
            }
        } else {
            gap = 0;
        }
        check = check.offset(direction.get_step_x(), 0, direction.get_step_z());
    }
    if can_place {
        let mut pos = log_start;
        for _ in 0..log_length {
            place_fallen_log_block(context, &config, pos, direction.get_axis(), &mut trunks);
            pos = pos.offset(direction.get_step_x(), 0, direction.get_step_z());
        }
    }
    true
}

fn place_fallen_log_block(
    context: &mut PlacementContext,
    config: &TreeConfig,
    pos: BlockPos,
    axis: Axis,
    trunks: &mut Vec<BlockPos>,
) {
    let block = context
        .registries
        .block_by_name(config.trunk_block)
        .expect("tree trunk block defined");
    let state = block.set_value(
        &block.default_block_state(),
        "axis",
        PropertyValue::Axis(axis),
    );
    if context.set_block(pos, state) {
        DecorationReport::count(&mut context.report.blocks_placed, config.trunk_block);
        trunks.push(pos);
    }
}

/// FallenTreeFeature.isOverSolidGround: face sturdy up on
/// the block below (starter: solid-render full cube).
fn is_over_solid_ground(context: &mut PlacementContext, pos: BlockPos) -> bool {
    context.get_block_state(pos.below()).is_solid_render()
}

fn update_leaf_distances(
    context: &mut PlacementContext,
    config: &TreeConfig,
    trunks: &[BlockPos],
    foliage_set: &HashSet<BlockPos>,
) {
    let mut distance: HashMap<BlockPos, i32> = HashMap::new();
    let mut queue: VecDeque<BlockPos> = VecDeque::new();
    for trunk in trunks {
        distance.insert(*trunk, 0);
        queue.push_back(*trunk);
    }
    while let Some(pos) = queue.pop_front() {
        let current = distance[&pos];
        if current >= 7 {
            continue;
        }
        for offset in [
            (1, 0, 0),
            (-1, 0, 0),
            (0, 1, 0),
            (0, -1, 0),
            (0, 0, 1),
            (0, 0, -1),
        ] {
            let neighbor = pos.offset(offset.0, offset.1, offset.2);
            if foliage_set.contains(&neighbor) && !distance.contains_key(&neighbor) {
                distance.insert(neighbor, current + 1);
                queue.push_back(neighbor);
            }
        }
    }
    for pos in foliage_set {
        let dist = distance.get(pos).copied().unwrap_or(7).clamp(1, 7);
        let state = {
            let leaves = context
                .registries
                .block_by_name(config.foliage_block)
                .expect("tree foliage block defined");
            leaves.set_value(
                &leaves.default_block_state(),
                "distance",
                PropertyValue::Integer(dist),
            )
        };
        context.set_block(*pos, state);
    }
}

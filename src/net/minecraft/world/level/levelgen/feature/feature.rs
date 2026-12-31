//! Configured-feature dispatch — G8, TESTED_PARTIAL.
//!
//! OG configured features are code-registered
//! (`data/worldgen/features/*`, decompiled individually
//! 2026-12-31); this table transcribes the starter-palette
//! execution of each reachable configured feature:
//! - exact: oak/fancy-oak trees, ore geometry, disk geometry,
//!   freeze/snow decisions, selector chances/RNG;
//! - mapped (counted): birch/super-birch/jungle/swamp-oak
//!   straight-blob trees place oak log/leaves with exact placer
//!   parameters;
//! - substituted (counted by OG id): ore/disk outputs;
//! - exact (G9): spring_water (SpringFeature, valid blocks
//!   mapped to the placed starter palette, stated);
//! - exact (G10): spring_lava_overworld (same SpringFeature,
//!   valid stone/dirt placed) and lake_lava (LakeFeature:
//!   ellipsoid grid, lava below the midline, cave_air ->
//!   air above, stone barrier; predicates starter-mapped);
//!   spring_lava_frozen valid blocks (snow_block/
//!   powder_snow/packed_ice) are palette-omitted, so it
//!   can never place in the placed world (stated);
//! - omitted (counted by configured id): everything else,
//!   vegetation, other tree species, structures-adjacent
//!   features. Placement modifiers still ran before dispatch,
//!   so counts reflect real attempts. Decorators (beehive,
//!   leaf litter, vines) are omitted+counted and their RNG is
//!   not consumed (each feature is reseeded, so later features
//!   are unaffected).

use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::util::random_source::RandomSource;
use crate::net::minecraft::util::valueproviders::int_provider::IntProvider;
use crate::net::minecraft::world::level::block::state::properties::property::PropertyValue;
use crate::net::minecraft::world::level::levelgen::heightmap::Types;
use crate::net::minecraft::world::level::levelgen::placement::feature_placer;
use crate::net::minecraft::world::level::levelgen::placement::placement_context::{
    DecorationReport, PlacementContext,
};

use super::ore_feature::{ore_target_list, place_ore, single_target, OreConfig};
use super::tree_feature::{place_fallen_poplar_tree, place_tree, TreeConfig};

fn strip_namespace(id: &str) -> &str {
    id.strip_prefix("minecraft:").unwrap_or(id)
}

fn omitted(context: &mut PlacementContext, configured_id: &str) -> bool {
    DecorationReport::count(
        &mut context.report.omitted,
        &format!("minecraft:{}", strip_namespace(configured_id)),
    );
    false
}

fn mapped(context: &mut PlacementContext, configured_id: &str) {
    DecorationReport::count(
        &mut context.report.mapped,
        &format!("minecraft:{}", strip_namespace(configured_id)),
    );
}

/// Place a subfeature (selector entry): placed-feature id from
/// the JAR data, through its placement modifiers.
fn place_subfeature(
    context: &mut PlacementContext,
    random: &mut dyn RandomSource,
    origin: BlockPos,
    placed_id: &str,
) -> bool {
    let key = format!("minecraft:{}", strip_namespace(placed_id));
    let placed = context.placed_features.get(&key).cloned();
    match placed {
        Some(placed) => feature_placer::place(context, &key, &placed, random, origin, false),
        None => omitted(context, placed_id),
    }
}

enum Sub {
    Placed(&'static str),
    Configured(&'static str),
}

fn place_sub(
    context: &mut PlacementContext,
    random: &mut dyn RandomSource,
    origin: BlockPos,
    sub: &Sub,
) -> bool {
    match sub {
        Sub::Placed(id) => place_subfeature(context, random, origin, id),
        Sub::Configured(id) => place(context, random, origin, id),
    }
}

/// RandomSelectorFeature: first weighted entry whose chance
/// beats nextFloat, else default.
fn random_selector(
    context: &mut PlacementContext,
    random: &mut dyn RandomSource,
    origin: BlockPos,
    weighted: &[(f32, Sub)],
    default: &Sub,
) -> bool {
    for (chance, sub) in weighted {
        if random.next_float() < *chance {
            return place_sub(context, random, origin, sub);
        }
    }
    place_sub(context, random, origin, default)
}

fn ore_config(name: &str) -> Option<OreConfig> {
    let (targets, size, discard) = match name {
        "ore_coal" => (ore_target_list("coal_ore", "deepslate_coal_ore"), 17, 0.0),
        "ore_coal_buried" => (ore_target_list("coal_ore", "deepslate_coal_ore"), 17, 0.5),
        "ore_iron" => (ore_target_list("iron_ore", "deepslate_iron_ore"), 9, 0.0),
        "ore_iron_small" => (ore_target_list("iron_ore", "deepslate_iron_ore"), 4, 0.0),
        "ore_gold" => (ore_target_list("gold_ore", "deepslate_gold_ore"), 9, 0.0),
        "ore_gold_buried" => (ore_target_list("gold_ore", "deepslate_gold_ore"), 9, 0.5),
        "ore_redstone" => (
            ore_target_list("redstone_ore", "deepslate_redstone_ore"),
            8,
            0.0,
        ),
        "ore_diamond_small" => (
            ore_target_list("diamond_ore", "deepslate_diamond_ore"),
            4,
            0.5,
        ),
        "ore_diamond_medium" => (
            ore_target_list("diamond_ore", "deepslate_diamond_ore"),
            8,
            0.5,
        ),
        "ore_diamond_large" => (
            ore_target_list("diamond_ore", "deepslate_diamond_ore"),
            12,
            0.7,
        ),
        "ore_diamond_buried" => (
            ore_target_list("diamond_ore", "deepslate_diamond_ore"),
            8,
            1.0,
        ),
        "ore_lapis" => (ore_target_list("lapis_ore", "deepslate_lapis_ore"), 7, 0.0),
        "ore_lapis_buried" => (ore_target_list("lapis_ore", "deepslate_lapis_ore"), 7, 1.0),
        "ore_copper_small" => (
            ore_target_list("copper_ore", "deepslate_copper_ore"),
            10,
            0.0,
        ),
        "ore_copper_large" => (
            ore_target_list("copper_ore", "deepslate_copper_ore"),
            20,
            0.0,
        ),
        "ore_emerald" => (
            ore_target_list("emerald_ore", "deepslate_emerald_ore"),
            3,
            0.0,
        ),
        "ore_infested" => (
            ore_target_list("infested_stone", "infested_deepslate"),
            9,
            0.0,
        ),
        "ore_dirt" => (single_target("dirt"), 33, 0.0),
        "ore_gravel" => (single_target("gravel"), 33, 0.0),
        "ore_clay" => (single_target("clay"), 33, 0.0),
        "ore_granite" => (single_target("granite"), 64, 0.0),
        "ore_diorite" => (single_target("diorite"), 64, 0.0),
        "ore_andesite" => (single_target("andesite"), 64, 0.0),
        "ore_tuff" => (single_target("tuff"), 64, 0.0),
        _ => return None,
    };
    Some(OreConfig {
        targets,
        size,
        discard_chance_on_air_exposure: discard,
    })
}

/// ice_cave_ore_*: SequenceFeature of host OreFeature(size 20,
/// ice-caves target list) then the normal ore feature.
fn place_ice_cave_ore(
    context: &mut PlacementContext,
    random: &mut dyn RandomSource,
    origin: BlockPos,
    name: &str,
) -> bool {
    let inner = name.strip_prefix("ice_cave_").unwrap_or(name);
    if inner == "ore_andesite" || inner == "ore_diorite" || inner == "ore_gravel" {
        // Direct OreFeature with naturalStoneOrIce target.
        let (output, size) = match inner {
            "ore_andesite" => ("andesite", 64),
            "ore_diorite" => ("diorite", 64),
            _ => ("gravel", 33),
        };
        let config = OreConfig {
            targets: single_target(output),
            size,
            discard_chance_on_air_exposure: 0.0,
        };
        return place_ore(context, random, origin, &config);
    }
    let host = OreConfig {
        targets: ore_target_list("stone", "deepslate"),
        size: 20,
        discard_chance_on_air_exposure: 0.0,
    };
    if !place_ore(context, random, origin, &host) {
        return false;
    }
    match ore_config(inner) {
        Some(config) => place_ore(context, random, origin, &config),
        None => omitted(context, name),
    }
}

fn place_disk(
    context: &mut PlacementContext,
    random: &mut dyn RandomSource,
    origin: BlockPos,
    name: &str,
) -> bool {
    // (radius min, radius max, half_height, target names)
    let (radius_min, radius_max, half_height, targets): (i32, i32, i32, &[&str]) = match name {
        "disk_clay" => (2, 3, 1, &["dirt", "clay"]),
        "disk_gravel" => (2, 5, 2, &["dirt", "grass_block"]),
        "disk_sand" => (2, 6, 2, &["dirt", "grass_block"]),
        "disk_grass" => (2, 6, 2, &["dirt", "mud"]),
        "ice_patch" => (
            2,
            3,
            1,
            &[
                "dirt",
                "grass_block",
                "podzol",
                "coarse_dirt",
                "mycelium",
                "snow_block",
                "ice",
            ],
        ),
        _ => return omitted(context, name),
    };
    let radius = IntProvider::Uniform {
        min_inclusive: radius_min,
        max_inclusive: radius_max,
    }
    .sample(random);
    let top = origin.get_y() + half_height;
    let bottom = origin.get_y() - half_height - 1;
    let mut placed_any = false;
    for x in origin.get_x() - radius..=origin.get_x() + radius {
        for z in origin.get_z() - radius..=origin.get_z() + radius {
            let xd = x - origin.get_x();
            let zd = z - origin.get_z();
            if xd * xd + zd * zd > radius * radius {
                continue;
            }
            for y in (bottom + 1..=top).rev() {
                let pos = BlockPos::new(x, y, z);
                if !targets.contains(&context.block_name(pos)) {
                    continue;
                }
                let output = match name {
                    "disk_clay" => "clay",
                    "disk_gravel" => "gravel",
                    "disk_sand" => {
                        if context.is_air(pos.below()) {
                            "sandstone"
                        } else {
                            "sand"
                        }
                    }
                    "disk_grass" => {
                        let above = context.block_name(pos.above());
                        let solid_above = !matches!(above, "air" | "oak_leaves" | "glass");
                        if solid_above {
                            "dirt"
                        } else {
                            "grass_block"
                        }
                    }
                    _ => "packed_ice",
                };
                if context.registries.block_by_name(output).is_some() {
                    if context.set_block_by_name(pos, output) {
                        placed_any = true;
                    }
                } else if context.set_block_by_name(pos, "stone") {
                    DecorationReport::count(
                        &mut context.report.substituted,
                        &format!("minecraft:{output}"),
                    );
                    placed_any = true;
                }
            }
        }
    }
    placed_any
}

/// SnowAndFreezeFeature. Ice/snow-layer blocks are not in the
/// starter palette: omitted+counted; the grass snowy state is
/// applied exactly. Generation-time block light is not yet
/// computed (lighting runs after features), so the light<10
/// condition is treated as satisfied and stated.
fn place_freeze_top_layer(context: &mut PlacementContext, origin: BlockPos) -> bool {
    for dx in 0..16 {
        for dz in 0..16 {
            let x = origin.get_x() + dx;
            let z = origin.get_z() + dz;
            let y = context.get_height(Types::MotionBlocking, x, z);
            let top_pos = BlockPos::new(x, y, z);
            let below_pos = top_pos.below();
            let biome_id = context.get_biome(top_pos);
            let biome = context.biomes[biome_id as usize].clone();
            // Biome.shouldFreeze: cold enough + water source
            // below (G9: real water, so this fires over
            // frozen oceans/rivers; ice is not in the starter
            // palette, so it is omitted+counted and the water
            // stays — stated ice/snow scope).
            let should_freeze = biome.cold_enough_to_snow(below_pos, context.sea_level)
                && context.block_name(below_pos) == "water";
            if should_freeze {
                DecorationReport::count(&mut context.report.omitted, "minecraft:ice");
            }
            // Biome.shouldSnow: cold enough, air at top, snow
            // layer can survive on the block below.
            let below_name = context.block_name(below_pos);
            let should_snow = biome.cold_enough_to_snow(top_pos, context.sea_level)
                && context.is_air(top_pos)
                && !matches!(below_name, "air" | "oak_leaves" | "glass");
            if should_snow {
                DecorationReport::count(&mut context.report.omitted, "minecraft:snow");
                if context.block_name(below_pos) == "grass_block" {
                    let state = {
                        let grass = context
                            .registries
                            .block_by_name("grass_block")
                            .expect("grass_block starter");
                        grass.set_value(
                            &grass.default_block_state(),
                            "snowy",
                            PropertyValue::Boolean(true),
                        )
                    };
                    context.set_block(below_pos, state);
                }
            }
        }
    }
    true
}

/// SpringFeature.place for spring_water (G9, exact):
/// state water source, valid_blocks [stone, granite,
/// diorite, andesite, deepslate, tuff, calcite, dirt,
/// snow_block, powder_snow, packed_ice] — granite etc. are
/// substituted stone in the placed world, so the check runs
/// against placed names (stone/dirt; snow_block/packed_ice
/// omitted from palette, stated). Defaults
/// requires_block_below=true, rock_count=4, hole_count=1.
/// Above must be valid, below valid (required), current air
/// or valid; rock = valid among W/E/N/S/below, holes =
/// empty among W/E/N/S/below; place source when rock==4
/// and hole==1. OG scheduleTick(pos, water, 0) is covered
/// by the post-generation fluid scheduling in world.rs.
fn place_spring(
    context: &mut PlacementContext,
    origin: BlockPos,
    fluid_name: &str,
    valid_names: &[&str],
) -> bool {
    let valid = |context: &mut PlacementContext, pos: BlockPos| {
        valid_names.contains(&context.block_name(pos))
    };
    if !valid(context, origin.above()) {
        return false;
    }
    if !valid(context, origin.below()) {
        return false;
    }
    let current = context.block_name(origin);
    if current != "air" && !valid_names.contains(&current) {
        return false;
    }
    let mut rock = 0;
    let mut hole = 0;
    for pos in [
        origin.west(),
        origin.east(),
        origin.north(),
        origin.south(),
        origin.below(),
    ] {
        if valid(context, pos) {
            rock += 1;
        }
        if context.is_air(pos) {
            hole += 1;
        }
    }
    if rock == 4 && hole == 1 {
        context.set_block_by_name(origin, fluid_name)
    } else {
        false
    }
}

/// LakeFeature.place for lake_lava (G10, exact RNG/grid):
/// origin y <= minY+4 fails; origin offset (-8,-4,-8);
/// spots = nextInt(4)+4 ellipsoids (xr/zr nextDouble*6+3,
/// yr nextDouble*4+2, centres as OG) into a 16x16x8 grid;
/// boundary check: yy>=4 liquid neighbour fails, yy<4
/// non-solid non-fluid neighbour fails (can_place_feature
/// is true in lake_lava.json); fill grid cells yy<4 with
/// lava source, yy>=4 with air (OG cave_air, palette
/// air, stated) unless features_cannot_replace (starter:
/// bedrock); stone barrier on boundary cells where
/// yy<4 || nextInt(2)!=0, solid and not
/// lava_pool_stone_cannot_replace (starter: bedrock,
/// oak_leaves, oak_log). Water freeze branch does not
/// apply to lava. Post-processing marks are covered by
/// the post-generation fluid scheduling in world.rs.
fn place_lake_lava(
    context: &mut PlacementContext,
    random: &mut dyn RandomSource,
    origin: BlockPos,
) -> bool {
    if origin.get_y() <= context.get_min_y() + 4 {
        return false;
    }
    let origin = BlockPos::new(origin.get_x() - 8, origin.get_y() - 4, origin.get_z() - 8);
    let mut grid = [false; 2048];
    let spots = random.next_int_bound(4) + 4;
    for _ in 0..spots {
        let xr = random.next_double() * 6.0 + 3.0;
        let yr = random.next_double() * 4.0 + 2.0;
        let zr = random.next_double() * 6.0 + 3.0;
        let xp = random.next_double() * (16.0 - xr - 2.0) + 1.0 + xr / 2.0;
        let yp = random.next_double() * (8.0 - yr - 4.0) + 2.0 + yr / 2.0;
        let zp = random.next_double() * (16.0 - zr - 2.0) + 1.0 + zr / 2.0;
        for xx in 1..15 {
            for zz in 1..15 {
                for yy in 1..7 {
                    let xd = (xx as f64 - xp) / (xr / 2.0);
                    let yd = (yy as f64 - yp) / (yr / 2.0);
                    let zd = (zz as f64 - zp) / (zr / 2.0);
                    if xd * xd + yd * yd + zd * zd < 1.0 {
                        grid[(xx * 16 + zz) * 8 + yy] = true;
                    }
                }
            }
        }
    }
    let boundary = |grid: &[bool; 2048], xx: usize, yy: usize, zz: usize| -> bool {
        !grid[(xx * 16 + zz) * 8 + yy]
            && (xx < 15 && grid[((xx + 1) * 16 + zz) * 8 + yy]
                || xx > 0 && grid[((xx - 1) * 16 + zz) * 8 + yy]
                || zz < 15 && grid[(xx * 16 + zz + 1) * 8 + yy]
                || zz > 0 && grid[(xx * 16 + (zz - 1)) * 8 + yy]
                || yy < 7 && grid[(xx * 16 + zz) * 8 + yy + 1]
                || yy > 0 && grid[(xx * 16 + zz) * 8 + (yy - 1)])
    };
    let at = |xx: usize, yy: usize, zz: usize| {
        BlockPos::new(
            origin.get_x() + xx as i32,
            origin.get_y() + yy as i32,
            origin.get_z() + zz as i32,
        )
    };
    for xx in 0..16 {
        for zz in 0..16 {
            for yy in 0..8 {
                if boundary(&grid, xx, yy, zz) {
                    let state = context.get_block_state(at(xx, yy, zz));
                    if yy >= 4 && state.is_liquid() {
                        return false;
                    }
                    if yy < 4 && !state.is_solid() && context.block_name(at(xx, yy, zz)) != "lava" {
                        return false;
                    }
                }
            }
        }
    }
    for xx in 0..16 {
        for zz in 0..16 {
            for yy in 0..8 {
                if grid[(xx * 16 + zz) * 8 + yy] {
                    let pos = at(xx, yy, zz);
                    if context.block_name(pos) != "bedrock" {
                        if yy >= 4 {
                            context.set_block_by_name(pos, "air");
                        } else {
                            context.set_block_by_name(pos, "lava");
                        }
                    }
                }
            }
        }
    }
    for xx in 0..16 {
        for zz in 0..16 {
            for yy in 0..8 {
                if boundary(&grid, xx, yy, zz) && (yy < 4 || random.next_int_bound(2) != 0) {
                    let pos = at(xx, yy, zz);
                    let state = context.get_block_state(pos);
                    let name = context.block_name(pos);
                    if state.is_solid() && !matches!(name, "bedrock" | "oak_leaves" | "oak_log") {
                        context.set_block_by_name(pos, "stone");
                    }
                }
            }
        }
    }
    true
}

fn tree_dispatch(
    context: &mut PlacementContext,
    random: &mut dyn RandomSource,
    origin: BlockPos,
    name: &str,
) -> Option<bool> {
    let (config, is_mapped, decorators): (TreeConfig, bool, &[&str]) = match name {
        "oak" => (TreeConfig::oak(), false, &[]),
        "oak_bees_002" | "oak_bees_005" => (TreeConfig::oak(), false, &["beehive_decorator"]),
        "oak_leaf_litter" | "oak_bees_0002_leaf_litter" => {
            (TreeConfig::oak(), false, &["leaf_litter_decorator"])
        }
        "fancy_oak" => (TreeConfig::fancy_oak(), false, &[]),
        "fancy_oak_bees" | "fancy_oak_bees_002" | "fancy_oak_bees_005" => {
            (TreeConfig::fancy_oak(), false, &["beehive_decorator"])
        }
        "fancy_oak_leaf_litter" | "fancy_oak_bees_0002_leaf_litter" => {
            (TreeConfig::fancy_oak(), false, &["leaf_litter_decorator"])
        }
        "birch" => (TreeConfig::birch(), true, &[]),
        "birch_bees_0002" | "birch_bees_002" | "birch_bees_005" => {
            (TreeConfig::birch(), true, &["beehive_decorator"])
        }
        "birch_leaf_litter" | "birch_bees_0002_leaf_litter" => {
            (TreeConfig::birch(), true, &["leaf_litter_decorator"])
        }
        "super_birch_bees" | "super_birch_bees_0002" => {
            (TreeConfig::super_birch(), true, &["beehive_decorator"])
        }
        "jungle_tree" | "jungle_tree_no_vine" => {
            (TreeConfig::jungle_tree(), true, &["vine_decorator"])
        }
        "swamp_oak" => (TreeConfig::swamp_oak(), false, &["vine_decorator"]),
        // J dappled exact species. Spruce has no decorators;
        // poplar leaf-litter decorators run inside place_tree,
        // shelf_mushroom (0.4) is omitted+counted.
        "spruce" => (TreeConfig::spruce(), false, &[]),
        "red_poplar_leaf_litter" => (
            TreeConfig::poplar("red_poplar_leaves"),
            false,
            &["shelf_mushroom_decorator"],
        ),
        "orange_poplar_leaf_litter" => (
            TreeConfig::poplar("orange_poplar_leaves"),
            false,
            &["shelf_mushroom_decorator"],
        ),
        "yellow_poplar_leaf_litter" => (
            TreeConfig::poplar("yellow_poplar_leaves"),
            false,
            &["shelf_mushroom_decorator"],
        ),
        _ => return None,
    };
    for decorator in decorators {
        DecorationReport::count(
            &mut context.report.omitted,
            &format!("minecraft:{decorator}"),
        );
    }
    if is_mapped {
        mapped(context, name);
    }
    Some(place_tree(context, random, origin, &config))
}

fn selector_dispatch(
    context: &mut PlacementContext,
    random: &mut dyn RandomSource,
    origin: BlockPos,
    name: &str,
) -> Option<bool> {
    use Sub::{Configured as C, Placed as P};
    let result = match name {
        "trees_plains" => random_selector(
            context,
            random,
            origin,
            &[
                (0.33333334, C("oak_bees_005")),
                (0.0125, P("fallen_oak_tree")),
            ],
            &C("oak_bees_005"),
        ),
        "trees_flower_forest" => random_selector(
            context,
            random,
            origin,
            &[
                (0.0025, P("fallen_birch_tree")),
                (0.2, P("birch_bees_002")),
                (0.1, P("fancy_oak_bees_002")),
            ],
            &P("oak_bees_002"),
        ),
        "meadow_trees" => random_selector(
            context,
            random,
            origin,
            &[(0.5, P("fancy_oak_bees"))],
            &P("super_birch_bees"),
        ),
        "trees_birch_and_oak_leaf_litter" => random_selector(
            context,
            random,
            origin,
            &[
                (0.0025, P("fallen_birch_tree")),
                (0.2, P("birch_bees_0002_leaf_litter")),
                (0.1, P("fancy_oak_bees_0002_leaf_litter")),
                (0.0125, P("fallen_oak_tree")),
            ],
            &P("oak_bees_0002_leaf_litter"),
        ),
        "trees_birch" => random_selector(
            context,
            random,
            origin,
            &[(0.0125, P("fallen_birch_tree"))],
            &P("birch_bees_0002"),
        ),
        "birch_tall" => random_selector(
            context,
            random,
            origin,
            &[
                (0.00625, P("fallen_super_birch_tree")),
                (0.5, P("super_birch_bees_0002")),
                (0.0125, P("fallen_birch_tree")),
            ],
            &P("birch_bees_0002"),
        ),
        "trees_badlands" => random_selector(
            context,
            random,
            origin,
            &[(0.0125, P("fallen_oak_tree"))],
            &P("oak_leaf_litter"),
        ),
        "trees_water" => random_selector(
            context,
            random,
            origin,
            &[(0.1, P("fancy_oak_checked"))],
            &P("oak_checked"),
        ),
        "trees_windswept_hills" => random_selector(
            context,
            random,
            origin,
            &[
                (0.008325, P("fallen_spruce_tree")),
                (0.666, P("spruce_checked")),
                (0.1, P("fancy_oak_checked")),
                (0.0125, P("fallen_oak_tree")),
            ],
            &P("oak_checked"),
        ),
        "trees_savanna" => random_selector(
            context,
            random,
            origin,
            &[(0.8, P("acacia_checked")), (0.0125, P("fallen_oak_tree"))],
            &P("oak_checked"),
        ),
        "trees_taiga" => random_selector(
            context,
            random,
            origin,
            &[
                (0.33333334, P("pine_checked")),
                (0.0125, P("fallen_spruce_tree")),
            ],
            &P("spruce_checked"),
        ),
        "trees_grove" => random_selector(
            context,
            random,
            origin,
            &[(0.33333334, P("pine_on_snow"))],
            &P("spruce_on_snow"),
        ),
        "trees_snowy" => random_selector(
            context,
            random,
            origin,
            &[(0.0125, P("fallen_spruce_tree"))],
            &P("spruce_checked"),
        ),
        "trees_sparse_jungle" => random_selector(
            context,
            random,
            origin,
            &[
                (0.1, P("fancy_oak_checked")),
                (0.5, P("jungle_bush")),
                (0.0125, P("fallen_jungle_tree")),
            ],
            &P("jungle_tree"),
        ),
        "trees_jungle" => random_selector(
            context,
            random,
            origin,
            &[
                (0.1, P("fancy_oak_checked")),
                (0.5, P("jungle_bush")),
                (0.33333334, P("mega_jungle_tree_checked")),
                (0.0125, P("fallen_jungle_tree")),
            ],
            &P("jungle_tree"),
        ),
        "trees_old_growth_spruce_taiga" => random_selector(
            context,
            random,
            origin,
            &[
                (0.33333334, P("mega_spruce_checked")),
                (0.33333334, P("pine_checked")),
                (0.0125, P("fallen_spruce_tree")),
            ],
            &P("spruce_checked"),
        ),
        "trees_old_growth_pine_taiga" => random_selector(
            context,
            random,
            origin,
            &[
                (0.025641026, P("mega_spruce_checked")),
                (0.30769232, P("mega_pine_checked")),
                (0.33333334, P("pine_checked")),
                (0.0125, P("fallen_spruce_tree")),
            ],
            &P("spruce_checked"),
        ),
        "dark_forest_vegetation" => random_selector(
            context,
            random,
            origin,
            &[
                (0.025, C("huge_brown_mushroom")),
                (0.05, C("huge_red_mushroom")),
                (0.6666667, P("dark_oak_leaf_litter")),
                (0.0025, P("fallen_birch_tree")),
                (0.2, P("birch_leaf_litter")),
                (0.0125, P("fallen_oak_tree")),
                (0.1, P("fancy_oak_leaf_litter")),
            ],
            &P("oak_leaf_litter"),
        ),
        "pale_garden_vegetation" => random_selector(
            context,
            random,
            origin,
            &[
                (0.1, P("pale_oak_creaking_checked")),
                (0.9, P("pale_oak_checked")),
            ],
            &P("pale_oak_checked"),
        ),
        "bamboo_vegetation" => random_selector(
            context,
            random,
            origin,
            &[
                (0.05, P("fancy_oak_checked")),
                (0.15, P("jungle_bush")),
                (0.7, P("mega_jungle_tree_checked")),
            ],
            &C("grass_jungle"),
        ),
        "mangrove_vegetation" => random_selector(
            context,
            random,
            origin,
            &[(0.85, P("tall_mangrove_checked"))],
            &P("mangrove_checked"),
        ),
        "mushroom_island_vegetation" => {
            if random.next_boolean() {
                place(context, random, origin, "huge_red_mushroom")
            } else {
                place(context, random, origin, "huge_brown_mushroom")
            }
        }
        "trees_dappled_forest" => {
            // WeightedRandomSelectorFeature weights 200/240/90/27/120.
            let total = 200 + 240 + 90 + 27 + 120;
            let mut selection = random.next_int_bound(total);
            let entries: [(i32, Sub); 5] = [
                (200, P("red_poplar_leaf_litter")),
                (240, P("orange_poplar_leaf_litter")),
                (90, P("yellow_poplar_leaf_litter")),
                (27, P("spruce_checked")),
                (120, P("fallen_poplar_tree")),
            ];
            let mut placed = false;
            for (weight, sub) in &entries {
                if selection < *weight {
                    placed = place_sub(context, random, origin, sub);
                    break;
                }
                selection -= weight;
            }
            placed
        }
        "forest_flowers" => {
            // SimpleRandomSelectorFeature of 4 inline simple-block
            // features; consume the selector draw, omit counted.
            let _ = random.next_int_bound(4);
            omitted(context, name)
        }
        _ => return None,
    };
    Some(result)
}

/// SimpleBlockFeature outputs defined in the palette
/// (J dappled ground vegetation; JAR feature/*.json
/// to_place states, all default states). I3 fix:
/// OG SimpleBlockFeature.place checks
/// stateToPlace.canSurvive(level, origin) itself --
/// the placed-feature predicate for patch_grass_*
/// only filters matching_block_tag air, and the
/// offset modifier spreads y by trapezoid(-3,3)
/// from the WORLD_SURFACE_WG heightmap, so without
/// the canSurvive check short_grass floated in air
/// and over water (Jayson 0.16.1 defect 4).
fn simple_block_output(name: &str) -> Option<&'static str> {
    match name {
        "red_shrub" => Some("red_shrub"),
        "grass" => Some("short_grass"),
        "brown_mushroom" => Some("brown_mushroom"),
        _ => None,
    }
}

fn place_simple_block(context: &mut PlacementContext, origin: BlockPos, block: &str) -> bool {
    // OG SimpleBlockFeature.place: canSurvive gate
    // (no air check of its own; the placed predicate
    // supplies it, and setBlock would replace a
    // replaceable occupant in OG -- starter placed
    // predicates all filter air, so keep the air
    // requirement here as the placed data states).
    if !context.is_air(origin) {
        return false;
    }
    if !can_survive(context, block, origin) {
        return false;
    }
    context.set_block_by_name(origin, block)
}

/// BlockState.canSurvive subset for the placed
/// simple-block vegetation (decompiled
/// VegetationBlock/BushBlock/TallGrassBlock/
/// MushroomBlock, I3):
/// - short_grass (TallGrassBlock) and red_shrub
///   (BushBlock) extend VegetationBlock:
///   mayPlaceOn = below is #supports_vegetation
///   (substrate_overworld + farmland; starter
///   defined members dirt/grass_block/coarse_dirt).
/// - brown_mushroom (MushroomBlock) overrides
///   canSurvive = canSupportCenter(level, pos):
///   sturdy UP face centre on the block below
///   (starter: solid-render full cube; leaves/glass
///   are not solid-render, air/water/lava neither).
pub fn can_survive(context: &mut PlacementContext, block: &str, pos: BlockPos) -> bool {
    match block {
        "brown_mushroom" | "red_mushroom" => {
            context.get_block_state(pos.below()).is_solid_render()
        }
        _ => crate::net::minecraft::world::level::levelgen::blockpredicates::block_predicate::block_in_tag(
            context.block_name(pos.below()),
            "minecraft:supports_vegetation",
        ),
    }
}

/// Place one configured feature by identifier.
pub fn place(
    context: &mut PlacementContext,
    random: &mut dyn RandomSource,
    origin: BlockPos,
    configured_id: &str,
) -> bool {
    let name = strip_namespace(configured_id);
    DecorationReport::count(&mut context.report.attempts, &format!("minecraft:{name}"));
    let placed = if let Some(result) = tree_dispatch(context, random, origin, name) {
        result
    } else if let Some(result) = selector_dispatch(context, random, origin, name) {
        result
    } else if let Some(config) = ore_config(name) {
        place_ore(context, random, origin, &config)
    } else if name.starts_with("ice_cave_ore_") {
        place_ice_cave_ore(context, random, origin, name)
    } else if matches!(
        name,
        "disk_clay" | "disk_gravel" | "disk_sand" | "disk_grass" | "ice_patch"
    ) {
        place_disk(context, random, origin, name)
    } else if name == "freeze_top_layer" {
        place_freeze_top_layer(context, origin)
    } else if name == "spring_water" {
        place_spring(context, origin, "water", &["stone", "dirt"])
    } else if name == "spring_lava_overworld" {
        // Valid: stone, granite, diorite, andesite,
        // deepslate, tuff, calcite, dirt — non-starter
        // entries are substituted stone in the placed
        // world, so the check is stone/dirt (stated).
        place_spring(context, origin, "lava", &["stone", "dirt"])
    } else if name == "spring_lava_frozen" {
        // Valid: snow_block, powder_snow, packed_ice —
        // all palette-omitted, never present placed.
        place_spring(context, origin, "lava", &[])
    } else if name == "lake_lava" {
        place_lake_lava(context, random, origin)
    } else if name == "fallen_poplar_tree" {
        // Log decorators (attached brown_mushroom 0.1,
        // shelf_mushroom 0.8) omitted+counted, RNG
        // unconsumed (stated).
        DecorationReport::count(
            &mut context.report.omitted,
            "minecraft:attached_to_logs_decorator",
        );
        DecorationReport::count(
            &mut context.report.omitted,
            "minecraft:shelf_mushroom_decorator",
        );
        place_fallen_poplar_tree(context, random, origin)
    } else if let Some(block) = simple_block_output(name) {
        place_simple_block(context, origin, block)
    } else {
        omitted(context, name)
    };
    if placed {
        DecorationReport::count(
            &mut context.report.placed_attempts,
            &format!("minecraft:{name}"),
        );
    }
    placed
}

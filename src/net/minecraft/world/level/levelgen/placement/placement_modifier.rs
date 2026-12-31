//! Port of `net/minecraft/world/level/levelgen/placement`
//! PlacementModifier family — G8, TESTED_PARTIAL. Decompiled
//! individually 2026-12-31. Every modifier type present in JAR
//! placed-feature JSON is implemented with OG RNG consumption
//! and output order (count, in_square, heightmap, height_range,
//! offset, rarity_filter, biome, block_predicate_filter,
//! surface_water_depth_filter, environment_scan,
//! count_on_every_layer, noise_threshold_count,
//! noise_based_count, surface_relative_threshold_filter,
//! fixed_placement).

use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::core::direction::Direction;
use crate::net::minecraft::core::section_pos::SectionPos;
use crate::net::minecraft::util::random_source::RandomSource;
use crate::net::minecraft::util::valueproviders::int_provider::{double_of, int_of, IntProvider};
use crate::net::minecraft::world::level::biome::biome::biome_info_noise;
use crate::net::minecraft::world::level::levelgen::blockpredicates::block_predicate::{
    parse_direction, parse_heightmap, BlockPredicate,
};
use crate::net::minecraft::world::level::levelgen::heightmap::Types;
use crate::net::minecraft::world::level::levelgen::heightproviders::height_provider::HeightProvider;
use crate::platform::json::Value;

use super::placement_context::PlacementContext;

#[derive(Debug, Clone, PartialEq)]
pub enum PlacementModifier {
    Count(IntProvider),
    InSquare,
    Heightmap(Types),
    HeightRange(HeightProvider),
    Offset {
        x: IntProvider,
        y: IntProvider,
        z: IntProvider,
    },
    RarityFilter(i32),
    BiomeFilter,
    BlockPredicateFilter(BlockPredicate),
    SurfaceWaterDepthFilter(i32),
    EnvironmentScan {
        direction_of_search: Direction,
        target_condition: BlockPredicate,
        allowed_search_condition: BlockPredicate,
        max_steps: i32,
    },
    CountOnEveryLayer(IntProvider),
    NoiseThresholdCount {
        noise_level: f64,
        below_noise: i32,
        above_noise: i32,
    },
    NoiseBasedCount {
        noise_to_count_ratio: i32,
        noise_factor: f64,
        noise_offset: f64,
    },
    SurfaceRelativeThresholdFilter {
        heightmap: Types,
        min_inclusive: i32,
        max_inclusive: i32,
    },
    FixedPlacement(Vec<BlockPos>),
}

impl PlacementModifier {
    pub fn modify(
        &self,
        context: &mut PlacementContext,
        random: &mut dyn RandomSource,
        origin: BlockPos,
        output: &mut Vec<BlockPos>,
    ) {
        match self {
            PlacementModifier::Count(count) => {
                let count = count.sample(random);
                for _ in 0..count {
                    output.push(origin);
                }
            }
            PlacementModifier::InSquare => {
                let x = random.next_int_bound(16) + origin.get_x();
                let z = random.next_int_bound(16) + origin.get_z();
                output.push(BlockPos::new(x, origin.get_y(), z));
            }
            PlacementModifier::Heightmap(heightmap) => {
                let height = context.get_height(*heightmap, origin.get_x(), origin.get_z());
                if height > context.get_min_y() {
                    output.push(BlockPos::new(origin.get_x(), height, origin.get_z()));
                }
            }
            PlacementModifier::HeightRange(height) => {
                let y = height.sample(random, context.vertical_anchor_context());
                output.push(BlockPos::new(origin.get_x(), y, origin.get_z()));
            }
            PlacementModifier::Offset { x, y, z } => {
                output.push(origin.offset(x.sample(random), y.sample(random), z.sample(random)));
            }
            PlacementModifier::RarityFilter(chance) => {
                if random.next_float() < 1.0 / *chance as f32 {
                    output.push(origin);
                }
            }
            PlacementModifier::BiomeFilter => {
                let top_feature = context
                    .top_feature
                    .clone()
                    .expect("biome check on unregistered feature");
                let biome = context.get_biome(origin);
                if context.biome_has_feature(biome, &top_feature) {
                    output.push(origin);
                }
            }
            PlacementModifier::BlockPredicateFilter(predicate) => {
                if predicate.test(context, origin) {
                    output.push(origin);
                }
            }
            PlacementModifier::SurfaceWaterDepthFilter(max_water_depth) => {
                let y_ocean_floor =
                    context.get_height(Types::OceanFloor, origin.get_x(), origin.get_z());
                let y_surface_floor =
                    context.get_height(Types::WorldSurface, origin.get_x(), origin.get_z());
                if y_surface_floor - y_ocean_floor <= *max_water_depth {
                    output.push(origin);
                }
            }
            PlacementModifier::EnvironmentScan {
                direction_of_search,
                target_condition,
                allowed_search_condition,
                max_steps,
            } => {
                let mut pos = origin;
                if allowed_search_condition.test(context, pos) {
                    for _ in 0..*max_steps {
                        if target_condition.test(context, pos) {
                            output.push(pos);
                            return;
                        }
                        pos = pos.relative(*direction_of_search);
                        if context.is_outside_build_height(pos.get_y()) {
                            return;
                        }
                        if !allowed_search_condition.test(context, pos) {
                            break;
                        }
                    }
                    if target_condition.test(context, pos) {
                        output.push(pos);
                    }
                }
            }
            PlacementModifier::CountOnEveryLayer(count) => {
                let mut layer = 0;
                loop {
                    let mut found_any = false;
                    for _ in 0..count.sample(random) {
                        let x = random.next_int_bound(16) + origin.get_x();
                        let z = random.next_int_bound(16) + origin.get_z();
                        let start_y = context.get_height(Types::MotionBlocking, x, z);
                        let y = find_on_ground_y_position(context, x, start_y, z, layer);
                        if y != i32::MAX {
                            output.push(BlockPos::new(x, y, z));
                            found_any = true;
                        }
                    }
                    layer += 1;
                    if !found_any {
                        break;
                    }
                }
            }
            PlacementModifier::NoiseThresholdCount {
                noise_level,
                below_noise,
                above_noise,
            } => {
                let flower_noise =
                    biome_info_noise(origin.get_x() as f64 / 200.0, origin.get_z() as f64 / 200.0);
                let count = if flower_noise < *noise_level {
                    *below_noise
                } else {
                    *above_noise
                };
                for _ in 0..count {
                    output.push(origin);
                }
            }
            PlacementModifier::NoiseBasedCount {
                noise_to_count_ratio,
                noise_factor,
                noise_offset,
            } => {
                let flower_noise = biome_info_noise(
                    origin.get_x() as f64 / noise_factor,
                    origin.get_z() as f64 / noise_factor,
                );
                let count =
                    ((flower_noise + noise_offset) * *noise_to_count_ratio as f64).ceil() as i32;
                for _ in 0..count {
                    output.push(origin);
                }
            }
            PlacementModifier::SurfaceRelativeThresholdFilter {
                heightmap,
                min_inclusive,
                max_inclusive,
            } => {
                let surface_y =
                    context.get_height(*heightmap, origin.get_x(), origin.get_z()) as i64;
                let min_y = surface_y + *min_inclusive as i64;
                let max_y = surface_y + *max_inclusive as i64;
                if min_y <= origin.get_y() as i64 && origin.get_y() as i64 <= max_y {
                    output.push(origin);
                }
            }
            PlacementModifier::FixedPlacement(positions) => {
                let chunk_x = SectionPos::block_to_section_coord(origin.get_x());
                let chunk_z = SectionPos::block_to_section_coord(origin.get_z());
                for position in positions {
                    if chunk_x == SectionPos::block_to_section_coord(position.get_x())
                        && chunk_z == SectionPos::block_to_section_coord(position.get_z())
                    {
                        output.push(*position);
                    }
                }
            }
        }
    }

    pub fn from_json(value: &Value) -> Result<PlacementModifier, String> {
        let kind = value
            .get("type")
            .and_then(Value::as_str)
            .ok_or("placement modifier missing type")?;
        let field_int = |name: &str| -> Result<i32, String> {
            value
                .get(name)
                .map(int_of)
                .transpose()?
                .ok_or_else(|| format!("{kind} missing {name}"))
        };
        match kind {
            "minecraft:count" => Ok(PlacementModifier::Count(IntProvider::from_json(
                value.get("count").ok_or("count missing count")?,
            )?)),
            "minecraft:in_square" => Ok(PlacementModifier::InSquare),
            "minecraft:heightmap" => Ok(PlacementModifier::Heightmap(parse_heightmap(
                value
                    .get("heightmap")
                    .and_then(Value::as_str)
                    .ok_or("heightmap missing heightmap")?,
            )?)),
            "minecraft:height_range" => Ok(PlacementModifier::HeightRange(
                HeightProvider::from_json(value.get("height").ok_or("height_range height")?)?,
            )),
            "minecraft:offset" => Ok(PlacementModifier::Offset {
                x: IntProvider::from_json(value.get("x").ok_or("offset x")?)?,
                y: IntProvider::from_json(value.get("y").ok_or("offset y")?)?,
                z: IntProvider::from_json(value.get("z").ok_or("offset z")?)?,
            }),
            "minecraft:rarity_filter" => Ok(PlacementModifier::RarityFilter(field_int("chance")?)),
            "minecraft:biome" => Ok(PlacementModifier::BiomeFilter),
            "minecraft:block_predicate_filter" => Ok(PlacementModifier::BlockPredicateFilter(
                BlockPredicate::from_json(
                    value
                        .get("predicate")
                        .ok_or("block_predicate_filter predicate")?,
                )?,
            )),
            "minecraft:surface_water_depth_filter" => Ok(
                PlacementModifier::SurfaceWaterDepthFilter(field_int("max_water_depth")?),
            ),
            "minecraft:environment_scan" => Ok(PlacementModifier::EnvironmentScan {
                direction_of_search: parse_direction(
                    value
                        .get("direction_of_search")
                        .and_then(Value::as_str)
                        .ok_or("environment_scan direction_of_search")?,
                )?,
                target_condition: BlockPredicate::from_json(
                    value
                        .get("target_condition")
                        .ok_or("environment_scan target_condition")?,
                )?,
                allowed_search_condition: match value.get("allowed_search_condition") {
                    Some(condition) => BlockPredicate::from_json(condition)?,
                    None => BlockPredicate::True,
                },
                max_steps: field_int("max_steps")?,
            }),
            "minecraft:count_on_every_layer" => Ok(PlacementModifier::CountOnEveryLayer(
                IntProvider::from_json(value.get("count").ok_or("count_on_every_layer count")?)?,
            )),
            "minecraft:noise_threshold_count" => Ok(PlacementModifier::NoiseThresholdCount {
                noise_level: double_of(
                    value
                        .get("noise_level")
                        .ok_or("noise_threshold_count noise_level")?,
                )?,
                below_noise: field_int("below_noise")?,
                above_noise: field_int("above_noise")?,
            }),
            "minecraft:noise_based_count" => Ok(PlacementModifier::NoiseBasedCount {
                noise_to_count_ratio: field_int("noise_to_count_ratio")?,
                noise_factor: double_of(
                    value
                        .get("noise_factor")
                        .ok_or("noise_based_count noise_factor")?,
                )?,
                noise_offset: value
                    .get("noise_offset")
                    .map(double_of)
                    .transpose()?
                    .unwrap_or(0.0),
            }),
            "minecraft:surface_relative_threshold_filter" => {
                Ok(PlacementModifier::SurfaceRelativeThresholdFilter {
                    heightmap: parse_heightmap(
                        value
                            .get("heightmap")
                            .and_then(Value::as_str)
                            .ok_or("surface_relative_threshold_filter heightmap")?,
                    )?,
                    min_inclusive: value
                        .get("min_inclusive")
                        .map(int_of)
                        .transpose()?
                        .unwrap_or(i32::MIN),
                    max_inclusive: value
                        .get("max_inclusive")
                        .map(int_of)
                        .transpose()?
                        .unwrap_or(i32::MAX),
                })
            }
            "minecraft:fixed_placement" => {
                let positions = value
                    .get("positions")
                    .and_then(Value::as_array)
                    .ok_or("fixed_placement positions")?;
                let mut parsed = Vec::new();
                for position in positions {
                    let coords = position
                        .as_array()
                        .ok_or("fixed position must be [x,y,z]")?;
                    if coords.len() != 3 {
                        return Err("fixed position must be [x,y,z]".to_string());
                    }
                    parsed.push(BlockPos::new(
                        int_of(&coords[0])?,
                        int_of(&coords[1])?,
                        int_of(&coords[2])?,
                    ));
                }
                Ok(PlacementModifier::FixedPlacement(parsed))
            }
            other => Err(format!("unknown placement modifier type {other}")),
        }
    }
}

fn find_on_ground_y_position(
    context: &mut PlacementContext,
    x_start: i32,
    y_start: i32,
    z_start: i32,
    layer_to_place_on: i32,
) -> i32 {
    let mut current_layer = 0;
    let mut current_block = context.block_name(BlockPos::new(x_start, y_start, z_start));
    let min_y = context.get_min_y();
    for y in (min_y + 1..=y_start).rev() {
        let below_block = context.block_name(BlockPos::new(x_start, y - 1, z_start));
        if !is_empty(below_block) && is_empty(current_block) && below_block != "bedrock" {
            if current_layer == layer_to_place_on {
                return y;
            }
            current_layer += 1;
        }
        current_block = below_block;
    }
    i32::MAX
}

fn is_empty(name: &str) -> bool {
    // OG CountOnEveryLayerPlacement.isEmpty:
    // isAir || WATER || LAVA (I3: fluids are real
    // placed blocks since G9/G10; air-only made the
    // ground scan stop on water/lava surfaces).
    matches!(name, "air" | "water" | "lava")
}

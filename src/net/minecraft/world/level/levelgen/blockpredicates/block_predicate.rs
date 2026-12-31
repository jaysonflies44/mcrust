//! Port of `net/minecraft/world/level/levelgen/blockpredicates`
//! BlockPredicate family — G8, TESTED_PARTIAL. Decompiled
//! individually 2026-12-31.
//!
//! All predicate types present in JAR placed-feature JSON are
//! implemented against the placed starter palette: matching a
//! non-starter block/tag/fluid is false because that block was
//! substituted/omitted during terrain fill (counted there);
//! matching_fluids water/lava match real placed fluid
//! (G9/G10). Tag membership below is
//! the starter-relevant subset
//! of the JAR tag data (audited 2026-12-31).

use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::core::direction::Direction;
use crate::net::minecraft::util::valueproviders::int_provider::int_of;
use crate::net::minecraft::world::level::levelgen::heightmap::Types;
use crate::net::minecraft::world::level::levelgen::placement::placement_context::PlacementContext;
use crate::platform::json::Value;

#[derive(Debug, Clone, PartialEq)]
pub enum BlockPredicate {
    True,
    AllOf(Vec<BlockPredicate>),
    AnyOf(Vec<BlockPredicate>),
    Not(Box<BlockPredicate>),
    MatchingBlocks {
        blocks: Vec<String>,
        offset: [i32; 3],
    },
    MatchingBlockTag {
        tag: String,
        offset: [i32; 3],
    },
    MatchingFluids {
        fluids: Vec<String>,
        offset: [i32; 3],
    },
    WouldSurvive {
        state: String,
        offset: [i32; 3],
    },
    Solid {
        offset: [i32; 3],
    },
    Replaceable {
        offset: [i32; 3],
    },
    HasSturdyFace {
        direction: Direction,
        offset: [i32; 3],
    },
    BelowHeightmap {
        heightmap: Types,
        offset: [i32; 3],
    },
    InsideWorldBounds {
        offset: [i32; 3],
    },
    VolumeMatch {
        match_predicate: Box<BlockPredicate>,
        min: [i32; 3],
        max: [i32; 3],
    },
}

fn offset_pos(origin: BlockPos, offset: [i32; 3]) -> BlockPos {
    origin.offset(offset[0], offset[1], offset[2])
}

/// Starter-relevant block tag membership (placed palette).
pub fn block_in_tag(name: &str, tag: &str) -> bool {
    match tag {
        "minecraft:air" => name == "air",
        // J: dirt tag = dirt, coarse_dirt, rooted_dirt.
        "minecraft:dirt" => matches!(name, "dirt" | "coarse_dirt"),
        "minecraft:sand" => name == "sand",
        "minecraft:leaves" => matches!(
            name,
            "oak_leaves"
                | "spruce_leaves"
                | "red_poplar_leaves"
                | "orange_poplar_leaves"
                | "yellow_poplar_leaves"
        ),
        "minecraft:logs" | "minecraft:logs_that_burn" => {
            matches!(name, "oak_log" | "spruce_log" | "poplar_log")
        }
        "minecraft:oak_logs" => name == "oak_log",
        "minecraft:spruce_logs" => name == "spruce_log",
        "minecraft:poplar_logs" => name == "poplar_log",
        // JAR replaceable tag (leaves are not in it).
        "minecraft:replaceable" => {
            matches!(
                name,
                "air" | "water" | "lava" | "short_grass" | "red_shrub" | "leaf_litter"
            )
        }
        // JAR replaceable_by_trees: leaves + short_grass +
        // leaf_litter + water among defined blocks (red_shrub
        // and brown_mushroom are NOT in the tag).
        "minecraft:replaceable_by_trees" => {
            matches!(
                name,
                "air"
                    | "oak_leaves"
                    | "spruce_leaves"
                    | "red_poplar_leaves"
                    | "orange_poplar_leaves"
                    | "yellow_poplar_leaves"
                    | "short_grass"
                    | "leaf_litter"
                    | "water"
            )
        }
        // features_cannot_replace + leaves + logs.
        "minecraft:lava_pool_stone_cannot_replace" => {
            matches!(name, "bedrock" | "oak_leaves" | "oak_log")
        }
        "minecraft:base_stone_overworld"
        | "minecraft:stone_ore_replaceables"
        | "minecraft:ice_crevasse_replaceables" => name == "stone",
        // cannot_replace = #dirt + #mud + #moss + podzol:
        // dirt and coarse_dirt among defined (grass_block is
        // replaced by dirt under trunks, OG soil provider).
        "minecraft:cannot_replace_below_tree_trunk" => {
            matches!(name, "dirt" | "coarse_dirt")
        }
        // supports_vegetation = substrate_overworld +
        // farmland; substrate includes grass_block + #dirt.
        "minecraft:supports_vegetation" | "minecraft:substrate_overworld" => {
            matches!(name, "dirt" | "grass_block" | "coarse_dirt")
        }
        // supports_sugar_cane = substrate_overworld
        // + #sand (sand/red_sand defined).
        "minecraft:supports_sugar_cane" => matches!(
            name,
            "dirt" | "grass_block" | "coarse_dirt" | "sand" | "red_sand"
        ),
        // supports_cactus = #sand.
        "minecraft:supports_cactus" => matches!(name, "sand" | "red_sand"),
        // supports_mangrove_propagule =
        // supports_vegetation + clay (clay undefined).
        "minecraft:supports_mangrove_propagule" => {
            matches!(name, "dirt" | "grass_block" | "coarse_dirt")
        }
        "minecraft:features_cannot_replace" | "minecraft:uncarvable" => name == "bedrock",
        // Tags with no starter members (nylium,
        // overrides_mushroom_light_requirement,
        // cannot_support_kelp, deepslate/height-specific/
        // ice-cave ore replaceables, ...): false for placed
        // blocks, exactly as the substituted world presents.
        _ => false,
    }
}

pub fn is_solid_name(name: &str) -> bool {
    // BlockState.isSolid starter form: full-cube collision
    // blocks; air/water empty, leaves/glass excluded here
    // as in G8 (predicate Solid uses isSolid; leaves/glass
    // full-cube collision makes OG isSolid true — kept G8
    // behaviour for feature placement, stated).
    !matches!(
        name,
        "air"
            | "oak_leaves"
            | "spruce_leaves"
            | "red_poplar_leaves"
            | "orange_poplar_leaves"
            | "yellow_poplar_leaves"
            | "glass"
            | "water"
            | "short_grass"
            | "red_shrub"
            | "brown_mushroom"
            | "leaf_litter"
            | "poplar_sapling"
    )
}

impl BlockPredicate {
    pub fn test(&self, context: &mut PlacementContext, origin: BlockPos) -> bool {
        match self {
            BlockPredicate::True => true,
            BlockPredicate::AllOf(predicates) => predicates.iter().all(|p| p.test(context, origin)),
            BlockPredicate::AnyOf(predicates) => predicates.iter().any(|p| p.test(context, origin)),
            BlockPredicate::Not(predicate) => !predicate.test(context, origin),
            BlockPredicate::MatchingBlocks { blocks, offset } => {
                let name = context.block_name(offset_pos(origin, *offset));
                blocks
                    .iter()
                    .any(|block| block.strip_prefix("minecraft:").unwrap_or(block) == name)
            }
            BlockPredicate::MatchingBlockTag { tag, offset } => {
                let name = context.block_name(offset_pos(origin, *offset));
                block_in_tag(name, tag)
            }
            BlockPredicate::MatchingFluids { fluids, offset } => {
                // G9/G10: real fluid state at the offset
                // position (water and lava placed).
                let state = context.get_block_state(offset_pos(origin, *offset));
                let fluid = state.get_fluid_state().get_type();
                fluids
                    .iter()
                    .any(|f| f.strip_prefix("minecraft:").unwrap_or(f) == fluid.name())
            }
            BlockPredicate::WouldSurvive { state, offset } => {
                would_survive(context, state, offset_pos(origin, *offset))
            }
            BlockPredicate::Solid { offset } => {
                is_solid_name(context.block_name(offset_pos(origin, *offset)))
            }
            BlockPredicate::Replaceable { offset } => {
                let name = context.block_name(offset_pos(origin, *offset));
                block_in_tag(name, "minecraft:replaceable")
            }
            BlockPredicate::HasSturdyFace {
                direction: _,
                offset,
            } => {
                // Starter solid blocks are full cubes: every face
                // is sturdy. Leaves/glass/air are not.
                is_solid_name(context.block_name(offset_pos(origin, *offset)))
            }
            BlockPredicate::BelowHeightmap { heightmap, offset } => {
                let pos = offset_pos(origin, *offset);
                pos.get_y() < context.get_height(*heightmap, pos.get_x(), pos.get_z())
            }
            BlockPredicate::InsideWorldBounds { offset } => {
                !context.is_outside_build_height(offset_pos(origin, *offset).get_y())
            }
            BlockPredicate::VolumeMatch {
                match_predicate,
                min,
                max,
            } => {
                for ox in min[0]..=max[0] {
                    for oz in min[2]..=max[2] {
                        for oy in min[1]..=max[1] {
                            if !match_predicate.test(context, origin.offset(ox, oy, oz)) {
                                return false;
                            }
                        }
                    }
                }
                true
            }
        }
    }

    pub fn from_json(value: &Value) -> Result<BlockPredicate, String> {
        let kind = value
            .get("type")
            .and_then(Value::as_str)
            .ok_or("block predicate missing type")?;
        let offset = parse_offset(value.get("offset"))?;
        let predicates = |value: &Value| -> Result<Vec<BlockPredicate>, String> {
            value
                .get("predicates")
                .and_then(Value::as_array)
                .ok_or("combining predicate missing predicates")?
                .iter()
                .map(BlockPredicate::from_json)
                .collect()
        };
        match kind {
            "minecraft:true" => Ok(BlockPredicate::True),
            "minecraft:all_of" => Ok(BlockPredicate::AllOf(predicates(value)?)),
            "minecraft:any_of" => Ok(BlockPredicate::AnyOf(predicates(value)?)),
            "minecraft:not" => Ok(BlockPredicate::Not(Box::new(BlockPredicate::from_json(
                value.get("predicate").ok_or("not missing predicate")?,
            )?))),
            "minecraft:matching_blocks" => Ok(BlockPredicate::MatchingBlocks {
                blocks: string_or_list(value.get("blocks").ok_or("matching_blocks blocks")?)?,
                offset,
            }),
            "minecraft:matching_block_tag" => Ok(BlockPredicate::MatchingBlockTag {
                tag: value
                    .get("tag")
                    .and_then(Value::as_str)
                    .ok_or("matching_block_tag tag")?
                    .to_string(),
                offset,
            }),
            "minecraft:matching_fluids" => Ok(BlockPredicate::MatchingFluids {
                fluids: string_or_list(value.get("fluids").ok_or("matching_fluids fluids")?)?,
                offset,
            }),
            "minecraft:would_survive" => Ok(BlockPredicate::WouldSurvive {
                state: state_name(value.get("state").ok_or("would_survive state")?)?,
                offset,
            }),
            "minecraft:solid" => Ok(BlockPredicate::Solid { offset }),
            "minecraft:replaceable" => Ok(BlockPredicate::Replaceable { offset }),
            "minecraft:has_sturdy_face" => Ok(BlockPredicate::HasSturdyFace {
                direction: parse_direction(
                    value
                        .get("direction")
                        .and_then(Value::as_str)
                        .ok_or("has_sturdy_face direction")?,
                )?,
                offset,
            }),
            "minecraft:below_heightmap" => Ok(BlockPredicate::BelowHeightmap {
                heightmap: parse_heightmap(
                    value
                        .get("heightmap")
                        .and_then(Value::as_str)
                        .ok_or("below_heightmap heightmap")?,
                )?,
                offset,
            }),
            "minecraft:inside_world_bounds" => Ok(BlockPredicate::InsideWorldBounds { offset }),
            "minecraft:volume_match" => Ok(BlockPredicate::VolumeMatch {
                match_predicate: Box::new(BlockPredicate::from_json(
                    value.get("match").ok_or("volume_match match")?,
                )?),
                min: parse_offset(value.get("min"))?,
                max: parse_offset(value.get("max"))?,
            }),
            other => Err(format!("unknown block predicate type {other}")),
        }
    }
}

/// canSurvive subset for the states named in JAR placed
/// features (saplings/vegetation/sugar cane/cactus/propagule).
fn would_survive(context: &mut PlacementContext, state: &str, pos: BlockPos) -> bool {
    let name = state.strip_prefix("minecraft:").unwrap_or(state);
    let below = context.block_name(pos.below());
    match name {
        "sugar_cane" => {
            // SugarCaneBlock.canSurvive: sugar cane
            // below, or supports_sugar_cane below with
            // water/frosted_ice horizontally adjacent
            // to the block below (frosted_ice is not a
            // starter definition; water is real, G9).
            if below == "sugar_cane" {
                return true;
            }
            if !block_in_tag(below, "minecraft:supports_sugar_cane") {
                return false;
            }
            let below_pos = pos.below();
            [
                below_pos.north(),
                below_pos.south(),
                below_pos.west(),
                below_pos.east(),
            ]
            .iter()
            .any(|&adjacent| context.block_name(adjacent) == "water")
        }
        "cactus" => block_in_tag(below, "minecraft:supports_cactus"),
        "mangrove_propagule" => block_in_tag(below, "minecraft:supports_mangrove_propagule"),
        // MushroomBlock.canSurvive = canSupportCenter
        // (sturdy UP face centre below), NOT
        // supports_vegetation (I3 audit).
        "brown_mushroom" | "red_mushroom" => context.get_block_state(pos.below()).is_solid_render(),
        // Saplings and other vegetation: supports_vegetation.
        _ => block_in_tag(below, "minecraft:supports_vegetation"),
    }
}

pub fn parse_offset(value: Option<&Value>) -> Result<[i32; 3], String> {
    match value {
        None => Ok([0, 0, 0]),
        Some(Value::Array(items)) if items.len() == 3 => {
            Ok([int_of(&items[0])?, int_of(&items[1])?, int_of(&items[2])?])
        }
        Some(_) => Err("offset must be [x, y, z]".to_string()),
    }
}

fn string_or_list(value: &Value) -> Result<Vec<String>, String> {
    match value {
        Value::String(s) => Ok(vec![s.clone()]),
        Value::Array(items) => items
            .iter()
            .map(|item| {
                item.as_str()
                    .map(str::to_string)
                    .ok_or_else(|| "expected string in list".to_string())
            })
            .collect(),
        _ => Err("expected string or list".to_string()),
    }
}

fn state_name(value: &Value) -> Result<String, String> {
    match value {
        Value::String(s) => Ok(s.clone()),
        Value::Object(_) => value
            .get("Name")
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| "block state object missing Name".to_string()),
        _ => Err("block state must be string or object".to_string()),
    }
}

pub fn parse_direction(name: &str) -> Result<Direction, String> {
    match name {
        "down" => Ok(Direction::Down),
        "up" => Ok(Direction::Up),
        "north" => Ok(Direction::North),
        "south" => Ok(Direction::South),
        "west" => Ok(Direction::West),
        "east" => Ok(Direction::East),
        other => Err(format!("unknown direction {other}")),
    }
}

pub fn parse_heightmap(name: &str) -> Result<Types, String> {
    match name {
        "WORLD_SURFACE_WG" => Ok(Types::WorldSurfaceWg),
        "WORLD_SURFACE" => Ok(Types::WorldSurface),
        "OCEAN_FLOOR_WG" => Ok(Types::OceanFloorWg),
        "OCEAN_FLOOR" => Ok(Types::OceanFloor),
        "MOTION_BLOCKING" => Ok(Types::MotionBlocking),
        "MOTION_BLOCKING_NO_LEAVES" => Ok(Types::MotionBlockingNoLeaves),
        other => Err(format!("unknown heightmap {other}")),
    }
}

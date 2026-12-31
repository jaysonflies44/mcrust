//! Port of `net/minecraft/world/level/levelgen/feature/OreFeature`
//! and AbstractOreFeature — G8, TESTED_PARTIAL. Decompiled
//! individually 2026-12-31.
//!
//! Geometry/RNG transcribed exactly (direction, spread,
//! ellipsoid centres/radii, overlap culling, column min/max,
//! air-exposure discard). Starter palette: ore outputs are
//! substituted with stone and counted by OG identifier (ore_dirt
//! places dirt exactly); target matching runs against placed
//! blocks, so substituted deepslate/tuff/granite terrain reads
//! as stone and matches the stone-ore-replaceables branch —
//! counted, documented palette interaction.

use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::util::mth;
use crate::net::minecraft::util::random_source::RandomSource;
use crate::net::minecraft::world::level::levelgen::heightmap::Types;
use crate::net::minecraft::world::level::levelgen::placement::placement_context::{
    DecorationReport, PlacementContext,
};

/// One BlockReplacement: target predicate over placed block
/// name + Y, output OG block name.
pub struct OreTarget {
    pub matches: fn(&str, i32) -> bool,
    pub output: &'static str,
}

pub struct OreConfig {
    pub targets: Vec<OreTarget>,
    pub size: i32,
    pub discard_chance_on_air_exposure: f32,
}

fn stone_ore_replaceables(name: &str, _y: i32) -> bool {
    name == "stone"
}

fn never(_name: &str, _y: i32) -> bool {
    false
}

fn base_stone_overworld(name: &str, _y: i32) -> bool {
    name == "stone"
}

/// oreTargetList(stoneOre, deepslateOre): stone branch first;
/// deepslate/height-specific branches cannot match placed
/// starter blocks (substituted to stone during fill).
pub fn ore_target_list(stone_ore: &'static str, deepslate_ore: &'static str) -> Vec<OreTarget> {
    vec![
        OreTarget {
            matches: stone_ore_replaceables,
            output: stone_ore,
        },
        OreTarget {
            matches: never,
            output: deepslate_ore,
        },
    ]
}

pub fn single_target(output: &'static str) -> Vec<OreTarget> {
    vec![OreTarget {
        matches: base_stone_overworld,
        output,
    }]
}

fn should_skip_air_check(random: &mut dyn RandomSource, discard_chance: f32) -> bool {
    if discard_chance <= 0.0 {
        true
    } else if discard_chance >= 1.0 {
        false
    } else {
        random.next_float() >= discard_chance
    }
}

fn is_adjacent_to_air(context: &mut PlacementContext, pos: BlockPos) -> bool {
    for offset in [
        (0, -1, 0),
        (0, 1, 0),
        (0, 0, -1),
        (0, 0, 1),
        (-1, 0, 0),
        (1, 0, 0),
    ] {
        if context.is_air(pos.offset(offset.0, offset.1, offset.2)) {
            return true;
        }
    }
    false
}

pub fn place_ore(
    context: &mut PlacementContext,
    random: &mut dyn RandomSource,
    origin: BlockPos,
    config: &OreConfig,
) -> bool {
    let dir = random.next_float() * std::f32::consts::PI;
    let spread_xy = config.size as f32 / 8.0;
    let max_radius = mth::ceil_f32((config.size as f32 / 16.0 * 2.0 + 1.0) / 2.0);
    let x0 = origin.get_x() as f64 + (dir as f64).sin() * spread_xy as f64;
    let x1 = origin.get_x() as f64 - (dir as f64).sin() * spread_xy as f64;
    let z0 = origin.get_z() as f64 + (dir as f64).cos() * spread_xy as f64;
    let z1 = origin.get_z() as f64 - (dir as f64).cos() * spread_xy as f64;
    let y0 = (origin.get_y() + random.next_int_bound(3) - 2) as f64;
    let y1 = (origin.get_y() + random.next_int_bound(3) - 2) as f64;
    let x_start = origin.get_x() - mth::ceil_f32(spread_xy) - max_radius;
    let y_start = origin.get_y() - 2 - max_radius;
    let z_start = origin.get_z() - mth::ceil_f32(spread_xy) - max_radius;
    let size_xz = 2 * (mth::ceil_f32(spread_xy) + max_radius);
    // anyHeightMatches(OCEAN_FLOOR_WG, ...) over the bounding
    // box; border columns use the center-chunk heightmap only
    // (outside columns cannot match, counted as border reads).
    let mut any_height_matches = false;
    for x in x_start..x_start + size_xz {
        for z in z_start..z_start + size_xz {
            let height = context.get_height(Types::OceanFloorWg, x, z);
            if height >= y_start {
                any_height_matches = true;
            }
        }
    }
    if !any_height_matches {
        return false;
    }
    do_place(
        context, random, config, x0, x1, z0, z1, y0, y1, x_start, z_start, size_xz,
    )
}

#[allow(clippy::too_many_arguments)] // OG doPlace shape
fn do_place(
    context: &mut PlacementContext,
    random: &mut dyn RandomSource,
    config: &OreConfig,
    x0: f64,
    x1: f64,
    z0: f64,
    z1: f64,
    y0: f64,
    y1: f64,
    x_start: i32,
    z_start: i32,
    size_xz: i32,
) -> bool {
    let size = config.size;
    let mut placed = 0usize;
    let mut data = vec![0.0f64; (size * 4) as usize];
    let mut max_radius = 0.0f64;
    for i in 0..size {
        let step = i as f32 / size as f32;
        let xx = mth::lerp_f64(step as f64, x0, x1);
        let yy = mth::lerp_f64(step as f64, y0, y1);
        let zz = mth::lerp_f64(step as f64, z0, z1);
        let ss = random.next_double() * size as f64 / 16.0;
        let r = ((mth::sin(std::f64::consts::PI * step as f64) as f64 + 1.0) * ss + 1.0) / 2.0;
        data[(i * 4) as usize] = xx;
        data[(i * 4 + 1) as usize] = yy;
        data[(i * 4 + 2) as usize] = zz;
        data[(i * 4 + 3) as usize] = r;
        max_radius = max_radius.max(r);
    }
    let step_dist = mth::length_f64_3(x1 - x0, y1 - y0, z1 - z0) / size as f64;
    for i in 0..size - 1 {
        if data[(i * 4 + 3) as usize] <= 0.0 {
            continue;
        }
        let radius = data[(i * 4 + 3) as usize];
        for j in i + 1..size {
            let other_radius = data[(j * 4 + 3) as usize];
            if other_radius <= 0.0 {
                continue;
            }
            let dist = (j - i) as f64 * step_dist;
            let dr = radius - other_radius;
            if dr * dr > dist * dist {
                if dr <= 0.0 {
                    data[(i * 4 + 3) as usize] = -1.0;
                    break;
                }
                data[(j * 4 + 3) as usize] = -1.0;
            }
            if dist > max_radius {
                break;
            }
        }
    }
    let lowest_allowed_y = context.get_min_y();
    let highest_allowed_y = context.get_max_y();
    let grid_max_x = x_start + size_xz - 1;
    let grid_max_z = z_start + size_xz - 1;
    let mut column_min_y = vec![i32::MAX; (size_xz * size_xz) as usize];
    let mut column_max_y = vec![i32::MIN; (size_xz * size_xz) as usize];
    let mut touched_min_x = size_xz;
    let mut touched_max_x = -1;
    let mut touched_min_z = size_xz;
    let mut touched_max_z = -1;
    for i in 0..size {
        let r = data[(i * 4 + 3) as usize];
        if r < 0.0 {
            continue;
        }
        let r_sq = r * r;
        let xx = data[(i * 4) as usize];
        let yy = data[(i * 4 + 1) as usize];
        let zz = data[(i * 4 + 2) as usize];
        let x_min = mth::floor_f64(xx - r).max(x_start);
        let z_min = mth::floor_f64(zz - r).max(z_start);
        let x_max = mth::floor_f64(xx + r).clamp(x_min, grid_max_x);
        let z_max = mth::floor_f64(zz + r).clamp(z_min, grid_max_z);
        touched_min_x = touched_min_x.min(x_min - x_start);
        touched_max_x = touched_max_x.max(x_max - x_start);
        touched_min_z = touched_min_z.min(z_min - z_start);
        touched_max_z = touched_max_z.max(z_max - z_start);
        for x in x_min..=x_max {
            let dx = x as f64 + 0.5 - xx;
            let remaining_after_x = r_sq - dx * dx;
            if remaining_after_x <= 0.0 {
                continue;
            }
            let row_offset = (x - x_start) * size_xz - z_start;
            for z in z_min..=z_max {
                let dz = z as f64 + 0.5 - zz;
                let remaining = remaining_after_x - dz * dz;
                if remaining <= 0.0 {
                    continue;
                }
                let half_span = remaining.sqrt();
                let y_low = (mth::floor_f64(yy - 0.5 - half_span) + 1).max(lowest_allowed_y);
                let y_high = (mth::ceil_f64(yy - 0.5 + half_span) - 1).min(highest_allowed_y);
                if y_low <= y_high {
                    let index = (row_offset + z) as usize;
                    column_min_y[index] = column_min_y[index].min(y_low);
                    column_max_y[index] = column_max_y[index].max(y_high);
                }
            }
        }
    }
    for grid_x in touched_min_x..=touched_max_x {
        let x = x_start + grid_x;
        let row_offset = grid_x * size_xz;
        for grid_z in touched_min_z..=touched_max_z {
            let index = (row_offset + grid_z) as usize;
            let y_min = column_min_y[index];
            if y_min == i32::MAX {
                continue;
            }
            let y_max = column_max_y[index];
            let z = z_start + grid_z;
            for y in y_min..=y_max {
                let pos = BlockPos::new(x, y, z);
                let name = context.block_name(pos);
                for target in &config.targets {
                    if (target.matches)(name, y) {
                        let skip_check =
                            should_skip_air_check(random, config.discard_chance_on_air_exposure);
                        if skip_check || !is_adjacent_to_air(context, pos) {
                            place_ore_block(context, pos, target.output);
                            placed += 1;
                        }
                        break;
                    }
                }
            }
        }
    }
    placed > 0
}

fn place_ore_block(context: &mut PlacementContext, pos: BlockPos, output: &str) {
    if context.registries.block_by_name(output).is_some() {
        context.set_block_by_name(pos, output);
    } else if context.set_block_by_name(pos, "stone") {
        DecorationReport::count(
            &mut context.report.substituted,
            &format!("minecraft:{output}"),
        );
    }
}

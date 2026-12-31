//! Port of `net.minecraft.client.particle.TerrainParticle`,
//! H particles, TESTED_PARTIAL. Decompiled individually
//! and bytecode-checked 2026-12-31 (research/decompiled/
//! h_particles); sprite table traced from the JAR model
//! JSONs (tools/evidence_h_particles.py).
//!
//! OG constructor: sprite = the block model's particle
//! material, gravity 1.0, colour 0.6 grey multiplied by
//! the block tint source's colorAsTerrainParticle (grass
//! block returns -1/white over its dirt particle texture;
//! oak leaves use the foliage tint), quadSize /= 2 (so
//! 0.05..0.1 half-extent), uo/vo = rand*3 each. UVs are a
//! random quarter of the sprite: u in [uo/4, (uo+1)/4]
//! (getU0/getU1 swapped), v in [vo/4, (vo+1)/4].
//!
//! Providers (ParticleTypes.BLOCK / CRUMBLING /
//! DUST_PILLAR registrations): Provider plain;
//! CrumblingProvider zeroes speed, lifetime randInt(10)+1;
//! DustPillarProvider gaussian/30 horizontal, yAux +
//! gaussian/2 vertical, lifetime randInt(20)+20. All
//! refuse air / moving_piston / !shouldSpawnTerrain-
//! Particles states. There is no DiggingParticle class in
//! 26.4.1: mining-hit particles are TerrainParticles from
//! ClientLevel.addBreakingParticles (see particle_engine).

use super::single_quad_particle::SingleQuadParticle;
use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::util::random_source::RandomSource;
use crate::net::minecraft::world::level::block::blocks;

/// FoliageColor.FOLIAGE_DEFAULT (bytecode -12012264 =
/// 0xFF48B518): the oak-leaves terrain tint subset. OG
/// averages the biome foliage colour at the position;
/// per-biome averaging is deferred (stated), the caller
/// may pass a better tint to `new_with_tint`.
pub const FOLIAGE_DEFAULT_TINT: [f32; 3] = [
    0x48 as f32 / 255.0,
    0xB5 as f32 / 255.0,
    0x18 as f32 / 255.0,
];

#[derive(Clone, Debug)]
pub struct TerrainParticle {
    pub quad: SingleQuadParticle,
    pub block_id: i32,
    pub pos: BlockPos,
    uo: f32,
    vo: f32,
}

impl TerrainParticle {
    /// OG TerrainParticle(level, x, y, z, xa, ya, za,
    /// state, pos) with the starter tint subset.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        random: &mut dyn RandomSource,
        x: f64,
        y: f64,
        z: f64,
        xa: f64,
        ya: f64,
        za: f64,
        block_id: i32,
        pos: BlockPos,
    ) -> Self {
        Self::new_with_tint(
            random,
            x,
            y,
            z,
            xa,
            ya,
            za,
            block_id,
            pos,
            terrain_tint(block_id),
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn new_with_tint(
        random: &mut dyn RandomSource,
        x: f64,
        y: f64,
        z: f64,
        xa: f64,
        ya: f64,
        za: f64,
        block_id: i32,
        pos: BlockPos,
        tint: [f32; 3],
    ) -> Self {
        let mut quad = SingleQuadParticle::new(random, x, y, z, xa, ya, za);
        quad.particle.gravity = 1.0;
        quad.r_col = 0.6 * tint[0];
        quad.g_col = 0.6 * tint[1];
        quad.b_col = 0.6 * tint[2];
        quad.quad_size /= 2.0;
        let uo = random.next_float() * 3.0;
        let vo = random.next_float() * 3.0;
        Self {
            quad,
            block_id,
            pos,
            uo,
            vo,
        }
    }

    /// Random-quarter sprite UVs [u0, v0, u1, v1] with the
    /// OG getU0/getU1 order (u0 > u1).
    pub fn uv(&self) -> [f32; 4] {
        [
            (self.uo + 1.0) / 4.0,
            self.vo / 4.0,
            self.uo / 4.0,
            (self.vo + 1.0) / 4.0,
        ]
    }

    pub fn texture(&self) -> Option<&'static str> {
        particle_texture(self.block_id)
    }
}

/// OG createTerrainParticle gate: not air, not
/// moving_piston (not a starter block), and
/// shouldSpawnTerrainParticles (starter blocks: all
/// defined solids; fluids render INVISIBLE and their
/// break/hit paths never reach here — landing/sprint on
/// water/lava are refused by the caller like OG's
/// render-shape check).
pub fn should_spawn_terrain_particles(block_id: i32) -> bool {
    particle_texture(block_id).is_some()
        && !matches!(block_id, blocks::AIR | blocks::WATER | blocks::LAVA)
}

/// Block tint subset for terrain particles (see module
/// docs): white except oak leaves foliage.
pub fn terrain_tint(block_id: i32) -> [f32; 3] {
    if block_id == blocks::OAK_LEAVES {
        FOLIAGE_DEFAULT_TINT
    } else {
        [1.0, 1.0, 1.0]
    }
}

/// The block model's particle sprite (textures.particle
/// resolved through the parent chain in the JAR model
/// JSONs; evidence_h_particles.py re-derives every entry).
/// Notable OG values: grass_block -> block/dirt,
/// snow_block -> block/snow, oak_log -> block/oak_log
/// (side), red_sandstone -> block/red_sandstone (side).
/// None for air and undefined/reserved blocks.
pub fn particle_texture(block_id: i32) -> Option<&'static str> {
    Some(match block_id {
        blocks::STONE => "block/stone",
        blocks::GRASS_BLOCK => "block/dirt",
        blocks::DIRT => "block/dirt",
        blocks::COBBLESTONE => "block/cobblestone",
        blocks::OAK_PLANKS => "block/oak_planks",
        blocks::BEDROCK => "block/bedrock",
        blocks::WATER => "block/water_still",
        blocks::LAVA => "block/lava_still",
        blocks::SAND => "block/sand",
        blocks::OAK_LOG => "block/oak_log",
        blocks::OAK_LEAVES => "block/oak_leaves",
        blocks::GLASS => "block/glass",
        blocks::OBSIDIAN => "block/obsidian",
        blocks::RED_SAND => "block/red_sand",
        blocks::ICE => "block/ice",
        blocks::SNOW_BLOCK => "block/snow",
        blocks::WHITE_TERRACOTTA => "block/white_terracotta",
        blocks::ORANGE_TERRACOTTA => "block/orange_terracotta",
        blocks::MAGENTA_TERRACOTTA => "block/magenta_terracotta",
        blocks::LIGHT_BLUE_TERRACOTTA => "block/light_blue_terracotta",
        blocks::YELLOW_TERRACOTTA => "block/yellow_terracotta",
        blocks::LIME_TERRACOTTA => "block/lime_terracotta",
        blocks::PINK_TERRACOTTA => "block/pink_terracotta",
        blocks::GRAY_TERRACOTTA => "block/gray_terracotta",
        blocks::LIGHT_GRAY_TERRACOTTA => "block/light_gray_terracotta",
        blocks::CYAN_TERRACOTTA => "block/cyan_terracotta",
        blocks::PURPLE_TERRACOTTA => "block/purple_terracotta",
        blocks::BLUE_TERRACOTTA => "block/blue_terracotta",
        blocks::BROWN_TERRACOTTA => "block/brown_terracotta",
        blocks::GREEN_TERRACOTTA => "block/green_terracotta",
        blocks::RED_TERRACOTTA => "block/red_terracotta",
        blocks::BLACK_TERRACOTTA => "block/black_terracotta",
        blocks::TERRACOTTA => "block/terracotta",
        blocks::PACKED_ICE => "block/packed_ice",
        blocks::RED_SANDSTONE => "block/red_sandstone",
        blocks::BLUE_ICE => "block/blue_ice",
        _ => return None,
    })
}

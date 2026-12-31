//! Port of `net/minecraft/world/level/block/state/BlockState`
//! (+ BlockBehaviour.BlockStateBase resolved state) — C1, extended
//! C2, TESTED_PARTIAL.
//!
//! Decompiled individually and bytecode-checked 2026-12-30. A state is
//! (block registry id, state index within the block's StateDefinition,
//! property values). Identity semantics of Java (states are interned
//! per block) become value equality here, which is equivalent for
//! lookup. Deferred: FULL_CODEC/CODEC (serialization), initCache
//! derived data (occlusion shapes, solid render — need shapes,
//! later tasks), global BLOCK_STATE_REGISTRY ids (require every
//! block's states; see DECISIONS.md C1).
//!
//! C2 resolved flags (BlockStateBase cache equivalents, computed in
//! Block::state_at from OG evidence): isAir, isRandomlyTicking
//! (LeavesBlock: distance==7 && !persistent), fluid emptiness /
//! fluid random-ticking (LeavesBlock waterlogged -> Fluids.WATER
//! source; water is not randomTicking, lava is — Fluids.java), and
//! heightmap tag membership (blocks_motion_in_heightmap /
//! ..._no_leaves, resolved recursively from JAR tag JSON in
//! tools/evidence_c2.py; general tag loading deferred).

use super::properties::property::PropertyValue;
use crate::net::minecraft::world::level::material::fluid_state::FluidState;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ResolvedFlags {
    pub is_air: bool,
    pub is_randomly_ticking: bool,
    pub fluid_is_empty: bool,
    pub fluid_is_randomly_ticking: bool,
    pub blocks_motion_in_heightmap: bool,
    pub blocks_motion_in_heightmap_no_leaves: bool,
    /// C4 BlockStateBase cache: `lightEmission`
    /// (Properties.lightEmission applied to the state; starter set
    /// never calls lightLevel, so 0 — verified C4).
    pub light_emission: i32,
    /// C4: `lightDampening` from BlockBehaviour.getLightDampening
    /// (solidRender -> 15, propagatesSkylightDown -> 0, else 1),
    /// LeavesBlock override -> 1.
    pub light_dampening: i32,
    /// C4: `propagatesSkylightDown` cache.
    pub propagates_skylight_down: bool,
    /// C4: `canOcclude` (Properties.canOcclude).
    pub can_occlude: bool,
    /// C4: `useShapeForLightOcclusion` (BlockBehaviour default
    /// false; no starter subclass overrides it — verified C4).
    pub use_shape_for_light_occlusion: bool,
    /// C4: `solidRender` = isShapeFullBlock(occlusionShape);
    /// occlusionShape is empty when !canOcclude.
    pub solid_render: bool,
    /// G9: `getFluidState()` resolved value (water LEVEL
    /// states, waterlogged leaves source, else empty).
    pub fluid_state: FluidState,
    /// G9: `isSolid()` cache (forceSolidOn || (!forceSolidOff
    /// && collision shape full block); starter: hasCollision
    /// full-cube blocks incl. leaves/glass, not air/water).
    pub is_solid: bool,
    /// G9: collision shape is the full cube (canPassThrough
    /// Wall / face-sturdy starter reduction).
    pub collision_full: bool,
    /// G9: block implements LiquidBlockContainer
    /// (oak_leaves via SimpleWaterloggedBlock; glass is a
    /// HalfTransparentBlock and is NOT a container).
    pub liquid_container: bool,
    /// G9: BlockTags.WASHED_AWAY_BY_FLUIDS membership
    /// (starter: air, water).
    pub washed_away_by_fluids: bool,
    /// G9: BlockTags.BLOCKS_FLUID_FLOW membership
    /// (blocks_motion + signs; starter full-cube blocks).
    pub blocks_fluid_flow: bool,
    /// G9: Properties.liquid (water block).
    pub liquid: bool,
    /// I2: OG getShape outline boxes in 16-space
    /// [minX,minY,minZ,maxX,maxY,maxZ], first
    /// `outline_box_count` entries valid. Full cube for
    /// ordinary starter blocks, empty for air/liquid
    /// (LiquidBlock.getShape = Shapes.empty()), exact
    /// column/segment boxes for starter vegetation
    /// (TallGrassBlock/BushBlock/MushroomBlock/
    /// SaplingBlock/SegmentableBlock, decompiled
    /// 2026-12-31). Resolved in Block::resolve_flags
    /// like the other BlockStateBase cache values.
    pub outline_boxes: [[i32; 6]; 4],
    pub outline_box_count: u8,
}

/// Perf (stream D): property values are shared (`Arc`, Send for
/// parallel chunk generation) so
/// cloning a state — palette reads, mesher AO sampling,
/// lighting — never allocates. Equality/hash are OG identity
/// semantics: states are interned per block in OG, so
/// (block_id, state_index) is the identity; values/flags are
/// a pure function of that pair for registered blocks. This
/// also makes palette linear scans and HashMapPalette hashing
/// O(1) small instead of comparing/hashing the value list and
/// the whole resolved-flags struct per block placed.
#[derive(Clone, Debug)]
pub struct BlockState {
    block_id: i32,
    state_index: usize,
    values: std::sync::Arc<[PropertyValue]>,
    flags: ResolvedFlags,
}

impl PartialEq for BlockState {
    fn eq(&self, other: &Self) -> bool {
        self.block_id == other.block_id && self.state_index == other.state_index
    }
}

impl Eq for BlockState {}

impl std::hash::Hash for BlockState {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        state.write_i32(self.block_id);
        state.write_usize(self.state_index);
    }
}

impl BlockState {
    pub fn new(
        block_id: i32,
        state_index: usize,
        values: Vec<PropertyValue>,
        flags: ResolvedFlags,
    ) -> Self {
        Self {
            block_id,
            state_index,
            values: values.into(),
            flags,
        }
    }

    /// `getBlock()` as registry id; resolve via BuiltInRegistries.
    pub fn get_block_id(&self) -> i32 {
        self.block_id
    }

    /// I2: OG state.getShape outline boxes (16-space).
    pub fn outline_boxes(&self) -> &[[i32; 6]] {
        &self.flags.outline_boxes[..self.flags.outline_box_count as usize]
    }

    pub fn state_index(&self) -> usize {
        self.state_index
    }

    pub fn values(&self) -> &[PropertyValue] {
        &self.values
    }

    pub fn is_singleton_state(&self) -> bool {
        self.values.is_empty()
    }

    /// `isAir()`
    pub fn is_air(&self) -> bool {
        self.flags.is_air
    }

    /// `isRandomlyTicking()`
    pub fn is_randomly_ticking(&self) -> bool {
        self.flags.is_randomly_ticking
    }

    /// `getFluidState().isEmpty()`
    pub fn fluid_is_empty(&self) -> bool {
        self.flags.fluid_is_empty
    }

    /// `getFluidState().isRandomlyTicking()`
    pub fn fluid_is_randomly_ticking(&self) -> bool {
        self.flags.fluid_is_randomly_ticking
    }

    /// `is(BlockTags.BLOCKS_MOTION_IN_HEIGHTMAP)`
    pub fn blocks_motion_in_heightmap(&self) -> bool {
        self.flags.blocks_motion_in_heightmap
    }

    /// `is(BlockTags.BLOCKS_MOTION_IN_HEIGHTMAP_NO_LEAVES)`
    pub fn blocks_motion_in_heightmap_no_leaves(&self) -> bool {
        self.flags.blocks_motion_in_heightmap_no_leaves
    }

    /// `getLightEmission()` (BlockStateBase cache, C4).
    pub fn get_light_emission(&self) -> i32 {
        self.flags.light_emission
    }

    /// `getLightDampening()` (BlockStateBase cache, C4).
    pub fn get_light_dampening(&self) -> i32 {
        self.flags.light_dampening
    }

    /// `propagatesSkylightDown()` (BlockStateBase cache, C4).
    pub fn propagates_skylight_down(&self) -> bool {
        self.flags.propagates_skylight_down
    }

    /// `canOcclude()` (C4).
    pub fn can_occlude(&self) -> bool {
        self.flags.can_occlude
    }

    /// `useShapeForLightOcclusion()` (C4).
    pub fn use_shape_for_light_occlusion(&self) -> bool {
        self.flags.use_shape_for_light_occlusion
    }

    /// `isSolidRender()` (C4).
    pub fn is_solid_render(&self) -> bool {
        self.flags.solid_render
    }

    /// `getFluidState()` (G9).
    pub fn get_fluid_state(&self) -> FluidState {
        self.flags.fluid_state
    }

    /// `isSolid()` (G9).
    pub fn is_solid(&self) -> bool {
        self.flags.is_solid
    }

    pub fn collision_full(&self) -> bool {
        self.flags.collision_full
    }

    pub fn is_liquid_container(&self) -> bool {
        self.flags.liquid_container
    }

    pub fn washed_away_by_fluids(&self) -> bool {
        self.flags.washed_away_by_fluids
    }

    pub fn blocks_fluid_flow(&self) -> bool {
        self.flags.blocks_fluid_flow
    }

    pub fn is_liquid(&self) -> bool {
        self.flags.liquid
    }
}

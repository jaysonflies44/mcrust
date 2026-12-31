//! Port of `net/minecraft/world/level/block/Block` — C1,
//! TESTED_PARTIAL.
//!
//! Decompiled individually and bytecode-checked 2026-12-30. C1 ports
//! the data core: properties, state definition + default state
//! (registerDefaultState semantics: default is any() unless the
//! subclass constructor overrides it), description id, loot table,
//! destroy time / explosion resistance, and the update-flag constants.
//! Block subclasses in the starter set are represented by `BlockKind`
//! markers carrying their traced C1-relevant facts (AirBlock render
//! shape INVISIBLE; GrassBlock snowy property via SnowyBlock;
//! RotatedPillarBlock axis + default Y; LeavesBlock distance/
//! persistent/waterlogged + default 7/false/false + light dampening 1;
//! TransparentBlock propagatesSkylightDown/shadeBrightness 1.0;
//! SandBlock falling + dust color). Their behaviour methods
//! (randomTick, bonemeal, falling physics…) are deferred to their
//! owning tasks and listed in the ledger. Deferred: BLOCK_STATE_REGISTRY
//! global state ids (need all blocks), shapes/occlusion cache,
//! interaction/loot/explosion methods, ItemLike.asItem wiring beyond
//! the item id recorded at bootstrap.

use super::state::block_behaviour::Properties;
use super::state::block_state::{BlockState, ResolvedFlags};
use super::state::properties::property::PropertyValue;
use super::state::state_definition::StateDefinition;
use super::state::state_holder;
use crate::net::minecraft::resources::identifier::Identifier;
use crate::net::minecraft::resources::resource_key::ResourceKey;
use crate::net::minecraft::world::level::material::fluid::Fluid;
use crate::net::minecraft::world::level::material::fluid_state::FluidState;

pub const UPDATE_NEIGHBORS: i32 = 1;
pub const UPDATE_CLIENTS: i32 = 2;
pub const UPDATE_INVISIBLE: i32 = 4;
pub const UPDATE_IMMEDIATE: i32 = 8;
pub const UPDATE_KNOWN_SHAPE: i32 = 16;
pub const UPDATE_SUPPRESS_DROPS: i32 = 32;
pub const UPDATE_MOVE_BY_PISTON: i32 = 64;
pub const UPDATE_SKIP_SHAPE_UPDATE_ON_WIRE: i32 = 128;
pub const UPDATE_SKIP_BLOCK_ENTITY_SIDEEFFECTS: i32 = 256;
pub const UPDATE_SKIP_ON_PLACE: i32 = 512;
pub const UPDATE_NONE: i32 = 260;
pub const UPDATE_ALL: i32 = 3;
pub const UPDATE_ALL_IMMEDIATE: i32 = 11;
pub const UPDATE_SKIP_ALL_SIDEEFFECTS: i32 = 816;
pub const INDESTRUCTIBLE: f32 = -1.0;
pub const INSTANT: f32 = 0.0;
pub const UPDATE_LIMIT: i32 = 512;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenderShape {
    Invisible,
    Model,
}

/// Starter-set block subclass markers (see module docs).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockKind {
    Plain,
    Air,
    Grass,
    RotatedPillar,
    Leaves,
    Transparent,
    /// SandBlock -> ColoredFallingBlock -> FallingBlock (gravity).
    FallingSand,
    /// LiquidBlock (water G9, lava G10): LEVEL 0..15,
    /// render shape INVISIBLE (FluidRenderer draws it),
    /// no collision. The fluid is resolved by block name
    /// in resolve_flags (water/lava are the only two).
    Liquid,
    /// Cross/ground vegetation (TallGrassBlock, BushBlock,
    /// MushroomBlock, SaplingBlock, LeafLitterBlock; stream
    /// J dappled set): no collision, empty occlusion shape,
    /// not in blocks_motion heightmap tags (JAR tag JSON).
    Plant,
}

#[derive(Clone, Debug)]
pub struct Block {
    registry_id: i32,
    key: ResourceKey,
    kind: BlockKind,
    properties: Properties,
    state_definition: StateDefinition,
    default_state_index: usize,
    /// ColoredFallingBlock.dustColor (sand: ColorRGBA(14406560)).
    dust_color: Option<i32>,
    /// TintedParticleLeavesBlock particle chance (oak_leaves: 0.01F).
    leaves_particle_chance: Option<f32>,
}

impl Block {
    pub fn new(
        registry_id: i32,
        key: ResourceKey,
        kind: BlockKind,
        properties: Properties,
        state_definition: StateDefinition,
        default_values: &[PropertyValue],
    ) -> Self {
        let default_state_index = state_definition
            .index_of_values(default_values)
            .expect("default state values must be a possible state");
        Self {
            registry_id,
            key,
            kind,
            properties,
            state_definition,
            default_state_index,
            dust_color: None,
            leaves_particle_chance: None,
        }
    }

    pub fn with_dust_color(mut self, dust_color: i32) -> Self {
        self.dust_color = Some(dust_color);
        self
    }

    pub fn with_leaves_particle_chance(mut self, chance: f32) -> Self {
        self.leaves_particle_chance = Some(chance);
        self
    }

    pub fn registry_id(&self) -> i32 {
        self.registry_id
    }

    pub fn key(&self) -> &ResourceKey {
        &self.key
    }

    pub fn kind(&self) -> BlockKind {
        self.kind
    }

    pub fn properties(&self) -> &Properties {
        &self.properties
    }

    pub fn get_state_definition(&self) -> &StateDefinition {
        &self.state_definition
    }

    pub fn default_block_state(&self) -> BlockState {
        self.state_at(self.default_state_index)
    }

    pub fn state_at(&self, state_index: usize) -> BlockState {
        let values = self.state_definition.get_possible_states()[state_index].clone();
        let flags = self.resolve_flags(&values);
        BlockState::new(self.registry_id, state_index, values, flags)
    }

    /// C2 BlockStateBase resolved flags from OG evidence (see
    /// block_state.rs). LeavesBlock.isRandomlyTicking(state) =
    /// distance==7 && !persistent; LeavesBlock.getFluidState =
    /// waterlogged ? Fluids.WATER source : empty (water not
    /// randomTicking). Heightmap tag membership for the starter set
    /// resolved from JAR tag JSON (tools/evidence_c2.py): every
    /// starter block except air is in blocks_motion_in_heightmap;
    /// oak_leaves is excluded from the no-leaves variant.
    fn resolve_flags(&self, values: &[PropertyValue]) -> ResolvedFlags {
        let path = self.key.identifier().get_path();
        // C4 light cache (BlockStateBase.initCache): occlusionShape
        // is Shapes.empty() when !canOcclude, else the block shape
        // (full cube for every starter block except AirBlock, whose
        // getShape is empty and canOcclude is false via noCollision).
        // solidRender = isShapeFullBlock(occlusionShape).
        let can_occlude = self.properties.can_occlude;
        let solid_render = can_occlude && self.kind != BlockKind::Air;
        let propagates_skylight_down = self.propagates_skylight_down();
        let light_dampening = if self.kind == BlockKind::Leaves {
            // LeavesBlock.getLightDampening override.
            1
        } else if solid_render {
            15
        } else if propagates_skylight_down {
            0
        } else {
            1
        };
        // G9 fluid/solid facts. hasCollision full-cube
        // starter blocks are solid + collision-full +
        // blocks_fluid_flow; air/water have empty collision.
        let collision_full = self.properties.has_collision;
        let mut flags = ResolvedFlags {
            is_air: self.properties.is_air,
            is_randomly_ticking: self.properties.is_randomly_ticking,
            fluid_is_empty: true,
            fluid_is_randomly_ticking: false,
            // Water/lava are not in blocks_motion_in_heightmap
            // (motion comes from the fluid predicate part);
            // cross vegetation / leaf litter / saplings are
            // not in blocks_motion either, and every leaves
            // block is excluded from the no-leaves variant
            // (JAR tag JSON resolved recursively, stream J).
            blocks_motion_in_heightmap: !matches!(path, "air" | "water" | "lava")
                && self.kind != BlockKind::Plant,
            blocks_motion_in_heightmap_no_leaves: !matches!(path, "air" | "water" | "lava")
                && self.kind != BlockKind::Plant
                && self.kind != BlockKind::Leaves,
            light_emission: self.properties.light_emission,
            light_dampening,
            propagates_skylight_down,
            can_occlude,
            use_shape_for_light_occlusion: false,
            solid_render: solid_render && self.kind != BlockKind::Liquid,
            fluid_state: FluidState::empty(),
            is_solid: collision_full,
            collision_full,
            liquid_container: self.kind == BlockKind::Leaves,
            // BlockTags.WASHED_AWAY_BY_FLUIDS starter members:
            // air, water, lava (JAR tag JSON, evidence_g10.py).
            washed_away_by_fluids: matches!(path, "air" | "water" | "lava"),
            blocks_fluid_flow: collision_full,
            liquid: self.properties.liquid,
            outline_boxes: [[0, 0, 0, 16, 16, 16]; 4],
            outline_box_count: 1,
        };
        // I2 exact OG getShape for starter vegetation /
        // liquid / air (decompiled 2026-12-31):
        // TallGrassBlock SHAPE = column(12, 0, 13),
        // BushBlock column(16, 0, 13) (height 13),
        // MushroomBlock column(6, 0, 6), SaplingBlock
        // column(12, 0, 12); Block.column(w, y0, y1) is
        // centred: x/z (8-w/2)..(8+w/2). LeafLitterBlock
        // via SegmentableBlock: box(0,0,0,8,1,8) rotated
        // horizontal per facing, successive segments step
        // getCounterClockWise, singleEncompassing union.
        // LiquidBlock/AirBlock shape is Shapes.empty().
        match path {
            "air" | "water" | "lava" => flags.outline_box_count = 0,
            "short_grass" => flags.outline_boxes[0] = [2, 0, 2, 14, 13, 14],
            "red_shrub" => flags.outline_boxes[0] = [0, 0, 0, 16, 13, 16],
            "brown_mushroom" => flags.outline_boxes[0] = [5, 0, 5, 11, 6, 11],
            "poplar_sapling" => flags.outline_boxes[0] = [2, 0, 2, 14, 12, 14],
            "leaf_litter" => {
                let get = |name: &str| {
                    state_holder::get_value(
                        &self.state_definition,
                        values,
                        name,
                        &self.key.identifier().to_string(),
                    )
                };
                let facing = match get("facing") {
                    PropertyValue::Enum {
                        serialized_name, ..
                    } => serialized_name,
                    _ => "north",
                };
                let amount = match get("segment_amount") {
                    PropertyValue::Integer(n) => n.clamp(1, 4),
                    _ => 1,
                };
                // Shapes.rotateHorizontal(box(0,0,0,8,1,8)):
                // north identity, east BLOCK_ROT_Y_90,
                // south 180, west 270 (16-space boxes).
                let quarter = |dir: &str| -> [i32; 6] {
                    match dir {
                        "east" => [0, 0, 8, 8, 1, 16],
                        "south" => [8, 0, 8, 16, 1, 16],
                        "west" => [8, 0, 0, 16, 1, 8],
                        _ => [0, 0, 0, 8, 1, 8],
                    }
                };
                let ccw = |dir: &str| -> &'static str {
                    // Direction.getCounterClockWise (Y axis):
                    // north -> west -> south -> east.
                    match dir {
                        "north" => "west",
                        "west" => "south",
                        "south" => "east",
                        _ => "north",
                    }
                };
                let mut dir = facing;
                let mut union = quarter(dir);
                for _ in 1..amount {
                    dir = ccw(dir);
                    let b = quarter(dir);
                    union[0] = union[0].min(b[0]);
                    union[1] = union[1].min(b[1]);
                    union[2] = union[2].min(b[2]);
                    union[3] = union[3].max(b[3]);
                    union[4] = union[4].max(b[4]);
                    union[5] = union[5].max(b[5]);
                }
                flags.outline_boxes[0] = union;
            }
            _ => {}
        }
        if self.kind == BlockKind::Leaves {
            let get = |name: &str| {
                state_holder::get_value(
                    &self.state_definition,
                    values,
                    name,
                    &self.key.identifier().to_string(),
                )
            };
            flags.is_randomly_ticking = get("distance") == PropertyValue::Integer(7)
                && get("persistent") == PropertyValue::Boolean(false);
            if get("waterlogged") == PropertyValue::Boolean(true) {
                flags.fluid_is_empty = false;
                flags.fluid_state = FluidState::source(Fluid::Water);
            }
        }
        if self.kind == BlockKind::Liquid {
            // LiquidBlock.getFluidState via the state cache:
            // LEVEL 0 source, 1..7 flowing(8-level),
            // 8..15 flowing(8) falling.
            let level = match state_holder::get_value(
                &self.state_definition,
                values,
                "level",
                &self.key.identifier().to_string(),
            ) {
                PropertyValue::Integer(n) => n,
                _ => 0,
            };
            let fluid = if path == "lava" {
                Fluid::Lava
            } else {
                Fluid::Water
            };
            flags.fluid_state = FluidState::from_legacy_level(fluid, level);
            flags.fluid_is_empty = false;
            flags.fluid_is_randomly_ticking = fluid.is_randomly_ticking();
        }
        flags
    }

    pub fn get_value(&self, state: &BlockState, property_name: &str) -> PropertyValue {
        state_holder::get_value(
            &self.state_definition,
            state.values(),
            property_name,
            &self.key.identifier().to_string(),
        )
    }

    pub fn set_value(
        &self,
        state: &BlockState,
        property_name: &str,
        value: PropertyValue,
    ) -> BlockState {
        let values = state_holder::set_value(
            &self.state_definition,
            state.values(),
            property_name,
            value,
            &self.key.identifier().to_string(),
        );
        let index = self
            .state_definition
            .index_of_values(&values)
            .expect("setValue result must be a possible state");
        self.state_at(index)
    }

    pub fn cycle(&self, state: &BlockState, property_name: &str) -> BlockState {
        let values = state_holder::cycle(
            &self.state_definition,
            state.values(),
            property_name,
            &self.key.identifier().to_string(),
        );
        let index = self
            .state_definition
            .index_of_values(&values)
            .expect("cycle result must be a possible state");
        self.state_at(index)
    }

    /// Util.makeDescriptionId("block", id): `block.<namespace>.<path>`
    /// with '/' in path becoming '.'.
    pub fn get_description_id(&self) -> String {
        format!(
            "block.{}.{}",
            self.key.identifier().get_namespace(),
            self.key.identifier().get_path().replace('/', ".")
        )
    }

    /// Default drops: loot table `blocks/<path>` unless noLootTable.
    pub fn get_loot_table(&self) -> Option<Identifier> {
        if self.properties.no_loot_table {
            None
        } else {
            Some(self.key.identifier().with_prefix("blocks/"))
        }
    }

    /// C7 BlockBehaviour.getDestroyProgress: hardness -1 -> 0;
    /// modifier 30 correct tool else 100; per-tick progress =
    /// destroySpeed / hardness / modifier.
    pub fn get_destroy_progress(&self, destroy_speed: f32, correct_tool: bool) -> f32 {
        let hardness = self.properties.destroy_time;
        if hardness == -1.0 {
            return 0.0;
        }
        let modifier = if correct_tool { 30.0 } else { 100.0 };
        destroy_speed / hardness / modifier
    }
    /// C7 BlockBehaviour.canBeReplaced: replaceable flag and
    /// held item empty or not this block's item. Starters:
    /// air, water (G9) and lava (G10) are replaceable.
    pub fn can_be_replaced(&self, held_block_id: Option<i32>) -> bool {
        self.properties.replaceable && held_block_id != Some(self.registry_id)
    }
    pub fn default_destroy_time(&self) -> f32 {
        self.properties.destroy_time
    }

    pub fn get_explosion_resistance(&self) -> f32 {
        self.properties.explosion_resistance
    }

    pub fn is_air(&self) -> bool {
        self.properties.is_air
    }

    pub fn get_render_shape(&self) -> RenderShape {
        match self.kind {
            BlockKind::Air | BlockKind::Liquid => RenderShape::Invisible,
            _ => RenderShape::Model,
        }
    }

    /// TransparentBlock.propagatesSkylightDown = true; the
    /// BlockBehaviour default needs shapes (deferred), so non-glass
    /// starter blocks report the full-cube result false here and the
    /// general computation lands with shapes.
    pub fn propagates_skylight_down(&self) -> bool {
        matches!(
            self.kind,
            BlockKind::Transparent | BlockKind::Air | BlockKind::Plant
        )
    }

    /// LeavesBlock.getLightDampening = 1; BlockBehaviour default:
    /// solid render -> 15, propagates skylight -> 0, else 1.
    pub fn get_light_dampening(&self) -> i32 {
        match self.kind {
            // LiquidBlock: not solid render, does not
            // propagate skylight down -> dampening 1.
            BlockKind::Leaves | BlockKind::Liquid => 1,
            BlockKind::Air | BlockKind::Transparent | BlockKind::Plant => 0,
            _ => 15,
        }
    }

    /// I2: OG HalfTransparentBlock membership for the
    /// starter set (decompiled 2026-12-31):
    /// TransparentBlock extends HalfTransparentBlock
    /// (glass, tinted_glass, *_stained_glass),
    /// IceBlock extends HalfTransparentBlock (ice,
    /// brittle_ice, frosted_ice), blue_ice is a plain
    /// HalfTransparentBlock. Packed ice is a plain
    /// Block (not half-transparent).
    pub fn is_half_transparent(&self) -> bool {
        let path = self.key.identifier().get_path();
        self.kind == BlockKind::Transparent
            || matches!(
                path,
                "blue_ice" | "tinted_glass" | "brittle_ice" | "frosted_ice"
            )
            || path.ends_with("_stained_glass")
    }

    /// I2: OG BlockBehaviour.skipRendering(state,
    /// neighbourState, direction) for starter subclasses
    /// (decompiled 2026-12-31). Base returns false.
    /// HalfTransparentBlock: neighbourState.is(this) —
    /// same block only, so glass|glass, tinted|tinted,
    /// same-colour stained|stained and blue_ice|blue_ice
    /// internal faces are skipped, different blocks are
    /// not. IceBlock: neighbour in
    /// BlockTags.FACE_OCCLUDING_ICE_BLOCKS (JAR tag:
    /// ice, brittle_ice, frosted_ice) or the
    /// HalfTransparent same-block rule. LeavesBlock:
    /// fast graphics (cutoutLeaves == false) skips
    /// against any LeavesBlock; fancy/cutout leaves do
    /// not skip (the renderer's current mode).
    pub fn skip_rendering(&self, neighbour: &Block, cutout_leaves: bool) -> bool {
        let path = self.key.identifier().get_path();
        let neighbour_path = neighbour.key.identifier().get_path();
        if self.kind == BlockKind::Leaves {
            return !cutout_leaves && neighbour.kind == BlockKind::Leaves;
        }
        if matches!(path, "ice" | "brittle_ice" | "frosted_ice")
            && matches!(neighbour_path, "ice" | "brittle_ice" | "frosted_ice")
        {
            return true;
        }
        self.is_half_transparent() && self.registry_id == neighbour.registry_id
    }

    pub fn dust_color(&self) -> Option<i32> {
        self.dust_color
    }

    pub fn leaves_particle_chance(&self) -> Option<f32> {
        self.leaves_particle_chance
    }

    pub fn state_to_string(&self, state: &BlockState) -> String {
        state_holder::to_string(
            &self.state_definition,
            state.values(),
            &self.key.identifier().to_string(),
        )
    }
}

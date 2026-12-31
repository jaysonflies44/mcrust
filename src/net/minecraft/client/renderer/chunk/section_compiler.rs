//! Partial port of
//! `net/minecraft/client/renderer/chunk/SectionCompiler` (plus
//! the flat slice of ModelBlockRenderer / BlockModelLighter it
//! drives) — C5 (workstream B), TESTED_PARTIAL
//! (tests/c5_meshing.rs).
//!
//! OG SectionCompiler (decompiled individually 2026-12-30)
//! walks a 16^3 section, skips air, and for every MODEL render
//! shape block calls ModelBlockRenderer.tesselateBlock with the
//! block's model, `blockState.getSeed(pos)`, and a quad output
//! that routes each quad to its ChunkSectionLayer (with
//! forceOpaque for fast-graphics leaves). This subset keeps
//! that shape and documents its adaptations:
//!
//! * World access is the `MeshWorld` trait (block state + sky /
//!   block light per position) instead of RenderSectionRegion.
//! * Output is `SectionMesh { quads }` (world-space positions,
//!   per-quad texture id + layer) instead of packed vertex
//!   buffers; the caller atlases by grouping on texture.
//! * Variant matching: OG dispatches on the full state; here a
//!   state is matched against the variant keys the blockstate
//!   JSON actually defines — a key matches when every
//!   `name=value` pair in it equals the state's property value,
//!   and the matching key with the most pairs wins. This is
//!   what makes oak_leaves (distance/persistent/waterlogged
//!   properties, only a `""` variant) and grass_block
//!   (`snowy=...`) / oak_log (`axis=...`) all resolve. No
//!   matching key (or no model for the block) skips the block;
//!   OG's missing-model fallback is deferred.
//! * Weighted variant choice: OG exact (G9 bugfix
//!   2026-12-31): SingleThreadedRandomSource seeded with
//!   Mth.getSeed(pos), nextInt(totalWeight), Flat selector
//!   walk (WeightedVariants/WeightedList traced). Starter
//!   weighted variants: grass_block/dirt/sand y-rotations,
//!   stone/bedrock mirrored + y=180, all weight 1 each.
//! * Face culling follows OG `Block.shouldRenderFace` for the
//!   starter set: a face with a cullface is emitted unless the
//!   neighbour in the (rotated) cullface direction is
//!   solid-render (full occlusion shape). Leaves neighbours do
//!   not occlude (noOcclusion; with cutout/fancy leaves OG's
//!   LeavesBlock.skipRendering is false, so leaves faces render
//!   against leaves). I2 fix: TransparentBlock inherits
//!   HalfTransparentBlock.skipRendering (neighbour.is(this)),
//!   so glass faces against glass (and tinted/stained
//!   same-block, ice-tag, blue_ice same-block) are skipped
//!   via Block::skip_rendering — stacked glass no longer
//!   shows internal faces/outlines. Faces without a cullface
//!   always render. The general occlusion-shape test is
//!   deferred with shapes.
//! * Layer assignment is the starter-set slice of OG
//!   `ChunkSectionLayer.byTransparency(material transparency)`:
//!   force_translucent texture -> Translucent, leaves ->
//!   Cutout, else Solid. OG computes transparency from the
//!   sprite's texels in the face's UV region, which would also
//!   put e.g. the grass side overlay in Cutout; starter
//!   cutout textures (leaves, grass side overlay) are
//!   assigned Cutout explicitly (G9 grass fringe bugfix:
//!   coplanar overlay needs Cutout pass + LEQUAL depth).
//! * Lighting (G7): smooth lighting + AO via
//!   BlockModelLighter's cubic path when the AO option and
//!   the model's ambientocclusion flag are on and the state
//!   emits no light (ModelBlockRenderer rule); otherwise
//!   the OG flat path. Vertex colour carries AO/directional
//!   shade * tint; smooth sky/block light travels separately
//!   in `MeshVertex.light` for the shader lightmap (no
//!   double-applied shade inside gamma). Partial-face
//!   weighted AO is deferred (starter faces are full-cube).
//! * Held-item quads (`item_model_quads`): the resolved
//!   block model with no culling, directional shade * tint
//!   (grass item tint is the item-definition tint, set via
//!   `set_item_grass_tint`), caller light coords.
//! * Tint: faces with `tint_index >= 0` are multiplied by a
//!   caller-supplied tint (see `set_tints`): grass-kind blocks
//!   (grass_block top + side overlay) use the grass tint,
//!   leaves-kind blocks use the foliage tint, anything else is
//!   untinted white. OG computes these from the biome via
//!   GrassColor/FoliageColor over the colormap textures
//!   (ColorMapColorUtil.get: `rain *= temp;
//!   x = (int)((1-temp)*255); y = (int)((1-rain)*255);
//!   index = y<<8 | x` into the 256x256 colormap; plains is
//!   temperature 0.8, downfall 0.4 in the JAR biome JSON). The
//!   caller decodes the colormaps at runtime and passes the
//!   resulting colours in; default is white (no tint) so no
//!   colour is ever invented here.
//! * Variant x/y rotation: applied to element geometry and
//!   face/cullface directions in 90-degree steps about the
//!   block centre, x first then y, in OG's clockwise sense
//!   (y=90 turns the model's north face to east, as with a
//!   furnace facing east; x=90 tips the top face to north,
//!   which with y=90 puts oak_log_horizontal's end faces east/
//!   west for axis=x and north/south for axis=z). Quadrant /
//!   BlockModelRotation were not in the decompiled set, so the
//!   composition order/signs are pinned by those observable
//!   starter outcomes rather than transcribed (adaptation note).
//! * UV convention: model uv is `[u0,v0,u1,v1]` in 16-space,
//!   top-left origin; emitted uv is `(u/16, v/16)` with the
//!   texture upright when the face is viewed from outside, for
//!   a caller sampling with flipY=false semantics. Face
//!   `rotation` rotates the texture clockwise on the face
//!   (only 180 occurs in the starter set: cube_column_
//!   horizontal's up face).
//! * Quad winding is counter-clockwise seen from outside the
//!   face; vertices are ordered (u0,v0) -> (u0,v1) -> (u1,v1)
//!   -> (u1,v0) in texture space, so triangles (0,1,2) and
//!   (0,2,3) cover the quad.

use super::chunk_section_layer::ChunkSectionLayer;
use crate::net::minecraft::client::renderer::biome_colors::{
    calculate_block_tint, clamp_biome_blend_radius, TintKind, BIOME_BLEND_RADIUS_DEFAULT,
};
use crate::net::minecraft::client::renderer::block::block_model_lighter;
use crate::net::minecraft::client::renderer::block::block_state_model_set::{
    BlockStateModelSet, ModelElement, ModelFace, VariantChoice,
};
use crate::net::minecraft::client::renderer::block::fluid_renderer;
use crate::net::minecraft::core::direction::Direction;
use crate::net::minecraft::core::registries::built_in_registries::BuiltInRegistries;
use crate::net::minecraft::util::light_coords_util;
use crate::net::minecraft::world::level::block::block::BlockKind;
use crate::net::minecraft::world::level::block::state::block_state::BlockState;
use crate::platform::render_math::{DynamicQuad, DynamicVertex, Mat4};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// Read-only world view the mesher needs. Positions are world
/// block coordinates; light levels are 0..=15.
pub trait MeshWorld {
    fn block_state(&self, x: i32, y: i32, z: i32) -> BlockState;
    /// G8: zoomed biome registry id at a block position
    /// (default plains for test worlds).
    fn biome_id(&self, _x: i32, _y: i32, _z: i32) -> i32 {
        1
    }
    fn sky_light(&self, x: i32, y: i32, z: i32) -> i32;
    fn block_light(&self, x: i32, y: i32, z: i32) -> i32;
    /// OG getShadeBrightness starter mapping: 1.0 when
    /// light dampening is 0 (air/glass/transparent), else
    /// 0.2 (full-cube collision, incl. leaves).
    fn shade_brightness(&self, x: i32, y: i32, z: i32) -> f32 {
        if self.block_state(x, y, z).get_light_dampening() == 0 {
            1.0
        } else {
            0.2
        }
    }
    /// OG isLightPermeable: not solid-render, or dampening 0.
    fn light_permeable(&self, x: i32, y: i32, z: i32) -> bool {
        let state = self.block_state(x, y, z);
        !state.is_solid_render() || state.get_light_dampening() == 0
    }
}

struct MeshSampler<'a>(&'a dyn MeshWorld);

impl block_model_lighter::LightSampler for MeshSampler<'_> {
    fn light_coords(&self, pos: [i32; 3]) -> i32 {
        let packed = light_coords_util::pack(
            self.0.block_light(pos[0], pos[1], pos[2]),
            self.0.sky_light(pos[0], pos[1], pos[2]),
        );
        let emission = self
            .0
            .block_state(pos[0], pos[1], pos[2])
            .get_light_emission();
        light_coords_util::get_light_coords(packed, false, emission)
    }
    fn shade_brightness(&self, pos: [i32; 3]) -> f32 {
        self.0.shade_brightness(pos[0], pos[1], pos[2])
    }
    fn light_permeable(&self, pos: [i32; 3]) -> bool {
        self.0.light_permeable(pos[0], pos[1], pos[2])
    }
    fn solid_render(&self, pos: [i32; 3]) -> bool {
        self.0.block_state(pos[0], pos[1], pos[2]).is_solid_render()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeshVertex {
    /// World-space position.
    pub pos: [f32; 3],
    /// Texture-space uv in 0..1 (see module docs).
    pub uv: [f32; 2],
    /// RGBA multiplier before lightmap: AO/directional
    /// shade * tint, alpha 1.
    pub color: [f32; 4],
    /// Smooth lightmap coords [block, sky] as OG UV2
    /// bytes / 255 (level*16/255 for a discrete level).
    pub light: [f32; 2],
}

#[derive(Clone, Debug, PartialEq)]
pub struct MeshQuad {
    pub layer: ChunkSectionLayer,
    /// Namespace-stripped texture id, e.g. `"block/dirt"`.
    pub texture: String,
    pub vertices: [MeshVertex; 4],
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SectionMesh {
    pub quads: Vec<MeshQuad>,
}

impl SectionMesh {
    /// Number of quads in one layer.
    pub fn count(&self, layer: ChunkSectionLayer) -> usize {
        self.quads.iter().filter(|q| q.layer == layer).count()
    }

    /// Quad counts as `[solid, cutout, translucent]`
    /// (ChunkSectionLayer::VALUES order).
    pub fn counts(&self) -> [usize; 3] {
        [
            self.count(ChunkSectionLayer::Solid),
            self.count(ChunkSectionLayer::Cutout),
            self.count(ChunkSectionLayer::Translucent),
        ]
    }
}

/// G8/G9 per-biome tint resolver: (biome_id, x, z) ->
/// (grass, foliage, water).
/// (grass, foliage, water, dry_foliage) per biome (J).
pub type BiomeTintResolver = Rc<dyn Fn(i32, i32, i32) -> ([f32; 3], [f32; 3], [f32; 3], [f32; 3])>;

/// Perf (stream D): OG `RenderSectionRegion` realised as a
/// section snapshot with a 2-block margin (AO diagonal +
/// permeable probes reach 2 blocks out). Previously every
/// face's AO/fluid/cull probes went through the live world:
/// HashMap chunk lookup + palette clone + two light-map
/// lookups, ~25 lookups per face. Now states are sampled
/// once per cell and light/biome lazily once per touched
/// cell; probes are array reads. Values are the world's
/// exact values at compile time; out-of-margin probes (none
/// in the current mesher) delegate to the live world.
const SNAPSHOT_SIZE: i32 = 20; // 16 + 2*2 margin
const SNAPSHOT_CELLS: usize = (SNAPSHOT_SIZE * SNAPSHOT_SIZE * SNAPSHOT_SIZE) as usize;

#[derive(Default)]
struct SnapshotBuffers {
    states: Vec<Option<BlockState>>,
    sky: RefCell<Vec<i8>>,
    block: RefCell<Vec<i8>>,
    biome: RefCell<Vec<i32>>,
}

struct SectionSnapshot<'a> {
    world: &'a dyn MeshWorld,
    origin: [i32; 3],
    buffers: SnapshotBuffers,
}

impl SectionSnapshot<'_> {
    fn index(&self, x: i32, y: i32, z: i32) -> Option<usize> {
        let (lx, ly, lz) = (x - self.origin[0], y - self.origin[1], z - self.origin[2]);
        if (0..SNAPSHOT_SIZE).contains(&lx)
            && (0..SNAPSHOT_SIZE).contains(&ly)
            && (0..SNAPSHOT_SIZE).contains(&lz)
        {
            Some(((ly * SNAPSHOT_SIZE + lz) * SNAPSHOT_SIZE + lx) as usize)
        } else {
            None
        }
    }
}

impl MeshWorld for SectionSnapshot<'_> {
    fn block_state(&self, x: i32, y: i32, z: i32) -> BlockState {
        match self.index(x, y, z) {
            Some(i) => self.buffers.states[i]
                .clone()
                .expect("snapshot cell filled"),
            None => self.world.block_state(x, y, z),
        }
    }
    fn biome_id(&self, x: i32, y: i32, z: i32) -> i32 {
        match self.index(x, y, z) {
            Some(i) => {
                let cached = self.buffers.biome.borrow()[i];
                if cached != i32::MIN {
                    cached
                } else {
                    let value = self.world.biome_id(x, y, z);
                    self.buffers.biome.borrow_mut()[i] = value;
                    value
                }
            }
            None => self.world.biome_id(x, y, z),
        }
    }
    fn sky_light(&self, x: i32, y: i32, z: i32) -> i32 {
        match self.index(x, y, z) {
            Some(i) => {
                let cached = self.buffers.sky.borrow()[i];
                if cached >= 0 {
                    cached as i32
                } else {
                    let value = self.world.sky_light(x, y, z);
                    if (0..=15).contains(&value) {
                        self.buffers.sky.borrow_mut()[i] = value as i8;
                    }
                    value
                }
            }
            None => self.world.sky_light(x, y, z),
        }
    }
    fn block_light(&self, x: i32, y: i32, z: i32) -> i32 {
        match self.index(x, y, z) {
            Some(i) => {
                let cached = self.buffers.block.borrow()[i];
                if cached >= 0 {
                    cached as i32
                } else {
                    let value = self.world.block_light(x, y, z);
                    if (0..=15).contains(&value) {
                        self.buffers.block.borrow_mut()[i] = value as i8;
                    }
                    value
                }
            }
            None => self.world.block_light(x, y, z),
        }
    }
}
type TintCache = HashMap<(i32, i32, i32, TintKind), [f32; 3]>;
type VariantCache = HashMap<(i32, usize), Option<(BlockKind, Rc<Vec<VariantChoice>>)>>;

pub struct SectionCompiler {
    models: BlockStateModelSet,
    registries: Rc<BuiltInRegistries>,
    grass_tint: [f32; 3],
    foliage_tint: [f32; 3],
    /// G8 per-biome tint resolver: (biome_id, x, z) ->
    /// (grass, foliage). Overrides the global tints in
    /// section meshing when set.
    biome_tints: Option<BiomeTintResolver>,
    item_grass_tint: [f32; 3],
    ambient_occlusion: bool,
    /// H: OG options.biomeBlendRadius (0..7, default 2)
    /// driving ClientLevel.calculateBlockTint averaging
    /// for grass/foliage/water, with the BlockTintCache
    /// equivalent keyed by (x, y, z, kind). Interior
    /// mutability: compile_section takes &self.
    biome_blend_radius: i32,
    tint_cache: RefCell<TintCache>,
    /// Perf (stream D): reused snapshot buffers.
    snapshot_buffers: RefCell<SnapshotBuffers>,
    /// Perf (stream D): OG BlockStateModelSet is a
    /// Map<BlockState, BlockStateModel>; cache resolved
    /// variant choices per (block_id, state_index).
    variant_cache: RefCell<VariantCache>,
}

impl SectionCompiler {
    pub fn new(models: BlockStateModelSet, registries: Rc<BuiltInRegistries>) -> Self {
        Self {
            models,
            registries,
            grass_tint: [1.0, 1.0, 1.0],
            foliage_tint: [1.0, 1.0, 1.0],
            biome_tints: None,
            item_grass_tint: [1.0, 1.0, 1.0],
            ambient_occlusion: true,
            biome_blend_radius: BIOME_BLEND_RADIUS_DEFAULT,
            tint_cache: std::cell::RefCell::new(std::collections::HashMap::new()),
            snapshot_buffers: RefCell::new(SnapshotBuffers::default()),
            variant_cache: RefCell::new(HashMap::new()),
        }
    }

    /// Set the biome tint colours applied to `tint_index >= 0`
    /// faces: `grass` for grass-kind blocks (grass_block top and
    /// side overlay), `foliage` for leaves-kind blocks. The
    /// caller derives these from the runtime-decoded colormaps
    /// (see module docs); until set, both default to white.
    pub fn set_tints(&mut self, grass: [f32; 3], foliage: [f32; 3]) {
        self.grass_tint = grass;
        self.foliage_tint = foliage;
        self.tint_cache.borrow_mut().clear();
    }

    /// G8: per-biome grass/foliage tints from biome data +
    /// colormaps (position-aware for the swamp modifier).
    pub fn set_biome_tints(&mut self, resolver: BiomeTintResolver) {
        self.biome_tints = Some(resolver);
        self.tint_cache.borrow_mut().clear();
    }

    /// OG options.biomeBlendRadius setter: changing it
    /// invalidates the tint cache (OG operates
    /// LevelExtractor.allChanged, remeshing everything;
    /// the caller queues the remesh).
    pub fn set_biome_blend_radius(&mut self, radius: i32) {
        let radius = clamp_biome_blend_radius(radius);
        if radius != self.biome_blend_radius {
            self.biome_blend_radius = radius;
            self.tint_cache.borrow_mut().clear();
        }
    }
    pub fn biome_blend_radius(&self) -> i32 {
        self.biome_blend_radius
    }

    /// BiomeColors getAverage*Color through
    /// ClientLevel.calculateBlockTint: (2r+1)^2 column
    /// average at the same Y, cached per position/kind.
    /// Without a biome resolver the global tint stands
    /// (test worlds).
    fn averaged_tint(&self, world: &dyn MeshWorld, pos: [i32; 3], kind: TintKind) -> [f32; 3] {
        let Some(resolver) = &self.biome_tints else {
            return match kind {
                TintKind::Grass => self.grass_tint,
                TintKind::Foliage => self.foliage_tint,
                TintKind::Water => [
                    0x3f as f32 / 255.0,
                    0x76 as f32 / 255.0,
                    0xe4 as f32 / 255.0,
                ],
                // DryFoliageColor default -10732494 = #5c3c32
                // (BlockTintSources.dryFoliage color()).
                TintKind::DryFoliage => [
                    0x5c as f32 / 255.0,
                    0x3c as f32 / 255.0,
                    0x32 as f32 / 255.0,
                ],
            };
        };
        let key = (pos[0], pos[1], pos[2], kind);
        if let Some(cached) = self.tint_cache.borrow().get(&key) {
            return *cached;
        }
        let pick = |colors: ([f32; 3], [f32; 3], [f32; 3], [f32; 3])| match kind {
            TintKind::Grass => colors.0,
            TintKind::Foliage => colors.1,
            TintKind::Water => colors.2,
            TintKind::DryFoliage => colors.3,
        };
        let tint = calculate_block_tint(self.biome_blend_radius, pos, &|x, y, z| {
            pick(resolver(world.biome_id(x, y, z), x, z))
        });
        {
            let mut cache = self.tint_cache.borrow_mut();
            // Bounded BlockTintCache equivalent: OG cache
            // lifetime is chunk/section scoped; clearing a
            // full cache keeps long streaming sessions from
            // growing without bound (tints recompute).
            if cache.len() >= 65_536 {
                cache.clear();
            }
            cache.insert(key, tint);
        }
        tint
    }

    pub fn set_ambient_occlusion(&mut self, enabled: bool) {
        self.ambient_occlusion = enabled;
    }
    pub fn ambient_occlusion(&self) -> bool {
        self.ambient_occlusion
    }
    /// Held grass_block item tint (item definition
    /// temperature 0.5 / downfall 1.0, not the biome tint).
    pub fn item_grass_tint(&self) -> [f32; 3] {
        self.item_grass_tint
    }

    pub fn set_item_grass_tint(&mut self, tint: [f32; 3]) {
        self.item_grass_tint = tint;
    }

    /// G7 held-item model quads: resolved model by id, no
    /// culling, directional shade * tint, transformed by
    /// `pose` (display transform already applied by caller).
    pub fn item_model_quads(
        &self,
        model_id: &str,
        kind: BlockKind,
        pose: Mat4,
        light: [f32; 2],
    ) -> Vec<DynamicQuad> {
        let mut out = Vec::new();
        let Some(model) = self.models.model_by_id(model_id) else {
            return out;
        };
        for element in &model.elements {
            for face in &element.faces {
                let shade_dir = element.shade_direction_override.unwrap_or(face.direction);
                let brightness = block_model_lighter::directional_brightness(shade_dir);
                let tint = if face.tint_index >= 0 {
                    match kind {
                        BlockKind::Grass => self.item_grass_tint,
                        // OG items/oak_leaves.json constant
                        // tint -12012264 = #48b518 (not the
                        // biome foliage colormap colour).
                        BlockKind::Leaves => [
                            0x48 as f32 / 255.0,
                            0xb5 as f32 / 255.0,
                            0x18 as f32 / 255.0,
                        ],
                        _ => [1.0, 1.0, 1.0],
                    }
                } else {
                    [1.0, 1.0, 1.0]
                };
                let color = [
                    brightness * tint[0],
                    brightness * tint[1],
                    brightness * tint[2],
                    1.0,
                ];
                let corners = [(0.0f32, 0.0f32), (0.0, 1.0), (1.0, 1.0), (1.0, 0.0)];
                let mut vertices = [DynamicVertex::new([0.0; 3], [0.0; 2], color, light); 4];
                for (i, &(s, t)) in corners.iter().enumerate() {
                    let local = face_corner(face.direction, element.from, element.to, s, t);
                    vertices[i].pos = pose.transform_point(local);
                    let (su, sv) = rotate_uv(s, t, face.rotation);
                    vertices[i].uv = [
                        (face.uv[0] + su * (face.uv[2] - face.uv[0])) / 16.0,
                        (face.uv[1] + sv * (face.uv[3] - face.uv[1])) / 16.0,
                    ];
                }
                let mut quad = DynamicQuad::new(face.texture.clone(), vertices);
                // OG RenderPipelines.item ALPHA_CUTOUT 0.1;
                // force_translucent sprites (glass family)
                // render translucent instead (I2 held
                // glass: internal faces blend, not cutout).
                if face.texture == "block/glass"
                    || face.texture == "block/tinted_glass"
                    || face.texture.ends_with("_stained_glass")
                {
                    quad.blend = true;
                    quad.alpha_cutoff = 0.0;
                } else {
                    quad.alpha_cutoff = 0.1;
                }
                out.push(quad);
            }
        }
        out
    }

    /// I2: OG item/generated held item (bucket family,
    /// short_grass/red_shrub/brown_mushroom/
    /// poplar_sapling/leaf_litter item models): display
    /// transforms from models/item/generated.json
    /// (firstperson_righthand rotation [0,-90,25],
    /// translation [1.13,3.2,1.13], scale 0.68;
    /// thirdperson_righthand translation [0,3,1], scale
    /// 0.55; lefthand contexts fall back to righthand
    /// with the left-hand fix, as ItemTransforms does).
    /// Geometry subset: builtin/generated layer quad
    /// (0..1, 0..1) at z 0.5, front + back; OG extrudes
    /// side faces from the sprite alpha outline
    /// (ItemModelGenerator) — stated difference. The
    /// old path mapped buckets to a nonexistent
    /// block/bucket model (invisible held bucket) and
    /// plants to their cross block model with
    /// NO_TRANSFORM scale 1 (huge held plant).
    pub fn generated_item_quads(
        &self,
        texture: &str,
        tint: [f32; 3],
        context: &str,
        left_hand: bool,
        mut pose: crate::platform::render_math::PoseStack,
        light: [f32; 2],
    ) -> Vec<DynamicQuad> {
        use crate::net::minecraft::client::resources::model::cuboid::item_transform::ItemTransform;
        let transform = match context {
            "thirdperson_righthand" | "thirdperson_lefthand" => {
                ItemTransform::from_json_values([0.0, 0.0, 0.0], [0.0, 3.0, 1.0], [0.55; 3])
            }
            _ => ItemTransform::from_json_values([0.0, -90.0, 25.0], [1.13, 3.2, 1.13], [0.68; 3]),
        };
        transform.apply(left_hand, &mut pose);
        let matrix = pose.last();
        let corners = [
            [0.0f32, 0.0, 0.5],
            [1.0, 0.0, 0.5],
            [1.0, 1.0, 0.5],
            [0.0, 1.0, 0.5],
        ];
        let uvs = [[0.0f32, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
        let color = [tint[0], tint[1], tint[2], 1.0];
        let mut out = Vec::new();
        for order in [[0usize, 1, 2, 3], [3, 2, 1, 0]] {
            let vertices = std::array::from_fn(|i| {
                let c = corners[order[i]];
                DynamicVertex::new(matrix.transform_point(c), uvs[order[i]], color, light)
            });
            let mut quad = DynamicQuad::new(texture.to_string(), vertices);
            quad.alpha_cutoff = 0.1;
            quad.cull = false;
            out.push(quad);
        }
        out
    }

    pub fn models(&self) -> &BlockStateModelSet {
        &self.models
    }

    /// Mesh the 16^3 section at section coordinates
    /// (section_x, section_y, section_z); block positions run
    /// from (section * 16) to (section * 16 + 15) per axis.
    /// Vertex positions are world coordinates.
    pub fn compile_section(
        &self,
        world: &dyn MeshWorld,
        section_x: i32,
        section_y: i32,
        section_z: i32,
    ) -> SectionMesh {
        let mut mesh = SectionMesh::default();
        let origin = [section_x * 16, section_y * 16, section_z * 16];
        // Snapshot centre first; all-air sections (most of
        // the column) return without filling the margin.
        let mut buffers = std::mem::take(&mut *self.snapshot_buffers.borrow_mut());
        if buffers.states.len() != SNAPSHOT_CELLS {
            buffers.states = vec![None; SNAPSHOT_CELLS];
            *buffers.sky.borrow_mut() = vec![-1; SNAPSHOT_CELLS];
            *buffers.block.borrow_mut() = vec![-1; SNAPSHOT_CELLS];
            *buffers.biome.borrow_mut() = vec![i32::MIN; SNAPSHOT_CELLS];
        } else {
            buffers.sky.borrow_mut().fill(-1);
            buffers.block.borrow_mut().fill(-1);
            buffers.biome.borrow_mut().fill(i32::MIN);
        }
        let snap_origin = [origin[0] - 2, origin[1] - 2, origin[2] - 2];
        let cell =
            |lx: i32, ly: i32, lz: i32| ((ly * SNAPSHOT_SIZE + lz) * SNAPSHOT_SIZE + lx) as usize;
        let mut any_non_air = false;
        for dy in 0..16 {
            for dz in 0..16 {
                for dx in 0..16 {
                    let state = world.block_state(origin[0] + dx, origin[1] + dy, origin[2] + dz);
                    if !state.is_air() {
                        any_non_air = true;
                    }
                    buffers.states[cell(dx + 2, dy + 2, dz + 2)] = Some(state);
                }
            }
        }
        if !any_non_air {
            *self.snapshot_buffers.borrow_mut() = buffers;
            return mesh;
        }
        for ly in 0..SNAPSHOT_SIZE {
            for lz in 0..SNAPSHOT_SIZE {
                for lx in 0..SNAPSHOT_SIZE {
                    if (2..18).contains(&lx) && (2..18).contains(&ly) && (2..18).contains(&lz) {
                        continue;
                    }
                    buffers.states[cell(lx, ly, lz)] = Some(world.block_state(
                        snap_origin[0] + lx,
                        snap_origin[1] + ly,
                        snap_origin[2] + lz,
                    ));
                }
            }
        }
        let snapshot = SectionSnapshot {
            world,
            origin: snap_origin,
            buffers,
        };
        for dy in 0..16 {
            for dz in 0..16 {
                for dx in 0..16 {
                    let pos = [origin[0] + dx, origin[1] + dy, origin[2] + dz];
                    self.mesh_block(&snapshot, pos, &mut mesh);
                }
            }
        }
        *self.snapshot_buffers.borrow_mut() = snapshot.buffers;
        mesh
    }

    fn mesh_block(&self, world: &dyn MeshWorld, pos: [i32; 3], mesh: &mut SectionMesh) {
        let state = world.block_state(pos[0], pos[1], pos[2]);
        if state.is_air() {
            return;
        }
        // G9 FluidRenderer: water + waterlogged leaves.
        if !state.get_fluid_state().is_empty() {
            self.mesh_fluid(world, pos, &state, mesh);
            if state.is_liquid() {
                return; // LiquidBlock render shape INVISIBLE
            }
        }
        // Perf (stream D): resolved variant choices cached
        // per state identity (OG BlockStateModelSet map).
        let cache_key = (state.get_block_id(), state.state_index());
        let cached = self.variant_cache.borrow().get(&cache_key).cloned();
        let resolved = match cached {
            Some(hit) => hit,
            None => {
                let resolved = (|| {
                    let block = self.registries.block.by_id_value(state.get_block_id())?;
                    let name = self
                        .registries
                        .block
                        .get_key_by_id(state.get_block_id())
                        .map(|id| id.get_path().to_owned())?;
                    let choices = self.matching_choices(&name, block, &state)?;
                    Some((block.kind(), Rc::new(choices.clone())))
                })();
                self.variant_cache
                    .borrow_mut()
                    .insert(cache_key, resolved.clone());
                resolved
            }
        };
        let Some((kind, choices)) = resolved else {
            return; // no model / no matching variant (missing model deferred)
        };
        let choice = pick_weighted(&choices, pos);
        for element in &choice.model.elements {
            for face in &element.faces {
                self.mesh_face(world, pos, kind, &state, choice, element, face, mesh);
            }
        }
    }

    /// Find the variant choices whose key best matches the
    /// state (most `name=value` pairs, all equal). See module
    /// docs.
    fn matching_choices(
        &self,
        block_name: &str,
        block: &crate::net::minecraft::world::level::block::block::Block,
        state: &BlockState,
    ) -> Option<&Vec<VariantChoice>> {
        let properties = block.get_state_definition().get_properties();
        let mut best: Option<(&str, usize)> = None;
        for key in self.models.variant_keys(block_name) {
            let pairs: Vec<(&str, &str)> = if key.is_empty() {
                Vec::new()
            } else {
                key.split(',')
                    .filter_map(|pair| pair.split_once('='))
                    .collect()
            };
            let matches = pairs.iter().all(|(prop, value)| {
                properties.iter().any(|p| p.get_name() == *prop)
                    && block.get_value(state, prop).serialized_name() == *value
            });
            if matches && best.map(|(_, n)| pairs.len() > n).unwrap_or(true) {
                best = Some((key, pairs.len()));
            }
        }
        let (key, _) = best?;
        self.models.get(block_name, key)
    }

    /// G9/G10 FluidRenderer subset (water + lava):
    /// corner heights (weighted average), still/flow top
    /// by flow vector, side faces (water overlay texture
    /// against glass/leaves; lava has no overlay
    /// material), back faces, cardinal brightness (up
    /// 1.0, down 0.5, z-side 0.8, x-side 0.6), light =
    /// max(pos, above) — lava emission 15 makes its
    /// surface full-bright — biome water tint / lava
    /// untinted, water translucent layer / lava solid
    /// layer (opaque sprite), 0.001 offsets. Animated
    /// still/flow textures via mcmeta frametime in the
    /// renderer (water 2/1, lava still 2 ping-pong
    /// frames, lava flow 3).
    fn mesh_fluid(
        &self,
        world: &dyn MeshWorld,
        pos: [i32; 3],
        state: &BlockState,
        mesh: &mut SectionMesh,
    ) {
        use crate::net::minecraft::core::block_pos::BlockPos;
        use crate::net::minecraft::world::level::material::fluid::Fluid;
        let fluid_state = state.get_fluid_state();
        let fluid = fluid_state.get_type();
        if fluid.is_empty() {
            return;
        }
        let (still_texture, flow_texture) = match fluid {
            Fluid::Lava => ("block/lava_still", "block/lava_flow"),
            _ => ("block/water_still", "block/water_flow"),
        };
        let at =
            |dx: i32, dy: i32, dz: i32| world.block_state(pos[0] + dx, pos[1] + dy, pos[2] + dz);
        let above = at(0, 1, 0);
        let above_fluid = above.get_fluid_state();
        let render_up = !above_fluid.is(fluid);
        let render_down = {
            let below = at(0, -1, 0);
            !below.get_fluid_state().is(fluid) && !below.is_solid_render()
        };
        // Corner heights, OG FluidRenderer exact: heightSelf
        // >= 1 (fluid above) -> all corners 1.0 (falling
        // column sides full height, no gaps); else
        // calculateAverageHeight per corner. No 0.8888889
        // clamp on corners (source ownHeight is 8/9
        // naturally; clamping caused black gap stripes in
        // waterfalls — G9 water bugfix).
        let get_height = |dx: i32, dz: i32| -> f32 {
            let neighbour = at(dx, 0, dz);
            let nf = neighbour.get_fluid_state();
            if nf.is(fluid) {
                if at(dx, 1, dz).get_fluid_state().is(fluid) {
                    1.0
                } else {
                    nf.get_own_height()
                }
            } else if neighbour.is_solid() {
                -1.0
            } else {
                0.0
            }
        };
        let height_self = get_height(0, 0);
        let (h00, h01, h11, h10) = if height_self >= 1.0 {
            (1.0, 1.0, 1.0, 1.0)
        } else {
            let average = |h1: f32, h2: f32, corner_dx: i32, corner_dz: i32| -> f32 {
                if h1 >= 1.0 || h2 >= 1.0 {
                    return 1.0;
                }
                let mut total = 0.0f32;
                let mut weight_sum = 0.0f32;
                let mut add = |height: f32| {
                    if height >= 0.8 {
                        total += height * 10.0;
                        weight_sum += 10.0;
                    } else if height >= 0.0 {
                        total += height;
                        weight_sum += 1.0;
                    }
                };
                if h1 > 0.0 || h2 > 0.0 {
                    let corner_height = get_height(corner_dx, corner_dz);
                    if corner_height >= 1.0 {
                        return 1.0;
                    }
                    add(corner_height);
                }
                add(height_self);
                add(h1);
                add(h2);
                total / weight_sum
            };
            let hn = get_height(0, -1);
            let hs = get_height(0, 1);
            let he = get_height(1, 0);
            let hw = get_height(-1, 0);
            (
                average(hn, hw, -1, -1),
                average(hs, hw, -1, 1),
                average(hs, he, 1, 1),
                average(hn, he, 1, -1),
            )
        };
        // Tint: water biome water_color via resolver, else
        // default #3f76e4; lava has no tint source.
        let tint = if fluid == Fluid::Lava {
            [1.0, 1.0, 1.0]
        } else {
            // BiomeColors.getAverageWaterColor (biome
            // blend averaging, default #3f76e4).
            self.averaged_tint(world, pos, TintKind::Water)
        };
        // Light: max of pos and above (packed coords form).
        let light = {
            let block = world
                .block_light(pos[0], pos[1], pos[2])
                .max(world.block_light(pos[0], pos[1] + 1, pos[2]));
            let sky = world.sky_light(pos[0], pos[1], pos[2]).max(world.sky_light(
                pos[0],
                pos[1] + 1,
                pos[2],
            ));
            [
                light_coords_util::byte_to_coord(block * 16),
                light_coords_util::byte_to_coord(sky * 16),
            ]
        };
        // OG FluidRenderer down face light is sampled at
        // the below position, not max(pos, above).
        let light_down = [
            light_coords_util::byte_to_coord(world.block_light(pos[0], pos[1] - 1, pos[2]) * 16),
            light_coords_util::byte_to_coord(world.sky_light(pos[0], pos[1] - 1, pos[2]) * 16),
        ];
        let (x, y, z) = (pos[0] as f32, pos[1] as f32, pos[2] as f32);
        let quad = |texture: &str,
                    brightness: f32,
                    corners: [([f32; 3], [f32; 2]); 4],
                    quad_light: [f32; 2],
                    mesh: &mut SectionMesh| {
            let color = [
                brightness * tint[0],
                brightness * tint[1],
                brightness * tint[2],
                1.0,
            ];
            let vertices = corners.map(|(p, uv)| MeshVertex {
                pos: p,
                uv,
                color,
                light: quad_light,
            });
            mesh.quads.push(MeshQuad {
                layer: if fluid == Fluid::Lava {
                    ChunkSectionLayer::Solid
                } else {
                    ChunkSectionLayer::Translucent
                },
                texture: texture.to_string(),
                vertices,
            });
        };
        // Flow vector for top texture choice/rotation.
        let flow = fluid_state.get_flow(
            BlockPos::new(pos[0], pos[1], pos[2]),
            &|p| {
                world
                    .block_state(p.get_x(), p.get_y(), p.get_z())
                    .get_fluid_state()
            },
            &|p| {
                world
                    .block_state(p.get_x(), p.get_y(), p.get_z())
                    .blocks_fluid_flow()
            },
            &|p, _d| {
                world
                    .block_state(p.get_x(), p.get_y(), p.get_z())
                    .collision_full()
            },
        );
        // H: FluidRenderer exact face construction
        // (fluid_renderer.rs helpers): top heights
        // -= 0.001, still/flow top UVs, backward up face
        // by FluidState.shouldRenderBackwardUpFace (3x3
        // above), down face still sprite, side faces in
        // OG per-direction corner order with the
        // u 0..0.5 / v (1-h)*0.5..0.5 window and
        // bottomOffs = renderDown ? 0.001 : 0.
        let bottom_offs = if render_down { 0.001f32 } else { 0.0 };
        if render_up {
            let eps = fluid_renderer::TOP_HEIGHT_OFFSET;
            let corners_pos = [
                [x, y + h00 - eps, z],
                [x, y + h01 - eps, z + 1.0],
                [x + 1.0, y + h11 - eps, z + 1.0],
                [x + 1.0, y + h10 - eps, z],
            ];
            let still = fluid_renderer::is_still(flow.x, flow.z);
            let texture = if still { still_texture } else { flow_texture };
            let uvs = fluid_renderer::top_uvs(flow.x, flow.z);
            let corners = [
                (corners_pos[0], uvs[0]),
                (corners_pos[1], uvs[1]),
                (corners_pos[2], uvs[2]),
                (corners_pos[3], uvs[3]),
            ];
            quad(texture, 1.0, corners, light, mesh);
            let mut back = false;
            for dx in -1..=1 {
                for dz in -1..=1 {
                    let n = at(dx, 1, dz);
                    if !n.get_fluid_state().is(fluid) && !n.is_solid_render() {
                        back = true;
                    }
                }
            }
            if back {
                // OG addFace back face: (x0, x3, x2, x1).
                let rev = [corners[0], corners[3], corners[2], corners[1]];
                quad(texture, 1.0, rev, light, mesh);
            }
        }
        if render_down {
            // OG down face order/UVs: (0,0)uv00 (1,0)uv10
            // (1,1)uv11 (0,1)uv01 at bottomOffs.
            let corners = [
                ([x, y + bottom_offs, z], [0.0, 0.0]),
                ([x + 1.0, y + bottom_offs, z], [1.0, 0.0]),
                ([x + 1.0, y + bottom_offs, z + 1.0], [1.0, 1.0]),
                ([x, y + bottom_offs, z + 1.0], [0.0, 1.0]),
            ];
            quad(still_texture, 0.5, corners, light_down, mesh);
        }
        // I2: OG FluidRenderer subtracts TOP_HEIGHT_OFFSET
        // from the corner heights before the top quad and
        // the side faces reuse those lowered heights.
        let (h00, h01, h11, h10) = if render_up {
            let e = fluid_renderer::TOP_HEIGHT_OFFSET;
            (h00 - e, h01 - e, h11 - e, h10 - e)
        } else {
            (h00, h01, h11, h10)
        };
        // Sides in OG FluidRenderer per-direction table:
        // (dir, height_a, height_b) with a/b corner
        // positions below; h00=NW h01=SW h11=SE h10=NE.
        let sides: [(Direction, f32, f32); 4] = [
            (Direction::North, h00, h10),
            (Direction::South, h11, h01),
            (Direction::West, h01, h00),
            (Direction::East, h10, h11),
        ];
        for (direction, h_a, h_b) in sides {
            let neighbour = at(direction.get_step_x(), 0, direction.get_step_z());
            if neighbour.get_fluid_state().is(fluid) {
                continue;
            }
            if neighbour.is_solid_render() {
                continue;
            }
            // OG FluidRenderer overlay material applies
            // when the neighbour block is a
            // HalfTransparentBlock or LeavesBlock (I2:
            // blue_ice/tinted/stained included via
            // is_half_transparent, not just Transparent
            // kind; leaves via liquid container).
            let overlay = fluid == Fluid::Water
                && (neighbour.is_liquid_container()
                    || self
                        .registries
                        .block
                        .by_id_value(neighbour.get_block_id())
                        .map(|b| b.is_half_transparent())
                        .unwrap_or(false));
            let texture = if overlay {
                "block/water_overlay"
            } else {
                flow_texture
            };
            let eps = 0.001f32;
            // OG (x0,z0) -> (x1,z1) per direction.
            let (a_xz, b_xz): ([f32; 2], [f32; 2]) = match direction {
                Direction::North => ([x, z + eps], [x + 1.0, z + eps]),
                Direction::South => ([x + 1.0, z + 1.0 - eps], [x, z + 1.0 - eps]),
                Direction::West => ([x + eps, z + 1.0], [x + eps, z]),
                _ => ([x + 1.0 - eps, z], [x + 1.0 - eps, z + 1.0]),
            };
            let brightness = fluid_renderer::side_brightness(direction.get_step_z() != 0);
            let uvs = fluid_renderer::side_uvs(h_a, h_b);
            let corners = [
                ([a_xz[0], y + h_a, a_xz[1]], uvs[0]),
                ([b_xz[0], y + h_b, b_xz[1]], uvs[1]),
                ([b_xz[0], y + bottom_offs, b_xz[1]], uvs[2]),
                ([a_xz[0], y + bottom_offs, a_xz[1]], uvs[3]),
            ];
            quad(texture, brightness, corners, light, mesh);
            if !overlay {
                let rev = [corners[0], corners[3], corners[2], corners[1]];
                quad(texture, brightness, rev, light, mesh);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn mesh_face(
        &self,
        world: &dyn MeshWorld,
        pos: [i32; 3],
        kind: BlockKind,
        state: &BlockState,
        choice: &VariantChoice,
        element: &ModelElement,
        face: &ModelFace,
        mesh: &mut SectionMesh,
    ) {
        let from = element.from;
        let to = element.to;
        let direction = rotate_direction(face.direction, choice.x_rotation, choice.y_rotation);
        if let Some(cullface) = face.cullface {
            let cull = rotate_direction(cullface, choice.x_rotation, choice.y_rotation);
            let neighbour = world.block_state(
                pos[0] + cull.get_step_x(),
                pos[1] + cull.get_step_y(),
                pos[2] + cull.get_step_z(),
            );
            if neighbour.is_solid_render() {
                return;
            }
            // I2: OG Block.shouldRenderFace also honours
            // state.skipRendering(neighbour, direction)
            // (HalfTransparentBlock same-block, IceBlock
            // face-occluding-ice tag, LeavesBlock fast
            // graphics). Cutout/fancy leaves = true here.
            let skip = match (
                self.registries.block.by_id_value(state.get_block_id()),
                self.registries.block.by_id_value(neighbour.get_block_id()),
            ) {
                (Some(block), Some(neighbour_block)) => block.skip_rendering(neighbour_block, true),
                _ => false,
            };
            if skip {
                return;
            }
        }
        // OG BlockColors tint sources by block (J): grass
        // block + short_grass use grass (top + side overlay
        // faces carry tintindex), oak leaves foliage, spruce
        // constant, leaf_litter dry foliage; poplar leaves
        // have no tintindex/source and stay untinted.
        let tint = if face.tint_index >= 0 {
            if let Some(constant) =
                crate::net::minecraft::client::renderer::biome_colors::block_constant_tint(
                    state.get_block_id(),
                )
            {
                constant
            } else if let Some(tint_kind) =
                crate::net::minecraft::client::renderer::biome_colors::block_tint_kind(
                    state.get_block_id(),
                )
            {
                self.averaged_tint(world, pos, tint_kind)
            } else {
                [1.0, 1.0, 1.0]
            }
        } else {
            [1.0, 1.0, 1.0]
        };
        // G7 smooth/flat lighting (BlockModelLighter).
        let shade_direction = element
            .shade_direction_override
            .map(|d| rotate_direction(d, choice.x_rotation, choice.y_rotation))
            .unwrap_or(direction);
        let face_cubic = face_is_cubic(from, to, face.direction, choice);
        let sampler = MeshSampler(world);
        let use_ao = self.ambient_occlusion
            && choice.model.ambient_occlusion
            && state.get_light_emission() == 0;
        let lighting = if use_ao {
            block_model_lighter::prepare_quad_ambient_occlusion(
                &sampler,
                pos,
                direction,
                face_cubic,
                shade_direction,
            )
        } else {
            block_model_lighter::prepare_quad_flat(
                &sampler,
                pos,
                direction,
                face_cubic,
                shade_direction,
            )
        };
        // OG ChunkSectionLayer.byTransparency: sprite with
        // transparent texels -> Cutout. Starter cutout
        // textures: leaves + grass_block_side_overlay (the
        // overlay element is coplanar with the side base;
        // Solid-layer + strict LESS depth rejected it
        // patchily — G9 grass fringe bug). Cutout pass runs
        // after Solid with LEQUAL depth (OG), so the fringe
        // draws over the dirt side exactly.
        // H: block/ice sprite texels are semi-transparent;
        // OG byTransparency routes it Translucent (packed/
        // blue ice sprites are opaque: Solid).
        let layer = if face.force_translucent || face.texture == "block/ice" {
            ChunkSectionLayer::Translucent
        } else if kind == BlockKind::Leaves
            || kind == BlockKind::Plant
            || face.texture.ends_with("grass_block_side_overlay")
        {
            ChunkSectionLayer::Cutout
        } else {
            ChunkSectionLayer::Solid
        };
        // Texture-space corners (s, t): TL -> BL -> BR -> TR,
        // counter-clockwise seen from outside (module docs).
        let corners = [(0.0f32, 0.0f32), (0.0, 1.0), (1.0, 1.0), (1.0, 0.0)];
        let mut vertices = [MeshVertex {
            pos: [0.0; 3],
            uv: [0.0; 2],
            color: [1.0; 4],
            light: [0.0; 2],
        }; 4];
        // Canonical OG-order corners for the final direction;
        // a rotated variant's vertices are matched by spatial
        // corner so AO lands on the right vertex.
        let canonical: [[f32; 3]; 4] =
            corners.map(|(s, t)| face_corner(direction, [0.0; 3], [16.0; 3], s, t));
        let mut canonical_indices = [0usize; 4];
        for (i, &(s, t)) in corners.iter().enumerate() {
            let local = face_corner(face.direction, from, to, s, t);
            // J element rotation (cross plants) before the
            // variant rotation, as OG bake order.
            let local = apply_element_rotation(local, element.rotation);
            let rotated = rotate_point(local, choice.x_rotation, choice.y_rotation);
            vertices[i].pos = [
                pos[0] as f32 + rotated[0],
                pos[1] as f32 + rotated[1],
                pos[2] as f32 + rotated[2],
            ];
            let canonical_index = canonical
                .iter()
                .position(|c| {
                    (c[0] - rotated[0]).abs() < 1e-4
                        && (c[1] - rotated[1]).abs() < 1e-4
                        && (c[2] - rotated[2]).abs() < 1e-4
                })
                .unwrap_or(i);
            canonical_indices[i] = canonical_index;
            let brightness = lighting.brightness[canonical_index];
            vertices[i].color = [
                brightness * tint[0],
                brightness * tint[1],
                brightness * tint[2],
                1.0,
            ];
            let packed = lighting.light_coords[canonical_index];
            vertices[i].light = [
                light_coords_util::byte_to_coord(light_coords_util::smooth_block(packed)),
                light_coords_util::byte_to_coord(light_coords_util::smooth_sky(packed)),
            ];
            let (su, sv) = rotate_uv(s, t, face.rotation);
            vertices[i].uv = [
                (face.uv[0] + su * (face.uv[2] - face.uv[0])) / 16.0,
                (face.uv[1] + sv * (face.uv[3] - face.uv[1])) / 16.0,
            ];
        }
        // H quad diagonal flip (see
        // block_model_lighter::should_flip_quad): rotate
        // vertex order by one so the fixed (0,1,2)(0,2,3)
        // triangulation uses the darker diagonal. Only
        // for smooth/AO quads; flat quads are uniform.
        if use_ao {
            let brightness = canonical_indices.map(|ci| lighting.brightness[ci]);
            let light_coords = canonical_indices.map(|ci| lighting.light_coords[ci]);
            if block_model_lighter::should_flip_quad(brightness, light_coords) {
                vertices.rotate_left(1);
            }
        }
        mesh.quads.push(MeshQuad {
            layer,
            texture: face.texture.clone(),
            vertices,
        });
    }
}

/// OG faceCubic starter form: the (rotated) element face
/// is planar at the block boundary in its direction.
fn face_is_cubic(
    from: [f32; 3],
    to: [f32; 3],
    face_direction: Direction,
    choice: &VariantChoice,
) -> bool {
    let direction = rotate_direction(face_direction, choice.x_rotation, choice.y_rotation);
    let mut min = [f32::MAX; 3];
    let mut max = [f32::MIN; 3];
    for (s, t) in [(0.0f32, 0.0f32), (0.0, 1.0), (1.0, 1.0), (1.0, 0.0)] {
        let local = face_corner(face_direction, from, to, s, t);
        let rotated = rotate_point(local, choice.x_rotation, choice.y_rotation);
        for axis in 0..3 {
            min[axis] = min[axis].min(rotated[axis]);
            max[axis] = max[axis].max(rotated[axis]);
        }
    }
    match direction {
        Direction::Down => (min[1] - max[1]).abs() < 1e-4 && min[1] < 1e-4,
        Direction::Up => (min[1] - max[1]).abs() < 1e-4 && max[1] > 0.9999,
        Direction::North => (min[2] - max[2]).abs() < 1e-4 && min[2] < 1e-4,
        Direction::South => (min[2] - max[2]).abs() < 1e-4 && max[2] > 0.9999,
        Direction::West => (min[0] - max[0]).abs() < 1e-4 && min[0] < 1e-4,
        Direction::East => (min[0] - max[0]).abs() < 1e-4 && max[0] > 0.9999,
    }
}

/// OG weighted variant pick, exact 26.4.1 (traced
/// 2026-12-31): ModelBlockRenderer.tesselateBlock seeds its
/// SingleThreadedRandomSource with blockState.getSeed(pos)
/// = Mth.getSeed(x,y,z); WeightedVariants.collectParts ->
/// WeightedList.getRandomOrThrow = nextInt(totalWeight)
/// then Flat selector walk in list order. Replaces the C5
/// splitmix pos-hash adaptation.
pub fn pick_weighted_index(weights: &[i32], pos: [i32; 3]) -> usize {
    use crate::net::minecraft::util::mth;
    use crate::net::minecraft::util::random_source::RandomSource;
    use crate::net::minecraft::world::level::levelgen::single_threaded_random_source::SingleThreadedRandomSource;
    let total: i32 = weights.iter().map(|w| (*w).max(0)).sum();
    if weights.len() <= 1 || total <= 0 {
        return 0;
    }
    let mut random = SingleThreadedRandomSource::new(0);
    random.set_seed(mth::get_seed_xyz(pos[0], pos[1], pos[2]));
    let mut selection = random.next_int_bound(total);
    for (i, weight) in weights.iter().enumerate() {
        selection -= (*weight).max(0);
        if selection < 0 {
            return i;
        }
    }
    weights.len() - 1
}

fn pick_weighted(choices: &[VariantChoice], pos: [i32; 3]) -> &VariantChoice {
    debug_assert!(!choices.is_empty());
    // Perf (stream D): stack weights, no Vec per block.
    if choices.len() <= 16 {
        let mut weights = [0i32; 16];
        for (slot, choice) in weights.iter_mut().zip(choices) {
            *slot = choice.weight;
        }
        &choices[pick_weighted_index(&weights[..choices.len()], pos)]
    } else {
        let weights: Vec<i32> = choices.iter().map(|c| c.weight).collect();
        &choices[pick_weighted_index(&weights, pos)]
    }
}

/// Number of clockwise 90-degree steps for a rotation in
/// degrees (OG Quadrant values are multiples of 90).
fn steps(degrees: i32) -> i32 {
    (degrees.rem_euclid(360)) / 90
}

/// Rotate a point in block-local 0..1 space about the centre,
/// x rotation first then y, OG clockwise sense (module docs).
/// OG element rotation: rescale expands the axes
/// perpendicular to the rotation axis by 1/cos(angle)
/// before rotating about the origin (cross plants reach
/// the block corners). Angle sign follows OG model JSON
/// (positive Y rotation turns +X toward -Z in model space
/// as baked; cross planes are symmetric under sign).
fn apply_element_rotation(
    p: [f32; 3],
    rotation: Option<
        crate::net::minecraft::client::renderer::block::block_state_model_set::ElementRotation,
    >,
) -> [f32; 3] {
    let Some(rotation) = rotation else {
        return p;
    };
    let origin = [
        rotation.origin[0] / 16.0,
        rotation.origin[1] / 16.0,
        rotation.origin[2] / 16.0,
    ];
    let mut v = [p[0] - origin[0], p[1] - origin[1], p[2] - origin[2]];
    let angle = rotation.angle.to_radians();
    if rotation.rescale {
        let scale = 1.0 / angle.cos();
        match rotation.axis {
            Direction::Up | Direction::Down => {
                v[0] *= scale;
                v[2] *= scale;
            }
            Direction::East | Direction::West => {
                v[1] *= scale;
                v[2] *= scale;
            }
            Direction::North | Direction::South => {
                v[0] *= scale;
                v[1] *= scale;
            }
        }
    }
    let (sin, cos) = angle.sin_cos();
    v = match rotation.axis {
        Direction::Up | Direction::Down => {
            [v[0] * cos + v[2] * sin, v[1], -v[0] * sin + v[2] * cos]
        }
        Direction::East | Direction::West => {
            [v[0], v[1] * cos - v[2] * sin, v[1] * sin + v[2] * cos]
        }
        Direction::North | Direction::South => {
            [v[0] * cos - v[1] * sin, v[0] * sin + v[1] * cos, v[2]]
        }
    };
    [v[0] + origin[0], v[1] + origin[1], v[2] + origin[2]]
}

fn rotate_point(p: [f32; 3], x_rotation: i32, y_rotation: i32) -> [f32; 3] {
    let mut v = [p[0] - 0.5, p[1] - 0.5, p[2] - 0.5];
    for _ in 0..steps(x_rotation) {
        // Clockwise about +X seen from +X: +Y -> -Z (top tips north).
        v = [v[0], v[2], -v[1]];
    }
    for _ in 0..steps(y_rotation) {
        // Clockwise about +Y seen from above: north (-Z) -> east (+X).
        v = [-v[2], v[1], v[0]];
    }
    [v[0] + 0.5, v[1] + 0.5, v[2] + 0.5]
}

fn rotate_direction(direction: Direction, x_rotation: i32, y_rotation: i32) -> Direction {
    let mut v = [
        direction.get_step_x(),
        direction.get_step_y(),
        direction.get_step_z(),
    ];
    for _ in 0..steps(x_rotation) {
        v = [v[0], v[2], -v[1]];
    }
    for _ in 0..steps(y_rotation) {
        v = [-v[2], v[1], v[0]];
    }
    Direction::VALUES
        .into_iter()
        .find(|d| [d.get_step_x(), d.get_step_y(), d.get_step_z()] == v)
        .expect("rotated cardinal direction stays cardinal")
}

/// Position (block-local 0..1) of the face corner at texture
/// parameters (s, t), s right / t down seen from outside. The
/// axis mapping is the inverse of OG FaceBakery.defaultFaceUV
/// (see block_state_model_set.rs module docs).
fn face_corner(direction: Direction, from: [f32; 3], to: [f32; 3], s: f32, t: f32) -> [f32; 3] {
    let lerp = |a: f32, b: f32, f: f32| (a + (b - a) * f) / 16.0;
    match direction {
        Direction::Down => [
            lerp(from[0], to[0], s),
            from[1] / 16.0,
            lerp(to[2], from[2], t),
        ],
        Direction::Up => [
            lerp(from[0], to[0], s),
            to[1] / 16.0,
            lerp(from[2], to[2], t),
        ],
        Direction::North => [
            lerp(to[0], from[0], s),
            lerp(to[1], from[1], t),
            from[2] / 16.0,
        ],
        Direction::South => [
            lerp(from[0], to[0], s),
            lerp(to[1], from[1], t),
            to[2] / 16.0,
        ],
        Direction::West => [
            from[0] / 16.0,
            lerp(to[1], from[1], t),
            lerp(from[2], to[2], s),
        ],
        Direction::East => [
            to[0] / 16.0,
            lerp(to[1], from[1], t),
            lerp(to[2], from[2], s),
        ],
    }
}

/// Apply a face texture rotation (clockwise on the face) to
/// texture parameters.
fn rotate_uv(s: f32, t: f32, rotation: i32) -> (f32, f32) {
    match steps(rotation) {
        1 => (t, 1.0 - s),
        2 => (1.0 - s, 1.0 - t),
        3 => (1.0 - t, s),
        _ => (s, t),
    }
}

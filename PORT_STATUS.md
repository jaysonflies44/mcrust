# Port Status — McRust

Updated 2026-12-31. Milestone A delivered; **Milestone B
PARTIALLY_COMPLETE** — B1-B5 tasks all done with evidence (final B
summary below), but foundation partials remain: shell APK not yet run
on Jayson's phone, Phase 1 subphases partial. **Milestone C
PARTIALLY_COMPLETE: C1+C2+C3a+C3b+C4+C5+C6+C7+C8+C9
done 2026-12-30, C10 host acceptance PASS 2026-12-31,
device acceptance pending; GUI expansion G1-G12 done, H device-fix batch done 2026-12-31, APK 0.16.0** (registries + starter blocks/items/states; chunk/
section/palette storage + heightmaps; noise primitives + density
graph + RandomState; terrain fill + material rules + aquifer +
spawn, Phase 8.1-8.6/8.12 subset; sky/block lighting, Phase
9.1-9.5 subset; meshing/GLES rendering + official client-JAR
download, Phase 13 subset, APK 0.2.0; player physics/collision/
camera + Android touch, Phases 10/14 subset, APK 0.3.0;
raycast/breaking/placement/hotbar/inventory, Phases 10/11 subset,
APK 0.4.0; title/menu/pause/HUD + integrated-server decision,
Phase 14 subset, APK 0.5.0; save/load round-trip,
Phase 15 subset, APK 0.6.0; C10 harness in
tests/c10_acceptance.rs, 15 steps PASS; world screenshot
McRust_world_seed42.png host software render — see
ACCEPTANCE_FIRST_PLAYABLE_BASE.md),
D NOT_STARTED.
Playable-base systems exist host-side; device play is
UNVERIFIED until Jayson's Helio G96 run.

## Class counts by status (from port-ledger.json)

| Status | Classes |
|---|---:|
| INSPECTED (structural inventory only) | 11,175 |
| TESTED_PARTIAL (572 through G12 as previously counted + 10 H new + 2 G8 ledger corrections, see below) | 586 |
| Parity-verified | 0 |
| Port-pending destination file created (B1, still NOT_STARTED) | 72 of the 120 named (48 named classes ported in B2+C1+C2+C3a+C3b+C4) |

B2 ported classes (TESTED_PARTIAL, parity NOT_STARTED; member accounting
in port-ledger.json `b2_member_accounting`): `util/Mth`,
`util/RandomSource`, and in `world/level/levelgen`: `BitRandomSource`,
`PositionalRandomFactory`, `RandomSupport`, `RandomSupport$Seed128bit`,
`LegacyRandomSource`, `LegacyRandomSource$LegacyPositionalRandomFactory`,
`XoroshiroRandomSource`,
`XoroshiroRandomSource$XoroshiroPositionalRandomFactory`,
`Xoroshiro128PlusPlus`, `MarsagliaPolarGaussian`,
`SingleThreadedRandomSource`, `ThreadSafeLegacyRandomSource`,
`WorldgenRandom`, `WorldgenRandom$Algorithm`. Plus `src/java_compat/`
primitive-semantics helpers. Deferred family members are listed in
UNIMPLEMENTED.md. Differential evidence is a Python transcription of
the decompiled Java (tools/reference_b2.py), **not** a Java oracle.

C1 ported classes (TESTED_PARTIAL, parity NOT_STARTED; member
accounting in port-ledger.json `c1_member_accounting`): Identifier,
ResourceKey, Direction (Axis only), Registry, MappedRegistry, Holder,
IdMap, Registries, BuiltInRegistries, Block, Blocks, BlockBehaviour,
BlockState, StateDefinition, StateHolder, Property, BooleanProperty,
IntegerProperty, EnumProperty, BlockStateProperties (subset),
NoteBlockInstrument, MapColor, PushReaction, Item, Items, ItemStack,
BlockItem. All 1,311 block / 1,686 item names registered in exact OG
order (starter definitions only, rest reserved; DECISIONS.md);
starter block ids air 0, stone 1, grass_block 8, dirt 9,
cobblestone 12, oak_planks 13, bedrock 36, sand 39, oak_log 51,
oak_leaves 94, glass 110. Evidence: tools/gen_c1_registry_order.py,
tools/evidence_c1.py, tests/c1_registries.rs (transcription-derived,
not a Java oracle). Phase 6 PARTIALLY_COMPLETE (6.1-6.7, 6.11
partial; 6.8-6.10 not started).

C2 ported classes (TESTED_PARTIAL, parity NOT_STARTED; member
accounting in port-ledger.json `c2_member_accounting`, merged for
Direction/Registries/IdMap): Vec3i, BlockPos, BlockPos$MutableBlockPos,
Direction (outer) + Direction$Axis + Direction$AxisDirection,
SectionPos, ChunkPos, LevelHeightAccessor (+$1), DimensionType
(height subset), BuiltinDimensionTypes, BitStorage, SimpleBitStorage
(+InitializationException), ZeroBitStorage, Palette (+Factory),
PaletteResize, SingleValuePalette, LinearPalette, HashMapPalette,
GlobalPalette, MissingPaletteEntryException, Configuration
(+Simple/Global), Strategy (+$1/$2/$3), PalettedContainer
(+Data/CountConsumer/Initializer), PalettedContainerRO
(+PackedData/Unpacker), PalettedContainerFactory, LevelChunkSection
(+1BlockCounter), ChunkAccess, LevelChunk, Heightmap (+Types/Usage).
Overworld from JAR dimension_type JSON: min_y -64, height 384,
maxY 319, 24 sections. Block-state palette thresholds exact
(0 single, 1-4 linear-4, 5-8 hashmap, 9+ global); heightmap 6 Types
with prime/update/raw (9-bit, 37 longs overworld). Evidence:
tools/evidence_c2.py, tests/c2_chunks.rs (transcription-derived, not
a Java oracle). Phases 5 and 7 PARTIALLY_COMPLETE (5.1, 5.3, 5.5,
5.6, 5.8; 7.2-7.5, 7.9, 7.12 partial).

C3a ported classes (TESTED_PARTIAL, parity NOT_STARTED; member
accounting in port-ledger.json `c3a_member_accounting`, 137 classes,
483 fields + 895 methods ported): util Interval + CubicSpline
(Constant/Multipoint/Point/Builder); synth GradientNoise (+Gradient),
PerlinNoise, SimplexNoise, SmearedPerlinNoise, Noise, NoiseStack
(+Builder/Layer/Perlin/SmearedPerlin), LegacyFbmInitializer,
NoiseUtils, NormalNoise (+Builder/Normalization/OctaveInfo/
Parameters), BlendedNoise (+FbmSet); densityfunction core
(DensityFunction/CompileContext/Axes, DensitySampler/Bound/Set,
SamplerContext subset, ContextBoundSampler, CachingDensitySampler,
DensityFunctionCompiler subset, DensityFunctions factories + JSON
loader, HolderHolder, TilingMode); generator Constant/Gradient
(+Coordinate/Absolute/YAnchor/samplers)/Noise (+samplers)/ShiftNoise
(Shift/ShiftA/ShiftB/$1)/SimpleDensityFunction; op Binary (+Type, 12
samplers), Unary (+Type, 10 samplers), Clamp, Cache, BlendDensity,
Lerp, RangeChoice, IntervalSelect, Spline (+Coordinate/Sampler/
SamplerCoordinate/PointSplineInput/SplineInput), FindTopSurface, Pow
(+samplers); op/upscale UpscaleFunction (+Axis/Mode/Sampler/
NearestNeighborSampler), Upscaler (+Parameters/AxisPlan/Coefficients
Linear/Nearest/Cubic), PolymorphicUpscaler (point upscaleValue);
levelgen VerticalAnchor (+Type/Context), NoiseSettings, Noises (65
keys), NoiseRouter, SpawnTargetPoint subset, Aquifer$Config subset,
NoiseGeneratorSettings subset (JSON), RandomState (+$1 compile
context, +$2 sampler set).

Density graph enumerated from JAR data (tools/evidence_c3a.py):
overworld final_density = 231 concrete nodes + 148 reference nodes
across 20 density-function files, 25 distinct noises, node types
abs/add/beardifier/blend_alpha/blend_density/blend_offset/cache/
clamp/constant/cube/gradient/half_negative/interval_select/lerp/max/
min/mul/noise/old_blended_noise/quarter_negative/range_choice/
shift_a/shift_b/spline/square/squeeze/upscale. Preliminary surface
level adds div/sub/find_top_surface (56 concrete nodes, 9 files);
chunk_surface_level is that wrapped in upscale 16/1/16. Overworld
settings from JAR JSON: sea_level 63, min_y -64, height 384,
legacy_random_source false, 8 router functions. Noise parameters
parsed from JAR worldgen/noise JSON at load time (65 files), never
hardcoded. Blend/beardifier in a non-blended local world: blend_alpha
1.0, blend_offset 0.0, beardifier 0.0, blend_density identity
(traced fallbacks). Point sampling only; sampleVolume/volume path
deferred (KNOWN_DIFFERENCES). Host timing (release, this machine,
not a phone claim): final_density over one chunk column grid
(16x16x384 = 98,304 samples) 3.7s cached-context / 10.7s uncached —
the OG volume path amortises cell vertices, so C3b must decide on
volume evaluation before terrain fill. Evidence:
tools/evidence_c3a.py, tools/extract_c3a_data.py,
tests/c3a_noise.rs + tests/c3a_density.rs + tests/c3a_worldgen.rs
(23 tests; transcription-derived regression vectors + sign sanity
from actual evaluation, not a Java oracle). Host tests 112 passed.
Phase 8 PARTIALLY_COMPLETE (8.1, 8.2, 8.3 partial; 8.4-8.13 not
started). No APK rebuild in C3a.

C3b ported classes (TESTED_PARTIAL, parity NOT_STARTED; member
accounting in port-ledger.json `c3b_member_accounting`, 51 new
classes, 196 fields + 276 methods ported; 56 C3a classes refreshed
with volume/aquifer/spawn members): QuartPos, Climate (quantize
only) + Climate$Parameter, DensityVolume, DensityBuffer, Aquifer
(+$1 disabled, $FluidPicker, $FluidStatus, $NoiseBasedAquifer),
NoiseColumn, NoiseChunk, ChunkTerrainBuilder,
NoiseBasedChunkGenerator subset, NoiseSpawnFinder (+$Result),
placement/CaveSurface, server/level/PlayerSpawnFinder subset,
chunk/ChunkGenerator subset, material MaterialSystem, MaterialRules
(JSON loader), MaterialRules$DensityGetter, MaterialRuleContext
(+$1/$2 noise samplers, $LazyXZCondition, $LazyYCondition,
$PrefillableDensityGetter), material/condition (AbovePreliminary-
Surface, Biome, ConditionEvaluator, Hole, MaterialCondition
+HolderHolder, NoiseThreshold, Not, Steep, StoneDepth, Temperature
(compile deferred), VerticalGradient, Water, Y), material/rule
(Bandlands, Block, Condition, MaterialRule +HolderHolder, OreVein
+VeinType, RuleEvaluator, Sequence). Volume evaluation:
sampleVolume overrides for combinator samplers + upscale cell
interpolation with OG Y-step rounding (leaf samplers naive default,
values exact); buffer pooling deferred.

Terrain evidence (tools/evidence_c3b.py + tests/c3b_*.rs): overworld
sea_level 63, default fluid water, material rule minecraft:overworld,
aquifers enabled so NoiseBasedAquifer substance decision is OG-exact
(density > 0 solid; barrier pressure; global picker lava below -54,
sea fluid below 63). Reachable material graph: 39 rule + 7 condition
files, temperature unreachable. Fixed biome minecraft:plains.
Bedrock floor gradient true at/below y=-64, false at/above y=-59
(measured seed 42 chunk (-2,0): 256/214/159/95/52/0 bedrock at
y=-64..-59). Sample histogram seed 42 chunk (-2,0) OG rule output:
grass_block 236, dirt 1064, stone 13992, deepslate 16720, bedrock
776; placed same except deepslate substituted with stone (counted),
water 492 omitted (counted, air placed — no starter fluid blocks).
Ocean chunk seed 42 (0,0): water 4828 omitted, gravel 106 + deepslate
16814 substituted. Deterministic per seed; chunk alone == in 3x3
grid; all six heightmaps primed from placed blocks. Spawn:
NoiseSpawnFinder radial search (512-step to 2048, then 32-step to
512) over spawn_target fitness, 11x11 spiral + PlayerSpawnFinder
subset; seeds 1/42/12345/-7 spawn at y 70/71/136/70 (above sea
level, solid below). Host timing (release, this machine, not a phone
claim): 1 chunk 74ms, 5x5 chunks 1.83s (vs 3.72s point sampling one
chunk in C3a). C3 verdict: PARTIALLY_COMPLETE — fill/surface/spawn
scope done, but fluids, biome selection, carvers, structures,
features deferred (UNIMPLEMENTED.md). Phase 8 PARTIALLY_COMPLETE
(8.1-8.6, 8.12 partial; 8.7-8.11, 8.13 not started). No APK rebuild
in C3b. Host tests 122 passed.

## Phase 0 subphases

| ID | Subphase | Status |
|---|---|---|
| 0.1 | Artifact identification, client/server/merged classification, version metadata, checksum, and provenance | COMPLETE |
| 0.2 | Java runtime and external library/dependency identification | PARTIALLY_COMPLETE |
| 0.3 | Mapping discovery and exact mapping-version validation | PARTIALLY_COMPLETE |
| 0.4 | Decompiler/toolchain inspection and reproducible setup | PARTIALLY_COMPLETE |
| 0.5 | Complete JAR entry inventory: classes, resources, metadata, service files, and other entries | COMPLETE |
| 0.6 | Complete class/member inventory, including nested, anonymous, synthetic, bridge, and generated classes | COMPLETE |
| 0.7 | Original package tree and exact Rust destination mapping | COMPLETE |
| 0.8 | Class/member/resource dependency graph and initialization/call-order analysis | PARTIALLY_COMPLETE |
| 0.9 | Client feature/system map derived from actual code and resources | PARTIALLY_COMPLETE |
| 0.10 | Initial ledger, unknowns, exclusions, risk register, and audit report | COMPLETE |

Parent Phase 0 status is computed from children: PARTIALLY_COMPLETE.

## Phase 1 (B1, 2026-12-30)

1.1, 1.2, 1.3, 1.6, 1.7 PARTIALLY_COMPLETE with evidence in
phase-ledger.json (crate `mcrust`, 120-class mirrored layout, harness
tests green, clippy/fmt clean, Android lib type-check green).
B5 moved 1.4 (PipelineError + java_compat panics + panic hook; no
unified exception hierarchy — Phase 2.9), 1.5 (log foundation) and
1.8 (docs + gate/ledger workflow) to PARTIALLY_COMPLETE, conservatively.
Parent Phase 1: PARTIALLY_COMPLETE (all 8 subphases partial, none
complete).

## Phase 2 (B2, 2026-12-30)

2.1 (numeric conversions/overflow/div-rem), 2.2 (float semantics),
2.7 (RNG/seed handling) PARTIALLY_COMPLETE with evidence in
phase-ledger.json; other Phase 2 subphases NOT_STARTED.
Parent Phase 2: PARTIALLY_COMPLETE. Phases 3–18 NOT_STARTED
(Phase 5 stays NOT_STARTED: Mth alone does not start 5.1
vector/coordinate types). 224 subphases total.

## B3 platform shell (2026-12-30)

Decision: raw GLES 3.0 FFI + plain Java Activity/GLSurfaceView + raw JNI,
zero external crates (evidence + rejected wgpu/glow/macroquad/miniquad/
ash in DECISIONS.md; shell/touch design in ANDROID.md). Signed
McRust_0.1.0.apk (336,343 B, arm64-v8a, minSdk 24/targetSdk 34, no
permissions) built by android/build-apk.sh and host-audited (BUILDING.md);
device run pending Jayson. Host tests 39 passed. Phases 3, 13, 16 now
PARTIALLY_COMPLETE from conservative subphases (3.5/3.6/3.7, 13.1/13.2,
16.1/16.2/16.3/16.4 — see phase-ledger.json); Phase 14 stays NOT_STARTED
(touch is design-only). Class counts unchanged: 16 TESTED_PARTIAL,
11,745 INSPECTED, parity none.

## B4 official asset pipeline skeleton (2026-12-30)

`src/platform/` (assets/json/sha1, zero external crates): manifest →
metadata → asset index resolution, `Fetcher` trait + in-memory
fetcher, retry policy (transient only), verified content-addressed
cache (`indexes/<id>.json`, `objects/<first2>/<hash>`), atomic writes,
cache revalidation + corrupt quarantine, storage quota, missing
reported as error. Host transport: `tools/fetch_assets.py` (urllib,
official-host allowlist). Live check 2026-12-30: official
manifest→metadata→index-36 chain verified, index cached outside
source (`~/.cache/mcrust/assets`), 5,404 objects / 485,408,223 unique
bytes; **live index SHA-1/totalSize differ from the audit snapshot**
(da4a23ff…/485,408,223 vs 0ce67b61…/485,393,412) — ASSETS_AND_DATA.md.
No asset objects downloaded; no on-device download; INTERNET still
absent from the APK (340,439 B rebuilt, zero permissions, DECISIONS.md
B4). Host tests 58 passed. Phase 4 now PARTIALLY_COMPLETE from
4.2/4.3/4.4/4.5/4.8/4.9 (skeleton-level, see phase-ledger.json);
4.1/4.6/4.7/4.10 NOT_STARTED. Class counts unchanged.

## B5 diagnostics/logging + ledger workflow (2026-12-30)

`src/platform/log.rs` (zero external deps): Level
Error/Warn/Info/Debug/Trace, target tags, atomic global filter
(default Info; macros skip argument evaluation when disabled), `Sink`
trait — stderr host, Android logcat via liblog FFI (tag
`McRust/<target>`), MemorySink capture — optional monotonic `+Nms`
timestamp, `log_error!`/`log_warn!`/`log_info!`/`log_debug!`/
`log_trace!` macros. Panic hook: captures payload+location+thread,
logs at Error (`panic` target), keeps `last_panic`, writes a
last-panic record file at a configurable path (host `MCRUST_PANIC_LOG`;
Android installed with no path until cache dir wiring in C, so no
device crash file is claimed), chains previous hook. Wired in the
main harness and Android surface-created (B3 shell now logs through
it). Ledger workflow: `tools/gate.py` single command (fmt/build/
test/clippy/Android check+clippy/verify_audit/ledger_check, summary +
nonzero on failure) and `tools/ledger_check.py` (port-ledger counts/
vocabulary/destination uniqueness/TESTED_PARTIAL member accounting,
phase-ledger computed parent statuses, plan-vs-PORT_STATUS B-state
consistency); AGENTS.md gate rule binds every task. Host tests 65
passed (58 + 7 log unit). Lib changed, APK rebuilt: 369,111 B,
apksigner v2+v3 OK, zero permissions, libmcrust.so 349,248 B, copied
to ~/workspace/your_files/; device run still pending. Class counts
unchanged: 16 TESTED_PARTIAL, 11,745 INSPECTED, parity none.

## Final Milestone B summary (2026-12-30)

**Verdict: Milestone B PARTIALLY_COMPLETE.** Every B task definition
(B1-B5) is met with recorded evidence, but the foundation those tasks
prove is itself partial, so COMPLETE would overclaim (master prompt
§1.8/§20.1). Precisely:

| Task | Result | Evidence |
|---|---|---|
| B1 layout | DONE | crate `mcrust`, 120-class mirrored tree, harness green, MinecraftDecompiler not needed (DECISIONS.md) |
| B2 primitives | DONE | java_compat + Mth/RandomSource family, 16 TESTED_PARTIAL, transcription-differential tests |
| B3 shell | DONE (host) | raw GLES 3.0 + Activity/GLSurfaceView + JNI, signed shell APK host-audited; **device run pending Jayson** |
| B4 assets | DONE (host) | pipeline skeleton, live manifest→metadata→index-36 verified, index drift recorded; **no on-device download/INTERNET (C)** |
| B5 diagnostics/ledger | DONE | log.rs + panic hook, gate.py + ledger_check.py, AGENTS gate rule, 65 host tests |

Subphases touched (all PARTIALLY_COMPLETE unless noted; 224 total,
parents computed): Phase 0 (0.1/0.5/0.6/0.7/0.10 COMPLETE;
0.2/0.3/0.4/0.8/0.9 partial), Phase 1 (1.1-1.8 all partial),
Phase 2 (2.1/2.2/2.7), Phase 3 (3.5/3.6/3.7), Phase 4
(4.2/4.3/4.4/4.5/4.8/4.9), Phase 13 (13.1/13.2), Phase 16
(16.1/16.2/16.3/16.4). Phases 5-12, 14, 15, 17, 18 NOT_STARTED.
Classes: 16 TESTED_PARTIAL, 11,745 INSPECTED, 0 parity-verified.

Remaining B partials carried into C: (1) physical-device APK run
(surface/lifecycle/GL strings/logcat on Helio G96); (2) on-device
asset fetch + INTERNET + Android cache/panic-record paths (16.7/16.8);
(3) Phase 0/1/2/3/4/13/16 subphase remainders in phase-ledger.json;
(4) B2 deferred members/family classes (UNIMPLEMENTED.md).

**Next after B was C1** — done 2026-12-30; C2, C3a and C3b done 2026-12-30 (summary at top); C4 next.
Stop before D.

C4 ported classes (TESTED_PARTIAL, parity NOT_STARTED; member
accounting in port-ledger.json `c4_member_accounting`, 31 classes,
94 fields + 258 methods ported): full `world/level/lighting`
package (24 classes: queue-based LightEngine + QueueEntry,
SkyLightEngine, BlockLightEngine, LevelLightEngine,
LayerLightSectionStorage + SectionState/SectionType,
Block/SkyLightSectionStorage + storage maps, DataLayerStorageMap,
ChunkSkyLightSources, LightEventListener, LayerLightEventListener
+ Dummy, DynamicGraphMinFixedPoint + $1, LeveledPriorityQueue + $1,
SpatialLongSet + InternalMap), LightLayer, chunk/DataLayer,
chunk/LightChunk, chunk/LightChunkGetter, and brightness subsets of
Level (SkyBrightness), LevelReader, BlockAndLightGetter. Key finding:
26.4.1 LightEngine is queue-based (decrease/increase FIFO queues),
not a DynamicGraphMinFixedPoint subclass. Starter light properties
traced: opaque blocks dampening 15, oak_leaves 1, glass/air 0,
all starter emission 0 (block light algorithm verified via synthetic
emissive fixture). Integration: LevelLightEngine::light_area
(radius stated by caller; tested radius 0/1 incl. generated 3x3)
and on_block_changed relight path for C7. Evidence:
tools/evidence_c4.py, tests/c4_lighting.rs (16 tests;
transcription-derived, not a Java oracle). Host tests 138 passed
(+1 ignored). Phase 9 PARTIALLY_COMPLETE (9.1-9.5 partial;
9.6-9.11 not started). No APK rebuild (C5).


C5 meshing/rendering (TESTED_PARTIAL, parity NOT_STARTED; member
accounting `c5_member_accounting`, 6 classes: CardinalLighting,
Camera, BlockModelLighter, BlockStateModelSet, ChunkSectionLayer,
SectionCompiler — subset ports, see ledger reasons): starter
blockstate variants + model parent chains/texture refs/rotations
resolved from OG JSON (grass overlay+tint, oak_log axis, glass
force_translucent, weighted rotations/mirrored models); section
meshing 16^3 with OG culling subset, solid/cutout/translucent
passes, CardinalLighting directional shading (0.5/1.0/0.8/0.8/
0.6/0.6) + OG lightmap brightness curve, plains colormap tints
computed from extracted OG colormaps; own DEFLATE/PNG/ZIP decoders
(zero crates; full-jar sweep in workstream: 35,199 entries CRC-ok,
4,011 PNGs decoded). On-device: Java HttpURLConnection downloads
official manifest -> metadata -> client JAR (SHA-1/size verified,
official-host allowlist, progress + tap-retry, INTERNET only
permission), Rust re-verifies + extracts starter data, generates/
lights/meshes 5x5 chunks around spawn (seed 42 proof), GLES 3.0
texture-array atlas draw, frustum-culled sections, drag-look proof.
Host integration: spawn (-32,71,0), 193 sections, 85,048 solid
quads (border walls at loaded-area edge: outside = air). Evidence:
tools/evidence_c5.py, tests/c5_meshing.rs (11), c5_decoders.rs
(12), c5_world_render.rs (1). APK McRust_0.2.0.apk 1,335,767 B,
apksigner v2+v3 OK, arm64, no proprietary entries; device render
UNVERIFIED until Jayson runs it. Phase 13 PARTIALLY_COMPLETE
(13.1/13.2/13.5/13.7-13.13/13.16/13.22 partial).

C6 player physics/collision/camera/input (TESTED_PARTIAL, parity
NOT_STARTED; member accounting `c6_member_accounting`, 15 new
classes + Camera updated): Entity/LivingEntity/Player/LocalPlayer
movement subset with OG constants (gravity 0.08, jump 0.42F,
speed 0.1F, sprint +0.3, sneak 0.3, step 0.6, friction 0.6
starter default, air drag 0.91/0.98, dims 0.6x1.8 eye 1.62,
20 TPS + partial-tick interpolation), AABB vs full-cube starter
shapes with OG axis order + step-up candidates, KeyboardInput/
ClientInput/Input semantics, Android multitouch joystick/look/
JUMP/SNEAK/SPRINT overlay in APK 0.3.0 (INTERNET only permission;
device UNVERIFIED). Player spawns at C3 spawn in the 5x5 area;
invisible wall at area edge (stated scope). Evidence:
tools/evidence_c6.py, tests/c6_player.rs (11 tests;
transcription-derived, not a Java oracle). Phases 10/14
PARTIALLY_COMPLETE.

C7 raycast/breaking/placement/hotbar/inventory (TESTED_PARTIAL,
parity NOT_STARTED; member accounting `c7_member_accounting`
merged with prior tasks, 21 new classes + 8 updated): exact
traverseBlocks DDA + VoxelShape/AABB clip, reach 4.5 strict,
OUTLINE/Fluid.NONE; destroy progress formula with starter
hardness, correct-tool gate (stone/cobblestone wrong-tool by
hand, no drops), bedrock unbreakable, cooldown 5, missTime 10,
rightClickDelay 4, crack stages destroy_stage_0..9 from the
downloaded JAR, targeted outline; placement face-adjacent with
replaceable + entity-collision refusal, oak_log axis by clicked
face, grass snowy rule, leaves persistent/distance, item
consumption; Inventory 36/hotbar 9 with OG add ordering;
survival rules with a granted starter loadout (64 each of nine
starter blocks — stated deviation from OG empty spawn
inventory, DECISIONS.md); deterministic starter loot direct to
inventory (item entities deferred); falling sand subset
(delay 2, gravity 0.04, drag 0.98, landing); edit -> relight ->
dirty-section remesh; touch BREAK hold / PLACE tap-hold /
hotbar tap row + number-key mapping (Android hardware keyboard
not wired). APK 0.4.0, INTERNET only permission; device
UNVERIFIED. Evidence: tools/evidence_c7.py,
tests/c7_interaction.rs (15 tests). Phases 10.11/11.1/11.2/
11.5/11.6 PARTIALLY_COMPLETE.

C8 title/menu/pause/HUD (TESTED_PARTIAL, parity NOT_STARTED;
member accounting `c8_member_accounting`, 17 new classes):
integrated-server decision documented first in DECISIONS.md
(in-process simulation subset; no server thread/packets, Phase
12 NOT_STARTED). Title screen (own McRust logo text, OG splash
from splashes.txt, panorama_0 asset-index download with pan
substitute / menu_background fallback, Singleplayer/Options/
Quit, version + OG credits), SelectWorld (empty list, no fake
saved worlds), CreateWorld (name/seed via Android keyboard
dialog, OG WorldOptions.parseSeed), generating progress from
real chunk build, pause (Back + touch button, tick freeze,
Resume/Options/Quit-to-title honest no-save label), Options
subset wired (FOV 30-110 default 70, sensitivity 0-1 default
0.5, GUI scale auto/1-4; tap-cycle), HUD OG sprites (crosshair
15x15, hotbar 182x22, selection 24x23, counts, selected-item
name 40-tick timer/alpha), ascii font + en_us lang from runtime
assets replacing seven-segment. Hearts/hunger omitted by
decision (no health/food system). APK 0.5.0, INTERNET only;
device UNVERIFIED. Evidence: tools/evidence_c8.py (71 checks),
tests/c8_menu.rs (11 tests). Phase 14.5/14.6/14.7/14.9/14.10/
14.11/14.12 PARTIALLY_COMPLETE. C9 next at the time (save/load); done below.

C9 save/load round-trip (TESTED_PARTIAL, parity NOT_STARTED;
member accounting `c9_member_accounting`, 25 new classes, 31
classes touched): NBT binary format exact for supported tags
(ids 0-12, big-endian, modified UTF-8, heterogeneous-list
wrapping, NbtAccounter quotas/depth), own DEFLATE compressor +
gzip/zlib containers (standard format; compressed bytes differ
from Java Deflater, gzip OS byte 255 vs Java 0), region files
(4096-byte sectors, 8192-byte header, offset/timestamp ints,
compression ids 1 gzip/2 deflate default/3 none; LZ4/custom read
unsupported; external .mcc at >=256 sectors), OG layout subset
(level.dat + level.dat_old, data/minecraft/world_gen_settings.dat seed,
dimensions/minecraft/overworld/region/r.<x>.<z>.mca, players/data/<uuid>.dat + _old,
session.lock subset, options.txt), level.dat Data compound
subset (storage version 19133, DataVersion 5141, spawn compound,
difficulty_settings; singleplayer_uuid and
WorldDataConfiguration omitted), chunk NBT subset (palette
{name/properties} codec, plains biome, heightmaps, light layers
when present, empty entities/block_entities/ticks/structures;
all 24 sections written), player Pos/Motion/Rotation/Inventory/
SelectedItemSlot, options fov/guiScale/mouseSensitivity with
unknown keys preserved. Integration: create saves on entry,
pause quit saves before title (failure stays in pause, world
intact), autosave every 6,000 ticks + save on Android pause
(stated platform policy), SelectWorld lists real saved worlds
(name, last played UTC, folder id; corrupt entries flagged;
first 8 rows), load = generate from seed + overlay saved chunks
in 5x5 radius + relight + restore player/inventory/selected/
time; saved chunks outside radius stay on disk untouched.
Atomic temp+rename writes with _old rotation; corrupt
level/player fall back to _old, corrupt chunk/world errors
surfaced, never silent loss. Android app-private storage
(<filesDir>/saves/<world>/..., <filesDir>/options.txt);
INTERNET only permission. Vanilla-compatibility claim: NBT/
region containers OG format and chunk/level/player/options
OG-shaped for starter-scope content; NOT full vanilla-save
compatibility (non-starter content, fluids, biome selection,
structures, entities, ticks, datapacks, dimensions, datafix
absent/substituted) and vanilla loading a McRust save is
untested. APK 0.6.0; device UNVERIFIED. Evidence:
tools/evidence_c9.py (127 checks), tests/c9_save.rs (13 tests).
Phase 15.1/15.3/15.4/15.5/15.7/15.8/15.9 PARTIALLY_COMPLETE;
15.2/15.6 NOT_STARTED. Milestone D NOT_STARTED.

C10 acceptance (2026-12-31, host PASS, device pending):
tests/c10_acceptance.rs executed end-to-end — 15 steps
PASS (title -> create seed-42 world -> generate/light/mesh
-> spawn (-32,71,0) -> walk 5.53 -> jump +1.25 -> timed
break 16 ticks -> relight/dirty remesh -> oak_log axis=Y
placement -> pause freeze -> save-and-quit -> select/load
-> edits/player/inventory persist -> resume walk 6.22).
One harness bug found+fixed (resume direction into rising
terrain; step height 0.6 correctly blocks; assertion
unchanged). Full gate: ALL CHECKS PASSED, 215 host tests (2026-12-31). World screenshot
McRust_world_seed42.png: host software render of the real
seed-42 mesh (85,048 solid quads) + OG textures, camera
spawn eye yaw -90 pitch 8 — not a phone screenshot.
No shipped-lib change in C10 (test/docs/tooling only), APK
stays 0.6.0; source zip refreshed to include C10 harness/
docs/tooling, keystore inside, exclusions verified:
McRust_0.6.0-source.zip 5.6 MB, 713 files (hash in delivery report). Record: ACCEPTANCE_FIRST_PLAYABLE_BASE.md.
Milestone C verdict: PARTIALLY_COMPLETE (host acceptance
pass, Jayson device acceptance pending); D NOT_STARTED,
only on Jayson's go.

G1 exact-OG GUI expansion (2026-12-31, Jayson-ordered;
TESTED_PARTIAL, parity NOT_STARTED; member accounting
`g1_member_accounting`, 22 new classes, 30 touched):
TitleScreen full OG normal-menu set/order/layout
(Singleplayer/Multiplayer/Minecraft Realms 200x20 rows,
friends/language/accessibility 20x20 icon row,
Options/Quit 98x20, splash/version/copyright, own McRust
logo; Multiplayer/Realms/friends/language/accessibility
present-but-disabled, greyed + non-activating).
SelectWorldScreen OG header/search/footer (header 49,
footer 60; Play/Create 150, Edit/Delete/Re-Create/Back 71;
OG enablement), real saved-world list (36-high rows,
270 wide, 32 icon slot, name / folder + date / gamemode+
commands+version info line), search filter functional
(name-or-id), scroll + drag + scrollbar functional,
tap-select, double-tap/icon-tap join, EditWorld rename
functional (folder id unchanged), Delete via OG
ConfirmScreen + real recursive deletion, Re-Create
present-but-disabled, empty list auto-opens CreateWorld
(OG handleNewLevels; no fake empty-state text).
CreateWorldScreen OG Game/World/More tabs (MenuTabBar
24 high, footer Create/Cancel 150): name, gamemode cycle
Survival/Creative selectable (Hardcore in OG order,
present-but-disabled/skipped), difficulty cycle
Peaceful/Easy/Normal/Hard, allow-cheats on/off (OG
creative-default ON), seed, world type/customize +
generate-structures/bonus-chest switches + More-tab
game rules/experiments/datapacks present-but-disabled.
Settings persist: level.dat GameType/difficulty/
allowCommands/version + world_gen_settings seed/
generate_structures/bonus_chest; creative worlds store
gamemode and load without crash (survival rules interim
until G5 wires creative abilities/inventory; difficulty/
cheats/structures/bonus stored, consumers absent).
Touch: tap-on-release, list drag scroll, text fields via
Android keyboard dialog (prefilled). GUI scale: OG gui
units, platform factor auto ~480x270 or explicit 1-4.
Assets runtime-extracted only (whitelist EXTRACT_VERSION
4, 37 files, 28 GUI textures). No APK bump (G4 ships
0.7.0); Android check+clippy in gate suffices; device
UNVERIFIED. Evidence: tools/evidence_g1.py (159 checks),
tests/g1_gui.rs (9 tests; 224 host tests total, full gate
ALL PASS 2026-12-31). Phase 14.5/14.6/14.11/14.15/
14.16 PARTIALLY_COMPLETE (updated); 14.1-14.4 audio,
14.8 inventory, 14.14 remain NOT_STARTED. G2 done below.

G2 exact-OG Options tree (2026-12-31, Jayson-ordered;
TESTED_PARTIAL, parity NOT_STARTED; member accounting
`g2_member_accounting`, 28 new classes): OptionsScreen
grid (FOV + Online sub-header, skin/sounds/video/
controls/language/chat/packs/accessibility/telemetry/
credits; no Difficulty button in 26.4.1 OptionsScreen —
difficulty is WorldOptionsScreen from Pause, apply
writes level.dat), all sub-screens with wired-live
(FOV/sensitivity/GUI scale/gamma/render distance capped
at radius 2/bobView stored for G11/invert axes),
stored-no-consumer (volumes/skin/chat/accessibility/
controls/online toggles) and present-but-disabled
tiers (DECISIONS.md G2). Language en_us only, built-in
pack only, telemetry screen with disabled links and no
collection. Evidence: tools/evidence_g2.py (100
checks), tests/g2_options.rs (10 tests; 234 host tests
total, full gate ALL PASS 2026-12-31). No APK bump.

G3 survival systems + HUD exact OG (2026-12-31,
Jayson-ordered; TESTED_PARTIAL, parity NOT_STARTED;
member accounting `g3_member_accounting`, 8 new classes
+ 7 touched, 449 TESTED_PARTIAL): real survival state
traced OG — health 20 (MAX_HEALTH attr), FoodData
20/5.0 saturation/exhaustion/tickTimer with exact
drain/fast+slow regen/starvation difficulty floors,
peaceful tickRegeneration, XP level/progress/total/
score with exact piecewise thresholds (no XP gain
sources yet; nothing grants fake XP), armor value 0
starter, fall damage floor(fall+1e-6-3), damage-
cooldown window (>10 excess only, hurtTime 10),
exhaustion wired for sprint movement/jump/sprint-jump/
block break (0.1*cm*0.01 / 0.05 / 0.2 / 0.005), sprint
food gate >6. Death -> DeathScreen exact layout
(2x title y30, cause y85, score y100 yellow value,
Respawn/Title 200x20 at h/4+72/+96, 20-tick button
delay, red gradient, title-confirm with 20-tick delay),
respawn at world spawn, keepInventory false clears
inventory/XP/score (item-entity drops deferred).
HUD exact OG: hearts container/full/half (+hardcore,
blinking, low-health wobble), hunger full/half/empty
(+hunger variants, saturation shake), armor icons
when >0 above hearts, XP bar 182x5 progress*183 +
level number green outline, hotbar/selection/counts,
crosshair, selected name, air-bubble code path (no
water until G9). Creative/spectator hide hearts/
hunger/XP (canHurtPlayer/hasExperience = isSurvival;
creative abilities G5, survival rules interim).
Persistence: player NBT Health/HurtTime/
AbsorptionAmount/Air/fall_distance/invulnerable_time/
foodLevel/foodTickTimer/foodSaturationLevel/
foodExhaustionLevel/XpP/XpLevel/XpTotal/XpSeed/Score
round-trip with OG read defaults. Assets runtime-
extracted only (whitelist EXTRACT_VERSION 6, +30 HUD
sprites). Evidence: tools/evidence_g3.py (128 checks),
tests/g3_survival.rs (13 tests; 247 host tests total,
full gate ALL PASS 2026-12-31). Phase 10.7 +
14.7/14.10/14.16/15.3 PARTIALLY_COMPLETE. No APK bump
(G4 ships 0.7.0); device UNVERIFIED.


G4 survival inventory + exact pause + GUI screenshots
(2026-12-31, Jayson-ordered; TESTED_PARTIAL, parity
NOT_STARTED; member accounting `g4_member_accounting`,
14 new classes + PauseScreen touched, 463
TESTED_PARTIAL): InventoryScreen exact OG 176x166
panel (runtime-extracted container/inventory.png,
EXTRACT_VERSION 7, whitelist 92 files), 46
InventoryMenu slots in OG order/geometry (result
154,28; 2x2 crafting 98,18; armor 8,8+i*18 inv
39-i; extended 27 at 8,84; hotbar 9 at 8,142;
offhand 77,62 inv40), empty armor/shield icons,
"Crafting" title at 97,6 (no Inventory label, OG),
flat OG steve front projection in portrait rect
26,8..75,78 (stated substitute; 3D player model
G7), recipe-book button present-but-disabled,
recipes deferred (result always empty, crafting
items movable, close returns crafting+carried or
drops overflow). Interactions traced OG: pickup/
place/swap/merge, secondary split ceil-half +
place-one, quick-move exact ranges, hotbar/offhand
swap, throw one/all, outside-click drop, pickup-all
(result excluded); QUICK_CRAFT/CLONE deferred.
Touch: tap primary, long-press 450ms secondary +
tooltip item name, drag pick/place/swap,
double-tap gather, MOVE toggle quick-move, DROP
button; open INV touch button + E, close Back/E;
hardware E/Q/F/1-9/Esc forwarded (Q drop selected,
Ctrl+Q all, F offhand swap). Bounded ItemEntity:
thrown eyeY-0.3, delay 40, look*0.3+0.1, gravity
0.04, ground bounce/friction, merge cap 64,
partial pickup, discard age 6000; flat cube render.
PauseScreen exact 26.4.1 singleplayer: Game Menu
y40, GridLayout 2col padding (4,4,4,0) align
(0.5,0.25), Back 204 paddingTop50, Advancements|
Statistics 98 disabled, centred icon row Friends/
Other Players/Report Bugs/Give Feedback 20
disabled (Other Players OG-disabled singleplayer),
Options|World Options 98, Save and Quit 204. NO
Open to LAN row exists in 26.4.1 PauseScreen (LAN
stays disabled in WorldOptions). Font advance fix:
alpha-only glyph scan (palette transparent pixels
carry white RGB; G4 screenshot eyeball catch).
Screenshots host software render of real GUI draw
data + OG textures from local cache (960x540,
examples/gui_shot_dump.rs + tools/gui_shots.py;
select-world uses a real created+saved seed-42
world), eyeballed + garble fixed, NOT phone:
McRust_gui_title/select_world/create_world/options/
inventory/pause/hud.png in ~/workspace/your_files/.
Evidence: tools/evidence_g4.py (75 checks),
tests/g4_inventory.rs (8 tests; 255 host tests
total). Phase 11.3 + 14.8/14.10/14.16
PARTIALLY_COMPLETE. APK 0.7.0; device UNVERIFIED.

G5 creative mode + CreativeModeInventoryScreen
(2026-12-31, Jayson-ordered; TESTED_PARTIAL, parity
NOT_STARTED; member accounting `g5_member_accounting`,
8 new classes + Abilities/GameType/LocalPlayer/Player/
LivingEntity/MultiPlayerGameMode touched, 471
TESTED_PARTIAL): abilities applied live from gamemode
(GameType.updatePlayerAbilities: creative mayfly/
instabuild/invulnerable, spectator +flying, survival/
adventure clear, mayBuild=!restricted); World Options
personal gamemode applies live, default gamemode
persists separately, create/load apply, Hardcore
present-but-disabled. Creative: instabreak immediate +
held repeat destroyDelay 5, no drops, placement no
consume, invulnerable (no fall/hunger/health loss),
fly double-jump toggle (jumpTriggerTime 7, toggle-on
ground jump, landing ends flight), touch JUMP/SNEAK
become FLY UP/FLY DN while flying (vertical
input*flyingSpeed*3), sprint-fly x2 speed, travel
y*0.6. Abilities compound + playerGameType persisted
in player NBT (OG field names/defaults).
CreativeModeInventoryScreen exact OG 195x136, all 14
tabs verified 26.4.1 (Building/Colored/Natural/
Functional/Redstone/Hotbar/Search top; Tools/Combat/
Food & Drinks/Ingredients/Spawn Eggs/Operator/
Survival Inventory bottom), 26x32 tab sprites/icons,
9x5 grid + scrollbar (ItemPickerMenu scroll math),
search box 82,6 80x9 maxLength 50 filtering starter
names, hotbar row, destroy slot 173,112, tab/slot
tooltips, OG pick semantics (grow/shrink/max/swap/
clone/throw/quick-move-clear/locked placeholder),
survival tab OG wrapper geometry (armor/offhand/
extended/hotbar, delegates InventoryMenu). Starter
contents OG accept order: Building oak log/planks/
stone/cobblestone, Colored glass, Natural grass/dirt/
sand/stone/oak log/oak leaves/bedrock, Search dedup
union 10; Functional/Redstone/Tools/Combat/Food/
Ingredients/Spawn Eggs/Operator honestly empty
(non-starter reserved), saved-hotbar tab locked paper
placeholders only. Assets runtime-extracted only
(EXTRACT_VERSION 8, whitelist 139 files, 140 GUI
textures). Screenshots host software render of real
draw data + OG textures (960x540), eyeballed, NOT
phone: McRust_gui_creative_building.png +
McRust_gui_creative_search.png in ~/workspace/
your_files/. Evidence: tools/evidence_g5.py (189
checks), tests/g5_creative.rs (11 tests; 266 host
tests total). Phase 10.3/10.4/10.11 + 11.3 + 14.8/
14.16 + 15.3 PARTIALLY_COMPLETE. APK 0.8.0; device
UNVERIFIED. G6 done below.

G6 better downloading screen (2026-12-31,
Jayson-ordered; platform bootstrap UI, no new OG
classes, 471 TESTED_PARTIAL unchanged): full-screen
dirt background — OG menu_background/dirt tiling
darkened (0.55 tint, as OG screens) + OG ascii font
whenever extracted assets exist locally, including
relaunch (nativeBootstrapCache loads cached GUI assets
before Java re-verifies manifest/JAR) and post-extract
loading. First launch ever has no OG texture/font on
device and menu_background/dirt/font are NOT in asset
index 36 (verified tools/evidence_g6.py), so no early
small fetch is possible; until extraction completes a
procedural dirt-brown fallback tile + own 5x7
monospace font render instead, labelled in the log
("procedural dirt fallback"), never claimed as OG.
Terminal log panel: real events only, Java -> Rust via
JNI nativeDownloadEvent (fetching manifest + received
size/version count, resolving 26.4.1 metadata + SHA-1
verified, client JAR size/SHA-1 prefix, cached-JAR
check result, downloading bytes, SHA-1 verify OK,
asset index/panorama, Rust extracting N files + ready),
[mm:ss.t] elapsed stamps, kind colours, auto-scroll,
cap 200 lines. Progress bar OG-style bordered/green:
real byte counts only (percent floored + MB + EMA
speed when measurable); indeterminate phases
(manifest/metadata/verify/extract/loading) show an
empty track + phase label — the old animated fake
indeterminate fill is removed. Error state: exact
exception class+message in red, offline/timeout hint
when recognisable, tap to retry; retry Range-resumes
the partial .tmp when the server answers 206
(restart-from-scratch stated in log on 200), verified
cache files reused, corrupt partial discarded after
SHA-1 mismatch. Generating screen reuses the same
component with real chunk counts (generating terrain
chunk X/25, lighting N chunks, meshing section X/Y)
and real fraction. Java overlay retired except
library-load/non-download failures. Screenshots host
software render (960x540, mid-download fixed-clock
fixture, real-format log/bar; fixture sizes/times are
illustrative, format/state machine real): OG-asset
rendering McRust_gui_download.png + first-launch
fallback McRust_gui_download_fallback.png in
~/workspace/your_files/, eyeballed (tiny-font g glyph
fixed). Evidence: tools/evidence_g6.py (45 checks),
tests/g6_download.rs (8 tests). Phase 4.2/4.3/4.4/
4.8/4.9 + 14.7/14.16 + 16.1/16.2/16.7/16.8
PARTIALLY_COMPLETE (updated). APK 0.9.0; device
UNVERIFIED. G7 done below.


G7 OG render-distance fog + player model + first-person
hand + lighting exact (2026-12-31, Jayson-ordered, check
OG; 26 new TESTED_PARTIAL, 497 total): FogRenderer/
FogData/AtmosphericFogEnvironment plains-day subset —
render start/end from render distance (span
clamp(blocks/10,4,64)), environmental 0..1024, sky/cloud
ends, fog/sky colour srgbLerp, fog.glsl environmental
spherical + render-distance cylindrical max, non-improved
path exact (improved fog deferred/disabled). Video
renderDistance wired: OG option 2..32 preserved,
effective radius capped at 3 chunks (7x7=49) as stated
Helio G96 perf guard (host seed42 radius3 146,566 quads
vs radius4 221,356; examples/g7_perf.rs, no phone FPS
claim). Real chunk streaming around player: initial
radius-2 prepare centred on spawn/saved player, then
budgeted 1 load + 4 section meshes + 4 unloads per frame,
generate/light/mesh, unload beyond radius, invisible
wall removed (physics pauses while player chunk streams
in), saved chunks overlay streamed area via region
loader, edits retained on unload and saved. Fog end
48 blocks at cap hides loaded edge. Player model: Steve
wide geometry/UV/overlay from runtime texture (slim
geometry implemented/tested, selected only with slim
skin), walk swing, sneak pose, attack swing, head
yaw/pitch, F5 first/third-back/third-front touch+key,
shadow blob (entityShadows live). First-person hand:
arm swing/equip height/bob subset (full bob G11), held
block 3D OG model/display transform main+off hand,
attack timing/itemUsed dip, hand FOV 70 separate +
depth clear. Lighting: smooth lighting + AO
BlockModelLighter cubic per-vertex blend/AO levels
(ambientOcclusion live, partial-face weighted deferred),
lightmap day/night skyDarken+gamma exact lightmap.fsh
math, day timeline sky/fog colour, sun/moon phases/
stars/sunrise subset (star cap 400 stated, sky occluder
deferred). Screenshots host software render eyeballed
NOT phone: McRust_g7_fog.png, McRust_g7_third_person.png,
McRust_g7_hand_oak_log.png, McRust_g7_hand_grass.png,
McRust_g7_smooth_before/after/closeup.png in
~/workspace/your_files/. Evidence: tools/evidence_g7.py
(80 checks), tests/g7_fog_streaming.rs (5) +
g7_lighting.rs (5) + g7_model_hand.rs (6). APK 0.10.0
(versionCode 10) + source zip keystore inside; device
UNVERIFIED pending Jayson G96 run. G8 not started.

G8 OG world generation, starter palette (2026-12-31,
Jayson-ordered, check OG; 33 new TESTED_PARTIAL, 530
total): real biome system — Climate quantization/
distance/fitness + R-tree (19 children/node, brute-force
verified), OverworldBiomeBuilder transcription (7,595
parameter points, 57 possible biomes), MultiNoiseBiomeSource
overworld preset, quart noise-biome storage, BiomeManager
zoom/fiddle (SHA-256 obfuscateSeed vectors verified) into
16^3 section biome storage, 68 biome JSON from the JAR
(registry order, the_void 0, plains 1), per-biome grass/
foliage tints (colormap + overrides + swamp/dark-forest
modifiers) and camera-biome sky/fog attribute colours;
fixed plains removed. Carvers exact: cave,
cave_extra_underground, canyon (mask from 17x17 source
chunks, protected top 7, aquifer interaction in fill;
fluid results omitted-counted, water G9). Features:
FeatureSorter OG topological order (197 placed features
reachable from overworld biomes, step counts
[0,4,6,4,4,0,55,11,3,109,1]), all 15 placement modifier
types from JAR JSON with OG RNG order, decoration/feature
seeds exact; oak + fancy oak trunk/foliage exact,
birch/jungle trees mapped to oak with exact placer
parameters, ore geometry/RNG exact with outputs
substituted stone counted by OG id (ore_dirt exact dirt),
disk geometry exact, freeze-top-layer decisions exact
(grass snowy=true; snow layer/ice omitted-counted),
springs/lava lake/vegetation/other species omitted-
counted by configured id. Surface rules: full overworld
graph (39/44 rule files reachable) across real biomes
incl. temperature condition and eroded-badlands/
frozen-ocean extensions; non-starter outputs substituted
stone counted, deepslate gradient evaluated. Structures
deferred (73 structure files audited, no fake villages).
Spawn: climate spawn-target fitness + spiral +
PlayerSpawnFinder over fully generated chunks (seed 42
spawn -32,71,0 dark_forest). Chunk status order stated
(empty -> structure_starts -> structure_references ->
noise_biomes -> biomes -> terrain -> features ->
initialize_light -> light -> spawn -> full; carving mask
inside terrain). Determinism chunk-alone == grid (blocks
+ biomes + counts) tested; seed-42 biome distribution,
cave + tree presence, desert sand, snowy freeze tests.
Screenshots host software render eyeballed NOT phone:
McRust_g8_forest_oak.png (seed 42 spawn, dark_forest),
McRust_g8_desert.png (seed 42 chunk -100,-104, desert),
McRust_g8_snowy.png (seed 42 chunk 301,48, snowy_plains)
in ~/workspace/your_files/. Evidence:
tools/evidence_g8.py (51 checks), tests/g8_biomes.rs (6)
+ g8_worldgen.rs (7). APK 0.11.0 (versionCode 11) +
source zip keystore inside; device UNVERIFIED pending
Jayson G96 run. G9 not started.

G9 water + exact water physics (2026-12-31,
Jayson-ordered, check OG; 13 new TESTED_PARTIAL, 543
total, 11,218 INSPECTED): fluid registry empty/water/lava exact (lava
registry only, G10 not started), FluidState
source/flowing 1-7/falling, FlowingFluid spread exact
(tick delay 5, drop-off 1, slope-find 4 hole-seeking,
infinite source 2+, scheduled neighbour ticks),
waterlogged oak leaves (glass not waterloggable as OG),
sand falling into/through water, replaceability.
Worldgen oceans/rivers/aquifers/springs place real
water, sea level 63 (top water block y=62); lava
omitted-counted stated; ice/snow palette omitted-
counted now firing over real water (water stays).
Player: swim sprint pose 0.6/eye 0.4 + speed, buoyancy/
drag 0.8 (sprint 0.9), sinking, jump-out 0.3, current
push flow vector scale 0.014, breathing 300, drowning
damage 2.0, underwater fog -8/96 biome colour,
bubbles HUD wired real, splash deferred stated.
Rendering: surface height levels, animated still/flow
mcmeta (frametime 2/1), translucent, biome water tint,
underwater overlay. Water bucket pick/place traced +
implemented, creative Tools tab bucket then
water_bucket OG order. Lighting dampening 1 underwater
decay exact. Tests tests/g9_water.rs (13) + evidence
tools/evidence_g9.py (52 checks). Screenshots host
software render eyeballed NOT phone:
McRust_g9_river.png, McRust_g9_waterfall.png
(constructed fixture, labelled), McRust_g9_underwater.png
in ~/workspace/your_files/. APK 0.12.0 (versionCode 12)
+ source zip keystore inside; device UNVERIFIED
pending Jayson G96 run. G10 lava not started.
G9 bugfixes (Jayson reports, same delivery): grass side
overlay Cutout layer + LEQUAL depth (coplanar fringe was
patchy under Solid/LESS); water corner heights OG exact
(no 0.8889 clamp, heightSelf>=1 corners 1.0 — falling
column gap stripes/black fixed); decoration spill into
loaded neighbours (border trees complete; chunk-alone
truncated counted); weighted variants OG exact
(Mth.getSeed + SingleThreadedRandomSource.nextInt,
dirt/sand/grass rotations, stone/bedrock mirrored);
touch buttons OG widget/button nine-slice (held
highlighted), joystick dark translucent base/ring/knob/
deadzone+sprint rings/fade idle; title CubeMap panorama
0..5 asset-index hash-verified (dirt fallback stated),
FOV85 spin 2deg/s overlay, user MC RUST logo image in
OG 256x44 box, splash -20deg yellow pulsing; item icons
isometric block models (gui rotation/shading, leaves
#48b518 + grass #7cbd6b tints) flat buckets, nearest
sampling. Tests tests/g9_bugfixes.rs (6). Screenshots
McRust_g9_{river,waterfall,underwater,grass,tree,
variants,title,hud,icons}.png host renders eyeballed.
GUI exactness audit (Jayson): Title full OG set verified
in code+host shot 1280x720 (Singleplayer/Multiplayer-
disabled/Realms-disabled/icon row friends-disabled+
language+accessibility/Options98/Quit98, topPos gh/4+48,
200x20 spacing24, logo 256x44 box, splash -20deg,
version BL copyright BR, panorama FOV85 spin2deg/s
overlay; host shot earlier simplified 3-button was the
defect, game code already full set). HUD: right-thumb
cluster BREAK/PLACE/JUMP main SPRINT/SNEAK/F5 smaller,
joystick r=0.11h translucent, hotbar/hearts/hunger/XP
OG relative, INV/pause top-right, crosshair centre;
host HUD over river world 1280x720. Icons OG gui
projection exact silhouette 14.14x15.73/16 shades
top1.0 left0.8 right0.6 nearest. Other screens
(select/create/options/pause/inventory/creative/
download) code-audited vs traced coords from G1-G8
evidence; not re-rendered this pass (stated, not
asserted exact). Sand column undermine fix: neighbour
schedule on fall spawn; test column sinks through water
lands stacked. Black river patches = cave sky-light 0
ambient #0a0a0a OG, water blue continuous.

## G10 lava (2026-12-31)
Overworld slow lava exact (dimension_type/overworld has
no fast_lava; nether fast branch recorded unreachable):
tick delay 30, drop-off 2, slope-find 2, flow scale
0.0023333, flat spread amounts 6/4/2 dry at 4, no
infinite source (lava_source_conversion default false),
spread-delay x4 quirk, hole priority, falling lava,
canBeReplacedWith cutoff 0.44444445 by water. Lava
block id 38 LEVEL 0-15 emission 15 random-ticking
replaceable no collision; animated lava_still (20
frames ping-pong frametime 2) + lava_flow (frametime 3,
32->16 downscale stated) solid layer untinted emissive
through block light. Worldgen real: aquifer/global
lava below y=-54 (seed 42 chunk (-1,-3): 260 lava
blocks, 259 carved below -54), spring_lava_overworld
placed (20 attempts/chunk), lake_lava LakeFeature
exact ellipsoid/boundary/stone barrier; lava no longer
omitted-counted. Interactions exact: lava source +
water neighbour -> obsidian (id 237), flowing lava +
water -> cobblestone, lava flowing down into water ->
stone, water above lava -> obsidian, water below only
does not convert. Obsidian strength 50/1200
immoveable, requires correct tool (needs_diamond_tool;
no diamond pickaxe in starters, hand drops nothing),
loot itself, natural tab after stone, isometric icon
no tint shades top1.0/left0.8/right0.6. Lava bucket
1153 pick/place exact, tools tab bucket/water_bucket/
lava_bucket OG order, flat icon. Player: lava damage
4.0 + ignite 15s (300 ticks), onFire 1.0 every 20
ticks after leaving, water extinguishes, drag 0.5
shallow vertical 0.8 gravity/4 jump-out 0.3 no swim
pose, current push slow scale, fall multiplier 0.5,
in-lava fog #991900 0.25..1.0, fire overlay fire_1
alpha 0xE5 (rotateY simplified stated). Save/load lava
LEVEL states + player Fire short. Deferred stated:
fire spread, particles/sounds/fizz (G12 sounds),
concrete powder absent from starter palette, basalt/
brittle-ice, dripstone, lava bucket cooking fuel,
gamerule editing, spring_lava_frozen cannot place
(palette-omitted valid blocks). Tests
tests/g10_lava.rs (16) + evidence
tools/evidence_g10.py (70 checks). Screenshots host
software render eyeballed NOT phone:
McRust_g10_lavapool.png + McRust_g10_obsidian.png
(constructed fixtures, labelled), McRust_g10_inlava.png,
McRust_g10_cave.png (real worldgen deep lava) in
~/workspace/your_files/. APK 0.13.0 (versionCode 13)
+ McRust_0.13.0-source.zip keystore inside; device
UNVERIFIED pending Jayson G96 run. G11 bobbing and
G12 sounds not started.

## G11 bobbing + movement feel + animations (2026-12-31)
Exact OG traced from decompiled 26.4.1 Camera,
GameRenderer, ClientAvatarState, AbstractClientPlayer,
LocalPlayer, Player, Avatar, Pose, LivingEntity,
HumanoidModel, AnimationUtils, AvatarRenderer,
LivingEntityRenderer, FirstPersonHandsAndItems(+Renderer),
SwingAnimation(Type), OverlayTexture (evidence
tools/evidence_g11.py, 114 checks). View bob: tBob =
min(0.1, horizontal speed) on ground/not dead/not
swimming (sprint saturates same cap, phase faster via
walkDist horizontal*0.6), bob lerp 0.4, bobView
translate sin(walk*pi)*bob*0.5 / -abs(cos*bob), rotZ
sin*bob*3, rotX abs(cos(walk*pi-0.2)*bob)*5, composed
bobHurt then bobView iff options.bobView (G2 stored,
now wired live), applied proj*bob for world and same
stack for hand. NO landing dip in OG (verified; bob
decays airborne, ramps on ground — nothing invented).
Hurt tilt sin((hurtTime/10)^4*pi)*-14*damageTiltStrength
with hurtDir rotation, death roll 40-8000/(min(death,20)
+200), red flash OverlayTexture 0xB2FF0000 mix on avatar
model (held item NO_OVERLAY), walkAnimation setSpeed
1.5 on full hurt. FOV: getFieldOfViewModifier sprint
1.15 (attribute 0.13/0.1), flying x1.1, fovEffectScale
lerp; Camera fovModifier/eyeHeight smoothing 0.5,
clamp 0.1..1.5, calculateFov cap 135, death zoom
(1-500/(d+500))*2+1, water/lava x0.85714287, HUD FOV
70 same modify. Sneak: pose dims standing 1.8/eye1.62,
crouch 1.5/1.27, swim/crawl 0.6/0.4, dying 0.2; Player
updatePlayerPose fit checks (forced crouch, forced
crawl), camera eye glide smoothed; sneak edge back-off
maybeBackOffFromEdge 0.05 steps exact. Swim: pose-driven
swimAmount +-0.09, HumanoidModel 26-cycle swim arms
(phases 14/22, quadratic update, swinging arm excluded),
leg flutter 0.3, head rotLerp to -pi/4, AvatarRenderer
body rotX lerp to -90(-xRot in water) + translate
(0,-1,0.3). Attack swing WHACK duration 6 restart gate
ticks 1..3, hand equip heights 0.4/tick swap below 0.1
(G7 verified, regression-tested), idle sway bobModelPart
0.09/0.067/0.05, third-person walk/sprint/sneak/swim/
attack limb formulas walkAnimation+attackTime, death
fall sqrt((deathTime-1)/20*1.6) cap1 rotZ*90, deathTime
ticks behind DeathScreen (world sim frozen stated).
Item-use scope stated: bow-draw/spyglass FOV branches
transcribed but unreachable; eat/brush/shield/spear/
crossbow/map transforms deferred (no starter item has
use duration). Deferred: cape render (cloak state
exact), passenger/fall-flying/spin-attack/sleeping/
blocking arm poses, hurt sound/particles (G12 sounds
not started), environmental hurtDir 0 (no attacker
source), CameraAnimState starts converged stated.
Tests tests/g11_bobbing.rs (17). Screenshots host
software render eyeballed NOT phone:
McRust_g11_walk_bob_a.png + McRust_g11_walk_bob_b.png
(opposite bob phases), McRust_g11_sprint_fov.png
(FOV 80.5), McRust_g11_sneak.png, McRust_g11_swing_mid.png
in ~/workspace/your_files/. APK 0.14.0 (versionCode 14)
+ McRust_0.14.0-source.zip keystore inside; device
UNVERIFIED pending Jayson G96 run.

## G12 OG sounds (2026-12-31)
Final G1-G12 batch task. Runtime sounds.json +
.ogg from official Mojang asset index 36,
hash/size-verified cache, nothing proprietary
embedded: sounds.json 656,035 bytes (2,049 events)
+ 60 wired SFX events / 150 unique .ogg /
4,077,526 bytes downloaded first launch with real
download-screen counts/progress; music.menu/game/
creative 42 unique tracks / 133,539,628 bytes
download on demand when MusicManager selects a
track (stated subset; OG launcher fetches the full
index up front). Sound download failure is non-fatal
with stated silent fallback + retry next launch.
Wired: starter block sound sets stone/grass/gravel/
wood/sand/glass break/place/hit/step/fall exact
events + volume/pitch formulas (water/lava noSound),
UI button click 0.25, player hurt/drown/on-fire/
death, small/big fall + block fall, splash/high-
speed splash/swim, underwater enter/exit/loop fade/
additions, water ambient, lava ambient/pop/fizz,
bucket fill/empty, generic burn/extinguish, item
pickup, XP levelup producer + orb-pickup drain
(no XP orb source), cave mood ambient, menu/game/
creative music selection (dimension defaults),
MusicManager delays/frequency/replace/fade, G2
Master/category sliders live (category*master),
weighted/type=event sounds.json resolution, pitch
clamp 0.5..2, LINEAR distance attenuation +
stereo pan adaptation. Playback: Android Java
SoundPool short sounds, MediaPlayer stream/loop/
music; pause except music/UI; app pause/resume.
Deferred stated: biome music overrides (44),
nether ambient loop/additions/mood, credits/end/
end-boss/underwater music, XP orb entities/source,
splash/lava/water particles, now-playing toast,
options sound preview, combination/muffled/amethyst
step sounds, fire/weather/mob/record/voice and
other no-starter-source events, exact OpenAL
HRTF/panning. Tests tests/g12_sounds.rs (19) +
evidence tools/evidence_g12.py (182 checks).
17 new TESTED_PARTIAL classes (572 total).
APK 0.15.0 (versionCode 15) +
McRust_0.15.0-source.zip keystore inside in
~/workspace/your_files/. Audio/device UNVERIFIED
pending Jayson Helio G96 test (UI click, block
actions/step, hurt/fall, splash/swim/underwater,
lava pop/fizz, cave, menu/game/creative music,
sliders, pause). Nothing beyond G12 started.

H finisher icon/portrait fixes (2026-12-31): OG
SlotWidget highlight back/front sprites replace the
invented white fill (device + host), host carried
stack emits device icon faces, flat icon fallbacks
removed, bucket GUI textures registered, portrait
renders held items (ItemInHandLayer) with an idle
host fixture, +2 tests in tests/h_gui.rs.
DELIVERED 2026-12-31 (write-capable retry run):
full gate ALL CHECKS PASSED, 448 host tests
(fmt/build/test/clippy/Android check+clippy/
verify-audit/ledger-check). Fixes in that run, no
assertions weakened: unused-mut in portrait widget,
missing MeshWorld trait import in android/mod.rs
(10 Android errors), foundation PORTED set +
port-ledger corrected for 12 classes that were
TESTED_PARTIAL in source but INSPECTED in the
ledger (10 H new: LevelRenderer, BiomeColors,
Particle, SingleQuadParticle, TerrainParticle,
ParticleEngine, ExplodeParticle, ParticleStatus,
ExperienceOrb, CombatRules; 2 G8 corrections:
PlacementContext, Feature; 584 TESTED_PARTIAL /
11,177 INSPECTED, conservative member accounting),
verify_audit exact set extended with H, and the
perf_determinism seed-42 chunk hash re-pinned
(mid-H pin predated dappled/feature additions;
chunk now places 44 short_grass, water/lava/placed
counts unchanged, determinism holds).
GUI screenshots regenerated (gui_shot_dump +
gui_shots.py, host software render, NOT phone) and
inventory/icons eyeballed: McRust_gui_inventory.png
+ McRust_gui_icons.png (also McRust_h_ copies) in
~/workspace/your_files/. APK 0.16.0 (versionCode
16, 2,777,559 B, apksigner v2+v3 OK, arm64-v8a,
INTERNET only permission, .so hash differs from
0.15.0) + McRust_0.16.0-source.zip (keystore
inside, no JAR/assets/decompiled/research/target)
in ~/workspace/your_files/. Device UNVERIFIED
pending Jayson Helio G96 test.

0.16.1 device-bug fix (2026-12-31): Jayson's 0.16.0
phone shot showed download-screen ERROR gui texture
assets/m... missing. Root cause: H registered 5 GUI
textures in gui_assets.rs (slot_highlight_back/front,
title minecraft/edition, unknown_server) but never
added them to the client_data.rs extraction whitelist,
so extraction never produced them (fresh or upgraded
installs). Fix: whitelist +5 (170 files),
EXTRACT_VERSION 15->16 so stale extracted caches
re-extract, download log lines word-wrap (full error
path visible, no truncation), regression test
tests/h_extract.rs (programmatic gui_assets vs
whitelist audit, stale-cache re-extract produces the
5 textures, wrap test). Gate ALL PASS, 451 host
tests. APK 0.16.1 versionCode 17 + source zip
(keystore inside) in ~/workspace/your_files/.
Device UNVERIFIED pending Jayson Helio G96 retest.

Fix batch I stream 1/4 GUI exactness (2026-12-31,
Jayson 0.16.1 device defects 1/5/6/7/9/14 + button
outline addendum; no version/APK bump, final stream
does that): (1) creative icons: root cause was
classification, not projection — 35/49 tab display
items had no item_icon_kind and drew nothing; every
tab item now classified from OG items/*.json model
parents (cube_all/column/bottom_top/leaves/cross),
tab block icons isometric via ItemTabButton item
draw, exact display.gui projection constants
(rotation [30,225,0], scale 0.625), grass/leaves
tints OG. Tooltip now DefaultTooltipPositioner
exact (cursor +12,-12, screen clamp/flip) +
TooltipRenderUtil background/frame nine-slices,
cursor-anchored (was widget-origin, floating
top-right). (5) option labels: CycleButton
NAME_AND_VALUE caption restored ("Clouds: Fancy",
"Chunk Builder: Threaded"; was value-only),
slider/button labels centred margin-2 clipped not
hard-truncated, options list background +
header/footer separators + scrollbar OG
(AbstractSelectionList), list buttons scissor-
clipped by identity so Done no longer overlaps,
pause/options-over-world darkening substitute +
inworld tile (no GLES blur pipeline; deferred),
inventory/creative transparent gradient exact
(AbstractContainerScreen isInGameUi). (6) Create
World: panorama + tab_header_background +
menu_background exact, MenuTabBar geometry,
selected-tab inner menu_background (was black),
header/footer separator segments. (7) Loading:
LevelLoadingScreen exact — panorama + menu tile
(OG is NOT opaque dirt; dirt only fallback when
panorama faces absent), chunk grid colours/size,
200x2 progress bar, no percent text (OG percent
is narration only). (9) dirt/grass icon faces/
tint/shading audited OG, zoom sheet screenshot.
(14) 44 GUI textures registered, extraction
whitelist updated, EXTRACT_VERSION 16->17,
h_extract audit passes. Addendum: button
hover/focus/press outline — widget.hovered was
never set, so *_highlighted sprites never drew;
now wired from cursor + pressed_button touch hold
(AbstractButton/AbstractSliderButton handle/
Checkbox/MenuTabButton highlighted variants; all
sprites already whitelisted, no extra bump).
Ledger: DefaultTooltipPositioner +
TooltipRenderUtil TESTED_PARTIAL (586
TESTED_PARTIAL / 11,175 INSPECTED, 0
parity-verified; tools/update_ledger_i1.py,
verify_audit exact set extended with I1).
Regression tests tests/i_gui.rs (8). Host
screenshots (host render, NOT phone; panorama
sky substitute under exact menu tile host-side):
McRust_i_creative.png, McRust_i_video_settings.png,
McRust_i_options_pressed.png,
McRust_i_create_world.png, McRust_i_loading.png,
McRust_i_icons.png in ~/workspace/your_files/,
eyeballed. Host-verified only; device acceptance
pending Jayson Helio G96 test.

Fix batch I stream 2/4 world rendering exactness
(2026-12-31, Jayson 0.16.1 device defects 2/3/8/12/13
+ render-distance addendum + 14; no version/APK bump,
final stream does that): (2) orange thin line / grey
horizon wall: root causes were the sunrise fan's
uniform vertex alpha (OG buildSunriseFan centre
white(1.0) -> ring white(0.0) gradient) drawn after
terrain, plus render distance capped at 3 (fog end 48
blocks). Fan gradient exact, celestial + occluder now
draw in OG SkyRenderer order before terrain, fog
formulas/colour audited exact (FogRenderer span
clamp(end/10,4,64); RD12 start 172.8/end 192).
Held items: block display scale 0.40 audited exact;
buckets mapped to nonexistent block/bucket (invisible)
and plant items to cross block model at scale 1
(huge) — both now OG item/generated display
(firstperson [0,-90,25]/[1.13,3.2,1.13]/0.68) flat
sprites; held glass blends (force_translucent).
(3) glass stack: TransparentBlock inherits
HalfTransparentBlock.skipRendering (neighbour.is(this))
— internal glass faces skipped; ice face-occluding
tag, blue_ice same-block, tinted/stained audited
(not starter definitions). (8) water: FluidRenderer
flow UV/animation audited exact, side heights now
reuse the -0.001-lowered corner heights, overlay
material against HalfTransparentBlock incl. blue_ice;
AO diagonal flip score is brightness x lightmap curve
product (was sum, wrong diagonal = sand triangle
seams). (12) cardinal shading, lightmap curve, cave
ambient #0a0a0a, entity shadow (ambientLight 0)
audited with fixtures, no deviation found beyond
stated subsets. (13) outline: exact OG target shapes
(short_grass column(12,0,13) etc., leaf litter
segment union, water empty), ARGB.black(102), line
width max(2.5,width/1920*2.5) as depth-tested ribbons
(GLES 1px line cap), high-contrast underlay/colour;
was full-cube inflated alpha 0.6 depth-disabled.
Render distance: cap 3 removed (OG 2..=32, default
12); streaming near->far, loads time-budgeted
(5ms/frame, cap 4, at least 1), mesh queue only
non-empty sections (was 120 keys/chunk incl. empty),
priority nearest chunk then section height nearest
player (surface/water before underground), dedup set,
front-drain (no remove(0)). Frustum AABB audited
correct; missing far water was cap + queue starvation.
(14) item/leaf_litter texture already whitelisted,
now loaded into atlas; no new whitelist entries, no
EXTRACT_VERSION bump needed (stays 17). Regression
tests tests/i_render.rs (9) + g7 cap test updated.
Host screenshots (host render, NOT phone):
McRust_i_fog_horizon.png (RD12 sunset),
McRust_i_glass_stack.png, McRust_i_water_flow.png,
McRust_i_hand_scale.png, McRust_i_far_render.png
(RD8, far lake/beach), McRust_i_cave_light.png in
~/workspace/your_files/, eyeballed. Ledger unchanged
(touched classes already TESTED_PARTIAL; glass/plant
subclass slices stay INSPECTED honestly).
Host-verified only; device acceptance pending Jayson
Helio G96 test, especially RD12 performance.

Fix batch I stream 3/4 worldgen placement, drops,
sounds (2026-12-31, Jayson 0.16.1 defects 4/10,
sounds stopping, 7b, 14; no version/APK bump):
(4) floating short grass root cause: place_simple_block
checked air only; OG SimpleBlockFeature.place gates
on state.canSurvive (VegetationBlock
supports_vegetation below; MushroomBlock
canSupportCenter) while patch_grass_* placed data
only filters air after offset y trapezoid(-3,3)
from WORLD_SURFACE_WG. Fixed in feature.rs
(can_survive) + block_predicate.rs would_survive/
supports tags (cactus/sugar_cane/mangrove exact,
sugar-cane adjacent-water) + placement_modifier.rs
CountOnEveryLayer isEmpty air/water/lava. Tree
trunk/leaves validTreePos and fallen-poplar ground
rules audited against TreeFeature/TrunkPlacer/
FoliagePlacer/FallenTreeFeature, exact, unchanged;
block_column/vegetation_patch/other simple_block
features omitted+counted. (10) direct-to-inventory
drops removed: MultiPlayerGameMode break spawns
Block.popResource ItemEntity (pos/velocity/
pickupDelay 10 exact), Android drains into world
entity list (existing tick/merge inflate(0.5,0,0.5)/
pickup inflate(1,0.5,1), no magnet); creative
instabreak no drops; falling-block landing failure
spawnAtLocation. Sounds: hit sound was start-only;
OG ServerPlayerGameMode.tick levelEvent 2020 every
4 ticks spent destroying (2019 particles otherwise)
now wired with break sound unchanged; Library
channel pools default total 30 -> static 25 /
streaming 5 acquire-fail-no-steal ported in
platform/sound.rs ChannelPool and mirrored in Java
(SoundPool maxStreams 25 + duration-expiry active
tracking skip-new, MediaPlayer cap 5; was 32
stealing). (7b) dripstone/sulfur/calcite/amethyst
blocks not defined: stone-substituted counted,
cave features omitted+counted; ice family defined.
(14) no new textures/sounds, whitelist unchanged,
EXTRACT_VERSION 17. Regression tests
tests/i_world.rs (6) + c7/c10/h_particles updated
to OG drop/hit behaviour. Host screenshots
(host render, NOT phone): McRust_i_meadow.png,
McRust_i_drops.png in ~/workspace/your_files/.
Ledger unchanged (586 TESTED_PARTIAL / 11,175
INSPECTED, 0 parity-verified; touched slices of
INSPECTED classes stay INSPECTED honestly).
Host-verified only; device acceptance pending
Jayson Helio G96 test.

Fix batch I stream 4/4 FINAL performance + background
audit, version 0.17.0 source (2026-12-31; APK/gate
BLOCKED by environmental EPERM, see below — not
delivered): (11) chunk-loading perf, deterministic
order preserved: queue_dirty_section duplicate path no
longer O(queue) contains-scan per duplicate (border
sections re-queue every neighbour load; dedup set is
the proof, mirror rebuilt only when pub queue was
externally cleared/taken); mesh queue prioritizes only
the 16 sections/frame the budget can drain
(select_nth + prefix sort, total-order tie-breakers,
nearest chunk then section height nearest player —
surface/water before underground, near->far, no
translucent starvation) instead of full-sorting
thousands every frame; stream_tick selects nearest
max_loads / farthest max_unloads instead of sorting
~600 candidates per 1-load call ((dz,dx) tie-breakers
reproduce the old stable near->far ring order exactly);
GPU replace_section partitions quads into
solid/cutout/translucent in one pass (was 3 filter
passes + 3 Vec allocs/upload, order preserved).
Budgets unchanged: load 5ms/frame cap 4 at least 1,
mesh 4ms/frame cap 16 at least 1, unload cap 4.
examples/perf_bench.rs gained fill mode
(`perf_bench 42 2 12` / `42 2 8`: 5x5 build, streamed
fill ms/load + max, mesh-queue peak,
prioritize16 ms/call) for the host before/after table;
it could not be run in this environment (EPERM), so
no Rust ms table is claimed — only a CPython algorithm
model (queue 4,265: duplicate-queue 24k attempts
892ms old contains-scan vs 2.6ms set-only; full sort
~3.1-3.7ms vs select-16 model ~1.1-1.2ms; candidate
full-sort x600 loads 174.7ms vs select-1 model
134.8ms), labelled model-only, no phone FPS claim.
Background audit (Jayson addendum) vs OG Screen /
SelectWorldScreen / CreateWorldScreen /
AbstractSelectionList / MenuTabBar /
HeaderAndFooterLayout / Options: level==null ->
panorama (+panorama_overlay) + blurred background
(menuBackgroundBlurriness default 5, range 0..=10;
GLES blur still absent — in-world pause darkens
0.08*blurriness, menu screens rely on the exact
alpha-64 tile; stated) + menu_background tile 32;
in-world -> inworld_menu_background. Select: header
49 (8+9+8+20+4), footer 60, menu_list_background
tile 32, separators 2px header at 47 / footer at
height-60. Create: tab_header_background tile 16
over MenuTabBar HEIGHT 24, menu_background below,
footer separator at height-33-2. Dirt only as stated
fallback when panorama faces undownloaded. Exactness
fixes: list-background UV origin now OG
u=getRight()/v=getBottom()+scroll; create
menu-background blit height param now full screen
height (OG literal); MenuTabBar second header
separator width now full width (OG literal); shot
dump gained select_world screen + same create fixes.
(14) whitelist audit: 198 gui_assets texture refs, 0
missing from client_data whitelist (incl. 60 block
TEXTURES + destroy stages); no new textures,
EXTRACT_VERSION 17 correct. Regression tests
tests/i_perf.rs (4: background OG values, dedup +
repair, prioritize prefix, near->far ring fill).
Version bumped in source: Cargo 0.17.0, manifest
versionCode 18 / versionName 0.17.0. Ledger unchanged
586 TESTED_PARTIAL / 11,175 INSPECTED, 0
parity-verified; ledger_check + verify_audit + cargo
fmt --check PASS in this run. BLOCKED: every
exec-process file write returns EPERM (probe:
open/write/pwrite/cp/redirect to /tmp, workspace,
/dev/shm all Operation not permitted; empty-file
creation, mkdir, rename, unlink OK; file-edit tool
writes OK). cargo build fails writing fingerprint
timestamp (os error 1), so gate build/test/clippy/
android steps, perf_bench run, screenshot regeneration
(McRust_i_select_world.png new + McRust_i_create_world
.png regen; existing create shot eyeballed — panorama
substitute + tile + tab header + footer separator, no
dirt), APK build/verify, and source zip could NOT run
and are NOT claimed. Remaining exact steps when writes
recover: python3 tools/gate.py (expect ~478 tests:
~474 + 4 i_perf), perf_bench table runs, shot regen
via i_shot_dump + tools/i_shots.py, ./android/
build-apk.sh, APK verify (arm64, INTERNET only,
apksigner, .so differs from 0.16.1), source zip
McRust_0.17.0-source.zip keystore inside, place
McRust_0.17.0.apk + zip in ~/workspace/your_files/.
Device acceptance pending Jayson Helio G96 test.

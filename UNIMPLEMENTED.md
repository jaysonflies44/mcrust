# Unimplemented — McRust

Current truth 2026-12-31: Milestones A delivered, B
PARTIALLY_COMPLETE, C PARTIALLY_COMPLETE (C1-C9 done
2026-12-30; C10 host acceptance PASS (15 steps),
device acceptance pending — ACCEPTANCE_FIRST_PLAYABLE_BASE.md),
D NOT_STARTED; GUI expansion G1-G12 done
2026-12-31. Classes: 11,189 INSPECTED
only (implementation NOT_STARTED), 572 TESTED_PARTIAL
(parity NOT_STARTED, 0 parity-verified). Subphases:
5 COMPLETE, 106 PARTIALLY_COMPLETE, 113 NOT_STARTED of
224; parent Phases 12/17/18 NOT_STARTED, rest
PARTIALLY_COMPLETE. Per-task deferred lists below are the
exact remaining work; nothing below is NOT_APPLICABLE.

## B2 deferred members / family members

Per-member reasons are in port-ledger.json `b2_member_accounting`.
Summary: Mth axes/rotationAroundAxis (JOML), getSeed(Vec3i),
lerp(Vec3), rayIntersectsAABB (Vec3/AABB), getInt + mulAndTruncate
(commons-lang), invSqrt (org.joml.Math); PositionalRandomFactory
at(BlockPos)/fromHashOf(Identifier); Xoroshiro CODEC fields + lambdas
(DataFixerUpper); Seed128bit record hashCode exact algorithm.
Random-family classes not ported in B2 (needed-first bound):
`util/random/Weighted`, `WeightedList` (+ nested), `WeightedRandom`,
`world/RandomSequence`, `world/RandomSequences`
(+ `DirtyMarkingRandomSource`), `world/attribute/GaussianSampler`
(+ `Accumulator`) — all remain INSPECTED/NOT_STARTED.

## C1 deferred (2026-12-30)

Non-starter block/item definitions (names/ids reserved in exact OG
order: 1,311 blocks, 1,686 items total), other registries and full
bootstrap/freeze, tags, intrusive holders, registration info,
component lookup, codecs, data components, block/item interaction
behavior, placement, global BLOCK_STATE_REGISTRY ids, remaining
BlockStateProperties (~136), reference classes
(BlockItemIds/BlockIds/ItemIds/BlockItemId used as evidence only),
starter subclass behavior beyond BlockKind markers. Per-member
reasons: port-ledger.json `c1_member_accounting`.

## C2 deferred (2026-12-30)

Buffer read/write/getSerializedSize for palettes/containers/sections
(FriendlyByteBuf, Phase 12), codecs, global BLOCK_STATE_REGISTRY ids
(starter-state global map instead), biome holder registry (i32 holder
ids), ChunkPos.isValid bound (ChunkPyramid), Direction Plane +
Entity/JOML helpers, BlockPos iterators beyond betweenClosed, chunk
structures/block entities/postProcessing/sky light sources/ticks/
serialization, LevelChunk light/neighbor/onPlace side effects,
DimensionType non-height components, general heightmap tag loading
(starter membership resolved from JAR tag JSON). Per-member reasons:
port-ledger.json `c2_member_accounting`.

## C3a deferred (2026-12-30)

Density volume/buffer evaluation (sampleVolume, DensityBuffer/Volume,
buffer pools/arena, SamplerContext user fields + Builder/CacheCell,
Upscaler volume doUpscale + Cache/Delegate, Noise addToVolume),
optimizer rewrite rules (DfRewriteRule incl. slice-uniform-axes and
cache dedup), codecs (JSON loader adaptations instead), MaterialSystem,
Climate sampler, SpawnTargetPoint.sampleFitness (C3b), Aquifer
creation, NoiseGeneratorSettings bootstrap datagen + registry keys,
end-island/distance-to-point/slice/domain-warp/round density node
classes (not in final_density), Beardifier/Blender context fields
(non-blended fallbacks only), parity string formatting. Terrain
fill/surface/spawn are C3b. Per-member reasons: port-ledger.json
`c3a_member_accounting`.

## C3b deferred (2026-12-30)

Fluid block placement/flow/scheduling/post-processing (water/lava
omitted+counted, Phase 9.6/9.7), biome source/selection + climate
sampler/RTree + full biome set (fixed plains), TemperatureCondition
compile, SurfaceExtensions (eroded badlands/frozen ocean), carvers/
caves (8.7), structures (8.8/8.9), features/vegetation/ore feature
placement (8.10/8.11; ore-vein material rule is ported), Java
reference comparison (8.13), non-starter block definitions
(substitution+counts until they land), buffer pooling/arena,
upscaler cache/monomorphic delegate, optimizer rewrite rules,
codecs (JSON loaders instead), ChunkGenerator/NoiseBasedChunk-
Generator/PlayerSpawnFinder/MaterialRules members beyond the C3b
subsets, MinecraftServer setInitialSpawn class itself (composition
ported in generator), bonus chest, respawn radius/collision/world
border/game rules. Per-member reasons: port-ledger.json
`c3b_member_accounting`.

## C4 lighting deferred

- VoxelShape merged-face light occlusion (starter blocks have empty
  occlusion shapes: useShapeForLightOcclusion false for all starter
  definitions; shapeOccludes 16 path deferred with VoxelShape).
- Fluid light interaction/ticking (Phase 9.6/9.7 NOT_STARTED).
- Light data persistence format (queueSectionData/getDataLayerData
  subset only; Phase 12/15), timeline interpolation for skyDarken
  (9.9; constants + formula ported), ChunkMap load-order/async
  light scheduling, neighbor-update notifications beyond relight.
- Emissive block definitions beyond starter set (all starter
  emission 0).

## C5 rendering deferred

- Ambient-occlusion quad lighting, VisGraph section occlusion,
  transparency sorting, mipmaps/anisotropy, animated textures,
  sky/clouds/weather/fog rendering, entity/block-entity/hand/GUI
  rendering, item models, multipart/conditional models,
  non-starter content models, fluid rendering, async section
  rebuild scheduling, render-distance options/streaming.
- Device verification of download + GLES draw (Jayson, G96).

## C6 deferred (2026-12-30)

Fluid/elytra/climbable travel, effects, abilities/flight, pose
dimensions, entity-entity collision, non-cube shapes, attribute
registry/modifiers, server movement correction, break/place/
hotbar input (C7), menus/HUD labels for touch buttons (C8),
device verification of touch/physics on Jayson's phone.

## C7 deferred (2026-12-30)

Entity targeting/attack (10.12), fluid picking, general block
shapes, tools/enchantments, item entities/pickup/throw,
leaves chance loot + loot RNG, place/break sounds/particles,
container/menu interaction, recipes/crafting, inventory sync,
fall damage from falling blocks, Android hardware-keyboard
forwarding (number-key mapping exists host-side), menus/HUD
polish (C8), save/load (C9), device verification.

## C8 remaining (2026-12-30)
- IntegratedServer thread, connection/handshake, login/config/
  play protocol, chunk/entity/inventory sync, LAN publish
  (Phase 12 NOT_STARTED).
- Multiplayer/Realms/friends/language/accessibility title
  buttons; demo mode; fade-in; logo renderer; CubeMap panorama.
- Pause advancements/stats/report/feedback/dialogs; chat;
  debug overlay; boss/title/effects HUD. (Death screen +
  hearts/hunger/armor/XP HUD landed in G3.)
- Options systems behind stored/disabled G2 controls (audio, chat, clouds/particles/graphics, narrator, fonts beyond ascii, friends, external packs, keybind capture).
- Non-ASCII font providers, bidi, component styling.

## C9 remaining (2026-12-30)
- Key bindings/preferences persistence (15.2), datafix/
  migration (15.6), LZ4/custom region compression, symlink
  validation, backup/rename/delete world UI, session-lock
  enforcement, advancements/stats, singleplayer_uuid,
  WorldDataConfiguration, full dimensions encoding, entities/
  block entities/structures/ticks persistence, SelectWorld
  scrolling/search/edit/delete, device verification.
- Milestone D not started.

## C10 remaining (2026-12-31)
- Host acceptance executed PASS (15 steps); one harness
  direction bug fixed, no game-code change.
- Jayson device acceptance on Helio G96 (steps in
  ACCEPTANCE_FIRST_PLAYABLE_BASE.md).
- Milestone D expansion only on Jayson's explicit go.

## G1 remaining (2026-12-31)
- Title: Multiplayer/Realms/friends/language/accessibility
  function (present-but-disabled), demo menu, fade-in,
  Realms notifications, copyright credits screen, exact
  logo/CubeMap panorama.
- SelectWorld: Re-Create (present-but-disabled), backup
  prompt/restore, optimize, world icon.png image rendering
  (unknown_pack placeholder + join/error overlay only),
  marked-join/experimental warnings, upload list.
- EditWorld: reset icon/open folder/make backup/open
  backups/optimize (present-but-disabled; rename works).
- CreateWorld: Hardcore (in cycle order, skipped),
  world-type presets + customize editors, generate
  structures/bonus chest generation (values stored only),
  game rules/experiments/datapacks screens, allow-cheats
  command system (value stored), difficulty consumers
  (mobs/hunger), creative abilities/inventory (G5;
  gamemode selectable+stored, survival rules interim).
- Widgets: tooltips, narration, focus/keyboard navigation,
  cycle alt-list, in-field text editing (keyboard dialog).
- Device verification on Helio G96; no APK bump in G1
  (0.6.0 current, G4 ships 0.7.0). G2 not started.

## G2 remaining (2026-12-31)
- Consumers for stored options: audio engine (volumes),
  chat, player model/skin, accessibility effects (bobView
  is G11), online/friends service.
- Video systems behind disabled controls: graphics
  preset, clouds, particles, entity shadows, fullscreen,
  vsync/framerate, mipmaps, AO, simulation distance;
  render-distance streaming beyond radius 2 is G7.
- Keybind rebind capture + hardware keyboard/mouse input;
  language metadata/lang extraction beyond en_us; external
  resource pack discovery; credits roll/external links;
  telemetry (none collected); game rules/restrictions/LAN.
- Device verification on Helio G96; no APK bump in G2
  (0.6.0 current, G4 ships 0.7.0). G3 not started.

## G3 remaining (2026-12-31)
- Damage sources beyond fall/starve (mob/fire/lava/
  drowning G9/G10, projectiles, magic), CombatRules
  armor/toughness + equipment, resistance/absorption
  sources, knockback, totem, combat tracker messages
  beyond fall/starve/generic.
- XP orb entities + gain sources (mining ores, smelting,
  breeding, bottles), enchanting seed use, food items +
  eating, hunger/poison/wither/regeneration effects.
- Item/XP entity death drops, bed/respawn-anchor
  respawn points, keepInventory/game-rule editing,
  hardcore mode function.
- HUD attack indicator, boss bars, effects, chat,
  titles, scoreboard, vehicle hearts, locator/jump
  bars, bubble-pop sound; hurt tilt/flash is G11.
- Creative abilities/inventory (G5); device
  verification on Helio G96; no APK bump in G3
  (0.6.0 current, G4 ships 0.7.0).

## G4 remaining (2026-12-31)
- Recipes/crafting result computation, recipe-book
  UI/unlocks, quick-craft drag-distribute, creative
  clone + creative inventory/abilities (G5).
- Armor items/equippable components/equip sounds/
  attributes, effects sidebar/mob effects, full 3D
  player portrait/model (G7), 3D item models in
  slots/hand/world, tooltip components beyond name.
- ItemEntity persistence, water/lava movement
  (G9/G10), fire/hurt, thrower/target, exact merge
  scheduling, sounds/particles, XP orbs; death and
  block-break drops as entities.
- Pause advancements/statistics/friends/report/
  feedback function, custom-dialog additions;
  narration/tab-order/accessibility slot groups.
- Device verification on Helio G96; APK 0.7.0.

## G5 remaining (2026-12-31)
- Non-starter creative contents (Functional/Redstone/
  Tools/Combat/Food/Ingredients/Spawn Eggs/Operator
  tabs empty until items ported), operator permissions,
  saved-hotbar manager persistence, #tag/search-tree
  search, tooltip components, effects sidebar,
  narration/tab-order, quick-craft, touch clone
  gesture, CreativeInventoryListener sync, 3D item
  models/portrait (G7), spectator gameplay, hardcore
  function.
- Device verification on Helio G96; APK 0.8.0.
  G6 done below.

## G6 remaining (2026-12-31)
- Download cancel button, background download,
  metered-connection policy, full asset-object set
  download, OG LoadingOverlay parity.
- Device verification on Helio G96 (first-launch
  download, offline retry/resume, cached relaunch);
  APK 0.9.0. G7 done below.

## G7 remaining (2026-12-31)
- Render distance above effective cap 3 (G96 perf guard;
  option value preserved), improved fog, rain/weather/
  boss fog, clouds, sky occluder shader, end sky.
- Partial-face weighted AO, multipart/element-rotation/
  uvlock models, item model properties beyond starter,
  3D portrait in inventory/creative screens.
- Cape/ears/name display, armor model, special arm poses
  (bow/crossbow/shield/spear/spyglass/swim), slim skin
  selection UI, offhand use/placement.
- Full view bobbing/animations G11, map/crossbow/eat/
  brush hand transforms, darkness/night-vision/boss
  lightmap effects.
- Background chunk generation/meshing threads (budgeted
  main-thread streaming; one chunk generate+light is
  atomic and can spike), simulation distance.
- Device verification on Helio G96 (fog/streaming/
  model/hand/lighting render + perf); APK 0.10.0.
  G8 not started.

## G8 remaining (2026-12-31)
- Structures (73 structure/structure-set files audited;
  deferred, no fake villages), structure starts/
  references statuses.
- Fluids in generation: aquifer water/lava, springs,
  lava lakes (G9 water, G10 lava next, not started).
- Vegetation/simple-block features, non-oak tree species
  (birch/jungle mapped to oak), fallen trees, huge
  mushrooms, beehive/leaf-litter/vine decorators.
- Snow layer, ice, packed ice, snow block placement.
- Cross-border feature writes (center-only decoration;
  border omissions counted).
- Blender carver filter, Java-oracle differential tests
  (phase 8.13 NOT_STARTED).
- Device verification on Helio G96 (generation perf,
  biome tints/fog render); APK 0.11.0. G9 not started.

## G9 remaining (2026-12-31)
- Lava system G10 (not started): lava physics/render/
  bucket, lava springs/lakes/aquifer lava omitted-counted.
- Ice/snow layer/packed ice/snow block placement,
  brittle_ice, splash/particles/sound, water animateTick.
- Structures, vegetation/other species, decorators
  (unchanged from G8).
- Device verification on Helio G96 (water render/swim/
  perf); APK 0.12.0. G10 not started.

## G10 remaining (2026-12-31)
- Fire block + fire spread (LavaFluid.randomTick
  ignitedByLava flags real; no fake fire placed),
  lava animateTick particles/pop/ambient sounds,
  fizz level event 1501, dripstone transfer.
  Sounds are G12; particles have no system yet.
- Concrete powder absent from starter palette, so
  water solidification interaction is absent (stated).
- Basalt (soul soil + blue ice) and brittle ice
  (water + blue ice) deferred: soul soil/blue ice
  are not starter blocks.
- Lava bucket cooking fuel deferred (no furnace).
- Gamerule editing absent: lava_source_conversion
  default false, water_source_conversion default
  true; fast_lava nether branch recorded, unreachable
  in overworld-only game.
- spring_lava_frozen cannot place: valid blocks
  (snow_block/powder_snow/packed_ice) palette-omitted.
- G11 bobbing/animation and G12 sounds done below.
- Device verification on Helio G96 (lava render/
  swim/damage/perf); APK 0.13.0.

## G11 remaining (2026-12-31)
- Item-use animation transforms: bow draw, spyglass
  scope pose, eat/drink, brush, shield block, spear
  stab (SwingAnimationType.STAB recorded), crossbow,
  map — no starter item has a use duration; FOV
  branches transcribed unreachable, never faked.
- Cape rendering (ClientAvatarState cloak smoothing
  exact, no cape texture/layer), parrot/ears layers.
- Passenger, fall-flying/elytra, spin-attack, sleeping/
  bed, blocking/bow arm poses (no starter source).
- Hurt/death particles (sounds G12 done; no
  particle system yet).
- Attacker-direction hurt tilt: environmental sources
  keep hurtDir 0 (no mob/attacker in starter scope).
- Device verification on Helio G96 (bob/FOV/sneak/
  swim feel); APK 0.14.0.

## G12 remaining (2026-12-31)
- Biome music overrides (44 biomes incl. ocean
  underwater music), nether ambient loop/additions/
  mood variants, credits/end/end-boss music.
- XP orb entities/source (levelup producer + orb
  pickup drain wired, no caller), splash/lava/water
  particles, now-playing toast, options sound
  preview, combination/muffled/amethyst step sounds.
- Fire/weather/mob/record/jukebox/voice/hostile/
  neutral and other events with no starter source.
- Exact OpenAL HRTF/panning (linear gain + stereo
  pan adaptation), audio focus/device selection.
- Music on-demand download delay/failure behavior
  and all audio/device behavior unverified on
  Jayson Helio G96; APK 0.15.0. Final G1-G12 batch;
  nothing beyond G12 started.

## H remaining (2026-12-31)
- See KNOWN_DIFFERENCES.md H entries + OG_AUDIT_H.md:
  XP orb rendering/tick wiring, poof atlas + vignette
  draw wiring, ItemStack max-stack always 64,
  equipment-in-Inventory save slots, Inventory.add
  return semantics, options 93/117 keys, section-level
  translucent sorting, full lighting propagation audit
  partial, non-terrain particle types, portrait held
  flat-item extrusion. Device verification on Helio
  G96 pending; APK 0.16.0, gate ALL PASS 448 tests.

## I stream 1 remaining (2026-12-31)
- GLES menu blur pipeline (darkening substitute in
  place), scrolling-string label animation,
  keyboard focus navigation, chest tab block-entity
  icon model, loading smoothedProgress + OG
  ChunkLoadStatusView feed, multi-line tooltips.
  See KNOWN_DIFFERENCES.md I stream 1 entry.
  Device verification on Helio G96 pending; no
  version/APK bump in this stream (final stream).

## I stream 2 remaining (2026-12-31)
- Section occlusion graph, improved fog, rain/boss
  fog modifiers, tinted/stained glass + brittle/
  frosted ice block definitions, builtin/generated
  item extrusion, fast-graphics leaves option wiring,
  crumbling overlay on partial-shape models.
  RD12+ device performance unverified (Helio G96).
  No version/APK bump in this stream (final stream).

## I stream 3 remaining (2026-12-31)
- Chance block loot (leaves sapling/stick,
  short_grass seeds), BLOCK_DROPS gamerule,
  item-entity NBT persistence, dripstone/sulfur/
  calcite/amethyst block definitions + cave
  features (omitted/substituted counted, see
  KNOWN_DIFFERENCES.md I stream 3), other
  vegetation species/features omitted+counted.
  Device verification on Helio G96 pending; no
  version/APK bump in this stream (final stream).

## I stream 4 remaining (2026-12-31)
- Parallel/async streaming chunk generation (main-
  thread atomic loads under budgets remain), GLES menu
  blur pipeline, section occlusion graph. Blocked in
  this run by environmental EPERM on exec file writes:
  full gate, perf_bench host table, select/create
  screenshot regeneration, 0.17.0 APK build/verify and
  source zip (source version bumped: Cargo 0.17.0,
  versionCode 18). Exact remaining steps in
  PORT_STATUS.md stream 4 entry. Device verification
  on Helio G96 pending.

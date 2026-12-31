# Known Differences — McRust

Source-side facts that will matter:

- JAR manifest Main-Class (`net.minecraft.client.Main`) does not exist in
  the JAR; real entry is `net.minecraft.client.main.Main`.
- Starter content for FIRST_PLAYABLE_BASE is a limited subset
  (BASE_GAME_SCOPE.md); everything else is omitted, not approximated.
- Worldgen/lighting/save-format parity for the base slice is scoped and
  must be recorded here precisely as each system lands.

## B2 (Mth + RandomSource family, TESTED_PARTIAL)

- Verification is transcription-differential (tools/reference_b2.py,
  Python re-implementation of the decompiled formulas), not a Java
  oracle: the client needs Java 25, host has Java 17. A shared
  misreading of the decompiled source would not be caught; bytecode
  spot-checks (javap/classfile.py) cover constants and promotions.
- Java exceptions surface as Rust panics carrying the original message
  (IllegalArgumentException, ArithmeticException, ThreadingDetector
  CAS failure, hsv RuntimeException). Float formatting inside messages
  follows Rust, not Java Float.toString. Exception mapping is Phase 2.9.
- `RandomSource.createThreadLocalInstance()` seeds from
  generateUniqueSeed instead of Netty ThreadLocalRandom;
  `RandomSupport.generateUniqueSeed` uses wall-clock nanos instead of
  System.nanoTime. Both nondeterministic; values differ from Java.
- Mth SIN/ASIN/COS tables and Marsaglia gaussian use Rust libm
  sin/asin/cos/sqrt/log; Java Math may differ by <1 ulp, so individual
  table entries / gaussian results can differ in the last bit.
- Adapted types: `Mth.createInsecureUUID` returns (most, least) i64
  pair (no UUID type yet); `Mth.outFromOrigin` returns Vec<i32> instead
  of a lazy IntStream (same sequence); MarsagliaPolarGaussian's
  randomSource back-reference is a parameter, not a stored field;
  WorldgenRandom inheritance is composition (superclass seed state is
  unobservable in Java and not stored); Seed128bit hashCode exact
  algorithm deferred.
- `fastInvCubeRoot`: Java Float.floatToIntBits canonicalises NaN
  payloads, Rust to_bits does not.

## B3 shell

- The APK is a platform shell proof (pulsing clear colour + overlay),
  not any part of the original client UI/rendering; no parity claim.
- GLES 3.0 baseline vs the original's Vulkan-era stack: backend
  difference is deliberate and documented (DECISIONS.md B3) with revisit
  triggers; visual parity is judged in Phase 13, not by API identity.
- Back button finishes the Activity (shell); in-game pause/back
  semantics are Milestone C. No INTERNET permission in B3/B4 (no
  on-device download code yet; DECISIONS.md B4).

## B4 asset pipeline

- Live official asset index 36 (2026-12-30) has a different SHA-1 and
  totalSize than the Milestone A audit recorded, same index size and
  id; client JAR identity unchanged. Pipeline verifies against live
  metadata and warns on audit drift (ASSETS_AND_DATA.md). Which asset
  objects changed is not yet diffed — the audited index bytes were
  never archived, so a byte-level diff is impossible from local data.
- No assets are downloaded on device or bundled; the game cannot load
  real resources yet (Phase 4.6/4.10 are Milestone C).

## B5 diagnostics

- Logging is McRust's own foundation format
  (`[+Nms] LEVEL target: message`), not the original client's logging
  configuration/format; mirrored logging classes port later.
- Panics are captured to log + optional last-panic record file; there
  is no crash-report UI/upload and no Android record file until the
  cache dir is wired in Milestone C.

## C1 registries/blocks/items

- Reserved registry entries: 1,300 block and 1,675 item names hold
  exact OG ids with no definition yet; BLOCK/ITEM registries are not
  frozen (freeze panics on reserved entries, like OG unbound values).
- ResourceKey is not interned; BlockState/Holder use value equality,
  not Java identity. MappedRegistry duplicate-*value* identity is not
  enforced (duplicate keys are, with OG message).
- Predicate properties (isValidSpawn/isSuffocating/isRedstoneConductor)
  are markers; evaluation deferred. Cooking-fuel/compostable item
  components are presence markers; exact values deferred.
- Light dampening / propagatesSkylightDown use starter-kind rules;
  general shape-based computation deferred to Phase 9. Global
  block-state registry ids not implemented.

## C2 chunks/palettes/heightmaps

- Palette identity is value equality (HashMapPalette index, container
  old==state check); OG uses Java identity/interning.
- Block-state global palette map holds starter states only, so global
  bits-in-memory (ceillog2 of starter state count) differ from OG
  all-states value; unreachable in the base (needs >256 distinct
  states in one section). Biome containers use i32 holder ids with
  caller-supplied count/default; plains holder id not yet traced.
- Heightmap stores min_y/height + lookup closure instead of a
  ChunkAccess back-reference; prime skip-air uses is_air flag (cave/
  void air not in starter set). Heightmap tag membership is resolved
  starter flags on BlockState, not general tag loading.
- Palette idFor returns Resize(bits) instead of the OG PaletteResize
  callback; entry-order side effects preserved. ThreadingDetector
  acquire/release are no-ops. betweenClosed yields copies, not a
  reused MutableBlockPos cursor. getAll/count order is insertion
  order (OG set order unspecified).

## C3a (noise primitives + density graph + RandomState, TESTED_PARTIAL)

- Point sampling only: OG chunk generation evaluates density
  functions over volumes (`sampleVolume` with cell-grid noise
  sampling + upscale fill). C3a evaluates `sampleValue` per point,
  which is the same function semantics but much slower (host release:
  3.7s cached / 10.7s uncached per 16x16x384 final_density grid).
  The OG volume upscale path also rounds Y interpolation as
  `v0 + (v1-v0) * (1/cellSizeY) * yInCell`, which can differ in
  last-bit rounding from the point coefficient multiply; C3b must
  decide volume evaluation before terrain fill and record which
  rounding terrain uses.
- Cache nodes compile directly to a single-entry point-cache sampler;
  OG throws before compiler deduplication and shares one cache cell
  per distinct cache input. Values identical; cache hit rates differ.
  Shared subgraphs compile once by identity (resolver returns one
  object per referenced file); OG memoises by record equality.
- Holder/registry adaptations: noise and density-function references
  carry Identifier + resolved value instead of Holder<T>;
  Noises keys are identifiers; RandomState noise parameter map is
  supplied by the caller (JAR JSON in tests) instead of
  HolderGetter. Seeding strings are exact (`minecraft:<noise>`).
- JSON loader adaptations mirror codec shapes (number = constant,
  string = reference, object dispatch on `type`; unknown type is an
  error) but are not DataFixerUpper codecs; validation ranges traced
  from the codecs are enforced where noted.
- SamplerContext has no user fields: blend_alpha 1.0, blend_offset
  0.0, beardifier 0.0, blend_density identity — the traced
  non-blended local-world fallbacks. Structure beardifier and
  blender fields land with structures/blending.
- FindTopSurface: OG slices the sampler at y=0; the port reads the
  upper bound at the sample Y. Upper-bound subgraphs in data have no
  Y dependence, so values match for shipped data.
- Verification is transcription-derived regression vectors + sign/
  finiteness sanity from actual evaluation, not a Java oracle
  (client needs Java 25, host has Java 17). A shared misreading of
  decompiled source would not be caught; bytecode constant-pool and
  JAR-data checks are in tools/evidence_c3a.py.
- Noise/density/settings JSON is extracted from the JAR to
  research/data_c3a/ by tools/extract_c3a_data.py (gitignored local
  research, SHA-256 manifest verified against the JAR); the Rust
  port itself embeds no proprietary data and parses parameters at
  load time.

- C3b fluids omitted: water/lava decided by the aquifer/global picker
  are not placed (air instead), counted in FillReport. Below-sea
  columns therefore have air where OG has water; WORLD_SURFACE/
  MOTION_BLOCKING heightmaps can read ocean floor instead of sea
  surface in those columns. Fluid scheduling flag tracked, no fluid
  updates scheduled. (Phase 9.6/9.7.)
- C3b non-starter substitution: deepslate/gravel/ore-vein and other
  non-starter solid material outputs place stone, counted by OG id
  (e.g. seed 42 chunk (-2,0): deepslate 16720 substituted). OG output
  histogram preserved in FillReport.
- C3b fixed plains biome: surface rules never take beach/desert/
  badlands/frozen-ocean branches; SurfaceExtensions deferred;
  TemperatureCondition compile deferred (unreachable in overworld
  graph). Material block states are identifier+properties until
  non-starter definitions land.
- C3b spawn adaptation: underwater rejection via fluid tops and
  full-face check via non-air starter block; collision/no-liquid
  bounding box, respawn radius, world border, game rules deferred.
- C3b volume pooling: DensityBuffer allocation instead of pool/arena;
  upscaler cache/monomorphic delegate deferred. Values exact.

- C4 lighting adaptations: chunkSource passed per call instead of
  stored field (ownership); one LayerLightSectionStorage struct
  serves sky+block layers (hooks matched on layer);
  DataLayerStorageMap cache holds keys only; ChunkSkyLightSources
  fillFrom/update take chunk/state closure; findBlocks scan order
  y/z/x (BlockScanUtils deferred); light_area integration order
  (fill sources -> section status incl. padding -> setLightEnabled
  -> propagateLightSources -> run to quiescence) is not OG ChunkMap
  load order — same fixed point claimed, verified by fixtures, not
  by Java oracle. Block light is 0 everywhere with starter blocks
  (all emission 0, traced); emission path verified with synthetic
  fixture state, not a registered block.

- C5 rendering adaptations: flat lighting instead of OG ambient
  occlusion; weighted variant choice by documented pos hash (OG:
  blockState.getSeed + RandomSource); lightmap factors subset
  (day sky curve + directional shading; flicker/night-vision/
  brightness option deferred); loaded-area border faces render
  against air; cutout alpha cutoff 0.5; no mipmaps (nearest);
  proof seed 42 + drag-look only (C6/C8 own controls/menus).

- C6 movement adaptations: collision shapes are full-cube/empty
  only (starter scope; glass/leaves full cube traced); attribute
  values are constants (no registry/modifier system); sprint
  double-tap trigger subset (sprint key + joystick threshold);
  crouch pose dimensions deferred (flag + sneak speed only);
  bounce/restitution, edge back-off, climbable/fluid/elytra,
  entity-entity collision deferred; invisible wall at 5x5 area
  edge; touch layout/sensitivity/dead-zone are platform settings,
  not OG constants; tick cap 5/frame anti-spiral (platform).

- C7 interaction adaptations: drops direct-to-inventory (no
  item entities, pickup delay, or BLOCK_DROPS gamerule);
  starter loadout grant (OG survival spawn is empty); leaves
  chance loot deferred; place/break sounds and particles
  deferred; outline colour/width platform-stated; crack overlay
  alpha-blended inflated cube (OG multiply blending subset);
  hotbar icons flat side textures + 7-segment counts (OG GUI
  sprites/font/3D item models are C8); touch layout fractions
  platform choices; falling-block landing is a stated subset
  (no fall damage, landing velocity multiplier, or entity
  collision beyond placement refusal); missTime/rightClickDelay
  fields live in the game mode (OG: Minecraft); local world
  replaces server round-trip (integrated-server decision C8);
  edits/targeting bounded to the loaded 5x5 area.

## C8 differences (2026-12-30)
- In-process simulation instead of IntegratedServer + memory
  channel + packet round-trip (DECISIONS.md C8). No server
  authority, LAN, multiplayer, or Realms; no fake buttons.
- Title options row compact under Singleplayer (OG places it
  +96 with multiplayer/realms/friends between, omitted).
- Own "McRust" logo text (not Mojang logo); splash rotation
  approximated by placement, scale pulse traced.
- Panorama: panorama_0 slow pan substitute for OG rotating
  CubeMap; menu_background fallback if asset download fails.
- Pause overlay translucent layer, not OG gradient/blur.
- Options tap-cycle instead of sliders; only FOV/sensitivity/
  GUI scale; English literal labels; options.txt subset in C9.
- ASCII font only; nonlatin/accented/unifont deferred.
- Hearts/hunger omitted in C8 (landed in G3).
- Quit to title discarded world in C8; C9 saves before title.
- Death screen deferred in C8 (landed in G3); debug overlay deferred. Device unverified.

## C9 differences (2026-12-30)
- CompoundTag insertion order vs OG HashMap unspecified order.
- Modified UTF-8 unpaired surrogates become U+FFFD on decode
  (Rust String cannot hold them).
- Gzip OS byte 255 vs Java 0; compressed bytes differ from
  Java Deflater (standard format only).
- Region corrupt record returns error vs OG log+null; LZ4 and
  custom region compression read unsupported.
- RegionFile sync flag has no per-write DSYNC; flush syncs.
  First-fit sector allocation matches RegionBitmap scan.
- Save errors surfaced vs OG saveLevelData log-and-swallow.
- Options unknown keys preserved vs OG rewrite dropping them.
- Session lock subset; no cross-process enforcement.
- Fixed plains biome palette; empty structures/ticks/block
  entities/entities; empty dimensions compound in
  world_gen_settings; singleplayer_uuid and
  WorldDataConfiguration fields omitted.
- All 24 chunk sections written including empty ones;
  isLightOn true with relight-on-load, light layers only when
  present.
- Saved chunks outside 5x5 playable radius ignored on load but
  left on disk; falling sand/scheduled ticks not persisted.
- Deterministic offline-style player UUID; no profile service.
- SelectWorld shows first 8 worlds, scrolling deferred;
  last-played label in UTC, not device-local timezone.
- Autosave 6,000 ticks + save-on-Android-pause are platform
  policies. No datafix/migration. No full vanilla-save
  compatibility claim; vanilla load untested. Device
  unverified.

## C10 acceptance state (2026-12-31)
- Host §9.5 acceptance loop executed PASS 2026-12-31
  (tests/c10_acceptance.rs, 15 steps). Device claim
  pending Jayson's phone run.
- World screenshot is a host software render of the real
  mesh + OG textures, not a phone screenshot.
- APK 0.6.0 is current shipped lib (no C10 lib change);
  source zip refreshed with C10 harness/docs/tooling.

## G1 differences (2026-12-31)
- Present-but-disabled (OG layout/sprite/lang, greyed,
  non-activating, never faked): title Multiplayer, Realms,
  friends, language, accessibility; SelectWorld Re-Create;
  EditWorld reset icon/open folder/make backup/open
  backups/optimize; CreateWorld world type, customize,
  generate-structures and bonus-chest switches, More-tab
  game rules/experiments/datapacks. Hardcore stays in OG
  gamemode cycle order but is skipped (never selectable).
- Creative is selectable and stored (level.dat GameType 1);
  G5 wires creative abilities/inventory (see G5 below). Difficulty and allow-cheats are stored state
  with no mob/hunger/command consumers yet.
  Generate-structures/bonus-chest values persist in
  world_gen_settings but generate nothing.
- Empty singleplayer list auto-opens CreateWorld exactly
  as OG (handleNewLevels); cancel returns to title. There
  is no OG empty-state text in singleplayer; a search with
  no matches shows a blank list.
- World rows: icon.png image not rendered (unknown_pack
  placeholder, join/error overlay on selection); last
  played is UTC ISO date, not OG locale SHORT device-tz
  date; experimental info segment omitted (no experiment
  system); status line under the list is a McRust platform
  addition for save/delete/rename feedback.
- Touch adaptations: buttons activate on release over the
  same widget; list drag scrolls past a 4-gui-unit
  threshold; double-tap window 400 ms; text fields open
  the Android keyboard dialog (prefilled) instead of
  in-field editing. Layout-engine subset: OG coordinates
  reproduced directly, not a general LinearLayout/GridLayout
  solver; grid-tab vertical alignment uses the OG 1/6
  fraction on the content area.
- GUI scale: OG gui units with platform factor (auto fits
  ~480x270, explicit 1-4), stated adaptation of OG
  guiScale. Device unverified; APK stays 0.6.0.

## G2 differences (2026-12-31)
- OptionsScreen has no Difficulty button in 26.4.1 (task
  list corrected from decompiled OG); difficulty is in
  WorldOptionsScreen from Pause. Online button + Online
  options screen are the actual OG entries.
- Telemetry grid button enabled so its screen opens; OG
  disables it when !allowsTelemetry. No telemetry is
  collected; privacy/feedback/view-data disabled.
- Language list contains only en_us (JAR has no other
  lang files; other languages need pack metadata not yet
  extracted). No invented languages; Font options disabled.
- Resource packs: built-in Default listed selected,
  available empty; external pack discovery/open-folder
  deferred (disabled).
- Stored-but-no-consumer options (sound volumes, skin
  parts, chat/accessibility/controls/online toggles) are
  persisted honestly; audio/chat/player-model systems
  absent. Present-but-disabled: most video settings
  (graphics/clouds/particles/shadows/fullscreen/vsync/
  framerate/mipmaps/AO/simulation distance), narrator,
  high contrast, rotate-with-minecart, sound device,
  keybind rebind/reset (no hardware input forwarding),
  friends/Xbox, credits/telemetry external links, game
  rules/restrictions/LAN/port/guest/force-game-mode.
- Render distance is the real OG option (2-32) but
  consumption is capped at radius 2 (current 5x5 world);
  G7 streaming removes the cap. Gamma applies the exact
  lightmap notGamma curve to baked light colour in the
  world shader (OG applies pre-texture to lightmap colour;
  directional shade is inside our baked colour).
- Slider delayed apply (600 ms, render/simulation/biome
  blend) folded into apply-on-drag + save-on-release.
  Options unknown keys still preserved vs OG dropping.
  Accessibility first row reproduces OG narrator+Controls
  link layout. Touch slider drag/list scroll are platform
  adaptations; device unverified; APK stays 0.6.0.

## G3 differences (2026-12-31)
- In-process survival tick order folds ServerPlayer
  doTick/tick + Player.aiStep into one player tick;
  per-tick amounts/timing are OG, interleaving with
  other entities does not exist yet.
- Damage sources: fall + starvation only. Armor/magic
  absorb identity at armor 0 (CombatRules/equipment
  deferred); knockback, hurt tilt/flash (G11), sounds,
  particles, combat tracker, totem deferred. hurtTime/
  damage-cooldown state is real.
- XP gain: no orb/food/enchant sources; giveExperience-
  Points ported, nothing grants XP in play. Eating
  state math ported, no food items to eat yet.
- Death: inventory/XP/score cleared (keepInventory
  false default) instead of item/XP entity drops;
  respawn at world spawn only (no bed/respawn anchor);
  world frozen behind DeathScreen (OG ticks; no mobs/
  fluids to tick yet); hardcore layout only.
- HUD: poisoned/withered/frozen heart textures not
  extracted (no mob effects); hunger-effect food
  sprites extracted but unreachable; air bubbles hidden
  at full air until water (G9); attack indicator/boss/
  effects/chat/title/vehicle/locator HUD deferred.
- Creative: hearts/hunger/XP hidden as OG; G5 abilities
  apply (invulnerable). GameRules OG defaults, not editable.
- Player name in death cause is own "McRust" (offline
  profile substitute). Device unverified; APK 0.6.0.

## G4 differences (2026-12-31)
- Inventory: recipes deferred (result slot real but
  always empty; crafting grid movable, close returns
  items or drops overflow); recipe-book button
  present-but-disabled; effects sidebar absent (no
  mob effects); portrait is flat OG steve front
  projection, not 3D EntityPortraitWidget (G7);
  item icons flat starter block textures, not 3D
  item models; tooltip item-name line only (no
  components/lore/durability); armor slots refuse
  placement (no equippable starter items; equip
  sound/attributes deferred); quick-craft
  drag-distribute and creative clone deferred;
  narration/tab-order slot groups deferred.
- Touch adaptation: tap=primary, long-press
  450ms=secondary+tooltip, drag=pick/place/swap,
  double-tap=gather, MOVE toggle=quick-move, DROP
  button; carried stack drawn offset from tooltip
  slot (no cursor). Starter loadout deviation
  unchanged (64x9 hotbar; OG spawn empty).
- ItemEntity bounded: full-cube collision only;
  water/lava movement, fire/hurt, thrower/target,
  NBT persistence, sounds/particles deferred;
  merge neighbour scan radius 1 subset; pickup
  proximity box subset. Death drops still clear and
  block-break drops still direct-to-inventory (not
  entities). XP orbs absent.
- Pause: Advancements/Statistics/Friends/Other
  Players/Report Bugs/Give Feedback
  present-but-disabled (Other Players also
  OG-disabled in singleplayer); no Open to LAN row
  in 26.4.1 PauseScreen (LAN disabled in World
  Options); custom-dialog additions absent.
- Menu background: dirt tiled under translucent
  menu_background overlay (screenshot eyeball fix;
  overlay alone rendered black). Title panorama
  still download-dependent on device; host
  screenshots use dirt fallback + solid/dim
  backgrounds, HUD over prior seed-42 host render.
  Screenshots are host software render, not phone.
- Device unverified; APK 0.7.0.

## G5 differences (2026-12-31)
- Creative tabs: all 14 render even when empty (OG
  shouldDisplay hides empty category tabs; Jayson
  present-but-empty rule). Functional/Redstone/Tools/
  Combat/Food & Drinks/Ingredients/Spawn Eggs/Operator
  honestly empty (non-starter items reserved, no
  invented icons/names); operator permissions/contents
  deferred. Starter contents only in Building/Colored/
  Natural + Search union.
- Saved-hotbar tab: locked paper placeholders only;
  HotbarManager save/load deferred. Search starter-name
  subset; #tag search returns nothing (item tags not
  ported); search-tree/tooltip component lines deferred.
- Flat substitutes: tab icons OG flat textures
  (compass_16 frame, chest front crop), item icons flat
  block textures, survival-tab portrait flat steve;
  3D item models/portrait G7. Effects sidebar absent;
  narration/tab-order, quick-craft, touch clone gesture
  deferred (clone logic implemented/tested).
- Spectator: forced flying + abilities only, no
  spectator gameplay/camera. Hardcore present-but-
  disabled. Starter loadout deviation unchanged.
- Screenshots host software render, not phone.
- Device unverified; APK 0.8.0.

## G6 differences (2026-12-31)
- Download screen is McRust platform UI (OG has no
  first-launch Mojang download); not an OG
  LoadingOverlay port. First-launch background/font
  are procedural fallback (own pixels/glyphs) until
  extraction; OG menu_background/dirt/font after.
  Log text is own English strings, not lang keys
  (no lang file exists before download).
- Resume depends on server Range support; restart
  fallback stated in log. No cancel button, no
  background download; leaving the app pauses the
  foreground download thread with the process.
- Screenshots are host renders of a fixed-clock
  fixture (illustrative sizes/times, real format),
  not phone captures.
- Device unverified; APK 0.9.0.

- G7 differences (2026-12-31): effective render distance
  capped at 3 chunks (OG option up to 32 preserved);
  improved fog deferred so fog colour vs sky clear shows
  a horizon band OG improved fog would blend; rain/boss/
  water/lava fog deferred (G9/G10); partial-face weighted
  AO deferred (starter full-cube faces exact cubic path);
  camera collision zoom is a sampled backward ray, not
  OG 8-jitter clip; star field deterministic splitmix
  capped 400, celestial distance scaled 80, sky occluder
  represented by fog/clear; hand stack identity by value
  (OG reference compare), swap scale 1 starter stated;
  speedValue 1 starter stated; chunk generation atomic
  on main thread under budget (possible spike, no phone
  FPS claim). Device unverified; APK 0.10.0.

- G8 differences (2026-12-31): never block-identical
  vanilla — starter palette only. Non-starter surface
  blocks substituted stone counted (seed-42 chunk -2,0:
  deepslate 16,677 substituted); fluids omitted-counted
  incl. aquifer fluid in carved areas (water G9, lava
  G10); ore outputs substituted stone counted by OG id;
  birch/jungle trees mapped to oak, other species and
  vegetation/simple-block features omitted-counted;
  snow layer/ice/packed ice/snow block omitted-counted
  (grass snowy=true applied); springs and lava lakes
  omitted-counted; beehive/leaf-litter/vine decorators
  omitted-counted, decorator RNG not consumed; structures
  deferred, no villages; feature border writes truncated
  counted under center-only decoration; possible-biome
  collection from noise biomes, not OG 3x3 zoomed
  palettes; biome attribute interpolation reduced to
  camera biome; leaf waterlogged always false while
  fluids omitted; leaf distance BFS subset; frozen-ocean
  extension reads pre-extension column. Device
  unverified; APK 0.11.0.

- G9 differences (2026-12-31): lava deferred G10 not
  started (registry only, omitted-counted in worldgen/
  carvers/springs/lakes, no lava bucket/physics/render);
  ice/snow layer/packed ice/snow block still palette-
  omitted-counted, freeze decisions now fire over real
  water and water stays; splash/particles/sound deferred
  (no particle/audio system), water animateTick deferred;
  flow texture 32x32 frames downscaled to 16 stated;
  scheduled fluid ticks dedup earliest-wins, ordering
  due-then-position simplified vs OG LevelTicks;
  chunk-load source scheduling scan vs OG post-processing
  (settled ocean surface sources unscheduled, no churn);
  water+blue_ice brittle_ice deferred (non-starter);
  gamerule water_source_conversion default-only (true);
  crouch fit checks simplified; underwater overlay grey
  hardcoded 0.6 vs OG brightness at eye; held bucket
  flat-quad/avatar swim rotation as implemented/stated
  in code; spring valid-blocks mapped to placed
  stone/dirt (granite etc. substituted stone in placed
  world); underwater surface mapping starter palette.
  Device unverified; APK 0.12.0.
- G9 bugfix differences: streaming chunk decoration
  spills into loaded neighbours but neighbour-origin
  spill into a newly streamed chunk already ran (stated);
  panorama face order subset, logo fit-in-box aspect;
  isometric icons are 3-face gui-display approximation
  of full item model rendering (shading/tints OG).
- G10 differences (2026-12-31): fire block/fire spread
  not implemented (ignitedByLava flags real, no fake
  fire); lava animateTick particles/pop/ambient sounds
  + fizz event deferred (sounds G12, no particle
  system); concrete powder absent from starter palette
  (water solidification absent, stated); basalt and
  brittle-ice deferred (soul soil/blue ice non-starter);
  dripstone transfer deferred; lava bucket cooking fuel
  deferred (no furnace); gamerule editing absent
  (defaults: lava_source_conversion false,
  water_source_conversion true); fast_lava nether
  branch recorded unreachable (overworld only);
  spring_lava_frozen attempts but cannot place (valid
  blocks palette-omitted); lake cave_air mapped to air,
  spring/lake predicate starter mappings (stone/dirt,
  bedrock/leaves/log cannot-replace); generated
  lava/water adjacency does not convert on chunk load
  (OG worldgen fires no neighbour update; converts on
  later edit); spread-delay RNG is a deterministic
  xorshift64 stream seeded from world seed vs OG
  Level random; lava_flow 32px frames downscaled to
  16 stated; fire overlay rotateY simplified to flat
  quads; fire-resistance fog branch recorded, no
  effects in starter scope. Device unverified;
  APK 0.13.0.

- G11 differences (2026-12-31): CameraAnimState starts
  converged at standing eye/modifier 1 vs OG zero fields
  converging after setEntity (no spawn dip); deathTime/
  hurt decay/camera smoothing tick behind DeathScreen
  while world simulation stays frozen (OG world ticks);
  deathTime keeps counting past 20 (render formulas
  clamp at 20; OG removes LocalPlayer at 20, respawn
  flow owns that here); environmental hurtDir 0;
  OverlayTexture applied as direct rgb mix, no texture
  upload/UV pack; death rotation takes precedence over
  swim rotation for a corpse; item-use transforms
  unreachable/deferred as stated. No landing dip exists
  in OG and none was invented. Device unverified;
  APK 0.14.0.

- G12 differences (2026-12-31): music tracks
  download on demand when selected (42 tracks /
  133,539,628 bytes) instead of OG launcher
  full asset-index up front; first track may
  start late or fail silent with Logcat warning
  if download fails. Biome music overrides (44
  biomes) deferred: dimension-default menu/game/
  creative only, including no ocean underwater
  music. Nether ambient loop/additions/mood
  deferred (overworld cave mood only). Credits/
  end/end-boss music deferred. XP orb pickup has
  no live source (no orb entities); levelup path
  wired with no starter XP caller. Splash/lava/
  water particles deferred (no particle system).
  Now-playing toast and options sound preview
  deferred. Combination/muffled/amethyst step
  sounds deferred (no starter source). OpenAL
  HRTF/panning approximated by linear gain +
  constant-power stereo pan; SoundPool rate/
  MediaPlayer pitch, latency, load failures and
  audio focus are platform behavior. Sound
  download failure leaves game silent with stated
  warning + retry next launch. Long non-stream
  sounds use SoundPool unless stream/loop/music
  routes to MediaPlayer. Audio/device UNVERIFIED
  pending Jayson Helio G96 test; APK 0.15.0.

- H device-fix batch (2026-12-31, APK 0.16.0): AO quad-diagonal
  flip is Jayson-requested deviation (OG diagonal fixed 0-2).
  World icon.png capture on pause is Jayson-ordered addition
  (no capture call in OG 26.4.1; load/fallback OG). XP orbs
  exist but rendering/tick wiring deferred; poof generic_0..7
  atlas + vignette draw wiring deferred. ItemStack max-stack
  always 64 (bucket 16, filled bucket 1 ignored). Equipment
  saved in Inventory slots 36-42 vs OG equipment compound.
  Inventory.add return semantics differ (OG true on partial).
  Options 93 modeled vs 117 OG keys (unknown preserved).
  Translucent sorting section-level, not quad-level. Full
  lighting propagation audit partial. See OG_AUDIT_H.md and
  BIOME_AUDIT.md. Device UNVERIFIED pending Jayson test.

- H finisher icon/portrait fixes (2026-12-31; gate/APK/
  screenshots completed in the write-capable retry run:
  full gate ALL PASS, 448 host tests, APK 0.16.0
  delivered, device UNVERIFIED): slot hover
  highlight corrected from invented white 0.5 fill to OG
  SlotWidget slot_highlight_back/front 24x24 sprites
  (device inventory+creative, host gui_shots); host carried
  stack now emits device icon faces (flat dirt sprite hid
  the grass slot) and flat ITEM_ICON fallbacks removed;
  bucket/water/lava GUI textures registered (were silently
  skipped by the GUI batch); portrait now renders held
  main/off-hand starter items (OG ItemInHandLayer,
  thirdperson display transforms) instead of a holding
  pose with empty hand, host portrait fixture is idle
  standing holding grass. Portrait held-cube bottom uses
  side texture (icon classification has no bottom face);
  flat held items are two sprite quads, not the OG
  builtin/generated extrusion. Black portrait inset is
  OG-exact (inventory.png 26,8-75,78 pure black, JAR
  pixels verified).

- Fix batch I stream 1 GUI (2026-12-31): menu blur
  (Screen.extractBlurredBackground, default
  blurriness 5) has no GLES blur pipeline; substitute
  is darkening alpha 0.08*blurriness + exact
  inworld_menu_background tile over the world, so
  the world is darkened but not blurred. Button/
  slider scrolling-string animation on hover/focus
  deferred (label clipped margin-2, static).
  Keyboard focus navigation (Tab) not modelled;
  highlighted outline comes from cursor hover +
  touch press hold only. Chest creative tab icon is
  a texture crop substitute (OG block-entity model).
  Loading chunk grid is fed by real generator stage
  counts (7x7) as glue, not OG server
  ChunkLoadStatusView; smoothedProgress 0.2-lerp
  not implemented, bar uses generator fraction.
  Panorama dirt fallback remains when panorama
  faces are not downloaded. Icon face shades
  left 0.8 / right 0.6 / top 1.0 kept from H batch
  (diffuse derivation inconclusive, not swapped
  without proof). Tooltips single-line only.
  Device UNVERIFIED pending Jayson test.

- Fix batch I stream 2 world rendering (2026-12-31):
  render distance now OG 2..=32 (cap 3 removed) but
  chunk generation is still atomic on the main thread
  under ms budgets — RD12+ fill time/thermals on the
  Helio G96 are device-unverified, no FPS claim.
  Section occlusion graph not ported (frustum AABB
  only, audited no false negatives for starter
  sections); translucent sorting is per-section.
  Tinted/stained glass and brittle/frosted ice are
  not starter block definitions (skipRendering rules
  implemented/audited, blocks deferred). Generated
  held items are flat two-sided sprites, not OG
  builtin/generated alpha-outline extrusion. Outline
  ribbons reproduce OG line width/colour/depth;
  OG VIEW_OFFSET_Z_LAYERING is polygon offset here.
  Crumbling overlay still full-cube faces. Improved
  fog, rain/boss fog, fast-graphics leaves mode
  (cutoutLeaves=false path implemented in
  skip_rendering but not wired to an option) deferred.
  Device UNVERIFIED pending Jayson test.

- Fix batch I stream 3 worldgen/drops/sounds
  (2026-12-31): short_grass/red_shrub/brown_mushroom
  simple-block placement now applies OG
  SimpleBlockFeature canSurvive (supports_vegetation
  below; mushroom sturdy-centre below) — previously
  air-only, so patch offset y trapezoid(-3,3) floated
  grass in air/over water. Other vegetation features
  (39 simple_block, 6 block_column, 6
  vegetation_patch configured) remain omitted+counted
  except the 3 defined outputs; tree trunk/leaves
  validTreePos (air/replaceable_by_trees incl. water)
  and fallen-log ground rules audited OG-exact, no
  change. Block drops are world ItemEntities
  (popResource, pickupDelay 10, merge/pickup OG);
  direct-to-inventory deviation removed (supersedes
  C7/G4 entries above); creative drops nothing;
  falling-block failed landing spawnAtLocation.
  Chance loot (leaves/short_grass seeds), BLOCK_DROPS
  gamerule, item-entity NBT persistence still
  deferred. Mining hit sound: start + every 4 ticks
  spent destroying (ServerPlayerGameMode levelEvent
  2020; 2019 particles other ticks) — was once-only.
  Channel pools OG Library default total 30: static
  25 / streaming 5, acquire-fail drops new sound,
  never steals; Android SoundPool maxStreams 25 with
  duration-expiry active tracking + skip-new at cap,
  MediaPlayer streaming cap 5 (was SoundPool 32
  priority-1 stealing). SoundPool/MediaPlayer pitch
  clamp, pan/HRTF approximation, load latency remain
  platform behaviour. Cave audit 7b:
  dripstone_block/pointed_dripstone/sulfur/
  potent_sulfur/sulfur_spike/cinnabar/calcite/
  amethyst are NOT starter definitions — surface
  outputs substitute stone counted in
  FillReport.substituted, cave features
  (large_dripstone, dripstone_cluster,
  pointed_dripstone, sulfur_spike_cluster,
  sulfur_spike, sulfur_pool, rooted_sulfur_spring,
  large_icicle, icicle_cluster, ice_crystals,
  snow_layers, ice_crevasse, amethyst_geode)
  omitted+counted in DecorationReport; ice/
  packed_ice/blue_ice/snow_block defined and place
  for real. No new textures/sounds, no whitelist
  change, EXTRACT_VERSION stays 17. Device
  UNVERIFIED pending Jayson Helio G96 test.

- Fix batch I stream 4 perf + backgrounds (2026-12-31,
  source 0.17.0, APK/gate blocked by environmental
  EPERM on exec writes — see PORT_STATUS): chunk
  generation/lighting/meshing still atomic on the main
  thread under ms budgets (initial 5x5 terrain is
  parallel; streaming loads are not — generator stack
  is Rc-based, per-worker stacks would be needed);
  RD12 fill time/thermals on Helio G96 device-
  unverified, no FPS claim, Rust perf table pending
  perf_bench run when writes recover. Menu blur
  (OG default blurriness 5) still has no GLES pipeline:
  in-world pause darkens 0.08*blurriness, select/
  create/options rely on panorama + exact alpha-64
  menu_background tile unblurred. Dirt background only
  when panorama faces undownloaded (stated fallback,
  darkened 0.55 under the tile). Select/create
  backgrounds otherwise OG-literal (see PORT_STATUS
  stream 4 for class values). Device UNVERIFIED
  pending Jayson Helio G96 test.

- Fix batch I follow-ups (2026-12-31, Jayson): chest
  inventory-tab icon is now the isometric special
  entity model (ChestModel bottom/lid/lock boxes,
  template_chest gui [30,45,0] scale 0.625), not a
  flat front crop; christmas texture select
  (Dec 24-26) deferred. Command-block tab icon faces
  east=side/north=front/up=side exact; animated
  16x64 front/side strips use frame 0 in GUI, strip
  animation deferred. All 14 tab icons audited vs
  items/*.json (6 isometric incl. chest, 8 generated
  flat). Grass: patch_grass_* placed data is JAR-
  parsed (count/noise_threshold_count, in_square,
  WORLD_SURFACE_WG, biome, count 32/16, offset
  trapezoid x/z +-7 y +-3, air predicate) and
  SimpleBlockFeature.canSurvive gates support, so new
  chunks place no grass in/on water or unsupported;
  pre-0.17 saved chunks are sanitized on load
  (unsupported short_grass/red_shrub/brown_mushroom
  removed — migration, OG pops only on neighbour
  update). Tall grass/fern outputs remain
  omitted+counted (undefined blocks).

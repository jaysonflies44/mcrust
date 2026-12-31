# OG Audit H — whole-game sample audit vs 26.4.1 (2026-12-31)

Audit-first stream. Method: read AGENTS.md / PORT_STATUS.md /
KNOWN_DIFFERENCES.md / port-ledger.json summary (572 TESTED_PARTIAL,
11,189 INSPECTED, 0 PARITY_VERIFIED of 11,761 classes); decompiled
24 key classes individually with Vineflower 1.12.0 from
`research/original/client.jar` (Player, Inventory, Abilities,
LivingEntity, Entity, Attributes, FoodData, Options, Blocks, Items,
ItemStack, LevelChunkSection, NoiseGeneratorSettings, FlowingFluid,
WaterFluid, LavaFluid, BlockBehaviour, LevelData, ItemEntity, Mth,
Hud, GameRenderer, Block + inner) to a temp dir (not committed);
cross-checked bytecode constant pools and JAR data JSON
(dimension_type, noise_settings, version.json, blockstate/item
asset counts). Sample-verified constants/formulas per system below;
this is a sample audit, NOT parity verification of any class.
Concurrent streams own GUI/renderer/blocks/perf/sounds/particles/
items — deviations there are recorded, not edited. Fixes only in
unowned areas. No version bump / APK / full gate (per task).

## Summary counts

- Systems sample-audited: 15 (table below).
- OG classes decompiled this stream: 24; plus JAR data files.
- New deviations found this stream: 7 (1 fixed, 6 deferred).
- Fixed: 1 code fix + 3 missing constants, with targeted tests
  (`tests/h_og_audit.rs`, 2 tests PASS; c7_interaction 15 +
  g4_inventory 8 regression PASS). Note: lib build was transiently
  broken mid-audit by concurrent-stream WIP (identifier.rs,
  section_compiler.rs); green again at finish. Changed files
  rustfmt-clean.
- Pre-existing stated deviations: see KNOWN_DIFFERENCES.md
  (B2–G12 sections); not re-listed except where worst (below).

## Worst deviations (ranked)

1. **ItemStack max stack size always 64** — DEFERRED (items stream).
   OG `ItemStack.getMaxStackSize()` reads MAX_STACK_SIZE component;
   bucket=16, water_bucket/lava_bucket=1 (`items.rs:139-141` defines
   these on Item properties, tests g9/g10 verify the Item side).
   But `src/net/minecraft/world/item/item_stack.rs:118-120` hardcodes
   64, so inventory add/merge, creative pick, slot placement and
   ItemEntity merge all stack filled buckets to 64. Fix needs
   max-stack carried on ItemStack or registry lookup at call sites
   (inventory.rs:74-75, slot.rs:106-107, creative screen, item_entity)
   — coordinator/items stream.
2. **Equipment saved inside Inventory list, not OG `equipment`
   compound** — DEFERRED (save format, coordinator-sized).
   OG `Inventory.save` writes only slots 0..35; equipment is
   `LivingEntity` `equipment` compound (EntityEquipment.CODEC),
   written only when non-empty. Rust `src/platform/save.rs:129`
   iterates container_size 43 and writes slots 36..42 into the
   `Inventory` list (`save.rs:198`); OG load (`Inventory.load`,
   slot valid only <36) would drop them in vanilla. Own round-trip
   works (`save.rs:322-326`). Fix: write OG equipment compound +
   keep legacy 36..42 read for existing McRust saves.
3. **Inventory.add return semantics** — DEFERRED.
   OG `add(-1, stack)` returns true if count decreased at all
   (partial add = true), true-and-clear if infinite materials and
   no space, damaged stacks go to free slot whole. Rust
   `inventory.rs:97` returns true only when fully added, false on
   partial/no-slot; no damaged/infinite branches (no damage system,
   no player ref). Callers depend on current semantics for dropping
   leftovers (`inventory_menu.rs:452`, `android/mod.rs:726`:
   `if !add && !leftover.is_empty() { drop }`) — changing return
   alone would lose leftovers; fix must update those callers to
   check leftover emptiness (GUI/android-owned).
4. **Starter loadout** (pre-existing, stated): 64×9 hotbar grant
   (`local_player.rs:804-820`); OG spawn inventory is empty.
5. **Effective render distance capped at 3** (pre-existing, stated
   perf guard): `options.rs:1066,1154`; OG option 2..32 default 12.
6. **Options table incomplete**: 93 modeled defs vs 117 OG
   `access.process` storage keys in decompiled Options. Unmodeled:
   preferDXGIPresent, macFullscreenMenuVisibility, debugGuiScale,
   lastServer, hideServerAddress, advancedItemTooltips,
   pauseOnLostFocus, overrideWidth/Height, useNativeTransport,
   tutorialStep, ctrlClickEmulatesRightClick, glDebugVerbosity,
   skipMultiplayerWarning, joinedFirstServer, syncChunkWrites,
   sharePresence, onboardAccessibility, startedCleanly (key_/
   soundCategory_/modelPart_/lang/resourcePacks handled elsewhere).
   Unknown keys are preserved on options.txt round-trip (c9 test),
   so no data loss; defaults/consumers absent. Also guiScale range
   hardcoded 0..4 (`options.rs:299`) vs OG ClampingLazyMaxIntRange
   0..calculateScale; render/simulation distance max hardcoded 32
   vs OG 32 only if maxMemory >= 1e9 else 16.
7. **world_gen_settings dimensions empty** (pre-existing, stated):
   `save.rs:418` writes `dimensions:{}`; OG writes level stems.

## Fixed this stream

- `Inventory::is_empty` ignored equipment; OG checks items AND
  equipment. Fixed `inventory.rs:137-140`.
- Added missing OG constants SLOT_BODY_ARMOR=41, SLOT_SADDLE=42,
  POP_TIME_DURATION=5 (`inventory.rs:15-19`).
- Tests: `tests/h_og_audit.rs` (2 tests PASS).

## Audit table

| System | Classes/data checked (OG ref) | Sample verified exact | Deviations | Fixed / Deferred |
|---|---|---|---|---|
| Registries | Blocks, Items (decompiled); JAR assets | 1,311 blocks / 1,686 items exact count+order; JAR blockstates 1,313 = 1,311 + item_frame/glow_item_frame (entities, correctly not blocks); starter ids air0 stone1 grass8 dirt9 cobble12 planks13 bedrock36 water37 lava38 sand39 log51 leaves94 glass110 obsidian237 | Only starter+H-surface definitions; rest reserved name/id (stated C1) | Deferred (stated) |
| Chunks | LevelChunkSection, Strategy/PalettedContainer (Rust vs C2 evidence), Heightmap types | Palette thresholds 0 single / 1-4 linear-4 / 5-8 hashmap / 9+ global; biome 0/1-3 linear/global; index ((y<<4)\|z)<<4\|x; 6 heightmap types+usages; overworld 24 sections | — | — |
| Worldgen | NoiseGeneratorSettings, dimension_type/overworld.json, noise_settings/overworld.json, version.json | min_y -64 height/logical 384, sea_level 63, default_fluid water, legacy_random false, aquifers present, coordinate_scale 1.0, ambient_light 0.0, sky #78a7ff fog #c0d8ff cloud_height 192.33 (JSON); NoiseSettings presets + guardY; DimensionType Y_SIZE 4064 MAX_Y 2031 MIN_Y -2032 + validation order | Starter-palette substitution/omission counted (stated G8); surface rules owned by concurrent stream, not re-audited | Deferred (stated) |
| Lighting | LightEngine constants, CardinalLighting, BlockBehaviour defaults | MAX_LEVEL 15, MIN_OPACITY 1; cardinal DEFAULT (0.5,1.0,0.8,0.8,0.6,0.6) NETHER (0.9,0.9,0.8,0.8,0.6,0.6); Properties defaults friction 0.6 speed/jump factor 1.0 destroy/explosion 0 | Partial-face AO, improved fog (stated G7) | Deferred (stated, renderer-owned) |
| Physics | Player, LivingEntity, Entity, Attributes (decompiled+bytecode CP) | Player 0.6×1.8 eye 1.62, swim 0.6 eye 0.4, speed 0.1; gravity 0.08 jump 0.42 step 0.6 sneak 0.3 safe-fall 3.0; air drag 0.91/0.98, friction speed 0.21600002/f³ (f>0.6), sprint +0.3, jump sprint boost 0.2, fluid falling gravity/16, -0.003 equilibrium; air supply 300; attributes defaults sampled (max_health 20, armor 0, ranges in CP) | Elytra/climbable/effects deferred (stated) | — |
| Interaction | Player.getDestroySpeed, BlockBehaviour.getDestroyProgress, MultiPlayerGameMode consts | Reach 4.5 block / 3.0 entity strict; destroy speed: mining-efficiency only if speed>1, ×block_break_speed, ×submerged 0.2 eyes-in-water, /5 airborne; progress speed/hardness/30-or-100, hardness -1 → 0; destroy cooldown 5 | Dig-speed/fatigue effects absent (no effects, stated) | Deferred (stated) |
| Survival | FoodData, FoodConstants (decompiled+CP), Player XP | Food 20/sat 5.0/exhaustion 0; drain >4.0 sat-then-food, peaceful no food drain; fast regen food≥20 sat>0 10t heal min(sat,6)/6; slow food≥18 80t heal1 +6 exh; starve 80t floors health>10/Hard/Normal>1; hasEnoughFood >6; addExhaustion cap 40; XP needed 7+2L / 37+5(L-15) / 112+9(L-30), give points/loops + score (caller) exact; exhaustion jump .05 sprint-jump .2 mine .005 sprint .1/cm swim .01 attack .1 | No food items/eating caller, no XP sources (stated G3) | Deferred (stated) |
| Fluids | WaterFluid, LavaFluid, FlowingFluid (decompiled) | Water tick5 drop1 slope4 flow0.014 source-conversion default true; lava tick30/10fast drop2/1 slope2/4 flow0.002333…/0.007 light15 source-conversion default false | animateTick particles/sounds, fire spread (stated G9/G10; particles/sounds streams) | Deferred (stated) |
| GUI layout | Hud (decompiled), options screens (stated G1/G2) | Hotbar 182×22 at w/2-91,h-22; selection -91-1+slot*20, 24×23; hearts 9px/8 sep/10 per row; tool highlight 40t | GUI stream owns screens; not edited. Known: portrait flat, recipe book disabled etc. (KNOWN_DIFFERENCES G4) | Deferred (GUI-owned) |
| Rendering | GameRenderer, fog/lightmap consts | FOV option 30..110 default 70, storage codec (v-70)/40; sky/fog colours from dimension JSON | Render cap 3, fog horizon band, star cap 400 (stated G7); renderer stream owns | Deferred (stated) |
| Sounds | — (stream E/G12) | Cited only: G12 sounds.json 2,049 events, tests/g12_sounds.rs + tests/h_sounds.rs (stream E) | Biome music, nether ambient etc. (stated G12) | Cited, not re-audited |
| Save | Player/LivingEntity/FoodData save fields, PrimaryLevelData, RegionFile, NBT | DataVersion 5141, storage version 19133, Version{Name,Id,Snapshot,Series main}, spawn compound, difficulty_settings; player Pos/Motion/Rotation, SelectedItemSlot, XpP/XpLevel/XpTotal/XpSeed/Score, food fields+defaults (20/0/5.0/0.0), abilities Packed defaults (mayBuild true, fly 0.05, walk 0.1), Health/Air300/Fire; region sector 4096, 8192 header, zlib default id2/gzip1; chunk palette+data, status minecraft:full, heightmaps final 4 | Equipment-in-Inventory (#2), dimensions:{} (#7), no entities/block-entities/structures in chunk payload (stated C9) | Deferred #2/#7 |
| Options | Options (decompiled, 117 storage keys) | Sampled defaults exact: fov70 sens0.5 gamma0.5 guiScale0 render12 sim12 mipmap4 biomeBlend2 cloudRange128 weatherRadius10 menuBlur5 chunkFade0.75 glintSpeed0.5 glintStrength0.75 chatHeightUnfocused 70/160, bobView/ao/entityShadows/vsync true, particles all, mainHand right, attackIndicator crosshair | 19 unmodeled keys, guiScale cap 4, distance max memory rule (#6) | Deferred #6 |
| Creative | CreativeModeTabs (Rust vs G5 evidence), Abilities, GameType | 14 tabs OG order/row/col; GameType ids 0-3, creative abilities mayfly/instabuild/invulnerable; flying speed 0.05 ×2 sprint, non-flying 0.026/0.02, vertical ×3, double-jump window 7t | Tab contents starter-filtered (stated G5); max-stack bug hits creative pick (#1) | Deferred #1 |
| Animations | LivingEntity swing/walk, HumanoidModel | Swing duration 6, restart gate ticks 1..=3, walk speed set 1.5 sample, swim amount ±0.09/tick, deathTime clamp 20 | CameraAnimState spawn convergence, hurtDir 0 env (stated G11) | Deferred (stated) |
| Inventory | Inventory (decompiled) | Size36 selection9 offhand40 container43; add order selected→offhand→0..35→free; max min(99,item max); setSelectedSlot throws outside 0..8 | is_empty equipment (FIXED); add return (#3); max-stack source (#1); popTime not set on add (no popTime field) | Fixed 1; deferred #1/#3 |

## Notes for coordinator

- Targeted tests green (h_og_audit 2, c7 15, g4 8); no full gate
  run per task. No current caller of Inventory::is_empty found.
- Ledger/PORT_STATUS/KNOWN_DIFFERENCES not updated by this stream
  (audit-first, concurrent editors); fold #1/#2/#3/#6 into
  KNOWN_DIFFERENCES at integration.
- No parity claims: all sampled systems remain TESTED_PARTIAL.

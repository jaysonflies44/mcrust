# FIRST_PLAYABLE_BASE Plan — McRust

Generated 2026-12-30 (master prompt §9, §20.1A, §24.12). Milestones:
A audit (this) → B minimum foundation → C FIRST_PLAYABLE_BASE → stop
before D expansion. The 120 classes below are the named starting
set; each was verified present in the JAR. Dependencies discovered while
porting are added to the ledger — this list is a floor, not a ceiling, and
classes not listed remain NOT_STARTED, never NOT_APPLICABLE.

Per-class rule (master prompt §4/§6): before any class is ported in B/C it
is decompiled individually (Vineflower sample-verified in A) and checked
against its bytecode; decompiled output stays local under
`research/decompiled/`, never in docs or source zips.

## Named classes by system

| System | Original class | Rust destination |
|---|---|---|
| Startup / menu / lifecycle (Phases 3, 14) | net/minecraft/client/main/Main | src/net/minecraft/client/main/main.rs |
| Startup / menu / lifecycle (Phases 3, 14) | net/minecraft/client/main/GameConfig | src/net/minecraft/client/main/game_config.rs |
| Startup / menu / lifecycle (Phases 3, 14) | net/minecraft/client/Minecraft | src/net/minecraft/client/minecraft.rs |
| Startup / menu / lifecycle (Phases 3, 14) | net/minecraft/SharedConstants | src/net/minecraft/shared_constants.rs |
| Startup / menu / lifecycle (Phases 3, 14) | net/minecraft/DetectedVersion | src/net/minecraft/detected_version.rs |
| Startup / menu / lifecycle (Phases 3, 14) | net/minecraft/client/DeltaTracker | src/net/minecraft/client/delta_tracker.rs |
| Startup / menu / lifecycle (Phases 3, 14) | net/minecraft/client/Options | src/net/minecraft/client/options.rs |
| Startup / menu / lifecycle (Phases 3, 14) | net/minecraft/client/gui/screens/Screen | src/net/minecraft/client/gui/screens/screen.rs |
| Startup / menu / lifecycle (Phases 3, 14) | net/minecraft/client/gui/screens/TitleScreen | src/net/minecraft/client/gui/screens/title_screen.rs |
| Startup / menu / lifecycle (Phases 3, 14) | net/minecraft/client/gui/screens/PauseScreen | src/net/minecraft/client/gui/screens/pause_screen.rs |
| Startup / menu / lifecycle (Phases 3, 14) | net/minecraft/client/gui/components/Button | src/net/minecraft/client/gui/components/button.rs |
| Startup / menu / lifecycle (Phases 3, 14) | net/minecraft/client/gui/Gui | src/net/minecraft/client/gui/gui.rs |
| Startup / menu / lifecycle (Phases 3, 14) | net/minecraft/client/gui/Hud | src/net/minecraft/client/gui/hud.rs |
| Startup / menu / lifecycle (Phases 3, 14) | com/mojang/blaze3d/platform/Window | src/com/mojang/blaze3d/platform/window.rs |
| Resources / identifiers (Phase 4) | net/minecraft/resources/Identifier | src/net/minecraft/resources/identifier.rs |
| Resources / identifiers (Phase 4) | net/minecraft/resources/ResourceKey | src/net/minecraft/resources/resource_key.rs |
| Resources / identifiers (Phase 4) | net/minecraft/server/packs/resources/ResourceManager | src/net/minecraft/server/packs/resources/resource_manager.rs |
| Resources / identifiers (Phase 4) | net/minecraft/server/packs/resources/MultiPackResourceManager | src/net/minecraft/server/packs/resources/multi_pack_resource_manager.rs |
| Resources / identifiers (Phase 4) | net/minecraft/server/packs/resources/ReloadableResourceManager | src/net/minecraft/server/packs/resources/reloadable_resource_manager.rs |
| Resources / identifiers (Phase 4) | net/minecraft/client/resources/model/ModelManager | src/net/minecraft/client/resources/model/model_manager.rs |
| Resources / identifiers (Phase 4) | net/minecraft/client/renderer/texture/TextureAtlas | src/net/minecraft/client/renderer/texture/texture_atlas.rs |
| Resources / identifiers (Phase 4) | net/minecraft/client/renderer/texture/TextureManager | src/net/minecraft/client/renderer/texture/texture_manager.rs |
| Math / geometry / positions (Phase 5) | net/minecraft/util/Mth | src/net/minecraft/util/mth.rs |
| Math / geometry / positions (Phase 5) | net/minecraft/core/Vec3i | src/net/minecraft/core/vec3i.rs |
| Math / geometry / positions (Phase 5) | net/minecraft/core/BlockPos | src/net/minecraft/core/block_pos.rs |
| Math / geometry / positions (Phase 5) | net/minecraft/core/SectionPos | src/net/minecraft/core/section_pos.rs |
| Math / geometry / positions (Phase 5) | net/minecraft/world/level/ChunkPos | src/net/minecraft/world/level/chunk_pos.rs |
| Math / geometry / positions (Phase 5) | net/minecraft/core/Direction | src/net/minecraft/core/direction.rs |
| Math / geometry / positions (Phase 5) | net/minecraft/world/phys/Vec3 | src/net/minecraft/world/phys/vec3.rs |
| Math / geometry / positions (Phase 5) | net/minecraft/world/phys/AABB | src/net/minecraft/world/phys/aabb.rs |
| Math / geometry / positions (Phase 5) | net/minecraft/world/phys/shapes/VoxelShape | src/net/minecraft/world/phys/shapes/voxel_shape.rs |
| Math / geometry / positions (Phase 5) | net/minecraft/world/phys/shapes/Shapes | src/net/minecraft/world/phys/shapes/shapes.rs |
| Registries / blocks / items (Phase 6) | net/minecraft/core/Registry | src/net/minecraft/core/registry.rs |
| Registries / blocks / items (Phase 6) | net/minecraft/core/MappedRegistry | src/net/minecraft/core/mapped_registry.rs |
| Registries / blocks / items (Phase 6) | net/minecraft/core/Holder | src/net/minecraft/core/holder.rs |
| Registries / blocks / items (Phase 6) | net/minecraft/core/IdMap | src/net/minecraft/core/id_map.rs |
| Registries / blocks / items (Phase 6) | net/minecraft/core/registries/Registries | src/net/minecraft/core/registries/registries.rs |
| Registries / blocks / items (Phase 6) | net/minecraft/core/registries/BuiltInRegistries | src/net/minecraft/core/registries/built_in_registries.rs |
| Registries / blocks / items (Phase 6) | net/minecraft/world/level/block/Block | src/net/minecraft/world/level/block/block.rs |
| Registries / blocks / items (Phase 6) | net/minecraft/world/level/block/Blocks | src/net/minecraft/world/level/block/blocks.rs |
| Registries / blocks / items (Phase 6) | net/minecraft/world/level/block/state/BlockBehaviour | src/net/minecraft/world/level/block/state/block_behaviour.rs |
| Registries / blocks / items (Phase 6) | net/minecraft/world/level/block/state/BlockState | src/net/minecraft/world/level/block/state/block_state.rs |
| Registries / blocks / items (Phase 6) | net/minecraft/world/level/block/state/StateDefinition | src/net/minecraft/world/level/block/state/state_definition.rs |
| Registries / blocks / items (Phase 6) | net/minecraft/world/level/block/state/StateHolder | src/net/minecraft/world/level/block/state/state_holder.rs |
| Registries / blocks / items (Phase 6) | net/minecraft/world/item/Item | src/net/minecraft/world/item/item.rs |
| Registries / blocks / items (Phase 6) | net/minecraft/world/item/Items | src/net/minecraft/world/item/items.rs |
| Registries / blocks / items (Phase 6) | net/minecraft/world/item/ItemStack | src/net/minecraft/world/item/item_stack.rs |
| Registries / blocks / items (Phase 6) | net/minecraft/world/item/BlockItem | src/net/minecraft/world/item/block_item.rs |
| World / chunk (Phase 7) | net/minecraft/world/level/Level | src/net/minecraft/world/level/level.rs |
| World / chunk (Phase 7) | net/minecraft/world/level/BlockGetter | src/net/minecraft/world/level/block_getter.rs |
| World / chunk (Phase 7) | net/minecraft/world/level/LevelHeightAccessor | src/net/minecraft/world/level/level_height_accessor.rs |
| World / chunk (Phase 7) | net/minecraft/world/level/chunk/ChunkAccess | src/net/minecraft/world/level/chunk/chunk_access.rs |
| World / chunk (Phase 7) | net/minecraft/world/level/chunk/LevelChunk | src/net/minecraft/world/level/chunk/level_chunk.rs |
| World / chunk (Phase 7) | net/minecraft/world/level/chunk/LevelChunkSection | src/net/minecraft/world/level/chunk/level_chunk_section.rs |
| World / chunk (Phase 7) | net/minecraft/world/level/chunk/PalettedContainer | src/net/minecraft/world/level/chunk/paletted_container.rs |
| World / chunk (Phase 7) | net/minecraft/world/level/chunk/DataLayer | src/net/minecraft/world/level/chunk/data_layer.rs |
| World / chunk (Phase 7) | net/minecraft/world/level/levelgen/Heightmap | src/net/minecraft/world/level/levelgen/heightmap.rs |
| World / chunk (Phase 7) | net/minecraft/client/multiplayer/ClientLevel | src/net/minecraft/client/multiplayer/client_level.rs |
| World / chunk (Phase 7) | net/minecraft/client/multiplayer/ClientChunkCache | src/net/minecraft/client/multiplayer/client_chunk_cache.rs |
| World generation scope (Phase 8) | net/minecraft/util/RandomSource | src/net/minecraft/util/random_source.rs |
| World generation scope (Phase 8) | net/minecraft/world/level/levelgen/RandomSupport | src/net/minecraft/world/level/levelgen/random_support.rs |
| World generation scope (Phase 8) | net/minecraft/world/level/levelgen/WorldgenRandom | src/net/minecraft/world/level/levelgen/worldgen_random.rs |
| World generation scope (Phase 8) | net/minecraft/world/level/levelgen/PositionalRandomFactory | src/net/minecraft/world/level/levelgen/positional_random_factory.rs |
| World generation scope (Phase 8) | net/minecraft/world/level/levelgen/RandomState | src/net/minecraft/world/level/levelgen/random_state.rs |
| World generation scope (Phase 8) | net/minecraft/world/level/levelgen/NoiseGeneratorSettings | src/net/minecraft/world/level/levelgen/noise_generator_settings.rs |
| World generation scope (Phase 8) | net/minecraft/world/level/levelgen/NoiseBasedChunkGenerator | src/net/minecraft/world/level/levelgen/noise_based_chunk_generator.rs |
| World generation scope (Phase 8) | net/minecraft/world/level/levelgen/densityfunction/DensityFunction | src/net/minecraft/world/level/levelgen/densityfunction/density_function.rs |
| World generation scope (Phase 8) | net/minecraft/world/level/levelgen/densityfunction/DensityFunctions | src/net/minecraft/world/level/levelgen/densityfunction/density_functions.rs |
| World generation scope (Phase 8) | net/minecraft/world/level/levelgen/synth/NormalNoise | src/net/minecraft/world/level/levelgen/synth/normal_noise.rs |
| World generation scope (Phase 8) | net/minecraft/world/level/levelgen/synth/PerlinNoise | src/net/minecraft/world/level/levelgen/synth/perlin_noise.rs |
| World generation scope (Phase 8) | net/minecraft/world/level/biome/Biome | src/net/minecraft/world/level/biome/biome.rs |
| World generation scope (Phase 8) | net/minecraft/world/level/biome/MultiNoiseBiomeSource | src/net/minecraft/world/level/biome/multi_noise_biome_source.rs |
| World generation scope (Phase 8) | net/minecraft/world/level/dimension/DimensionType | src/net/minecraft/world/level/dimension/dimension_type.rs |
| World generation scope (Phase 8) | net/minecraft/world/level/dimension/BuiltinDimensionTypes | src/net/minecraft/world/level/dimension/builtin_dimension_types.rs |
| Lighting / fluids scope (Phase 9) | net/minecraft/world/level/lighting/LevelLightEngine | src/net/minecraft/world/level/lighting/level_light_engine.rs |
| Lighting / fluids scope (Phase 9) | net/minecraft/world/level/lighting/SkyLightEngine | src/net/minecraft/world/level/lighting/sky_light_engine.rs |
| Lighting / fluids scope (Phase 9) | net/minecraft/world/level/lighting/BlockLightEngine | src/net/minecraft/world/level/lighting/block_light_engine.rs |
| Lighting / fluids scope (Phase 9) | net/minecraft/world/level/material/Fluid | src/net/minecraft/world/level/material/fluid.rs |
| Lighting / fluids scope (Phase 9) | net/minecraft/world/level/material/Fluids | src/net/minecraft/world/level/material/fluids.rs |
| Lighting / fluids scope (Phase 9) | net/minecraft/world/level/material/FlowingFluid | src/net/minecraft/world/level/material/flowing_fluid.rs |
| Player / physics / interaction (Phases 10, 11) | net/minecraft/world/entity/Entity | src/net/minecraft/world/entity/entity.rs |
| Player / physics / interaction (Phases 10, 11) | net/minecraft/world/entity/LivingEntity | src/net/minecraft/world/entity/living_entity.rs |
| Player / physics / interaction (Phases 10, 11) | net/minecraft/world/entity/MoverType | src/net/minecraft/world/entity/mover_type.rs |
| Player / physics / interaction (Phases 10, 11) | net/minecraft/world/entity/player/Player | src/net/minecraft/world/entity/player/player.rs |
| Player / physics / interaction (Phases 10, 11) | net/minecraft/world/entity/player/Inventory | src/net/minecraft/world/entity/player/inventory.rs |
| Player / physics / interaction (Phases 10, 11) | net/minecraft/world/entity/player/Abilities | src/net/minecraft/world/entity/player/abilities.rs |
| Player / physics / interaction (Phases 10, 11) | net/minecraft/client/player/LocalPlayer | src/net/minecraft/client/player/local_player.rs |
| Player / physics / interaction (Phases 10, 11) | net/minecraft/client/multiplayer/MultiPlayerGameMode | src/net/minecraft/client/multiplayer/multi_player_game_mode.rs |
| Player / physics / interaction (Phases 10, 11) | net/minecraft/world/level/ClipContext | src/net/minecraft/world/level/clip_context.rs |
| Player / physics / interaction (Phases 10, 11) | net/minecraft/world/phys/BlockHitResult | src/net/minecraft/world/phys/block_hit_result.rs |
| Player / physics / interaction (Phases 10, 11) | net/minecraft/world/phys/HitResult | src/net/minecraft/world/phys/hit_result.rs |
| Player / physics / interaction (Phases 10, 11) | net/minecraft/world/inventory/AbstractContainerMenu | src/net/minecraft/world/inventory/abstract_container_menu.rs |
| Player / physics / interaction (Phases 10, 11) | net/minecraft/world/inventory/InventoryMenu | src/net/minecraft/world/inventory/inventory_menu.rs |
| Player / physics / interaction (Phases 10, 11) | net/minecraft/world/level/GameType | src/net/minecraft/world/level/game_type.rs |
| Integrated server / session subset (Phase 12) | net/minecraft/client/server/IntegratedServer | src/net/minecraft/client/server/integrated_server.rs |
| Integrated server / session subset (Phase 12) | net/minecraft/server/MinecraftServer | src/net/minecraft/server/minecraft_server.rs |
| Integrated server / session subset (Phase 12) | net/minecraft/server/level/ServerLevel | src/net/minecraft/server/level/server_level.rs |
| Integrated server / session subset (Phase 12) | net/minecraft/server/level/ServerChunkCache | src/net/minecraft/server/level/server_chunk_cache.rs |
| Integrated server / session subset (Phase 12) | net/minecraft/server/level/ChunkMap | src/net/minecraft/server/level/chunk_map.rs |
| Integrated server / session subset (Phase 12) | net/minecraft/client/multiplayer/ClientPacketListener | src/net/minecraft/client/multiplayer/client_packet_listener.rs |
| Integrated server / session subset (Phase 12) | net/minecraft/network/Connection | src/net/minecraft/network/connection.rs |
| Integrated server / session subset (Phase 12) | net/minecraft/network/protocol/game/ClientboundLevelChunkWithLightPacket | src/net/minecraft/network/protocol/game/clientbound_level_chunk_with_light_packet.rs |
| Integrated server / session subset (Phase 12) | net/minecraft/network/protocol/game/ServerboundPlayerActionPacket | src/net/minecraft/network/protocol/game/serverbound_player_action_packet.rs |
| Integrated server / session subset (Phase 12) | net/minecraft/network/protocol/game/ServerboundUseItemOnPacket | src/net/minecraft/network/protocol/game/serverbound_use_item_on_packet.rs |
| Rendering / meshing (Phase 13) | net/minecraft/client/Camera | src/net/minecraft/client/camera.rs |
| Rendering / meshing (Phase 13) | net/minecraft/client/renderer/GameRenderer | src/net/minecraft/client/renderer/game_renderer.rs |
| Rendering / meshing (Phase 13) | net/minecraft/client/renderer/LevelRenderer | src/net/minecraft/client/renderer/level_renderer.rs |
| Rendering / meshing (Phase 13) | net/minecraft/client/renderer/chunk/SectionCompiler | src/net/minecraft/client/renderer/chunk/section_compiler.rs |
| Rendering / meshing (Phase 13) | net/minecraft/client/renderer/chunk/SectionRenderDispatcher | src/net/minecraft/client/renderer/chunk/section_render_dispatcher.rs |
| Rendering / meshing (Phase 13) | net/minecraft/client/renderer/block/BlockStateModelSet | src/net/minecraft/client/renderer/block/block_state_model_set.rs |
| Rendering / meshing (Phase 13) | net/minecraft/client/renderer/block/dispatch/BlockStateModel | src/net/minecraft/client/renderer/block/dispatch/block_state_model.rs |
| Rendering / meshing (Phase 13) | com/mojang/blaze3d/systems/RenderSystem | src/com/mojang/blaze3d/systems/render_system.rs |
| Input (Phase 14) | net/minecraft/client/KeyMapping | src/net/minecraft/client/key_mapping.rs |
| Input (Phase 14) | net/minecraft/client/MouseHandler | src/net/minecraft/client/mouse_handler.rs |
| Input (Phase 14) | net/minecraft/client/KeyboardHandler | src/net/minecraft/client/keyboard_handler.rs |
| Persistence (Phase 15) | net/minecraft/world/level/storage/LevelStorageSource | src/net/minecraft/world/level/storage/level_storage_source.rs |
| Persistence (Phase 15) | net/minecraft/world/level/storage/PrimaryLevelData | src/net/minecraft/world/level/storage/primary_level_data.rs |
| Persistence (Phase 15) | net/minecraft/world/level/chunk/storage/RegionFile | src/net/minecraft/world/level/chunk/storage/region_file.rs |
| Persistence (Phase 15) | net/minecraft/nbt/CompoundTag | src/net/minecraft/nbt/compound_tag.rs |
| Persistence (Phase 15) | net/minecraft/nbt/NbtIo | src/net/minecraft/nbt/nbt_io.rs |

## Milestone B — minimum foundation (bounded tasks, in order)

- B1: DONE 2026-12-30 (crate `mcrust`, 120-class mirrored layout,
  harness green, MinecraftDecompiler decided not needed — DECISIONS.md).
  Original scope: Cargo workspace/crate layout mirroring the package tree for the
  named class set only; build + test harness green on host; decide
  MinecraftDecompiler necessity from evidence (names are unobfuscated).
- B2: DONE 2026-12-30 (java_compat helpers, Mth, 15-class RandomSource
  family TESTED_PARTIAL, transcription-differential tests; deferred
  members/family classes in UNIMPLEMENTED.md). Original scope:
  Java-compat primitives actually needed first (numeric overflow/
  narrowing, Mth, RandomSource family) with differential tests.
- B3: DONE 2026-12-30 (raw GLES 3.0 FFI + Java Activity/GLSurfaceView +
  raw JNI, zero deps; signed shell-proof McRust_0.1.0.apk host-audited,
  device run pending; touch mapping designed in ANDROID.md). Original
  scope: platform shell decision with evidence: rendering backend
  (Vulkan/GLES via a Rust stack), Android Activity/surface lifecycle,
  touch input mapping. No game rules in platform code.
- B4: DONE 2026-12-30 (src/platform/ pipeline skeleton, zero deps;
  tools/fetch_assets.py host fetcher; live manifest→metadata→index-36
  chain verified + cached outside source; live index hash/totalSize
  differ from audit snapshot — ASSETS_AND_DATA.md; no on-device
  download/INTERNET yet, DECISIONS.md B4). Original scope: official
  asset pipeline skeleton: version metadata → asset index 36 →
  hash/size-verified, content-addressed, atomic cache; failure is
  reported, never faked as present.
- B5: DONE 2026-12-30 (src/platform/log.rs diagnostics/logging +
  panic hook, zero deps; tools/gate.py single-command gate +
  tools/ledger_check.py; AGENTS.md gate rule). Original scope:
  Diagnostics/logging + ledger update workflow wired into every task.
  Milestone B verdict: PARTIALLY_COMPLETE — B1-B5 tasks done, but
  foundation partials remain (device run pending, on-device asset
  fetch in C, Phase 1 subphases partial); see PORT_STATUS.md.
- C1: DONE 2026-12-30 (see PORT_STATUS.md C1 summary; gate green).
- C2: DONE 2026-12-30 (see PORT_STATUS.md C2 summary; gate green). Chunk/section/palette storage + heightmaps (Phases 5, 7).
- C3a: DONE 2026-12-30 (see PORT_STATUS.md C3a summary; gate green).
  C3 split into C3a (noise primitives + density-function graph
  evaluation + RandomState construction for overworld final_density,
  Phase 8.1-8.3 subset) and C3b (terrain fill/surface/spawn).
- C3b: DONE 2026-12-30 (see PORT_STATUS.md C3b summary; gate green).
  C3 verdict PARTIALLY_COMPLETE (fluids/biome/carvers/features
  deferred).
- C5: DONE 2026-12-30 (meshing/GLES render + official client-JAR download, APK 0.2.0; device test pending).
- C6: DONE 2026-12-30 (player physics/collision/camera + Android touch, APK 0.3.0; device test pending).
- C7: DONE 2026-12-30 (raycast/breaking/placement/hotbar/inventory, APK 0.4.0; device test pending).
- C8: DONE 2026-12-30 (title/menu/pause/HUD + integrated-server decision, APK 0.5.0; device test pending).
- C9: DONE 2026-12-30 (save/load round-trip Phase 15 subset, APK 0.6.0; device test pending).
- C10: PARTIALLY_COMPLETE 2026-12-31 (host acceptance PASS: tests/c10_acceptance.rs 15 steps executed; device acceptance pending Jayson; record in ACCEPTANCE_FIRST_PLAYABLE_BASE.md). Stop before D.
- C4: DONE 2026-12-30 (see PORT_STATUS.md C4 summary; gate green).
  Sky/block lighting Phase 9.1-9.5 subset. C5 next (meshing from
  real blockstate/model/texture + GLES rendering, Phase 13; APK
  rebuild + source zip).
  Registries + starter block/item definitions +
  block states (Phase 6, Milestone C step 1 below): port the named
  registry/block-state classes per §4/§6 (decompile + bytecode first),
  starter set from BASE_GAME_SCOPE.md.

## Milestone C — vertical slice microtask order (across phases)

1. Registries + starter block/item definitions + block states (Phase 6).
2. Chunk/section/palette storage + heightmaps (Phases 5, 7).
3. Traced terrain generation for stated scope + spawn (Phase 8 subset).
4. Sky/block lighting for playable area (Phase 9 subset).
5. Meshing from real blockstate/model/texture data + rendering (Phase 13).
6. Player physics/collision/camera + input incl. Android touch (10, 14).
7. Raycast targeting, breaking, placement, hotbar/inventory (10, 11).
8. Title/menu → create/enter local world; pause/exit; HUD (14).
   Integrated-server decision from AUDIT_REPORT.md risk 1 must be made
   and documented before this step is claimed.
9. Save/load round-trip for supported data (Phase 15 subset).
10. Acceptance run + evidence record; only then is C complete.

## Acceptance checklist (master prompt §9.5)

Status 2026-12-31: harness written, host execution +
device run pending (ACCEPTANCE_FIRST_PLAYABLE_BASE.md).

- [ ] Launch app on target device; record device/build revision.
- [ ] From title/menu, create or enter a generated local world.
- [ ] Move and look around; gravity/collision behave per traced rules.
- [ ] Target a block; break it; world + rendering update correctly.
- [ ] Select a starter block in hotbar; place it; update renders.
- [ ] Pause/exit to menu; leave world.
- [ ] Reload the saved world; edits and player state persist.
- [ ] Automated tests for the loop's systems pass; results recorded.
- [x] Known limitations + exact content/system coverage written down.

Not the complete port. Name: FIRST_PLAYABLE_BASE.

# Dependency Map — McRust Milestone A

Generated 2026-12-30 from constant-pool class references, field/method/interface ref owners, and member descriptors (`tools/classfile.py`). This is the structural reference graph; call order, static-initialisation order, and runtime event relationships are NOT yet analysed (subphase 0.8 is therefore PARTIALLY_COMPLETE).

## Totals

| Measure | Count |
|---|---|
| In-JAR class→class reference edges | 107,257 |
| Distinct external referenced classes | 1,650 |
| External reference occurrences | 79,130 |
| Cross-package edges (package pairs) | 10,282 |

Full per-class dependencies and callers: `port-ledger.json`. Machine-readable graph: `research/dependency_graphs/class-references.json` and `research/dependency_graphs/package-edges.json`.

## Most depended-upon classes (in-JAR callers)

| Class | Callers |
|---|---|
| net/minecraft/core/BlockPos | 1560 |
| net/minecraft/util/RandomSource | 1234 |
| net/minecraft/resources/Identifier | 1117 |
| net/minecraft/core/Holder | 1107 |
| net/minecraft/world/level/block/state/BlockState | 1107 |
| net/minecraft/network/chat/Component | 1055 |
| net/minecraft/server/level/ServerLevel | 1006 |
| net/minecraft/world/level/Level | 1000 |
| net/minecraft/world/item/ItemStack | 934 |
| net/minecraft/core/Direction | 781 |
| net/minecraft/util/Mth | 781 |
| net/minecraft/network/codec/StreamCodec | 764 |
| net/minecraft/world/phys/Vec3 | 718 |
| net/minecraft/world/entity/Entity | 708 |
| net/minecraft/world/entity/LivingEntity | 706 |
| net/minecraft/world/level/block/Block | 655 |
| net/minecraft/resources/ResourceKey | 592 |
| net/minecraft/SharedConstants | 520 |
| net/minecraft/core/registries/Registries | 505 |
| net/minecraft/core/Holder$Reference | 495 |
| net/minecraft/world/entity/player/Player | 479 |
| net/minecraft/client/Minecraft | 463 |
| net/minecraft/world/level/block/Blocks | 462 |
| net/minecraft/util/Util | 454 |
| net/minecraft/network/codec/ByteBufCodecs | 448 |
| net/minecraft/sounds/SoundEvents | 357 |
| net/minecraft/client/multiplayer/ClientLevel | 343 |
| net/minecraft/world/level/block/state/BlockBehaviour | 334 |
| net/minecraft/util/datafix/fixes/References | 331 |
| net/minecraft/world/entity/EntityType | 326 |

## Classes with most in-JAR dependencies

| Class | Dependencies |
|---|---|
| net/minecraft/client/multiplayer/ClientPacketListener | 436 |
| net/minecraft/util/datafix/DataFixers | 413 |
| net/minecraft/world/level/block/Blocks | 345 |
| net/minecraft/client/Minecraft | 308 |
| net/minecraft/server/network/ServerGamePacketListenerImpl | 274 |
| net/minecraft/server/level/ServerPlayer | 243 |
| net/minecraft/network/protocol/game/GameProtocols | 230 |
| net/minecraft/client/particle/ParticleResources | 219 |
| net/minecraft/world/entity/Entity | 197 |
| net/minecraft/server/MinecraftServer | 195 |
| net/minecraft/server/level/ServerLevel | 189 |
| net/minecraft/world/entity/LivingEntity | 179 |
| net/minecraft/world/entity/EntityTypes | 161 |
| net/minecraft/client/model/geom/LayerDefinitions | 159 |
| net/minecraft/client/multiplayer/ClientLevel | 151 |
| net/minecraft/world/item/Items | 151 |
| net/minecraft/world/entity/player/Player | 148 |
| net/minecraft/client/renderer/entity/EntityRenderers | 143 |
| net/minecraft/data/advancements/packs/VanillaAdventureAdvancements | 143 |
| net/minecraft/commands/Commands | 142 |
| net/minecraft/client/renderer/LevelRenderer | 138 |
| net/minecraft/client/player/LocalPlayer | 137 |
| net/minecraft/client/data/models/BlockModelGenerators | 136 |
| net/minecraft/network/protocol/game/ClientGamePacketListener | 129 |
| net/minecraft/world/item/enchantment/Enchantments | 127 |
| net/minecraft/server/commands/ExecuteCommand | 126 |
| net/minecraft/world/entity/Mob | 126 |
| net/minecraft/client/renderer/GameRenderer | 124 |
| net/minecraft/core/component/DataComponents | 117 |
| net/minecraft/core/registries/BuiltInRegistries | 115 |

## Top cross-package edges

| From package | To package | Edges |
|---|---|---|
| net/minecraft/world/level/block | net/minecraft/world/level/block/state | 1254 |
| net/minecraft/world/level/block | net/minecraft/core | 795 |
| net/minecraft/world/level/block | net/minecraft/world/level | 750 |
| net/minecraft/world/level/block | net/minecraft/world/level/block/state/properties | 588 |
| net/minecraft/world/level/block | net/minecraft/world/phys/shapes | 393 |
| net/minecraft/network/protocol/game | net/minecraft/network/protocol | 392 |
| net/minecraft/client/renderer/entity | net/minecraft/client/renderer/entity/state | 383 |
| net/minecraft/network/protocol/game | net/minecraft/network/codec | 336 |
| net/minecraft/world/level/block | net/minecraft/util | 315 |
| net/minecraft/network/protocol/game | net/minecraft/network | 312 |
| net/minecraft/server/commands | net/minecraft/commands | 311 |
| net/minecraft/world/level/levelgen/densityfunction/op | net/minecraft/world/level/levelgen/densityfunction | 289 |
| net/minecraft/client/particle | net/minecraft/core/particles | 278 |
| net/minecraft/util/datafix | net/minecraft/util/datafix/fixes | 275 |
| net/minecraft/client/renderer/entity | net/minecraft/world/entity | 261 |
| net/minecraft/world/level/block | net/minecraft/world | 251 |
| net/minecraft/world/level/block | net/minecraft/world/level/block/entity | 241 |
| net/minecraft/client/particle | net/minecraft/util | 236 |
| net/minecraft/world/item | net/minecraft/core | 224 |
| net/minecraft/server/commands | net/minecraft/commands/arguments | 223 |
| net/minecraft/world/level/block | net/minecraft/world/level/material | 221 |
| net/minecraft/world/level/levelgen/feature | net/minecraft/core | 220 |
| net/minecraft/world/level/block/entity | net/minecraft/core | 216 |
| net/minecraft/world/level/levelgen/structure/structures | net/minecraft/world/level/levelgen/structure | 216 |
| net/minecraft/world/entity/ai/behavior | net/minecraft/world/entity/ai/behavior/declarative | 213 |
| net/minecraft/client/particle | net/minecraft/client/multiplayer | 209 |
| net/minecraft/client/gui/screens | net/minecraft/client/gui/components | 196 |
| net/minecraft/world/level/levelgen/structure/structures | net/minecraft/core | 193 |
| net/minecraft/world/level/levelgen/structure/structures | net/minecraft/world/level | 191 |
| net/minecraft/world/level/block | net/minecraft/server/level | 188 |
| net/minecraft/client/multiplayer | net/minecraft/network/protocol/game | 186 |
| net/minecraft/world/level/block | net/minecraft/world/entity | 182 |
| net/minecraft/world/entity/ai/behavior | net/minecraft/world/entity | 177 |
| net/minecraft/world/level/levelgen/structure/structures | net/minecraft/world/level/block | 173 |
| net/minecraft/world/item | net/minecraft/world | 170 |
| net/minecraft/world/entity/ai/behavior | net/minecraft/world/entity/ai/memory | 166 |
| net/minecraft/server/commands | net/minecraft/network/chat | 160 |
| net/minecraft/client/gui/components | net/minecraft/client/gui | 157 |
| net/minecraft/world/entity/monster | net/minecraft/world/entity | 152 |
| net/minecraft/client/gui/screens/inventory | net/minecraft/client/gui/components | 149 |

## External references by top two path segments

These classes are referenced but NOT contained in the client JAR (JDK, Mojang libraries, third-party libraries). They must be identified explicitly, never pretended to be in the JAR (master prompt §20 client-only scope).

| External prefix | Reference occurrences |
|---|---|
| java/lang | 42,336 |
| com/mojang | 14,709 |
| java/util | 14,691 |
| com/google | 1,467 |
| it/unimi | 1,240 |
| java/nio | 932 |
| org/lwjgl | 698 |
| java/io | 636 |
| org/slf4j | 587 |
| org/joml | 501 |
| io/netty | 363 |
| java/net | 253 |
| java/time | 200 |
| org/apache | 197 |
| java/security | 46 |
| jdk/jfr | 46 |
| java/text | 26 |
| javax/crypto | 23 |
| javax/swing | 19 |
| com/sun | 15 |
| java/awt | 14 |
| javax/management | 14 |
| com/ibm | 13 |
| oshi/hardware | 12 |
| javax/xml | 11 |

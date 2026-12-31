# Package Tree and Rust Mapping — McRust Milestone A

Generated 2026-12-30. 573 class packages, 11,761 classes. The Rust tree mirrors the JAR package hierarchy exactly (master prompt §3): one Rust file per Java class, CamelCase converted to snake_case, nested/anonymous classes keep their own file with `$` converted to `__` (e.g. `Minecraft$Foo` → `minecraft__foo.rs`, `Main$1` → `main__1.rs`), `package-info` → `package_info.rs`, and a stem that would be a Rust keyword gets a trailing `_`. Every destination is unique (verified by `tools/verify_audit.py`) and the mapping is reversible via `port-ledger.json`.

## Packages

| Java package | Classes | Rust directory |
|---|---|---|
| com.mojang.blaze3d | 8 | src/com/mojang/blaze3d/ |
| com.mojang.blaze3d.audio | 16 | src/com/mojang/blaze3d/audio/ |
| com.mojang.blaze3d.buffers | 3 | src/com/mojang/blaze3d/buffers/ |
| com.mojang.blaze3d.font | 13 | src/com/mojang/blaze3d/font/ |
| com.mojang.blaze3d.framegraph | 10 | src/com/mojang/blaze3d/framegraph/ |
| com.mojang.blaze3d.pipeline | 14 | src/com/mojang/blaze3d/pipeline/ |
| com.mojang.blaze3d.platform | 38 | src/com/mojang/blaze3d/platform/ |
| com.mojang.blaze3d.platform.cursor | 3 | src/com/mojang/blaze3d/platform/cursor/ |
| com.mojang.blaze3d.resource | 9 | src/com/mojang/blaze3d/resource/ |
| com.mojang.blaze3d.systems | 9 | src/com/mojang/blaze3d/systems/ |
| com.mojang.blaze3d.vertex | 36 | src/com/mojang/blaze3d/vertex/ |
| com.mojang.math | 18 | src/com/mojang/math/ |
| com.mojang.realmsclient | 17 | src/com/mojang/realmsclient/ |
| com.mojang.realmsclient.client | 22 | src/com/mojang/realmsclient/client/ |
| com.mojang.realmsclient.client.worldupload | 30 | src/com/mojang/realmsclient/client/worldupload/ |
| com.mojang.realmsclient.dto | 65 | src/com/mojang/realmsclient/dto/ |
| com.mojang.realmsclient.exception | 5 | src/com/mojang/realmsclient/exception/ |
| com.mojang.realmsclient.gui | 10 | src/com/mojang/realmsclient/gui/ |
| com.mojang.realmsclient.gui.screens | 39 | src/com/mojang/realmsclient/gui/screens/ |
| com.mojang.realmsclient.gui.screens.configuration | 33 | src/com/mojang/realmsclient/gui/screens/configuration/ |
| com.mojang.realmsclient.gui.task | 10 | src/com/mojang/realmsclient/gui/task/ |
| com.mojang.realmsclient.util | 13 | src/com/mojang/realmsclient/util/ |
| com.mojang.realmsclient.util.task | 13 | src/com/mojang/realmsclient/util/task/ |
| com.mojang.renderpearl | 1 | src/com/mojang/renderpearl/ |
| com.mojang.renderpearl.api | 3 | src/com/mojang/renderpearl/api/ |
| com.mojang.renderpearl.api.buffers | 6 | src/com/mojang/renderpearl/api/buffers/ |
| com.mojang.renderpearl.api.commands | 13 | src/com/mojang/renderpearl/api/commands/ |
| com.mojang.renderpearl.api.device | 17 | src/com/mojang/renderpearl/api/device/ |
| com.mojang.renderpearl.api.pipeline | 37 | src/com/mojang/renderpearl/api/pipeline/ |
| com.mojang.renderpearl.api.textures | 7 | src/com/mojang/renderpearl/api/textures/ |
| com.mojang.renderpearl.backend | 1 | src/com/mojang/renderpearl/backend/ |
| com.mojang.renderpearl.backend.api | 7 | src/com/mojang/renderpearl/backend/api/ |
| com.mojang.renderpearl.backend.common | 4 | src/com/mojang/renderpearl/backend/common/ |
| com.mojang.renderpearl.backend.opengl | 64 | src/com/mojang/renderpearl/backend/opengl/ |
| com.mojang.renderpearl.backend.util | 7 | src/com/mojang/renderpearl/backend/util/ |
| com.mojang.renderpearl.backend.vulkan | 44 | src/com/mojang/renderpearl/backend/vulkan/ |
| com.mojang.renderpearl.backend.vulkan.checkpoints | 15 | src/com/mojang/renderpearl/backend/vulkan/checkpoints/ |
| com.mojang.renderpearl.backend.vulkan.init | 5 | src/com/mojang/renderpearl/backend/vulkan/init/ |
| com.mojang.renderpearl.frontend | 8 | src/com/mojang/renderpearl/frontend/ |
| com.mojang.renderpearl.frontend.shaders | 11 | src/com/mojang/renderpearl/frontend/shaders/ |
| com.mojang.renderpearl.util | 6 | src/com/mojang/renderpearl/util/ |
| com.mojang.renderpearl.util.dx | 8 | src/com/mojang/renderpearl/util/dx/ |
| com.mojang.renderpearl.util.dx.d3d12 | 13 | src/com/mojang/renderpearl/util/dx/d3d12/ |
| com.mojang.renderpearl.util.dx.dxgi | 8 | src/com/mojang/renderpearl/util/dx/dxgi/ |
| net.minecraft | 23 | src/net/minecraft/ |
| net.minecraft.advancements | 16 | src/net/minecraft/advancements/ |
| net.minecraft.advancements.predicates | 53 | src/net/minecraft/advancements/predicates/ |
| net.minecraft.advancements.predicates.entity | 37 | src/net/minecraft/advancements/predicates/entity/ |
| net.minecraft.advancements.triggers | 95 | src/net/minecraft/advancements/triggers/ |
| net.minecraft.client | 93 | src/net/minecraft/client/ |
| net.minecraft.client.animation | 12 | src/net/minecraft/client/animation/ |
| net.minecraft.client.animation.definitions | 17 | src/net/minecraft/client/animation/definitions/ |
| net.minecraft.client.color | 3 | src/net/minecraft/client/color/ |
| net.minecraft.client.color.block | 18 | src/net/minecraft/client/color/block/ |
| net.minecraft.client.color.item | 10 | src/net/minecraft/client/color/item/ |
| net.minecraft.client.core.registries | 3 | src/net/minecraft/client/core/registries/ |
| net.minecraft.client.data | 3 | src/net/minecraft/client/data/ |
| net.minecraft.client.data.models | 18 | src/net/minecraft/client/data/models/ |
| net.minecraft.client.data.models.blockstates | 15 | src/net/minecraft/client/data/models/blockstates/ |
| net.minecraft.client.data.models.model | 11 | src/net/minecraft/client/data/models/model/ |
| net.minecraft.client.entity | 4 | src/net/minecraft/client/entity/ |
| net.minecraft.client.gui | 32 | src/net/minecraft/client/gui/ |
| net.minecraft.client.gui.components | 137 | src/net/minecraft/client/gui/components/ |
| net.minecraft.client.gui.components.debug | 64 | src/net/minecraft/client/gui/components/debug/ |
| net.minecraft.client.gui.components.debugchart | 7 | src/net/minecraft/client/gui/components/debugchart/ |
| net.minecraft.client.gui.components.events | 4 | src/net/minecraft/client/gui/components/events/ |
| net.minecraft.client.gui.components.inventory | 13 | src/net/minecraft/client/gui/components/inventory/ |
| net.minecraft.client.gui.components.spectator | 2 | src/net/minecraft/client/gui/components/spectator/ |
| net.minecraft.client.gui.components.tabs | 12 | src/net/minecraft/client/gui/components/tabs/ |
| net.minecraft.client.gui.components.toasts | 16 | src/net/minecraft/client/gui/components/toasts/ |
| net.minecraft.client.gui.contextualbar | 6 | src/net/minecraft/client/gui/contextualbar/ |
| net.minecraft.client.gui.font | 38 | src/net/minecraft/client/gui/font/ |
| net.minecraft.client.gui.font.glyphs | 11 | src/net/minecraft/client/gui/font/glyphs/ |
| net.minecraft.client.gui.font.providers | 27 | src/net/minecraft/client/gui/font/providers/ |
| net.minecraft.client.gui.layouts | 20 | src/net/minecraft/client/gui/layouts/ |
| net.minecraft.client.gui.narration | 16 | src/net/minecraft/client/gui/narration/ |
| net.minecraft.client.gui.navigation | 11 | src/net/minecraft/client/gui/navigation/ |
| net.minecraft.client.gui.render | 11 | src/net/minecraft/client/gui/render/ |
| net.minecraft.client.gui.render.pip | 8 | src/net/minecraft/client/gui/render/pip/ |
| net.minecraft.client.gui.screens | 59 | src/net/minecraft/client/gui/screens/ |
| net.minecraft.client.gui.screens.achievement | 14 | src/net/minecraft/client/gui/screens/achievement/ |
| net.minecraft.client.gui.screens.advancements | 8 | src/net/minecraft/client/gui/screens/advancements/ |
| net.minecraft.client.gui.screens.debug | 17 | src/net/minecraft/client/gui/screens/debug/ |
| net.minecraft.client.gui.screens.dialog | 14 | src/net/minecraft/client/gui/screens/dialog/ |
| net.minecraft.client.gui.screens.dialog.body | 5 | src/net/minecraft/client/gui/screens/dialog/body/ |
| net.minecraft.client.gui.screens.dialog.input | 12 | src/net/minecraft/client/gui/screens/dialog/input/ |
| net.minecraft.client.gui.screens.friends | 25 | src/net/minecraft/client/gui/screens/friends/ |
| net.minecraft.client.gui.screens.inventory | 77 | src/net/minecraft/client/gui/screens/inventory/ |
| net.minecraft.client.gui.screens.inventory.tooltip | 11 | src/net/minecraft/client/gui/screens/inventory/tooltip/ |
| net.minecraft.client.gui.screens.multiplayer | 13 | src/net/minecraft/client/gui/screens/multiplayer/ |
| net.minecraft.client.gui.screens.options | 19 | src/net/minecraft/client/gui/screens/options/ |
| net.minecraft.client.gui.screens.options.controls | 7 | src/net/minecraft/client/gui/screens/options/controls/ |
| net.minecraft.client.gui.screens.packs | 14 | src/net/minecraft/client/gui/screens/packs/ |
| net.minecraft.client.gui.screens.recipebook | 20 | src/net/minecraft/client/gui/screens/recipebook/ |
| net.minecraft.client.gui.screens.reporting | 22 | src/net/minecraft/client/gui/screens/reporting/ |
| net.minecraft.client.gui.screens.social | 22 | src/net/minecraft/client/gui/screens/social/ |
| net.minecraft.client.gui.screens.telemetry | 5 | src/net/minecraft/client/gui/screens/telemetry/ |
| net.minecraft.client.gui.screens.worldselection | 51 | src/net/minecraft/client/gui/screens/worldselection/ |
| net.minecraft.client.gui.spectator | 10 | src/net/minecraft/client/gui/spectator/ |
| net.minecraft.client.gui.spectator.categories | 5 | src/net/minecraft/client/gui/spectator/categories/ |
| net.minecraft.client.input | 13 | src/net/minecraft/client/input/ |
| net.minecraft.client.main | 16 | src/net/minecraft/client/main/ |
| net.minecraft.client.model | 15 | src/net/minecraft/client/model/ |
| net.minecraft.client.model.ambient | 2 | src/net/minecraft/client/model/ambient/ |
| net.minecraft.client.model.animal | 1 | src/net/minecraft/client/model/animal/ |
| net.minecraft.client.model.animal.allay | 2 | src/net/minecraft/client/model/animal/allay/ |
| net.minecraft.client.model.animal.armadillo | 4 | src/net/minecraft/client/model/animal/armadillo/ |
| net.minecraft.client.model.animal.axolotl | 3 | src/net/minecraft/client/model/animal/axolotl/ |
| net.minecraft.client.model.animal.bee | 5 | src/net/minecraft/client/model/animal/bee/ |
| net.minecraft.client.model.animal.camel | 5 | src/net/minecraft/client/model/animal/camel/ |
| net.minecraft.client.model.animal.chicken | 5 | src/net/minecraft/client/model/animal/chicken/ |
| net.minecraft.client.model.animal.cow | 5 | src/net/minecraft/client/model/animal/cow/ |
| net.minecraft.client.model.animal.dolphin | 3 | src/net/minecraft/client/model/animal/dolphin/ |
| net.minecraft.client.model.animal.equine | 7 | src/net/minecraft/client/model/animal/equine/ |
| net.minecraft.client.model.animal.feline | 8 | src/net/minecraft/client/model/animal/feline/ |
| net.minecraft.client.model.animal.fish | 8 | src/net/minecraft/client/model/animal/fish/ |
| net.minecraft.client.model.animal.fox | 4 | src/net/minecraft/client/model/animal/fox/ |
| net.minecraft.client.model.animal.frog | 3 | src/net/minecraft/client/model/animal/frog/ |
| net.minecraft.client.model.animal.ghast | 3 | src/net/minecraft/client/model/animal/ghast/ |
| net.minecraft.client.model.animal.goat | 3 | src/net/minecraft/client/model/animal/goat/ |
| net.minecraft.client.model.animal.golem | 4 | src/net/minecraft/client/model/animal/golem/ |
| net.minecraft.client.model.animal.llama | 4 | src/net/minecraft/client/model/animal/llama/ |
| net.minecraft.client.model.animal.nautilus | 4 | src/net/minecraft/client/model/animal/nautilus/ |
| net.minecraft.client.model.animal.panda | 3 | src/net/minecraft/client/model/animal/panda/ |
| net.minecraft.client.model.animal.parrot | 3 | src/net/minecraft/client/model/animal/parrot/ |
| net.minecraft.client.model.animal.pig | 4 | src/net/minecraft/client/model/animal/pig/ |
| net.minecraft.client.model.animal.polarbear | 3 | src/net/minecraft/client/model/animal/polarbear/ |
| net.minecraft.client.model.animal.rabbit | 4 | src/net/minecraft/client/model/animal/rabbit/ |
| net.minecraft.client.model.animal.sheep | 4 | src/net/minecraft/client/model/animal/sheep/ |
| net.minecraft.client.model.animal.sniffer | 3 | src/net/minecraft/client/model/animal/sniffer/ |
| net.minecraft.client.model.animal.squid | 3 | src/net/minecraft/client/model/animal/squid/ |
| net.minecraft.client.model.animal.turtle | 4 | src/net/minecraft/client/model/animal/turtle/ |
| net.minecraft.client.model.animal.wolf | 4 | src/net/minecraft/client/model/animal/wolf/ |
| net.minecraft.client.model.effects | 5 | src/net/minecraft/client/model/effects/ |
| net.minecraft.client.model.geom | 12 | src/net/minecraft/client/model/geom/ |
| net.minecraft.client.model.geom.builders | 10 | src/net/minecraft/client/model/geom/builders/ |
| net.minecraft.client.model.monster.blaze | 2 | src/net/minecraft/client/model/monster/blaze/ |
| net.minecraft.client.model.monster.breeze | 2 | src/net/minecraft/client/model/monster/breeze/ |
| net.minecraft.client.model.monster.creaking | 2 | src/net/minecraft/client/model/monster/creaking/ |
| net.minecraft.client.model.monster.creeper | 2 | src/net/minecraft/client/model/monster/creeper/ |
| net.minecraft.client.model.monster.dragon | 2 | src/net/minecraft/client/model/monster/dragon/ |
| net.minecraft.client.model.monster.enderman | 2 | src/net/minecraft/client/model/monster/enderman/ |
| net.minecraft.client.model.monster.endermite | 2 | src/net/minecraft/client/model/monster/endermite/ |
| net.minecraft.client.model.monster.ghast | 2 | src/net/minecraft/client/model/monster/ghast/ |
| net.minecraft.client.model.monster.guardian | 3 | src/net/minecraft/client/model/monster/guardian/ |
| net.minecraft.client.model.monster.hoglin | 3 | src/net/minecraft/client/model/monster/hoglin/ |
| net.minecraft.client.model.monster.illager | 2 | src/net/minecraft/client/model/monster/illager/ |
| net.minecraft.client.model.monster.nautilus | 2 | src/net/minecraft/client/model/monster/nautilus/ |
| net.minecraft.client.model.monster.phantom | 2 | src/net/minecraft/client/model/monster/phantom/ |
| net.minecraft.client.model.monster.piglin | 8 | src/net/minecraft/client/model/monster/piglin/ |
| net.minecraft.client.model.monster.ravager | 2 | src/net/minecraft/client/model/monster/ravager/ |
| net.minecraft.client.model.monster.shulker | 2 | src/net/minecraft/client/model/monster/shulker/ |
| net.minecraft.client.model.monster.silverfish | 2 | src/net/minecraft/client/model/monster/silverfish/ |
| net.minecraft.client.model.monster.skeleton | 3 | src/net/minecraft/client/model/monster/skeleton/ |
| net.minecraft.client.model.monster.slime | 5 | src/net/minecraft/client/model/monster/slime/ |
| net.minecraft.client.model.monster.spider | 2 | src/net/minecraft/client/model/monster/spider/ |
| net.minecraft.client.model.monster.strider | 4 | src/net/minecraft/client/model/monster/strider/ |
| net.minecraft.client.model.monster.vex | 2 | src/net/minecraft/client/model/monster/vex/ |
| net.minecraft.client.model.monster.warden | 2 | src/net/minecraft/client/model/monster/warden/ |
| net.minecraft.client.model.monster.witch | 2 | src/net/minecraft/client/model/monster/witch/ |
| net.minecraft.client.model.monster.wither | 2 | src/net/minecraft/client/model/monster/wither/ |
| net.minecraft.client.model.monster.zombie | 10 | src/net/minecraft/client/model/monster/zombie/ |
| net.minecraft.client.model.npc | 3 | src/net/minecraft/client/model/npc/ |
| net.minecraft.client.model.object.armorstand | 3 | src/net/minecraft/client/model/object/armorstand/ |
| net.minecraft.client.model.object.banner | 3 | src/net/minecraft/client/model/object/banner/ |
| net.minecraft.client.model.object.bell | 4 | src/net/minecraft/client/model/object/bell/ |
| net.minecraft.client.model.object.boat | 4 | src/net/minecraft/client/model/object/boat/ |
| net.minecraft.client.model.object.book | 3 | src/net/minecraft/client/model/object/book/ |
| net.minecraft.client.model.object.cart | 2 | src/net/minecraft/client/model/object/cart/ |
| net.minecraft.client.model.object.chest | 2 | src/net/minecraft/client/model/object/chest/ |
| net.minecraft.client.model.object.crystal | 2 | src/net/minecraft/client/model/object/crystal/ |
| net.minecraft.client.model.object.cushion | 2 | src/net/minecraft/client/model/object/cushion/ |
| net.minecraft.client.model.object.equipment | 3 | src/net/minecraft/client/model/object/equipment/ |
| net.minecraft.client.model.object.leash | 2 | src/net/minecraft/client/model/object/leash/ |
| net.minecraft.client.model.object.projectile | 5 | src/net/minecraft/client/model/object/projectile/ |
| net.minecraft.client.model.object.skull | 6 | src/net/minecraft/client/model/object/skull/ |
| net.minecraft.client.model.object.statue | 2 | src/net/minecraft/client/model/object/statue/ |
| net.minecraft.client.model.player | 4 | src/net/minecraft/client/model/player/ |
| net.minecraft.client.multiplayer | 65 | src/net/minecraft/client/multiplayer/ |
| net.minecraft.client.multiplayer.chat | 23 | src/net/minecraft/client/multiplayer/chat/ |
| net.minecraft.client.multiplayer.chat.report | 27 | src/net/minecraft/client/multiplayer/chat/report/ |
| net.minecraft.client.multiplayer.prediction | 4 | src/net/minecraft/client/multiplayer/prediction/ |
| net.minecraft.client.multiplayer.resolver | 9 | src/net/minecraft/client/multiplayer/resolver/ |
| net.minecraft.client.particle | 232 | src/net/minecraft/client/particle/ |
| net.minecraft.client.player | 9 | src/net/minecraft/client/player/ |
| net.minecraft.client.player.inventory | 2 | src/net/minecraft/client/player/inventory/ |
| net.minecraft.client.profiling | 2 | src/net/minecraft/client/profiling/ |
| net.minecraft.client.quickplay | 7 | src/net/minecraft/client/quickplay/ |
| net.minecraft.client.renderer | 118 | src/net/minecraft/client/renderer/ |
| net.minecraft.client.renderer.block | 34 | src/net/minecraft/client/renderer/block/ |
| net.minecraft.client.renderer.block.dispatch | 23 | src/net/minecraft/client/renderer/block/dispatch/ |
| net.minecraft.client.renderer.block.dispatch.multipart | 16 | src/net/minecraft/client/renderer/block/dispatch/multipart/ |
| net.minecraft.client.renderer.block.model | 15 | src/net/minecraft/client/renderer/block/model/ |
| net.minecraft.client.renderer.block.model.properties | 1 | src/net/minecraft/client/renderer/block/model/properties/ |
| net.minecraft.client.renderer.block.model.properties.conditional | 3 | src/net/minecraft/client/renderer/block/model/properties/conditional/ |
| net.minecraft.client.renderer.block.model.properties.select | 3 | src/net/minecraft/client/renderer/block/model/properties/select/ |
| net.minecraft.client.renderer.blockentity | 41 | src/net/minecraft/client/renderer/blockentity/ |
| net.minecraft.client.renderer.blockentity.state | 31 | src/net/minecraft/client/renderer/blockentity/state/ |
| net.minecraft.client.renderer.chunk | 32 | src/net/minecraft/client/renderer/chunk/ |
| net.minecraft.client.renderer.culling | 2 | src/net/minecraft/client/renderer/culling/ |
| net.minecraft.client.renderer.debug | 37 | src/net/minecraft/client/renderer/debug/ |
| net.minecraft.client.renderer.entity | 158 | src/net/minecraft/client/renderer/entity/ |
| net.minecraft.client.renderer.entity.layers | 60 | src/net/minecraft/client/renderer/entity/layers/ |
| net.minecraft.client.renderer.entity.player | 2 | src/net/minecraft/client/renderer/entity/player/ |
| net.minecraft.client.renderer.entity.state | 106 | src/net/minecraft/client/renderer/entity/state/ |
| net.minecraft.client.renderer.extract | 3 | src/net/minecraft/client/renderer/extract/ |
| net.minecraft.client.renderer.feature | 44 | src/net/minecraft/client/renderer/feature/ |
| net.minecraft.client.renderer.feature.phase | 6 | src/net/minecraft/client/renderer/feature/phase/ |
| net.minecraft.client.renderer.feature.submit | 4 | src/net/minecraft/client/renderer/feature/submit/ |
| net.minecraft.client.renderer.fog | 4 | src/net/minecraft/client/renderer/fog/ |
| net.minecraft.client.renderer.fog.environment | 9 | src/net/minecraft/client/renderer/fog/environment/ |
| net.minecraft.client.renderer.gizmos | 8 | src/net/minecraft/client/renderer/gizmos/ |
| net.minecraft.client.renderer.item | 34 | src/net/minecraft/client/renderer/item/ |
| net.minecraft.client.renderer.item.properties | 1 | src/net/minecraft/client/renderer/item/properties/ |
| net.minecraft.client.renderer.item.properties.conditional | 17 | src/net/minecraft/client/renderer/item/properties/conditional/ |
| net.minecraft.client.renderer.item.properties.numeric | 27 | src/net/minecraft/client/renderer/item/properties/numeric/ |
| net.minecraft.client.renderer.item.properties.select | 15 | src/net/minecraft/client/renderer/item/properties/select/ |
| net.minecraft.client.renderer.oit | 2 | src/net/minecraft/client/renderer/oit/ |
| net.minecraft.client.renderer.pipeline | 18 | src/net/minecraft/client/renderer/pipeline/ |
| net.minecraft.client.renderer.pipeline.variant | 14 | src/net/minecraft/client/renderer/pipeline/variant/ |
| net.minecraft.client.renderer.rendertype | 12 | src/net/minecraft/client/renderer/rendertype/ |
| net.minecraft.client.renderer.special | 35 | src/net/minecraft/client/renderer/special/ |
| net.minecraft.client.renderer.state | 7 | src/net/minecraft/client/renderer/state/ |
| net.minecraft.client.renderer.state.gui | 13 | src/net/minecraft/client/renderer/state/gui/ |
| net.minecraft.client.renderer.state.gui.pip | 8 | src/net/minecraft/client/renderer/state/gui/pip/ |
| net.minecraft.client.renderer.state.level | 25 | src/net/minecraft/client/renderer/state/level/ |
| net.minecraft.client.renderer.texture | 38 | src/net/minecraft/client/renderer/texture/ |
| net.minecraft.client.renderer.texture.atlas | 9 | src/net/minecraft/client/renderer/texture/atlas/ |
| net.minecraft.client.renderer.texture.atlas.sources | 10 | src/net/minecraft/client/renderer/texture/atlas/sources/ |
| net.minecraft.client.resources | 18 | src/net/minecraft/client/resources/ |
| net.minecraft.client.resources.language | 7 | src/net/minecraft/client/resources/language/ |
| net.minecraft.client.resources.metadata | 1 | src/net/minecraft/client/resources/metadata/ |
| net.minecraft.client.resources.metadata.animation | 6 | src/net/minecraft/client/resources/metadata/animation/ |
| net.minecraft.client.resources.metadata.gui | 8 | src/net/minecraft/client/resources/metadata/gui/ |
| net.minecraft.client.resources.metadata.language | 2 | src/net/minecraft/client/resources/metadata/language/ |
| net.minecraft.client.resources.metadata.texture | 3 | src/net/minecraft/client/resources/metadata/texture/ |
| net.minecraft.client.resources.model | 40 | src/net/minecraft/client/resources/model/ |
| net.minecraft.client.resources.model.cuboid | 27 | src/net/minecraft/client/resources/model/cuboid/ |
| net.minecraft.client.resources.model.geometry | 8 | src/net/minecraft/client/resources/model/geometry/ |
| net.minecraft.client.resources.model.sprite | 18 | src/net/minecraft/client/resources/model/sprite/ |
| net.minecraft.client.resources.palette | 15 | src/net/minecraft/client/resources/palette/ |
| net.minecraft.client.resources.server | 34 | src/net/minecraft/client/resources/server/ |
| net.minecraft.client.resources.sounds | 29 | src/net/minecraft/client/resources/sounds/ |
| net.minecraft.client.searchtree | 10 | src/net/minecraft/client/searchtree/ |
| net.minecraft.client.server | 8 | src/net/minecraft/client/server/ |
| net.minecraft.client.sounds | 30 | src/net/minecraft/client/sounds/ |
| net.minecraft.client.telemetry | 17 | src/net/minecraft/client/telemetry/ |
| net.minecraft.client.telemetry.events | 9 | src/net/minecraft/client/telemetry/events/ |
| net.minecraft.client.tutorial | 10 | src/net/minecraft/client/tutorial/ |
| net.minecraft.client.waypoints | 2 | src/net/minecraft/client/waypoints/ |
| net.minecraft.commands | 47 | src/net/minecraft/commands/ |
| net.minecraft.commands.arguments | 108 | src/net/minecraft/commands/arguments/ |
| net.minecraft.commands.arguments.blocks | 11 | src/net/minecraft/commands/arguments/blocks/ |
| net.minecraft.commands.arguments.coordinates | 14 | src/net/minecraft/commands/arguments/coordinates/ |
| net.minecraft.commands.arguments.item | 23 | src/net/minecraft/commands/arguments/item/ |
| net.minecraft.commands.arguments.selector | 5 | src/net/minecraft/commands/arguments/selector/ |
| net.minecraft.commands.arguments.selector.options | 7 | src/net/minecraft/commands/arguments/selector/options/ |
| net.minecraft.commands.execution | 16 | src/net/minecraft/commands/execution/ |
| net.minecraft.commands.execution.tasks | 11 | src/net/minecraft/commands/execution/tasks/ |
| net.minecraft.commands.functions | 12 | src/net/minecraft/commands/functions/ |
| net.minecraft.commands.suggestions | 17 | src/net/minecraft/commands/suggestions/ |
| net.minecraft.core | 105 | src/net/minecraft/core/ |
| net.minecraft.core.cauldron | 4 | src/net/minecraft/core/cauldron/ |
| net.minecraft.core.component | 44 | src/net/minecraft/core/component/ |
| net.minecraft.core.component.predicates | 29 | src/net/minecraft/core/component/predicates/ |
| net.minecraft.core.dispenser | 35 | src/net/minecraft/core/dispenser/ |
| net.minecraft.core.particles | 24 | src/net/minecraft/core/particles/ |
| net.minecraft.core.registries | 18 | src/net/minecraft/core/registries/ |
| net.minecraft.core.registries.codec | 5 | src/net/minecraft/core/registries/codec/ |
| net.minecraft.data | 29 | src/net/minecraft/data/ |
| net.minecraft.data.advancements | 4 | src/net/minecraft/data/advancements/ |
| net.minecraft.data.advancements.packs | 7 | src/net/minecraft/data/advancements/packs/ |
| net.minecraft.data.info | 13 | src/net/minecraft/data/info/ |
| net.minecraft.data.loot | 9 | src/net/minecraft/data/loot/ |
| net.minecraft.data.loot.packs | 17 | src/net/minecraft/data/loot/packs/ |
| net.minecraft.data.metadata | 2 | src/net/minecraft/data/metadata/ |
| net.minecraft.data.recipes | 23 | src/net/minecraft/data/recipes/ |
| net.minecraft.data.recipes.packs | 5 | src/net/minecraft/data/recipes/packs/ |
| net.minecraft.data.registries | 5 | src/net/minecraft/data/registries/ |
| net.minecraft.data.structures | 8 | src/net/minecraft/data/structures/ |
| net.minecraft.data.tags | 38 | src/net/minecraft/data/tags/ |
| net.minecraft.data.worldgen | 32 | src/net/minecraft/data/worldgen/ |
| net.minecraft.data.worldgen.biome | 5 | src/net/minecraft/data/worldgen/biome/ |
| net.minecraft.data.worldgen.features | 11 | src/net/minecraft/data/worldgen/features/ |
| net.minecraft.data.worldgen.material | 6 | src/net/minecraft/data/worldgen/material/ |
| net.minecraft.data.worldgen.placement | 11 | src/net/minecraft/data/worldgen/placement/ |
| net.minecraft.gametest | 2 | src/net/minecraft/gametest/ |
| net.minecraft.gametest.framework | 78 | src/net/minecraft/gametest/framework/ |
| net.minecraft.gizmos | 21 | src/net/minecraft/gizmos/ |
| net.minecraft.locale | 4 | src/net/minecraft/locale/ |
| net.minecraft.nbt | 97 | src/net/minecraft/nbt/ |
| net.minecraft.nbt.visitors | 12 | src/net/minecraft/nbt/visitors/ |
| net.minecraft.network | 61 | src/net/minecraft/network/ |
| net.minecraft.network.chat | 90 | src/net/minecraft/network/chat/ |
| net.minecraft.network.chat.contents | 13 | src/net/minecraft/network/chat/contents/ |
| net.minecraft.network.chat.contents.data | 7 | src/net/minecraft/network/chat/contents/data/ |
| net.minecraft.network.chat.contents.objects | 5 | src/net/minecraft/network/chat/contents/objects/ |
| net.minecraft.network.chat.numbers | 10 | src/net/minecraft/network/chat/numbers/ |
| net.minecraft.network.codec | 74 | src/net/minecraft/network/codec/ |
| net.minecraft.network.protocol | 21 | src/net/minecraft/network/protocol/ |
| net.minecraft.network.protocol.common | 25 | src/net/minecraft/network/protocol/common/ |
| net.minecraft.network.protocol.common.custom | 10 | src/net/minecraft/network/protocol/common/custom/ |
| net.minecraft.network.protocol.configuration | 14 | src/net/minecraft/network/protocol/configuration/ |
| net.minecraft.network.protocol.cookie | 6 | src/net/minecraft/network/protocol/cookie/ |
| net.minecraft.network.protocol.game | 253 | src/net/minecraft/network/protocol/game/ |
| net.minecraft.network.protocol.handshake | 6 | src/net/minecraft/network/protocol/handshake/ |
| net.minecraft.network.protocol.login | 18 | src/net/minecraft/network/protocol/login/ |
| net.minecraft.network.protocol.login.custom | 5 | src/net/minecraft/network/protocol/login/custom/ |
| net.minecraft.network.protocol.ping | 6 | src/net/minecraft/network/protocol/ping/ |
| net.minecraft.network.protocol.status | 11 | src/net/minecraft/network/protocol/status/ |
| net.minecraft.network.syncher | 13 | src/net/minecraft/network/syncher/ |
| net.minecraft.realms | 6 | src/net/minecraft/realms/ |
| net.minecraft.recipebook | 5 | src/net/minecraft/recipebook/ |
| net.minecraft.references | 5 | src/net/minecraft/references/ |
| net.minecraft.resources | 22 | src/net/minecraft/resources/ |
| net.minecraft.server | 52 | src/net/minecraft/server/ |
| net.minecraft.server.advancements | 4 | src/net/minecraft/server/advancements/ |
| net.minecraft.server.bossevents | 4 | src/net/minecraft/server/bossevents/ |
| net.minecraft.server.chase | 5 | src/net/minecraft/server/chase/ |
| net.minecraft.server.commands | 167 | src/net/minecraft/server/commands/ |
| net.minecraft.server.commands.data | 9 | src/net/minecraft/server/commands/data/ |
| net.minecraft.server.commands.item | 7 | src/net/minecraft/server/commands/item/ |
| net.minecraft.server.dedicated | 11 | src/net/minecraft/server/dedicated/ |
| net.minecraft.server.dialog | 16 | src/net/minecraft/server/dialog/ |
| net.minecraft.server.dialog.action | 10 | src/net/minecraft/server/dialog/action/ |
| net.minecraft.server.dialog.body | 5 | src/net/minecraft/server/dialog/body/ |
| net.minecraft.server.dialog.input | 10 | src/net/minecraft/server/dialog/input/ |
| net.minecraft.server.gui | 6 | src/net/minecraft/server/gui/ |
| net.minecraft.server.jsonrpc | 28 | src/net/minecraft/server/jsonrpc/ |
| net.minecraft.server.jsonrpc.api | 9 | src/net/minecraft/server/jsonrpc/api/ |
| net.minecraft.server.jsonrpc.dataprovider | 2 | src/net/minecraft/server/jsonrpc/dataprovider/ |
| net.minecraft.server.jsonrpc.internalapi | 18 | src/net/minecraft/server/jsonrpc/internalapi/ |
| net.minecraft.server.jsonrpc.methods | 31 | src/net/minecraft/server/jsonrpc/methods/ |
| net.minecraft.server.jsonrpc.security | 5 | src/net/minecraft/server/jsonrpc/security/ |
| net.minecraft.server.jsonrpc.websocket | 3 | src/net/minecraft/server/jsonrpc/websocket/ |
| net.minecraft.server.level | 62 | src/net/minecraft/server/level/ |
| net.minecraft.server.level.progress | 9 | src/net/minecraft/server/level/progress/ |
| net.minecraft.server.network | 46 | src/net/minecraft/server/network/ |
| net.minecraft.server.network.config | 9 | src/net/minecraft/server/network/config/ |
| net.minecraft.server.notifications | 5 | src/net/minecraft/server/notifications/ |
| net.minecraft.server.packs | 25 | src/net/minecraft/server/packs/ |
| net.minecraft.server.packs.linkfs | 15 | src/net/minecraft/server/packs/linkfs/ |
| net.minecraft.server.packs.metadata | 3 | src/net/minecraft/server/packs/metadata/ |
| net.minecraft.server.packs.metadata.pack | 7 | src/net/minecraft/server/packs/metadata/pack/ |
| net.minecraft.server.packs.repository | 16 | src/net/minecraft/server/packs/repository/ |
| net.minecraft.server.packs.resources | 34 | src/net/minecraft/server/packs/resources/ |
| net.minecraft.server.permissions | 18 | src/net/minecraft/server/permissions/ |
| net.minecraft.server.players | 31 | src/net/minecraft/server/players/ |
| net.minecraft.server.rcon | 4 | src/net/minecraft/server/rcon/ |
| net.minecraft.server.rcon.thread | 6 | src/net/minecraft/server/rcon/thread/ |
| net.minecraft.server.waypoints | 2 | src/net/minecraft/server/waypoints/ |
| net.minecraft.sounds | 6 | src/net/minecraft/sounds/ |
| net.minecraft.stats | 14 | src/net/minecraft/stats/ |
| net.minecraft.tags | 37 | src/net/minecraft/tags/ |
| net.minecraft.util | 186 | src/net/minecraft/util/ |
| net.minecraft.util.context | 6 | src/net/minecraft/util/context/ |
| net.minecraft.util.crypto | 15 | src/net/minecraft/util/crypto/ |
| net.minecraft.util.datafix | 8 | src/net/minecraft/util/datafix/ |
| net.minecraft.util.datafix.fixes | 313 | src/net/minecraft/util/datafix/fixes/ |
| net.minecraft.util.datafix.schemas | 133 | src/net/minecraft/util/datafix/schemas/ |
| net.minecraft.util.debug | 34 | src/net/minecraft/util/debug/ |
| net.minecraft.util.debugchart | 8 | src/net/minecraft/util/debugchart/ |
| net.minecraft.util.eventlog | 11 | src/net/minecraft/util/eventlog/ |
| net.minecraft.util.filefix | 13 | src/net/minecraft/util/filefix/ |
| net.minecraft.util.filefix.access | 13 | src/net/minecraft/util/filefix/access/ |
| net.minecraft.util.filefix.fixes | 12 | src/net/minecraft/util/filefix/fixes/ |
| net.minecraft.util.filefix.operations | 11 | src/net/minecraft/util/filefix/operations/ |
| net.minecraft.util.filefix.virtualfilesystem | 15 | src/net/minecraft/util/filefix/virtualfilesystem/ |
| net.minecraft.util.filefix.virtualfilesystem.exception | 9 | src/net/minecraft/util/filefix/virtualfilesystem/exception/ |
| net.minecraft.util.monitoring.jmx | 3 | src/net/minecraft/util/monitoring/jmx/ |
| net.minecraft.util.monomorphizer | 6 | src/net/minecraft/util/monomorphizer/ |
| net.minecraft.util.parsing | 1 | src/net/minecraft/util/parsing/ |
| net.minecraft.util.parsing.packrat | 44 | src/net/minecraft/util/parsing/packrat/ |
| net.minecraft.util.parsing.packrat.commands | 24 | src/net/minecraft/util/parsing/packrat/commands/ |
| net.minecraft.util.profiling | 21 | src/net/minecraft/util/profiling/ |
| net.minecraft.util.profiling.jfr | 10 | src/net/minecraft/util/profiling/jfr/ |
| net.minecraft.util.profiling.jfr.callback | 2 | src/net/minecraft/util/profiling/jfr/callback/ |
| net.minecraft.util.profiling.jfr.event | 21 | src/net/minecraft/util/profiling/jfr/event/ |
| net.minecraft.util.profiling.jfr.parse | 5 | src/net/minecraft/util/profiling/jfr/parse/ |
| net.minecraft.util.profiling.jfr.serialize | 2 | src/net/minecraft/util/profiling/jfr/serialize/ |
| net.minecraft.util.profiling.jfr.stats | 19 | src/net/minecraft/util/profiling/jfr/stats/ |
| net.minecraft.util.profiling.metrics | 12 | src/net/minecraft/util/profiling/metrics/ |
| net.minecraft.util.profiling.metrics.profiling | 8 | src/net/minecraft/util/profiling/metrics/profiling/ |
| net.minecraft.util.profiling.metrics.storage | 3 | src/net/minecraft/util/profiling/metrics/storage/ |
| net.minecraft.util.random | 8 | src/net/minecraft/util/random/ |
| net.minecraft.util.thread | 18 | src/net/minecraft/util/thread/ |
| net.minecraft.util.valueproviders | 19 | src/net/minecraft/util/valueproviders/ |
| net.minecraft.util.worldupdate | 14 | src/net/minecraft/util/worldupdate/ |
| net.minecraft.world | 36 | src/net/minecraft/world/ |
| net.minecraft.world.attribute | 44 | src/net/minecraft/world/attribute/ |
| net.minecraft.world.attribute.modifier | 21 | src/net/minecraft/world/attribute/modifier/ |
| net.minecraft.world.clock | 13 | src/net/minecraft/world/clock/ |
| net.minecraft.world.damagesource | 13 | src/net/minecraft/world/damagesource/ |
| net.minecraft.world.effect | 26 | src/net/minecraft/world/effect/ |
| net.minecraft.world.entity | 160 | src/net/minecraft/world/entity/ |
| net.minecraft.world.entity.ai | 8 | src/net/minecraft/world/entity/ai/ |
| net.minecraft.world.entity.ai.attributes | 13 | src/net/minecraft/world/entity/ai/attributes/ |
| net.minecraft.world.entity.ai.behavior | 126 | src/net/minecraft/world/entity/ai/behavior/ |
| net.minecraft.world.entity.ai.behavior.declarative | 25 | src/net/minecraft/world/entity/ai/behavior/declarative/ |
| net.minecraft.world.entity.ai.behavior.warden | 10 | src/net/minecraft/world/entity/ai/behavior/warden/ |
| net.minecraft.world.entity.ai.control | 11 | src/net/minecraft/world/entity/ai/control/ |
| net.minecraft.world.entity.ai.goal | 69 | src/net/minecraft/world/entity/ai/goal/ |
| net.minecraft.world.entity.ai.goal.target | 11 | src/net/minecraft/world/entity/ai/goal/target/ |
| net.minecraft.world.entity.ai.gossip | 5 | src/net/minecraft/world/entity/ai/gossip/ |
| net.minecraft.world.entity.ai.memory | 10 | src/net/minecraft/world/entity/ai/memory/ |
| net.minecraft.world.entity.ai.navigation | 7 | src/net/minecraft/world/entity/ai/navigation/ |
| net.minecraft.world.entity.ai.sensing | 27 | src/net/minecraft/world/entity/ai/sensing/ |
| net.minecraft.world.entity.ai.targeting | 3 | src/net/minecraft/world/entity/ai/targeting/ |
| net.minecraft.world.entity.ai.util | 8 | src/net/minecraft/world/entity/ai/util/ |
| net.minecraft.world.entity.ai.village | 5 | src/net/minecraft/world/entity/ai/village/ |
| net.minecraft.world.entity.ai.village.poi | 11 | src/net/minecraft/world/entity/ai/village/poi/ |
| net.minecraft.world.entity.ambient | 3 | src/net/minecraft/world/entity/ambient/ |
| net.minecraft.world.entity.animal | 6 | src/net/minecraft/world/entity/animal/ |
| net.minecraft.world.entity.animal.allay | 5 | src/net/minecraft/world/entity/animal/allay/ |
| net.minecraft.world.entity.animal.armadillo | 12 | src/net/minecraft/world/entity/animal/armadillo/ |
| net.minecraft.world.entity.animal.axolotl | 10 | src/net/minecraft/world/entity/animal/axolotl/ |
| net.minecraft.world.entity.animal.bee | 17 | src/net/minecraft/world/entity/animal/bee/ |
| net.minecraft.world.entity.animal.camel | 9 | src/net/minecraft/world/entity/animal/camel/ |
| net.minecraft.world.entity.animal.chicken | 9 | src/net/minecraft/world/entity/animal/chicken/ |
| net.minecraft.world.entity.animal.cow | 11 | src/net/minecraft/world/entity/animal/cow/ |
| net.minecraft.world.entity.animal.dolphin | 7 | src/net/minecraft/world/entity/animal/dolphin/ |
| net.minecraft.world.entity.animal.equine | 21 | src/net/minecraft/world/entity/animal/equine/ |
| net.minecraft.world.entity.animal.feline | 14 | src/net/minecraft/world/entity/animal/feline/ |
| net.minecraft.world.entity.animal.fish | 17 | src/net/minecraft/world/entity/animal/fish/ |
| net.minecraft.world.entity.animal.fox | 24 | src/net/minecraft/world/entity/animal/fox/ |
| net.minecraft.world.entity.animal.frog | 12 | src/net/minecraft/world/entity/animal/frog/ |
| net.minecraft.world.entity.animal.goat | 3 | src/net/minecraft/world/entity/animal/goat/ |
| net.minecraft.world.entity.animal.golem | 10 | src/net/minecraft/world/entity/animal/golem/ |
| net.minecraft.world.entity.animal.happyghast | 7 | src/net/minecraft/world/entity/animal/happyghast/ |
| net.minecraft.world.entity.animal.nautilus | 9 | src/net/minecraft/world/entity/animal/nautilus/ |
| net.minecraft.world.entity.animal.panda | 14 | src/net/minecraft/world/entity/animal/panda/ |
| net.minecraft.world.entity.animal.parrot | 6 | src/net/minecraft/world/entity/animal/parrot/ |
| net.minecraft.world.entity.animal.pig | 9 | src/net/minecraft/world/entity/animal/pig/ |
| net.minecraft.world.entity.animal.polarbear | 5 | src/net/minecraft/world/entity/animal/polarbear/ |
| net.minecraft.world.entity.animal.rabbit | 9 | src/net/minecraft/world/entity/animal/rabbit/ |
| net.minecraft.world.entity.animal.sheep | 5 | src/net/minecraft/world/entity/animal/sheep/ |
| net.minecraft.world.entity.animal.sniffer | 13 | src/net/minecraft/world/entity/animal/sniffer/ |
| net.minecraft.world.entity.animal.squid | 5 | src/net/minecraft/world/entity/animal/squid/ |
| net.minecraft.world.entity.animal.turtle | 11 | src/net/minecraft/world/entity/animal/turtle/ |
| net.minecraft.world.entity.animal.wolf | 11 | src/net/minecraft/world/entity/animal/wolf/ |
| net.minecraft.world.entity.boss.enderdragon | 6 | src/net/minecraft/world/entity/boss/enderdragon/ |
| net.minecraft.world.entity.boss.enderdragon.phases | 17 | src/net/minecraft/world/entity/boss/enderdragon/phases/ |
| net.minecraft.world.entity.boss.wither | 3 | src/net/minecraft/world/entity/boss/wither/ |
| net.minecraft.world.entity.decoration | 11 | src/net/minecraft/world/entity/decoration/ |
| net.minecraft.world.entity.decoration.painting | 4 | src/net/minecraft/world/entity/decoration/painting/ |
| net.minecraft.world.entity.item | 5 | src/net/minecraft/world/entity/item/ |
| net.minecraft.world.entity.monster | 58 | src/net/minecraft/world/entity/monster/ |
| net.minecraft.world.entity.monster.breeze | 10 | src/net/minecraft/world/entity/monster/breeze/ |
| net.minecraft.world.entity.monster.creaking | 10 | src/net/minecraft/world/entity/monster/creaking/ |
| net.minecraft.world.entity.monster.cubemob | 14 | src/net/minecraft/world/entity/monster/cubemob/ |
| net.minecraft.world.entity.monster.hoglin | 4 | src/net/minecraft/world/entity/monster/hoglin/ |
| net.minecraft.world.entity.monster.illager | 20 | src/net/minecraft/world/entity/monster/illager/ |
| net.minecraft.world.entity.monster.piglin | 13 | src/net/minecraft/world/entity/monster/piglin/ |
| net.minecraft.world.entity.monster.skeleton | 8 | src/net/minecraft/world/entity/monster/skeleton/ |
| net.minecraft.world.entity.monster.spider | 6 | src/net/minecraft/world/entity/monster/spider/ |
| net.minecraft.world.entity.monster.warden | 12 | src/net/minecraft/world/entity/monster/warden/ |
| net.minecraft.world.entity.monster.zombie | 20 | src/net/minecraft/world/entity/monster/zombie/ |
| net.minecraft.world.entity.npc | 5 | src/net/minecraft/world/entity/npc/ |
| net.minecraft.world.entity.npc.villager | 7 | src/net/minecraft/world/entity/npc/villager/ |
| net.minecraft.world.entity.npc.wanderingtrader | 4 | src/net/minecraft/world/entity/npc/wanderingtrader/ |
| net.minecraft.world.entity.player | 25 | src/net/minecraft/world/entity/player/ |
| net.minecraft.world.entity.projectile | 15 | src/net/minecraft/world/entity/projectile/ |
| net.minecraft.world.entity.projectile.arrow | 6 | src/net/minecraft/world/entity/projectile/arrow/ |
| net.minecraft.world.entity.projectile.hurtingprojectile | 7 | src/net/minecraft/world/entity/projectile/hurtingprojectile/ |
| net.minecraft.world.entity.projectile.hurtingprojectile.windcharge | 4 | src/net/minecraft/world/entity/projectile/hurtingprojectile/windcharge/ |
| net.minecraft.world.entity.projectile.throwableitemprojectile | 11 | src/net/minecraft/world/entity/projectile/throwableitemprojectile/ |
| net.minecraft.world.entity.raid | 12 | src/net/minecraft/world/entity/raid/ |
| net.minecraft.world.entity.schedule | 2 | src/net/minecraft/world/entity/schedule/ |
| net.minecraft.world.entity.variant | 14 | src/net/minecraft/world/entity/variant/ |
| net.minecraft.world.entity.vehicle | 5 | src/net/minecraft/world/entity/vehicle/ |
| net.minecraft.world.entity.vehicle.boat | 8 | src/net/minecraft/world/entity/vehicle/boat/ |
| net.minecraft.world.entity.vehicle.minecart | 20 | src/net/minecraft/world/entity/vehicle/minecart/ |
| net.minecraft.world.flag | 8 | src/net/minecraft/world/flag/ |
| net.minecraft.world.food | 7 | src/net/minecraft/world/food/ |
| net.minecraft.world.inventory | 114 | src/net/minecraft/world/inventory/ |
| net.minecraft.world.inventory.tooltip | 3 | src/net/minecraft/world/inventory/tooltip/ |
| net.minecraft.world.item | 129 | src/net/minecraft/world/item/ |
| net.minecraft.world.item.alchemy | 5 | src/net/minecraft/world/item/alchemy/ |
| net.minecraft.world.item.component | 80 | src/net/minecraft/world/item/component/ |
| net.minecraft.world.item.consume_effects | 8 | src/net/minecraft/world/item/consume_effects/ |
| net.minecraft.world.item.context | 5 | src/net/minecraft/world/item/context/ |
| net.minecraft.world.item.crafting | 78 | src/net/minecraft/world/item/crafting/ |
| net.minecraft.world.item.crafting.display | 30 | src/net/minecraft/world/item/crafting/display/ |
| net.minecraft.world.item.enchantment | 30 | src/net/minecraft/world/item/enchantment/ |
| net.minecraft.world.item.enchantment.effects | 33 | src/net/minecraft/world/item/enchantment/effects/ |
| net.minecraft.world.item.enchantment.providers | 7 | src/net/minecraft/world/item/enchantment/providers/ |
| net.minecraft.world.item.equipment | 9 | src/net/minecraft/world/item/equipment/ |
| net.minecraft.world.item.equipment.trim | 7 | src/net/minecraft/world/item/equipment/trim/ |
| net.minecraft.world.item.slot | 25 | src/net/minecraft/world/item/slot/ |
| net.minecraft.world.item.trading | 12 | src/net/minecraft/world/item/trading/ |
| net.minecraft.world.level | 76 | src/net/minecraft/world/level/ |
| net.minecraft.world.level.biome | 57 | src/net/minecraft/world/level/biome/ |
| net.minecraft.world.level.block | 417 | src/net/minecraft/world/level/block/ |
| net.minecraft.world.level.block.entity | 112 | src/net/minecraft/world/level/block/entity/ |
| net.minecraft.world.level.block.entity.trialspawner | 19 | src/net/minecraft/world/level/block/entity/trialspawner/ |
| net.minecraft.world.level.block.entity.vault | 14 | src/net/minecraft/world/level/block/entity/vault/ |
| net.minecraft.world.level.block.grower | 3 | src/net/minecraft/world/level/block/grower/ |
| net.minecraft.world.level.block.piston | 10 | src/net/minecraft/world/level/block/piston/ |
| net.minecraft.world.level.block.sounds | 8 | src/net/minecraft/world/level/block/sounds/ |
| net.minecraft.world.level.block.state | 20 | src/net/minecraft/world/level/block/state/ |
| net.minecraft.world.level.block.state.pattern | 6 | src/net/minecraft/world/level/block/state/pattern/ |
| net.minecraft.world.level.block.state.predicate | 3 | src/net/minecraft/world/level/block/state/predicate/ |
| net.minecraft.world.level.block.state.properties | 36 | src/net/minecraft/world/level/block/state/properties/ |
| net.minecraft.world.level.blockscan | 10 | src/net/minecraft/world/level/blockscan/ |
| net.minecraft.world.level.border | 8 | src/net/minecraft/world/level/border/ |
| net.minecraft.world.level.chunk | 62 | src/net/minecraft/world/level/chunk/ |
| net.minecraft.world.level.chunk.status | 11 | src/net/minecraft/world/level/chunk/status/ |
| net.minecraft.world.level.chunk.storage | 25 | src/net/minecraft/world/level/chunk/storage/ |
| net.minecraft.world.level.dimension | 7 | src/net/minecraft/world/level/dimension/ |
| net.minecraft.world.level.dimension.end | 8 | src/net/minecraft/world/level/dimension/end/ |
| net.minecraft.world.level.entity | 25 | src/net/minecraft/world/level/entity/ |
| net.minecraft.world.level.gameevent | 20 | src/net/minecraft/world/level/gameevent/ |
| net.minecraft.world.level.gameevent.vibrations | 9 | src/net/minecraft/world/level/gameevent/vibrations/ |
| net.minecraft.world.level.gamerules | 9 | src/net/minecraft/world/level/gamerules/ |
| net.minecraft.world.level.levelgen | 72 | src/net/minecraft/world/level/levelgen/ |
| net.minecraft.world.level.levelgen.blending | 14 | src/net/minecraft/world/level/levelgen/blending/ |
| net.minecraft.world.level.levelgen.blockpredicates | 22 | src/net/minecraft/world/level/levelgen/blockpredicates/ |
| net.minecraft.world.level.levelgen.carver | 7 | src/net/minecraft/world/level/levelgen/carver/ |
| net.minecraft.world.level.levelgen.densityfunction | 32 | src/net/minecraft/world/level/levelgen/densityfunction/ |
| net.minecraft.world.level.levelgen.densityfunction.generator | 26 | src/net/minecraft/world/level/levelgen/densityfunction/generator/ |
| net.minecraft.world.level.levelgen.densityfunction.op | 69 | src/net/minecraft/world/level/levelgen/densityfunction/op/ |
| net.minecraft.world.level.levelgen.densityfunction.op.upscale | 17 | src/net/minecraft/world/level/levelgen/densityfunction/op/upscale/ |
| net.minecraft.world.level.levelgen.feature | 86 | src/net/minecraft/world/level/levelgen/feature/ |
| net.minecraft.world.level.levelgen.feature.featuresize | 5 | src/net/minecraft/world/level/levelgen/feature/featuresize/ |
| net.minecraft.world.level.levelgen.feature.foliageplacers | 17 | src/net/minecraft/world/level/levelgen/feature/foliageplacers/ |
| net.minecraft.world.level.levelgen.feature.rootplacers | 6 | src/net/minecraft/world/level/levelgen/feature/rootplacers/ |
| net.minecraft.world.level.levelgen.feature.stateproviders | 16 | src/net/minecraft/world/level/levelgen/feature/stateproviders/ |
| net.minecraft.world.level.levelgen.feature.treedecorators | 15 | src/net/minecraft/world/level/levelgen/feature/treedecorators/ |
| net.minecraft.world.level.levelgen.feature.trunkplacers | 14 | src/net/minecraft/world/level/levelgen/feature/trunkplacers/ |
| net.minecraft.world.level.levelgen.flat | 6 | src/net/minecraft/world/level/levelgen/flat/ |
| net.minecraft.world.level.levelgen.heightproviders | 9 | src/net/minecraft/world/level/levelgen/heightproviders/ |
| net.minecraft.world.level.levelgen.material | 10 | src/net/minecraft/world/level/levelgen/material/ |
| net.minecraft.world.level.levelgen.material.condition | 22 | src/net/minecraft/world/level/levelgen/material/condition/ |
| net.minecraft.world.level.levelgen.material.rule | 10 | src/net/minecraft/world/level/levelgen/material/rule/ |
| net.minecraft.world.level.levelgen.placement | 26 | src/net/minecraft/world/level/levelgen/placement/ |
| net.minecraft.world.level.levelgen.presets | 4 | src/net/minecraft/world/level/levelgen/presets/ |
| net.minecraft.world.level.levelgen.structure | 28 | src/net/minecraft/world/level/levelgen/structure/ |
| net.minecraft.world.level.levelgen.structure.pieces | 7 | src/net/minecraft/world/level/levelgen/structure/pieces/ |
| net.minecraft.world.level.levelgen.structure.placement | 11 | src/net/minecraft/world/level/levelgen/structure/placement/ |
| net.minecraft.world.level.levelgen.structure.pools | 15 | src/net/minecraft/world/level/levelgen/structure/pools/ |
| net.minecraft.world.level.levelgen.structure.pools.alias | 7 | src/net/minecraft/world/level/levelgen/structure/pools/alias/ |
| net.minecraft.world.level.levelgen.structure.structures | 130 | src/net/minecraft/world/level/levelgen/structure/structures/ |
| net.minecraft.world.level.levelgen.structure.templatesystem | 48 | src/net/minecraft/world/level/levelgen/structure/templatesystem/ |
| net.minecraft.world.level.levelgen.structure.templatesystem.loader | 5 | src/net/minecraft/world/level/levelgen/structure/templatesystem/loader/ |
| net.minecraft.world.level.levelgen.structure.templatesystem.rule.blockentity | 7 | src/net/minecraft/world/level/levelgen/structure/templatesystem/rule/blockentity/ |
| net.minecraft.world.level.levelgen.synth | 21 | src/net/minecraft/world/level/levelgen/synth/ |
| net.minecraft.world.level.lighting | 25 | src/net/minecraft/world/level/lighting/ |
| net.minecraft.world.level.material | 17 | src/net/minecraft/world/level/material/ |
| net.minecraft.world.level.pathfinder | 17 | src/net/minecraft/world/level/pathfinder/ |
| net.minecraft.world.level.portal | 5 | src/net/minecraft/world/level/portal/ |
| net.minecraft.world.level.redstone | 16 | src/net/minecraft/world/level/redstone/ |
| net.minecraft.world.level.saveddata | 5 | src/net/minecraft/world/level/saveddata/ |
| net.minecraft.world.level.saveddata.maps | 13 | src/net/minecraft/world/level/saveddata/maps/ |
| net.minecraft.world.level.storage | 59 | src/net/minecraft/world/level/storage/ |
| net.minecraft.world.level.storage.loot | 42 | src/net/minecraft/world/level/storage/loot/ |
| net.minecraft.world.level.storage.loot.entries | 36 | src/net/minecraft/world/level/storage/loot/entries/ |
| net.minecraft.world.level.storage.loot.functions | 88 | src/net/minecraft/world/level/storage/loot/functions/ |
| net.minecraft.world.level.storage.loot.parameters | 3 | src/net/minecraft/world/level/storage/loot/parameters/ |
| net.minecraft.world.level.storage.loot.predicates | 37 | src/net/minecraft/world/level/storage/loot/predicates/ |
| net.minecraft.world.level.storage.loot.providers.nbt | 7 | src/net/minecraft/world/level/storage/loot/providers/nbt/ |
| net.minecraft.world.level.storage.loot.providers.number | 21 | src/net/minecraft/world/level/storage/loot/providers/number/ |
| net.minecraft.world.level.storage.loot.providers.number.floats | 35 | src/net/minecraft/world/level/storage/loot/providers/number/floats/ |
| net.minecraft.world.level.storage.loot.providers.number.ints | 30 | src/net/minecraft/world/level/storage/loot/providers/number/ints/ |
| net.minecraft.world.level.storage.loot.providers.score | 5 | src/net/minecraft/world/level/storage/loot/providers/score/ |
| net.minecraft.world.level.timers | 9 | src/net/minecraft/world/level/timers/ |
| net.minecraft.world.level.validation | 8 | src/net/minecraft/world/level/validation/ |
| net.minecraft.world.phys | 11 | src/net/minecraft/world/phys/ |
| net.minecraft.world.phys.shapes | 28 | src/net/minecraft/world/phys/shapes/ |
| net.minecraft.world.scores | 26 | src/net/minecraft/world/scores/ |
| net.minecraft.world.scores.criteria | 3 | src/net/minecraft/world/scores/criteria/ |
| net.minecraft.world.ticks | 20 | src/net/minecraft/world/ticks/ |
| net.minecraft.world.timeline | 7 | src/net/minecraft/world/timeline/ |
| net.minecraft.world.waypoints | 24 | src/net/minecraft/world/waypoints/ |

## Tree

```
com/
  mojang/
    blaze3d/  (8 classes)
      audio/  (16 classes)
      buffers/  (3 classes)
      font/  (13 classes)
      framegraph/  (10 classes)
      pipeline/  (14 classes)
      platform/  (38 classes)
        cursor/  (3 classes)
      resource/  (9 classes)
      systems/  (9 classes)
      vertex/  (36 classes)
    math/  (18 classes)
    realmsclient/  (17 classes)
      client/  (22 classes)
        worldupload/  (30 classes)
      dto/  (65 classes)
      exception/  (5 classes)
      gui/  (10 classes)
        screens/  (39 classes)
          configuration/  (33 classes)
        task/  (10 classes)
      util/  (13 classes)
        task/  (13 classes)
    renderpearl/  (1 classes)
      api/  (3 classes)
        buffers/  (6 classes)
        commands/  (13 classes)
        device/  (17 classes)
        pipeline/  (37 classes)
        textures/  (7 classes)
      backend/  (1 classes)
        api/  (7 classes)
        common/  (4 classes)
        opengl/  (64 classes)
        util/  (7 classes)
        vulkan/  (44 classes)
          checkpoints/  (15 classes)
          init/  (5 classes)
      frontend/  (8 classes)
        shaders/  (11 classes)
      util/  (6 classes)
        dx/  (8 classes)
          d3d12/  (13 classes)
          dxgi/  (8 classes)
net/
  minecraft/  (23 classes)
    advancements/  (16 classes)
      predicates/  (53 classes)
        entity/  (37 classes)
      triggers/  (95 classes)
    client/  (93 classes)
      animation/  (12 classes)
        definitions/  (17 classes)
      color/  (3 classes)
        block/  (18 classes)
        item/  (10 classes)
      core/
        registries/  (3 classes)
      data/  (3 classes)
        models/  (18 classes)
          blockstates/  (15 classes)
          model/  (11 classes)
      entity/  (4 classes)
      gui/  (32 classes)
        components/  (137 classes)
          debug/  (64 classes)
          debugchart/  (7 classes)
          events/  (4 classes)
          inventory/  (13 classes)
          spectator/  (2 classes)
          tabs/  (12 classes)
          toasts/  (16 classes)
        contextualbar/  (6 classes)
        font/  (38 classes)
          glyphs/  (11 classes)
          providers/  (27 classes)
        layouts/  (20 classes)
        narration/  (16 classes)
        navigation/  (11 classes)
        render/  (11 classes)
          pip/  (8 classes)
        screens/  (59 classes)
          achievement/  (14 classes)
          advancements/  (8 classes)
          debug/  (17 classes)
          dialog/  (14 classes)
            body/  (5 classes)
            input/  (12 classes)
          friends/  (25 classes)
          inventory/  (77 classes)
            tooltip/  (11 classes)
          multiplayer/  (13 classes)
          options/  (19 classes)
            controls/  (7 classes)
          packs/  (14 classes)
          recipebook/  (20 classes)
          reporting/  (22 classes)
          social/  (22 classes)
          telemetry/  (5 classes)
          worldselection/  (51 classes)
        spectator/  (10 classes)
          categories/  (5 classes)
      input/  (13 classes)
      main/  (16 classes)
      model/  (15 classes)
        ambient/  (2 classes)
        animal/  (1 classes)
          allay/  (2 classes)
          armadillo/  (4 classes)
          axolotl/  (3 classes)
          bee/  (5 classes)
          camel/  (5 classes)
          chicken/  (5 classes)
          cow/  (5 classes)
          dolphin/  (3 classes)
          equine/  (7 classes)
          feline/  (8 classes)
          fish/  (8 classes)
          fox/  (4 classes)
          frog/  (3 classes)
          ghast/  (3 classes)
          goat/  (3 classes)
          golem/  (4 classes)
          llama/  (4 classes)
          nautilus/  (4 classes)
          panda/  (3 classes)
          parrot/  (3 classes)
          pig/  (4 classes)
          polarbear/  (3 classes)
          rabbit/  (4 classes)
          sheep/  (4 classes)
          sniffer/  (3 classes)
          squid/  (3 classes)
          turtle/  (4 classes)
          wolf/  (4 classes)
        effects/  (5 classes)
        geom/  (12 classes)
          builders/  (10 classes)
        monster/
          blaze/  (2 classes)
          breeze/  (2 classes)
          creaking/  (2 classes)
          creeper/  (2 classes)
          dragon/  (2 classes)
          enderman/  (2 classes)
          endermite/  (2 classes)
          ghast/  (2 classes)
          guardian/  (3 classes)
          hoglin/  (3 classes)
          illager/  (2 classes)
          nautilus/  (2 classes)
          phantom/  (2 classes)
          piglin/  (8 classes)
          ravager/  (2 classes)
          shulker/  (2 classes)
          silverfish/  (2 classes)
          skeleton/  (3 classes)
          slime/  (5 classes)
          spider/  (2 classes)
          strider/  (4 classes)
          vex/  (2 classes)
          warden/  (2 classes)
          witch/  (2 classes)
          wither/  (2 classes)
          zombie/  (10 classes)
        npc/  (3 classes)
        object/
          armorstand/  (3 classes)
          banner/  (3 classes)
          bell/  (4 classes)
          boat/  (4 classes)
          book/  (3 classes)
          cart/  (2 classes)
          chest/  (2 classes)
          crystal/  (2 classes)
          cushion/  (2 classes)
          equipment/  (3 classes)
          leash/  (2 classes)
          projectile/  (5 classes)
          skull/  (6 classes)
          statue/  (2 classes)
        player/  (4 classes)
      multiplayer/  (65 classes)
        chat/  (23 classes)
          report/  (27 classes)
        prediction/  (4 classes)
        resolver/  (9 classes)
      particle/  (232 classes)
      player/  (9 classes)
        inventory/  (2 classes)
      profiling/  (2 classes)
      quickplay/  (7 classes)
      renderer/  (118 classes)
        block/  (34 classes)
          dispatch/  (23 classes)
            multipart/  (16 classes)
          model/  (15 classes)
            properties/  (1 classes)
              conditional/  (3 classes)
              select/  (3 classes)
        blockentity/  (41 classes)
          state/  (31 classes)
        chunk/  (32 classes)
        culling/  (2 classes)
        debug/  (37 classes)
        entity/  (158 classes)
          layers/  (60 classes)
          player/  (2 classes)
          state/  (106 classes)
        extract/  (3 classes)
        feature/  (44 classes)
          phase/  (6 classes)
          submit/  (4 classes)
        fog/  (4 classes)
          environment/  (9 classes)
        gizmos/  (8 classes)
        item/  (34 classes)
          properties/  (1 classes)
            conditional/  (17 classes)
            numeric/  (27 classes)
            select/  (15 classes)
        oit/  (2 classes)
        pipeline/  (18 classes)
          variant/  (14 classes)
        rendertype/  (12 classes)
        special/  (35 classes)
        state/  (7 classes)
          gui/  (13 classes)
            pip/  (8 classes)
          level/  (25 classes)
        texture/  (38 classes)
          atlas/  (9 classes)
            sources/  (10 classes)
      resources/  (18 classes)
        language/  (7 classes)
        metadata/  (1 classes)
          animation/  (6 classes)
          gui/  (8 classes)
          language/  (2 classes)
          texture/  (3 classes)
        model/  (40 classes)
          cuboid/  (27 classes)
          geometry/  (8 classes)
          sprite/  (18 classes)
        palette/  (15 classes)
        server/  (34 classes)
        sounds/  (29 classes)
      searchtree/  (10 classes)
      server/  (8 classes)
      sounds/  (30 classes)
      telemetry/  (17 classes)
        events/  (9 classes)
      tutorial/  (10 classes)
      waypoints/  (2 classes)
    commands/  (47 classes)
      arguments/  (108 classes)
        blocks/  (11 classes)
        coordinates/  (14 classes)
        item/  (23 classes)
        selector/  (5 classes)
          options/  (7 classes)
      execution/  (16 classes)
        tasks/  (11 classes)
      functions/  (12 classes)
      suggestions/  (17 classes)
    core/  (105 classes)
      cauldron/  (4 classes)
      component/  (44 classes)
        predicates/  (29 classes)
      dispenser/  (35 classes)
      particles/  (24 classes)
      registries/  (18 classes)
        codec/  (5 classes)
    data/  (29 classes)
      advancements/  (4 classes)
        packs/  (7 classes)
      info/  (13 classes)
      loot/  (9 classes)
        packs/  (17 classes)
      metadata/  (2 classes)
      recipes/  (23 classes)
        packs/  (5 classes)
      registries/  (5 classes)
      structures/  (8 classes)
      tags/  (38 classes)
      worldgen/  (32 classes)
        biome/  (5 classes)
        features/  (11 classes)
        material/  (6 classes)
        placement/  (11 classes)
    gametest/  (2 classes)
      framework/  (78 classes)
    gizmos/  (21 classes)
    locale/  (4 classes)
    nbt/  (97 classes)
      visitors/  (12 classes)
    network/  (61 classes)
      chat/  (90 classes)
        contents/  (13 classes)
          data/  (7 classes)
          objects/  (5 classes)
        numbers/  (10 classes)
      codec/  (74 classes)
      protocol/  (21 classes)
        common/  (25 classes)
          custom/  (10 classes)
        configuration/  (14 classes)
        cookie/  (6 classes)
        game/  (253 classes)
        handshake/  (6 classes)
        login/  (18 classes)
          custom/  (5 classes)
        ping/  (6 classes)
        status/  (11 classes)
      syncher/  (13 classes)
    realms/  (6 classes)
    recipebook/  (5 classes)
    references/  (5 classes)
    resources/  (22 classes)
    server/  (52 classes)
      advancements/  (4 classes)
      bossevents/  (4 classes)
      chase/  (5 classes)
      commands/  (167 classes)
        data/  (9 classes)
        item/  (7 classes)
      dedicated/  (11 classes)
      dialog/  (16 classes)
        action/  (10 classes)
        body/  (5 classes)
        input/  (10 classes)
      gui/  (6 classes)
      jsonrpc/  (28 classes)
        api/  (9 classes)
        dataprovider/  (2 classes)
        internalapi/  (18 classes)
        methods/  (31 classes)
        security/  (5 classes)
        websocket/  (3 classes)
      level/  (62 classes)
        progress/  (9 classes)
      network/  (46 classes)
        config/  (9 classes)
      notifications/  (5 classes)
      packs/  (25 classes)
        linkfs/  (15 classes)
        metadata/  (3 classes)
          pack/  (7 classes)
        repository/  (16 classes)
        resources/  (34 classes)
      permissions/  (18 classes)
      players/  (31 classes)
      rcon/  (4 classes)
        thread/  (6 classes)
      waypoints/  (2 classes)
    sounds/  (6 classes)
    stats/  (14 classes)
    tags/  (37 classes)
    util/  (186 classes)
      context/  (6 classes)
      crypto/  (15 classes)
      datafix/  (8 classes)
        fixes/  (313 classes)
        schemas/  (133 classes)
      debug/  (34 classes)
      debugchart/  (8 classes)
      eventlog/  (11 classes)
      filefix/  (13 classes)
        access/  (13 classes)
        fixes/  (12 classes)
        operations/  (11 classes)
        virtualfilesystem/  (15 classes)
          exception/  (9 classes)
      monitoring/
        jmx/  (3 classes)
      monomorphizer/  (6 classes)
      parsing/  (1 classes)
        packrat/  (44 classes)
          commands/  (24 classes)
      profiling/  (21 classes)
        jfr/  (10 classes)
          callback/  (2 classes)
          event/  (21 classes)
          parse/  (5 classes)
          serialize/  (2 classes)
          stats/  (19 classes)
        metrics/  (12 classes)
          profiling/  (8 classes)
          storage/  (3 classes)
      random/  (8 classes)
      thread/  (18 classes)
      valueproviders/  (19 classes)
      worldupdate/  (14 classes)
    world/  (36 classes)
      attribute/  (44 classes)
        modifier/  (21 classes)
      clock/  (13 classes)
      damagesource/  (13 classes)
      effect/  (26 classes)
      entity/  (160 classes)
        ai/  (8 classes)
          attributes/  (13 classes)
          behavior/  (126 classes)
            declarative/  (25 classes)
            warden/  (10 classes)
          control/  (11 classes)
          goal/  (69 classes)
            target/  (11 classes)
          gossip/  (5 classes)
          memory/  (10 classes)
          navigation/  (7 classes)
          sensing/  (27 classes)
          targeting/  (3 classes)
          util/  (8 classes)
          village/  (5 classes)
            poi/  (11 classes)
        ambient/  (3 classes)
        animal/  (6 classes)
          allay/  (5 classes)
          armadillo/  (12 classes)
          axolotl/  (10 classes)
          bee/  (17 classes)
          camel/  (9 classes)
          chicken/  (9 classes)
          cow/  (11 classes)
          dolphin/  (7 classes)
          equine/  (21 classes)
          feline/  (14 classes)
          fish/  (17 classes)
          fox/  (24 classes)
          frog/  (12 classes)
          goat/  (3 classes)
          golem/  (10 classes)
          happyghast/  (7 classes)
          nautilus/  (9 classes)
          panda/  (14 classes)
          parrot/  (6 classes)
          pig/  (9 classes)
          polarbear/  (5 classes)
          rabbit/  (9 classes)
          sheep/  (5 classes)
          sniffer/  (13 classes)
          squid/  (5 classes)
          turtle/  (11 classes)
          wolf/  (11 classes)
        boss/
          enderdragon/  (6 classes)
            phases/  (17 classes)
          wither/  (3 classes)
        decoration/  (11 classes)
          painting/  (4 classes)
        item/  (5 classes)
        monster/  (58 classes)
          breeze/  (10 classes)
          creaking/  (10 classes)
          cubemob/  (14 classes)
          hoglin/  (4 classes)
          illager/  (20 classes)
          piglin/  (13 classes)
          skeleton/  (8 classes)
          spider/  (6 classes)
          warden/  (12 classes)
          zombie/  (20 classes)
        npc/  (5 classes)
          villager/  (7 classes)
          wanderingtrader/  (4 classes)
        player/  (25 classes)
        projectile/  (15 classes)
          arrow/  (6 classes)
          hurtingprojectile/  (7 classes)
            windcharge/  (4 classes)
          throwableitemprojectile/  (11 classes)
        raid/  (12 classes)
        schedule/  (2 classes)
        variant/  (14 classes)
        vehicle/  (5 classes)
          boat/  (8 classes)
          minecart/  (20 classes)
      flag/  (8 classes)
      food/  (7 classes)
      inventory/  (114 classes)
        tooltip/  (3 classes)
      item/  (129 classes)
        alchemy/  (5 classes)
        component/  (80 classes)
        consume_effects/  (8 classes)
        context/  (5 classes)
        crafting/  (78 classes)
          display/  (30 classes)
        enchantment/  (30 classes)
          effects/  (33 classes)
          providers/  (7 classes)
        equipment/  (9 classes)
          trim/  (7 classes)
        slot/  (25 classes)
        trading/  (12 classes)
      level/  (76 classes)
        biome/  (57 classes)
        block/  (417 classes)
          entity/  (112 classes)
            trialspawner/  (19 classes)
            vault/  (14 classes)
          grower/  (3 classes)
          piston/  (10 classes)
          sounds/  (8 classes)
          state/  (20 classes)
            pattern/  (6 classes)
            predicate/  (3 classes)
            properties/  (36 classes)
        blockscan/  (10 classes)
        border/  (8 classes)
        chunk/  (62 classes)
          status/  (11 classes)
          storage/  (25 classes)
        dimension/  (7 classes)
          end/  (8 classes)
        entity/  (25 classes)
        gameevent/  (20 classes)
          vibrations/  (9 classes)
        gamerules/  (9 classes)
        levelgen/  (72 classes)
          blending/  (14 classes)
          blockpredicates/  (22 classes)
          carver/  (7 classes)
          densityfunction/  (32 classes)
            generator/  (26 classes)
            op/  (69 classes)
              upscale/  (17 classes)
          feature/  (86 classes)
            featuresize/  (5 classes)
            foliageplacers/  (17 classes)
            rootplacers/  (6 classes)
            stateproviders/  (16 classes)
            treedecorators/  (15 classes)
            trunkplacers/  (14 classes)
          flat/  (6 classes)
          heightproviders/  (9 classes)
          material/  (10 classes)
            condition/  (22 classes)
            rule/  (10 classes)
          placement/  (26 classes)
          presets/  (4 classes)
          structure/  (28 classes)
            pieces/  (7 classes)
            placement/  (11 classes)
            pools/  (15 classes)
              alias/  (7 classes)
            structures/  (130 classes)
            templatesystem/  (48 classes)
              loader/  (5 classes)
              rule/
                blockentity/  (7 classes)
          synth/  (21 classes)
        lighting/  (25 classes)
        material/  (17 classes)
        pathfinder/  (17 classes)
        portal/  (5 classes)
        redstone/  (16 classes)
        saveddata/  (5 classes)
          maps/  (13 classes)
        storage/  (59 classes)
          loot/  (42 classes)
            entries/  (36 classes)
            functions/  (88 classes)
            parameters/  (3 classes)
            predicates/  (37 classes)
            providers/
              nbt/  (7 classes)
              number/  (21 classes)
                floats/  (35 classes)
                ints/  (30 classes)
              score/  (5 classes)
        timers/  (9 classes)
        validation/  (8 classes)
      phys/  (11 classes)
        shapes/  (28 classes)
      scores/  (26 classes)
        criteria/  (3 classes)
      ticks/  (20 classes)
      timeline/  (7 classes)
      waypoints/  (24 classes)
```

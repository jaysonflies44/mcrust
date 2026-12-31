# Base Game Scope — FIRST_PLAYABLE_BASE

Generated 2026-12-30. Limited content is acceptable; fake core systems are not
(master prompt §9). Every identifier below was verified present in the
supplied 26.4.1 JAR (Blocks/Items fields + blockstate JSON). Blockstate
JSON files in JAR: 1,313.

## Starter blocks (11 incl. air)

| Identifier | Registry field | Blockstate JSON | Block model JSON | Role |
|---|---|---|---|---|
| minecraft:grass_block | Blocks.GRASS_BLOCK | yes | yes | terrain surface; multi-texture cube (top/side/bottom), snow-free default state |
| minecraft:dirt | Blocks.DIRT | yes | yes | terrain subsurface; plain cube |
| minecraft:stone | Blocks.STONE | yes | yes | terrain depth; plain cube, pickaxe-harvest rules |
| minecraft:cobblestone | Blocks.COBBLESTONE | yes | yes | placeable building block |
| minecraft:oak_planks | Blocks.OAK_PLANKS | yes | yes | placeable building block |
| minecraft:oak_log | Blocks.OAK_LOG | yes | yes | axis-state block (block-state property path) |
| minecraft:oak_leaves | Blocks.OAK_LEAVES | yes | yes | cutout transparency + distance/persistent state properties |
| minecraft:glass | Blocks.GLASS | yes | yes | translucent/transparent rendering path |
| minecraft:sand | Blocks.SAND | yes | yes | gravity-affected block behaviour (falling) |
| minecraft:bedrock | Blocks.BEDROCK | yes | yes | unbreakable boundary block |
| minecraft:air | Blocks.AIR | yes | yes | empty state; not placeable, required by every system |

Note: `air` has a blockstate JSON but is not a placeable item; water is
deliberately excluded from the starter set — fluid behaviour enters only
when its complete system (Phase 9.6/9.7) is implemented and tested, and is
recorded as omitted until then, not faked.

Starter items: the block items for the 10 placeable blocks above
(verified `Items.*` fields) plus `minecraft:stick` (Items.STICK verified)
only if a recipe/use path is actually implemented; otherwise it stays out.

## Systems in scope for the base (real implementations, limited content)

Startup/menu flow, resource loading from official assets, registries +
block states for the starter set, chunk storage/meshing/rendering,
procedural terrain from traced worldgen algorithms for the stated scope,
sky/block lighting for the playable area, player movement/gravity/
collision, block targeting/breaking/placement, hotbar/inventory selection,
HUD + pause/exit, save/load of the supported world data, Android shell
with touch controls. Exact classes: FIRST_PLAYABLE_BASE_PLAN.md.

## Explicitly omitted from the base (NOT_STARTED, not NOT_APPLICABLE)

All other blocks/items/recipes/entities; mobs/AI; fluids incl. water/lava
flow; structures; full biome set; caves/carvers beyond stated terrain
scope; enchanting/brewing; advancements; multiplayer/Realms; chat/commands
beyond what the slice needs; audio beyond essential feedback if any;
particles beyond break feedback if any. Each remains in the ledgers for
Milestone D expansion of the same game.

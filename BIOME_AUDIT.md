# Biome audit — stream J (26.4.1 JAR, derived facts)

Biome JSONs in JAR: **68** (overworld 57, nether 5, end 5, the_void 1).

Tint resolution is data-driven: `Biome::from_json` parses effects overrides + sky/fog/water-fog attributes for every biome; `get_grass/foliage/dry_foliage/water_color` fall back to the grass/foliage/dry_foliage colormaps. Block tint sources follow OG BlockColors (grass_block/short_grass grass, oak_leaves foliage, spruce_leaves constant #619961, leaf_litter dry foliage; poplar leaves untinted).

Surface substitutions = biome-surface rule outputs with no block definition (ChunkTerrainBuilder substitutes stone, counted). Common overworld surface/underground outputs (deepslate, gravel, sandstone family, …) apply to all overworld biomes and are not repeated per row. Feature scope counts distinct configured features named directly by the biome's placed features (selector subfeatures not expanded): implemented / mapped (counted) / omitted (counted).

| biome | dim | temp | down | precip | grass | foliage | dry | water | sky | fog | water_fog | carvers | features impl/map/omit | surface rule | surface substituted |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| badlands | overworld | 2.0 | 0.0 | False | #90814d | #9e814d | — | #3f76e4 | #6eb1ff | — | — | cave,cave_extra_underground,canyon | 29/0/11 | default | — |
| bamboo_jungle | overworld | 0.95 | 0.9 | True | — | — | — | #3f76e4 | #77a8ff | — | — | cave,cave_extra_underground,canyon | 28/0/13 | default | — |
| basalt_deltas | nether | 2.0 | 0.0 | False | — | — | — | #3f76e4 | — | #685f70 | — | nether_cave | 1/0/16 | nether | basalt, blackstone, crimson_nylium, gravel, nether_wart_block, netherrack, soul_sand, soul_soil, warped_nylium, warped_wart_block |
| beach | overworld | 0.8 | 0.4 | True | — | — | — | #3f76e4 | #78a7ff | — | — | cave,cave_extra_underground,canyon | 28/0/9 | overworld/sand_or_sandstone_if_ceiling | sandstone |
| birch_forest | overworld | 0.6 | 0.6 | True | — | — | — | #3f76e4 | #7aa5ff | — | — | cave,cave_extra_underground,canyon | 30/0/11 | default | — |
| cherry_grove | overworld | 0.5 | 0.8 | True | #b6db61 | #b6db61 | — | #5db7ef | #7ba4ff | — | #5db7ef | cave,cave_extra_underground,canyon | 29/0/7 | default | — |
| cold_ocean | overworld | 0.5 | 0.5 | True | — | — | — | #3d57d6 | #7ba4ff | — | — | cave,cave_extra_underground,canyon | 29/0/11 | default | — |
| crimson_forest | nether | 2.0 | 0.0 | False | — | — | — | #3f76e4 | — | #330303 | — | nether_cave | 2/0/15 | nether | basalt, blackstone, crimson_nylium, gravel, nether_wart_block, netherrack, soul_sand, soul_soil, warped_nylium, warped_wart_block |
| dappled_forest | overworld | 0.6 | 0.6 | True | #df6827 | #e68e30 | #8c3a04 | #375154 | #7ca3ff | #ccd8e2 | #375154 | cave,cave_extra_underground,canyon | 30/0/4 | overworld/biome_surface/dappled_forest | — |
| dark_forest | overworld | 0.7 | 0.8 | True | — | — | #7b5334 | #3f76e4 | #79a6ff | — | — | cave,cave_extra_underground,canyon | 30/0/10 | default | — |
| deep_cold_ocean | overworld | 0.5 | 0.5 | True | — | — | — | #3d57d6 | #7ba4ff | — | — | cave,cave_extra_underground,canyon | 29/0/11 | default | — |
| deep_dark | overworld | 0.8 | 0.4 | True | — | — | — | #3f76e4 | #78a7ff | — | — | cave,cave_extra_underground,canyon | 26/0/10 | default | — |
| deep_frozen_ocean | overworld | 0.5 | 0.5 | True | — | — | — | #3938c9 | #7ba4ff | — | — | cave,cave_extra_underground,canyon | 29/0/12 | default | — |
| deep_lukewarm_ocean | overworld | 0.5 | 0.5 | True | — | — | — | #45adf2 | #7ba4ff | — | #041633 | cave,cave_extra_underground,canyon | 29/0/11 | default | — |
| deep_ocean | overworld | 0.5 | 0.5 | True | — | — | — | #3f76e4 | #7ba4ff | — | — | cave,cave_extra_underground,canyon | 29/0/11 | default | — |
| desert | overworld | 2.0 | 0.0 | False | — | — | — | #3f76e4 | #6eb1ff | — | — | cave,cave_extra_underground,canyon | 28/0/14 | overworld/sand_or_sandstone_if_ceiling | sandstone |
| dripstone_caves | overworld | 0.8 | 0.4 | True | — | — | — | #3f76e4 | #78a7ff | — | — | cave,cave_extra_underground,canyon | 29/0/11 | overworld/biome_surface/dripstone_caves | — |
| end_barrens | end | 0.5 | 0.5 | False | — | — | — | #3f76e4 | #000000 | #181318 | — | — | 0/0/0 | end | end_stone |
| end_highlands | end | 0.5 | 0.5 | False | — | — | — | #3f76e4 | #000000 | #181318 | — | — | 0/0/2 | end | end_stone |
| end_midlands | end | 0.5 | 0.5 | False | — | — | — | #3f76e4 | #000000 | #181318 | — | — | 0/0/0 | end | end_stone |
| eroded_badlands | overworld | 2.0 | 0.0 | False | #90814d | #9e814d | — | #3f76e4 | #6eb1ff | — | — | cave,cave_extra_underground,canyon | 29/0/11 | default | — |
| flower_forest | overworld | 0.7 | 0.8 | True | — | — | — | #3f76e4 | #79a6ff | — | — | cave,cave_extra_underground,canyon | 30/0/9 | default | — |
| forest | overworld | 0.7 | 0.8 | True | — | — | — | #3f76e4 | #79a6ff | — | — | cave,cave_extra_underground,canyon | 30/0/10 | default | — |
| frozen_ocean | overworld | 0.0 | 0.5 | True | — | — | — | #3938c9 | #7fa1ff | — | — | cave,cave_extra_underground,canyon | 29/0/12 | default | — |
| frozen_peaks | overworld | -0.7 | 0.9 | True | — | — | — | #3f76e4 | #859dff | — | — | cave,cave_extra_underground,canyon | 29/0/4 | overworld/biome_surface/frozen_peaks | — |
| frozen_river | overworld | 0.0 | 0.5 | True | — | — | — | #3938c9 | #7fa1ff | — | — | cave,cave_extra_underground,canyon | 29/0/10 | default | — |
| grove | overworld | -0.2 | 0.8 | True | — | — | — | #3f76e4 | #81a0ff | — | — | cave,cave_extra_underground,canyon | 30/0/5 | overworld/biome_surface/grove | powder_snow |
| ice_caves | overworld | 0.0 | 0.0 | True | — | — | — | #14559b | #7fa1ff | #14559b | #14559b | cave,cave_extra_underground,canyon | 8/0/23 | overworld/biome_surface/ice_caves | calcite |
| ice_spikes | overworld | 0.0 | 0.5 | True | — | — | — | #3f76e4 | #7fa1ff | — | — | cave,cave_extra_underground,canyon | 30/0/10 | overworld/biome_surface/ice_spikes | — |
| jagged_peaks | overworld | -0.7 | 0.9 | True | — | — | — | #3f76e4 | #859dff | — | — | cave,cave_extra_underground,canyon | 29/0/4 | overworld/biome_surface/jagged_peaks | — |
| jungle | overworld | 0.95 | 0.9 | True | — | — | — | #3f76e4 | #77a8ff | — | — | cave,cave_extra_underground,canyon | 28/0/13 | default | — |
| lukewarm_ocean | overworld | 0.5 | 0.5 | True | — | — | — | #45adf2 | #7ba4ff | — | #041633 | cave,cave_extra_underground,canyon | 29/0/11 | default | — |
| lush_caves | overworld | 0.5 | 0.5 | True | — | — | — | #3f76e4 | #7ba4ff | — | — | cave,cave_extra_underground,canyon | 27/0/12 | default | — |
| mangrove_swamp | overworld | 0.8 | 0.9 | True | — | #8db127 | #7b5334 | #3a7a6a | #78a7ff | #c0d8ff | #4d7a60 | cave,cave_extra_underground,canyon | 27/0/10 | overworld/biome_surface/mangrove_swamp | mud |
| meadow | overworld | 0.5 | 0.8 | True | — | — | — | #0e4ecf | #7ba4ff | — | — | cave,cave_extra_underground,canyon | 30/0/7 | default | — |
| mushroom_fields | overworld | 0.9 | 1.0 | True | — | — | — | #3f76e4 | #77a8ff | — | — | cave,cave_extra_underground,canyon | 28/0/7 | overworld/biome_surface/mushroom_fields | mycelium |
| nether_wastes | nether | 2.0 | 0.0 | False | — | — | — | #3f76e4 | — | #330808 | — | nether_cave | 2/0/13 | nether | basalt, blackstone, crimson_nylium, gravel, nether_wart_block, netherrack, soul_sand, soul_soil, warped_nylium, warped_wart_block |
| ocean | overworld | 0.5 | 0.5 | True | — | — | — | #3f76e4 | #7ba4ff | — | — | cave,cave_extra_underground,canyon | 29/0/11 | default | — |
| old_growth_birch_forest | overworld | 0.6 | 0.6 | True | — | — | — | #3f76e4 | #7aa5ff | — | — | cave,cave_extra_underground,canyon | 29/1/11 | default | — |
| old_growth_pine_taiga | overworld | 0.3 | 0.8 | True | — | — | — | #3f76e4 | #7ca3ff | — | — | cave,cave_extra_underground,canyon | 28/0/14 | overworld/biome_surface/old_growth_pine_taiga | podzol |
| old_growth_spruce_taiga | overworld | 0.25 | 0.8 | True | — | — | — | #3f76e4 | #7da3ff | — | — | cave,cave_extra_underground,canyon | 28/0/14 | overworld/biome_surface/old_growth_pine_taiga | podzol |
| pale_garden | overworld | 0.7 | 0.8 | True | #778272 | #878d76 | #a0a69c | #76889d | #b9b9b9 | #817770 | #556980 | cave,cave_extra_underground,canyon | 28/0/10 | default | — |
| plains | overworld | 0.8 | 0.4 | True | — | — | — | #3f76e4 | #78a7ff | — | — | cave,cave_extra_underground,canyon | 29/0/11 | default | — |
| river | overworld | 0.5 | 0.5 | True | — | — | — | #3f76e4 | #7ba4ff | — | — | cave,cave_extra_underground,canyon | 29/0/11 | default | — |
| savanna | overworld | 2.0 | 0.0 | False | — | — | — | #3f76e4 | #6eb1ff | — | — | cave,cave_extra_underground,canyon | 29/0/10 | default | — |
| savanna_plateau | overworld | 2.0 | 0.0 | False | — | — | — | #3f76e4 | #6eb1ff | — | — | cave,cave_extra_underground,canyon | 29/0/10 | default | — |
| small_end_islands | end | 0.5 | 0.5 | False | — | — | — | #3f76e4 | #000000 | #181318 | — | — | 0/0/1 | end | end_stone |
| snowy_beach | overworld | 0.05 | 0.3 | True | — | — | — | #3d57d6 | #7fa1ff | — | — | cave,cave_extra_underground,canyon | 28/0/9 | overworld/sand_or_sandstone_if_ceiling | sandstone |
| snowy_plains | overworld | 0.0 | 0.5 | True | — | — | — | #3f76e4 | #7fa1ff | — | — | cave,cave_extra_underground,canyon | 29/0/9 | default | — |
| snowy_slopes | overworld | -0.3 | 0.9 | True | — | — | — | #3f76e4 | #829fff | — | — | cave,cave_extra_underground,canyon | 29/0/5 | overworld/biome_surface/snowy_slopes | powder_snow |
| snowy_taiga | overworld | -0.5 | 0.4 | True | — | — | — | #3d57d6 | #839eff | — | — | cave,cave_extra_underground,canyon | 28/0/12 | default | — |
| soul_sand_valley | nether | 2.0 | 0.0 | False | — | — | — | #3f76e4 | — | #1b4745 | — | nether_cave | 1/0/15 | nether | basalt, blackstone, crimson_nylium, gravel, nether_wart_block, netherrack, soul_sand, soul_soil, warped_nylium, warped_wart_block |
| sparse_jungle | overworld | 0.95 | 0.8 | True | — | — | — | #3f76e4 | #77a8ff | — | — | cave,cave_extra_underground,canyon | 28/0/12 | default | — |
| stony_peaks | overworld | 1.0 | 0.3 | True | — | — | — | #3f76e4 | #76a8ff | — | — | cave,cave_extra_underground,canyon | 28/0/4 | overworld/biome_surface/stony_peaks | calcite |
| stony_shore | overworld | 0.2 | 0.3 | True | — | — | — | #3f76e4 | #7da2ff | — | — | cave,cave_extra_underground,canyon | 28/0/9 | overworld/biome_surface/stony_shore | gravel |
| sulfur_caves | overworld | 0.8 | 0.4 | True | #aba64f | — | — | #34bf89 | #78a7ff | #8cb831 | #17543c | cave,cave_extra_underground,canyon | 26/0/9 | overworld/biome_surface/sulfur_caves | cinnabar, sulfur |
| sunflower_plains | overworld | 0.8 | 0.4 | True | — | — | — | #3f76e4 | #78a7ff | — | — | cave,cave_extra_underground,canyon | 29/0/11 | default | — |
| swamp | overworld | 0.8 | 0.9 | True | — | #6a7039 | #7b5334 | #617b64 | #78a7ff | — | #232317 | cave,cave_extra_underground,canyon | 26/1/14 | default | — |
| taiga | overworld | 0.25 | 0.8 | True | — | — | — | #3f76e4 | #7da3ff | — | — | cave,cave_extra_underground,canyon | 28/0/12 | default | — |
| the_end | end | 0.5 | 0.5 | False | — | — | — | #3f76e4 | #000000 | #181318 | — | — | 0/0/2 | end | end_stone |
| the_void | void | 0.5 | 0.5 | False | — | — | — | #3f76e4 | #7ba4ff | — | — | — | 0/0/1 | — | — |
| warm_ocean | overworld | 0.5 | 0.5 | True | — | — | — | #43d5ee | #7ba4ff | — | #041f33 | cave,cave_extra_underground,canyon | 29/0/12 | overworld/sand_or_sandstone_if_ceiling | sandstone |
| warped_forest | nether | 2.0 | 0.0 | False | — | — | — | #3f76e4 | — | #1a051a | — | nether_cave | 2/0/17 | nether | basalt, blackstone, crimson_nylium, gravel, nether_wart_block, netherrack, soul_sand, soul_soil, warped_nylium, warped_wart_block |
| windswept_forest | overworld | 0.2 | 0.3 | True | — | — | — | #3f76e4 | #7da2ff | — | — | cave,cave_extra_underground,canyon | 31/0/10 | default | — |
| windswept_gravelly_hills | overworld | 0.2 | 0.3 | True | — | — | — | #3f76e4 | #7da2ff | — | — | cave,cave_extra_underground,canyon | 31/0/10 | overworld/biome_surface/windswept_gravelly_hills | gravel |
| windswept_hills | overworld | 0.2 | 0.3 | True | — | — | — | #3f76e4 | #7da2ff | — | — | cave,cave_extra_underground,canyon | 31/0/10 | overworld/biome_surface/windswept_hills | — |
| windswept_savanna | overworld | 2.0 | 0.0 | False | — | — | — | #3f76e4 | #6eb1ff | — | — | cave,cave_extra_underground,canyon | 29/0/9 | overworld/biome_surface/windswept_savanna | — |
| wooded_badlands | overworld | 2.0 | 0.0 | False | #90814d | #9e814d | — | #3f76e4 | #6eb1ff | — | — | cave,cave_extra_underground,canyon | 30/0/11 | default | — |

Feature-scope totals across biomes (distinct per biome, summed): implemented 1628, mapped 2, omitted 666.

## dappled_forest (Jayson's orange biome)

Orange terrain is the OG grass tint #df6827 on grass_block, not substituted orange blocks. Surface: coarse_dirt patches (small_patch noise >= 1.2), else grass_block / dirt underwater. Step-9 features: glow_lichen (omitted, counted), trees_dappled_forest (poplar selector red 200 / orange 240 / yellow 90 / spruce 27 / fallen poplar 120), brown_mushroom_dappled_forest, patch_red_shrub, patch_grass_forest — all implemented except glow_lichen and the shelf_mushroom decorator (block undefined, omitted+counted).


#!/usr/bin/env python3
"""G10 evidence: lava exact OG.

Verifies against the supplied 26.4.1 client JAR + project:
- overworld fast_lava absent (slow lava: tick 30, drop-off
  2, slope 2, flow scale 0.0023333...), nether fast_lava
  true, FAST_LAVA default false is in decompiled research
- lava/obsidian block + item JSON, loot, mineable/
  needs_diamond_tool tags, washed_away/replaceable tags
- lava still/flow textures + mcmeta (frametime, ping-pong
  frames), fire_1 overlay sprite, lava bucket item
- spring_lava_overworld/frozen + lake_lava configured and
  placed feature JSON exact values
- damage_type lava/on_fire exhaustion + message ids
- source needles for traced constants (emission 15,
  cutoff 0.44444445, ignite 15 s, hurt 4.0, fog #991900
  0.25..1.0, obsidian strength 50/1200)
Prints ALL CHECKS PASSED with a count. No proprietary data
is copied into the repo; this reads the local research JAR.
"""
import json
import struct
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
jar = zipfile.ZipFile(ROOT / "research/original/client.jar")
names = set(jar.namelist())
checks = 0


def ok(cond, label):
    global checks
    assert cond, label
    checks += 1
    print("ok", label)


def load(name):
    return json.loads(jar.read(name).decode())


def png_dims(name):
    data = jar.read(name)
    assert data[:8] == b"\x89PNG\r\n\x1a\n", name
    return struct.unpack(">II", data[16:24])


def src(rel):
    return (ROOT / rel).read_text()


# --- fast_lava: overworld slow, nether fast ---
overworld = load("data/minecraft/dimension_type/overworld.json")
ok("minecraft:gameplay/fast_lava" not in overworld.get("attributes", {}),
   "overworld dimension has no fast_lava (slow lava)")
nether = load("data/minecraft/dimension_type/the_nether.json")
ok(nether["attributes"].get("minecraft:gameplay/fast_lava") is True,
   "the_nether fast_lava true (fast branch recorded only)")

# --- registry presence ---
for entry in [
    "assets/minecraft/blockstates/lava.json",
    "assets/minecraft/models/block/lava.json",
    "assets/minecraft/blockstates/obsidian.json",
    "assets/minecraft/models/block/obsidian.json",
    "assets/minecraft/items/lava_bucket.json",
    "assets/minecraft/models/item/lava_bucket.json",
    "assets/minecraft/items/obsidian.json",
    "assets/minecraft/textures/item/lava_bucket.png",
    "assets/minecraft/textures/block/obsidian.png",
    "assets/minecraft/textures/block/lava_still.png",
    "assets/minecraft/textures/block/lava_flow.png",
    "assets/minecraft/textures/block/fire_1.png",
    "data/minecraft/loot_table/blocks/obsidian.json",
]:
    ok(entry in names, f"JAR entry {entry}")

lava_state = load("assets/minecraft/blockstates/lava.json")
ok(lava_state["variants"][""]["model"] == "minecraft:block/lava",
   "lava blockstate model")
obsidian_model = load("assets/minecraft/models/block/obsidian.json")
ok(obsidian_model["parent"] == "minecraft:block/cube_all"
   and obsidian_model["textures"]["all"] == "minecraft:block/obsidian",
   "obsidian cube_all model (isometric icon, no tint)")
loot = load("data/minecraft/loot_table/blocks/obsidian.json")
ok(loot["pools"][0]["entries"][0]["name"] == "minecraft:obsidian",
   "obsidian loot drops itself")

# --- animated textures ---
ok(png_dims("assets/minecraft/textures/block/lava_still.png") == (16, 320),
   "lava_still 16x320 (20 frames)")
ok(png_dims("assets/minecraft/textures/block/lava_flow.png") == (32, 512),
   "lava_flow 32x512 (16 frames)")
ok(png_dims("assets/minecraft/textures/block/fire_1.png") == (16, 512),
   "fire_1 16x512 (32 frames)")
still_meta = load("assets/minecraft/textures/block/lava_still.png.mcmeta")
ok(still_meta["animation"]["frametime"] == 2, "lava_still frametime 2")
frames = still_meta["animation"]["frames"]
ok(frames == list(range(20)) + list(range(18, 0, -1)),
   "lava_still ping-pong frames 0..19..1")
flow_meta = load("assets/minecraft/textures/block/lava_flow.png.mcmeta")
ok(flow_meta["animation"]["frametime"] == 3, "lava_flow frametime 3")

# --- worldgen features ---
spring = load("data/minecraft/worldgen/feature/spring_lava_overworld.json")
ok(spring["type"] == "minecraft:spring_feature", "spring_lava type")
ok(spring["state"]["id"] == "minecraft:lava"
   and spring["state"]["properties"] == {"level": "8", "source": "true"},
   "spring_lava fluid source state")
ok(spring["valid_blocks"] == [
    "minecraft:stone", "minecraft:granite", "minecraft:diorite",
    "minecraft:andesite", "minecraft:deepslate", "minecraft:tuff",
    "minecraft:calcite", "minecraft:dirt"],
   "spring_lava_overworld valid blocks exact")
frozen = load("data/minecraft/worldgen/feature/spring_lava_frozen.json")
ok(frozen["valid_blocks"] == ["minecraft:snow_block",
                              "minecraft:powder_snow",
                              "minecraft:packed_ice"],
   "spring_lava_frozen valid blocks (palette-omitted)")
lake = load("data/minecraft/worldgen/feature/lake_lava.json")
ok(lake["type"] == "minecraft:lake", "lake_lava type")
ok(lake["fluid"] == {"id": "minecraft:lava",
                     "properties": {"level": "0"}},
   "lake_lava fluid lava level 0 (source)")
ok(lake["barrier"] == {"id": "minecraft:stone"}, "lake_lava barrier stone")
ok(lake["can_replace_with_air_or_fluid"]["predicate"]["tag"]
   == "minecraft:features_cannot_replace",
   "lake_lava can_replace_with_air_or_fluid tag")
ok(lake["can_replace_with_barrier"]["predicate"]["tag"]
   == "minecraft:lava_pool_stone_cannot_replace",
   "lake_lava can_replace_with_barrier tag")
placed_surface = load(
    "data/minecraft/worldgen/placed_feature/lake_lava_surface.json")
ok(placed_surface["placement"][0] == {
    "type": "minecraft:rarity_filter", "chance": 200},
   "lake_lava_surface rarity 200")
placed_spring = load("data/minecraft/worldgen/placed_feature/spring_lava.json")
ok(placed_spring["feature"] == "minecraft:spring_lava_overworld"
   and placed_spring["placement"][0] == {
       "type": "minecraft:count", "count": 20},
   "spring_lava placed count 20")

# --- tags ---
def tag_values(name):
    data = load(name)
    return [v["id"] if isinstance(v, dict) else v
            for v in data.get("values", [])]


ok("minecraft:lava" in tag_values("data/minecraft/tags/fluid/lava.json"),
   "fluid/lava tag")
ok("minecraft:lava" not in tag_values(
    "data/minecraft/tags/fluid/swimmable.json"),
   "lava not swimmable (no swim pose)")
washed = tag_values("data/minecraft/tags/block/washed_away_by_fluids.json")
ok("minecraft:lava" in washed and "minecraft:water" in washed,
   "washed_away_by_fluids includes lava+water")
ok("minecraft:lava" in tag_values("data/minecraft/tags/block/replaceable.json"),
   "replaceable includes lava")
ok("minecraft:obsidian" in tag_values(
    "data/minecraft/tags/block/mineable/pickaxe.json"),
   "obsidian mineable/pickaxe")
ok("minecraft:obsidian" in tag_values(
    "data/minecraft/tags/block/needs_diamond_tool.json"),
   "obsidian needs_diamond_tool")
ok(tag_values("data/minecraft/tags/block/features_cannot_replace.json")[0]
   == "minecraft:bedrock", "features_cannot_replace starts bedrock")
ok(tag_values(
    "data/minecraft/tags/block/lava_pool_stone_cannot_replace.json")
   == ["#minecraft:features_cannot_replace", "#minecraft:leaves",
       "#minecraft:logs"],
   "lava_pool_stone_cannot_replace exact")

# --- damage types ---
lava_dmg = load("data/minecraft/damage_type/lava.json")
ok(lava_dmg["message_id"] == "lava" and lava_dmg["exhaustion"] == 0.1
   and lava_dmg["scaling"] == "when_caused_by_living_non_player",
   "damage_type lava exhaustion/message/scaling")
fire_dmg = load("data/minecraft/damage_type/on_fire.json")
ok(fire_dmg["message_id"] == "onFire" and fire_dmg["exhaustion"] == 0.0,
   "damage_type on_fire exhaustion/message")

# --- source needles: traced constants ---
needles = [
    ("src/net/minecraft/world/level/material/lava_fluid.rs",
     ["LIGHT_EMISSION: i32 = 15", "MIN_LEVEL_CUTOFF: f32 = 0.44444445",
      "TICK_DELAY: i32 = 30", "DROP_OFF: i32 = 2",
      "SLOPE_FIND_DISTANCE: i32 = 2",
      "FLOW_SCALE: f64 = 0.0023333333333333335",
      "IGNITE_SECONDS: f32 = 15.0", "LAVA_HURT_DAMAGE: f32 = 4.0",
      "LAVA_SOURCE_CONVERSION_DEFAULT: bool = false"]),
    ("src/net/minecraft/world/level/block/blocks.rs",
     ["pub const LAVA: i32 = 38", "pub const OBSIDIAN: i32 = 237",
      ".light_level(15)", ".strength(50.0, 1200.0)",
      "PushReaction::Immoveable"]),
    ("src/net/minecraft/world/item/items.rs",
     ["pub const LAVA_BUCKET: i32 = 1153", "pub const OBSIDIAN: i32 = 406"]),
    ("src/net/minecraft/client/renderer/fog/environment/lava_fog_environment.rs",
     ["LAVA_FOG_START: f32 = 0.25", "LAVA_FOG_END: f32 = 1.0",
      "0x99 as f32 / 255.0"]),
    ("src/platform/client_data.rs",
     ["EXTRACT_VERSION: u32 = 14", '"lava_still"', '"obsidian"',
      "textures/item/lava_bucket.png"]),
    ("src/net/minecraft/world/item/creative_mode_tabs.rs",
     ["items::LAVA_BUCKET", "items::OBSIDIAN"]),
]
for rel, texts in needles:
    body = src(rel)
    for text in texts:
        ok(text in body, f"{rel} contains {text!r}")

print(f"ALL CHECKS PASSED ({checks} checks)")

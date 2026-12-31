#!/usr/bin/env python3
"""G7 evidence: fog + player model + hand + lighting.

Verifies against the supplied 26.4.1 client JAR:
- fog/lightmap/terrain shader facts the Rust ports rest on
- day timeline + dimension/biome colour values
- runtime textures (wide/slim Steve, sun, 8 moons, shadow)
  present in JAR and in the extraction whitelist
- held-item model/display facts (block/block transforms,
  oak_log/grass_block item definitions)
- starter model ambientocclusion flags
- version 0.10.0 / versionCode 10 consistency
- source needles for streaming budget, cap, F5, hand FOV
Prints ALL CHECKS PASSED with a count.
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


def text(name):
    return jar.read(name).decode("utf-8", "replace")


def png_dim(name):
    d = jar.read(name)
    assert d[:8] == b"\x89PNG\r\n\x1a\n", name
    return struct.unpack(">II", d[16:24])


# --- shaders ---
fog_glsl = text("assets/minecraft/shaders/include/fog.glsl")
for needle in ["FogEnvironmentalStart", "FogRenderDistanceEnd",
               "linear_fog_value", "total_fog_value", "apply_fog"]:
    ok(needle in fog_glsl, f"fog.glsl: {needle}")
lightmap = text("assets/minecraft/shaders/core/lightmap.fsh")
for needle in ["get_brightness", "BlockFactor", "SkyFactor", "notGamma"]:
    ok(needle in lightmap or needle.lower() in lightmap.lower(),
       f"lightmap.fsh: {needle}")
terrain_fsh = text("assets/minecraft/shaders/core/terrain.fsh")
ok("fog" in terrain_fsh.lower(), "terrain.fsh uses fog")

# --- day timeline / colours ---
day = json.loads(text("data/minecraft/timeline/day.json"))
ok(day.get("period_ticks") == 24000, "day timeline period 24000")
tracks = day.get("tracks", {})
for track in ["minecraft:gameplay/sky_light_level",
              "minecraft:visual/fog_color",
              "minecraft:visual/sky_color",
              "minecraft:visual/sun_angle",
              "minecraft:visual/star_brightness"]:
    ok(track in tracks, f"day track {track}")
overworld = json.loads(text("data/minecraft/dimension_type/overworld.json"))
ok("#78a7ff" in json.dumps(overworld), "overworld sky #78a7ff")
ok("#c0d8ff" in json.dumps(overworld), "overworld fog #c0d8ff")
plains = json.loads(text("data/minecraft/worldgen/biome/plains.json"))
ok(plains.get("temperature") == 0.8, "plains temperature 0.8")

# --- runtime textures + whitelist ---
client_data = (ROOT / "src/platform/client_data.rs").read_text()
for entry in [
    "assets/minecraft/textures/entity/player/wide/steve.png",
    "assets/minecraft/textures/entity/player/slim/steve.png",
    "assets/minecraft/textures/environment/celestial/sun.png",
    "assets/minecraft/textures/misc/shadow.png",
    "data/minecraft/timeline/day.json",
]:
    ok(entry in names, f"JAR contains {entry}")
    ok(entry in client_data, f"extract whitelist includes {entry}")
for phase in ["full_moon", "waning_gibbous", "third_quarter",
              "waning_crescent", "new_moon", "waxing_crescent",
              "first_quarter", "waxing_gibbous"]:
    entry = f"assets/minecraft/textures/environment/celestial/moon/{phase}.png"
    ok(entry in names, f"JAR moon {phase}")
    ok(entry in client_data, f"whitelist moon {phase}")
ok(png_dim("assets/minecraft/textures/entity/player/wide/steve.png") == (64, 64),
   "wide steve 64x64")
ok(png_dim("assets/minecraft/textures/entity/player/slim/steve.png") == (64, 64),
   "slim steve 64x64")

# --- held item facts ---
block_model = json.loads(text("assets/minecraft/models/block/block.json"))
display = block_model.get("display", {})
ok(display["firstperson_righthand"]["rotation"] == [0, 45, 0]
   and display["firstperson_righthand"]["scale"] == [0.4, 0.4, 0.4],
   "block firstperson_righthand rot/scale")
ok(display["thirdperson_righthand"]["rotation"] == [75, 45, 0],
   "block thirdperson_righthand rotation")
oak_item = text("assets/minecraft/items/oak_log.json")
ok("block/oak_log" in oak_item, "oak_log item -> block/oak_log model")
grass_item = text("assets/minecraft/items/grass_block.json")
ok("block/grass_block" in grass_item, "grass item -> block/grass_block model")

# --- starter models: no ambientocclusion:false ---
starter = ["grass_block", "dirt", "stone", "cobblestone", "oak_planks",
           "oak_log", "oak_leaves", "glass", "sand"]
for name in starter:
    entry = f"assets/minecraft/models/block/{name}.json"
    if entry in names:
        model = json.loads(text(entry))
        ok(model.get("ambientocclusion", True) is not False,
           f"model {name} ambientocclusion not false")

# --- version consistency 0.10.0 ---
ok('version = "0.10.0"' in (ROOT / "Cargo.toml").read_text(), "Cargo 0.10.0")
manifest = (ROOT / "android/AndroidManifest.xml").read_text()
ok('android:versionName="0.10.0"' in manifest
   and 'android:versionCode="10"' in manifest, "manifest 0.10.0 (10)")
java = (ROOT / "android/java/dev/mcrust/McRustActivity.java").read_text()
ok("KEYCODE_F5" in java, "Java forwards F5")
ok("McRust/0.10.0" in java or "0.10.0" in java, "Java version 0.10.0")

# --- source needles ---
needles = {
    "src/net/minecraft/client/options.rs": ["RENDER_DISTANCE_CAP: i32 = 3",
                                            "effective_render_distance",
                                            "cycle_camera_type"],
    "src/platform/world.rs": ["STREAM_MAX_LOADS_PER_FRAME: usize = 1",
                              "STREAM_MAX_MESHES_PER_FRAME: usize = 4",
                              "stream_tick", "retained_edited"],
    "src/platform/touch.rs": ["take_camera_toggle"],
    "src/net/minecraft/client/renderer/first_person_hands_and_items_renderer.rs":
        ["HAND_FOV_DEG: f32 = 70.0"],
    "src/android/mod.rs": ["stream_tick", "draw_dynamic", "cycle_camera_type"],
    "src/android/renderer.rs": ["u_fog_render_end", "lightmap_color",
                                "draw_dynamic_atlas", "remove_chunk_sections"],
}
for rel, words in needles.items():
    src = (ROOT / rel).read_text()
    for word in words:
        ok(word in src, f"{rel}: {word}")

print(f"ALL CHECKS PASSED ({checks} checks)")

#!/usr/bin/env python3
"""G12 evidence: correct OG sounds, starter/all-game subset.

Verifies against local research copies only:
- supplied Minecraft Java 26.4.1 client JAR
  (research/original/client.jar)
- official asset-index sounds.json downloaded for G12
  (research/g12/sounds.json)
- cached official asset index 36
  (~/.cache/mcrust/assets/indexes/36.json)

Checks traced classes, block sound-set JAR data,
dimension ambient/music data, damage effects, exact
SFX/music download enumeration + sizes, Rust/Java event
list parity, and source needles for OG formulas/wiring.
No proprietary data is copied into the repo; decompiled
sources stay under research/decompiled/g12/ local only.
"""
import hashlib
import json
import re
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


def src(rel):
    return (ROOT / rel).read_text()


def jar_json(path):
    return json.loads(jar.read(path))


CLASSES = [
    "net/minecraft/world/level/block/sounds/BlockSoundCollection",
    "net/minecraft/world/level/block/sounds/BlockSoundSet",
    "net/minecraft/world/level/block/sounds/BlockSoundSets",
    "net/minecraft/sounds/SoundSource",
    "net/minecraft/sounds/SoundEvents",
    "net/minecraft/sounds/Music",
    "net/minecraft/sounds/Musics",
    "net/minecraft/client/sounds/MusicManager",
    "net/minecraft/client/sounds/SoundManager",
    "net/minecraft/client/sounds/SoundEngine",
    "net/minecraft/client/sounds/WeighedSoundEvents",
    "net/minecraft/client/resources/sounds/Sound",
    "net/minecraft/client/resources/sounds/SimpleSoundInstance",
    "net/minecraft/client/resources/sounds/AbstractSoundInstance",
    "net/minecraft/client/resources/sounds/SoundInstance",
    "net/minecraft/client/resources/sounds/AmbientSoundHandler",
    "net/minecraft/client/resources/sounds/BiomeAmbientSoundsHandler",
    "net/minecraft/client/resources/sounds/UnderwaterAmbientSoundHandler",
    "net/minecraft/client/resources/sounds/UnderLiquidAmbientSoundInstance",
    "net/minecraft/client/resources/sounds/UnderLiquidSubSound",
    "net/minecraft/world/attribute/AmbientSounds",
    "net/minecraft/world/attribute/AmbientMoodSettings",
    "net/minecraft/world/attribute/BackgroundMusic",
    "net/minecraft/world/level/block/state/BlockBehaviour",
    "net/minecraft/client/gui/components/AbstractWidget",
    "net/minecraft/client/gui/components/AbstractButton",
    "net/minecraft/world/entity/Entity",
    "net/minecraft/world/entity/LivingEntity",
    "net/minecraft/world/entity/player/Player",
    "net/minecraft/client/player/LocalPlayer",
    "net/minecraft/world/level/Level",
    "net/minecraft/client/multiplayer/ClientLevel",
    "net/minecraft/client/renderer/LevelEventHandler",
    "net/minecraft/client/multiplayer/MultiPlayerGameMode",
    "net/minecraft/client/multiplayer/ClientPacketListener",
    "net/minecraft/world/level/block/LiquidBlock",
    "net/minecraft/world/level/material/FlowingFluid",
    "net/minecraft/world/level/material/WaterFluid",
    "net/minecraft/world/level/material/LavaFluid",
    "net/minecraft/world/level/material/Fluid",
    "net/minecraft/world/level/material/Fluids",
    "net/minecraft/world/level/block/Block",
    "net/minecraft/world/item/BucketItem",
    "net/minecraft/world/item/BlockItem",
    "net/minecraft/world/entity/ExperienceOrb",
    "net/minecraft/client/Minecraft",
    "net/minecraft/client/Options",
    "net/minecraft/client/resources/sounds/SoundEventRegistration",
    "net/minecraft/client/resources/sounds/SoundEventRegistrationSerializer",
]
for internal in CLASSES:
    ok(internal + ".class" in names, f"JAR class {internal}")

# Starter block sound sets: exact JAR JSON, volume/pitch
# omitted -> codec defaults 1.0/1.0.
for name in ["stone", "grass", "gravel", "wood", "sand", "glass",
             "snow", "ice", "packed_ice", "blue_ice"]:
    data = jar_json(f"data/minecraft/block_sound_set/{name}.json")
    expected = {
        f"{action}_sound": f"minecraft:block.{name}.{action}"
        for action in ["break", "fall", "hit", "place", "step"]
    }
    ok(data == expected, f"block_sound_set {name} exact five events, defaults")

blocks = src("src/net/minecraft/world/level/block/blocks.rs")
for needle, label in [
    ('.sound("grass")', "grass/leaves sound grass"),
    ('.sound("gravel")', "dirt sound gravel"),
    ('.sound("wood")', "planks/log sound wood"),
    ('.sound("sand")', "sand sound sand"),
    ('.sound("glass")', "glass sound glass"),
    (".no_sound()", "water/lava noSound"),
]:
    ok(needle in blocks, f"starter blocks {label}")
behaviour = src(
    "src/net/minecraft/world/level/block/state/block_behaviour.rs"
)
ok(
    'block_sound_set: Some(Identifier::with_default_namespace("stone"))'
    in behaviour,
    "BlockBehaviour.Properties default sound stone",
)

# Overworld dimension ambient mood + background music.
overworld = jar_json("data/minecraft/dimension_type/overworld.json")
attrs = overworld["attributes"]
ok(
    attrs["minecraft:audio/ambient_sounds"]
    == {
        "mood": {
            "block_search_extent": 8,
            "offset": 2.0,
            "sound": "minecraft:ambient.cave",
            "tick_delay": 6000,
        }
    },
    "overworld ambient mood cave 6000/8/2.0 only",
)
ok(
    attrs["minecraft:audio/background_music"]
    == {
        "creative": {
            "max_delay": 24000,
            "min_delay": 12000,
            "sound": "minecraft:music.creative",
        },
        "default": {
            "max_delay": 24000,
            "min_delay": 12000,
            "sound": "minecraft:music.game",
        },
    },
    "overworld background music game/creative, no underwater",
)

# Biome ambient overrides are nether-only; biome music
# overrides exist and are the stated deferred subset.
ambient_biomes = []
music_biomes = []
for path in sorted(names):
    if path.startswith("data/minecraft/worldgen/biome/") and path.endswith(
        ".json"
    ):
        data = jar_json(path)
        biome_attrs = data.get("attributes", {})
        if "minecraft:audio/ambient_sounds" in biome_attrs:
            ambient_biomes.append(path.rsplit("/", 1)[-1][:-5])
        if "minecraft:audio/background_music" in biome_attrs:
            music_biomes.append(path.rsplit("/", 1)[-1][:-5])
ok(
    ambient_biomes
    == [
        "basalt_deltas",
        "crimson_forest",
        "nether_wastes",
        "soul_sand_valley",
        "warped_forest",
    ],
    "biome ambient loop/additions overrides nether-only",
)
ok(len(music_biomes) == 44, "44 biome music overrides deferred subset")

# Damage effects drive player hurt variants.
for damage, effects in [
    ("drown", "drowning"),
    ("lava", "burning"),
    ("on_fire", "burning"),
    ("in_fire", "burning"),
]:
    data = jar_json(f"data/minecraft/damage_type/{damage}.json")
    ok(data.get("effects") == effects, f"damage {damage} effects {effects}")
ok(
    "effects" not in jar_json("data/minecraft/damage_type/generic.json"),
    "generic damage default hurt effects",
)
ok(
    jar_json("data/minecraft/tags/damage_type/no_hurt_sound.json")
    == {"values": []},
    "no_hurt_sound tag empty",
)

# Official sounds.json + asset index enumeration.
sounds_path = ROOT / "research/g12/sounds.json"
sounds_bytes = sounds_path.read_bytes()
sounds = json.loads(sounds_bytes)
index_path = Path.home() / ".cache/mcrust/assets/indexes/36.json"
index = json.loads(index_path.read_text())["objects"]
ok(len(index) == 5404, "asset index 36 objects 5404")
entry = index["minecraft/sounds.json"]
ok(entry["size"] == 656035 == len(sounds_bytes), "sounds.json size 656035")
ok(
    entry["hash"] == hashlib.sha1(sounds_bytes).hexdigest()
    == "47dd42d1c6987234530b4efc0d44d3c3eaebd7c7",
    "sounds.json SHA-1 matches asset index",
)
ok(len(sounds) == 2049, "sounds.json events 2049")
ogg = {k: v for k, v in index.items() if k.endswith(".ogg")}
ok(len(ogg) == 5231, "asset index ogg files 5231")
ok(
    sum(v["size"] for v in ogg.values()) == 384160411,
    "asset index ogg bytes 384160411",
)

sound_events = src("src/net/minecraft/sounds/sound_events.rs")
consts = dict(
    re.findall(r'pub const (\w+): &str =\s*"([^"]+)"', sound_events)
)
platform_sound = src("src/platform/sound.rs")


def rust_events(const_name):
    block = platform_sound.split(f"pub const {const_name}")[1].split("];")[0]
    events = []
    for literal, const in re.findall(
        r'"([^"]+)"|sound_events::(\w+)', block
    ):
        events.append(literal or consts[const])
    return events


sfx_events = rust_events("SFX_EVENTS")
music_events = rust_events("MUSIC_EVENTS")
ok(len(sfx_events) == 80, "SFX events 80")
ok(
    music_events == ["music.menu", "music.game", "music.creative"],
    "music events menu/game/creative",
)
for event in sfx_events + music_events:
    ok(event in sounds, f"sounds.json has {event}")


def collect_files(event, out, depth=0):
    assert depth <= 8, f"event recursion {event}"
    for entry in sounds[event].get("sounds", []):
        if isinstance(entry, str):
            out.add(entry)
        elif entry.get("type") == "event":
            collect_files(entry["name"], out, depth + 1)
        else:
            out.add(entry["name"])


def enumeration(events):
    files = set()
    for event in events:
        collect_files(event, files)
    total = 0
    for name in files:
        key = f"minecraft/sounds/{name}.ogg"
        assert key in index, key
        total += index[key]["size"]
    return files, total


sfx_files, sfx_bytes = enumeration(sfx_events)
ok(len(sfx_files) == 228, "SFX ogg files 228")
ok(sfx_bytes == 4691056, "SFX ogg bytes 4691056")
music_files, music_bytes = enumeration(music_events)
ok(len(music_files) == 42, "music tracks 42")
ok(music_bytes == 133539628, "music bytes 133539628")
ok(
    "liquid/heavy_splash" in sfx_files,
    "high-speed splash heavy_splash included",
)
ok("random/pop" in sfx_files, "item pickup random/pop included")

java = src("android/java/dev/mcrust/McRustActivity.java")
java_block = java.split("private static final String[] SFX_EVENTS")[1].split(
    "};"
)[0]
java_events = re.findall(r'"([^"]+)"', java_block)
ok(java_events == sfx_events, "Java SFX_EVENTS exactly mirrors Rust")

# Source needles: formulas and wiring traced from OG.
needles = [
    ("src/platform/sound.rs", "(set.volume + 1.0) / 2.0", "break/place volume"),
    ("src/platform/sound.rs", "set.pitch * 0.8", "break/place pitch"),
    ("src/platform/sound.rs", "(set.volume + 1.0) / 8.0", "hit volume"),
    ("src/platform/sound.rs", "set.pitch * 0.5", "hit pitch"),
    ("src/platform/sound.rs", "set.volume * 0.15", "step volume"),
    ("src/platform/sound.rs", "set.volume * 0.5", "block fall volume"),
    ("src/platform/sound.rs", "set.pitch * 0.75", "block fall pitch"),
    (
        "src/net/minecraft/client/resources/sounds/simple_sound_instance.rs",
        "for_ui_with(identifier, 1.0, 0.25)",
        "UI click 0.25",
    ),
    ("src/platform/sound.rs", "if dmg > 4", "big fall threshold"),
    ("src/platform/sound.rs", "self.jitter(2.6, 0.8)", "fizz pitch"),
    ("src/platform/sound.rs", "self.jitter(0.9, 0.35)", "XP pickup pitch"),
    ("src/platform/sound.rs", "self.jitter(2.0, 1.4)", "item pickup pitch"),
    ("src/platform/sound.rs", "2.0 + self.random.next_float() * 0.4", "burn pitch"),
    ("src/platform/sound.rs", "self.jitter(1.6, 0.4)", "extinguish pitch"),
    (
        "src/net/minecraft/client/sounds/music_manager.rs",
        "STARTING_DELAY: i32 = 100",
        "music starting delay",
    ),
    (
        "src/net/minecraft/client/sounds/music_manager.rs",
        "MusicFrequency::Constant => 0",
        "constant frequency cap",
    ),
    (
        "src/net/minecraft/client/resources/sounds/underwater_ambient_sound_handler.rs",
        "ULTRA_RARE_CHANCE_PER_TICK: f32 = 1.0e-4",
        "underwater ultra rare chance",
    ),
    (
        "src/net/minecraft/client/resources/sounds/under_liquid_ambient_sound_instance.rs",
        "FADE_DURATION: i32 = 40",
        "underwater fade duration",
    ),
    ("src/android/mod.rs", "for _ in 0..667", "animateTick 667"),
    ("src/android/mod.rs", "for r in [16, 32]", "animateTick radii"),
    ("src/android/mod.rs", "engine.next_int(64) == 0", "water ambient chance"),
    ("src/android/mod.rs", "engine.next_int(100) == 0", "lava pop chance"),
    ("src/android/mod.rs", "engine.next_int(200) == 0", "lava ambient chance"),
    ("src/android/mod.rs", "speed < 0.25", "splash threshold"),
    ("src/android/mod.rs", "* 0.35", "swim volume factor"),
    ("src/android/mod.rs", "nativePollSoundCommands", "JNI sound poll"),
    ("src/android/mod.rs", "nativeSoundFinished", "JNI sound finished"),
    ("android/java/dev/mcrust/McRustActivity.java", "downloadSounds(metadata, cacheDir)", "Java sounds download"),
    ("android/java/dev/mcrust/McRustActivity.java", "new SoundPool.Builder()", "SoundPool playback"),
    ("android/java/dev/mcrust/McRustActivity.java", "new MediaPlayer()", "MediaPlayer playback"),
    ("android/java/dev/mcrust/McRustActivity.java", "resources.download.minecraft.net", "official asset host"),
    ("android/java/dev/mcrust/McRustActivity.java", "PAUSE_EXCEPT", "pause except music/ui"),
]
for rel, needle, label in needles:
    ok(needle in src(rel), f"source {label}")

print(f"ALL CHECKS PASSED ({checks} checks)")

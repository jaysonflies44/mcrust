#!/usr/bin/env python3
"""H particles + obsidian evidence.

Verifies against local research copies only:
- supplied Minecraft Java 26.4.1 client JAR
  (research/original/client.jar): particle class
  inventory (no DiggingParticle), ParticleStatus keys,
  model particle textures for every defined block,
  obsidian tool tags.
- decompiled classes under research/decompiled/
  h_particles (Vineflower 1.12.0, local only): spawn
  formulas and CreativeModeTabs obsidian placement.
- Rust source needles for the ported formulas.

No proprietary data is copied into the repo.
"""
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


def dec(rel):
    return (ROOT / "research/decompiled/h_particles/out" / rel).read_text()


# --- class inventory ---
for cls in [
    "Particle", "SingleQuadParticle", "TerrainParticle",
    "ParticleEngine", "SplashParticle", "LavaParticle",
]:
    ok(f"net/minecraft/client/particle/{cls}.class" in names, f"class {cls}")
ok(
    "net/minecraft/client/particle/DiggingParticle.class" not in names,
    "no DiggingParticle in 26.4.1 (hit = TerrainParticle)",
)
status = jar.read("net/minecraft/server/level/ParticleStatus.class")
for key in [b"options.particles.all", b"options.particles.decreased",
            b"options.particles.minimal"]:
    ok(key in status, f"ParticleStatus key {key.decode()}")

# --- decompiled formula needles ---
terrain = dec("net/minecraft/client/particle/TerrainParticle.java")
for needle in ["this.gravity = 1.0F", "this.rCol = 0.6F",
               "this.quadSize /= 2.0F", "nextFloat() * 3.0F",
               "(this.uo + 1.0F) / 4.0F", "nextInt(10) + 1",
               "nextInt(20) + 20"]:
    ok(needle in terrain, f"TerrainParticle {needle}")
particle = dec("net/minecraft/client/particle/Particle.java")
for needle in ["4.0F / (this.random.nextFloat() * 0.9F + 0.1F)",
               "* 0.4F", "0.04 * this.gravity", "friction = 0.98F",
               "this.xd *= 0.7F"]:
    ok(needle in particle, f"Particle {needle}")
client_level = dec("ClientLevel.java")
for needle in ["double density = 0.25", "Math.max(2, Mth.ceil(widthX / 0.25))",
               "relX - 0.5", "setPower(0.2F).scale(0.6F)",
               "distanceToSqr(x, y, z) > 1024.0",
               "ParticleStatus.DECREASED && this.random.nextInt(3) == 0"]:
    ok(needle in client_level, f"ClientLevel {needle}")
living = dec("net/minecraft/world/entity/LivingEntity.java")
for needle in ["Math.min(0.2F + power / 15.0, 2.5)",
               "(int)(150.0 * scale)", "0.15F",
               "fallDistance + 1.0E-6"]:
    ok(needle in living, f"LivingEntity {needle}")
entity = dec("net/minecraft/world/entity/Entity.java")
for needle in ["canSpawnSprintParticle", "movement.x * -4.0, 1.5",
               "this.getY() + 0.1", "getOnPosLegacy"]:
    ok(needle in entity, f"Entity {needle}")
mpgm = dec("net/minecraft/client/multiplayer/MultiPlayerGameMode.java")
ok(mpgm.count("addBreakingBlockEffects") == 1,
   "addBreakingBlockEffects single call site (destroy start only)")
ok("playerWillDestroy" in mpgm, "destroyBlock -> playerWillDestroy (creative too)")

# --- obsidian tab: Natural only ---
tabs = dec("CreativeModeTabs.java")
ok(tabs.count("accept(Items.OBSIDIAN)") == 1, "obsidian accepted once")
natural_at = tabs.index("naturalBlocks.accept(Items.OBSIDIAN)")
stone_at = tabs.rindex("naturalBlocks.accept(Items.STONE)", 0, natural_at)
ok(stone_at < natural_at, "obsidian after stone in natural tab")
ok("buildingBlocks.accept(Items.OBSIDIAN)" not in tabs,
   "obsidian not in building blocks tab")

# --- obsidian tool tags (JAR data) ---
for tag, want in [("needs_diamond_tool", True), ("mineable/pickaxe", True),
                  ("needs_stone_tool", False), ("needs_iron_tool", False)]:
    data = json.loads(jar.read(f"data/minecraft/tags/block/{tag}.json"))
    ok(("minecraft:obsidian" in data["values"]) == want, f"tag {tag} obsidian={want}")

# --- particle texture table re-derived from JAR models ---
BLOCKS = (
    "stone grass_block dirt cobblestone oak_planks bedrock water lava sand "
    "oak_log oak_leaves glass obsidian red_sand ice snow_block "
    "white_terracotta orange_terracotta magenta_terracotta "
    "light_blue_terracotta yellow_terracotta lime_terracotta pink_terracotta "
    "gray_terracotta light_gray_terracotta cyan_terracotta purple_terracotta "
    "blue_terracotta brown_terracotta green_terracotta red_terracotta "
    "black_terracotta terracotta packed_ice red_sandstone blue_ice"
).split()


def model_textures(name, seen=()):
    try:
        model = json.loads(jar.read(f"assets/minecraft/models/block/{name}.json"))
    except KeyError:
        return {}
    tex = dict(model.get("textures", {}))
    parent = model.get("parent", "").replace("minecraft:block/", "")
    if parent and parent not in seen:
        merged = model_textures(parent, seen + (name,))
        merged.update(tex)
        tex = merged
    return tex


def particle_sprite(block):
    bs = json.loads(jar.read(f"assets/minecraft/blockstates/{block}.json"))
    variant = list(bs["variants"].values())[0]
    first = variant[0] if isinstance(variant, list) else variant
    tex = model_textures(first["model"].replace("minecraft:block/", ""))
    value = tex.get("particle")
    while isinstance(value, str) and value.startswith("#"):
        value = tex.get(value[1:])
    if isinstance(value, dict):  # glass: {force_translucent, sprite}
        value = value["sprite"]
    return value.replace("minecraft:", "")


rust = src("src/net/minecraft/client/particle/terrain_particle.rs")
table = dict(re.findall(r'blocks::([A-Z_]+) => "(block/[a-z_]+)"', rust))
for block in BLOCKS:
    const = block.upper()
    ok(table.get(const) == particle_sprite(block),
       f"particle texture {block} = {particle_sprite(block)}")

# --- Rust formula needles ---
engine = src("src/net/minecraft/client/particle/particle_engine.rs")
for needle in ["let count = 4;", "set_power(0.2)", "scale(0.6)",
               "next_gaussian() * 0.15", "delta_movement.x * -4.0",
               "1024.0", "next_int_bound(3)"]:
    ok(needle in engine, f"engine {needle}")

print(f"\n{checks} checks passed")

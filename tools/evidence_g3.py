#!/usr/bin/env python3
"""G3 evidence: survival systems + HUD exact-OG traced to
individually Vineflower-decompiled OG 26.4.1 classes
(research/decompiled/primary/, local only, never
redistributed) + bytecode (tools/classfile.py) + JAR
sprite/lang/damage-type data. Asserts the values the Rust
port uses; prints ALL CHECKS PASSED."""
import json
import struct
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))
from classfile import parse_class  # noqa: E402

jar = zipfile.ZipFile(ROOT / "research/original/client.jar")
dec = ROOT / "research/decompiled/primary"
checks = 0


def ok(cond, label):
    global checks
    assert cond, label
    checks += 1
    print("ok", label)


def read(rel):
    return (dec / rel).read_text(errors="replace")


def png_dim(name):
    d = jar.read(name)
    assert d[:8] == b"\x89PNG\r\n\x1a\n", name
    return struct.unpack(">II", d[16:24])


lang = json.loads(jar.read("assets/minecraft/lang/en_us.json"))

# --- FoodData defaults + tick rules ---
food = read("net/minecraft/world/food/FoodData.java")
ok("private int foodLevel = 20" in food, "foodLevel default 20")
ok("private float saturationLevel = 5.0F" in food,
   "saturation default 5.0")
ok("if (this.exhaustionLevel > 4.0F)" in food
   and "this.exhaustionLevel -= 4.0F" in food,
   "exhaustion drain >4.0 step 4.0")
ok("difficulty != Difficulty.PEACEFUL" in food,
   "food drain peaceful gate")
ok("this.foodLevel >= 20" in food and "this.tickTimer >= 10" in food
   and "Math.min(this.saturationLevel, 6.0F)" in food,
   "fast regen food>=20 every 10, spent min(sat,6)")
ok("this.foodLevel >= 18" in food and "this.tickTimer >= 80" in food
   and "healNaturally(1.0F)" in food
   and "addExhaustion(6.0F)" in food,
   "slow regen food>=18 every 80 heal 1 exhaustion 6")
ok("this.foodLevel <= 0" in food
   and "player.getHealth() > 10.0F || difficulty == Difficulty.HARD"
   in food
   and "player.getHealth() > 1.0F && difficulty == Difficulty.NORMAL"
   in food
   and "damageSources().starve(), 1.0F" in food,
   "starve floors >10 / hard / normal >1, damage 1")
for name in ["foodLevel", "foodTickTimer", "foodSaturationLevel",
             "foodExhaustionLevel"]:
    ok(f'"{name}"' in food, f"FoodData NBT {name}")
ok("Math.min(this.exhaustionLevel + amount, 40.0F)" in food,
   "addExhaustion cap 40")
ok("getFoodLevel() > 6.0F" in food, "hasEnoughFood > 6")

# FoodConstants bytecode ConstantValue check via classfile
fc = parse_class(jar.read("net/minecraft/world/food/FoodConstants.class"))
fc_fields = {f["name"] for f in fc["fields"]}
for name in ["MAX_FOOD", "START_SATURATION", "EXHAUSTION_DROP",
             "HEALTH_TICK_COUNT", "HEALTH_TICK_COUNT_SATURATED",
             "EXHAUSTION_JUMP", "EXHAUSTION_SPRINT_JUMP",
             "EXHAUSTION_MINE", "EXHAUSTION_SPRINT"]:
    ok(name in fc_fields, f"FoodConstants.{name} exists")
ok(any(m["name"] == "saturationByModifier" for m in fc["methods"]),
   "FoodConstants.saturationByModifier exists")

# --- Player XP / score / exhaustion / death ---
player = read("net/minecraft/world/entity/player/Player.java")
ok("public int experienceLevel = 0" in player
   and "public int totalExperience = 0" in player
   and "public float experienceProgress = 0.0F" in player,
   "XP fields default 0")
ok("112 + (this.experienceLevel - 30) * 9" in player
   and "37 + (this.experienceLevel - 15) * 5" in player
   and "7 + this.experienceLevel * 2" in player,
   "getXpNeededForNextLevel piecewise 112/37/7")
ok("this.increaseScore(i)" in player
   and "Math.clamp(this.totalExperience + i, 0, Integer.MAX_VALUE)"
   in player,
   "giveExperiencePoints score + total clamp")
for name in ["XpP", "XpLevel", "XpTotal", "XpSeed", "Score"]:
    ok(f'"{name}"' in player, f"Player NBT {name}")
ok("if (!this.abilities.invulnerable)" in player
   and "this.foodData.addExhaustion(amount)" in player,
   "causeFoodExhaustion invulnerable gate")
ok("if (this.abilities.mayfly)" in player
   and "causeFallDamage" in player,
   "Player.causeFallDamage mayfly gate")
ok("KEEP_INVENTORY" in player and "this.inventory.dropAll()" in player,
   "death dropAll when !keepInventory")

# --- LivingEntity health / hurt / fall ---
living = read("net/minecraft/world/entity/LivingEntity.java")
ok("Math.clamp(health, 0.0F, this.getMaxHealth())" in living,
   "setHealth clamp 0..max")
ok("this.damageCooldownTime > 10.0F" in living
   and "damage - this.lastHurt" in living
   and "this.damageCooldownTime = 20" in living
   and "this.hurtDuration = 10" in living,
   "damage cooldown >10 excess, 20/10 timers")
ok("fallDistance + 1.0E-6" in living
   and "SAFE_FALL_DISTANCE" in living
   and "FALL_DAMAGE_MULTIPLIER" in living,
   "calculateFallPower fall+1e-6-safe, multiplier")
ok("Mth.floor(this.getAttributeValue(Attributes.ARMOR))" in living,
   "getArmorValue floor(ARMOR)")
for name in ["Health", "HurtTime", "AbsorptionAmount"]:
    ok(f'"{name}"' in living, f"LivingEntity NBT {name}")
ok("canHealNaturally" in living
   and "getHealth() > 0.0F && this.getHealth() < this.getMaxHealth()"
   in living,
   "canHealNaturally 0<health<max")

attrs = read("net/minecraft/world/entity/ai/attributes/Attributes.java")
ok('"max_health", new RangedAttribute("attribute.name.max_health", 20.0, 1.0, 1024.0)'
   in attrs, "MAX_HEALTH default 20 range 1..1024")
ok('"armor", new RangedAttribute("attribute.name.armor", 0.0, 0.0, 30.0)'
   in attrs, "ARMOR default 0")
ok('"safe_fall_distance", new RangedAttribute('
   '"attribute.name.safe_fall_distance", 3.0' in attrs,
   "SAFE_FALL_DISTANCE default 3")
ok('"fall_damage_multiplier"' in attrs and "1.0, 0.0, 100.0" in attrs,
   "FALL_DAMAGE_MULTIPLIER default 1")

entity = read("net/minecraft/world/entity/Entity.java")
ok("public int getMaxAirSupply() {\n      return 300;" in entity,
   "getMaxAirSupply 300")
for name in ["fall_distance", "Air", "invulnerable_time"]:
    ok(f'"{name}"' in entity, f"Entity NBT {name}")

# --- ServerPlayer exhaustion sources + peaceful + respawn ---
server = read("net/minecraft/server/level/ServerPlayer.java")
ok("this.causeFoodExhaustion(0.1F * horizontalDistance * 0.01F)" in server,
   "sprint exhaustion 0.1*cm*0.01")
ok("this.causeFoodExhaustion(0.2F)" in server
   and "this.causeFoodExhaustion(0.05F)" in server,
   "jump exhaustion sprint 0.2 / normal 0.05")
ok("Difficulty.PEACEFUL" in server
   and "this.tickCount % 20 == 0" in server
   and "this.tickCount % 10 == 0" in server,
   "peaceful tickRegeneration 20/10")
ok("this.setHealth(this.getMaxHealth())" in server
   and "KEEP_INVENTORY) || oldPlayer.isSpectator()" in server
   and "transferInventoryXpAndScore" in server,
   "respawn restoreFrom health/XP/inventory rules")
ok("this.foodData.tick(this)" in server, "doTick foodData.tick")
block = read("net/minecraft/world/level/block/Block.java")
ok("player.causeFoodExhaustion(0.005F)" in block,
   "Block.playerDestroy exhaustion 0.005")
ok("entity.causeFallDamage(reducedFallDistance, 1.0F" in block,
   "Block.fallOn reduced fall damage")

# Damage types: fall/starve exhaustion 0, scaling
for name in ["fall", "starve"]:
    data = json.loads(jar.read(f"data/minecraft/damage_type/{name}.json"))
    ok(data["exhaustion"] == 0.0, f"damage_type {name} exhaustion 0")
    ok(data["scaling"] == "when_caused_by_living_non_player",
       f"damage_type {name} no difficulty scaling for fall/starve")
rules = read("net/minecraft/world/level/gamerules/GameRules.java")
ok('registerBoolean("keep_inventory", GameRuleCategory.PLAYER, false)'
   in rules, "KEEP_INVENTORY default false")
ok('registerBoolean("natural_health_regeneration", '
   'GameRuleCategory.PLAYER, true)' in rules,
   "NATURAL_HEALTH_REGENERATION default true")
ok('registerBoolean("fall_damage", GameRuleCategory.PLAYER, true)'
   in rules, "FALL_DAMAGE default true")

# --- Hud layout ---
hud = read("net/minecraft/client/gui/Hud.java")
ok("int xLeft = graphics.guiWidth() / 2 - 91" in hud
   and "int xRight = graphics.guiWidth() / 2 + 91" in hud
   and "int yLineBase = graphics.guiHeight() - 39" in hud,
   "HUD xLeft/xRight/yLineBase")
ok("if (this.minecraft.gameMode.canHurtPlayer())" in hud
   and "extractPlayerHealth" in hud,
   "player health gated canHurtPlayer")
ok("hasExperience() && this.minecraft.player.experienceLevel > 0"
   in hud, "level number gate hasExperience && level>0")
ok("int yLineArmor = yLineBase - (numHealthRows - 1) * healthRowHeight - 10"
   in hud, "armor row above hearts")
ok("if (armor > 0)" in hud, "armor only when > 0")
ok("currentHealth + absorption <= 4" in hud
   and "healthExtractionRandom.nextInt(2)" in hud
   and "setSeed(this.tickCount * 312871)" in hud,
   "low-health wobble seeded tick*312871")
ok("getSaturationLevel() <= 0.0F && this.tickCount % (food * 3 + 1) == 0"
   in hud, "food shake saturation empty")
ok("healthBlinkTime = this.tickCount + 20" in hud
   and "healthBlinkTime = this.tickCount + 10" in hud,
   "blink +20 hurt / +10 heal")
for sprite in ["hud/armor_empty", "hud/armor_half", "hud/armor_full",
               "hud/food_empty", "hud/food_half", "hud/food_full",
               "hud/air", "hud/air_bursting", "hud/air_empty",
               "hud/heart/container", "hud/heart/full", "hud/heart/half",
               "hud/heart/hardcore_full", "hud/heart/hardcore_half",
               "hud/heart/container_hardcore"]:
    ok(f'"{sprite}"' in hud, f"Hud sprite {sprite}")
    name = f"assets/minecraft/textures/gui/sprites/{sprite}.png"
    ok(name in jar.namelist() and png_dim(name) == (9, 9),
       f"jar sprite {sprite} 9x9")

mode = read("net/minecraft/client/multiplayer/MultiPlayerGameMode.java")
ok(mode.count("return this.localPlayerMode.isSurvival();") >= 2,
   "canHurtPlayer + hasExperience = isSurvival")
gametype = read("net/minecraft/world/level/GameType.java")
ok("return this == SURVIVAL || this == ADVENTURE;" in gametype,
   "isSurvival survival|adventure")

# --- Experience bar / contextual bar ---
xpbar = read("net/minecraft/client/gui/contextualbar/ExperienceBar.java")
ok("player.experienceProgress * 183.0F" in xpbar,
   "XP progress *183")
ok("182, 5" in xpbar, "XP bar 182x5")
cbar = read("net/minecraft/client/gui/contextualbar/ContextualBar.java")
ok("int WIDTH = 182" in cbar and "int HEIGHT = 5" in cbar
   and "int MARGIN_BOTTOM = 24" in cbar,
   "ContextualBar 182/5/24")
ok("-8323296" in cbar and "-16777216" in cbar,
   "level colours green -8323296 outline black")
ok("guiHeight() - 24 - 9 - 2" in cbar, "level y height-35")
for sprite in ["hud/experience_bar_background",
               "hud/experience_bar_progress"]:
    name = f"assets/minecraft/textures/gui/sprites/{sprite}.png"
    ok(name in jar.namelist() and png_dim(name) == (182, 5),
       f"jar sprite {sprite} 182x5")

# --- DeathScreen ---
death = read("net/minecraft/client/gui/screens/DeathScreen.java")
ok("this.width / 2 - 100, this.height / 4 + 72, 200, 20" in death,
   "respawn button w/2-100 h/4+72 200x20")
ok("this.height / 4 + 96" in death, "title button h/4+96")
ok("if (this.delayTicker == 20)" in death
   and "setButtonsActive(true)" in death,
   "buttons active at delayTicker 20")
ok("1615855616, -1602211792" in death,
   "death gradient colours")
ok("TextAlignment.CENTER, middleLine, 85" in death
   and "TextAlignment.CENTER, middleLine, 100" in death,
   "cause y85 score y100")
ok("withScale(2.0F)" in death, "title scale 2")
ok("shouldCloseOnEsc" in death and "isPauseScreen" in death,
   "esc/pause overrides present")
for key in ["deathScreen.title", "deathScreen.title.hardcore",
            "deathScreen.respawn", "deathScreen.spectate",
            "deathScreen.titleScreen", "deathScreen.score.value",
            "deathScreen.quit.confirm", "gui.experience.level",
            "death.fell.accident.generic", "death.attack.starve"]:
    ok(key in lang, f"lang {key}={lang[key]!r}")

print(f"ALL CHECKS PASSED ({checks} checks)")

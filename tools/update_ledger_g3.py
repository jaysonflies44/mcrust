#!/usr/bin/env python3
"""G3 ledger update: survival systems + HUD exact-OG subset
TESTED_PARTIAL, merging member accounting with prior tasks
(never erasing). Phase 10.7 + 14.7/14.10/14.16 + 15.3
partials updated honestly. Idempotent. Parity NOT_STARTED."""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EVIDENCE = ("G3 2026-12-31: decompiled individually (Vineflower "
            "1.12.0, research/decompiled/primary/ local only), "
            "bytecode/JAR sprite+lang+damage-type data checked "
            "via tools/evidence_g3.py (128 checks pass); tests "
            "tests/g3_survival.rs (13 tests: fall amounts, "
            "damage cooldown, exhaustion/regen/starve timing, "
            "peaceful regen, jump/sprint exhaustion + sprint "
            "food gate, XP thresholds/loops, death-screen "
            "layout/flow, respawn clear, HUD layout/icon "
            "selection, XP bar geometry, creative hiding, "
            "player NBT round-trip; transcription-derived, "
            "not a Java oracle; device unverified). "
            "TESTED_PARTIAL, not parity.")

# internal -> (fields, methods, deferred reason)
PORTED = {
    "net/minecraft/world/food/FoodData": (
        {"DEFAULT_TICK_TIMER", "DEFAULT_EXHAUSTION_LEVEL",
         "foodLevel", "saturationLevel", "exhaustionLevel",
         "tickTimer"},
        {"<init>", "add", "eat", "tick",
         "readAdditionalSaveData", "addAdditionalSaveData",
         "getFoodLevel", "hasEnoughFood", "needsFood",
         "addExhaustion", "getSaturationLevel",
         "setFoodLevel", "setSaturation"},
        "eat(FoodProperties) overload has no food items yet; "
        "tick heal/starve applied via outcome to player hurt "
        "path (in-process adaptation)"),
    "net/minecraft/world/food/FoodConstants": (
        {"MAX_FOOD", "MAX_SATURATION", "START_SATURATION",
         "SATURATION_FLOOR", "EXHAUSTION_DROP",
         "HEALTH_TICK_COUNT", "HEALTH_TICK_COUNT_SATURATED",
         "HEAL_LEVEL", "SPRINT_LEVEL", "STARVE_LEVEL",
         "FOOD_SATURATION_POOR", "FOOD_SATURATION_LOW",
         "FOOD_SATURATION_NORMAL", "FOOD_SATURATION_GOOD",
         "FOOD_SATURATION_MAX", "FOOD_SATURATION_SUPERNATURAL",
         "EXHAUSTION_HEAL", "EXHAUSTION_JUMP",
         "EXHAUSTION_SPRINT_JUMP", "EXHAUSTION_MINE",
         "EXHAUSTION_ATTACK", "EXHAUSTION_WALK",
         "EXHAUSTION_CROUCH", "EXHAUSTION_SPRINT",
         "EXHAUSTION_SWIM"},
        {"<init>", "saturationByModifier"},
        "constants verified from bytecode ConstantValue"),
    "net/minecraft/client/gui/screens/DeathScreen": (
        {"TITLE_SCALE", "delayTicker", "causeOfDeath",
         "hardcore", "deathScore"},
        {"<init>", "init", "shouldCloseOnEsc",
         "handleExitToTitleScreen", "exitToTitleScreen",
         "extractRenderState", "visitText",
         "extractBackground", "extractDeathBackground",
         "isPauseScreen", "tick", "setButtonsActive"},
        "hardcore branch layout-only (hardcore disabled G1); "
        "cause click-url/reporting draft button deferred; "
        "world frozen behind screen (stated)"),
    "net/minecraft/client/gui/screens/DeathScreen$TitleConfirmScreen": (
        set(),
        {"<init>", "extractBackground"},
        "keyPressed escape handled by menu on_back subset"),
    "net/minecraft/client/gui/contextualbar/ExperienceBar": (
        {"EXPERIENCE_BAR_BACKGROUND_SPRITE",
         "EXPERIENCE_BAR_PROGRESS_SPRITE"},
        {"<init>", "extractBackground", "extractRenderState"},
        "locator/jump contextual priority deferred"),
    "net/minecraft/client/gui/contextualbar/ContextualBar": (
        {"WIDTH", "HEIGHT", "MARGIN_BOTTOM"},
        {"left", "top", "extractExperienceLevel"},
        "EMPTY bar + locator/jump bars deferred"),
    "net/minecraft/client/gui/Hud$HeartType": (
        {"CONTAINER", "NORMAL", "POISONED", "WITHERED",
         "ABSORBING", "FROZEN"},
        {"<init>", "getSprite", "forPlayer"},
        "poisoned/withered/frozen sprite ids ported, "
        "textures not extracted, never selected without "
        "mob effects"),
    "net/minecraft/client/gui/Hud": (
        {"CROSSHAIR_SPRITE", "HOTBAR_SPRITE",
         "HOTBAR_SELECTION_SPRITE", "ARMOR_EMPTY_SPRITE",
         "ARMOR_HALF_SPRITE", "ARMOR_FULL_SPRITE",
         "FOOD_EMPTY_HUNGER_SPRITE", "FOOD_HALF_HUNGER_SPRITE",
         "FOOD_FULL_HUNGER_SPRITE", "FOOD_EMPTY_SPRITE",
         "FOOD_HALF_SPRITE", "FOOD_FULL_SPRITE", "AIR_SPRITE",
         "AIR_POPPING_SPRITE", "AIR_EMPTY_SPRITE",
         "NUM_HEARTS_PER_ROW", "LINE_HEIGHT", "HEART_SIZE",
         "HEART_SEPARATION", "NUM_AIR_BUBBLES", "tickCount",
         "toolHighlightTimer", "lastHealth", "displayHealth",
         "lastHealthTime", "healthBlinkTime"},
        {"tick", "tickPlayerHealth", "extractHotbarAndDecorations",
         "extractItemHotbar", "extractSelectedItemName",
         "extractPlayerHealth", "extractArmor", "extractHearts",
         "extractHeart", "extractAirBubbles",
         "getCurrentAirSupplyBubble", "getEmptyBubbleDelayDuration",
         "extractFood", "extractCrosshair"},
        "attack indicator, boss/effects/chat/title/scoreboard/"
        "vehicle hearts/locator/jump bars, bubble-pop sound, "
        "regeneration heart offset deferred"),
    "net/minecraft/world/entity/player/Player": (
        {"foodData", "experienceLevel", "totalExperience",
         "experienceProgress", "enchantmentSeed", "takeXpDelay"},
        {"getScore", "setScore", "increaseScore", "die",
         "dropEquipment", "readAdditionalSaveData",
         "addAdditionalSaveData", "hurtServer", "actuallyHurt",
         "causeFallDamage", "giveExperiencePoints",
         "giveExperienceLevels", "getXpNeededForNextLevel",
         "causeFoodExhaustion",
         "hasEnoughFoodToDoExhaustiveManoeuvres", "getFoodData",
         "canEat"},
        "XP gain has no orb/item sources yet (state/bar/"
        "persistence real, no fake XP); death drops clear "
        "instead of item entities; stats/combat tracker/"
        "sleep/ender chest deferred"),
    "net/minecraft/world/entity/LivingEntity": (
        {"hurtTime", "hurtDuration", "damageCooldownTime",
         "dead", "lastHurt", "absorptionAmount"},
        {"checkFallDamage", "heal", "healNaturally",
         "canHealNaturally", "getHealth", "setHealth",
         "isDeadOrDying", "wasHurtRecently", "hurtServer",
         "die", "causeFallDamage", "calculateFallDamage",
         "calculateFallPower", "getArmorValue",
         "getDamageAfterArmorAbsorb", "getMaxHealth",
         "getMaxAbsorption", "getAbsorptionAmount",
         "setAbsorptionAmount", "jumpFromGround"},
        "armor absorb identity at armor 0 (CombatRules + "
        "equipment deferred); effects/knockback/totem/"
        "sounds/particles deferred; hurt tilt G11"),
    "net/minecraft/world/entity/Entity": (
        {"fallDistance", "invulnerableTime"},
        {"updateFallDistanceAndCheckFallDamage", "checkFallDamage",
         "causeFallDamage", "getMaxAirSupply", "getAirSupply",
         "setAirSupply", "resetFallDistance", "isInvulnerable"},
        "air state + HUD bubbles real, drowning tick G9; "
        "fall capture consumed same tick by player"),
    "net/minecraft/client/player/LocalPlayer": (
        set(),
        {"tick", "aiStep", "respawn", "hurtTo"},
        "respawn is in-process subset (no packet); hurtTo "
        "flash folded into Hud blink state"),
    "net/minecraft/server/level/ServerPlayer": (
        set(),
        {"doTick", "tickRegeneration", "checkMovementStatistics",
         "didNotMove", "jumpFromGround", "restoreFrom",
         "transferInventoryXpAndScore", "tick"},
        "rule helpers only (in-process adaptation); "
        "connection/advancements/stats/game-mode object "
        "deferred Phase 12"),
    "net/minecraft/world/entity/ai/attributes/Attributes": (
        {"MAX_HEALTH", "ARMOR", "ARMOR_TOUGHNESS",
         "MAX_ABSORPTION", "FALL_DAMAGE_MULTIPLIER"},
        set(),
        "default values only; registry/modifiers deferred"),
    "net/minecraft/client/multiplayer/MultiPlayerGameMode": (
        set(),
        {"canHurtPlayer", "hasExperience"},
        "gamemode synced from level.dat for HUD gates; "
        "creative abilities G5"),
}


def prior_ported(cls):
    fields, methods = set(), set()
    for key, acc in cls.items():
        if key.endswith("_member_accounting") and key != "g3_member_accounting":
            fields.update(acc.get("fields_ported", []))
            methods.update(acc.get("methods_ported", []))
    return fields, methods


def main():
    path = ROOT / "port-ledger.json"
    led = json.loads(path.read_text())
    by_name = {c["internal_name"]: c for c in led["classes"]}
    newly = 0
    total_f = total_m = 0
    for internal, (new_f, new_m, reason) in PORTED.items():
        cls = by_name[internal]
        prior_f, prior_m = prior_ported(cls)
        fields_ported, fields_deferred = [], []
        for f in cls["fields"]:
            tag = f[0] + f[1]
            if f[0] in new_f or tag in prior_f:
                fields_ported.append(tag)
            else:
                fields_deferred.append({"name": f[0], "descriptor": f[1],
                                        "reason": reason})
        methods_ported, methods_deferred = [], []
        for m in cls["methods"]:
            tag = m[0] + m[1]
            if m[0] in new_m or tag in prior_m:
                methods_ported.append(tag)
            else:
                methods_deferred.append({"name": m[0], "descriptor": m[1],
                                         "reason": reason})
        assert len(fields_ported) + len(fields_deferred) == len(cls["fields"])
        assert len(methods_ported) + len(methods_deferred) == len(cls["methods"])
        was = cls["status"]
        if was != "TESTED_PARTIAL":
            newly += 1
        cls["status"] = "TESTED_PARTIAL"
        cls["implementation_status"] = "TESTED_PARTIAL"
        cls["test_status"] = "TESTED_PARTIAL"
        cls["parity_status"] = "NOT_STARTED"
        if "G3 2026-12-31" not in cls.get("evidence", ""):
            cls["evidence"] = (cls.get("evidence", "") + " | " + EVIDENCE
                               + f" Deferred: {reason}.").strip(" |")
        cls["destination_created"] = True
        cls["g3_member_accounting"] = {
            "fields_ported": fields_ported,
            "fields_deferred": fields_deferred,
            "methods_ported": methods_ported,
            "methods_deferred": methods_deferred,
        }
        total_f += len(fields_ported)
        total_m += len(methods_ported)
        print(internal, was, "-> TESTED_PARTIAL",
              f"fields {len(fields_ported)}/{len(cls['fields'])}",
              f"methods {len(methods_ported)}/{len(cls['methods'])}")
    counts = {}
    for c in led["classes"]:
        counts[c["status"]] = counts.get(c["status"], 0) + 1
    led["counts_by_status"] = counts
    led["milestone"] = ("B PARTIALLY_COMPLETE; C PARTIALLY_COMPLETE — "
                        "C1-C9 done 2026-12-30, C10 host acceptance "
                        "PASS 2026-12-31, device acceptance pending; "
                        "GUI expansion G1+G2+G3 done 2026-12-31 "
                        "(exact-OG title/select/create/edit/confirm "
                        "+ Options tree + survival/HUD/death, APK "
                        "stays 0.6.0, no bump; G4+ not started); "
                        "D NOT_STARTED")
    path.write_text(json.dumps(led, indent=1))
    print("newly TESTED_PARTIAL", newly)
    print("ported members (cumulative in G3 classes)", total_f, total_m)
    print("counts", counts)

    ppath = ROOT / "phase-ledger.json"
    ph = json.loads(ppath.read_text())
    touched = {
        "10.7": ("health/max-health/absorption/armor-value state, "
                 "hurtServer damage-cooldown window, fall damage "
                 "formula, FoodData hunger/saturation/exhaustion/"
                 "regen/starve difficulty-gated, peaceful regen, "
                 "XP/score state, death/respawn keepInventory-false",
                 ["mob effects, CombatRules armor/magic absorb, "
                  "knockback, totem, damage sources beyond "
                  "fall/starve, XP orb sources, item-entity drops"]),
        "14.7": ("HUD hearts/food/armor/air/XP bar+level exact OG "
                 "layout/sprites/gates (creative hides), blink/"
                 "wobble/shake, DeathScreen exact layout + "
                 "20-tick delay + title confirm",
                 ["attack indicator, boss/effects/chat/title HUD, "
                  "vehicle hearts, locator/jump bars, debug overlay"]),
        "14.10": ("DeathScreen respawn/title flow with confirm; "
                  "pause/save-quit from C8/C9",
                  ["chat, command UI, debug screen, disconnect "
                   "screens"]),
        "14.16": ("tests/g3_survival.rs 13 tests + "
                  "tools/evidence_g3.py 128 checks",
                  ["Java oracle differential", "device tests",
                   "screenshot comparison"]),
        "15.3": ("player NBT survival fields OG names/types "
                 "(Health/HurtTime/AbsorptionAmount/Air/"
                 "fall_distance/invulnerable_time/food*/Xp*/Score) "
                 "round-trip + OG read defaults",
                 ["abilities packed, ender items, last death "
                  "location, attributes persistence"]),
    }
    for phase in ph["phases"]:
        for sub in phase["subphases"]:
            if sub["id"] in touched:
                ev, remaining = touched[sub["id"]]
                sub["status"] = "PARTIALLY_COMPLETE"
                prior = sub.get("parity_evidence", "")
                if "G3 2026-12-31" not in prior:
                    sub["parity_evidence"] = (
                        (prior + " | ") if prior else "") + "G3 2026-12-31: " + ev
                sub["remaining_work"] = remaining
                sub["tests"] = ["tests/g3_survival.rs",
                                "tools/evidence_g3.py"]
                sub["last_updated"] = "2026-12-31"
        statuses = [s["status"] for s in phase["subphases"]]
        if all(s == "NOT_STARTED" for s in statuses):
            phase["status"] = "NOT_STARTED"
        elif all(s in ("COMPLETE", "NOT_APPLICABLE") for s in statuses):
            phase["status"] = "COMPLETE"
        else:
            phase["status"] = "PARTIALLY_COMPLETE"
    ppath.write_text(json.dumps(ph, indent=1))
    print("phase ledger updated")


if __name__ == "__main__":
    main()

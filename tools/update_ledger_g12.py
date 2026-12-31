#!/usr/bin/env python3
"""G12 ledger update: correct OG sounds, starter subset.

17 new TESTED_PARTIAL classes (SoundEvents, Music,
Musics, BlockSoundCollection, BlockSoundSet,
BlockSoundSets, Sound, SoundInstance,
AbstractSoundInstance, SimpleSoundInstance,
BiomeAmbientSoundsHandler,
UnderLiquidAmbientSoundInstance,
UnderwaterAmbientSoundHandler, WeighedSoundEvents,
MusicManager, AmbientMoodSettings, BackgroundMusic);
merging member accounting with prior tasks (never
erasing). SoundManager/SoundEngine formulas live in
platform glue (no mirrored class file), so those
classes stay INSPECTED honestly. Phase evidence.
Idempotent. Parity NOT_STARTED. Final G1-G12 batch;
nothing beyond G12 started."""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EVIDENCE = (
    "G12 2026-12-31: decompiled individually "
    "(Vineflower, research/decompiled/g12/ local "
    "only), JAR data + official asset-index "
    "sounds.json checked via tools/evidence_g12.py "
    "(182 checks pass); tests tests/g12_sounds.rs "
    "(19): starter block sound-set mapping + five "
    "actions volume/pitch, sounds.json defaults/"
    "weighted/type=event resolution, category*master "
    "volume, pitch clamp, linear attenuation + pan, "
    "UI click 0.25, hurt/death variants + took-full "
    "gate, fall threshold/order, bucket/fizz/pickup/"
    "burn/extinguish/levelup formulas, step tracker, "
    "underwater fade/additions, cave moodiness, "
    "music selection/delays/frequency/replace, "
    "silent-music zero volume, pause/resume. "
    "Runtime download: sounds.json 656035 bytes + "
    "60 SFX events / 150 ogg / 4077526 bytes first "
    "launch hash-verified; music menu/game/creative "
    "42 tracks / 133539628 bytes on demand stated. "
    "Android SoundPool/MediaPlayer bridge; audio/"
    "device UNVERIFIED pending Jayson Helio G96 "
    "test. TESTED_PARTIAL, not parity. Biome music "
    "overrides, nether ambient loop/additions, XP "
    "orb source, particles, toast, sound preview "
    "deferred stated."
)

PORTED = {
    "net/minecraft/sounds/SoundEvents": (
        {
            "UI_BUTTON_CLICK", "PLAYER_HURT", "PLAYER_HURT_DROWN",
            "PLAYER_HURT_ON_FIRE", "PLAYER_DEATH", "PLAYER_SMALL_FALL",
            "PLAYER_BIG_FALL", "PLAYER_SPLASH",
            "PLAYER_SPLASH_HIGH_SPEED", "PLAYER_SWIM", "PLAYER_LEVELUP",
            "EXPERIENCE_ORB_PICKUP", "ITEM_PICKUP", "GENERIC_BURN",
            "GENERIC_EXTINGUISH_FIRE", "BUCKET_FILL", "BUCKET_FILL_LAVA",
            "BUCKET_EMPTY", "BUCKET_EMPTY_LAVA", "WATER_AMBIENT",
            "LAVA_AMBIENT", "LAVA_POP", "LAVA_EXTINGUISH", "AMBIENT_CAVE",
            "AMBIENT_UNDERWATER_ENTER", "AMBIENT_UNDERWATER_EXIT",
            "AMBIENT_UNDERWATER_LOOP",
            "AMBIENT_UNDERWATER_LOOP_ADDITIONS",
            "AMBIENT_UNDERWATER_LOOP_ADDITIONS_RARE",
            "AMBIENT_UNDERWATER_LOOP_ADDITIONS_ULTRA_RARE",
            "MUSIC_MENU", "MUSIC_GAME", "MUSIC_CREATIVE",
        },
        set(),
        "only wired starter-scope event ids; full registry and events with no starter source deferred, never faked",
    ),
    "net/minecraft/sounds/Music": (
        {"sound", "minDelay", "maxDelay", "replaceCurrentMusic"},
        {"<init>", "sound", "minDelay", "maxDelay", "replaceCurrentMusic"},
        "record values exact; codec deferred",
    ),
    "net/minecraft/sounds/Musics": (
        {
            "ONE_SECOND", "THIRTY_SECONDS", "TEN_MINUTES",
            "TWENTY_MINUTES", "MENU", "CREATIVE", "GAME",
        },
        {"createGameMusic"},
        "MENU/CREATIVE/GAME exact; credits/end/end-boss/underwater deferred no starter source",
    ),
    "net/minecraft/world/level/block/sounds/BlockSoundCollection": (
        {"breakSound", "stepSound", "placeSound", "hitSound", "fallSound"},
        {"create", "createIds"},
        "five slots + block.<name>.<action> ids; mask/zip/select deferred",
    ),
    "net/minecraft/world/level/block/sounds/BlockSoundSet": (
        {
            "volume", "pitch", "breakSound", "stepSound", "placeSound",
            "hitSound", "fallSound", "EMPTY",
        },
        {
            "<init>", "volume", "pitch", "breakSound", "stepSound",
            "placeSound", "hitSound", "fallSound",
        },
        "starter sets from JAR JSON defaults 1.0/1.0; codec deferred",
    ),
    "net/minecraft/world/level/block/sounds/BlockSoundSets": (
        {"WOOD", "GRAVEL", "GRASS", "STONE", "GLASS", "SAND"},
        set(),
        "six starter sets exact; other sets deferred",
    ),
    "net/minecraft/client/resources/sounds/Sound": (
        {
            "location", "volume", "pitch", "weight", "type", "stream",
            "preload", "attenuationDistance",
        },
        {"<init>", "getPath", "getAttenuationDistance"},
        "sounds.json entry defaults exact; preload/resource validation deferred",
    ),
    "net/minecraft/client/resources/sounds/SoundInstance": (
        set(),
        {
            "getIdentifier", "getSound", "getSource", "isLooping",
            "isRelative", "getDelay", "getVolume", "getPitch", "getX",
            "getY", "getZ", "getAttenuation",
        },
        "instance field set consumed by platform engine; seeded random/canPlaySound deferred",
    ),
    "net/minecraft/client/resources/sounds/AbstractSoundInstance": (
        {
            "sound", "source", "identifier", "volume", "pitch", "x", "y",
            "z", "looping", "delay", "attenuation", "relative",
        },
        {"<init>", "getVolume", "getPitch"},
        "defaults + sampled volume/pitch product exact; soundEvent/random deferred",
    ),
    "net/minecraft/client/resources/sounds/SimpleSoundInstance": (
        set(),
        {
            "<init>", "forUI", "forMusic", "forLocalAmbience",
            "forAmbientAddition", "forAmbientMood",
        },
        "starter factories exact; preview/jukebox deferred",
    ),
    "net/minecraft/client/resources/sounds/BiomeAmbientSoundsHandler": (
        {"moodiness"},
        {"<init>", "getMoodiness", "tick"},
        "cave mood math exact; loop/additions nether-only deferred",
    ),
    "net/minecraft/client/resources/sounds/UnderLiquidAmbientSoundInstance": (
        {"FADE_DURATION", "fade"},
        {"<init>", "tick"},
        "fade 40 +1/-2 exact; player reference platform-owned",
    ),
    "net/minecraft/client/resources/sounds/UnderwaterAmbientSoundHandler": (
        {
            "CHANCE_PER_TICK", "RARE_CHANCE_PER_TICK",
            "ULTRA_RARE_CHANCE_PER_TICK", "tickDelay",
        },
        {"<init>", "tick"},
        "additions chances exact; player/soundManager platform-owned",
    ),
    "net/minecraft/client/sounds/WeighedSoundEvents": (
        {"list", "subtitle"},
        {"getWeight", "getSound"},
        "weighted selection exact; addSound/preload deferred",
    ),
    "net/minecraft/client/sounds/MusicManager": (
        {"STARTING_DELAY", "currentMusic", "gameMusicFrequency",
         "currentGain", "nextSongDelay"},
        {"<init>", "tick", "canReplace", "stopPlaying", "fadePlaying",
         "setMinutesBetweenSongs"},
        "delays/frequency/replace/fade exact; now-playing toast deferred",
    ),
    "net/minecraft/world/attribute/AmbientMoodSettings": (
        {
            "soundEvent", "tickDelay", "blockSearchExtent",
            "soundPositionOffset", "LEGACY_CAVE_SETTINGS",
        },
        {
            "<init>", "soundEvent", "tickDelay", "blockSearchExtent",
            "soundPositionOffset",
        },
        "legacy cave + overworld dimension values exact; codec deferred",
    ),
    "net/minecraft/world/attribute/BackgroundMusic": (
        {"defaultMusic", "creativeMusic", "underwaterMusic", "OVERWORLD"},
        {"<init>", "select", "defaultMusic", "creativeMusic",
         "underwaterMusic"},
        "dimension-default select exact; biome overrides deferred stated",
    ),
    # Touched existing classes: merge, never erase.
    "net/minecraft/sounds/SoundSource": (
        {
            "MASTER", "MUSIC", "RECORDS", "WEATHER", "BLOCKS", "HOSTILE",
            "NEUTRAL", "PLAYERS", "AMBIENT", "VOICE", "UI", "name",
        },
        {"values", "valueOf", "<init>", "getName"},
        "G12 categories wired to G2 sliders/engine",
    ),
    "net/minecraft/client/multiplayer/MultiPlayerGameMode": (
        set(),
        {"destroyBlock", "startDestroyBlock", "useItemOn"},
        "G12 break/place/hit + bucket fill/empty sound producers",
    ),
    "net/minecraft/client/player/LocalPlayer": (
        {"ambientSoundHandlers"},
        {"tick", "aiStep", "playSound", "getCurrentMood"},
        "G12 hurt/death/fall/levelup/burn/extinguish producers; underwater transitions platform-ticked",
    ),
    "net/minecraft/world/level/block/state/BlockBehaviour": (
        {"blockSoundSet"},
        {"getSounds"},
        "G12 default stone/noSound sound-set resolution",
    ),
    "net/minecraft/world/entity/Entity": (
        {"extinguishSoundCooldown"},
        {
            "lavaHurt", "playEntityOnFireExtinguishedSound",
            "applyMovementEmissionAndPlaySound", "playStepSound",
            "playSwimSound", "doWaterSplashEffect", "playSound",
            "getSoundSource",
        },
        "G12 step/swim/splash/burn/extinguish subset; combination/muffled/amethyst deferred no starter source",
    ),
    "net/minecraft/world/entity/LivingEntity": (
        set(),
        {
            "hurtServer", "playHurtSound", "getHurtSoundForDamage",
            "getHurtSound", "getDeathSound", "getFallDamageSound",
            "causeFallDamage", "playBlockFallSound", "getSoundVolume",
        },
        "G12 took-full hurt/death + fall/block-fall subset",
    ),
    "net/minecraft/world/entity/player/Player": (
        {"lastLevelUpTime"},
        {
            "getSwimSound", "getSwimSplashSound",
            "getSwimHighSpeedSplashSound", "playSound", "getSoundSource",
            "getHurtSound", "getDeathSound", "causeFallDamage",
            "giveExperienceLevels",
        },
        "G12 player sound ids/source + levelup conditions; XP orb source absent",
    ),
    "net/minecraft/client/Options": (
        {"soundSourceVolumes", "musicFrequency"},
        {
            "getFinalSoundSourceVolume", "getSoundSourceVolume",
            "musicFrequency",
        },
        "G12 G2 sliders/frequency wired live; sound device/preview deferred",
    ),
    "net/minecraft/client/gui/components/AbstractWidget": (
        {"active"},
        {"mouseClicked", "playDownSound", "playButtonClickSound"},
        "G12 active-widget UI click producer",
    ),
    "net/minecraft/world/level/block/LiquidBlock": (
        set(),
        {"shouldSpreadLiquid", "fizz", "getPickupSound"},
        "G12 fizz conversion producer",
    ),
    "net/minecraft/world/level/material/FlowingFluid": (
        set(),
        {"spreadTo"},
        "G12 lava-down-into-water fizz producer",
    ),
}


def prior_ported(cls):
    fields, methods = set(), set()
    for key, acc in cls.items():
        if key.endswith("_member_accounting") and key != "g12_member_accounting":
            fields.update(acc.get("fields_ported", []))
            methods.update(acc.get("methods_ported", []))
    return fields, methods


def main():
    path = ROOT / "port-ledger.json"
    led = json.loads(path.read_text())
    by_name = {c["internal_name"]: c for c in led["classes"]}
    newly = 0
    for internal, (new_f, new_m, reason) in PORTED.items():
        cls = by_name[internal]
        field_names = {f[0] for f in cls["fields"]}
        method_names = {m[0] for m in cls["methods"]}
        assert new_f <= field_names, (internal, new_f - field_names)
        assert new_m <= method_names, (internal, new_m - method_names)
        prior_f, prior_m = prior_ported(cls)
        fields_ported, fields_deferred = [], []
        for f in cls["fields"]:
            tag = f[0] + f[1]
            if f[0] in new_f or tag in prior_f:
                fields_ported.append(tag)
            else:
                fields_deferred.append(
                    {"name": f[0], "descriptor": f[1], "reason": reason})
        methods_ported, methods_deferred = [], []
        for m in cls["methods"]:
            tag = m[0] + m[1]
            if m[0] in new_m or tag in prior_m:
                methods_ported.append(tag)
            else:
                methods_deferred.append(
                    {"name": m[0], "descriptor": m[1], "reason": reason})
        assert len(fields_ported) + len(fields_deferred) == len(cls["fields"])
        assert len(methods_ported) + len(methods_deferred) == len(cls["methods"])
        if cls["status"] != "TESTED_PARTIAL":
            newly += 1
        cls["status"] = "TESTED_PARTIAL"
        cls["implementation_status"] = "TESTED_PARTIAL"
        cls["test_status"] = "TESTED_PARTIAL"
        cls["parity_status"] = "NOT_STARTED"
        if "G12 2026-12-31" not in cls.get("evidence", ""):
            cls["evidence"] = (cls.get("evidence", "") + " | " + EVIDENCE
                               + f" Deferred: {reason}.").strip(" |")
        cls["destination_created"] = True
        cls["g12_member_accounting"] = {
            "fields_ported": fields_ported,
            "fields_deferred": fields_deferred,
            "methods_ported": methods_ported,
            "methods_deferred": methods_deferred,
        }
        print(internal, "-> TESTED_PARTIAL",
              f"fields {len(fields_ported)}/{len(cls['fields'])}",
              f"methods {len(methods_ported)}/{len(cls['methods'])}")
    counts = {}
    for c in led["classes"]:
        counts[c["status"]] = counts.get(c["status"], 0) + 1
    led["counts_by_status"] = counts
    led["milestone"] = (
        "B PARTIALLY_COMPLETE; C PARTIALLY_COMPLETE — "
        "C1-C9 done 2026-12-30, C10 host acceptance "
        "PASS 2026-12-31, device acceptance pending; "
        "GUI expansion G1-G12 done 2026-12-31 (exact-OG "
        "GUI/Options/survival/inventory/creative/"
        "download + fog/streaming cap3 + player model/"
        "hand/smooth lighting + world generation "
        "biomes/carvers/features starter palette + "
        "water + lava exact physics/rendering/bucket/"
        "formation + bobbing/movement feel/animations "
        "+ OG sounds starter subset, APK 0.15.0, "
        "audio/device unverified); D NOT_STARTED")
    path.write_text(json.dumps(led, indent=1))
    print("newly TESTED_PARTIAL", newly)
    print("counts", counts)

    ppath = ROOT / "phase-ledger.json"
    ph = json.loads(ppath.read_text())
    touched_ids = {
        "4.3", "4.4", "4.6", "10.2", "10.7", "10.11",
        "14.1", "14.2", "14.3", "14.4", "14.9", "14.16",
        "16.9",
    }
    for phase in ph["phases"]:
        for sub in phase["subphases"]:
            if sub["id"] in touched_ids:
                prior = sub.get("parity_evidence", "")
                if "G12 2026-12-31" not in prior:
                    sub["parity_evidence"] = (
                        ((prior + " | ") if prior else "")
                        + "G12 2026-12-31: OG sounds starter "
                        "subset — sounds.json + 150 SFX ogg "
                        "first-launch hash-verified, music "
                        "42 tracks on demand, block/UI/player/"
                        "liquid/cave/underwater/music wired, "
                        "G2 category sliders live, Android "
                        "SoundPool/MediaPlayer; biome music/"
                        "nether ambient/XP orb/toast/preview "
                        "deferred; audio/device unverified; "
                        "APK 0.15.0 vc15")
                if sub["status"] == "NOT_STARTED":
                    sub["status"] = "PARTIALLY_COMPLETE"
                sub["tests"] = ["tests/g12_sounds.rs",
                                "tools/evidence_g12.py"]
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

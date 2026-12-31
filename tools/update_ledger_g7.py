#!/usr/bin/env python3
"""G7 ledger update: OG fog + player model + hand + lighting.

New TESTED_PARTIAL classes for the G7 ports, merging member
accounting with prior tasks (never erasing). Phase evidence
for fog/streaming/model/hand/lighting subphases. Idempotent.
Parity NOT_STARTED. G8 not started."""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EVIDENCE = ("G7 2026-12-31: decompiled individually "
            "(Vineflower, research/decompiled/g7/ local "
            "only), JAR shaders/assets checked via "
            "tools/evidence_g7.py (80 checks pass); tests "
            "tests/g7_fog_streaming.rs (5), "
            "tests/g7_lighting.rs (5), "
            "tests/g7_model_hand.rs (6) + g2/c5 updates; "
            "host screenshots McRust_g7_*.png (fog, "
            "third-person, hand oak_log/grass, smooth "
            "before/after/closeup) eyeballed, host "
            "software render not phone; host perf "
            "examples/g7_perf.rs seed42 radius3 49 chunks "
            "146566 quads. Device unverified (G96). "
            "TESTED_PARTIAL, not parity.")

# internal -> (fields, methods, deferred reason)
PORTED = {
    "net/minecraft/client/CameraType": (
        {"FIRST_PERSON", "THIRD_PERSON_BACK", "THIRD_PERSON_FRONT", "VALUES", "firstPerson", "mirrored"},
        {"values", "valueOf", "<init>", "isFirstPerson", "isMirrored", "cycle"},
        "exact cycle order; session-only as OG"),
    "net/minecraft/client/model/AnimationUtils": (
        set(), {"bobModelPart", "bobArms"},
        "crossbow/zombie/swingWeaponDown deferred"),
    "net/minecraft/client/model/HumanoidModel": (
        {"OVERLAY_SCALE", "HAT_OVERLAY_SCALE", "DUCK_WALK_ROTATION", "head", "hat", "body", "rightArm", "leftArm", "rightLeg", "leftLeg"},
        {"<init>", "createMesh", "setupAnim", "translateToHand", "getArm", "getHead"},
        "armor/baby/swim/spyglass/shield/bow/crossbow/spear poses deferred; EMPTY/ITEM arm poses + WHACK + crouch + walk + idle bob ported"),
    "net/minecraft/client/model/geom/ModelPart": (
        {"DEFAULT_SCALE", "x", "y", "z", "xRot", "yRot", "zRot", "xScale", "yScale", "zScale", "visible", "skipDraw", "cubes", "children", "initialPose"},
        {"<init>", "storePose", "getInitialPose", "setInitialPose", "resetPose", "loadPose", "hasChild", "getChild", "setPos", "setRotation", "translateAndRotate", "isEmpty"},
        "render/compile/visit/gui extents folded into DynamicQuad emission; nested Cube/Polygon/Vertex in same file"),
    "net/minecraft/client/model/geom/PartPose": (
        {"x", "y", "z", "xRot", "yRot", "zRot", "xScale", "yScale", "zScale", "ZERO"},
        {"<init>", "offset", "rotation", "offsetAndRotation", "x", "y", "z", "xRot", "yRot", "zRot"},
        "translated/scaled helpers deferred"),
    "net/minecraft/client/model/geom/builders/CubeListBuilder": (
        {"cubes", "xTexOffs", "yTexOffs", "mirror"},
        {"<init>", "texOffs", "mirror", "addBox", "getCubes", "create"},
        "visible-faces overloads folded"),
    "net/minecraft/client/model/geom/builders/CubeDefinition": (
        set(), {"<init>"},
        "definition record subset in builders file"),
    "net/minecraft/client/model/geom/builders/CubeDeformation": (
        set(), {"<init>"},
        "extend/grow subset"),
    "net/minecraft/client/model/player/PlayerModel": (
        {"slim"},
        {"<init>", "createMesh", "setupAnim", "translateToHand"},
        "wide Steve default runtime skin, slim geometry implemented/tested; armor/random part deferred"),
    "net/minecraft/client/player/FirstPersonHandsAndItems": (
        {"mainHandItem", "offHandItem", "mainHandHeight", "oMainHandHeight", "offHandHeight", "oOffHandHeight"},
        {"<init>", "tick", "itemUsed"},
        "map/crossbow hand selection deferred; stack identity by value stated"),
    "net/minecraft/client/renderer/FirstPersonHandsAndItemsRenderer": (
        set(),
        {"<init>", "submitPlayerArm", "applyArmSwing", "positionArmPreSwing", "applyItemArmTransform", "swingArmWithItem"},
        "empty main arm + ordinary held item main/off, WHACK, equip height, view-bob subset, hand FOV 70 + depth clear; map/crossbow/bow/eat/brush/shield/spear/scoping deferred, full bob G11"),
    "net/minecraft/client/renderer/LightmapRenderStateExtractor": (
        {"WHITE", "needsUpdate", "randomSource", "blockLightFlicker"},
        {"<init>", "tick", "extract"},
        "darkness/night-vision/boss at 0 deferred; lightmap.fsh host twin exact"),
    "net/minecraft/client/renderer/state/LightmapRenderState": (
        {"needsUpdate", "blockFactor", "blockLightTint", "skyFactor", "skyLightColor", "ambientColor", "brightness", "darknessEffectScale", "nightVisionEffectIntensity", "nightVisionColor", "bossOverlayWorldDarkening"},
        {"<init>"}, "field mirror"),
    "net/minecraft/client/renderer/SkyRenderer": (
        {"SUN_SIZE", "SUN_HEIGHT", "MOON_SIZE", "MOON_HEIGHT", "SUNRISE_STEPS"},
        {"<init>", "renderSunMoonAndStars", "renderSun", "renderMoon", "renderStars", "renderSunriseAndSunset"},
        "scaled celestial distance 80 preserving angular size, star cap 400 stated G96 guard, sky disc = clear+fog, occluder/end sky deferred"),
    "net/minecraft/client/renderer/entity/LivingEntityRenderer": (
        {"model"}, {"<init>", "scale", "getShadowRadius", "setupRotations"},
        "entity pose transform subset (scale/rotate/flip/avatar 0.9375/crouch offset); layers/name/death/swim deferred"),
    "net/minecraft/client/renderer/entity/layers/ItemInHandLayer": (
        set(), {"<init>", "submitArmWithItem"},
        "adult offset exact; baby/spear/use deferred"),
    "net/minecraft/client/renderer/entity/player/AvatarRenderer": (
        set(), {"<init>", "getTextureLocation", "scale", "submitHand", "setupRotations", "getRenderOffset"},
        "wide/slim, shadow radius 0.5, EMPTY/ITEM arm pose; cape/ears/name deferred"),
    "net/minecraft/client/renderer/feature/ShadowFeatureRenderer": (
        set(), {"<init>", "shadowVertex"},
        "shadow blob extraction subset; full-cube starter query stated"),
    "net/minecraft/client/renderer/fog/FogData": (
        {"environmentalStart", "renderDistanceStart", "environmentalEnd", "renderDistanceEnd", "skyEnd", "cloudEnd", "shouldCreateBossFog", "color"},
        {"<init>"}, "field mirror"),
    "net/minecraft/client/renderer/fog/FogRenderer": (
        set(), {"<init>", "setupFog", "computeFogColor"},
        "atmospheric plains-day subset + fog.glsl math exact non-improved; improved fog/boss/water/lava deferred (G9/G10)"),
    "net/minecraft/client/renderer/fog/environment/AtmosphericFogEnvironment": (
        {"rainFogMultiplier"}, {"<init>", "getBaseColor", "setupFog", "isApplicable"},
        "rain/weather darken deferred (no weather system)"),
    "net/minecraft/client/renderer/fog/environment/FogEnvironment": (
        set(), {"<init>"},
        "constants/helpers subset; other environments G9/G10"),
    "net/minecraft/client/resources/model/cuboid/ItemTransform": (
        {"rotation", "translation", "scale", "NO_TRANSFORM"},
        {"<init>", "apply", "rotation", "translation", "scale"},
        "deserializer clamp/scale subset"),
    "net/minecraft/client/resources/model/cuboid/ItemTransforms": (
        {"thirdPersonLeftHand", "thirdPersonRightHand", "firstPersonLeftHand", "firstPersonRightHand", "head", "gui", "ground", "fixed", "fixedFromBottom", "NO_TRANSFORMS"},
        {"<init>", "getTransform"},
        "left-hand fallback in model-set parser"),
    "net/minecraft/util/LightCoordsUtil": (
        {"FULL_BRIGHT", "FULL_SKY", "MAX_SMOOTH_LIGHT_LEVEL"},
        {"pack", "block", "sky", "withBlock", "smoothPack", "smoothBlock", "smoothSky", "addSmoothBlockEmission", "max", "smoothBlend", "smoothWeightedBlend", "getLightCoords"},
        "starter getLightCoords subset"),
    "net/minecraft/world/entity/WalkAnimationState": (
        {"speedOld", "speed", "position", "positionScale"},
        {"<init>", "setSpeed", "update", "stop", "speed", "position", "isMoving"},
        "exact subset"),
    # Already TESTED_PARTIAL: G7 additions merged.
    "net/minecraft/client/Camera": (set(), set(),
        "G7 detached third-person distance 4, mirrored front, collision zoom subset (sampled ray vs OG 8-jitter clip stated), BASE_HUD_FOV 70"),
    "net/minecraft/client/Options": (set(), set(),
        "G7 renderDistance effective cap 3 stated G96 guard (option 2..32 preserved), ambientOcclusion/entityShadows enabled, cameraType session F5"),
    "net/minecraft/client/renderer/block/BlockModelLighter": (set(), set(),
        "G7 smooth AO cubic path: adjacency/remap/diagonal fallback quirk/centre rules/smoothBlend; partial-face weighted deferred"),
    "net/minecraft/client/renderer/block/BlockStateModelSet": (set(), set(),
        "G7 models_by_id, display transforms + ambientocclusion parent inheritance, shade_direction_override"),
    "net/minecraft/client/renderer/chunk/SectionCompiler": (set(), set(),
        "G7 smooth light UV2 + AO colour, AO toggle, held item_model_quads with item grass tint"),
    "net/minecraft/world/entity/LivingEntity": (set(), set(),
        "G7 walk/body/head animation, WHACK swing state, attack/item-swap tickers"),
    "net/minecraft/client/multiplayer/MultiPlayerGameMode": (set(), set(),
        "G7 swing cadence/miss_time/itemUsed on placement"),
    "net/minecraft/client/player/LocalPlayer": (set(), set(),
        "G7 tick_animation after aiStep, xBob/yBob subset (full bob G11)"),
}


def prior_ported(cls):
    fields, methods = set(), set()
    for key, acc in cls.items():
        if key.endswith("_member_accounting") and key != "g7_member_accounting":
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
        prior_f, prior_m = prior_ported(cls)
        fields_ported, fields_deferred = [], []
        for f in cls["fields"]:
            tag = f[0] + f[1]
            if f[0] in new_f or tag in prior_f:
                fields_ported.append(tag)
            else:
                fields_deferred.append({"name": f[0], "descriptor": f[1], "reason": reason})
        methods_ported, methods_deferred = [], []
        for m in cls["methods"]:
            tag = m[0] + m[1]
            if m[0] in new_m or tag in prior_m:
                methods_ported.append(tag)
            else:
                methods_deferred.append({"name": m[0], "descriptor": m[1], "reason": reason})
        assert len(fields_ported) + len(fields_deferred) == len(cls["fields"])
        assert len(methods_ported) + len(methods_deferred) == len(cls["methods"])
        if cls["status"] != "TESTED_PARTIAL":
            newly += 1
        cls["status"] = "TESTED_PARTIAL"
        cls["implementation_status"] = "TESTED_PARTIAL"
        cls["test_status"] = "TESTED_PARTIAL"
        cls["parity_status"] = "NOT_STARTED"
        if "G7 2026-12-31" not in cls.get("evidence", ""):
            cls["evidence"] = (cls.get("evidence", "") + " | " + EVIDENCE
                               + f" Deferred: {reason}.").strip(" |")
        cls["destination_created"] = True
        cls["g7_member_accounting"] = {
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
        "GUI expansion G1+G2+G3+G4+G5+G6+G7 done "
        "2026-12-31 (exact-OG GUI/Options/survival/"
        "inventory/creative/download + render-distance "
        "fog/chunk streaming cap3 + player model/F5 + "
        "first-person hand + smooth lighting/AO/"
        "lightmap/sky/shadow, APK 0.10.0; G8+ not "
        "started); D NOT_STARTED")
    path.write_text(json.dumps(led, indent=1))
    print("newly TESTED_PARTIAL", newly)
    print("counts", counts)

    ppath = ROOT / "phase-ledger.json"
    ph = json.loads(ppath.read_text())
    touched = {
        "9.1": ("smooth lighting + AO cubic BlockModelLighter path, LightCoordsUtil smoothBlend, lightmap day/night skyDarken+gamma",
                ["partial-face weighted AO", "emissive starter blocks", "Java oracle differential"]),
        "9.9": ("day timeline evaluation (sky/fog colour, sky light, sun/moon/star angles, sunrise), sky renderer subset",
                ["weather/rain fog", "clouds", "sky occluder shader", "end sky"]),
        "10.7": ("walk/body/head animation, WHACK swing, attack/item-swap tickers",
                 ["effects/attributes beyond starter", "swim/elytra animation"]),
        "10.11": ("swing cadence, miss_time, itemUsed equip dip on placement",
                  ["offhand use/placement", "tool rules beyond starter"]),
        "13.4": ("terrain/dynamic GLES shaders: fog.glsl + lightmap.fsh uniforms, UV2 smooth light",
                 ["improved fog background sampling", "post-processing"]),
        "13.7": ("F5 first/third-back/third-front detached camera distance 4, collision zoom subset, hand FOV 70 separate",
                 ["OG 8-jitter clip exact", "sprint/flying FOV modifier exact"]),
        "13.8": ("budgeted streaming mesh queue nearest-first 4/frame, light-dirty remesh",
                 ["background meshing threads", "section visibility graph"]),
        "13.9": ("chunk streaming radius effective cap 3 (49 chunks), 1 load/4 unload per frame, fog hides edge, invisible wall removed, saved overlay + retained edits",
                 ["render distance above cap 3 on G96 unverified", "simulation distance"]),
        "13.13": ("display transforms, held block 3D model quads, shade_direction_override, ambientocclusion inheritance",
                  ["multipart/element rotation/uvlock", "item model properties beyond starter"]),
        "13.14": ("Steve wide/slim geometry/UV/overlay, walk/sneak/attack/head, avatar + shadow blob, item-in-hand layer",
                  ["cape/ears/name", "armor", "special arm poses"]),
        "13.16": ("fog formula/colour/shape environmental vs render, sky/fog colour plains day, sun/moon/stars/sunrise subset",
                  ["improved fog", "rain/boss/water/lava fog G9/G10", "clouds"]),
        "13.18": ("first-person arm swing/equip/bob subset, held oak_log/grass 3D, attack timing, depth clear",
                  ["full bobbing G11", "map/crossbow/bow/eat/shield/spear"]),
        "13.23": ("host perf seed42 radius3 146566 quads, budget 1 load/4 mesh/4 unload, screenshots eyeballed",
                  ["device FPS/render parity pending Jayson G96"]),
        "14.9": ("renderDistance wired effective cap3, ambientOcclusion/entityShadows enabled live",
                 ["improvedFog/cloud options function"]),
        "14.15": ("touch F5 button + key F5 cycle camera",
                  ["touch gestures beyond buttons"]),
        "16.1": ("APK 0.10.0 versionCode 10 + source zip keystore inside",
                 ["device run pending Jayson (G96)"]),
    }
    for phase in ph["phases"]:
        for sub in phase["subphases"]:
            if sub["id"] in touched:
                ev, remaining = touched[sub["id"]]
                sub["status"] = "PARTIALLY_COMPLETE"
                prior = sub.get("parity_evidence", "")
                if "G7 2026-12-31" not in prior:
                    sub["parity_evidence"] = ((prior + " | ") if prior else "") + "G7 2026-12-31: " + ev
                sub["remaining_work"] = remaining
                sub["tests"] = ["tests/g7_fog_streaming.rs", "tests/g7_lighting.rs",
                                "tests/g7_model_hand.rs", "tools/evidence_g7.py"]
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

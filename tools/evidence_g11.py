#!/usr/bin/env python3
"""G11 evidence: bobbing + movement feel + animations exact OG.

Verifies against the supplied 26.4.1 client JAR:
- float constants in the constant pools of the classes
  decompiled individually for G11 (Camera, GameRenderer,
  ClientAvatarState, AbstractClientPlayer, Avatar,
  HumanoidModel, LivingEntity, LivingEntityRenderer,
  AvatarRenderer, FirstPersonHandsAndItemsRenderer,
  LocalPlayer, Player, OverlayTexture)
- lang keys for bobView/fovEffectScale/damageTiltStrength
- source needles for the transcribed formulas
Prints ALL CHECKS PASSED with a count. No proprietary
data is copied into the repo; this reads the local
research JAR. Decompiled sources stay under
research/decompiled/g11/ (local only).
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


def class_floats(internal):
    data = jar.read(internal + ".class")
    return data


def has_float(internal, value):
    return struct.pack(">f", value) in class_floats(internal)


def has_double(internal, value):
    return struct.pack(">d", value) in class_floats(internal)


def src(rel):
    return (ROOT / rel).read_text()


# --- classes exist in JAR ---
CLASSES = [
    "net/minecraft/client/Camera",
    "net/minecraft/client/renderer/GameRenderer",
    "net/minecraft/client/entity/ClientAvatarState",
    "net/minecraft/client/player/AbstractClientPlayer",
    "net/minecraft/client/player/LocalPlayer",
    "net/minecraft/world/entity/Avatar",
    "net/minecraft/world/entity/Pose",
    "net/minecraft/world/entity/LivingEntity",
    "net/minecraft/world/entity/player/Player",
    "net/minecraft/world/entity/WalkAnimationState",
    "net/minecraft/client/model/HumanoidModel",
    "net/minecraft/client/model/AnimationUtils",
    "net/minecraft/client/model/player/PlayerModel",
    "net/minecraft/client/renderer/entity/LivingEntityRenderer",
    "net/minecraft/client/renderer/entity/player/AvatarRenderer",
    "net/minecraft/client/renderer/FirstPersonHandsAndItemsRenderer",
    "net/minecraft/client/player/FirstPersonHandsAndItems",
    "net/minecraft/client/renderer/texture/OverlayTexture",
    "net/minecraft/world/item/component/SwingAnimation",
    "net/minecraft/world/item/SwingAnimationType",
]
for internal in CLASSES:
    ok(internal + ".class" in names, f"JAR class {internal}")

# --- Camera: eye/FOV smoothing + death/fluid FOV ---
cam = "net/minecraft/client/Camera"
for value, label in [
    (0.5, "Camera eyeHeight/fovModifier lerp 0.5F"),
    (0.1, "Camera fovModifier clamp low 0.1F"),
    (1.5, "Camera fovModifier clamp high 1.5F"),
    (135.0, "Camera MAX_FOV 135"),
    (70.0, "Camera BASE_HUD_FOV 70"),
    (0.85714287, "Camera fluid FOV factor 0.85714287F"),
    (500.0, "Camera death zoom 500"),
    (20.0, "Camera death duration cap 20"),
    (4.0, "Camera detached distance 4"),
    (0.05, "Camera near plane 0.05"),
]:
    ok(has_float(cam, value), label)

# --- GameRenderer bobView/bobHurt ---
gr = "net/minecraft/client/renderer/GameRenderer"
for value, label in [
    (3.0, "bobView rotate Z bob*3"),
    (5.0, "bobView rotate X bob*5"),
    (0.2, "bobView cos phase -0.2"),
    (40.0, "bobHurt death roll 40"),
    (8000.0, "bobHurt death roll 8000"),
    (200.0, "bobHurt death roll +200"),
]:
    ok(has_float(gr, value), label)
ok(has_double(gr, 14.0), "bobHurt tilt hurt*14.0 (double)")

# --- ClientAvatarState bob/walkDist/cloak ---
cas = "net/minecraft/client/entity/ClientAvatarState"
for value, label in [
    (0.4, "updateBob lerp 0.4F"),
]:
    ok(has_float(cas, value), label)
ok(has_double(cas, 0.25), "cloak smoothing 0.25")
ok(has_double(cas, 10.0), "cloak teleport threshold 10.0")

# --- AbstractClientPlayer bob target + FOV modifier ---
acp = "net/minecraft/client/player/AbstractClientPlayer"
for value, label in [
    (0.1, "updateBob tBob cap 0.1F / scoping 0.1F"),
    (1.1, "FOV flying x1.1F"),
    (0.15, "FOV bow draw 0.15F"),
    (20.0, "FOV bow draw /20"),
]:
    ok(has_float(acp, value), label)

# --- Avatar pose dimensions ---
av = "net/minecraft/world/entity/Avatar"
for value, label in [
    (1.62, "Avatar standing eye 1.62"),
    (1.5, "Avatar crouch height 1.5"),
    (1.27, "Avatar crouch eye 1.27"),
    (0.4, "Avatar swim eye 0.4"),
    (0.6, "Avatar width/swim height 0.6"),
    (1.8, "Avatar standing height 1.8"),
    (0.2, "Avatar dying 0.2"),
]:
    ok(has_float(av, value), label)

# --- HumanoidModel walk + swim ---
hm = "net/minecraft/client/model/HumanoidModel"
for value, label in [
    (0.6662, "walk swing 0.6662F"),
    (1.4, "leg swing 1.4F"),
    (0.005, "duck walk 0.005F"),
    (0.5, "crouch body xRot 0.5F"),
    (0.4, "crouch arm +0.4F"),
    (4.2, "crouch head y +4.2F"),
    (3.2, "crouch body/arm y +3.2F"),
    (26.0, "swim cycle 26"),
    (14.0, "swim phase 14"),
    (22.0, "swim phase 22"),
    (1.8707964, "swim arm z 1.8707964F"),
    (5.012389, "swim left z 5.012389F"),
    (1.2707963, "swim right z 1.2707963F"),
    (0.3, "swim leg amplitude 0.3F"),
    (0.33333334, "swim leg slowdown 1/3"),
    (0.2, "attack body yRot 0.2F"),
    (1.2, "attack arm xRot 1.2F"),
    (0.75, "attack bb 0.75F"),
    (0.7, "attack head offset 0.7F"),
]:
    ok(has_float(hm, value), label)

# --- AnimationUtils idle bob ---
au = "net/minecraft/client/model/AnimationUtils"
for value, label in [
    (0.09, "bobModelPart cos age*0.09"),
    (0.067, "bobModelPart sin age*0.067"),
    (0.05, "bobModelPart amplitude 0.05"),
]:
    ok(has_float(au, value), label)

# --- LivingEntity swimAmount/death/walk ---
le = "net/minecraft/world/entity/LivingEntity"
for value, label in [
    (0.09, "swimAmount step 0.09F"),
    (4.0, "walkAnimation distance*4"),
    (0.4, "walkAnimation factor 0.4F"),
    (1.5, "handleDamageEvent walk setSpeed 1.5F"),
]:
    ok(has_float(le, value), label)

# --- LivingEntityRenderer death fall ---
ler = "net/minecraft/client/renderer/entity/LivingEntityRenderer"
for value, label in [
    (1.6, "death fall *1.6F"),
    (20.0, "death fall /20"),
    (90.0, "flip degrees 90"),
    (-1.501, "entity translate -1.501"),
]:
    ok(has_float(ler, value), label)

# --- AvatarRenderer swim rotation + scale ---
ar = "net/minecraft/client/renderer/entity/player/AvatarRenderer"
for value, label in [
    (0.9375, "avatar scale 0.9375"),
    (0.5, "shadow radius 0.5"),
    (-90.0, "swim body target -90"),
    (0.3, "swim translate z 0.3"),
]:
    ok(has_float(ar, value), label)

# --- First-person hand swing/equip ---
fp = "net/minecraft/client/renderer/FirstPersonHandsAndItemsRenderer"
for value, label in [
    (0.64000005, "arm pre-swing x 0.64000005"),
    (-0.71999997, "arm pre-swing z -0.71999997"),
    (70.0, "arm swing yRot 70"),
    (0.56, "item arm x 0.56"),
    (-0.52, "item arm y -0.52"),
    (-0.72, "item arm z -0.72"),
    (45.0, "item swing yRot 45"),
    (-80.0, "item swing xRot -80"),
    (0.1, "hand view lag *0.1"),
]:
    ok(has_float(fp, value), label)

fph = "net/minecraft/client/player/FirstPersonHandsAndItems"
for value, label in [
    (0.4, "equip height step 0.4F"),
    (0.1, "equip swap threshold 0.1F"),
]:
    ok(has_float(fph, value), label)

# --- LocalPlayer walkDist + xBob/yBob + crouch ---
lp = "net/minecraft/client/player/LocalPlayer"
for value, label in [
    (0.6, "addWalkedDistance *0.6F"),
    (0.5, "xBob/yBob lerp 0.5F"),
]:
    ok(has_float(lp, value), label)

# --- Player edge back-off ---
pl = "net/minecraft/world/entity/player/Player"
ok(has_double(pl, 0.05), "maybeBackOffFromEdge step 0.05")
ok(has_double(pl, 1.0e-7), "canFallAtLeast deflate 1e-7")

# --- OverlayTexture red row ---
ov = jar.read("net/minecraft/client/renderer/texture/OverlayTexture.class")
ok(struct.pack(">i", -1291911168) in ov,
   "OverlayTexture red pixel 0xB2FF0000")

# --- lang keys ---
lang = json.loads(jar.read("assets/minecraft/lang/en_us.json").decode())
for key in ["options.viewBobbing", "options.fovEffectScale",
            "options.damageTiltStrength", "options.fov"]:
    ok(key in lang, f"lang {key} = {lang.get(key)!r}")

# --- source needles: transcribed formulas present ---
needles = [
    ("src/net/minecraft/client/renderer/game_renderer.rs",
     "bob * 3.0", "bobView Z formula in source"),
    ("src/net/minecraft/client/renderer/game_renderer.rs",
     "40.0 - 8000.0 / (duration + 200.0)", "death roll formula"),
    ("src/net/minecraft/client/camera.rs",
     "0.85714287", "fluid FOV factor in source"),
    ("src/net/minecraft/client/entity/client_avatar_state.rs",
     "(t_bob - self.bob) * 0.4", "updateBob lerp in source"),
    ("src/net/minecraft/client/player/abstract_client_player.rs",
     "(speed_factor + 1.0) / 2.0", "FOV modifier formula"),
    ("src/net/minecraft/world/entity/avatar.rs",
     "eye_height: 1.27", "crouch eye in source"),
    ("src/net/minecraft/client/model/humanoid_model.rs",
     "animation_pos % 26.0", "swim cycle in source"),
    ("src/net/minecraft/world/entity/entity.rs",
     "maybe_back_off_from_edge", "edge back-off in source"),
    ("src/net/minecraft/client/options.rs",
     '"bobView"', "bobView option present"),
]
for rel, needle, label in needles:
    ok(needle in src(rel), label)

print(f"ALL CHECKS PASSED ({checks} checks)")

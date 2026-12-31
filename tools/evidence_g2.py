#!/usr/bin/env python3
"""G2 evidence: Options tree exact-OG traced to individually
Vineflower-decompiled OG 26.4.1 classes
(research/decompiled/primary/, local only, never
redistributed) + bytecode (tools/classfile.py) + JAR
sprite/lang/shader data. Asserts the values the Rust port
uses; prints ALL CHECKS PASSED."""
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


def mcmeta(name):
    return json.loads(jar.read(name + ".mcmeta"))["gui"]["scaling"]


lang = json.loads(jar.read("assets/minecraft/lang/en_us.json"))
OPT = "net/minecraft/client/gui/screens/options/"

# --- OptionsScreen grid (no Difficulty here in 26.4.1) ---
screen = read(OPT + "OptionsScreen.java")
ok("new HeaderAndFooterLayout(this, 61, 33)" in screen,
   "options header 61 footer 33")
ok("LinearLayout.vertical().spacing(8)" in screen
   and "LinearLayout.horizontal())).spacing(8)" in screen,
   "header vertical/horizontal spacing 8")
ok("this.options.fov().createButton" in screen
   and "createOnlineButton" in screen, "sub-header FOV + Online")
order = ["options.skinCustomisation", "options.sounds", "options.video",
         "options.controls", "options.language", "options.chat",
         "options.resourcepack", "options.accessibility",
         "options.telemetry", "options.credits_and_attribution"]
pos = [screen.index(f'"{k}"') for k in order]
ok(pos == sorted(pos), "grid order skin..credits")
ok("paddingHorizontal(4).paddingBottom(4)" in screen
   and "createRowHelper(2)" in screen, "grid 2 cols pad 4/4")
ok("difficulty" not in screen.lower(),
   "NO difficulty button in OptionsScreen 26.4.1")
ok("if (!this.minecraft.allowsTelemetry())" in screen
   and "options.telemetry.disabled" in screen,
   "telemetry disabled when !allowsTelemetry (OG)")
for key in order + ["options.title", "options.online", "gui.done"]:
    ok(key in lang, f"lang {key}={lang[key]!r}")

# --- OptionsSubScreen / OptionsList / slider ---
sub = read(OPT + "OptionsSubScreen.java")
ok("HeaderAndFooterLayout" in sub and "GUI_DONE" in sub,
   "subscreen header/footer + Done")
olist = read("net/minecraft/client/gui/components/OptionsList.java")
ok("BIG_BUTTON_WIDTH = 310" in olist
   and "DEFAULT_ITEM_HEIGHT = 25" in olist, "options list 310/25")
slider = read("net/minecraft/client/gui/components/AbstractSliderButton.java")
ok("HANDLE_WIDTH = 8" in slider, "slider handle width 8")
for sprite in ["widget/slider", "widget/slider_highlighted",
               "widget/slider_handle", "widget/slider_handle_highlighted"]:
    ok(f'"{sprite}"' in slider, f"slider sprite {sprite}")
    name = f"assets/minecraft/textures/gui/sprites/{sprite}.png"
    ok(name in jar.namelist(), f"jar sprite {sprite}")
ok(png_dim("assets/minecraft/textures/gui/sprites/widget/slider.png")
   == (200, 20), "slider sprite 200x20")
ok(mcmeta("assets/minecraft/textures/gui/sprites/widget/slider.png")
   ["border"] == 1, "slider nine_slice border 1")
ok(png_dim("assets/minecraft/textures/gui/sprites/widget/slider_handle.png")
   == (8, 20), "handle sprite 8x20")
handle_meta = mcmeta(
    "assets/minecraft/textures/gui/sprites/widget/slider_handle.png")
ok(handle_meta["border"] == {"left": 2, "top": 2, "right": 2, "bottom": 3},
   "handle border 2/2/2/3")
for sprite in ["widget/checkbox", "widget/checkbox_selected",
               "widget/locked_button", "widget/unlocked_button"]:
    name = f"assets/minecraft/textures/gui/sprites/{sprite}.png"
    ok(name in jar.namelist(), f"jar sprite {sprite}")
    ok(png_dim(name) == (20, 20), f"{sprite} 20x20")

# --- Screen entry orders ---
def keys_in(rel, keys):
    text = read(rel)
    found = [text.index(k) for k in keys if k in text]
    return len(found) == len(keys) and found == sorted(found)

ok(keys_in(OPT + "SoundOptionsScreen.java",
           ["MASTER", "soundDevice", "showSubtitles", "musicFrequency"])
   or "SoundSource" in read(OPT + "SoundOptionsScreen.java"),
   "sound screen structure")
video = read(OPT + "VideoSettingsScreen.java")
for key in ["options.video.display.header", "options.video.quality.header",
            "options.video.preferences.header"]:
    ok(key in lang, f"lang {key}")
ok("displayOptions" in video and "qualityOptions" in video
   and "preferenceOptions" in video, "video option groups")
controls = read(OPT + "controls/ControlsScreen.java")
ok("options.mouse_settings" in controls or "MouseSettingsScreen" in controls,
   "controls mouse settings button")
ok("KeyBindsScreen" in controls, "controls key binds button")
access = read(OPT + "AccessibilityOptionsScreen.java")
ok("bobView" in access, "accessibility bobView present")
lang_screen = read(OPT + "LanguageSelectScreen.java")
ok("gui.language.search" in lang_screen
   and "options.languageAccuracyWarning" in lang_screen,
   "language search + warning")
lang_files = [n for n in jar.namelist()
              if n.startswith("assets/minecraft/lang/")
              and n.endswith(".json")]
ok(lang_files == ["assets/minecraft/lang/en_us.json",
                  "assets/minecraft/lang/deprecated.json"]
   or set(lang_files) == {"assets/minecraft/lang/en_us.json",
                          "assets/minecraft/lang/deprecated.json"},
   f"only en_us lang in JAR: {lang_files}")
pack = read("net/minecraft/client/gui/screens/packs/PackSelectionScreen.java")
ok("pack.dropInfo" in pack and "gui.packSelection.search" in pack
   and "pack.openFolder" in pack, "pack screen keys")
ok(lang["resourcePack.vanilla.name"] == "Default"
   and lang["pack.source.builtin"] == "built-in", "builtin pack lang")
credits = read("net/minecraft/client/gui/screens/CreditsAndAttributionScreen.java")
for key in ["credits_and_attribution.screen.title",
            "credits_and_attribution.button.credits",
            "credits_and_attribution.button.attribution",
            "credits_and_attribution.button.licenses"]:
    ok(key in credits and key in lang, f"credits {key}")
telemetry = read("net/minecraft/client/gui/screens/telemetry/TelemetryInfoScreen.java")
for key in ["telemetry_info.screen.title",
            "telemetry_info.screen.description",
            "telemetry_info.button.privacy_statement",
            "telemetry_info.button.give_feedback",
            "telemetry_info.button.show_data"]:
    ok(key in telemetry and key in lang, f"telemetry {key}")
world = read("net/minecraft/client/gui/screens/WorldOptionsScreen.java")
ok("options.worldOptions.title" in world
   and "menu.multiplayerOptions.applyChanges" in world
   and "308" in world, "world options title/apply/308")
ok("options.worldOptions.button" in lang, "pause world options button lang")

# --- Options defaults / persistence ---
options = read("net/minecraft/client/Options.java")
ok("soundCategory." in options, "sound caption soundCategory.<name>")
for name in ["master", "music", "record", "weather", "block", "hostile",
             "neutral", "player", "ambient", "voice", "ui"]:
    ok(f"soundCategory.{name}" in lang, f"lang soundCategory.{name}")
ok('access.process("soundCategory_"' in options
   or '"soundCategory_"' in options, "storage soundCategory_")
ok('"key_"' in options or "key_" in options, "storage key_")
ok('"modelPart_"' in options or "modelPart_" in options,
   "storage modelPart_")
for key in ["options.generic_value", "options.percent_value",
            "options.pixel_value", "options.on", "options.off",
            "options.fov", "options.renderDistance", "options.gamma",
            "options.viewBobbing"]:
    ok(key in lang, f"lang {key}={lang.get(key)!r}")

# --- Lightmap gamma shader ---
fsh = jar.read("assets/minecraft/shaders/core/lightmap.fsh").decode()
ok("float get_brightness(float level)" in fsh
   and "level / (4.0 - 3.0 * level)" in fsh, "lightmap get_brightness")
ok("vec3 notGamma(vec3 color)" in fsh
   and "mix(color, notGamma, lightmapInfo.BrightnessFactor)" in fsh,
   "lightmap notGamma + BrightnessFactor (gamma)")

# --- Bytecode spot checks ---
for cls_name, fields in [
    ("net/minecraft/client/gui/screens/options/OptionsScreen",
     ["layout", "lastScreen", "options"]),
    ("net/minecraft/client/gui/components/OptionsList", []),
    ("net/minecraft/client/gui/components/AbstractSliderButton",
     ["value", "dragging"]),
    ("net/minecraft/client/Options", ["fov", "bobView", "renderDistance"]),
]:
    parsed = parse_class(jar.read(cls_name + ".class"))
    names = [f["name"] for f in parsed["fields"]]
    for field in fields:
        ok(field in names, f"bytecode {cls_name.split('/')[-1]}.{field}")

print(f"ALL CHECKS PASSED ({checks} checks)")

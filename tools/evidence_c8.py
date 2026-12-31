#!/usr/bin/env python3
"""C8 evidence: title/menu/pause/HUD constants traced to OG
decompiled classes + bytecode + JAR data. Asserts the values
the Rust port uses; prints ALL CHECKS PASSED."""
import json
import struct
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))
from classfile import parse_class  # noqa: E402

jar = zipfile.ZipFile(ROOT / "research/original/client.jar")
names = set(jar.namelist())
dec = ROOT / "research/decompiled/primary"


def read_dec(rel):
    return (dec / rel).read_text(errors="replace")


def png_dim(name):
    d = jar.read(name)
    assert d[:8] == b"\x89PNG\r\n\x1a\n", name
    return struct.unpack(">II", d[16:24])


checks = 0


def ok(cond, label):
    global checks
    assert cond, label
    checks += 1
    print("ok", label)


# --- integrated-server path (DECISIONS.md C8) ---
title = read_dec("net/minecraft/client/gui/screens/TitleScreen.java")
ok('Component.translatable("menu.singleplayer")' in title
   and "new SelectWorldScreen(this)" in title, "title singleplayer -> SelectWorldScreen")
ok(".bounds(this.width / 2 - 100, topPos, 200, 20)" in title, "title button 200x20 centred")
ok("int topPos = this.height / 4 + 48" in title, "title topPos h/4+48")
ok("int spacing = 24" in title, "title spacing 24")
ok('Component.translatable("menu.options")' in title
   and "bounds(var10002, topPos, 98, 20)" in title, "options 98x20")
ok('Component.translatable("menu.quit")' in title, "quit label key")
ok("graphics.text(this.font, versionString, 2, this.height - 10" in title,
   "version text at (2,h-10)")
ok("this.width - copyrightWidth - 2" in title, "copyright right-2")
flows = read_dec("net/minecraft/client/gui/screens/worldselection/WorldOpenFlows.java")
ok("createFreshLevel" in flows and "doWorldLoad" in flows, "WorldOpenFlows -> doWorldLoad")
mc = read_dec("net/minecraft/client/Minecraft.java")
ok("MinecraftServer.spin(" in mc and "new IntegratedServer(" in mc,
   "doWorldLoad spins IntegratedServer")
ok("Connection.connectToLocalServer(socketAddress)" in mc
   and "startMemoryChannel()" in mc, "memory-channel local connection")
ok("ClientHandshakePacketListenerImpl" in mc
   and "ServerboundHelloPacket" in mc, "handshake + hello packet")
ok("this.pause = this.hasSingleplayerServer() && this.gui.isPausing()"
   in mc, "pause = singleplayer && gui.isPausing && !published")
ok("disconnectWithSavingScreen" in mc, "local quit saves (C9 in port)")
pause = read_dec("net/minecraft/client/gui/screens/PauseScreen.java")
ok("BUTTON_WIDTH_FULL = 204" in pause and "BUTTON_WIDTH_HALF = 98" in pause,
   "pause button widths 204/98")
ok("MENU_PADDING_TOP = 50" in pause and "BUTTON_PADDING = 4" in pause,
   "pause padding 50/4")
ok('Component.translatable("menu.returnToGame")' in pause, "pause return key")
ok("disconnectButtonLabel(this.minecraft.isLocalServer())" in pause,
   "pause quit label local-aware")
screen = read_dec("net/minecraft/client/gui/screens/Screen.java")
ok("public boolean isPauseScreen() {\n      return true;" in screen,
   "Screen.isPauseScreen default true")
ok("extractTransparentBackground" in screen and "-1072689136" in screen
   and "-804253680" in screen, "inworld gradient colours")
ok('Identifier.withDefaultNamespace("textures/gui/menu_background.png")' in screen
   and "inworld_menu_background.png" in screen, "menu background textures")
ok("int size = 32" in screen, "menu background tile 32")

# --- seed parsing ---
wo = read_dec("net/minecraft/world/level/levelgen/WorldOptions.java")
ok("seedString.trim()" in wo and "Long.parseLong(seedString)" in wo
   and "seedString.hashCode()" in wo, "parseSeed trim/long/hashCode")
ok("RandomSource.create().nextLong()" in wo, "randomSeed nextLong")

# --- HUD ---
hud = read_dec("net/minecraft/client/gui/Hud.java")
ok('Identifier.withDefaultNamespace("hud/crosshair")' in hud, "crosshair sprite id")
ok("(graphics.guiWidth() - 15) / 2" in hud, "crosshair 15x15 centred")
ok("graphics.guiHeight() - 22, 182, 22" in hud, "hotbar 182x22 at h-22")
ok("screenCenter - 91 - 1 + player.getInventory().getSelectedSlot() * 20" in hud
   and "24,\n            23" in hud, "selection 24x23 slot*20")
ok("int x = screenCenter - 90 + i * 20 + 2" in hud
   and "graphics.guiHeight() - 16 - 3" in hud, "slot item pos")
ok("int y = graphics.guiHeight() - 59" in hud, "selected name y h-59")
ok("this.toolHighlightTimer = (int)(40.0 *" in hud, "tool highlight 40 ticks")
ok("this.toolHighlightTimer * 256.0F / 10.0F" in hud, "name alpha fade /10")

# --- options defaults/ranges ---
opts = read_dec("net/minecraft/client/Options.java")
ok("new IntRange(30, 110)" in opts and ", 70, OptionInstance.NO_ACTION" in opts,
   "fov default 70 range 30-110")
ok("UnitDouble.INSTANCE, 0.5" in opts, "sensitivity default 0.5 unit double")
ok("AUTO_GUI_SCALE = 0" in opts, "guiScale auto=0")
ok("new IntRange(2, largeDistances ? 32 : 16, false),\n         12," in opts,
   "renderDistance default 12 (not wired in base, stated)")

# --- JAR data: sprites, font, lang, panorama placeholders ---
ok(png_dim("assets/minecraft/textures/gui/sprites/widget/button.png") == (200, 20),
   "button sprite 200x20")
meta = json.loads(jar.read(
    "assets/minecraft/textures/gui/sprites/widget/button.png.mcmeta"))
ok(meta["gui"]["scaling"] == {"type": "nine_slice", "width": 200,
                               "height": 20, "border": 3},
   "button nine_slice border 3")
ok(png_dim("assets/minecraft/textures/gui/sprites/hud/hotbar.png") == (182, 22),
   "hotbar sprite 182x22")
ok(png_dim("assets/minecraft/textures/gui/sprites/hud/hotbar_selection.png") == (24, 23),
   "hotbar selection 24x23")
ok(png_dim("assets/minecraft/textures/gui/sprites/hud/crosshair.png") == (15, 15),
   "crosshair sprite 15x15")
ok(png_dim("assets/minecraft/textures/font/ascii.png") == (128, 128),
   "ascii font 128x128")
ok(png_dim("assets/minecraft/textures/gui/title/background/panorama_0.png") == (1, 1),
   "panorama in JAR is 1x1 placeholder (real faces in asset index)")
ok(png_dim("assets/minecraft/textures/gui/menu_background.png") == (16, 16),
   "menu_background 16x16")
font_inc = json.loads(jar.read("assets/minecraft/font/include/default.json"))
ascii_p = [p for p in font_inc["providers"]
           if p.get("file") == "minecraft:font/ascii.png"]
ok(len(ascii_p) == 1 and ascii_p[0]["ascent"] == 7
   and len(ascii_p[0]["chars"]) == 16, "ascii provider ascent 7, 16 rows")
space = json.loads(jar.read("assets/minecraft/font/include/space.json"))
ok(space["providers"][0]["advances"][" "] == 4, "space advance 4")
lang = json.loads(jar.read("assets/minecraft/lang/en_us.json"))
for key in ["menu.singleplayer", "menu.options", "menu.quit",
            "menu.returnToGame", "menu.returnToMenu", "menu.game",
            "selectWorld.create", "selectWorld.title",
            "selectWorld.enterName", "selectWorld.enterSeed",
            "selectWorld.seedInfo", "selectWorld.newWorld",
            "options.fov", "options.sensitivity", "options.guiScale",
            "gui.done", "gui.cancel", "block.minecraft.grass_block"]:
    ok(key in lang, f"lang key {key}")
ok("assets/minecraft/texts/splashes.txt" in names, "splashes.txt in JAR")
splash = read_dec("net/minecraft/client/gui/components/SplashRenderer.java")
ok("WIDTH_OFFSET = 123" in splash and "HEIGH_OFFSET = 69" in splash
   and "-Math.PI / 9" in splash, "splash offset/angle")
pano = read_dec("net/minecraft/client/renderer/Panorama.java")
ok("delta * 0.1F" in pano, "panorama spin 0.1/ms")

# --- bytecode member counts (ledger accounting basis) ---
for name, nf, nm in [
        ("net/minecraft/client/gui/screens/TitleScreen", 10, 38),
        ("net/minecraft/client/gui/screens/PauseScreen", 24, 29),
        ("net/minecraft/client/gui/Hud", 90, 83),
        ("net/minecraft/world/level/levelgen/WorldOptions", 6, 16)]:
    c = parse_class(jar.read(name + ".class"))
    ok(len(c["fields"]) == nf and len(c["methods"]) == nm,
       f"{name} members {nf}f/{nm}m")

print(f"ALL CHECKS PASSED ({checks})")

#!/usr/bin/env python3
"""G1 evidence: exact-OG title/select/create/edit/confirm
GUI traced to individually Vineflower-decompiled OG 26.4.1
classes (research/decompiled/primary/, local only, never
redistributed) + bytecode (tools/classfile.py) + JAR
sprite/lang data. Asserts the values the Rust port uses;
prints ALL CHECKS PASSED."""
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

# --- TitleScreen normal menu ---
title = read("net/minecraft/client/gui/screens/TitleScreen.java")
ok("int spacing = 24" in title and "int topPos = this.height / 4 + 48" in title,
   "title topPos h/4+48 spacing 24")
for key in ["menu.singleplayer", "menu.multiplayer", "menu.online",
            "menu.options", "menu.quit", "title.credits"]:
    ok(f'Component.translatable("{key}")' in title, f"title key {key}")
    ok(key in lang, f"lang {key}={lang[key]!r}")
ok(title.index("menu.singleplayer") < title.index("menu.multiplayer")
   < title.index("menu.online"), "title order single/multi/online(Realms)")
ok("CommonButtons.friends(" in title and "CommonButtons.language(" in title
   and "CommonButtons.accessibility(" in title, "title icon row friends/language/accessibility")
ok("int numberOfButtons = 3" in title
   and "numberOfButtons * buttonWidth + (numberOfButtons - 1) * 4" in title,
   "icon row 3x20 gap 4")
ok(".bounds(var10002, topPos, 98, 20)" in title, "options 98x20")
ok("new DraftIconButton(\n            this.width / 2 + 2," in title
   and "98,\n            20," in title, "quit 98x20 at w/2+2")
ok("graphics.text(this.font, versionString, 2, this.height - 10" in title,
   "version text (2,h-10)")
ok("this.width - copyrightWidth - 2" in title, "copyright right-2")
common = read("net/minecraft/client/gui/components/CommonButtons.java")
ok('"icon/language"), 15, 15' in common, "language icon 15x15")
ok('"icon/accessibility"), 15, 15' in common, "accessibility icon 15x15")
friends = read("net/minecraft/client/gui/components/FriendsButton.java")
ok('"friends/friends"), 16' in friends and "width, 20" in friends
   and "this.active = friendsAvailable" in friends,
   "friends sprite 16, h20, active=available")
ok(lang["menu.online"] == "Minecraft Realms", "menu.online is Realms")

# --- SelectWorldScreen + WorldSelectionList ---
select = read("net/minecraft/client/gui/screens/worldselection/SelectWorldScreen.java")
ok("new HeaderAndFooterLayout(this, 8 + 9 + 8 + 20 + 4, 60)" in select,
   "select header 49 footer 60")
ok("new EditBox(this.font, this.width / 2 - 100, 22, 200, 20" in select,
   "search EditBox 200x20 centred")
ok('Component.translatable("gui.selectWorld.search")' in select, "search hint key")
ok(".columnSpacing(8).rowSpacing(4)" in select, "footer grid spacing 8/4")
for key in ["selectWorld.create", "selectWorld.edit", "selectWorld.delete",
            "selectWorld.recreate"]:
    ok(f'Component.translatable("{key}")' in select, f"select key {key}")
ok(select.count(".width(71)") == 4, "edit/delete/recreate/back width 71")
ok("summary.primaryActionActive()" in select and "summary.canEdit()" in select
   and "summary.canRecreate()" in select and "summary.canDelete()" in select,
   "updateButtonStatus enablement")
wsl = read("net/minecraft/client/gui/screens/worldselection/WorldSelectionList.java")
ok("super(minecraft, width, height, 0, 36)" in wsl, "entry height 36")
ok("public int getRowWidth() {\n      return 270;" in wsl, "row width 270")
ok("private static final int ICON_SIZE = 32" in wsl, "icon 32")
ok("return this.getContentX() + 32 + 3" in wsl, "text x content+35")
ok("getContentY() + 1" in wsl and "getContentY() + 9 + 3" in wsl
   and "getContentY() + 9 + 9 + 3" in wsl, "row lines +1/+12/+21")
ok("-8355712" in wsl, "row grey -8355712")
ok("level.getLevelName().toLowerCase(Locale.ROOT).contains(filter)" in wsl
   and "level.getLevelId().toLowerCase(Locale.ROOT).contains(filter)" in wsl,
   "filter name-or-id lowercase contains")
ok("CreateWorldScreen.openFresh(this.minecraft" in wsl,
   "empty singleplayer list opens CreateWorld (no empty text)")
ok("doubleClick || this.mouseOverIcon(relX, relY, 32)" in wsl,
   "double-click or icon click joins")
ok('Component.translatable("selectWorld.deleteQuestion")' in wsl
   and 'Component.translatable("selectWorld.deleteWarning"' in wsl
   and 'Component.translatable("selectWorld.deleteButton")' in wsl,
   "delete ConfirmScreen keys")
ok("access.deleteLevel()" in wsl, "deleteLevel on confirm")
asl = read("net/minecraft/client/gui/components/AbstractSelectionList.java")
ok("return this.getY() + 2" in asl, "first entry y+2")
ok("return totalHeight + 4" in asl, "contentHeight sum+4")
ok("return this.getX() + this.width / 2 - this.getRowWidth() / 2" in asl,
   "rowLeft centred")
ok("return this.getRowRight() + this.scrollbarWidth() + 2" in asl,
   "scrollBarX rowRight+width+2")
ok("-16777216" in asl and "-8355712" in asl, "selection fill/outline colours")

# --- LevelSummary info + can* ---
summary = read("net/minecraft/world/level/storage/LevelSummary.java")
ok('Component.translatable("selectWorld.select")' in summary, "PLAY_WORLD key")
ok('"gameMode.hardcore"' in summary and '"gameMode." + this.getGameMode().getName()' in summary,
   "info gamemode segment")
ok('"selectWorld.commands"' in summary and '"selectWorld.version"' in summary
   and '"selectWorld.versionUnknown"' in summary, "info commands/version segments")
ok("public boolean canDelete() {\n      return true;" in summary, "canDelete always")
ok("return !this.isDisabled()" in summary, "primaryActionActive !disabled")

# --- CreateWorldScreen tabs ---
create = read("net/minecraft/client/gui/screens/worldselection/CreateWorldScreen.java")
ok(".addTab(GameTab.TITLE, new GameTab(this))" in create
   and ".addTab(WorldTab.TITLE, new WorldTab(this))" in create
   and ".addTab(MoreTab.TITLE, new MoreTab(this))" in create,
   "tabs Game/World/More order")
ok("TAB_COLUMN_WIDTH = 210" in create, "tab column 210")
ok('Button.builder(Component.translatable("selectWorld.create")' in create
   and "CommonComponents.GUI_CANCEL" in create, "footer create/cancel")
game = read("net/minecraft/client/gui/screens/worldselection/CreateWorldScreen$GameTab.java")
ok('"createWorld.tab.game.title"' in game, "game tab title key")
ok("new EditBox(CreateWorldScreen.access$000(this$0), 208, 20" in game,
   "name EditBox 208x20")
ok("SelectedGameMode.SURVIVAL" in game and "SelectedGameMode.HARDCORE" in game
   and "SelectedGameMode.CREATIVE" in game
   and game.index("SURVIVAL") < game.index("HARDCORE") < game.index("CREATIVE"),
   "gamemode cycle Survival/Hardcore/Creative")
ok(".create(0, 0, 210, 20, CreateWorldScreen.GAME_MODEL_LABEL" in game,
   "gamemode cycle 210x20")
ok("Difficulty.values()" in game and '"options.difficulty"' in game,
   "difficulty cycle values")
ok("CycleButton.onOffBuilder" in game and "ALLOW_COMMANDS" in game,
   "allow cheats on/off cycle")
world = read("net/minecraft/client/gui/screens/worldselection/CreateWorldScreen$WorldTab.java")
ok('"createWorld.tab.world.title"' in world and "WORLD_TAB_WIDTH = 310" in world,
   "world tab 310")
ok('.create(0, 0, 150, 20, Component.translatable("selectWorld.mapType")' in world,
   "world type cycle 150x20")
ok('"selectWorld.customizeType"' in world, "customize button")
ok("308, 20" in world and '"selectWorld.seedInfo"' in world, "seed EditBox 308 hint")
ok("SwitchGrid.builder(310)" in world and "GENERATE_STRUCTURES" in world
   and "BONUS_CHEST" in world, "switch grid structures/bonus")
more = read("net/minecraft/client/gui/screens/worldselection/CreateWorldScreen$MoreTab.java")
for key in ["selectWorld.gameRules", "selectWorld.dataPacks"]:
    ok(key in more, f"more tab {key}")
ok("EXPERIMENTS_LABEL" in more, "more tab experiments")
ui = read("net/minecraft/client/gui/screens/worldselection/WorldCreationUiState.java")
ok("SelectedGameMode.SURVIVAL" in ui and "Difficulty difficulty = Difficulty.NORMAL" in ui,
   "defaults survival/normal")
ok("this.allowCommands == null ? this.getGameMode() == WorldCreationUiState.SelectedGameMode.CREATIVE" in ui,
   "allowCommands default creative")
ok("SURVIVAL(\"survival\", GameType.SURVIVAL)" in ui
   and "HARDCORE(\"hardcore\", GameType.SURVIVAL)" in ui
   and "CREATIVE(\"creative\", GameType.CREATIVE)" in ui,
   "SelectedGameMode game types")
diff = read("net/minecraft/world/Difficulty.java")
for name, i, key in [("PEACEFUL", 0, "peaceful"), ("EASY", 1, "easy"),
                     ("NORMAL", 2, "normal"), ("HARD", 3, "hard")]:
    ok(f'{name}({i}, "{key}")' in diff, f"Difficulty {name} {i} {key}")
    ok(f"options.difficulty.{key}" in lang, f"lang difficulty {key}")
wo = read("net/minecraft/world/level/levelgen/WorldOptions.java")
ok('"generate_structures", true' in wo and '"bonus_chest", false' in wo,
   "WorldOptions defaults structures true bonus false")
ok("new WorldOptions(randomSeed(), true, false)" in wo, "defaultWithRandomSeed")

# --- EditWorld / Confirm ---
edit = read("net/minecraft/client/gui/screens/worldselection/EditWorldScreen.java")
ok("DEFAULT_WIDTH = 200" in edit and "HALF_WIDTH = 98" in edit, "edit widths 200/98")
for key in ["selectWorld.edit.resetIcon", "selectWorld.edit.openFolder",
            "selectWorld.edit.backup", "selectWorld.edit.backupFolder",
            "selectWorld.edit.optimize", "selectWorld.edit.save",
            "selectWorld.edit.title"]:
    ok(key in edit, f"edit key {key}")
ok("renameButton.active = !StringUtil.isBlank(newName)" in edit,
   "save active iff name non-blank")
ok("this.levelAccess.renameLevel(newName)" in edit, "renameLevel on save")
ok("graphics.centeredText(this.font, this.title, this.width / 2, 15, -1)" in edit,
   "edit title y15")
confirm = read("net/minecraft/client/gui/screens/ConfirmScreen.java")
ok("LinearLayout.vertical().spacing(8)" in confirm, "confirm spacing 8")
ok("LinearLayout.horizontal().spacing(4)" in confirm
   and "paddingTop(16)" in confirm, "confirm button row spacing4 pad16")
ok("setMaxWidth(this.width - 50).setMaxRows(15)" in confirm,
   "confirm message width-50 rows15")
ok("public boolean shouldCloseOnEsc() {\n      return false;" in confirm,
   "confirm esc=false (callback false)")

# --- Layout/widget constants ---
header = read("net/minecraft/client/gui/layouts/HeaderAndFooterLayout.java")
ok("DEFAULT_HEADER_AND_FOOTER_HEIGHT = 33" in header, "footer/header default 33")
tab = read("net/minecraft/client/gui/components/tabs/MenuTabBar.java")
ok("HEIGHT = 24" in tab and "MAX_WIDTH = 400" in tab and "MARGIN = 14" in tab,
   "MenuTabBar 24/400/14")
ok("Math.min(400, width) - 28" in tab, "tabsWidth min(400,w)-28")
grid_tab = read("net/minecraft/client/gui/components/tabs/GridLayoutTab.java")
ok("0.5F, 0.16666667F" in grid_tab, "grid tab align 0.5/1/6")
button = read("net/minecraft/client/gui/components/Button.java")
ok("DEFAULT_WIDTH = 150" in button and "DEFAULT_HEIGHT = 20" in button,
   "Button default 150x20")

# --- Bytecode spot checks (classfile.py) ---
for cls, fields in [
    ("net/minecraft/client/gui/screens/worldselection/CreateWorldScreen",
     ["TAB_COLUMN_WIDTH", "GROUP_BOTTOM"]),
    ("net/minecraft/client/gui/components/tabs/MenuTabBar", ["HEIGHT", "MAX_WIDTH"]),
    ("net/minecraft/world/Difficulty", ["PEACEFUL", "EASY", "NORMAL", "HARD"]),
]:
    parsed = parse_class(jar.read(cls + ".class"))
    names = [f["name"] for f in parsed["fields"]]
    for field in fields:
        ok(field in names, f"bytecode {cls.split('/')[-1]}.{field}")

# --- JAR sprites/lang ---
sprites = {
    "widget/button": (200, 20), "widget/button_disabled": (200, 20),
    "widget/text_field": (200, 20), "widget/tab": (130, 24),
    "widget/tab_selected": (130, 24), "widget/scroller": (6, 32),
    "icon/language": (15, 15), "icon/accessibility": (15, 15),
    "friends/friends": (16, 16), "world_list/join": (32, 32),
    "world_list/error": (32, 32),
}
for name, dim in sprites.items():
    ok(png_dim(f"assets/minecraft/textures/gui/sprites/{name}.png") == dim,
       f"sprite {name} {dim}")
ok(png_dim("assets/minecraft/textures/misc/unknown_pack.png") == (128, 128),
   "unknown_pack 128")
ok(mcmeta("assets/minecraft/textures/gui/sprites/widget/button.png")["border"] == 3,
   "button nine_slice border 3")
ok(mcmeta("assets/minecraft/textures/gui/sprites/widget/button_disabled.png")["border"] == 1,
   "button_disabled border 1")
ok(mcmeta("assets/minecraft/textures/gui/sprites/widget/text_field.png")["border"] == 1,
   "text_field border 1")
tab_meta = mcmeta("assets/minecraft/textures/gui/sprites/widget/tab.png")
ok(tab_meta["border"] == {"left": 2, "top": 2, "right": 2, "bottom": 0},
   "tab border 2/2/2/0")
for key in ["selectWorld.title", "selectWorld.select", "selectWorld.create",
            "selectWorld.edit", "selectWorld.delete", "selectWorld.recreate",
            "gui.back", "gui.cancel", "createWorld.tab.game.title",
            "createWorld.tab.world.title", "createWorld.tab.more.title",
            "selectWorld.gameMode.survival", "selectWorld.gameMode.hardcore",
            "selectWorld.gameMode.creative", "selectWorld.allowCommands",
            "selectWorld.mapType", "generator.minecraft.normal",
            "selectWorld.customizeType", "selectWorld.mapFeatures",
            "selectWorld.bonusItems", "selectWorld.gameRules",
            "selectWorld.experiments", "selectWorld.dataPacks",
            "selectWorld.deleteQuestion", "selectWorld.deleteWarning",
            "selectWorld.deleteButton", "options.on", "options.off",
            "gui.selectWorld.search", "selectWorld.seedInfo"]:
    ok(key in lang, f"lang {key}={lang[key]!r}")

print(f"ALL CHECKS PASSED ({checks} checks)")

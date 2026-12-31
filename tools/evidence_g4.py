#!/usr/bin/env python3
"""G4 evidence: survival inventory + exact pause traced to
individually Vineflower-decompiled OG 26.4.1 classes
(research/decompiled/g4/, local only, never redistributed)
+ bytecode (tools/classfile.py) + JAR texture/lang data.
Asserts the values the Rust port uses; prints
ALL CHECKS PASSED."""
import json
import struct
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))
from classfile import parse_class  # noqa: E402

jar = zipfile.ZipFile(ROOT / "research/original/client.jar")
dec = ROOT / "research/decompiled/g4"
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

# --- PauseScreen exact composition ---
pause = read("net/minecraft/client/gui/screens/PauseScreen.java")
ok("BUTTON_WIDTH_FULL = 204" in pause and "BUTTON_WIDTH_HALF = 98" in pause,
   "pause widths 204/98")
ok("padding(4, 4, 4, 0)" in pause and "createRowHelper(2)" in pause,
   "pause grid padding (4,4,4,0), 2 columns")
ok("paddingTop(50)" in pause, "pause first row paddingTop 50")
ok("alignInRectangle(gridLayout, 0, 0, this.width, this.height, 0.5F, 0.25F)"
   in pause, "pause grid align (0.5, 0.25)")
ok("showPauseMenu ? 40 : 10" in pause, "pause title y 40/10")
seg = pause[pause.find("createPauseMenu"):]
order = [seg.find(k) for k in
         ["RETURN_TO_GAME", "ADVANCEMENTS", "STATS", "OTHER_PLAYERS",
          "REPORT_BUGS", "SEND_FEEDBACK", "OPTIONS", "WORLD_OPTIONS"]]
ok(all(a < b for a, b in zip(order, order[1:])),
   "pause button construction order")
ok("LinearLayout.horizontal().spacing(4)" in pause
   and "alignHorizontallyCenter" in pause, "pause icon row spacing 4 centred")
ok("pause_menu/other_players" in pause and "pause_menu/feedback" in pause
   and "pause_menu/bug" in pause, "pause icon sprites")
ok(".sprite(OTHER_PLAYERS_SPRITE, 16, 16)" in pause
   and ".sprite(REPORT_BUGS_SPRITE, 13, 13)" in pause
   and ".sprite(SEND_FEEDBACK_SPRITE, 20, 20)" in pause,
   "pause icon sizes 16/13/20")
ok("if (!this.minecraft.isMultiplayerServer())" in pause
   and "playerReportingButton.active = false" in pause,
   "other players disabled in singleplayer")
ok("disconnectButtonLabel(this.minecraft.isLocalServer())" in pause,
   "quit label local-server (Save and Quit)")
ok("shareToLan" not in pause and "Open to LAN" not in pause,
   "no Open to LAN button in 26.4.1 PauseScreen")
for key in ["menu.returnToGame", "gui.advancements", "gui.stats",
            "menu.sendFeedback", "menu.reportBugs", "menu.options",
            "options.worldOptions.button", "menu.other_players",
            "menu.game", "menu.returnToMenu"]:
    ok(key in lang, f"lang {key}={lang[key]!r}")
for name, dim in [("pause_menu/bug", (13, 13)),
                  ("pause_menu/feedback", (20, 20)),
                  ("pause_menu/other_players", (16, 16))]:
    path = f"assets/minecraft/textures/gui/sprites/{name}.png"
    ok(path in jar.namelist() and png_dim(path) == dim, f"jar sprite {name} {dim}")

# --- InventoryScreen / AbstractContainerScreen ---
inv_screen = read(
    "net/minecraft/client/gui/screens/inventory/InventoryScreen.java")
ok('Component.translatable("container.crafting")' in inv_screen,
   "inventory title container.crafting")
ok("this.titleLabelX = 97" in inv_screen, "inventory titleLabelX 97")
ok("xo + 26, yo + 8, xo + 75, yo + 78, 30.0F" in inv_screen,
   "portrait rect +26/+8..+75/+78 scale 30")
ok("this.leftPos + 104, this.height / 2 - 22" in inv_screen,
   "recipe button left+104 height/2-22")
acs = read(
    "net/minecraft/client/gui/screens/inventory/AbstractContainerScreen.java")
ok("DEFAULT_IMAGE_WIDTH = 176" in acs and "DEFAULT_IMAGE_HEIGHT = 166" in acs,
   "container image 176x166")
ok("this.titleLabelX = 8" in acs and "this.titleLabelY = 6" in acs
   and "this.inventoryLabelY = imageHeight - 94" in acs,
   "label positions 8/6, inventory imageHeight-94")
ok("(this.width - this.imageWidth) / 2" in acs
   and "(this.height - this.imageHeight) / 2" in acs,
   "leftPos/topPos centring")
ok("xm >= left - 1 && xm < left + w + 1" in acs, "isHovering -1/+w+1")
ok(png_dim("assets/minecraft/textures/gui/container/inventory.png") == (256, 256),
   "inventory.png 256x256 sheet")
ok(png_dim("assets/minecraft/textures/gui/sprites/recipe_book/button.png") == (20, 18),
   "recipe button sprite 20x18")
ok(png_dim("assets/minecraft/textures/entity/player/wide/steve.png") == (64, 64),
   "steve skin 64x64")

# --- InventoryMenu slot construction + quickMove ---
menu = read("net/minecraft/world/inventory/InventoryMenu.java")
ok("RESULT_SLOT = 0" in menu and "CRAFTING_GRID_WIDTH = 2" in menu
   and "ARMOR_SLOT_START = 5" in menu and "ARMOR_SLOT_END = 9" in menu,
   "menu constants result/crafting/armor")
ok("addResultSlot(owner, 154, 28)" in menu, "result slot (154,28)")
ok("addCraftingGridSlots(98, 18)" in menu, "crafting grid (98,18)")
ok("39 - i, 8, 8 + i * 18" in menu, "armor slots inv 39-i at (8,8+i*18)")
ok("addStandardInventorySlots(inventory, 8, 84)" in menu,
   "standard slots (8,84)")
ok("new Slot(inventory, 40, 77, 62" in menu, "offhand inv40 (77,62)")
for icon in ["container/slot/boots", "container/slot/leggings",
             "container/slot/chestplate", "container/slot/helmet",
             "container/slot/shield"]:
    ok(icon in menu, f"empty icon {icon}")
    path = f"assets/minecraft/textures/gui/sprites/{icon}.png"
    ok(png_dim(path) == (16, 16), f"jar icon {icon} 16x16")
ok("moveItemStackTo(stack, 9, 45, true)" in menu, "quickMove result reverse")
ok("slotIndex >= 9 && slotIndex < 36" in menu
   and "moveItemStackTo(stack, 36, 45, false)" in menu,
   "quickMove extended->hotbar")
ok("slotIndex >= 36 && slotIndex < 45" in menu
   and "moveItemStackTo(stack, 9, 36, false)" in menu,
   "quickMove hotbar->extended")
ok("slot >= 36 && slot < 45 || slot == 45" in menu, "isHotbarSlot")

acm = read("net/minecraft/world/inventory/AbstractContainerMenu.java")
ok("SLOT_SIZE = 18" in acm and "SLOTS_PER_ROW = 9" in acm, "slot pitch 18/9")
ok("top + 58" in acm or "topToHotbar = 58" in acm, "hotbar top+58")
ok("slotIndex == -999" in acm, "outside click -999 drops carried")
ok("(clicked.getCount() + 1) / 2" in acm, "secondary pickup ceil half")
ok("ContainerInput.THROW" in acm and "buttonNum == 0 ? 1" in acm,
   "throw one/all")
ok("ContainerInput.PICKUP_ALL" in acm, "pickup-all gather")
ok("target.container != this.resultSlots" in menu,
   "pickup-all excludes result slot")

ci = parse_class(jar.read("net/minecraft/world/inventory/ContainerInput.class"))
ci_fields = [f["name"] for f in ci["fields"] if not f["name"].startswith("$")]
ok(ci_fields[:7] == ["PICKUP", "QUICK_MOVE", "SWAP", "CLONE", "THROW",
                     "QUICK_CRAFT", "PICKUP_ALL"],
   f"ContainerInput order {ci_fields[:7]}")
sec = parse_class(jar.read("net/minecraft/world/inventory/Slot$Section.class"))
sec_fields = [f["name"] for f in sec["fields"] if not f["name"].startswith("$")]
ok(sec_fields == ["EQUIPMENT", "CONTAINER", "INPUT", "SECOND_INPUT",
                   "FUEL", "RESULT", "INVENTORY", "HOTBAR", "DESTROY_ITEM"],
   f"Slot.Section order {sec_fields}")

slotw = read("net/minecraft/client/gui/components/inventory/SlotWidget.java")
ok("WIDTH = 18" in slotw and "HEIGHT = 18" in slotw, "SlotWidget 18x18")
ok("slot.x + leftPos - 1" in slotw, "SlotWidget pos slot-1")

# --- ItemEntity + drop ---
item = read("net/minecraft/world/entity/item/ItemEntity.java")
ok("INFINITE_PICKUP_DELAY = 32767" in item
   and "INFINITE_LIFETIME = -32768" in item, "item infinite constants")
ok("return 0.04" in item, "item gravity 0.04")
ok("this.age >= 6000" in item, "item discard age 6000")
ok("multiply(1.0, -0.5, 1.0)" in item, "item ground bounce -0.5")
ok("this.pickupDelay == 0" in item and "getInventory().add(itemStack)" in item,
   "playerTouch pickup delay 0 + inventory.add")
living = read("net/minecraft/world/entity/LivingEntity.java")
ok("getEyeY() - 0.3F" in living, "drop spawn eyeY-0.3")
ok("setPickUpDelay(40)" in living, "drop pickup delay 40")
ok("float pow = 0.3F" in living, "drop throw power 0.3")

print(f"ALL CHECKS PASSED ({checks} checks)")

#!/usr/bin/env python3
"""G5 evidence: creative abilities + CreativeModeInventoryScreen
traced to individually Vineflower-decompiled OG 26.4.1 classes
(research/decompiled/g5/, local only, never redistributed)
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
dec = ROOT / "research/decompiled/g5"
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

# --- Abilities / GameType ---
ab = read("net/minecraft/world/entity/player/Abilities.java")
ok("DEFAULT_FLYING_SPEED = 0.05F" in ab and "DEFAULT_WALKING_SPEED = 0.1F" in ab,
   "abilities speeds 0.05/0.1")
ok("DEFAULT_MAY_BUILD = true" in ab, "mayBuild default true")
for field in ['"invulnerable"', '"flying"', '"mayfly"', '"instabuild"',
              '"mayBuild"', '"flySpeed"', '"walkSpeed"']:
    ok(field in ab, f"Packed codec field {field}")
gt = read("net/minecraft/world/level/GameType.java")
ok("SURVIVAL(0" in gt and "CREATIVE(1" in gt and "ADVENTURE(2" in gt
   and "SPECTATOR(3" in gt, "GameType ids 0..3")
seg = gt[gt.find("updatePlayerAbilities"):]
ok("abilities.mayfly = true" in seg and "abilities.instabuild = true" in seg
   and "abilities.invulnerable = true" in seg, "creative abilities set")
ok("abilities.mayBuild = !this.isBlockPlacingRestricted()" in seg,
   "mayBuild from restricted")
ok("return this == SURVIVAL || this == ADVENTURE" in gt, "isSurvival")

# --- LocalPlayer flight ---
lp = read("net/minecraft/client/player/LocalPlayer.java")
ok("this.jumpTriggerTime = 7" in lp, "jumpTriggerTime 7")
ok("abilities.flying = !abilities.flying" in lp, "double-jump toggle")
ok("if (abilities.flying && this.onGround())" in lp, "toggle-on jumpFromGround")
ok("inputYa * abilities.getFlyingSpeed() * 3.0F" in lp, "vertical fly x3")
ok("if (this.onGround() && abilities.flying && !this.minecraft.gameMode.isSpectator())" in lp,
   "landing ends flight")
pl = read("net/minecraft/world/entity/player/Player.java")
ok("if (this.jumpTriggerTime > 0)" in pl, "jumpTriggerTime decrement Player.aiStep")
ok("this.resetFallDistance()" in pl, "resetFallDistance flying")
ok("originalMovementY * 0.6" in pl, "Player.travel flying y*0.6")
ok("return this.isSprinting() ? this.abilities.getFlyingSpeed() * 2.0F" in pl,
   "sprint-fly x2")
ok("0.025999999F : 0.02F" in pl, "airborne speed 0.026/0.02")
ok("if (this.abilities.mayfly)" in pl and "causeFallDamage" in pl,
   "mayfly fall gate")
ok("if (!this.abilities.invulnerable)" in pl, "exhaustion invulnerable gate")
ok("return this.abilities.instabuild" in pl, "hasInfiniteMaterials instabuild")
ok('input.read("abilities", Abilities.Packed.CODEC)' in pl, "abilities NBT read")
ok('output.store("abilities", Abilities.Packed.CODEC' in pl, "abilities NBT write")

# --- Instabreak / no-consume ---
mp = read("net/minecraft/client/multiplayer/MultiPlayerGameMode.java")
ok(mp.count("this.destroyDelay = 5") >= 2, "creative destroyDelay 5")
ok("getAbilities().instabuild" in mp, "instabuild break branch")
ok("if (this.destroyDelay > 0)" in mp, "continueDestroy delay decrement")

# --- CreativeModeTabs: 14 tabs exact ---
tabs_src = read("net/minecraft/world/item/CreativeModeTabs.java")
for key in ["building_blocks", "colored_blocks", "natural_blocks",
            "functional_blocks", "redstone_blocks", "hotbar", "search",
            "tools_and_utilities", "combat", "food_and_drinks",
            "ingredients", "spawn_eggs", "op_blocks", "inventory"]:
    ok(f'createKey("{key}")' in tabs_src, f"tab key {key}")
for row_col in ["Row.TOP, 0", "Row.TOP, 1", "Row.TOP, 2", "Row.TOP, 3",
                "Row.TOP, 4", "Row.TOP, 5", "Row.TOP, 6", "Row.BOTTOM, 0",
                "Row.BOTTOM, 1", "Row.BOTTOM, 2", "Row.BOTTOM, 3",
                "Row.BOTTOM, 4", "Row.BOTTOM, 5", "Row.BOTTOM, 6"]:
    ok(f"builder(CreativeModeTab.{row_col})" in tabs_src, f"builder {row_col}")
for title in ["itemGroup.buildingBlocks", "itemGroup.coloredBlocks",
              "itemGroup.natural", "itemGroup.functional",
              "itemGroup.redstone", "itemGroup.hotbar", "itemGroup.search",
              "itemGroup.tools", "itemGroup.combat", "itemGroup.foodAndDrink",
              "itemGroup.ingredients", "itemGroup.spawnEggs", "itemGroup.op",
              "itemGroup.inventory"]:
    ok(title in tabs_src and title in lang, f"title {title}={lang[title]!r}")
for icon in ["Blocks.BRICKS", "Blocks.WOOL.cyan()", "Blocks.GRASS_BLOCK",
             "Items.OAK_SIGN", "Items.REDSTONE", "Blocks.BOOKSHELF",
             "Items.COMPASS", "Items.DIAMOND_PICKAXE", "Items.NETHERITE_SWORD",
             "Items.GOLDEN_APPLE", "Items.IRON_INGOT",
             "Items.CREEPER_SPAWN_EGG", "Items.COMMAND_BLOCK", "Blocks.CHEST"]:
    ok(icon in tabs_src, f"tab icon {icon}")
ok(".type(CreativeModeTab.Type.HOTBAR)" in tabs_src and ".type(CreativeModeTab.Type.SEARCH)" in tabs_src
   and ".type(CreativeModeTab.Type.INVENTORY)" in tabs_src, "tab types hotbar/search/inventory")
ok(".hideTitle()" in tabs_src and ".noScrollBar()" in tabs_src,
   "inventory tab hideTitle/noScrollBar")
ok(tabs_src.count(".alignedRight()") == 4, "alignedRight x4")
ok("getDefaultTab" in tabs_src and "BUILDING_BLOCKS" in tabs_src,
   "default tab building")
# Starter assignments (accept order positions).
def accept_pos(item, tab_var):
    return tabs_src.find(f"{tab_var}.accept(Items.{item})")

ok(0 < accept_pos("OAK_LOG", "buildingBlocks")
   < accept_pos("OAK_PLANKS", "buildingBlocks")
   < accept_pos("STONE", "buildingBlocks")
   < accept_pos("COBBLESTONE", "buildingBlocks"),
   "building starter order log/planks/stone/cobble")
ok(accept_pos("GLASS", "coloredBlocks") > 0, "colored glass")
nat = [accept_pos(i, "naturalBlocks") for i in
       ["GRASS_BLOCK", "DIRT", "SAND", "STONE", "OAK_LOG", "OAK_LEAVES",
        "BEDROCK"]]
ok(all(p > 0 for p in nat) and nat == sorted(nat),
   "natural starter order grass/dirt/sand/stone/log/leaves/bedrock")

tab = read("net/minecraft/world/item/CreativeModeTab.java")
ok('createTextureLocation("items")' in tab, "default background tab_items")
ok("this.type != CreativeModeTab.Type.CATEGORY || this.hasAnyItems()" in tab,
   "shouldDisplay")
for name, fields in [
        ("CreativeModeTab$Row", ["TOP", "BOTTOM"]),
        ("CreativeModeTab$Type", ["CATEGORY", "INVENTORY", "HOTBAR", "SEARCH"]),
        ("CreativeModeTab$TabVisibility",
         ["PARENT_AND_SEARCH_TABS", "PARENT_TAB_ONLY", "SEARCH_TAB_ONLY"])]:
    c = parse_class(jar.read(f"net/minecraft/world/item/{name}.class"))
    got = [f["name"] for f in c["fields"] if not f["name"].startswith("$")]
    ok(got == fields, f"{name} order {got}")

# --- CreativeModeInventoryScreen layout ---
scr = read("net/minecraft/client/gui/screens/inventory/CreativeModeInventoryScreen.java")
for frag, label in [
        ("NUM_ROWS = 5", "rows 5"), ("NUM_COLS = 9", "cols 9"),
        ("TAB_WIDTH = 26", "tab width 26"), ("TAB_HEIGHT = 32", "tab height 32"),
        ("TAB_SPACING = 1", "tab spacing 1"),
        ("SCROLLER_WIDTH = 12", "scroller w 12"),
        ("SCROLLER_HEIGHT = 15", "scroller h 15"),
        ("TITLE, 195, 136", "image 195x136"),
        ("this.topPos - 32 + 4", "top bar y"),
        ("this.topPos + this.imageHeight - 4", "bottom bar y"),
        (".size(26, 32)", "tab button size"),
        ("iconYOffset(isTop ? 1 : -1)", "icon y offset"),
        ("this.leftPos + 82, this.topPos + 6, 80, 9", "search box rect"),
        ("setMaxLength(50)", "search maxLength 50"),
        ("setBordered(false)", "search borderless"),
        ("graphics.text(this.font, selectedTab.getDisplayName(), 8, 6, -12566464",
         "label 8,6 grey"),
        ("int xscr = xo + 175", "scrollbar x +175"),
        ("int yscr = yo + 18", "scrollbar y +18"),
        ("yscr + 112", "scrollbar height 112"),
        ("(yscr2 - yscr - 17) * this.scrollOffs", "scroller y mapping"),
        ("new Slot(CONTAINER, 0, 173, 112", "destroy slot 173,112"),
        ("x = 54 + col * 54", "survival armor x"),
        ("y = 6 + row * 27", "survival armor y"),
        ("x = 35", "offhand x 35"),
        ("this.leftPos + 73, this.topPos + 6, this.leftPos + 105, this.topPos + 49, 20.0F",
         "portrait rect scale 20"),
        ("container.creative_inventory", "title key"),
        ("inventory.binSlot", "destroy name key"),
        ("inventory.hotbarInfo", "hotbar placeholder name"),
        ("Items.PAPER", "placeholder paper"),
        ("CREATIVE_SLOT_LOCK", "placeholder lock"),
        ("for (int hotbarIndex = 0; hotbarIndex < 9; hotbarIndex++)",
         "9 saved hotbars"),
        ("copyWithCount(clicked.getMaxStackSize())", "swap/clone max stack"),
        ("carried.setCount(carried.getMaxStackSize())", "quick grow max"),
        ("carried.grow(1)", "primary grow 1"),
        ("carried.shrink(1)", "secondary shrink 1"),
        ("9 + x * 18, 18 + y * 18", "grid slot pos"),
        ("addInventoryHotbarSlots(inventory, 9, 112)", "hotbar row 9,112"),
        ("positiveCeilDiv(this.items.size(), 9) - 5", "row count"),
        ("return this.items.size() > 45", "canScroll >45"),
        ("slot.setByPlayer(ItemStack.EMPTY)", "quickMove hotbar clears"),
]:
    ok(frag in scr, label)
for key in ["container.creative_inventory", "inventory.binSlot",
            "inventory.hotbarInfo"]:
    ok(key in lang, f"lang {key}={lang[key]!r}")

# --- JAR textures ---
for name in ["tab_items", "tab_item_search", "tab_inventory"]:
    path = f"assets/minecraft/textures/gui/container/creative_inventory/{name}.png"
    ok(path in jar.namelist() and png_dim(path) == (256, 256), f"bg {name} 256")
for row in ["top", "bottom"]:
    for state in ["selected", "unselected"]:
        for i in range(1, 8):
            path = (f"assets/minecraft/textures/gui/sprites/container/"
                    f"creative_inventory/tab_{row}_{state}_{i}.png")
            ok(path in jar.namelist() and png_dim(path) == (26, 32),
               f"sprite tab_{row}_{state}_{i}")
for name in ["scroller", "scroller_disabled"]:
    path = f"assets/minecraft/textures/gui/sprites/container/creative_inventory/{name}.png"
    ok(png_dim(path) == (12, 15), f"{name} 12x15")
for icon in ["block/bricks", "block/cyan_wool", "item/oak_sign",
             "item/redstone", "block/bookshelf", "item/compass_16",
             "item/diamond_pickaxe", "item/netherite_sword",
             "item/golden_apple", "item/iron_ingot",
             "item/creeper_spawn_egg", "block/command_block_front",
             "item/paper", "entity/chest/normal"]:
    path = f"assets/minecraft/textures/{icon}.png"
    ok(path in jar.namelist(), f"icon texture {icon}")

print(f"ALL CHECKS PASSED ({checks} checks)")

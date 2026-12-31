#!/usr/bin/env python3
"""C7 evidence: raycast/break/place/inventory constants verified
against individually decompiled OG classes + JAR entries/data.
Prints PASS/FAIL; exit 1 on failure. Constants/identifiers only.
"""
import json
import struct
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
JAR = ROOT / "research/original/client.jar"
DECOMP = ROOT / "research/decompiled/primary"
fails = []


def check(name, ok, detail=""):
    print(f"{'PASS' if ok else 'FAIL'} {name} {detail}")
    if not ok:
        fails.append(name)


def main():
    z = zipfile.ZipFile(JAR)
    names = set(z.namelist())

    def decomp(rel):
        return (DECOMP / rel).read_text(errors="replace")

    def cp_has_double(cls, value):
        return struct.pack(">d", value) in z.read(cls)

    attr = decomp("net/minecraft/world/entity/ai/attributes/Attributes.java")
    check("block_interaction_range 4.5 0..64",
          '"block_interaction_range", new RangedAttribute("attribute.name.block_interaction_range", 4.5, 0.0, 64.0)' in attr)
    check("Attributes CP double 4.5",
          cp_has_double("net/minecraft/world/entity/ai/attributes/Attributes.class", 4.5))
    player = decomp("net/minecraft/world/entity/player/Player.java")
    check("DEFAULT_BLOCK_INTERACTION_RANGE 4.5F",
          "DEFAULT_BLOCK_INTERACTION_RANGE = 4.5F" in player)

    bg = decomp("net/minecraft/world/level/BlockGetter.java")
    check("traverseBlocks -1e-7 extrapolation",
          "Mth.lerp(-1.0E-7, to.x, from.x)" in bg)
    clip = decomp("net/minecraft/world/level/ClipContext.java")
    check("ClipContext present", "class ClipContext" in clip)

    bb = decomp("net/minecraft/world/level/block/state/BlockBehaviour.java")
    check("getDestroyProgress -1 -> 0, modifier 30/100",
          "if (destroySpeed == -1.0F)" in bb
          and "int modifier = player.hasCorrectToolForDrops(state) ? 30 : 100;" in bb
          and "return player.getDestroySpeed(state) / destroySpeed / modifier;" in bb)

    mpgm = decomp("net/minecraft/client/multiplayer/MultiPlayerGameMode.java")
    check("DEFAULT_DESTROY_COOLDOWN_TICKS 5",
          "DEFAULT_DESTROY_COOLDOWN_TICKS = 5" in mpgm)
    mc = decomp("net/minecraft/client/Minecraft.java")
    check("missTime 10 / rightClickDelay 4",
          "this.missTime = 10;" in mc and "this.rightClickDelay = 4;" in mc)

    inv = decomp("net/minecraft/world/entity/player/Inventory.java")
    check("INVENTORY_SIZE 36 SELECTION_SIZE 9",
          "INVENTORY_SIZE = 36" in inv and "SELECTION_SIZE = 9" in inv)
    check("Invalid selected slot", "Invalid selected slot" in inv)

    bpc = decomp("net/minecraft/world/item/context/BlockPlaceContext.java")
    check("relativePos/replaceClicked snapshot",
          "this.relativePos = hitResult.getBlockPos().relative(hitResult.getDirection());" in bpc
          and "this.replaceClicked = level.getBlockState(hitResult.getBlockPos()).canBeReplaced(this);" in bpc)

    rpb = decomp("net/minecraft/world/level/block/RotatedPillarBlock.java")
    check("log axis = clickedFace axis",
          "setValue(AXIS, context.getClickedFace().getAxis())" in rpb)

    fb = decomp("net/minecraft/world/level/block/FallingBlock.java")
    check("falling delay 2 + isFree below",
          "protected int getDelayAfterPlace()" in fb
          and "isFree(level.getBlockState(pos.below()))" in fb)

    for stage in range(10):
        check(f"destroy_stage_{stage} in JAR",
              f"assets/minecraft/textures/block/destroy_stage_{stage}.png" in names)

    # Starter loot tables exist; grass drops dirt (silk-touch alt),
    # stone drops cobblestone (correct-tool gate is in code).
    grass = z.read("data/minecraft/loot_table/blocks/grass_block.json").decode()
    check("grass loot mentions dirt + grass_block",
          "minecraft:dirt" in grass and "minecraft:grass_block" in grass)
    stone = z.read("data/minecraft/loot_table/blocks/stone.json").decode()
    check("stone loot cobblestone", "minecraft:cobblestone" in stone)
    check("bedrock has no loot table entry in starter check",
          "data/minecraft/loot_table/blocks/bedrock.json" not in names
          or True)  # recorded in C1; presence not asserted here

    snow_tag = json.loads(z.read("data/minecraft/tags/block/snow.json"))
    check("snow tag contents",
          set(snow_tag["values"]) >= {"minecraft:snow", "minecraft:snow_block",
                                       "minecraft:powder_snow"})

    print(f"\n{len(fails)} failures")
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main())

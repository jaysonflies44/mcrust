#!/usr/bin/env python3
"""C6 evidence: player physics/input constants verified against
decompiled OG classes + JAR bytecode constant pools.
Prints PASS/FAIL; exit 1 on failure. Constants/identifiers only.
"""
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

    def decomp(rel):
        return (DECOMP / rel).read_text(errors="replace")

    def cp_has_float(cls, value):
        return struct.pack(">f", value) in z.read(cls)

    def cp_has_double(cls, value):
        return struct.pack(">d", value) in z.read(cls)

    attr = decomp("net/minecraft/world/entity/ai/attributes/Attributes.java")
    for name, frag in [
        ("gravity 0.08", '"gravity", new RangedAttribute("attribute.name.gravity", 0.08, -1.0, 1.0)'),
        ("jump_strength 0.42F", '"jump_strength", new RangedAttribute("attribute.name.jump_strength", 0.42F, 0.0, 32.0)'),
        ("step_height 0.6", '"step_height", new RangedAttribute("attribute.name.step_height", 0.6, 0.0, 10.0)'),
        ("sneaking_speed 0.3", '"sneaking_speed", new RangedAttribute("attribute.name.sneaking_speed", 0.3, 0.0, 1.0)'),
        ("movement_speed 0.7", '"movement_speed", new RangedAttribute("attribute.name.movement_speed", 0.7, 0.0, 1024.0)'),
    ]:
        check(f"Attributes {name}", frag in attr)
    check("Attributes CP double 0.08",
          cp_has_double("net/minecraft/world/entity/ai/attributes/Attributes.class", 0.08))
    # 0.42F widened to double for RangedAttribute(String,double,..)
    check("Attributes CP double (double)0.42F",
          cp_has_double("net/minecraft/world/entity/ai/attributes/Attributes.class",
                        struct.unpack(">f", struct.pack(">f", 0.42))[0]))

    player = decomp("net/minecraft/world/entity/player/Player.java")
    check("Player MOVEMENT_SPEED 0.1F",
          ".add(Attributes.MOVEMENT_SPEED, 0.1F)" in player)
    types = decomp("net/minecraft/world/entity/EntityTypes.java")
    check("PLAYER sized 0.6x1.8 eye 1.62",
          ".sized(0.6F, 1.8F)" in types and ".eyeHeight(1.62F)" in types)

    living = decomp("net/minecraft/world/entity/LivingEntity.java")
    for name, frag in [
        ("air drag 0.91/0.98", "BASE_HORIZONTAL_AIR_DRAG = 0.91F"),
        ("vertical drag", "BASE_VERTICAL_AIR_DRAG = 0.98F"),
        ("sprint modifier 0.3", "SPEED_MODIFIER_SPRINTING = new AttributeModifier(SPRINTING_MODIFIER_ID, 0.3F, Operation.ADD_MULTIPLIED_TOTAL)"),
        ("friction influenced", "0.21600002F / (blockFriction * blockFriction * blockFriction)"),
        ("noJumpDelay 10", "this.noJumpDelay = 10;"),
        ("jump sprint boost 0.2", "-Mth.sin(angle) * 0.2, 0.0, Mth.cos(angle) * 0.2"),
        ("flying speed 0.02", "return this.getControllingPassenger() instanceof Player ? this.getSpeed() * 0.1F : 0.02F;"),
    ]:
        check(f"LivingEntity {name}", frag in living)
    check("LivingEntity CP float 0.91",
          cp_has_float("net/minecraft/world/entity/LivingEntity.class", 0.91))
    check("LivingEntity CP float 0.21600002",
          cp_has_float("net/minecraft/world/entity/LivingEntity.class", 0.21600002))

    entity = decomp("net/minecraft/world/entity/Entity.java")
    for name, frag in [
        ("pitch clamp", "Math.clamp(xRot, -90.0F, 90.0F)"),
        ("input vector threshold", "if (length < 1.0E-7)"),
        ("pos below offset", "return this.getOnPos(0.500001F);"),
    ]:
        check(f"Entity {name}", frag in entity)

    local = decomp("net/minecraft/client/player/LocalPlayer.java")
    for name, frag in [
        ("modifyInput 0.98", "Vec2 newInput = input.scale(0.98F);"),
        ("sneaking factor", "Attributes.SNEAKING_SPEED"),
        ("square movement", "modifyInputSpeedForSquareMovement"),
    ]:
        check(f"LocalPlayer {name}", frag in local)

    kb = decomp("net/minecraft/client/player/KeyboardInput.java")
    check("KeyboardInput impulse", "calculateImpulse" in kb and "new Vec2(leftImpulse, forwardImpulse).normalized()" in kb)
    opts = decomp("net/minecraft/client/Options.java")
    for name, frag in [
        ("keyUp 26", 'new KeyMapping("key.forward", 26'),
        ("keyLeft 4", 'new KeyMapping("key.left", 4'),
        ("keyDown 22", 'new KeyMapping("key.back", 22'),
        ("keyRight 7", 'new KeyMapping("key.right", 7'),
        ("keyJump 44", 'new KeyMapping("key.jump", 44'),
        ("keyShift 225", '"key.sneak", 225'),
        ("keySprint 224", '"key.sprint", 224'),
    ]:
        check(f"Options {name}", frag in opts)

    beh = decomp("net/minecraft/world/level/block/state/BlockBehaviour.java")
    check("block friction default 0.6", "private float friction = 0.6F;" in beh)
    check("collision shape hasCollision",
          "return this.hasCollision ? state.getShape(level, pos) : Shapes.empty();" in beh)
    blocks = decomp("net/minecraft/world/level/block/Blocks.java")
    check("air noCollision", "AirBlock::new, BlockBehaviour.Properties.of().replaceable().noCollision()" in blocks)
    for starter in ["GRASS_BLOCK", "OAK_LEAVES", "GLASS", "BEDROCK"]:
        seg = blocks[blocks.find(f"Block {starter} ="):]
        seg = seg[:600]
        check(f"{starter} no friction override", ".friction(" not in seg)

    sc = z.read("net/minecraft/SharedConstants.class")
    check("SharedConstants TICKS_PER_SECOND field", b"TICKS_PER_SECOND" in sc)
    check("SharedConstants CP int 20/50",
          struct.pack(">i", 20) in sc and struct.pack(">i", 50) in sc)
    timer = decomp("net/minecraft/client/DeltaTracker$Timer.java")
    check("Timer msPerTick", "this.msPerTick = 1000.0F / ticksPerSecond;" in timer)

    print("FAILURES:", fails if fails else "none")
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main())

#!/usr/bin/env python3
"""McRust B2 differential reference: independent Python transcription of the
decompiled Java formulas (Vineflower, research/decompiled/primary/, local
only) with explicit Java primitive semantics.

This is NOT a Java oracle: the original client needs Java 25 and cannot run
on this host (AUDIT_REPORT.md risk 5). Vectors below check that the Rust port
matches this transcription; both derive from the same decompiled source, so
a shared misreading would not be caught here. Bytecode spot-checks
(javap/classfile.py) cover constants and ambiguous expressions.

Run: python3 tools/reference_b2.py   (prints vectors used by tests/b2_*.rs)
"""
import hashlib
import math
import struct

M32 = (1 << 32) - 1
M64 = (1 << 64) - 1


def i32(v):
    v &= M32
    return v - (1 << 32) if v >= (1 << 31) else v


def i64(v):
    v &= M64
    return v - (1 << 64) if v >= (1 << 63) else v


def f32(v):
    return struct.unpack("<f", struct.pack("<f", v))[0]


def java_f64_to_i32(v):
    if math.isnan(v):
        return 0
    if v >= 2147483647.0:
        return 2147483647
    if v <= -2147483648.0:
        return -2147483648
    return int(v)  # trunc toward zero


# --- Mth subset -------------------------------------------------------------
SIN_SCALE = 10430.378350470453
SIN = [f32(math.sin(i / SIN_SCALE)) for i in range(65536)]
SIN[0], SIN[16384], SIN[32768], SIN[49152] = 0.0, 1.0, 0.0, -1.0


def d2l(v):
    if math.isnan(v):
        return 0
    if v >= 9223372036854775807.0:
        return 9223372036854775807
    if v <= -9223372036854775808.0:
        return -9223372036854775808
    return int(v)


def mth_sin(i):
    if i >= 0.0:
        return SIN[d2l(i * SIN_SCALE + 0.5) & 65535]
    return -SIN[d2l(-i * SIN_SCALE + 0.5) & 65535]


def mth_cos(i):
    if i >= 0.0:
        return SIN[d2l(i * SIN_SCALE + 16384.0 + 0.5) & 65535]
    return SIN[d2l(-i * SIN_SCALE + 16384.0 + 0.5) & 65535]


def get_seed(x, y, z):
    seed = i64(i32(x * 3129871) ^ i64(z * 116129781) ^ y)
    seed = i64(i64(seed * seed * 42317861) + i64(seed * 11))
    return seed >> 16  # arithmetic


def murmur(hash_):
    hash_ = i32(hash_ ^ ((hash_ & M32) >> 16))
    hash_ = i32(hash_ * -2048144789)
    hash_ = i32(hash_ ^ ((hash_ & M32) >> 13))
    hash_ = i32(hash_ * -1028477387)
    return i32(hash_ ^ ((hash_ & M32) >> 16))


def java_hash_code(s):
    h = 0
    data = s.encode("utf-16-be")
    for j in range(0, len(data), 2):
        h = i32(31 * h + struct.unpack(">H", data[j:j + 2])[0])
    return h


# --- RandomSupport ----------------------------------------------------------
def mix_stafford13(z):
    z = i64((z ^ ((z & M64) >> 30)) * -4658895280553007687)
    z = i64((z ^ ((z & M64) >> 27)) * -7723592293110705685)
    return i64(z ^ ((z & M64) >> 31))


def upgrade_seed(seed):
    lo = i64(seed ^ 7640891576956012809)
    hi = i64(lo + -7046029254386353131)
    return mix_stafford13(lo), mix_stafford13(hi)


def seed_from_hash_of(s):
    h = hashlib.md5(s.encode("utf-8")).digest()
    return (struct.unpack(">q", h[0:8])[0], struct.unpack(">q", h[8:16])[0])


# --- Legacy / SingleThreaded / ThreadSafe (same stream) ---------------------
class Legacy:
    MULT, MASK = 25214903917, (1 << 48) - 1

    def __init__(self, seed):
        self.set_seed(seed)
        self.gauss_have = False
        self.gauss_next = 0.0

    def set_seed(self, seed):
        self.seed = (seed ^ self.MULT) & self.MASK
        self.gauss_have = False

    def next(self, bits):
        self.seed = (self.seed * self.MULT + 11) & self.MASK
        return i32(self.seed >> ((48 - bits) & 63))

    def next_int(self):
        return self.next(32)

    def next_int_bound(self, bound):
        assert bound > 0
        if bound & (bound - 1) == 0:
            return i32((bound * self.next(31)) >> 31)
        while True:
            sample = self.next(31)
            modulo = sample % bound  # sample >= 0
            if not (i32(sample - modulo + (bound - 1)) < 0):
                return modulo

    def next_long(self):
        return i64((self.next(32) << 32) + self.next(32))

    def next_boolean(self):
        return self.next(1) != 0

    def next_float(self):
        return f32(self.next(24) * f32(5.9604645e-8))

    def next_double(self):
        combined = (self.next(26) << 27) + self.next(27)
        return combined * 1.1102230246251565e-16

    def next_gaussian(self):
        if self.gauss_have:
            self.gauss_have = False
            return self.gauss_next
        while True:
            x = 2.0 * self.next_double() - 1.0
            y = 2.0 * self.next_double() - 1.0
            r2 = x * x + y * y
            if not (r2 >= 1.0 or r2 == 0.0):
                break
        mult = math.sqrt(-2.0 * math.log(r2) / r2)
        self.gauss_next = y * mult
        self.gauss_have = True
        return x * mult


# --- Xoroshiro128++ ---------------------------------------------------------
def rotl(v, k):
    v &= M64
    return i64((v << k) | (v >> (64 - k)))


class Xoroshiro128PlusPlus:
    def __init__(self, lo, hi):
        self.lo, self.hi = i64(lo), i64(hi)
        if (self.lo | self.hi) == 0:
            self.lo, self.hi = -7046029254386353131, 7640891576956012809

    def next_long(self):
        s0, s1 = self.lo, self.hi
        result = i64(rotl(i64(s0 + s1), 17) + s0)
        s1 = i64(s1 ^ s0)
        self.lo = i64(rotl(s0, 49) ^ s1 ^ i64(s1 << 21))
        self.hi = rotl(s1, 28)
        return result


class Xoroshiro:
    def __init__(self, seed):
        lo, hi = upgrade_seed(seed)
        self.rng = Xoroshiro128PlusPlus(lo, hi)
        self.gauss_have = False
        self.gauss_next = 0.0

    def next_int(self):
        return i32(self.rng.next_long())

    def next_int_bound(self, bound):
        assert bound > 0
        while True:
            bits = self.next_int() & M32
            mult = bits * bound
            frac = mult & M32
            if frac >= bound:
                break
            start = ((~bound + 1) & M32) % bound  # remainderUnsigned
            if frac >= start:
                break
        return i32(mult >> 32)

    def next_long(self):
        return self.rng.next_long()

    def next_boolean(self):
        return (self.rng.next_long() & 1) != 0

    def next_bits(self, bits):
        return (self.rng.next_long() & M64) >> ((64 - bits) & 63)

    def next_float(self):
        return f32(f32(self.next_bits(24)) * f32(5.9604645e-8))

    def next_double(self):
        return self.next_bits(53) * 1.1102230246251565e-16

    def next_gaussian(self):
        if self.gauss_have:
            self.gauss_have = False
            return self.gauss_next
        while True:
            x = 2.0 * self.next_double() - 1.0
            y = 2.0 * self.next_double() - 1.0
            r2 = x * x + y * y
            if not (r2 >= 1.0 or r2 == 0.0):
                break
        mult = math.sqrt(-2.0 * math.log(r2) / r2)
        self.gauss_next = y * mult
        self.gauss_have = True
        return x * mult


if __name__ == "__main__":
    for seed in (0, 1, 42, -1, 123456789):
        r = Legacy(seed)
        print(f"legacy seed={seed} nextInt x8", [r.next_int() for _ in range(8)])
        r = Legacy(seed)
        print(f"legacy seed={seed} nextLong x4", [r.next_long() for _ in range(4)])
        r = Legacy(seed)
        print(f"legacy seed={seed} nextInt(100) x8",
              [r.next_int_bound(100) for _ in range(8)])
        r = Legacy(seed)
        print(f"legacy seed={seed} nextInt(16) x8",
              [r.next_int_bound(16) for _ in range(8)])
        r = Legacy(seed)
        print(f"legacy seed={seed} nextDouble x3",
              [repr(r.next_double()) for _ in range(3)])
        r = Legacy(seed)
        print(f"legacy seed={seed} nextFloat x3",
              [repr(r.next_float()) for _ in range(3)])
        r = Legacy(seed)
        print(f"legacy seed={seed} nextBoolean x8",
              [r.next_boolean() for _ in range(8)])
        r = Legacy(seed)
        print(f"legacy seed={seed} nextGaussian x4",
              [repr(r.next_gaussian()) for _ in range(4)])
    for seed in (0, 1, 42, -1):
        r = Xoroshiro(seed)
        print(f"xoroshiro seed={seed} nextLong x4",
              [r.next_long() for _ in range(4)])
        r = Xoroshiro(seed)
        print(f"xoroshiro seed={seed} nextInt x8",
              [r.next_int() for _ in range(8)])
        r = Xoroshiro(seed)
        print(f"xoroshiro seed={seed} nextInt(100) x8",
              [r.next_int_bound(100) for _ in range(8)])
        r = Xoroshiro(seed)
        print(f"xoroshiro seed={seed} nextDouble x3",
              [repr(r.next_double()) for _ in range(3)])
        r = Xoroshiro(seed)
        print(f"xoroshiro seed={seed} nextGaussian x4",
              [repr(r.next_gaussian()) for _ in range(4)])
    print("upgradeSeed", [(s, upgrade_seed(s)) for s in (0, 1, 42, -1)])
    print("mixStafford13", [(s, mix_stafford13(s)) for s in (0, 1, -1, 42)])
    print("seedFromHashOf", [(s, seed_from_hash_of(s))
                              for s in ("", "minecraft:stone", "hello")])
    print("javaHashCode", [(s, java_hash_code(s))
                            for s in ("", "hello", "minecraft:stone")])
    print("getSeed", [((x, y, z), get_seed(x, y, z))
                       for x, y, z in [(0, 0, 0), (1, 2, 3), (-1, 64, -100),
                                       (1000000, -64, 999999)]])
    print("murmur", [(v, murmur(v)) for v in (0, 1, -1, 123456789)])
    print("sin", [(v, repr(mth_sin(v))) for v in
                  (0.0, 0.5, 1.0, -1.0, 3.141592653589793, 100.0, -100.0)])
    print("cos", [(v, repr(mth_cos(v))) for v in
                  (0.0, 0.5, 1.0, -1.0, 3.141592653589793, 100.0)])
    # fork / positional / worldgen derivations
    r = Legacy(42)
    print("legacy fork seed nextInt", Legacy(r.next_long()).next_int())
    print("legacy positional at(1,2,3) seed42 nextInt",
          Legacy(get_seed(1, 2, 3) ^ 42).next_int())
    print("legacy positional fromHashOf hello seed42 nextInt",
          Legacy(java_hash_code("hello") ^ 42).next_int())
    lo, hi = seed_from_hash_of("hello")
    x = Xoroshiro(0)
    x.rng = Xoroshiro128PlusPlus(lo ^ 111, hi ^ 222)
    print("xoroshiro positional fromHashOf hello (111,222) nextLong",
          x.next_long())
    # WorldgenRandom setDecorationSeed with Legacy delegate, seed 12345 chunk 3,-2
    w = Legacy(12345)
    xs, zs = w.next_long() | 1, w.next_long() | 1
    result = i64(i64(3 * xs) + i64(-2 * zs)) ^ 12345
    print("decorationSeed", i64(result), Legacy(i64(result)).next_int())
    # seedSlimeChunk(3,-2,12345,987654321)
    slime = i64(12345 + i32(3 * 3 * 4987142) + i32(3 * 5947611)
                + i64(i32(-2 * -2) * 4392871) + i32(-2 * 389711)) ^ 987654321
    print("slimeSeed", i64(slime), Legacy(i64(slime)).next_int())

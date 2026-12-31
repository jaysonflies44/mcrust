# Milestone A Audit Report — McRust

Generated 2026-12-30 by `tools/run_audit.py`. Scope: master prompt Phase 0
(subphases 0.1–0.10) only. No game code was written; nothing is playable.
No mass decompilation was performed — Milestone A is a bytecode/class-file
inventory of every class, plus a named decompiler sample (below).

## 0.1 Artifact identification — COMPLETE

| Fact | Value | Evidence |
|---|---|---|
| Supplied file | `client_16_gel3.jar` → preserved untouched at `research/original/client.jar` | local copy, hash re-verified |
| Size | 42,629,497 bytes | recomputed |
| SHA-256 | `32a48281531d930e37901a7dda4bfa945f4ad92cbd3bd00308bfcc63a52809a1` | recomputed; matches master prompt |
| SHA-1 | `c51ee711a01fe08367403248f57ab6be85b372ac` | recomputed |
| Entries | 35,199 | recomputed |
| Classes | 11,761 | recomputed |
| Class packages | 573 | recomputed |
| version.json id/name | 26.4.1 / 26.4.1 | read from JAR |
| world_version / protocol | 5141 / 779 | read from JAR |
| Pack versions | resource 104.0, data 129.0 | read from JAR |
| Java | 25 (java-runtime-epsilon) | read from JAR |
| Build time | 2026-12-17T14:34:37+00:00 | read from JAR |
| Stable / series | True / main | read from JAR |

Classification: **client JAR**. Evidence: `net/minecraft/client/main/Main.class`
exists, 11,995 `assets/` entries are bundled, and official Mojang
version metadata for 26.4.1 lists this exact artifact as the client download.

Official verification (browser-fetched 2026-12-30 from Mojang piston-meta
version metadata for 26.4.1): `downloads.client` size 42,629,497 and
SHA-1 `c51ee711a01fe08367403248f57ab6be85b372ac` — exact match with the supplied file. The same metadata
gives asset index id `36` (SHA-1 `0ce67b61b37acccf33b9851b92095c2b8343f9a9`,
index size 626,816, total asset size 485,393,412), `javaVersion`
java-runtime-epsilon major 25, `mainClass` `net.minecraft.client.main.Main`,
releaseTime 2026-12-17T14:36:40+00:00, type `release`.

Discrepancy recorded, not hidden: the JAR's `META-INF/MANIFEST.MF` declares
`Main-Class: net.minecraft.client.Main`, but that class does **not** exist in
the JAR; the real entry point per official metadata and JAR contents is
`net.minecraft.client.main.Main`. The manifest value must not be trusted for
startup porting.

The preserved JAR is proprietary: local research only, never in source zips
or public repositories (master prompt §4).

## 0.2 Java runtime / external dependencies — PARTIALLY_COMPLETE

- Class-file major version is 69 (Java 25) for the classes inventoried;
  see CLASS_INVENTORY.md for the full distribution.
- 1,650 distinct referenced classes are NOT in the JAR
  (79,130 reference occurrences): JDK plus libraries.
  Top prefixes are in DEPENDENCY_MAP.md. These are external dependencies,
  never pretend they are contained in the client JAR.
- Official version metadata lists libraries hosted at
  libraries.minecraft.net (sampled during audit, e.g. LWJGL 3.4.3-mojang
  incl. Vulkan bindings, Netty 4.2.19.Final, Gson 2.15.0, Guava
  33.8.0-jre, authlib 13.0.85, brigadier 1.3.11, datafixerupper 11.0.22,
  slf4j-api 2.0.20). The full library list with hashes was not archived
  locally in A; that is explicit remaining work for Milestone B resource
  setup. No library version is claimed beyond what was read.

## 0.3 Mappings — PARTIALLY_COMPLETE

Class and member names inside the JAR are already unobfuscated Mojang names
(e.g. `net/minecraft/util/Mth` with methods `sin`, `floor`, `clamp`;
`Blocks.GRASS_BLOCK`). The official 26.4.1 version metadata downloads
section contains only `client` and `server` JAR entries — no mappings file.
Conclusion from evidence: **no remapping step is required for class/member
names**. Still unverified: parameter and local-variable name quality per
class (50,279 methods carry a MethodParameters
attribute; the rest must be checked when each class is decompiled).

## 0.4 Decompiler toolchain — PARTIALLY_COMPLETE

- MinecraftDecompiler (github.com/MaxPixelStudios/MinecraftDecompiler)
  inspected via browser: GPL-3.0, Java 17+ required since v3.0, deobfuscates
  via ProGuard/SRG/CSRG/TSRG/Tiny mappings, decompiles via
  CFR/FernFlower/ForgeFlower/custom, usage wiki marked in progress. Its CLI
  was NOT verified and the tool was NOT downloaded or run; no command from
  it is claimed. Given unobfuscated names, B1 must decide whether it is
  needed at all.
- Vineflower 1.12.0 sample test (local, host Java 17.0.21.1, against
  Java 25 class files): decompiled `net/minecraft/util/Mth.class` and
  `net/minecraft/client/gui/screens/TitleScreen.class` with exit code 0.
  Output is local research evidence only under `research/decompiled/primary/`
  (log: `research/reports/vineflower-sample.log`, help text:
  `research/tool_versions/vineflower-help.txt`). It is never copied into
  docs or source zips. Dependencies of the two sample classes were not
  supplied to the decompiler, so cross-class resolution in that sample is
  partial — recorded honestly.
- Host `javap` 17 also reads these class files (verified on Mth).
- Rule for B/C (master prompt §4/§6): every class is decompiled and
  bytecode-checked individually before it is ported; ambiguous methods get
  a second decompiler/bytecode comparison. No bulk decompile-and-copy.

## 0.5–0.7 Inventories — COMPLETE

JAR_ENTRY_INVENTORY.md (35,199 entries), CLASS_INVENTORY.md
(11,761 classes, 53,298 fields, 102,248 methods,
4,701 classes with <clinit>, 4,224 nested,
943 anonymous, 2,663 bridge methods),
PACKAGE_TREE.md (573 packages, exact Rust destination per
class, uniqueness verified).

## 0.8 Dependency graph — PARTIALLY_COMPLETE

Structural reference graph complete: 107,257 in-JAR
class→class edges (DEPENDENCY_MAP.md, port-ledger.json,
research/dependency_graphs/). Call order, static-initialisation order,
thread/event relationships: not yet analysed.

## 0.9 System map — PARTIALLY_COMPLETE

Package-level system map is in PACKAGE_TREE.md; the FIRST_PLAYABLE_BASE
class set (120 named classes, each verified present) is in
FIRST_PLAYABLE_BASE_PLAN.md. Exhaustive class→subphase assignment for all
11,761 classes is not done and must not be faked; unassigned
classes remain INSPECTED/NOT_STARTED, never NOT_APPLICABLE.

## 0.10 Ledger, unknowns, risks — COMPLETE

port-ledger.json (one record per class), phase-ledger.json
(19 parent phases, 224 subphases; Phase 0 computed
PARTIALLY_COMPLETE from its children; every other phase NOT_STARTED).

### Risk / unknown register

1. **Integrated server question:** local singleplayer in the real client
   runs through `IntegratedServer`/`MinecraftServer` classes present in
   this JAR. FIRST_PLAYABLE_BASE must decide explicitly (in B) how much of
   that path is ported vs. a documented client-side subset; a fake world
   that bypasses the real classes silently is prohibited.
2. **Asset download endpoints:** official metadata + asset index 36 are
   verified to exist; the actual download/cache flow, hash validation and
   Android storage behaviour are unimplemented and unverified on device.
3. **Rendering backend:** original uses LWJGL/Vulkan-era stack
   (com/mojang/blaze3d + renderpearl packages in JAR); Rust backend choice
   (e.g. wgpu Vulkan/GLES) must be decided in B with device evidence, not
   assumed.
4. **Worldgen parity scope:** full density-function/biome/structure parity
   is Milestone D scale. The base slice must use real traced algorithms
   for its stated scope and record every deviation in KNOWN_DIFFERENCES.md.
5. **Java 25 vs host Java 17:** decompiler/javap sample worked; running the
   original client as a differential oracle is NOT possible on host Java 17
   and remains an open verification problem.
6. **Manifest Main-Class is stale** (see 0.1).
7. **Save format compatibility:** region/NBT classes are inventoried;
   byte-level compatibility is unproven until round-trip tests exist.

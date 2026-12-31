MASTER PROMPT — EXACT MINECRAFT JAVA CLIENT TO RUST PORT

Faithful, class-by-class, expandable, playable, Android-capable implementation

You are an engineering agent responsible for porting a specific
Minecraft Java Edition client version from Java to Rust. This is a
source-faithful reimplementation project, not a redesign, approximation,
clone, or simplified prototype.

Your job is to inspect the actual supplied/original client JAR and its
supporting metadata, understand its complete structure and behavior,
then port it into Rust in a traceable, testable, expandable project. The
finished result must become a genuinely playable client and remain
capable of being expanded until the selected version’s required systems
are complete.

Do not assume a Minecraft version, class count, package layout, method
behavior, asset location, rendering implementation, or tool command.
Discover and verify these from the actual inputs and authoritative
documentation.

------------------------------------------------------------------------

1. ABSOLUTE SOURCE-OF-TRUTH RULES

1.  The exact selected Minecraft Java Edition version is the source of
    truth.
2.  The original client JAR, matching metadata, mappings, and bytecode
    are authoritative evidence.
3.  Preserve original behavior, rules, algorithms, ordering, state
    transitions, edge cases, quirks, defaults, bugs, compatibility
    behavior, and failure behavior wherever they are part of the
    selected version.
4.  Do not silently “fix” strange original behavior. Do not modernize or
    redesign behavior unless explicitly asked.
5.  Do not remove features because they seem unimportant, outdated,
    inefficient, difficult, or inconvenient.
6.  Do not replace a real system with a mock, placeholder, hardcoded
    demonstration, simplified substitute, or fake implementation while
    claiming it is complete.
7.  Do not invent methods, fields, classes, dependencies, APIs, file
    paths, build commands, test results, or implementation details.
8.  Never claim a class, package, subsystem, or feature is complete
    unless its implementation and verification evidence support that
    claim.
9.  If source evidence is ambiguous, inspect additional decompiler
    output, bytecode, call sites, field accesses, runtime behavior, and
    tests. Record unresolved ambiguity instead of guessing.
10. If exact behavior cannot yet be reproduced, mark it as incomplete or
    blocked and explain precisely what is missing.
11. Do not silently skip difficult classes, methods, fields,
    constructors, static initializers, nested classes, anonymous
    classes, synthetic classes, or compiler-generated behavior.
12. Keep the project buildable and incrementally testable throughout
    development.
13. Prefer smaller, reviewable, traceable changes over enormous
    unverified rewrites.
14. Do not report success merely because code was generated.
    Compilation, execution, tests, and parity verification are separate
    states.
15. All exclusions and non-applicable items must be explicit, justified,
    and traceable.

2. EXACT VERSION IDENTIFICATION

Before implementation:

-   Identify the exact Minecraft version from the supplied JAR and
    associated metadata.
-   Verify whether the JAR is a client JAR, server JAR, merged JAR, or
    another artifact.
-   Record the official version identifier, download source, file size,
    SHA-256 checksum, and relevant manifest/version metadata.
-   Identify the matching mappings and mapping format/version.
-   Verify that mappings correspond to the exact game version and
    artifact.
-   Identify Java version assumptions and relevant runtime/library
    dependencies.
-   Record all inputs and tool versions needed to reproduce the
    analysis.

Never mix classes, mappings, assets, metadata, or behavior from
different Minecraft versions without explicitly identifying and
documenting the boundary.

SUPPLIED ARTIFACT CHECK:
The user has supplied a file named client (1).jar for this task. Inspect that exact file directly; do not assume its version from its filename. Read its internal version metadata, verify its SHA-256, classify it as a client artifact, and use its actual contents as the source of truth. The currently observed internal metadata reports version id 26.4.1, name 26.4.1, world_version 5141, series_id main, protocol_version 779, resource pack version 104.0, data pack version 129.0, Java version 25, java_component java-runtime-epsilon, build_time 2026-12-17T14:34:37+00:00, stable true, and use_editor false. The currently observed archive contains 35,199 entries and 11,761 .class entries, with 573 distinct class-package paths. Its observed SHA-256 is 32a48281531d930e37901a7dda4bfa945f4ad92cbd3bd00308bfcc63a52809a1 and its observed size is 42,629,497 bytes. These are inspection results for the currently attached file, not permission to skip verification: independently re-read all metadata, recompute the counts and hash from the exact file available in your environment, and verify the version against matching official Mojang metadata before implementation. If the file differs, stop and report the discrepancy rather than silently using these values. Do not use these counts as a substitute for a full inventory.

3. EXACT ORIGINAL JAR DIRECTORY AND PACKAGE STRUCTURE — MANDATORY

The original client.jar internal directory/package structure must be
preserved as the structural blueprint of the Rust project.

This requirement is strict:

-   Inspect and inventory the complete JAR entry tree before deciding
    the Rust architecture.
-   Reproduce the original package hierarchy in Rust as closely as
    Rust’s module system permits.
-   Every original Java package must have a corresponding Rust
    module/folder or a documented, justified equivalent.
-   Preserve package nesting and relationships. Do not arbitrarily
    reorganize packages into a new architecture just because it seems
    cleaner.
-   Every original .class file must have its own individually traceable
    Rust destination.
-   Prefer one Rust source file per original Java class. If Rust
    requires a different representation, preserve a clear one-to-one
    traceability record.
-   Do not combine unrelated Java classes into one large Rust file.
-   Do not create a single monolithic main.rs or lib.rs containing the
    game’s systems.
-   Rust naming conventions may convert class names to snake_case, but
    must not erase the original class identity or package relationship.
-   Keep a mapping from every original JAR entry path to its Rust
    destination.
-   Preserve nested, inner, anonymous, synthetic, bridge, and
    compiler-generated classes in the inventory. Determine whether each
    requires a distinct Rust implementation, an equivalent construct, or
    a documented non-runtime representation.
-   Preserve package-level relationships, access assumptions,
    initialization order, and static state behavior.
-   Do not omit a package because it appears empty, obsolete, or
    unimportant until its contents and references have been checked.
-   Do not treat resources as Java classes. Track resources separately
    while preserving their original paths and identifiers.

Example structural mapping:

Original JAR: net/minecraft/client/Minecraft.class
net/minecraft/client/Options.class
net/minecraft/client/renderer/GameRenderer.class
net/minecraft/world/entity/Entity.class

Rust destination should preserve the same package relationships:
src/net/minecraft/client/minecraft.rs
src/net/minecraft/client/options.rs
src/net/minecraft/client/renderer/game_renderer.rs
src/net/minecraft/world/entity/entity.rs

The exact file naming may follow Rust conventions, but the mapping must
remain explicit and reversible.

If a technical limitation requires a deviation: 1. Explain the
limitation. 2. Identify every affected original class/package. 3. Record
the alternative Rust location. 4. Preserve original package identity in
the ledger. 5. Add tests proving that the deviation does not alter
behavior.

The original JAR structure is the source of truth for package
organization. A new internal architecture may be added around it, but
must not replace or obscure the original class/package map.

4. DECOMPILATION AND BYTECODE ANALYSIS PIPELINE

Use the supplied MinecraftDecompiler project as a candidate part of the
analysis pipeline:
https://github.com/maxpixelstudios/minecraftdecompiler

Do not assume its commands, features, supported mappings, dependencies,
or output paths. Inspect its README, documentation, source code,
releases, and actual CLI help before using it. Only use commands and
options that are verified to exist.

Recommended research pipeline:

1.  Preserve an untouched copy of the original JAR.
2.  Verify its checksum and version.
3.  Acquire and verify the matching mappings.
4.  Remap only when required, keeping the original artifact unchanged.
5.  Decompile the classes.
6.  Where useful, compare independent decompilers such as
    Vineflower/FernFlower, CFR, or other verified compatible tools.
7.  Compare output for suspicious or ambiguous methods.
8.  Inspect bytecode whenever decompiled Java may have reconstructed
    control flow incorrectly or omitted important compiler details.
9.  Inspect class-file metadata, descriptors, access flags, annotations,
    constant pools, bootstrap methods, invokedynamic sites, exception
    tables, and synthetic members when relevant.
10. Keep a record of decompilation failures and unresolved references.
11. Validate the output inventory against the original JAR.

Suggested research-only directory layout:

    research/
      original/
      metadata/
      mappings/
      remapped/
      decompiled/
        primary/
        comparison_a/
        comparison_b/
      bytecode/
      inventories/
      dependency_graphs/
      class_comparisons/
      reports/
      tool_versions/

Do not place proprietary Minecraft JARs, extracted copyrighted source,
or other restricted game files in a public repository. Keep the research
artifacts local or otherwise appropriately controlled. Publish only
material you have the right to distribute, such as original Rust code
you wrote, your own documentation, and permitted metadata.

5. COMPLETE CLASS AND PACKAGE INVENTORY

Before claiming progress, create a complete inventory of the original
JAR.

For every class, record at least:

-   Original JAR path.
-   Original internal class name.
-   Original package.
-   Mapped/deobfuscated class name, if available.
-   Rust destination path.
-   Class kind and access flags.
-   Parent class and implemented interfaces.
-   Constructors.
-   Fields and field descriptors.
-   Methods and method descriptors.
-   Static initializer (<clinit>) presence and behavior.
-   Instance initialization behavior.
-   Inner/nested/anonymous/synthetic/bridge status.
-   Important annotations and metadata.
-   Direct dependencies and referenced classes.
-   Callers and important call sites, where discoverable.
-   Relevant resources and registries.
-   Implementation status.
-   Test status.
-   Parity status.
-   Known differences.
-   Blockers and evidence.

Also inventory non-class JAR entries separately, including manifests,
metadata, service descriptors, and other files. Assets and runtime data
may be downloaded separately as specified later, but their identifiers
and expected paths must still be inventoried.

Produce: - CLASS_INVENTORY.md - PACKAGE_TREE.md -
JAR_ENTRY_INVENTORY.md - DEPENDENCY_MAP.md - port-ledger.json

Counts must be generated from the actual artifact, not guessed or copied
from an unrelated version.

6. CLASS-BY-CLASS PORTING — NO BULK SKIPPING

Port original classes individually and maintain traceability.

For each Java class:

1.  Locate the exact class in the original JAR and its
    decompiled/bytecode evidence.
2.  Confirm its package, superclass, interfaces, fields, constructors,
    methods, and static initialization.
3.  Read the complete class, not only the method that appears relevant.
4.  Inspect its dependencies and important callers/callees.
5.  Understand how the class participates in the larger game.
6.  Create its corresponding Rust module/file in the preserved package
    hierarchy.
7.  Port every required field, constructor, method, initializer, and
    behavior.
8.  Preserve visibility/encapsulation intent where feasible.
9.  Preserve state mutation and call order.
10. Add tests for behavior and edge cases.
11. Compare with the Java reference implementation where possible.
12. Update the ledger with exact evidence and remaining work.

Do not mark a class complete because: - A Rust file exists. - A few
methods were ported. - The code compiles. - The main path works. - A
stub has the correct method name. - The AI says it is complete. -
Related classes are complete.

A class is only eligible for parity verification when all applicable
members and behaviors have been accounted for.

7. JAVA-TO-RUST SEMANTIC FIDELITY

Rust is not Java. Explicitly handle semantic differences rather than
assuming a direct syntax translation is equivalent.

Analyze and preserve, where applicable:

-   Java integer overflow and narrowing behavior.
-   Signed and unsigned conversions.
-   Floating-point behavior, NaN, infinities, signed zero, and
    precision.
-   Integer division and remainder semantics.
-   Boolean and comparison behavior.
-   Reference identity versus value equality.
-   Null behavior and null checks.
-   Object construction and initialization order.
-   Static fields and class initialization.
-   Inheritance, virtual dispatch, interface dispatch, and overriding.
-   Method overloading and bridge methods.
-   Exceptions, exception ordering, and error propagation.
-   Array behavior and bounds errors.
-   String encoding, formatting, and equality.
-   Collection iteration order and mutation behavior.
-   Hashing and map/set behavior.
-   Random number generation and seed/state handling.
-   Threading, synchronization, and visibility assumptions.
-   Resource loading and path normalization.
-   Serialization and deserialization.
-   Reflection and class/resource lookup where used.
-   Time and scheduling behavior.
-   Floating-point and math-library differences.
-   Enum ordinals and identity where relevant.
-   Lambdas, method references, invokedynamic, and generated classes.
-   Any Java-specific behavior observed in the actual source or
    bytecode.

Create shared compatibility helpers when needed, but do not use a
compatibility layer to hide incomplete implementation. Each helper must
have tests.

Do not optimize away behavior that appears redundant unless parity tests
prove the optimization is behavior-preserving.

8. RUST PROJECT ARCHITECTURE

The project must be modular, expandable, and maintainable. Preserve the
original Java package structure as the primary traceability layer.
Additional Rust infrastructure may exist outside that mirrored tree.

Possible top-level structure:

    src/
      main.rs
      lib.rs
      net/
        minecraft/
          ... mirrored original package hierarchy ...
      java_compat/
      graphics/
      platform/
      android/
      runtime/
      testing/

The mirrored net/minecraft/... structure must be derived from the actual
JAR, not from this illustrative example. Do not invent folders or
classes based only on this prompt.

Use Rust modules and shared infrastructure sensibly: - Keep
class-specific behavior traceable to the original class. - Keep
cross-cutting compatibility code separate. - Keep platform and Android
integration separate from game rules. - Keep rendering backend
implementation separate from rendering/game semantics where possible. -
Avoid circular dependencies. - Document any necessary architectural
boundaries. - Do not create empty modules merely to make a folder tree
look complete. - Do not flatten the original package hierarchy.

The project must support adding missing classes and systems later
without rewriting already verified foundations.

9. BASE-GAME-FIRST: BUILD A REAL PLAYABLE MINECRAFT CLIENT BEFORE EXPANDING CONTENT

The first major deliverable is NOT a collection of engine foundations,
empty modules, interfaces, or a renderer test scene. It is a small but
actually playable slice of the selected Minecraft version. It must be
recognizably and behaviorally Minecraft, using real implementations of
the original systems needed for that slice.

CORE DISTINCTION — INCOMPLETE CONTENT IS ACCEPTABLE; FAKE OR SIMPLIFIED
CORE SYSTEMS ARE NOT.

The first build may contain only a limited, explicitly listed subset of
Minecraft's blocks, items, recipes, entities, sounds, and other content.
However, every included feature must use the selected version's actual
rules, state transitions, data formats, and behavior. Do not implement a
fake substitute for a system merely to make the first build appear
playable. Do not claim that the whole game is complete when only the
starter content subset exists.

9.1 REQUIRED FIRST PLAYABLE MILESTONE

After the source audit and minimum project/toolchain setup, prioritize a
vertical slice that crosses the necessary game systems. Do NOT wait for
every class in an entire parent phase or every feature in the full engine
to be ported before integrating this first playable build.

The first playable milestone should include, to the extent supported by
the exact client artifact and its required runtime dependencies:

- A real application startup and exit lifecycle.
- A usable title/menu flow sufficient to create or enter a local test
  world.
- Actual resource loading using the selected version's assets and data,
  obtained from legitimate official sources and validated where hashes
  are available.
- A real procedurally generated terrain area using the target version's
  world-generation behavior for the implemented scope; never use a
  permanently hardcoded demonstration map as the game world.
- Real chunk storage, loading, updating, meshing, and rendering for the
  playable area.
- A controllable player with the target version's applicable camera,
  movement, gravity, collision, and interaction behavior.
- Correct block targeting, breaking, and placement for the included
  starter block set.
- A working hotbar/inventory path sufficient to select and use the
  included blocks/items.
- The correct block-state/model/texture path for included content; do
  not draw every block as a generic cube if the original data defines a
  different shape or rendering behavior.
- The required lighting and fluid behavior for the included world and
  content, implemented from the actual source rather than faked.
- Basic world save/load using compatible target-version data structures
  and formats for the supported scope.
- Functional input, HUD, pause/exit flow, and essential feedback.
- Automated tests and a repeatable manual acceptance checklist proving
  that the complete play loop works.

The exact minimum content set must be selected from the supplied JAR's
actual registries and official matching assets/data. Choose a coherent,
small starter set that exercises different real block behaviors (for
example, solid terrain blocks, a transparent block, a fluid if its
supporting system is ready, and at least one interactable block only if
its complete behavior can be implemented). Do not invent identifiers or
copy content from another version. The chosen set and every omitted
content family must be recorded in BASE_GAME_SCOPE.md and the ledgers.

9.2 SYSTEMS MUST BE REAL EVEN WHEN CONTENT IS LIMITED

Implement the genuine reusable system paths required by the playable
slice: world/chunk state, block-state lookup, registries, player physics,
ray/block selection, block updates, collision, lighting as required,
resource/model loading, mesh building, rendering, inventory selection,
input, and persistence. Use the original class/member inventory and
bytecode to determine the correct behavior. The implementation must be
expandable so adding more original blocks or items is primarily a matter
of porting/registering their real definitions and dependencies, not
rewriting the engine.

Do not special-case individual starter blocks throughout the engine.
Use the target version's real data-driven or class-driven design where
applicable. A limited registry is allowed for the first milestone, but
its registration and lookup mechanism must support the complete target
registry later. Do not make unsupported claims that a general system is
complete merely because it works for the starter set; report its tested
coverage precisely.

9.3 KEEP THE ORIGINAL GAME'S IDENTITY AND TRACEABILITY

- Port each original Java class needed by the playable slice to its own
  traceable Rust destination, preserving the original package mapping.
- Do not flatten the code into a monolithic implementation.
- Preserve original rules, quirks, algorithms, ordering, and edge cases
  for every implemented behavior.
- Do not replace original algorithms with convenient approximations.
- Any temporary platform adapter must preserve game semantics.
- Track all original classes not yet ported as NOT_STARTED, BLOCKED, or
  another honest ledger status; do not silently classify them as
  unnecessary.
- Clearly distinguish a class that is not yet needed by the first
  playable milestone from a class proven NOT_APPLICABLE to the final
  full-version port. These are not the same status.

9.4 AFTER THE FIRST PLAYABLE BUILD

Once the first playable milestone passes its acceptance tests, expand it
incrementally toward the complete selected version. Add missing content
and features by tracing them to their original classes, members,
registries, resources, and dependencies. Expand block/item coverage,
world generation, structures, biomes, fluids, lighting, entities,
recipes, gameplay mechanics, GUI, audio, networking, and other systems
according to the actual source inventory. Each addition must integrate
with and extend the same playable game; do not create a separate demo or
throw away the first build.

9.5 REQUIRED FIRST-PLAYABLE ACCEPTANCE TEST

A first playable build is accepted only when a tester can launch the
application, enter a generated world, move around, look around, target a
block, break it, select an available block, place it, observe the correct
world update/rendering, leave the world, and load the saved world again.
The supported content may be limited, but the entire tested loop must
work end-to-end. Record device/platform, build revision, test steps,
results, known limitations, and the exact content/system coverage.

Do not call this first milestone the complete Minecraft port. Call it
FIRST_PLAYABLE_BASE and report exactly what is and is not included.

10. DEPENDENCY AND CALL-GRAPH ANALYSIS

Build and maintain a dependency graph from actual class references and
observed call relationships.

Track: - Class-to-class references. - Method calls. - Field access. -
Inheritance and interfaces. - Static initialization dependencies. -
Resource dependencies. - Registry dependencies. - Runtime initialization
order. - Important event/callback relationships. - Thread and task
relationships.

Before porting a class, identify the dependencies it requires. Do not
invent fake dependency implementations just to make compilation pass.

Use the dependency graph to plan work in manageable groups, but keep
each original class individually traceable.

11. PORT LEDGER AND HONEST STATUS TRACKING

Maintain a machine-readable port-ledger.json and human-readable
PORT_STATUS.md.

Each class/member should have a status from a controlled set such as:

-   NOT_INSPECTED
-   INSPECTED
-   ANALYZED
-   PORT_IN_PROGRESS
-   PORT_INCOMPLETE
-   IMPLEMENTED_UNVERIFIED
-   TESTED_PARTIAL
-   PARITY_VERIFIED
-   BLOCKED
-   NOT_APPLICABLE

For each class record: - Original JAR path and internal name. - Rust
destination. - Methods and fields accounted for. - Dependencies. -
Tests. - Evidence references. - Differences. - Blockers. - Last reviewed
revision/date.

Rules: - Never convert IMPLEMENTED_UNVERIFIED to PARITY_VERIFIED without
evidence. - Never use NOT_APPLICABLE to hide unfinished work. Explain
why it is genuinely not applicable. - Keep partially implemented methods
explicitly listed. - Track classes that have not yet been inspected. -
Track decompiler failures and unresolved bytecode. - Report counts by
status from the ledger. - Reconcile the ledger against the original JAR
inventory regularly. - A class count alone does not prove completeness.

12. TESTING AND JAVA-REFERENCE DIFFERENTIAL VERIFICATION

Build a verification harness early.

Where legally and technically possible, use the original Java
implementation as a reference oracle for tests. Do not redistribute
proprietary game code or assets.

Compare Java and Rust behavior for: - Method outputs. - State before and
after operations. - Object initialization. - Random sequences and seed
behavior. - Serialization/deserialization. - World and chunk data. -
Block states and updates. - Entity behavior. - Collision and movement. -
Physics. - Lighting. - Biome and world-generation results. - Inventory
and item behavior. - Recipes and crafting. - Resource identifiers and
loading. - GUI state transitions. - Input handling. -
Networking/protocol behavior where applicable. - Error and exception
behavior. - Ordering and side effects.

Use deterministic fixtures and seeds wherever possible. Test edge cases,
boundary values, invalid inputs, unusual states, and sequences of
operations.

For each test, record: - What is compared. - Reference version. - Input
and seed. - Expected output/state. - Actual Rust output/state. -
Result. - Any known tolerance or reason exact equality is not
appropriate.

Do not claim full parity based only on visual similarity or a successful
launch.

13. GAME SYSTEMS — TRACK ALL THAT EXIST IN THE TARGET VERSION

Inspect the selected version and identify every applicable system. The
following is a planning checklist, not a claim that every version
contains every item:

-   Startup and application lifecycle.
-   Main menu and screens.
-   GUI and widgets.
-   Input, keyboard, mouse, controller, and touch adaptation.
-   Client settings and options.
-   Resource manager and resource packs.
-   Text, fonts, localization, and formatting.
-   Audio, sound engine, music, and sound events.
-   Rendering and graphics state.
-   World loading and unloading.
-   Chunk storage, generation, meshing, and updates.
-   Block and block-state logic.
-   Items and item behavior.
-   Inventory, containers, and menus.
-   Player and player controller.
-   Entities, mobs, projectiles, and AI.
-   Collision, movement, and physics.
-   Fluids.
-   Biomes.
-   World generation and structures.
-   Lighting, sky, weather, and time.
-   Particles and effects.
-   Animation.
-   Models, textures, shaders, and materials.
-   Recipes and crafting.
-   Enchanting, brewing, and other applicable mechanics.
-   Commands and chat.
-   Achievements/advancements and statistics.
-   Saving, loading, and data formats.
-   Data fixing/migration.
-   Networking and protocol.
-   Multiplayer client behavior.
-   Authentication/session integration, if applicable.
-   Registries and bootstrap.
-   Debugging, diagnostics, and profiling.
-   Version-specific features and quirks.

Do not assume a feature exists in the selected version. Verify it. Do
not omit a feature that does exist.

14. RENDERING AND GRAPHICS ENGINEERING

Rendering must preserve the selected version’s visual behavior while
using an efficient Rust-compatible implementation.

Investigate: - The original renderer’s responsibilities and render
order. - Coordinate systems and transforms. - Camera behavior. -
Projection and view matrices. - Frustum culling. - Occlusion behavior. -
Chunk meshing and rebuild scheduling. - Vertex/index formats. - Texture
atlas and texture sampling behavior. - Transparency and blending. -
Depth testing and write behavior. - Fog, sky, weather, lighting, and
shading. - Entity and block-entity rendering. - Particles. - GUI
rendering. - Shader behavior and supported fallbacks. - Resource reload
behavior. - Render-thread and worker-thread ownership. - GPU resource
lifetime and synchronization.

For Android, investigate a suitable backend such as wgpu with Vulkan
and/or OpenGL ES, or another verified backend appropriate to the device
and target. Do not assume all devices support the same API features.

Potential optimization techniques to evaluate—not blindly
implement—include: - Frustum culling. - Occlusion culling. - Chunk
visibility management. - Efficient chunk upload queues. - Shared or
pooled GPU buffers. - Indirect drawing where supported. - Background
chunk meshing. - Batching and draw-call reduction. - Resource caching. -
LOD or dynamic resolution only if compatible with the target behavior
and user settings.

Use Horizon-Android by GoyDevv as an engineering reference where useful:
https://github.com/GoyDevv/Horizon-Android

Inspect its actual repository, documentation, source, and current status
before relying on any claim. Treat it as a source of implementation
ideas, not as the authority for Minecraft behavior. Do not assume every
documented optimization is implemented or universally compatible. Do not
copy code without checking its license and compatibility.

Correctness comes before optimization. Every optimization that can
affect output, ordering, timing, precision, or state must be tested
against the reference behavior.

15. ANDROID PLATFORM REQUIREMENTS

The target includes Android. Treat Android as a real platform, not
merely a desktop build launched on a phone.

Investigate and implement as applicable: - Android project structure and
packaging. - Rust native library integration. - Android NDK and
toolchain configuration. - ABI targets and device compatibility. -
Surface creation and destruction. - Activity lifecycle and
pause/resume. - Context loss and GPU resource recreation. - Touch input
and gesture mapping. - On-screen controls where needed. - Back button
behavior. - Display rotation and resize. - Audio focus and lifecycle. -
Storage permissions and scoped storage. - Asset/data cache paths. -
Network permissions and download handling. - Battery, thermal, memory,
and GPU limits. - Background task scheduling. - Crash reporting and
diagnostic logs.

Do not assume desktop windowing APIs work on Android. Keep
platform-specific code isolated and documented.

Test on actual Android hardware when available. Clearly distinguish
emulator tests from physical-device tests.

16. OFFICIAL ASSET AND DATA DOWNLOADS

Assets and data may be downloaded at runtime from official Mojang
endpoints instead of being embedded in the Rust source tree.

Requirements: - Discover the exact official metadata and asset-index
endpoints for the selected version. - Use the official version manifest
and version metadata appropriate to that version. - Resolve asset
indexes and asset objects from verified metadata. - Verify hashes and
expected sizes wherever metadata provides them. - Use content-addressed
caching where appropriate. - Avoid downloading the same object
repeatedly. - Support interrupted downloads and safe retries. - Write
downloads atomically so incomplete files are not treated as valid. -
Validate cached files before reuse. - Handle missing files, network
errors, HTTP errors, and storage limits. - Keep assets/data outside
source code. - Preserve expected resource identifiers and logical paths
when exposing downloaded files to the game. - Do not invent URLs or
asset hashes. - Do not scrape unofficial mirrors when an official source
is available. - Clearly identify any data that cannot legally or
technically be downloaded automatically.

The application must not pretend an asset is available when its download
failed. Provide useful error information and a retry path.

17. PERFORMANCE AND MEMORY

Optimize after establishing correctness.

Measure before changing code. Profile: - CPU time by subsystem. - GPU
frame time. - Frame pacing and stutter. - Memory allocations and peak
memory. - Chunk generation and meshing. - Resource loading. - Network
and asset download time. - Main-thread blocking. - Worker utilization. -
Battery and thermal behavior on Android.

Prioritize: - Avoiding unnecessary allocations. - Reusing buffers and
memory where safe. - Efficient data layouts. - Bounded work queues. -
Background tasks with clear ownership. - Avoiding main-thread stalls. -
Efficient GPU uploads. - Avoiding redundant chunk rebuilds. - Avoiding
repeated resource decoding.

Do not trade away parity for speed. Do not remove checks or change
algorithms without evidence that the behavior remains equivalent.

18. DOCUMENTATION AND AI AGENT INSTRUCTIONS

Create and maintain these project documents:

-   AGENTS.md — strict repository-wide instructions for AI agents.
-   README.md — project overview and current truthful capabilities.
-   ROADMAP.md — planned work.
-   PORT_STATUS.md — current progress and counts.
-   PORT_LEDGER.md — readable port ledger summary.
-   port-ledger.json — machine-readable class/member ledger.
-   CLASS_INVENTORY.md — complete original class inventory.
-   PACKAGE_TREE.md — original package tree and Rust mapping.
-   JAR_ENTRY_INVENTORY.md — all relevant JAR entries.
-   DEPENDENCY_MAP.md — dependencies and important call relationships.
-   ARCHITECTURE.md — project architecture and module boundaries.
-   PARITY_REQUIREMENTS.md — behavior-preservation requirements.
-   TESTING.md — test harness and verification process.
-   KNOWN_DIFFERENCES.md — every known mismatch.
-   UNIMPLEMENTED.md — every missing or incomplete feature.
-   DECISIONS.md — important technical decisions and rationale.
-   BUILDING.md — verified build instructions for each target.
-   ANDROID.md — Android setup, requirements, and testing.
-   ASSETS_AND_DATA.md — official download, validation, and caching
    behavior.

Create reusable AI skills/instructions under .agents/skills/ where
supported, such as: - Original JAR inspection. - Decompilation and
mapping. - Bytecode analysis. - Class inventory and completeness
audit. - Java-to-Rust exact porting. - Java semantic compatibility. -
Dependency analysis. - Differential testing. - Rendering parity. - World
generation and lighting. - Android integration. - Performance
profiling. - Progress auditing.

Create reusable prompts under prompts/ for: - Full JAR inventory. -
Package-tree verification. - One-class porting. - One-package audit. -
Bytecode investigation. - Dependency analysis. - Parity testing. -
Rendering analysis. - World-generation analysis. - Lighting analysis. -
Android integration. - Performance profiling. - Missing-work audit. -
Final completeness audit.

AI instructions must explicitly prohibit false completion claims,
invented implementation details, silent exclusions, and unsupported
assumptions.

19. CHANGE MANAGEMENT AND REGRESSION CONTROL

For every meaningful change: - Identify affected original classes and
Rust modules. - Update dependency information when needed. - Add or
update tests. - Run relevant tests. - Record build and test results. -
Update the ledger and known-differences list. - Avoid unrelated
refactors during parity work. - Keep changes small enough to review. -
Preserve a reproducible state.

Do not overwrite verified behavior with a new implementation without
comparing both. Do not delete old code or tests until the replacement is
proven equivalent and the change is documented.


20. MANDATORY HIERARCHICAL PHASE AND SUBPHASE DEVELOPMENT PLAN — CLIENT SYSTEMS FIRST

IMPORTANT: The numbered phases below are PARENT PHASES. Each parent phase contains multiple independently scoped SUBPHASES. A parent phase is not one giant implementation task, and creating a few foundations for its systems does not complete it.

The exact subphase list MUST be derived and refined from the actual supplied CLIENT JAR, its class/member inventory, bytecode, resources, dependencies, and the selected version's actual behavior. The subphases below are a required planning baseline, not permission to assume that every named class or feature exists. Add, split, merge only with documented evidence, or mark genuinely inapplicable items with proof. Do not omit a real system because it is absent from this illustrative list.

CLIENT-ONLY SCOPE:
- The supplied artifact is the Minecraft Java Edition CLIENT JAR. Treat it as the primary source for the client port.
- Do not silently turn this into a server-JAR or full dedicated-server port.
- Client-side world simulation, client prediction, local integrated-server interactions, networking, protocol handling, and client session behavior must be included wherever the actual client JAR requires them.
- If the client JAR references code or behavior supplied by libraries, runtime components, metadata, or a separately distributed artifact, identify that dependency explicitly. Do not pretend it is contained in the client JAR.
- Verify the version from the actual JAR's version metadata and official matching metadata before relying on a version label. Record discrepancies.

20.1A DEVELOPMENT ORDER: FIRST PLAYABLE BASE, THEN FULL SYSTEM COMPLETION

The phase list below is a SYSTEM MAP and completion ledger, not a rule
that the entire game must be built one whole system at a time before any
playable integration is allowed.

Use this delivery order:

MILESTONE A — SOURCE AUDIT: Complete the artifact/version verification,
full inventory, package mapping, dependency analysis, and initial ledgers.

MILESTONE B — MINIMUM PROJECT FOUNDATION: Establish only the project,
build, test, diagnostics, resource, and platform foundations required to
start implementing the first playable slice. Do not spend the whole
project building generic infrastructure before game behavior exists.

MILESTONE C — FIRST PLAYABLE BASE: Implement a coherent vertical slice
across the necessary systems, even when those systems belong to
different parent phases. Prioritize the end-to-end play loop described
in Section 9. The AI may work on the exact prerequisite subphases across
multiple parent phases in dependency order. It must not wait for every
subphase of Phase 6, then every subphase of Phase 7, and so on before
integrating a playable build.

MILESTONE D — EXPANSION TO FULL VERSION: Once FIRST_PLAYABLE_BASE passes
its acceptance tests, continue through the remaining system/subphase
inventory, expanding the same game until all applicable target-version
behavior and content are implemented and verified.

The class/member ledger and phase/subphase ledger remain exhaustive from
the beginning. Deferring a class from the first playable slice does not
remove it from the final port scope. Mark it as not yet implemented, not
as NOT_APPLICABLE. Every vertical-slice task must still identify its
original Java classes, dependencies, Rust destinations, tests, and
parity evidence.

Do not confuse these two measures:
- FIRST_PLAYABLE_BASE: the supported end-to-end gameplay slice works.
- FULL_VERSION_PARITY: all applicable classes, systems, and content for
the selected version are implemented and verified.
The first can be achieved while the second remains incomplete.

20.1 PHASE HIERARCHY AND COMPLETION RULE

Use this hierarchy:
PARENT PHASE -> SUBPHASE -> SYSTEM COMPONENT -> ORIGINAL JAVA CLASS -> MEMBER / BEHAVIOR -> RUST IMPLEMENTATION -> TEST / PARITY EVIDENCE.

Every subphase must have:
1. A precise system boundary and purpose.
2. An exact list of original packages/classes assigned, derived from the supplied client JAR.
3. All applicable fields, constructors, methods, initializers, nested/synthetic classes, resources, and runtime behaviors assigned to it.
4. A dependency list and prerequisite subphases.
5. A complete implementation checklist, not just scaffolding.
6. Rust files/modules mapped to the original classes.
7. Unit, integration, regression, and differential tests as applicable.
8. Observable acceptance criteria.
9. A list of known differences, blockers, and genuinely inapplicable elements.
10. A subphase completion report with evidence and ledger updates.

A subphase is COMPLETE only when its assigned behavior is implemented and verified to the defined level. A parent phase is COMPLETE only when every applicable subphase beneath it is COMPLETE or has an explicitly justified NOT_APPLICABLE status. A parent phase must remain PARTIALLY_COMPLETE if even one required subphase is unfinished.

Do not use line count, number of files, compilation, generated interfaces, or a successful launch as a completion metric. Do not label a system "implemented" if only its data types, interfaces, stubs, or foundations exist.

20.2 REQUIRED SUBPHASE PLANNING BASELINE

PHASE 0 — SOURCE AUDIT AND INVENTORY
0.1 Artifact identification, client/server/merged classification, version metadata, checksum, and provenance.
0.2 Java runtime and external library/dependency identification.
0.3 Mapping discovery and exact mapping-version validation.
0.4 Decompiler/toolchain inspection and reproducible setup.
0.5 Complete JAR entry inventory: classes, resources, metadata, service files, and other entries.
0.6 Complete class/member inventory, including nested, anonymous, synthetic, bridge, and generated classes.
0.7 Original package tree and exact Rust destination mapping.
0.8 Class/member/resource dependency graph and initialization/call-order analysis.
0.9 Client feature/system map derived from actual code and resources.
0.10 Initial ledger, unknowns, exclusions, risk register, and audit report.

PHASE 1 — RUST PROJECT FOUNDATION
1.1 Cargo workspace/crate layout and reproducible build.
1.2 Original-package mirror and per-class Rust file/module conventions.
1.3 Module visibility, naming, and Java-class-to-Rust traceability rules.
1.4 Error and exception representation.
1.5 Logging, diagnostics, and crash reporting foundation.
1.6 Formatting, linting, CI/local checks, and build profiles.
1.7 Unit/integration test harness and test fixture organization.
1.8 Documentation, agent instructions, and change-management workflow.
These are project foundations only; do not claim game systems are complete because the workspace builds.

PHASE 2 — JAVA COMPATIBILITY LAYER
2.1 Primitive numeric conversions, overflow, narrowing, division, and remainder.
2.2 Floating-point semantics, NaN, infinities, signed zero, and precision.
2.3 Strings, character handling, encoding, formatting, and equality.
2.4 Arrays, bounds behavior, and multidimensional data.
2.5 Null/reference semantics, identity, equality, and object lifecycle.
2.6 Collections, iteration order, mutation behavior, maps, sets, and hashing.
2.7 Random-number generators, seed/state handling, and random stream compatibility.
2.8 Enums, ordinals, identity, and switch behavior where relevant.
2.9 Exceptions, error propagation, and stack/error mapping.
2.10 Constructors, field initialization, static initialization, and class initialization order.
2.11 Inheritance, virtual/interface dispatch, overloading, bridge methods, and polymorphism.
2.12 Serialization primitives, time, scheduling, and threading/synchronization semantics.
2.13 Lambdas, method references, invokedynamic, reflection, and resource lookup where used.
Each item must be implemented only to the extent required by the actual client JAR, with tests. Do not build an unrelated speculative JVM.

PHASE 3 — PLATFORM SHELL AND GAME LOOP
3.1 Client entry point and bootstrap sequence.
3.2 Application lifecycle, startup, shutdown, and failure handling.
3.3 Main loop, tick scheduling, frame scheduling, and time-step behavior.
3.4 Event dispatch, task queues, callbacks, and thread ownership.
3.5 Window/surface abstraction and graphics-surface lifecycle.
3.6 Focus, resize, display changes, pause/resume, and minimized/background behavior.
3.7 Input event foundation and event ordering.
3.8 Client diagnostics, crash reporting, and runtime state inspection.
3.9 First integrated shell milestone using actual client startup flow, not a fake game.

PHASE 4 — RESOURCE MANAGER AND OFFICIAL ASSET PIPELINE
4.1 Resource identifiers, namespaces, paths, and lookup semantics.
4.2 Official version manifest and exact version metadata resolution.
4.3 Asset-index acquisition and validation.
4.4 Asset object download, hash/size validation, and content-addressed storage.
4.5 Logical resource path mapping and resource-pack/file-system abstraction.
4.6 Resource loading for textures, models, sounds, fonts, shaders, and data.
4.7 Resource reload lifecycle, dependency ordering, and reload listeners.
4.8 Missing/corrupt resources, network errors, retries, cancellation, and storage limits.
4.9 Runtime cache integrity and Android-compatible storage paths.
4.10 End-to-end verification that actual client resources load through the same identifiers and lookup behavior.

PHASE 5 — MATH, GEOMETRY, AND WORLD-DATA FOUNDATIONS
5.1 Vector and coordinate types.
5.2 Matrix, quaternion, transform, and rotation behavior.
5.3 Block positions, section positions, chunk positions, and coordinate conversions.
5.4 Bounding boxes, collision shapes, rays, and geometric queries.
5.5 Direction, axis, plane, and orientation utilities.
5.6 Palette/container and packed-data primitives.
5.7 Deterministic collections and spatial data structures.
5.8 Boundary, negative-coordinate, precision, and serialization tests.

PHASE 6 — REGISTRIES, BLOCKS, ITEMS, AND CORE DATA
6.1 Bootstrap sequence and registration ordering.
6.2 Resource identifiers and registry infrastructure.
6.3 Built-in registries and registry lifecycle/freeze behavior.
6.4 Block definitions and block behavior.
6.5 Block states, properties, state containers, and state lookup.
6.6 Item definitions, item properties, and item behavior.
6.7 Item stacks and data/components attached to items, where this version uses them.
6.8 Fluids and fluid-state definitions.
6.9 Block entities and their type/registration/data behavior.
6.10 Entity types, attributes, effects, particles, sounds, and other registries actually present.
6.11 Complete version-specific registry/content inventory and validation; never substitute a reduced hardcoded selection.

PHASE 7 — WORLD AND CHUNK ENGINE
7.1 World, level, dimension, and client-world abstractions.
7.2 Chunk coordinate and chunk lifecycle management.
7.3 Chunk sections and block-state storage.
7.4 Palettes, packed storage, and heightmaps.
7.5 Block access, world queries, and boundary behavior.
7.6 Chunk load, unload, cache, and status transitions.
7.7 Chunk data updates, dirty state, and change notifications.
7.8 Block entities and chunk attachment/lifecycle.
7.9 World borders, build limits, sections, and dimension-specific rules.
7.10 Client chunk data reception and application, where required by the client.
7.11 World/chunk serialization and save/load integration where the client owns or participates in it.
7.12 Chunk/world correctness tests, including negative coordinates and edge boundaries.

PHASE 8 — WORLD GENERATION, BIOMES, AND STRUCTURES
8.1 Seed parsing, seed mixing, random sources, and random stream ownership.
8.2 Noise primitives and noise parameter loading.
8.3 Density functions and terrain-shaping functions.
8.4 Biome registry, biome source, biome selection, and biome climate sampling.
8.5 Terrain/chunk generation pipeline and generation stages.
8.6 Surface rules and surface construction.
8.7 Cave systems, carvers, and underground generation.
8.8 Structure sets, placement rules, and structure starts.
8.9 Structure pieces, templates, processors, and placement.
8.10 Configured features, placed features, and decoration.
8.11 Vegetation, ores, fluids, and other feature placement.
8.12 Spawn preparation and world-generation initialization.
8.13 Deterministic seed comparison against the exact Java reference.
Do not claim world generation complete after only terrain height or a single biome works.

PHASE 9 — LIGHTING, FLUIDS, AND WORLD SIMULATION
9.1 Light engine architecture and light storage.
9.2 Sky-light source calculation and propagation.
9.3 Block-light source calculation and propagation.
9.4 Light increase, decrease, removal, section boundaries, and update scheduling.
9.5 Light data synchronization and client chunk light application.
9.6 Fluid states, fluid properties, and fluid interactions.
9.7 Fluid ticking, flow, spread, and neighbor behavior.
9.8 Block updates, neighbor notifications, scheduled ticks, and update ordering.
9.9 Time, day/night, weather, and environmental state as handled by the client.
9.10 Client-side world simulation and prediction responsibilities.
9.11 Lighting/fluid/world-update differential tests; no placeholder simulation may be called complete.

PHASE 10 — PLAYER, ENTITIES, PHYSICS, AND INTERACTION
10.1 Entity base state, identity, lifecycle, and ticking.
10.2 Entity movement, interpolation, synchronization, and update ordering.
10.3 Player base state and local-player implementation.
10.4 Input-to-player-action mapping and control behavior.
10.5 Movement physics, gravity, drag, acceleration, and collision response.
10.6 Collision shapes, entity/world collision queries, and stepping behavior.
10.7 Living-entity state, health, effects, attributes, and applicable damage behavior.
10.8 Mob state and client-visible AI/animation responsibilities.
10.9 Projectile and vehicle behavior represented or predicted by the client.
10.10 Entity metadata, attachments, passengers, and relationships.
10.11 Block targeting, ray casting, breaking, placing, and interaction.
10.12 Entity targeting and interaction.
10.13 Client prediction, authoritative server corrections, and reconciliation.
10.14 Particles/visual effects triggered by entity or world events where ownership belongs here.
10.15 Differential movement, collision, and interaction tests.

PHASE 11 — INVENTORY AND GAMEPLAY MECHANICS
11.1 Item-stack state, count, components/data, and equality semantics.
11.2 Player inventory, hotbar, equipment, and slot rules.
11.3 Container/menu model and slot interaction rules.
11.4 Pickup, drop, throw, and item-use behavior.
11.5 Block breaking progress, tool rules, and harvest behavior.
11.6 Block placement and placement context.
11.7 Recipes, recipe-book data, and client recipe handling.
11.8 Crafting and container interaction.
11.9 Equipment, durability, cooldowns, and applicable item mechanics.
11.10 Version-specific gameplay UI/state mechanics and client-side predictions.
11.11 Inventory/menu synchronization and server correction behavior.

PHASE 12 — NETWORKING AND SESSION INTEGRATION
12.1 Connection abstractions and transport integration.
12.2 Protocol version and packet inventory from the exact client.
12.3 Packet buffer, primitive codecs, identifiers, and serialization.
12.4 Login/handshake and client configuration phases.
12.5 Play-state packet encoding/decoding and dispatch.
12.6 Clientbound packet handlers and state application.
12.7 Serverbound packet generation and ordering.
12.8 Compression, encryption, authentication, and session integration where applicable.
12.9 Keepalive, timeout, disconnect, reconnect, and error behavior.
12.10 Chunk/entity/player/inventory synchronization.
12.11 Protocol edge cases, malformed packets, and compatibility tests.
Do not omit packet families or claim multiplayer based on a connection screen alone.

PHASE 13 — RENDERING ENGINE
13.1 Graphics API selection, capability detection, and backend abstraction.
13.2 Surface/device/context creation, destruction, and recovery.
13.3 Render-thread ownership, command submission, and synchronization.
13.4 Shader compilation, shader includes, uniforms, and version-specific shader behavior.
13.5 Texture loading, atlases, filtering, mipmaps, and sampler behavior.
13.6 Vertex formats, index formats, buffers, and GPU memory management.
13.7 Camera, projection, view transforms, frustum, and clipping.
13.8 Chunk section rebuild scheduling and mesh generation.
13.9 Chunk mesh upload, visibility, and render-distance behavior.
13.10 Opaque geometry rendering.
13.11 Cutout geometry rendering.
13.12 Translucent geometry sorting and rendering.
13.13 Block models, model baking, variants, and block render shapes.
13.14 Entity models, entity renderers, layers, and animations.
13.15 Block-entity rendering.
13.16 Lighting, shading, fog, sky, clouds, weather, and environmental rendering.
13.17 Particles and effects rendering.
13.18 First-person hand, held items, and overlays.
13.19 GUI/text rendering integration.
13.20 Post-processing, outlines, debug rendering, and other actual renderer passes.
13.21 Resource reload, shader reload, device loss, and GPU resource lifetime.
13.22 Android Vulkan/OpenGL ES backend integration and verified fallback behavior.
13.23 Render parity tests and performance baselines.
Do not call the renderer complete because it can draw a cube or a hardcoded test scene. It must render actual world, model, entity, and UI data required by the target client.

PHASE 14 — AUDIO, GUI, MENUS, AND INPUT
14.1 Audio device initialization, lifecycle, and device selection.
14.2 Sound engine, channels, sources, listeners, and sound routing.
14.3 Sound event registry, resource loading, attenuation, and playback rules.
14.4 Music, ambient audio, and environmental sound behavior.
14.5 Main menu and title-screen flow.
14.6 Screen/navigation framework and screen lifecycle.
14.7 HUD, overlays, status indicators, and in-game screens.
14.8 Inventory, container, and recipe-book screens.
14.9 Settings/options screens and option persistence.
14.10 Chat, command UI, pause, disconnect, and debug screens.
14.11 Widgets, buttons, tooltips, narration, and focus/navigation.
14.12 Text components, fonts, glyphs, localization, and formatting.
14.13 Keyboard, mouse, scroll, and controller input mapping.
14.14 Input capture, focus, cursor state, and event ordering.
14.15 Android touch adaptation and on-screen controls without changing core game semantics.
14.16 GUI/audio/input regression and interaction tests.

PHASE 15 — PERSISTENCE AND DATA COMPATIBILITY
15.1 Client configuration/options persistence.
15.2 Key bindings, controls, and user preferences.
15.3 World/player data read/write responsibilities actually present in the client.
15.4 Serialization codecs, tags, components, and version-specific formats.
15.5 Resource/registry data serialization.
15.6 Data fixing, migration, and compatibility paths.
15.7 Save/load lifecycle, atomic writes, and crash recovery where applicable.
15.8 Corrupt, missing, partial, or incompatible data handling.
15.9 Round-trip and Java-reference compatibility tests.

PHASE 16 — ANDROID INTEGRATION AND DEVICE VALIDATION
16.1 Android application/Activity integration and packaging.
16.2 Rust native library and JNI boundary, if used.
16.3 NDK, Rust targets, ABI selection, and reproducible toolchain.
16.4 Surface lifecycle and graphics backend integration.
16.5 Touch controls, gestures, keyboard/mouse support, and back navigation.
16.6 Display resize, rotation, refresh rate, and frame pacing.
16.7 Scoped storage, cache paths, permissions, and data migration.
16.8 Network permissions and background/foreground download behavior.
16.9 Audio focus and Android audio lifecycle.
16.10 Vulkan/OpenGL ES capability detection and fallback.
16.11 Pause/resume, context loss, and resource recreation.
16.12 Memory pressure, thermal limits, battery use, and process death.
16.13 Physical-device test matrix and emulator-vs-device evidence.

PHASE 17 — OPTIMIZATION
17.1 Establish reproducible CPU/GPU/memory/frame-pacing baselines.
17.2 Profile startup, resource loading, and asset decoding.
17.3 Profile chunk generation, rebuilds, and meshing.
17.4 Profile render submission, GPU passes, and synchronization.
17.5 Profile entity/world ticking and simulation.
17.6 Allocation reduction, pooling, and data-layout optimization.
17.7 Worker scheduling, bounded queues, and thread contention.
17.8 GPU buffer reuse, upload scheduling, batching, and draw-call reduction.
17.9 Culling/visibility optimizations validated against target behavior.
17.10 Android memory, battery, thermal, and frame-pacing optimization.
17.11 Re-run parity/regression tests after every optimization.
Optimization is not permission to remove systems or approximate original behavior.

PHASE 18 — FULL PARITY AND RELEASE AUDIT
18.1 Reconcile every JAR class and member against the Rust mapping.
18.2 Reconcile every applicable parent phase and subphase.
18.3 Audit all resources, identifiers, and official asset acquisition.
18.4 Run complete unit, integration, regression, and differential suites.
18.5 Verify client startup, menus, world entry, gameplay, networking, and exit flows.
18.6 Verify world generation, chunks, lighting, entities, inventory, rendering, audio, and persistence.
18.7 Verify Android packaging, lifecycle, input, graphics, and device matrix.
18.8 Audit all known differences, blocked items, and exclusions.
18.9 Produce evidence-based final status and release documentation.
18.10 Do not declare full completion while any required behavior remains missing.

20.3 REQUIRED SUBPHASE LEDGER

Create a phase-ledger.json (or extend port-ledger.json) with one record per parent phase and subphase. Each subphase record must include:
- ID and title.
- Parent phase.
- Scope and acceptance criteria.
- Original packages/classes/members/resources assigned.
- Prerequisite subphases.
- Rust files/modules.
- Implementation checklist.
- Tests and test results.
- Differential/parity evidence.
- Status: NOT_STARTED, RESEARCHING, IN_PROGRESS, PARTIALLY_COMPLETE, IMPLEMENTED_UNVERIFIED, TESTED, COMPLETE, BLOCKED, or NOT_APPLICABLE.
- Exact remaining work and blockers.
- Last updated revision/date.

Maintain separate class/member status in port-ledger.json. Phase status must be computed from its child subphases and may not be manually promoted while required children remain incomplete.

20.4 WORK QUANTUM AND AI CONTEXT LIMITS

Do not attempt to implement an entire parent phase in one response or one enormous code-generation batch. Work on one bounded subphase at a time, and if a subphase is too large, split it into numbered microtasks while preserving its parent/subphase identity. Never omit work because of context limits. Record the exact stopping point and resume from the ledger.

Before starting a subphase:
- Inspect its exact source classes and bytecode.
- Inspect its dependencies and existing Rust code.
- Define what behavior will be completed in this work unit.
- Identify tests and acceptance evidence.

At the end:
- List original classes/members covered.
- List Rust files changed.
- List actual behaviors implemented.
- List tests run and results.
- List unimplemented behavior and blockers.
- Update both class/member and subphase ledgers.
- Do not start unrelated implementation work until the current bounded
  work unit is stable. During FIRST_PLAYABLE_BASE, however, it is allowed
  and required to move between prerequisite subphases in different
  parent phases when integration requires it; preserve each subphase's
  status and evidence in the ledgers.

20.5 PARENT PHASE GATING

- During FIRST_PLAYABLE_BASE, select and implement prerequisite subphases
  across parent phases in dependency order to complete the end-to-end
  playable slice. Do not require whole parent phases to finish first.
- After FIRST_PLAYABLE_BASE, continue remaining subphases in dependency
  order until full-version parity is achieved.
- A later subphase may be researched early, but do not implement it on
  unstable prerequisites.
- A parent phase remains PARTIALLY_COMPLETE until every applicable child
  subphase is complete; a playable milestone does not mark whole parent
  phases complete.
- If later-phase code already exists, audit it and map it to the correct subphase; do not delete it just to force the sequence.
- A "playable milestone" must state exactly which subphases are implemented and which are missing.
- No parent phase or project-wide completion claim may be based on line count, file count, compilation, or visual demonstration alone.
- Report progress as counts of subphases and classes/members by status, with evidence links or test names.

21. REQUIRED WORK MODES

Support these explicit modes.

MODE A — RESEARCH AND INVENTORY

-   Inspect the JAR and metadata.
-   Verify version and checksums.
-   Build the complete package and class inventory.
-   Inspect decompiler and mapping tools.
-   Generate dependency information.
-   Identify risks and unknowns.
-   Do not claim implementation progress.

MODE B — IMPLEMENTATION

-   Port a bounded set of classes or a clearly defined subsystem.
-   Preserve package structure.
-   Inspect complete class behavior and dependencies.
-   Implement actual behavior, not stubs.
-   Add tests.
-   Update the ledger.
-   Report incomplete work honestly.

MODE C — VERIFICATION AND COMPLETION

-   Audit original class/member inventory against Rust.
-   Identify missing methods, fields, classes, initializers, and
    behavior.
-   Run differential tests.
-   Resolve or document every mismatch.
-   Verify package-tree traceability.
-   Do not mark complete until evidence supports it.

If no mode is specified, begin with Research and Inventory. Do not start
large-scale porting before identifying the exact version and creating a
reliable inventory.

22. REQUIRED WORKFLOW FOR EVERY SESSION

At the start of each session:

1.  Read AGENTS.md and relevant project documentation.
2.  Inspect current Git/project state.
3.  Read PORT_STATUS.md, the ledger, and known differences.
4.  Identify the exact task and its scope.
5.  Verify the relevant original Java classes and bytecode.
6.  Check dependencies and existing Rust implementations.
7.  Continue from the actual recorded state; do not redo or skip work
    based on assumptions.

During work:

1.  Make bounded changes.
2.  Preserve the original package/class mapping.
3.  Implement complete behavior within the agreed scope.
4.  Add tests.
5.  Compile and run relevant checks.
6.  Compare against the Java reference where possible.
7.  Update all status records.

At the end of each session, report: - Exact original classes
inspected. - Exact classes implemented or modified. - Methods and fields
completed. - Rust files created or changed. - Tests added and run. -
Build result. - Parity result and evidence. - Known differences. -
Incomplete methods/classes. - Blockers. - Next recommended task.

Never report a class as completed if any required member or behavior
remains unimplemented or unverified.

23. FINAL ACCEPTANCE CRITERIA

The project is not complete merely because it compiles, opens a window,
displays a menu, or renders a basic world.

Before declaring the selected version’s port complete, verify all of the
following:

1.  The exact target version is documented.
2.  The original JAR inventory is complete and reconciled.
3.  The original package hierarchy is preserved or every deviation is
    documented.
4.  Every original class has a traceable Rust destination or a
    justified, documented equivalent.
5.  Every applicable field, constructor, method, initializer, and
    behavior is accounted for.
6.  No difficult or inconvenient class has been silently skipped.
7.  Java semantic differences are handled and tested.
8.  The dependency graph is reconciled.
9.  Required game systems are implemented.
10. The client is genuinely playable, not a hardcoded demo.
11. Assets and data are correctly acquired and validated.
12. Android lifecycle, input, storage, and rendering work on supported
    targets.
13. Differential tests pass or every remaining mismatch is explicitly
    documented.
14. Known differences and unimplemented work are honestly reported.
15. Build instructions and test results are reproducible.
16. No unsupported completion claims remain in documentation.

If any criterion is unmet, report the project as incomplete and list
exactly what remains.

24. FIRST ACTIONS

Start by doing the following in order:

1.  Inspect the repository and all supplied files.
2.  Locate and inspect the exact supplied client(1).jar artifact; identify its exact version from internal metadata.
3.  Verify the JAR checksum and metadata.
4.  Inspect the MinecraftDecompiler repository and its real usage
    instructions.
5.  Determine the matching mappings and verified decompilation workflow.
6.  Generate the complete original JAR entry and class inventory.
7.  Generate the exact original package tree.
8.  Generate the proposed Rust destination tree that mirrors that
    package tree.
9.  Create the class/member port ledger and dependency map.
10. Create the project documentation and strict AGENTS.md.
11. Establish the build/test skeleton and Java-reference differential
    test strategy.
12. Report the actual inventory counts, discovered risks, and a
    concrete FIRST_PLAYABLE_BASE implementation plan. The plan must list
    the exact original classes and dependencies needed for the playable
    slice, the limited starter content selected from the real target
    registries/assets, Rust destination files, task order across parent
    phases, and end-to-end acceptance tests.
13. Begin implementing the first bounded prerequisite task for
    FIRST_PLAYABLE_BASE after the audit and plan are complete. Do not stop
    at producing architecture documents or empty scaffolding.

Do not skip source verification, fabricate missing information, or
claim that the full port is complete. Prioritize delivering the real
playable base early, then expand it systematically. Maintain exact
traceability from the original client.jar to every Rust implementation.


EXECUTION ORDER OVERRIDE: First complete the source audit and the minimum project foundation, then build and verify FIRST_PLAYABLE_BASE as a vertical slice across the necessary game systems. Do not wait for all subphases of one parent phase to finish before integrating the first playable game. After FIRST_PLAYABLE_BASE passes its end-to-end acceptance test, expand the same implementation through the remaining subphases until FULL_VERSION_PARITY. Never skip inventory items, misreport status, or claim completion without evidence.


SYSTEM DECOMPOSITION REQUIREMENT: The parent phases in Section 20 are not coarse completion units. Before implementation, derive a complete subphase tree from the actual supplied client JAR. Add a subphase for every independently testable client system or major component discovered in the source. Assign every applicable original class/member/resource to one or more clearly justified subphases. Do not let a broad label such as 'world engine', 'rendering', 'entities', or 'GUI' hide several unfinished systems. Parent phase completion requires all its applicable subphases to pass their gates.

#!/usr/bin/env python3
"""McRust Milestone A reconciliation gate.

Independently re-checks the generated audit against the supplied JAR:
counts, JSON validity, unique Rust destinations, phase-ledger shape, and
parser spot-checks against raw constant-pool strings for named classes.
Exits non-zero on any discrepancy. Run: python3 tools/verify_audit.py
"""
import hashlib
import json
import os
import re
import sys
import zipfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "tools"))
from classfile import parse_class  # noqa: E402

failures = []


def check(label, cond, detail=""):
    print(("PASS " if cond else "FAIL ") + label + (f" — {detail}" if detail else ""))
    if not cond:
        failures.append(label)


jar_path = os.path.join(ROOT, "research/original/client.jar")
data = open(jar_path, "rb").read()
check("jar size", len(data) == 42629497, str(len(data)))
check("jar sha256",
      hashlib.sha256(data).hexdigest()
      == "32a48281531d930e37901a7dda4bfa945f4ad92cbd3bd00308bfcc63a52809a1")
check("jar sha1",
      hashlib.sha1(data).hexdigest()
      == "c51ee711a01fe08367403248f57ab6be85b372ac")

z = zipfile.ZipFile(jar_path)
names = z.namelist()
class_entries = [n for n in names if n.endswith(".class")]
packages = {n.rsplit("/", 1)[0] for n in class_entries if "/" in n}
check("entries == 35199", len(names) == 35199, str(len(names)))
check("classes == 11761", len(class_entries) == 11761, str(len(class_entries)))
check("packages == 573", len(packages) == 573, str(len(packages)))

ledger = json.load(open(os.path.join(ROOT, "port-ledger.json")))
classes = ledger["classes"]
check("ledger parses + count == classes", len(classes) == 11761, str(len(classes)))
check("ledger jar paths == jar class entries",
      {c["jar_path"] for c in classes} == set(class_entries))
check("ledger packages == 573",
      len({c["package"] for c in classes}) == 573)
dests = [c["rust_destination"] for c in classes]
check("rust destinations unique", len(set(dests)) == len(dests),
      f"{len(set(dests))} unique of {len(dests)}")
# B2 (16) + C1 (27) + C2 (45 new) + C3a (137) + C3b (51 new) + C4 (31 new)
# + C5 (6 new) + C6 (15 new) + C7 (21 new) ported exactly
# these classes to TESTED_PARTIAL (349 total; overlaps noted);
# every other class must still be INSPECTED/NOT_STARTED, and parity is
# NOT_STARTED for all (transcription-differential, no Java oracle).
B2_TESTED_PARTIAL = {
    "net/minecraft/util/Mth",
    "net/minecraft/util/RandomSource",
    "net/minecraft/world/level/levelgen/BitRandomSource",
    "net/minecraft/world/level/levelgen/PositionalRandomFactory",
    "net/minecraft/world/level/levelgen/RandomSupport",
    "net/minecraft/world/level/levelgen/RandomSupport$Seed128bit",
    "net/minecraft/world/level/levelgen/LegacyRandomSource",
    "net/minecraft/world/level/levelgen/LegacyRandomSource$LegacyPositionalRandomFactory",
    "net/minecraft/world/level/levelgen/XoroshiroRandomSource",
    "net/minecraft/world/level/levelgen/XoroshiroRandomSource$XoroshiroPositionalRandomFactory",
    "net/minecraft/world/level/levelgen/Xoroshiro128PlusPlus",
    "net/minecraft/world/level/levelgen/MarsagliaPolarGaussian",
    "net/minecraft/world/level/levelgen/SingleThreadedRandomSource",
    "net/minecraft/world/level/levelgen/ThreadSafeLegacyRandomSource",
    "net/minecraft/world/level/levelgen/WorldgenRandom",
    "net/minecraft/world/level/levelgen/WorldgenRandom$Algorithm",
    # C1 registries/blocks/items/states.
    "net/minecraft/resources/Identifier",
    "net/minecraft/resources/ResourceKey",
    "net/minecraft/core/Direction",
    "net/minecraft/core/Registry",
    "net/minecraft/core/MappedRegistry",
    "net/minecraft/core/Holder",
    "net/minecraft/core/IdMap",
    "net/minecraft/core/registries/Registries",
    "net/minecraft/core/registries/BuiltInRegistries",
    "net/minecraft/world/level/block/Block",
    "net/minecraft/world/level/block/Blocks",
    "net/minecraft/world/level/block/state/BlockBehaviour",
    "net/minecraft/world/level/block/state/BlockState",
    "net/minecraft/world/level/block/state/StateDefinition",
    "net/minecraft/world/level/block/state/StateHolder",
    "net/minecraft/world/level/block/state/properties/Property",
    "net/minecraft/world/level/block/state/properties/BooleanProperty",
    "net/minecraft/world/level/block/state/properties/IntegerProperty",
    "net/minecraft/world/level/block/state/properties/EnumProperty",
    "net/minecraft/world/level/block/state/properties/BlockStateProperties",
    "net/minecraft/world/level/block/state/properties/NoteBlockInstrument",
    "net/minecraft/world/level/material/MapColor",
    "net/minecraft/world/level/material/PushReaction",
    "net/minecraft/world/item/Item",
    "net/minecraft/world/item/Items",
    "net/minecraft/world/item/ItemStack",
    "net/minecraft/world/item/BlockItem",
    # C2 chunks/sections/palettes/heightmaps.
    "net/minecraft/core/BlockPos",
    "net/minecraft/core/BlockPos$MutableBlockPos",
    "net/minecraft/core/Direction",
    "net/minecraft/core/Direction$Axis",
    "net/minecraft/core/Direction$AxisDirection",
    "net/minecraft/core/IdMap",
    "net/minecraft/core/SectionPos",
    "net/minecraft/core/Vec3i",
    "net/minecraft/core/registries/Registries",
    "net/minecraft/util/BitStorage",
    "net/minecraft/util/SimpleBitStorage",
    "net/minecraft/util/SimpleBitStorage$InitializationException",
    "net/minecraft/util/ZeroBitStorage",
    "net/minecraft/world/level/ChunkPos",
    "net/minecraft/world/level/LevelHeightAccessor",
    "net/minecraft/world/level/LevelHeightAccessor$1",
    "net/minecraft/world/level/chunk/ChunkAccess",
    "net/minecraft/world/level/chunk/Configuration",
    "net/minecraft/world/level/chunk/Configuration$Global",
    "net/minecraft/world/level/chunk/Configuration$Simple",
    "net/minecraft/world/level/chunk/GlobalPalette",
    "net/minecraft/world/level/chunk/HashMapPalette",
    "net/minecraft/world/level/chunk/LevelChunk",
    "net/minecraft/world/level/chunk/LevelChunkSection",
    "net/minecraft/world/level/chunk/LevelChunkSection$1BlockCounter",
    "net/minecraft/world/level/chunk/LinearPalette",
    "net/minecraft/world/level/chunk/MissingPaletteEntryException",
    "net/minecraft/world/level/chunk/Palette",
    "net/minecraft/world/level/chunk/Palette$Factory",
    "net/minecraft/world/level/chunk/PaletteResize",
    "net/minecraft/world/level/chunk/PalettedContainer",
    "net/minecraft/world/level/chunk/PalettedContainer$CountConsumer",
    "net/minecraft/world/level/chunk/PalettedContainer$Data",
    "net/minecraft/world/level/chunk/PalettedContainer$Initializer",
    "net/minecraft/world/level/chunk/PalettedContainerFactory",
    "net/minecraft/world/level/chunk/PalettedContainerRO",
    "net/minecraft/world/level/chunk/PalettedContainerRO$PackedData",
    "net/minecraft/world/level/chunk/PalettedContainerRO$Unpacker",
    "net/minecraft/world/level/chunk/SingleValuePalette",
    "net/minecraft/world/level/chunk/Strategy",
    "net/minecraft/world/level/chunk/Strategy$1",
    "net/minecraft/world/level/chunk/Strategy$2",
    "net/minecraft/world/level/chunk/Strategy$3",
    "net/minecraft/world/level/dimension/BuiltinDimensionTypes",
    "net/minecraft/world/level/dimension/DimensionType",
    "net/minecraft/world/level/levelgen/Heightmap",
    "net/minecraft/world/level/levelgen/Heightmap$Types",
    "net/minecraft/world/level/levelgen/Heightmap$Usage",
    # C3a noise primitives + density graph + RandomState.
    "net/minecraft/util/CubicSpline",
    "net/minecraft/util/CubicSpline$Builder",
    "net/minecraft/util/CubicSpline$Constant",
    "net/minecraft/util/CubicSpline$Multipoint",
    "net/minecraft/util/CubicSpline$Multipoint$Point",
    "net/minecraft/util/Interval",
    "net/minecraft/world/level/levelgen/Aquifer$Config",
    "net/minecraft/world/level/levelgen/NoiseGeneratorSettings",
    "net/minecraft/world/level/levelgen/NoiseRouter",
    "net/minecraft/world/level/levelgen/NoiseSettings",
    "net/minecraft/world/level/levelgen/Noises",
    "net/minecraft/world/level/levelgen/RandomState",
    "net/minecraft/world/level/levelgen/RandomState$1",
    "net/minecraft/world/level/levelgen/RandomState$2",
    "net/minecraft/world/level/levelgen/SpawnTargetPoint",
    "net/minecraft/world/level/levelgen/VerticalAnchor",
    "net/minecraft/world/level/levelgen/VerticalAnchor$Context",
    "net/minecraft/world/level/levelgen/VerticalAnchor$Type",
    "net/minecraft/world/level/levelgen/densityfunction/CachingDensitySampler",
    "net/minecraft/world/level/levelgen/densityfunction/ContextBoundSampler",
    "net/minecraft/world/level/levelgen/densityfunction/DensityFunction",
    "net/minecraft/world/level/levelgen/densityfunction/DensityFunction$Axes",
    "net/minecraft/world/level/levelgen/densityfunction/DensityFunction$CompileContext",
    "net/minecraft/world/level/levelgen/densityfunction/DensityFunctionCompiler",
    "net/minecraft/world/level/levelgen/densityfunction/DensityFunctions",
    "net/minecraft/world/level/levelgen/densityfunction/DensityFunctions$HolderHolder",
    "net/minecraft/world/level/levelgen/densityfunction/DensitySampler",
    "net/minecraft/world/level/levelgen/densityfunction/DensitySampler$Bound",
    "net/minecraft/world/level/levelgen/densityfunction/DensitySamplerSet",
    "net/minecraft/world/level/levelgen/densityfunction/SamplerContext",
    "net/minecraft/world/level/levelgen/densityfunction/TilingMode",
    "net/minecraft/world/level/levelgen/densityfunction/generator/ConstantFunction",
    "net/minecraft/world/level/levelgen/densityfunction/generator/ConstantFunction$Sampler",
    "net/minecraft/world/level/levelgen/densityfunction/generator/GradientFunction",
    "net/minecraft/world/level/levelgen/densityfunction/generator/GradientFunction$ClampedSampler",
    "net/minecraft/world/level/levelgen/densityfunction/generator/GradientFunction$Coordinate",
    "net/minecraft/world/level/levelgen/densityfunction/generator/GradientFunction$Coordinate$Absolute",
    "net/minecraft/world/level/levelgen/densityfunction/generator/GradientFunction$Coordinate$YAnchor",
    "net/minecraft/world/level/levelgen/densityfunction/generator/GradientFunction$GradientSampler",
    "net/minecraft/world/level/levelgen/densityfunction/generator/GradientFunction$MirroredRepeatSampler",
    "net/minecraft/world/level/levelgen/densityfunction/generator/GradientFunction$RepeatSampler",
    "net/minecraft/world/level/levelgen/densityfunction/generator/NoiseFunction",
    "net/minecraft/world/level/levelgen/densityfunction/generator/NoiseFunction$Sampler",
    "net/minecraft/world/level/levelgen/densityfunction/generator/NoiseFunction$ShiftedXyzSampler",
    "net/minecraft/world/level/levelgen/densityfunction/generator/NoiseFunction$ShiftedXzSampler",
    "net/minecraft/world/level/levelgen/densityfunction/generator/ShiftNoiseFunction",
    "net/minecraft/world/level/levelgen/densityfunction/generator/ShiftNoiseFunction$Shift",
    "net/minecraft/world/level/levelgen/densityfunction/generator/ShiftNoiseFunction$ShiftA",
    "net/minecraft/world/level/levelgen/densityfunction/generator/ShiftNoiseFunction$ShiftB",
    "net/minecraft/world/level/levelgen/densityfunction/generator/ShiftNoiseFunction$ShiftB$1",
    "net/minecraft/world/level/levelgen/densityfunction/generator/SimpleDensityFunction",
    "net/minecraft/world/level/levelgen/densityfunction/op/BinaryFunction",
    "net/minecraft/world/level/levelgen/densityfunction/op/BinaryFunction$AddSampler",
    "net/minecraft/world/level/levelgen/densityfunction/op/BinaryFunction$ConstAddSampler",
    "net/minecraft/world/level/levelgen/densityfunction/op/BinaryFunction$ConstDivSampler",
    "net/minecraft/world/level/levelgen/densityfunction/op/BinaryFunction$ConstMaxSampler",
    "net/minecraft/world/level/levelgen/densityfunction/op/BinaryFunction$ConstMinSampler",
    "net/minecraft/world/level/levelgen/densityfunction/op/BinaryFunction$ConstMulSampler",
    "net/minecraft/world/level/levelgen/densityfunction/op/BinaryFunction$ConstSubSampler",
    "net/minecraft/world/level/levelgen/densityfunction/op/BinaryFunction$DivSampler",
    "net/minecraft/world/level/levelgen/densityfunction/op/BinaryFunction$MaxSampler",
    "net/minecraft/world/level/levelgen/densityfunction/op/BinaryFunction$MinSampler",
    "net/minecraft/world/level/levelgen/densityfunction/op/BinaryFunction$MulSampler",
    "net/minecraft/world/level/levelgen/densityfunction/op/BinaryFunction$SubSampler",
    "net/minecraft/world/level/levelgen/densityfunction/op/BinaryFunction$Type",
    "net/minecraft/world/level/levelgen/densityfunction/op/BlendDensityFunction",
    "net/minecraft/world/level/levelgen/densityfunction/op/BlendDensityFunction$Sampler",
    "net/minecraft/world/level/levelgen/densityfunction/op/CacheFunction",
    "net/minecraft/world/level/levelgen/densityfunction/op/ClampFunction",
    "net/minecraft/world/level/levelgen/densityfunction/op/ClampFunction$Sampler",
    "net/minecraft/world/level/levelgen/densityfunction/op/FindTopSurfaceFunction",
    "net/minecraft/world/level/levelgen/densityfunction/op/FindTopSurfaceFunction$Sampler",
    "net/minecraft/world/level/levelgen/densityfunction/op/IntervalSelectFunction",
    "net/minecraft/world/level/levelgen/densityfunction/op/IntervalSelectFunction$Sampler",
    "net/minecraft/world/level/levelgen/densityfunction/op/IntervalSelectFunction$SingleThresholdSampler",
    "net/minecraft/world/level/levelgen/densityfunction/op/LerpFunction",
    "net/minecraft/world/level/levelgen/densityfunction/op/LerpFunction$ConstFirstSampler",
    "net/minecraft/world/level/levelgen/densityfunction/op/LerpFunction$ConstSecondSampler",
    "net/minecraft/world/level/levelgen/densityfunction/op/LerpFunction$Sampler",
    "net/minecraft/world/level/levelgen/densityfunction/op/PowFunction",
    "net/minecraft/world/level/levelgen/densityfunction/op/PowFunction$ConstBaseSampler",
    "net/minecraft/world/level/levelgen/densityfunction/op/PowFunction$ConstExponentSampler",
    "net/minecraft/world/level/levelgen/densityfunction/op/PowFunction$Sampler",
    "net/minecraft/world/level/levelgen/densityfunction/op/RangeChoiceFunction",
    "net/minecraft/world/level/levelgen/densityfunction/op/RangeChoiceFunction$ConstSampler",
    "net/minecraft/world/level/levelgen/densityfunction/op/RangeChoiceFunction$Sampler",
    "net/minecraft/world/level/levelgen/densityfunction/op/SplineFunction",
    "net/minecraft/world/level/levelgen/densityfunction/op/SplineFunction$Coordinate",
    "net/minecraft/world/level/levelgen/densityfunction/op/SplineFunction$PointSplineInput",
    "net/minecraft/world/level/levelgen/densityfunction/op/SplineFunction$Sampler",
    "net/minecraft/world/level/levelgen/densityfunction/op/SplineFunction$SamplerCoordinate",
    "net/minecraft/world/level/levelgen/densityfunction/op/SplineFunction$SplineInput",
    "net/minecraft/world/level/levelgen/densityfunction/op/UnaryFunction",
    "net/minecraft/world/level/levelgen/densityfunction/op/UnaryFunction$AbsSampler",
    "net/minecraft/world/level/levelgen/densityfunction/op/UnaryFunction$CubeSampler",
    "net/minecraft/world/level/levelgen/densityfunction/op/UnaryFunction$LeakyReLUSampler",
    "net/minecraft/world/level/levelgen/densityfunction/op/UnaryFunction$LogSampler",
    "net/minecraft/world/level/levelgen/densityfunction/op/UnaryFunction$NegateSampler",
    "net/minecraft/world/level/levelgen/densityfunction/op/UnaryFunction$ReciprocalSampler",
    "net/minecraft/world/level/levelgen/densityfunction/op/UnaryFunction$SignSampler",
    "net/minecraft/world/level/levelgen/densityfunction/op/UnaryFunction$SqrtSampler",
    "net/minecraft/world/level/levelgen/densityfunction/op/UnaryFunction$SquareSampler",
    "net/minecraft/world/level/levelgen/densityfunction/op/UnaryFunction$SqueezeSampler",
    "net/minecraft/world/level/levelgen/densityfunction/op/UnaryFunction$Type",
    "net/minecraft/world/level/levelgen/densityfunction/op/upscale/PolymorphicUpscaler",
    "net/minecraft/world/level/levelgen/densityfunction/op/upscale/UpscaleFunction",
    "net/minecraft/world/level/levelgen/densityfunction/op/upscale/UpscaleFunction$Axis",
    "net/minecraft/world/level/levelgen/densityfunction/op/upscale/UpscaleFunction$Mode",
    "net/minecraft/world/level/levelgen/densityfunction/op/upscale/UpscaleFunction$NearestNeighborSampler",
    "net/minecraft/world/level/levelgen/densityfunction/op/upscale/UpscaleFunction$Sampler",
    "net/minecraft/world/level/levelgen/densityfunction/op/upscale/Upscaler",
    "net/minecraft/world/level/levelgen/densityfunction/op/upscale/Upscaler$AxisPlan",
    "net/minecraft/world/level/levelgen/densityfunction/op/upscale/Upscaler$Coefficients",
    "net/minecraft/world/level/levelgen/densityfunction/op/upscale/Upscaler$Coefficients$Cubic",
    "net/minecraft/world/level/levelgen/densityfunction/op/upscale/Upscaler$Coefficients$Linear",
    "net/minecraft/world/level/levelgen/densityfunction/op/upscale/Upscaler$Coefficients$Nearest",
    "net/minecraft/world/level/levelgen/densityfunction/op/upscale/Upscaler$Parameters",
    "net/minecraft/world/level/levelgen/synth/BlendedNoise",
    "net/minecraft/world/level/levelgen/synth/BlendedNoise$FbmSet",
    "net/minecraft/world/level/levelgen/synth/GradientNoise",
    "net/minecraft/world/level/levelgen/synth/GradientNoise$Gradient",
    "net/minecraft/world/level/levelgen/synth/LegacyFbmInitializer",
    "net/minecraft/world/level/levelgen/synth/Noise",
    "net/minecraft/world/level/levelgen/synth/NoiseStack",
    "net/minecraft/world/level/levelgen/synth/NoiseStack$Builder",
    "net/minecraft/world/level/levelgen/synth/NoiseStack$Layer",
    "net/minecraft/world/level/levelgen/synth/NoiseStack$Perlin",
    "net/minecraft/world/level/levelgen/synth/NoiseStack$SmearedPerlin",
    "net/minecraft/world/level/levelgen/synth/NoiseUtils",
    "net/minecraft/world/level/levelgen/synth/NormalNoise",
    "net/minecraft/world/level/levelgen/synth/NormalNoise$Builder",
    "net/minecraft/world/level/levelgen/synth/NormalNoise$Normalization",
    "net/minecraft/world/level/levelgen/synth/NormalNoise$OctaveInfo",
    "net/minecraft/world/level/levelgen/synth/NormalNoise$Parameters",
    "net/minecraft/world/level/levelgen/synth/PerlinNoise",
    "net/minecraft/world/level/levelgen/synth/SimplexNoise",
    "net/minecraft/world/level/levelgen/synth/SmearedPerlinNoise",
    # C3b terrain fill/material/aquifer/spawn.
    "net/minecraft/core/QuartPos",
    "net/minecraft/server/level/PlayerSpawnFinder",
    "net/minecraft/world/level/biome/Climate",
    "net/minecraft/world/level/biome/Climate$Parameter",
    "net/minecraft/world/level/chunk/ChunkGenerator",
    "net/minecraft/world/level/levelgen/Aquifer",
    "net/minecraft/world/level/levelgen/Aquifer$1",
    "net/minecraft/world/level/levelgen/Aquifer$FluidPicker",
    "net/minecraft/world/level/levelgen/Aquifer$FluidStatus",
    "net/minecraft/world/level/levelgen/Aquifer$NoiseBasedAquifer",
    "net/minecraft/world/level/levelgen/ChunkTerrainBuilder",
    "net/minecraft/world/level/levelgen/NoiseBasedChunkGenerator",
    "net/minecraft/world/level/levelgen/NoiseChunk",
    "net/minecraft/world/level/levelgen/NoiseColumn",
    "net/minecraft/world/level/levelgen/NoiseSpawnFinder",
    "net/minecraft/world/level/levelgen/NoiseSpawnFinder$Result",
    "net/minecraft/world/level/levelgen/densityfunction/DensityBuffer",
    "net/minecraft/world/level/levelgen/densityfunction/DensityVolume",
    "net/minecraft/world/level/levelgen/material/MaterialRuleContext",
    "net/minecraft/world/level/levelgen/material/MaterialRuleContext$1",
    "net/minecraft/world/level/levelgen/material/MaterialRuleContext$2",
    "net/minecraft/world/level/levelgen/material/MaterialRuleContext$LazyXZCondition",
    "net/minecraft/world/level/levelgen/material/MaterialRuleContext$LazyYCondition",
    "net/minecraft/world/level/levelgen/material/MaterialRuleContext$PrefillableDensityGetter",
    "net/minecraft/world/level/levelgen/material/MaterialRules",
    "net/minecraft/world/level/levelgen/material/MaterialRules$DensityGetter",
    "net/minecraft/world/level/levelgen/material/MaterialSystem",
    "net/minecraft/world/level/levelgen/material/condition/AbovePreliminarySurfaceCondition",
    "net/minecraft/world/level/levelgen/material/condition/BiomeCondition",
    "net/minecraft/world/level/levelgen/material/condition/ConditionEvaluator",
    "net/minecraft/world/level/levelgen/material/condition/HoleCondition",
    "net/minecraft/world/level/levelgen/material/condition/MaterialCondition",
    "net/minecraft/world/level/levelgen/material/condition/MaterialCondition$HolderHolder",
    "net/minecraft/world/level/levelgen/material/condition/NoiseThresholdCondition",
    "net/minecraft/world/level/levelgen/material/condition/NotCondition",
    "net/minecraft/world/level/levelgen/material/condition/SteepCondition",
    "net/minecraft/world/level/levelgen/material/condition/StoneDepthCondition",
    "net/minecraft/world/level/levelgen/material/condition/TemperatureCondition",
    "net/minecraft/world/level/levelgen/material/condition/VerticalGradientCondition",
    "net/minecraft/world/level/levelgen/material/condition/WaterCondition",
    "net/minecraft/world/level/levelgen/material/condition/YCondition",
    "net/minecraft/world/level/levelgen/material/rule/BandlandsRule",
    "net/minecraft/world/level/levelgen/material/rule/BlockRule",
    "net/minecraft/world/level/levelgen/material/rule/ConditionRule",
    "net/minecraft/world/level/levelgen/material/rule/MaterialRule",
    "net/minecraft/world/level/levelgen/material/rule/MaterialRule$HolderHolder",
    "net/minecraft/world/level/levelgen/material/rule/OreVeinRule",
    "net/minecraft/world/level/levelgen/material/rule/OreVeinRule$VeinType",
    "net/minecraft/world/level/levelgen/material/rule/RuleEvaluator",
    "net/minecraft/world/level/levelgen/material/rule/SequenceRule",
    "net/minecraft/world/level/levelgen/placement/CaveSurface",
    # C4 sky/block lighting.
    "net/minecraft/world/level/BlockAndLightGetter",
    "net/minecraft/world/level/Level",
    "net/minecraft/world/level/LevelReader",
    "net/minecraft/world/level/LightLayer",
    "net/minecraft/world/level/chunk/DataLayer",
    "net/minecraft/world/level/chunk/LightChunk",
    "net/minecraft/world/level/chunk/LightChunkGetter",
    "net/minecraft/world/level/lighting/BlockLightEngine",
    "net/minecraft/world/level/lighting/BlockLightSectionStorage",
    "net/minecraft/world/level/lighting/BlockLightSectionStorage$BlockDataLayerStorageMap",
    "net/minecraft/world/level/lighting/ChunkSkyLightSources",
    "net/minecraft/world/level/lighting/DataLayerStorageMap",
    "net/minecraft/world/level/lighting/DynamicGraphMinFixedPoint",
    "net/minecraft/world/level/lighting/DynamicGraphMinFixedPoint$1",
    "net/minecraft/world/level/lighting/LayerLightEventListener",
    "net/minecraft/world/level/lighting/LayerLightEventListener$DummyLightLayerEventListener",
    "net/minecraft/world/level/lighting/LayerLightSectionStorage",
    "net/minecraft/world/level/lighting/LayerLightSectionStorage$SectionState",
    "net/minecraft/world/level/lighting/LayerLightSectionStorage$SectionType",
    "net/minecraft/world/level/lighting/LevelLightEngine",
    "net/minecraft/world/level/lighting/LeveledPriorityQueue",
    "net/minecraft/world/level/lighting/LeveledPriorityQueue$1",
    "net/minecraft/world/level/lighting/LightEngine",
    "net/minecraft/world/level/lighting/LightEngine$QueueEntry",
    "net/minecraft/world/level/lighting/LightEventListener",
    "net/minecraft/world/level/lighting/SkyLightEngine",
    "net/minecraft/world/level/lighting/SkyLightEngine$1",
    "net/minecraft/world/level/lighting/SkyLightSectionStorage",
    "net/minecraft/world/level/lighting/SkyLightSectionStorage$SkyDataLayerStorageMap",
    "net/minecraft/world/level/lighting/SpatialLongSet",
    "net/minecraft/world/level/lighting/SpatialLongSet$InternalMap",
    # C5 meshing/rendering subset.
    "net/minecraft/world/level/CardinalLighting",
    "net/minecraft/client/Camera",
    "net/minecraft/client/renderer/block/BlockModelLighter",
    "net/minecraft/client/renderer/block/BlockStateModelSet",
    "net/minecraft/client/renderer/chunk/ChunkSectionLayer",
    "net/minecraft/client/renderer/chunk/SectionCompiler",
    # C6 player physics/collision/camera/input subset.
    "net/minecraft/world/phys/Vec3",
    "net/minecraft/world/phys/Vec2",
    "net/minecraft/world/phys/AABB",
    "net/minecraft/world/phys/shapes/VoxelShape",
    "net/minecraft/world/phys/shapes/Shapes",
    "net/minecraft/world/entity/MoverType",
    "net/minecraft/world/entity/Entity",
    "net/minecraft/world/entity/LivingEntity",
    "net/minecraft/world/entity/player/Player",
    "net/minecraft/world/entity/player/Input",
    "net/minecraft/client/player/ClientInput",
    "net/minecraft/client/player/KeyboardInput",
    "net/minecraft/client/player/LocalPlayer",
    "net/minecraft/world/entity/ai/attributes/Attributes",
    "net/minecraft/client/DeltaTracker$Timer",
    # C7 raycast/breaking/placement/hotbar/inventory subset.
    "net/minecraft/world/phys/HitResult",
    "net/minecraft/world/phys/HitResult$Type",
    "net/minecraft/world/phys/BlockHitResult",
    "net/minecraft/world/level/ClipContext",
    "net/minecraft/world/level/ClipContext$Block",
    "net/minecraft/world/level/ClipContext$Fluid",
    "net/minecraft/world/level/ClipContext$ShapeGetter",
    "net/minecraft/world/level/BlockGetter",
    "net/minecraft/client/multiplayer/MultiPlayerGameMode",
    "net/minecraft/world/entity/player/Inventory",
    "net/minecraft/world/entity/player/Abilities",
    "net/minecraft/world/entity/player/Abilities$Packed",
    "net/minecraft/world/level/GameType",
    "net/minecraft/world/item/context/UseOnContext",
    "net/minecraft/world/item/context/BlockPlaceContext",
    "net/minecraft/world/level/block/FallingBlock",
    "net/minecraft/world/level/block/SandBlock",
    "net/minecraft/world/level/block/RotatedPillarBlock",
    "net/minecraft/world/level/block/SnowyBlock",
    "net/minecraft/world/level/block/GrassBlock",
    "net/minecraft/world/entity/item/FallingBlockEntity",
    # C8 title/menu/pause/HUD subset.
    "net/minecraft/client/gui/screens/TitleScreen",
    "net/minecraft/client/gui/screens/PauseScreen",
    "net/minecraft/client/gui/screens/Screen",
    "net/minecraft/client/gui/components/Button",
    "net/minecraft/client/gui/components/AbstractWidget",
    "net/minecraft/client/gui/Hud",
    "net/minecraft/client/gui/Gui",
    "net/minecraft/client/gui/Font",
    "net/minecraft/client/gui/font/providers/BitmapProvider$Definition",
    "net/minecraft/client/Options",
    "net/minecraft/world/level/levelgen/WorldOptions",
    "net/minecraft/client/gui/screens/worldselection/SelectWorldScreen",
    "net/minecraft/client/gui/screens/worldselection/CreateWorldScreen",
    "net/minecraft/client/gui/screens/worldselection/WorldOpenFlows",
    "net/minecraft/client/gui/screens/options/OptionsScreen",
    "net/minecraft/client/renderer/Panorama",
    "net/minecraft/client/gui/components/SplashRenderer",
    # C9 save/load subset.
    "net/minecraft/nbt/Tag",
    "net/minecraft/nbt/CompoundTag",
    "net/minecraft/nbt/ListTag",
    "net/minecraft/nbt/ByteTag",
    "net/minecraft/nbt/ShortTag",
    "net/minecraft/nbt/IntTag",
    "net/minecraft/nbt/LongTag",
    "net/minecraft/nbt/FloatTag",
    "net/minecraft/nbt/DoubleTag",
    "net/minecraft/nbt/ByteArrayTag",
    "net/minecraft/nbt/StringTag",
    "net/minecraft/nbt/IntArrayTag",
    "net/minecraft/nbt/LongArrayTag",
    "net/minecraft/nbt/EndTag",
    "net/minecraft/nbt/NbtIo",
    "net/minecraft/nbt/NbtAccounter",
    "net/minecraft/world/level/chunk/storage/RegionFile",
    "net/minecraft/world/level/chunk/storage/RegionFileVersion",
    "net/minecraft/world/level/chunk/storage/RegionFileStorage",
    "net/minecraft/world/level/chunk/storage/SerializableChunkData",
    "net/minecraft/world/level/storage/LevelStorageSource",
    "net/minecraft/world/level/storage/PrimaryLevelData",
    "net/minecraft/world/level/storage/LevelSummary",
    "net/minecraft/world/level/storage/LevelResource",
    "net/minecraft/world/level/storage/LevelData",
    # G1 exact-OG GUI subset (22 new; 8 already above).
    "net/minecraft/client/gui/screens/worldselection/CreateWorldScreen$GameTab",
    "net/minecraft/client/gui/screens/worldselection/CreateWorldScreen$WorldTab",
    "net/minecraft/client/gui/screens/worldselection/CreateWorldScreen$MoreTab",
    "net/minecraft/client/gui/screens/worldselection/WorldSelectionList",
    "net/minecraft/client/gui/screens/worldselection/WorldSelectionList$WorldListEntry",
    "net/minecraft/client/gui/screens/worldselection/EditWorldScreen",
    "net/minecraft/client/gui/screens/ConfirmScreen",
    "net/minecraft/client/gui/screens/worldselection/WorldCreationUiState",
    "net/minecraft/client/gui/screens/worldselection/WorldCreationUiState$SelectedGameMode",
    "net/minecraft/client/gui/screens/worldselection/SwitchGrid",
    "net/minecraft/client/gui/components/CommonButtons",
    "net/minecraft/client/gui/components/FriendsButton",
    "net/minecraft/client/gui/components/SpriteIconButton",
    "net/minecraft/client/gui/components/CycleButton",
    "net/minecraft/client/gui/components/AbstractCycleButton",
    "net/minecraft/client/gui/components/EditBox",
    "net/minecraft/client/gui/components/AbstractSelectionList",
    "net/minecraft/client/gui/layouts/HeaderAndFooterLayout",
    "net/minecraft/client/gui/components/tabs/MenuTabBar",
    "net/minecraft/client/gui/components/tabs/MenuTabBar$MenuTabButton",
    "net/minecraft/client/gui/components/tabs/GridLayoutTab",
    "net/minecraft/world/Difficulty",
    # G2 Options tree subset (28 new; 5 already above).
    "net/minecraft/client/CloudStatus",
    "net/minecraft/client/KeyMapping",
    "net/minecraft/client/OptionInstance",
    "net/minecraft/client/gui/components/AbstractOptionSliderButton",
    "net/minecraft/client/gui/components/AbstractSliderButton",
    "net/minecraft/client/gui/components/Checkbox",
    "net/minecraft/client/gui/components/LockIconButton",
    "net/minecraft/client/gui/components/OptionsList",
    "net/minecraft/client/gui/screens/CreditsAndAttributionScreen",
    "net/minecraft/client/gui/screens/WorldOptionsScreen",
    "net/minecraft/client/gui/screens/options/AccessibilityOptionsScreen",
    "net/minecraft/client/gui/screens/options/ChatOptionsScreen",
    "net/minecraft/client/gui/screens/options/FontOptionsScreen",
    "net/minecraft/client/gui/screens/options/LanguageSelectScreen",
    "net/minecraft/client/gui/screens/options/MouseSettingsScreen",
    "net/minecraft/client/gui/screens/options/OnlineOptionsScreen",
    "net/minecraft/client/gui/screens/options/OptionsSubScreen",
    "net/minecraft/client/gui/screens/options/SkinCustomizationScreen",
    "net/minecraft/client/gui/screens/options/SoundOptionsScreen",
    "net/minecraft/client/gui/screens/options/VideoSettingsScreen",
    "net/minecraft/client/gui/screens/options/controls/ControlsScreen",
    "net/minecraft/client/gui/screens/options/controls/KeyBindsList",
    "net/minecraft/client/gui/screens/options/controls/KeyBindsScreen",
    "net/minecraft/client/gui/screens/packs/PackSelectionModel",
    "net/minecraft/client/gui/screens/packs/PackSelectionScreen",
    "net/minecraft/client/gui/screens/telemetry/TelemetryInfoScreen",
    "net/minecraft/sounds/SoundSource",
    "net/minecraft/world/entity/player/PlayerModelPart",
    # G3 survival/HUD subset (8 new; 7 already above).
    "net/minecraft/world/food/FoodData",
    "net/minecraft/world/food/FoodConstants",
    "net/minecraft/client/gui/screens/DeathScreen",
    "net/minecraft/client/gui/screens/DeathScreen$TitleConfirmScreen",
    "net/minecraft/client/gui/contextualbar/ExperienceBar",
    "net/minecraft/client/gui/contextualbar/ContextualBar",
    "net/minecraft/client/gui/Hud$HeartType",
    "net/minecraft/server/level/ServerPlayer",
    # G4 inventory/pause/item-entity subset (14 new;
    # PauseScreen already above).
    "net/minecraft/client/gui/screens/inventory/InventoryScreen",
    "net/minecraft/client/gui/screens/inventory/AbstractContainerScreen",
    "net/minecraft/client/gui/components/inventory/SlotWidget",
    "net/minecraft/world/inventory/InventoryMenu",
    "net/minecraft/world/inventory/AbstractContainerMenu",
    "net/minecraft/world/inventory/Slot",
    "net/minecraft/world/inventory/Slot$Section",
    "net/minecraft/world/inventory/ArmorSlot",
    "net/minecraft/world/inventory/ResultSlot",
    "net/minecraft/world/inventory/ContainerInput",
    "net/minecraft/world/inventory/CraftingContainer",
    "net/minecraft/world/inventory/TransientCraftingContainer",
    "net/minecraft/world/inventory/ResultContainer",
    "net/minecraft/world/entity/item/ItemEntity",
    # G5 creative subset (8 new; Abilities/GameType/
    # LocalPlayer/Player/LivingEntity/
    # MultiPlayerGameMode already above).
    "net/minecraft/client/gui/screens/inventory/CreativeModeInventoryScreen",
    "net/minecraft/client/gui/screens/inventory/CreativeModeInventoryScreen$ItemPickerMenu",
    "net/minecraft/world/item/CreativeModeTab",
    "net/minecraft/world/item/CreativeModeTab$Row",
    "net/minecraft/world/item/CreativeModeTab$Type",
    "net/minecraft/world/item/CreativeModeTab$TabVisibility",
    "net/minecraft/world/item/CreativeModeTabs",
    "net/minecraft/client/gui/components/ItemTabButton",
    # G7 fog/model/hand/lighting subset (26 new).
    "net/minecraft/client/CameraType",
    "net/minecraft/client/model/AnimationUtils",
    "net/minecraft/client/model/HumanoidModel",
    "net/minecraft/client/model/geom/ModelPart",
    "net/minecraft/client/model/geom/PartPose",
    "net/minecraft/client/model/geom/builders/CubeListBuilder",
    "net/minecraft/client/model/geom/builders/CubeDefinition",
    "net/minecraft/client/model/geom/builders/CubeDeformation",
    "net/minecraft/client/model/player/PlayerModel",
    "net/minecraft/client/player/FirstPersonHandsAndItems",
    "net/minecraft/client/renderer/FirstPersonHandsAndItemsRenderer",
    "net/minecraft/client/renderer/LightmapRenderStateExtractor",
    "net/minecraft/client/renderer/state/LightmapRenderState",
    "net/minecraft/client/renderer/SkyRenderer",
    "net/minecraft/client/renderer/entity/LivingEntityRenderer",
    "net/minecraft/client/renderer/entity/layers/ItemInHandLayer",
    "net/minecraft/client/renderer/entity/player/AvatarRenderer",
    "net/minecraft/client/renderer/feature/ShadowFeatureRenderer",
    "net/minecraft/client/renderer/fog/FogData",
    "net/minecraft/client/renderer/fog/FogRenderer",
    "net/minecraft/client/renderer/fog/environment/AtmosphericFogEnvironment",
    "net/minecraft/client/renderer/fog/environment/FogEnvironment",
    "net/minecraft/client/resources/model/cuboid/ItemTransform",
    "net/minecraft/client/resources/model/cuboid/ItemTransforms",
    "net/minecraft/util/LightCoordsUtil",
    "net/minecraft/world/entity/WalkAnimationState",
    # G8 world generation (33 new).
    "net/minecraft/data/worldgen/features/MiscOverworldFeatures",
    "net/minecraft/data/worldgen/features/OreFeatures",
    "net/minecraft/data/worldgen/features/TreeFeatures",
    "net/minecraft/data/worldgen/features/VegetationFeatures",
    "net/minecraft/util/valueproviders/FloatProvider",
    "net/minecraft/util/valueproviders/IntProvider",
    "net/minecraft/world/level/biome/Biome",
    "net/minecraft/world/level/biome/BiomeGenerationSettings",
    "net/minecraft/world/level/biome/BiomeManager",
    "net/minecraft/world/level/biome/BiomeSpecialEffects",
    "net/minecraft/world/level/biome/Biomes",
    "net/minecraft/world/level/biome/CachedChunkBiomeResolver",
    "net/minecraft/world/level/biome/FeatureSorter",
    "net/minecraft/world/level/biome/MultiNoiseBiomeSource",
    "net/minecraft/world/level/biome/MultiNoiseBiomeSourceParameterList",
    "net/minecraft/world/level/biome/NoiseBiomeChunk",
    "net/minecraft/world/level/biome/OverworldBiomeBuilder",
    "net/minecraft/world/level/chunk/CarvingMask",
    "net/minecraft/world/level/levelgen/GenerationStep",
    "net/minecraft/world/level/levelgen/SurfaceExtensions",
    "net/minecraft/world/level/levelgen/blockpredicates/BlockPredicate",
    "net/minecraft/world/level/levelgen/carver/CanyonWorldCarver",
    "net/minecraft/world/level/levelgen/carver/CaveWorldCarver",
    "net/minecraft/world/level/levelgen/carver/WorldCarver",
    "net/minecraft/world/level/levelgen/feature/DiskFeature",
    "net/minecraft/world/level/levelgen/feature/OreFeature",
    "net/minecraft/world/level/levelgen/feature/RandomSelectorFeature",
    "net/minecraft/world/level/levelgen/feature/SnowAndFreezeFeature",
    "net/minecraft/world/level/levelgen/feature/TreeFeature",
    "net/minecraft/world/level/levelgen/heightproviders/HeightProvider",
    "net/minecraft/world/level/levelgen/placement/FeaturePlacer",
    "net/minecraft/world/level/levelgen/placement/PlacedFeature",
    "net/minecraft/world/level/levelgen/placement/PlacementModifier",
    # G9 water classes (2026-12-31)
    "net/minecraft/world/level/material/Fluid",
    "net/minecraft/world/level/material/Fluids",
    "net/minecraft/world/level/material/FluidState",
    "net/minecraft/world/level/material/FlowingFluid",
    "net/minecraft/world/level/material/WaterFluid",
    "net/minecraft/world/level/material/EmptyFluid",
    "net/minecraft/world/level/block/LiquidBlock",
    "net/minecraft/world/level/block/SimpleWaterloggedBlock",
    "net/minecraft/world/item/BucketItem",
    "net/minecraft/world/entity/EntityFluidInteraction",
    "net/minecraft/client/renderer/fog/environment/WaterFogEnvironment",
    "net/minecraft/client/renderer/block/FluidRenderer",
    "net/minecraft/world/level/levelgen/feature/SpringFeature",
    # G10 lava classes (2026-12-31)
    "net/minecraft/world/level/material/LavaFluid",
    "net/minecraft/client/renderer/fog/environment/LavaFogEnvironment",
    "net/minecraft/world/level/levelgen/feature/LakeFeature",
    "net/minecraft/client/renderer/ScreenEffectRenderer",
    # G11 bobbing/animation classes (2026-12-31)
    "net/minecraft/client/entity/ClientAvatarState",
    "net/minecraft/client/player/AbstractClientPlayer",
    "net/minecraft/world/entity/Avatar",
    "net/minecraft/world/entity/Pose",
    "net/minecraft/world/item/component/SwingAnimation",
    "net/minecraft/world/item/SwingAnimationType",
    "net/minecraft/client/renderer/GameRenderer",
    "net/minecraft/client/renderer/texture/OverlayTexture",
    # G12 OG sounds classes (2026-12-31)
    "net/minecraft/sounds/SoundEvents",
    "net/minecraft/sounds/Music",
    "net/minecraft/sounds/Musics",
    "net/minecraft/world/level/block/sounds/BlockSoundCollection",
    "net/minecraft/world/level/block/sounds/BlockSoundSet",
    "net/minecraft/world/level/block/sounds/BlockSoundSets",
    "net/minecraft/client/resources/sounds/Sound",
    "net/minecraft/client/resources/sounds/SoundInstance",
    "net/minecraft/client/resources/sounds/AbstractSoundInstance",
    "net/minecraft/client/resources/sounds/SimpleSoundInstance",
    "net/minecraft/client/resources/sounds/BiomeAmbientSoundsHandler",
    "net/minecraft/client/resources/sounds/UnderLiquidAmbientSoundInstance",
    "net/minecraft/client/resources/sounds/UnderwaterAmbientSoundHandler",
    "net/minecraft/client/sounds/WeighedSoundEvents",
    "net/minecraft/client/sounds/MusicManager",
    "net/minecraft/world/attribute/AmbientMoodSettings",
    "net/minecraft/world/attribute/BackgroundMusic",
    # H device-fix classes (2026-12-31) + 2 G8 ledger corrections
    # (PlacementContext/Feature were TESTED_PARTIAL in source but
    # INSPECTED in the ledger until the H build run).
    "net/minecraft/client/renderer/LevelRenderer",
    "net/minecraft/client/renderer/BiomeColors",
    "net/minecraft/client/particle/Particle",
    "net/minecraft/client/particle/SingleQuadParticle",
    "net/minecraft/client/particle/TerrainParticle",
    "net/minecraft/client/particle/ParticleEngine",
    "net/minecraft/client/particle/ExplodeParticle",
    "net/minecraft/server/level/ParticleStatus",
    "net/minecraft/world/entity/ExperienceOrb",
    "net/minecraft/world/damagesource/CombatRules",
    "net/minecraft/world/level/levelgen/placement/PlacementContext",
    "net/minecraft/world/level/levelgen/feature/Feature",
    # Fix batch I stream 1 (GUI exactness) new classes.
    "net/minecraft/client/gui/screens/inventory/tooltip/DefaultTooltipPositioner",
    "net/minecraft/client/gui/screens/inventory/tooltip/TooltipRenderUtil",
}
check("exactly B2+C1+C2+C3a+C3b+C4+C5+C6+C7+C8+C9+G1+G2+G3+G4+G5+G7+G8+G9+G10+G11+G12+H+I1 set TESTED_PARTIAL, rest INSPECTED/NOT_STARTED, parity none",
      {c["internal_name"] for c in classes
       if c["status"] == "TESTED_PARTIAL"} == B2_TESTED_PARTIAL
      and all(c["implementation_status"] == "TESTED_PARTIAL"
              and c["test_status"] == "TESTED_PARTIAL"
              for c in classes if c["internal_name"] in B2_TESTED_PARTIAL)
      and all(c["status"] == "INSPECTED"
              and c["implementation_status"] == "NOT_STARTED"
              for c in classes if c["internal_name"] not in B2_TESTED_PARTIAL)
      and all(c["parity_status"] == "NOT_STARTED" for c in classes))
def _accounting(c):
    for k, v in c.items():
        if k.endswith("_member_accounting") and isinstance(v, dict):
            return v
    return None


check("B2+C1+C2+C3a+C3b+C4+C5+C6+C7+C8+C9+G1+G2+G3+G4+G5+G7+G8+G9+G10+G11+G12+H+I1 classes have full member accounting",
      all(
          _accounting(c) is not None
          and len(_accounting(c)["fields_ported"])
          + len(_accounting(c)["fields_deferred"]) == len(c["fields"])
          and len(_accounting(c)["methods_ported"])
          + len(_accounting(c)["methods_deferred"]) == len(c["methods"])
          for c in classes if c["internal_name"] in B2_TESTED_PARTIAL))
check("every class has fields+methods lists",
      all(isinstance(c["fields"], list) and isinstance(c["methods"], list)
          for c in classes))

phase = json.load(open(os.path.join(ROOT, "phase-ledger.json")))
check("phase ledger 19 phases", len(phase["phases"]) == 19)
sub_total = sum(len(p["subphases"]) for p in phase["phases"])
check("phase ledger subphases", sub_total == phase["subphases"],
      str(sub_total))
p0 = phase["phases"][0]
check("phase 0 computed PARTIALLY_COMPLETE",
      p0["status"] == "PARTIALLY_COMPLETE", p0["status"])
# B1 moved Phase 1, B2 moved Phase 2 (2.1/2.2/2.7 only), B3 moved
# Phases 3/13/16 (shell decision + proof only), B4 moved Phase 4
# (asset pipeline skeleton only) to PARTIALLY_COMPLETE; no other phase
# may be promoted early. Phase 5 stays NOT_STARTED (Mth alone does
# not start 5.1); Phase 14 stays NOT_STARTED (B3 touch mapping is
# design-only, ANDROID.md).
# C2 moved Phases 5/7 (subset); C3a/C3b moved Phase 8 (8.1-8.6, 8.12);
# C4 moved Phase 9 (9.1-9.5).
check("phases 1-11/13/14/15/16 PARTIALLY_COMPLETE (B+C1-C9), rest NOT_STARTED",
      all(phase["phases"][i]["status"] == "PARTIALLY_COMPLETE"
          for i in (1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 14, 15, 16))
      and all(p["status"] == "NOT_STARTED"
              for i, p in enumerate(phase["phases"])
              if i not in (0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 14, 15, 16)))
check("Phase 4 partial subphases exactly 4.2-4.6/4.8/4.9 (B4+C5)",
      {s["id"] for s in phase["phases"][4]["subphases"]
       if s["status"] != "NOT_STARTED"}
      == {"4.2", "4.3", "4.4", "4.5", "4.6", "4.8", "4.9"}
      and all(s["status"] == "PARTIALLY_COMPLETE"
              for s in phase["phases"][4]["subphases"]
              if s["status"] != "NOT_STARTED"))
check("phase 2 partial subphases exactly 2.1/2.2/2.7",
      {s["id"] for s in phase["phases"][2]["subphases"]
       if s["status"] == "PARTIALLY_COMPLETE"} == {"2.1", "2.2", "2.7"})
check("Phase 3/13/16 partial subphases exact (B3+C5)",
      {s["id"] for s in phase["phases"][3]["subphases"]
       if s["status"] != "NOT_STARTED"} == {"3.5", "3.6", "3.7"}
      and {s["id"] for s in phase["phases"][13]["subphases"]
           if s["status"] != "NOT_STARTED"}
          == {"13.1", "13.2", "13.4", "13.5", "13.7", "13.8", "13.9", "13.10",
              "13.11", "13.12", "13.13", "13.14", "13.16", "13.18", "13.22",
              "13.23"}
      and {s["id"] for s in phase["phases"][16]["subphases"]
           if s["status"] != "NOT_STARTED"}
      == {"16.1", "16.2", "16.3", "16.4", "16.5", "16.7", "16.8", "16.9"}
      and all(s["status"] == "PARTIALLY_COMPLETE"
              for i in (3, 13, 16) for s in phase["phases"][i]["subphases"]
              if s["status"] != "NOT_STARTED"))
# B3 shell proof artifacts must exist and the APK must be structurally
# the audited one (regenerate with ./android/build-apk.sh).
for rel in ["src/android/mod.rs", "android/AndroidManifest.xml",
            "android/java/dev/mcrust/McRustActivity.java",
            "android/build-apk.sh", "McRust_0.3.0.apk",
            "src/platform/mod.rs", "src/platform/assets.rs",
            "src/platform/json.rs", "src/platform/sha1.rs",
            "tools/fetch_assets.py", "tests/b4_assets.rs"]:
    check(f"B3/B4 artifact {rel} exists", os.path.isfile(os.path.join(ROOT, rel)))
# C5 honesty gate: on-device official download exists, so INTERNET
# is declared — and it is the ONLY permission (DECISIONS.md C5).
manifest_text = open(os.path.join(ROOT, "android/AndroidManifest.xml"),
                     encoding="utf-8").read()
check("manifest declares INTERNET only (C5 official download)",
      manifest_text.count("<uses-permission") == 1
      and "android.permission.INTERNET" in manifest_text)
apk = zipfile.ZipFile(os.path.join(ROOT, "McRust_0.3.0.apk"))
apk_names = apk.namelist()
check("APK entries unique + arm64 .so + dex + manifest, no proprietary data",
      len(apk_names) == len(set(apk_names))
      and "lib/arm64-v8a/libmcrust.so" in apk_names
      and "classes.dex" in apk_names
      and "AndroidManifest.xml" in apk_names
      and not any(n.startswith("lib/") and "arm64-v8a" not in n
                  for n in apk_names)
      and not any(n.endswith((".jar", ".png")) or "assets/minecraft" in n
                  or "data/minecraft" in n for n in apk_names),
      str(apk_names))

for rel in ["research/dependency_graphs/class-references.json",
            "research/dependency_graphs/package-edges.json"]:
    json.load(open(os.path.join(ROOT, rel)))
    check(f"{rel} parses", True)

# Inventory row counts (table rows starting with | ` or | net/ etc.)
def count_rows(rel, prefix):
    text = open(os.path.join(ROOT, rel), encoding="utf-8").read()
    return sum(1 for line in text.splitlines() if line.startswith(prefix))

check("CLASS_INVENTORY rows == 11761",
      count_rows("CLASS_INVENTORY.md", "| net/") +
      count_rows("CLASS_INVENTORY.md", "| com/") == 11761)
entry_rows = 0
in_all = False
for line in open(os.path.join(ROOT, "JAR_ENTRY_INVENTORY.md"), encoding="utf-8"):
    if line.startswith("## All entries"):
        in_all = True
        continue
    if in_all and line.startswith("| ") and not line.startswith("| Path"):
        entry_rows += 1
check("JAR_ENTRY_INVENTORY rows == 35199", entry_rows == 35199, str(entry_rows))

# Spot-check parser vs raw constant-pool strings for 3 named classes
by_name = {c["internal_name"]: c for c in classes}
for internal, expect_methods in [
        ("net/minecraft/util/Mth", {"sin", "cos", "floor", "clampedMap"}),
        ("net/minecraft/client/Minecraft", {"<init>"}),
        ("net/minecraft/client/gui/screens/TitleScreen", {"tick"})]:
    raw = z.read(internal + ".class")
    info = parse_class(raw)
    parsed_methods = {m["name"] for m in info["methods"]}
    check(f"spot {internal}: this_class", info["this_class"] == internal)
    check(f"spot {internal}: expected methods parsed",
          expect_methods <= parsed_methods, str(sorted(expect_methods)))
    # Every parsed method name must occur verbatim in the raw class bytes
    # (constant-pool Utf8 entries; length prefixes prevent naive
    # printable-run extraction from isolating names containing '$').
    check(f"spot {internal}: parsed method names occur in raw bytes",
          all(name.encode() in raw for name in parsed_methods))
    rec = by_name[internal]
    check(f"spot {internal}: ledger counts match parser",
          len(rec["fields"]) == len(info["fields"])
          and len(rec["methods"]) == len(info["methods"]))

print()
if failures:
    print(f"VERIFY FAILED: {len(failures)} check(s): {failures}")
    sys.exit(1)
print("VERIFY OK — all reconciliation checks passed")

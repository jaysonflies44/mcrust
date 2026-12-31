#!/usr/bin/env python3
"""C1 ledger update: mark C1 classes TESTED_PARTIAL with reconciling
member accounting (ported names listed explicitly; every other member
deferred with the class reason), and Phase 6 subphases touched.
Idempotent. Parity stays NOT_STARTED everywhere."""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EVIDENCE = ("C1 2026-12-30: decompiled individually (Vineflower 1.12.0, "
            "research/decompiled/primary/ local only), bytecode-checked "
            "via tools/classfile.py + tools/evidence_c1.py (constant pool, "
            "field order) and JAR blockstate/item JSON; tests "
            "tests/c1_registries.rs (transcription-derived, not a Java "
            "oracle). TESTED_PARTIAL, not parity.")

# internal -> (ported fields, ported methods, deferred reason)
STARTER_FIELDS = ["AIR", "STONE", "GRASS_BLOCK", "DIRT", "COBBLESTONE",
                  "OAK_PLANKS", "BEDROCK", "SAND", "OAK_LOG", "OAK_LEAVES",
                  "GLASS"]
C1 = {
 "net/minecraft/resources/Identifier": (
   ["NAMESPACE_SEPARATOR", "DEFAULT_NAMESPACE", "REALMS_NAMESPACE",
    "ALLOWED_NAMESPACE_CHARACTERS", "namespace", "path"],
   ["createUntrusted", "fromNamespaceAndPath", "parse", "withDefaultNamespace",
    "tryParse", "tryBuild", "bySeparator", "tryBySeparator", "getPath",
    "getNamespace", "withPath", "withPrefix", "withSuffix", "toString",
    "equals", "hashCode", "compareTo", "toDebugFileName", "toLanguageKey",
    "toShortLanguageKey", "toShortString", "isAllowedInIdentifier",
    "isValidPath", "isValidNamespace", "assertValidNamespace",
    "validPathChar", "validNamespaceChar", "assertValidPath", "<init>",
    "<clinit>"],
   "codecs/brigadier reader/DataResult read/resolveAgainst deferred"),
 "net/minecraft/resources/ResourceKey": (
   ["registryName", "identifier"],
   ["create", "createRegistryKey", "<init>", "toString", "isFor",
    "dependent", "identifier", "registry", "registryKey"],
   "codecs/cast/interning VALUES map deferred (value equality instead)"),
 "net/minecraft/core/Direction": (
   [], [],
   "outer Direction deferred; only nested Direction$Axis ported in C1 "
   "(file labelled TESTED_PARTIAL for Axis; see direction.rs)"),
 "net/minecraft/core/Registry": (
   [], ["register", "registerForHolder"],
   "interface surface beyond static register helpers deferred "
   "(codecs/holders/tags/component lookup)"),
 "net/minecraft/core/MappedRegistry": (
   ["key", "byId", "byLocation", "byKey", "frozen"],
   ["<init>", "key", "validateWrite", "register", "getKey",
    "getResourceKey", "getId", "getValue", "byId", "get", "size",
    "keySet", "registryKeySet", "containsKey", "freeze", "isEmpty"],
   "tags/intrusive holders/registration info/component lookup/random "
   "deferred; reserved-entry adaptation documented in DECISIONS.md"),
 "net/minecraft/core/Holder": (
   [], ["isBound", "is", "unwrapKey", "kind", "direct",
        "getRegisteredNameIfPresent", "getRegisteredName"],
   "tags/components/canSerializeIn/value access deferred; Reference "
   "reduced to (key,id)"),
 "net/minecraft/core/IdMap": (
   ["DEFAULT"], ["getId", "byId", "byIdOrThrow", "size"],
   "getIdOrThrow deferred"),
 "net/minecraft/core/registries/Registries": (
   ["ROOT_REGISTRY_NAME", "BLOCK", "ITEM"], ["createRegistryKey", "<clinit>"],
   "other ~158 registry keys + path helpers deferred to their phases"),
 "net/minecraft/core/registries/BuiltInRegistries": (
   ["BLOCK", "ITEM"], ["<clinit>"],
   "other registries/bootstrap sequence deferred; BLOCK/ITEM not frozen "
   "while reserved entries exist"),
 "net/minecraft/world/level/block/Block": (
   ["UPDATE_NEIGHBORS", "UPDATE_CLIENTS", "UPDATE_INVISIBLE",
    "UPDATE_IMMEDIATE", "UPDATE_KNOWN_SHAPE", "UPDATE_SUPPRESS_DROPS",
    "UPDATE_MOVE_BY_PISTON", "UPDATE_SKIP_SHAPE_UPDATE_ON_WIRE",
    "UPDATE_SKIP_BLOCK_ENTITY_SIDEEFFECTS", "UPDATE_SKIP_ON_PLACE",
    "INDESTRUCTIBLE", "UPDATE_NONE", "UPDATE_ALL",
    "UPDATE_ALL_IMMEDIATE", "UPDATE_SKIP_ALL_SIDEEFFECTS", "INSTANT",
    "builtInRegistryHolder", "stateDefinition", "defaultBlockState"],
   ["<init>", "getStateDefinition", "registerDefaultState",
    "defaultBlockState", "getDescriptionId", "getLootTable",
    "getDestroyTime", "getExplosionResistance", "isAir", "getRenderShape",
    "propagatesSkylightDown", "getLightDampening"],
   "interaction/shape/entity/loot behavior deferred to Phases 9-11; "
   "starter subclasses are BlockKind markers"),
 "net/minecraft/world/level/block/Blocks": (
   STARTER_FIELDS, ["register", "<clinit>"],
   "non-starter block definitions deferred (names/ids reserved in exact "
   "OG order, 1311 total); helper predicates deferred"),
 "net/minecraft/world/level/block/state/BlockBehaviour": (
   [], ["<init>"],
   "outer behavior methods deferred; nested Properties builder ported "
   "in block_behaviour.rs"),
 "net/minecraft/world/level/block/state/BlockState": (
   [],
   ["<init>", "asState"],
   "codecs/initCache derived data/global BLOCK_STATE_REGISTRY ids deferred"),
 "net/minecraft/world/level/block/state/StateDefinition": (
   ["owner", "propertiesByName", "states"],
   ["<init>", "getProperties", "getPossibleStates", "any", "getProperty"],
   "propertiesCodec/Builder/Factory deferred"),
 "net/minecraft/world/level/block/state/StateHolder": (
   ["owner", "propertyKeys", "propertyValues"],
   ["<init>", "hasProperty", "getValue", "tryGetValue", "setValue",
    "trySetValue", "cycle", "getValues", "toString", "is"],
   "neighbors table (computed lookup instead)/codecs deferred"),
 "net/minecraft/world/level/block/state/properties/Property": (
   ["name", "hashCode"],
   ["<init>", "getName", "getPossibleValues", "getValue", "getInternalIndex",
    "toString", "equals", "hashCode", "generateHashCode"],
   "codecs/value class/parseValue deferred"),
 "net/minecraft/world/level/block/state/properties/BooleanProperty": (
   ["VALUES", "TRUE_INDEX", "FALSE_INDEX"],
   ["<init>", "getPossibleValues", "create", "getValue", "getName",
    "getInternalIndex", "<clinit>"], "bridge overloads counted with ported"),
 "net/minecraft/world/level/block/state/properties/IntegerProperty": (
   ["values", "min", "max"],
   ["<init>", "getPossibleValues", "equals", "generateHashCode", "create",
    "getValue", "getName", "getInternalIndex"], "bridge overloads counted"),
 "net/minecraft/world/level/block/state/properties/EnumProperty": (
   ["values", "names", "ordinalToIndex"],
   ["<init>", "getPossibleValues", "getValue", "getName", "getInternalIndex",
    "equals", "generateHashCode", "create"],
   "class-based create overloads deferred (Axis only in C1)"),
 "net/minecraft/world/level/block/state/properties/BlockStateProperties": (
   ["PERSISTENT", "SNOWY", "WATERLOGGED", "AXIS", "DISTANCE", "MAX_DISTANCE"],
   ["<clinit>"], "other ~136 properties deferred to their blocks"),
 "net/minecraft/world/level/block/state/properties/NoteBlockInstrument": (
   [], ["values", "valueOf", "<init>", "getSerializedName", "isTunable",
        "hasCustomSound", "worksAboveNoteBlock", "$values", "<clinit>"],
   "SoundEvent holders deferred; all 27 constants ported (fields counted "
   "below)"),
 "net/minecraft/world/level/material/MapColor": (
   [], ["<init>", "byId", "byIdUnsafe", "getPackedId", "<clinit>"],
   "calculateARGBColor/getColorFromPackedId/dye collections deferred; "
   "all 62 constants ported (fields counted below)"),
 "net/minecraft/world/level/material/PushReaction": (
   ["PUSH_PULL", "PUSH", "POPPED", "IMMOVEABLE", "IGNORE_ENTITY", "$VALUES"],
   ["values", "valueOf", "<init>", "$values", "<clinit>"], "none"),
 "net/minecraft/world/item/Item": (
   ["descriptionId", "builtInRegistryHolder", "DEFAULT_MAX_STACK_SIZE"],
   ["<init>", "getDescriptionId", "getDefaultMaxStackSize",
    "getMaxStackSize"],
   "use/interaction/components/requiredFeatures/model deferred"),
 "net/minecraft/world/item/Items": (
   STARTER_FIELDS, ["registerItem", "registerBlock", "<clinit>"],
   "non-starter item definitions deferred (names/ids reserved in exact "
   "OG order, 1686 total)"),
 "net/minecraft/world/item/ItemStack": (
   ["EMPTY", "item", "count"],
   ["<init>", "isEmpty", "getItem", "getCount", "setCount", "limitSize",
    "grow", "shrink", "split", "copy", "copyWithCount", "copyAndClear",
    "matches", "is", "getMaxStackSize", "getDescriptionId"],
   "components/codecs/use/tooltip/damage/popTime deferred"),
 "net/minecraft/world/item/BlockItem": (
   ["block"], ["<init>", "getBlock"],
   "placement/use behavior deferred to Phases 10-11"),
}
# Enum constants: all fields ported for these two.
ALL_FIELDS = {"net/minecraft/world/level/block/state/properties/NoteBlockInstrument",
              "net/minecraft/world/level/material/MapColor"}


def main():
    path = ROOT / "port-ledger.json"
    led = json.loads(path.read_text())
    by = {c["internal_name"]: c for c in led["classes"]}
    for internal, (pfields, pmethods, reason) in C1.items():
        cls = by[internal]
        if internal in ALL_FIELDS:
            pfields = [f[0] for f in cls["fields"]]
        pf = set(pfields)
        pm = set(pmethods)
        fields_ported = [f[0] + f[1] for f in cls["fields"] if f[0] in pf]
        fields_deferred = [{"name": f[0], "descriptor": f[1],
                            "reason": reason}
                           for f in cls["fields"] if f[0] not in pf]
        methods_ported = [m[0] + m[1] for m in cls["methods"] if m[0] in pm]
        methods_deferred = [{"name": m[0], "descriptor": m[1],
                             "reason": reason}
                            for m in cls["methods"] if m[0] not in pm]
        assert len(fields_ported) == len(pf) or internal in ALL_FIELDS, (
            internal, pf - {f[0] for f in cls["fields"]})
        cls["status"] = "TESTED_PARTIAL"
        cls["implementation_status"] = "TESTED_PARTIAL"
        cls["test_status"] = "TESTED_PARTIAL"
        cls["parity_status"] = "NOT_STARTED"
        cls["evidence"] = EVIDENCE + f" Deferred: {reason}."
        cls["destination_created"] = True
        cls["c1_member_accounting"] = {
            "fields_ported": fields_ported,
            "fields_deferred": fields_deferred,
            "methods_ported": methods_ported,
            "methods_deferred": methods_deferred,
        }
        print(internal, f"fields {len(fields_ported)}/{len(cls['fields'])}",
              f"methods {len(methods_ported)}/{len(cls['methods'])}")
    counts = {}
    for c in led["classes"]:
        counts[c["status"]] = counts.get(c["status"], 0) + 1
    led["counts_by_status"] = counts
    led["milestone"] = ("B PARTIALLY_COMPLETE; C IN_PROGRESS — C1 done "
                        "2026-12-30 (registries + starter blocks/items/"
                        "states, Phase 6 subset), C2 next; D NOT_STARTED")
    path.write_text(json.dumps(led, indent=1))
    print("counts", counts)

    ppath = ROOT / "phase-ledger.json"
    ph = json.loads(ppath.read_text())
    touched = {
        "6.1": ("BLOCK/ITEM registration order exact (1311/1686 names, "
                "starter definitions); full bootstrap sequence deferred",
                ["other registries' bootstrap", "freeze after all "
                 "definitions ported"]),
        "6.2": ("Identifier/ResourceKey/MappedRegistry/Holder/IdMap core "
                "ported + tested", ["codecs", "tags", "component lookup"]),
        "6.3": ("BuiltInRegistries BLOCK/ITEM + freeze semantics; not "
                "frozen while reserved entries exist",
                ["remaining registries", "intrusive holders", "tags"]),
        "6.4": ("starter 11 block definitions exact from OG; Block/"
                "BlockBehaviour.Properties core",
                ["1300 non-starter definitions", "behavior methods"]),
        "6.5": ("Property system + StateDefinition/StateHolder/BlockState; "
                "grass snowy, oak_log axis, leaves distance/persistent/"
                "waterlogged", ["global BLOCK_STATE_REGISTRY ids",
                 "remaining properties"]),
        "6.6": ("starter 11 items + Item/BlockItem core",
                ["1675 non-starter definitions", "item behavior"]),
        "6.7": ("ItemStack count/identity core",
                ["data components", "codecs", "use/tooltip"]),
        "6.11": ("complete block/item name+order inventory verified vs "
                 "bytecode field order and JAR JSON sets",
                 ["definitions for non-starter entries"]),
    }
    for phase in ph["phases"]:
        for sub in phase["subphases"]:
            if sub["id"] in touched:
                ev, remaining = touched[sub["id"]]
                sub["status"] = "PARTIALLY_COMPLETE"
                sub["parity_evidence"] = "C1 2026-12-30: " + ev
                sub["remaining_work"] = remaining
                sub["tests"] = ["tests/c1_registries.rs",
                                "tools/evidence_c1.py",
                                "tools/gen_c1_registry_order.py"]
        # Parent status is computed from children (ledger_check rule).
        statuses = [s["status"] for s in phase["subphases"]]
        if all(s in ("COMPLETE", "NOT_APPLICABLE") for s in statuses):
            phase["status"] = "COMPLETE"
        elif all(s == "NOT_STARTED" for s in statuses):
            phase["status"] = "NOT_STARTED"
        else:
            phase["status"] = "PARTIALLY_COMPLETE"
    ph["milestones"]["C_first_playable_base"] = (
        "IN_PROGRESS — C1 done 2026-12-30, C2 (chunk/section/palette + "
        "heightmaps) next; stop before D")
    ppath.write_text(json.dumps(ph, indent=1))
    print("phase 6:", [p["status"] for p in ph["phases"] if p["id"] == 6])


if __name__ == "__main__":
    main()

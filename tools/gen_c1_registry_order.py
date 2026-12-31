#!/usr/bin/env python3
"""Generate exact OG block/item registration name order for McRust C1.

Evidence chain (master prompt §4/§6, Jayson OG-exact rule):
  * Registration order = static field declaration order in the decompiled
    OG `Blocks` / `Items` classes (Java <clinit> runs field initializers
    in declaration order; every field initializer is a register* call).
  * Identifier names come from the decompiled OG reference classes
    `BlockItemIds`, `BlockIds`, `ItemIds` (literal create("name") strings,
    createSimpleColored/createSimpleCopper expansions, and dependent-name
    derivations for spawn eggs / discs / trims / sherds).
  * ColorCollection expansion order = ColorCollection.VALUES order
    (white..black, 16); WeatheringCopperCollection order = weathering
    (unaffected, exposed, weathered, oxidized) then waxed (same 4),
    prefixes from WeatheringCopperCollection.PREFIXES.
  * Cross-checks against JAR data: generated block name set must equal
    assets/minecraft/blockstates/*.json minus {item_frame,
    glow_item_frame} (entity blockstates, not blocks); generated item
    name set must equal assets/minecraft/items/*.json exactly.
  * Bytecode cross-check: field declaration order in the class files
    (tools/classfile.py) must match the decompiled field order.

Decompiled sources are local research only (research/decompiled/primary);
this script reads them and emits only identifier name tables into
src/.../blocks.rs and src/.../items.rs between GENERATED markers.
It fails loudly on any mismatch; nothing is guessed.
"""
import re
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEC = ROOT / "research" / "decompiled" / "primary"
sys.path.insert(0, str(ROOT / "tools"))
import classfile  # noqa: E402

COLORS = ["white", "orange", "magenta", "light_blue", "yellow", "lime",
          "pink", "gray", "light_gray", "cyan", "purple", "blue",
          "brown", "green", "red", "black"]
COPPER_PREFIXES = ["", "exposed_", "weathered_", "oxidized_",
                   "waxed_", "waxed_exposed_", "waxed_weathered_",
                   "waxed_oxidized_"]


def read(rel):
    return (DEC / rel).read_text()


def parse_reference_fields(src):
    """Return {field: (kind, payload)} for a references class.

    kind: 'single' -> (block_name, item_name) or (name,)
          'color'  -> base name (prefixWithColor)
          'copper' -> base name (prefixWithState)
          'copper_block_special' -> None
          'derived' -> item name = field name lowercased (dependent name;
                       verified by the JAR items-JSON set cross-check)
    """
    out = {}
    for m in re.finditer(
            r'public static final ([\w<>\[\], ]+?) (\w+) = ([^;]+);', src, re.S):
        typ, name, init = m.group(1).strip(), m.group(2), m.group(3).strip()
        init_flat = re.sub(r'\s+', ' ', init)
        lit = re.findall(r'"([^"]*)"', init_flat)
        if 'COPPER_BLOCK_SPECIAL_NAMES' in init_flat:
            out[name] = ('copper_block_special', None)
        elif 'createSimpleColored' in init_flat:
            out[name] = ('color', lit[0])
        elif 'createSimpleCopper' in init_flat:
            out[name] = ('copper', lit[0])
        elif re.search(r'create(SpawnEgg|MusicDisc|PotterySherd|'
                       r'ArmorTrimSmithingTemplate)\(', init_flat):
            out[name] = ('derived', name.lower())
        elif lit:
            out[name] = ('single', tuple(lit))
        else:
            raise SystemExit(f'unparsed reference field {name}: {init_flat[:120]}')
    return out


def expand(ref, want_item):
    kind, payload = ref
    if kind == 'single':
        if len(payload) == 2:  # BlockItemId.create(block, item)
            return [payload[1] if want_item else payload[0]]
        return [payload[0]]
    if kind == 'color':
        return [f'{c}_{payload}' for c in COLORS]
    if kind == 'copper':
        return [f'{p}{payload}' for p in COPPER_PREFIXES]
    if kind == 'copper_block_special':
        # ByState("copper_block","copper","copper","copper") + prefixes
        bases = ['copper_block', 'copper', 'copper', 'copper'] * 2
        return [p + b for p, b in zip(COPPER_PREFIXES, bases)]
    if kind == 'derived':
        return [payload]
    raise AssertionError(kind)


def registration_order(src, refs_by_class, want_item, label):
    """Walk register* field initializers in declaration order."""
    names = []
    fields = []
    for m in re.finditer(
            r'public static final ([\w<>\[\], ]+?) (\w+) = ([^;]+);', src, re.S):
        typ, name, init = m.group(1).strip(), m.group(2), m.group(3)
        fields.append(name)
        ref = re.search(r'(BlockItemIds|BlockIds|ItemIds)\.(\w+)', init)
        if not ref:
            raise SystemExit(f'{label}.{name}: no reference id in initializer: '
                             f'{init[:120]!r}')
        cls, field = ref.group(1), ref.group(2)
        if field not in refs_by_class[cls]:
            raise SystemExit(f'{label}.{name}: {cls}.{field} not in references')
        names.extend(expand(refs_by_class[cls][field], want_item))
    return fields, names


def bytecode_field_order(jar, internal):
    info = classfile.parse_class(jar.read(internal + '.class'))
    return [f['name'] for f in info['fields']]


def main():
    refs = {
        'BlockItemIds': parse_reference_fields(
            read('net/minecraft/references/BlockItemIds.java')),
        'BlockIds': parse_reference_fields(
            read('net/minecraft/references/BlockIds.java')),
        'ItemIds': parse_reference_fields(
            read('net/minecraft/references/ItemIds.java')),
    }
    print({k: len(v) for k, v in refs.items()})

    blocks_src = read('net/minecraft/world/level/block/Blocks.java')
    items_src = read('net/minecraft/world/item/Items.java')
    block_fields, block_names = registration_order(
        blocks_src, refs, want_item=False, label='Blocks')
    item_fields, item_names = registration_order(
        items_src, refs, want_item=True, label='Items')
    print(f'blocks: {len(block_fields)} fields -> {len(block_names)} registrations')
    print(f'items:  {len(item_fields)} fields -> {len(item_names)} registrations')

    jar = zipfile.ZipFile(ROOT / 'research' / 'original' / 'client.jar')

    # Bytecode cross-check: decompiled field order == class-file field order
    # (Blocks has 4 private predicate fields before the public ones).
    bc_blocks = bytecode_field_order(jar, 'net/minecraft/world/level/block/Blocks')
    assert bc_blocks[-len(block_fields):] == block_fields, 'Blocks field order mismatch'
    bc_items = bytecode_field_order(jar, 'net/minecraft/world/item/Items')
    assert bc_items == item_fields, 'Items field order mismatch'
    print('bytecode field order matches decompiled order (Blocks, Items)')

    # JAR data cross-checks.
    blockstate_names = {
        n.rsplit('/', 1)[1][:-5] for n in jar.namelist()
        if n.startswith('assets/minecraft/blockstates/') and n.endswith('.json')}
    item_names_jar = {
        n.rsplit('/', 1)[1][:-5] for n in jar.namelist()
        if n.startswith('assets/minecraft/items/') and n.endswith('.json')}
    assert len(block_names) == len(set(block_names)), 'duplicate block names'
    assert len(item_names) == len(set(item_names)), 'duplicate item names'
    extra_bs = blockstate_names - set(block_names)
    missing_bs = set(block_names) - blockstate_names
    print(f'blockstates json: {len(blockstate_names)}; not blocks: {sorted(extra_bs)}; '
          f'blocks without blockstate json: {sorted(missing_bs)}')
    assert extra_bs == {'item_frame', 'glow_item_frame'} and not missing_bs
    assert set(item_names) == item_names_jar, (
        f'item set mismatch: extra={sorted(set(item_names)-item_names_jar)[:10]} '
        f'missing={sorted(item_names_jar-set(item_names))[:10]}')
    print(f'items json: {len(item_names_jar)} == generated item set exactly')

    starter = ['air', 'stone', 'grass_block', 'dirt', 'cobblestone',
               'oak_planks', 'bedrock', 'sand', 'oak_log', 'oak_leaves', 'glass']
    for s in starter:
        print(f'{s}: block id {block_names.index(s)}, item id {item_names.index(s)}')

    def emit(path, marker, const_name, names):
        text = path.read_text()
        body = '\n'.join(f'    "{n}",' for n in names)
        block = (f'// BEGIN GENERATED {marker} (tools/gen_c1_registry_order.py)\n'
                 f'pub const {const_name}: &[&str] = &[\n{body}\n];\n'
                 f'// END GENERATED {marker}')
        pat = re.compile(
            rf'// BEGIN GENERATED {marker}.*?// END GENERATED {marker}', re.S)
        if pat.search(text):
            text = pat.sub(block, text)
        else:
            text = text.rstrip() + '\n\n' + block + '\n'
        path.write_text(text)
        print(f'wrote {len(names)} names into {path.relative_to(ROOT)}')

    emit(ROOT / 'src/net/minecraft/world/level/block/blocks.rs',
         'BLOCK_ORDER', 'BLOCK_REGISTRATION_ORDER', block_names)
    emit(ROOT / 'src/net/minecraft/world/item/items.rs',
         'ITEM_ORDER', 'ITEM_REGISTRATION_ORDER', item_names)


if __name__ == '__main__':
    main()

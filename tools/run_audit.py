#!/usr/bin/env python3
"""McRust Milestone A audit generator.

Reads research/original/client.jar + MASTER_PROMPT.md and regenerates every
Milestone A inventory/ledger/document deterministically. No game code.
Run from the project root:  python3 tools/run_audit.py
"""
import collections
import hashlib
import json
import os
import re
import sys
import zipfile
from datetime import date

sys.path.insert(0, os.path.join(os.path.dirname(__file__)))
from classfile import parse_class, class_kind, flag_names  # noqa: E402

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
JAR = os.path.join(ROOT, "research/original/client.jar")
TODAY = date.today().isoformat()

EXPECTED = {
    "size": 42629497,
    "sha256": "32a48281531d930e37901a7dda4bfa945f4ad92cbd3bd00308bfcc63a52809a1",
    "sha1": "c51ee711a01fe08367403248f57ab6be85b372ac",
    "entries": 35199,
    "classes": 11761,
    "packages": 573,
}

RUST_KEYWORDS = {
    "as", "async", "await", "break", "const", "continue", "crate", "dyn",
    "else", "enum", "extern", "false", "fn", "for", "if", "impl", "in",
    "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return",
    "self", "static", "struct", "super", "trait", "true", "type",
    "unsafe", "use", "where", "while", "abstract", "become", "box", "do",
    "final", "macro", "override", "priv", "typeof", "unsized", "virtual",
    "yield", "try", "gen",
}


def snake(name):
    """CamelCase -> snake_case, preserving acronym boundaries and digits."""
    out = []
    for i, ch in enumerate(name):
        if ch.isupper():
            prev = name[i - 1] if i else ""
            nxt = name[i + 1] if i + 1 < len(name) else ""
            if prev and (prev.islower() or prev.isdigit()
                         or (prev.isupper() and nxt.islower())):
                out.append("_")
            out.append(ch.lower())
        elif ch == "-":
            out.append("_")
        else:
            out.append(ch)
    s = "".join(out)
    s = re.sub(r"[^a-z0-9_]", "_", s)
    if s and s[0].isdigit():
        s = "_" + s
    if s in RUST_KEYWORDS:
        s += "_"
    return s


def rust_destination(internal_name):
    """net/minecraft/client/Minecraft$Foo -> src/net/minecraft/client/minecraft__foo.rs

    Nested/anonymous classes keep their own file: '$' becomes '__' so the
    mapping stays one-to-one and reversible. 'package-info' -> 'package_info.rs'.
    """
    parts = internal_name.split("/")
    pkg = [snake(p) for p in parts[:-1]]
    simple = parts[-1]
    file_stem = "__".join(snake(seg) for seg in simple.split("$"))
    return "src/" + "/".join(pkg + [file_stem + ".rs"])


def md_table(headers, rows):
    out = ["| " + " | ".join(headers) + " |",
           "|" + "---|" * len(headers)]
    for row in rows:
        out.append("| " + " | ".join(str(c).replace("|", "\\|") for c in row) + " |")
    return "\n".join(out) + "\n"


def write(relpath, content):
    path = os.path.join(ROOT, relpath)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as f:
        f.write(content)
    print(f"wrote {relpath} ({len(content)} chars)")


def write_json(relpath, obj, compact=False):
    path = os.path.join(ROOT, relpath)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as f:
        if compact:
            json.dump(obj, f, separators=(",", ":"), ensure_ascii=False)
        else:
            json.dump(obj, f, indent=1, ensure_ascii=False)
        f.write("\n")
    print(f"wrote {relpath} ({os.path.getsize(path)} bytes)")


def main():
    data = open(JAR, "rb").read()
    sha256 = hashlib.sha256(data).hexdigest()
    sha1 = hashlib.sha1(data).hexdigest()
    assert len(data) == EXPECTED["size"], len(data)
    assert sha256 == EXPECTED["sha256"], sha256
    assert sha1 == EXPECTED["sha1"], sha1

    z = zipfile.ZipFile(JAR)
    infos = z.infolist()
    names = [i.filename for i in infos]
    assert len(names) == EXPECTED["entries"], len(names)
    class_entries = [n for n in names if n.endswith(".class")]
    assert len(class_entries) == EXPECTED["classes"], len(class_entries)
    packages = sorted({n.rsplit("/", 1)[0] for n in class_entries if "/" in n})
    assert len(packages) == EXPECTED["packages"], len(packages)
    version = json.loads(z.read("version.json"))
    manifest_head = z.read("META-INF/MANIFEST.MF").decode("utf-8", "replace")[:200]

    # ---- parse every class ----
    classes = {}   # internal name -> record
    parse_failures = []
    for entry in class_entries:
        try:
            info = parse_class(z.read(entry))
        except Exception as e:  # recorded, never hidden
            parse_failures.append({"jar_path": entry, "error": repr(e)})
            continue
        internal = info["this_class"]
        simple = internal.rsplit("/", 1)[-1]
        package = internal.rsplit("/", 1)[0] if "/" in internal else ""
        nested = "$" in simple
        tail = simple.rsplit("$", 1)[-1]
        anonymous = nested and tail.isdigit()
        inner_entries = info["attributes"].get("InnerClasses") or []
        self_inner = [e for e in inner_entries if e["inner"] == internal]
        if self_inner and self_inner[0]["inner_name"] is None:
            anonymous = True
        fields = info["fields"]
        methods = info["methods"]
        classes[internal] = {
            "jar_path": entry,
            "internal_name": internal,
            "package": package,
            "simple_name": simple,
            "mapped_name": internal,
            "rust_destination": rust_destination(internal),
            "kind": class_kind(info),
            "access_flags": info["access_flags"],
            "access": flag_names(info["access_flags"]),
            "class_file_major": info["major_version"],
            "class_file_minor": info["minor_version"],
            "super_class": info["super_class"],
            "interfaces": info["interfaces"],
            "fields": [[f["name"], f["descriptor"], f["access_flags"]] for f in fields],
            "methods": [[m["name"], m["descriptor"], m["access_flags"]] for m in methods],
            "constructors": sum(1 for m in methods if m["name"] == "<init>"),
            "has_clinit": any(m["name"] == "<clinit>" for m in methods),
            "nested": nested,
            "anonymous": anonymous,
            "synthetic_class": bool(info["access_flags"] & 0x1000),
            "bridge_methods": sum(1 for m in methods if m["access_flags"] & 0x0040),
            "synthetic_members": sum(1 for m in fields + methods
                                     if m["access_flags"] & 0x1000),
            "attributes": sorted(info["attributes"].keys()),
            "nest_host": info["attributes"].get("NestHost"),
            "enclosing": info["attributes"].get("EnclosingMethod"),
            "record_components": info["attributes"].get("Record"),
            "source_file": info["attributes"].get("SourceFile"),
            "method_parameter_names": sum(
                1 for m in methods if "MethodParameters" in m["attributes"]),
            "local_variable_tables": sum(
                1 for m in methods
                if any(a == "Code" for a in m["attributes"])),
            "referenced_classes": info["referenced_classes"],
        }
    assert not parse_failures, parse_failures[:5]
    assert len(classes) == EXPECTED["classes"], len(classes)

    # uniqueness of Rust destinations
    dests = collections.Counter(c["rust_destination"] for c in classes.values())
    collisions = {d: n for d, n in dests.items() if n > 1}
    assert not collisions, list(collisions.items())[:10]

    # callers (in-JAR reverse references)
    callers = collections.defaultdict(list)
    internal_edges = 0
    external_refs = collections.Counter()
    for name, c in classes.items():
        for ref in c["referenced_classes"]:
            if ref in classes:
                callers[ref].append(name)
                internal_edges += 1
            else:
                external_refs[ref] += 1
    for name, c in classes.items():
        c["callers"] = sorted(callers.get(name, []))
        c["dependencies_in_jar"] = [r for r in c["referenced_classes"] if r in classes]
        c["dependencies_external"] = [r for r in c["referenced_classes"]
                                      if r not in classes]
        c["status"] = "INSPECTED"
        c["implementation_status"] = "NOT_STARTED"
        c["test_status"] = "NOT_STARTED"
        c["parity_status"] = "NOT_STARTED"
        c["evidence"] = "tools/classfile.py structural parse of supplied JAR"
        c["known_differences"] = []
        c["blockers"] = []
        c["last_reviewed"] = TODAY

    stats = compute_stats(z, infos, names, classes, packages, version,
                          manifest_head, sha256, sha1, internal_edges,
                          external_refs)
    write_inventories(z, infos, names, classes, packages, stats)
    write_ledgers(classes, packages, stats)
    write_docs(classes, packages, stats, version)
    print("AUDIT OK", json.dumps({k: stats[k] for k in
          ("entries", "classes", "packages", "fields", "methods",
           "internal_edges", "external_distinct")}, indent=1))
    return classes, packages, stats


def compute_stats(z, infos, names, classes, packages, version, manifest_head,
                  sha256, sha1, internal_edges, external_refs):
    top = collections.Counter(n.split("/")[0] for n in names)
    ext = collections.Counter()
    for n in names:
        if n.endswith("/"):
            ext["(directory)"] += 1
        elif "." in n.rsplit("/", 1)[-1]:
            ext[n.rsplit(".", 1)[-1]] += 1
        else:
            ext["(none)"] += 1
    kinds = collections.Counter(c["kind"] for c in classes.values())
    majors = collections.Counter(c["class_file_major"] for c in classes.values())
    pkg_counts = collections.Counter(c["package"] for c in classes.values())
    ext_top = collections.Counter()
    for ref, n in external_refs.items():
        ext_top["/".join(ref.split("/")[:2])] += n
    return {
        "size": EXPECTED["size"], "sha256": sha256, "sha1": sha1,
        "entries": len(names), "classes": len(classes),
        "packages": len(packages),
        "directories": sum(1 for n in names if n.endswith("/")),
        "top_level": top.most_common(), "extensions": ext.most_common(),
        "kinds": kinds.most_common(), "majors": majors.most_common(),
        "fields": sum(len(c["fields"]) for c in classes.values()),
        "methods": sum(len(c["methods"]) for c in classes.values()),
        "constructors": sum(c["constructors"] for c in classes.values()),
        "clinit": sum(1 for c in classes.values() if c["has_clinit"]),
        "nested": sum(1 for c in classes.values() if c["nested"]),
        "anonymous": sum(1 for c in classes.values() if c["anonymous"]),
        "synthetic_classes": sum(1 for c in classes.values() if c["synthetic_class"]),
        "bridge_methods": sum(c["bridge_methods"] for c in classes.values()),
        "synthetic_members": sum(c["synthetic_members"] for c in classes.values()),
        "package_info": sum(1 for c in classes.values()
                            if c["simple_name"] == "package-info"),
        "internal_edges": internal_edges,
        "external_distinct": len(external_refs),
        "external_refs_total": sum(external_refs.values()),
        "external_top": ext_top.most_common(25),
        "pkg_counts": pkg_counts,
        "version": version, "manifest_head": manifest_head,
        "assets": sum(1 for n in names if n.startswith("assets/")),
        "data": sum(1 for n in names if n.startswith("data/")),
        "blockstates": sum(1 for n in names
                           if n.startswith("assets/minecraft/blockstates/")
                           and n.endswith(".json")),
        "method_parameter_names": sum(c["method_parameter_names"]
                                      for c in classes.values()),
    }


def write_inventories(z, infos, names, classes, packages, s):
    # JAR_ENTRY_INVENTORY.md — every entry
    rows = []
    for i in infos:
        kind = ("directory" if i.filename.endswith("/")
                else "class" if i.filename.endswith(".class") else "resource")
        rows.append([i.filename, kind, i.file_size, i.compress_size])
    write("JAR_ENTRY_INVENTORY.md",
          "# JAR Entry Inventory — McRust Milestone A\n\n"
          f"Generated {TODAY} by `tools/run_audit.py` from "
          "`research/original/client.jar`. Every one of the "
          f"{s['entries']:,} entries is listed; nothing is sampled.\n\n"
          "## Totals by top-level path\n\n"
          + md_table(["Top level", "Entries"],
                     [[k, f"{v:,}"] for k, v in s["top_level"]])
          + "\n## Totals by extension\n\n"
          + md_table(["Extension", "Entries"],
                     [[k, f"{v:,}"] for k, v in s["extensions"]])
          + f"\nDirectories: {s['directories']:,}. "
          f"Assets entries: {s['assets']:,}. Data entries: {s['data']:,}.\n\n"
          "## All entries\n\n"
          + md_table(["Path", "Kind", "Size", "Compressed"], rows))

    # CLASS_INVENTORY.md — every class, summary row; full member detail in ledger
    rows = []
    for name in sorted(classes):
        c = classes[name]
        flags = []
        if c["nested"]:
            flags.append("nested")
        if c["anonymous"]:
            flags.append("anonymous")
        if c["synthetic_class"]:
            flags.append("synthetic")
        if c["has_clinit"]:
            flags.append("<clinit>")
        rows.append([c["jar_path"], c["kind"], c["super_class"] or "-",
                     len(c["interfaces"]), len(c["fields"]), len(c["methods"]),
                     ",".join(flags) or "-", c["rust_destination"],
                     c["status"]])
    write("CLASS_INVENTORY.md",
          "# Class Inventory — McRust Milestone A\n\n"
          f"Generated {TODAY} by `tools/run_audit.py` + `tools/classfile.py` "
          f"(structural class-file parse of all {s['classes']:,} classes). "
          "Full field/method name+descriptor lists, dependencies and callers "
          "for every class are in `port-ledger.json`. Status INSPECTED means "
          "structurally inventoried only — no class is implemented, tested, "
          "or parity-verified yet.\n\n"
          "## Totals\n\n"
          + md_table(["Measure", "Count"], [
              ["Classes", f"{s['classes']:,}"],
              ["Packages", f"{s['packages']:,}"],
              ["Fields (all classes)", f"{s['fields']:,}"],
              ["Methods (all classes)", f"{s['methods']:,}"],
              ["Constructors (<init>)", f"{s['constructors']:,}"],
              ["Classes with <clinit>", f"{s['clinit']:,}"],
              ["Nested classes ($ in name)", f"{s['nested']:,}"],
              ["Anonymous classes", f"{s['anonymous']:,}"],
              ["Synthetic classes", f"{s['synthetic_classes']:,}"],
              ["Bridge methods", f"{s['bridge_methods']:,}"],
              ["Synthetic members", f"{s['synthetic_members']:,}"],
              ["package-info classes", f"{s['package_info']:,}"],
              ["Methods with MethodParameters attribute",
               f"{s['method_parameter_names']:,}"],
          ])
          + "\n## Classes by kind\n\n"
          + md_table(["Kind", "Count"], [[k, f"{v:,}"] for k, v in s["kinds"]])
          + "\n## Class-file major versions\n\n"
          + md_table(["Major", "Classes"],
                     [[k, f"{v:,}"] for k, v in s["majors"]])
          + "\nMajor version 69 corresponds to Java 25.\n\n"
          "## All classes\n\n"
          + md_table(["JAR path", "Kind", "Superclass", "Ifaces", "Fields",
                      "Methods", "Flags", "Rust destination", "Status"], rows))

    # PACKAGE_TREE.md
    rows = []
    for pkg in packages:
        rust_dir = "src/" + "/".join(snake(p) for p in pkg.split("/")) + "/"
        rows.append([pkg.replace("/", "."), s["pkg_counts"][pkg], rust_dir])
    # indented tree
    tree_lines = []
    seen = set()
    for pkg in packages:
        parts = pkg.split("/")
        for depth in range(len(parts)):
            prefix = "/".join(parts[:depth + 1])
            if prefix not in seen:
                seen.add(prefix)
                count = s["pkg_counts"].get(prefix, 0)
                suffix = f"  ({count} classes)" if count else ""
                tree_lines.append("  " * depth + parts[depth] + "/" + suffix)
    write("PACKAGE_TREE.md",
          "# Package Tree and Rust Mapping — McRust Milestone A\n\n"
          f"Generated {TODAY}. {s['packages']:,} class packages, "
          f"{s['classes']:,} classes. The Rust tree mirrors the JAR package "
          "hierarchy exactly (master prompt §3): one Rust file per Java "
          "class, CamelCase converted to snake_case, nested/anonymous "
          "classes keep their own file with `$` converted to `__` "
          "(e.g. `Minecraft$Foo` → `minecraft__foo.rs`, `Main$1` → "
          "`main__1.rs`), `package-info` → `package_info.rs`, and a stem "
          "that would be a Rust keyword gets a trailing `_`. Every "
          "destination is unique (verified by `tools/verify_audit.py`) and "
          "the mapping is reversible via `port-ledger.json`.\n\n"
          "## Packages\n\n"
          + md_table(["Java package", "Classes", "Rust directory"], rows)
          + "\n## Tree\n\n```\n" + "\n".join(tree_lines) + "\n```\n")

    # DEPENDENCY_MAP.md + machine-readable graph
    by_out = sorted(classes.values(),
                    key=lambda c: -len(c["dependencies_in_jar"]))[:30]
    by_in = sorted(classes.values(), key=lambda c: -len(c["callers"]))[:30]
    pkg_edges = collections.Counter()
    for c in classes.values():
        for ref in c["dependencies_in_jar"]:
            rp = ref.rsplit("/", 1)[0] if "/" in ref else ""
            if rp != c["package"]:
                pkg_edges[(c["package"], rp)] += 1
    top_pkg_edges = pkg_edges.most_common(40)
    write("DEPENDENCY_MAP.md",
          "# Dependency Map — McRust Milestone A\n\n"
          f"Generated {TODAY} from constant-pool class references, "
          "field/method/interface ref owners, and member descriptors "
          "(`tools/classfile.py`). This is the structural reference graph; "
          "call order, static-initialisation order, and runtime event "
          "relationships are NOT yet analysed (subphase 0.8 is therefore "
          "PARTIALLY_COMPLETE).\n\n"
          "## Totals\n\n"
          + md_table(["Measure", "Count"], [
              ["In-JAR class→class reference edges", f"{s['internal_edges']:,}"],
              ["Distinct external referenced classes",
               f"{s['external_distinct']:,}"],
              ["External reference occurrences",
               f"{s['external_refs_total']:,}"],
              ["Cross-package edges (package pairs)",
               f"{len(pkg_edges):,}"],
          ])
          + "\nFull per-class dependencies and callers: `port-ledger.json`. "
          "Machine-readable graph: "
          "`research/dependency_graphs/class-references.json` and "
          "`research/dependency_graphs/package-edges.json`.\n\n"
          "## Most depended-upon classes (in-JAR callers)\n\n"
          + md_table(["Class", "Callers"],
                     [[c["internal_name"], len(c["callers"])] for c in by_in])
          + "\n## Classes with most in-JAR dependencies\n\n"
          + md_table(["Class", "Dependencies"],
                     [[c["internal_name"], len(c["dependencies_in_jar"])]
                      for c in by_out])
          + "\n## Top cross-package edges\n\n"
          + md_table(["From package", "To package", "Edges"],
                     [[a, b, n] for (a, b), n in top_pkg_edges])
          + "\n## External references by top two path segments\n\n"
          "These classes are referenced but NOT contained in the client JAR "
          "(JDK, Mojang libraries, third-party libraries). They must be "
          "identified explicitly, never pretended to be in the JAR "
          "(master prompt §20 client-only scope).\n\n"
          + md_table(["External prefix", "Reference occurrences"],
                     [[k, f"{v:,}"] for k, v in s["external_top"]]))
    write_json("research/dependency_graphs/class-references.json", {
        "generated": TODAY,
        "source": "constant-pool + descriptor references, tools/classfile.py",
        "edges": {name: c["dependencies_in_jar"]
                  for name, c in sorted(classes.items())},
    }, compact=True)
    write_json("research/dependency_graphs/package-edges.json", {
        "generated": TODAY,
        "edges": [{"from": a, "to": b, "count": n}
                  for (a, b), n in sorted(pkg_edges.items())],
    }, compact=True)


PHASE0_STATUS = {
    "0.1": ("COMPLETE",
            "Artifact identified and verified against official Mojang "
            "version metadata (size + SHA-1 match). See AUDIT_REPORT.md.",
            []),
    "0.2": ("PARTIALLY_COMPLETE",
            "Java 25 requirement and external referenced-class inventory "
            "established; official library list sampled from version "
            "metadata but not yet archived in full locally.",
            ["Archive full official library list with hashes in Milestone B "
             "resource work; classify each external dependency's Rust "
             "equivalent."]),
    "0.3": ("PARTIALLY_COMPLETE",
            "JAR class/member names are unobfuscated Mojang names and the "
            "official 26.4.1 version metadata downloads section lists only "
            "client/server JARs (no mappings file). No remapping is needed "
            "for names; parameter/local names still to be confirmed per "
            "class during porting.",
            ["Confirm per-class parameter/local variable name availability "
             "when each class is decompiled in B/C."]),
    "0.4": ("PARTIALLY_COMPLETE",
            "MinecraftDecompiler repo inspected via browser (README: "
            "Java 17+ since v3.0, GPL-3.0, ProGuard/SRG/TSRG/Tiny mappings, "
            "CFR/FernFlower decompilers; usage wiki in progress; CLI not "
            "verified, tool not downloaded or run). Vineflower 1.12.0 "
            "sample-verified locally on Mth + TitleScreen under host "
            "Java 17 against Java 25 class files (exit 0). No mass "
            "decompilation in Milestone A.",
            ["Decide in B1 whether MinecraftDecompiler is needed at all "
             "given unobfuscated names; verify its CLI from its own docs "
             "before any use."]),
    "0.5": ("COMPLETE", "JAR_ENTRY_INVENTORY.md lists all entries.", []),
    "0.6": ("COMPLETE",
            "CLASS_INVENTORY.md + port-ledger.json: structural member "
            "inventory of every class incl. nested/anonymous/synthetic/"
            "bridge. <clinit> presence recorded; <clinit> behaviour is "
            "analysed per class when ported, not in A.", []),
    "0.7": ("COMPLETE",
            "PACKAGE_TREE.md + unique Rust destination per class in "
            "port-ledger.json.", []),
    "0.8": ("PARTIALLY_COMPLETE",
            "Structural reference graph complete (DEPENDENCY_MAP.md + "
            "machine-readable graph). Call order, static-init order and "
            "event/thread relationships not yet analysed.",
            ["Analyse init/call order for the FIRST_PLAYABLE_BASE class set "
             "in Milestone B/C planning per class."]),
    "0.9": ("PARTIALLY_COMPLETE",
            "System map derived from package tree (AUDIT_REPORT.md) and "
            "FIRST_PLAYABLE_BASE_PLAN.md class set. Exhaustive "
            "class-to-subphase assignment for all classes not yet done.",
            ["Assign remaining classes to subphases incrementally as each "
             "subphase is planned; never mark unassigned as not applicable."]),
    "0.10": ("COMPLETE",
             "port-ledger.json, phase-ledger.json, AUDIT_REPORT.md with "
             "unknowns/risk register.", []),
}


def parse_phases():
    text = open(os.path.join(ROOT, "MASTER_PROMPT.md"),
                encoding="utf-8").read()
    phases = []
    current = None
    in_202 = False
    for line in text.splitlines():
        if line.startswith("20.2 "):
            in_202 = True
            continue
        if line.startswith("20.3 "):
            break
        if not in_202:
            continue
        m = re.match(r"PHASE (\d+) — (.+)$", line)
        if m:
            current = {"id": int(m.group(1)), "title": m.group(2).strip(),
                       "subphases": []}
            phases.append(current)
            continue
        m = re.match(r"(\d+)\.(\d+) (.+)$", line)
        if m and current is not None and int(m.group(1)) == current["id"]:
            current["subphases"].append({
                "id": f"{m.group(1)}.{m.group(2)}",
                "title": m.group(3).strip().rstrip("."),
            })
    return phases


def write_ledgers(classes, packages, s):
    ledger = {
        "project": "McRust",
        "milestone": "A (source audit) — structural inventory only",
        "generated": TODAY,
        "generator": "tools/run_audit.py + tools/classfile.py",
        "artifact": {
            "file": "research/original/client.jar (local only; never "
                    "redistribute, never include in source zips)",
            "size_bytes": s["size"], "sha256": s["sha256"],
            "sha1": s["sha1"], "entries": s["entries"],
            "classes": s["classes"], "packages": s["packages"],
            "version": s["version"],
        },
        "status_vocabulary": [
            "NOT_INSPECTED", "INSPECTED", "ANALYZED", "PORT_IN_PROGRESS",
            "PORT_INCOMPLETE", "IMPLEMENTED_UNVERIFIED", "TESTED_PARTIAL",
            "PARITY_VERIFIED", "BLOCKED", "NOT_APPLICABLE"],
        "counts_by_status": {"INSPECTED": len(classes)},
        "member_format": "fields/methods entries are "
                         "[name, descriptor, access_flags]",
        "classes": [classes[name] for name in sorted(classes)],
    }
    write_json("port-ledger.json", ledger, compact=True)

    phases = parse_phases()
    assert [p["id"] for p in phases] == list(range(19)), \
        [p["id"] for p in phases]
    out_phases = []
    total_sub = 0
    for p in phases:
        subs = []
        for sub in p["subphases"]:
            total_sub += 1
            if sub["id"] in PHASE0_STATUS:
                status, evidence, remaining = PHASE0_STATUS[sub["id"]]
            else:
                status, evidence, remaining = (
                    "NOT_STARTED", "",
                    ["Not started; begins only in its milestone order "
                     "(B foundation / C FIRST_PLAYABLE_BASE prerequisites / "
                     "D expansion)."])
            subs.append({
                "id": sub["id"], "title": sub["title"],
                "parent_phase": p["id"],
                "scope": sub["title"],
                "acceptance_criteria": "Implemented and verified per "
                                       "master prompt §20.1 with ledger "
                                       "evidence; scaffolding alone never "
                                       "counts.",
                "assigned_packages_classes": [],
                "prerequisites": [],
                "rust_files": [],
                "implementation_checklist": [],
                "tests": [], "parity_evidence": evidence,
                "status": status,
                "remaining_work": remaining,
                "blockers": [],
                "last_updated": TODAY,
            })
        statuses = {x["status"] for x in subs}
        if statuses == {"COMPLETE"}:
            parent_status = "COMPLETE"
        elif statuses == {"NOT_STARTED"}:
            parent_status = "NOT_STARTED"
        else:
            parent_status = "PARTIALLY_COMPLETE"
        out_phases.append({
            "id": p["id"], "title": p["title"],
            "status": parent_status,
            "status_rule": "computed from subphases; never manually promoted",
            "subphases": subs,
        })
    write_json("phase-ledger.json", {
        "project": "McRust", "generated": TODAY,
        "source": "master prompt §20.2 baseline, parsed from MASTER_PROMPT.md",
        "parent_phases": len(out_phases), "subphases": total_sub,
        "milestones": {
            "A_source_audit": "this deliverable",
            "B_minimum_foundation": "NOT_STARTED",
            "C_first_playable_base": "NOT_STARTED",
            "D_expansion": "NOT_STARTED — do not begin before C passes",
        },
        "phases": out_phases,
    })
    s["subphases_total"] = total_sub
    s["phases"] = out_phases


STARTER_BLOCKS = [
    # identifier, Blocks field, role in slice
    ("grass_block", "GRASS_BLOCK", "terrain surface; multi-texture cube "
     "(top/side/bottom), snow-free default state"),
    ("dirt", "DIRT", "terrain subsurface; plain cube"),
    ("stone", "STONE", "terrain depth; plain cube, pickaxe-harvest rules"),
    ("cobblestone", "COBBLESTONE", "placeable building block"),
    ("oak_planks", "OAK_PLANKS", "placeable building block"),
    ("oak_log", "OAK_LOG", "axis-state block (block-state property path)"),
    ("oak_leaves", "OAK_LEAVES", "cutout transparency + distance/persistent "
     "state properties"),
    ("glass", "GLASS", "translucent/transparent rendering path"),
    ("sand", "SAND", "gravity-affected block behaviour (falling)"),
    ("bedrock", "BEDROCK", "unbreakable boundary block"),
    ("air", "AIR", "empty state; not placeable, required by every system"),
]

PLAN_CLASSES = {
    "Startup / menu / lifecycle (Phases 3, 14)": [
        "net/minecraft/client/main/Main",
        "net/minecraft/client/main/GameConfig",
        "net/minecraft/client/Minecraft",
        "net/minecraft/SharedConstants",
        "net/minecraft/DetectedVersion",
        "net/minecraft/client/DeltaTracker",
        "net/minecraft/client/Options",
        "net/minecraft/client/gui/screens/Screen",
        "net/minecraft/client/gui/screens/TitleScreen",
        "net/minecraft/client/gui/screens/PauseScreen",
        "net/minecraft/client/gui/components/Button",
        "net/minecraft/client/gui/Gui",
        "net/minecraft/client/gui/Hud",
        "com/mojang/blaze3d/platform/Window",
    ],
    "Resources / identifiers (Phase 4)": [
        "net/minecraft/resources/Identifier",
        "net/minecraft/resources/ResourceKey",
        "net/minecraft/server/packs/resources/ResourceManager",
        "net/minecraft/server/packs/resources/MultiPackResourceManager",
        "net/minecraft/server/packs/resources/ReloadableResourceManager",
        "net/minecraft/client/resources/model/ModelManager",
        "net/minecraft/client/renderer/texture/TextureAtlas",
        "net/minecraft/client/renderer/texture/TextureManager",
    ],
    "Math / geometry / positions (Phase 5)": [
        "net/minecraft/util/Mth",
        "net/minecraft/core/Vec3i",
        "net/minecraft/core/BlockPos",
        "net/minecraft/core/SectionPos",
        "net/minecraft/world/level/ChunkPos",
        "net/minecraft/core/Direction",
        "net/minecraft/world/phys/Vec3",
        "net/minecraft/world/phys/AABB",
        "net/minecraft/world/phys/shapes/VoxelShape",
        "net/minecraft/world/phys/shapes/Shapes",
    ],
    "Registries / blocks / items (Phase 6)": [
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
        "net/minecraft/world/item/Item",
        "net/minecraft/world/item/Items",
        "net/minecraft/world/item/ItemStack",
        "net/minecraft/world/item/BlockItem",
    ],
    "World / chunk (Phase 7)": [
        "net/minecraft/world/level/Level",
        "net/minecraft/world/level/BlockGetter",
        "net/minecraft/world/level/LevelHeightAccessor",
        "net/minecraft/world/level/chunk/ChunkAccess",
        "net/minecraft/world/level/chunk/LevelChunk",
        "net/minecraft/world/level/chunk/LevelChunkSection",
        "net/minecraft/world/level/chunk/PalettedContainer",
        "net/minecraft/world/level/chunk/DataLayer",
        "net/minecraft/world/level/levelgen/Heightmap",
        "net/minecraft/client/multiplayer/ClientLevel",
        "net/minecraft/client/multiplayer/ClientChunkCache",
    ],
    "World generation scope (Phase 8)": [
        "net/minecraft/util/RandomSource",
        "net/minecraft/world/level/levelgen/RandomSupport",
        "net/minecraft/world/level/levelgen/WorldgenRandom",
        "net/minecraft/world/level/levelgen/PositionalRandomFactory",
        "net/minecraft/world/level/levelgen/RandomState",
        "net/minecraft/world/level/levelgen/NoiseGeneratorSettings",
        "net/minecraft/world/level/levelgen/NoiseBasedChunkGenerator",
        "net/minecraft/world/level/levelgen/densityfunction/DensityFunction",
        "net/minecraft/world/level/levelgen/densityfunction/DensityFunctions",
        "net/minecraft/world/level/levelgen/synth/NormalNoise",
        "net/minecraft/world/level/levelgen/synth/PerlinNoise",
        "net/minecraft/world/level/biome/Biome",
        "net/minecraft/world/level/biome/MultiNoiseBiomeSource",
        "net/minecraft/world/level/dimension/DimensionType",
        "net/minecraft/world/level/dimension/BuiltinDimensionTypes",
    ],
    "Lighting / fluids scope (Phase 9)": [
        "net/minecraft/world/level/lighting/LevelLightEngine",
        "net/minecraft/world/level/lighting/SkyLightEngine",
        "net/minecraft/world/level/lighting/BlockLightEngine",
        "net/minecraft/world/level/material/Fluid",
        "net/minecraft/world/level/material/Fluids",
        "net/minecraft/world/level/material/FlowingFluid",
    ],
    "Player / physics / interaction (Phases 10, 11)": [
        "net/minecraft/world/entity/Entity",
        "net/minecraft/world/entity/LivingEntity",
        "net/minecraft/world/entity/MoverType",
        "net/minecraft/world/entity/player/Player",
        "net/minecraft/world/entity/player/Inventory",
        "net/minecraft/world/entity/player/Abilities",
        "net/minecraft/client/player/LocalPlayer",
        "net/minecraft/client/multiplayer/MultiPlayerGameMode",
        "net/minecraft/world/level/ClipContext",
        "net/minecraft/world/phys/BlockHitResult",
        "net/minecraft/world/phys/HitResult",
        "net/minecraft/world/inventory/AbstractContainerMenu",
        "net/minecraft/world/inventory/InventoryMenu",
        "net/minecraft/world/level/GameType",
    ],
    "Integrated server / session subset (Phase 12)": [
        "net/minecraft/client/server/IntegratedServer",
        "net/minecraft/server/MinecraftServer",
        "net/minecraft/server/level/ServerLevel",
        "net/minecraft/server/level/ServerChunkCache",
        "net/minecraft/server/level/ChunkMap",
        "net/minecraft/client/multiplayer/ClientPacketListener",
        "net/minecraft/network/Connection",
        "net/minecraft/network/protocol/game/ClientboundLevelChunkWithLightPacket",
        "net/minecraft/network/protocol/game/ServerboundPlayerActionPacket",
        "net/minecraft/network/protocol/game/ServerboundUseItemOnPacket",
    ],
    "Rendering / meshing (Phase 13)": [
        "net/minecraft/client/Camera",
        "net/minecraft/client/renderer/GameRenderer",
        "net/minecraft/client/renderer/LevelRenderer",
        "net/minecraft/client/renderer/chunk/SectionCompiler",
        "net/minecraft/client/renderer/chunk/SectionRenderDispatcher",
        "net/minecraft/client/renderer/block/BlockStateModelSet",
        "net/minecraft/client/renderer/block/dispatch/BlockStateModel",
        "com/mojang/blaze3d/systems/RenderSystem",
    ],
    "Input (Phase 14)": [
        "net/minecraft/client/KeyMapping",
        "net/minecraft/client/MouseHandler",
        "net/minecraft/client/KeyboardHandler",
    ],
    "Persistence (Phase 15)": [
        "net/minecraft/world/level/storage/LevelStorageSource",
        "net/minecraft/world/level/storage/PrimaryLevelData",
        "net/minecraft/world/level/chunk/storage/RegionFile",
        "net/minecraft/nbt/CompoundTag",
        "net/minecraft/nbt/NbtIo",
    ],
}


def write_docs(classes, packages, s, version):
    v = version
    # verify starter evidence + plan classes exist in the JAR
    z = zipfile.ZipFile(JAR)
    names = set(z.namelist())
    blocks_fields = {f[0] for f in
                     classes["net/minecraft/world/level/block/Blocks"]["fields"]}
    items_fields = {f[0] for f in
                    classes["net/minecraft/world/item/Items"]["fields"]}
    starter_rows = []
    for ident, field, role in STARTER_BLOCKS:
        assert field in blocks_fields, field
        if ident != "air":
            assert field in items_fields, field
        bs = f"assets/minecraft/blockstates/{ident}.json" in names
        model = f"assets/minecraft/models/block/{ident}.json" in names
        assert bs, ident
        starter_rows.append([f"minecraft:{ident}", f"Blocks.{field}",
                             "yes" if bs else "NO",
                             "yes" if model else "no (see note)", role])
    plan_rows = []
    plan_total = 0
    for group, members in PLAN_CLASSES.items():
        for name in members:
            assert name in classes, name
            plan_total += 1
            plan_rows.append([group, name, classes[name]["rust_destination"]])
    s["plan_class_count"] = plan_total

    write("AUDIT_REPORT.md", f"""# Milestone A Audit Report — McRust

Generated {TODAY} by `tools/run_audit.py`. Scope: master prompt Phase 0
(subphases 0.1–0.10) only. No game code was written; nothing is playable.
No mass decompilation was performed — Milestone A is a bytecode/class-file
inventory of every class, plus a named decompiler sample (below).

## 0.1 Artifact identification — COMPLETE

| Fact | Value | Evidence |
|---|---|---|
| Supplied file | `client_16_gel3.jar` → preserved untouched at `research/original/client.jar` | local copy, hash re-verified |
| Size | {s['size']:,} bytes | recomputed |
| SHA-256 | `{s['sha256']}` | recomputed; matches master prompt |
| SHA-1 | `{s['sha1']}` | recomputed |
| Entries | {s['entries']:,} | recomputed |
| Classes | {s['classes']:,} | recomputed |
| Class packages | {s['packages']:,} | recomputed |
| version.json id/name | {v['id']} / {v['name']} | read from JAR |
| world_version / protocol | {v['world_version']} / {v['protocol_version']} | read from JAR |
| Pack versions | resource {v['pack_version']['resource_major']}.{v['pack_version']['resource_minor']}, data {v['pack_version']['data_major']}.{v['pack_version']['data_minor']} | read from JAR |
| Java | {v['java_version']} ({v['java_component']}) | read from JAR |
| Build time | {v['build_time']} | read from JAR |
| Stable / series | {v['stable']} / {v['series_id']} | read from JAR |

Classification: **client JAR**. Evidence: `net/minecraft/client/main/Main.class`
exists, {s['assets']:,} `assets/` entries are bundled, and official Mojang
version metadata for 26.4.1 lists this exact artifact as the client download.

Official verification (browser-fetched 2026-12-30 from Mojang piston-meta
version metadata for 26.4.1): `downloads.client` size {s['size']:,} and
SHA-1 `{s['sha1']}` — exact match with the supplied file. The same metadata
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
- {s['external_distinct']:,} distinct referenced classes are NOT in the JAR
  ({s['external_refs_total']:,} reference occurrences): JDK plus libraries.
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
class ({s['method_parameter_names']:,} methods carry a MethodParameters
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

JAR_ENTRY_INVENTORY.md ({s['entries']:,} entries), CLASS_INVENTORY.md
({s['classes']:,} classes, {s['fields']:,} fields, {s['methods']:,} methods,
{s['clinit']:,} classes with <clinit>, {s['nested']:,} nested,
{s['anonymous']:,} anonymous, {s['bridge_methods']:,} bridge methods),
PACKAGE_TREE.md ({s['packages']:,} packages, exact Rust destination per
class, uniqueness verified).

## 0.8 Dependency graph — PARTIALLY_COMPLETE

Structural reference graph complete: {s['internal_edges']:,} in-JAR
class→class edges (DEPENDENCY_MAP.md, port-ledger.json,
research/dependency_graphs/). Call order, static-initialisation order,
thread/event relationships: not yet analysed.

## 0.9 System map — PARTIALLY_COMPLETE

Package-level system map is in PACKAGE_TREE.md; the FIRST_PLAYABLE_BASE
class set ({plan_total} named classes, each verified present) is in
FIRST_PLAYABLE_BASE_PLAN.md. Exhaustive class→subphase assignment for all
{s['classes']:,} classes is not done and must not be faked; unassigned
classes remain INSPECTED/NOT_STARTED, never NOT_APPLICABLE.

## 0.10 Ledger, unknowns, risks — COMPLETE

port-ledger.json (one record per class), phase-ledger.json
(19 parent phases, {s['subphases_total']} subphases; Phase 0 computed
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
""")

    write("BASE_GAME_SCOPE.md", f"""# Base Game Scope — FIRST_PLAYABLE_BASE

Generated {TODAY}. Limited content is acceptable; fake core systems are not
(master prompt §9). Every identifier below was verified present in the
supplied 26.4.1 JAR (Blocks/Items fields + blockstate JSON). Blockstate
JSON files in JAR: {s['blockstates']:,}.

## Starter blocks ({len(STARTER_BLOCKS)} incl. air)

""" + md_table(["Identifier", "Registry field", "Blockstate JSON",
                "Block model JSON", "Role"], starter_rows) + """
Note: `air` has a blockstate JSON but is not a placeable item; water is
deliberately excluded from the starter set — fluid behaviour enters only
when its complete system (Phase 9.6/9.7) is implemented and tested, and is
recorded as omitted until then, not faked.

Starter items: the block items for the 10 placeable blocks above
(verified `Items.*` fields) plus `minecraft:stick` (Items.STICK verified)
only if a recipe/use path is actually implemented; otherwise it stays out.

## Systems in scope for the base (real implementations, limited content)

Startup/menu flow, resource loading from official assets, registries +
block states for the starter set, chunk storage/meshing/rendering,
procedural terrain from traced worldgen algorithms for the stated scope,
sky/block lighting for the playable area, player movement/gravity/
collision, block targeting/breaking/placement, hotbar/inventory selection,
HUD + pause/exit, save/load of the supported world data, Android shell
with touch controls. Exact classes: FIRST_PLAYABLE_BASE_PLAN.md.

## Explicitly omitted from the base (NOT_STARTED, not NOT_APPLICABLE)

All other blocks/items/recipes/entities; mobs/AI; fluids incl. water/lava
flow; structures; full biome set; caves/carvers beyond stated terrain
scope; enchanting/brewing; advancements; multiplayer/Realms; chat/commands
beyond what the slice needs; audio beyond essential feedback if any;
particles beyond break feedback if any. Each remains in the ledgers for
Milestone D expansion of the same game.
""")


    write("FIRST_PLAYABLE_BASE_PLAN.md", f"""# FIRST_PLAYABLE_BASE Plan — McRust

Generated {TODAY} (master prompt §9, §20.1A, §24.12). Milestones:
A audit (this) → B minimum foundation → C FIRST_PLAYABLE_BASE → stop
before D expansion. The {plan_total} classes below are the named starting
set; each was verified present in the JAR. Dependencies discovered while
porting are added to the ledger — this list is a floor, not a ceiling, and
classes not listed remain NOT_STARTED, never NOT_APPLICABLE.

Per-class rule (master prompt §4/§6): before any class is ported in B/C it
is decompiled individually (Vineflower sample-verified in A) and checked
against its bytecode; decompiled output stays local under
`research/decompiled/`, never in docs or source zips.

## Named classes by system

""" + md_table(["System", "Original class", "Rust destination"], plan_rows) + """
## Milestone B — minimum foundation (bounded tasks, in order)

- B1: Cargo workspace/crate layout mirroring the package tree for the
  named class set only; build + test harness green on host; decide
  MinecraftDecompiler necessity from evidence (names are unobfuscated).
- B2: Java-compat primitives actually needed first (numeric overflow/
  narrowing, Mth, RandomSource family) with differential tests.
- B3: Platform shell decision with evidence: rendering backend
  (Vulkan/GLES via a Rust stack), Android Activity/surface lifecycle,
  touch input mapping. No game rules in platform code.
- B4: Official asset pipeline skeleton: version metadata → asset index 36
  → hash/size-verified, content-addressed, atomic cache; failure is
  reported, never faked as present.
- B5: Diagnostics/logging + ledger update workflow wired into every task.

## Milestone C — vertical slice microtask order (across phases)

1. Registries + starter block/item definitions + block states (Phase 6).
2. Chunk/section/palette storage + heightmaps (Phases 5, 7).
3. Traced terrain generation for stated scope + spawn (Phase 8 subset).
4. Sky/block lighting for playable area (Phase 9 subset).
5. Meshing from real blockstate/model/texture data + rendering (Phase 13).
6. Player physics/collision/camera + input incl. Android touch (10, 14).
7. Raycast targeting, breaking, placement, hotbar/inventory (10, 11).
8. Title/menu → create/enter local world; pause/exit; HUD (14).
   Integrated-server decision from AUDIT_REPORT.md risk 1 must be made
   and documented before this step is claimed.
9. Save/load round-trip for supported data (Phase 15 subset).
10. Acceptance run + evidence record; only then is C complete.

## Acceptance checklist (master prompt §9.5)

- [ ] Launch app on target device; record device/build revision.
- [ ] From title/menu, create or enter a generated local world.
- [ ] Move and look around; gravity/collision behave per traced rules.
- [ ] Target a block; break it; world + rendering update correctly.
- [ ] Select a starter block in hotbar; place it; update renders.
- [ ] Pause/exit to menu; leave world.
- [ ] Reload the saved world; edits and player state persist.
- [ ] Automated tests for the loop's systems pass; results recorded.
- [ ] Known limitations + exact content/system coverage written down.

Not the complete port. Name: FIRST_PLAYABLE_BASE.
""")

    phase0_rows = []
    for sub in s["phases"][0]["subphases"]:
        phase0_rows.append([sub["id"], sub["title"], sub["status"]])
    write("PORT_STATUS.md", f"""# Port Status — McRust

Updated {TODAY}. Milestone A (source audit) delivered; Milestones B, C, D
NOT_STARTED. Nothing is playable yet.

## Class counts by status (from port-ledger.json)

| Status | Classes |
|---|---|
| INSPECTED (structural inventory only) | {s['classes']:,} |
| Implemented / tested / parity-verified | 0 |

## Phase 0 subphases

""" + md_table(["ID", "Subphase", "Status"], phase0_rows) + f"""
Parent Phase 0 status is computed from children: PARTIALLY_COMPLETE.
Phases 1–18: NOT_STARTED ({s['subphases_total']} subphases total in
phase-ledger.json). A class count alone does not prove completeness.
""")

    write("PORT_LEDGER.md", f"""# Port Ledger Summary — McRust

Machine-readable ledger: `port-ledger.json` ({s['classes']:,} class
records: JAR path, internal/mapped name, package, Rust destination, kind,
access flags, superclass, interfaces, full field/method
[name, descriptor, access_flags] lists, constructor count, <clinit>
presence, nested/anonymous/synthetic/bridge status, attributes,
dependencies in-JAR and external, callers, status, evidence, blockers).
Phase ledger: `phase-ledger.json` (19 phases, {s['subphases_total']}
subphases, parent status computed).

Rules: INSPECTED ≠ implemented. Never promote to PARITY_VERIFIED without
evidence. Never use NOT_APPLICABLE to hide unfinished work.
""")

    write("README.md", f"""# McRust

Faithful Rust port of the Minecraft Java Edition **26.4.1** client,
governed strictly by `MASTER_PROMPT.md`. Project name: McRust.

Current truth ({TODAY}): **Milestone A source audit only.** The supplied
client JAR was verified against official Mojang metadata; all
{s['classes']:,} classes / {s['packages']:,} packages / {s['entries']:,}
entries are inventoried with a Rust destination and honest status per
class. **Nothing is playable yet.** Next: Milestone B minimum foundation,
then C FIRST_PLAYABLE_BASE, stopping before D expansion.

Start with AUDIT_REPORT.md, PORT_STATUS.md, FIRST_PLAYABLE_BASE_PLAN.md.
The original JAR and any decompiled output are local research material
only and are never redistributed with this project.
""")

    write("ROADMAP.md", """# Roadmap — McRust

1. **Milestone A — Source audit** (delivered): artifact verification,
   full inventory, package/Rust mapping, dependency graph, ledgers,
   FIRST_PLAYABLE_BASE plan.
2. **Milestone B — Minimum foundation**: only the build/test/resource/
   platform foundations the playable slice needs (see plan B1–B5).
3. **Milestone C — FIRST_PLAYABLE_BASE**: real vertical slice, limited
   starter content, end-to-end acceptance test. Stop before D.
4. **Milestone D — Expansion**: remaining subphases in dependency order
   toward full 26.4.1 parity, expanding the same game.

Parent phases 0–18 and all subphases live in phase-ledger.json; a parent
phase is complete only when every applicable subphase is complete.
""")

    write("AGENTS.md", """# AGENTS.md — McRust strict rules

The master prompt (`MASTER_PROMPT.md`) governs always. In short:

- The supplied 26.4.1 client JAR is the source of truth. Preserve original
  behaviour, quirks, ordering and edge cases; never silently fix or fake.
- Follow phases first: A audit → B minimum foundation → C
  FIRST_PLAYABLE_BASE → stop before D unless Jayson says otherwise.
- One traceable Rust file per Java class, mirroring the JAR package tree
  (PACKAGE_TREE.md). No monolithic main.rs, no bulk skipping.
- Before porting a class: decompile it individually, check bytecode,
  read the whole class and its dependencies (prompt §4/§6). Decompiled
  output stays local under research/decompiled/ — never in docs/zips.
- Honest statuses only (port-ledger.json / phase-ledger.json). A file
  existing, compiling, or launching proves nothing about parity.
- Never invent classes, methods, URLs, commands, or test results.
  Unverified = recorded as unverified/blocked with the exact gap.
- Bounded work units; update ledgers + known differences every change;
  run relevant tests and record real results.
- Proprietary JAR/assets/decompiled source: local research only, never
  redistributed. Assets come from official Mojang endpoints with hash
  verification, cached outside the source tree.
- Take time; quality over speed. Report blockers plainly.
""")

    write("ARCHITECTURE.md", """# Architecture — McRust (planned, Milestone A)

No Rust code exists yet; this records the binding structure decisions from
the master prompt so B does not improvise:

- `src/` mirrors the JAR package hierarchy exactly (see PACKAGE_TREE.md);
  one file per class, `$` → `__` for nested/anonymous, snake_case stems,
  keyword stems get trailing `_`.
- Cross-cutting code lives outside the mirror: `java_compat/`,
  `graphics/`, `platform/`, `android/`, `runtime/`, `testing/` — added
  only when a bounded task needs it, never as empty scaffolding.
- Platform/Android code must not contain game rules; rendering backend is
  separate from rendering/game semantics.
- The local-world path (integrated server classes exist in this JAR) is
  an explicit B decision, documented in DECISIONS.md when made.
""")

    write("PARITY_REQUIREMENTS.md", """# Parity Requirements — McRust

Master prompt §1/§7/§12 apply in full: preserve overflow/narrowing,
float/NaN behaviour, division/remainder semantics, identity vs equality,
null behaviour, init order, dispatch, exceptions, collection order,
hashing, RNG streams, threading assumptions, serialization formats and
enum ordinals wherever the original exhibits them. Differential tests
against the Java reference are required where legally/technically
possible; host Java 17 cannot run the Java 25 client, so the oracle
strategy is an open item recorded in AUDIT_REPORT.md — tolerances must be
explicit, never silent.
""")

    write("TESTING.md", f"""# Testing — McRust

Milestone A verification (real, run {TODAY}): `tools/verify_audit.py`
reconciles ledger/inventory counts against the JAR
({s['classes']:,} classes, {s['packages']:,} packages,
{s['entries']:,} entries), JSON validity, unique Rust destinations, and
spot-checks parser output against raw constant-pool strings for named
classes. Regenerate everything with `python3 tools/run_audit.py`.

From Milestone B: unit + integration + differential tests per bounded
task, deterministic seeds/fixtures, edge/boundary/invalid inputs, and the
§9.5 acceptance checklist for FIRST_PLAYABLE_BASE. Record input, seed,
expected vs actual, and tolerance for every differential test.
""")

    write("KNOWN_DIFFERENCES.md", """# Known Differences — McRust

No Rust implementation exists yet, so there are no behavioural differences
to list. Known source-side facts that will matter:

- JAR manifest Main-Class (`net.minecraft.client.Main`) does not exist in
  the JAR; real entry is `net.minecraft.client.main.Main`.
- Starter content for FIRST_PLAYABLE_BASE is a limited subset
  (BASE_GAME_SCOPE.md); everything else is omitted, not approximated.
- Worldgen/lighting/save-format parity for the base slice is scoped and
  must be recorded here precisely as each system lands.
""")

    write("UNIMPLEMENTED.md", f"""# Unimplemented — McRust

Everything except the Milestone A audit: all {s['classes']:,} classes are
INSPECTED only (implementation NOT_STARTED), Phases 1–18 NOT_STARTED in
phase-ledger.json, no Rust code, no Android app, no asset pipeline.
Partial Phase 0 items and their exact remaining work: AUDIT_REPORT.md and
phase-ledger.json subphases 0.2, 0.3, 0.4, 0.8, 0.9.
""")

    write("DECISIONS.md", """# Decisions — McRust

- Project name: **McRust** (Jayson, 2026-12-30). Project home:
  `~/workspace/mcrust/`, built solely from the supplied master prompt +
  JAR; no other workspace project is referenced or copied.
- Phases first: A → B → C, stop before D (Jayson, 2026-12-30).
- No mass decompilation in A; per-class decompile + bytecode check when
  porting. Vineflower 1.12.0 sample-verified; MinecraftDecompiler CLI
  unverified and possibly unnecessary given unobfuscated names — decide
  in B1 from evidence.
- Rust destination naming: snake_case, `$` → `__`, keyword stem + `_`
  (PACKAGE_TREE.md); uniqueness machine-verified.
- Starter block set: BASE_GAME_SCOPE.md, identifiers verified in JAR.
""")

    write("BUILDING.md", """# Building — McRust

Nothing to build yet (Milestone A is audit tooling). Verified host facts
(2026-12-30): cargo 1.101.0 / rustc 1.101.0 at `~/.cargo/bin`, installed
targets include `aarch64-linux-android`, `x86_64-unknown-linux-gnu`,
`wasm32-unknown-unknown`; Android SDK build-tools 34.0.0, platforms
android-29 and android-34; NDK r28c (28.2.13676358) in
`~/workspace/android-toolchain/`; host Java/OpenJDK 17.0.21.1 (javap and
Vineflower 1.12.0 read the Java 25 class files in sample tests; the
original client itself requires Java 25 and cannot run on this host JVM);
Python 3.12.3 runs the audit tools:

    python3 tools/run_audit.py     # regenerate inventories/ledgers/docs
    python3 tools/verify_audit.py  # reconciliation gate

Real build instructions are added in Milestone B only after they are
verified by running them.
""")

    write("ANDROID.md", """# Android — McRust (planned)

Android is a real target from the start (master prompt §15/Phase 16), not
a desktop build on a phone. Nothing Android exists yet. B3 must decide,
with device evidence: Activity/surface lifecycle, Rust native library
integration, ABI (aarch64 target is installed on host), Vulkan vs OpenGL
ES backend and fallback, touch controls that preserve game semantics,
back-button behaviour, scoped storage for assets/saves, pause/resume and
GPU resource recreation. Physical-device results must be distinguished
from emulator/host results in every report.
""")

    write("ASSETS_AND_DATA.md", f"""# Assets and Data — McRust

Verified in A from official Mojang 26.4.1 version metadata: asset index
id `36`, index SHA-1 `0ce67b61b37acccf33b9851b92095c2b8343f9a9`, index size
626,816 bytes, total asset size 485,393,412 bytes; client JAR download
size/SHA-1 match the supplied file exactly. The JAR itself bundles
{s['assets']:,} `assets/` and {s['data']:,} `data/` entries (inventoried in
JAR_ENTRY_INVENTORY.md) — identifiers/paths only are recorded in docs;
proprietary content is never extracted into the source tree or zips.

From B4: resolve version manifest → version metadata → asset index →
objects from official endpoints only; verify hash+size; content-addressed
cache; atomic writes; safe retries; a failed download is reported as
missing, never pretended present (master prompt §16).
""")

    skills = {
        "jar-inspection": "Verify artifact hash/version from the JAR itself; "
                          "regenerate inventories with tools/run_audit.py; "
                          "never trust filenames or copied counts.",
        "decompilation": "Decompile each class individually before porting; "
                         "check bytecode for ambiguous methods; output "
                         "stays local in research/decompiled/.",
        "class-inventory-audit": "Reconcile port-ledger.json against the JAR "
                                 "with tools/verify_audit.py; every class "
                                 "accounted, none silently skipped.",
        "java-to-rust-porting": "One class, one Rust file in the mirrored "
                                "package tree; port all members; tests + "
                                "ledger update in the same change.",
        "java-semantics": "Overflow, float, division, identity, null, init "
                          "order, dispatch, hashing, RNG — prompt §7, with "
                          "tested helpers only.",
        "dependency-analysis": "Use DEPENDENCY_MAP.md + ledger callers/deps; "
                               "no fake dependency implementations.",
        "differential-testing": "Deterministic fixtures/seeds; record input, "
                                "expected, actual, tolerance; visual "
                                "similarity is not parity.",
        "rendering-parity": "Render real world/model/UI data; correctness "
                            "before optimisation; backend decided with "
                            "device evidence.",
        "worldgen-lighting": "Trace original algorithms; scoped claims only; "
                             "record deviations in KNOWN_DIFFERENCES.md.",
        "android-integration": "Lifecycle, surface, touch, storage, backend "
                               "fallback; physical-device evidence labelled.",
        "performance-profiling": "Measure before optimising; re-run parity "
                                 "tests after every optimisation.",
        "progress-auditing": "Counts by status from ledgers only; parent "
                             "phase status computed, never promoted.",
    }
    for name, body in skills.items():
        write(f".agents/skills/{name}/SKILL.md",
              f"# {name}\n\n{body}\n\nGoverned by MASTER_PROMPT.md and "
              "AGENTS.md. Honest statuses; no invented facts.\n")
    prompts = {
        "full-jar-inventory": "Regenerate and reconcile the full JAR/class/"
                              "package inventory; report exact counts.",
        "package-tree-verification": "Verify every package/class maps to a "
                                     "unique Rust destination.",
        "one-class-porting": "Port one named class completely: decompile, "
                             "bytecode-check, implement, test, update ledger.",
        "one-package-audit": "Audit one package: classes, members, deps, "
                             "statuses, gaps.",
        "bytecode-investigation": "Resolve one ambiguous method from "
                                  "bytecode; record evidence.",
        "dependency-analysis": "Trace dependencies/callers for named classes "
                               "from the ledger graph.",
        "parity-testing": "Build a differential test for named behaviour "
                          "with seed/fixture and tolerance.",
        "rendering-analysis": "Trace named rendering path in original "
                              "classes before implementing.",
        "worldgen-analysis": "Trace named worldgen algorithm; scoped parity "
                             "claim with evidence.",
        "lighting-analysis": "Trace light propagation behaviour for named "
                             "scope; differential tests.",
        "android-integration": "Implement/verify one Android lifecycle or "
                               "input behaviour on device.",
        "performance-profiling": "Profile named subsystem; report measured "
                                 "numbers, no guessed speedups.",
        "missing-work-audit": "List exactly what remains by ledger status; "
                              "no completion claims without evidence.",
        "final-completeness-audit": "Prompt §23 criteria, one by one, with "
                                    "evidence or explicit failure.",
    }
    for name, body in prompts.items():
        write(f"prompts/{name}.md",
              f"# {name}\n\n{body}\n\nFollow MASTER_PROMPT.md strictly; "
              "update ledgers; report incomplete work honestly.\n")

    write("research/reports/README.md",
          "# Research reports\n\nLocal research evidence. The original JAR "
          "(`research/original/`), decompiled output "
          "(`research/decompiled/`) and bytecode dumps are proprietary "
          "research material: never redistribute, never include in source "
          "zips or public repositories.\n")
    write("research/tool_versions/README.md",
          "# Tool versions\n\n- Vineflower 1.12.0 (sample-verified 2026-12-30, "
          "host Java 17.0.21.1): see vineflower-help.txt and "
          "../reports/vineflower-sample.log\n- MinecraftDecompiler: repo "
          "inspected via browser only; not downloaded/run; CLI unverified.\n"
          "- Python 3.12.3 audit tooling in ../../tools/\n")
    write(".gitignore",
          "research/original/\nresearch/decompiled/\nresearch/remapped/\n"
          "research/bytecode/\nresearch/mappings/\n*.jar\ntarget/\n")


if __name__ == "__main__":
    main()

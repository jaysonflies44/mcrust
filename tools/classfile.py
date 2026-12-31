#!/usr/bin/env python3
"""Minimal, dependency-free Java class-file parser for the McRust audit.

Parses structural metadata only: constant pool, access flags, this/super/
interfaces, fields, methods, class attributes (InnerClasses, NestHost,
NestMembers, EnclosingMethod, Record, Signature, SourceFile,
BootstrapMethods, PermittedSubclasses, annotation presence), and referenced
classes from the constant pool and member descriptors.

It does NOT interpret bytecode instructions. Behavioural analysis happens
per class during porting (master prompt sections 4 and 6).
"""
import re
import struct

ACCESS_FLAGS = {
    0x0001: "public", 0x0002: "private", 0x0004: "protected",
    0x0008: "static", 0x0010: "final", 0x0020: "super/synchronized",
    0x0040: "volatile/bridge", 0x0080: "transient/varargs",
    0x0100: "native", 0x0200: "interface", 0x0400: "abstract",
    0x0800: "strict", 0x1000: "synthetic", 0x2000: "annotation",
    0x4000: "enum", 0x8000: "module/mandated",
}

# Constant-pool tag -> payload size in bytes (None = variable)
_CP_SIZES = {3: 4, 4: 4, 5: 8, 6: 8, 7: 2, 8: 2, 9: 4, 10: 4, 11: 4,
             12: 4, 15: 3, 16: 2, 17: 4, 18: 4, 19: 2, 20: 2}

_DESC_CLASS_RE = re.compile(r"L([A-Za-z0-9_$/]+);")


class Reader:
    def __init__(self, data):
        self.d = data
        self.p = 0

    def u1(self):
        v = self.d[self.p]; self.p += 1; return v

    def u2(self):
        v = struct.unpack_from(">H", self.d, self.p)[0]; self.p += 2; return v

    def u4(self):
        v = struct.unpack_from(">I", self.d, self.p)[0]; self.p += 4; return v

    def bytes(self, n):
        v = self.d[self.p:self.p + n]; self.p += n; return v

    def skip(self, n):
        self.p += n


def _utf8(raw):
    # Class files use modified UTF-8; for inventory purposes a lossy decode
    # of the (overwhelmingly ASCII) names is sufficient and is flagged by
    # the replacement character if it ever occurs.
    return raw.decode("utf-8", errors="replace")


def parse_class(data):
    r = Reader(data)
    magic = r.u4()
    if magic != 0xCAFEBABE:
        raise ValueError(f"bad magic {magic:#x}")
    minor, major = r.u2(), r.u2()
    cp_count = r.u2()
    cp = [None] * cp_count  # 1-based; entries: (tag, value)
    i = 1
    while i < cp_count:
        tag = r.u1()
        if tag == 1:
            cp[i] = (tag, _utf8(r.bytes(r.u2())))
        elif tag in (5, 6):  # long/double take two slots
            cp[i] = (tag, r.bytes(8))
            i += 1
        elif tag in _CP_SIZES:
            raw = r.bytes(_CP_SIZES[tag])
            if len(raw) == 2:
                cp[i] = (tag, struct.unpack(">H", raw)[0])
            elif len(raw) == 4:
                cp[i] = (tag, struct.unpack(">HH", raw))
            else:
                cp[i] = (tag, raw)
        else:
            raise ValueError(f"unknown constant pool tag {tag} at index {i}")
        i += 1

    def utf(idx):
        e = cp[idx]
        return e[1] if e and e[0] == 1 else None

    def class_name(idx):
        if idx == 0:
            return None
        e = cp[idx]
        return utf(e[1]) if e and e[0] == 7 else None

    access = r.u2()
    this_class = class_name(r.u2())
    super_class = class_name(r.u2())
    interfaces = [class_name(r.u2()) for _ in range(r.u2())]

    def members():
        out = []
        for _ in range(r.u2()):
            m_access, name_idx, desc_idx = r.u2(), r.u2(), r.u2()
            attr_names = []
            has_code = False
            for _ in range(r.u2()):
                a_name = utf(r.u2())
                a_len = r.u4()
                attr_names.append(a_name)
                if a_name == "Code":
                    has_code = True
                r.skip(a_len)
            out.append({
                "name": utf(name_idx),
                "descriptor": utf(desc_idx),
                "access_flags": m_access,
                "attributes": attr_names,
                "has_code": has_code,
            })
        return out

    fields = members()
    methods = members()

    class_attrs = {}
    for _ in range(r.u2()):
        a_name = utf(r.u2())
        a_len = r.u4()
        start = r.p
        if a_name == "InnerClasses":
            entries = []
            for _ in range(r.u2()):
                inner, outer, inner_name, inner_access = r.u2(), r.u2(), r.u2(), r.u2()
                entries.append({
                    "inner": class_name(inner),
                    "outer": class_name(outer) if outer else None,
                    "inner_name": utf(inner_name) if inner_name else None,
                    "access_flags": inner_access,
                })
            class_attrs[a_name] = entries
        elif a_name == "NestHost":
            class_attrs[a_name] = class_name(r.u2())
        elif a_name in ("NestMembers", "PermittedSubclasses"):
            class_attrs[a_name] = [class_name(r.u2()) for _ in range(r.u2())]
        elif a_name == "EnclosingMethod":
            cls_idx, method_idx = r.u2(), r.u2()
            method = None
            if method_idx:
                e = cp[method_idx]
                if e and e[0] == 12:
                    method = {"name": utf(e[1][0]), "descriptor": utf(e[1][1])}
            class_attrs[a_name] = {"class": class_name(cls_idx), "method": method}
        elif a_name == "Record":
            comps = []
            for _ in range(r.u2()):
                c_name, c_desc = utf(r.u2()), utf(r.u2())
                c_attrs = []
                for _ in range(r.u2()):
                    c_attrs.append(utf(r.u2()))
                    r.skip(r.u4())
                comps.append({"name": c_name, "descriptor": c_desc,
                              "attributes": c_attrs})
            class_attrs[a_name] = comps
        elif a_name in ("Signature", "SourceFile"):
            class_attrs[a_name] = utf(r.u2())
        elif a_name == "BootstrapMethods":
            class_attrs[a_name] = {"count": r.u2()}
            r.skip(a_len - 2)
        else:
            # Presence only (annotations, Module, etc.)
            class_attrs[a_name] = True
            r.skip(a_len)
        # Guard against any mis-sized attribute handling above.
        consumed = r.p - start
        if consumed < a_len:
            r.skip(a_len - consumed)
        elif consumed > a_len:
            raise ValueError(f"attribute {a_name} overran: {consumed} > {a_len}")

    # Referenced classes: CONSTANT_Class entries, field/method/interface
    # ref owners, and class types named in member descriptors.
    refs = set()
    for e in cp:
        if not e:
            continue
        if e[0] == 7:
            name = utf(e[1])
            if name:
                refs.add(name)
        elif e[0] in (9, 10, 11):
            owner = class_name(e[1][0])
            if owner:
                refs.add(owner)
    for m in fields + methods:
        refs.update(_DESC_CLASS_RE.findall(m["descriptor"] or ""))
    # Array class constants like "[Lnet/minecraft/...;" -> element type
    cleaned = set()
    for ref in refs:
        if ref.startswith("["):
            m = _DESC_CLASS_RE.search(ref)
            if m:
                cleaned.add(m.group(1))
        else:
            cleaned.add(ref)
    refs = cleaned
    refs.discard(this_class)

    return {
        "minor_version": minor,
        "major_version": major,
        "access_flags": access,
        "this_class": this_class,
        "super_class": super_class,
        "interfaces": interfaces,
        "fields": fields,
        "methods": methods,
        "attributes": class_attrs,
        "referenced_classes": sorted(refs),
        "constant_pool_count": cp_count,
    }


def flag_names(flags):
    return [name for bit, name in sorted(ACCESS_FLAGS.items()) if flags & bit]


def class_kind(info):
    flags = info["access_flags"]
    if flags & 0x2000:
        return "annotation"
    if flags & 0x0200:
        return "interface"
    if flags & 0x4000:
        return "enum"
    if "Record" in info["attributes"]:
        return "record"
    if flags & 0x8000:
        return "module"
    return "class"

#!/usr/bin/env python3
"""Extract the C3a/C3b worldgen JSON data from the audited client JAR.

The Rust port has zero external crates (no ZIP/inflate), so tests read
the density-function / noise / noise-settings JSON from
research/data_c3a/ instead of the JAR directly. That directory is
local research material (gitignored, never in source zips), exactly
like research/decompiled/. This script is the provenance: it copies
byte-for-byte from research/original/client.jar and records SHA-256
of every extracted file in research/data_c3a/MANIFEST.sha256.
tools/evidence_c3a.py re-verifies the manifest against the JAR.
"""
import hashlib
import os
import zipfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
JAR = os.path.join(ROOT, "research/original/client.jar")
OUT = os.path.join(ROOT, "research/data_c3a")
PREFIXES = (
    "data/minecraft/worldgen/density_function/",
    "data/minecraft/worldgen/noise/",
    "data/minecraft/worldgen/noise_settings/",
    # C3b: material rules/conditions + the fixed plains biome.
    "data/minecraft/worldgen/material_rule/",
    "data/minecraft/worldgen/material_condition/",
    # G8: full biome registry data, placed features, biome-source
    # parameter lists (overworld preset resolves in code).
    "data/minecraft/worldgen/biome/",
    "data/minecraft/worldgen/placed_feature/",
    "data/minecraft/worldgen/carver/",
    "data/minecraft/worldgen/multi_noise_biome_source_parameter_list/",
)
EXTRA_FILES = ()


def main():
    z = zipfile.ZipFile(JAR)
    names = sorted(
        n
        for n in z.namelist()
        if (n.startswith(PREFIXES) and n.endswith(".json")) or n in EXTRA_FILES
    )
    manifest = []
    for name in names:
        data = z.read(name)
        dest = os.path.join(OUT, name)
        os.makedirs(os.path.dirname(dest), exist_ok=True)
        with open(dest, "wb") as f:
            f.write(data)
        manifest.append(f"{hashlib.sha256(data).hexdigest()}  {name}")
    os.makedirs(OUT, exist_ok=True)
    with open(os.path.join(OUT, "MANIFEST.sha256"), "w") as f:
        f.write("\n".join(manifest) + "\n")
    print(f"extracted {len(names)} JSON files to research/data_c3a/")


if __name__ == "__main__":
    main()

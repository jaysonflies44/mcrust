#!/usr/bin/env python3
"""G6 evidence: better downloading screen.

Verifies the bootstrap facts the design rests on:
- menu_background / dirt / ascii font ship inside the
  client JAR and are NOT in asset index 36 (so no early
  small fetch is possible; procedural fallback until the
  JAR is extracted, OG texture/font after, cached-assets
  relaunch uses OG immediately).
- Whitelist/gui-assets include the OG textures.
- Version 0.9.0 consistent; Java reports real events
  (byte counts, Range resume) with no fake percent;
  JNI names match between Java and Rust.
Prints ALL CHECKS PASSED with a count.
"""
import json
import struct
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
jar = zipfile.ZipFile(ROOT / "research/original/client.jar")
names = set(jar.namelist())
checks = 0


def ok(cond, label):
    global checks
    assert cond, label
    checks += 1
    print("ok", label)


def png_dim(name):
    d = jar.read(name)
    assert d[:8] == b"\x89PNG\r\n\x1a\n", name
    return struct.unpack(">II", d[16:24])


# --- OG textures live in the JAR ---
for entry in [
    "assets/minecraft/textures/gui/menu_background.png",
    "assets/minecraft/textures/gui/inworld_menu_background.png",
    "assets/minecraft/textures/block/dirt.png",
    "assets/minecraft/textures/font/ascii.png",
]:
    ok(entry in names, f"JAR contains {entry}")
ok(png_dim("assets/minecraft/textures/block/dirt.png") == (16, 16),
   "dirt 16x16")
mb = png_dim("assets/minecraft/textures/gui/menu_background.png")
ok(mb[0] > 0 and mb[1] > 0, f"menu_background dims {mb}")

# --- ...and NOT in asset index 36 (no early fetch) ---
index_path = Path.home() / ".cache/mcrust/assets/indexes/36.json"
ok(index_path.exists(), "cached asset index 36 present")
objects = json.loads(index_path.read_text())["objects"]
for key in [
    "minecraft/textures/gui/menu_background.png",
    "minecraft/textures/block/dirt.png",
    "minecraft/textures/font/ascii.png",
]:
    ok(key not in objects, f"asset index lacks {key} (early fetch impossible)")
ok("minecraft/textures/gui/title/background/panorama_0.png" in objects,
   "asset index has panorama_0 (existing early fetch)")

# --- extraction whitelist + gui assets wiring ---
client_data = (ROOT / "src/platform/client_data.rs").read_text()
ok("assets/minecraft/textures/gui/menu_background.png" in client_data,
   "extract whitelist includes menu_background")
gui_assets = (ROOT / "src/platform/gui_assets.rs").read_text()
ok('"menu_background"' in gui_assets, "gui assets load menu_background")

# --- version consistency 0.9.0 ---
ok('version = "0.9.0"' in (ROOT / "Cargo.toml").read_text(), "Cargo 0.9.0")
manifest = (ROOT / "android/AndroidManifest.xml").read_text()
ok('android:versionName="0.9.0"' in manifest
   and 'android:versionCode="9"' in manifest, "manifest 0.9.0 (9)")
java = (ROOT / "android/java/dev/mcrust/McRustActivity.java").read_text()
ok('User-Agent", "McRust/0.9.0"' in java, "Java user-agent 0.9.0")
gui_rs = (ROOT / "src/android/gui.rs").read_text()
ok("McRust 0.9.0" in gui_rs, "Rust GUI version text 0.9.0")

# --- Java real events, resume, no fake progress ---
for needle in [
    "nativeDownloadEvent",
    "nativeBootstrapCache",
    'event("phase:manifest"',
    'event("phase:metadata"',
    'event("phase:jar"',
    'event("phase:verify"',
    'event("phase:panorama"',
    'event("fail", exact)',
    "eventBytes(done, expectedSize)",
    '"Range", "bytes="',
    "code == 206",
    "resuming download at",
    "restarting download from scratch",
    "corrupt download discarded",
    "downloadFailed",
]:
    ok(needle in java, f"Java: {needle}")
ok("percent" not in java.lower(), "Java: no percent computation (Rust owns it)")

# --- Rust state machine + JNI match ---
download_rs = (ROOT / "src/platform/download.rs").read_text()
for needle in [
    "MAX_LOG_LINES: usize = 200",
    "is_indeterminate",
    "procedural_dirt_rgba",
    "tiny_glyph",
    "offline_hint",
    "42.6 MB",
]:
    ok(needle in download_rs, f"download.rs: {needle}")
mod_rs = (ROOT / "src/android/mod.rs").read_text()
for needle in [
    "Java_dev_mcrust_McRustActivity_nativeDownloadEvent",
    "Java_dev_mcrust_McRustActivity_nativeBootstrapCache",
    "BootstrapRenderer",
    "draw_download",
]:
    ok(needle in mod_rs, f"mod.rs: {needle}")
ok("animated indeterminate" not in gui_rs,
   "gui.rs: fake indeterminate animation removed")
world_rs = (ROOT / "src/platform/world.rs").read_text()
ok("generating terrain chunk" in world_rs,
   "world.rs: real chunk counts in generating log")

print(f"ALL CHECKS PASSED ({checks} checks)")

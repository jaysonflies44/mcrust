#!/usr/bin/env python3
"""Host software rasterizer for McRust GUI screenshots (G4).

Consumes draw-data JSON from examples/gui_shot_dump.rs
(real MenuState buttons/layouts/HUD/inventory code) and
rasterizes with OG textures/font/lang read from the local
research JAR cache. Scale 2 (480x270 gui -> 960x540).
This is NOT a phone screenshot and claims no device
evidence; method is stated in PORT_STATUS/KNOWN_DIFFERENCES.

Usage: gui_shots.py [draw.json] [out_dir]
"""
import io
import json
import sys
import zipfile
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
SCALE = 2
jar = zipfile.ZipFile(ROOT / "research/original/client.jar")
lang = json.loads(jar.read("assets/minecraft/lang/en_us.json"))
splashes = [l.strip() for l in
            jar.read("assets/minecraft/texts/splashes.txt").decode().splitlines()
            if l.strip()]

# Item icons always come from the dump's device icon
# faces (item_icon_faces); no flat-texture fallback —
# a flat grass_block_side here hid the real icon.
ITEM_NAME = {
    66: "block.minecraft.grass_block", 67: "block.minecraft.dirt",
    1: "block.minecraft.stone", 74: "block.minecraft.cobblestone",
    75: "block.minecraft.oak_planks", 175: "block.minecraft.oak_log",
    227: "block.minecraft.oak_leaves", 243: "block.minecraft.glass",
    100: "block.minecraft.sand", 99: "block.minecraft.bedrock",
}

_tex_cache = {}


def texture(name):
    if name in _tex_cache:
        return _tex_cache[name]
    candidates = [
        f"assets/minecraft/textures/gui/sprites/{name}.png",
        f"assets/minecraft/textures/gui/{name}.png",
        f"assets/minecraft/textures/{name}.png",
        f"assets/minecraft/textures/misc/{name.split('/')[-1]}.png",
    ]
    img = None
    for cand in candidates:
        if cand in jar.namelist():
            img = Image.open(io.BytesIO(jar.read(cand))).convert("RGBA")
            break
    if img is None:
        raise FileNotFoundError(f"texture {name}: {candidates}")
    _tex_cache[name] = img
    return img


# --- ascii font (OG metrics, mirroring font.rs) ---
_font_json = json.loads(jar.read("assets/minecraft/font/include/default.json"))
_grid = None
for provider in _font_json["providers"]:
    if provider.get("file") == "minecraft:font/ascii.png":
        _grid = provider["chars"]
_font_img = Image.open(io.BytesIO(
    jar.read("assets/minecraft/textures/font/ascii.png"))).convert("RGBA")
_cells = {}
_advances = {}
for row, line in enumerate(_grid):
    for col, ch in enumerate(line):
        if ord(ch) == 0:
            continue
        _cells[ch] = (col, row)
        actual = 0
        for gx in range(7, -1, -1):
            hit = any(_font_img.getpixel((col * 8 + gx, row * 8 + gy))[3] > 0
                      for gy in range(8))
            if hit:
                actual = gx + 1
                break
        _advances[ch] = int(0.5 + actual * 1.0) + 1
_advances[" "] = 4


def text_width(text):
    return sum(_advances.get(ch, _advances.get("?", 6)) for ch in text)


def resolve(text, is_key):
    if text == "__SPLASH__":
        return splashes[0] if splashes else ""
    if "\x01" in text:
        out = ""
        for part in text.split("\x01"):
            if "\x02" in part:
                key, rest = part.split("\x02", 1)
                out += lang.get(key, key) + rest
            else:
                out += part
        return out
    return lang.get(text, text) if is_key else text


def draw_text(img, text, x, y, scale=1.0, color=(255, 255, 255, 255),
              shadow=True, align="left"):
    w = text_width(text) * scale
    if align == "center":
        x -= w / 2
    elif align == "right":
        x -= w
    if shadow:
        draw_text(img, text, x + scale, y + scale, scale,
                  (0, 0, 0, int(color[3] * 0.75)), False, "left")
    cx = x
    for ch in text:
        if ch != " " and ch in _cells:
            col, row = _cells[ch]
            glyph = _font_img.crop((col * 8, row * 8, col * 8 + 8, row * 8 + 8))
            # tint: multiply rgb by color, keep alpha
            tinted = Image.new("RGBA", glyph.size)
            px = glyph.load()
            tp = tinted.load()
            for gy in range(8):
                for gx in range(8):
                    r, g, b, a = px[gx, gy]
                    if a:
                        tp[gx, gy] = (color[0], color[1], color[2],
                                      int(a * color[3] / 255))
            size = max(1, int(round(8 * scale * SCALE)))
            tinted = tinted.resize((size, size), Image.NEAREST)
            img.alpha_composite(tinted, (int(round(cx * SCALE)),
                                         int(round(y * SCALE))))
        cx += _advances.get(ch, 6) * scale


def parse_color(s):
    s = s.lstrip("#")
    if len(s) == 6:
        return tuple(int(s[i:i + 2], 16) for i in (0, 2, 4)) + (255,)
    return tuple(int(s[i:i + 2], 16) for i in (0, 2, 4, 6))


def blit(img, name, x, y, w, h, u0=0, v0=0, u1=1, v1=1, tint=(1, 1, 1, 1)):
    tex = texture(name)
    tw, th = tex.size
    # tile when uv spans > 1
    if u1 - u0 > 1.001 or v1 - v0 > 1.001:
        tile_w = w / (u1 - u0)
        tile_h = h / (v1 - v0)
        yy = y
        while yy < y + h - 0.01:
            xx = x
            while xx < x + w - 0.01:
                blit(img, name, xx, yy, min(tile_w, x + w - xx),
                     min(tile_h, y + h - yy), 0, 0,
                     min(1, (x + w - xx) / tile_w),
                     min(1, (y + h - yy) / tile_h), tint)
                xx += tile_w
            yy += tile_h
        return
    crop = tex.crop((int(u0 * tw), int(v0 * th),
                     max(int(u0 * tw) + 1, int(round(u1 * tw))),
                     max(int(v0 * th) + 1, int(round(v1 * th)))))
    if tint != (1, 1, 1, 1):
        overlay = Image.new("RGBA", crop.size,
                            tuple(int(c * 255) for c in tint))
        crop = Image.composite(
            Image.blend(crop, overlay, 0.0), crop, crop.split()[3])
        # multiply tint
        px = crop.load()
        for gy in range(crop.height):
            for gx in range(crop.width):
                r, g, b, a = px[gx, gy]
                px[gx, gy] = (int(r * tint[0]), int(g * tint[1]),
                              int(b * tint[2]), int(a * tint[3]))
    size = (max(1, int(round(w * SCALE))), max(1, int(round(h * SCALE))))
    crop = crop.resize(size, Image.NEAREST)
    img.alpha_composite(crop, (int(round(x * SCALE)), int(round(y * SCALE))))


def nine_slice(img, name, x, y, w, h, border):
    tex = texture(name)
    tw, th = tex.size
    xs = [(x, border, 0, border / tw),
          (x + border, w - 2 * border, border / tw, 1 - border / tw),
          (x + w - border, border, 1 - border / tw, 1)]
    ys = [(y, border, 0, border / th),
          (y + border, h - 2 * border, border / th, 1 - border / th),
          (y + h - border, border, 1 - border / th, 1)]
    for yy, hh, v0, v1 in ys:
        for xx, ww, u0, u1 in xs:
            if ww > 0 and hh > 0:
                blit(img, name, xx, yy, ww, hh, u0, v0, u1, v1)


def draw_faces(img, faces):
    """Rasterize item icon faces (device render state):
    per-pixel barycentric quad sampling, nearest, tinted."""
    for face in faces or []:
        tex = texture(face["tex"])
        corners = face["corners"]
        color = face["color"]
        xs = [c[0] for c in corners]
        ys = [c[1] for c in corners]
        x0, x1 = int(min(xs) * SCALE), int(max(xs) * SCALE) + 1
        y0, y1 = int(min(ys) * SCALE), int(max(ys) * SCALE) + 1
        # two triangles (0,1,2) (0,2,3)
        for tri in [(0, 1, 2), (0, 2, 3)]:
            pts = [corners[i] for i in tri]
            (ax, ay, au, av), (bx, by, bu, bv), (cx, cy, cu, cv) = [
                (p[0] * SCALE, p[1] * SCALE, p[2], p[3]) for p in pts]
            den = (by - cy) * (ax - cx) + (cx - bx) * (ay - cy)
            if abs(den) < 1e-9:
                continue
            for py in range(max(0, y0), min(img.height, y1)):
                for px in range(max(0, x0), min(img.width, x1)):
                    w0 = ((by - cy) * (px - cx) + (cx - bx) * (py - cy)) / den
                    w1 = ((cy - ay) * (px - cx) + (ax - cx) * (py - cy)) / den
                    w2 = 1 - w0 - w1
                    if w0 < -0.01 or w1 < -0.01 or w2 < -0.01:
                        continue
                    u = w0 * au + w1 * bu + w2 * cu
                    v = w0 * av + w1 * bv + w2 * cv
                    tx = min(tex.width - 1, max(0, int(u * tex.width)))
                    ty = min(tex.height - 1, max(0, int(v * tex.height)))
                    r, g, b, a = tex.getpixel((tx, ty))
                    if a == 0:
                        continue
                    src = (int(r * color[0]), int(g * color[1]),
                           int(b * color[2]), int(a * color[3]))
                    dst = img.getpixel((px, py))
                    alpha = src[3] / 255
                    img.putpixel((px, py), tuple(
                        int(src[i] * alpha + dst[i] * (1 - alpha))
                        for i in range(3)) + (255,))


def draw_button(img, b):
    x, y, w, h = b["x"], b["y"], b["w"], b["h"]
    kind = b["kind"]
    grey = (160, 160, 160, 255)
    color = (255, 255, 255, 255) if b["active"] else grey
    if kind == "tab" or kind == "tab_selected":
        nine_slice(img, f"widget/{kind}", x, y, w, h, 2)
    elif kind == "text_field":
        nine_slice(img, "widget/text_field", x, y, w, h, 1)
    elif kind == "checkbox":
        blit(img, "widget/checkbox_selected" if b["checked"] else "widget/checkbox",
             x, y, 20, 20)
    elif kind == "slider":
        nine_slice(img, "widget/slider", x, y, w, h, 1)
        nine_slice(img, "widget/slider_handle",
                   x + b["slider"] * (w - 8), y, 8, h, 2)
    else:
        sprite = "widget/button" if b["active"] else "widget/button_disabled"
        nine_slice(img, sprite, x, y, w, h, 3 if b["active"] else 1)
    if kind == "icon" and b["icon"]:
        size = b["icon_size"]
        blit(img, b["icon"], x + (w - size) / 2, y + (h - size) / 2,
             size, size, tint=(1, 1, 1, 1) if b["active"] else (0.63, 0.63, 0.63, 1))
        return
    label = resolve(b["label"], b["label_is_key"])
    if b["value_key"]:
        label = f"{label}: {lang.get(b['value_key'], b['value_key'])}"
    if kind == "text_field":
        if label:
            draw_text(img, label, x + 4, y + 6, 1, (255, 255, 255, 255))
        elif b["hint_key"]:
            draw_text(img, lang.get(b["hint_key"], b["hint_key"]),
                      x + 4, y + 6, 1, grey)
    elif kind == "checkbox":
        draw_text(img, label, x + 24, y + 6, 1, color)
    else:
        draw_text(img, label, x + w / 2, y + (h - 8) / 2, 1, color,
                  align="center")


def draw_inventory(img, prim):
    lx, ly = prim["left"], prim["top"]
    blit(img, "container/inventory", lx, ly, 176, 166,
         0, 0, 176 / 256, 166 / 256)
    if prim.get("portrait_faces"):
        # Actual 3D model faces (device render state) over
        # the panel portrait inset; armor slots beside it.
        draw_faces(img, prim["portrait_faces"])
    else:
        # flat steve portrait
        px0, py0, px1, py1 = lx + 26, ly + 8, lx + 75, ly + 78
        s = (py1 - py0) / 32
        cx = px0 + (px1 - px0) / 2
        skin = "entity/player/wide/steve"

        def part(u, v, w, h, x, y):
            blit(img, skin, x, y, w * s, h * s, u / 64, v / 64,
                 (u + w) / 64, (v + h) / 64)

        part(4, 20, 4, 12, cx - 4 * s, py0 + 20 * s)
        part(20, 52, 4, 12, cx, py0 + 20 * s)
        part(20, 20, 8, 12, cx - 4 * s, py0 + 8 * s)
        part(20, 36, 8, 12, cx - 4 * s, py0 + 8 * s)
        part(44, 20, 4, 12, cx - 8 * s, py0 + 8 * s)
        part(36, 52, 4, 12, cx + 4 * s, py0 + 8 * s)
        part(8, 8, 8, 8, cx - 4 * s, py0)
        part(40, 8, 8, 8, cx - 4 * s, py0)
    draw_text(img, lang["container.crafting"], lx + 97, ly + 6, 1,
              (64, 64, 64, 255), shadow=False)
    blit(img, "recipe_book/button", lx + 104, 270 / 2 - 22, 20, 18,
         tint=(0.63, 0.63, 0.63, 1))
    for index, slot in enumerate(prim["slots"]):
        ix, iy = lx + slot["x"], ly + slot["y"]
        # OG SlotWidget: highlight back sprite (24x24 at
        # item-4,-4, centre alpha 96) before the item,
        # front sprite (alpha 32) after item+decorations.
        # No white fill (that is quick-craft only).
        if index == prim["hover"]:
            blit(img, "container/slot_highlight_back", ix - 4, iy - 4, 24, 24)
        if slot["count"] == 0:
            if slot["icon"]:
                blit(img, slot["icon"], ix, iy, 16, 16)
        else:
            draw_faces(img, slot.get("faces"))
            if slot["count"] > 1:
                text = str(slot["count"])
                draw_text(img, text, ix + 17 - text_width(text), iy + 9)
        if index == prim["hover"]:
            blit(img, "container/slot_highlight_front", ix - 4, iy - 4, 24, 24)
    # carried + tooltip (OG extractCarriedItem after slots)
    hover = prim["slots"][prim["hover"]]
    carried = prim["carried"]
    if carried["count"]:
        cx2, cy2 = lx + hover["x"] + 8, ly + hover["y"] + 8
        draw_faces(img, carried.get("faces"))
        if carried["count"] > 1:
            text = str(carried["count"])
            draw_text(img, text, cx2 + 17 - text_width(text), cy2 + 9)
    name = lang.get(ITEM_NAME.get(prim["tooltip_item"], ""), "")
    if name:
        tx = min(lx + hover["x"] + 12, 480 - text_width(name) - 8)
        ty = max(ly + hover["y"] - 14, 2)
        overlay = Image.new("RGBA", img.size, (0, 0, 0, 0))
        ImageDraw.Draw(overlay).rectangle(
            [(tx - 3) * SCALE, (ty - 3) * SCALE,
             (tx + text_width(name) + 3) * SCALE,
             (ty + 11) * SCALE], fill=(13, 0, 26, 230))
        img.alpha_composite(overlay)
        draw_text(img, name, tx, ty)


def draw_hud(img, prim, world_bg):
    if world_bg is not None:
        img.alpha_composite(world_bg.resize(img.size, Image.NEAREST))
    else:
        ImageDraw.Draw(img).rectangle([0, 0, img.width, img.height],
                                      fill=(120, 167, 255, 255))
    cx, cy, cw, ch = prim["crosshair"]
    blit(img, "hud/crosshair", cx, cy, cw, ch)
    hx, hy, hw, hh = prim["hotbar"]
    blit(img, "hud/hotbar", hx, hy, hw, hh)
    sx, sy, sw, sh = prim["selection"]
    blit(img, "hud/hotbar_selection", sx, sy, sw, sh)
    for slot in prim["slots"]:
        draw_faces(img, slot.get("faces"))
        text = str(slot["count"])
        draw_text(img, text, slot["x"] + 17 - text_width(text), slot["y"] + 9)
    for icon in prim["icons"]:
        blit(img, icon["sprite"], icon["x"], icon["y"], 9, 9)
    # XP bar 182x5 at height-29 (MARGIN_BOTTOM 24 + 5)
    blit(img, "hud/experience_bar_background", 480 / 2 - 91, 270 - 29, 182, 5)
    prog_w = int(prim["xp_progress"] * 183)
    if prog_w:
        blit(img, "hud/experience_bar_progress", 480 / 2 - 91, 270 - 29,
             prog_w, 5, 0, 0, prog_w / 182, 1)
    level = str(prim["xp_level"])
    lx = 480 / 2 - text_width(level) / 2
    for dx, dy in [(1, 0), (-1, 0), (0, 1), (0, -1)]:
        draw_text(img, level, lx + dx, 270 - 35 + dy, 1,
                  (0, 0, 0, 255), shadow=False)
    draw_text(img, level, lx, 270 - 35, 1, (128, 255, 32, 255), shadow=False)
    name = lang.get(prim["selected_name_key"], "")
    draw_text(img, name, 480 / 2, 270 - 59, 1, (255, 255, 255, 255),
              align="center")


def draw_creative(img, prim):
    lx, ly = prim["left"], prim["top"]
    # unselected tabs, background, selected tab (OG order)
    for tab in prim["tabs"]:
        if not tab["selected"]:
            blit(img, tab["sprite"], tab["x"], tab["y"], 26, 32)
            draw_tab_icon(img, tab)
    blit(img, prim["background"], lx, ly, 195, 136, 0, 0, 195 / 256, 136 / 256)
    # scroller (disabled when tab cannot scroll)
    sprite = ("container/creative_inventory/scroller" if prim["can_scroll"]
              else "container/creative_inventory/scroller_disabled")
    blit(img, sprite, lx + 175, ly + 18, 12, 15)
    for tab in prim["tabs"]:
        if tab["selected"]:
            blit(img, tab["sprite"], tab["x"], tab["y"], 26, 32)
            draw_tab_icon(img, tab)
    if prim.get("portrait_faces"):
        draw_faces(img, prim["portrait_faces"])
    if prim["show_title"]:
        draw_text(img, lang[prim["title_key"]], lx + 8, ly + 6, 1,
                  (64, 64, 64, 255), shadow=False)
    if prim["search"]:
        draw_text(img, prim["search"], lx + 82, ly + 6, 1,
                  (255, 255, 255, 255), shadow=False)
    for slot in prim["slots"]:
        if slot["count"]:
            draw_faces(img, slot.get("faces"))
            if slot["count"] > 1:
                text = str(slot["count"])
                draw_text(img, text,
                          lx + slot["x"] + 17 - text_width(text),
                          ly + slot["y"] + 9)
    # tooltip for first grid slot
    name = lang.get(ITEM_NAME.get(prim["tooltip_item"], ""), "")
    if name:
        tx = min(lx + 21, 480 - text_width(name) - 8)
        ty = ly + 38
        overlay = Image.new("RGBA", img.size, (0, 0, 0, 0))
        ImageDraw.Draw(overlay).rectangle(
            [(tx - 3) * SCALE, (ty - 3) * SCALE,
             (tx + text_width(name) + 3) * SCALE, (ty + 11) * SCALE],
            fill=(13, 0, 26, 230))
        img.alpha_composite(overlay)
        draw_text(img, name, tx, ty)


def draw_tab_icon(img, tab):
    if tab["icon"] == "entity/chest/normal":
        # front face crop (14,14)-(28,38) of 64x64
        blit(img, tab["icon"], tab["icon_x"], tab["icon_y"], 16, 16,
             14 / 64, 14 / 64, 28 / 64, 38 / 64)
    else:
        blit(img, tab["icon"], tab["icon_x"], tab["icon_y"], 16, 16)


def main():
    draw_path = Path(sys.argv[1]) if len(sys.argv) > 1 else Path("/tmp/mcrust-gui.json")
    out_dir = Path(sys.argv[2]) if len(sys.argv) > 2 else Path.home() / "workspace/your_files"
    out_dir.mkdir(parents=True, exist_ok=True)
    data = json.loads(draw_path.read_text())
    world_bg_path = Path.home() / "workspace/your_files/McRust_world_seed42.png"
    world_bg = (Image.open(world_bg_path).convert("RGBA")
                if world_bg_path.exists() else None)
    for name, screen in data.items():
        img = Image.new("RGBA", (screen["width"] * SCALE,
                                 screen["height"] * SCALE), (0, 0, 0, 255))
        for prim in screen["prims"]:
            kind = prim["type"]
            if kind == "rect":
                overlay = Image.new("RGBA", img.size, (0, 0, 0, 0))
                ImageDraw.Draw(overlay).rectangle(
                    [prim["x"] * SCALE, prim["y"] * SCALE,
                     (prim["x"] + prim["w"]) * SCALE - 1,
                     (prim["y"] + prim["h"]) * SCALE - 1],
                    fill=parse_color(prim["color"]))
                img.alpha_composite(overlay)
            elif kind == "tex":
                blit(img, prim["name"], prim["x"], prim["y"], prim["w"],
                     prim["h"], prim["u0"], prim["v0"], prim["u1"],
                     prim["v1"], tuple(prim["tint"]))
            elif kind == "text":
                draw_text(img, resolve(prim["text"], prim["is_key"]),
                          prim["x"], prim["y"], prim["scale"],
                          parse_color(prim["color"]), align=prim["align"])
            elif kind == "file_tex":
                icon = Image.open(prim["path"]).convert("RGBA").resize(
                    (int(prim["w"] * SCALE), int(prim["h"] * SCALE)),
                    Image.NEAREST)
                img.alpha_composite(
                    icon, (int(prim["x"] * SCALE), int(prim["y"] * SCALE)))
            elif kind == "splash":
                # OG SplashRenderer: translate(gw/2+123, 69),
                # rotate(-PI/9), scale phase*100/(width+32).
                text = resolve(prim["text"], False)
                tw = text_width(text)
                scale = 1.75 * 100 / (tw + 32)
                layer = Image.new("RGBA", (int((tw + 16) * SCALE * scale) + 8,
                                           int(24 * SCALE * scale) + 8),
                                  (0, 0, 0, 0))
                draw_text(layer, text, 8 / SCALE, 8 / SCALE, scale,
                          (255, 255, 0, 255))
                layer = layer.rotate(20, expand=True,
                                     resample=Image.NEAREST)
                cx = (screen["width"] / 2 + 123) * SCALE
                cy = 69 * SCALE
                img.alpha_composite(layer, (int(cx - layer.width / 2),
                                            int(cy - layer.height / 2)))
            elif kind == "faces":
                draw_faces(img, prim["faces"])
            elif kind == "button":
                draw_button(img, prim)
            elif kind == "inventory":
                draw_inventory(img, prim)
            elif kind == "creative":
                draw_creative(img, prim)
            elif kind == "hud":
                draw_hud(img, prim, world_bg)
        out = out_dir / f"McRust_gui_{name}.png"
        img.convert("RGB").save(out)
        print(out, img.size)
    # G6 first-launch fallback frame rendered by the Rust
    # example (procedural dirt + tiny font) as PPM.
    fallback = Path("/tmp/mcrust-download-fallback.ppm")
    if fallback.exists():
        img = Image.open(fallback).convert("RGB")
        out = out_dir / "McRust_gui_download_fallback.png"
        img.save(out)
        print(out, img.size)


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""G9 UI host screenshots (not phone): title CubeMap
panorama + user logo + slanted splash, HUD touch buttons
(OG nine-slice) + joystick + isometric hotbar icons,
inventory/creative icon sheet zoomed. Mirrors
src/android/gui.rs geometry; textures from local research
JAR + hash-verified panorama faces in research/panorama-cache
+ user logo. Nearest-neighbour sampling throughout.
Output ~/workspace/your_files/McRust_g9_{title,hud,icons}.png
"""
import io
import json
import math
import zipfile
from pathlib import Path

from PIL import Image, ImageDraw
import numpy as np

ROOT = Path(__file__).resolve().parent.parent
OUT = Path.home() / "workspace/your_files"
jar = zipfile.ZipFile(ROOT / "research/original/client.jar")
S = 2  # gui scale
W, H = 480 * S, 270 * S

_cache = {}


def tex(path):
    if path not in _cache:
        _cache[path] = Image.open(io.BytesIO(jar.read(path))).convert("RGBA")
    return _cache[path]


def sprite(name):
    return tex(f"assets/minecraft/textures/gui/sprites/{name}.png")


def block(name):
    return tex(f"assets/minecraft/textures/block/{name}.png")


def paste(img, src, x, y, w, h, tint=None, alpha=1.0):
    src = src.resize((max(1, int(w)), max(1, int(h))), Image.NEAREST)
    if tint is not None or alpha < 1.0:
        px = src.load()
        for yy in range(src.height):
            for xx in range(src.width):
                r, g, b, a = px[xx, yy]
                if tint:
                    r, g, b = int(r * tint[0]), int(g * tint[1]), int(b * tint[2])
                px[xx, yy] = (r, g, b, int(a * alpha))
    img.alpha_composite(src, (int(x), int(y)))


def nine_slice(img, name, x, y, w, h, border=3, alpha=1.0):
    src = sprite(name)
    sw, sh = src.size
    b = border
    parts = [
        (0, 0, b, b, x, y, b, b),
        (b, 0, sw - 2 * b, b, x + b, y, w - 2 * b, b),
        (sw - b, 0, b, b, x + w - b, y, b, b),
        (0, b, b, sh - 2 * b, x, y + b, b, h - 2 * b),
        (b, b, sw - 2 * b, sh - 2 * b, x + b, y + b, w - 2 * b, h - 2 * b),
        (sw - b, b, b, sh - 2 * b, x + w - b, y + b, b, h - 2 * b),
        (0, sh - b, b, b, x, y + h - b, b, b),
        (b, sh - b, sw - 2 * b, b, x + b, y + h - b, w - 2 * b, b),
        (sw - b, sh - b, b, b, x + w - b, y + h - b, b, b),
    ]
    for sx, sy, sw2, sh2, dx, dy, dw, dh in parts:
        if dw > 0 and dh > 0:
            paste(img, src.crop((sx, sy, sx + sw2, sy + sh2)), dx, dy, dw, dh, alpha=alpha)


# OG ascii font
font_img = tex("assets/minecraft/textures/font/ascii.png")
lang = json.loads(jar.read("assets/minecraft/lang/en_us.json"))


def glyph_advance(ch):
    if ch == " ":
        return 4
    code = ord(ch)
    if not (32 <= code < 127):
        return 6
    cell = font_img.crop(((code % 16) * 8, (code // 16) * 8,
                          (code % 16) * 8 + 8, (code // 16) * 8 + 8))
    bbox = cell.split()[3].getbbox()
    return (bbox[2] + 1) if bbox else 4


def text_width(t):
    return sum(glyph_advance(c) for c in t)


def draw_text(img, t, x, y, scale=1.0, color=(255, 255, 255, 255), shadow=True):
    # Approximate glyph cells from ascii sheet (16x16 grid).
    for pass_i, (dx, dy, col) in enumerate(
        [(scale, scale, (0, 0, 0, 190)), (0, 0, color)] if shadow else [(0, 0, color)]
    ):
        cx = x + dx
        for ch in t:
            code = ord(ch)
            if 32 <= code < 127 and ch != " ":
                col_i, row_i = code % 16, code // 16
                cell = font_img.crop((col_i * 8, row_i * 8, col_i * 8 + 8, row_i * 8 + 8))
                tinted = Image.new("RGBA", cell.size, col)
                tinted.putalpha(cell.split()[3])
                paste(img, tinted, cx, y + dy, 8 * scale, 8 * scale)
            cx += glyph_advance(ch) * scale


def draw_text_centered(img, t, cx, y, scale=1.0, color=(255, 255, 255, 255)):
    draw_text(img, t, cx - text_width(t) * scale / 2, y, scale, color)


def warp_quad(img, src, pts, shade=1.0, tint=(1, 1, 1)):
    """Two-triangle affine warp, nearest, alpha composite.
    pts: [(x,y,u,v)] TL,TR,BR,BL with u,v in 0..1."""
    arr = np.asarray(src).astype(np.float32)
    sh, sw = arr.shape[:2]
    x0 = max(0, int(min(p[0] for p in pts))); x1 = min(img.width, int(max(p[0] for p in pts)) + 1)
    y0 = max(0, int(min(p[1] for p in pts))); y1 = min(img.height, int(max(p[1] for p in pts)) + 1)
    if x1 <= x0 or y1 <= y0:
        return
    xs, ys = np.meshgrid(np.arange(x0, x1) + 0.5, np.arange(y0, y1) + 0.5)
    base = np.asarray(img).astype(np.float32)
    out = base[y0:y1, x0:x1].copy()
    for tri in [(0, 1, 2), (0, 2, 3)]:
        (ax, ay, au, av), (bx, by, bu, bv), (cx, cy, cu, cv) = [pts[i] for i in tri]
        den = (by - cy) * (ax - cx) + (cx - bx) * (ay - cy)
        if den == 0:
            continue
        w0 = ((by - cy) * (xs - cx) + (cx - bx) * (ys - cy)) / den
        w1 = ((cy - ay) * (xs - cx) + (ax - cx) * (ys - cy)) / den
        w2 = 1 - w0 - w1
        inside = (w0 >= 0) & (w1 >= 0) & (w2 >= 0)
        if not inside.any():
            continue
        u = w0 * au + w1 * bu + w2 * cu
        v = w0 * av + w1 * bv + w2 * cv
        iu = np.clip((u * sw).astype(int), 0, sw - 1)
        iv = np.clip((v * sh).astype(int), 0, sh - 1)
        sampled = arr[iv, iu].copy()
        sampled[..., 0] *= tint[0] * shade
        sampled[..., 1] *= tint[1] * shade
        sampled[..., 2] *= tint[2] * shade
        a = sampled[..., 3:4] / 255.0
        out[inside] = sampled[inside] * a[inside] + out[inside] * (1 - a[inside])
        out[..., 3] = 255
    base[y0:y1, x0:x1] = out
    img.paste(Image.fromarray(base.astype(np.uint8)), (0, 0))


def iso_icon(img, kind, x, y, size):
    """Mirror Batch::item_icon geometry/tints."""
    icons = {
        "grass": ("grass_block_top", "grass_block_side", "grass_block_side_overlay",
                  (0x7C / 255, 0xBD / 255, 0x6B / 255), False),
        "dirt": ("dirt", "dirt", None, (1, 1, 1), False),
        "stone": ("stone", "stone", None, (1, 1, 1), False),
        "cobble": ("cobblestone", "cobblestone", None, (1, 1, 1), False),
        "planks": ("oak_planks", "oak_planks", None, (1, 1, 1), False),
        "log": ("oak_log_top", "oak_log", None, (1, 1, 1), False),
        "leaves": ("oak_leaves", "oak_leaves", None,
                   (0x48 / 255, 0xB5 / 255, 0x18 / 255), True),
        "glass": ("glass", "glass", None, (1, 1, 1), False),
        "sand": ("sand", "sand", None, (1, 1, 1), False),
        "bedrock": ("bedrock", "bedrock", None, (1, 1, 1), False),
    }
    if kind in ("bucket", "water_bucket"):
        paste(img, tex(f"assets/minecraft/textures/item/{kind}.png"), x, y, size, size)
        return
    top, side, overlay, tint, tint_side = icons[kind]
    cx = x + size / 2
    top_y, mid_y, bot_y = y + size * 0.008, y + size * 0.451, y + size * 0.992
    corner_y = y + size * 0.229
    hw = size * 0.442
    left = [(x + size / 2 - hw, corner_y), (cx, mid_y), (cx, bot_y),
            (x + size / 2 - hw, bot_y - (mid_y - corner_y))]
    right = [(cx, mid_y), (x + size / 2 + hw, corner_y),
             (x + size / 2 + hw, bot_y - (mid_y - corner_y)), (cx, bot_y)]
    topq = [(cx, top_y), (x + size / 2 + hw, corner_y), (cx, mid_y),
            (x + size / 2 - hw, corner_y)]

    def quad(texture, pts, shade, tint_rgb):
        uvs = [(0, 0), (1, 0), (1, 1), (0, 1)]
        warp_quad(img, texture, [(p[0], p[1], u, v) for p, (u, v) in zip(pts, uvs)],
                  shade, tint_rgb)

    side_tint = tint if tint_side else (1, 1, 1)
    quad(block(side), left, 0.8, side_tint)
    quad(block(side), right, 0.6, side_tint)
    if overlay:
        quad(block(overlay), left, 0.8, tint)
        quad(block(overlay), right, 0.6, tint)
    quad(block(top), topq, 1.0, tint)


def panorama(img, time_ms=20000):
    faces = [Image.open(f"research/panorama-cache/panorama_{i}.png").convert("RGBA")
             for i in range(6)]
    spin = math.radians((time_ms * 0.002) % 360)
    yaw = -spin
    sy, cy = math.sin(yaw), math.cos(yaw)
    focal = (H / 2) / math.tan(math.radians(85) / 2)
    defs = [
        (0, (-1, 1, 1), (2, 0, 0), (0, -2, 0)),
        (1, (1, 1, -1), (-2, 0, 0), (0, -2, 0)),
        (2, (1, 1, 1), (0, 0, -2), (0, -2, 0)),
        (3, (-1, 1, -1), (0, 0, 2), (0, -2, 0)),
        (4, (-1, 1, -1), (2, 0, 0), (0, 0, 2)),
        (5, (-1, -1, 1), (2, 0, 0), (0, 0, -2)),
    ]
    grid = 12
    for idx, origin, ua, va in defs:
        face = faces[idx]
        fw, fh = face.size
        for gy in range(grid):
            for gx in range(grid):
                pts, ok = [], True
                for fx, fy in [(0, 0), (1, 0), (1, 1), (0, 1)]:
                    fu, fv = (gx + fx) / grid, (gy + fy) / grid
                    p = [origin[i] + ua[i] * fu + va[i] * fv for i in range(3)]
                    x = p[0] * cy + p[2] * sy
                    z = -p[0] * sy + p[2] * cy
                    if z <= 0.05:
                        ok = False
                        break
                    pts.append((W / 2 + focal * x / z, H / 2 - focal * p[1] / z, fu, fv))
                if not ok:
                    continue
                warp_quad(img, face, [(p[0], p[1], p[2], p[3]) for p in pts])
    overlay = tex("assets/minecraft/textures/gui/title/background/panorama_overlay.png")
    paste(img, overlay, 0, 0, W, H)


def title():
    img = Image.new("RGBA", (W, H), (0, 0, 0, 255))
    panorama(img)
    logo = Image.open(ROOT / "mcrust_logo.png").convert("RGBA")
    scale = min(256 / logo.width, 44 / logo.height)
    lw, lh = logo.width * scale * S, logo.height * scale * S
    paste(img, logo, W / 2 - lw / 2, (30 + (44 - lh / S) / 2) * S, lw, lh)
    # Splash slanted yellow.
    splash = "Also try Terraria!"
    width = text_width(splash)
    phase = 1.8 - abs(math.sin(0.25 * math.tau)) * 0.1
    sc = phase * 100 / (width + 32) * S
    layer = Image.new("RGBA", (int(width * sc) + 8, int(16 * sc)), (0, 0, 0, 0))
    draw_text(layer, splash, 4, 4, sc / S * 1.0, (255, 255, 0, 255))
    layer = layer.rotate(20, resample=Image.NEAREST, expand=True)
    img.alpha_composite(layer, (int(W / 2 + 123 * S - layer.width / 2),
                                int(69 * S - layer.height / 2)))
    # OG TitleScreen exact: topPos=gh/4+48, 200x20 rows
    # spacing24, icon row, Options/Quit 98 split.
    gh = H // S
    top = gh // 4 + 48
    rows = [("Singleplayer", False), ("Multiplayer", True), ("Minecraft Realms", True)]
    for i, (label, disabled) in enumerate(rows):
        y = (top + i * 24) * S
        nine_slice(img, "widget/button_disabled" if disabled else "widget/button",
                   W / 2 - 100 * S, y, 200 * S, 20 * S, (1 if disabled else 3) * S)
        draw_text_centered(img, label, W / 2, y + 6 * S, S,
                           (160, 160, 160, 255) if disabled else (255, 255, 255, 255))
    icon_y = (top + 72) * S
    for i in range(3):
        x = W / 2 - 34 * S + i * 24 * S
        nine_slice(img, "widget/button_disabled" if i == 0 else "widget/button",
                   x, icon_y, 20 * S, 20 * S, (1 if i == 0 else 3) * S)
    oy = (top + 96) * S
    nine_slice(img, "widget/button", W / 2 - 100 * S, oy, 98 * S, 20 * S, 3 * S)
    draw_text_centered(img, "Options...", W / 2 - 51 * S, oy + 6 * S, S)
    nine_slice(img, "widget/button", W / 2 + 2 * S, oy, 98 * S, 20 * S, 3 * S)
    draw_text_centered(img, "Quit Game", W / 2 + 51 * S, oy + 6 * S, S)
    draw_text(img, "McRust 0.12.0", 2 * S, H - 10 * S, S)
    credits = "Copyright Mojang AB. Do not distribute!"
    draw_text(img, credits, W - (text_width(credits) + 2) * S, H - 10 * S, S)
    img.convert("RGB").save(OUT / "McRust_g9_title.png")
    print("title done")


def hud():
    img = Image.open(OUT / "McRust_g9_river.png").convert("RGBA").resize((W, H), Image.NEAREST)
    d = ImageDraw.Draw(img)
    # Crosshair centre.
    d.line([W/2-8, H/2, W/2+8, H/2], fill=(255,255,255,200), width=3)
    d.line([W/2, H/2-8, W/2, H/2+8], fill=(255,255,255,200), width=3)
    # Hearts/hunger/XP OG relative hotbar.
    for i in range(10):
        paste(img, sprite("hud/heart/full"), W/2 - 91*S + i*8*S, H - 39*S, 9*S, 9*S)
        paste(img, sprite("hud/food_full"), W/2 + 91*S - 9*S - i*8*S, H - 39*S, 9*S, 9*S)
    paste(img, sprite("hud/experience_bar_background"), W/2 - 91*S, H - 29*S, 182*S, 5*S)
    paste(img, sprite("hud/experience_bar_progress"), W/2 - 91*S, H - 29*S, 90*S, 5*S)
    # Hotbar + iso icons + counts.
    paste(img, sprite("hud/hotbar"), W / 2 - 91 * S, H - 22 * S, 182 * S, 22 * S)
    kinds = ["grass", "dirt", "stone", "cobble", "planks", "log", "leaves", "glass", "sand"]
    for i, kind in enumerate(kinds):
        x = W / 2 - 91 * S + (3 + i * 20) * S
        iso_icon(img, kind, x, H - 19 * S, 16 * S)
        draw_text(img, "64", x + 8 * S, H - 10 * S, S)
    paste(img, sprite("hud/hotbar_selection"), W / 2 - 91 * S - S, H - 23 * S, 24 * S, 23 * S)
    # Joystick.
    jx, jy, jr = W * 0.12, H * 0.74, H * 0.11
    d.ellipse([jx - jr, jy - jr, jx + jr, jy + jr], fill=(20, 20, 20, 70),
              outline=(158, 158, 158, 140), width=3)
    d.ellipse([jx - jr * 0.92, jy - jr * 0.92, jx + jr * 0.92, jy + jr * 0.92],
              outline=(217, 217, 217, 90), width=2)
    kx, ky = jx + jr * 0.3, jy - jr * 0.45
    d.ellipse([kx - jr * 0.42, ky - jr * 0.42, kx + jr * 0.42, ky + jr * 0.42],
              fill=(82, 82, 82, 150), outline=(199, 199, 199, 180), width=3)
    # Touch buttons OG nine-slice, JUMP held highlighted.
    buttons = [("BREAK", 0.905, 0.53, False, 0.085), ("PLACE", 0.795, 0.64, False, 0.085),
               ("F5", 0.695, 0.86, False, 0.055), ("JUMP", 0.905, 0.75, True, 0.085),
               ("SPRINT", 0.795, 0.86, False, 0.055), ("SNEAK", 0.905, 0.92, False, 0.055)]
    for label, fx, fy, held, rf in buttons:
        r = H * rf
        cx, cy = W * fx, H * fy
        nine_slice(img, "widget/button_highlighted" if held else "widget/button",
                   cx - r, cy - r * 0.75, r * 2, r * 1.5, 3 * S, alpha=0.92)
        draw_text_centered(img, label, cx, cy - 4 * S, S)
    # Pause/INV.
    for label, x in [("INV", W - 52 * S), ("II", W - 26 * S)]:
        nine_slice(img, "widget/button", x, 6 * S, 20 * S, 20 * S, 3 * S)
        draw_text_centered(img, label, x + 10 * S, 12 * S, S)
    img.convert("RGB").save(OUT / "McRust_g9_hud.png")
    print("hud done")


def icons():
    img = Image.new("RGBA", (W, H), (198, 198, 198, 255))
    kinds = ["grass", "dirt", "stone", "cobble", "planks", "log",
             "leaves", "glass", "sand", "bedrock", "bucket", "water_bucket"]
    for i, kind in enumerate(kinds):
        x = 40 + (i % 6) * 150
        y = 40 + (i // 6) * 220
        d = ImageDraw.Draw(img)
        d.rectangle([x - 6, y - 6, x + 102, y + 102], fill=(139, 139, 139, 255),
                    outline=(55, 55, 55, 255), width=3)
        iso_icon(img, kind, x, y, 96)
        draw_text_centered(img, kind, x + 48, y + 112, 2)
    img.convert("RGB").save(OUT / "McRust_g9_icons.png")
    print("icons done")


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    title()
    hud()
    icons()

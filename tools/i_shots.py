#!/usr/bin/env python3
"""Fix batch I host screenshots (host render, NOT phone).

Consumes examples/i_shot_dump.rs JSON (real MenuState /
layouts / icon faces / option labels) and rasterizes with
OG textures/font/lang from the local research JAR cache,
reusing tools/gui_shots.py helpers. Panorama faces are
asset-index objects absent host-side: the dump marks a
sky-colour substitute under the exact menu_background
tile; device draws the real panorama cube. Option button
labels are formatted here from the dump's OptLabel using
OG lang templates (options.generic_value etc.), and list
buttons are clipped to the options list rect (OG scissor).
Tooltip uses DefaultTooltipPositioner math + OG
tooltip/background + tooltip/frame nine-slices.

Usage: i_shots.py [draw.json] [out_dir]
"""
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import gui_shots as gs
from PIL import Image, ImageDraw

SCALE = gs.SCALE
OUT_NAMES = {
    "creative": "McRust_i_creative.png",
    "video_settings": "McRust_i_video_settings.png",
    "options_pressed": "McRust_i_options_pressed.png",
    "create_world": "McRust_i_create_world.png",
    "select_world": "McRust_i_select_world.png",
    "loading": "McRust_i_loading.png",
    "icons": "McRust_i_icons.png",
}


def resolve_opt_label(b):
    label = gs.resolve(b["label"], b["label_is_key"])
    opt = b.get("opt_label")
    if not opt:
        if b.get("value_key"):
            label = f"{label}: {gs.lang.get(b['value_key'], b['value_key'])}"
        return label
    kind, value = opt["kind"], opt["value"]
    if kind == "generic_key":
        return gs.lang["options.generic_value"] % (label, gs.lang.get(value, value))
    if kind == "generic_literal":
        return gs.lang["options.generic_value"] % (label, resolve_template(value))
    if kind == "percent":
        return gs.lang["options.percent_value"] % (label, value)
    if kind == "pixel":
        return gs.lang["options.pixel_value"] % (label, value)
    if kind == "caption_key":
        return gs.lang.get(value, value)
    if kind == "caption_literal":
        return resolve_template(value)
    return label


def resolve_template(value):
    # "\x01<lang-key>\x02<arg>" from options.rs templ().
    if value.startswith("\x01") and "\x02" in value:
        key, arg = value[1:].split("\x02", 1)
        return gs.lang.get(key, key) % arg
    return value


def draw_button(img, b, clip=None):
    # Render to a layer so list clipping (OG scissor) and
    # label margin-2 clip match the device renderer.
    layer = Image.new("RGBA", img.size, (0, 0, 0, 0))
    x, y, w, h = b["x"], b["y"], b["w"], b["h"]
    kind = b["kind"]
    grey = (160, 160, 160, 255)
    color = (255, 255, 255, 255) if b["active"] else grey
    sprite = b.get("sprite")
    if kind in ("tab", "tab_selected"):
        gs.nine_slice(layer, sprite or f"widget/{kind}", x, y, w, h, 2)
        if kind == "tab_selected":
            gs.blit(layer, "menu_background", x + 2, y + 2, w - 4, h - 2,
                    0, 0, (w - 4) / 32, (h - 2) / 32)
    elif kind == "text_field":
        gs.nine_slice(layer, sprite or "widget/text_field", x, y, w, h, 1)
    elif kind == "checkbox":
        gs.blit(layer, sprite or ("widget/checkbox_selected" if b["checked"] else "widget/checkbox"), x, y, 20, 20)
    elif kind == "slider":
        gs.nine_slice(layer, sprite or "widget/slider", x, y, w, h, 1)
        handle = "widget/slider_handle_highlighted" if b.get("hovered") and b["active"] else "widget/slider_handle"
        gs.nine_slice(layer, handle, x + b["slider"] * (w - 8), y, 8, h, 2)
    else:
        gs.nine_slice(layer, sprite or ("widget/button" if b["active"] else "widget/button_disabled"), x, y, w, h, 3 if b["active"] else 1)
    if kind == "icon" and b["icon"]:
        size = b["icon_size"]
        gs.blit(layer, b["icon"], x + (w - size) / 2, y + (h - size) / 2, size, size,
                tint=(1, 1, 1, 1) if b["active"] else (0.63, 0.63, 0.63, 1))
    else:
        label = resolve_opt_label(b)
        if kind == "text_field":
            if label and not b["label_is_key"]:
                gs.draw_text(layer, label, x + 4, y + 6, 1, (255, 255, 255, 255))
            elif b["hint_key"]:
                gs.draw_text(layer, gs.lang.get(b["hint_key"], b["hint_key"]), x + 4, y + 6, 1, grey)
        elif kind == "checkbox":
            gs.draw_text(layer, label, x + 24, y + 6, 1, color)
        elif kind in ("tab", "tab_selected"):
            top = y + (0 if kind == "tab_selected" else 3)
            gs.draw_text(layer, label, x + w / 2, top + (h - 8) / 2, 1, color, align="center")
            if kind == "tab_selected":
                uw = min(gs.text_width(label), w - 4)
                ImageDraw.Draw(layer).rectangle(
                    [(x + (w - uw) / 2) * SCALE, (y + h - 2) * SCALE,
                     (x + (w + uw) / 2) * SCALE - 1, (y + h - 1) * SCALE - 1],
                    fill=color)
        else:
            # OG scrolling-string margin 2: centred, clipped.
            text_layer = Image.new("RGBA", img.size, (0, 0, 0, 0))
            gs.draw_text(text_layer, label, x + w / 2, y + (h - 8) / 2, 1, color, align="center")
            mask = Image.new("L", img.size, 0)
            ImageDraw.Draw(mask).rectangle(
                [(x + 2) * SCALE, y * SCALE, (x + w - 2) * SCALE - 1, (y + h) * SCALE - 1], fill=255)
            layer.alpha_composite(Image.composite(text_layer, Image.new("RGBA", img.size, (0, 0, 0, 0)), mask))
    if clip:
        mask = Image.new("L", img.size, 0)
        ImageDraw.Draw(mask).rectangle(
            [clip[0] * SCALE, clip[1] * SCALE, (clip[0] + clip[2]) * SCALE - 1,
             (clip[1] + clip[3]) * SCALE - 1], fill=255)
        layer = Image.composite(layer, Image.new("RGBA", img.size, (0, 0, 0, 0)), mask)
    img.alpha_composite(layer)


def draw_tooltip(img, prim, gw, gh):
    name = gs.lang.get(prim["text_key"], prim["text_key"])
    tw = gs.text_width(name)
    cx, cy = prim["cursor"]
    # DefaultTooltipPositioner exact.
    tx, ty = cx + 12, cy - 12
    if tx + tw > gw:
        tx = max(tx - 24 - tw, 4)
    if ty + 12 > gh:
        ty = gh - 12
    bx, by, bw, bh = tx - 12, ty - 12, tw + 24, 33
    gs.nine_slice(img, "tooltip/background", bx, by, bw, bh, 9)
    gs.nine_slice(img, "tooltip/frame", bx, by, bw, bh, 10)
    gs.draw_text(img, name, tx, ty)


def main():
    draw_path = Path(sys.argv[1]) if len(sys.argv) > 1 else Path("/tmp/mcrust-i.json")
    out_dir = Path(sys.argv[2]) if len(sys.argv) > 2 else Path.home() / "workspace/your_files"
    out_dir.mkdir(parents=True, exist_ok=True)
    data = json.loads(draw_path.read_text())
    for name, screen in data.items():
        gw, gh = screen["width"], screen["height"]
        img = Image.new("RGBA", (gw * SCALE, gh * SCALE), (0, 0, 0, 255))
        clip = None
        list_button_count = None
        for prim in screen["prims"]:
            if prim["type"] == "clip_note":
                clip = (0, prim["list_y"], gw, prim["list_h"])
                list_button_count = prim.get("list_button_count")
        button_index = 0
        for prim in screen["prims"]:
            kind = prim["type"]
            if kind == "rect":
                overlay = Image.new("RGBA", img.size, (0, 0, 0, 0))
                ImageDraw.Draw(overlay).rectangle(
                    [prim["x"] * SCALE, prim["y"] * SCALE,
                     (prim["x"] + prim["w"]) * SCALE - 1,
                     (prim["y"] + prim["h"]) * SCALE - 1],
                    fill=gs.parse_color(prim["color"]))
                img.alpha_composite(overlay)
            elif kind == "tex":
                gs.blit(img, prim["name"], prim["x"], prim["y"], prim["w"], prim["h"],
                        prim["u0"], prim["v0"], prim["u1"], prim["v1"], tuple(prim["tint"]))
            elif kind == "text":
                gs.draw_text(img, gs.resolve(prim["text"], prim["is_key"]),
                             prim["x"], prim["y"], prim["scale"],
                             gs.parse_color(prim["color"]), align=prim["align"],
                             shadow=prim["color"] != "#404040")
            elif kind == "faces":
                gs.draw_faces(img, prim["faces"])
            elif kind == "button":
                in_list = clip and list_button_count is not None and button_index < list_button_count
                button_index += 1
                draw_button(img, prim, clip if in_list else None)
            elif kind == "tooltip":
                draw_tooltip(img, prim, gw, gh)
        out = out_dir / OUT_NAMES[name]
        img.convert("RGB").save(out)
        print(out, img.size)


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""I2 host software rasterizer (not a phone screenshot).

Consumes examples/i_world_shot_dump.rs binary scenes: real
McRust world/meshes/avatar/hand/sky quads plus fog +
lightmap state. This script mirrors the Android shader
math (fog.glsl environmental spherical + render-distance
cylindrical, lightmap.fsh curve/tint/notGamma gamma) with
perspective-correct interpolation, depth test/write,
alpha cutoff, blending and backface culling per quad
flags. Pass 1 is the first-person hand: separate 70
degree projection from the origin, depth cleared.

Usage: i_world_shots.py [scene ...]  (default: all)
Output: ~/workspace/your_files/McRust_i_<scene>.png (host renders)
"""
import math
import struct
import sys
from pathlib import Path

import numpy as np
from PIL import Image

W, H = 1280, 720
ROOT = Path(__file__).resolve().parent.parent
TEXDIR = ROOT / "target/h-shot-data/assets/minecraft/textures"
OUTDIR = Path.home() / "workspace/your_files"
SCENES = ["fog_horizon", "glass_stack", "water_flow", "hand_scale",
          "far_render", "cave_light", "meadow", "drops"]
HEADER_FLOATS = 3 + 3 + 3 + 4 + 4 + 3 + 3 + 3 + 3  # 29


def load_scene(name):
    data = (ROOT / f"target/i-shots/mcrust-i-{name}.bin").read_bytes()
    header = struct.unpack_from(f"<{HEADER_FLOATS}f", data, 0)
    off = HEADER_FLOATS * 4
    quads = []
    textures = {"": np.full((1, 1, 4), 255.0, dtype=np.float32)}
    while off < len(data):
        flags = data[off]
        mode = data[off + 1]
        cutoff = struct.unpack_from("<f", data, off + 2)[0]
        tlen = data[off + 6]
        tex = data[off + 7:off + 7 + tlen].decode()
        off += 7 + tlen
        verts = np.frombuffer(data, dtype="<f4", count=44, offset=off).reshape(4, 11)
        off += 44 * 4
        quads.append((flags, mode, cutoff, tex, verts.copy()))
        if tex not in textures:
            img = Image.open(TEXDIR / f"{tex}.png").convert("RGBA")
            if img.height > img.width:
                # Animated strip: first frame at native
                # resolution (water_flow 32x32).
                img = img.crop((0, 0, img.width, img.width))
            textures[tex] = np.asarray(img).astype(np.float32)
    return header, quads, textures


def clip_near(poly, near=0.05):
    out = []
    n = len(poly)
    for i in range(n):
        cur, nxt = poly[i], poly[(i + 1) % n]
        cur_in, nxt_in = cur[2] >= near, nxt[2] >= near
        if cur_in:
            out.append(cur)
        if cur_in != nxt_in:
            t = (near - cur[2]) / (nxt[2] - cur[2])
            out.append(cur + (nxt - cur) * t)
    return out


def lightmap_rgb(header, light):
    """lightmap.fsh host twin, vectorized. light: (...,2)."""
    block_factor, sky_factor, gamma = header[17], header[18], header[19]
    sky_color = np.array(header[20:23])
    ambient = np.array(header[23:26])
    tint = np.array(header[26:29])

    def decode(coord):
        c = np.clip(coord + 0.5 / 16.0, 0.5 / 16.0, 15.5 / 16.0)
        return np.floor(c * 16.0) / 15.0

    def brightness(level):
        return level / (4.0 - 3.0 * level)

    block_level = decode(light[..., 0])
    sky_level = decode(light[..., 1])
    color = np.maximum(ambient, 0.0) + sky_color * (brightness(sky_level) * sky_factor)[..., None]
    parabolic = (2.0 * block_level - 1.0) ** 2
    block_color = tint + (1.0 - tint) * (0.9 * parabolic)[..., None]
    color = color + block_color * (brightness(block_level) * block_factor)[..., None]
    color = np.clip(color, 0.0, 1.0)
    # notGamma mix by gamma.
    m = color.max(axis=-1, keepdims=True)
    scaled = np.where(m > 0, color * ((1.0 - (1.0 - m) ** 4) / np.maximum(m, 1e-9)), color)
    return color + (scaled - color) * np.clip(gamma, 0.0, 1.0)


def render(name):
    header, quads, textures = load_scene(name)
    cam_pos = np.array(header[0:3], dtype=np.float64)
    yaw_deg, pitch_deg, fov_deg = header[3], header[4], header[5]
    fog_color = np.array(header[9:13], dtype=np.float64)
    env_start, env_end, render_start, render_end = header[13:17]

    img = np.tile(fog_color[:3] * 255.0, (H, W, 1)).astype(np.float32)  # OG clear = fog colour
    zbuf = np.full((H, W), np.inf, dtype=np.float32)
    drawn = 0
    current_pass = None

    for flags, mode, cutoff, tex_name, verts in quads:
        pass_id = flags & 1
        clear_depth = bool(flags & 2)
        blend = bool(flags & 4)
        depth_write = bool(flags & 8)
        depth_test = bool(flags & 16)
        cull = bool(flags & 32)
        apply_fog = bool(flags & 64)
        apply_lightmap = bool(flags & 128)
        if pass_id != current_pass:
            current_pass = pass_id
            if clear_depth:
                zbuf[:] = np.inf
        if pass_id == 1:
            # Hand space: camera at origin, yaw/pitch 0, FOV 70.
            eye = np.zeros(3)
            yaw, pitch, fov = math.pi, 0.0, 70.0  # hand forward -Z
        else:
            eye = cam_pos
            yaw, pitch, fov = math.radians(yaw_deg), math.radians(pitch_deg), fov_deg
        fwd = np.array([-math.sin(yaw) * math.cos(pitch), -math.sin(pitch),
                        math.cos(yaw) * math.cos(pitch)])
        right = np.cross(fwd, [0.0, 1.0, 0.0])
        right /= np.linalg.norm(right)
        up = np.cross(right, fwd)
        focal = (H / 2) / math.tan(math.radians(fov / 2))

        rel = verts[:, :3].astype(np.float64) - eye
        cam = np.stack([rel @ right, rel @ up, rel @ fwd], axis=1)
        if (cam[:, 2] < 0.05).all():
            continue
        # attrs: cam xyz, rel xyz, uv, color rgba, light xy
        poly = np.concatenate([cam, rel, verts[:, 3:].astype(np.float64)], axis=1)
        poly = clip_near([row for row in poly])
        if len(poly) < 3:
            continue
        tex = textures[tex_name]
        th, tw = tex.shape[:2]
        for i in range(1, len(poly) - 1):
            tri = np.stack([poly[0], poly[i], poly[i + 1]])
            sx = W / 2 + focal * tri[:, 0] / tri[:, 2]
            sy = H / 2 - focal * tri[:, 1] / tri[:, 2]
            area = ((sx[1] - sx[0]) * (sy[2] - sy[0])
                    - (sx[2] - sx[0]) * (sy[1] - sy[0]))
            # GLES front face CCW in NDC (y up); screen y is
            # down, so front faces have negative screen area.
            if cull and area >= 0:
                continue
            minx = int(max(0, np.floor(sx.min())))
            maxx = int(min(W - 1, np.ceil(sx.max())))
            miny = int(max(0, np.floor(sy.min())))
            maxy = int(min(H - 1, np.ceil(sy.max())))
            if minx > maxx or miny > maxy:
                continue
            xs, ys = np.meshgrid(np.arange(minx, maxx + 1) + 0.5,
                                  np.arange(miny, maxy + 1) + 0.5)
            denom = (sy[1] - sy[2]) * (sx[0] - sx[2]) + (sx[2] - sx[1]) * (sy[0] - sy[2])
            if denom == 0:
                continue
            w0 = ((sy[1] - sy[2]) * (xs - sx[2]) + (sx[2] - sx[1]) * (ys - sy[2])) / denom
            w1 = ((sy[2] - sy[0]) * (xs - sx[2]) + (sx[0] - sx[2]) * (ys - sy[2])) / denom
            w2 = 1.0 - w0 - w1
            inside = (w0 >= 0) & (w1 >= 0) & (w2 >= 0)
            if not inside.any():
                continue
            inv_z = w0 / tri[0, 2] + w1 / tri[1, 2] + w2 / tri[2, 2]
            z = 1.0 / np.maximum(inv_z, 1e-9)
            sub_z = zbuf[miny:maxy + 1, minx:maxx + 1]
            visible = inside & (z <= sub_z + 1e-4 if depth_test else True)
            if not visible.any():
                continue
            attrs = ((w0 / tri[0, 2])[..., None] * tri[0, 3:]
                     + (w1 / tri[1, 2])[..., None] * tri[1, 3:]
                     + (w2 / tri[2, 2])[..., None] * tri[2, 3:]) / inv_z[..., None]
            # attrs: rel xyz | uv | rgba | light
            u = np.clip((attrs[..., 3] * tw).astype(int), 0, tw - 1)
            v = np.clip((attrs[..., 4] * th).astype(int), 0, th - 1)
            sampled = tex[v, u]
            alpha = sampled[..., 3] / 255.0 * attrs[..., 8]
            visible &= alpha >= cutoff
            if not visible.any():
                continue
            rgb = sampled[..., :3] / 255.0 * attrs[..., 5:8]
            if apply_lightmap:
                rgb = rgb * lightmap_rgb(header, attrs[..., 9:11])
            if apply_fog:
                rel_px = attrs[..., 0:3]
                spherical = np.linalg.norm(rel_px, axis=-1)
                cylindrical = np.maximum(
                    np.linalg.norm(rel_px[..., [0, 2]], axis=-1), np.abs(rel_px[..., 1]))

                def linear(d, start, end):
                    return np.clip((d - start) / (end - start), 0.0, 1.0)

                value = np.maximum(linear(spherical, env_start, env_end),
                                   linear(cylindrical, render_start, render_end))
                value = value * fog_color[3]
                rgb = rgb + (fog_color[:3] - rgb) * value[..., None]
            rgb = np.clip(rgb, 0.0, 1.0) * 255.0
            sub_img = img[miny:maxy + 1, minx:maxx + 1]
            if blend and mode == 1:
                # OVERLAY (celestial): src*alpha + dst
                a = alpha[..., None]
                sub_img[visible] = np.clip(rgb[visible] * a[visible] + sub_img[visible], 0, 255)
            elif blend and mode == 2:
                # CRUMBLING multiply: 2*src*dst
                sub_img[visible] = np.clip(2.0 * (rgb[visible] / 255.0) * (sub_img[visible] / 255.0) * 255.0, 0, 255)
            elif blend:
                a = alpha[..., None]
                sub_img[visible] = rgb[visible] * a[visible] + sub_img[visible] * (1 - a[visible])
            else:
                sub_img[visible] = rgb[visible]
            if depth_write:
                sub_z[visible] = z[visible]
            drawn += 1
    OUTDIR.mkdir(parents=True, exist_ok=True)
    out = OUTDIR / f"McRust_i_{name}.png"
    Image.fromarray(np.clip(img, 0, 255).astype(np.uint8)).save(out)
    print(f"{name}: quads={len(quads)} tris_drawn={drawn} -> {out}")


if __name__ == "__main__":
    for scene in (sys.argv[1:] or SCENES):
        render(scene)

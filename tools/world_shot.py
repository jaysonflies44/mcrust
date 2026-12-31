#!/usr/bin/env python3
"""Host software rasterizer for a McRust world screenshot.

Consumes the mesh dump from examples/world_shot_dump.rs (real
McRust generation + lighting + SectionCompiler meshing over OG
blockstate/model data) and OG textures extracted locally from
the verified research JAR cache (/tmp/mcrust-shot-data).
Geometry, UVs, vertex colour (cardinal shading * lightmap *
tint) all come from McRust systems; this script only does
perspective projection + z-buffered nearest-neighbour texture
sampling, mirroring the GLES renderer's solid/cutout/
translucent passes and OG sky colour #78a7ff. It is NOT a
phone screenshot and claims no device evidence.

Usage: world_shot.py [yaw_deg] [pitch_deg] [out.png]
Minecraft yaw: 0=+Z south, -90=+X east, 180=-Z, 90=-X.
Pitch positive = look down. FOV 70 vertical (OG default).
"""
import math
import struct
import sys
from pathlib import Path

import numpy as np
from PIL import Image

W, H = 1280, 720
SKY = np.array([0x78, 0xA7, 0xFF], dtype=np.uint8)
MESH = Path("/tmp/mcrust-mesh.bin")
TEXDIR = Path("/tmp/mcrust-shot-data/assets/minecraft/textures")


def load_mesh():
    data = MESH.read_bytes()
    spawn = struct.unpack_from("<3i", data, 0)
    center = struct.unpack_from("<2i", data, 12)
    off = 20
    quads = []
    textures = {}
    while off < len(data):
        layer = data[off]
        tlen = data[off + 1]
        tex = data[off + 2 : off + 2 + tlen].decode()
        off += 2 + tlen
        verts = np.frombuffer(data, dtype="<f4", count=36, offset=off).reshape(4, 9)
        off += 36 * 4
        quads.append((layer, tex, verts.copy()))
        if tex not in textures:
            # texture id e.g. "block/grass_block_top"
            path = TEXDIR / f"{tex}.png"
            img = Image.open(path).convert("RGBA")
            textures[tex] = np.asarray(img).astype(np.float32)
    return spawn, center, quads, textures


def clip_near(poly, near=0.05):
    """Sutherland-Hodgman against z >= near (camera space,
    z forward). Vertices are (x, y, z, u, v, r, g, b, a)."""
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


def render(yaw_deg, pitch_deg, out_path):
    spawn, center, quads, textures = load_mesh()
    eye = np.array([spawn[0] + 0.5, spawn[1] + 1.62, spawn[2] + 0.5])
    yaw, pitch = math.radians(yaw_deg), math.radians(pitch_deg)
    fwd = np.array(
        [
            -math.sin(yaw) * math.cos(pitch),
            -math.sin(pitch),
            math.cos(yaw) * math.cos(pitch),
        ]
    )
    right = np.cross(fwd, [0.0, 1.0, 0.0])
    right /= np.linalg.norm(right)
    up = np.cross(right, fwd)
    focal = (H / 2) / math.tan(math.radians(70 / 2))

    img = np.tile(SKY, (H, W, 1)).astype(np.float32)
    zbuf = np.full((H, W), np.inf, dtype=np.float32)

    # Solid + cutout first (depth write), translucent last
    # sorted far-to-near (no depth write), like the GLES passes.
    ordered = [q for q in quads if q[0] < 2] + sorted(
        (q for q in quads if q[0] == 2),
        key=lambda q: -np.linalg.norm(q[2][:, :3].mean(axis=0) - eye),
    )
    drawn = 0
    for layer, tex_name, verts in ordered:
        rel = verts[:, :3].astype(np.float64) - eye
        cam = np.stack([rel @ right, rel @ up, rel @ fwd], axis=1)
        if (cam[:, 2] < 0.05).all():
            continue
        poly = np.concatenate([cam, verts[:, 3:].astype(np.float64)], axis=1)
        poly = clip_near([row for row in poly])
        if len(poly) < 3:
            continue
        tex = textures[tex_name]
        th, tw = tex.shape[:2]
        for i in range(1, len(poly) - 1):
            tri = np.stack([poly[0], poly[i], poly[i + 1]])
            sx = W / 2 + focal * tri[:, 0] / tri[:, 2]
            sy = H / 2 - focal * tri[:, 1] / tri[:, 2]
            minx, maxx = int(max(0, np.floor(sx.min()))), int(min(W - 1, np.ceil(sx.max())))
            miny, maxy = int(max(0, np.floor(sy.min()))), int(min(H - 1, np.ceil(sy.max())))
            if minx > maxx or miny > maxy:
                continue
            xs, ys = np.meshgrid(
                np.arange(minx, maxx + 1) + 0.5, np.arange(miny, maxy + 1) + 0.5
            )
            denom = (sy[1] - sy[2]) * (sx[0] - sx[2]) + (sx[2] - sx[1]) * (sy[0] - sy[2])
            if denom == 0:
                continue
            w0 = ((sy[1] - sy[2]) * (xs - sx[2]) + (sx[2] - sx[1]) * (ys - sy[2])) / denom
            w1 = ((sy[2] - sy[0]) * (xs - sx[2]) + (sx[0] - sx[2]) * (ys - sy[2])) / denom
            w2 = 1.0 - w0 - w1
            inside = (w0 >= 0) & (w1 >= 0) & (w2 >= 0)
            if not inside.any():
                continue
            # Perspective-correct interpolation.
            inv_z = w0 / tri[0, 2] + w1 / tri[1, 2] + w2 / tri[2, 2]
            z = 1.0 / np.maximum(inv_z, 1e-9)
            sub_z = zbuf[miny : maxy + 1, minx : maxx + 1]
            visible = inside & (z < sub_z)
            if not visible.any():
                continue
            attrs = (
                (w0 / tri[0, 2])[..., None] * tri[0, 3:]
                + (w1 / tri[1, 2])[..., None] * tri[1, 3:]
                + (w2 / tri[2, 2])[..., None] * tri[2, 3:]
            ) / inv_z[..., None]
            u = np.clip((attrs[..., 0] * tw).astype(int), 0, tw - 1)
            v = np.clip((attrs[..., 1] * th).astype(int), 0, th - 1)
            sampled = tex[v, u]  # RGBA 0..255
            alpha = sampled[..., 3] / 255.0
            if layer < 2:
                visible &= alpha >= 0.5
                if not visible.any():
                    continue
            rgb = sampled[..., :3] * attrs[..., 2:5]
            sub_img = img[miny : maxy + 1, minx : maxx + 1]
            if layer == 2:
                a = (alpha * attrs[..., 5])[..., None]
                sub_img[visible] = rgb[visible] * a[visible] + sub_img[visible] * (
                    1 - a[visible]
                )
            else:
                sub_img[visible] = rgb[visible]
                sub_z[visible] = z[visible]
            drawn += 1
    Image.fromarray(np.clip(img, 0, 255).astype(np.uint8)).save(out_path)
    print(
        f"spawn={spawn} center={center} eye={eye} yaw={yaw_deg} pitch={pitch_deg} "
        f"quads={len(quads)} tris_drawn={drawn} -> {out_path}"
    )


if __name__ == "__main__":
    yaw = float(sys.argv[1]) if len(sys.argv) > 1 else -90.0
    pitch = float(sys.argv[2]) if len(sys.argv) > 2 else 8.0
    out = sys.argv[3] if len(sys.argv) > 3 else "/tmp/mcrust-world.png"
    render(yaw, pitch, out)

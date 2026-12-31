//! H damage host screenshot: hurt camera tilt +
//! vignette overlay (left) and death POOF particles
//! behind the DeathScreen red gradient (right),
//! rendered with the real ParticleEngine /
//! LocalPlayer death path + extract_quads and OG
//! textures extracted at runtime from the verified
//! JAR into /tmp (nothing proprietary in the repo).
//! Host software render, not a phone capture.
//! Output: ~/workspace/your_files/
//! McRust_h_damage.png (path from argv[1]).
//!
//! Left: GameRenderer.bobHurt at hurtTime 8.4/10
//! (peak tilt -14 degrees, damageTiltStrength 1)
//! applied as camera roll, then Hud vignette
//! (brightness 1, dark area) with the OG
//! (ZERO, ONE_MINUS_SRC_COLOR) blend. OG has no red
//! hurt screen flash; this is the exact overlay.
//! Right: player killed, deathTime ticked to 20,
//! POOF burst 6 ticks in, DeathScreen gradient
//! 0x60500000 -> 0xA0803030 over the world.

use std::collections::HashMap;

use mcrust::net::minecraft::client::camera::Camera;
use mcrust::net::minecraft::client::gui::hud::Hud;
use mcrust::net::minecraft::client::particle::particle_engine::{ParticleEngine, ParticleEvent};
use mcrust::net::minecraft::client::player::local_player::LocalPlayer;
use mcrust::net::minecraft::server::level::particle_status::ParticleStatus;
use mcrust::net::minecraft::world::entity::player::player;
use mcrust::net::minecraft::world::phys::vec3::Vec3;
use mcrust::platform::png::{decode_png, encode_png_rgba};
use mcrust::platform::render_math::DynamicQuad;
use mcrust::platform::zip::ZipArchive;

const W: usize = 1280;
const H: usize = 720;

struct Tex {
    w: usize,
    h: usize,
    rgba: Vec<u8>,
}

struct Tri {
    pos: [[f32; 3]; 3],
    uv: [[f32; 2]; 3],
    color: [f32; 4],
    tex: String,
    blend: bool,
}

fn quad_tris(quad: &DynamicQuad, out: &mut Vec<Tri>) {
    for idx in [[0usize, 1, 2], [0, 2, 3]] {
        out.push(Tri {
            pos: idx.map(|i| quad.vertices[i].pos),
            uv: idx.map(|i| quad.vertices[i].uv),
            color: quad.vertices[0].color,
            tex: quad.texture.clone(),
            blend: quad.blend,
        });
    }
}

/// One textured cube face quad (opaque, shaded).
fn face(out: &mut Vec<Tri>, tex: &str, corners: [[f32; 3]; 4], shade: f32) {
    face_rgb(out, tex, corners, [shade, shade, shade])
}

fn face_rgb(out: &mut Vec<Tri>, tex: &str, corners: [[f32; 3]; 4], rgb: [f32; 3]) {
    let uvs = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
    for idx in [[0usize, 1, 2], [0, 2, 3]] {
        out.push(Tri {
            pos: idx.map(|i| corners[i]),
            uv: idx.map(|i| uvs[i]),
            color: [rgb[0], rgb[1], rgb[2], 1.0],
            tex: tex.to_string(),
            blend: false,
        });
    }
}

fn cube(out: &mut Vec<Tri>, x: f32, y: f32, z: f32, top: &str, side: &str) {
    let (x1, y1, z1) = (x + 1.0, y + 1.0, z + 1.0);
    // Grass top texture is greyscale; OG biome tint
    // (plains-ish) applied for the host shot only.
    let top_tint = if top == "block/grass_block_top" {
        [0.45, 0.72, 0.30]
    } else {
        [1.0, 1.0, 1.0]
    };
    face_rgb(
        out,
        top,
        [[x, y1, z1], [x1, y1, z1], [x1, y1, z], [x, y1, z]],
        top_tint,
    );
    face(
        out,
        side,
        [[x, y, z], [x1, y, z], [x1, y1, z], [x, y1, z]],
        0.8,
    );
    face(
        out,
        side,
        [[x1, y, z1], [x, y, z1], [x, y1, z1], [x1, y1, z1]],
        0.8,
    );
    face(
        out,
        side,
        [[x, y, z1], [x, y, z], [x, y1, z], [x, y1, z1]],
        0.6,
    );
    face(
        out,
        side,
        [[x1, y, z], [x1, y, z1], [x1, y1, z1], [x1, y1, z]],
        0.6,
    );
}

#[allow(clippy::too_many_arguments)]
fn render(
    tris: &[Tri],
    camera: &Camera,
    textures: &HashMap<String, Tex>,
    img: &mut [u8],
    depth: &mut [f32],
    x_off: usize,
    panel_w: usize,
    roll_deg: f32,
) {
    let fwd = camera.forward();
    let (r0, u0) = (camera.right(), camera.up());
    let (sin, cos) = roll_deg.to_radians().sin_cos();
    let right = [
        r0[0] * cos + u0[0] * sin,
        r0[1] * cos + u0[1] * sin,
        r0[2] * cos + u0[2] * sin,
    ];
    let up = [
        u0[0] * cos - r0[0] * sin,
        u0[1] * cos - r0[1] * sin,
        u0[2] * cos - r0[2] * sin,
    ];
    let focal = (H as f32 / 2.0) / (camera.fov_deg.to_radians() / 2.0).tan();
    let project = |p: [f32; 3]| -> Option<(f32, f32, f32)> {
        let rel = [
            p[0] - camera.pos[0],
            p[1] - camera.pos[1],
            p[2] - camera.pos[2],
        ];
        let z = rel[0] * fwd[0] + rel[1] * fwd[1] + rel[2] * fwd[2];
        if z < 0.1 {
            return None;
        }
        let x = rel[0] * right[0] + rel[1] * right[1] + rel[2] * right[2];
        let y = rel[0] * up[0] + rel[1] * up[1] + rel[2] * up[2];
        Some((
            x_off as f32 + panel_w as f32 / 2.0 + x / z * focal,
            H as f32 / 2.0 - y / z * focal,
            z,
        ))
    };
    // Opaque first, then blended far-to-near.
    let mut order: Vec<usize> = (0..tris.len()).collect();
    order.sort_by_key(|&i| tris[i].blend);
    for i in order {
        let tri = &tris[i];
        let Some(tex) = textures.get(&tri.tex) else {
            continue;
        };
        let pts: Vec<(f32, f32, f32)> = match tri
            .pos
            .iter()
            .map(|p| project(*p))
            .collect::<Option<Vec<_>>>()
        {
            Some(v) => v,
            None => continue,
        };
        let (x0, y0, z0) = pts[0];
        let (x1, y1, z1) = pts[1];
        let (x2, y2, z2) = pts[2];
        let area = (x1 - x0) * (y2 - y0) - (x2 - x0) * (y1 - y0);
        if area.abs() < 1e-6 {
            continue;
        }
        let min_x = (x0.min(x1).min(x2).floor() as i32).max(x_off as i32);
        let max_x = (x0.max(x1).max(x2).ceil() as i32).min((x_off + panel_w) as i32 - 1);
        let min_y = (y0.min(y1).min(y2).floor() as i32).max(0);
        let max_y = (y0.max(y1).max(y2).ceil() as i32).min(H as i32 - 1);
        for py in min_y..=max_y {
            for px in min_x..=max_x {
                let (fx, fy) = (px as f32 + 0.5, py as f32 + 0.5);
                let w0 = ((x1 - fx) * (y2 - fy) - (x2 - fx) * (y1 - fy)) / area;
                let w1 = ((x2 - fx) * (y0 - fy) - (x0 - fx) * (y2 - fy)) / area;
                let w2 = 1.0 - w0 - w1;
                if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                    continue;
                }
                // Perspective-correct depth/uv via 1/z.
                let iz = w0 / z0 + w1 / z1 + w2 / z2;
                let z = 1.0 / iz;
                let di = py as usize * W + px as usize;
                if z >= depth[di] {
                    continue;
                }
                let u =
                    (w0 * tri.uv[0][0] / z0 + w1 * tri.uv[1][0] / z1 + w2 * tri.uv[2][0] / z2) / iz;
                let v =
                    (w0 * tri.uv[0][1] / z0 + w1 * tri.uv[1][1] / z1 + w2 * tri.uv[2][1] / z2) / iz;
                let tx = ((u.rem_euclid(1.0)) * tex.w as f32) as usize % tex.w;
                let ty = ((v.rem_euclid(1.0)) * tex.h as f32) as usize % tex.h;
                let ti = (ty * tex.w + tx) * 4;
                let a = tex.rgba[ti + 3] as f32 / 255.0 * tri.color[3];
                if a < 0.01 {
                    continue;
                }
                if !tri.blend {
                    depth[di] = z;
                }
                for c in 0..3 {
                    let src = tex.rgba[ti + c] as f32 * tri.color[c];
                    let dst = img[di * 4 + c] as f32;
                    img[di * 4 + c] = (src * a + dst * (1.0 - a)) as u8;
                }
                img[di * 4 + 3] = 255;
            }
        }
    }
}

fn load_textures() -> HashMap<String, Tex> {
    // Read straight from the verified JAR (particle +
    // vignette textures are not in the client_data
    // extraction allowlist yet; host shot only).
    let jar = std::fs::read("research/original/client.jar").unwrap();
    let archive = ZipArchive::parse(&jar).unwrap();
    let mut map = HashMap::new();
    for name in [
        "block/grass_block_top",
        "block/grass_block_side",
        "block/stone",
        "misc/vignette",
        "particle/generic_0",
        "particle/generic_1",
        "particle/generic_2",
        "particle/generic_3",
        "particle/generic_4",
        "particle/generic_5",
        "particle/generic_6",
        "particle/generic_7",
    ] {
        let bytes = archive
            .read(&format!("assets/minecraft/textures/{name}.png"))
            .unwrap()
            .unwrap();
        let img = decode_png(&bytes).unwrap();
        map.insert(
            name.to_string(),
            Tex {
                w: img.width as usize,
                h: img.height as usize,
                rgba: img.rgba,
            },
        );
    }
    map
}

fn ground(tris: &mut Vec<Tri>) {
    for x in -4..4 {
        for z in -4..4 {
            cube(
                tris,
                x as f32,
                63.0,
                z as f32,
                "block/grass_block_top",
                "block/grass_block_side",
            );
        }
    }
}

fn wall(tris: &mut Vec<Tri>) {
    for x in -3..3 {
        for y in 64..67 {
            cube(tris, x as f32, y as f32, 3.0, "block/stone", "block/stone");
        }
    }
}

/// OG Hud vignette: dst *= 1 - tex * colour over the
/// panel (GuiPipeline.VIGNETTE blend).
fn apply_vignette(img: &mut [u8], textures: &HashMap<String, Tex>, x_off: usize, color: [f32; 4]) {
    let tex = &textures["misc/vignette"];
    for py in 0..H {
        for px in 0..W / 2 {
            let tx = px * tex.w / (W / 2);
            let ty = py * tex.h / H;
            let ti = (ty * tex.w + tx) * 4;
            let di = (py * W + x_off + px) * 4;
            for c in 0..3 {
                let src = tex.rgba[ti + c] as f32 / 255.0 * color[c];
                img[di + c] = (img[di + c] as f32 * (1.0 - src)) as u8;
            }
        }
    }
}

/// OG DeathScreen extractDeathBackground gradient:
/// fillGradient 0x60500000 (top) -> 0xA0803030
/// (bottom), normal alpha blend per row.
fn apply_death_gradient(img: &mut [u8], x_off: usize) {
    let top = [0x50u8, 0x00, 0x00, 0x60];
    let bottom = [0x80u8, 0x30, 0x30, 0xA0];
    for py in 0..H {
        let t = py as f32 / H as f32;
        let mut rgba = [0f32; 4];
        for c in 0..4 {
            rgba[c] = top[c] as f32 + (bottom[c] as f32 - top[c] as f32) * t;
        }
        let a = rgba[3] / 255.0;
        for px in 0..W / 2 {
            let di = (py * W + x_off + px) * 4;
            for c in 0..3 {
                img[di + c] = (rgba[c] * a + img[di + c] as f32 * (1.0 - a)) as u8;
            }
        }
    }
}

fn main() {
    let out_path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "../your_files/McRust_h_damage.png".to_string());
    let textures = load_textures();
    let mut img = vec![0u8; W * H * 4];
    for i in 0..W * H {
        img[i * 4] = 120;
        img[i * 4 + 1] = 167;
        img[i * 4 + 2] = 255;
        img[i * 4 + 3] = 255;
    }
    let mut depth = vec![f32::INFINITY; W * H];
    let no_solid = |_: i32, y: i32, _: i32| y <= 63;
    let camera = Camera::new([0.5, 65.62, -3.4], 0.0, 8.0);

    // Left: hurt tilt peak + vignette (dark area).
    {
        let mut tris = Vec::new();
        ground(&mut tris);
        wall(&mut tris);
        // bobHurt: hurt = sin((8.4/10)^4 * PI) ~ 1,
        // tilt = -hurt * 14 * damageTiltStrength(1).
        let hurt = ((8.4f32 / 10.0).powi(4) * std::f32::consts::PI).sin();
        let tilt = -hurt * 14.0;
        println!("hurt panel: tilt {tilt:.2} deg");
        render(
            &tris,
            &camera,
            &textures,
            &mut img,
            &mut depth,
            0,
            W / 2,
            tilt,
        );
        let mut hud = Hud::new();
        hud.update_vignette_brightness(0.0); // dark: target 1
        apply_vignette(&mut img, &textures, 0, hud.vignette_color(0.0));
    }
    // Right: death poof behind the death gradient.
    {
        let mut tris = Vec::new();
        ground(&mut tris);
        wall(&mut tris);
        let mut p = LocalPlayer::new(Vec3::new(0.5, 64.0, 0.5));
        p.hurt(100.0, player::DEATH_MESSAGE_GENERIC);
        for _ in 0..20 {
            p.tick_death();
        }
        let mut engine = ParticleEngine::with_seed(11);
        for event in p.take_particle_events() {
            if let ParticleEvent::Poof { spawns } = event {
                let spawned = engine.add_poof_particles(
                    ParticleStatus::All,
                    Vec3::new(0.5, 65.62, -3.4),
                    &spawns,
                );
                println!("death panel: poof spawned {spawned}");
            }
        }
        for _ in 0..6 {
            engine.tick(&no_solid);
        }
        let quads = engine.extract_quads(1.0, camera.right(), camera.up(), &|_| [1.0, 1.0]);
        println!("death panel: {} poof quads", quads.len());
        for q in &quads {
            quad_tris(q, &mut tris);
        }
        render(
            &tris,
            &camera,
            &textures,
            &mut img,
            &mut depth,
            W / 2,
            W / 2,
            0.0,
        );
        apply_death_gradient(&mut img, W / 2);
    }
    for y in 0..H {
        let i = (y * W + W / 2) * 4;
        img[i..i + 4].copy_from_slice(&[0, 0, 0, 255]);
    }
    let png = encode_png_rgba(W as u32, H as u32, &img).unwrap();
    std::fs::write(&out_path, png).unwrap();
    println!("wrote {out_path}");
}

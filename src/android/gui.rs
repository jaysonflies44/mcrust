//! C8 Android GUI renderer (GLES 3.0, raw FFI): OG sprites,
//! nine-slice buttons, ascii-font text with shadow, title
//! panorama substitute, pause/options/create screens and
//! the OG-layout HUD. Layout/constants come from the
//! mirrored screen/Hud classes; this module only draws.
//! Device rendering unverified until Jayson runs the APK.

#![cfg(target_os = "android")]

use std::collections::HashMap;
use std::ffi::{c_char, c_int, c_uint, c_void, CString};

use crate::net::minecraft::client::gui::components::button::{Button, ButtonKind};
use crate::net::minecraft::client::gui::hud;
use crate::net::minecraft::client::options::OptLabel;
use crate::platform::download::{self, LineKind, ProgressLog};
use crate::platform::gui_assets::{GuiAssets, GuiTexture};
use crate::platform::menu::{gui_scale_factor, AppScreen, MenuState};

const GL_COLOR_BUFFER_BIT: c_uint = 0x4000;
const GL_DEPTH_BUFFER_BIT: c_uint = 0x0100;
const GL_DEPTH_TEST: c_uint = 0x0B71;
const GL_CULL_FACE: c_uint = 0x0B44;
const GL_BLEND: c_uint = 0x0BE2;
const GL_SRC_ALPHA: c_uint = 0x0302;
const GL_ONE_MINUS_SRC_ALPHA: c_uint = 0x0303;
const GL_TEXTURE_2D: c_uint = 0x0DE1;
const GL_TEXTURE0: c_uint = 0x84C0;
const GL_RGBA: c_uint = 0x1908;
const GL_RGBA8: c_uint = 0x8058;
const GL_UNSIGNED_BYTE: c_uint = 0x1401;
const GL_TEXTURE_MIN_FILTER: c_uint = 0x2801;
const GL_TEXTURE_MAG_FILTER: c_uint = 0x2800;
const GL_TEXTURE_WRAP_S: c_uint = 0x2802;
const GL_TEXTURE_WRAP_T: c_uint = 0x2803;
const GL_NEAREST: c_int = 0x2600;
const GL_LINEAR: c_int = 0x2601;
const GL_CLAMP_TO_EDGE: c_int = 0x812F;
const GL_REPEAT: c_int = 0x2901;
const GL_ARRAY_BUFFER: c_uint = 0x8892;
const GL_DYNAMIC_DRAW: c_uint = 0x88E8;
const GL_FLOAT: c_uint = 0x1406;
const GL_TRIANGLES: c_uint = 0x0004;
const GL_VERTEX_SHADER: c_uint = 0x8B31;
const GL_FRAGMENT_SHADER: c_uint = 0x8B30;
const GL_COMPILE_STATUS: c_uint = 0x8B81;
const GL_LINK_STATUS: c_uint = 0x8B82;
const GL_PACK_ALIGNMENT: c_uint = 0x0D05;

#[link(name = "GLESv3")]
extern "C" {
    fn glClearColor(r: f32, g: f32, b: f32, a: f32);
    fn glClear(mask: c_uint);
    fn glViewport(x: c_int, y: c_int, w: c_int, h: c_int);
    fn glEnable(cap: c_uint);
    fn glDisable(cap: c_uint);
    fn glBlendFunc(s: c_uint, d: c_uint);
    fn glCreateShader(kind: c_uint) -> c_uint;
    fn glShaderSource(
        shader: c_uint,
        count: c_int,
        strings: *const *const c_char,
        lengths: *const c_int,
    );
    fn glCompileShader(shader: c_uint);
    fn glGetShaderiv(shader: c_uint, pname: c_uint, params: *mut c_int);
    fn glCreateProgram() -> c_uint;
    fn glAttachShader(program: c_uint, shader: c_uint);
    fn glLinkProgram(program: c_uint);
    fn glGetProgramiv(program: c_uint, pname: c_uint, params: *mut c_int);
    fn glUseProgram(program: c_uint);
    fn glGetUniformLocation(program: c_uint, name: *const c_char) -> c_int;
    fn glUniform1i(loc: c_int, value: c_int);
    fn glGenTextures(n: c_int, textures: *mut c_uint);
    fn glBindTexture(target: c_uint, texture: c_uint);
    fn glActiveTexture(texture: c_uint);
    fn glTexImage2D(
        target: c_uint,
        level: c_int,
        internal: c_int,
        w: c_int,
        h: c_int,
        border: c_int,
        format: c_uint,
        kind: c_uint,
        pixels: *const c_void,
    );
    fn glTexParameteri(target: c_uint, pname: c_uint, param: c_int);
    fn glGenVertexArrays(n: c_int, arrays: *mut c_uint);
    fn glBindVertexArray(array: c_uint);
    fn glGenBuffers(n: c_int, buffers: *mut c_uint);
    fn glBindBuffer(target: c_uint, buffer: c_uint);
    fn glBufferData(target: c_uint, size: isize, data: *const c_void, usage: c_uint);
    fn glVertexAttribPointer(
        index: c_uint,
        size: c_int,
        kind: c_uint,
        normalized: u8,
        stride: c_int,
        pointer: *const c_void,
    );
    fn glEnableVertexAttribArray(index: c_uint);
    fn glDrawArrays(mode: c_uint, first: c_int, count: c_int);
    fn glDeleteBuffers(n: c_int, buffers: *const c_uint);
    fn glDeleteVertexArrays(n: c_int, arrays: *const c_uint);
    fn glDeleteTextures(n: c_int, textures: *const c_uint);
    fn glDeleteProgram(program: c_uint);
    fn glReadPixels(
        x: c_int,
        y: c_int,
        w: c_int,
        h: c_int,
        format: c_uint,
        kind: c_uint,
        pixels: *mut c_void,
    );
    fn glPixelStorei(pname: c_uint, param: c_int);
}

const VERT_TEX: &str = "#version 300 es\n\
layout(location=0) in vec2 a_pos;\n\
layout(location=1) in vec2 a_uv;\n\
layout(location=2) in vec4 a_color;\n\
out vec2 v_uv; out vec4 v_color;\n\
void main(){ v_uv=a_uv; v_color=a_color; gl_Position=vec4(a_pos,0.0,1.0); }\n";
const FRAG_TEX: &str = "#version 300 es\n\
precision mediump float;\n\
uniform sampler2D u_tex;\n\
in vec2 v_uv; in vec4 v_color; out vec4 frag;\n\
void main(){ frag=texture(u_tex,v_uv)*v_color; }\n";
const VERT_COL: &str = "#version 300 es\n\
layout(location=0) in vec2 a_pos;\n\
layout(location=1) in vec4 a_color;\n\
out vec4 v_color;\n\
void main(){ v_color=a_color; gl_Position=vec4(a_pos,0.0,1.0); }\n";
const FRAG_COL: &str = "#version 300 es\n\
precision mediump float;\n\
in vec4 v_color; out vec4 frag;\n\
void main(){ frag=v_color; }\n";

fn compile(kind: c_uint, src: &str) -> Result<c_uint, String> {
    let csrc = CString::new(src).map_err(|e| e.to_string())?;
    unsafe {
        let shader = glCreateShader(kind);
        let ptr = csrc.as_ptr();
        glShaderSource(shader, 1, &ptr, std::ptr::null());
        glCompileShader(shader);
        let mut ok: c_int = 0;
        glGetShaderiv(shader, GL_COMPILE_STATUS, &mut ok);
        if ok == 0 {
            return Err("gui shader compile failed".into());
        }
        Ok(shader)
    }
}

fn program(vert: &str, frag: &str) -> Result<c_uint, String> {
    unsafe {
        let p = glCreateProgram();
        glAttachShader(p, compile(GL_VERTEX_SHADER, vert)?);
        glAttachShader(p, compile(GL_FRAGMENT_SHADER, frag)?);
        glLinkProgram(p);
        let mut ok: c_int = 0;
        glGetProgramiv(p, GL_LINK_STATUS, &mut ok);
        if ok == 0 {
            return Err("gui program link failed".into());
        }
        Ok(p)
    }
}

fn upload_texture(tex: &GuiTexture, linear: bool, repeat: bool) -> c_uint {
    unsafe {
        let mut id: c_uint = 0;
        glGenTextures(1, &mut id);
        glActiveTexture(GL_TEXTURE0);
        glBindTexture(GL_TEXTURE_2D, id);
        glTexImage2D(
            GL_TEXTURE_2D,
            0,
            GL_RGBA8 as c_int,
            tex.width as c_int,
            tex.height as c_int,
            0,
            GL_RGBA,
            GL_UNSIGNED_BYTE,
            tex.rgba.as_ptr() as *const c_void,
        );
        let filter = if linear { GL_LINEAR } else { GL_NEAREST };
        let wrap = if repeat { GL_REPEAT } else { GL_CLAMP_TO_EDGE };
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, filter);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, filter);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, wrap);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, wrap);
        id
    }
}

pub struct GuiRenderer {
    tex_program: c_uint,
    col_program: c_uint,
    textures: HashMap<&'static str, c_uint>,
    font_tex: c_uint,
    panorama_tex: [Option<c_uint>; 6],
    /// World icon.png textures by file path (FaviconTexture
    /// subset): (len, mtime, gl id), reloaded on change.
    world_icons: std::cell::RefCell<HashMap<String, (u64, std::time::SystemTime, c_uint)>>,
    generation: u64,
}

/// One painter-ordered draw segment. H GUI fix: segments
/// flush in submission order (OG GuiGraphics stratum order).
/// The old batch grouped verts by texture name and drew all
/// colored rects first, so any text submitted before a later
/// opaque sprite (button labels after the screen title,
/// search hint, item counts after the panel title) was
/// painted UNDER that sprite: blank buttons, missing texts,
/// counts under blocks. Consecutive same-texture draws still
/// merge into one segment.
enum Segment {
    /// verts pos2+col4
    Colored(Vec<f32>),
    /// (texture name, verts pos2+uv2+col4)
    Textured(&'static str, Vec<f32>),
    /// Runtime texture key (world icon.png), same verts.
    Dynamic(String, Vec<f32>),
}

/// One frame's draw list in gui units.
struct Batch {
    gui_w: f32,
    gui_h: f32,
    segments: Vec<Segment>,
    /// Optional clip rect (x, y, w, h) in gui units; the
    /// world list uses it as the OG scissor subset.
    clip: Option<(f32, f32, f32, f32)>,
}

impl Batch {
    fn new(pixel_w: i32, pixel_h: i32, scale: f32) -> Self {
        Self {
            gui_w: pixel_w as f32 / scale,
            gui_h: pixel_h as f32 / scale,
            segments: Vec::new(),
            clip: None,
        }
    }
    fn ndc(&self, x: f32, y: f32) -> (f32, f32) {
        (x / self.gui_w * 2.0 - 1.0, 1.0 - y / self.gui_h * 2.0)
    }
    fn colored_verts(&mut self) -> &mut Vec<f32> {
        if !matches!(self.segments.last(), Some(Segment::Colored(_))) {
            self.segments.push(Segment::Colored(Vec::new()));
        }
        match self.segments.last_mut() {
            Some(Segment::Colored(v)) => v,
            _ => unreachable!(),
        }
    }
    fn textured_verts(&mut self, tex: &'static str) -> &mut Vec<f32> {
        if !matches!(self.segments.last(), Some(Segment::Textured(n, _)) if *n == tex) {
            self.segments.push(Segment::Textured(tex, Vec::new()));
        }
        match self.segments.last_mut() {
            Some(Segment::Textured(_, v)) => v,
            _ => unreachable!(),
        }
    }
    fn dynamic_verts(&mut self, key: &str) -> &mut Vec<f32> {
        if !matches!(self.segments.last(), Some(Segment::Dynamic(n, _)) if n == key) {
            self.segments
                .push(Segment::Dynamic(key.to_string(), Vec::new()));
        }
        match self.segments.last_mut() {
            Some(Segment::Dynamic(_, v)) => v,
            _ => unreachable!(),
        }
    }
    /// Full-UV quad from a runtime texture (world icon).
    fn dynamic_sprite(&mut self, key: &str, x: f32, y: f32, w: f32, h: f32) {
        let (x0, y0) = self.ndc(x, y);
        let (x1, y1) = self.ndc(x + w, y + h);
        let verts = self.dynamic_verts(key);
        for (px, py, u, v) in [
            (x0, y0, 0.0, 0.0),
            (x1, y0, 1.0, 0.0),
            (x1, y1, 1.0, 1.0),
            (x0, y0, 0.0, 0.0),
            (x1, y1, 1.0, 1.0),
            (x0, y1, 0.0, 1.0),
        ] {
            verts.extend_from_slice(&[px, py, u, v, 1.0, 1.0, 1.0, 1.0]);
        }
    }
    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: [f32; 4]) {
        let (x, y, w, h) = match self.clip {
            Some((cx, cy, cw, ch)) => {
                let nx = x.max(cx);
                let ny = y.max(cy);
                let nw = (x + w).min(cx + cw) - nx;
                let nh = (y + h).min(cy + ch) - ny;
                if nw <= 0.0 || nh <= 0.0 {
                    return;
                }
                (nx, ny, nw, nh)
            }
            None => (x, y, w, h),
        };
        let (x0, y0) = self.ndc(x, y);
        let (x1, y1) = self.ndc(x + w, y + h);
        for (px, py) in [(x0, y0), (x1, y0), (x1, y1), (x0, y0), (x1, y1), (x0, y1)] {
            self.colored_verts().extend_from_slice(&[px, py]);
            self.colored_verts().extend_from_slice(&color);
        }
    }
    /// Vertical gradient (OG fillGradient subset).
    fn gradient_rect(&mut self, x: f32, y: f32, w: f32, h: f32, top: [f32; 4], bottom: [f32; 4]) {
        let (x0, y0) = self.ndc(x, y);
        let (x1, y1) = self.ndc(x + w, y + h);
        for (px, py, color) in [
            (x0, y0, top),
            (x1, y0, top),
            (x1, y1, bottom),
            (x0, y0, top),
            (x1, y1, bottom),
            (x0, y1, bottom),
        ] {
            self.colored_verts().extend_from_slice(&[px, py]);
            self.colored_verts().extend_from_slice(&color);
        }
    }
    /// Filled circle (joystick base/knob), triangle fan.
    fn circle(&mut self, cx: f32, cy: f32, r: f32, color: [f32; 4]) {
        let segments = 40;
        for i in 0..segments {
            let a0 = i as f32 / segments as f32 * std::f32::consts::TAU;
            let a1 = (i + 1) as f32 / segments as f32 * std::f32::consts::TAU;
            for (x, y) in [
                (cx, cy),
                (cx + r * a0.cos(), cy + r * a0.sin()),
                (cx + r * a1.cos(), cy + r * a1.sin()),
            ] {
                let (px, py) = self.ndc(x, y);
                self.colored_verts().extend_from_slice(&[px, py]);
                self.colored_verts().extend_from_slice(&color);
            }
        }
    }
    /// Ring outline (joystick ring/thresholds).
    fn ring(&mut self, cx: f32, cy: f32, r: f32, width: f32, color: [f32; 4]) {
        let segments = 48;
        for i in 0..segments {
            let a0 = i as f32 / segments as f32 * std::f32::consts::TAU;
            let a1 = (i + 1) as f32 / segments as f32 * std::f32::consts::TAU;
            let quad = [
                (cx + (r - width) * a0.cos(), cy + (r - width) * a0.sin()),
                (cx + r * a0.cos(), cy + r * a0.sin()),
                (cx + r * a1.cos(), cy + r * a1.sin()),
                (cx + (r - width) * a1.cos(), cy + (r - width) * a1.sin()),
            ];
            for (x, y) in [quad[0], quad[1], quad[2], quad[0], quad[2], quad[3]] {
                let (px, py) = self.ndc(x, y);
                self.colored_verts().extend_from_slice(&[px, py]);
                self.colored_verts().extend_from_slice(&color);
            }
        }
    }
    /// Arbitrary textured quad in gui units (panorama cube).
    fn tex_quad(&mut self, tex: &'static str, corners: [(f32, f32, f32, f32); 4]) {
        self.tex_quad_tinted(tex, corners, [1.0; 4]);
    }
    fn tex_quad_tinted(
        &mut self,
        tex: &'static str,
        corners: [(f32, f32, f32, f32); 4],
        color: [f32; 4],
    ) {
        // Optional clip (portrait rect): Sutherland-Hodgman
        // polygon clip in gui units, UV interpolated.
        let mut poly: Vec<(f32, f32, f32, f32)> = corners.to_vec();
        if let Some((cx, cy, cw, ch)) = self.clip {
            for (axis, bound, keep_below) in [
                (0usize, cx, false),
                (0, cx + cw, true),
                (1, cy, false),
                (1, cy + ch, true),
            ] {
                if poly.is_empty() {
                    break;
                }
                let coord = |p: &(f32, f32, f32, f32)| if axis == 0 { p.0 } else { p.1 };
                let inside = |p: &(f32, f32, f32, f32)| {
                    if keep_below {
                        coord(p) <= bound
                    } else {
                        coord(p) >= bound
                    }
                };
                let mut out = Vec::new();
                for i in 0..poly.len() {
                    let cur = poly[i];
                    let prev = poly[(i + poly.len() - 1) % poly.len()];
                    if inside(&cur) != inside(&prev) {
                        let f = (bound - coord(&prev)) / (coord(&cur) - coord(&prev));
                        out.push((
                            prev.0 + (cur.0 - prev.0) * f,
                            prev.1 + (cur.1 - prev.1) * f,
                            prev.2 + (cur.2 - prev.2) * f,
                            prev.3 + (cur.3 - prev.3) * f,
                        ));
                    }
                    if inside(&cur) {
                        out.push(cur);
                    }
                }
                poly = out;
            }
        }
        if poly.len() < 3 {
            return;
        }
        let (gw, gh) = (self.gui_w, self.gui_h);
        let verts = self.textured_verts(tex);
        for i in 1..poly.len() - 1 {
            for (x, y, u, v) in [poly[0], poly[i], poly[i + 1]] {
                let (px, py) = (x / gw * 2.0 - 1.0, 1.0 - y / gh * 2.0);
                verts.extend_from_slice(&[px, py, u, v]);
                verts.extend_from_slice(&color);
            }
        }
    }
    #[allow(clippy::too_many_arguments)] // immediate-mode GUI draw call
    fn tex_rect(
        &mut self,
        tex: &'static str,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        u0: f32,
        v0: f32,
        u1: f32,
        v1: f32,
        color: [f32; 4],
    ) {
        let (x, y, w, h, u0, v0, u1, v1) = match self.clip {
            Some((cx, cy, cw, ch)) if w > 0.0 && h > 0.0 => {
                let nx = x.max(cx);
                let ny = y.max(cy);
                let nw = (x + w).min(cx + cw) - nx;
                let nh = (y + h).min(cy + ch) - ny;
                if nw <= 0.0 || nh <= 0.0 {
                    return;
                }
                (
                    nx,
                    ny,
                    nw,
                    nh,
                    u0 + (u1 - u0) * (nx - x) / w,
                    v0 + (v1 - v0) * (ny - y) / h,
                    u0 + (u1 - u0) * (nx + nw - x) / w,
                    v0 + (v1 - v0) * (ny + nh - y) / h,
                )
            }
            _ => (x, y, w, h, u0, v0, u1, v1),
        };
        let (x0, y0) = self.ndc(x, y);
        let (x1, y1) = self.ndc(x + w, y + h);
        let verts = self.textured_verts(tex);
        for (px, py, u, v) in [
            (x0, y0, u0, v0),
            (x1, y0, u1, v0),
            (x1, y1, u1, v1),
            (x0, y0, u0, v0),
            (x1, y1, u1, v1),
            (x0, y1, u0, v1),
        ] {
            verts.extend_from_slice(&[px, py, u, v]);
            verts.extend_from_slice(&color);
        }
    }
    fn sprite(&mut self, tex: &'static str, x: f32, y: f32, w: f32, h: f32) {
        self.tex_rect(tex, x, y, w, h, 0.0, 0.0, 1.0, 1.0, [1.0; 4]);
    }
    fn sprite_tinted(
        &mut self,
        tex: &'static str,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        color: [f32; 4],
    ) {
        self.tex_rect(tex, x, y, w, h, 0.0, 0.0, 1.0, 1.0, color);
    }
    /// Generic nine-slice from the sprite .mcmeta borders.
    #[allow(clippy::too_many_arguments)]
    fn nine_slice(
        &mut self,
        tex: &'static str,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        sw: f32,
        sh: f32,
        bl: f32,
        bt: f32,
        br: f32,
        bb: f32,
    ) {
        self.nine_slice_tinted(tex, x, y, w, h, sw, sh, bl, bt, br, bb, [1.0; 4]);
    }
    #[allow(clippy::too_many_arguments)]
    fn nine_slice_tinted(
        &mut self,
        tex: &'static str,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        sw: f32,
        sh: f32,
        bl: f32,
        bt: f32,
        br: f32,
        bb: f32,
        color: [f32; 4],
    ) {
        let xs = [
            (x, bl, 0.0, bl / sw),
            (x + bl, w - bl - br, bl / sw, 1.0 - br / sw),
            (x + w - br, br, 1.0 - br / sw, 1.0),
        ];
        let ys = [
            (y, bt, 0.0, bt / sh),
            (y + bt, h - bt - bb, bt / sh, 1.0 - bb / sh),
            (y + h - bb, bb, 1.0 - bb / sh, 1.0),
        ];
        for (yy, hh, v0, v1) in ys {
            for (xx, ww, u0, u1) in xs {
                if ww > 0.0 && hh > 0.0 {
                    self.tex_rect(tex, xx, yy, ww, hh, u0, v0, u1, v1, color);
                }
            }
        }
    }
    /// Button nine-slice: border 3, disabled border 1.
    fn button_sprite(&mut self, button: &Button, x: f32, y: f32, w: f32, h: f32) {
        match button.kind {
            ButtonKind::Tab { .. } => {
                // tab.png.mcmeta: 130x24, border 2/2/2/0.
                self.nine_slice(button.sprite(), x, y, w, h, 130.0, 24.0, 2.0, 2.0, 2.0, 0.0)
            }
            ButtonKind::TextField => {
                self.nine_slice(button.sprite(), x, y, w, h, 200.0, 20.0, 1.0, 1.0, 1.0, 1.0)
            }
            ButtonKind::Normal | ButtonKind::IconOnly => {
                // LockIconButton sprites are full 20x20 icons.
                if button.icon.is_some_and(|i| i.contains("locked_button")) {
                    self.sprite_tinted(
                        button.icon.unwrap(),
                        x,
                        y,
                        w,
                        h,
                        if button.widget.active {
                            [1.0; 4]
                        } else {
                            [0.63, 0.63, 0.63, 1.0]
                        },
                    );
                    return;
                }
                let b = if button.widget.active { 3.0 } else { 1.0 };
                self.nine_slice(button.sprite(), x, y, w, h, 200.0, 20.0, b, b, b, b)
            }
            ButtonKind::Slider { fraction } => {
                // slider.png.mcmeta border 1; handle 8x20
                // border 2/2/2/3 (evidence_g2.py).
                self.nine_slice(button.sprite(), x, y, w, h, 200.0, 20.0, 1.0, 1.0, 1.0, 1.0);
                let handle_x = x + (fraction * (w - 8.0) as f64) as f32;
                // OG AbstractSliderButton handle sprite:
                // highlighted when hovered/focused/dragging
                // (pressed_button keeps hovered true while
                // the touch drags).
                let handle = if button.widget.hovered && button.widget.active {
                    "widget/slider_handle_highlighted"
                } else {
                    "widget/slider_handle"
                };
                self.nine_slice(handle, handle_x, y, 8.0, h, 8.0, 20.0, 2.0, 2.0, 2.0, 3.0);
            }
            ButtonKind::Checkbox { .. } => {
                self.sprite_tinted(
                    button.sprite(),
                    x,
                    y,
                    20.0,
                    20.0,
                    if button.widget.active {
                        [1.0; 4]
                    } else {
                        [0.63, 0.63, 0.63, 1.0]
                    },
                );
            }
        }
    }
    #[allow(clippy::too_many_arguments)] // immediate-mode GUI draw call
    fn text(
        &mut self,
        assets: &GuiAssets,
        text: &str,
        x: f32,
        y: f32,
        scale: f32,
        color: [f32; 4],
        shadow: bool,
    ) {
        if shadow {
            self.text_inner(
                assets,
                text,
                x + scale,
                y + scale,
                scale,
                [0.0, 0.0, 0.0, color[3] * 0.75],
            );
        }
        self.text_inner(assets, text, x, y, scale, color);
    }
    fn text_inner(
        &mut self,
        assets: &GuiAssets,
        text: &str,
        x: f32,
        y: f32,
        scale: f32,
        color: [f32; 4],
    ) {
        let mut cx = x;
        for ch in text.chars() {
            if ch != ' ' {
                if let Some((col, row)) = assets.font.cell(ch) {
                    // Cell 8x8 in the 128x128 sheet; glyph drawn
                    // at ascent offset: top = y + (8-7) approx OG.
                    let u0 = col as f32 / 16.0;
                    let v0 = row as f32 / 16.0;
                    self.tex_rect(
                        "font",
                        cx,
                        y,
                        8.0 * scale,
                        8.0 * scale,
                        u0,
                        v0,
                        u0 + 1.0 / 16.0,
                        v0 + 1.0 / 16.0,
                        color,
                    );
                }
            }
            cx += assets.font.advance(ch) as f32 * scale;
        }
    }
    fn text_centered(
        &mut self,
        assets: &GuiAssets,
        text: &str,
        cx: f32,
        y: f32,
        scale: f32,
        color: [f32; 4],
    ) {
        let w = assets.font.width(text) as f32 * scale;
        self.text(assets, text, cx - w / 2.0, y, scale, color, true);
    }
    /// Centred text clipped to a rect (OG scrolling
    /// string over contents; scroll animation deferred,
    /// stated in KNOWN_DIFFERENCES).
    fn text_centered_clipped(
        &mut self,
        assets: &GuiAssets,
        text: &str,
        cx: f32,
        y: f32,
        color: [f32; 4],
        clip: (f32, f32, f32, f32),
    ) {
        let effective = match self.clip {
            Some((ox, oy, ow, oh)) => {
                let nx = clip.0.max(ox);
                let ny = clip.1.max(oy);
                (
                    nx,
                    ny,
                    (clip.0 + clip.2).min(ox + ow) - nx,
                    (clip.1 + clip.3).min(oy + oh) - ny,
                )
            }
            None => clip,
        };
        if effective.2 <= 0.0 || effective.3 <= 0.0 {
            return;
        }
        let saved = self.clip.replace(effective);
        self.text_centered(assets, text, cx, y, 1.0, color);
        self.clip = saved;
    }
    /// Item icon via the shared GuiGraphicsExtractor
    /// render state (display.gui isometric block faces /
    /// flat sprite), same for hotbar/inventory/creative and
    /// host dumps. Nearest sampling (GUI textures upload
    /// GL_NEAREST).
    fn item_icon(&mut self, item_id: i32, x: f32, y: f32, size: f32) {
        for face in crate::net::minecraft::client::gui::gui_graphics_extractor::item_icon_faces(
            item_id, x, y, size,
        ) {
            self.tex_quad_tinted(face.texture, face.corners, face.color);
        }
    }
    /// OG SplashRenderer: translate(gw/2+123, 69),
    /// rotate(-PI/9), scale(splash_scale), text at
    /// (-width/2, -8), yellow with shadow.
    fn splash_text(&mut self, assets: &GuiAssets, text: &str, gw: f32, time_ms: u64) {
        let width = assets.font.width(text);
        let scale = crate::platform::gui_assets::splash_scale(width, time_ms);
        let angle = -std::f32::consts::PI / 9.0;
        let (sin, cos) = angle.sin_cos();
        let (ox, oy) = (gw / 2.0 + 123.0, 69.0);
        for (shadow_dx, shadow_dy, color) in [
            (1.0, 1.0, [0.0, 0.0, 0.0, 0.75]),
            (0.0, 0.0, [1.0, 1.0, 0.0, 1.0]),
        ] {
            let mut cx = -width as f32 / 2.0 + shadow_dx;
            for ch in text.chars() {
                if ch != ' ' {
                    if let Some((col, row)) = assets.font.cell(ch) {
                        let (u0, v0) = (col as f32 / 16.0, row as f32 / 16.0);
                        let mut corners = [(0.0, 0.0, 0.0, 0.0); 4];
                        for (i, (lx, ly, u, v)) in [
                            (cx, -8.0 + shadow_dy, u0, v0),
                            (cx + 8.0, -8.0 + shadow_dy, u0 + 1.0 / 16.0, v0),
                            (cx + 8.0, shadow_dy, u0 + 1.0 / 16.0, v0 + 1.0 / 16.0),
                            (cx, shadow_dy, u0, v0 + 1.0 / 16.0),
                        ]
                        .into_iter()
                        .enumerate()
                        {
                            corners[i] = (
                                ox + (lx * cos - ly * sin) * scale,
                                oy + (lx * sin + ly * cos) * scale,
                                u,
                                v,
                            );
                        }
                        self.tex_quad_tinted("font", corners, color);
                    }
                }
                cx += assets.font.advance(ch) as f32;
            }
        }
    }
    /// Own 5x7 monospace fallback text (G6 bootstrap,
    /// before any OG font exists on device). Atlas cells
    /// 8x8 in 128x48; glyph offset 1px inside the cell,
    /// advance 6 gui units at scale 1.
    fn tiny_text(&mut self, text: &str, x: f32, y: f32, scale: f32, color: [f32; 4], shadow: bool) {
        if shadow {
            self.tiny_text(
                text,
                x + scale,
                y + scale,
                scale,
                [0.0, 0.0, 0.0, color[3] * 0.75],
                false,
            );
        }
        let mut cx = x;
        for ch in text.chars() {
            if ch != ' ' {
                let (col, row) = download::tiny_cell(ch);
                self.tex_rect(
                    "tinyfont",
                    cx - scale,
                    y,
                    8.0 * scale,
                    8.0 * scale,
                    col as f32 * 8.0 / 128.0,
                    row as f32 * 8.0 / 48.0,
                    (col as f32 + 1.0) * 8.0 / 128.0,
                    (row as f32 + 1.0) * 8.0 / 48.0,
                    color,
                );
            }
            cx += download::CHAR_W * scale;
        }
    }
    fn button(&mut self, assets: &GuiAssets, button: &Button) {
        let w = &button.widget;
        let (x, y, width, height) = (w.x as f32, w.y as f32, w.width as f32, w.height as f32);
        self.button_sprite(button, x, y, width, height);
        let grey = [0.63, 0.63, 0.63, 1.0];
        let color = if w.active { [1.0, 1.0, 1.0, 1.0] } else { grey };
        match button.kind {
            ButtonKind::IconOnly => {
                if let Some(icon) = button.icon {
                    let size = button.icon_size as f32;
                    let (ix, iy) =
                        crate::net::minecraft::client::gui::components::sprite_icon_button::centered_icon_pos(
                            w.x, w.y, w.width, w.height, button.icon_size,
                        );
                    self.sprite_tinted(icon, ix as f32, iy as f32, size, size, color);
                }
            }
            ButtonKind::TextField => {
                if button.label.is_empty() {
                    if let Some(hint) = button.hint_key {
                        let text = truncate(assets, &assets.text(hint), w.width - 8);
                        self.text(assets, &text, x + 4.0, y + 6.0, 1.0, grey, true);
                    }
                } else {
                    let text = truncate(assets, &button.label, w.width - 8);
                    self.text(assets, &text, x + 4.0, y + 6.0, 1.0, [1.0; 4], true);
                }
            }
            ButtonKind::Tab { selected } => {
                if selected {
                    // OG MenuTabButton: selected tab draws
                    // menu_background inside (x+2, y+2) to
                    // (right-2, bottom) over the transparent
                    // tab_selected centre; without it the
                    // selected tab renders black.
                    self.tex_rect(
                        "menu_background",
                        x + 2.0,
                        y + 2.0,
                        width - 4.0,
                        height - 2.0,
                        0.0,
                        0.0,
                        (width - 4.0) / 32.0,
                        (height - 2.0) / 32.0,
                        [1.0; 4],
                    );
                }
                let label = assets.text(&button.label);
                // MenuTabButton label top offset 0 selected /
                // 3 unselected; underline when selected.
                // OG extractLabel: scrolling string centred
                // in (x+1 .. x+width-1), clipped, not
                // hard-truncated.
                let top = y + if selected { 0.0 } else { 3.0 };
                self.text_centered_clipped(
                    assets,
                    &label,
                    x + width / 2.0,
                    top + (height - 8.0) / 2.0,
                    color,
                    (x + 1.0, y, width - 2.0, height),
                );
                if selected {
                    let underline_w = (assets.font.width(&label) as f32).min(width - 4.0);
                    self.rect(
                        x + (width - underline_w) / 2.0,
                        y + height - 2.0,
                        underline_w,
                        1.0,
                        color,
                    );
                }
            }
            ButtonKind::Normal | ButtonKind::Slider { .. } => {
                let mut label = resolve_button_label(assets, button);
                if let Some(value_key) = button.value_key {
                    label = format!("{label}: {}", assets.text(value_key));
                }
                // OG AbstractButton.extractDefaultLabel:
                // extractScrollingStringOverContents
                // (margin 2) — centred, clipped to
                // (x+2 .. x+width-2), scrolling on
                // hover/focus in OG; hard truncation cut
                // slider captions mid-word on device.
                self.text_centered_clipped(
                    assets,
                    &label,
                    x + width / 2.0,
                    y + (height - 8.0) / 2.0,
                    color,
                    (x + 2.0, y, width - 4.0, height),
                );
            }
            ButtonKind::Checkbox { .. } => {
                let label = resolve_button_label(assets, button);
                let label = truncate(assets, &label, w.width - 24);
                self.text(assets, &label, x + 24.0, y + 6.0, 1.0, color, true);
            }
        }
    }
}

/// Resolve a button label: lang caption + OptionInstance
/// value formatting (options.generic_value / percent /
/// pixel templates), literal key.* mouse names via lang.
fn resolve_button_label(assets: &GuiAssets, button: &Button) -> String {
    let caption = if button.label_is_key || button.label.starts_with("key.") {
        assets.text(&button.label)
    } else {
        button.label.clone()
    };
    match &button.opt_label {
        None => caption,
        Some(OptLabel::GenericKey(key)) => {
            assets.text_format("options.generic_value", &[&caption, &assets.text(key)])
        }
        Some(OptLabel::GenericLiteral(value)) => {
            let value = resolve_template(assets, value);
            assets.text_format("options.generic_value", &[&caption, &value])
        }
        Some(OptLabel::Percent(pct)) => {
            assets.text_format("options.percent_value", &[&caption, &pct.to_string()])
        }
        Some(OptLabel::Pixel(px)) => {
            assets.text_format("options.pixel_value", &[&caption, &px.to_string()])
        }
        Some(OptLabel::CaptionKey(key)) => assets.text(key),
        Some(OptLabel::CaptionLiteral(text)) => resolve_template(assets, text),
    }
}

/// "\u{1}<lang-key>\u{2}<arg>" template from options.rs.
fn resolve_template(assets: &GuiAssets, text: &str) -> String {
    if let Some(rest) = text.strip_prefix('\u{1}') {
        if let Some((key, arg)) = rest.split_once('\u{2}') {
            return assets.text_format(key, &[arg]);
        }
    }
    text.to_string()
}

/// Truncate to a gui-unit width (StringWidget maxWidth
/// subset; no ellipsis in OG list entries).
fn truncate(assets: &GuiAssets, text: &str, max_width: i32) -> String {
    if assets.font.width(text) <= max_width {
        return text.to_string();
    }
    let mut out = String::new();
    for ch in text.chars() {
        let mut candidate = out.clone();
        candidate.push(ch);
        if assets.font.width(&candidate) > max_width {
            break;
        }
        out = candidate;
    }
    out
}

impl GuiRenderer {
    pub fn upload(assets: &GuiAssets, generation: u64) -> Result<Self, String> {
        let mut textures = HashMap::new();
        for tex in &assets.textures {
            // Tiled backgrounds/separators/dirt need REPEAT;
            // CLAMP stretched edge pixels into stripes.
            let repeat =
                crate::net::minecraft::client::gui::screens::screen::texture_tiles(tex.name);
            textures.insert(tex.name, upload_texture(tex, false, repeat));
        }
        let font_tex = upload_texture(
            &GuiTexture {
                name: "font",
                width: assets.font_width,
                height: assets.font_height,
                rgba: assets.font_rgba.clone(),
            },
            false,
            false,
        );
        let mut panorama_tex = [None; 6];
        if let Some(faces) = &assets.panorama {
            for (i, face) in faces.iter().enumerate().take(6) {
                panorama_tex[i] = Some(upload_texture(face, true, false));
            }
        }
        Ok(Self {
            tex_program: program(VERT_TEX, FRAG_TEX)?,
            col_program: program(VERT_COL, FRAG_COL)?,
            textures,
            font_tex,
            panorama_tex,
            world_icons: std::cell::RefCell::new(HashMap::new()),
            generation,
        })
    }
    pub fn generation(&self) -> u64 {
        self.generation
    }

    fn flush(&self, batch: Batch) {
        flush_batch(
            batch,
            self.tex_program,
            self.col_program,
            &|name| match name {
                "font" => Some(self.font_tex),
                "panorama_0" => self.panorama_tex[0],
                "panorama_1" => self.panorama_tex[1],
                "panorama_2" => self.panorama_tex[2],
                "panorama_3" => self.panorama_tex[3],
                "panorama_4" => self.panorama_tex[4],
                "panorama_5" => self.panorama_tex[5],
                other => self
                    .textures
                    .get(other)
                    .copied()
                    .or_else(|| self.world_icons.borrow().get(other).map(|e| e.2)),
            },
        );
    }
}

/// Shared batch flush (GUI + G6 bootstrap renderer):
/// segments in painter (submission) order.
fn flush_batch(
    batch: Batch,
    tex_program: c_uint,
    col_program: c_uint,
    resolve: &dyn Fn(&str) -> Option<c_uint>,
) {
    unsafe {
        glDisable(GL_DEPTH_TEST);
        glDisable(GL_CULL_FACE);
        glEnable(GL_BLEND);
        glBlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA);
        for segment in &batch.segments {
            let (name, verts, stride, textured) = match segment {
                Segment::Colored(v) => (None, v, 24, false),
                Segment::Textured(n, v) => (Some(*n), v, 32, true),
                Segment::Dynamic(n, v) => (Some(n.as_str()), v, 32, true),
            };
            if verts.is_empty() {
                continue;
            }
            if textured {
                let Some(tex) = name.and_then(resolve) else {
                    continue;
                };
                glUseProgram(tex_program);
                let loc = glGetUniformLocation(tex_program, c"u_tex".as_ptr());
                glUniform1i(loc, 0);
                glActiveTexture(GL_TEXTURE0);
                glBindTexture(GL_TEXTURE_2D, tex);
            } else {
                glUseProgram(col_program);
            }
            let mut vao: c_uint = 0;
            let mut vbo: c_uint = 0;
            glGenVertexArrays(1, &mut vao);
            glGenBuffers(1, &mut vbo);
            glBindVertexArray(vao);
            glBindBuffer(GL_ARRAY_BUFFER, vbo);
            glBufferData(
                GL_ARRAY_BUFFER,
                (verts.len() * 4) as isize,
                verts.as_ptr() as *const c_void,
                GL_DYNAMIC_DRAW,
            );
            glVertexAttribPointer(0, 2, GL_FLOAT, 0, stride, std::ptr::null());
            glEnableVertexAttribArray(0);
            if textured {
                glVertexAttribPointer(1, 2, GL_FLOAT, 0, stride, 8 as *const c_void);
                glEnableVertexAttribArray(1);
                glVertexAttribPointer(2, 4, GL_FLOAT, 0, stride, 16 as *const c_void);
                glEnableVertexAttribArray(2);
                glDrawArrays(GL_TRIANGLES, 0, (verts.len() / 8) as c_int);
            } else {
                glVertexAttribPointer(1, 4, GL_FLOAT, 0, stride, 8 as *const c_void);
                glEnableVertexAttribArray(1);
                glDrawArrays(GL_TRIANGLES, 0, (verts.len() / 6) as c_int);
            }
            glDeleteBuffers(1, &vbo);
            glDeleteVertexArrays(1, &vao);
        }
        glDisable(GL_BLEND);
        glEnable(GL_DEPTH_TEST);
    }
}

impl GuiRenderer {
    fn menu_background(&self, batch: &mut Batch, in_world: bool, time_ms: u64) {
        let (w, h) = (batch.gui_w, batch.gui_h);
        // OG Screen.extractBackground: level == null ->
        // extractPanorama + extractBlurredBackground +
        // extractMenuBackground (menu_background alpha-64
        // tile over the panorama). Blur has no GLES
        // pipeline here (stated substitute: no blur, the
        // alpha-64 tile is exact). Dirt is only the
        // fallback when panorama faces were not
        // downloaded; it previously covered every menu
        // (Create World / options / select looked like a
        // dirt wall with black tabs).
        if !in_world && self.panorama_tex.iter().all(|t| t.is_some()) {
            draw_panorama_cube(batch, w, h, time_ms);
            batch.sprite("panorama_overlay", 0.0, 0.0, w, h);
            self.menu_background_rect(batch, 0.0, 0.0, w, h, false, false);
        } else {
            self.menu_background_rect(batch, 0.0, 0.0, w, h, in_world, !in_world);
        }
    }

    /// OG Screen.extractMenuBackgroundTexture: menu_background
    /// (16x16 black alpha-64) tiled every 32 gui units over
    /// the panorama; McRust's stated substitute when panorama
    /// faces are unavailable is dirt tiled 32 darkened 0.55
    /// under that overlay. Both textures upload REPEAT
    /// (screen::texture_tiles) — CLAMP stretched the dirt
    /// edge pixels into stripes at the screen edges.
    #[allow(clippy::too_many_arguments)]
    fn menu_background_rect(
        &self,
        batch: &mut Batch,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        in_world: bool,
        with_dirt: bool,
    ) {
        use crate::net::minecraft::client::gui::screens::screen;
        let tex = if in_world {
            "inworld_menu_background"
        } else {
            "menu_background"
        };
        let (u1, v1) = screen::tile_uv(w, h, screen::MENU_BACKGROUND_TILE as f32);
        if with_dirt {
            batch.tex_rect(
                "block/dirt",
                x,
                y,
                w,
                h,
                0.0,
                0.0,
                u1,
                v1,
                [0.55, 0.55, 0.55, 1.0],
            );
        }
        batch.tex_rect(tex, x, y, w, h, 0.0, 0.0, u1, v1, [1.0; 4]);
    }

    /// FaviconTexture subset: load/cache a world's icon.png
    /// (exactly 64x64 per OG, else missing-icon fallback).
    /// Returns the dynamic texture key when usable.
    fn world_icon_key(
        &self,
        world: &crate::net::minecraft::world::level::storage::level_summary::LevelSummary,
    ) -> Option<String> {
        use crate::net::minecraft::client::gui::screens::favicon_texture;
        if !world.has_icon {
            return None;
        }
        let path = world.path.join("icon.png");
        let meta = std::fs::metadata(&path).ok()?;
        let mtime = meta.modified().ok()?;
        let key = path.to_string_lossy().into_owned();
        if let Some((len, cached_mtime, _)) = self.world_icons.borrow().get(&key) {
            if *len == meta.len() && *cached_mtime == mtime {
                return Some(key);
            }
        }
        let bytes = std::fs::read(&path).ok()?;
        let img = crate::platform::png::decode_png(&bytes).ok()?;
        if !favicon_texture::is_valid_icon_size(img.width, img.height) {
            return None;
        }
        let tex = upload_texture(
            &GuiTexture {
                name: "world_icon",
                width: img.width,
                height: img.height,
                rgba: img.rgba,
            },
            true,
            false,
        );
        let mut cache = self.world_icons.borrow_mut();
        if let Some((_, _, old)) = cache.insert(key.clone(), (meta.len(), mtime, tex)) {
            unsafe { glDeleteTextures(1, &old) };
        }
        Some(key)
    }

    /// Full menu screen draw (title/select/create/options/
    /// generating/loading). Pause/options-over-world use
    /// draw_pause_overlay after the world draw.
    #[allow(clippy::too_many_arguments)] // immediate-mode GUI draw call
    pub fn draw_menu(
        &self,
        menu: &MenuState,
        assets: &GuiAssets,
        pixel_w: i32,
        pixel_h: i32,
        time_ms: u64,
        gen: &ProgressLog,
    ) {
        let scale = gui_scale_factor(pixel_w, pixel_h, menu.options.gui_scale);
        let mut batch = Batch::new(pixel_w, pixel_h, scale);
        let (gw, gh) = (batch.gui_w, batch.gui_h);
        unsafe {
            glViewport(0, 0, pixel_w, pixel_h);
            glClearColor(0.0, 0.0, 0.0, 1.0);
            glClear(GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT);
        }
        match menu.screen {
            AppScreen::Title => {
                if self.panorama_tex.iter().all(|t| t.is_some()) {
                    // OG CubeMap panorama (traced 26.4.1):
                    // FOV 85, spin 0.1 deg/tick * panoramaSpeed
                    // (default 1) = 2 deg/s, rotY = -spin,
                    // panorama_overlay blit over the cube.
                    // Dirt only when faces unavailable (below).
                    draw_panorama_cube(&mut batch, gw, gh, time_ms);
                    batch.sprite("panorama_overlay", 0.0, 0.0, gw, gh);
                } else {
                    self.menu_background(&mut batch, false, time_ms);
                }
                // OG LogoRenderer (Jayson: Minecraft title
                // text for now, MC RUST logo unused): logo
                // 256x44 at (gw/2-128, 30) + edition 128x14
                // at (gw/2-64, 67), runtime-extracted JAR
                // textures; splash slants relative to it
                // (gw/2+123, 69, -PI/9) as OG SplashRenderer.
                {
                    use crate::net::minecraft::client::gui::components::logo_renderer;
                    let (lx, ly, lw, lh, lu, lv) = logo_renderer::logo_rect(gw as i32);
                    batch.tex_rect(
                        logo_renderer::MINECRAFT_LOGO,
                        lx as f32,
                        ly as f32,
                        lw as f32,
                        lh as f32,
                        0.0,
                        0.0,
                        lu,
                        lv,
                        [1.0; 4],
                    );
                    let (ex, ey, ew, eh, eu, ev) = logo_renderer::edition_rect(gw as i32);
                    batch.tex_rect(
                        logo_renderer::MINECRAFT_EDITION,
                        ex as f32,
                        ey as f32,
                        ew as f32,
                        eh as f32,
                        0.0,
                        0.0,
                        eu,
                        ev,
                        [1.0; 4],
                    );
                }
                if !assets.splashes.is_empty() {
                    let splash = &assets.splashes[menu.splash_index % assets.splashes.len()];
                    batch.splash_text(assets, splash, gw, time_ms);
                }
                for b in menu.buttons(gw as i32, gh as i32) {
                    batch.button(assets, &b);
                }
                batch.text(
                    assets,
                    concat!("McRust ", env!("CARGO_PKG_VERSION")),
                    2.0,
                    gh - 10.0,
                    1.0,
                    [1.0; 4],
                    true,
                );
                let credits = assets.text("title.credits");
                let cw = assets.font.width(&credits) as f32;
                batch.text(
                    assets,
                    &credits,
                    gw - cw - 2.0,
                    gh - 10.0,
                    1.0,
                    [1.0; 4],
                    true,
                );
            }
            AppScreen::SelectWorld => {
                use crate::net::minecraft::client::gui::components::abstract_selection_list as asl;
                use crate::net::minecraft::client::gui::screens::worldselection::{
                    select_world_screen, world_selection_list,
                };
                use crate::net::minecraft::world::level::storage::level_summary::InfoSegment;
                self.menu_background(&mut batch, false, time_ms);
                batch.text_centered(
                    assets,
                    &assets.text("selectWorld.title"),
                    gw / 2.0,
                    select_world_screen::title_y() as f32,
                    1.0,
                    [1.0; 4],
                );
                let (lx, ly, lw, lh) = world_selection_list::list_rect(gw as i32, gh as i32);
                // OG AbstractSelectionList.extractListBackground
                // (level == null -> MENU_LIST_BACKGROUND):
                // blit(x, y, u=getRight(), v=getBottom()+
                // scrollAmount, width, height, 32, 32) — the
                // UV origin is the list's right/bottom, not
                // 0/scroll (I4 background audit; texture is a
                // uniform alpha tile so this is exactness, not
                // a visual change). Separators below are OG
                // extractListSeparators(left=0, top=49,
                // bottom=height-60, width, 2, inWorld=false):
                // header at top-2, footer at bottom.
                batch.tex_rect(
                    "menu_list_background",
                    lx as f32,
                    ly as f32,
                    lw as f32,
                    lh as f32,
                    (lx + lw) as f32 / 32.0,
                    (ly + lh) as f32 / 32.0 + menu.list_scroll as f32 / 32.0,
                    (lx + lw + lw) as f32 / 32.0,
                    (ly + lh + lh) as f32 / 32.0 + menu.list_scroll as f32 / 32.0,
                    [1.0; 4],
                );
                let indices = menu.filtered_world_indices();
                let grey = [0.5, 0.5, 0.5, 1.0]; // -8355712
                batch.clip = Some((lx as f32, ly as f32, lw as f32, lh as f32));
                for (position, &index) in indices.iter().enumerate() {
                    let world = &menu.saved_worlds[index];
                    let (ex, ey, ew, eh) = world_selection_list::entry_rect(
                        gw as i32,
                        gh as i32,
                        menu.list_scroll,
                        position,
                    );
                    if ey + eh < ly || ey > ly + lh {
                        continue;
                    }
                    let selected =
                        menu.selected_world_id.as_deref() == Some(world.level_id.as_str());
                    if selected {
                        // extractSelection: white outline, black fill.
                        batch.rect(ex as f32, ey as f32, ew as f32, eh as f32, [1.0; 4]);
                        batch.rect(
                            (ex + 1) as f32,
                            (ey + 1) as f32,
                            (ew - 2) as f32,
                            (eh - 2) as f32,
                            [0.0, 0.0, 0.0, 1.0],
                        );
                    }
                    let content_x = ex + 2;
                    let content_y = ey + 2;
                    // OG FaviconTexture: icon.png 32x32 when
                    // present/valid, unknown_server fallback.
                    match self.world_icon_key(world) {
                        Some(key) => batch.dynamic_sprite(
                            &key,
                            content_x as f32,
                            content_y as f32,
                            32.0,
                            32.0,
                        ),
                        None => batch.sprite(
                            world_selection_list::UNKNOWN_ICON,
                            content_x as f32,
                            content_y as f32,
                            32.0,
                            32.0,
                        ),
                    }
                    if selected {
                        batch.rect(
                            content_x as f32,
                            content_y as f32,
                            32.0,
                            32.0,
                            [0.0, 0.0, 0.0, 0.5],
                        );
                        batch.sprite(
                            if world.corrupted {
                                world_selection_list::ERROR_HIGHLIGHTED_SPRITE
                            } else {
                                world_selection_list::JOIN_HIGHLIGHTED_SPRITE
                            },
                            content_x as f32,
                            content_y as f32,
                            32.0,
                            32.0,
                        );
                    }
                    let text_x = content_x + 35;
                    let max_text = world_selection_list::ROW_WIDTH - 35 - 2;
                    let name = truncate(assets, &world.level_name, max_text);
                    batch.text(
                        assets,
                        &name,
                        text_x as f32,
                        (content_y + 1) as f32,
                        1.0,
                        if world.corrupted {
                            [1.0, 0.45, 0.45, 1.0]
                        } else {
                            [1.0; 4]
                        },
                        true,
                    );
                    let id_and_date = if world.last_played != -1 {
                        format!(
                            "{} ({})",
                            world.level_id,
                            format_last_played(world.last_played)
                        )
                    } else {
                        world.level_id.clone()
                    };
                    batch.text(
                        assets,
                        &truncate(assets, &id_and_date, max_text),
                        text_x as f32,
                        (content_y + 12) as f32,
                        1.0,
                        grey,
                        true,
                    );
                    let mut info = String::new();
                    for segment in world.info_segments() {
                        match segment {
                            InfoSegment::Key(key) => info.push_str(&assets.text(key)),
                            InfoSegment::Literal(text) => info.push_str(&text),
                        }
                    }
                    batch.text(
                        assets,
                        &truncate(assets, &info, max_text),
                        text_x as f32,
                        (content_y + 21) as f32,
                        1.0,
                        if world.hardcore {
                            [1.0, 0.35, 0.35, 1.0]
                        } else {
                            grey
                        },
                        true,
                    );
                }
                batch.clip = None;
                // List separators (header/footer, 2px).
                batch.tex_rect(
                    "header_separator",
                    0.0,
                    ly as f32 - 2.0,
                    gw,
                    2.0,
                    0.0,
                    0.0,
                    gw / 32.0,
                    1.0,
                    [1.0; 4],
                );
                batch.tex_rect(
                    "footer_separator",
                    0.0,
                    (ly + lh) as f32,
                    gw,
                    2.0,
                    0.0,
                    0.0,
                    gw / 32.0,
                    1.0,
                    [1.0; 4],
                );
                // Scrollbar when scrollable (AbstractScrollArea).
                let max_scroll = world_selection_list::max_scroll(indices.len(), gh as i32);
                if max_scroll > 0 {
                    let bar_x = asl::scroll_bar_x(
                        world_selection_list::row_left(gw as i32) + world_selection_list::ROW_WIDTH,
                    );
                    batch.sprite(
                        asl::SCROLLER_BACKGROUND_SPRITE,
                        bar_x as f32,
                        ly as f32,
                        6.0,
                        lh as f32,
                    );
                    let content =
                        asl::content_height(indices.len(), world_selection_list::ENTRY_HEIGHT);
                    let scroller_h = asl::scroller_height(lh, content);
                    let scroller_y = asl::scroll_bar_y(ly, lh, menu.list_scroll, max_scroll);
                    batch.sprite(
                        asl::SCROLLER_SPRITE,
                        bar_x as f32,
                        scroller_y as f32,
                        6.0,
                        scroller_h as f32,
                    );
                }
                for b in menu.buttons(gw as i32, gh as i32) {
                    batch.button(assets, &b);
                }
                if status_is_error(&menu.status) {
                    batch.text_centered(
                        assets,
                        &menu.status,
                        gw / 2.0,
                        (ly + lh - 12) as f32,
                        1.0,
                        [1.0, 0.85, 0.4, 1.0],
                    );
                }
            }
            AppScreen::CreateWorld => {
                use crate::net::minecraft::client::gui::screens::worldselection::create_world_screen;
                // OG CreateWorldScreen.extractMenuBackground:
                // tab_header_background (16px tile) over the
                // header height (24), menu_background below;
                // Screen.extractBackground puts the panorama
                // (+blur, deferred) under both. MenuTabBar
                // draws header_separator segments left/right
                // of the tab row at y = 24-2.
                if self.panorama_tex.iter().all(|t| t.is_some()) {
                    draw_panorama_cube(&mut batch, gw, gh, time_ms);
                    batch.sprite("panorama_overlay", 0.0, 0.0, gw, gh);
                } else {
                    self.menu_background_rect(&mut batch, 0.0, 0.0, gw, gh, false, true);
                }
                batch.tex_rect(
                    "tab_header_background",
                    0.0,
                    0.0,
                    gw,
                    24.0,
                    0.0,
                    0.0,
                    gw / 16.0,
                    24.0 / 16.0,
                    [1.0; 4],
                );
                // OG extractMenuBackground(graphics, 0,
                // headerHeight, width, this.height) — height
                // param is the FULL screen height (blit runs
                // past the bottom edge and clips), not
                // height-headerHeight (I4 background audit).
                self.menu_background_rect(&mut batch, 0.0, 24.0, gw, gh, false, false);
                {
                    use crate::net::minecraft::client::gui::components::tabs::menu_tab_bar;
                    let (tab_x, tab_w) = menu_tab_bar::tab_geometry(gw as i32, 3);
                    let after_last = tab_x + tab_w * 3;
                    batch.tex_rect(
                        "header_separator",
                        0.0,
                        22.0,
                        tab_x as f32,
                        2.0,
                        0.0,
                        0.0,
                        tab_x as f32 / 32.0,
                        1.0,
                        [1.0; 4],
                    );
                    // OG MenuTabBar second separator blit
                    // width is this.width (runs past the right
                    // edge and clips), not width-afterLastTab.
                    batch.tex_rect(
                        "header_separator",
                        after_last as f32,
                        22.0,
                        gw,
                        2.0,
                        0.0,
                        0.0,
                        gw / 32.0,
                        1.0,
                        [1.0; 4],
                    );
                }
                batch.tex_rect(
                    "footer_separator",
                    0.0,
                    gh - 33.0 - 2.0,
                    gw,
                    2.0,
                    0.0,
                    0.0,
                    gw / 32.0,
                    1.0,
                    [1.0; 4],
                );
                for (key, lx, ly) in
                    create_world_screen::labels(gw as i32, gh as i32, menu.create_tab)
                {
                    // Switch labels grey: switches are
                    // present-but-disabled in G1.
                    let color = if key.starts_with("selectWorld.mapFeatures")
                        || key.starts_with("selectWorld.bonusItems")
                    {
                        [0.63, 0.63, 0.63, 1.0]
                    } else {
                        [1.0; 4]
                    };
                    batch.text(
                        assets,
                        &assets.text(key),
                        lx as f32,
                        ly as f32,
                        1.0,
                        color,
                        true,
                    );
                }
                for b in menu.buttons(gw as i32, gh as i32) {
                    batch.button(assets, &b);
                }
                if status_is_error(&menu.status) {
                    batch.text_centered(
                        assets,
                        &menu.status,
                        gw / 2.0,
                        gh - 48.0,
                        1.0,
                        [1.0, 0.85, 0.4, 1.0],
                    );
                }
            }
            AppScreen::EditWorld => {
                use crate::net::minecraft::client::gui::screens::worldselection::edit_world_screen;
                self.menu_background(&mut batch, false, time_ms);
                batch.text_centered(
                    assets,
                    &assets.text(edit_world_screen::TITLE_KEY),
                    gw / 2.0,
                    edit_world_screen::TITLE_Y as f32,
                    1.0,
                    [1.0; 4],
                );
                let (label_y, buttons) =
                    edit_world_screen::buttons(gw as i32, gh as i32, &menu.edit_world_name, false);
                batch.text(
                    assets,
                    &assets.text(edit_world_screen::NAME_LABEL_KEY),
                    gw / 2.0 - 100.0,
                    label_y as f32,
                    1.0,
                    [0.63, 0.63, 0.63, 1.0],
                    true,
                );
                for b in &buttons {
                    batch.button(assets, b);
                }
                if status_is_error(&menu.status) {
                    batch.text_centered(
                        assets,
                        &menu.status,
                        gw / 2.0,
                        gh - 16.0,
                        1.0,
                        [1.0, 0.85, 0.4, 1.0],
                    );
                }
            }
            AppScreen::ConfirmDelete => {
                use crate::net::minecraft::client::gui::screens::confirm_screen;
                self.menu_background(&mut batch, false, time_ms);
                let name = menu
                    .delete_world
                    .as_ref()
                    .map(|w| w.level_name.clone())
                    .unwrap_or_default();
                let message = assets.text_format("selectWorld.deleteWarning", &[&name]);
                let lines = wrap_lines(assets, &message, gw as i32 - 50);
                let (title_y, message_y, buttons) = confirm_screen::layout(
                    gw as i32,
                    gh as i32,
                    lines.len(),
                    "selectWorld.deleteButton",
                    "gui.cancel",
                );
                batch.text_centered(
                    assets,
                    &assets.text("selectWorld.deleteQuestion"),
                    gw / 2.0,
                    title_y as f32,
                    1.0,
                    [1.0; 4],
                );
                for (index, line) in lines.iter().enumerate() {
                    batch.text_centered(
                        assets,
                        line,
                        gw / 2.0,
                        (message_y + index as i32 * 9) as f32,
                        1.0,
                        [0.75, 0.75, 0.75, 1.0],
                    );
                }
                for b in &buttons {
                    batch.button(assets, b);
                }
            }
            s if s.is_options_screen() => {
                self.menu_background(&mut batch, false, time_ms);
                self.draw_options(&mut batch, menu, assets, gw, gh, false);
            }
            AppScreen::Generating | AppScreen::Loading => {
                // OG LevelLoadingScreen: menu background,
                // chunk-status grid, "Loading terrain...",
                // 200x2 green progress bar. Terminal log is
                // download-screen only (draw_download).
                use crate::net::minecraft::client::gui::screens::level_loading_screen as lls;
                if self.panorama_tex.iter().all(|t| t.is_some()) {
                    draw_panorama_cube(&mut batch, gw, gh, time_ms);
                    batch.sprite("panorama_overlay", 0.0, 0.0, gw, gh);
                    self.menu_background_rect(&mut batch, 0.0, 0.0, gw, gh, false, false);
                } else {
                    self.menu_background(&mut batch, false, time_ms);
                }
                let stage = lls::parse_gen_stage(gen.last_status());
                let lay = lls::layout(gw as i32, gh as i32, stage, gen.bar_fraction());
                for cell in &lay.cells {
                    let rgb = cell.status.color_rgb();
                    batch.rect(
                        cell.x as f32,
                        cell.y as f32,
                        lls::CELL_SIZE as f32,
                        lls::CELL_SIZE as f32,
                        [
                            ((rgb >> 16) & 0xff) as f32 / 255.0,
                            ((rgb >> 8) & 0xff) as f32 / 255.0,
                            (rgb & 0xff) as f32 / 255.0,
                            1.0,
                        ],
                    );
                }
                batch.text_centered(
                    assets,
                    &assets.text(lls::TITLE_KEY),
                    gw / 2.0,
                    lay.text_top as f32,
                    1.0,
                    [1.0; 4],
                );
                if let Some((bx, by, bw, bh, fill)) = lay.bar {
                    batch.rect(
                        bx as f32,
                        by as f32,
                        bw as f32,
                        bh as f32,
                        [0.0, 0.0, 0.0, 1.0],
                    );
                    if fill > 0 {
                        batch.rect(
                            bx as f32,
                            by as f32,
                            fill as f32,
                            bh as f32,
                            [0.0, 1.0, 0.0, 1.0],
                        );
                    }
                }
                // OG LevelLoadingScreen draws no percent
                // text (progress percent is narration
                // only, loading.progress); the 200x2 bar
                // above is the whole progress display.
                let _ = gen.percent();
            }
            _ => {}
        }
        self.flush(batch);
    }

    /// G2 options-tree draw: title, OptionsList headers +
    /// clipped widgets + scrollbar, and the custom-layout
    /// screens (language/packs/keybinds/telemetry/world).
    fn draw_options(
        &self,
        batch: &mut Batch,
        menu: &MenuState,
        assets: &GuiAssets,
        gw: f32,
        gh: f32,
        in_world: bool,
    ) {
        use crate::net::minecraft::client::gui::components::abstract_selection_list as asl;
        let (w, h) = (gw as i32, gh as i32);
        if let Some(title_key) = menu.options_title_key() {
            let title_y = if menu.screen == AppScreen::Options {
                crate::net::minecraft::client::gui::screens::options::options_screen::title_y()
            } else {
                12
            };
            batch.text_centered(
                assets,
                &assets.text(title_key),
                gw / 2.0,
                title_y as f32,
                1.0,
                [1.0; 4],
            );
        }
        // OG AbstractSelectionList.extractWidgetRenderState:
        // extractListBackground (menu_list_background /
        // inworld_menu_list_background, alpha-112 tile, UV
        // offset by scroll) under the clipped items, then
        // extractListSeparators + extractScrollbar (below).
        // Without these the list floated over the world
        // and Done appeared to overlap it. All list
        // screens here use header/footer 33 (list 33..h-33);
        // Options/Language/Packs/Telemetry have no
        // OptionsList background in OG.
        let has_list = menu.options_entries().is_some()
            || matches!(menu.screen, AppScreen::KeyBinds | AppScreen::WorldOptions);
        if has_list {
            let list_bg = if in_world {
                "inworld_menu_list_background"
            } else {
                "menu_list_background"
            };
            let scroll = menu.options_scroll as f32;
            batch.tex_rect(
                list_bg,
                0.0,
                33.0,
                gw,
                gh - 66.0,
                0.0,
                scroll / 32.0,
                gw / 32.0,
                (gh - 66.0 + scroll) / 32.0,
                [1.0; 4],
            );
        }
        let buttons = menu.buttons(w, h);
        // Split list widgets (clipped) from footer/header.
        let (list_y, list_h, content_h, row_right, list_button_count) = match menu.screen {
            AppScreen::KeyBinds => {
                let layout =
                    crate::net::minecraft::client::gui::screens::options::controls::key_binds_list::layout(
                        w,
                        h,
                        menu.options_scroll,
                        &menu.options,
                        &|k| assets.text(k),
                    );
                batch.clip = Some((0.0, layout.list_y as f32, gw, layout.list_height as f32));
                for (key, y) in &layout.headers {
                    let text = assets.text(key);
                    batch.text_centered(assets, &text, gw / 2.0, *y as f32, 1.0, [1.0; 4]);
                    let tw = assets.font.width(&text) as f32;
                    batch.rect(gw / 2.0 - tw / 2.0, *y as f32 + 9.0, tw, 1.0, [1.0; 4]);
                }
                for (name, x, y) in &layout.names {
                    batch.text(
                        assets,
                        &assets.text(name),
                        *x as f32,
                        *y as f32,
                        1.0,
                        [1.0; 4],
                        true,
                    );
                }
                (
                    layout.list_y,
                    layout.list_height,
                    layout.content_height,
                    w / 2 + 170,
                    layout.buttons.len(),
                )
            }
            AppScreen::WorldOptions => {
                let layout =
                    crate::net::minecraft::client::gui::screens::world_options_screen::layout(
                        w,
                        h,
                        menu.options_scroll,
                        &menu.world_options_wanted,
                        &menu.world_options_initial,
                    );
                batch.clip = Some((0.0, layout.list_y as f32, gw, layout.list_height as f32));
                for (key, y) in &layout.headers {
                    batch.text_centered(
                        assets,
                        &assets.text(key),
                        gw / 2.0,
                        *y as f32,
                        1.0,
                        [1.0; 4],
                    );
                }
                (
                    layout.list_y,
                    layout.list_height,
                    layout.content_height,
                    w / 2 + 154,
                    // Last two are the footer Apply/Done.
                    layout.buttons.len().saturating_sub(2),
                )
            }
            AppScreen::LanguageSelect => {
                use crate::net::minecraft::client::gui::screens::options::language_select_screen as lang_screen;
                let list_y = lang_screen::HEADER_HEIGHT;
                let list_h = h - list_y - lang_screen::FOOTER_HEIGHT;
                batch.clip = Some((0.0, list_y as f32, gw, list_h as f32));
                let row_w = lang_screen::row_width(w);
                let mut y = list_y + 2 - menu.options_scroll as i32;
                for index in lang_screen::filtered(&menu.language_search) {
                    let (code, name, region) = lang_screen::LANGUAGES[index];
                    let selected = menu.options.language_code == code;
                    if selected {
                        batch.rect(
                            (w / 2 - row_w / 2) as f32,
                            y as f32,
                            row_w as f32,
                            lang_screen::ENTRY_HEIGHT as f32,
                            [1.0, 1.0, 1.0, 0.25],
                        );
                    }
                    batch.text_centered(
                        assets,
                        &format!("{name} ({region})"),
                        gw / 2.0,
                        (y + 4) as f32,
                        1.0,
                        [1.0; 4],
                    );
                    y += lang_screen::ENTRY_HEIGHT;
                }
                batch.clip = None;
                batch.text_centered(
                    assets,
                    &assets.text("options.languageAccuracyWarning"),
                    gw / 2.0,
                    (h - lang_screen::FOOTER_HEIGHT + 8) as f32,
                    1.0,
                    [0.63, 0.63, 0.63, 1.0],
                );
                (list_y, list_h, 0, w / 2 + row_w / 2, 0)
            }
            AppScreen::ResourcePacks => {
                use crate::net::minecraft::client::gui::screens::packs::{
                    pack_selection_model, pack_selection_screen,
                };
                batch.text_centered(
                    assets,
                    &assets.text("pack.dropInfo"),
                    gw / 2.0,
                    18.0,
                    1.0,
                    [0.63, 0.63, 0.63, 1.0],
                );
                let lists = pack_selection_screen::list_positions(w, h);
                for (i, (lx, ly, lw, lh)) in lists.iter().enumerate() {
                    let header = if i == 0 {
                        "pack.available.title"
                    } else {
                        "pack.selected.title"
                    };
                    batch.text_centered(
                        assets,
                        &assets.text(header),
                        (*lx + lw / 2) as f32,
                        (*ly - 12) as f32,
                        1.0,
                        [1.0; 4],
                    );
                    batch.rect(
                        *lx as f32,
                        *ly as f32,
                        *lw as f32,
                        *lh as f32,
                        [0.0, 0.0, 0.0, 0.35],
                    );
                }
                // Selected built-in pack row.
                let (lx, ly, lw, _) = lists[1];
                let pack = &pack_selection_model::BUILTIN_PACK;
                batch.sprite(
                    "misc/unknown_pack",
                    (lx + 2) as f32,
                    (ly + 2) as f32,
                    32.0,
                    32.0,
                );
                batch.text(
                    assets,
                    &assets.text(pack.title_key),
                    (lx + 38) as f32,
                    (ly + 4) as f32,
                    1.0,
                    [1.0; 4],
                    true,
                );
                let desc = truncate(assets, &assets.text(pack.description_key), lw - 40);
                batch.text(
                    assets,
                    &desc,
                    (lx + 38) as f32,
                    (ly + 15) as f32,
                    1.0,
                    [0.63, 0.63, 0.63, 1.0],
                    true,
                );
                batch.text(
                    assets,
                    &assets.text(pack.source_key),
                    (lx + 38) as f32,
                    (ly + 26) as f32,
                    1.0,
                    [0.63, 0.63, 0.63, 1.0],
                    true,
                );
                (49, h - 82, 0, w / 2 + 215, 0)
            }
            AppScreen::Telemetry => {
                let desc = assets.text(
                    crate::net::minecraft::client::gui::screens::telemetry::telemetry_info_screen::DESCRIPTION_KEY,
                );
                // Simple word wrap to width-40.
                let mut line = String::new();
                let mut y = 28.0f32;
                for word in desc.split_whitespace() {
                    let candidate = if line.is_empty() {
                        word.to_string()
                    } else {
                        format!("{line} {word}")
                    };
                    if assets.font.width(&candidate) > w - 40 && !line.is_empty() {
                        batch.text_centered(assets, &line, gw / 2.0, y, 1.0, [1.0; 4]);
                        y += 10.0;
                        line = word.to_string();
                    } else {
                        line = candidate;
                    }
                }
                if !line.is_empty() {
                    batch.text_centered(assets, &line, gw / 2.0, y, 1.0, [1.0; 4]);
                }
                (81, h - 114, 0, w / 2 + 154, 0)
            }
            _ => {
                if let Some(layout) = menu.options_list_layout(w, h) {
                    batch.clip = Some((0.0, layout.list_y as f32, gw, layout.list_height as f32));
                    for (key, y, literal) in &layout.headers {
                        let text = if *literal {
                            key.to_string()
                        } else {
                            assets.text(key)
                        };
                        batch.text_centered(assets, &text, gw / 2.0, *y as f32, 1.0, [1.0; 4]);
                    }
                    (
                        layout.list_y,
                        layout.list_height,
                        layout.content_height,
                        w / 2 + 155,
                        layout.buttons.len(),
                    )
                } else {
                    (33, h - 66, 0, w / 2 + 155, 0)
                }
            }
        };
        for (index, b) in buttons.iter().enumerate() {
            // Footer/header buttons draw unclipped; list
            // widgets draw clipped to the list rect (OG
            // AbstractSelectionList scissor). Identity by
            // position, not y: rows below the viewport
            // (top past the list bottom) previously drew
            // unclipped over the footer Done button.
            let in_list = index < list_button_count;
            if !in_list {
                let saved = batch.clip.take();
                batch.button(assets, b);
                batch.clip = saved;
            } else {
                batch.button(assets, b);
            }
        }
        batch.clip = None;
        if content_h > 0 {
            let (header_sep, footer_sep) = if in_world {
                ("inworld_header_separator", "inworld_footer_separator")
            } else {
                ("header_separator", "footer_separator")
            };
            batch.tex_rect(
                header_sep,
                0.0,
                list_y as f32 - 2.0,
                gw,
                2.0,
                0.0,
                0.0,
                gw / 32.0,
                1.0,
                [1.0; 4],
            );
            batch.tex_rect(
                footer_sep,
                0.0,
                (list_y + list_h) as f32,
                gw,
                2.0,
                0.0,
                0.0,
                gw / 32.0,
                1.0,
                [1.0; 4],
            );
        }
        // Scrollbar (AbstractScrollArea geometry).
        let max_scroll = (content_h - list_h).max(0);
        if max_scroll > 0 {
            let bar_x = asl::scroll_bar_x(row_right);
            batch.sprite(
                asl::SCROLLER_BACKGROUND_SPRITE,
                bar_x as f32,
                list_y as f32,
                6.0,
                list_h as f32,
            );
            let scroller_h = asl::scroller_height(list_h, content_h);
            let scroller_y = asl::scroll_bar_y(list_y, list_h, menu.options_scroll, max_scroll);
            batch.sprite(
                asl::SCROLLER_SPRITE,
                bar_x as f32,
                scroller_y as f32,
                6.0,
                scroller_h as f32,
            );
        }
    }

    /// Pause / options-over-world overlay (world already drawn).
    pub fn draw_pause_overlay(
        &self,
        menu: &MenuState,
        assets: &GuiAssets,
        pixel_w: i32,
        pixel_h: i32,
    ) {
        let scale = gui_scale_factor(pixel_w, pixel_h, menu.options.gui_scale);
        let mut batch = Batch::new(pixel_w, pixel_h, scale);
        let (gw, gh) = (batch.gui_w, batch.gui_h);
        // OG PauseScreen.extractBackground /
        // Screen.extractBackground in world:
        // extractBlurredBackground (menuBackgroundBlurriness,
        // default 5) + extractMenuBackground
        // (inworld_menu_background alpha-64 tile). No GLES
        // blur pipeline here: stated substitute is an
        // additional darkening layer scaled by the
        // blurriness option so the world does not leak
        // through sharp (blur itself deferred,
        // KNOWN_DIFFERENCES).
        let blur = menu
            .options
            .get_int("menuBackgroundBlurriness")
            .clamp(0, 10) as f32;
        if blur >= 1.0 {
            batch.rect(0.0, 0.0, gw, gh, [0.0, 0.0, 0.0, 0.08 * blur]);
        }
        self.menu_background_rect(&mut batch, 0.0, 0.0, gw, gh, true, false);
        if menu.screen == AppScreen::Pause {
            batch.text_centered(
                assets,
                &assets.text("menu.game"),
                gw / 2.0,
                40.0,
                1.0,
                [1.0; 4],
            );
            for b in menu.buttons(gw as i32, gh as i32) {
                batch.button(assets, &b);
            }
        } else {
            self.draw_options(&mut batch, menu, assets, gw, gh, true);
        }
        if menu.screen == AppScreen::Pause && !menu.status.is_empty() {
            batch.text_centered(
                assets,
                &menu.status,
                gw / 2.0,
                gh - 24.0,
                1.0,
                [1.0, 0.85, 0.4, 1.0],
            );
        }
        self.flush(batch);
    }

    /// G3 DeathScreen / TitleConfirmScreen overlay over
    /// the frozen world: OG red gradient, 2x title, cause,
    /// score (value yellow), Respawn/Title buttons with
    /// the 20-tick activation delay.
    pub fn draw_death_overlay(
        &self,
        menu: &MenuState,
        assets: &GuiAssets,
        pixel_w: i32,
        pixel_h: i32,
    ) {
        use crate::net::minecraft::client::gui::screens::death_screen;
        let scale = gui_scale_factor(pixel_w, pixel_h, menu.options.gui_scale);
        let mut batch = Batch::new(pixel_w, pixel_h, scale);
        let (gw, gh) = (batch.gui_w, batch.gui_h);
        // fillGradient 0x60500000 -> 0xA0803030.
        batch.gradient_rect(
            0.0,
            0.0,
            gw,
            gh,
            [0x50 as f32 / 255.0, 0.0, 0.0, 0x60 as f32 / 255.0],
            [
                0x80 as f32 / 255.0,
                0x30 as f32 / 255.0,
                0x30 as f32 / 255.0,
                0xA0 as f32 / 255.0,
            ],
        );
        if menu.screen == AppScreen::Death {
            batch.text_centered(
                assets,
                &assets.text(death_screen::title_key(false)),
                gw / 2.0,
                death_screen::TITLE_Y as f32,
                death_screen::TITLE_SCALE as f32,
                [1.0; 4],
            );
            if let Some(cause_key) = menu.death_cause_key {
                let cause = assets.text_format(cause_key, &["McRust"]);
                batch.text_centered(
                    assets,
                    &cause,
                    gw / 2.0,
                    death_screen::CAUSE_Y as f32,
                    1.0,
                    [1.0; 4],
                );
            }
            // deathScreen.score.value with yellow score arg:
            // draw prefix white + value yellow, centred as
            // one component.
            let template = assets.text(death_screen::SCORE_KEY);
            let (prefix, suffix) = match template.split_once("%s") {
                Some((a, b)) => (a.to_string(), b.to_string()),
                None => (template, String::new()),
            };
            let value = menu.death_score.to_string();
            let total =
                assets.font.width(&prefix) + assets.font.width(&value) + assets.font.width(&suffix);
            let mut x = gw / 2.0 - total as f32 / 2.0;
            let y = death_screen::SCORE_Y as f32;
            batch.text(assets, &prefix, x, y, 1.0, [1.0; 4], true);
            x += assets.font.width(&prefix) as f32;
            batch.text(assets, &value, x, y, 1.0, [1.0, 1.0, 0.0, 1.0], true);
            x += assets.font.width(&value) as f32;
            batch.text(assets, &suffix, x, y, 1.0, [1.0; 4], true);
        } else {
            // TitleConfirmScreen: ConfirmScreen layout with
            // deathScreen.quit.confirm title, empty message.
            let (title_y, _msg_y, _buttons) =
                crate::net::minecraft::client::gui::screens::confirm_screen::layout(
                    gw as i32,
                    gh as i32,
                    1,
                    death_screen::TITLE_SCREEN_KEY,
                    death_screen::respawn_key(false),
                );
            batch.text_centered(
                assets,
                &assets.text(death_screen::QUIT_CONFIRM_KEY),
                gw / 2.0,
                title_y as f32,
                1.0,
                [1.0; 4],
            );
        }
        for b in menu.buttons(gw as i32, gh as i32) {
            batch.button(assets, &b);
        }
        self.flush(batch);
    }

    /// OG EntityPortraitWidget: actual 3D player model
    /// (AvatarRenderer quads, live entity animation state)
    /// following the touch/mouse cursor, clipped to the
    /// portrait rect. Armor slots sit beside it in the
    /// panel (InventoryMenu armor column x=8).
    #[allow(clippy::too_many_arguments)]
    fn draw_portrait(
        &self,
        batch: &mut Batch,
        menu: &MenuState,
        avatar: &mut crate::net::minecraft::client::renderer::entity::player::avatar_renderer::AvatarRenderer,
        player: &crate::net::minecraft::client::player::local_player::LocalPlayer,
        model_parts: [bool; 7],
        rect: (i32, i32, i32, i32),
        size: f32,
    ) {
        use crate::net::minecraft::client::gui::screens::social::entity_portrait_widget as epw;
        use crate::net::minecraft::client::renderer::entity::living_entity_renderer::has_red_overlay;
        use crate::net::minecraft::world::level::game_type::GameType;
        let follow = epw::follow_mouse(
            rect,
            menu.cursor.0 as f32,
            menu.cursor.1 as f32,
            size,
            epw::PORTRAIT_OFFSET_Y,
        );
        let living = &player.living;
        let live = epw::LiveState {
            walk_pos: living.walk_animation.position_partial(1.0),
            walk_speed: living.walk_animation.speed_partial(1.0),
            crouching: player.crouching,
            age_in_ticks: menu.game_ticks as f32,
            swing_animation: living.get_swing_animation(1.0),
            swing_left_arm: living.swing_left_hand,
            main_hand_empty: player.inventory.get_selected_item().is_empty(),
            off_hand_empty: player.inventory.get_item(40).is_empty(),
            spectator: player.game_type == GameType::Spectator,
            model_parts,
            swim_amount: living.get_swim_amount(1.0),
            in_water: living.entity.in_water,
            visually_swimming: living.entity.is_visually_swimming(),
            death_time: living.death_time as f32,
            has_red_overlay: has_red_overlay(living.hurt_time, living.death_time),
        };
        let state = epw::portrait_state(&follow, &live);
        let mut quads = Vec::new();
        let entity_pose = avatar.render_quads(&state, [0.0, 1.0], &mut quads);
        // OG ItemInHandLayer: the held stacks render in
        // the portrait too (never a holding pose with an
        // empty hand).
        let main_stack = player.inventory.get_selected_item();
        if !main_stack.is_empty() {
            quads.extend(epw::held_item_quads(
                &mut avatar.model,
                &entity_pose,
                main_stack.get_item_id(),
                false,
            ));
        }
        let off_stack = player.inventory.get_item(40);
        if !off_stack.is_empty() {
            quads.extend(epw::held_item_quads(
                &mut avatar.model,
                &entity_pose,
                off_stack.get_item_id(),
                true,
            ));
        }
        let faces = epw::project_quads(&quads, rect, size, &follow);
        batch.clip = Some((
            rect.0 as f32,
            rect.1 as f32,
            (rect.2 - rect.0) as f32,
            (rect.3 - rect.1) as f32,
        ));
        for face in &faces {
            // Leak-free static name for the batch: skin
            // plus the starter held-item textures (all in
            // the GUI texture table).
            let tex: &'static str = match face.texture.as_str() {
                "block/grass_block_top" => "block/grass_block_top",
                "block/grass_block_side" => "block/grass_block_side",
                "block/grass_block_side_overlay" => "block/grass_block_side_overlay",
                "block/dirt" => "block/dirt",
                "block/stone" => "block/stone",
                "block/cobblestone" => "block/cobblestone",
                "block/oak_planks" => "block/oak_planks",
                "block/oak_log" => "block/oak_log",
                "block/oak_log_top" => "block/oak_log_top",
                "block/oak_leaves" => "block/oak_leaves",
                "block/glass" => "block/glass",
                "block/sand" => "block/sand",
                "block/bedrock" => "block/bedrock",
                "block/obsidian" => "block/obsidian",
                "item/bucket" => "item/bucket",
                "item/water_bucket" => "item/water_bucket",
                "item/lava_bucket" => "item/lava_bucket",
                other if other.contains("slim") => "entity/player/slim/steve",
                _ => "entity/player/wide/steve",
            };
            batch.tex_quad_tinted(tex, face.corners, face.color);
        }
        batch.clip = None;
    }

    /// G4 survival InventoryScreen overlay: dim,
    /// OG inventory.png 176x166 panel, 3D Steve portrait, slot icons/counts/empty icons,
    /// recipe button disabled, carried stack, tooltip
    /// name, touch MOVE/DROP buttons.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_inventory(
        &self,
        menu: &MenuState,
        assets: &GuiAssets,
        pixel_w: i32,
        pixel_h: i32,
        inventory: &crate::net::minecraft::world::entity::player::inventory::Inventory,
        item_name: &dyn Fn(i32) -> Option<String>,
        avatar: &mut crate::net::minecraft::client::renderer::entity::player::avatar_renderer::AvatarRenderer,
        player: &crate::net::minecraft::client::player::local_player::LocalPlayer,
        model_parts: [bool; 7],
    ) {
        use crate::net::minecraft::client::gui::screens::inventory::inventory_screen;
        let scale = gui_scale_factor(pixel_w, pixel_h, menu.options.gui_scale);
        let mut batch = Batch::new(pixel_w, pixel_h, scale);
        let (gw, gh) = (batch.gui_w, batch.gui_h);
        // OG AbstractContainerScreen.isInGameUi ->
        // Screen.extractTransparentBackground:
        // fillGradient(-1072689136, -804253680) =
        // ARGB 0xC0101010 -> 0xD0101010.
        batch.gradient_rect(0.0, 0.0, gw, gh, argb(-1072689136), argb(-804253680));
        let layout = inventory_screen::layout(gw as i32, gh as i32);
        let (lx, ly) = (layout.left_pos as f32, layout.top_pos as f32);
        // Panel: 176x166 from the 256x256 sheet.
        batch.tex_rect(
            "container/inventory",
            lx,
            ly,
            176.0,
            166.0,
            0.0,
            0.0,
            176.0 / 256.0,
            166.0 / 256.0,
            [1.0; 4],
        );
        // OG EntityPortraitWidget: 3D Steve, live state,
        // follows touch cursor (armor slots at panel x=8).
        let portrait = inventory_screen::portrait_rect(gw as i32, gh as i32);
        self.draw_portrait(
            &mut batch,
            menu,
            avatar,
            player,
            model_parts,
            portrait,
            crate::net::minecraft::client::gui::screens::social::entity_portrait_widget::PORTRAIT_SIZE,
        );
        // Crafting title at 97,6 colour 0x404040.
        batch.text(
            assets,
            &assets.text(inventory_screen::TITLE_KEY),
            lx + layout.title_label_x as f32,
            ly + layout.title_label_y as f32,
            1.0,
            [64.0 / 255.0, 64.0 / 255.0, 64.0 / 255.0, 1.0],
            false,
        );
        // Recipe-book button present-but-disabled.
        let (rx, ry, rw, rh) = inventory_screen::recipe_button_rect(gw as i32, gh as i32);
        batch.sprite_tinted(
            inventory_screen::RECIPE_BUTTON_SPRITE,
            rx as f32,
            ry as f32,
            rw as f32,
            rh as f32,
            [0.63, 0.63, 0.63, 1.0],
        );
        // Slots: OG SlotWidget order — hover highlight
        // back sprite, empty icon / item + decorations,
        // highlight front sprite (24x24 at item-4,-4;
        // no white fill, that is quick-craft only).
        for slot in &menu.inventory_menu.slots {
            let stack = menu.inventory_menu.get_slot_item(inventory, slot.index);
            let ix = lx + slot.x as f32;
            let iy = ly + slot.y as f32;
            let hovered = menu.inventory_hover_slot == Some(slot.index);
            if hovered {
                batch.sprite(
                    crate::net::minecraft::client::gui::components::inventory::slot_widget::SLOT_HIGHLIGHT_BACK_SPRITE,
                    ix - 4.0,
                    iy - 4.0,
                    24.0,
                    24.0,
                );
            }
            if stack.is_empty() {
                if let Some(icon) = slot.no_item_icon {
                    batch.sprite(icon, ix, iy, 16.0, 16.0);
                }
            } else if inventory_screen::item_icon(stack.get_item_id()).is_some() {
                batch.item_icon(stack.get_item_id(), ix, iy, 16.0);
                if stack.get_count() > 1 {
                    let text = stack.get_count().to_string();
                    let tw = assets.font.width(&text) as f32;
                    batch.text(
                        assets,
                        &text,
                        hud::count_text_pos(ix as i32, iy as i32, tw as i32).0 as f32,
                        hud::count_text_pos(ix as i32, iy as i32, tw as i32).1 as f32,
                        1.0,
                        [1.0; 4],
                        true,
                    );
                }
            }
            if hovered {
                batch.sprite(
                    crate::net::minecraft::client::gui::components::inventory::slot_widget::SLOT_HIGHLIGHT_FRONT_SPRITE,
                    ix - 4.0,
                    iy - 4.0,
                    24.0,
                    24.0,
                );
            }
        }
        // Touch MOVE/DROP buttons; MOVE highlighted
        // when armed.
        for b in menu.buttons(gw as i32, gh as i32) {
            batch.button(assets, &b);
        }
        if menu.inventory_quick_move_armed {
            batch.text_centered(
                assets,
                "tap slot to quick-move",
                gw / 2.0,
                gh - 36.0,
                1.0,
                [1.0, 0.85, 0.4, 1.0],
            );
        }
        self.flush(batch);
        // Second pass: carried, tooltip (OG
        // extractCarriedItem after extractSlots; hover
        // highlight already drawn with the slot).
        let mut batch = Batch::new(pixel_w, pixel_h, scale);
        let carried = menu.inventory_menu.get_carried();
        if !carried.is_empty() && inventory_screen::item_icon(carried.get_item_id()).is_some() {
            let (cx2, cy2) = match menu.inventory_tooltip_slot {
                Some(i) => menu
                    .inventory_menu
                    .slots
                    .get(i)
                    .map(|s| (lx + s.x as f32 + 8.0, ly + s.y as f32 + 8.0))
                    .unwrap_or((gw / 2.0, gh / 2.0)),
                None => (gw / 2.0, gh / 2.0),
            };
            batch.item_icon(carried.get_item_id(), cx2, cy2, 16.0);
            if carried.get_count() > 1 {
                let text = carried.get_count().to_string();
                let tw = assets.font.width(&text) as f32;
                batch.text(
                    assets,
                    &text,
                    hud::count_text_pos(cx2 as i32, cy2 as i32, tw as i32).0 as f32,
                    hud::count_text_pos(cx2 as i32, cy2 as i32, tw as i32).1 as f32,
                    1.0,
                    [1.0; 4],
                    true,
                );
            }
        }
        if let Some(tip) = menu.inventory_tooltip_slot {
            let stack = menu.inventory_menu.get_slot_item(inventory, tip);
            if !stack.is_empty() {
                if let Some(name) = item_name(stack.get_item_id()) {
                    let _ = tip;
                    draw_tooltip(&mut batch, assets, &name, menu.cursor, gw, gh);
                }
            }
        }
        self.flush(batch);
    }

    /// G5 CreativeModeInventoryScreen overlay: dim,
    /// unselected tab buttons, OG 195x136 background,
    /// scroller, selected tab, title/search text, picker
    /// grid and hotbar or survival-tab slots, destroy
    /// slot, 3D portrait, carried, hover, tooltips (slot
    /// name / tab name / destroy label), touch MOVE/DROP.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_creative(
        &self,
        menu: &MenuState,
        assets: &GuiAssets,
        pixel_w: i32,
        pixel_h: i32,
        inventory: &crate::net::minecraft::world::entity::player::inventory::Inventory,
        item_name: &dyn Fn(i32) -> Option<String>,
        avatar: &mut crate::net::minecraft::client::renderer::entity::player::avatar_renderer::AvatarRenderer,
        player: &crate::net::minecraft::client::player::local_player::LocalPlayer,
        model_parts: [bool; 7],
    ) {
        use crate::net::minecraft::client::gui::screens::inventory::creative_mode_inventory_screen as creative;
        use crate::net::minecraft::world::item::creative_mode_tab__type::Type as TabType;
        use crate::net::minecraft::world::item::creative_mode_tabs::TABS;
        let scale = gui_scale_factor(pixel_w, pixel_h, menu.options.gui_scale);
        let mut batch = Batch::new(pixel_w, pixel_h, scale);
        let (gw, gh) = (batch.gui_w, batch.gui_h);
        // OG AbstractContainerScreen.isInGameUi ->
        // Screen.extractTransparentBackground:
        // fillGradient(-1072689136, -804253680) =
        // ARGB 0xC0101010 -> 0xD0101010.
        batch.gradient_rect(0.0, 0.0, gw, gh, argb(-1072689136), argb(-804253680));
        let layout = creative::layout(gw as i32, gh as i32);
        let (lx, ly) = (layout.left_pos as f32, layout.top_pos as f32);
        let selected = menu.creative_tab;
        let tab = &TABS[selected];
        // Unselected tabs first (OG extractUnselectedTabButtons).
        for i in 0..TABS.len() {
            if i != selected {
                draw_tab_button(&mut batch, &layout, i, false);
            }
        }
        // Background 195x136 from the 256x256 sheet.
        batch.tex_rect(
            tab.background_texture,
            lx,
            ly,
            195.0,
            136.0,
            0.0,
            0.0,
            195.0 / 256.0,
            136.0 / 256.0,
            [1.0; 4],
        );
        // Scroller (canScroll tabs only; disabled sprite
        // when the picker cannot scroll).
        let picker = menu.creative_picker();
        if tab.can_scroll() {
            let (sx, sy) = creative::scroller_pos(&layout, menu.creative_scroll);
            let sprite = if picker.can_scroll() {
                "container/creative_inventory/scroller"
            } else {
                "container/creative_inventory/scroller_disabled"
            };
            batch.sprite(sprite, sx as f32, sy as f32, 12.0, 15.0);
        }
        // Selected tab over the background edge.
        draw_tab_button(&mut batch, &layout, selected, true);
        // Title label (showTitle tabs) at 8,6 grey.
        if tab.show_title() {
            batch.text(
                assets,
                &assets.text(tab.display_name_key),
                lx + creative::LABEL_X as f32,
                ly + creative::LABEL_Y as f32,
                1.0,
                [64.0 / 255.0, 64.0 / 255.0, 64.0 / 255.0, 1.0],
                false,
            );
        }
        // Search box text (borderless EditBox).
        if tab.tab_type == TabType::Search {
            let (sx, sy, _, _) = creative::search_box_rect(&layout);
            batch.text(
                assets,
                &menu.creative_search,
                sx as f32,
                sy as f32,
                1.0,
                [1.0; 4],
                true,
            );
        }
        // Slots (OG SlotWidget highlight back/front
        // sprites around the hovered slot's item).
        let visible = picker.scroll_to(menu.creative_scroll);
        for slot in creative::slots_for_tab(selected) {
            let (sx, sy) = creative::slot_pos(slot);
            let (ix, iy) = (lx + sx as f32, ly + sy as f32);
            let hovered = menu.creative_hover == Some(slot);
            if hovered {
                batch.sprite(
                    crate::net::minecraft::client::gui::components::inventory::slot_widget::SLOT_HIGHLIGHT_BACK_SPRITE,
                    ix - 4.0,
                    iy - 4.0,
                    24.0,
                    24.0,
                );
            }
            let stack = match slot {
                creative::CreativeSlot::Picker(index) if index < 45 => visible[index].stack,
                creative::CreativeSlot::Picker(index) => inventory.get_item(index - 45),
                creative::CreativeSlot::Survival(menu_index) => {
                    menu.inventory_menu.get_slot_item(inventory, menu_index)
                }
                creative::CreativeSlot::Destroy => {
                    crate::net::minecraft::world::item::item_stack::ItemStack::EMPTY
                }
            };
            if stack.is_empty() {
                if let creative::CreativeSlot::Survival(menu_index) = slot {
                    if let Some(icon) = menu
                        .inventory_menu
                        .slots
                        .get(menu_index)
                        .and_then(|s| s.no_item_icon)
                    {
                        batch.sprite(icon, ix, iy, 16.0, 16.0);
                    }
                }
            } else if creative_item_icon(stack.get_item_id()).is_some() {
                batch.item_icon(stack.get_item_id(), ix, iy, 16.0);
                if stack.get_count() > 1 {
                    let text = stack.get_count().to_string();
                    let tw = assets.font.width(&text) as f32;
                    batch.text(
                        assets,
                        &text,
                        hud::count_text_pos(ix as i32, iy as i32, tw as i32).0 as f32,
                        hud::count_text_pos(ix as i32, iy as i32, tw as i32).1 as f32,
                        1.0,
                        [1.0; 4],
                        true,
                    );
                }
            }
            if hovered {
                batch.sprite(
                    crate::net::minecraft::client::gui::components::inventory::slot_widget::SLOT_HIGHLIGHT_FRONT_SPRITE,
                    ix - 4.0,
                    iy - 4.0,
                    24.0,
                    24.0,
                );
            }
        }
        // Survival-tab 3D portrait (OG creative inventory
        // tab, size 20), live state + follow-cursor.
        if tab.tab_type == TabType::Inventory {
            let rect = (
                layout.left_pos + creative::PORTRAIT_X0,
                layout.top_pos + creative::PORTRAIT_Y0,
                layout.left_pos + creative::PORTRAIT_X1,
                layout.top_pos + creative::PORTRAIT_Y1,
            );
            self.draw_portrait(
                &mut batch,
                menu,
                avatar,
                player,
                model_parts,
                rect,
                creative::PORTRAIT_SCALE,
            );
        }
        for b in menu.buttons(gw as i32, gh as i32) {
            batch.button(assets, &b);
        }
        if menu.inventory_quick_move_armed {
            batch.text_centered(
                assets,
                "tap slot to quick-move",
                gw / 2.0,
                gh - 36.0,
                1.0,
                [1.0, 0.85, 0.4, 1.0],
            );
        }
        self.flush(batch);
        // Carried, tooltip pass (hover highlight drawn
        // with the slot, OG SlotWidget order).
        let mut batch = Batch::new(pixel_w, pixel_h, scale);
        let carried = menu.inventory_menu.get_carried();
        if !carried.is_empty() && creative_item_icon(carried.get_item_id()).is_some() {
            let (cx2, cy2) = match menu.creative_tooltip {
                Some(slot) => {
                    let (sx, sy) = creative::slot_pos(slot);
                    (lx + sx as f32 + 8.0, ly + sy as f32 + 8.0)
                }
                None => (gw / 2.0, gh / 2.0),
            };
            batch.item_icon(carried.get_item_id(), cx2, cy2, 16.0);
            if carried.get_count() > 1 {
                let text = carried.get_count().to_string();
                let tw = assets.font.width(&text) as f32;
                batch.text(
                    assets,
                    &text,
                    hud::count_text_pos(cx2 as i32, cy2 as i32, tw as i32).0 as f32,
                    hud::count_text_pos(cx2 as i32, cy2 as i32, tw as i32).1 as f32,
                    1.0,
                    [1.0; 4],
                    true,
                );
            }
        }
        // Tooltip: tab name, else slot item / destroy.
        // OG ItemTabButton/SlotWidget tooltips follow the
        // cursor (DefaultTooltipPositioner), never the
        // widget origin.
        let tooltip: Option<String> = if let Some(tab_i) = menu.creative_tab_tooltip {
            Some(assets.text(TABS[tab_i].display_name_key))
        } else if let Some(slot) = menu.creative_tooltip {
            let name = match slot {
                creative::CreativeSlot::Destroy => {
                    Some(assets.text(creative::DESTROY_ITEM_SLOT_NAME_KEY))
                }
                creative::CreativeSlot::Picker(index) if index < 45 => {
                    let entry = visible[index];
                    if entry.locked {
                        Some(assets.text_format(
                            "inventory.hotbarInfo",
                            &["X", &format!("{}", index / 9 + 1)],
                        ))
                    } else if entry.stack.is_empty() {
                        None
                    } else {
                        item_name(entry.stack.get_item_id())
                    }
                }
                creative::CreativeSlot::Picker(index) => {
                    let stack = inventory.get_item(index - 45);
                    if stack.is_empty() {
                        None
                    } else {
                        item_name(stack.get_item_id())
                    }
                }
                creative::CreativeSlot::Survival(menu_index) => {
                    let stack = menu.inventory_menu.get_slot_item(inventory, menu_index);
                    if stack.is_empty() {
                        None
                    } else {
                        item_name(stack.get_item_id())
                    }
                }
            };
            name
        } else {
            None
        };
        if let Some(name) = tooltip {
            draw_tooltip(&mut batch, assets, &name, menu.cursor, gw, gh);
        }
        self.flush(batch);
    }

    /// OG-layout HUD: crosshair, hotbar + selection, counts,
    /// selected-item name, and G3 survival decorations
    /// (hearts/food/armor/air/XP bar + level) with OG
    /// visibility gates. Item icons drawn by WorldRenderer
    /// (atlas).
    #[allow(clippy::too_many_arguments)] // immediate-mode GUI draw call
    pub fn draw_hud(
        &self,
        assets: &GuiAssets,
        pixel_w: i32,
        pixel_h: i32,
        gui_scale_option: i32,
        player: &crate::net::minecraft::client::player::local_player::LocalPlayer,
        hud_state: &hud::Hud,
        selected_name: Option<&str>,
    ) {
        let inventory = &player.inventory;
        let scale = gui_scale_factor(pixel_w, pixel_h, gui_scale_option);
        let mut batch = Batch::new(pixel_w, pixel_h, scale);
        let (gw, gh) = (batch.gui_w as i32, batch.gui_h as i32);
        let (cx, cy, cw, ch) = hud::crosshair_rect(gw, gh);
        batch.sprite(
            hud::CROSSHAIR_SPRITE,
            cx as f32,
            cy as f32,
            cw as f32,
            ch as f32,
        );
        let (hx, hy, hw, hh) = hud::hotbar_rect(gw, gh);
        batch.sprite(
            hud::HOTBAR_SPRITE,
            hx as f32,
            hy as f32,
            hw as f32,
            hh as f32,
        );
        let (sx, sy, sw, sh) = hud::selection_rect(gw, gh, inventory.get_selected_slot());
        batch.sprite(
            hud::HOTBAR_SELECTION_SPRITE,
            sx as f32,
            sy as f32,
            sw as f32,
            sh as f32,
        );
        for slot in 0..9usize {
            let stack = inventory.get_item(slot);
            if !stack.is_empty() {
                let (ix, iy) = hud::slot_item_pos(gw, gh, slot);
                batch.item_icon(stack.get_item_id(), ix as f32, iy as f32, 16.0);
            }
            let count = stack.get_count();
            if count > 1 {
                let (ix, iy) = hud::slot_item_pos(gw, gh, slot);
                let text = count.to_string();
                let tw = assets.font.width(&text) as f32;
                batch.text(
                    assets,
                    &text,
                    hud::count_text_pos(ix, iy, tw as i32).0 as f32,
                    hud::count_text_pos(ix, iy, tw as i32).1 as f32,
                    1.0,
                    [1.0; 4],
                    true,
                );
            }
        }
        // G3 extractHotbarAndDecorations order: player
        // health (canHurtPlayer), XP bar + level
        // (hasExperience), then selected-item name below.
        if hud::can_hurt_player(player.game_type) {
            let state = hud::PlayerHealthState {
                health: player.living.get_health(),
                max_health: player.living.get_max_health(),
                absorption: player.living.get_absorption_amount(),
                armor: player.living.get_armor_value(),
                food_level: player.food_data.get_food_level(),
                saturation_level: player.food_data.get_saturation_level(),
                air_supply: player.living.entity.air_supply,
                max_air_supply: player.living.entity.get_max_air_supply(),
                eye_in_water: player.living.entity.eye_in_water, // G9 bubbles
                hardcore: false,                                 // hardcore disabled (G1)
                has_hunger_effect: false,
            };
            for icon in hud_state.player_health_icons(gw, gh, &state) {
                batch.sprite(icon.sprite, icon.x as f32, icon.y as f32, 9.0, 9.0);
            }
        }
        if hud::has_experience(player.game_type) {
            use crate::net::minecraft::client::gui::contextualbar::{
                contextual_bar, experience_bar,
            };
            if let Some((bg, progress)) = experience_bar::layout(
                gw,
                gh,
                player.experience_progress,
                player.get_xp_needed_for_next_level(),
            ) {
                batch.sprite(
                    experience_bar::BACKGROUND_SPRITE,
                    bg.0 as f32,
                    bg.1 as f32,
                    bg.2 as f32,
                    bg.3 as f32,
                );
                if let Some(pr) = progress {
                    batch.tex_rect(
                        experience_bar::PROGRESS_SPRITE,
                        pr.0 as f32,
                        pr.1 as f32,
                        pr.2 as f32,
                        pr.3 as f32,
                        0.0,
                        0.0,
                        pr.2 as f32 / contextual_bar::WIDTH as f32,
                        1.0,
                        [1.0; 4],
                    );
                }
            }
            if player.experience_level > 0 {
                let text = assets.text_format(
                    "gui.experience.level",
                    &[&player.experience_level.to_string()],
                );
                let tw = assets.font.width(&text);
                let (x, y) = contextual_bar::experience_level_pos(gw, gh, tw);
                // OG black outline offsets, green centre,
                // no shadow.
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    batch.text(
                        assets,
                        &text,
                        (x + dx) as f32,
                        (y + dy) as f32,
                        1.0,
                        [0.0, 0.0, 0.0, 1.0],
                        false,
                    );
                }
                batch.text(
                    assets,
                    &text,
                    x as f32,
                    y as f32,
                    1.0,
                    [128.0 / 255.0, 1.0, 32.0 / 255.0, 1.0],
                    false,
                );
            }
        }
        if hud_state.tool_highlight_timer > 0 {
            if let Some(name) = selected_name {
                let alpha =
                    hud::tool_highlight_alpha(hud_state.tool_highlight_timer) as f32 / 255.0;
                if alpha > 0.0 {
                    let y = hud::selected_name_y(gh, hud::can_hurt_player(player.game_type)) as f32;
                    batch.text_centered(
                        assets,
                        name,
                        gw as f32 / 2.0,
                        y,
                        1.0,
                        [1.0, 1.0, 1.0, alpha],
                    );
                }
            }
        }
        // Touch pause/INV: OG widget/button nine-slice.
        batch.nine_slice(
            "widget/button",
            gw as f32 - 26.0,
            6.0,
            20.0,
            20.0,
            200.0,
            20.0,
            3.0,
            3.0,
            3.0,
            3.0,
        );
        batch.text_centered(assets, "II", gw as f32 - 16.0, 12.0, 1.0, [1.0; 4]);
        batch.nine_slice(
            "widget/button",
            gw as f32 - 52.0,
            6.0,
            20.0,
            20.0,
            200.0,
            20.0,
            3.0,
            3.0,
            3.0,
            3.0,
        );
        batch.text_centered(assets, "INV", gw as f32 - 42.0, 12.0, 1.0, [1.0; 4]);
        self.flush(batch);
    }

    /// Touch controls: OG widget/button nine-slice sprites
    /// (held = button_highlighted, border 3 from mcmeta),
    /// OG font labels centred; joystick translucent dark
    /// circular base, subtle ring, lighter knob, deadzone +
    /// sprint-threshold rings, fade when idle. Mechanics
    /// unchanged (push-far = sprint).
    pub fn draw_touch_labels(
        &self,
        assets: &GuiAssets,
        pixel_w: i32,
        pixel_h: i32,
        touch: &crate::platform::touch::TouchControls,
        flying: bool,
    ) {
        use crate::platform::touch::{TouchRole, JOYSTICK_DEADZONE, SPRINT_DEFLECTION};
        let mut batch = Batch::new(pixel_w, pixel_h, 1.0);
        let active = touch.joystick.length() > JOYSTICK_DEADZONE
            || touch.buttons().iter().any(|(r, _, _, _)| touch.held(*r));
        let fade = if active { 0.92 } else { 0.55 };
        // Joystick (OG-adjacent design, Jayson choice).
        let (jx, jy, jr) = touch.joystick_layout();
        batch.circle(jx, jy, jr, [0.08, 0.08, 0.08, 0.28 * fade]);
        batch.ring(jx, jy, jr, 2.0, [0.62, 0.62, 0.62, 0.55 * fade]);
        batch.ring(
            jx,
            jy,
            jr * SPRINT_DEFLECTION,
            1.5,
            [0.85, 0.85, 0.85, 0.35 * fade],
        );
        batch.ring(
            jx,
            jy,
            jr * JOYSTICK_DEADZONE,
            1.5,
            [0.62, 0.62, 0.62, 0.35 * fade],
        );
        let knob_x = jx + touch.joystick.x * jr * 0.62;
        let knob_y = jy - touch.joystick.y * jr * 0.62;
        batch.circle(knob_x, knob_y, jr * 0.42, [0.32, 0.32, 0.32, 0.45 * fade]);
        batch.ring(
            knob_x,
            knob_y,
            jr * 0.42,
            2.0,
            [0.78, 0.78, 0.78, 0.7 * fade],
        );
        // Buttons: square OG nine-slice, held highlighted.
        for (role, cx, cy, r) in touch.buttons() {
            let label = match role {
                TouchRole::Jump => {
                    if flying {
                        "FLY UP"
                    } else {
                        "JUMP"
                    }
                }
                TouchRole::Sneak => {
                    if flying {
                        "FLY DN"
                    } else {
                        "SNEAK"
                    }
                }
                TouchRole::Sprint => "SPRINT",
                TouchRole::Break => "BREAK",
                TouchRole::Place => "PLACE",
                TouchRole::Camera => "F5",
                _ => "",
            };
            if label.is_empty() {
                continue;
            }
            let sprite = if touch.held(role) {
                "widget/button_highlighted"
            } else {
                "widget/button"
            };
            let (w, h) = (r * 2.0, r * 1.5);
            // OG widget/button sprite at full opacity,
            // white label with shadow; held = highlighted.
            // (Idle fade washed labels out on device.)
            batch.nine_slice(
                sprite,
                cx - w / 2.0,
                cy - h / 2.0,
                w,
                h,
                200.0,
                20.0,
                3.0,
                3.0,
                3.0,
                3.0,
            );
            let s = (pixel_h as f32 / 270.0).max(1.0);
            batch.text_centered(assets, label, cx, cy - 4.0 * s, s, [1.0; 4]);
        }
        self.flush(batch);
    }
}

/// OG CubeMap projection: unit cube, FOV 85, rotX = PI
/// (CubeMap.render), rotY = -spin, spin 2 deg/s at
/// panoramaSpeed 1. Faces panorama_0..5 = +Z,-Z,+X,-X,+Y,-Y
/// (CubemapTextureProvider order subset; subdivided grid
/// for perspective-correct-enough interpolation).
fn draw_panorama_cube(batch: &mut Batch, gw: f32, gh: f32, time_ms: u64) {
    let spin_deg = (time_ms as f32 * 0.002) % 360.0;
    let yaw = (-spin_deg).to_radians();
    let (sy, cy) = yaw.sin_cos();
    let fov = 85.0f32.to_radians();
    let focal = (gh / 2.0) / (fov / 2.0).tan();
    // Face corner axes: (origin corner, u axis, v axis)
    type FaceDef = (&'static str, [f32; 3], [f32; 3], [f32; 3]);
    let faces: [FaceDef; 6] = [
        (
            "panorama_0",
            [-1.0, 1.0, 1.0],
            [2.0, 0.0, 0.0],
            [0.0, -2.0, 0.0],
        ),
        (
            "panorama_1",
            [1.0, 1.0, -1.0],
            [-2.0, 0.0, 0.0],
            [0.0, -2.0, 0.0],
        ),
        (
            "panorama_2",
            [1.0, 1.0, 1.0],
            [0.0, 0.0, -2.0],
            [0.0, -2.0, 0.0],
        ),
        (
            "panorama_3",
            [-1.0, 1.0, -1.0],
            [0.0, 0.0, 2.0],
            [0.0, -2.0, 0.0],
        ),
        (
            "panorama_4",
            [-1.0, 1.0, -1.0],
            [2.0, 0.0, 0.0],
            [0.0, 0.0, 2.0],
        ),
        (
            "panorama_5",
            [-1.0, -1.0, 1.0],
            [2.0, 0.0, 0.0],
            [0.0, 0.0, -2.0],
        ),
    ];
    let project = |p: [f32; 3]| -> Option<(f32, f32)> {
        // rotY then camera looks +Z, y up.
        let x = p[0] * cy + p[2] * sy;
        let z = -p[0] * sy + p[2] * cy;
        if z <= 0.05 {
            return None;
        }
        Some((gw / 2.0 + focal * x / z, gh / 2.0 - focal * p[1] / z))
    };
    let grid = 10;
    for (tex, origin, u_axis, v_axis) in faces {
        for gy in 0..grid {
            for gx in 0..grid {
                let mut corners = [(0.0, 0.0, 0.0, 0.0); 4];
                let mut ok = true;
                for (i, (fx, fy)) in [(0, 0), (1, 0), (1, 1), (0, 1)].into_iter().enumerate() {
                    let fu = (gx + fx) as f32 / grid as f32;
                    let fv = (gy + fy) as f32 / grid as f32;
                    let p = [
                        origin[0] + u_axis[0] * fu + v_axis[0] * fv,
                        origin[1] + u_axis[1] * fu + v_axis[1] * fv,
                        origin[2] + u_axis[2] * fu + v_axis[2] * fv,
                    ];
                    match project(p) {
                        Some((sx, sy2)) => corners[i] = (sx, sy2, fu, fv),
                        None => ok = false,
                    }
                }
                if ok {
                    batch.tex_quad(tex, corners);
                }
            }
        }
    }
}

impl Drop for GuiRenderer {
    fn drop(&mut self) {
        unsafe {
            for tex in self.textures.values() {
                glDeleteTextures(1, tex);
            }
            glDeleteTextures(1, &self.font_tex);
            for p in self.panorama_tex.into_iter().flatten() {
                glDeleteTextures(1, &p);
            }
            for (_, _, tex) in self.world_icons.borrow().values() {
                glDeleteTextures(1, tex);
            }
            glDeleteProgram(self.tex_program);
            glDeleteProgram(self.col_program);
        }
    }
}

/// OG tooltip draw (GuiGraphicsExtractor deferred
/// tooltip + TooltipRenderUtil): text at
/// DefaultTooltipPositioner.positionTooltip(cursor),
/// background/frame nine-slice sprites behind it.
/// Follows the cursor/touch point, flips left at the
/// right edge, clamps at the bottom (exact OG math in
/// default_tooltip_positioner.rs).
fn draw_tooltip(
    batch: &mut Batch,
    assets: &GuiAssets,
    name: &str,
    cursor: (f64, f64),
    gw: f32,
    gh: f32,
) {
    use crate::net::minecraft::client::gui::screens::inventory::tooltip::{
        default_tooltip_positioner, tooltip_render_util as tru,
    };
    let tw = assets.font.width(name);
    let (tx, ty) = default_tooltip_positioner::position_tooltip(
        gw as i32,
        gh as i32,
        cursor.0 as i32,
        cursor.1 as i32,
        tw,
        9,
    );
    let (bx, by, bw, bh) = tru::background_rect(tx, ty, tw, 9);
    batch.nine_slice(
        tru::BACKGROUND_SPRITE,
        bx as f32,
        by as f32,
        bw as f32,
        bh as f32,
        tru::SPRITE_SIZE as f32,
        tru::SPRITE_SIZE as f32,
        tru::BACKGROUND_BORDER as f32,
        tru::BACKGROUND_BORDER as f32,
        tru::BACKGROUND_BORDER as f32,
        tru::BACKGROUND_BORDER as f32,
    );
    batch.nine_slice(
        tru::FRAME_SPRITE,
        bx as f32,
        by as f32,
        bw as f32,
        bh as f32,
        tru::SPRITE_SIZE as f32,
        tru::SPRITE_SIZE as f32,
        tru::FRAME_BORDER as f32,
        tru::FRAME_BORDER as f32,
        tru::FRAME_BORDER as f32,
        tru::FRAME_BORDER as f32,
    );
    batch.text(assets, name, tx as f32, ty as f32, 1.0, [1.0; 4], true);
}

/// ARGB int (OG fillGradient colours) to RGBA floats.
fn argb(v: i32) -> [f32; 4] {
    let u = v as u32;
    [
        ((u >> 16) & 0xff) as f32 / 255.0,
        ((u >> 8) & 0xff) as f32 / 255.0,
        (u & 0xff) as f32 / 255.0,
        ((u >> 24) & 0xff) as f32 / 255.0,
    ]
}

/// G5 tab button: OG tab sprite + item-model icon
/// (ItemTabButton draws the icon ItemStack through
/// GuiGraphicsExtractor.item: block tab icons are
/// isometric display.gui models, generated tab icons
/// flat sprites, chest tab icon is the isometric
/// special entity model).
fn draw_tab_button(
    batch: &mut Batch,
    layout: &crate::net::minecraft::client::gui::screens::inventory::abstract_container_screen::ContainerLayout,
    tab_index: usize,
    selected: bool,
) {
    use crate::net::minecraft::client::gui::screens::inventory::creative_mode_inventory_screen as creative;
    use crate::net::minecraft::world::item::creative_mode_tabs::TABS;
    let (x, y, w, h) = creative::tab_rect(layout, tab_index);
    // Sprite names are built per tab; leak is bounded
    // (28 names, once per frame draw list lifetime is
    // the batch) — instead match to static names.
    let sprite: &'static str = tab_sprite_static(tab_index, selected);
    batch.sprite(sprite, x as f32, y as f32, w as f32, h as f32);
    let (ix, iy) = creative::tab_icon_pos(layout, tab_index);
    let icon = TABS[tab_index].icon_texture;
    if let Some(kind) =
        crate::net::minecraft::client::gui::screens::inventory::inventory_screen::tab_icon_kind(
            icon,
        )
    {
        for face in crate::net::minecraft::client::gui::gui_graphics_extractor::icon_faces_for_kind(
            Some(kind),
            ix as f32,
            iy as f32,
            16.0,
        ) {
            batch.tex_quad_tinted(face.texture, face.corners, face.color);
        }
    } else {
        batch.sprite(icon, ix as f32, iy as f32, 16.0, 16.0);
    }
}

fn tab_sprite_static(tab_index: usize, selected: bool) -> &'static str {
    use crate::net::minecraft::world::item::creative_mode_tabs::TABS;
    let tab = &TABS[tab_index];
    let index = tab.column.clamp(0, 6) + 1;
    match (tab.row, selected, index) {
        (crate::net::minecraft::world::item::creative_mode_tab__row::Row::Top, true, 1) => {
            "container/creative_inventory/tab_top_selected_1"
        }
        (crate::net::minecraft::world::item::creative_mode_tab__row::Row::Top, true, 2) => {
            "container/creative_inventory/tab_top_selected_2"
        }
        (crate::net::minecraft::world::item::creative_mode_tab__row::Row::Top, true, 3) => {
            "container/creative_inventory/tab_top_selected_3"
        }
        (crate::net::minecraft::world::item::creative_mode_tab__row::Row::Top, true, 4) => {
            "container/creative_inventory/tab_top_selected_4"
        }
        (crate::net::minecraft::world::item::creative_mode_tab__row::Row::Top, true, 5) => {
            "container/creative_inventory/tab_top_selected_5"
        }
        (crate::net::minecraft::world::item::creative_mode_tab__row::Row::Top, true, 6) => {
            "container/creative_inventory/tab_top_selected_6"
        }
        (crate::net::minecraft::world::item::creative_mode_tab__row::Row::Top, true, _) => {
            "container/creative_inventory/tab_top_selected_7"
        }
        (crate::net::minecraft::world::item::creative_mode_tab__row::Row::Top, false, 1) => {
            "container/creative_inventory/tab_top_unselected_1"
        }
        (crate::net::minecraft::world::item::creative_mode_tab__row::Row::Top, false, 2) => {
            "container/creative_inventory/tab_top_unselected_2"
        }
        (crate::net::minecraft::world::item::creative_mode_tab__row::Row::Top, false, 3) => {
            "container/creative_inventory/tab_top_unselected_3"
        }
        (crate::net::minecraft::world::item::creative_mode_tab__row::Row::Top, false, 4) => {
            "container/creative_inventory/tab_top_unselected_4"
        }
        (crate::net::minecraft::world::item::creative_mode_tab__row::Row::Top, false, 5) => {
            "container/creative_inventory/tab_top_unselected_5"
        }
        (crate::net::minecraft::world::item::creative_mode_tab__row::Row::Top, false, 6) => {
            "container/creative_inventory/tab_top_unselected_6"
        }
        (crate::net::minecraft::world::item::creative_mode_tab__row::Row::Top, false, _) => {
            "container/creative_inventory/tab_top_unselected_7"
        }
        (_, true, 1) => "container/creative_inventory/tab_bottom_selected_1",
        (_, true, 2) => "container/creative_inventory/tab_bottom_selected_2",
        (_, true, 3) => "container/creative_inventory/tab_bottom_selected_3",
        (_, true, 4) => "container/creative_inventory/tab_bottom_selected_4",
        (_, true, 5) => "container/creative_inventory/tab_bottom_selected_5",
        (_, true, 6) => "container/creative_inventory/tab_bottom_selected_6",
        (_, true, _) => "container/creative_inventory/tab_bottom_selected_7",
        (_, false, 1) => "container/creative_inventory/tab_bottom_unselected_1",
        (_, false, 2) => "container/creative_inventory/tab_bottom_unselected_2",
        (_, false, 3) => "container/creative_inventory/tab_bottom_unselected_3",
        (_, false, 4) => "container/creative_inventory/tab_bottom_unselected_4",
        (_, false, 5) => "container/creative_inventory/tab_bottom_unselected_5",
        (_, false, 6) => "container/creative_inventory/tab_bottom_unselected_6",
        (_, false, _) => "container/creative_inventory/tab_bottom_unselected_7",
    }
}

/// G5 slot icon: starter flat icons + paper placeholder.
fn creative_item_icon(item_id: i32) -> Option<&'static str> {
    use crate::net::minecraft::client::gui::screens::inventory::creative_mode_inventory_screen::PAPER_ITEM_ID;
    if item_id == PAPER_ITEM_ID {
        return Some("item/paper");
    }
    crate::net::minecraft::client::gui::screens::inventory::inventory_screen::item_icon(item_id)
}

/// Menu status line: OG has no persistent status text on
/// select/create/edit screens (toasts only); McRust shows
/// only real failures, never "world saved" strays.
fn status_is_error(status: &str) -> bool {
    let s = status.to_ascii_lowercase();
    s.contains("fail")
        || s.contains("error")
        || s.contains("unavailable")
        || s.contains("corrupted")
}

/// Word wrap to a gui-unit width (MultiLineTextWidget
/// subset, maxRows 15 applied by caller layout).
fn wrap_lines(assets: &GuiAssets, text: &str, max_width: i32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        let candidate = if current.is_empty() {
            word.to_string()
        } else {
            format!("{current} {word}")
        };
        if assets.font.width(&candidate) > max_width && !current.is_empty() {
            lines.push(current);
            current = word.to_string();
        } else {
            current = candidate;
        }
    }
    if !current.is_empty() || lines.is_empty() {
        lines.push(current);
    }
    lines.truncate(15);
    lines
}

/// Epoch millis -> "YYYY-MM-DD" (OG DATE_FORMAT is a
/// locale SHORT date in the device timezone; no timezone
/// database in the zero-crate base, so UTC ISO date is the
/// stated substitute).
fn format_last_played(millis: i64) -> String {
    if millis <= 0 {
        return String::new();
    }
    let secs = millis / 1000;
    let days = secs.div_euclid(86_400);
    let day_secs = secs.rem_euclid(86_400);
    // Civil-from-days algorithm (Howard Hinnant).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    let _ = day_secs;
    format!("{year:04}-{m:02}-{d:02}")
}

// ---- G6 download / bootstrap progress screen ----

/// Text backend for the progress screen: OG ascii font
/// once extracted assets exist, own tiny monospace font
/// before the first download completes.
enum TextMode<'a> {
    Og(&'a GuiAssets),
    Tiny,
}

impl TextMode<'_> {
    fn width(&self, text: &str, scale: f32) -> f32 {
        match self {
            TextMode::Og(assets) => assets.font.width(text) as f32 * scale,
            TextMode::Tiny => text.chars().count() as f32 * download::CHAR_W * scale,
        }
    }
    fn draw(&self, batch: &mut Batch, text: &str, x: f32, y: f32, scale: f32, color: [f32; 4]) {
        match self {
            TextMode::Og(assets) => batch.text(assets, text, x, y, scale, color, true),
            TextMode::Tiny => batch.tiny_text(text, x, y, scale, color, true),
        }
    }
    fn draw_centered(
        &self,
        batch: &mut Batch,
        text: &str,
        cx: f32,
        y: f32,
        scale: f32,
        color: [f32; 4],
    ) {
        let w = self.width(text, scale);
        self.draw(batch, text, cx - w / 2.0, y, scale, color);
    }
}

fn line_color(kind: LineKind) -> [f32; 4] {
    match kind {
        LineKind::Info => [0.85, 0.85, 0.85, 1.0],
        LineKind::Ok => [0.49, 0.91, 0.53, 1.0],
        LineKind::Warn => [1.0, 0.84, 0.37, 1.0],
        LineKind::Error => [1.0, 0.42, 0.42, 1.0],
    }
}

/// Shared progress-screen composition (background drawn
/// by caller): title, terminal log panel (auto-scrolled
/// to newest, capped), OG-style bordered progress bar
/// (real fraction only; indeterminate = empty track),
/// status line with real percent/MB/speed, footer.
fn build_progress_batch(batch: &mut Batch, state: &ProgressLog, mode: TextMode, footer: &str) {
    let (gw, gh) = (batch.gui_w, batch.gui_h);
    let lay = download::layout(gw, gh);
    mode.draw_centered(batch, &state.title, gw / 2.0, lay.title_y, 2.0, [1.0; 4]);
    // Log panel: translucent black + light border.
    batch.rect(
        lay.panel_x,
        lay.panel_y,
        lay.panel_w,
        lay.panel_h,
        [0.0, 0.0, 0.0, 0.55],
    );
    let border = [0.65, 0.65, 0.65, 0.9];
    batch.rect(lay.panel_x, lay.panel_y, lay.panel_w, 1.0, border);
    batch.rect(
        lay.panel_x,
        lay.panel_y + lay.panel_h - 1.0,
        lay.panel_w,
        1.0,
        border,
    );
    batch.rect(lay.panel_x, lay.panel_y, 1.0, lay.panel_h, border);
    batch.rect(
        lay.panel_x + lay.panel_w - 1.0,
        lay.panel_y,
        1.0,
        lay.panel_h,
        border,
    );
    for (i, line) in state.visible_lines(lay.visible_lines).iter().enumerate() {
        let y = lay.log_y + i as f32 * download::LINE_H;
        let stamp = download::format_elapsed(line.elapsed_ms);
        mode.draw(batch, &stamp, lay.log_x, y, 1.0, [0.55, 0.65, 0.55, 1.0]);
        let stamp_w = mode.width(&stamp, 1.0) + 4.0;
        let max_chars = lay
            .max_chars
            .saturating_sub(stamp.chars().count() + 1)
            .max(8);
        let text = download::truncate_line(&line.text, max_chars);
        mode.draw(
            batch,
            &text,
            lay.log_x + stamp_w,
            y,
            1.0,
            line_color(line.kind),
        );
    }
    // Progress bar: white border, dark track, green fill
    // at the real fraction. Indeterminate phases leave
    // the track empty (labelled by the status line).
    batch.rect(
        lay.bar_x,
        lay.bar_y,
        lay.bar_w,
        lay.bar_h,
        [0.9, 0.9, 0.9, 1.0],
    );
    batch.rect(
        lay.bar_x + 1.0,
        lay.bar_y + 1.0,
        lay.bar_w - 2.0,
        lay.bar_h - 2.0,
        [0.12, 0.12, 0.12, 1.0],
    );
    if let Some(fraction) = state.bar_fraction() {
        let fill_w = (lay.bar_w - 2.0) * fraction.clamp(0.0, 1.0);
        if fill_w > 0.0 {
            batch.rect(
                lay.bar_x + 1.0,
                lay.bar_y + 1.0,
                fill_w,
                lay.bar_h - 2.0,
                [0.37, 0.72, 0.23, 1.0],
            );
        }
        if let Some(pct) = state.percent() {
            mode.draw_centered(
                batch,
                &format!("{pct}%"),
                gw / 2.0,
                lay.bar_y + 1.0,
                1.0,
                [1.0; 4],
            );
        }
    }
    let status_color = if state.error.is_some() {
        line_color(LineKind::Error)
    } else {
        [0.9, 0.9, 0.9, 1.0]
    };
    mode.draw_centered(
        batch,
        &state.status_line(),
        gw / 2.0,
        lay.status_y,
        1.0,
        status_color,
    );
    if !footer.is_empty() {
        mode.draw(
            batch,
            footer,
            4.0,
            lay.footer_y,
            1.0,
            [0.75, 0.75, 0.75, 1.0],
        );
    }
}

impl GuiRenderer {
    /// G6 download screen with OG assets (cached-assets
    /// relaunch, post-extract, generating): OG
    /// menu_background/dirt tiling darkened + OG font.
    pub fn draw_download(
        &self,
        assets: &GuiAssets,
        state: &ProgressLog,
        pixel_w: i32,
        pixel_h: i32,
        gui_scale_option: i32,
    ) {
        let scale = gui_scale_factor(pixel_w, pixel_h, gui_scale_option);
        let mut batch = Batch::new(pixel_w, pixel_h, scale);
        unsafe {
            glViewport(0, 0, pixel_w, pixel_h);
            glClearColor(0.0, 0.0, 0.0, 1.0);
            glClear(GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT);
        }
        self.menu_background(&mut batch, false, 0);
        build_progress_batch(
            &mut batch,
            state,
            TextMode::Og(assets),
            concat!(
                "McRust ",
                env!("CARGO_PKG_VERSION"),
                " - first-launch setup"
            ),
        );
        self.flush(batch);
    }
}

/// Jayson-ordered world icon capture (genuine platform
/// code; OG 26.4.1 loads icon.png but has no capture call):
/// GLES readback of the just-drawn world frame (called
/// before the GUI overlay), centre-crop + downscale to the
/// OG 64x64 FaviconTexture size, own PNG encoder, written
/// to <world>/icon.png. GL rows are bottom-up; flipped here.
pub fn capture_world_icon(
    pixel_w: i32,
    pixel_h: i32,
    world_dir: &std::path::Path,
) -> Result<(), String> {
    use crate::net::minecraft::client::gui::screens::favicon_texture;
    if pixel_w <= 0 || pixel_h <= 0 {
        return Err("icon capture: bad surface size".into());
    }
    let mut rgba = vec![0u8; (pixel_w * pixel_h * 4) as usize];
    unsafe {
        glPixelStorei(GL_PACK_ALIGNMENT, 1);
        glReadPixels(
            0,
            0,
            pixel_w,
            pixel_h,
            GL_RGBA,
            GL_UNSIGNED_BYTE,
            rgba.as_mut_ptr() as *mut c_void,
        );
    }
    // Flip bottom-up GL rows to top-first.
    let row = pixel_w as usize * 4;
    let mut flipped = vec![0u8; rgba.len()];
    for y in 0..pixel_h as usize {
        let src = y * row;
        let dst = (pixel_h as usize - 1 - y) * row;
        flipped[dst..dst + row].copy_from_slice(&rgba[src..src + row]);
    }
    let icon = favicon_texture::to_icon_rgba(&flipped, pixel_w as u32, pixel_h as u32)
        .ok_or("icon capture: downscale failed")?;
    let png = crate::platform::png::encode_png_rgba(
        favicon_texture::WIDTH,
        favicon_texture::HEIGHT,
        &icon,
    )?;
    std::fs::write(world_dir.join("icon.png"), png).map_err(|e| format!("icon capture write: {e}"))
}

/// G6 bootstrap renderer for before the first download
/// completes: procedural dirt-brown fallback tile
/// (own pixels, darkened like the OG menu background)
/// + own tiny monospace font. No OG asset is claimed.
pub struct BootstrapRenderer {
    tex_program: c_uint,
    col_program: c_uint,
    dirt_tex: c_uint,
    font_tex: c_uint,
    generation: u64,
}

impl BootstrapRenderer {
    pub fn upload(generation: u64) -> Result<Self, String> {
        let (dw, dh, dirt) = download::procedural_dirt_rgba();
        let dirt_tex = upload_texture(
            &GuiTexture {
                name: "fallback_dirt",
                width: dw,
                height: dh,
                rgba: dirt,
            },
            false,
            true,
        );
        let (fw, fh, font) = download::tiny_font_atlas();
        let font_tex = upload_texture(
            &GuiTexture {
                name: "tinyfont",
                width: fw,
                height: fh,
                rgba: font,
            },
            false,
            false,
        );
        Ok(Self {
            tex_program: program(VERT_TEX, FRAG_TEX)?,
            col_program: program(VERT_COL, FRAG_COL)?,
            dirt_tex,
            font_tex,
            generation,
        })
    }
    pub fn generation(&self) -> u64 {
        self.generation
    }
    pub fn draw(&self, state: &ProgressLog, pixel_w: i32, pixel_h: i32) {
        let scale = gui_scale_factor(pixel_w, pixel_h, 0);
        let mut batch = Batch::new(pixel_w, pixel_h, scale);
        let (gw, gh) = (batch.gui_w, batch.gui_h);
        unsafe {
            glViewport(0, 0, pixel_w, pixel_h);
            glClearColor(0.0, 0.0, 0.0, 1.0);
            glClear(GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT);
        }
        // Procedural fallback tiling, darkened with the
        // same 0.55 tint as the OG menu background.
        batch.tex_rect(
            "fallback_dirt",
            0.0,
            0.0,
            gw,
            gh,
            0.0,
            0.0,
            gw / 32.0,
            gh / 32.0,
            [0.55, 0.55, 0.55, 1.0],
        );
        batch.rect(0.0, 0.0, gw, gh, [0.0, 0.0, 0.0, 0.25]);
        build_progress_batch(
            &mut batch,
            state,
            TextMode::Tiny,
            concat!(
                "McRust ",
                env!("CARGO_PKG_VERSION"),
                " - first-launch setup"
            ),
        );
        flush_batch(
            batch,
            self.tex_program,
            self.col_program,
            &|name| match name {
                "fallback_dirt" => Some(self.dirt_tex),
                "tinyfont" => Some(self.font_tex),
                _ => None,
            },
        );
    }
}

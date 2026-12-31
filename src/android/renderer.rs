//! GLES 3.0 world renderer (Android only, raw FFI, zero
//! crates). Draws SectionCompiler meshes (solid/cutout/
//! translucent) with a texture-array atlas of official
//! starter textures decoded from the verified client JAR
//! at runtime (nothing proprietary bundled), plus G7
//! dynamic textured quads (sky/player/hand/shadow/held
//! items) from 2D runtime textures. G7 shaders implement
//! OG fog.glsl (environmental spherical + render-distance
//! cylindrical, non-improved path) and lightmap.fsh
//! (sample clamp/decode, brightness curve, sky/block
//! terms, parabolic block tint, notGamma gamma mix) as
//! uniforms; vertex colour carries AO/directional shade
//! only, smooth light travels in UV2. Device rendering
//! is unverified until Jayson runs the APK on the G96.

#![cfg(target_os = "android")]

use std::collections::HashMap;
use std::ffi::{c_char, c_float, c_int, c_uint, c_void, CString};
use std::path::Path;
use std::rc::Rc;

use crate::net::minecraft::client::camera::Camera;
use crate::net::minecraft::client::renderer::block::block_state_model_set::BlockStateModelSet;
use crate::net::minecraft::client::renderer::chunk::chunk_section_layer::ChunkSectionLayer;
use crate::net::minecraft::client::renderer::chunk::section_compiler::{
    SectionCompiler, SectionMesh,
};
use crate::net::minecraft::client::renderer::fog::fog_data::FogData;
use crate::net::minecraft::client::renderer::state::lightmap_render_state::LightmapRenderState;
use crate::net::minecraft::world::level::chunk_pos::ChunkPos;
use crate::platform::client_data::{extract_client_data, is_extracted, STARTER_BLOCKS};
use crate::platform::day_cycle::DayCycle;
use crate::platform::png::decode_png;
use crate::platform::render_math::{BlendMode, DynamicQuad};
use crate::platform::world::{PlayableWorld, PLAYABLE_RADIUS};

/// Former C5 proof seed; C8 menu owns seed choice now.
/// OG EntityTypes.PLAYER eyeHeight(1.62F), sized(0.6F, 1.8F).
pub const EYE_HEIGHT: f32 = 1.62;
/// OG overworld sky_color #78a7ff.
pub const SKY_CLEAR: (f32, f32, f32, f32) = (0x78 as f32 / 255.0, 0xa7 as f32 / 255.0, 1.0, 1.0);

const GL_COLOR_BUFFER_BIT: c_uint = 0x4000;
const GL_DEPTH_BUFFER_BIT: c_uint = 0x0100;
const GL_DEPTH_TEST: c_uint = 0x0B71;
const GL_LEQUAL: c_uint = 0x0203;
const GL_CULL_FACE: c_uint = 0x0B44;
const GL_BLEND: c_uint = 0x0BE2;
const GL_SRC_ALPHA: c_uint = 0x0302;
const GL_ONE_MINUS_SRC_ALPHA: c_uint = 0x0303;
const GL_ONE: c_uint = 0x0001;
const GL_ZERO: c_uint = 0x0000;
const GL_DST_COLOR: c_uint = 0x0306;
const GL_SRC_COLOR: c_uint = 0x0300;
const GL_POLYGON_OFFSET_FILL: c_uint = 0x8037;
const GL_TEXTURE_2D_ARRAY: c_uint = 0x8C1A;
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
const GL_CLAMP_TO_EDGE: c_int = 0x812F;
const GL_ARRAY_BUFFER: c_uint = 0x8892;
const GL_ELEMENT_ARRAY_BUFFER: c_uint = 0x8893;
const GL_STATIC_DRAW: c_uint = 0x88E4;
const GL_FLOAT: c_uint = 0x1406;
const GL_UNSIGNED_INT: c_uint = 0x1405;
const GL_TRIANGLES: c_uint = 0x0004;
const GL_VERTEX_SHADER: c_uint = 0x8B31;
const GL_FRAGMENT_SHADER: c_uint = 0x8B30;
const GL_COMPILE_STATUS: c_uint = 0x8B81;
const GL_LINK_STATUS: c_uint = 0x8B82;

#[link(name = "GLESv3")]
extern "C" {
    fn glClearColor(r: f32, g: f32, b: f32, a: f32);
    fn glClear(mask: c_uint);
    fn glViewport(x: c_int, y: c_int, w: c_int, h: c_int);
    fn glEnable(cap: c_uint);
    fn glDisable(cap: c_uint);
    fn glBlendFunc(s: c_uint, d: c_uint);
    fn glBlendFuncSeparate(s_rgb: c_uint, d_rgb: c_uint, s_a: c_uint, d_a: c_uint);
    fn glPolygonOffset(factor: f32, units: f32);
    fn glDepthMask(flag: u8);
    fn glDepthFunc(func: c_uint);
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
    fn glUniformMatrix4fv(loc: c_int, count: c_int, transpose: u8, value: *const c_float);
    fn glUniform1i(loc: c_int, value: c_int);
    fn glUniform1f(loc: c_int, value: f32);
    fn glUniform3f(loc: c_int, x: f32, y: f32, z: f32);
    fn glUniform4f(loc: c_int, x: f32, y: f32, z: f32, w: f32);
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
    fn glGenTextures(n: c_int, textures: *mut c_uint);
    fn glBindTexture(target: c_uint, texture: c_uint);
    fn glActiveTexture(texture: c_uint);
    fn glTexImage3D(
        target: c_uint,
        level: c_int,
        internal: c_int,
        w: c_int,
        h: c_int,
        depth: c_int,
        border: c_int,
        format: c_uint,
        kind: c_uint,
        pixels: *const c_void,
    );
    fn glTexSubImage3D(
        target: c_uint,
        level: c_int,
        x: c_int,
        y: c_int,
        z: c_int,
        w: c_int,
        h: c_int,
        depth: c_int,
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
    fn glDrawElements(mode: c_uint, count: c_int, kind: c_uint, indices: *const c_void);
    fn glDrawArrays(mode: c_uint, first: c_int, count: c_int);
    fn glDeleteBuffers(n: c_int, buffers: *const c_uint);
    fn glDeleteVertexArrays(n: c_int, arrays: *const c_uint);
    fn glDeleteTextures(n: c_int, textures: *const c_uint);
    fn glDeleteProgram(program: c_uint);
}

const LIGHTMAP_FOG_GLSL: &str = "\
uniform vec4 u_fog_color;\n\
uniform float u_fog_env_start;\n\
uniform float u_fog_env_end;\n\
uniform float u_fog_render_start;\n\
uniform float u_fog_render_end;\n\
uniform float u_apply_fog;\n\
uniform float u_apply_lightmap;\n\
uniform float u_block_factor;\n\
uniform float u_sky_factor;\n\
uniform vec3 u_sky_light_color;\n\
uniform vec3 u_ambient_color;\n\
uniform vec3 u_block_tint;\n\
uniform float u_brightness;\n\
float decode_level(float coord){ float c=clamp(coord+0.5/16.0,0.5/16.0,15.5/16.0); return floor(c*16.0)/15.0; }\n\
float get_brightness(float level){ return level/(4.0-3.0*level); }\n\
vec3 not_gamma(vec3 color){ vec3 c=clamp(color,0.0,1.0); float m=max(c.r,max(c.g,c.b)); if(m<=0.0) return c; float scaled=1.0-pow(1.0-m,4.0); return c*(scaled/m); }\n\
vec3 lightmap_color(vec2 light){ float block_level=decode_level(light.x); float sky_level=decode_level(light.y); float block_b=get_brightness(block_level)*u_block_factor; float sky_b=get_brightness(sky_level)*u_sky_factor; vec3 color=max(u_ambient_color, vec3(0.0)); color+=u_sky_light_color*sky_b; float parabolic=pow(2.0*block_level-1.0,2.0); vec3 block_color=mix(u_block_tint, vec3(1.0), 0.9*parabolic); color+=block_color*block_b; color=clamp(color,0.0,1.0); return mix(color, not_gamma(color), clamp(u_brightness,0.0,1.0)); }\n\
float linear_fog_value(float distance, float start, float end){ if(distance<=start) return 0.0; if(distance>=end) return 1.0; return (distance-start)/(end-start); }\n\
vec4 apply_fog(vec4 color, vec3 rel){ float env=linear_fog_value(length(rel), u_fog_env_start, u_fog_env_end); float render=linear_fog_value(max(length(rel.xz), abs(rel.y)), u_fog_render_start, u_fog_render_end); float value=max(env,render)*u_fog_color.a*u_apply_fog; return vec4(mix(color.rgb, u_fog_color.rgb, value), color.a); }\n";

const VERT_SRC: &str = "#version 300 es\n\
layout(location=0) in vec3 a_pos;\n\
layout(location=1) in vec3 a_uv;\n\
layout(location=2) in vec4 a_color;\n\
layout(location=3) in vec2 a_light;\n\
uniform mat4 u_vp;\n\
uniform vec3 u_camera_pos;\n\
out vec3 v_uv;\n\
out vec4 v_color;\n\
out vec2 v_light;\n\
out vec3 v_rel;\n\
void main(){ v_uv=a_uv; v_color=a_color; v_light=a_light; v_rel=a_pos-u_camera_pos; gl_Position=u_vp*vec4(a_pos,1.0); }\n";

fn frag_src() -> String {
    format!(
        "#version 300 es\nprecision mediump float;\nprecision mediump sampler2DArray;\nuniform sampler2DArray u_atlas;\nuniform float u_alpha_cutoff;\nin vec3 v_uv;\nin vec4 v_color;\nin vec2 v_light;\nin vec3 v_rel;\nout vec4 frag;\n{}\nvoid main(){{ vec4 tex=texture(u_atlas, v_uv); vec3 light=mix(vec3(1.0), lightmap_color(v_light), u_apply_lightmap); vec4 c=vec4(tex.rgb*v_color.rgb*light, tex.a*v_color.a); if(c.a<u_alpha_cutoff) discard; frag=apply_fog(c, v_rel); }}\n",
        LIGHTMAP_FOG_GLSL
    )
}

const DYNAMIC_VERT: &str = "#version 300 es\n\
layout(location=0) in vec3 a_pos;\n\
layout(location=1) in vec2 a_uv;\n\
layout(location=2) in vec4 a_color;\n\
layout(location=3) in vec2 a_light;\n\
layout(location=4) in vec4 a_overlay;\n\
uniform mat4 u_vp;\n\
uniform vec3 u_camera_pos;\n\
out vec2 v_uv;\n\
out vec4 v_color;\n\
out vec2 v_light;\n\
out vec4 v_overlay;\n\
out vec3 v_rel;\n\
void main(){ v_uv=a_uv; v_color=a_color; v_light=a_light; v_overlay=a_overlay; v_rel=a_pos-u_camera_pos; gl_Position=u_vp*vec4(a_pos,1.0); }\n";

fn dynamic_frag_src() -> String {
    format!(
        "#version 300 es\nprecision mediump float;\nuniform sampler2D u_texture;\nuniform float u_alpha_cutoff;\nin vec2 v_uv;\nin vec4 v_color;\nin vec2 v_light;\nin vec4 v_overlay;\nin vec3 v_rel;\nout vec4 frag;\n{}\nvoid main(){{ vec4 tex=texture(u_texture, v_uv); vec3 light=mix(vec3(1.0), lightmap_color(v_light), u_apply_lightmap); vec4 c=vec4(tex.rgb*v_color.rgb*light, tex.a*v_color.a); c.rgb=mix(c.rgb, v_overlay.rgb, v_overlay.a); if(c.a<u_alpha_cutoff) discard; frag=apply_fog(c, v_rel); }}\n",
        LIGHTMAP_FOG_GLSL
    )
}

struct GpuSection {
    key: (i32, i32, i32),
    layer: ChunkSectionLayer,
    vao: c_uint,
    vbo: c_uint,
    ebo: c_uint,
    index_count: c_int,
    min: [f32; 3],
    max: [f32; 3],
}

pub struct WorldRenderer {
    program: c_uint,
    overlay_program: c_uint,
    dynamic_program: c_uint,
    atlas: c_uint,
    entity_textures: HashMap<String, c_uint>,
    sections: Vec<GpuSection>,
    /// C7: retained texture name -> atlas layer for remesh,
    /// crack, falling and hotbar icon uploads.
    layer_of: HashMap<String, usize>,
    pub camera: Camera,
    generation: u64,
    pub quad_count: usize,
    /// G2 gamma option (OG lightmap BrightnessFactor).
    pub brightness: f32,
    /// G7 fog + sky clear + lightmap state (per frame).
    pub fog: FogData,
    /// G9 animated texture frames + last uploaded frame
    /// index per texture.
    animated_textures: Vec<(String, Vec<Vec<u8>>, i32)>,
    animated_frame: HashMap<String, usize>,
    pub sky_color: [f32; 3],
    pub lightmap: LightmapRenderState,
    pub far_plane: f32,
    /// I2: celestial quads (sunrise fan, sun/moon, stars)
    /// set by the caller each frame and drawn inside
    /// draw() in OG SkyRenderer order: sky disc,
    /// sunrise, sun/moon/stars, sky occluder — before
    /// terrain, not depth-tested against it afterwards.
    pub sky_quads: Vec<DynamicQuad>,
}

fn compile_shader(kind: c_uint, src: &str) -> Result<c_uint, String> {
    let csrc = CString::new(src).map_err(|e| e.to_string())?;
    unsafe {
        let shader = glCreateShader(kind);
        let ptr = csrc.as_ptr();
        glShaderSource(shader, 1, &ptr, std::ptr::null());
        glCompileShader(shader);
        let mut ok: c_int = 0;
        glGetShaderiv(shader, GL_COMPILE_STATUS, &mut ok);
        if ok == 0 {
            return Err("shader compile failed".into());
        }
        Ok(shader)
    }
}

fn colormap_tint(data_root: &Path, name: &str) -> Result<[f32; 3], String> {
    colormap_tint_at(data_root, name, 0.8, 0.4)
}

fn colormap_tint_at(
    data_root: &Path,
    name: &str,
    temperature: f64,
    downfall: f64,
) -> Result<[f32; 3], String> {
    // OG ColorMapColorUtil.get: rain*=temp;
    // x=(1-temp)*255; y=(1-rain)*255; index=y<<8|x.
    let path = data_root.join(format!("assets/minecraft/textures/colormap/{name}.png"));
    let bytes = std::fs::read(&path).map_err(|e| format!("colormap {name}: {e}"))?;
    let img = decode_png(&bytes)?;
    if img.width != 256 || img.height != 256 {
        return Err(format!("colormap {name} is {}x{}", img.width, img.height));
    }
    let (temp, rain) = (temperature, downfall * temperature);
    let x = ((1.0 - temp) * 255.0) as usize;
    let y = ((1.0 - rain) * 255.0) as usize;
    let i = (y * 256 + x) * 4;
    Ok([
        img.rgba[i] as f32 / 255.0,
        img.rgba[i + 1] as f32 / 255.0,
        img.rgba[i + 2] as f32 / 255.0,
    ])
}

/// G8 per-biome tint resolver: colormap sample at the biome's
/// clamped temperature/downfall (OG ColorMapColorUtil), then
/// biome overrides + grass colour modifier (swamp is
/// position-dependent). Colormaps decoded once from the
/// extracted JAR textures.
fn biome_tint_resolver(
    data_root: &Path,
    biomes: Rc<Vec<crate::net::minecraft::world::level::biome::biome::Biome>>,
) -> Result<
    crate::net::minecraft::client::renderer::chunk::section_compiler::BiomeTintResolver,
    String,
> {
    let load = |name: &str| -> Result<Vec<u8>, String> {
        let path = data_root.join(format!("assets/minecraft/textures/colormap/{name}.png"));
        let bytes = std::fs::read(&path).map_err(|e| format!("colormap {name}: {e}"))?;
        let img = decode_png(&bytes)?;
        if img.width != 256 || img.height != 256 {
            return Err(format!("colormap {name} is {}x{}", img.width, img.height));
        }
        Ok(img.rgba)
    };
    let grass_map = load("grass")?;
    let foliage_map = load("foliage")?;
    let dry_foliage_map = load("dry_foliage")?;
    let sample = |map: &[u8], temperature: f64, downfall: f64| -> i32 {
        let rain = downfall * temperature;
        let x = ((1.0 - temperature) * 255.0) as usize;
        let y = ((1.0 - rain) * 255.0) as usize;
        let i = (y * 256 + x) * 4;
        ((map[i] as i32) << 16) | ((map[i + 1] as i32) << 8) | map[i + 2] as i32 | -16777216
    };
    let to_rgb = |argb: i32| -> [f32; 3] {
        [
            ((argb >> 16) & 0xFF) as f32 / 255.0,
            ((argb >> 8) & 0xFF) as f32 / 255.0,
            (argb & 0xFF) as f32 / 255.0,
        ]
    };
    // Precompute per-biome colormap samples.
    let samples: Vec<(i32, i32, i32)> = biomes
        .iter()
        .map(|biome| {
            let (temp, rain) = biome.colormap_temp_rain();
            (
                sample(&grass_map, temp, rain),
                sample(&foliage_map, temp, rain),
                sample(&dry_foliage_map, temp, rain),
            )
        })
        .collect();
    Ok(Rc::new(move |biome_id: i32, x: i32, z: i32| {
        let index = (biome_id as usize).min(biomes.len() - 1);
        let biome = &biomes[index];
        let (grass_sample, foliage_sample, dry_sample) = samples[index];
        (
            to_rgb(biome.get_grass_color(x as f64, z as f64, grass_sample)),
            to_rgb(biome.get_foliage_color(foliage_sample)),
            to_rgb(biome.get_water_color()),
            to_rgb(biome.get_dry_foliage_color(dry_sample)),
        )
    }))
}

/// Prepared (CPU-side) world + meshes + texture pixels, built on the
/// download thread; GPU upload happens on the GL thread.
pub struct PreparedWorld {
    pub meshes: Vec<((i32, i32, i32), SectionMesh)>,
    pub textures: Vec<(String, Vec<u8>)>, // name -> 16x16 RGBA
    /// G9 animated atlas textures: name, frames (32x32
    /// RGBA), frametime ticks (mcmeta). Water still
    /// frametime 2, flow frametime 1. H fix: the atlas
    /// layer is 32x32 so flow sprites keep their native
    /// OG 32x32 resolution (FluidRenderer UV window is
    /// the centre half = 16 texels); downscaling flow to
    /// 16 then windowing to 8 texels made the diagonal
    /// pattern huge/stretched (Jayson shot). 16x16
    /// textures upscale nearest x2 in upload.
    pub animated_textures: Vec<(String, Vec<Vec<u8>>, i32)>,
    /// G7 2D runtime textures: name, width, height, RGBA.
    pub entity_textures: Vec<(String, u32, u32, Vec<u8>)>,
    pub day_cycle: DayCycle,
    pub camera: Camera,
    pub status: String,
    /// C6: retained for player physics/collision.
    pub world: PlayableWorld,
    /// C7: retained mesher for edit remeshing.
    pub compiler: SectionCompiler,
    pub spawn: (i32, i32, i32),
}

// SAFETY: PreparedWorld is only ever accessed under the
// PREPARED Mutex (created on download thread, read on GL
// thread); the Rc inside PlayableWorld is never cloned or
// dropped concurrently.
unsafe impl Send for PreparedWorld {}
unsafe impl Sync for PreparedWorld {}

/// Verify + extract OG data if needed; returns data root.
/// C8: menu assets load from here before any world exists.
pub fn ensure_extracted(
    cache_dir: &Path,
    jar_path: &Path,
    jar_sha1: &str,
    jar_size: u64,
    log: &mut dyn FnMut(&str),
) -> Result<std::path::PathBuf, String> {
    let data_root = cache_dir.join("client-data");
    if is_extracted(&data_root, jar_sha1) {
        log("extracted game data cache verified (marker matches client JAR)");
    } else {
        log("extracting starter game data from verified client JAR...");
        let jar_bytes = std::fs::read(jar_path).map_err(|e| format!("read client jar: {e}"))?;
        let report = extract_client_data(&jar_bytes, jar_sha1, jar_size, &data_root)?;
        crate::log_info!(
            "android.c5",
            "extracted {} OG data files ({} bytes) from verified client jar",
            report.files,
            report.bytes
        );
        log(&format!(
            "extracted {} files ({}) from client JAR",
            report.files,
            crate::platform::download::format_bytes(report.bytes)
        ));
    }
    Ok(data_root)
}

pub fn prepare_world(
    cache_dir: &Path,
    jar_path: &Path,
    jar_sha1: &str,
    jar_size: u64,
    seed: i64,
    radius: i32,
    progress: &mut dyn FnMut(f32, &str),
) -> Result<PreparedWorld, String> {
    prepare_world_with_saved(
        cache_dir, jar_path, jar_sha1, jar_size, seed, None, radius, None, true, progress,
    )
}

/// C9: generate from seed, overlay saved chunks, then mesh
/// the restored world (never mesh pre-overlay terrain).
#[allow(clippy::too_many_arguments)]
pub fn prepare_world_with_saved(
    cache_dir: &Path,
    jar_path: &Path,
    jar_sha1: &str,
    jar_size: u64,
    seed: i64,
    saved_world_dir: Option<&Path>,
    radius: i32,
    center_override: Option<ChunkPos>,
    ambient_occlusion: bool,
    progress: &mut dyn FnMut(f32, &str),
) -> Result<PreparedWorld, String> {
    let data_root = ensure_extracted(cache_dir, jar_path, jar_sha1, jar_size, &mut |s| {
        progress(0.01, s)
    })?;
    progress(0.02, "loading models");
    let read = |rel: &str| -> Option<String> { std::fs::read_to_string(data_root.join(rel)).ok() };
    let models = BlockStateModelSet::from_sources(
        &STARTER_BLOCKS,
        &|block| read(&format!("assets/minecraft/blockstates/{block}.json")),
        &|model| read(&format!("assets/minecraft/models/{model}.json")),
    )?;
    let mut textures = Vec::new();
    for name in models.texture_names() {
        let path = data_root.join(format!("assets/minecraft/textures/{name}.png"));
        let bytes = std::fs::read(&path)
            .map_err(|e| format!("starter texture {name} missing after extract: {e}"))?;
        let img = decode_png(&bytes)?;
        if img.width != 16 || img.height != 16 {
            return Err(format!(
                "texture {name} is {}x{}, expected 16x16",
                img.width, img.height
            ));
        }
        textures.push((name, img.rgba));
    }
    for stage in 0..10 {
        let name = format!("block/destroy_stage_{stage}");
        let path = data_root.join(format!("assets/minecraft/textures/{name}.png"));
        let bytes = std::fs::read(&path)
            .map_err(|e| format!("crack texture {name} missing after extract: {e}"))?;
        let img = decode_png(&bytes)?;
        if img.width != 16 || img.height != 16 {
            return Err(format!("texture {name} is {}x{}", img.width, img.height));
        }
        textures.push((name, img.rgba));
    }
    // G9/G10 water+lava animated textures + overlay +
    // bucket icons. Lava still mcmeta frametime 2 with
    // ping-pong frame list 0..19..1 (38 entries over 20
    // strip frames); lava flow frametime 3; fire_1
    // frametime 1 (animation {} default).
    let mut animated_textures: Vec<(String, Vec<Vec<u8>>, i32)> = Vec::new();
    for (name, frame_w, frametime) in [
        ("block/water_still", 16u32, 2i32),
        ("block/water_flow", 32u32, 1i32),
        ("block/lava_still", 16u32, 2i32),
        ("block/lava_flow", 32u32, 3i32),
        ("block/fire_1", 16u32, 1i32),
    ] {
        let path = data_root.join(format!("assets/minecraft/textures/{name}.png"));
        let bytes = std::fs::read(&path)
            .map_err(|e| format!("water texture {name} missing after extract: {e}"))?;
        let img = decode_png(&bytes)?;
        let frame_count = (img.height / frame_w) as usize;
        let mut frames: Vec<Vec<u8>> = Vec::new();
        for frame in 0..frame_count {
            let mut rgba = vec![0u8; 32 * 32 * 4];
            for y in 0..32usize {
                for x in 0..32usize {
                    // Nearest scale to the 32x32 atlas
                    // layer: flow frames native, still
                    // frames x2.
                    let sx = x * frame_w as usize / 32;
                    let sy = frame * frame_w as usize + y * frame_w as usize / 32;
                    let src = (sy * img.width as usize + sx) * 4;
                    let dst = (y * 32 + x) * 4;
                    rgba[dst..dst + 4].copy_from_slice(&img.rgba[src..src + 4]);
                }
            }
            frames.push(rgba);
        }
        textures.push((name.to_string(), frames[0].clone()));
        if name == "block/lava_still" {
            // mcmeta frames [0..19, 18..1] ping-pong.
            let mut sequence: Vec<Vec<u8>> = frames.clone();
            for index in (1..frames.len().saturating_sub(1)).rev() {
                sequence.push(frames[index].clone());
            }
            animated_textures.push((name.to_string(), sequence, frametime));
        } else {
            animated_textures.push((name.to_string(), frames, frametime));
        }
    }
    for name in [
        "block/water_overlay",
        "item/bucket",
        "item/water_bucket",
        "item/lava_bucket",
        // I2 held leaf_litter generated sprite (already
        // whitelisted in client_data.rs).
        "item/leaf_litter",
    ] {
        let path = data_root.join(format!("assets/minecraft/textures/{name}.png"));
        let bytes = std::fs::read(&path)
            .map_err(|e| format!("texture {name} missing after extract: {e}"))?;
        let img = decode_png(&bytes)?;
        if img.width != 16 || img.height != 16 {
            return Err(format!(
                "texture {name} is {}x{}, expected 16x16",
                img.width, img.height
            ));
        }
        textures.push((name.to_string(), img.rgba));
    }
    // G7 entity/sky/shadow textures + day timeline.
    let mut entity_textures = Vec::new();
    for name in [
        "entity/player/wide/steve",
        "entity/player/slim/steve",
        "environment/celestial/sun",
        "environment/celestial/moon/full_moon",
        "environment/celestial/moon/waning_gibbous",
        "environment/celestial/moon/third_quarter",
        "environment/celestial/moon/waning_crescent",
        "environment/celestial/moon/new_moon",
        "environment/celestial/moon/waxing_crescent",
        "environment/celestial/moon/first_quarter",
        "environment/celestial/moon/waxing_gibbous",
        "misc/shadow",
        // G9 underwater overlay texture.
        "misc/underwater",
    ] {
        let path = data_root.join(format!("assets/minecraft/textures/{name}.png"));
        let bytes = std::fs::read(&path)
            .map_err(|e| format!("entity texture {name} missing after extract: {e}"))?;
        let img = decode_png(&bytes)?;
        entity_textures.push((name.to_string(), img.width, img.height, img.rgba));
    }
    let day_text = std::fs::read_to_string(data_root.join("data/minecraft/timeline/day.json"))
        .map_err(|e| format!("day timeline missing after extract: {e}"))?;
    let day_cycle = DayCycle::from_json(&day_text)?;
    let initial_radius = radius.clamp(0, PLAYABLE_RADIUS);
    let mut world = PlayableWorld::build_with_progress_center(
        &data_root,
        seed,
        initial_radius,
        center_override,
        &mut |f, s| progress(0.05 + f * 0.8, s),
    )?;
    world.set_stream_radius(radius);
    if let Some(world_dir) = saved_world_dir {
        progress(0.87, "loading saved chunks");
        let applied = crate::platform::save::apply_saved_chunks(&mut world, world_dir)?;
        crate::log_info!("android.c9", "applied {applied} saved chunks");
    }
    progress(0.9, "meshing sections");
    let mut compiler = SectionCompiler::new(models, world.registries.clone());
    compiler.set_tints(
        colormap_tint(&data_root, "grass")?,
        colormap_tint(&data_root, "foliage")?,
    );
    compiler.set_biome_tints(biome_tint_resolver(&data_root, world.biomes().clone())?);
    compiler.set_ambient_occlusion(ambient_occlusion);
    // Held grass item tint: item definition temp 0.5,
    // downfall 1.0 (assets/minecraft/items/grass_block.json).
    compiler.set_item_grass_tint(colormap_tint_at(&data_root, "grass", 0.5, 1.0)?);
    let mut meshes = Vec::new();
    let mut quads = 0usize;
    let radius = initial_radius;
    let section_total = (2 * radius + 1) * (2 * radius + 1) * 24;
    let mut section_done = 0i32;
    for dz in -radius..=radius {
        for dx in -radius..=radius {
            let cx = world.center_chunk.x() + dx;
            let cz = world.center_chunk.z() + dz;
            for section_y in -4..20 {
                section_done += 1;
                if section_done % 60 == 0 || section_done == section_total {
                    progress(
                        0.9 + 0.09 * section_done as f32 / section_total as f32,
                        &format!("meshing section {section_done}/{section_total}"),
                    );
                }
                let mesh = compiler.compile_section(&world, cx, section_y, cz);
                if !mesh.quads.is_empty() {
                    quads += mesh.quads.len();
                    meshes.push(((cx, section_y, cz), mesh));
                }
            }
        }
    }
    let spawn = world.spawn;
    let camera = Camera {
        pos: [
            spawn.get_x() as f32 + 0.5,
            spawn.get_y() as f32 + EYE_HEIGHT,
            spawn.get_z() as f32 + 0.5,
        ],
        yaw_deg: 0.0,
        pitch_deg: 10.0,
        fov_deg: 70.0,
        ..Default::default()
    };
    let status = format!(
        "world ready: seed {seed}, spawn ({},{},{}), {} sections, {} quads, {} textures",
        spawn.get_x(),
        spawn.get_y(),
        spawn.get_z(),
        meshes.len(),
        quads,
        textures.len()
    );
    progress(1.0, "done");
    Ok(PreparedWorld {
        meshes,
        textures,
        animated_textures,
        entity_textures,
        day_cycle,
        camera,
        status,
        spawn: (spawn.get_x(), spawn.get_y(), spawn.get_z()),
        world,
        compiler,
    })
}

impl WorldRenderer {
    /// GPU upload; must be called on the GL thread with a current
    /// context. `generation` ties resources to the EGL context.
    pub fn upload(prepared: &PreparedWorld, generation: u64) -> Result<Self, String> {
        unsafe {
            let vs = compile_shader(GL_VERTEX_SHADER, VERT_SRC)?;
            let fs = compile_shader(GL_FRAGMENT_SHADER, &frag_src())?;
            let program = glCreateProgram();
            glAttachShader(program, vs);
            glAttachShader(program, fs);
            glLinkProgram(program);
            let mut ok: c_int = 0;
            glGetProgramiv(program, GL_LINK_STATUS, &mut ok);
            if ok == 0 {
                return Err("program link failed".into());
            }

            let mut atlas: c_uint = 0;
            glGenTextures(1, &mut atlas);
            glActiveTexture(GL_TEXTURE0);
            glBindTexture(GL_TEXTURE_2D_ARRAY, atlas);
            glTexImage3D(
                GL_TEXTURE_2D_ARRAY,
                0,
                GL_RGBA8 as c_int,
                32,
                32,
                prepared.textures.len() as c_int,
                0,
                GL_RGBA,
                GL_UNSIGNED_BYTE,
                std::ptr::null(),
            );
            let mut layer_of: HashMap<String, usize> = HashMap::new();
            for (i, (name, rgba)) in prepared.textures.iter().enumerate() {
                layer_of.insert(name.clone(), i);
                // 16x16 textures upscale nearest x2 into
                // the 32x32 layer; animated first frames
                // are already 32x32.
                let expanded: Vec<u8>;
                let pixels: &[u8] = if rgba.len() == 16 * 16 * 4 {
                    expanded = {
                        let mut out = vec![0u8; 32 * 32 * 4];
                        for y in 0..32usize {
                            for x in 0..32usize {
                                let src = ((y / 2) * 16 + x / 2) * 4;
                                let dst = (y * 32 + x) * 4;
                                out[dst..dst + 4].copy_from_slice(&rgba[src..src + 4]);
                            }
                        }
                        out
                    };
                    &expanded
                } else {
                    rgba
                };
                glTexSubImage3D(
                    GL_TEXTURE_2D_ARRAY,
                    0,
                    0,
                    0,
                    i as c_int,
                    32,
                    32,
                    1,
                    GL_RGBA,
                    GL_UNSIGNED_BYTE,
                    pixels.as_ptr() as *const c_void,
                );
            }
            glTexParameteri(GL_TEXTURE_2D_ARRAY, GL_TEXTURE_MIN_FILTER, GL_NEAREST);
            glTexParameteri(GL_TEXTURE_2D_ARRAY, GL_TEXTURE_MAG_FILTER, GL_NEAREST);
            glTexParameteri(GL_TEXTURE_2D_ARRAY, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE);
            glTexParameteri(GL_TEXTURE_2D_ARRAY, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE);

            // G7 dynamic program + 2D entity textures.
            let dvs = compile_shader(GL_VERTEX_SHADER, DYNAMIC_VERT)?;
            let dfs = compile_shader(GL_FRAGMENT_SHADER, &dynamic_frag_src())?;
            let dynamic_program = glCreateProgram();
            glAttachShader(dynamic_program, dvs);
            glAttachShader(dynamic_program, dfs);
            glLinkProgram(dynamic_program);
            let mut ok: c_int = 0;
            glGetProgramiv(dynamic_program, GL_LINK_STATUS, &mut ok);
            if ok == 0 {
                return Err("dynamic program link failed".into());
            }
            let mut entity_textures: HashMap<String, c_uint> = HashMap::new();
            // 1x1 white for untextured quads (stars/sunrise).
            {
                let mut tex: c_uint = 0;
                glGenTextures(1, &mut tex);
                glBindTexture(GL_TEXTURE_2D, tex);
                let white = [255u8, 255, 255, 255];
                glTexImage2D(
                    GL_TEXTURE_2D,
                    0,
                    GL_RGBA8 as c_int,
                    1,
                    1,
                    0,
                    GL_RGBA,
                    GL_UNSIGNED_BYTE,
                    white.as_ptr() as *const c_void,
                );
                glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_NEAREST);
                glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_NEAREST);
                entity_textures.insert(String::new(), tex);
            }
            for (name, width, height, rgba) in &prepared.entity_textures {
                let mut tex: c_uint = 0;
                glGenTextures(1, &mut tex);
                glBindTexture(GL_TEXTURE_2D, tex);
                glTexImage2D(
                    GL_TEXTURE_2D,
                    0,
                    GL_RGBA8 as c_int,
                    *width as c_int,
                    *height as c_int,
                    0,
                    GL_RGBA,
                    GL_UNSIGNED_BYTE,
                    rgba.as_ptr() as *const c_void,
                );
                glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_NEAREST);
                glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_NEAREST);
                glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE);
                glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE);
                entity_textures.insert(name.clone(), tex);
            }

            let mut sections = Vec::new();
            let mut quad_count = 0usize;
            for ((cx, sy, cz), mesh) in &prepared.meshes {
                for layer in [
                    ChunkSectionLayer::Solid,
                    ChunkSectionLayer::Cutout,
                    ChunkSectionLayer::Translucent,
                ] {
                    let quads: Vec<_> = mesh.quads.iter().filter(|q| q.layer == layer).collect();
                    if quads.is_empty() {
                        continue;
                    }
                    quad_count += quads.len();
                    let key = (*cx, *sy, *cz);
                    // Vertex: pos3 + uv3 + color4 + light2.
                    let mut verts: Vec<f32> = Vec::with_capacity(quads.len() * 4 * 12);
                    let mut indices: Vec<u32> = Vec::with_capacity(quads.len() * 6);
                    for (qi, quad) in quads.iter().enumerate() {
                        let tex_layer = *layer_of.get(&quad.texture).unwrap_or(&0) as f32;
                        for v in &quad.vertices {
                            verts.extend_from_slice(&v.pos);
                            verts.extend_from_slice(&[v.uv[0], v.uv[1], tex_layer]);
                            verts.extend_from_slice(&v.color);
                            verts.extend_from_slice(&v.light);
                        }
                        let base = (qi * 4) as u32;
                        indices.extend_from_slice(&[
                            base,
                            base + 1,
                            base + 2,
                            base,
                            base + 2,
                            base + 3,
                        ]);
                    }
                    let mut vao: c_uint = 0;
                    let mut vbo: c_uint = 0;
                    let mut ebo: c_uint = 0;
                    glGenVertexArrays(1, &mut vao);
                    glGenBuffers(1, &mut vbo);
                    glGenBuffers(1, &mut ebo);
                    glBindVertexArray(vao);
                    glBindBuffer(GL_ARRAY_BUFFER, vbo);
                    glBufferData(
                        GL_ARRAY_BUFFER,
                        (verts.len() * 4) as isize,
                        verts.as_ptr() as *const c_void,
                        GL_STATIC_DRAW,
                    );
                    glBindBuffer(GL_ELEMENT_ARRAY_BUFFER, ebo);
                    glBufferData(
                        GL_ELEMENT_ARRAY_BUFFER,
                        (indices.len() * 4) as isize,
                        indices.as_ptr() as *const c_void,
                        GL_STATIC_DRAW,
                    );
                    let stride = 12 * 4;
                    glVertexAttribPointer(0, 3, GL_FLOAT, 0, stride, std::ptr::null());
                    glEnableVertexAttribArray(0);
                    glVertexAttribPointer(1, 3, GL_FLOAT, 0, stride, 12 as *const c_void);
                    glEnableVertexAttribArray(1);
                    glVertexAttribPointer(2, 4, GL_FLOAT, 0, stride, 24 as *const c_void);
                    glEnableVertexAttribArray(2);
                    glVertexAttribPointer(3, 2, GL_FLOAT, 0, stride, 40 as *const c_void);
                    glEnableVertexAttribArray(3);
                    sections.push(GpuSection {
                        key,
                        layer,
                        vao,
                        vbo,
                        ebo,
                        index_count: indices.len() as c_int,
                        min: [(*cx * 16) as f32, (*sy * 16) as f32, (*cz * 16) as f32],
                        max: [
                            (*cx * 16 + 16) as f32,
                            (*sy * 16 + 16) as f32,
                            (*cz * 16 + 16) as f32,
                        ],
                    });
                }
            }
            let ovs = compile_shader(GL_VERTEX_SHADER, OVERLAY_VERT)?;
            let ofs = compile_shader(GL_FRAGMENT_SHADER, OVERLAY_FRAG)?;
            let overlay_program = glCreateProgram();
            glAttachShader(overlay_program, ovs);
            glAttachShader(overlay_program, ofs);
            glLinkProgram(overlay_program);
            Ok(Self {
                program,
                overlay_program,
                dynamic_program,
                atlas,
                entity_textures,
                sections,
                layer_of,
                camera: prepared.camera,
                generation,
                quad_count,
                brightness: 0.5,
                fog: FogData {
                    color: [SKY_CLEAR.0, SKY_CLEAR.1, SKY_CLEAR.2, 1.0],
                    sky_end: 512.0,
                    ..FogData::default()
                },
                animated_textures: prepared.animated_textures.clone(),
                animated_frame: HashMap::new(),
                sky_color: [SKY_CLEAR.0, SKY_CLEAR.1, SKY_CLEAR.2],
                lightmap: LightmapRenderState::default(),
                far_plane: 512.0,
                sky_quads: Vec::new(),
            })
        }
    }

    /// OG BlendFunction -> GLES (platform): TRANSLUCENT
    /// SRC_ALPHA/ONE_MINUS_SRC_ALPHA (alpha ONE/
    /// ONE_MINUS_SRC_ALPHA), OVERLAY SRC_ALPHA/ONE
    /// (alpha ONE/ZERO; celestial), CRUMBLING DST_COLOR/
    /// SRC_COLOR (alpha ONE/ZERO; destroy multiply).
    fn set_blend_mode(&self, mode: BlendMode) {
        unsafe {
            match mode {
                BlendMode::Translucent => {
                    glBlendFuncSeparate(
                        GL_SRC_ALPHA,
                        GL_ONE_MINUS_SRC_ALPHA,
                        GL_ONE,
                        GL_ONE_MINUS_SRC_ALPHA,
                    );
                }
                BlendMode::Overlay => {
                    glBlendFuncSeparate(GL_SRC_ALPHA, GL_ONE, GL_ONE, GL_ZERO);
                }
                BlendMode::Crumbling => {
                    glBlendFuncSeparate(GL_DST_COLOR, GL_SRC_COLOR, GL_ONE, GL_ZERO);
                }
            }
        }
    }

    /// Fog/lightmap uniforms shared by terrain + dynamic
    /// programs. Caller has the program bound.
    /// `fog_origin` is the camera position fog distance
    /// is measured from: world camera for world quads,
    /// origin for first-person hand quads (OG hand space
    /// is camera-relative; measuring from the world
    /// camera fogged the held item fully to fog colour —
    /// the light-blue held leaves defect).
    pub fn set_fog_lightmap_uniforms(
        &self,
        program: c_uint,
        apply_fog: bool,
        apply_lightmap: bool,
    ) {
        self.set_fog_lightmap_uniforms_at(program, apply_fog, apply_lightmap, self.camera.pos);
    }

    pub fn set_fog_lightmap_uniforms_at(
        &self,
        program: c_uint,
        apply_fog: bool,
        apply_lightmap: bool,
        fog_origin: [f32; 3],
    ) {
        unsafe {
            let loc = |name: &str| {
                let cname = CString::new(name).expect("uniform name");
                glGetUniformLocation(program, cname.as_ptr())
            };
            glUniform3f(
                loc("u_camera_pos"),
                fog_origin[0],
                fog_origin[1],
                fog_origin[2],
            );
            glUniform4f(
                loc("u_fog_color"),
                self.fog.color[0],
                self.fog.color[1],
                self.fog.color[2],
                self.fog.color[3],
            );
            glUniform1f(loc("u_fog_env_start"), self.fog.environmental_start);
            glUniform1f(loc("u_fog_env_end"), self.fog.environmental_end);
            glUniform1f(loc("u_fog_render_start"), self.fog.render_distance_start);
            glUniform1f(loc("u_fog_render_end"), self.fog.render_distance_end);
            glUniform1f(loc("u_apply_fog"), if apply_fog { 1.0 } else { 0.0 });
            glUniform1f(
                loc("u_apply_lightmap"),
                if apply_lightmap { 1.0 } else { 0.0 },
            );
            glUniform1f(loc("u_block_factor"), self.lightmap.block_factor);
            glUniform1f(loc("u_sky_factor"), self.lightmap.sky_factor);
            glUniform3f(
                loc("u_sky_light_color"),
                self.lightmap.sky_light_color[0],
                self.lightmap.sky_light_color[1],
                self.lightmap.sky_light_color[2],
            );
            glUniform3f(
                loc("u_ambient_color"),
                self.lightmap.ambient_color[0],
                self.lightmap.ambient_color[1],
                self.lightmap.ambient_color[2],
            );
            glUniform3f(
                loc("u_block_tint"),
                self.lightmap.block_light_tint[0],
                self.lightmap.block_light_tint[1],
                self.lightmap.block_light_tint[2],
            );
            glUniform1f(loc("u_brightness"), self.brightness);
        }
    }

    /// G7 dynamic textured quads (sky/player/hand/shadow/
    /// held item). Consecutive quads with identical state
    /// batch into one buffer. `vp` is the caller's matrix
    /// (world or hand projection); `clear_depth` is the OG
    /// hand depth clear.
    pub fn draw_dynamic(
        &self,
        width: i32,
        height: i32,
        quads: &[DynamicQuad],
        vp: [f32; 16],
        clear_depth: bool,
    ) {
        if quads.is_empty() {
            return;
        }
        unsafe {
            glViewport(0, 0, width, height);
            if clear_depth {
                glClear(GL_DEPTH_BUFFER_BIT);
            }
            glUseProgram(self.dynamic_program);
            let vp_loc = glGetUniformLocation(self.dynamic_program, c"u_vp".as_ptr());
            glUniformMatrix4fv(vp_loc, 1, 0, vp.as_ptr());
            let tex_loc = glGetUniformLocation(self.dynamic_program, c"u_texture".as_ptr());
            glUniform1i(tex_loc, 0);
            glActiveTexture(GL_TEXTURE0);
            let mut start = 0usize;
            while start < quads.len() {
                let first = &quads[start];
                let mut end = start + 1;
                while end < quads.len() {
                    let q = &quads[end];
                    if q.texture != first.texture
                        || q.blend != first.blend
                        || q.blend_mode != first.blend_mode
                        || q.polygon_offset != first.polygon_offset
                        || q.depth_write != first.depth_write
                        || q.depth_test != first.depth_test
                        || q.cull != first.cull
                        || q.alpha_cutoff != first.alpha_cutoff
                        || q.apply_fog != first.apply_fog
                        || q.apply_lightmap != first.apply_lightmap
                        || q.overlay != first.overlay
                    {
                        break;
                    }
                    end += 1;
                }
                let batch = &quads[start..end];
                // Held block/item quads use atlas textures:
                // they arrive with block/* names not in the
                // 2D map; caller rewrites those to dynamic
                // via draw_dynamic_atlas instead.
                let Some(&tex) = self.entity_textures.get(&first.texture) else {
                    start = end;
                    continue;
                };
                glBindTexture(GL_TEXTURE_2D, tex);
                if first.blend {
                    glEnable(GL_BLEND);
                    self.set_blend_mode(first.blend_mode);
                } else {
                    glDisable(GL_BLEND);
                }
                if first.polygon_offset {
                    glEnable(GL_POLYGON_OFFSET_FILL);
                    // OG crumbling offset (1, 10) is for
                    // reversed-Z; sign flips for our
                    // conventional depth so the coplanar
                    // crack wins over the block face.
                    glPolygonOffset(-1.0, -10.0);
                } else {
                    glDisable(GL_POLYGON_OFFSET_FILL);
                }
                if first.depth_test {
                    glEnable(GL_DEPTH_TEST);
                } else {
                    glDisable(GL_DEPTH_TEST);
                }
                glDepthMask(if first.depth_write { 1 } else { 0 });
                if first.cull {
                    glEnable(GL_CULL_FACE);
                } else {
                    glDisable(GL_CULL_FACE);
                }
                let cutoff_loc =
                    glGetUniformLocation(self.dynamic_program, c"u_alpha_cutoff".as_ptr());
                glUniform1f(cutoff_loc, first.alpha_cutoff);
                self.set_fog_lightmap_uniforms_at(
                    self.dynamic_program,
                    first.apply_fog,
                    first.apply_lightmap,
                    if clear_depth {
                        [0.0, 0.0, 0.0]
                    } else {
                        self.camera.pos
                    },
                );
                let mut verts: Vec<f32> = Vec::with_capacity(batch.len() * 6 * 15);
                for quad in batch {
                    for i in [0usize, 1, 2, 0, 2, 3] {
                        let v = &quad.vertices[i];
                        verts.extend_from_slice(&v.pos);
                        verts.extend_from_slice(&v.uv);
                        verts.extend_from_slice(&v.color);
                        verts.extend_from_slice(&v.light);
                        verts.extend_from_slice(&quad.overlay);
                    }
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
                    GL_STATIC_DRAW,
                );
                let stride = 15 * 4;
                glVertexAttribPointer(0, 3, GL_FLOAT, 0, stride, std::ptr::null());
                glEnableVertexAttribArray(0);
                glVertexAttribPointer(1, 2, GL_FLOAT, 0, stride, 12 as *const c_void);
                glEnableVertexAttribArray(1);
                glVertexAttribPointer(2, 4, GL_FLOAT, 0, stride, 20 as *const c_void);
                glEnableVertexAttribArray(2);
                glVertexAttribPointer(3, 2, GL_FLOAT, 0, stride, 36 as *const c_void);
                glEnableVertexAttribArray(3);
                glVertexAttribPointer(4, 4, GL_FLOAT, 0, stride, 44 as *const c_void);
                glEnableVertexAttribArray(4);
                glDrawArrays(GL_TRIANGLES, 0, (verts.len() / 15) as c_int);
                glDeleteBuffers(1, &vbo);
                glDeleteVertexArrays(1, &vao);
                start = end;
            }
            glDepthMask(1);
            glDisable(GL_BLEND);
            glDisable(GL_POLYGON_OFFSET_FILL);
            glEnable(GL_DEPTH_TEST);
            // OG depth func LEQUAL: coplanar grass overlay
            // (Cutout pass) draws over the side base.
            glDepthFunc(GL_LEQUAL);
            glEnable(GL_CULL_FACE);
        }
    }

    /// Held block/item quads whose textures live in the
    /// block atlas: same dynamic state, terrain program
    /// with atlas layer in uv.z.
    pub fn draw_dynamic_atlas(
        &self,
        width: i32,
        height: i32,
        quads: &[DynamicQuad],
        vp: [f32; 16],
        clear_depth: bool,
    ) {
        if quads.is_empty() {
            return;
        }
        unsafe {
            glViewport(0, 0, width, height);
            if clear_depth {
                glClear(GL_DEPTH_BUFFER_BIT);
            }
            glUseProgram(self.program);
            let vp_loc = glGetUniformLocation(self.program, c"u_vp".as_ptr());
            glUniformMatrix4fv(vp_loc, 1, 0, vp.as_ptr());
            let atlas_loc = glGetUniformLocation(self.program, c"u_atlas".as_ptr());
            glUniform1i(atlas_loc, 0);
            glActiveTexture(GL_TEXTURE0);
            glBindTexture(GL_TEXTURE_2D_ARRAY, self.atlas);
            let mut start = 0usize;
            while start < quads.len() {
                let first = &quads[start];
                let mut end = start + 1;
                while end < quads.len() {
                    let q = &quads[end];
                    if q.blend != first.blend
                        || q.blend_mode != first.blend_mode
                        || q.polygon_offset != first.polygon_offset
                        || q.depth_write != first.depth_write
                        || q.depth_test != first.depth_test
                        || q.cull != first.cull
                        || q.alpha_cutoff != first.alpha_cutoff
                        || q.apply_fog != first.apply_fog
                        || q.apply_lightmap != first.apply_lightmap
                    {
                        break;
                    }
                    end += 1;
                }
                let batch = &quads[start..end];
                if first.blend {
                    glEnable(GL_BLEND);
                    self.set_blend_mode(first.blend_mode);
                } else {
                    glDisable(GL_BLEND);
                }
                if first.polygon_offset {
                    glEnable(GL_POLYGON_OFFSET_FILL);
                    // OG crumbling offset (1, 10) is for
                    // reversed-Z; sign flips for our
                    // conventional depth so the coplanar
                    // crack wins over the block face.
                    glPolygonOffset(-1.0, -10.0);
                } else {
                    glDisable(GL_POLYGON_OFFSET_FILL);
                }
                if first.depth_test {
                    glEnable(GL_DEPTH_TEST);
                } else {
                    glDisable(GL_DEPTH_TEST);
                }
                glDepthMask(if first.depth_write { 1 } else { 0 });
                if first.cull {
                    glEnable(GL_CULL_FACE);
                } else {
                    glDisable(GL_CULL_FACE);
                }
                let cutoff_loc = glGetUniformLocation(self.program, c"u_alpha_cutoff".as_ptr());
                glUniform1f(cutoff_loc, first.alpha_cutoff);
                self.set_fog_lightmap_uniforms_at(
                    self.program,
                    first.apply_fog,
                    first.apply_lightmap,
                    if clear_depth {
                        [0.0, 0.0, 0.0]
                    } else {
                        self.camera.pos
                    },
                );
                let mut verts: Vec<f32> = Vec::with_capacity(batch.len() * 6 * 12);
                for quad in batch {
                    let layer = *self.layer_of.get(&quad.texture).unwrap_or(&0) as f32;
                    for i in [0usize, 1, 2, 0, 2, 3] {
                        let v = &quad.vertices[i];
                        verts.extend_from_slice(&v.pos);
                        verts.extend_from_slice(&[v.uv[0], v.uv[1], layer]);
                        verts.extend_from_slice(&v.color);
                        verts.extend_from_slice(&v.light);
                    }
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
                    GL_STATIC_DRAW,
                );
                let stride = 12 * 4;
                glVertexAttribPointer(0, 3, GL_FLOAT, 0, stride, std::ptr::null());
                glEnableVertexAttribArray(0);
                glVertexAttribPointer(1, 3, GL_FLOAT, 0, stride, 12 as *const c_void);
                glEnableVertexAttribArray(1);
                glVertexAttribPointer(2, 4, GL_FLOAT, 0, stride, 24 as *const c_void);
                glEnableVertexAttribArray(2);
                glVertexAttribPointer(3, 2, GL_FLOAT, 0, stride, 40 as *const c_void);
                glEnableVertexAttribArray(3);
                glDrawArrays(GL_TRIANGLES, 0, (verts.len() / 12) as c_int);
                glDeleteBuffers(1, &vbo);
                glDeleteVertexArrays(1, &vao);
                start = end;
            }
            glDepthMask(1);
            glDisable(GL_BLEND);
            glDisable(GL_POLYGON_OFFSET_FILL);
            glEnable(GL_DEPTH_TEST);
            // OG depth func LEQUAL: coplanar grass overlay
            // (Cutout pass) draws over the side base.
            glDepthFunc(GL_LEQUAL);
            glEnable(GL_CULL_FACE);
        }
    }

    /// G7 streaming unload: drop every GPU section of a chunk.
    pub fn remove_chunk_sections(&mut self, chunk_x: i32, chunk_z: i32) {
        unsafe {
            self.sections.retain(|s| {
                if s.key.0 == chunk_x && s.key.2 == chunk_z {
                    glDeleteBuffers(1, &s.vbo);
                    glDeleteBuffers(1, &s.ebo);
                    glDeleteVertexArrays(1, &s.vao);
                    false
                } else {
                    true
                }
            });
        }
    }

    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// G9: upload current animation frames (mcmeta
    /// frametime) into the atlas layers.
    pub fn tick_animation(&mut self, game_time: i64) {
        for (name, frames, frametime) in &self.animated_textures {
            if frames.is_empty() {
                continue;
            }
            let frame =
                ((game_time / (*frametime).max(1) as i64).rem_euclid(frames.len() as i64)) as usize;
            if self.animated_frame.get(name) == Some(&frame) {
                continue;
            }
            let Some(&layer) = self.layer_of.get(name) else {
                continue;
            };
            unsafe {
                glActiveTexture(GL_TEXTURE0);
                glBindTexture(GL_TEXTURE_2D_ARRAY, self.atlas);
                glTexSubImage3D(
                    GL_TEXTURE_2D_ARRAY,
                    0,
                    0,
                    0,
                    layer as c_int,
                    32,
                    32,
                    1,
                    GL_RGBA,
                    GL_UNSIGNED_BYTE,
                    frames[frame].as_ptr() as *const c_void,
                );
            }
            self.animated_frame.insert(name.clone(), frame);
        }
    }

    pub fn draw(&self, width: i32, height: i32) {
        let aspect = width as f32 / height.max(1) as f32;
        let vp = self.camera.view_projection(aspect, 0.05, self.far_plane);
        let planes = frustum_planes(&vp);
        // OG LevelRenderer/SkyRenderer order: clear with
        // FOG colour (not sky colour), sky disc, sunrise
        // fan, sun/moon/stars, sky occluder, then
        // solid/cutout/translucent terrain. I2: celestial
        // used to draw after terrain depth-tested, and
        // the occluder after terrain — the sunrise fan
        // rim showed as a thin orange line over the
        // horizon and below-horizon sun was not
        // fog-blended. The occluder is a fullscreen
        // fog-colour pass in OG (alpha by elevation);
        // our horizon-band geometry is drawn here before
        // terrain with depth write off, so terrain
        // overdraws it exactly where terrain exists.
        unsafe {
            glViewport(0, 0, width, height);
            glClearColor(self.fog.color[0], self.fog.color[1], self.fog.color[2], 1.0);
            glClear(GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT);
        }
        {
            use crate::net::minecraft::client::renderer::sky_renderer::sky_disc_quads;
            let disc = sky_disc_quads(
                self.camera.pos,
                self.sky_color,
                [self.fog.color[0], self.fog.color[1], self.fog.color[2]],
                self.fog.sky_end,
            );
            self.draw_dynamic(width, height, &disc, vp, false);
        }
        if !self.sky_quads.is_empty() {
            let sky = self.sky_quads.clone();
            self.draw_dynamic(width, height, &sky, vp, false);
        }
        {
            use crate::net::minecraft::client::renderer::sky_renderer::sky_occluder_quads;
            let occluder = sky_occluder_quads(
                self.camera.pos,
                [self.fog.color[0], self.fog.color[1], self.fog.color[2]],
            );
            self.draw_dynamic(width, height, &occluder, vp, false);
        }
        unsafe {
            glEnable(GL_DEPTH_TEST);
            // OG depth func LEQUAL: coplanar grass overlay
            // (Cutout pass) draws over the side base.
            glDepthFunc(GL_LEQUAL);
            glEnable(GL_CULL_FACE);
            glUseProgram(self.program);
            let vp_loc = glGetUniformLocation(self.program, c"u_vp".as_ptr());
            glUniformMatrix4fv(vp_loc, 1, 0, vp.as_ptr());
            let atlas_loc = glGetUniformLocation(self.program, c"u_atlas".as_ptr());
            glUniform1i(atlas_loc, 0);
            let cutoff_loc = glGetUniformLocation(self.program, c"u_alpha_cutoff".as_ptr());
            self.set_fog_lightmap_uniforms(self.program, true, true);
            glActiveTexture(GL_TEXTURE0);
            glBindTexture(GL_TEXTURE_2D_ARRAY, self.atlas);

            // Opaque + cutout first (alpha test via discard cutoff),
            // translucent last with blending, depth write off.
            for pass in [
                ChunkSectionLayer::Solid,
                ChunkSectionLayer::Cutout,
                ChunkSectionLayer::Translucent,
            ] {
                match pass {
                    ChunkSectionLayer::Solid => {
                        glDisable(GL_BLEND);
                        glDepthMask(1);
                        glUniform1f(cutoff_loc, 0.5);
                    }
                    ChunkSectionLayer::Cutout => {
                        glDisable(GL_BLEND);
                        glDepthMask(1);
                        // OG cutout alpha threshold subset: leaves
                        // texels are opaque or fully transparent.
                        glUniform1f(cutoff_loc, 0.5);
                    }
                    ChunkSectionLayer::Translucent => {
                        glEnable(GL_BLEND);
                        self.set_blend_mode(BlendMode::Translucent);
                        glDepthMask(0);
                        glUniform1f(cutoff_loc, 0.0);
                    }
                }
                // OG translucent sections draw back-to-front
                // (SectionRenderDispatcher sort); unsorted
                // water sections double-blended into dark
                // patches. Opaque/cutout order is free.
                let mut ordered: Vec<&GpuSection> =
                    self.sections.iter().filter(|s| s.layer == pass).collect();
                if pass == ChunkSectionLayer::Translucent {
                    let cam = self.camera.pos;
                    ordered.sort_by(|a, b| {
                        let dist = |s: &GpuSection| {
                            let c = [
                                (s.min[0] + s.max[0]) * 0.5 - cam[0],
                                (s.min[1] + s.max[1]) * 0.5 - cam[1],
                                (s.min[2] + s.max[2]) * 0.5 - cam[2],
                            ];
                            c[0] * c[0] + c[1] * c[1] + c[2] * c[2]
                        };
                        dist(b)
                            .partial_cmp(&dist(a))
                            .unwrap_or(std::cmp::Ordering::Equal)
                    });
                }
                for section in ordered {
                    if !aabb_in_frustum(&planes, section.min, section.max) {
                        continue;
                    }
                    glBindVertexArray(section.vao);
                    glDrawElements(
                        GL_TRIANGLES,
                        section.index_count,
                        GL_UNSIGNED_INT,
                        std::ptr::null(),
                    );
                }
            }
            glDepthMask(1);
            glDisable(GL_BLEND);
        }
    }
}

impl Drop for WorldRenderer {
    fn drop(&mut self) {
        // Only safe on GL thread with same context; caller drops
        // before context loss / on recreation (generation check).
        unsafe {
            for s in &self.sections {
                glDeleteBuffers(1, &s.vbo);
                glDeleteBuffers(1, &s.ebo);
                glDeleteVertexArrays(1, &s.vao);
            }
            glDeleteTextures(1, &self.atlas);
            for tex in self.entity_textures.values() {
                glDeleteTextures(1, tex);
            }
            glDeleteProgram(self.program);
            glDeleteProgram(self.overlay_program);
            glDeleteProgram(self.dynamic_program);
        }
    }
}

const OVERLAY_VERT: &str = "#version 300 es\n\
layout(location=0) in vec2 a_pos;\n\
layout(location=1) in vec4 a_color;\n\
out vec4 v_color;\n\
void main(){ v_color=a_color; gl_Position=vec4(a_pos,0.0,1.0); }\n";
const OVERLAY_FRAG: &str = "#version 300 es\n\
precision mediump float;\n\
in vec4 v_color; out vec4 frag;\n\
void main(){ frag=v_color; }\n";

impl WorldRenderer {
    /// Touch overlay drawn by GuiRenderer (OG button
    /// nine-slice + joystick); here only hotbar icons.
    pub fn draw_overlay(
        &self,
        width: i32,
        height: i32,
        touch: &crate::platform::touch::TouchControls,
        inventory: &crate::net::minecraft::world::entity::player::inventory::Inventory,
    ) {
        let _ = (width, height, touch, inventory);
    }
}

/// C7 hotbar icon texture per starter item id (flat side
/// texture from the atlas; 3D item rendering is C8 HUD scope).
fn hotbar_icon(item_id: i32) -> Option<&'static str> {
    use crate::net::minecraft::world::item::items;
    match item_id {
        items::GRASS_BLOCK => Some("block/grass_block_side"),
        items::DIRT => Some("block/dirt"),
        items::STONE => Some("block/stone"),
        items::COBBLESTONE => Some("block/cobblestone"),
        items::OAK_PLANKS => Some("block/oak_planks"),
        items::OAK_LOG => Some("block/oak_log"),
        items::OAK_LEAVES => Some("block/oak_leaves"),
        items::GLASS => Some("block/glass"),
        items::SAND => Some("block/sand"),
        items::BUCKET => Some("item/bucket"),
        items::WATER_BUCKET => Some("item/water_bucket"),
        items::LAVA_BUCKET => Some("item/lava_bucket"),
        items::OBSIDIAN => Some("block/obsidian"),
        _ => None,
    }
}

impl WorldRenderer {
    /// C7: replace one section's GPU buffers after an edit
    /// remesh (empty mesh removes the section).
    pub fn replace_section(&mut self, key: (i32, i32, i32), mesh: &SectionMesh) {
        unsafe {
            self.sections.retain(|s| {
                if s.key == key {
                    glDeleteBuffers(1, &s.vbo);
                    glDeleteBuffers(1, &s.ebo);
                    glDeleteVertexArrays(1, &s.vao);
                    false
                } else {
                    true
                }
            });
            // I4 perf: partition quads into the three layers
            // in ONE pass (was three filter passes + three
            // intermediate Vec allocations per section upload;
            // at render distance 12 up to 16 uploads/frame).
            // Per-layer quad order is preserved exactly.
            let mut layer_verts: [Vec<f32>; 3] = Default::default();
            let mut layer_indices: [Vec<u32>; 3] = Default::default();
            for quad in &mesh.quads {
                let slot = match quad.layer {
                    ChunkSectionLayer::Solid => 0,
                    ChunkSectionLayer::Cutout => 1,
                    ChunkSectionLayer::Translucent => 2,
                };
                let verts = &mut layer_verts[slot];
                let indices = &mut layer_indices[slot];
                let tex_layer = *self.layer_of.get(&quad.texture).unwrap_or(&0) as f32;
                for v in &quad.vertices {
                    verts.extend_from_slice(&v.pos);
                    verts.extend_from_slice(&[v.uv[0], v.uv[1], tex_layer]);
                    verts.extend_from_slice(&v.color);
                    verts.extend_from_slice(&v.light);
                }
                let base = (indices.len() / 6 * 4) as u32;
                indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
            }
            for (slot, layer) in [
                ChunkSectionLayer::Solid,
                ChunkSectionLayer::Cutout,
                ChunkSectionLayer::Translucent,
            ]
            .into_iter()
            .enumerate()
            {
                let verts = &layer_verts[slot];
                let indices = &layer_indices[slot];
                if indices.is_empty() {
                    continue;
                }
                let mut vao: c_uint = 0;
                let mut vbo: c_uint = 0;
                let mut ebo: c_uint = 0;
                glGenVertexArrays(1, &mut vao);
                glGenBuffers(1, &mut vbo);
                glGenBuffers(1, &mut ebo);
                glBindVertexArray(vao);
                glBindBuffer(GL_ARRAY_BUFFER, vbo);
                glBufferData(
                    GL_ARRAY_BUFFER,
                    (verts.len() * 4) as isize,
                    verts.as_ptr() as *const c_void,
                    GL_STATIC_DRAW,
                );
                glBindBuffer(GL_ELEMENT_ARRAY_BUFFER, ebo);
                glBufferData(
                    GL_ELEMENT_ARRAY_BUFFER,
                    (indices.len() * 4) as isize,
                    indices.as_ptr() as *const c_void,
                    GL_STATIC_DRAW,
                );
                let stride = 12 * 4;
                glVertexAttribPointer(0, 3, GL_FLOAT, 0, stride, std::ptr::null());
                glEnableVertexAttribArray(0);
                glVertexAttribPointer(1, 3, GL_FLOAT, 0, stride, 12 as *const c_void);
                glEnableVertexAttribArray(1);
                glVertexAttribPointer(2, 4, GL_FLOAT, 0, stride, 24 as *const c_void);
                glEnableVertexAttribArray(2);
                glVertexAttribPointer(3, 2, GL_FLOAT, 0, stride, 40 as *const c_void);
                glEnableVertexAttribArray(3);
                self.sections.push(GpuSection {
                    key,
                    layer,
                    vao,
                    vbo,
                    ebo,
                    index_count: indices.len() as c_int,
                    min: [
                        (key.0 * 16) as f32,
                        (key.1 * 16) as f32,
                        (key.2 * 16) as f32,
                    ],
                    max: [
                        (key.0 * 16 + 16) as f32,
                        (key.1 * 16 + 16) as f32,
                        (key.2 * 16 + 16) as f32,
                    ],
                });
            }
        }
    }

    /// Dynamic textured cube (crack overlay / falling sand):
    /// full-uv faces, slight inflation for the crack pass.
    /// Dynamic cube with OG entity light coords at the
    /// entity position (H: was hardcoded full-bright
    /// 240/240, so falling sand glowed in shade/caves)
    /// and CardinalLighting.DEFAULT directional shade
    /// per face (up 1, down 0.5, north/south 0.8,
    /// west/east 0.6).
    #[allow(clippy::too_many_arguments)]
    fn draw_cube(
        &self,
        width: i32,
        height: i32,
        min: [f32; 3],
        size: f32,
        texture: &str,
        alpha: f32,
        light: [f32; 2],
    ) {
        let Some(&layer) = self.layer_of.get(texture) else {
            return;
        };
        let (x0, y0, z0) = (min[0], min[1], min[2]);
        let (x1, y1, z1) = (x0 + size, y0 + size, z0 + size);
        // 6 faces, each 2 triangles, uv 0..1 (v flipped for PNG).
        let faces: [[[f32; 3]; 4]; 6] = [
            [[x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1]], // top
            [[x0, y0, z1], [x1, y0, z1], [x1, y0, z0], [x0, y0, z0]], // bottom
            [[x0, y0, z0], [x1, y0, z0], [x1, y1, z0], [x0, y1, z0]], // north
            [[x1, y0, z1], [x0, y0, z1], [x0, y1, z1], [x1, y1, z1]], // south
            [[x0, y0, z1], [x0, y0, z0], [x0, y1, z0], [x0, y1, z1]], // west
            [[x1, y0, z0], [x1, y0, z1], [x1, y1, z1], [x1, y1, z0]], // east
        ];
        let uvs = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
        let shades = [1.0f32, 0.5, 0.8, 0.8, 0.6, 0.6];
        let mut verts: Vec<f32> = Vec::with_capacity(36 * 12);
        for (face, shade) in faces.iter().zip(shades) {
            for i in [0usize, 1, 2, 0, 2, 3] {
                verts.extend_from_slice(&face[i]);
                verts.extend_from_slice(&[uvs[i][0], uvs[i][1], layer as f32]);
                verts.extend_from_slice(&[shade, shade, shade, alpha]);
                verts.extend_from_slice(&light);
            }
        }
        let aspect = width as f32 / height.max(1) as f32;
        let vp = self.camera.view_projection(aspect, 0.05, self.far_plane);
        unsafe {
            let mut vao: c_uint = 0;
            let mut vbo: c_uint = 0;
            glGenVertexArrays(1, &mut vao);
            glGenBuffers(1, &mut vbo);
            glEnable(GL_DEPTH_TEST);
            glDisable(GL_CULL_FACE);
            glEnable(GL_BLEND);
            glBlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA);
            glDepthMask(0);
            glUseProgram(self.program);
            let vp_loc = glGetUniformLocation(self.program, c"u_vp".as_ptr());
            glUniformMatrix4fv(vp_loc, 1, 0, vp.as_ptr());
            let atlas_loc = glGetUniformLocation(self.program, c"u_atlas".as_ptr());
            glUniform1i(atlas_loc, 0);
            let cutoff_loc = glGetUniformLocation(self.program, c"u_alpha_cutoff".as_ptr());
            glUniform1f(cutoff_loc, 0.0);
            self.set_fog_lightmap_uniforms(self.program, true, true);
            glActiveTexture(GL_TEXTURE0);
            glBindTexture(GL_TEXTURE_2D_ARRAY, self.atlas);
            glBindVertexArray(vao);
            glBindBuffer(GL_ARRAY_BUFFER, vbo);
            glBufferData(
                GL_ARRAY_BUFFER,
                (verts.len() * 4) as isize,
                verts.as_ptr() as *const c_void,
                GL_STATIC_DRAW,
            );
            let stride = 12 * 4;
            glVertexAttribPointer(0, 3, GL_FLOAT, 0, stride, std::ptr::null());
            glEnableVertexAttribArray(0);
            glVertexAttribPointer(1, 3, GL_FLOAT, 0, stride, 12 as *const c_void);
            glEnableVertexAttribArray(1);
            glVertexAttribPointer(2, 4, GL_FLOAT, 0, stride, 24 as *const c_void);
            glEnableVertexAttribArray(2);
            glVertexAttribPointer(3, 2, GL_FLOAT, 0, stride, 40 as *const c_void);
            glEnableVertexAttribArray(3);
            glDrawArrays(GL_TRIANGLES, 0, 36);
            glDeleteBuffers(1, &vbo);
            glDeleteVertexArrays(1, &vao);
            glDepthMask(1);
            glDisable(GL_BLEND);
            glEnable(GL_CULL_FACE);
        }
    }

    /// Targeted-block outline (I2: OG shape/colour/width/
    /// depth, see level_renderer::outline_quads) plus
    /// H crumbling overlay when breaking: LevelRenderer
    /// crumbling quads (multiply blend DST_COLOR/SRC_COLOR,
    /// polygon offset, alpha cutoff 0.1) instead of the old
    /// normal-alpha grey wash.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_target(
        &self,
        width: i32,
        height: i32,
        pos: (i32, i32, i32),
        boxes: &[[i32; 6]],
        high_contrast: bool,
        destroy_stage: i32,
        light: [f32; 2],
    ) {
        let aspect = width as f32 / height.max(1) as f32;
        let vp = self.camera.view_projection(aspect, 0.05, self.far_plane);
        if (0..10).contains(&destroy_stage) {
            let quads = crate::net::minecraft::client::renderer::level_renderer::crumbling_quads(
                pos,
                destroy_stage,
                light,
            );
            self.draw_dynamic_atlas(width, height, &quads, vp, false);
        }
        // I2: OG submitBlockOutline — exact target shape
        // edges (no inflate), ARGB.black(102), line width
        // Window.getAppropriateLineWidth, depth-tested
        // (not visible through terrain/water); high
        // contrast adds the opaque-black width-7 underlay
        // and the -11010079 main colour.
        use crate::net::minecraft::client::renderer::level_renderer as lr;
        let line_width = lr::appropriate_line_width(width);
        let mut quads = Vec::new();
        if high_contrast {
            quads.extend(lr::outline_quads(
                pos,
                boxes,
                self.camera.pos,
                self.camera.fov_deg,
                height,
                lr::OUTLINE_HIGH_CONTRAST_UNDERLAY_WIDTH,
                lr::OUTLINE_HIGH_CONTRAST_UNDERLAY,
            ));
            quads.extend(lr::outline_quads(
                pos,
                boxes,
                self.camera.pos,
                self.camera.fov_deg,
                height,
                line_width,
                lr::OUTLINE_HIGH_CONTRAST_COLOR,
            ));
        } else {
            quads.extend(lr::outline_quads(
                pos,
                boxes,
                self.camera.pos,
                self.camera.fov_deg,
                height,
                line_width,
                lr::OUTLINE_COLOR,
            ));
        }
        self.draw_dynamic(width, height, &quads, vp, false);
    }

    /// C7 falling sand entities as textured cubes.
    /// G4 dropped item entities: 0.25 cube with flat
    /// starter texture, OG bob offset subset
    /// (sin(age/10 + bobOffs)*0.1 + 0.1); spin/3D
    /// item model deferred with player model (G7).
    pub fn draw_items(
        &self,
        width: i32,
        height: i32,
        entities: &[crate::net::minecraft::world::entity::item::item_entity::ItemEntity],
        lights: &[[f32; 2]],
    ) {
        for (entity, light) in entities.iter().zip(lights.iter().copied()) {
            let Some(icon) = hotbar_icon(entity.get_item().get_item_id()) else {
                continue;
            };
            let bob = ((entity.age as f32 / 10.0 + entity.bob_offs).sin() * 0.1 + 0.1) as f64;
            let half = 0.125f32;
            self.draw_cube(
                width,
                height,
                [
                    entity.position.x as f32 - half,
                    (entity.position.y + bob) as f32,
                    entity.position.z as f32 - half,
                ],
                0.25,
                icon,
                1.0,
                light,
            );
        }
    }

    pub fn draw_falling(
        &self,
        width: i32,
        height: i32,
        entities: &[crate::net::minecraft::world::entity::item::falling_block_entity::FallingBlockEntity],
        lights: &[[f32; 2]],
    ) {
        for (entity, light) in entities.iter().zip(lights.iter().copied()) {
            let half = 0.49f32;
            self.draw_cube(
                width,
                height,
                [
                    entity.position.x as f32 - half,
                    entity.position.y as f32,
                    entity.position.z as f32 - half,
                ],
                0.98,
                "block/sand",
                1.0,
                light,
            );
        }
    }
}

/// Gribb-Hartmann frustum planes from column-major VP matrix.
fn frustum_planes(m: &[f32; 16]) -> [[f32; 4]; 6] {
    let row = |r: usize| [m[r], m[4 + r], m[8 + r], m[12 + r]];
    let (r0, r1, r2, r3) = (row(0), row(1), row(2), row(3));
    let combine = |a: [f32; 4], b: [f32; 4], s: f32| {
        let mut p = [0.0; 4];
        for i in 0..4 {
            p[i] = a[i] + s * b[i];
        }
        let len = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
        if len > 0.0 {
            for v in &mut p {
                *v /= len;
            }
        }
        p
    };
    [
        combine(r3, r0, 1.0),
        combine(r3, r0, -1.0),
        combine(r3, r1, 1.0),
        combine(r3, r1, -1.0),
        combine(r3, r2, 1.0),
        combine(r3, r2, -1.0),
    ]
}

fn aabb_in_frustum(planes: &[[f32; 4]; 6], min: [f32; 3], max: [f32; 3]) -> bool {
    for p in planes {
        let px = if p[0] >= 0.0 { max[0] } else { min[0] };
        let py = if p[1] >= 0.0 { max[1] } else { min[1] };
        let pz = if p[2] >= 0.0 { max[2] } else { min[2] };
        if p[0] * px + p[1] * py + p[2] * pz + p[3] < 0.0 {
            return false;
        }
    }
    true
}

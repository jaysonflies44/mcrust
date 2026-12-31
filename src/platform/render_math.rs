//! G7 platform render math (no game rules): column-major
//! 4x4 matrices and dynamic textured quads shared by the
//! Android GLES renderer and the host screenshot dump. The
//! OG class ports (fog, model, hand, sky, shadow) build
//! these quads; platform code only uploads/rasterizes them.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat4(pub [f32; 16]);

impl Mat4 {
    pub const IDENTITY: Self = Self([
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ]);

    #[allow(clippy::should_implement_trait)]
    pub fn mul(self, other: Self) -> Self {
        let mut out = [0.0f32; 16];
        for col in 0..4 {
            for row in 0..4 {
                let mut sum = 0.0;
                for k in 0..4 {
                    sum += self.0[k * 4 + row] * other.0[col * 4 + k];
                }
                out[col * 4 + row] = sum;
            }
        }
        Self(out)
    }

    pub fn translate(x: f32, y: f32, z: f32) -> Self {
        let mut m = Self::IDENTITY;
        m.0[12] = x;
        m.0[13] = y;
        m.0[14] = z;
        m
    }

    pub fn scale(x: f32, y: f32, z: f32) -> Self {
        let mut m = Self::IDENTITY;
        m.0[0] = x;
        m.0[5] = y;
        m.0[10] = z;
        m
    }

    /// Right-handed rotation about +X, degrees. Positive
    /// angle rotates +Y toward +Z (PoseStack Axis.XP).
    pub fn rotate_x_deg(degrees: f32) -> Self {
        let a = degrees.to_radians();
        let (s, c) = a.sin_cos();
        Self([
            1.0, 0.0, 0.0, 0.0, 0.0, c, s, 0.0, 0.0, -s, c, 0.0, 0.0, 0.0, 0.0, 1.0,
        ])
    }

    /// Right-handed rotation about +Y, degrees. Positive
    /// angle rotates +Z toward +X (PoseStack Axis.YP).
    pub fn rotate_y_deg(degrees: f32) -> Self {
        let a = degrees.to_radians();
        let (s, c) = a.sin_cos();
        Self([
            c, 0.0, -s, 0.0, 0.0, 1.0, 0.0, 0.0, s, 0.0, c, 0.0, 0.0, 0.0, 0.0, 1.0,
        ])
    }

    /// Right-handed rotation about +Z, degrees. Positive
    /// angle rotates +X toward +Y (PoseStack Axis.ZP).
    pub fn rotate_z_deg(degrees: f32) -> Self {
        let a = degrees.to_radians();
        let (s, c) = a.sin_cos();
        Self([
            c, s, 0.0, 0.0, -s, c, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
        ])
    }

    pub fn transform_point(&self, p: [f32; 3]) -> [f32; 3] {
        let m = &self.0;
        [
            m[0] * p[0] + m[4] * p[1] + m[8] * p[2] + m[12],
            m[1] * p[0] + m[5] * p[1] + m[9] * p[2] + m[13],
            m[2] * p[0] + m[6] * p[1] + m[10] * p[2] + m[14],
        ]
    }

    pub fn transform_direction(&self, p: [f32; 3]) -> [f32; 3] {
        let m = &self.0;
        let v = [
            m[0] * p[0] + m[4] * p[1] + m[8] * p[2],
            m[1] * p[0] + m[5] * p[1] + m[9] * p[2],
            m[2] * p[0] + m[6] * p[1] + m[10] * p[2],
        ];
        let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        if len > 0.0 {
            [v[0] / len, v[1] / len, v[2] / len]
        } else {
            v
        }
    }
}

/// PoseStack subset: a current matrix with push/pop. Each
/// operation post-multiplies, exactly like OG PoseStack
/// (translate/rotate/scale compose in call order).
#[derive(Clone, Debug)]
pub struct PoseStack {
    stack: Vec<Mat4>,
}

impl Default for PoseStack {
    fn default() -> Self {
        Self::new()
    }
}

impl PoseStack {
    pub fn new() -> Self {
        Self {
            stack: vec![Mat4::IDENTITY],
        }
    }
    pub fn from_matrix(matrix: Mat4) -> Self {
        Self {
            stack: vec![matrix],
        }
    }
    pub fn last(&self) -> Mat4 {
        *self.stack.last().expect("pose stack never empty")
    }
    pub fn push_pose(&mut self) {
        let last = self.last();
        self.stack.push(last);
    }
    pub fn pop_pose(&mut self) {
        if self.stack.len() > 1 {
            self.stack.pop();
        }
    }
    pub fn mul_pose(&mut self, matrix: Mat4) {
        let last = self.stack.last_mut().expect("pose stack never empty");
        *last = last.mul(matrix);
    }
    pub fn translate(&mut self, x: f32, y: f32, z: f32) {
        self.mul_pose(Mat4::translate(x, y, z));
    }
    pub fn scale(&mut self, x: f32, y: f32, z: f32) {
        self.mul_pose(Mat4::scale(x, y, z));
    }
    pub fn rotate_x_deg(&mut self, degrees: f32) {
        self.mul_pose(Mat4::rotate_x_deg(degrees));
    }
    pub fn rotate_y_deg(&mut self, degrees: f32) {
        self.mul_pose(Mat4::rotate_y_deg(degrees));
    }
    pub fn rotate_z_deg(&mut self, degrees: f32) {
        self.mul_pose(Mat4::rotate_z_deg(degrees));
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DynamicVertex {
    pub pos: [f32; 3],
    pub uv: [f32; 2],
    /// RGBA multiplier before lightmap: AO/directional
    /// shade/entity diffuse/tint already folded in.
    pub color: [f32; 4],
    /// Lightmap coordinates as OG UV2 bytes / 255:
    /// [block, sky], each level*16/255 for a discrete level.
    pub light: [f32; 2],
}

impl DynamicVertex {
    pub fn new(pos: [f32; 3], uv: [f32; 2], color: [f32; 4], light: [f32; 2]) -> Self {
        Self {
            pos,
            uv,
            color,
            light,
        }
    }
}

/// OG `BlendFunction` subset used by dynamic quads
/// (com/mojang/renderpearl/api/pipeline/BlendFunction,
/// decompiled 2026-12-31): TRANSLUCENT = SRC_ALPHA /
/// ONE_MINUS_SRC_ALPHA, OVERLAY = SRC_ALPHA / ONE
/// (celestial sun/moon/stars — their textures are opaque
/// black with a bright centre, so normal alpha blending
/// draws a black rectangle), CRUMBLING = DST_COLOR /
/// SRC_COLOR (destroy-stage multiply, RenderPipelines
/// .crumbling). Platform state only; the OG class ports
/// choose the mode, the GLES renderer applies it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BlendMode {
    #[default]
    Translucent,
    Overlay,
    Crumbling,
}

/// One dynamic textured quad. `texture` is a namespace-
/// stripped runtime texture id (`block/dirt`,
/// `entity/player/wide/steve`, `environment/celestial/sun`,
/// `misc/shadow`); the empty string means untextured colour.
#[derive(Clone, Debug, PartialEq)]
pub struct DynamicQuad {
    pub texture: String,
    pub vertices: [DynamicVertex; 4],
    pub blend: bool,
    pub blend_mode: BlendMode,
    pub depth_write: bool,
    pub depth_test: bool,
    pub cull: bool,
    pub alpha_cutoff: f32,
    pub apply_fog: bool,
    pub apply_lightmap: bool,
    /// G11 OG OverlayTexture mix (entity hurt/death red
    /// overlay ARGB 0xB2FF0000): fragment rgb mixes
    /// toward overlay.rgb by overlay.a. Zero = none.
    pub overlay: [f32; 4],
    /// OG crumbling depth-state polygon offset (1, 10):
    /// coplanar crack quads win over the block face.
    pub polygon_offset: bool,
}

impl DynamicQuad {
    pub fn new(texture: impl Into<String>, vertices: [DynamicVertex; 4]) -> Self {
        Self {
            texture: texture.into(),
            vertices,
            blend: false,
            blend_mode: BlendMode::Translucent,
            depth_write: true,
            depth_test: true,
            cull: true,
            alpha_cutoff: 0.0,
            apply_fog: true,
            apply_lightmap: true,
            overlay: [0.0; 4],
            polygon_offset: false,
        }
    }
}

/// OG entity diffuse lighting (shaders/include/light.glsl):
/// `min(1, (max(dot(light0,n),0)+max(dot(light1,n),0))*0.6+0.4)`
/// with Lighting.DIFFUSE_LIGHT_0/1 directions.
pub fn entity_diffuse(normal: [f32; 3]) -> f32 {
    let l0 = normalize([0.2, 1.0, -0.7]);
    let l1 = normalize([-0.2, 1.0, 0.7]);
    let d = dot(l0, normal).max(0.0) + dot(l1, normal).max(0.0);
    (d * 0.6 + 0.4).min(1.0)
}

pub fn normalize(v: [f32; 3]) -> [f32; 3] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len > 0.0 {
        [v[0] / len, v[1] / len, v[2] / len]
    } else {
        v
    }
}

pub fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Lightmap UV2 coordinate for a discrete level 0..=15:
/// OG packs level*16 into a byte; the shader receives
/// byte/255 and sample_lightmap adds 0.5/16 before the
/// lightmap curve floors coord*16 back to the level.
pub fn light_coord(level: i32) -> f32 {
    (level.clamp(0, 15) * 16) as f32 / 255.0
}

pub fn light_coords(block: i32, sky: i32) -> [f32; 2] {
    [light_coord(block), light_coord(sky)]
}

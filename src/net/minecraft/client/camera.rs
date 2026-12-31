//! Partial port of `net/minecraft/client/Camera` — C5
//! (workstream B), TESTED_PARTIAL (see tests/c5_meshing.rs).
//!
//! Decompiled individually 2026-12-30
//! (research/decompiled/primary/net/minecraft/client/Camera.java).
//! OG facts this subset preserves:
//! * `FORWARDS = (0,0,-1)`, `UP = (0,1,0)`, `LEFT = (-1,0,0)`.
//! * `setRotation(yRot, xRot)` builds
//!   `rotation.rotationYXZ(PI - yRot*DEG, -xRot*DEG, 0)` and
//!   rotates FORWARDS by it. Yaw (yRot) 0 therefore looks south
//!   (+Z), yaw 90 looks west (-X), yaw -90 east, yaw 180 north;
//!   pitch (xRot) positive looks down. Expanding that quaternion
//!   gives the forward vector
//!   `(-sin(yaw)*cos(pitch), -sin(pitch), cos(yaw)*cos(pitch))`
//!   (yaw/pitch in radians), which is what `forward()` computes.
//! * `BASE_HUD_FOV = 70` and the Options FOV default is 70
//!   degrees (vertical), hence `Camera::default().fov_deg == 70`.
//!
//! G7: third-person detached camera (distance 4.0,
//! mirrored front yaw+180/pitch negated, collision-shortened
//! zoom subset: sampled backward ray instead of OG's
//! 8-jitter clip, stated). Deferred: frustum culling,
//! projection state, fluid fog type detection. The matrix is
//! column-major (OpenGL/GLES convention, clip z in [-1, 1]),
//! built as perspective(fov, aspect, near, far) * view, where
//! view is the inverse of the OG camera rotation (right / up /
//! backward basis rows) translated by -pos.
//!
//! G11 (decompiled individually 2026-12-31,
//! research/decompiled/g11/): eyeHeight smoothing
//! (tick: eyeHeight += (entityEyeHeight-eyeHeight)*0.5F,
//! render lerp eyeHeightOld->eyeHeight — this is the
//! sneak/swim camera lowering), tickFov (fovModifier
//! lerp 0.5F toward AbstractClientPlayer
//! .getFieldOfViewModifier, clamped 0.1..1.5),
//! calculateFov (min(135, optionsFov * lerp(partial,
//! oldFovModifier, fovModifier))) and
//! modifyFovBasedOnDeathOrFluid (death zoom
//! (1-500/(min(deathTime+partial,20)+500))*2+1 divided
//! in, water/lava fog-type factor 0.85714287, both
//! scaled by fovEffectScale), calculateHudFov (70 with
//! the same death/fluid modify). The GameRenderer bob
//! stack multiplies the projection (proj * bob * view).

use super::camera_type::CameraType;
use crate::platform::render_math::Mat4;

/// OG detached camera distance (starter player scale 1).
pub const DETACHED_DISTANCE: f32 = 4.0;
/// OG Camera.BASE_HUD_FOV (first-person hand projection).
pub const BASE_HUD_FOV: f32 = 70.0;
/// OG Camera.MAX_FOV.
pub const MAX_FOV: f32 = 135.0;
/// OG modifyFovBasedOnDeathOrFluid fluid factor.
pub const FLUID_FOV_FACTOR: f32 = 0.85714287;

/// G11 OG Camera per-tick animation state: eyeHeight /
/// eyeHeightOld and fovModifier / oldFovModifier.
/// Starts at standing eye height / modifier 1 (OG fields
/// start 0 and converge in a few ticks after setEntity;
/// starting converged avoids a spawn dip OG only shows
/// on the first frames of a fresh Camera object —
/// stated adaptation).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraAnimState {
    pub eye_height: f32,
    pub eye_height_old: f32,
    pub fov_modifier: f32,
    pub old_fov_modifier: f32,
}

impl Default for CameraAnimState {
    fn default() -> Self {
        Self::new(1.62)
    }
}

impl CameraAnimState {
    pub fn new(eye_height: f32) -> Self {
        Self {
            eye_height,
            eye_height_old: eye_height,
            fov_modifier: 1.0,
            old_fov_modifier: 1.0,
        }
    }

    /// OG Camera.tick eye-height half + tickFov:
    /// eyeHeightOld = eyeHeight; eyeHeight +=
    /// (entityEyeHeight - eyeHeight) * 0.5F;
    /// oldFovModifier = fovModifier; fovModifier +=
    /// (target - fovModifier) * 0.5F, clamped 0.1..1.5.
    pub fn tick(&mut self, entity_eye_height: f32, target_fov_modifier: f32) {
        self.eye_height_old = self.eye_height;
        self.eye_height += (entity_eye_height - self.eye_height) * 0.5;
        self.old_fov_modifier = self.fov_modifier;
        self.fov_modifier += (target_fov_modifier - self.fov_modifier) * 0.5;
        self.fov_modifier = self.fov_modifier.clamp(0.1, 1.5);
    }

    /// Render eye height: lerp(partial, old, current).
    pub fn interpolated_eye_height(&self, partial: f32) -> f32 {
        self.eye_height_old + (self.eye_height - self.eye_height_old) * partial
    }

    /// OG calculateFov + modifyFovBasedOnDeathOrFluid.
    /// `death_time` is Some(deathTime) when the camera
    /// entity is deadOrDying; `in_fluid_fog` when the
    /// fog type is WATER or LAVA.
    pub fn calculate_fov(
        &self,
        partial: f32,
        options_fov: i32,
        effect_scale: f32,
        death_time: Option<i32>,
        in_fluid_fog: bool,
    ) -> f32 {
        let modifier =
            self.old_fov_modifier + (self.fov_modifier - self.old_fov_modifier) * partial;
        let fov = MAX_FOV.min(options_fov as f32 * modifier);
        modify_fov_based_on_death_or_fluid(partial, fov, effect_scale, death_time, in_fluid_fog)
    }

    /// OG calculateHudFov: BASE_HUD_FOV with the same
    /// death/fluid modify (hand FOV zooms on death and
    /// narrows underwater, exactly like the world).
    pub fn calculate_hud_fov(
        &self,
        partial: f32,
        effect_scale: f32,
        death_time: Option<i32>,
        in_fluid_fog: bool,
    ) -> f32 {
        modify_fov_based_on_death_or_fluid(
            partial,
            BASE_HUD_FOV,
            effect_scale,
            death_time,
            in_fluid_fog,
        )
    }
}

/// OG Camera.modifyFovBasedOnDeathOrFluid.
pub fn modify_fov_based_on_death_or_fluid(
    partial: f32,
    mut fov: f32,
    effect_scale: f32,
    death_time: Option<i32>,
    in_fluid_fog: bool,
) -> f32 {
    if let Some(death_time) = death_time {
        let duration = (death_time as f32 + partial).min(20.0);
        let death_zoom = (1.0 - 500.0 / (duration + 500.0)) * 2.0 + 1.0;
        fov /= 1.0 + (death_zoom - 1.0) * effect_scale;
    }
    if in_fluid_fog {
        fov *= 1.0 + (FLUID_FOV_FACTOR - 1.0) * effect_scale;
    }
    fov
}

/// Eye position + OG yaw/pitch (degrees) + vertical FOV (degrees).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    /// Eye position in world coordinates.
    pub pos: [f32; 3],
    /// OG yRot: 0 = south (+Z), 90 = west, -90 = east, 180 = north.
    pub yaw_deg: f32,
    /// OG xRot: positive looks down, negative looks up.
    pub pitch_deg: f32,
    /// Vertical field of view in degrees (OG default 70).
    pub fov_deg: f32,
    /// G11 GameRenderer bob stack (bobHurt + bobView),
    /// multiplied into the projection: proj * bob * view.
    pub bob: Mat4,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            pos: [0.0, 0.0, 0.0],
            yaw_deg: 0.0,
            pitch_deg: 0.0,
            fov_deg: 70.0,
            bob: Mat4::IDENTITY,
        }
    }
}

impl Camera {
    pub fn new(pos: [f32; 3], yaw_deg: f32, pitch_deg: f32) -> Self {
        Self {
            pos,
            yaw_deg,
            pitch_deg,
            ..Self::default()
        }
    }

    /// Unit forward vector, OG convention (see module docs):
    /// yaw 0 / pitch 0 -> +Z (south); pitch +90 -> straight down.
    pub fn forward(&self) -> [f32; 3] {
        let yaw = self.yaw_deg.to_radians();
        let pitch = self.pitch_deg.to_radians();
        [
            -yaw.sin() * pitch.cos(),
            -pitch.sin(),
            yaw.cos() * pitch.cos(),
        ]
    }

    /// Unit right vector: OG LEFT (-1,0,0) rotated by the camera
    /// rotation, negated. Yaw 0 -> -X (west is right when facing
    /// south).
    pub fn right(&self) -> [f32; 3] {
        let yaw = self.yaw_deg.to_radians();
        [-yaw.cos(), 0.0, -yaw.sin()]
    }

    /// Unit up vector: OG UP (0,1,0) rotated by the camera
    /// rotation.
    pub fn up(&self) -> [f32; 3] {
        let yaw = self.yaw_deg.to_radians();
        let pitch = self.pitch_deg.to_radians();
        [
            -pitch.sin() * yaw.sin(),
            pitch.cos(),
            pitch.sin() * yaw.cos(),
        ]
    }

    /// G7 detached camera for CameraType: first person is
    /// the eye camera; third-back moves backward along
    /// forward by `zoom`; third-front mirrors yaw/pitch
    /// first (OG Camera setup), then moves backward.
    pub fn detached(
        eye: [f32; 3],
        yaw_deg: f32,
        pitch_deg: f32,
        fov_deg: f32,
        camera_type: CameraType,
        zoom: f32,
    ) -> Self {
        let (yaw, pitch) = if camera_type.is_mirrored() {
            (yaw_deg + 180.0, -pitch_deg)
        } else {
            (yaw_deg, pitch_deg)
        };
        let mut camera = Self {
            pos: eye,
            yaw_deg: yaw,
            pitch_deg: pitch,
            fov_deg,
            bob: Mat4::IDENTITY,
        };
        if !camera_type.is_first_person() {
            let f = camera.forward();
            camera.pos = [
                eye[0] - f[0] * zoom,
                eye[1] - f[1] * zoom,
                eye[2] - f[2] * zoom,
            ];
        }
        camera
    }

    /// Collision-shortened zoom subset (OG getMaxZoom):
    /// step backward from the eye in 0.05 increments and
    /// stop before entering a solid block. `is_solid`
    /// takes block coordinates.
    pub fn max_zoom(
        eye: [f32; 3],
        yaw_deg: f32,
        pitch_deg: f32,
        camera_type: CameraType,
        desired: f32,
        is_solid: &dyn Fn(i32, i32, i32) -> bool,
    ) -> f32 {
        if camera_type.is_first_person() {
            return 0.0;
        }
        let (yaw, pitch) = if camera_type.is_mirrored() {
            (yaw_deg + 180.0, -pitch_deg)
        } else {
            (yaw_deg, pitch_deg)
        };
        let camera = Self::new(eye, yaw, pitch);
        let f = camera.forward();
        let mut zoom = 0.0f32;
        while zoom < desired {
            let next = (zoom + 0.05).min(desired);
            let pos = [
                eye[0] - f[0] * next,
                eye[1] - f[1] * next,
                eye[2] - f[2] * next,
            ];
            if is_solid(
                pos[0].floor() as i32,
                pos[1].floor() as i32,
                pos[2].floor() as i32,
            ) {
                break;
            }
            zoom = next;
        }
        zoom
    }

    /// Column-major view-projection matrix:
    /// perspective(vertical fov, aspect, near, far) * view.
    /// `aspect` is width / height. Clip space is the GLES
    /// convention (z in [-1, 1] after divide).
    pub fn view_projection(&self, aspect: f32, near: f32, far: f32) -> [f32; 16] {
        let f = self.forward();
        let r = self.right();
        let u = self.up();
        let p = self.pos;
        // View matrix rows: right, up, backward (-forward), each
        // with -basis . pos translation. Stored column-major.
        let view: [f32; 16] = [
            r[0],
            u[0],
            -f[0],
            0.0, // column 0
            r[1],
            u[1],
            -f[1],
            0.0, // column 1
            r[2],
            u[2],
            -f[2],
            0.0, // column 2
            -dot(r, p),
            -dot(u, p),
            dot(f, p),
            1.0, // column 3
        ];
        let t = 1.0 / (self.fov_deg.to_radians() * 0.5).tan();
        let proj: [f32; 16] = [
            t / aspect,
            0.0,
            0.0,
            0.0,
            0.0,
            t,
            0.0,
            0.0,
            0.0,
            0.0,
            (far + near) / (near - far),
            -1.0,
            0.0,
            0.0,
            2.0 * far * near / (near - far),
            0.0,
        ];
        // G11: OG projectionMatrix.mul(bobStack) before
        // the view transform: proj * bob * view.
        let proj_bob = multiply(&proj, &self.bob.0);
        multiply(&proj_bob, &view)
    }
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Column-major 4x4 multiply: returns a * b.
fn multiply(a: &[f32; 16], b: &[f32; 16]) -> [f32; 16] {
    let mut out = [0.0f32; 16];
    for col in 0..4 {
        for row in 0..4 {
            let mut sum = 0.0;
            for k in 0..4 {
                sum += a[k * 4 + row] * b[col * 4 + k];
            }
            out[col * 4 + row] = sum;
        }
    }
    out
}

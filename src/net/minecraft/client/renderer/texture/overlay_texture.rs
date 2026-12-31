//! Partial port of
//! `net/minecraft/client/renderer/texture/OverlayTexture`
//! — G11, TESTED_PARTIAL (tests/g11_bobbing.rs).
//!
//! Decompiled individually 2026-12-31: 16x16 overlay
//! texture; red row (hurt/death flash) pixel ARGB
//! 0xB2FF0000, white row 0xB2FFFFFF, rest transparent.
//! The entity fragment shader mixes diffuse rgb toward
//! the overlay rgb by overlay alpha; our dynamic-quad
//! pipeline carries the same mix per quad (platform
//! render_math DynamicQuad.overlay). Texture upload /
//! UV packing deferred (mix applied directly, stated).

/// OG OverlayTexture.SIZE.
pub const SIZE: i32 = 16;
/// OG RED_OVERLAY_V row.
pub const RED_OVERLAY_V: f32 = 3.0 / 16.0;
/// OG WHITE_OVERLAY_V row.
pub const WHITE_OVERLAY_V: f32 = 10.0 / 16.0;
/// OG red overlay pixel 0xB2FF0000.
pub const RED_OVERLAY_PIXEL: u32 = 0xB2FF_0000;
/// Red overlay as [r, g, b, a] shader mix (alpha 178/255).
pub const RED_OVERLAY_MIX: [f32; 4] = [1.0, 0.0, 0.0, 178.0 / 255.0];
/// OG NO_OVERLAY packed coords (u=0, v=10 row): no mix.
pub const NO_OVERLAY_MIX: [f32; 4] = [0.0, 0.0, 0.0, 0.0];

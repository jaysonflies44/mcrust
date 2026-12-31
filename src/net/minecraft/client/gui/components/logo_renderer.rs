//! Port of `net.minecraft.client.gui.components.LogoRenderer`
//! (26.4.1, decompiled individually + JAR-checked, H GUI fix;
//! Jayson-ordered temporary use of the OG title logo in place
//! of the MC RUST logo, which stays in the repo unused).
//!
//! Textures are runtime-extracted from the downloaded client
//! JAR (never embedded): minecraft.png (1024x256 px, logical
//! 256x64) blitted 256x44 at (width/2-128, 30); edition.png
//! (512x64 px, logical 128x16) blitted 128x14 at
//! (width/2-64, 30+44-7=67). Easter-egg minceraft.png
//! (1e-4 chance in OG) is deferred, stated. Before the asset
//! download completes there is no logo texture on device:
//! the bootstrap/download screen shows no title logo (the
//! title screen itself only appears after assets load).

/// Runtime texture names (platform::gui_assets TEXTURES).
pub const MINECRAFT_LOGO: &str = "title/minecraft";
pub const MINECRAFT_EDITION: &str = "title/edition";
/// OG LOGO_WIDTH / LOGO_HEIGHT / DEFAULT_HEIGHT_OFFSET.
pub const LOGO_WIDTH: i32 = 256;
pub const LOGO_HEIGHT: i32 = 44;
pub const DEFAULT_HEIGHT_OFFSET: i32 = 30;
/// OG logical texture sizes the blit UVs are computed from.
pub const LOGO_TEXTURE_WIDTH: i32 = 256;
pub const LOGO_TEXTURE_HEIGHT: i32 = 64;
pub const EDITION_WIDTH: i32 = 128;
pub const EDITION_HEIGHT: i32 = 14;
pub const EDITION_TEXTURE_WIDTH: i32 = 128;
pub const EDITION_TEXTURE_HEIGHT: i32 = 16;
/// OG EDITION_LOGO_OVERLAP.
pub const EDITION_LOGO_OVERLAP: i32 = 7;

/// (x, y, w, h, u1, v1) for the logo blit at screen width.
pub fn logo_rect(width: i32) -> (i32, i32, i32, i32, f32, f32) {
    (
        width / 2 - LOGO_WIDTH / 2,
        DEFAULT_HEIGHT_OFFSET,
        LOGO_WIDTH,
        LOGO_HEIGHT,
        LOGO_WIDTH as f32 / LOGO_TEXTURE_WIDTH as f32,
        LOGO_HEIGHT as f32 / LOGO_TEXTURE_HEIGHT as f32,
    )
}

/// (x, y, w, h, u1, v1) for the edition subtitle blit.
pub fn edition_rect(width: i32) -> (i32, i32, i32, i32, f32, f32) {
    (
        width / 2 - EDITION_WIDTH / 2,
        DEFAULT_HEIGHT_OFFSET + LOGO_HEIGHT - EDITION_LOGO_OVERLAP,
        EDITION_WIDTH,
        EDITION_HEIGHT,
        EDITION_WIDTH as f32 / EDITION_TEXTURE_WIDTH as f32,
        EDITION_HEIGHT as f32 / EDITION_TEXTURE_HEIGHT as f32,
    )
}

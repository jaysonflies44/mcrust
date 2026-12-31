//! Port of `net.minecraft.client.gui.screens.FaviconTexture`
//! (26.4.1, decompiled individually + JAR-checked, H GUI fix).
//!
//! OG: world icon is `icon.png` in the world folder, must be
//! exactly 64x64 (upload rejects other sizes), drawn 32x32 in
//! WorldSelectionList; when absent/invalid the texture is
//! `textures/misc/unknown_server.png` (NOT unknown_pack).
//! EditWorldScreen's Reset Icon button deletes icon.png.
//! No icon-capture call exists in the 26.4.1 client JAR
//! (checked: only load + reset/delete); capturing the
//! in-world frame into icon.png on pause/save-quit is a
//! Jayson-ordered McRust addition, implemented in platform
//! glue (gui.rs readback + own PNG encoder).

/// OG WIDTH / HEIGHT: icon.png must be exactly this.
pub const WIDTH: u32 = 64;
pub const HEIGHT: u32 = 64;
/// OG MISSING_LOCATION runtime texture name.
pub const MISSING_TEXTURE: &str = "misc/unknown_server";
/// WorldSelectionList ICON_SIZE (drawn size).
pub const DRAW_SIZE: i32 = 32;

pub fn is_valid_icon_size(width: u32, height: u32) -> bool {
    width == WIDTH && height == HEIGHT
}

/// Centre-crop to square + box-downscale RGBA8 (top row
/// first) to the 64x64 icon. Used by the Jayson-ordered
/// framebuffer capture; pure and host-testable.
pub fn to_icon_rgba(rgba: &[u8], width: u32, height: u32) -> Option<Vec<u8>> {
    if width == 0 || height == 0 || rgba.len() < (width * height * 4) as usize {
        return None;
    }
    let side = width.min(height);
    let ox = (width - side) / 2;
    let oy = (height - side) / 2;
    let mut out = vec![0u8; (WIDTH * HEIGHT * 4) as usize];
    for y in 0..HEIGHT {
        // Source span for this output row.
        let sy0 = oy + y * side / HEIGHT;
        let sy1 = (oy + (y + 1) * side / HEIGHT).max(sy0 + 1).min(oy + side);
        for x in 0..WIDTH {
            let sx0 = ox + x * side / WIDTH;
            let sx1 = (ox + (x + 1) * side / WIDTH).max(sx0 + 1).min(ox + side);
            let mut sum = [0u64; 4];
            let mut n = 0u64;
            for sy in sy0..sy1 {
                for sx in sx0..sx1 {
                    let i = ((sy * width + sx) * 4) as usize;
                    for c in 0..4 {
                        sum[c] += rgba[i + c] as u64;
                    }
                    n += 1;
                }
            }
            let o = ((y * WIDTH + x) * 4) as usize;
            for c in 0..4 {
                out[o + c] = (sum[c] / n.max(1)) as u8;
            }
            out[o + 3] = 255;
        }
    }
    Some(out)
}

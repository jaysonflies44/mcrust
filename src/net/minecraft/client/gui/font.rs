//! C8 subset port of `net.minecraft.client.gui.Font` +
//! BitmapProvider glyph metrics (tools/evidence_c8.py):
//! lineHeight 9, ascii provider ascent 7 / height 8 (16x16
//! cells in the 128x128 sheet), advance =
//! (int)(0.5 + actualGlyphWidth * pixelScale) + 1 where
//! actualGlyphWidth is the rightmost non-transparent column
//! plus one; space advance 4 (space provider). Only the ascii
//! sheet is loaded in the base; nonlatin/accented/unifont
//! providers deferred, unknown glyphs render as '?'.

pub const LINE_HEIGHT: i32 = 9;
pub const ASCII_ASCENT: i32 = 7;
pub const ASCII_HEIGHT: i32 = 8;
pub const SPACE_ADVANCE: i32 = 4;

#[derive(Clone, Debug)]
pub struct AsciiFont {
    /// Advance per codepoint 0..256 (chars grid from OG
    /// font/include/default.json at runtime).
    pub advances: [i32; 256],
    /// Cell (col,row) per codepoint, None if absent.
    pub cells: [Option<(u8, u8)>; 256],
}

impl AsciiFont {
    /// Build from decoded ascii.png RGBA + the chars grid
    /// (16 strings of 16 codepoints, OG JSON shape).
    pub fn from_sheet(
        rgba: &[u8],
        width: usize,
        height: usize,
        grid: &[Vec<u32>],
    ) -> Result<Self, String> {
        if grid.is_empty() || grid[0].is_empty() {
            return Err("empty font grid".into());
        }
        let cols = grid[0].len();
        let rows = grid.len();
        let glyph_w = width / cols;
        let glyph_h = height / rows;
        if glyph_w == 0 || glyph_h == 0 {
            return Err("font sheet smaller than grid".into());
        }
        let pixel_scale = ASCII_HEIGHT as f32 / glyph_h as f32;
        let mut advances = [SPACE_ADVANCE; 256];
        let mut cells = [None; 256];
        for (row, line) in grid.iter().enumerate() {
            for (col, &cp) in line.iter().enumerate() {
                if cp == 0 || cp >= 256 {
                    continue;
                }
                // getActualGlyphWidth: scan columns right-to-left
                // for any non-transparent pixel. (ascii.png is
                // palette+tRNS: transparent pixels carry white
                // RGB, so RGB must not count — G4 screenshot
                // eyeball caught advance=9 garble.)
                let mut actual = 0usize;
                'outer: for gx in (0..glyph_w).rev() {
                    for gy in 0..glyph_h {
                        let x = col * glyph_w + gx;
                        let y = row * glyph_h + gy;
                        let i = (y * width + x) * 4;
                        if i + 3 < rgba.len() && rgba[i + 3] != 0 {
                            actual = gx + 1;
                            break 'outer;
                        }
                    }
                }
                advances[cp as usize] = (0.5 + actual as f32 * pixel_scale) as i32 + 1;
                cells[cp as usize] = Some((col as u8, row as u8));
            }
        }
        advances[' ' as usize] = SPACE_ADVANCE;
        Ok(Self { advances, cells })
    }

    pub fn advance(&self, ch: char) -> i32 {
        let cp = ch as u32;
        if cp < 256 {
            self.advances[cp as usize]
        } else {
            self.advances['?' as usize]
        }
    }
    pub fn cell(&self, ch: char) -> Option<(u8, u8)> {
        let cp = ch as u32;
        if cp < 256 {
            self.cells[cp as usize].or(self.cells['?' as usize])
        } else {
            self.cells['?' as usize]
        }
    }
    /// Font.width: ceil of summed advances (integers here).
    pub fn width(&self, text: &str) -> i32 {
        text.chars().map(|c| self.advance(c)).sum()
    }
}

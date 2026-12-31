//! PNG decoder (ISO/IEC 15948), implemented here with zero external
//! crates (C5 platform decoders).
//!
//! Scope is the starter-texture set plus the straightforward general
//! cases: colour types 0 (grayscale), 2 (RGB), 3 (palette, with PLTE
//! and tRNS), 4 (grayscale+alpha) and 6 (RGBA); bit depths 1/2/4/8
//! for grayscale and palette (sub-byte samples unpacked MSB-first),
//! 8 and 16 for the rest. All five scanline filters, multiple IDAT
//! chunks, and per-chunk CRC-32 verification are supported. tRNS is
//! honoured for palette, grayscale and RGB images.
//!
//! Deliberate choices, documented so nobody mistakes them for parity
//! bugs later:
//! - Interlaced (Adam7) images are rejected with a clear error; OG
//!   starter textures are not interlaced.
//! - No gamma/colour-profile conversion: `gAMA`/`iCCP`/`sRGB` chunks
//!   are ignored and samples are returned raw, matching how the game
//!   uploads texture bytes.
//! - 16-bit samples are reduced to their most significant byte.
//! - Sub-byte grayscale samples are scaled to the full 0–255 range
//!   (×17 for 4-bit, etc.), as the PNG spec's sample scaling implies.

use super::inflate::zlib_decompress;
use super::zip::crc32;

const SIGNATURE: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];

/// A decoded PNG as tightly packed RGBA8, row-major, top row first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PngImage {
    pub width: u32,
    pub height: u32,
    /// `width * height * 4` bytes.
    pub rgba: Vec<u8>,
}

struct Ihdr {
    width: u32,
    height: u32,
    bit_depth: u8,
    color_type: u8,
}

fn channels(color_type: u8) -> Result<usize, String> {
    match color_type {
        0 | 3 => Ok(1),
        2 => Ok(3),
        4 => Ok(2),
        6 => Ok(4),
        other => Err(format!("png: unknown colour type {other}")),
    }
}

fn valid_bit_depth(color_type: u8, bit_depth: u8) -> bool {
    match color_type {
        0 => matches!(bit_depth, 1 | 2 | 4 | 8 | 16),
        3 => matches!(bit_depth, 1 | 2 | 4 | 8),
        2 | 4 | 6 => matches!(bit_depth, 8 | 16),
        _ => false,
    }
}

/// Decode a PNG file to RGBA8. See the module docs for the supported
/// colour types / bit depths and the documented non-goals.
pub fn decode_png(data: &[u8]) -> Result<PngImage, String> {
    if data.len() < SIGNATURE.len() || data[..8] != SIGNATURE {
        return Err("png: bad signature (not a PNG file)".to_string());
    }
    let mut pos = 8usize;
    let mut ihdr: Option<Ihdr> = None;
    let mut palette: Vec<[u8; 3]> = Vec::new();
    let mut trns: Vec<u8> = Vec::new();
    let mut idat: Vec<u8> = Vec::new();
    let mut seen_idat = false;
    let mut seen_iend = false;

    while pos < data.len() {
        if pos + 8 > data.len() {
            return Err("png: truncated chunk header".to_string());
        }
        let length =
            u32::from_be_bytes([data[pos], data[pos + 1], data[pos + 2], data[pos + 3]]) as usize;
        let chunk_type = &data[pos + 4..pos + 8];
        let chunk_start = pos + 8;
        let chunk_end = chunk_start
            .checked_add(length)
            .filter(|&end| end + 4 <= data.len())
            .ok_or_else(|| {
                format!(
                    "png: chunk {} extends past end of file",
                    String::from_utf8_lossy(chunk_type)
                )
            })?;
        let chunk = &data[chunk_start..chunk_end];
        let stored_crc = u32::from_be_bytes([
            data[chunk_end],
            data[chunk_end + 1],
            data[chunk_end + 2],
            data[chunk_end + 3],
        ]);
        let mut crc_input = Vec::with_capacity(4 + length);
        crc_input.extend_from_slice(chunk_type);
        crc_input.extend_from_slice(chunk);
        let actual_crc = crc32(&crc_input);
        if actual_crc != stored_crc {
            return Err(format!(
                "png: CRC-32 mismatch in chunk {} (stored {stored_crc:#010x}, computed {actual_crc:#010x})",
                String::from_utf8_lossy(chunk_type)
            ));
        }

        match chunk_type {
            b"IHDR" => {
                if ihdr.is_some() {
                    return Err("png: duplicate IHDR chunk".to_string());
                }
                if pos != 8 {
                    return Err("png: IHDR is not the first chunk".to_string());
                }
                if length != 13 {
                    return Err(format!("png: IHDR length {length}, expected 13"));
                }
                let width = u32::from_be_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
                let height = u32::from_be_bytes([chunk[4], chunk[5], chunk[6], chunk[7]]);
                if width == 0 || height == 0 {
                    return Err(format!("png: zero dimension ({width}x{height})"));
                }
                // Bound the RGBA allocation well below inflate's cap.
                if (width as u64) * (height as u64) > 64 * 1024 * 1024 {
                    return Err(format!("png: image {width}x{height} too large"));
                }
                let bit_depth = chunk[8];
                let color_type = chunk[9];
                channels(color_type)?;
                if !valid_bit_depth(color_type, bit_depth) {
                    return Err(format!(
                        "png: bit depth {bit_depth} not valid for colour type {color_type}"
                    ));
                }
                if chunk[10] != 0 {
                    return Err(format!("png: unknown compression method {}", chunk[10]));
                }
                if chunk[11] != 0 {
                    return Err(format!("png: unknown filter method {}", chunk[11]));
                }
                match chunk[12] {
                    0 => {}
                    1 => return Err("png: interlaced (Adam7) images not supported".to_string()),
                    other => return Err(format!("png: unknown interlace method {other}")),
                }
                ihdr = Some(Ihdr {
                    width,
                    height,
                    bit_depth,
                    color_type,
                });
            }
            b"PLTE" => {
                if seen_idat {
                    return Err("png: PLTE chunk after IDAT".to_string());
                }
                if !palette.is_empty() {
                    return Err("png: duplicate PLTE chunk".to_string());
                }
                if length % 3 != 0 || length == 0 || length / 3 > 256 {
                    return Err(format!("png: invalid PLTE length {length}"));
                }
                palette = chunk.as_chunks::<3>().0.to_vec();
            }
            b"tRNS" => {
                if seen_idat {
                    return Err("png: tRNS chunk after IDAT".to_string());
                }
                trns = chunk.to_vec();
            }
            b"IDAT" => {
                seen_idat = true;
                idat.extend_from_slice(chunk);
            }
            b"IEND" => {
                seen_iend = true;
                break;
            }
            _ => {
                // Unknown critical chunk (uppercase first letter):
                // the spec says a decoder that doesn't understand it
                // must not render the image. Ancillary chunks
                // (gAMA, tEXt, ...) are safely ignored — raw samples,
                // no gamma conversion (module docs).
                if chunk_type[0].is_ascii_uppercase() {
                    return Err(format!(
                        "png: unknown critical chunk {}",
                        String::from_utf8_lossy(chunk_type)
                    ));
                }
            }
        }
        pos = chunk_end + 4;
    }

    let ihdr = ihdr.ok_or_else(|| "png: missing IHDR chunk".to_string())?;
    if !seen_iend {
        return Err("png: missing IEND chunk (truncated file)".to_string());
    }
    if !seen_idat {
        return Err("png: missing IDAT chunk".to_string());
    }
    if ihdr.color_type == 3 && palette.is_empty() {
        return Err("png: palette image without PLTE chunk".to_string());
    }

    let channel_count = channels(ihdr.color_type)?;
    let bits_per_pixel = channel_count * ihdr.bit_depth as usize;
    let row_bytes = (ihdr.width as usize * bits_per_pixel).div_ceil(8);
    let raw = zlib_decompress(&idat).map_err(|e| format!("png: cannot inflate IDAT: {e}"))?;
    let expected = ihdr.height as usize * (1 + row_bytes);
    if raw.len() != expected {
        return Err(format!(
            "png: decompressed IDAT is {} bytes, expected {expected} for {}x{}",
            raw.len(),
            ihdr.width,
            ihdr.height
        ));
    }
    // Filter "bytes per pixel" rounds up, minimum 1 (PNG spec §9.2).
    let filter_bpp = bits_per_pixel.div_ceil(8).max(1);
    let rows = unfilter(&raw, row_bytes, filter_bpp, ihdr.height as usize)?;

    let mut rgba = Vec::with_capacity(ihdr.width as usize * ihdr.height as usize * 4);
    for row in &rows {
        for x in 0..ihdr.width as usize {
            let pixel = sample_pixel(&ihdr, &palette, &trns, row, x)?;
            rgba.extend_from_slice(&pixel);
        }
    }
    Ok(PngImage {
        width: ihdr.width,
        height: ihdr.height,
        rgba,
    })
}

fn unfilter(
    raw: &[u8],
    row_bytes: usize,
    bpp: usize,
    height: usize,
) -> Result<Vec<Vec<u8>>, String> {
    let mut rows: Vec<Vec<u8>> = Vec::with_capacity(height);
    for y in 0..height {
        let start = y * (1 + row_bytes);
        let filter = raw[start];
        let filtered = &raw[start + 1..start + 1 + row_bytes];
        let mut row = vec![0u8; row_bytes];
        for i in 0..row_bytes {
            let left = if i >= bpp { row[i - bpp] } else { 0 };
            let up = if y > 0 { rows[y - 1][i] } else { 0 };
            let up_left = if y > 0 && i >= bpp {
                rows[y - 1][i - bpp]
            } else {
                0
            };
            let predictor = match filter {
                0 => 0,
                1 => left,
                2 => up,
                3 => ((left as u16 + up as u16) / 2) as u8,
                4 => paeth(left, up, up_left),
                other => return Err(format!("png: unknown scanline filter {other}")),
            };
            row[i] = filtered[i].wrapping_add(predictor);
        }
        rows.push(row);
    }
    Ok(rows)
}

fn paeth(a: u8, b: u8, c: u8) -> u8 {
    let a = a as i32;
    let b = b as i32;
    let c = c as i32;
    let p = a + b - c;
    let pa = (p - a).abs();
    let pb = (p - b).abs();
    let pc = (p - c).abs();
    if pa <= pb && pa <= pc {
        a as u8
    } else if pb <= pc {
        b as u8
    } else {
        c as u8
    }
}

/// Read sample `index` (counting channels) from an unfiltered row.
/// Returns the raw sample value at the image's bit depth.
fn sample(row: &[u8], index: usize, bit_depth: u8) -> u16 {
    match bit_depth {
        16 => {
            let byte = index * 2;
            u16::from_be_bytes([row[byte], row[byte + 1]])
        }
        8 => row[index] as u16,
        1 | 2 | 4 => {
            let bits = bit_depth as usize;
            let bit_pos = index * bits;
            let byte = row[bit_pos / 8];
            let shift = 8 - bits - (bit_pos % 8);
            let mask = ((1u16 << bits) - 1) as u8;
            ((byte >> shift) & mask) as u16
        }
        _ => unreachable!("bit depth validated in IHDR"),
    }
}

/// Scale a raw sample to 8 bits: sub-byte grayscale replicates across
/// the range (4-bit ×17), 16-bit keeps the high byte.
fn to_u8(value: u16, bit_depth: u8) -> u8 {
    match bit_depth {
        1 => (value * 255) as u8,
        2 => (value * 85) as u8,
        4 => (value * 17) as u8,
        8 => value as u8,
        16 => (value >> 8) as u8,
        _ => unreachable!("bit depth validated in IHDR"),
    }
}

fn trns_u16(trns: &[u8], offset: usize) -> Option<u16> {
    trns.get(offset..offset + 2)
        .map(|bytes| u16::from_be_bytes([bytes[0], bytes[1]]))
}

fn sample_pixel(
    ihdr: &Ihdr,
    palette: &[[u8; 3]],
    trns: &[u8],
    row: &[u8],
    x: usize,
) -> Result<[u8; 4], String> {
    let depth = ihdr.bit_depth;
    match ihdr.color_type {
        0 => {
            let gray = sample(row, x, depth);
            let alpha = if trns_u16(trns, 0) == Some(gray) && !trns.is_empty() {
                0
            } else {
                255
            };
            let g = to_u8(gray, depth);
            Ok([g, g, g, alpha])
        }
        2 => {
            let r = sample(row, x * 3, depth);
            let g = sample(row, x * 3 + 1, depth);
            let b = sample(row, x * 3 + 2, depth);
            let transparent = !trns.is_empty()
                && trns_u16(trns, 0) == Some(r)
                && trns_u16(trns, 2) == Some(g)
                && trns_u16(trns, 4) == Some(b);
            Ok([
                to_u8(r, depth),
                to_u8(g, depth),
                to_u8(b, depth),
                if transparent { 0 } else { 255 },
            ])
        }
        3 => {
            let index = sample(row, x, depth) as usize;
            let rgb = palette.get(index).ok_or_else(|| {
                format!(
                    "png: palette index {index} out of range ({} entries)",
                    palette.len()
                )
            })?;
            let alpha = trns.get(index).copied().unwrap_or(255);
            Ok([rgb[0], rgb[1], rgb[2], alpha])
        }
        4 => {
            let g = to_u8(sample(row, x * 2, depth), depth);
            let a = to_u8(sample(row, x * 2 + 1, depth), depth);
            Ok([g, g, g, a])
        }
        6 => Ok([
            to_u8(sample(row, x * 4, depth), depth),
            to_u8(sample(row, x * 4 + 1, depth), depth),
            to_u8(sample(row, x * 4 + 2, depth), depth),
            to_u8(sample(row, x * 4 + 3, depth), depth),
        ]),
        _ => unreachable!("colour type validated in IHDR"),
    }
}

/// Own PNG encoder (RGBA8, filter-none scanlines, zlib
/// stored blocks): world icon.png capture (Jayson-ordered;
/// OG 26.4.1 only loads icon.png). Round-trips through
/// decode_png above.
pub fn encode_png_rgba(width: u32, height: u32, rgba: &[u8]) -> Result<Vec<u8>, String> {
    if width == 0 || height == 0 || rgba.len() < (width * height * 4) as usize {
        return Err("png encode: bad dimensions/buffer".into());
    }
    let mut raw = Vec::with_capacity((width * 4 + 1) as usize * height as usize);
    for y in 0..height as usize {
        raw.push(0); // filter: none
        let row = y * width as usize * 4;
        raw.extend_from_slice(&rgba[row..row + width as usize * 4]);
    }
    // zlib stream of stored (uncompressed) deflate blocks.
    let mut idat = vec![0x78, 0x01];
    let mut chunks = raw.chunks(65535).peekable();
    while let Some(chunk) = chunks.next() {
        idat.push(if chunks.peek().is_none() { 1 } else { 0 });
        let len = chunk.len() as u16;
        idat.extend_from_slice(&len.to_le_bytes());
        idat.extend_from_slice(&(!len).to_le_bytes());
        idat.extend_from_slice(chunk);
    }
    let mut adler: u32 = 1;
    for &b in &raw {
        let a = (adler & 0xffff) + b as u32;
        let a = if a >= 65521 { a - 65521 } else { a };
        let hi = ((adler >> 16) + a) % 65521;
        adler = (hi << 16) | a;
    }
    idat.extend_from_slice(&adler.to_be_bytes());

    fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        out.extend_from_slice(kind);
        out.extend_from_slice(data);
        let mut crc_data = Vec::with_capacity(4 + data.len());
        crc_data.extend_from_slice(kind);
        crc_data.extend_from_slice(data);
        out.extend_from_slice(&crc32(&crc_data).to_be_bytes());
    }
    let mut out = SIGNATURE.to_vec();
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]); // 8-bit RGBA
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(&mut out, b"IDAT", &idat);
    chunk(&mut out, b"IEND", &[]);
    Ok(out)
}

//! C9: DEFLATE compressor (RFC 1951) + zlib (RFC 1950) and
//! gzip (RFC 1952) wrappers, zero external crates. C5 shipped
//! only the inflate side; save/load needs compression for
//! NbtIo.writeCompressed (gzip) and RegionFile chunk records
//! (zlib). Fixed-Huffman LZ77 (greedy hash chains) with a
//! stored-block fallback when that is smaller; output is a
//! standard stream any inflater (incl. Java's) reads — the
//! exact compressed bytes are not claimed to match Java's
//! Deflater output, only the format.

use super::inflate::inflate;

struct BitWriter {
    out: Vec<u8>,
    acc: u32,
    bits: u32,
}

impl BitWriter {
    fn new() -> Self {
        Self {
            out: Vec::new(),
            acc: 0,
            bits: 0,
        }
    }
    /// Write `count` low bits of `value`, LSB first (RFC 1951
    /// non-Huffman fields and Huffman codes pre-reversed).
    fn write_bits(&mut self, value: u32, count: u32) {
        self.acc |= value << self.bits;
        self.bits += count;
        while self.bits >= 8 {
            self.out.push((self.acc & 0xFF) as u8);
            self.acc >>= 8;
            self.bits -= 8;
        }
    }
    fn align_byte(&mut self) {
        if self.bits > 0 {
            self.out.push((self.acc & 0xFF) as u8);
            self.acc = 0;
            self.bits = 0;
        }
    }
    fn finish(mut self) -> Vec<u8> {
        self.align_byte();
        self.out
    }
}

fn reverse_bits(code: u32, len: u32) -> u32 {
    code.reverse_bits() >> (32 - len)
}

/// Fixed literal/length code (RFC 1951 §3.2.6): returns
/// (bit-reversed code, length).
fn fixed_lit_code(symbol: u16) -> (u32, u32) {
    let (code, len) = match symbol {
        0..=143 => (0x30 + symbol as u32, 8),
        144..=255 => (0x190 + (symbol as u32 - 144), 9),
        256..=279 => (symbol as u32 - 256, 7),
        _ => (0xC0 + (symbol as u32 - 280), 8),
    };
    (reverse_bits(code, len), len)
}

const LENGTH_BASE: [u16; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131,
    163, 195, 227, 258,
];
const LENGTH_EXTRA: [u32; 29] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
];
const DIST_BASE: [u16; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
    2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
];
const DIST_EXTRA: [u32; 30] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13,
    13,
];

fn length_symbol(len: usize) -> (u16, u32, u32) {
    // Largest base <= len; 258 maps to symbol 285 (extra 0).
    let mut idx = 28;
    while idx > 0 && (LENGTH_BASE[idx] as usize) > len {
        idx -= 1;
    }
    (
        257 + idx as u16,
        (len - LENGTH_BASE[idx] as usize) as u32,
        LENGTH_EXTRA[idx],
    )
}

fn dist_symbol(dist: usize) -> (u16, u32, u32) {
    let mut idx = 29;
    while idx > 0 && (DIST_BASE[idx] as usize) > dist {
        idx -= 1;
    }
    (
        idx as u16,
        (dist - DIST_BASE[idx] as usize) as u32,
        DIST_EXTRA[idx],
    )
}

const HASH_BITS: u32 = 15;
const HASH_SIZE: usize = 1 << HASH_BITS;
const MAX_CHAIN: usize = 128;
const MAX_MATCH: usize = 258;
const MIN_MATCH: usize = 3;
const WINDOW: usize = 32768;

fn hash3(data: &[u8], pos: usize) -> usize {
    let v = (data[pos] as u32) << 16 | (data[pos + 1] as u32) << 8 | data[pos + 2] as u32;
    ((v.wrapping_mul(0x9E37_79B1)) >> (32 - HASH_BITS)) as usize
}

/// Raw DEFLATE stream, one fixed-Huffman block (or stored
/// blocks when smaller).
pub fn deflate(data: &[u8]) -> Vec<u8> {
    let fixed = deflate_fixed(data);
    let stored_len = data.len() + 5 * data.len().div_ceil(65535).max(1);
    if fixed.len() <= stored_len {
        fixed
    } else {
        deflate_stored(data)
    }
}

fn deflate_stored(data: &[u8]) -> Vec<u8> {
    let mut w = BitWriter::new();
    if data.is_empty() {
        w.write_bits(1, 1); // BFINAL
        w.write_bits(0, 2); // BTYPE stored
        w.align_byte();
        w.out.extend_from_slice(&[0, 0, 0xFF, 0xFF]);
        return w.finish();
    }
    let mut chunks = data.chunks(65535).peekable();
    while let Some(chunk) = chunks.next() {
        let last = chunks.peek().is_none();
        w.write_bits(u32::from(last), 1);
        w.write_bits(0, 2);
        w.align_byte();
        let len = chunk.len() as u16;
        w.out.extend_from_slice(&len.to_le_bytes());
        w.out.extend_from_slice(&(!len).to_le_bytes());
        w.out.extend_from_slice(chunk);
    }
    w.finish()
}

fn deflate_fixed(data: &[u8]) -> Vec<u8> {
    let mut w = BitWriter::new();
    w.write_bits(1, 1); // BFINAL
    w.write_bits(1, 2); // BTYPE fixed Huffman
    let mut head = vec![usize::MAX; HASH_SIZE];
    let mut prev = vec![usize::MAX; data.len()];
    let mut pos = 0usize;
    while pos < data.len() {
        let mut best_len = 0usize;
        let mut best_dist = 0usize;
        if pos + MIN_MATCH <= data.len() {
            let h = hash3(data, pos);
            let mut cand = head[h];
            let mut chain = 0;
            while cand != usize::MAX && chain < MAX_CHAIN {
                let dist = pos - cand;
                if dist > WINDOW {
                    break;
                }
                let max_len = MAX_MATCH.min(data.len() - pos);
                let mut len = 0;
                while len < max_len && data[cand + len] == data[pos + len] {
                    len += 1;
                }
                if len >= MIN_MATCH && len > best_len {
                    best_len = len;
                    best_dist = dist;
                    if len >= MAX_MATCH {
                        break;
                    }
                }
                cand = prev[cand];
                chain += 1;
            }
        }
        if best_len >= MIN_MATCH {
            let (sym, extra, extra_bits) = length_symbol(best_len);
            let (code, len) = fixed_lit_code(sym);
            w.write_bits(code, len);
            if extra_bits > 0 {
                w.write_bits(extra, extra_bits);
            }
            let (dsym, dextra, dextra_bits) = dist_symbol(best_dist);
            // Fixed distance codes: 5 bits, code = symbol.
            w.write_bits(reverse_bits(dsym as u32, 5), 5);
            if dextra_bits > 0 {
                w.write_bits(dextra, dextra_bits);
            }
            // Index every position covered by the match so
            // later matches can start inside it.
            let end = pos + best_len;
            while pos < end {
                if pos + MIN_MATCH <= data.len() {
                    let h = hash3(data, pos);
                    prev[pos] = head[h];
                    head[h] = pos;
                }
                pos += 1;
            }
        } else {
            let (code, len) = fixed_lit_code(data[pos] as u16);
            w.write_bits(code, len);
            if pos + MIN_MATCH <= data.len() {
                let h = hash3(data, pos);
                prev[pos] = head[h];
                head[h] = pos;
            }
            pos += 1;
        }
    }
    let (code, len) = fixed_lit_code(256);
    w.write_bits(code, len);
    w.finish()
}

/// Adler-32 (RFC 1950) — same algorithm as inflate's check.
pub fn adler32(data: &[u8]) -> u32 {
    const MOD: u32 = 65521;
    let mut a: u32 = 1;
    let mut b: u32 = 0;
    for chunk in data.chunks(5552) {
        for &byte in chunk {
            a += byte as u32;
            b += a;
        }
        a %= MOD;
        b %= MOD;
    }
    (b << 16) | a
}

/// zlib stream: CMF/FLG for 32K window, default algorithm
/// (0x78 0x9C), raw DEFLATE, Adler-32 big-endian trailer.
pub fn zlib_compress(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len() / 2 + 16);
    out.extend_from_slice(&[0x78, 0x9C]);
    out.extend_from_slice(&deflate(data));
    out.extend_from_slice(&adler32(data).to_be_bytes());
    out
}

/// CRC-32 (IEEE, gzip trailer).
pub fn crc32(data: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    for (i, entry) in table.iter_mut().enumerate() {
        let mut c = i as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 {
                0xEDB8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
        }
        *entry = c;
    }
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in data {
        crc = table[((crc ^ byte as u32) & 0xFF) as usize] ^ (crc >> 8);
    }
    crc ^ 0xFFFF_FFFF
}

/// gzip stream: header ID1 ID2 CM=8 FLG=0 MTIME=0 XFL=0
/// OS=255 (unknown; Java GZIPOutputStream writes OS=0 — the
/// byte is informational, readers ignore it; recorded in
/// KNOWN_DIFFERENCES), raw DEFLATE, CRC-32 + ISIZE trailer.
pub fn gzip_compress(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len() / 2 + 18);
    out.extend_from_slice(&[0x1F, 0x8B, 8, 0, 0, 0, 0, 0, 0, 255]);
    out.extend_from_slice(&deflate(data));
    out.extend_from_slice(&crc32(data).to_le_bytes());
    out.extend_from_slice(&(data.len() as u32).to_le_bytes());
    out
}

/// gzip decompress: parse header (FEXTRA/FNAME/FCOMMENT/
/// FHCRC), inflate body, verify CRC-32 + ISIZE trailer.
pub fn gzip_decompress(data: &[u8]) -> Result<Vec<u8>, String> {
    if data.len() < 18 {
        return Err("gzip: stream too short".to_string());
    }
    if data[0] != 0x1F || data[1] != 0x8B {
        return Err("gzip: bad magic".to_string());
    }
    if data[2] != 8 {
        return Err(format!(
            "gzip: compression method {} is not DEFLATE",
            data[2]
        ));
    }
    let flg = data[3];
    if flg & 0xE0 != 0 {
        return Err("gzip: reserved flag bits set".to_string());
    }
    let mut pos = 10usize;
    if flg & 0x04 != 0 {
        // FEXTRA
        if pos + 2 > data.len() {
            return Err("gzip: truncated FEXTRA".to_string());
        }
        let xlen = u16::from_le_bytes([data[pos], data[pos + 1]]) as usize;
        pos += 2 + xlen;
    }
    for flag in [0x08u8, 0x10] {
        // FNAME, FCOMMENT: zero-terminated
        if flg & flag != 0 {
            while pos < data.len() && data[pos] != 0 {
                pos += 1;
            }
            pos += 1;
        }
    }
    if flg & 0x02 != 0 {
        pos += 2; // FHCRC (not verified; Java ignores it too)
    }
    if pos + 8 > data.len() {
        return Err("gzip: truncated body".to_string());
    }
    let trailer = &data[data.len() - 8..];
    let expected_crc = u32::from_le_bytes([trailer[0], trailer[1], trailer[2], trailer[3]]);
    let expected_size = u32::from_le_bytes([trailer[4], trailer[5], trailer[6], trailer[7]]);
    let out = inflate(&data[pos..data.len() - 8], None)?;
    if crc32(&out) != expected_crc {
        return Err("gzip: CRC-32 mismatch".to_string());
    }
    if out.len() as u64 & 0xFFFF_FFFF != expected_size as u64 {
        return Err("gzip: ISIZE mismatch".to_string());
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platform::inflate::zlib_decompress;

    #[test]
    fn crc32_and_adler32_vectors() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        assert_eq!(adler32(b"Wikipedia"), 0x11E6_0398);
        assert_eq!(crc32(b""), 0);
        assert_eq!(adler32(b""), 1);
    }

    #[test]
    fn zlib_gzip_round_trip() {
        let cases: Vec<Vec<u8>> = vec![
            Vec::new(),
            b"a".to_vec(),
            b"hello hello hello hello".to_vec(),
            vec![0u8; 100_000],
            (0..70_000u32).map(|i| (i * 31 % 251) as u8).collect(),
            (0..5000u32).map(|i| (i >> 3) as u8).collect(),
        ];
        for data in cases {
            assert_eq!(zlib_decompress(&zlib_compress(&data)).unwrap(), data);
            assert_eq!(gzip_decompress(&gzip_compress(&data)).unwrap(), data);
        }
        // Repetitive data must actually compress.
        assert!(zlib_compress(&vec![0u8; 100_000]).len() < 2_000);
    }
}

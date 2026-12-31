//! DEFLATE (RFC 1951) and zlib (RFC 1950) decompression, implemented
//! here with zero external crates (C5 platform decoders).
//!
//! This is the raw inflate needed by the PNG decoder (IDAT is a zlib
//! stream) and the ZIP reader (method 8 entries are raw DEFLATE), so
//! the crate stays dependency-free. It supports all three block types
//! (stored, fixed Huffman, dynamic Huffman), length/distance back
//! references into the output window, and rejects truncated or invalid
//! streams rather than guessing.
//!
//! Safety bounds: output is capped at [`MAX_OUTPUT`] bytes regardless
//! of what a header claims, and when the caller knows the exact
//! uncompressed length (ZIP central directory) a mismatch — in either
//! direction — is an error. Trailing bytes after the final block are
//! ignored (callers that slice by a declared compressed size, like
//! ZIP, already bound the input; the padding bits of the final byte
//! are not meaningful).

/// Hard cap on decompressed output (256 MiB). Minecraft textures,
/// blockstates and other jar entries are orders of magnitude smaller;
/// the cap exists so a corrupt or hostile stream cannot force an
/// unbounded allocation.
pub const MAX_OUTPUT: usize = 256 * 1024 * 1024;

const LENGTH_BASE: [usize; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131,
    163, 195, 227, 258,
];
const LENGTH_EXTRA: [u32; 29] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
];
const DIST_BASE: [usize; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
    2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
];
const DIST_EXTRA: [u32; 30] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13,
    13,
];
/// Order in which dynamic-block code-length code lengths are stored
/// (RFC 1951 §3.2.7).
const CODE_LENGTH_ORDER: [usize; 19] = [
    16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
];

/// LSB-first bit reader over the compressed bytes (RFC 1951 §3.1.1:
/// Huffman codes are packed starting with the most-significant bit of
/// the code, everything else least-significant bit first — the
/// canonical-code walk in [`Huffman::decode`] accounts for that).
struct BitReader<'a> {
    data: &'a [u8],
    /// Byte position of the next byte not yet loaded into `bit_buf`.
    pos: usize,
    bit_buf: u32,
    bit_len: u32,
}

impl<'a> BitReader<'a> {
    fn new(data: &'a [u8]) -> Self {
        BitReader {
            data,
            pos: 0,
            bit_buf: 0,
            bit_len: 0,
        }
    }

    fn bits(&mut self, count: u32) -> Result<u32, String> {
        while self.bit_len < count {
            let byte = *self
                .data
                .get(self.pos)
                .ok_or_else(|| "deflate: unexpected end of input".to_string())?;
            self.pos += 1;
            self.bit_buf |= (byte as u32) << self.bit_len;
            self.bit_len += 8;
        }
        let value = if count == 0 {
            0
        } else {
            self.bit_buf & ((1u32 << count) - 1)
        };
        self.bit_buf >>= count;
        self.bit_len -= count;
        Ok(value)
    }

    /// Discard bits up to the next byte boundary (stored blocks).
    fn align_to_byte(&mut self) {
        let drop = self.bit_len % 8;
        self.bit_buf >>= drop;
        self.bit_len -= drop;
    }

    fn read_byte(&mut self) -> Result<u8, String> {
        debug_assert_eq!(self.bit_len % 8, 0);
        Ok(self.bits(8)? as u8)
    }
}

/// A canonical Huffman code, stored as per-length counts plus the
/// symbols sorted by (length, symbol) — the classic `puff.c` layout,
/// decoded one bit at a time. Fast enough for 16×16 textures and jar
/// entries; no table-driven fast path is needed at this scale.
struct Huffman {
    counts: [u16; 16],
    symbols: Vec<u16>,
}

impl Huffman {
    /// Build from code lengths (0 = symbol unused). Rejects
    /// over-subscribed codes. An incomplete code is accepted only in
    /// the single-symbol case real encoders emit (e.g. one distance
    /// code); an all-zero length set builds an empty code whose
    /// `decode` always errors, which is how an unused distance tree
    /// is represented.
    fn new(lengths: &[u8]) -> Result<Huffman, String> {
        let mut counts = [0u16; 16];
        for &len in lengths {
            if len > 15 {
                return Err(format!("deflate: code length {len} exceeds 15"));
            }
            counts[len as usize] += 1;
        }
        if counts[0] as usize == lengths.len() {
            return Ok(Huffman {
                counts: [0; 16],
                symbols: Vec::new(),
            });
        }
        // Over-subscription / completeness check (puff.c `codes()`).
        let mut left: i32 = 1;
        for &count in &counts[1..=15] {
            left <<= 1;
            left -= count as i32;
            if left < 0 {
                return Err("deflate: over-subscribed Huffman code".to_string());
            }
        }
        let total: usize = counts[1..].iter().map(|&c| c as usize).sum();
        if left > 0 && total != 1 {
            return Err("deflate: incomplete Huffman code".to_string());
        }
        // Offsets of each length's first symbol in the sorted table.
        let mut offsets = [0usize; 16];
        for len in 1..15 {
            offsets[len + 1] = offsets[len] + counts[len] as usize;
        }
        let mut symbols = vec![0u16; total];
        for (symbol, &len) in lengths.iter().enumerate() {
            if len != 0 {
                symbols[offsets[len as usize]] = symbol as u16;
                offsets[len as usize] += 1;
            }
        }
        Ok(Huffman { counts, symbols })
    }

    fn decode(&self, reader: &mut BitReader) -> Result<u16, String> {
        if self.symbols.is_empty() {
            return Err("deflate: symbol used from empty Huffman code".to_string());
        }
        let mut code: i32 = 0;
        let mut first: i32 = 0;
        let mut index: i32 = 0;
        for len in 1..=15 {
            code |= reader.bits(1)? as i32;
            let count = self.counts[len] as i32;
            if code - first < count {
                return Ok(self.symbols[(index + (code - first)) as usize]);
            }
            index += count;
            first = (first + count) << 1;
            code <<= 1;
        }
        Err("deflate: invalid Huffman code".to_string())
    }
}

fn fixed_tables() -> Result<(Huffman, Huffman), String> {
    let mut lit_lengths = [0u8; 288];
    for (symbol, len) in lit_lengths.iter_mut().enumerate() {
        *len = match symbol {
            0..=143 => 8,
            144..=255 => 9,
            256..=279 => 7,
            _ => 8, // 280..=287
        };
    }
    // 32 distance codes of 5 bits; 30/31 are invalid if actually used.
    let dist_lengths = [5u8; 32];
    Ok((Huffman::new(&lit_lengths)?, Huffman::new(&dist_lengths)?))
}

fn dynamic_tables(reader: &mut BitReader) -> Result<(Huffman, Huffman), String> {
    let hlit = reader.bits(5)? as usize + 257;
    let hdist = reader.bits(5)? as usize + 1;
    let hclen = reader.bits(4)? as usize + 4;
    let mut code_lengths = [0u8; 19];
    for &index in CODE_LENGTH_ORDER.iter().take(hclen) {
        code_lengths[index] = reader.bits(3)? as u8;
    }
    let code_huffman = Huffman::new(&code_lengths)?;
    if code_huffman.symbols.is_empty() {
        return Err("deflate: dynamic block with empty code-length code".to_string());
    }
    let total = hlit + hdist;
    let mut lengths = vec![0u8; total];
    let mut i = 0;
    while i < total {
        let symbol = code_huffman.decode(reader)?;
        match symbol {
            0..=15 => {
                lengths[i] = symbol as u8;
                i += 1;
            }
            16 => {
                if i == 0 {
                    return Err("deflate: repeat code with no previous length".to_string());
                }
                let previous = lengths[i - 1];
                let repeat = reader.bits(2)? as usize + 3;
                if i + repeat > total {
                    return Err("deflate: code-length repeat overruns table".to_string());
                }
                for _ in 0..repeat {
                    lengths[i] = previous;
                    i += 1;
                }
            }
            17 => {
                let repeat = reader.bits(3)? as usize + 3;
                if i + repeat > total {
                    return Err("deflate: code-length repeat overruns table".to_string());
                }
                i += repeat; // lengths already zero
            }
            18 => {
                let repeat = reader.bits(7)? as usize + 11;
                if i + repeat > total {
                    return Err("deflate: code-length repeat overruns table".to_string());
                }
                i += repeat;
            }
            _ => return Err(format!("deflate: invalid code-length symbol {symbol}")),
        }
    }
    if lengths[256] == 0 {
        return Err("deflate: dynamic block missing end-of-block code".to_string());
    }
    let lit = Huffman::new(&lengths[..hlit])?;
    let dist = Huffman::new(&lengths[hlit..])?;
    Ok((lit, dist))
}

fn check_output_len(len: usize, expected_len: Option<usize>) -> Result<(), String> {
    if len > MAX_OUTPUT {
        return Err(format!("deflate: output exceeds {MAX_OUTPUT}-byte cap"));
    }
    if let Some(expected) = expected_len {
        if len > expected {
            return Err(format!(
                "deflate: output longer than expected {expected} bytes"
            ));
        }
    }
    Ok(())
}

fn inflate_block(
    reader: &mut BitReader,
    lit: &Huffman,
    dist: &Huffman,
    out: &mut Vec<u8>,
    expected_len: Option<usize>,
) -> Result<(), String> {
    loop {
        let symbol = lit.decode(reader)?;
        match symbol {
            0..=255 => {
                out.push(symbol as u8);
                check_output_len(out.len(), expected_len)?;
            }
            256 => return Ok(()),
            257..=285 => {
                let index = (symbol - 257) as usize;
                let length = LENGTH_BASE[index] + reader.bits(LENGTH_EXTRA[index])? as usize;
                let dist_symbol = dist.decode(reader)?;
                if dist_symbol > 29 {
                    return Err(format!("deflate: invalid distance symbol {dist_symbol}"));
                }
                let distance = DIST_BASE[dist_symbol as usize]
                    + reader.bits(DIST_EXTRA[dist_symbol as usize])? as usize;
                if distance > out.len() {
                    return Err(format!(
                        "deflate: distance {distance} beyond start of output ({})",
                        out.len()
                    ));
                }
                check_output_len(out.len() + length, expected_len)?;
                let start = out.len() - distance;
                // Byte-by-byte so overlapping copies (distance < length,
                // the run-length case) replicate correctly.
                for offset in 0..length {
                    let byte = out[start + offset];
                    out.push(byte);
                }
            }
            _ => return Err(format!("deflate: invalid literal/length symbol {symbol}")),
        }
    }
}

/// Decompress a raw DEFLATE stream (RFC 1951, no zlib/gzip wrapper).
///
/// `expected_len`, when given, must match the decompressed length
/// exactly; output is also capped at [`MAX_OUTPUT`] either way.
pub fn inflate(data: &[u8], expected_len: Option<usize>) -> Result<Vec<u8>, String> {
    if let Some(expected) = expected_len {
        if expected > MAX_OUTPUT {
            return Err(format!(
                "deflate: expected length {expected} exceeds {MAX_OUTPUT}-byte cap"
            ));
        }
    }
    let mut reader = BitReader::new(data);
    // Reserve modestly: a claimed expected length is untrusted input.
    let mut out = Vec::with_capacity(expected_len.unwrap_or(0).min(1 << 20));
    loop {
        let final_block = reader.bits(1)? == 1;
        let block_type = reader.bits(2)?;
        match block_type {
            0 => {
                reader.align_to_byte();
                let len = reader.read_byte()? as usize | ((reader.read_byte()? as usize) << 8);
                let nlen = reader.read_byte()? as usize | ((reader.read_byte()? as usize) << 8);
                if len != (!nlen & 0xFFFF) {
                    return Err("deflate: stored block LEN/NLEN mismatch".to_string());
                }
                check_output_len(out.len() + len, expected_len)?;
                for _ in 0..len {
                    out.push(reader.read_byte()?);
                }
            }
            1 => {
                let (lit, dist) = fixed_tables()?;
                inflate_block(&mut reader, &lit, &dist, &mut out, expected_len)?;
            }
            2 => {
                let (lit, dist) = dynamic_tables(&mut reader)?;
                inflate_block(&mut reader, &lit, &dist, &mut out, expected_len)?;
            }
            _ => return Err("deflate: reserved block type 3".to_string()),
        }
        if final_block {
            break;
        }
    }
    if let Some(expected) = expected_len {
        if out.len() != expected {
            return Err(format!(
                "deflate: output is {} bytes, expected {expected}",
                out.len()
            ));
        }
    }
    Ok(out)
}

/// Adler-32 (RFC 1950), the zlib trailer checksum.
fn adler32(data: &[u8]) -> u32 {
    const MOD: u32 = 65521;
    let mut a: u32 = 1;
    let mut b: u32 = 0;
    // 5552 is the largest run for which b cannot overflow u32.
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

/// Decompress a zlib stream (RFC 1950): 2-byte header, raw DEFLATE
/// body, Adler-32 trailer (verified). Preset dictionaries (FDICT)
/// are rejected — PNG IDAT never uses them.
pub fn zlib_decompress(data: &[u8]) -> Result<Vec<u8>, String> {
    if data.len() < 2 + 4 {
        return Err("zlib: stream too short for header and Adler-32".to_string());
    }
    let cmf = data[0] as u32;
    let flg = data[1] as u32;
    if (cmf * 256 + flg) % 31 != 0 {
        return Err("zlib: header check bits (FCHECK) invalid".to_string());
    }
    if cmf & 0x0F != 8 {
        return Err(format!(
            "zlib: compression method {} is not DEFLATE (8)",
            cmf & 0x0F
        ));
    }
    if cmf >> 4 > 7 {
        return Err("zlib: window size (CINFO) larger than 32K".to_string());
    }
    if flg & 0x20 != 0 {
        return Err("zlib: preset dictionary (FDICT) not supported".to_string());
    }
    let body = &data[2..data.len() - 4];
    let expected_adler = u32::from_be_bytes([
        data[data.len() - 4],
        data[data.len() - 3],
        data[data.len() - 2],
        data[data.len() - 1],
    ]);
    let out = inflate(body, None)?;
    let actual_adler = adler32(&out);
    if actual_adler != expected_adler {
        return Err(format!(
            "zlib: Adler-32 mismatch (stream {expected_adler:#010x}, computed {actual_adler:#010x})"
        ));
    }
    Ok(out)
}

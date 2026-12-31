//! SHA-1 (FIPS 180-1), implemented here with zero external crates.
//!
//! Mojang's version metadata and asset index publish SHA-1 hashes and
//! sizes for every downloadable file (master prompt §16); the asset
//! pipeline verifies both before accepting any bytes. SHA-1 is used
//! only because that is what the official metadata provides — it is a
//! corruption/mismatch check against the publisher's own hash, not a
//! security choice of ours.
//!
//! Correctness is pinned by the published FIPS/RFC 3174 test vectors in
//! the unit tests below (empty, "abc", the 56-byte vector, and the
//! million-'a' streaming vector).

/// Streaming SHA-1 hasher.
#[derive(Clone)]
pub struct Sha1 {
    state: [u32; 5],
    /// Total message length in bytes (before padding).
    len: u64,
    block: [u8; 64],
    block_len: usize,
}

impl Default for Sha1 {
    fn default() -> Self {
        Self::new()
    }
}

impl Sha1 {
    pub fn new() -> Self {
        Sha1 {
            // FIPS 180-1 initial values.
            state: [
                0x6745_2301,
                0xefcd_ab89,
                0x98ba_dcfe,
                0x1032_5476,
                0xc3d2_e1f0,
            ],
            len: 0,
            block: [0; 64],
            block_len: 0,
        }
    }

    pub fn update(&mut self, mut data: &[u8]) {
        self.len = self.len.wrapping_add(data.len() as u64);
        if self.block_len > 0 {
            let take = (64 - self.block_len).min(data.len());
            self.block[self.block_len..self.block_len + take].copy_from_slice(&data[..take]);
            self.block_len += take;
            data = &data[take..];
            if self.block_len == 64 {
                let block = self.block;
                self.compress(&block);
                self.block_len = 0;
            }
        }
        while data.len() >= 64 {
            let (chunk, rest) = data.split_at(64);
            let mut block = [0u8; 64];
            block.copy_from_slice(chunk);
            self.compress(&block);
            data = rest;
        }
        if !data.is_empty() {
            self.block[..data.len()].copy_from_slice(data);
            self.block_len = data.len();
        }
    }

    pub fn finalize(mut self) -> [u8; 20] {
        let bit_len = self.len.wrapping_mul(8);
        // Padding: 0x80, zeros, then the 64-bit big-endian bit length,
        // to a multiple of 64 bytes. Feed through update() but keep the
        // original length for the length field (update would change it,
        // so append manually instead).
        let mut tail = [0u8; 128];
        tail[0] = 0x80;
        let rem = self.block_len;
        // Bytes of padding (incl. 0x80) before the 8-byte length field.
        let pad = if rem < 56 { 56 - rem } else { 120 - rem };
        tail[pad..pad + 8].copy_from_slice(&bit_len.to_be_bytes());
        let total = pad + 8;
        // Merge the buffered partial block with the padding.
        let mut buf = [0u8; 192];
        buf[..rem].copy_from_slice(&self.block[..rem]);
        buf[rem..rem + total].copy_from_slice(&tail[..total]);
        let mut offset = 0;
        while offset < rem + total {
            let mut block = [0u8; 64];
            block.copy_from_slice(&buf[offset..offset + 64]);
            self.compress(&block);
            offset += 64;
        }
        let mut out = [0u8; 20];
        for (i, word) in self.state.iter().enumerate() {
            out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
        }
        out
    }

    fn compress(&mut self, block: &[u8; 64]) {
        let mut w = [0u32; 80];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                block[i * 4],
                block[i * 4 + 1],
                block[i * 4 + 2],
                block[i * 4 + 3],
            ]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let (mut a, mut b, mut c, mut d, mut e) = (
            self.state[0],
            self.state[1],
            self.state[2],
            self.state[3],
            self.state[4],
        );
        for (i, &word) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | ((!b) & d), 0x5a82_7999u32),
                20..=39 => (b ^ c ^ d, 0x6ed9_eba1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8f1b_bcdc),
                _ => (b ^ c ^ d, 0xca62_c1d6),
            };
            let tmp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(word);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = tmp;
        }
        self.state[0] = self.state[0].wrapping_add(a);
        self.state[1] = self.state[1].wrapping_add(b);
        self.state[2] = self.state[2].wrapping_add(c);
        self.state[3] = self.state[3].wrapping_add(d);
        self.state[4] = self.state[4].wrapping_add(e);
    }
}

/// One-shot SHA-1 of `data`, lowercase hex (the form Mojang publishes).
pub fn sha1_hex(data: &[u8]) -> String {
    let mut hasher = Sha1::new();
    hasher.update(data);
    hex_encode(&hasher.finalize())
}

pub fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0x0f) as usize] as char);
    }
    out
}

/// A SHA-1 hash string is exactly 40 hex characters. Mojang publishes
/// lowercase; uppercase is accepted and normalised by callers.
pub fn is_valid_sha1_hex(s: &str) -> bool {
    s.len() == 40 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fips_vectors() {
        // RFC 3174 / FIPS 180-1 published vectors.
        assert_eq!(sha1_hex(b""), "da39a3ee5e6b4b0d3255bfef95601890afd80709");
        assert_eq!(sha1_hex(b"abc"), "a9993e364706816aba3e25717850c26c9cd0d89d");
        assert_eq!(
            sha1_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "84983e441c3bd26ebaae4aa1f95129e5e54670f1"
        );
        assert_eq!(
            sha1_hex(b"The quick brown fox jumps over the lazy dog"),
            "2fd4e1c67a2d28fced849ee1bb76e7391b93eb12"
        );
    }

    #[test]
    fn streaming_million_a_and_chunk_boundaries() {
        // RFC 3174 TEST3: 1,000,000 repetitions of 'a', fed in odd
        // chunks so block-boundary handling is exercised.
        let mut hasher = Sha1::new();
        let chunk = [b'a'; 997];
        let mut fed = 0usize;
        while fed < 1_000_000 {
            let take = chunk.len().min(1_000_000 - fed);
            hasher.update(&chunk[..take]);
            fed += take;
        }
        assert_eq!(
            hex_encode(&hasher.finalize()),
            "34aa973cd4c4daa4f61eeb2bdbad27316534016f"
        );
        // Byte-at-a-time equals one-shot across the 55/56/64 padding edges.
        for len in [54usize, 55, 56, 57, 63, 64, 65, 119, 120, 128] {
            let data = vec![b'x'; len];
            let mut h = Sha1::new();
            for byte in &data {
                h.update(&[*byte]);
            }
            assert_eq!(hex_encode(&h.finalize()), sha1_hex(&data), "len {len}");
        }
    }

    #[test]
    fn hash_string_validation() {
        assert!(is_valid_sha1_hex(
            "0ce67b61b37acccf33b9851b92095c2b8343f9a9"
        ));
        assert!(is_valid_sha1_hex(
            "0CE67B61B37ACCCF33B9851B92095C2B8343F9A9"
        ));
        assert!(!is_valid_sha1_hex("0ce67b61"));
        assert!(!is_valid_sha1_hex(
            "0ce67b61b37acccf33b9851b92095c2b8343f9a!"
        ));
        assert!(!is_valid_sha1_hex(""));
    }
}

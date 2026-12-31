//! C5 platform decoders: own DEFLATE/zlib, PNG and ZIP readers.
//!
//! Fixtures are constructed in-test (stored DEFLATE blocks, PNG/ZIP
//! containers built byte by byte) plus a few known compressed byte
//! strings derived from a reference zlib encoder and embedded as hex,
//! so fixed/dynamic Huffman and back-reference paths are exercised
//! without any external crate or binary fixture files. One guarded
//! test reads the real client jar when it is present locally
//! (research/ is excluded from source zips, so it skips gracefully).

use mcrust::platform::inflate::{inflate, zlib_decompress};
use mcrust::platform::png::decode_png;
use mcrust::platform::zip::ZipArchive;

// ---------- fixture helpers ----------

fn hex(s: &str) -> Vec<u8> {
    assert_eq!(s.len() % 2, 0);
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in data {
        crc ^= byte as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                0xEDB8_8320 ^ (crc >> 1)
            } else {
                crc >> 1
            };
        }
    }
    crc ^ 0xFFFF_FFFF
}

fn adler32(data: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for &byte in data {
        a = (a + byte as u32) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}

/// Raw DEFLATE stream made only of stored blocks.
fn deflate_stored(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut chunks: Vec<&[u8]> = data.chunks(65535).collect();
    if chunks.is_empty() {
        chunks.push(&[]);
    }
    let last = chunks.len() - 1;
    for (i, chunk) in chunks.iter().enumerate() {
        out.push(if i == last { 0x01 } else { 0x00 }); // BFINAL, BTYPE=00, padded
        let len = chunk.len() as u16;
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&(!len).to_le_bytes());
        out.extend_from_slice(chunk);
    }
    out
}

fn zlib_stored(data: &[u8]) -> Vec<u8> {
    let mut out = vec![0x78, 0x01]; // 32K window, no/low compression, FCHECK ok
    out.extend_from_slice(&deflate_stored(data));
    out.extend_from_slice(&adler32(data).to_be_bytes());
    out
}

// ---------- inflate / zlib ----------

#[test]
fn inflate_stored_blocks() {
    assert_eq!(inflate(&deflate_stored(b""), Some(0)).unwrap(), b"");
    assert_eq!(
        inflate(&deflate_stored(b"hello stored world"), None).unwrap(),
        b"hello stored world"
    );
    // >64K forces multiple stored blocks.
    let big: Vec<u8> = (0..200_000u32).map(|i| (i * 31 % 256) as u8).collect();
    assert_eq!(
        inflate(&deflate_stored(&big), Some(big.len())).unwrap(),
        big
    );
}

#[test]
fn inflate_fixed_huffman_with_back_reference() {
    // Reference-zlib raw DEFLATE (fixed Huffman, first byte 0xcb =
    // BFINAL + BTYPE 01) for "hello hello hello": literals plus a
    // length/distance copy of " hello" twice.
    let stream = hex("cb48cdc9c957c8409000");
    assert_eq!(inflate(&stream, Some(17)).unwrap(), b"hello hello hello");
    // Overlapping copy (distance 3 < length 21).
    let stream = hex("4b4c4a4ec48600");
    assert_eq!(inflate(&stream, None).unwrap(), b"abcabcabcabcabcabcabcabc");
}

#[test]
fn inflate_dynamic_huffman() {
    // Reference-zlib raw DEFLATE (dynamic Huffman, first byte 0xed =
    // BFINAL + BTYPE 10) of the 5000-byte pattern rebuilt below.
    let stream = hex(
        "edd5d74288010080d14a22a34865b668284a0a25a34d5a44838642d92b5432da46030da152d15034ad08252bb242a12454b21a461a5cb9f85ec2c5ff08e7ea88a8596f395afa4e5267c9ced4db9f650cdc43cf3cfa31d6c427aaa8f68fea82cd09571b07682f0e3879ebd3b0196e21d90fbf8f36f68e2cace91b6fb529feca5b89490efe2915add2d35c83b3aa3a47cd5975b0e045afcabc8d71250dfdb516fa25dffc28a5bf3428f341c7c8d92b0ee43fef51b65c1f7bf98db8a6fdf6a4f296a17a2e7b32eeb7cbcff2da97f7ac5bc962dde14bf5fd26da6d3b5ed63c64aaf3ee53956d72469e1167ab7f2b9aaf3d74a14e4cc3d6f7d8f5a6c1ba4ebbd2ef7e939db93c3cf7499782d99a98f3af44d56db6265e7b3f688a6360da9d2f230c3dc2721eff1c67ba3abaf8e55f7803e10d873706de047893e14d873717de7c788be02d83b712de06783be0ed85b71fde117827e09d86770ede457837e0dd83f714de6b781fe07d85f70b9e083c497832f0c6c25385a70d6f063c637856f01ce0b9c25b056f233c3f7841f00ec08b8597042f035e1ebc4bf0cae055c2ab865707af09de37785df044e10d823702de38786af074e019c03381b700de62786ef0bce16d82e70f2f18de417871f092e165c2cb8777195e39bcfbf09ec1ab87d70caf0dde6f7862f006c39385a7004f1dde147886f04ce159c35b02cf1d9e0fbccdf002e085c08b84170f2f055e16bc027825f06ec27b00ef39bc37f05ae0b5c3eb86d70fde107872f014e169c0d38537139e193c1b788ef03ce0ad86b705de4e78a1f0a2e025c03b092f1b5e21bc2bf02ae055c17b01af01de47781df07ae089c31b0a4f1e9e12bc89f0a6c23382670ecf169e13bce5f0d6c0db0a2f105e18bc687847e1a5c23b03af08de5578b7e03d845703ef2dbc56789df07ae1f58727056f243c65789af0f4e0cd826701cf0e9e333c4f786be1f9c2db052f1c5e0cbc447869f072e015c32b85771bde2378b5f01ae17d82f71d5e1f3c0978d2f046c15381a7054f1fde6c7896f0ece1b9c0f382b70ede3678bbe145c03b04ef18bc7478b9f0cec3bb06ef0ebcc7f05e8a08b909b909b909b909b909b909b909b909b909b909b909b9fd7fb9fd03"
    );
    let expected: Vec<u8> = (0..5000usize)
        .map(|i| ((i * 37 + i / 7) % 251) as u8)
        .collect();
    assert_eq!(inflate(&stream, Some(expected.len())).unwrap(), expected);
}

#[test]
fn inflate_rejects_bad_streams() {
    // Expected-length mismatch in both directions.
    assert!(inflate(&deflate_stored(b"abc"), Some(2)).is_err());
    assert!(inflate(&deflate_stored(b"abc"), Some(4)).is_err());
    // Truncated stored block and truncated Huffman stream.
    let mut truncated = deflate_stored(b"hello world");
    truncated.truncate(6);
    assert!(inflate(&truncated, None).is_err());
    assert!(inflate(&hex("cb48cd"), None).is_err());
    assert!(inflate(&[], None).is_err());
    // Reserved block type 3 (BFINAL=1, BTYPE=11).
    assert!(inflate(&[0x07, 0, 0], None).is_err());
    // Stored block with corrupted NLEN.
    let mut bad_nlen = deflate_stored(b"abc");
    bad_nlen[3] ^= 0xFF;
    assert!(inflate(&bad_nlen, None).is_err());
}

#[test]
fn zlib_round_trip_and_checks() {
    assert_eq!(zlib_decompress(&zlib_stored(b"")).unwrap(), b"");
    assert_eq!(
        zlib_decompress(&zlib_stored(b"png idat payload")).unwrap(),
        b"png idat payload"
    );
    // Reference zlib stream (fixed Huffman) for "hello hello hello".
    assert_eq!(
        zlib_decompress(&hex("78dacb48cdc9c957c84090003a2e067d")).unwrap(),
        b"hello hello hello"
    );
    // Corrupted Adler-32.
    let mut bad_adler = zlib_stored(b"data");
    let n = bad_adler.len();
    bad_adler[n - 1] ^= 0xFF;
    assert!(zlib_decompress(&bad_adler).is_err());
    // Bad header check bits.
    let mut bad_header = zlib_stored(b"data");
    bad_header[1] ^= 0x01;
    assert!(zlib_decompress(&bad_header).is_err());
    // FDICT set (find an FLG with bit 5 set and valid FCHECK).
    let mut fdict = zlib_stored(b"data");
    fdict[1] = (0..=255u8)
        .find(|&flg| flg & 0x20 != 0 && (0x78u32 * 256 + flg as u32) % 31 == 0)
        .unwrap();
    assert!(zlib_decompress(&fdict).is_err());
}

// ---------- PNG ----------

fn png_chunk(out: &mut Vec<u8>, chunk_type: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(chunk_type);
    out.extend_from_slice(data);
    let mut crc_input = chunk_type.to_vec();
    crc_input.extend_from_slice(data);
    out.extend_from_slice(&crc32(&crc_input).to_be_bytes());
}

/// Build a PNG from already-filtered scanlines (filter byte + row).
#[allow(clippy::too_many_arguments)]
fn build_png(
    width: u32,
    height: u32,
    bit_depth: u8,
    color_type: u8,
    interlace: u8,
    extra_chunks: &[(&[u8; 4], Vec<u8>)],
    filtered_scanlines: &[u8],
    split_idat: bool,
) -> Vec<u8> {
    let mut out = vec![137, 80, 78, 71, 13, 10, 26, 10];
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.extend_from_slice(&[bit_depth, color_type, 0, 0, interlace]);
    png_chunk(&mut out, b"IHDR", &ihdr);
    for (chunk_type, data) in extra_chunks {
        png_chunk(&mut out, chunk_type, data);
    }
    let compressed = zlib_stored(filtered_scanlines);
    if split_idat {
        let mid = compressed.len() / 2;
        png_chunk(&mut out, b"IDAT", &compressed[..mid]);
        png_chunk(&mut out, b"IDAT", &compressed[mid..]);
    } else {
        png_chunk(&mut out, b"IDAT", &compressed);
    }
    png_chunk(&mut out, b"IEND", &[]);
    out
}

fn paeth(a: u8, b: u8, c: u8) -> u8 {
    let (a, b, c) = (a as i32, b as i32, c as i32);
    let p = a + b - c;
    let (pa, pb, pc) = ((p - a).abs(), (p - b).abs(), (p - c).abs());
    if pa <= pb && pa <= pc {
        a as u8
    } else if pb <= pc {
        b as u8
    } else {
        c as u8
    }
}

/// Forward-apply a PNG filter to one row (encoder side, for tests).
fn filter_row(filter: u8, row: &[u8], prev: Option<&[u8]>, bpp: usize) -> Vec<u8> {
    let mut out = vec![filter];
    for i in 0..row.len() {
        let left = if i >= bpp { row[i - bpp] } else { 0 };
        let up = prev.map_or(0, |p| p[i]);
        let up_left = if i >= bpp {
            prev.map_or(0, |p| p[i - bpp])
        } else {
            0
        };
        let predictor = match filter {
            0 => 0,
            1 => left,
            2 => up,
            3 => ((left as u16 + up as u16) / 2) as u8,
            4 => paeth(left, up, up_left),
            _ => unreachable!(),
        };
        out.push(row[i].wrapping_sub(predictor));
    }
    out
}

#[test]
fn png_rgba_all_filters_and_split_idat() {
    // 3x5 RGBA8, one row per filter type 0..=4.
    let width = 3usize;
    let rows: Vec<Vec<u8>> = (0..5)
        .map(|y| {
            (0..width * 4)
                .map(|i| ((y * 53 + i * 29 + 7) % 256) as u8)
                .collect()
        })
        .collect();
    let mut scanlines = Vec::new();
    for (y, row) in rows.iter().enumerate() {
        let prev = if y == 0 {
            None
        } else {
            Some(rows[y - 1].as_slice())
        };
        scanlines.extend_from_slice(&filter_row(y as u8, row, prev, 4));
    }
    let png = build_png(3, 5, 8, 6, 0, &[], &scanlines, true);
    let image = decode_png(&png).unwrap();
    assert_eq!((image.width, image.height), (3, 5));
    let expected: Vec<u8> = rows.concat();
    assert_eq!(image.rgba, expected);
}

#[test]
fn png_palette_4bit_with_trns() {
    // 4x2 palette, 4-bit indices packed MSB-first.
    let plte = vec![255, 0, 0, 0, 255, 0, 0, 0, 255, 10, 20, 30];
    let trns = vec![0, 128]; // index 0 transparent, 1 half, rest opaque
    let scanlines = [
        0, 0x01, 0x23, // indices 0 1 2 3
        0, 0x32, 0x10, // indices 3 2 1 0
    ];
    let png = build_png(
        4,
        2,
        4,
        3,
        0,
        &[(b"PLTE", plte), (b"tRNS", trns)],
        &scanlines,
        false,
    );
    let image = decode_png(&png).unwrap();
    assert_eq!(
        image.rgba,
        vec![
            255, 0, 0, 0, // 0
            0, 255, 0, 128, // 1
            0, 0, 255, 255, // 2
            10, 20, 30, 255, // 3
            10, 20, 30, 255, // 3
            0, 0, 255, 255, // 2
            0, 255, 0, 128, // 1
            255, 0, 0, 0, // 0
        ]
    );
}

#[test]
fn png_gray_and_gray_alpha_and_rgb_trns() {
    // Grayscale 8-bit.
    let png = build_png(2, 1, 8, 0, 0, &[], &[0, 0, 200], false);
    assert_eq!(
        decode_png(&png).unwrap().rgba,
        vec![0, 0, 0, 255, 200, 200, 200, 255]
    );
    // Grayscale 4-bit scales ×17.
    let png = build_png(2, 1, 4, 0, 0, &[], &[0, 0x0F], false);
    assert_eq!(
        decode_png(&png).unwrap().rgba,
        vec![0, 0, 0, 255, 255, 255, 255, 255]
    );
    // Grayscale+alpha 8-bit, Sub filter (bpp=2).
    let row = [100u8, 50, 120, 60];
    let scanlines = filter_row(1, &row, None, 2);
    let png = build_png(2, 1, 8, 4, 0, &[], &scanlines, false);
    assert_eq!(
        decode_png(&png).unwrap().rgba,
        vec![100, 100, 100, 50, 120, 120, 120, 60]
    );
    // RGB 8-bit with tRNS colour.
    let trns = vec![0, 255, 0, 0, 0, 0]; // (255,0,0) transparent
    let png = build_png(
        2,
        1,
        8,
        2,
        0,
        &[(b"tRNS", trns)],
        &[0, 255, 0, 0, 1, 2, 3],
        false,
    );
    assert_eq!(
        decode_png(&png).unwrap().rgba,
        vec![255, 0, 0, 0, 1, 2, 3, 255]
    );
}

#[test]
fn png_rejects_bad_files() {
    // Interlaced.
    let png = build_png(1, 1, 8, 6, 1, &[], &[0, 1, 2, 3, 4], false);
    let err = decode_png(&png).unwrap_err();
    assert!(err.contains("interlaced"), "{err}");
    // Bad signature.
    assert!(decode_png(b"not a png at all").is_err());
    // Corrupted chunk CRC (flip a byte inside IDAT data region).
    let mut png = build_png(1, 1, 8, 6, 0, &[], &[0, 1, 2, 3, 4], false);
    let pos = png.windows(4).position(|w| w == b"IDAT").unwrap();
    png[pos + 6] ^= 0xFF;
    assert!(decode_png(&png).is_err());
    // Palette index out of range.
    let png = build_png(1, 1, 8, 3, 0, &[(b"PLTE", vec![1, 2, 3])], &[0, 5], false);
    assert!(decode_png(&png).is_err());
    // Unknown scanline filter.
    let png = build_png(1, 1, 8, 6, 0, &[], &[9, 1, 2, 3, 4], false);
    assert!(decode_png(&png).is_err());
}

// ---------- ZIP ----------

struct ZipEntrySpec {
    name: &'static str,
    method: u16,
    data: Vec<u8>,
    compressed: Vec<u8>,
}

fn build_zip(entries: &[ZipEntrySpec]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    for entry in entries {
        let local_offset = out.len() as u32;
        let crc = crc32(&entry.data);
        out.extend_from_slice(&0x0403_4B50u32.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes()); // version needed
        out.extend_from_slice(&0u16.to_le_bytes()); // flags
        out.extend_from_slice(&entry.method.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // time
        out.extend_from_slice(&0u16.to_le_bytes()); // date
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&(entry.compressed.len() as u32).to_le_bytes());
        out.extend_from_slice(&(entry.data.len() as u32).to_le_bytes());
        out.extend_from_slice(&(entry.name.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // extra len
        out.extend_from_slice(entry.name.as_bytes());
        out.extend_from_slice(&entry.compressed);

        central.extend_from_slice(&0x0201_4B50u32.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes()); // version made by
        central.extend_from_slice(&20u16.to_le_bytes()); // version needed
        central.extend_from_slice(&0u16.to_le_bytes()); // flags
        central.extend_from_slice(&entry.method.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&crc.to_le_bytes());
        central.extend_from_slice(&(entry.compressed.len() as u32).to_le_bytes());
        central.extend_from_slice(&(entry.data.len() as u32).to_le_bytes());
        central.extend_from_slice(&(entry.name.len() as u16).to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes()); // extra
        central.extend_from_slice(&0u16.to_le_bytes()); // comment
        central.extend_from_slice(&0u16.to_le_bytes()); // disk start
        central.extend_from_slice(&0u16.to_le_bytes()); // internal attrs
        central.extend_from_slice(&0u32.to_le_bytes()); // external attrs
        central.extend_from_slice(&local_offset.to_le_bytes());
        central.extend_from_slice(entry.name.as_bytes());
    }
    let central_offset = out.len() as u32;
    let central_size = central.len() as u32;
    out.extend_from_slice(&central);
    out.extend_from_slice(&0x0605_4B50u32.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes()); // disk
    out.extend_from_slice(&0u16.to_le_bytes()); // central disk
    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    out.extend_from_slice(&central_size.to_le_bytes());
    out.extend_from_slice(&central_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes()); // comment len
    out
}

#[test]
fn zip_stored_and_deflated_entries() {
    let json = br#"{"variants":{"":{"model":"minecraft:block/dirt"}}}"#.to_vec();
    let text = b"hello hello hello".to_vec();
    let zip = build_zip(&[
        ZipEntrySpec {
            name: "assets/minecraft/blockstates/dirt.json",
            method: 0,
            compressed: json.clone(),
            data: json.clone(),
        },
        ZipEntrySpec {
            // Deflate via a stored block inside the raw stream.
            name: "stored-deflate.txt",
            method: 8,
            compressed: deflate_stored(&text),
            data: text.clone(),
        },
        ZipEntrySpec {
            // Deflate via fixed Huffman (reference bytes).
            name: "fixed-deflate.txt",
            method: 8,
            compressed: hex("cb48cdc9c957c8409000"),
            data: text.clone(),
        },
    ]);
    let archive = ZipArchive::parse(&zip).unwrap();
    assert_eq!(archive.len(), 3);
    assert_eq!(
        archive.entry_names(),
        vec![
            "assets/minecraft/blockstates/dirt.json",
            "stored-deflate.txt",
            "fixed-deflate.txt"
        ]
    );
    assert!(archive.contains("fixed-deflate.txt"));
    assert!(!archive.contains("missing.txt"));
    assert_eq!(
        archive
            .read("assets/minecraft/blockstates/dirt.json")
            .unwrap(),
        Some(json)
    );
    assert_eq!(
        archive.read("stored-deflate.txt").unwrap(),
        Some(text.clone())
    );
    assert_eq!(archive.read("fixed-deflate.txt").unwrap(), Some(text));
    assert_eq!(archive.read("missing.txt").unwrap(), None);
}

#[test]
fn zip_rejects_bad_archives() {
    assert!(ZipArchive::parse(b"not a zip").is_err());
    assert!(ZipArchive::parse(&[]).is_err());

    let data = b"payload".to_vec();
    let good = build_zip(&[ZipEntrySpec {
        name: "a.txt",
        method: 0,
        compressed: data.clone(),
        data,
    }]);

    // ZIP64 sentinel entry count in the EOCD.
    let mut zip64 = good.clone();
    let eocd = zip64.len() - 22;
    zip64[eocd + 8..eocd + 10].copy_from_slice(&0xFFFFu16.to_le_bytes());
    zip64[eocd + 10..eocd + 12].copy_from_slice(&0xFFFFu16.to_le_bytes());
    let err = ZipArchive::parse(&zip64).err().unwrap();
    assert!(err.contains("ZIP64"), "{err}");

    // Encrypted flag in the central directory.
    let mut encrypted = good.clone();
    let central = encrypted
        .windows(4)
        .position(|w| w == 0x0201_4B50u32.to_le_bytes())
        .unwrap();
    encrypted[central + 8] |= 0x01;
    let err = ZipArchive::parse(&encrypted).err().unwrap();
    assert!(err.contains("encrypted"), "{err}");

    // Corrupted stored data fails the CRC check on read.
    let mut corrupt = good.clone();
    let name_pos = corrupt.windows(5).position(|w| w == b"a.txt").unwrap();
    corrupt[name_pos + 5] ^= 0xFF;
    let archive = ZipArchive::parse(&corrupt).unwrap();
    assert!(archive.read("a.txt").is_err());

    // Unsupported compression method.
    let unsupported = build_zip(&[ZipEntrySpec {
        name: "b.txt",
        method: 99,
        compressed: b"payload".to_vec(),
        data: b"payload".to_vec(),
    }]);
    let archive = ZipArchive::parse(&unsupported).unwrap();
    assert!(archive.read("b.txt").is_err());
}

// ---------- real jar (guarded) ----------

#[test]
fn real_client_jar_starter_texture_and_blockstate() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/research/original/client.jar");
    let Ok(jar) = std::fs::read(path) else {
        // research/ is excluded from source zips; skip gracefully.
        return;
    };
    let archive = ZipArchive::parse(&jar).unwrap();
    assert!(archive.len() > 1000, "jar entry count {}", archive.len());

    let blockstate = archive
        .read("assets/minecraft/blockstates/dirt.json")
        .unwrap()
        .expect("dirt blockstate in jar");
    let blockstate = String::from_utf8(blockstate).unwrap();
    assert!(blockstate.contains("minecraft:block/dirt"), "{blockstate}");

    let texture = archive
        .read("assets/minecraft/textures/block/dirt.png")
        .unwrap()
        .expect("dirt texture in jar");
    let image = decode_png(&texture).unwrap();
    assert_eq!((image.width, image.height), (16, 16));
    assert_eq!(image.rgba.len(), 16 * 16 * 4);
    // Dirt is opaque.
    assert!(image.rgba.as_chunks::<4>().0.iter().all(|px| px[3] == 255));
}

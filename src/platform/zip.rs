//! ZIP archive reader (central-directory based), implemented here
//! with zero external crates (C5 platform decoders).
//!
//! Scope is what reading the client jar / resource packs needs:
//! locate the End Of Central Directory record, parse the central
//! directory, and extract entries stored (method 0) or DEFLATE
//! compressed (method 8, via [`super::inflate`]). Entry CRC-32 and
//! uncompressed size are verified on read.
//!
//! Deliberately rejected with a clear error rather than mis-read:
//! ZIP64 (sentinel counts/sizes/offsets or a ZIP64 end record),
//! encrypted entries, multi-disk archives, and compression methods
//! other than 0/8. Entry names must be valid UTF-8 (jar entry names
//! are ASCII); data-descriptor entries (flag bit 3) are fine because
//! sizes come from the central directory, not the local header.

use super::inflate::inflate;

/// CRC-32 (IEEE 802.3, the ZIP/PNG polynomial 0xEDB88320), shared
/// with the PNG decoder's chunk check.
pub(crate) fn crc32(data: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    for (i, entry) in table.iter_mut().enumerate() {
        let mut crc = i as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                0xEDB8_8320 ^ (crc >> 1)
            } else {
                crc >> 1
            };
        }
        *entry = crc;
    }
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in data {
        crc = table[((crc ^ byte as u32) & 0xFF) as usize] ^ (crc >> 8);
    }
    crc ^ 0xFFFF_FFFF
}

const EOCD_SIGNATURE: u32 = 0x0605_4B50;
const ZIP64_EOCD_SIGNATURE: u32 = 0x0606_4B50;
const CENTRAL_SIGNATURE: u32 = 0x0201_4B50;
const LOCAL_SIGNATURE: u32 = 0x0403_4B50;

fn u16_le(data: &[u8], offset: usize) -> Result<u16, String> {
    let bytes = data
        .get(offset..offset + 2)
        .ok_or_else(|| "zip: unexpected end of archive".to_string())?;
    Ok(u16::from_le_bytes([bytes[0], bytes[1]]))
}

fn u32_le(data: &[u8], offset: usize) -> Result<u32, String> {
    let bytes = data
        .get(offset..offset + 4)
        .ok_or_else(|| "zip: unexpected end of archive".to_string())?;
    Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

struct Entry<'a> {
    name: &'a str,
    flags: u16,
    method: u16,
    crc: u32,
    compressed_size: usize,
    uncompressed_size: usize,
    local_offset: usize,
}

/// A parsed ZIP archive borrowing the archive bytes. Parsing reads
/// only the central directory; entry data is decompressed on
/// [`ZipArchive::read`].
pub struct ZipArchive<'a> {
    data: &'a [u8],
    entries: Vec<Entry<'a>>,
}

impl<'a> ZipArchive<'a> {
    /// Parse the central directory of `data`.
    pub fn parse(data: &'a [u8]) -> Result<Self, String> {
        let eocd = find_eocd(data)?;
        let disk = u16_le(data, eocd + 4)?;
        let central_disk = u16_le(data, eocd + 6)?;
        let entries_this_disk = u16_le(data, eocd + 8)?;
        let entry_count = u16_le(data, eocd + 10)?;
        let central_size = u32_le(data, eocd + 12)?;
        let central_offset = u32_le(data, eocd + 16)?;
        if entry_count == 0xFFFF || central_size == 0xFFFF_FFFF || central_offset == 0xFFFF_FFFF {
            return Err("zip: ZIP64 archives are not supported".to_string());
        }
        if disk != 0 || central_disk != 0 || entries_this_disk != entry_count {
            return Err("zip: multi-disk archives are not supported".to_string());
        }
        let central_start = central_offset as usize;
        let central_end = central_start
            .checked_add(central_size as usize)
            .filter(|&end| end <= data.len())
            .ok_or_else(|| "zip: central directory extends past end of archive".to_string())?;

        let mut entries = Vec::with_capacity(entry_count as usize);
        let mut pos = central_start;
        for _ in 0..entry_count {
            if pos + 46 > central_end {
                return Err("zip: truncated central directory entry".to_string());
            }
            if u32_le(data, pos)? != CENTRAL_SIGNATURE {
                return Err(format!(
                    "zip: bad central directory signature at offset {pos}"
                ));
            }
            let flags = u16_le(data, pos + 8)?;
            let method = u16_le(data, pos + 10)?;
            let crc = u32_le(data, pos + 16)?;
            let compressed_size = u32_le(data, pos + 20)?;
            let uncompressed_size = u32_le(data, pos + 24)?;
            let name_len = u16_le(data, pos + 28)? as usize;
            let extra_len = u16_le(data, pos + 30)? as usize;
            let comment_len = u16_le(data, pos + 32)? as usize;
            let disk_start = u16_le(data, pos + 34)?;
            let local_offset = u32_le(data, pos + 42)?;
            if compressed_size == 0xFFFF_FFFF
                || uncompressed_size == 0xFFFF_FFFF
                || local_offset == 0xFFFF_FFFF
            {
                return Err("zip: ZIP64 entries are not supported".to_string());
            }
            if disk_start != 0 {
                return Err("zip: multi-disk archives are not supported".to_string());
            }
            if flags & 0x0001 != 0 {
                return Err("zip: encrypted entries are not supported".to_string());
            }
            let name_start = pos + 46;
            let name_end = name_start + name_len;
            let entry_end = name_end + extra_len + comment_len;
            if entry_end > central_end {
                return Err("zip: central directory entry extends past directory".to_string());
            }
            let name = std::str::from_utf8(&data[name_start..name_end])
                .map_err(|_| "zip: entry name is not valid UTF-8".to_string())?;
            entries.push(Entry {
                name,
                flags,
                method,
                crc,
                compressed_size: compressed_size as usize,
                uncompressed_size: uncompressed_size as usize,
                local_offset: local_offset as usize,
            });
            pos = entry_end;
        }
        Ok(ZipArchive { data, entries })
    }

    /// All entry names, in central-directory order (directory entries
    /// included, with their trailing `/`).
    pub fn entry_names(&self) -> Vec<&str> {
        self.entries.iter().map(|entry| entry.name).collect()
    }

    /// Number of entries in the central directory.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the archive has no entries.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Whether an entry with exactly this name exists.
    pub fn contains(&self, name: &str) -> bool {
        self.entries.iter().any(|entry| entry.name == name)
    }

    /// Read and decompress one entry by exact name. Returns
    /// `Ok(None)` when no such entry exists (the first match wins if
    /// a name is duplicated). Uncompressed size and CRC-32 from the
    /// central directory are verified.
    pub fn read(&self, name: &str) -> Result<Option<Vec<u8>>, String> {
        let Some(entry) = self.entries.iter().find(|entry| entry.name == name) else {
            return Ok(None);
        };
        if entry.flags & 0x0001 != 0 {
            return Err(format!("zip: entry {name} is encrypted"));
        }
        let pos = entry.local_offset;
        if pos + 30 > self.data.len() {
            return Err(format!("zip: local header for {name} is truncated"));
        }
        if u32_le(self.data, pos)? != LOCAL_SIGNATURE {
            return Err(format!(
                "zip: bad local header signature for {name} at offset {pos}"
            ));
        }
        let local_name_len = u16_le(self.data, pos + 26)? as usize;
        let local_extra_len = u16_le(self.data, pos + 28)? as usize;
        let local_name_start = pos + 30;
        let data_start = local_name_start + local_name_len + local_extra_len;
        let local_name = self
            .data
            .get(local_name_start..local_name_start + local_name_len)
            .ok_or_else(|| format!("zip: local header for {name} is truncated"))?;
        if local_name != name.as_bytes() {
            return Err(format!(
                "zip: local header name does not match central directory for {name}"
            ));
        }
        let compressed = self
            .data
            .get(data_start..data_start + entry.compressed_size)
            .ok_or_else(|| format!("zip: data for {name} extends past end of archive"))?;
        let out = match entry.method {
            0 => {
                if entry.compressed_size != entry.uncompressed_size {
                    return Err(format!(
                        "zip: stored entry {name} size mismatch ({} compressed, {} uncompressed)",
                        entry.compressed_size, entry.uncompressed_size
                    ));
                }
                compressed.to_vec()
            }
            8 => inflate(compressed, Some(entry.uncompressed_size))
                .map_err(|e| format!("zip: cannot inflate {name}: {e}"))?,
            method => {
                return Err(format!(
                    "zip: entry {name} uses unsupported compression method {method}"
                ));
            }
        };
        if out.len() != entry.uncompressed_size {
            return Err(format!(
                "zip: entry {name} is {} bytes, central directory says {}",
                out.len(),
                entry.uncompressed_size
            ));
        }
        let actual_crc = crc32(&out);
        if actual_crc != entry.crc {
            return Err(format!(
                "zip: CRC-32 mismatch for {name} (directory {:#010x}, computed {actual_crc:#010x})",
                entry.crc
            ));
        }
        Ok(Some(out))
    }
}

/// Locate the End Of Central Directory record, scanning backwards
/// over the maximum comment size. A candidate only counts when its
/// declared comment length lands exactly on the end of the archive,
/// so signature bytes inside a comment or file data are not mistaken
/// for the record.
fn find_eocd(data: &[u8]) -> Result<usize, String> {
    if data.len() < 22 {
        return Err("zip: archive too small for end of central directory".to_string());
    }
    // A ZIP64 end record sits immediately before the EOCD locator /
    // EOCD; if its signature appears in the tail, reject up front
    // with the real reason instead of a confusing parse failure.
    let search_start = data.len().saturating_sub(22 + 0xFFFF);
    let mut pos = data.len() - 22;
    loop {
        if u32_le(data, pos)? == EOCD_SIGNATURE {
            let comment_len = u16_le(data, pos + 20)? as usize;
            if pos + 22 + comment_len == data.len() {
                // Check for a ZIP64 EOCD record + locator before it.
                if pos >= 20 {
                    let locator = pos - 20;
                    if u32_le(data, locator)? == 0x0706_4B50 {
                        return Err("zip: ZIP64 archives are not supported".to_string());
                    }
                }
                return Ok(pos);
            }
        }
        if u32_le(data, pos)? == ZIP64_EOCD_SIGNATURE {
            return Err("zip: ZIP64 archives are not supported".to_string());
        }
        if pos == search_start {
            break;
        }
        pos -= 1;
    }
    Err("zip: end of central directory not found".to_string())
}

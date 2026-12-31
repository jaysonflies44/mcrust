//! Port of `net/minecraft/world/level/chunk/storage/RegionFile` (+ RegionFileVersion ids) — C9,
//! TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30 (tools/evidence_c9.py): SECTOR_BYTES 4096,
//! 8192-byte header (1024 BE offset ints + 1024 BE timestamp
//! ints), index = localX + localZ*32, offset = sector<<8 |
//! count, record = BE i32 length (1+payload), version byte,
//! payload, compression ids 1 gzip / 2 zlib (default) /
//! 3 none / 4 lz4 / 127 custom, external .mcc at >= 256
//! sectors (stub length 1, version|128, payload-only file
//! c.<x>.<z>.mcc via temp+move). Write always allocates
//! fresh sectors, writes header, then frees the old run
//!   (OG order). LZ4/custom payloads error clearly (not
//! silently dropped). RegionBitmap first-fit allocation is
//! the port's allocator; see KNOWN_DIFFERENCES if the OG
//!   bitmap scan order differs.

use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::net::minecraft::world::level::chunk_pos::ChunkPos;
use crate::platform::deflate::{gzip_compress, gzip_decompress, zlib_compress};
use crate::platform::inflate::zlib_decompress;

pub const SECTOR_BYTES: usize = 4096;
pub const SECTOR_INTS: usize = 1024;
pub const CHUNK_HEADER_SIZE: usize = 5;
pub const HEADER_BYTES: usize = 8192;
pub const EXTERNAL_CHUNK_THRESHOLD: usize = 256;
pub const EXTERNAL_STREAM_FLAG: u8 = 128;

pub const VERSION_GZIP: u8 = 1;
pub const VERSION_DEFLATE: u8 = 2;
pub const VERSION_NONE: u8 = 3;
pub const VERSION_LZ4: u8 = 4;
pub const VERSION_CUSTOM: u8 = 127;

fn now_seconds() -> i32 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| (d.as_millis() / 1000) as i32)
        .unwrap_or(0)
}

fn size_to_sectors(size: usize) -> usize {
    size.div_ceil(SECTOR_BYTES)
}

pub struct RegionFile {
    path: PathBuf,
    external_dir: PathBuf,
    file: File,
    offsets: [i32; SECTOR_INTS],
    timestamps: [i32; SECTOR_INTS],
    used_sectors: Vec<bool>,
}

impl RegionFile {
    /// RegionFile(path, externalFileDir, sync). External dir
    /// must already exist (OG IllegalArgumentException).
    pub fn open(path: &Path, external_dir: &Path, sync: bool) -> Result<Self, String> {
        if !external_dir.is_dir() {
            return Err(format!(
                "external file directory {} does not exist",
                external_dir.display()
            ));
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("create {}: {e}", parent.display()))?;
        }
        let mut options = OpenOptions::new();
        options.read(true).write(true).create(true);
        let mut file = options
            .open(path)
            .map_err(|e| format!("open region {}: {e}", path.display()))?;
        let _ = sync; // DSYNC per-write is flush(); see docs.
        let mut offsets = [0i32; SECTOR_INTS];
        let mut timestamps = [0i32; SECTOR_INTS];
        let mut used = vec![false; 2];
        used[0] = true;
        used[1] = true;
        let file_size = file.metadata().map(|m| m.len()).unwrap_or(0);
        if file_size > 0 {
            let mut header = vec![0u8; HEADER_BYTES];
            file.seek(SeekFrom::Start(0))
                .map_err(|e| format!("seek region header: {e}"))?;
            let read = file
                .read(&mut header)
                .map_err(|e| format!("read region header: {e}"))?;
            if read != HEADER_BYTES {
                crate::log_warn!(
                    "c9.region",
                    "truncated region header in {} ({read} bytes)",
                    path.display()
                );
            }
            for i in 0..SECTOR_INTS {
                offsets[i] = i32::from_be_bytes([
                    header[i * 4],
                    header[i * 4 + 1],
                    header[i * 4 + 2],
                    header[i * 4 + 3],
                ]);
                let t = SECTOR_BYTES + i * 4;
                timestamps[i] =
                    i32::from_be_bytes([header[t], header[t + 1], header[t + 2], header[t + 3]]);
            }
            // OG ctor validation: zero entries that overlap the
            // header, have zero count, or start past EOF.
            for (i, offset_slot) in offsets.iter_mut().enumerate() {
                let offset = *offset_slot;
                if offset == 0 {
                    continue;
                }
                let sector = Self::sector_number(offset);
                let count = Self::num_sectors(offset);
                if sector < 2 || count == 0 || (sector as u64) * (SECTOR_BYTES as u64) > file_size {
                    crate::log_warn!(
                        "c9.region",
                        "invalid region offset entry {i} ({offset}) in {}; clearing",
                        path.display()
                    );
                    *offset_slot = 0;
                } else {
                    Self::force_used(&mut used, sector, count);
                }
            }
        }
        Ok(Self {
            path: path.to_path_buf(),
            external_dir: external_dir.to_path_buf(),
            file,
            offsets,
            timestamps,
            used_sectors: used,
        })
    }

    fn force_used(used: &mut Vec<bool>, sector: usize, count: usize) {
        if used.len() < sector + count {
            used.resize(sector + count, false);
        }
        for slot in &mut used[sector..sector + count] {
            *slot = true;
        }
    }

    fn allocate(&mut self, count: usize) -> usize {
        // First-fit scan (RegionBitmap.allocate subset).
        let mut start = 0usize;
        loop {
            if self.used_sectors.len() < start + count {
                self.used_sectors.resize(start + count, false);
            }
            if self.used_sectors[start..start + count]
                .iter()
                .all(|used| !used)
            {
                for slot in &mut self.used_sectors[start..start + count] {
                    *slot = true;
                }
                return start;
            }
            start += 1;
        }
    }

    fn free(&mut self, sector: usize, count: usize) {
        for i in sector..sector + count {
            if i < self.used_sectors.len() {
                self.used_sectors[i] = false;
            }
        }
    }

    pub fn offset_index(pos: ChunkPos) -> usize {
        (pos.get_region_local_x() + pos.get_region_local_z() * 32) as usize
    }
    fn pack_sector_offset(sector: usize, count: usize) -> i32 {
        ((sector as i32) << 8) | count as i32
    }
    fn num_sectors(offset: i32) -> usize {
        (offset & 0xFF) as usize
    }
    fn sector_number(offset: i32) -> usize {
        ((offset >> 8) & 0xFF_FFFF) as usize
    }

    pub fn has_chunk(&self, pos: ChunkPos) -> bool {
        self.offsets[Self::offset_index(pos)] != 0
    }

    fn external_path(&self, pos: ChunkPos) -> PathBuf {
        self.external_dir
            .join(format!("c.{}.{}.mcc", pos.x(), pos.z()))
    }

    fn write_header(&mut self) -> Result<(), String> {
        let mut header = vec![0u8; HEADER_BYTES];
        for i in 0..SECTOR_INTS {
            header[i * 4..i * 4 + 4].copy_from_slice(&self.offsets[i].to_be_bytes());
            let t = SECTOR_BYTES + i * 4;
            header[t..t + 4].copy_from_slice(&self.timestamps[i].to_be_bytes());
        }
        self.file
            .seek(SeekFrom::Start(0))
            .map_err(|e| format!("seek region header: {e}"))?;
        self.file
            .write_all(&header)
            .map_err(|e| format!("write region header: {e}"))
    }

    /// getChunkDataInputStream subset: decompressed chunk
    /// NBT bytes, None when absent. Corrupt records are an
    /// Err (OG logs + returns null; the port surfaces it so
    /// save/load never silently loses a chunk — stated
    /// deviation, KNOWN_DIFFERENCES).
    pub fn read_chunk(&mut self, pos: ChunkPos) -> Result<Option<Vec<u8>>, String> {
        let offset = self.offsets[Self::offset_index(pos)];
        if offset == 0 {
            return Ok(None);
        }
        let sector = Self::sector_number(offset);
        let count = Self::num_sectors(offset);
        let mut buf = vec![0u8; count * SECTOR_BYTES];
        self.file
            .seek(SeekFrom::Start((sector * SECTOR_BYTES) as u64))
            .map_err(|e| format!("seek chunk record: {e}"))?;
        let read = self
            .file
            .read(&mut buf)
            .map_err(|e| format!("read chunk record: {e}"))?;
        buf.truncate(read);
        if buf.len() < CHUNK_HEADER_SIZE {
            return Err(format!(
                "chunk {} record too short ({} bytes)",
                pos.x(),
                buf.len()
            ));
        }
        let length = i32::from_be_bytes([buf[0], buf[1], buf[2], buf[3]]);
        let version = buf[4];
        if length == 0 {
            return Err("chunk record length is 0".to_string());
        }
        let stream_length = length - 1;
        if stream_length < 0 || stream_length as usize > buf.len() - CHUNK_HEADER_SIZE {
            return Err(format!(
                "chunk record length {length} exceeds sector data {}",
                buf.len()
            ));
        }
        let payload = &buf[CHUNK_HEADER_SIZE..CHUNK_HEADER_SIZE + stream_length as usize];
        if version & EXTERNAL_STREAM_FLAG != 0 {
            if stream_length != 0 {
                return Err("chunk has both internal and external data".to_string());
            }
            let external = self.external_path(pos);
            let data = std::fs::read(&external)
                .map_err(|e| format!("read external chunk {}: {e}", external.display()))?;
            return Ok(Some(decompress(version & !EXTERNAL_STREAM_FLAG, &data)?));
        }
        Ok(Some(decompress(version, payload)?))
    }

    /// Write chunk NBT bytes with the default compression
    /// (VERSION_DEFLATE zlib, RegionFileVersion.selected).
    pub fn write_chunk(&mut self, pos: ChunkPos, nbt: &[u8]) -> Result<(), String> {
        let payload = zlib_compress(nbt);
        self.write_chunk_payload(pos, VERSION_DEFLATE, &payload)
    }

    pub fn write_chunk_payload(
        &mut self,
        pos: ChunkPos,
        version: u8,
        payload: &[u8],
    ) -> Result<(), String> {
        let index = Self::offset_index(pos);
        let old_offset = self.offsets[index];
        let record_len = CHUNK_HEADER_SIZE + payload.len();
        let sectors_needed = size_to_sectors(record_len);
        if sectors_needed >= EXTERNAL_CHUNK_THRESHOLD {
            // Oversized: 1-sector stub + external .mcc payload
            // (temp file, moved after header write — OG order).
            crate::log_warn!(
                "c9.region",
                "saving oversized chunk {},{} externally ({} bytes)",
                pos.x(),
                pos.z(),
                record_len
            );
            let tmp = self.external_dir.join(format!(
                "tmp-{}-{}-{}.mcc",
                pos.x(),
                pos.z(),
                std::process::id()
            ));
            std::fs::write(&tmp, payload).map_err(|e| format!("write external chunk temp: {e}"))?;
            let sector = self.allocate(1);
            let mut stub = Vec::with_capacity(CHUNK_HEADER_SIZE);
            stub.extend_from_slice(&1i32.to_be_bytes());
            stub.push(version | EXTERNAL_STREAM_FLAG);
            self.write_at_sector(sector, &stub)?;
            self.offsets[index] = Self::pack_sector_offset(sector, 1);
            self.timestamps[index] = now_seconds();
            self.write_header()?;
            let external = self.external_path(pos);
            std::fs::rename(&tmp, &external)
                .map_err(|e| format!("move external chunk into place: {e}"))?;
        } else {
            let sector = self.allocate(sectors_needed);
            let mut record = Vec::with_capacity(record_len);
            record.extend_from_slice(&((payload.len() + 1) as i32).to_be_bytes());
            record.push(version);
            record.extend_from_slice(payload);
            self.write_at_sector(sector, &record)?;
            self.offsets[index] = Self::pack_sector_offset(sector, sectors_needed);
            self.timestamps[index] = now_seconds();
            self.write_header()?;
            // Commit op: delete any stale external file.
            let external = self.external_path(pos);
            if external.exists() {
                let _ = std::fs::remove_file(&external);
            }
        }
        if old_offset != 0 {
            self.free(
                Self::sector_number(old_offset),
                Self::num_sectors(old_offset),
            );
        }
        Ok(())
    }

    fn write_at_sector(&mut self, sector: usize, data: &[u8]) -> Result<(), String> {
        self.file
            .seek(SeekFrom::Start((sector * SECTOR_BYTES) as u64))
            .map_err(|e| format!("seek chunk sector: {e}"))?;
        self.file
            .write_all(data)
            .map_err(|e| format!("write chunk sector: {e}"))
    }

    /// RegionFile.clear.
    pub fn clear(&mut self, pos: ChunkPos) -> Result<(), String> {
        let index = Self::offset_index(pos);
        let old_offset = self.offsets[index];
        self.offsets[index] = 0;
        self.timestamps[index] = now_seconds();
        self.write_header()?;
        let external = self.external_path(pos);
        if external.exists() {
            let _ = std::fs::remove_file(&external);
        }
        if old_offset != 0 {
            self.free(
                Self::sector_number(old_offset),
                Self::num_sectors(old_offset),
            );
        }
        Ok(())
    }

    pub fn flush(&mut self) -> Result<(), String> {
        self.file
            .sync_all()
            .map_err(|e| format!("sync region {}: {e}", self.path.display()))
    }

    /// close(): padToFullSector + force.
    pub fn close(&mut self) -> Result<(), String> {
        let size = self.file.metadata().map(|m| m.len()).unwrap_or(0);
        let padded = size.div_ceil(SECTOR_BYTES as u64) * SECTOR_BYTES as u64;
        if padded > size {
            self.file
                .seek(SeekFrom::Start(padded - 1))
                .map_err(|e| format!("seek pad: {e}"))?;
            self.file
                .write_all(&[0])
                .map_err(|e| format!("write pad: {e}"))?;
        }
        self.flush()
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

fn decompress(version: u8, payload: &[u8]) -> Result<Vec<u8>, String> {
    match version {
        VERSION_GZIP => gzip_decompress(payload),
        VERSION_DEFLATE => zlib_decompress(payload),
        VERSION_NONE => Ok(payload.to_vec()),
        VERSION_LZ4 => Err("chunk uses LZ4 region compression (id 4), not supported".to_string()),
        VERSION_CUSTOM => {
            Err("chunk uses custom region compression (id 127), not supported".to_string())
        }
        other => Err(format!("unknown region compression id {other}")),
    }
}

/// Compress with a named RegionFileVersion (write side for
/// tests / future option): gzip/deflate/none.
pub fn compress(version: u8, data: &[u8]) -> Result<Vec<u8>, String> {
    match version {
        VERSION_GZIP => Ok(gzip_compress(data)),
        VERSION_DEFLATE => Ok(zlib_compress(data)),
        VERSION_NONE => Ok(data.to_vec()),
        other => Err(format!("cannot write region compression id {other}")),
    }
}

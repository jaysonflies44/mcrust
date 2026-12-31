//! Port of `net/minecraft/nbt/NbtAccounter` — C9,
//! TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30 (tools/evidence_c9.py). Quotas/depth exact:
//! DEFAULT 2 MiB, UNCOMPRESSED 100 MiB, MAX_STACK_DEPTH 512.
//! Java NbtAccounterException surfaces as Err(String) with the
//! OG message (exception mapping is Phase 2.9).

pub const DEFAULT_NBT_QUOTA: i64 = 2_097_152;
pub const UNCOMPRESSED_NBT_QUOTA: i64 = 104_857_600;
pub const MAX_STACK_DEPTH: i32 = 512;

#[derive(Clone, Debug)]
pub struct NbtAccounter {
    quota: i64,
    usage: i64,
    max_depth: i32,
    depth: i32,
}

impl NbtAccounter {
    pub fn new(quota: i64, max_depth: i32) -> Self {
        Self {
            quota,
            usage: 0,
            max_depth,
            depth: 0,
        }
    }
    pub fn create(quota: i64) -> Self {
        Self::new(quota, MAX_STACK_DEPTH)
    }
    pub fn default_quota() -> Self {
        Self::new(DEFAULT_NBT_QUOTA, MAX_STACK_DEPTH)
    }
    pub fn uncompressed_quota() -> Self {
        Self::new(UNCOMPRESSED_NBT_QUOTA, MAX_STACK_DEPTH)
    }
    pub fn unlimited_heap() -> Self {
        Self::new(i64::MAX, MAX_STACK_DEPTH)
    }
    pub fn account_bytes_count(&mut self, bytes_per_entry: i64, count: i64) -> Result<(), String> {
        self.account_bytes(bytes_per_entry.wrapping_mul(count))
    }
    pub fn account_bytes(&mut self, size: i64) -> Result<(), String> {
        if size < 0 {
            return Err(format!(
                "Tried to account NBT tag with negative size: {size}"
            ));
        }
        if self.usage.wrapping_add(size) > self.quota {
            return Err(format!(
                "Tried to read NBT tag that was too big; tried to allocate: {} + {} bytes where max allowed: {}",
                self.usage, size, self.quota
            ));
        }
        self.usage += size;
        Ok(())
    }
    pub fn push_depth(&mut self) -> Result<(), String> {
        if self.depth >= self.max_depth {
            return Err(format!(
                "Tried to read NBT tag with too high complexity, depth > {}",
                self.max_depth
            ));
        }
        self.depth += 1;
        Ok(())
    }
    pub fn pop_depth(&mut self) -> Result<(), String> {
        if self.depth <= 0 {
            return Err("NBT-Accounter tried to pop stack-depth at top-level".to_string());
        }
        self.depth -= 1;
        Ok(())
    }
    pub fn get_usage(&self) -> i64 {
        self.usage
    }
    pub fn get_depth(&self) -> i32 {
        self.depth
    }
}

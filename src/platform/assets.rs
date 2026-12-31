//! Official asset pipeline skeleton (master prompt §16, Phase 4).
//!
//! Flow: version manifest → exact version metadata → asset index →
//! content-addressed objects, all from official Mojang endpoints, with
//! SHA-1 + size verification before any bytes are accepted, atomic
//! writes (temp file in the destination directory + rename), cache
//! revalidation before reuse, quarantine of corrupt cache entries, and
//! bounded retries for transient failures only. A failed or missing
//! download is reported as an error — never pretended present.
//!
//! This module is platform infrastructure outside the `net/minecraft`
//! class mirror: it contains no game rules and invents no
//! `net/minecraft` classes. The mirrored resource classes
//! (`Identifier`, `ResourceManager`, …) are ported separately in
//! Milestone C and will sit above this layer.
//!
//! Transport is behind the [`Fetcher`] trait. B4 deliberately ships no
//! HTTP client in the Rust library (DECISIONS.md: ureq 2.12.1 builds
//! offline for host + aarch64-android but adds ~55 crates and a ~2.1 MB
//! stripped probe `.so` against a 336 KB APK, and there is no
//! on-device caller yet); the host-side real fetcher is
//! `tools/fetch_assets.py` (urllib, official URLs only). On-device
//! fetching + the `INTERNET` permission land together in Milestone C
//! when the download is actually wired to the Activity/cache paths.
//!
//! Cache layout (mirrors the official launcher layout):
//! ```text
//! <root>/indexes/<id>.json
//! <root>/objects/<first-2-hex-of-hash>/<full-hash>
//! ```
//! `<root>` must live outside the source tree (host: `~/.cache/mcrust`;
//! Android: the app cache/files dir, wired in C — Phase 16.7).

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use super::json::{self, Value};
use super::sha1::{hex_encode, is_valid_sha1_hex, sha1_hex, Sha1};

/// Official version manifest (browser-verified 2026-12-30 against
/// multiple independent sources; the audit already fetched 26.4.1
/// metadata from Mojang piston-meta — AUDIT_REPORT.md §0.1).
pub const VERSION_MANIFEST_URL: &str =
    "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";

/// Official asset-object base: object URL is
/// `{OBJECTS_BASE_URL}/<first-2-hex-of-hash>/<full-hash>`
/// (browser-verified 2026-12-30, Minecraft Wiki game-files page).
pub const OBJECTS_BASE_URL: &str = "https://resources.download.minecraft.net";

/// Target version constants from the Milestone A audit snapshot, for
/// callers that need to pin the exact audited artifact
/// (AUDIT_REPORT.md §0.1). Live recheck 2026-12-30 (B4): client
/// identity unchanged, but asset index 36 SHA-1/totalSize had changed
/// in official metadata (da4a23ff…/485,408,223) — the pipeline always
/// verifies against live metadata, never against these constants;
/// see ASSETS_AND_DATA.md.
pub const AUDITED_ASSET_INDEX_ID: &str = "36";
pub const AUDITED_ASSET_INDEX_SHA1: &str = "0ce67b61b37acccf33b9851b92095c2b8343f9a9";
pub const AUDITED_ASSET_INDEX_SIZE: u64 = 626_816;
pub const AUDITED_ASSETS_TOTAL_SIZE: u64 = 485_393_412;
pub const AUDITED_CLIENT_SHA1: &str = "c51ee711a01fe08367403248f57ab6be85b372ac";
pub const AUDITED_CLIENT_SIZE: u64 = 42_629_497;

// ---------------------------------------------------------------------
// Metadata shapes
// ---------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManifestEntry {
    pub id: String,
    pub kind: String,
    pub url: String,
    /// SHA-1 of the version-metadata JSON, when the manifest gives one.
    pub sha1: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VersionManifest {
    pub latest_release: Option<String>,
    pub latest_snapshot: Option<String>,
    pub versions: Vec<ManifestEntry>,
}

impl VersionManifest {
    pub fn parse(text: &str) -> Result<Self, PipelineError> {
        let root = parse_json(text, "version manifest")?;
        let latest = root.get("latest");
        let versions = root
            .get("versions")
            .and_then(Value::as_array)
            .ok_or_else(|| shape_error("version manifest", "missing 'versions' array"))?;
        let mut entries = Vec::with_capacity(versions.len());
        for entry in versions {
            entries.push(ManifestEntry {
                id: req_str(entry, "id", "manifest entry")?,
                kind: req_str(entry, "type", "manifest entry")?,
                url: req_str(entry, "url", "manifest entry")?,
                sha1: opt_hash(entry, "sha1", "manifest entry")?,
            });
        }
        Ok(VersionManifest {
            latest_release: latest
                .and_then(|l| l.get("release"))
                .and_then(Value::as_str)
                .map(str::to_string),
            latest_snapshot: latest
                .and_then(|l| l.get("snapshot"))
                .and_then(Value::as_str)
                .map(str::to_string),
            versions: entries,
        })
    }

    /// Exact-id lookup. No "latest" substitution: the port targets one
    /// audited version and must fail loudly if it is absent.
    pub fn find(&self, id: &str) -> Result<&ManifestEntry, PipelineError> {
        self.versions
            .iter()
            .find(|entry| entry.id == id)
            .ok_or_else(|| PipelineError::VersionNotInManifest {
                version: id.to_string(),
            })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Download {
    pub sha1: String,
    pub size: u64,
    pub url: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssetIndexRef {
    pub id: String,
    pub sha1: String,
    pub size: u64,
    pub total_size: u64,
    pub url: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VersionMetadata {
    pub id: String,
    pub main_class: String,
    pub asset_index: AssetIndexRef,
    pub client: Download,
    pub server: Option<Download>,
}

impl VersionMetadata {
    pub fn parse(text: &str) -> Result<Self, PipelineError> {
        let root = parse_json(text, "version metadata")?;
        let asset_index = root
            .get("assetIndex")
            .ok_or_else(|| shape_error("version metadata", "missing 'assetIndex'"))?;
        let downloads = root
            .get("downloads")
            .ok_or_else(|| shape_error("version metadata", "missing 'downloads'"))?;
        let client = downloads
            .get("client")
            .ok_or_else(|| shape_error("version metadata", "missing 'downloads.client'"))?;
        Ok(VersionMetadata {
            id: req_str(&root, "id", "version metadata")?,
            main_class: req_str(&root, "mainClass", "version metadata")?,
            asset_index: AssetIndexRef {
                id: req_str(asset_index, "id", "assetIndex")?,
                sha1: req_hash(asset_index, "sha1", "assetIndex")?,
                size: req_u64(asset_index, "size", "assetIndex")?,
                total_size: req_u64(asset_index, "totalSize", "assetIndex")?,
                url: req_str(asset_index, "url", "assetIndex")?,
            },
            client: parse_download(client, "downloads.client")?,
            server: downloads
                .get("server")
                .map(|s| parse_download(s, "downloads.server"))
                .transpose()?,
        })
    }
}

fn parse_download(value: &Value, context: &str) -> Result<Download, PipelineError> {
    Ok(Download {
        sha1: req_hash(value, "sha1", context)?,
        size: req_u64(value, "size", context)?,
        url: req_str(value, "url", context)?,
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssetObject {
    /// Lowercase SHA-1 hex of the object bytes.
    pub hash: String,
    pub size: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssetIndex {
    /// Logical resource path → object. Sorted for deterministic work.
    pub objects: BTreeMap<String, AssetObject>,
    /// Legacy `virtual` / `map_to_resources` flags when present
    /// (absent in modern indexes; preserved, not acted on, in B4).
    pub virtual_: bool,
    pub map_to_resources: bool,
}

impl AssetIndex {
    pub fn parse(text: &str) -> Result<Self, PipelineError> {
        let root = parse_json(text, "asset index")?;
        let objects = root
            .get("objects")
            .and_then(Value::as_object)
            .ok_or_else(|| shape_error("asset index", "missing 'objects' object"))?;
        let mut map = BTreeMap::new();
        for (logical_path, entry) in objects {
            validate_logical_path(logical_path)?;
            map.insert(
                logical_path.clone(),
                AssetObject {
                    hash: req_hash(entry, "hash", "asset index object")?,
                    size: req_u64(entry, "size", "asset index object")?,
                },
            );
        }
        Ok(AssetIndex {
            objects: map,
            virtual_: root
                .get("virtual")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            map_to_resources: root
                .get("map_to_resources")
                .and_then(Value::as_bool)
                .unwrap_or(false),
        })
    }

    pub fn resolve(&self, logical_path: &str) -> Option<&AssetObject> {
        self.objects.get(logical_path)
    }

    /// Sum of sizes over unique hashes (what must actually be stored;
    /// several logical paths may share one object).
    pub fn unique_total_size(&self) -> u64 {
        let mut seen = BTreeMap::new();
        for object in self.objects.values() {
            seen.insert(&object.hash, object.size);
        }
        seen.values().sum()
    }

    pub fn unique_object_count(&self) -> usize {
        self.objects
            .values()
            .map(|object| &object.hash)
            .collect::<std::collections::BTreeSet<_>>()
            .len()
    }
}

/// Logical paths come from the index and are later mapped onto the
/// filesystem/resource system, so reject anything that could escape:
/// absolute paths, `..`/`.` components, backslashes, empty components.
pub fn validate_logical_path(path: &str) -> Result<(), PipelineError> {
    let bad = path.is_empty()
        || path.starts_with('/')
        || path.contains('\\')
        || path.contains('\0')
        || path
            .split('/')
            .any(|part| part.is_empty() || part == "." || part == "..");
    if bad {
        Err(PipelineError::InvalidLogicalPath {
            path: path.to_string(),
        })
    } else {
        Ok(())
    }
}

/// Official download URL for one content-addressed object.
pub fn object_url(hash: &str) -> Result<String, PipelineError> {
    let hash = normalize_hash(hash)?;
    Ok(format!("{OBJECTS_BASE_URL}/{}/{}", &hash[..2], hash))
}

/// Cache-relative path of one object: `objects/<first2>/<hash>`.
pub fn object_rel_path(hash: &str) -> Result<PathBuf, PipelineError> {
    let hash = normalize_hash(hash)?;
    Ok(PathBuf::from("objects").join(&hash[..2]).join(&hash))
}

fn normalize_hash(hash: &str) -> Result<String, PipelineError> {
    if is_valid_sha1_hex(hash) {
        Ok(hash.to_ascii_lowercase())
    } else {
        Err(PipelineError::InvalidHash {
            hash: hash.to_string(),
        })
    }
}

// ---------------------------------------------------------------------
// Errors, fetching, retries
// ---------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FetchError {
    /// Network-level failure that may succeed on retry (timeout, reset,
    /// DNS hiccup, truncated body).
    Transient(String),
    /// Failure that retrying will not fix (bad URL, TLS/config error).
    Permanent(String),
    Http {
        status: u16,
        url: String,
    },
}

impl FetchError {
    pub fn is_transient(&self) -> bool {
        match self {
            FetchError::Transient(_) => true,
            FetchError::Permanent(_) => false,
            FetchError::Http { status, .. } => {
                *status == 408 || *status == 429 || (500..600).contains(status)
            }
        }
    }
}

impl fmt::Display for FetchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FetchError::Transient(msg) => write!(f, "transient fetch error: {msg}"),
            FetchError::Permanent(msg) => write!(f, "permanent fetch error: {msg}"),
            FetchError::Http { status, url } => write!(f, "HTTP {status} for {url}"),
        }
    }
}

impl std::error::Error for FetchError {}

/// Transport boundary. Implementations fetch one URL fully into memory;
/// asset objects and metadata are small enough for this skeleton, and
/// streaming/resume is recorded remaining work (Phase 4.8) rather than
/// faked. Implementations must only be pointed at official URLs taken
/// from verified metadata.
pub trait Fetcher {
    fn fetch(&self, url: &str) -> Result<Vec<u8>, FetchError>;
}

/// In-memory fetcher for tests and offline fixtures: exact URL → bytes,
/// with a scripted failure queue consumed before successes, and a call
/// log so retry/cache-hit behaviour is assertable.
#[derive(Default)]
pub struct MemoryFetcher {
    pub responses: BTreeMap<String, Vec<u8>>,
    pub failures: std::cell::RefCell<Vec<FetchError>>,
    pub calls: std::cell::RefCell<Vec<String>>,
}

impl MemoryFetcher {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, url: &str, bytes: Vec<u8>) -> &mut Self {
        self.responses.insert(url.to_string(), bytes);
        self
    }

    pub fn fail_next(&self, error: FetchError) {
        self.failures.borrow_mut().push(error);
    }

    pub fn call_count(&self) -> usize {
        self.calls.borrow().len()
    }
}

impl Fetcher for MemoryFetcher {
    fn fetch(&self, url: &str) -> Result<Vec<u8>, FetchError> {
        self.calls.borrow_mut().push(url.to_string());
        if !self.failures.borrow().is_empty() {
            return Err(self.failures.borrow_mut().remove(0));
        }
        self.responses
            .get(url)
            .cloned()
            .ok_or_else(|| FetchError::Http {
                status: 404,
                url: url.to_string(),
            })
    }
}

/// Bounded retry: only transient failures retry, backoff doubles from
/// `initial_backoff` capped at `max_backoff`. `max_attempts` counts
/// the first try (1 = no retries).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RetryPolicy {
    pub max_attempts: u32,
    pub initial_backoff: Duration,
    pub max_backoff: Duration,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        RetryPolicy {
            max_attempts: 3,
            initial_backoff: Duration::from_millis(500),
            max_backoff: Duration::from_secs(8),
        }
    }
}

impl RetryPolicy {
    /// Backoff before retry number `retry` (1 = first retry).
    pub fn backoff_for(&self, retry: u32) -> Duration {
        let factor = 1u32
            .checked_shl(retry.saturating_sub(1))
            .unwrap_or(u32::MAX);
        self.initial_backoff
            .saturating_mul(factor)
            .min(self.max_backoff)
    }
}

/// Fetch with retries. The sleeper is injected so tests never really
/// sleep and Android can later plug in its own scheduling/cancellation.
pub fn fetch_with_retry(
    fetcher: &dyn Fetcher,
    url: &str,
    policy: &RetryPolicy,
    sleeper: &dyn Fn(Duration),
) -> Result<Vec<u8>, PipelineError> {
    let attempts = policy.max_attempts.max(1);
    let mut attempt = 0;
    loop {
        attempt += 1;
        match fetcher.fetch(url) {
            Ok(bytes) => return Ok(bytes),
            Err(error) => {
                if !error.is_transient() || attempt >= attempts {
                    return Err(PipelineError::Fetch {
                        url: url.to_string(),
                        attempts: attempt,
                        error,
                    });
                }
                sleeper(policy.backoff_for(attempt));
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PipelineError {
    Fetch {
        url: String,
        attempts: u32,
        error: FetchError,
    },
    /// Downloaded bytes do not match the published hash.
    HashMismatch {
        what: String,
        expected: String,
        actual: String,
    },
    /// Downloaded/cached bytes do not match the published size
    /// (covers truncation).
    SizeMismatch {
        what: String,
        expected: u64,
        actual: u64,
    },
    /// Logical path is not in the asset index, or its object is absent
    /// from the cache when presence was required. Reported, never
    /// silently substituted.
    Missing {
        logical_path: String,
    },
    VersionNotInManifest {
        version: String,
    },
    InvalidHash {
        hash: String,
    },
    InvalidLogicalPath {
        path: String,
    },
    InvalidIndexId {
        id: String,
    },
    /// JSON syntax or metadata-shape problem, with context.
    Parse {
        context: String,
        message: String,
    },
    /// Cache quota would be exceeded; nothing was fetched or written.
    StorageLimit {
        limit: u64,
        used: u64,
        needed: u64,
    },
    Io {
        path: PathBuf,
        message: String,
    },
}

impl fmt::Display for PipelineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PipelineError::Fetch {
                url,
                attempts,
                error,
            } => write!(
                f,
                "fetching {url} failed after {attempts} attempt(s): {error}"
            ),
            PipelineError::HashMismatch {
                what,
                expected,
                actual,
            } => write!(
                f,
                "{what}: SHA-1 mismatch, expected {expected}, got {actual}"
            ),
            PipelineError::SizeMismatch {
                what,
                expected,
                actual,
            } => write!(
                f,
                "{what}: size mismatch, expected {expected} bytes, got {actual}"
            ),
            PipelineError::Missing { logical_path } => {
                write!(f, "asset missing: {logical_path} is not available")
            }
            PipelineError::VersionNotInManifest { version } => {
                write!(f, "version {version} not present in the official manifest")
            }
            PipelineError::InvalidHash { hash } => write!(f, "invalid SHA-1 hash: {hash:?}"),
            PipelineError::InvalidLogicalPath { path } => {
                write!(f, "invalid logical resource path: {path:?}")
            }
            PipelineError::InvalidIndexId { id } => write!(f, "invalid asset index id: {id:?}"),
            PipelineError::Parse { context, message } => {
                write!(f, "{context}: {message}")
            }
            PipelineError::StorageLimit {
                limit,
                used,
                needed,
            } => write!(
                f,
                "cache storage limit {limit} bytes would be exceeded \
                 (used {used}, need {needed} more)"
            ),
            PipelineError::Io { path, message } => {
                write!(f, "I/O error at {}: {message}", path.display())
            }
        }
    }
}

impl std::error::Error for PipelineError {}

// ---------------------------------------------------------------------
// Content-addressed cache
// ---------------------------------------------------------------------

/// Outcome of checking one cached file against its published hash/size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CacheState {
    Valid,
    Absent,
    /// Present but wrong size and/or hash; must not be used.
    Corrupt,
}

pub struct AssetCache {
    root: PathBuf,
    /// Optional byte quota over `objects/` + `indexes/` (Phase 4.8
    /// storage limits). `None` = unbounded (host default).
    max_bytes: Option<u64>,
}

impl AssetCache {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        AssetCache {
            root: root.into(),
            max_bytes: None,
        }
    }

    pub fn with_max_bytes(mut self, max_bytes: u64) -> Self {
        self.max_bytes = Some(max_bytes);
        self
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn index_path(&self, id: &str) -> Result<PathBuf, PipelineError> {
        if id.is_empty()
            || !id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
            || id.starts_with('.')
        {
            return Err(PipelineError::InvalidIndexId { id: id.to_string() });
        }
        Ok(self.root.join("indexes").join(format!("{id}.json")))
    }

    pub fn object_path(&self, hash: &str) -> Result<PathBuf, PipelineError> {
        Ok(self.root.join(object_rel_path(hash)?))
    }

    /// Verify a cached file (size first, then streaming SHA-1) without
    /// loading it whole. Missing file is `Absent`, not an error.
    pub fn check_file(path: &Path, expected_sha1: &str, expected_size: u64) -> CacheState {
        let metadata = match fs::metadata(path) {
            Ok(metadata) if metadata.is_file() => metadata,
            _ => return CacheState::Absent,
        };
        if metadata.len() != expected_size {
            return CacheState::Corrupt;
        }
        match hash_file(path) {
            Ok(actual) if actual == expected_sha1.to_ascii_lowercase() => CacheState::Valid,
            _ => CacheState::Corrupt,
        }
    }

    /// Ensure the asset index for `reference` is cached and verified,
    /// then parse and return it. A valid cache entry is reused without
    /// fetching (revalidated first); a corrupt entry is quarantined
    /// and refetched; fetched bytes are verified before the atomic
    /// write, so a bad download never lands at the final path.
    pub fn ensure_index(
        &self,
        fetcher: &dyn Fetcher,
        reference: &AssetIndexRef,
        policy: &RetryPolicy,
        sleeper: &dyn Fn(Duration),
    ) -> Result<AssetIndex, PipelineError> {
        let path = self.index_path(&reference.id)?;
        self.ensure_verified_file(
            fetcher,
            &path,
            &reference.url,
            &reference.sha1,
            reference.size,
            &format!("asset index {}", reference.id),
            policy,
            sleeper,
        )?;
        let text = fs::read_to_string(&path).map_err(|e| io_error(&path, e))?;
        AssetIndex::parse(&text)
    }

    /// Ensure one logical asset is cached and verified; returns its
    /// content-addressed path. Unknown logical paths are `Missing`.
    pub fn ensure_object(
        &self,
        fetcher: &dyn Fetcher,
        index: &AssetIndex,
        logical_path: &str,
        policy: &RetryPolicy,
        sleeper: &dyn Fn(Duration),
    ) -> Result<PathBuf, PipelineError> {
        let object = index
            .resolve(logical_path)
            .ok_or_else(|| PipelineError::Missing {
                logical_path: logical_path.to_string(),
            })?;
        self.ensure_object_by_hash(fetcher, object, policy, sleeper)
    }

    pub fn ensure_object_by_hash(
        &self,
        fetcher: &dyn Fetcher,
        object: &AssetObject,
        policy: &RetryPolicy,
        sleeper: &dyn Fn(Duration),
    ) -> Result<PathBuf, PipelineError> {
        let path = self.object_path(&object.hash)?;
        let url = object_url(&object.hash)?;
        self.ensure_verified_file(
            fetcher,
            &path,
            &url,
            &object.hash,
            object.size,
            &format!("asset object {}", object.hash),
            policy,
            sleeper,
        )?;
        Ok(path)
    }

    /// Logical paths whose object is absent or corrupt in the cache
    /// (full hash revalidation). Empty means the whole index is
    /// present and verified.
    pub fn missing_objects(&self, index: &AssetIndex) -> Vec<String> {
        let mut missing = Vec::new();
        for (logical_path, object) in &index.objects {
            let state = match self.object_path(&object.hash) {
                Ok(path) => Self::check_file(&path, &object.hash, object.size),
                Err(_) => CacheState::Corrupt,
            };
            if state != CacheState::Valid {
                missing.push(logical_path.clone());
            }
        }
        missing
    }

    /// Bytes currently stored under `indexes/` + `objects/`
    /// (quarantine/temp files included — they occupy real storage).
    pub fn used_bytes(&self) -> u64 {
        fn walk(dir: &Path) -> u64 {
            let mut total = 0;
            if let Ok(entries) = fs::read_dir(dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_dir() {
                        total += walk(&path);
                    } else if let Ok(metadata) = entry.metadata() {
                        total += metadata.len();
                    }
                }
            }
            total
        }
        walk(&self.root.join("indexes")) + walk(&self.root.join("objects"))
    }

    #[allow(clippy::too_many_arguments)]
    fn ensure_verified_file(
        &self,
        fetcher: &dyn Fetcher,
        path: &Path,
        url: &str,
        expected_sha1: &str,
        expected_size: u64,
        what: &str,
        policy: &RetryPolicy,
        sleeper: &dyn Fn(Duration),
    ) -> Result<(), PipelineError> {
        let expected_sha1 = normalize_hash(expected_sha1)?;
        match Self::check_file(path, &expected_sha1, expected_size) {
            CacheState::Valid => return Ok(()),
            CacheState::Corrupt => quarantine(path)?,
            CacheState::Absent => {}
        }
        if let Some(limit) = self.max_bytes {
            let used = self.used_bytes();
            if used.saturating_add(expected_size) > limit {
                return Err(PipelineError::StorageLimit {
                    limit,
                    used,
                    needed: expected_size,
                });
            }
        }
        let bytes = fetch_with_retry(fetcher, url, policy, sleeper)?;
        verify_bytes(&bytes, &expected_sha1, expected_size, what)?;
        write_atomic(path, &bytes)
    }
}

/// Verify downloaded bytes against published size + SHA-1. Size is
/// checked first so truncation is reported as truncation.
pub fn verify_bytes(
    bytes: &[u8],
    expected_sha1: &str,
    expected_size: u64,
    what: &str,
) -> Result<(), PipelineError> {
    if bytes.len() as u64 != expected_size {
        return Err(PipelineError::SizeMismatch {
            what: what.to_string(),
            expected: expected_size,
            actual: bytes.len() as u64,
        });
    }
    let actual = sha1_hex(bytes);
    if actual != expected_sha1.to_ascii_lowercase() {
        return Err(PipelineError::HashMismatch {
            what: what.to_string(),
            expected: expected_sha1.to_ascii_lowercase(),
            actual,
        });
    }
    Ok(())
}

fn hash_file(path: &Path) -> io::Result<String> {
    let mut file = fs::File::open(path)?;
    let mut hasher = Sha1::new();
    let mut buffer = [0u8; 8192];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hex_encode(&hasher.finalize()))
}

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Write `bytes` to `path` atomically: temp file in the same
/// directory, flush + fsync, then rename over the destination. On any
/// failure the temp file is removed and the destination is untouched,
/// so an interrupted download is never treated as valid (§16).
pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), PipelineError> {
    let dir = path.parent().ok_or_else(|| PipelineError::Io {
        path: path.to_path_buf(),
        message: "destination has no parent directory".to_string(),
    })?;
    fs::create_dir_all(dir).map_err(|e| io_error(dir, e))?;
    let unique = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let temp = dir.join(format!(".tmp-{}-{}", std::process::id(), unique));
    let result = (|| -> io::Result<()> {
        let mut file = fs::File::create(&temp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temp, path)
    })();
    if let Err(error) = result {
        let _ = fs::remove_file(&temp);
        return Err(io_error(path, error));
    }
    Ok(())
}

/// Move a corrupt cache file aside (`<name>.corrupt`, then
/// `.corrupt.1`, …) so it is preserved for diagnosis but never used.
/// Falls back to deletion if the rename fails.
fn quarantine(path: &Path) -> Result<(), PipelineError> {
    let file_name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "entry".to_string());
    let dir = path.parent().unwrap_or_else(|| Path::new("."));
    for suffix in 0..100 {
        let candidate = if suffix == 0 {
            dir.join(format!("{file_name}.corrupt"))
        } else {
            dir.join(format!("{file_name}.corrupt.{suffix}"))
        };
        if !candidate.exists() {
            return fs::rename(path, &candidate)
                .or_else(|_| fs::remove_file(path))
                .map_err(|e| io_error(path, e));
        }
    }
    fs::remove_file(path).map_err(|e| io_error(path, e))
}

fn io_error(path: &Path, error: io::Error) -> PipelineError {
    PipelineError::Io {
        path: path.to_path_buf(),
        message: error.to_string(),
    }
}

// ---------------------------------------------------------------------
// Metadata field extraction helpers
// ---------------------------------------------------------------------

fn parse_json(text: &str, context: &str) -> Result<Value, PipelineError> {
    json::parse(text).map_err(|error| PipelineError::Parse {
        context: context.to_string(),
        message: error.to_string(),
    })
}

fn shape_error(context: &str, message: &str) -> PipelineError {
    PipelineError::Parse {
        context: context.to_string(),
        message: message.to_string(),
    }
}

fn req_str(value: &Value, key: &str, context: &str) -> Result<String, PipelineError> {
    value
        .get(key)
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| shape_error(context, &format!("missing or non-string '{key}'")))
}

fn req_u64(value: &Value, key: &str, context: &str) -> Result<u64, PipelineError> {
    value
        .get(key)
        .and_then(Value::as_u64)
        .ok_or_else(|| shape_error(context, &format!("missing or non-integer '{key}'")))
}

fn req_hash(value: &Value, key: &str, context: &str) -> Result<String, PipelineError> {
    normalize_hash(&req_str(value, key, context)?)
}

fn opt_hash(value: &Value, key: &str, context: &str) -> Result<Option<String>, PipelineError> {
    match value.get(key) {
        None => Ok(None),
        Some(_) => req_hash(value, key, context).map(Some),
    }
}

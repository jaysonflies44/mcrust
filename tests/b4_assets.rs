//! B4 official asset pipeline tests (master prompt §16, Phase 4).
//!
//! Fixtures are tiny and synthetic: real audited identifiers
//! (26.4.1, asset index 36 and its published hash/sizes from
//! AUDIT_REPORT.md §0.1) with `example.invalid` URLs, and fake objects
//! whose bytes are known SHA-1 test vectors. No proprietary asset
//! content, no network: transport is `MemoryFetcher`.

use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use mcrust::platform::assets::{
    object_rel_path, object_url, validate_logical_path, AssetCache, AssetIndex, AssetIndexRef,
    AssetObject, CacheState, FetchError, MemoryFetcher, PipelineError, RetryPolicy,
    VersionManifest, VersionMetadata, AUDITED_ASSETS_TOTAL_SIZE, AUDITED_ASSET_INDEX_ID,
    AUDITED_ASSET_INDEX_SHA1, AUDITED_ASSET_INDEX_SIZE, AUDITED_CLIENT_SHA1, AUDITED_CLIENT_SIZE,
};
use mcrust::platform::sha1::sha1_hex;

// Known SHA-1 vectors used as fake asset objects.
const ABC: &[u8] = b"abc";
const ABC_HASH: &str = "a9993e364706816aba3e25717850c26c9cd0d89d";
const EMPTY_HASH: &str = "da39a3ee5e6b4b0d3255bfef95601890afd80709";
const HELLO: &[u8] = b"hello world";
const HELLO_HASH: &str = "2aae6c35c94fcfb415dbe95f408b9ce91ee846ed";

fn temp_cache(name: &str) -> (PathBuf, AssetCache) {
    let root = std::env::temp_dir().join(format!(
        "mcrust-b4-{}-{}-{}",
        name,
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let cache = AssetCache::new(root.clone());
    (root, cache)
}

fn no_sleep() -> impl Fn(Duration) {
    |_| {}
}

fn index_fixture() -> String {
    format!(
        r#"{{"objects":{{
            "test/a.txt":{{"hash":"{ABC_HASH}","size":3}},
            "test/empty.txt":{{"hash":"{EMPTY_HASH}","size":0}},
            "test/alias_of_a.txt":{{"hash":"{ABC_HASH}","size":3}},
            "test/hello.txt":{{"hash":"{HELLO_HASH}","size":11}}
        }}}}"#
    )
}

fn index_ref_for(text: &str) -> AssetIndexRef {
    AssetIndexRef {
        id: "36".to_string(),
        sha1: sha1_hex(text.as_bytes()),
        size: text.len() as u64,
        total_size: 17,
        url: "https://example.invalid/index.json".to_string(),
    }
}

#[test]
fn version_metadata_fixture_parses_with_audited_identifiers() {
    let text = format!(
        r#"{{"id":"26.4.1","mainClass":"net.minecraft.client.main.Main",
            "assetIndex":{{"id":"{AUDITED_ASSET_INDEX_ID}",
              "sha1":"{AUDITED_ASSET_INDEX_SHA1}","size":{AUDITED_ASSET_INDEX_SIZE},
              "totalSize":{AUDITED_ASSETS_TOTAL_SIZE},
              "url":"https://example.invalid/36.json"}},
            "downloads":{{
              "client":{{"sha1":"{AUDITED_CLIENT_SHA1}","size":{AUDITED_CLIENT_SIZE},
                         "url":"https://example.invalid/client.jar"}},
              "server":{{"sha1":"{EMPTY_HASH}","size":0,
                         "url":"https://example.invalid/server.jar"}}}},
            "libraries":[],"arguments":{{"game":[]}}}}"#
    );
    let metadata = VersionMetadata::parse(&text).unwrap();
    assert_eq!(metadata.id, "26.4.1");
    assert_eq!(metadata.main_class, "net.minecraft.client.main.Main");
    assert_eq!(metadata.asset_index.id, "36");
    assert_eq!(metadata.asset_index.sha1, AUDITED_ASSET_INDEX_SHA1);
    assert_eq!(metadata.asset_index.size, 626_816);
    assert_eq!(metadata.asset_index.total_size, 485_393_412);
    assert_eq!(metadata.client.sha1, AUDITED_CLIENT_SHA1);
    assert_eq!(metadata.client.size, 42_629_497);
    assert!(metadata.server.is_some());

    // Missing required pieces are shape errors, not defaults.
    assert!(matches!(
        VersionMetadata::parse(r#"{"id":"26.4.1"}"#),
        Err(PipelineError::Parse { .. })
    ));
    assert!(matches!(
        VersionMetadata::parse("not json"),
        Err(PipelineError::Parse { .. })
    ));
    // A malformed published hash is rejected at parse time.
    let bad = text.replace(AUDITED_ASSET_INDEX_SHA1, "xyz");
    assert!(matches!(
        VersionMetadata::parse(&bad),
        Err(PipelineError::InvalidHash { .. })
    ));
}

#[test]
fn manifest_parse_and_exact_version_lookup() {
    let text = format!(
        r#"{{"latest":{{"release":"26.4.1","snapshot":"26.5-snap"}},
            "versions":[
              {{"id":"26.4.1","type":"release",
                "url":"https://example.invalid/26.4.1.json","sha1":"{ABC_HASH}"}},
              {{"id":"1.0","type":"old_alpha","url":"https://example.invalid/1.0.json"}}]}}"#
    );
    let manifest = VersionManifest::parse(&text).unwrap();
    assert_eq!(manifest.latest_release.as_deref(), Some("26.4.1"));
    let entry = manifest.find("26.4.1").unwrap();
    assert_eq!(entry.sha1.as_deref(), Some(ABC_HASH));
    assert_eq!(manifest.find("1.0").unwrap().sha1, None);
    // No silent "latest" substitution for an absent version.
    assert!(matches!(
        manifest.find("9.9.9"),
        Err(PipelineError::VersionNotInManifest { .. })
    ));
}

#[test]
fn asset_index_parse_flags_and_unique_totals() {
    let index = AssetIndex::parse(&index_fixture()).unwrap();
    assert_eq!(index.objects.len(), 4);
    assert!(!index.virtual_ && !index.map_to_resources);
    // Two logical paths share one object: stored once.
    assert_eq!(index.unique_object_count(), 3);
    assert_eq!(index.unique_total_size(), 14);
    assert_eq!(index.resolve("test/a.txt").unwrap().hash, ABC_HASH);
    assert!(index.resolve("test/nope.txt").is_none());

    let legacy =
        AssetIndex::parse(r#"{"virtual":true,"map_to_resources":true,"objects":{}}"#).unwrap();
    assert!(legacy.virtual_ && legacy.map_to_resources);

    // Escaping logical paths are rejected at parse time.
    for bad_path in ["../evil", "/abs/path", "a//b", "a/./b", "a\\b", ""] {
        let text = format!(
            r#"{{"objects":{{"{}":{{"hash":"{ABC_HASH}","size":3}}}}}}"#,
            bad_path.replace('\\', "\\\\")
        );
        assert!(
            matches!(
                AssetIndex::parse(&text),
                Err(PipelineError::InvalidLogicalPath { .. })
            ),
            "path {bad_path:?} must be rejected"
        );
        assert!(validate_logical_path(bad_path).is_err());
    }
}

#[test]
fn object_url_and_cache_layout() {
    assert_eq!(
        object_url(ABC_HASH).unwrap(),
        format!("https://resources.download.minecraft.net/a9/{ABC_HASH}")
    );
    assert_eq!(
        object_rel_path(ABC_HASH).unwrap(),
        PathBuf::from("objects").join("a9").join(ABC_HASH)
    );
    // Uppercase hashes normalise; garbage is rejected.
    assert!(object_url(&ABC_HASH.to_uppercase())
        .unwrap()
        .ends_with(ABC_HASH));
    assert!(matches!(
        object_url("not-a-hash"),
        Err(PipelineError::InvalidHash { .. })
    ));
}

#[test]
fn ensure_index_and_objects_then_cache_hit_without_fetching() {
    let (root, cache) = temp_cache("hit");
    let text = index_fixture();
    let reference = index_ref_for(&text);
    let mut fetcher = MemoryFetcher::new();
    fetcher.add(&reference.url, text.clone().into_bytes());
    fetcher.add(&object_url(ABC_HASH).unwrap(), ABC.to_vec());
    fetcher.add(&object_url(EMPTY_HASH).unwrap(), Vec::new());
    fetcher.add(&object_url(HELLO_HASH).unwrap(), HELLO.to_vec());

    let policy = RetryPolicy::default();
    let index = cache
        .ensure_index(&fetcher, &reference, &policy, &no_sleep())
        .unwrap();
    assert_eq!(index.objects.len(), 4);
    assert!(cache.index_path("36").unwrap().ends_with("indexes/36.json"));

    for logical in ["test/a.txt", "test/empty.txt", "test/hello.txt"] {
        let path = cache
            .ensure_object(&fetcher, &index, logical, &policy, &no_sleep())
            .unwrap();
        assert!(path.starts_with(root.join("objects")));
    }
    assert!(cache.missing_objects(&index).is_empty());
    let calls_after_download = fetcher.call_count();
    assert_eq!(calls_after_download, 4, "index + 3 unique objects");

    // Second pass: everything revalidates from cache, zero fetches,
    // even with a fetcher that would now fail.
    let failing = MemoryFetcher::new();
    let index2 = cache
        .ensure_index(&failing, &reference, &policy, &no_sleep())
        .unwrap();
    cache
        .ensure_object(&failing, &index2, "test/a.txt", &policy, &no_sleep())
        .unwrap();
    assert_eq!(failing.call_count(), 0);
    fs::remove_dir_all(&root).ok();
}

#[test]
fn hash_mismatch_and_truncation_rejected_nothing_at_final_path() {
    let (root, cache) = temp_cache("mismatch");
    let object = AssetObject {
        hash: ABC_HASH.to_string(),
        size: 3,
    };
    let url = object_url(ABC_HASH).unwrap();
    let policy = RetryPolicy::default();
    let final_path = cache.object_path(ABC_HASH).unwrap();

    // Same size, wrong bytes -> hash mismatch.
    let mut fetcher = MemoryFetcher::new();
    fetcher.add(&url, b"xyz".to_vec());
    let err = cache
        .ensure_object_by_hash(&fetcher, &object, &policy, &no_sleep())
        .unwrap_err();
    assert!(matches!(err, PipelineError::HashMismatch { .. }), "{err}");
    assert!(
        !final_path.exists(),
        "bad bytes must not land at final path"
    );

    // Truncated -> size mismatch (reported as truncation).
    let mut fetcher = MemoryFetcher::new();
    fetcher.add(&url, b"ab".to_vec());
    let err = cache
        .ensure_object_by_hash(&fetcher, &object, &policy, &no_sleep())
        .unwrap_err();
    assert!(
        matches!(
            err,
            PipelineError::SizeMismatch {
                expected: 3,
                actual: 2,
                ..
            }
        ),
        "{err}"
    );
    assert!(!final_path.exists());

    // No temp files left behind in the object directory (atomicity).
    let dir = final_path.parent().unwrap();
    if dir.exists() {
        let leftovers: Vec<_> = fs::read_dir(dir).unwrap().collect();
        assert!(leftovers.is_empty(), "temp leftovers: {leftovers:?}");
    }
    fs::remove_dir_all(&root).ok();
}

#[test]
fn corrupt_cache_entry_quarantined_and_refetched() {
    let (root, cache) = temp_cache("corrupt");
    let object = AssetObject {
        hash: ABC_HASH.to_string(),
        size: 3,
    };
    let path = cache.object_path(ABC_HASH).unwrap();
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, b"xyz").unwrap(); // right size, wrong hash
    assert_eq!(
        AssetCache::check_file(&path, ABC_HASH, 3),
        CacheState::Corrupt
    );

    let mut fetcher = MemoryFetcher::new();
    fetcher.add(&object_url(ABC_HASH).unwrap(), ABC.to_vec());
    cache
        .ensure_object_by_hash(&fetcher, &object, &RetryPolicy::default(), &no_sleep())
        .unwrap();
    assert_eq!(fs::read(&path).unwrap(), ABC);
    assert_eq!(fetcher.call_count(), 1, "corrupt entry must be refetched");
    // Corrupt bytes preserved aside, never used.
    let quarantined = path.with_file_name(format!("{ABC_HASH}.corrupt"));
    assert_eq!(fs::read(&quarantined).unwrap(), b"xyz");
    fs::remove_dir_all(&root).ok();
}

#[test]
fn retries_only_transient_with_backoff() {
    let (root, cache) = temp_cache("retry");
    let object = AssetObject {
        hash: ABC_HASH.to_string(),
        size: 3,
    };
    let mut fetcher = MemoryFetcher::new();
    fetcher.add(&object_url(ABC_HASH).unwrap(), ABC.to_vec());
    fetcher.fail_next(FetchError::Transient("reset".into()));
    fetcher.fail_next(FetchError::Http {
        status: 503,
        url: object_url(ABC_HASH).unwrap(),
    });
    let sleeps = RefCell::new(Vec::new());
    let policy = RetryPolicy {
        max_attempts: 3,
        initial_backoff: Duration::from_millis(100),
        max_backoff: Duration::from_secs(1),
    };
    cache
        .ensure_object_by_hash(&fetcher, &object, &policy, &|d| sleeps.borrow_mut().push(d))
        .unwrap();
    assert_eq!(fetcher.call_count(), 3);
    assert_eq!(
        *sleeps.borrow(),
        vec![Duration::from_millis(100), Duration::from_millis(200)]
    );

    // Permanent failure (404): no retry, error reports 1 attempt.
    let (root2, cache2) = temp_cache("retry404");
    let empty = MemoryFetcher::new();
    let err = cache2
        .ensure_object_by_hash(&empty, &object, &policy, &no_sleep())
        .unwrap_err();
    assert!(
        matches!(
            err,
            PipelineError::Fetch {
                attempts: 1,
                error: FetchError::Http { status: 404, .. },
                ..
            }
        ),
        "{err}"
    );

    // Transient forever: stops at max_attempts, nothing cached.
    let (root3, cache3) = temp_cache("retryexhaust");
    let fetcher3 = MemoryFetcher::new();
    for _ in 0..10 {
        fetcher3.fail_next(FetchError::Transient("down".into()));
    }
    let err = cache3
        .ensure_object_by_hash(&fetcher3, &object, &policy, &no_sleep())
        .unwrap_err();
    assert!(
        matches!(err, PipelineError::Fetch { attempts: 3, .. }),
        "{err}"
    );
    assert_eq!(fetcher3.call_count(), 3);
    assert!(!cache3.object_path(ABC_HASH).unwrap().exists());
    fs::remove_dir_all(&root).ok();
    fs::remove_dir_all(&root2).ok();
    fs::remove_dir_all(&root3).ok();
}

#[test]
fn missing_object_and_unknown_logical_path_reported() {
    let (root, cache) = temp_cache("missing");
    let index = AssetIndex::parse(&index_fixture()).unwrap();
    // Nothing downloaded: every logical path reported missing.
    assert_eq!(cache.missing_objects(&index).len(), 4);
    // Unknown logical path: Missing error, no fetch attempted.
    let fetcher = MemoryFetcher::new();
    let err = cache
        .ensure_object(
            &fetcher,
            &index,
            "test/unknown.txt",
            &RetryPolicy::default(),
            &no_sleep(),
        )
        .unwrap_err();
    assert!(
        matches!(err, PipelineError::Missing { ref logical_path } if logical_path == "test/unknown.txt"),
        "{err}"
    );
    assert_eq!(fetcher.call_count(), 0);
    fs::remove_dir_all(&root).ok();
}

#[test]
fn storage_limit_blocks_before_fetching() {
    let (root, cache) = temp_cache("quota");
    let cache = cache.with_max_bytes(2); // object needs 3
    let object = AssetObject {
        hash: ABC_HASH.to_string(),
        size: 3,
    };
    let mut fetcher = MemoryFetcher::new();
    fetcher.add(&object_url(ABC_HASH).unwrap(), ABC.to_vec());
    let err = cache
        .ensure_object_by_hash(&fetcher, &object, &RetryPolicy::default(), &no_sleep())
        .unwrap_err();
    assert!(
        matches!(
            err,
            PipelineError::StorageLimit {
                limit: 2,
                needed: 3,
                ..
            }
        ),
        "{err}"
    );
    assert_eq!(fetcher.call_count(), 0);
    fs::remove_dir_all(&root).ok();
}

#[test]
fn invalid_index_id_cannot_escape_cache() {
    let (root, cache) = temp_cache("badid");
    for bad in ["../36", "a/b", "", ".hidden", "36;rm"] {
        assert!(matches!(
            cache.index_path(bad),
            Err(PipelineError::InvalidIndexId { .. })
        ));
    }
    assert!(cache.index_path("36").is_ok());
    fs::remove_dir_all(&root).ok();
}

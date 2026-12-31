# Assets and Data — McRust

Verified in A from official Mojang 26.4.1 version metadata: asset index
id `36`, index SHA-1 `0ce67b61b37acccf33b9851b92095c2b8343f9a9`, index size
626,816 bytes, total asset size 485,393,412 bytes; client JAR download
size/SHA-1 match the supplied file exactly. The JAR itself bundles
11,995 `assets/` and 10,852 `data/` entries (inventoried in
JAR_ENTRY_INVENTORY.md) — identifiers/paths only are recorded in docs;
proprietary content is never extracted into the source tree or zips.

## B4 pipeline skeleton (2026-12-30, master prompt §16 / Phase 4)

Implemented in `src/platform/` (outside the class mirror, no game
rules, zero external crates):

- `assets.rs` — version manifest / version metadata / asset index
  parsing (downloads.client, assetIndex id/sha1/size/totalSize/url,
  mainClass; objects path → {hash,size}, virtual/map_to_resources
  flags preserved), logical-path validation (no absolute/`..`/empty
  components), `Fetcher` trait + in-memory `MemoryFetcher`,
  `RetryPolicy` (bounded attempts, doubling capped backoff, transient
  failures only: network errors + HTTP 408/429/5xx), and the
  content-addressed `AssetCache`:
  `indexes/<id>.json`, `objects/<first-2-hex>/<full-hash>`.
  Size + SHA-1 are verified before any bytes are accepted; writes are
  atomic (temp file in the destination directory, fsync, rename);
  cache entries are revalidated before reuse and corrupt entries are
  quarantined (`<name>.corrupt`) and refetched; an optional byte
  quota fails before fetching. Missing/corrupt/failed assets are
  reported errors (`PipelineError::Missing`, hash/size mismatch,
  fetch failure with attempt count) — never pretended present.
- `json.rs` — own strict JSON parser (RFC 8259, escapes incl.
  surrogate pairs, depth cap, exact-integer `as_u64`).
- `sha1.rs` — own SHA-1 (FIPS 180-1 vectors in tests). SHA-1 is used
  because that is what Mojang publishes, as a mismatch check against
  the publisher's hash.
- `tools/fetch_assets.py` — host fetcher (Python urllib only). This is
  the pipeline functioning against official Mojang endpoints, not web
  scraping: the only hard-coded URL is the browser-verified manifest
  `https://piston-meta.mojang.com/mc/game/version_manifest_v2.json`;
  every other URL comes verbatim from official metadata, hosts are
  allowlisted to `*.mojang.com` / `*.minecraft.net` over HTTPS
  (redirects included), and the same verify/atomic/quarantine/retry
  rules apply. Object URLs follow the browser-verified official
  format `https://resources.download.minecraft.net/<first2>/<hash>`.
  Default run fetches manifest + metadata + index only; asset objects
  need an explicit `--objects` / `--object <logical-path>`.
  Cache lives outside the source tree (`~/.cache/mcrust/assets`).

Dependency decision (evidence in DECISIONS.md B4): no HTTP client in
the Rust library yet. ureq 3.6.1 does not resolve offline
(`cookie_store` not cached); ureq 2.12.1 + rustls builds offline for
host and aarch64-android but pulls ~55 crates and a ~2.1 MB stripped
probe `.so` against a 340 KB APK, and there is no on-device caller
yet. On-device fetching, Android cache paths (16.7) and the
`INTERNET` permission (16.8) land together in Milestone C when the
download is actually wired to the Activity — adding the permission
before any APK code can use the network would be pre-claiming.

## Live verification (2026-12-30) and audit discrepancy

`python3 tools/fetch_assets.py --version 26.4.1` (metadata + index
only, no asset objects) succeeded against the live official endpoints
after transient truncated-body retries on this network path
(`IncompleteRead` is treated as transient):

- Manifest entry for 26.4.1 → metadata URL on piston-meta; metadata
  SHA-1 matches the manifest entry.
- `mainClass` `net.minecraft.client.main.Main`; client SHA-1
  `c51ee711a01fe08367403248f57ab6be85b372ac`, size 42,629,497 — both
  match the audit and the supplied JAR.
- **Discrepancy, recorded not hidden:** live metadata now gives asset
  index 36 SHA-1 `da4a23ffdc2e9251e3c2f374ea9ed7b8029a4f6c` and
  totalSize 485,408,223, where the Milestone A audit recorded
  `0ce67b61b37acccf33b9851b92095c2b8343f9a9` / 485,393,412 (index size
  626,816 unchanged). The manifest→metadata hash chain verifies, so
  Mojang appears to have updated index 36 in place since the audit
  snapshot (or the audit values were wrong — either way the live
  official metadata is the source of truth and the pipeline verifies
  against it; `tools/fetch_assets.py` prints the discrepancy as a
  warning, `--strict-audit` makes it a failure). The audited constants
  in `assets.rs` keep the `AUDITED_` prefix for exactly this reason.
- Downloaded index verified (size + SHA-1 vs live metadata) and cached
  at `~/.cache/mcrust/assets/indexes/36.json` (outside source);
  second run was a verified cache hit. Index contents: 5,404 logical
  paths, 5,404 unique objects, unique total 485,408,223 bytes
  (= totalSize), no virtual/map_to_resources flags. The Rust
  `AssetIndex::parse` was also run against this real cached index
  (temporary test, removed after): same counts/totals.
- No asset objects were downloaded in B4; the 485 MB object set is
  fetched only on explicit request / in Milestone C. Nothing
  proprietary is bundled in the APK, source tree, or zips.

## Remaining (Phase 4)

4.1 identifiers/lookup semantics, 4.5 resource-pack abstraction above
the logical-path mapping, 4.6 resource loading, 4.7 reload lifecycle,
4.10 end-to-end resource loading: Milestone C. Streaming/resume and
cancellation (4.8), Android storage paths + on-device download (4.9/
16.7/16.8): Milestone C with the INTERNET permission.

## C5 update (2026-12-30)

Block textures/models/blockstates are NOT in asset index 36
(verified tools/evidence_c5.py); they ship in the client JAR.
On-device flow: manifest -> metadata -> downloads.client JAR,
SHA-1/size verified (Java), re-verified + starter-scope extraction
(Rust, atomic temp-tree rename, marker file). Live host check
2026-12-30: manifest/metadata chain OK, client SHA-1/size match
audit; index-36 drift warning unchanged. Device fetch unverified.

## G6 update (2026-12-31)

Download screen event flow: Java reports manifest/
metadata/JAR/panorama events with real sizes and byte
counts to Rust (JNI); Rust logs extraction file count.
Verified: menu_background, dirt and ascii font are
client-JAR entries absent from asset index 36, so the
bootstrap background/font before first extraction are
procedural fallback (own pixels), switching to OG
textures/font once extracted or on cached relaunch.
Partial JAR downloads resume via HTTP Range when the
server answers 206; SHA-1 verification still gates
acceptance and discards corrupt partials.

## G12 sounds update (2026-12-31)

sounds.json and .ogg files are asset-index objects,
not client-JAR entries. First launch downloads
minecraft/sounds.json (656,035 bytes, SHA-1 verified)
plus the 60 wired SFX events' 150 unique .ogg files
(4,077,526 bytes) from the official asset host,
each size/SHA-1 verified into
mcrust-cache/sounds/ with real download-screen
counts/progress. The asset index is cached for
music: menu/game/creative 42 tracks
(133,539,628 bytes) download on demand when
selected, same verification. Nothing proprietary
is embedded in APK/source zip. Sound download
failure is non-fatal silent fallback + retry.
Audio/device unverified.

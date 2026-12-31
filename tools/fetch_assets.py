#!/usr/bin/env python3
"""McRust B4 host asset fetcher — official Mojang endpoints only.

This is the asset pipeline functioning against Mojang's official
endpoints (master prompt §16), not web scraping: every URL is either
the browser-verified version manifest below or taken verbatim from
official metadata fetched through it, and every download is verified
against the SHA-1 + size that metadata publishes before it is
accepted into the content-addressed cache. Hosts are allowlisted to
Mojang/Minecraft domains over HTTPS; anything else is refused.

Default run fetches ONLY the version manifest, the exact version
metadata, and the asset index (no asset objects), verifies them
against each other and against the Milestone A audit constants for
26.4.1, and caches them outside the source tree. Asset objects
(485,393,412 bytes total for index 36) are downloaded only with an
explicit --objects / --object request.

Cache layout matches src/platform/assets.rs:
    <cache>/indexes/<id>.json
    <cache>/objects/<first-2-hex-of-hash>/<full-hash>
Writes are atomic (temp file in the destination directory + rename);
corrupt cache entries are quarantined (<name>.corrupt) and refetched;
transient failures retry with backoff. A failure is reported and the
exit code is non-zero — a missing asset is never pretended present.

Usage:
    python3 tools/fetch_assets.py [--version 26.4.1]
                                  [--cache-dir ~/.cache/mcrust/assets]
                                  [--objects | --object <logical-path> ...]
"""
import argparse
import http.client
import hashlib
import json
import os
import sys
import time
import urllib.error
import urllib.parse
import urllib.request

# Browser-verified 2026-12-30 (see ASSETS_AND_DATA.md). The audit
# already fetched 26.4.1 metadata from Mojang piston-meta.
VERSION_MANIFEST_URL = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json"
OBJECTS_BASE_URL = "https://resources.download.minecraft.net"
ALLOWED_HOST_SUFFIXES = (".mojang.com", ".minecraft.net")

# Milestone A audit constants (AUDIT_REPORT.md section 0.1), checked
# when the requested version is the audited one.
AUDITED = {
    "26.4.1": {
        "client_sha1": "c51ee711a01fe08367403248f57ab6be85b372ac",
        "client_size": 42629497,
        "asset_index_id": "36",
        "asset_index_sha1": "0ce67b61b37acccf33b9851b92095c2b8343f9a9",
        "asset_index_size": 626816,
        "assets_total_size": 485393412,
        "main_class": "net.minecraft.client.main.Main",
    }
}

USER_AGENT = "McRust-B4-asset-pipeline/0.1.0"


class PipelineError(Exception):
    pass


def check_official_url(url):
    parsed = urllib.parse.urlparse(url)
    host = parsed.hostname or ""
    if parsed.scheme != "https" or not any(
        host == suffix[1:] or host.endswith(suffix)
        for suffix in ALLOWED_HOST_SUFFIXES
    ):
        raise PipelineError(f"refusing non-official URL: {url}")
    return url


def fetch(url, attempts=5, timeout=60):
    """Fetch one official URL, retrying transient failures only."""
    check_official_url(url)
    backoff = 0.5
    for attempt in range(1, attempts + 1):
        try:
            request = urllib.request.Request(url, headers={"User-Agent": USER_AGENT, "Accept-Encoding": "identity"})
            with urllib.request.urlopen(request, timeout=timeout) as response:
                check_official_url(response.geturl())  # redirects stay official
                return response.read()
        except urllib.error.HTTPError as error:
            transient = error.code in (408, 429) or 500 <= error.code < 600
            if not transient or attempt == attempts:
                raise PipelineError(
                    f"HTTP {error.code} for {url} after {attempt} attempt(s)"
                ) from error
        except (urllib.error.URLError, TimeoutError, ConnectionError,
                http.client.IncompleteRead) as error:
            if attempt == attempts:
                raise PipelineError(
                    f"fetching {url} failed after {attempt} attempt(s): {error}"
                ) from error
        time.sleep(backoff)
        backoff = min(backoff * 2, 8.0)
    raise AssertionError("unreachable")


def verify(data, expected_sha1, expected_size, what):
    if len(data) != expected_size:
        raise PipelineError(
            f"{what}: size mismatch, expected {expected_size} bytes, got {len(data)}"
        )
    actual = hashlib.sha1(data).hexdigest()
    if actual != expected_sha1.lower():
        raise PipelineError(
            f"{what}: SHA-1 mismatch, expected {expected_sha1.lower()}, got {actual}"
        )


def check_cached(path, expected_sha1, expected_size):
    """'valid' | 'absent' | 'corrupt' for one cache file."""
    if not os.path.isfile(path):
        return "absent"
    if os.path.getsize(path) != expected_size:
        return "corrupt"
    digest = hashlib.sha1()
    with open(path, "rb") as handle:
        for chunk in iter(lambda: handle.read(65536), b""):
            digest.update(chunk)
    return "valid" if digest.hexdigest() == expected_sha1.lower() else "corrupt"


def quarantine(path):
    for suffix in range(100):
        candidate = path + ".corrupt" + ("" if suffix == 0 else f".{suffix}")
        if not os.path.exists(candidate):
            os.rename(path, candidate)
            return candidate
    os.remove(path)
    return None


def write_atomic(path, data):
    directory = os.path.dirname(path)
    os.makedirs(directory, exist_ok=True)
    temp = os.path.join(directory, f".tmp-{os.getpid()}-{os.path.basename(path)}")
    try:
        with open(temp, "wb") as handle:
            handle.write(data)
            handle.flush()
            os.fsync(handle.fileno())
        os.rename(temp, path)
    except BaseException:
        if os.path.exists(temp):
            os.remove(temp)
        raise


def ensure_file(cache_path, url, expected_sha1, expected_size, what):
    """Return 'cache-hit' or 'downloaded'; raise PipelineError on failure."""
    state = check_cached(cache_path, expected_sha1, expected_size)
    if state == "valid":
        return "cache-hit"
    if state == "corrupt":
        quarantined = quarantine(cache_path)
        print(f"  corrupt cache entry quarantined: {quarantined}")
    data = fetch(url)
    verify(data, expected_sha1, expected_size, what)
    write_atomic(cache_path, data)
    return "downloaded"


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--version", default="26.4.1")
    parser.add_argument(
        "--cache-dir",
        default=os.path.expanduser("~/.cache/mcrust/assets"),
        help="outside the source tree (default ~/.cache/mcrust/assets)",
    )
    parser.add_argument(
        "--strict-audit",
        action="store_true",
        help="fail if live metadata differs from AUDIT_REPORT.md constants",
    )
    parser.add_argument(
        "--objects",
        action="store_true",
        help="download ALL asset objects (485 MB for index 36)",
    )
    parser.add_argument(
        "--object",
        action="append",
        default=[],
        metavar="LOGICAL_PATH",
        help="download one logical asset path (repeatable)",
    )
    args = parser.parse_args()
    cache = os.path.abspath(os.path.expanduser(args.cache_dir))

    print(f"manifest: {VERSION_MANIFEST_URL}")
    manifest = json.loads(fetch(VERSION_MANIFEST_URL).decode("utf-8"))
    entries = [v for v in manifest.get("versions", []) if v.get("id") == args.version]
    if not entries:
        raise PipelineError(f"version {args.version} not present in the official manifest")
    entry = entries[0]
    print(f"version {args.version}: metadata {entry['url']}")

    metadata_bytes = fetch(entry["url"])
    if entry.get("sha1"):
        verify(metadata_bytes, entry["sha1"], len(metadata_bytes), "version metadata")
        print("  metadata SHA-1 matches manifest entry")
    metadata = json.loads(metadata_bytes.decode("utf-8"))
    if metadata.get("id") != args.version:
        raise PipelineError(
            f"metadata id {metadata.get('id')!r} != requested {args.version!r}"
        )

    client = metadata["downloads"]["client"]
    index_ref = metadata["assetIndex"]
    print(f"  mainClass: {metadata.get('mainClass')}")
    print(f"  client: sha1 {client['sha1']} size {client['size']}")
    print(
        f"  assetIndex: id {index_ref['id']} sha1 {index_ref['sha1']} "
        f"size {index_ref['size']} totalSize {index_ref['totalSize']}"
    )

    audited = AUDITED.get(args.version)
    if audited:
        checks = [
            ("client sha1", client["sha1"], audited["client_sha1"]),
            ("client size", client["size"], audited["client_size"]),
            ("asset index id", index_ref["id"], audited["asset_index_id"]),
            ("asset index sha1", index_ref["sha1"], audited["asset_index_sha1"]),
            ("asset index size", index_ref["size"], audited["asset_index_size"]),
            ("assets totalSize", index_ref["totalSize"], audited["assets_total_size"]),
            ("mainClass", metadata.get("mainClass"), audited["main_class"]),
        ]
        mismatches = [
            (label, actual, expected)
            for label, actual, expected in checks
            if actual != expected
        ]
        if mismatches:
            # Official metadata is the live source of truth and the
            # manifest->metadata hash chain already verified; an audit
            # mismatch means Mojang changed published metadata since
            # the audit snapshot (or the audit was wrong). Report it
            # loudly, never hide it, and keep verifying against the
            # live metadata. --strict-audit turns this into a failure.
            for label, actual, expected in mismatches:
                print(
                    f"  WARNING audit discrepancy: {label}: live metadata "
                    f"{actual!r} != AUDIT_REPORT.md {expected!r}"
                )
            if args.strict_audit:
                raise PipelineError("audit discrepancy under --strict-audit")
        else:
            print("  all values match AUDIT_REPORT.md section 0.1 audit constants")

    index_path = os.path.join(cache, "indexes", f"{index_ref['id']}.json")
    result = ensure_file(
        index_path,
        index_ref["url"],
        index_ref["sha1"],
        index_ref["size"],
        f"asset index {index_ref['id']}",
    )
    print(f"asset index {index_ref['id']}: {result}, verified -> {index_path}")

    with open(index_path, encoding="utf-8") as handle:
        index = json.load(handle)
    objects = index["objects"]
    unique = {obj["hash"]: obj["size"] for obj in objects.values()}
    print(
        f"  index objects: {len(objects)} logical paths, "
        f"{len(unique)} unique objects, unique total {sum(unique.values())} bytes, "
        f"virtual={index.get('virtual', False)}, "
        f"map_to_resources={index.get('map_to_resources', False)}"
    )

    wanted = {}
    if args.objects:
        wanted = {obj["hash"]: obj["size"] for obj in objects.values()}
    for logical in args.object:
        if logical not in objects:
            raise PipelineError(f"asset missing: {logical} is not in the asset index")
        obj = objects[logical]
        wanted[obj["hash"]] = obj["size"]
    if wanted:
        print(f"downloading {len(wanted)} object(s), {sum(wanted.values())} bytes")
        for number, (hash_, size) in enumerate(sorted(wanted.items()), 1):
            path = os.path.join(cache, "objects", hash_[:2], hash_)
            result = ensure_file(
                path,
                f"{OBJECTS_BASE_URL}/{hash_[:2]}/{hash_}",
                hash_,
                size,
                f"asset object {hash_}",
            )
            print(f"  [{number}/{len(wanted)}] {hash_} {result}")
    else:
        print("no asset objects requested (metadata + index only)")
    print("OK")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except PipelineError as error:
        print(f"ERROR: {error}", file=sys.stderr)
        sys.exit(1)

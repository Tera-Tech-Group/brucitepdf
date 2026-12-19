#!/usr/bin/env python3
"""Delete Actions cache entries a newer entry of the same Rust cache family replaced.

Lists caches for one git ref. A family is a key whose name contains "cargo" or "rust",
with trailing hexadecimal segments removed. When a family has a newer entry and an older
one has not been used since that newer entry was created, the older entry is deleted.
Other caches (apt packages, tool downloads) stay.
"""

from __future__ import annotations

import json
import os
import re
import sys
import urllib.error
import urllib.parse
import urllib.request

HEX_SEGMENT = re.compile(r"[0-9a-fA-F]{8,}")
API = "https://api.github.com"


def fail(message: str) -> None:
    print(f"::warning::{message}", file=sys.stderr)
    raise SystemExit(1)


def request(method: str, url: str, token: str) -> tuple[int, dict | list | None]:
    req = urllib.request.Request(
        url,
        method=method,
        headers={
            "Accept": "application/vnd.github+json",
            "Authorization": f"Bearer {token}",
            "X-GitHub-Api-Version": "2022-11-28",
            "User-Agent": "brucitepdf-cache-prune",
        },
    )
    try:
        with urllib.request.urlopen(req, timeout=60) as response:
            body = response.read()
            status = response.status
    except urllib.error.HTTPError as error:
        detail = error.read().decode("utf-8", "replace")
        if method == "DELETE" and error.code == 404:
            return error.code, None
        fail(f"GitHub API {method} {url} returned {error.code}: {detail[:300]}")
    except urllib.error.URLError as error:
        fail(f"GitHub API {method} {url} failed: {error.reason}")
    if not body:
        return status, None
    return status, json.loads(body)


def family(key: str) -> str | None:
    lowered = key.lower()
    if "cargo" not in lowered and "rust" not in lowered:
        return None
    parts = key.split("-")
    while parts and HEX_SEGMENT.fullmatch(parts[-1]):
        parts.pop()
    if len(parts) < 2:
        return None
    return "-".join(parts)


def list_caches(repo: str, ref: str, token: str) -> list[dict]:
    caches: list[dict] = []
    page = 1
    while True:
        query = urllib.parse.urlencode({"ref": ref, "per_page": 100, "page": page})
        _status, payload = request("GET", f"{API}/repos/{repo}/actions/caches?{query}", token)
        if not isinstance(payload, dict):
            fail("cache list response was not an object")
        batch = payload.get("actions_caches") or []
        if not isinstance(batch, list):
            fail("cache list was not an array")
        caches.extend(item for item in batch if isinstance(item, dict))
        if len(batch) < 100:
            return caches
        page += 1


def main() -> None:
    token = os.environ.get("GH_TOKEN") or os.environ.get("GITHUB_TOKEN")
    repo = os.environ.get("GITHUB_REPOSITORY")
    ref = os.environ.get("PRUNE_REF") or "refs/heads/main"
    if not token or not repo:
        fail("GH_TOKEN and GITHUB_REPOSITORY are required")
    caches = list_caches(repo, ref, token)
    groups: dict[str, list[dict]] = {}
    for cache in caches:
        key = cache.get("key")
        if not isinstance(key, str):
            continue
        name = family(key)
        if name is None:
            continue
        groups.setdefault(name, []).append(cache)

    deleted = 0
    for name, entries in sorted(groups.items()):
        entries.sort(key=lambda item: (str(item.get("created_at") or ""), int(item.get("id") or 0)))
        keeper = entries[-1]
        created = str(keeper.get("created_at") or "")
        for old in entries[:-1]:
            accessed = str(old.get("last_accessed_at") or old.get("created_at") or "")
            if created and accessed > created:
                print(f"keep {old.get('key')} (used after {keeper.get('key')} was created)")
                continue
            cache_id = old.get("id")
            key = old.get("key")
            print(f"delete {key} (replaced by {keeper.get('key')})")
            request("DELETE", f"{API}/repos/{repo}/actions/caches/{cache_id}", token)
            deleted += 1
    print(f"pruned {deleted} cache entries on {ref}")


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""Fail unless this workspace's git dependencies come from github.com/storytold.

Cargo.lock must exist. Every git source must use https://github.com/storytold/.
Cargo config must not replace, patch, or override a source. Lockfile freshness is
left to the build jobs, which pass --locked.
"""

from __future__ import annotations

import sys
import tomllib
from pathlib import Path

ALLOWED_GIT_PREFIX = "git+https://github.com/storytold/"


def fail(message: str) -> None:
    print(f"::error::{message}", file=sys.stderr)
    raise SystemExit(1)


def check_config(path: Path) -> None:
    if not path.is_file():
        return
    data = tomllib.loads(path.read_text(encoding="utf-8"))
    for name in ("patch", "replace"):
        if name in data:
            fail(f"{path} contains [{name}], which overrides a Cargo source")
    sources = data.get("source")
    if not isinstance(sources, dict):
        return
    for source_name, table in sources.items():
        if isinstance(table, dict) and "replace-with" in table:
            fail(f"{path} replaces source {source_name}")


def check_lock(path: Path) -> None:
    if not path.is_file():
        fail("Cargo.lock is missing")
    data = tomllib.loads(path.read_text(encoding="utf-8"))
    packages = data.get("package")
    if not isinstance(packages, list) or not packages:
        fail("Cargo.lock has no [[package]] entries")
    git_sources = 0
    for package in packages:
        if not isinstance(package, dict):
            continue
        source = package.get("source")
        if not isinstance(source, str) or not source.startswith("git+"):
            continue
        git_sources += 1
        if not source.startswith(ALLOWED_GIT_PREFIX):
            name = package.get("name", "<unnamed>")
            fail(f"git dependency {name} is not from github.com/storytold: {source}")
    if git_sources == 0:
        fail("Cargo.lock has no git dependencies; this workspace expects storytold git crates")
    print(f"ok: {git_sources} git dependencies use {ALLOWED_GIT_PREFIX}")


def main() -> None:
    root = Path(sys.argv[1] if len(sys.argv) > 1 else ".").resolve()
    check_config(root / ".cargo" / "config.toml")
    check_config(root / ".cargo" / "config")
    check_lock(root / "Cargo.lock")


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""Resolve the release version and whether this run signs and publishes.

Writes version, date, sign, and override to GITHUB_OUTPUT. A manual run signs only on the
release branch with dry-run left off. The committed contributor snapshot must be present;
this repository does not regenerate it during the release.
"""

from __future__ import annotations

import json
import os
import sys
from datetime import datetime, timezone
from pathlib import Path


def fail(message: str) -> None:
    print(f"::error::{message}", file=sys.stderr)
    raise SystemExit(1)


def validate_version(version: str) -> None:
    core, separator, pre = version.partition("-")
    numbers = core.split(".")
    if len(numbers) != 3 or any(
        not number.isascii() or not number.isdigit() or (len(number) > 1 and number.startswith("0")) for number in numbers
    ):
        fail(f"{version!r} is not a version like 1.2.3 or 1.2.3-rc.1")
    if not separator:
        return
    idents = pre.split(".")
    if not pre or any(
        not ident or any(not char.isascii() or not (char.isalnum() or char == "-") for char in ident) for ident in idents
    ):
        fail(f"{version!r} is not a version like 1.2.3 or 1.2.3-rc.1")


def workspace_version(manifest: str) -> str:
    in_package = False
    for line in manifest.splitlines():
        stripped = line.strip()
        if stripped.startswith("["):
            in_package = stripped == "[workspace.package]"
            continue
        if in_package and stripped.startswith("version"):
            _, _, raw = stripped.partition("=")
            return raw.strip().strip('"')
    fail("could not read [workspace.package] version from Cargo.toml")
    return ""


def main() -> None:
    root = Path(__file__).resolve().parents[2]
    credits = root / "contributors" / "contributors.json"
    people = root / "contributors" / "people.toml"
    try:
        parsed = json.loads(credits.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        fail(f"contributors/contributors.json is not usable: {error}")
    records = parsed.get("contributors") if isinstance(parsed, dict) else None
    if not isinstance(records, list) or not records:
        fail("contributors/contributors.json has no contributor records")
    if not people.is_file() or not people.read_text(encoding="utf-8").strip():
        fail("contributors/people.toml is missing")

    requested = os.environ.get("INPUT_VERSION", "").strip()
    if requested:
        validate_version(requested)
        version = requested
        override = "true"
    else:
        version = workspace_version((root / "Cargo.toml").read_text(encoding="utf-8"))
        validate_version(version)
        override = "false"

    on_release = os.environ.get("GITHUB_REF") == "refs/heads/release"
    manual = os.environ.get("GITHUB_EVENT_NAME") == "workflow_dispatch"
    dry_run = os.environ.get("DRY_RUN", "").strip().lower() == "true"
    sign = "true" if on_release and not (manual and dry_run) else "false"
    today = datetime.now(timezone.utc).strftime("%Y-%m-%d")

    output = Path(os.environ["GITHUB_OUTPUT"])
    with output.open("a", encoding="utf-8") as handle:
        handle.write(f"version={version}\n")
        handle.write(f"date={today}\n")
        handle.write(f"sign={sign}\n")
        handle.write(f"override={override}\n")
    print(f"version {version}; override {override}; sign {sign}; date {today}")


if __name__ == "__main__":
    main()

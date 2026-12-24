#!/usr/bin/env python3
"""Check that user-facing install snippets match the workspace version."""
from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

DEPENDENCY_FILES = [
    "README.md",
    "README.ru.md",
    "website/src/content/docs/docs/how-to/embed-in-rust.md",
    "website/src/content/docs/ru/docs/how-to/embed-in-rust.md",
]

ARCHIVE_FILES = [
    "README.md",
    "README.ru.md",
    "cpp/README.md",
    "website/src/content/docs/docs/how-to/embed-via-c-abi.md",
    "website/src/content/docs/ru/docs/how-to/embed-via-c-abi.md",
    "website/src/content/docs/docs/how-to/embed-in-cpp.md",
    "website/src/content/docs/ru/docs/how-to/embed-in-cpp.md",
]

CARGO_DEP_RE = re.compile(r'mathwright\s*=\s*\{\s*version\s*=\s*"([^"]+)"')
ARCHIVE_RE = re.compile(r"mathwright-(\d+\.\d+\.\d+)-linux-(x64|arm64)")


def workspace_version() -> str:
    text = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    match = re.search(r'(?ms)^\[workspace\.package\].*?^version = "([^"]+)"', text)
    if not match:
        raise SystemExit("cannot read workspace version from Cargo.toml")
    return match.group(1)


def main() -> int:
    version = workspace_version()
    major_minor = ".".join(version.split(".")[:2])
    failures: list[str] = []
    dependency_matches = 0
    archive_matches = 0

    for relative in DEPENDENCY_FILES:
        path = ROOT / relative
        if not path.is_file():
            failures.append(f"missing file: {relative}")
            continue
        text = path.read_text(encoding="utf-8")
        matches = CARGO_DEP_RE.findall(text)
        if not matches:
            failures.append(f"{relative}: missing mathwright dependency snippet")
        for found in matches:
            dependency_matches += 1
            if found != major_minor:
                failures.append(f"{relative}: dependency version {found}, expected {major_minor}")

    for relative in ARCHIVE_FILES:
        path = ROOT / relative
        if not path.is_file():
            failures.append(f"missing file: {relative}")
            continue
        text = path.read_text(encoding="utf-8")
        for found, platform in ARCHIVE_RE.findall(text):
            archive_matches += 1
            if found != version:
                failures.append(
                    f"{relative}: archive example {platform} version {found}, expected {version}"
                )

    if failures:
        for failure in failures:
            print(f"docs versions: {failure}", file=sys.stderr)
        return 1

    print(
        f"docs versions ok: dependency {major_minor}, "
        f"archives {version} ({dependency_matches} snippets, {archive_matches} archives)"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())

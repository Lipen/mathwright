#!/usr/bin/env python3
"""Verify every local link in website/public/llms.txt exists in website/dist."""
from __future__ import annotations

import os
import re
import sys
from pathlib import Path
from urllib.parse import urlparse

ROOT = Path(__file__).resolve().parents[1]
LLMS = ROOT / "website" / "public" / "llms.txt"
DIST = ROOT / "website" / "dist"
URL_RE = re.compile(r"https?://[^\s)]+")


def normalize_base(value: str) -> str:
    trimmed = value.strip()
    if not trimmed:
        return "/mathwright/"
    with_slash = trimmed if trimmed.startswith("/") else f"/{trimmed}"
    return with_slash if with_slash.endswith("/") else f"{with_slash}/"


def main() -> int:
    base = normalize_base(os.environ.get("SITE_BASE", "/mathwright/"))
    if not LLMS.is_file():
        print("llms: website/public/llms.txt is missing", file=sys.stderr)
        return 1
    text = LLMS.read_text(encoding="utf-8")
    urls = URL_RE.findall(text)
    if not urls:
        print("llms: no URLs found", file=sys.stderr)
        return 1
    missing: list[str] = []
    checked = 0
    for url in urls:
        path = urlparse(url).path
        if not path.startswith(base):
            continue
        checked += 1
        relative = path[len(base):]
        target = DIST / relative
        if target.is_dir():
            target = target / "index.html"
        elif relative.endswith("/") or target.suffix == "":
            target = target / "index.html"
        if not target.is_file():
            missing.append(url)
    if missing:
        for url in missing:
            print(f"llms: missing target for {url}", file=sys.stderr)
        return 1
    print(f"llms: ok ({checked} local links)")
    return 0


if __name__ == "__main__":
    sys.exit(main())

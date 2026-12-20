#!/usr/bin/env python3
"""Check internal links, assets, fragments and README publication URLs.

Usage:
    python3 tools/check_site_links.py website/dist

The base path is read from the `SITE_BASE` environment variable or from
`website/astro.config.mjs`, falling back to `/mathwright/`.
External URLs, mailto/tel/data/javascript links are ignored, except for
README links that point at the published Mathwright site.
"""

from __future__ import annotations

import html
import json
import os
import re
import sys
from pathlib import Path
from urllib.parse import unquote, urlsplit

LINK_ATTRS = ('href="', "href='", 'src="', "src='")
IGNORED_SCHEMES = {"mailto", "tel", "data", "javascript"}


def links(markup: str):
    for attr in LINK_ATTRS:
        quote = attr[-1]
        for chunk in markup.split(attr)[1:]:
            yield chunk.split(quote, 1)[0]


def normalize_base(value: str) -> str:
    value = value.strip()
    if not value:
        return "/"
    return value if value.startswith("/") else "/" + value


def configured_base(root: Path) -> str:
    env = os.environ.get("SITE_BASE")
    if env:
        return normalize_base(env)
    candidates = [
        root.parent / "astro.config.mjs",
        root.parent / "astro.config.ts",
        Path("website/astro.config.mjs"),
    ]
    for candidate in candidates:
        if not candidate.is_file():
            continue
        text = candidate.read_text(encoding="utf-8")
        match = re.search(r"SITE_BASE\s*\?\?\s*[\"']([^\"']+)[\"']", text)
        if match:
            return normalize_base(match.group(1))
    return "/mathwright/"


def page_ids(markup: str) -> set[str]:
    return {html.unescape(value) for value in re.findall(r'\bid\s*=\s*["\']([^"\']+)["\']', markup)}


def resolve_target(root: Path, page: Path, path: str, base: str) -> Path | None:
    if path.startswith("/"):
        if base != "/" and path == base.rstrip("/"):
            relative = ""
        elif base != "/" and path.startswith(base):
            relative = path[len(base):]
        elif base == "/":
            relative = path.lstrip("/")
        else:
            return None
        return (root / relative).resolve()
    return (page.parent / path).resolve()


def check_page(root: Path, page: Path, base: str, id_cache: dict[Path, set[str]]) -> list[str]:
    problems: list[str] = []
    markup = page.read_text(encoding="utf-8")
    ids = id_cache.setdefault(page, page_ids(markup))
    for raw_target in links(markup):
        target = html.unescape(raw_target.strip())
        if not target:
            continue
        parts = urlsplit(target)
        if parts.scheme in IGNORED_SCHEMES or parts.scheme or parts.netloc:
            continue
        path = unquote(parts.path)
        fragment = unquote(parts.fragment)
        if not path:
            if fragment and fragment not in ids:
                problems.append(f"{page.relative_to(root)}: missing anchor {target}")
            continue
        resolved = resolve_target(root, page, path, base)
        if resolved is None:
            problems.append(f"{page.relative_to(root)}: outside base {target}")
            continue
        if resolved.is_dir():
            resolved = resolved / "index.html"
        if not resolved.exists():
            problems.append(f"{page.relative_to(root)}: missing {target}")
            continue
        if fragment and resolved.suffix == ".html" and resolved.is_file():
            target_ids = id_cache.setdefault(resolved, page_ids(resolved.read_text(encoding="utf-8")))
            if fragment not in target_ids:
                problems.append(f"{page.relative_to(root)}: missing anchor {target}")
    return problems


IGNORED_README_DIRS = {
    ".astro",
    ".dev",
    ".git",
    "dist",
    "node_modules",
    "pkg",
    "pkg-node",
    "public",
    "target",
}


def publication_readmes(repo_root: Path) -> list[Path]:
    readmes: list[Path] = []
    for readme in sorted(repo_root.rglob("README*.md")):
        relative = readme.relative_to(repo_root)
        if any(part in IGNORED_README_DIRS for part in relative.parts):
            continue
        readmes.append(readme)
    return readmes


def check_readme_publication_urls(root: Path, base: str) -> list[str]:
    site_url = os.environ.get("SITE_URL", "https://lipen.github.io").rstrip("/")
    prefix = site_url + (base if base != "/" else "/")
    repo_root = root.parent.parent if root.name == "dist" else root
    problems: list[str] = []
    for readme in publication_readmes(repo_root):
        display = readme.relative_to(repo_root)
        text = readme.read_text(encoding="utf-8")
        for url in sorted(set(re.findall(r"https?://[^\s)>\]\"']+", text))):
            if not url.startswith(prefix):
                continue
            path = unquote(urlsplit(url).path)
            relative = path[len(base):] if base != "/" and path.startswith(base) else path.lstrip("/")
            resolved = root / relative
            if resolved.is_dir():
                resolved = resolved / "index.html"
            if not resolved.exists():
                problems.append(f"{display}: missing published URL {url}")
                continue
            if resolved.suffix == ".html" and 'http-equiv="refresh"' in resolved.read_text(encoding="utf-8"):
                problems.append(f"{display}: published URL uses a legacy redirect {url}")
    return problems


def check_schema_ids(root: Path, base: str) -> list[str]:
    site_url = os.environ.get("SITE_URL", "https://lipen.github.io").rstrip("/")
    prefix = site_url + (base if base != "/" else "/")
    repo_root = root.parent.parent if root.name == "dist" else root
    schemas = repo_root / "website" / "assets" / "schemas"
    if not schemas.is_dir():
        return []
    problems: list[str] = []
    for schema in sorted(schemas.glob("*.json")):
        schema_id = json.loads(schema.read_text(encoding="utf-8")).get("$id")
        if not isinstance(schema_id, str) or not schema_id.startswith(prefix):
            continue
        path = unquote(urlsplit(schema_id).path)
        relative = path[len(base):] if base != "/" and path.startswith(base) else path.lstrip("/")
        if not (root / relative).is_file():
            problems.append(f"schema {schema.name}: $id is not served {schema_id}")
    return problems


def collect_pages(argv: list[str]) -> tuple[Path, list[Path], list[str]]:
    targets = [Path(arg) for arg in argv]
    missing = [str(path) for path in targets if not path.exists()]
    directories = [path.resolve() for path in targets if path.is_dir()]
    files = [path.resolve() for path in targets if path.is_file()]
    root = directories[0] if len(directories) == 1 else Path("website/dist").resolve()
    pages = list(files)
    for directory in directories:
        pages += sorted(directory.rglob("*.html"))
    return root, pages, missing


def main(argv: list[str]) -> int:
    if len(argv) < 2:
        print("usage: check_site_links.py <site-dir|page.html>...", file=sys.stderr)
        return 2
    root, pages, missing = collect_pages(argv[1:])
    base = configured_base(root)
    problems = list(missing)
    problems += check_readme_publication_urls(root, base)
    problems += check_schema_ids(root, base)
    id_cache: dict[Path, set[str]] = {}
    for page in pages:
        problems += check_page(root, page, base, id_cache)
    if problems:
        print("\n".join(problems), file=sys.stderr)
        print(f"\n{len(problems)} broken link(s) in {len(pages)} page(s)", file=sys.stderr)
        return 1
    print(f"site links ok in {len(pages)} page(s), base {base}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))

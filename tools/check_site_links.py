#!/usr/bin/env python3
"""Check internal links and assets in a built documentation site.

Usage:
    uv run --no-project python tools/check_site_links.py site

The script reads `site_url` from `zensical.toml` to resolve root-relative links
that already include the GitHub Pages project base path.
External URLs, fragment-only links and data or javascript URLs are ignored.
"""

from __future__ import annotations

import sys
import tomllib
from pathlib import Path
from urllib.parse import unquote, urlsplit

LINK_ATTRS = ('href="', "href='", 'src="', "src='")
IGNORED_SCHEMES = {"mailto", "tel", "data", "javascript"}


def links(html: str):
    for attr in LINK_ATTRS:
        quote = attr[-1]
        for chunk in html.split(attr)[1:]:
            yield chunk.split(quote, 1)[0]


def is_external(target: str) -> bool:
    if target.startswith("#"):
        return True
    parts = urlsplit(target)
    return bool(parts.scheme in IGNORED_SCHEMES or parts.scheme or parts.netloc)


def base_path(root: Path) -> str:
    config = root.parent / "zensical.toml"
    if not config.is_file():
        return "/"
    data = tomllib.loads(config.read_text(encoding="utf-8"))
    site_url = str(data.get("project", {}).get("site_url", "") or "").strip()
    if not site_url:
        return "/"
    path = urlsplit(site_url).path
    if not path:
        return "/"
    return path if path.endswith("/") else path + "/"


def resolve_target(root: Path, page: Path, path: str, base: str) -> Path:
    if path.startswith("/"):
        if base != "/" and path == base.rstrip("/"):
            relative = ""
        elif base != "/" and path.startswith(base):
            relative = path[len(base):]
        else:
            relative = path.lstrip("/")
        resolved = root / relative
    else:
        resolved = page.parent / path
    return resolved


def check_page(root: Path, page: Path, base: str) -> list[str]:
    problems: list[str] = []
    for target in links(page.read_text(encoding="utf-8")):
        target = target.strip()
        if not target or is_external(target):
            continue
        path = unquote(urlsplit(target).path)
        if not path:
            continue
        resolved = resolve_target(root, page, path, base)
        if resolved.is_dir():
            resolved = resolved / "index.html"
        if not resolved.exists():
            problems.append(f"{page.relative_to(root)}: missing {target}")
    return problems


def collect_pages(argv: list[str]) -> tuple[Path, list[Path], list[str]]:
    targets = [Path(arg) for arg in argv]
    missing = [str(path) for path in targets if not path.exists()]
    directories = [path for path in targets if path.is_dir()]
    files = [path for path in targets if path.is_file()]
    root = directories[0] if len(directories) == 1 else Path("site")
    pages = list(files)
    for directory in directories:
        pages += sorted(directory.rglob("*.html"))
    return root, pages, missing


def main(argv: list[str]) -> int:
    if len(argv) < 2:
        print("usage: check_site_links.py <site-dir|page.html>...", file=sys.stderr)
        return 2
    root, pages, missing = collect_pages(argv[1:])
    base = base_path(root)
    problems = list(missing)
    for page in pages:
        problems += check_page(root, page, base)
    if problems:
        print("\n".join(problems), file=sys.stderr)
        print(f"\n{len(problems)} broken link(s) in {len(pages)} page(s)", file=sys.stderr)
        return 1
    print(f"site links ok in {len(pages)} page(s), base {base}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))

#!/usr/bin/env python3
"""Check README asset paths and rewrite them for registry publications.

Source READMEs use repository-relative media paths so local previews and GitHub work offline.
crates.io and npm read READMEs from package tarballs, so publication commands rewrite these paths to the published site URLs.
The --exec mode restores the source READMEs after the wrapped command exits.
"""

from __future__ import annotations

import html
import os
import posixpath
import re
import subprocess
import sys
from pathlib import Path
from urllib.parse import unquote, urlsplit

ROOT = Path(__file__).resolve().parent.parent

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

HTML_MEDIA_RE = re.compile(r'(?P<attr>\b(?:src|srcset))=(?P<quote>["\'])(?P<value>[^"\']*)(?P=quote)')
MD_IMAGE_RE = re.compile(r"(!\[[^\]]*\]\()(?P<url>[^)\s]+)(?P<rest>[^)]*\))")


def configured_base() -> str:
    value = os.environ.get("SITE_BASE", "")
    if not value:
        astro = ROOT / "website" / "astro.config.mjs"
        if astro.is_file():
            match = re.search(r'SITE_BASE\s*\?\?\s*["\']([^"\']+)["\']', astro.read_text(encoding="utf-8"))
            if match:
                value = match.group(1)
    value = value.strip() or "/"
    if not value.startswith("/"):
        value = "/" + value
    if not value.endswith("/"):
        value += "/"
    return value


def site_asset_prefix() -> str:
    site = os.environ.get("SITE_URL", "https://lipen.github.io").rstrip("/")
    return f"{site}{configured_base()}assets/"


def readme_paths() -> list[Path]:
    paths: list[Path] = []
    for dirpath, dirnames, filenames in os.walk(ROOT):
        dirnames[:] = sorted(name for name in dirnames if name not in IGNORED_README_DIRS)
        for name in sorted(filenames):
            if name.startswith("README") and name.endswith(".md"):
                paths.append(Path(dirpath) / name)
    return sorted(paths)


def resolve_local_asset(url: str, readme_rel: Path) -> tuple[str, str] | None:
    raw = html.unescape(url.strip())
    if not raw or raw.startswith(("#", "/", "//")):
        return None
    parts = urlsplit(raw)
    if parts.scheme or parts.netloc:
        return None
    path = unquote(parts.path)
    if not path:
        return None
    base_dir = posixpath.dirname(readme_rel.as_posix())
    resolved = posixpath.normpath(posixpath.join(base_dir, path))
    if resolved == ".." or resolved.startswith("../"):
        return None
    suffix = ""
    if parts.query:
        suffix += "?" + parts.query
    if parts.fragment:
        suffix += "#" + parts.fragment
    return resolved, suffix


def rewrite_media_url(url: str, readme_rel: Path) -> str:
    resolved = resolve_local_asset(url, readme_rel)
    if resolved is None:
        return url
    path, suffix = resolved
    if not path.startswith("website/assets/"):
        return url
    return site_asset_prefix() + path[len("website/assets/") :] + suffix


def rewrite_srcset(value: str, readme_rel: Path) -> str:
    candidates = []
    changed = False
    for candidate in value.split(","):
        stripped = candidate.strip()
        if not stripped:
            continue
        pieces = stripped.split(None, 1)
        url = pieces[0]
        rewritten = rewrite_media_url(url, readme_rel)
        if rewritten != url:
            changed = True
        candidate_out = rewritten + (f" {pieces[1]}" if len(pieces) > 1 else "")
        candidates.append(candidate_out)
    return ", ".join(candidates) if changed else value


def rewrite_text(text: str, readme_rel: Path) -> str:
    def replace_html(match: re.Match[str]) -> str:
        attr = match.group("attr")
        quote = match.group("quote")
        value = match.group("value")
        rewritten = rewrite_srcset(value, readme_rel) if attr == "srcset" else rewrite_media_url(value, readme_rel)
        if rewritten == value:
            return match.group(0)
        return f"{attr}={quote}{rewritten}{quote}"

    def replace_markdown(match: re.Match[str]) -> str:
        url = match.group("url")
        rewritten = rewrite_media_url(url, readme_rel)
        if rewritten == url:
            return match.group(0)
        return f"{match.group(1)}{rewritten}{match.group(2)}"

    text = HTML_MEDIA_RE.sub(replace_html, text)
    return MD_IMAGE_RE.sub(replace_markdown, text)


def iter_media_urls(text: str):
    for match in HTML_MEDIA_RE.finditer(text):
        attr = match.group("attr")
        value = match.group("value")
        if attr == "src":
            yield value
            continue
        for candidate in value.split(","):
            stripped = candidate.strip()
            if stripped:
                yield stripped.split(None, 1)[0]
    for match in MD_IMAGE_RE.finditer(text):
        yield match.group("url")


def check() -> int:
    prefix = site_asset_prefix()
    dist = ROOT / "website" / "dist"
    check_dist = (dist / "index.html").is_file()
    problems: list[str] = []
    link_count = 0
    for path in readme_paths():
        relative = path.relative_to(ROOT)
        text = path.read_text(encoding="utf-8")
        for url in iter_media_urls(text):
            raw = html.unescape(url.strip())
            if not raw:
                continue
            if raw.startswith(prefix):
                problems.append(f"{relative}: absolute site asset URL {raw}")
                continue
            if raw.startswith(("http://", "https://", "//", "data:", "#")):
                continue
            link_count += 1
            resolved = resolve_local_asset(url, relative)
            if resolved is None:
                problems.append(f"{relative}: relative asset escapes the repository: {url}")
                continue
            asset_path, _ = resolved
            target = ROOT / asset_path
            if not target.is_file():
                problems.append(f"{relative}: missing relative asset {url} -> {asset_path}")
                continue
            if check_dist and asset_path.startswith("website/assets/"):
                published = dist / asset_path[len("website/") :]
                if not published.is_file():
                    problems.append(f"{relative}: asset is not staged in website/dist: {asset_path}")
    if problems:
        print("\n".join(problems), file=sys.stderr)
        print(f"\n{len(problems)} README asset problem(s)", file=sys.stderr)
        return 1
    print(f"readme assets ok: {len(readme_paths())} README files, {link_count} relative media links")
    return 0


def exec_command(command: list[str]) -> int:
    originals: dict[Path, bytes] = {}
    for path in readme_paths():
        original = path.read_bytes()
        text = original.decode("utf-8")
        rewritten = rewrite_text(text, path.relative_to(ROOT))
        if rewritten != text:
            originals[path] = original
            path.write_bytes(rewritten.encode("utf-8"))
    try:
        return subprocess.run(command, check=False).returncode
    finally:
        for path, original in originals.items():
            path.write_bytes(original)


def usage() -> int:
    print("usage: publish_readmes.py --check", file=sys.stderr)
    print("       publish_readmes.py --exec [--] <command> [args...]", file=sys.stderr)
    return 2


def main(argv: list[str]) -> int:
    if not argv:
        return usage()
    if argv == ["--check"]:
        return check()
    if argv[0] == "--exec":
        command = argv[1:]
        if command[:1] == ["--"]:
            command = command[1:]
        if not command:
            return usage()
        return exec_command(command)
    return usage()


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))

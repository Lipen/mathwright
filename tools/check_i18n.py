#!/usr/bin/env python3
"""Check English and Russian documentation page parity and metadata."""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EN_ROOT = ROOT / "website/src/content/docs/docs"
RU_ROOT = ROOT / "website/src/content/docs/ru/docs"
PAGE_SUFFIXES = {".md", ".mdx"}


def pages(root: Path) -> dict[str, Path]:
    if not root.is_dir():
        return {}
    return {
        str(path.relative_to(root)): path
        for path in sorted(root.rglob("*"))
        if path.is_file() and path.suffix in PAGE_SUFFIXES
    }


def frontmatter_field(text: str, key: str) -> str | None:
    match = re.match(r"^---\n(.*?)\n---\n", text, re.S)
    if not match:
        return None
    field = re.search(rf"^{key}:\s*(.+)$", match.group(1), re.M)
    if not field:
        return None
    return field.group(1).strip().strip("\"'")


def main() -> int:
    en = pages(EN_ROOT)
    ru = pages(RU_ROOT)
    problems: list[str] = []

    for rel in sorted(set(en) - set(ru)):
        problems.append(f"missing Russian page: {rel}")
    for rel in sorted(set(ru) - set(en)):
        problems.append(f"extra Russian page without English source: {rel}")

    for label, mapping in (("English", en), ("Russian", ru)):
        for rel, path in mapping.items():
            text = path.read_text(encoding="utf-8")
            title = frontmatter_field(text, "title")
            description = frontmatter_field(text, "description")
            if not title:
                problems.append(f"{label} page has no title: {rel}")
            if not description or len(description) < 30:
                problems.append(f"{label} page has no useful description: {rel}")

    for rel, path in ru.items():
        text = path.read_text(encoding="utf-8")
        if "/mathwright/playground/" in text:
            problems.append(f"Russian page links to English Playground: {rel}")

    if problems:
        print("\n".join(problems), file=sys.stderr)
        print(f"\n{len(problems)} i18n problem(s)", file=sys.stderr)
        return 1
    print(f"i18n ok: {len(en)} English and {len(ru)} Russian pages match")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

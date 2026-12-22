#!/usr/bin/env python3
"""Render the README host badges as self-contained SVG files.

Usage: python3 tools/render_readme_badges.py [--check]
"""

from __future__ import annotations

import sys
from pathlib import Path
from xml.sax.saxutils import escape

ROOT = Path(__file__).resolve().parent.parent
OUT_DIR = ROOT / "website" / "assets" / "readme" / "badges"

PALETTES = {
    "native": {"fill": "#fef3c7", "stroke": "#fbbf24", "ink": "#78350f", "dot": "#d97706"},
    "web": {"fill": "#dcfce7", "stroke": "#4ade80", "ink": "#14532d", "dot": "#16a34a"},
    "platforms": {"fill": "#ede9fe", "stroke": "#a78bfa", "ink": "#4c1d95", "dot": "#7c3aed"},
    "agents": {"fill": "#ffe4e6", "stroke": "#fb7185", "ink": "#881337", "dot": "#e11d48"},
}

BADGES = [
    ("rust", "native", {"en": "Rust", "ru": "Rust"}),
    ("cli", "native", {"en": "CLI", "ru": "CLI"}),
    ("c-abi", "native", {"en": "C ABI", "ru": "C ABI"}),
    ("cpp", "native", {"en": "C++", "ru": "C++"}),
    ("desktop", "native", {"en": "Desktop", "ru": "Десктоп"}),
    ("browser", "web", {"en": "Browser", "ru": "Браузер"}),
    ("node", "web", {"en": "Node.js", "ru": "Node.js"}),
    ("jvm", "platforms", {"en": "JVM", "ru": "JVM"}),
    ("apple", "platforms", {"en": "Apple", "ru": "Apple"}),
    ("android", "platforms", {"en": "Android", "ru": "Android"}),
    ("openharmony", "platforms", {"en": "OpenHarmony", "ru": "OpenHarmony"}),
    ("agents", "agents", {"en": "Agents & MCP", "ru": "Агенты и MCP"}),
]

HEIGHT = 24
FONT_SIZE = 10.5
LETTER_SPACING = 0.5
CHAR_WIDTH = 0.602 * FONT_SIZE
TEXT_X = 23


def badge_svg(label: str, palette: dict[str, str]) -> str:
    text = label.upper()
    text_width = len(text) * (CHAR_WIDTH + LETTER_SPACING) - LETTER_SPACING
    width = round(TEXT_X + text_width + 11)
    fill = palette["fill"]
    stroke = palette["stroke"]
    ink = palette["ink"]
    dot = palette["dot"]
    safe_label = escape(label)
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{HEIGHT}" '
        f'viewBox="0 0 {width} {HEIGHT}" role="img" aria-label="{safe_label}">\n'
        f"  <title>{safe_label}</title>\n"
        f'  <rect x="0.5" y="0.5" width="{width - 1}" height="{HEIGHT - 1}" rx="11.5" '
        f'fill="{fill}" stroke="{stroke}" stroke-width="1"/>\n'
        f'  <circle cx="14" cy="12" r="4.4" fill="{dot}" opacity="0.2"/>\n'
        f'  <circle cx="14" cy="12" r="2.3" fill="{dot}"/>\n'
        f'  <text x="{TEXT_X}" y="12.4" fill="{ink}" '
        'font-family="\'JetBrains Mono\', ui-monospace, SFMono-Regular, Menlo, Consolas, monospace" '
        f'font-size="{FONT_SIZE}" font-weight="600" letter-spacing="{LETTER_SPACING}" '
        f'dominant-baseline="central">{escape(text)}</text>\n'
        "</svg>\n"
    )


def rendered_files() -> dict[Path, str]:
    files: dict[Path, str] = {}
    for key, group, labels in BADGES:
        for lang, label in labels.items():
            files[OUT_DIR / lang / f"{key}.svg"] = badge_svg(label, PALETTES[group])
    return files


def main(argv: list[str]) -> int:
    check = "--check" in argv[1:]
    files = rendered_files()
    if check:
        stale = [path.relative_to(ROOT) for path, content in files.items() if not path.is_file() or path.read_text(encoding="utf-8") != content]
        if stale:
            for path in stale:
                print(f"stale badge asset: {path}", file=sys.stderr)
            print("run just docs-render-assets to refresh them", file=sys.stderr)
            return 1
        print(f"readme badges match: {len(files)} SVG files")
        return 0
    for path, content in files.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content, encoding="utf-8")
    print(f"rendered {len(files)} README badges into {OUT_DIR.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))

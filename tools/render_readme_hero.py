#!/usr/bin/env python3
"""Render the README hero artwork with real Mathwright output.

Usage: render_readme_hero.py <mathwright-binary> <destination>
"""

from __future__ import annotations

import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path
from xml.sax.saxutils import escape

TEX = r"\int_{-\infty}^{\infty} e^{-x^2}\,dx = \sqrt{\pi}"
FORMULA_SIZE = 40
WIDTH = 1200
HEIGHT = 380
CARD_X = 582
CARD_Y = 32
CARD_W = 554
CARD_H = 296
INNER_X = CARD_X + 26
INNER_W = CARD_W - 52
FORMULA_SCALE = 1.10
MONO = "'JetBrains Mono','SFMono-Regular',Consolas,monospace"
SANS = "'Segoe UI','Helvetica Neue',Arial,sans-serif"

PALETTES = {
    "light": {
        "ink": "#0f172a",
        "muted": "#64748b",
        "accent": "#2563eb",
        "card": "#f8fafc",
        "card_border": "#dbe2ea",
        "source": "#eef2f7",
        "grid": "#cbd5e1",
        "chip": "#ffffff",
        "chip_border": "#cbd5e1",
        "tile": "#f8fafc",
        "tile_border": "#dbe2ea",
        "sheen": "#2563eb",
        "sheen_opacity": "0.12",
        "icon_ink": "#ffffff",
    },
    "dark": {
        "ink": "#e6edf3",
        "muted": "#94a3b8",
        "accent": "#81a5f3",
        "card": "#0d1420",
        "card_border": "#253247",
        "source": "#09101a",
        "grid": "#334155",
        "chip": "#071018",
        "chip_border": "#334155",
        "tile": "#0b1220",
        "tile_border": "#253247",
        "sheen": "#81a5f3",
        "sheen_opacity": "0.16",
        "icon_ink": "#071018",
    },
}


def run_measure(binary: str) -> dict:
    output = subprocess.check_output(
        [binary, "measure", TEX, "--format", "tex", "--display", "--json"],
        text=True,
    )
    payload = json.loads(output[output.index("{") :])
    if not payload.get("ok"):
        raise SystemExit("mathwright measure failed for README hero")
    return payload["result"]


def run_render(binary: str, color: str, destination: Path) -> str:
    subprocess.run(
        [
            binary,
            "render",
            TEX,
            "--format",
            "tex",
            "--display",
            "--size",
            str(FORMULA_SIZE),
            "--color",
            color,
            "--svg",
            str(destination),
        ],
        check=True,
        stdout=subprocess.DEVNULL,
    )
    svg = destination.read_text(encoding="utf-8")
    body = re.search(r"</title>\s*(.*)</svg>\s*$", svg, re.S)
    if not body:
        raise SystemExit("unexpected renderer SVG output for README hero")
    lines = [line.strip() for line in body.group(1).splitlines() if line.strip()]
    return "\n".join(f"      {line}" for line in lines)


def chip_svg(x: float, y: float, width: float, label: str, palette: dict) -> str:
    return (
        f'  <rect x="{x:.1f}" y="{y}" width="{width}" height="30" rx="9" '
        f'fill="{palette["chip"]}" stroke="{palette["chip_border"]}"/>\n'
        f'  <text x="{x + width / 2:.1f}" y="{y + 19.5:.1f}" fill="{palette["ink"]}" '
        f'text-anchor="middle" font-family="{MONO}" font-size="10.5" '
        f'font-weight="600">{escape(label)}</text>'
    )


def tile_svg(x: float, value: str, label: str, palette: dict) -> str:
    return (
        f'  <rect x="{x}" y="248" width="150" height="68" rx="12" '
        f'fill="{palette["tile"]}" stroke="{palette["tile_border"]}"/>\n'
        f'  <text x="{x + 16}" y="279" fill="{palette["ink"]}" '
        f'font-family="{SANS}" font-size="26" font-weight="700">{escape(value)}</text>\n'
        f'  <text x="{x + 16}" y="299" fill="{palette["muted"]}" '
        f'font-family="{MONO}" font-size="8.5" font-weight="700" '
        f'letter-spacing="0.7">{escape(label)}</text>'
    )


def build_svg(
    mode: str,
    metrics: dict,
    formula_markup: str,
) -> str:
    p = PALETTES[mode]
    width = float(metrics["width"])
    ascent = float(metrics["ascent"])
    descent = float(metrics["descent"])
    formula_w = width * FORMULA_SIZE * FORMULA_SCALE
    formula_h = (ascent + descent) * FORMULA_SIZE * FORMULA_SCALE
    formula_x = INNER_X + (INNER_W - formula_w) / 2
    formula_y = 108.0
    baseline_y = formula_y + ascent * FORMULA_SIZE * FORMULA_SCALE
    frame_x = formula_x - 8
    frame_y = formula_y - 5
    frame_w = formula_w + 16
    frame_h = formula_h + 10

    chips = ["SVG", "PDF", "PNG", "Canvas", "MathML", "speech/1"]
    chip_width = 70
    chip_gap = 8
    chips_total = len(chips) * chip_width + (len(chips) - 1) * chip_gap
    chip_x = INNER_X + (INNER_W - chips_total) / 2
    chip_markup = "\n".join(
        chip_svg(chip_x + index * (chip_width + chip_gap), 258, chip_width, label, p)
        for index, label in enumerate(chips)
    )

    width_label = f"width {width:.2f} em"
    metrics_label = f"ascent {ascent:.2f} \u00b7 descent {descent:.2f}"

    return f'''<svg xmlns="http://www.w3.org/2000/svg" width="{WIDTH}" height="{HEIGHT}" viewBox="0 0 {WIDTH} {HEIGHT}" role="img" aria-label="Mathwright: typeset once, render anywhere. A Gaussian integral rendered by Mathwright with its deterministic em metrics and outputs in SVG, PDF, PNG, Canvas, MathML and speech.">
  <defs>
    <linearGradient id="accent-sheen" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="{p["sheen"]}" stop-opacity="{p["sheen_opacity"]}"/>
      <stop offset="1" stop-color="{p["sheen"]}" stop-opacity="0"/>
    </linearGradient>
  </defs>
  <g transform="translate(64 32)">
    <rect x="1" y="1" width="30" height="30" rx="8" fill="{p["accent"]}"/>
    <path d="M8.8 22.8V10.4L16 17.1L23.2 10.4V22.8" fill="none" stroke="{p["icon_ink"]}" stroke-width="2.7" stroke-linecap="square" stroke-linejoin="miter"/>
  </g>
  <text x="108" y="54" fill="{p["accent"]}" font-family="{MONO}" font-size="12.5" font-weight="700" letter-spacing="2.1">MATHWRIGHT / RUST MATH ENGINE</text>
  <text x="64" y="126" fill="{p["ink"]}" font-family="{SANS}" font-size="52" font-weight="700" letter-spacing="-1.2">Typeset once.</text>
  <text x="64" y="180" fill="{p["accent"]}" font-family="{SANS}" font-size="52" font-weight="700" letter-spacing="-1.2">Render anywhere.</text>
  <text x="64" y="214" fill="{p["muted"]}" font-family="{SANS}" font-size="15">Deterministic math layout from one canonical Scene.</text>
{tile_svg(64, "1", "CANONICAL SCENE", p)}
{tile_svg(228, "em", "DETERMINISTIC UNITS", p)}
{tile_svg(392, "0", "SYSTEM FONT DEPS", p)}

  <rect x="{CARD_X}" y="{CARD_Y}" width="{CARD_W}" height="{CARD_H}" rx="20" fill="{p["card"]}" stroke="{p["card_border"]}" stroke-width="1.5"/>
  <rect x="{CARD_X}" y="{CARD_Y}" width="{CARD_W}" height="{CARD_H}" rx="20" fill="url(#accent-sheen)"/>
  <text x="{INNER_X}" y="59" fill="{p["accent"]}" font-family="{MONO}" font-size="10.5" font-weight="700" letter-spacing="1.2">SCENE / 1 \u00b7 DETERMINISTIC DISPLAY LIST</text>
  <text x="{INNER_X + INNER_W}" y="59" fill="{p["muted"]}" text-anchor="end" font-family="{MONO}" font-size="10.5" letter-spacing="0.8">EM UNITS</text>
  <rect x="{INNER_X}" y="72" width="{INNER_W}" height="24" rx="7" fill="{p["source"]}"/>
  <text x="{INNER_X + 12}" y="88" fill="{p["accent"]}" font-family="{MONO}" font-size="10" font-weight="700" letter-spacing="0.8">TEX</text>
  <text x="{INNER_X + 46}" y="88" fill="{p["muted"]}" font-family="{MONO}" font-size="10">{escape(TEX)}</text>
  <path d="M{INNER_X} {baseline_y:.1f}H{INNER_X + INNER_W}" stroke="{p["grid"]}" stroke-width="1.1" stroke-dasharray="4 5"/>
  <text x="{INNER_X}" y="{baseline_y - 6:.1f}" fill="{p["muted"]}" font-family="{MONO}" font-size="9" letter-spacing="0.4">baseline</text>
  <rect x="{frame_x:.1f}" y="{frame_y:.1f}" width="{frame_w:.1f}" height="{frame_h:.1f}" rx="9" fill="none" stroke="{p["accent"]}" stroke-width="1.3" stroke-dasharray="5 5" opacity="0.62"/>
  <g fill="{p["accent"]}">
    <rect x="{frame_x - 4:.1f}" y="{frame_y - 4:.1f}" width="8" height="8" rx="1.5"/>
    <rect x="{frame_x + frame_w - 4:.1f}" y="{frame_y - 4:.1f}" width="8" height="8" rx="1.5"/>
    <rect x="{frame_x - 4:.1f}" y="{frame_y + frame_h - 4:.1f}" width="8" height="8" rx="1.5"/>
    <rect x="{frame_x + frame_w - 4:.1f}" y="{frame_y + frame_h - 4:.1f}" width="8" height="8" rx="1.5"/>
  </g>
  <g transform="translate({formula_x:.1f} {formula_y:.1f}) scale({FORMULA_SCALE})">
{formula_markup}
  </g>
  <text x="{frame_x:.1f}" y="240" fill="{p["muted"]}" font-family="{MONO}" font-size="10">{escape(width_label)}</text>
  <text x="{frame_x + frame_w:.1f}" y="240" fill="{p["muted"]}" text-anchor="end" font-family="{MONO}" font-size="10">{escape(metrics_label)}</text>
{chip_markup}
</svg>
'''


def main(argv: list[str]) -> int:
    if len(argv) != 3:
        print("usage: render_readme_hero.py <mathwright-binary> <destination>", file=sys.stderr)
        return 2
    binary = argv[1]
    destination = Path(argv[2])
    readme = destination / "readme"
    readme.mkdir(parents=True, exist_ok=True)
    metrics = run_measure(binary)
    with tempfile.TemporaryDirectory() as tmp:
        for mode in ("light", "dark"):
            formula = Path(tmp) / f"formula-{mode}.svg"
            palette = PALETTES[mode]
            markup = run_render(binary, palette["ink"], formula)
            svg = build_svg(mode, metrics, markup)
            (readme / f"hero-{mode}.svg").write_text(svg, encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))

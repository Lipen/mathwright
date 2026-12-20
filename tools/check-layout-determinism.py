#!/usr/bin/env python3
"""Guard deterministic layout arithmetic against libm floating-point calls."""
from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LAYOUT = ROOT / "crates/mathwright-core/src/layout"

FORBIDDEN = re.compile(
    r"\.(?:sin|cos|tan|asin|acos|atan|atan2|to_radians|to_degrees|sqrt|cbrt|"
    r"powi|powf|exp|exp2|ln|log|log2|log10|hypot|sinh|cosh|tanh)\s*\("
)


def strip_comments_and_strings(text: str) -> str:
    pattern = re.compile(
        r"//[^\n]*|/\*.*?\*/|\"(?:\\.|[^\"\\])*\"|'(?:\\.|[^'\\])*'",
        re.S,
    )
    return pattern.sub(lambda match: "\n" * match.group(0).count("\n"), text)


def main() -> int:
    if not LAYOUT.is_dir():
        print(f"layout directory not found: {LAYOUT}", file=sys.stderr)
        return 1
    problems: list[str] = []
    for path in sorted(LAYOUT.rglob("*.rs")):
        text = strip_comments_and_strings(path.read_text(encoding="utf-8"))
        for match in FORBIDDEN.finditer(text):
            line = text.count("\n", 0, match.start()) + 1
            problems.append(
                f"{path.relative_to(ROOT)}:{line}: forbidden floating-point method {match.group(0).rstrip('(')}"
            )
    if problems:
        print("\n".join(problems), file=sys.stderr)
        return 1
    print("layout determinism guard ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())

#!/usr/bin/env python3
"""Enforce the AGENTS unsafe boundary rule across production Rust crates."""
from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ALLOWED_PREFIXES = (
    "crates/mathwright-ffi/",
    "crates/mathwright-ohos/",
    "crates/mathwright-wasm/",
)
UNSAFE = re.compile(r"\bunsafe\b")


def strip_comments_and_strings(text: str) -> str:
    pattern = re.compile(
        r"//[^\n]*|/\*.*?\*/|\"(?:\\.|[^\"\\])*\"|'(?:\\.|[^'\\])*'",
        re.S,
    )
    return pattern.sub(lambda match: "\n" * match.group(0).count("\n"), text)


def main() -> int:
    problems: list[str] = []
    candidates = [ROOT / "src", ROOT / "crates"]
    for base in candidates:
        if not base.is_dir():
            continue
        for path in sorted(base.rglob("*.rs")):
            relative = path.relative_to(ROOT).as_posix()
            if relative.startswith(ALLOWED_PREFIXES):
                continue
            text = strip_comments_and_strings(path.read_text(encoding="utf-8"))
            for match in UNSAFE.finditer(text):
                line = text.count("\n", 0, match.start()) + 1
                problems.append(
                    f"{relative}:{line}: unsafe code is only allowed in mathwright-ffi, mathwright-ohos and mathwright-wasm"
                )
    if problems:
        print("\n".join(problems), file=sys.stderr)
        return 1
    print("unsafe boundary guard ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())

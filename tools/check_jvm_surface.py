#!/usr/bin/env python3
"""Check that the JVM host stays aligned with the generated C ABI header."""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "include/mathwright.h"
ERROR_CODES = ROOT / "java/src/main/java/org/mathwright/ErrorCode.java"
BINDINGS = ROOT / "java/src/main/java/org/mathwright/NativeBinding.java"


def strip_c_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//.*", "", text)


def header_statuses(text: str) -> dict[str, int]:
    clean = strip_c_comments(text)
    statuses: dict[str, int] = {}
    for name, value in re.findall(r"\b(MW_[A-Z0-9_]+)\s*=\s*(\d+)", clean):
        short = name.removeprefix("MW_")
        if short.startswith("ERR_"):
            short = short.removeprefix("ERR_")
        statuses[short] = int(value)
    return statuses


def java_error_codes(text: str) -> dict[str, int]:
    return {
        name: int(value)
        for name, value in re.findall(r"^\s*([A-Z][A-Z0-9_]*)\((\d+)\s*,", text, flags=re.M)
    }


def header_functions(text: str) -> set[str]:
    clean = strip_c_comments(text)
    return set(re.findall(r"\b(mw_[a-z0-9_]+)\s*\(", clean))


def java_symbols(text: str) -> set[str]:
    return set(re.findall(r'"(mw_[a-z0-9_]+)"', text))


def main() -> int:
    header = HEADER.read_text(encoding="utf-8")
    expected_codes = header_statuses(header)
    actual_codes = java_error_codes(ERROR_CODES.read_text(encoding="utf-8"))
    problems: list[str] = []

    missing_codes = sorted(set(expected_codes) - set(actual_codes))
    extra_codes = sorted(set(actual_codes) - set(expected_codes))
    if missing_codes:
        problems.append(f"ErrorCode is missing C statuses: {', '.join(missing_codes)}")
    if extra_codes:
        problems.append(f"ErrorCode has unknown statuses: {', '.join(extra_codes)}")
    for name in sorted(set(expected_codes) & set(actual_codes)):
        if expected_codes[name] != actual_codes[name]:
            problems.append(
                f"ErrorCode.{name} = {actual_codes[name]}, header MW_{name} = {expected_codes[name]}"
            )

    expected_functions = header_functions(header)
    actual_functions = java_symbols(BINDINGS.read_text(encoding="utf-8"))
    missing_functions = sorted(expected_functions - actual_functions)
    extra_functions = sorted(actual_functions - expected_functions)
    if missing_functions:
        problems.append(f"NativeBinding does not bind C functions: {', '.join(missing_functions)}")
    if extra_functions:
        problems.append(f"NativeBinding references missing C functions: {', '.join(extra_functions)}")

    if problems:
        print("\n".join(problems), file=sys.stderr)
        return 1
    print(
        f"jvm surface ok: {len(actual_codes)} status codes and "
        f"{len(actual_functions)} C ABI functions match"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())

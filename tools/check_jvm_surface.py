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
LIMITS = ROOT / "java/src/main/java/org/mathwright/Limits.java"
BUILD_GRADLE = ROOT / "java/build.gradle.kts"


def strip_c_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//.*", "", text)


def snake_to_camel(name: str) -> str:
    parts = name.split("_")
    return parts[0] + "".join(part.capitalize() for part in parts[1:])


def header_limits_fields(clean: str) -> set[str]:
    match = re.search(r"typedef struct mw_limits_t\s*\{(.*?)\}\s*mw_limits_t;", clean, flags=re.S)
    if not match:
        return set()
    fields = re.findall(r"^\s*(?:size_t|uint64_t)\s+([a-z0-9_]+)\s*;", match.group(1), flags=re.M)
    return {snake_to_camel(field) for field in fields if field != "struct_size"}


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
    clean = strip_c_comments(text)
    return {
        name: int(value)
        for name, value in re.findall(r"^\s*([A-Z][A-Z0-9_]*)\((\d+)\s*,", clean, flags=re.M)
    }


def java_record_components(text: str) -> set[str]:
    clean = strip_c_comments(text)
    match = re.search(r"public record Limits\s*\((.*?)\)\s*\{", clean, flags=re.S)
    if not match:
        return set()
    return {
        component.strip().split()[-1]
        for component in match.group(1).split(",")
        if component.strip()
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
    actual_functions = java_symbols(strip_c_comments(BINDINGS.read_text(encoding="utf-8")))
    missing_functions = sorted(expected_functions - actual_functions)
    extra_functions = sorted(actual_functions - expected_functions)
    if missing_functions:
        problems.append(f"NativeBinding does not bind C functions: {', '.join(missing_functions)}")
    if extra_functions:
        problems.append(f"NativeBinding references missing C functions: {', '.join(extra_functions)}")

    expected_fields = header_limits_fields(strip_c_comments(header))
    actual_fields = java_record_components(LIMITS.read_text(encoding="utf-8"))
    if expected_fields != actual_fields:
        missing_fields = sorted(expected_fields - actual_fields)
        extra_fields = sorted(actual_fields - expected_fields)
        if missing_fields:
            problems.append(f"Limits is missing C limit fields: {', '.join(missing_fields)}")
        if extra_fields:
            problems.append(f"Limits has unknown limit fields: {', '.join(extra_fields)}")

    build_text = BUILD_GRADLE.read_text(encoding="utf-8")
    if "MW_ABI_VERSION" not in build_text or "Mathwright-ABI-Version" not in build_text:
        problems.append("java/build.gradle.kts must derive Mathwright-ABI-Version from MW_ABI_VERSION")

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

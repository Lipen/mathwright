#!/usr/bin/env python3
"""Check that the Apple Swift host stays aligned with the generated C ABI header."""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "include/mathwright.h"
SWIFT_SOURCES = ROOT / "apple/Sources/Mathwright"
ERROR_CODES = SWIFT_SOURCES / "ErrorCode.swift"
LIMITS_SWIFT = SWIFT_SOURCES / "Limits.swift"
MODULE_MAP = ROOT / "apple/Support/module.modulemap"
PACKAGE_SWIFT = ROOT / "apple/Package.swift"


def strip_c_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//.*", "", text)


def strip_swift_code(text: str) -> str:
    text = strip_c_comments(text)
    return re.sub(r'"(?:\\.|[^"\\])*"', '""', text)


def snake_to_camel(name: str) -> str:
    parts = name.split("_")
    return parts[0] + "".join(part.capitalize() for part in parts[1:])


def header_limits_fields(clean: str) -> set[str]:
    match = re.search(r"typedef struct mw_limits_t\s*\{(.*?)\}\s*mw_limits_t;", clean, flags=re.S)
    if not match:
        return set()
    fields = re.findall(r"^\s*(?:size_t|uint64_t)\s+([a-z0-9_]+)\s*;", match.group(1), flags=re.M)
    return {snake_to_camel(field) for field in fields if field != "struct_size"}


def swift_limits_fields(text: str) -> set[str]:
    clean = strip_c_comments(text)
    return set(re.findall(r"^\s*public\s+var\s+([A-Za-z0-9_]+)\s*:", clean, flags=re.M))


def header_statuses(clean: str) -> dict[str, int]:
    statuses: dict[str, int] = {}
    for name, value in re.findall(r"\b(MW_[A-Z0-9_]+)\s*=\s*(\d+)", clean):
        short = name.removeprefix("MW_")
        if short.startswith("ERR_"):
            short = short.removeprefix("ERR_")
        statuses[short] = int(value)
    return statuses


def swift_case_name(short: str) -> str:
    if short == "INTERNAL":
        return "internalError"
    parts = short.lower().split("_")
    return parts[0] + "".join(part.capitalize() for part in parts[1:])


def main() -> int:
    header = HEADER.read_text(encoding="utf-8")
    clean_header = strip_c_comments(header)
    expected_codes = header_statuses(clean_header)
    expected_functions = set(re.findall(r"\b(mw_[a-z0-9_]+)\s*\(", clean_header))
    header_idents = set(re.findall(r"\bmw_[A-Za-z0-9_]+\b", clean_header))
    problems: list[str] = []

    swift_files = sorted(SWIFT_SOURCES.rglob("*.swift"))
    if not swift_files:
        problems.append("no Swift sources found under apple/Sources/Mathwright")
    swift_text = "\n".join(
        strip_swift_code(path.read_text(encoding="utf-8")) for path in swift_files
    )
    for path in swift_files:
        if re.search(r"^\s*import\s+UIKit\b", path.read_text(encoding="utf-8"), flags=re.M):
            problems.append(f"{path.relative_to(ROOT)} imports UIKit in the core package")

    expected_cases = {swift_case_name(name): value for name, value in expected_codes.items()}
    actual_cases = {
        name: int(value)
        for name, value in re.findall(
            r"^\s*case\s+([A-Za-z][A-Za-z0-9_]*)\s*=\s*(\d+)",
            strip_c_comments(ERROR_CODES.read_text(encoding="utf-8")),
            flags=re.M,
        )
    }
    missing_codes = sorted(set(expected_cases) - set(actual_cases))
    extra_codes = sorted(set(actual_cases) - set(expected_cases))
    if missing_codes:
        problems.append(f"ErrorCode is missing C statuses: {', '.join(missing_codes)}")
    if extra_codes:
        problems.append(f"ErrorCode has unknown statuses: {', '.join(extra_codes)}")
    for name in sorted(set(expected_cases) & set(actual_cases)):
        if expected_cases[name] != actual_cases[name]:
            problems.append(
                f"ErrorCode.{name} = {actual_cases[name]}, header MW_{name} = {expected_cases[name]}"
            )

    swift_idents = set(re.findall(r"\bmw_[a-z0-9_]+\b", swift_text))
    missing_functions = sorted(expected_functions - swift_idents)
    extra_idents = sorted(swift_idents - header_idents)
    if missing_functions:
        problems.append(f"Swift host does not call C functions: {', '.join(missing_functions)}")
    if extra_idents:
        problems.append(f"Swift host references unknown C identifiers: {', '.join(extra_idents)}")

    expected_fields = header_limits_fields(clean_header)
    actual_fields = swift_limits_fields(LIMITS_SWIFT.read_text(encoding="utf-8"))
    if expected_fields != actual_fields:
        missing_fields = sorted(expected_fields - actual_fields)
        extra_fields = sorted(actual_fields - expected_fields)
        if missing_fields:
            problems.append(f"Limits is missing C limit fields: {', '.join(missing_fields)}")
        if extra_fields:
            problems.append(f"Limits has unknown limit fields: {', '.join(extra_fields)}")

    module_map = MODULE_MAP.read_text(encoding="utf-8") if MODULE_MAP.is_file() else ""
    if "module CMathwrightFFI" not in module_map or 'header "mathwright.h"' not in module_map:
        problems.append("apple/Support/module.modulemap must declare CMathwrightFFI with mathwright.h")
    package = PACKAGE_SWIFT.read_text(encoding="utf-8") if PACKAGE_SWIFT.is_file() else ""
    for needle in (
        "CMathwrightFFI",
        "Artifacts/MathwrightFFI.xcframework",
        ".macOS(.v12)",
        ".iOS(.v15)",
    ):
        if needle not in package:
            problems.append(f"apple/Package.swift is missing {needle}")

    if problems:
        print("\n".join(problems), file=sys.stderr)
        return 1
    print(
        f"swift surface ok: {len(actual_cases)} status codes and "
        f"{len(expected_functions)} C ABI functions match"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())

#!/usr/bin/env python3
"""Check that the Apple Swift host stays aligned with the generated C ABI header."""

from __future__ import annotations

import re
import sys

from checklib import (
    ROOT,
    header_functions,
    header_identifiers,
    header_limits_fields,
    header_statuses,
    mw_identifiers,
    read_text,
    strip_swift_code,
    swift_case_name,
    swift_error_cases,
    swift_limits_fields,
)

HEADER = ROOT / "include/mathwright.h"
SWIFT_SOURCES = ROOT / "apple/Sources/Mathwright"
ERROR_CODES = SWIFT_SOURCES / "ErrorCode.swift"
LIMITS_SWIFT = SWIFT_SOURCES / "Limits.swift"
MODULE_MAP = ROOT / "apple/Support/module.modulemap"
PACKAGE_SWIFT = ROOT / "apple/Package.swift"


def main() -> int:
    header = read_text(HEADER)
    expected_codes = header_statuses(header)
    expected_functions = header_functions(header)
    header_idents = header_identifiers(header)
    problems: list[str] = []

    swift_files = sorted(SWIFT_SOURCES.rglob("*.swift"))
    if not swift_files:
        problems.append("no Swift sources found under apple/Sources/Mathwright")
    swift_text_parts: list[str] = []
    for path in swift_files:
        source = read_text(path)
        swift_text_parts.append(strip_swift_code(source))
        if re.search(r"^\s*import\s+UIKit\b", source, flags=re.M):
            problems.append(f"{path.relative_to(ROOT)} imports UIKit in the core package")
    swift_text = "\n".join(swift_text_parts)

    expected_cases = {swift_case_name(name): value for name, value in expected_codes.items()}
    actual_cases = swift_error_cases(read_text(ERROR_CODES))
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

    swift_idents = mw_identifiers(swift_text)
    missing_functions = sorted(expected_functions - swift_idents)
    extra_idents = sorted(swift_idents - header_idents)
    if missing_functions:
        problems.append(f"Swift host does not call C functions: {', '.join(missing_functions)}")
    if extra_idents:
        problems.append(f"Swift host references unknown C identifiers: {', '.join(extra_idents)}")

    expected_fields = header_limits_fields(header)
    actual_fields = swift_limits_fields(read_text(LIMITS_SWIFT))
    if expected_fields != actual_fields:
        missing_fields = sorted(expected_fields - actual_fields)
        extra_fields = sorted(actual_fields - expected_fields)
        if missing_fields:
            problems.append(f"Limits is missing C limit fields: {', '.join(missing_fields)}")
        if extra_fields:
            problems.append(f"Limits has unknown limit fields: {', '.join(extra_fields)}")

    module_map = read_text(MODULE_MAP) if MODULE_MAP.is_file() else ""
    if "module CMathwrightFFI" not in module_map or 'header "mathwright.h"' not in module_map:
        problems.append("apple/Support/module.modulemap must declare CMathwrightFFI with mathwright.h")
    package = read_text(PACKAGE_SWIFT) if PACKAGE_SWIFT.is_file() else ""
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

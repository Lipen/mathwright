#!/usr/bin/env python3
"""Check that the JVM host stays aligned with the generated C ABI header."""

from __future__ import annotations

import sys

from checklib import (
    ROOT,
    header_functions,
    header_limits_fields,
    header_statuses,
    java_error_codes,
    java_record_components,
    java_symbols,
    read_text,
)

HEADER = ROOT / "include/mathwright.h"
ERROR_CODES = ROOT / "java/src/main/java/org/mathwright/ErrorCode.java"
BINDINGS = ROOT / "java/src/main/java/org/mathwright/NativeBinding.java"
LIMITS = ROOT / "java/src/main/java/org/mathwright/Limits.java"
BUILD_GRADLE = ROOT / "java/build.gradle.kts"


def main() -> int:
    header = read_text(HEADER)
    expected_codes = header_statuses(header)
    actual_codes = java_error_codes(read_text(ERROR_CODES))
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
    actual_functions = java_symbols(read_text(BINDINGS))
    missing_functions = sorted(expected_functions - actual_functions)
    extra_functions = sorted(actual_functions - expected_functions)
    if missing_functions:
        problems.append(f"NativeBinding does not bind C functions: {', '.join(missing_functions)}")
    if extra_functions:
        problems.append(f"NativeBinding references missing C functions: {', '.join(extra_functions)}")

    expected_fields = header_limits_fields(header)
    actual_fields = java_record_components(read_text(LIMITS))
    if expected_fields != actual_fields:
        missing_fields = sorted(expected_fields - actual_fields)
        extra_fields = sorted(actual_fields - expected_fields)
        if missing_fields:
            problems.append(f"Limits is missing C limit fields: {', '.join(missing_fields)}")
        if extra_fields:
            problems.append(f"Limits has unknown limit fields: {', '.join(extra_fields)}")

    build_text = read_text(BUILD_GRADLE)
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

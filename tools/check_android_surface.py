#!/usr/bin/env python3
"""Check that the Android host stays aligned with the C ABI header and JNI exports."""

from __future__ import annotations

import re
import sys

from checklib import (
    ROOT,
    header_abi_version,
    header_functions,
    header_limits_fields,
    header_statuses,
    java_error_codes,
    java_record_components,
    jni_c_calls,
    jni_exported_methods,
    jni_native_methods,
    read_text,
    strip_c_comments,
    strip_rust_code,
)

HEADER = ROOT / "include/mathwright.h"
JAVA_ROOT = ROOT / "android/mathwright/src/main/java/org/mathwright/android"
ERROR_CODES = JAVA_ROOT / "ErrorCode.java"
LIMITS_JAVA = JAVA_ROOT / "Limits.java"
NATIVE_BRIDGE = JAVA_ROOT / "NativeBridge.java"
JNI_EXPORTS = ROOT / "crates/mathwright-ffi/src/android_jni.rs"

# Capabilities are built through the shared host_capabilities helper so the Android host can
# report host "android-jni" while keeping one capabilities schema implementation in Rust.
# Structured errors are read through the shared last_error_snapshot helper backed by mw_last_error_info.
SHARED_HELPER_FUNCTIONS = {"mw_engine_capabilities_json", "mw_last_error_info"}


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

    abi_version = header_abi_version(header)
    bridge_text = read_text(NATIVE_BRIDGE)
    clean_bridge = strip_c_comments(bridge_text)
    java_abi_match = re.search(r"EXPECTED_ABI_VERSION\s*=\s*(\d+)", clean_bridge)
    if abi_version is not None:
        if not java_abi_match:
            problems.append("NativeBridge.EXPECTED_ABI_VERSION is missing")
        elif int(java_abi_match.group(1)) != abi_version:
            problems.append(
                f"NativeBridge.EXPECTED_ABI_VERSION = {java_abi_match.group(1)}, "
                f"header MW_ABI_VERSION = {abi_version}"
            )

    declared = jni_native_methods(clean_bridge)
    clean_jni = strip_rust_code(read_text(JNI_EXPORTS))
    exported = jni_exported_methods(clean_jni)
    missing_exports = sorted(declared - exported)
    extra_exports = sorted(exported - declared)
    if missing_exports:
        problems.append(f"JNI exports are missing NativeBridge methods: {', '.join(missing_exports)}")
    if extra_exports:
        problems.append(f"JNI exports have unknown methods: {', '.join(extra_exports)}")

    expected_fields = header_limits_fields(header)
    actual_fields = java_record_components(read_text(LIMITS_JAVA))
    if expected_fields != actual_fields:
        missing_fields = sorted(expected_fields - actual_fields)
        extra_fields = sorted(actual_fields - expected_fields)
        if missing_fields:
            problems.append(f"Limits is missing C limit fields: {', '.join(missing_fields)}")
        if extra_fields:
            problems.append(f"Limits has unknown limit fields: {', '.join(extra_fields)}")

    all_functions = header_functions(header)
    expected_functions = all_functions - SHARED_HELPER_FUNCTIONS
    calls = jni_c_calls(clean_jni)
    missing_calls = sorted(expected_functions - calls)
    unexpected_calls = sorted(calls - all_functions)
    if missing_calls:
        problems.append(f"JNI bridge does not call C functions: {', '.join(missing_calls)}")
    if unexpected_calls:
        problems.append(f"JNI bridge calls unknown C functions: {', '.join(unexpected_calls)}")

    for source in sorted(JAVA_ROOT.glob("*.java")):
        first_line = read_text(source).splitlines()[0].strip()
        if first_line != "package org.mathwright.android;":
            problems.append(
                f"{source.name} declares {first_line!r}, expected 'package org.mathwright.android;'"
            )

    if problems:
        print("\n".join(problems), file=sys.stderr)
        return 1
    print(
        f"android surface ok: {len(actual_codes)} status codes, "
        f"{len(declared)} JNI methods and {len(calls)} C ABI calls match"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())

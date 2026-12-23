#!/usr/bin/env python3
"""Check that the Android host stays aligned with the C ABI header and JNI exports."""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "include/mathwright.h"
JAVA_ROOT = ROOT / "android/mathwright/src/main/java/org/mathwright/android"
ERROR_CODES = JAVA_ROOT / "ErrorCode.java"
LIMITS_JAVA = JAVA_ROOT / "Limits.java"
NATIVE_BRIDGE = JAVA_ROOT / "NativeBridge.java"
JNI_EXPORTS = ROOT / "crates/mathwright-ffi/src/android_jni.rs"

JNI_PREFIX = "Java_org_mathwright_android_NativeBridge_"
# Capabilities are built through the shared host_capabilities helper so the Android host can
# report host "android-jni" while keeping one capabilities schema implementation in Rust.
# Structured errors are read through the shared last_error_snapshot helper backed by mw_last_error_info.
SHARED_HELPER_FUNCTIONS = {"mw_engine_capabilities_json", "mw_last_error_info"}


def strip_c_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//.*", "", text)


def strip_rust_code(text: str) -> str:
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
        for name, value in re.findall(
            r"^\s*([A-Z][A-Z0-9_]*)\((\d+)\s*,", clean, flags=re.M
        )
    }


def header_functions(text: str) -> set[str]:
    clean = strip_c_comments(text)
    return set(re.findall(r"\b(mw_[a-z0-9_]+)\s*\(", clean))


def header_abi_version(text: str) -> int | None:
    match = re.search(r"#define\s+MW_ABI_VERSION\s+(\d+)", text)
    return int(match.group(1)) if match else None


def native_methods(text: str) -> set[str]:
    return set(
        re.findall(
            r"\bstatic\s+native\s+[^;{()]+?\s+([A-Za-z_][A-Za-z0-9_]*)\s*\(",
            text,
            flags=re.S,
        )
    )


def jni_exported_methods(text: str) -> set[str]:
    names = set()
    for symbol in re.findall(
        r"\bfn\s+(Java_org_mathwright_android_NativeBridge_[A-Za-z0-9_]+)\s*(?:<[^>]*>)?\s*\(",
        text,
    ):
        names.add(symbol.removeprefix(JNI_PREFIX))
    return names


def jni_c_calls(text: str) -> set[str]:
    return set(re.findall(r"\b(?:crate::)?(mw_[a-z0-9_]+)\s*\(", text))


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

    abi_version = header_abi_version(header)
    bridge_text = NATIVE_BRIDGE.read_text(encoding="utf-8")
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

    declared = native_methods(clean_bridge)
    clean_jni = strip_rust_code(JNI_EXPORTS.read_text(encoding="utf-8"))
    exported = jni_exported_methods(clean_jni)
    missing_exports = sorted(declared - exported)
    extra_exports = sorted(exported - declared)
    if missing_exports:
        problems.append(f"JNI exports are missing NativeBridge methods: {', '.join(missing_exports)}")
    if extra_exports:
        problems.append(f"JNI exports have unknown methods: {', '.join(extra_exports)}")

    expected_fields = header_limits_fields(strip_c_comments(header))
    actual_fields = java_record_components(LIMITS_JAVA.read_text(encoding="utf-8"))
    if expected_fields != actual_fields:
        missing_fields = sorted(expected_fields - actual_fields)
        extra_fields = sorted(actual_fields - expected_fields)
        if missing_fields:
            problems.append(f"Limits is missing C limit fields: {', '.join(missing_fields)}")
        if extra_fields:
            problems.append(f"Limits has unknown limit fields: {', '.join(extra_fields)}")

    expected_functions = header_functions(header) - SHARED_HELPER_FUNCTIONS
    calls = jni_c_calls(clean_jni)
    missing_calls = sorted(expected_functions - calls)
    unexpected_calls = sorted(calls - header_functions(header))
    if missing_calls:
        problems.append(f"JNI bridge does not call C functions: {', '.join(missing_calls)}")
    if unexpected_calls:
        problems.append(f"JNI bridge calls unknown C functions: {', '.join(unexpected_calls)}")

    for source in sorted(JAVA_ROOT.glob("*.java")):
        first_line = source.read_text(encoding="utf-8").splitlines()[0].strip()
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

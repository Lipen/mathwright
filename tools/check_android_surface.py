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
NATIVE_BRIDGE = JAVA_ROOT / "NativeBridge.java"
JNI_EXPORTS = ROOT / "crates/mathwright-ffi/src/android_jni.rs"

JNI_PREFIX = "Java_org_mathwright_android_NativeBridge_"
# Capabilities are built through the shared host_capabilities helper so the Android host can
# report host "android-jni" while keeping one capabilities schema implementation in Rust.
SHARED_HELPER_FUNCTIONS = {"mw_engine_capabilities_json"}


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
        for name, value in re.findall(
            r"^\s*([A-Z][A-Z0-9_]*)\((\d+)\s*,", text, flags=re.M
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
    java_abi_match = re.search(r"EXPECTED_ABI_VERSION\s*=\s*(\d+)", bridge_text)
    if abi_version is not None:
        if not java_abi_match:
            problems.append("NativeBridge.EXPECTED_ABI_VERSION is missing")
        elif int(java_abi_match.group(1)) != abi_version:
            problems.append(
                f"NativeBridge.EXPECTED_ABI_VERSION = {java_abi_match.group(1)}, "
                f"header MW_ABI_VERSION = {abi_version}"
            )

    declared = native_methods(bridge_text)
    exported = jni_exported_methods(JNI_EXPORTS.read_text(encoding="utf-8"))
    missing_exports = sorted(declared - exported)
    extra_exports = sorted(exported - declared)
    if missing_exports:
        problems.append(f"JNI exports are missing NativeBridge methods: {', '.join(missing_exports)}")
    if extra_exports:
        problems.append(f"JNI exports have unknown methods: {', '.join(extra_exports)}")

    expected_functions = header_functions(header) - SHARED_HELPER_FUNCTIONS
    calls = jni_c_calls(JNI_EXPORTS.read_text(encoding="utf-8"))
    missing_calls = sorted(expected_functions - calls)
    unexpected_calls = sorted(calls - header_functions(header))
    if missing_calls:
        problems.append(f"JNI bridge does not call C functions: {', '.join(missing_calls)}")
    if unexpected_calls:
        problems.append(f"JNI bridge calls unknown C functions: {', '.join(unexpected_calls)}")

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

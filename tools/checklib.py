#!/usr/bin/env python3
"""Shared, dependency-free helpers for Mathwright's Python checkers.

The functions here are pure text parsers and paths. They never print or exit;
each checker keeps its own diagnostics and exit behavior.

Import from scripts in ``tools/`` with ``from checklib import ...``. That works
both for ``python3 tools/check_foo.py`` from the repository root and for
``python3 check_foo.py`` from inside ``tools/``.
"""

from __future__ import annotations

import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
JNI_PREFIX = "Java_org_mathwright_android_NativeBridge_"


def read_text(path: Path) -> str:
    """Read a UTF-8 text file."""
    return path.read_text(encoding="utf-8")


def strip_c_comments(text: str) -> str:
    """Remove C-style block and line comments."""
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//.*", "", text)


def strip_rust_code(text: str) -> str:
    """Remove comments and string literal contents from Rust source."""
    text = strip_c_comments(text)
    return re.sub(r'"(?:\\.|[^"\\])*"', '""', text)


def strip_swift_code(text: str) -> str:
    """Remove comments and string literal contents from Swift source."""
    text = strip_c_comments(text)
    return re.sub(r'"(?:\\.|[^"\\])*"', '""', text)


def snake_to_camel(name: str) -> str:
    """Convert a snake_case identifier to lowerCamelCase."""
    parts = name.split("_")
    return parts[0] + "".join(part.capitalize() for part in parts[1:])


# --- C ABI header parsing -------------------------------------------------


def header_statuses(text: str) -> dict[str, int]:
    """Map C status names (without ``MW_``/``ERR_`` prefixes) to their values."""
    clean = strip_c_comments(text)
    statuses: dict[str, int] = {}
    for name, value in re.findall(r"\b(MW_[A-Z0-9_]+)\s*=\s*(\d+)", clean):
        short = name.removeprefix("MW_")
        if short.startswith("ERR_"):
            short = short.removeprefix("ERR_")
        statuses[short] = int(value)
    return statuses


def header_limits_fields(text: str) -> set[str]:
    """Return camelCase fields of ``mw_limits_t``, excluding ``struct_size``."""
    clean = strip_c_comments(text)
    match = re.search(
        r"typedef struct mw_limits_t\s*\{(.*?)\}\s*mw_limits_t;", clean, flags=re.S
    )
    if not match:
        return set()
    fields = re.findall(
        r"^\s*(?:size_t|uint64_t)\s+([a-z0-9_]+)\s*;", match.group(1), flags=re.M
    )
    return {snake_to_camel(field) for field in fields if field != "struct_size"}


def header_functions(text: str) -> set[str]:
    """Return C ABI function names declared or referenced in header text."""
    clean = strip_c_comments(text)
    return set(re.findall(r"\b(mw_[a-z0-9_]+)\s*\(", clean))


def header_identifiers(text: str) -> set[str]:
    """Return every ``mw_`` identifier token in comment-free header text."""
    clean = strip_c_comments(text)
    return set(re.findall(r"\bmw_[A-Za-z0-9_]+\b", clean))


def header_abi_version(text: str) -> int | None:
    """Return ``MW_ABI_VERSION`` from the header, or ``None`` when absent."""
    match = re.search(r"#define\s+MW_ABI_VERSION\s+(\d+)", strip_c_comments(text))
    return int(match.group(1)) if match else None


def mw_identifiers(text: str) -> set[str]:
    """Return lowercase ``mw_`` identifiers in cleaned Rust/Swift source text."""
    return set(re.findall(r"\bmw_[a-z0-9_]+\b", text))


# --- Java / JVM parsing ---------------------------------------------------


def java_error_codes(text: str) -> dict[str, int]:
    """Map Java ErrorCode enum constants to their numeric status values."""
    clean = strip_c_comments(text)
    return {
        name: int(value)
        for name, value in re.findall(
            r"^\s*([A-Z][A-Z0-9_]*)\((\d+)\s*,", clean, flags=re.M
        )
    }


def java_record_components(text: str, record: str = "Limits") -> set[str]:
    """Return component names of a Java record declaration."""
    clean = strip_c_comments(text)
    match = re.search(
        rf"public record {re.escape(record)}\s*\((.*?)\)\s*\{{", clean, flags=re.S
    )
    if not match:
        return set()
    return {
        component.strip().split()[-1]
        for component in match.group(1).split(",")
        if component.strip()
    }


def java_symbols(text: str) -> set[str]:
    """Return ``mw_`` C symbol names referenced as Java string literals."""
    clean = strip_c_comments(text)
    return set(re.findall(r'"(mw_[a-z0-9_]+)"', clean))


# --- Android JNI parsing --------------------------------------------------


def jni_native_methods(text: str) -> set[str]:
    """Return Java native method names declared in comment-free bridge source."""
    return set(
        re.findall(
            r"\bstatic\s+native\s+[^;{()]+?\s+([A-Za-z_][A-Za-z0-9_]*)\s*\(",
            text,
            flags=re.S,
        )
    )


def jni_exported_methods(text: str, prefix: str = JNI_PREFIX) -> set[str]:
    """Return JNI exported method names with the Java class prefix removed."""
    names: set[str] = set()
    pattern = rf"\bfn\s+({re.escape(prefix)}[A-Za-z0-9_]+)\s*(?:<[^>]*>)?\s*\("
    for symbol in re.findall(pattern, text):
        names.add(symbol.removeprefix(prefix))
    return names


def jni_c_calls(text: str) -> set[str]:
    """Return C ABI function names called from comment-free Rust JNI code."""
    return set(re.findall(r"\b(?:crate::)?(mw_[a-z0-9_]+)\s*\(", text))


# --- Swift parsing --------------------------------------------------------


def swift_limits_fields(text: str) -> set[str]:
    """Return public stored property names from Swift Limits source."""
    clean = strip_c_comments(text)
    return set(re.findall(r"^\s*public\s+var\s+([A-Za-z0-9_]+)\s*:", clean, flags=re.M))


def swift_case_name(short: str) -> str:
    """Convert a header status name to its Swift enum case spelling."""
    if short == "INTERNAL":
        return "internalError"
    parts = short.lower().split("_")
    return parts[0] + "".join(part.capitalize() for part in parts[1:])


def swift_error_cases(text: str) -> dict[str, int]:
    """Map Swift ErrorCode enum case names to their numeric values."""
    clean = strip_c_comments(text)
    return {
        name: int(value)
        for name, value in re.findall(
            r"^\s*case\s+([A-Za-z][A-Za-z0-9_]*)\s*=\s*(\d+)", clean, flags=re.M
        )
    }


# --- Contract crate parsing ----------------------------------------------


def parse_contract_constants(source: str) -> dict[str, str | int]:
    """Extract string, u32, and const-alias declarations from contract lib.rs."""
    constants: dict[str, str | int] = {}
    for name, value in re.findall(
        r'pub const ([A-Z0-9_]+): &str = "([^"]+)";', source
    ):
        constants[name] = value
    for name, value in re.findall(r"pub const ([A-Z0-9_]+): u32 = ([0-9]+);", source):
        constants[name] = int(value)
    for name, alias in re.findall(
        r"pub const ([A-Z0-9_]+): &str = ([A-Z0-9_]+);", source
    ):
        if alias in constants:
            constants[name] = constants[alias]
    return constants


def parse_public_schemas(source: str) -> list[tuple[str, str]]:
    """Extract ``(constant, filename)`` pairs from ``PUBLIC_SCHEMAS``.

    Raises ``ValueError`` if the registry declaration cannot be found.
    """
    block = re.search(r"pub const PUBLIC_SCHEMAS:.*?= &\[(.*?)\];", source, re.S)
    if not block:
        raise ValueError("cannot find PUBLIC_SCHEMAS in contract crate")
    return [
        (first, second)
        for first, second in re.findall(
            r'\(([A-Z0-9_]+), "([^"]+)"\)', block.group(1)
        )
    ]


def resolve_public_schemas(
    constants: dict[str, str | int],
    entries: list[tuple[str, str]],
) -> list[tuple[str, str]]:
    """Validate ``PUBLIC_SCHEMAS`` entries and resolve them to wire versions.

    Returns ``(wire_version, filename)`` pairs. Raises ``ValueError`` with a
    checker-ready message for an empty registry, unknown constant, or a
    constant that is not a string.
    """
    if not entries:
        raise ValueError("PUBLIC_SCHEMAS is empty")
    resolved: list[tuple[str, str]] = []
    for constant_name, filename in entries:
        if constant_name not in constants:
            raise ValueError(
                f"PUBLIC_SCHEMAS references unknown constant {constant_name}"
            )
        wire = constants[constant_name]
        if not isinstance(wire, str):
            raise ValueError(f"{constant_name} is not a string")
        resolved.append((wire, filename))
    return resolved

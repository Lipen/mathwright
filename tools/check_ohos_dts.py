#!/usr/bin/env python3
"""Check that ohos/index.d.ts declares every native OHOS N-API method."""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RUST = ROOT / "crates/mathwright-ohos/src/lib.rs"
DTS = ROOT / "ohos/index.d.ts"


def camel(name: str) -> str:
    parts = name.split("_")
    return parts[0] + "".join(part[:1].upper() + part[1:] for part in parts[1:])


def block_after(text: str, marker: str) -> str:
    start = text.find(marker)
    if start < 0:
        return ""
    open_brace = text.find("{", start)
    if open_brace < 0:
        return ""
    depth = 0
    for index in range(open_brace, len(text)):
        if text[index] == "{":
            depth += 1
        elif text[index] == "}":
            depth -= 1
            if depth == 0:
                return text[open_brace + 1 : index]
    return ""


def main() -> int:
    rust = RUST.read_text(encoding="utf-8")
    dts = DTS.read_text(encoding="utf-8")
    problems: list[str] = []

    impl_block = block_after(rust, "#[napi]\nimpl MathwrightEngine")
    if not impl_block:
        problems.append("crates/mathwright-ohos/src/lib.rs is missing the MathwrightEngine impl block")
    rust_methods: set[str] = set()
    for js_name, name in re.findall(
        r'(?:#\[napi\(js_name\s*=\s*"([^"]+)"\)\]\s*)?pub\s+fn\s+([a-z0-9_]+)\s*\(',
        impl_block,
    ):
        if name != "new":
            rust_methods.add(js_name or camel(name))
    free_block = rust.split("\n#[napi]\n")[-1]
    rust_exports = {
        camel(name)
        for name in re.findall(r"pub\s+fn\s+([a-z0-9_]+)\s*\(", free_block)
    }

    class_block = block_after(dts, "export class MathwrightEngine")
    if not class_block:
        problems.append("ohos/index.d.ts is missing the MathwrightEngine class")
    dts_methods = {
        name
        for name in re.findall(r"^\s{2}([A-Za-z_$][A-Za-z0-9_$]*)\s*\(", class_block, flags=re.M)
        if name != "constructor"
    }
    dts_exports = set(re.findall(r"^export\s+function\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*\(", dts, flags=re.M))

    missing_methods = sorted(rust_methods - dts_methods)
    extra_methods = sorted(dts_methods - rust_methods)
    missing_exports = sorted(rust_exports - dts_exports)
    if missing_methods:
        problems.append(f"ohos/index.d.ts is missing native methods: {', '.join(missing_methods)}")
    if extra_methods:
        problems.append(f"ohos/index.d.ts declares methods without native exports: {', '.join(extra_methods)}")
    if missing_exports:
        problems.append(f"ohos/index.d.ts is missing native exports: {', '.join(missing_exports)}")

    if problems:
        print("\n".join(problems), file=sys.stderr)
        return 1
    print(
        f"ohos dts ok: {len(dts_methods)} methods and {len(dts_exports)} functions match"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())

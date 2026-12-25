#!/usr/bin/env python3
"""Check contract version constants against published JSON schema files."""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path


ROOT = Path(__file__).resolve().parent.parent
CONTRACT = ROOT / "crates/mathwright-contract/src/lib.rs"
SCHEMAS = ROOT / "website/assets/schemas"


def fail(message: str) -> None:
    print(f"check_versions: {message}", file=sys.stderr)
    raise SystemExit(1)


def parse_constants(source: str) -> dict[str, str | int]:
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
    block = re.search(r"pub const PUBLIC_SCHEMAS:.*?= &\[(.*?)\];", source, re.S)
    if not block:
        fail("cannot find PUBLIC_SCHEMAS in contract crate")
    entries: list[tuple[str, str]] = []
    for first, second in re.findall(r"\(([A-Z0-9_]+), \"([^\"]+)\"\)", block.group(1)):
        entries.append((first, second))
    return entries


def main() -> int:
    source = CONTRACT.read_text(encoding="utf-8")
    constants = parse_constants(source)
    expected = parse_public_schemas(source)
    if not expected:
        fail("PUBLIC_SCHEMAS is empty")

    seen_files: set[str] = set()
    for constant_name, filename in expected:
        if constant_name not in constants:
            fail(f"PUBLIC_SCHEMAS references unknown constant {constant_name}")
        wire = constants[constant_name]
        if not isinstance(wire, str):
            fail(f"{constant_name} is not a string")
        path = SCHEMAS / filename
        if not path.is_file():
            fail(f"missing schema file {path.relative_to(ROOT)} for {wire}")
        seen_files.add(filename)
        try:
            schema = json.loads(path.read_text(encoding="utf-8"))
        except json.JSONDecodeError as error:
            fail(f"{path.name} is not valid JSON: {error}")
        schema_id = schema.get("$id", "")
        if not schema_id.endswith(f"/reference/schemas/{filename}") and not schema_id.endswith(
            f"/docs/reference/schemas/{filename}"
        ):
            fail(f"{path.name} has unexpected $id {schema_id!r}")
        if schema.get("title", "").endswith("Mathwright ") and not schema.get("type"):
            fail(f"{path.name} has no schema type")
        properties = schema.get("properties", {})
        version_field = None
        for key in ("schema_version", "input_schema"):
            if key in properties and "const" in properties[key]:
                version_field = key
                break
        if version_field is None:
            if filename == "diagnostic-1.json" and wire in schema.get("description", ""):
                continue
            fail(f"{path.name} has no schema_version/input_schema const")
        if properties[version_field]["const"] != wire:
            fail(
                f"{path.name} const {properties[version_field]['const']!r} does not match {wire!r}"
            )
        if version_field not in schema.get("required", []):
            fail(f"{path.name} does not require {version_field}")

    actual_files = {path.name for path in SCHEMAS.glob("*.json")}
    missing_from_registry = sorted(actual_files - seen_files)
    if missing_from_registry:
        fail(
            "schema files are missing from PUBLIC_SCHEMAS: "
            + ", ".join(missing_from_registry)
        )

    if constants.get("TEX_INPUT_VERSION") != "tex/1":
        fail("TEX_INPUT_VERSION must be tex/1")
    if constants.get("SCENE_FORMAT_VERSION") != 1:
        fail("SCENE_FORMAT_VERSION must be 1")
    if constants.get("LAYOUT_VERSION") != 1:
        fail("LAYOUT_VERSION must be 1")
    if constants.get("C_ABI_VERSION") != 1:
        fail("C_ABI_VERSION must be 1")
    print(
        f"check_versions: {len(expected)} schemas and contract constants are consistent"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

#!/usr/bin/env python3
"""Check contract version constants against published JSON schema files."""

from __future__ import annotations

import json
import sys

from checklib import (
    ROOT,
    parse_contract_constants,
    parse_public_schemas,
    read_text,
    resolve_public_schemas,
)

CONTRACT = ROOT / "crates/mathwright-contract/src/lib.rs"
SCHEMAS = ROOT / "website/assets/schemas"


def fail(message: str) -> None:
    print(f"check_versions: {message}", file=sys.stderr)
    raise SystemExit(1)


def main() -> int:
    source = read_text(CONTRACT)
    constants = parse_contract_constants(source)
    try:
        entries = parse_public_schemas(source)
        resolved = resolve_public_schemas(constants, entries)
    except ValueError as error:
        fail(str(error))

    seen_files: set[str] = set()
    for wire, filename in resolved:
        path = SCHEMAS / filename
        if not path.is_file():
            fail(f"missing schema file {path.relative_to(ROOT)} for {wire}")
        seen_files.add(filename)
        try:
            schema = json.loads(read_text(path))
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
        f"check_versions: {len(resolved)} schemas and contract constants are consistent"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

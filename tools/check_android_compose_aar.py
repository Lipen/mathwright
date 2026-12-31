#!/usr/bin/env python3
"""Verify the optional Mathwright Compose AAR contents."""

from __future__ import annotations

import re
import sys
import zipfile
from pathlib import Path

from checklib import ROOT, read_text

AAR_DIR = ROOT / "android/mathwright-compose/build/outputs/aar"
CARGO_TOML = ROOT / "Cargo.toml"
EXPECTED_CLASSES = {
    "org/mathwright/android/compose/MathBlockKt.class",
    "org/mathwright/android/compose/MathTextKt.class",
    "org/mathwright/android/compose/MathEditorKt.class",
    "org/mathwright/android/compose/FormulaModelsKt.class",
}


def workspace_version() -> str:
    match = re.search(r'(?m)^version\s*=\s*"([^"]+)"', read_text(CARGO_TOML))
    if not match:
        raise SystemExit("Cannot read workspace version from Cargo.toml")
    return match.group(1)


def main() -> int:
    candidates = sorted(AAR_DIR.glob("*-release.aar"), key=lambda path: path.stat().st_mtime)
    if not candidates:
        print(f"No Compose release AAR found in {AAR_DIR}", file=sys.stderr)
        return 1
    aar = candidates[-1]
    problems: list[str] = []
    with zipfile.ZipFile(aar) as archive:
        names = set(archive.namelist())
        required_entries = {
            "AndroidManifest.xml",
            "classes.jar",
            "README.md",
            "LICENSE-MIT",
            "LICENSE-APACHE",
            "META-INF/mathwright-version.properties",
        }
        for required in sorted(required_entries - names):
            problems.append(f"missing archive entry: {required}")
        jni_entries = sorted(name for name in names if name.startswith("jni/"))
        if jni_entries:
            problems.append(f"Compose AAR must not bundle JNI libraries: {', '.join(jni_entries)}")
        if "README.md" in names:
            readme = archive.read("README.md").decode("utf-8", errors="replace")
            if "Mathwright Compose host" not in readme:
                problems.append("README.md does not describe the Mathwright Compose host")
        if "META-INF/mathwright-version.properties" in names:
            metadata = dict(
                line.split("=", 1)
                for line in archive.read("META-INF/mathwright-version.properties")
                .decode("utf-8")
                .splitlines()
                if "=" in line
            )
            version = workspace_version()
            if metadata.get("version") != version:
                problems.append(
                    f"metadata version = {metadata.get('version')}, workspace version = {version}"
                )
        if "classes.jar" in names:
            import io

            with zipfile.ZipFile(io.BytesIO(archive.read("classes.jar"))) as classes:
                class_names = set(classes.namelist())
                for expected in sorted(EXPECTED_CLASSES):
                    if expected not in class_names:
                        problems.append(f"classes.jar is missing {expected}")
    if problems:
        print("\n".join(problems), file=sys.stderr)
        return 1
    print(f"android compose aar ok: {aar} size={aar.stat().st_size}")
    return 0


if __name__ == "__main__":
    sys.exit(main())

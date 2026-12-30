#!/usr/bin/env python3
"""Verify the optional Mathwright Compose AAR contents."""

from __future__ import annotations

import sys
import zipfile
from pathlib import Path

from checklib import ROOT

AAR_DIR = ROOT / "android/mathwright-compose/build/outputs/aar"
EXPECTED_CLASSES = {
    "org/mathwright/android/compose/MathBlockKt.class",
    "org/mathwright/android/compose/MathTextKt.class",
    "org/mathwright/android/compose/MathEditorKt.class",
    "org/mathwright/android/compose/FormulaModelsKt.class",
}


def main() -> int:
    candidates = sorted(AAR_DIR.glob("*-release.aar"), key=lambda path: path.stat().st_mtime)
    if not candidates:
        print(f"No Compose release AAR found in {AAR_DIR}", file=sys.stderr)
        return 1
    aar = candidates[-1]
    problems: list[str] = []
    with zipfile.ZipFile(aar) as archive:
        names = set(archive.namelist())
        for required in ("AndroidManifest.xml", "classes.jar"):
            if required not in names:
                problems.append(f"missing archive entry: {required}")
        jni_entries = sorted(name for name in names if name.startswith("jni/"))
        if jni_entries:
            problems.append(f"Compose AAR must not bundle JNI libraries: {', '.join(jni_entries)}")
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

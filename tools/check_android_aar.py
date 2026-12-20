#!/usr/bin/env python3
"""Verify the Mathwright Android AAR contents, ABI libraries and version metadata."""

from __future__ import annotations

import re
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
AAR_DIR = ROOT / "android/mathwright/build/outputs/aar"
CARGO_TOML = ROOT / "Cargo.toml"

EXPECTED_ABIS = {"arm64-v8a": 183, "x86_64": 62}
EXPECTED_CLASSES = {
    "org/mathwright/android/MathwrightEngine.class",
    "org/mathwright/android/MathwrightScene.class",
    "org/mathwright/android/MathwrightException.class",
    "org/mathwright/android/MathwrightLoadException.class",
    "org/mathwright/android/ErrorCode.class",
    "org/mathwright/android/Capabilities.class",
    "org/mathwright/android/RenderOptions.class",
    "org/mathwright/android/LayoutOptions.class",
    "org/mathwright/android/EngineOptions.class",
    "org/mathwright/android/Limits.class",
    "org/mathwright/android/RgbaImage.class",
    "org/mathwright/android/BitmapHelper.class",
    "org/mathwright/android/FontLoader.class",
    "org/mathwright/android/SceneMetrics.class",
    "org/mathwright/android/SceneFormat.class",
    "org/mathwright/android/NativeBridge.class",
    "org/mathwright/android/NativeFailure.class",
    "org/mathwright/android/NativeErrors.class",
}
EXPECTED_SYMBOLS = {
    "Java_org_mathwright_android_NativeBridge_createEngine",
    "Java_org_mathwright_android_NativeBridge_layout",
    "Java_org_mathwright_android_NativeBridge_renderRgba",
    "mw_engine_create",
    "mw_engine_layout",
    "mw_render_rgba",
}


def workspace_version() -> str:
    text = CARGO_TOML.read_text(encoding="utf-8")
    match = re.search(r'(?m)^version\s*=\s*"([^"]+)"', text)
    if not match:
        raise SystemExit("Cannot read workspace version from Cargo.toml")
    return match.group(1)


def find_aar(args: list[str]) -> Path:
    if args:
        return Path(args[0])
    candidates = sorted(AAR_DIR.glob("*-release.aar"), key=lambda path: path.stat().st_mtime)
    if not candidates:
        raise SystemExit(f"No release AAR found in {AAR_DIR}")
    return candidates[-1]


def main() -> int:
    aar = find_aar(sys.argv[1:])
    if not aar.is_file():
        print(f"AAR not found: {aar}", file=sys.stderr)
        return 1
    version = workspace_version()
    problems: list[str] = []

    with zipfile.ZipFile(aar) as archive:
        names = set(archive.namelist())
        required = {
            "AndroidManifest.xml",
            "classes.jar",
            "README.md",
            "LICENSE-MIT",
            "LICENSE-APACHE",
            "META-INF/mathwright-version.properties",
        }
        required |= {f"jni/{abi}/libmathwright_ffi.so" for abi in EXPECTED_ABIS}
        missing = sorted(required - names)
        if missing:
            problems.append(f"AAR is missing entries: {', '.join(missing)}")

        jni_entries = sorted(
            name for name in names if name.startswith("jni/") and not name.endswith("/")
        )
        expected_jni = sorted(f"jni/{abi}/libmathwright_ffi.so" for abi in EXPECTED_ABIS)
        if jni_entries != expected_jni:
            problems.append(
                f"AAR JNI entries = {jni_entries}, expected {expected_jni}"
            )

        manifest = archive.read("AndroidManifest.xml")
        if b"uses-permission" in manifest or b"android.permission.INTERNET" in manifest:
            problems.append("AAR manifest must not request permissions, especially INTERNET")

        readme = archive.read("README.md").decode("utf-8", errors="replace")
        if "Mathwright Android host" not in readme:
            problems.append("AAR README.md does not describe the Mathwright Android host")

        metadata_text = archive.read("META-INF/mathwright-version.properties").decode("utf-8")
        metadata = dict(
            line.split("=", 1)
            for line in metadata_text.splitlines()
            if "=" in line
        )
        if metadata.get("version") != version:
            problems.append(
                f"AAR metadata version = {metadata.get('version')}, workspace version = {version}"
            )
        if metadata.get("abiVersion") != "1":
            problems.append(f"AAR metadata abiVersion = {metadata.get('abiVersion')}, expected 1")
        expected_abis = ",".join(EXPECTED_ABIS)
        if metadata.get("abis") != expected_abis:
            problems.append(
                f"AAR metadata abis = {metadata.get('abis')}, expected {expected_abis}"
            )

        with zipfile.ZipFile(archive.open("classes.jar")) as classes:
            class_names = set(classes.namelist())
        missing_classes = sorted(EXPECTED_CLASSES - class_names)
        if missing_classes:
            problems.append(f"classes.jar is missing classes: {', '.join(missing_classes)}")

        for abi, machine in EXPECTED_ABIS.items():
            payload = archive.read(f"jni/{abi}/libmathwright_ffi.so")
            if payload[:4] != b"\x7fELF":
                problems.append(f"jni/{abi}/libmathwright_ffi.so is not an ELF library")
                continue
            if payload[4] != 2:
                problems.append(f"jni/{abi}/libmathwright_ffi.so is not a 64-bit ELF library")
            actual_machine = int.from_bytes(payload[18:20], "little")
            if actual_machine != machine:
                problems.append(
                    f"jni/{abi}/libmathwright_ffi.so ELF machine = {actual_machine}, expected {machine}"
                )
            for symbol in sorted(EXPECTED_SYMBOLS):
                if symbol.encode("ascii") not in payload:
                    problems.append(f"jni/{abi}/libmathwright_ffi.so is missing symbol {symbol}")

        size = aar.stat().st_size
        total_classes = len(class_names)

    if problems:
        print("\n".join(problems), file=sys.stderr)
        return 1
    print(
        f"android aar ok: {aar} version={version} size={size} classes={total_classes} "
        f"abis={','.join(EXPECTED_ABIS)}"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())

#!/usr/bin/env python3
"""Stage and archive a prebuilt Mathwright C ABI package."""
from __future__ import annotations

import argparse
import gzip
import hashlib
import os
import re
import shutil
import sys
import tarfile
import tempfile
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

PLATFORMS = {
    "linux-x64": {
        "library": "libmathwright_ffi.so",
        "versioned_so": True,
        "archive": "tar.gz",
        "unix": True,
        "libs_private": "-lm -ldl -pthread",
    },
    "linux-arm64": {
        "library": "libmathwright_ffi.so",
        "versioned_so": True,
        "archive": "tar.gz",
        "unix": True,
        "libs_private": "-lm -ldl -pthread",
    },
    "windows-x64": {
        "library": "mathwright_ffi.dll",
        "import_library": "mathwright_ffi.lib",
        "archive": "zip",
        "unix": False,
        "libs_private": "",
    },
    "macos-x64": {
        "library": "libmathwright_ffi.dylib",
        "archive": "tar.gz",
        "unix": True,
        "libs_private": "",
    },
    "macos-arm64": {
        "library": "libmathwright_ffi.dylib",
        "archive": "tar.gz",
        "unix": True,
        "libs_private": "",
    },
    "ohos-arm64": {
        "library": "libmathwright_ffi.so",
        "archive": "tar.gz",
        "unix": True,
        "libs_private": "-lm -ldl -pthread",
    },
    "ohos-x64": {
        "library": "libmathwright_ffi.so",
        "archive": "tar.gz",
        "unix": True,
        "libs_private": "-lm -ldl -pthread",
    },
}


def workspace_version(root: Path) -> str:
    text = (root / "Cargo.toml").read_text(encoding="utf-8")
    match = re.search(r'(?m)^version\s*=\s*"([^"]+)"', text)
    if not match:
        raise SystemExit("cannot read workspace version from Cargo.toml")
    return match.group(1)


def parse_args(argv: list[str]) -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--platform", required=True, choices=sorted(PLATFORMS))
    parser.add_argument("--lib-dir", type=Path, required=True, help="Directory containing built C ABI libraries")
    parser.add_argument("--library", type=Path, help="Override path to the shared library")
    parser.add_argument("--import-lib", type=Path, help="Windows import library path")
    parser.add_argument("--out-dir", type=Path, required=True)
    parser.add_argument("--version", help="Package version, defaults to workspace version")
    return parser.parse_args(argv)


def copy_file(source: Path, destination: Path) -> None:
    if not source.is_file():
        raise SystemExit(f"missing required file: {source}")
    destination.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(source, destination)


def normalize_mode(path: Path) -> int:
    return 0o755 if os.access(path, os.X_OK) else 0o644


def write_tar(archive: Path, stage_root: Path, top_name: str) -> None:
    with archive.open("wb") as raw:
        with gzip.GzipFile(filename="", mode="wb", fileobj=raw, mtime=0) as gzipped:
            with tarfile.open(fileobj=gzipped, mode="w", format=tarfile.PAX_FORMAT) as tar:
                for path in sorted(stage_root.rglob("*")):
                    arcname = f"{top_name}/{path.relative_to(stage_root).as_posix()}"
                    if path.is_symlink():
                        info = tarfile.TarInfo(arcname)
                        info.type = tarfile.SYMTYPE
                        info.linkname = os.readlink(path)
                        info.uid = 0
                        info.gid = 0
                        info.uname = ""
                        info.gname = ""
                        info.mtime = 0
                        info.mode = 0o777
                        tar.addfile(info)
                        continue
                    if not path.is_file():
                        continue
                    info = tar.gettarinfo(str(path), arcname=arcname)
                    info.uid = 0
                    info.gid = 0
                    info.uname = ""
                    info.gname = ""
                    info.mtime = 0
                    info.mode = normalize_mode(path)
                    with path.open("rb") as handle:
                        tar.addfile(info, handle)


def write_zip(archive: Path, stage_root: Path, top_name: str) -> None:
    with zipfile.ZipFile(archive, "w", compression=zipfile.ZIP_DEFLATED) as archive_file:
        for path in sorted(stage_root.rglob("*")):
            if not path.is_file():
                continue
            arcname = f"{top_name}/{path.relative_to(stage_root).as_posix()}"
            info = zipfile.ZipInfo(arcname, date_time=(1980, 1, 1, 0, 0, 0))
            info.compress_type = zipfile.ZIP_DEFLATED
            info.external_attr = (normalize_mode(path) << 16)
            archive_file.writestr(info, path.read_bytes())


def main(argv: list[str]) -> int:
    args = parse_args(argv)
    root = ROOT
    platform = PLATFORMS[args.platform]
    version = args.version or workspace_version(root)
    if not re.fullmatch(r"[0-9A-Za-z._+-]+", version):
        raise SystemExit(f"invalid version string: {version!r}")

    lib_dir = args.lib_dir.resolve()
    library = args.library.resolve() if args.library else lib_dir / platform["library"]
    if not library.is_file():
        raise SystemExit(f"missing shared library: {library}")

    import_library: Path | None = None
    if args.platform == "windows-x64":
        if args.import_lib:
            import_library = args.import_lib.resolve()
        else:
            for candidate in (
                lib_dir / "mathwright_ffi.dll.lib",
                lib_dir / "mathwright_ffi.lib",
            ):
                if candidate.is_file():
                    import_library = candidate
                    break
        if import_library is None or not import_library.is_file():
            raise SystemExit("missing Windows import library (expected mathwright_ffi.dll.lib or mathwright_ffi.lib)")

    out_dir = args.out_dir.resolve()
    out_dir.mkdir(parents=True, exist_ok=True)
    top_name = f"mathwright-{version}-{args.platform}"
    archive_name = f"{top_name}.{platform['archive']}"
    archive = out_dir / archive_name
    if archive.exists():
        archive.unlink()

    with tempfile.TemporaryDirectory(dir=out_dir, prefix=".stage-") as temporary:
        stage_root = Path(temporary) / top_name
        stage_root.mkdir(parents=True)

        copy_file(root / "include/mathwright.h", stage_root / "include/mathwright.h")
        copy_file(root / "cpp/include/mathwright.hpp", stage_root / "include/mathwright.hpp")

        if args.platform == "windows-x64":
            runtime_dest = stage_root / "bin/mathwright_ffi.dll"
            import_dest = stage_root / "lib/mathwright_ffi.lib"
            copy_file(library, runtime_dest)
            copy_file(import_library, import_dest)
        elif platform.get("versioned_so"):
            versioned_name = "libmathwright_ffi.so.1"
            copy_file(library, stage_root / "lib" / versioned_name)
            (stage_root / "lib" / "libmathwright_ffi.so").symlink_to(versioned_name)
        else:
            copy_file(library, stage_root / "lib" / platform["library"])

        copy_file(
            root / "cpp/cmake/MathwrightConfig.cmake",
            stage_root / "lib/cmake/Mathwright/MathwrightConfig.cmake",
        )
        version_source = (root / "cpp/cmake/MathwrightConfigVersion.cmake").read_text(encoding="utf-8")
        placeholder = 'set(PACKAGE_VERSION "0.0.0")'
        if placeholder not in version_source:
            raise SystemExit("MathwrightConfigVersion.cmake is missing the PACKAGE_VERSION placeholder")
        version_target = stage_root / "lib/cmake/Mathwright/MathwrightConfigVersion.cmake"
        version_target.parent.mkdir(parents=True, exist_ok=True)
        version_target.write_text(
            version_source.replace(placeholder, f'set(PACKAGE_VERSION "{version}")', 1),
            encoding="utf-8",
        )

        pc_source = (root / "cpp/pkgconfig/mathwright.pc.in").read_text(encoding="utf-8")
        pc_target = stage_root / "lib/pkgconfig/mathwright.pc"
        pc_target.parent.mkdir(parents=True, exist_ok=True)
        pc_target.write_text(
            pc_source.replace("@VERSION@", version).replace("@LIBS_PRIVATE@", platform["libs_private"]),
            encoding="utf-8",
        )

        copy_file(root / "fonts/latinmodern-math.otf", stage_root / "share/mathwright/fonts/latinmodern-math.otf")
        copy_file(root / "fonts/lmroman10-regular.otf", stage_root / "share/mathwright/fonts/lmroman10-regular.otf")
        copy_file(root / "fonts/PROVENANCE.md", stage_root / "share/mathwright/fonts/PROVENANCE.md")
        copy_file(root / "fonts/GUST-FONT-LICENSE.txt", stage_root / "share/mathwright/licenses/GUST-FONT-LICENSE.txt")
        copy_file(root / "LICENSE-MIT", stage_root / "share/mathwright/licenses/LICENSE-MIT")
        copy_file(root / "LICENSE-APACHE", stage_root / "share/mathwright/licenses/LICENSE-APACHE")

        if platform["archive"] == "zip":
            write_zip(archive, stage_root, top_name)
        else:
            write_tar(archive, stage_root, top_name)

    digest = hashlib.sha256(archive.read_bytes()).hexdigest()
    checksum = out_dir / f"{archive_name}.sha256"
    checksum.write_text(f"{digest}  {archive_name}\n", encoding="utf-8")
    print(f"package: {archive}")
    print(f"sha256: {digest}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

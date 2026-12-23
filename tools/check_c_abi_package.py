#!/usr/bin/env python3
"""Extract a prebuilt Mathwright archive and build its C++ smoke consumer."""
from __future__ import annotations

import argparse
import os
import shutil
import subprocess
import sys
import tarfile
import tempfile
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def parse_args(argv: list[str]) -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path)
    parser.add_argument("--work-dir", type=Path)
    parser.add_argument("--test-dir", type=Path, default=ROOT / "cpp" / "tests")
    parser.add_argument("--meson", action="store_true", help="Also build and run the Meson smoke project")
    return parser.parse_args(argv)


def safe_extract(archive: Path, destination: Path) -> None:
    destination.mkdir(parents=True, exist_ok=True)
    if archive.suffix == ".zip":
        with zipfile.ZipFile(archive) as archive_file:
            for name in archive_file.namelist():
                target = (destination / name).resolve()
                if destination.resolve() not in target.parents and target != destination.resolve():
                    raise SystemExit(f"unsafe archive member: {name}")
            archive_file.extractall(destination)
        return
    with tarfile.open(archive, "r:*") as archive_file:
        for member in archive_file.getmembers():
            target = (destination / member.name).resolve()
            if destination.resolve() not in target.parents and target != destination.resolve():
                raise SystemExit(f"unsafe archive member: {member.name}")
        try:
            archive_file.extractall(destination, filter="data")
        except TypeError:
            archive_file.extractall(destination)


def required_paths(prefix: Path) -> list[Path]:
    paths = [
        prefix / "include/mathwright.h",
        prefix / "include/mathwright.hpp",
        prefix / "lib/cmake/Mathwright/MathwrightConfig.cmake",
        prefix / "lib/cmake/Mathwright/MathwrightConfigVersion.cmake",
        prefix / "lib/pkgconfig/mathwright.pc",
        prefix / "share/mathwright/fonts/latinmodern-math.otf",
        prefix / "share/mathwright/fonts/lmroman10-regular.otf",
        prefix / "share/mathwright/fonts/PROVENANCE.md",
        prefix / "share/mathwright/licenses/LICENSE-MIT",
        prefix / "share/mathwright/licenses/LICENSE-APACHE",
        prefix / "share/mathwright/licenses/GUST-FONT-LICENSE.txt",
    ]
    if (prefix / "bin/mathwright_ffi.dll").is_file():
        paths.append(prefix / "bin/mathwright_ffi.dll")
        paths.append(prefix / "lib/mathwright_ffi.lib")
    elif (prefix / "lib/libmathwright_ffi.dylib").is_file():
        paths.append(prefix / "lib/libmathwright_ffi.dylib")
    elif (prefix / "lib/libmathwright_ffi.so.1").is_file():
        paths.append(prefix / "lib/libmathwright_ffi.so.1")
        paths.append(prefix / "lib/libmathwright_ffi.so")
    else:
        paths.append(prefix / "lib/libmathwright_ffi.so")
    return paths


def check_macos_install_name(prefix: Path) -> None:
    dylib = prefix / "lib/libmathwright_ffi.dylib"
    if not dylib.is_file():
        return
    otool = shutil.which("otool")
    if otool is None:
        return
    completed = subprocess.run([otool, "-D", str(dylib)], capture_output=True, text=True)
    if completed.returncode != 0:
        raise SystemExit(f"otool -D failed for {dylib}: {completed.stderr.strip()}")
    lines = [line.strip() for line in completed.stdout.splitlines() if line.strip()]
    install_name = lines[1] if len(lines) > 1 else ""
    if not install_name.startswith("@rpath/"):
        raise SystemExit(f"dylib install_name must start with @rpath/, got {install_name!r}")


def check_macos_linkage(executable: Path) -> None:
    otool = shutil.which("otool")
    if otool is None:
        return
    completed = subprocess.run([otool, "-L", str(executable)], capture_output=True, text=True)
    if completed.returncode != 0:
        raise SystemExit(f"otool -L failed for {executable}: {completed.stderr.strip()}")
    if "@rpath/libmathwright_ffi.dylib" not in completed.stdout:
        raise SystemExit(f"consumer does not reference @rpath/libmathwright_ffi.dylib:\n{completed.stdout}")


def check_linux_linkage(executable: Path, prefix: Path) -> None:
    if not ((prefix / "lib/libmathwright_ffi.so").exists() or (prefix / "lib/libmathwright_ffi.so.1").exists()):
        return
    readelf = shutil.which("readelf")
    if readelf is None:
        return
    completed = subprocess.run([readelf, "-d", str(executable)], capture_output=True, text=True)
    if completed.returncode != 0:
        raise SystemExit(f"readelf -d failed for {executable}: {completed.stderr.strip()}")
    needed = [
        line.split("[", 1)[1].split("]", 1)[0]
        for line in completed.stdout.splitlines()
        if "(NEEDED)" in line and "mathwright" in line
    ]
    expected = (
        "libmathwright_ffi.so.1"
        if (prefix / "lib/libmathwright_ffi.so.1").is_file()
        else "libmathwright_ffi.so"
    )
    if needed != [expected]:
        raise SystemExit(f"consumer NEEDED must be [{expected}], got {needed}")
    if any(value.startswith("/") for value in needed):
        raise SystemExit(f"consumer embeds an absolute Mathwright library path: {needed}")


def environment(prefix: Path, extra: dict[str, str] | None = None) -> dict[str, str]:
    env = os.environ.copy()
    runtime_dirs = [str(prefix / "bin"), str(prefix / "lib")]
    env["PATH"] = os.pathsep.join(runtime_dirs + [env.get("PATH", "")])
    for name in ("LD_LIBRARY_PATH", "DYLD_LIBRARY_PATH"):
        env[name] = os.pathsep.join(runtime_dirs + [env.get(name, "")])
    if extra:
        env.update(extra)
    return env


def run(command: list[str], env: dict[str, str], cwd: Path | None = None) -> None:
    print("+", " ".join(command), flush=True)
    completed = subprocess.run(command, env=env, cwd=cwd)
    if completed.returncode != 0:
        raise SystemExit(f"command failed with exit code {completed.returncode}: {' '.join(command)}")


def find_executable(build_dir: Path, name: str) -> Path:
    candidates = sorted(
        path
        for path in build_dir.rglob("*")
        if path.is_file() and path.name in (name, f"{name}.exe")
    )
    if not candidates:
        raise SystemExit(f"smoke executable not found under {build_dir}")
    return candidates[0]


def check_cmake(prefix: Path, tests: Path, work: Path) -> None:
    build = work / "cmake-build"
    env = environment(prefix)
    configure = [
        "cmake",
        "-S",
        str(tests),
        "-B",
        str(build),
        "-DCMAKE_BUILD_TYPE=Release",
        f"-DCMAKE_PREFIX_PATH={prefix}",
    ]
    if (prefix / "lib/libmathwright_ffi.dylib").is_file():
        configure.append(f"-DCMAKE_BUILD_RPATH={prefix / 'lib'}")
    run(configure, env)
    run(["cmake", "--build", str(build), "--config", "Release"], env)
    executable = find_executable(build, "mathwright_cpp_smoke")
    check_macos_linkage(executable)
    check_linux_linkage(executable, prefix)
    run([str(executable), str(prefix / "share/mathwright/fonts/latinmodern-math.otf")], env)


def check_meson(prefix: Path, tests: Path, work: Path) -> None:
    build = work / "meson-build"
    pkg_config_path = str(prefix / "lib/pkgconfig")
    existing = os.environ.get("PKG_CONFIG_PATH", "")
    if existing:
        pkg_config_path = os.pathsep.join([pkg_config_path, existing])
    env = environment(prefix, {"PKG_CONFIG_PATH": pkg_config_path})
    run(["meson", "setup", str(build), str(tests)], env)
    run(["meson", "compile", "-C", str(build)], env)
    executable = find_executable(build, "mathwright_cpp_smoke")
    run([str(executable), str(prefix / "share/mathwright/fonts/latinmodern-math.otf")], env)


def main(argv: list[str]) -> int:
    args = parse_args(argv)
    archive = args.archive.resolve()
    if not archive.is_file():
        raise SystemExit(f"missing archive: {archive}")
    tests = args.test_dir.resolve()
    temporary: tempfile.TemporaryDirectory[str] | None = None
    if args.work_dir is None:
        temporary = tempfile.TemporaryDirectory(prefix="mathwright-package-check-")
        work = Path(temporary.name)
    else:
        work = args.work_dir.resolve()
        if work.exists():
            shutil.rmtree(work)
        work.mkdir(parents=True)
    try:
        extract = work / "extract"
        safe_extract(archive, extract)
        entries = [entry for entry in extract.iterdir() if entry.is_dir()]
        if len(entries) != 1:
            raise SystemExit(f"expected one top-level archive directory, found {len(entries)}")
        prefix = entries[0]
        missing = [path for path in required_paths(prefix) if not path.is_file()]
        if missing:
            raise SystemExit("archive is missing required files: " + ", ".join(str(path) for path in missing))
        check_macos_install_name(prefix)
        so_link = prefix / "lib/libmathwright_ffi.so"
        so_versioned = prefix / "lib/libmathwright_ffi.so.1"
        if so_versioned.is_file():
            if not so_link.exists() or so_link.resolve() != so_versioned.resolve():
                raise SystemExit("Linux package must ship libmathwright_ffi.so symlink to libmathwright_ffi.so.1")
        check_cmake(prefix, tests, work)
        if args.meson:
            check_meson(prefix, tests, work)
        print(f"package-check: ok ({archive.name})")
        return 0
    finally:
        if temporary is not None:
            temporary.cleanup()


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

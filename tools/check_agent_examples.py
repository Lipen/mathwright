#!/usr/bin/env python3
"""Run documented agent workflow examples and validate their JSON envelopes."""

from __future__ import annotations

import json
import shutil
import subprocess
import sys
from pathlib import Path

from checklib import ROOT, read_text

DOCS = [
    ROOT / "website/src/content/docs/docs/how-to/use-mathwright-from-agents.md",
    ROOT / "website/src/content/docs/docs/reference/agent-surface.md",
]
SCHEMAS = ROOT / "website/assets/schemas"


def fail(message: str) -> None:
    print(f"check_agent_examples: {message}", file=sys.stderr)
    raise SystemExit(1)


def run(binary: Path, args: list[str], expected_code: int = 0) -> dict:
    result = subprocess.run(
        [str(binary), *args],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=False,
    )
    if result.returncode != expected_code:
        fail(
            f"command {args!r} exited {result.returncode}, expected {expected_code}\n"
            f"stdout: {result.stdout}\nstderr: {result.stderr}"
        )
    try:
        payload = json.loads(result.stdout)
    except json.JSONDecodeError as error:
        fail(f"command {args!r} did not emit JSON: {error}\n{result.stdout}")
    if payload.get("schema_version") != "agent-response/1":
        fail(f"command {args!r} used an unexpected schema version")
    if payload.get("ok") is not (expected_code == 0):
        fail(f"command {args!r} emitted ok={payload.get('ok')}")
    return payload


def check_artifact(artifact: dict) -> None:
    for field in ("kind", "format", "size", "sha256", "engine_version"):
        if field not in artifact:
            fail(f"artifact is missing {field}")
    if len(artifact["sha256"]) != 64:
        fail("artifact sha256 is not a SHA-256 hex string")


def main() -> int:
    binary = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "target/debug/mathwright"
    if not binary.is_absolute():
        binary = ROOT / binary
    if not binary.exists():
        fail(f"missing CLI binary at {binary}, run cargo build -p mathwright-cli")

    for path in DOCS:
        text = read_text(path)
        for phrase in (
            "agent-response/1",
            "mathwright",
        ):
            if phrase not in text:
                fail(f"{path} no longer documents {phrase!r}")
    agent_doc = read_text(DOCS[0])
    for command in (
        "mathwright version --json",
        "mathwright capabilities --json",
        "mathwright parse",
        "mathwright validate",
        "mathwright inspect",
        "mathwright measure",
        "mathwright render",
        "mathwright export",
        "mathwright speech",
        "mathwright hash",
        "mathwright verify",
        "mathwright-mcp",
    ):
        if command not in agent_doc:
            fail(f"agent guide no longer contains {command!r}")

    version = run(binary, ["version", "--json"])
    if not version["result"].get("build_hash"):
        fail("version output omitted build_hash")
    run(binary, ["capabilities", "--json"])

    parsed = run(binary, ["parse", r"\frac{a+b}{c}", "--json"])
    if parsed["result"]["document"]["schema_version"] != "math-ir/1":
        fail("parse did not return canonical Math IR")
    run(binary, ["validate", r"\frac{a+b}{c}", "--json"])

    invalid = run(binary, ["parse", r"\frac{", "--json"], expected_code=1)
    if invalid["diagnostics"][0]["code"] != "parse":
        fail("invalid parse did not return a parse diagnostic")
    if invalid["diagnostics"][0]["span"]["start"] != 5:
        fail("invalid parse diagnostic omitted the source offset")

    limited = run(
        binary,
        ["parse", "x+y+z", "--json", "--max-input-bytes", "4"],
        expected_code=1,
    )
    diagnostic = limited["diagnostics"][0]
    details = diagnostic.get("details")
    if not isinstance(details, dict):
        fail("resource limit diagnostic omitted structured details")
    if details.get("actual") != 5 or details.get("limit") != 4:
        fail("resource limit diagnostic did not include typed limit and actual")
    if details.get("limit_name") != "input_bytes":
        fail("resource limit diagnostic omitted typed limit_name")

    run(
        binary,
        [
            "inspect",
            r"\frac{a+b}{c}",
            "--json",
            "--section",
            "model,diagnostics",
            "--depth",
            "2",
            "--limit",
            "20",
        ],
    )
    measured = run(binary, ["measure", r"\frac{a+b}{c}", "--json", "--size", "24"])
    if measured["result"]["units"] != "em" or measured["result"]["pixels"]["units"] != "px":
        fail("measure output omitted explicit em and px units")

    exported = run(binary, ["export", r"\frac{a+b}{c}", "--to", "tex", "--json"])
    if exported["result"]["format"] != "tex" or not exported["result"]["text"]:
        fail("export did not return TeX text")
    exported_unicode = run(
        binary, ["export", "(x+y)", "--from", "tex", "--to", "unicodemath", "--json"]
    )
    if exported_unicode["result"]["format"] != "unicodemath":
        fail("export did not return UnicodeMath text")
    if not exported_unicode["result"]["losses"]:
        fail("UnicodeMath export did not report explicit losses")
    exported_omml = run(
        binary, ["export", r"\frac{a+b}{c}", "--to", "omml", "--display", "--json"]
    )
    if exported_omml["result"]["format"] != "omml" or not exported_omml[
        "result"
    ]["text"].startswith("<m:oMathPara "):
        fail("export did not return display OMML")
    if exported_omml["result"]["losses"]:
        fail("clean OMML export reported unexpected losses")

    spoken = run(binary, ["speech", r"\frac{a+b}{c}", "--json"])
    if spoken["result"]["document"]["schema_version"] != "speech/1":
        fail("speech did not return a speech/1 plan")
    if spoken["result"]["text"] != "the fraction with numerator a plus b and denominator c":
        fail("speech did not return basic English text")

    demo = ROOT / "target/agent-demo"
    if demo.exists():
        shutil.rmtree(demo)
    demo.mkdir(parents=True)
    svg = demo / "formula.svg"
    png = demo / "formula.png"
    rendered = run(
        binary,
        [
            "render",
            r"\frac{a+b}{c}",
            "--display",
            "--size",
            "32",
            "--json",
            "--svg",
            str(svg),
            "--png",
            str(png),
        ],
    )
    artifacts = rendered["artifacts"]
    if [artifact["kind"] for artifact in artifacts] != ["svg", "png"]:
        fail("render did not report svg and png artifacts")
    for artifact in artifacts:
        check_artifact(artifact)
    if artifacts[0]["size"] != svg.stat().st_size:
        fail("svg artifact size does not match written file")

    hashed = run(
        binary,
        [
            "hash",
            r"\frac{a+b}{c}",
            "--display",
            "--size",
            "32",
            "--artifact",
            "svg",
            "--json",
        ],
    )
    if hashed["result"]["sha256"] != artifacts[0]["sha256"]:
        fail("hash command disagrees with render artifact hash")

    run(
        binary,
        ["verify", "--file", "tests/corpus/002_fraction_sqrt.tex", "--json"],
    )
    run(binary, ["verify", "--corpus", "--json"])

    schemas = sorted(SCHEMAS.glob("*.json"))
    if not schemas:
        fail("no published JSON schemas found")
    for path in schemas:
        schema = json.loads(read_text(path))
        if "$schema" not in schema or "$id" not in schema:
            fail(f"schema {path.name} is missing $schema or $id")

    shutil.rmtree(demo, ignore_errors=True)
    print(f"agent examples ok: {len(schemas)} schemas checked")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

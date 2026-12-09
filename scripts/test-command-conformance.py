#!/usr/bin/env python3
"""Static contracts for the command-conformance harness.

This does **not** run the browser lane (that needs the built web bundle,
Playwright and a display). It proves the lane is well-formed and cannot silently
degrade into a system-screenshot harness:

* the spec loader accepts every checked-in spec and `--list-json` enumerates
  them without Playwright;
* every requirement carries an official Autodesk URL, a doc sentence and a
  declared check kind;
* the harness code mentions no system screenshot tool (the project contract is
  `page.screenshot` of the page's own canvas);
* the generated status page exists and names its run/evidence boundary.

Run: python3 scripts/test-command-conformance.py
"""

from __future__ import annotations

import json
import os
import pathlib
import re
import shutil
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
HARNESS = ROOT / "scripts" / "command-conformance.cjs"
LIB = ROOT / "scripts" / "lib" / "command-conformance"
SPECS = ROOT / "docs" / "command-conformance" / "specs"
DOC = ROOT / "docs" / "command-conformance" / "README.md"
STATUS = ROOT / "docs" / "command-conformance" / "status.md"

FAILURES: list[str] = []


def check(condition: bool, detail: str) -> None:
    if not condition:
        FAILURES.append(detail)


def main() -> int:
    node = shutil.which("node")
    check(node is not None, "node is required to load the specs")
    if node is None:
        print_failures()
        return 1

    for path in [HARNESS, *sorted(LIB.glob("*.cjs"))]:
        result = subprocess.run([node, "--check", str(path)], capture_output=True, text=True)
        check(result.returncode == 0, f"{path.relative_to(ROOT)} does not parse: {result.stderr.strip()}")

    listing = subprocess.run(
        [node, str(HARNESS), "--list-json"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        env=os.environ.copy(),
    )
    check(listing.returncode == 0, f"--list-json failed: {listing.stderr.strip()}")
    specs = json.loads(listing.stdout) if listing.returncode == 0 else []

    by_id = {spec["id"]: spec for spec in specs}
    for required in ("LINE", "CIRCLE"):
        check(required in by_id, f"{required} spec is missing")
    for spec in specs:
        check(spec["official"]["url"].startswith("https://help.autodesk.com/"),
              f"{spec['id']}: official URL is not an Autodesk help URL")
        check(len(spec["requirements"]) >= 8,
              f"{spec['id']}: expected at least 8 requirements, got {len(spec['requirements'])}")
        check(len({item["id"] for item in spec["requirements"]}) == len(spec["requirements"]),
              f"{spec['id']}: duplicate requirement ids")
        for requirement in spec["requirements"]:
            for key in ("id", "title", "doc", "check"):
                check(bool(requirement.get(key)), f"{spec['id']}.{requirement.get('id')}: missing {key}")

    spec_files = sorted(SPECS.glob("*.json"))
    check(len(spec_files) >= 2, f"expected at least two spec files, got {len(spec_files)}")

    code = "\n".join(path.read_text(encoding="utf-8") for path in [HARNESS, *sorted(LIB.glob("*.cjs"))])
    forbidden = {
        "gnome-screenshot": r"gnome-screenshot",
        "grim": r"\bgrim\b",
        "scrot": r"\bscrot\b",
        "x11grab": r"x11grab",
        "ImageMagick import": r"\bimport\s+-(window|root)",
        "ffmpeg": r"\bffmpeg\b",
    }
    for label, pattern in forbidden.items():
        check(re.search(pattern, code) is None, f"harness code mentions a system screenshot tool: {label}")
    check("page.screenshot" in code, "harness does not use the page screenshot contract")

    check(DOC.exists(), "docs/command-conformance/README.md is missing")
    if DOC.exists():
        text = DOC.read_text(encoding="utf-8")
        for phrase in ("official-document", "page.screenshot", "software rasterisation", "native Wayland"):
            check(phrase in text, f"README does not state {phrase!r}")

    check(STATUS.exists(), "docs/command-conformance/status.md is missing (run --update-status)")
    if STATUS.exists():
        text = STATUS.read_text(encoding="utf-8")
        check("Generated file" in text, "status.md does not mark itself generated")
        check("NOT RUN" in text, "status.md does not state the native carriers are NOT RUN")

    if FAILURES:
        print_failures()
        return 1
    print("OK: command-conformance contracts intact")
    return 0


def print_failures() -> None:
    print("command-conformance contract FAILED:", file=sys.stderr)
    for failure in FAILURES:
        print(f"  - {failure}", file=sys.stderr)


if __name__ == "__main__":
    sys.exit(main())

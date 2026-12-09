#!/usr/bin/env python3
"""Generate the full command-conformance catalog.

The official command index (981 names) and the project's declared status live in
`docs/autocad-2026-command-coverage.md`; the chrome-local selector names live in
the frontend table. This script joins them into one machine-readable
`catalog.json` so the conformance runner can cover every command, not only the
hand-written deep specs.

Run: python3 scripts/build-command-conformance-catalog.py
"""

from __future__ import annotations

import json
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parent.parent
COVERAGE = ROOT / "docs" / "autocad-2026-command-coverage.md"
CHROME = ROOT / "apps" / "desktop-ui" / "src" / "commands" / "chrome-commands.ts"
LOCAL_CHROME = ROOT / "apps" / "desktop-ui" / "src" / "commands" / "gating-local-chrome.ts"
PARAMS = ROOT / "apps" / "desktop-ui" / "src" / "params" / "params.ts"
DOMAINS = ROOT / "apps" / "desktop-ui" / "src" / "domains" / "domains.ts"
SPECS = ROOT / "docs" / "command-conformance" / "specs"
OUT = ROOT / "docs" / "command-conformance" / "catalog.json"

OFFICIAL_INDEX = "https://help.autodesk.com/view/ACD/2024/CHS/?page=commands"

ROW = re.compile(r"^\|\s*(\d+)\s*\|\s*`([^`]+)`\s*\|\s*([^|]+?)\s*\|", re.MULTILINE)
CONSTANT = re.compile(r"export const (\w+_COMMAND)\s*=\s*'([^']+)';")
CHROME_ROW = re.compile(r"\{\s*name:\s*(\w+),")


def normalize_status(chinese: str) -> str:
    if "未实现" in chinese:
        return "same-name"
    if "完整实现" in chinese or chinese.strip() == "已实现":
        return "complete"
    if "部分实现" in chinese:
        return "partial"
    raise SystemExit(f"unknown status: {chinese!r}")


def load_chrome_local() -> list[str]:
    constants: dict[str, str] = {}
    for path in (CHROME, PARAMS, DOMAINS):
        text = path.read_text(encoding="utf-8")
        constants.update(dict(CONSTANT.findall(text)))
    names: set[str] = set()
    text = CHROME.read_text(encoding="utf-8")
    block = text.split("export const CHROME_COMMANDS", 1)
    if len(block) != 2:
        raise SystemExit("CHROME_COMMANDS table not found")
    for identifier in CHROME_ROW.findall(block[1].split("export const CHROME_COMMAND_NAMES", 1)[0]):
        if identifier not in constants:
            raise SystemExit(f"cannot resolve chrome command constant {identifier}")
        names.add(constants[identifier])
    local = LOCAL_CHROME.read_text(encoding="utf-8")
    local_block = local.split("export const LOCAL_CHROME_COMMANDS", 1)
    if len(local_block) != 2:
        raise SystemExit("LOCAL_CHROME_COMMANDS table not found")
    array_text = local_block[1].split("]);", 1)[0]
    array_text = re.sub(r"/\*.*?\*/", "", array_text, flags=re.DOTALL)
    array_text = re.sub(r"//[^\n]*", "", array_text)
    for literal, identifier in re.findall(r"'([^']+)'|([A-Z][A-Z0-9_]+)", array_text):
        if literal:
            names.add(literal)
        elif identifier in constants:
            names.add(constants[identifier])
        elif identifier.endswith("_COMMAND"):
            raise SystemExit(f"cannot resolve local-chrome constant {identifier}")
    # OPTIONS is a local selector owned by options/options.ts; it is not in
    # either table because it opens a chrome dialog, never a router command.
    names.add("OPTIONS")
    return sorted(names)


def parse_coverage() -> list[dict]:
    text = COVERAGE.read_text(encoding="utf-8")
    commands = []
    for match in ROW.finditer(text):
        number, name, chinese = match.groups()
        line_end = text.find("\n", match.start())
        line = text[match.start(): line_end if line_end != -1 else len(text)]
        parts = [part.strip() for part in line.strip().strip("|").split("|")]
        if len(parts) < 4:
            raise SystemExit(f"row {number} is too short: {line!r}")
        official = parts[3]
        note = "|".join(parts[4:]).strip()
        commands.append({
            "number": int(number),
            "id": name,
            "status": normalize_status(chinese),
            "projectStatus": chinese,
            "officialDescription": official,
            "projectNote": note[:600],
        })
    commands.sort(key=lambda row: row["number"])
    return commands


def main() -> int:
    commands = parse_coverage()
    if len(commands) != 981:
        raise SystemExit(f"expected 981 official commands, parsed {len(commands)}")
    if [row["number"] for row in commands] != list(range(1, 982)):
        raise SystemExit("the official command numbering is not contiguous")
    chrome_local = load_chrome_local()
    deep = {path.stem.upper() for path in SPECS.glob("*.json")}
    for row in commands:
        row["profile"] = "deep" if row["id"].upper() in deep else "router"
        row["expected"] = "same-name" if row["status"] == "same-name" else "admitted"
        row["chromeLocal"] = row["id"].upper() in {name.upper() for name in chrome_local}
        row["officialUrl"] = OFFICIAL_INDEX
    catalog = {
        "source": "docs/autocad-2026-command-coverage.md",
        "officialIndex": OFFICIAL_INDEX,
        "retrieved": "2026-11-06",
        "generated": "2026-12-09",
        "count": len(commands),
        "chromeLocal": chrome_local,
        "commands": commands,
    }
    OUT.write_text(json.dumps(catalog, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"wrote {OUT} ({len(commands)} commands, {len(chrome_local)} chrome-local)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

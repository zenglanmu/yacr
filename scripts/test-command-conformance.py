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
CATALOG = ROOT / "docs" / "command-conformance" / "catalog.json"
CATALOG_STATUS = ROOT / "docs" / "command-conformance" / "catalog-status.md"
NATIVE_STATUS = ROOT / "docs" / "command-conformance" / "native-status.md"
CATALOG_BUILDER = ROOT / "scripts" / "build-command-conformance-catalog.py"
NATIVE_RUNNER = ROOT / "scripts" / "command-conformance-native.cjs"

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
    required_specs = {
        "LINE", "CIRCLE", "RECTANG", "ARC", "PLINE", "DIMLINEAR", "ERASE", "MOVE",
        "POLYGON", "ELLIPSE", "POINT", "SPLINE", "XLINE", "RAY", "TEXT", "MTEXT",
        "DIMALIGNED", "DIMORDINATE", "DIMANGULAR", "DIMRADIUS", "DIMDIAMETER",
        "DIMCENTER", "COPY", "ROTATE", "SCALE", "MIRROR", "OFFSET",
        "HATCH", "DONUT", "BOX", "CYLINDER", "CONE", "SPHERE", "TORUS", "WEDGE",
        "ARRAYRECT", "ARRAYPOLAR", "TRIM", "EXTEND", "FILLET", "CHAMFER",
        "BLOCK", "INSERT", "WIPEOUT", "SOLID", "BREAK", "BREAKATPOINT",
        "MLEADER", "JOIN", "EXPLODE", "ALIGN", "STRETCH",
        "MLINE", "ARRAYPATH", "DIVIDE", "PEDIT", "MATCHPROP", "DIMBASELINE",
        "DIMCONTINUE", "DIMROTATED", "LENGTHEN", "SCALETEXT", "HATCHEDIT",
        "BOUNDARY", "DIMEDIT", "DIMTEDIT", "QLEADER", "LEADER",
        "MLEADEREDIT", "DIMOVERRIDE", "GROUP", "TSCALE", "SELECTSIMILAR",
        "TXT2MTXT", "TCASE", "TEXTMASK", "TEXTUNMASK", "SSX", "FLATTEN", "GETSEL", "TORIENT", "TJUST",
        "QSELECT", "FILTER", "MLEADERCOLLECT", "JUSTIFYTEXT", "TEXTALIGN",
        "GRID", "ORTHO", "PAN", "VIEW", "ZOOM", "SNAP", "ARRAY", "MINSERT",
        "TOLERANCE", "TCIRCLE", "TCOUNT", "TXTEXP", "TABLE", "LAYOUT", "MVIEW",
        "GRADIENT", "SETBYLAYER", "CENTERMARK", "CENTERLINE", "DIMREASSOC",
        "TABLEDIT", "ATTDEF", "NEWVIEW", "MATCHCELL", "ATTEDIT", "LAYOFF",
        "LAYFRZ", "LAYLCK", "LAYULK", "LAYCUR", "LAYERSTATE", "LAYDEL",
        "LAYMCH", "LAYMRG", "BOMSET", "BOMDELETE", "BOMCOLUMN", "BOMTEMPLATE",
        "LAYISO", "LAYMCUR", "LAYTHW", "LAYERP", "BOMDERIVED", "BOMTEMPLATESAVE",
        "LEVEL", "LEVELEDIT", "GEOMCONSTRAINT", "DIMCONSTRAINT", "UNITS",
        "DASH_LAYER", "NEWSHEET", "DATUMPLANE", "DATUMAXIS", "MAKEDRAWING",
        "DRAWNOTE", "DRAWTITLE", "DRAWDIM", "DRAWVIEW", "DRAWMODELITEMS",
        "DETAILVIEW", "SECTIONVIEW", "SETVAR", "RENAME", "PURGE", "PSPACE", "MSPACE", "GROUPEDIT", "DASH_GROUP", "LAYOUTMERGE", "VSCURRENT", "LAYOUTWIZARD", "DIMSTYLE", "DASH_DIMSTYLE", "TABLESTYLE", "CHSPACE", "VPORTS", "MVSETUP", "PLOTSTYLE",
        "PLOTTERMANAGER", "STYLESMANAGER", "UCS", "UCSMAN", "FIELD",
        "REGION", "PREVIEW", "PUBLISH", "WBLOCK", "XATTACH", "XBIND",
        "LAYTRANS", "CONVERTPSTYLES", "DIMARC", "DIMINSPECT", "3DALIGN",
        "3DARRAY", "3DFACE", "3DPOLY", "ACISIN", "ACISOUT", "ATTACH", "ATTEXT",
        "DGNATTACH", "DIMEX", "DIMIM", "DIMJOGGED", "DWFATTACH", "HYPERLINK",
        "MESH", "PDFATTACH", "PDFIMPORT",
    }
    for required in sorted(required_specs):
        check(required in by_id, f"{required} spec is missing")
    for spec in specs:
        check(spec["official"]["url"].startswith("https://help.autodesk.com/"),
              f"{spec['id']}: official URL is not an Autodesk help URL")
        check("2024" in spec["official"]["url"],
              f"{spec['id']}: official URL is not the 2024 reference")
        check(len(spec["requirements"]) >= 1,
              f"{spec['id']}: expected at least one requirement, got {len(spec['requirements'])}")
        check(len({item["id"] for item in spec["requirements"]}) == len(spec["requirements"]),
              f"{spec['id']}: duplicate requirement ids")
        for requirement in spec["requirements"]:
            for key in ("id", "title", "doc", "check"):
                check(bool(requirement.get(key)), f"{spec['id']}.{requirement.get('id')}: missing {key}")


    spec_files = sorted(SPECS.glob("*.json"))
    check(len(spec_files) >= 40, f"expected at least forty spec files, got {len(spec_files)}")
    native_specs = []
    for spec_file in spec_files:
        data = json.loads(spec_file.read_text(encoding="utf-8"))
        if "native" in data:
            native_specs.append(data["id"])
            steps = data["native"].get("steps")
            check(isinstance(steps, list) and len(steps) > 0,
                  f"{data['id']}: native.steps must be a non-empty list")
            if isinstance(steps, list):
                for index, step in enumerate(steps):
                    check(any(key in step for key in (
                        "command", "click", "move", "key", "wait", "resetBase",
                        "rememberSelectionRow", "assert", "session",
                    )), f"{data['id']}: native step {index} has no recognised action")
                    for key in ("click", "move"):
                        if key in step:
                            check(isinstance(step[key], list) and len(step[key]) == 2,
                                  f"{data['id']}: native step {index} {key} must be [x, y]")
                    if "session" in step:
                        action = step["session"]
                        check(isinstance(action, dict) and isinstance(action.get("command"), str)
                              and isinstance(action.get("args", {}), dict),
                              f"{data['id']}: native step {index} session needs command/args")
        for requirement in data["requirements"]:
            check_body = requirement["check"]
            if check_body.get("kind") == "workflow":
                check(bool(check_body.get("command") or check_body.get("commandLine")),
                      f"{data['id']}.{requirement['id']}: workflow needs command or commandLine")
                check(any(key in check_body for key in ("expectedEntityDelta", "minEntityDelta", "expectTool")),
                      f"{data['id']}.{requirement['id']}: workflow has no measured outcome")
            if check_body.get("kind") == "payload-required":
                check(bool(check_body.get("pattern")),
                      f"{data['id']}.{requirement['id']}: payload-required needs a stable refusal pattern")
    required_native_specs = {
        "LINE", "CIRCLE", "RECTANG", "ARC", "PLINE", "DIMLINEAR", "ERASE", "MOVE",
        "POLYGON", "ELLIPSE", "POINT", "SPLINE", "XLINE", "RAY", "TEXT", "MTEXT",
        "DIMALIGNED", "DIMORDINATE", "DIMANGULAR", "DIMRADIUS", "DIMDIAMETER",
        "DIMCENTER", "COPY", "ROTATE", "SCALE", "MIRROR", "OFFSET",
        "MLINE", "ARRAYPATH", "DIVIDE", "PEDIT", "MATCHPROP", "DIMBASELINE",
        "DIMCONTINUE", "DIMROTATED", "LENGTHEN", "SCALETEXT", "HATCHEDIT",
        "BOUNDARY", "DIMEDIT", "DIMTEDIT", "QLEADER", "LEADER",
        "MLEADEREDIT", "DIMOVERRIDE", "GROUP", "TSCALE", "SELECTSIMILAR",
        "TXT2MTXT", "TCASE", "TEXTMASK", "TEXTUNMASK", "SSX", "FLATTEN",
        "MLEADERCOLLECT", "SNAP", "ARRAY", "MINSERT", "TOLERANCE", "TCIRCLE",
        "TCOUNT", "TABLE", "LAYOUT", "GRADIENT", "SETBYLAYER", "CENTERMARK",
        "CENTERLINE", "NEWVIEW", "LAYOFF", "LAYFRZ", "LAYLCK", "LAYULK",
        "LAYCUR", "LAYERSTATE", "LAYDEL", "LAYMCH", "LAYMRG", "LAYISO",
        "LAYMCUR", "LAYTHW", "LAYERP", "LEVEL", "LEVELEDIT", "GEOMCONSTRAINT",
        "DIMCONSTRAINT", "UNITS", "DASH_LAYER", "NEWSHEET", "LAYWALK", "LAYON", "DATUMPLANE",
        "DATUMAXIS", "MAKEDRAWING", "DRAWNOTE", "DRAWTITLE", "DRAWDIM",
        "DRAWVIEW", "DRAWMODELITEMS", "DETAILVIEW", "SETVAR", "RENAME",
        "PURGE", "PSPACE", "MSPACE", "GROUPEDIT", "DASH_GROUP", "LAYOUTMERGE", "VSCURRENT", "LAYOUTWIZARD", "DIMSTYLE", "DASH_DIMSTYLE", "TABLESTYLE", "CHSPACE", "VPORTS", "MVSETUP",
    }
    check(required_native_specs <= set(native_specs),
          f"native scenarios missing for: {sorted(required_native_specs - set(native_specs))}")

    check(CATALOG_BUILDER.exists(), "catalog generator is missing")
    check(CATALOG.exists(), "docs/command-conformance/catalog.json is missing")
    if CATALOG.exists():
        catalog = json.loads(CATALOG.read_text(encoding="utf-8"))
        check(catalog.get("count") == 981, f"catalog count is {catalog.get('count')}, expected 981")
        commands = catalog.get("commands", [])
        check(len(commands) == 981, f"catalog has {len(commands)} rows, expected 981")
        check(len({row["id"].upper() for row in commands}) == len(commands), "catalog has duplicate command ids")
        check(len(catalog.get("chromeLocal", [])) >= 40, "catalog has too few chrome-local selectors")
        deep = {row["id"] for row in commands if row.get("profile") == "deep"}
        check({"LINE", "CIRCLE", "RECTANG", "ARC", "PLINE", "DIMLINEAR", "ERASE", "MOVE"} <= deep, f"deep specs not marked in the catalog: {sorted(deep)}")
        check(all(row.get("status") in {"complete", "partial", "same-name"} for row in commands),
              "catalog has an unknown status")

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
    check(NATIVE_RUNNER.exists(), "native Wayland runner is missing")
    check(NATIVE_STATUS.exists(), "docs/command-conformance/native-status.md is missing (run the native lane)")
    if NATIVE_STATUS.exists():
        text = NATIVE_STATUS.read_text(encoding="utf-8")
        check("Native Wayland" in text, "native-status.md does not name the native Wayland carrier")
        check("synthetic" in text, "native-status.md does not state the input is synthetic")
        check("NOT RUN" in text, "native-status.md does not state the other platforms are NOT RUN")
    check(CATALOG_STATUS.exists(), "docs/command-conformance/catalog-status.md is missing (run --catalog --update-status)")
    if CATALOG_STATUS.exists():
        text = CATALOG_STATUS.read_text(encoding="utf-8")
        check("Official index" in text, "catalog-status.md does not state the official index size")
        check("NOT RUN" in text, "catalog-status.md does not state the native carriers are NOT RUN")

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
